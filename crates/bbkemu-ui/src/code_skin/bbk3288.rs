//! Code-drawn BBK 3288 shell.
//!
//! Coordinates are measured on res/3288.png (2320x2683): a silver clamshell
//! with a blue-grey bezel and label strip, a monochrome 159x96 panel, and a
//! silver deck whose top row carries coloured round keys beside a dark
//! navigation cluster.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2320, 2683);
pub(super) const DEVICE: Rect = Rect {
    x: 4,
    y: 3,
    width: 2313,
    height: 2678,
};
pub(super) const GLASS: Rect = Rect {
    x: 336,
    y: 276,
    width: 1652,
    height: 768,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00E2_E3E7;
const BODY_BOTTOM: u32 = 0x00C4_C5CA;
const BODY_EDGE: u32 = 0x0098_999F;
const BEZEL: u32 = 0x002A_3A58;
const BEZEL_EDGE: u32 = 0x0010_1728;
const GLASS_TOP: u32 = 0x0072_7F6F;
const GLASS_BOTTOM: u32 = 0x0063_7161;
const HINGE_TOP: u32 = 0x0048_5A7A;
const HINGE_BOTTOM: u32 = 0x0029_3650;
const BRAND: u32 = 0x001F_4F9A;
const CAPTION: u32 = 0x0032_3A4A;
const SIDE_LABEL: u32 = 0x00D5_D8DE;

const LIGHT: Cap = Cap::new(0x00F4_F4F6, 0x00D6_D7DD, 0x0076_7780, 0x002A_2A32);
const DARK: Cap = Cap::new(0x0044_4854, 0x0026_2830, 0x0012_1318, 0x00E6_E8EE);
const RED: Cap = Cap::new(0x00E0_4A40, 0x00B8_2B22, 0x006E_1610, 0x00FF_FFFF);
const TEAL: Cap = Cap::new(0x004C_B8AC, 0x0022_8A80, 0x0010_4A45, 0x00FF_FFFF);

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 110, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Lid: blue-grey bezel with the panel, a dark label column on the right
    // and the brand across the top.
    let bezel = Rect {
        x: 196,
        y: 96,
        width: 1936,
        height: 1032,
    };
    kit::screen(
        canvas,
        bezel,
        78,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        46,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    canvas.rounded(
        Rect {
            x: 2000,
            y: 150,
            width: 112,
            height: 900,
        },
        40,
        0x001C_2942,
    );
    kit::text(canvas, "步步高", 1120, 168, 96, BRAND);
    for (index, label) in ["释义", "例句", "例证", "习语", "用法", "中英"]
        .iter()
        .enumerate()
    {
        kit::text(
            canvas,
            label,
            2056,
            290 + index as i32 * 128,
            26,
            SIDE_LABEL,
        );
    }
    kit::text(canvas, "3288", 520, 1094, 54, CAPTION);
    for (index, digit) in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]
        .iter()
        .enumerate()
    {
        kit::text(canvas, digit, 820 + index as i32 * 118, 1094, 38, CAPTION);
    }

    // Hinge barrel.
    canvas.rounded_vgrad(
        Rect {
            x: 44,
            y: 1362,
            width: 2232,
            height: 104,
        },
        44,
        HINGE_TOP,
        HINGE_BOTTOM,
    );

    // Deck: coloured command row and dark navigation cluster.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        236,
        1558,
        176,
        150,
        -1,
        &RED,
        "开关",
        28,
    );
    for (index, label) in ["目录", "双解", "十万", "对话", "汉英", "发音"]
        .iter()
        .enumerate()
    {
        let code = match index {
            0 => BbkKey::HomeMenu,
            1 => BbkKey::Dlg,
            2 => BbkKey::EcSw,
            3 => BbkKey::EcSj,
            4 => BbkKey::Ce,
            _ => BbkKey::Spk,
        };
        kit::key(
            canvas,
            &mut keys,
            code,
            470 + index as i32 * 212,
            1558,
            176,
            150,
            -1,
            &TEAL,
            label,
            28,
        );
    }
    let nav = [
        (BbkKey::Modify, "修改", 1780, 1462),
        (BbkKey::Insert, "插入", 1980, 1462),
        (BbkKey::Del, "删除", 1780, 1630),
        (BbkKey::Search, "查找", 1980, 1630),
        (BbkKey::Up, "", 2150, 1462),
        (BbkKey::Down, "", 2150, 1630),
    ];
    for (code, label, x, y) in nav {
        kit::key(
            canvas, &mut keys, code, x, y, 132, 132, -1, &DARK, label, 24,
        );
    }

    // Four rows of silver caps.
    kit::row(
        canvas,
        &mut keys,
        1842,
        160,
        2160,
        148,
        26,
        &LIGHT,
        &[
            "释义", "例句", "例证", "反义", "片语", "句型", "用法", "反查", "语速", "复读",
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
            BbkKey::Exit,
            BbkKey::Enter,
        ],
        26,
    );
    kit::row(
        canvas,
        &mut keys,
        1994,
        160,
        1900,
        142,
        26,
        &LIGHT,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        34,
    );
    kit::row(
        canvas,
        &mut keys,
        2140,
        160,
        1900,
        142,
        26,
        &LIGHT,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        34,
    );
    kit::row(
        canvas,
        &mut keys,
        2286,
        160,
        1720,
        142,
        26,
        &LIGHT,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        34,
    );
    // Right-hand teal column.
    for (index, (label, code)) in [
        ("帮助", BbkKey::Help),
        ("跳出", BbkKey::Exit),
        ("输入", BbkKey::Enter),
    ]
    .iter()
    .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            2045,
            1994 + index as i32 * 146,
            140,
            132,
            26,
            &TEAL,
            label,
            26,
        );
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Space,
        1840,
        2286,
        170,
        142,
        26,
        &LIGHT,
        "空格",
        26,
    );
    keys
}
