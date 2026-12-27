use std::process::Command;

#[test]
fn preview_5988_without_firmware() {
    let dir = std::env::temp_dir().join(format!("bbkemu-preview-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_bbk-emu"))
        .current_dir(&dir)
        .args(["--system-dir", "missing", "-m", "5988", "--frames", "1"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(!dir.join("missing").exists());
    let path = dir.join("output.png");
    let image = image::open(&path).unwrap().into_rgb8();
    let (width, height) = bbkemu_ui::device_size(&bbkemu_core::model::MODEL_5988, 4).unwrap();
    assert_eq!(image.dimensions(), (width as u32, height as u32));
    // The LCD shows the model above the unsupported-model notice.
    let has_ink = |x, y, w, h| {
        image::imageops::crop_imm(&image, x, y, w, h)
            .to_image()
            .pixels()
            .any(|p| p.0.iter().all(|&v| v < 60))
    };
    assert!(has_ink(208, 112, 48, 26));
    for glyph in 0..9 {
        assert!(
            has_ink(136 + glyph * 21, 148, 20, 28),
            "missing status glyph {glyph}"
        );
    }
    assert!(has_ink(30, 350, 400, 150));
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn supported_models_still_require_firmware() {
    let missing = std::env::temp_dir().join(format!("bbkemu-missing-{}", std::process::id()));
    for id in [
        "4980", "4988", "5980", "6988", "7980", "9188", "9288", "9288S", "9288T", "9388", "9588",
        "9688", "A100",
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_bbk-emu"))
            .arg("--system-dir")
            .arg(&missing)
            .args(["-m", id, "--frames", "0", "--output"])
            .arg(missing.with_extension("png"))
            .output()
            .unwrap();
        assert!(
            !result.status.success(),
            "{id} must not fall back to a shell"
        );
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            stderr.contains("firmware") || stderr.contains("nand.bin"),
            "{id}: {stderr}"
        );
    }
}
