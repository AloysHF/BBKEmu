//! Firmware ROM discovery shared by the standalone and libretro frontends.
//!
//! Firmware lives at a fixed location below the frontend system directory:
//!
//! ```text
//! <system>/
//! └── bbkemu/
//!     ├── 4980/
//!     │   ├── 8.BIN
//!     │   └── E.BIN
//!     ├── 4988/
//!     │   ├── 8.BIN
//!     │   └── E.BIN
//!     ├── 5980/
//!     │   ├── 4.BIN
//!     │   ├── 8.BIN
//!     │   └── E.BIN
//!     ├── 7980/
//!     │   ├── syscode.bin
//!     │   └── nand.bin     (optional)
//!     ├── 6988/系统/数据/kernel.bin
//!     ├── 6988/系统/程序/
//!     ├── 9188/9188_OS2.abs
//!     ├── 9188/系统恢复目录/
//!     ├── 9688/底层升级4740/C100.bin
//!     ├── 9688/系统数据/
//!     ├── 9288/nand.bin
//!     ├── 9288S/nand.bin
//!     ├── 9288T/nand.bin
//!     ├── 9288T/系统恢复目录/系统/  (optional V1.5 files)
//!     ├── 9588/
//!     │   └── nand.bin     (the whole system)
//!     ├── 9388/
//!     │   └── nand.bin     (the whole system)
//!     └── A100/
//!         ├── A100.ROM     (8 MiB program ROM)
//!         ├── FLASH.ROM    (2 MiB flash)
//!         └── RAM.ROM      (32 KiB initial RAM)
//! ```
//!
//! RetroDroid can also supply the flat files produced by `export_retrodroid`
//! in the same model folders. Original recovery trees take precedence.
//!
//! Every component is matched byte-for-byte. `std::fs::read` cannot be used
//! for discovery because Windows resolves paths case-insensitively, so the
//! directory entries are compared directly instead.

use std::path::{Path, PathBuf};

use crate::model::BbkModel;

/// Folder below the system directory that holds BBK firmware.
pub const CORE_DIR: &str = "bbkemu";
/// Four 4 MiB dictionary banks in port B order.
pub const DICTIONARY_5980: &str = "4.BIN";
/// Font ROM file name.
pub const FONT_ROM: &str = "8.BIN";
/// OS ROM file name.
pub const OS_ROM: &str = "E.BIN";
/// 7980 NOR firmware file name.
pub const NOR_7980: &str = "syscode.bin";
/// 7980 NAND image file name.
pub const NAND_7980: &str = "nand.bin";
/// 9588 NAND image file name.
pub const NAND_9588: &str = "nand.bin";
/// 9388 NAND image file name.
pub const NAND_9388: &str = "nand.bin";
/// A100 program ROM file name.
pub const ROM_A100: &str = "A100.ROM";
/// A100 flash file name.
pub const FLASH_A100: &str = "FLASH.ROM";
/// A100 initial RAM file name.
pub const RAM_A100: &str = "RAM.ROM";

/// Firmware bytes for one model.
#[derive(Debug)]
pub struct Firmware {
    pub font: Vec<u8>,
    pub os: Vec<u8>,
    pub(crate) speech_rom: Option<Vec<u8>>,
    pub(crate) speech_bank: Option<PathBuf>,
    pub(crate) dictionary: Option<Vec<u8>>,
}

/// Return the entry of `dir` whose name equals `name` exactly.
pub fn exact_child(dir: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|entry| entry.file_name().to_str() == Some(name))
        .map(|entry| entry.path())
}

/// Directory holding the firmware of `model`, if it exists.
pub fn firmware_dir(system_dir: &Path, model: &BbkModel) -> Option<PathBuf> {
    exact_child(system_dir, CORE_DIR)
        .filter(|path| path.is_dir())
        .and_then(|core_dir| exact_child(&core_dir, model.id))
        .filter(|path| path.is_dir())
}

/// Load a single image from the selected model directory.
pub fn read_image(root: &Path, model: &BbkModel, name: &str) -> Result<Vec<u8>, String> {
    let path = firmware_dir(root, model)
        .and_then(|dir| exact_child(&dir, name))
        .ok_or_else(|| {
            format!(
                "missing firmware: {}/bbkemu/{}/{name}",
                root.display(),
                model.id
            )
        })?;
    std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
}

// RetroDroid synchronizes individual files directly under the model folder.
// Use the same volumes as directory boot, without a second filesystem format.
const IMAGE_6988: &str = "6988.nand";
const IMAGE_9188: &str = "9188.img";
const IMAGE_9688: &str = "9688.nand";

pub(crate) fn kernel_9688(dir: &Path) -> Result<Vec<u8>, String> {
    let base = exact_child(dir, "底层升级4740").unwrap_or_else(|| dir.to_owned());
    let path = exact_child(&base, "C100.bin").ok_or("Missing 9688 JZ4740 C100.bin")?;
    std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
}

pub(crate) fn recovery_volume(dir: &Path, model: &BbkModel) -> Result<Vec<u8>, String> {
    let (folder, image, min, max) = match model.id {
        "9188" => ("系统恢复目录", IMAGE_9188, 32 * 512, 0x3cfff * 512),
        "9688" => (
            "系统数据",
            IMAGE_9688,
            crate::recovery::SIZE_9688,
            crate::recovery::SIZE_9688,
        ),
        _ => return Err("Expected a 9188 or 9688 recovery model".into()),
    };
    let mut volume = if let Some(tree) = exact_child(dir, folder) {
        let build = if model.id == "9188" {
            crate::recovery::build
        } else {
            crate::recovery::build_9688
        };
        build(&tree).map_err(|e| format!("{}: {e}", tree.display()))?
    } else {
        let path = exact_child(dir, image)
            .ok_or_else(|| format!("Missing {}/{folder} or {image}", model.id))?;
        read_volume(&path, min, max)?
    };
    if model.id == "9688" {
        crate::recovery::prepare_9688(&mut volume);
    }
    Ok(volume)
}

fn read_volume(path: &Path, min: usize, max: usize) -> Result<Vec<u8>, String> {
    let len = path.metadata().map_err(|e| e.to_string())?.len();
    if !(min as u64..=max as u64).contains(&len) || !len.is_multiple_of(512) {
        return Err(format!(
            "Invalid volume length {len} for {}",
            path.display()
        ));
    }
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Export files for a frontend that cannot import a recovery directory.
pub fn export_retrodroid(root: &Path, model: &BbkModel, output: &Path) -> Result<(), String> {
    use std::io::Write;
    let dir = firmware_dir(root, model).ok_or_else(|| format!("Missing bbkemu/{}", model.id))?;
    let files = match model.id {
        "6988" => vec![(IMAGE_6988, load_s1c33(root, model)?)],
        "9188" => {
            let os = "9188_OS2.abs";
            let mut image = recovery_volume(&dir, model)?;
            image.resize(image.len().next_multiple_of(512), 0);
            vec![(os, read_image(root, model, os)?), (IMAGE_9188, image)]
        }
        "9688" => vec![
            ("C100.bin", kernel_9688(&dir)?),
            (IMAGE_9688, recovery_volume(&dir, model)?),
        ],
        _ => return Err("Only 6988, 9188 and 9688 require conversion".into()),
    };
    std::fs::create_dir_all(output).map_err(|e| format!("{}: {e}", output.display()))?;
    let target = output.join(model.id);
    std::fs::create_dir(&target).map_err(|e| format!("{}: {e}", target.display()))?;
    for (name, data) in files {
        let path = target.join(name);
        std::fs::File::create_new(&path)
            .and_then(|mut file| file.write_all(&data))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// The 6988 uses a system tree. The 9288T can pair its boot blocks with a recovery tree.
pub fn load_s1c33(root: &Path, model: &BbkModel) -> Result<Vec<u8>, String> {
    if model.id == "9288T" {
        let dir = firmware_dir(root, model).ok_or("Missing bbkemu/9288T firmware directory")?;
        if let Some(tree) = exact_child(&dir, "系统恢复目录") {
            let system = exact_child(&tree, "系统").ok_or("Missing 9288T 系统恢复目录/系统")?;
            for folder in ["程序", "数据"] {
                exact_child(&system, folder)
                    .filter(|path| path.is_dir())
                    .ok_or_else(|| format!("Missing 9288T 系统恢复目录/系统/{folder}"))?;
            }
            let nand = exact_child(&dir, "nand.bin").ok_or("Missing bbkemu/9288T/nand.bin")?;
            return crate::recovery::build_9288t(&tree, &nand)
                .map_err(|e| format!("9288T recovery: {e}"));
        }
    }
    if model.id != "6988" {
        return read_image(root, model, "nand.bin");
    }
    let dir = firmware_dir(root, model).ok_or("Missing bbkemu/6988 firmware directory")?;
    let Some(system) = exact_child(&dir, "系统") else {
        let path = exact_child(&dir, IMAGE_6988).ok_or("Missing bbkemu/6988/系统 or 6988.nand")?;
        return read_volume(
            &path,
            crate::recovery::SIZE_6988,
            crate::recovery::SIZE_6988,
        );
    };
    exact_child(&system, "数据")
        .and_then(|data| exact_child(&data, "kernel.bin"))
        .filter(|p| p.is_file())
        .ok_or("Missing bbkemu/6988/系统/数据/kernel.bin")?;
    exact_child(&system, "程序")
        .filter(|p| p.is_dir())
        .ok_or("Missing bbkemu/6988/系统/程序")?;
    crate::recovery::build_6988(&dir).map_err(|e| format!("{}: {e}", system.display()))
}

/// Load the A-series ROMs for `model`, reporting every missing file at once.
pub fn load(system_dir: &Path, model: &BbkModel) -> Result<Firmware, String> {
    let dir = firmware_dir(system_dir, model).ok_or_else(|| {
        format!(
            "firmware directory not found: {}/bbkemu/{}\n\
             Copy {} into that directory.",
            system_dir.display(),
            model.id,
            if model.id == "5980" {
                "4.BIN, 8.BIN and E.BIN"
            } else {
                "8.BIN and E.BIN"
            }
        )
    })?;

    let mut missing = Vec::new();
    let font = read_rom(&dir, FONT_ROM, &mut missing)?;
    let os = read_rom(&dir, OS_ROM, &mut missing)?;
    let extended = model.id != "5980" && exact_child(&dir, DICTIONARY_5980).is_some();
    let dictionary = if model.id == "5980" || extended {
        use crate::memory::{ROM4_SIZE, ROM8_SIZE, ROME_SIZE};
        let data = read_rom(&dir, DICTIONARY_5980, &mut missing)?;
        for (name, image, expected) in [
            (FONT_ROM, &font, ROM8_SIZE),
            (OS_ROM, &os, ROME_SIZE),
            (DICTIONARY_5980, &data, ROM4_SIZE),
        ] {
            if let Some(bytes) = image {
                if bytes.len() != expected {
                    return Err(format!(
                        "{}/{name}: expected {expected} bytes, got {}",
                        model.id,
                        bytes.len()
                    ));
                }
            }
        }
        data
    } else {
        None
    };
    if !missing.is_empty() {
        return Err(format!(
            "missing firmware: {} in {}",
            missing.join(", "),
            dir.display()
        ));
    }

    let speech_rom = if extended
        && (exact_child(&dir, "A.BIN").is_some() || exact_child(&dir, "C.BIN").is_some())
    {
        let mut bytes = Vec::new();
        for name in ["A.BIN", "C.BIN"] {
            let part = read_image(system_dir, model, name)?;
            if part.len() != crate::memory::ROM8_SIZE {
                return Err(format!("{}/{name}: expected 2097152 bytes", model.id));
            }
            bytes.extend(part);
        }
        Some(bytes)
    } else if extended {
        // Only the 5980 mirrors its fixed ROMs into the speech chip slots.
        Some(Vec::new())
    } else {
        None
    };
    let speech_bank = dictionary.as_ref().and_then(|_| {
        exact_child(&dir, "speech.pcm").or_else(|| exact_child(dir.parent()?, "speech.pcm"))
    });
    Ok(Firmware {
        speech_bank,
        speech_rom,
        dictionary,
        font: font.expect("font ROM is present when nothing is missing"),
        os: os.expect("OS ROM is present when nothing is missing"),
    })
}

fn read_rom(
    dir: &Path,
    name: &'static str,
    missing: &mut Vec<&'static str>,
) -> Result<Option<Vec<u8>>, String> {
    let Some(path) = exact_child(dir, name).filter(|path| path.is_file()) else {
        missing.push(name);
        return Ok(None);
    };
    std::fs::read(&path)
        .map(Some)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))
}

/// 7980 firmware: the NOR image plus an optional NAND image.
#[derive(Debug)]
pub struct Firmware7980 {
    pub nor: Vec<u8>,
    pub nand: Option<Vec<u8>>,
}

/// Load the 7980 firmware. `syscode.bin` is required; `nand.bin` is optional
/// and a missing file means a blank chip that the firmware formats itself.
pub fn load_7980(system_dir: &Path) -> Result<Firmware7980, String> {
    let model = &crate::model::MODEL_7980;
    let dir = firmware_dir(system_dir, model).ok_or_else(|| {
        format!(
            "firmware directory not found: {}/bbkemu/{}\n\
             Copy syscode.bin into that directory.",
            system_dir.display(),
            model.id
        )
    })?;

    let mut missing = Vec::new();
    let nor = read_rom(&dir, NOR_7980, &mut missing)?;
    if !missing.is_empty() {
        return Err(format!(
            "missing firmware: {} in {}",
            missing.join(", "),
            dir.display()
        ));
    }
    let nand = match exact_child(&dir, NAND_7980).filter(|path| path.is_file()) {
        Some(path) => {
            let image = std::fs::read(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            // A dump that is not exactly one device is not a NAND image, and
            // the chip would silently pad or cut it.
            if image.len() != crate::bbk7980::nand::IMAGE_SIZE {
                return Err(format!(
                    "{} is {} bytes; a 7980 NAND image is {} bytes.\n\
                     Remove the file to boot from a blank chip.",
                    path.display(),
                    image.len(),
                    crate::bbk7980::nand::IMAGE_SIZE
                ));
            }
            Some(image)
        }
        None => None,
    };

    Ok(Firmware7980 {
        nor: nor.expect("NOR image is present when nothing is missing"),
        nand,
    })
}

/// Point-reading kernel binary (linked at 0x8000_4000).
pub const POINTREAD_KERNEL: &str = "sec0_kernel.bin";
/// Media-player overlay loaded on demand.
pub const POINTREAD_MPLAYER: &str = "sec1_mplayer.bin";
/// Reading-engine overlay loaded on demand.
pub const POINTREAD_ENGINE: &str = "sec2_engine.bin";
/// Settings block persisted across sessions.
pub const POINTREAD_SYSINFO: &str = "sysinfo.bin";

/// Load the T800 or T900 firmware and attach its copy-on-write save data.
///
/// The firmware directory holds the three linked kernel/overlay binaries and
/// the raw FAT16 volume images; `sysinfo.bin` and the volumes are optional
/// (a missing volume starts blank). Writes go to `<save>/bbkemu/<model>/` so
/// the original firmware files are never modified.
pub fn load_pointread(
    system_dir: &Path,
    model: &BbkModel,
    save_dir: Option<&Path>,
) -> Result<crate::bbk9588::hle::PointReadFirmware, String> {
    use crate::bbk9588::hle::{PointReadFirmware, VirtualDisk, DISK_NAMES};
    let dir = firmware_dir(system_dir, model).ok_or_else(|| {
        format!(
            "firmware directory not found: {}/bbkemu/{}\n\
             Copy {POINTREAD_KERNEL}, {POINTREAD_MPLAYER} and {POINTREAD_ENGINE} into that directory.",
            system_dir.display(),
            model.id
        )
    })?;
    let mut missing = Vec::new();
    let kernel = read_rom(&dir, POINTREAD_KERNEL, &mut missing)?;
    let mplayer = read_rom(&dir, POINTREAD_MPLAYER, &mut missing)?;
    let engine = read_rom(&dir, POINTREAD_ENGINE, &mut missing)?;
    if !missing.is_empty() {
        return Err(format!(
            "missing firmware: {} in {}",
            missing.join(", "),
            dir.display()
        ));
    }
    let overlay_dir = save_dir.map(|save| save.join(CORE_DIR).join(model.id));
    if let Some(overlay) = &overlay_dir {
        std::fs::create_dir_all(overlay).map_err(|e| format!("{}: {e}", overlay.display()))?;
    }
    let sysinfo_path = overlay_dir.as_ref().map(|d| d.join(POINTREAD_SYSINFO));
    let sysinfo = match sysinfo_path.as_ref().and_then(|p| std::fs::read(p).ok()) {
        Some(saved) if saved.len() >= 2048 => Some(saved[..2048].to_vec()),
        _ => match exact_child(&dir, POINTREAD_SYSINFO).filter(|p| p.is_file()) {
            Some(path) => {
                let bytes = std::fs::read(&path)
                    .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
                if bytes.len() < 2048 {
                    return Err(format!(
                        "{}: expected at least 2048 bytes, got {}",
                        path.display(),
                        bytes.len()
                    ));
                }
                Some(bytes[..2048].to_vec())
            }
            None => None,
        },
    };
    let mut disks: [VirtualDisk; 4] = [
        VirtualDisk::empty(),
        VirtualDisk::empty(),
        VirtualDisk::empty(),
        VirtualDisk::empty(),
    ];
    for (index, name) in DISK_NAMES.iter().enumerate() {
        let mut disk = match exact_child(&dir, name).filter(|p| p.is_file()) {
            Some(path) => VirtualDisk::from_file(&path),
            None => VirtualDisk::empty(),
        };
        if let Some(overlay) = &overlay_dir {
            let path = overlay.join(format!("{name}.overlay"));
            disk = disk
                .with_overlay(&path)
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
        disks[index] = disk;
    }
    Ok(PointReadFirmware {
        kernel: kernel.expect("kernel is present when nothing is missing"),
        mplayer: mplayer.expect("mplayer is present when nothing is missing"),
        engine: engine.expect("engine is present when nothing is missing"),
        sysinfo,
        sysinfo_path,
        disks,
    })
}

/// Load the 9588 firmware: a raw NAND dump, required, since the whole system
/// lives on that chip.
pub fn load_9588(system_dir: &Path) -> Result<Vec<u8>, String> {
    let model = &crate::model::MODEL_9588;
    let dir = firmware_dir(system_dir, model).ok_or_else(|| {
        format!(
            "firmware directory not found: {}/bbkemu/{}\n\
             Copy {NAND_9588} into that directory.",
            system_dir.display(),
            model.id
        )
    })?;
    let path = exact_child(&dir, NAND_9588)
        .filter(|path| path.is_file())
        .ok_or_else(|| format!("missing firmware: {NAND_9588} in {}", dir.display()))?;
    std::fs::read(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

/// Load the 9388 firmware: a raw NAND dump, required, since the whole system
/// lives on that chip. The 9388 shares the JZ47x0 board with the 9588.
pub fn load_9388(system_dir: &Path) -> Result<Vec<u8>, String> {
    let model = &crate::model::MODEL_9388;
    let dir = firmware_dir(system_dir, model).ok_or_else(|| {
        format!(
            "firmware directory not found: {}/bbkemu/{}\n\
             Copy {NAND_9388} into that directory.",
            system_dir.display(),
            model.id
        )
    })?;
    let path = exact_child(&dir, NAND_9388)
        .filter(|path| path.is_file())
        .ok_or_else(|| format!("missing firmware: {NAND_9388} in {}", dir.display()))?;
    std::fs::read(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

/// A100 firmware: the program ROM, the flash chip and the initial RAM image.
#[derive(Debug)]
pub struct FirmwareA100 {
    pub rom: Vec<u8>,
    pub flash: Vec<u8>,
    pub ram: Vec<u8>,
}

/// Load the A100 firmware from `<system>/bbkemu/A100/`. All three images are
/// required and must have their exact device sizes.
pub fn load_a100(system_dir: &Path) -> Result<FirmwareA100, String> {
    let model = &crate::model::MODEL_A100;
    let dir = firmware_dir(system_dir, model).ok_or_else(|| {
        format!(
            "firmware directory not found: {}/bbkemu/{}\n\
             Copy {ROM_A100}, {FLASH_A100} and {RAM_A100} into that directory.",
            system_dir.display(),
            model.id
        )
    })?;
    let mut missing = Vec::new();
    let rom = read_rom(&dir, ROM_A100, &mut missing)?;
    let flash = read_rom(&dir, FLASH_A100, &mut missing)?;
    let ram = read_rom(&dir, RAM_A100, &mut missing)?;
    if !missing.is_empty() {
        return Err(format!(
            "missing firmware: {} in {}",
            missing.join(", "),
            dir.display()
        ));
    }
    let rom = rom.expect("ROM is present when nothing is missing");
    let flash = flash.expect("flash image is present when nothing is missing");
    let ram = ram.expect("RAM image is present when nothing is missing");
    for (name, image, expected) in [
        (ROM_A100, &rom, crate::a100::bus::ROM_SIZE),
        (FLASH_A100, &flash, crate::a100::bus::FLASH_SIZE),
        (RAM_A100, &ram, crate::a100::bus::RAM_SIZE),
    ] {
        if image.len() != expected {
            return Err(format!(
                "A100/{name}: expected {expected} bytes, got {}",
                image.len()
            ));
        }
    }
    Ok(FirmwareA100 { rom, flash, ram })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "bbkemu-firmware-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn raw_9288t_remains_available_without_recovery_files() {
        let model = &crate::model::MODEL_9288T;
        let root = temp_dir("9288t");
        let dir = root.join(CORE_DIR).join(model.id);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("nand.bin");
        std::fs::write(&path, b"original").unwrap();
        assert_eq!(load_s1c33(&root, model).unwrap(), b"original");
        let system = dir.join("系统恢复目录/系统");
        std::fs::create_dir_all(system.join("程序")).unwrap();
        assert!(load_s1c33(&root, model).unwrap_err().contains("数据"));
        std::fs::create_dir_all(system.join("数据")).unwrap();
        assert!(load_s1c33(&root, model)
            .unwrap_err()
            .contains("programmer NAND"));
        assert_eq!(std::fs::read(path).unwrap(), b"original");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn retrodroid_export_round_trips_without_the_source_tree() {
        let root = temp_dir("export");
        let model = &crate::model::MODEL_9188;
        let source = root.join("bbkemu/9188");
        std::fs::create_dir_all(source.join("系统恢复目录")).unwrap();
        std::fs::write(source.join("9188_OS2.abs"), b"os").unwrap();
        std::fs::write(source.join("系统恢复目录/example"), b"fixture").unwrap();
        let android = root.join("private");
        let target = android.join(CORE_DIR);
        export_retrodroid(&root, model, &target).unwrap();
        let dir = firmware_dir(&android, model).unwrap();
        let bytes = recovery_volume(&dir, model).unwrap();
        assert!(bytes.windows(7).any(|b| b == b"fixture"));
        assert_eq!(read_image(&android, model, "9188_OS2.abs").unwrap(), b"os");
        assert!(export_retrodroid(&root, model, &target).is_err());
        std::fs::write(dir.join(IMAGE_9188), b"partial").unwrap();
        assert!(recovery_volume(&dir, model).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn requires_all_three_sized_5980_roms() {
        let root = temp_dir("5980");
        let dir = root.join("bbkemu/5980");
        std::fs::create_dir_all(&dir).unwrap();
        let model = &crate::model::MODEL_5980;
        let error = load(&root, model).unwrap_err();
        for name in [FONT_ROM, OS_ROM, DICTIONARY_5980] {
            assert!(error.contains(name));
        }
        std::fs::write(dir.join(DICTIONARY_5980), b"partial").unwrap();
        assert!(load(&root, model)
            .unwrap_err()
            .contains("expected 16777216"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn finds_the_fixed_model_directory() {
        let root = temp_dir("fixed");
        let dir = root.join("bbkemu").join("4980");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("8.BIN"), b"font").unwrap();
        std::fs::write(dir.join("E.BIN"), b"os").unwrap();

        let firmware = load(&root, &crate::model::MODEL_4980).unwrap();
        assert_eq!(firmware.font, b"font");
        assert_eq!(firmware.os, b"os");

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_case_mismatched_names() {
        let root = temp_dir("case");
        let dir = root.join("bbkemu").join("4980");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("8.bin"), b"font").unwrap();
        std::fs::write(dir.join("e.bin"), b"os").unwrap();

        let error = load(&root, &crate::model::MODEL_4980).unwrap_err();
        assert!(error.contains("8.BIN"), "{error}");
        assert!(error.contains("E.BIN"), "{error}");

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn loads_the_7980_nor_with_or_without_nand() {
        let root = temp_dir("7980");
        let dir = root.join("bbkemu").join("7980");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("syscode.bin"), b"nor").unwrap();

        let firmware = load_7980(&root).unwrap();
        assert_eq!(firmware.nor, b"nor");
        assert!(firmware.nand.is_none());

        let image = vec![0xAA_u8; crate::bbk7980::nand::IMAGE_SIZE];
        std::fs::write(dir.join("nand.bin"), &image).unwrap();
        let firmware = load_7980(&root).unwrap();
        assert_eq!(firmware.nand.as_deref(), Some(&image[..]));

        std::fs::remove_dir_all(root).unwrap();
    }

    /// A NAND dump that is not exactly one device must be rejected: the chip
    /// pads or cuts whatever it is given, so a truncated copy would boot on
    /// silently wrong data.
    #[test]
    fn a_short_7980_nand_image_is_rejected() {
        let root = temp_dir("7980-nand-short");
        let dir = root.join("bbkemu").join("7980");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("syscode.bin"), b"nor").unwrap();
        std::fs::write(dir.join("nand.bin"), b"not a device").unwrap();

        let error = load_7980(&root).unwrap_err();
        assert!(error.contains("NAND image"), "{error}");

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_7980_without_nor_names_the_missing_file() {
        let root = temp_dir("7980-missing");
        std::fs::create_dir_all(root.join("bbkemu").join("7980")).unwrap();

        let error = load_7980(&root).unwrap_err();
        assert!(error.contains("syscode.bin"), "{error}");

        std::fs::remove_dir_all(root).unwrap();
    }

    /// The 9588 keeps its whole system on one NAND chip, so `nand.bin` is the
    /// only file it loads; an old dump name must not mask a missing image.
    #[test]
    fn the_9588_only_loads_nand_bin() {
        let root = temp_dir("9588");
        let dir = root.join("bbkemu").join("9588");
        std::fs::create_dir_all(&dir).unwrap();

        let error = load_9588(&root).unwrap_err();
        assert!(error.contains("nand.bin"), "{error}");

        std::fs::write(dir.join("bbk9588_nand.bin"), b"dump").unwrap();
        let error = load_9588(&root).unwrap_err();
        assert!(error.contains("nand.bin"), "{error}");

        std::fs::write(dir.join("nand.bin"), b"short").unwrap();
        assert_eq!(load_9588(&root).unwrap(), b"short");

        std::fs::remove_dir_all(root).unwrap();
    }

    /// The 9388, like the 9588, keeps its whole system on one NAND chip and
    /// loads `nand.bin` only; an old dump name must not mask a missing image.
    #[test]
    fn the_9388_only_loads_nand_bin() {
        let root = temp_dir("9388");
        let dir = root.join("bbkemu").join("9388");
        std::fs::create_dir_all(&dir).unwrap();

        let error = load_9388(&root).unwrap_err();
        assert!(error.contains("nand.bin"), "{error}");

        std::fs::write(dir.join("bbk9388_nand.bin"), b"dump").unwrap();
        let error = load_9388(&root).unwrap_err();
        assert!(error.contains("nand.bin"), "{error}");

        std::fs::write(dir.join("nand.bin"), b"short").unwrap();
        assert_eq!(load_9388(&root).unwrap(), b"short");

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn loads_the_three_a100_images_with_size_checks() {
        let root = temp_dir("a100");
        let dir = root.join("bbkemu").join("A100");
        std::fs::create_dir_all(&dir).unwrap();

        let error = load_a100(&root).unwrap_err();
        for name in [ROM_A100, FLASH_A100, RAM_A100] {
            assert!(error.contains(name), "{error}");
        }

        let rom = vec![0x11u8; crate::a100::bus::ROM_SIZE];
        let flash = vec![0x22u8; crate::a100::bus::FLASH_SIZE];
        let ram = vec![0x33u8; crate::a100::bus::RAM_SIZE];
        std::fs::write(dir.join(ROM_A100), &rom).unwrap();
        std::fs::write(dir.join(FLASH_A100), b"short").unwrap();
        std::fs::write(dir.join(RAM_A100), &ram).unwrap();
        let error = load_a100(&root).unwrap_err();
        assert!(error.contains("expected 2097152"), "{error}");

        std::fs::write(dir.join(FLASH_A100), &flash).unwrap();
        let loaded = load_a100(&root).unwrap();
        assert_eq!(loaded.rom, rom);
        assert_eq!(loaded.flash, flash);
        assert_eq!(loaded.ram, ram);

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn pointread_names_every_missing_linked_binary() {
        let root = temp_dir("pointread-missing");
        let dir = root.join("bbkemu/T800");
        std::fs::create_dir_all(&dir).unwrap();
        let err = load_pointread(&root, &crate::model::MODEL_T800, None)
            .err()
            .expect("missing binaries must fail");
        assert!(err.contains(POINTREAD_KERNEL), "{err}");
        assert!(err.contains(POINTREAD_MPLAYER), "{err}");
        assert!(err.contains(POINTREAD_ENGINE), "{err}");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn pointread_creates_overlays_and_prefers_saved_sysinfo() {
        let root = temp_dir("pointread-load");
        let dir = root.join("bbkemu/T800");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(POINTREAD_KERNEL), b"kernel").unwrap();
        std::fs::write(dir.join(POINTREAD_MPLAYER), b"mplayer").unwrap();
        std::fs::write(dir.join(POINTREAD_ENGINE), b"engine").unwrap();
        std::fs::write(dir.join(POINTREAD_SYSINFO), vec![0xaa; 2048]).unwrap();
        let mut hide = vec![0u8; 1024];
        hide[0] = 0x42;
        std::fs::write(dir.join("disk_hide.img"), &hide).unwrap();

        let save = root.join("save");
        let mut fw = load_pointread(&root, &crate::model::MODEL_T800, Some(&save)).unwrap();
        assert_eq!(fw.kernel, b"kernel");
        assert_eq!(fw.sysinfo.as_deref(), Some(&[0xaa; 2048][..]));
        assert!(save.join(CORE_DIR).join("T800").is_dir());
        let mut sector = [0u8; 512];
        fw.disks[2].read_sectors(0, &mut sector);
        assert_eq!(sector[0], 0x42);
        fw.disks[2].write_sectors(0, &[0x77u8; 512]).unwrap();

        // The saved settings block wins over the firmware directory copy,
        // and the overlay written above survives a fresh load.
        std::fs::write(
            save.join(CORE_DIR).join("T800").join(POINTREAD_SYSINFO),
            vec![0xbb; 2048],
        )
        .unwrap();
        let mut fw = load_pointread(&root, &crate::model::MODEL_T800, Some(&save)).unwrap();
        assert_eq!(fw.sysinfo.as_deref(), Some(&[0xbb; 2048][..]));
        let mut sector = [0u8; 512];
        fw.disks[2].read_sectors(0, &mut sector);
        assert_eq!(sector, [0x77u8; 512]);

        // A short sysinfo.bin in the firmware folder is rejected.
        let bad = temp_dir("pointread-short");
        let dir = bad.join("bbkemu/T800");
        std::fs::create_dir_all(&dir).unwrap();
        for name in [POINTREAD_KERNEL, POINTREAD_MPLAYER, POINTREAD_ENGINE] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        std::fs::write(dir.join(POINTREAD_SYSINFO), vec![0u8; 100]).unwrap();
        let err = load_pointread(&bad, &crate::model::MODEL_T800, None)
            .err()
            .expect("a short sysinfo must fail");
        assert!(err.contains("2048"), "{err}");
        std::fs::remove_dir_all(root).unwrap();
        std::fs::remove_dir_all(bad).unwrap();
    }
}
