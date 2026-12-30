use crate::recovery;
use anyhow::{bail, ensure, Context, Result};
use std::{fs, io::Write, path::Path};

pub fn run(model: &str, input: &Path, output: &Path) -> Result<()> {
    let dest = output.join(model);
    ensure!(!dest.exists(), "{} already exists", dest.display());
    let files = match model {
        "6988" => {
            ensure!(
                input.join("系统/数据/kernel.bin").is_file() && input.join("系统/程序").is_dir(),
                "Missing 6988 system files"
            );
            vec![("nand.bin", recovery::build_6988(input)?)]
        }
        "9188" => {
            let mut image = recovery::build(&input.join("系统恢复目录"))?;
            image.resize(image.len().next_multiple_of(512), 0);
            vec![
                ("kernel.bin", fs::read(input.join("9188_OS2.abs"))?),
                ("disk.img", image),
            ]
        }
        "9288T" => {
            let tree = input.join("系统恢复目录");
            for folder in ["系统/程序", "系统/数据"] {
                ensure!(tree.join(folder).is_dir(), "Missing 9288T {folder}");
            }
            vec![(
                "nand.bin",
                recovery::build_9288t(&tree, &input.join("nand.bin"))?,
            )]
        }
        "9688" => {
            let kernel = fs::read(input.join("底层升级4740/C100.bin"))?;
            let mut nand = recovery::build_9688(&input.join("系统数据"))?;
            recovery::prepare_9688(&mut nand);
            vec![("kernel.bin", kernel), ("nand.bin", nand)]
        }
        _ => bail!("Pack supports 6988, 9188, 9288T and 9688"),
    };
    fs::create_dir_all(output)?;
    fs::create_dir(&dest).with_context(|| dest.display().to_string())?;
    for (name, bytes) in files {
        let path = dest.join(name);
        fs::File::create_new(&path)?
            .write_all(&bytes)
            .with_context(|| path.display().to_string())?;
    }
    Ok(())
}

#[test]
fn packs_9188_without_overwriting() {
    let root = std::env::temp_dir().join(format!("bbk-pack-{}", std::process::id()));
    let input = root.join("source");
    let out = root.join("bbkemu");
    fs::create_dir_all(input.join("系统恢复目录")).unwrap();
    fs::write(input.join("系统恢复目录/example"), b"fixture").unwrap();
    fs::write(input.join("9188_OS2.abs"), b"os").unwrap();
    run("9188", &input, &out).unwrap();
    assert!(fs::read(out.join("9188/disk.img"))
        .unwrap()
        .windows(7)
        .any(|b| b == b"fixture"));
    assert!(run("9188", &input, &out).is_err());
    fs::remove_dir_all(root).unwrap();
}
