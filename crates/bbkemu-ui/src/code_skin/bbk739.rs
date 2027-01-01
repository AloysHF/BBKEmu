//! Code-drawn BA739 shell, measured in the 1071 by 1432 reference space.

use super::{add_key, add_key_code, mix, Canvas, KeyRegion, Rect};
use bbkemu_core::input::BbkKey;

pub(super) const SOURCE: (usize, usize) = (1071, 1432);
pub(super) const DEVICE: Rect = rect(0, 0, 1071, 1432);
pub(super) const GLASS: Rect = rect(179, 129, 670, 278);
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
fn brand(c: &mut Canvas, x: i32, y: i32, h: i32, ink: u32) {
    let mut stroke = |start: i32, points: &[(i32, i32)]| {
        let pts: Vec<_> = points
            .iter()
            .map(|&(u, v)| (x + (start + u + (40 - v) / 4), y + v * h / 40))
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

const NAVY: u32 = 0x000E_3977;
const CYAN: u32 = 0x0000_91D9;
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
fn body(c: &mut Canvas) {
    for x in 0..1071 {
        let dx = (535i32 - x).abs();
        let crown = dx * dx / 9200;
        let foot = 1431 - dx * dx / 10900;
        let side = 535 - dx;
        let lip = 662 + (440 - dx).clamp(0, 14) / 2 + (324 - dx).clamp(0, 18) / 2;
        for y in crown..697 {
            let d = inset(side - 7, y - crown, 48);
            if d < 0 || inset(side - 7, 694 - y, 25) < 0 {
                continue;
            }
            let silver = mix(0x00D1_D4DC, 0x00C5_CAD6, (675 - y).max(0) as u32, y as u32);
            let depth = d.min(lip - y + 18);
            let color = if depth < 0 {
                0x0035_619E
            } else {
                tone(
                    depth as usize,
                    &[
                        (0, 0x005A_82CA),
                        (6, 0x0088_AEF1),
                        (9, 0x00AC_CDFF),
                        (12, 0x0087_ADEE),
                        (16, 0x0041_66A3),
                        (19, 0x0013_2A4A),
                        (22, 0x006B_778E),
                        (24, WHITE),
                        (29, 0x00E2_E4ED),
                        (31, WHITE),
                        (33, silver),
                    ],
                )
            };
            c.put(x, y, color);
        }
        for y in 724..=foot {
            let d = inset(side - 1, foot - y, 42).min(inset(side - 1, y - 724, 12));
            if d < 0 {
                continue;
            }
            let depth = inset(side - 1, foot - y, 42);
            let face = tone(
                (y - 724) as usize,
                &[
                    (0, 0x00DF_E1E8),
                    (170, 0x00BD_BECA),
                    (204, 0x00BD_BFC8),
                    (206, BLACK),
                    (209, 0x00EF_F0F2),
                    (213, 0x00D5_D6DC),
                    (665, 0x00B5_B8C3),
                ],
            );
            let edge = depth.min(y - 712);
            let shade = mix(face, 0x00EE_EFF5, 520, (410 - x).max(0) as u32 / 2);
            let color = tone(
                edge as usize,
                &[
                    (0, 0x00B1_B3BF),
                    (5, 0x00E5_E6EC),
                    (17, 0x00DE_DFE6),
                    (19, WHITE),
                    (21, 0x0068_6972),
                    (23, WHITE),
                    (24, shade),
                ],
            );
            c.put(x, y, color);
        }
    }
    c.rounded_vgrad(rect(495, 1376, 67, 34), 3, WHITE, 0x0078_7980);
    c.rounded_paint(rect(497, 1379, 63, 29), 2, |v| {
        tone(
            v,
            &[
                (0, BLACK),
                (16, 0x0046_4749),
                (20, 0x0084_858B),
                (23, BLACK),
                (28, 0x005F_6267),
            ],
        )
    });
}
fn hinge(c: &mut Canvas) {
    c.rounded_vgrad(rect(1, 671, 1069, 54), 15, WHITE, 0x009B_9DA2);
    c.rounded_vgrad(rect(3, 674, 1065, 47), 13, 0x00E3_E4EA, 0x00CC_CDD2);
    c.rounded(rect(152, 674, 754, 30), 8, 0x0010_1C37);
    c.rounded_vgrad(rect(154, 678, 750, 18), 5, 0x00A8_C9FF, 0x0034_5D9B);
    c.fill(rect(201, 697, 668, 28), 0x00EA_EBF1);
    c.fill(rect(536, 678, 180, 37), BLACK);
    c.fill(rect(541, 677, 168, 36), 0x0070_7379);
    c.rounded_paint(rect(543, 678, 164, 34), 2, |v| {
        tone(
            v,
            &[
                (0, 0x004F_5156),
                (11, 0x00C1_C2C6),
                (15, WHITE),
                (20, 0x00C1_C2C4),
                (32, 0x0050_5052),
            ],
        )
    });
    for x in [92, 855] {
        c.rounded(rect(x, 668, 126, 59), 14, 0x0007_1726);
        c.rounded_paint(rect(x + 2, 670, 122, 53), 12, |v| {
            tone(
                v,
                &[
                    (0, 0x0036_589B),
                    (4, 0x0085_AEF4),
                    (16, 0x007D_A8ED),
                    (20, 0x00B4_D2FF),
                    (25, 0x007D_A9ED),
                    (46, 0x0055_83C9),
                    (52, 0x0028_5892),
                ],
            )
        });
    }
}
fn emblem(c: &mut Canvas, x: i32, y: i32, w: i32, ink: u32) {
    for (dy, color) in [(1, WHITE), (0, ink)] {
        c.poly(
            &[
                (2, 0),
                (31, 0),
                (44, 10),
                (17, 10),
                (14, 13),
                (17, 16),
                (46, 16),
                (49, 19),
                (46, 22),
                (17, 22),
                (14, 25),
                (17, 28),
                (48, 28),
                (48, 32),
                (44, 34),
                (17, 34),
                (14, 39),
                (0, 27),
                (1, 24),
                (9, 24),
                (0, 14),
                (2, 12),
                (10, 12),
                (0, 3),
            ]
            .map(|(u, v)| (x + u * w / 49, y + v * w / 49 + dy)),
            color,
        );
    }
}
fn panel(c: &mut Canvas) {
    for row in 0..11 {
        for col in 0..20 {
            let x = 94 + (col * 311 + 9) / 19;
            let y = 756 + (row * 154 + 5) / 10;
            c.ellipse(x, y, 6, 6, 0x00EC_EDF2);
            c.ellipse(x, y, 5, 5, BLACK);
        }
    }
    brand(c, 799, 769, 39, WHITE);
    brand(c, 798, 768, 39, 0x0074_757B);
    emblem(c, 478, 859, 58, GREY);
    label(c, "E-DICTIONARY", 647, 885, 26, 181, GREY);
    italic(c, "真人发音", 820, 883, 23, 106, GREY);
    italic(c, "网络下载", 940, 883, 23, 107, GREY);
}
fn lid(c: &mut Canvas) {
    for x in 92..980 {
        let dx = (x - 536i32).abs();
        let top = 75 + dx * dx / 9420;
        let bottom = 485 - dx * dx / 12300;
        for y in top..=bottom {
            let side = (x - 92).min(979 - x);
            let d = inset(side, (y - top).min(bottom - y), 10);
            if d < 0 {
                continue;
            }
            let blue = mix(0x0058_8FD5, 0x0046_80CB, (485 - y) as u32, (y - 75) as u32);
            let col = if d == 0 && y > 400 {
                0x00E9_EEF5
            } else {
                tone(
                    d as usize,
                    &[(0, 0x001C_5490), (2, 0x0045_7DC1), (13, blue)],
                )
            };
            c.put(x, y, col);
        }
    }
    c.poly(&[(447, 54), (640, 54), (622, 108), (433, 108)], 0x00CE_D3DE);
    brand(c, 444, 59, 43, 0x0007_1957);
    c.rounded(rect(178, 128, 672, 280), 9, 0x008F_B5DF);
    c.rounded(GLASS, 8, 0x0011_2426);
    for y in 130..406 {
        let face = tone(
            (y - 130) as usize,
            &[
                (0, 0x001E_3130),
                (6, 0x007C_9088),
                (18, 0x00A5_BAB2),
                (266, 0x00A1_B5AF),
                (276, 0x009F_B2AF),
            ],
        );
        for x in 180..848 {
            let d = inset((x - 180).min(847 - x), (y - 130).min(405 - y), 6);
            if d >= 0 {
                let w = (13 - (x - 180).min(847 - x)).max(0) as u32;
                c.put(x, y, mix(face, 0x0034_4640, 230 - w * w, w * w));
            }
        }
    }
    for (y, word) in [
        (175, "同 义"),
        (201, "反 义"),
        (227, "派 生"),
        (255, "复 合"),
    ] {
        c.ellipse(857, y + 1, 19, 8, 0x0011_4387);
        c.ellipse(856, y, 19, 8, WHITE);
        c.ellipse_vgrad(856, y, 17, 6, 0x00F7_F9FB, 0x00D0_DAEB);
        label(c, word, 908, y - 6, 21, 49, WHITE);
    }
    for (i, x) in [283, 360, 435, 509, 584, 660].into_iter().enumerate() {
        c.rounded_vgrad(rect(x - 18, 424, 36, 36), 3, WHITE, 0x0044_6CAB);
        c.rounded_vgrad(rect(x - 17, 425, 34, 34), 2, 0x00EA_EDF4, 0x00D6_DDEA);
        label(c, &(i + 1).to_string(), x as i32, 442, 28, 15, 0x000D_2460);
    }
    c.rounded(rect(498, 8, 70, 36), 4, BLACK);
    c.rounded_paint(rect(501, 5, 65, 36), 5, |y| {
        tone(
            y,
            &[
                (0, 0x0087_AFF2),
                (5, 0x00B1_D1FF),
                (8, 0x0082_AFF1),
                (30, 0x007C_A6E4),
                (35, 0x0031_5D97),
            ],
        )
    });
    emblem(c, 101, 497, 48, 0x009C_9EA4);
    label(c, "E-DICTIONARY", 250, 523, 23, 166, GREY);
    italic(c, "电子词典", 396, 523, 20, 74, GREY);
    italic(c, "BA739", 486, 523, 22, 68, GREY);
    c.fill(rect(80, 556, 914, 2), NAVY);
    for (x, y) in [(120, 586), (164, 618)] {
        c.ellipse(x, y, 10, 10, WHITE);
        c.ellipse(x, y, 9, 9, 0x0011_56A6);
    }
    italic(c, "上海译文出版社《新英汉小词典》", 301, 585, 23, 316, NAVY);
    italic(
        c,
        "商务印书馆国际有限公司《汉英双解新华字典》",
        412,
        617,
        23,
        444,
        NAVY,
    );
    c.rounded_ring(rect(696, 597, 268, 30), 1, 2, NAVY);
    label(c, "http://www.gdbbk.com", 830, 611, 22, 221, NAVY);
    books(c);
}
// Draw type at twice its final size before projecting each book onto the lid.
fn books(c: &mut Canvas) {
    let mut right = Canvas::new(174, 234, 0x00DF_0814);
    right.fill(rect(3, 24, 168, 2), 0x00F2_8A65);
    label(&mut right, "汉英双解", 87, 42, 23, 103, WHITE);
    right.text_centered_bold_stretched("新华字典", 87, 73, 31, WHITE, 0., 1.12, 2, 1);
    right.fill(rect(55, 96, 64, 2), 0x00ED_7520);
    right.fill(rect(39, 105, 96, 2), 0x00ED_7520);
    label(&mut right, "(下)", 87, 122, 23, 41, WHITE);
    for x in 0..174 {
        let t = x as f32 / 174.;
        for (y, col) in [(209, 0x00F6_7D0D), (191, 0x00FF_B715), (165, 0x00FF_D504)] {
            let y = y - (t * t * t * 32.) as usize;
            right.fill(rect(x, y, 1, if col == 0x00FF_D504 { 27 } else { 19 }), col);
        }
    }
    let mut left = Canvas::new(166, 219, 0x0000_327B);
    for (word, y, w) in [
        ("A NEW POCKET", 17, 130),
        ("ENGLISH CHINESE", 33, 146),
        ("DICTIONARY", 50, 104),
    ] {
        label(&mut left, word, 83, y, 13, w, WHITE);
    }
    label(&mut left, "新英汉小词典", 83, 86, 23, 156, WHITE);
    left.fill(rect(0, 110, 166, 109), 0x00D8_0917);
    for x in 0..166 {
        left.fill(
            rect(x, 110, 1, 24),
            mix(0x00FF_C438, 0x00AE_093F, (166 - x) as u32, x as u32),
        );
    }
    label(&mut left, "修订版", 85, 122, 23, 58, WHITE);
    left.poly(
        &[(101, 211), (145, 135), (166, 135), (166, 216)],
        0x0068_8327,
    );
    left.poly(&[(117, 219), (166, 143), (166, 219)], 0x00FF_D200);
    left.ellipse_ring(36, 177, 8, 8, 2, 0x00FF_B56F);
    left.ellipse(36, 177, 3, 4, WHITE);
    for (book, x0, y0, tilt) in [(&right, 902, 431, 0.16), (&left, 806, 451, -0.043)] {
        for y in 422..583 {
            for x in 796..1006 {
                let u = (x - x0) as f32 + tilt * (y - y0) as f32;
                let v = (y - y0) as f32 - tilt * u;
                let i = (u * 2.).floor() as i32;
                let j = (v * 2.).floor() as i32;
                let d = inset(
                    i.min(book.width as i32 - 1 - i),
                    j.min(book.height as i32 - 1 - j),
                    5,
                );
                if d < -18 {
                    continue;
                }
                let ink = if d < -15 {
                    0x0069_6767
                } else if d < -2 {
                    0x00F1_F0F0
                } else if d < 0 {
                    0x004F_4041
                } else {
                    let average = |row: usize| {
                        let index = row * book.width + i as usize;
                        mix(
                            book.pixels[index],
                            book.pixels[index + usize::from(i + 1 < book.width as i32)],
                            1,
                            1,
                        )
                    };
                    mix(
                        average(j as usize),
                        average((j as usize + 1).min(book.height - 1)),
                        1,
                        1,
                    )
                };
                c.put(x, y, ink);
            }
        }
    }
}
fn controls(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    label(c, "ON/OFF", 100, 948, 21, 78, 0x0096_0D17);
    for (x, y, r, top, base) in [
        (95, 985, 25, 0x005A_0712, 0x0091_131B),
        (984, 982, 33, 0x003C_3A24, 0x0014_110D),
    ] {
        c.ellipse_vgrad(x, y, r + 2, r + 1, WHITE, 0x008D_8C8F);
        c.ellipse_vgrad(x, y, r, r - 1, top, base);
    }
    c.ellipse_vgrad(95, 985, 22, 21, 0x00F2_4158, 0x00BF_1220);
    c.ellipse(95, 986, 20, 18, 0x00C9_182B);
    c.ellipse_vgrad(984, 982, 30, 30, 0x00F2_F1E6, 0x00C8_C6AD);
    label(c, "目录", 985, 983, 24, 47, BLACK);
    add_key(keys, OnOff, 95, 985, 50, 48);
    add_key(keys, HomeMenu, 984, 982, 63, 63);
    for (code, word, x, w) in [
        (Spk, "发 音", 191, 82),
        (Download, "下 载", 294, 85),
        (EcSj, "英汉词典", 411, 101),
        (EcSw, "汉英词典", 535, 99),
        (Dlg, "新华双解", 655, 100),
        (Ce, "同/反", 771, 87),
        (Key0, "派/复", 880, 89),
    ] {
        let gold = w > 95;
        let (top, face, base) = if gold {
            (0x00EB_D8A3, 0x00BB_A057, 0x008A_753B)
        } else {
            (0x009D_CFDF, 0x0036_80A0, 0x0015_5169)
        };
        // A rounded end faces outwards on each pair of blue switches.
        let left = x - w / 2;
        let right = left + w - 1;
        for v in -28i32..=28 {
            for u in left - 2..=right + 2 {
                let side = (u - left).min(right - u);
                let r = if gold {
                    17
                } else if (x == 191 || x == 771) == (u < x) {
                    25
                } else {
                    13
                };
                let d = inset(side, 26 - v.abs(), r);
                if d < -2 {
                    continue;
                }
                let edge = if gold { 0x003C_2A10 } else { 0x0004_2133 };
                let color = match d {
                    -2..=-1 => mix(WHITE, 0x0093_9298, (28 - v) as u32, (28 + v) as u32),
                    0..=1 => edge,
                    2..=5 => mix(
                        mix(top, face, (6 - d) as u32, d as u32),
                        base,
                        (28 - v) as u32,
                        (28 + v) as u32,
                    ),
                    _ => face,
                };
                c.put(u, 982 + v, color);
            }
        }
        label(c, word, x, 982, 23, if gold { 89 } else { 54 }, WHITE);
        add_key_code(
            keys,
            code,
            if code == Key0 { 0x81 } else { code as u8 },
            x,
            982,
            w,
            53,
        );
    }
}
fn cap(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, enter: bool) {
    let area = |i: i32| {
        Rect::centered(
            x as usize,
            y as usize,
            (w - 2 * i) as usize,
            (h - 2 * i) as usize,
        )
    };
    let (edge, top, face, base) = if enter {
        (0x0005_283B, 0x00D5_F9FF, 0x006D_B9CF, 0x0033_738A)
    } else {
        (0x0037_3322, WHITE, 0x00DA_D6C5, 0x00BE_B8A2)
    };
    c.rounded_vgrad(area(-2), 16, WHITE, 0x009A_9895);
    c.rounded(area(0), 15, edge);
    c.rounded_paint(area(2), 13, |v| {
        tone(
            v,
            &[
                (0, top),
                (5, face),
                (h as usize - 11, face),
                (h as usize - 5, base),
            ],
        )
    });
}
fn captions(c: &mut Canvas) {
    for (word, x, w) in [("sin", 96, 29), ("cos", 195, 34), ("tan", 292, 32)] {
        label(c, word, x, 1022, 21, w, BLACK);
        label(c, "-1", x + w / 2 + 8, 1016, 13, 14, BLACK);
    }
    for (word, x, y, size, w) in [
        ("hyp", 394, 1022, 22, 36),
        ("e", 90, 1106, 22, 12),
        ("10", 190, 1106, 21, 22),
        ("x", 291, 1107, 21, 11),
        ("2", 301, 1102, 14, 8),
        ("角度", 394, 1106, 23, 42),
        ("PgUp", 884, 1105, 21, 53),
        ("PgDn", 885, 1188, 21, 53),
        ("n!", 198, 1189, 22, 21),
        ("π", 294, 1189, 24, 19),
        ("SHIFT", 193, 1272, 20, 58),
        (",", 586, 1274, 28, 6),
        ("新增", 686, 1273, 23, 41),
        ("修改", 883, 1273, 20, 42),
    ] {
        label(c, word, x, y, size, w, BLACK);
    }
    for x in [100, 205] {
        label(c, "x", x, 1102, 14, 9, BLACK);
    }
    label(c, "y", 81, 1185, 14, 8, BLACK);
    radical(c, 86, 1189, BLACK);
    label(c, "x", 105, 1191, 14, 9, BLACK);
}
fn badge(c: &mut Canvas, x: i32, y: i32, digit: &str) {
    c.ellipse(x, y, 17, 20, 0x00C1_BEBA);
    c.ellipse(x, y, 16, 19, WHITE);
    c.ellipse_vgrad(x, y, 14, 17, 0x00E6_E6ED, 0x00F0_F0F4);
    if digit == "." {
        c.ellipse(x, y, 5, 5, BLACK);
    } else {
        label(c, digit, x, y, 30, 16, BLACK);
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
            ("▪", Input, "."),
            ("◀", Left, "="),
            ("▼", Down, "+"),
            ("▶", Right, "M+"),
            ("输入", Enter, ""),
        ],
    ];

    let layout = [
        (1065, [90, 191, 290, 389, 486, 584, 683, 782, 882, 982]),
        (1149, [90, 191, 290, 389, 486, 584, 683, 782, 882, 982]),
        (1231, [90, 191, 290, 389, 486, 584, 683, 782, 882, 982]),
        (1317, [89, 191, 290, 389, 487, 584, 683, 782, 882, 983]),
    ];
    for (row, (items, (cy, xs))) in rows.into_iter().zip(layout).enumerate() {
        for ((main, code, sub), x) in items.into_iter().zip(xs) {
            let y = cy + i32::from(row == 3 && x > 480);
            let w = if row == 3 || x < 300 { 79 } else { 76 };
            let h = if row == 3 { 61 } else { 56 };
            cap(c, x, y, w, h, code == Enter);
            add_key_code(
                keys,
                code,
                if code == EcSw { 0x80 } else { code as u8 },
                x,
                y,
                w,
                h,
            );
            match code {
                Del | EcSw | Space | Exit | Help | Enter => label(c, main, x, y, 24, 49, BLACK),
                Left | Right | Down | Up => {
                    let dir = match code {
                        Left => (-1, 0),
                        Right => (1, 0),
                        Down => (0, 1),
                        _ => (0, -1),
                    };
                    c.triangle(x - 15, y + 2, 16, dir, BLACK);
                }
                Zy => star(c, x - 17, y + 2, 6),
                Input => c.fill(rect((x - 22) as usize, (y - 4) as usize, 10, 10), BLACK),
                PgUp => c.fill(rect((x - 25) as usize, y as usize, 20, 4), BLACK),
                P => label(c, main, x - 15, y, 36, 21, BLACK),
                I => c.fill(rect((x - 22) as usize, (y - 13) as usize, 4, 27), BLACK),
                _ => label(
                    c,
                    main,
                    x - if matches!(code, W | E | O | C | S | L) {
                        17
                    } else {
                        15
                    },
                    y + 1,
                    if code == Key0 { 29 } else { 37 },
                    match code {
                        W => 30,
                        Key0 => 14,
                        L => 18,
                        _ => 24,
                    },
                    BLACK,
                ),
            }
            let u = x + if matches!(code, Right | W | R) {
                17
            } else {
                15
            };
            match code {
                T | Y | U | G | H | J | B | N | M | Key0 | Input => badge(c, u, y + 1, sub),
                I => {
                    c.fill(rect((u - 11) as usize, (y - 1) as usize, 21, 3), CYAN);
                    for dy in [-6, 7] {
                        c.ellipse(u, y + dy, 2, 2, CYAN);
                    }
                }
                D => radical(c, x + 3, y + 3, CYAN),
                Z => {
                    label(c, "x", x + 10, y + 4, 24, 12, CYAN);
                    label(c, "y", x + 24, y - 5, 19, 10, CYAN);
                }
                K => {
                    for sign in [-1, 1] {
                        c.poly(
                            &[(-8, -6), (-6, -8), (8, 6), (6, 8)]
                                .map(|(a, b)| (u + a, y + b * sign)),
                            CYAN,
                        );
                    }
                }
                Left | Down | Up => label(c, sub, u + 2, y + 1, 32, 19, CYAN),
                _ if !sub.is_empty() => {
                    let (size, width, dy) = match code {
                        R => (28, 25, 1),
                        V => (26, 17, 1),
                        A => (24, 18, 2),
                        C => (22, 33, 4),
                        W | E | S => (23, 32, 4),
                        X => (22, 30, 4),
                        F => (26, 34, 1),
                        Q => (23, 29, 4),
                        Right => (22, 27, 1),
                        _ => (22, 30, 1),
                    };
                    label(c, sub, u, y + dy, size, width, CYAN);
                }
                _ => {}
            }
        }
    }
    captions(c);
}
pub(super) fn draw(c: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(49);
    body(c);
    lid(c);
    hinge(c);
    panel(c);
    controls(c, &mut keys);
    keyboard(c, &mut keys);
    keys
}
#[test]
fn preview_buttons_have_independent_highlights() {
    use crate::DeviceSkin;
    use bbkemu_core::model::MODEL_739;
    let skin = DeviceSkin::code(&MODEL_739, 4).unwrap();
    for (x, y, key) in [
        (190, 981, BbkKey::Spk),
        (294, 981, BbkKey::Download),
        (984, 981, BbkKey::HomeMenu),
        (982, 1149, BbkKey::Exit),
        (982, 1232, BbkKey::Help),
        (289, 1317, BbkKey::Space),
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
    assert_eq!(codes.len(), 49);
}
