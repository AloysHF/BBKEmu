use bbkemu_core::lcd::{Frame, Geometry};
use bbkemu_core::model::{self, BbkModel, MODEL_4980};
use bbkemu_ui::DeviceSkin;

fn main() -> anyhow::Result<()> {
    // First argument selects the shell to render: 4980 (default), 4988 or 7980.
    let id = std::env::args().nth(1).unwrap_or_else(|| "4980".into());
    let model = model::from_id(&id).unwrap_or(&MODEL_4980);
    let skin = DeviceSkin::code(model, 8)?;
    let frame = blank_frame(model);
    let mut output = Vec::new();
    skin.render_into(&frame, None, &mut output);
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

/// A blank frame matching the panel geometry of `model`.
fn blank_frame(model: &BbkModel) -> Frame {
    if model.id == bbkemu_core::model::MODEL_7980.id {
        Frame::blank(bbkemu_core::bbk7980::lcd::geometry())
    } else {
        Frame::blank(Geometry::monochrome(
            bbkemu_core::lcd::LCD_WIDTH,
            bbkemu_core::lcd::LCD_HEIGHT,
        ))
    }
}
