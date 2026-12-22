//! Code-drawn BBK 6980 shell.
//!
//! Coordinates are measured on res/6980.png (1086x1448): a silver clamshell
//! with a wide dark panel (glass plus a printed 1..10 strip), four white side
//! capsules, a domed power key, a segmented chrome hinge and a silver deck
//! holding a speaker grille, embossed wordmarks, round number keys, three
//! light key rows with printed math captions and a teal command row.

use bbkemu_core::input::BbkKey;

use super::{add_key, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1086, 1448);
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 0,
    width: 1086,
    height: 1448,
};
pub(super) const GLASS: Rect = Rect {
    x: 95,
    y: 103,
    width: 766,
    height: 368,
};
pub(super) const COLOUR: bool = false;

const GLASS_FRAME: u32 = 0x000A_0A0C;
const GLASS_BASE: u32 = 0x005C_6459;
const GLASS_SHADE: u32 = 0x001E_221E;
const STRIP_TOP: u32 = 0x0064_6369;
const STRIP_BOTTOM: u32 = 0x0056_555B;
const STRIP_DIGIT: u32 = 0x00E0_E0E2;
const INK: u32 = 0x0018_181C;
const WHITE_INK: u32 = 0x00F2_F2F4;
const KEY_RIM: u32 = 0x0016_1618;
const KEY_TOP: u32 = 0x00C5_C5C7;
const KEY_BOTTOM: u32 = 0x00D3_D3D5;
const TEAL_TOP: u32 = 0x000A_6875;
const TEAL_BOTTOM: u32 = 0x0000_5A66;
const DECK_LOWER: u32 = 0x00CE_CED0;
const DECK_TOP_LEFT: u32 = 0x00C3_C2C4;
const DECK_TOP_RIGHT: u32 = 0x00A2_A2A5;
const EMBOSS_LIGHT: u32 = 0x00F4_F4F6;
const EMBOSS_SHADE: u32 = 0x0080_8088;
const LOGO_BLUE: u32 = 0x00A8_C2F4;
const LOGO_PINK: u32 = 0x00EE_A6DA;
const LOGO_YELLOW: u32 = 0x00EE_F064;
const TEXT_YELLOW: u32 = 0x00E6_DE88;
const TEXT_MINT: u32 = 0x00C0_E8D4;
const URL_INK: u32 = 0x0022_295F;

const CAPSULES: [(&str, BbkKey); 4] = [
    ("插入", BbkKey::Insert),
    ("修改", BbkKey::Modify),
    ("删除", BbkKey::Del),
    ("夜光", BbkKey::Ce),
];
const CAPSULE_Y: [i32; 4] = [123, 213, 301, 390];

const NUMBER_X: [i32; 10] = [80, 184, 288, 390, 492, 596, 698, 800, 902, 1006];
const CAPTIONS: [&str; 10] = [
    "释义", "例句", "例证", "反义", "片语", "用法", "句型", "变速", "复读", "发音",
];

const ROW1_X: [i32; 11] = [77, 173, 267, 360, 452, 544, 636, 728, 821, 913, 1009];
const ROW1: [(BbkKey, &str, &str); 10] = [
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

const ROW2_X: [i32; 11] = [76, 172, 267, 360, 454, 546, 639, 731, 824, 916, 1010];
const ROW2: [(BbkKey, &str, &str); 9] = [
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

const ROW3_X: [i32; 11] = [74, 172, 266, 360, 454, 547, 640, 732, 825, 918, 1011];
const ROW3: [(BbkKey, &str, &str); 7] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ""),
    (BbkKey::C, "C", ""),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M−"),
    (BbkKey::N, "N", "MC"),
    (BbkKey::M, "M", "MR"),
];

const ROW4_X: [i32; 11] = [72, 169, 264, 360, 452, 546, 640, 734, 827, 920, 1016];
const ROW4: [(&str, BbkKey); 6] = [
    ("目录", BbkKey::HomeMenu),
    ("双解", BbkKey::Dlg),
    ("十万", BbkKey::EcSw),
    ("汉英", BbkKey::EcSj),
    ("反查", BbkKey::Search),
    ("查找", BbkKey::Help),
];

const CAPTIONS1: [(&str, &str, i32); 10] = [
    ("Caps", "", 82),
    ("sin", "−1", 164),
    ("cos", "−1", 270),
    ("tan", "−1", 366),
    ("hyp", "", 459),
    ("10", "ˣ", 554),
    ("e", "ˣ", 652),
    ("x√y", "√", 742),
    ("x", "²", 836),
    ("x!", "", 922),
];

const CAPTIONS2: [(&str, i32, i32); 7] = [
    (")", 181, 1177),
    (",", 281, 1179),
    (".", 377, 1178),
    ("—", 466, 1179),
    ("/", 556, 1177),
    ("?", 650, 1176),
    ("*", 743, 1177),
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    draw_body(canvas);
    draw_lid(canvas, &mut keys);
    draw_hinge(canvas);
    draw_deck(canvas, &mut keys);
    keys
}

/// Outer silhouette: dark edge, bright bevel, recessed groove and the shaded
/// bottom lip.
fn draw_body(canvas: &mut Canvas) {
    canvas.rounded(rect(4, 1, 1079, 1444), 28, 0x00B0_B0B6);
    canvas.rounded(rect(7, 6, 1069, 1434), 24, 0x00EC_ECF0);
    // Top bevel: bright lip, shallow dip, second bright band and a shaded
    // step into the groove.
    canvas.rounded(rect(7, 6, 1069, 3), 0, 0x00F6_F6FA);
    canvas.rounded(rect(7, 9, 1069, 2), 0, 0x00C8_C8CC);
    canvas.rounded(rect(7, 11, 1069, 4), 0, 0x00E8_E8EC);
    canvas.rounded(rect(7, 15, 1069, 3), 0, 0x00B6_B6BC);
    // Side bevels.
    canvas.rounded(rect(10, 18, 2, 1400), 0, 0x00B8_B8BC);
    canvas.rounded(rect(16, 18, 3, 1400), 0, 0x00B6_B6BC);
    canvas.rounded(rect(1069, 18, 2, 1400), 0, 0x00D0_D0D4);
    // Recessed groove and its dark seam.
    canvas.rounded(rect(19, 18, 1047, 1404), 14, 0x0078_787E);
    canvas.rounded(rect(25, 24, 1035, 1392), 12, 0x0040_4046);
}

/// Lid face shading: a brushed-silver gradient that steps up from the left
/// to the brighter right side, slightly darker towards the bottom on the
/// right half.
fn lid_color(x: i32, y: i32) -> u32 {
    const STOPS: [(i32, f32); 9] = [
        (29, 181.0),
        (300, 187.0),
        (340, 196.0),
        (540, 194.0),
        (590, 206.0),
        (700, 210.0),
        (900, 208.0),
        (1000, 203.0),
        (1055, 202.0),
    ];
    let mut base = STOPS[STOPS.len() - 1].1;
    for pair in STOPS.windows(2) {
        if x <= pair[1].0 {
            let span = (pair[1].0 - pair[0].0) as f32;
            let k = ((x - pair[0].0) as f32 / span).clamp(0.0, 1.0);
            base = pair[0].1 + (pair[1].1 - pair[0].1) * k;
            break;
        }
    }
    let ty = (y - 27) as f32 / 708.0;
    let right = ((x - 300) as f32 / 700.0).clamp(0.0, 1.0);
    gray((base + (0.5 - ty) * 14.0 * right).clamp(0.0, 255.0))
}

/// Neutral grey colour from a brightness value.
fn gray(v: f32) -> u32 {
    let g = v.clamp(0.0, 255.0) as u32;
    (g << 16) | (g << 8) | g
}

fn draw_lid(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for x in 29..1055 {
        canvas.rounded_paint(rect(x, 27, 1, 708), 0, |row| lid_color(x, 27 + row as i32));
    }
    // Dark seam above the lid face and a fine top highlight.
    canvas.rounded(rect(28, 24, 1028, 1), 0, 0x0058_585C);
    canvas.rounded(rect(28, 25, 1028, 1), 0, 0x000A_0A0C);
    canvas.rounded(rect(28, 26, 1028, 1), 0, 0x0042_4246);
    canvas.rounded(rect(29, 27, 1026, 2), 0, 0x00DC_DCE0);
    canvas.rounded(rect(1055, 27, 1, 708), 0, 0x0084_8488);
    canvas.rounded(rect(1056, 27, 1, 708), 0, 0x0072_7276);
    canvas.rounded(rect(1057, 27, 2, 708), 0, 0x002A_2A2E);
    canvas.rounded(rect(1059, 27, 7, 708), 0, 0x0090_9096);

    draw_notch(canvas);
    draw_lid_grooves(canvas);
    draw_panel(canvas);
    draw_capsules(canvas, keys);
    draw_power(canvas, keys);
    draw_brand(canvas);
}

/// Top-centre latch recess.
fn draw_notch(canvas: &mut Canvas) {
    canvas.rounded(rect(496, 8, 91, 49), 4, 0x0030_3036);
    canvas.rounded(rect(498, 10, 87, 45), 3, 0x00B8_B8BC);
    canvas.rounded(rect(502, 12, 79, 15), 2, 0x008A_8A90);
    canvas.rounded(rect(510, 30, 68, 16), 3, 0x000A_0A0C);
    canvas.rounded(rect(512, 33, 64, 11), 2, 0x0022_2226);
    canvas.rounded(rect(510, 46, 68, 5), 2, 0x00DA_DADC);
    canvas.rounded(rect(498, 51, 84, 6), 3, 0x0012_1216);
    canvas.rounded(rect(500, 57, 80, 2), 1, 0x00D8_D8DC);
}

/// Three shallow horizontal grooves above the hinge.
fn draw_lid_grooves(canvas: &mut Canvas) {
    canvas.rounded(rect(29, 628, 1026, 6), 0, 0x005C_5E62);
    canvas.rounded(rect(29, 634, 1026, 2), 0, 0x00D4_D4D8);
    canvas.rounded(rect(29, 636, 1026, 4), 0, 0x006C_6E72);
    canvas.rounded(rect(29, 640, 1026, 2), 0, 0x00CC_CCD0);
    canvas.rounded(rect(29, 642, 1026, 4), 0, 0x005E_6064);
    canvas.rounded(rect(29, 646, 1026, 3), 0, 0x0058_5A5E);
    canvas.rounded(rect(29, 649, 1026, 2), 0, 0x00CC_CCD0);
}

/// Dark glass panel with its printed 1..10 strip below the screen.
fn draw_panel(canvas: &mut Canvas) {
    canvas.rounded(rect(88, 100, 778, 434), 16, GLASS_FRAME);
    canvas.rounded(rect(95, 103, 766, 368), 10, GLASS_BASE);
    canvas.rounded_corners_vgrad(
        rect(95, 103, 766, 20),
        [10, 10, 0, 0],
        GLASS_SHADE,
        GLASS_BASE,
    );
    canvas.rounded_corners_vgrad(
        rect(95, 451, 766, 20),
        [0, 0, 10, 10],
        GLASS_BASE,
        0x0038_3C38,
    );
    for i in 0..4 {
        canvas.line(96 + i, 118, 96 + i, 452, 0, 0x0040_4440);
        canvas.line(859 - i, 118, 859 - i, 452, 0, 0x0040_4440);
    }
    canvas.rounded(rect(89, 477, 776, 2), 1, 0x00C8_C8CC);
    canvas.rounded_corners_vgrad(
        rect(89, 479, 776, 53),
        [0, 0, 12, 12],
        STRIP_TOP,
        STRIP_BOTTOM,
    );
    for (index, label) in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"]
        .iter()
        .enumerate()
    {
        let cx = [212, 272, 332, 391, 450, 507, 564, 624, 682, 742][index];
        canvas.text_centered(label, cx, 505, 28, STRIP_DIGIT);
    }
}

/// Row shading of a capsule face: dark inner shadow under the top lip, then
/// a light face that brightens towards the bottom and darkens into the lower
/// seam.
fn capsule_face(row: usize) -> u32 {
    const ROWS: [u32; 39] = [
        0x0088_888E,
        0x0054_5458,
        0x0010_1014,
        0x0038_383C,
        0x00D4_D4D8,
        0x00B4_B4B8,
        0x0084_8488,
        0x00C2_C2C4,
        0x00BE_BEC0,
        0x00BD_BDC0,
        0x00BB_BBBE,
        0x00C6_C6C8,
        0x00D0_D0D2,
        0x00D1_D1D3,
        0x00D2_D2D4,
        0x00DC_DCDE,
        0x00E1_E1E3,
        0x00E1_E1E3,
        0x00DF_DFE1,
        0x00E2_E2E4,
        0x00E6_E6E8,
        0x00E8_E8EA,
        0x00E7_E7E9,
        0x00E8_E8EA,
        0x00EB_EBED,
        0x00ED_EDEF,
        0x00EC_ECEE,
        0x00EC_ECEE,
        0x00EE_EEF0,
        0x00EF_EFF1,
        0x00F0_F0F2,
        0x00F9_F9FB,
        0x00C6_C6CA,
        0x0078_787E,
        0x004E_4E52,
        0x000C_0C0E,
        0x000B_0B0D,
        0x0026_2628,
        0x009A_9A9E,
    ];
    ROWS[row.min(38)]
}

/// Four white capsules down the right side of the lid, each with its label
/// printed below on the silver face.
fn draw_capsules(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (index, (label, code)) in CAPSULES.iter().enumerate() {
        let cy = CAPSULE_Y[index];
        canvas.rounded(rect(920, cy - 22, 83, 44), 13, 0x001A_1A1E);
        canvas.rounded(rect(925, cy - 21, 73, 2), 1, 0x00F8_F8FB);
        canvas.rounded_corners_paint(rect(924, cy - 19, 75, 39), [10, 10, 10, 10], capsule_face);
        canvas.rounded(rect(926, cy + 20, 71, 2), 1, 0x00EE_EEF2);
        canvas.text_centered_bold_stretched(label, 962, cy + 42, 27, INK, 0.0, 0.88, 1, 1);
        add_key(keys, *code, 962, cy, 80, 40);
    }
}

/// Domed round power key with the ON/OFF label underneath.
fn draw_power(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    canvas.ellipse_vgrad(960, 571, 39, 39, 0x00F4_F4F8, 0x005E_5E64);
    canvas.ellipse_vgrad(960, 571, 36, 36, 0x00D8_D8DC, 0x0090_9098);
    canvas.ellipse(960, 572, 34, 34, 0x00E8_E8EC);
    canvas.ellipse(960, 573, 33, 33, 0x000E_0E12);
    canvas.ellipse(960, 573, 31, 31, 0x00F0_F0F4);
    canvas.ellipse_paint(960, 573, 30, 30, power_ball);
    fit_at(canvas, "ON/OFF", 925, 995, 633, 26, INK);
    add_key(keys, BbkKey::OnOff, 960, 572, 74, 74);
}

/// Chrome sphere shading: a dark pool below and right of centre, a bright
/// crown and rim, and a reflected glow along the lower edge.
fn power_ball(dx: i32, dy: i32) -> u32 {
    const STOPS: [(f32, u32); 7] = [
        (0.00, 0x0052_5258),
        (0.22, 0x0064_646A),
        (0.39, 0x0087_878D),
        (0.55, 0x00A5_A5AB),
        (0.72, 0x00C3_C3C9),
        (0.89, 0x00DC_DCE2),
        (1.00, 0x00F0_F0F4),
    ];
    let ex = (dx - 5) as f32;
    let ey = (dy - 8) as f32;
    let d = (ex * ex + ey * ey).sqrt() / 38.0;
    let mut v = ramp(&STOPS, d) & 0xFF;
    let up = (-(dy as f32) / 30.0).clamp(-0.3, 1.0);
    let lower = ((dy as f32) - 14.0).max(0.0);
    let f = (v as f32 + 45.0 * up + 6.0 * lower).clamp(0.0, 255.0);
    v = f as u32;
    (v << 16) | (v << 8) | (v + 3).min(255)
}

/// Rainbow 步步高 wordmark, the small dictionary line and the URL box.
fn draw_brand(canvas: &mut Canvas) {
    for (index, (ch, color)) in [("步", LOGO_BLUE), ("步", LOGO_PINK), ("高", LOGO_YELLOW)]
        .iter()
        .enumerate()
    {
        logo_char(canvas, ch, 115 + index as i32 * 57, 599, *color);
    }
    fit_bold(canvas, "电子词典", 311, 389, 596, 22, TEXT_YELLOW);
    fit_bold(canvas, "朗文", 409, 451, 596, 22, TEXT_YELLOW);
    fit_bold(canvas, "6980", 456, 501, 597, 27, TEXT_MINT);

    canvas.rounded(rect(581, 575, 255, 31), 4, 0x0038_383E);
    canvas.rounded(rect(583, 577, 251, 27), 3, 0x00C2_C2C4);
    url_text(canvas, "http://www.eebbk.com", 603, 815, 597, 24);
}

/// URL lettering: dark ink with a pale halo so it reads on the silver box.
fn url_text(canvas: &mut Canvas, text: &str, x0: i32, x1: i32, baseline: i32, size: u8) {
    let natural = Canvas::text_width(text, size).max(1);
    let stretch = (x1 - x0) as f32 / natural as f32;
    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        canvas.text_sheared_scaled(
            text,
            x0 + dx,
            baseline + dy,
            size,
            0x00F4_F4F6,
            0.0,
            stretch,
        );
    }
    canvas.text_sheared_scaled(text, x0, baseline, size, URL_INK, 0.0, stretch);
}

/// Vertical shading ramp of a chrome cylinder: a bright specular band in the
/// upper third, a dark waist, a soft reflected band and a dark underside.
fn cyl_ramp(t: f32) -> u32 {
    const STOPS: [(f32, u32); 20] = [
        (0.00, 0x005A_5A60),
        (0.02, 0x0000_0000),
        (0.05, 0x0096_969C),
        (0.08, 0x00B4_B4B8),
        (0.12, 0x00CD_CDD1),
        (0.20, 0x00F0_F0F4),
        (0.26, 0x00FD_FDFF),
        (0.35, 0x00FC_FCFE),
        (0.40, 0x00DC_DCE0),
        (0.48, 0x00AF_AFB5),
        (0.55, 0x0078_787E),
        (0.62, 0x006C_6C72),
        (0.70, 0x00A8_A8AE),
        (0.75, 0x00B0_B0B4),
        (0.80, 0x008A_8A90),
        (0.84, 0x008E_8E94),
        (0.88, 0x0050_5056),
        (0.93, 0x001E_1E22),
        (0.97, 0x0008_080A),
        (1.00, 0x003C_3C42),
    ];
    ramp(&STOPS, t)
}

/// Vertical shading ramp of the raised centre hinge block.
fn block_face(row: usize) -> u32 {
    const STOPS: [(f32, u32); 12] = [
        (0.00, 0x0060_6066),
        (0.06, 0x0068_686E),
        (0.18, 0x008A_8A90),
        (0.30, 0x00B4_B4B8),
        (0.42, 0x00D8_D8DC),
        (0.55, 0x00F0_F0F4),
        (0.62, 0x00F8_F8FC),
        (0.72, 0x00E4_E4E8),
        (0.82, 0x00C4_C4C8),
        (0.88, 0x00BC_BCC0),
        (0.92, 0x00EC_ECF0),
        (1.00, 0x00E0_E0E4),
    ];
    ramp(&STOPS, row as f32 / 31.0)
}

/// Linear interpolation through a colour ramp.
fn ramp(stops: &[(f32, u32)], t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let mut prev = stops[0];
    for &stop in stops.iter().skip(1) {
        if t <= stop.0 {
            let span = (stop.0 - prev.0).max(f32::EPSILON);
            let k = ((t - prev.0) / span).clamp(0.0, 1.0);
            return mixf(prev.1, stop.1, k);
        }
        prev = stop;
    }
    stops[stops.len() - 1].1
}

fn mixf(a: u32, b: u32, k: f32) -> u32 {
    let mut out = 0u32;
    for shift in [16u32, 8, 0] {
        let ca = ((a >> shift) & 0xFF) as f32;
        let cb = ((b >> shift) & 0xFF) as f32;
        let c = (ca + (cb - ca) * k).round().clamp(0.0, 255.0) as u32;
        out |= c << shift;
    }
    out
}

/// Segmented chrome hinge: two outer caps, two barrels, a recessed trough and
/// the raised centre block.
fn draw_hinge(canvas: &mut Canvas) {
    canvas.rounded_vgrad(rect(18, 671, 1048, 13), 0, 0x00C4_C4C8, 0x00E8_E8EC);
    canvas.rounded_vgrad(rect(18, 684, 1048, 5), 0, 0x008A_8A90, 0x0022_2226);
    canvas.rounded(rect(18, 689, 1048, 3), 0, 0x00F0_F0F4);
    canvas.rounded_vgrad(rect(18, 692, 1048, 29), 0, 0x00C2_C2C6, 0x00C8_C8CC);
    canvas.rounded(rect(18, 721, 1048, 5), 0, 0x00E4_E4E8);
    canvas.rounded_vgrad(rect(18, 726, 1048, 8), 0, 0x00B8_B8BE, 0x0088_888E);
    canvas.rounded(rect(18, 734, 1048, 1), 0, 0x002E_2E34);

    barrel(canvas, 6, 670, 97, 58, 10);
    barrel(canvas, 104, 675, 111, 54, 9);
    barrel(canvas, 873, 675, 114, 54, 9);
    barrel(canvas, 988, 670, 94, 58, 10);

    canvas.rounded(rect(587, 688, 185, 37), 7, 0x0018_181C);
    canvas.rounded_corners_paint(rect(590, 690, 179, 32), [5, 5, 5, 5], block_face);
    canvas.rounded(rect(588, 724, 184, 2), 1, 0x00F4_F4F8);
}

/// One chrome cylinder drawn as a smooth vertical shading ramp inside a
/// hairline dark outline.
fn barrel(canvas: &mut Canvas, x: i32, y: i32, w: i32, h: i32, radius: usize) {
    canvas.rounded(rect(x, y, w, h), radius, 0x0012_1216);
    let inner = radius.saturating_sub(1);
    let span = (h - 3).max(1) as f32;
    canvas.rounded_corners_paint(rect(x + 1, y + 1, w - 2, h - 2), [inner; 4], |row| {
        cyl_ramp(row as f32 / span)
    });
}

fn draw_deck(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    canvas.rounded(rect(18, 735, 1048, 686), 8, DECK_LOWER);
    canvas.rounded(rect(17, 735, 1, 686), 0, 0x0042_4248);
    canvas.rounded(rect(18, 735, 2, 686), 0, 0x00D8_D8DC);
    canvas.rounded(rect(1066, 735, 3, 686), 0, 0x005A_5A60);
    hgrad(
        canvas,
        rect(20, 736, 1044, 160),
        DECK_TOP_LEFT,
        DECK_TOP_RIGHT,
    );

    // Speaker grille.
    for row in 0..11 {
        let y = 750 + (row * 1355 + 50) / 100;
        for col in 0..20 {
            let x = 94 + (col * 300 + 9) / 19;
            canvas.ellipse(x, y, 4, 4, 0x0012_1212);
        }
    }

    // Embossed deck markings.
    for (index, ch) in ["步", "步", "高"].iter().enumerate() {
        let x = 820 + index as i32 * 60;
        for dx in 0..3 {
            canvas.text_sheared_scaled(ch, x + dx + 2, 795, 38, EMBOSS_SHADE, 0.18, 1.4);
        }
        for dx in 0..3 {
            canvas.text_sheared_scaled(ch, x + dx, 793, 38, EMBOSS_LIGHT, 0.18, 1.4);
        }
    }
    for index in 0..3 {
        let y0 = 835 + index * 12;
        let bar = [(531, y0), (575, y0), (581, y0 + 10), (537, y0 + 10)];
        let shadow: Vec<(i32, i32)> = bar.iter().map(|(x, y)| (x + 2, y + 2)).collect();
        canvas.poly(&shadow, EMBOSS_SHADE);
        canvas.poly(&bar, EMBOSS_LIGHT);
    }
    emboss_fit(canvas, "E-DICTIONARY", 603, 759, 866, 22, 0.0);
    emboss_fit(canvas, "品质明证", 795, 892, 869, 24, 0.12);
    emboss_fit(canvas, "时间见证", 918, 1017, 869, 24, 0.12);

    // Seam above the caption strip.
    canvas.rounded(rect(29, 897, 1026, 2), 1, 0x00F2_F2F5);
    canvas.rounded_vgrad(rect(29, 899, 1026, 6), 2, 0x0074_747A, 0x0032_3238);

    for (index, label) in CAPTIONS.iter().enumerate() {
        canvas.text_centered_bold(label, NUMBER_X[index], 923, 24, INK, 2, 1);
    }

    draw_number_keys(canvas, keys);
    draw_key_rows(canvas, keys);

    // Bottom recessed slot with its bright lip.
    canvas.rounded(rect(490, 1392, 102, 7), 3, 0x00F2_F2F5);
    canvas.rounded_vgrad(rect(494, 1397, 94, 25), 5, 0x000C_0C0E, 0x0032_3236);
    canvas.rounded_ring(rect(494, 1397, 94, 25), 5, 1, 0x0016_161A);

    // Dark seam, bright lip and shaded underside at the very bottom.
    canvas.rounded(rect(18, 1422, 1050, 2), 1, 0x002A_2A30);
    canvas.rounded_vgrad(rect(8, 1424, 1070, 13), 6, 0x00F0_F0F4, 0x00C8_C8CC);
    canvas.rounded_vgrad(rect(6, 1437, 1074, 9), 4, 0x00A8_A8AC, 0x006C_6C70);
}

fn draw_number_keys(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (index, cx) in NUMBER_X.iter().enumerate() {
        let cx = *cx;
        canvas.ellipse(cx, 973, 31, 31, 0x00F2_F2F5);
        canvas.ellipse(cx, 973, 29, 29, 0x0010_1014);
        canvas.ellipse_vgrad(cx, 972, 24, 24, 0x00CF_CFD1, 0x00C4_C4C6);
        canvas.ellipse_alpha(cx - 4, 963, 12, 6, 0x00FF_FFFF, 100);
        canvas.ellipse_alpha(cx, 986, 12, 5, 0x00FF_FFFF, 110);
        let label = if index == 9 {
            "0"
        } else {
            ["1", "2", "3", "4", "5", "6", "7", "8", "9"][index]
        };
        canvas.text_centered_bold(label, cx, 971, 35, INK, 2, 1);
        add_key(keys, digit_key(index), cx, 973, 58, 58);
    }
}

fn draw_key_rows(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    // Row 1: Q..P with suffix legends and the Space/Exp key.
    for (index, (code, letter, suffix)) in ROW1.iter().enumerate() {
        let cx = ROW1_X[index];
        light_key(canvas, keys, *code, cx, 1045, 77, 52, 14);
        legend(canvas, letter, suffix, cx, 1053, 22);
    }
    let space_x = ROW1_X[10];
    light_key(canvas, keys, BbkKey::Space, space_x, 1045, 78, 52, 14);
    canvas.text_centered("空", space_x - 18, 1036, 20, INK);
    canvas.text_centered("格", space_x - 18, 1054, 20, INK);
    text_at(canvas, "Exp", space_x + 13, 1055, 22, INK);

    // Row 2: 输入法, A..L and the double-up PgUp key.
    light_key(canvas, keys, BbkKey::Input, ROW2_X[0], 1134, 76, 56, 14);
    canvas.text_centered_bold_stretched("输入法", ROW2_X[0], 1133, 26, INK, 0.0, 0.76, 2, 1);
    for (index, (code, letter, suffix)) in ROW2.iter().enumerate() {
        let cx = ROW2_X[index + 1];
        light_key(canvas, keys, *code, cx, 1134, 76, 56, 14);
        legend(canvas, letter, suffix, cx, 1141, 22);
    }
    light_key(canvas, keys, BbkKey::PgUp, ROW2_X[10], 1134, 68, 56, 14);
    for cy in [1126, 1141] {
        canvas.triangle(ROW2_X[10], cy, 10, (0, -1), INK);
    }

    // Row 3: 中英符, Z..M, single Up, 帮助 and the double-down PgDn key.
    light_key(canvas, keys, BbkKey::Ce, ROW3_X[0], 1224, 76, 58, 14);
    canvas.text_centered_bold_stretched("中英符", ROW3_X[0], 1223, 26, INK, 0.0, 0.76, 2, 1);
    for (index, (code, letter, suffix)) in ROW3.iter().enumerate() {
        let cx = ROW3_X[index + 1];
        light_key(canvas, keys, *code, cx, 1224, 76, 58, 14);
        legend(canvas, letter, suffix, cx, 1232, 22);
    }
    light_key(canvas, keys, BbkKey::Up, ROW3_X[8], 1224, 76, 58, 14);
    canvas.triangle(ROW3_X[8], 1224, 15, (0, -1), INK);
    light_key(canvas, keys, BbkKey::Help, ROW3_X[9], 1224, 77, 58, 14);
    canvas.text_centered_bold("帮助", ROW3_X[9], 1223, 26, INK, 2, 1);
    light_key(canvas, keys, BbkKey::PgDn, ROW3_X[10], 1224, 68, 58, 14);
    for cy in [1216, 1231] {
        canvas.triangle(ROW3_X[10], cy, 10, (0, 1), INK);
    }

    // Row 4: teal 跳出, six silver command keys, arrows and teal 输入.
    teal_key(
        canvas,
        keys,
        BbkKey::Exit,
        ROW4_X[0],
        1318,
        83,
        63,
        14,
        "跳出",
    );
    for (index, (label, code)) in ROW4.iter().enumerate() {
        let cx = ROW4_X[index + 1];
        light_key(canvas, keys, *code, cx, 1318, 78, 63, 14);
        canvas.text_centered_bold(label, cx, 1318, 26, INK, 2, 1);
    }
    for (index, (code, direction, tx, size)) in [
        (BbkKey::Left, (-1, 0), 737, 15),
        (BbkKey::Down, (0, 1), 828, 16),
        (BbkKey::Right, (1, 0), 917, 15),
    ]
    .iter()
    .enumerate()
    {
        let cx = ROW4_X[7 + index];
        light_key(canvas, keys, *code, cx, 1318, 77, 63, 14);
        canvas.triangle(*tx, 1318, *size, *direction, INK);
    }
    teal_key(
        canvas,
        keys,
        BbkKey::Enter,
        ROW4_X[10],
        1318,
        82,
        63,
        14,
        "输入",
    );

    // Printed captions between the rows.
    for (base, sup, cx) in CAPTIONS1 {
        caption(canvas, base, sup, cx);
    }
    text_bold_at(canvas, "Shift", 57, 1185, 24, INK);
    for (text, cx, cy) in CAPTIONS2 {
        canvas.text_centered_bold(text, cx, cy, 24, INK, 2, 1);
    }
}

/// Key legend: a bold italic letter followed by a smaller upright suffix,
/// with the pair centred on the key.
fn legend(canvas: &mut Canvas, letter: &str, suffix: &str, cx: i32, baseline: i32, size: u8) {
    let lw = Canvas::text_width(letter, 34);
    let sw = if suffix.is_empty() {
        0
    } else {
        Canvas::text_width(suffix, size) + 4
    };
    let left = cx - (lw + sw) / 2;
    for dx in 0..2 {
        canvas.text_sheared_scaled(letter, left + dx, baseline, 34, INK, 0.20, 1.0);
    }
    if !suffix.is_empty() {
        for dx in 0..2 {
            canvas.text(suffix, left + lw + 4 + dx, baseline + 1, size, INK);
        }
    }
}

/// A light key cap with a thick dark rim, beveled face and inner highlight.
#[allow(clippy::too_many_arguments)]
fn light_key(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    code: BbkKey,
    cx: i32,
    cy: i32,
    w: i32,
    h: i32,
    radius: usize,
) {
    canvas.rounded(rect(cx - w / 2, cy - h / 2, w, h), radius, 0x0010_1014);
    canvas.rounded(
        rect(cx - w / 2 + 4, cy - h / 2 + 3, w - 8, h - 8),
        radius - 3,
        0x00F4_F4F8,
    );
    canvas.rounded_vgrad(
        rect(cx - w / 2 + 5, cy - h / 2 + 4, w - 10, h - 9),
        radius - 4,
        KEY_TOP,
        KEY_BOTTOM,
    );
    canvas.rounded(
        rect(cx - w / 2 + 11, cy - h / 2 + 4, w - 22, 1),
        0,
        0x00F2_F2F6,
    );
    canvas.rounded(
        rect(cx - w / 2 + 11, cy + h / 2 - 8, w - 22, 2),
        0,
        0x00EE_EEF2,
    );
    add_key(keys, code, cx, cy, w - 4, h - 4);
}

/// A teal command key with white lettering.
#[allow(clippy::too_many_arguments)]
fn teal_key(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    code: BbkKey,
    cx: i32,
    cy: i32,
    w: i32,
    h: i32,
    radius: usize,
    label: &str,
) {
    canvas.rounded(rect(cx - w / 2, cy - h / 2, w, h), radius, KEY_RIM);
    canvas.rounded_vgrad(
        rect(cx - w / 2 + 5, cy - h / 2 + 3, w - 10, h - 10),
        radius - 4,
        TEAL_TOP,
        TEAL_BOTTOM,
    );
    canvas.rounded(
        rect(cx - w / 2 + 9, cy - h / 2 + 3, w - 18, 2),
        1,
        0x004C_9AA6,
    );
    canvas.rounded(
        rect(cx - w / 2 + 9, cy + h / 2 - 9, w - 18, 3),
        1,
        0x0000_3C46,
    );
    canvas.text_centered_bold(label, cx, cy - 1, 28, WHITE_INK, 2, 1);
    add_key(keys, code, cx, cy, w - 4, h - 4);
}

/// Rainbow wordmark character with white outline and drop shadow.
fn logo_char(canvas: &mut Canvas, ch: &str, x: i32, baseline: i32, color: u32) {
    canvas.text_sheared_scaled(ch, x + 3, baseline + 2, 41, 0x0070_7478, 0.18, 1.3);
    for (dx, dy) in [
        (-1, 0),
        (1, 0),
        (0, -1),
        (0, 1),
        (-1, -1),
        (1, -1),
        (-1, 1),
        (1, 1),
    ] {
        canvas.text_sheared_scaled(ch, x + dx, baseline + dy, 41, 0x00F6_F6FA, 0.18, 1.3);
    }
    for dx in 0..3 {
        canvas.text_sheared_scaled(ch, x + dx, baseline, 41, color, 0.18, 1.3);
    }
}

/// Embossed text fitted between two x coordinates, with a drop shadow.
fn emboss_fit(
    canvas: &mut Canvas,
    text: &str,
    x0: i32,
    x1: i32,
    baseline: i32,
    size: u8,
    shear: f32,
) {
    let natural = Canvas::text_width(text, size).max(1);
    let stretch = (x1 - x0) as f32 / natural as f32;
    for dx in 0..2 {
        canvas.text_sheared_scaled(
            text,
            x0 + 2 + dx,
            baseline + 2,
            size,
            EMBOSS_SHADE,
            shear,
            stretch,
        );
        canvas.text_sheared_scaled(text, x0 + dx, baseline, size, EMBOSS_LIGHT, shear, stretch);
    }
}

/// Text stretched to exactly fill the span `x0..x1`.
fn fit_at(canvas: &mut Canvas, text: &str, x0: i32, x1: i32, baseline: i32, size: u8, color: u32) {
    let natural = Canvas::text_width(text, size).max(1);
    let stretch = (x1 - x0) as f32 / natural as f32;
    canvas.text_sheared_scaled(text, x0, baseline, size, color, 0.0, stretch);
}

/// Bold text stretched to exactly fill the span `x0..x1`.
fn fit_bold(
    canvas: &mut Canvas,
    text: &str,
    x0: i32,
    x1: i32,
    baseline: i32,
    size: u8,
    color: u32,
) {
    let natural = Canvas::text_width(text, size).max(1);
    let stretch = (x1 - x0) as f32 / natural as f32;
    for dx in 0..2 {
        canvas.text_sheared_scaled(text, x0 + dx, baseline, size, color, 0.0, stretch);
    }
}

/// Centred text positioned by its baseline rather than its ink box.
fn text_at(canvas: &mut Canvas, text: &str, cx: i32, baseline: i32, size: u8, color: u32) {
    let width = Canvas::text_width(text, size);
    canvas.text(text, cx - width / 2, baseline, size, color);
}

/// A small printed math caption: base text with an optional raised superscript.
fn caption(canvas: &mut Canvas, base: &str, sup: &str, cx: i32) {
    if sup == "√" {
        fit_at(canvas, base, cx - 15, cx + 15, 1097, 24, INK);
        return;
    }
    let base_w = Canvas::text_width(base, 24);
    let sup_w = if sup.is_empty() {
        0
    } else {
        Canvas::text_width(sup, 16) + 2
    };
    let left = cx - (base_w + sup_w) / 2;
    for dx in 0..2 {
        canvas.text(base, left + dx, 1097, 24, INK);
        if !sup.is_empty() {
            canvas.text(sup, left + base_w + 2 + dx, 1085, 16, INK);
        }
    }
}

/// Bold text positioned by its baseline.
fn text_bold_at(canvas: &mut Canvas, text: &str, x: i32, baseline: i32, size: u8, color: u32) {
    for dx in 0..2 {
        canvas.text(text, x + dx, baseline, size, color);
    }
}

/// Horizontal gradient painted as one-pixel columns.
fn hgrad(canvas: &mut Canvas, r: Rect, left: u32, right: u32) {
    let span = r.width.saturating_sub(1).max(1) as u32;
    for col in 0..r.width {
        let color = mix(left, right, col as u32, span);
        canvas.rounded_paint(
            Rect {
                x: r.x + col,
                y: r.y,
                width: 1,
                height: r.height,
            },
            0,
            |_| color,
        );
    }
}

fn mix(a: u32, b: u32, t: u32, span: u32) -> u32 {
    let mut out = 0u32;
    for shift in [16u32, 8, 0] {
        let ca = (a >> shift) & 0xFF;
        let cb = (b >> shift) & 0xFF;
        let c = (ca * (span - t) + cb * t) / span;
        out |= c << shift;
    }
    out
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
