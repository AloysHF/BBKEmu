//! Code-drawn BBK 5988 shell.
//!
//! Coordinates are measured on res/5988.png (1075x1387): a silver clamshell
//! with an embossed bezel around a green-grey panel, a printed E-DICTIONARY
//! strip, a silver hinge barrel, and a bright deck holding a pill caption row,
//! three rows of round black keys, a dotted speaker grille, Shift/Exit/Enter
//! keys, an embossed oval navigation pad and double-chevron arrow keys.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{add_key, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1075, 1387);
pub(super) const DEVICE: Rect = Rect {
    x: 2,
    y: 2,
    width: 1070,
    height: 1383,
};
pub(super) const GLASS: Rect = Rect {
    x: 151,
    y: 150,
    width: 772,
    height: 362,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00BA_BAC2;
const BODY_BOTTOM: u32 = 0x00B2_B2BA;
const BODY_EDGE: u32 = 0x0078_7880;
const LID_TOP: u32 = 0x00DC_DCE2;
const LID_BOTTOM: u32 = 0x00D2_D2DA;
const LID_HILITE: u32 = 0x00E2_E2E8;
const GROOVE_BOTTOM: u32 = 0x0090_9098;
const BEZEL_TOP: u32 = 0x00C8_C9D0;
const BEZEL_BOTTOM: u32 = 0x00C0_C1C8;
const BEZEL_EDGE: u32 = 0x0044_444C;
const GLASS_TOP: u32 = 0x008D_9D97;
const GLASS_BOTTOM: u32 = 0x0089_9993;
const GLASS_EDGE: u32 = 0x0030_3634;
const LIP_TOP: u32 = 0x00F0_F0F6;
const LIP_BOTTOM: u32 = 0x00D2_D2DA;
const LIP_EDGE: u32 = 0x00EE_EEF4;
const STEP_TOP: u32 = 0x008E_8E96;
const STEP_BOTTOM: u32 = 0x00A6_A6AE;
const STEP_SEAM: u32 = 0x0060_6068;
const HINGE_TOP: u32 = 0x0094_949C;
const HINGE_BOTTOM: u32 = 0x00A8_A8B0;
const HINGE_EDGE: u32 = 0x0070_7078;
const HINGE_HILITE: u32 = 0x00FA_FAFF;
const HINGE_SHADE: u32 = 0x006C_6C74;
const STRIP_TOP: u32 = 0x00C2_C2CA;
const STRIP_BOTTOM: u32 = 0x00F4_F4FA;
const DECK_TOP: u32 = 0x00D6_D6DE;
const DECK_BOTTOM: u32 = 0x00D2_D2DA;
const DECK_EDGE: u32 = 0x0074_747C;
const INK: u32 = 0x0014_1418;
const PRINT: u32 = 0x0050_5058;
const WHITE_INK: u32 = 0x00F2_F2F4;

const DARK: Cap = Cap::new(0x0036_3638, 0x0024_2426, 0x0008_080A, 0x00F2_F2F4);
const POWER: Cap = Cap::new(0x00E4_E4EA, 0x00C0_C1C8, 0x0034_343C, 0x0018_181C);

const PILL_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "习语", "复合", "派生", "用法", "同反", "反查", "英美",
];
const PILL_X: [i32; 10] = [191, 279, 366, 454, 541, 628, 716, 805, 893, 977];

const QWERTY: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Q, "Q", "Ac"),
    (BbkKey::W, "W", "c"),
    (BbkKey::E, "E", "+/-"),
    (BbkKey::R, "R", "%"),
    (BbkKey::T, "T", "·"),
    (BbkKey::Y, "Y", "+"),
    (BbkKey::U, "U", "−"),
    (BbkKey::I, "I", "×"),
    (BbkKey::O, "O", "÷"),
    (BbkKey::P, "P", "="),
];
const QWERTY_X: [i32; 10] = [101, 199, 297, 395, 493, 590, 687, 784, 881, 978];

const ASDF: [(BbkKey, &str, &str); 9] = [
    (BbkKey::A, "A", "sin"),
    (BbkKey::S, "S", "cos"),
    (BbkKey::D, "D", "tan"),
    (BbkKey::F, "F", "1/x"),
    (BbkKey::G, "G", "log"),
    (BbkKey::H, "H", "ln"),
    (BbkKey::J, "J", "xʸ"),
    (BbkKey::K, "K", "√"),
    (BbkKey::L, "L", "π"),
];
const ASDF_X: [i32; 9] = [151, 250, 348, 446, 544, 642, 739, 836, 933];
const ASDF_CAPTIONS: [(&str, &str); 9] = [
    ("sin", "−1"),
    ("cos", "−1"),
    ("tan", "−1"),
    ("hyp", ""),
    ("10", "x"),
    ("e", "x"),
    ("x√y", ""),
    ("x", "2"),
    ("x!", ""),
];
const ASDF_CAPTION_X: [i32; 9] = [149, 246, 344, 444, 542, 639, 737, 835, 931];

const ZXCV: [(BbkKey, &str, &str); 7] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ""),
    (BbkKey::C, "C", ""),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M−"),
    (BbkKey::N, "N", "MC"),
    (BbkKey::M, "M", "MR"),
];
const ZXCV_X: [i32; 7] = [199, 298, 397, 496, 594, 693, 791];
const ZXCV_CAPTIONS: [&str; 7] = [")", ",", ".", "—", "/", "?", "*"];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    let body = Rect {
        x: 4,
        y: 4,
        width: 1064,
        height: 1368,
    };
    canvas.rounded_vgrad(body, 44, BODY_TOP, BODY_BOTTOM);
    canvas.rounded_ring(body, 44, 2, BODY_EDGE);

    // Bright top rim bevel above the seam where the lid rolls over.
    canvas.rounded_vgrad(
        Rect {
            x: 9,
            y: 9,
            width: 1054,
            height: 10,
        },
        5,
        0x00DC_DCE2,
        0x00D8_D8E0,
    );
    canvas.rounded(
        Rect {
            x: 14,
            y: 10,
            width: 1044,
            height: 3,
        },
        1,
        0x00F6_F6FA,
    );
    // Dark seam: a hard shadow line, a mid-grey plateau and a soft fade.
    canvas.rounded(
        Rect {
            x: 22,
            y: 19,
            width: 1030,
            height: 7,
        },
        3,
        0x004E_4E56,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 22,
            y: 25,
            width: 1030,
            height: 19,
        },
        6,
        0x007A_7A82,
        GROOVE_BOTTOM,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 22,
            y: 43,
            width: 1030,
            height: 9,
        },
        4,
        0x0094_949C,
        0x00CC_CCD4,
    );

    // Light lid face inside the chamfered rim.
    let lid = Rect {
        x: 46,
        y: 46,
        width: 982,
        height: 594,
    };
    canvas.rounded_vgrad(lid, 28, LID_TOP, LID_BOTTOM);
    canvas.rounded_ring(lid, 28, 2, LID_HILITE);
    canvas.rounded(
        Rect {
            x: 52,
            y: 52,
            width: 970,
            height: 7,
        },
        3,
        0x00EC_ECF0,
    );

    // Top latch tab with its bright lip and dark recess.
    canvas.rounded_vgrad(
        Rect {
            x: 504,
            y: 20,
            width: 64,
            height: 15,
        },
        4,
        0x0070_7078,
        0x00B8_B8C0,
    );
    canvas.rounded(
        Rect {
            x: 504,
            y: 33,
            width: 64,
            height: 4,
        },
        2,
        0x00F2_F2F6,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 504,
            y: 37,
            width: 64,
            height: 31,
        },
        5,
        0x000A_0A0E,
        0x0098_98A0,
    );
    canvas.rounded(
        Rect {
            x: 504,
            y: 66,
            width: 64,
            height: 3,
        },
        1,
        0x0058_5860,
    );

    // Embossed bezel with its glass, brand and the digit row under the panel.
    let bezel = Rect {
        x: 86,
        y: 85,
        width: 901,
        height: 481,
    };
    canvas.rounded_vgrad(bezel, 22, BEZEL_TOP, BEZEL_BOTTOM);
    canvas.rounded_ring(bezel, 22, 2, BEZEL_EDGE);
    canvas.rounded(GLASS, 18, GLASS_EDGE);
    canvas.rounded_vgrad(
        Rect {
            x: GLASS.x + 6,
            y: GLASS.y + 6,
            width: GLASS.width - 12,
            height: GLASS.height - 12,
        },
        13,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    canvas.text_centered_bold_stretched("步步高", 539, 123, 52, 0x00E8_E8EC, 0.18, 1.0, 2, 2);
    canvas.text_centered_bold_stretched("步步高", 539, 120, 52, 0x0060_6066, 0.18, 1.0, 2, 2);
    for index in 0..10 {
        let digit = if index == 9 {
            "0".to_string()
        } else {
            (index + 1).to_string()
        };
        canvas.text_centered_bold(&digit, 289 + index * 55, 537, 30, 0x0064_646A, 2, 1);
    }

    // Bright lip under the bezel and the recessed strip above the hinge.
    canvas.rounded_vgrad(
        Rect {
            x: 86,
            y: 568,
            width: 901,
            height: 22,
        },
        4,
        LIP_TOP,
        LIP_BOTTOM,
    );
    canvas.rounded(
        Rect {
            x: 86,
            y: 589,
            width: 901,
            height: 4,
        },
        2,
        LIP_EDGE,
    );
    canvas.rounded(
        Rect {
            x: 86,
            y: 592,
            width: 901,
            height: 3,
        },
        1,
        0x0070_7078,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 118,
            y: 595,
            width: 840,
            height: 44,
        },
        2,
        STEP_TOP,
        STEP_BOTTOM,
    );
    for x in [115, 957] {
        canvas.rounded(
            Rect {
                x,
                y: 595,
                width: 4,
                height: 44,
            },
            2,
            STEP_SEAM,
        );
    }

    // Silver hinge barrel: bright specular band, dark under-curve and seams.
    let hinge = Rect {
        x: 5,
        y: 640,
        width: 1064,
        height: 94,
    };
    canvas.rounded_vgrad(hinge, 47, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 47, 2, HINGE_EDGE);
    canvas.rounded_vgrad(
        Rect {
            x: 20,
            y: 650,
            width: 1034,
            height: 24,
        },
        12,
        0x0094_949C,
        HINGE_HILITE,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 20,
            y: 674,
            width: 1034,
            height: 24,
        },
        12,
        HINGE_HILITE,
        0x009C_9CA4,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 16,
            y: 698,
            width: 1042,
            height: 14,
        },
        7,
        0x009C_9CA4,
        HINGE_SHADE,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 16,
            y: 712,
            width: 1042,
            height: 16,
        },
        8,
        HINGE_SHADE,
        0x0098_98A0,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 16,
            y: 728,
            width: 1042,
            height: 8,
        },
        4,
        0x009C_9CA4,
        0x00AA_AAB2,
    );
    for x in [5, 963] {
        canvas.rounded_vgrad(
            Rect {
                x,
                y: 648,
                width: 102,
                height: 22,
            },
            16,
            0x0088_8890,
            0x00F8_F8FE,
        );
        canvas.rounded_vgrad(
            Rect {
                x,
                y: 670,
                width: 102,
                height: 24,
            },
            16,
            0x00F8_F8FE,
            0x0070_7078,
        );
        canvas.rounded_vgrad(
            Rect {
                x,
                y: 694,
                width: 102,
                height: 14,
            },
            10,
            0x0070_7078,
            0x0028_282C,
        );
        canvas.rounded_vgrad(
            Rect {
                x,
                y: 708,
                width: 102,
                height: 26,
            },
            12,
            0x0080_8088,
            0x0010_1014,
        );
    }
    for x in [107, 961] {
        canvas.rounded(
            Rect {
                x,
                y: 642,
                width: 4,
                height: 90,
            },
            2,
            0x0040_4048,
        );
    }

    // Bright deck.
    let deck = Rect {
        x: 5,
        y: 736,
        width: 1063,
        height: 636,
    };
    canvas.rounded_vgrad(deck, 36, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 36, 3, DECK_EDGE);

    // Printed E-DICTIONARY strip with its bright lower sheen.
    canvas.rounded_vgrad(
        Rect {
            x: 112,
            y: 738,
            width: 846,
            height: 32,
        },
        8,
        STRIP_TOP,
        STRIP_BOTTOM,
    );
    canvas.rounded(
        Rect {
            x: 112,
            y: 768,
            width: 846,
            height: 8,
        },
        4,
        0x00EA_EAF0,
    );
    canvas.poly(&[(225, 728), (225, 756), (183, 742)], PRINT);
    canvas.text_sheared_scaled("E-DICTIONARY", 248, 750, 24, PRINT, 0.0, 0.88);
    canvas.text_sheared_scaled("电子词典", 424, 751, 24, PRINT, 0.0, 1.05);
    canvas.text_sheared_scaled("朗文5988", 547, 750, 24, PRINT, 0.0, 0.91);
    canvas.text_sheared_scaled("http://www.eebbk.com", 670, 750, 24, PRINT, 0.0, 0.96);

    // Power key with printed icon.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        59,
        786,
        48,
        48,
        -1,
        &POWER,
        "",
        20,
    );
    canvas.ellipse_ring(59, 786, 10, 10, 4, INK);
    canvas.rounded(
        Rect {
            x: 57,
            y: 771,
            width: 4,
            height: 13,
        },
        2,
        INK,
    );

    // Pill caption row: 目录 plus ten numbered dictionary keys.
    pill(canvas, 104, 841, 66, 37);
    canvas.text_centered_bold("目录", 104, 840, 18, 0x0010_1014, 2, 1);
    for (index, (x, label)) in PILL_X.iter().zip(PILL_LABELS.iter()).enumerate() {
        let x = *x;
        pill(canvas, x, 841, 66, 37);
        add_key(&mut keys, digit_key(index), x, 841, 66, 37);
        let number = (index + 1).to_string();
        canvas.text_centered_bold(&number, x - 20, 840, 24, 0x0010_1014, 2, 1);
        canvas.text_centered_bold(label, x + 5, 840, 18, 0x0010_1014, 2, 1);
    }

    // Round black letter keys: big letter on top, math suffix underneath.
    for (index, (code, glyph, suffix)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        round_key(canvas, &mut keys, *code, x, 910, 68);
        canvas.text_centered_bold(glyph, x, 898, 28, WHITE_INK, 2, 1);
        canvas.text_centered(suffix, x, 920, 20, WHITE_INK);
    }
    for (index, (code, glyph, suffix)) in ASDF.iter().enumerate() {
        let x = ASDF_X[index];
        round_key(canvas, &mut keys, *code, x, 990, 69);
        canvas.text_centered_bold(glyph, x, 978, 28, WHITE_INK, 2, 1);
        canvas.text_centered(suffix, x, 1003, 20, WHITE_INK);
        let (base, sup) = ASDF_CAPTIONS[index];
        caption(canvas, base, sup, ASDF_CAPTION_X[index]);
    }

    // Third round row: 输入法, Z..M, 空格, 中英符.
    round_key(canvas, &mut keys, BbkKey::Input, 102, 1073, 70);
    canvas.text_centered_bold("输入", 102, 1060, 22, WHITE_INK, 2, 1);
    canvas.text_centered_bold("法", 102, 1084, 22, WHITE_INK, 2, 1);
    text_at(canvas, "Caps", 100, 1027, 18, INK);
    for (index, (code, glyph, suffix)) in ZXCV.iter().enumerate() {
        let x = ZXCV_X[index];
        round_key(canvas, &mut keys, *code, x, 1073, 70);
        canvas.text_centered_bold(glyph, x, 1060, 28, WHITE_INK, 2, 1);
        if !suffix.is_empty() {
            canvas.text_centered(suffix, x, 1085, 20, WHITE_INK);
        }
        text_at(canvas, ZXCV_CAPTIONS[index], x, 1028, 20, INK);
    }
    round_key(canvas, &mut keys, BbkKey::Space, 886, 1073, 70);
    canvas.text_centered_bold("空格", 886, 1060, 22, WHITE_INK, 2, 1);
    canvas.text_centered("Exp", 886, 1084, 20, WHITE_INK);
    text_at(canvas, "O/II", 890, 1028, 18, INK);
    round_key(canvas, &mut keys, BbkKey::Ce, 986, 1073, 70);
    canvas.text_centered_bold("中英", 986, 1060, 22, WHITE_INK, 2, 1);
    canvas.text_centered_bold("符", 986, 1084, 22, WHITE_INK, 2, 1);
    text_at(canvas, "帮助", 987, 1029, 20, INK);

    // Speaker grille dots.
    for col in 0..17 {
        let x = 46 + (col * 134) / 10;
        let offset = if col % 2 == 0 { 14 } else { 0 };
        for row in 0..7 {
            let y = 1145 + row * 27 + offset;
            if y <= 1315 {
                canvas.ellipse(x, y, 5, 5, 0x0022_2226);
            }
        }
    }

    // Shift, Exit and Enter keys.
    for (code, label, x, w, size) in [
        (BbkKey::Zy, "Shift", 382, 88, 28),
        (BbkKey::Exit, "Exit", 497, 98, 28),
        (BbkKey::Enter, "Enter", 616, 130, 28),
    ] {
        button(canvas, x, 1215, w, 68, 12);
        stretched_at(canvas, label, x, 1223, size, INK, 0.85);
        add_key(&mut keys, code, x, 1215, w, 68);
    }

    // Embossed oval navigation pad.
    canvas.ellipse_vgrad(818, 1215, 104, 77, 0x00D4_D4DC, 0x00B0_B0B8);
    canvas.ellipse_ring(818, 1215, 104, 77, 5, 0x0064_6872);
    canvas.ellipse_ring(818, 1215, 108, 81, 2, 0x00E8_E8EE);
    for (x0, y0, x1, y1) in [
        (778, 1202, 750, 1162),
        (858, 1202, 886, 1162),
        (778, 1228, 750, 1268),
        (858, 1228, 886, 1268),
    ] {
        canvas.line(x0, y0, x1, y1, 1, 0x0088_8A94);
    }
    canvas.rounded_vgrad(
        Rect {
            x: 774,
            y: 1203,
            width: 88,
            height: 24,
        },
        12,
        0x00C8_C8D2,
        0x00A8_A8B2,
    );
    canvas.rounded_ring(
        Rect {
            x: 774,
            y: 1203,
            width: 88,
            height: 24,
        },
        12,
        2,
        0x0060_646E,
    );
    for (x, y, direction, label, lx, ly) in [
        (818, 1150, (0, -1), "修改", 818, 1178),
        (818, 1279, (0, 1), "查找", 818, 1250),
        (730, 1215, (-1, 0), "删除", 772, 1215),
        (907, 1215, (1, 0), "插入", 880, 1215),
    ] {
        canvas.triangle(x, y, 12, direction, 0x0074_7880);
        canvas.text_centered(label, lx, ly, 18, 0x0058_5C64);
    }
    add_key(&mut keys, BbkKey::Modify, 818, 1170, 66, 52);
    add_key(&mut keys, BbkKey::Search, 818, 1256, 70, 56);
    add_key(&mut keys, BbkKey::Del, 762, 1215, 64, 56);
    add_key(&mut keys, BbkKey::Insert, 880, 1215, 64, 56);

    // Double-chevron arrow keys.
    for (code, x, y, direction) in [
        (BbkKey::PgUp, 989, 1170, (0, -1)),
        (BbkKey::PgDn, 990, 1257, (0, 1)),
    ] {
        button(canvas, x, y, 66, 68, 12);
        canvas.triangle(x, y - 10, 12, direction, 0x0060_646C);
        canvas.triangle(x, y + 10, 12, direction, 0x0060_646C);
        add_key(&mut keys, code, x, y, 66, 68);
    }

    // Shaded bottom rim and bright edge.
    canvas.rounded_vgrad(
        Rect {
            x: 8,
            y: 1344,
            width: 1058,
            height: 21,
        },
        4,
        0x00A8_A8B0,
        0x00A0_A0A8,
    );
    canvas.rounded(
        Rect {
            x: 8,
            y: 1365,
            width: 1058,
            height: 3,
        },
        1,
        0x00C4_C4CC,
    );

    // Bottom slot with its bright frame, and the rubber foot below the rim.
    canvas.rounded(
        Rect {
            x: 484,
            y: 1316,
            width: 108,
            height: 38,
        },
        12,
        0x00D4_D4DC,
    );
    canvas.rounded_ring(
        Rect {
            x: 484,
            y: 1316,
            width: 108,
            height: 38,
        },
        12,
        2,
        0x00F0_F0F6,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 498,
            y: 1322,
            width: 78,
            height: 27,
        },
        8,
        0x001C_1C20,
        0x0052_5256,
    );
    let foot = Rect {
        x: 468,
        y: 1372,
        width: 134,
        height: 14,
    };
    canvas.rounded_vgrad(foot, 7, 0x0070_7078, 0x001C_1C20);
    canvas.rounded_ring(foot, 7, 1, 0x0010_1014);

    keys
}

/// A round black key with the light bevel halo pressed into the deck.
fn round_key(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>, code: BbkKey, x: i32, y: i32, d: i32) {
    canvas.ellipse(x, y, d / 2 + 3, d / 2 + 3, 0x00E6_E6EC);
    canvas.ellipse(x, y, d / 2 + 1, d / 2 + 1, 0x00B4_B4BC);
    kit::key(canvas, keys, code, x, y, d, d, -1, &DARK, "", 20);
}

/// A light capsule key with a dark rim, inner bevel and bottom shade.
fn pill(canvas: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    canvas.rounded(
        rect(x - w / 2 - 1, y - h / 2 - 1, w + 2, h + 2),
        11,
        0x002C_2C32,
    );
    canvas.rounded_vgrad(
        rect(x - w / 2 + 3, y - h / 2 + 3, w - 6, h - 6),
        8,
        0x00D4_D4DA,
        0x00E6_E6EA,
    );
    canvas.rounded(
        rect(x - w / 2 + 7, y - h / 2 + 4, w - 14, 2),
        1,
        0x00EC_ECF0,
    );
    canvas.rounded(
        rect(x - w / 2 + 6, y + h / 2 - 6, w - 12, 2),
        1,
        0x00A0_A0A6,
    );
}

/// A silver key with a thick dark rim and beveled face.
fn button(canvas: &mut Canvas, x: i32, y: i32, w: i32, h: i32, radius: usize) {
    canvas.rounded(
        rect(x - w / 2 - 1, y - h / 2 - 1, w + 2, h + 2),
        radius + 1,
        0x0018_181C,
    );
    canvas.rounded_vgrad(
        rect(x - w / 2 + 4, y - h / 2 + 4, w - 8, h - 8),
        radius - 2,
        0x00DE_DEE4,
        0x00C0_C1C8,
    );
    canvas.rounded(
        rect(x - w / 2 + 10, y - h / 2 + 5, w - 20, 3),
        1,
        0x00F0_F0F4,
    );
    canvas.rounded(
        rect(x - w / 2 + 9, y + h / 2 - 10, w - 18, 4),
        1,
        0x0098_98A0,
    );
}

/// Centred condensed text positioned by its baseline.
fn stretched_at(
    canvas: &mut Canvas,
    text: &str,
    cx: i32,
    baseline: i32,
    size: u8,
    color: u32,
    stretch: f32,
) {
    let width = (Canvas::text_width(text, size) as f32 * stretch).round() as i32;
    canvas.text_sheared_scaled(text, cx - width / 2, baseline, size, color, 0.0, stretch);
}

/// Integer source-space rectangle.
fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect {
        x: x.max(0) as usize,
        y: y.max(0) as usize,
        width: width.max(1) as usize,
        height: height.max(1) as usize,
    }
}

/// Centred text positioned by its baseline rather than its ink box.
fn text_at(canvas: &mut Canvas, text: &str, cx: i32, baseline: i32, size: u8, color: u32) {
    let width = Canvas::text_width(text, size);
    canvas.text(text, cx - width / 2, baseline, size, color);
}

/// A small printed math caption: base text with a raised superscript.
fn caption(canvas: &mut Canvas, base: &str, sup: &str, cx: i32) {
    let base_w = Canvas::text_width(base, 20);
    let sup_w = if sup.is_empty() {
        0
    } else {
        Canvas::text_width(sup, 13) + 1
    };
    let left = cx - (base_w + sup_w) / 2;
    canvas.text(base, left, 948, 20, INK);
    if !sup.is_empty() {
        canvas.text(sup, left + base_w + 1, 939, 13, INK);
    }
}

fn digit_key(index: usize) -> BbkKey {
    match index {
        0 => BbkKey::Key1,
        1 => BbkKey::Key2,
        2 => BbkKey::Key3,
        3 => BbkKey::Key4,
        4 => BbkKey::Key5,
        5 => BbkKey::Key6,
        6 => BbkKey::Key7,
        7 => BbkKey::Key8,
        8 => BbkKey::Key9,
        _ => BbkKey::Key0,
    }
}
