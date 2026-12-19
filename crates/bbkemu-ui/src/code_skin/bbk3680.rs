//! Code-drawn BBK 3680 shell.
//!
//! Coordinates are measured on res/3680.png (2292x2530): a navy clamshell
//! with a silver lid frame around a dark bezel, a navy hinge, and a silver
//! deck with blue round command keys and silver keyboard rows.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2292, 2530);
pub(super) const DEVICE: Rect = Rect {
    x: 4,
    y: 3,
    width: 2283,
    height: 2522,
};
pub(super) const GLASS: Rect = Rect {
    x: 304,
    y: 172,
    width: 1684,
    height: 736,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x0022_3159;
const BODY_BOTTOM: u32 = 0x000D_152B;
const BODY_EDGE: u32 = 0x0008_0C18;
const FRAME_TOP: u32 = 0x00E2_E2E6;
const FRAME_BOTTOM: u32 = 0x00C0_C1C6;
const FRAME_EDGE: u32 = 0x0088_898F;
const BEZEL: u32 = 0x001B_2538;
const BEZEL_EDGE: u32 = 0x0006_0A12;
const GLASS_TOP: u32 = 0x006D_726F;
const GLASS_BOTTOM: u32 = 0x0070_7573;
const HINGE_TOP: u32 = 0x0028_3860;
const HINGE_BOTTOM: u32 = 0x0010_1A34;
const BRAND: u32 = 0x001C_2C54;
const CAPTION: u32 = 0x003A_3A42;
const DECK_TOP: u32 = 0x00DE_DFE3;
const DECK_BOTTOM: u32 = 0x00C4_C5CA;
const DECK_EDGE: u32 = 0x0090_9196;

const LIGHT: Cap = Cap::new(0x00F4_F4F6, 0x00D6_D7DD, 0x0076_7780, 0x002A_2A32);
const BLUE: Cap = Cap::new(0x0048_7ED8, 0x001E_4FAA, 0x000E_2A5E, 0x00FF_FFFF);
const RED: Cap = Cap::new(0x00E0_4A40, 0x00B8_2B22, 0x006E_1610, 0x00FF_FFFF);

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 96, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Silver lid frame with the dark bezel and panel inside it.
    canvas.rounded_vgrad(
        Rect {
            x: 66,
            y: 76,
            width: 2160,
            height: 1016,
        },
        64,
        FRAME_TOP,
        FRAME_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 66,
            y: 76,
            width: 2160,
            height: 1016,
        },
        64,
        4,
        FRAME_EDGE,
    );
    canvas.rounded(
        Rect {
            x: 190,
            y: 112,
            width: 1908,
            height: 876,
        },
        44,
        BEZEL,
    );
    canvas.rounded_ring(
        Rect {
            x: 190,
            y: 112,
            width: 1908,
            height: 876,
        },
        44,
        4,
        BEZEL_EDGE,
    );
    canvas.rounded_vgrad(GLASS, 40, GLASS_TOP, GLASS_BOTTOM);
    kit::text(canvas, "步步高", 1050, 1046, 62, BRAND);
    kit::text(canvas, "3680", 1910, 1046, 54, CAPTION);

    // Hinge barrel.
    canvas.rounded_vgrad(
        Rect {
            x: 40,
            y: 1100,
            width: 2212,
            height: 152,
        },
        52,
        HINGE_TOP,
        HINGE_BOTTOM,
    );

    // Silver deck.
    canvas.rounded_vgrad(
        Rect {
            x: 30,
            y: 1272,
            width: 2232,
            height: 1226,
        },
        70,
        DECK_TOP,
        DECK_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 30,
            y: 1272,
            width: 2232,
            height: 1226,
        },
        70,
        4,
        DECK_EDGE,
    );

    // Coloured command keys.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        200,
        1420,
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
            430 + index as i32 * 230,
            1420,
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
            200 + index as i32 * 230,
            1592,
            160,
            128,
            -1,
            &BLUE,
            label,
            26,
        );
    }
    // Blue navigation cluster on the right.
    for (code, label, x, y) in [
        (BbkKey::Modify, "修改", 1650, 1380),
        (BbkKey::Insert, "插入", 1810, 1450),
        (BbkKey::Del, "删除", 1650, 1530),
        (BbkKey::Search, "查找", 1810, 1600),
        (BbkKey::Up, "", 2000, 1380),
        (BbkKey::Down, "", 2000, 1600),
    ] {
        kit::key(
            canvas, &mut keys, code, x, y, 128, 128, -1, &BLUE, label, 24,
        );
    }

    // Legend row and keyboard.
    kit::row(
        canvas,
        &mut keys,
        1770,
        140,
        2070,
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
        1910,
        140,
        1700,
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
        2048,
        140,
        1700,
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
        2186,
        140,
        1700,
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
            2020,
            1910 + index as i32 * 138,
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
        1830,
        2186,
        160,
        132,
        28,
        &LIGHT,
        "空格",
        26,
    );
    keys
}
