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

/// Shared layout of the modern 7-series clamshells (757/758/759/767/768):
/// a bezel with an eight-digit strip, a chrome hinge, a silver deck and four
/// rows of ten rounded-rectangle keys. Model modules supply the measured
/// rectangles, palettes, key styles and printed legends.
#[allow(dead_code)]
pub(super) struct Modern {
    pub(super) outer: &'static [(i32, i32)],
    pub(super) rim: &'static [(i32, i32)],
    pub(super) inner: &'static [(i32, i32)],
    pub(super) edge: u32,
    pub(super) rim_top: u32,
    pub(super) rim_bottom: u32,
    pub(super) face_top: u32,
    pub(super) face_bottom: u32,
    pub(super) bezel: Rect,
    pub(super) bezel_radius: usize,
    pub(super) bezel_top: u32,
    pub(super) bezel_bottom: u32,
    pub(super) glass: Rect,
    pub(super) glass_top: u32,
    pub(super) glass_bottom: u32,
    pub(super) glass_edge: u32,
    pub(super) digit_y: i32,
    pub(super) digit_x0: i32,
    pub(super) digit_step: i32,
    pub(super) digit_ink: u32,
    pub(super) hinge: Rect,
    pub(super) hinge_top: u32,
    pub(super) hinge_bottom: u32,
    pub(super) cap_top: u32,
    pub(super) cap_bottom: u32,
    pub(super) cap_x: [i32; 2],
    pub(super) cap_w: usize,
    pub(super) deck: Rect,
    pub(super) deck_top: u32,
    pub(super) deck_bottom: u32,
    pub(super) key_y: [i32; 4],
    pub(super) key_x0: i32,
    pub(super) key_step: i32,
    pub(super) key_w: i32,
    pub(super) key_h: i32,
    pub(super) key_radius: usize,
    pub(super) dark: CapStyle,
    pub(super) accent: CapStyle,
    pub(super) light: CapStyle,
    pub(super) key_rim: u32,
}

/// One key legend on a modern 7-series keyboard: printed face, secondary
/// superscript and which cap style to paint.
#[allow(dead_code)]
pub(super) struct Legend {
    pub(super) code: BbkKey,
    pub(super) label: &'static str,
    pub(super) sup: &'static str,
    pub(super) style: u8,
    pub(super) ink: u32,
    pub(super) sup_ink: u32,
}

/// Draw the common body, bezel, glass, digits, hinge, deck and four key rows.
/// `rows` holds four slices of ten legends each.
#[allow(dead_code)]
pub(super) fn modern(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    spec: &Modern,
    rows: [&[Legend]; 4],
) {
    modern_with(canvas, keys, spec, rows, false);
}

/// Body, bezel, glass, digit strip, hinge and deck — everything above the key
/// rows. Models with a non-standard legend layout draw their own rows.
pub(super) fn chassis(canvas: &mut Canvas, spec: &Modern) {
    body(
        canvas,
        spec.outer,
        spec.rim,
        spec.inner,
        spec.edge,
        spec.rim_top,
        spec.rim_bottom,
        spec.face_top,
        spec.face_bottom,
    );
    canvas.rounded_vgrad(
        spec.bezel,
        spec.bezel_radius,
        spec.bezel_top,
        spec.bezel_bottom,
    );
    canvas.rounded_ring(spec.bezel, spec.bezel_radius, 3, spec.edge);
    canvas.rounded_vgrad(spec.glass, 4, spec.glass_top, spec.glass_bottom);
    canvas.rounded_ring(spec.glass, 4, 2, spec.glass_edge);
    for i in 1..=8 {
        let x = spec.digit_x0 + (i - 1) * spec.digit_step;
        canvas.text_centered(&i.to_string(), x, spec.digit_y, 30, spec.digit_ink);
    }

    canvas.rounded_vgrad(spec.hinge, 12, spec.hinge_top, spec.hinge_bottom);
    canvas.rounded_ring(spec.hinge, 12, 3, spec.edge);
    for x in spec.cap_x {
        canvas.rounded_vgrad(
            Rect {
                x: x as usize,
                y: spec.hinge.y + 2,
                width: spec.cap_w,
                height: spec.hinge.height - 4,
            },
            10,
            spec.cap_top,
            spec.cap_bottom,
        );
    }
    canvas.fill(
        Rect {
            x: spec.hinge.x + spec.hinge.width / 2 - 4,
            y: spec.hinge.y,
            width: 8,
            height: spec.hinge.height,
        },
        0x0024_2629,
    );

    canvas.rounded_vgrad(spec.deck, 36, spec.rim_top, spec.rim_bottom);
    canvas.rounded_vgrad(
        Rect {
            x: spec.deck.x + 8,
            y: spec.deck.y + 6,
            width: spec.deck.width - 16,
            height: spec.deck.height - 12,
        },
        32,
        spec.deck_top,
        spec.deck_bottom,
    );
}

/// The same layout, with circular oval caps instead of rounded rectangles
/// (used by the BA777).
pub(super) fn modern_with(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    spec: &Modern,
    rows: [&[Legend]; 4],
    oval: bool,
) {
    chassis(canvas, spec);
    for (row, (items, y)) in rows.iter().zip(spec.key_y.iter()).enumerate() {
        for (col, item) in items.iter().enumerate() {
            if item.style == 255 {
                continue;
            }
            let x = spec.key_x0 + col as i32 * spec.key_step;
            let look = match item.style {
                1 => spec.accent,
                2 | 3 => spec.light,
                _ => spec.dark,
            };
            if oval {
                canvas.ellipse(
                    x,
                    *y,
                    (spec.key_w + 4) / 2,
                    (spec.key_h + 4) / 2,
                    spec.key_rim,
                );
                cap(canvas, x, *y, spec.key_w, spec.key_h, look);
                if !item.label.is_empty() {
                    canvas.text_centered(item.label, x, *y, 30, item.ink);
                }
                add_key(keys, item.code, x, *y, spec.key_w, spec.key_h);
            } else {
                rounded_key(
                    canvas,
                    keys,
                    item.code,
                    x,
                    *y,
                    spec.key_w,
                    spec.key_h,
                    spec.key_radius,
                    look,
                    spec.key_rim,
                    item.label,
                    32,
                    item.ink,
                );
            }
            if !item.sup.is_empty() {
                let sy = if row == 0 { *y - 30 } else { *y - 34 };
                canvas.text_centered(item.sup, x + 26, sy, 18, item.sup_ink);
            }
        }
    }
}
