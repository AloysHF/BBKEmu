//! Code-drawn BBK 3680 shell.
//!
//! Coordinates are measured on res/3680.png (2292x2530): a navy clamshell
//! with a silver lid face around a dark 159x96 monochrome panel, a navy band
//! carrying the brand and model, a dark hinge barrel, and a silver deck with
//! a speaker grid, blue/red round command keys, a blue navigation cluster and
//! four rows of white capsule keys.

use bbkemu_core::input::BbkKey;

use super::{add_key, mix, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2292, 2530);
pub(super) const DEVICE: Rect = rect(0, 0, 2292, 2530);
pub(super) const GLASS: Rect = rect(317, 185, 1659, 714);
pub(super) const COLOUR: bool = false;
const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "反义", "片语", "句型", "用法", "反查", "发音", "",
];
const NUMBER_X: [i32; 10] = [174, 392, 611, 829, 1042, 1256, 1472, 1688, 1903, 2122];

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
    (BbkKey::P, "P", ""),
];
const QWERTY_X: [i32; 10] = [168, 390, 611, 829, 1045, 1260, 1474, 1691, 1911, 2130];

const ASDF: [(BbkKey, &str, &str); 10] = [
    (BbkKey::A, "A", "sin"),
    (BbkKey::S, "S", "cos"),
    (BbkKey::D, "D", "tan"),
    (BbkKey::F, "F", "1/x"),
    (BbkKey::G, "G", "log"),
    (BbkKey::H, "H", "ln"),
    (BbkKey::J, "J", "xʸ"),
    (BbkKey::K, "K", "√"),
    (BbkKey::L, "L", "π"),
    (BbkKey::Space, "空格", "="),
];
const ASDF_X: [i32; 10] = [167, 391, 612, 830, 1043, 1260, 1476, 1693, 1912, 2133];

const ZXCV: [(BbkKey, &str, &str); 7] = [
    (BbkKey::Z, "Z", "Exp"),
    (BbkKey::X, "X", "("),
    (BbkKey::C, "C", ")"),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M−"),
    (BbkKey::N, "N", "Mc"),
    (BbkKey::M, "M", "MR"),
];
const ZXCV_X: [i32; 7] = [393, 612, 828, 1042, 1257, 1475, 1700];

const INK: u32 = 0x000A_090B;
const BLUE: u32 = 0x0004_2885;
const WHITE: u32 = 0x00FA_FAFA;
const fn rect(x: usize, y: usize, width: usize, height: usize) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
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
    // Light key printing and the lid lettering have a narrow white keyline.
    if color != WHITE && !(1000..=1700).contains(&y) {
        let rim = if y < 1200 { 3 } else { 2 };
        for (dx, dy) in [(-rim, 0), (rim, 0), (0, rim), (0, -rim)] {
            c.text_centered_bold_stretched(
                word,
                x + dx,
                y + dy,
                size,
                WHITE,
                slant,
                stretch,
                weight,
                2,
            );
        }
    }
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
fn lid(c: &mut Canvas) {
    c.rounded_vgrad(rect(1, 2, 2290, 1212), 54, 0x000C_1B40, 0x0005_0B1B);
    c.rounded_vgrad(rect(5, 6, 2282, 1198), 52, 0x0014_254E, 0x000E_1D45);
    c.rounded_ring(rect(17, 17, 2259, 1139), 40, 3, 0x0048_5C87);
    c.rounded_vgrad(rect(20, 21, 2253, 1162), 39, 0x0013_224B, 0x000D_1C45);
    c.rounded(rect(53, 63, 2186, 1066), 16, 0x003D_507C);
    c.rounded(rect(55, 66, 2182, 1059), 14, 0x0005_0B1A);
    c.rounded(rect(61, 73, 2170, 1046), 12, 0x0014_2346);
    // The lower edge of the silver insert rises slightly in the centre.
    for x in 68..2226 {
        let dx = (x - 1146i32).abs() as f32 / 1080.;
        let end = 1002 + (60. * dx.powi(2) - 125. * dx.powi(6)).round() as i32;
        for y in 76..=end {
            let edge = inset((x - 68).min(2225 - x), y - 76, 17);
            if edge < 0 {
                continue;
            }
            let surface = mix(0x00E0_E0E3, 0x00D6_D8DD, (2226 - x) as u32, x as u32);
            let shade = (y - 76).min(2 * edge).max(0) as usize;
            let ink = if y >= end - 2 {
                WHITE
            } else {
                tone(
                    shade,
                    &[
                        (0, 0x003A_3B41),
                        (5, 0x009C_9DA3),
                        (13, 0x00C9_CBCF),
                        (27, surface),
                    ],
                )
            };
            c.put(x, y, ink);
        }
    }
    c.rounded_ring(rect(183, 117, 1928, 850), 115, 10, WHITE);
    c.rounded_ring(rect(186, 120, 1922, 843), 112, 5, 0x003E_4449);
    c.fill(rect(533, 944, 1233, 25), 0x00DA_DCE0);
    c.rounded(rect(300, 167, 1693, 748), 42, WHITE);
    c.rounded_vgrad(rect(303, 170, 1687, 741), 39, 0x0056_5C5B, 0x0069_6F6C);
    c.rounded_ring(rect(303, 170, 1687, 741), 39, 2, 0x002F_3434);
    c.rounded(GLASS, 24, 0x0015_1917);
    for y in 187..896 {
        let face = tone(
            (y - 187) as usize,
            &[
                (0, 0x0013_1915),
                (14, 0x0029_302A),
                (32, 0x0039_413C),
                (650, 0x0033_3D36),
                (708, 0x002D_3630),
            ],
        );
        for x in 320..1973 {
            let d = inset((x - 320).min(1972 - x), (y - 187).min(895 - y), 21);
            if d >= 0 {
                let w = (21 - d).max(0) as u32;
                c.put(x, y, mix(face, 0x0013_1B14, 580 - w * w, w * w));
            }
        }
    }
    // The address reads upwards as a single rotated line.
    let mut address = Canvas::new(534, 64, 0);
    print(
        &mut address,
        "http://www.eebbk.com",
        267,
        32,
        43,
        506,
        2,
        0.14,
        WHITE,
    );
    for y in 0..64 {
        for x in 0..534 {
            let alpha = address.pixels[y * 534 + x] & 255;
            c.blend(215 + y as i32, 819 - x as i32, INK, alpha);
        }
    }
    for (i, x) in [691, 810, 927, 1045, 1160, 1278, 1395, 1512, 1631]
        .into_iter()
        .enumerate()
    {
        print(c, &(i + 1).to_string(), x, 954, 53, 30, 2, 0.27, INK);
    }
    wordmark(c);
    print(c, "朗文", 1848, 1062, 45, 133, 3, 0.13, 0x00CC_CDD4);
    print(c, "3680", 2066, 1063, 55, 201, 3, 0.13, 0x00B6_BCC9);
    for r in 1..47 {
        c.ellipse_alpha(1149, 84, 55 + r, r, INK, 5);
    }
    c.rounded(rect(1077, 21, 149, 64), 14, 0x0004_0A19);
    c.rounded_paint(rect(1083, 25, 136, 49), 11, |v| {
        tone(
            v,
            &[
                (0, 0x003D_5689),
                (6, 0x000C_173B),
                (11, 0x00C0_D0FF),
                (16, 0x0011_2456),
                (34, 0x0018_2B58),
                (42, 0x0004_0716),
                (48, 0x0027_3461),
            ],
        )
    });
}
fn base(c: &mut Canvas) {
    c.rounded(rect(1025, 2463, 242, 65), 19, 0x0009_0A0B);
    c.rounded_vgrad(rect(1032, 2486, 228, 35), 13, 0x0039_383B, 0x0010_1013);
    c.rounded_vgrad(rect(7, 1269, 2277, 1222), 66, 0x006F_7276, 0x004F_4D52);
    c.rounded_vgrad(rect(12, 1277, 2267, 1204), 57, 0x00EA_EBED, 0x0094_9296);
    c.rounded_vgrad(rect(18, 1290, 2255, 1184), 49, 0x00DD_DEE1, 0x00D1_D1D5);
    c.rounded_vgrad(rect(1034, 2395, 223, 66), 31, 0x0066_666B, WHITE);
    c.rounded(rect(1039, 2401, 213, 53), 24, 0x00CF_CFD3);
    c.rounded(rect(1051, 2399, 189, 58), 9, INK);
    c.rounded_vgrad(rect(1061, 2407, 169, 44), 4, 0x0012_1212, 0x002C_2C2F);
    c.rounded(rect(23, 1200, 2245, 83), 15, 0x0008_0C12);
    c.rounded_paint(rect(326, 1209, 1642, 66), 6, |v| {
        tone(
            v,
            &[
                (0, 0x0003_0E2A),
                (9, 0x0090_9BC1),
                (14, 0x0009_1435),
                (46, 0x0020_2841),
                (53, INK),
                (65, 0x0040_4142),
            ],
        )
    });
    c.rounded_vgrad(rect(514, 1208, 364, 73), 5, 0x0009_0D13, 0x001B_1C20);
    for x in [325, 1789] {
        c.rounded(rect(x, 1200, 182, 65), 5, INK);
        c.rounded_paint(rect(x + 3, 1204, 176, 54), 3, |v| {
            tone(
                v,
                &[
                    (0, 0x003A_4B7D),
                    (10, 0x0091_9CB8),
                    (15, 0x0018_254C),
                    (45, 0x0009_1231),
                    (53, 0x0059_6077),
                ],
            )
        });
    }
    for x in [21, 1959] {
        c.rounded(rect(x, 1156, 312, 151), 24, 0x0003_0918);
        c.rounded_paint(rect(x + 5, 1177, 302, 123), 19, |v| {
            tone(
                v,
                &[
                    (0, 0x0005_0D22),
                    (20, 0x001B_294E),
                    (30, 0x008D_97B0),
                    (43, 0x001B_2A51),
                    (70, 0x000D_1734),
                    (104, 0x0020_2A46),
                    (120, 0x0002_081A),
                ],
            )
        });
    }
    for side in [-1, 1] {
        let start = 1146 + side * 484;
        let x = if side < 0 { 55 } else { start };
        c.fill(rect(x as usize, 1298, 607, 4), 0x0090_8E93);
        c.fill(rect(x as usize, 1303, 607, 5), WHITE);
        let mut prev = (start, 1300);
        for i in 1..=50 {
            let t = i as f32 / 50.;
            let x = start - side * (357. * t - 104. * t * t) as i32;
            let y = 1300 + (345. * t * t) as i32;
            c.line(prev.0, prev.1, x, y, 5 - i / 11, 0x009C_9B9F);
            prev = (x, y);
        }
    }
    for (row, n) in [11, 11, 11, 9, 7, 5, 3].into_iter().enumerate() {
        for k in 0i32..n {
            let x = 1144 + ((k - n / 2) as f32 * 49.8).round() as i32;
            let y = 1355 + row as i32 * 418 / 10;
            let r = if (k - n / 2).abs() == 5 { 12 } else { 13 };
            c.ellipse(x, y, r + 3, r + 3, WHITE);
            c.ellipse(x, y, r, r, 0x0005_0506);
        }
    }
}
fn wordmark(c: &mut Canvas) {
    for (dx, dy, ink) in [
        (-3, 0, 0x0006_1533),
        (3, 0, 0x0006_1533),
        (0, -3, 0x0006_1533),
        (0, 3, 0x0006_1533),
        (0, 0, 0x00DB_DACC),
    ] {
        let mut stroke = |x: i32, outline: &[(i32, i32)]| {
            let points: Vec<_> = outline
                .iter()
                .map(|&(u, v)| {
                    (
                        980 + (x - 971 + u + (80 - v) / 4) * 91 / 100 + dx,
                        1049 + v * 86 / 100 + dy,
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

fn controls(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (code, word, x, y) in [
        (BbkKey::OnOff, "开关", 186, 1481),
        (BbkKey::Dlg, "双解", 404, 1477),
        (BbkKey::EcSw, "通讯", 624, 1477),
        (BbkKey::HomeMenu, "目录", 185, 1629),
        (BbkKey::Zy, "Shift", 406, 1630),
        (BbkKey::Input, "输入法", 626, 1630),
    ] {
        let power = code == BbkKey::OnOff;
        let ry = if y < 1600 { 50 } else { 52 };
        c.ellipse_alpha(x, y + 5, 89, ry + 3, INK, 64);
        c.ellipse(x, y - 3, 86, ry + 1, WHITE);
        c.ellipse(x, y, 85, ry, if power { 0x006E_0A0E } else { 0 });
        c.ellipse_vgrad(
            x,
            y - 3,
            81,
            ry - 4,
            if power { 0x00FF_7374 } else { 0x0097_B7F9 },
            INK,
        );
        c.ellipse_vgrad(
            x,
            y - 2,
            77,
            ry - 8,
            if power { 0x00D7_181B } else { 0x0005_54D1 },
            if power { 0x00AB_1414 } else { 0x0000_38AB },
        );
        c.ellipse_arc(
            x,
            y - 2,
            78,
            ry - 7,
            3,
            226.,
            314.,
            if power { 0x00FD_5454 } else { 0x0051_90E8 },
        );
        print(
            c,
            word,
            x,
            y - 4,
            if word == "Shift" { 44 } else { 43 },
            match word {
                "输入法" => 131,
                "Shift" => 103,
                _ => 94,
            },
            2,
            if word == "Shift" { 0.17 } else { 0. },
            WHITE,
        );
        add_key(keys, code, x, y, 170, 2 * ry);
    }
    for (word, x, y, w) in [
        ("汉英", 404, 1386, 87),
        ("游戏", 625, 1386, 87),
        ("中英符", 627, 1556, 126),
    ] {
        print(
            c,
            word,
            x,
            y,
            if word == "中英符" { 38 } else { 39 },
            w,
            2,
            0.,
            INK,
        );
    }
    // The four edit keys point inward, with the triangle printed in reverse.
    for (code, x, y, dx, dy) in [
        (BbkKey::Modify, 1746, 1406, 0, 1),
        (BbkKey::Search, 1752, 1635, 0, -1),
        (BbkKey::Del, 1624, 1520, 1, 0),
        (BbkKey::Insert, 1869, 1519, -1, 0),
        (BbkKey::Up, 2102, 1429, 0, -1),
        (BbkKey::Down, 2104, 1616, 0, 1),
    ] {
        let outline = [
            (0, 68),
            (17, 65),
            (36, 54),
            (54, 34),
            (69, 9),
            (80, -24),
            (81, -41),
            (75, -53),
            (58, -61),
            (28, -64),
            (0, -65),
            (-28, -64),
            (-58, -61),
            (-75, -53),
            (-81, -41),
            (-80, -24),
            (-69, 9),
            (-54, 34),
            (-36, 54),
            (-17, 65),
        ];
        for (scale, off, top, bottom) in [
            (1.04, -2, WHITE, 0x0087_8586),
            (1., 0, 0, 0),
            (0.94, -2, 0x008F_BAF8, 0x0004_1023),
            (0.91, 0, 0x0006_388A, 0x0002_194C),
            (0.88, 0, 0x0005_52CE, 0x0000_3AB0),
        ] {
            let points = outline.map(|(a, b)| {
                let u = (a as f32 * scale * if dx == 0 { 1. } else { 1.12 }) as i32;
                let v = (b as f32 * scale * if dx == 0 { 1. } else { 1.22 }) as i32;
                (x + dx * v + dy * u, y + dy * v + dx * u + off)
            });
            c.poly_vgrad(&points, top, bottom);
        }
        if matches!(code, BbkKey::Up | BbkKey::Down) {
            c.poly(
                &[
                    (-29, -20),
                    (-4, 20),
                    (4, 20),
                    (29, -20),
                    (17, -20),
                    (0, 5),
                    (-17, -20),
                ]
                .map(|(u, v)| (x + u, y + v * dy)),
                WHITE,
            );
        } else if dx == 0 {
            print(
                c,
                if dy > 0 { "修改" } else { "查找" },
                x,
                y - 33 * dy,
                43,
                95,
                2,
                0.,
                WHITE,
            );
            c.triangle(x, y + 20 * dy, 25, (0, -dy), WHITE);
        } else {
            let words = if dx > 0 {
                ["刪", "除"]
            } else {
                ["插", "入"]
            };
            print(c, words[0], x - 27 * dx, y - 31, 43, 43, 2, 0., WHITE);
            print(c, words[1], x - 27 * dx, y + 17, 43, 43, 2, 0., WHITE);
            c.triangle(x + 24 * dx, y - 4, 26, (-dx, 0), WHITE);
        }
        // Keep the rectangular hit areas inside the curved shoulders at low scales.
        let (width, height) = match code {
            BbkKey::Up | BbkKey::Down => (158, 138),
            BbkKey::Modify | BbkKey::Search => (144, 116),
            _ => (136, 126),
        };
        add_key(keys, code, x, y, width, height);
    }
}

// A recessed socket with a bright upper bevel and a deep black lower edge.
fn pill(c: &mut Canvas, keys: &mut Vec<KeyRegion>, code: BbkKey, x: i32, y: i32, w: i32, h: i32) {
    let bounds = |dw: i32, dh: i32, dy: i32| {
        Rect::centered(
            x as usize,
            (y + dy) as usize,
            (w + dw) as usize,
            (h + dh) as usize,
        )
    };
    let radius = h as usize / 2;
    c.rounded_vgrad(bounds(8, 10, 1), radius + 5, WHITE, 0x0096_9397);
    c.rounded(bounds(0, 0, 0), radius, 0x0004_0304);
    c.rounded_vgrad(bounds(-8, -9, -2), radius - 5, 0x0080_8080, 0x0011_1011);
    if code == BbkKey::Exit {
        c.rounded_vgrad(bounds(-12, -16, -3), radius - 8, 0x0009_58D9, 0x0002_32A2);
    } else {
        c.rounded_vgrad(bounds(-11, -14, -3), radius - 7, WHITE, 0x00B7_B6B8);
        c.rounded_vgrad(bounds(-19, -24, -3), radius - 12, 0x00E7_E6E8, 0x00D9_D8DA);
    }
    add_key(keys, code, x, y, w, h);
}

fn captions(c: &mut Canvas) {
    for (word, x) in [("Sin", 155), ("Cos", 379), ("tan", 595)] {
        print(c, word, x, 2029, 40, 75, 3, 0., INK);
        text(c, "-1", x + 57, 2019, 24, 26);
    }
    print(c, "hyp", 831, 2028, 40, 82, 3, 0., INK);
    for (base, x, w, power) in [
        ("10", 1032, 57, "x"),
        ("e", 1255, 28, "x"),
        ("x", 1689, 28, "2"),
    ] {
        print(c, base, x, 2026, 41, w, 3, 0., INK);
        text(c, power, x + w / 2 + 10, 2018, 24, 18);
    }
    text(c, "x", 1448, 2019, 24, 17);
    for (a, b, u, v) in [
        (1459, 2025, 1462, 2025),
        (1462, 2025, 1468, 2039),
        (1468, 2039, 1476, 2011),
        (1476, 2011, 1510, 2011),
    ] {
        c.line(a, b, u, v, 3, INK);
    }
    text(c, "Y", 1495, 2032, 24, 20);
    print(c, "x!", 1907, 2026, 41, 49, 3, 0., INK);
    print(c, "Caps", 2121, 2026, 42, 99, 3, 0., INK);
    print(c, "帮助", 171, 2208, 41, 90, 2, 0., INK);
    c.ellipse_ring(375, 2203, 12, 12, 5, INK);
    for x in [395, 415, 426] {
        c.line(x, 2203, x + 4, 2192, 3, INK);
    }
    text(c, ",", 617, 2217, 54, 17);
    c.ellipse(828, 2211, 6, 6, INK);
    c.line(1030, 2206, 1057, 2206, 3, INK);
    text(c, "/", 1260, 2204, 46, 16);
    text(c, "?", 1477, 2204, 45, 28);
    for (dx, dy) in [(0, 14), (11, 6), (11, -6)] {
        c.line(1699 - dx, 2207 - dy, 1699 + dx, 2207 + dy, 3, INK);
    }
}

fn keyboard(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (i, &x) in NUMBER_X.iter().enumerate() {
        pill(c, keys, digit_key(i), x, 1796, 179, 102);
        let n = ((i + 1) % 10).to_string();
        print(
            c,
            &n,
            x - if i == 9 { 14 } else { 48 },
            1790,
            54,
            36,
            5,
            0.28,
            BLUE,
        );
        if i != 9 {
            print(c, NUMBER_LABELS[i], x + 15, 1791, 41, 87, 2, 0., INK);
        }
    }
    for (row, xs, y, h) in [
        (QWERTY.as_slice(), QWERTY_X.as_slice(), 1947, 104),
        (ASDF.as_slice(), ASDF_X.as_slice(), 2111, 106),
        (ZXCV.as_slice(), ZXCV_X.as_slice(), 2295, 106),
    ] {
        for (&(code, main, sub), &x) in row.iter().zip(xs) {
            pill(
                c,
                keys,
                code,
                x,
                y,
                if x < 420 || code == BbkKey::Space {
                    180
                } else if code == BbkKey::M {
                    185
                } else {
                    177
                },
                h,
            );
            if code == BbkKey::Space {
                text(c, "空格", x - 19, y - 6, 43, 89);
                print(c, "=", x + 49, y - 5, 49, 30, 3, 0., BLUE);
                continue;
            }
            let offset = match main {
                "W" => 25,
                "P" | "X" | "C" | "I" | "Q" | "R" | "T" | "Y" | "U" | "O" | "K" | "L" => 24,
                _ => 40,
            };
            let width = match main {
                "W" => 61,
                "I" => 20,
                "M" => 54,
                _ => 42,
            };
            print(c, main, x - offset, y - 6, 63, width, 7, 0.27, INK);
            let u = x + match main {
                "Q" | "E" | "X" | "C" | "W" | "R" | "T" | "Y" | "U" | "I" | "O" | "K" | "L" => 38,
                _ => 26,
            };
            match sub {
                "" => {}
                "÷" => {
                    c.line(u - 15, y - 2, u + 15, y - 2, 3, BLUE);
                    for v in [-14, 10] {
                        c.ellipse(u, y + v, 4, 4, BLUE);
                    }
                }
                "·" => c.ellipse(u, y - 3, 7, 7, INK),
                "xʸ" => {
                    print(c, "x", u - 8, y - 1, 44, 25, 3, 0., BLUE);
                    print(c, "y", u + 15, y - 17, 28, 15, 2, 0.25, BLUE);
                }
                "√" => {
                    for (a, b, r, t) in [
                        (-23, 0, -18, -3),
                        (-18, -3, -12, 12),
                        (-12, 12, -3, -19),
                        (-3, -19, 24, -19),
                    ] {
                        c.line(u + a, y + b, u + r, y + t, 3, BLUE);
                    }
                }
                _ => {
                    let w = match sub {
                        "Ac" => 56,
                        "c" => 27,
                        "x" => 32,
                        "+/-" => 56,
                        "sin" | "cos" | "tan" | "log" | "1/x" => 64,
                        "Exp" => 70,
                        "MR" => 64,
                        "(" | ")" => 18,
                        "ln" => 36,
                        "M+" | "M−" | "Mc" => 64,
                        _ => 39,
                    };
                    print(c, sub, u, y - 1, 42, w, 2, 0., BLUE);
                }
            }
        }
    }
    pill(c, keys, BbkKey::Exit, 169, 2296, 186, 108);
    print(c, "跳出", 169, 2291, 53, 111, 2, 0., WHITE);
    pill(c, keys, BbkKey::Enter, 2042, 2296, 357, 108);
    text(c, "输", 1973, 2291, 49, 52);
    text(c, "入", 2117, 2291, 49, 52);
    captions(c);
}

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(51);
    lid(canvas);
    base(canvas);
    controls(canvas, &mut keys);
    keyboard(canvas, &mut keys);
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
fn bottom_row_contacts_match_the_printed_keys() {
    use crate::DeviceSkin;
    use bbkemu_core::model::MODEL_3680;
    for scale in [1, 4, 8] {
        let skin = DeviceSkin::code(&MODEL_3680, scale).unwrap();
        for (x, key) in [
            (170, BbkKey::Exit),
            (393, BbkKey::Z),
            (609, BbkKey::X),
            (826, BbkKey::C),
            (1040, BbkKey::V),
            (1259, BbkKey::B),
            (1472, BbkKey::N),
            (1694, BbkKey::M),
            (1973, BbkKey::Enter),
            (2173, BbkKey::Enter),
        ] {
            assert_eq!(
                skin.hit_test(skin.scale_x(x), skin.scale_y(2296)),
                Some(key),
                "{scale}x at {x}"
            );
        }
    }
}
