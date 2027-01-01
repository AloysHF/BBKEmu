//! Code-drawn BBK 7980 shell.
//!
//! Coordinates are expressed in the 2238x2683 source space of `res/7980.png`
//! and were measured from it. The 7980 is a taller, slimmer clamshell than the
//! A-series: a silver lid holding a 240x120 four-shade panel between two
//! slatted speaker grilles, a blue hinge barrel with silver end caps, a blue
//! keyboard deck and a grey control area with a round Esc, a wide Enter and
//! two arrow clusters.
//!
//! Unlike the A-series — whose keys are a `BbkKey` discriminant — the 7980
//! keyboard is a 64-contact matrix read over I/O ports 0/1. Each key therefore
//! registers a `code` (the matrix position, 0..=63) via [`add_key_code`]; the
//! `BbkKey` slot only carries the closest semantic match so `hit_test` still
//! returns something meaningful.

use bbkemu_core::input::BbkKey;

use super::bbk7xx::{brand_with_width, rect};
use super::{add_key_code, mix, superscript_label, Canvas, KeyRegion, KeyText, Rect};

/// Stable id shared with `bbkemu_core::model`.
pub(super) const MODEL_ID: &str = "7980";

// ---------------------------------------------------------------------------
// Palette (sampled from the reference photograph)
// ---------------------------------------------------------------------------

/// Silver lid above the hinge.
const LID_STOPS: [(f32, u32); 8] = [
    (0., 0x00E6_E5E7),
    (0.024, 0x00F2_F1F4),
    (0.031, 0x00AB_AAA9),
    (0.05, 0x00DE_DDE1),
    (0.82, 0x00DB_DBE0),
    (0.84, 0x00CB_CBD0),
    (0.94, 0x00E6_E6EB),
    (1., 0x00DA_DADE),
];
const LID_EDGE: u32 = 0x00A6_A6A8;

/// LCD glass: dark green with a soft inner shadow.
const GLASS_SHADOW: u32 = 0x001A_231D;
const GLASS_RIM: u32 = 0x000A_100B;
const GLASS_STOPS: [(f32, u32); 5] = [
    (0.00, 0x006A_7B6E),
    (0.15, 0x0066_786C),
    (0.45, 0x0064_766A),
    (0.80, 0x005F_7064),
    (1.00, 0x005C_6C61),
];

/// Speaker grilles on the lid.
const SPEAKER_FACE: u32 = 0x00D8_D6D2;
const SPEAKER_EDGE: u32 = 0x009A_9894;
const SPEAKER_SLOT: u32 = 0x005C_5850;
const SPEAKER_SHADOW: u32 = 0x00A8_A49C;
const SPEAKER_LIGHT: u32 = 0x00F8_F8F6;

/// Blue hinge barrel with silver end caps between the lid and the deck.
const BARREL_STOPS: [(f32, u32); 20] = [
    (0.00, 0x0009_0B0D),
    (0.04, 0x0018_2331),
    (0.08, 0x0050_6E8E),
    (0.11, 0x00A0_BCD5),
    (0.16, 0x0070_98B6),
    (0.23, 0x0050_75A1),
    (0.27, 0x0089_B2CC),
    (0.34, 0x00B7_DAEE),
    (0.41, 0x00C8_E4F8),
    (0.48, 0x00C7_E7F7),
    (0.52, 0x00AC_CEE9),
    (0.57, 0x00B1_D4ED),
    (0.61, 0x0091_B9D8),
    (0.66, 0x0074_9FC1),
    (0.71, 0x0064_93B5),
    (0.75, 0x0050_789A),
    (0.80, 0x0038_5B78),
    (0.87, 0x0022_3F59),
    (0.93, 0x001F_3D54),
    (0.98, 0x000C_2742),
];
const HINGE_CAP_STOPS: [(f32, u32); 9] = [
    (0.00, 0x006E_7072),
    (0.05, 0x00D6_D7D9),
    (0.14, 0x00CF_D0D2),
    (0.28, 0x00FA_FAFA),
    (0.55, 0x00FB_FBFB),
    (0.72, 0x00D6_D6D8),
    (0.85, 0x009C_9C9E),
    (0.94, 0x0068_696B),
    (1.00, 0x0028_292B),
];
const HINGE_CAP_EDGE: u32 = 0x0070_7274;

/// Blue keyboard deck.
const DECK_STOPS: [(f32, u32); 17] = [
    (0.00, 0x0080_A7CC),
    (0.02, 0x0086_ACD0),
    (0.06, 0x0096_BED9),
    (0.14, 0x0099_BEDE),
    (0.164, 0x00AF_D1EF),
    (0.188, 0x00C4_E1F4),
    (0.193, 0x0096_BCDB),
    (0.23, 0x0038_6080),
    (0.265, 0x00AD_CFEA),
    (0.50, 0x0087_ADCE),
    (0.70, 0x0083_AACF),
    (0.88, 0x0085_ADD1),
    (0.94, 0x0078_A0C4),
    (0.975, 0x0086_AECC),
    (0.988, 0x008B_B4D8),
    (0.995, 0x0088_B1D4),
    (1.00, 0x0090_B8D8),
];
/// Dark horizontal seam between the top strip of the deck and the key field.
const SEAM_STOPS: [(f32, u32); 10] = [
    (0.00, 0x0062_8DB7),
    (0.06, 0x002B_4E6E),
    (0.14, 0x0013_2C3E),
    (0.30, 0x0012_2C40),
    (0.45, 0x001A_354A),
    (0.60, 0x0022_435E),
    (0.72, 0x0033_5B79),
    (0.84, 0x004B_789E),
    (0.94, 0x006E_9EBE),
    (1.00, 0x0085_B5CC),
];
const DECK_EDGE: u32 = 0x0022_384A;

/// Grey control area below the keys.
const PANEL_STOPS: [(f32, u32); 6] = [
    (0.00, 0x00D8_D8DC),
    (0.06, 0x00DE_DEE2),
    (0.30, 0x00E0_E0E4),
    (0.60, 0x00DA_DADE),
    (0.85, 0x00D5_D5D9),
    (1.00, 0x00D6_D6DA),
];

const WHITE_KEY_STOPS: [(f32, u32); 8] = [
    (0.00, 0x00FC_FDFF),
    (0.10, 0x00F0_F0F3),
    (0.42, 0x00E2_E2E5),
    (0.72, 0x00E2_E2E6),
    (0.84, 0x00BE_BEC2),
    (0.93, 0x00AA_AAAE),
    (0.98, 0x0094_9498),
    (1.00, 0x0058_595F),
];
const WHITE_KEY_EDGE: u32 = 0x0018_1C24;

const BLACK_KEY_STOPS: [(f32, u32); 5] = [
    (0., 0x002C_2B2F),
    (0.2, 0x0024_2326),
    (0.7, 0x001F_1E21),
    (0.94, 0x0018_1719),
    (1., 0x0009_090A),
];
const KEY_SHADOW: u32 = 0x0010_1C2A;

const GREY_KEY_STOPS: [(f32, u32); 6] = [
    (0.00, 0x00EC_ECEA),
    (0.12, 0x00E0_E0DE),
    (0.50, 0x00D0_D0CE),
    (0.80, 0x00C6_C6C4),
    (0.93, 0x00B6_B6B4),
    (1.00, 0x00A2_A2A0),
];
const GREY_KEY_EDGE: u32 = 0x0044_4648;

const RED: u32 = 0x00E8_1E14;
const WHITE: u32 = 0x00FF_FFFF;
const LABEL: u32 = 0x0020_2022;
const LOGO_INK: u32 = 0x004E_4F56;

// Text sizes, calibrated against the ink heights on the photograph.
const SZ_LETTER_7980: u8 = 66;
const SZ_SUB_7980: u8 = 34;
const SZ_SUP_7980: u8 = 26;
const SZ_NUM: u8 = 48;
const SZ_FIELD: u8 = 46;
const SZ_CAPS: u8 = 48;
const SZ_SHIFT: u8 = 54;
const SZ_SPACE_CN: u8 = 42;
const SZ_SPACE_EN: u8 = 34;
const SZ_MEIYIN: u8 = 52;
const SZ_SMALL: u8 = 36;
const SZ_NAV: u8 = 54;
const SZ_RESET: u8 = 42;
// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// The silver lid shell. The hinge caps and barrel bridge the gap down to the
/// lower shell, leaving the background visible in the notches either side.
const LID_BODY: Rect = Rect {
    x: 11,
    y: 7,
    width: 2216,
    height: 1292,
};
const LID_RADII: [usize; 4] = [100, 100, 46, 46];
/// The lower shell that carries the deck and the control panel.
const LOWER_BODY: Rect = Rect {
    x: 11,
    y: 1306,
    width: 2216,
    height: 1346,
};
const LOWER_RADII: [usize; 4] = [48, 48, 72, 72];

/// Recessed dark frame around the LCD glass.
const BEZEL_RECT: Rect = Rect {
    x: 310,
    y: 203,
    width: 1614,
    height: 853,
};

/// Blue hinge barrel between the lid and the keyboard deck.
const HINGE: Rect = Rect {
    x: 378,
    y: 1236,
    width: 1480,
    height: 132,
};

/// Silver end caps either side of the hinge barrel.
const HINGE_CAP_LEFT: Rect = Rect {
    x: 142,
    y: 1233,
    width: 238,
    height: 152,
};
const HINGE_CAP_RIGHT: Rect = Rect {
    x: 1853,
    y: 1233,
    width: 236,
    height: 152,
};

/// Blue keyboard deck.
const DECK: Rect = Rect {
    x: 37,
    y: 1338,
    width: 2164,
    height: 744,
};

/// Grey control area under the keys.
const PANEL: Rect = Rect {
    x: 37,
    y: 2083,
    width: 2164,
    height: 568,
};

// Speaker perforations on the lid, left and right of the glass.
const SPEAKER_LEFT: Rect = Rect {
    x: 125,
    y: 180,
    width: 150,
    height: 898,
};
const SPEAKER_RIGHT: Rect = Rect {
    x: 1962,
    y: 181,
    width: 150,
    height: 898,
};

/// Speaker perforations in the bottom-left corner of the panel: six rows of
/// six slanted ovals.
const SPEAKER_DECK_ROWS: [(i32, i32); 6] = [
    (2294, 238),
    (2341, 202),
    (2388, 167),
    (2434, 233),
    (2480, 197),
    (2526, 162),
];

// ---------------------------------------------------------------------------
// Key rows
// ---------------------------------------------------------------------------

/// Digit row: white caps with red numerals, plus the power button.
const DIGITS: [(&str, BbkKey, u8); 10] = [
    ("1", BbkKey::Key1, 0),
    ("2", BbkKey::Key2, 1),
    ("3", BbkKey::Key3, 2),
    ("4", BbkKey::Key4, 3),
    ("5", BbkKey::Key5, 4),
    ("6", BbkKey::Key6, 5),
    ("7", BbkKey::Key7, 6),
    ("8", BbkKey::Key8, 7),
    ("9", BbkKey::Key9, 8),
    ("0", BbkKey::Key0, 9),
];
const DIGIT_X: [i32; 10] = [183, 376, 566, 755, 942, 1130, 1318, 1505, 1693, 1881];
const DIGIT_Y: i32 = 1586;
const DIGIT_SIZE: (i32, i32) = (146, 78);

/// QWERTY row with its secondary maths functions.
const Q_ROW: [(BbkKey, u8, &str, &str); 10] = [
    (BbkKey::Q, 11, "Q", "Ac"),
    (BbkKey::W, 12, "W", "c"),
    (BbkKey::E, 13, "E", "+/-"),
    (BbkKey::R, 14, "R", "%"),
    (BbkKey::T, 15, "T", "·"),
    (BbkKey::Y, 16, "Y", "+"),
    (BbkKey::U, 17, "U", "−"),
    (BbkKey::I, 18, "I", "x"),
    (BbkKey::O, 19, "O", "÷"),
    (BbkKey::P, 20, "P", "="),
];
const Q_X: [i32; 10] = [183, 375, 566, 754, 941, 1126, 1312, 1498, 1685, 1872];
const Q_Y: i32 = 1715;
const Q_SIZE: (i32, i32) = (153, 114);

/// Home row with its scientific functions.
const A_ROW: [(BbkKey, u8, &str, &str, &str); 9] = [
    (BbkKey::A, 23, "A", "sin", ""),
    (BbkKey::S, 24, "S", "cos", ""),
    (BbkKey::D, 25, "D", "tan", ""),
    (BbkKey::F, 26, "F", "1/x", ""),
    (BbkKey::G, 27, "G", "log", ""),
    (BbkKey::H, 28, "H", "ln", ""),
    (BbkKey::J, 29, "J", "x", "y"),
    (BbkKey::K, 30, "K", "√", ""),
    (BbkKey::L, 31, "L", "π", ""),
];
const A_X: [i32; 9] = [281, 472, 662, 850, 1038, 1226, 1412, 1598, 1785];
const A_Y: i32 = 1854;
const A_SIZE: (i32, i32) = (153, 115);

/// Bottom letter row: Shift, Z..M, space, Caps and the pronunciation key.
const Z_ROW: [(BbkKey, u8, &str, &str); 11] = [
    (BbkKey::EcSw, 21, "Shift", ""),
    (BbkKey::Z, 35, "Z", "("),
    (BbkKey::X, 36, "X", ""),
    (BbkKey::C, 37, "C", ""),
    (BbkKey::V, 38, "V", "M+"),
    (BbkKey::B, 39, "B", "M-"),
    (BbkKey::N, 40, "N", "MC"),
    (BbkKey::M, 41, "M", "MR"),
    (BbkKey::Space, 34, "空格", "Exp"),
    (BbkKey::Ce, 32, "Caps", ""),
    (BbkKey::Spk, 22, "美音", ""),
];
const Z_X: [i32; 11] = [181, 377, 568, 757, 945, 1133, 1321, 1510, 1698, 1885, 2073];
const Z_Y: i32 = 1996;
const Z_SIZE: (i32, i32) = (157, 120);

/// Right-edge command keys on the QWERTY and home rows (字体 and 帮助). 美音
/// lives at the end of the bottom letter row, drawn by [`draw_bottom_row`].
const SIDE_KEYS: [(BbkKey, u8, &str, i32, i32); 2] = [
    (BbkKey::Dlg, 33, "字体", 2058, Q_Y),
    (BbkKey::Help, 55, "帮助", 1975, A_Y),
];
const SIDE_SIZE: (i32, i32) = (155, 115);

/// Flat capsule row: 目录, 删除, F1–F5, 输入法, 中英符.
const FLAT: [(BbkKey, u8, &str, i32); 9] = [
    (BbkKey::HomeMenu, 52, "目录", 359),
    (BbkKey::Del, 56, "删除", 555),
    (BbkKey::Dlg, 44, "F1", 749),
    (BbkKey::Dlg, 45, "F2", 942),
    (BbkKey::Dlg, 46, "F3", 1136),
    (BbkKey::Dlg, 47, "F4", 1330),
    (BbkKey::Dlg, 48, "F5", 1524),
    (BbkKey::Input, 54, "输入法", 1719),
    (BbkKey::Zy, 53, "中英符", 1914),
];
const FLAT_Y: i32 = 2149;
const FLAT_SIZE: (i32, i32) = (156, 78);

/// Esc, Enter and the two arrow clusters.
const ESC_CENTER: (i32, i32) = (795, 2435);
const ESC_SIZE: i32 = 154;
const ENTER_CENTER: (i32, i32) = (1111, 2362);
const ENTER_SIZE: (i32, i32) = (361, 142);

/// One navigation key: legend, matrix position, centre and arrow direction.
type NavKey = (BbkKey, u8, i32, i32, (i32, i32));

/// Primary arrow cluster: up/left/down/right.
const ARROWS: [NavKey; 4] = [
    (BbkKey::Up, 51, 1650, 2310, (0, -1)),
    (BbkKey::Left, 57, 1474, 2482, (-1, 0)),
    (BbkKey::Down, 58, 1650, 2482, (0, 1)),
    (BbkKey::Right, 59, 1828, 2482, (1, 0)),
];

/// Secondary page-up / page-down pair to the right.
const PAGE_KEYS: [NavKey; 2] = [
    (BbkKey::PgUp, 42, 1940, 2310, (0, -1)),
    (BbkKey::PgDn, 43, 2054, 2475, (0, 1)),
];

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Sample a multi-stop vertical colour ramp at position `t` in `0.0..=1.0`.
fn ramp(stops: &[(f32, u32)], t: f32) -> u32 {
    if t <= stops[0].0 {
        return stops[0].1;
    }
    for pair in stops.windows(2) {
        let (t0, c0) = pair[0];
        let (t1, c1) = pair[1];
        if t <= t1 {
            let k = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
            let weight = (k * 255.0).round() as u32;
            return mix(c0, c1, 255 - weight, weight);
        }
    }
    stops[stops.len() - 1].1
}

fn inset(rect: Rect, d: usize) -> Rect {
    Rect {
        x: rect.x + d,
        y: rect.y + d,
        width: rect.width.saturating_sub(d * 2),
        height: rect.height.saturating_sub(d * 2),
    }
}

// ---------------------------------------------------------------------------
// Shell
// ---------------------------------------------------------------------------

/// Draw the whole 7980 device. Returns the clickable key regions.
pub(super) fn draw(canvas: &mut Canvas, screen: Rect) -> Vec<KeyRegion> {
    draw_body(canvas);
    draw_lid(canvas, screen);
    draw_logo(canvas);
    draw_deck(canvas);
    draw_panel(canvas);
    draw_hinge(canvas);

    let mut keys = Vec::new();
    draw_digit_row(canvas, &mut keys);
    draw_qwerty_row(canvas, &mut keys);
    draw_home_row(canvas, &mut keys);
    draw_bottom_row(canvas, &mut keys);
    draw_side_keys(canvas, &mut keys);
    draw_qwerty_small_legends(canvas);
    draw_home_small_legends(canvas);
    draw_flat_row(canvas, &mut keys);
    draw_speaker_deck(canvas);
    draw_esc_and_enter(canvas, &mut keys);
    draw_navigation(canvas, &mut keys);
    draw_bottom_edge(canvas);
    keys
}

fn draw_body(canvas: &mut Canvas) {
    // Lid shell with a raised rim and a shallow moulded groove.
    canvas.rounded_corners_paint(LID_BODY, LID_RADII, |row| {
        ramp(&LID_STOPS, row as f32 / (LID_BODY.height - 1) as f32)
    });
    canvas.rounded_corners_ring(LID_BODY, LID_RADII, 3, LID_EDGE);
    canvas.rounded_corners_ring(inset(LID_BODY, 3), [97, 97, 43, 43], 2, 0x00F0_F0F2);
    // The raised rim casts a soft shadow on the lid.
    let w = LID_BODY.width as i32;
    for y in 0..1080 {
        let reach = if y < 100 { w / 2 } else { 44 };
        for x in 0..reach {
            let d = x.min(y).min(super::bbk7xx::inset(x, y, 100));
            if !(5..=42).contains(&d) {
                continue;
            }
            let ink = super::bbk7xx::tone(
                d as usize,
                &[
                    (5, 0x00D7_D6D6),
                    (19, WHITE),
                    (26, 0x00AA_A8A7),
                    (40, 0x00DF_DFE2),
                    (42, 0x00DE_DDE1),
                ],
            );
            for offset in [x, w - 1 - x] {
                canvas.blend(
                    LID_BODY.x as i32 + offset,
                    LID_BODY.y as i32 + y,
                    ink,
                    ((1080 - y) * 4).min(255) as u32,
                );
            }
        }
    }

    // Lower shell that carries the deck and panel.
    canvas.rounded_corners_vgrad(LOWER_BODY, LOWER_RADII, 0x00DA_DADE, 0x00CF_CFD3);
    canvas.rounded_corners_ring(LOWER_BODY, LOWER_RADII, 3, LID_EDGE);
    canvas.rounded_corners_ring(inset(LOWER_BODY, 4), [44, 44, 96, 96], 2, 0x00F0_F0F2);

    draw_latch(canvas);
}

/// Moulded latch clip straddling the top edge of the lid.
fn draw_latch(canvas: &mut Canvas) {
    canvas.rounded_vgrad(rect(1019, 0, 201, 27), 8, WHITE, 0x00DF_DFE0);
    canvas.rounded_vgrad(rect(1047, 37, 144, 56), 6, 0x0047_4544, 0x00C1_C0C3);
    canvas.rounded_vgrad(rect(1052, 37, 134, 33), 5, WHITE, 0x0095_9493);
    canvas.rounded_vgrad(rect(1054, 49, 130, 17), 5, WHITE, 0x00CE_CECF);
    canvas.rounded_vgrad(rect(1054, 67, 130, 20), 4, 0x007C_7A76, 0x002F_302D);
}

/// Silver lid, the recessed LCD frame, the glass and the lid speakers.
fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    let _ = screen;
    // Soft recessed groove around the glass and a bright lip beneath it.
    let lip = Rect {
        x: BEZEL_RECT.x - 9,
        y: BEZEL_RECT.y - 9,
        width: BEZEL_RECT.width + 18,
        height: BEZEL_RECT.height + 18,
    };
    canvas.rounded(lip, 16, 0x00F0_F0F2);
    canvas.rounded_vgrad(rect(299, 185, 1636, 27), 5, 0x00D7_D7DA, 0x0074_7374);
    canvas.rounded_ring(lip, 16, 2, 0x00A4_A4A6);
    canvas.rounded(
        Rect {
            x: BEZEL_RECT.x - 1,
            y: BEZEL_RECT.y + BEZEL_RECT.height + 1,
            width: BEZEL_RECT.width + 2,
            height: 18,
        },
        6,
        0x00F8_F8FA,
    );

    // Glass: dark green with a soft inner shadow from the top and left.
    let height = BEZEL_RECT.height;
    canvas.rounded_paint(BEZEL_RECT, 8, |row| {
        ramp(&GLASS_STOPS, row as f32 / (height - 1) as f32)
    });
    let w = BEZEL_RECT.width as i32;
    let h = BEZEL_RECT.height as i32;
    for y in 0..h {
        for x in 0..w {
            let top = ((34 - y).max(0) as f32 / 34.0).powf(1.4) * 0.86;
            let left = ((18 - x).max(0) as f32 / 18.0).powf(1.2) * 0.62;
            let right = ((12 - (w - 1 - x)).max(0) as f32 / 12.0).powf(1.2) * 0.5;
            let bottom = ((6 - (h - 1 - y)).max(0) as f32 / 6.0) * 0.55;
            let shade = top.max(left).max(right).max(bottom);
            if shade > 0.01 {
                canvas.blend(
                    BEZEL_RECT.x as i32 + x,
                    BEZEL_RECT.y as i32 + y,
                    GLASS_SHADOW,
                    (shade * 230.0) as u32,
                );
            }
        }
    }
    canvas.rounded_ring(BEZEL_RECT, 8, 4, GLASS_RIM);

    draw_speaker_column(canvas, SPEAKER_LEFT);
    draw_speaker_column(canvas, SPEAKER_RIGHT);
}

/// A vertical speaker grille of fine horizontal slats on the lid.
fn draw_speaker_column(canvas: &mut Canvas, area: Rect) {
    canvas.rounded(area, 14, SPEAKER_FACE);
    canvas.rounded_ring(area, 14, 3, SPEAKER_EDGE);
    // Bright vertical edges catch the light.
    canvas.fill(
        Rect {
            x: area.x + 4,
            y: area.y + 8,
            width: 2,
            height: area.height - 16,
        },
        0x00FF_FFFF,
    );
    canvas.fill(
        Rect {
            x: area.x + area.width - 6,
            y: area.y + 8,
            width: 2,
            height: area.height - 16,
        },
        0x00FF_FFFF,
    );
    // The slat spacing increases gradually towards the hinge.
    for row in 0..67 {
        let r = row as f32;
        let pitch = if row < 10 {
            12.5 * r
        } else {
            125. + 13.4 * (r - 10.)
        };
        let y = area.y + 6 + pitch.round() as usize;
        for (offset, h, ink) in [
            (0, 2, SPEAKER_SLOT),
            (2, 3, SPEAKER_SHADOW),
            (5, 6, SPEAKER_LIGHT),
        ] {
            canvas.fill(rect(area.x + 6, y + offset, area.width - 12, h), ink);
        }
    }
}

fn draw_logo(canvas: &mut Canvas) {
    brand_with_width(canvas, 971, 1121, 68, 310, WHITE);
    brand_with_width(canvas, 971, 1117, 68, 310, LOGO_INK);
}

fn draw_hinge(canvas: &mut Canvas) {
    canvas.fill(rect(380, 1234, 1475, 7), 0x0009_0A0C);
    // Silver end caps: bullet-shaped, rounded on the outer end only.
    for (cap, radii) in [
        (HINGE_CAP_LEFT, [66, 22, 22, 66]),
        (HINGE_CAP_RIGHT, [22, 66, 66, 22]),
    ] {
        canvas.rounded_corners_paint(cap, radii, |row| {
            ramp(&HINGE_CAP_STOPS, row as f32 / (cap.height - 1) as f32)
        });
        canvas.rounded_corners_ring(cap, radii, 3, HINGE_CAP_EDGE);
    }
    // Blue barrel: a cylinder with a bright band across its upper half.
    let radius = 8;
    canvas.rounded_paint(HINGE, radius, |row| {
        ramp(&BARREL_STOPS, row as f32 / (HINGE.height - 1) as f32)
    });
    canvas.rounded_ring(HINGE, radius, 3, 0x0010_1C2A);
    // Dark seams where the barrel meets each cap.
    for x in [HINGE.x + 1, HINGE.x + HINGE.width - 5] {
        canvas.fill(
            Rect {
                x,
                y: HINGE.y + 4,
                width: 4,
                height: HINGE.height - 8,
            },
            0x000B_1724,
        );
    }
}

fn draw_deck(canvas: &mut Canvas) {
    canvas.rounded_corners_paint(DECK, [44, 44, 0, 0], |row| {
        ramp(&DECK_STOPS, row as f32 / (DECK.height - 1) as f32)
    });
    // The blue deck reflects less light along its centreline.
    for y in 1525..2076 {
        for x in 49i32..2190 {
            let falloff = (1100 - (x - 1119).abs()).max(0) as u32;
            canvas.blend(x, y, 0x003A_6192, falloff / 17);
        }
    }
    canvas.rounded_corners_ring(DECK, [44, 44, 0, 0], 4, DECK_EDGE);
    // Recessed horizontal seam between the top strip and the key field.
    let seam_top = 1481usize;
    let seam_height = 46usize;
    for offset in 0..seam_height {
        let color = ramp(&SEAM_STOPS, offset as f32 / (seam_height - 1) as f32);
        canvas.fill(
            Rect {
                x: DECK.x + 8,
                y: seam_top + offset,
                width: DECK.width - 16,
                height: 1,
            },
            color,
        );
    }
}

fn draw_panel(canvas: &mut Canvas) {
    canvas.rounded_corners_paint(PANEL, [0, 0, 76, 76], |row| {
        ramp(&PANEL_STOPS, row as f32 / (PANEL.height - 1) as f32)
    });
    // Dark groove where the blue deck meets the grey panel.
    canvas.fill(
        Rect {
            x: PANEL.x + 8,
            y: PANEL.y - 5,
            width: PANEL.width - 16,
            height: 4,
        },
        0x0024_3D5C,
    );
    canvas.fill(
        Rect {
            x: PANEL.x + 8,
            y: PANEL.y - 1,
            width: PANEL.width - 16,
            height: 2,
        },
        0x00E4_E4E8,
    );
}

/// Moulded bottom tab and the dark battery-door slot above it.
fn draw_bottom_edge(canvas: &mut Canvas) {
    // Recessed latch: silver frame, dark slot and the grey slider bar.
    let frame = Rect {
        x: 1012,
        y: 2544,
        width: 216,
        height: 92,
    };
    canvas.rounded(frame, 30, 0x00B4_B5B9);
    canvas.rounded_vgrad(inset(frame, 3), 27, 0x00F2_F3F5, 0x00C6_C7CB);
    let slot = Rect {
        x: 1040,
        y: 2560,
        width: 162,
        height: 62,
    };
    canvas.rounded(slot, 16, 0x0007_0808);
    let bar = Rect {
        x: 1048,
        y: 2572,
        width: 146,
        height: 38,
    };
    canvas.rounded_vgrad(bar, 8, 0x00A6_A6A8, 0x0066_6668);
    canvas.rounded(
        Rect {
            x: 1056,
            y: 2576,
            width: 130,
            height: 6,
        },
        3,
        0x00CA_CACC,
    );

    // Moulded tab protruding from the bottom edge.
    let tab = Rect {
        x: 944,
        y: 2646,
        width: 350,
        height: 32,
    };
    canvas.rounded(tab, 28, 0x00D8_D8DC);
    canvas.rounded_ring(tab, 28, 3, 0x00A2_A3A7);
}

// ---------------------------------------------------------------------------
// Keys
// ---------------------------------------------------------------------------

/// The elliptical face sits above a deep black lower skirt.
fn black_key(canvas: &mut Canvas, cx: i32, cy: i32, width: i32, height: i32) {
    let rx = width / 2;
    let ry = height / 2;
    canvas.ellipse(cx, cy - 3, rx + 2, ry + 2, 0x00B1_C7DC);
    canvas.ellipse_alpha(cx, cy + 5, rx + 2, ry + 1, KEY_SHADOW, 125);
    canvas.ellipse(cx, cy, rx, ry, 0x0004_0405);
    canvas.ellipse_vgrad(cx, cy - 5, rx - 4, ry - 7, 0x0043_4142, 0x0007_0708);
    canvas.ellipse_paint(cx, cy - 7, rx - 7, ry - 10, |_, v| {
        ramp(&BLACK_KEY_STOPS, 0.5 + v as f32 / (height - 20) as f32)
    });
}

/// White digit key: rounded capsule with a dark rim and a soft grey gradient.
fn white_key(canvas: &mut Canvas, cx: i32, cy: i32, width: i32, height: i32) {
    let left = cx - width / 2;
    let top = cy - height / 2;
    let radius = (height / 2 - 1) as usize;
    canvas.ellipse_alpha(cx, cy + 5, width / 2 + 1, height / 2 - 1, KEY_SHADOW, 130);
    canvas.rounded(
        Rect {
            x: left as usize,
            y: top as usize,
            width: width as usize,
            height: height as usize,
        },
        radius,
        WHITE_KEY_EDGE,
    );
    canvas.rounded(
        Rect {
            x: (left + 4) as usize,
            y: (top + 4) as usize,
            width: (width - 8) as usize,
            height: (height - 8) as usize,
        },
        radius - 4,
        0x00FC_FDFF,
    );
    let span = (height - 11).max(1) as f32;
    canvas.rounded_paint(
        Rect {
            x: (left + 5) as usize,
            y: (top + 5) as usize,
            width: (width - 10) as usize,
            height: (height - 10) as usize,
        },
        radius - 5,
        |row| ramp(&WHITE_KEY_STOPS, row as f32 / span),
    );
}

/// Oval cap with a big letter, a small suffix tucked under its right shoulder
/// and an optional superscript, sized for the high-resolution 7980 space.
#[allow(clippy::too_many_arguments)]
fn letter_key(
    canvas: &mut Canvas,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
    ink: u32,
    text: KeyText<'_>,
) {
    let KeyText {
        glyph: letter,
        suffix,
        superscript,
    } = text;
    black_key(canvas, center_x, center_y, width, height);
    let width = match letter {
        "I" => 27,
        "M" | "W" => 57,
        "J" => 37,
        _ => 44,
    };
    let x = center_x - if matches!(letter, "X" | "C") { 26 } else { 29 };
    let stretch = (width - 7) as f32 / Canvas::text_width(letter, SZ_LETTER_7980) as f32;
    for (dy, color) in [(4, 0x0008_0708), (0, ink)] {
        canvas.text_centered_bold_stretched(
            letter,
            x - 6,
            center_y - 12 + dy,
            SZ_LETTER_7980,
            color,
            0.22,
            stretch,
            8,
            5,
        );
    }
    let x = center_x + 24;
    let y = center_y + 9;
    match suffix {
        "" => {}
        "·" => canvas.ellipse(x, y - 6, 7, 7, ink),
        "√" => canvas.poly(
            &[
                (x - 21, y + 5),
                (x - 12, y + 4),
                (x - 6, y + 11),
                (x + 1, y - 12),
                (x + 18, y - 12),
                (x + 18, y - 7),
                (x + 5, y - 7),
                (x - 5, y + 19),
                (x - 16, y + 8),
                (x - 21, y + 10),
            ],
            ink,
        ),
        "÷" => {
            canvas.ellipse(x, y - 16, 5, 5, ink);
            canvas.ellipse(x, y + 9, 5, 5, ink);
            canvas.fill(rect((x - 14) as usize, (y - 7) as usize, 28, 7), ink);
        }
        _ => {
            let w = match suffix {
                "c" | "x" => 21,
                "(" => 15,
                "Ac" | "In" | "ln" => 42,
                "=" | "%" | "−" | "+" | "π" => 30,
                "+/-" => 44,
                _ => 50,
            };
            let size = if matches!(suffix, "x" | "π" | "(") {
                40
            } else {
                SZ_SUB_7980
            };
            let sx = if superscript.is_empty() { x } else { x - 8 };
            canvas.text_centered_bold_stretched(
                suffix,
                sx - 3,
                y,
                size,
                ink,
                0.18,
                (w - 2) as f32 / Canvas::text_width(suffix, size) as f32,
                3,
                3,
            );
            if !superscript.is_empty() {
                canvas.text_centered_bold_stretched(
                    superscript,
                    x + 11,
                    y - 14,
                    SZ_SUP_7980,
                    ink,
                    0.2,
                    1.1,
                    2,
                    2,
                );
            }
        }
    }
}

fn draw_digit_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = DIGIT_SIZE;
    for (index, (digit, key, code)) in DIGITS.iter().enumerate() {
        let x = DIGIT_X[index];
        white_key(canvas, x, DIGIT_Y, width, height);
        // The 8 and 9 keys print a small dark symbol beside the red numeral.
        let (numeral_x, suffix) = match *digit {
            "8" => (x - 10, Some("?")),
            "9" => (x - 10, Some("*")),
            _ => (x, None),
        };
        let scale = if *digit == "1" { 1.12 } else { 1.46 };
        for (weight, color) in [(10, WHITE), (6, RED)] {
            canvas.text_centered_bold_stretched(
                digit,
                numeral_x - 6,
                DIGIT_Y - 4,
                SZ_NUM,
                color,
                0.,
                scale,
                weight,
                weight / 2,
            );
        }
        if let Some(symbol) = suffix {
            canvas.text_centered_bold(
                symbol,
                x + 35,
                if symbol == "*" {
                    DIGIT_Y + 6
                } else {
                    DIGIT_Y - 4
                },
                42,
                LABEL,
                3,
                2,
            );
        }
        add_key_code(keys, *key, *code, x, DIGIT_Y, width, height);
    }
    draw_power(canvas, keys);
}

/// Round white power button with a red power symbol, plus the magnifier icon
/// printed on the deck between the power key and 字体.
fn draw_power(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (x, y) = (2067, 1585);
    let (rx, ry) = (55, 50);
    canvas.ellipse_alpha(x, y + 4, rx + 2, ry, KEY_SHADOW, 120);
    canvas.ellipse(x, y, rx, ry, 0x0014_161A);
    canvas.ellipse(x, y, rx - 2, ry - 2, 0x00F2_F3F5);
    canvas.ellipse_vgrad(x, y, rx - 5, ry - 5, 0x00F0_F0F2, 0x00D2_D2D5);

    let ring = 24;
    canvas.ellipse_ring(x, y + 3, ring, ring, 8, RED);
    canvas.fill(
        rect((x - 9) as usize, (y - 24) as usize, 18, 17),
        0x00E8_E8E8,
    );
    canvas.fill(
        Rect {
            x: (x - 4) as usize,
            y: (y - ring - 4) as usize,
            width: 8,
            height: 24,
        },
        RED,
    );
    add_key_code(keys, BbkKey::OnOff, 10, x, y, rx * 2, ry * 2);

    // Magnifier icon on the deck.
    let (mx, my) = (1990, 1627);
    canvas.ellipse_ring(mx, my, 15, 15, 4, WHITE);
    canvas.line(mx + 12, my + 12, mx + 24, my + 24, 3, WHITE);
}

fn draw_qwerty_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = Q_SIZE;
    for (index, (key, code, letter, suffix)) in Q_ROW.iter().enumerate() {
        let x = Q_X[index];
        letter_key(
            canvas,
            x,
            Q_Y,
            width,
            height,
            WHITE,
            KeyText {
                glyph: letter,
                suffix,
                superscript: "",
            },
        );
        add_key_code(keys, *key, *code, x, Q_Y, width, height);
    }
}

/// Small maths legends printed on the deck between the QWERTY and home rows.
fn draw_qwerty_small_legends(canvas: &mut Canvas) {
    for (word, sup, x) in [
        ("sin", "-1", 280),
        ("cos", "-1", 471),
        ("tan", "-1", 660),
        ("hyp", "", 849),
        ("10", "x", 1039),
        ("e", "x", 1226),
        ("X", "2", 1593),
        ("X!", "", 1781),
    ] {
        for dx in 0..3 {
            superscript_label(canvas, word, sup, 34, 24, WHITE, x + dx, 1786);
        }
    }
    canvas.text_centered("x", 1388, 1769, 24, WHITE);
    canvas.poly(
        &[
            (1393, 1775),
            (1399, 1773),
            (1405, 1781),
            (1411, 1760),
            (1438, 1760),
            (1438, 1764),
            (1415, 1764),
            (1406, 1789),
            (1397, 1778),
            (1393, 1779),
        ],
        WHITE,
    );
    canvas.text_centered_bold("Y", 1424, 1777, 24, WHITE, 2, 2);
}

fn draw_home_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = A_SIZE;
    for (index, (key, code, letter, suffix, superscript)) in A_ROW.iter().enumerate() {
        let x = A_X[index];
        letter_key(
            canvas,
            x,
            A_Y,
            width,
            height,
            WHITE,
            KeyText {
                glyph: letter,
                suffix,
                superscript,
            },
        );
        add_key_code(keys, *key, *code, x, A_Y, width, height);
    }
}

/// Small punctuation and tone marks printed on the deck between the home and
/// bottom letter rows.
fn draw_home_small_legends(canvas: &mut Canvas) {
    for (mark, x, y) in [(")", 376, 1913), (",", 566, 1922), ("/", 1132, 1912)] {
        canvas.text_centered(mark, x, y, SZ_SMALL + 8, WHITE);
    }
    canvas.ellipse(754, 1919, 4, 4, WHITE);
    canvas.rounded(
        Rect {
            x: 927,
            y: 1910,
            width: 32,
            height: 4,
        },
        2,
        WHITE,
    );
    canvas.ellipse_ring(1678, 1912, 10, 10, 4, WHITE);
    for x in [1693, 1707, 1717] {
        canvas.line(x, 1912, x + 3, 1902, 2, WHITE);
    }
    canvas.text_centered("调音", 2079, 1912, SZ_SMALL, WHITE);
}

fn draw_bottom_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = Z_SIZE;
    for (index, (key, code, label, suffix)) in Z_ROW.iter().enumerate() {
        let x = Z_X[index];
        let single_letter = label.chars().count() == 1
            && label
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic());
        if single_letter {
            letter_key(
                canvas,
                x,
                Z_Y,
                width,
                height,
                WHITE,
                KeyText {
                    glyph: label,
                    suffix,
                    superscript: "",
                },
            );
        } else if *key == BbkKey::Space {
            // 空格 stacked over Exp in white.
            black_key(canvas, x, Z_Y, width, height);
            canvas.text_centered_bold_stretched(
                "空格",
                x - 4,
                Z_Y - 24,
                SZ_SPACE_CN,
                WHITE,
                0.10,
                1.0,
                3,
                2,
            );
            canvas.text_centered_bold_stretched(
                "Exp",
                x - 4,
                Z_Y + 14,
                SZ_SPACE_EN,
                WHITE,
                0.10,
                1.0,
                3,
                2,
            );
        } else if *key == BbkKey::Spk {
            black_key(canvas, x, Z_Y, width, height);
            canvas.text_centered_bold_stretched(label, x, Z_Y - 7, SZ_MEIYIN, RED, 0.10, 1.0, 3, 2);
        } else {
            // The command keys print their legend in white on the black cap.
            black_key(canvas, x, Z_Y, width, height);
            let size = if *key == BbkKey::Ce {
                SZ_CAPS
            } else {
                SZ_SHIFT
            };
            canvas.text_centered_bold_stretched(label, x, Z_Y - 6, size, WHITE, 0.12, 1.0, 3, 2);
        }
        add_key_code(keys, *key, *code, x, Z_Y, width, height);
    }
}

/// 字体 / 帮助 along the right edge of the QWERTY and home rows.
fn draw_side_keys(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = SIDE_SIZE;
    for (key, code, label, x, y) in SIDE_KEYS {
        black_key(canvas, x, y, width, height);
        canvas.text_centered_bold_stretched(label, x, y - 9, SZ_FIELD, WHITE, 0.06, 1.0, 3, 2);
        add_key_code(keys, key, code, x, y, width, height);
    }
}

fn draw_flat_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (key, code, label, x) in FLAT {
        let (width, height) = FLAT_SIZE;
        let left = x - width / 2;
        let top = FLAT_Y - height / 2;
        let radius = (height / 2 - 1) as usize;
        canvas.ellipse_alpha(x, FLAT_Y + 4, width / 2, height / 2 - 2, KEY_SHADOW, 90);
        canvas.rounded(
            Rect {
                x: left.max(0) as usize,
                y: top.max(0) as usize,
                width: width as usize,
                height: height as usize,
            },
            radius,
            GREY_KEY_EDGE,
        );
        canvas.rounded(
            Rect {
                x: (left + 3).max(0) as usize,
                y: (top + 3).max(0) as usize,
                width: (width - 6) as usize,
                height: (height - 6) as usize,
            },
            radius - 3,
            0x00F4_F4F2,
        );
        let span = (height - 9).max(1) as f32;
        canvas.rounded_paint(
            Rect {
                x: (left + 4).max(0) as usize,
                y: (top + 4).max(0) as usize,
                width: (width - 8) as usize,
                height: (height - 8) as usize,
            },
            radius - 4,
            |row| ramp(&GREY_KEY_STOPS, row as f32 / span),
        );
        let is_fkey = label.starts_with('F');
        for (d, shade) in [
            (0, 0x0035_302E),
            (3, WHITE),
            (6, 0x006D_6763),
            (9, 0x00DF_DDDC),
        ] {
            canvas.rounded_ring(
                rect(
                    (left + d) as usize,
                    (top + d) as usize,
                    (width - 2 * d) as usize,
                    (height - 2 * d) as usize,
                ),
                (height / 2 - d) as usize,
                3,
                shade,
            );
        }
        if is_fkey {
            canvas.text_centered_bold_stretched(
                label,
                x - 3,
                FLAT_Y + 2,
                54,
                RED,
                0.24,
                1.04,
                4,
                2,
            );
        } else {
            canvas.text_centered_bold_stretched(label, x, FLAT_Y + 2, 41, LABEL, 0., 1., 2, 1);
        }
        add_key_code(keys, key, code, x, FLAT_Y, width, height);
    }

    // RESET pinhole and its legend at the left end.
    canvas.text_centered_sheared("RESET", 168, 2205, SZ_RESET, 0x0077_7678, 0.20);
    canvas.text_centered_sheared("RESET", 171, 2208, SZ_RESET, WHITE, 0.20);
    canvas.ellipse(171, 2144, 16, 16, 0x0090_9195);
    canvas.ellipse(171, 2144, 12, 12, 0x0018_181A);
}

/// Bottom-left speaker perforations on the panel.
fn draw_speaker_deck(canvas: &mut Canvas) {
    for (y, x0) in SPEAKER_DECK_ROWS {
        for column in 0..6 {
            let x = x0 + column * 50;
            canvas.ellipse_rotated(x, y + 1, 18, 11, -0.87, WHITE);
            canvas.ellipse_rotated(x, y, 16, 9, -0.87, 0x0009_0809);
        }
    }
}

fn draw_esc_and_enter(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    round_button(
        canvas,
        ESC_CENTER.0,
        ESC_CENTER.1,
        ESC_SIZE / 2,
        "Esc",
        SZ_NAV,
    );
    add_key_code(
        keys,
        BbkKey::Exit,
        49,
        ESC_CENTER.0,
        ESC_CENTER.1,
        ESC_SIZE,
        ESC_SIZE,
    );

    // Wide Enter capsule.
    let (cx, cy) = ENTER_CENTER;
    let (w, h) = ENTER_SIZE;
    let left = cx - w / 2;
    let top = cy - h / 2;
    let radius = (h / 2 - 1) as usize;
    canvas.rounded_vgrad(
        rect(
            (left - 21) as usize,
            (top - 21) as usize,
            (w + 42) as usize,
            (h + 42) as usize,
        ),
        90,
        WHITE,
        0x00B2_B0B1,
    );
    canvas.rounded_vgrad(
        rect(
            (left - 14) as usize,
            (top - 14) as usize,
            (w + 28) as usize,
            (h + 28) as usize,
        ),
        84,
        0x00E4_E4E7,
        0x00DD_DDE1,
    );
    canvas.rounded(
        Rect {
            x: (left - 1).max(0) as usize,
            y: (top - 1).max(0) as usize,
            width: (w + 2) as usize,
            height: (h + 2) as usize,
        },
        radius + 1,
        0x0010_1214,
    );
    canvas.rounded(
        Rect {
            x: left.max(0) as usize,
            y: top.max(0) as usize,
            width: w as usize,
            height: h as usize,
        },
        radius,
        0x00F0_F1F3,
    );
    let span = (h - 11).max(1) as f32;
    canvas.rounded_paint(
        Rect {
            x: (left + 5).max(0) as usize,
            y: (top + 5).max(0) as usize,
            width: (w - 10) as usize,
            height: (h - 10) as usize,
        },
        radius - 5,
        |row| {
            let t = row as f32 / span;
            mix(
                0x00D8_D8DA,
                0x00BE_BEC0,
                255 - (t * 255.0) as u32,
                (t * 255.0) as u32,
            )
        },
    );
    for (d, ink) in [(0, 0x001B_1614), (4, WHITE), (7, 0x0064_615F), (9, WHITE)] {
        canvas.rounded_ring(
            rect(
                (left + d) as usize,
                (top + d) as usize,
                (w - 2 * d) as usize,
                (h - 2 * d) as usize,
            ),
            radius - d as usize,
            3,
            ink,
        );
    }
    canvas.text_centered_bold_stretched("Enter", cx, cy, SZ_NAV + 2, 0x0054_565A, 0.12, 1.0, 3, 2);
    add_key_code(keys, BbkKey::Enter, 50, cx, cy, w, h);
}

fn metal_button(c: &mut Canvas, x: i32, y: i32, r: i32) {
    c.ellipse_alpha(x, y + 6, r + 10, r + 10, 0x005B_5653, 76);
    c.ellipse_vgrad(x, y, r + 8, r + 8, WHITE, 0x009A_9999);
    c.ellipse(x, y, r + 2, r + 2, 0x0026_2221);
    c.ellipse_vgrad(x, y - 1, r - 1, r - 1, WHITE, 0x0059_5453);
    c.ellipse(x, y - 2, r - 5, r - 5, 0x0039_3431);
    c.ellipse_vgrad(x, y - 3, r - 7, r - 7, 0x00D7_D6D7, 0x00CD_CCCD);
    c.ellipse_ring(x, y - 3, r - 8, r - 8, 2, WHITE);
}

/// Domed round key with a printed legend.
fn round_button(canvas: &mut Canvas, x: i32, y: i32, r: i32, label: &str, size: u8) {
    metal_button(canvas, x, y, r);
    canvas.text_centered_bold_stretched(label, x, y, size, 0x0044_464A, 0.08, 1.0, 3, 2);
}

/// The primary four-way cluster and the secondary page pair.
fn draw_navigation(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (key, code, x, y, direction) in ARROWS {
        nav_key(canvas, x, y, direction, false);
        add_key_code(keys, key, code, x, y, 130, 130);
    }
    for (key, code, x, y, direction) in PAGE_KEYS {
        nav_key(canvas, x, y, direction, true);
        add_key_code(keys, key, code, x, y, 130, 130);
    }
}

/// Round navigation key. The four primary arrows carry a stem, the page pair
/// prints a bare chevron.
fn nav_key(canvas: &mut Canvas, x: i32, y: i32, direction: (i32, i32), chevron: bool) {
    let r = 63;
    metal_button(canvas, x, y, r);
    let ink = 0x0040_4246;
    let (dx, dy) = direction;
    let (px, py) = (-dy, dx);
    if chevron {
        let arm = 20;
        let back = 39;
        let tip = (x + dx * 20, y + dy * 20);
        let a = (tip.0 - dx * back + px * arm, tip.1 - dy * back + py * arm);
        let b = (tip.0 - dx * back - px * arm, tip.1 - dy * back - py * arm);
        canvas.line(a.0, a.1, tip.0, tip.1, 4, ink);
        canvas.line(b.0, b.1, tip.0, tip.1, 4, ink);
    } else {
        // Arrow head plus a solid stem.
        canvas.triangle(x + dx * 9, y + dy * 9, 19, direction, ink);
        let tail = 26;
        let head = 4;
        let x0 = x - dx * tail;
        let y0 = y - dy * tail;
        let x1 = x + dx * head;
        let y1 = y + dy * head;
        let hw = 5;
        canvas.poly(
            &[
                (x0 + px * hw, y0 + py * hw),
                (x1 + px * hw, y1 + py * hw),
                (x1 - px * hw, y1 - py * hw),
                (x0 - px * hw, y0 - py * hw),
            ],
            ink,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every drawn key must carry its 7980 matrix code and a non-empty
    /// clickable region.
    #[test]
    fn every_key_carries_a_matrix_code() {
        let mut canvas = Canvas::new(2238, 2683, 0x00EF_F1F4);
        let keys = draw(
            &mut canvas,
            Rect {
                x: 310,
                y: 203,
                width: 1614,
                height: 853,
            },
        );
        assert!(!keys.is_empty());
        for region in &keys {
            assert!(
                region.code < 64,
                "matrix code {} is out of the 8x8 range",
                region.code
            );
            assert!(region.rect.width > 0 && region.rect.height > 0);
        }
        // The firmware table assigns positions 0..=59 to the 60 physical keys;
        // 60..=63 are unconnected and must not be drawn.
        for code in 0..60u8 {
            assert!(
                keys.iter().any(|region| region.code == code),
                "matrix position {code} is not drawn"
            );
        }
        assert_eq!(keys.len(), 60, "the 7980 must expose exactly 60 contacts");
    }

    /// The command keys on the right edge must use the glyphs the font set
    /// was extended with.
    #[test]
    fn side_key_legends_have_glyphs() {
        for (_, _, label, _, _) in SIDE_KEYS {
            for ch in label.chars() {
                assert!(
                    super::super::font::glyph(ch, SZ_FIELD).is_some()
                        || super::super::glyph_scaled(ch, SZ_FIELD).is_some(),
                    "no glyph for {ch} at size {SZ_FIELD}"
                );
            }
        }
    }
    #[test]
    fn printed_keys_select_independent_matrix_contacts() {
        use crate::DeviceSkin;
        use bbkemu_core::model::MODEL_7980;
        let skin = DeviceSkin::code(&MODEL_7980, 4).unwrap();
        for (x, y, code) in [
            (1505, 1614, 7),
            (1693, 1614, 8),
            (2068, 1619, 10),
            (756, 1996, 37),
            (1698, 1996, 34),
            (2058, 1715, 33),
            (1975, 1854, 55),
            (2073, 1996, 22),
            (1940, 2310, 42),
            (2054, 2475, 43),
        ] {
            assert_eq!(
                skin.hit_test_code(skin.scale_x(x), skin.scale_y(y)),
                Some(code)
            );
        }
        let mut contacts = std::collections::HashSet::new();
        let mut idle = Vec::new();
        let mut pressed = Vec::new();
        skin.render_preview(None, &mut idle);
        for k in &skin.keys {
            let x = skin.scale_x(k.rect.x + k.rect.width / 2);
            let y = skin.scale_y(k.rect.y + k.rect.height / 2);
            let code = skin.hit_test_code(x, y).unwrap();
            assert_eq!(code, k.code);
            assert!(contacts.insert(code));
            skin.render_preview(Some(code), &mut pressed);
            let start = (y - 4) * skin.width() + x - 4;
            assert_ne!(
                &idle[start..start + 8],
                &pressed[start..start + 8],
                "no highlight for {code}"
            );
        }
        assert_eq!(contacts.len(), 60);
    }
}
