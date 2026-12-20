//! Code-drawn BBK 4680 shell.
//!
//! Coordinates are measured on res/4680.png (2299x2652): a white clamshell
//! with a cream-yellow lid surround, a slot stack on the right of the lid,
//! a white hinge barrel and a light deck with warm caption keys, pale green
//! letter keys and bright green command and navigation keys.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2299, 2652);
pub(super) const DEVICE: Rect = Rect {
    x: 1,
    y: 1,
    width: 2296,
    height: 2647,
};
pub(super) const GLASS: Rect = Rect {
    x: 218,
    y: 288,
    width: 1409,
    height: 680,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00E4_E1E2;
const BODY_BOTTOM: u32 = 0x00D8_D5D6;
const BODY_EDGE: u32 = 0x00A8_A5A6;
const FRAME: u32 = 0x00E2_D8AD;
const FRAME_EDGE: u32 = 0x00A8_A080;
const GLASS_TOP: u32 = 0x0070_7769;
const GLASS_BOTTOM: u32 = 0x0066_6D5F;
const GLASS_EDGE: u32 = 0x0028_2E26;
const RECESS_TOP: u32 = 0x00D8_D6D6;
const RECESS_BOTTOM: u32 = 0x0068_625E;
const HINGE_TOP: u32 = 0x00F8_F7F9;
const HINGE_BOTTOM: u32 = 0x00C8_C4C6;
const HINGE_EDGE: u32 = 0x00A8_A4A6;
const DECK_TOP: u32 = 0x00E6_E4E4;
const DECK_BOTTOM: u32 = 0x00DC_DADA;
const DECK_EDGE: u32 = 0x00B0_AEAE;
const INK: u32 = 0x001C_1A1A;
const GREEN_INK: u32 = 0x0018_3014;
const CAPTION_INK: u32 = 0x0018_1818;

const WHITE: Cap = Cap::new(0x00F6_EFDF, 0x00DE_D4C0, 0x0090_8A7A, 0x001A_1814);
const LIME: Cap = Cap::new(0x00CC_D3B4, 0x00B0_B89A, 0x0078_8060, 0x0018_3014);
const GREEN: Cap = Cap::new(0x00BE_DE66, 0x009A_BC4C, 0x0048_5C20, 0x0010_1804);
const POWER: Cap = Cap::new(0x00F4_F2F2, 0x00D2_D0D0, 0x0078_7676, 0x001E_1C1C);

const LABELS: [&str; 6] = ["释义", "例句", "例证", "习语", "同反", "用法"];
const DIGITS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
const CAPTION_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "习语", "同反", "用法", "书签", "反查", "存词", "发音",
];
const CAPTION_X: [i32; 10] = [379, 550, 722, 896, 1069, 1242, 1416, 1588, 1758, 1930];

const QWERTY: [(BbkKey, &str, &str); 10] = [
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
const QWERTY_X: [i32; 10] = [192, 410, 624, 837, 1048, 1258, 1466, 1676, 1886, 2100];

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
const ASDF_X: [i32; 9] = [298, 517, 733, 947, 1160, 1371, 1584, 1794, 2007];
const ASDF_CAPTIONS: [&str; 9] = [
    "Sin⁻¹", "Cos⁻¹", "tan⁻¹", "Hyp", "10ˣ", "eˣ", "x√y", "x²", "x!",
];

const ZXCV: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ""),
    (BbkKey::C, "C", ""),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M−"),
    (BbkKey::N, "N", "Mc"),
    (BbkKey::M, "M", "MR"),
    (BbkKey::Space, "空格", "Exp"),
    (BbkKey::Input, "输入法", ""),
    (BbkKey::Ce, "中英符", ""),
];
const ZXCV_X: [i32; 10] = [180, 401, 621, 839, 1054, 1268, 1481, 1696, 1909, 2121];
const ZXCV_CAPTIONS: [&str; 10] = [")", ",", ".", "—", "/", "?", "*", "O/II", "Caps", "帮助"];

const COMMAND: [(BbkKey, &str); 7] = [
    (BbkKey::Zy, "Shift"),
    (BbkKey::HomeMenu, "目录"),
    (BbkKey::EcSj, "星火"),
    (BbkKey::Dlg, "朗文"),
    (BbkKey::EcSw, "新英汉"),
    (BbkKey::Exit, "跳出"),
    (BbkKey::Enter, "输入"),
];
const COMMAND_X: [i32; 7] = [165, 346, 527, 709, 891, 1073, 1282];
const COMMAND_W: [i32; 7] = [141, 139, 138, 140, 139, 139, 190];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(
        canvas,
        Rect {
            x: 29,
            y: 17,
            width: 2232,
            height: 1345,
        },
        80,
        BODY_TOP,
        BODY_BOTTOM,
        BODY_EDGE,
    );

    // Top latch tab and its recess.
    canvas.rounded_vgrad(
        Rect {
            x: 1056,
            y: 92,
            width: 150,
            height: 44,
        },
        10,
        0x00A8_A4A0,
        0x0070_6C68,
    );
    let latch = Rect {
        x: 1052,
        y: 24,
        width: 158,
        height: 70,
    };
    canvas.rounded_vgrad(latch, 22, 0x00F6_F4F2, 0x00C8_C4C0);
    canvas.rounded_ring(latch, 22, 3, 0x0080_7C78);

    // Brand lettering.
    canvas.text_centered_bold_stretched("步步高", 520, 142, 108, INK, 0.16, 1.0, 3, 3);
    canvas.text_centered_bold("过级王 4680", 930, 165, 52, INK, 2, 2);

    // Cream-yellow lid surround, glass and the six printed labels.
    let frame = Rect {
        x: 154,
        y: 229,
        width: 1627,
        height: 818,
    };
    canvas.rounded_vgrad(frame, 44, 0x00E6_DCB2, FRAME);
    canvas.rounded_ring(frame, 44, 5, FRAME_EDGE);
    canvas.rounded_vgrad(GLASS, 26, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(GLASS, 26, 6, GLASS_EDGE);
    for (index, label) in LABELS.iter().enumerate() {
        canvas.text_centered_bold(label, 1706, 322 + index as i32 * 80, 46, INK, 2, 2);
    }
    for (index, digit) in DIGITS.iter().enumerate() {
        canvas.text_centered_bold(digit, 470 + index as i32 * 108, 1008, 48, INK, 2, 2);
    }

    // Right-hand stack of dark bars and light slots.
    for (index, width) in [262, 234, 169, 310, 155, 194, 243].iter().enumerate() {
        canvas.rounded(
            Rect {
                x: 1843,
                y: 363 + index * 55,
                width: *width,
                height: 18,
            },
            9,
            0x0014_120E,
        );
    }
    for (y, width) in [
        (250, 80),
        (305, 201),
        (745, 157),
        (798, 90),
        (851, 139),
        (904, 177),
        (957, 90),
        (1012, 44),
    ] {
        canvas.rounded_vgrad(
            Rect {
                x: 1844,
                y,
                width,
                height: 19,
            },
            6,
            0x00D0_CCC9,
            0x009C_9795,
        );
    }

    // Hinge recess and white barrel.
    canvas.rounded_vgrad(
        Rect {
            x: 263,
            y: 1098,
            width: 1765,
            height: 74,
        },
        24,
        RECESS_TOP,
        RECESS_BOTTOM,
    );
    let hinge = Rect {
        x: 30,
        y: 1172,
        width: 2231,
        height: 182,
    };
    canvas.rounded_vgrad(hinge, 76, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 76, 4, HINGE_EDGE);

    // Light deck.
    let deck = Rect {
        x: 10,
        y: 1358,
        width: 2276,
        height: 1256,
    };
    canvas.rounded_vgrad(deck, 70, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 70, 4, DECK_EDGE);
    canvas.rounded(
        Rect {
            x: 90,
            y: 1358,
            width: 2116,
            height: 14,
        },
        7,
        0x00B4_B0B0,
    );

    // Power key with its printed icon.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        175,
        1540,
        105,
        105,
        -1,
        &POWER,
        "",
        20,
    );
    canvas.ellipse_ring(175, 1546, 22, 22, 7, INK);
    canvas.rounded(
        Rect {
            x: 171,
            y: 1516,
            width: 8,
            height: 26,
        },
        4,
        INK,
    );

    // Warm-white numbered caption row.
    for index in 0..10 {
        let x = CAPTION_X[index];
        kit::key(
            canvas,
            &mut keys,
            digit_key(index),
            x,
            1538,
            132,
            80,
            26,
            &WHITE,
            "",
            20,
        );
        let number = if index == 9 {
            "0".to_string()
        } else {
            (index + 1).to_string()
        };
        canvas.text_centered_bold(&number, x - 36, 1538, 40, CAPTION_INK, 2, 2);
        canvas.text_centered_bold(CAPTION_LABELS[index], x + 18, 1538, 36, CAPTION_INK, 2, 2);
    }

    // Pale green letter rows.
    for (index, (code, glyph, suffix)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1710, 162, 118, 30, &LIME, "", 20,
        );
        canvas.text_centered_bold(glyph, x - 44, 1694, 68, GREEN_INK, 2, 2);
        canvas.text_centered_bold(suffix, x + 28, 1744, 36, GREEN_INK, 2, 2);
    }
    for (index, (code, glyph, suffix)) in ASDF.iter().enumerate() {
        let x = ASDF_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1889, 166, 121, 30, &LIME, "", 20,
        );
        canvas.text_centered_bold(glyph, x - 46, 1872, 68, GREEN_INK, 2, 2);
        canvas.text_centered_bold(suffix, x + 26, 1924, 36, GREEN_INK, 2, 2);
        canvas.text_centered_bold(ASDF_CAPTIONS[index], x, 1800, 36, CAPTION_INK, 2, 2);
    }
    for (index, (code, glyph, suffix)) in ZXCV.iter().enumerate() {
        let x = ZXCV_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 2074, 168, 125, 30, &LIME, "", 20,
        );
        if *glyph == "空格" {
            canvas.text_centered_bold("空格", x, 2064, 40, GREEN_INK, 2, 2);
            canvas.text_centered_bold("Exp", x, 2106, 32, GREEN_INK, 2, 2);
        } else if glyph.chars().count() > 1 {
            canvas.text_centered_bold(glyph, x, 2074, 40, GREEN_INK, 2, 2);
        } else {
            canvas.text_centered_bold(glyph, x - 44, 2056, 68, GREEN_INK, 2, 2);
            if !suffix.is_empty() {
                canvas.text_centered_bold(suffix, x + 26, 2106, 36, GREEN_INK, 2, 2);
            }
        }
        canvas.text_centered_bold(ZXCV_CAPTIONS[index], x, 1980, 36, CAPTION_INK, 2, 2);
    }

    // Bright green command row.
    for (index, (code, label)) in COMMAND.iter().enumerate() {
        let x = COMMAND_X[index];
        kit::key(
            canvas,
            &mut keys,
            *code,
            x,
            2267,
            COMMAND_W[index],
            99,
            26,
            &GREEN,
            "",
            20,
        );
        canvas.text_centered_bold(label, x, 2267, 40, INK, 2, 2);
    }

    // Green navigation keys and their printed labels.
    for (code, x, y, w, h, direction) in [
        (BbkKey::Del, 1528, 2341, 92, 238, (-1, 0)),
        (BbkKey::Modify, 1718, 2268, 210, 92, (0, -1)),
        (BbkKey::Insert, 1910, 2340, 95, 237, (1, 0)),
        (BbkKey::Search, 1720, 2411, 210, 98, (0, 1)),
        (BbkKey::PgUp, 2132, 2265, 150, 94, (0, -1)),
        (BbkKey::PgDn, 2135, 2408, 150, 95, (0, 1)),
    ] {
        kit::key(canvas, &mut keys, code, x, y, w, h, 26, &GREEN, "", 20);
        canvas.triangle(x, y, 28, direction, INK);
    }
    canvas.text_centered_bold("修改", 1718, 2180, 38, INK, 2, 2);
    canvas.text_centered_bold("删", 1425, 2255, 36, INK, 2, 2);
    canvas.text_centered_bold("除", 1425, 2332, 36, INK, 2, 2);
    canvas.text_centered_bold("插", 1992, 2255, 36, INK, 2, 2);
    canvas.text_centered_bold("入", 1992, 2332, 36, INK, 2, 2);
    canvas.text_centered_bold("查 找", 1720, 2494, 38, INK, 2, 2);

    // E-DICTIONARY mark.
    for row in 0..3 {
        canvas.rounded(
            Rect {
                x: 170,
                y: 2392 + row * 28,
                width: 86 - row * 14,
                height: 15,
            },
            7,
            INK,
        );
    }
    canvas.triangle(272, 2426, 20, (1, 0), INK);
    canvas.text_centered_bold("E-DICTIONARY", 486, 2444, 46, INK, 2, 2);

    // Bottom olive slot and silver latch tab.
    canvas.rounded_vgrad(
        Rect {
            x: 1060,
            y: 2508,
            width: 180,
            height: 45,
        },
        8,
        0x00A8_9C80,
        0x0088_7E66,
    );
    canvas.rounded_ring(
        Rect {
            x: 1060,
            y: 2508,
            width: 180,
            height: 45,
        },
        8,
        3,
        0x0058_5040,
    );
    let foot = Rect {
        x: 1012,
        y: 2585,
        width: 278,
        height: 64,
    };
    canvas.rounded_vgrad(foot, 24, 0x00E8_E6E6, 0x00B4_B2B2);
    canvas.rounded_ring(foot, 24, 3, 0x0088_8686);

    keys
}

fn digit_key(index: usize) -> BbkKey {
    match index {
        0 => BbkKey::Key1,
        1 => BbkKey::Key2,
        2 => BbkKey::Key3,
        3 => BbkKey::Key4,
        4 => BbkKey::Key5,
        5 => BbkKey::Key6,
        6 => BbkKey::Key7,
        7 => BbkKey::Key8,
        8 => BbkKey::Key9,
        _ => BbkKey::Key0,
    }
}
