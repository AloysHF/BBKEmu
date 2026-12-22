//! Code-drawn BBK 6988 shell.
//!
//! Coordinates are measured on res/6988.png (1094x1237): a black clamshell
//! with blue media tiles down both sides of a green-grey panel, a white
//! wordmark, a white cylindrical hinge, and a pale silver deck carrying cream
//! digit keys, black oval letter keys, a cyan Shift key, silver command pills
//! and a round chrome navigation wheel.

use bbkemu_core::input::BbkKey;

use super::kit;
use super::{add_key, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1094, 1237);
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 0,
    width: 1094,
    height: 1237,
};
pub(super) const GLASS: Rect = Rect {
    x: 206,
    y: 79,
    width: 681,
    height: 423,
};
pub(super) const COLOUR: bool = false;

const INK: u32 = 0x0016_1618;
const WHITE_INK: u32 = 0x00F4_F4F4;
const RED_INK: u32 = 0x00A4_2834;
const SHIFT_INK: u32 = 0x008E_DCD8;
const BRAND_INK: u32 = 0x00E8_E8EA;
const GLASS_TOP: u32 = 0x0073_7C69;
const GLASS_BOTTOM: u32 = 0x006E_7764;
const GLASS_SHADE: u32 = 0x000C_0E0C;
const DECK_RIGHT: u32 = 0x00CF_D5CD;
const TILE_INK: u32 = 0x0006_1018;

const SCREWS: [(i32, i32); 4] = [(36, 32), (1057, 32), (36, 1201), (1057, 1201)];

const DIGIT_X: [i32; 10] = [90, 181, 271, 363, 454, 544, 635, 726, 817, 908];
const DIGIT_TOP: [&str; 10] = ["'", "·", "'", "!", "@", "−", "?", "*", "(", ")"];
const DIGIT_LABEL: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
const SYMBOL_X: [i32; 10] = [63, 157, 238, 328, 420, 517, 616, 708, 798, 886];
const SYMBOLS: [&str; 10] = ["π", "(−)", "", "x!", "+/-", "", "+", "−", "×", "÷"];
const CAP_INK: u32 = 0x0055_7367;
const SYMBOL_INK: u32 = 0x006E_7D73;

const Q_X: [i32; 10] = [88, 179, 271, 362, 454, 545, 636, 728, 820, 912];
const Q_LABELS: [&str; 10] = ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"];
const A_X: [i32; 9] = [130, 223, 315, 407, 499, 591, 683, 775, 868];
const A_LABELS: [&str; 9] = ["A", "S", "D", "F", "G", "H", "J", "K", "L"];
const Z_X: [i32; 7] = [192, 285, 377, 470, 562, 655, 748];
const Z_LABELS: [&str; 7] = ["Z", "X", "C", "V", "B", "N", "M"];

/// Pill key: label, code, centre x, top y, body width, first glyph centre,
/// glyph pitch and label baseline centre y.
type Pill = (&'static str, BbkKey, i32, i32, i32, i32, i32, i32);
const PILLS: [Pill; 5] = [
    ("一键通", BbkKey::Search, 116, 1041, 96, 93, 18, 1032),
    ("输入法", BbkKey::Input, 251, 1041, 96, 232, 17, 1029),
    ("字体", BbkKey::Insert, 384, 1041, 96, 366, 32, 1028),
    ("帮助", BbkKey::Help, 518, 1040, 96, 503, 32, 1027),
    ("空格", BbkKey::Space, 651, 1040, 96, 631, 31, 1027),
];

/// Letter keys: horizontal nudge, vertical nudge and stretch tuned per glyph
/// against the photographed legends.
const Q_ADJ: [(i32, i32, f32); 10] = [
    (-3, 0, 1.05),
    (0, 0, 1.05),
    (-2, -2, 0.94),
    (1, -2, 0.98),
    (0, -3, 0.86),
    (3, -3, 0.84),
    (1, -2, 1.09),
    (2, -2, 1.43),
    (2, -1, 1.02),
    (-1, -2, 1.02),
];
const A_ADJ: [(i32, i32, f32); 9] = [
    (-1, 0, 0.98),
    (-1, -2, 0.98),
    (0, -2, 1.09),
    (0, -3, 0.98),
    (1, -3, 1.02),
    (1, -2, 1.16),
    (2, -2, 1.12),
    (2, -2, 1.09),
    (3, -1, 0.97),
];
const Z_ADJ: [(i32, i32, f32); 7] = [
    (-2, 3, 1.13),
    (-2, 1, 1.05),
    (1, 1, 1.02),
    (2, 1, 0.95),
    (1, 1, 1.06),
    (1, 1, 1.20),
    (0, 2, 1.17),
];

/// Red digit centres relative to the key centre.
const RED_DX: [i32; 10] = [-3, -1, 2, -1, 2, 3, 3, 4, 4, 1];
const RED_ST: [f32; 10] = [1.2, 2.05, 1.58, 1.94, 1.47, 1.94, 1.96, 2.05, 2.08, 2.05];
/// Superscript legend offset (dx, dy) from the key centre.
const SUP_POS: [(i32, i32); 10] = [
    (2, 1),
    (1, -2),
    (2, -2),
    (3, 1),
    (2, 0),
    (3, -3),
    (1, 1),
    (0, -2),
    (-2, -1),
    (1, 0),
];

const BOTTOM: [(&str, BbkKey, i32); 4] = [
    ("发音", BbkKey::Spk, 110),
    ("目录", BbkKey::HomeMenu, 205),
    ("新英汉", BbkKey::EcSj, 300),
    ("朗文", BbkKey::Dlg, 394),
];

#[derive(Clone, Copy)]
enum Icon {
    NewBook,
    AncientBook,
    OneKey,
    Usb,
    Longman,
    Modern,
    Voice,
    Disc,
}

struct Tile {
    fx: i32,
    fy: i32,
    fw: i32,
    fh: i32,
    bx: i32,
    by: i32,
    bw: i32,
    bh: i32,
    band_top: i32,
    label: &'static str,
    label_x: i32,
    label_y: i32,
    stretch: f32,
    icon: Icon,
    key: BbkKey,
}

const TILES: [Tile; 8] = [
    Tile {
        fx: 81,
        fy: 55,
        fw: 110,
        fh: 127,
        bx: 92,
        by: 66,
        bw: 88,
        bh: 106,
        band_top: 144,
        label: "新英汉",
        label_x: 137,
        label_y: 158,
        stretch: 0.87,
        icon: Icon::NewBook,
        key: BbkKey::Help,
    },
    Tile {
        fx: 82,
        fy: 173,
        fw: 109,
        fh: 123,
        bx: 93,
        by: 184,
        bw: 87,
        bh: 101,
        band_top: 259,
        label: "古汉语",
        label_x: 137,
        label_y: 272,
        stretch: 0.88,
        icon: Icon::AncientBook,
        key: BbkKey::Search,
    },
    Tile {
        fx: 82,
        fy: 286,
        fw: 110,
        fh: 122,
        bx: 93,
        by: 297,
        bw: 88,
        bh: 100,
        band_top: 371,
        label: "一键通",
        label_x: 137,
        label_y: 382,
        stretch: 0.86,
        icon: Icon::OneKey,
        key: BbkKey::Zy,
    },
    Tile {
        fx: 82,
        fy: 397,
        fw: 111,
        fh: 120,
        bx: 93,
        by: 408,
        bw: 89,
        bh: 98,
        band_top: 479,
        label: "U 盘",
        label_x: 137,
        label_y: 491,
        stretch: 0.92,
        icon: Icon::Usb,
        key: BbkKey::Input,
    },
    Tile {
        fx: 901,
        fy: 54,
        fw: 111,
        fh: 129,
        bx: 912,
        by: 65,
        bw: 89,
        bh: 107,
        band_top: 144,
        label: "朗文双解",
        label_x: 959,
        label_y: 159,
        stretch: 0.95,
        icon: Icon::Longman,
        key: BbkKey::Dlg,
    },
    Tile {
        fx: 902,
        fy: 172,
        fw: 110,
        fh: 125,
        bx: 913,
        by: 183,
        bw: 88,
        bh: 103,
        band_top: 259,
        label: "现代汉语",
        label_x: 956,
        label_y: 271,
        stretch: 0.88,
        icon: Icon::Modern,
        key: BbkKey::HomeMenu,
    },
    Tile {
        fx: 902,
        fy: 287,
        fw: 110,
        fh: 121,
        bx: 913,
        by: 298,
        bw: 88,
        bh: 99,
        band_top: 371,
        label: "英美发音",
        label_x: 957,
        label_y: 382,
        stretch: 0.87,
        icon: Icon::Voice,
        key: BbkKey::EcSw,
    },
    Tile {
        fx: 902,
        fy: 398,
        fw: 110,
        fh: 119,
        bx: 913,
        by: 409,
        bw: 88,
        bh: 97,
        band_top: 480,
        label: "256MB",
        label_x: 957,
        label_y: 492,
        stretch: 0.80,
        icon: Icon::Disc,
        key: BbkKey::Ce,
    },
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    draw_body(canvas);
    draw_glass(canvas);
    draw_tiles(canvas, &mut keys);
    draw_brand(canvas);
    draw_hinge(canvas);
    draw_band(canvas);
    draw_grille(canvas);
    draw_deck(canvas);
    draw_captions(canvas);
    draw_digits(canvas, &mut keys);
    draw_letter_rows(canvas, &mut keys);
    draw_arrows(canvas, &mut keys);
    draw_pills(canvas, &mut keys);
    draw_bottom(canvas, &mut keys);
    draw_nav(canvas, &mut keys);
    keys
}

// ---------------------------------------------------------------------------
// Body
// ---------------------------------------------------------------------------

fn draw_body(canvas: &mut Canvas) {
    canvas.rounded(rect(3, 1, 1088, 1235), 44, 0x0014_1416);
    canvas.rounded_paint(rect(6, 3, 1082, 1231), 42, |row| body_color(row as i32 + 3));

    // Top bevel.
    canvas.rounded(rect(14, 7, 1066, 2), 1, 0x0056_5658);
    canvas.rounded(rect(22, 9, 1050, 1), 0, 0x0030_3032);

    // Side bevels.
    canvas.rounded(rect(8, 52, 2, 1136), 1, 0x0048_4848);
    canvas.rounded(rect(11, 52, 1, 1136), 0, 0x0028_282A);
    canvas.rounded(rect(1084, 52, 3, 1136), 1, 0x003C_3C3E);

    // Bottom bevel.
    canvas.rounded(rect(50, 1226, 994, 2), 1, 0x0044_4446);

    // Hinge end caps.
    canvas.rounded(rect(8, 584, 83, 84), 14, 0x0022_2224);
    canvas.rounded_ring(rect(8, 584, 83, 84), 14, 2, 0x003E_3E40);
    canvas.rounded(rect(1003, 584, 83, 84), 14, 0x0020_2022);
    canvas.rounded_ring(rect(1003, 584, 83, 84), 14, 2, 0x003A_3A3C);

    for (cx, cy) in SCREWS {
        screw(canvas, cx, cy);
    }
}

fn body_color(y: i32) -> u32 {
    if y < 581 {
        0x0015_1517
    } else if y < 671 {
        0x001F_1F21
    } else if y < 755 {
        0x0024_2424
    } else if y < 1084 {
        0x0020_2020
    } else {
        0x001C_1C1E
    }
}

fn screw(canvas: &mut Canvas, cx: i32, cy: i32) {
    canvas.ellipse(cx, cy, 14, 14, 0x000A_0A0C);
    canvas.ellipse(cx, cy, 12, 12, 0x0028_282A);
    canvas.ellipse_paint(cx, cy, 10, 10, |dx, dy| {
        let d = (((dx + 3) * (dx + 3) + (dy + 3) * (dy + 3)) as f32).sqrt() / 15.0;
        let k = (1.0 - d).clamp(0.0, 1.0);
        let v = 0x26 + (k * 0x52 as f32) as u32;
        (v << 16) | (v << 8) | (v + 2)
    });
    canvas.ellipse_alpha(cx - 3, cy - 4, 3, 2, 0x00FF_FFFF, 90);
}

// ---------------------------------------------------------------------------
// Panel
// ---------------------------------------------------------------------------

fn glass_base(row: i32) -> u32 {
    let t = (row.clamp(0, 422) * 255 / 422) as u32;
    mix(GLASS_TOP, GLASS_BOTTOM, t, 255)
}

fn draw_glass(canvas: &mut Canvas) {
    canvas.rounded(rect(190, 65, 712, 452), 22, 0x000B_0B0D);
    canvas.rounded_paint(GLASS, 10, |row| glass_base(row as i32));

    const TOP: [f32; 9] = [0.67, 0.53, 0.40, 0.30, 0.22, 0.13, 0.07, 0.03, 0.0];
    const BOTTOM: [f32; 6] = [0.33, 0.20, 0.15, 0.09, 0.05, 0.03];
    const LEFT: [f32; 10] = [0.59, 0.44, 0.38, 0.29, 0.21, 0.15, 0.10, 0.06, 0.04, 0.02];
    const RIGHT: [f32; 8] = [0.46, 0.36, 0.27, 0.21, 0.13, 0.10, 0.06, 0.03];

    let gx = GLASS.x as i32;
    let gy = GLASS.y as i32;
    let gw = GLASS.width as i32;
    let gh = GLASS.height as i32;

    for (i, w) in TOP.iter().enumerate() {
        let color = blend(glass_base(i as i32), GLASS_SHADE, *w);
        canvas.rounded(rect(gx + 8, gy + i as i32, gw - 16, 1), 0, color);
    }
    for (i, w) in BOTTOM.iter().enumerate() {
        let row = gh - 1 - i as i32;
        let color = blend(glass_base(row), GLASS_SHADE, *w);
        canvas.rounded(rect(gx + 8, gy + row, gw - 16, 1), 0, color);
    }
    for (i, w) in LEFT.iter().enumerate() {
        let x = gx + i as i32;
        canvas.rounded_paint(rect(x, gy + 8, 1, gh - 16), 0, |row| {
            blend(glass_base(row as i32 + 8), GLASS_SHADE, *w)
        });
    }
    for (i, w) in RIGHT.iter().enumerate() {
        let x = gx + gw - 1 - i as i32;
        canvas.rounded_paint(rect(x, gy + 8, 1, gh - 16), 0, |row| {
            blend(glass_base(row as i32 + 8), GLASS_SHADE, *w)
        });
    }
}

// ---------------------------------------------------------------------------
// Media tiles
// ---------------------------------------------------------------------------

fn draw_tiles(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for tile in TILES {
        canvas.rounded(
            rect(tile.fx - 1, tile.fy - 1, tile.fw + 2, tile.fh + 2),
            13,
            0x000A_0A0A,
        );
        canvas.rounded_paint(rect(tile.fx, tile.fy, tile.fw, tile.fh), 12, |row| {
            let t = (row as f32 / (tile.fh as f32 - 1.0)).clamp(0.0, 1.0);
            if t < 0.08 {
                mix_f(0x00A8_A8A8, 0x00B8_B8B8, t / 0.08)
            } else if t < 0.85 {
                0x00B8_B8B8
            } else {
                mix_f(0x00B8_B8B8, 0x00BC_BCBC, (t - 0.85) / 0.15)
            }
        });
        canvas.rounded_ring(
            rect(tile.fx + 1, tile.fy + 1, tile.fw - 2, tile.fh - 2),
            11,
            1,
            0x00D2_D2D2,
        );
        canvas.rounded_ring(
            rect(tile.fx + 7, tile.fy + 7, tile.fw - 14, tile.fh - 14),
            6,
            1,
            0x00CE_CECE,
        );
        canvas.rounded(
            rect(tile.bx - 2, tile.by - 2, tile.bw + 4, tile.bh + 4),
            10,
            0x0006_1024,
        );
        paint_tile_face(canvas, &tile);
        paint_tile_band(canvas, &tile);
        draw_icon(canvas, tile.icon);
        canvas.text_centered_bold_stretched(
            tile.label,
            tile.label_x,
            tile.label_y,
            20,
            TILE_INK,
            0.0,
            tile.stretch,
            2,
            1,
        );
        add_key(
            keys,
            tile.key,
            tile.label_x,
            tile.by + tile.bh / 2,
            tile.bw + 16,
            tile.bh + 16,
        );
    }
}

fn corner_inset(edge: i32, radius: i32) -> i32 {
    if edge < radius {
        let d = radius - edge;
        radius - isqrt(radius * radius - d * d)
    } else {
        0
    }
}

fn paint_tile_face(canvas: &mut Canvas, tile: &Tile) {
    let radius = 8i32;
    for col in 0..tile.bw {
        let inset = corner_inset(col.min(tile.bw - 1 - col), radius);
        let y0 = tile.by + inset;
        let h = tile.bh - inset * 2;
        canvas.rounded_paint(rect(tile.bx + col, y0, 1, h), 0, |row| {
            tile_bg(col, row as i32 + inset, tile.bw, tile.bh)
        });
    }
}

fn tile_bg(col: i32, row: i32, bw: i32, bh: i32) -> u32 {
    let fx = col as f32 / bw as f32;
    let fy = row as f32 / bh as f32;
    let mut c = 0x0000_64CEu32;
    let dx = (fx - 0.92) * bw as f32;
    let dy = (fy - 0.02) * bh as f32;
    let d1 = (dx * dx + dy * dy).sqrt() / 54.0;
    let w1 = (1.0 - d1).clamp(0.0, 1.0).powf(1.3);
    c = mix_f(c, 0x0040_C2FA, w1 * 0.95);
    let w2 = ((fy - 0.66) / 0.34).clamp(0.0, 1.0) * (0.25 + 0.55 * fx);
    c = mix_f(c, 0x0010_A0F0, w2 * 0.75);
    let ax = (fx - 0.03) * bw as f32;
    let ay = (fy - 0.34) * bh as f32;
    let d3 = (ax * ax + ay * ay).sqrt() / 30.0;
    let w3 = (1.0 - d3).clamp(0.0, 1.0) * 0.45;
    mix_f(c, 0x0000_9CE6, w3)
}

fn paint_tile_band(canvas: &mut Canvas, tile: &Tile) {
    let top = tile.band_top;
    let h = tile.by + tile.bh - top;
    let radius = 8i32;
    for col in 0..tile.bw {
        let cut = corner_inset(col.min(tile.bw - 1 - col), radius);
        let color = band_color(col as f32 / tile.bw as f32);
        canvas.rounded_paint(rect(tile.bx + col, top, 1, h - cut), 0, |_| color);
    }
}

fn band_color(t: f32) -> u32 {
    const STOPS: [(f32, u32); 6] = [
        (0.0, 0x0000_7EDE),
        (0.22, 0x0000_8CE8),
        (0.48, 0x0004_A4F8),
        (0.72, 0x0020_B4F8),
        (0.90, 0x004C_BCF8),
        (1.0, 0x0058_C0F8),
    ];
    ramp(&STOPS, t.clamp(0.0, 1.0))
}

fn draw_icon(canvas: &mut Canvas, icon: Icon) {
    match icon {
        Icon::NewBook => icon_new_book(canvas),
        Icon::AncientBook => icon_ancient_book(canvas),
        Icon::OneKey => icon_one_key(canvas),
        Icon::Usb => icon_usb(canvas),
        Icon::Longman => icon_longman(canvas),
        Icon::Modern => icon_modern(canvas),
        Icon::Voice => icon_voice(canvas),
        Icon::Disc => icon_disc(canvas),
    }
}

fn shade<F: Fn(i32, i32) -> Option<u32>>(
    canvas: &mut Canvas,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    f: F,
) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            if let Some(color) = f(x, y) {
                canvas.put(x, y, color);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn rrect_sdf(x: f32, y: f32, cx: f32, cy: f32, hw: f32, hh: f32, angle: f32, r: f32) -> f32 {
    let (s, c) = angle.sin_cos();
    let dx = x - cx;
    let dy = y - cy;
    let lx = dx * c + dy * s;
    let ly = -dx * s + dy * c;
    let qx = lx.abs() - (hw - r);
    let qy = ly.abs() - (hh - r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

/// Rotated rounded rectangle textured in local coordinates `(lx, ly)`.
#[allow(clippy::too_many_arguments)]
fn rrect_tex<F: Fn(f32, f32) -> u32>(
    canvas: &mut Canvas,
    cx: f32,
    cy: f32,
    hw: f32,
    hh: f32,
    angle: f32,
    r: f32,
    tex: F,
) {
    let (s, c) = angle.sin_cos();
    let margin = (hw + hh) as i32 + 2;
    let x0 = cx as i32 - margin;
    let y0 = cy as i32 - margin;
    let x1 = cx as i32 + margin;
    let y1 = cy as i32 + margin;
    shade(canvas, x0, y0, x1, y1, |x, y| {
        let px = x as f32 + 0.5;
        let py = y as f32 + 0.5;
        if rrect_sdf(px, py, cx, cy, hw, hh, angle, r) > 0.0 {
            return None;
        }
        let dx = px - cx;
        let dy = py - cy;
        let lx = dx * c + dy * s;
        let ly = -dx * s + dy * c;
        Some(tex(lx, ly))
    });
}

#[allow(clippy::too_many_arguments)]
fn rrect(canvas: &mut Canvas, cx: f32, cy: f32, hw: f32, hh: f32, angle: f32, r: f32, color: u32) {
    rrect_tex(canvas, cx, cy, hw, hh, angle, r, |_, _| color);
}

/// Rotated rounded rectangle with a dark outline drawn around the fill.
#[allow(clippy::too_many_arguments)]
fn rrect_outlined(
    canvas: &mut Canvas,
    cx: f32,
    cy: f32,
    hw: f32,
    hh: f32,
    angle: f32,
    r: f32,
    outline: u32,
    tex: impl Fn(f32, f32) -> u32,
) {
    rrect_tex(
        canvas,
        cx,
        cy,
        hw + 1.3,
        hh + 1.3,
        angle,
        r + 1.0,
        |_, _| outline,
    );
    rrect_tex(canvas, cx, cy, hw, hh, angle, r, tex);
}

/// Fill an arbitrary polygon, texturing each pixel with its screen position.
fn poly_tex<F: Fn(i32, i32) -> u32>(canvas: &mut Canvas, pts: &[(f32, f32)], f: F) {
    let mut x0 = f32::MAX;
    let mut x1 = f32::MIN;
    let mut y0 = f32::MAX;
    let mut y1 = f32::MIN;
    for &(px, py) in pts {
        x0 = x0.min(px);
        x1 = x1.max(px);
        y0 = y0.min(py);
        y1 = y1.max(py);
    }
    let n = pts.len();
    for y in y0.floor() as i32..=y1.ceil() as i32 {
        for x in x0.floor() as i32..=x1.ceil() as i32 {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let mut inside = false;
            for i in 0..n {
                let (xi, yi) = pts[i];
                let (xj, yj) = pts[(i + 1) % n];
                if (yi > py) != (yj > py) && px < xi + (py - yi) * (xj - xi) / (yj - yi) {
                    inside = !inside;
                }
            }
            if inside {
                canvas.put(x, y, f(x, y));
            }
        }
    }
}

/// Coordinates `(s, t)` of a point in the frame `o + s * u + t * v`.
fn local(o: (f32, f32), u: (f32, f32), v: (f32, f32), x: f32, y: f32) -> (f32, f32) {
    let det = u.0 * v.1 - u.1 * v.0;
    let dx = x - o.0;
    let dy = y - o.1;
    ((dx * v.1 - dy * v.0) / det, (u.0 * dy - u.1 * dx) / det)
}

fn icon_new_book(canvas: &mut Canvas) {
    const A: f32 = 0.583;
    // Page block peeking out above the top edge of the cover.
    canvas.poly(&[(126, 69), (174, 83), (171, 101), (125, 77)], 0x0030_383E);
    canvas.poly(&[(127, 72), (172, 85), (168, 98), (127, 76)], 0x00F6_F8F8);
    canvas.poly(&[(160, 81), (172, 85), (168, 98), (157, 93)], 0x00C8_CCD0);
    canvas.poly(&[(136, 76), (168, 87), (167, 90), (135, 79)], 0x00DC_E0E4);
    // Red hardcover: spine on the left, cover with white title.
    rrect_outlined(
        canvas,
        138.0,
        108.5,
        30.0,
        22.0,
        A,
        1.5,
        0x0038_0A0C,
        |lx, ly| {
            let mut c = mix_f(
                0x00E6_2C26,
                0x00C4_1418,
                (((ly + 22.0) / 44.0) * 0.7 + ((lx + 30.0) / 60.0) * 0.3).clamp(0.0, 1.0),
            );
            if lx < -18.0 {
                c = mix_f(
                    0x00D0_1C1E,
                    0x00A8_1014,
                    ((lx + 30.0) / 12.0).clamp(0.0, 1.0),
                );
                if (-27.0..-21.0).contains(&lx) && (-19.0..17.0).contains(&ly) {
                    let band = ((ly + 20.0) / 4.0).floor() as i32;
                    if band % 4 != 0 && band % 4 != 3 {
                        c = if band % 2 == 0 {
                            0x00E8_C050
                        } else {
                            0x00DE_9030
                        };
                    }
                }
            } else {
                if (-20.0..-9.0).contains(&ly) && (-15.0..26.0).contains(&lx) {
                    let stroke = ((lx + 15.0) / 3.4).floor() as i32;
                    let gap = (lx + 15.0) % 3.4;
                    if stroke % 2 == 0 && gap < 2.6 {
                        c = 0x00F8_F6F0;
                    } else if ly > -13.0 {
                        c = 0x00B0_1418;
                    }
                }
                if (2.0..9.0).contains(&ly) && (-16.0..27.0).contains(&lx) {
                    c = 0x0040_1014;
                }
                if (10.5..12.5).contains(&ly) && (-8.0..24.0).contains(&lx) {
                    c = 0x00EC_E8E2;
                }
            }
            c
        },
    );
    // Green leaf band across the lower-left corner.
    rrect_outlined(
        canvas,
        116.0,
        128.0,
        20.0,
        8.5,
        0.50,
        7.0,
        0x00F2_F2EA,
        |lx, ly| {
            if ly.abs() < 1.3 && (-10.0..12.0).contains(&lx) {
                0x00E8_F0E4
            } else {
                mix_f(
                    0x000A_4E1C,
                    0x002E_8C3C,
                    ((lx + 20.0) / 40.0).clamp(0.0, 1.0),
                )
            }
        },
    );
    // Yellow page tab at the left tip.
    rrect_outlined(
        canvas,
        97.0,
        121.0,
        4.0,
        6.0,
        0.15,
        1.8,
        0x00A8_7418,
        |_lx, ly| {
            mix_f(
                0x00F2_C844,
                0x00E0_A42C,
                ((ly + 6.0) / 12.0).clamp(0.0, 1.0),
            )
        },
    );
    // White page edge along the foot.
    rrect_outlined(
        canvas,
        127.0,
        141.0,
        21.0,
        2.4,
        0.15,
        1.2,
        0x0038_1418,
        |_lx, _ly| 0x00EC_EEEA,
    );
}

fn icon_ancient_book(canvas: &mut Canvas) {
    const A: f32 = 0.50;
    // White page block at the top right.
    rrect_outlined(
        canvas,
        151.0,
        204.0,
        21.0,
        9.0,
        A,
        1.5,
        0x0034_4048,
        |_lx, ly| {
            if ((ly + 4.0) / 3.0).floor() as i32 % 2 == 0 {
                0x00E8_ECF0
            } else {
                0x00FA_FAFC
            }
        },
    );
    // Blue cover.
    rrect_outlined(
        canvas,
        147.0,
        229.0,
        27.0,
        25.0,
        A,
        2.5,
        0x0008_1C4C,
        |lx, ly| {
            let mut c = mix_f(
                0x000E_3A8E,
                0x0018_4CB0,
                ((ly + 25.0) / 50.0).clamp(0.0, 1.0),
            );
            // Red title band with yellow lettering.
            if ly > -14.0 && ly < -5.0 {
                c = if (lx * 0.5).sin() > 0.2 {
                    0x00E8_C050
                } else {
                    0x00C8_2A24
                };
            }
            // Orange price block at the right of the band.
            if ly > -4.0 && ly < 5.0 && lx > 10.0 && lx < 24.0 {
                c = 0x00E8_9A38;
            }
            // White rule near the bottom.
            if ly > 19.0 && ly < 21.5 && lx > -22.0 && lx < 20.0 {
                c = 0x00E8_EEF4;
            }
            c
        },
    );
    // Orange spine down the left.
    rrect_outlined(
        canvas,
        114.0,
        216.0,
        9.0,
        30.0,
        A,
        2.0,
        0x0070_2A10,
        |lx, ly| {
            let base = mix_f(
                0x00C8_5A22,
                0x00F0_8A3C,
                ((lx + 9.0) / 18.0).clamp(0.0, 1.0),
            );
            if (-5.0..5.0).contains(&lx) && (-24.0..18.0).contains(&ly) {
                let band = ((ly + 24.0) / 6.0).floor() as i32;
                if band % 2 == 0 {
                    0x00F8_E0B4
                } else {
                    0x00E8_6A28
                }
            } else {
                base
            }
        },
    );
    // Dark foot of the spine.
    rrect(canvas, 104.0, 240.0, 8.0, 4.0, A, 1.5, 0x0010_1018);
}

fn icon_one_key(canvas: &mut Canvas) {
    // Deep-blue diamond plate.
    rrect_tex(canvas, 138.0, 335.0, 35.0, 34.0, 0.79, 5.0, |_lx, ly| {
        let k = ((ly + 34.0) / 68.0).clamp(0.0, 1.0);
        mix_f(0x0010_3E96, 0x001C_56B4, k)
    });
    // White circular arrow, open on the right.
    let (cx, cy) = (139.0f32, 337.0f32);
    shade(canvas, 108, 306, 170, 368, |x, y| {
        let dx = x as f32 + 0.5 - cx;
        let dy = y as f32 + 0.5 - cy;
        let d = dx.hypot(dy);
        if d < 16.5 || d > 25.5 {
            return None;
        }
        let ang = dy.atan2(dx);
        // Gap between about -20 and +32 degrees on the right.
        if ang > -0.38 && ang < 0.58 {
            return None;
        }
        Some(if dy < -8.0 && dx < 6.0 {
            0x00F6_F7F4
        } else {
            0x00E4_E8E6
        })
    });
    // Arrowhead at the top right of the ring.
    canvas.poly(
        &[(151, 314), (170, 326), (155, 336), (158, 326)],
        0x00F4_F5F2,
    );
    // White hand / page glyph in the middle.
    canvas.poly(
        &[
            (132, 336),
            (140, 328),
            (150, 332),
            (154, 341),
            (162, 336),
            (167, 343),
            (162, 352),
            (150, 357),
            (137, 355),
            (129, 346),
            (126, 340),
        ],
        0x00EE_F1F0,
    );
    canvas.poly(
        &[(140, 344), (156, 340), (160, 346), (146, 352)],
        0x00D2_E0EA,
    );
}

fn icon_usb(canvas: &mut Canvas) {
    const A: f32 = 0.64;
    // Metal connector.
    rrect_outlined(
        canvas,
        115.0,
        424.0,
        11.0,
        9.5,
        A,
        1.5,
        0x0028_2C30,
        |lx, ly| {
            if lx > -4.0 && lx < 4.0 && ly > -4.0 && ly < 4.0 {
                0x0030_3438
            } else {
                mix_f(
                    0x00E8_EAEC,
                    0x00A8_ACB0,
                    ((lx + 11.0) / 22.0).clamp(0.0, 1.0),
                )
            }
        },
    );
    // Silver body with a bright left edge and dark markings.
    rrect_outlined(
        canvas,
        147.0,
        451.0,
        36.0,
        15.0,
        A,
        4.0,
        0x0028_2C30,
        |lx, ly| {
            let mut c = mix_f(
                0x00E0_E4E8,
                0x009C_A0A4,
                ((ly + 15.0) / 30.0).clamp(0.0, 1.0),
            );
            if lx < -29.0 {
                c = 0x00F8_F8FA;
            }
            if ly < -11.0 {
                c = 0x00F2_F4F6;
            }
            if lx > -14.0 && lx < 8.0 && ly > -5.0 && ly < 5.0 {
                let mark = ((lx + 14.0) / 5.0).floor() as i32;
                if mark % 2 == 0 && ly.abs() < 3.5 {
                    c = 0x0074_787C;
                }
            }
            c
        },
    );
}

fn icon_longman(canvas: &mut Canvas) {
    // White pages along the top.
    poly_tex(
        canvas,
        &[(951.0, 69.0), (992.0, 85.0), (999.0, 104.0), (953.0, 77.0)],
        |x, y| {
            let (s, t) = local(
                (952.0, 70.0),
                (40.0, 15.0),
                (3.0, 9.0),
                x as f32 + 0.5,
                y as f32 + 0.5,
            );
            if t > 0.78 || s > 0.88 {
                0x00B4_B8BC
            } else if t > 0.5 || (s * 13.0).sin() > 0.45 {
                0x00D8_DCDF
            } else {
                0x00F4_F5F4
            }
        },
    );
    // Cover: navy top with white lettering, orange lower half.
    poly_tex(
        canvas,
        &[
            (952.0, 73.0),
            (998.0, 104.0),
            (966.0, 144.0),
            (940.0, 143.0),
            (927.0, 139.0),
            (920.0, 134.0),
            (917.0, 126.0),
            (919.0, 118.0),
            (948.0, 76.0),
        ],
        |x, y| {
            let (s, t) = local(
                (952.0, 73.0),
                (46.0, 31.0),
                (-34.0, 53.0),
                x as f32 + 0.5,
                y as f32 + 0.5,
            );
            if s < 0.13 {
                let mut c = mix_f(0x000C_1020, 0x0018_1C30, (s / 0.13).clamp(0.0, 1.0));
                if (0.14..0.82).contains(&t) && (0.02..0.10).contains(&s) {
                    let band = (t * 24.0).floor() as i32;
                    if band % 4 != 0 && band % 4 != 3 {
                        c = if band % 2 == 0 {
                            0x00EC_ECEC
                        } else {
                            0x00C8_C8CC
                        };
                    }
                }
                return c;
            }
            let mut c;
            if t < 0.46 {
                c = mix_f(0x0010_1E52, 0x0008_0E2A, (s / 0.95).clamp(0.0, 1.0));
                if (0.10..0.30).contains(&t) && (0.28..0.62).contains(&s) {
                    let cell = ((s - 0.28) * 16.0).floor() as i32;
                    if cell % 2 == 0 {
                        c = 0x00D8_2C24;
                    }
                }
                if (0.31..0.42).contains(&t) && (0.18..0.78).contains(&s) {
                    let stroke = ((s - 0.18) * 24.0).floor() as i32;
                    let gap = ((s - 0.18) * 24.0) % 1.0;
                    if stroke % 2 == 0 && gap < 0.7 && (t * 14.0) % 1.0 < 0.8 {
                        c = 0x00E8_ECF0;
                    }
                }
                if s > 0.92 {
                    c = 0x0004_0818;
                }
            } else {
                c = mix_f(
                    0x00F2_9C1C,
                    0x00D8_7A0A,
                    ((s + t - 0.5) / 1.3).clamp(0.0, 1.0),
                );
                if t < 0.50 {
                    c = 0x00E8_E4D6;
                } else if t < 0.52 {
                    c = 0x00C8_7A10;
                } else if (s * 11.0).sin() + (t * 17.0).cos() > 1.15 {
                    c = 0x00E2_860E;
                } else if t > 0.9 && s < 0.7 {
                    c = 0x00F8_AC2C;
                }
                if s > 0.94 {
                    c = 0x0078_4206;
                }
            }
            if t < 0.02 {
                c = 0x0006_0A18;
            }
            c
        },
    );
}

fn icon_modern(canvas: &mut Canvas) {
    // Page block above the cover's top edge.
    poly_tex(
        canvas,
        &[
            (953.0, 185.0),
            (994.0, 201.0),
            (999.0, 219.0),
            (953.0, 192.0),
        ],
        |x, y| {
            let (s, t) = local(
                (953.0, 186.0),
                (40.0, 16.0),
                (3.0, 9.0),
                x as f32 + 0.5,
                y as f32 + 0.5,
            );
            if t > 0.82 || s > 0.9 {
                0x00B4_B8BC
            } else if t > 0.55 || (s * 12.0).sin() > 0.55 {
                0x00DC_E0E4
            } else {
                0x00F6_F8F8
            }
        },
    );
    // Deep blue cover with red spine and title band.
    poly_tex(
        canvas,
        &[
            (953.0, 187.0),
            (999.0, 219.0),
            (967.0, 258.0),
            (920.0, 240.0),
        ],
        |x, y| {
            let (s, t) = local(
                (953.0, 187.0),
                (46.0, 32.0),
                (-33.0, 53.0),
                x as f32 + 0.5,
                y as f32 + 0.5,
            );
            if s < 0.14 {
                let mut c = mix_f(0x00D8_2A20, 0x00F2_4A34, (s / 0.14).clamp(0.0, 1.0));
                if (0.15..0.82).contains(&t) && (0.02..0.11).contains(&s) {
                    let band = (t * 26.0).floor() as i32;
                    if band % 4 != 0 && band % 4 != 3 {
                        c = if band % 2 == 0 {
                            0x00F8_F2E6
                        } else {
                            0x00EE_D488
                        };
                    }
                }
                if s < 0.02 || t > 0.95 {
                    c = 0x0030_0C0C;
                }
                return c;
            }
            let mut c = mix_f(0x0010_2068, 0x001E_3894, ((s + t) * 0.5).clamp(0.0, 1.0));
            if (0.10..0.34).contains(&t) && (0.18..0.96).contains(&s) {
                let stroke = ((s - 0.18) * 26.0).floor() as i32;
                let gap = ((s - 0.18) * 26.0) % 1.0;
                c = if stroke % 2 == 0 && gap < 0.72 && (t * 12.0) % 1.0 < 0.78 {
                    0x00F6_EAB0
                } else {
                    0x00C0_2018
                };
            }
            if (0.44..0.62).contains(&t) && (0.22..0.82).contains(&s) {
                let row = (t * 16.0).floor() as i32;
                if row % 3 == 0 && ((s * 20.0).floor() as i32 % 3) != 2 {
                    c = 0x00E4_E8F2;
                }
            }
            if (0.76..0.84).contains(&t) && (0.25..0.75).contains(&s) {
                c = 0x00A8_BCE4;
            }
            if s > 0.93 || t > 0.96 {
                c = 0x0006_0C24;
            }
            c
        },
    );
}

fn icon_voice(canvas: &mut Canvas) {
    const A: f32 = -0.43;
    // Dark cable stub behind the lower right.
    rrect(canvas, 970.0, 357.0, 12.0, 8.0, A, 3.0, 0x0016_161A);
    rrect(canvas, 958.0, 366.0, 7.0, 5.0, A, 2.0, 0x001E_1E22);
    // Silver capsule.
    rrect_outlined(
        canvas,
        955.0,
        332.0,
        16.0,
        29.0,
        A,
        15.0,
        0x001A_1C20,
        |lx, ly| {
            let across = ((lx + 16.0) / 32.0).clamp(0.0, 1.0);
            let along = ((ly + 29.0) / 58.0).clamp(0.0, 1.0);
            let mut v = 236.0 - across * 120.0 - along * 18.0;
            // Specular band along the upper left.
            if (lx + 6.0).abs() < 4.0 {
                v += 18.0;
            }
            let v = v.clamp(40.0, 255.0) as u32;
            (v << 16) | (v << 8) | (v + 4)
        },
    );
    // Dark grille bands across the lower end.
    rrect(canvas, 964.0, 356.0, 13.0, 3.0, A, 1.5, 0x0038_3C40);
    rrect(canvas, 967.0, 362.0, 10.0, 2.0, A, 1.0, 0x0028_2A2E);
    // Side screws.
    canvas.ellipse(937, 347, 3, 3, 0x0020_2024);
    canvas.ellipse(971, 330, 3, 3, 0x0024_2428);
}

fn icon_disc(canvas: &mut Canvas) {
    let (cx, cy) = (956.0f32, 451.0f32);
    let (rx, ry) = (38.0f32, 30.0f32);
    shade(canvas, 916, 419, 996, 483, |x, y| {
        let dx = (x as f32 + 0.5 - cx) / rx;
        let dy = (y as f32 + 0.5 - cy) / ry;
        let d = dx.hypot(dy);
        if d > 1.0 {
            return None;
        }
        let ang = dy.atan2(dx);
        let mut v = 236.0 - d * 46.0 + (ang * 3.0).sin() * 10.0;
        if d > 0.93 {
            v += 24.0;
        }
        let v = v.clamp(150.0, 255.0) as u32;
        Some((v << 16) | ((v + 3) << 8) | (v + 6))
    });
    // Hub rings.
    canvas.ellipse_ring(956, 451, 17, 15, 2, 0x00E8_F2FA);
    canvas.ellipse(956, 451, 15, 13, 0x0022_8AD8);
    canvas.ellipse(956, 451, 11, 10, 0x0016_58B8);
    canvas.ellipse(956, 451, 7, 7, 0x0008_247A);
    canvas.ellipse(952, 444, 3, 2, 0x00D8_ECFA);
}

// ---------------------------------------------------------------------------
// Wordmark, hinge, band, grille, deck
// ---------------------------------------------------------------------------

fn draw_brand(canvas: &mut Canvas) {
    canvas.text_centered_bold_stretched("步步高", 543, 535, 34, BRAND_INK, 0.22, 1.38, 2, 1);
}

fn draw_hinge(canvas: &mut Canvas) {
    const STOPS: [(i32, u32); 15] = [
        (0, 0x00E4_E0DA),
        (1, 0x00E5_E0D8),
        (3, 0x00D9_D8D3),
        (9, 0x00E5_E4E1),
        (19, 0x00F2_F1EF),
        (25, 0x00F8_F7F5),
        (31, 0x00F8_F7F6),
        (39, 0x00F0_EFED),
        (49, 0x00E7_E5E2),
        (59, 0x00E4_E2DF),
        (69, 0x00DB_DAD6),
        (79, 0x00C7_C6C1),
        (85, 0x00B6_B2AD),
        (87, 0x00A9_A5A0),
        (88, 0x00A0_9C98),
    ];
    // Dark groove above the bar.
    canvas.rounded(rect(14, 570, 1066, 2), 0, 0x000C_0C0C);
    canvas.rounded(rect(14, 572, 1066, 8), 0, 0x0002_0202);
    canvas.rounded(rect(14, 580, 1066, 1), 0, 0x0011_1111);
    // Shaded metal end caps with a soft horizontal highlight.
    const CAP: [u32; 90] = [
        8, 9, 11, 13, 16, 19, 21, 22, 24, 27, 28, 30, 36, 40, 44, 52, 59, 67, 78, 85, 92, 96, 99,
        101, 103, 104, 104, 103, 101, 99, 88, 74, 61, 52, 44, 38, 32, 29, 27, 22, 20, 18, 18, 17,
        17, 15, 14, 12, 12, 13, 13, 15, 17, 20, 21, 22, 23, 25, 27, 30, 30, 31, 31, 31, 31, 31, 30,
        29, 29, 22, 18, 15, 13, 12, 12, 11, 10, 10, 8, 7, 5, 4, 3, 3, 2, 1, 0, 0, 1, 3,
    ];
    for (x0, x1) in [(9, 87), (1006, 1084)] {
        for (i, v) in CAP.iter().enumerate() {
            let color = (*v << 16) | (*v << 8) | (*v * 9 / 10 + 2);
            canvas.rounded(rect(x0, 581 + i as i32, x1 - x0, 1), 0, color);
        }
    }
    canvas.rounded(rect(91, 580, 911, 91), 10, 0x0010_1010);
    canvas.rounded_paint(rect(92, 581, 909, 89), 9, |row| ramp_i(&STOPS, row as i32));
    // Highlight along the top edge of the bar.
    canvas.rounded(rect(94, 564, 906, 1), 0, 0x0020_2020);
    canvas.rounded(rect(94, 565, 906, 1), 0, 0x003C_3C3C);
    canvas.rounded(rect(94, 566, 906, 1), 0, 0x002A_2A2A);
}

fn draw_band(canvas: &mut Canvas) {
    // Band between the hinge and the deck.
    for x in 14..1078 {
        let t = ((x - 14) * 255 / 1063) as u32;
        let color = mix(0x002A_2A2A, 0x001A_1A1C, t, 255);
        canvas.rounded_paint(rect(x, 684, 1, 70), 0, |_| color);
    }
    // Seam below the hinge.
    const ROWS: [u32; 14] = [
        0x002C_2C2C,
        0x0008_0808,
        0x000E_0E0E,
        0x0040_4040,
        0x0066_6666,
        0x0035_3535,
        0x0028_2828,
        0x0028_2828,
        0x0028_2828,
        0x0026_2626,
        0x0026_2626,
        0x0028_2828,
        0x0027_2727,
        0x0027_2727,
    ];
    for (i, color) in ROWS.iter().enumerate() {
        canvas.rounded(rect(14, 670 + i as i32, 1066, 1), 0, *color);
    }
    // The lip is brighter across the centre of the device.
    const LIP: [u32; 10] = [
        0x0092_9292,
        0x0068_6868,
        0x0044_4444,
        0x004B_4B4B,
        0x0057_5757,
        0x0062_6262,
        0x005C_5C5C,
        0x0012_1212,
        0x0007_0707,
        0x0014_1414,
    ];
    for (i, color) in LIP.iter().enumerate() {
        canvas.rounded(rect(94, 674 + i as i32, 908, 1), 0, *color);
    }
    // Shadow above the deck.
    canvas.rounded(rect(22, 744, 1050, 5), 0, 0x0010_1010);
    canvas.rounded(rect(22, 749, 1050, 4), 0, 0x0004_0404);
}

fn draw_grille(canvas: &mut Canvas) {
    for i in 0..37 {
        let x = 77 + (i * 935 + 18) / 36;
        canvas.ellipse(x, 696, 6, 4, 0x0004_0404);
        canvas.ellipse(x + 1, 695, 4, 3, 0x0018_1818);
    }
    for i in 0..36 {
        let x = 90 + (i * 908 + 17) / 35;
        canvas.ellipse(x, 708, 6, 4, 0x0004_0404);
        canvas.ellipse(x + 1, 707, 4, 3, 0x0018_1818);
    }
}

fn draw_deck(canvas: &mut Canvas) {
    canvas.rounded(rect(21, 755, 1048, 328), 24, DECK_RIGHT);
    for x in 21..1069 {
        let t = (x - 21) as f32 / 1047.0;
        let base = ramp(&DECK_STOPS, t);
        canvas.rounded_paint(rect(x, 755, 1, 328), 0, |row| deck_row(base, row as i32));
    }
    // Bright bevel following the perimeter of the deck plate.
    canvas.rounded_ring(rect(22, 756, 1046, 326), 23, 2, 0x00E4_E8E1);
    canvas.rounded(rect(44, 1078, 1004, 1), 0, 0x00E8_EBE6);
    canvas.rounded(rect(44, 1080, 1004, 2), 1, 0x00FA_FAFB);
}

const DECK_STOPS: [(f32, u32); 4] = [
    (0.0, 0x00E6_EBE6),
    (0.25, 0x00DF_E4DE),
    (0.6, 0x00D6_DBD3),
    (1.0, 0x00CF_D5CD),
];

fn deck_row(base: u32, row: i32) -> u32 {
    if row >= 327 {
        0x00FA_FAFB
    } else if row >= 325 {
        blend(base, 0x00FF_FFFF, 0.35)
    } else if row == 0 {
        blend(base, 0x00FF_FFFF, 0.85)
    } else {
        base
    }
}

// ---------------------------------------------------------------------------
// Printed legends
// ---------------------------------------------------------------------------

fn draw_captions(canvas: &mut Canvas) {
    for (i, sym) in SYMBOLS.iter().enumerate() {
        if !sym.is_empty() {
            canvas.text_centered_sheared(sym, SYMBOL_X[i], 787, 15, SYMBOL_INK, 0.25);
        }
    }
    canvas.ellipse_ring(238, 788, 4, 4, 1, SYMBOL_INK);
    canvas.ellipse(517, 786, 4, 4, 0x0059_9C82);
    canvas.text_centered_sheared("In", 974, 788, 15, SYMBOL_INK, 0.25);

    const ABOVE: [(&str, i32); 9] = [
        ("MC", 90),
        ("MR", 179),
        ("MS", 270),
        ("M+", 360),
        ("√x", 451),
        ("xʸ", 548),
        ("10ˣ", 640),
        ("eˣ", 727),
        ("log", 819),
    ];
    for (text, cx) in ABOVE {
        canvas.text_centered_sheared(text, cx, 870, 15, CAP_INK, 0.28);
    }

    const BELOW: [(&str, i32); 8] = [
        ("Caps", 86),
        ("sin", 175),
        ("cos", 276),
        ("tan", 367),
        ("Inv", 454),
        ("hyp", 548),
        ("1/x", 643),
        ("Ac", 736),
    ];
    for (text, cx) in BELOW {
        canvas.text_centered_sheared(text, cx, 939, 15, CAP_INK, 0.28);
    }

    canvas.text_sheared("RESET", 44, 895, 14, CAP_INK, 0.20);
    canvas.ellipse(95, 890, 4, 4, 0x000C_0E0C);
    canvas.ellipse_ring(95, 890, 4, 4, 1, 0x004C_544C);
}

// ---------------------------------------------------------------------------
// Keys
// ---------------------------------------------------------------------------

fn draw_digits(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for i in 0..10 {
        let cx = DIGIT_X[i];
        digit_face(canvas, cx, 751);
        let (sx, sy) = SUP_POS[i];
        let sx = cx + sx;
        let sy = 740 + sy;
        match i {
            0 | 2 => {
                canvas.poly(
                    &[
                        (sx, sy - 4),
                        (sx + 2, sy - 4),
                        (sx + 2, sy),
                        (sx - 1, sy + 4),
                        (sx - 2, sy + 3),
                        (sx, sy),
                    ],
                    INK,
                );
            }
            1 => {
                canvas.rounded(rect(sx - 1, sy - 2, 4, 4), 1, INK);
            }
            4 => {
                canvas.text_centered("@", sx, sy, 14, INK);
            }
            5 => {
                canvas.rounded(rect(sx - 7, sy - 1, 14, 2), 1, INK);
            }
            8 => {
                canvas.text_centered("(", sx, sy, 14, INK);
            }
            9 => {
                canvas.text_centered(")", sx, sy, 14, INK);
            }
            _ => {
                canvas.text_centered_bold(DIGIT_TOP[i], sx, sy, 16, INK, 2, 1);
            }
        }
        canvas.text_centered_bold_stretched(
            DIGIT_LABEL[i],
            cx + RED_DX[i],
            760,
            15,
            RED_INK,
            0.22,
            RED_ST[i],
            2,
            1,
        );
        add_key(keys, kit::ROW_DIGITS[i], cx, 750, 54, 48);
    }

    // Red power key.
    let cx = 1000;
    let cy = 751;
    digit_face(canvas, cx, cy);
    canvas.ellipse_arc(cx, cy + 1, 10, 10, 3, 305.0, 360.0, RED_INK);
    canvas.ellipse_arc(cx, cy + 1, 10, 10, 3, 0.0, 235.0, RED_INK);
    canvas.rounded(rect(cx - 2, cy - 12, 4, 13), 2, RED_INK);
    add_key(keys, BbkKey::OnOff, cx, cy, 54, 48);
}

fn digit_face(canvas: &mut Canvas, cx: i32, cy: i32) {
    // Dark bezel: black outer edge with a grey bevel lit from above.
    canvas.ellipse(cx - 1, cy + 2, 31, 28, 0x000A_0A0A);
    canvas.ellipse_paint(cx - 1, cy + 1, 29, 26, |_dx, dy| {
        let k = (dy as f32 / 26.0).clamp(-1.0, 1.0);
        let v = (12.0 + (k + 1.0) * 28.0).clamp(0.0, 255.0) as u32;
        (v << 16) | (v << 8) | v
    });
    // Bright dished face.
    canvas.ellipse_paint(cx - 1, cy, 27, 23, |dx, dy| {
        let top_shadow = ((-dy as f32 - 13.0) / 9.0).clamp(0.0, 1.0);
        let sheen = (-((dy as f32 + 9.0) / 6.0).powi(2)).exp();
        let right = (dx as f32 / 27.0).clamp(0.0, 1.0);
        let low_right =
            ((dx as f32 - 4.0) / 23.0).clamp(0.0, 1.0) * ((dy as f32 + 2.0) / 22.0).clamp(0.0, 1.0);
        let lip = ((dy as f32 - 18.0) / 5.0).clamp(0.0, 1.0);
        let v = (223.0 + sheen * 14.0 - top_shadow * 12.0 - right * 13.0 - low_right * 14.0
            + lip * 12.0)
            .clamp(185.0, 255.0) as u32;
        (v << 16) | ((v + 2) << 8) | (v - 1)
    });
}

fn draw_letter_rows(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (i, code) in kit::ROW_QWERTY.iter().enumerate() {
        oval_key(canvas, Q_X[i], 828, 42, 34);
        let (dx, dy, stretch) = Q_ADJ[i];
        canvas.text_centered_bold_stretched(
            Q_LABELS[i],
            Q_X[i] - 4 + dx,
            826 + dy,
            40,
            WHITE_INK,
            0.28,
            stretch,
            2,
            2,
        );
        add_key(keys, *code, Q_X[i], 828, 80, 62);
    }
    for (i, code) in kit::ROW_ASDF.iter().enumerate() {
        oval_key(canvas, A_X[i], 904, 44, 34);
        let (dx, dy, stretch) = A_ADJ[i];
        canvas.text_centered_bold_stretched(
            A_LABELS[i],
            A_X[i] - 4 + dx,
            903 + dy,
            40,
            WHITE_INK,
            0.28,
            stretch,
            2,
            2,
        );
        add_key(keys, *code, A_X[i], 904, 80, 62);
    }
    oval_key(canvas, 1004, 828, 42, 34);
    canvas.text_centered_bold_stretched("删除", 1004, 825, 20, WHITE_INK, 0.0, 1.05, 2, 1);
    add_key(keys, BbkKey::Del, 1004, 828, 80, 62);

    oval_key(canvas, 91, 980, 49, 39);
    canvas.text_centered_bold_stretched("Shift", 85, 981, 26, SHIFT_INK, 0.20, 1.14, 2, 2);
    add_key(keys, BbkKey::Modify, 91, 980, 94, 72);

    for (i, code) in kit::ROW_ZXCV.iter().enumerate() {
        oval_key(canvas, Z_X[i], 980, 43, 34);
        let (dx, dy, stretch) = Z_ADJ[i];
        canvas.text_centered_bold_stretched(
            Z_LABELS[i],
            Z_X[i] - 4 + dx,
            978 + dy,
            40,
            WHITE_INK,
            0.28,
            stretch,
            2,
            2,
        );
        add_key(keys, *code, Z_X[i], 980, 80, 60);
    }
}

fn oval_key(canvas: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32) {
    // Bright bevel halo that separates the key from the deck.
    canvas.ellipse_paint(cx, cy + 1, rx + 1, ry + 1, |_dx, dy| {
        let k = (dy as f32 / ry as f32).clamp(-1.0, 1.0);
        let v = (248.0 - k.max(0.0) * 30.0).clamp(0.0, 255.0) as u32;
        (v << 16) | ((v + 2) << 8) | v
    });
    // Dark outer rim.
    canvas.ellipse(cx, cy, rx, ry, 0x001C_201C);
    // Olive-grey rim, brighter along the top.
    canvas.ellipse_paint(cx, cy, rx - 1, ry - 1, |dx, dy| {
        let k = ((-dy as f32 * 0.8 - dx as f32 * 0.25) / ry as f32 + 0.5).clamp(0.0, 1.0);
        mix_f(0x0034_3A36, 0x005E_665C, k)
    });
    // Glossy black face.
    canvas.ellipse_paint(cx - 1, cy, rx - 4, ry - 4, |dx, dy| {
        let top = ((-dy as f32) / ry as f32).clamp(0.0, 1.0);
        let low = (dy as f32 / ry as f32).clamp(0.0, 1.0);
        let right = (dx as f32 / rx as f32).clamp(0.0, 1.0);
        let v = (24.0 * top - low * 26.0 - right * 8.0 + 4.0).clamp(0.0, 40.0) as u32;
        (v << 16) | ((v + 2) << 8) | v
    });
    // Tiny specular dot at the upper right.
    canvas.ellipse_alpha(cx + rx / 2, cy - ry * 76 / 100, 1, 1, 0x00FF_FFFF, 230);
}

fn draw_arrows(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (ux, uy) = (979, 907);
    let (dx, dy) = (1013, 997);
    canvas.ellipse(ux, uy, 41, 41, 0x000A_0A0C);
    canvas.ellipse(dx, dy, 41, 41, 0x000A_0A0C);
    canvas.poly(
        &[
            (ux - 26, uy + 4),
            (dx - 26, dy + 4),
            (dx + 26, dy - 4),
            (ux + 26, uy - 4),
        ],
        0x000A_0A0C,
    );
    canvas.ellipse_arc(ux, uy, 40, 40, 2, 190.0, 330.0, 0x003E_4240);
    canvas.ellipse_arc(dx, dy, 40, 40, 2, 190.0, 330.0, 0x003E_4240);

    for (cx, cy, up) in [(ux, uy, true), (dx, dy, false)] {
        canvas.ellipse(cx, cy, 29, 28, 0x0016_1818);
        canvas.ellipse_vgrad(cx, cy, 27, 26, 0x00C8_CCC8, 0x00F0_F2F0);
        canvas.ellipse_ring(cx, cy, 27, 26, 2, 0x00F8_FAF8);
        canvas.ellipse_alpha(cx - 6, cy - 8, 12, 8, 0x00FF_FFFF, 90);
        let sign = if up { -1 } else { 1 };
        let outer = [
            (cx, cy + sign * 11),
            (cx - 10, cy - sign * 5),
            (cx - 5, cy - sign * 5),
            (cx, cy + sign * 3),
            (cx + 5, cy - sign * 5),
            (cx + 10, cy - sign * 5),
        ];
        let inner = [
            (cx, cy + sign * 9),
            (cx - 7, cy - sign * 4),
            (cx - 4, cy - sign * 4),
            (cx, cy + sign * 2),
            (cx + 4, cy - sign * 4),
            (cx + 7, cy - sign * 4),
        ];
        canvas.poly(&outer, 0x0078_7C78);
        canvas.poly(&inner, 0x00C4_C8C4);
    }
    add_key(keys, BbkKey::Up, ux, uy, 54, 54);
    add_key(keys, BbkKey::Down, dx, dy, 54, 54);
}

fn draw_pills(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (label, code, cx, top, w, first, pitch, ly) in PILLS {
        let x0 = cx - w / 2;
        // Shadow crescent peeking out of the right end of the capsule.
        canvas.ellipse(x0 + w - 2, top + 16, 5, 10, 0x0008_0808);
        // Shadow crescent at the right end and under the capsule.
        canvas.rounded(rect(x0 + 2, top + 2, w - 2, 25), 11, 0x000A_0A0A);
        let radius = 11i32;
        let height = 27;
        for col in 0..w {
            let inset = corner_inset(col.min(w - 1 - col), radius);
            let h = height - inset * 2;
            let t = (col as f32 + 0.5) / w as f32;
            canvas.rounded_paint(rect(x0 + col, top + inset, 1, h), 0, |row| {
                pill_color(col, row as i32 + inset, t)
            });
        }
        // Bright left cap, dark right flank with its own specular rim.
        canvas.ellipse_alpha(x0 + 4, top + 12, 2, 7, 0x00FF_FFFF, 210);
        canvas.ellipse_alpha(x0 + w - 5, top + 15, 2, 8, 0x0000_0000, 140);
        canvas.ellipse_alpha(x0 + w - 1, top + 12, 1, 6, 0x00FF_FFFF, 230);
        for (i, ch) in label.chars().enumerate() {
            if ch == '一' {
                canvas.rounded(
                    rect(first + i as i32 * pitch - 7, ly, 15, 2),
                    1,
                    0x0037_3E35,
                );
                continue;
            }
            canvas.text_centered(
                &ch.to_string(),
                first + i as i32 * pitch,
                ly,
                15,
                0x0037_3E35,
            );
        }
        add_key(keys, code, cx, top + 13, w, 30);
    }
}

fn pill_color(col: i32, row: i32, t: f32) -> u32 {
    const PROFILE: [i32; 27] = [
        236, 250, 220, 160, 200, 222, 231, 238, 245, 250, 247, 245, 232, 212, 234, 196, 106, 114,
        132, 106, 120, 172, 88, 74, 100, 12, 32,
    ];
    let _ = col;
    let mut v = PROFILE[row.clamp(0, 26) as usize] as f32;
    let k = if row > 15 {
        52.0
    } else if row >= 4 {
        85.0 * (row as f32 - 3.0) / 12.0
    } else {
        0.0
    };
    v -= (t - 0.5) * k;
    let v = v.clamp(0.0, 255.0) as u32;
    (v << 16) | (v << 8) | v
}

fn draw_bottom(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (label, code, cx) in BOTTOM {
        canvas.text_centered_bold_stretched(label, cx, 1099, 18, 0x00E6_E6E8, 0.0, 0.90, 2, 1);
        white_key(canvas, cx);
        add_key(keys, code, cx, 1140, 72, 46);
    }

    silver_oval(canvas, 509, 1136, 33, 29);
    canvas.text_centered_bold_stretched("Esc", 509, 1136, 24, 0x002E_342C, 0.30, 1.05, 1, 1);
    add_key(keys, BbkKey::Exit, 509, 1136, 62, 52);

    silver_oval(canvas, 655, 1136, 72, 27);
    canvas.text_centered_bold_stretched("Enter", 655, 1136, 28, 0x002E_342C, 0.30, 1.18, 1, 1);
    add_key(keys, BbkKey::Enter, 655, 1136, 140, 50);
}

fn white_key(canvas: &mut Canvas, cx: i32) {
    // Deep recess behind the cap.
    canvas.ellipse(cx + 1, 1142, 41, 27, 0x0003_0303);
    canvas.ellipse(cx + 1, 1141, 40, 26, 0x0009_0909);
    // Lower skirt of the cap, visible below the crease.
    canvas.ellipse_paint(cx, 1141, 33, 21, |_dx, dy| {
        const SKIRT: [u32; 13] = [
            242, 239, 230, 229, 178, 131, 123, 121, 143, 156, 156, 118, 51,
        ];
        let v = SKIRT[(dy - 7).clamp(0, 12) as usize];
        (v << 16) | (v << 8) | v.saturating_sub(2)
    });
    // Glossy top surface with a crease near its lower edge.
    canvas.ellipse_paint(cx + 1, 1134, 33, 17, |_dx, dy| {
        let mut v: f32 = 250.0;
        if dy < -13 {
            v += (-13 - dy) as f32 * 1.4;
        }
        if dy > 6 {
            v -= (dy - 6) as f32 * 1.6;
        }
        if dy == 13 || dy == 14 {
            v *= 0.77;
        }
        let v = v.clamp(0.0, 255.0) as u32;
        (v << 16) | ((v + 1).min(255) << 8) | v.saturating_sub(2)
    });
    // Specular glow along the top rim.
    canvas.ellipse_alpha(cx, 1121, 20, 3, 0x00FF_FFFF, 120);
}

fn silver_oval(canvas: &mut Canvas, cx: i32, cy: i32, rx: i32, ry: i32) {
    canvas.ellipse(cx, cy + 2, rx + 2, ry + 2, 0x0006_0607);
    canvas.ellipse(cx, cy, rx + 1, ry + 1, 0x000C_0C0D);
    canvas.ellipse_vgrad(cx, cy, rx, ry, 0x00D6_DCD6, 0x00A6_ACA6);
    canvas.ellipse_arc(cx, cy, rx - 1, ry - 1, 3, 185.0, 315.0, 0x00F4_F6F4);
    canvas.ellipse_arc(cx, cy, rx - 1, ry - 1, 2, 25.0, 130.0, 0x0088_8E88);
}

fn draw_nav(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (cx, cy) = (880, 1080);
    canvas.ellipse(cx, cy, 99, 94, 0x000E_0E0E);
    canvas.ellipse_paint(cx, cy, 92, 88, |dx, dy| {
        let l = (-dx as f32 / 92.0).clamp(0.0, 1.0);
        let r = (dx as f32 / 92.0).clamp(0.0, 1.0);
        let t = (-dy as f32 / 88.0).clamp(0.0, 1.0);
        let b = (dy as f32 / 88.0).clamp(0.0, 1.0);
        let v = (190.0 + l * 62.0 + r * 18.0 - t * 10.0 - b * 22.0).clamp(0.0, 255.0) as u32;
        (v << 16) | ((v + 2) << 8) | v
    });
    canvas.ellipse(cx, cy, 80, 76, 0x0038_3A38);
    canvas.ellipse_paint(cx, cy, 78, 74, |dx, dy| {
        let l = (-dx as f32 / 78.0).clamp(0.0, 1.0);
        let r = (dx as f32 / 78.0).clamp(0.0, 1.0);
        let t = (-dy as f32 / 74.0).clamp(0.0, 1.0);
        let b = (dy as f32 / 74.0).clamp(0.0, 1.0);
        let v = (184.0 - l * 6.0 + r * 18.0 + t * 4.0 - b * 8.0).clamp(0.0, 255.0) as u32;
        (v << 16) | ((v + 8) << 8) | v
    });

    slot(canvas, cx, 1021, 12, 32, 0x0080_8480, true);
    slot(canvas, 882, 1139, 14, 34, 0x00A0_A49E, true);
    slot(canvas, 820, 1079, 33, 15, 0x00A0_A49E, false);
    slot(canvas, 943, 1081, 33, 15, 0x00B4_B8B2, false);

    // Center button.
    canvas.ellipse(cx, cy, 42, 42, 0x00B2_B6B0);
    canvas.ellipse_paint(cx, cy, 42, 42, |_dx, dy| {
        let up = (-dy as f32 / 42.0).clamp(-1.0, 1.0);
        let v = (182.0 + up * 14.0).clamp(0.0, 255.0) as u32;
        (v << 16) | ((v + 3) << 8) | v
    });
    canvas.ellipse(cx, cy, 35, 35, 0x0044_4844);
    canvas.ellipse_paint(cx, cy, 33, 33, |dx, dy| {
        let d = (dx as f32 / 33.0) * 0.55 + (-dy as f32 / 33.0) * 0.40;
        let v = (150.0 + d * 130.0).clamp(45.0, 255.0) as u32;
        (v << 16) | ((v + 3) << 8) | v
    });
    canvas.ellipse(cx, cy, 27, 27, 0x0044_4844);
    canvas.ellipse_paint(cx, cy, 26, 26, |dx, dy| {
        let k = ((-dx as f32 - dy as f32) / 52.0).clamp(-1.0, 1.0);
        let v = (190.0 + k * 24.0).clamp(0.0, 255.0) as u32;
        (v << 16) | ((v + 3) << 8) | (v - 2)
    });

    add_key(keys, BbkKey::Up, cx, 1021, 26, 38);
    add_key(keys, BbkKey::Down, 882, 1139, 28, 42);
    add_key(keys, BbkKey::Left, 820, 1079, 38, 24);
    add_key(keys, BbkKey::Right, 943, 1081, 38, 24);
    add_key(keys, BbkKey::Help, cx, cy, 54, 54);
}

fn slot(canvas: &mut Canvas, cx: i32, cy: i32, w: i32, h: i32, fill: u32, vertical: bool) {
    let r = w.min(h) / 2;
    canvas.rounded(
        rect(cx - w / 2 - 1, cy - h / 2 - 1, w + 2, h + 2),
        (r + 1) as usize,
        0x005E_605C,
    );
    canvas.rounded(rect(cx - w / 2, cy - h / 2, w, h), r as usize, fill);
    if vertical {
        canvas.rounded(
            rect(cx + w / 2 - 3, cy - h / 2 + 3, 2, h - 7),
            1,
            0x00C4_C8C4,
        );
    } else {
        canvas.rounded(
            rect(cx - w / 2 + 3, cy + h / 2 - 3, w - 7, 2),
            1,
            0x00C4_C8C4,
        );
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn blend(base: u32, shade: u32, w: f32) -> u32 {
    let w = (w.clamp(0.0, 1.0) * 255.0) as u32;
    mix(base, shade, w, 255)
}

fn ramp(stops: &[(f32, u32)], t: f32) -> u32 {
    if t <= stops[0].0 {
        return stops[0].1;
    }
    for pair in stops.windows(2) {
        if t <= pair[1].0 {
            let span = (pair[1].0 - pair[0].0).max(0.0001);
            return mix_f(pair[0].1, pair[1].1, (t - pair[0].0) / span);
        }
    }
    stops[stops.len() - 1].1
}

fn ramp_i(stops: &[(i32, u32)], t: i32) -> u32 {
    if t <= stops[0].0 {
        return stops[0].1;
    }
    for pair in stops.windows(2) {
        if t <= pair[1].0 {
            let span = (pair[1].0 - pair[0].0).max(1);
            let k = (t - pair[0].0) as f32 / span as f32;
            return mix_f(pair[0].1, pair[1].1, k);
        }
    }
    stops[stops.len() - 1].1
}

fn mix(a: u32, b: u32, t: u32, span: u32) -> u32 {
    let mut out = 0u32;
    for shift in [16u32, 8, 0] {
        let ca = (a >> shift) & 0xFF;
        let cb = (b >> shift) & 0xFF;
        let c = (ca * (span - t) + cb * t) / span;
        out |= c << shift;
    }
    out
}

fn mix_f(a: u32, b: u32, k: f32) -> u32 {
    let k = k.clamp(0.0, 1.0);
    let mut out = 0u32;
    for shift in [16u32, 8, 0] {
        let ca = ((a >> shift) & 0xFF) as f32;
        let cb = ((b >> shift) & 0xFF) as f32;
        let c = (ca + (cb - ca) * k).round().clamp(0.0, 255.0) as u32;
        out |= c << shift;
    }
    out
}

fn isqrt(n: i32) -> i32 {
    (n.max(0) as f32).sqrt() as i32
}

fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect {
        x: x.max(0) as usize,
        y: y.max(0) as usize,
        width: width.max(1) as usize,
        height: height.max(1) as usize,
    }
}
