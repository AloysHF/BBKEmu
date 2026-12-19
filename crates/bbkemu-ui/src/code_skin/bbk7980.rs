//! Code-drawn BBK 7980 shell.
//!
//! Coordinates are expressed in the 2238x2683 source space of `res/7980.png`
//! and were measured from it. The 7980 is a tall silver clamshell with a
//! 240x120 four-shade panel between two slatted speaker grilles, a blue hinge
//! barrel and keyboard deck, white digit caps, black letter caps and a grey
//! control panel with Esc, Enter and two arrow clusters.
//!
//! Unlike the A-series — whose keys are a `BbkKey` discriminant — the 7980
//! keyboard is a 64-contact matrix read over I/O ports 0/1. Each key therefore
//! registers a `code` (the matrix position, 0..=63) via [`add_key_code`]; the
//! `BbkKey` slot only carries the closest semantic match so `hit_test` still
//! returns something meaningful.

use bbkemu_core::input::BbkKey;

use super::{
    add_key_code, cap, letter_cap, round_cap, superscript_label, tint, Canvas, CapStyle, KeyRegion,
    KeyText, Rect,
};

/// Stable id shared with `bbkemu_core::model`.
pub(super) const MODEL_ID: &str = "7980";

// ---------------------------------------------------------------------------
// Palette (sampled from the reference photograph)
// ---------------------------------------------------------------------------

const LID_TOP: u32 = 0xE9E8EA;
const LID_BOTTOM: u32 = 0xD2D1D7;
const LID_EDGE: u32 = 0x9A99A0;

const BEZEL_TOP: u32 = 0x3C423E;
const BEZEL_BOTTOM: u32 = 0x191C1A;
const BEZEL_EDGE: u32 = 0x080A09;

const GLASS_TOP: u32 = 0x6B7C70;
const GLASS_BOTTOM: u32 = 0x5C6D62;

const SPEAKER_FACE: u32 = 0xC6C3BF;
const SPEAKER_EDGE: u32 = 0x8E8B87;
const SPEAKER_SLOT: u32 = 0x777470;

const HINGE_TOP: u32 = 0xA9CDE7;
const HINGE_BOTTOM: u32 = 0x4B6E8C;
const HINGE_CAP_TOP: u32 = 0xEDEFF2;
const HINGE_CAP_BOTTOM: u32 = 0x9EA1A8;

const DECK_TOP: u32 = 0xA8C9E4;
const DECK_BOTTOM: u32 = 0x6796C3;
const DECK_EDGE: u32 = 0x3B5F84;

const PANEL_TOP: u32 = 0xE6E6EA;
const PANEL_BOTTOM: u32 = 0xC4C4CA;
const PANEL_EDGE: u32 = 0x8F9098;

const WHITE_KEY_TOP: u32 = 0xF6F5F4;
const WHITE_KEY_BOTTOM: u32 = 0xCFCDCE;
const WHITE_KEY_EDGE: u32 = 0x8A888A;

const BLACK_KEY_TOP: u32 = 0x444444;
const BLACK_KEY_BOTTOM: u32 = 0x0C0C0C;
const BLACK_KEY_EDGE: u32 = 0x000000;

const PILL_TOP: u32 = 0xF0F0F2;
const PILL_BOTTOM: u32 = 0xC2C3C9;
const PILL_EDGE: u32 = 0x7C7E86;

const BUTTON_TOP: u32 = 0xE8E8EC;
const BUTTON_BOTTOM: u32 = 0xA7A9B0;
const BUTTON_EDGE: u32 = 0x5E6068;

const RED: u32 = 0xC81E1E;
const INK: u32 = 0x1A1A1A;
const WHITE: u32 = 0xFFFFFF;

const WHITE_KEY: CapStyle = CapStyle {
    top: WHITE_KEY_TOP,
    bottom: WHITE_KEY_BOTTOM,
    edge: WHITE_KEY_EDGE,
};
const BLACK_KEY: CapStyle = CapStyle {
    top: BLACK_KEY_TOP,
    bottom: BLACK_KEY_BOTTOM,
    edge: BLACK_KEY_EDGE,
};
const PILL: CapStyle = CapStyle {
    top: PILL_TOP,
    bottom: PILL_BOTTOM,
    edge: PILL_EDGE,
};
const BUTTON: CapStyle = CapStyle {
    top: BUTTON_TOP,
    bottom: BUTTON_BOTTOM,
    edge: BUTTON_EDGE,
};

// Text sizes calibrated against the ink heights on the photograph.
const SZ_NUM: u8 = 36;
const SZ_LETTER_7980: u8 = 34;
const SZ_LEGEND: u8 = 20;
const SZ_FLAT: u8 = 24;
const SZ_SIDE: u8 = 26;
const SZ_LOGO: u8 = 52;
const SZ_BUTTON: u8 = 32;

const BODY: Rect = Rect {
    x: 10,
    y: 10,
    width: 2218,
    height: 2663,
};

const BEZEL_RECT: Rect = Rect {
    x: 292,
    y: 188,
    width: 1654,
    height: 882,
};

// ---------------------------------------------------------------------------
// Shell
// ---------------------------------------------------------------------------

/// Draw the whole 7980 device. Returns the clickable key regions.
pub(super) fn draw(canvas: &mut Canvas, screen: Rect) -> Vec<KeyRegion> {
    draw_body(canvas);
    draw_lid(canvas, screen);
    draw_logo(canvas);
    draw_hinge(canvas);
    draw_deck(canvas);
    draw_panel(canvas);
    draw_keyboard(canvas)
}

fn draw_body(canvas: &mut Canvas) {
    canvas.rounded_vgrad(BODY, 56, LID_TOP, LID_BOTTOM);
    canvas.rounded_ring(BODY, 56, 4, LID_EDGE);
    // Moulded latch clip straddling the top edge.
    let latch = Rect {
        x: 1020,
        y: 12,
        width: 200,
        height: 44,
    };
    canvas.rounded(latch, 20, 0xD8D8DC);
    canvas.rounded_ring(latch, 20, 2, 0x8A8A90);
    canvas.rounded(
        Rect {
            x: latch.x + 34,
            y: latch.y + 10,
            width: latch.width - 68,
            height: latch.height - 20,
        },
        8,
        0xF4F4F6,
    );
}

fn draw_lid(canvas: &mut Canvas, screen: Rect) {
    canvas.rounded_ring(
        Rect {
            x: BODY.x + 8,
            y: BODY.y + 8,
            width: BODY.width - 16,
            height: 1240,
        },
        48,
        2,
        tint(LID_TOP, 50),
    );
    canvas.rounded_vgrad(BEZEL_RECT, 22, BEZEL_TOP, BEZEL_BOTTOM);
    canvas.rounded_ring(BEZEL_RECT, 22, 5, BEZEL_EDGE);
    let frame = Rect {
        x: screen.x - 12,
        y: screen.y - 12,
        width: screen.width + 24,
        height: screen.height + 24,
    };
    canvas.rounded(frame, 6, 0x111412);
    canvas.rounded_vgrad(screen, 4, GLASS_TOP, GLASS_BOTTOM);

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

    draw_speaker_column(canvas, 130, 160, 139, 900);
    draw_speaker_column(canvas, 1967, 160, 136, 900);
}

/// A vertical speaker grille of horizontal slats.
fn draw_speaker_column(canvas: &mut Canvas, x: usize, y: usize, width: usize, height: usize) {
    let area = Rect {
        x,
        y,
        width,
        height,
    };
    canvas.rounded(area, 12, SPEAKER_FACE);
    canvas.rounded_ring(area, 12, 3, SPEAKER_EDGE);
    let rows = 26;
    for row in 0..rows {
        let slot_y = y + 14 + row * (height - 28) / (rows - 1);
        canvas.fill(
            Rect {
                x: x + 12,
                y: slot_y,
                width: width - 24,
                height: 10,
            },
            SPEAKER_SLOT,
        );
    }
}

fn draw_logo(canvas: &mut Canvas) {
    canvas.text_centered_sheared("步步高", 1120, 1155, SZ_LOGO, 0x8A8A90, 0.18);
    canvas.text_centered_sheared("步步高", 1118, 1153, SZ_LOGO, 0x3E3E42, 0.18);
}

fn draw_hinge(canvas: &mut Canvas) {
    let barrel = Rect {
        x: 180,
        y: 1252,
        width: 1880,
        height: 124,
    };
    canvas.rounded_vgrad(barrel, 62, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(barrel, 62, 4, 0x33506B);
    for x in [250, 1988] {
        let cap_rect = Rect {
            x: x - 110,
            y: 1244,
            width: 220,
            height: 140,
        };
        canvas.rounded_vgrad(cap_rect, 70, HINGE_CAP_TOP, HINGE_CAP_BOTTOM);
        canvas.rounded_ring(cap_rect, 70, 3, 0x777A82);
    }
    canvas.rounded(
        Rect {
            x: barrel.x + 40,
            y: barrel.y + 14,
            width: barrel.width - 80,
            height: 24,
        },
        12,
        0xC5E0F4,
    );
}

fn draw_deck(canvas: &mut Canvas) {
    canvas.rounded_vgrad(
        Rect {
            x: 62,
            y: 1378,
            width: 2114,
            height: 710,
        },
        24,
        DECK_TOP,
        DECK_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 62,
            y: 1378,
            width: 2114,
            height: 710,
        },
        24,
        4,
        DECK_EDGE,
    );
}

fn draw_panel(canvas: &mut Canvas) {
    canvas.rounded_vgrad(
        Rect {
            x: 62,
            y: 2088,
            width: 2114,
            height: 530,
        },
        24,
        PANEL_TOP,
        PANEL_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 62,
            y: 2088,
            width: 2114,
            height: 530,
        },
        24,
        4,
        PANEL_EDGE,
    );
}

// ---------------------------------------------------------------------------
// Keyboard
// ---------------------------------------------------------------------------

fn draw_keyboard(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();

    // Digit row: white caps with red numerals, and the red-ringed power key.
    const DIGITS: [(BbkKey, u8, &str); 10] = [
        (BbkKey::Key1, 0, "1"),
        (BbkKey::Key2, 1, "2"),
        (BbkKey::Key3, 2, "3"),
        (BbkKey::Key4, 3, "4"),
        (BbkKey::Key5, 4, "5"),
        (BbkKey::Key6, 5, "6"),
        (BbkKey::Key7, 6, "7"),
        (BbkKey::Key8, 7, "8"),
        (BbkKey::Key9, 8, "9"),
        (BbkKey::Key0, 9, "0"),
    ];
    const DIGIT_X: [i32; 10] = [170, 355, 545, 730, 915, 1100, 1290, 1475, 1665, 1855];
    for (index, (key, code, label)) in DIGITS.iter().enumerate() {
        let x = DIGIT_X[index];
        cap(canvas, x, 1565, 152, 80, WHITE_KEY);
        canvas.text_centered(label, x, 1565, SZ_NUM, RED);
        add_key_code(&mut keys, *key, *code, x, 1565, 152, 80);
    }
    cap(canvas, 2065, 1565, 130, 80, WHITE_KEY);
    canvas.ellipse_ring(2065, 1565, 28, 28, 6, RED);
    canvas.line(2065, 1540, 2065, 1568, 5, RED);
    add_key_code(&mut keys, BbkKey::OnOff, 10, 2065, 1565, 130, 80);

    // QWERTY row.
    const Q_ROW: [(BbkKey, u8, &str, &str); 10] = [
        (BbkKey::Q, 11, "Q", "Ac"),
        (BbkKey::W, 12, "W", "c"),
        (BbkKey::E, 13, "E", "+/-"),
        (BbkKey::R, 14, "R", "%"),
        (BbkKey::T, 15, "T", "·"),
        (BbkKey::Y, 16, "Y", "+"),
        (BbkKey::U, 17, "U", "−"),
        (BbkKey::I, 18, "I", "×"),
        (BbkKey::O, 19, "O", "÷"),
        (BbkKey::P, 20, "P", "="),
    ];
    const Q_X: [i32; 10] = [170, 360, 545, 735, 920, 1110, 1300, 1485, 1675, 1860];
    for (index, (key, code, glyph, suffix)) in Q_ROW.iter().enumerate() {
        let x = Q_X[index];
        letter_cap(
            canvas,
            x,
            1700,
            152,
            116,
            SZ_LETTER_7980,
            BLACK_KEY,
            WHITE,
            KeyText {
                glyph,
                suffix,
                superscript: "",
            },
        );
        add_key_code(&mut keys, *key, *code, x, 1700, 152, 116);
    }
    side_key(canvas, &mut keys, BbkKey::Dlg, 33, "字体", 2050, 1700);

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
        superscript_label(canvas, base, sup, 20, 14, INK, Q_X[index] + 12, 1788);
    }

    // Home row.
    const A_ROW: [(BbkKey, u8, &str, &str, &str); 9] = [
        (BbkKey::A, 23, "A", "sin", ""),
        (BbkKey::S, 24, "S", "cos", ""),
        (BbkKey::D, 25, "D", "tan", ""),
        (BbkKey::F, 26, "F", "1/x", ""),
        (BbkKey::G, 27, "G", "log", ""),
        (BbkKey::H, 28, "H", "ln", ""),
        (BbkKey::J, 29, "J", "x", "y"),
        (BbkKey::K, 30, "K", "√", ""),
        (BbkKey::L, 31, "L", "π", ""),
    ];
    const A_X: [i32; 9] = [270, 456, 642, 828, 1014, 1200, 1386, 1572, 1758];
    for (index, (key, code, glyph, suffix, superscript)) in A_ROW.iter().enumerate() {
        let x = A_X[index];
        letter_cap(
            canvas,
            x,
            1825,
            152,
            116,
            SZ_LETTER_7980,
            BLACK_KEY,
            WHITE,
            KeyText {
                glyph,
                suffix,
                superscript,
            },
        );
        add_key_code(&mut keys, *key, *code, x, 1825, 152, 116);
    }
    side_key(canvas, &mut keys, BbkKey::Help, 55, "帮助", 1976, 1825);

    // Bottom letter row.
    const Z_ROW: [(BbkKey, u8, &str, &str); 8] = [
        (BbkKey::EcSw, 21, "Shift", ""),
        (BbkKey::Z, 35, "Z", "("),
        (BbkKey::X, 36, "X", ""),
        (BbkKey::C, 37, "C", ""),
        (BbkKey::V, 38, "V", "M+"),
        (BbkKey::B, 39, "B", "M−"),
        (BbkKey::N, 40, "N", "MC"),
        (BbkKey::M, 41, "M", "MR"),
    ];
    const Z_X: [i32; 8] = [184, 405, 599, 781, 973, 1166, 1355, 1547];
    for (index, (key, code, glyph, suffix)) in Z_ROW.iter().enumerate() {
        let x = Z_X[index];
        if index == 0 {
            cap(canvas, x, 1950, 152, 116, BLACK_KEY);
            canvas.text_centered(glyph, x, 1950, SZ_LEGEND, WHITE);
        } else {
            letter_cap(
                canvas,
                x,
                1950,
                152,
                116,
                SZ_LETTER_7980,
                BLACK_KEY,
                WHITE,
                KeyText {
                    glyph,
                    suffix,
                    superscript: "",
                },
            );
        }
        add_key_code(&mut keys, *key, *code, x, 1950, 152, 116);
    }
    // 空格/Exp, Caps and 美音 at the right end of the row.
    cap(canvas, 1735, 1950, 152, 116, BLACK_KEY);
    canvas.text_centered("空", 1716, 1932, SZ_LEGEND, WHITE);
    canvas.text_centered("格", 1716, 1968, SZ_LEGEND, WHITE);
    canvas.text_centered("Exp", 1762, 1950, SZ_LEGEND, WHITE);
    add_key_code(&mut keys, BbkKey::Space, 34, 1735, 1950, 152, 116);
    side_key(canvas, &mut keys, BbkKey::Ce, 32, "Caps", 1905, 1950);
    side_key(canvas, &mut keys, BbkKey::Spk, 22, "美音", 2071, 1950);

    // Flat capsule row: 目录, 删除, F1–F5, 输入法, 中英切.
    const FLAT: [(BbkKey, u8, &str, i32, bool); 9] = [
        (BbkKey::HomeMenu, 52, "目录", 350, false),
        (BbkKey::Del, 56, "删除", 575, false),
        (BbkKey::Dlg, 44, "F1", 790, true),
        (BbkKey::Dlg, 45, "F2", 975, true),
        (BbkKey::Dlg, 46, "F3", 1165, true),
        (BbkKey::Dlg, 47, "F4", 1355, true),
        (BbkKey::Dlg, 48, "F5", 1545, true),
        (BbkKey::Input, 54, "输入法", 1740, false),
        (BbkKey::Zy, 53, "中英切", 1920, false),
    ];
    for (key, code, label, x, red) in FLAT {
        round_cap(canvas, x, 2055, 164, 62, 30, PILL);
        canvas.text_centered(label, x, 2055, SZ_FLAT, if red { RED } else { INK });
        add_key_code(&mut keys, key, code, x, 2055, 164, 62);
    }

    // Reset pinhole, speaker grille and the control panel.
    canvas.text_centered("RESET", 150, 2145, SZ_LEGEND, INK);
    canvas.ellipse(150, 2192, 13, 13, 0x141414);
    for row in 0..5 {
        for column in 0..6 {
            let x = 160 + column * 52 + row * 8;
            let y = 2262 + row * 52;
            canvas.ellipse_rotated(x, y, 13, 22, -0.35, 0x17181A);
        }
    }

    // Esc and Enter.
    canvas.ellipse(790, 2400, 90, 88, BUTTON_EDGE);
    canvas.ellipse_vgrad(790, 2400, 84, 82, BUTTON_TOP, BUTTON_BOTTOM);
    canvas.text_centered("Esc", 790, 2400, SZ_BUTTON, INK);
    add_key_code(&mut keys, BbkKey::Exit, 49, 790, 2400, 180, 176);

    round_cap(canvas, 1120, 2350, 340, 132, 64, BUTTON);
    canvas.text_centered("Enter", 1120, 2350, SZ_BUTTON, INK);
    add_key_code(&mut keys, BbkKey::Enter, 50, 1120, 2350, 340, 132);

    // Arrow cluster and page pair.
    type NavSpec = (BbkKey, u8, i32, i32, (i32, i32));
    const NAV: [NavSpec; 6] = [
        (BbkKey::Up, 51, 1645, 2275, (0, -1)),
        (BbkKey::Left, 57, 1480, 2440, (-1, 0)),
        (BbkKey::Down, 58, 1645, 2445, (0, 1)),
        (BbkKey::Right, 59, 1815, 2440, (1, 0)),
        (BbkKey::PgUp, 42, 1950, 2275, (0, -1)),
        (BbkKey::PgDn, 43, 2060, 2445, (0, 1)),
    ];
    for (key, code, x, y, direction) in NAV {
        cap(canvas, x, y, 132, 132, BUTTON);
        canvas.triangle(x, y, 24, direction, 0x2E3036);
        add_key_code(&mut keys, key, code, x, y, 132, 132);
    }

    // Bottom latch slot.
    canvas.rounded(
        Rect {
            x: 1020,
            y: 2552,
            width: 200,
            height: 56,
        },
        16,
        0x0E0F11,
    );
    canvas.rounded_ring(
        Rect {
            x: 1020,
            y: 2552,
            width: 200,
            height: 56,
        },
        16,
        3,
        0x6C7078,
    );
    keys
}

fn side_key(
    canvas: &mut Canvas,
    keys: &mut Vec<KeyRegion>,
    key: BbkKey,
    code: u8,
    label: &str,
    x: i32,
    y: i32,
) {
    cap(canvas, x, y, 152, 116, BLACK_KEY);
    let color = if label == "美音" { 0xE04444 } else { WHITE };
    canvas.text_centered(label, x, y, SZ_SIDE, color);
    add_key_code(keys, key, code, x, y, 152, 116);
}
