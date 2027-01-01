//! Code-drawn BBK 3988 shell.
//!
//! Coordinates are measured on res/3988.png (2270x2638): a silver clamshell
//! with a black lid bezel, right-hand label column and slot stack, a wide
//! silver hinge barrel, and a silver deck carrying dark letter keys, a
//! yellow-legend command row, a framed navigation cluster and the
//! E-DICTIONARY mark.

use bbkemu_core::input::BbkKey;

use super::{add_key, mix, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2270, 2638);
pub(super) const DEVICE: Rect = rect(0, 0, 2270, 2638);
pub(super) const GLASS: Rect = rect(222, 259, 1370, 692);
pub(super) const COLOUR: bool = false;
const BLACK: u32 = 0x0003_0304;
const INK: u32 = 0x000A_0A0C;
const WHITE: u32 = 0x00F4_F4F6;
const GOLD: u32 = 0x00FF_CD40;
const FACE: u32 = 0x001E_1E1F;
const NUMBER_SIZE: u8 = 39;
const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "习语", "同反", "用法", "书签", "反查", "存词", "发音",
];
const NUMBER_X: [i32; 10] = [367, 540, 712, 882, 1050, 1222, 1392, 1561, 1730, 1902];

const QWERTY: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Q, "Q", "Ac"),
    (BbkKey::W, "W", "c"),
    (BbkKey::E, "E", "+/-"),
    (BbkKey::R, "R", "%"),
    (BbkKey::T, "T", "·"),
    (BbkKey::Y, "Y", "+"),
    (BbkKey::U, "U", "-"),
    (BbkKey::I, "I", "x"),
    (BbkKey::O, "O", "÷"),
    (BbkKey::P, "P", "="),
];
const QWERTY_X: [i32; 10] = [193, 403, 613, 823, 1033, 1242, 1450, 1659, 1869, 2077];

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
const ASDF_X: [i32; 9] = [295, 507, 718, 928, 1138, 1348, 1557, 1768, 1979];

const ZXCV: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ""),
    (BbkKey::C, "C", ""),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M-"),
    (BbkKey::N, "N", "Mc"),
    (BbkKey::M, "M", "MR"),
    (BbkKey::Space, "空格", "Exp"),
    (BbkKey::Input, "输入法", ""),
    (BbkKey::Ce, "中英符", ""),
];
const ZXCV_X: [i32; 10] = [188, 401, 613, 823, 1034, 1244, 1455, 1665, 1876, 2088];

const fn rect(x: usize, y: usize, width: usize, height: usize) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}
fn tone(t: usize, stops: &[(usize, u32)]) -> u32 {
    for pair in stops.windows(2) {
        let (a, left) = pair[0];
        let (b, right) = pair[1];
        if t <= b {
            return mix(left, right, (b - t) as u32, (t - a) as u32);
        }
    }
    stops[stops.len() - 1].1
}
fn inset(x: i32, y: i32, r: i32) -> i32 {
    let u = (r - x).max(0);
    let v = (r - y).max(0);
    r - ((u * u + v * v) as f32).sqrt().round() as i32
}
// Fit the ink to the measured print width, including the slanted key initials.
#[allow(clippy::too_many_arguments)]
fn print(
    c: &mut Canvas,
    word: &str,
    x: i32,
    y: i32,
    size: u8,
    width: i32,
    weight: i32,
    slant: f32,
    color: u32,
) {
    let stretch = (width - weight) as f32 / Canvas::text_width(word, size) as f32;
    let x = x - (slant * size as f32 * 0.36) as i32;
    c.text_centered_bold_stretched(
        word,
        x,
        y,
        size,
        color,
        slant,
        stretch,
        weight,
        weight.min(3),
    );
}
fn text(c: &mut Canvas, word: &str, x: i32, y: i32, size: u8, width: i32) {
    print(c, word, x, y, size, width, 2, 0., INK);
}

fn wordmark(c: &mut Canvas) {
    for (dx, dy, ink) in [
        (-3, 0, WHITE),
        (3, 0, WHITE),
        (0, -3, WHITE),
        (0, 3, WHITE),
        (0, 0, INK),
    ] {
        let mut stroke = |x: i32, outline: &[(i32, i32)]| {
            let points: Vec<_> = outline
                .iter()
                .map(|&(u, v)| {
                    (
                        307 + (x - 971 + u + (80 - v) / 4) * 107 / 100 + dx,
                        89 + v + dy,
                    )
                })
                .collect();
            c.poly(&points, ink);
        };
        for x in [971, 1089] {
            stroke(
                x,
                &[
                    (41, 0),
                    (63, 0),
                    (63, 28),
                    (101, 28),
                    (101, 36),
                    (63, 36),
                    (63, 71),
                    (70, 68),
                    (82, 44),
                    (102, 44),
                    (99, 55),
                    (91, 67),
                    (80, 75),
                    (62, 79),
                    (0, 79),
                    (0, 71),
                    (41, 71),
                    (41, 36),
                    (0, 36),
                    (0, 28),
                    (12, 28),
                    (12, 6),
                    (30, 6),
                    (30, 28),
                    (41, 28),
                ],
            );
            stroke(x, &[(70, 6), (100, 6), (100, 19), (70, 19)]);
            stroke(
                x,
                &[(5, 59), (7, 49), (14, 44), (35, 44), (32, 55), (28, 59)],
            );
        }
        stroke(
            1206,
            &[
                (0, 7),
                (41, 7),
                (41, 0),
                (65, 0),
                (65, 7),
                (104, 7),
                (104, 16),
                (0, 16),
            ],
        );
        stroke(1206, &[(6, 21), (96, 21), (96, 31), (6, 31)]);
        stroke(
            1206,
            &[
                (0, 79),
                (0, 36),
                (102, 36),
                (102, 69),
                (99, 76),
                (93, 79),
                (79, 79),
                (79, 46),
                (21, 46),
                (21, 79),
            ],
        );
        stroke(
            1206,
            &[
                (29, 58),
                (34, 53),
                (69, 53),
                (72, 57),
                (72, 66),
                (68, 71),
                (33, 71),
                (29, 67),
            ],
        );
    }
}

fn body(c: &mut Canvas) {
    // Nested rolled edges on the two halves of the aluminium case.
    c.rounded_vgrad(rect(1010, 2580, 250, 57), 19, 0x0051_5153, 0x001D_1D1E);
    for (i, ink) in [
        (0, 0x0058_575A),
        (3, 0x00DE_DFE4),
        (8, 0x00AD_AFB6),
        (11, WHITE),
        (15, 0x00BA_BCC2),
        (23, 0x00A1_A3A9),
        (26, WHITE),
        (29, 0x00DC_DEE5),
        (39, 0x00A8_A9AE),
        (43, WHITE),
        (46, 0x00CA_CCD3),
        (50, WHITE),
    ] {
        c.rounded(
            rect(10 + i, 1212 + i, 2250 - 2 * i, 1398 - 2 * i),
            157 - i,
            ink,
        );
        c.rounded(
            rect(16 + i, 4 + i, 2238 - 2 * i, 1355 - 2 * i),
            163 - i,
            ink,
        );
    }
    c.rounded_vgrad(rect(69, 58, 2132, 1255), 110, 0x00D4_D6DC, 0x00C9_CBD2);
    c.rounded_vgrad(rect(62, 1348, 2146, 1210), 105, 0x00DA_DCE0, 0x00D0_D2D8);
    c.rounded(rect(1035, 2514, 202, 66), 16, WHITE);
    c.rounded(rect(1039, 2519, 194, 60), 14, INK);
    c.rounded_vgrad(rect(1044, 2524, 184, 52), 10, 0x0038_383B, 0x001C_1D20);
}
fn hinge(c: &mut Canvas) {
    c.rounded(rect(245, 1091, 1780, 380), 13, WHITE);
    c.rounded(rect(248, 1095, 1774, 375), 10, 0x003C_3A3E);
    c.rounded_paint(rect(252, 1099, 1766, 76), 8, |y| {
        tone(
            y,
            &[
                (0, 0x00AD_AEB4),
                (6, WHITE),
                (14, 0x0088_898F),
                (18, 0x003C_3D3E),
                (42, 0x0016_1617),
                (45, BLACK),
            ],
        )
    });
    let metal = |v| {
        tone(
            v,
            &[
                (0, 0x0068_696D),
                (22, 0x009B_9EA6),
                (60, 0x00BF_C2C5),
                (96, 0x00F5_F5F7),
                (111, 0x00E4_E5E9),
                (150, 0x00A3_A5AB),
                (191, 0x0078_797E),
                (225, 0x0064_666A),
                (253, 0x0074_777B),
                (273, 0x00A0_A2A7),
                (285, WHITE),
                (305, 0x00D2_D2D6),
            ],
        )
    };
    c.rounded_paint(rect(4, 1159, 2262, 234), 35, |v| match v {
        0..=13 => mix(WHITE, 0x0086_888F, 13 - v as u32, v as u32),
        14..=209 => metal(v),
        210..=223 => 0x0011_1011,
        _ => 0x0064_6266,
    });
    c.rounded(rect(240, 1156, 1791, 312), 22, 0x001F_1E20);
    c.rounded_paint(rect(244, 1160, 1783, 306), 17, metal);
}
fn lid(c: &mut Canvas) {
    for r in 1..42 {
        c.ellipse_alpha(1136, 95, 63 + r, r, INK, 5);
    }
    c.rounded_vgrad(rect(1053, 31, 169, 74), 14, 0x0087_898E, INK);
    c.rounded_vgrad(rect(1060, 36, 154, 23), 11, 0x008D_8F95, WHITE);
    c.rounded(rect(1056, 57, 163, 45), 9, INK);
    c.rounded_vgrad(rect(1061, 62, 153, 33), 8, 0x003D_3D40, 0x0009_0909);
    wordmark(c);
    print(c, "朗文", 810, 145, 49, 102, 4, 0., INK);
    for (i, digit) in [3, 9, 8, 8].into_iter().enumerate() {
        numeral(c, 894 + i as i32 * 36, 148, digit, INK, WHITE);
    }
    c.rounded(rect(134, 191, 1621, 847), 28, WHITE);
    c.rounded(rect(139, 196, 1610, 837), 23, INK);
    c.rounded_vgrad(rect(143, 200, 1602, 829), 21, 0x0089_898C, 0x0038_393B);
    c.rounded_vgrad(rect(145, 204, 1598, 823), 20, 0x0029_2A2D, 0x0026_2729);
    c.rounded(rect(219, 257, 1375, 697), 22, 0x0061_655F);
    c.rounded(GLASS, 20, 0x000F_1311);
    for y in 261..948 {
        let face = tone(
            (y - 261) as usize,
            &[
                (0, 0x0025_2A27),
                (15, 0x005E_665D),
                (38, 0x0076_8278),
                (650, 0x006F_796F),
                (686, 0x005E_695E),
            ],
        );
        for x in 225..1590 {
            let d = inset((x - 225).min(1589 - x), (y - 261).min(947 - y), 17);
            if d >= 0 {
                let w = (30 - d).max(0) as u32;
                c.put(x, y, mix(face, 0x002C_342C, 1300 - w * w, w * w));
            }
        }
    }
    for (label, y) in [
        ("释义", 285),
        ("例句", 369),
        ("例证", 450),
        ("习语", 531),
        ("同反", 613),
        ("用法", 693),
    ] {
        print(c, label, 1675, y, 41, 84, 2, 0., WHITE);
    }
    for (i, x) in [448, 558, 669, 775, 884, 990, 1097, 1202, 1308, 1417]
        .into_iter()
        .enumerate()
    {
        numeral(c, x, 985, (i + 1) % 10, WHITE, INK);
    }
    for (i, (y, w)) in [
        (216, 80),
        (271, 208),
        (330, 287),
        (386, 261),
        (442, 189),
        (499, 339),
        (556, 177),
        (612, 218),
        (668, 260),
        (723, 179),
        (779, 112),
        (834, 158),
        (889, 195),
        (943, 111),
        (998, 53),
    ]
    .into_iter()
    .enumerate()
    {
        c.rounded(rect(1803, y - 2, w + 7, 29), 6, WHITE);
        c.rounded(rect(1806, y, w, 23), 5, 0x0065_676B);
        if (2..=8).contains(&i) {
            c.rounded_vgrad(rect(1807, y + 1, w - 2, 21), 4, BLACK, 0x0012_1214);
        } else {
            c.rounded_vgrad(rect(1809, y + 4, w - 6, 17), 3, 0x0097_989D, WHITE);
        }
    }
}
// Squared counters and narrow crossbars on the printed display scale.
fn numeral(c: &mut Canvas, x: i32, y: i32, n: usize, ink: u32, rim: u32) {
    let marks = [
        "abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg", "acdefg", "abc", "abcdefg", "abcdfg",
    ];
    for (pad, color) in [(2, rim), (0, ink)] {
        if n == 0 {
            c.rounded(
                Rect::centered(
                    x as usize,
                    y as usize,
                    (32 + pad * 2) as usize,
                    (40 + pad * 2) as usize,
                ),
                8,
                color,
            );
            c.rounded(
                Rect::centered(
                    x as usize,
                    y as usize,
                    (16 - pad * 2) as usize,
                    (30 - pad * 2) as usize,
                ),
                4,
                rim,
            );
            continue;
        }
        if n == 7 {
            c.poly(
                &[
                    (x - 17 - pad, y - 19 - pad),
                    (x + 17 + pad, y - 19 - pad),
                    (x + 17 + pad, y - 15),
                    (x - 2 + pad, y + 19 + pad),
                    (x - 11 - pad, y + 19 + pad),
                    (x + 8 - pad, y - 14 + pad),
                    (x - 17 - pad, y - 14 + pad),
                ],
                color,
            );
            continue;
        }
        if n == 4 {
            c.poly(
                &[
                    (x - 18 - pad, y + 6),
                    (x + 5 - pad, y - 19 - pad),
                    (x + 14 + pad, y - 19 - pad),
                    (x + 14 + pad, y + 5),
                    (x + 19 + pad, y + 5),
                    (x + 19 + pad, y + 10 + pad),
                    (x + 14 + pad, y + 10 + pad),
                    (x + 14 + pad, y + 19 + pad),
                    (x + 6 - pad, y + 19 + pad),
                    (x + 6 - pad, y + 10 + pad),
                    (x - 18 - pad, y + 10 + pad),
                ],
                color,
            );
            c.poly(
                &[
                    (x - 10 + pad, y + 5 - pad),
                    (x + 6 - pad, y - 13 + pad),
                    (x + 6 - pad, y + 5 - pad),
                ],
                rim,
            );
            continue;
        }
        if n == 1 {
            c.poly(
                &[
                    (x - 9 - pad, y - 14 - pad),
                    (x + 3 + pad, y - 20 - pad),
                    (x + 3 + pad, y + 19 + pad),
                    (x - 5 - pad, y + 19 + pad),
                    (x - 5 - pad, y - 10 + pad),
                    (x - 9 - pad, y - 8 + pad),
                ],
                color,
            );
            continue;
        }
        for stroke in marks[n].bytes() {
            let (u, v, w, h) = match stroke {
                b'a' => (0, -17, 29, 5),
                b'b' => (12, -9, 8, 20),
                b'c' => (12, 9, 8, 20),
                b'd' => (0, 17, 29, 5),
                b'e' => (-12, 9, 8, 20),
                b'f' => (-12, -9, 8, 20),
                _ => (0, 0, 28, 5),
            };
            c.rounded(
                Rect::centered(
                    (x + u) as usize,
                    (y + v) as usize,
                    w + 2 * pad as usize,
                    h + 2 * pad as usize,
                ),
                3,
                color,
            );
        }
    }
}
fn cap(c: &mut Canvas, keys: &mut Vec<KeyRegion>, code: BbkKey, x: i32, y: i32, w: i32, h: i32) {
    let area = |i: i32| {
        Rect::centered(
            x as usize,
            y as usize,
            (w - 2 * i) as usize,
            (h - 2 * i) as usize,
        )
    };
    let r = if w < 145 {
        30
    } else if h < 116 {
        21
    } else {
        26
    };
    c.rounded(area(-5), r + 5, WHITE);
    c.rounded(area(0), r, 0x0005_0506);
    let (shine, face, base) = if h < 100 {
        (0x0094_9699, 0x0054_575C, 0x002F_3031)
    } else {
        (0x0035_3537, 0x001E_1E1F, 0x0011_1112)
    };
    c.rounded_paint(area(5), r - 5, |d| {
        tone(
            d,
            &[
                (0, shine),
                (6, face),
                (h as usize - 29, face),
                (h as usize - 15, base),
                (h as usize - 11, BLACK),
            ],
        )
    });
    add_key(keys, code, x, y, w, h);
}
fn controls(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    c.ellipse(159, 1540, 70, 68, WHITE);
    c.ellipse_vgrad(159, 1540, 67, 65, 0x0076_777D, 0x00B6_B8BD);
    c.ellipse(159, 1540, 64, 63, 0x00DC_DDE2);
    c.ellipse(159, 1540, 56, 55, WHITE);
    c.ellipse(159, 1540, 53, 52, BLACK);
    c.ellipse_vgrad(159, 1539, 48, 47, 0x0037_3839, 0x0016_1617);
    for (a, b) in [(0., 244.), (296., 360.)] {
        c.ellipse_arc(159, 1540, 27, 27, 7, a, b, WHITE);
    }
    c.rounded(rect(155, 1510, 8, 27), 4, WHITE);
    add_key(keys, OnOff, 159, 1540, 104, 104);
    c.rounded_ring(rect(265, 1468, 1740, 133), 30, 5, WHITE);
    c.rounded_ring(rect(268, 1471, 1734, 127), 27, 3, 0x0081_8387);
    for (i, x) in NUMBER_X.into_iter().enumerate() {
        cap(c, keys, digit_key(i), x, 1538, 145, 90);
        print(
            c,
            &((i + 1) % 10).to_string(),
            x - 42,
            1532,
            49,
            31,
            4,
            0.23,
            WHITE,
        );
        print(
            c,
            NUMBER_LABELS[i],
            x + 16,
            1533,
            NUMBER_SIZE,
            73,
            2,
            0.,
            WHITE,
        );
    }
    for (code, label, x, width) in [
        (Zy, "Shift", 174, 150),
        (HomeMenu, "目 录", 353, 150),
        (Download, "下 载", 529, 149),
        (Dlg, "朗 文", 706, 149),
        (EcSw, "新英汉", 882, 148),
        (Exit, "跳 出", 1057, 148),
        (Enter, "输 入", 1257, 196),
    ] {
        cap(c, keys, code, x, 2273, width, 106);
        let w = match code {
            Enter => 121,
            EcSw => 108,
            Zy => 103,
            _ => 93,
        };
        print(
            c,
            label,
            x,
            2269,
            if code == Zy { 51 } else { 45 },
            w,
            4,
            0.,
            GOLD,
        );
    }
    c.rounded(rect(1428, 2201, 514, 296), 57, WHITE);
    c.rounded_vgrad(rect(1432, 2204, 506, 290), 53, 0x0081_8286, 0x00AC_ACAF);
    c.rounded(rect(1438, 2211, 494, 277), 48, 0x00D9_DBE0);
    for (code, x, y, w, h, dir) in [
        (Up, 1682, 2277, 215, 111, (0, -1)),
        (Down, 1684, 2419, 217, 116, (0, 1)),
        (Left, 1498, 2350, 100, 255, (-1, 0)),
        (Right, 1869, 2350, 101, 255, (1, 0)),
        (PgUp, 2099, 2276, 164, 111, (0, -1)),
        (PgDn, 2101, 2418, 164, 111, (0, 1)),
    ] {
        cap(c, keys, code, x, y, w, h);
        let page = matches!(code, PgUp | PgDn);
        c.triangle(x, y, if page { 28 } else { 22 }, dir, GOLD);
        if page {
            c.triangle(x, y + dir.1, 13, dir, INK);
        }
    }
    for (word, x, y) in [
        ("删", 1399, 2306),
        ("除", 1399, 2359),
        ("插", 1974, 2306),
        ("入", 1974, 2359),
    ] {
        text(c, word, x, y, 39, 37);
    }
    text(c, "修 改", 1686, 2182, 39, 117);
    text(c, "查 找", 1688, 2519, 40, 120);
    print(c, "E-DICTIONARY", 493, 2462, 42, 287, 3, 0., INK);
    c.poly(
        &[
            (201, 2422),
            (207, 2419),
            (262, 2419),
            (286, 2440),
            (231, 2440),
            (224, 2448),
            (231, 2456),
            (286, 2456),
            (286, 2467),
            (231, 2467),
            (224, 2475),
            (231, 2483),
            (286, 2483),
            (286, 2492),
            (231, 2492),
            (222, 2501),
            (197, 2475),
            (214, 2475),
            (197, 2449),
            (218, 2449),
        ],
        INK,
    );
}
fn captions(c: &mut Canvas) {
    for (word, x, w) in [("sin", 279, 54), ("cos", 493, 69), ("tan", 704, 64)] {
        text(c, word, x, 1799, 41, w);
        text(c, "-1", x + w / 2 + 20, 1789, 26, 32);
    }
    for (word, x, y, h, w) in [
        ("Hyp", 930, 1798, 40, 74),
        ("10", 1136, 1799, 41, 42),
        ("e", 1338, 1803, 42, 23),
        ("x", 1758, 1801, 40, 22),
        ("2", 1782, 1790, 26, 17),
        ("x!", 1979, 1800, 41, 39),
        (")", 190, 1984, 40, 15),
        (",", 402, 1992, 50, 9),
        ("/", 1034, 1985, 42, 17),
        ("?", 1246, 1986, 43, 24),
        ("Caps", 1873, 1986, 40, 98),
        ("帮助", 2086, 1984, 40, 82),
    ] {
        text(c, word, x, y, h, w);
    }
    for x in [1167, 1357] {
        text(c, "x", x, 1790, 28, 17);
    }
    text(c, "Y", 1535, 1790, 19, 14);
    radical(c, 1539, 1800, INK);
    text(c, "x", 1573, 1802, 29, 19);
    c.ellipse(612, 1990, 6, 6, INK);
    c.fill(rect(811, 1984, 31, 6), INK);
    for i in 0..5 {
        let (sin, cos) = (i as f32 * std::f32::consts::TAU / 5.).sin_cos();
        c.poly(
            &[(-3, 0), (3, 0), (3, -14), (-3, -14)].map(|(u, v)| {
                (
                    1453 + (u as f32 * cos - v as f32 * sin) as i32,
                    1985 + (u as f32 * sin + v as f32 * cos) as i32,
                )
            }),
            INK,
        );
    }
    c.ellipse_ring(1640, 1985, 15, 15, 4, INK);
    for x in [1660, 1679, 1691] {
        c.line(x, 1990, x + 6, 1974, 3, INK);
    }
}
fn radical(c: &mut Canvas, x: i32, y: i32, ink: u32) {
    for (u, v, a, b) in [
        (0, 0, 6, -3),
        (6, -3, 13, 11),
        (13, 11, 22, -14),
        (22, -14, 44, -14),
    ] {
        c.line(x + u, y + v, x + a, y + b, 2, ink);
    }
}
// Wide squared capitals with thick stems and thin crossbars.
fn initial(c: &mut Canvas, letter: &str, x: i32, y: i32) {
    let block = |c: &mut Canvas, u: i32, v: i32, w: usize, h: usize| {
        c.fill(rect((x + u) as usize, (y + v) as usize, w, h), WHITE)
    };
    match letter {
        "O" | "Q" | "D" | "C" | "G" | "U" => {
            c.rounded(
                rect((x - 23) as usize, (y - 23) as usize, 46, 46),
                10,
                WHITE,
            );
            c.rounded(rect((x - 11) as usize, (y - 18) as usize, 22, 36), 5, FACE);
            match letter {
                "Q" => c.poly(
                    &[
                        (x - 3, y + 13),
                        (x + 6, y + 13),
                        (x + 14, y + 28),
                        (x + 6, y + 28),
                    ],
                    WHITE,
                ),
                "D" => block(c, -23, -23, 12, 46),
                "C" | "G" => {
                    c.fill(rect((x + 7) as usize, (y - 18) as usize, 18, 36), FACE);
                    if letter == "G" {
                        block(c, 11, 0, 12, 20);
                        block(c, 0, -2, 23, 5);
                    }
                }
                "U" => c.fill(rect((x - 11) as usize, (y - 23) as usize, 22, 12), FACE),
                _ => {}
            }
        }
        "I" => block(c, -6, -23, 12, 46),
        "E" | "F" | "L" => {
            block(c, -19, -23, 12, 46);
            if letter != "L" {
                block(c, -14, -23, 34, 5);
                block(c, -14, -4, 30, 5);
            }
            if letter != "F" {
                block(c, -14, 18, 34, 5);
            }
        }
        "T" => {
            block(c, -6, -23, 12, 46);
            block(c, -22, -23, 44, 5);
        }
        "H" => {
            block(c, -22, -23, 12, 46);
            block(c, 10, -23, 12, 46);
            block(c, -12, -4, 24, 5);
        }
        "J" => {
            block(c, 7, -23, 12, 41);
            block(c, -20, 18, 35, 5);
        }
        _ => {
            let w = match letter {
                "W" => 73,
                "M" => 56,
                "A" | "X" | "Y" => 52,
                _ => 45,
            };
            print(c, letter, x, y, 62, w, 4, 0., WHITE);
        }
    }
}
fn keyboard(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (row, xs, y, h) in [
        (QWERTY.as_slice(), QWERTY_X.as_slice(), 1710, 132),
        (ASDF.as_slice(), ASDF_X.as_slice(), 1894, 136),
        (ZXCV.as_slice(), ZXCV_X.as_slice(), 2085, 139),
    ] {
        for (&(code, main, sub), &x) in row.iter().zip(xs) {
            cap(c, keys, code, x, y, if h == 139 { 176 } else { 174 }, h);
            match code {
                BbkKey::Space => print(c, main, x - 9, y - 26, 48, 100, 3, 0., WHITE),
                BbkKey::Input | BbkKey::Ce => print(c, main, x, y - 5, 47, 131, 3, 0., WHITE),
                _ => initial(c, main, x - 30, y - 27),
            }
            let u = x + 29;
            let v = y + 21;
            match sub {
                "" => {}
                "·" => c.ellipse(u, v, 6, 6, WHITE),
                "÷" => {
                    c.fill(rect((u - 15) as usize, (v - 2) as usize, 30, 5), WHITE);
                    for offset in [-12, 12] {
                        c.ellipse(u, v + offset, 4, 4, WHITE);
                    }
                }
                "√" => radical(c, u - 23, v, WHITE),
                "xʸ" => {
                    text_on_key(c, "x", u - 9, v + 3, 40, 22);
                    text_on_key(c, "y", u + 12, v - 11, 27, 16);
                }
                _ => {
                    let (size, width) = match sub {
                        "Ac" => (41, 53),
                        "c" => (41, 21),
                        "+/-" => (39, 51),
                        "%" => (42, 35),
                        "+" | "-" | "=" => (44, 30),
                        "x" => (40, 24),
                        "sin" => (41, 55),
                        "cos" | "tan" => (41, 61),
                        "1/x" => (41, 57),
                        "log" => (41, 55),
                        "ln" => (41, 31),
                        "π" => (48, 37),
                        "(" => (44, 15),
                        "Exp" => (38, 61),
                        _ => (40, 64),
                    };
                    text_on_key(c, sub, u, v, size, width);
                }
            }
        }
    }
    captions(c);
}
fn text_on_key(c: &mut Canvas, word: &str, x: i32, y: i32, size: u8, width: i32) {
    print(c, word, x, y, size, width, 2, 0., WHITE);
}
pub(super) fn draw(c: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(53);
    body(c);
    lid(c);
    hinge(c);
    controls(c, &mut keys);
    keyboard(c, &mut keys);
    keys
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

#[test]
fn number_key_legends_have_all_glyphs() {
    for word in NUMBER_LABELS {
        for ch in word.chars() {
            assert!(
                super::glyph_scaled(ch, NUMBER_SIZE).is_some(),
                "missing {ch} in {word}"
            );
        }
    }
}
#[test]
fn preview_buttons_have_independent_highlights() {
    use crate::DeviceSkin;
    use bbkemu_core::model::MODEL_3988;
    let skin = DeviceSkin::code(&MODEL_3988, 4).unwrap();
    for (x, y, key) in [
        (1498, 2468, BbkKey::Left),
        (1869, 2468, BbkKey::Right),
        (1683, 2452, BbkKey::Down),
        (1056, 2275, BbkKey::Exit),
        (1665, 2085, BbkKey::Space),
    ] {
        assert_eq!(skin.hit_test(skin.scale_x(x), skin.scale_y(y)), Some(key));
    }
    let mut idle = Vec::new();
    let mut pressed = Vec::new();
    skin.render_preview(None, &mut idle);
    let mut codes = std::collections::HashSet::new();
    for button in &skin.keys {
        let x = skin.scale_x(button.rect.x + button.rect.width / 2);
        let y = skin.scale_y(button.rect.y + button.rect.height / 2);
        let code = skin.hit_test_code(x, y).unwrap();
        assert!(codes.insert(code), "shared highlight for {:?}", button.key);
        skin.render_preview(Some(code), &mut pressed);
        let start = (y - 4) * skin.width() + x - 4;
        assert_ne!(
            &idle[start..start + 8],
            &pressed[start..start + 8],
            "no highlight for {:?}",
            button.key
        );
    }
    assert_eq!(codes.len(), 53);
}
