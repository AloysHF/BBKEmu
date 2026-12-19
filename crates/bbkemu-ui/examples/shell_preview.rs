//! Render a device shell to PNG so a skin can be compared against its
//! reference photo without starting a frontend.
//!
//! Usage: `shell_preview <out-dir> [scale] [model-id...]`

use bbkemu_core::model::{from_id, MODEL_4980, MODEL_4988, MODEL_7980};
use bbkemu_ui::{device_size, render_rgb, DeviceSkin};

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| ".".to_string());
    let scale: u32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(2);
    let ids: Vec<String> = args.collect();
    std::fs::create_dir_all(&out).expect("create output directory");

    if ids.is_empty() {
        for model in [&MODEL_4980, &MODEL_4988, &MODEL_7980] {
            let skin = DeviceSkin::code(model, scale).expect("skin");
            write(&out, model.id, &skin, scale);
        }

        let skin = DeviceSkin::shell_9588(scale).expect("9588 skin");
        write(&out, "9588", &skin, scale);

        let skin = DeviceSkin::shell_9388(scale).expect("9388 skin");
        write(&out, "9388", &skin, scale);
    } else {
        for id in &ids {
            let model = from_id(id).unwrap_or_else(|| panic!("unknown model {id}"));
            let skin = DeviceSkin::code(model, scale).expect("skin");
            write(&out, id, &skin, scale);
        }
    }
}

fn write(dir: &str, id: &str, skin: &DeviceSkin, scale: u32) {
    let panel = skin.panel();
    let frame = bbkemu_core::lcd::Frame::blank(panel);
    let mut pixels = Vec::new();
    skin.render_into_code(&frame, None, &mut pixels);
    let path = format!("{dir}/shell-{id}.png");
    let image = image::RgbImage::from_raw(
        skin.width() as u32,
        skin.height() as u32,
        render_rgb(&pixels),
    )
    .expect("shell buffer");
    image.save(&path).expect("write png");
    println!(
        "{id}: {}x{} (scale {scale}) -> {path}",
        skin.width(),
        skin.height()
    );
    let _ = device_size;
}
