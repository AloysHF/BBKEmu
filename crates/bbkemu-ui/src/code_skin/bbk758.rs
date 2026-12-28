//! Code-drawn BBK BA758 shell.
//!
//! Coordinates are measured on res/758.png (1104x1380): a blue-rimmed silver clamshell with a slate bezel, blue oval function keys, green digit badges and a blue diamond pad.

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
    x: 210,
    y: 157,
    width: 670,
    height: 333,
};
pub(super) const COLOUR: bool = false;

const BODY_OUTER: &[(i32, i32)] = &[
    (-2, -3),
    (63, 21),
    (30, 45),
    (14, 69),
    (2, 117),
    (-2, 575),
    (0, 648),
    (11, 696),
    (-1, 720),
    (-2, 744),
    (0, 1275),
    (12, 1323),
    (32, 1347),
    (135, 1371),
    (-2, 1382),
    (1106, 1382),
    (943, 1371),
    (1071, 1347),
    (1089, 1323),
    (1103, 1275),
    (1104, 744),
    (1103, 720),
    (1091, 696),
    (1104, 624),
    (1101, 117),
    (1088, 69),
    (1071, 45),
    (1035, 21),
    (1106, -3),
];
const BODY_RIM: &[(i32, i32)] = &[
    (11, 14),
    (75, 39),
    (43, 62),
    (28, 86),
    (17, 133),
    (20, 580),
    (22, 649),
    (33, 696),
    (21, 719),
    (20, 742),
    (15, 1259),
    (26, 1306),
    (45, 1330),
    (146, 1352),
    (11, 1365),
    (1091, 1365),
    (932, 1353),
    (1057, 1330),
    (1074, 1307),
    (1087, 1259),
    (1082, 742),
    (1081, 719),
    (1069, 696),
    (1082, 626),
    (1085, 133),
    (1073, 85),
    (1056, 62),
    (1022, 38),
    (1092, 14),
];
const BODY_INNER: &[(i32, i32)] = &[
    (19, 25),
    (83, 50),
    (52, 73),
    (37, 97),
    (27, 144),
    (33, 583),
    (36, 651),
    (47, 696),
    (35, 718),
    (34, 741),
    (25, 1248),
    (35, 1295),
    (53, 1319),
    (153, 1340),
    (20, 1354),
    (1083, 1354),
    (924, 1341),
    (1048, 1319),
    (1065, 1296),
    (1078, 1249),
    (1068, 741),
    (1067, 718),
    (1055, 696),
    (1068, 628),
    (1075, 143),
    (1064, 96),
    (1048, 73),
    (1014, 50),
    (1083, 25),
];

const INK: u32 = 0x001A_1C20;
const WHITE: u32 = 0x00F2_F3F5;
const BLUE: u32 = 0x001E_4FA8;
const DOT: u32 = 0x006E_5C2E;

const DARK: CapStyle = CapStyle {
    top: 0x002E_5C8A,
    bottom: 0x0016_3660,
    edge: 0x000A_2038,
};
const ACCENT: CapStyle = CapStyle {
    top: 0x00B4_DDB6,
    bottom: 0x0088_C094,
    edge: 0x0040_7A58,
};
const LIGHT: CapStyle = CapStyle {
    top: 0x00E2_E6EC,
    bottom: 0x00B2_B8C4,
    edge: 0x0060_6878,
};
const POWER: CapStyle = CapStyle {
    top: 0x00F2_A4B4,
    bottom: 0x00D8_6C82,
    edge: 0x0088_4050,
};

const SPEC: Modern = Modern {
    outer: BODY_OUTER,
    rim: BODY_RIM,
    inner: BODY_INNER,
    edge: 0x0002_6DC3,
    rim_top: 0x00F0_F4FA,
    rim_bottom: 0x00A8_B4C6,
    face_top: 0x00C6_D2E2,
    face_bottom: 0x00A8_B8CE,
    bezel_top: 0x007A_96B0,
    bezel_bottom: 0x006E_8AA4,
    glass_top: 0x0083_958E,
    glass_bottom: 0x007B_8D86,
    glass_edge: 0x0020_3840,
    digit_y: 518,
    digit_x0: 315,
    digit_step: 64,
    digit_ink: BLUE,
    hinge_top: 0x00F0_F2F6,
    hinge_bottom: 0x00A8_ACB4,
    cap_top: 0x0008_94E0,
    cap_bottom: 0x0000_5CA8,
    cap_w: 192,
    deck_top: 0x00DA_E2EE,
    deck_bottom: 0x00B8_C4D4,
    key_y: [1002, 1088, 1180, 1268],
    key_x0: 92,
    key_step: 102,
    key_w: 86,
    key_h: 66,
    key_radius: 18,
    key_rim: 0x00F6_F8FC,
    bezel: Rect {
        x: 144,
        y: 100,
        width: 845,
        height: 455,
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
    bezel_radius: 20,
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
        sup: "hyp",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::T,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Y,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::U,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::I,
        label: "I",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::O,
        label: "O",
        sup: "#",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::P,
        label: "P",
        sup: "@",
        style: 0,
        ink: BLUE,
        sup_ink: INK,
    },
];
const ROW1: [Legend; 10] = [
    Legend {
        code: BbkKey::A,
        label: "A",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::S,
        label: "S",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::D,
        label: "D",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::F,
        label: "F",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::G,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::H,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::J,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::K,
        label: "K",
        sup: "?",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::L,
        label: "L",
        sup: "*",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::PgUp,
        label: "",
        sup: "",
        style: 255,
        ink: INK,
        sup_ink: INK,
    },
];
const ROW2: [Legend; 10] = [
    Legend {
        code: BbkKey::Z,
        label: "Z",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::X,
        label: "X",
        sup: "SHIFT",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::C,
        label: "C",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::V,
        label: "V",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::B,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::N,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::M,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Up,
        label: "",
        sup: "",
        style: 255,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::PgUp,
        label: "",
        sup: "",
        style: 255,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Help,
        label: "",
        sup: "",
        style: 255,
        ink: INK,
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
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Input,
        label: "增值税",
        sup: "继续",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Help,
        label: "输入法",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Key0,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Space,
        label: "",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Left,
        label: "空格",
        sup: "=",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Down,
        label: "",
        sup: "",
        style: 255,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Right,
        label: "",
        sup: "",
        style: 255,
        ink: INK,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Enter,
        label: "输入",
        sup: "",
        style: 255,
        ink: INK,
        sup_ink: INK,
    },
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(80);
    let m = &SPEC;
    bbk7xx::modern(canvas, &mut keys, m, [&ROW0, &ROW1, &ROW2, &ROW3]);

    // Blue top latch and upper printed decorations.
    canvas.rounded_vgrad(
        Rect {
            x: 510,
            y: 12,
            width: 84,
            height: 42,
        },
        8,
        0x0010_A4EE,
        0x0000_58A8,
    );
    canvas.text_centered_bold("步步高", 120, 600, 38, BLUE, 2, 2);
    canvas.text_centered("电子词典", 228, 602, 24, INK);
    canvas.text_centered("BA758", 326, 602, 22, INK);
    canvas.rounded_ring(
        Rect {
            x: 745,
            y: 583,
            width: 270,
            height: 38,
        },
        4,
        2,
        BLUE,
    );
    canvas.text_centered("http://www.gdbbk.com", 880, 602, 20, BLUE);
    canvas.line(56, 220, 56, 565, 2, DOT);
    canvas.ellipse_ring(56, 365, 42, 42, 2, DOT);
    canvas.line(14, 365, 140, 365, 2, DOT);
    canvas.line(56, 220, 140, 280, 2, DOT);
    canvas.text_centered("F1", 908, 180, 20, BLUE);
    canvas.text_centered("同义", 965, 180, 22, INK);
    canvas.text_centered("F2", 908, 215, 20, BLUE);
    canvas.text_centered("反义", 965, 215, 22, INK);
    canvas.text_centered("F3", 908, 250, 20, BLUE);
    canvas.text_centered("拼音", 965, 250, 22, INK);

    // Two function rows above the keyboard.
    canvas.text_centered("ON/OFF", 92, 765, 20, 0x00D0_3048);
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        92,
        816,
        54,
        70,
        POWER,
        0x00F8_FAFC,
        "",
        0,
        WHITE,
    );
    let f1: [(BbkKey, &str, i32); 5] = [
        (BbkKey::EcSj, "英汉", 205),
        (BbkKey::EcSw, "名片", 324),
        (BbkKey::HomeMenu, "计算", 439),
        (BbkKey::Ce, "提醒", 554),
        (BbkKey::Spk, "时间", 670),
    ];
    for &(code, label, x) in &f1 {
        bbk7xx::oval(
            canvas,
            &mut keys,
            code,
            x,
            818,
            73,
            72,
            DARK,
            0x00F8_FAFC,
            label,
            24,
            WHITE,
        );
    }
    let f1_cap: [(&str, i32); 5] = [
        ("汉英", 205),
        ("记事", 324),
        ("换算", 439),
        ("测验", 554),
        ("其它", 670),
    ];
    for &(label, x) in &f1_cap {
        canvas.text_centered(label, x, 765, 22, INK);
    }
    let side1: [(BbkKey, &str, &str, i32); 3] = [
        (BbkKey::Key0, "M+", "", 799),
        (BbkKey::Key0, "+", "", 903),
        (BbkKey::Help, "求助", "", 1006),
    ];
    for &(code, label, _, x) in &side1 {
        bbk7xx::rounded_key(
            canvas,
            &mut keys,
            code,
            x,
            815,
            76,
            57,
            14,
            DARK,
            0x00F8_FAFC,
            label,
            24,
            WHITE,
        );
    }
    canvas.text_centered("通讯", 121, 870, 20, INK);
    bbk7xx::rounded_key(
        canvas,
        &mut keys,
        BbkKey::Dlg,
        121,
        907,
        79,
        71,
        12,
        DARK,
        0x00F8_FAFC,
        "课程",
        24,
        WHITE,
    );
    let f2: [(BbkKey, &str, &str, i32); 4] = [
        (BbkKey::Key1, "F1", "插入", 265),
        (BbkKey::Key2, "F2", "删除", 382),
        (BbkKey::Key3, "F3", "查找", 503),
        (BbkKey::Key4, "F4", "修改", 620),
    ];
    for &(code, label, cap, x) in &f2 {
        canvas.text_centered(cap, x, 870, 20, INK);
        bbk7xx::oval(
            canvas,
            &mut keys,
            code,
            x,
            907,
            71,
            66,
            ACCENT,
            0x00F8_FAFC,
            label,
            26,
            INK,
        );
    }
    canvas.text_centered("Pu", 1010, 1045, 18, INK);
    canvas.text_centered("Pd", 1010, 1125, 18, INK);
    canvas.text_centered("RESET", 710, 885, 18, INK);
    canvas.ellipse(710, 915, 16, 16, INK);
    add_key(&mut keys, BbkKey::Ce, 710, 915, 34, 34);
    let side2: [(BbkKey, &str, &str, i32); 3] = [
        (BbkKey::Key0, "M-", "?", 799),
        (BbkKey::Key0, "−", "", 904),
        (BbkKey::Key0, "+/-", "@", 1007),
    ];
    for &(code, label, cap, x) in &side2 {
        if !cap.is_empty() {
            canvas.text_centered(cap, x, 870, 18, INK);
        }
        bbk7xx::rounded_key(
            canvas,
            &mut keys,
            code,
            x,
            905,
            76,
            57,
            14,
            DARK,
            0x00F8_FAFC,
            label,
            24,
            WHITE,
        );
    }

    // Green circular digit badges on the right half of the letter keys.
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

    // Four-way blue diamond pad and right-hand wedge keys.
    let pad: [(BbkKey, i32, i32, &str); 4] = [
        (BbkKey::Up, 855, 1160, "▲"),
        (BbkKey::Left, 795, 1220, "◀"),
        (BbkKey::Right, 915, 1220, "▶"),
        (BbkKey::Down, 855, 1280, "▼"),
    ];
    for &(code, x, y, arrow) in &pad {
        canvas.rounded(
            Rect::centered(x as usize, y as usize, 72, 72),
            12,
            0x00F6_F8FC,
        );
        canvas.rounded(Rect::centered(x as usize, y as usize, 66, 66), 10, DARK.top);
        canvas.text_centered(arrow, x, y, 34, WHITE);
        add_key(&mut keys, code, x, y, 66, 66);
    }
    canvas.rounded(Rect::centered(995, 1160, 66, 66), 10, DARK.top);
    canvas.text_centered("△", 995, 1160, 34, WHITE);
    add_key(&mut keys, BbkKey::PgUp, 995, 1160, 66, 66);
    canvas.rounded(Rect::centered(995, 1220, 62, 62), 10, DARK.top);
    canvas.text_centered("▽", 995, 1220, 32, WHITE);
    add_key(&mut keys, BbkKey::PgDn, 995, 1220, 62, 62);
    bbk7xx::rounded_key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        1006,
        1282,
        76,
        62,
        14,
        DARK,
        0x00F8_FAFC,
        "输入",
        24,
        WHITE,
    );

    canvas.rounded(
        Rect {
            x: 510,
            y: 1330,
            width: 66,
            height: 28,
        },
        8,
        0x0000_84D0,
    );
    keys
}
