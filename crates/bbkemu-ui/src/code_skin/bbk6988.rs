//! Code-drawn BBK 6988 shell.
//!
//! Coordinates are measured on res/6988.png (1094x1237): a black clamshell
//! with blue media tiles down both sides of the panel, a white wordmark, a
//! silver hinge, and a light deck whose round keys run from cream digits to
//! charcoal letters around a silver navigation ring.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{add_key, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1094, 1237);
pub(super) const DEVICE: Rect = Rect {
    x: 4,
    y: 4,
    width: 1086,
    height: 1229,
};
pub(super) const GLASS: Rect = Rect {
    x: 212,
    y: 84,
    width: 672,
    height: 416,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x001C_1D21;
const BODY_BOTTOM: u32 = 0x000E_0F12;
const BODY_EDGE: u32 = 0x0038_3A40;
const BEZEL: u32 = 0x0012_1316;
const BEZEL_EDGE: u32 = 0x003C_3E44;
const GLASS_TOP: u32 = 0x0067_7563;
const GLASS_BOTTOM: u32 = 0x005A_6858;
const BRAND: u32 = 0x00EC_EDF1;
const INK: u32 = 0x0024_262B;
const HINGE_TOP: u32 = 0x00F2_F2F5;
const HINGE_BOTTOM: u32 = 0x00B4_B6BC;
const DECK_TOP: u32 = 0x00DA_DBE0;
const DECK_BOTTOM: u32 = 0x00C0_C2C7;
const DECK_EDGE: u32 = 0x0090_9297;

const DARK: Cap = Cap::new(0x0034_363C, 0x001A_1C20, 0x0009_0A0C, 0x00EC_EDF2);
const LIGHT: Cap = Cap::new(0x00F8_F8FA, 0x00DA_DBE0, 0x0080_8289, 0x002A_2A30);
const SILVER: Cap = Cap::new(0x00E8_E9EC, 0x00C0_C2C8, 0x0078_7A80, 0x002A_2C32);
const TILE: Cap = Cap::new(0x0034_74D2, 0x001E_54A6, 0x000E_2C5C, 0x00FF_FFFF);

const LEFT_TILES: [&str; 4] = ["新英汉", "古汉语", "查词", "U盘"];
const RIGHT_TILES: [&str; 4] = ["双解", "现汉", "英英", "256MB"];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 64, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Panel and the blue media tiles beside it.
    kit::screen(
        canvas,
        Rect {
            x: 196,
            y: 68,
            width: 706,
            height: 448,
        },
        20,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        8,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    for (index, label) in LEFT_TILES.iter().enumerate() {
        kit::key(
            canvas,
            &mut keys,
            [BbkKey::Help, BbkKey::Search, BbkKey::Zy, BbkKey::Input][index],
            124,
            112 + index as i32 * 110,
            110,
            100,
            16,
            &TILE,
            label,
            20,
        );
    }
    for (index, label) in RIGHT_TILES.iter().enumerate() {
        kit::key(
            canvas,
            &mut keys,
            [BbkKey::Dlg, BbkKey::HomeMenu, BbkKey::EcSw, BbkKey::Ce][index],
            964,
            112 + index as i32 * 110,
            110,
            100,
            16,
            &TILE,
            label,
            20,
        );
    }
    kit::text(canvas, "步步高", 548, 566, 52, BRAND);

    // Silver hinge.
    let hinge = Rect {
        x: 56,
        y: 596,
        width: 982,
        height: 64,
    };
    canvas.rounded_vgrad(hinge, 30, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 30, 3, 0x0090_9297);

    // Light deck.
    let deck = Rect {
        x: 20,
        y: 668,
        width: 1054,
        height: 552,
    };
    canvas.rounded_vgrad(deck, 34, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 34, 3, DECK_EDGE);

    // Cream digit row.
    for index in 0..10 {
        let label = if index == 9 {
            "0".to_string()
        } else {
            (index + 1).to_string()
        };
        kit::key(
            canvas,
            &mut keys,
            kit::ROW_DIGITS[index],
            66 + index as i32 * 100,
            716,
            68,
            68,
            -1,
            &LIGHT,
            &label,
            26,
        );
    }

    // Charcoal round letter keys.
    for (index, code) in kit::ROW_QWERTY.iter().enumerate() {
        kit::key(
            canvas,
            &mut keys,
            *code,
            66 + index as i32 * 100,
            786,
            68,
            68,
            -1,
            &DARK,
            ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"][index],
            28,
        );
    }
    for (index, code) in kit::ROW_ASDF.iter().enumerate() {
        kit::key(
            canvas,
            &mut keys,
            *code,
            66 + index as i32 * 100,
            856,
            68,
            68,
            -1,
            &DARK,
            ["A", "S", "D", "F", "G", "H", "J", "K", "L"][index],
            28,
        );
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Modify,
        66,
        926,
        88,
        62,
        24,
        &LIGHT,
        "Shift",
        24,
    );
    for (index, code) in kit::ROW_ZXCV.iter().enumerate() {
        kit::key(
            canvas,
            &mut keys,
            *code,
            160 + index as i32 * 100,
            926,
            68,
            68,
            -1,
            &DARK,
            ["Z", "X", "C", "V", "B", "N", "M"][index],
            28,
        );
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Space,
        840,
        926,
        100,
        62,
        24,
        &LIGHT,
        "空格",
        22,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::PgUp,
        1008,
        856,
        64,
        64,
        -1,
        &DARK,
        "",
        20,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::PgDn,
        1008,
        926,
        64,
        64,
        -1,
        &DARK,
        "",
        20,
    );
    canvas.triangle(1008, 856, 13, (0, -1), 0x00EC_EDF2);
    canvas.triangle(1008, 926, 13, (0, 1), 0x00EC_EDF2);

    // Small function pills.
    for (index, (label, code)) in [
        ("输入法", BbkKey::Modify),
        ("中英符", BbkKey::Insert),
        ("帮助", BbkKey::Exit),
    ]
    .iter()
    .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            140 + index as i32 * 100,
            996,
            90,
            48,
            22,
            &LIGHT,
            label,
            20,
        );
    }

    // Bottom command pills, Exit/Enter and the navigation ring.
    for (index, (label, code)) in [
        ("目录", BbkKey::HomeMenu),
        ("双解", BbkKey::Dlg),
        ("跳出", BbkKey::Download),
        ("反查", BbkKey::Search),
    ]
    .iter()
    .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            100 + index as i32 * 100,
            1072,
            90,
            58,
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
        520,
        1072,
        110,
        60,
        26,
        &SILVER,
        "Exit",
        24,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        668,
        1072,
        140,
        62,
        26,
        &SILVER,
        "Enter",
        26,
    );
    canvas.ellipse_ring(895, 1080, 118, 118, 7, 0x0078_7A80);
    canvas.ellipse_vgrad(895, 1080, 112, 112, 0x00E8_E9EC, 0x00C0_C2C8);
    canvas.ellipse_ring(895, 1080, 56, 56, 4, 0x0094_969C);
    canvas.ellipse_vgrad(895, 1080, 52, 52, 0x00D8_D9DE, 0x00B4_B6BC);
    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        canvas.triangle(895 + dx * 82, 1080 + dy * 82, 14, (dx, dy), INK);
    }
    add_key(&mut keys, BbkKey::Up, 895, 1004, 74, 54);
    add_key(&mut keys, BbkKey::Down, 895, 1156, 74, 54);
    add_key(&mut keys, BbkKey::Left, 819, 1080, 54, 74);
    add_key(&mut keys, BbkKey::Right, 971, 1080, 54, 74);
    add_key(&mut keys, BbkKey::Help, 895, 1080, 88, 88);

    canvas.rounded(
        Rect {
            x: 480,
            y: 1212,
            width: 140,
            height: 14,
        },
        7,
        0x002A_2A2E,
    );
    keys
}
