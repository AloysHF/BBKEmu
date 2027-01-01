//! Code-drawn BA757 shell in 1104 by 1380 reference coordinates.
use super::{add_key, add_key_code, mix, Canvas, KeyRegion, Rect};
use bbkemu_core::input::BbkKey;
pub(super) const SOURCE: (usize, usize) = (1104, 1380);
pub(super) const DEVICE: Rect = rect(0, 0, 1104, 1380);
pub(super) const GLASS: Rect = rect(218, 140, 665, 327);
pub(super) const COLOUR: bool = false;

const INK: u32 = 0x0014_1720;
const WHITE: u32 = 0x00F4_F7FF;
const BLUE: u32 = 0x0012_2040;

const fn rect(x: usize, y: usize, width: usize, height: usize) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn gradient(y: usize, stops: &[(usize, u32)]) -> u32 {
    for pair in stops.windows(2) {
        let (start, a) = pair[0];
        let (end, b) = pair[1];
        if y <= end {
            return mix(a, b, (end - y) as u32, (y - start) as u32);
        }
    }
    stops[stops.len() - 1].1
}

// Signed inset from the curved rim, including the rounded shoulders.
fn inset(dx: i32, dy: i32, r: i32) -> i32 {
    let u = (r - dx).max(0);
    let v = (r - dy).max(0);
    r - ((u * u + v * v) as f32).sqrt().round() as i32
}
fn shell(c: &mut Canvas) {
    for x in 0..1104 {
        let dx = (x - 552i32).abs();
        let crown = dx * dx / 11900;
        let gold = mix(
            0x00EF_C95F,
            0x00FA_DC75,
            dx as u32,
            (550 - dx).max(0) as u32,
        );
        for y in crown..683 {
            let side = 544 - dx;
            let d = inset(side, y - crown, 90).min(inset(side, 682 - y, 34));
            if d < 0 {
                continue;
            }

            let col = if y >= 646 && side > 21 {
                gradient(
                    (y - 646) as usize,
                    &[
                        (0, gold),
                        (3, INK),
                        (6, WHITE),
                        (15, 0x00C7_C6CB),
                        (21, 0x00E1_E0E3),
                        (27, 0x0069_666B),
                        (36, INK),
                    ],
                )
            } else {
                let depth = d + ((y - crown).clamp(0, 120) / 16);
                gradient(
                    depth as usize,
                    &[
                        (0, 0x0070_6E73),
                        (5, 0x00DE_DDE2),
                        (8, 0x00A4_A3A8),
                        (14, 0x00DC_DBE2),
                        (22, 0x00C9_C8CD),
                        (25, 0x0046_4347),
                        (29, 0x00B7_A18B),
                        (33, 0x0038_3028),
                        (36, gold),
                    ],
                )
            };
            c.put(x, y, if d < 3 { 0x0090_8D90 } else { col });
        }
        let foot = 1379 - dx * dx / 15200;
        for y in 683..foot {
            let side = 550 - dx - (y - 980i32).abs() / 62;
            let d = inset(side, foot - y, 85).min(inset(side, y - 683, 33));
            if d < 0 {
                continue;
            }
            let face = mix(
                0x00C8_C7CC,
                0x00B5_B4B8,
                (1380 - y) as u32,
                (y - 683) as u32,
            );
            c.put(
                x,
                y,
                gradient(
                    d as usize,
                    &[
                        (0, 0x0054_5254),
                        (6, 0x00A5_A4A8),
                        (10, 0x00CD_CCD2),
                        (13, 0x008B_898C),
                        (17, WHITE),
                        (20, face),
                    ],
                ),
            );
        }
    }
    c.rounded_vgrad(rect(518, 1315, 72, 38), 16, 0x0084_8187, WHITE);
    c.rounded_vgrad(rect(521, 1319, 66, 30), 14, 0x000E_0D12, 0x005E_5D61);
}
fn lid(c: &mut Canvas) {
    for x in 125..979 {
        let dx = (x - 552i32).abs();
        for y in 66 + dx * dx / 11000..555 {
            let d = inset(427 - dx, y - 66 - dx * dx / 11000, 31).min(inset(427 - dx, 555 - y, 25));
            if d >= 0 {
                c.put(x, y, if d == 0 { 0x00D9_CE99 } else { 0x00A3_9B76 });
            }
        }
    }
    c.rounded_vgrad(rect(174, 99, 755, 435), 40, 0x00BE_B48F, 0x00B7_AF90);
    c.rounded_vgrad(rect(176, 101, 751, 430), 39, 0x0046_464A, 0x003E_3D40);
    c.rounded(GLASS, 20, 0x0011_1114);
    for y in 141..466 {
        let tone = gradient(
            (y - 141) as usize,
            &[
                (0, 0x0004_070A),
                (6, 0x0050_5D55),
                (13, 0x0081_9081),
                (25, 0x0093_A394),
                (324, 0x0091_A192),
            ],
        );
        for x in 220..882 {
            let d = inset((x - 220).min(881 - x), (y - 141).min(465 - y), 17);
            if d >= 0 {
                let shade = (10 - d).max(0) as u32;
                c.put(
                    x,
                    y,
                    mix(tone, 0x0035_413C, 110 - shade * shade, shade * shade),
                );
            }
        }
    }
    let line = 0x0073_6942;
    c.line(93, 89, 93, 553, 1, line);
    c.ellipse_ring(98, 296, 63, 74, 2, line);
    c.line(35, 295, 161, 295, 1, line);
    c.ellipse_arc(263, 343, 170, 224, 2, 98., 173., line);
    c.ellipse_ring(1009, 562, 16, 18, 2, line);
    c.line(987, 562, 1032, 562, 1, line);
    c.line(1009, 533, 1009, 590, 1, line);
    let cream = 0x00FA_F0BC;
    for (i, word) in ["同义", "反义", "拼音"].iter().enumerate() {
        let y = 183 + i as i32 * 40;
        c.ellipse(906, y, 15, 17, INK);
        c.ellipse(906, y, 13, 15, cream);
        label(c, &format!("F{}", i + 1), 906, y, 21, 20, INK);
        label(c, word, 951, y, 23, 39, INK);
    }
    for (i, x) in [331, 401, 469, 536, 606, 675, 746, 815].iter().enumerate() {
        c.text_centered_bold_stretched(&(i + 1).to_string(), *x, 496, 35, cream, 0., 0.95, 2, 1);
    }
    c.text_centered_bold_stretched("步步高", 133, 603, 34, BLUE, 0.22, 1.14, 4, 2);
    c.text_centered_bold_stretched("电子词典", 248, 606, 25, BLUE, 0.15, 0.88, 2, 1);
    label(c, "BA757", 989, 616, 26, 73, INK);
    for r in 1..18 {
        c.ellipse_alpha(552, 48, 21 + r, r, INK, 13);
    }
    c.rounded_vgrad(rect(520, 16, 64, 33), 4, 0x0085_8283, 0x0009_090A);
    chrome(c, 523, 20, 58, 23, 4);
}
fn chrome(c: &mut Canvas, x: usize, y: usize, w: usize, h: usize, r: usize) {
    c.rounded_paint(rect(x, y, w, h), r, |dy| {
        gradient(
            dy * 100 / h,
            &[
                (0, 0x0075_6F70),
                (15, 0x00E0_DFE2),
                (30, WHITE),
                (44, 0x00DB_DADD),
                (57, 0x0088_878A),
                (79, 0x00BC_BCC0),
                (98, 0x005D_5B5D),
            ],
        )
    });
}
fn hinge(c: &mut Canvas) {
    c.rounded(rect(59, 653, 984, 28), 9, INK);
    c.rounded_vgrad(rect(65, 654, 975, 23), 6, 0x00BC_BBC0, 0x00E2_E1E3);
    for (x, w, y, r) in [
        (66, 81, 660, 5),
        (144, 106, 656, 16),
        (342, 65, 657, 3),
        (405, 295, 651, 4),
        (698, 64, 657, 3),
        (854, 107, 656, 16),
        (959, 81, 660, 5),
    ] {
        c.rounded(rect(x - 2, y, w + 4, 702 - y), r, WHITE);
        c.rounded(rect(x, y, w, 699 - y), r, 0x0016_1416);
        chrome(c, x + 2, y + 3, w - 4, 693 - y, r);
    }
}
fn shaped_key<const N: usize>(c: &mut Canvas, x: i32, y: i32, points: [(i32, i32); N]) {
    for (scale, dy, top, bottom) in [
        (109, 0, 0x0081_8086, WHITE),
        (100, 0, 0x0016_1519, 0x0007_0709),
        (88, -1, 0x0047_474A, 0x0023_2326),
    ] {
        c.poly_vgrad(
            &points.map(|(u, v)| (x + u * scale / 100, y + dy + v * scale / 100)),
            top,
            bottom,
        );
    }
}
fn controls(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    label(c, "ON/OFF", 86, 742, 28, 91, INK);
    for (rx, ry, y, color) in [
        (32, 25, 802, WHITE),
        (29, 22, 801, 0x001A_3836),
        (26, 19, 800, 0x00DF_FFFB),
        (25, 18, 802, 0x0097_DACB),
    ] {
        c.ellipse_rotated(87, y, rx, ry, 0.86, color);
    }
    add_key(keys, BbkKey::OnOff, 87, 801, 50, 52);
    for (code, word, above, x) in [
        (BbkKey::EcSj, "英汉", "汉英", 191),
        (BbkKey::EcSw, "名片", "记事", 314),
        (BbkKey::HomeMenu, "计算", "换算", 436),
        (BbkKey::Ce, "提醒", "测验", 557),
        (BbkKey::Spk, "时间", "其它", 678),
        (BbkKey::Key1, "F1", "插入", 256),
        (BbkKey::Key2, "F2", "刪除", 378),
        (BbkKey::Key3, "F3", "查找", 502),
        (BbkKey::Key4, "F4", "修改", 624),
    ] {
        let function = word.starts_with('F');
        let y = if function { 895 } else { 798 };
        let (size, width, dy) = if function { (39, 42, 51) } else { (28, 48, 57) };
        if above == "刪除" {
            // The F2 legend uses the 冊 form of 刪, absent from the shared font.
            let left = x - 22;
            let top = y - dy - 10;
            for u in [0, 4, 8, 12, 16, 20] {
                let length = if u == 16 { 15 } else { 21 };
                c.fill(rect((left + u) as usize, top as usize, 2, length), INK);
            }
            for (u, v, w) in [(0, 0, 13), (-1, 9, 16), (9, 19, 4), (16, 19, 5)] {
                c.fill(rect((left + u) as usize, (top + v) as usize, w, 2), INK);
            }
            label(c, "除", x + 11, y - dy, 26, 22, INK);
        } else {
            label(c, above, x - 3, y - dy, 26, 46, INK);
        }
        key(c, x, y, 75, 65, 32);
        label(c, word, x, y - 2, size, width, WHITE);
        add_key(keys, code, x, y, 75, 65);
    }
    shaped_key(
        c,
        116,
        894,
        [
            (-44, -26),
            (-39, -32),
            (-18, -29),
            (0, -23),
            (18, -29),
            (39, -32),
            (44, -26),
            (44, 21),
            (40, 26),
            (22, 27),
            (0, 35),
            (-22, 27),
            (-40, 26),
            (-44, 21),
        ],
    );
    label(c, "课程", 116, 894, 26, 48, WHITE);
    add_key(keys, BbkKey::Dlg, 116, 894, 88, 59);
    label(c, "RESET", 917, 761, 23, 70, INK);
    c.ellipse_vgrad(920, 795, 18, 19, 0x0070_7074, WHITE);
    c.ellipse(920, 795, 14, 16, 0x0009_090C);
    c.ellipse_vgrad(920, 796, 11, 12, 0x001E_1E22, 0x004B_4A4F);
    add_key_code(keys, BbkKey::Ce, 0x80, 920, 795, 30, 32);
    for (code, x, y, dx, dy) in [
        (BbkKey::Up, 820, 803, 0, -1),
        (BbkKey::Down, 820, 904, 0, 1),
        (BbkKey::Left, 751, 854, -1, 0),
        (BbkKey::Right, 888, 854, 1, 0),
    ] {
        let rotate = |(u, v): (i32, i32)| (-u * dy - v * dx, u * dx - v * dy);
        let cap = [
            (-39, 6),
            (-3, -33),
            (3, -33),
            (39, 6),
            (39, 13),
            (22, 30),
            (-22, 30),
            (-39, 13),
        ];
        shaped_key(c, x, y, cap.map(rotate));
        let arrow = [
            (-16, -2),
            (0, -21),
            (16, -2),
            (12, 5),
            (4, -5),
            (4, 16),
            (-4, 16),
            (-4, -5),
            (-12, 5),
        ];
        c.poly(&arrow.map(rotate).map(|(u, v)| (x + u, y + v)), WHITE);
        add_key(keys, code, x, y, 62, 60);
    }
    for (code, y, sign) in [(BbkKey::PgUp, 813, 1), (BbkKey::PgDn, 894, -1)] {
        shaped_key(
            c,
            1008,
            y,
            [
                (-39, 24),
                (-5, -38),
                (0, -40),
                (5, -38),
                (39, 24),
                (37, 31),
                (-37, 31),
            ]
            .map(|(u, v)| (u, v * sign)),
        );
        for (w, h, ink) in [(21, 22, WHITE), (12, 12, INK)] {
            c.poly(
                &[
                    (1008, y - sign * h),
                    (1008 + w, y + sign * (h - 4)),
                    (1008, y + sign * 6),
                    (1008 - w, y + sign * (h - 4)),
                ],
                ink,
            );
        }
        add_key(keys, code, 1008, y, 62, 62);
    }
}
fn key(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, r: usize) {
    let area = |i: i32| {
        Rect::centered(
            x as usize,
            y as usize,
            (w - 2 * i) as usize,
            (h - 2 * i) as usize,
        )
    };
    c.rounded_vgrad(area(-2), r + 2, 0x008A_898E, WHITE);
    c.rounded_vgrad(area(0), r, 0x0017_161A, 0x0007_070A);
    c.rounded_paint(area(4), r - 4, |dy| {
        gradient(
            dy,
            &[
                (0, 0x005B_5B5F),
                (5, 0x0041_4145),
                (40, 0x002C_2C30),
                (h as usize - 9, 0x001E_1E21),
            ],
        )
    });
}
fn label(c: &mut Canvas, text: &str, x: i32, y: i32, size: u8, width: i32, ink: u32) {
    let stretch = width as f32 / Canvas::text_width(text, size) as f32;
    c.text_centered_stretched(text, x, y, size, ink, 0., stretch);
}
fn radical(c: &mut Canvas, x: i32, y: i32, ink: u32) {
    for (u, v, a, b) in [
        (0, 3, 3, -2),
        (3, -2, 8, 7),
        (8, 7, 14, -11),
        (14, -11, 28, -11),
    ] {
        c.line(x + u, y + v, x + a, y + b, 2, ink);
    }
}

fn keyboard(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (row, items) in ROWS.iter().enumerate() {
        let (y, w, h, xs) = match row {
            0 => (
                994,
                81,
                62,
                [90, 194, 297, 400, 503, 605, 707, 809, 910, 1012],
            ),
            1 => (
                1082,
                81,
                63,
                [91, 194, 298, 401, 503, 605, 707, 809, 911, 1013],
            ),
            2 => (
                1175,
                81,
                63,
                [91, 194, 298, 401, 504, 606, 708, 810, 912, 1014],
            ),
            _ => (
                1268,
                82,
                65,
                [90, 194, 297, 401, 504, 606, 709, 811, 913, 1015],
            ),
        };
        for (&x, &(code, main, sub, kind)) in xs.iter().zip(*items) {
            let y = y + if x < 250 {
                1
            } else if x > 450 {
                -1
            } else {
                0
            };
            key(c, x, y, w, h, 20);
            // Calculator keys share logical inputs but need separate preview highlights.
            let contact = match main {
                "+/-" => 0x81,
                "M-" => 0x82,
                "-" => 0x83,
                "增值税" => 0x84,
                "M+" => 0x85,
                "+" => 0x86,
                "▪" => 0x87,
                "中英数" => 0x88,
                _ => code as u8,
            };
            add_key_code(keys, code, contact, x, y, w, h);
            match kind {
                Exit | Zero | Space => {
                    let (first, last) = main.split_at(main.chars().next().unwrap().len_utf8());
                    let left = if kind == Space { x - 17 } else { x - 16 };
                    label(c, first, left, y - 11, 22, 19, WHITE);
                    label(c, last, left, y + 11, 22, 19, WHITE);
                    if kind == Exit {
                        label(c, sub, x + 15, y, 28, 30, WHITE);
                    }
                    if kind == Space {
                        label(c, sub, x + 14, y, 30, 17, WHITE);
                    }
                }
                Center => {
                    let (size, width) = match main {
                        "M+" | "M-" => (32, 39),
                        "+" | "-" => (44, 28),
                        "+/-" => (34, 48),
                        "求助" | "输入" => (30, 53),
                        _ => (28, 61),
                    };
                    label(c, main, x, y, size, width, WHITE);
                }
                Decimal => c.rounded_vgrad(
                    rect((x - 23) as usize, (y - 7) as usize, 10, 13),
                    1,
                    WHITE,
                    0x00B1_C4D6,
                ),
                _ => {
                    let offset = match main {
                        "C" => 23,
                        "W" | "I" => 19,
                        _ => 18,
                    };
                    if main == "I" {
                        c.fill(
                            rect((x - offset - 2) as usize, (y - 15) as usize, 4, 29),
                            WHITE,
                        );
                    } else {
                        label(
                            c,
                            main,
                            x - offset,
                            y - 1,
                            39,
                            if main == "W" { 27 } else { 24 },
                            WHITE,
                        );
                    }
                    match code {
                        BbkKey::D => {
                            label(c, "x", x + 9, y + 6, 29, 14, WHITE);
                            label(c, "y", x + 23, y - 5, 21, 12, WHITE);
                        }
                        BbkKey::F => radical(c, x + 1, y + 5, WHITE),
                        BbkKey::O => {
                            c.line(x + 5, y + 1, x + 23, y + 1, 2, WHITE);
                            for v in [-8, 10] {
                                c.ellipse(x + 14, y + v, 2, 3, WHITE);
                            }
                        }
                        BbkKey::L => label(c, "X", x + 13, y + 5, 27, 18, WHITE),
                        _ if kind != Digit => {
                            let (width, size) = match sub {
                                "sin" => (29, 28),
                                "cos" => (31, 28),
                                "tan" => (32, 28),
                                "1/X" => (32, 28),
                                "MC" | "MR" => (33, 28),
                                "log" => (30, 27),
                                "ln" => (17, 28),
                                "Exp" => (36, 26),
                                "(" => (11, 32),
                                "c" => (14, 30),
                                _ => (24, 34),
                            };
                            label(c, sub, x + 16, y + 4, size, width, WHITE);
                        }
                        _ => {}
                    }
                }
            }
            if matches!(kind, Digit | Zero | Decimal) {
                let u = x + 15;
                if kind == Zero {
                    c.rounded(
                        rect((u - 16) as usize, (y - 23) as usize, 32, 46),
                        7,
                        0x00BD_EAEB,
                    );
                    label(c, sub, u, y, 36, 16, INK);
                } else {
                    c.rounded(
                        rect((u - 2) as usize, (y - 24) as usize, 21, 46),
                        11,
                        0x00BE_EAED,
                    );
                    c.ellipse(u, y - 1, 18, 23, 0x00E9_FBFC);
                    c.ellipse_vgrad(u, y - 1, 16, 21, 0x00C7_EEF3, 0x00AF_E1E6);
                    if kind == Decimal {
                        c.ellipse(u, y, 6, 7, INK);
                    } else {
                        label(c, sub, u, y - 1, 36, 18, INK);
                    }
                }
            }
        }
    }
    captions(c);
}

fn captions(c: &mut Canvas) {
    for (word, x) in [("sin", 86), ("cos", 190), ("tan", 291)] {
        label(
            c,
            word,
            x,
            947,
            24,
            if word == "sin" { 26 } else { 32 },
            INK,
        );
        label(c, "-1", x + 26, 941, 16, 17, INK);
    }
    for (word, x, y, size, w) in [
        ("hyp", 398, 948, 25, 35),
        ("#", 909, 947, 25, 15),
        ("@", 1010, 949, 23, 21),
        ("10", 94, 1039, 20, 23),
        ("e", 196, 1039, 20, 12),
        ("x", 395, 1040, 20, 12),
        ("2", 405, 1034, 14, 8),
        (")", 99, 1130, 19, 7),
        ("X!", 198, 1128, 22, 19),
        ("SHIFT", 196, 1222, 22, 53),
        ("继续", 1013, 1130, 18, 37),
        ("?", 1011, 1039, 20, 11),
    ] {
        label(c, word, x, y, size, w, INK);
    }
    for (x, y) in [(109, 1035), (207, 1035), (283, 1035)] {
        label(c, "x", x, y, 15, 9, INK);
    }
    for (a, b, u, v) in [
        (289, 1040, 292, 1039),
        (292, 1039, 296, 1045),
        (296, 1045, 301, 1030),
        (301, 1030, 315, 1030),
    ] {
        c.line(a, b, u, v, 1, INK);
    }
    label(c, "y", 307, 1040, 15, 9, INK);
    for (dx, dy) in [(0, 8), (7, 4), (7, -4)] {
        c.line(912 - dx, 1038 - dy, 912 + dx, 1038 + dy, 1, INK);
    }
    c.ellipse_ring(285, 1125, 4, 4, 2, INK);
    for x in [297, 307, 313] {
        c.line(x, 1127, x + 3, 1122, 1, INK);
    }
}
/// Key contact, main legend, secondary legend and printing style.
#[derive(Clone, Copy, PartialEq)]
enum Print {
    Pair,
    Digit,
    Exit,
    Center,
    Zero,
    Decimal,
    Space,
}
use Print::*;

type Ent = (BbkKey, &'static str, &'static str, Print);

const ROWS: [&[Ent]; 4] = [
    &[
        (BbkKey::Q, "Q", "sin", Pair),
        (BbkKey::W, "W", "cos", Pair),
        (BbkKey::E, "E", "tan", Pair),
        (BbkKey::R, "R", "1/X", Pair),
        (BbkKey::T, "T", "7", Digit),
        (BbkKey::Y, "Y", "8", Digit),
        (BbkKey::U, "U", "9", Digit),
        (BbkKey::I, "I", "MC", Pair),
        (BbkKey::O, "O", "÷", Pair),
        (BbkKey::P, "P", "%", Pair),
    ],
    &[
        (BbkKey::A, "A", "log", Pair),
        (BbkKey::S, "S", "ln", Pair),
        (BbkKey::D, "D", "xʸ", Pair),
        (BbkKey::F, "F", "√", Pair),
        (BbkKey::G, "G", "4", Digit),
        (BbkKey::H, "H", "5", Digit),
        (BbkKey::J, "J", "6", Digit),
        (BbkKey::K, "K", "MR", Pair),
        (BbkKey::L, "L", "X", Pair),
        (BbkKey::PgUp, "+/-", "", Center),
    ],
    &[
        (BbkKey::Z, "Z", "(", Pair),
        (BbkKey::X, "X", "π", Pair),
        (BbkKey::C, "C", "Exp", Pair),
        (BbkKey::V, "V", "c", Pair),
        (BbkKey::B, "B", "1", Digit),
        (BbkKey::N, "N", "2", Digit),
        (BbkKey::M, "M", "3", Digit),
        (BbkKey::Up, "M-", "", Center),
        (BbkKey::PgUp, "-", "", Center),
        (BbkKey::Help, "增值税", "", Center),
    ],
    &[
        (BbkKey::Exit, "跳出", "AC", Exit),
        (BbkKey::EcSw, "中英数", "", Center),
        (BbkKey::Input, "输入法", "", Center),
        (BbkKey::Help, "求助", "", Center),
        (BbkKey::Key0, "符号", "0", Zero),
        (BbkKey::Space, "▪", "●", Decimal),
        (BbkKey::Space, "空格", "=", Space),
        (BbkKey::Down, "M+", "", Center),
        (BbkKey::Right, "+", "", Center),
        (BbkKey::Enter, "输入", "", Center),
    ],
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(58);
    shell(canvas);
    lid(canvas);
    hinge(canvas);
    controls(canvas, &mut keys);
    keyboard(canvas, &mut keys);
    keys
}
#[test]
fn preview_buttons_have_independent_highlights() {
    use crate::DeviceSkin;
    use bbkemu_core::model::MODEL_757;
    let skin = DeviceSkin::code(&MODEL_757, 4).unwrap();
    for (x, y, key) in [
        (1007, 810, BbkKey::PgUp),
        (1008, 898, BbkKey::PgDn),
        (401, 1267, BbkKey::Help),
        (708, 1267, BbkKey::Space),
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
    assert_eq!(codes.len(), 58);
}
