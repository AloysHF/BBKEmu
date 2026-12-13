//! Code-drawn BBK 7980 shell.
//!
//! Coordinates are expressed in the 1088x1445 source space of `res/7980.png`
//! and were measured from it. The 7980 is a taller, slimmer clamshell than the
//! A-series: a silver lid holding a 240x120 four-shade panel, a pale hinge
//! barrel, a blue keyboard deck and a grey control area with a round Esc, a
//! wide Enter and two arrow clusters.
//!
//! Unlike the A-series — whose keys are a `BbkKey` discriminant — the 7980
//! keyboard is a 64-contact matrix read over I/O ports 0/1. Each key therefore
//! registers a `code` (the matrix position, 0..=63) via [`add_key_code`]; the
//! `BbkKey` slot only carries the closest semantic match so `hit_test` still
//! returns something meaningful.

use bbkemu_core::input::BbkKey;

use super::{
    add_key_code, cap, letter_cap, shade_color, tint, Canvas, CapStyle, KeyRegion, KeyText, Rect,
};

/// Stable id shared with `bbkemu_core::model`.
pub(super) const MODEL_ID: &str = "7980";

// ---------------------------------------------------------------------------
// Palette (sampled from the reference photograph)
// ---------------------------------------------------------------------------

/// Silver lid above the hinge.
const LID_TOP: u32 = 0x00EC_ECED;
const LID_BOTTOM: u32 = 0x00C9_C9CB;
const LID_EDGE: u32 = 0x008A_8A8E;

const BEZEL_DARK: u32 = 0x0013_1311;
const BEZEL_LIGHT: u32 = 0x0052_5A58;

const GLASS_TOP: u32 = 0x005E_726C;
const GLASS_BOTTOM: u32 = 0x0048_5A54;

/// Gold hinge barrel between the lid and the deck.
const HINGE_TOP: u32 = 0x00FF_F6BD;
const HINGE_BOTTOM: u32 = 0x00E3_BB5E;
const HINGE_EDGE: u32 = 0x0080_6420;

/// Blue keyboard deck.
const DECK_TOP: u32 = 0x0058_B0E6;
const DECK_BOTTOM: u32 = 0x002E_7CAC;
const DECK_EDGE: u32 = 0x001E_5478;

/// Grey control area below the keys.
const PANEL_TOP: u32 = 0x00E4_E2E3;
const PANEL_BOTTOM: u32 = 0x00C9_C7C8;

const WHITE_KEY_TOP: u32 = 0x00FF_FFFF;
const WHITE_KEY_BOTTOM: u32 = 0x00E6_E6E6;
const WHITE_KEY_EDGE: u32 = 0x009A_9A9C;

const BLACK_KEY_TOP: u32 = 0x0046_4646;
const BLACK_KEY_BOTTOM: u32 = 0x000A_0A0A;
const BLACK_KEY_EDGE: u32 = 0x0000_0000;

const RED: u32 = 0x00F0_1515;
const WHITE: u32 = 0x00FF_FFFF;
const LABEL: u32 = 0x001A_1A1A;

const WHITE_KEY: CapStyle = CapStyle {
    top: WHITE_KEY_TOP,
    bottom: WHITE_KEY_BOTTOM,
    edge: WHITE_KEY_EDGE,
};

const BLACK_KEY: CapStyle = CapStyle {
    top: BLACK_KEY_TOP,
    bottom: BLACK_KEY_BOTTOM,
    edge: BLACK_KEY_EDGE,
};

const GREY_KEY: CapStyle = CapStyle {
    top: 0x00E9_E9EB,
    bottom: 0x00B8_B8BC,
    edge: 0x006A_6A70,
};

const RED_KEY: CapStyle = CapStyle {
    top: 0x00F6_E0E2,
    bottom: 0x00E4_ACB6,
    edge: 0x00B8_747E,
};

// Text sizes, calibrated against the ink heights on the photograph.
const SZ_LETTER_7980: u8 = 36;
const SZ_NUM: u8 = 34;
const SZ_FIELD: u8 = 22;
const SZ_SECONDARY: u8 = 18;
const SZ_FLAT: u8 = 22;
const SZ_NAV: u8 = 24;
const SZ_LOGO: u8 = 52;

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// The device silhouette inside the 1088x1445 source space.
const BODY: Rect = Rect {
    x: 14,
    y: 14,
    width: 1062,
    height: 1385,
};

/// Recessed dark frame around the LCD glass.
const BEZEL_RECT: Rect = Rect {
    x: 164,
    y: 141,
    width: 759,
    height: 414,
};

/// Gold hinge barrel between the lid and the keyboard deck.
const HINGE: Rect = Rect {
    x: 92,
    y: 653,
    width: 980,
    height: 22,
};

/// Blue keyboard deck.
const DECK: Rect = Rect {
    x: 30,
    y: 674,
    width: 1030,
    height: 414,
};

/// Grey control area under the keys.
const PANEL: Rect = Rect {
    x: 30,
    y: 1088,
    width: 1030,
    height: 250,
};

// Speaker perforations on the lid, left and right of the glass.
const SPEAKER_LEFT: Rect = Rect {
    x: 75,
    y: 100,
    width: 73,
    height: 360,
};
const SPEAKER_RIGHT: Rect = Rect {
    x: 940,
    y: 100,
    width: 73,
    height: 360,
};

/// Speaker perforations in the bottom-left corner of the deck.
const SPEAKER_DECK: Rect = Rect {
    x: 60,
    y: 1150,
    width: 193,
    height: 174,
};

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
const DIGIT_X: [i32; 10] = [96, 189, 281, 371, 462, 553, 644, 734, 824, 914];
const DIGIT_Y: i32 = 824;
const DIGIT_SIZE: (i32, i32) = (80, 50);

/// QWERTY row with its secondary maths functions.
const Q_ROW: [(BbkKey, u8, &str, &str); 10] = [
    (BbkKey::Q, 11, "Q", "Ac"),
    (BbkKey::W, 12, "W", "c"),
    (BbkKey::E, 13, "E", "+/-"),
    (BbkKey::R, 14, "R", "%"),
    (BbkKey::T, 15, "T", "·"),
    (BbkKey::Y, 16, "Y", "+"),
    (BbkKey::U, 17, "U", "−"),
    (BbkKey::I, 18, "I", "×"),
    (BbkKey::O, 19, "O", "÷"),
    (BbkKey::P, 20, "P", "="),
];
const Q_X: [i32; 10] = [97, 190, 282, 372, 462, 554, 644, 734, 824, 914];
const Q_Y: i32 = 889;
const Q_SIZE: (i32, i32) = (80, 57);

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
const A_X: [i32; 9] = [131, 230, 326, 422, 518, 613, 706, 797, 889];
const A_Y: i32 = 965;
const A_SIZE: (i32, i32) = (85, 58);

/// Bottom letter row: Shift, Z..M, space, Caps and the pronunciation key.
const Z_ROW: [(BbkKey, u8, &str, &str); 11] = [
    (BbkKey::EcSw, 21, "Shift", ""),
    (BbkKey::Z, 35, "Z", "("),
    (BbkKey::X, 36, "X", ""),
    (BbkKey::C, 37, "C", ")"),
    (BbkKey::V, 38, "V", "M+"),
    (BbkKey::B, 39, "B", "M-"),
    (BbkKey::N, 40, "N", "Mc"),
    (BbkKey::M, 41, "M", "MR"),
    (BbkKey::Space, 34, "空格", "Exp"),
    (BbkKey::Ce, 32, "Caps", ""),
    (BbkKey::Spk, 22, "美音", ""),
];
const Z_X: [i32; 11] = [94, 188, 280, 371, 463, 556, 649, 743, 833, 921, 1012];
const Z_Y: i32 = 1043;
const Z_SIZE: (i32, i32) = (82, 63);

/// Right-edge command keys on the QWERTY and home rows (字体 and 帮助). 美音
/// lives at the end of the bottom letter row, drawn by [`draw_bottom_row`].
const SIDE_KEYS: [(BbkKey, u8, &str, i32, i32); 2] = [
    (BbkKey::Dlg, 33, "字体", 1006, Q_Y),
    (BbkKey::Help, 55, "帮助", 983, A_Y),
];
const SIDE_SIZE: (i32, i32) = (82, 55);

/// Flat capsule row: 目录, 删除, F1–F5, 输入法, 中英符.
const FLAT: [(BbkKey, u8, &str, i32); 9] = [
    (BbkKey::HomeMenu, 52, "目录", 182),
    (BbkKey::Del, 56, "删除", 277),
    (BbkKey::Dlg, 44, "F1", 375),
    (BbkKey::Dlg, 45, "F2", 470),
    (BbkKey::Dlg, 46, "F3", 564),
    (BbkKey::Dlg, 47, "F4", 658),
    (BbkKey::Dlg, 48, "F5", 753),
    (BbkKey::Input, 54, "输入法", 849),
    (BbkKey::Zy, 53, "中英切", 959),
];
const FLAT_Y: i32 = 1122;
const FLAT_SIZE: (i32, i32) = (65, 38);

/// Esc, Enter and the two arrow clusters.
const ESC_CENTER: (i32, i32) = (395, 1268);
const ESC_SIZE: i32 = 81;
const ENTER_CENTER: (i32, i32) = (545, 1231);
const ENTER_SIZE: (i32, i32) = (176, 72);

/// One navigation key: legend, matrix position, centre and arrow direction.
type NavKey = (BbkKey, u8, i32, i32, (i32, i32));

/// Primary arrow cluster: up/left/down/right.
const ARROWS: [NavKey; 4] = [
    (BbkKey::Up, 51, 811, 1201, (0, -1)),
    (BbkKey::Left, 57, 728, 1285, (-1, 0)),
    (BbkKey::Down, 58, 811, 1285, (0, 1)),
    (BbkKey::Right, 59, 895, 1285, (1, 0)),
];

/// Secondary page-up / page-down pair to the right.
const PAGE_KEYS: [NavKey; 2] = [
    (BbkKey::PgUp, 42, 956, 1201, (0, -1)),
    (BbkKey::PgDn, 43, 998, 1274, (0, 1)),
];

// ---------------------------------------------------------------------------
// Shell
// ---------------------------------------------------------------------------

/// Draw the whole 7980 device. Returns the clickable key regions.
pub(super) fn draw(canvas: &mut Canvas, screen: Rect) -> Vec<KeyRegion> {
    draw_body(canvas);
    draw_lid(canvas, screen);
    draw_logo(canvas);
    draw_hinge(canvas);
    draw_deck(canvas);
    draw_panel(canvas);

    let mut keys = Vec::new();
    draw_digit_row(canvas, &mut keys);
    draw_qwerty_row(canvas, &mut keys);
    draw_home_row(canvas, &mut keys);
    draw_bottom_row(canvas, &mut keys);
    draw_side_keys(canvas, &mut keys);
    draw_flat_row(canvas, &mut keys);
    draw_speaker_deck(canvas);
    draw_esc_and_enter(canvas, &mut keys);
    draw_navigation(canvas, &mut keys);
    draw_bottom_edge(canvas);
    keys
}

fn draw_body(canvas: &mut Canvas) {
    canvas.rounded_vgrad(BODY, 30, LID_TOP, LID_BOTTOM);
    canvas.rounded_ring(BODY, 30, 3, LID_EDGE);

    // Moulded latch clip straddling the top edge.
    let latch = Rect {
        x: 494,
        y: 6,
        width: 100,
        height: 22,
    };
    canvas.rounded(latch, 10, 0x00E4_E4E6);
    canvas.rounded_ring(latch, 10, 1, 0x0088_888C);
    canvas.rounded(
        Rect {
            x: latch.x + 16,
            y: latch.y + 5,
            width: latch.width - 32,
            height: latch.height - 10,
        },
        4,
        0x00FA_FAFC,
    );
}

/// Silver lid, the recessed LCD frame, the glass and the lid speakers.
fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    // The lid surface is the body above the hinge, already filled by the body
    // gradient; add a soft inner highlight near the top.
    canvas.rounded_ring(
        Rect {
            x: BODY.x + 4,
            y: BODY.y + 4,
            width: BODY.width - 8,
            height: 560,
        },
        26,
        2,
        tint(LID_TOP, 40),
    );

    // Recessed frame around the glass.
    let frame = Rect {
        x: screen.x - 11,
        y: screen.y - 11,
        width: screen.width + 22,
        height: screen.height + 22,
    };
    canvas.rounded_vgrad(BEZEL_RECT, 14, shade_color(0x0040_4846, 20), BEZEL_DARK);
    canvas.rounded_ring(BEZEL_RECT, 14, 3, BEZEL_DARK);
    canvas.rounded_ring(
        Rect {
            x: BEZEL_RECT.x + 5,
            y: BEZEL_RECT.y + 5,
            width: BEZEL_RECT.width - 10,
            height: BEZEL_RECT.height - 10,
        },
        10,
        1,
        BEZEL_LIGHT,
    );
    canvas.rounded(frame, 4, 0x0011_1311);
    canvas.rounded_vgrad(screen, 3, GLASS_TOP, GLASS_BOTTOM);

    // Faint diagonal sheen across the glass.
    for y in screen.y..screen.y + screen.height {
        let t = (y - screen.y) as f32 / screen.height as f32;
        for x in screen.x..screen.x + screen.width {
            let u = (x - screen.x) as f32 / screen.width as f32;
            let sheen = (1.0 - (u * 0.75 + t * 0.25)) * 9.0;
            if sheen > 1.0 {
                canvas.blend(
                    x as i32,
                    y as i32,
                    tint(GLASS_TOP, sheen as u32),
                    (sheen * 1.5) as u32,
                );
            }
        }
    }

    draw_speaker_column(canvas, SPEAKER_LEFT);
    draw_speaker_column(canvas, SPEAKER_RIGHT);
}

/// A vertical speaker grille of horizontal slats on the lid.
fn draw_speaker_column(canvas: &mut Canvas, area: Rect) {
    canvas.rounded(area, 12, 0x00C6_C6C8);
    canvas.rounded_ring(area, 12, 2, 0x008E_8E92);
    for row in 0..13 {
        let y = area.y as i32 + 14 + row * 26;
        canvas.fill(
            Rect {
                x: area.x + 8,
                y: y as usize,
                width: area.width - 16,
                height: 4,
            },
            0x0012_1412,
        );
    }
}

/// The "步步高" wordmark on the lid, just under the glass.
fn draw_logo(canvas: &mut Canvas) {
    let text = "步步高";
    let (cx, cy) = (540, 600);
    canvas.text_centered_sheared(text, cx, cy, SZ_LOGO, LABEL, 0.18);
}

fn draw_hinge(canvas: &mut Canvas) {
    // Black parting line between the lid and the barrel.
    canvas.fill(
        Rect {
            x: HINGE.x,
            y: HINGE.y - 2,
            width: HINGE.width,
            height: 3,
        },
        0x0011_1110,
    );
    // Gold barrel with a bright top highlight.
    canvas.rounded_vgrad(HINGE, HINGE.height / 2, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(HINGE, HINGE.height / 2, 2, HINGE_EDGE);
    canvas.rounded(
        Rect {
            x: HINGE.x + 10,
            y: HINGE.y + 3,
            width: HINGE.width - 20,
            height: 5,
        },
        2,
        0x00FF_FDE0,
    );
}

fn draw_deck(canvas: &mut Canvas) {
    canvas.rounded_vgrad(DECK, 40, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(DECK, 40, 2, DECK_EDGE);
    // Pale highlight along the top edge of the deck, under the hinge.
    canvas.rounded_vgrad(
        Rect {
            x: DECK.x + 4,
            y: DECK.y + 3,
            width: DECK.width - 8,
            height: 22,
        },
        12,
        0x00D6_F4FD,
        DECK_TOP,
    );
}

fn draw_panel(canvas: &mut Canvas) {
    canvas.rounded_vgrad(PANEL, 30, PANEL_TOP, PANEL_BOTTOM);
}

/// Dark rubber strip along the very bottom of the body.
fn draw_bottom_edge(canvas: &mut Canvas) {
    canvas.rounded(
        Rect {
            x: BODY.x,
            y: 1338,
            width: BODY.width,
            height: 32,
        },
        14,
        0x0014_1415,
    );
}

// ---------------------------------------------------------------------------
// Keys
// ---------------------------------------------------------------------------

fn draw_digit_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = DIGIT_SIZE;
    for (index, (digit, key, code)) in DIGITS.iter().enumerate() {
        let x = DIGIT_X[index];
        cap(canvas, x, DIGIT_Y, width, height, WHITE_KEY);
        canvas.text_centered(digit, x, DIGIT_Y, SZ_NUM, RED);
        add_key_code(keys, *key, *code, x, DIGIT_Y, width, height);
    }
    draw_power(canvas, keys);
}

/// Round white power button with a red power symbol.
fn draw_power(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (x, y) = (1003, 824);
    let r = 28;
    canvas.ellipse_alpha(x + 1, y + 4, r + 2, r + 2, 0x000000, 55);
    canvas.ellipse(x, y, r, r, 0x008A_8A8E);
    canvas.ellipse_vgrad(x, y, r - 2, r - 2, WHITE_KEY_TOP, WHITE_KEY_BOTTOM);

    let ring = 9;
    canvas.ellipse_ring(x, y + 2, ring, ring, 3, RED);
    canvas.ellipse(x, y - ring + 2, 4, 5, 0x00F8_F8F8);
    canvas.fill(
        Rect {
            x: (x - 1) as usize,
            y: (y - ring - 1) as usize,
            width: 3,
            height: 12,
        },
        RED,
    );
    add_key_code(keys, BbkKey::OnOff, 10, x, y, r * 2, r * 2);
}

fn draw_qwerty_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = Q_SIZE;
    for (index, (key, code, letter, suffix)) in Q_ROW.iter().enumerate() {
        let x = Q_X[index];
        letter_cap(
            canvas,
            x,
            Q_Y,
            width,
            height,
            SZ_LETTER_7980,
            BLACK_KEY,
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

fn draw_home_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = A_SIZE;
    for (index, (key, code, letter, suffix, superscript)) in A_ROW.iter().enumerate() {
        let x = A_X[index];
        letter_cap(
            canvas,
            x,
            A_Y,
            width,
            height,
            SZ_LETTER_7980,
            BLACK_KEY,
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
            letter_cap(
                canvas,
                x,
                Z_Y,
                width,
                height,
                SZ_LETTER_7980,
                BLACK_KEY,
                WHITE,
                KeyText {
                    glyph: label,
                    suffix,
                    superscript: "",
                },
            );
        } else {
            // The command keys print their legend in white on the black cap.
            cap(canvas, x, Z_Y, width, height, BLACK_KEY);
            if suffix.is_empty() {
                canvas.text_centered(label, x, Z_Y, SZ_FIELD, WHITE);
            } else {
                canvas.text_centered(label, x, Z_Y - 10, SZ_FIELD, WHITE);
                canvas.text_centered(suffix, x, Z_Y + 14, SZ_SECONDARY, WHITE);
            }
        }
        add_key_code(keys, *key, *code, x, Z_Y, width, height);
    }
}

/// 字体 / 帮助 along the right edge of the QWERTY and home rows.
fn draw_side_keys(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = SIDE_SIZE;
    for (key, code, label, x, y) in SIDE_KEYS {
        cap(canvas, x, y, width, height, BLACK_KEY);
        canvas.text_centered(label, x, y, SZ_FIELD, WHITE);
        add_key_code(keys, key, code, x, y, width, height);
    }
}

fn draw_flat_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (key, code, label, x) in FLAT {
        let (width, height) = FLAT_SIZE;
        let rect = Rect::centered(x as usize, FLAT_Y as usize, width as usize, height as usize);
        // The F-keys are a pale red cap with dark-red legends.
        let style = if label.starts_with('F') {
            RED_KEY
        } else {
            GREY_KEY
        };
        canvas.rounded(rect, 8, style.edge);
        canvas.rounded_vgrad(
            Rect {
                x: rect.x + 1,
                y: rect.y + 1,
                width: rect.width.saturating_sub(2),
                height: rect.height.saturating_sub(2),
            },
            7,
            style.top,
            style.bottom,
        );
        let ink = if label.starts_with('F') {
            0x00B0_1A1E
        } else {
            LABEL
        };
        canvas.text_centered(label, x, FLAT_Y, SZ_FLAT, ink);
        add_key_code(keys, key, code, x, FLAT_Y, width, height);
    }

    // RESET pinhole and its legend at the left end.
    canvas.text_centered("RESET", 93, 1098, SZ_SECONDARY, LABEL);
    canvas.ellipse(93, 1122, 12, 12, 0x00A0_A0A4);
    canvas.ellipse(93, 1122, 8, 8, 0x0018_181A);
}

/// Bottom-left speaker perforations on the deck.
fn draw_speaker_deck(canvas: &mut Canvas) {
    // Slanted rows of dashes mirroring the photograph's perforation field.
    for row in 0..6 {
        for column in 0..8 {
            let x = SPEAKER_DECK.x as i32 + 12 + column * 22 + (row % 2) * 4;
            let y = SPEAKER_DECK.y as i32 + 12 + row * 26;
            canvas.ellipse_rotated(x, y, 4, 10, 0.5, 0x001A_1A1C);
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
    canvas.ellipse_alpha(cx + 1, cy + 4, w / 2 + 2, h / 2 + 2, 0x000000, 45);
    canvas.ellipse(cx, cy, w / 2, h / 2, 0x0086_868C);
    canvas.ellipse_vgrad(cx, cy, w / 2 - 2, h / 2 - 2, 0x00F0_F0F2, 0x00BC_BCBE);
    canvas.text_centered_sheared("Enter", cx, cy, SZ_NAV, 0x0050_5056, 0.12);
    add_key_code(keys, BbkKey::Enter, 50, cx, cy, w, h);
}

/// Domed round key with a printed legend.
fn round_button(canvas: &mut Canvas, x: i32, y: i32, r: i32, label: &str, size: u8) {
    canvas.ellipse_alpha(x + 1, y + 5, r + 2, r + 2, 0x000000, 55);
    canvas.ellipse(x, y, r, r, 0x0086_868C);
    canvas.ellipse(x, y, r - 2, r - 2, 0x00DE_DEE2);
    canvas.ellipse_vgrad(x, y, r - 5, r - 5, 0x00FB_FBFC, 0x00C8_C8CC);
    canvas.ellipse_alpha(x, y - r / 2, (r * 2) / 3, r / 4, WHITE, 120);
    canvas.text_centered(label, x, y, size, 0x005A_5A60);
}

/// The primary four-way cluster and the secondary page pair.
fn draw_navigation(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (key, code, x, y, direction) in ARROWS {
        canvas.ellipse_alpha(x + 1, y + 4, 35, 35, 0x000000, 45);
        canvas.ellipse(x, y, 34, 34, 0x0086_868C);
        canvas.ellipse_vgrad(x, y, 32, 32, 0x00EC_ECEE, 0x00B8_B8BC);
        canvas.triangle(x, y, 15, direction, 0x0018_181A);
        add_key_code(keys, key, code, x, y, 68, 68);
    }
    for (key, code, x, y, direction) in PAGE_KEYS {
        canvas.ellipse_alpha(x + 1, y + 4, 35, 35, 0x000000, 45);
        canvas.ellipse(x, y, 34, 34, 0x0086_868C);
        canvas.ellipse_vgrad(x, y, 32, 32, 0x00EC_ECEE, 0x00B8_B8BC);
        canvas.triangle(x, y, 15, direction, 0x0018_181A);
        add_key_code(keys, key, code, x, y, 68, 68);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every drawn key must carry its 7980 matrix code and a non-empty
    /// clickable region.
    #[test]
    fn every_key_carries_a_matrix_code() {
        let mut canvas = Canvas::new(1088, 1445, 0x00EF_F1F4);
        let keys = draw(
            &mut canvas,
            Rect {
                x: 172,
                y: 148,
                width: 744,
                height: 407,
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

    /// The three command keys on the right edge must use the glyphs the font
    /// set was extended with.
    #[test]
    fn side_key_legends_have_glyphs() {
        for (_, _, label, _, _) in SIDE_KEYS {
            for ch in label.chars() {
                assert!(
                    super::super::font::glyph(ch, SZ_FIELD).is_some(),
                    "no glyph for {ch} at size {SZ_FIELD}"
                );
            }
        }
    }
}
