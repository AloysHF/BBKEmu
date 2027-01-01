//! Code-drawn BBK BA758 shell.
//!
//! Coordinates are measured on res/758.png (1104x1380): a blue-rimmed silver clamshell with a slate bezel, blue oval function keys, green digit badges and a blue diamond pad.

use bbkemu_core::input::BbkKey;

use super::{add_key, mix, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1104, 1380);
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 0,
    width: 1104,
    height: 1380,
};
pub(super) const GLASS: Rect = Rect {
    x: 200,
    y: 142,
    width: 692,
    height: 356,
};
pub(super) const COLOUR: bool = false;

const INK: u32 = 0x0014_1720;
const WHITE: u32 = 0x00F4_F7FF;
const BLUE: u32 = 0x000A_3485;

fn rect(x: usize, y: usize, width: usize, height: usize) -> Rect {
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

// The lid bows at the crown and the keyboard bows at the foot.
fn shell(c: &mut Canvas) {
    for x in 0..1104 {
        let dx = (x - 552i32).abs();
        let curve = |radius: i32, inset: i32| {
            let u = (dx - 552 + radius + inset).max(0);
            radius - ((radius * radius - u * u).max(0) as f32).sqrt().round() as i32
        };
        let crown = (dx * dx + 6200) / 12400;
        let top = crown + curve(88, 1);
        let bottom = 684 - curve(32, 1);
        let lid_tone = mix(0x00CE_D7E4, 0x00B9_C3D2, (1104 - x) as u32, x as u32);
        let lower = mix(
            0x00B9_C4D6,
            0x00A4_B2C6,
            (550 - x).max(0) as u32,
            x.min(550) as u32,
        );
        for y in top..bottom {
            let side = 551 - dx;
            // Distance to the rounded shoulder keeps all rim bands concentric.
            let u = (dx - 463).max(0);
            let v = (88 + crown - y).max(0);
            let depth = (88 - ((u * u + v * v) as f32).sqrt().round() as i32).max(0);
            let shade = (y - crown).clamp(0, 120) as usize;
            let face = gradient(
                y as usize,
                &[(0, lid_tone), (495, lid_tone), (550, lower), (647, lower)],
            );
            let col_top = gradient(
                depth as usize,
                &[
                    (0, 0x0054_A4DA),
                    (3, 0x0009_78CB),
                    (9, 0x004A_BAF7),
                    (12, 0x000D_8CE1),
                    (24, 0x0001_7DD1),
                    (27, 0x0001_407E),
                    (31, 0x0009_2546),
                    (34, 0x005C_6B81),
                    (43, face),
                ],
            );
            let col_side = gradient(
                depth as usize,
                &[
                    (0, 0x0015_659D),
                    (5, 0x0001_74C9),
                    (9, 0x0001_5BAC),
                    (14, 0x0001_6EC3),
                    (24, 0x0002_6BC2),
                    (26, 0x0009_375D),
                    (30, face),
                ],
            );
            let mut col = mix(col_top, col_side, (120 - shade) as u32, shade as u32);
            if y >= 645 && side > 27 {
                col = gradient(
                    (y - 645) as usize,
                    &[
                        (0, 0x00FF_FFFF),
                        (3, 0x0030_659A),
                        (9, 0x0035_A9EB),
                        (15, 0x0002_64C2),
                        (20, 0x0001_2D81),
                        (34, 0x0002_55B5),
                    ],
                );
            }
            c.put(x, y, col);
        }
        let foot = 1379 - dx * dx / 16000 - curve(87, 0);
        for y in 684 + curve(45, 0)..foot {
            let d = (foot - y - 1).min((551 - dx) * 3 / 2);
            let mut col = gradient(
                d as usize,
                &[
                    (0, 0x001F_5089),
                    (4, 0x0001_418F),
                    (10, 0x0008_7AD6),
                    (13, 0x0004_69BA),
                    (16, 0x002C_455F),
                    (19, 0x00B8_C2D2),
                ],
            );
            if d >= 19 {
                col = gradient(
                    (y - 684) as usize,
                    &[
                        (0, 0x00DC_E0EA),
                        (42, 0x00DB_DFE9),
                        (270, 0x00CD_D3DE),
                        (675, 0x00B9_C2D1),
                    ],
                );
            } else if foot - y > 24 && d < 14 {
                col = 0x0004_73CA;
            }
            c.put(x, y, col);
        }
    }
}

fn lid(c: &mut Canvas) {
    let line = 0x0083_8EA1;
    c.line(66, 221, 66, 578, 2, line);
    c.line(91, 393, 147, 393, 2, line);
    c.ellipse_arc(59, 391, 41, 44, 2, 0., 118., line);
    c.ellipse_arc(59, 391, 41, 44, 2, 244., 360., line);
    c.ellipse_arc(128, 389, 63, 116, 2, 184., 289., line);
    for x in (40..145).step_by(7) {
        for y in (432..512).step_by(11) {
            let radius = 3 - (y - 473i32).abs() / 16;
            for u in [x, 1104 - x] {
                c.ellipse_alpha(u + (y / 11) % 2 * 3, y, radius, radius, 0x0032_435C, 105);
            }
        }
    }
    for (x, y, w, h) in [
        (175, 491, 76, 94),
        (410, 569, 54, 34),
        (485, 556, 44, 47),
        (552, 536, 32, 30),
        (711, 519, 82, 63),
    ] {
        c.ellipse_alpha(x, y, w, h, 0x00E3_E9F5, 130);
    }
    c.ellipse(500, 550, 36, 33, 0x00A7_B5C8);
    c.rounded(rect(143, 100, 850, 459), 21, 0x00D8_E2ED);
    c.rounded_vgrad(rect(145, 102, 846, 455), 19, 0x007D_9CB9, 0x0072_92AF);
    c.rounded(rect(198, 140, 695, 360), 11, 0x00AB_BFD0);
    c.rounded(GLASS, 9, 0x0021_2C2A);
    for y in 144..497 {
        let tone = gradient(
            (y - 144) as usize,
            &[
                (0, 0x004A_5954),
                (6, 0x0067_7872),
                (16, 0x0087_9992),
                (29, 0x008D_9E97),
                (220, 0x0088_9A93),
                (340, 0x0083_968F),
                (352, 0x005D_706A),
            ],
        );
        for x in 202..890 {
            let d = (x - 202).min(889 - x).min(20) as u32;
            if d < 6 && !(150..491).contains(&y) && d as i32 + (y - 144).min(496 - y) < 4 {
                continue;
            }
            c.put(
                x,
                y,
                mix(
                    tone,
                    0x003C_4A46,
                    400 - (20 - d) * (20 - d),
                    (20 - d) * (20 - d),
                ),
            );
        }
    }
    for (i, word) in ["同义", "反义", "拼音"].iter().enumerate() {
        let y = 186 + i as i32 * 44;
        c.text_centered_bold_stretched(&format!("F{}", i + 1), 916, y, 28, BLUE, 0., 0.8, 2, 1);
        c.text_centered_bold_stretched(word, 965, y, 25, BLUE, 0., 0.84, 2, 1);
        if i < 2 {
            c.ellipse(915, y + 18, 15, 3, 0x00C8_D7E5);
        }
    }
    c.line(910, 292, 910, 507, 2, 0x00D2_DEE9);
    c.ellipse_arc(894, 507, 17, 17, 3, 0., 90., 0x00D2_DEE9);
    c.line(208, 523, 894, 523, 2, 0x00D2_DEE9);
    c.ellipse_arc(208, 507, 17, 17, 3, 90., 180., 0x00D2_DEE9);
    c.ellipse(555, 523, 294, 10, 0x00C9_D5E4);
    for (i, x) in [314, 384, 455, 525, 596, 666, 736, 807].iter().enumerate() {
        c.text_centered_bold_stretched(&(i + 1).to_string(), *x, 521, 36, BLUE, 0., 0.82, 2, 1);
    }
    c.text_centered_bold_stretched("步步高", 120, 606, 34, BLUE, 0.22, 1., 4, 2);
    c.text_centered_stretched("电子词典", 233, 607, 24, WHITE, 0., 0.88);
    c.text_centered_stretched("BA758", 329, 607, 26, WHITE, 0., 0.82);
    c.rounded_vgrad(rect(744, 586, 281, 40), 2, 0x00AE_BBD0, 0x00C4_CEDF);
    c.rounded_ring(rect(744, 586, 281, 40), 2, 2, BLUE);
    c.text_centered_bold_stretched("http://www.gdbbk.com", 884, 606, 26, BLUE, 0., 0.91, 2, 1);
    for radius in 1..18 {
        c.ellipse_alpha(552, 60, 21 + radius, radius + 4, 0x0011_2545, 6);
    }
    c.rounded_vgrad(rect(521, 17, 62, 42), 5, 0x0002_1E59, 0x000D_5186);
    c.rounded_paint(rect(524, 25, 56, 30), 5, |y| {
        gradient(
            y,
            &[
                (0, 0x0001_347F),
                (9, 0x000E_94DF),
                (13, 0x0003_59A7),
                (21, 0x0001_7DDD),
                (29, 0x0002_2753),
            ],
        )
    });
    c.line(553, 20, 553, 34, 4, 0x0013_89D4);
}

fn hinge(c: &mut Canvas) {
    c.rounded_paint(rect(26, 684, 1052, 23), 10, |y| {
        gradient(
            y,
            &[
                (0, 0x001F_65B8),
                (7, 0x0073_BBF1),
                (11, 0x0038_9DE4),
                (15, 0x0009_4D91),
                (20, 0x0053_6A83),
                (22, 0x00C4_CCD9),
            ],
        )
    });
    for (x, w) in [(59, 76), (135, 107), (862, 107), (969, 76)] {
        c.rounded_vgrad(rect(x - 3, 668, w + 6, 49), 12, 0x0001_367C, 0x00F8_F9FE);
        c.rounded(rect(x, 668, w, 46), 10, 0x0002_1437);
        c.rounded_paint(rect(x + 2, 670, w - 4, 41), 9, |y| {
            gradient(
                y,
                &[
                    (0, 0x0000_4FAC),
                    (8, 0x0001_75D2),
                    (15, 0x0087_D8FF),
                    (21, 0x0030_A7F0),
                    (29, 0x0000_55A7),
                    (38, 0x0002_327E),
                    (40, 0x0001_5199),
                ],
            )
        });
    }
    c.rounded(rect(380, 699, 342, 23), 5, WHITE);
    c.rounded(rect(382, 699, 338, 20), 4, 0x000B_1828);
    c.rounded(rect(385, 662, 333, 57), 4, 0x001A_243C);
    c.rounded_paint(rect(388, 664, 328, 53), 3, |y| {
        gradient(
            y,
            &[
                (0, 0x0090_A4BD),
                (7, 0x00B6_C4D6),
                (17, 0x00FA_FBFF),
                (24, 0x00DB_E1EC),
                (32, 0x0099_A4B5),
                (42, 0x0053_6073),
                (49, 0x006E_809C),
                (52, 0x0065_758D),
            ],
        )
    });
}

fn label(c: &mut Canvas, text: &str, x: i32, y: i32, size: u8, width: i32, ink: u32) {
    let stretch = width as f32 / Canvas::text_width(text, size) as f32;
    c.text_centered_stretched(text, x, y, size, ink, 0., stretch);
}
fn key(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, azure: bool) {
    let area = |inset: i32| {
        Rect::centered(
            x as usize,
            y as usize,
            (w - 2 * inset) as usize,
            (h - 2 * inset) as usize,
        )
    };
    c.rounded_vgrad(area(-3), 21, 0x0079_8EA3, 0x00F2_F4FA);
    c.rounded_vgrad(area(0), 18, 0x0025_3B55, 0x0009_1121);
    let (shine, top, middle, foot) = if azure {
        (0x0067_D4FF, 0x0000_90DD, 0x0001_86D8, 0x0000_5DA5)
    } else {
        (0x0072_8EB0, 0x0035_567D, 0x0016_3B63, 0x000C_2946)
    };
    c.rounded_paint(area(4), 14, |dy| {
        gradient(
            dy,
            &[
                (0, shine),
                (4, top),
                (27, middle),
                (44, middle),
                (h as usize - 9, foot),
            ],
        )
    });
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
                1004,
                80,
                59,
                [93, 195, 296, 397, 498, 598, 698, 801, 904, 1007],
            ),
            1 => (
                1092,
                80,
                61,
                [93, 194, 296, 397, 498, 598, 698, 801, 905, 0],
            ),
            2 => (1181, 80, 60, [92, 195, 296, 397, 499, 599, 699, 0, 0, 0]),
            _ => (1272, 83, 64, [89, 192, 293, 396, 497, 598, 699, 0, 0, 0]),
        };
        for (&x, &(code, main, sub, kind)) in xs.iter().zip(*items) {
            key(c, x, y, w, h, false);
            add_key(keys, code, x, y, w, h);
            match kind {
                Exit | Zero | Space => {
                    let (first, last) = main.split_at(main.chars().next().unwrap().len_utf8());
                    let left = if kind == Space { x - 21 } else { x - 19 };
                    label(c, first, left, y - 11, 21, 18, WHITE);
                    label(c, last, left, y + 11, 21, 18, WHITE);
                    if kind == Exit {
                        label(c, sub, x + 14, y, 28, 30, 0x00FF_869C);
                    }
                    if kind == Space {
                        label(c, sub, x + 17, y, 33, 25, WHITE);
                    }
                }
                Center => label(c, main, x, y, 28, 64, WHITE),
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
                        c.fill(
                            rect((x - offset - 4) as usize, (y - 15) as usize, 8, 3),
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
                            let ink = match code {
                                BbkKey::V => 0x00FC_879F,
                                BbkKey::K => 0x00F3_F5BC,
                                _ => WHITE,
                            };
                            label(c, sub, x + 16, y + 4, size, width, ink);
                        }
                        _ => {}
                    }
                }
            }
            if matches!(kind, Digit | Zero | Decimal) {
                let u = x + 14;
                if kind == Zero {
                    c.rounded(
                        rect((u - 8) as usize, (y - 23) as usize, 29, 46),
                        7,
                        0x00BA_E6BA,
                    );
                    label(c, sub, u + 6, y, 36, 16, INK);
                } else {
                    c.ellipse(u, y - 1, 18, 23, 0x00D3_E7CA);
                    c.ellipse_vgrad(u, y - 1, 16, 21, 0x00B4_DDBA, 0x009D_C6A2);
                    if kind == Decimal {
                        c.ellipse(u, y, 6, 7, 0x0014_3553);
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
            956,
            24,
            if word == "sin" { 26 } else { 32 },
            INK,
        );
        label(c, "-1", x + 23, 950, 17, 14, INK);
    }
    for (word, x, y, size, w) in [
        ("hyp", 398, 957, 25, 35),
        ("#", 909, 956, 25, 15),
        ("@", 1008, 954, 29, 23),
        ("10", 94, 1049, 21, 23),
        ("e", 196, 1049, 22, 12),
        ("x", 395, 1051, 21, 12),
        ("2", 405, 1043, 14, 8),
        (")", 99, 1139, 19, 7),
        ("X!", 198, 1137, 22, 19),
        ("SHIFT", 193, 1227, 22, 53),
        ("继续", 295, 1225, 18, 35),
    ] {
        label(c, word, x, y, size, w, INK);
    }
    for (x, y) in [(109, 1044), (207, 1044), (283, 1044)] {
        label(c, "x", x, y, 15, 9, INK);
    }
    for (a, b, u, v) in [
        (289, 1049, 292, 1048),
        (292, 1048, 296, 1056),
        (296, 1056, 301, 1039),
        (301, 1039, 315, 1039),
    ] {
        c.line(a, b, u, v, 1, INK);
    }
    label(c, "y", 307, 1050, 17, 9, INK);
    for (dx, dy) in [(0, 9), (7, 4), (7, -4)] {
        c.line(906 - dx, 1048 - dy, 906 + dx, 1048 + dy, 1, INK);
    }
    c.ellipse_ring(285, 1137, 5, 5, 2, INK);
    for x in [297, 307, 313] {
        c.line(x, 1141, x + 3, 1133, 2, INK);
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
    ],
    &[
        (BbkKey::Z, "Z", "(", Pair),
        (BbkKey::X, "X", "π", Pair),
        (BbkKey::C, "C", "Exp", Pair),
        (BbkKey::V, "V", "c", Pair),
        (BbkKey::B, "B", "1", Digit),
        (BbkKey::N, "N", "2", Digit),
        (BbkKey::M, "M", "3", Digit),
    ],
    &[
        (BbkKey::Exit, "跳出", "AC", Exit),
        (BbkKey::EcSw, "中英数", "", Center),
        (BbkKey::Input, "增值税", "", Center),
        (BbkKey::Help, "输入法", "", Center),
        (BbkKey::Key0, "符号", "0", Zero),
        (BbkKey::Space, "▪", "●", Decimal),
        (BbkKey::Left, "空格", "=", Space),
    ],
];

fn function_keys(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    label(c, "ON/OFF", 92, 764, 27, 85, 0x00D9_1753);
    c.ellipse_vgrad(92, 817, 28, 35, 0x00C4_8494, WHITE);
    c.ellipse(92, 817, 24, 28, 0x0074_1D2B);
    c.ellipse_vgrad(92, 817, 21, 25, 0x00FF_B4C2, 0x00CF_6278);
    c.ellipse_vgrad(92, 817, 19, 22, 0x00EF_8FA5, 0x00E6_8293);
    add_key(keys, BbkKey::OnOff, 92, 817, 54, 66);
    for (code, word, above, x) in [
        (BbkKey::EcSj, "英汉", "汉英", 206),
        (BbkKey::EcSw, "名片", "记事", 324),
        (BbkKey::HomeMenu, "计算", "换算", 439),
        (BbkKey::Ce, "提醒", "测验", 555),
        (BbkKey::Spk, "时间", "其它", 670),
    ] {
        c.text_centered_bold_stretched(above, x, 760, 27, INK, 0., 0.88, 2, 1);
        c.ellipse_vgrad(x, 818, 37, 36, 0x004F_95BD, WHITE);
        c.ellipse(x, 820, 34, 32, 0x0002_2343);
        c.ellipse_vgrad(x, 819, 31, 28, 0x0000_A9F6, 0x0000_63A5);
        c.ellipse_vgrad(x, 819, 28, 26, 0x0000_A6F6, 0x0000_85D0);
        label(c, word, x, 817, 26, 45, WHITE);
        add_key(keys, code, x, 818, 73, 72);
    }
    label(c, "通讯", 124, 861, 26, 45, INK);
    let book = [
        (-36, -25),
        (-31, -29),
        (-16, -25),
        (0, -20),
        (17, -25),
        (31, -29),
        (36, -25),
        (36, 22),
        (33, 25),
        (18, 27),
        (0, 34),
        (-18, 27),
        (-33, 25),
        (-36, 22),
    ];
    for (scale, dy, top, bottom) in [
        (1.09, 0, 0x006C_8DAA, WHITE),
        (1., 1, 0x000B_3450, 0x0002_1631),
        (0.9, 0, 0x000C_BBFF, 0x0000_77C7),
    ] {
        let shape = book.map(|(u, v)| {
            (
                122 + (u as f32 * scale) as i32,
                906 + dy + (v as f32 * scale) as i32,
            )
        });
        c.poly_vgrad(&shape, top, bottom);
    }
    label(c, "课程", 122, 909, 25, 44, WHITE);
    add_key(keys, BbkKey::Dlg, 122, 907, 79, 71);
    for (code, word, above, x) in [
        (BbkKey::Key1, "F1", "插入", 265),
        (BbkKey::Key2, "F2", "删除", 383),
        (BbkKey::Key3, "F3", "查找", 504),
        (BbkKey::Key4, "F4", "修改", 621),
    ] {
        c.text_centered_bold_stretched(above, x, 860, 26, INK, 0., 0.83, 2, 1);
        c.ellipse_vgrad(x, 909, 36, 34, 0x006B_9097, WHITE);
        c.ellipse(x, 911, 33, 29, 0x0007_292A);
        c.ellipse_vgrad(x, 910, 30, 26, 0x00CF_E9CD, 0x005A_875E);
        c.ellipse_vgrad(x, 910, 27, 23, 0x00B1_D6B9, 0x00A2_D4AA);
        label(c, word, x, 909, 33, 37, 0x0009_2727);
        add_key(keys, code, x, 909, 71, 66);
    }
    label(c, "RESET", 711, 885, 22, 57, INK);
    c.ellipse_vgrad(712, 917, 11, 14, 0x0080_8895, WHITE);
    c.ellipse(712, 918, 6, 7, INK);
    add_key(keys, BbkKey::Ce, 712, 917, 34, 34);
    label(c, "?", 1007, 867, 24, 11, INK);
    let bowl = [
        (-36, -14),
        (-34, -21),
        (-28, -24),
        (0, -25),
        (28, -24),
        (34, -21),
        (36, -14),
        (33, 1),
        (28, 12),
        (20, 20),
        (10, 24),
        (0, 25),
        (-10, 24),
        (-20, 20),
        (-28, 12),
        (-33, 1),
    ];
    for (word, x, y, w) in [
        ("M+", 799, 817, 34),
        ("+", 904, 817, 24),
        ("求助", 1007, 817, 45),
        ("M-", 799, 906, 32),
        ("−", 904, 906, 24),
        ("+/-", 1007, 906, 39),
    ] {
        for (scale, top, bottom) in [
            (1.1, 0x007A_91A9, WHITE),
            (1., 0x0021_3956, 0x0007_101D),
            (0.9, 0x0091_A7C4, 0x0021_4271),
            (0.82, 0x0055_80BE, 0x0044_69A2),
        ] {
            let shape =
                bowl.map(|(u, v)| (x + (u as f32 * scale) as i32, y + (v as f32 * scale) as i32));
            c.poly_vgrad(&shape, top, bottom);
        }
        label(
            c,
            word,
            x,
            y - 3,
            if word == "求助" { 25 } else { 29 },
            w,
            WHITE,
        );
        add_key(
            keys,
            if word == "求助" {
                BbkKey::Help
            } else {
                BbkKey::Key0
            },
            x,
            y,
            76,
            57,
        );
    }
}

fn navigation(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    // Rotate a single arrow and its curved outer shoulder around each contact.
    for (code, x, y, dx, dy) in [
        (BbkKey::Up, 857, 1168, 0, -1),
        (BbkKey::Down, 858, 1283, 0, 1),
        (BbkKey::Left, 790, 1226, -1, 0),
        (BbkKey::Right, 923, 1226, 1, 0),
    ] {
        let transform = |u: i32, v: i32| (x + dx * v - dy * u, y + dy * v + dx * u);
        let shoulder = [
            (0, 35),
            (4, 33),
            (38, 0),
            (39, -5),
            (33, -16),
            (23, -27),
            (11, -32),
            (-11, -32),
            (-23, -27),
            (-33, -16),
            (-39, -5),
            (-38, 0),
            (-4, 33),
        ];
        for (scale, top, bottom) in [
            (1.1, 0x0084_97A9, WHITE),
            (1., 0x0014_2D43, 0x000A_172B),
            (0.89, 0x0041_6896, 0x0011_3457),
        ] {
            let points = shoulder
                .map(|(u, v)| transform((u as f32 * scale) as i32, (v as f32 * scale) as i32));
            c.poly_vgrad(&points, top, bottom);
        }
        c.poly(
            &[
                (0, 21),
                (16, 1),
                (16, -10),
                (5, 2),
                (5, -20),
                (-5, -20),
                (-5, 2),
                (-16, -10),
                (-16, 1),
            ]
            .map(|(u, v)| transform(u, v)),
            0x00DE_E9FA,
        );
        add_key(keys, code, x, y, 84, 84);
    }
    for (code, word, y, dy) in [
        (BbkKey::PgUp, "Pu", 1098, -1),
        (BbkKey::PgDn, "Pd", 1183, 1),
    ] {
        let outline = [
            (0, 34),
            (4, 31),
            (34, -24),
            (34, -29),
            (31, -32),
            (-31, -32),
            (-34, -29),
            (-34, -24),
            (-4, 31),
        ];
        for (scale, top, bottom) in [
            (1.12, 0x0076_8DA9, WHITE),
            (1., 0x0016_3557, 0x0007_1829),
            (0.88, 0x0052_7AB5, 0x0029_4C7B),
        ] {
            let points = outline.map(|(u, v)| {
                (
                    1006 + (u as f32 * scale) as i32,
                    y + dy * (v as f32 * scale) as i32,
                )
            });
            c.poly_vgrad(&points, top, bottom);
        }
        let [a, b, d, e] =
            [(0, 17), (-19, -19), (0, -9), (19, -19)].map(|(u, v)| (1006 + u, y + dy * v));
        for ((x1, y1), (x2, y2)) in [(a, b), (b, d), (d, e), (e, a), (a, d)] {
            c.line(x1, y1, x2, y2, 2, WHITE);
        }
        label(c, word, 1051, y + dy * 16, 25, 25, INK);
        add_key(keys, code, 1006, y, 74, 72);
    }
    key(c, 1007, 1272, 84, 64, true);
    label(c, "输入", 1007, 1271, 29, 49, WHITE);
    add_key(keys, BbkKey::Enter, 1007, 1272, 84, 64);
    c.rounded_vgrad(rect(516, 1319, 69, 35), 15, 0x0079_8FAA, WHITE);
    c.rounded(rect(518, 1324, 64, 25), 11, 0x0005_1422);
    c.rounded_vgrad(rect(522, 1328, 56, 16), 7, 0x000B_88DE, 0x0000_4197);
}

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(60);
    shell(canvas);
    lid(canvas);
    hinge(canvas);
    function_keys(canvas, &mut keys);
    keyboard(canvas, &mut keys);
    navigation(canvas, &mut keys);
    keys
}
