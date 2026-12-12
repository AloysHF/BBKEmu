use bbkemu_core::lcd::{LCD_HEIGHT, LCD_WIDTH};
use bbkemu_core::model::{self, MODEL_4980};
use bbkemu_ui::DeviceSkin;

fn main() -> anyhow::Result<()> {
    // First argument selects the shell to render: 4980 (default) or 4988.
    let id = std::env::args().nth(1).unwrap_or_else(|| "4980".into());
    let model = model::from_id(&id).unwrap_or(&MODEL_4980);
    let skin = DeviceSkin::code(model, 8)?;
    let mut output = Vec::new();
    let blank = [false; LCD_WIDTH * LCD_HEIGHT];
    skin.render_into(&blank, None, &mut output);
    let rgb = bbkemu_ui::render_rgb(&output);
    image::save_buffer(
        format!("skin-preview-{}.png", model.id),
        &rgb,
        skin.width() as u32,
        skin.height() as u32,
        image::ColorType::Rgb8,
    )?;
    println!(
        "wrote skin-preview-{}.png {}x{}",
        model.id,
        skin.width(),
        skin.height()
    );
    Ok(())
}
