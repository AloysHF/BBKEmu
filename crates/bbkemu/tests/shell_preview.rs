use std::process::Command;

use bbkemu_core::model::{from_id, BbkModel};

fn run_in(dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_bbk-emu"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn preview_5988_without_firmware() {
    let dir = std::env::temp_dir().join(format!("bbkemu-preview-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let result = run_in(
        &dir,
        &["--system-dir", "missing", "-m", "5988", "--frames", "1"],
    );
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
fn shell_only_skips_firmware_and_emulation_for_every_model() {
    let root = std::env::temp_dir().join(format!("bbkemu-shell-only-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    for id in [
        "3288", "5988", "4980", "4988", "5980", "9688", "9588", "A100", "T800",
    ] {
        let dir = root.join(id);
        std::fs::create_dir_all(&dir).unwrap();
        let output = format!("{id}.png");
        let result = run_in(
            &dir,
            &[
                "--system-dir",
                "missing",
                "-m",
                id,
                "--shell-only",
                "--frames",
                "0",
                "--cpu-rate",
                "2",
                "--timer-rate",
                "2",
                "--cheat",
                "001234FF",
                "--save-dir",
                "saves",
                "--output",
                &output,
            ],
        );
        assert!(
            result.status.success(),
            "{id}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(!dir.join("missing").exists(), "{id} read the system dir");
        assert!(!dir.join("saves").exists(), "{id} created save data");
        let model: &'static BbkModel = from_id(id).unwrap();
        let image = image::open(dir.join(&output)).unwrap().into_rgb8();
        let (width, height) = bbkemu_ui::device_size(model, 4).unwrap();
        assert_eq!(image.dimensions(), (width as u32, height as u32));
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn shell_only_draws_the_clean_shell_without_the_notice() {
    let dir = std::env::temp_dir().join(format!("bbkemu-shell-blank-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let preview = run_in(
        &dir,
        &["-m", "5988", "--frames", "0", "--output", "preview.png"],
    );
    assert!(preview.status.success());
    let shell = run_in(
        &dir,
        &[
            "-m",
            "5988",
            "--shell-only",
            "--frames",
            "0",
            "--output",
            "shell.png",
        ],
    );
    assert!(
        shell.status.success(),
        "{}",
        String::from_utf8_lossy(&shell.stderr)
    );
    let preview_image = image::open(dir.join("preview.png")).unwrap().into_rgb8();
    let shell_image = image::open(dir.join("shell.png")).unwrap().into_rgb8();
    assert_eq!(preview_image.dimensions(), shell_image.dimensions());
    assert_ne!(
        preview_image.as_raw(),
        shell_image.as_raw(),
        "--shell-only must leave the glass blank instead of showing the notice"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn lcd_only_previews_the_notice_at_panel_scale() {
    let dir = std::env::temp_dir().join(format!("bbkemu-lcd-only-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let model = from_id("5988").unwrap();
    let panel = bbkemu_ui::panel_geometry(model);
    for scale in ["2", "4"] {
        let output = format!("notice{scale}.png");
        let result = run_in(
            &dir,
            &[
                "--system-dir",
                "missing",
                "-m",
                "5988",
                "--scale",
                scale,
                "--lcd-only",
                "--frames",
                "0",
                "--output",
                &output,
            ],
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(!dir.join("missing").exists());
        let image = image::open(dir.join(&output)).unwrap().into_rgb8();
        let factor: u32 = scale.parse().unwrap();
        assert_eq!(
            image.dimensions(),
            (
                (panel.width as u32) * factor,
                (panel.height as u32) * factor
            )
        );
        let ink = model.panel_shades[1];
        let pixel = image::Rgb([
            ((ink >> 16) & 0xFF) as u8,
            ((ink >> 8) & 0xFF) as u8,
            (ink & 0xFF) as u8,
        ]);
        assert!(
            image.pixels().any(|p| *p == pixel),
            "the preview notice must be drawn as the screen"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn lcd_only_draws_the_notice_without_firmware_on_emulated_models() {
    let dir = std::env::temp_dir().join(format!("bbkemu-lcd-firmware-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for id in ["4980", "7980", "9588", "A100"] {
        let model = from_id(id).unwrap();
        let panel = bbkemu_ui::panel_geometry(model);
        let output = format!("{id}.png");
        let result = run_in(
            &dir,
            &[
                "--system-dir",
                "missing",
                "-m",
                id,
                "--scale",
                "2",
                "--lcd-only",
                "--frames",
                "0",
                "--output",
                &output,
            ],
        );
        assert!(
            result.status.success(),
            "{id}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(!dir.join("missing").exists(), "{id} read the system dir");
        let image = image::open(dir.join(&output)).unwrap().into_rgb8();
        assert_eq!(
            image.dimensions(),
            ((panel.width as u32) * 2, (panel.height as u32) * 2),
            "{id}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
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
