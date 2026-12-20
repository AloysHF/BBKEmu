//! Code-drawn BBK 3289 shell.
//!
//! Coordinates are measured on res/3289.png (2270x2674): a silver clamshell
//! with a dark grey lid bezel around a 159x96 monochrome panel, coloured
//! digits below the glass, a black hinge barrel with chrome end caps, a dark
//! keyboard panel with white top-row capsules and dark letter keys, and a
//! silver lower deck holding the capsule keys, round Exit/Enter keys, speaker
//! holes and the oval navigation cluster.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{add_key, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2270, 2674);
pub(super) const DEVICE: Rect = Rect {
    x: 3,
    y: 2,
    width: 2264,
    height: 2671,
};
pub(super) const GLASS: Rect = Rect {
    x: 344,
    y: 213,
    width: 1571,
    height: 713,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00D6_D7DB;
const BODY_BOTTOM: u32 = 0x00BA_BBC0;
const BODY_EDGE: u32 = 0x0088_8A90;
const LID_TOP: u32 = 0x00DD_DEE1;
const LID_BOTTOM: u32 = 0x00C2_C4C8;
const LID_EDGE: u32 = 0x0096_989E;
const BEZEL_TOP: u32 = 0x0042_4446;
const BEZEL_BOTTOM: u32 = 0x002C_2E30;
const BEZEL_EDGE: u32 = 0x0015_1618;
const GLASS_TOP: u32 = 0x007B_8980;
const GLASS_BOTTOM: u32 = 0x006D_7B72;
const PANEL_TOP: u32 = 0x0026_272B;
const PANEL_BOTTOM: u32 = 0x0015_1619;
const PANEL_EDGE: u32 = 0x000B_0C0E;
const HINGE_TOP: u32 = 0x0030_3134;
const HINGE_BOTTOM: u32 = 0x0012_1315;
const HINGE_CAP_TOP: u32 = 0x00E0_E1E4;
const HINGE_CAP_BOTTOM: u32 = 0x00A8_AAAF;
const DECK_TOP: u32 = 0x00D8_D9DD;
const DECK_BOTTOM: u32 = 0x00BE_C0C4;
const DECK_EDGE: u32 = 0x0096_989E;
const SILVER_INK: u32 = 0x0024_262A;

const WHITE: Cap = Cap::new(0x00F4_F4F6, 0x00D2_D3D7, 0x0082_848A, 0x001E_1F22);
const DARK: Cap = Cap::new(0x003C_3D42, 0x0020_2125, 0x000B_0C0E, 0x00F0_F0F2);
const SILVER: Cap = Cap::new(0x00EC_EDF0, 0x00C4_C6CA, 0x0078_7A80, 0x0026_282C);

const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "习语", "复合", "派生", "用法", "", "反查", "发音",
];
const NUMBER_COLORS: [u32; 10] = [
    0x002D_6BD0,
    0x002D_6BD0,
    0x002D_6BD0,
    0x0034_9B55,
    0x0034_9B55,
    0x00C9_9A24,
    0x00C9_9A24,
    0x00D1_762A,
    0x00D1_762A,
    0x00CC_342E,
];
const NUMBER_X: [i32; 10] = [393, 579, 767, 955, 1140, 1325, 1510, 1694, 1878, 2062];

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
    "sin⁻¹", "cos⁻¹", "tan⁻¹", "hyp", "10ˣ", "eˣ", "x√y", "x²", "x!", "帮助",
];
const QWERTY_X: [i32; 10] = [190, 400, 610, 815, 1025, 1235, 1440, 1645, 1850, 2055];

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
const ASDF_X: [i32; 9] = [275, 480, 690, 900, 1110, 1320, 1530, 1740, 1945];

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
const ZXCV_X: [i32; 10] = [190, 400, 615, 825, 1035, 1245, 1455, 1665, 1875, 2085];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 100, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Silver lid face.
    let lid = Rect {
        x: 50,
        y: 30,
        width: 2170,
        height: 1238,
    };
    canvas.rounded_vgrad(lid, 86, LID_TOP, LID_BOTTOM);
    canvas.rounded_ring(lid, 86, 4, LID_EDGE);

    // Dark grey lid bezel and the unpowered glass.
    let bezel = Rect {
        x: 215,
        y: 110,
        width: 1833,
        height: 895,
    };
    canvas.rounded_vgrad(bezel, 44, BEZEL_TOP, BEZEL_BOTTOM);
    canvas.rounded_ring(bezel, 44, 5, BEZEL_EDGE);
    canvas.rounded_vgrad(GLASS, 22, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(GLASS, 22, 6, 0x0021_2622);

    // Coloured digits below the glass and the embossed brand.
    for (index, color) in NUMBER_COLORS.iter().enumerate() {
        kit::text(
            canvas,
            &(index + 1).to_string(),
            645 + index as i32 * 140,
            985,
            42,
            *color,
        );
    }
    canvas.text_centered_bold("步步高", 1135, 1090, 78, 0x00F2_F2F4, 3, 2);
    canvas.text_centered_bold("步步高", 1131, 1094, 78, 0x0058_5A5F, 3, 2);

    // Dark keyboard panel.
    let panel = Rect {
        x: 60,
        y: 1270,
        width: 2148,
        height: 768,
    };
    canvas.rounded_vgrad(panel, 30, PANEL_TOP, PANEL_BOTTOM);
    canvas.rounded_ring(panel, 30, 5, PANEL_EDGE);

    // Black hinge barrel with chrome end caps.
    let hinge = Rect {
        x: 78,
        y: 1185,
        width: 2060,
        height: 132,
    };
    canvas.rounded_vgrad(hinge, 58, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 58, 4, 0x0008_090A);
    for x in [140, 1840] {
        let cap = Rect {
            x,
            y: 1180,
            width: 290,
            height: 136,
        };
        canvas.rounded_vgrad(cap, 60, HINGE_CAP_TOP, HINGE_CAP_BOTTOM);
        canvas.rounded_ring(cap, 60, 4, 0x007E_8086);
    }

    // Lower silver deck.
    let deck = Rect {
        x: 52,
        y: 2028,
        width: 2164,
        height: 630,
    };
    canvas.rounded_vgrad(deck, 44, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 44, 4, DECK_EDGE);

    // Power key with its red ring icon.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        210,
        1536,
        94,
        88,
        -1,
        &DARK,
        "",
        20,
    );
    canvas.ellipse_ring(210, 1538, 24, 24, 6, 0x00E2_3A34);
    canvas.rounded(
        Rect {
            x: 206,
            y: 1510,
            width: 8,
            height: 26,
        },
        4,
        0x00E2_3A34,
    );

    // White capsule keys with coloured digits and printed captions.
    for index in 0..10 {
        let x = NUMBER_X[index];
        kit::key(
            canvas,
            &mut keys,
            digit_key(index),
            x,
            1546,
            138,
            64,
            30,
            &WHITE,
            "",
            20,
        );
        let number = (index + 1).to_string();
        canvas.text_centered_bold(&number, x - 42, 1544, 30, NUMBER_COLORS[index], 2, 2);
        if !NUMBER_LABELS[index].is_empty() {
            canvas.text_centered_bold(NUMBER_LABELS[index], x + 16, 1544, 26, 0x001E_1F22, 2, 2);
        }
    }

    // Dark letter rows.
    for (index, (code, glyph, suffix)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1690, 178, 92, 44, &DARK, "", 24,
        );
        canvas.text_centered_bold(glyph, x - 28, 1686, 42, 0x00F0_F0F2, 2, 2);
        canvas.text_centered(suffix, x + 32, 1698, 24, 0x00F0_F0F2);
        kit::text(canvas, QWERTY_CAPTIONS[index], x, 1758, 24, 0x00D8_D9DD);
    }
    for (index, (code, glyph, suffix)) in ASDF.iter().enumerate() {
        let x = ASDF_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1822, 176, 94, 44, &DARK, "", 24,
        );
        canvas.text_centered_bold(glyph, x - 30, 1818, 42, 0x00F0_F0F2, 2, 2);
        canvas.text_centered(suffix, x + 32, 1830, 24, 0x00F0_F0F2);
        kit::text(canvas, ASDF_CAPTIONS[index], x, 1888, 24, 0x00D8_D9DD);
    }
    for (index, (code, glyph, suffix)) in ZXCV.iter().enumerate() {
        let x = ZXCV_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1968, 178, 92, 44, &DARK, "", 24,
        );
        if suffix.is_empty() {
            canvas.text_centered_bold(glyph, x, 1964, 32, 0x00F0_F0F2, 2, 2);
        } else if *glyph == "空格" {
            canvas.text_centered_bold(glyph, x, 1952, 30, 0x00F0_F0F2, 2, 2);
            canvas.text_centered(suffix, x, 1986, 22, 0x00F0_F0F2);
        } else {
            canvas.text_centered_bold(glyph, x - 28, 1964, 42, 0x00F0_F0F2, 2, 2);
            canvas.text_centered(suffix, x + 32, 1976, 24, 0x00F0_F0F2);
        }
    }

    // Four blank silver capsules with printed labels above.
    for (index, (label, code)) in [
        ("目录", BbkKey::HomeMenu),
        ("新英汉", BbkKey::EcSw),
        ("现汉", BbkKey::Dlg),
        ("Shift", BbkKey::Zy),
    ]
    .iter()
    .enumerate()
    {
        let x = [735, 1002, 1271, 1545][index];
        kit::text(canvas, label, x, 2070, 28, SILVER_INK);
        kit::key(
            canvas, &mut keys, *code, x, 2124, 230, 64, 32, &SILVER, "", 20,
        );
    }

    // Round Exit and Enter keys.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        899,
        2297,
        148,
        152,
        -1,
        &SILVER,
        "Exit",
        34,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        1200,
        2335,
        208,
        212,
        -1,
        &SILVER,
        "Enter",
        42,
    );

    // Speaker perforation grid.
    for row in 0..5 {
        let y = 2195 + row * 61;
        for col in 0..6 {
            let x = 175 + col * 49;
            canvas.ellipse(x, y, 12, 16, 0x001A_1B1E);
        }
    }

    // Navigation oval cluster with its centre knob and four arrows.
    canvas.ellipse_vgrad(1634, 2344, 204, 146, 0x00E8_E9EC, 0x00C0_C2C6);
    canvas.ellipse_ring(1634, 2344, 204, 146, 5, 0x007A_7C82);
    canvas.ellipse_vgrad(1634, 2344, 44, 44, 0x00F2_F2F4, 0x00B4_B6BB);
    canvas.ellipse_ring(1634, 2344, 44, 44, 4, 0x0068_6A70);
    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        canvas.triangle(1634 + dx * 92, 2344 + dy * 72, 24, (dx, dy), 0x0072_747A);
    }
    add_key(&mut keys, BbkKey::Up, 1634, 2270, 80, 70);
    add_key(&mut keys, BbkKey::Down, 1634, 2418, 80, 70);
    add_key(&mut keys, BbkKey::Left, 1542, 2344, 70, 80);
    add_key(&mut keys, BbkKey::Right, 1726, 2344, 70, 80);
    add_key(&mut keys, BbkKey::Enter, 1634, 2344, 80, 80);
    kit::text(canvas, "修改", 1634, 2190, 28, SILVER_INK);
    kit::text(canvas, "删除", 1448, 2296, 28, SILVER_INK);
    kit::text(canvas, "插入", 1822, 2296, 28, SILVER_INK);
    kit::text(canvas, "查找", 1634, 2498, 28, SILVER_INK);

    // Vertical side arrow key.
    canvas.ellipse_vgrad(2000, 2340, 58, 164, 0x00E8_E9EC, 0x00C0_C2C6);
    canvas.ellipse_ring(2000, 2340, 58, 164, 5, 0x007A_7C82);
    canvas.triangle(2000, 2248, 24, (0, -1), 0x0072_747A);
    canvas.triangle(2000, 2432, 24, (0, 1), 0x0072_747A);
    add_key(&mut keys, BbkKey::PgUp, 2000, 2260, 90, 130);
    add_key(&mut keys, BbkKey::PgDn, 2000, 2420, 90, 130);

    // RESET pinhole and the bottom latch slot.
    kit::text(canvas, "RESET", 1800, 2070, 26, SILVER_INK);
    canvas.ellipse(1800, 2128, 11, 11, 0x001A_1B1E);
    canvas.rounded_vgrad(
        Rect {
            x: 1035,
            y: 2556,
            width: 224,
            height: 58,
        },
        29,
        0x003A_3B3E,
        0x0012_1315,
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
        _ => BbkKey::Key9,
    }
}
