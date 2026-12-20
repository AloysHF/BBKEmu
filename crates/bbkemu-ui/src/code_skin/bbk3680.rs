//! Code-drawn BBK 3680 shell.
//!
//! Coordinates are measured on res/3680.png (2292x2530): a navy clamshell
//! with a silver lid face around a dark 159x96 monochrome panel, a navy band
//! carrying the brand and model, a dark hinge barrel, and a silver deck with
//! a speaker grid, blue/red round command keys, a blue navigation cluster and
//! four rows of white capsule keys.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2292, 2530);
pub(super) const DEVICE: Rect = Rect {
    x: 2,
    y: 1,
    width: 2288,
    height: 2526,
};
pub(super) const GLASS: Rect = Rect {
    x: 317,
    y: 183,
    width: 1658,
    height: 713,
};
pub(super) const COLOUR: bool = false;

const NAVY_TOP: u32 = 0x002A_3D6E;
const NAVY_BOTTOM: u32 = 0x000C_1A40;
const NAVY_EDGE: u32 = 0x0005_0D22;
const LID_TOP: u32 = 0x00E2_E3E6;
const LID_BOTTOM: u32 = 0x00CE_D0D4;
const LID_EDGE: u32 = 0x0092_959B;
const GLASS_TOP: u32 = 0x003A_463E;
const GLASS_BOTTOM: u32 = 0x002C_3730;
const GLASS_EDGE: u32 = 0x0012_1714;
const HINGE_TOP: u32 = 0x002E_3D68;
const HINGE_BOTTOM: u32 = 0x0008_1128;
const DECK_TOP: u32 = 0x00E4_E5E8;
const DECK_BOTTOM: u32 = 0x00C8_CACE;
const DECK_EDGE: u32 = 0x0098_9A9F;
const INK: u32 = 0x001C_1D20;
const DOT: u32 = 0x0018_191C;
const BRAND: u32 = 0x00F2_F3F5;

const WHITE: Cap = Cap::new(0x00F6_F6F8, 0x00D6_D7DB, 0x0084_868C, 0x001C_1D20);
const BLUE: Cap = Cap::new(0x003F_7BD6, 0x001B_4F9E, 0x000D_2A5C, 0x00FF_FFFF);
const RED: Cap = Cap::new(0x00E0_4A40, 0x00B8_2B22, 0x006E_1610, 0x00FF_FFFF);

const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "反义", "片语", "句型", "用法", "反查", "发音", "",
];
const NUMBER_X: [i32; 10] = [174, 392, 611, 829, 1042, 1256, 1472, 1688, 1903, 2122];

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
const QWERTY_X: [i32; 10] = [168, 390, 611, 829, 1045, 1260, 1474, 1691, 1911, 2130];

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
const ASDF_X: [i32; 10] = [167, 391, 612, 830, 1043, 1260, 1476, 1693, 1912, 2133];

const ZXCV: [(BbkKey, &str, &str); 7] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ")"),
    (BbkKey::C, "C", ","),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M-"),
    (BbkKey::N, "N", "Mc"),
    (BbkKey::M, "M", "MR"),
];
const ZXCV_X: [i32; 7] = [393, 612, 828, 1042, 1257, 1475, 1700];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 54, NAVY_TOP, NAVY_BOTTOM, NAVY_EDGE);

    // Top latch.
    canvas.rounded_vgrad(
        Rect {
            x: 1040,
            y: 0,
            width: 150,
            height: 78,
        },
        22,
        0x0030_426F,
        0x000D_1938,
    );

    // Silver lid face.
    let lid = Rect {
        x: 80,
        y: 96,
        width: 2132,
        height: 920,
    };
    canvas.rounded_vgrad(lid, 64, LID_TOP, LID_BOTTOM);
    canvas.rounded_ring(lid, 64, 4, LID_EDGE);
    // Thin dark frame line around the panel.
    canvas.rounded_ring(
        Rect {
            x: 250,
            y: 150,
            width: 1790,
            height: 800,
        },
        48,
        4,
        0x0044_4848,
    );
    canvas.rounded_vgrad(GLASS, 22, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(GLASS, 22, 6, GLASS_EDGE);

    // Vertical URL, digits below the glass and the brand on the navy band.
    for (index, ch) in "http://www.eebbk.com".chars().enumerate() {
        canvas.text_centered(&ch.to_string(), 216, 350 + index as i32 * 31, 26, INK);
    }
    for index in 1..=9 {
        kit::text(
            canvas,
            &index.to_string(),
            680 + (index - 1) * 120,
            940,
            34,
            INK,
        );
    }
    canvas.text_centered_bold("步步高", 1100, 1068, 76, BRAND, 3, 2);
    canvas.text_centered_bold("朗文 3680", 1940, 1068, 46, BRAND, 2, 2);

    // Hinge barrel.
    let hinge = Rect {
        x: 96,
        y: 1158,
        width: 2100,
        height: 136,
    };
    canvas.rounded_vgrad(hinge, 60, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 60, 4, 0x0003_0814);
    for x in [40, 2088] {
        let cap = Rect {
            x,
            y: 1158,
            width: 164,
            height: 136,
        };
        canvas.rounded_vgrad(cap, 52, 0x0025_355E, 0x0006_0E22);
        canvas.rounded_ring(cap, 52, 4, 0x0004_0A18);
    }

    // Silver deck.
    let deck = Rect {
        x: 18,
        y: 1292,
        width: 2256,
        height: 1222,
    };
    canvas.rounded_vgrad(deck, 52, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 52, 4, DECK_EDGE);

    // Speaker perforation grid.
    for row in 0..6 {
        let y = 1355 + row * 42;
        for col in 0..9 {
            let x = 895 + col * 50;
            let dx = (x - 1105) as f32 / 260.0;
            let dy = (y - 1455) as f32 / 150.0;
            if dx * dx + dy * dy > 1.0 {
                continue;
            }
            canvas.ellipse(x, y, 12, 12, DOT);
        }
    }

    // Coloured command keys.
    let command = [
        (BbkKey::OnOff, "开关", 186, 1481, 159, 103, &RED),
        (BbkKey::Dlg, "双解", 404, 1471, 163, 103, &BLUE),
        (BbkKey::EcSw, "通讯", 623, 1472, 166, 102, &BLUE),
        (BbkKey::HomeMenu, "目录", 185, 1625, 164, 104, &BLUE),
        (BbkKey::Zy, "Shift", 405, 1629, 165, 108, &BLUE),
        (BbkKey::Input, "输入法", 626, 1628, 169, 102, &BLUE),
    ];
    for (code, label, x, y, w, h, look) in command {
        kit::key(canvas, &mut keys, code, x, y, w, h, -1, look, label, 28);
    }
    kit::text(canvas, "汉英", 404, 1380, 28, INK);
    kit::text(canvas, "游戏", 623, 1380, 28, INK);
    kit::text(canvas, "中英符", 626, 1548, 28, INK);

    // Navigation cluster.
    let nav = [
        (BbkKey::Modify, 1745, 1405, 130, 112, (0, -1), "修改"),
        (BbkKey::Del, 1626, 1519, 132, 128, (-1, 0), "删除"),
        (BbkKey::Insert, 1869, 1515, 140, 128, (1, 0), "插入"),
        (BbkKey::Search, 1753, 1630, 142, 120, (0, 1), "查找"),
        (BbkKey::Up, 2102, 1426, 141, 127, (0, -1), ""),
        (BbkKey::Down, 2104, 1615, 142, 128, (0, 1), ""),
    ];
    for (code, x, y, w, h, direction, _) in nav {
        kit::key(canvas, &mut keys, code, x, y, w, h, -1, &BLUE, "", 20);
        canvas.triangle(x, y, 28, direction, 0x00FF_FFFF);
    }
    kit::text(canvas, "修改", 1745, 1318, 26, INK);
    kit::text(canvas, "删除", 1492, 1484, 26, INK);
    kit::text(canvas, "插入", 1990, 1484, 26, INK);
    kit::text(canvas, "查找", 1753, 1730, 26, INK);

    // Number/caption row.
    for index in 0..10 {
        let x = NUMBER_X[index];
        kit::key(
            canvas,
            &mut keys,
            digit_key(index),
            x,
            1792,
            166,
            88,
            40,
            &WHITE,
            "",
            20,
        );
        let number = if index == 9 {
            "0".to_string()
        } else {
            (index + 1).to_string()
        };
        canvas.text_centered_bold(&number, x - 42, 1788, 40, INK, 2, 2);
        if !NUMBER_LABELS[index].is_empty() {
            canvas.text_centered_bold(NUMBER_LABELS[index], x + 18, 1788, 28, INK, 2, 2);
        }
    }

    // QWERTY row.
    for (index, (code, glyph, suffix)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1943, 166, 91, 40, &WHITE, "", 24,
        );
        canvas.text_centered_bold(glyph, x - 28, 1939, 44, INK, 2, 2);
        canvas.text_centered(suffix, x + 30, 1951, 24, INK);
        kit::text(canvas, QWERTY_CAPTIONS[index], x, 2012, 24, INK);
    }

    // ASDF row.
    for (index, (code, glyph, suffix)) in ASDF.iter().enumerate() {
        let x = ASDF_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 2108, 166, 93, 40, &WHITE, "", 24,
        );
        if *glyph == "空格" {
            canvas.text_centered_bold(glyph, x - 4, 2104, 36, INK, 2, 2);
            canvas.text_centered(suffix, x + 44, 2110, 24, INK);
        } else {
            canvas.text_centered_bold(glyph, x - 28, 2104, 44, INK, 2, 2);
            canvas.text_centered(suffix, x + 30, 2116, 24, INK);
        }
        if index < ASDF_CAPTIONS.len() && !ASDF_CAPTIONS[index].is_empty() {
            kit::text(canvas, ASDF_CAPTIONS[index], x, 2178, 24, INK);
        }
    }

    // ZXCV row and the wide Enter key.
    for (index, (code, glyph, suffix)) in ZXCV.iter().enumerate() {
        let x = ZXCV_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 2292, 166, 93, 40, &WHITE, "", 24,
        );
        canvas.text_centered_bold(glyph, x - 28, 2288, 44, INK, 2, 2);
        canvas.text_centered(suffix, x + 30, 2300, 24, INK);
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        2043,
        2292,
        343,
        96,
        44,
        &WHITE,
        "输 入",
        40,
    );

    // Bottom latch slot.
    canvas.rounded_vgrad(
        Rect {
            x: 1030,
            y: 2418,
            width: 230,
            height: 66,
        },
        33,
        0x002A_2B2E,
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
