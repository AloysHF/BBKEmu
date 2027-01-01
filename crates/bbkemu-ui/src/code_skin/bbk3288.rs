//! Code-drawn BBK 3288 shell.
//!
//! Coordinates are measured on res/3288.png (2320x2683): a silver clamshell
//! with a translucent blue rim, a near-black lid bezel around a 1658x782
//! monochrome panel, a silver dome lid with a blue bottom reflection band
//! and a silver deck whose coloured command keys, speaker grille, navigation
//! cluster and four key rows are laid out below the panel.

use bbkemu_core::input::BbkKey;

use super::bbk7xx::{brand_with_width, rect, tone};
use super::kit::{self, Cap};
use super::{add_key, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2320, 2683);
pub(super) const DEVICE: Rect = Rect {
    x: 3,
    y: 2,
    width: 2315,
    height: 2681,
};
pub(super) const GLASS: Rect = Rect {
    x: 332,
    y: 261,
    width: 1658,
    height: 782,
};
pub(super) const COLOUR: bool = false;

const BEVEL_TOP: u32 = 0x00A9_A9AC;
const BEVEL_BOTTOM: u32 = 0x00BD_BDC0;
const FACE_TOP: u32 = 0x00D0_D0D4;
const FACE_BOTTOM: u32 = 0x00CB_CBCE;
const BEZEL_TOP: u32 = 0x0016_1616;
const BEZEL_BOTTOM: u32 = 0x0010_1010;
const BEZEL_EDGE: u32 = 0x0006_0606;
const GLASS_TOP: u32 = 0x0071_7E70;
const GLASS_BOTTOM: u32 = 0x006B_7869;
const GLASS_FRAME: u32 = 0x00D2_D2D4;
const BRAND: u32 = 0x0009_3A88;
const SIDE_LABEL: u32 = 0x00EA_EAEA;
const CAPTION: u32 = 0x0022_2428;
const INK: u32 = 0x0007_080A;
const DOT: u32 = 0x0014_171A;
const KEY_BORDER: u32 = 0x002C_2B29;
const KEY_SHADOW: u32 = 0x00A8_A7A9;

const LIGHT: Cap = Cap::new(0x00CD_CBCA, 0x00C8_C6C5, KEY_BORDER, INK);
const TEAL: Cap = Cap::new(0x000B_B4B0, 0x0002_A09C, 0x0008_3431, 0x00FF_FFFF);
const RED: Cap = Cap::new(0x00D4_4040, 0x00C6_2A2C, 0x0032_0A0A, 0x00FF_FFFF);
const NAV: Cap = Cap::new(0x0008_B0AD, 0x0002_A29E, 0x0008_3431, 0x00FF_FFFF);

const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "习语", "复合", "派生", "用法", "中英", "反查", "发音",
];
const NUMBER_X: [i32; 10] = [186, 357, 525, 694, 863, 1459, 1628, 1799, 1966, 2139];

const QWERTY: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Q, "Q", "Ac"),
    (BbkKey::W, "W", "c"),
    (BbkKey::E, "E", "+/-"),
    (BbkKey::R, "R", "%"),
    (BbkKey::T, "T", "·"),
    (BbkKey::Y, "Y", "+"),
    (BbkKey::U, "U", "−"),
    (BbkKey::I, "I", "x"),
    (BbkKey::O, "O", "÷"),
    (BbkKey::P, "P", "="),
];
const QWERTY_CAPTIONS: [&str; 10] = [
    "sin", "cos", "tan", "hyp", "10ˣ", "eˣ", "ˣ√Y", "x²", "x!", "帮助",
];
const QWERTY_X: [i32; 10] = [192, 411, 627, 843, 1056, 1269, 1482, 1695, 1910, 2127];

const ASDF: [(BbkKey, &str, &str); 9] = [
    (BbkKey::A, "A", "sin"),
    (BbkKey::S, "S", "cos"),
    (BbkKey::D, "D", "tan"),
    (BbkKey::F, "F", "1/x"),
    (BbkKey::G, "G", "log"),
    (BbkKey::H, "H", "ln"),
    (BbkKey::J, "J", "xʸ"),
    (BbkKey::K, "K", "√"),
    (BbkKey::L, "L", "π"),
];
const ASDF_CAPTIONS: [&str; 9] = [")", ",", "•", "—", "/", "?", "*", "°′″", ""];
const ASDF_X: [i32; 9] = [191, 413, 627, 843, 1058, 1270, 1484, 1700, 1916];

const ZXCV: [(BbkKey, &str, &str); 9] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ""),
    (BbkKey::C, "C", ""),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M-"),
    (BbkKey::N, "N", "Mc"),
    (BbkKey::M, "M", "MR"),
    (BbkKey::Space, "空格", "Exp"),
    (BbkKey::Zy, "Shift", ""),
];
const ZXCV_X: [i32; 9] = [189, 409, 624, 843, 1059, 1273, 1488, 1707, 1921];

const DIGITS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];

/// Outer silhouette measured on the photo: the lid is a hair narrower than
/// the deck and both the top and bottom edges curve away from the centre.
const BODY: &[(i32, i32)] = &[
    (1160, 2),
    (1100, 2),
    (1000, 3),
    (900, 5),
    (800, 7),
    (700, 10),
    (600, 14),
    (500, 18),
    (400, 23),
    (300, 29),
    (230, 34),
    (170, 40),
    (120, 51),
    (88, 66),
    (62, 88),
    (44, 118),
    (31, 156),
    (24, 205),
    (22, 300),
    (22, 600),
    (20, 1000),
    (20, 1200),
    (14, 1260),
    (7, 1305),
    (5, 1360),
    (9, 1402),
    (22, 1480),
    (24, 1500),
    (19, 1700),
    (15, 1800),
    (12, 1900),
    (9, 2000),
    (7, 2100),
    (5, 2200),
    (4, 2300),
    (3, 2380),
    (3, 2440),
    (6, 2490),
    (15, 2528),
    (32, 2554),
    (62, 2574),
    (105, 2589),
    (165, 2602),
    (250, 2613),
    (350, 2623),
    (470, 2631),
    (610, 2640),
    (800, 2648),
    (1000, 2651),
    (1070, 2652),
    (1250, 2652),
    (1340, 2651),
    (1500, 2645),
    (1700, 2635),
    (1800, 2628),
    (1900, 2621),
    (2000, 2612),
    (2100, 2602),
    (2200, 2591),
    (2245, 2578),
    (2272, 2560),
    (2292, 2538),
    (2306, 2508),
    (2313, 2468),
    (2317, 2420),
    (2315, 2300),
    (2312, 2100),
    (2307, 1900),
    (2301, 1700),
    (2297, 1500),
    (2311, 1400),
    (2316, 1300),
    (2302, 1200),
    (2299, 1000),
    (2298, 600),
    (2299, 300),
    (2299, 205),
    (2292, 156),
    (2278, 118),
    (2260, 88),
    (2232, 66),
    (2192, 51),
    (2130, 40),
    (2060, 32),
    (1980, 26),
    (1900, 22),
    (1820, 18),
    (1740, 15),
    (1660, 12),
    (1580, 10),
    (1500, 7),
    (1420, 5),
    (1340, 3),
];

/// Lid bevel plate under the silver dome face (top edge follows the rim).
const BEVEL: &[(i32, i32)] = &[
    (72, 1142),
    (72, 175),
    (73, 162),
    (76, 151),
    (82, 141),
    (89, 131),
    (97, 120),
    (109, 110),
    (128, 100),
    (150, 96),
    (200, 92),
    (250, 87),
    (300, 84),
    (350, 81),
    (400, 78),
    (450, 75),
    (500, 72),
    (550, 70),
    (600, 68),
    (650, 66),
    (700, 63),
    (750, 62),
    (800, 61),
    (850, 59),
    (900, 58),
    (950, 56),
    (1000, 55),
    (1160, 54),
    (1320, 55),
    (1420, 58),
    (1520, 61),
    (1620, 63),
    (1670, 66),
    (1720, 68),
    (1770, 70),
    (1820, 72),
    (1870, 75),
    (1920, 78),
    (1970, 81),
    (2020, 84),
    (2070, 87),
    (2120, 92),
    (2170, 96),
    (2192, 100),
    (2211, 110),
    (2223, 120),
    (2231, 131),
    (2238, 141),
    (2244, 151),
    (2247, 162),
    (2248, 175),
    (2248, 1142),
];

/// Lid face: a shallow dome along the top, straight sides and bottom.
const FACE: &[(i32, i32)] = &[
    (116, 1140),
    (116, 210),
    (140, 196),
    (180, 182),
    (220, 170),
    (300, 150),
    (380, 132),
    (460, 121),
    (540, 109),
    (620, 101),
    (700, 94),
    (780, 88),
    (860, 83),
    (940, 80),
    (1020, 78),
    (1160, 78),
    (1300, 78),
    (1340, 80),
    (1420, 82),
    (1500, 86),
    (1580, 91),
    (1660, 98),
    (1740, 106),
    (1820, 115),
    (1900, 126),
    (1980, 140),
    (2060, 157),
    (2120, 170),
    (2160, 183),
    (2204, 210),
    (2204, 1140),
];

/// Blend two packed 0xRRGGBB colours; weight runs 0..=255 from `first` to
/// `second`.
fn lerp(first: u32, second: u32, weight: u32) -> u32 {
    let channel = |shift: u32| {
        let a = (first >> shift) & 0xFF;
        let b = (second >> shift) & 0xFF;
        ((a * (255 - weight) + b * weight) / 255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

/// Scanline polygon fill with a per-row colour (the row colour receives the
/// canvas row in source pixels).
fn fill_poly(canvas: &mut Canvas, points: &[(i32, i32)], color: impl Fn(i32) -> u32) {
    let min_y = points.iter().map(|p| p.1).min().unwrap_or(0).max(0);
    let max_y = points
        .iter()
        .map(|p| p.1)
        .max()
        .unwrap_or(0)
        .min(canvas.height as i32 - 1);
    let mut crossings: Vec<f32> = Vec::new();
    for y in min_y..=max_y {
        let fy = y as f32 + 0.5;
        crossings.clear();
        for index in 0..points.len() {
            let (x0, y0) = points[index];
            let (x1, y1) = points[(index + 1) % points.len()];
            let (y0, y1) = (y0 as f32, y1 as f32);
            if (y0 <= fy && y1 > fy) || (y1 <= fy && y0 > fy) {
                let t = (fy - y0) / (y1 - y0);
                crossings.push(x0 as f32 + t * (x1 as f32 - x0 as f32));
            }
        }
        crossings.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let row_color = color(y);
        let mut index = 0;
        while index + 1 < crossings.len() {
            let start = crossings[index].ceil().max(0.0) as i32;
            let end = crossings[index + 1].floor().min(canvas.width as f32 - 1.0) as i32;
            if end >= start {
                canvas.fill(
                    Rect {
                        x: start as usize,
                        y: y as usize,
                        width: (end - start + 1) as usize,
                        height: 1,
                    },
                    row_color,
                );
            }
            index += 2;
        }
    }
}

/// Outer shell colour: translucent blue rim on the lid and hinge, silver
/// deck below.
fn body_color(y: i32) -> u32 {
    if y < 1320 {
        lerp(0x007E_A6B4, 0x006A_8E9C, (y.max(0) as u32 * 255) / 1320)
    } else if y < 1388 {
        0x0096_9699
    } else {
        let t = ((y - 1388).clamp(0, 1264) as u32 * 255) / 1264;
        lerp(0x00C4_C3C7, 0x00BB_BAC0, t)
    }
}

fn face_color(y: i32) -> u32 {
    if y < 700 {
        let t = ((y - 78).clamp(0, 622) as u32 * 255) / 622;
        lerp(FACE_TOP, 0x00CB_CBCE, t)
    } else {
        let t = ((y - 700).clamp(0, 440) as u32 * 255) / 440;
        lerp(0x00CD_CDD0, FACE_BOTTOM, t)
    }
}

/// Measured key cap: the photo shows a bright face inside a dark rim with a
/// drop shadow underneath, so the kit's 1 px edge is too thin.
#[allow(clippy::too_many_arguments)]
fn key(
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
        // Round key: soft drop shadow, bright metal ring, dark seam, then
        // the coloured cap.
        canvas.ellipse(x, y + 5, width / 2 + 9, height / 2 + 9, 0x008A_8A8D);
        canvas.ellipse(x, y, width / 2 + 9, height / 2 + 9, 0x00C6_C6C8);
        canvas.ellipse(x, y, width / 2 + 5, height / 2 + 5, 0x0030_1C1C);
        canvas.ellipse_vgrad(x, y, width / 2, height / 2, 0x00EFF9FE, look.edge);
        canvas.ellipse_vgrad(
            x,
            y - 1,
            width / 2 - 4,
            height / 2 - 5,
            look.top,
            look.bottom,
        );
        if !label.is_empty() {
            let count = label.chars().count() as f32;
            let stretch = if count >= 3.0 { 0.9 } else { 1.0 };
            canvas.text_centered_bold_stretched(
                label,
                x,
                y - 3,
                label_size + 3,
                look.ink,
                0.0,
                stretch,
                2,
                1,
            );
        }
        add_key(keys, code, x, y, width + 12, height + 12);
        return;
    }
    let left = x - width / 2;
    let top = y - height / 2;
    let r = radius as usize;
    // The upper highlight wraps around the shoulders. The dark foot is
    // wider than the seam along the top edge.
    let bounds = |dx: i32, dy: i32, dh: i32| {
        rect(
            (left + dx) as usize,
            (top + dy) as usize,
            (width - 2 * dx) as usize,
            (height + dh) as usize,
        )
    };
    canvas.rounded_vgrad(bounds(-4, -6, 10), r + 5, 0x00FCFCFE, KEY_SHADOW);
    canvas.rounded_vgrad(bounds(0, 0, 0), r, look.edge, 0x00141211);
    canvas.rounded_vgrad(bounds(5, 5, -11), r - 3, 0x00A6A5A5, 0x004F4E4C);
    canvas.rounded_vgrad(bounds(11, 8, -22), r - 8, 0x00FFFFFF, 0x00F0F0F1);
    canvas.rounded_vgrad(bounds(15, 11, -29), r - 11, look.top, look.bottom);
    if !label.is_empty() {
        canvas.text_centered_bold(label, x, y, label_size, look.ink, 2, 2);
    }
    add_key(keys, code, x, y, width, height);
}

/// A thick polyline segment drawn as a quad (for the chevron arrows).
fn thick_line(canvas: &mut Canvas, p0: (i32, i32), p1: (i32, i32), thickness: i32, color: u32) {
    let (x0, y0) = p0;
    let (x1, y1) = p1;
    let dx = (x1 - x0) as f32;
    let dy = (y1 - y0) as f32;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let half = thickness as f32 / 2.0;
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

/// The up/down keys print a chevron instead of a filled triangle.
#[allow(clippy::too_many_arguments)]
fn chevron(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    half_width: i32,
    half_height: i32,
    thickness: i32,
    up: bool,
    color: u32,
) {
    let s = if up { 1 } else { -1 };
    let tip = (cx, cy - s * half_height);
    let left = (cx - half_width, cy + s * half_height);
    let right = (cx + half_width, cy + s * half_height);
    thick_line(canvas, left, tip, thickness, color);
    thick_line(canvas, tip, right, thickness, color);
}

/// Main letter of a key row: left-aligned inside the key face so narrow and
/// wide glyphs keep the same left margin as printed on the photo.
fn big_letter(canvas: &mut Canvas, glyph: &str, key_x: i32, key_y: i32, half_width: i32) {
    let stretch = match glyph {
        "W" | "M" => 0.84,
        "C" | "I" => 0.72,
        _ => 0.79,
    };
    let x = key_x - half_width + 52 + if matches!(glyph, "W" | "M") { 9 } else { 0 };
    canvas.text_centered_bold_stretched(glyph, x, key_y - 10, 75, INK, 0.28, stretch, 8, 5);
}

/// Secondary legend printed at the right inside the key face.
fn small_legend(canvas: &mut Canvas, suffix: &str, key_x: i32, key_y: i32, half_width: i32) {
    if suffix.is_empty() {
        return;
    }
    let x = key_x + half_width - 55;
    let y = key_y + 6;
    match suffix {
        "·" => canvas.ellipse(x, y, 8, 8, INK),
        "÷" => {
            canvas.fill(rect((x - 15) as usize, (y - 3) as usize, 30, 6), INK);
            for dy in [-13, 13] {
                canvas.ellipse(x, y + dy, 5, 5, INK);
            }
        }
        "√" => {
            canvas.line(x - 18, y + 2, x - 10, y + 12, 3, INK);
            canvas.line(x - 10, y + 12, x - 3, y - 13, 3, INK);
            canvas.line(x - 3, y - 13, x + 18, y - 13, 3, INK);
        }
        "xʸ" => {
            canvas.text_centered_bold("x", x - 10, y + 3, 39, INK, 2, 1);
            canvas.text_centered_bold("y", x + 11, y - 10, 29, INK, 2, 1);
        }
        _ => {
            let size = if suffix.chars().count() == 1 { 47 } else { 38 };
            canvas.text_centered_bold(suffix, x, y, size, INK, 3, 2);
        }
    }
}

/// `sin⁻¹`, `cos⁻¹`, `tan⁻¹`: the font table's superscript minus rasterises
/// as a missing-glyph box, so the word and its raised "-1" are drawn apart.
fn inverse_caption(canvas: &mut Canvas, base: &str, key_x: i32) {
    let center = key_x - 11;
    canvas.text_centered_bold(base, center, 2070, 46, CAPTION, 2, 1);
    let right = center + Canvas::text_width(base, 46) / 2;
    thick_line(canvas, (right + 4, 2063), (right + 17, 2063), 4, CAPTION);
    canvas.text_centered_bold("1", right + 24, 2062, 28, CAPTION, 2, 1);
}

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();

    // 1. Outer silhouette: blue rim around the lid and hinge, silver deck.
    fill_poly(canvas, BODY, body_color);

    // 2. Lid bevel plate and the silver dome face.
    fill_poly(canvas, BEVEL, |y| {
        let t = ((y - 48).clamp(0, 1094) as u32 * 255) / 1094;
        lerp(BEVEL_TOP, BEVEL_BOTTOM, t)
    });
    fill_poly(canvas, FACE, face_color);
    // Nested chrome and dark seals follow the curve of the upper shell.
    for x in 22i32..2298 {
        let dx = (x - 22).min(2297 - x);
        let bow = 2 + (x - 1160).pow(2) / 26000;
        for y in bow..1150 {
            let d = super::bbk7xx::inset(dx, y - bow, 140);
            if d > 53 {
                break;
            }
            if d < 0 {
                continue;
            }
            let side = {
                tone(
                    d as usize,
                    &[
                        (0, 0x00618A99),
                        (8, 0x00D2EBF2),
                        (15, 0x007798AB),
                        (21, 0x00C2E1EE),
                        (27, 0x0027424C),
                        (32, 0x00304C55),
                        (36, 0x00A5B5BB),
                        (40, 0x003B3D40),
                        (47, 0x00D7D7DE),
                        (53, 0x00A6A6AC),
                    ],
                )
            };
            let crown = {
                tone(
                    d as usize,
                    &[
                        (0, 0x00698B97),
                        (8, 0x0082B0C2),
                        (13, 0x00F4FEFF),
                        (19, 0x007AA8BA),
                        (23, 0x0092BECE),
                        (31, 0x00152C36),
                        (36, 0x00111920),
                        (40, 0x00899298),
                        (44, 0x00191A1C),
                        (49, 0x00F4F4F7),
                        (53, 0x00ACACB0),
                    ],
                )
            };
            canvas.blend(
                x,
                y,
                lerp(crown, side, ((y - 100) * 3).clamp(0, 255) as u32),
                255,
            );
        }
    }
    for x in [116, 2203] {
        canvas.fill(rect(x, 240, 3, 840), 0x00E1E1E4);
    }

    // 3. Top latch clip: a draped shadow on the lid, a silver frame, the
    // bright upper lip, a dark slot, then the metallic lower face.
    canvas.rounded_paint(
        Rect {
            x: 1084,
            y: 74,
            width: 152,
            height: 28,
        },
        10,
        |row| {
            if row < 10 {
                lerp(0x0028_2C30, 0x0058_5C60, (row as u32 * 255) / 10)
            } else {
                lerp(0x0058_5C60, 0x00CC_CCCF, ((row - 10) as u32 * 255) / 18)
            }
        },
    );
    canvas.rounded(
        Rect {
            x: 1088,
            y: 26,
            width: 144,
            height: 56,
        },
        9,
        0x008E_969A,
    );
    canvas.rounded(
        Rect {
            x: 1094,
            y: 32,
            width: 132,
            height: 44,
        },
        6,
        0x0014_1C20,
    );
    // Bright upper lip.
    canvas.rounded(
        Rect {
            x: 1098,
            y: 28,
            width: 126,
            height: 12,
        },
        4,
        0x00F2_F8FA,
    );
    canvas.rounded(
        Rect {
            x: 1102,
            y: 34,
            width: 118,
            height: 4,
        },
        2,
        0x00B4_C4CC,
    );
    // Lower metallic face inside the frame.
    canvas.rounded_paint(
        Rect {
            x: 1100,
            y: 46,
            width: 122,
            height: 20,
        },
        5,
        |row| {
            if row < 5 {
                lerp(0x009A_A4A8, 0x0064_7076, (row as u32 * 255) / 5)
            } else if row < 13 {
                0x0064_7076
            } else {
                lerp(0x0064_7076, 0x0018_2024, ((row - 13) as u32 * 255) / 7)
            }
        },
    );

    // 4. Near-black bezel and the unpowered glass with its bright frame.
    canvas.rounded_paint(
        Rect {
            x: 205,
            y: 223,
            width: 1915,
            height: 851,
        },
        60,
        |row| lerp(BEZEL_TOP, BEZEL_BOTTOM, (row as u32 * 255) / 852),
    );
    canvas.rounded_ring(
        Rect {
            x: 205,
            y: 223,
            width: 1915,
            height: 851,
        },
        60,
        5,
        BEZEL_EDGE,
    );
    canvas.rounded(
        Rect {
            x: 318,
            y: 250,
            width: 1685,
            height: 806,
        },
        26,
        GLASS_FRAME,
    );
    canvas.rounded_vgrad(GLASS, 18, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(rect(318, 250, 1685, 806), 26, 3, 0x00FAFAFA);
    canvas.rounded_ring(rect(329, 260, 1663, 784), 18, 4, 0x00283028);
    for i in 0..12 {
        canvas.rounded_ring(
            rect(333 + i, 264 + i, 1655 - 2 * i, 776 - 2 * i),
            14 - i,
            1,
            lerp(0x004D584B, GLASS_TOP, i as u32 * 21),
        );
    }

    // 5. Brand, vertical URL, right-hand white label column and the captions.
    brand_with_width(canvas, 987, 121, 76, 341, BRAND);
    // Rotate the entire URL so the baseline runs up the left bezel.
    let mut strip = Canvas::new(520, 54, 0);
    strip.text_centered_stretched("http://www.eebbk.com", 260, 27, 38, 0x00FFFFFF, 0., 1.25);
    for (i, pixel) in strip.pixels.into_iter().enumerate() {
        canvas.blend(
            249 + (i / 520) as i32,
            895 - (i % 520) as i32,
            SIDE_LABEL,
            pixel & 255,
        );
    }
    for (index, label) in [
        "释义", "例句", "例证", "习语", "复合", "派生", "用法", "中英",
    ]
    .iter()
    .enumerate()
    {
        let y = [297, 393, 482, 571, 659, 748, 837, 926][index];
        let count = label.chars().count() as i32;
        for (ci, ch) in label.chars().enumerate() {
            let offset = (ci as i32 * 2 - (count - 1)) * 26;
            canvas.text_centered(&ch.to_string(), 2062 + offset, y, 41, SIDE_LABEL);
        }
    }
    // Brush-style corner mark with a light outline.
    canvas.text_centered_bold_stretched("现汉双解", 194, 1023, 91, 0x00F0_F0F2, 0.23, 0.59, 10, 8);
    canvas.text_centered_bold_stretched("现汉双解", 194, 1023, 89, 0x001C_1C1E, 0.23, 0.59, 4, 3);
    // Silver caption strip under the bezel: model number and digit guide.
    canvas.text_centered_bold_stretched("3288", 410, 1103, 56, INK, 0.20, 1.08, 4, 2);
    for (index, label) in DIGITS.iter().enumerate() {
        let x = [626, 747, 872, 997, 1123, 1248, 1377, 1501, 1628, 1753][index];
        canvas.text_centered_bold_stretched(label, x - 4, 1096, 48, INK, 0.18, 1., 2, 1);
    }

    // 6. Blue reflection band at the bottom of the lid and hinge recess.
    const BANDS: [(i32, i32, u32); 37] = [
        (1130, 1135, 0x00C6_C6C9),
        (1135, 1139, 0x00DE_DEE0),
        (1139, 1144, 0x00C8_C8CB),
        (1144, 1147, 0x00F2_F1F2),
        (1147, 1150, 0x0058_7C88),
        (1150, 1154, 0x007A_A8B4),
        (1154, 1159, 0x00D2_E8EE),
        (1159, 1162, 0x0092_BCC9),
        (1162, 1167, 0x0072_A0B2),
        (1167, 1170, 0x003A_6A7C),
        (1170, 1174, 0x005A_93A2),
        (1174, 1178, 0x0004_2430),
        (1178, 1188, 0x0036_5A68),
        (1188, 1198, 0x0054_7E8E),
        (1198, 1203, 0x0068_94A6),
        (1203, 1207, 0x00C4_E2EC),
        (1207, 1211, 0x0091_B6BE),
        (1211, 1214, 0x0028_5670),
        (1214, 1219, 0x003E_6F84),
        (1219, 1231, 0x0055_8096),
        (1231, 1234, 0x0060_90A6),
        (1234, 1238, 0x008C_C4D2),
        (1238, 1242, 0x00B8_DCEC),
        (1242, 1254, 0x00F6_FBFD),
        (1254, 1258, 0x00A4_D2E0),
        (1258, 1262, 0x005C_8EA4),
        (1262, 1266, 0x004C_7C8C),
        (1266, 1270, 0x002C_4C5C),
        (1270, 1278, 0x0023_4050),
        (1278, 1286, 0x003C_5A6A),
        (1286, 1292, 0x0058_8096),
        (1292, 1298, 0x0060_889A),
        (1298, 1302, 0x0070_9AAE),
        (1302, 1306, 0x0008_1C22),
        (1306, 1313, 0x000C_0E0E),
        (1313, 1316, 0x0060_666A),
        (1316, 1320, 0x00FF_FFFF),
    ];
    for (top, bottom, color) in BANDS {
        canvas.fill(
            Rect {
                x: 30,
                y: top as usize,
                width: 2260,
                height: (bottom - top) as usize,
            },
            color,
        );
    }
    canvas.fill(
        Rect {
            x: 30,
            y: 1320,
            width: 2260,
            height: 60,
        },
        0x0096_9699,
    );
    canvas.fill(
        Rect {
            x: 24,
            y: 1377,
            width: 2272,
            height: 4,
        },
        0x00ED_EDEF,
    );

    for x in [330, 1990] {
        canvas.rounded(rect(x - 5, 1206, 10, 100), 4, 0x00131F24);
        canvas.fill(rect(x + 4, 1210, 3, 90), 0x00C1CDD4);
    }
    canvas.rounded(rect(400, 1280, 514, 27), 8, 0x00141F23);
    canvas.rounded_vgrad(rect(409, 1284, 496, 19), 5, 0x008DB1BD, 0x00415E6B);
    // 7. Silver hinge end caps, dark seams and teal barrel knuckles.
    for (silver_x, knuckle_x, seam_x) in [(4, 90, 76), (2244, 2142, 2234)] {
        canvas.rounded_paint(
            Rect {
                x: silver_x,
                y: 1160,
                width: 74,
                height: 308,
            },
            14,
            |row| {
                let y = 1160 + row as i32;
                if y < 1186 {
                    lerp(0x007C_9CA6, 0x00C6_D6DC, ((y - 1160) as u32 * 255) / 26)
                } else if y < 1200 {
                    lerp(0x00C6_D6DC, 0x003C_4244, ((y - 1186) as u32 * 255) / 14)
                } else if y < 1214 {
                    lerp(0x003C_4244, 0x008E_8E90, ((y - 1200) as u32 * 255) / 14)
                } else if y < 1240 {
                    lerp(0x008E_8E90, 0x00C8_C8C8, ((y - 1214) as u32 * 255) / 26)
                } else if y < 1252 {
                    lerp(0x00C8_C8C8, 0x00F8_F8F8, ((y - 1240) as u32 * 255) / 12)
                } else if y < 1262 {
                    0x00F8_F8F8
                } else if y < 1280 {
                    lerp(0x00F8_F8F8, 0x006C_6C6E, ((y - 1262) as u32 * 255) / 18)
                } else if y < 1294 {
                    lerp(0x006C_6C6E, 0x0056_5658, ((y - 1280) as u32 * 255) / 14)
                } else if y < 1378 {
                    lerp(0x008A_8A8C, 0x0096_9696, ((y - 1294) as u32 * 255) / 84)
                } else if y < 1392 {
                    lerp(0x0096_9696, 0x00F2_F2F3, ((y - 1378) as u32 * 255) / 14)
                } else if y < 1402 {
                    0x00F2_F2F3
                } else {
                    lerp(0x008A_8A8A, 0x008C_8C8E, ((y - 1402) as u32 * 255) / 66)
                }
            },
        );
        canvas.rounded_ring(
            Rect {
                x: silver_x,
                y: 1160,
                width: 74,
                height: 308,
            },
            14,
            2,
            0x0078_787C,
        );
        canvas.rounded(
            Rect {
                x: seam_x,
                y: 1170,
                width: 14,
                height: 252,
            },
            5,
            0x0014_1E24,
        );
        canvas.rounded_paint(
            Rect {
                x: knuckle_x,
                y: 1146,
                width: 94,
                height: 248,
            },
            18,
            |row| {
                let y = 1146 + row as i32;
                if y < 1154 {
                    0x005A_96A8
                } else if y < 1166 {
                    lerp(0x005A_96A8, 0x0088_B6C6, ((y - 1154) as u32 * 255) / 12)
                } else if y < 1182 {
                    lerp(0x0088_B6C6, 0x0090_C4D2, ((y - 1166) as u32 * 255) / 16)
                } else if y < 1190 {
                    lerp(0x0090_C4D2, 0x0034_697C, ((y - 1182) as u32 * 255) / 8)
                } else if y < 1198 {
                    0x001C_4C5C
                } else if y < 1208 {
                    lerp(0x001C_4C5C, 0x006C_9CAC, ((y - 1198) as u32 * 255) / 10)
                } else if y < 1224 {
                    0x006C_9CAC
                } else if y < 1236 {
                    lerp(0x006C_9CAC, 0x00CE_E2EA, ((y - 1224) as u32 * 255) / 12)
                } else if y < 1244 {
                    lerp(0x00CE_E2EA, 0x00E8_F6F8, ((y - 1236) as u32 * 255) / 8)
                } else if y < 1258 {
                    0x00E4_F4F7
                } else if y < 1270 {
                    lerp(0x00E4_F4F7, 0x0094_B8C4, ((y - 1258) as u32 * 255) / 12)
                } else if y < 1280 {
                    lerp(0x0094_B8C4, 0x0054_6E78, ((y - 1270) as u32 * 255) / 10)
                } else if y < 1294 {
                    lerp(0x0054_6E78, 0x005A_727C, ((y - 1280) as u32 * 255) / 14)
                } else {
                    lerp(0x005A_727C, 0x0074_8A92, ((y - 1294) as u32 * 255) / 100)
                }
            },
        );
    }

    for y in 1468..2450 {
        let side = 4 + (2420i32 - y).max(0).pow(2) / 38000;
        for d in 0..48 {
            let color = tone(
                d,
                &[
                    (0, 0x0066686E),
                    (7, 0x00DFDEE4),
                    (16, 0x00D4D3D9),
                    (27, 0x00A6A4AC),
                    (31, 0x00F5F4F8),
                    (37, 0x00CAC9CC),
                    (43, 0x009D9CA2),
                    (47, 0x00BCBBC0),
                ],
            );
            canvas.blend(side + d as i32, y, color, 255);
            canvas.blend(2319 - side - d as i32, y, color, 255);
        }
    }
    // Tapered metal ends overlap the top of the deck rails.
    for y in 1388..1542 {
        let d = y - 1388;
        let left = 10 + d / 11;
        let right = 84 - d / 6;
        for x in left..right {
            let color = tone(
                (x - left) as usize * 100 / (right - left) as usize,
                &[
                    (0, 0x0064636A),
                    (12, 0x00FAFAFA),
                    (25, 0x00A7A7AA),
                    (76, 0x0087868A),
                    (87, 0x00F2F2F4),
                    (94, 0x00141618),
                ],
            );
            for u in [x, 2319 - x] {
                canvas.blend(u, y, color, 255);
            }
        }
    }
    // 8. Speaker bulge and perforation grid, measured from the photo: nine
    // columns on the two top rows, then seven, seven, five and three.
    // Curved speaker plate flares out under the hinge.
    for y in 1380..1882 {
        let t = (y - 1380) as f32 / 502.;
        let half = (392. * (1. - t * t).sqrt() + 89. * (1. - t).powi(10)) as usize;
        let shade = tone(
            y - 1380,
            &[
                (0, 0x00CAC9CE),
                (130, 0x00C6C5C9),
                (240, 0x00C3C2C6),
                (410, 0x00D6D5DA),
                (491, 0x00E0DFE2),
                (495, 0x00FCFCFF),
                (501, 0x00717174),
            ],
        );
        if y < 1875 {
            canvas.fill(rect(1160 - half, y + 7, 2 * half, 1), 0x0099979B);
        }
        canvas.fill(rect(1160 - half, y, 2 * half, 1), shade);
    }
    const DOT_ROWS: [(i32, usize, usize); 6] = [
        (1450, 0, 9),
        (1506, 0, 9),
        (1562, 1, 8),
        (1618, 1, 8),
        (1674, 2, 7),
        (1733, 3, 6),
    ];
    for (y, first, last) in DOT_ROWS {
        for index in 0..9 {
            if index < first || index >= last {
                continue;
            }
            let x = 900 + index as i32 * 65;
            let radius = 14 - (x - 1158).abs() * 4 / 260;
            canvas.ellipse(x, y + 2, radius + 3, radius + 3, 0x00F1F1F2);
            canvas.ellipse(x, y, radius, radius, DOT);
        }
    }

    // 9. Coloured round command keys on the left.
    let command = [
        (BbkKey::OnOff, "开关", 235, 1496, 118, 109, &RED, 35),
        (BbkKey::EcSw, "新英汉", 474, 1496, 118, 108, &TEAL, 34),
        (BbkKey::Dlg, "现汉", 713, 1496, 118, 108, &TEAL, 35),
        (BbkKey::HomeMenu, "目录", 220, 1656, 119, 109, &TEAL, 35),
        (BbkKey::Input, "输入法", 465, 1657, 118, 109, &TEAL, 34),
        (BbkKey::Ce, "中英符", 707, 1656, 119, 110, &TEAL, 34),
    ];
    for (code, label, x, y, w, h, look, size) in command {
        key(canvas, &mut keys, code, x, y, w, h, -1, look, label, size);
    }
    canvas.text_centered_bold("Caps", 464, 1578, 44, CAPTION, 2, 2);

    // 10. Navigation cluster: four teal round keys with white arrows.
    let nav = [
        (BbkKey::Modify, 1745, 1489, 114, 104, 0),
        (BbkKey::Del, 1614, 1569, 114, 104, 1),
        (BbkKey::Insert, 1880, 1569, 114, 104, 2),
        (BbkKey::Search, 1750, 1657, 117, 109, 3),
        (BbkKey::Up, 2089, 1487, 117, 108, 4),
        (BbkKey::Down, 2096, 1652, 120, 112, 5),
    ];
    for (code, x, y, w, h, kind) in nav {
        key(canvas, &mut keys, code, x, y, w, h, -1, &NAV, "", 20);
        match kind {
            0 => canvas.triangle(x, y, 28, (0, -1), 0x00FF_FFFF),
            1 => canvas.triangle(x, y, 28, (-1, 0), 0x00FF_FFFF),
            2 => canvas.triangle(x, y, 28, (1, 0), 0x00FF_FFFF),
            3 => canvas.triangle(x, y, 28, (0, 1), 0x00FF_FFFF),
            4 => chevron(canvas, x, y, 22, 17, 10, true, 0x00FF_FFFF),
            _ => chevron(canvas, x, y, 22, 17, 10, false, 0x00FF_FFFF),
        }
    }
    canvas.text_centered_bold("修改", 1742, 1409, 40, CAPTION, 2, 1);
    canvas.text_centered_bold("删除", 1610, 1485, 38, CAPTION, 2, 1);
    canvas.text_centered_bold("插入", 1886, 1480, 38, CAPTION, 2, 1);
    canvas.text_centered_bold("查找", 1750, 1570, 38, CAPTION, 2, 1);

    // 11. Number row with its printed captions above.
    for (index, label) in NUMBER_LABELS.iter().enumerate() {
        let x = NUMBER_X[index];
        canvas.text_centered_bold(label, x, 1736, 39, CAPTION, 2, 1);
        key(
            canvas,
            &mut keys,
            kit::ROW_DIGITS[index],
            x,
            1821,
            139,
            107,
            26,
            &LIGHT,
            "",
            30,
        );
        canvas.text_centered_bold_stretched(DIGITS[index], x - 7, 1816, 68, INK, 0.22, 1.05, 6, 3);
    }

    // 12. QWERTY row.
    for (index, (code, glyph, suffix)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        key(
            canvas, &mut keys, *code, x, 1981, 183, 127, 30, &LIGHT, "", 30,
        );
        big_letter(canvas, glyph, if index == 0 { x - 1 } else { x }, 1981, 91);
        small_legend(canvas, suffix, x, 1981, 91);
        match QWERTY_CAPTIONS[index] {
            word @ ("sin" | "cos" | "tan") => inverse_caption(canvas, word, x),
            "ˣ√Y" => {
                canvas.text_centered_bold("x", x - 30, 2063, 29, CAPTION, 3, 2);
                canvas.line(x - 22, 2070, x - 14, 2087, 3, CAPTION);
                canvas.line(x - 14, 2087, x - 5, 2057, 3, CAPTION);
                canvas.line(x - 5, 2057, x + 28, 2057, 3, CAPTION);
                canvas.text_centered_bold("Y", x + 11, 2076, 29, CAPTION, 3, 2);
            }
            "10ˣ" | "eˣ" | "x²" => {
                let (base, exponent) = match index {
                    4 => ("10", "x"),
                    5 => ("e", "x"),
                    _ => ("x", "2"),
                };
                canvas.text_centered_bold(base, x - 10, 2073, 43, CAPTION, 3, 2);
                canvas.text_centered_bold(
                    exponent,
                    x + Canvas::text_width(base, 43) / 2 + 3,
                    2060,
                    30,
                    CAPTION,
                    2,
                    1,
                );
            }
            word => canvas.text_centered_bold(word, x, 2070, 42, CAPTION, 3, 2),
        }
    }

    // 13. ASDF row and the teal exit key on its right.
    for (index, (code, glyph, suffix)) in ASDF.iter().enumerate() {
        let x = ASDF_X[index];
        key(
            canvas, &mut keys, *code, x, 2167, 182, 131, 32, &LIGHT, "", 30,
        );
        big_letter(canvas, glyph, x, 2167, 91);
        small_legend(canvas, suffix, x, 2167, 91);
        match ASDF_CAPTIONS[index] {
            "" => {}
            ")" => {
                canvas.text_centered_bold(")", x - 5, 2264, 50, CAPTION, 2, 2);
            }
            "," => {
                // Bold comma sitting low on the caption line: round head and
                // a tail curving down to the left.
                canvas.ellipse(x - 4, 2274, 5, 5, CAPTION);
                thick_line(canvas, (x - 2, 2277), (x - 7, 2286), 6, CAPTION);
            }
            "•" => {
                canvas.ellipse(x - 3, 2274, 6, 5, CAPTION);
            }
            "—" => {
                thick_line(canvas, (x - 26, 2264), (x + 26, 2264), 7, CAPTION);
            }
            "/" => {
                canvas.text_centered_bold("/", x + 3, 2264, 54, CAPTION, 3, 2);
            }
            "?" => {
                canvas.text_centered_bold("?", x - 4, 2263, 54, CAPTION, 2, 2);
            }
            "*" => {
                // Heavy six-armed asterisk.
                thick_line(canvas, (x - 3, 2245), (x - 3, 2283), 8, CAPTION);
                thick_line(canvas, (x - 19, 2254), (x + 13, 2274), 8, CAPTION);
                thick_line(canvas, (x + 13, 2254), (x - 19, 2274), 8, CAPTION);
            }
            "°′″" => {
                // Degree, minute and second marks.
                canvas.ellipse_ring(x - 31, 2257, 12, 12, 7, CAPTION);
                thick_line(canvas, (x - 10, 2262), (x - 3, 2245), 8, CAPTION);
                thick_line(canvas, (x + 10, 2262), (x + 17, 2245), 7, CAPTION);
                thick_line(canvas, (x + 23, 2262), (x + 30, 2245), 7, CAPTION);
            }
            label => {
                canvas.text_centered_bold(label, x, 2264, 52, CAPTION, 2, 2);
            }
        }
    }
    key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        2130,
        2168,
        185,
        133,
        30,
        &TEAL,
        "",
        30,
    );
    canvas.text_centered_bold("跳出", 2133, 2160, 48, 0x00FF_FFFF, 2, 2);

    // 14. ZXCV row and the teal enter key.
    for (index, (code, glyph, suffix)) in ZXCV.iter().enumerate() {
        let x = ZXCV_X[index];
        key(
            canvas, &mut keys, *code, x, 2373, 185, 139, 34, &LIGHT, "", 30,
        );
        if *glyph == "Shift" {
            canvas.text_centered_bold(glyph, x - 1, 2364, 58, INK, 3, 2);
        } else if *glyph == "空格" {
            canvas.text_centered_bold(glyph, x, 2340, 46, INK, 3, 2);
            canvas.text_centered_bold(suffix, x + 1, 2392, 40, INK, 2, 1);
        } else {
            big_letter(canvas, glyph, x, 2373, 92);
            small_legend(canvas, suffix, x, 2373, 92);
        }
    }
    key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        2135,
        2372,
        185,
        141,
        32,
        &TEAL,
        "",
        30,
    );
    canvas.text_centered_bold("输入", 2142, 2361, 50, 0x00FF_FFFF, 2, 2);

    // 15. Bottom chrome line and latch slot.
    // A bright trim follows the deck above its dark lower seam.
    for x in 4..2316i32 {
        let dx = (x - 1160).abs();
        let bow = 2599 - dx.min(1000).pow(2) / 18000;
        let corner = (dx - 1000).max(0);
        for y in bow - 155..=bow + 51 {
            let offset = if y < bow - 104 {
                dx - 1103
            } else {
                (((y - bow + 104).pow(2) + corner.pow(2)) as f32)
                    .sqrt()
                    .round() as i32
                    - 104
            };
            if !(0..=51).contains(&offset) {
                continue;
            }
            let offset = offset as usize;
            let shade = tone(
                offset,
                &[
                    (0, 0x00BFBEC4),
                    (4, 0x00FFFFFF),
                    (10, 0x00D0CFD2),
                    (20, 0x00BDBCC2),
                    (32, 0x00ECECF1),
                    (38, 0x0066656C),
                    (43, 0x009B999D),
                    (53, 0x00343136),
                ],
            );
            canvas.blend(x, y, shade, 255);
        }
    }
    // Raised silver frame around the latch recess.
    canvas.rounded_paint(
        Rect {
            x: 1067,
            y: 2536,
            width: 186,
            height: 100,
        },
        16,
        |row| {
            let y = 2536 + row as i32;
            if y < 2542 {
                0x00FE_FEFE
            } else if y < 2556 {
                lerp(0x00C2_C2C4, 0x008E_8E90, ((y - 2542) as u32 * 255) / 14)
            } else if y < 2604 {
                0x00B0_B0B2
            } else if y < 2610 {
                lerp(0x005A_5C60, 0x0090_9092, ((y - 2604) as u32 * 255) / 6)
            } else if y < 2620 {
                lerp(0x0090_9092, 0x00A8_A8AA, ((y - 2610) as u32 * 255) / 10)
            } else if y < 2626 {
                lerp(0x00A8_A8AA, 0x00F6_F6F6, ((y - 2620) as u32 * 255) / 6)
            } else if y < 2632 {
                0x00F4_F4F4
            } else {
                lerp(0x00E0_E0E2, 0x00A4_A4A8, ((y - 2632) as u32 * 255) / 4)
            }
        },
    );
    canvas.rounded_ring(
        Rect {
            x: 1067,
            y: 2536,
            width: 186,
            height: 100,
        },
        16,
        3,
        0x0072_7276,
    );
    // Deep recessed slot inside the frame.
    canvas.rounded_paint(
        Rect {
            x: 1072,
            y: 2554,
            width: 176,
            height: 52,
        },
        11,
        |row| {
            if row < 8 {
                lerp(0x0044_484C, 0x0028_2A2C, (row as u32 * 255) / 8)
            } else if row < 26 {
                lerp(0x0028_2A2C, 0x003A_3C3E, ((row - 8) as u32 * 255) / 18)
            } else {
                lerp(0x003A_3C3E, 0x0004_0404, ((row - 26) as u32 * 255) / 26)
            }
        },
    );
    canvas.rounded_ring(
        Rect {
            x: 1072,
            y: 2554,
            width: 176,
            height: 52,
        },
        11,
        2,
        0x005A_5C5E,
    );
    // Black latch protrusion below the deck edge.
    canvas.rounded_paint(
        Rect {
            x: 1046,
            y: 2640,
            width: 228,
            height: 40,
        },
        14,
        |row| {
            if row < 4 {
                lerp(0x0034_3537, 0x001E_1F21, (row as u32 * 255) / 4)
            } else {
                lerp(0x001E_1F21, 0x0018_191B, ((row - 4) as u32 * 255) / 36)
            }
        },
    );
    keys
}
