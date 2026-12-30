use std::{fs, process::Command};

#[test]
fn a100_keeps_its_template_separate_from_device_saves() {
    let root = std::env::temp_dir().join(format!("bbk-a100-save-{}", std::process::id()));
    let dir = root.join("system/bbkemu/A100");
    fs::create_dir_all(&dir).unwrap();
    for (name, len) in [
        ("rom.bin", 8 << 20),
        ("flash.bin", 2 << 20),
        ("ram.bin", 32 << 10),
    ] {
        fs::File::create(dir.join(name))
            .unwrap()
            .set_len(len)
            .unwrap();
    }
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_bbk-emu"))
            .current_dir(&root)
            .args(["-m", "A100", "--frames", "0"])
            .args(args)
            .output()
            .unwrap()
    };
    let result = run(&[]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let save = root.join("saves/bbkemu/A100/flash.bin");
    assert_eq!(fs::metadata(&save).unwrap().len(), 2 << 20);
    fs::write(&save, b"truncated").unwrap();
    assert!(!run(&[]).status.success());
    assert_eq!(fs::read(&save).unwrap(), b"truncated");
    assert!(run(&["--save-dir", "other"]).status.success());
    assert!(root.join("other/bbkemu/A100/flash.bin").is_file());
    assert!(!run(&["--save-dir", "system"]).status.success());
    assert!(!run(&["--save-dir", "system/bbkemu/A100"]).status.success());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 3);
    assert!(fs::read(dir.join("flash.bin"))
        .unwrap()
        .iter()
        .all(|&v| v == 0));
    fs::remove_dir_all(root).unwrap();
}
