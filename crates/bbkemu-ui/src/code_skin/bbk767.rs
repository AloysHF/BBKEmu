//! Code-drawn BA767 shell, measured in the 1105 by 1361 reference space.

use super::{add_key, add_key_code, mix, Canvas, KeyRegion, Rect};
use bbkemu_core::input::BbkKey;

pub(super) const SOURCE: (usize, usize) = (1105, 1361);
pub(super) const DEVICE: Rect = rect(0, 0, 1105, 1361);
pub(super) const GLASS: Rect = rect(200, 133, 669, 352);
pub(super) const COLOUR: bool = false;

const BLACK: u32 = 0x0008_080A;
const WHITE: u32 = 0x00F9_F9FA;
const BLUE: u32 = 0x0007_4180;
const GOLD: u32 = 0x00FF_E773;
const PINK: u32 = 0x00F3_A1B8;
const GREY: u32 = 0x0055_555D;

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
fn label(c: &mut Canvas, word: &str, x: i32, y: i32, size: u8, width: i32, ink: u32) {
    c.text_centered_stretched(
        word,
        x,
        y,
        size,
        ink,
        0.,
        width as f32 / Canvas::text_width(word, size) as f32,
    );
}
fn italic(c: &mut Canvas, word: &str, x: i32, y: i32, size: u8, width: i32, ink: u32) {
    c.text_centered_stretched(
        word,
        x - 2,
        y,
        size,
        ink,
        0.18,
        width as f32 / Canvas::text_width(word, size) as f32,
    );
}
// Distance from the rounded shoulder where two edges meet.
fn inset(x: i32, y: i32, r: i32) -> i32 {
    let u = (r - x).max(0);
    let v = (r - y).max(0);
    r - ((u * u + v * v) as f32).sqrt().round() as i32
}
fn case(c: &mut Canvas) {
    for x in 0..1105 {
        let dx = (552i32 - x).abs();
        let crown = dx * dx / 35000;
        let side = 546 - dx;
        for y in crown..673 {
            let d = inset(side, y - crown, 91).min(inset(side, 672 - y, 31));
            if d < 0 {
                continue;
            }
            let bottom = 632 + (309 - dx).clamp(0, 13);
            let depth = inset(side, y - crown, 91).min(26 + bottom - y);
            let panel = mix(0x00E5_E2DF, 0x00DC_D9D5, (650 - y).max(0) as u32, y as u32);
            let rim = mix(0x0033_7897, 0x0016_526E, (650 - y).max(0) as u32, y as u32);
            let col = if depth < 0 {
                tone(
                    (y - 632).max(0) as usize,
                    &[
                        (0, 0x0067_A3B8),
                        (12, 0x0021_5973),
                        (17, 0x0011_445C),
                        (20, 0x0002_1D2A),
                        (25, 0x0010_394E),
                        (40, BLACK),
                    ],
                )
            } else {
                tone(
                    depth as usize,
                    &[
                        (0, 0x0009_2D42),
                        (3, 0x003D_839C),
                        (5, 0x0068_A2BC),
                        (8, rim),
                        (21, rim),
                        (23, 0x0004_2431),
                        (26, 0x0007_1219),
                        (28, 0x0070_6D68),
                        (31, panel),
                    ],
                )
            };
            c.put(x, y, col);
        }
        let foot = 1360 - dx * dx / 24000;
        let side = 552 - dx;
        for y in 673..=foot {
            let d = inset(side, y - 673, 35).min(inset(side, foot - y, 93));
            if d < 0 {
                continue;
            }
            let face = mix(
                0x00E7_E6E6,
                0x00C6_C5C6,
                (1360 - y) as u32,
                (y - 673) as u32,
            );
            let base = mix(
                face,
                0x00A7_A5A7,
                (1850 - x) as u32,
                (x - 460).max(0) as u32 / 3,
            );
            let col = if y < 690 {
                tone(
                    (y - 673) as usize,
                    &[(0, WHITE), (5, 0x00B1_B0B1), (16, 0x0061_6061)],
                )
            } else if d < 3 {
                0x0086_8181
            } else {
                base
            };
            c.put(x, y, col);
        }
    }
    c.rounded(rect(517, 1303, 71, 36), 4, WHITE);
    c.rounded_paint(rect(519, 1304, 67, 33), 3, |v| {
        tone(
            v,
            &[
                (0, BLACK),
                (9, 0x0036_373A),
                (16, 0x004B_4D51),
                (19, BLACK),
                (32, 0x001C_1D1F),
            ],
        )
    });
}
fn hinge(c: &mut Canvas) {
    for r in 2..27 {
        c.ellipse_alpha(552, 45, 20 + r, r, BLACK, 7);
    }
    c.rounded(rect(519, 6, 66, 39), 6, 0x0003_1720);
    c.rounded_paint(rect(522, 8, 60, 34), 5, |v| {
        tone(
            v,
            &[
                (0, 0x0037_6D88),
                (5, 0x0003_293D),
                (10, 0x0076_B0CB),
                (17, 0x0008_3247),
                (27, 0x0007_171F),
                (33, 0x0014_3543),
            ],
        )
    });
    c.fill(rect(105, 645, 894, 45), 0x0006_161F);
    for x in [226, 716] {
        c.fill(rect(x, 649, 162, 16), 0x001C_5974);
        c.fill(rect(x, 673, 162, 14), 0x0035_7796);
    }
    for (x, w, y) in [
        (65, 75, 646),
        (137, 104, 644),
        (863, 103, 644),
        (964, 75, 646),
    ] {
        c.rounded(rect(x, y, w, 692 - y), 11, 0x0004_131B);
        c.rounded_paint(rect(x + 3, y + 3, w - 6, 686 - y), 9, |v| {
            tone(
                v,
                &[
                    (0, 0x0002_1E2E),
                    (6, 0x0018_4D67),
                    (14, 0x0056_99B8),
                    (18, 0x0064_ADCB),
                    (23, 0x000B_3C54),
                    (32, 0x0003_1521),
                    (39, 0x0012_374A),
                ],
            )
        });
    }
    c.fill(rect(385, 645, 334, 49), BLACK);
    c.rounded_paint(rect(391, 646, 321, 48), 3, |v| {
        tone(
            v,
            &[
                (0, 0x006D_6967),
                (7, 0x00C7_C5C3),
                (16, WHITE),
                (22, 0x00EA_E8E7),
                (29, 0x007A_7574),
                (36, 0x005E_5957),
                (47, 0x00B7_B3B2),
            ],
        )
    });
}

fn dictionary(c: &mut Canvas) {
    let red = 0x00DC_0006;
    c.poly(
        &[(901, 425), (1020, 440), (997, 589), (890, 573), (884, 560)],
        red,
    );
    c.poly(
        &[(902, 423), (1018, 442), (995, 586), (893, 571), (887, 560)],
        0x00EC_EAEA,
    );
    c.line(990, 574, 995, 585, 1, 0x00BA_8682);
    // Draw the lettering and ribbon together in the tilted cover's coordinates.
    let mut cover = Canvas::new(112, 146, WHITE);
    cover.fill(rect(4, 4, 104, 138), red);
    cover.fill(rect(13, 15, 86, 1), WHITE);
    cover.fill(rect(5, 20, 102, 2), WHITE);
    label(&mut cover, "汉英双解", 56, 31, 13, 50, WHITE);
    cover.text_centered_bold_stretched("新华字典", 56, 50, 19, WHITE, 0., 1., 2, 1);
    cover.fill(rect(36, 64, 34, 1), WHITE);
    cover.fill(rect(29, 71, 54, 1), WHITE);
    cover.triangle(56, 68, 3, (0, 1), GOLD);
    label(&mut cover, "(下)", 56, 82, 12, 21, WHITE);
    for x in 4..108 {
        let t = (x - 4) as f32 / 104.;
        let wave = (t * std::f32::consts::PI).sin();
        let mut end = 125;
        for (h, color) in [
            (115. - 5. * wave, 0x00F3_3500),
            (107. - 3. * wave, 0x00FF_9400),
            (98. + 4. * wave - 16. * t.powi(4), 0x00FF_C500),
        ] {
            for y in h as i32..end {
                cover.put(x, y, color);
            }
            end = h as i32;
        }
    }
    for y in 418..580 {
        for x in 881..1018 {
            let u = (x - 905) as f32 + 0.145 * (y - 419) as f32;
            let v = (y - 419) as f32 - 0.101 * u;
            if (0.0..112.).contains(&u) && (0.0..146.).contains(&v) {
                // Interpolate strokes so the small title stays smooth on the slant.
                let col = u as usize;
                let row = v as usize;
                let tx = (u.fract() * 256.) as u32;
                let ty = (v.fract() * 256.) as u32;
                let scan = |j: usize| {
                    let line = &cover.pixels[j * 112..][..112];
                    mix(line[col], line[(col + 1).min(111)], 256 - tx, tx)
                };
                c.put(x, y, mix(scan(row), scan((row + 1).min(145)), 256 - ty, ty));
            }
        }
    }
}
fn lid(c: &mut Canvas) {
    let faint = 0x00D0_CECC;
    c.ellipse(110, 292, 17, 21, faint);
    c.poly(
        &[
            (106, 307),
            (120, 306),
            (113, 324),
            (124, 355),
            (110, 344),
            (103, 328),
        ],
        faint,
    );
    c.poly(
        &[
            (75, 485),
            (113, 502),
            (180, 544),
            (219, 546),
            (201, 556),
            (125, 554),
            (91, 532),
        ],
        faint,
    );
    c.poly(
        &[
            (412, 545),
            (480, 545),
            (511, 562),
            (554, 562),
            (524, 580),
            (481, 572),
            (449, 580),
            (419, 570),
        ],
        faint,
    );
    c.fill(rect(72, 189, 2, 371), GREY);
    c.fill(rect(51, 356, 76, 2), GREY);
    c.fill(rect(72, 557, 980, 2), GREY);
    c.ellipse_arc(70, 356, 36, 42, 2, 0., 85., GREY);
    c.ellipse_arc(70, 356, 36, 42, 2, 275., 360., GREY);
    c.ellipse_arc(313, 356, 241, 231, 2, 180., 213., GREY);
    c.ellipse_ring(1033, 518, 18, 18, 2, GREY);
    c.fill(rect(1011, 517, 43, 2), GREY);
    c.fill(rect(1032, 493, 2, 48), GREY);
    for (cx, cy, rx, ry) in [(87, 444, 43, 54), (1022, 419, 44, 100)] {
        for row in -12i32..=12 {
            for col in -3i32..=3 {
                let x = cx + col * 15 + (row & 1) * 7;
                let y = cy + row * 8;
                let distance =
                    (x - cx).pow(2) * 100 / (rx * rx) + (y - cy).pow(2) * 100 / (ry * ry);
                if distance < 126
                    && x < 1059
                    && x > 44
                    && (x < 500 || (y >= 320 + (1057 - x) * 4 / 5 && y <= 492))
                {
                    let r = 3 - (distance / 36).min(2);
                    c.ellipse(x, y, r, r, 0x0084_8789);
                }
            }
        }
    }
    c.rounded(rect(130, 82, 849, 459), 20, 0x00EA_E7E3);
    c.rounded_vgrad(rect(132, 84, 845, 455), 18, 0x0082_929D, 0x0077_8893);
    c.rounded(rect(199, 132, 671, 354), 11, 0x00C8_CBC9);
    c.rounded(GLASS, 10, 0x0019_1F1F);
    for y in 134..484 {
        let face = tone(
            (y - 134) as usize,
            &[
                (0, 0x003B_4440),
                (6, 0x0068_786F),
                (17, 0x0089_998F),
                (349, 0x0080_9288),
            ],
        );
        for x in 201..868 {
            let d = inset((x - 201).min(867 - x), (y - 134).min(483 - y), 9);
            if d >= 0 {
                let shadow = (10 - d).max(0) as u32;
                c.put(
                    x,
                    y,
                    mix(face, 0x003E_4C43, 165 - shadow * shadow, shadow * shadow),
                );
            }
        }
    }
    for (i, x) in [341, 412, 479, 546, 613, 680, 747, 814].iter().enumerate() {
        label(c, &(i + 1).to_string(), *x, 510, 33, 18, 0x00E4_E5E9);
    }
    for (i, word) in ["同义", "反义", "拼音"].iter().enumerate() {
        let y = 180 + i as i32 * 39;
        c.rounded_vgrad(rect(873, (y - 12) as usize, 42, 24), 12, 0x006D_737A, WHITE);
        c.rounded_vgrad(
            rect(875, (y - 9) as usize, 38, 20),
            10,
            0x00DC_DCDF,
            0x00E3_E4E6,
        );
        label(c, &format!("F{}", i + 1), 894, y, 21, 24, BLUE);
        label(c, word, 941, y, 21, 42, BLUE);
    }
    c.text_centered_bold_stretched("步步高", 140, 586, 29, BLUE, 0.22, 1.28, 4, 2);
    italic(c, "电子词典", 271, 586, 22, 90, GREY);
    label(c, "BA767", 372, 586, 24, 77, GREY);
    c.rounded_ring(rect(569, 568, 304, 34), 1, 2, GREY);
    label(c, "http://www.gdbbk.com", 718, 584, 23, 254, BLUE);
    dictionary(c);
}
fn controls(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    label(c, "ON/OFF", 103, 750, 25, 94, 0x00CC_567C);
    c.ellipse_vgrad(98, 793, 38, 26, 0x0088_6D64, WHITE);
    c.ellipse_vgrad(98, 792, 35, 24, 0x00AE_9088, 0x0064_4740);
    c.ellipse(98, 794, 31, 19, 0x003B_211C);
    c.ellipse_vgrad(98, 794, 28, 16, 0x00EB_CBC5, 0x00AD_827B);
    add_key(keys, OnOff, 98, 793, 67, 47);
    for (code, above, main, x) in [
        (EcSj, "汉英", "英 汉", 239),
        (EcSw, "记事", "名 片", 393),
        (HomeMenu, "换算", "计 算", 542),
        (Ce, "测验", "提 醒", 695),
        (Spk, "游戏", "通 讯", 845),
        (Key0, "其他", "时 间", 996),
    ] {
        label(c, above, x, 749, 24, 48, BLACK);
        let area = |i: usize| Rect::centered(x as usize, 791, 106 - 2 * i, 46 - 2 * i);
        c.rounded_vgrad(area(0), 23, 0x0071_8175, WHITE);
        c.rounded(area(1), 22, 0x0010_1E15);
        c.rounded_vgrad(area(4), 19, 0x00BF_E1CB, 0x0048_6D5C);
        c.rounded_vgrad(area(7), 16, 0x0078_B39A, 0x0062_927F);
        label(c, main, x, 789, 24, if x == 542 { 51 } else { 61 }, WHITE);
        add_key_code(
            keys,
            code,
            if code == Key0 { 0x80 } else { code as u8 },
            x,
            791,
            104,
            45,
        );
    }
    for (code, main, x) in [(Dlg, "新华双解", 124), (EcSj, "成语汉英", 308)] {
        let cover = [
            (-54, -20),
            (-50, -26),
            (-25, -24),
            (0, -19),
            (25, -24),
            (50, -26),
            (54, -20),
            (54, 21),
            (49, 26),
            (24, 27),
            (0, 32),
            (-24, 27),
            (-49, 26),
            (-54, 21),
        ];
        for (scale, top, bottom) in [
            (104, 0x00A7_A79B, WHITE),
            (100, 0x002A_2602, BLACK),
            (94, 0x0086_7B02, 0x005E_5502),
            (87, 0x00CA_B627, 0x0095_930B),
        ] {
            c.poly_vgrad(
                &cover.map(|(u, v)| (x + u * scale / 100, 878 + v * scale / 100)),
                top,
                bottom,
            );
        }
        label(c, main, x, 881, 22, 85, WHITE);
        add_key_code(
            keys,
            code,
            if code == EcSj { 0x81 } else { code as u8 },
            x,
            879,
            108,
            52,
        );
    }
    for (index, (code, above, x)) in [
        (Key1, "插入", 469),
        (Key2, "刪除", 620),
        (Key3, "查找", 770),
        (Key4, "修改", 924),
    ]
    .into_iter()
    .enumerate()
    {
        if above == "刪除" {
            // The F2 legend uses the 冊 form of 刪, absent from the shared font.
            let left = x - 25;
            let top = 835 - 10;
            for u in [0, 4, 8, 12, 16, 20] {
                let length = if u == 16 { 15 } else { 21 };
                c.fill(rect((left + u) as usize, top as usize, 2, length), BLACK);
            }
            for (u, v, w) in [(0, 0, 13), (-1, 9, 16), (9, 19, 4), (16, 19, 5)] {
                c.fill(rect((left + u) as usize, (top + v) as usize, w, 2), BLACK);
            }
            label(c, "除", x + 12, 835, 24, 23, BLACK);
        } else {
            label(c, above, x, 835, 24, 49, BLACK);
        }

        c.ellipse_vgrad(x, 879, 40, 28, 0x0089_777A, WHITE);
        c.ellipse(x, 878, 38, 26, 0x0023_1618);
        c.ellipse_vgrad(x, 878, 35, 23, 0x00D5_BFD3, 0x004E_3A43);
        c.ellipse_vgrad(x, 878, 32, 20, 0x009B_829B, 0x006F_596A);
        label(c, &format!("F{}", index + 1), x, 878, 28, 32, WHITE);
        add_key(keys, code, x, 878, 76, 51);
    }
    label(c, "RESET", 1016, 840, 21, 65, BLACK);
    c.ellipse_vgrad(1016, 877, 12, 12, 0x0084_7E76, WHITE);
    c.ellipse_vgrad(1016, 877, 9, 9, BLACK, 0x0066_6261);
    // Leave room for coordinate rounding at 1x around the recessed switch.
    add_key_code(keys, Ce, 0x82, 1016, 877, 40, 40);
}
fn keycap(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, enter: bool) {
    let area = |inset: i32| {
        Rect::centered(
            x as usize,
            y as usize,
            (w - 2 * inset) as usize,
            (h - 2 * inset) as usize,
        )
    };
    c.rounded_vgrad(area(-3), 21, WHITE, 0x00A2_9E99);
    c.rounded_vgrad(area(-1), 20, 0x00E0_DFDC, WHITE);
    c.rounded_vgrad(area(0), 19, 0x001B_1917, BLACK);
    let (highlight, top, face, shadow, base) = if enter {
        (
            0x00CC_ECE0,
            0x0078_B99D,
            0x0065_9D89,
            0x0050_7563,
            0x002C_4939,
        )
    } else {
        (
            0x00C8_C9C5,
            0x0078_7979,
            0x0060_6262,
            0x0055_5757,
            0x002F_302F,
        )
    };
    let end = h as usize - 9;
    c.rounded_paint(area(4), 15, |v| {
        tone(
            v,
            &[
                (0, highlight),
                (4, top),
                (end - 14, face),
                (end - 6, shadow),
                (end, base),
            ],
        )
    });
}
fn badge(c: &mut Canvas, x: i32, y: i32, digit: &str) {
    c.ellipse(x, y, 17, 22, 0x00FF_F2B0);
    c.rounded_vgrad(
        rect((x - 5) as usize, (y - 22) as usize, 21, 44),
        10,
        0x00FF_F3C1,
        0x00FF_F3C1,
    );
    c.ellipse(x, y, 15, 20, 0x00FF_E78F);
    c.rounded(
        rect((x - 5) as usize, (y - 20) as usize, 20, 40),
        10,
        0x00FF_E78F,
    );
    if digit == "." {
        c.ellipse(x, y, 6, 6, 0x0042_4442);
    } else {
        label(c, digit, x, y, 35, 17, BLACK);
    }
}
fn radical(c: &mut Canvas, x: i32, y: i32, ink: u32) {
    let outline = [
        (0, 1),
        (4, -2),
        (8, 5),
        (12, -8),
        (26, -8),
        (26, -6),
        (14, -6),
        (9, 9),
        (7, 9),
        (3, 1),
        (1, 3),
    ];
    c.poly(&outline.map(|(u, v)| (x + u, y + v)), ink);
}

fn captions(c: &mut Canvas) {
    for (x, base, width) in [(95, "sin", 30), (193, "cos", 38), (301, "tan", 34)] {
        label(c, base, x, 927, 24, width, BLACK);
        label(c, "-1", x + width / 2 + 9, 922, 14, 14, BLACK);
    }
    for (word, x, y, size, width) in [
        ("hyp", 408, 927, 24, 42),
        ("#", 924, 926, 23, 14),
        ("@", 1024, 926, 21, 21),
        ("10", 102, 1016, 21, 26),
        ("e", 211, 1018, 22, 13),
        ("x", 410, 1018, 24, 14),
        ("2", 424, 1012, 16, 10),
        ("?", 827, 1016, 24, 14),
        (")", 114, 1107, 18, 8),
        ("X!", 213, 1106, 22, 26),
        ("SHIFT", 204, 1199, 20, 52),
        ("继续", 506, 1197, 19, 40),
    ] {
        label(c, word, x, y, size, width, BLACK);
    }
    for x in [122, 224] {
        for sign in [-1, 1] {
            c.poly(
                &[(-5, -3), (-3, -5), (5, 3), (3, 5)].map(|(u, v)| (x + u, 1011 + sign * v)),
                BLACK,
            );
        }
    }

    label(c, "x", 299, 1013, 15, 9, BLACK);
    radical(c, 303, 1016, BLACK);
    label(c, "y", 321, 1018, 15, 9, BLACK);
    for i in 0..5 {
        let angle = i as f32 * std::f32::consts::TAU / 5.;
        let (sin, cos) = angle.sin_cos();
        c.poly(
            &[(-2, 0), (2, 0), (1, -8), (-1, -8)].map(|(u, v)| {
                (
                    928 + (u as f32 * cos - v as f32 * sin).round() as i32,
                    1016 + (u as f32 * sin + v as f32 * cos).round() as i32,
                )
            }),
            BLACK,
        );
    }
    c.ellipse_ring(295, 1105, 5, 5, 2, BLACK);
    for x in [306, 316, 322] {
        c.poly(
            &[(x, 1110), (x + 3, 1100), (x + 5, 1100), (x + 2, 1110)],
            BLACK,
        );
    }
}

fn keyboard(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    let rows = [
        [
            (Q, "Q", "sin"),
            (W, "W", "cos"),
            (E, "E", "tan"),
            (R, "R", "1/X"),
            (T, "T", "7"),
            (Y, "Y", "8"),
            (U, "U", "9"),
            (I, "I", "÷"),
            (O, "O", "%"),
            (P, "P", "M+"),
        ],
        [
            (A, "A", "log"),
            (S, "S", "In"),
            (D, "D", "xʸ"),
            (F, "F", "√"),
            (G, "G", "4"),
            (H, "H", "5"),
            (J, "J", "6"),
            (K, "K", "×"),
            (L, "L", "+/-"),
            (PgUp, "", "M-"),
        ],
        [
            (Z, "Z", "("),
            (X, "X", "π"),
            (C, "C", "Exp"),
            (V, "V", "C"),
            (B, "B", "1"),
            (N, "N", "2"),
            (M, "M", "3"),
            (Up, "", "-"),
            (Help, "求助", ""),
            (PgDn, "", "MC"),
        ],
        [
            (Exit, "跳出", "AC"),
            (EcSw, "中英数", ""),
            (Input, "输入法", ""),
            (Space, "空格", "="),
            (Key0, "符号", "0"),
            (Space, "▪", "."),
            (Left, "", ""),
            (Down, "", "+"),
            (Right, "", ""),
            (Enter, "输入", "MR"),
        ],
    ];
    let layout = [
        (972, 60, [92, 196, 297, 399, 502, 605, 706, 808, 910, 1012]),
        (1061, 61, [92, 197, 299, 401, 503, 606, 708, 809, 911, 1013]),
        (1151, 61, [92, 197, 299, 402, 504, 606, 708, 810, 912, 1014]),
        (1245, 65, [92, 196, 299, 402, 505, 607, 710, 811, 913, 1014]),
    ];
    for (row, (y, h, xs)) in rows.into_iter().zip(layout) {
        for (col, ((code, main, sub), x)) in row.into_iter().zip(xs).enumerate() {
            let w = if col < 3 || h == 65 { 83 } else { 81 };
            let y = if col < 2 && h != 65 {
                y + 1
            } else if col > 6 {
                y - 1
            } else {
                y
            };
            keycap(c, x, y, w, h, code == Enter);
            // The language switch and decimal button have separate preview contacts.
            let contact = match (code, sub) {
                (EcSw, _) => 0x83,
                (Space, ".") => 0x84,
                _ => code as u8,
            };
            add_key_code(keys, code, contact, x, y, w, h);
            match code {
                Exit | Enter | Space if sub != "." => {
                    let (top, bottom) = main.split_at(3);
                    label(c, top, x - 16, y - 12, 22, 21, WHITE);
                    label(c, bottom, x - 16, y + 10, 22, 21, WHITE);
                    label(
                        c,
                        sub,
                        x + 14,
                        y - 1,
                        26,
                        if code == Space { 18 } else { 31 },
                        if code == Exit { PINK } else { GOLD },
                    );
                }
                EcSw | Input => label(c, main, x, y - 2, 23, 63, WHITE),
                Help => label(c, main, x, y - 2, 25, 48, PINK),
                Key0 => {
                    label(c, "符", x - 17, y - 13, 22, 22, WHITE);
                    label(c, "号", x - 17, y + 11, 22, 22, WHITE);
                    badge(c, x + 17, y, sub);
                }
                Space => {
                    c.fill(rect((x - 20) as usize, (y - 8) as usize, 12, 13), WHITE);
                    badge(c, x + 17, y - 1, sub);
                }
                Left | Right => c.triangle(
                    x - 1,
                    y - 2,
                    17,
                    (if code == Left { -1 } else { 1 }, 0),
                    PINK,
                ),
                Up | Down => {
                    c.triangle(
                        x - 13,
                        y - 2,
                        16,
                        (0, if code == Up { -1 } else { 1 }),
                        PINK,
                    );
                    label(c, sub, x + 17, y - 1, 36, 23, GOLD);
                }
                PgUp | PgDn => {
                    for v in [-8, 9] {
                        c.triangle(
                            x - 16,
                            y + v,
                            10,
                            (0, if code == PgUp { -1 } else { 1 }),
                            WHITE,
                        );
                    }
                    label(c, sub, x + 15, y + 4, 24, 34, GOLD);
                }
                _ => {
                    let shift = match code {
                        C | O | P | V | W => -20,
                        _ => -17,
                    };
                    let width = match code {
                        W => 30,

                        L => 20,
                        _ => 26,
                    };
                    if code == I {
                        c.fill(rect((x - 15) as usize, (y - 16) as usize, 4, 29), WHITE);
                    } else {
                        label(c, main, x + shift, y - 2, 39, width, WHITE);
                    }
                    match code {
                        T | Y | U | G | H | J | B | N | M => badge(c, x + 17, y - 1, sub),
                        I => {
                            c.fill(rect((x + 7) as usize, (y - 1) as usize, 20, 3), GOLD);
                            for v in [-8, 9] {
                                c.ellipse(x + 17, y + v, 2, 3, GOLD);
                            }
                        }
                        D => {
                            label(c, "x", x + 8, y + 8, 25, 14, GOLD);
                            label(c, "y", x + 22, y - 4, 17, 12, GOLD);
                        }
                        F => radical(c, x + 4, y + 4, GOLD),
                        K => label(c, "X", x + 17, y + 2, 24, 16, GOLD),
                        _ => {
                            let (dx, size, w) = match code {
                                Q => (16, 24, 29),
                                W | E => (15, 25, 34),
                                R => (16, 23, 34),
                                O => (17, 28, 24),
                                P => (15, 23, 35),
                                A => (16, 23, 31),
                                S => (20, 24, 19),
                                L => (16, 27, 33),
                                Z => (20, 26, 11),
                                X => (17, 30, 20),
                                C => (15, 23, 37),
                                V => (16, 28, 18),
                                _ => unreachable!(),
                            };
                            label(
                                c,
                                sub,
                                x + dx,
                                y + 4,
                                size,
                                w,
                                if code == V { WHITE } else { GOLD },
                            );
                        }
                    }
                }
            }
        }
    }
    captions(c);
}

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(54);
    case(canvas);
    lid(canvas);
    hinge(canvas);
    controls(canvas, &mut keys);
    keyboard(canvas, &mut keys);
    keys
}
#[test]
fn preview_buttons_have_independent_highlights() {
    use crate::DeviceSkin;
    use bbkemu_core::model::MODEL_767;
    let skin = DeviceSkin::code(&MODEL_767, 4).unwrap();
    for (x, y, key) in [
        (1012, 1062, BbkKey::PgUp),
        (911, 1151, BbkKey::Help),
        (1014, 1151, BbkKey::PgDn),
        (402, 1245, BbkKey::Space),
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
    assert_eq!(codes.len(), 54);
}
