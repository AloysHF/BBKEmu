//! Code-drawn BBK 5980 shell.
//!
//! Coordinates are measured on res/5980.png (1145x1366): a silver clamshell
//! with a pale bezel and right-hand label column, an arc of speaker slots, a
//! silver hinge, and a silver deck holding coloured round command keys, ten
//! grey numbered circles, three dark letter rows, blue function keys and a
//! six-key blue navigation cluster.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{superscript_label, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1145, 1366);
pub(super) const DEVICE: Rect = Rect {
    x: 2,
    y: 2,
    width: 1140,
    height: 1361,
};
pub(super) const GLASS: Rect = Rect {
    x: 104,
    y: 156,
    width: 712,
    height: 352,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00E6_E5E8;
const BODY_BOTTOM: u32 = 0x00C8_C7C9;
const BODY_EDGE: u32 = 0x009C_9CA0;
const FRAME: u32 = 0x00D0_CFD0;
const FRAME_EDGE: u32 = 0x0088_8A8E;
const GLASS_TOP: u32 = 0x0092_A092;
const GLASS_BOTTOM: u32 = 0x008C_9A8C;
const GLASS_EDGE: u32 = 0x0038_4038;
const RECESS_TOP: u32 = 0x00B0_AFAF;
const RECESS_BOTTOM: u32 = 0x0098_9696;
const DECK_TOP: u32 = 0x00DE_DDDE;
const DECK_BOTTOM: u32 = 0x00D8_D7D8;
const DECK_EDGE: u32 = 0x00A8_A6A8;
const INK: u32 = 0x001C_1C1E;
const CAPTION: u32 = 0x002B_2B30;
const BRAND_RED: u32 = 0x00C0_2028;
const WHITE_INK: u32 = 0x00F8_F8FA;

const DARK: Cap = Cap::new(0x0090_979B, 0x006E_7579, 0x0028_2C30, 0x00F8_F8FA);
const NUMBER: Cap = Cap::new(0x0092_999D, 0x0070_777B, 0x0028_2C30, 0x00F8_F8FA);
const BLUE: Cap = Cap::new(0x005C_7898, 0x0040_5A7A, 0x001C_2C40, 0x00F8_F8FA);
const RED: Cap = Cap::new(0x00CC_2E3A, 0x009A_1A24, 0x0050_0C12, 0x00FF_FFFF);
const TEAL: Cap = Cap::new(0x0008_A08C, 0x0000_7868, 0x0000_463E, 0x00FF_FFFF);
const PINK: Cap = Cap::new(0x00E0_AAB0, 0x00B0_7C84, 0x0068_444A, 0x00FF_FFFF);

const CAPTIONS: [&str; 7] = ["释义", "例句", "例证", "反义", "片语", "用法", "句型"];
const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "反义", "片语", "用法", "句型", "反查", "变速", "复读",
];
const NUMBER_X: [i32; 10] = [82, 192, 299, 408, 517, 625, 735, 843, 950, 1060];

const QWERTY: [(BbkKey, &str, &str); 11] = [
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
    (BbkKey::Space, "空格", "Exp"),
];
const QWERTY_X: [i32; 11] = [82, 183, 280, 377, 477, 575, 673, 771, 868, 966, 1061];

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
const ASDF_X: [i32; 9] = [82, 180, 277, 374, 470, 567, 663, 757, 851];
// Raise regular glyphs: the built-in font lacks a superscript minus.
const ASDF_CAPTIONS: [(&str, &str); 9] = [
    ("sin", "−1"),
    ("cos", "−1"),
    ("tan", "−1"),
    ("hyp", ""),
    ("10", "x"),
    ("e", "x"),
    ("ˣ√Y", ""),
    ("x", "2"),
    ("X!", ""),
];

const ZXCV: [(BbkKey, &str, &str); 7] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ""),
    (BbkKey::C, "C", ""),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M−"),
    (BbkKey::N, "N", "Mc"),
    (BbkKey::M, "M", "MR"),
];
const ZXCV_X: [i32; 7] = [181, 286, 388, 482, 585, 685, 784];
// Centre the ink of each symbol, including the high asterisk and minus.
const ZXCV_CAPTIONS: [(&str, u8, i32); 7] = [
    (")", 20, 1086),
    (",", 34, 1086),
    (".", 34, 1086),
    ("−", 34, 1091),
    ("/", 22, 1087),
    ("?", 22, 1086),
    ("*", 34, 1094),
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(
        canvas,
        Rect {
            x: 2,
            y: 12,
            width: 1140,
            height: 1334,
        },
        56,
        BODY_TOP,
        BODY_BOTTOM,
        BODY_EDGE,
    );
    let foot = Rect {
        x: 389,
        y: 1330,
        width: 358,
        height: 34,
    };
    canvas.rounded_vgrad(foot, 15, 0x00E0_DFE1, 0x00B0_AFB1);
    canvas.rounded_ring(foot, 15, 2, 0x0088_8789);

    // Top latch tab.
    let latch = Rect {
        x: 534,
        y: 13,
        width: 90,
        height: 44,
    };
    canvas.rounded_vgrad(latch, 14, 0x00F8_F8FA, 0x00C0_C0C4);
    canvas.rounded_ring(latch, 14, 2, 0x0080_8084);
    canvas.rounded(
        Rect {
            x: 548,
            y: 54,
            width: 62,
            height: 12,
        },
        6,
        0x0070_7074,
    );

    // Brand lettering.
    canvas.text_centered_bold_stretched("步步高", 213, 94, 48, 0x001C_4898, 0.2, 1.0, 3, 3);
    canvas.text_centered_bold("朗文5980", 375, 106, 32, BRAND_RED, 2, 2);

    // Bezel, glass and right-hand label column.
    let bezel = Rect {
        x: 79,
        y: 125,
        width: 824,
        height: 428,
    };
    canvas.rounded_vgrad(bezel, 24, 0x00D8_D7D8, FRAME);
    canvas.rounded_ring(bezel, 24, 4, FRAME_EDGE);
    canvas.rounded_vgrad(GLASS, 16, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(GLASS, 16, 4, GLASS_EDGE);
    for (index, label) in CAPTIONS.iter().enumerate() {
        canvas.text_centered_bold(label, 863, 168 + index as i32 * 41, 28, INK, 2, 2);
    }
    for index in 0..10 {
        let label = if index == 9 {
            "10".to_string()
        } else {
            (index + 1).to_string()
        };
        canvas.text_centered_bold(&label, 226 + index * 55, 534, 30, INK, 2, 2);
    }

    // Speaker slots arranged in two arcs with light ovals at the ends.
    for (x, y) in [(925, 170), (935, 362), (1000, 142), (992, 395)] {
        canvas.ellipse_ring(x, y, 24, 8, 3, 0x00C8_C6C6);
        canvas.ellipse(x, y, 21, 6, 0x00A8_A6A6);
    }
    for (x, y, rx, ry) in [
        (925, 218, 23, 8),
        (935, 255, 17, 7),
        (935, 291, 17, 7),
        (925, 327, 23, 8),
        (1002, 182, 20, 7),
        (1008, 218, 17, 7),
        (1012, 255, 18, 7),
        (1013, 292, 18, 7),
        (1010, 328, 17, 7),
        (1004, 357, 16, 7),
    ] {
        canvas.ellipse(x, y, rx, ry, 0x0014_1416);
    }

    // Hinge recess, dark gap and silver barrel.
    canvas.rounded_vgrad(
        Rect {
            x: 95,
            y: 566,
            width: 905,
            height: 50,
        },
        10,
        RECESS_TOP,
        RECESS_BOTTOM,
    );
    canvas.rounded(
        Rect {
            x: 95,
            y: 612,
            width: 905,
            height: 24,
        },
        6,
        0x0020_2428,
    );
    let hinge = Rect {
        x: 8,
        y: 638,
        width: 1130,
        height: 82,
    };
    canvas.rounded_vgrad(hinge, 41, 0x00A8_A4A2, 0x0092_8E8C);
    canvas.rounded_ring(hinge, 41, 4, 0x007A_7674);
    canvas.rounded(
        Rect {
            x: 18,
            y: 658,
            width: 1110,
            height: 26,
        },
        13,
        0x00FA_FAFB,
    );
    canvas.rounded(
        Rect {
            x: 18,
            y: 690,
            width: 1110,
            height: 12,
        },
        6,
        0x00B0_ACAA,
    );

    // Silver deck.
    let deck = Rect {
        x: 4,
        y: 720,
        width: 1136,
        height: 626,
    };
    canvas.rounded_vgrad(deck, 40, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 40, 3, DECK_EDGE);
    canvas.rounded(
        Rect {
            x: 40,
            y: 720,
            width: 1064,
            height: 8,
        },
        4,
        0x00A8_A6A8,
    );

    // Coloured round command keys.
    for (code, label, x, look) in [
        (BbkKey::OnOff, "开关", 192, &RED),
        (BbkKey::HomeMenu, "目录", 303, &TEAL),
        (BbkKey::EcSj, "双解", 410, &TEAL),
        (BbkKey::EcSw, "十万", 518, &TEAL),
        (BbkKey::Ce, "汉英", 626, &TEAL),
        (BbkKey::Dlg, "下载", 733, &TEAL),
        (BbkKey::Spk, "美音", 839, &PINK),
        (BbkKey::Download, "英音", 947, &PINK),
    ] {
        kit::key(canvas, &mut keys, code, x, 796, 74, 74, -1, look, "", 20);
        canvas.text_centered_bold(label, x, 796, 26, WHITE_INK, 2, 1);
    }
    canvas.text_centered_bold("RESET", 1066, 795, 22, INK, 2, 2);
    canvas.ellipse(1066, 824, 5, 5, INK);

    // Printed captions above the numbered circles.
    for (x, label) in NUMBER_X.iter().zip(NUMBER_LABELS.iter()) {
        canvas.text_centered(label, *x, 847, 20, CAPTION);
    }
    for (index, x) in NUMBER_X.iter().enumerate() {
        let x = *x;
        kit::key(
            canvas,
            &mut keys,
            digit_key(index),
            x,
            887,
            62,
            58,
            -1,
            &NUMBER,
            "",
            20,
        );
        let digit = if index == 9 {
            "0".to_string()
        } else {
            (index + 1).to_string()
        };
        canvas.text_centered_bold(&digit, x, 887, 34, WHITE_INK, 2, 2);
    }

    // Dark letter rows.
    for (index, (code, glyph, suffix)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        kit::key(canvas, &mut keys, *code, x, 960, 80, 54, 14, &DARK, "", 20);
        if *glyph == "空格" {
            canvas.text_centered_bold("空格", x - 6, 956, 22, WHITE_INK, 2, 2);
            canvas.text_centered_bold("Exp", x + 22, 968, 16, WHITE_INK, 2, 2);
        } else {
            canvas.text_centered_bold(glyph, x - 16, 960, 38, WHITE_INK, 2, 2);
            canvas.text_centered_bold(suffix, x + 20, 969, 20, WHITE_INK, 2, 2);
        }
    }
    for (index, (code, glyph, suffix)) in ASDF.iter().enumerate() {
        let x = ASDF_X[index];
        kit::key(canvas, &mut keys, *code, x, 1042, 80, 56, 14, &DARK, "", 20);
        canvas.text_centered_bold(glyph, x - 16, 1042, 38, WHITE_INK, 2, 2);
        canvas.text_centered_bold(suffix, x + 18, 1051, 20, WHITE_INK, 2, 2);
        let (base, exponent) = ASDF_CAPTIONS[index];
        superscript_label(canvas, base, exponent, 22, 14, CAPTION, x, 1009);
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Input,
        81,
        1126,
        80,
        54,
        14,
        &BLUE,
        "",
        20,
    );
    canvas.text_centered_bold("输入法", 81, 1126, 22, WHITE_INK, 2, 1);
    canvas.text_centered("Caps", 81, 1086, 22, CAPTION);
    canvas.text_centered("Shift", 81, 1173, 22, CAPTION);
    for (index, (code, glyph, suffix)) in ZXCV.iter().enumerate() {
        let x = ZXCV_X[index];
        kit::key(canvas, &mut keys, *code, x, 1129, 80, 58, 14, &DARK, "", 20);
        canvas.text_centered_bold(glyph, x - 16, 1129, 38, WHITE_INK, 2, 2);
        if !suffix.is_empty() {
            canvas.text_centered_bold(suffix, x + 18, 1138, 20, WHITE_INK, 2, 2);
        }
        let (symbol, size, y) = ZXCV_CAPTIONS[index];
        canvas.text_centered(symbol, x, y, size, CAPTION);
    }

    // Blue function row.
    for (code, label, x, w, h, radius) in [
        (BbkKey::Zy, "中英符", 79, 80, 58, 18),
        (BbkKey::Help, "帮助", 179, 80, 58, 18),
        (BbkKey::Search, "查找", 276, 80, 58, 18),
        (BbkKey::Insert, "插入", 373, 80, 58, 18),
        (BbkKey::Modify, "修改", 469, 80, 58, 18),
        (BbkKey::Del, "删除", 567, 80, 58, 18),
        (BbkKey::Exit, "跳出", 682, 94, 60, 20),
        (BbkKey::Enter, "输入", 805, 166, 66, -1),
    ] {
        kit::key(
            canvas, &mut keys, code, x, 1216, w, h, radius, &BLUE, "", 20,
        );
        canvas.text_centered_bold(label, x, 1216, 26, WHITE_INK, 2, 1);
    }

    // Blue navigation cluster: single arrows and double-chevron page keys.
    for (code, x, y, w, h, direction, double) in [
        (BbkKey::Up, 952, 1052, 66, 79, (0, -1), false),
        (BbkKey::Left, 890, 1126, 76, 62, (-1, 0), false),
        (BbkKey::Right, 1017, 1126, 76, 62, (1, 0), false),
        (BbkKey::Down, 954, 1204, 66, 80, (0, 1), false),
        (BbkKey::PgUp, 1072, 1052, 64, 76, (0, -1), true),
        (BbkKey::PgDn, 1076, 1204, 66, 80, (0, 1), true),
    ] {
        kit::key(canvas, &mut keys, code, x, y, w, h, -1, &BLUE, "", 20);
        if double {
            canvas.triangle(x, y - 13, 20, direction, WHITE_INK);
            canvas.triangle(x, y + 13, 20, direction, WHITE_INK);
        } else {
            canvas.triangle(x, y, 26, direction, WHITE_INK);
        }
    }

    // Bottom slot.
    canvas.rounded(
        Rect {
            x: 536,
            y: 1300,
            width: 136,
            height: 46,
        },
        12,
        0x00DC_DBDB,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 548,
            y: 1308,
            width: 112,
            height: 30,
        },
        7,
        0x0030_2E30,
        0x0016_1416,
    );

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
