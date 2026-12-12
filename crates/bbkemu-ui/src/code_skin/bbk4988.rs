//! Code-drawn A4988 shell.
//!
//! Coordinates are expressed in the 1295x1214 source space of `res/4988.png`
//! and were measured from it. The A4988 is a sibling of the A4980 with a
//! different body: a silver lid around a grey bezel, a barrel hinge across the
//! full width, glossy black oval keys and a five-way navigation pad.

use bbkemu_core::input::BbkKey;

use super::{
    add_key, cap, letter_cap, shade_color, superscript_label, tint, Canvas, CapStyle, KeyRegion,
    KeyText, Rect, SZ_SUP,
};

/// Stable id shared with `bbkemu_core::model`.
pub(super) const MODEL_ID: &str = "4988";

// ---------------------------------------------------------------------------
// Palette (sampled from the reference photograph)
// ---------------------------------------------------------------------------

const BODY_TOP: u32 = 0x00EB_EBEE;
const BODY_BOTTOM: u32 = 0x00C6_C6CA;
const BODY_EDGE: u32 = 0x0079_797F;
const BODY_HILITE: u32 = 0x00FA_FAFC;

const COVER_TOP: u32 = 0x00F3_F3F5;
const COVER_BOTTOM: u32 = 0x00D8_D8DC;

const BEZEL: u32 = 0x0066_6A72;
const BEZEL_DARK: u32 = 0x003E_4249;
const BEZEL_LIGHT: u32 = 0x009A_9EA6;

const GLASS_TOP: u32 = 0x007B_8D7F;
const GLASS_BOTTOM: u32 = 0x006D_7F73;

const KEY_TOP: u32 = 0x003C_3C40;
const KEY_BOTTOM: u32 = 0x000C_0C0E;
const KEY_EDGE: u32 = 0x0000_0000;

const SILVER_TOP: u32 = 0x00F4_F4F6;
const SILVER_BOTTOM: u32 = 0x00C2_C2C6;
const SILVER_EDGE: u32 = 0x0056_565C;

const RED: u32 = 0x00C4_1A24;
const INK: u32 = 0x0012_1212;
const WHITE: u32 = 0x00FF_FFFF;
const LABEL: u32 = 0x0020_2020;

// Text sizes, calibrated against the ink heights measured on the photograph.
const SZ_FIELD: u8 = 22;
const SZ_NUMERAL: u8 = 32;
const SZ_LETTER_4988: u8 = 38;
const SZ_SECONDARY: u8 = 18;
const SZ_FLAT: u8 = 24;
const SZ_NAV: u8 = 24;
const SZ_RESET: u8 = 24;
const SZ_EXIT: u8 = 26;
const SZ_ENTER: u8 = 32;
const SZ_LOGO: u8 = 52;

const BLACK: CapStyle = CapStyle {
    top: KEY_TOP,
    bottom: KEY_BOTTOM,
    edge: KEY_EDGE,
};

const SILVER_KEY: CapStyle = CapStyle {
    top: SILVER_TOP,
    bottom: SILVER_BOTTOM,
    edge: SILVER_EDGE,
};

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

const BODY: Rect = Rect {
    x: 51,
    y: 16,
    width: 1193,
    height: 1188,
};

const LATCH: Rect = Rect {
    x: 586,
    y: 14,
    width: 124,
    height: 42,
};

const BEZEL_RECT: Rect = Rect {
    x: 148,
    y: 58,
    width: 996,
    height: 417,
};

/// Field keys above the letter rows: printed digit, then the dictionary field.
const FIELDS: [(&str, &str, BbkKey); 10] = [
    ("1", "释义", BbkKey::Key1),
    ("2", "例句", BbkKey::Key2),
    ("4", "例证", BbkKey::Key3),
    ("4", "习语", BbkKey::Key4),
    ("6", "同反", BbkKey::Key5),
    ("6", "用法", BbkKey::Key6),
    ("7", "语型", BbkKey::Key7),
    ("8", "反查", BbkKey::Key8),
    ("9", "复数", BbkKey::Key9),
    ("0", "发音", BbkKey::Key0),
];
const FIELD_X: [i32; 10] = [244, 350, 452, 555, 657, 757, 858, 958, 1061, 1156];
const FIELD_Y: i32 = 690;
const FIELD_SIZE: (i32, i32) = (85, 36);

/// The power key sits alone at the left end of the field row.
const POWER: (i32, i32) = (144, 690);
const POWER_RADIUS: i32 = 30;

/// Hinge barrel between the lid and the keyboard deck.
const HINGE_X: usize = 112;
const HINGE_Y: usize = 537;
const HINGE_WIDTH: usize = 1071;
const HINGE_HEIGHT: usize = 75;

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
const Q_X: [i32; 10] = [137, 251, 365, 478, 592, 706, 817, 931, 1046, 1159];
const Q_Y: i32 = 757;
/// Cap sizes read off res/4988.png. The QWERTY caps are the narrowest of the
/// three letter rows, and that width is what leaves the gap the maths legends
/// are printed in: 77 wide on a 113.5 pitch gives a 36 px gap, just enough for
/// "sin⁻¹" (38 px including the superscript). Widening the caps swallows them.
const Q_SIZE: (i32, i32) = (77, 54);

/// Baseline of the maths legends. They are printed on the deck in the gap
/// between two cap rows, and the photograph puts them at the foot of it: the
/// digits sit six pixels above the home-row caps, i.e. as close to the key
/// they belong to as the plate allows, not mid-way between the rows.
const MATH_BASELINE: i32 = A_Y - A_SIZE.1 / 2 - 6;

/// Secondary functions printed between the QWERTY and home rows.
const MATH: [(&str, &str); 9] = [
    ("sin", "-1"),
    ("cos", "-1"),
    ("hyp", ""),
    ("10", "x"),
    ("x", "y"),
    ("x", "2"),
    ("x", "-1"),
    ("x", "2"),
    ("n", "x"),
];

const A_ROW: [(BbkKey, &str, &str); 9] = [
    (BbkKey::A, "A", "sin"),
    (BbkKey::S, "S", "cos"),
    (BbkKey::D, "D", "tan"),
    (BbkKey::F, "F", "1/x"),
    (BbkKey::G, "G", "log"),
    (BbkKey::H, "H", "ln"),
    (BbkKey::J, "J", "x"),
    (BbkKey::K, "K", "√"),
    (BbkKey::L, "L", "π"),
];
const A_X: [i32; 9] = [194, 311, 423, 538, 651, 764, 878, 993, 1107];
const A_Y: i32 = 820;
const A_SIZE: (i32, i32) = (86, 56);

const Z_ROW: [(BbkKey, &str, &str); 10] = [
    (BbkKey::Z, "Z", "("),
    (BbkKey::X, "X", ")"),
    (BbkKey::C, "C", ""),
    (BbkKey::V, "V", "M+"),
    (BbkKey::B, "B", "M−"),
    (BbkKey::N, "N", "Mc"),
    (BbkKey::M, "M", "MR"),
    (BbkKey::Space, "空格", "Exp"),
    (BbkKey::Input, "输入法", ""),
    (BbkKey::Zy, "中英符", ""),
];
const Z_X: [i32; 10] = [140, 254, 366, 479, 593, 706, 820, 937, 1049, 1160];
const Z_Y: i32 = 886;
const Z_SIZE: (i32, i32) = (88, 61);

/// The flat row under the letters: 目录, 双解, 朗汉 and Shift.
const FLAT: [(BbkKey, &str, i32); 4] = [
    (BbkKey::HomeMenu, "目录", 425),
    (BbkKey::EcSj, "双解", 572),
    (BbkKey::EcSw, "朗汉", 720),
    (BbkKey::Del, "Shift", 870),
];
const FLAT_Y: i32 = 968;
const FLAT_SIZE: (i32, i32) = (126, 29);

const SPEAKER: Rect = Rect {
    x: 126,
    y: 985,
    width: 152,
    height: 136,
};

// ---------------------------------------------------------------------------
// Shell
// ---------------------------------------------------------------------------

/// Draw the whole A4988 device. Returns the clickable key regions.
pub(super) fn draw(canvas: &mut Canvas, screen: Rect) -> Vec<KeyRegion> {
    draw_body(canvas);
    draw_lid(canvas);
    draw_display(canvas, screen);
    draw_logo(canvas);
    draw_hinge(canvas);
    draw_deck(canvas);

    let mut keys = Vec::new();
    draw_field_row(canvas, &mut keys);
    // The secondary legends are printed on the deck, so they go down before
    // the caps that overlap them.
    draw_math_labels(canvas);
    draw_qwerty_row(canvas, &mut keys);
    draw_home_row(canvas, &mut keys);
    draw_bottom_row(canvas, &mut keys);
    draw_flat_row(canvas, &mut keys);
    draw_speaker(canvas);
    draw_exit_and_enter(canvas, &mut keys);
    draw_navigation(canvas, &mut keys);
    draw_bottom_latch(canvas);
    keys
}

fn draw_body(canvas: &mut Canvas) {
    canvas.rounded_vgrad(BODY, 30, BODY_TOP, BODY_BOTTOM);
    canvas.rounded_ring(BODY, 30, 3, BODY_EDGE);
    canvas.rounded_ring(
        Rect {
            x: BODY.x + 4,
            y: BODY.y + 4,
            width: BODY.width - 8,
            height: BODY.height - 8,
        },
        26,
        2,
        BODY_HILITE,
    );
}

/// Lid around the screen, the moulded latch on the top edge and the seam that
/// separates the two halves of the body.
fn draw_lid(canvas: &mut Canvas) {
    canvas.rounded_vgrad(
        Rect {
            x: 62,
            y: 26,
            width: 1170,
            height: 570,
        },
        24,
        COVER_TOP,
        COVER_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 62,
            y: 26,
            width: 1170,
            height: 570,
        },
        24,
        2,
        tint(BODY_BOTTOM, 60),
    );

    // Latch clip straddling the top edge.
    canvas.rounded(LATCH, 8, 0x00B0_B0B6);
    canvas.rounded(
        Rect {
            x: LATCH.x,
            y: LATCH.y - 4,
            ..LATCH
        },
        7,
        0x00C8_C8CC,
    );
    canvas.rounded(
        Rect {
            x: LATCH.x + 12,
            y: LATCH.y + 4,
            width: LATCH.width - 24,
            height: LATCH.height - 16,
        },
        4,
        0x00FA_FAFC,
    );
}

fn draw_display(canvas: &mut Canvas, screen: Rect) {
    canvas.rounded_vgrad(BEZEL_RECT, 16, tint(BEZEL, 25), shade_color(BEZEL, 20));
    canvas.rounded_ring(BEZEL_RECT, 16, 3, BEZEL_DARK);
    canvas.rounded_ring(
        Rect {
            x: BEZEL_RECT.x + 5,
            y: BEZEL_RECT.y + 5,
            width: BEZEL_RECT.width - 10,
            height: BEZEL_RECT.height - 10,
        },
        12,
        1,
        BEZEL_LIGHT,
    );

    // Recessed frame around the glass.
    let frame = Rect {
        x: screen.x - 11,
        y: screen.y - 11,
        width: screen.width + 22,
        height: screen.height + 22,
    };
    canvas.rounded(frame, 5, 0x0013_1614);
    canvas.rounded_vgrad(screen, 3, GLASS_TOP, GLASS_BOTTOM);

    // Faint diagonal sheen across the glass.
    for y in screen.y..screen.y + screen.height {
        let t = (y - screen.y) as f32 / screen.height as f32;
        for x in screen.x..screen.x + screen.width {
            let u = (x - screen.x) as f32 / screen.width as f32;
            let sheen = (1.0 - (u * 0.75 + t * 0.25)) * 9.0;
            if sheen > 1.0 {
                let color = tint(GLASS_TOP, sheen as u32);
                canvas.blend(x as i32, y as i32, color, (sheen * 1.5) as u32);
            }
        }
    }
    for inset in 0..5 {
        let alpha = 30 - inset * 5;
        canvas.rounded_ring(
            Rect {
                x: screen.x + inset,
                y: screen.y + inset,
                width: screen.width.saturating_sub(inset * 2),
                height: screen.height.saturating_sub(inset * 2),
            },
            3,
            1,
            mix_local(GLASS_BOTTOM, 0x000000, alpha as u32),
        );
    }

    // Numerals 1..0 printed on the bezel under the glass.
    const NUMERAL_X: [i32; 10] = [363, 423, 488, 552, 616, 679, 745, 806, 870, 935];
    for (index, center) in NUMERAL_X.iter().enumerate() {
        let label = ((index + 1) % 10).to_string();
        canvas.text_centered(&label, *center, 444, SZ_NUMERAL, 0x00F2_F4F6);
    }
}

fn mix_local(color: u32, other: u32, alpha: u32) -> u32 {
    super::mix(color, other, 255 - alpha, alpha)
}

/// The "步步高" wordmark: white italic letters with a printed black contour,
/// centred on the silver lid just under the glass.
fn draw_logo(canvas: &mut Canvas) {
    let text = "步步高";
    let (cx, cy) = (650, 504);
    // Outline first: the same wordmark stamped in every direction.
    for (dx, dy) in [
        (-2, 0),
        (2, 0),
        (0, -2),
        (0, 2),
        (-2, -2),
        (2, 2),
        (-2, 2),
        (2, -2),
    ] {
        canvas.text_centered_sheared(text, cx + dx, cy + dy, SZ_LOGO, LOGO_EDGE, 0.18);
    }
    canvas.text_centered_sheared(text, cx, cy, SZ_LOGO, LOGO_FACE, 0.18);
}

/// The wordmark is printed in two inks: a white face inside a black contour.
const LOGO_FACE: u32 = 0x00EE_EEEF;
const LOGO_EDGE: u32 = 0x0011_1112;

fn draw_hinge(canvas: &mut Canvas) {
    // Barrel between the two halves of the body, rounded at both ends.
    let barrel = Rect {
        x: HINGE_X,
        y: HINGE_Y,
        width: HINGE_WIDTH,
        height: HINGE_HEIGHT,
    };
    canvas.rounded_vgrad(barrel, HINGE_HEIGHT / 2, 0x00F4_F4F6, 0x00A4_A4AA);
    canvas.rounded_ring(barrel, HINGE_HEIGHT / 2, 2, 0x0080_8086);
    canvas.rounded(
        Rect {
            x: barrel.x + 14,
            y: barrel.y + 8,
            width: barrel.width - 28,
            height: 18,
        },
        9,
        0x00FB_FBFC,
    );
    // Seam rings near the ends, like the moulded collars of the real hinge.
    for x in [228, 1067] {
        canvas.line(
            x,
            HINGE_Y as i32 + 4,
            x,
            (HINGE_Y + HINGE_HEIGHT - 4) as i32,
            2,
            0x0092_9298,
        );
    }
    // Shadow under the barrel where it meets the keyboard deck.
    canvas.rounded(
        Rect {
            x: 108,
            y: HINGE_Y + HINGE_HEIGHT - 4,
            width: 1080,
            height: 14,
        },
        7,
        0x009A_9AA0,
    );
}

fn draw_deck(canvas: &mut Canvas) {
    canvas.rounded_vgrad(
        Rect {
            x: 56,
            y: 648,
            width: 1183,
            height: 542,
        },
        22,
        0x00EC_ECEE,
        0x00CF_CFD3,
    );
    canvas.rounded_ring(
        Rect {
            x: 56,
            y: 648,
            width: 1183,
            height: 542,
        },
        22,
        2,
        tint(BODY_BOTTOM, 50),
    );
    canvas.line(70, 660, 1225, 660, 1, 0x00FA_FAFB);
}

// ---------------------------------------------------------------------------
// Keys
// ---------------------------------------------------------------------------

fn draw_field_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    draw_power(canvas, keys);
    for (index, (digit, label, key)) in FIELDS.iter().enumerate() {
        let x = FIELD_X[index];
        let (width, height) = FIELD_SIZE;
        cap(canvas, x, FIELD_Y, width, height, SILVER_KEY);
        // Red digit in a rounded badge, then the field name.
        let badge = Canvas::text_width(digit, SZ_FIELD);
        let name = Canvas::text_width(label, SZ_FIELD);
        let left = x - (badge + name + 3) / 2;
        canvas.text_centered(digit, left + badge / 2, FIELD_Y - 1, SZ_FIELD, RED);
        canvas.text(label, left + badge + 3, FIELD_Y + 8, SZ_FIELD, INK);
        add_key(keys, *key, x, FIELD_Y, width, height);
    }
}

/// Round power button: silver face, red power symbol drawn from an arc and a
/// bar because the glyph set has no U+23FB.
fn draw_power(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (x, y) = POWER;
    let r = POWER_RADIUS;
    canvas.ellipse_alpha(x + 1, y + 4, r + 2, r + 2, 0x000000, 60);
    canvas.ellipse(x, y, r, r, 0x0072_7278);
    canvas.ellipse(x, y, r - 2, r - 2, 0x00D8_D8DC);
    canvas.ellipse_vgrad(x, y, r - 5, r - 5, 0x00FF_FFFF, 0x00C6_C6CA);
    canvas.ellipse_alpha(x, y - 8, 10, 5, WHITE, 150);

    let ring = 9;
    canvas.ellipse_ring(x, y + 2, ring, ring, 3, RED);
    // Open the ring at the top, then draw the stem through the gap.
    canvas.ellipse(x, y - ring + 2, 4, 5, 0x00F2_F2F4);
    canvas.fill(
        Rect {
            x: (x - 1) as usize,
            y: (y - ring - 1) as usize,
            width: 3,
            height: 12,
        },
        RED,
    );
    add_key(keys, BbkKey::OnOff, x, y, r * 2, r * 2);
}

fn draw_qwerty_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = Q_SIZE;
    for (index, (key, letter, suffix)) in Q_ROW.iter().enumerate() {
        let x = Q_X[index];
        letter_cap(
            canvas,
            x,
            Q_Y,
            width,
            height,
            SZ_LETTER_4988,
            BLACK,
            WHITE,
            KeyText {
                glyph: letter,
                suffix,
                superscript: "",
            },
        );
        add_key(keys, *key, x, Q_Y, width, height);
    }
}

fn draw_math_labels(canvas: &mut Canvas) {
    // Each legend is printed on the deck in the gap between two caps, so it
    // must clear the cap outline horizontally: the caps are only `Q_SIZE` wide
    // for that reason. Vertically it hugs the home row, the key it names.
    for (index, (base, sup)) in MATH.iter().enumerate() {
        let center = (Q_X[index] + Q_X[index + 1]) / 2;
        superscript_label(
            canvas,
            base,
            sup,
            SZ_SECONDARY,
            SZ_SUP,
            LABEL,
            center,
            MATH_BASELINE,
        );
    }
}

fn draw_home_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = A_SIZE;
    for (index, (key, letter, suffix)) in A_ROW.iter().enumerate() {
        let x = A_X[index];
        letter_cap(
            canvas,
            x,
            A_Y,
            width,
            height,
            SZ_LETTER_4988,
            BLACK,
            WHITE,
            KeyText {
                glyph: letter,
                suffix,
                superscript: "",
            },
        );
        add_key(keys, *key, x, A_Y, width, height);
    }
}

fn draw_bottom_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (width, height) = Z_SIZE;
    for (index, (key, letter, suffix)) in Z_ROW.iter().enumerate() {
        let x = Z_X[index];
        if letter
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic())
        {
            letter_cap(
                canvas,
                x,
                Z_Y,
                width,
                height,
                SZ_LETTER_4988,
                BLACK,
                WHITE,
                KeyText {
                    glyph: letter,
                    suffix,
                    superscript: "",
                },
            );
        } else {
            // The command keys of this model are silver mouldings printing
            // their legend in black; "空格" keeps the small Exp marking under
            // it, like the photograph.
            cap(canvas, x, Z_Y, width, height, SILVER_KEY);
            if suffix.is_empty() {
                canvas.text_centered(letter, x, Z_Y - 2, SZ_FIELD, INK);
            } else {
                canvas.text_centered(letter, x, Z_Y - 10, SZ_FIELD, INK);
                canvas.text_centered(suffix, x, Z_Y + 13, SZ_SUP, INK);
            }
        }
        add_key(keys, *key, x, Z_Y, width, height);
    }
}

fn draw_flat_row(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (key, label, x) in FLAT {
        let (width, height) = FLAT_SIZE;
        let rect = Rect::centered(x as usize, FLAT_Y as usize, width as usize, height as usize);
        canvas.text_centered(label, x, FLAT_Y - height / 2 - 12, SZ_FLAT, LABEL);
        canvas.rounded(rect, 6, SILVER_EDGE);
        canvas.rounded_vgrad(
            Rect {
                x: rect.x + 1,
                y: rect.y + 1,
                width: rect.width.saturating_sub(2),
                height: rect.height.saturating_sub(2),
            },
            5,
            SILVER_TOP,
            SILVER_BOTTOM,
        );
        canvas.rounded(
            Rect {
                x: rect.x + 3,
                y: rect.y + 2,
                width: rect.width.saturating_sub(6),
                height: (rect.height / 3).max(2),
            },
            2,
            0x00FB_FBFC,
        );
        add_key(keys, key, x, FLAT_Y, width, height);
    }

    // RESET pinhole and its legend.
    canvas.text_centered("RESET", 1036, 944, SZ_RESET, LABEL);
    canvas.ellipse(1036, 976, 12, 12, 0x00A8_A8AE);
    canvas.ellipse(1036, 976, 9, 9, 0x0024_2426);
}

fn draw_speaker(canvas: &mut Canvas) {
    // Five rows of six tilted dashes.
    for row in 0..5 {
        for column in 0..6 {
            let x = SPEAKER.x as i32 + 10 + column * 26 + row * 2;
            let y = SPEAKER.y as i32 + 12 + row * 27;
            canvas.ellipse_rotated(x, y, 4, 11, 0.55, 0x001A_1A1C);
        }
    }
}

fn draw_exit_and_enter(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    round_button(canvas, 507, 1048, 34, "Exit", SZ_EXIT);
    round_button(canvas, 655, 1067, 53, "Enter", SZ_ENTER);
    add_key(keys, BbkKey::Exit, 507, 1048, 68, 68);
    add_key(keys, BbkKey::Enter, 655, 1067, 106, 106);
}

/// Domed round key with a printed legend.
fn round_button(canvas: &mut Canvas, x: i32, y: i32, r: i32, label: &str, size: u8) {
    canvas.ellipse_alpha(x + 1, y + 5, r + 2, r + 2, 0x000000, 55);
    canvas.ellipse(x, y, r, r, 0x0086_868C);
    canvas.ellipse(x, y, r - 2, r - 2, 0x00DE_DEE2);
    canvas.ellipse_vgrad(x, y, r - 5, r - 5, 0x00FB_FBFC, 0x00C8_C8CC);
    canvas.ellipse_alpha(x, y - r / 2, (r * 2) / 3, r / 4, WHITE, 120);
    canvas.text_centered(label, x, y, size, 0x005A_5A60);
}

/// Five-way oval pad with a raised confirm button in the middle, plus the tall
/// rocker that pages up and down on the right.
fn draw_navigation(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    let (cx, cy) = (943, 1061);
    let (rx, ry) = (111, 68);

    // Oval pad plate.
    canvas.ellipse_alpha(cx + 2, cy + 6, rx + 2, ry + 2, 0x000000, 45);
    canvas.ellipse(cx, cy, rx, ry, 0x0090_9096);
    canvas.ellipse_vgrad(cx, cy, rx - 2, ry - 2, 0x00E8_E8EA, 0x00C4_C4C8);
    canvas.ellipse_ring(cx, cy, rx - 4, ry - 4, 1, 0x00FA_FAFB);

    // Direction arrows.
    let arrows = [
        (BbkKey::Up, (0, -1), (cx, cy - 48)),
        (BbkKey::Down, (0, 1), (cx, cy + 48)),
        (BbkKey::Left, (-1, 0), (cx - 66, cy)),
        (BbkKey::Right, (1, 0), (cx + 66, cy)),
    ];
    for (key, direction, (x, y)) in arrows {
        canvas.triangle(x, y, 16, direction, 0x0018_181A);
        add_key(keys, key, x, y, 44, 44);
    }

    // Centre button: confirm on this model.
    canvas.ellipse(cx, cy + 1, 33, 33, 0x0088_888E);
    canvas.ellipse_vgrad(cx, cy, 31, 31, 0x00F6_F6F8, 0x00B8_B8BC);
    canvas.ellipse_alpha(cx, cy - 11, 19, 7, WHITE, 130);
    add_key(keys, BbkKey::Enter, cx, cy, 58, 58);

    // Legends around the pad.
    canvas.text_centered("修改", cx, 986, SZ_NAV, LABEL);
    canvas.text_centered("查找", cx, 1152, SZ_NAV, LABEL);
    canvas.text_vertical_centered("退出", cx - 131, cy, SZ_NAV, LABEL);
    canvas.text_vertical_centered("插入", cx + 133, cy, SZ_NAV, LABEL);

    // One tall rocker key with a page-up arrow above a page-down arrow.
    let rocker_x = 1142;
    canvas.ellipse_alpha(rocker_x + 2, cy + 8, 37, 79, 0x000000, 45);
    canvas.ellipse(rocker_x, cy, 35, 77, 0x0090_9096);
    canvas.ellipse_vgrad(rocker_x, cy, 33, 75, 0x00F4_F4F6, 0x00C0_C0C4);
    canvas.line(rocker_x - 30, cy, rocker_x + 30, cy, 1, 0x009C_9CA2);
    for (key, offset, direction) in [(BbkKey::PgUp, -34, (0, -1)), (BbkKey::PgDn, 34, (0, 1))] {
        canvas.triangle(rocker_x, cy + offset, 15, direction, 0x0018_181A);
        add_key(keys, key, rocker_x, cy + offset, 62, 68);
    }
}

fn draw_bottom_latch(canvas: &mut Canvas) {
    canvas.rounded(
        Rect {
            x: 590,
            y: 1144,
            width: 91,
            height: 25,
        },
        8,
        0x0014_1416,
    );
    canvas.rounded(
        Rect {
            x: 590,
            y: 1140,
            width: 91,
            height: 8,
        },
        4,
        0x00D0_D0D4,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The maths legends sit on the deck in the gaps between the QWERTY caps.
    /// The caps were 88 px wide on this pitch at first, which left a 25 px gap
    /// and cut the ends off every legend; the reference photo has them 77 px
    /// wide with a 36 px gap, and this is what stops that from coming back.
    ///
    /// `cos⁻¹` is 41 px and so overhangs its gap by a few pixels, exactly as it
    /// does in the photograph: the overhang lands on the rounded shoulder of the
    /// caps, not on their face.
    #[test]
    fn maths_legends_fit_between_the_qwerty_caps() {
        for (index, (base, sup)) in MATH.iter().enumerate() {
            let gap = Q_X[index + 1] - Q_X[index] - Q_SIZE.0;
            let width = Canvas::text_width(base, SZ_SECONDARY) + Canvas::text_width(sup, SZ_SUP);
            assert!(
                width <= gap + 6,
                "{base}{sup} is {width} px wide but the gap between caps is only {gap} px"
            );
        }
    }

    /// No cap may reach its neighbour: every row has to keep a visible gap, as
    /// the reference photo does, or the caps fuse into one black band.
    #[test]
    fn every_letter_row_keeps_a_gap_between_caps() {
        let rows: [(&[i32], (i32, i32)); 3] = [(&Q_X, Q_SIZE), (&A_X, A_SIZE), (&Z_X, Z_SIZE)];
        for (row, (width, _)) in rows {
            for pair in row.windows(2) {
                let gap = pair[1] - pair[0] - width;
                assert!(
                    gap >= 16,
                    "caps of {width} px on a {} px pitch leave only {gap} px",
                    pair[1] - pair[0]
                );
            }
        }
    }

    /// The legends hug the home row: the photograph leaves six pixels of deck
    /// between the digits and the top of the caps below them, and no more. Any
    /// higher and they read as decorations of the QWERTY row above instead of
    /// the function of the key underneath.
    #[test]
    fn maths_legends_hug_the_home_row() {
        let home_top = A_Y - A_SIZE.1 / 2;
        let gap = home_top - MATH_BASELINE;
        assert!(
            (4..=8).contains(&gap),
            "legend baseline {MATH_BASELINE} leaves {gap} px of deck above the home row at {home_top}"
        );
        let q_bottom = Q_Y + Q_SIZE.1 / 2;
        assert!(
            MATH_BASELINE > q_bottom,
            "legend baseline {MATH_BASELINE} is not below the QWERTY caps at {q_bottom}"
        );
    }
}
