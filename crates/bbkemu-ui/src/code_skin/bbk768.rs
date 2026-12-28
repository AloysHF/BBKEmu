//! Code-drawn BBK BA768 shell.
//!
//! Coordinates are measured on res/768.png (1081x1377): a navy-rimmed silver clamshell with a cream keyboard, white digit badges, dark green function ovals and a朗文 wordmark.

use bbkemu_core::input::BbkKey;

use super::bbk7xx::{self, Legend, Modern};
#[allow(unused_imports)]
use super::{add_key, Canvas, CapStyle, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1081, 1377);
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 0,
    width: 1081,
    height: 1377,
};
pub(super) const GLASS: Rect = Rect {
    x: 211,
    y: 158,
    width: 650,
    height: 286,
};
pub(super) const COLOUR: bool = false;

const BODY_OUTER: &[(i32, i32)] = &[
    (498, -4),
    (91, 21),
    (11, 45),
    (5, 69),
    (-3, 1323),
    (2, 1347),
    (104, 1371),
    (503, 1380),
    (579, 1380),
    (962, 1371),
    (1077, 1347),
    (1083, 1299),
    (1071, 648),
    (1069, 69),
    (1063, 45),
    (986, 21),
    (559, -4),
];
const BODY_RIM: &[(i32, i32)] = &[
    (499, 14),
    (101, 35),
    (23, 59),
    (17, 82),
    (9, 1310),
    (14, 1333),
    (114, 1356),
    (504, 1362),
    (579, 1362),
    (953, 1356),
    (1066, 1333),
    (1071, 1285),
    (1053, 649),
    (1057, 83),
    (1052, 59),
    (977, 36),
    (559, 14),
];
const BODY_INNER: &[(i32, i32)] = &[
    (501, 26),
    (108, 45),
    (31, 68),
    (25, 91),
    (17, 1301),
    (22, 1324),
    (121, 1347),
    (505, 1350),
    (579, 1350),
    (947, 1345),
    (1059, 1323),
    (1063, 1276),
    (1041, 650),
    (1050, 92),
    (1045, 69),
    (970, 46),
    (559, 26),
];

const INK: u32 = 0x001A_1C20;
const WHITE: u32 = 0x00F2_F3F5;
const BLUE: u32 = 0x001E_4FA8;

const DARK: CapStyle = CapStyle {
    top: 0x00D8_CBAD,
    bottom: 0x00BC_AF92,
    edge: 0x0072_6A58,
};
const ACCENT: CapStyle = CapStyle {
    top: 0x00F8_F8FA,
    bottom: 0x00D8_D8DE,
    edge: 0x0088_8890,
};
const LIGHT: CapStyle = CapStyle {
    top: 0x004C_9284,
    bottom: 0x0028_6A60,
    edge: 0x0012_423A,
};
const POWER: CapStyle = CapStyle {
    top: 0x00F0_F1F5,
    bottom: 0x00A8_ABB4,
    edge: 0x0058_5C66,
};
const GREEN: CapStyle = CapStyle {
    top: 0x002B_4A49,
    bottom: 0x0014_3231,
    edge: 0x0008_1C1C,
};

const SPEC: Modern = Modern {
    outer: BODY_OUTER,
    rim: BODY_RIM,
    inner: BODY_INNER,
    edge: 0x0038_4458,
    rim_top: 0x00F2_F4F8,
    rim_bottom: 0x00A8_ADB8,
    face_top: 0x00D2_D4DC,
    face_bottom: 0x00B6_B9C4,
    bezel_top: 0x00A0_A0A4,
    bezel_bottom: 0x0088_888C,
    glass_top: 0x0085_948E,
    glass_bottom: 0x007B_8A84,
    glass_edge: 0x001C_2420,
    digit_y: 508,
    digit_x0: 322,
    digit_step: 64,
    digit_ink: WHITE,
    hinge_top: 0x00F0_F2F6,
    hinge_bottom: 0x00A8_ACB4,
    cap_top: 0x0040_4C64,
    cap_bottom: 0x001C_2438,
    cap_w: 192,
    deck_top: 0x00D8_D9DF,
    deck_bottom: 0x00B8_B9C2,
    key_y: [998, 1086, 1176, 1266],
    key_x0: 87,
    key_step: 102,
    key_w: 86,
    key_h: 66,
    key_radius: 16,
    key_rim: 0x00F4_E8CC,
    bezel: Rect {
        x: 80,
        y: 120,
        width: 900,
        height: 425,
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
        width: 1065,
        height: 660,
    },
    bezel_radius: 18,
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
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::W,
        label: "W",
        sup: "cos⁻¹",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::E,
        label: "E",
        sup: "tan⁻¹",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::R,
        label: "R",
        sup: "hyp",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::T,
        label: "",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Y,
        label: "",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::U,
        label: "",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::I,
        label: "I",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::O,
        label: "O",
        sup: "#",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::P,
        label: "P",
        sup: "@",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
];
const ROW1: [Legend; 10] = [
    Legend {
        code: BbkKey::A,
        label: "A",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::S,
        label: "S",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::D,
        label: "D",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::F,
        label: "F",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::G,
        label: "",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::H,
        label: "",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::J,
        label: "",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::K,
        label: "K",
        sup: "?",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::L,
        label: "L",
        sup: "*",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::PgUp,
        label: "▲",
        sup: "",
        style: 0,
        ink: BLUE,
        sup_ink: INK,
    },
];
const ROW2: [Legend; 10] = [
    Legend {
        code: BbkKey::Z,
        label: "Z",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::X,
        label: "X",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::C,
        label: "C",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::V,
        label: "V",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::B,
        label: "",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::N,
        label: "",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::M,
        label: "",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Up,
        label: "▲",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::PgUp,
        label: "求助",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Help,
        label: "▼",
        sup: "",
        style: 0,
        ink: BLUE,
        sup_ink: INK,
    },
];
const ROW3: [Legend; 10] = [
    Legend {
        code: BbkKey::Exit,
        label: "跳出",
        sup: "AC",
        style: 0,
        ink: BLUE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::EcSw,
        label: "中英数",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Input,
        label: "输入法",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Help,
        label: "空格",
        sup: "=",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Key0,
        label: "",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Space,
        label: "",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Left,
        label: "◀",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Down,
        label: "▼",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Right,
        label: "▶",
        sup: "",
        style: 0,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Enter,
        label: "输入",
        sup: "MR",
        style: 3,
        ink: BLUE,
        sup_ink: INK,
    },
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(80);
    let m = &SPEC;
    bbk7xx::modern(canvas, &mut keys, m, [&ROW0, &ROW1, &ROW2, &ROW3]);

    canvas.rounded_vgrad(
        Rect {
            x: 470,
            y: 2,
            width: 84,
            height: 34,
        },
        8,
        0x0040_4C64,
        0x001C_2438,
    );
    canvas.text_centered_bold("步步高", 540, 100, 54, BLUE, 2, 2);
    canvas.text_centered("E-DICTIONARY", 240, 586, 24, BLUE);
    canvas.text_centered("电子词典", 380, 586, 22, BLUE);
    canvas.text_centered("朗文768", 480, 586, 22, BLUE);
    canvas.line(100, 605, 1000, 605, 2, INK);
    canvas.ellipse(126, 620, 8, 8, INK);
    canvas.text_centered("朗文出版社《朗文十万词词典》", 290, 620, 20, INK);
    canvas.rounded_ring(
        Rect {
            x: 700,
            y: 600,
            width: 270,
            height: 36,
        },
        4,
        2,
        INK,
    );
    canvas.text_centered("http://www.gdbbk.com", 835, 618, 20, INK);

    // Top deck sub-panel with ON/OFF and three silver pills.
    canvas.rounded_ring(
        Rect {
            x: 20,
            y: 725,
            width: 1040,
            height: 118,
        },
        24,
        2,
        0x0088_8A92,
    );
    canvas.text_centered("ON/OFF", 118, 756, 18, INK);
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        118,
        801,
        56,
        56,
        POWER,
        0x00F8_FAFC,
        "",
        0,
        WHITE,
    );
    let pills: [(BbkKey, &str, i32); 3] = [
        (BbkKey::EcSj, "朗文词典", 239),
        (BbkKey::EcSw, "汉英词典", 350),
        (BbkKey::HomeMenu, "应试词汇", 462),
    ];
    for &(code, cap, x) in &pills {
        canvas.text_centered(cap, x, 756, 20, INK);
        bbk7xx::rounded_key(
            canvas,
            &mut keys,
            code,
            x,
            800,
            96,
            48,
            12,
            POWER,
            0x00F8_FAFC,
            "",
            0,
            WHITE,
        );
    }
    canvas.text_centered_bold("步步高", 890, 770, 38, 0x0060_6470, 2, 2);
    canvas.text_centered("E-DICTIONARY 朗文词典 网络下载", 810, 815, 20, 0x0060_6470);

    // Nine dark green function ovals.
    let top: [(&str, i32); 9] = [
        ("记事", 90),
        ("换算", 206),
        ("测验", 320),
        ("游戏", 434),
        ("其他", 548),
        ("F1", 660),
        ("F2", 771),
        ("F3", 884),
        ("F4", 998),
    ];
    for &(cap, x) in &top {
        canvas.text_centered(cap, x, 864, 20, INK);
    }
    let funcs: [(BbkKey, &str, i32); 9] = [
        (BbkKey::EcSj, "名片", 90),
        (BbkKey::HomeMenu, "计算", 206),
        (BbkKey::Ce, "提醒", 320),
        (BbkKey::Spk, "通讯", 434),
        (BbkKey::Key0, "时间", 548),
        (BbkKey::Key1, "插入", 660),
        (BbkKey::Key2, "删除", 771),
        (BbkKey::Key3, "查找", 884),
        (BbkKey::Key4, "修改", 998),
    ];
    for &(code, label, x) in &funcs {
        bbk7xx::oval(
            canvas,
            &mut keys,
            code,
            x,
            904,
            86,
            62,
            GREEN,
            0x00F8_FAFC,
            label,
            22,
            WHITE,
        );
    }

    // White circular digit badges and blue secondary legends.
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
        canvas.text_centered(letter, x - 19, y, 26, INK);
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
        canvas.text_centered(suffix, x + 20, y + 4, 20, BLUE);
    }
    canvas.text_centered("▲", 87 + 7 * 102 - 8, 1176, 28, INK);
    canvas.text_centered("−", 87 + 7 * 102 + 18, 1180, 20, BLUE);
    canvas.text_centered("▼", 87 + 9 * 102 - 8, 1176, 28, INK);

    canvas.rounded(
        Rect {
            x: 490,
            y: 1345,
            width: 66,
            height: 28,
        },
        4,
        0x002A_2C30,
    );
    keys
}
