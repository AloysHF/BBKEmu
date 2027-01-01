//! Code-drawn BA717 shell, measured in the 1149 by 1368 reference space.

use super::{add_key, add_key_code, mix, Canvas, KeyRegion, Rect};
use bbkemu_core::input::BbkKey;

pub(super) const SOURCE: (usize, usize) = (1149, 1368);
pub(super) const DEVICE: Rect = rect(0, 0, 1149, 1368);
pub(super) const GLASS: Rect = rect(189, 177, 742, 328);
pub(super) const COLOUR: bool = false;

const BLACK: u32 = 0x0008_080A;
const WHITE: u32 = 0x00F9_F9FA;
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
fn brand(c: &mut Canvas, x: i32, y: i32, ink: u32) {
    let mut stroke = |start: i32, points: &[(i32, i32)]| {
        let pts: Vec<_> = points
            .iter()
            .map(|&(u, v)| (x + (start + u + (40 - v) / 4) * 106 / 100, y + v * 11 / 10))
            .collect();
        c.poly(&pts, ink);
    };
    for start in [0, 60] {
        stroke(
            start,
            &[
                (21, 0),
                (32, 0),
                (32, 14),
                (51, 14),
                (51, 18),
                (32, 18),
                (32, 36),
                (36, 33),
                (41, 22),
                (52, 22),
                (50, 30),
                (44, 36),
                (35, 40),
                (0, 40),
                (0, 36),
                (21, 36),
                (21, 18),
                (0, 18),
                (0, 14),
                (6, 14),
                (6, 3),
                (15, 3),
                (15, 14),
                (21, 14),
            ],
        );
        stroke(start, &[(35, 3), (50, 3), (50, 10), (35, 10)]);
        stroke(
            start,
            &[(3, 30), (5, 24), (8, 22), (18, 22), (16, 28), (14, 30)],
        );
    }
    stroke(
        119,
        &[
            (0, 4),
            (21, 4),
            (21, 0),
            (33, 0),
            (33, 4),
            (52, 4),
            (52, 8),
            (0, 8),
        ],
    );
    stroke(119, &[(3, 11), (48, 11), (48, 16), (3, 16)]);
    stroke(
        119,
        &[
            (0, 40),
            (0, 18),
            (51, 18),
            (51, 35),
            (48, 40),
            (40, 40),
            (40, 23),
            (11, 23),
            (11, 40),
        ],
    );
    stroke(
        119,
        &[
            (15, 30),
            (17, 27),
            (35, 27),
            (36, 29),
            (36, 34),
            (34, 36),
            (15, 36),
        ],
    );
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

fn case(c: &mut Canvas) {
    for x in 0..1149 {
        let dx = (574i32 - x).abs();
        let side = 574 - dx;
        let crown = dx * dx / 4480;
        let foot = 1367 - dx * dx / 5320;
        for y in 649..=foot {
            let d = inset(side - 7, foot - y, 116);
            if d < 0 {
                continue;
            }
            let face = tone(
                (y - 649) as usize,
                &[
                    (0, 0x00AB_AAAF),
                    (23, 0x00D8_D9DE),
                    (280, 0x00D7_D8DD),
                    (705, 0x00C5_C6CC),
                ],
            );
            let rim = tone(
                d as usize,
                &[
                    (0, 0x0068_6669),
                    (3, 0x00B1_B2B6),
                    (8, 0x00E7_E8EC),
                    (10, 0x00BE_BFC6),
                    (15, WHITE),
                    (17, face),
                ],
            );
            let groove = if x < 152 {
                inset(x - 20, y - 726, 32)
            } else if y < 810 || x > 600 {
                inset((x - 242).min(1127 - x), y - 728, 29)
            } else {
                -1
            };
            let col = if d > 15 && !(107..=155).contains(&x) && (0..7).contains(&groove) {
                tone(
                    groove as usize,
                    &[
                        (0, 0x0091_9194),
                        (2, 0x005E_5D5F),
                        (5, 0x00AA_A9AF),
                        (6, WHITE),
                    ],
                )
            } else {
                rim
            };
            c.put(x, y, col);
        }
        let bottom = if dx > 395 { 649 - (dx - 395) / 24 } else { 659 };
        for y in crown..bottom {
            let d = inset(side, y - crown, 120);
            if d < 0 || inset(side, bottom - y, 11) < 0 {
                continue;
            }
            let silver = mix(0x00C9_CCD0, 0x00BE_C1C6, (580 - dx) as u32, dx as u32);
            let edge = inset(side - 36, y - 53 - dx * dx / 6550, 89);
            let lip = if dx > 395 { 636 } else { 655 };
            let color = if y >= lip {
                tone(
                    (y - lip) as usize,
                    &[(0, BLACK), (3, WHITE), (8, 0x00C5_C7CC), (14, 0x006C_6766)],
                )
            } else if dx < 309 && y - crown < 23 {
                tone(
                    (y - crown) as usize,
                    &[
                        (0, 0x0058_76AF),
                        (3, 0x0002_0A45),
                        (13, 0x0009_2471),
                        (18, 0x002F_60AF),
                        (20, 0x0095_B2E4),
                        (22, 0x0003_1C55),
                    ],
                )
            } else if y > 600 && side > 36 + (y - 600) / 2 {
                mix(silver, WHITE, 250, (y - 600) as u32 * 2)
            } else if edge >= 0 {
                if edge == 0 {
                    WHITE
                } else {
                    silver
                }
            } else {
                tone(
                    d as usize,
                    &[
                        (0, 0x0063_6269),
                        (4, 0x00D9_D9E3),
                        (10, 0x00B5_B6BF),
                        (13, 0x00EA_E9ED),
                        (17, 0x002B_2828),
                        (20, 0x005F_6065),
                        (49, 0x004E_5058),
                    ],
                )
            };
            c.put(x, y, color);
        }
    }
    c.rounded_vgrad(rect(533, 1316, 82, 34), 4, WHITE, 0x0071_7173);
    c.rounded_paint(rect(536, 1319, 76, 29), 2, |v| {
        tone(v, &[(0, WHITE), (3, BLACK), (18, 0x002D_2C2C), (28, BLACK)])
    });
}
fn hinge(c: &mut Canvas) {
    for r in 1..25 {
        c.ellipse_alpha(575, 43, 28 + r, r, BLACK, 7);
    }
    c.rounded(rect(537, 20, 77, 24), 4, BLACK);
    c.rounded_vgrad(rect(540, 21, 70, 20), 3, WHITE, 0x00A0_8B70);
    c.fill(rect(141, 655, 851, 57), 0x0022_2123);
    c.rounded(rect(405, 706, 580, 9), 2, 0x0085_8489);
    for (x, w, y, r) in [
        (51, 113, 653, 26),
        (162, 81, 656, 5),
        (243, 664, 656, 4),
        (906, 81, 656, 4),
        (985, 111, 653, 26),
    ] {
        let outer = x == 51 || x == 985;
        c.rounded_vgrad(
            rect(x - 2, y - 1, w + 4, if outer { 59 } else { 49 }),
            r,
            0x0038_3231,
            0x005A_5A5E,
        );
        c.rounded_paint(rect(x, y + 1, w, if outer { 55 } else { 45 }), r, |v| {
            if outer {
                tone(
                    v,
                    &[
                        (0, 0x0035_3331),
                        (12, 0x00BB_BDC1),
                        (22, WHITE),
                        (33, 0x00B4_B3B9),
                        (47, 0x0092_939A),
                        (54, 0x0056_5356),
                    ],
                )
            } else {
                tone(
                    v,
                    &[
                        (0, 0x00C7_C6CA),
                        (4, WHITE),
                        (7, 0x009A_999E),
                        (31, 0x0091_9298),
                        (39, 0x0053_5557),
                        (44, 0x0088_8589),
                    ],
                )
            }
        });
    }
    for x in [420, 711] {
        c.fill(rect(x, 673, 18, 33), BLACK);
        c.fill(rect(x + 2, 678, 14, 10), 0x009E_9DA1);
    }
}
fn speaker(c: &mut Canvas) {
    for (r, top, base) in [
        (103, 0x00A6_A6A8, 0x0059_575A),
        (99, WHITE, 0x00B7_B9BB),
        (96, 0x00D9_DAE0, WHITE),
        (87, 0x006F_6E72, 0x00A5_A5A8),
        (84, WHITE, 0x00E4_E4E8),
    ] {
        c.ellipse_vgrad(152, 811, r, r - 4, top, base);
    }
    for y in 730..893 {
        for x in 71..234 {
            let d = (x - 152i32).pow(2) + (y - 811i32).pow(2);
            if d <= 6561 {
                let t = d as u32;
                c.put(x, y, mix(WHITE, 0x00B6_B5BA, 6561 - t, t));
            }
        }
    }
    for (x, y) in [
        (126, 752),
        (156, 745),
        (186, 752),
        (101, 773),
        (155, 772),
        (208, 774),
        (125, 786),
        (183, 787),
        (89, 803),
        (153, 804),
        (217, 805),
        (122, 820),
        (182, 820),
        (93, 836),
        (152, 837),
        (210, 837),
        (116, 862),
        (185, 862),
        (151, 871),
    ] {
        c.ellipse(x, y, 8, 7, WHITE);
        c.ellipse_vgrad(x, y, 6, 6, BLACK, 0x0028_2120);
    }
}
fn lid(c: &mut Canvas) {
    c.rounded(rect(133, 131, 905, 421), 27, 0x00EE_EFF0);
    c.rounded_vgrad(rect(134, 133, 903, 418), 26, 0x004B_4F53, 0x0046_494D);
    c.rounded(rect(471, 90, 201, 56), 9, 0x00C8_CBD0);
    brand(c, 480, 94, 0x004B_4E54);
    c.rounded(rect(188, 176, 744, 330), 9, 0x009B_9C9D);
    c.rounded(GLASS, 8, 0x0012_2119);
    for y in 178..504 {
        let face = tone(
            (y - 178) as usize,
            &[
                (0, 0x0009_150D),
                (7, 0x0027_392E),
                (20, 0x0041_5247),
                (303, 0x003D_4F45),
                (325, 0x0036_463B),
            ],
        );
        for x in 190..930 {
            let d = inset((x - 190).min(929 - x), (y - 178).min(503 - y), 7);
            if d >= 0 {
                let weight = (15 - d).max(0) as u32;
                c.put(
                    x,
                    y,
                    mix(face, 0x0016_251C, 260 - weight * weight, weight * weight),
                );
            }
        }
    }
    for (y, word) in [
        (239, "同 义"),
        (270, "反 义"),
        (304, "派 生"),
        (338, "复 合"),
    ] {
        c.ellipse(930, y, 19, 9, BLACK);
        c.ellipse_vgrad(930, y, 18, 8, 0x00EE_EEF0, 0x00BE_BFC2);
        label(c, word, 986, y - 4, 25, 54, 0x00E1_E1E5);
    }
    for (i, x) in [332, 412, 494, 576, 655, 736].iter().enumerate() {
        label(c, &(i + 1).to_string(), *x, 527, 33, 18, 0x00D9_DBDF);
    }
    let ink = 0x0021_2327;
    for (x, y) in [(663, 586), (404, 620)] {
        c.ellipse_ring(x, y, 10, 10, 2, ink);
        c.ellipse_arc(x + 1, y - 1, 7, 7, 2, 23., 329., ink);
    }
    italic(c, "上海译文出版社《新英汉小词典》", 849, 586, 23, 334, ink);
    italic(
        c,
        "商务印书馆国际有限公司《汉英双解新华字典》",
        671,
        620,
        23,
        478,
        ink,
    );
    italic(c, "电子词典", 482, 586, 23, 90, ink);
    italic(c, "BA717", 574, 587, 24, 75, ink);
    label(c, "E-DICTIONARY", 342, 589, 25, 163, ink);
    for i in 0..3 {
        let y = 575 + i * 12;
        c.poly(
            &[(194, y - 3), (211, y + 6), (211, y + 11), (194, y + 1)],
            GREY,
        );
        c.fill(rect(211, (y - 2) as usize, 33, 6), GREY);
    }
    c.poly(
        &[
            (193, 574),
            (200, 569),
            (205, 573),
            (211, 568),
            (218, 572),
            (229, 568),
            (243, 577),
            (229, 573),
            (220, 578),
            (210, 576),
            (203, 582),
        ],
        GREY,
    );
    sticker(c);
}
// Map the book titles and the italic badge onto the slanted printed sticker.
fn print_slanted(c: &mut Canvas, word: &str, x: i32, y: i32, w: i32, h: i32, slope: f32) {
    let mut text = Canvas::new(160, 60, 0);
    label(
        &mut text,
        word,
        80,
        30,
        if word == "inside" { 52 } else { 23 },
        138,
        WHITE,
    );
    let ink = if word == "inside" { 0x0006_1E68 } else { WHITE };
    for dx in 0..w {
        for dy in 0..h {
            let u = 8 + dx * 144 / w;
            let v = 30 + (dy - h / 2) * (if word == "inside" { 43 } else { 25 }) / h;
            let alpha = if word == "inside" {
                (text.pixels[(v * 160 + u) as usize] & 255)
                    .max(text.pixels[(v * 160 + u + 2) as usize] & 255)
            } else {
                let mut sum = 0;
                for j in 0..2 {
                    for i in 0..3 {
                        sum += text.pixels[((v + j) * 160 + u + i) as usize] & 255;
                    }
                }
                (sum / 5).min(255)
            };
            if alpha > 0 {
                c.blend(x + dx, y + dy - (dx as f32 * slope) as i32, ink, alpha);
            }
        }
    }
}
fn sticker(c: &mut Canvas) {
    let paper = 0x00E6_E5E8;
    c.ellipse_rotated(139, 516, 113, 67, -0.12, 0x005E_5959);
    c.ellipse_rotated(139, 514, 111, 65, -0.12, paper);
    c.ellipse_rotated(140, 518, 99, 52, -0.10, 0x0006_1E70);
    c.ellipse_rotated(140, 516, 93, 46, -0.10, paper);
    c.poly(
        &[
            (34, 361),
            (39, 356),
            (155, 347),
            (164, 354),
            (174, 477),
            (41, 502),
        ],
        paper,
    );
    c.poly(
        &[
            (48, 374),
            (108, 361),
            (128, 365),
            (136, 479),
            (64, 500),
            (56, 493),
        ],
        0x00C6_141F,
    );
    c.poly(&[(48, 374), (110, 361), (127, 365), (57, 379)], 0x00B6_BCC0);
    c.poly(&[(57, 379), (128, 365), (135, 476), (64, 499)], 0x00E1_171A);
    c.poly(
        &[
            (53, 449),
            (63, 454),
            (92, 446),
            (95, 462),
            (64, 474),
            (54, 469),
        ],
        0x00F3_7500,
    );
    print_slanted(c, "新英汉", 74, 384, 43, 15, 0.17);
    print_slanted(c, "小词典", 76, 400, 43, 15, 0.17);
    c.poly(
        &[
            (77, 418),
            (139, 405),
            (157, 410),
            (163, 491),
            (96, 511),
            (84, 503),
        ],
        0x0012_287F,
    );
    c.poly(&[(79, 418), (139, 405), (156, 410), (90, 425)], 0x00CC_CCCD);
    c.poly(
        &[
            (81, 455),
            (94, 465),
            (160, 450),
            (163, 491),
            (96, 511),
            (84, 503),
        ],
        0x00E3_212B,
    );
    c.poly(&[(133, 500), (160, 454), (163, 491)], 0x00F6_A119);
    print_slanted(c, "汉英双解", 99, 428, 50, 14, 0.18);
    print_slanted(c, "新华字典", 100, 444, 50, 14, 0.18);
    c.line(176, 469, 207, 479, 1, WHITE);
    c.line(207, 479, 224, 492, 1, WHITE);
    c.line(81, 554, 127, 565, 1, 0x0035_689A);
    print_slanted(c, "inside", 98, 511, 104, 44, 0.18);
}
#[derive(Clone, Copy, PartialEq)]
enum Finish {
    Silver,
    Teal,
    Sand,
    Green,
    Red,
}
use Finish::*;
fn cap(c: &mut Canvas, x: i32, y: i32, rx: i32, ry: i32, angle: f32, finish: Finish) {
    let (shine, top, base, edge) = match finish {
        Silver => (0x00C9_C8CC, 0x00AB_ACB0, 0x0098_999D, 0x007B_7A78),
        Teal => (0x0080_9EA8, 0x0034_6576, 0x0018_4D5C, 0x0013_3645),
        Sand => (0x00EB_DCCD, 0x00CE_BB9E, 0x00AC_977A, 0x0075_644D),
        Green => (0x0099_D5A7, 0x003A_9C53, 0x0019_7634, 0x0009_5626),
        Red => (0x00DD_938E, 0x00BB_615F, 0x00C0_2B35, 0x0090_1924),
    };
    let (sin, cos) = angle.sin_cos();
    for j in -ry - 8..=ry + 8 {
        for i in -rx - 8..=rx + 8 {
            let u = (i as f32 * cos + j as f32 * sin) / rx as f32;
            let v = (j as f32 * cos - i as f32 * sin) / ry as f32;
            let radius = (u * u + v * v).sqrt();
            let d = ((1. - radius) * 10. * (ry as f32 + (rx - ry) as f32 * u * u)) as i32;
            if d < -25 {
                continue;
            }
            let t = ((v + 1.) * 50.).clamp(0., 100.) as u32;
            let face = mix(top, base, 100 - t, t);
            let col = tone(
                (d + 25) as usize,
                &[
                    (0, if j < 0 { 0x0092_9296 } else { WHITE }),
                    (15, WHITE),
                    (25, 0x0039_3028),
                    (40, BLACK),
                    (56, edge),
                    (68, mix(shine, base, (100 - t) / 2, t + 8)),
                    (94, face),
                ],
            );
            c.put(x + i, y + j, col);
        }
    }
}
fn controls(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    c.fill(rect(500, 869, 425, 31), 0x0061_6060);
    c.fill(rect(500, 874, 425, 23), 0x00D7_D8DC);
    c.fill(rect(500, 898, 425, 2), WHITE);
    for (code, word, x, w, finish) in [
        (EcSj, "新英汉", 390, 67, Teal),
        (EcSw, "新华双解", 582, 70, Teal),
        (HomeMenu, "汉英", 754, 45, Sand),
        (Ce, "英英", 889, 45, Sand),
        (Dlg, "学习", 1022, 46, Sand),
        (HomeMenu, "目 录", 337, 60, Sand),
        (Spk, "发音", 505, 49, Green),
        (Download, "下载", 642, 48, Green),
        (EcSj, "同/反", 780, 48, Green),
        (EcSw, "派/复", 919, 48, Green),
    ] {
        let y = if x == 337 || finish == Green {
            883
        } else {
            800
        };
        let contact = match word {
            "汉英" => 0x80,
            "同/反" => 0x81,
            "派/复" => 0x82,
            _ => code as u8,
        };
        cap(c, x, y, w, if y == 800 { 27 } else { 29 }, 0., finish);
        let width = match word {
            "新英汉" => 74,
            "新华双解" => 99,
            "目 录" => 60,
            "同/反" | "派/复" => 57,
            _ => 48,
        };
        label(
            c,
            word,
            x,
            y - 2,
            23,
            width,
            if finish == Sand { BLACK } else { WHITE },
        );
        add_key_code(keys, code, contact, x, y, 2 * w, 52);
    }
    label(c, "ON/OFF", 1028, 842, 22, 81, BLACK);
    cap(c, 1034, 887, 29, 28, 0., Red);
    add_key(keys, OnOff, 1034, 887, 58, 56);
}
fn captions(c: &mut Canvas) {
    for (x, word, w) in [(136, "sin", 28), (229, "cos", 36), (342, "tan", 31)] {
        label(c, word, x, 927, 22, w, BLACK);
        label(c, "-1", x + w / 2 + 8, 920, 14, 15, BLACK);
    }
    for (word, x, y, size, width) in [
        ("hyp", 443, 927, 22, 36),
        ("e", 132, 1009, 23, 13),
        ("10", 230, 1009, 22, 22),
        ("x", 338, 1011, 22, 12),
        ("2", 349, 1004, 14, 8),
        ("角度", 453, 1011, 23, 44),
        ("PgUp", 985, 1010, 22, 52),
        ("PgDn", 985, 1092, 22, 52),
        ("n!", 241, 1088, 24, 22),
        ("π", 351, 1089, 25, 19),
        ("SHIFT", 243, 1176, 21, 56),
        (",", 653, 1179, 28, 5),
        ("新增", 761, 1182, 23, 46),
        ("修改", 987, 1179, 22, 45),
    ] {
        label(c, word, x, y, size, width, BLACK);
    }
    for x in [143, 247] {
        label(c, "x", x, 1001, 15, 8, BLACK);
    }
    label(c, "y", 127, 1087, 15, 8, BLACK);
    radical(c, 131, 1090, BLACK);
    label(c, "x", 148, 1092, 15, 9, BLACK);
    star(c, 134, 1176, 8);
}
fn star(c: &mut Canvas, x: i32, y: i32, count: i32) {
    for i in 0..count {
        let (sin, cos) = (i as f32 * std::f32::consts::TAU / count as f32).sin_cos();
        c.poly(
            &[(-2, 0), (2, 0), (1, 10), (-1, 10)].map(|(u, v)| {
                (
                    x + (u as f32 * cos - v as f32 * sin).round() as i32,
                    y + (u as f32 * sin + v as f32 * cos).round() as i32,
                )
            }),
            BLACK,
        );
    }
}
fn keyboard(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    let rows = [
        [
            ("Q", Q, "sin"),
            ("W", W, "cos"),
            ("E", E, "tan"),
            ("R", R, "%"),
            ("T", T, "7"),
            ("Y", Y, "8"),
            ("U", U, "9"),
            ("I", I, "÷"),
            ("O", O, "MC"),
            ("P", P, ""),
        ],
        [
            ("A", A, "In"),
            ("S", S, "log"),
            ("D", D, "√"),
            ("F", F, "+/-"),
            ("G", G, "4"),
            ("H", H, "5"),
            ("J", J, "6"),
            ("K", K, "×"),
            ("L", L, "MR"),
            ("跳出", Exit, ""),
        ],
        [
            ("Z", Z, "xʸ"),
            ("X", X, "1/X"),
            ("C", C, "Exp"),
            ("V", V, "C"),
            ("B", B, "1"),
            ("N", N, "2"),
            ("M", M, "3"),
            ("▲", Up, "-"),
            ("−", PgUp, "M-"),
            ("求助", Help, ""),
        ],
        [
            ("删除", Del, ""),
            ("中英", EcSw, ""),
            ("空格", Space, ""),
            ("*", Zy, "AC"),
            ("?", Key0, "0"),
            ("▪", Input, ""),
            ("◀", Left, "="),
            ("▼", Down, "+"),
            ("▶", Right, "M+"),
            ("输入", Enter, ""),
        ],
    ];
    let layout = [
        (972, [99, 206, 311, 416, 522, 627, 732, 838, 945, 1053]),
        (1054, [98, 205, 310, 416, 522, 627, 732, 838, 945, 1053]),
        (1137, [98, 205, 311, 416, 522, 627, 732, 839, 945, 1053]),
        (1226, [97, 205, 312, 417, 522, 628, 733, 839, 945, 1053]),
    ];
    for (row, (items, (cy, xs))) in rows.into_iter().zip(layout).enumerate() {
        for ((main, code, sub), x) in items.into_iter().zip(xs) {
            let y = cy
                + match code {
                    Del => -4,
                    EcSw | Space => -2,
                    Left | Down | Enter => -1,
                    P | Exit | O | L => -2,
                    Q | W | E | R | I => -1,
                    _ => 0,
                };
            let tilt = if row == 3 {
                -0.04
            } else if row == 0 || x < 320 {
                -0.25
            } else {
                -0.11
            };
            cap(
                c,
                x,
                y,
                44,
                30,
                tilt,
                if code == Enter { Green } else { Silver },
            );
            add_key_code(
                keys,
                code,
                if code == EcSw { 0x83 } else { code as u8 },
                x,
                y,
                86,
                60,
            );
            match code {
                Del | EcSw | Space | Exit | Help | Enter => label(c, main, x, y - 1, 24, 48, BLACK),
                Left | Right | Down | Up => {
                    let dir = match code {
                        Left => (-1, 0),
                        Right => (1, 0),
                        Down => (0, 1),
                        _ => (0, -1),
                    };
                    c.triangle(x - 10, y + 2, 17, dir, BLACK);
                }
                Zy => star(c, x - 13, y + 5, 6),
                Input => c.fill(rect((x - 21) as usize, (y - 1) as usize, 10, 11), BLACK),
                PgUp => c.fill(rect((x - 23) as usize, (y - 1) as usize, 20, 4), WHITE),
                P => label(c, main, x, y, 38, 23, BLACK),
                I => c.fill(rect((x - 12) as usize, (y - 13) as usize, 4, 28), BLACK),
                _ => label(
                    c,
                    main,
                    x - if matches!(code, W | C | O | T | Y | U | B | G | H | J | N | M) {
                        15
                    } else {
                        12
                    },
                    y + 3,
                    if code == Key0 { 32 } else { 38 },
                    match code {
                        W => 31,
                        Key0 => 16,
                        _ => 25,
                    },
                    BLACK,
                ),
            }
            let u = x + 17;
            let v = y - 10;
            match code {
                T | Y | U | G | H | J | B | N | M | Key0 | Input => {
                    let v = if row == 3 { y - 4 } else { y - 7 };
                    c.ellipse(u, v, 18, 17, 0x0093_9396);
                    c.ellipse(u, v, 16, 16, WHITE);
                    c.ellipse_vgrad(u, v, 15, 15, 0x00E8_E9EC, 0x00D5_D6D9);
                    if code == Input {
                        c.ellipse(u, v, 6, 6, WHITE);
                        c.ellipse(u, v, 5, 5, 0x008C_8C8F);
                    } else {
                        label(c, sub, u, v, 29, 15, BLACK);
                    }
                }
                I => {
                    c.fill(rect((u - 8) as usize, (v - 1) as usize, 17, 3), WHITE);
                    for dy in [-7, 7] {
                        c.ellipse(u, v + dy, 2, 2, WHITE);
                    }
                }
                D => radical(c, x + 3, v + 2, WHITE),
                Z => {
                    label(c, "x", x + 9, y - 7, 25, 13, WHITE);
                    label(c, "y", x + 20, y - 15, 17, 10, WHITE);
                }
                K => {
                    for sign in [-1, 1] {
                        c.poly(
                            &[(-8, -6), (-6, -8), (8, 6), (6, 8)]
                                .map(|(i, j)| (u + i, v + j * sign)),
                            WHITE,
                        );
                    }
                }
                Left | Down | Up => label(c, sub, u + 2, y - 5, 31, 20, WHITE),
                _ if !sub.is_empty() => {
                    let (size, w) = match code {
                        R | V => (24, 19),
                        A => (22, 18),
                        C => (21, 32),
                        W | E | S => (22, 30),
                        X => (21, 30),
                        _ => (22, 28),
                    };
                    label(c, sub, u, v, size, w, WHITE);
                }
                _ => {}
            }
        }
    }
    captions(c);
}
pub(super) fn draw(c: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(51);
    case(c);
    lid(c);
    speaker(c);
    hinge(c);
    controls(c, &mut keys);
    keyboard(c, &mut keys);
    keys
}
#[test]
fn preview_buttons_have_independent_highlights() {
    use crate::DeviceSkin;
    use bbkemu_core::model::MODEL_717;
    let skin = DeviceSkin::code(&MODEL_717, 4).unwrap();
    for (x, y, key) in [
        (505, 882, BbkKey::Spk),
        (642, 882, BbkKey::Download),
        (338, 882, BbkKey::HomeMenu),
        (1053, 1052, BbkKey::Exit),
        (1053, 1137, BbkKey::Help),
        (311, 1225, BbkKey::Space),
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
    assert_eq!(codes.len(), 51);
}
