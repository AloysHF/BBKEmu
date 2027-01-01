//! Code-drawn BA768 shell, measured in the 1081 by 1377 reference space.

use super::{add_key, add_key_code, mix, Canvas, KeyRegion, Rect};
use bbkemu_core::input::BbkKey;

pub(super) const SOURCE: (usize, usize) = (1081, 1377);
pub(super) const DEVICE: Rect = rect(0, 0, 1081, 1377);
pub(super) const GLASS: Rect = rect(203, 145, 676, 344);
pub(super) const COLOUR: bool = false;

const BLACK: u32 = 0x0008_080A;
const WHITE: u32 = 0x00F9_F9FA;
const BLUE: u32 = 0x0007_2ABC;
const SILVER: u32 = 0x00CE_CFD5;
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

// The blue lid and silver keyboard have different corner radii and curvature.
fn case(c: &mut Canvas) {
    c.rounded_vgrad(rect(465, 0, 148, 32), 13, WHITE, 0x0044_4148);
    c.rounded_vgrad(rect(474, 3, 129, 17), 5, WHITE, 0x005D_6069);
    for x in 0..1081i32 {
        let offset = (x - 537).abs();
        let crown = 13 + (offset * offset + 8100) / 16200;
        let side = 529 - offset;
        let shoulder = |d: i32, r: i32| {
            r - ((r * r - (r - d).max(0).pow(2)).max(0) as f32)
                .sqrt()
                .round() as i32
        };
        if side >= 0 {
            let top = crown + shoulder(side, 40);
            let step = (315 - (x - 537).abs()).clamp(0, 20);
            let foot = 644 + step / 2;
            let panel = mix(
                0x00D4_D5DC,
                if x < 500 { 0x00C9_CBD2 } else { 0x00BF_C1CA },
                (540 - offset) as u32,
                offset as u32,
            );
            for y in top..660 {
                let u = (40 - side).max(0);
                let v = (40 + crown - y).max(0);
                let depth = (40 - ((u * u + v * v) as f32).sqrt().round() as i32).max(0) as usize;
                let color = if depth >= 30 && y < foot {
                    panel
                } else if y >= foot && side > 16 {
                    tone(
                        (y - foot) as usize,
                        &[
                            (0, 0x0012_1926),
                            (3, 0x00AC_B8C9),
                            (6, 0x005C_6881),
                            (14, 0x0029_3143),
                        ],
                    )
                } else {
                    tone(
                        depth,
                        &[
                            (0, 0x004B_5368),
                            (4, 0x0079_879F),
                            (8, 0x0054_6077),
                            (15, 0x0020_293C),
                            (18, 0x000D_1523),
                            (22, 0x0034_4055),
                            (24, 0x001B_2230),
                            (27, 0x00E4_E6ED),
                            (30, panel),
                        ],
                    )
                };
                c.put(x, y, color);
            }
        }
        let dx = (x - 540).abs();
        let bottom = 1376 - (dx * dx + 12000) / 24500 - shoulder(540 - dx, 39);
        for y in 711..=bottom {
            let taper = (1270 - y).max(0);
            let side = 540 - dx - taper / 91;
            if side < 0 || y - 711 < shoulder(side, 17) {
                continue;
            }
            let depth = (bottom - y).min(side) as usize;
            let face = tone(
                (y - 711) as usize,
                &[
                    (0, 0x00D2_D2D9),
                    (35, 0x00D9_DAE0),
                    (216, 0x00CE_CED6),
                    (410, 0x00C0_C1C8),
                    (650, 0x00B6_B7BF),
                ],
            );
            let rim = [
                (0, 0x006D_6C72),
                (6, 0x00A4_A5AB),
                (9, 0x00EC_EDF2),
                (12, 0x0097_969B),
                (14, 0x005E_6069),
                (17, face),
            ];
            let edge = if depth >= 17 {
                face
            } else if side < bottom - y && depth > 0 {
                let fraction = (taper % 91) as u32;
                mix(
                    tone(depth, &rim),
                    tone(depth - 1, &rim),
                    91 - fraction,
                    fraction,
                )
            } else {
                tone(depth, &rim)
            };
            c.put(x, y, edge);
        }
    }
    // Fine silver grain on the keyboard deck.
    for y in 855..1341 {
        for x in (22 + y % 5..1057).step_by(5) {
            c.blend(x, y, WHITE, 25);
            c.blend(x + 2, y, BLACK, 9);
        }
    }
    c.rounded_vgrad(rect(489, 1335, 104, 30), 8, 0x006B_6A73, WHITE);
    c.rounded_vgrad(rect(497, 1339, 88, 23), 3, BLACK, 0x002D_3040);
}

// Both logos are printed in the same slanted geometric lettering.
fn brand(c: &mut Canvas, x: i32, y: i32, ink: u32) {
    let mut stroke = |start: i32, points: &[(i32, i32)]| {
        let pts: Vec<_> = points
            .iter()
            .map(|&(u, v)| (x + start + u + (40 - v) / 4, y + v))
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
fn emblem(c: &mut Canvas, x: i32, y: i32, ink: u32) {
    let shape = [
        (1, 0),
        (30, 0),
        (43, 10),
        (16, 10),
        (16, 17),
        (45, 17),
        (45, 22),
        (16, 22),
        (16, 29),
        (45, 29),
        (45, 35),
        (8, 35),
        (0, 25),
        (9, 25),
        (0, 12),
        (9, 12),
    ];
    c.poly(&shape.map(|(u, v)| (x + u, y + v)), ink);
}
fn lid(c: &mut Canvas) {
    for i in 0..14 {
        c.ellipse_alpha(540, 57, 30 + i * 2, 9 + i, BLACK, 9);
    }
    c.rounded_vgrad(rect(487, 23, 108, 42), 10, WHITE, 0x0052_5562);
    c.rounded_vgrad(rect(490, 17, 102, 45), 8, 0x004B_5973, 0x0009_0C17);
    c.rounded(rect(499, 22, 85, 30), 4, 0x0001_040A);
    c.rounded_paint(rect(501, 15, 75, 26), 5, |v| {
        tone(
            v,
            &[
                (0, 0x0056_5660),
                (5, WHITE),
                (9, 0x0066_6771),
                (16, 0x00BB_BCC0),
                (20, 0x001C_222D),
            ],
        )
    });
    c.rounded_vgrad(rect(103, 113, 875, 426), 16, 0x009F_9FA0, 0x0099_999B);
    c.rounded(rect(443, 89, 181, 39), 8, SILVER);
    brand(c, 448, 81, 0x0008_269D);
    c.rounded(rect(202, 144, 678, 346), 10, 0x00BC_BEBF);
    c.rounded(GLASS, 9, 0x000D_1210);
    for y in 146..488 {
        for x in 204..878 {
            let dx = (x - 204).min(877 - x);
            let dy = (y - 146).min(487 - y);
            if dx < 8 && dy < 8 && (8 - dx) * (8 - dx) + (8 - dy) * (8 - dy) > 64 {
                continue;
            }
            let lit = mix(0x008E_9B95, 0x007D_8D86, (488 - y) as u32, (y - 146) as u32);
            let tint = mix(lit, 0x0052_655D, (3500 - x) as u32, (x - 204) as u32);
            let d = (y - 146).min(dx).min((488 - y) * 2).min(19) as u32;
            let shade = (19 - d) * (19 - d);
            c.put(x, y, mix(tint, 0x0021_2A28, 361 - shade, shade));
        }
    }
    for (i, x) in [335, 402, 467, 531, 595, 659, 725, 791]
        .into_iter()
        .enumerate()
    {
        label(c, &(i + 1).to_string(), x, 510, 31, 18, BLACK);
    }
    emblem(c, 93, 545, 0x000C_2B99);
    c.text_centered_bold_stretched("E-DICTIONARY", 243, 571, 24, GREY, 0., 0.94, 2, 1);
    italic(c, "电子词典", 388, 571, 20, 80, BLUE);
    italic(c, "朗文768", 490, 571, 20, 84, BLUE);
    c.line(85, 593, 997, 594, 1, BLACK);
    c.ellipse(133, 615, 10, 10, BLACK);
    italic(c, "朗文出版社", 214, 615, 20, 112, BLACK);
    italic(c, "朗文十万词词典", 371, 615, 20, 156, BLACK);
    for (x, dx) in [(281, 1), (459, -1)] {
        for gap in [0, 4] {
            let u = x + dx * gap;
            c.line(u, 615, u + dx * 6, 607, 1, BLACK);
            c.line(u, 615, u + dx * 4, 623, 1, BLACK);
        }
    }
    c.rounded_ring(rect(695, 600, 280, 31), 1, 2, 0x0021_2026);
    label(c, "http://www.gdbbk.com", 835, 616, 21, 231, BLACK);
}

fn hinge(c: &mut Canvas) {
    c.rounded_vgrad(rect(103, 684, 874, 36), 8, 0x00B6_B7BE, 0x00D3_D5DC);
    c.rounded_paint(rect(176, 658, 709, 31), 5, |v| {
        tone(
            v,
            &[
                (0, BLACK),
                (8, 0x005A_687F),
                (16, 0x0019_2539),
                (19, 0x00D3_D8E1),
                (21, 0x0031_384B),
                (29, 0x0053_5963),
            ],
        )
    });
    c.rounded(rect(383, 660, 330, 46), 4, 0x0010_1724);
    for (x, y, w, h) in [(8, 660, 108, 50), (395, 665, 308, 40), (957, 660, 114, 50)] {
        c.rounded_paint(rect(x, y, w, h), 6, |v| {
            tone(
                v * 100 / h,
                &[
                    (0, 0x0048_484E),
                    (5, 0x00CF_CFD2),
                    (18, 0x009C_9CA0),
                    (40, 0x00F7_F7F8),
                    (53, 0x00B8_B8BC),
                    (78, 0x005B_5A60),
                    (94, 0x006C_6C70),
                    (100, BLACK),
                ],
            )
        });
    }
    for (x, radii) in [(103, [7, 29, 29, 7]), (847, [29, 7, 7, 29])] {
        c.rounded_corners_vgrad(rect(x, 655, 130, 61), radii, 0x0010_1726, BLACK);
        c.rounded_corners_paint(rect(x + 3, 658, 124, 53), radii.map(|r| r - 3), |v| {
            tone(
                v,
                &[
                    (0, 0x0044_5067),
                    (10, 0x005A_6B87),
                    (18, 0x008D_9CB7),
                    (26, 0x004C_5A75),
                    (46, 0x0021_2939),
                    (52, 0x002E_374B),
                ],
            )
        });
        let glint = if x == 103 { 199 } else { 882 };
        for radius in 1..=9 {
            c.ellipse_alpha(glint, 676, 2 * radius, radius, WHITE, 16);
        }
    }
}

fn switches(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    c.rounded_vgrad(rect(18, 727, 1045, 128), 16, 0x004D_4E51, 0x007F_7E84);
    c.rounded_vgrad(rect(21, 730, 1039, 121), 13, 0x00EE_EEF0, 0x00F0_F0F3);
    c.rounded_vgrad(rect(23, 733, 1035, 115), 11, 0x00DA_DAE2, 0x00CF_D0D8);
    label(c, "ON/OFF", 115, 755, 19, 81, BLACK);
    c.ellipse(117, 804, 26, 25, BLACK);
    c.ellipse_vgrad(117, 804, 24, 24, 0x00B2_B1B5, 0x0039_3739);
    c.ellipse_vgrad(117, 803, 21, 21, WHITE, 0x006B_6B70);
    for y in -17..=17 {
        for x in -17..=17 {
            let r = x * x + y * y;
            if r <= 289 {
                c.put(
                    117 + x,
                    802 + y,
                    mix(0x0095_959E, WHITE, (x * x + 1) as u32, (y * y + 1) as u32),
                );
            }
        }
    }
    add_key(keys, BbkKey::OnOff, 117, 804, 52, 51);
    for (key, x, word) in [
        (BbkKey::EcSj, 237, "朗文词典"),
        (BbkKey::EcSw, 351, "汉英词典"),
        (BbkKey::HomeMenu, 464, "应试词汇"),
    ] {
        label(c, word, x, 764, 19, 84, BLACK);
        c.rounded(rect(x as usize - 42, 786, 84, 39), 15, WHITE);
        c.rounded(rect(x as usize - 41, 788, 82, 35), 13, BLACK);
        c.rounded_vgrad(
            rect(x as usize - 39, 790, 78, 31),
            11,
            0x00CF_CED0,
            0x004A_484B,
        );
        c.rounded_vgrad(rect(x as usize - 35, 792, 70, 24), 9, WHITE, 0x00B6_B6BB);
        add_key(keys, key, x, 805, 82, 37);
    }
    brand(c, 808, 748, GREY);
    emblem(c, 570, 788, GREY);
    c.text_centered_bold_stretched("E-DICTIONARY", 720, 813, 26, GREY, 0., 0.94, 2, 1);
    italic(c, "朗文词典", 871, 813, 22, 95, GREY);
    italic(c, "网络下载", 982, 813, 22, 97, GREY);
}

fn function_keys(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (code, x, cap, word) in [
        (BbkKey::EcSj, 91, "记 事", "名 片"),
        (BbkKey::HomeMenu, 206, "换 算", "计 算"),
        (BbkKey::Ce, 321, "测 验", "提 醒"),
        (BbkKey::Spk, 435, "游 戏", "通 讯"),
        (BbkKey::Key0, 548, "其 他", "时 间"),
        (BbkKey::Key1, 661, "F1", "插入"),
        (BbkKey::Key2, 772, "F2", "删除"),
        (BbkKey::Key3, 884, "F3", "查找"),
        (BbkKey::Key4, 996, "F4", "修改"),
    ] {
        if x < 600 {
            label(c, cap, x + 4, 869, 22, 52, BLACK);
            c.rounded(rect(x as usize - 43, 885, 86, 52), 14, 0x00EF_EFF2);
            c.rounded_vgrad(rect(x as usize - 41, 887, 82, 48), 12, 0x003A_5152, BLACK);
            c.rounded_vgrad(
                rect(x as usize - 38, 890, 76, 40),
                10,
                0x004C_6664,
                0x0012_302F,
            );
            c.rounded_vgrad(
                rect(x as usize - 36, 894, 72, 31),
                8,
                0x002C_4746,
                0x0020_403D,
            );
            label(c, word, x, 909, 24, 55, WHITE);
        } else {
            label(c, cap, x, 869, 24, 30, BLACK);
            c.ellipse(x, 912, 42, 30, 0x00E2_E3E6);
            c.ellipse_vgrad(x, 912, 40, 28, 0x0040_5355, BLACK);
            c.ellipse_vgrad(x, 911, 37, 25, 0x0043_615E, 0x0013_3331);
            c.ellipse_vgrad(x, 911, 34, 21, 0x002D_4A49, 0x0021_3F3C);
            label(c, word, x, 909, 24, 47, WHITE);
        }
        // These preview-only functions share logical keys with other buttons.
        let contact = match code {
            BbkKey::EcSj => 0x80,
            BbkKey::HomeMenu => 0x81,
            BbkKey::Key0 => 0x82,
            _ => code as u8,
        };
        add_key_code(
            keys,
            code,
            contact,
            x,
            911,
            82,
            if x < 600 { 48 } else { 56 },
        );
    }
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
    c.rounded_vgrad(area(-3), 15, 0x00EC_EBEF, 0x00DA_D9DF);
    c.rounded_vgrad(area(-2), 14, 0x00C3_BEB3, 0x0086_8585);
    c.rounded_vgrad(area(0), 12, 0x002C_2922, BLACK);
    let (highlight, top, face, shadow, base) = if enter {
        (
            0x0093_C5C8,
            0x0067_9D9B,
            0x0061_9898,
            0x0047_7471,
            0x0022_3938,
        )
    } else {
        (
            0x00FA_EDD0,
            0x00DC_CEB0,
            0x00D5_C8A9,
            0x00B1_A585,
            0x0064_5C44,
        )
    };
    let end = h as usize - 5;
    c.rounded_paint(area(2), 10, |v| {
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
    c.ellipse(x, y, 18, 21, 0x0088_8073);
    c.ellipse_vgrad(x, y - 1, 17, 20, 0x00EA_E9EC, WHITE);
    c.ellipse(x, y - 1, 15, 18, WHITE);
    if digit == "." {
        c.ellipse(x, y, 7, 7, BLACK);
    } else {
        c.text_centered_bold_stretched(digit, x, y - 1, 35, BLACK, 0., 0.92, 2, 1);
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
    for (x, base, width) in [(99, "sin", 30), (199, "cos", 39), (303, "tan", 34)] {
        label(c, base, x, 950, 24, width, BLACK);
        label(c, "-1", x + width / 2 + 7, 945, 14, 14, BLACK);
    }
    for (word, x, y, size, width) in [
        ("hyp", 408, 950, 24, 42),
        ("#", 924, 949, 23, 14),
        ("@", 1024, 949, 21, 21),
        ("10", 102, 1039, 21, 26),
        ("e", 212, 1041, 22, 13),
        ("x", 408, 1041, 22, 14),
        ("2", 420, 1036, 13, 10),
        ("?", 822, 1040, 21, 13),
        (")", 114, 1128, 18, 8),
        ("X!", 207, 1127, 22, 26),
        ("SHIFT", 195, 1218, 20, 59),
        ("继续", 502, 1218, 19, 40),
    ] {
        label(c, word, x, y, size, width, BLACK);
    }
    for x in [120, 223, 298] {
        label(c, "x", x, 1035, 14, 9, BLACK);
    }
    radical(c, 303, 1039, BLACK);
    label(c, "y", 321, 1041, 15, 9, BLACK);
    c.fill(rect(923, 1032, 3, 15), BLACK);
    for sign in [-1, 1] {
        c.poly(
            &[(-7, -3), (-6, -5), (7, 3), (6, 5)].map(|(x, y)| (924 + x, 1039 + sign * y)),
            BLACK,
        );
    }
    c.ellipse_ring(295, 1126, 5, 5, 2, BLACK);
    for x in [306, 316, 322] {
        c.poly(
            &[(x, 1131), (x + 3, 1121), (x + 5, 1121), (x + 2, 1131)],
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
            (PgUp, "", "M−"),
        ],
        [
            (Z, "Z", "("),
            (X, "X", "π"),
            (C, "C", "Exp"),
            (V, "V", "C"),
            (B, "B", "1"),
            (N, "N", "2"),
            (M, "M", "3"),
            (Up, "", "−"),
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
        (996, 61, [87, 191, 294, 397, 499, 598, 698, 797, 898, 1001]),
        (1083, 62, [87, 192, 294, 397, 499, 599, 699, 799, 900, 1002]),
        (1173, 63, [87, 191, 294, 397, 500, 600, 700, 801, 903, 1004]),
        (1266, 68, [85, 190, 293, 397, 499, 599, 700, 800, 902, 1004]),
    ];
    for (row, (y, h, xs)) in rows.into_iter().zip(layout) {
        for (col, ((code, main, sub), x)) in row.into_iter().zip(xs).enumerate() {
            let w = if col < 3 || h == 68 { 80 } else { 78 };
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
                    label(c, main, x - 9, y - 13, 23, 47, BLACK);
                    if code == Space {
                        for dy in [9, 17] {
                            c.fill(rect((x + 5) as usize, (y + dy) as usize, 17, 3), BLUE);
                        }
                    } else {
                        label(c, sub, x + 15, y + 13, 24, 33, BLUE);
                    }
                }
                EcSw | Input => label(c, main, x, y - 2, 23, 63, BLACK),
                Help => label(c, main, x, y - 2, 26, 52, BLACK),
                Key0 => {
                    label(c, "符", x - 17, y - 13, 22, 22, BLACK);
                    label(c, "号", x - 17, y + 11, 22, 22, BLACK);
                    badge(c, x + 17, y, sub);
                }
                Space => {
                    c.fill(rect((x - 20) as usize, (y - 8) as usize, 12, 13), BLACK);
                    badge(c, x + 17, y - 1, sub);
                }
                Left | Right => {
                    c.triangle(x, y - 2, 14, (if code == Left { -1 } else { 1 }, 0), BLACK)
                }
                Up | Down => {
                    c.triangle(
                        x - 13,
                        y - 2,
                        14,
                        (0, if code == Up { -1 } else { 1 }),
                        BLACK,
                    );
                    label(c, sub, x + 17, y + 2, 34, 24, BLUE);
                }
                PgUp | PgDn => {
                    for v in [-10, 6] {
                        c.triangle(
                            x - 16,
                            y + v,
                            10,
                            (0, if code == PgUp { -1 } else { 1 }),
                            BLACK,
                        );
                    }
                    label(c, sub, x + 15, y + 4, 24, 34, BLUE);
                }
                _ => {
                    let shift = match code {
                        I => -18,
                        C | O | P | V => -20,
                        _ => -17,
                    };
                    let width = match code {
                        W => 34,
                        I => 11,
                        L => 20,
                        _ => 26,
                    };
                    label(c, main, x + shift, y - 5, 40, width, BLACK);
                    match code {
                        T | Y | U | G | H | J | B | N | M => badge(c, x + 18, y - 3, sub),
                        I => {
                            c.fill(rect((x + 7) as usize, (y - 1) as usize, 20, 3), BLUE);
                            for v in [-8, 9] {
                                c.ellipse(x + 17, y + v, 2, 3, BLUE);
                            }
                        }
                        D => {
                            label(c, "x", x + 8, y + 8, 25, 14, BLUE);
                            label(c, "y", x + 22, y - 4, 17, 12, BLUE);
                        }
                        F => radical(c, x + 4, y + 4, BLUE),
                        K => label(c, "×", x + 17, y + 4, 32, 22, BLUE),
                        _ => {
                            let (dx, size, w) = match code {
                                Q => (16, 24, 29),
                                W | E => (17, 24, 33),
                                R => (16, 23, 34),
                                O => (18, 26, 24),
                                P => (15, 23, 35),
                                A => (16, 23, 31),
                                S => (20, 24, 19),
                                L => (17, 23, 32),
                                Z => (24, 23, 10),
                                X => (17, 30, 20),
                                C => (15, 23, 37),
                                V => (23, 24, 17),
                                _ => unreachable!(),
                            };
                            label(c, sub, x + dx, y + 5, size, w, BLUE);
                        }
                    }
                }
            }
        }
    }
    captions(c);
}

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(53);
    case(canvas);
    lid(canvas);
    hinge(canvas);
    switches(canvas, &mut keys);
    function_keys(canvas, &mut keys);
    keyboard(canvas, &mut keys);
    keys
}

#[test]
fn preview_buttons_have_independent_highlights() {
    use crate::DeviceSkin;
    use bbkemu_core::model::MODEL_768;
    let skin = DeviceSkin::code(&MODEL_768, 4).unwrap();
    for (x, y, key) in [
        (1002, 1084, BbkKey::PgUp),
        (903, 1173, BbkKey::Help),
        (1004, 1173, BbkKey::PgDn),
        (397, 1266, BbkKey::Space),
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
