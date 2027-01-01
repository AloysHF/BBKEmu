//! Silver 5980 clamshell, measured in the 1145 × 1366 reference space.
use super::bbk7xx::{brand_with_width, inset, italic, label, rect, tone};
use super::{add_key, mix, Canvas, KeyRegion, Rect};
use bbkemu_core::input::BbkKey;
pub(super) const SOURCE: (usize, usize) = (1145, 1366);
pub(super) const DEVICE: Rect = rect(2, 2, 1142, 1363);
pub(super) const GLASS: Rect = rect(97, 149, 726, 361);
pub(super) const COLOUR: bool = false;
const WHITE: u32 = 0x00FA_FAFC;
const INK: u32 = 0x0017_1719;
const GREY: u32 = 0x0082_898D;
const BLUE: u32 = 0x004F_6787;

fn housing(c: &mut Canvas) {
    for y in 2i32..1365 {
        let lid = y < 727;
        for x in 2i32..1144 {
            let u = (x - 572).abs();
            let dx = 570 - u;
            let dy = if lid {
                y - 2 - u * u / 13200
            } else {
                1364 - y - u * u / 14000
            };
            let d = dx.min(dy).min(inset(dx, dy, 54));
            if d < 0 {
                continue;
            }
            let metal = if lid {
                let face = mix(0x00EC_EBED, 0x00DF_DEE0, (727 - y) as u32, y as u32);
                let shade = tone(
                    dy as usize,
                    &[
                        (0, 0x008F_8985),
                        (17, 0x00A5_A09D),
                        (36, 0x00BF_BBBB),
                        (41, face),
                    ],
                );
                tone(
                    d as usize,
                    &[
                        (0, 0x0076_726E),
                        (4, 0x00D7_D5D5),
                        (11, WHITE),
                        (16, shade),
                        (31, shade),
                        (37, if dy < 42 { shade } else { WHITE }),
                        (48, face),
                    ],
                )
            } else {
                let deck = tone(
                    y as usize,
                    &[
                        (727, 0x0054_5152),
                        (736, 0x00B0_ABAB),
                        (780, 0x00E1_E0E1),
                        (1280, 0x00D8_D7D9),
                        (1364, 0x00DD_DCDE),
                    ],
                );
                tone(
                    d as usize,
                    &[(0, 0x005D_5754), (3, 0x009E_9C9D), (8, WHITE), (12, deck)],
                )
            };
            c.put(x, y, metal);
        }
    }
    c.rounded_ring(rect(26, 815, 1094, 480), 33, 3, 0x00AC_A9A8);
    for y in 850..1260 {
        for x in [26, 1117] {
            c.fill(rect(x, y, 3, 1), 0x00D8_D7D9);
        }
    }
    c.fill(rect(25, 810, 1096, 50), 0x00DD_DCDE);
    c.rounded_vgrad(rect(505, 1306, 134, 33), 16, 0x00A6_A09C, WHITE);
    c.rounded_vgrad(rect(514, 1307, 116, 29), 14, WHITE, 0x0073_6D6D);
    c.rounded_vgrad(rect(524, 1308, 96, 28), 3, 0x0023_1F1D, 0x0006_0505);
}
fn lid(c: &mut Canvas) {
    c.rounded_vgrad(rect(536, 18, 79, 34), 4, 0x0031_2C2B, 0x0084_8180);
    c.rounded_vgrad(rect(539, 22, 73, 25), 3, WHITE, 0x006E_6A68);
    c.rounded(rect(542, 27, 67, 8), 2, WHITE);
    brand_with_width(c, 132, 73, 38, 167, 0x0008_2E78);
    label(c, "朗文", 342, 94, 32, 59, 0x00AF_161E);
    label(c, "5980", 403, 95, 32, 60, 0x00AF_161E);
    for (d, ink) in [
        (0, WHITE),
        (2, 0x007D_7977),
        (4, 0x00BB_B8B7),
        (6, 0x0078_7471),
        (7, WHITE),
        (9, 0x00D4_D3D3),
    ] {
        c.rounded(rect(73 + d, 120 + d, 831 - d * 2, 442 - d * 2), 25 - d, ink);
    }
    for y in 149i32..510 {
        let glass = mix(0x0097_A493, 0x008D_9A8D, (510 - y) as u32, (y - 149) as u32);
        for x in 97i32..823 {
            let dx = (x - 97).min(822 - x);
            let dy = (y - 149).min(509 - y);
            let d = if dx < 6 && dy < 6 {
                inset(dx, dy, 6)
            } else {
                dx.min(dy)
            };
            if d < 0 {
                continue;
            }
            let shadow = if y < 161 { 0x002A_3025 } else { 0x0063_6F64 };
            c.put(
                x,
                y,
                tone(
                    d as usize,
                    &[(0, shadow), (3, mix(shadow, glass, 1, 2)), (12, glass)],
                ),
            );
        }
    }
    for (i, word) in CAPTIONS.iter().enumerate() {
        label(c, word, 862, 168 + 41 * i as i32, 22, 47, INK);
    }
    for i in 1..=10 {
        label(
            c,
            &i.to_string(),
            173 + 55 * i,
            534,
            28,
            if i == 10 { 28 } else { 15 },
            0x0022_222A,
        );
    }
    // The grille follows the curved relief beside the display.
    for y in 92..444 {
        let v = (y - 267) as f32 / 195.;
        let x = 965 + (107. * (1. - v * v).sqrt()) as i32;
        let fade = (y - 92).min(443 - y).min(30);
        for i in 0..20 {
            c.blend(x - i, y, 0x0065_6060, ((20 - i) * fade / 15) as u32);
        }
        for i in 0..4 {
            c.blend(x + i, y, WHITE, (fade * 6) as u32);
        }
    }
    for (x, y, r, angle, open) in [
        (939, 178, 16, -0.35, false),
        (945, 218, 22, -0.22, true),
        (949, 255, 17, -0.07, true),
        (949, 292, 16, 0.06, true),
        (945, 329, 22, 0.16, true),
        (939, 364, 16, 0.28, false),
        (1000, 151, 22, -0.33, false),
        (1009, 191, 17, -0.26, true),
        (1013, 233, 17, -0.12, true),
        (1015, 273, 22, -0.02, true),
        (1013, 313, 17, 0.05, true),
        (1009, 353, 17, 0.23, true),
        (1000, 392, 22, 0.32, false),
    ] {
        c.ellipse_rotated(x, y + 1, r + 3, 9, angle, WHITE);
        c.ellipse_rotated(x, y - 1, r + 1, 7, angle, 0x008C_8988);
        c.ellipse_rotated(
            x,
            y + 1,
            r,
            6,
            angle,
            if open { 0x0006_0505 } else { 0x00EA_E9EA },
        );
    }
}
fn hinge(c: &mut Canvas) {
    c.rounded_vgrad(rect(127, 566, 889, 78), 5, 0x00B2_AFB0, 0x0082_8184);
    c.rounded_vgrad(rect(130, 613, 883, 38), 5, 0x000E_0F12, 0x0036_3943);
    for y in 631..818 {
        let ink = tone(
            y,
            &[
                (631, 0x004A_494A),
                (635, 0x00A0_9D9D),
                (641, 0x00D8_D6D6),
                (648, 0x00A8_A5A4),
                (673, WHITE),
                (679, WHITE),
                (705, 0x00AF_ADAF),
                (733, 0x00C3_BFC0),
                (782, 0x00EF_EEEE),
                (817, 0x00DD_DCDE),
            ],
        );
        c.fill(rect(126, y, 892, 1), ink);
        for x in [125, 1018] {
            c.blend(x, y as i32, INK, (817 - y) as u32);
        }
    }
    for x in [4, 1020] {
        c.rounded(rect(x, 637, 120, 94), 18, 0x0052_5154);
        c.rounded_vgrad(rect(x, 638, 120, 88), 18, 0x00A7_A3A2, 0x00A1_9E9F);
        for y in 646..719 {
            let ink = tone(
                y,
                &[
                    (646, 0x00AC_A9A8),
                    (671, WHITE),
                    (677, WHITE),
                    (713, 0x009B_9899),
                    (719, 0x00AE_ABAB),
                ],
            );
            c.fill(rect(x + 2, y, 116, 1), ink);
        }
    }
}
const CAPTIONS: [&str; 7] = ["释义", "例句", "例证", "反义", "片语", "用法", "句型"];
const NUMBER_LABELS: [&str; 10] = [
    "释义", "例句", "例证", "反义", "片语", "用法", "句型", "反查", "变速", "复读",
];
const NUMBER_X: [i32; 10] = [82, 192, 299, 408, 517, 625, 735, 843, 950, 1060];

const QWERTY: [(BbkKey, &str, &str); 11] = [
    (BbkKey::Q, "Q", "Ac"),
    (BbkKey::W, "W", "c"),
    (BbkKey::E, "E", "+/-"),
    (BbkKey::R, "R", "%"),
    (BbkKey::T, "T", "·"),
    (BbkKey::Y, "Y", "+"),
    (BbkKey::U, "U", "−"),
    (BbkKey::I, "I", "×"),
    (BbkKey::O, "O", "÷"),
    (BbkKey::P, "P", "="),
    (BbkKey::Space, "空格", "Exp"),
];
const QWERTY_X: [i32; 11] = [82, 182, 280, 379, 477, 575, 673, 770, 868, 966, 1062];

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
const ASDF_X: [i32; 9] = [82, 180, 277, 374, 470, 567, 663, 757, 851];
const ZXCV: [(BbkKey, &str, &str); 7] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ""),
    (BbkKey::C, "C", ""),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M-"),
    (BbkKey::N, "N", "MC"),
    (BbkKey::M, "M", "MR"),
];
const ZXCV_X: [i32; 7] = [184, 283, 384, 484, 585, 684, 785];
fn controls(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    // Keep the firmware matrix order, including the two pronunciation keys.
    for (code, word, x, face) in [
        (OnOff, "开关", 195, 0x00C4_1D2B),
        (HomeMenu, "目录", 303, 0x0000_887A),
        (EcSj, "双解", 411, 0x0000_887A),
        (EcSw, "十万", 519, 0x0000_887A),
        (Ce, "汉英", 627, 0x0000_887A),
        (Dlg, "下载", 734, 0x0000_887A),
        (Spk, "美音", 842, 0x00D3_999F),
        (Download, "英音", 949, 0x00D3_999F),
    ] {
        let edge = mix(face, INK, 1, 2);
        c.ellipse(x, 797, 44, 42, WHITE);
        c.ellipse_vgrad(x, 795, 42, 39, mix(edge, WHITE, 1, 1), WHITE);
        c.ellipse(x, 801, 39, 33, edge);
        c.ellipse_vgrad(x, 801, 36, 31, mix(face, WHITE, 3, 1), edge);
        c.ellipse_vgrad(x, 801, 34, 28, mix(face, WHITE, 8, 1), face);
        c.ellipse_alpha(x, 780, 18, 3, WHITE, 35);
        label(c, word, x, 800, 24, 51, WHITE);
        add_key(keys, code, x, 801, 77, 64);
    }
    label(c, "RESET", 1063, 807, 18, 60, INK);
    c.ellipse(1065, 826, 9, 8, 0x0084_8080);
    c.ellipse(1065, 827, 7, 7, INK);
    for (i, x) in NUMBER_X.into_iter().enumerate() {
        label(c, NUMBER_LABELS[i], x, 846, 20, 43, INK);
        c.ellipse(x, 887, 33, 31, WHITE);
        c.ellipse(x, 887, 31, 29, INK);
        c.ellipse_vgrad(x, 886, 29, 28, 0x00AE_B3B7, 0x0032_3639);
        c.ellipse_vgrad(x, 886, 27, 26, 0x007C_8285, 0x0087_9093);
        label(c, &((i + 1) % 10).to_string(), x, 884, 36, 20, WHITE);
        add_key(keys, digit_key(i), x, 887, 62, 58);
    }
}
// Squared ovals with a polished upper edge and a recessed lower rim.
fn keycap(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, face: u32) {
    for v in -h - 2..=h + 2 {
        for u in -w - 2..=w + 2 {
            let r = ((u as f32 / w as f32).powi(4) + (v as f32 / h as f32).powi(4))
                .sqrt()
                .sqrt();
            let d = (1. - r) * h as f32;
            if d < -1.5 {
                continue;
            }
            let bevel = mix(
                0x00CA_CDD0,
                INK,
                (h - v).max(0) as u32,
                (h + v).max(0) as u32,
            );
            let color = if d < 0. {
                0x00ED_ECEC
            } else if d < 1.8 {
                if v < -h / 2 {
                    bevel
                } else {
                    INK
                }
            } else if d < 5. {
                mix(bevel, face, ((5. - d) * 10.) as u32, (d * 10.) as u32)
            } else {
                mix(face, WHITE, 230, (h - v) as u32 / 4)
            };
            c.put(x + u, y + v, color);
        }
    }
}
fn captions(c: &mut Canvas) {
    for (x, word, w) in [(76, "sin", 27), (176, "cos", 31), (272, "tan", 31)] {
        label(c, word, x, 1002, 20, w, INK);
        label(c, "−1", x + w / 2 + 7, 995, 14, 15, INK);
    }
    for (x, word, w) in [
        (370, "hyp", 34),
        (462, "10", 22),
        (560, "e", 12),
        (742, "x", 11),
        (852, "X!", 19),
    ] {
        label(c, word, x, 1002, 20, w, INK);
    }
    for (x, word) in [(479, "x"), (573, "x"), (753, "2")] {
        label(c, word, x, 995, 14, 9, INK);
    }
    label(c, "x", 649, 997, 14, 8, INK);
    c.poly(
        &[
            (653, 1001),
            (656, 1000),
            (659, 1005),
            (662, 992),
            (664, 992),
            (660, 1009),
            (658, 1009),
            (655, 1002),
        ],
        INK,
    );
    label(c, "Y", 672, 1001, 20, 13, INK);
    c.ellipse_ring(1048, 922, 3, 3, 1, INK);
    for x in [1059, 1071, 1076] {
        c.line(x, 922, x + 2, 919, 1, INK);
    }
    label(c, "Caps", 81, 1084, 22, 49, INK);
    label(c, "Shift", 78, 1172, 22, 45, INK);
    for (x, word, w) in [
        (185, ")", 6),
        (577, "/", 10),
        (682, "?", 10),
        (758, "*", 12),
    ] {
        label(
            c,
            word,
            x,
            if word == "*" { 1089 } else { 1085 },
            22,
            w,
            INK,
        );
    }
    c.poly(
        &[
            (277, 1082),
            (282, 1082),
            (282, 1088),
            (278, 1092),
            (280, 1087),
            (277, 1087),
        ],
        INK,
    );
    c.ellipse(382, 1083, 2, 2, INK);
    c.fill(rect(476, 1082, 16, 2), INK);
}
fn keyboard(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (row, xs, y) in [
        (QWERTY.as_slice(), QWERTY_X.as_slice(), 959),
        (ASDF.as_slice(), ASDF_X.as_slice(), 1042),
        (ZXCV.as_slice(), ZXCV_X.as_slice(), 1128),
    ] {
        for (&(code, main, sub), &x) in row.iter().zip(xs) {
            let h = if y == 1128 { 30 } else { 28 };
            keycap(c, x, y, 41, h, GREY);
            add_key(keys, code, x, y, 82, h * 2);
            if code == BbkKey::Space {
                label(c, "空", x - 16, y - 13, 20, 20, WHITE);
                label(c, "格", x - 16, y + 5, 20, 20, WHITE);
                label(c, "Exp", x + 13, y - 3, 20, 33, WHITE);
                continue;
            }
            italic(
                c,
                main,
                x - 14,
                y - 4,
                34,
                match main {
                    "I" => 8,
                    "W" | "M" => 27,
                    "J" => 17,
                    _ => 23,
                },
                WHITE,
            );
            match sub {
                "" => {}
                "·" => c.fill(rect((x + 10) as usize, (y - 4) as usize, 8, 8), WHITE),
                "xʸ" => {
                    label(c, "x", x + 9, y, 24, 13, WHITE);
                    label(c, "y", x + 20, y - 9, 18, 11, WHITE);
                }
                "√" => c.poly(
                    &[
                        (x + 3, y + 4),
                        (x + 6, y + 4),
                        (x + 8, y + 8),
                        (x + 13, y - 8),
                        (x + 27, y - 8),
                        (x + 27, y - 6),
                        (x + 15, y - 6),
                        (x + 10, y + 9),
                        (x + 5, y + 9),
                    ],
                    WHITE,
                ),
                _ => {
                    let (size, width) = match sub {
                        "(" => (22, 7),
                        "c" => (22, 12),
                        "π" | "%" => (24, 18),
                        "+" | "−" | "×" | "÷" | "=" => (26, 17),
                        "Ac" => (22, 27),
                        _ => (20, 30),
                    };
                    label(c, sub, x + 14, y - 1, size, width, WHITE);
                }
            }
        }
    }
    captions(c);
}
fn navigation(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    for (code, x, y, dx, dy, double) in [
        (Up, 953, 1050, 0, -1, false),
        (Left, 889, 1127, -1, 0, false),
        (Right, 1019, 1127, 1, 0, false),
        (Down, 955, 1207, 0, 1, false),
        (PgUp, 1072, 1050, 0, -1, true),
        (PgDn, 1076, 1207, 0, 1, true),
    ] {
        let h = if dy == 1 { 44 } else { 41 };
        // Broaden the base of each directional key opposite its tip.
        for v in -h - 6..=h + 6 {
            for u in -41..=41 {
                let t = v as f32 / h as f32;
                let w = 36. * (1. - 0.24 * t);
                let d = 36. * (1. - ((u as f32 / w).powi(2) + t * t).sqrt());
                if d < -5. {
                    continue;
                }
                let a = x + v * dx - u * dy;
                let b = y + v * dy + u * dx;
                let color = if d < -2. {
                    if double {
                        0x00E9_E8E9
                    } else {
                        0x00BC_B9B9
                    }
                } else if d < 0. {
                    WHITE
                } else if d < 2. {
                    INK
                } else if d < 4. {
                    mix(BLUE, if b < y { WHITE } else { INK }, 6, 1)
                } else {
                    BLUE
                };
                c.put(a, b, color);
            }
        }
        let (w, height) = if dx == 0 { (71, h * 2) } else { (82, 71) };
        add_key(keys, code, x, y, w, height);
        if double {
            for off in [-10, 10] {
                c.triangle(x, y + off, 14, (dx, dy), WHITE);
            }
        } else {
            c.triangle(x, y, 16, (dx, dy), WHITE);
        }
    }
}
fn action_keys(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    use BbkKey::*;
    for (code, word, x, y) in [
        (Input, "输入法", 81, 1127),
        (Zy, "中英符", 80, 1218),
        (Help, "帮 助", 180, 1218),
        (Search, "查 找", 277, 1218),
        (Insert, "插 入", 373, 1218),
        (Modify, "修 改", 471, 1218),
        (Del, "删 除", 568, 1218),
    ] {
        keycap(c, x, y, 42, 31, BLUE);
        label(
            c,
            word,
            x,
            y - 4,
            24,
            if code == Zy || code == Input { 72 } else { 57 },
            WHITE,
        );
        add_key(keys, code, x, y, 84, 62);
    }
    let exit = &[
        (630, 1218),
        (636, 1206),
        (655, 1196),
        (693, 1186),
        (703, 1186),
        (710, 1192),
        (729, 1239),
        (726, 1250),
        (708, 1251),
        (673, 1246),
        (646, 1237),
        (632, 1228),
    ];
    let enter = &[
        (723, 1191),
        (726, 1184),
        (737, 1181),
        (790, 1182),
        (836, 1188),
        (874, 1200),
        (893, 1210),
        (896, 1219),
        (891, 1229),
        (868, 1240),
        (820, 1250),
        (762, 1253),
        (750, 1251),
    ];
    for (code, word, x, w, outline) in [
        (Exit, "跳 出", 681, 86, exit.as_slice()),
        (Enter, "输   入", 811, 147, enter.as_slice()),
    ] {
        for (scale, ink) in [(104, WHITE), (100, INK), (95, 0x003A_4E68), (88, BLUE)] {
            let shape: Vec<_> = outline
                .iter()
                .map(|&(u, v)| (x + (u - x) * scale / 100, 1218 + (v - 1218) * scale / 100))
                .collect();
            c.poly_vgrad(&shape, mix(ink, WHITE, 9, 1), ink);
        }
        label(
            c,
            word,
            x,
            1214,
            26,
            if code == Exit { 56 } else { 77 },
            WHITE,
        );
        add_key(keys, code, x, 1217, w, 57);
    }
}
pub(super) fn draw(c: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(60);
    housing(c);
    lid(c);
    hinge(c);
    controls(c, &mut keys);
    keyboard(c, &mut keys);
    navigation(c, &mut keys);
    action_keys(c, &mut keys);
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
fn preview_buttons_have_independent_highlights() {
    use crate::DeviceSkin;
    use bbkemu_core::model::MODEL_5980;
    let skin = DeviceSkin::code(&MODEL_5980, 4).unwrap();
    for (x, y, key) in [
        (1078, 1248, BbkKey::PgDn),
        (955, 1247, BbkKey::Down),
        (1064, 957, BbkKey::Space),
        (701, 1216, BbkKey::Exit),
        (824, 1216, BbkKey::Enter),
        (842, 800, BbkKey::Spk),
        (949, 800, BbkKey::Download),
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
    assert_eq!(codes.len(), 60);
}
