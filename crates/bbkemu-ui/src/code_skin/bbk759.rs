//! Code-drawn BBK BA759 shell.
//!
//! Coordinates are measured on res/759.png (1104x1380): a clamshell whose lid
//! face shades darker towards its edges, a charcoal screen bezel framed by a
//! bright chrome band, teal function ovals, pale-green F circles and chips,
//! diamond arrow keys and four rows of steel-blue letter keys.

use bbkemu_core::input::BbkKey;

use super::{add_key, cap, round_cap, Canvas, CapStyle, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1104, 1380);
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 0,
    width: 1104,
    height: 1380,
};
pub(super) const GLASS: Rect = Rect {
    x: 212,
    y: 152,
    width: 654,
    height: 335,
};
pub(super) const COLOUR: bool = false;

const BODY_OUTER: &[(i32, i32)] = &[
    (516, -4),
    (137, 21),
    (40, 45),
    (19, 69),
    (6, 117),
    (5, 624),
    (6, 648),
    (18, 672),
    (6, 720),
    (2, 841),
    (3, 1299),
    (34, 1347),
    (158, 1372),
    (415, 1383),
    (636, 1383),
    (928, 1371),
    (1069, 1347),
    (1100, 1299),
    (1103, 914),
    (1097, 720),
    (1085, 672),
    (1097, 624),
    (1096, 117),
    (1083, 69),
    (1063, 45),
    (960, 21),
    (560, -4),
];
const BODY_RIM: &[(i32, i32)] = &[
    (516, 14),
    (146, 36),
    (51, 59),
    (31, 83),
    (19, 130),
    (23, 625),
    (24, 648),
    (36, 672),
    (24, 718),
    (19, 835),
    (15, 1285),
    (22, 1302),
    (32, 1322),
    (44, 1333),
    (75, 1344),
    (110, 1352),
    (166, 1356),
    (418, 1365),
    (633, 1365),
    (919, 1356),
    (1024, 1352),
    (1058, 1333),
    (1076, 1322),
    (1082, 1302),
    (1088, 1286),
    (1086, 906),
    (1079, 718),
    (1067, 672),
    (1079, 625),
    (1083, 130),
    (1070, 82),
    (1051, 59),
    (950, 36),
    (559, 14),
];
const BODY_INNER: &[(i32, i32)] = &[
    (516, 21),
    (158, 42),
    (63, 63),
    (44, 87),
    (33, 133),
    (29, 626),
    (30, 648),
    (42, 671),
    (30, 717),
    (25, 831),
    (17, 1276),
    (24, 1299),
    (38, 1317),
    (45, 1321),
    (70, 1332),
    (92, 1335),
    (130, 1341),
    (166, 1343),
    (420, 1351),
    (631, 1351),
    (913, 1343),
    (970, 1341),
    (1012, 1335),
    (1051, 1322),
    (1072, 1317),
    (1079, 1299),
    (1082, 1277),
    (1079, 901),
    (1071, 717),
    (1059, 671),
    (1071, 626),
    (1078, 136),
    (1066, 90),
    (1047, 63),
    (947, 42),
    (559, 21),
];

const INK: u32 = 0x001A_1C20;
const WHITE: u32 = 0x00F2_F5F5;
const BLUE: u32 = 0x000A_2898;
const CAPTION: u32 = 0x0033_363A;
const CAPTION_INK: u32 = 0x0024_262A;
const CHIP_INK: u32 = 0x0033_3D2E;

const DARK: CapStyle = CapStyle {
    top: 0x0052_89B0,
    bottom: 0x0002_3B5C,
    edge: 0x000A_2336,
};
const ACCENT: CapStyle = CapStyle {
    top: 0x00DC_E8BE,
    bottom: 0x00B2_CA9A,
    edge: 0x002A_4428,
};
const POWER: CapStyle = CapStyle {
    top: 0x00FC_D6D4,
    bottom: 0x00F0_9EA0,
    edge: 0x003F_1418,
};
const TEAL: CapStyle = CapStyle {
    top: 0x0044_B1BF,
    bottom: 0x0014_A0AB,
    edge: 0x0006_383E,
};
const CYAN: CapStyle = CapStyle {
    top: 0x006D_CAEC,
    bottom: 0x0034_B2DB,
    edge: 0x001A_4C7C,
};

const FACE_BASE: u32 = 0x00C2_D3D4;
const FACE_SIDE: u32 = 0x00A6_B4B6;
const FACE_TOP: u32 = 0x0047_5657;

const KEY_W: i32 = 80;
const KEY_H: i32 = 63;
const KEY_X0: i32 = 98;
const KEY_STEP: i32 = 101;
const KEY_Y: [i32; 4] = [1006, 1096, 1186, 1278];

/// Inner-lid top boundary as `(x, y)` control points, used by the face
/// shading to darken a band under the top rim.
const TOP_CURVE: [(i32, i32); 10] = [
    (33, 133),
    (44, 87),
    (63, 63),
    (158, 42),
    (516, 21),
    (559, 21),
    (947, 42),
    (1047, 63),
    (1066, 90),
    (1078, 136),
];

fn lerp(first: u32, second: u32, weight: u32) -> u32 {
    let (r1, g1, b1) = ((first >> 16) & 0xFF, (first >> 8) & 0xFF, first & 0xFF);
    let (r2, g2, b2) = ((second >> 16) & 0xFF, (second >> 8) & 0xFF, second & 0xFF);
    let mix = |a: u32, b: u32| (a * (255 - weight) + b * weight) / 255;
    (mix(r1, r2) << 16) | (mix(g1, g2) << 8) | mix(b1, b2)
}

/// Scanline polygon fill whose colour is resolved per run as `f(x, y)`.
fn fill_poly_shaded(canvas: &mut Canvas, points: &[(i32, i32)], f: impl Fn(i32, i32) -> u32) {
    let mut top = i32::MAX;
    let mut bottom = i32::MIN;
    for &(_, y) in points {
        top = top.min(y);
        bottom = bottom.max(y);
    }
    for y in top.max(0)..=bottom {
        let mut xs: Vec<i32> = Vec::new();
        for i in 0..points.len() {
            let (x0, y0) = points[i];
            let (x1, y1) = points[(i + 1) % points.len()];
            if (y0 <= y && y1 > y) || (y1 <= y && y0 > y) {
                let t = (y - y0) as f32 / (y1 - y0) as f32;
                xs.push(x0 + ((x1 - x0) as f32 * t).round() as i32);
            }
        }
        xs.sort_unstable();
        for pair in xs.chunks(2) {
            if pair.len() == 2 {
                let (xa, xb) = (pair[0].max(0), pair[1].max(0));
                // Evaluate the shade function over short sub-runs so the
                // colour varies horizontally instead of collapsing to the
                // single value at the run midpoint.
                let mut x = xa;
                while x < xb {
                    let xe = (x + 16).min(xb);
                    if xe > x {
                        canvas.fill(
                            Rect {
                                x: x as usize,
                                y: y.max(0) as usize,
                                width: (xe - x) as usize,
                                height: 1,
                            },
                            f((x + xe) / 2, y),
                        );
                    }
                    x = xe;
                }
            }
        }
    }
}

fn top_curve_y(x: i32) -> i32 {
    let x = x.clamp(TOP_CURVE[0].0, TOP_CURVE[TOP_CURVE.len() - 1].0);
    for w in TOP_CURVE.windows(2) {
        let ((xa, ya), (xb, yb)) = (w[0], w[1]);
        if x >= xa && x <= xb {
            return ya + (yb - ya) * (x - xa) / (xb - xa).max(1);
        }
    }
    TOP_CURVE[0].1
}

/// Lid (and shell) face colour: bright centre with a darker border zone that
/// hugs the silhouette, deepest under the top rim.
fn face_color(x: i32, y: i32) -> u32 {
    let left = x - 29;
    let right = 1082 - x;
    let side = left.min(right).clamp(0, 12);
    let top = (y - top_curve_y(x)).clamp(0, 34);
    let top_col = lerp(FACE_TOP, FACE_BASE, (top * 255 / 34) as u32);
    let side_col = lerp(FACE_SIDE, FACE_BASE, (side * 255 / 12) as u32);
    // Keep whichever contribution is still darker so the top shading runs
    // its full falloff while the side border keeps its own band.
    let lum = |c: u32| ((c >> 16) & 0xFF) + ((c >> 8) & 0xFF) + (c & 0xFF);
    if lum(top_col) <= lum(side_col) {
        top_col
    } else {
        side_col
    }
}

/// A letter key: soft drop shadow, near-black rim and a steel-blue face.
/// The reference keys grow slightly taller towards the bottom rows.
fn key_cap(canvas: &mut Canvas, x: i32, y: i32, look: CapStyle) {
    let kh = if y > 1240 {
        67
    } else if y > 1150 {
        65
    } else {
        KEY_H
    };
    let shadow = Rect {
        x: (x - KEY_W / 2 - 3).max(0) as usize,
        y: (y - kh / 2 + 5).max(0) as usize,
        width: (KEY_W + 6) as usize,
        height: (kh + 2) as usize,
    };
    canvas.rounded(shadow, 16, 0x00C8_CBC6);
    let rim = Rect {
        x: (x - KEY_W / 2 - 1).max(0) as usize,
        y: (y - kh / 2 - 1).max(0) as usize,
        width: (KEY_W + 2) as usize,
        height: (kh + 2) as usize,
    };
    canvas.rounded(rim, 17, 0x000C_3456);
    round_cap(canvas, x, y, KEY_W - 10, kh - 12, 12, look);
    if look.top == DARK.top {
        // Measured two-band face: a bright crown that falls off steeply
        // within the top 40% and a dark body below it.
        canvas.rounded_corners_vgrad(
            Rect {
                x: (x - 36).max(0) as usize,
                y: (y - 27).max(0) as usize,
                width: 72,
                height: 22,
            },
            [12, 12, 0, 0],
            0x0067_8AB1,
            0x0014_5782,
        );
        canvas.rounded_corners_vgrad(
            Rect {
                x: (x - 36).max(0) as usize,
                y: (y - 5).max(0) as usize,
                width: 72,
                height: 32,
            },
            [0, 0, 12, 12],
            0x0014_5782,
            0x0002_365A,
        );
    }
}

fn add_rect_key(keys: &mut Vec<KeyRegion>, code: BbkKey, x: i32, y: i32) {
    add_key(keys, code, x, y, KEY_W, KEY_H);
}

/// Main letter on the left half of a key face.
fn key_letter(canvas: &mut Canvas, text: &str, x: i32, y: i32, size: u8, ink: u32) {
    canvas.text_centered_bold(text, x - 17, y, size, ink, 2, 1);
}

/// Secondary function printed next to the letter.
fn key_func(canvas: &mut Canvas, text: &str, x: i32, y: i32, size: u8, ink: u32) {
    canvas.text_centered_bold(text, x + 17, y, size, ink, 2, 1);
}

/// Pale-green oval chip carrying a digit or mark.
fn chip(canvas: &mut Canvas, x: i32, y: i32, label: &str, size: u8, ink: u32) {
    canvas.ellipse(x, y, 21, 26, 0x009A_B284);
    canvas.ellipse_vgrad(x, y, 20, 25, 0x00D9_E5BE, 0x00B8_D098);
    if !label.is_empty() {
        canvas.text_centered_bold(label, x, y, size, ink, 1, 1);
    }
}

/// Pale-green rounded-square chip (the zero and the dotted blank).
fn chip_roundrect(canvas: &mut Canvas, x: i32, y: i32, label: &str, size: u8, ink: u32) {
    let rect = Rect {
        x: (x - 15).max(0) as usize,
        y: (y - 24).max(0) as usize,
        width: 30,
        height: 44,
    };
    canvas.rounded(rect, 10, 0x00A8_BC8C);
    canvas.rounded_vgrad(
        Rect {
            x: rect.x + 2,
            y: rect.y + 2,
            width: 26,
            height: 40,
        },
        8,
        0x00CB_E7B4,
        0x00BC_DAA6,
    );
    if !label.is_empty() {
        canvas.text_centered_bold(label, x, y, size, ink, 1, 1);
    }
}

/// Hand-drawn division sign (the font glyph renders too faint).
fn divide_sign(canvas: &mut Canvas, x: i32, y: i32, ink: u32) {
    canvas.line(x - 9, y, x + 9, y, 4, ink);
    canvas.ellipse(x, y - 6, 3, 3, ink);
    canvas.ellipse(x, y + 6, 3, 3, ink);
}

/// Dark navy square chip (the `xʸ` key). The superscript y is drawn by hand
/// because the font's modifier-letter glyph renders poorly at small sizes.
fn navy_chip(canvas: &mut Canvas, x: i32, y: i32) {
    let rect = Rect {
        x: (x - 21).max(0) as usize,
        y: (y - 19).max(0) as usize,
        width: 42,
        height: 38,
    };
    canvas.rounded(rect, 6, 0x0006_1C34);
    canvas.rounded_vgrad(
        Rect {
            x: rect.x + 1,
            y: rect.y + 1,
            width: 40,
            height: 36,
        },
        5,
        0x000C_3A62,
        0x000A_3359,
    );
    canvas.text_centered_bold("x", x - 7, y + 1, 22, WHITE, 1, 1);
    canvas.text_centered_bold("y", x + 8, y - 9, 14, WHITE, 1, 1);
}

/// Two characters stacked vertically.
fn vtext(canvas: &mut Canvas, text: &str, x: i32, y: i32, size: u8, ink: u32) {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() == 2 {
        canvas.text_centered(&chars[0].to_string(), x, y - 15, size, ink);
        canvas.text_centered(&chars[1].to_string(), x, y + 15, size, ink);
    } else {
        canvas.text_centered(text, x, y, size, ink);
    }
}

/// A shield-shaped navigation key measured from the reference: a rounded
/// tip pointing outward, straight diagonal flanks, short parallel sides
/// and a broad rounded trailing edge.
#[allow(clippy::too_many_arguments)]
fn diamond_key(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    code: BbkKey,
    x: i32,
    y: i32,
    hw: i32,
    hh: i32,
    dir: (i32, i32),
) {
    let (dx, dy) = dir;
    let perp = (dy, -dx);
    // Half outline in (along, across) unit pairs; across >= 0 side only.
    let half: [(f32, f32); 16] = [
        (1.00, 0.00),
        (0.94, 0.14),
        (0.76, 0.28),
        (0.59, 0.42),
        (0.41, 0.57),
        (0.24, 0.71),
        (0.06, 0.86),
        (-0.10, 0.96),
        (-0.30, 1.00),
        (-0.50, 1.00),
        (-0.62, 0.97),
        (-0.74, 0.87),
        (-0.85, 0.68),
        (-0.93, 0.44),
        (-0.98, 0.20),
        (-1.00, 0.00),
    ];
    let outline = |grow: i32| -> Vec<(i32, i32)> {
        let ah = (hh + grow) as f32;
        let aw = (hw + grow) as f32;
        let mut pts: Vec<(i32, i32)> = Vec::with_capacity(30);
        let mut push = |a: f32, b: f32| {
            let along = (a * ah).round() as i32;
            let across = (b * aw).round() as i32;
            pts.push((
                x + dx * along + perp.0 * across,
                y + dy * along + perp.1 * across,
            ));
        };
        for &(a, b) in half.iter() {
            push(a, b);
        }
        for i in (1..half.len() - 1).rev() {
            let (a, b) = half[i];
            push(a, -b);
        }
        pts
    };
    canvas.poly(&outline(4), 0x0012_212E);
    canvas.poly(&outline(2), 0x0019_3E54);
    canvas.poly_vgrad(&outline(-3), 0x0036_7CAC, 0x000D_4A74);
    // Bold arrow: wide head close to the tip plus a short thick stem.
    let tip = (x + dx * hh * 92 / 100, y + dy * hh * 92 / 100);
    let base = (x - dx * hh * 6 / 100, y - dy * hh * 6 / 100);
    canvas.line(
        base.0,
        base.1,
        x - dx * hh * 60 / 100,
        y - dy * hh * 60 / 100,
        8,
        WHITE,
    );
    let wing = 13;
    canvas.poly(
        &[
            tip,
            (base.0 + perp.0 * wing, base.1 + perp.1 * wing),
            (base.0 - perp.0 * wing, base.1 - perp.1 * wing),
        ],
        WHITE,
    );
    let (kw, kh) = if dx != 0 {
        (hh * 2, hw * 2)
    } else {
        (hw * 2, hh * 2)
    };
    add_key(keys, code, x, y, kw, kh);
}

/// `sin⁻¹`-style caption: the word, a thin raised bar and a superscript one.
fn inverse_caption(canvas: &mut Canvas, word: &str, x: i32) {
    let cx = x - 6;
    canvas.text_centered_bold(word, cx, 956, 28, CAPTION_INK, 2, 1);
    let right = cx + Canvas::text_width(word, 28) / 2;
    canvas.line(right + 2, 940, right + 11, 940, 3, CAPTION_INK);
    canvas.text_centered_bold("1", right + 15, 946, 22, CAPTION_INK, 1, 1);
}

/// Base text with a small raised trailing superscript.
fn sup_caption(canvas: &mut Canvas, base: &str, sup: &str, cx: i32, y: i32, size: u8) {
    let ssize = size - 10;
    let bw = Canvas::text_width(base, size);
    let sw = Canvas::text_width(sup, ssize);
    let left = cx - (bw + sw + 1) / 2;
    canvas.text_centered_bold(base, left + bw / 2, y, size, CAPTION_INK, 2, 1);
    canvas.text_centered_bold(
        sup,
        left + bw + sw / 2 + 1,
        y - size as i32 * 2 / 5,
        ssize,
        CAPTION_INK,
        2,
        1,
    );
}

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(80);

    // 1. Shell: dark edge, gray rim and the edge-shaded face.
    canvas.poly_vgrad(BODY_OUTER, 0x00A4_A4AA, 0x00A4_A4AA);
    canvas.poly_vgrad(BODY_RIM, 0x00C2_C2C6, 0x009A_9AA0);
    fill_poly_shaded(canvas, BODY_INNER, face_color);

    // Top latch tab: banded chrome with a dark top edge.
    canvas.rounded_vgrad(
        Rect {
            x: 512,
            y: 0,
            width: 76,
            height: 40,
        },
        10,
        0x00BE_BEC7,
        0x0092_9094,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 512,
            y: 8,
            width: 76,
            height: 22,
        },
        8,
        0x00E8_E9ED,
        0x00E0_E3E7,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 514,
            y: 30,
            width: 72,
            height: 10,
        },
        5,
        0x00AB_A9AD,
        0x0092_8D91,
    );
    // Soft gradient shadow the latch casts on the face below it.
    canvas.ellipse(553, 49, 38, 10, 0x00B2_BCBF);
    canvas.ellipse(553, 52, 22, 5, 0x00AC_B7BA);

    // Large white crescent swoosh printed on the lid; its right part stays
    // hidden behind the charcoal bezel.
    canvas.poly(
        &[
            (58, 494),
            (72, 505),
            (85, 515),
            (100, 522),
            (120, 530),
            (140, 538),
            (160, 546),
            (178, 556),
            (190, 566),
            (192, 574),
            (185, 580),
            (168, 581),
            (148, 579),
            (128, 573),
            (110, 563),
            (95, 551),
            (82, 537),
            (72, 521),
            (62, 505),
        ],
        0x00EF_F2F2,
    );

    // 2. Charcoal screen bezel with the chrome surround band. The reference
    //    bottom corners are much tighter (r~12) than the top ones, so the
    //    r30 corner cut is filled back with lid colour and re-cut small.
    canvas.rounded_vgrad(
        Rect {
            x: 114,
            y: 83,
            width: 874,
            height: 475,
        },
        30,
        0x0076_7678,
        0x006A_686B,
    );
    for (x, radii) in [(114, [0, 0, 0, 12]), (958, [0, 0, 12, 0])] {
        let square = Rect {
            x,
            y: 528,
            width: 30,
            height: 30,
        };
        canvas.fill(square, 0x00C2_D3D4);
        canvas.rounded_corners_vgrad(square, radii, 0x0072_7274, 0x006C_6C6F);
    }

    // 3. Pale-blue inner frame, the LCD and the eight-digit strip.
    canvas.rounded_vgrad(
        Rect {
            x: 184,
            y: 122,
            width: 730,
            height: 414,
        },
        22,
        0x00C4_DCDE,
        0x00B2_CFD3,
    );
    // LCD with a dark seam, an inner top-left shade and an outer bright
    // bevel on the right and bottom (recessed-glass look).
    canvas.rounded(GLASS, 14, 0x0056_5F53);
    canvas.rounded_vgrad(
        Rect {
            x: GLASS.x + 3,
            y: GLASS.y + 3,
            width: GLASS.width - 6,
            height: GLASS.height - 6,
        },
        12,
        0x0098_A292,
        0x0093_9E8E,
    );
    canvas.rounded_vgrad(
        Rect {
            x: GLASS.x + 3,
            y: GLASS.y + 3,
            width: GLASS.width - 6,
            height: 11,
        },
        9,
        0x0080_8878,
        0x0095_9F8E,
    );
    canvas.rounded_vgrad(
        Rect {
            x: GLASS.x + 3,
            y: GLASS.y + 3,
            width: 11,
            height: GLASS.height - 6,
        },
        9,
        0x0080_8878,
        0x0094_9E8E,
    );
    canvas.fill(
        Rect {
            x: GLASS.x + GLASS.width,
            y: GLASS.y,
            width: 3,
            height: GLASS.height + 2,
        },
        0x00CE_E5EB,
    );
    canvas.fill(
        Rect {
            x: GLASS.x,
            y: GLASS.y + GLASS.height,
            width: GLASS.width + 3,
            height: 3,
        },
        0x00DE_F2F8,
    );
    for i in 1..=8 {
        canvas.text_centered(&i.to_string(), 350 + (i - 1) * 65, 515, 32, BLUE);
    }
    // Jump labels printed right of the LCD: F1-F3 on the pale band, the
    // thesaurus words directly on the charcoal bezel.
    for (row, word) in ["同义", "反义", "拼音"].iter().enumerate() {
        let y = 193 + row as i32 * 36;
        canvas.text_centered_bold(&format!("F{}", row + 1), 890, y, 24, BLUE, 2, 1);
        canvas.text_centered_bold(word, 951, y, 22, BLUE, 2, 1);
    }

    // Soft cloud puffs: a large puff left of the brand bar, clusters in
    // the middle and right, and a curl beside the inner frame.
    for &(cx, cy, rx, ry, col) in &[
        (455, 599, 30, 8, 0x00E4_EAEB),
        (483, 597, 62, 10, 0x00E4_EAEB),
        (515, 600, 24, 7, 0x00E4_EAEB),
        (456, 571, 37, 10, 0x00E4_EAEB),
        (738, 568, 54, 7, 0x00E5_EBEC),
        (590, 566, 25, 5, 0x00E4_EAEB),
        (392, 571, 10, 10, 0x00E3_E9EA),
        (58, 508, 24, 20, 0x00D8_E2E4),
        (100, 302, 13, 42, 0x00D8_E2E4),
        (101, 334, 12, 26, 0x00D6_E0E3),
    ] {
        canvas.ellipse(cx, cy, rx, ry, col);
    }
    // Shadow line the screen frame casts on the lid, right across it.
    canvas.fill(
        Rect {
            x: 36,
            y: 583,
            width: 1038,
            height: 4,
        },
        0x0064_6969,
    );

    // 4. Brand bar, framed web address printed on the lid.
    canvas.text_centered_bold("步步高", 136, 609, 40, BLUE, 2, 2);
    canvas.text_centered("电子词典", 270, 606, 26, INK);
    canvas.text_centered("BA759", 366, 608, 22, INK);
    canvas.rounded_vgrad(
        Rect {
            x: 740,
            y: 592,
            width: 287,
            height: 41,
        },
        5,
        0x00D4_DEE2,
        0x00CC_D9DC,
    );
    canvas.rounded_ring(
        Rect {
            x: 740,
            y: 592,
            width: 287,
            height: 41,
        },
        5,
        2,
        0x007E_8CA0,
    );
    canvas.text_centered("http://www.gdbbk.com", 884, 611, 22, 0x000B_1BAB);

    // 5. Hinge: bright metal drums with black top/bottom outlines, a
    //    plain shaft and a ribbed spring barrel over a dark shadow band.
    canvas.line(30, 649, 1074, 649, 3, 0x008F_A2A4);
    // Left drum: bright crown, dark base band, black bottom rim.
    canvas.rounded_vgrad(
        Rect {
            x: 62,
            y: 652,
            width: 176,
            height: 34,
        },
        15,
        0x00D0_D1D5,
        0x00FA_FAFC,
    );
    // Dark end cap on the left of the drum.
    canvas.rounded(
        Rect {
            x: 42,
            y: 656,
            width: 22,
            height: 34,
        },
        10,
        0x008A_8C92,
    );
    canvas.rounded(
        Rect {
            x: 28,
            y: 657,
            width: 20,
            height: 32,
        },
        9,
        0x0054_565C,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 56,
            y: 684,
            width: 184,
            height: 20,
        },
        9,
        0x009C_9EA4,
        0x005A_5C62,
    );
    canvas.fill(
        Rect {
            x: 60,
            y: 702,
            width: 176,
            height: 6,
        },
        0x0014_161A,
    );
    canvas.fill(
        Rect {
            x: 128,
            y: 656,
            width: 108,
            height: 6,
        },
        0x0014_161A,
    );
    canvas.line(130, 662, 130, 700, 3, 0x00A8_AAAE);
    // Shaft.
    canvas.rounded_vgrad(
        Rect {
            x: 244,
            y: 652,
            width: 152,
            height: 34,
        },
        15,
        0x00E6_E7EB,
        0x00BE_BFC4,
    );
    canvas.rounded(
        Rect {
            x: 246,
            y: 686,
            width: 148,
            height: 8,
        },
        4,
        0x0054_565A,
    );
    // Spring barrel.
    canvas.rounded_vgrad(
        Rect {
            x: 400,
            y: 654,
            width: 306,
            height: 27,
        },
        13,
        0x00D4_D5D9,
        0x00FC_FCFE,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 400,
            y: 681,
            width: 306,
            height: 23,
        },
        10,
        0x0084_868C,
        0x0046_4C52,
    );
    for x in (408..700).step_by(7) {
        canvas.line(x, 662, x, 678, 2, 0x00C2_C4C8);
    }
    // Right shaft.
    canvas.rounded_vgrad(
        Rect {
            x: 710,
            y: 652,
            width: 140,
            height: 34,
        },
        15,
        0x00E6_E7EB,
        0x00BE_BFC4,
    );
    canvas.rounded(
        Rect {
            x: 712,
            y: 686,
            width: 136,
            height: 8,
        },
        4,
        0x0078_7C82,
    );
    canvas.fill(
        Rect {
            x: 855,
            y: 660,
            width: 5,
            height: 42,
        },
        0x000A_0C10,
    );
    // Right drum.
    canvas.rounded_vgrad(
        Rect {
            x: 864,
            y: 652,
            width: 172,
            height: 34,
        },
        15,
        0x00D0_D1D5,
        0x00FA_FAFC,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 864,
            y: 684,
            width: 172,
            height: 19,
        },
        9,
        0x009C_9EA4,
        0x005E_6066,
    );
    canvas.fill(
        Rect {
            x: 868,
            y: 701,
            width: 172,
            height: 6,
        },
        0x0022_2428,
    );
    canvas.fill(
        Rect {
            x: 868,
            y: 657,
            width: 100,
            height: 4,
        },
        0x0014_161A,
    );
    canvas.line(970, 662, 970, 699, 3, 0x00A8_AAAE);
    // Dark end cap on the right of the drum.
    canvas.rounded(
        Rect {
            x: 1040,
            y: 656,
            width: 38,
            height: 34,
        },
        14,
        0x0068_6A70,
    );
    canvas.rounded(
        Rect {
            x: 1052,
            y: 657,
            width: 26,
            height: 32,
        },
        12,
        0x0052_545A,
    );

    // 6. Silver deck.
    canvas.rounded_vgrad(
        Rect {
            x: 8,
            y: 708,
            width: 1088,
            height: 662,
        },
        36,
        0x00DC_DDE1,
        0x00C6_C7CC,
    );

    // 7. Caption lines between and above the key rows.
    inverse_caption(canvas, "sin", 99);
    inverse_caption(canvas, "cos", 199);
    inverse_caption(canvas, "tan", 302);
    canvas.text_centered_bold("hyp", 405, 956, 28, CAPTION_INK, 2, 1);
    canvas.text_centered_bold("#", 902, 956, 28, CAPTION_INK, 2, 1);
    canvas.text_centered_bold("@", 1005, 956, 28, CAPTION_INK, 2, 1);
    canvas.text_centered_bold("ON/OFF", 94, 760, 20, CAPTION, 2, 1);
    for &(cap_text, x) in &[
        ("汉英", 196),
        ("记事", 315),
        ("换算", 434),
        ("测验", 556),
        ("其它", 668),
    ] {
        canvas.text_centered_bold(cap_text, x, 754, 26, CAPTION, 2, 1);
    }
    for &(cap_text, x) in &[("插入", 268), ("删除", 390), ("查找", 509), ("修改", 629)] {
        canvas.text_centered_bold(cap_text, x, 846, 22, CAPTION, 2, 1);
    }
    canvas.text_centered_bold("RESET", 916, 765, 20, CAPTION, 2, 1);

    // 8. Function ovals: pink power button and five teal ovals, each with
    //    a thick dark ring.
    canvas.ellipse(91, 816, 34, 37, 0x003F_1418);
    cap(canvas, 91, 816, 60, 66, POWER);
    add_key(&mut keys, BbkKey::OnOff, 91, 816, 60, 66);
    let ovals: [(BbkKey, &str, i32); 5] = [
        (BbkKey::EcSj, "英汉", 197),
        (BbkKey::EcSw, "名片", 317),
        (BbkKey::HomeMenu, "计算", 437),
        (BbkKey::Ce, "提醒", 557),
        (BbkKey::Spk, "时间", 676),
    ];
    for &(code, label, x) in &ovals {
        canvas.ellipse(x, 808, 38, 37, 0x0006_2132);
        cap(canvas, x, 808, 66, 64, TEAL);
        // The reference face settles to a flat dark teal past mid-height.
        canvas.ellipse(x, 814, 33, 22, 0x0012_9EA8);
        canvas.text_centered_bold(label, x, 808, 27, WHITE, 2, 1);
        add_key(&mut keys, code, x, 808, 70, 68);
    }

    // 9. The book-shaped 课程 key and the pale-green F circles.
    // Open book as measured on the reference: two page peaks curling up at
    // the corners, a centre dip on top, a dark outline and a centre tail
    // dipping below the bottom corners.
    let book = |grow: i32| -> Vec<(i32, i32)> {
        vec![
            (100 - grow, 866 - grow),
            (112, 871 - grow / 2),
            (126, 878 - grow),
            (140, 871 - grow / 2),
            (152 + grow, 866 - grow),
            (162 + grow, 870 - grow),
            (166 + grow, 898),
            (159 + grow, 925),
            (126, 939 + grow),
            (93 - grow, 925),
            (86 - grow, 898),
            (90 - grow, 870 - grow),
        ]
    };
    canvas.poly(&book(5), 0x0014_3548);
    let book_face = book(0);
    canvas.poly_vgrad(&book_face, 0x0054_BCD8, 0x002E_9CC0);
    canvas.text_centered_bold("课程", 126, 899, 24, WHITE, 1, 1);
    add_key(&mut keys, BbkKey::Dlg, 126, 902, 84, 78);
    let fkeys: [(BbkKey, &str, i32); 4] = [
        (BbkKey::Key1, "F1", 264),
        (BbkKey::Key2, "F2", 384),
        (BbkKey::Key3, "F3", 505),
        (BbkKey::Key4, "F4", 625),
    ];
    for &(code, label, x) in &fkeys {
        canvas.ellipse(x, 901, 38, 38, 0x00E3_E7E2);
        canvas.ellipse(x, 901, 35, 35, 0x000D_291F);
        cap(canvas, x, 901, 62, 62, ACCENT);
        canvas.text_centered_bold(label, x, 901, 28, 0x001A_2C34, 2, 1);
        add_key(&mut keys, code, x, 901, 70, 70);
    }

    // 10. Shield arrow pad, triangle pager keys and the RESET hole.
    diamond_key(canvas, &mut keys, BbkKey::Up, 815, 808, 33, 27, (0, -1));
    diamond_key(canvas, &mut keys, BbkKey::Left, 746, 860, 36, 24, (-1, 0));
    diamond_key(canvas, &mut keys, BbkKey::Right, 885, 860, 37, 24, (1, 0));
    diamond_key(canvas, &mut keys, BbkKey::Down, 815, 911, 34, 27, (0, 1));
    // Up pager triangle: drop shadow, navy outline, blue face, white bird.
    canvas.poly(&[(1005, 772), (1050, 855), (960, 855)], 0x00A2_A4A9);
    canvas.poly(&[(1005, 776), (1046, 852), (966, 852)], 0x0012_2838);
    canvas.poly_vgrad(
        &[(1005, 783), (1041, 847), (971, 847)],
        0x002E_6390,
        0x000C_4A70,
    );
    canvas.poly(&[(1005, 804), (1027, 833), (1005, 824), (983, 833)], WHITE);
    add_key(&mut keys, BbkKey::PgUp, 1005, 815, 78, 74);
    // Down pager triangle: navy outline, blue face with a white V mark.
    canvas.poly(&[(1006, 944), (1050, 864), (962, 864)], 0x00A2_A4A9);
    canvas.poly(&[(1006, 940), (1046, 867), (966, 867)], 0x0012_2838);
    canvas.poly_vgrad(
        &[(1006, 934), (1041, 872), (971, 872)],
        0x002E_6390,
        0x000C_4266,
    );
    canvas.line(994, 888, 1005, 913, 6, WHITE);
    canvas.line(1017, 888, 1006, 913, 6, WHITE);
    add_key(&mut keys, BbkKey::PgDn, 1006, 903, 78, 74);
    canvas.ellipse(914, 800, 14, 14, 0x0026_2A2E);
    canvas.ellipse(914, 800, 10, 10, 0x0043_464A);
    canvas.ellipse(911, 797, 4, 3, 0x005A_6066);
    add_key(&mut keys, BbkKey::Ce, 914, 800, 28, 28);

    // 11. Letter key rows.
    // QWERTY row.
    let mut y = KEY_Y[0];
    for (col, &(code, letter, func)) in [
        (BbkKey::Q, "Q", "sin"),
        (BbkKey::W, "W", "cos"),
        (BbkKey::E, "E", "tan"),
        (BbkKey::R, "R", "1/x"),
    ]
    .iter()
    .enumerate()
    {
        let x = KEY_X0 + col as i32 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        key_letter(canvas, letter, x, y, 32, WHITE);
        key_func(canvas, func, x, y, 22, WHITE);
        add_rect_key(&mut keys, code, x, y);
    }
    for (col, &(code, letter, digit)) in [
        (BbkKey::T, "T", "7"),
        (BbkKey::Y, "Y", "8"),
        (BbkKey::U, "U", "9"),
    ]
    .iter()
    .enumerate()
    {
        let x = KEY_X0 + (col + 4) as i32 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        key_letter(canvas, letter, x, y, 32, WHITE);
        chip(canvas, x + 17, y, digit, 28, CHIP_INK);
        add_rect_key(&mut keys, code, x, y);
    }
    for (col, &(code, letter, func)) in [
        (BbkKey::I, "I", "MC"),
        (BbkKey::O, "O", ""),
        (BbkKey::P, "P", "%"),
    ]
    .iter()
    .enumerate()
    {
        let x = KEY_X0 + (col + 7) as i32 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        key_letter(canvas, letter, x, y, 32, WHITE);
        if func.is_empty() {
            divide_sign(canvas, x + 13, y + 1, WHITE);
        } else {
            key_func(canvas, func, x, y, 22, WHITE);
        }
        add_rect_key(&mut keys, code, x, y);
    }

    // ASDF row.
    y = KEY_Y[1];
    for (col, &(code, letter, func, size)) in [
        (BbkKey::A, "A", "log", 18u8),
        (BbkKey::S, "S", "ln", 20),
        (BbkKey::D, "D", "", 0),
        (BbkKey::F, "F", "√", 27),
    ]
    .iter()
    .enumerate()
    {
        let x = KEY_X0 + col as i32 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        key_letter(canvas, letter, x, y, 32, WHITE);
        if !func.is_empty() {
            key_func(canvas, func, x, y, size, WHITE);
        } else {
            navy_chip(canvas, x + 17, y + 2);
        }
        add_rect_key(&mut keys, code, x, y);
    }
    for (col, &(code, letter, digit)) in [
        (BbkKey::G, "G", "4"),
        (BbkKey::H, "H", "5"),
        (BbkKey::J, "J", "6"),
    ]
    .iter()
    .enumerate()
    {
        let x = KEY_X0 + (col + 4) as i32 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        key_letter(canvas, letter, x, y, 32, WHITE);
        chip(canvas, x + 17, y, digit, 28, CHIP_INK);
        add_rect_key(&mut keys, code, x, y);
    }
    for (col, &(code, letter, func, size)) in
        [(BbkKey::K, "K", "MR", 18u8), (BbkKey::L, "L", "×", 24)]
            .iter()
            .enumerate()
    {
        let x = KEY_X0 + (col + 7) as i32 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        key_letter(canvas, letter, x, y, 32, WHITE);
        key_func(canvas, func, x, y, size, WHITE);
        add_rect_key(&mut keys, code, x, y);
    }
    {
        let x = KEY_X0 + 9 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        canvas.text_centered_bold("+/−", x, y, 26, WHITE, 1, 1);
        add_rect_key(&mut keys, BbkKey::PgUp, x, y);
    }

    // ZXCV row.
    y = KEY_Y[2];
    for (col, &(code, letter, func, size)) in [
        (BbkKey::Z, "Z", "(", 26u8),
        (BbkKey::X, "X", "π", 24),
        (BbkKey::C, "C", "Exp", 18),
        (BbkKey::V, "V", "c", 24),
    ]
    .iter()
    .enumerate()
    {
        let x = KEY_X0 + col as i32 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        key_letter(canvas, letter, x, y, 32, WHITE);
        key_func(canvas, func, x, y, size, WHITE);
        add_rect_key(&mut keys, code, x, y);
    }
    for (col, &(code, letter, digit)) in [
        (BbkKey::B, "B", "1"),
        (BbkKey::N, "N", "2"),
        (BbkKey::M, "M", "3"),
    ]
    .iter()
    .enumerate()
    {
        let x = KEY_X0 + (col + 4) as i32 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        key_letter(canvas, letter, x, y, 32, WHITE);
        chip(canvas, x + 17, y, digit, 28, CHIP_INK);
        add_rect_key(&mut keys, code, x, y);
    }
    for (col, &(code, label, size)) in [
        (BbkKey::Up, "M−", 24u8),
        (BbkKey::PgUp, "−", 28),
        (BbkKey::Help, "增值税", 22),
    ]
    .iter()
    .enumerate()
    {
        let x = KEY_X0 + (col + 7) as i32 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        canvas.text_centered_bold(label, x, y, size, WHITE, 1, 1);
        add_rect_key(&mut keys, code, x, y);
    }

    // Bottom row.
    y = KEY_Y[3];
    for (col, &(code, kind, a, b)) in [
        (BbkKey::Exit, "exit", "跳出", "AC"),
        (BbkKey::EcSw, "label", "中英数", ""),
        (BbkKey::Input, "label", "输入法", ""),
        (BbkKey::Help, "red", "求助", ""),
    ]
    .iter()
    .enumerate()
    {
        let x = KEY_X0 + col as i32 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        match kind {
            "exit" => {
                vtext(canvas, a, x - 14, y, 23, WHITE);
                canvas.text_centered_bold(b, x + 17, y, 20, 0x00E8_9AA6, 1, 1);
            }
            "red" => {
                canvas.text_centered_bold(a, x, y, 26, 0x00E8_BCC2, 2, 1);
            }
            _ => {
                canvas.text_centered_bold(a, x, y, 25, WHITE, 2, 1);
            }
        }
        add_rect_key(&mut keys, code, x, y);
    }
    {
        // 符号0 with the pale-green rounded-square zero chip.
        let x = KEY_X0 + 4 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        vtext(canvas, "符号", x - 15, y, 23, WHITE);
        chip_roundrect(canvas, x + 16, y, "0", 30, CHIP_INK);
        add_rect_key(&mut keys, BbkKey::Key0, x, y);
    }
    {
        // Blank key with a printed square and a dotted chip.
        let x = KEY_X0 + 5 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        canvas.fill(
            Rect {
                x: (x - 24).max(0) as usize,
                y: (y - 5).max(0) as usize,
                width: 9,
                height: 9,
            },
            WHITE,
        );
        chip_roundrect(canvas, x + 17, y, "", 26, CHIP_INK);
        canvas.ellipse(x + 17, y, 5, 5, 0x002A_3624);
        add_rect_key(&mut keys, BbkKey::Space, x, y);
    }
    for (col, &(code, kind, a, size)) in [
        (BbkKey::Left, "vspace", "空格=", 0u8),
        (BbkKey::Down, "label", "M+", 26),
        (BbkKey::Right, "label", "+", 28),
    ]
    .iter()
    .enumerate()
    {
        let x = KEY_X0 + (col + 6) as i32 * KEY_STEP;
        key_cap(canvas, x, y, DARK);
        match kind {
            "vspace" => {
                vtext(canvas, "空格", x - 15, y, 23, WHITE);
                canvas.text_centered_bold("=", x + 16, y, 26, WHITE, 1, 1);
            }
            _ => {
                canvas.text_centered_bold(a, x, y, size, WHITE, 1, 1);
            }
        }
        add_rect_key(&mut keys, code, x, y);
    }
    {
        let x = KEY_X0 + 9 * KEY_STEP;
        key_cap(canvas, x, y, CYAN);
        canvas.text_centered_bold("输入", x, y, 26, WHITE, 2, 1);
        add_rect_key(&mut keys, BbkKey::Enter, x, y);
    }

    // Captions that sit between key rows must be drawn after the key caps,
    // otherwise the key drop shadows erase their upper halves.
    sup_caption(canvas, "10", "x", 97, 1055, 26);
    sup_caption(canvas, "e", "x", 200, 1055, 26);
    sup_caption(canvas, "x", "2", 399, 1055, 26);
    canvas.text_centered_bold("*", 905, 1055, 28, CAPTION_INK, 1, 1);
    canvas.text_centered_bold("?", 1011, 1055, 28, CAPTION_INK, 1, 1);
    canvas.text_centered_bold(")", 98, 1144, 28, CAPTION_INK, 1, 1);
    canvas.text_centered_bold("X!", 195, 1144, 26, CAPTION_INK, 2, 1);
    // Degree-minute-second marks: a small thin ring, one prime and a
    // double prime, all with right-leaning strokes as on the reference.
    canvas.ellipse_ring(280, 1140, 7, 7, 2, CAPTION_INK);
    canvas.line(301, 1134, 297, 1146, 2, CAPTION_INK);
    canvas.line(312, 1134, 308, 1146, 2, CAPTION_INK);
    canvas.line(319, 1134, 315, 1146, 2, CAPTION_INK);
    // Complete ʸ√ radical with its full vinculum, drawn by hand.
    canvas.text_centered_bold("x", 281, 1044, 18, CAPTION_INK, 2, 1);
    canvas.line(292, 1058, 300, 1071, 3, CAPTION_INK);
    canvas.line(300, 1071, 312, 1047, 3, CAPTION_INK);
    canvas.line(312, 1047, 337, 1047, 3, CAPTION_INK);
    canvas.text_centered_bold("y", 328, 1058, 24, CAPTION_INK, 1, 1);
    canvas.text_centered_bold("继续", 1010, 1144, 24, CAPTION_INK, 2, 1);
    canvas.text_centered_bold("SHIFT", 196, 1233, 24, CAPTION_INK, 2, 1);

    // 12. Faint artwork sketches on the lid.
    let art = 0x008E_9298;
    canvas.line(63, 255, 63, 650, 3, art);
    canvas.ellipse_ring(63, 368, 32, 32, 3, art);
    canvas.line(30, 369, 97, 369, 3, art);
    canvas.line(63, 258, 99, 348, 3, art);
    canvas.line(992, 490, 1028, 490, 3, art);
    canvas.line(1010, 472, 1010, 508, 3, art);
    canvas.ellipse_ring(1010, 490, 18, 18, 3, art);
    // Bottom edge: bright highlight line over a dark skirt, as measured
    // on the reference (no separate latch tab is printed there).
    // Bottom edge skirt: an arc-shaped bright highlight over a dark rim
    // that follows the shell outline (measured on the reference).
    let skirt_band = |lift: i32, drop: i32| -> Vec<(i32, i32)> {
        let mut pts = vec![
            (3, 1290 - lift),
            (10, 1305 - lift),
            (20, 1326 - lift),
            (34, 1338 - lift),
            (80, 1353 - lift),
            (158, 1364 - lift),
            (280, 1372 - lift),
            (415, 1375 - lift),
            (636, 1375 - lift),
            (770, 1372 - lift),
            (928, 1363 - lift),
            (990, 1353 - lift),
            (1069, 1338 - lift),
            (1082, 1326 - lift),
            (1092, 1305 - lift),
            (1100, 1290 - lift),
        ];
        let lower = [
            (1100, 1290 + drop),
            (1092, 1305 + drop),
            (1082, 1326 + drop),
            (1069, 1338 + drop),
            (990, 1353 + drop),
            (928, 1363 + drop),
            (770, 1372 + drop),
            (636, 1375 + drop),
            (415, 1375 + drop),
            (280, 1372 + drop),
            (158, 1364 + drop),
            (80, 1353 + drop),
            (34, 1338 + drop),
            (20, 1326 + drop),
            (10, 1305 + drop),
            (3, 1290 + drop),
        ];
        pts.extend_from_slice(&lower);
        pts
    };
    fill_poly_shaded(canvas, &skirt_band(12, 1), |_, _| 0x00E6_E5E9);
    fill_poly_shaded(canvas, &skirt_band(4, 7), |_, _| 0x0080_8389);

    keys
}
