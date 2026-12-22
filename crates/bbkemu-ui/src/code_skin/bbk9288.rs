//! Code-drawn BBK 9288 shell.
//!
//! Coordinates are measured on res/9188.png (1091x1406): a silver clamshell
//! whose lid carries a ribbed frame around a green-grey panel, a chrome
//! barrel hinge, and a silver deck with a staggered speaker grille, a cream
//! number pad in a raised plate, silver letter keys with thick black bezels,
//! a command strip with a twin-legend pill and a diamond of round navigation
//! keys.

use bbkemu_core::input::BbkKey;

use super::kit;
use super::{add_key, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1096, 1411);
pub(super) const DEVICE: Rect = Rect {
    x: 1,
    y: 1,
    width: 1093,
    height: 1408,
};
pub(super) const GLASS: Rect = Rect {
    x: 168,
    y: 88,
    width: 756,
    height: 472,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00D3_D4D8;
const BODY_BOTTOM: u32 = 0x00CB_CCD0;
const BODY_EDGE: u32 = 0x008C_8E92;
const FRAME_SEAM: u32 = 0x004C_4D50;
/// Ribbed frame shading, one value per row from y = 46 down to 587.
const RIB_ROWS: [u8; 542] = [
    195, 103, 66, 125, 231, 237, 125, 133, 229, 238, 143, 119, 215, 251, 165, 129, 187, 244, 210,
    119, 155, 238, 228, 109, 160, 242, 243, 140, 137, 239, 220, 132, 128, 218, 245, 138, 118, 223,
    236, 137, 120, 219, 245, 148, 121, 216, 244, 151, 112, 205, 253, 154, 114, 213, 248, 155, 112,
    208, 246, 151, 119, 214, 240, 156, 115, 195, 247, 162, 116, 209, 242, 162, 117, 194, 250, 162,
    114, 208, 246, 164, 112, 190, 252, 168, 113, 204, 247, 163, 112, 193, 251, 166, 112, 204, 247,
    162, 112, 189, 253, 171, 101, 195, 251, 159, 105, 195, 253, 165, 106, 202, 248, 159, 109, 189,
    253, 171, 105, 196, 249, 162, 111, 196, 251, 172, 105, 189, 248, 165, 111, 186, 253, 186, 103,
    179, 250, 166, 101, 184, 253, 174, 102, 185, 252, 180, 108, 171, 253, 189, 97, 179, 252, 173,
    104, 178, 251, 173, 105, 188, 249, 178, 112, 165, 248, 190, 101, 174, 250, 187, 106, 166, 250,
    190, 102, 168, 250, 186, 110, 149, 245, 202, 101, 161, 248, 188, 108, 164, 248, 182, 107, 167,
    247, 180, 118, 153, 240, 212, 110, 150, 247, 188, 106, 155, 245, 201, 107, 157, 246, 192, 116,
    151, 240, 215, 112, 140, 240, 198, 113, 152, 245, 208, 111, 148, 243, 190, 119, 138, 230, 217,
    112, 139, 241, 205, 115, 148, 244, 200, 115, 146, 239, 205, 119, 135, 234, 220, 114, 129, 235,
    215, 115, 129, 232, 219, 111, 129, 236, 216, 121, 121, 224, 232, 113, 124, 235, 223, 117, 119,
    230, 228, 114, 125, 234, 221, 128, 120, 218, 235, 124, 115, 228, 223, 124, 116, 222, 227, 118,
    122, 232, 212, 127, 115, 206, 238, 130, 112, 224, 225, 130, 118, 219, 234, 129, 113, 223, 221,
    138, 117, 202, 244, 144, 106, 213, 231, 140, 109, 207, 242, 142, 105, 215, 228, 140, 111, 195,
    246, 147, 101, 211, 224, 142, 109, 197, 240, 141, 110, 215, 228, 145, 110, 183, 245, 159, 105,
    208, 231, 148, 107, 186, 241, 145, 107, 216, 222, 140, 115, 184, 247, 168, 103, 202, 238, 146,
    102, 190, 243, 144, 99, 206, 237, 154, 106, 174, 250, 165, 90, 192, 249, 150, 96, 194, 250,
    150, 96, 200, 241, 148, 101, 181, 249, 162, 97, 194, 247, 152, 98, 190, 252, 159, 97, 196, 246,
    160, 105, 177, 251, 174, 93, 180, 249, 165, 99, 179, 252, 174, 95, 177, 247, 171, 107, 157,
    244, 190, 92, 161, 246, 170, 98, 168, 248, 176, 96, 173, 244, 166, 107, 159, 243, 184, 92, 162,
    244, 174, 104, 166, 245, 174, 102, 172, 241, 171, 120, 153, 236, 199, 107, 155, 242, 181, 112,
    154, 239, 186, 105, 157, 242, 189, 115, 143, 236, 199, 108, 149, 239, 194, 115, 147, 238, 197,
    116, 150, 240, 185, 115, 142, 236, 208, 107, 143, 243, 198, 113, 147, 239, 205, 111, 152, 244,
    187, 118, 135, 233, 222, 105, 139, 244, 194, 98, 154, 244, 184, 95, 173, 246, 157, 139, 135,
    105, 222, 245, 199, 211, 134, 156, 226, 196, 139, 172, 230, 183, 131, 163, 204, 184, 132, 154,
    184, 188, 130, 186, 120, 191, 222, 210,
];
const BEZEL: u32 = 0x0010_1112;
const GLASS_TL: u32 = 0x0091_A09A;
const GLASS_BR: u32 = 0x0084_948E;
const BRAND_INK: u32 = 0x003A_3A3A;
const KEY_INK: u32 = 0x0012_1315;
const CAP_INK: u32 = 0x0000_0000;
const CAP1_INK: u32 = 0x0000_0000;

/// Q row letter key centres, vertical centres, widths and heights.
const Q_X: [i32; 10] = [98, 187, 278, 368, 459, 551, 641, 732, 823, 912];
const Q_Y: [i32; 10] = [945, 945, 945, 945, 945, 945, 946, 946, 946, 946];
const Q_W: [i32; 10] = [80, 80, 80, 81, 80, 81, 80, 80, 80, 80];
const Q_H: [i32; 10] = [68, 68, 68, 68, 68, 68, 68, 68, 68, 68];
const Q_LABELS: [&str; 10] = ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"];
/// Per-legend horizontal shift and stretch measured against the reference.
const Q_LEGEND: [(i32, i32, f32); 10] = [
    (0, 0, 0.98),
    (-2, 0, 0.90),
    (0, 0, 1.21),
    (1, 0, 1.03),
    (-3, 0, 0.92),
    (-4, -1, 1.0),
    (0, -4, 1.12),
    (0, -1, 2.0),
    (-3, -1, 1.0),
    (1, 0, 1.16),
];
const DEL_X: i32 = 1003;
const DEL_Y: i32 = 946;
const A_X: [i32; 9] = [138, 229, 320, 412, 505, 597, 688, 779, 871];
const A_Y: [i32; 9] = [1033, 1033, 1034, 1034, 1034, 1034, 1034, 1034, 1034];
const A_W: [i32; 9] = [82, 80, 81, 82, 81, 81, 80, 81, 80];
const A_H: [i32; 9] = [70, 70, 69, 69, 69, 69, 69, 69, 69];
const A_LABELS: [&str; 9] = ["A", "S", "D", "F", "G", "H", "J", "K", "L"];
const A_LEGEND: [(i32, i32, f32); 9] = [
    (-1, 3, 0.97),
    (-5, 2, 1.08),
    (2, 0, 1.11),
    (2, 0, 1.32),
    (-4, 1, 0.97),
    (-3, -4, 1.24),
    (0, -1, 1.16),
    (0, -3, 1.23),
    (-1, 0, 1.05),
];
const SPACE_X: i32 = 962;
const SHIFT_X: i32 = 92;
const SHIFT_Y: i32 = 1132;
const SHIFT_W: i32 = 84;
const SHIFT_H: i32 = 68;
const Z_X: [i32; 7] = [184, 277, 368, 461, 553, 645, 737];
const Z_Y: [i32; 7] = [1132, 1133, 1132, 1132, 1133, 1133, 1133];
const Z_W: [i32; 7] = [82, 82, 82, 81, 81, 81, 82];
const Z_H: [i32; 7] = [74, 75, 74, 74, 75, 74, 74];
const Z_LABELS: [&str; 7] = ["Z", "X", "C", "V", "B", "N", "M"];
const Z_LEGEND: [(i32, i32, f32); 7] = [
    (-2, 1, 1.15),
    (1, -3, 1.17),
    (1, -2, 1.0),
    (-5, -1, 1.0),
    (1, 0, 1.12),
    (-1, -4, 1.23),
    (1, -4, 1.19),
];
const UP_X: i32 = 858;
const DOWN_X: i32 = 1000;
const ARROW_Y: i32 = 1132;
const ARROW_H: i32 = 73;
const ARROW_UP_W: i32 = 90;
const ARROW_DOWN_W: i32 = 93;

/// Number pad: top-left corners of the ten keys.
const NUM_X: [i32; 5] = [464, 555, 644, 734, 824];
const NUM_Y: [i32; 2] = [768, 824];
const NUM_DIGITS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];

/// Printed caption rows between the letter rows: label, centre x, centre y
/// and horizontal stretch. The four scientific labels are mixed-size and are
/// drawn glyph by glyph in `draw_captions`.
const CAP2: [(&str, i32, i32, f32); 6] = [
    ("MC", 136, 981, 0.945),
    ("MR", 226, 981, 0.977),
    ("MS", 319, 981, 0.944),
    ("M+", 411, 981, 0.945),
    ("log", 861, 984, 0.98),
    ("ln", 952, 981, 1.014),
];
const CAP3: [(&str, i32, i32, f32, u8); 8] = [
    ("Caps", 90, 1071, 0.99, 20),
    ("sin", 184, 1070, 1.054, 20),
    ("cos", 275, 1072, 1.011, 20),
    ("tan", 366, 1071, 1.01, 20),
    ("lnv", 455, 1071, 1.011, 20),
    ("hyp", 545, 1072, 0.93, 21),
    ("1/X", 634, 1071, 1.047, 20),
    ("Ac", 726, 1071, 1.014, 20),
];

/// Bottom strip keys: label, code, left x, top y, width, label size, stretch
/// and label centre y.
type StripKey = (&'static str, BbkKey, i32, i32, i32, u8, f32, i32, i32, i32);
const STRIP: [StripKey; 5] = [
    (
        "目录",
        BbkKey::HomeMenu,
        49,
        1224,
        71,
        23,
        0.968,
        1248,
        1,
        2,
    ),
    ("", BbkKey::Dlg, 141, 1225, 71, 22, 1.0, 1248, 1, 2),
    ("发音", BbkKey::Spk, 233, 1225, 71, 23, 0.897, 1248, 1, 2),
    (
        "输入法",
        BbkKey::Input,
        325,
        1225,
        73,
        23,
        0.782,
        1248,
        1,
        1,
    ),
    ("帮助", BbkKey::Help, 419, 1225, 71, 23, 0.966, 1249, 1, 1),
];
const STRIP_DX: [i32; 5] = [-1, 0, 1, 0, 1];

/// Hinge barrel shading, y = 617..722, measured on the reference row profile.
const BARREL: [u8; 106] = [
    194, 197, 192, 206, 247, 220, 207, 151, 31, 6, 178, 248, 230, 209, 180, 153, 153, 141, 132,
    130, 128, 129, 129, 131, 134, 140, 143, 146, 152, 158, 166, 176, 183, 189, 201, 207, 217, 222,
    229, 234, 234, 240, 242, 246, 247, 248, 248, 248, 247, 246, 244, 243, 241, 236, 231, 227, 223,
    215, 209, 203, 196, 187, 182, 173, 173, 167, 159, 154, 147, 143, 137, 133, 128, 124, 120, 118,
    114, 111, 109, 106, 104, 101, 99, 97, 96, 94, 95, 93, 95, 95, 95, 98, 103, 110, 113, 113, 115,
    119, 124, 129, 133, 141, 150, 141, 120, 82,
];

/// Hinge end caps, y = 617..715.
const CAP: [u8; 99] = [
    180, 178, 162, 214, 221, 204, 195, 189, 176, 164, 161, 158, 162, 156, 149, 149, 155, 159, 162,
    175, 175, 166, 178, 193, 206, 206, 209, 219, 241, 237, 234, 240, 244, 249, 251, 250, 251, 251,
    251, 251, 248, 246, 244, 233, 228, 222, 210, 212, 204, 191, 192, 194, 187, 170, 160, 173, 175,
    155, 152, 144, 145, 144, 131, 130, 134, 131, 121, 116, 116, 109, 105, 110, 110, 102, 101, 106,
    106, 105, 105, 106, 112, 113, 114, 114, 115, 114, 114, 112, 111, 114, 109, 107, 108, 109, 126,
    128, 82, 48, 19,
];

/// Latch clip shading, y = 9..44.
const LATCH: [u8; 36] = [
    251, 228, 206, 207, 190, 187, 154, 92, 88, 88, 60, 51, 43, 37, 22, 8, 7, 5, 12, 27, 30, 30, 32,
    29, 19, 14, 10, 11, 12, 17, 18, 28, 36, 27, 2, 65,
];

/// Top recess shading, y = 16..27.
const TOP_GROOVE: [u8; 12] = [183, 200, 108, 156, 106, 106, 123, 146, 192, 225, 178, 230];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    draw_body(canvas);
    draw_lid(canvas);
    draw_gap(canvas);
    draw_hinge(canvas);
    draw_deck(canvas);
    draw_speaker(canvas);
    draw_numbers(canvas, &mut keys);
    draw_power(canvas, &mut keys);
    draw_captions(canvas);
    draw_letter_rows(canvas, &mut keys);
    draw_bottom(canvas, &mut keys);
    draw_wordmark(canvas);
    draw_recess(canvas);
    keys
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect {
        x: x.max(0) as usize,
        y: y.max(0) as usize,
        width: w.max(0) as usize,
        height: h.max(0) as usize,
    }
}

fn gray(v: i32) -> u32 {
    let v = v.clamp(0, 255) as u32;
    (v << 16) | (v << 8) | v
}

fn tinted(v: u32) -> u32 {
    let v = v.saturating_sub(2);
    (v << 16) | (v << 8) | (v + 2).min(255)
}

fn mix_f(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |shift: u32| {
        let x = ((a >> shift) & 0xFF) as f32;
        let y = ((b >> shift) & 0xFF) as f32;
        (x + (y - x) * t).round().clamp(0.0, 255.0) as u32
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

fn draw_body(canvas: &mut Canvas) {
    let body = rect(6, 2, 1079, 1395);
    canvas.rounded_paint(body, 22, |row| {
        let t = row as f32 / 1394.0;
        mix_f(BODY_TOP, BODY_BOTTOM, t)
    });
    canvas.rounded_ring(body, 22, 2, BODY_EDGE);
    // Bright rolled top edge and its shadow lines.
    canvas.fill(rect(28, 2, 1035, 1), gray(236));
    canvas.fill(rect(28, 4, 1035, 1), gray(173));
    canvas.fill(rect(28, 6, 1035, 1), gray(228));
    canvas.fill(rect(28, 8, 1035, 1), gray(246));
    canvas.fill(rect(28, 9, 1035, 10), gray(236));
    canvas.fill(rect(28, 34, 1035, 12), gray(230));
    // Recessed channel along the top edge.
    canvas.rounded_paint(rect(20, 20, 1047, 12), 6, |row| {
        gray(i32::from(TOP_GROOVE[row.min(11)]))
    });
}

fn draw_lid(canvas: &mut Canvas) {
    // Ribbed frame: horizontal ridges shaded from the measured row profile.
    let frame = rect(94, 46, 902, 542);
    canvas.rounded_paint(frame, 16, |row| {
        gray(i32::from(RIB_ROWS[(row + 18).min(541)]))
    });
    canvas.fill(rect(94, 54, 6, 528), gray(212));
    canvas.fill(rect(100, 54, 2, 528), FRAME_SEAM);
    canvas.fill(rect(994, 54, 2, 528), FRAME_SEAM);

    // Plain nameplate interrupts the ribs at the bottom centre.
    canvas.rounded_corners_paint(rect(438, 570, 216, 42), [10, 10, 0, 0], |row| {
        let v = if row < 4 { 213 - row as i32 * 5 } else { 194 };
        gray(v)
    });
    canvas.fill(rect(436, 570, 2, 40), 0x004E_5052);

    // Dark bezel recess and green-grey panel.
    canvas.rounded(rect(152, 78, 786, 492), 8, BEZEL);
    for y in 79..=564 {
        for x in 158..=930 {
            let tx = (x - 158) as f32 / 772.0;
            let ty = (y - 79) as f32 / 485.0;
            let base = mix_f(GLASS_TL, GLASS_BR, 0.45 * tx + 0.55 * ty);
            let shade = glass_shade(x, y);
            let color = if shade < 1.0 {
                mix_f(0x0000_0000, base, shade)
            } else {
                base
            };
            canvas.put(x, y, color);
        }
    }

    // Brand wordmark on the nameplate.
    canvas.text_centered_bold_stretched("步步高", 549, 598, 30, 0x0090_9194, 0.18, 1.38, 3, 3);
    canvas.text_centered_bold_stretched("步步高", 547, 596, 30, BRAND_INK, 0.18, 1.38, 3, 3);

    draw_latch(canvas);
}

fn glass_shade(x: i32, y: i32) -> f32 {
    const TOP: [f32; 8] = [0.12, 0.17, 0.23, 0.43, 0.59, 0.77, 0.90, 0.97];
    const LEFT: [f32; 4] = [0.68, 0.79, 0.90, 0.97];
    const RIGHT: [f32; 6] = [0.93, 0.85, 0.74, 0.56, 0.25, 0.08];
    let mut s = 1.0f32;
    if y < 87 {
        s = s.min(TOP[(y - 79).clamp(0, 7) as usize]);
    }
    if x < 162 {
        s = s.min(LEFT[(x - 158).clamp(0, 3) as usize]);
    }
    if x > 924 {
        s = s.min(RIGHT[(x - 925).clamp(0, 5) as usize]);
    }
    s
}

fn draw_latch(canvas: &mut Canvas) {
    // Dark rounded clip body; the face covers it except for the outline.
    canvas.rounded(rect(506, 7, 79, 39), 7, 0x001C_1D1F);
    // Face: two grey top bevel rows, then the measured vertical shading.
    canvas.rounded_corners_paint(rect(507, 7, 77, 38), [5, 5, 4, 4], |row| {
        let v = match row {
            0 => 160,
            1 => 180,
            _ => i32::from(LATCH[(row - 2).min(35)]),
        };
        gray(v)
    });
    // Bright lower corners, lip and soft shadow.
    canvas.fill(rect(507, 44, 2, 1), gray(240));
    canvas.fill(rect(581, 44, 2, 1), gray(222));
    canvas.fill(rect(506, 45, 2, 1), gray(203));
    canvas.fill(rect(508, 45, 73, 1), gray(233));
    canvas.fill(rect(581, 45, 2, 1), gray(203));
    canvas.fill(rect(508, 46, 73, 1), gray(192));
}

fn draw_gap(canvas: &mut Canvas) {
    canvas.fill(rect(6, 712, 1078, 12), 0x0082_8284);
}

fn draw_hinge(canvas: &mut Canvas) {
    // Barrel across the middle, drawn row by row from its measured profile.
    for (index, value) in BARREL.iter().enumerate() {
        let y = 617 + index as i32;
        let level = (u32::from(*value) + 2).min(255);
        canvas.fill(rect(84, y, 922, 1), tinted(level));
    }
    // End caps.
    for (x, width) in [(3, 82), (1005, 82)] {
        canvas.rounded_paint(rect(x, 617, width, 99), 22, |row| {
            tinted((u32::from(CAP[row.min(98)]) + 2).min(255))
        });
    }
    // Seams between caps and barrel.
    canvas.fill(rect(84, 620, 2, 98), 0x0032_3234);
    canvas.fill(rect(1005, 620, 2, 98), 0x0032_3234);
}

fn draw_deck(canvas: &mut Canvas) {
    let deck = rect(6, 722, 1078, 675);
    canvas.rounded_paint(deck, 16, |row| {
        let t = row as f32 / 674.0;
        if t < 0.3 {
            mix_f(0x00D1_D2D6, 0x00CB_CCD0, t / 0.3)
        } else {
            mix_f(0x00CB_CCD0, 0x00C4_C5C9, (t - 0.3) / 0.7)
        }
    });
    canvas.rounded_ring(deck, 16, 2, 0x0088_8A8E);
    // Rolled top edge catching the light.
    canvas.fill(rect(12, 722, 1066, 1), 0x00D8_D9DB);
    canvas.fill(rect(12, 723, 1066, 1), 0x00F0_F1F3);
    canvas.fill(rect(12, 724, 1066, 1), 0x00F4_F4F6);
    canvas.fill(rect(12, 725, 1066, 1), 0x00D2_D3D5);
    // Bottom lip: shaded darker toward the right, cut by a stepped lower edge.
    for x in 10..=1076 {
        let f = ((x - 100) as f32 / 900.0).clamp(0.0, 1.0);
        canvas.put(x, 1391, gray((204.0 + (122.0 - 204.0) * f) as i32));
        canvas.put(x, 1392, gray((204.0 + (74.0 - 204.0) * f) as i32));
        canvas.put(x, 1393, gray(110));
        canvas.put(x, 1394, gray(112));
        canvas.put(x, 1395, gray(116));
        canvas.put(x, 1396, gray(114));
        let edge = if x <= 420 {
            1397.1 - 0.0023 * (x as f32 - 100.0).max(0.0)
        } else if x >= 680 {
            1395.1
        } else {
            1396.2 - 0.0042 * (x as f32 - 420.0)
        };
        let y = edge.floor() as i32;
        let frac = edge - y as f32;
        let v = (114.0 + (241.0 - 114.0) * (1.0 - frac)).round() as i32;
        canvas.put(x, y, gray(v));
        for yy in y + 1..=1401 {
            canvas.put(x, yy, 0x00EF_F1F4);
        }
    }
    // Protruding bottom tab.
    canvas.rounded_corners_paint(rect(428, 1396, 232, 8), [0, 0, 26, 26], |row| {
        gray([120, 140, 158, 174, 186, 198, 210, 222][row.min(7)])
    });
    // Inset panel seam framing the whole lower deck.
    canvas.rounded_ring(rect(18, 866, 1054, 527), 15, 1, 0x00E4_E4E6);
    canvas.rounded_ring(rect(19, 867, 1052, 524), 14, 2, 0x0036_3739);
    // Groove across the deck above the letter rows, sagging gently to the right.
    for x in 30..=1058 {
        let u = x as f32 - 544.0;
        let y = (885.0 + 0.00266 * u + 1.9e-6 * u * u).round() as i32;
        canvas.put(x, y, 0x003B_3B3D);
        canvas.put(x, y + 1, 0x003E_3E40);
        canvas.put(x, y + 2, 0x0057_5759);
        canvas.put(x, y + 4, 0x00F2_F2F4);
    }
}

fn draw_speaker(canvas: &mut Canvas) {
    // Measured on the reference: an oval array of 85 holes, 10 px across,
    // on 24 px column and 11 px row centres. Rim holes catch the light,
    // interior holes stay black.
    const HOLES: [(i32, i32, i32); 11] = [
        (751, 239, 6),
        (762, 227, 7),
        (773, 214, 8),
        (784, 203, 9),
        (796, 214, 8),
        (807, 202, 9),
        (818, 214, 8),
        (829, 202, 9),
        (840, 213, 8),
        (852, 226, 7),
        (862, 237, 6),
    ];
    for (y, first_x, count) in HOLES.iter() {
        for col in -2..*count + 2 {
            let x = *first_x + col * 24;
            if !(172..=422).contains(&x) {
                continue;
            }
            if (0..*count).contains(&col) {
                canvas.ellipse(x, *y, 7, 7, 0x00F0_F1F3);
                canvas.ellipse(x, *y, 6, 6, 0x008C_8D8F);
                canvas.ellipse(x, *y, 5, 5, 0x000A_0B0C);
            } else {
                canvas.ellipse(x, *y, 6, 6, 0x0060_6163);
                canvas.ellipse(x, *y, 4, 4, 0x00CE_CFD1);
            }
        }
    }
}

fn draw_numbers(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    // Raised plate holding the ten cream keys.
    canvas.rounded(rect(441, 749, 468, 127), 24, 0x00DE_DFE1);
    canvas.rounded(rect(444, 752, 462, 125), 18, 0x0051_5254);
    canvas.rounded(rect(448, 756, 455, 118), 16, 0x00DF_E0E2);
    canvas.rounded_paint(rect(451, 758, 451, 114), 16, |row| {
        let t = row as f32 / 107.0;
        if t < 0.1 {
            mix_f(0x00DA_DBDD, 0x00D6_D7D9, t / 0.1)
        } else {
            mix_f(0x00D6_D7D9, 0x00D4_D5D7, (t - 0.1) / 0.9)
        }
    });
    // Lower plate lip: dark seam with a bright catchlight beneath it.
    for x in 460..=889 {
        canvas.fill(rect(x, 873, 1, 2), 0x0060_6163);
    }
    canvas.fill(rect(458, 875, 433, 1), 0x00C8_C9CB);
    canvas.fill(rect(458, 876, 433, 1), 0x00F2_F3F5);
    for (index, digit) in NUM_DIGITS.iter().enumerate() {
        let (row, col) = (index / 5, index % 5);
        let x = NUM_X[col];
        let y = NUM_Y[row];
        number_cap(canvas, x, y);
        canvas.text_centered_bold(digit, x + 13, y + 19, 30, 0x0020_2125, 2, 1);
        number_symbol(canvas, index, x, y);
        add_key(keys, kit::ROW_DIGITS[index], x + 31, y + 20, 63, 41);
    }
}

/// White secondary legend on the dark half of each number key.
fn number_symbol(canvas: &mut Canvas, index: usize, x: i32, y: i32) {
    let x = x - 3;
    const INK: u32 = 0x00F0_F0F2;
    match index {
        0 => stroke(
            canvas,
            (x + 48) as f32,
            (y + 22) as f32,
            (x + 47) as f32,
            (y + 28) as f32,
            1.4,
            INK,
        ),
        1 => canvas.fill(rect(x + 45, y + 23, 4, 3), INK),
        2 => canvas.fill(rect(x + 46, y + 13, 2, 5), INK),
        3 => {
            canvas.fill(rect(x + 46, y + 11, 3, 11), INK);
            canvas.fill(rect(x + 46, y + 24, 3, 4), INK);
        }
        4 => canvas.text_centered_bold("@", x + 46, y + 20, 21, INK, 1, 1),
        5 => canvas.fill(rect(x + 42, y + 19, 11, 3), INK),
        6 => canvas.text_centered_bold("?", x + 47, y + 21, 24, INK, 1, 1),
        7 => {
            stroke(
                canvas,
                (x + 46) as f32,
                (y + 14) as f32,
                (x + 46) as f32,
                (y + 25) as f32,
                0.9,
                INK,
            );
            stroke(
                canvas,
                (x + 42) as f32,
                (y + 16) as f32,
                (x + 51) as f32,
                (y + 23) as f32,
                0.9,
                INK,
            );
            stroke(
                canvas,
                (x + 51) as f32,
                (y + 16) as f32,
                (x + 42) as f32,
                (y + 23) as f32,
                0.9,
                INK,
            );
        }
        8 => canvas.text_centered_bold("(", x + 47, y + 20, 22, INK, 1, 1),
        _ => canvas.text_centered_bold(")", x + 48, y + 20, 22, INK, 1, 1),
    }
}

fn number_cap(canvas: &mut Canvas, x: i32, y: i32) {
    canvas.rounded(rect(x - 3, y - 3, 69, 46), 13, 0x00DE_DFE1);
    canvas.rounded(rect(x, y, 63, 40), 8, 0x0022_2325);
    canvas.rounded(rect(x + 4, y + 4, 47, 32), 5, 0x00EC_EDEF);
    canvas.rounded_paint(rect(x + 6, y + 6, 43, 28), 7, |_row| 0x00E6_E7EA);
    canvas.rounded_corners_paint(rect(x + 27, y + 3, 33, 34), [10, 3, 3, 10], |_row| {
        0x0022_2326
    });
}

fn draw_power(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (cx, cy) = (967, 840);
    canvas.ellipse(cx, cy, 38, 39, 0x00D8_D9DB);
    canvas.ellipse(cx, cy, 36, 35, 0x0048_494B);
    canvas.ellipse(cx, cy, 33, 32, 0x00D4_D5D7);
    canvas.ellipse(cx, cy, 23, 22, 0x008C_5A66);
    canvas.ellipse_paint(cx, cy, 21, 20, |_dx, dy| {
        let t = (dy as f32 + 20.0) / 40.0;
        mix_f(0x00CF_95A4, 0x00B67C8B, t)
    });
    let icon = 0x0020_0E12;
    canvas.ellipse_arc(cx, cy + 1, 14, 14, 3, 304.0, 360.0, icon);
    canvas.ellipse_arc(cx, cy + 1, 14, 14, 3, 0.0, 239.0, icon);
    canvas.rounded(rect(cx - 1, cy - 16, 3, 18), 1, icon);
    add_key(keys, BbkKey::OnOff, cx, cy, 72, 70);
}

fn draw_captions(canvas: &mut Canvas) {
    // Printed symbol row above the Q row, drawn stroke by stroke from the
    // measured reference glyphs.
    // These symbols are the second function of the Q row just below them, so
    // they sit close to the Q keycaps (reference ink at y = 891..903).
    const Y0: i32 = 30;
    const YF: f32 = 30.0;
    // π
    canvas.fill(rect(88, 860 + Y0, 17, 3), CAP1_INK);
    canvas.fill(rect(92, 864 + Y0, 3, 8), CAP1_INK);
    canvas.fill(rect(91, 872 + Y0, 3, 2), CAP1_INK);
    canvas.fill(rect(90, 873 + Y0, 2, 2), CAP1_INK);
    canvas.fill(rect(98, 864 + Y0, 3, 7), CAP1_INK);
    canvas.fill(rect(98, 871 + Y0, 2, 4), CAP1_INK);
    canvas.fill(rect(100, 872 + Y0, 3, 2), CAP1_INK);
    canvas.fill(rect(100, 873 + Y0, 4, 1), CAP1_INK);
    // Double-headed arrow.
    canvas.fill(rect(175, 867 + Y0, 22, 2), CAP1_INK);
    stroke(canvas, 173.5, 868.5 + YF, 180.0, 863.5 + YF, 1.9, CAP1_INK);
    stroke(canvas, 173.5, 868.5 + YF, 180.0, 873.5 + YF, 1.9, CAP1_INK);
    stroke(canvas, 200.5, 868.5 + YF, 194.0, 863.5 + YF, 1.9, CAP1_INK);
    stroke(canvas, 200.5, 868.5 + YF, 194.0, 873.5 + YF, 1.9, CAP1_INK);
    // Degree: hollow circle at (273, 897), radius 5.
    canvas.ellipse_ring(273, 897, 5, 5, 2, CAP1_INK);
    // x!
    stroke(canvas, 359.0, 864.5 + YF, 368.0, 874.5 + YF, 1.8, CAP1_INK);
    stroke(canvas, 368.0, 864.5 + YF, 359.0, 874.5 + YF, 1.8, CAP1_INK);
    canvas.fill(rect(372, 860 + Y0, 3, 12), CAP1_INK);
    canvas.fill(rect(372, 873 + Y0, 3, 3), CAP1_INK);
    // +/-
    canvas.fill(rect(442, 867 + Y0, 13, 3), CAP1_INK);
    canvas.fill(rect(448, 861 + Y0, 3, 14), CAP1_INK);
    stroke(canvas, 462.0, 861.0 + YF, 457.0, 875.0 + YF, 1.9, CAP1_INK);
    canvas.fill(rect(464, 868 + Y0, 8, 2), CAP1_INK);
    // Middle dot.
    canvas.ellipse(547, 868 + Y0, 2, 2, CAP1_INK);
    // Plus.
    canvas.fill(rect(629, 867 + Y0, 15, 3), CAP1_INK);
    canvas.fill(rect(636, 861 + Y0, 3, 16), CAP1_INK);
    // Minus.
    canvas.fill(rect(717, 868 + Y0, 18, 2), CAP1_INK);
    // Times.
    stroke(canvas, 811.0, 863.0 + YF, 822.0, 875.0 + YF, 1.9, CAP1_INK);
    stroke(canvas, 822.0, 863.0 + YF, 811.0, 875.0 + YF, 1.9, CAP1_INK);
    // Divide.
    canvas.fill(rect(899, 868 + Y0, 17, 2), CAP1_INK);
    canvas.ellipse(906, 864 + Y0, 2, 2, CAP1_INK);
    canvas.ellipse(906, 874 + Y0, 2, 2, CAP1_INK);

    // CAP2 / CAP3 are the second functions of the A / Z rows below them, so
    // they sit close to those keycaps (reference ink at y = 980..992 and 1078..1088).
    for (text, x, cy, stretch) in CAP2 {
        canvas.text_centered_bold_stretched(text, x, cy + 6, 22, CAP_INK, 0.0, stretch, 1, 1);
    }
    // Mixed-size scientific captions: x√x, xʸ, 10ˣ and eˣ.
    canvas.text_centered_bold_stretched("x", 492, 987, 14, CAP_INK, 0.0, 0.85, 1, 1);
    canvas.text_centered_bold_stretched("√", 500, 987, 14, CAP_INK, 0.0, 1.0, 1, 1);
    canvas.text_centered_bold_stretched("x", 509, 989, 16, CAP_INK, 0.0, 1.0, 1, 1);
    canvas.text_centered_bold_stretched("x", 588, 988, 19, CAP_INK, 0.0, 1.0, 1, 1);
    canvas.text_centered_bold_stretched("ʸ", 598, 987, 15, CAP_INK, 0.0, 1.05, 1, 1);
    canvas.text_centered_bold_stretched("10", 674, 988, 22, CAP_INK, 0.0, 0.94, 1, 1);
    canvas.text_centered_bold_stretched("ˣ", 690, 984, 14, CAP_INK, 0.0, 1.2, 1, 1);
    canvas.text_centered_bold_stretched("e", 765, 989, 22, CAP_INK, 0.0, 0.98, 1, 1);
    canvas.text_centered_bold_stretched("ˣ", 776, 984, 14, CAP_INK, 0.0, 1.3, 1, 1);
    for (text, x, cy, stretch, size) in CAP3 {
        canvas.text_centered_bold_stretched(text, x, cy + 12, size, CAP_INK, 0.0, stretch, 2, 1);
    }
    // Microphone legend and its pinhole.
    canvas.text_centered_bold_stretched("MIC", 1042, 1012, 14, 0x0000_0000, 0.0, 1.04, 2, 1);
    canvas.ellipse(1042, 1026, 6, 6, 0x001C_1D1F);
}

fn draw_letter_rows(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (index, code) in kit::ROW_QWERTY.iter().enumerate() {
        letter_cap(canvas, Q_X[index], Q_Y[index], Q_W[index], Q_H[index]);
        let (dx, dy, stretch) = Q_LEGEND[index];
        letter_legend(
            canvas,
            Q_LABELS[index],
            Q_X[index] + dx,
            945 + dy,
            0.3,
            stretch,
        );
        add_key(keys, *code, Q_X[index], Q_Y[index], Q_W[index], Q_H[index]);
    }
    letter_cap(canvas, DEL_X, DEL_Y, 83, 62);
    canvas.text_centered_bold_stretched("删除", DEL_X, DEL_Y, 21, 0x00F2_F2F4, 0.0, 0.93, 2, 1);
    add_key(keys, BbkKey::Del, DEL_X, DEL_Y, 83, 62);

    for (index, code) in kit::ROW_ASDF.iter().enumerate() {
        letter_cap(canvas, A_X[index], A_Y[index], A_W[index], A_H[index]);
        let (dx, dy, stretch) = A_LEGEND[index];
        letter_legend(
            canvas,
            A_LABELS[index],
            A_X[index] + dx,
            1033 + dy,
            0.3,
            stretch,
        );
        add_key(keys, *code, A_X[index], A_Y[index], A_W[index], A_H[index]);
    }
    letter_cap(canvas, SPACE_X, 1036, 83, 63);
    canvas.text_centered_bold_stretched(
        "空格",
        SPACE_X + 1,
        1017,
        22,
        0x00F2_F2F4,
        0.0,
        0.89,
        2,
        1,
    );
    add_key(keys, BbkKey::Space, SPACE_X, 1038, 83, 63);

    letter_cap(canvas, SHIFT_X, SHIFT_Y, SHIFT_W, SHIFT_H);
    canvas.text_centered_bold_stretched(
        "Shift",
        SHIFT_X - 1,
        SHIFT_Y,
        26,
        0x00F2_F2F4,
        0.20,
        0.88,
        2,
        1,
    );
    add_key(keys, BbkKey::Modify, SHIFT_X, SHIFT_Y, SHIFT_W, SHIFT_H);
    for (index, code) in kit::ROW_ZXCV.iter().enumerate() {
        letter_cap(canvas, Z_X[index], Z_Y[index], Z_W[index], Z_H[index]);
        let (dx, dy, stretch) = Z_LEGEND[index];
        letter_legend(
            canvas,
            Z_LABELS[index],
            Z_X[index] + dx,
            1132 + dy,
            0.3,
            stretch,
        );
        add_key(keys, *code, Z_X[index], Z_Y[index], Z_W[index], Z_H[index]);
    }
    letter_cap(canvas, UP_X, ARROW_Y, ARROW_UP_W, ARROW_H);
    stroke(canvas, 859.0, 1100.0, 841.0, 1120.0, 3.2, 0x00F2_F2F4);
    stroke(canvas, 859.0, 1100.0, 877.0, 1120.0, 3.2, 0x00F2_F2F4);
    add_key(keys, BbkKey::Up, UP_X, ARROW_Y, ARROW_UP_W, ARROW_H);
    letter_cap(canvas, DOWN_X, 1132, ARROW_DOWN_W, 67);
    stroke(canvas, 1000.0, 1141.0, 982.0, 1120.0, 3.2, 0x00F2_F2F4);
    stroke(canvas, 1000.0, 1141.0, 1018.0, 1120.0, 3.2, 0x00F2_F2F4);
    add_key(keys, BbkKey::Down, DOWN_X, 1132, ARROW_DOWN_W, 67);
}

/// Thick round-capped line segment, used for the caret arrows and symbols.
fn stroke(canvas: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, radius: f32, color: u32) {
    let reach = radius.ceil() as i32 + 1;
    let (dx, dy) = (x1 - x0, y1 - y0);
    let len2 = (dx * dx + dy * dy).max(1.0);
    let min_x = x0.min(x1).floor() as i32 - reach;
    let max_x = x0.max(x1).ceil() as i32 + reach;
    let min_y = y0.min(y1).floor() as i32 - reach;
    let max_y = y0.max(y1).ceil() as i32 + reach;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let t = (((x as f32 - x0) * dx + (y as f32 - y0) * dy) / len2).clamp(0.0, 1.0);
            let px = x0 + t * dx - x as f32;
            let py = y0 + t * dy - y as f32;
            if px * px + py * py <= radius * radius {
                canvas.put(x, y, color);
            }
        }
    }
}

/// One letter key: bright halo, dark bezel with a grey ridge, dark inner ring,
/// bright bevel and a silver face.
fn letter_cap(canvas: &mut Canvas, cx: i32, cy: i32, w: i32, h: i32) {
    let x = cx - w / 2;
    let y = cy - h / 2;
    canvas.rounded(rect(x - 1, y - 1, w + 2, h + 2), 17, 0x00CB_CBCD);
    canvas.rounded(rect(x, y, w, h), 18, 0x003E_3F42);
    canvas.rounded(rect(x + 2, y + 2, w - 4, h - 4), 16, 0x0048_494C);
    canvas.rounded(rect(x + 5, y + 5, w - 10, h - 10), 13, 0x002E_2F32);
    canvas.rounded_paint(rect(x + 7, y + 7, w - 14, h - 14), 11, |row| {
        let t = row as f32 / (h - 14).max(1) as f32;
        mix_f(0x0022_2326, 0x001F_2023, t)
    });
}

fn letter_legend(canvas: &mut Canvas, label: &str, cx: i32, cy: i32, shear: f32, stretch: f32) {
    // Printed legends are solid white italics on the dark key face.
    canvas.text_centered_bold_stretched(label, cx, cy + 1, 44, 0x00F2_F2F4, shear, stretch, 3, 3);
}

fn draw_bottom(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (index, (label, code, x, y, w, size, stretch, label_y, weight_y, weight_x)) in
        STRIP.iter().enumerate()
    {
        strip_cap(canvas, *x, *y + 3, *w, 54);
        let cx = *x + *w / 2;
        if label.is_empty() {
            // Four-bar menu glyph.
            for (dy, dx, bw, bh) in [
                (1241, 165, 22, 4),
                (1248, 164, 24, 3),
                (1253, 166, 19, 3),
                (1258, 164, 24, 4),
            ] {
                canvas.rounded(rect(dx, dy, bw, bh), 1, KEY_INK);
            }
        } else {
            canvas.text_centered_bold_stretched(
                label,
                cx + STRIP_DX[index],
                *label_y + 3,
                *size,
                KEY_INK,
                0.0,
                *stretch,
                *weight_x,
                *weight_y,
            );
        }
        add_key(keys, *code, cx, *y + 30, *w, 54);
    }
    // Twin-legend pill.
    canvas.rounded(rect(520, 1217, 247, 85), 45, 0x00DC_DDDF);
    canvas.rounded(rect(523, 1219, 241, 81), 41, 0x0058_595C);
    canvas.rounded(rect(527, 1222, 233, 75), 40, 0x00C2_C3C6);
    canvas.rounded(rect(528, 1223, 227, 73), 38, 0x00A4_A5A8);
    canvas.rounded_paint(rect(530, 1225, 227, 68), 34, |row| {
        let v = match row {
            0 => 220.0,
            1 => 200.0,
            2 => 160.0,
            3 => 235.0,
            4..=8 => 250.0 - (row as f32 - 4.0) * 2.0,
            9..=35 => 238.0 - (row as f32 - 9.0) * 2.4,
            36..=60 => 172.0 - (row as f32 - 36.0) * 1.2,
            61..=64 => 150.0 + (row as f32 - 61.0) * 12.0,
            65 => 204.0,
            66 => 232.0,
            _ => 246.0,
        };
        gray(v as i32)
    });
    for (glyph, cx, cy, size, stretch) in [
        ("跳", 560, 1261, 25, 0.846),
        ("出", 579, 1261, 26, 0.86),
        ("输", 680, 1261, 24, 0.87),
        ("入", 718, 1261, 25, 0.92),
    ] {
        canvas.text_centered_bold_stretched(glyph, cx, cy, size, KEY_INK, 0.0, stretch, 2, 1);
    }
    add_key(keys, BbkKey::Exit, 561, 1261, 124, 88);
    add_key(keys, BbkKey::Enter, 699, 1261, 124, 88);

    // Round navigation diamond.
    for (code, cx, cy) in [
        (BbkKey::Up, 919, 1209),
        (BbkKey::Left, 836, 1264),
        (BbkKey::Right, 1003, 1264),
        (BbkKey::Down, 919, 1309),
    ] {
        nav_cap(canvas, cx, cy);
        add_key(keys, code, cx, cy, 72, 72);
    }
    canvas.poly(&[(907, 1218), (928, 1218), (917, 1199)], KEY_INK);
    canvas.poly(&[(844, 1254), (844, 1274), (828, 1264)], KEY_INK);
    canvas.poly(&[(1010, 1254), (1010, 1274), (1030, 1264)], KEY_INK);
    canvas.poly(&[(906, 1304), (928, 1304), (917, 1321)], KEY_INK);
}

fn strip_cap(canvas: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    canvas.rounded(rect(x - 2, y - 2, w + 4, h + 4), 9, 0x00D8_D9DC);
    canvas.rounded(rect(x, y, w, h), 7, 0x007C_7D80);
    canvas.rounded_vgrad(
        rect(x + 4, y + 4, w - 8, h - 8),
        4,
        0x00B4_B5B8,
        0x00B7_B8BB,
    );
}

fn nav_cap(canvas: &mut Canvas, cx: i32, cy: i32) {
    canvas.ellipse(cx, cy, 39, 39, 0x00EC_ECEE);
    canvas.ellipse(cx, cy, 37, 37, 0x0058_595B);
    canvas.ellipse(cx, cy, 34, 34, 0x00C7_C7C9);
    canvas.ellipse_paint(cx, cy, 32, 32, |_dx, dy| {
        let t = (dy as f32 + 32.0) / 64.0;
        mix_f(0x00C3_C3C5, 0x00B1_B1B3, t)
    });
}

fn draw_wordmark(canvas: &mut Canvas) {
    let ink = 0x0024_2528;
    canvas.text_centered_bold_stretched("外语通", 129, 1334, 30, ink, 0.25, 0.984, 3, 1);
    canvas.fill(rect(181, 1349, 55, 2), ink);
    canvas.text_centered_bold_stretched("9288", 206, 1332, 22, ink, 0.25, 0.81, 3, 1);
}

fn draw_recess(canvas: &mut Canvas) {
    // Seam across the bottom of the deck, curving up and over the latch recess.
    const SEAM: [(i32, i32); 16] = [
        (438, 1388),
        (442, 1387),
        (450, 1384),
        (458, 1378),
        (466, 1370),
        (474, 1362),
        (482, 1356),
        (490, 1354),
        (600, 1354),
        (604, 1355),
        (612, 1360),
        (620, 1368),
        (628, 1376),
        (636, 1383),
        (644, 1386),
        (652, 1388),
    ];
    for x in 10..=1076 {
        let y = if !(SEAM[0].0..=SEAM[15].0).contains(&x) {
            1388
        } else {
            let mut value = 1388;
            for pair in SEAM.windows(2) {
                let (x0, y0) = pair[0];
                let (x1, y1) = pair[1];
                if (x0..=x1).contains(&x) {
                    let t = (x - x0) as f32 / (x1 - x0).max(1) as f32;
                    value = (y0 as f32 + (y1 - y0) as f32 * t).round() as i32;
                    break;
                }
            }
            value
        };
        canvas.put(x, y, 0x0082_8284);
        canvas.put(x, y + 1, 0x008E_8E90);
        canvas.put(x, y + 2, 0x00B6_B6B8);
        canvas.put(x, y + 3, 0x00F4_F4F6);
        canvas.put(x, y + 4, 0x00EA_EAEC);
        canvas.put(x, y + 5, 0x00C4_C4C6);
    }
    // Recessed latch loop: grey rim, black loop, shadowed opening and silver tongue.
    canvas.rounded(rect(488, 1369, 112, 27), 9, 0x0088_888A);
    canvas.rounded(rect(490, 1370, 108, 25), 8, 0x0016_1618);
    for x in 492..=595 {
        let ridge = 1385.0 - 3.0 * ((x as f32 - 543.0) / 50.0).powi(2);
        let r = ridge.round() as i32;
        for y in 1371..=1394 {
            let dx = ((x as f32 - 543.5).abs() - 46.0).max(0.0);
            let dy = ((y as f32 - 1382.5).abs() - 6.0).max(0.0);
            if dx * dx + dy * dy > 36.0 {
                continue;
            }
            let color = if x <= 495 || x >= 593 {
                if y >= 1393 {
                    if y == 1393 {
                        0x0008_0809
                    } else {
                        0x0042_4244
                    }
                } else if x == 492 || x == 594 {
                    0x0056_5658
                } else {
                    0x002E_2E30
                }
            } else if y <= 1374 {
                0x0016_1618
            } else if y == r - 1 {
                0x0064_6466
            } else if y == r {
                0x0084_8486
            } else if y < r - 1 {
                gray((20 + (y - 1375) * 8).min(60))
            } else if y <= 1389 {
                0x0028_282A
            } else if y == 1390 {
                0x0038_383A
            } else if y == 1391 {
                0x0048_484A
            } else if y == 1392 {
                0x0030_3032
            } else if y == 1393 {
                0x0006_0607
            } else {
                0x003E_3E40
            };
            canvas.put(x, y, color);
        }
    }
    // Bright lip under the loop.
    for x in 491..=598 {
        canvas.put(x, 1395, 0x0098_989A);
        canvas.put(x, 1396, 0x00DE_DEE0);
        canvas.put(x, 1397, 0x00E8_E8EA);
    }
}
