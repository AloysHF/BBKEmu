//! Code-drawn BBK BA717 shell.
//!
//! Coordinates are measured on res/717.png (1149x1368): a rounded silver
//! clamshell with a chrome rim and blue top rail, a dark grey bezel around a
//! deep green-grey panel, an "inside" sticker on the left, a chrome hinge
//! barrel, a dotted speaker grille and a keyboard deck with two coloured
//! function rows above four oval key rows.

use bbkemu_core::input::BbkKey;

use super::{add_key, cap, Canvas, CapStyle, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1149, 1368);
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 0,
    width: 1149,
    height: 1368,
};
pub(super) const GLASS: Rect = Rect {
    x: 190,
    y: 180,
    width: 740,
    height: 318,
};
pub(super) const COLOUR: bool = false;

const LID_TOP: u32 = 0x00AA_ABAE;
const LID_BOTTOM: u32 = 0x00C2_C4C8;
const RIM_TOP: u32 = 0x00D8_D9DC;
const RIM_BOTTOM: u32 = 0x0098_9B9F;
const RAIL_TOP: u32 = 0x001F_3A8E;
const RAIL_BOTTOM: u32 = 0x0012_265E;
const BEZEL_TOP: u32 = 0x004B_4F53;
const BEZEL_BOTTOM: u32 = 0x0041_4549;
const GLASS_TOP: u32 = 0x0039_493F;
const GLASS_BOTTOM: u32 = 0x0032_4238;
const DECK_TOP: u32 = 0x00CA_CDCF;
const DECK_BOTTOM: u32 = 0x00B6_B9BE;
const INK: u32 = 0x0020_2428;
const WHITE: u32 = 0x00F2_F3F5;

const GREY: CapStyle = CapStyle {
    top: 0x00C0_C3C6,
    bottom: 0x0092_9397,
    edge: 0x0044_4240,
};
const TEAL: CapStyle = CapStyle {
    top: 0x0050_7B89,
    bottom: 0x001A_5965,
    edge: 0x0018_343A,
};
const GREEN: CapStyle = CapStyle {
    top: 0x005E_AB71,
    bottom: 0x002C_7447,
    edge: 0x0020_4A2E,
};
const BEIGE: CapStyle = CapStyle {
    top: 0x00CE_C0A6,
    bottom: 0x00A2_947C,
    edge: 0x0060_5848,
};
const RED: CapStyle = CapStyle {
    top: 0x00D8_5E60,
    bottom: 0x00AD_3A3E,
    edge: 0x0068_282C,
};

/// Silhouette rings traced from the alpha edge of res/717.png.
const BODY_OUTER: &[(i32, i32)] = &[
    (542, -4),
    (193, 20),
    (114, 45),
    (55, 69),
    (28, 93),
    (3, 141),
    (-3, 189),
    (-4, 624),
    (5, 672),
    (4, 1179),
    (17, 1251),
    (57, 1299),
    (101, 1323),
    (213, 1348),
    (537, 1371),
    (601, 1371),
    (916, 1347),
    (1044, 1323),
    (1091, 1299),
    (1115, 1275),
    (1144, 1203),
    (1143, 648),
    (1152, 624),
    (1151, 165),
    (1121, 93),
    (1095, 69),
    (952, 21),
    (605, -4),
];
const BODY_RIM: &[(i32, i32)] = &[
    (542, 7),
    (198, 30),
    (120, 54),
    (61, 78),
    (36, 101),
    (11, 149),
    (5, 197),
    (7, 625),
    (16, 672),
    (12, 1171),
    (25, 1243),
    (63, 1290),
    (107, 1314),
    (218, 1338),
    (537, 1360),
    (600, 1360),
    (911, 1338),
    (1038, 1315),
    (1083, 1291),
    (1107, 1267),
    (1136, 1195),
    (1132, 648),
    (1141, 625),
    (1143, 172),
    (1113, 101),
    (1087, 77),
    (946, 30),
    (604, 7),
];
const BODY_INNER: &[(i32, i32)] = &[
    (542, 20),
    (204, 42),
    (127, 65),
    (69, 88),
    (44, 111),
    (20, 158),
    (15, 205),
    (20, 626),
    (29, 672),
    (22, 1162),
    (33, 1233),
    (71, 1280),
    (114, 1303),
    (224, 1326),
    (537, 1347),
    (599, 1347),
    (904, 1327),
    (1030, 1304),
    (1075, 1281),
    (1098, 1258),
    (1126, 1187),
    (1119, 649),
    (1128, 626),
    (1133, 181),
    (1104, 110),
    (1079, 87),
    (939, 41),
    (603, 20),
];

#[allow(clippy::too_many_arguments)]
fn oval(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    code: BbkKey,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    look: CapStyle,
    label: &str,
    size: u8,
    ink: u32,
) {
    // Bright printed rim around the dark cap outline.
    canvas.ellipse(x, y, w / 2 + 2, h / 2 + 2, 0x00D8_D9DC);
    cap(canvas, x, y, w, h, look);
    if !label.is_empty() {
        canvas.text_centered(label, x, y, size, ink);
    }
    add_key(keys, code, x, y, w, h);
}

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(60);

    // Chrome-rimmed silver body and blue hinge rail on the top edge.
    canvas.poly_vgrad(BODY_OUTER, 0x0062_6468, 0x0054_565A);
    canvas.poly_vgrad(BODY_RIM, RIM_TOP, RIM_BOTTOM);
    canvas.poly_vgrad(BODY_INNER, LID_TOP, LID_BOTTOM);
    canvas.rounded_vgrad(
        Rect {
            x: 270,
            y: 6,
            width: 610,
            height: 24,
        },
        10,
        RAIL_TOP,
        RAIL_BOTTOM,
    );
    canvas.rounded(
        Rect {
            x: 538,
            y: 10,
            width: 74,
            height: 26,
        },
        6,
        0x00D8_D3C2,
    );

    // Brand wordmark with dark drop shadow.
    canvas.text_centered_bold("步步高", 578, 121, 52, 0x0044_464B, 2, 2);
    canvas.text_centered_bold("步步高", 575, 118, 52, WHITE, 2, 2);

    // Dark bezel and LCD glass.
    let bezel = Rect {
        x: 134,
        y: 140,
        width: 902,
        height: 415,
    };
    canvas.rounded_vgrad(bezel, 24, BEZEL_TOP, BEZEL_BOTTOM);
    canvas.rounded_ring(bezel, 24, 3, 0x0034_383B);
    canvas.rounded_vgrad(GLASS, 4, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(GLASS, 4, 2, 0x0018_241E);

    // Vertical function labels on the right side of the bezel.
    for (i, label) in ["同义", "反义", "派生", "复合"].iter().enumerate() {
        let y = 228 + i as i32 * 40;
        canvas.ellipse(930, y, 13, 8, WHITE);
        canvas.text_centered(label, 990, y, 24, WHITE);
    }

    // Printed digits below the glass.
    for i in 1..=6 {
        let x = 325 + (i - 1) * 84;
        canvas.text_centered(&i.to_string(), x, 520, 30, WHITE);
    }

    // "inside" sticker: red/blue book stack + blue oval wordmark.
    canvas.rounded(
        Rect {
            x: 40,
            y: 350,
            width: 100,
            height: 140,
        },
        6,
        0x00D8_2A20,
    );
    canvas.rounded(
        Rect {
            x: 62,
            y: 398,
            width: 92,
            height: 90,
        },
        6,
        0x001C_4E9E,
    );
    canvas.ellipse(138, 512, 104, 54, WHITE);
    canvas.ellipse_ring(138, 512, 100, 50, 6, 0x0022_55B0);
    canvas.text_centered_bold("inside", 138, 516, 38, 0x0024_3B8C, 2, 1);

    // Printed E-DICTIONARY and copyright lines.
    canvas.text_centered("E-DICTIONARY 电子词典 BA717", 470, 590, 22, INK);
    canvas.text_centered("上海译文出版社《新英汉小词典》", 840, 590, 20, INK);
    canvas.text_centered(
        "商务印书馆国际有限公司《汉英双解新华字典》",
        640,
        622,
        20,
        INK,
    );

    // Chrome hinge barrel with dark central recess and bright end caps.
    let hinge = Rect {
        x: 44,
        y: 654,
        width: 1060,
        height: 56,
    };
    canvas.rounded_vgrad(hinge, 12, 0x00A8_AAAF, 0x005C_5E63);
    canvas.rounded_ring(hinge, 12, 3, 0x005C_5E64);
    for (x, w) in [(160, 268), (720, 264)] {
        canvas.rounded_vgrad(
            Rect {
                x,
                y: 656,
                width: w,
                height: 52,
            },
            8,
            0x00B4_B6BA,
            0x0068_6A70,
        );
    }
    canvas.fill(
        Rect {
            x: 428,
            y: 654,
            width: 8,
            height: 56,
        },
        0x0026_282B,
    );
    canvas.fill(
        Rect {
            x: 712,
            y: 654,
            width: 8,
            height: 56,
        },
        0x0026_282B,
    );

    // Keyboard deck with a bright rim.
    let deck = Rect {
        x: 10,
        y: 712,
        width: 1130,
        height: 650,
    };
    canvas.rounded_vgrad(deck, 36, RIM_TOP, 0x009E_A0A6);
    let deck_in = Rect {
        x: 18,
        y: 718,
        width: 1114,
        height: 636,
    };
    canvas.rounded_vgrad(deck_in, 32, DECK_TOP, DECK_BOTTOM);

    // Speaker grille: chrome ring and measured dot grid.
    canvas.ellipse(148, 822, 88, 88, 0x00D6_D8DA);
    canvas.ellipse_vgrad(148, 822, 84, 84, 0x00E6_E7E9, 0x00CC_CED0);
    canvas.ellipse_ring(148, 822, 86, 86, 3, 0x0080_8288);
    const HOLES: &[(i32, i32)] = &[
        (125, 752),
        (156, 745),
        (185, 752),
        (100, 773),
        (154, 772),
        (208, 774),
        (124, 786),
        (182, 787),
        (89, 803),
        (153, 803),
        (216, 804),
        (122, 819),
        (182, 820),
        (92, 835),
        (151, 836),
        (210, 836),
        (116, 861),
        (183, 861),
        (150, 870),
    ];
    for &(x, y) in HOLES {
        canvas.ellipse(x, y, 6, 6, 0x0012_1010);
    }

    // Function rows, measured from the coloured caps in res/717.png.
    let f1: [(BbkKey, &str, CapStyle, i32, i32); 5] = [
        (BbkKey::EcSj, "新英汉", TEAL, 388, 799),
        (BbkKey::EcSw, "新华双解", TEAL, 581, 799),
        (BbkKey::HomeMenu, "汉英", BEIGE, 754, 800),
        (BbkKey::Ce, "英英", BEIGE, 888, 800),
        (BbkKey::Spk, "学习", BEIGE, 1021, 800),
    ];
    for &(code, label, look, x, y) in &f1 {
        oval(
            canvas, &mut keys, code, x, y, 132, 60, look, label, 24, WHITE,
        );
    }
    oval(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        1034,
        886,
        58,
        56,
        RED,
        "",
        0,
        WHITE,
    );
    oval(
        canvas,
        &mut keys,
        BbkKey::HomeMenu,
        336,
        882,
        118,
        60,
        BEIGE,
        "目录",
        24,
        INK,
    );
    let f2: [(BbkKey, &str, CapStyle, i32); 4] = [
        (BbkKey::Download, "发音", GREEN, 510),
        (BbkKey::Dlg, "下载", GREEN, 640),
        (BbkKey::EcSj, "同/反", GREEN, 775),
        (BbkKey::EcSw, "派/复", GREEN, 910),
    ];
    for &(code, label, look, x) in &f2 {
        oval(
            canvas, &mut keys, code, x, 882, 118, 60, look, label, 24, WHITE,
        );
    }

    // Four QWERTY rows with superscript secondary functions.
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
            971,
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
            1052,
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
            1137,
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
            1226,
        ),
    ];
    for (row, (items, y)) in rows.iter().enumerate() {
        for (col, (label, code, sup)) in items.iter().enumerate() {
            let x = 98 + col as i32 * 106;
            let look = if row == 3 && col == 9 { GREEN } else { GREY };
            oval(
                canvas, &mut keys, *code, x, *y, 88, 64, look, label, 34, INK,
            );
            if !sup.is_empty() {
                canvas.text_centered(sup, x + 24, *y - 10, 18, WHITE);
            }
        }
    }

    // Bottom latch.
    canvas.rounded(
        Rect {
            x: 538,
            y: 1322,
            width: 74,
            height: 28,
        },
        4,
        0x002C_2A2B,
    );
    canvas.rounded(
        Rect {
            x: 544,
            y: 1326,
            width: 62,
            height: 20,
        },
        3,
        0x0048_4547,
    );

    keys
}
