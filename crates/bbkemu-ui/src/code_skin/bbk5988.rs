//! Code-drawn BBK 5988 shell.
//!
//! Coordinates are measured on res/5988.png (1075x1387): a silver clamshell
//! with a pale bezel, a silver hinge barrel with a dark slot, and a silver
//! deck with a command row of dark keys above three rows of round black keys,
//! a speaker grille and the navigation cluster.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1075, 1387);
pub(super) const DEVICE: Rect = Rect {
    x: 2,
    y: 3,
    width: 1070,
    height: 1381,
};
pub(super) const GLASS: Rect = Rect {
    x: 160,
    y: 160,
    width: 752,
    height: 348,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00E2_E3E6;
const BODY_BOTTOM: u32 = 0x00C4_C5C9;
const BODY_EDGE: u32 = 0x0096_979C;
const BEZEL: u32 = 0x00C8_C9CD;
const BEZEL_EDGE: u32 = 0x0096_979C;
const GLASS_TOP: u32 = 0x0091_A09A;
const GLASS_BOTTOM: u32 = 0x0088_9892;
const HINGE_TOP: u32 = 0x00EC_ECEF;
const HINGE_BOTTOM: u32 = 0x00B6_B7BC;
const HINGE_EDGE: u32 = 0x0088_898E;
const BRAND: u32 = 0x0046_464C;
const CAPTION: u32 = 0x0034_343A;
const DECK_TOP: u32 = 0x00E8_E8EB;
const DECK_BOTTOM: u32 = 0x00CF_D0D4;
const DECK_EDGE: u32 = 0x00A2_A3A8;

const DARK: Cap = Cap::new(0x0034_363C, 0x001A_1C20, 0x0008_090C, 0x00EC_EDF2);
const LIGHT: Cap = Cap::new(0x00F4_F4F6, 0x00D6_D7DD, 0x007C_7D84, 0x002A_2A32);
const SILVER: Cap = Cap::new(0x00F8_F8FA, 0x00D8_D9DF, 0x008A_8B92, 0x002C_2C32);

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 48, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    let bezel = Rect {
        x: 118,
        y: 104,
        width: 836,
        height: 466,
    };
    kit::screen(
        canvas,
        bezel,
        32,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        18,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    kit::text(canvas, "步步高", 490, 132, 52, BRAND);
    for (index, digit) in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]
        .iter()
        .enumerate()
    {
        kit::text(canvas, digit, 208 + index as i32 * 62, 540, 22, CAPTION);
    }

    // Silver hinge barrel with its dark centre slot.
    let hinge = Rect {
        x: 16,
        y: 598,
        width: 1042,
        height: 144,
    };
    canvas.rounded_vgrad(hinge, 50, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 50, 3, HINGE_EDGE);
    canvas.rounded(
        Rect {
            x: 424,
            y: 650,
            width: 220,
            height: 24,
        },
        12,
        0x0026_262A,
    );

    // Silver deck.
    let deck = Rect {
        x: 14,
        y: 772,
        width: 1046,
        height: 598,
    };
    canvas.rounded_vgrad(deck, 40, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 40, 3, DECK_EDGE);
    kit::text(canvas, "E-DICTIONARY", 537, 789, 22, BRAND);

    // Command row of dark rounded keys.
    kit::row(
        canvas,
        &mut keys,
        840,
        58,
        1016,
        66,
        18,
        &DARK,
        &[
            "目录", "释义", "例句", "例证", "习语", "复合", "用法", "同反", "反查", "发音",
        ],
        &[
            BbkKey::HomeMenu,
            BbkKey::Help,
            BbkKey::Search,
            BbkKey::Zy,
            BbkKey::Input,
            BbkKey::Insert,
            BbkKey::Modify,
            BbkKey::Del,
            BbkKey::Exit,
            BbkKey::Spk,
        ],
        20,
    );

    // Round black key rows.
    kit::row(
        canvas,
        &mut keys,
        928,
        58,
        1016,
        72,
        28,
        &DARK,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        28,
    );
    kit::row(
        canvas,
        &mut keys,
        1010,
        58,
        1016,
        72,
        28,
        &DARK,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        28,
    );
    kit::row(
        canvas,
        &mut keys,
        1092,
        58,
        740,
        72,
        28,
        &DARK,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        28,
    );
    for (index, (label, code)) in [("空格", BbkKey::Space), ("中英符", BbkKey::Zy)]
        .iter()
        .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            830 + index as i32 * 100,
            1092,
            86,
            72,
            28,
            &DARK,
            label,
            20,
        );
    }

    // Speaker grille and bottom keys.
    for row in 0..5 {
        for col in 0..7 {
            canvas.ellipse(110 + col * 40, 1160 + row * 24, 9, 9, 0x003A_3A40);
        }
    }
    for (index, (label, code)) in [
        ("输入法", BbkKey::Input),
        ("Shift", BbkKey::Zy),
        ("帮助", BbkKey::Help),
    ]
    .iter()
    .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            470 + index as i32 * 116,
            1176,
            102,
            60,
            24,
            &LIGHT,
            label,
            20,
        );
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        430,
        1258,
        120,
        66,
        -1,
        &SILVER,
        "Exit",
        26,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        580,
        1258,
        130,
        66,
        -1,
        &SILVER,
        "Enter",
        26,
    );
    for (code, x, y, direction) in [
        (BbkKey::Up, 850, 1185, (0, -1)),
        (BbkKey::Down, 850, 1320, (0, 1)),
        (BbkKey::Left, 770, 1250, (-1, 0)),
        (BbkKey::Right, 930, 1250, (1, 0)),
    ] {
        kit::key(canvas, &mut keys, code, x, y, 66, 66, -1, &SILVER, "", 20);
        canvas.triangle(x, y, 13, direction, CAPTION);
    }
    keys
}
