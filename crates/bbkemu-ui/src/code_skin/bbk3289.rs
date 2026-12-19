//! Code-drawn BBK 3289 shell.
//!
//! Coordinates are measured on res/3289.png (2270x2674): a white clamshell
//! with a black bezel, a black keyboard plate carrying small dark keys, and a
//! silver lower panel with round Exit/Enter buttons and a silver navigation
//! pad.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2270, 2674);
pub(super) const DEVICE: Rect = Rect {
    x: 2,
    y: 4,
    width: 2265,
    height: 2665,
};
pub(super) const GLASS: Rect = Rect {
    x: 356,
    y: 216,
    width: 1552,
    height: 708,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00EA_EAEC;
const BODY_BOTTOM: u32 = 0x00D2_D3D7;
const BODY_EDGE: u32 = 0x00A0_A1A6;
const BEZEL: u32 = 0x0016_1719;
const BEZEL_EDGE: u32 = 0x0000_0000;
const GLASS_TOP: u32 = 0x0073_817B;
const GLASS_BOTTOM: u32 = 0x006F_807A;
const HINGE: u32 = 0x001B_1C1E;
const BRAND: u32 = 0x0048_484E;
const CAPTION: u32 = 0x00D8_D9DE;
const PLATE: u32 = 0x0015_1618;

const DARK: Cap = Cap::new(0x0038_3A40, 0x001E_2024, 0x000C_0D10, 0x00EC_EDF2);
const LIGHT: Cap = Cap::new(0x00F2_F2F4, 0x00D4_D5DB, 0x0070_7178, 0x002A_2B30);
const RED: Cap = Cap::new(0x00E0_4A40, 0x00B8_2B22, 0x006E_1610, 0x00FF_FFFF);

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 100, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    let bezel = Rect {
        x: 208,
        y: 108,
        width: 1892,
        height: 874,
    };
    kit::screen(
        canvas,
        bezel,
        66,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        40,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    kit::text(canvas, "步步高", 1130, 1036, 62, BRAND);
    for (index, digit) in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]
        .iter()
        .enumerate()
    {
        kit::text(canvas, digit, 820 + index as i32 * 110, 960, 34, CAPTION);
    }

    // Hinge band.
    canvas.rounded(
        Rect {
            x: 70,
            y: 1190,
            width: 2130,
            height: 130,
        },
        40,
        HINGE,
    );

    // Black keyboard plate with the legend row and three dark key rows.
    canvas.rounded(
        Rect {
            x: 48,
            y: 1372,
            width: 2170,
            height: 590,
        },
        56,
        PLATE,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        196,
        1500,
        150,
        110,
        -1,
        &RED,
        "",
        24,
    );
    kit::row(
        canvas,
        &mut keys,
        1500,
        330,
        2070,
        108,
        40,
        &LIGHT,
        &[
            "释义", "例句", "例证", "习语", "复合", "派生", "用法", "反查", "发音", "0",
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
        1620,
        160,
        2080,
        118,
        40,
        &DARK,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        34,
    );
    kit::row(
        canvas,
        &mut keys,
        1742,
        160,
        2080,
        118,
        40,
        &DARK,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        34,
    );
    kit::row(
        canvas,
        &mut keys,
        1862,
        160,
        1880,
        118,
        40,
        &DARK,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        34,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Space,
        1990,
        1862,
        160,
        118,
        40,
        &DARK,
        "空格",
        26,
    );

    // Lower silver panel: Exit/Enter rounds and the navigation cluster.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        566,
        2320,
        200,
        180,
        -1,
        &LIGHT,
        "Exit",
        38,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        1010,
        2320,
        210,
        190,
        -1,
        &LIGHT,
        "Enter",
        38,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Up,
        1660,
        2176,
        140,
        140,
        -1,
        &LIGHT,
        "",
        24,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Down,
        1660,
        2472,
        140,
        140,
        -1,
        &LIGHT,
        "",
        24,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Left,
        1510,
        2324,
        140,
        140,
        -1,
        &LIGHT,
        "",
        24,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Right,
        1810,
        2324,
        140,
        140,
        -1,
        &LIGHT,
        "",
        24,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Modify,
        1975,
        2130,
        150,
        130,
        -1,
        &LIGHT,
        "修改",
        24,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Insert,
        1975,
        2510,
        150,
        130,
        -1,
        &LIGHT,
        "插入",
        24,
    );
    keys
}
