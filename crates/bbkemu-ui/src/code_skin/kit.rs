//! Shared drawing kit for the reference-measured shells.
//!
//! Every shell in this family is a rounded body with a bezelled glass and a
//! keyboard deck whose keys are laid out in rows. The kit keeps the shared
//! drawing primitives and row helpers here so each model module only carries
//! its own measured rectangles, palette and key layout.

use bbkemu_core::input::BbkKey;

use super::{add_key, cap, round_cap, Canvas, CapStyle, KeyRegion, Rect};

/// A clickable key as described by a model module: source-space centre, size
/// and look. Negative `radius` draws an oval key.
#[derive(Clone, Copy)]
pub(super) struct Cap {
    pub(super) top: u32,
    pub(super) bottom: u32,
    pub(super) edge: u32,
    pub(super) ink: u32,
}

impl Cap {
    pub(super) const fn new(top: u32, bottom: u32, edge: u32, ink: u32) -> Self {
        Self {
            top,
            bottom,
            edge,
            ink,
        }
    }

    fn style(&self) -> CapStyle {
        CapStyle {
            top: self.top,
            bottom: self.bottom,
            edge: self.edge,
        }
    }
}

/// Digit row order as printed on the BBK keypads: 1 2 3 4 5 6 7 8 9 0.
#[allow(dead_code)]
pub(super) const ROW_DIGITS: [BbkKey; 10] = [
    BbkKey::Key1,
    BbkKey::Key2,
    BbkKey::Key3,
    BbkKey::Key4,
    BbkKey::Key5,
    BbkKey::Key6,
    BbkKey::Key7,
    BbkKey::Key8,
    BbkKey::Key9,
    BbkKey::Key0,
];
pub(super) const ROW_QWERTY: [BbkKey; 10] = [
    BbkKey::Q,
    BbkKey::W,
    BbkKey::E,
    BbkKey::R,
    BbkKey::T,
    BbkKey::Y,
    BbkKey::U,
    BbkKey::I,
    BbkKey::O,
    BbkKey::P,
];
pub(super) const ROW_ASDF: [BbkKey; 9] = [
    BbkKey::A,
    BbkKey::S,
    BbkKey::D,
    BbkKey::F,
    BbkKey::G,
    BbkKey::H,
    BbkKey::J,
    BbkKey::K,
    BbkKey::L,
];
pub(super) const ROW_ZXCV: [BbkKey; 7] = [
    BbkKey::Z,
    BbkKey::X,
    BbkKey::C,
    BbkKey::V,
    BbkKey::B,
    BbkKey::N,
    BbkKey::M,
];

/// Body silhouette: vertical gradient plus a thin edge outline.
pub(super) fn body(
    canvas: &mut Canvas,
    rect: Rect,
    corner: usize,
    top: u32,
    bottom: u32,
    edge: u32,
) {
    canvas.rounded_vgrad(rect, corner, top, bottom);
    canvas.rounded_ring(rect, corner, 4, edge);
}

/// Bezel plate with its glass: a rounded frame, a black outline and the
/// unpowered panel gradient inside.
#[allow(clippy::too_many_arguments)]
pub(super) fn screen(
    canvas: &mut Canvas,
    bezel: Rect,
    bezel_corner: usize,
    bezel_color: u32,
    bezel_edge: u32,
    glass: Rect,
    glass_corner: usize,
    glass_top: u32,
    glass_bottom: u32,
) {
    canvas.rounded(bezel, bezel_corner, bezel_color);
    canvas.rounded_ring(bezel, bezel_corner, 5, bezel_edge);
    canvas.rounded_vgrad(glass, glass_corner, glass_top, glass_bottom);
}

/// One key cap with an optional centred legend, registered for hit testing.
#[allow(clippy::too_many_arguments)]
pub(super) fn key(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    code: BbkKey,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    radius: i32,
    look: &Cap,
    label: &str,
    label_size: u8,
) {
    if radius < 0 {
        cap(canvas, x, y, width, height, look.style());
    } else {
        round_cap(canvas, x, y, width, height, radius as usize, look.style());
    }
    if !label.is_empty() {
        canvas.text_centered(label, x, y, label_size, look.ink);
    }
    add_key(keys, code, x, y, width, height);
}

/// A row of evenly spaced keys between `x0` and `x1` (source space). `labels`
/// and `codes` must be the same length.
#[allow(clippy::too_many_arguments)]
pub(super) fn row(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    y: i32,
    x0: i32,
    x1: i32,
    height: i32,
    radius: i32,
    look: &Cap,
    labels: &[&str],
    codes: &[BbkKey],
    label_size: u8,
) {
    let count = labels.len().min(codes.len());
    if count == 0 {
        return;
    }
    let step = (x1 - x0) / count as i32;
    let width = step * 84 / 100;
    for index in 0..count {
        let x = x0 + step * index as i32 + step / 2;
        key(
            canvas,
            keys,
            codes[index],
            x,
            y,
            width,
            height,
            radius,
            look,
            labels[index],
            label_size,
        );
    }
}

/// Centred printed text on the shell (brand, model number, captions).
pub(super) fn text(canvas: &mut Canvas, text: &str, x: i32, y: i32, size: u8, color: u32) {
    canvas.text_centered(text, x, y, size, color);
}
