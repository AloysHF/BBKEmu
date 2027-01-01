//! Code-drawn BBK 3980 shell.
//!
//! Coordinates are measured on res/3980.png (2322x2568): a black clamshell
//! with a ribbed silver lid face around a 159x96 monochrome panel, printed
//! wordmarks and digits, a black hinge barrel with grey end caps, and a
//! silver deck with a speaker grid, black/red round command keys, a black
//! navigation cluster and four rows of white capsule keys.

use bbkemu_core::input::BbkKey;

use super::{add_key, mix, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2322, 2568);
pub(super) const DEVICE: Rect = Rect {
    x: 2,
    y: 2,
    width: 2318,
    height: 2563,
};
pub(super) const GLASS: Rect = Rect {
    x: 240,
    y: 179,
    width: 1842,
    height: 782,
};
pub(super) const COLOUR: bool = false;

const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "反义", "片语", "句型", "用法", "反查", "发音", "",
];
const NUMBER_X: [i32; 10] = [188, 408, 626, 843, 1056, 1271, 1486, 1705, 1923, 2140];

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
    (BbkKey::P, "P", ""),
];
const QWERTY_X: [i32; 10] = [188, 406, 624, 843, 1057, 1274, 1489, 1708, 1925, 2143];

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
const ASDF_X: [i32; 10] = [186, 410, 629, 844, 1059, 1277, 1493, 1711, 1928, 2144];

const ZXCV: [(BbkKey, &str, &str); 7] = [
    (BbkKey::Z, "Z", "Exp"),
    (BbkKey::X, "X", "("),
    (BbkKey::C, "C", ")"),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M−"),
    (BbkKey::N, "N", "Mc"),
    (BbkKey::M, "M", "MR"),
];
const ZXCV_X: [i32; 7] = [411, 630, 843, 1061, 1279, 1499, 1722];

const INK: u32 = 0x000A_090B;
const BLUE: u32 = 0x0007_215F;
const WHITE: u32 = 0x00FA_FAFA;
fn rect(x: usize, y: usize, width: usize, height: usize) -> Rect {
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
    if color != WHITE && (!(1200..=1800).contains(&y)) {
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

fn lid(c: &mut Canvas) {
    c.rounded(rect(3, 2, 2316, 1215), 54, 0x0009_090A);
    c.rounded_ring(rect(12, 13, 2298, 1195), 47, 4, 0x0060_6063);
    c.rounded_ring(rect(16, 17, 2290, 1187), 44, 5, 0x001E_1E22);
    c.rounded_ring(rect(55, 58, 2211, 1125), 24, 3, 0x004F_5051);
    c.rounded_vgrad(rect(67, 73, 2188, 1098), 26, 0x00D5_D5D7, 0x00CF_CFD2);
    c.rounded(rect(347, 1153, 1626, 71), 9, INK);
    c.rounded(rect(352, 1144, 1616, 73), 8, 0x00CF_CFD2);
    // Shallow horizontal ribs continue across the lowered centre lip.
    for i in 0..76 {
        let y = if i < 58 {
            83 + i * 153 / 10
        } else {
            970 + (i - 58) * 143 / 10
        };
        let x = if y >= 1165 { 370 } else { 126 };
        c.rounded_vgrad(rect(x, y, 2322 - 2 * x, 7), 3, 0x00A6_A7AB, 0x00BF_C0C3);
        c.rounded(rect(x, y + 8, 2322 - 2 * x, 4), 2, 0x00DB_DCDE);
    }
    for i in 0..18 {
        c.fill(
            rect(92, 73 + i, 2138, 1),
            mix(0x0058_595D, 0x00D6_D7D9, (17 - i) as u32, i as u32),
        );
        c.ellipse_alpha(1160, 82, 70 + i as i32 * 2, 10 + i as i32 * 3, INK, 11);
    }
    c.rounded(rect(1086, 14, 146, 68), 12, 0x0005_0605);
    c.rounded_vgrad(rect(1091, 16, 136, 22), 5, 0x0020_2022, 0x00AA_A9AB);
    c.rounded_vgrad(rect(1102, 48, 116, 10), 4, 0x0080_8080, INK);
    c.rounded(rect(232, 172, 1858, 796), 34, 0x00DA_DBDE);
    c.rounded(rect(237, 176, 1848, 788), 29, WHITE);
    c.rounded(GLASS, 25, 0x001A_211A);

    c.rounded_vgrad(rect(243, 183, 1836, 775), 22, 0x007B_8677, 0x0077_8175);
    // Fade the glass shadow inward, following the corner arcs.
    for inset in 0..30 {
        let tone = mix(
            0x004F_564C,
            0x0079_8376,
            ((30 - inset) * (30 - inset)) as u32,
            (inset * (60 - inset)) as u32,
        );
        let r = 22usize.saturating_sub(inset);
        let x = 243 + inset;
        let y = 183 + inset;
        let w = 1836 - 2 * inset;
        let h = 775 - 2 * inset;
        for u in [x, x + w - 1] {
            c.fill(rect(u, y + r, 1, h - 2 * r), tone);
        }
        for v in [y, y + h - 1] {
            c.fill(rect(x + r, v, w - 2 * r, 1), tone);
        }
    }
    for x in 0..22i32 {
        for y in 0..22i32 {
            let distance = ((x * x + y * y) as f32).sqrt();
            if distance <= 22. {
                for u in [265 - x, 2056 + x] {
                    for v in [205 - y, 935 + y] {
                        c.put(
                            u,
                            v,
                            mix(
                                0x004F_564C,
                                0x0079_8376,
                                distance as u32,
                                22 - distance as u32,
                            ),
                        );
                    }
                }
            }
        }
    }
    c.rounded(rect(1498, 98, 600, 48), 6, 0x00D5_D6D9);
    print(
        c,
        "Http://www.eebbk.com",
        1799,
        121,
        46,
        592,
        2,
        0.,
        0x0038_383B,
    );
    for i in 1..=9 {
        let x = 1161 + (i - 5) * 119;
        c.rounded(rect((x - 17) as usize, 984, 34, 46), 8, 0x00D9_DADD);
        text(c, &i.to_string(), x, 1008, 51, 28);
    }
    text(c, "朗文", 260, 1100, 56, 132);
    print(c, "3980", 392, 1104, 44, 103, 4, 0., 0x009A_120F);
    wordmark(c);
    for (word, x) in [("黄", 1831), ("冈", 1915), ("宝", 2001), ("典", 2086)] {
        print(c, word, x, 1086, 72, 77, 2, 0.08, INK);
    }
}

// Geometric lettering along the silver strip.
fn wordmark(c: &mut Canvas) {
    for (dx, dy, ink) in [
        (-3, 0, WHITE),
        (3, 0, WHITE),
        (0, -3, WHITE),
        (0, 3, WHITE),
        (0, 0, BLUE),
    ] {
        let mut stroke = |x: i32, outline: &[(i32, i32)]| {
            let points: Vec<_> = outline
                .iter()
                .map(|&(u, v)| (x + u + (80 - v) / 4 + dx, 1080 + v + dy))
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

fn base(c: &mut Canvas) {
    // Lower latch and rolled silver deck edge.
    c.rounded(rect(1045, 2480, 233, 84), 35, 0x0013_1316);
    c.rounded_ring(rect(1051, 2490, 221, 62), 29, 3, 0x004D_4C50);
    c.rounded_vgrad(rect(13, 1300, 2297, 1224), 53, 0x007F_7E80, 0x0037_3739);
    c.rounded(rect(20, 1312, 2283, 1192), 44, 0x00DC_DBDD);
    c.rounded(rect(25, 1318, 2273, 1180), 38, 0x0069_686B);
    c.rounded(rect(31, 1322, 2261, 1170), 31, 0x00E8_E7E9);
    c.rounded_vgrad(rect(35, 1327, 2253, 1161), 28, 0x00C0_BEC1, 0x00C4_C3C4);
    // Subtle crosshatching on the moulded silver plastic.
    for y in 1376..2476 {
        for x in (40 + y % 6..2280).step_by(6) {
            c.blend(x, y, WHITE, 22);
            c.blend(x + 2, y, INK, 9);
        }
    }
    c.rounded_vgrad(rect(343, 1335, 1635, 37), 4, 0x00DF_DDE0, 0x00C3_C1C3);
    c.fill(rect(716, 1340, 892, 5), WHITE);
    c.rounded(rect(1049, 2421, 222, 70), 33, WHITE);
    c.rounded(rect(1052, 2425, 216, 63), 30, 0x0019_191B);
    c.rounded_ring(rect(1073, 2434, 175, 46), 9, 3, 0x0059_5959);
    c.rounded_vgrad(rect(1077, 2438, 167, 38), 6, 0, 0x0014_1416);
    // Separately lit hinge knuckles.
    c.rounded(rect(26, 1215, 2270, 125), 18, 0);
    c.rounded_vgrad(rect(510, 1237, 1301, 70), 4, 0x0006_0708, 0x002B_2B2D);
    c.fill(rect(511, 1236, 1299, 3), 0x0065_6567);
    for x in [31, 1981] {
        c.rounded(rect(x, 1220, 310, 152), 20, 0x0003_0304);
        c.rounded_vgrad(rect(x + 10, 1234, 290, 116), 14, 0x001B_1A1D, 0x0007_0808);
        c.rounded_vgrad(rect(x + 13, 1241, 284, 10), 4, 0x003D_3C40, 0x009E_9DA2);
        c.rounded_vgrad(rect(x + 13, 1251, 284, 15), 4, 0x009E_9DA2, 0x000D_0D10);
    }
    for x in [338, 1811] {
        c.rounded_vgrad(rect(x, 1239, 170, 63), 8, 0x0022_2223, 0x000B_0C0B);
        c.rounded_vgrad(rect(x, 1244, 170, 14), 6, 0x0084_8084, 0x000A_0A0B);
    }
    for side in [-1, 1] {
        let x = if side < 0 { 345 } else { 1609 };
        c.fill(rect(x, 1356, 366, 4), 0x0061_6162);
        c.fill(rect(x, 1362, 366, 5), WHITE);
        let mut prev = (1161 + side * 462, 1344);
        for i in 1..=40 {
            let t = i as f32 / 40.;
            let x = 1161 + side * (462. - 340. * t + 124. * t * t) as i32;
            let y = 1344 + (125. * t + 228. * t * t) as i32;
            c.line(prev.0, prev.1, x, y, 8 - i / 6, 0x0075_7477);
            prev = (x, y);
        }
    }
    for (row, n) in [11, 11, 11, 9, 7, 5, 3].into_iter().enumerate() {
        for k in 0i32..n {
            let x = 1163 + ((k - n / 2) as f32 * 48.5).round() as i32;
            let y = 1408 + (row as i32 * 387 / 10);
            let radius = if (k - n / 2).abs() == 5 { 11 } else { 13 };
            c.ellipse(x, y, radius + 3, radius + 3, WHITE);
            c.ellipse(x, y, radius, radius, 0x0005_0506);
        }
    }
}
fn controls(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (code, word, x, y) in [
        (BbkKey::OnOff, "开关", 204, 1531),
        (BbkKey::Dlg, "双解", 423, 1529),
        (BbkKey::EcSw, "通讯", 643, 1529),
        (BbkKey::HomeMenu, "目录", 204, 1678),
        (BbkKey::Zy, "Shift", 424, 1677),
        (BbkKey::Input, "输入法", 645, 1677),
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
            if power { 0x00FF_7374 } else { 0x0061_6061 },
            INK,
        );
        c.ellipse_vgrad(
            x,
            y - 2,
            77,
            ry - 8,
            if power { 0x00D7_181B } else { 0x0020_2020 },
            if power { 0x00AB_1414 } else { 0x000D_0C0D },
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
            0.,
            WHITE,
        );
        add_key(keys, code, x, y, 170, 2 * ry);
    }
    for (word, x, y, w) in [
        ("汉英", 423, 1448, 87),
        ("游戏", 643, 1448, 87),
        ("中英符", 645, 1599, 126),
    ] {
        print(
            c,
            word,
            x,
            y,
            if word == "中英符" { 32 } else { 38 },
            w,
            2,
            0.,
            INK,
        );
    }
    // The four edit keys point inward, with the triangle printed in reverse.
    for (code, x, y, dx, dy) in [
        (BbkKey::Modify, 1762, 1463, 0, 1),
        (BbkKey::Search, 1765, 1687, 0, -1),
        (BbkKey::Del, 1634, 1574, 1, 0),
        (BbkKey::Insert, 1888, 1574, -1, 0),
        (BbkKey::Up, 2124, 1487, 0, -1),
        (BbkKey::Down, 2130, 1671, 0, 1),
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
            (0.94, -2, 0x0056_5456, 0x0009_0809),
            (0.89, 0, 0x000B_0B0C, 0x0004_0405),
            (0.82, 0, 0x0020_1F20, 0x000F_0F10),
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
                y - 36 * dy,
                43,
                95,
                2,
                0.,
                WHITE,
            );
            c.triangle(x, y + 16 * dy, 26, (0, -dy), WHITE);
        } else {
            let words = if dx > 0 {
                ["删", "除"]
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
        c.rounded_vgrad(bounds(-15, -20, -3), radius - 10, 0x0021_2122, INK);
    } else {
        c.rounded_vgrad(bounds(-12, -16, -5), radius - 8, WHITE, 0x00AC_ABAC);
        c.rounded_vgrad(bounds(-21, -27, -4), radius - 13, 0x00D8_D7D9, 0x00D1_D0D2);
    }
    add_key(keys, code, x, y, w, h);
}

fn captions(c: &mut Canvas) {
    for (word, x) in [("Sin", 183), ("Cos", 412), ("tan", 627)] {
        print(c, word, x, 2067, 42, 77, 3, 0., INK);
        text(c, "-1", x + 53, 2058, 25, 26);
    }
    print(c, "hyp", 850, 2067, 40, 82, 3, 0., INK);
    for (base, x, w, power) in [
        ("10", 1051, 57, "x"),
        ("e", 1274, 28, "x"),
        ("x", 1708, 28, "2"),
    ] {
        print(c, base, x, 2067, 41, w, 3, 0., INK);
        text(c, power, x + w / 2 + 10, 2056, 25, 18);
    }
    text(c, "x", 1469, 2058, 25, 17);
    for (a, b, u, v) in [
        (1478, 2066, 1481, 2066),
        (1481, 2066, 1487, 2080),
        (1487, 2080, 1495, 2052),
        (1495, 2052, 1523, 2052),
    ] {
        c.line(a, b, u, v, 3, INK);
    }
    text(c, "Y", 1509, 2073, 27, 23);
    print(c, "x!", 1926, 2067, 41, 49, 3, 0., INK);
    print(c, "Caps", 2140, 2067, 42, 118, 3, 0., INK);
    print(c, "帮助", 190, 2243, 41, 90, 2, 0., INK);
    c.ellipse_ring(394, 2238, 12, 12, 5, INK);
    for x in [414, 434, 445] {
        c.line(x, 2238, x + 4, 2227, 3, INK);
    }
    text(c, ",", 636, 2252, 54, 17);
    c.ellipse(847, 2246, 6, 6, INK);
    c.line(1049, 2241, 1076, 2241, 3, INK);
    text(c, "/", 1279, 2239, 46, 16);
    text(c, "?", 1496, 2239, 45, 28);
    for (dx, dy) in [(0, 14), (11, 6), (11, -6)] {
        c.line(1718 - dx, 2242 - dy, 1718 + dx, 2242 + dy, 3, INK);
    }
}

fn keyboard(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (i, &x) in NUMBER_X.iter().enumerate() {
        pill(c, keys, digit_key(i), x, 1841, 178, 101);
        let n = ((i + 1) % 10).to_string();
        print(
            c,
            &n,
            x - if i == 9 { 14 } else { 48 },
            1832,
            54,
            36,
            5,
            0.28,
            BLUE,
        );
        if i != 9 {
            print(c, NUMBER_LABELS[i], x + 15, 1834, 41, 87, 2, 0., INK);
        }
    }
    for (row, xs, y, h) in [
        (QWERTY.as_slice(), QWERTY_X.as_slice(), 1990, 103),
        (ASDF.as_slice(), ASDF_X.as_slice(), 2153, 107),
        (ZXCV.as_slice(), ZXCV_X.as_slice(), 2328, 107),
    ] {
        for (&(code, main, sub), &x) in row.iter().zip(xs) {
            pill(c, keys, code, x, y, if h == 103 { 177 } else { 182 }, h);
            if code == BbkKey::Space {
                text(c, "空格", x - 19, y - 6, 43, 89);
                text(c, "=", x + 47, y - 6, 52, 36);
                continue;
            }
            let offset = match main {
                "P" | "X" | "C" => 14,
                "W" => 26,
                "M" => 41,
                "B" | "N" | "Z" => 38,
                _ => 40,
            };
            let width = match main {
                "W" => 61,
                "I" => 20,
                "M" => 54,
                _ => 42,
            };
            print(
                c,
                main,
                x - offset,
                y - 8,
                61,
                width,
                7,
                0.31,
                if code == BbkKey::Z { BLUE } else { INK },
            );
            let u = x + match main {
                "X" | "C" => 39,
                "W" | "M" => 34,
                "N" | "B" => 31,
                _ => 26,
            };
            match sub {
                "" => {}
                "×" => {
                    for sign in [-1, 1] {
                        c.line(u - 11, y - 3 - 13 * sign, u + 11, y - 3 + 13 * sign, 3, INK);
                    }
                }
                "÷" => {
                    c.line(u - 15, y - 2, u + 15, y - 2, 3, INK);
                    for v in [-14, 10] {
                        c.ellipse(u, y + v, 4, 4, INK);
                    }
                }
                "·" => c.ellipse(u, y - 3, 7, 7, INK),
                "xʸ" => {
                    text(c, "x", u - 8, y - 3, 46, 26);
                    print(c, "y", u + 15, y - 17, 28, 15, 2, 0.25, INK);
                }
                "√" => {
                    for (a, b, r, t) in [
                        (-23, 0, -18, -3),
                        (-18, -3, -12, 12),
                        (-12, 12, -3, -19),
                        (-3, -19, 24, -19),
                    ] {
                        c.line(u + a, y + b, u + r, y + t, 3, INK);
                    }
                }
                _ => {
                    let w = match sub {
                        "Ac" => 56,
                        "c" => 26,
                        "+/-" => 56,
                        "sin" | "cos" | "tan" | "log" | "1/x" => 64,
                        "Exp" => 70,
                        "MR" => 64,
                        "(" | ")" => 18,
                        "ln" => 36,
                        "M+" | "M−" | "Mc" => 64,
                        _ => 39,
                    };
                    print(c, sub, u, y - 2, 42, w, 1, 0., INK);
                }
            }
        }
    }
    pill(c, keys, BbkKey::Exit, 184, 2329, 186, 108);
    print(c, "跳出", 184, 2323, 53, 111, 2, 0., WHITE);
    pill(c, keys, BbkKey::Enter, 2067, 2329, 343, 108);
    text(c, "输", 2007, 2322, 49, 52);
    text(c, "入", 2139, 2322, 49, 52);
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
    use bbkemu_core::model::MODEL_3980;
    for scale in [1, 4, 8] {
        let skin = DeviceSkin::code(&MODEL_3980, scale).unwrap();
        for (x, key) in [
            (184, BbkKey::Exit),
            (411, BbkKey::Z),
            (630, BbkKey::X),
            (843, BbkKey::C),
            (1061, BbkKey::V),
            (1279, BbkKey::B),
            (1499, BbkKey::N),
            (1722, BbkKey::M),
            (2007, BbkKey::Enter),
            (2139, BbkKey::Enter),
        ] {
            assert_eq!(
                skin.hit_test(skin.scale_x(x), skin.scale_y(2326)),
                Some(key),
                "{scale}x at {x}"
            );
        }
    }
}
