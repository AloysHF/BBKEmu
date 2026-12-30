use anyhow::{anyhow, ensure, Context, Result};
use bbkemu_core::{
    bbk9588::{boot, hle, machine},
    firmware::{
        exact_child,
        layout::{self, DISK, KERNEL, MODELS, SPEECH},
        CORE_DIR, POINTREAD_KERNEL,
    },
};
use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::Path,
};

fn inspect(path: &Path, model: &str, name: &str) -> Result<()> {
    let mut file = File::open(path)?;
    let meta = file.metadata()?;
    ensure!(meta.is_file(), "expected a regular file");
    layout::validate_size(model, name, meta.len()).map_err(anyhow::Error::msg)?;
    let mut header = [0u8; 20];
    match (model, name) {
        ("shared", SPEECH) => {
            file.read_exact(&mut header[..12])?;
            ensure!(&header[..8] == b"BBKPCM01", "invalid speech header");
        }
        ("9188", KERNEL) => {
            file.read_exact(&mut header)?;
            ensure!(
                header[4..8] == 0x10000062u32.to_be_bytes(),
                "invalid OS2 header"
            );
        }
        ("9688", KERNEL) => {
            file.read_exact(&mut header)?;
            ensure!(
                header[..8] == [0, 128, 31, 60, 0, 64, 255, 39]
                    && header[16..20] == [128, 0, 9, 60],
                "expected JZ4740 kernel"
            );
        }
        ("9188", DISK) => {
            file.seek(SeekFrom::Start(31 * 512 + 54))?;
            file.read_exact(&mut header[..5])?;
            ensure!(&header[..5] == b"FAT16", "expected FAT16 partition");
        }
        ("9388" | "9588", "nand.bin") => {
            let mut pages = [0; boot::BOOT_PAGES * 2112];
            file.read_exact(&mut pages)?;
            boot::first_stage(&pages)?;
        }
        ("T800" | "T900", POINTREAD_KERNEL) => {
            let expected = if model == "T800" {
                machine::T800_KERNEL
            } else {
                machine::T900_KERNEL
            };
            let mut kernel = Vec::new();
            file.read_to_end(&mut kernel)?;
            ensure!(
                hle::crc32(&kernel) == expected.1,
                "unsupported kernel CRC32"
            );
        }
        _ => {}
    }
    Ok(())
}

fn check_dir(dir: &Path, model: &str) -> Result<()> {
    let specs = layout::files(model);
    let mut errors = Vec::new();
    for entry in fs::read_dir(dir)? {
        let name = entry?.file_name();
        if !specs.iter().any(|s| name == s.name) {
            eprintln!(
                "WARNING: unexpected file {model}/{}",
                name.to_string_lossy()
            );
        }
    }
    for spec in specs {
        let name = spec.name;
        if let Some(path) = exact_child(dir, name) {
            if let Err(e) = inspect(&path, model, name) {
                errors.push(format!("{name}: {e}"));
            }
        } else if spec.required {
            errors.push(format!("missing {name}"));
        }
    }
    if matches!(model, "4980" | "4988") {
        let has = |name| exact_child(dir, name).is_some();
        if (has("A.BIN") || has("C.BIN")) && !(has("A.BIN") && has("C.BIN") && has("4.BIN")) {
            errors.push("extended speech requires 4.BIN, A.BIN and C.BIN together".into());
        }
    }
    ensure!(errors.is_empty(), "{}", errors.join(", "));
    Ok(())
}

pub fn run(system: &Path, selected: Option<&str>) -> Result<()> {
    let root = exact_child(system, CORE_DIR).context("Missing bbkemu directory")?;
    let mut count = 0;
    let mut failed = 0;
    if let Some(id) = selected {
        ensure!(MODELS.contains(&id), "Unknown model {id}");
    }
    for &model in MODELS.iter().chain([&"shared"]) {
        let shared = model == "shared";
        if let Some(id) = selected {
            if model != id && !(shared && matches!(id, "4980" | "4988" | "5980")) {
                continue;
            }
        }
        let Some(dir) = exact_child(&root, model) else {
            if selected == Some(model) {
                return Err(anyhow!("Missing {model} directory"));
            }
            continue;
        };
        if !shared {
            count += 1;
        }
        match check_dir(&dir, model) {
            Ok(()) => println!("{model}: OK"),
            Err(e) => {
                failed += 1;
                eprintln!("{model}: {e}");
            }
        }
    }
    ensure!(count > 0, "No firmware models installed");
    ensure!(failed == 0, "{failed} invalid folders");
    Ok(())
}

#[test]
fn missing_optional_nand_is_allowed_but_truncation_is_not() {
    let dir = std::env::temp_dir().join(format!("bbk-check-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    assert!(check_dir(&dir, "7980").is_err());
    File::create(dir.join("nor.bin"))
        .unwrap()
        .set_len(512 * 1024)
        .unwrap();
    check_dir(&dir, "7980").unwrap();
    fs::write(dir.join("nand.bin"), b"short").unwrap();
    assert!(check_dir(&dir, "7980").is_err());
    fs::remove_dir_all(dir).unwrap();
}
