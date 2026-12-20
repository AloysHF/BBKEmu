//! Code-drawn BBK 3288 shell.
//!
//! Coordinates are measured on res/3288.png (2320x2683): a silver clamshell
//! with a translucent blue rim, a near-black lid bezel around a 159x96
//! monochrome panel, a blue hinge barrel and a silver deck whose coloured
//! command keys, speaker grille, navigation cluster and four key rows are
//! laid out below the panel.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2320, 2683);
pub(super) const DEVICE: Rect = Rect {
    x: 3,
    y: 2,
    width: 2315,
    height: 2681,
};
pub(super) const GLASS: Rect = Rect {
    x: 332,
    y: 261,
    width: 1658,
    height: 782,
};
pub(super) const COLOUR: bool = false;

const RIM_TOP: u32 = 0x007E_9DA9;
const RIM_BOTTOM: u32 = 0x0059_7988;
const RIM_EDGE: u32 = 0x0044_6270;
const LID_TOP: u32 = 0x00C9_CACE;
const LID_BOTTOM: u32 = 0x00B1_B3B8;
const LID_EDGE: u32 = 0x0092_959B;
const BEZEL_TOP: u32 = 0x0022_292E;
const BEZEL_BOTTOM: u32 = 0x0010_1316;
const BEZEL_EDGE: u32 = 0x0008_0A0C;
const GLASS_TOP: u32 = 0x0065_7262;
const GLASS_BOTTOM: u32 = 0x0065_7262;
const BRAND: u32 = 0x0000_308C;
const SIDE_LABEL: u32 = 0x00B8_BCBF;
const CAPTION: u32 = 0x0022_2428;
const HINGE_TOP: u32 = 0x00A9_C2CE;
const HINGE_BOTTOM: u32 = 0x003E_5D70;
const HINGE_EDGE: u32 = 0x002A_4353;
const DECK_TOP: u32 = 0x00B0_B1B4;
const DECK_BOTTOM: u32 = 0x00A9_AAAE;
const DECK_EDGE: u32 = 0x0088_8A8F;
const SPEAKER_TOP: u32 = 0x00C4_C5C8;
const SPEAKER_BOTTOM: u32 = 0x00B0_B1B4;
const DOT: u32 = 0x001B_1E22;

const LIGHT: Cap = Cap::new(0x00D2_D2D4, 0x00A6_A6A8, 0x005E_6064, 0x001E_1F22);
const TEAL: Cap = Cap::new(0x0017_AEAC, 0x0004_8E8C, 0x000B_6A69, 0x00FF_FFFF);
const RED: Cap = Cap::new(0x00D0_3535, 0x00B0_2424, 0x0070_1212, 0x00FF_FFFF);
const NAV: Cap = Cap::new(0x0018_AAA8, 0x0004_8C8A, 0x000B_6463, 0x00FF_FFFF);

const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "习语", "复合", "派生", "用法", "中英", "反查", "发音",
];
const NUMBER_X: [i32; 10] = [185, 355, 524, 694, 862, 1460, 1630, 1800, 1969, 2140];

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
const QWERTY_X: [i32; 10] = [193, 412, 629, 843, 1057, 1270, 1483, 1696, 1912, 2129];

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
const ASDF_CAPTIONS: [&str; 9] = [")", ",", ".", "—", "/", "?", "*", "O/II", ""];
const ASDF_X: [i32; 9] = [192, 412, 628, 843, 1058, 1272, 1485, 1700, 1916];

const ZXCV: [(BbkKey, &str, &str); 9] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ")"),
    (BbkKey::C, "C", ","),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M-"),
    (BbkKey::N, "N", "Mc"),
    (BbkKey::M, "M", "MR"),
    (BbkKey::Space, "空格", "Exp"),
    (BbkKey::Zy, "Shift", ""),
];
const ZXCV_X: [i32; 9] = [190, 411, 624, 842, 1059, 1274, 1488, 1708, 1923];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 104, RIM_TOP, RIM_BOTTOM, RIM_EDGE);

    // Silver lid face inside the translucent blue rim.
    let lid = Rect {
        x: 72,
        y: 58,
        width: 2176,
        height: 1200,
    };
    canvas.rounded_vgrad(lid, 72, LID_TOP, LID_BOTTOM);
    canvas.rounded_ring(lid, 72, 4, LID_EDGE);

    // Near-black bezel and the unpowered glass.
    let bezel = Rect {
        x: 205,
        y: 223,
        width: 1915,
        height: 853,
    };
    canvas.rounded_vgrad(bezel, 62, BEZEL_TOP, BEZEL_BOTTOM);
    canvas.rounded_ring(bezel, 62, 5, BEZEL_EDGE);
    canvas.rounded_vgrad(GLASS, 18, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(GLASS, 18, 5, 0x0030_3630);

    // Brand, vertical URL, right-hand label column and the bottom captions.
    canvas.text_centered_bold("步步高", 1120, 156, 96, BRAND, 3, 2);
    for (index, ch) in "http://www.eebbk.com".chars().enumerate() {
        canvas.text_centered(
            &ch.to_string(),
            274,
            360 + index as i32 * 31,
            26,
            0x00D6_D8D6,
        );
    }
    for (index, label) in [
        "释义", "例句", "例证", "习语", "复合", "派生", "用法", "中英",
    ]
    .iter()
    .enumerate()
    {
        kit::text(canvas, label, 2062, 318 + index as i32 * 92, 30, SIDE_LABEL);
    }
    canvas.text_centered_bold("按汉双解", 170, 1088, 40, 0x002A_2C30, 2, 2);
    kit::text(canvas, "3288", 470, 1088, 42, CAPTION);
    for index in 0..10 {
        let label = (index + 1).to_string();
        kit::text(canvas, &label, 660 + index * 138, 1088, 38, CAPTION);
    }

    // Silver deck below the hinge.
    let deck = Rect {
        x: 40,
        y: 1488,
        width: 2240,
        height: 1160,
    };
    canvas.rounded_vgrad(deck, 70, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 70, 4, DECK_EDGE);

    // Hinge barrel with chrome end caps.
    let hinge = Rect {
        x: 26,
        y: 1368,
        width: 2268,
        height: 124,
    };
    canvas.rounded_vgrad(hinge, 56, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 56, 4, HINGE_EDGE);
    canvas.rounded(
        Rect {
            x: 60,
            y: 1386,
            width: 2200,
            height: 22,
        },
        11,
        0x00D8_E4E9,
    );
    for x in [8, 2202] {
        let cap = Rect {
            x,
            y: 1376,
            width: 110,
            height: 108,
        };
        canvas.rounded_vgrad(cap, 26, 0x00E2_E3E6, 0x00B4_B6BB);
        canvas.rounded_ring(cap, 26, 3, 0x008A_8C91);
    }

    // Speaker bulge and perforation grid.
    canvas.ellipse_vgrad(1145, 1645, 305, 262, SPEAKER_TOP, SPEAKER_BOTTOM);
    canvas.ellipse_ring(1145, 1645, 305, 262, 4, 0x00B2_B3B6);
    for row in 0..6 {
        let y = 1454 + row * 57;
        for col in 0..9 {
            let x = 890 + col * 64;
            let dx = (x - 1148) as f32 / 300.0;
            let dy = (y - 1640) as f32 / 260.0;
            let d = (dx * dx + dy * dy).sqrt();
            if d > 0.94 {
                continue;
            }
            let radius = (13.5 - d * 5.5) as i32;
            canvas.ellipse(x, y, radius, radius, DOT);
        }
    }

    // Coloured round command keys on the left.
    let command = [
        (BbkKey::OnOff, "开关", 236, 1497, 134, 124, &RED),
        (BbkKey::EcSw, "新英汉", 474, 1498, 136, 120, &TEAL),
        (BbkKey::Dlg, "现汉", 714, 1499, 134, 118, &TEAL),
        (BbkKey::HomeMenu, "目录", 221, 1659, 138, 120, &TEAL),
        (BbkKey::Input, "输入法", 466, 1659, 138, 119, &TEAL),
        (BbkKey::Ce, "中英符", 708, 1658, 138, 120, &TEAL),
    ];
    for (code, label, x, y, w, h, look) in command {
        kit::key(canvas, &mut keys, code, x, y, w, h, -1, look, label, 28);
    }
    kit::text(canvas, "Caps", 474, 1598, 26, CAPTION);

    // Navigation cluster: four teal round keys with white arrows.
    let nav = [
        (BbkKey::Modify, 1745, 1491, 132, 112, (0, -1)),
        (BbkKey::Del, 1615, 1572, 132, 114, (-1, 0)),
        (BbkKey::Insert, 1880, 1572, 133, 114, (1, 0)),
        (BbkKey::Search, 1750, 1659, 136, 118, (0, 1)),
        (BbkKey::Up, 2089, 1490, 134, 118, (0, -1)),
        (BbkKey::Down, 2094, 1655, 139, 122, (0, 1)),
    ];
    for (code, x, y, w, h, direction) in nav {
        kit::key(canvas, &mut keys, code, x, y, w, h, -1, &NAV, "", 20);
        canvas.triangle(x, y, 26, direction, 0x00FF_FFFF);
    }
    kit::text(canvas, "修改", 1745, 1418, 28, CAPTION);
    kit::text(canvas, "删除", 1555, 1524, 28, CAPTION);
    kit::text(canvas, "插入", 1932, 1524, 28, CAPTION);
    kit::text(canvas, "查找", 1750, 1588, 28, CAPTION);

    // Number row with its printed captions above.
    for index in 0..10 {
        let x = NUMBER_X[index];
        kit::text(canvas, NUMBER_LABELS[index], x, 1750, 28, CAPTION);
        kit::key(
            canvas,
            &mut keys,
            digit_key(index),
            x,
            1817,
            114,
            84,
            34,
            &LIGHT,
            &(index + 1).to_string(),
            40,
        );
    }

    // QWERTY row.
    for (index, (code, glyph, suffix)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 1978, 154, 104, 30, &LIGHT, "", 30,
        );
        canvas.text_centered_bold(glyph, x - 22, 1974, 42, 0x001E_1F22, 2, 2);
        canvas.text_centered(suffix, x + 34, 1986, 24, 0x001E_1F22);
        kit::text(canvas, QWERTY_CAPTIONS[index], x, 2066, 24, CAPTION);
    }

    // ASDF row and the teal exit key on its right.
    for (index, (code, glyph, suffix)) in ASDF.iter().enumerate() {
        let x = ASDF_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 2162, 156, 108, 30, &LIGHT, "", 30,
        );
        canvas.text_centered_bold(glyph, x - 24, 2158, 42, 0x001E_1F22, 2, 2);
        canvas.text_centered(suffix, x + 32, 2170, 24, 0x001E_1F22);
        if !ASDF_CAPTIONS[index].is_empty() {
            kit::text(canvas, ASDF_CAPTIONS[index], x, 2258, 24, CAPTION);
        }
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        2130,
        2168,
        186,
        132,
        34,
        &TEAL,
        "跳出",
        34,
    );

    // ZXCV row and the teal enter key.
    for (index, (code, glyph, suffix)) in ZXCV.iter().enumerate() {
        let x = ZXCV_X[index];
        kit::key(
            canvas, &mut keys, *code, x, 2368, 160, 113, 30, &LIGHT, "", 30,
        );
        if suffix.is_empty() {
            canvas.text_centered_bold(glyph, x, 2364, 38, 0x001E_1F22, 2, 2);
        } else if *glyph == "空格" {
            canvas.text_centered_bold(glyph, x, 2352, 32, 0x001E_1F22, 2, 2);
            canvas.text_centered(suffix, x, 2386, 24, 0x001E_1F22);
        } else {
            canvas.text_centered_bold(glyph, x - 28, 2364, 42, 0x001E_1F22, 2, 2);
            canvas.text_centered(suffix, x + 32, 2376, 24, 0x001E_1F22);
        }
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        2134,
        2372,
        186,
        141,
        34,
        &TEAL,
        "输入",
        34,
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
