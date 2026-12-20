//! Code-drawn BBK 3988 shell.
//!
//! Coordinates are measured on res/3988.png (2270x2638): a silver clamshell
//! with a black lid bezel, right-hand label column and slot stack, a wide
//! silver hinge barrel, and a silver deck carrying dark letter keys, a
//! yellow-legend command row, a framed navigation cluster and the
//! E-DICTIONARY mark.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2270, 2638);
pub(super) const DEVICE: Rect = Rect {
    x: 3,
    y: 3,
    width: 2264,
    height: 2632,
};
pub(super) const GLASS: Rect = Rect {
    x: 226,
    y: 267,
    width: 1362,
    height: 679,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00D2_D4D8;
const BODY_BOTTOM: u32 = 0x00BC_BEC3;
const BODY_EDGE: u32 = 0x0088_8A90;
const BEZEL_TOP: u32 = 0x002E_2F32;
const BEZEL_BOTTOM: u32 = 0x0014_1517;
const BEZEL_EDGE: u32 = 0x0006_0708;
const GLASS_TOP: u32 = 0x0074_8172;
const GLASS_BOTTOM: u32 = 0x0064_7162;
const HINGE_TOP: u32 = 0x00EC_EDF0;
const HINGE_BOTTOM: u32 = 0x00B0_B2B7;
const DECK_TOP: u32 = 0x00D8_D9DC;
const DECK_BOTTOM: u32 = 0x00C0_C2C6;
const DECK_EDGE: u32 = 0x0092_949A;
const INK: u32 = 0x001C_1D20;
const LABEL: u32 = 0x00E6_E8EC;
const YELLOW: u32 = 0x00E4_B838;

const DARK: Cap = Cap::new(0x0034_3538, 0x0016_1719, 0x0008_090A, 0x00F0_F1F3);
const YELLOW_KEY: Cap = Cap::new(0x0032_3336, 0x0016_1719, 0x0008_090A, 0x00E8_BC3A);

const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "习语", "同反", "用法", "书签", "反查", "存词", "发音",
];
const NUMBER_X: [i32; 10] = [367, 540, 712, 882, 1050, 1222, 1392, 1561, 1730, 1902];

const QWERTY: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Q, "Q", "Ac"),
    (BbkKey::W, "W", "c"),
    (BbkKey::E, "E", "+/-"),
    (BbkKey::R, "R", "%"),
    (BbkKey::T, "T", "·"),
    (BbkKey::Y, "Y", "+"),
    (BbkKey::U, "U", "-"),
    (BbkKey::I, "I", "×"),
    (BbkKey::O, "O", "÷"),
    (BbkKey::P, "P", "="),
];
const QWERTY_CAPTIONS: [&str; 10] = [
    "sin⁻¹", "cos⁻¹", "tan⁻¹", "Hyp", "10ˣ", "eˣ", "x√y", "x²", "x!", "",
];
const QWERTY_X: [i32; 10] = [193, 403, 613, 823, 1033, 1242, 1450, 1659, 1869, 2077];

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
const ASDF_CAPTIONS: [&str; 9] = [")", ",", ".", "—", "/", "?", "*", "O/II", "Caps"];
const ASDF_X: [i32; 9] = [295, 507, 718, 928, 1138, 1348, 1557, 1768, 1979];

const ZXCV: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ")"),
    (BbkKey::C, "C", ","),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M-"),
    (BbkKey::N, "N", "Mc"),
    (BbkKey::M, "M", "MR"),
    (BbkKey::Space, "空格", "Exp"),
    (BbkKey::Input, "输入法", ""),
    (BbkKey::Ce, "中英符", ""),
];
const ZXCV_X: [i32; 10] = [188, 401, 613, 823, 1034, 1244, 1455, 1665, 1876, 2088];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 100, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Brand and model at the top of the lid.
    canvas.text_centered_bold("步步高", 390, 122, 70, 0x001A_1B1F, 3, 2);
    canvas.text_centered_bold("朗文 3988", 810, 122, 48, 0x0024_2528, 2, 2);

    // Black bezel, glass, label column and digits.
    let bezel = Rect {
        x: 140,
        y: 196,
        width: 1604,
        height: 837,
    };
    canvas.rounded_vgrad(bezel, 40, BEZEL_TOP, BEZEL_BOTTOM);
    canvas.rounded_ring(bezel, 40, 5, BEZEL_EDGE);
    canvas.rounded_vgrad(GLASS, 18, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(GLASS, 18, 5, 0x002A_2E29);
    for (index, label) in ["释义", "例句", "例证", "习语", "同反", "用法"]
        .iter()
        .enumerate()
    {
        kit::text(canvas, label, 1668, 320 + index as i32 * 106, 32, LABEL);
    }
    for index in 0..10 {
        let label = if index == 9 {
            "0".to_string()
        } else {
            (index + 1).to_string()
        };
        kit::text(canvas, &label, 470 + index * 138, 995, 44, LABEL);
    }

    // Right-hand slot stack: six dark bars and five outlined slots.
    for (index, width) in [284, 258, 186, 333, 250, 258].iter().enumerate() {
        canvas.rounded(
            Rect {
                x: 1808,
                y: 328 + index * 58,
                width: *width as usize,
                height: 26,
            },
            13,
            0x001A_1B1E,
        );
    }
    for index in 0..5 {
        let slot = Rect {
            x: 1808,
            y: 740 + index * 62,
            width: 280 - index * 20,
            height: 34,
        };
        canvas.rounded(slot, 12, 0x0080_8288);
        canvas.rounded(
            Rect {
                x: slot.x + 5,
                y: slot.y + 5,
                width: slot.width.saturating_sub(10),
                height: slot.height.saturating_sub(10),
            },
            8,
            0x00D6_D7DA,
        );
    }

    // Wide silver hinge barrel with dark seam lines.
    let hinge = Rect {
        x: 34,
        y: 1072,
        width: 2202,
        height: 300,
    };
    canvas.rounded_vgrad(hinge, 80, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 80, 5, 0x006E_7076);
    canvas.rounded(
        Rect {
            x: 70,
            y: 1100,
            width: 2130,
            height: 30,
        },
        15,
        0x0056_585D,
    );
    canvas.rounded(
        Rect {
            x: 70,
            y: 1320,
            width: 2130,
            height: 26,
        },
        13,
        0x0046_484D,
    );
    canvas.rounded(
        Rect {
            x: 90,
            y: 1150,
            width: 2090,
            height: 150,
        },
        75,
        0x00DC_DDE0,
    );

    // Silver deck.
    let deck = Rect {
        x: 20,
        y: 1380,
        width: 2230,
        height: 1228,
    };
    canvas.rounded_vgrad(deck, 40, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 40, 4, DECK_EDGE);

    // Power key.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        160,
        1540,
        104,
        103,
        -1,
        &DARK,
        "",
        20,
    );
    canvas.ellipse_ring(160, 1542, 26, 26, 6, 0x00F0_F1F3);
    canvas.rounded(
        Rect {
            x: 156,
            y: 1512,
            width: 8,
            height: 28,
        },
        4,
        0x00F0_F1F3,
    );

    // Row 1: white-on-dark number/caption keys.
    for index in 0..10 {
        let x = NUMBER_X[index];
        kit::key(
            canvas,
            &mut keys,
            digit_key(index),
            x,
            1538,
            146,
            92,
            34,
            &DARK,
            "",
            20,
        );
        let number = if index == 9 {
            "0".to_string()
        } else {
            (index + 1).to_string()
        };
        canvas.text_centered_bold(&number, x - 38, 1534, 38, 0x00F0_F1F3, 2, 2);
        canvas.text_centered_bold(NUMBER_LABELS[index], x + 18, 1534, 26, 0x00F0_F1F3, 2, 2);
    }

    // QWERTY row.
    for (index, (code, glyph, suffix)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1709, 174, 132, 40, &DARK, "", 24,
        );
        canvas.text_centered_bold(glyph, x - 30, 1702, 54, 0x00F0_F1F3, 2, 2);
        canvas.text_centered(suffix, x + 30, 1722, 26, 0x00F0_F1F3);
        kit::text(canvas, QWERTY_CAPTIONS[index], x, 1794, 26, INK);
    }

    // ASDF row.
    for (index, (code, glyph, suffix)) in ASDF.iter().enumerate() {
        let x = ASDF_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1893, 174, 136, 40, &DARK, "", 24,
        );
        canvas.text_centered_bold(glyph, x - 30, 1886, 54, 0x00F0_F1F3, 2, 2);
        canvas.text_centered(suffix, x + 30, 1906, 26, 0x00F0_F1F3);
        kit::text(canvas, ASDF_CAPTIONS[index], x, 1982, 26, INK);
    }
    kit::text(canvas, "帮助", 2090, 1982, 26, INK);

    // ZXCV row.
    for (index, (code, glyph, suffix)) in ZXCV.iter().enumerate() {
        let x = ZXCV_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 2085, 176, 138, 40, &DARK, "", 24,
        );
        if suffix.is_empty() {
            canvas.text_centered_bold(glyph, x, 2078, 36, 0x00F0_F1F3, 2, 2);
        } else if *glyph == "空格" {
            canvas.text_centered_bold(glyph, x, 2066, 34, 0x00F0_F1F3, 2, 2);
            canvas.text_centered(suffix, x, 2100, 24, 0x00F0_F1F3);
        } else {
            canvas.text_centered_bold(glyph, x - 30, 2078, 54, 0x00F0_F1F3, 2, 2);
            canvas.text_centered(suffix, x + 30, 2098, 26, 0x00F0_F1F3);
        }
    }

    // Yellow-legend command row.
    let command = [
        (BbkKey::Zy, "Shift"),
        (BbkKey::HomeMenu, "目录"),
        (BbkKey::Download, "下载"),
        (BbkKey::Dlg, "朗文"),
        (BbkKey::EcSw, "新英汉"),
        (BbkKey::Exit, "跳出"),
        (BbkKey::Enter, "输入"),
    ];
    for (index, (code, label)) in command.iter().enumerate() {
        let x = [174, 353, 529, 706, 882, 1057, 1258][index];
        let width = if index == 6 { 197 } else { 150 };
        kit::key(
            canvas,
            &mut keys,
            *code,
            x,
            2273,
            width,
            106,
            34,
            &YELLOW_KEY,
            "",
            20,
        );
        canvas.text_centered_bold(label, x, 2269, 38, YELLOW, 2, 2);
    }

    // Framed navigation cluster.
    let frame = Rect {
        x: 1470,
        y: 2188,
        width: 440,
        height: 292,
    };
    canvas.rounded_vgrad(frame, 54, 0x00E8_E9EC, 0x00B8_BAC0);
    canvas.rounded_ring(frame, 54, 5, 0x0070_7278);
    for (code, x, y, w, h, direction) in [
        (BbkKey::Up, 1680, 2272, 210, 95, (0, -1)),
        (BbkKey::Down, 1682, 2405, 215, 100, (0, 1)),
        (BbkKey::Left, 1520, 2340, 100, 240, (-1, 0)),
        (BbkKey::Right, 1868, 2340, 90, 240, (1, 0)),
    ] {
        kit::key(canvas, &mut keys, code, x, y, w, h, 30, &DARK, "", 20);
        canvas.triangle(x, y, 26, direction, YELLOW);
    }
    kit::text(canvas, "修改", 1680, 2152, 30, INK);
    kit::text(canvas, "删除", 1450, 2340, 28, INK);
    kit::text(canvas, "插入", 1972, 2340, 28, INK);
    kit::text(canvas, "查找", 1680, 2510, 30, INK);

    // Side arrow keys with hollow yellow triangles.
    for (code, x, y, w, h, direction) in [
        (BbkKey::PgUp, 2098, 2275, 164, 109, (0, -1)),
        (BbkKey::PgDn, 2100, 2418, 164, 111, (0, 1)),
    ] {
        kit::key(canvas, &mut keys, code, x, y, w, h, 28, &DARK, "", 20);
        let (dx, dy) = direction;
        let size = 28;
        let tip = (x + dx * size, y + dy * size);
        let base_x = x - dx * size * 55 / 100;
        let base_y = y - dy * size * 55 / 100;
        let (px, py) = (-dy, dx);
        let spread = size * 85 / 100;
        canvas.poly(
            &[
                tip,
                (base_x + px * spread, base_y + py * spread),
                (base_x - px * spread, base_y - py * spread),
            ],
            YELLOW,
        );
        canvas.ellipse(x, y, 7, 7, 0x0024_2528);
    }

    // E-DICTIONARY mark and bottom latch.
    for row in 0..3 {
        canvas.rounded(
            Rect {
                x: 112,
                y: 2420 + row * 26,
                width: 90 - row * 16,
                height: 12,
            },
            6,
            INK,
        );
    }
    canvas.triangle(210, 2460, 18, (1, 0), INK);
    kit::text(canvas, "E-DICTIONARY", 430, 2452, 34, INK);
    canvas.rounded_vgrad(
        Rect {
            x: 1010,
            y: 2540,
            width: 230,
            height: 64,
        },
        32,
        0x0030_3134,
        0x000E_0F11,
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
