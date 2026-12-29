//! Code-drawn BBK 9288T shell.
//!
//! Coordinates are measured on res/9288T.png (1133x1305): a white clamshell
//! with a blue-grey bezel, a row of pale oval command keys above a grey-blue
//! keyboard, and a bottom strip of function keys beside the arrow pad.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{add_key, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1133, 1305);
pub(super) const DEVICE: Rect = Rect {
    x: 1,
    y: 2,
    width: 1130,
    height: 1301,
};
pub(super) const GLASS: Rect = Rect {
    x: 152,
    y: 90,
    width: 832,
    height: 390,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00E9_E9F0;
const BODY_BOTTOM: u32 = 0x00DE_DFE8;
const BODY_EDGE: u32 = 0x00B0_B2B9;
const BEZEL: u32 = 0x00B4_BFCF;
const BEZEL_EDGE: u32 = 0x0084_8FA0;
const GLASS_TOP: u32 = 0x0082_9A9B;
const GLASS_BOTTOM: u32 = 0x0080_9699;
const BRAND: u32 = 0x0059_6573;
const INK: u32 = 0x0026_282E;
const HINGE_BAND: u32 = 0x00A0_A6B0;
const HINGE_LINE: u32 = 0x005A_7283;
const DECK_TOP: u32 = 0x00EE_EFF6;
const DECK_BOTTOM: u32 = 0x00DE_DFE8;
const DECK_EDGE: u32 = 0x00A8_AAB4;

/// Grey-blue keyboard caps, sampled at the centre of the reference keys.
const KEY: Cap = Cap::new(0x00AF_BFCF, 0x009C_ACC0, 0x0032_4155, 0x0023_3250);
const KEY_LIGHT: Cap = Cap::new(0x00A6_B7C7, 0x0092_A5B8, 0x003C_4B60, 0x002A_3C60);
const TOP_KEY: Cap = Cap::new(0x00D7_D9E2, 0x00C6_C8D2, 0x007E_828C, 0x0059_6573);
const BOTTOM_KEY: Cap = Cap::new(0x00BC_CCE0, 0x00A8_BCD4, 0x0040_5068, 0x0023_3250);

const TOP_KEYS: [(&str, BbkKey); 6] = [
    ("开始", BbkKey::Dlg),
    ("翻译", BbkKey::Search),
    ("朗文", BbkKey::HomeMenu),
    ("考场", BbkKey::EcSw),
    ("灯光", BbkKey::Ce),
    ("开关", BbkKey::OnOff),
];

/// Measured key centres: 84px caps on an 87px pitch.
const TEN_COLS: [i32; 10] = [175, 262, 349, 436, 523, 610, 697, 784, 870, 957];
const NINE_COLS: [i32; 9] = [261, 348, 435, 522, 609, 696, 783, 870, 957];
/// Z-row letter centres: the row starts one slot later than the A row because
/// of the extra 字体 key; measured seams are 304/391/478/565/653/740/826/914.
const SEVEN_COLS: [i32; 7] = [347, 434, 521, 609, 696, 783, 870];

/// Pale grey band carrying the speaker and oval command keys, measured on the
/// reference at y = 690..820.
fn command_band(dy: usize) -> u32 {
    let t = dy as f32 / 129.0;
    let v = if t < 0.31 {
        235.0 - 30.0 * (t / 0.31)
    } else if t < 0.43 {
        205.0 - 9.0 * ((t - 0.31) / 0.12)
    } else {
        196.0 + 9.0 * ((t - 0.43) / 0.57)
    };
    let v = v.round() as u32;
    (v << 16) | ((v + 2) << 8) | (v + 12)
}

/// Mid-row cap colour sampled from the reference photograph.
fn row_base(y: i32) -> (u32, u32, u32) {
    match y {
        883 => (147, 165, 184),
        950 => (158, 175, 191),
        1022 => (157, 175, 194),
        1089 => (159, 177, 197),
        1161 => (172, 190, 212),
        _ => (160, 178, 197),
    }
}

/// Vertical cap shading measured on a reference Q-row key: a dark top rim,
/// a flat body and a bright lower lip just above the bottom edge.
fn cap_shade(base: (u32, u32, u32), dy: usize, height: usize) -> u32 {
    let t = dy as f32 / (height - 1).max(1) as f32;
    let delta = if t < 0.06 {
        -24.0
    } else if t < 0.70 {
        -3.0 + 7.0 * (t / 0.70)
    } else if t < 0.88 {
        4.0 + 35.0 * ((t - 0.70) / 0.18)
    } else {
        39.0 - 25.0 * ((t - 0.88) / 0.12)
    };
    let shift = delta.round() as i32;
    let channel = |v: u32| (v as i32 + shift).clamp(0, 255) as u32;
    (channel(base.0) << 16) | (channel(base.1) << 8) | channel(base.2)
}

/// Ink of the printed legends, sampled from the reference key faces.
const LEGEND_INK: u32 = 0x0014_2233;
const SUPER_INK: u32 = 0x0026_384C;
const DIGIT_INK: u32 = 0x0046_628C;

/// Secondary (upper) legend printed on each key, measured from the reference.
/// Empty means no superscript. Keyed by the main label so the rows can share
/// one drawing path.
fn super_legend(label: &str) -> &'static str {
    match label {
        "1" => "'",
        "2" => "·",
        "3" => "'",
        "4" => "/",
        "5" => "@",
        "6" => "-",
        "7" => "?",
        "8" => "*",
        "9" => "(",
        "0" => ")",
        "Q" => "π",
        "W" => "<>",
        "E" => "°",
        "R" => "X!",
        "T" => "+/-",
        "Y" => "·",
        "U" => "+",
        "I" => "-",
        "O" => "×",
        "P" => "÷",
        "空格" => "In",
        "A" => "MC",
        "S" => "MR",
        "D" => "MS",
        "F" => "M+",
        "G" => "√x",
        "H" => "xʸ",
        "J" => "10ˣ",
        "K" => "eˣ",
        "L" => "log",
        "Shift" => "Caps",
        "Z" => "sin",
        "X" => "cos",
        "C" => "tan",
        "V" => "lnv",
        "B" => "hyp",
        "N" => "1/X",
        "M" => "Ac",
        _ => "",
    }
}

/// Key cap plus the printed legends, matching the reference: a bold italic
/// main legend and a smaller italic superscript near the top-right corner.
#[allow(clippy::too_many_arguments)]
fn key(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    code: BbkKey,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    radius: i32,
    _look: &Cap,
    label: &str,
    size: u8,
) {
    if y == 770 {
        // Round domed command key: dark outer ring, bright inner rim and a
        // gently shaded face, with a bold near-black legend. The keys are
        // ~54px circles with a wider gap before the power button.
        let r = 27;
        canvas.ellipse(x, y, r + 2, r + 2, 0x00B4_B6BE);
        canvas.ellipse(x, y, r + 1, r + 1, 0x00F0_F1F4);
        canvas.ellipse(x, y, r, r, 0x00C4_C6CE);
        canvas.ellipse_vgrad(x, y, r - 2, r - 2, 0x00E8_E9EE, 0x00CF_D1D8);
        if label == "开关" {
            // Power glyph: ring with a gap at the top and a vertical stroke.
            canvas.ellipse_arc(x, y, 10, 10, 3, 135.0, 405.0, 0x0000_0000);
            canvas.fill(
                Rect {
                    x: (x - 1) as usize,
                    y: (y - 15) as usize,
                    width: 3,
                    height: 12,
                },
                0x0000_0000,
            );
        } else {
            canvas.text_centered_bold_stretched(
                label,
                x,
                y + 1,
                size - 2,
                0x001A_1C22,
                0.0,
                1.0,
                2,
                1,
            );
        }
        add_key(keys, code, x, y, width, height);
        return;
    }
    let rect = Rect::centered(x as usize, y as usize, width as usize, height as usize);
    let corner = radius.max(0) as usize;
    let base = row_base(y);
    canvas.rounded_paint(rect, corner, |dy| cap_shade(base, dy, height as usize));
    canvas.rounded_ring(rect, corner, 1, 0x001D_2D3D);

    if label == "空格" {
        // Wide space key: two widely spaced characters with an italic In.
        canvas.text_centered_bold_stretched("空　格", x, y + 3, size, LEGEND_INK, 0.22, 1.0, 2, 2);
        canvas.text_centered_bold_stretched(
            "In",
            x + width / 2 - 22,
            y - height / 2 + 20,
            15,
            SUPER_INK,
            0.22,
            1.0,
            2,
            1,
        );
        add_key(keys, code, x, y, width, height);
        return;
    }
    if label == "Shift" {
        // Wide shift key: a large outline up-arrow on the left, Shift on the right.
        canvas.poly(
            &[
                (x - 58, y + 2),
                (x - 43, y - 18),
                (x - 28, y + 2),
                (x - 48, y + 2),
                (x - 48, y + 16),
                (x - 38, y + 16),
                (x - 38, y + 2),
            ],
            LEGEND_INK,
        );
        canvas.text_centered_bold_stretched(
            label,
            x + 30,
            y + 3,
            size,
            LEGEND_INK,
            0.26,
            1.0,
            2,
            2,
        );
        canvas.text_centered_bold_stretched(
            "Caps",
            x + width / 2 - 22,
            y - height / 2 + 18,
            13,
            SUPER_INK,
            0.22,
            1.0,
            2,
            1,
        );
        add_key(keys, code, x, y, width, height);
        return;
    }
    let super_mark = super_legend(label);
    let digit = label.len() == 1 && label.as_bytes()[0].is_ascii_digit();
    if !label.is_empty() {
        if digit {
            // Digits are small blue italics sitting low in the key.
            canvas.text_centered_bold_stretched(
                label,
                x,
                y + 14,
                size - 6,
                DIGIT_INK,
                0.28,
                0.9,
                1,
                1,
            );
        } else {
            canvas.text_centered_bold_stretched(
                label,
                x - 4,
                y + 3,
                size,
                LEGEND_INK,
                0.26,
                1.0,
                2,
                2,
            );
        }
    }
    if !super_mark.is_empty() {
        let super_size = if label.len() <= 1 { 15u8 } else { 13u8 };
        canvas.text_centered_bold_stretched(
            super_mark,
            x + width / 2 - 22,
            y - height / 2 + 20,
            super_size,
            SUPER_INK,
            0.22,
            1.0,
            2,
            1,
        );
    }
    add_key(keys, code, x, y, width, height);
}

#[allow(clippy::too_many_arguments)]
fn row_at(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    y: i32,
    width: i32,
    height: i32,
    look: &Cap,
    labels: &[&str],
    codes: &[BbkKey],
    centres: &[i32],
    size: u8,
) {
    for index in 0..labels.len().min(codes.len()).min(centres.len()) {
        key(
            canvas,
            keys,
            codes[index],
            centres[index],
            y,
            width,
            height,
            12,
            look,
            labels[index],
            size,
        );
    }
}

/// Hinge barrel shading, y = 596..688, from the reference centre-row profile:
/// a bright crown at y ~= 628 and a long shadow towards the deck.
fn barrel(y: usize) -> u32 {
    let t = y as f32 / 92.0;
    let v = if t < 0.35 {
        233.0 + 14.0 * (t / 0.35)
    } else {
        247.0 - 51.0 * ((t - 0.35) / 0.65)
    };
    let v = v.round() as u32;
    (v << 16) | (v << 8) | (v + 7)
}

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 44, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Lid bezel, glass and the italic wordmark on the lower bezel.
    for x in [65, 542, 1019] {
        canvas.rounded(
            Rect {
                x,
                y: 5,
                width: 62,
                height: 18,
            },
            6,
            0x00F8_F8FA,
        );
    }
    kit::screen(
        canvas,
        Rect {
            x: 93,
            y: 60,
            width: 950,
            height: 460,
        },
        20,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        8,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    // The bezel dips into a shallow flat-bottomed tongue under the wordmark:
    // the lower edge is y=520 outside x=440..700 and y=548 across the tongue.
    canvas.rounded_corners_paint(
        Rect {
            x: 440,
            y: 500,
            width: 260,
            height: 48,
        },
        [0, 0, 22, 22],
        |_| BEZEL,
    );
    // Bottom edge of the tongue: a thin darker rim along its lower curve only
    // (no line across the top, where the bezel continues seamlessly).
    canvas.fill(
        Rect {
            x: 462,
            y: 546,
            width: 216,
            height: 2,
        },
        BEZEL_EDGE,
    );
    canvas.ellipse_arc(462, 526, 22, 22, 2, 90.0, 180.0, BEZEL_EDGE);
    canvas.ellipse_arc(678, 526, 22, 22, 2, 0.0, 90.0, BEZEL_EDGE);

    canvas.text_centered_bold_stretched("步步高", 566, 517, 36, BRAND, 0.25, 1.45, 4, 2);

    // Hinge: shadow band, dark seam, then the shaded cylindrical barrel.
    canvas.rounded(
        Rect {
            x: 50,
            y: 568,
            width: 1030,
            height: 22,
        },
        8,
        HINGE_BAND,
    );
    canvas.fill(
        Rect {
            x: 50,
            y: 590,
            width: 1030,
            height: 6,
        },
        HINGE_LINE,
    );
    canvas.rounded_paint(
        Rect {
            x: 40,
            y: 596,
            width: 1040,
            height: 93,
        },
        30,
        barrel,
    );

    // White deck below the hinge.
    canvas.rounded_vgrad(
        Rect {
            x: 16,
            y: 690,
            width: 1100,
            height: 611,
        },
        24,
        DECK_TOP,
        DECK_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 16,
            y: 690,
            width: 1100,
            height: 611,
        },
        24,
        3,
        DECK_EDGE,
    );

    canvas.rounded_paint(
        Rect {
            x: 40,
            y: 690,
            width: 1054,
            height: 130,
        },
        16,
        command_band,
    );

    // Speaker grille: a pale grey plate with seven staggered rows of holes.
    canvas.fill(
        Rect {
            x: 40,
            y: 725,
            width: 78,
            height: 98,
        },
        0x00D9_DBE4,
    );
    canvas.rounded(
        Rect {
            x: 108,
            y: 725,
            width: 307,
            height: 98,
        },
        16,
        0x00D1_D3DD,
    );
    for row in 0..7 {
        let y = 737 + row * 11;
        let shift = if row % 2 == 0 { 0 } else { -12 };
        for col in 0..9 {
            canvas.ellipse(190 + shift + col * 25, y, 4, 4, 0x0010_1822);
        }
        // The leftmost columns fade out into the deck.
        canvas.ellipse(140 + shift / 2, y, 3, 3, 0x0040_4250);
        canvas.ellipse(165 + shift / 2, y, 3, 3, 0x0048_4A52);
    }

    // Pale oval command keys and the MIC dot.
    for (index, (label, code)) in TOP_KEYS.iter().enumerate() {
        key(
            canvas,
            &mut keys,
            *code,
            [501, 585, 667, 749, 831, 947][index],
            770,
            62,
            62,
            -1,
            &TOP_KEY,
            label,
            18,
        );
    }
    canvas.ellipse(1067, 770, 5, 5, 0x0028_2A2E);
    kit::text(canvas, "MIC", 1080, 770, 12, INK);

    // Blue-grey underplate visible in the seams between key caps.
    canvas.rounded(
        Rect {
            x: 38,
            y: 845,
            width: 1054,
            height: 350,
        },
        14,
        0x00BE_D0E6,
    );
    // Dark seams between key columns, drawn under the caps so they only show
    // in the gaps and never cut through the wide space / Shift / 跳 出 / 输 入 keys.
    for x in [131, 218, 305, 392, 479, 566, 653, 740, 827, 914, 1001] {
        canvas.fill(
            Rect {
                x,
                y: 845,
                width: 3,
                height: 350,
            },
            0x002A_3A4C,
        );
    }

    // Digit row: MP3, 1..0, 发音.
    key(
        canvas,
        &mut keys,
        BbkKey::Download,
        88,
        883,
        84,
        68,
        12,
        &KEY_LIGHT,
        "MP3",
        16,
    );
    row_at(
        canvas,
        &mut keys,
        883,
        84,
        68,
        &KEY_LIGHT,
        &["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
        &kit::ROW_DIGITS,
        &TEN_COLS,
        24,
    );
    key(
        canvas,
        &mut keys,
        BbkKey::Spk,
        1043,
        883,
        84,
        68,
        12,
        &KEY_LIGHT,
        "发音",
        18,
    );

    // Q row: 明暗, Q..P, 音量.
    key(
        canvas,
        &mut keys,
        BbkKey::Modify,
        88,
        950,
        84,
        66,
        12,
        &KEY,
        "明暗",
        18,
    );
    row_at(
        canvas,
        &mut keys,
        950,
        84,
        66,
        &KEY,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        &TEN_COLS,
        28,
    );
    key(
        canvas,
        &mut keys,
        BbkKey::EcSj,
        1043,
        950,
        84,
        66,
        12,
        &KEY,
        "音量",
        18,
    );

    // A row: wide space, A..L and the up arrow.
    key(
        canvas,
        &mut keys,
        BbkKey::Space,
        131,
        1022,
        171,
        66,
        12,
        &KEY,
        "空格",
        20,
    );
    row_at(
        canvas,
        &mut keys,
        1022,
        84,
        66,
        &KEY,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        &NINE_COLS,
        28,
    );
    key(
        canvas,
        &mut keys,
        BbkKey::PgUp,
        1043,
        1022,
        84,
        66,
        12,
        &KEY,
        "",
        20,
    );
    canvas.triangle(1043, 1022, 13, (0, -1), 0x0046_5E96);

    // Z row: wide Shift, 字体, Z..M, an up-arrow key and a blue down-arrow key.
    // Seams measured at 44/218/304/391/478/565/653/740/826/914/1000.
    key(
        canvas,
        &mut keys,
        BbkKey::Zy,
        131,
        1089,
        171,
        67,
        12,
        &KEY,
        "Shift",
        20,
    );
    key(
        canvas,
        &mut keys,
        BbkKey::Font,
        261,
        1089,
        84,
        67,
        12,
        &KEY,
        "字体",
        18,
    );
    row_at(
        canvas,
        &mut keys,
        1089,
        84,
        67,
        &KEY,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        &SEVEN_COLS,
        28,
    );
    key(
        canvas,
        &mut keys,
        BbkKey::Up,
        957,
        1089,
        84,
        67,
        12,
        &KEY,
        "",
        20,
    );
    canvas.poly(
        &[
            (957, 1072),
            (971, 1092),
            (965, 1092),
            (965, 1106),
            (949, 1106),
            (949, 1092),
            (943, 1092),
        ],
        0x0012_2038,
    );
    key(
        canvas,
        &mut keys,
        BbkKey::PgDn,
        1043,
        1089,
        84,
        67,
        12,
        &KEY,
        "",
        20,
    );
    canvas.triangle(1043, 1089, 14, (0, 1), 0x0056_72B4);

    // Bottom function strip and the arrow pad. Measured key boundaries on the
    // reference are x = 44/131/217/304/393/566/828/914/1000/1086: four single
    // keys, a wide 跳 出 key, a wide 输 入 key, then the three arrow keys.
    for (label, code, x) in [
        ("目录", BbkKey::Insert, 87),
        ("删除", BbkKey::Del, 174),
        ("输入法", BbkKey::Input, 260),
        ("帮助", BbkKey::Help, 348),
    ] {
        key(
            canvas,
            &mut keys,
            code,
            x,
            1161,
            84,
            63,
            12,
            &BOTTOM_KEY,
            label,
            18,
        );
    }
    key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        480,
        1161,
        170,
        63,
        12,
        &BOTTOM_KEY,
        "跳 出",
        18,
    );
    key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        697,
        1161,
        258,
        63,
        12,
        &BOTTOM_KEY,
        "输 入",
        18,
    );
    for (code, x, direction) in [
        (BbkKey::Left, 871, (-1, 0)),
        (BbkKey::Down, 957, (0, 1)),
        (BbkKey::Right, 1043, (1, 0)),
    ] {
        key(
            canvas,
            &mut keys,
            code,
            x,
            1161,
            84,
            63,
            12,
            &BOTTOM_KEY,
            "",
            20,
        );
        canvas.triangle(x, 1161, 13, direction, 0x0024_3344);
    }

    // Dark seams between the keyboard rows, measured row by row.
    for (y, height, color) in [
        (917, 4, 0x001D_3346),
        (985, 5, 0x0016_2D3F),
        (1055, 4, 0x0007_1A2C),
        (1125, 4, 0x000F_2637),
        (1194, 4, 0x0034_4048),
    ] {
        canvas.fill(
            Rect {
                x: 40,
                y,
                width: 1054,
                height,
            },
            color,
        );
    }

    // Bottom latch: a silver-framed dark slot above a chrome tongue with a
    // red underside, both measured on the reference.
    canvas.rounded(
        Rect {
            x: 508,
            y: 1234,
            width: 108,
            height: 26,
        },
        7,
        0x00F4_F4F7,
    );
    canvas.rounded(
        Rect {
            x: 511,
            y: 1236,
            width: 102,
            height: 21,
        },
        5,
        0x0024_252A,
    );
    canvas.rounded(
        Rect {
            x: 540,
            y: 1238,
            width: 44,
            height: 12,
        },
        3,
        0x0064_666D,
    );
    // Chrome tongue protruding below the device edge, with a red underside.
    canvas.rounded(
        Rect {
            x: 468,
            y: 1290,
            width: 190,
            height: 11,
        },
        5,
        0x00C8_2028,
    );
    canvas.rounded_paint(
        Rect {
            x: 470,
            y: 1282,
            width: 186,
            height: 12,
        },
        4,
        |dy| {
            let v = 226 - (dy as i32) * 6;
            let v = v.clamp(0, 255) as u32;
            (v << 16) | (v << 8) | (v + 6)
        },
    );
    keys
}
