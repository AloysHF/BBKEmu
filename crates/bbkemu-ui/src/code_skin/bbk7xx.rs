//! Shared primitives for the code-drawn 7-series clamshells.
//!
//! Each model module supplies its own measured silhouette, palette, glass and
//! key layout; the drawing steps common to the whole family live here.

use bbkemu_core::input::BbkKey;

use super::{add_key, cap, round_cap, Canvas, CapStyle, KeyRegion, Rect};

/// Chrome-rimmed clamshell silhouette from three concentric traced outlines.
#[allow(clippy::too_many_arguments)]
pub(super) fn body(
    canvas: &mut Canvas,
    outer: &[(i32, i32)],
    rim: &[(i32, i32)],
    inner: &[(i32, i32)],
    edge: u32,
    rim_top: u32,
    rim_bottom: u32,
    face_top: u32,
    face_bottom: u32,
) {
    canvas.poly_vgrad(outer, edge, edge);
    canvas.poly_vgrad(rim, rim_top, rim_bottom);
    canvas.poly_vgrad(inner, face_top, face_bottom);
}

/// A printed oval key with a bright rim, dark outline, gradient face and legend.
#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
pub(super) fn oval(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    code: BbkKey,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    look: CapStyle,
    rim: u32,
    label: &str,
    size: u8,
    ink: u32,
) {
    canvas.ellipse(x, y, w / 2 + 2, h / 2 + 2, rim);
    cap(canvas, x, y, w, h, look);
    if !label.is_empty() {
        canvas.text_centered(label, x, y, size, ink);
    }
    add_key(keys, code, x, y, w, h);
}

/// A rounded-rectangle key with a bright printed rim.
#[allow(clippy::too_many_arguments)]
pub(super) fn rounded_key(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    code: BbkKey,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    radius: usize,
    look: CapStyle,
    rim: u32,
    label: &str,
    size: u8,
    ink: u32,
) {
    let rect = Rect::centered(x as usize, y as usize, (w + 4) as usize, (h + 4) as usize);
    canvas.rounded(rect, radius + 2, rim);
    round_cap(canvas, x, y, w, h, radius, look);
    if !label.is_empty() {
        canvas.text_centered(label, x, y, size, ink);
    }
    add_key(keys, code, x, y, w, h);
}

/// Dotted circular speaker grille with a chrome bezel.
#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
pub(super) fn speaker(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    r: i32,
    top: u32,
    bottom: u32,
    edge: u32,
    hole: u32,
    holes: &[(i32, i32)],
) {
    canvas.ellipse(cx, cy, r + 2, r + 2, edge);
    canvas.ellipse_vgrad(cx, cy, r, r, top, bottom);
    canvas.ellipse_ring(cx, cy, r + 1, r + 1, 2, edge);
    for &(x, y) in holes {
        canvas.ellipse(x, y, 6, 6, hole);
    }
}

/// Simple chrome hinge barrel with bright end caps and two dark tabs.
#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
pub(super) fn hinge(
    canvas: &mut Canvas,
    rect: Rect,
    top: u32,
    bottom: u32,
    edge: u32,
    cap_top: u32,
    cap_bottom: u32,
    tab_x: [i32; 2],
) {
    canvas.rounded_vgrad(rect, 12, top, bottom);
    canvas.rounded_ring(rect, 12, 3, edge);
    for x in tab_x {
        canvas.rounded_vgrad(
            Rect {
                x: x as usize,
                y: rect.y + 2,
                width: 84,
                height: rect.height - 4,
            },
            10,
            cap_top,
            cap_bottom,
        );
    }
    canvas.fill(
        Rect {
            x: rect.x + rect.width / 2 - 4,
            y: rect.y,
            width: 8,
            height: rect.height,
        },
        0x0024_2629,
    );
}
