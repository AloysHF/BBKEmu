//! Silver BA777 clamshell in 1156 by 1344 photograph coordinates.
use super::bbk7xx::{brand, inset, italic, label, radical, rect, tone};
use super::{add_key, mix, Canvas, KeyRegion, Rect};
use bbkemu_core::input::BbkKey;
pub(super) const SOURCE: (usize, usize) = (1156, 1344);
pub(super) const DEVICE: Rect = rect(0, 0, 1156, 1344);
pub(super) const GLASS: Rect = rect(202, 140, 729, 370);
pub(super) const COLOUR: bool = false;
const BLACK: u32 = 0x000C_0C10;
const WHITE: u32 = 0x00FA_FAFF;
const GOLD: u32 = 0x00FF_EF7C;

fn shell(c: &mut Canvas) {
    // Both halves taper towards the hinge. The chrome follows the curved outer lip.
    for y in 0i32..1344 {
        let lid = y < 646;
        let v = if lid { y } else { 1343 - y };
        let half = if lid {
            578 - (y - 180).max(0) / 23
        } else {
            543 + (y - 646).min(450) / 33
        };
        for x in 0i32..1156 {
            let u = (x - 577).abs();
            let dx = half - u;
            let dy = v - u * u / (if lid { 4800 } else { 5400 });
            let d = dx.min(dy).min(inset(dx, dy, if lid { 104 } else { 143 }));
            let d = if lid {
                let lip = 646 - ((u - 380) * 2).clamp(0, 14) + ((u - 478) / 20).max(0);
                let bottom = lip - y;
                d.min(bottom * 2).min(inset(dx, bottom + 10, 35))
            } else {
                d
            };
            if (625..696).contains(&y) && u < 543 {
                c.put(
                    x,
                    y,
                    tone(
                        (y - 625) as usize,
                        &[
                            (0, 0x00BE_BAC0),
                            (20, 0x0095_9192),
                            (47, 0x00CA_C8CB),
                            (70, 0x00DF_DFE5),
                        ],
                    ),
                );
                if !lid {
                    continue;
                }
            }
            if d < 0 {
                continue;
            }
            let face = if lid {
                let col = mix(0x00D2_D3DB, 0x00BB_BDC4, (646 - y) as u32, y as u32);
                if d < 32 || y < 52 + u * u / 6000 {
                    0x00AE_B0B7
                } else {
                    col
                }
            } else {
                mix(0x00D7_D9E0, 0x00BD_C0C7, v as u32, (698 - v) as u32)
            };
            let chrome = if lid {
                tone(
                    d as usize,
                    &[
                        (0, 0x0088_817D),
                        (4, WHITE),
                        (9, 0x008B_817A),
                        (13, 0x00E0_DDDC),
                        (17, 0x005F_5C60),
                        (23, WHITE),
                        (26, face),
                    ],
                )
            } else {
                tone(
                    d as usize,
                    &[
                        (0, 0x0071_7075),
                        (4, 0x00DF_DFE4),
                        (9, 0x00B6_B7BE),
                        (14, WHITE),
                        (17, 0x009F_9EA1),
                        (21, face),
                    ],
                )
            };
            c.put(x, y, chrome);
        }
    }
    for y in 106i32..554 {
        let side = 123 + (y - 136).max(0) / 19;
        for x in side..1050 {
            let a = (x - side).min(1049 - (y - 136).max(0) / 15 - x);
            let b = (y - 106).min(553 - y);
            if a < 0 || inset(a, b, 30) < 0 {
                continue;
            }
            let dx = (x - 201).min(932 - (y - 140).max(0) / 120 - x);
            let dy = (y - 139).min(510 - y);
            let d = dx.min(dy).min(inset(dx, dy, 13));
            let bezel = mix(0x0061_676F, 0x0056_5C65, (554 - y) as u32, (y - 106) as u32);
            let glass = mix(0x009E_ADA5, 0x0094_A39C, (554 - y) as u32, (y - 106) as u32);
            let color = match d {
                ..=-2 => bezel,
                -1 => 0x0080_8588,
                0 => 0x002F_3637,
                1..=12 => mix(
                    glass,
                    0x0030_3837,
                    150 - ((13 - d) as u32).pow(2),
                    ((13 - d) as u32).pow(2),
                ),
                _ => glass,
            };
            c.put(x, y, color);
        }
    }
    c.poly(
        &[(472, 106), (675, 106), (667, 121), (469, 121)],
        0x00CB_CCD3,
    );
    brand(c, 478, 66, 48, 0x004F_2B50);
    for (i, x) in [357, 425, 495, 564, 633, 703, 772, 843]
        .into_iter()
        .enumerate()
    {
        label(c, &(i + 1).to_string(), x, 529, 32, 19, 0x00E9_EAF2);
    }
    for (i, word) in ["同义", "反义", "派生", "复合", "习语", "例句"]
        .into_iter()
        .enumerate()
    {
        let x = 938 - i as i32 / 2;
        let y = [192, 232, 270, 309, 347, 384][i];
        c.ellipse(x, y, 21, 10, 0x0051_5257);
        c.ellipse_vgrad(x, y, 19, 8, WHITE, 0x00E7_E6EC);
        label(c, word, x + 49, y - 1, 24, 54, BLACK);
    }
    for i in 0..3 {
        let y = 565 + 13 * i;
        c.poly(
            &[
                (197, y + 3),
                (202, y),
                (233, y),
                (246, y + 10),
                (210, y + 10),
            ],
            0x0000_89BD,
        );
        c.poly(
            &[(197, y + 3), (212, y + 2), (224, y + 12), (209, y + 12)],
            0x0003_7541,
        );
    }
    label(c, "E-DICTIONARY", 349, 591, 22, 165, 0x0000_772D);
    italic(c, "电子词典", 484, 590, 22, 87, BLACK);
    italic(c, "BA777", 570, 590, 24, 72, BLACK);
    italic(c, "上海译文出版社", 692, 590, 22, 145, 0x0013_3580);
    let green = 0x0006_775F;
    italic(c, "新英汉词典", 839, 590, 22, 99, green);
    italic(c, "(世纪版)", 951, 590, 22, 83, green);
    for (x, dir) in [(780, -1), (892, 1)] {
        for offset in [0, 4] {
            c.line(x + offset, 580, x + offset + dir * 5 - 2, 590, 1, green);
            c.line(x + offset + dir * 5 - 2, 590, x + offset - 4, 599, 1, green);
        }
    }
}
fn hinge(c: &mut Canvas) {
    for (x, y, w, h) in [
        (541, 10, 72, 39),
        (82, 642, 100, 48),
        (178, 647, 86, 35),
        (262, 646, 631, 33),
        (891, 647, 85, 35),
        (973, 642, 97, 48),
    ] {
        c.rounded(rect(x, y, w, h), 7, 0x0048_4244);
        for i in 0..h - 4 {
            let ink = tone(
                i * 100 / (h - 4),
                &[
                    (0, 0x0093_9091),
                    (14, 0x00ED_ECF0),
                    (31, WHITE),
                    (60, 0x00B1_ADAE),
                    (84, 0x0083_807F),
                    (100, 0x00F2_F2F4),
                ],
            );
            c.fill(rect(x + 2, y + 2 + i, w - 4, 1), ink);
        }
    }
    c.rounded_vgrad(rect(536, 1286, 81, 36), 4, 0x0096_9597, WHITE);
    c.rounded_vgrad(rect(539, 1289, 75, 30), 2, 0x001F_1C1F, 0x0046_4446);
}
fn controls(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    c.rounded_vgrad(rect(239, 699, 876, 93), 55, 0x0091_8D90, 0x00D5_D7DE);
    c.rounded_vgrad(rect(244, 704, 866, 91), 50, WHITE, 0x00D5_D7DE);
    c.rounded_vgrad(rect(245, 706, 864, 94), 49, 0x00D7_D9DF, 0x00D5_D7DE);
    c.ellipse_vgrad(156, 789, 98, 96, 0x00DF_DFE5, 0x0079_7576);
    c.ellipse_vgrad(156, 786, 93, 93, 0x00DE_DFE3, 0x00EF_EFF3);
    c.ellipse_vgrad(156, 785, 86, 85, 0x0082_7F7D, WHITE);
    c.ellipse_vgrad(156, 786, 80, 80, 0x00EF_EFF4, 0x00BD_BDC3);
    for (y, xs) in [
        (724, &[158][..]),
        (733, &[128, 187]),
        (753, &[104, 157, 210]),
        (771, &[127, 185]),
        (786, &[95, 156, 218]),
        (804, &[125, 185]),
        (819, &[102, 155, 210]),
        (843, &[124, 186]),
        (853, &[155]),
    ] {
        for &x in xs {
            c.ellipse(x, y + 1, 7, 7, WHITE);
            c.ellipse(x, y, 6, 6, 0x0006_0304);
        }
    }
    c.fill(rect(492, 849, 410, 29), 0x0074_7274);
    c.fill(rect(492, 854, 410, 22), 0x00D4_D5DB);
    c.fill(rect(492, 876, 410, 2), WHITE);
    for (code, x, y, r, above, word) in [
        (EcSj, 388, 777, 64, "汉英词典", "新英汉词典"),
        (Download, 578, 776, 63, "游 戏", "网络下载"),
        (Insert, 744, 776, 47, "同/反", "插入"),
        (Del, 872, 777, 46, "派/复", "删除"),
        (Modify, 1010, 777, 49, "习/例", "修改"),
        (Spk, 338, 862, 58, "", "发 音"),
        (EcSw, 498, 862, 49, "记事", "名片"),
        (HomeMenu, 631, 862, 48, "换算", "计算"),
        (Ce, 766, 862, 49, "测验", "提醒"),
        (Dlg, 902, 863, 50, "其他", "时间"),
        (OnOff, 1024, 862, 27, "ON/OFF", ""),
    ] {
        let (rim, top, base) = if r > 50 || code == OnOff {
            (0x0045_160F, 0x00FF_D4C8, 0x00EA_9883)
        } else {
            (0x0002_2732, 0x00B6_DCE8, 0x0051_A1BD)
        };
        let h = if code == OnOff { 25 } else { 28 };
        c.ellipse(x, y, r + 2, h + 2, WHITE);
        c.ellipse(x, y, r, h, rim);
        c.ellipse_vgrad(x, y - 1, r - 3, h - 3, WHITE, base);
        c.ellipse_vgrad(x, y, r - 5, h - 5, top, base);
        if !above.is_empty() {
            let width = match above {
                "汉英词典" => 102,
                "游 戏" => 78,
                "ON/OFF" => 82,
                _ if y < 800 => 65,
                _ => 51,
            };
            label(
                c,
                above,
                if y < 800 { x - 6 } else { x },
                y - 42,
                if code == OnOff { 22 } else { 24 },
                width,
                BLACK,
            );
        }
        if !word.is_empty() {
            label(
                c,
                word,
                x,
                y,
                if r > 60 { 22 } else { 26 },
                match word {
                    "新英汉词典" => 106,
                    "网络下载" => 92,
                    "发 音" => 65,
                    _ => 51,
                },
                WHITE,
            );
        }
        add_key(keys, code, x, y, r * 2, h * 2);
    }
}
fn cap(c: &mut Canvas, x: i32, y: i32, rx: i32, ry: i32) {
    // Tilt the long axis of each oval. The glint runs just inside the black rim.
    for v in -ry - 5..=ry + 5 {
        for u in -rx - 2..=rx + 2 {
            let t = v as f32 + 0.14 * u as f32;
            let d = ((u as f32 / rx as f32).powi(2) + (t / ry as f32).powi(2)).sqrt();
            if d > 1.04 {
                continue;
            }
            let face = mix(
                0x007D_8085,
                0x0049_4C4D,
                (ry - v).max(0) as u32,
                (ry + v).max(0) as u32,
            );
            let color = match (d * ry as f32 - ry as f32).floor() as i32 {
                0.. => 0x00E9_EAF0,
                -2..=-1 => 0x001F_1F21,
                -3 if v < 0 => 0x00B3_B4B9,
                -5..=-3 => mix(face, 0x0028_2827, 2, 1),
                _ => face,
            };
            let edge = ((d - 1.) * ry as f32).clamp(0., 1.);
            c.put(
                x + u,
                y + v,
                if edge > 0. {
                    mix(
                        0x001F_1F21,
                        color,
                        100 - (edge * 100.) as u32,
                        (edge * 100.) as u32,
                    )
                } else {
                    color
                },
            );
        }
    }
}
fn captions(c: &mut Canvas) {
    for (x, word, w) in [(157, "sin", 30), (233, "cos", 37), (349, "tan", 34)] {
        label(c, word, x, 906, 24, w, BLACK);
        label(c, "−1", x + w / 2 + 8, 896, 14, 16, BLACK);
    }
    for (word, x, y, w) in [
        ("hyp", 450, 904, 42),
        ("#", 953, 905, 14),
        ("@", 1056, 902, 26),
        ("10", 143, 981, 25),
        ("e", 242, 985, 14),
        ("X", 445, 989, 15),
        ("−", 746, 990, 14),
        ("?", 851, 989, 12),
        (")", 151, 1057, 9),
        ("X!", 240, 1066, 23),
        ("shift", 246, 1144, 48),
    ] {
        label(c, word, x, y, 24, w, BLACK);
    }
    for (x, y, word) in [
        (160, 970, "x"),
        (253, 975, "x"),
        (340, 987, "x"),
        (458, 980, "2"),
    ] {
        label(c, word, x, y, 14, 10, BLACK);
    }
    radical(c, 343, 991, BLACK);
    for (x, y, word) in [(543, 1158, "继续"), (652, 1158, "查找")] {
        label(c, word, x, y, 22, 44, BLACK);
    }
    for (dx, dy) in [(0, 8), (7, 4), (7, -4)] {
        c.line(963 - dx, 986 - dy, 963 + dx, 986 + dy, 3, BLACK);
    }
    c.ellipse_ring(336, 1070, 5, 5, 2, BLACK);
    for x in [349, 359, 365] {
        c.line(x + 2, 1069, x - 1, 1078, 2, BLACK);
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
            (S, "S", "ln"),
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
            (Up, "", "−"),
            (Help, "求助", ""),
            (PgDn, "", "MC"),
        ],
        [
            (Exit, "跳出", "AC"),
            (Zy, "中英数", ""),
            (Input, "输入法", ""),
            (Space, "空格", "="),
            (Key0, "符号", "0"),
            (Search, "", "."),
            (Left, "", ""),
            (Down, "", "+"),
            (Right, "", ""),
            (Enter, "输入", "MR"),
        ],
    ];
    let centers = [
        [
            (112, 945),
            (214, 948),
            (316, 950),
            (416, 950),
            (518, 951),
            (621, 951),
            (722, 951),
            (826, 950),
            (931, 948),
            (1038, 945),
        ],
        [
            (111, 1025),
            (214, 1028),
            (316, 1030),
            (417, 1031),
            (518, 1032),
            (621, 1032),
            (724, 1032),
            (827, 1031),
            (933, 1030),
            (1040, 1026),
        ],
        [
            (111, 1103),
            (215, 1107),
            (318, 1110),
            (420, 1113),
            (521, 1114),
            (624, 1114),
            (728, 1113),
            (831, 1112),
            (936, 1109),
            (1042, 1104),
        ],
        [
            (113, 1188),
            (216, 1197),
            (318, 1200),
            (421, 1203),
            (525, 1204),
            (628, 1204),
            (732, 1203),
            (835, 1201),
            (938, 1196),
            (1043, 1187),
        ],
    ];
    for (i, row) in rows.into_iter().enumerate() {
        for (j, (code, word, sub)) in row.into_iter().enumerate() {
            let (x, y) = centers[i][j];
            let rx = if i == 3 || j == 9 {
                44
            } else if j > 6 || j == 0 {
                42
            } else {
                41
            };
            let ry = if i != 3 {
                29
            } else if j == 0 || j == 9 {
                34
            } else {
                31
            };
            cap(c, x, y, rx, ry);
            add_key(keys, code, x, y, rx * 2, ry * 2);
            let triangle = |c: &mut Canvas, cx: i32, cy: i32, dx: i32, dy: i32, r: i32| {
                c.poly(
                    &[
                        (cx + r * dx, cy + r * dy),
                        (cx - r * (dx + dy), cy + r * (dx - dy)),
                        (cx - r * (dx - dy), cy - r * (dx + dy)),
                    ],
                    WHITE,
                );
            };
            match code {
                PgUp | PgDn => {
                    let dy = if code == PgUp { -1 } else { 1 };
                    for v in [-6, 6] {
                        triangle(c, x - 15, y + v, 0, dy, 9);
                    }
                }
                Left => triangle(c, x - 6, y, -1, 0, 13),
                Right => triangle(c, x - 3, y, 1, 0, 13),
                Up | Down => triangle(c, x - 10, y, 0, if code == Up { -1 } else { 1 }, 13),
                Search => c.fill(rect((x - 25) as usize, (y - 4) as usize, 12, 12), WHITE),
                Key0 => {
                    label(c, "符", x - 14, y - 10, 22, 22, WHITE);
                    label(c, "号", x - 14, y + 12, 22, 22, WHITE);
                }
                Exit | Space | Enter => label(c, word, x, y - 10, 22, 46, WHITE),
                Help | Zy | Input => {
                    label(c, word, x, y, 24, if code == Help { 49 } else { 68 }, WHITE)
                }
                _ => label(
                    c,
                    word,
                    x - 17,
                    y + 4,
                    32,
                    match word {
                        "W" | "M" => 28,
                        "I" => 6,
                        _ => 22,
                    },
                    WHITE,
                ),
            }
            let sx = x + if code == W { 16 } else { 15 };
            let sy = y - 6;
            match sub {
                "" => {}
                "." | "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                    c.ellipse(sx, y - 3, 16, 16, WHITE);
                    if sub == "." {
                        c.ellipse(sx, y - 3, 5, 5, 0x0059_5C62);
                    } else {
                        label(c, sub, sx, y - 3, 24, 14, 0x0045_4849);
                    }
                }
                "xʸ" => {
                    label(c, "x", sx - 5, sy + 2, 20, 11, GOLD);
                    label(c, "y", sx + 8, sy - 5, 14, 9, GOLD);
                }
                "√" => {
                    radical(c, sx - 13, sy, GOLD);
                    c.ellipse(sx - 15, sy + 5, 2, 2, GOLD);
                }
                "MR" | "AC" | "=" => label(
                    c,
                    sub,
                    x,
                    y + 14,
                    22,
                    if sub == "=" { 19 } else { 30 },
                    GOLD,
                ),
                _ => label(
                    c,
                    sub,
                    sx,
                    sy,
                    if sub.len() == 3 { 20 } else { 22 },
                    match sub {
                        "(" => 7,
                        "C" => 14,
                        "×" | "÷" | "π" | "+" | "−" => 17,
                        "%" => 19,
                        _ => 30,
                    },
                    GOLD,
                ),
            }
        }
    }
    captions(c);
}
pub(super) fn draw(c: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(51);
    shell(c);
    hinge(c);
    controls(c, &mut keys);
    keyboard(c, &mut keys);
    keys
}
#[test]
fn preview_buttons_have_independent_highlights() {
    use crate::DeviceSkin;
    use bbkemu_core::model::MODEL_777;
    let skin = DeviceSkin::code(&MODEL_777, 4).unwrap();
    for (x, y, key) in [
        (338, 862, BbkKey::Spk),
        (1040, 1104, BbkKey::PgDn),
        (936, 1108, BbkKey::Help),
        (420, 1204, BbkKey::Space),
        (215, 1197, BbkKey::Zy),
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
