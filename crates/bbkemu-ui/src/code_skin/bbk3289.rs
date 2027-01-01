//! Silver BA3289 clamshell in 2270 by 2674 reference coordinates.
use super::bbk7xx::{inset, rect, scaled_brand, tone};
use super::{add_key, add_key_code, mix, Canvas, KeyRegion, Rect};
use bbkemu_core::input::BbkKey;
pub(super) const SOURCE: (usize, usize) = (2270, 2674);
pub(super) const DEVICE: Rect = rect(1, 2, 2269, 2669);
pub(super) const GLASS: Rect = rect(344, 204, 1574, 727);
pub(super) const COLOUR: bool = false;
const WHITE: u32 = 0x00FC_FCFF;
const INK: u32 = 0x000B_0A0C;
const SILVER: u32 = 0x00D4_D4DB;
const RED: u32 = 0x00D9_0D10;

#[allow(clippy::too_many_arguments)]
fn print(c: &mut Canvas, word: &str, x: i32, y: i32, size: u8, width: i32, weight: i32, ink: u32) {
    let slant = if ink == RED || y == 970 { 0.22 } else { 0. };
    let stretch = (width - weight) as f32 / Canvas::text_width(word, size) as f32;
    let x = x - (slant * size as f32 * 0.36) as i32;
    let edge = if y == 970 || ink == WHITE { INK } else { WHITE };
    for (dx, dy) in [(0, 3), (-2, 0), (2, 0), (0, -2)] {
        c.text_centered_bold_stretched(
            word,
            x + dx,
            y + dy,
            size,
            edge,
            slant,
            stretch,
            weight,
            weight.min(4),
        );
    }
    c.text_centered_bold_stretched(word, x, y, size, ink, slant, stretch, weight, weight.min(4));
}
fn italic(c: &mut Canvas, word: &str, x: i32, y: i32, size: u8, width: i32, weight: i32) {
    let stretch = (width - weight) as f32 / Canvas::text_width(word, size) as f32;
    for (dy, ink) in [(5, INK), (0, WHITE)] {
        c.text_centered_bold_stretched(
            word,
            x - size as i32 / 12,
            y + dy,
            size,
            ink,
            0.23,
            stretch,
            weight,
            weight.min(3),
        );
    }
}
fn silver(c: &mut Canvas, word: &str, x: i32, y: i32, w: i32) {
    print(c, word, x, y, 38, w, 2, INK);
}
fn lid(c: &mut Canvas) {
    for y in 2i32..1252 {
        let face = tone(
            y as usize,
            &[
                (0, 0x00DE_DFE5),
                (995, 0x00CD_CED4),
                (1045, 0x00AF_AFB6),
                (1190, 0x00E2_E3E9),
                (1252, 0x00E3_E4EA),
            ],
        );
        for x in 45i32..2220 {
            let dx = 1085 - (x - 1132).abs() - (y - 620).abs() / 55;
            let dy = (y - 2).min(1251 - y);
            let d = dx.min(dy).min(inset(dx, dy, 105));
            if d < 0 {
                continue;
            }
            let chrome = tone(
                d as usize,
                &[
                    (0, 0x0059_5654),
                    (6, WHITE),
                    (13, 0x00B8_B8BC),
                    (22, 0x00D8_D7DB),
                    (28, 0x0054_5355),
                    (46, face),
                ],
            );
            let fade = (y - 965).clamp(0, 66) as u32;
            c.put(
                x,
                y,
                if d <= 11 {
                    chrome
                } else {
                    mix(chrome, face, 66 - fade, fade)
                },
            );
        }
    }
    for (n, ink) in [
        (0, WHITE),
        (3, 0x0061_6064),
        (9, 0x00AB_AAAE),
        (14, WHITE),
        (17, INK),
        (20, 0x0034_353A),
    ] {
        c.rounded(
            rect(197 + n, 90 + n, 1870 - 2 * n, 932 - 2 * n),
            48 - n,
            ink,
        );
    }
    for y in 196i32..938 {
        for x in 338i32..1927 {
            let dx = (x - 338).min(1926 - x);
            let dy = (y - 196).min(937 - y);
            let d = dx.min(dy).min(inset(dx, dy, 26));
            if d < 0 {
                continue;
            }
            let glass = mix(
                0x0082_908B,
                0x006D_7E78,
                (x - 1320).unsigned_abs().min(1000),
                1000 - (x - 1320).unsigned_abs().min(1000),
            );
            let ink = tone(
                d as usize,
                &[
                    (0, INK),
                    (2, WHITE),
                    (5, WHITE),
                    (8, 0x001D_2926),
                    (14, 0x0046_544F),
                    (26, glass),
                ],
            );
            c.put(x, y, ink);
        }
    }
    let colors = [
        0x00B6_A7FB,
        0x0084_BFF5,
        0x007F_D9F2,
        0x0070_E6C3,
        0x00C0_EC9D,
        0x00F4_F78A,
        0x00F9_E567,
        0x00FD_C757,
        0x00FF_A452,
        0x00FF_7774,
    ];
    for (i, x) in [621, 739, 852, 963, 1082, 1194, 1307, 1418, 1534, 1648]
        .into_iter()
        .enumerate()
    {
        print(c, &((i + 1) % 10).to_string(), x, 970, 48, 31, 5, colors[i]);
    }
    for (r, ink) in [(9, WHITE), (6, INK), (3, INK), (0, 0x00E3_E3E7)] {
        for (dx, dy) in [
            (r, 0),
            (-r, 0),
            (0, r),
            (0, -r),
            (r / 2, r / 2),
            (-r / 2, -r / 2),
        ] {
            scaled_brand(c, 959 + dx, 1053 + dy, 76, 2, ink);
        }
    }
    for (x, y, w, h) in [(1058, 56, 148, 35), (1063, 3, 139, 65)] {
        c.rounded(rect(x, y, w, h), 10, INK);
        c.rounded_vgrad(rect(x + 4, y + 4, w - 8, h / 2), 6, 0x008B_898B, WHITE);
        c.rounded_vgrad(
            rect(x + 4, y + h / 2, w - 8, h / 2 - 4),
            5,
            0x0086_8485,
            0x0023_2225,
        );
    }
}
fn case(c: &mut Canvas) {
    c.rounded_vgrad(rect(929, 2594, 410, 74), 35, INK, 0x0085_858A);
    c.rounded(rect(1046, 2615, 177, 43), 12, 0x002C_2D30);
    for y in 1261i32..2631 {
        let dx0 = 1097 + (y - 1300).max(0) / 36;
        let dy = (y - 1261).min(2630 - y);
        let panel = tone(
            y as usize,
            &[
                (1261, 0x0036_3639),
                (1442, 0x0039_393C),
                (1446, 0x000B_0B0D),
                (1510, 0x0039_393D),
                (2043, 0x0032_3236),
                (2046, INK),
                (2051, WHITE),
                (2058, 0x0072_7276),
                (2062, SILVER),
                (2631, 0x00CF_D0D6),
            ],
        );
        for x in 1i32..2270 {
            let dx = dx0 - (x - 1134i32).abs();
            let d = dx.min(dy).min(inset(dx, dy, 88));
            if d < 0 {
                continue;
            }
            let distance = if y > 2058 && dx > 130 { d * 2 } else { d };
            c.put(
                x,
                y,
                tone(
                    distance as usize,
                    &[
                        (0, 0x0055_5559),
                        (7, WHITE),
                        (14, 0x00B3_B4BB),
                        (24, 0x00DD_DDE3),
                        (30, 0x0055_5455),
                        (35, WHITE),
                        (40, panel),
                    ],
                ),
            );
        }
    }
    for x in [2085, 2117] {
        c.ellipse(x, 1369, 11, 12, 0x006B_6B6E);
        c.ellipse(x, 1367, 9, 10, INK);
    }
    // Barrel and satin end pieces.
    c.fill(rect(336, 1184, 1593, 151), INK);
    for x in [337, 1928] {
        c.ellipse(x, 1258, 159, 77, INK);
    }
    for y in 0..149 {
        let dark = tone(
            y,
            &[
                (0, 0x0091_9296),
                (12, 0x0016_1518),
                (34, 0x0022_2328),
                (66, 0x0043_444A),
                (105, 0x001B_1A1D),
                (148, INK),
            ],
        );
        c.fill(rect(411, 1184 + y, 1440, 1), dark);
        let light = tone(
            y,
            &[
                (0, WHITE),
                (19, 0x00AC_ACB2),
                (66, WHITE),
                (97, 0x00D6_D7DD),
                (148, 0x0048_484C),
            ],
        );
        let v = y.abs_diff(74) as f32 / 74.;
        let start = 181 + (156. * (1. - (1. - v * v).sqrt())) as usize;
        for x in [start, 1853] {
            c.fill(rect(x, 1184 + y, 411 - start, 1), light);
            c.fill(rect(x, 1184 + y, 4, 1), mix(light, INK, 3, 2));
        }
    }
}
const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "习语", "复合", "派生", "用法", "", "反查", "发音",
];
const QWERTY: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Q, "Q", "Ac"),
    (BbkKey::W, "W", "c"),
    (BbkKey::E, "E", "+/-"),
    (BbkKey::R, "R", "%"),
    (BbkKey::T, "T", "·"),
    (BbkKey::Y, "Y", "+"),
    (BbkKey::U, "U", "−"),
    (BbkKey::I, "I", "x"),
    (BbkKey::O, "O", "÷"),
    (BbkKey::P, "P", "="),
];
const QWERTY_X: [i32; 10] = [211, 414, 619, 826, 1032, 1237, 1444, 1649, 1853, 2052];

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
const ASDF_X: [i32; 9] = [307, 513, 721, 929, 1136, 1343, 1549, 1755, 1963];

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
const ZXCV_X: [i32; 10] = [209, 412, 620, 826, 1034, 1242, 1450, 1658, 1858, 2069];

fn captions(c: &mut Canvas) {
    for (word, x, w) in [("sin", 297, 45), ("cos", 504, 52), ("tan", 714, 51)] {
        print(c, word, x, 1738, 36, w, 2, WHITE);
        print(c, "−1", x + w / 2 + 10, 1721, 22, 22, 2, WHITE);
    }
    for (word, x, w) in [
        ("hyp", 923, 55),
        ("10", 1124, 40),
        ("e", 1329, 19),
        ("x", 1738, 20),
        ("x!", 1950, 38),
    ] {
        print(c, word, x, 1737, 36, w, 2, WHITE);
    }
    for (word, x) in [("x", 1153), ("x", 1350), ("2", 1760)] {
        print(c, word, x, 1721, 24, 17, 2, WHITE);
    }
    print(c, "x", 1522, 1729, 23, 14, 2, WHITE);
    c.poly(
        &[
            (1524, 1734),
            (1530, 1732),
            (1535, 1741),
            (1540, 1721),
            (1568, 1721),
            (1568, 1725),
            (1544, 1725),
            (1536, 1749),
            (1529, 1737),
        ],
        WHITE,
    );
    print(c, "Y", 1555, 1737, 22, 18, 2, WHITE);
    for (word, x, w) in [
        (")", 190, 12),
        (",", 402, 10),
        ("/", 1021, 16),
        ("?", 1233, 18),
        ("*", 1441, 23),
        ("Caps", 1851, 73),
        ("帮助", 2059, 69),
    ] {
        print(c, word, x, 1875, 34, w, 2, WHITE);
    }
    c.ellipse(608, 1876, 7, 7, WHITE);
    c.fill(rect(804, 1871, 31, 5), WHITE);
    c.ellipse_ring(1631, 1874, 11, 11, 5, WHITE);
    for x in [1647, 1663, 1674] {
        c.line(x, 1874, x + 3, 1863, 3, WHITE);
    }
}
fn keyboard(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    c.ellipse(211, 1539, 61, 61, INK);
    c.ellipse_vgrad(211, 1539, 50, 49, WHITE, 0x008A_898D);
    c.ellipse(211, 1536, 44, 43, 0x00DF_DFE1);
    c.ellipse_ring(211, 1535, 23, 23, 7, RED);
    c.fill(rect(201, 1504, 20, 22), 0x00DF_DFE1);
    c.line(211, 1512, 211, 1534, 4, RED);
    add_key(keys, OnOff, 211, 1539, 120, 120);
    let digits = [Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9, Key0];
    for (i, x) in [393, 580, 767, 954, 1139, 1325, 1510, 1692, 1874, 2060]
        .into_iter()
        .enumerate()
    {
        for (d, color) in [(0, 0x0056_565B), (2, INK), (10, 0x0096_969A), (13, WHITE)] {
            c.rounded(
                rect(x - 78 + d, 1512 + d, 156 - 2 * d, 72 - 2 * d),
                35 - d,
                color,
            );
        }
        c.rounded_vgrad(rect(x - 63, 1527, 126, 43), 21, 0x00D2_D3D7, 0x00E3_E4E8);
        print(
            c,
            &((i + 1) % 10).to_string(),
            x as i32 - 33,
            1547,
            38,
            24,
            4,
            RED,
        );
        if !NUMBER_LABELS[i].is_empty() {
            print(c, NUMBER_LABELS[i], x as i32 + 13, 1547, 34, 72, 2, INK);
        }
        add_key(keys, digits[i], x as i32, 1548, 156, 72);
    }
    for (row, xs, y) in [
        (QWERTY.as_slice(), QWERTY_X.as_slice(), 1679),
        (ASDF.as_slice(), ASDF_X.as_slice(), 1821),
        (ZXCV.as_slice(), ZXCV_X.as_slice(), 1965),
    ] {
        for (&(code, word, sub), &x) in row.iter().zip(xs) {
            c.ellipse(x, y - 2, 81, 61, 0x005C_5C62);
            c.ellipse(x, y, 80, 60, 0x0008_0809);
            c.ellipse_vgrad(x, y - 2, 72, 52, 0x0053_545B, 0x000B_0A0D);
            c.ellipse_vgrad(x + 2, y - 4, 69, 48, 0x0037_373D, 0x0019_191B);
            add_key(keys, code, x, y, 160, 120);
            if code == Space {
                print(c, word, x, y - 20, 34, 73, 2, WHITE);
                italic(c, sub, x, y + 16, 32, 63, 3);
            } else if code == Ce || code == Input {
                print(c, word, x, y - 4, 36, 108, 2, WHITE);
            } else {
                let w = match word {
                    "I" => 20,
                    "M" | "W" => 53,
                    "J" => 33,
                    _ => 43,
                };
                let left = if sub.is_empty() {
                    x - 17
                } else if word == "I" {
                    x - 23
                } else {
                    x - 26
                };
                italic(c, word, left, y - 6, 60, w, 5);
                match sub {
                    "" => {}
                    "÷" => {
                        c.ellipse(x + 32, y - 10, 5, 5, WHITE);
                        c.fill(rect((x + 13) as usize, y as usize, 32, 7), WHITE);
                        c.ellipse(x + 26, y + 17, 5, 5, WHITE);
                    }
                    "·" => c.ellipse(x + 31, y, 8, 8, WHITE),
                    "√" => c.poly(
                        &[
                            (x + 12, y + 7),
                            (x + 19, y + 4),
                            (x + 26, y + 10),
                            (x + 34, y - 8),
                            (x + 55, y - 8),
                            (x + 55, y - 1),
                            (x + 39, y - 1),
                            (x + 30, y + 18),
                            (x + 25, y + 18),
                        ],
                        WHITE,
                    ),
                    "xʸ" => {
                        italic(c, "x", x + 20, y + 9, 38, 26, 5);
                        italic(c, "y", x + 44, y - 6, 24, 17, 3);
                    }
                    _ => {
                        let width = match sub {
                            "(" => 18,
                            "c" => 23,
                            "%" => 34,
                            "+" | "−" | "=" | "π" | "x" => 30,
                            _ => 49,
                        };
                        italic(
                            c,
                            sub,
                            x + 28,
                            y + 6,
                            if sub == "+/-" { 30 } else { 38 },
                            width,
                            if sub == "%" { 2 } else { 3 },
                        );
                    }
                }
            }
        }
    }
    captions(c);
}
fn button(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    c.ellipse(x, y, w + 4, h + 4, WHITE);
    c.ellipse(x, y, w, h, INK);
    c.ellipse_vgrad(x, y, w - 5, h - 5, 0x00C2_C3C7, 0x003D_3B3C);
    c.ellipse(x, y - 5, w - 12, h - 13, WHITE);
    c.ellipse_vgrad(x + 2, y - 4, w - 15, h - 16, 0x00D1_D1D6, 0x00B8_B9BD);
}
fn controls(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    for (x, word, code, w) in [
        (734, "目录", HomeMenu, 78),
        (1002, "新英汉", EcSw, 116),
        (1270, "现汉", Dlg, 80),
        (1545, "Shift", Zy, 107),
    ] {
        silver(c, word, x, 2078, w);
        let left = x as usize - 115;
        c.rounded(rect(left - 4, 2100, 238, 58), 20, WHITE);
        c.rounded(rect(left, 2104, 230, 50), 16, INK);
        c.rounded_vgrad(rect(left + 6, 2110, 218, 37), 10, WHITE, 0x0065_656A);
        // Allow for rounding to a single output pixel at 1x.
        add_key(keys, code, x, 2129, 230, 76);
    }
    silver(c, "RESET", 1894, 2088, 118);
    c.ellipse(1891, 2136, 22, 22, WHITE);
    c.ellipse(1891, 2135, 19, 19, INK);
    for (i, start) in [187, 214, 176, 136, 169].into_iter().enumerate() {
        for j in 0..6 {
            let x = start + j * 50;
            let y = 2211 + i as i32 * 61;
            for (r, ink) in [(10, WHITE), (8, INK)] {
                c.line(x - 6, y + 10, x + 6, y - 10, r, ink);
            }
        }
    }
    for (x, y, r, code, word, w) in [
        (898, 2297, 76, Exit, "Exit", 93),
        (1198, 2335, 119, Enter, "Enter", 149),
    ] {
        button(c, x, y, r, r + 3);
        print(c, word, x, y - 5, 60, w, 2, 0x003F_3E41);
        add_key(keys, code, x, y, r * 2, r * 2);
    }
    button(c, 1669, 2366, 213, 157);
    button(c, 2053, 2360, 72, 177);
    c.ellipse(1669, 2366, 56, 56, WHITE);
    c.ellipse_paint(1669, 2366, 54, 54, |u, v| {
        let glint = ((u * u - v * v).max(0) * 120 / (u * u + v * v + 1)) as u32;
        mix(0x0064_646B, WHITE, 170 - glint, glint)
    });
    // The centre and the separate Enter button use distinct preview contacts.
    add_key_code(keys, Enter, 0x80, 1669, 2366, 106, 106);
    for (x, y, dx, dy, code) in [
        (1669, 2266, 0, -1, Up),
        (1669, 2465, 0, 1, Down),
        (1529, 2365, -1, 0, Left),
        (1809, 2365, 1, 0, Right),
        (2053, 2261, 0, -1, PgUp),
        (2053, 2458, 0, 1, PgDn),
    ] {
        if dx == 0 && x == 2053 {
            for (offset, ink) in [(3, WHITE), (0, 0x0044_4243)] {
                c.poly(
                    &[
                        (x - 22, y - 13 * dy + offset),
                        (x, y + 26 * dy + offset),
                        (x + 22, y - 13 * dy + offset),
                        (x, y - 3 * dy + offset),
                    ],
                    ink,
                );
            }
            c.triangle(x, y + dy * 4, 14, (dx, dy), 0x00CC_CCD0);
        } else {
            c.triangle(x, y, 29, (dx, dy), WHITE);
            c.triangle(x, y - 2, 26, (dx, dy), 0x0044_4243);
            c.triangle(x, y, 18, (dx, dy), WHITE);
            c.triangle(x, y + 1, 15, (dx, dy), 0x00BD_BDC1);
        }
        add_key(keys, code, x, y, 100, 90);
    }
    silver(c, "修改", 1669, 2182, 85);
    silver(c, "查找", 1669, 2564, 85);
    for (x, top, base) in [(1419, "删", "除"), (1925, "插", "入")] {
        silver(c, top, x, 2333, 37);
        silver(c, base, x, 2377, 37);
    }
    c.rounded_vgrad(rect(1007, 2524, 257, 68), 34, 0x0082_8081, WHITE);
    c.rounded_vgrad(rect(1046, 2527, 176, 61), 5, INK, 0x0036_363A);
}
pub(super) fn draw(c: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(53);
    lid(c);
    case(c);
    keyboard(c, &mut keys);
    controls(c, &mut keys);
    keys
}
#[test]
fn preview_buttons_have_independent_highlights() {
    use crate::DeviceSkin;
    use bbkemu_core::model::MODEL_3289;
    let skin = DeviceSkin::code(&MODEL_3289, 4).unwrap();
    for (x, y, key) in [
        (2064, 1548, BbkKey::Key0),
        (1873, 1548, BbkKey::Key9),
        (1660, 1965, BbkKey::Space),
        (1669, 2266, BbkKey::Up),
        (1809, 2365, BbkKey::Right),
        (2054, 2458, BbkKey::PgDn),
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
