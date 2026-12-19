//! Code-drawn A4988 shell.
//!
//! Coordinates are expressed in the 2220x2666 source space of `res/4988.png`
//! and were measured from it. The A4988 is a sibling of the A4980 with a
//! different body: a silver lid around a grey bezel, a dark barrel hinge with
//! silver end caps, a slate keyboard panel with glossy black oval keys and a
//! five-way navigation pad.

use bbkemu_core::input::BbkKey;

use super::{
    add_key, cap, letter_cap, mix, superscript_label_raised, Canvas, CapStyle, KeyRegion, KeyText,
    Rect,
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
const LID_GROOVE: u32 = 0x004E_525A;

const DECK_TOP: u32 = 0x00D6_DBE1;
const DECK_BOTTOM: u32 = 0x00C6_CAD5;
const DECK_EDGE: u32 = 0x0054_5860;
const DECK_HILITE: u32 = 0x00EC_EEF3;

const BEZEL_TOP: u32 = 0x0088_909C;
const BEZEL_BOTTOM: u32 = 0x007A_8490;
const BEZEL_DARK: u32 = 0x005C_6470;
const BEZEL_LIGHT: u32 = 0x00A8_B0BC;

const GLASS_TOP: u32 = 0x007E_8E82;
const GLASS_BOTTOM: u32 = 0x006E_8278;

const PANEL_BAND_TOP: u32 = 0x0068_707C;
const PANEL_BAND_BOTTOM: u32 = 0x0076_7E8A;
const PANEL_GROOVE: u32 = 0x0016_191D;
const PANEL_TOP: u32 = 0x0074_7E8A;
const PANEL_BOTTOM: u32 = 0x0064_6D7A;

const KEY_TOP: u32 = 0x001E_2024;
const KEY_BOTTOM: u32 = 0x0018_1A1D;
const KEY_EDGE: u32 = 0x0004_0506;

const SILVER_TOP: u32 = 0x00F4_F6F9;
const SILVER_BOTTOM: u32 = 0x00B4_B8C2;

const RED: u32 = 0x00D0_1820;
const INK: u32 = 0x0014_1416;
const WHITE: u32 = 0x00FF_FFFF;
const LABEL: u32 = 0x001A_1C20;
const LEGEND: u32 = 0x00E8_EBF0;

const BRAND_FACE: u32 = 0x00F2_F4F8;
const BRAND_EDGE: u32 = 0x0008_090B;

// Text sizes, calibrated against the ink heights measured on the photograph.
const SZ_FIELD: u8 = 42;
const SZ_NUMERAL: u8 = 42;
const SZ_LETTER_4988: u8 = 64;
const LETTER_STRETCH: f32 = 1.0;
const SZ_SUB_LETTER: u8 = 36;
const SZ_SUP_LETTER: u8 = 28;
const SZ_SECONDARY: u8 = 42;
const SZ_SECONDARY_SUP: u8 = 28;
const SZ_SMALL: u8 = 36;
const SZ_FLAT: u8 = 44;
const SZ_NAV: u8 = 40;
const SZ_RESET: u8 = 38;
const SZ_EXIT: u8 = 52;
const SZ_ENTER: u8 = 62;
const SZ_LOGO: u8 = 84;
const STRETCH_LOGO: f32 = 1.37;

const BLACK: CapStyle = CapStyle {
    top: KEY_TOP,
    bottom: KEY_BOTTOM,
    edge: KEY_EDGE,
};

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Lid half of the body: narrower than the deck, with bottom corners that
/// curve inward into the hinge notch.
const LID_SHAPE: Rect = Rect {
    x: 26,
    y: 24,
    width: 2172,
    height: 1266,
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
    height: 82,
};

const BEZEL_RECT: Rect = Rect {
    x: 186,
    y: 108,
    width: 1848,
    height: 920,
};

/// Glass plate of the LCD, in source coordinates. The active panel sits ten
/// pixels inside it, so the gasket and inner shadow stay visible around the
/// framebuffer overlay.
const GLASS: Rect = Rect {
    x: 314,
    y: 220,
    width: 1592,
    height: 736,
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
    y: 1368,
    width: 2110,
    height: 716,
};
const PANEL_GROOVE_TOP: usize = 104;
const PANEL_GROOVE_BOTTOM: usize = 128;
const PANEL_FACE_START: usize = 152;

const Q_ROW: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Q, "Q", "Ac"),
    (BbkKey::W, "W", "c"),
    (BbkKey::E, "E", "+/-"),
    (BbkKey::R, "R", "%"),
    (BbkKey::T, "T", "·"),
    (BbkKey::Y, "Y", "+"),
    (BbkKey::U, "U", "−"),
    (BbkKey::I, "I", "×"),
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
    ("√y", "x", true),
    ("X", "2", false),
    ("X", "!", false),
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
    (BbkKey::X, "X", ")"),
    (BbkKey::C, "C", ""),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M−"),
    (BbkKey::N, "N", "Mc"),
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
    ("_", 801),
    ("/", 1004),
    ("?", 1212),
    ("*", 1414),
    ("o'''", 1622),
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
const FLAT_Y: i32 = 2161;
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
    draw_hinge(canvas);
    draw_deck(canvas);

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

    // Foot tab on the bottom edge.
    canvas.rounded_vgrad(FOOT, 16, 0x00F0_F3F8, 0x00B6_BAC2);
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
    // Inner moulded groove around the lid face.
    canvas.rounded_corners_ring(
        inset(LID_SHAPE, 14),
        LID_RADII.map(|r| r.saturating_sub(14)),
        3,
        LID_GROOVE,
    );
    // Horizontal groove just above the bezel.
    canvas.line(70, 99, 2140, 99, 3, 0x0032_3438);

    // Soft shadow cast by the bezel onto the silver band beneath it.
    canvas.rounded_vgrad(
        Rect {
            x: 70,
            y: 1046,
            width: 2080,
            height: 160,
        },
        6,
        0x00A9_ACB4,
        0x00DA_DCE2,
    );
    // Bright ridge and shallow groove above the hinge barrel.
    canvas.line(60, 1206, 2160, 1206, 2, 0x00F4_F6FA);
    canvas.line(60, 1211, 2160, 1211, 4, 0x007C_8088);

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
    canvas.rounded_ring(expand(BEZEL_RECT, 4), 28, 2, 0x00EC_EEF3);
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
    canvas.rounded_ring(expand(GLASS, 7), 13, 2, 0x00C4_CAD4);

    // Keep the LCD overlay rectangle aligned with the active area of the
    // glass; the caller passes it in.
    let _ = screen;

    // Numerals 1..0 printed on the bezel under the glass.
    const NUMERAL_X: [i32; 10] = [614, 724, 837, 942, 1057, 1169, 1281, 1392, 1500, 1610];
    for (index, center) in NUMERAL_X.iter().enumerate() {
        let label = ((index + 1) % 10).to_string();
        canvas.text_centered_bold(&label, *center, 990, SZ_NUMERAL, 0x00F2_F4F6, 2, 1);
    }
}

/// The "步步高" wordmark: white italic letters with a printed black contour,
/// centred on the silver lid just under the glass.
fn draw_logo(canvas: &mut Canvas) {
    let text = "步步高";
    let (cx, cy) = (1107, 1114);
    // Outline first: the same wordmark stamped in every direction.
    for dy in -10..=10 {
        for dx in -10..=10 {
            if dx * dx + dy * dy <= 100 {
                canvas.text_centered_stretched(
                    text,
                    cx + dx,
                    cy + dy,
                    SZ_LOGO,
                    BRAND_EDGE,
                    0.18,
                    STRETCH_LOGO,
                );
            }
        }
    }
    canvas.text_centered_stretched(text, cx, cy, SZ_LOGO, BRAND_FACE, 0.18, STRETCH_LOGO);
}

/// Vertical colour ramp helper for the cylindrical hinge parts.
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
    (0.45, 0x00A5_ADB9),
    (0.52, 0x00A4_ACB4),
    (0.59, 0x006B_727E),
    (0.66, 0x0047_4E57),
    (0.73, 0x002E_3238),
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
    canvas.rounded_ring(expand(HINGE_BARREL, 2), 74, 2, 0x0010_1216);
    canvas.rounded_paint(HINGE_BARREL, 72, |row| {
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
    canvas.line(100, 1361, 2124, 1361, 4, 0x0000_0000);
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
    // The slate keyboard panel: lighter band, dark groove, then the slate face.
    canvas.rounded_ring(expand(PANEL, 3), 43, 3, 0x0020_242A);
    canvas.rounded_paint(PANEL, 40, |row| {
        if row < PANEL_GROOVE_TOP {
            let k = row as u32 * 255 / PANEL_GROOVE_TOP.max(1) as u32;
            mix(PANEL_BAND_TOP, PANEL_BAND_BOTTOM, 255 - k, k)
        } else if row < PANEL_GROOVE_BOTTOM {
            let k = (row - PANEL_GROOVE_TOP) as u32 * 255
                / (PANEL_GROOVE_BOTTOM - PANEL_GROOVE_TOP).max(1) as u32;
            mix(PANEL_GROOVE, 0x002A_2E34, 255 - k, k)
        } else if row < PANEL_FACE_START {
            let k = (row - PANEL_GROOVE_BOTTOM) as u32 * 255
                / (PANEL_FACE_START - PANEL_GROOVE_BOTTOM).max(1) as u32;
            mix(0x002A_2E34, PANEL_TOP, 255 - k, k)
        } else if row + 8 >= PANEL.height {
            // Dark shadow line along the bottom lip of the panel.
            let k = ((row + 8 - PANEL.height) as u32 * 255 / 8).min(255);
            mix(PANEL_BOTTOM, 0x0020_2327, 255 - k, k)
        } else {
            let span = PANEL.height - PANEL_FACE_START - 8;
            let k = (row - PANEL_FACE_START) as u32 * 255 / span.max(1) as u32;
            mix(PANEL_TOP, PANEL_BOTTOM, 255 - k, k)
        }
    });
}

// ---------------------------------------------------------------------------
// Keys
// ---------------------------------------------------------------------------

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
        let face = inset(outer, 9);
        canvas.rounded_vgrad(face, 26, SILVER_TOP, SILVER_BOTTOM);
        canvas.rounded(
            Rect {
                x: face.x + 18,
                y: face.y + 9,
                width: face.width.saturating_sub(36),
                height: 9,
            },
            4,
            0x00FF_FFFF,
        );
        // Red digit, then the field name.
        let badge = Canvas::text_width(digit, SZ_FIELD);
        let name = Canvas::text_width(label, SZ_FIELD);
        let left = x - (badge + name + 6) / 2;
        canvas.text_centered_bold(digit, left + badge / 2, FIELD_Y - 2, SZ_FIELD, RED, 2, 1);
        canvas.text_bold(label, left + badge + 6, FIELD_Y + 16, SZ_FIELD, INK, 2, 1);
        add_key(keys, *key, x, FIELD_Y, width, height);
    }
}

/// Round power button: silver face, red power symbol drawn from an open arc
/// and a stem because the glyph set has no U+23FB.
fn draw_power(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (x, y) = POWER;
    let r = POWER_RADIUS;
    canvas.ellipse_alpha(x + 2, y + 7, r + 3, r + 3, 0x000000, 70);
    canvas.ellipse(x, y, r, r, 0x002A_2C31);
    canvas.ellipse(x, y, r - 3, r - 3, 0x00E8_ECF1);
    canvas.ellipse_vgrad(x, y, r - 7, r - 7, 0x00FA_FBFD, 0x00C4_C8D0);
    canvas.ellipse_alpha(x, y - 16, 20, 10, WHITE, 130);

    let ring = 16;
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

fn draw_qwerty_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = Q_SIZE;
    for (index, (key, letter, suffix)) in Q_ROW.iter().enumerate() {
        let x = Q_X[index];
        letter_cap(
            canvas,
            x,
            Q_Y,
            width,
            height,
            SZ_LETTER_4988,
            LETTER_STRETCH,
            SZ_SUB_LETTER,
            SZ_SUP_LETTER,
            BLACK,
            WHITE,
            KeyText {
                glyph: letter,
                suffix,
                superscript: "",
            },
        );
        add_key(keys, *key, x, Q_Y, width, height);
    }
}

fn draw_math_labels(canvas: &mut Canvas) {
    for (index, (base, sup, before)) in MATH.iter().enumerate() {
        let center = (Q_X[index] + Q_X[index + 1]) / 2 + 10;
        if *before {
            let base_width = Canvas::text_width(base, SZ_SECONDARY);
            let sup_width = Canvas::text_width(sup, SZ_SECONDARY_SUP);
            let left = center - (base_width + sup_width) / 2;
            canvas.text_bold(
                base,
                left + sup_width,
                MATH_BASELINE,
                SZ_SECONDARY,
                LEGEND,
                2,
                1,
            );
            canvas.text_bold(
                sup,
                left,
                MATH_BASELINE - 18,
                SZ_SECONDARY_SUP,
                LEGEND,
                2,
                1,
            );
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
        canvas.text_centered_bold(label, center, Z_LEGEND_Y, SZ_SMALL, LEGEND, 2, 1);
    }
}

fn draw_home_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = A_SIZE;
    for (index, (key, letter, suffix, superscript)) in A_ROW.iter().enumerate() {
        let x = A_X[index];
        letter_cap(
            canvas,
            x,
            A_Y,
            width,
            height,
            SZ_LETTER_4988,
            LETTER_STRETCH,
            SZ_SUB_LETTER,
            SZ_SUP_LETTER,
            BLACK,
            WHITE,
            KeyText {
                glyph: letter,
                suffix,
                superscript,
            },
        );
        add_key(keys, *key, x, A_Y, width, height);
    }
}

fn draw_bottom_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = Z_SIZE;
    for (index, (key, letter, suffix)) in Z_ROW.iter().enumerate() {
        let x = Z_X[index];
        if letter
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic())
        {
            letter_cap(
                canvas,
                x,
                Z_Y,
                width,
                height,
                SZ_LETTER_4988,
                LETTER_STRETCH,
                SZ_SUB_LETTER,
                SZ_SUP_LETTER,
                BLACK,
                WHITE,
                KeyText {
                    glyph: letter,
                    suffix,
                    superscript: "",
                },
            );
        } else if suffix.is_empty() {
            cap(canvas, x, Z_Y, width, height, BLACK);
            canvas.text_centered_bold(letter, x, Z_Y - 2, SZ_FIELD, WHITE, 2, 1);
        } else {
            cap(canvas, x, Z_Y, width, height, BLACK);
            canvas.text_centered_bold(letter, x, Z_Y - 22, SZ_FIELD, WHITE, 2, 1);
            canvas.text_centered_bold(suffix, x, Z_Y + 28, SZ_SECONDARY_SUP, WHITE, 2, 1);
        }
        add_key(keys, *key, x, Z_Y, width, height);
    }
}

fn draw_flat_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (key, label, x) in FLAT {
        let (width, height) = FLAT_SIZE;
        let rect = Rect::centered(x as usize, FLAT_Y as usize, width as usize, height as usize);
        canvas.text_centered_bold(label, x, 2104, SZ_FLAT, LABEL, 2, 1);
        canvas.rounded(rect, 28, 0x0024_262A);
        let face = inset(rect, 5);
        canvas.rounded_vgrad(face, 23, 0x00EC_EEF3, 0x00AE_B2BC);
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
    canvas.text_centered_bold("RESET", 1833, 2132, SZ_RESET, 0x007E_828A, 2, 1);
    canvas.ellipse(1822, 2176, 22, 22, 0x00A8_ACB4);
    canvas.ellipse(1822, 2176, 16, 16, 0x001A_1C1E);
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
    round_button(canvas, 853, 2330, 74, "Exit", SZ_EXIT, 7, 4);
    round_button(canvas, 1149, 2373, 120, "Enter", SZ_ENTER, 9, -5);
    add_key(keys, BbkKey::Exit, 853, 2330, 148, 148);
    add_key(keys, BbkKey::Enter, 1149, 2373, 240, 240);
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
    canvas.ellipse_alpha(x + 3, y + 9, r + 4, r + 4, 0x000000, 65);
    canvas.ellipse(x, y, r, r, 0x0026_282E);
    canvas.ellipse(x, y, r - ring / 2, r - ring / 2, 0x00E6_E9EE);
    canvas.ellipse_vgrad(x, y, r - ring, r - ring, 0x00C4_C8D0, 0x009CA0AA);
    canvas.ellipse_alpha(x, y - r / 2, (r * 2) / 3, r / 4, WHITE, 90);
    // Light reflection along the lower rim.
    canvas.ellipse_alpha(x, y + r / 3, (r * 3) / 4, r / 6, 0x00F4_F6FA, 70);
    canvas.text_centered_bold(label, x, y + text_dy, size, 0x002C_2E34, 2, 1);
}

/// Five-way oval pad with a raised confirm button in the middle, plus the tall
/// rocker that pages up and down on the right.
fn draw_navigation(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (cx, cy) = (1619, 2402);
    let (rx, ry) = (220, 152);

    // Oval pad plate.
    canvas.ellipse_alpha(cx + 3, cy + 9, rx + 4, ry + 4, 0x000000, 55);
    canvas.ellipse(cx, cy, rx, ry, 0x0026_282E);
    canvas.ellipse(cx, cy, rx - 6, ry - 6, 0x00E8_EBF0);
    canvas.ellipse_vgrad(cx, cy, rx - 12, ry - 12, 0x00BC_C0C8, 0x00A4_A8B2);
    // Shading around the centre knob and a soft highlight to its right.
    canvas.ellipse_alpha(cx, cy, 82, 82, 0x0058_5C68, 55);
    canvas.ellipse_alpha(cx + 58, cy - 6, 34, 40, WHITE, 70);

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
    canvas.ellipse_alpha(cx + 2, cy + 4, 58, 58, 0x000000, 80);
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
    canvas.text_centered_bold("查找", 1621, 2583, SZ_NAV, LABEL, 2, 1);
    for dx in 0..2 {
        canvas.text_vertical_centered("删除", 1378 + dx, 2390, SZ_NAV, LABEL);
        canvas.text_vertical_centered("插入", 1895 + dx, 2388, SZ_NAV, LABEL);
    }

    // One tall rocker key with a page-up arrow above a page-down arrow.
    let rocker_x = 1994;
    let (rrx, rry) = (73, 171);
    canvas.ellipse_alpha(rocker_x + 3, cy + 10, rrx + 3, rry + 3, 0x000000, 55);
    canvas.ellipse(rocker_x, cy, rrx, rry, 0x0026_282E);
    canvas.ellipse(rocker_x, cy, rrx - 6, rry - 6, 0x00E8_EBF0);
    canvas.ellipse_vgrad(rocker_x, cy, rrx - 11, rry - 11, 0x00BE_C2CA, 0x00A2_A6B0);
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
