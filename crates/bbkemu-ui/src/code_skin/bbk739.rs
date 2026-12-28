//! Code-drawn BBK BA739 shell.
//!
//! Coordinates are measured on res/739.png (1071x1432): a blue-rimmed silver
//! clamshell with a curved blue bezel, a green-grey panel, a printed book
//! sticker, a rectangular speaker grille and cream rounded keys with blue
//! secondary legends.

use bbkemu_core::input::BbkKey;

use super::bbk7xx;
use super::{Canvas, CapStyle, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1071, 1432);
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 0,
    width: 1071,
    height: 1432,
};
pub(super) const GLASS: Rect = Rect {
    x: 190,
    y: 142,
    width: 646,
    height: 262,
};
pub(super) const COLOUR: bool = false;

const BLUE_EDGE: u32 = 0x005A_8FD4;
const BLUE_TOP: u32 = 0x007F_B3EE;
const BLUE_BOTTOM: u32 = 0x0044_7BC4;
const RIM_TOP: u32 = 0x00F0_F1F5;
const LID_TOP: u32 = 0x00CF_D1D8;
const LID_BOTTOM: u32 = 0x00DF_E1E6;
const BEZEL_TOP: u32 = 0x005C_95DA;
const BEZEL_BOTTOM: u32 = 0x004B_83CA;
const GLASS_TOP: u32 = 0x00A5_B9B1;
const GLASS_BOTTOM: u32 = 0x009D_B1A9;
const DECK_TOP: u32 = 0x00D2_D5DC;
const DECK_BOTTOM: u32 = 0x00C3_C6CE;
const INK: u32 = 0x001E_2228;
const WHITE: u32 = 0x00F4_F5F7;
const BLUE_INK: u32 = 0x001E_5E9E;

const CREAM: CapStyle = CapStyle {
    top: 0x00E4_E0CE,
    bottom: 0x00C6_C2AE,
    edge: 0x006E_6A5C,
};
const TEAL: CapStyle = CapStyle {
    top: 0x004D_96B4,
    bottom: 0x002D_6E8C,
    edge: 0x0020_4258,
};
const GOLD: CapStyle = CapStyle {
    top: 0x00C6_B06A,
    bottom: 0x009C_8546,
    edge: 0x0060_5230,
};
const RED: CapStyle = CapStyle {
    top: 0x00DC_384C,
    bottom: 0x00AD_1E30,
    edge: 0x0060_1420,
};

const BODY_OUTER: &[(i32, i32)] = &[
    (521, -4),
    (72, 21),
    (12, 45),
    (4, 69),
    (6, 672),
    (-3, 696),
    (-2, 1371),
    (8, 1395),
    (130, 1419),
    (505, 1435),
    (543, 1435),
    (936, 1419),
    (1062, 1395),
    (1073, 1347),
    (1074, 696),
    (1063, 672),
    (1064, 69),
    (1057, 45),
    (1001, 21),
    (574, -4),
];
const BODY_RIM: &[(i32, i32)] = &[
    (521, 7),
    (78, 30),
    (18, 54),
    (11, 77),
    (17, 673),
    (8, 696),
    (5, 1363),
    (14, 1386),
    (135, 1410),
    (505, 1424),
    (543, 1424),
    (931, 1410),
    (1056, 1386),
    (1065, 1339),
    (1063, 696),
    (1052, 673),
    (1057, 77),
    (1051, 54),
    (995, 30),
    (574, 7),
];
const BODY_INNER: &[(i32, i32)] = &[
    (521, 20),
    (85, 41),
    (26, 64),
    (20, 87),
    (30, 673),
    (21, 697),
    (14, 1352),
    (22, 1376),
    (142, 1399),
    (506, 1411),
    (543, 1411),
    (924, 1399),
    (1048, 1376),
    (1057, 1329),
    (1050, 697),
    (1039, 673),
    (1048, 87),
    (1043, 64),
    (988, 41),
    (573, 20),
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(60);

    bbk7xx::body(
        canvas,
        BODY_OUTER,
        BODY_RIM,
        BODY_INNER,
        BLUE_EDGE,
        BLUE_TOP,
        BLUE_BOTTOM,
        LID_TOP,
        LID_BOTTOM,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 494,
            y: 4,
            width: 84,
            height: 30,
        },
        8,
        BLUE_TOP,
        BLUE_BOTTOM,
    );
    // Curved blue bezel and green-grey panel.
    let bezel = Rect {
        x: 100,
        y: 95,
        width: 880,
        height: 395,
    };
    canvas.rounded_vgrad(bezel, 26, BEZEL_TOP, BEZEL_BOTTOM);
    canvas.rounded_ring(bezel, 26, 3, 0x0030_649E);
    canvas.rounded_vgrad(GLASS, 4, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(GLASS, 4, 2, 0x0018_2420);
    canvas.text_centered_bold("步步高", 537, 84, 52, 0x0034_3A42, 2, 2);
    canvas.text_centered_bold("步步高", 535, 81, 52, WHITE, 2, 2);

    for (i, label) in ["同义", "反义", "派生", "复合"].iter().enumerate() {
        let y = 165 + i as i32 * 34;
        canvas.ellipse(850, y, 13, 7, WHITE);
        canvas.text_centered(label, 905, y, 24, WHITE);
    }
    for i in 1..=6 {
        let x = 279 + (i - 1) * 74;
        canvas.rounded(Rect::centered(x as usize, 435, 36, 34), 4, WHITE);
        canvas.text_centered(&i.to_string(), x, 435, 26, BLUE_INK);
    }

    // Printed E-DICTIONARY lines, book sticker and URL.
    canvas.text_centered("E-DICTIONARY 电子词典 BA739", 340, 522, 22, INK);
    canvas.text_centered("上海译文出版社《新英汉小词典》", 285, 574, 20, BLUE_INK);
    canvas.text_centered(
        "商务印书馆国际有限公司《汉英双解新华字典》",
        385,
        615,
        20,
        BLUE_INK,
    );
    canvas.rounded(
        Rect {
            x: 810,
            y: 430,
            width: 160,
            height: 135,
        },
        8,
        WHITE,
    );
    canvas.rounded(
        Rect {
            x: 890,
            y: 435,
            width: 86,
            height: 118,
        },
        6,
        0x00E8_2C24,
    );
    canvas.rounded(
        Rect {
            x: 820,
            y: 448,
            width: 74,
            height: 96,
        },
        6,
        0x002B_4CA0,
    );
    canvas.text_centered("新英汉", 930, 470, 20, WHITE);
    canvas.rounded_ring(
        Rect {
            x: 810,
            y: 430,
            width: 160,
            height: 135,
        },
        8,
        3,
        0x00C0_3A32,
    );
    canvas.rounded_ring(
        Rect {
            x: 700,
            y: 600,
            width: 270,
            height: 34,
        },
        4,
        2,
        BLUE_INK,
    );
    canvas.text_centered("http://www.gdbbk.com", 835, 617, 20, BLUE_INK);

    // Blue-and-chrome hinge barrel.
    let h = Rect {
        x: 60,
        y: 670,
        width: 950,
        height: 52,
    };
    canvas.rounded_vgrad(h, 12, 0x00AC_C8EC, 0x005A_84C4);
    canvas.rounded_ring(h, 12, 3, 0x0038_6096);
    for x in [100, 855] {
        canvas.rounded_vgrad(
            Rect {
                x,
                y: 668,
                width: 118,
                height: 56,
            },
            16,
            0x0068_A4E8,
            0x003C_74C0,
        );
    }
    canvas.rounded_vgrad(
        Rect {
            x: 535,
            y: 676,
            width: 175,
            height: 42,
        },
        8,
        0x00D2_D5DC,
        0x0086_8A94,
    );

    // Keyboard deck.
    let deck = Rect {
        x: 8,
        y: 722,
        width: 1055,
        height: 700,
    };
    canvas.rounded_vgrad(deck, 36, RIM_TOP, 0x00A5_A8B0);
    canvas.rounded_vgrad(
        Rect {
            x: 16,
            y: 728,
            width: 1039,
            height: 686,
        },
        32,
        DECK_TOP,
        DECK_BOTTOM,
    );

    // Rectangular speaker grille and deck branding.
    canvas.rounded(
        Rect {
            x: 88,
            y: 755,
            width: 322,
            height: 160,
        },
        16,
        0x00BE_C1C9,
    );
    for row in 0..13 {
        for col in 0..16 {
            canvas.ellipse(100 + col * 20, 766 + row * 12, 4, 4, 0x001C_1E22);
        }
    }
    canvas.text_centered_bold("步步高", 890, 795, 44, 0x0080_848C, 2, 2);
    canvas.text_centered("E-DICTIONARY 真人发音 网络下载", 770, 880, 24, 0x005C_6068);

    // Function row.
    let f: [(BbkKey, &str, CapStyle, i32); 9] = [
        (BbkKey::OnOff, "", RED, 100),
        (BbkKey::Download, "发音", TEAL, 190),
        (BbkKey::Dlg, "下载", TEAL, 290),
        (BbkKey::EcSj, "英汉词典", GOLD, 410),
        (BbkKey::EcSw, "汉英词典", GOLD, 530),
        (BbkKey::HomeMenu, "新华双解", GOLD, 650),
        (BbkKey::Ce, "同/反", TEAL, 765),
        (BbkKey::Spk, "派/复", TEAL, 875),
        (BbkKey::Help, "目录", CREAM, 985),
    ];
    for &(code, label, look, x) in &f {
        bbk7xx::rounded_key(
            canvas,
            &mut keys,
            code,
            x,
            985,
            82,
            56,
            24,
            look,
            0x00E8_EAEE,
            label,
            20,
            WHITE,
        );
    }

    // Four QWERTY rows with blue secondary legends.
    #[allow(clippy::type_complexity)]
    let rows: [(&[(&str, BbkKey, &str)], i32); 4] = [
        (
            &[
                ("Q", BbkKey::Q, "sin⁻¹"),
                ("W", BbkKey::W, "cos⁻¹"),
                ("E", BbkKey::E, "tan⁻¹"),
                ("R", BbkKey::R, "hyp"),
                ("T", BbkKey::T, "7"),
                ("Y", BbkKey::Y, "8"),
                ("U", BbkKey::U, "9"),
                ("I", BbkKey::I, "÷"),
                ("O", BbkKey::O, "MC"),
                ("P", BbkKey::P, ""),
            ],
            1067,
        ),
        (
            &[
                ("A", BbkKey::A, "In"),
                ("S", BbkKey::S, "log"),
                ("D", BbkKey::D, "√"),
                ("F", BbkKey::F, "+/-"),
                ("G", BbkKey::G, "4"),
                ("H", BbkKey::H, "5"),
                ("J", BbkKey::J, "6"),
                ("K", BbkKey::K, "×"),
                ("L", BbkKey::L, "MR"),
                ("跳出", BbkKey::Exit, "PgDn"),
            ],
            1152,
        ),
        (
            &[
                ("Z", BbkKey::Z, "xʸ"),
                ("X", BbkKey::X, "1/X"),
                ("C", BbkKey::C, "Exp"),
                ("V", BbkKey::V, "C"),
                ("B", BbkKey::B, "1"),
                ("N", BbkKey::N, "2"),
                ("M", BbkKey::M, "3"),
                ("▲", BbkKey::Up, "-"),
                ("−", BbkKey::PgUp, "M-"),
                ("求助", BbkKey::Help, ""),
            ],
            1237,
        ),
        (
            &[
                ("删除", BbkKey::Del, ""),
                ("中英", BbkKey::EcSw, ""),
                ("空格", BbkKey::Space, ""),
                ("*", BbkKey::Zy, "AC"),
                ("?", BbkKey::Key0, "0"),
                ("▪", BbkKey::Input, ""),
                ("◀", BbkKey::Left, "="),
                ("▼", BbkKey::Down, "+"),
                ("▶", BbkKey::Right, "M+"),
                ("输入", BbkKey::Enter, ""),
            ],
            1322,
        ),
    ];
    for (row, (items, y)) in rows.iter().enumerate() {
        for (col, (label, code, sup)) in items.iter().enumerate() {
            let x = 90 + col as i32 * 99;
            let teal = matches!((row, col), (0, 1..=3) | (0, 7..=8) | (3, 9));
            let (look, ink) = if teal { (TEAL, WHITE) } else { (CREAM, INK) };
            bbk7xx::rounded_key(
                canvas,
                &mut keys,
                *code,
                x,
                *y,
                84,
                60,
                18,
                look,
                0x00E8_EAEE,
                label,
                34,
                ink,
            );
            if !sup.is_empty() {
                canvas.text_centered(sup, x + 24, *y - 16, 18, BLUE_INK);
            }
        }
    }

    canvas.rounded(
        Rect {
            x: 495,
            y: 1385,
            width: 82,
            height: 30,
        },
        4,
        0x002A_2C30,
    );
    keys
}
