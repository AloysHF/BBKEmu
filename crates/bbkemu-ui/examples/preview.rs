use bbkemu_core::lcd::{LCD_HEIGHT, LCD_WIDTH};
use bbkemu_ui::DeviceSkin;

fn main() -> anyhow::Result<()> {
    let skin = DeviceSkin::code(8)?;
    let mut output = Vec::new();
    let blank = [false; LCD_WIDTH * LCD_HEIGHT];
    skin.render_into(&blank, None, &mut output);
    let rgb = bbkemu_ui::render_rgb(&output);
    image::save_buffer(
        "skin-preview.png",
        &rgb,
        skin.width() as u32,
        skin.height() as u32,
        image::ColorType::Rgb8,
    )?;
    println!("wrote skin-preview.png {}x{}", skin.width(), skin.height());
    Ok(())
}
