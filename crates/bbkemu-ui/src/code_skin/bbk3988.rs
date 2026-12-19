//! Code-drawn BBK 3988 shell.
//!
//! Coordinates are measured on res/3988.png (2270x2638): a silver clamshell
//! with a black bezel carrying a label column and a slotted side panel, a
//! silver hinge barrel, and a light deck with dark keys and a round
//! navigation cluster.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2270, 2638);
pub(super) const DEVICE: Rect = Rect {
    x: 4,
    y: 4,
    width: 2263,
    height: 2632,
};
pub(super) const GLASS: Rect = Rect {
    x: 228,
    y: 272,
    width: 1360,
    height: 672,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00E4_E4E8;
const BODY_BOTTOM: u32 = 0x00C6_C7CC;
const BODY_EDGE: u32 = 0x0098_999F;
const BEZEL: u32 = 0x0016_171A;
const BEZEL_EDGE: u32 = 0x0000_0000;
const GLASS_TOP: u32 = 0x0065_7167;
const GLASS_BOTTOM: u32 = 0x0065_7269;
const HINGE_TOP: u32 = 0x00EE_EEF2;
const HINGE_BOTTOM: u32 = 0x00B4_B5BA;
const HINGE_EDGE: u32 = 0x0088_898F;
const BRAND: u32 = 0x0028_282C;
const CAPTION: u32 = 0x0038_383E;
const SIDE_LABEL: u32 = 0x00E8_E8EC;
const SLOT: u32 = 0x003E_3F45;
const DECK_TOP: u32 = 0x00EE_EEF2;
const DECK_BOTTOM: u32 = 0x00D6_D7DC;
const DECK_EDGE: u32 = 0x00A6_A7AC;

const DARK: Cap = Cap::new(0x003E_4046, 0x0022_2429, 0x000E_0F12, 0x00EC_EDF2);
const SILVER: Cap = Cap::new(0x00F8_F8FA, 0x00D8_D9DF, 0x008A_8B92, 0x002C_2C32);

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 100, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Black bezel with the panel, its label column and the slotted side.
    let bezel = Rect {
        x: 100,
        y: 108,
        width: 1992,
        height: 1000,
    };
    kit::screen(
        canvas,
        bezel,
        60,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        36,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    for (index, label) in ["释义", "例句", "例证", "习语", "同反", "用法"]
        .iter()
        .enumerate()
    {
        kit::text(
            canvas,
            label,
            1770,
            340 + index as i32 * 104,
            36,
            SIDE_LABEL,
        );
    }
    for index in 0..6 {
        canvas.rounded(
            Rect {
                x: 2050,
                y: 306 + index * 104,
                width: 160,
                height: 22,
            },
            11,
            SLOT,
        );
    }
    kit::text(canvas, "步步高", 560, 158, 96, BRAND);
    kit::text(canvas, "3988", 1120, 158, 54, CAPTION);
    for (index, digit) in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]
        .iter()
        .enumerate()
    {
        kit::text(
            canvas,
            digit,
            500 + index as i32 * 112,
            1028,
            44,
            SIDE_LABEL,
        );
    }

    // Silver hinge barrel.
    let hinge = Rect {
        x: 56,
        y: 1180,
        width: 2150,
        height: 152,
    };
    canvas.rounded_vgrad(hinge, 70, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 70, 4, HINGE_EDGE);

    // Light deck.
    let deck = Rect {
        x: 66,
        y: 1372,
        width: 2138,
        height: 1210,
    };
    canvas.rounded_vgrad(deck, 70, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 70, 4, DECK_EDGE);

    // Command row: power and nine oval function keys.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        176,
        1520,
        132,
        132,
        -1,
        &DARK,
        "开关",
        24,
    );
    kit::row(
        canvas,
        &mut keys,
        1520,
        320,
        2070,
        120,
        -1,
        &SILVER,
        &[
            "释义", "例句", "例证", "习语", "同反", "用法", "反查", "语速", "发音",
        ],
        &[
            BbkKey::Help,
            BbkKey::Search,
            BbkKey::Zy,
            BbkKey::Input,
            BbkKey::HomeMenu,
            BbkKey::Insert,
            BbkKey::Modify,
            BbkKey::Del,
            BbkKey::Spk,
        ],
        26,
    );

    // Dark key rows.
    kit::row(
        canvas,
        &mut keys,
        1672,
        150,
        1920,
        128,
        36,
        &DARK,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        34,
    );
    kit::row(
        canvas,
        &mut keys,
        1806,
        150,
        1770,
        128,
        36,
        &DARK,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        34,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Help,
        1960,
        1806,
        160,
        128,
        36,
        &DARK,
        "帮助",
        26,
    );
    kit::row(
        canvas,
        &mut keys,
        1940,
        150,
        1420,
        128,
        36,
        &DARK,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        34,
    );
    for (index, (label, code)) in [
        ("空格", BbkKey::Space),
        ("输入法", BbkKey::Input),
        ("中英符", BbkKey::Zy),
    ]
    .iter()
    .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            1550 + index as i32 * 200,
            1940,
            176,
            128,
            36,
            &DARK,
            label,
            26,
        );
    }

    // Bottom function row and navigation cluster.
    kit::row(
        canvas,
        &mut keys,
        2100,
        150,
        1360,
        124,
        34,
        &DARK,
        &["Shift", "目录", "下载", "朗文", "跳出", "输入"],
        &[
            BbkKey::Zy,
            BbkKey::HomeMenu,
            BbkKey::Download,
            BbkKey::EcSj,
            BbkKey::Exit,
            BbkKey::Enter,
        ],
        26,
    );
    kit::text(canvas, "E-DICTIONARY", 420, 2300, 42, BRAND);
    for (code, label, x, y) in [
        (BbkKey::Up, "", 1750, 2110),
        (BbkKey::Down, "", 1750, 2390),
        (BbkKey::Left, "", 1590, 2250),
        (BbkKey::Right, "", 1910, 2250),
        (BbkKey::Search, "查找", 1750, 2250),
        (BbkKey::Modify, "修改", 1430, 2120),
        (BbkKey::Insert, "插入", 2060, 2120),
        (BbkKey::Del, "删除", 1430, 2380),
    ] {
        kit::key(
            canvas, &mut keys, code, x, y, 130, 130, -1, &DARK, label, 24,
        );
    }
    keys
}
