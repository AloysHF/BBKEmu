//! Code-drawn BBK 6980 shell.
//!
//! Coordinates are measured on res/6980.png (1086x1448): a silver clamshell
//! with a wide lid panel, four dark side keys and a round power key, a chrome
//! hinge, and a silver deck with a speaker grille, round cream function keys,
//! charcoal key rows and a coloured bottom command row.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1086, 1448);
pub(super) const DEVICE: Rect = Rect {
    x: 4,
    y: 4,
    width: 1078,
    height: 1440,
};
pub(super) const GLASS: Rect = Rect {
    x: 92,
    y: 108,
    width: 768,
    height: 420,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00D8_D9DD;
const BODY_BOTTOM: u32 = 0x00B9_BBC0;
const BODY_EDGE: u32 = 0x008E_9095;
const BEZEL: u32 = 0x008C_918E;
const BEZEL_EDGE: u32 = 0x0058_5C5A;
const GLASS_TOP: u32 = 0x005E_6A5E;
const GLASS_BOTTOM: u32 = 0x0052_5E54;
const BRAND: u32 = 0x002A_4FA8;
const INK: u32 = 0x0026_282C;
const MUTED: u32 = 0x0050_5258;
const HINGE_TOP: u32 = 0x00F0_F0F3;
const HINGE_BOTTOM: u32 = 0x00B6_B8BD;
const DECK_TOP: u32 = 0x00DF_E0E4;
const DECK_BOTTOM: u32 = 0x00C5_C7CC;
const DECK_EDGE: u32 = 0x0098_9A9F;
const URL_BOX: u32 = 0x00E8_E9EC;

const DARK: Cap = Cap::new(0x0040_4248, 0x0024_262A, 0x000E_0F12, 0x00EC_EDF2);
const LIGHT: Cap = Cap::new(0x00F7_F7F9, 0x00D9_DADF, 0x007E_8087, 0x002A_2A30);
const SILVER: Cap = Cap::new(0x00E6_E7EA, 0x00BE_C0C5, 0x0076_787E, 0x002A_2C32);
const TEAL: Cap = Cap::new(0x004C_B0A4, 0x0024_8A7E, 0x0010_4A45, 0x00FF_FFFF);
const BLUE: Cap = Cap::new(0x0048_76C4, 0x0024_4F9A, 0x0010_2A58, 0x00FF_FFFF);

const SIDE_KEYS: [(&str, BbkKey); 4] = [
    ("插入", BbkKey::Insert),
    ("修改", BbkKey::Modify),
    ("删除", BbkKey::Del),
    ("夜光", BbkKey::Ce),
];

const CAPTIONS: [&str; 10] = [
    "释义", "例句", "例证", "反义", "片语", "用法", "句型", "变速", "复读", "发音",
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 56, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Lid: bezelled panel, four dark side keys and the round power key.
    kit::screen(
        canvas,
        Rect {
            x: 74,
            y: 90,
            width: 806,
            height: 450,
        },
        18,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        12,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    for (index, (label, code)) in SIDE_KEYS.iter().enumerate() {
        kit::key(
            canvas,
            &mut keys,
            *code,
            952,
            190 + index as i32 * 80,
            96,
            62,
            20,
            &DARK,
            label,
            26,
        );
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        958,
        556,
        96,
        96,
        -1,
        &SILVER,
        "",
        20,
    );
    kit::text(canvas, "ON/OFF", 958, 628, 18, INK);

    for index in 0..10 {
        let label = if index == 9 {
            "10".to_string()
        } else {
            (index + 1).to_string()
        };
        kit::text(canvas, &label, 150 + index * 68, 530, 22, MUTED);
    }
    kit::text(canvas, "步步高", 190, 600, 36, BRAND);
    kit::text(canvas, "电子词典 朗文6980", 420, 600, 20, MUTED);
    canvas.rounded(
        Rect {
            x: 600,
            y: 574,
            width: 230,
            height: 34,
        },
        8,
        URL_BOX,
    );
    kit::text(canvas, "http://www.eebbk.com", 715, 592, 14, INK);

    // Chrome hinge.
    let hinge = Rect {
        x: 30,
        y: 644,
        width: 1026,
        height: 72,
    };
    canvas.rounded_vgrad(hinge, 30, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 30, 3, 0x0090_9297);

    // Silver deck.
    let deck = Rect {
        x: 16,
        y: 726,
        width: 1054,
        height: 698,
    };
    canvas.rounded_vgrad(deck, 36, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 36, 3, DECK_EDGE);

    // Speaker grille, wordmark and captions.
    for row in 0..8 {
        for col in 0..10 {
            canvas.ellipse(72 + col * 21, 762 + row * 18, 4, 4, 0x003A_3C40);
        }
    }
    kit::text(canvas, "步步高", 890, 772, 36, 0x007A_7C82);
    for (x, width) in [(590, 34), (596, 22)] {
        canvas.rounded(
            Rect {
                x,
                y: 810,
                width,
                height: 8,
            },
            4,
            MUTED,
        );
    }
    kit::text(canvas, "E-DICTIONARY", 720, 818, 20, INK);
    for (index, label) in CAPTIONS.iter().enumerate() {
        kit::text(canvas, label, 75 + index as i32 * 102, 922, 24, INK);
    }

    // Round cream function keys.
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
            76 + index as i32 * 103,
            984,
            76,
            76,
            -1,
            &LIGHT,
            &label,
            26,
        );
    }

    // Charcoal key rows.
    kit::row(
        canvas,
        &mut keys,
        1054,
        42,
        1002,
        58,
        18,
        &DARK,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        28,
    );
    kit::row(
        canvas,
        &mut keys,
        1116,
        42,
        900,
        58,
        18,
        &DARK,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        28,
    );
    kit::row(
        canvas,
        &mut keys,
        1178,
        42,
        700,
        58,
        18,
        &DARK,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        28,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Space,
        750,
        1178,
        100,
        58,
        18,
        &DARK,
        "空格",
        22,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Input,
        856,
        1178,
        100,
        58,
        18,
        &DARK,
        "输入法",
        20,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Up,
        962,
        1116,
        62,
        58,
        16,
        &DARK,
        "",
        20,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Down,
        962,
        1184,
        62,
        58,
        16,
        &DARK,
        "",
        20,
    );
    canvas.triangle(962, 1116, 14, (0, -1), 0x00EC_EDF2);
    canvas.triangle(962, 1184, 14, (0, 1), 0x00EC_EDF2);

    // Bottom command row.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        74,
        1270,
        98,
        58,
        -1,
        &TEAL,
        "跳出",
        22,
    );
    for (index, (label, code)) in [
        ("目录", BbkKey::HomeMenu),
        ("双解", BbkKey::Dlg),
        ("十万", BbkKey::EcSw),
        ("汉英", BbkKey::Zy),
        ("反查", BbkKey::Search),
        ("查找", BbkKey::Help),
    ]
    .iter()
    .enumerate()
    {
        kit::key(
            canvas,
            &mut keys,
            *code,
            172 + index as i32 * 82,
            1270,
            74,
            58,
            -1,
            &SILVER,
            label,
            20,
        );
    }
    for (code, x, direction) in [
        (BbkKey::Left, 720, (-1, 0)),
        (BbkKey::Down, 784, (0, 1)),
        (BbkKey::Right, 848, (1, 0)),
    ] {
        kit::key(canvas, &mut keys, code, x, 1270, 58, 58, -1, &DARK, "", 20);
        canvas.triangle(x, 1270, 12, direction, 0x00EC_EDF2);
    }
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        946,
        1270,
        98,
        58,
        -1,
        &BLUE,
        "输入",
        22,
    );

    canvas.rounded(
        Rect {
            x: 430,
            y: 1398,
            width: 240,
            height: 22,
        },
        11,
        0x002A_2A2E,
    );
    keys
}
