//! Code-drawn BBK 9288T shell.
//!
//! Coordinates are measured on res/9288T.png (1133x1305): a white clamshell
//! with a silver bezel, a row of cream oval command keys above a blue
//! keyboard, and a bottom strip of pale function keys beside the arrow pad.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1133, 1305);
pub(super) const DEVICE: Rect = Rect {
    x: 6,
    y: 4,
    width: 1120,
    height: 1296,
};
pub(super) const GLASS: Rect = Rect {
    x: 160,
    y: 100,
    width: 808,
    height: 376,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00F4_F4F6;
const BODY_BOTTOM: u32 = 0x00E4_E5E8;
const BODY_EDGE: u32 = 0x00B6_B8BD;
const BEZEL: u32 = 0x00CF_D3D8;
const BEZEL_EDGE: u32 = 0x008C_9096;
const GLASS_TOP: u32 = 0x007E_8E8A;
const GLASS_BOTTOM: u32 = 0x0071_817D;
const BRAND: u32 = 0x004A_4C52;
const INK: u32 = 0x0026_282E;
const HINGE_TOP: u32 = 0x00F6_F6F8;
const HINGE_BOTTOM: u32 = 0x00C6_C8CD;
const DECK_TOP: u32 = 0x00F2_F2F4;
const DECK_BOTTOM: u32 = 0x00E2_E3E6;
const DECK_EDGE: u32 = 0x00B4_B6BB;

const BLUE: Cap = Cap::new(0x004C_7CC8, 0x002E_5CA6, 0x001A_3868, 0x00F2_F6FF);
const LIGHTBLUE: Cap = Cap::new(0x006A_9AD8, 0x0044_74B6, 0x0024_4472, 0x00FF_FFFF);
const WHITE_BLUE: Cap = Cap::new(0x00F8_F8FA, 0x00DA_DCE1, 0x008A_8E96, 0x002E_5CAA);
const LIGHT: Cap = Cap::new(0x00F6_F6F8, 0x00D8_DADF, 0x0088_8A92, 0x0024_282E);

const TOP_KEYS: [(&str, BbkKey); 5] = [
    ("开始", BbkKey::Spk),
    ("翻译", BbkKey::Search),
    ("朗文", BbkKey::HomeMenu),
    ("考场", BbkKey::EcSw),
    ("灯光", BbkKey::Ce),
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 44, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Lid bezel, panel and wordmark.
    kit::screen(
        canvas,
        Rect {
            x: 120,
            y: 66,
            width: 884,
            height: 436,
        },
        26,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        10,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    kit::text(canvas, "步步高", 566, 548, 36, BRAND);

    // Hinge.
    let hinge = Rect {
        x: 30,
        y: 576,
        width: 1072,
        height: 74,
    };
    canvas.rounded_vgrad(hinge, 30, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 30, 3, 0x0098_9A9F);

    // White deck.
    let deck = Rect {
        x: 16,
        y: 662,
        width: 1100,
        height: 628,
    };
    canvas.rounded_vgrad(deck, 34, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 34, 3, DECK_EDGE);

    // Speaker grille, oval command keys and the power key.
    for row in 0..5 {
        for col in 0..8 {
            canvas.ellipse(70 + col * 24, 706 + row * 16, 4, 4, 0x0038_3A40);
        }
    }
    for (index, (label, code)) in TOP_KEYS.iter().enumerate() {
        kit::key(
            canvas,
            &mut keys,
            *code,
            502 + index as i32 * 87,
            750,
            80,
            56,
            -1,
            &WHITE_BLUE,
            label,
            20,
        );
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        940,
        750,
        72,
        56,
        -1,
        &WHITE_BLUE,
        "开关",
        20,
    );
    kit::text(canvas, "MIC", 1030, 750, 14, INK);

    // Blue keyboard.
    kit::row(
        canvas,
        &mut keys,
        880,
        60,
        980,
        44,
        12,
        &LIGHTBLUE,
        &["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
        &kit::ROW_DIGITS,
        22,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Dlg,
        1040,
        880,
        80,
        44,
        12,
        &LIGHTBLUE,
        "发音",
        20,
    );
    kit::row(
        canvas,
        &mut keys,
        930,
        60,
        1000,
        52,
        14,
        &BLUE,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        26,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::EcSj,
        1050,
        930,
        80,
        52,
        14,
        &BLUE,
        "音量",
        20,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Space,
        100,
        984,
        120,
        50,
        14,
        &BLUE,
        "空格",
        22,
    );
    kit::row(
        canvas,
        &mut keys,
        984,
        180,
        940,
        50,
        14,
        &BLUE,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        26,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Up,
        1010,
        984,
        90,
        50,
        14,
        &BLUE,
        "",
        20,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Modify,
        100,
        1038,
        120,
        50,
        14,
        &BLUE,
        "Shift",
        22,
    );
    kit::row(
        canvas,
        &mut keys,
        1038,
        180,
        740,
        50,
        14,
        &BLUE,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        26,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Down,
        1010,
        1038,
        90,
        50,
        14,
        &BLUE,
        "",
        20,
    );
    canvas.triangle(1010, 984, 13, (0, -1), 0x00F2_F6FF);
    canvas.triangle(1010, 1038, 13, (0, 1), 0x00F2_F6FF);

    // Bottom strip: pale function pills and the arrow pad.
    for (index, (label, code)) in [
        ("目录", BbkKey::Insert),
        ("删除", BbkKey::Del),
        ("输入法", BbkKey::Input),
        ("帮助", BbkKey::Help),
        ("跳出", BbkKey::Exit),
        ("输入", BbkKey::Enter),
    ]
    .iter()
    .enumerate()
    {
        let (x, width) = match index {
            0 => (90, 90),
            1 => (190, 90),
            2 => (290, 100),
            3 => (400, 90),
            4 => (500, 90),
            _ => (600, 90),
        };
        kit::key(
            canvas, &mut keys, *code, x, 1094, width, 50, 14, &LIGHT, label, 20,
        );
    }
    for (code, x, direction) in [
        (BbkKey::Left, 770, (-1, 0)),
        (BbkKey::Down, 860, (0, 1)),
        (BbkKey::Right, 950, (1, 0)),
    ] {
        kit::key(canvas, &mut keys, code, x, 1094, 76, 50, 14, &BLUE, "", 20);
        canvas.triangle(x, 1094, 13, direction, 0x00F2_F6FF);
    }

    canvas.rounded(
        Rect {
            x: 470,
            y: 1218,
            width: 190,
            height: 20,
        },
        10,
        0x002A_2A2E,
    );
    keys
}
