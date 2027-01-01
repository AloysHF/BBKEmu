//! Code-drawn A4988 shell.
//!
//! Coordinates are expressed in the 2220x2666 source space of `res/4988.png`
//! and were measured from it. The A4988 is a sibling of the A4980 with a
//! different body: a silver lid around a grey bezel, a dark barrel hinge with
//! silver end caps, a slate keyboard panel with glossy black oval keys and a
//! five-way navigation pad.

use bbkemu_core::input::BbkKey;

use super::{
    add_key,
    bbk7xx::{brand_with_width, rect, tone},
    mix, superscript_label_raised, Canvas, KeyRegion, Rect,
};

/// Stable id shared with `bbkemu_core::model`.
pub(super) const MODEL_ID: &str = "4988";

// ---------------------------------------------------------------------------
// Palette (sampled from the reference photograph)
// ---------------------------------------------------------------------------

const LID_TOP: u32 = 0x00DE_E1E8;
const LID_BOTTOM: u32 = 0x00CF_D3DB;
const LID_EDGE: u32 = 0x0058_5C64;
const LID_HILITE: u32 = 0x00EE_F0F5;
const DECK_TOP: u32 = 0x00D6_DBE1;
const DECK_BOTTOM: u32 = 0x00CB_CDD7;
const DECK_EDGE: u32 = 0x0054_5860;
const DECK_HILITE: u32 = 0x00EC_EEF3;

const BEZEL_TOP: u32 = 0x0085_8C99;
const BEZEL_BOTTOM: u32 = 0x006D_7786;
const BEZEL_DARK: u32 = 0x005C_6470;
const BEZEL_LIGHT: u32 = 0x00A8_B0BC;

const GLASS_TOP: u32 = 0x007E_8E82;
const GLASS_BOTTOM: u32 = 0x006E_8278;

const RED: u32 = 0x00E4_0907;
const INK: u32 = 0x0014_1416;
const WHITE: u32 = 0x00FF_FFFF;
const LABEL: u32 = 0x001A_1C20;
const LEGEND: u32 = 0x00FA_FBFF;

const SZ_FIELD: u8 = 39;
const SZ_NUMERAL: u8 = 44;
const SZ_SECONDARY: u8 = 42;
const SZ_SECONDARY_SUP: u8 = 28;
const SZ_SMALL: u8 = 36;
const SZ_FLAT: u8 = 39;
const SZ_NAV: u8 = 40;
const SZ_RESET: u8 = 38;
const SZ_EXIT: u8 = 52;
const SZ_ENTER: u8 = 62;
/// Lid half of the body: narrower than the deck, with bottom corners that
/// curve inward into the hinge notch.
const LID_SHAPE: Rect = Rect {
    x: 26,
    y: 2,
    width: 2172,
    height: 1284,
};
const LID_RADII: [usize; 4] = [96, 96, 120, 120];

/// Deck half of the body, with the wide top corners that pinch the silhouette
/// in at the hinge.
const DECK_SHAPE: Rect = Rect {
    x: 10,
    y: 1260,
    width: 2197,
    height: 1384,
};
const DECK_RADII: [usize; 4] = [150, 150, 100, 100];

/// Foot tab that protrudes from the middle of the bottom edge.
const FOOT: Rect = Rect {
    x: 902,
    y: 2626,
    width: 350,
    height: 36,
};

const LATCH: Rect = Rect {
    x: 1045,
    y: 36,
    width: 137,
    height: 58,
};

const BEZEL_RECT: Rect = Rect {
    x: 188,
    y: 111,
    width: 1846,
    height: 919,
};

/// Glass plate of the LCD, in source coordinates. The active panel sits slightly
/// inside it, so the gasket and inner shadow stay visible around the
/// framebuffer overlay.
const GLASS: Rect = Rect {
    x: 320,
    y: 215,
    width: 1584,
    height: 738,
};

/// Field keys above the letter rows: printed digit, then the dictionary field.
const FIELDS: [(&str, &str, BbkKey); 10] = [
    ("1", "释义", BbkKey::Key1),
    ("2", "例句", BbkKey::Key2),
    ("3", "例证", BbkKey::Key3),
    ("4", "习语", BbkKey::Key4),
    ("5", "同反", BbkKey::Key5),
    ("6", "用法", BbkKey::Key6),
    ("7", "语速", BbkKey::Key7),
    ("8", "反查", BbkKey::Key8),
    ("9", "复读", BbkKey::Key9),
    ("0", "发音", BbkKey::Key0),
];
const FIELD_X: [i32; 10] = [378, 565, 749, 933, 1115, 1300, 1485, 1671, 1857, 2042];
const FIELD_Y: i32 = 1575;
const FIELD_SIZE: (i32, i32) = (154, 70);

/// The power key sits alone at the left end of the field row.
const POWER: (i32, i32) = (191, 1565);
const POWER_RADIUS: i32 = 51;

/// Hinge barrel between the lid and the keyboard deck, with silver end caps.
const HINGE_BARREL: Rect = Rect {
    x: 384,
    y: 1214,
    width: 1446,
    height: 146,
};
const HINGE_CAP_RY: i32 = 84;
const HINGE_CAP_CY: i32 = 1291;
const HINGE_CAP_LEFT_SEAM: i32 = 382;
const HINGE_CAP_LEFT_REACH: i32 = 227;
const HINGE_CAP_RIGHT_SEAM: i32 = 1830;
const HINGE_CAP_RIGHT_REACH: i32 = 227;

/// Slate keyboard panel below the hinge: a lighter band, a groove, then the
/// slate face the keys sit on.
const PANEL: Rect = Rect {
    x: 56,
    y: 1316,
    width: 2110,
    height: 760,
};
const Q_ROW: [(BbkKey, &str, &str); 10] = [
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
const Q_X: [i32; 10] = [193, 397, 600, 802, 1006, 1210, 1412, 1616, 1821, 2023];
const Q_Y: i32 = 1707;
const Q_SIZE: (i32, i32) = (168, 120);

/// Baseline of the maths legends printed in the gap between the QWERTY and
/// home rows.
const MATH_BASELINE: i32 = A_Y - A_SIZE.1 / 2 - 8;

/// Secondary functions printed between the QWERTY and home rows. The last
/// three entries are `(base, superscript, superscript_before_base)`.
const MATH: [(&str, &str, bool); 9] = [
    ("sin", "-1", false),
    ("cos", "-1", false),
    ("tan", "-1", false),
    ("hyp", "", false),
    ("10", "x", false),
    ("e", "x", false),
    ("√Y", "x", true),
    ("X", "2", false),
    ("X!", "", false),
];

const A_ROW: [(BbkKey, &str, &str, &str); 9] = [
    (BbkKey::A, "A", "sin", ""),
    (BbkKey::S, "S", "cos", ""),
    (BbkKey::D, "D", "tan", ""),
    (BbkKey::F, "F", "1/x", ""),
    (BbkKey::G, "G", "log", ""),
    (BbkKey::H, "H", "ln", ""),
    (BbkKey::J, "J", "x", "y"),
    (BbkKey::K, "K", "√", ""),
    (BbkKey::L, "L", "π", ""),
];
const A_X: [i32; 9] = [291, 497, 703, 905, 1107, 1311, 1516, 1720, 1926];
const A_Y: i32 = 1854;
const A_SIZE: (i32, i32) = (168, 120);

const Z_ROW: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ""),
    (BbkKey::C, "C", ""),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M−"),
    (BbkKey::N, "N", "MC"),
    (BbkKey::M, "M", "MR"),
    (BbkKey::Space, "空格", "Exp"),
    (BbkKey::Input, "输入法", ""),
    (BbkKey::Zy, "中英符", ""),
];
const Z_X: [i32; 10] = [189, 390, 596, 799, 1004, 1209, 1414, 1619, 1828, 2034];
const Z_Y: i32 = 2001;
const Z_SIZE: (i32, i32) = (168, 122);

/// Small legends printed above the bottom key row.
const Z_LEGENDS: [(&str, i32); 10] = [
    (")", 196),
    (",", 398),
    (".", 607),
    ("−", 801),
    ("/", 1004),
    ("?", 1212),
    ("*", 1414),
    ("°′″", 1622),
    ("Caps", 1829),
    ("帮助", 2030),
];
const Z_LEGEND_Y: i32 = 1916;

/// The flat row under the letters: 目录, 双解, 现汉 and Shift.
const FLAT: [(BbkKey, &str, i32); 4] = [
    (BbkKey::HomeMenu, "目录", 702),
    (BbkKey::EcSj, "双解", 960),
    (BbkKey::EcSw, "现汉", 1218),
    (BbkKey::Del, "Shift", 1485),
];
const FLAT_Y: i32 = 2159;
const FLAT_SIZE: (i32, i32) = (226, 57);

const SPEAKER_ROWS: [(i32, i32); 5] = [
    (2238, 180),
    (2296, 208),
    (2353, 173),
    (2414, 136),
    (2473, 164),
];

// ---------------------------------------------------------------------------
// Shell
// ---------------------------------------------------------------------------

/// Draw the whole A4988 device. Returns the clickable key regions.
pub(super) fn draw(canvas: &mut Canvas, screen: Rect) -> Vec<KeyRegion> {
    draw_body(canvas);
    draw_lid(canvas);
    draw_display(canvas, screen);
    draw_logo(canvas);
    draw_deck(canvas);
    draw_hinge(canvas);

    let mut keys = Vec::new();
    draw_field_row(canvas, &mut keys);
    // The secondary legends are printed on the panel, so they go down before
    // the caps that overlap them.
    draw_math_labels(canvas);
    draw_z_legends(canvas);
    draw_qwerty_row(canvas, &mut keys);
    draw_home_row(canvas, &mut keys);
    draw_bottom_row(canvas, &mut keys);
    draw_flat_row(canvas, &mut keys);
    draw_speaker(canvas);
    draw_exit_and_enter(canvas, &mut keys);
    draw_navigation(canvas, &mut keys);
    draw_bottom_latch(canvas);
    keys
}

fn inset(rect: Rect, by: usize) -> Rect {
    Rect {
        x: rect.x + by,
        y: rect.y + by,
        width: rect.width.saturating_sub(by * 2),
        height: rect.height.saturating_sub(by * 2),
    }
}

fn expand(rect: Rect, by: usize) -> Rect {
    Rect {
        x: rect.x.saturating_sub(by),
        y: rect.y.saturating_sub(by),
        width: rect.width + by * 2,
        height: rect.height + by * 2,
    }
}

fn draw_body(canvas: &mut Canvas) {
    // Deck half: wider, with deep top corners that pinch the silhouette in at
    // the hinge.
    canvas.rounded_corners_vgrad(DECK_SHAPE, DECK_RADII, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_corners_ring(DECK_SHAPE, DECK_RADII, 3, DECK_EDGE);
    canvas.rounded_corners_ring(
        inset(DECK_SHAPE, 4),
        DECK_RADII.map(|r| r.saturating_sub(4)),
        2,
        DECK_HILITE,
    );

    for (offset, color) in [(0, WHITE), (3, 0x00282A30), (8, 0x00989DA5), (11, WHITE)] {
        canvas.rounded_ring(
            inset(rect(40, 1309, 2137, 1315), offset),
            68 - offset,
            5,
            color,
        );
    }
    for (y, ink) in [
        (2622, WHITE),
        (2626, 0x00969AA3),
        (2631, WHITE),
        (2636, 0x007C818C),
    ] {
        canvas.fill(rect(153, y, 1912, 4), ink);
    }
    // Foot tab on the bottom edge.
    canvas.rounded_vgrad(FOOT, 16, 0x00191B1F, 0x00F3F5FB);
    canvas.rounded_ring(FOOT, 16, 2, 0x0058_5C64);
    for x in [152, 1268, 1299, 2064] {
        canvas.line(x, 2632, x, 2652, 2, 0x007A_7E86);
    }

    // Lid half: narrower, bottom corners sweep in toward the hinge.
    canvas.rounded_corners_vgrad(LID_SHAPE, LID_RADII, LID_TOP, LID_BOTTOM);
    canvas.rounded_corners_ring(LID_SHAPE, LID_RADII, 3, LID_EDGE);
    canvas.rounded_corners_ring(
        inset(LID_SHAPE, 5),
        LID_RADII.map(|r| r.saturating_sub(5)),
        2,
        LID_HILITE,
    );
}

/// Moulded grooves on the lid, the shadowed band under the bezel and the latch
/// on the top edge.
fn draw_lid(canvas: &mut Canvas) {
    // The top lip casts a deeper shadow than the two side rails.
    for y in 3..1284 {
        let face = tone(
            y,
            &[
                (0, 0x00D9DBE3),
                (980, 0x00DADCE4),
                (1040, 0x00B6B8C0),
                (1095, 0x00AAADB5),
                (1208, 0x00DADDE5),
                (1284, 0x00CBD0D9),
            ],
        );
        for x in 26..2198 {
            let dx = (x - 26).min(2197 - x);
            let d = super::bbk7xx::inset(dx, y as i32 - 2, 99);
            if y >= 960 && super::bbk7xx::inset(dx, 1285 - y as i32, 120) > 6 {
                let shade = (x - 340).clamp(0, 1500) as u32 / 96;
                let body = mix(0x00354150, face, shade, 255 - shade);
                canvas.blend(x, y as i32, body, ((y - 960) * 4).min(255) as u32);
            }
            if !(3..=80).contains(&d) {
                continue;
            }
            let rail = tone(
                d as usize,
                &[
                    (0, 0x00BBC0C9),
                    (6, WHITE),
                    (12, 0x00B9BEC6),
                    (26, 0x00DFE1E7),
                    (31, 0x00898D95),
                    (
                        35,
                        mix(
                            0x00222528,
                            0x00989CA5,
                            100 - y.min(100) as u32,
                            y.min(100) as u32,
                        ),
                    ),
                    (49, if y < 60 { face } else { 0x00B7BBC4 }),
                    (54, if y < 60 { face } else { WHITE }),
                    (64, face),
                ],
            );
            canvas.blend(
                x,
                y as i32,
                rail,
                ((1030 - y as i32) * 4).clamp(0, 255) as u32,
            );
        }
    }

    // Soft lateral falloff across the silver moulding.
    for x in 82..2140 {
        let opacity = (x - 340).clamp(0i32, 1500) as u32 / 96;
        for y in 65..1024 {
            canvas.blend(x, y, 0x00354150, opacity * (1024 - y).min(64) as u32 / 64);
        }
    }
    // Two-part metal latch clip straddling the top edge: a bright upper cap
    // and a darker lower lip separated by a shadowed groove.
    canvas.rounded(LATCH, 16, 0x0018_1A1E);
    canvas.rounded_vgrad(
        Rect {
            x: LATCH.x + 3,
            y: LATCH.y + 3,
            width: LATCH.width - 6,
            height: 34,
        },
        14,
        0x00F2_F4F8,
        0x00B4_B8C0,
    );
    canvas.rounded(
        Rect {
            x: LATCH.x + 10,
            y: LATCH.y + 8,
            width: LATCH.width - 20,
            height: 10,
        },
        5,
        0x00FF_FFFF,
    );
    canvas.rounded_vgrad(
        Rect {
            x: LATCH.x + 4,
            y: LATCH.y + 42,
            width: LATCH.width - 8,
            height: LATCH.height - 46,
        },
        12,
        0x00C8_CCD4,
        0x006C_7078,
    );
    canvas.rounded(
        Rect {
            x: LATCH.x + 8,
            y: LATCH.y + 46,
            width: LATCH.width - 16,
            height: 8,
        },
        4,
        0x00E8_EAEE,
    );
}

fn draw_display(canvas: &mut Canvas, screen: Rect) {
    // Highlight bevel around the bezel.
    for (offset, ink) in [
        (17, WHITE),
        (13, 0x00454A50),
        (8, 0x00B7BAC2),
        (5, WHITE),
        (2, 0x00444B54),
    ] {
        canvas.rounded(expand(BEZEL_RECT, offset), 24 + offset, ink);
    }
    canvas.rounded_vgrad(BEZEL_RECT, 24, BEZEL_TOP, BEZEL_BOTTOM);
    canvas.rounded_ring(BEZEL_RECT, 24, 2, BEZEL_DARK);
    canvas.rounded_ring(inset(BEZEL_RECT, 4), 20, 2, BEZEL_LIGHT);

    // Glass plate with a soft inset shadow that darkens toward the gasket.
    canvas.rounded_vgrad(GLASS, 8, GLASS_TOP, GLASS_BOTTOM);
    for step in 0..10usize {
        let k = step as u32 * 255 / 10;
        let color = mix(0x0034_443C, GLASS_TOP, 255 - k, k);
        canvas.rounded_ring(
            inset(GLASS, step),
            8usize.saturating_sub(step / 2),
            1,
            color,
        );
    }
    // Thin dark gasket and its bright chamfer.
    canvas.rounded_ring(expand(GLASS, 4), 11, 4, 0x001A_221E);
    canvas.rounded_ring(expand(GLASS, 7), 13, 2, 0x00EDF0F7);

    debug_assert!(
        screen.x >= GLASS.x
            && screen.y >= GLASS.y
            && screen.x + screen.width <= GLASS.x + GLASS.width
            && screen.y + screen.height <= GLASS.y + GLASS.height
    );

    // Numerals 1..0 printed on the bezel under the glass.
    const NUMERAL_X: [i32; 10] = [614, 724, 837, 942, 1057, 1169, 1281, 1392, 1500, 1610];
    for (index, center) in NUMERAL_X.iter().enumerate() {
        let label = ((index + 1) % 10).to_string();
        canvas.text_centered_bold_stretched(
            &label,
            *center - 4,
            990,
            SZ_NUMERAL,
            WHITE,
            0.22,
            1.,
            3,
            2,
        );
    }
}

fn draw_logo(canvas: &mut Canvas) {
    for (r, ink) in [(10i32, WHITE), (7, 0x0007080B), (0, 0x00D6D7DA)] {
        for dx in -r..=r {
            for dy in -r..=r {
                let d = dx * dx + dy * dy;
                if d <= r * r && d >= (r - 2).max(0).pow(2) {
                    brand_with_width(canvas, 938 + dx, 1077 + dy, 74, 342, ink);
                }
            }
        }
    }
}

fn ramp(v: f32, stops: &[(f32, u32)]) -> u32 {
    let v = v.clamp(0.0, 1.0);
    for pair in stops.windows(2) {
        let (t0, c0) = pair[0];
        let (t1, c1) = pair[1];
        if v <= t1 {
            let k = if t1 > t0 { (v - t0) / (t1 - t0) } else { 0.0 };
            let k = (k * 255.0) as u32;
            return mix(c0, c1, 255 - k, k);
        }
    }
    stops.last().map_or(0, |&(_, color)| color)
}

const BARREL_STOPS: [(f32, u32); 17] = [
    (0.00, 0x00A0_A4A8),
    (0.04, 0x008A_8C90),
    (0.11, 0x0048_4E53),
    (0.18, 0x004B_5258),
    (0.25, 0x0057_5E67),
    (0.32, 0x006C_737F),
    (0.38, 0x0082_8B97),
    (0.46, 0x00AD_B6C0),
    (0.54, 0x0071_7885),
    (0.59, 0x004B_525D),
    (0.68, 0x0027_2C32),
    (0.73, 0x0020_2428),
    (0.79, 0x001F_2328),
    (0.86, 0x0018_1D20),
    (0.93, 0x0016_1B1E),
    (0.97, 0x0008_0A0C),
    (1.00, 0x0000_0000),
];

const CAP_STOPS: [(f32, u32); 15] = [
    (0.00, 0x008A_8C98),
    (0.07, 0x00C8_C9D0),
    (0.14, 0x00AC_AFB9),
    (0.21, 0x00C1_C6CF),
    (0.28, 0x00DBDEE7),
    (0.35, 0x00F4_F7FB),
    (0.42, 0x00FB_FCFC),
    (0.49, 0x00F0_F2F8),
    (0.56, 0x00CA_CCD7),
    (0.63, 0x00AF_B1BB),
    (0.70, 0x009A_9EA5),
    (0.77, 0x0072_757E),
    (0.84, 0x005E_616A),
    (0.91, 0x0046_4952),
    (1.00, 0x0021_2326),
];

fn draw_hinge(canvas: &mut Canvas) {
    // Barrel between the two halves of the body, rounded at both ends.
    canvas.rounded_ring(expand(HINGE_BARREL, 2), 7, 2, 0x0010_1216);
    canvas.rounded_paint(HINGE_BARREL, 5, |row| {
        ramp(row as f32 / HINGE_BARREL.height as f32, &BARREL_STOPS)
    });

    // Silver bullet caps on both ends.
    dome_cap(
        canvas,
        HINGE_CAP_LEFT_SEAM,
        HINGE_CAP_CY,
        HINGE_CAP_LEFT_REACH,
        HINGE_CAP_RY,
        true,
    );
    dome_cap(
        canvas,
        HINGE_CAP_RIGHT_SEAM,
        HINGE_CAP_CY,
        HINGE_CAP_RIGHT_REACH,
        HINGE_CAP_RY,
        false,
    );

    // Black gap line between the barrel and the keyboard panel.
    canvas.line(385, 1359, 1827, 1359, 4, 0x0000_0000);
}

/// One silver end cap of the hinge: a half ellipse whose flat side meets the
/// barrel. Painted row by row so the vertical highlight matches the photo.
fn dome_cap(canvas: &mut Canvas, seam_x: i32, cy: i32, rx: i32, ry: i32, left: bool) {
    let outline = 3;
    for y in cy - ry - outline..=cy + ry + outline {
        let dy = (y - cy) as f32 / (ry + outline) as f32;
        if dy.abs() > 1.0 {
            continue;
        }
        let half = ((rx + outline) as f32 * (1.0 - dy.abs().powf(2.6)).max(0.0).sqrt()) as i32;
        let (x, width) = if left {
            (seam_x - half, half + 1)
        } else {
            (seam_x, half + 1)
        };
        if x >= 0 && width > 0 {
            canvas.fill(
                Rect {
                    x: x as usize,
                    y: y.max(0) as usize,
                    width: width as usize,
                    height: 1,
                },
                0x0024_262A,
            );
        }
    }
    for y in cy - ry..=cy + ry {
        let dy = (y - cy) as f32 / ry as f32;
        let half = (rx as f32 * (1.0 - dy.abs().powf(2.6)).max(0.0).sqrt()) as i32;
        let v = (y - (cy - ry)) as f32 / (2 * ry) as f32;
        let color = ramp(v, &CAP_STOPS);
        let (x, width) = if left {
            (seam_x - half, half)
        } else {
            (seam_x + 1, half)
        };
        if x >= 0 && width > 0 {
            canvas.fill(
                Rect {
                    x: x as usize,
                    y: y.max(0) as usize,
                    width: width as usize,
                    height: 1,
                },
                color,
            );
        }
    }
}

fn draw_deck(canvas: &mut Canvas) {
    canvas.rounded(expand(PANEL, 5), 56, 0x001D2025);
    canvas.rounded_paint(PANEL, 51, |row| {
        tone(
            row,
            &[
                (0, 0x0069717D),
                (154, 0x00676E7C),
                (155, 0x00121419),
                (193, 0x00454D59),
                (207, 0x00697381),
                (640, 0x00626B79),
                (767, 0x00565F6E),
            ],
        )
    });
    canvas.fill(rect(55, 2020, 2112, 52), 0x00565F6E);
    canvas.fill(rect(55, 2072, 2112, 4), WHITE);
    canvas.fill(rect(55, 2076, 2112, 7), 0x001D2025);
    for (x, y) in [(2071, 1402), (2102, 1394)] {
        canvas.ellipse(x, y, 14, 14, 0x00AFB3BE);
        canvas.ellipse(x, y, 12, 12, 0x0006090E);
    }
}

fn draw_field_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    draw_power(canvas, keys);
    for (index, (digit, label, key)) in FIELDS.iter().enumerate() {
        let x = FIELD_X[index];
        let (width, height) = FIELD_SIZE;
        let outer = Rect::centered(
            x as usize,
            FIELD_Y as usize,
            width as usize,
            height as usize,
        );
        canvas.rounded(outer, 35, 0x0005_0607);
        canvas.rounded_ring(expand(outer, 3), 38, 3, 0x009FA6B2);
        let face = inset(outer, 9);
        canvas.rounded_vgrad(face, 26, WHITE, 0x00BEC3CC);
        canvas.rounded_vgrad(inset(face, 4), 22, 0x00DADCE3, WHITE);
        canvas.text_centered_bold_stretched(
            digit,
            x - 47,
            FIELD_Y - 5,
            SZ_FIELD,
            RED,
            0.23,
            1.,
            4,
            2,
        );
        canvas.text_centered_bold(label, x + 11, FIELD_Y - 5, SZ_FIELD, INK, 2, 1);
        add_key(keys, *key, x, FIELD_Y, width, height);
    }
}

/// Round power button: silver face, red power symbol drawn from an open arc
/// and a stem because the glyph set has no U+23FB.
fn draw_power(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (x, y) = POWER;
    let r = POWER_RADIUS;
    canvas.ellipse(x, y, r + 6, r + 6, 0x00AEB4BE);
    canvas.ellipse(x, y, r + 4, r + 4, INK);
    canvas.ellipse(x, y - 2, r - 6, r - 6, WHITE);
    canvas.ellipse_vgrad(x, y - 2, r - 10, r - 10, WHITE, 0x00CCCFD7);
    let ring = 19;
    canvas.ellipse_arc(x, y + 3, ring, ring, 5, 302.0, 360.0, RED);
    canvas.ellipse_arc(x, y + 3, ring, ring, 5, 0.0, 238.0, RED);
    canvas.fill(
        Rect {
            x: (x - 3) as usize,
            y: (y - 29) as usize,
            width: 6,
            height: 24,
        },
        RED,
    );
    add_key(keys, BbkKey::OnOff, x, y, r * 2, r * 2);
}

fn italic(c: &mut Canvas, text: &str, x: i32, y: i32, size: u8, weight: i32) {
    c.text_centered_bold_stretched(
        text,
        x - i32::from(size) / 12 - weight / 2,
        y,
        size,
        WHITE,
        0.24,
        1.,
        weight,
        weight.min(3),
    );
}

fn letter_cap(
    c: &mut Canvas,
    x: i32,
    y: i32,
    (w, h): (i32, i32),
    letter: &str,
    suffix: &str,
    sup: &str,
) {
    let (rx, ry) = (w / 2, h / 2);
    c.ellipse(x, y, rx + 3, ry + 3, 0x0087909D);
    c.ellipse(x, y, rx, ry, 0x00030507);
    c.ellipse_vgrad(x, y - 2, rx - 6, ry - 5, 0x0035363A, 0x00040506);
    c.ellipse_vgrad(x, y - 3, rx - 9, ry - 10, 0x001A1D20, 0x00101316);
    c.ellipse_arc(x, y - 3, rx - 9, ry - 10, 2, 228., 312., 0x00636569);
    if !letter.is_ascii() {
        c.text_centered_bold(
            letter,
            x,
            y - if suffix.is_empty() { 4 } else { 23 },
            SZ_FIELD,
            WHITE,
            2,
            1,
        );
        if !suffix.is_empty() {
            italic(c, suffix, x, y + 13, 35, 3);
        }
        return;
    }
    let offset = match letter {
        "X" | "C" => 9,
        "W" | "Z" | "R" | "I" | "J" => 20,
        "M" | "N" | "V" | "B" => 34,
        _ => 29,
    };
    italic(c, letter, x - offset, y - 7, 62, 5);
    let sx = x + if letter == "W" { 42 } else { 29 };
    match suffix {
        "" => {}
        "·" => c.ellipse(sx, y + 3, 7, 7, WHITE),
        "÷" => {
            c.line(sx - 14, y + 4, sx + 14, y + 4, 6, WHITE);
            for dy in [-8, 16] {
                c.ellipse(sx, y + dy, 4, 4, WHITE);
            }
        }
        "√" => {
            c.line(sx - 22, y + 9, sx - 15, y + 19, 5, WHITE);
            c.line(sx - 15, y + 19, sx - 5, y - 3, 5, WHITE);
            c.line(sx - 5, y - 3, sx + 21, y - 3, 5, WHITE);
        }
        _ if !sup.is_empty() => {
            italic(c, suffix, sx - 10, y + 7, 44, 4);
            italic(c, sup, sx + 14, y - 9, 30, 3);
        }
        _ => italic(
            c,
            suffix,
            sx,
            y + 6,
            if suffix.chars().count() == 1 { 45 } else { 38 },
            3,
        ),
    }
}

fn draw_qwerty_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for ((key, letter, suffix), x) in Q_ROW.into_iter().zip(Q_X) {
        letter_cap(canvas, x, Q_Y, Q_SIZE, letter, suffix, "");
        add_key(keys, key, x, Q_Y, Q_SIZE.0, Q_SIZE.1);
    }
}

fn draw_math_labels(canvas: &mut Canvas) {
    for (index, (base, sup, before)) in MATH.iter().enumerate() {
        let center = [299, 506, 706, 906, 1108, 1314, 1514, 1727, 1930][index];
        if *before {
            canvas.text_centered_bold(sup, center - 25, 1765, 30, LEGEND, 2, 1);
            canvas.line(center - 19, 1772, center - 11, 1784, 4, LEGEND);
            canvas.line(center - 11, 1784, center + 1, 1760, 4, LEGEND);
            canvas.line(center + 1, 1760, center + 32, 1760, 4, LEGEND);
            italic(canvas, "Y", center + 13, 1775, 29, 2);
        } else {
            for dx in 0..2 {
                superscript_label_raised(
                    canvas,
                    base,
                    sup,
                    SZ_SECONDARY,
                    SZ_SECONDARY_SUP,
                    LEGEND,
                    center + dx,
                    MATH_BASELINE,
                    18,
                );
            }
        }
    }
}

fn draw_z_legends(canvas: &mut Canvas) {
    for (label, center) in Z_LEGENDS {
        match label {
            "*" => {
                for (u, v) in [(0, 13), (11, 7), (11, -7)] {
                    canvas.line(center - u, 1912 - v, center + u, 1912 + v, 4, WHITE);
                }
            }
            "°′″" => {
                canvas.ellipse(center - 21, 1913, 10, 10, WHITE);
                canvas.ellipse(center - 21, 1913, 5, 5, 0x00626B79);
                for x in [center - 4, center + 9, center + 22] {
                    canvas.line(x, 1914, x + 5, 1902, 5, WHITE);
                }
            }
            "." => canvas.ellipse(center, 1916, 5, 5, WHITE),
            "," => {
                canvas.ellipse(center, 1916, 4, 4, WHITE);
                canvas.line(center + 2, 1916, center - 3, 1925, 4, WHITE);
            }
            "−" => canvas.line(center - 14, 1914, center + 14, 1914, 4, WHITE),
            _ => canvas.text_centered_bold(
                label,
                center,
                Z_LEGEND_Y - 3,
                if label.len() == 1 { 45 } else { SZ_SMALL },
                LEGEND,
                2,
                1,
            ),
        }
    }
}

fn draw_home_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for ((key, letter, suffix, sup), x) in A_ROW.into_iter().zip(A_X) {
        letter_cap(canvas, x, A_Y, A_SIZE, letter, suffix, sup);
        add_key(keys, key, x, A_Y, A_SIZE.0, A_SIZE.1);
    }
}
fn draw_bottom_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for ((key, letter, suffix), x) in Z_ROW.into_iter().zip(Z_X) {
        letter_cap(canvas, x, Z_Y, Z_SIZE, letter, suffix, "");
        add_key(keys, key, x, Z_Y, Z_SIZE.0, Z_SIZE.1);
    }
}

fn draw_flat_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (key, label, x) in FLAT {
        let (width, height) = FLAT_SIZE;
        let rect = Rect::centered(x as usize, FLAT_Y as usize, width as usize, height as usize);
        canvas.text_centered_bold(label, x, 2106, SZ_FLAT, LABEL, 2, 1);
        canvas.rounded(rect, 16, 0x0024_262A);
        let face = inset(rect, 5);
        canvas.rounded_vgrad(face, 11, 0x00EC_EEF3, 0x00AE_B2BC);
        canvas.rounded(
            Rect {
                x: face.x + 16,
                y: face.y + 8,
                width: face.width.saturating_sub(32),
                height: 9,
            },
            4,
            0x00FF_FFFF,
        );
        add_key(keys, key, x, FLAT_Y, width, height);
    }

    // RESET pinhole and its legend.
    canvas.text_centered_bold("RESET", 1833, 2136, SZ_RESET, INK, 2, 1);
    canvas.ellipse(1833, 2188, 22, 22, 0x00A8_ACB4);
    canvas.ellipse(1833, 2188, 16, 16, 0x001A_1C1E);
}

fn draw_speaker(canvas: &mut Canvas) {
    // Five rows of six tilted dashes.
    for (row, (y, start)) in SPEAKER_ROWS.iter().enumerate() {
        for column in 0..6 {
            let x = start + column * 47;
            let _ = row;
            canvas.ellipse_rotated(x, *y, 11, 17, 0.5, 0x0016_181C);
        }
    }
}

fn draw_exit_and_enter(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    round_button(canvas, 855, 2328, 74, "Exit", SZ_EXIT, 7, 4);
    round_button(canvas, 1150, 2371, 120, "Enter", SZ_ENTER, 9, -5);
    add_key(keys, BbkKey::Exit, 855, 2328, 148, 148);
    add_key(keys, BbkKey::Enter, 1150, 2371, 240, 240);
}

/// Domed round key with a printed legend.
#[allow(clippy::too_many_arguments)]
fn round_button(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    r: i32,
    label: &str,
    size: u8,
    ring: i32,
    text_dy: i32,
) {
    canvas.ellipse(x, y, r + 3, r + 3, WHITE);
    canvas.ellipse(x, y, r, r, 0x0026_282E);
    canvas.ellipse(x, y, r - ring / 2, r - ring / 2, 0x00E6_E9EE);
    canvas.ellipse_vgrad(x, y, r - ring, r - ring, 0x00CD_D0D8, 0x00B3B6BF);
    canvas.text_centered_bold(label, x + 2, y + text_dy + 2, size, WHITE, 3, 3);
    canvas.text_centered_bold(label, x, y + text_dy, size, 0x002C_2E34, 2, 1);
}

/// Five-way oval pad with a raised confirm button in the middle, plus the tall
/// rocker that pages up and down on the right.
fn draw_navigation(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (cx, cy) = (1621, 2399);
    let (rx, ry) = (220, 152);

    // Oval pad plate.
    canvas.ellipse(cx, cy, rx + 3, ry + 3, WHITE);
    canvas.ellipse(cx, cy, rx, ry, 0x0026_282E);
    canvas.ellipse(cx, cy, rx - 6, ry - 6, 0x00FA_FBFF);
    canvas.ellipse_vgrad(cx, cy, rx - 12, ry - 12, 0x00C2_C5CE, 0x00AD_B0B9);
    // Direction arrows: light triangles with a dark printed outline.
    let arrows = [
        (BbkKey::Up, (0, -1), (1620, 2306), 28),
        (BbkKey::Down, (0, 1), (1620, 2495), 28),
        (BbkKey::Left, (-1, 0), (1476, 2395), 30),
        (BbkKey::Right, (1, 0), (1763, 2395), 30),
    ];
    for (key, direction, (x, y), size) in arrows {
        outlined_triangle(canvas, x, y, size, direction, 0x002E_3034, 0x00C4_C8D0);
        add_key(keys, key, x, y, 96, 96);
    }

    // Centre button: a dark metallic sphere lit from the upper right.
    canvas.ellipse(cx, cy, 57, 57, WHITE);
    canvas.ellipse_paint(cx, cy, 55, 55, |dx, dy| {
        let nx = dx as f32 / 55.0;
        let ny = dy as f32 / 55.0;
        let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
        let light = (0.40 * nx - 0.52 * ny + 0.75 * nz).clamp(0.0, 1.0);
        let k = (light.powf(1.7) * 255.0) as u32;
        mix(0x001A_1E24, 0x00D4_D8E0, 255 - k, k)
    });
    add_key(keys, BbkKey::Enter, cx, cy, 110, 110);

    // Legends around the pad.
    canvas.text_centered_bold("修改", 1622, 2222, SZ_NAV, LABEL, 2, 1);
    canvas.text_centered_bold("查找", 1621, 2580, SZ_NAV, LABEL, 2, 1);
    for dx in 0..2 {
        canvas.text_vertical_centered("删除", 1366 + dx, 2390, SZ_NAV, LABEL);
        canvas.text_vertical_centered("插入", 1878 + dx, 2388, SZ_NAV, LABEL);
    }

    // One tall rocker key with a page-up arrow above a page-down arrow.
    let rocker_x = 1997;
    let (rrx, rry) = (73, 171);
    canvas.ellipse(rocker_x, cy, rrx + 3, rry + 3, WHITE);
    canvas.ellipse(rocker_x, cy, rrx, rry, 0x0026_282E);
    canvas.ellipse(rocker_x, cy, rrx - 6, rry - 6, 0x00FA_FBFF);
    canvas.ellipse_vgrad(rocker_x, cy, rrx - 11, rry - 11, 0x00D3_D5DC, 0x00B8_BBC3);
    for (key, offset, direction) in [(BbkKey::PgUp, -86, (0, -1)), (BbkKey::PgDn, 84, (0, 1))] {
        outlined_triangle(
            canvas,
            rocker_x,
            cy + offset,
            27,
            direction,
            0x002E_3034,
            0x00C4_C8D0,
        );
        add_key(keys, key, rocker_x, cy + offset, 120, 130);
    }
}

/// Triangle outline: a dark triangle with a smaller light one inside it.
fn outlined_triangle(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    size: i32,
    direction: (i32, i32),
    edge: u32,
    fill: u32,
) {
    let points = triangle_points(cx, cy, size, direction);
    let centroid = (
        (points[0].0 + points[1].0 + points[2].0) / 3,
        (points[0].1 + points[1].1 + points[2].1) / 3,
    );
    let inner: Vec<(i32, i32)> = points
        .iter()
        .map(|&(x, y)| {
            (
                centroid.0 + (x - centroid.0) * 62 / 100,
                centroid.1 + (y - centroid.1) * 62 / 100,
            )
        })
        .collect();
    canvas.poly(&points, edge);
    canvas.poly(&inner, fill);
}

fn triangle_points(cx: i32, cy: i32, size: i32, direction: (i32, i32)) -> [(i32, i32); 3] {
    let (dx, dy) = direction;
    let tip = (cx + dx * size, cy + dy * size);
    let base_x = cx - dx * size * 55 / 100;
    let base_y = cy - dy * size * 55 / 100;
    let (px, py) = (-dy, dx);
    let spread = size * 85 / 100;
    [
        tip,
        (base_x + px * spread, base_y + py * spread),
        (base_x - px * spread, base_y - py * spread),
    ]
}

fn draw_bottom_latch(canvas: &mut Canvas) {
    // Recessed slot in a silver capsule: bright ends, a dark well and a
    // ribbed grey bar inside it.
    canvas.rounded(
        Rect {
            x: 946,
            y: 2532,
            width: 249,
            height: 72,
        },
        36,
        0x0078_7C84,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 949,
            y: 2535,
            width: 243,
            height: 66,
        },
        33,
        0x00F4_F6FA,
        0x00B4_B8C0,
    );
    canvas.ellipse_alpha(972, 2568, 15, 22, WHITE, 90);
    canvas.ellipse_alpha(1170, 2568, 15, 22, WHITE, 90);
    canvas.rounded(
        Rect {
            x: 984,
            y: 2540,
            width: 172,
            height: 58,
        },
        14,
        0x0016_181C,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 988,
            y: 2544,
            width: 164,
            height: 50,
        },
        12,
        0x0068_6C76,
        0x0058_5C66,
    );
    for x in (994..1150).step_by(6) {
        canvas.line(x, 2548, x, 2590, 1, 0x0048_4C56);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printed_legends_match_the_calculator_rows() {
        assert_eq!(Q_ROW[7], (BbkKey::I, "I", "x"));
        assert_eq!(MATH[6], ("√Y", "x", true));
        assert_eq!(MATH[8], ("X!", "", false));
        assert_eq!(Z_ROW[1], (BbkKey::X, "X", ""));
        assert_eq!(Z_ROW[5], (BbkKey::N, "N", "MC"));
        assert_eq!(Z_LEGENDS[7].0, "°′″");
    }

    #[test]
    fn key_centres_select_and_highlight_their_contacts() {
        use crate::DeviceSkin;
        use bbkemu_core::model::MODEL_4988;
        let skin = DeviceSkin::code(&MODEL_4988, 4).unwrap();
        assert_eq!(skin.keys.len(), 53);
        let mut idle = Vec::new();
        let mut pressed = Vec::new();
        skin.render_preview(None, &mut idle);
        for region in &skin.keys {
            let r = region.rect;
            let x = skin.scale_x(r.x + r.width / 2);
            let y = skin.scale_y(r.y + r.height / 2);
            assert_eq!(skin.hit_test(x, y), Some(region.key));
            assert_eq!(skin.hit_test_code(x, y), Some(region.code));
            skin.render_preview(Some(region.code), &mut pressed);
            let start = (y - 4) * skin.width() + x - 4;
            assert_ne!(
                &idle[start..start + 8],
                &pressed[start..start + 8],
                "{:?}",
                region.key
            );
        }
    }

    /// No cap may reach its neighbour: every row has to keep a visible gap, as
    /// the reference photo does, or the caps fuse into one black band.
    #[test]
    fn every_letter_row_keeps_a_gap_between_caps() {
        let rows: [(&[i32], (i32, i32)); 3] = [(&Q_X, Q_SIZE), (&A_X, A_SIZE), (&Z_X, Z_SIZE)];
        for (row, (width, _)) in rows {
            for pair in row.windows(2) {
                let gap = pair[1] - pair[0] - width;
                assert!(
                    gap >= 16,
                    "caps of {width} px on a {} px pitch leave only {gap} px",
                    pair[1] - pair[0]
                );
            }
        }
    }

    /// The legends hug the home row: the photograph leaves a small strip of
    /// panel between the legend baseline and the top of the caps below them.
    #[test]
    fn maths_legends_hug_the_home_row() {
        let home_top = A_Y - A_SIZE.1 / 2;
        let gap = home_top - MATH_BASELINE;
        assert!(
            (6..=14).contains(&gap),
            "legend baseline {MATH_BASELINE} leaves {gap} px of panel above the home row at {home_top}"
        );
        let q_bottom = Q_Y + Q_SIZE.1 / 2;
        assert!(
            MATH_BASELINE > q_bottom - 20 && MATH_BASELINE < q_bottom + 40,
            "legend baseline {MATH_BASELINE} is not in the gap under the QWERTY caps at {q_bottom}"
        );
    }

    /// The small legends above the bottom row must sit between the home row
    /// and the bottom caps without touching either.
    #[test]
    fn small_legends_sit_between_the_home_and_bottom_rows() {
        let home_bottom = A_Y + A_SIZE.1 / 2;
        let bottom_top = Z_Y - Z_SIZE.1 / 2;
        assert!(Z_LEGEND_Y > home_bottom - 8);
        assert!(Z_LEGEND_Y + SZ_SMALL as i32 / 2 < bottom_top);
    }
}
