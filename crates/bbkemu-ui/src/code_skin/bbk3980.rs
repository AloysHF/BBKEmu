//! Code-drawn BBK 3980 shell.
//!
//! Coordinates are measured on res/3980.png (2322x2568): a dark charcoal
//! clamshell with a silver lid frame around a dark bezel and the same blue
//! round command keys and silver keyboard rows as its sibling 3680.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2322, 2568);
pub(super) const DEVICE: Rect = Rect {
    x: 4,
    y: 3,
    width: 2315,
    height: 2561,
};
pub(super) const GLASS: Rect = Rect {
    x: 248,
    y: 192,
    width: 1824,
    height: 768,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x002C_2C30;
const BODY_BOTTOM: u32 = 0x000C_0C10;
const BODY_EDGE: u32 = 0x0005_0508;
const FRAME_TOP: u32 = 0x00E0_E0E4;
const FRAME_BOTTOM: u32 = 0x00BE_BFC4;
const FRAME_EDGE: u32 = 0x0084_858B;
const BEZEL: u32 = 0x001E_1F22;
const BEZEL_EDGE: u32 = 0x0008_090A;
const GLASS_TOP: u32 = 0x006F_796B;
const GLASS_BOTTOM: u32 = 0x006A_7468;
const HINGE: u32 = 0x001B_1B1F;
const BRAND: u32 = 0x0020_2024;
const CAPTION: u32 = 0x0040_4048;
const DECK_TOP: u32 = 0x00DD_DEE2;
const DECK_BOTTOM: u32 = 0x00C2_C3C8;
const DECK_EDGE: u32 = 0x008E_8F94;

const LIGHT: Cap = Cap::new(0x00F4_F4F6, 0x00D6_D7DD, 0x0076_7780, 0x002A_2A32);
const BLUE: Cap = Cap::new(0x0048_7ED8, 0x001E_4FAA, 0x000E_2A5E, 0x00FF_FFFF);
const RED: Cap = Cap::new(0x00E0_4A40, 0x00B8_2B22, 0x006E_1610, 0x00FF_FFFF);

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 96, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Silver lid frame, dark bezel and panel.
    let frame = Rect {
        x: 58,
        y: 70,
        width: 2206,
        height: 1004,
    };
    canvas.rounded_vgrad(frame, 64, FRAME_TOP, FRAME_BOTTOM);
    canvas.rounded_ring(frame, 64, 4, FRAME_EDGE);
    canvas.rounded(
        Rect {
            x: 150,
            y: 108,
            width: 2030,
            height: 872,
        },
        44,
        BEZEL,
    );
    canvas.rounded_ring(
        Rect {
            x: 150,
            y: 108,
            width: 2030,
            height: 872,
        },
        44,
        4,
        BEZEL_EDGE,
    );
    canvas.rounded_vgrad(GLASS, 40, GLASS_TOP, GLASS_BOTTOM);
    kit::text(canvas, "步步高", 1120, 1028, 62, BRAND);
    kit::text(canvas, "3980", 620, 1028, 54, CAPTION);

    // Hinge barrel.
    canvas.rounded(
        Rect {
            x: 40,
            y: 1046,
            width: 2242,
            height: 144,
        },
        48,
        HINGE,
    );

    // Silver deck.
    let deck = Rect {
        x: 28,
        y: 1210,
        width: 2264,
        height: 1320,
    };
    canvas.rounded_vgrad(deck, 70, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 70, 4, DECK_EDGE);

    // Coloured command keys.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        196,
        1368,
        160,
        150,
        -1,
        &RED,
        "开关",
        28,
    );
    for (index, (label, code)) in [("双解", BbkKey::Dlg), ("通讯", BbkKey::Ce)]
        .iter()
        .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            426 + index as i32 * 230,
            1368,
            160,
            150,
            -1,
            &BLUE,
            label,
            28,
        );
    }
    for (index, (label, code)) in [
        ("目录", BbkKey::HomeMenu),
        ("Shift", BbkKey::Zy),
        ("输入法", BbkKey::Input),
        ("中英符", BbkKey::Spk),
    ]
    .iter()
    .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            196 + index as i32 * 230,
            1536,
            160,
            128,
            -1,
            &BLUE,
            label,
            26,
        );
    }
    for (code, label, x, y) in [
        (BbkKey::Modify, "修改", 1650, 1330),
        (BbkKey::Insert, "插入", 1810, 1400),
        (BbkKey::Del, "删除", 1650, 1480),
        (BbkKey::Search, "查找", 1810, 1550),
        (BbkKey::Up, "", 2000, 1330),
        (BbkKey::Down, "", 2000, 1550),
    ] {
        kit::key(
            canvas, &mut keys, code, x, y, 128, 128, -1, &BLUE, label, 24,
        );
    }

    // Legend row and keyboard.
    kit::row(
        canvas,
        &mut keys,
        1720,
        140,
        2100,
        142,
        30,
        &LIGHT,
        &[
            "释义", "例句", "例证", "反义", "片语", "句型", "用法", "反查", "发音", "0",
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
            BbkKey::Key0,
        ],
        26,
    );
    kit::row(
        canvas,
        &mut keys,
        1862,
        140,
        1730,
        132,
        28,
        &LIGHT,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        34,
    );
    kit::row(
        canvas,
        &mut keys,
        2000,
        140,
        1730,
        132,
        28,
        &LIGHT,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        34,
    );
    kit::row(
        canvas,
        &mut keys,
        2138,
        140,
        1730,
        132,
        28,
        &LIGHT,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        34,
    );
    for (index, (label, code)) in [
        ("Caps", BbkKey::Insert),
        ("帮助", BbkKey::Help),
        ("输入", BbkKey::Enter),
    ]
    .iter()
    .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            2040,
            1862 + index as i32 * 138,
            156,
            124,
            28,
            &LIGHT,
            label,
            24,
        );
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Space,
        1850,
        2138,
        160,
        132,
        28,
        &LIGHT,
        "空格",
        26,
    );
    keys
}
