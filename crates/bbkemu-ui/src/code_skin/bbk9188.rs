//! Code-drawn BBK 9188 shell.
//!
//! Coordinates are measured on res/9188.png (1091x1406): a silver clamshell
//! with a wide panel in a ribbed lid frame, a chrome hinge, and a silver deck
//! holding a speaker grille, two rows of cream number keys, charcoal letter
//! rows, a bottom command strip and a diamond of round navigation keys.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1091, 1406);
pub(super) const DEVICE: Rect = Rect {
    x: 4,
    y: 4,
    width: 1083,
    height: 1398,
};
pub(super) const GLASS: Rect = Rect {
    x: 164,
    y: 84,
    width: 760,
    height: 472,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00DD_DFE2;
const BODY_BOTTOM: u32 = 0x00C2_C5C9;
const BODY_EDGE: u32 = 0x0096_999E;
const BEZEL: u32 = 0x00A9_AEAD;
const BEZEL_EDGE: u32 = 0x0064_6968;
const GLASS_TOP: u32 = 0x0062_6F6A;
const GLASS_BOTTOM: u32 = 0x0056_635E;
const BRAND: u32 = 0x0038_3A3E;
const INK: u32 = 0x0026_282C;
const HINGE_TOP: u32 = 0x00F2_F2F4;
const HINGE_BOTTOM: u32 = 0x00B0_B3B8;
const DECK_TOP: u32 = 0x00E0_E2E5;
const DECK_BOTTOM: u32 = 0x00C8_CACF;
const DECK_EDGE: u32 = 0x009A_9CA1;

const DARK: Cap = Cap::new(0x003C_3E44, 0x0020_2226, 0x000B_0C0F, 0x00EC_EDF2);
const LIGHT: Cap = Cap::new(0x00F8_F8FA, 0x00D9_DADF, 0x007E_8087, 0x002A_2A30);
const SILVER: Cap = Cap::new(0x00E8_E9EC, 0x00C0_C2C8, 0x0078_7A80, 0x002A_2C32);
const RED: Cap = Cap::new(0x00E4_5A50, 0x00B8_2B22, 0x006E_1610, 0x00FF_FFFF);

const CAPTIONS: [&str; 10] = ["MC", "MR", "MS", "M+", "M-", "x!", "x²", "10ˣ", "eˣ", "log"];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 56, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Lid frame with its ribbed side strips, panel and brand.
    let lid = Rect {
        x: 60,
        y: 40,
        width: 970,
        height: 520,
    };
    canvas.rounded_vgrad(lid, 36, 0x00E9_EAED, 0x00D4_D6DA);
    canvas.rounded_ring(lid, 36, 4, 0x009A_9DA2);
    for side in [0, 1] {
        let x = if side == 0 { 68 } else { 962 };
        for index in 0..22 {
            canvas.line(x, 90 + index * 20, x + 60, 90 + index * 20, 2, 0x00B4_B7BC);
        }
    }
    kit::screen(
        canvas,
        Rect {
            x: 130,
            y: 54,
            width: 830,
            height: 530,
        },
        26,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        10,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    kit::text(canvas, "步步高", 546, 568, 36, BRAND);

    // Chrome hinge.
    let hinge = Rect {
        x: 30,
        y: 604,
        width: 1030,
        height: 76,
    };
    canvas.rounded_vgrad(hinge, 32, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 32, 3, 0x008E_9196);

    // Silver deck.
    let deck = Rect {
        x: 16,
        y: 694,
        width: 1060,
        height: 696,
    };
    canvas.rounded_vgrad(deck, 36, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 36, 3, DECK_EDGE);

    // Speaker grille.
    for row in 0..6 {
        for col in 0..10 {
            canvas.ellipse(158 + col * 24, 744 + row * 20, 5, 5, 0x0038_3A3E);
        }
    }
    for (index, label) in CAPTIONS.iter().enumerate() {
        kit::text(canvas, label, 430 + index as i32 * 52, 806, 14, INK);
    }

    // Two rows of cream number keys and the round power key.
    for index in 0..10 {
        let label = if index == 9 {
            "0".to_string()
        } else {
            (index + 1).to_string()
        };
        let (row, col) = (index / 5, index % 5);
        kit::key(
            canvas,
            &mut keys,
            kit::ROW_DIGITS[index],
            478 + col as i32 * 82,
            790 + row as i32 * 54,
            76,
            46,
            -1,
            &LIGHT,
            &label,
            24,
        );
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        967,
        789,
        62,
        62,
        -1,
        &RED,
        "",
        20,
    );

    // Charcoal letter rows.
    kit::row(
        canvas,
        &mut keys,
        905,
        42,
        860,
        52,
        14,
        &DARK,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        26,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Del,
        940,
        905,
        86,
        52,
        14,
        &DARK,
        "删除",
        22,
    );
    kit::row(
        canvas,
        &mut keys,
        972,
        42,
        780,
        52,
        14,
        &DARK,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        26,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Space,
        890,
        972,
        100,
        52,
        14,
        &DARK,
        "空格",
        22,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Modify,
        90,
        1041,
        88,
        52,
        14,
        &DARK,
        "Shift",
        22,
    );
    kit::row(
        canvas,
        &mut keys,
        1041,
        150,
        710,
        52,
        14,
        &DARK,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        26,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Up,
        840,
        1041,
        80,
        52,
        14,
        &DARK,
        "",
        20,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Down,
        990,
        1041,
        80,
        52,
        14,
        &DARK,
        "",
        20,
    );
    canvas.triangle(840, 1041, 13, (0, -1), 0x00EC_EDF2);
    canvas.triangle(990, 1041, 13, (0, 1), 0x00EC_EDF2);

    // Bottom command strip.
    for (label, code, x, width) in [
        ("目录", BbkKey::HomeMenu, 80, 82),
        ("发音", BbkKey::Spk, 215, 82),
        ("输入法", BbkKey::Input, 310, 82),
        ("帮助", BbkKey::Help, 405, 82),
    ] {
        kit::key(
            canvas, &mut keys, code, x, 1135, width, 54, 16, &LIGHT, label, 20,
        );
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        590,
        1135,
        130,
        54,
        -1,
        &SILVER,
        "跳出",
        22,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        725,
        1135,
        130,
        54,
        -1,
        &SILVER,
        "输入",
        22,
    );

    // Round navigation diamond.
    for (code, x, y) in [
        (BbkKey::Up, 925, 1103),
        (BbkKey::Down, 925, 1219),
        (BbkKey::Left, 841, 1156),
        (BbkKey::Right, 1009, 1156),
    ] {
        kit::key(canvas, &mut keys, code, x, y, 70, 70, -1, &DARK, "", 20);
    }
    canvas.triangle(925, 1103, 13, (0, -1), 0x00EC_EDF2);
    canvas.triangle(925, 1219, 13, (0, 1), 0x00EC_EDF2);
    canvas.triangle(841, 1156, 13, (-1, 0), 0x00EC_EDF2);
    canvas.triangle(1009, 1156, 13, (1, 0), 0x00EC_EDF2);

    kit::text(canvas, "外语通9188", 190, 1262, 36, INK);
    canvas.rounded(
        Rect {
            x: 440,
            y: 1350,
            width: 220,
            height: 24,
        },
        12,
        0x002A_2A2E,
    );
    keys
}
