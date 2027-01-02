//! Code-drawn BBK 下载王 A100 shell.
//!
//! Coordinates are measured on `res/A100.png` (1073x1311): a silver clamshell
//! with a dark bezel around an 781x376 monochrome panel, a blue 步步高 brand
//! mark, a two-part hinge, a shielded 下载王 medallion, two function clusters
//! and four rows of pale key caps. The broad metal sheen is painted from
//! quadratic surfaces fitted to the photograph, the hinge barrels from
//! per-piece band tables, and every element on top from raster primitives;
//! the clickable key regions carry the `BbkKey` code the A100 board's input
//! mapping expects.

use bbkemu_core::input::BbkKey;

use super::bbk7xx::rect;
use super::{add_key_code, mix, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1073, 1311);
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 0,
    width: 1073,
    height: 1311,
};

/// Active 160x96 monochrome panel inside the greenish LCD glass.
pub(super) const GLASS: Rect = Rect {
    x: 123,
    y: 117,
    width: 780,
    height: 374,
};

pub(super) const COLOUR: bool = false;

const SILVER: u32 = 0x00C5C6CA;
const SILVER_HI: u32 = 0x00E8EAEC;
const RIM: u32 = 0x00787A7E;
const CAPTION_INK: u32 = 0x003B3D40;
const KEY_RIM: u32 = 0x001D1B17;
const KEY_INK: u32 = 0x002E2A23;
const BEZEL_TOP: u32 = 0x004A4B4E;
const BEZEL_BOT: u32 = 0x00414245;
const SCREEN_TOP: u32 = 0x006C7D6F;
const SCREEN_MID: u32 = 0x0078877D;
const SCREEN_BOT: u32 = 0x0079897F;
const BEZEL_LABEL: u32 = 0x00B8BABD;
const BRAND_BLUE: u32 = 0x0006338A;
const SCRIPT_BLUE: u32 = 0x001A348A;
const SCRIPT_RED: u32 = 0x00B82928;

const KEY_X: [i32; 10] = [85, 185, 286, 386, 486, 586, 686, 786, 886, 986];
const KEY_Y: [i32; 4] = [965, 1050, 1138, 1227];

const KEY_CODES: [[u8; 10]; 4] = [
    [0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x32, 0x33],
    [0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x34, 0x35],
    [0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x3A, 0x36, 0x3B],
    [0x2E, 0x20, 0x0C, 0x28, 0x30, 0x31, 0x37, 0x38, 0x39, 0x2F],
];

/// Half-width of the shield-shaped medallion plate at each source row,
/// measured on the reference photo. Linear interpolation between knots
/// traces the rounded top and the tapered lower tip.
const SHIELD: &[(i32, i32)] = &[
    (675, 0),
    (680, 26),
    (688, 48),
    (694, 67),
    (700, 80),
    (712, 94),
    (724, 102),
    (736, 108),
    (748, 111),
    (760, 113),
    (780, 112),
    (792, 108),
    (802, 102),
    (820, 90),
    (832, 84),
    (844, 74),
    (856, 64),
    (868, 49),
    (880, 28),
    (886, 14),
    (892, 4),
    (895, 0),
];

/// Quadratic metal sheen fitted to the photograph, one coefficient set per
/// RGB channel over terms (1, x, y, x^2, xy, y^2) of the normalized frame.
const LID_SHEEN: [f32; 18] = [
    205.19, -63.00, -22.50, 49.31, -7.97, 48.81, //
    206.43, -62.34, -20.90, 48.75, -7.80, 45.78, //
    210.55, -61.96, -19.31, 48.01, -6.60, 41.42,
];
const DECK_SHEEN: [f32; 18] = [
    99.82, -19.89, 276.19, 12.63, -8.71, -183.24, //
    104.32, -20.14, 267.58, 12.96, -8.63, -177.62, //
    112.82, -21.24, 256.30, 13.59, -8.09, -170.76,
];
const BEZEL_SHEEN: [f32; 18] = [
    97.65, -86.19, -131.50, 67.57, 27.32, 186.60, //
    98.62, -84.87, -130.42, 66.57, 27.57, 185.80, //
    101.68, -87.74, -135.45, 69.42, 28.17, 194.02,
];

/// Key cap face colours fitted to the median cap patch of the photo.
const FACE_TOP: [f32; 3] = [196.0, 188.0, 177.0];
const FACE_BOT: [f32; 3] = [229.0, 224.0, 214.0];
const FACE_BEVEL: u32 = 0x00D5CFC5;

fn shade(top: u32, bottom: u32, row: usize, span: usize) -> u32 {
    let weight = row.min(span.max(1) - 1) as u32 * 255 / span.max(1) as u32;
    mix(top, bottom, 255 - weight, weight)
}

/// Slightly blue-tinted metal tone of luminance `v`.
fn tone(v: i32) -> u32 {
    let v = v.clamp(0, 252);
    let r = (v - 2).max(0) as u32;
    let b = (v + 3).min(255) as u32;
    (r << 16) | (v as u32) << 8 | b
}

/// Uniform darkening of a packed colour by `k` per channel.
fn dim(color: u32, k: u32) -> u32 {
    let r = ((color >> 16) & 0xFF).saturating_sub(k);
    let g = ((color >> 8) & 0xFF).saturating_sub(k);
    let b = (color & 0xFF).saturating_sub(k);
    (r << 16) | (g << 8) | b
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> u32 {
    let part = |i: usize| (a[i] + (b[i] - a[i]) * t).round().clamp(0.0, 255.0) as u32;
    (part(0) << 16) | (part(1) << 8) | part(2)
}

/// Evaluate a fitted sheen surface at device-space `(x, y)`.
fn surface(coef: &[f32; 18], x: i32, y: i32) -> u32 {
    let fx = x as f32 / DEVICE.width as f32;
    let fy = y as f32 / DEVICE.height as f32;
    let terms = [1.0, fx, fy, fx * fx, fx * fy, fy * fy];
    let mut rgb = [0u32; 3];
    for (ch, out) in rgb.iter_mut().enumerate() {
        let mut v = 0.0;
        for (k, term) in terms.iter().enumerate() {
            v += coef[ch * 6 + k] * term;
        }
        *out = v.round().clamp(0.0, 255.0) as u32;
    }
    (rgb[0] << 16) | (rgb[1] << 8) | rgb[2]
}

/// Paint `area` as narrow vertical strips sampling the sheen at each strip's
/// centre, so the tone drifts both horizontally and vertically. The area must
/// stay inside the rounded silhouette (corner arcs are painted separately).
fn paint_sheen(canvas: &mut Canvas, coef: &[f32; 18], area: Rect) {
    const STRIP: i32 = 8;
    let end = area.x as i32 + area.width as i32;
    let mut x = area.x as i32;
    while x < end {
        let w = STRIP.min(end - x) as usize;
        let mid = x + STRIP.min(end - x) / 2;
        let top = area.y as i32;
        canvas.rounded_paint(rect(x as usize, area.y, w, area.height), 0, |row| {
            surface(coef, mid, top + row as i32)
        });
        x += STRIP;
    }
}

/// Round-capped metallic cylinder drawn as horizontal luminance bands, the
/// way the photographed hinge barrels catch light.
fn cylinder(canvas: &mut Canvas, area: Rect, radius: usize, bands: &[(i32, i32, i32)]) {
    canvas.rounded_paint(area, radius, |row| {
        let y = area.y as i32 + row as i32;
        for &(top, bottom, v) in bands {
            if y >= top && y < bottom {
                return tone(v);
            }
        }
        SILVER
    });
}

/// Thick polyline segment used for the deck seam, crease and panel icon.
fn stroke(canvas: &mut Canvas, a: (i32, i32), b: (i32, i32), width: i32, color: u32) {
    let (x0, y0) = a;
    let (x1, y1) = b;
    let dx = (x1 - x0) as f32;
    let dy = (y1 - y0) as f32;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let half = width as f32 / 2.0;
    let nx = (-dy / len * half).round() as i32;
    let ny = (dx / len * half).round() as i32;
    canvas.poly(
        &[
            (x0 + nx, y0 + ny),
            (x1 + nx, y1 + ny),
            (x1 - nx, y1 - ny),
            (x0 - nx, y0 - ny),
        ],
        color,
    );
}

fn through(canvas: &mut Canvas, points: &[(i32, i32)], width: i32, color: u32) {
    for pair in points.windows(2) {
        stroke(canvas, pair[0], pair[1], width, color);
    }
}

/// Half-width of the medallion at `y`, inset by `inset` pixels.
fn shield_width(y: i32, inset: i32) -> i32 {
    if y <= SHIELD[0].0 || y >= SHIELD[SHIELD.len() - 1].0 {
        return 0;
    }
    for pair in SHIELD.windows(2) {
        let (y0, w0) = pair[0];
        let (y1, w1) = pair[1];
        if y <= y1 {
            let w = w0 + (w1 - w0) * (y - y0) / (y1 - y0).max(1);
            return (w - inset).max(0);
        }
    }
    0
}

/// Polygon of the shield plate inset by `inset` pixels on every side.
fn shield_ring(inset: i32) -> Vec<(i32, i32)> {
    let top = SHIELD[0].0 + inset;
    let bottom = SHIELD[SHIELD.len() - 1].0 - inset;
    let mut right = Vec::new();
    for y in (top..=bottom).step_by(3) {
        let w = shield_width(y, inset);
        if w > 0 {
            right.push((536 + w, y));
        }
    }
    let mut points = Vec::with_capacity(right.len() * 2);
    points.extend(right.iter().copied());
    points.extend(right.iter().rev().map(|&(x, y)| (1072 - x, y)));
    points
}

#[allow(clippy::too_many_arguments)]
fn cap(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    row: usize,
    col: usize,
    width: i32,
    height: i32,
) {
    let cx = KEY_X[col] + 2;
    let cy = KEY_Y[row];
    let code = KEY_CODES[row][col];
    let key = BbkKey::from_code(code).expect("A100 key code fits BbkKey");
    add_key_code(keys, key, code, KEY_X[col], cy, width, height);
    // Slightly darker well the cap sits in.
    let well = dim(surface(&DECK_SHEEN, cx, cy), 8);
    canvas.rounded(
        rect((cx - 41).max(0) as usize, (cy - 34).max(0) as usize, 82, 70),
        22,
        well,
    );
    // Dark rim followed by the pale cream face.
    canvas.rounded(
        rect((cx - 37).max(0) as usize, (cy - 28).max(0) as usize, 73, 58),
        15,
        KEY_RIM,
    );
    canvas.rounded_paint(
        rect((cx - 33).max(0) as usize, (cy - 24).max(0) as usize, 66, 49),
        10,
        |row| {
            let base = lerp3(FACE_TOP, FACE_BOT, row as f32 / 48.0);
            if (2..4).contains(&row) {
                mix(base, FACE_BEVEL, 38, 217)
            } else {
                base
            }
        },
    );
}

fn badge(canvas: &mut Canvas, col: usize, row: usize, label: &str) {
    let cx = KEY_X[col] + 16;
    let cy = KEY_Y[row];
    canvas.ellipse(cx, cy, 16, 23, 0x008F8B84);
    canvas.ellipse(cx, cy, 14, 21, 0x00FBFBFB);
    canvas.text_centered(label, cx, cy, 30, KEY_INK);
}

fn big_text(canvas: &mut Canvas, col: usize, row: usize, glyph: &str) {
    canvas.text_centered(glyph, KEY_X[col] - 14, KEY_Y[row], 42, KEY_INK);
}

fn small_text(canvas: &mut Canvas, col: usize, row: usize, glyph: &str, size: u8) {
    canvas.text_centered(glyph, KEY_X[col] + 15, KEY_Y[row] + 3, size, KEY_INK);
}

#[allow(clippy::too_many_arguments)]
fn sup_text(
    canvas: &mut Canvas,
    base: &str,
    sup: &str,
    cx: i32,
    cy: i32,
    base_size: u8,
    sup_size: u8,
    ink: u32,
) {
    let bw = Canvas::text_width(base, base_size);
    let sw = Canvas::text_width(sup, sup_size);
    canvas.text_centered(base, cx - sw / 2, cy, base_size, ink);
    canvas.text_centered(sup, cx + bw / 2, cy - 7, sup_size, ink);
}

fn draw_lid(canvas: &mut Canvas) {
    // Bridge between the lid and the deck, slightly pinched at the hinge.
    canvas.fill(rect(12, 596, 1049, 92), SILVER);

    // Upper lid shell with the layered rim along the top edge.
    canvas.rounded_paint(rect(4, 2, 1064, 606), 26, |row| {
        let y = 2 + row as i32;
        match y {
            0..=5 => 0x009A9C9F,
            6..=8 => 0x0064686C,
            9..=11 => 0x00B2B3B6,
            12..=14 => 0x00A4A5A9,
            15..=16 => 0x0054575B,
            17..=25 => 0x00ECEEF0,
            26..=31 => shade(0x00D4D6D9, 0x00C4C5C9, (y - 26) as usize, 6),
            _ => shade(0x00C4C5C9, 0x00C8C9CD, (y - 32).max(0) as usize, 570),
        }
    });
    // Fitted sheen across the lid face, then the layered top rim again.
    paint_sheen(canvas, &LID_SHEEN, rect(30, 2, 1014, 595));
    canvas.rounded_paint(rect(30, 2, 1014, 30), 0, |row| match row + 2 {
        0..=5 => 0x009A9C9F,
        6..=8 => 0x0064686C,
        9..=11 => 0x00B2B3B6,
        12..=14 => 0x00A4A5A9,
        15..=16 => 0x0054575B,
        17..=25 => 0x00ECEEF0,
        26..=31 => shade(0x00D4D6D9, 0x00C4C5C9, row - 24, 6),
        _ => shade(0x00C4C5C9, 0x00C8C9CD, row - 30, 570),
    });
    canvas.rounded_ring(rect(4, 2, 1064, 606), 26, 2, RIM);
    canvas.rounded_ring(rect(9, 7, 1054, 596), 22, 3, SILVER_HI);
    canvas.rounded_ring(rect(13, 11, 1046, 588), 19, 1, 0x00828488);

    // Raised top latch: bright plate around a slot that is dark along its
    // top half and catches light along the bottom, with a shadow line and
    // lit lip underneath.
    canvas.rounded(rect(503, 6, 70, 22), 7, 0x00E8E9EC);
    canvas.rounded_paint(rect(510, 9, 56, 16), 5, |row| {
        if row < 4 {
            shade(0x00484C50, 0x006E7276, row, 4)
        } else {
            shade(0x009EA1A5, 0x00DADCDE, row - 4, 12)
        }
    });
    canvas.fill(rect(504, 24, 68, 2), 0x00383B3E);
    canvas.fill(rect(506, 26, 64, 2), 0x00F2F3F5);

    // Dark bezel plate with its fitted two-tone grey sheen.
    canvas.rounded_paint(rect(68, 66, 935, 484), 16, |row| {
        shade(BEZEL_TOP, BEZEL_BOT, row, 484)
    });
    paint_sheen(canvas, &BEZEL_SHEEN, rect(84, 66, 904, 484));
    canvas.rounded_ring(rect(68, 66, 935, 484), 16, 3, 0x00282A2C);
    canvas.rounded_ring(rect(71, 69, 929, 478), 13, 1, 0x00636568);

    // Unpowered panel glass, darker along the top where the bezel casts shade.
    canvas.rounded(rect(116, 110, 793, 388), 16, 0x003C403D);
    canvas.rounded_paint(rect(122, 116, 781, 376), 12, |row| {
        if row < 14 {
            shade(SCREEN_TOP, 0x00728176, row, 14)
        } else if row < 40 {
            shade(0x00728176, 0x0078877D, row - 14, 26)
        } else {
            shade(SCREEN_MID, SCREEN_BOT, row - 40, 336)
        }
    });
    canvas.rounded_ring(rect(122, 116, 781, 376), 12, 2, 0x004E594F);

    // Right-hand vertical index on the bezel.
    for (index, word) in ["同义", "反义", "派生", "复合", "习语", "例句"]
        .iter()
        .enumerate()
    {
        let y = 135 + index as i32 * 42;
        canvas.text_centered(word, 952, y, 26, BEZEL_LABEL);
    }
    // Digit guide under the panel.
    for (index, digit) in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"]
        .iter()
        .enumerate()
    {
        let x = [252, 311, 370, 430, 490, 550, 610, 670, 730, 789][index];
        canvas.text_centered(digit, x, 518, 30, BEZEL_LABEL);
    }

    // Blue brand mark with its white outline.
    for (dx, dy) in [
        (-2, 0),
        (2, 0),
        (0, -2),
        (0, 2),
        (-2, -2),
        (2, 2),
        (-2, 2),
        (2, -2),
    ] {
        canvas.text_centered_bold_stretched(
            "步步高",
            536 + dx,
            76 + dy,
            52,
            0x00F4F5F7,
            0.18,
            1.22,
            2,
            2,
        );
    }
    canvas.text_centered_bold_stretched("步步高", 536, 76, 52, BRAND_BLUE, 0.18, 1.22, 2, 2);

    // Red script 下载王 and blue model script under the bezel.
    canvas.text_centered_bold_stretched("下载王", 126, 577, 27, 0x00F2F2F4, 0.12, 1.0, 2, 2);
    canvas.text_centered_bold_stretched("下载王", 126, 576, 27, SCRIPT_RED, 0.12, 1.0, 2, 2);
    canvas.text_centered_bold_stretched("A100", 229, 575, 42, SCRIPT_BLUE, 0.22, 1.0, 1, 2);

    // Boxed web address.
    canvas.rounded(rect(700, 564, 271, 29), 6, 0x002C2E31);
    canvas.rounded(rect(703, 567, 265, 23), 4, 0x00D8DBE0);
    canvas.text_centered_bold("http://www.eebbk.com", 835, 578, 23, 0x00202225, 1, 1);
}

/// Shading bands (y0, y1, luminance) measured on each hinge piece; every
/// barrel catches the studio light a little differently.
const BAND_LEFT_CAP: &[(i32, i32, i32)] = &[
    (596, 604, 204),
    (604, 606, 178),
    (606, 612, 224),
    (612, 614, 103),
    (614, 615, 170),
    (615, 622, 189),
    (622, 623, 170),
    (623, 626, 25),
    (626, 628, 47),
    (628, 630, 106),
    (630, 636, 137),
    (636, 640, 204),
    (640, 645, 246),
    (645, 649, 242),
    (649, 652, 206),
    (652, 657, 163),
    (657, 662, 106),
    (662, 665, 84),
    (665, 672, 84),
    (672, 673, 123),
    (673, 679, 199),
    (679, 680, 158),
    (680, 681, 93),
    (681, 683, 175),
    (683, 685, 223),
    (685, 692, 205),
];
const BAND_LEFT_MAIN: &[(i32, i32, i32)] = &[
    (596, 604, 201),
    (604, 606, 174),
    (606, 612, 226),
    (612, 614, 100),
    (614, 615, 178),
    (615, 622, 196),
    (622, 626, 227),
    (626, 628, 189),
    (628, 631, 150),
    (631, 636, 136),
    (636, 640, 207),
    (640, 645, 247),
    (645, 649, 239),
    (649, 652, 200),
    (652, 657, 148),
    (657, 662, 90),
    (662, 666, 92),
    (666, 671, 40),
    (671, 672, 100),
    (672, 673, 215),
    (673, 679, 201),
    (679, 680, 179),
    (680, 682, 126),
    (682, 685, 215),
    (685, 692, 202),
];
const BAND_ROD: &[(i32, i32, i32)] = &[
    (596, 612, 195),
    (612, 617, 200),
    (617, 621, 147),
    (621, 623, 224),
    (623, 627, 139),
    (627, 630, 110),
    (630, 642, 197),
    (642, 650, 15),
    (650, 651, 193),
    (651, 656, 220),
    (656, 663, 187),
    (663, 672, 186),
    (672, 679, 189),
    (679, 682, 177),
    (682, 685, 193),
    (685, 692, 194),
];
const BAND_RIGHT_MAIN: &[(i32, i32, i32)] = &[
    (596, 606, 195),
    (606, 612, 215),
    (612, 617, 185),
    (617, 626, 34),
    (626, 632, 110),
    (632, 638, 185),
    (638, 644, 244),
    (644, 649, 225),
    (649, 653, 176),
    (653, 658, 121),
    (658, 665, 92),
    (665, 669, 31),
    (669, 671, 204),
    (671, 673, 210),
    (673, 679, 183),
    (679, 680, 130),
    (680, 681, 208),
    (681, 683, 179),
    (683, 685, 225),
    (685, 692, 190),
];
const BAND_RIGHT_NECK: &[(i32, i32, i32)] = &[
    (596, 605, 192),
    (605, 606, 203),
    (606, 610, 227),
    (610, 612, 219),
    (612, 614, 129),
    (614, 616, 148),
    (616, 622, 183),
    (622, 626, 214),
    (626, 629, 172),
    (629, 632, 137),
    (632, 638, 153),
    (638, 643, 211),
    (643, 649, 212),
    (649, 656, 152),
    (656, 663, 88),
    (663, 669, 82),
    (669, 672, 87),
    (672, 679, 188),
    (679, 680, 97),
    (680, 682, 189),
    (682, 683, 149),
    (683, 685, 233),
    (685, 692, 192),
];
const BAND_RIGHT_CAP: &[(i32, i32, i32)] = &[
    (596, 605, 189),
    (605, 606, 197),
    (606, 610, 226),
    (610, 612, 209),
    (612, 614, 98),
    (614, 616, 136),
    (616, 622, 190),
    (622, 623, 149),
    (623, 626, 19),
    (626, 629, 80),
    (629, 633, 122),
    (633, 638, 163),
    (638, 644, 228),
    (644, 649, 231),
    (649, 653, 186),
    (653, 658, 128),
    (658, 665, 89),
    (665, 671, 81),
    (671, 672, 93),
    (672, 674, 171),
    (674, 679, 193),
    (679, 680, 92),
    (680, 682, 180),
    (682, 683, 143),
    (683, 685, 235),
    (685, 692, 192),
];

fn draw_hinge(canvas: &mut Canvas) {
    // Seam in the gap between the left cap and the main barrel.
    canvas.fill(rect(100, 604, 3, 82), tone(120));
    cylinder(canvas, rect(13, 596, 87, 90), 16, BAND_LEFT_CAP);
    cylinder(canvas, rect(103, 596, 83, 90), 16, BAND_LEFT_MAIN);
    cylinder(canvas, rect(186, 596, 526, 90), 16, BAND_ROD);
    cylinder(canvas, rect(712, 596, 154, 90), 16, BAND_RIGHT_MAIN);
    cylinder(canvas, rect(866, 596, 113, 90), 16, BAND_RIGHT_NECK);
    cylinder(canvas, rect(979, 596, 73, 90), 16, BAND_RIGHT_CAP);
}

fn draw_deck_shell(canvas: &mut Canvas) {
    // Lower deck shell with its fitted sheen.
    canvas.rounded_paint(rect(1, 670, 1071, 640), 26, |row| {
        shade(0x00C6C7CB, 0x00BCBDC1, row, 640)
    });
    paint_sheen(canvas, &DECK_SHEEN, rect(27, 686, 1017, 623));
    canvas.rounded_ring(rect(1, 670, 1071, 640), 26, 2, RIM);
    canvas.rounded_ring(rect(6, 675, 1061, 630), 22, 3, SILVER_HI);
    canvas.rounded_ring(rect(10, 679, 1053, 622), 19, 1, 0x0086888C);
}

fn draw_deck_details(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    // Decorative groove that wraps around the medallion.
    const SEAM: &[(i32, i32)] = &[
        (340, 676),
        (343, 696),
        (350, 716),
        (358, 736),
        (367, 756),
        (378, 776),
        (390, 796),
        (405, 816),
        (420, 836),
        (439, 856),
        (459, 876),
        (488, 896),
        (512, 902),
        (536, 904),
        (560, 902),
        (585, 896),
        (610, 880),
        (632, 856),
        (649, 836),
        (672, 806),
        (692, 776),
        (707, 746),
        (721, 716),
        (733, 686),
    ];
    let mut seam_shadow = SEAM.to_vec();
    for point in &mut seam_shadow {
        point.1 += 2;
    }
    through(canvas, &seam_shadow, 2, 0x00E2E4E7);
    through(canvas, SEAM, 3, 0x008A8C90);

    // Shallow crease folding across the deck above the keyboard.
    through(canvas, &[(16, 888), (470, 906)], 3, 0x00797C80);
    through(canvas, &[(600, 906), (1056, 887)], 3, 0x00797C80);

    // Shield-shaped 下载王 medallion: thin dark rim, bright bevel, face.
    canvas.poly(&shield_ring(0), 0x006E7074);
    canvas.poly(&shield_ring(2), 0x00E1E2E6);
    let face = shield_ring(25);
    canvas.poly_vgrad(&face, 0x00DDDEE2, 0x00E6E7EB);
    canvas.ellipse_alpha(536, 770, 36, 52, 0x00F8F8FB, 120);
    canvas.ellipse_alpha(536, 858, 26, 22, 0x00F4F5F8, 90);

    // Document-with-down-arrow pictogram.
    let icon = 0x00989BA0;
    canvas.rounded_ring(rect(503, 738, 63, 59), 4, 3, icon);
    for y in [752, 763, 774] {
        canvas.rounded(rect(515, y, 39, 5), 2, icon);
    }
    canvas.fill(rect(529, 784, 10, 17), icon);
    canvas.poly(&[(520, 797), (548, 797), (534, 814)], icon);
    canvas.text_centered_bold("下载王", 536, 834, 36, 0x00A2A5AA, 2, 2);
    canvas.text_centered_bold("下载王", 535, 833, 36, 0x00787B80, 1, 1);

    draw_left_cluster(canvas, keys);
    draw_right_cluster(canvas, keys);
    draw_keyboard(canvas, keys);

    // Bottom latch recess sunk into the deck.
    let lip = dim(surface(&DECK_SHEEN, 536, 1284), 5);
    canvas.rounded(rect(498, 1266, 76, 37), 9, lip);
    canvas.rounded(rect(503, 1270, 66, 30), 8, 0x004E5054);
    canvas.rounded_paint(rect(507, 1273, 58, 25), 6, |row| {
        shade(0x002E3033, 0x005A5D62, row, 25)
    });
}

fn dark_key(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>, code: u8, label: &str, box_: Rect) {
    let key = BbkKey::from_code(code).expect("A100 key code fits BbkKey");
    add_key_code(
        keys,
        key,
        code,
        box_.x as i32 + box_.width as i32 / 2,
        box_.y as i32 + box_.height as i32 / 2,
        box_.width as i32,
        box_.height as i32,
    );
    canvas.rounded(
        rect(box_.x + 2, box_.y + 3, box_.width, box_.height),
        12,
        0x00AEB0B3,
    );
    canvas.rounded(
        rect(box_.x, box_.y, box_.width, box_.height),
        12,
        0x00232628,
    );
    canvas.rounded_vgrad(
        rect(box_.x + 3, box_.y + 3, box_.width - 6, box_.height - 7),
        9,
        0x00555C60,
        0x004F575B,
    );
    if !label.is_empty() {
        canvas.text_centered(
            label,
            box_.x as i32 + box_.width as i32 / 2,
            box_.y as i32 + box_.height as i32 / 2,
            25,
            0x00F3F4F5,
        );
    }
}

fn green_key(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>, code: u8, label: &str, box_: Rect) {
    let key = BbkKey::from_code(code).expect("A100 key code fits BbkKey");
    add_key_code(
        keys,
        key,
        code,
        box_.x as i32 + box_.width as i32 / 2,
        box_.y as i32 + box_.height as i32 / 2,
        box_.width as i32,
        box_.height as i32,
    );
    canvas.rounded(
        rect(box_.x + 2, box_.y + 3, box_.width, box_.height),
        12,
        0x00AEB0B3,
    );
    canvas.rounded(
        rect(box_.x, box_.y, box_.width, box_.height),
        12,
        0x001C2E28,
    );
    canvas.rounded_vgrad(
        rect(box_.x + 3, box_.y + 3, box_.width - 6, box_.height - 7),
        9,
        0x00085C46,
        0x00004E3C,
    );
    canvas.text_centered(
        label,
        box_.x as i32 + box_.width as i32 / 2,
        box_.y as i32 + box_.height as i32 / 2,
        25,
        0x00F1F5F2,
    );
}

fn draw_left_cluster(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    canvas.text_centered("开关", 96, 713, 23, CAPTION_INK);
    // Red power key with a bright red cap inside a dark ring.
    let power = BbkKey::from_code(0x00).expect("power key");
    add_key_code(keys, power, 0x00, 93, 757, 46, 44);
    canvas.ellipse_vgrad(93, 757, 27, 26, 0x00966964, 0x005F2D2B);
    canvas.ellipse(93, 757, 24, 24, 0x0066302E);
    canvas.ellipse_vgrad(93, 757, 22, 22, 0x00D44E43, 0x00C84036);
    canvas.ellipse_alpha(88, 748, 10, 8, 0x00F6D5D2, 110);

    dark_key(canvas, keys, 0x03, "英汉", rect(144, 735, 87, 45));
    dark_key(canvas, keys, 0x02, "汉英", rect(254, 735, 87, 45));
    dark_key(canvas, keys, 0x01, "目录", rect(64, 817, 90, 46));
    dark_key(canvas, keys, 0x06, "下载", rect(176, 817, 88, 46));
    dark_key(canvas, keys, 0x08, "名片", rect(288, 817, 89, 46));
}

fn draw_right_cluster(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    canvas.text_centered("生词", 779, 714, 23, CAPTION_INK);
    canvas.text_centered("同反", 889, 714, 23, CAPTION_INK);
    canvas.text_centered("派复", 739, 801, 21, CAPTION_INK);
    canvas.text_centered("习例", 856, 801, 21, CAPTION_INK);
    canvas.text_centered("RESET", 990, 734, 22, 0x0026282B);
    canvas.ellipse(989, 768, 11, 11, 0x00707276);
    canvas.ellipse(989, 768, 8, 8, 0x00141618);

    green_key(canvas, keys, 0x2B, "插入", rect(734, 735, 88, 43));
    green_key(canvas, keys, 0x2D, "删除", rect(847, 735, 88, 43));
    green_key(canvas, keys, 0x2C, "修改", rect(697, 818, 90, 44));
    green_key(canvas, keys, 0x2A, "查找", rect(811, 818, 90, 44));
    green_key(canvas, keys, 0x29, "帮助", rect(924, 818, 91, 44));
}

fn draw_icon_key(canvas: &mut Canvas, col: usize) {
    let cx = KEY_X[col];
    let cy = KEY_Y[3];
    canvas.rounded(
        rect((cx - 21) as usize, (cy - 7) as usize, 13, 14),
        2,
        KEY_INK,
    );
    canvas.ellipse(cx + 16, cy, 16, 23, 0x008F8B84);
    canvas.ellipse(cx + 16, cy, 14, 21, 0x00FBFBFB);
    canvas.ellipse(cx + 16, cy, 6, 6, KEY_INK);
}

fn draw_keyboard(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for row in 0..4 {
        for col in 0..10 {
            cap(canvas, keys, row, col, 66, 50);
        }
    }

    // Row 1 legends.
    for (col, big, small) in [
        (0, "Q", "sin"),
        (1, "W", "cos"),
        (2, "E", "tan"),
        (3, "R", "1/x"),
    ] {
        big_text(canvas, col, 0, big);
        small_text(canvas, col, 0, small, 23);
    }
    for (col, digit) in [(4, "7"), (5, "8"), (6, "9")] {
        big_text(canvas, col, 0, ["T", "Y", "U"][col - 4]);
        badge(canvas, col, 0, digit);
    }
    big_text(canvas, 7, 0, "I");
    small_text(canvas, 7, 0, "÷", 32);
    big_text(canvas, 8, 0, "O");
    small_text(canvas, 8, 0, "%", 28);
    big_text(canvas, 9, 0, "P");
    small_text(canvas, 9, 0, "M+", 24);

    // Row 2 legends.
    for (col, big, small) in [
        (0, "A", "log"),
        (1, "S", "ln"),
        (3, "F", "√"),
        (7, "K", "×"),
        (8, "L", "+/-"),
    ] {
        big_text(canvas, col, 1, big);
        small_text(canvas, col, 1, small, if col == 8 { 20 } else { 23 });
    }
    big_text(canvas, 2, 1, "D");
    canvas.text_centered("x", KEY_X[2] + 10, KEY_Y[1] + 4, 25, KEY_INK);
    canvas.text_centered("y", KEY_X[2] + 22, KEY_Y[1] - 7, 18, KEY_INK);
    // Square-root symbol with its overbar.
    canvas.line(
        KEY_X[3] + 4,
        KEY_Y[1] + 8,
        KEY_X[3] + 10,
        KEY_Y[1] + 15,
        3,
        KEY_INK,
    );
    canvas.line(
        KEY_X[3] + 10,
        KEY_Y[1] + 15,
        KEY_X[3] + 18,
        KEY_Y[1] - 9,
        3,
        KEY_INK,
    );
    canvas.fill(
        rect((KEY_X[3] + 18) as usize, (KEY_Y[1] - 12) as usize, 13, 4),
        KEY_INK,
    );
    for (col, big, digit) in [(4, "G", "4"), (5, "H", "5"), (6, "J", "6")] {
        big_text(canvas, col, 1, big);
        badge(canvas, col, 1, digit);
    }
    // Double up arrow + M-.
    let cx = KEY_X[9];
    let cy = KEY_Y[1];
    canvas.triangle(cx - 12, cy - 6, 9, (0, -1), KEY_INK);
    canvas.triangle(cx - 12, cy + 4, 9, (0, -1), KEY_INK);
    canvas.text_centered("M-", cx + 15, cy + 2, 23, KEY_INK);

    // Row 3 legends.
    big_text(canvas, 0, 2, "Z");
    small_text(canvas, 0, 2, "(", 30);
    big_text(canvas, 1, 2, "X");
    small_text(canvas, 1, 2, "π", 28);
    big_text(canvas, 2, 2, "C");
    small_text(canvas, 2, 2, "Exp", 22);
    big_text(canvas, 3, 2, "V");
    small_text(canvas, 3, 2, "Ac", 22);
    for (col, big, digit) in [(4, "B", "1"), (5, "N", "2"), (6, "M", "3")] {
        big_text(canvas, col, 2, big);
        badge(canvas, col, 2, digit);
    }
    // Solid up triangle + dash.
    let cx = KEY_X[7];
    let cy = KEY_Y[2];
    canvas.triangle(cx - 12, cy + 2, 12, (0, -1), KEY_INK);
    canvas.fill(rect((cx + 5) as usize, (cy - 2) as usize, 15, 4), KEY_INK);
    // 空格 =.
    canvas.text_centered("空格", KEY_X[8] - 11, KEY_Y[2], 22, KEY_INK);
    canvas.text_centered("=", KEY_X[8] + 24, KEY_Y[2], 26, KEY_INK);
    // Double down arrow + MC.
    let cx = KEY_X[9];
    let cy = KEY_Y[2];
    canvas.triangle(cx - 13, cy - 8, 8, (0, 1), KEY_INK);
    canvas.triangle(cx - 13, cy + 1, 8, (0, 1), KEY_INK);
    canvas.text_centered("MC", cx + 16, cy + 2, 22, KEY_INK);

    // Row 4 legends.
    canvas.text_centered("跳出", KEY_X[0], KEY_Y[3], 24, KEY_INK);
    canvas.text_centered("中英数", KEY_X[1], KEY_Y[3], 20, KEY_INK);
    canvas.text_centered("输入法", KEY_X[2], KEY_Y[3] - 9, 20, KEY_INK);
    canvas.text_centered("C", KEY_X[2], KEY_Y[3] + 13, 19, KEY_INK);
    canvas.text_centered("Shift", KEY_X[3], KEY_Y[3], 24, KEY_INK);
    canvas.text_centered("符", KEY_X[4] - 20, KEY_Y[3] - 10, 20, KEY_INK);
    canvas.text_centered("号", KEY_X[4] - 20, KEY_Y[3] + 10, 20, KEY_INK);
    badge(canvas, 4, 3, "0");
    draw_icon_key(canvas, 5);
    canvas.triangle(KEY_X[6], KEY_Y[3], 19, (-1, 0), KEY_INK);
    canvas.triangle(KEY_X[7] - 15, KEY_Y[3], 15, (0, 1), KEY_INK);
    canvas.text_centered("+", KEY_X[7] + 12, KEY_Y[3], 32, KEY_INK);
    canvas.triangle(KEY_X[8], KEY_Y[3], 19, (1, 0), KEY_INK);
    canvas.text_centered("输", KEY_X[9] - 22, KEY_Y[3] - 10, 19, KEY_INK);
    canvas.text_centered("入", KEY_X[9] - 22, KEY_Y[3] + 10, 19, KEY_INK);
    canvas.text_centered("MR", KEY_X[9] + 15, KEY_Y[3] + 2, 20, KEY_INK);

    // Printed captions above each row.
    let caps = CAPTION_INK;
    sup_text(canvas, "sin", "⁻¹", KEY_X[0], 914, 21, 16, caps);
    sup_text(canvas, "cos", "⁻¹", KEY_X[1], 914, 21, 16, caps);
    sup_text(canvas, "tan", "⁻¹", KEY_X[2], 914, 21, 16, caps);
    canvas.text_centered("hyp", KEY_X[3], 914, 21, caps);
    for (col, mark) in [(6, "-"), (7, "/"), (8, "?"), (9, "*")] {
        canvas.text_centered(mark, KEY_X[col] + 4, 912, 22, caps);
    }

    sup_text(canvas, "10", "x", KEY_X[0], 1004, 21, 15, caps);
    sup_text(canvas, "e", "x", KEY_X[1], 1004, 23, 15, caps);
    canvas.text_centered("x", KEY_X[2] - 14, 1004, 21, caps);
    canvas.line(KEY_X[2] - 4, 1008, KEY_X[2] + 1, 1016, 2, caps);
    canvas.line(KEY_X[2] + 1, 1016, KEY_X[2] + 5, 998, 2, caps);
    canvas.fill(rect((KEY_X[2] + 5) as usize, 995, 18, 2), caps);
    canvas.text_centered("y", KEY_X[2] + 15, 1006, 16, caps);
    sup_text(canvas, "x", "2", KEY_X[3], 1004, 21, 15, caps);

    canvas.text_centered(")", KEY_X[0] - 10, 1094, 22, caps);
    canvas.text_centered("x!", KEY_X[1], 1094, 20, caps);
    canvas.text_centered("o''", KEY_X[2], 1094, 20, caps);

    canvas.text_centered("Caps", KEY_X[2] + 2, 1188, 18, caps);
    canvas.text_centered("选字", KEY_X[3], 1188, 19, caps);
    canvas.text_centered(",", KEY_X[5] + 2, 1186, 22, caps);
}

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    draw_lid(canvas);
    draw_deck_shell(canvas);
    draw_hinge(canvas);
    draw_deck_details(canvas, &mut keys);
    keys
}
