//! Code-drawn BBK 4680 shell.
//!
//! Coordinates are measured on res/4680.png (2299x2652): a white clamshell
//! with a cream-yellow lid surround, a white label strip, a white hinge and
//! a light deck with lime-tinted keys and green command rows.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2299, 2652);
pub(super) const DEVICE: Rect = Rect {
    x: 2,
    y: 2,
    width: 2295,
    height: 2646,
};
pub(super) const GLASS: Rect = Rect {
    x: 220,
    y: 292,
    width: 1404,
    height: 672,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00F2_F2F0;
const BODY_BOTTOM: u32 = 0x00DA_D8D2;
const BODY_EDGE: u32 = 0x00B4_B2AC;
const FRAME: u32 = 0x00EF_E8C8;
const FRAME_EDGE: u32 = 0x00B8_B18C;
const BEZEL: u32 = 0x006A_6C6C;
const BEZEL_EDGE: u32 = 0x0048_4A4A;
const GLASS_TOP: u32 = 0x005C_6353;
const GLASS_BOTTOM: u32 = 0x006A_7263;
const HINGE_TOP: u32 = 0x00F6_F6F8;
const HINGE_BOTTOM: u32 = 0x00D2_D3D7;
const BRAND: u32 = 0x002A_2A2E;
const CAPTION: u32 = 0x003A_3A40;
const DECK_TOP: u32 = 0x00F3_F2EE;
const DECK_BOTTOM: u32 = 0x00DF_DDD7;
const DECK_EDGE: u32 = 0x00B8_B6B0;

const DARK: Cap = Cap::new(0x003A_3C42, 0x0020_2226, 0x000C_0D10, 0x00EC_EDF2);
const LIGHT: Cap = Cap::new(0x00F8_F8FA, 0x00D8_D9DF, 0x0082_838A, 0x002A_2A32);
const LIME: Cap = Cap::new(0x00F0_F4E6, 0x00D4_DFC2, 0x0088_9A70, 0x0026_2E20);
const GREEN: Cap = Cap::new(0x005C_7A52, 0x003E_5A36, 0x0020_301C, 0x00F0_F4EE);

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 100, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Cream-yellow lid surround, grey bezel and panel.
    let frame = Rect {
        x: 96,
        y: 108,
        width: 1904,
        height: 944,
    };
    canvas.rounded(frame, 66, FRAME);
    canvas.rounded_ring(frame, 66, 4, FRAME_EDGE);
    canvas.rounded(
        Rect {
            x: 168,
            y: 168,
            width: 1512,
            height: 848,
        },
        40,
        BEZEL,
    );
    canvas.rounded_ring(
        Rect {
            x: 168,
            y: 168,
            width: 1512,
            height: 848,
        },
        40,
        4,
        BEZEL_EDGE,
    );
    canvas.rounded_vgrad(GLASS, 34, GLASS_TOP, GLASS_BOTTOM);
    for (index, label) in ["释义", "例句", "例证", "习语", "同反", "用法"]
        .iter()
        .enumerate()
    {
        kit::text(canvas, label, 1800, 340 + index as i32 * 100, 30, CAPTION);
    }
    for index in 0..6 {
        canvas.rounded(
            Rect {
                x: 2010,
                y: 320 + index * 100,
                width: 190,
                height: 20,
            },
            10,
            0x003C_3C42,
        );
    }
    kit::text(canvas, "步步高", 470, 172, 96, BRAND);
    kit::text(canvas, "4680", 1160, 172, 54, CAPTION);
    for (index, digit) in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]
        .iter()
        .enumerate()
    {
        kit::text(canvas, digit, 420 + index as i32 * 124, 1012, 44, CAPTION);
    }

    // White hinge band.
    let hinge = Rect {
        x: 40,
        y: 1100,
        width: 2220,
        height: 162,
    };
    canvas.rounded_vgrad(hinge, 70, HINGE_TOP, HINGE_BOTTOM);

    // Light deck.
    let deck = Rect {
        x: 30,
        y: 1300,
        width: 2240,
        height: 1310,
    };
    canvas.rounded_vgrad(deck, 70, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 70, 4, DECK_EDGE);

    // Command row: power and ten oval function keys.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        196,
        1450,
        132,
        122,
        -1,
        &DARK,
        "开关",
        24,
    );
    kit::row(
        canvas,
        &mut keys,
        1450,
        360,
        2140,
        118,
        40,
        &LIGHT,
        &[
            "释义", "例句", "例证", "习语", "同反", "用法", "查找", "反查", "发音", "0",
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

    // Lime-tinted key rows.
    kit::row(
        canvas,
        &mut keys,
        1594,
        140,
        1900,
        124,
        34,
        &LIME,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        34,
    );
    kit::row(
        canvas,
        &mut keys,
        1726,
        140,
        1900,
        124,
        34,
        &LIME,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        34,
    );
    kit::row(
        canvas,
        &mut keys,
        1858,
        140,
        1460,
        124,
        34,
        &LIME,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        34,
    );
    for (index, (label, code)) in [
        ("空格", BbkKey::Space),
        ("输入法", BbkKey::Input),
        ("中英符", BbkKey::Zy),
        ("帮助", BbkKey::Help),
    ]
    .iter()
    .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            1570 + index as i32 * 180,
            1858,
            160,
            124,
            34,
            &LIME,
            label,
            26,
        );
    }

    // Green command rows.
    kit::row(
        canvas,
        &mut keys,
        1996,
        140,
        2060,
        114,
        30,
        &GREEN,
        &[
            "目录", "双解", "十万", "下载", "跳出", "输入", "帮助", "查找",
        ],
        &[
            BbkKey::HomeMenu,
            BbkKey::Dlg,
            BbkKey::EcSw,
            BbkKey::Download,
            BbkKey::Exit,
            BbkKey::Enter,
            BbkKey::Help,
            BbkKey::Search,
        ],
        26,
    );
    kit::row(
        canvas,
        &mut keys,
        2140,
        140,
        1260,
        122,
        30,
        &GREEN,
        &["Shift", "目录", "朗文", "跳出", "输入"],
        &[
            BbkKey::Zy,
            BbkKey::HomeMenu,
            BbkKey::EcSj,
            BbkKey::Exit,
            BbkKey::Enter,
        ],
        26,
    );
    kit::text(canvas, "E-DICTIONARY", 440, 2380, 40, BRAND);
    for (code, label, x, y) in [
        (BbkKey::Up, "", 1630, 2150),
        (BbkKey::Down, "", 1630, 2450),
        (BbkKey::Left, "", 1480, 2305),
        (BbkKey::Right, "", 1780, 2305),
        (BbkKey::Modify, "修改", 1630, 2305),
        (BbkKey::Insert, "插入", 2010, 2305),
    ] {
        kit::key(
            canvas, &mut keys, code, x, y, 124, 124, -1, &GREEN, label, 22,
        );
    }
    keys
}
