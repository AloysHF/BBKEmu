//! Code-drawn BBK 5980 shell.
//!
//! Coordinates are measured on res/5980.png (1145x1366): a silver clamshell
//! with a pale bezel and right-hand label column, a silver hinge, and a
//! silver deck whose coloured round command keys sit above three dark key
//! rows and a blue function row beside the navigation pad.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1145, 1366);
pub(super) const DEVICE: Rect = Rect {
    x: 2,
    y: 2,
    width: 1140,
    height: 1361,
};
pub(super) const GLASS: Rect = Rect {
    x: 104,
    y: 156,
    width: 712,
    height: 352,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00E6_E6E9;
const BODY_BOTTOM: u32 = 0x00C8_C9CD;
const BODY_EDGE: u32 = 0x009A_9B9F;
const BEZEL: u32 = 0x00CF_D0D3;
const BEZEL_EDGE: u32 = 0x009C_9DA1;
const GLASS_TOP: u32 = 0x0092_9F90;
const GLASS_BOTTOM: u32 = 0x008E_9A8A;
const HINGE_TOP: u32 = 0x00F0_F0F2;
const HINGE_BOTTOM: u32 = 0x00BE_BFC4;
const BRAND: u32 = 0x001F_4F9A;
const CAPTION: u32 = 0x0032_3238;
const DECK_TOP: u32 = 0x00E4_E5E8;
const DECK_BOTTOM: u32 = 0x00CC_CDD1;
const DECK_EDGE: u32 = 0x00A2_A3A8;

const DARK: Cap = Cap::new(0x0042_444A, 0x0026_282C, 0x0010_1114, 0x00EC_EDF2);
const RED: Cap = Cap::new(0x00E0_4A40, 0x00B8_2B22, 0x006E_1610, 0x00FF_FFFF);
const TEAL: Cap = Cap::new(0x004C_B0A4, 0x0024_8A7E, 0x0010_4A45, 0x00FF_FFFF);
const BLUE: Cap = Cap::new(0x0048_76C4, 0x0024_4F9A, 0x0010_2A58, 0x00FF_FFFF);

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 50, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    let bezel = Rect {
        x: 76,
        y: 88,
        width: 1004,
        height: 472,
    };
    kit::screen(
        canvas,
        bezel,
        30,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        18,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    for (index, label) in ["释义", "例句", "例证", "反义", "片语", "用法", "句型"]
        .iter()
        .enumerate()
    {
        kit::text(canvas, label, 856, 182 + index as i32 * 46, 20, CAPTION);
    }
    for row in 0..5 {
        for col in 0..2 {
            canvas.ellipse(968 + col * 44, 160 + row * 62, 12, 12, 0x0050_5056);
        }
    }
    kit::text(canvas, "步步高", 250, 62, 52, BRAND);
    kit::text(canvas, "5980", 430, 62, 34, CAPTION);
    for index in 0..10 {
        let label = if index == 9 {
            "10".to_string()
        } else {
            (index + 1).to_string()
        };
        kit::text(canvas, &label, 200 + index * 62, 538, 22, CAPTION);
    }

    // Silver hinge barrel.
    let hinge = Rect {
        x: 20,
        y: 566,
        width: 1105,
        height: 112,
    };
    canvas.rounded_vgrad(hinge, 50, HINGE_TOP, HINGE_BOTTOM);

    // Silver deck.
    let deck = Rect {
        x: 16,
        y: 700,
        width: 1113,
        height: 646,
    };
    canvas.rounded_vgrad(deck, 40, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 40, 3, DECK_EDGE);

    // Coloured round command keys.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        118,
        782,
        88,
        84,
        -1,
        &RED,
        "开关",
        20,
    );
    for (index, (label, code)) in [
        ("目录", BbkKey::HomeMenu),
        ("双解", BbkKey::Dlg),
        ("十万", BbkKey::EcSw),
        ("汉英", BbkKey::Ce),
        ("下载", BbkKey::Download),
        ("反查", BbkKey::Search),
        ("发音", BbkKey::Spk),
        ("复读", BbkKey::PgUp),
    ]
    .iter()
    .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            232 + index as i32 * 104,
            782,
            88,
            84,
            -1,
            &TEAL,
            label,
            20,
        );
    }

    // Dark key rows.
    kit::row(
        canvas,
        &mut keys,
        884,
        58,
        1088,
        74,
        20,
        &DARK,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        28,
    );
    kit::row(
        canvas,
        &mut keys,
        974,
        58,
        880,
        74,
        20,
        &DARK,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        28,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Help,
        1060,
        960,
        84,
        74,
        20,
        &DARK,
        "帮助",
        20,
    );
    kit::row(
        canvas,
        &mut keys,
        1064,
        58,
        720,
        74,
        20,
        &DARK,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        28,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Input,
        800,
        1064,
        84,
        74,
        20,
        &DARK,
        "输入法",
        20,
    );

    // Blue function row.
    kit::row(
        canvas,
        &mut keys,
        1180,
        58,
        790,
        70,
        -1,
        &BLUE,
        &["中英符", "帮助", "查找", "插入", "修改", "删除", "跳出"],
        &[
            BbkKey::Zy,
            BbkKey::Help,
            BbkKey::Search,
            BbkKey::Insert,
            BbkKey::Modify,
            BbkKey::Del,
            BbkKey::Exit,
        ],
        20,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        880,
        1180,
        82,
        70,
        -1,
        &BLUE,
        "输入",
        20,
    );
    for (code, x, y) in [
        (BbkKey::Up, 955, 1010),
        (BbkKey::Down, 955, 1205),
        (BbkKey::Left, 880, 1105),
        (BbkKey::Right, 1030, 1105),
    ] {
        kit::key(canvas, &mut keys, code, x, y, 72, 72, -1, &DARK, "", 20);
    }
    canvas.rounded(
        Rect {
            x: 400,
            y: 1300,
            width: 320,
            height: 24,
        },
        12,
        0x002A_2A2E,
    );
    keys
}
