//! Code-drawn BBK BA767 shell.
//!
//! Coordinates are measured on res/767.png (1105x1361): a teal-rimmed cream clamshell with a slate bezel, a red dictionary sticker, olive function pills, purple F keys and yellow digit badges.

use bbkemu_core::input::BbkKey;

use super::bbk7xx::{self, Legend, Modern};
use super::{add_key, Canvas, CapStyle, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1105, 1361);
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 0,
    width: 1105,
    height: 1361,
};
pub(super) const GLASS: Rect = Rect {
    x: 210,
    y: 145,
    width: 650,
    height: 333,
};
pub(super) const COLOUR: bool = false;

const BODY_OUTER: &[(i32, i32)] = &[
    (369, -4),
    (40, 21),
    (8, 69),
    (2, 623),
    (7, 647),
    (36, 671),
    (5, 696),
    (-1, 720),
    (0, 1275),
    (20, 1323),
    (52, 1347),
    (513, 1364),
    (573, 1364),
    (1050, 1347),
    (1083, 1323),
    (1097, 1299),
    (1105, 1251),
    (1105, 720),
    (1098, 696),
    (1074, 671),
    (1096, 647),
    (1101, 623),
    (1094, 69),
    (1060, 21),
    (598, -4),
];
const BODY_RIM: &[(i32, i32)] = &[
    (374, 15),
    (51, 37),
    (21, 84),
    (22, 628),
    (27, 651),
    (56, 674),
    (25, 698),
    (19, 721),
    (15, 1261),
    (34, 1308),
    (65, 1332),
    (514, 1344),
    (573, 1344),
    (1037, 1332),
    (1069, 1308),
    (1083, 1284),
    (1090, 1237),
    (1085, 721),
    (1078, 698),
    (1054, 674),
    (1076, 651),
    (1081, 628),
    (1082, 85),
    (1049, 37),
    (597, 16),
];
const BODY_INNER: &[(i32, i32)] = &[
    (377, 27),
    (58, 47),
    (29, 94),
    (33, 630),
    (39, 653),
    (68, 676),
    (37, 699),
    (31, 722),
    (24, 1253),
    (42, 1300),
    (73, 1323),
    (515, 1332),
    (573, 1332),
    (1029, 1322),
    (1061, 1299),
    (1075, 1276),
    (1081, 1229),
    (1073, 722),
    (1066, 699),
    (1042, 676),
    (1065, 653),
    (1070, 631),
    (1075, 94),
    (1042, 47),
    (597, 28),
];

const INK: u32 = 0x001A_1C20;
const WHITE: u32 = 0x00F2_F3F5;
const BLUE: u32 = 0x001E_4FA8;
const GOLD: u32 = 0x00E8_C860;
const PINK: u32 = 0x00E87898;
const RED: u32 = 0x00C84048;
const DOT: u32 = 0x006E_5C2E;

const DARK: CapStyle = CapStyle {
    top: 0x006B_6E6D,
    bottom: 0x0048_4B4A,
    edge: 0x0022_2424,
};
const ACCENT: CapStyle = CapStyle {
    top: 0x00F8_E096,
    bottom: 0x00E0_C068,
    edge: 0x0088_7030,
};
const LIGHT: CapStyle = CapStyle {
    top: 0x0078_B898,
    bottom: 0x004C_8C70,
    edge: 0x0028_5844,
};
const POWER: CapStyle = CapStyle {
    top: 0x00D8_A49C,
    bottom: 0x00B07C74,
    edge: 0x0068_443E,
};
const OLIVE: CapStyle = CapStyle {
    top: 0x007C_AB96,
    bottom: 0x005E_8B76,
    edge: 0x0034_5848,
};
const PURPLE: CapStyle = CapStyle {
    top: 0x0084_6F81,
    bottom: 0x0060_4D5E,
    edge: 0x0034_2834,
};

const SPEC: Modern = Modern {
    outer: BODY_OUTER,
    rim: BODY_RIM,
    inner: BODY_INNER,
    edge: 0x003C_6C74,
    rim_top: 0x00F2_F1EE,
    rim_bottom: 0x00B0_B0AE,
    face_top: 0x00E8_E5E0,
    face_bottom: 0x00D2_CFC8,
    bezel_top: 0x007E_909B,
    bezel_bottom: 0x006E_808B,
    glass_top: 0x0087_988E,
    glass_bottom: 0x007E_8F85,
    glass_edge: 0x001C_2420,
    digit_y: 512,
    digit_x0: 340,
    digit_step: 64,
    digit_ink: WHITE,
    hinge_top: 0x00F0_F2F6,
    hinge_bottom: 0x00A8_ACB4,
    cap_top: 0x0034_94A0,
    cap_bottom: 0x0010_5864,
    cap_w: 192,
    deck_top: 0x00E4_E4E6,
    deck_bottom: 0x00C8_C8CC,
    key_y: [974, 1065, 1154, 1245],
    key_x0: 92,
    key_step: 102,
    key_w: 86,
    key_h: 66,
    key_radius: 18,
    key_rim: 0x00F4_F6F8,
    bezel: Rect {
        x: 110,
        y: 70,
        width: 870,
        height: 480,
    },
    hinge: Rect {
        x: 44,
        y: 655,
        width: 1016,
        height: 54,
    },
    deck: Rect {
        x: 8,
        y: 710,
        width: 1088,
        height: 664,
    },
    bezel_radius: 22,
    glass: GLASS,
    cap_x: [44, 860],
    dark: DARK,
    accent: ACCENT,
    light: LIGHT,
};

const ROW0: [Legend; 10] = [
    Legend {
        code: BbkKey::Q,
        label: "Q",
        sup: "sin⁻¹",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::W,
        label: "W",
        sup: "cos⁻¹",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::E,
        label: "E",
        sup: "tan⁻¹",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::R,
        label: "R",
        sup: "hyp",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::T,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Y,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::U,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::I,
        label: "I",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::O,
        label: "O",
        sup: "#",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::P,
        label: "P",
        sup: "@",
        style: 0,
        ink: GOLD,
        sup_ink: GOLD,
    },
];
const ROW1: [Legend; 10] = [
    Legend {
        code: BbkKey::A,
        label: "A",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::S,
        label: "S",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::D,
        label: "D",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::F,
        label: "F",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::G,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::H,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::J,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::K,
        label: "K",
        sup: "?",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::L,
        label: "L",
        sup: "*",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::PgUp,
        label: "▲",
        sup: "",
        style: 0,
        ink: GOLD,
        sup_ink: GOLD,
    },
];
const ROW2: [Legend; 10] = [
    Legend {
        code: BbkKey::Z,
        label: "Z",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::X,
        label: "X",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::C,
        label: "C",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::V,
        label: "V",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::B,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::N,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::M,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Up,
        label: "",
        sup: "",
        style: 0,
        ink: PINK,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::PgUp,
        label: "求助",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Help,
        label: "▼",
        sup: "",
        style: 0,
        ink: GOLD,
        sup_ink: GOLD,
    },
];
const ROW3: [Legend; 10] = [
    Legend {
        code: BbkKey::Exit,
        label: "跳出",
        sup: "AC",
        style: 0,
        ink: RED,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::EcSw,
        label: "中英数",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Input,
        label: "输入法",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Help,
        label: "空格",
        sup: "=",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Key0,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Space,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Left,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Down,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Right,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Enter,
        label: "输入",
        sup: "MR",
        style: 3,
        ink: WHITE,
        sup_ink: INK,
    },
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(80);
    let m = &SPEC;
    bbk7xx::modern(canvas, &mut keys, m, [&ROW0, &ROW1, &ROW2, &ROW3]);

    canvas.rounded_vgrad(
        Rect {
            x: 510,
            y: 8,
            width: 84,
            height: 38,
        },
        8,
        0x0034_94A0,
        0x0010_5864,
    );
    canvas.text_centered_bold("步步高", 130, 595, 38, BLUE, 2, 2);
    canvas.text_centered("电子词典", 240, 598, 24, INK);
    canvas.text_centered("BA767", 342, 598, 22, INK);
    canvas.rounded_ring(
        Rect {
            x: 570,
            y: 578,
            width: 280,
            height: 38,
        },
        4,
        2,
        INK,
    );
    canvas.text_centered("http://www.gdbbk.com", 710, 597, 20, BLUE);
    canvas.line(56, 190, 56, 560, 2, DOT);
    canvas.ellipse_ring(78, 340, 34, 34, 2, DOT);
    canvas.line(44, 340, 112, 340, 2, DOT);
    canvas.text_centered("F1", 885, 180, 20, BLUE);
    canvas.text_centered("同义", 940, 180, 22, INK);
    canvas.text_centered("F2", 885, 215, 20, BLUE);
    canvas.text_centered("反义", 940, 215, 22, INK);
    canvas.text_centered("F3", 885, 250, 20, BLUE);
    canvas.text_centered("拼音", 940, 250, 22, INK);
    // Red dictionary sticker on the lower-right of the bezel.
    canvas.poly_vgrad(
        &[(900, 420), (1012, 438), (996, 586), (884, 568)],
        0x00F8_F8F6,
        0x00F8_F8F6,
    );
    canvas.poly_vgrad(
        &[(906, 426), (1006, 444), (990, 580), (890, 562)],
        0x00E03038,
        0x00C01820,
    );
    canvas.poly_vgrad(
        &[(892, 520), (998, 538), (994, 560), (888, 542)],
        0x00F8_B020,
        0x00E89010,
    );
    canvas.text_centered("汉英双解", 948, 462, 20, WHITE);
    canvas.text_centered("新华字典", 945, 492, 22, WHITE);
    canvas.text_centered("F1", 945, 530, 18, WHITE);

    // Olive function pills and the two yellow dictionary banners.
    canvas.text_centered("ON/OFF", 97, 748, 20, 0x00C04058);
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        97,
        792,
        74,
        52,
        POWER,
        0x00F8_FAFC,
        "",
        0,
        WHITE,
    );
    let f1: [(BbkKey, &str, &str, i32); 6] = [
        (BbkKey::EcSj, "汉英", "英 汉", 238),
        (BbkKey::EcSw, "记事", "名 片", 393),
        (BbkKey::HomeMenu, "换算", "计 算", 542),
        (BbkKey::Ce, "测验", "提 醒", 695),
        (BbkKey::Spk, "游戏", "通 讯", 844),
        (BbkKey::Key0, "其他", "时 间", 995),
    ];
    for &(code, cap, label, x) in &f1 {
        canvas.text_centered(cap, x, 748, 22, INK);
        bbk7xx::oval(
            canvas,
            &mut keys,
            code,
            x,
            790,
            105,
            47,
            OLIVE,
            0x00F8_FAFC,
            label,
            22,
            WHITE,
        );
    }
    bbk7xx::rounded_key(
        canvas,
        &mut keys,
        BbkKey::Dlg,
        123,
        881,
        111,
        60,
        8,
        ACCENT,
        0x00F8_FAFC,
        "新华双解",
        22,
        INK,
    );
    bbk7xx::rounded_key(
        canvas,
        &mut keys,
        BbkKey::EcSj,
        308,
        881,
        110,
        62,
        8,
        ACCENT,
        0x00F8_FAFC,
        "成语汉英",
        22,
        INK,
    );
    let f2: [(BbkKey, &str, &str, i32); 4] = [
        (BbkKey::Key1, "F1", "插入", 468),
        (BbkKey::Key2, "F2", "删除", 619),
        (BbkKey::Key3, "F3", "查找", 769),
        (BbkKey::Key4, "F4", "修改", 923),
    ];
    for &(code, label, cap, x) in &f2 {
        canvas.text_centered(cap, x, 842, 20, INK);
        bbk7xx::oval(
            canvas,
            &mut keys,
            code,
            x,
            878,
            75,
            57,
            PURPLE,
            0x00F8_FAFC,
            label,
            24,
            WHITE,
        );
    }
    canvas.text_centered("RESET", 1000, 842, 18, INK);
    canvas.ellipse(1000, 878, 18, 18, INK);
    add_key(&mut keys, BbkKey::Ce, 1000, 878, 38, 38);

    // Yellow circular digit badges and gold secondary legends.
    let badges: [(usize, usize, &str, &str); 11] = [
        (0, 4, "T", "7"),
        (0, 5, "Y", "8"),
        (0, 6, "U", "9"),
        (1, 4, "G", "4"),
        (1, 5, "H", "5"),
        (1, 6, "J", "6"),
        (2, 4, "B", "1"),
        (2, 5, "N", "2"),
        (2, 6, "M", "3"),
        (3, 4, "符号", "0"),
        (3, 5, "", "▪"),
    ];
    for &(row, col, letter, digit) in &badges {
        let x = m.key_x0 + col as i32 * m.key_step;
        let y = m.key_y[row];
        canvas.text_centered(letter, x - 19, y, 26, WHITE);
        canvas.ellipse(x + 18, y, 16, 20, ACCENT.top);
        canvas.text_centered(digit, x + 18, y, 26, INK);
    }
    let suffixes: [(usize, usize, &str); 24] = [
        (0, 0, "sin"),
        (0, 1, "cos"),
        (0, 2, "tan"),
        (0, 3, "1/X"),
        (0, 7, "÷"),
        (0, 8, "%"),
        (0, 9, "M+"),
        (1, 0, "log"),
        (1, 1, "In"),
        (1, 2, "xʸ"),
        (1, 3, "√"),
        (1, 7, "×"),
        (1, 8, "+/-"),
        (1, 9, "M-"),
        (2, 0, "("),
        (2, 1, "π"),
        (2, 2, "Exp"),
        (2, 3, "c"),
        (2, 7, "−"),
        (2, 8, ""),
        (2, 9, "MC"),
        (3, 0, "AC"),
        (3, 3, "="),
        (3, 9, "MR"),
    ];
    for &(row, col, suffix) in &suffixes {
        if suffix.is_empty() {
            continue;
        }
        let x = m.key_x0 + col as i32 * m.key_step;
        let y = m.key_y[row];
        let ink = if (row, col) == (3, 0) { RED } else { GOLD };
        canvas.text_centered(suffix, x + 20, y + 4, 20, ink);
    }

    // Pink arrow legends on the bottom navigation row.
    for &(col, arrow, suffix) in &[(6usize, "◀", "−"), (7, "▼", "+"), (8, "▶", "")] {
        let x = m.key_x0 + col as i32 * m.key_step;
        let y = m.key_y[3];
        canvas.text_centered(
            arrow,
            x - (if suffix.is_empty() { 0 } else { 10 }),
            y,
            30,
            PINK,
        );
        if !suffix.is_empty() {
            canvas.text_centered(suffix, x + 20, y + 4, 22, GOLD);
        }
    }

    canvas.rounded(
        Rect {
            x: 510,
            y: 1320,
            width: 66,
            height: 28,
        },
        4,
        0x002A_2C30,
    );
    keys
}
