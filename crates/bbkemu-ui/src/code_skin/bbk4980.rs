//! Code-drawn BBK A4980 shell.
//!
//! Coordinates are expressed in the 2181x2550 source space of `res/4980.png`
//! and were measured from it, so the drawing reproduces the real key layout,
//! silk-screen labels and body mouldings.
//!
//! The reference art shows the later A4980 keyboard: eight coloured command
//! keys above the number row, ten round number keys, three rows of beige
//! rounded caps and a six-key purple navigation cluster on the right.

use bbkemu_core::input::BbkKey;

use super::{
    add_key, cap, round_cap, shade_color, superscript_label, tint, Canvas, CapStyle, KeyRegion,
    KeyText, Rect, SZ_LETTER, SZ_SUB, SZ_SUP,
};

// ---------------------------------------------------------------------------
// Palette (sampled from the reference photograph)
// ---------------------------------------------------------------------------

const SHELL_TOP: u32 = 0xE9EAF0;
const SHELL_BOTTOM: u32 = 0xD4D5DE;
const SHELL_EDGE: u32 = 0xB4B5C0;
const LID_TOP: u32 = 0xEDEEF3;
const LID_BOTTOM: u32 = 0xD9DAE2;
const BEZEL: u32 = 0xECECF1;
const BEZEL_EDGE: u32 = 0xB7B7BE;
const DECK_TOP: u32 = 0xE4E5ED;
const DECK_BOTTOM: u32 = 0xD6D7E0;
const DECK_EDGE: u32 = 0xBFC0CA;
const HINGE_TOP: u32 = 0xFAFBFD;
const HINGE_BOTTOM: u32 = 0xC8C9D1;
const HINGE_EDGE: u32 = 0x9FA0AA;

const GLASS_TOP: u32 = 0x8C9B92;
const GLASS_BOTTOM: u32 = 0x7F8E87;
const GLASS_FRAME: u32 = 0x2C3230;

const KEY_FACE_TOP: u32 = 0xF3EFD7;
const KEY_FACE_BOTTOM: u32 = 0xCFC9A8;
const KEY_EDGE: u32 = 0x4E4A38;

const PURPLE_TOP: u32 = 0x666082;
const PURPLE_BOTTOM: u32 = 0x453F64;
const PURPLE_EDGE: u32 = 0x231F36;

const RED_TOP: u32 = 0xE2604F;
const RED_BOTTOM: u32 = 0xC74135;
const GREEN_TOP: u32 = 0x02AA68;
const GREEN_BOTTOM: u32 = 0x00814F;
const BROWN_TOP: u32 = 0xCE9A70;
const BROWN_BOTTOM: u32 = 0xB07C54;

const INK: u32 = 0x1E1E1C;
const WHITE: u32 = 0xFFFFFF;
const BRAND_BLUE: u32 = 0x0D49A4;
const BRAND_RED: u32 = 0xB42A3C;
const MUTED: u32 = 0x8E8E96;

const BEIGE: CapStyle = CapStyle {
    top: KEY_FACE_TOP,
    bottom: KEY_FACE_BOTTOM,
    edge: KEY_EDGE,
};
const PURPLE: CapStyle = CapStyle {
    top: PURPLE_TOP,
    bottom: PURPLE_BOTTOM,
    edge: PURPLE_EDGE,
};
const RED: CapStyle = CapStyle {
    top: RED_TOP,
    bottom: RED_BOTTOM,
    edge: 0x8A2A22,
};
const GREEN: CapStyle = CapStyle {
    top: GREEN_TOP,
    bottom: GREEN_BOTTOM,
    edge: 0x005232,
};
const BROWN: CapStyle = CapStyle {
    top: BROWN_TOP,
    bottom: BROWN_BOTTOM,
    edge: 0x6E4C30,
};

// Text sizes calibrated against the ink heights on the photograph.
const SZ_BRAND: u8 = 52;
const SZ_MODEL: u8 = 38;
const SZ_SIDE: u8 = 24;
const SZ_SCREEN_NUM: u8 = 26;
const SZ_TAG: u8 = 22;
const SZ_DIGIT: u8 = 44;
const SZ_CAP: u8 = 30;
const SZ_BOTTOM: u8 = 28;
const SZ_INSIDE: u8 = 38;

/// The device silhouette inside the 2181x2550 source space.
const BODY: Rect = Rect {
    x: 2,
    y: 2,
    width: 2177,
    height: 2546,
};

const BEZEL_RECT: Rect = Rect {
    x: 126,
    y: 220,
    width: 1592,
    height: 805,
};

// ---------------------------------------------------------------------------
// Shell
// ---------------------------------------------------------------------------

/// Draw the whole A4980 device. Returns the clickable key regions.
pub(super) fn draw(canvas: &mut Canvas, screen: Rect) -> Vec<KeyRegion> {
    draw_shell(canvas);
    draw_display(canvas, screen);
    draw_brand(canvas);
    draw_side_labels(canvas);
    draw_speaker(canvas);
    draw_inside_badge(canvas);
    draw_hinge(canvas);
    draw_deck(canvas);
    draw_keyboard(canvas)
}

fn draw_shell(canvas: &mut Canvas) {
    canvas.rounded_vgrad(BODY, 62, SHELL_TOP, SHELL_BOTTOM);
    canvas.rounded_ring(BODY, 62, 4, SHELL_EDGE);
    canvas.rounded_ring(
        Rect {
            x: BODY.x + 8,
            y: BODY.y + 8,
            width: BODY.width - 16,
            height: BODY.height - 16,
        },
        56,
        2,
        tint(SHELL_TOP, 70),
    );
    // Silver lid plate.
    canvas.rounded_vgrad(
        Rect {
            x: 110,
            y: 150,
            width: 1850,
            height: 880,
        },
        34,
        LID_TOP,
        LID_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 110,
            y: 150,
            width: 1850,
            height: 880,
        },
        34,
        3,
        tint(SHELL_EDGE, 30),
    );
}

fn draw_display(canvas: &mut Canvas, screen: Rect) {
    canvas.rounded_vgrad(BEZEL_RECT, 30, tint(BEZEL, 40), shade_color(BEZEL, 12));
    canvas.rounded_ring(BEZEL_RECT, 30, 4, BEZEL_EDGE);
    canvas.rounded_ring(
        Rect {
            x: BEZEL_RECT.x + 8,
            y: BEZEL_RECT.y + 8,
            width: BEZEL_RECT.width - 16,
            height: BEZEL_RECT.height - 16,
        },
        24,
        2,
        tint(BEZEL, 80),
    );

    // Recessed frame around the glass.
    let frame = Rect {
        x: screen.x - 10,
        y: screen.y - 10,
        width: screen.width + 20,
        height: screen.height + 20,
    };
    canvas.rounded(frame, 8, GLASS_FRAME);
    canvas.rounded_vgrad(screen, 6, GLASS_TOP, GLASS_BOTTOM);

    // Faint diagonal sheen across the glass.
    for y in screen.y..screen.y + screen.height {
        let t = (y - screen.y) as f32 / screen.height as f32;
        for x in screen.x..screen.x + screen.width {
            let u = (x - screen.x) as f32 / screen.width as f32;
            let sheen = (1.0 - (u * 0.75 + t * 0.25)) * 8.0;
            if sheen > 1.0 {
                let color = tint(GLASS_TOP, sheen as u32);
                canvas.blend(x as i32, y as i32, color, (sheen * 1.5) as u32);
            }
        }
    }

    // Numerals 1..10 printed on the bezel under the glass.
    const NUMERAL_X: [i32; 10] = [430, 525, 620, 715, 810, 905, 1000, 1095, 1190, 1310];
    for (index, center) in NUMERAL_X.iter().enumerate() {
        let label = (index + 1).to_string();
        canvas.text_centered(&label, *center, 985, SZ_SCREEN_NUM, INK);
    }
}

fn draw_brand(canvas: &mut Canvas) {
    canvas.text_centered("步步高", 410, 152, SZ_BRAND, BRAND_BLUE);
    canvas.text_centered("朗文4980", 740, 152, SZ_MODEL, BRAND_RED);
}

/// The seven dictionary tabs printed down the right edge of the bezel.
fn draw_side_labels(canvas: &mut Canvas) {
    const LABELS: [&str; 7] = ["释义", "例句", "例证", "反义", "片语", "用法", "句型"];
    for (index, label) in LABELS.iter().enumerate() {
        canvas.text_centered(label, 1628, 352 + index as i32 * 82, SZ_SIDE, INK);
    }
}

fn draw_speaker(canvas: &mut Canvas) {
    for row in 0..5 {
        let y = 392 + row * 68;
        for x in [1775, 1915] {
            canvas.ellipse(x, y, 44, 13, 0x3A3A3A);
            canvas.ellipse(x, y - 3, 36, 7, 0x1A1A1A);
        }
    }
}

fn draw_inside_badge(canvas: &mut Canvas) {
    // Small book cover above the "inside" lozenge.
    canvas.rounded(
        Rect {
            x: 1795,
            y: 690,
            width: 150,
            height: 190,
        },
        10,
        0x2A2A30,
    );
    canvas.rounded(
        Rect {
            x: 1805,
            y: 700,
            width: 130,
            height: 70,
        },
        6,
        0xD8452F,
    );
    canvas.rounded(
        Rect {
            x: 1805,
            y: 775,
            width: 130,
            height: 55,
        },
        4,
        0xF2B233,
    );
    canvas.rounded(
        Rect {
            x: 1805,
            y: 835,
            width: 130,
            height: 34,
        },
        4,
        0x3A5BA8,
    );
    canvas.text_centered("朗文", 1870, 735, SZ_TAG, WHITE);

    let centre = (1860, 930);
    canvas.ellipse(centre.0, centre.1, 156, 72, 0x1C3E9E);
    canvas.ellipse(centre.0, centre.1, 146, 62, 0xF4F6FB);
    canvas.ellipse_ring(centre.0, centre.1, 156, 72, 6, 0x2E55B8);
    canvas.text_centered_sheared("inside", centre.0 - 8, centre.1, SZ_INSIDE, 0x1C3E9E, 0.18);
    canvas.text("®", centre.0 + 104, centre.1 - 24, SZ_TAG, 0x1C3E9E);
}

fn draw_hinge(canvas: &mut Canvas) {
    let barrel = Rect {
        x: 245,
        y: 1148,
        width: 1690,
        height: 145,
    };
    canvas.rounded_vgrad(barrel, 72, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(barrel, 72, 4, HINGE_EDGE);
    canvas.rounded(
        Rect {
            x: barrel.x + 30,
            y: barrel.y + 14,
            width: barrel.width - 60,
            height: 30,
        },
        15,
        0xFFFFFF,
    );
    canvas.line(245, 1300, 1935, 1300, 4, shade_color(HINGE_BOTTOM, 50));
}

fn draw_deck(canvas: &mut Canvas) {
    canvas.rounded_vgrad(
        Rect {
            x: 12,
            y: 1305,
            width: 2157,
            height: 1228,
        },
        34,
        DECK_TOP,
        DECK_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 12,
            y: 1305,
            width: 2157,
            height: 1228,
        },
        34,
        3,
        DECK_EDGE,
    );
}

// ---------------------------------------------------------------------------
// Keyboard
// ---------------------------------------------------------------------------

fn draw_keyboard(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();

    // Coloured command row above the number keys.
    const COMMANDS: [(BbkKey, &str, CapStyle); 8] = [
        (BbkKey::OnOff, "开关", RED),
        (BbkKey::HomeMenu, "目录", GREEN),
        (BbkKey::EcSj, "双解", GREEN),
        (BbkKey::EcSw, "十万", GREEN),
        (BbkKey::Ce, "汉英", BROWN),
        (BbkKey::Dlg, "对话", BROWN),
        (BbkKey::Download, "下载", BROWN),
        (BbkKey::Spk, "发音", BROWN),
    ];
    const COMMAND_X: [i32; 8] = [381, 580, 778, 977, 1177, 1374, 1573, 1774];
    for (index, (key, label, style)) in COMMANDS.iter().enumerate() {
        let x = COMMAND_X[index];
        cap(canvas, x, 1488, 142, 102, *style);
        canvas.text_centered(label, x, 1488, SZ_CAP, WHITE);
        add_key(&mut keys, *key, x, 1488, 142, 102);
    }
    canvas.text_centered("RESET", 1990, 1445, SZ_TAG, MUTED);
    canvas.ellipse(1990, 1508, 9, 9, 0xB42A3C);

    // Field legends and the ten round number keys.
    const FIELDS: [(BbkKey, &str, &str); 10] = [
        (BbkKey::Key1, "1", "释义"),
        (BbkKey::Key2, "2", "例句"),
        (BbkKey::Key3, "3", "例证"),
        (BbkKey::Key4, "4", "反义"),
        (BbkKey::Key5, "5", "片语"),
        (BbkKey::Key6, "6", "用法"),
        (BbkKey::Key7, "7", "句型"),
        (BbkKey::Key8, "8", "反查"),
        (BbkKey::Key9, "9", "语速"),
        (BbkKey::Key0, "0", "复读"),
    ];
    const NUMBER_X: [i32; 10] = [167, 373, 578, 780, 981, 1180, 1380, 1587, 1794, 2002];
    for (index, (key, digit, field)) in FIELDS.iter().enumerate() {
        let x = NUMBER_X[index];
        canvas.text_centered(field, x, 1555, SZ_TAG, INK);
        cap(canvas, x, 1657, 112, 108, BEIGE);
        canvas.text_centered(digit, x, 1657, SZ_DIGIT, INK);
        add_key(&mut keys, *key, x, 1657, 112, 108);
    }

    // QWERTY row with its secondary maths legends.
    const Q_ROW: [(BbkKey, &str, &str); 10] = [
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
    ];
    const Q_X: [i32; 10] = [159, 342, 528, 714, 895, 1080, 1263, 1445, 1628, 1811];
    for (index, (key, glyph, suffix)) in Q_ROW.iter().enumerate() {
        let x = Q_X[index];
        letter_round(
            canvas,
            &mut keys,
            *key,
            x,
            1802,
            150,
            98,
            KeyText {
                glyph,
                suffix,
                superscript: "",
            },
        );
    }
    // The tall 空格/Exp key at the right edge of the QWERTY row.
    round_cap(canvas, 2005, 1802, 150, 98, 28, BEIGE);
    canvas.text_centered("空", 1978, 1785, SZ_TAG, INK);
    canvas.text_centered("格", 1978, 1825, SZ_TAG, INK);
    canvas.text_centered("Exp", 2042, 1812, SZ_TAG, INK);
    add_key(&mut keys, BbkKey::Space, 2005, 1802, 150, 98);

    const MATH: [(&str, &str); 9] = [
        ("sin", "-1"),
        ("cos", "-1"),
        ("tan", "-1"),
        ("hyp", ""),
        ("10", "x"),
        ("e", "x"),
        ("√y", "x"),
        ("x", "2"),
        ("x", "!"),
    ];
    for (index, (base, sup)) in MATH.iter().enumerate() {
        superscript_label(canvas, base, sup, 20, 14, INK, Q_X[index] + 8, 1890);
    }

    // Home row.
    const A_ROW: [(BbkKey, &str, &str, &str); 9] = [
        (BbkKey::A, "A", "sin", ""),
        (BbkKey::S, "S", "cos", ""),
        (BbkKey::D, "D", "tan", ""),
        (BbkKey::F, "F", "1/x", ""),
        (BbkKey::G, "G", "log", ""),
        (BbkKey::H, "H", "ln", ""),
        (BbkKey::J, "J", "x", "y"),
        (BbkKey::K, "K", "√", ""),
        (BbkKey::L, "L", "π", ""),
    ];
    const A_X: [i32; 9] = [160, 344, 526, 709, 891, 1070, 1252, 1431, 1611];
    for (index, (key, glyph, suffix, superscript)) in A_ROW.iter().enumerate() {
        letter_round(
            canvas,
            &mut keys,
            *key,
            A_X[index],
            1971,
            150,
            98,
            KeyText {
                glyph,
                suffix,
                superscript,
            },
        );
    }

    // Printed legends between the home and bottom rows.
    const LEGENDS: [&str; 8] = ["Caps", ")", ",", ".", "−", "/", "?", "*"];
    const LEGEND_X: [i32; 8] = [158, 349, 534, 723, 913, 1103, 1292, 1482];
    for (index, label) in LEGENDS.iter().enumerate() {
        canvas.text_centered(label, LEGEND_X[index], 2052, SZ_TAG, INK);
    }

    // Bottom letter row.
    const Z_ROW: [(BbkKey, &str, &str); 7] = [
        (BbkKey::Z, "Z", "("),
        (BbkKey::X, "X", ""),
        (BbkKey::C, "C", ""),
        (BbkKey::V, "V", "M+"),
        (BbkKey::B, "B", "M−"),
        (BbkKey::N, "N", "MC"),
        (BbkKey::M, "M", "MR"),
    ];
    const Z_X: [i32; 7] = [349, 534, 723, 913, 1103, 1292, 1482];
    for (index, (key, glyph, suffix)) in Z_ROW.iter().enumerate() {
        letter_round(
            canvas,
            &mut keys,
            *key,
            Z_X[index],
            2145,
            146,
            100,
            KeyText {
                glyph,
                suffix,
                superscript: "",
            },
        );
    }

    // Tall 输入法 key on the left, with the Shift legend printed below it.
    round_cap(canvas, 158, 2142, 150, 105, 26, PURPLE);
    canvas.text_centered("输入法", 158, 2142, SZ_CAP, WHITE);
    add_key(&mut keys, BbkKey::Input, 158, 2142, 150, 105);
    canvas.text_centered("Shift", 158, 2228, SZ_TAG, INK);

    // Bottom command row.
    const BOTTOM: [(BbkKey, &str, i32, i32); 8] = [
        (BbkKey::Zy, "中英符", 152, 150),
        (BbkKey::Help, "帮助", 341, 150),
        (BbkKey::Search, "查找", 519, 150),
        (BbkKey::Insert, "插入", 700, 150),
        (BbkKey::Modify, "修改", 878, 150),
        (BbkKey::Del, "删除", 1059, 150),
        (BbkKey::Exit, "跳出", 1251, 140),
        (BbkKey::Enter, "输 入", 1516, 320),
    ];
    for (key, label, x, width) in BOTTOM {
        round_cap(canvas, x, 2320, width, 110, 28, PURPLE);
        canvas.text_centered(label, x, 2320, SZ_BOTTOM, WHITE);
        add_key(&mut keys, key, x, 2320, width, 110);
    }

    draw_navigation(canvas, &mut keys);
    draw_latch(canvas);
    keys
}

/// A beige rounded cap with the big glyph, small suffix and optional
/// superscript shared by all three letter rows.
#[allow(clippy::too_many_arguments)]
fn letter_round(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    key: BbkKey,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
    text: KeyText<'_>,
) {
    round_cap(canvas, center_x, center_y, width, height, 26, BEIGE);
    let KeyText {
        glyph,
        suffix,
        superscript,
    } = text;
    let letter_width = Canvas::text_width(glyph, SZ_LETTER);
    let suffix_width = if suffix.is_empty() {
        0
    } else {
        Canvas::text_width(suffix, SZ_SUB)
    };
    let sup_width = if superscript.is_empty() {
        0
    } else {
        Canvas::text_width(superscript, SZ_SUP)
    };
    let total = letter_width + suffix_width + sup_width + 2;
    let left = center_x - total / 2;
    canvas.text_sheared(glyph, left, center_y + 14, SZ_LETTER, INK, 0.08);
    if !suffix.is_empty() {
        canvas.text(suffix, left + letter_width + 1, center_y + 15, SZ_SUB, INK);
    }
    if !superscript.is_empty() {
        canvas.text(
            superscript,
            left + letter_width + suffix_width,
            center_y + 8,
            SZ_SUP,
            INK,
        );
    }
    add_key(keys, key, center_x, center_y, width, height);
}

/// Six purple guitar-pick navigation keys: single/double up and down plus the
/// left and right arrows.
fn draw_navigation(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    type NavKey = (BbkKey, i32, i32, (i32, i32), bool);
    const NAV: [NavKey; 6] = [
        (BbkKey::Up, 1800, 1995, (0, -1), false),
        (BbkKey::PgUp, 2030, 1995, (0, -1), true),
        (BbkKey::Left, 1678, 2145, (-1, 0), false),
        (BbkKey::Right, 1925, 2145, (1, 0), false),
        (BbkKey::Down, 1800, 2320, (0, 1), false),
        (BbkKey::PgDn, 2030, 2320, (0, 1), true),
    ];
    for (key, x, y, direction, double) in NAV {
        canvas.pick_vgrad(x, y, 78, direction, 0x6C6688, 0x474167);
        canvas.pick(x, y, 75, direction, 0x2A2540);
        canvas.pick(x, y, 71, direction, 0x565071);
        let (dx, dy) = direction;
        for step in -1..=1 {
            if double && step == 0 {
                continue;
            }
            let shift = step * 16;
            let cx = x + dx * 8 + (-dy) * shift;
            let cy = y + dy * 8 + dx * shift;
            canvas.triangle(cx, cy, 20, direction, WHITE);
        }
        add_key(keys, key, x, y, 150, 160);
    }
}

fn draw_latch(canvas: &mut Canvas) {
    canvas.rounded(
        Rect {
            x: 985,
            y: 2462,
            width: 210,
            height: 34,
        },
        10,
        0x141416,
    );
}
