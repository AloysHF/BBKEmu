//! Code-drawn BBK BA757 shell.
//!
//! Coordinates are measured on res/757.png (1104x1380): a warm yellow clamshell with a dark grey bezel, a silver deck, dark round keys with cyan digit highlights and a blue nav diamond.

use bbkemu_core::input::BbkKey;

use super::bbk7xx::{self, Legend, Modern};
use super::{add_key, Canvas, CapStyle, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1104, 1380);
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 0,
    width: 1104,
    height: 1380,
};
pub(super) const GLASS: Rect = Rect {
    x: 225,
    y: 157,
    width: 648,
    height: 308,
};
pub(super) const COLOUR: bool = false;

const BODY_OUTER: &[(i32, i32)] = &[
    (-3, -3),
    (63, 21),
    (31, 45),
    (17, 69),
    (8, 117),
    (5, 623),
    (14, 672),
    (3, 720),
    (-1, 889),
    (2, 1275),
    (15, 1323),
    (36, 1347),
    (209, 1372),
    (-3, 1382),
    (1105, 1382),
    (882, 1372),
    (1067, 1347),
    (1089, 1323),
    (1103, 1275),
    (1103, 865),
    (1099, 720),
    (1089, 672),
    (1097, 648),
    (1100, 551),
    (1095, 117),
    (1087, 69),
    (1072, 45),
    (1041, 21),
    (1105, -3),
];
const BODY_RIM: &[(i32, i32)] = &[
    (4, 5),
    (69, 30),
    (38, 53),
    (25, 77),
    (16, 125),
    (16, 625),
    (25, 672),
    (14, 720),
    (10, 886),
    (10, 1267),
    (23, 1315),
    (43, 1339),
    (214, 1362),
    (4, 1374),
    (1099, 1373),
    (877, 1362),
    (1061, 1338),
    (1082, 1315),
    (1095, 1267),
    (1092, 862),
    (1088, 720),
    (1078, 672),
    (1086, 649),
    (1089, 554),
    (1087, 125),
    (1080, 77),
    (1066, 54),
    (1035, 30),
    (1099, 6),
];
const BODY_INNER: &[(i32, i32)] = &[
    (13, 15),
    (77, 40),
    (47, 63),
    (33, 87),
    (25, 134),
    (29, 627),
    (38, 673),
    (27, 719),
    (22, 882),
    (19, 1258),
    (31, 1305),
    (52, 1329),
    (220, 1350),
    (13, 1364),
    (1091, 1363),
    (872, 1350),
    (1053, 1328),
    (1073, 1305),
    (1086, 1257),
    (1080, 858),
    (1075, 719),
    (1065, 673),
    (1073, 650),
    (1077, 557),
    (1079, 135),
    (1071, 87),
    (1058, 64),
    (1028, 40),
    (1091, 16),
];

const INK: u32 = 0x001A_1C20;
const WHITE: u32 = 0x00F2_F3F5;

const DARK: CapStyle = CapStyle {
    top: 0x0042_4247,
    bottom: 0x0024_2428,
    edge: 0x000C_0C0E,
};
const ACCENT: CapStyle = CapStyle {
    top: 0x00CE_F1F3,
    bottom: 0x0098_D1D8,
    edge: 0x0038_7078,
};
const LIGHT: CapStyle = CapStyle {
    top: 0x00D6_D7DC,
    bottom: 0x00AE_B0B6,
    edge: 0x0058_5A60,
};
const POWER: CapStyle = CapStyle {
    top: 0x00B6_E8DE,
    bottom: 0x0088_C9BC,
    edge: 0x0038_746A,
};

const SPEC: Modern = Modern {
    outer: BODY_OUTER,
    rim: BODY_RIM,
    inner: BODY_INNER,
    edge: 0x0068_686E,
    rim_top: 0x00F6_F6F8,
    rim_bottom: 0x00A6_A6AE,
    face_top: 0x00EE_C96C,
    face_bottom: 0x00F8_D976,
    bezel_top: 0x004A_4A50,
    bezel_bottom: 0x0042_4248,
    glass_top: 0x0091_A191,
    glass_bottom: 0x0088_9890,
    glass_edge: 0x0018_221D,
    digit_y: 498,
    digit_x0: 325,
    digit_step: 76,
    digit_ink: WHITE,
    hinge_top: 0x00C0_C2C6,
    hinge_bottom: 0x0070_7278,
    cap_top: 0x00D0_D2D6,
    cap_bottom: 0x0080_8288,
    cap_w: 96,
    deck_top: 0x00CC_CBD0,
    deck_bottom: 0x00B4_B3BA,
    key_y: [993, 1081, 1169, 1257],
    key_x0: 89,
    key_step: 102,
    key_w: 86,
    key_h: 66,
    key_radius: 18,
    key_rim: 0x00E6_E7EA,
    bezel: Rect {
        x: 170,
        y: 95,
        width: 765,
        height: 460,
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
    bezel_radius: 40,
    glass: GLASS,
    cap_x: [140, 860],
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
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::W,
        label: "W",
        sup: "cos⁻¹",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::E,
        label: "E",
        sup: "tan⁻¹",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::R,
        label: "R",
        sup: "1/X",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::T,
        label: "T",
        sup: "7",
        style: 1,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Y,
        label: "Y",
        sup: "8",
        style: 1,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::U,
        label: "U",
        sup: "9",
        style: 1,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::I,
        label: "I",
        sup: "÷",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::O,
        label: "O",
        sup: "MC",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::P,
        label: "P",
        sup: "M+",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
];
const ROW1: [Legend; 10] = [
    Legend {
        code: BbkKey::A,
        label: "A",
        sup: "log",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::S,
        label: "S",
        sup: "In",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::D,
        label: "D",
        sup: "xʸ",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::F,
        label: "F",
        sup: "√",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::G,
        label: "G",
        sup: "4",
        style: 1,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::H,
        label: "H",
        sup: "5",
        style: 1,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::J,
        label: "J",
        sup: "6",
        style: 1,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::K,
        label: "K",
        sup: "×",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::L,
        label: "L",
        sup: "+/-",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::PgUp,
        label: "▲",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
];
const ROW2: [Legend; 10] = [
    Legend {
        code: BbkKey::Z,
        label: "Z",
        sup: "(",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::X,
        label: "X",
        sup: "π",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::C,
        label: "C",
        sup: "Exp",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::V,
        label: "V",
        sup: "C",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::B,
        label: "B",
        sup: "1",
        style: 1,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::N,
        label: "N",
        sup: "2",
        style: 1,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::M,
        label: "M",
        sup: "3",
        style: 1,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Up,
        label: "M-",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::PgUp,
        label: "−",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Help,
        label: "增值税",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
];
const ROW3: [Legend; 10] = [
    Legend {
        code: BbkKey::Exit,
        label: "跳出",
        sup: "AC",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::EcSw,
        label: "中英数",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Input,
        label: "输入法",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Help,
        label: "求助",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Key0,
        label: "符号",
        sup: "0",
        style: 1,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Space,
        label: "▪",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Left,
        label: "◀",
        sup: "=",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Down,
        label: "▼",
        sup: "+",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Right,
        label: "▶",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Enter,
        label: "输入",
        sup: "MR",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(70);
    bbk7xx::modern(canvas, &mut keys, &SPEC, [&ROW0, &ROW1, &ROW2, &ROW3]);

    // Top latch, brand, thin circuit decoration and right-side F1..F3 labels.
    canvas.rounded(
        Rect {
            x: 520,
            y: 14,
            width: 66,
            height: 26,
        },
        8,
        0x00D8_DADD,
    );
    canvas.text_centered_bold("步步高", 130, 600, 42, 0x001E_4A9E, 2, 2);
    canvas.text_centered("电子词典", 245, 602, 24, INK);
    canvas.text_centered("BA757", 995, 615, 24, INK);
    canvas.line(100, 90, 100, 550, 2, 0x006E_5C2E);
    canvas.ellipse_ring(95, 270, 58, 58, 2, 0x006E_5C2E);
    canvas.line(37, 270, 153, 270, 2, 0x006E_5C2E);
    for &(tag, label, y) in &[
        ("F1", "同义", 180),
        ("F2", "反义", 215),
        ("F3", "拼音", 250),
    ] {
        canvas.ellipse(907, y, 15, 15, 0x00F8_E298);
        canvas.text_centered(tag, 907, y, 14, INK);
        canvas.text_centered(label, 960, y, 20, INK);
    }
    canvas.ellipse_ring(1010, 555, 18, 18, 2, 0x006E_5C2E);

    // Function row above the F keys.
    canvas.text_centered("ON/OFF", 86, 742, 18, 0x00C0_3038);
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        86,
        800,
        54,
        56,
        POWER,
        0x00E8_E9EC,
        "",
        0,
        WHITE,
    );
    let f1: [(BbkKey, &str, i32); 5] = [
        (BbkKey::EcSj, "英汉", 191),
        (BbkKey::EcSw, "名片", 314),
        (BbkKey::HomeMenu, "计算", 435),
        (BbkKey::Ce, "提醒", 557),
        (BbkKey::Spk, "时间", 678),
    ];
    for &(code, label, x) in &f1 {
        bbk7xx::oval(
            canvas,
            &mut keys,
            code,
            x,
            800,
            78,
            70,
            DARK,
            0x00E8_E9EC,
            label,
            24,
            WHITE,
        );
    }
    canvas.text_centered("汉英", 191, 750, 20, INK);
    canvas.text_centered("记事", 314, 750, 20, INK);
    canvas.text_centered("换算", 435, 750, 20, INK);
    canvas.text_centered("测验", 557, 750, 20, INK);
    canvas.text_centered("其它", 678, 750, 20, INK);

    // F1..F4 and 课程 key row.
    canvas.rounded(
        Rect {
            x: 62,
            y: 862,
            width: 108,
            height: 62,
        },
        12,
        DARK.top,
    );
    canvas.text_centered("课程", 116, 893, 24, WHITE);
    add_key(&mut keys, BbkKey::Dlg, 116, 893, 108, 62);
    let f2: [(BbkKey, &str, i32); 4] = [
        (BbkKey::Key1, "F1", 255),
        (BbkKey::Key2, "F2", 377),
        (BbkKey::Key3, "F3", 501),
        (BbkKey::Key4, "F4", 623),
    ];
    for &(code, label, x) in &f2 {
        bbk7xx::oval(
            canvas,
            &mut keys,
            code,
            x,
            895,
            76,
            70,
            DARK,
            0x00E8_E9EC,
            label,
            26,
            WHITE,
        );
    }

    // Navigation diamond and right-hand chevron keys.
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::Up,
        819,
        801,
        68,
        68,
        DARK,
        0x00E8_E9EC,
        "▲",
        28,
        WHITE,
    );
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::Left,
        749,
        854,
        68,
        68,
        DARK,
        0x00E8_E9EC,
        "◀",
        28,
        WHITE,
    );
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::Right,
        888,
        854,
        68,
        68,
        DARK,
        0x00E8_E9EC,
        "▶",
        28,
        WHITE,
    );
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::Down,
        819,
        906,
        68,
        68,
        DARK,
        0x00E8_E9EC,
        "▼",
        28,
        WHITE,
    );
    canvas.ellipse(924, 798, 15, 15, DARK.top);
    add_key(&mut keys, BbkKey::Ce, 924, 798, 32, 32);
    canvas.text_centered("RESET", 924, 758, 18, INK);
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::PgUp,
        1007,
        801,
        76,
        72,
        DARK,
        0x00E8_E9EC,
        "△",
        32,
        WHITE,
    );
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::PgDn,
        1007,
        895,
        76,
        72,
        DARK,
        0x00E8_E9EC,
        "▽",
        32,
        WHITE,
    );

    canvas.rounded(
        Rect {
            x: 520,
            y: 1330,
            width: 66,
            height: 28,
        },
        4,
        0x002A_2C30,
    );
    keys
}
