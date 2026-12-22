//! Code-drawn BBK 4668 shell.
//!
//! Coordinates are measured on res/4668.png (2078x2515): a cream clamshell
//! with a silver lid frame around a 159x96 monochrome panel, a cream hinge
//! barrel, and a cream deck with white caption keys, dark letter keys, a
//! dark command row, round EXIT / oval ENTER keys, an oval navigation
//! cluster, side arrow keys and the E-DICTIONARY mark.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2078, 2515);
pub(super) const DEVICE: Rect = Rect {
    x: 3,
    y: 0,
    width: 2073,
    height: 2513,
};
pub(super) const GLASS: Rect = Rect {
    x: 310,
    y: 219,
    width: 1484,
    height: 677,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00E3_DED6;
const BODY_BOTTOM: u32 = 0x00D8_D2C8;
const BODY_EDGE: u32 = 0x00A2_9C94;
const LID_TOP: u32 = 0x00BE_C3C7;
const LID_BOTTOM: u32 = 0x00A8_AEB4;
const LID_EDGE: u32 = 0x0078_7E84;
const GLASS_TOP: u32 = 0x006A_746C;
const GLASS_BOTTOM: u32 = 0x0058_625B;
const GLASS_EDGE: u32 = 0x001C_201C;
const HINGE_TOP: u32 = 0x00F6_F1E7;
const HINGE_BOTTOM: u32 = 0x00B0_A898;
const HINGE_EDGE: u32 = 0x0084_7C6E;
const DECK_TOP: u32 = 0x00E6_E2DB;
const DECK_BOTTOM: u32 = 0x00DA_D5CD;
const DECK_EDGE: u32 = 0x00A0_9A92;
const INK: u32 = 0x0024_2528;
const WHITE_INK: u32 = 0x00F6_F6F4;

const WHITE: Cap = Cap::new(0x00F0_ECE2, 0x00D8_D2C6, 0x0090_8A80, 0x001E_1C1A);
const DARK: Cap = Cap::new(0x00A8_A8A4, 0x0080_807C, 0x0038_3836, 0x00F6_F6F4);
const DARK_ROW: Cap = Cap::new(0x0044_4446, 0x0028_2A2C, 0x0010_1214, 0x00F2_F2F4);
const SILVER: Cap = Cap::new(0x00E4_E0D8, 0x00B4_B0A8, 0x0060_5C54, 0x0024_2422);

const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "习语", "同反", "用法", "书签", "反查", "答案", "存词",
];
const NUMBER_X: [i32; 10] = [371, 542, 714, 885, 1056, 1227, 1398, 1570, 1742, 1914];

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
const QWERTY_X: [i32; 10] = [217, 408, 596, 783, 970, 1155, 1343, 1531, 1719, 1906];

const ASDF: [(BbkKey, &str, &str); 10] = [
    (BbkKey::A, "A", "sin"),
    (BbkKey::S, "S", "cos"),
    (BbkKey::D, "D", "tan"),
    (BbkKey::F, "F", "1/x"),
    (BbkKey::G, "G", "log"),
    (BbkKey::H, "H", "ln"),
    (BbkKey::J, "J", "xʸ"),
    (BbkKey::K, "K", "√"),
    (BbkKey::L, "L", "π"),
    (BbkKey::Zy, "Shift", ""),
];
const ASDF_CAPTIONS: [&str; 9] = [")", ",", ".", "—", "/", "?", "*", "O/II", "Caps"];
const ASDF_X: [i32; 10] = [218, 409, 596, 783, 970, 1157, 1344, 1532, 1721, 1909];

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
const ZXCV_X: [i32; 10] = [217, 409, 596, 783, 970, 1157, 1345, 1532, 1722, 1909];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(
        canvas,
        Rect {
            x: 60,
            y: 0,
            width: 2002,
            height: 2508,
        },
        84,
        BODY_TOP,
        BODY_BOTTOM,
        BODY_EDGE,
    );

    // Top latch tab.
    let latch = Rect {
        x: 997,
        y: 0,
        width: 122,
        height: 74,
    };
    canvas.rounded_vgrad(latch, 20, 0x00F8_F4EE, 0x00C6_C0B6);
    canvas.rounded_ring(latch, 20, 3, 0x007A_7268);
    canvas.rounded(
        Rect {
            x: 984,
            y: 64,
            width: 148,
            height: 12,
        },
        6,
        0x0060_584C,
    );

    // Silver lid frame and glass.
    let lid = Rect {
        x: 186,
        y: 112,
        width: 1759,
        height: 925,
    };
    canvas.rounded_vgrad(lid, 34, LID_TOP, LID_BOTTOM);
    canvas.rounded_ring(lid, 34, 5, LID_EDGE);
    canvas.rounded_vgrad(GLASS, 18, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(GLASS, 18, 6, GLASS_EDGE);
    for (index, label) in [
        "释义", "例句", "例证", "习语", "复合", "派生", "用法", "同反",
    ]
    .iter()
    .enumerate()
    {
        kit::text(canvas, label, 1878, 250 + index as i32 * 86, 30, INK);
    }
    canvas.text_centered_bold("步步高", 1065, 955, 78, 0x001E_1F22, 3, 2);

    // Cream hinge barrel with its end-cap seams and top groove.
    let hinge = Rect {
        x: 46,
        y: 1074,
        width: 2029,
        height: 272,
    };
    canvas.rounded_vgrad(hinge, 46, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 46, 4, HINGE_EDGE);
    canvas.rounded(
        Rect {
            x: 150,
            y: 1076,
            width: 1740,
            height: 14,
        },
        7,
        0x006A_6052,
    );
    canvas.rounded(
        Rect {
            x: 113,
            y: 1084,
            width: 8,
            height: 250,
        },
        4,
        0x0092_8676,
    );
    canvas.rounded(
        Rect {
            x: 1999,
            y: 1084,
            width: 8,
            height: 250,
        },
        4,
        0x0092_8676,
    );

    // Cream deck.
    let deck = Rect {
        x: 60,
        y: 1352,
        width: 2002,
        height: 1155,
    };
    canvas.rounded_vgrad(deck, 54, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 54, 4, DECK_EDGE);
    canvas.rounded(
        Rect {
            x: 80,
            y: 1352,
            width: 1962,
            height: 14,
        },
        7,
        0x00B0_A89C,
    );
    canvas.rounded(
        Rect {
            x: 70,
            y: 2484,
            width: 1982,
            height: 24,
        },
        12,
        0x00C6_C0B6,
    );

    // Bottom-left strap hook.
    canvas.rounded_ring(
        Rect {
            x: 5,
            y: 2392,
            width: 88,
            height: 114,
        },
        42,
        16,
        0x009C_9A98,
    );
    canvas.rounded_ring(
        Rect {
            x: 9,
            y: 2396,
            width: 80,
            height: 106,
        },
        40,
        5,
        0x00E0_DEDC,
    );

    // Power key.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        206,
        1429,
        100,
        86,
        -1,
        &WHITE,
        "",
        20,
    );
    canvas.ellipse_ring(206, 1432, 26, 26, 6, INK);
    canvas.rounded(
        Rect {
            x: 202,
            y: 1402,
            width: 8,
            height: 28,
        },
        4,
        INK,
    );

    // Top row of white caption keys.
    for index in 0..10 {
        let x = NUMBER_X[index];
        kit::key(
            canvas,
            &mut keys,
            digit_key(index),
            x,
            1440,
            130,
            84,
            32,
            &WHITE,
            "",
            20,
        );
        let number = if index == 9 {
            "0".to_string()
        } else {
            (index + 1).to_string()
        };
        canvas.text_centered_bold(&number, x - 38, 1436, 34, INK, 2, 2);
        canvas.text_centered_bold(NUMBER_LABELS[index], x + 18, 1436, 26, INK, 2, 2);
    }

    // QWERTY row.
    for (index, (code, glyph, suffix)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1584, 148, 98, 32, &DARK, "", 24,
        );
        canvas.text_centered_bold(glyph, x - 30, 1582, 52, WHITE_INK, 2, 2);
        canvas.text_centered(suffix, x + 30, 1598, 24, WHITE_INK);
        canvas.text_centered(QWERTY_CAPTIONS[index], x, 1664, 26, INK);
    }

    // ASDF row plus Shift.
    for (index, (code, glyph, suffix)) in ASDF.iter().enumerate() {
        let x = ASDF_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1741, 148, 98, 32, &DARK, "", 24,
        );
        if suffix.is_empty() {
            canvas.text_centered_bold(glyph, x, 1739, 42, WHITE_INK, 2, 2);
        } else {
            canvas.text_centered_bold(glyph, x - 30, 1739, 52, WHITE_INK, 2, 2);
            canvas.text_centered(suffix, x + 30, 1755, 24, WHITE_INK);
        }
        if index < ASDF_CAPTIONS.len() {
            canvas.text_centered(ASDF_CAPTIONS[index], x, 1820, 26, INK);
        }
    }
    canvas.text_centered("帮助", 1909, 1820, 26, INK);

    // ZXCV row.
    for (index, (code, glyph, suffix)) in ZXCV.iter().enumerate() {
        let x = ZXCV_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1905, 148, 98, 32, &DARK, "", 24,
        );
        if suffix.is_empty() {
            canvas.text_centered_bold(glyph, x, 1903, 38, WHITE_INK, 2, 2);
        } else if *glyph == "空格" {
            canvas.text_centered_bold(glyph, x, 1891, 32, WHITE_INK, 2, 2);
            canvas.text_centered(suffix, x, 1925, 22, WHITE_INK);
        } else {
            canvas.text_centered_bold(glyph, x - 30, 1903, 52, WHITE_INK, 2, 2);
            canvas.text_centered(suffix, x + 30, 1919, 24, WHITE_INK);
        }
    }

    // Dark command row.
    let command = [
        (BbkKey::HomeMenu, "目录"),
        (BbkKey::Dlg, "双解"),
        (BbkKey::EcSw, "十万"),
        (BbkKey::Key4, "四级"),
        (BbkKey::Key6, "六级"),
        (BbkKey::Modify, "考研"),
        (BbkKey::Spk, "口语"),
        (BbkKey::Download, "下载"),
    ];
    for (index, (code, label)) in command.iter().enumerate() {
        let x = [273, 500, 728, 956, 1182, 1408, 1640, 1874][index];
        kit::key(
            canvas, &mut keys, *code, x, 2041, 166, 84, 30, &DARK_ROW, "", 20,
        );
        canvas.text_centered_bold(label, x, 2037, 38, WHITE_INK, 2, 2);
    }

    // E-DICTIONARY mark.
    for row in 0..3 {
        canvas.rounded(
            Rect {
                x: 155,
                y: 2210 + row * 24,
                width: 96 - row * 18,
                height: 12,
            },
            6,
            INK,
        );
    }
    canvas.triangle(250, 2242, 16, (1, 0), INK);
    canvas.text_centered_bold("E-DICTIONARY", 470, 2244, 34, INK, 2, 2);

    // Round EXIT, oval ENTER and the oval navigation cluster.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        782,
        2272,
        118,
        118,
        -1,
        &SILVER,
        "",
        28,
    );
    canvas.text_centered_bold("EXIT", 782, 2272, 30, INK, 2, 2);
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        1053,
        2273,
        282,
        144,
        -1,
        &SILVER,
        "",
        38,
    );
    canvas.text_centered_bold("ENTER", 1053, 2273, 40, INK, 2, 2);

    canvas.ellipse_vgrad(1463, 2273, 207, 137, 0x00EC_E8E2, 0x00B4_B2AE);
    canvas.ellipse_ring(1463, 2273, 207, 137, 6, 0x0060_5E5C);
    canvas.ellipse_ring(1463, 2273, 184, 114, 4, 0x00A0_9E9C);
    for (code, x, y, w, h, direction) in [
        (BbkKey::Up, 1476, 2168, 110, 84, (0, -1)),
        (BbkKey::Down, 1476, 2378, 110, 84, (0, 1)),
        (BbkKey::Left, 1299, 2270, 70, 70, (-1, 0)),
        (BbkKey::Right, 1650, 2270, 70, 70, (1, 0)),
    ] {
        add_key(&mut keys, code, x, y, w, h);
        canvas.triangle(x, y, 28, direction, INK);
    }
    canvas.text_centered_bold("修改", 1476, 2203, 28, INK, 2, 2);
    canvas.text_centered_bold("删除", 1385, 2272, 26, INK, 2, 2);
    canvas.text_centered_bold("插入", 1598, 2272, 26, INK, 2, 2);
    canvas.text_centered_bold("查找", 1476, 2338, 28, INK, 2, 2);

    // Right-hand side arrow keys with double chevrons.
    for (code, x, y, direction) in [
        (BbkKey::PgUp, 1878, 2196, (0, -1)),
        (BbkKey::PgDn, 1880, 2366, (0, 1)),
    ] {
        kit::key(canvas, &mut keys, code, x, y, 140, 104, 24, &SILVER, "", 20);
        canvas.triangle(x, y - 16, 24, direction, INK);
        canvas.triangle(x, y + 16, 24, direction, INK);
    }

    // Bottom slot with its silver lip.
    canvas.rounded(
        Rect {
            x: 915,
            y: 2446,
            width: 196,
            height: 28,
        },
        9,
        0x00D2_CCC2,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 953,
            y: 2410,
            width: 162,
            height: 44,
        },
        8,
        0x0060_5E5C,
        0x0024_2220,
    );
    keys
}

fn add_key(keys: &mut Vec<KeyRegion>, key: BbkKey, x: i32, y: i32, w: i32, h: i32) {
    keys.push(KeyRegion {
        key,
        code: key as u8,
        rect: Rect {
            x: (x - w / 2).max(0) as usize,
            y: (y - h / 2).max(0) as usize,
            width: w.max(1) as usize,
            height: h.max(1) as usize,
        },
    });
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
