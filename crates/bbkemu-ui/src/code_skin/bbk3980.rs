//! Code-drawn BBK 3980 shell.
//!
//! Coordinates are measured on res/3980.png (2322x2568): a black clamshell
//! with a ribbed silver lid face around a 159x96 monochrome panel, printed
//! wordmarks and digits, a black hinge barrel with grey end caps, and a
//! silver deck with a speaker grid, black/red round command keys, a black
//! navigation cluster and four rows of white capsule keys.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2322, 2568);
pub(super) const DEVICE: Rect = Rect {
    x: 2,
    y: 2,
    width: 2318,
    height: 2563,
};
pub(super) const GLASS: Rect = Rect {
    x: 243,
    y: 186,
    width: 1836,
    height: 771,
};
pub(super) const COLOUR: bool = false;

const OUTER_TOP: u32 = 0x002C_2D30;
const OUTER_BOTTOM: u32 = 0x000D_0E10;
const OUTER_EDGE: u32 = 0x0005_0607;
const LID_TOP: u32 = 0x00D0_D1D4;
const LID_BOTTOM: u32 = 0x00BC_BEC2;
const LID_EDGE: u32 = 0x008E_9096;
const GLASS_TOP: u32 = 0x0086_9187;
const GLASS_BOTTOM: u32 = 0x0074_8076;
const GLASS_EDGE: u32 = 0x0028_2E28;
const HINGE_TOP: u32 = 0x002C_2D30;
const HINGE_BOTTOM: u32 = 0x0008_090B;
const DECK_TOP: u32 = 0x00CC_CDD0;
const DECK_BOTTOM: u32 = 0x00B2_B4B8;
const DECK_EDGE: u32 = 0x0094_969C;
const INK: u32 = 0x001C_1D20;
const DOT: u32 = 0x0014_1517;

const WHITE: Cap = Cap::new(0x00E8_E8EA, 0x00C6_C7CB, 0x0080_8288, 0x001C_1D20);
const DARK: Cap = Cap::new(0x0034_3539, 0x0014_1518, 0x0008_090B, 0x00F2_F2F4);
const RED: Cap = Cap::new(0x00DE_3838, 0x00B4_2024, 0x0068_1012, 0x00FF_FFFF);

const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "反义", "片语", "句型", "用法", "反查", "发音", "",
];
const NUMBER_X: [i32; 10] = [186, 406, 626, 844, 1057, 1271, 1486, 1705, 1924, 2141];

const QWERTY: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Q, "Q", "Ac"),
    (BbkKey::W, "W", "C"),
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
    "Sin⁻¹", "Cos⁻¹", "tan⁻¹", "hyp", "10ˣ", "eˣ", "x√y", "x²", "x!", "Caps",
];
const QWERTY_X: [i32; 10] = [186, 404, 623, 843, 1057, 1273, 1489, 1708, 1925, 2143];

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
    (BbkKey::Space, "空格", "="),
];
const ASDF_CAPTIONS: [&str; 9] = ["帮助", "O/II", ",", ".", "—", "/", "?", "*", ""];
const ASDF_X: [i32; 10] = [186, 410, 629, 844, 1059, 1277, 1493, 1711, 1928, 2144];

const ZXCV: [(BbkKey, &str, &str); 7] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ")"),
    (BbkKey::C, "C", ","),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M-"),
    (BbkKey::N, "N", "Mc"),
    (BbkKey::M, "M", "MR"),
];
const ZXCV_X: [i32; 7] = [410, 629, 842, 1061, 1280, 1499, 1722];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 56, OUTER_TOP, OUTER_BOTTOM, OUTER_EDGE);

    // Ribbed silver lid face.
    let lid = Rect {
        x: 54,
        y: 66,
        width: 2214,
        height: 1104,
    };
    canvas.rounded_vgrad(lid, 30, LID_TOP, LID_BOTTOM);
    canvas.rounded_ring(lid, 30, 4, LID_EDGE);
    for y in (100..1150).step_by(14) {
        canvas.fill(
            Rect {
                x: 62,
                y: y as usize,
                width: 2198,
                height: 2,
            },
            0x00B2_B4B8,
        );
    }

    // Glass and printed wordmarks.
    canvas.rounded_vgrad(GLASS, 20, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(GLASS, 20, 6, GLASS_EDGE);
    kit::text(canvas, "Http://www.eebbk.com", 1810, 118, 40, 0x0022_2326);
    kit::text(canvas, "朗文", 150, 1082, 44, INK);
    kit::text(canvas, "3980", 300, 1082, 44, 0x00C6_2525);
    canvas.text_centered_bold("步步高", 1110, 1082, 78, 0x001B_3E9C, 3, 2);
    canvas.text_centered_bold("黄冈宝典", 1930, 1082, 56, 0x001E_1F21, 2, 2);
    for index in 1..=9 {
        kit::text(
            canvas,
            &index.to_string(),
            640 + (index - 1) * 125,
            988,
            40,
            INK,
        );
    }

    // Black hinge barrel with grey end caps.
    let hinge = Rect {
        x: 34,
        y: 1180,
        width: 2252,
        height: 164,
    };
    canvas.rounded_vgrad(hinge, 72, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 72, 4, 0x0004_0506);
    for x in [64, 1980] {
        let cap = Rect {
            x,
            y: 1186,
            width: 276,
            height: 152,
        };
        canvas.rounded_vgrad(cap, 64, 0x004A_4B4F, 0x0020_2124);
        canvas.rounded_ring(cap, 64, 4, 0x0012_1315);
    }

    // Silver deck.
    let deck = Rect {
        x: 18,
        y: 1340,
        width: 2286,
        height: 1206,
    };
    canvas.rounded_vgrad(deck, 42, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 42, 4, DECK_EDGE);

    // Speaker perforation grid.
    for row in 0..6 {
        let y = 1408 + row * 42;
        for col in 0..9 {
            let x = 969 + col * 49;
            let dx = (x - 1170) as f32 / 260.0;
            let dy = (y - 1510) as f32 / 150.0;
            if dx * dx + dy * dy > 1.0 {
                continue;
            }
            canvas.ellipse(x, y, 12, 12, DOT);
        }
    }

    // Round command keys: red power, dark blue/black function keys.
    let command = [
        (BbkKey::OnOff, "开关", 204, 1531, 171, 104, &RED),
        (BbkKey::Dlg, "双解", 423, 1530, 168, 105, &DARK),
        (BbkKey::EcSw, "通讯", 643, 1528, 170, 102, &DARK),
        (BbkKey::HomeMenu, "目录", 204, 1678, 172, 108, &DARK),
        (BbkKey::Zy, "Shift", 424, 1677, 170, 109, &DARK),
        (BbkKey::Input, "输入法", 645, 1677, 174, 107, &DARK),
    ];
    for (code, label, x, y, w, h, look) in command {
        kit::key(canvas, &mut keys, code, x, y, w, h, -1, look, label, 28);
    }
    kit::text(canvas, "汉英", 423, 1444, 28, INK);
    kit::text(canvas, "游戏", 643, 1444, 28, INK);
    kit::text(canvas, "中英符", 645, 1598, 28, INK);

    // Navigation cluster.
    let nav = [
        (BbkKey::Modify, 1761, 1465, 144, 120, (0, -1)),
        (BbkKey::Del, 1634, 1575, 146, 134, (-1, 0)),
        (BbkKey::Insert, 1888, 1576, 140, 128, (1, 0)),
        (BbkKey::Search, 1765, 1684, 150, 118, (0, 1)),
        (BbkKey::Up, 2124, 1487, 159, 138, (0, -1)),
        (BbkKey::Down, 2130, 1671, 159, 147, (0, 1)),
    ];
    for (code, x, y, w, h, direction) in nav {
        kit::key(canvas, &mut keys, code, x, y, w, h, -1, &DARK, "", 20);
        canvas.triangle(x, y, 28, direction, 0x00FF_FFFF);
    }
    kit::text(canvas, "修改", 1761, 1376, 26, INK);
    kit::text(canvas, "删除", 1496, 1540, 26, INK);
    kit::text(canvas, "插入", 2008, 1540, 26, INK);
    kit::text(canvas, "查找", 1765, 1782, 26, INK);

    // Number/caption row.
    for index in 0..10 {
        let x = NUMBER_X[index];
        kit::key(
            canvas,
            &mut keys,
            digit_key(index),
            x,
            1835,
            166,
            83,
            38,
            &WHITE,
            "",
            20,
        );
        let number = if index == 9 {
            "0".to_string()
        } else {
            (index + 1).to_string()
        };
        canvas.text_centered_bold(&number, x - 42, 1831, 40, INK, 2, 2);
        if !NUMBER_LABELS[index].is_empty() {
            canvas.text_centered_bold(NUMBER_LABELS[index], x + 18, 1831, 28, INK, 2, 2);
        }
    }

    // QWERTY row.
    for (index, (code, glyph, suffix)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1985, 166, 86, 38, &WHITE, "", 24,
        );
        canvas.text_centered_bold(glyph, x - 28, 1981, 44, INK, 2, 2);
        canvas.text_centered(suffix, x + 30, 1993, 24, INK);
        kit::text(canvas, QWERTY_CAPTIONS[index], x, 2052, 24, INK);
    }

    // ASDF row.
    for (index, (code, glyph, suffix)) in ASDF.iter().enumerate() {
        let x = ASDF_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 2147, 166, 89, 38, &WHITE, "", 24,
        );
        if *glyph == "空格" {
            canvas.text_centered_bold(glyph, x - 4, 2143, 36, INK, 2, 2);
            canvas.text_centered(suffix, x + 44, 2149, 24, INK);
        } else {
            canvas.text_centered_bold(glyph, x - 28, 2143, 44, INK, 2, 2);
            canvas.text_centered(suffix, x + 30, 2155, 24, INK);
        }
        if index < ASDF_CAPTIONS.len() && !ASDF_CAPTIONS[index].is_empty() {
            kit::text(canvas, ASDF_CAPTIONS[index], x, 2214, 24, INK);
        }
    }

    // ZXCV row and wide Enter key.
    for (index, (code, glyph, suffix)) in ZXCV.iter().enumerate() {
        let x = ZXCV_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 2324, 166, 90, 38, &WHITE, "", 24,
        );
        canvas.text_centered_bold(glyph, x - 28, 2320, 44, INK, 2, 2);
        canvas.text_centered(suffix, x + 30, 2332, 24, INK);
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        2067,
        2324,
        331,
        89,
        42,
        &WHITE,
        "输 入",
        40,
    );

    // Bottom latch slot.
    canvas.rounded_vgrad(
        Rect {
            x: 1040,
            y: 2450,
            width: 230,
            height: 66,
        },
        33,
        0x002C_2D30,
        0x000C_0D0F,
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
