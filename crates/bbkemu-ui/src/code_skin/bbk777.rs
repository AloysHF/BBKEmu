//! Code-drawn BBK BA777 shell.
//!
//! Coordinates are measured on res/777.png (1156x1344): a silver clamshell with a dark bezel, six white dictionary pills, a circular speaker grille, oval keys and a purple wordmark.

use bbkemu_core::input::BbkKey;

use super::bbk7xx::{self, Legend, Modern};
#[allow(unused_imports)]
use super::{add_key, Canvas, CapStyle, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1156, 1344);
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 0,
    width: 1156,
    height: 1344,
};
pub(super) const GLASS: Rect = Rect {
    x: 212,
    y: 145,
    width: 704,
    height: 361,
};
pub(super) const COLOUR: bool = false;

const BODY_OUTER: &[(i32, i32)] = &[
    (531, -4),
    (248, 20),
    (131, 45),
    (58, 69),
    (28, 93),
    (12, 117),
    (-3, 190),
    (16, 600),
    (30, 648),
    (18, 1131),
    (21, 1179),
    (39, 1227),
    (86, 1275),
    (150, 1299),
    (295, 1324),
    (551, 1347),
    (602, 1347),
    (838, 1324),
    (995, 1299),
    (1065, 1275),
    (1114, 1227),
    (1132, 1179),
    (1135, 1131),
    (1121, 648),
    (1133, 624),
    (1137, 575),
    (1157, 189),
    (1152, 141),
    (1124, 93),
    (1093, 69),
    (1027, 45),
    (893, 20),
    (604, -4),
];
const BODY_RIM: &[(i32, i32)] = &[
    (532, 14),
    (257, 36),
    (141, 59),
    (70, 82),
    (41, 106),
    (25, 130),
    (11, 201),
    (34, 601),
    (48, 648),
    (32, 1119),
    (34, 1167),
    (52, 1214),
    (98, 1261),
    (160, 1284),
    (303, 1307),
    (552, 1329),
    (602, 1329),
    (832, 1307),
    (986, 1284),
    (1054, 1261),
    (1102, 1214),
    (1119, 1166),
    (1121, 1119),
    (1103, 648),
    (1115, 625),
    (1119, 578),
    (1143, 201),
    (1139, 154),
    (1111, 106),
    (1081, 83),
    (1017, 59),
    (885, 37),
    (604, 14),
];
const BODY_INNER: &[(i32, i32)] = &[
    (533, 26),
    (262, 47),
    (149, 69),
    (78, 91),
    (49, 114),
    (34, 138),
    (20, 208),
    (46, 603),
    (60, 649),
    (41, 1111),
    (43, 1158),
    (60, 1205),
    (105, 1252),
    (167, 1275),
    (308, 1296),
    (553, 1317),
    (602, 1317),
    (828, 1296),
    (979, 1274),
    (1047, 1251),
    (1093, 1205),
    (1110, 1158),
    (1112, 1111),
    (1091, 649),
    (1103, 626),
    (1107, 580),
    (1134, 209),
    (1130, 162),
    (1103, 115),
    (1073, 92),
    (1010, 69),
    (880, 48),
    (604, 26),
];

const INK: u32 = 0x001A_1C20;
const WHITE: u32 = 0x00F2_F3F5;
const GOLD: u32 = 0x00E8_C860;
const PURPLE: u32 = 0x005C_4078;
const GREEN: u32 = 0x001C_8058;

const DARK: CapStyle = CapStyle {
    top: 0x006E_7070,
    bottom: 0x0046_4848,
    edge: 0x001E_2020,
};
const ACCENT: CapStyle = CapStyle {
    top: 0x00F8_F8FA,
    bottom: 0x00D8_D8DE,
    edge: 0x0088_8890,
};
const LIGHT: CapStyle = CapStyle {
    top: 0x0099_C3D4,
    bottom: 0x0068_9CB4,
    edge: 0x0034_6078,
};
const PEACH: CapStyle = CapStyle {
    top: 0x00F6_B8A8,
    bottom: 0x00D8_8C7C,
    edge: 0x0088_5048,
};
const CYAN: CapStyle = CapStyle {
    top: 0x0099_C3D4,
    bottom: 0x0068_9CB4,
    edge: 0x0034_6078,
};

const SPEC: Modern = Modern {
    outer: BODY_OUTER,
    rim: BODY_RIM,
    inner: BODY_INNER,
    edge: 0x0068_6C72,
    rim_top: 0x00F6_F8FA,
    rim_bottom: 0x00A8_ACB2,
    face_top: 0x00D4_D6DE,
    face_bottom: 0x00B8_BAC4,
    bezel_top: 0x005C_626A,
    bezel_bottom: 0x004C_525A,
    glass_top: 0x0096_A59E,
    glass_bottom: 0x008C_9B94,
    glass_edge: 0x001C_2420,
    digit_y: 525,
    digit_x0: 356,
    digit_step: 64,
    digit_ink: WHITE,
    hinge_top: 0x00F0_F2F6,
    hinge_bottom: 0x00A8_ACB4,
    cap_top: 0x00E8_EAEE,
    cap_bottom: 0x0090_949C,
    cap_w: 132,
    deck_top: 0x00D8_DADF,
    deck_bottom: 0x00BC_BEC6,
    key_y: [949, 1035, 1109, 1190],
    key_x0: 112,
    key_step: 102,
    key_w: 86,
    key_h: 61,
    key_radius: 30,
    key_rim: 0x00F4_F6F8,
    bezel: Rect {
        x: 130,
        y: 112,
        width: 910,
        height: 435,
    },
    hinge: Rect {
        x: 44,
        y: 635,
        width: 1068,
        height: 48,
    },
    deck: Rect {
        x: 8,
        y: 685,
        width: 1140,
        height: 650,
    },
    bezel_radius: 28,
    glass: GLASS,
    cap_x: [44, 980],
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
        ink: WHITE,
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
        ink: WHITE,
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
        sup: "shift",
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
        label: "▲",
        sup: "",
        style: 0,
        ink: WHITE,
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
        ink: WHITE,
        sup_ink: GOLD,
    },
];
const ROW3: [Legend; 10] = [
    Legend {
        code: BbkKey::Exit,
        label: "跳出",
        sup: "AC",
        style: 0,
        ink: WHITE,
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
        label: "◀",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Down,
        label: "▼",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Right,
        label: "▶",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
    Legend {
        code: BbkKey::Enter,
        label: "输入",
        sup: "MR",
        style: 0,
        ink: WHITE,
        sup_ink: GOLD,
    },
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(80);
    let m = &SPEC;
    bbk7xx::modern_with(canvas, &mut keys, m, [&ROW0, &ROW1, &ROW2, &ROW3], true);

    canvas.rounded_vgrad(
        Rect {
            x: 540,
            y: 2,
            width: 84,
            height: 34,
        },
        8,
        0x00F6_F8FA,
        0x00B0_B4BC,
    );
    canvas.text_centered_bold("步步高", 580, 92, 54, PURPLE, 2, 2);
    canvas.text_centered("E-DICTIONARY", 310, 590, 24, GREEN);
    canvas.text_centered("电子词典", 470, 590, 22, INK);
    canvas.text_centered("BA777", 560, 590, 22, INK);
    canvas.text_centered("上海译文出版社《新英汉词典》(世纪版)", 800, 590, 20, GREEN);
    // Six white oval dictionary pills on the right of the glass.
    let pills: [&str; 6] = ["同义", "反义", "派生", "复合", "习语", "例句"];
    for (i, label) in pills.iter().enumerate() {
        let y = 190 + i as i32 * 35;
        canvas.ellipse(935, y, 24, 13, WHITE);
        canvas.text_centered(label, 1005, y + 4, 20, INK);
    }

    // Circular speaker grille on the upper-left deck.
    bbk7xx::speaker(
        canvas,
        155,
        785,
        82,
        0x00F0_F2F6,
        0x00B8_BAC2,
        0x0068_6C74,
        INK,
        &[
            (125, 725),
            (155, 725),
            (185, 725),
            (110, 755),
            (140, 755),
            (170, 755),
            (200, 755),
            (95, 785),
            (125, 785),
            (155, 785),
            (185, 785),
            (215, 785),
            (110, 815),
            (140, 815),
            (170, 815),
            (200, 815),
            (125, 845),
            (155, 845),
            (185, 845),
        ],
    );
    canvas.line(30, 850, 30, 910, 3, 0x0088_8C94);
    canvas.line(30, 910, 90, 850, 3, 0x0088_8C94);

    // Peach and cyan function ovals in two staggered rows.
    let top: [(&str, i32); 5] = [
        ("汉英词典", 387),
        ("游 戏", 578),
        ("同/反", 743),
        ("派/复", 872),
        ("习/例", 1009),
    ];
    for &(cap, x) in &top {
        canvas.text_centered(cap, x, 735, 22, INK);
    }
    let top_keys: [(BbkKey, &str, i32, u8); 5] = [
        (BbkKey::EcSj, "新英汉词典", 387, 0),
        (BbkKey::Download, "网络下载", 578, 0),
        (BbkKey::Insert, "插入", 743, 1),
        (BbkKey::Del, "删除", 872, 1),
        (BbkKey::Modify, "修改", 1009, 1),
    ];
    for &(code, label, x, kind) in &top_keys {
        let look = if kind == 0 { PEACH } else { CYAN };
        bbk7xx::oval(
            canvas,
            &mut keys,
            code,
            x,
            775,
            if kind == 0 { 128 } else { 96 },
            58,
            look,
            0x00F8_FAFC,
            label,
            22,
            INK,
        );
    }
    let bot: [(&str, i32); 5] = [
        ("记事", 452),
        ("换算", 580),
        ("测验", 725),
        ("其他", 860),
        ("ON/OFF", 1024),
    ];
    for &(cap, x) in &bot {
        canvas.text_centered(cap, x, 818, 20, INK);
    }
    let bot_keys: [(BbkKey, &str, i32, u8); 5] = [
        (BbkKey::EcSw, "发音", 337, 0),
        (BbkKey::EcSj, "名片", 452, 1),
        (BbkKey::HomeMenu, "计算", 580, 1),
        (BbkKey::Ce, "提醒", 725, 1),
        (BbkKey::Spk, "时间", 860, 1),
    ];
    for &(code, label, x, kind) in &bot_keys {
        let look = if kind == 0 { PEACH } else { CYAN };
        bbk7xx::oval(
            canvas,
            &mut keys,
            code,
            x,
            862,
            if kind == 0 { 118 } else { 100 },
            58,
            look,
            0x00F8_FAFC,
            label,
            22,
            INK,
        );
    }
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        1024,
        862,
        56,
        54,
        PEACH,
        0x00F8_FAFC,
        "",
        0,
        WHITE,
    );

    // White circular digit badges and gold secondary legends.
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
    let suffixes: [(usize, usize, &str); 23] = [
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
        (2, 3, "C"),
        (2, 7, "−"),
        (2, 9, "MC"),
        (3, 0, "AC"),
        (3, 3, "="),
        (3, 9, "MR"),
    ];
    for &(row, col, suffix) in &suffixes {
        let x = m.key_x0 + col as i32 * m.key_step;
        let y = m.key_y[row];
        canvas.text_centered(suffix, x + 20, y + 4, 20, GOLD);
    }
    canvas.text_centered("▲", 112 + 7 * 102 - 8, 1109, 28, WHITE);
    canvas.text_centered("−", 112 + 7 * 102 + 18, 1113, 20, GOLD);
    canvas.text_centered("▼", 112 + 9 * 102 - 8, 1109, 28, WHITE);

    canvas.rounded(
        Rect {
            x: 550,
            y: 1298,
            width: 66,
            height: 28,
        },
        4,
        0x002A_2C30,
    );
    keys
}
