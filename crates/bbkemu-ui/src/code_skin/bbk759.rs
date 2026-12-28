//! Code-drawn BBK BA759 shell.
//!
//! Coordinates are measured on res/759.png (1104x1380): a silver clamshell with a charcoal bezel, pale blue glass frame, teal function ovals, green F keys and blue diamond pad.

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
    x: 218,
    y: 158,
    width: 645,
    height: 320,
};
pub(super) const COLOUR: bool = false;

const BODY_OUTER: &[(i32, i32)] = &[
    (516, -4),
    (137, 21),
    (40, 45),
    (19, 69),
    (6, 117),
    (5, 624),
    (6, 648),
    (18, 672),
    (6, 720),
    (2, 841),
    (3, 1299),
    (34, 1347),
    (158, 1372),
    (415, 1383),
    (636, 1383),
    (928, 1371),
    (1069, 1347),
    (1100, 1299),
    (1103, 914),
    (1097, 720),
    (1085, 672),
    (1097, 624),
    (1096, 117),
    (1083, 69),
    (1063, 45),
    (960, 21),
    (560, -4),
];
const BODY_RIM: &[(i32, i32)] = &[
    (516, 14),
    (146, 36),
    (51, 59),
    (31, 83),
    (19, 130),
    (23, 625),
    (24, 648),
    (36, 672),
    (24, 718),
    (19, 835),
    (15, 1285),
    (44, 1333),
    (166, 1356),
    (418, 1365),
    (633, 1365),
    (919, 1356),
    (1058, 1333),
    (1088, 1286),
    (1086, 906),
    (1079, 718),
    (1067, 672),
    (1079, 625),
    (1083, 130),
    (1070, 82),
    (1051, 59),
    (950, 36),
    (559, 14),
];
const BODY_INNER: &[(i32, i32)] = &[
    (516, 26),
    (153, 46),
    (58, 68),
    (39, 92),
    (27, 139),
    (35, 626),
    (36, 648),
    (48, 671),
    (36, 717),
    (31, 831),
    (22, 1276),
    (51, 1323),
    (172, 1345),
    (420, 1353),
    (631, 1353),
    (913, 1345),
    (1051, 1324),
    (1080, 1277),
    (1075, 901),
    (1067, 717),
    (1055, 671),
    (1067, 626),
    (1074, 138),
    (1062, 91),
    (1043, 68),
    (943, 45),
    (559, 26),
];

const INK: u32 = 0x001A_1C20;
const WHITE: u32 = 0x00F2_F3F5;
const BLUE: u32 = 0x001E_4FA8;
const RED: u32 = 0x00C8_4050;
const DOT: u32 = 0x006E_5C2E;

const DARK: CapStyle = CapStyle {
    top: 0x002E_5C8A,
    bottom: 0x0016_3660,
    edge: 0x000A_2038,
};
const ACCENT: CapStyle = CapStyle {
    top: 0x00C4_D9A8,
    bottom: 0x0098_BE80,
    edge: 0x0050_7848,
};
const LIGHT: CapStyle = CapStyle {
    top: 0x0044_C6EE,
    bottom: 0x0018_98D0,
    edge: 0x0008_5888,
};
const POWER: CapStyle = CapStyle {
    top: 0x00F2_A4B4,
    bottom: 0x00D8_6C82,
    edge: 0x0088_4050,
};
const TEAL: CapStyle = CapStyle {
    top: 0x0028_B2BA,
    bottom: 0x0012_8A96,
    edge: 0x0008_5058,
};
const CYAN: CapStyle = CapStyle {
    top: 0x0044_C6EE,
    bottom: 0x0018_98D0,
    edge: 0x0008_5888,
};

const SPEC: Modern = Modern {
    outer: BODY_OUTER,
    rim: BODY_RIM,
    inner: BODY_INNER,
    edge: 0x0068_6C72,
    rim_top: 0x00F6_F8FA,
    rim_bottom: 0x00A8_ACB2,
    face_top: 0x00C8_D8D8,
    face_bottom: 0x00B0_C4C4,
    bezel_top: 0x0078_7778,
    bezel_bottom: 0x006C_6B6C,
    glass_top: 0x0096_A191,
    glass_bottom: 0x008E_9A8C,
    glass_edge: 0x0020_2426,
    digit_y: 508,
    digit_x0: 350,
    digit_step: 64,
    digit_ink: BLUE,
    hinge_top: 0x00F0_F2F6,
    hinge_bottom: 0x00A8_ACB4,
    cap_top: 0x00E8_EAEE,
    cap_bottom: 0x0090_949C,
    cap_w: 192,
    deck_top: 0x00E4_E6EA,
    deck_bottom: 0x00C6_C8CE,
    key_y: [1002, 1088, 1180, 1268],
    key_x0: 99,
    key_step: 101,
    key_w: 84,
    key_h: 66,
    key_radius: 18,
    key_rim: 0x00F6_F8FC,
    bezel: Rect {
        x: 120,
        y: 80,
        width: 860,
        height: 470,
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
    bezel_radius: 28,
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
        label: "+/-",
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
        sup: "继续",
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
        ink: RED,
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
        label: "M+",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Right,
        label: "+",
        sup: "",
        style: 0,
        ink: WHITE,
        sup_ink: INK,
    },
    Legend {
        code: BbkKey::Enter,
        label: "输入",
        sup: "",
        style: 3,
        ink: INK,
        sup_ink: INK,
    },
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(80);
    let m = &SPEC;
    bbk7xx::modern(canvas, &mut keys, m, [&ROW0, &ROW1, &ROW2, &ROW3]);
    // Pale-blue inner frame around the glass and the eight-digit strip.
    canvas.rounded_vgrad(
        Rect {
            x: 180,
            y: 128,
            width: 735,
            height: 392,
        },
        22,
        0x00C4_D6D8,
        0x00B6_CACC,
    );
    canvas.rounded_vgrad(m.glass, 4, m.glass_top, m.glass_bottom);
    canvas.rounded_ring(m.glass, 4, 2, m.glass_edge);
    for i in 1..=8 {
        let x = m.digit_x0 + (i - 1) * m.digit_step;
        canvas.text_centered(&i.to_string(), x, m.digit_y, 30, m.digit_ink);
    }
    canvas.rounded_vgrad(
        Rect {
            x: 510,
            y: 12,
            width: 84,
            height: 38,
        },
        8,
        0x00F6_F8FA,
        0x00B0_B4BC,
    );
    canvas.text_centered_bold("步步高", 120, 602, 38, BLUE, 2, 2);
    canvas.text_centered("电子词典", 236, 604, 24, INK);
    canvas.text_centered("BA759", 340, 604, 22, INK);
    canvas.rounded_ring(
        Rect {
            x: 740,
            y: 583,
            width: 270,
            height: 38,
        },
        4,
        2,
        INK,
    );
    canvas.text_centered("http://www.gdbbk.com", 875, 602, 20, BLUE);
    canvas.line(56, 220, 56, 560, 2, DOT);
    canvas.ellipse_ring(56, 400, 42, 42, 2, DOT);
    canvas.line(14, 400, 140, 400, 2, DOT);
    canvas.line(56, 220, 140, 280, 2, DOT);
    canvas.ellipse_ring(1010, 540, 18, 18, 2, DOT);
    canvas.text_centered("F1", 885, 180, 20, BLUE);
    canvas.text_centered("同义", 945, 180, 22, INK);
    canvas.text_centered("F2", 885, 215, 20, BLUE);
    canvas.text_centered("反义", 945, 215, 22, INK);
    canvas.text_centered("F3", 885, 250, 20, BLUE);
    canvas.text_centered("拼音", 945, 250, 22, INK);

    // Function row: ON/OFF and five teal ovals, plus the navigation diamond.
    canvas.text_centered("ON/OFF", 91, 762, 20, 0x00D0_3048);
    bbk7xx::oval(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        91,
        815,
        60,
        69,
        POWER,
        0x00F8_FAFC,
        "",
        0,
        WHITE,
    );
    let f1: [(BbkKey, &str, &str, i32); 5] = [
        (BbkKey::EcSj, "汉英", "英汉", 197),
        (BbkKey::EcSw, "记事", "名片", 317),
        (BbkKey::HomeMenu, "换算", "计算", 437),
        (BbkKey::Ce, "测验", "提醒", 557),
        (BbkKey::Spk, "其它", "时间", 676),
    ];
    for &(code, cap, label, x) in &f1 {
        canvas.text_centered(cap, x, 762, 22, INK);
        bbk7xx::oval(
            canvas,
            &mut keys,
            code,
            x,
            807,
            77,
            75,
            TEAL,
            0x00F8_FAFC,
            label,
            24,
            WHITE,
        );
    }
    let pad: [(BbkKey, i32, i32, &str); 4] = [
        (BbkKey::Up, 815, 808, "▲"),
        (BbkKey::Left, 745, 860, "◀"),
        (BbkKey::Right, 885, 860, "▶"),
        (BbkKey::Down, 815, 910, "▼"),
    ];
    for &(code, x, y, arrow) in &pad {
        canvas.rounded(
            Rect::centered(x as usize, y as usize, 68, 68),
            10,
            0x00F6_F8FC,
        );
        canvas.rounded(Rect::centered(x as usize, y as usize, 62, 62), 8, DARK.top);
        canvas.text_centered(arrow, x, y, 34, WHITE);
        add_key(&mut keys, code, x, y, 62, 62);
    }
    canvas.text_centered("RESET", 910, 760, 18, INK);
    canvas.ellipse(910, 795, 22, 22, INK);
    add_key(&mut keys, BbkKey::Ce, 910, 795, 44, 44);
    canvas.rounded(Rect::centered(1006, 808, 72, 72), 10, DARK.top);
    canvas.text_centered("△", 1006, 808, 34, WHITE);
    add_key(&mut keys, BbkKey::PgUp, 1006, 808, 72, 72);
    canvas.rounded(Rect::centered(1006, 895, 72, 72), 10, DARK.top);
    canvas.text_centered("▽", 1006, 895, 34, WHITE);
    add_key(&mut keys, BbkKey::PgDn, 1006, 895, 72, 72);

    // Second function row: 课程 and four green F keys.
    bbk7xx::rounded_key(
        canvas,
        &mut keys,
        BbkKey::Dlg,
        126,
        903,
        84,
        74,
        10,
        CYAN,
        0x00F8_FAFC,
        "课程",
        24,
        WHITE,
    );
    let f2: [(BbkKey, &str, &str, i32); 4] = [
        (BbkKey::Key1, "F1", "插入", 264),
        (BbkKey::Key2, "F2", "删除", 384),
        (BbkKey::Key3, "F3", "查找", 505),
        (BbkKey::Key4, "F4", "修改", 625),
    ];
    for &(code, label, cap, x) in &f2 {
        canvas.text_centered(cap, x, 862, 20, INK);
        bbk7xx::oval(
            canvas,
            &mut keys,
            code,
            x,
            901,
            76,
            77,
            ACCENT,
            0x00F8_FAFC,
            label,
            26,
            INK,
        );
    }

    // Pale-green digit badges on the right half of the letter keys.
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
    canvas.rounded(
        Rect {
            x: 510,
            y: 1330,
            width: 66,
            height: 28,
        },
        4,
        0x002A_2C30,
    );
    keys
}
