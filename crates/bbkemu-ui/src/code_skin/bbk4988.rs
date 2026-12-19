//! Code-drawn BBK A4988 shell.
//!
//! Coordinates are expressed in the 2220x2666 source space of `res/4988.png`
//! and were measured from it. The A4988 is a silver clamshell with a dark
//! slate bezel and keyboard deck, a round red-ringed power key, dark oval
//! letter caps with white legends, and a light control panel below the deck
//! holding Exit, a large Enter, an oval navigation ring and a rocker.

use bbkemu_core::input::BbkKey;

use super::{
    add_key, cap, round_cap, superscript_label, tint, Canvas, CapStyle, KeyRegion, KeyText, Rect,
    SZ_LETTER, SZ_SUB, SZ_SUP,
};

/// Stable id shared with `bbkemu_core::model`.
pub(super) const MODEL_ID: &str = "4988";

// ---------------------------------------------------------------------------
// Palette (sampled from the reference photograph)
// ---------------------------------------------------------------------------

const SHELL_TOP: u32 = 0xD5D8E0;
const SHELL_BOTTOM: u32 = 0xBEC2CC;
const SHELL_EDGE: u32 = 0x8E939F;

const BEZEL_TOP: u32 = 0x8C94A2;
const BEZEL_BOTTOM: u32 = 0x6E7785;
const BEZEL_EDGE: u32 = 0x2F3540;

const GLASS_TOP: u32 = 0x7C8F81;
const GLASS_BOTTOM: u32 = 0x6A7D72;
const GLASS_FRAME: u32 = 0x1B1F22;

const HINGE_TOP: u32 = 0x7E8896;
const HINGE_BOTTOM: u32 = 0x555E6C;
const HINGE_END_TOP: u32 = 0xF6F8FB;
const HINGE_END_BOTTOM: u32 = 0xB6BBC4;

const DECK_TOP: u32 = 0x5F6774;
const DECK_BOTTOM: u32 = 0x4C5462;
const DECK_EDGE: u32 = 0x2D323C;

const PANEL_TOP: u32 = 0xE8EBF1;
const PANEL_BOTTOM: u32 = 0xBFC2CD;
const PANEL_EDGE: u32 = 0x9EA2AE;

const FIELD_TOP: u32 = 0x414347;
const FIELD_BOTTOM: u32 = 0x25272B;
const FIELD_EDGE: u32 = 0x121316;

const KEY_TOP: u32 = 0x1C1F22;
const KEY_BOTTOM: u32 = 0x070909;
const KEY_EDGE: u32 = 0x000000;

const FLAT_TOP: u32 = 0xC9CCD4;
const FLAT_BOTTOM: u32 = 0x9297A3;
const FLAT_EDGE: u32 = 0x4B505B;

const BUTTON_TOP: u32 = 0xD9DCE3;
const BUTTON_BOTTOM: u32 = 0x9DA2AE;
const BUTTON_EDGE: u32 = 0x5A5F6A;

const RED: u32 = 0xD8413A;
const INK: u32 = 0x1A1C1F;
const WHITE: u32 = 0xFFFFFF;

const FIELD: CapStyle = CapStyle {
    top: FIELD_TOP,
    bottom: FIELD_BOTTOM,
    edge: FIELD_EDGE,
};
const DARK_KEY: CapStyle = CapStyle {
    top: KEY_TOP,
    bottom: KEY_BOTTOM,
    edge: KEY_EDGE,
};
const FLAT: CapStyle = CapStyle {
    top: FLAT_TOP,
    bottom: FLAT_BOTTOM,
    edge: FLAT_EDGE,
};

// Text sizes calibrated against the ink heights on the photograph.
const SZ_BRAND: u8 = 52;
const SZ_SCREEN_NUM: u8 = 24;
const SZ_FIELD: u8 = 24;
const SZ_LEGEND: u8 = 22;
const SZ_FLAT: u8 = 24;
const SZ_BUTTON: u8 = 34;

const BODY: Rect = Rect {
    x: 2,
    y: 2,
    width: 2216,
    height: 2662,
};

const BEZEL_RECT: Rect = Rect {
    x: 190,
    y: 117,
    width: 1840,
    height: 910,
};

// ---------------------------------------------------------------------------
// Shell
// ---------------------------------------------------------------------------

/// Draw the whole A4988 device. Returns the clickable key regions.
pub(super) fn draw(canvas: &mut Canvas, screen: Rect) -> Vec<KeyRegion> {
    draw_body(canvas);
    draw_display(canvas, screen);
    draw_logo(canvas);
    draw_hinge(canvas);
    draw_deck(canvas);
    draw_keyboard(canvas)
}

fn draw_body(canvas: &mut Canvas) {
    canvas.rounded_vgrad(BODY, 80, SHELL_TOP, SHELL_BOTTOM);
    canvas.rounded_ring(BODY, 80, 5, SHELL_EDGE);
    canvas.rounded_ring(
        Rect {
            x: BODY.x + 10,
            y: BODY.y + 10,
            width: BODY.width - 20,
            height: BODY.height - 20,
        },
        72,
        2,
        tint(SHELL_TOP, 60),
    );
}

fn draw_display(canvas: &mut Canvas, screen: Rect) {
    canvas.rounded_vgrad(BEZEL_RECT, 26, BEZEL_TOP, BEZEL_BOTTOM);
    canvas.rounded_ring(BEZEL_RECT, 26, 4, BEZEL_EDGE);
    canvas.rounded_ring(
        Rect {
            x: BEZEL_RECT.x + 9,
            y: BEZEL_RECT.y + 9,
            width: BEZEL_RECT.width - 18,
            height: BEZEL_RECT.height - 18,
        },
        18,
        2,
        tint(BEZEL_TOP, 40),
    );
    let frame = Rect {
        x: screen.x - 12,
        y: screen.y - 12,
        width: screen.width + 24,
        height: screen.height + 24,
    };
    canvas.rounded(frame, 10, GLASS_FRAME);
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

    // Numerals 1..0 printed on the bezel under the glass.
    const NUMERAL_X: [i32; 10] = [640, 742, 844, 946, 1048, 1150, 1252, 1354, 1456, 1558];
    for (index, center) in NUMERAL_X.iter().enumerate() {
        let label = ((index + 1) % 10).to_string();
        canvas.text_centered(&label, *center, 1000, SZ_SCREEN_NUM, 0xE4E7EC);
    }
}

fn draw_logo(canvas: &mut Canvas) {
    let text = "步步高";
    let (cx, cy) = (1110, 1075);
    for (dx, dy) in [
        (-3, 0),
        (3, 0),
        (0, -3),
        (0, 3),
        (-3, -3),
        (3, 3),
        (-3, 3),
        (3, -3),
    ] {
        canvas.text_centered_sheared(text, cx + dx, cy + dy, SZ_BRAND, 0xEEF0F3, 0.18);
    }
    canvas.text_centered_sheared(text, cx, cy, SZ_BRAND, 0x16171A, 0.18);
}

fn draw_hinge(canvas: &mut Canvas) {
    // Silver end caps and the dark barrel between them.
    for x in [255, 1945] {
        let cap_rect = Rect {
            x: x - 115,
            y: 1215,
            width: 230,
            height: 155,
        };
        canvas.rounded_vgrad(cap_rect, 76, HINGE_END_TOP, HINGE_END_BOTTOM);
        canvas.rounded_ring(cap_rect, 76, 3, 0x7D838E);
    }
    let barrel = Rect {
        x: 386,
        y: 1221,
        width: 1437,
        height: 140,
    };
    canvas.rounded_vgrad(barrel, 70, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(barrel, 70, 4, 0x30353F);
    canvas.rounded(
        Rect {
            x: barrel.x + 40,
            y: barrel.y + 16,
            width: barrel.width - 80,
            height: 28,
        },
        14,
        0x99A2B0,
    );
}

fn draw_deck(canvas: &mut Canvas) {
    canvas.rounded_vgrad(
        Rect {
            x: 62,
            y: 1367,
            width: 2095,
            height: 715,
        },
        22,
        DECK_TOP,
        DECK_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 62,
            y: 1367,
            width: 2095,
            height: 715,
        },
        22,
        3,
        DECK_EDGE,
    );
    // Light control panel below the keys.
    canvas.rounded_vgrad(
        Rect {
            x: 62,
            y: 2080,
            width: 2095,
            height: 525,
        },
        22,
        PANEL_TOP,
        PANEL_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 62,
            y: 2080,
            width: 2095,
            height: 525,
        },
        22,
        3,
        PANEL_EDGE,
    );
}

// ---------------------------------------------------------------------------
// Keyboard
// ---------------------------------------------------------------------------

fn draw_keyboard(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();

    // Power key with its red ring.
    canvas.ellipse(192, 1545, 58, 44, 0xD9DCE3);
    canvas.ellipse_ring(192, 1545, 58, 44, 7, RED);
    canvas.ellipse_ring(192, 1545, 26, 24, 5, RED);
    canvas.line(192, 1520, 192, 1548, 4, RED);
    add_key(&mut keys, BbkKey::OnOff, 192, 1545, 116, 88);

    // Field row: ten dark pills with the white dictionary legends.
    const FIELDS: [(BbkKey, &str); 10] = [
        (BbkKey::Key1, "1释义"),
        (BbkKey::Key2, "2例句"),
        (BbkKey::Key3, "3例证"),
        (BbkKey::Key4, "4习语"),
        (BbkKey::Key5, "5同反"),
        (BbkKey::Key6, "6用法"),
        (BbkKey::Key7, "7语速"),
        (BbkKey::Key8, "8反查"),
        (BbkKey::Key9, "9复读"),
        (BbkKey::Key0, "0发音"),
    ];
    const FIELD_X: [i32; 10] = [377, 565, 750, 932, 1115, 1300, 1484, 1670, 1856, 2042];
    for (index, (key, label)) in FIELDS.iter().enumerate() {
        let x = FIELD_X[index];
        round_cap(canvas, x, 1545, 142, 64, 30, FIELD);
        canvas.text_centered(label, x, 1545, SZ_FIELD, WHITE);
        add_key(&mut keys, *key, x, 1545, 142, 64);
    }

    // QWERTY row.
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
    const Q_X: [i32; 10] = [192, 397, 599, 802, 1005, 1208, 1412, 1615, 1819, 2023];
    for (index, (key, glyph, suffix)) in Q_ROW.iter().enumerate() {
        let x = Q_X[index];
        cap(canvas, x, 1711, 162, 112, DARK_KEY);
        letter_text(
            canvas,
            x,
            1711,
            KeyText {
                glyph,
                suffix,
                superscript: "",
            },
        );
        add_key(&mut keys, *key, x, 1711, 162, 112);
    }

    const MATH: [(&str, &str); 9] = [
        ("sin", "-1"),
        ("cos", "-1"),
        ("tan", "-1"),
        ("hyp", ""),
        ("10", "x"),
        ("e", "x"),
        ("x√y", ""),
        ("x", "2"),
        ("x", "!"),
    ];
    for (index, (base, sup)) in MATH.iter().enumerate() {
        superscript_label(canvas, base, sup, 20, 14, WHITE, Q_X[index] + 12, 1790);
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
    const A_X: [i32; 9] = [291, 496, 702, 904, 1107, 1311, 1515, 1719, 1926];
    for (index, (key, glyph, suffix, superscript)) in A_ROW.iter().enumerate() {
        let x = A_X[index];
        cap(canvas, x, 1855, 162, 112, DARK_KEY);
        letter_text(
            canvas,
            x,
            1855,
            KeyText {
                glyph,
                suffix,
                superscript,
            },
        );
        add_key(&mut keys, *key, x, 1855, 162, 112);
    }

    // Legends printed between the home and bottom rows.
    const LEGENDS: [&str; 10] = [")", ",", ".", "−", "/", "?", "*", "o//", "Caps", "帮助"];
    const LEGEND_X: [i32; 10] = [175, 395, 600, 800, 1000, 1200, 1400, 1600, 1800, 2000];
    for (index, label) in LEGENDS.iter().enumerate() {
        canvas.text_centered(label, LEGEND_X[index], 1928, SZ_LEGEND, WHITE);
    }

    // Bottom letter row.
    const Z_ROW: [(BbkKey, &str, &str); 10] = [
        (BbkKey::Z, "Z", "("),
        (BbkKey::X, "X", ""),
        (BbkKey::C, "C", ""),
        (BbkKey::V, "V", "M+"),
        (BbkKey::B, "B", "M−"),
        (BbkKey::N, "N", "MC"),
        (BbkKey::M, "M", "MR"),
        (BbkKey::Space, "空格", "Exp"),
        (BbkKey::Input, "输入法", ""),
        (BbkKey::Zy, "中英符", ""),
    ];
    const Z_X: [i32; 10] = [189, 390, 595, 799, 1003, 1208, 1413, 1618, 1827, 2033];
    for (index, (key, glyph, suffix)) in Z_ROW.iter().enumerate() {
        let x = Z_X[index];
        cap(canvas, x, 2006, 162, 112, DARK_KEY);
        if index < 7 {
            letter_text(
                canvas,
                x,
                2006,
                KeyText {
                    glyph,
                    suffix,
                    superscript: "",
                },
            );
        } else if index == 7 {
            canvas.text_centered("空", x - 18, 1988, SZ_FIELD, WHITE);
            canvas.text_centered("格", x - 18, 2028, SZ_FIELD, WHITE);
            canvas.text_centered("Exp", x + 30, 2006, SZ_LEGEND, WHITE);
        } else {
            canvas.text_centered(glyph, x, 2006, SZ_FIELD, WHITE);
        }
        add_key(&mut keys, *key, x, 2006, 162, 112);
    }

    // Flat row under the letters.
    const FLAT_KEYS: [(BbkKey, &str, i32); 4] = [
        (BbkKey::HomeMenu, "目录", 689),
        (BbkKey::EcSj, "双解", 944),
        (BbkKey::EcSw, "朗汉", 1200),
        (BbkKey::Del, "Shift", 1444),
    ];
    for (key, label, x) in FLAT_KEYS {
        round_cap(canvas, x, 2125, 200, 60, 30, FLAT);
        canvas.text_centered(label, x, 2125, SZ_FLAT, INK);
        add_key(&mut keys, key, x, 2125, 200, 60);
    }

    draw_panel(canvas, &mut keys);
    keys
}

fn letter_text(canvas: &mut Canvas, center_x: i32, center_y: i32, text: KeyText<'_>) {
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
    canvas.text_sheared(glyph, left, center_y + 16, SZ_LETTER, WHITE, 0.08);
    if !suffix.is_empty() {
        canvas.text(
            suffix,
            left + letter_width + 1,
            center_y + 17,
            SZ_SUB,
            WHITE,
        );
    }
    if !superscript.is_empty() {
        canvas.text(
            superscript,
            left + letter_width + suffix_width,
            center_y + 10,
            SZ_SUP,
            WHITE,
        );
    }
}

/// Light control panel: speaker grille, Exit, Enter, the oval navigation ring,
/// the rocker and the RESET pinhole.
fn draw_panel(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    // Speaker perforations at the left.
    for row in 0..5 {
        for column in 0..6 {
            let x = 196 + column * 46 + row * 8;
            let y = 2246 + row * 52;
            canvas.ellipse_rotated(x, y, 13, 22, -0.35, 0x111214);
        }
    }

    canvas.text_centered("RESET", 1815, 2145, SZ_LEGEND, INK);
    canvas.ellipse(1840, 2200, 16, 16, 0x17191C);

    // Exit and Enter.
    canvas.ellipse(790, 2330, 86, 84, BUTTON_EDGE);
    canvas.ellipse_vgrad(790, 2330, 80, 78, BUTTON_TOP, BUTTON_BOTTOM);
    canvas.text_centered("Exit", 790, 2330, SZ_BUTTON, INK);
    add_key(keys, BbkKey::Exit, 790, 2330, 172, 168);

    canvas.ellipse(1090, 2350, 138, 132, BUTTON_EDGE);
    canvas.ellipse_vgrad(1090, 2350, 132, 126, BUTTON_TOP, BUTTON_BOTTOM);
    canvas.text_centered("Enter", 1090, 2350, SZ_BUTTON, INK);
    add_key(keys, BbkKey::Enter, 1090, 2350, 276, 264);

    // Oval navigation ring with a round knob in the centre.
    let (nx, ny) = (1550, 2385);
    canvas.ellipse(nx, ny, 238, 174, 0x4E525C);
    canvas.ellipse_vgrad(nx, ny, 232, 168, BUTTON_TOP, BUTTON_BOTTOM);
    canvas.ellipse_ring(nx, ny, 232, 168, 5, 0xE6E9EF);
    canvas.ellipse(nx, ny, 74, 72, 0x6E727C);
    canvas.ellipse_vgrad(nx, ny, 68, 66, 0xC9CCD4, 0x8E939E);

    let arrows: [(BbkKey, i32, i32, (i32, i32)); 4] = [
        (BbkKey::Up, nx, ny - 112, (0, -1)),
        (BbkKey::Down, nx, ny + 112, (0, 1)),
        (BbkKey::Left, nx - 162, ny, (-1, 0)),
        (BbkKey::Right, nx + 162, ny, (1, 0)),
    ];
    for (key, x, y, direction) in arrows {
        canvas.triangle(x, y, 26, direction, 0xF7F8FA);
        canvas.triangle(x, y, 22, direction, 0x4C505A);
        add_key(keys, key, x, y, 110, 110);
    }

    canvas.text_centered("修改", nx, 2200, SZ_LEGEND, INK);
    canvas.text_vertical_centered("删除", nx - 292, ny + 2, SZ_LEGEND, INK);
    canvas.text_vertical_centered("插入", nx + 286, ny + 2, SZ_LEGEND, INK);
    canvas.text_centered("查找", nx, 2582, SZ_LEGEND, INK);

    // Vertical rocker at the right.
    canvas.ellipse(1980, 2400, 78, 172, BUTTON_EDGE);
    canvas.ellipse_vgrad(1980, 2400, 72, 166, BUTTON_TOP, BUTTON_BOTTOM);
    canvas.triangle(1980, 2308, 24, (0, -1), 0x4C505A);
    canvas.triangle(1980, 2492, 24, (0, 1), 0x4C505A);
    add_key(keys, BbkKey::PgUp, 1980, 2312, 140, 150);
    add_key(keys, BbkKey::PgDn, 1980, 2488, 140, 150);

    // Bottom latch slot.
    canvas.rounded(
        Rect {
            x: 955,
            y: 2552,
            width: 215,
            height: 52,
        },
        16,
        0x0E0F11,
    );
    canvas.rounded_ring(
        Rect {
            x: 955,
            y: 2552,
            width: 215,
            height: 52,
        },
        16,
        3,
        0x6C717C,
    );
}
