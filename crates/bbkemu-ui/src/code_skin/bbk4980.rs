//! Code-drawn A4980 shell.
//!
//! Coordinates are expressed in the 1297x1212 source space of
//! `res/4980.png` and were measured from it, so the drawing reproduces the
//! real key layout, silk-screen labels and body mouldings.

use bbkemu_core::input::BbkKey;

use super::{
    add_key, cap, letter_cap, mix, shade_color, superscript_label, tint, Canvas, CapStyle,
    KeyRegion, KeyText, Rect, SZ_LETTER, SZ_MATH, SZ_SUB, SZ_SUP,
};

// ---------------------------------------------------------------------------
// Palette (sampled from the reference photograph)
// ---------------------------------------------------------------------------

const SHELL_TOP: u32 = 0xF3F5FA;
const SHELL_BOTTOM: u32 = 0xDCE1EA;
const SHELL_EDGE: u32 = 0xB9C0CC;
const DECK_TOP: u32 = 0xEAEDF4;
const DECK_BOTTOM: u32 = 0xE1E5EE;
const BEZEL: u32 = 0xFDFDFE;
const BEZEL_EDGE: u32 = 0xA6ADB9;
const SCREEN_FRAME: u32 = 0x0B0C0B;
const SCREEN_FRAME_BEVEL: u32 = 0x9BA3AC;
const LCD_GREEN_TOP: u32 = 0x6D8273;
const LCD_GREEN_BOTTOM: u32 = 0x63786A;

const KEY_FACE_TOP: u32 = 0xF8F7ED;
const KEY_FACE_BOTTOM: u32 = 0xC7C5AF;
const KEY_EDGE: u32 = 0x1E1E19;
const KEY_RIM: u32 = 0xCBCCC3;

const PURPLE_TOP: u32 = 0x63618A;
const PURPLE_BOTTOM: u32 = 0x3B3958;
const PURPLE_EDGE: u32 = 0x1F1D2E;

const INK: u32 = 0x1A1A1A;
const WHITE: u32 = 0xFFFFFF;
const NAVY: u32 = 0x1B2A6B;
const BRAND_BLUE: u32 = 0x0D49A4;
const BRAND_RED: u32 = 0xB42A3C;

// Text sizes, calibrated against the ink heights measured on the photograph.
const SZ_BRAND: u8 = 52;
const SZ_MODEL: u8 = 38;
const SZ_SIDE: u8 = 24;
const SZ_SCREEN_NUM: u8 = 26;
const SZ_FKEY: u8 = 28;
const SZ_NUM: u8 = 34;
const SZ_TAG: u8 = 22;
const SZ_PURPLE: u8 = 22;
const SZ_RESET: u8 = 24;
const SZ_INSIDE: u8 = 34;
const SZ_EXP: u8 = 30;

// The navigation keys are a lighter, glossier moulding than the command row.
const NAV_TOP: u32 = 0x0080_7EA6;
const NAV_BOTTOM: u32 = 0x0050_4E73;
const NAV_EDGE: u32 = 0x001B_1A2C;

const BEIGE: CapStyle = CapStyle {
    top: KEY_FACE_TOP,
    bottom: KEY_FACE_BOTTOM,
    edge: KEY_EDGE,
    band: None,
    rim: KEY_RIM,
};

const PURPLE: CapStyle = CapStyle {
    top: PURPLE_TOP,
    bottom: PURPLE_BOTTOM,
    edge: PURPLE_EDGE,
    band: None,
    rim: KEY_RIM,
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
    draw_keyboard(canvas)
}

fn draw_shell(canvas: &mut Canvas) {
    // Body slab. No drop shadow: the shell is cropped to its own silhouette and
    // fills the window, so there is no backdrop left for a shadow to fall on.
    canvas.rounded_vgrad(
        Rect {
            x: 60,
            y: 42,
            width: 1178,
            height: 1144,
        },
        46,
        SHELL_TOP,
        SHELL_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 60,
            y: 42,
            width: 1178,
            height: 1144,
        },
        46,
        3,
        0xA7AEBA,
    );
    canvas.rounded_ring(
        Rect {
            x: 64,
            y: 46,
            width: 1170,
            height: 1136,
        },
        42,
        2,
        tint(SHELL_TOP, 120),
    );

    // Upper cover: a very slightly raised panel with a bright inner bevel.
    canvas.rounded(
        Rect {
            x: 78,
            y: 58,
            width: 1142,
            height: 512,
        },
        34,
        mix(SHELL_TOP, WHITE, 200, 55),
    );
    canvas.rounded_ring(
        Rect {
            x: 78,
            y: 58,
            width: 1142,
            height: 512,
        },
        34,
        2,
        tint(SHELL_TOP, 90),
    );

    // Moulded latch on the top edge, centred over the screen.
    canvas.rounded(
        Rect {
            x: 613,
            y: 49,
            width: 82,
            height: 22,
        },
        6,
        0xC3C7D0,
    );
    canvas.rounded(
        Rect {
            x: 613,
            y: 46,
            width: 82,
            height: 22,
        },
        5,
        0x7A8090,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 615,
            y: 48,
            width: 78,
            height: 18,
        },
        4,
        0xFCFDFF,
        0xE4E7EE,
    );
    canvas.fill(
        Rect {
            x: 616,
            y: 64,
            width: 76,
            height: 2,
        },
        0xAFB4BF,
    );

    // Shadow gap in front of the hinge.
    canvas.fill(
        Rect {
            x: 66,
            y: 562,
            width: 1166,
            height: 16,
        },
        mix(SHELL_BOTTOM, 0x5F6570, 90, 165),
    );

    // Hinge barrel with bright top highlight and dark under-edge.
    canvas.rounded_vgrad(
        Rect {
            x: 104,
            y: 578,
            width: 1090,
            height: 72,
        },
        32,
        0xFFFEF6,
        0xBFBCB0,
    );
    canvas.rounded(
        Rect {
            x: 112,
            y: 582,
            width: 1074,
            height: 30,
        },
        15,
        mix(0xFFFFFF, 0xF4F1E4, 150, 105),
    );
    canvas.rounded_ring(
        Rect {
            x: 104,
            y: 578,
            width: 1090,
            height: 72,
        },
        32,
        2,
        mix(0x8E8B82, 0xFFFFFF, 120, 135),
    );
    // Cylinder shading: dark line along the bottom, specular band on top.
    for offset in 0..10 {
        let alpha = 120 - offset * 11;
        canvas.line(
            120,
            636 + offset,
            1178,
            636 + offset,
            1,
            mix(
                0x6B6862,
                0xFFFFFF,
                alpha.max(0) as u32,
                255 - alpha.max(0) as u32,
            ),
        );
    }
    for offset in 0..4 {
        canvas.line(
            120,
            586 + offset,
            1178,
            586 + offset,
            1,
            tint(0xFFFDF2, 200),
        );
    }

    // Hinge end caps.
    for x in [58usize, 1180] {
        canvas.rounded_vgrad(
            Rect {
                x,
                y: 556,
                width: 60,
                height: 100,
            },
            16,
            0xFFFFFF,
            0xD7DCE5,
        );
        canvas.rounded_ring(
            Rect {
                x,
                y: 556,
                width: 60,
                height: 100,
            },
            16,
            2,
            SHELL_EDGE,
        );
    }
    // Seam lines where the caps meet the barrel.
    canvas.line(118, 566, 118, 652, 1, 0xA8AEBA);
    canvas.line(1180, 566, 1180, 652, 1, 0xA8AEBA);

    // Keyboard deck.
    canvas.rounded_vgrad(
        Rect {
            x: 62,
            y: 650,
            width: 1174,
            height: 530,
        },
        40,
        DECK_TOP,
        DECK_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 62,
            y: 650,
            width: 1174,
            height: 530,
        },
        40,
        2,
        tint(SHELL_BOTTOM, 40),
    );

    // Moulded creases at the top corners of the deck.
    canvas.line(1106, 654, 1052, 736, 1, 0xCDD2DB);
    canvas.line(196, 654, 250, 736, 1, 0xCDD2DB);

    // Battery-door latch slot under the keyboard.
    canvas.rounded(
        Rect {
            x: 596,
            y: 1158,
            width: 98,
            height: 16,
        },
        7,
        0x141414,
    );
    canvas.rounded(
        Rect {
            x: 596,
            y: 1154,
            width: 98,
            height: 6,
        },
        3,
        0xC8CDD6,
    );
}

fn draw_display(canvas: &mut Canvas, screen: Rect) {
    // Raised bezel panel around the LCD.
    canvas.rounded(
        Rect {
            x: 148,
            y: 159,
            width: 821,
            height: 387,
        },
        18,
        BEZEL,
    );
    canvas.rounded_ring(
        Rect {
            x: 148,
            y: 159,
            width: 821,
            height: 387,
        },
        18,
        2,
        BEZEL_EDGE,
    );
    canvas.rounded_ring(
        Rect {
            x: 151,
            y: 162,
            width: 815,
            height: 381,
        },
        16,
        2,
        tint(BEZEL, 110),
    );

    // Recessed screen frame.
    canvas.rounded(
        Rect {
            x: 169,
            y: 183,
            width: 708,
            height: 326,
        },
        8,
        SCREEN_FRAME_BEVEL,
    );
    canvas.rounded(
        Rect {
            x: 170,
            y: 184,
            width: 706,
            height: 324,
        },
        7,
        SCREEN_FRAME,
    );

    // Green LCD glass: almost flat with a faint diagonal sheen.
    canvas.rounded_vgrad(screen, 3, LCD_GREEN_TOP, LCD_GREEN_BOTTOM);
    for y in screen.y..screen.y + screen.height {
        let t = (y - screen.y) as f32 / screen.height as f32;
        for x in screen.x..screen.x + screen.width {
            let u = (x - screen.x) as f32 / screen.width as f32;
            let sheen = (1.0 - (u * 0.8 + t * 0.2)) * 10.0;
            if sheen > 1.0 {
                let color = tint(LCD_GREEN_TOP, sheen as u32);
                canvas.blend(x as i32, y as i32, color, (sheen * 1.4) as u32);
            }
        }
    }
    // Soft inner shadow where the glass meets the frame.
    for inset in 0..6 {
        let alpha = 26 - inset * 4;
        canvas.rounded_ring(
            Rect {
                x: screen.x + inset,
                y: screen.y + inset,
                width: screen.width.saturating_sub(inset * 2),
                height: screen.height.saturating_sub(inset * 2),
            },
            3,
            1,
            mix(LCD_GREEN_BOTTOM, 0x000000, 255 - alpha as u32, alpha as u32),
        );
    }

    // Numerals printed on the bezel beneath the glass (1..10).
    let centers = [349, 398, 448, 496, 545, 593, 642, 691, 741, 800];
    for (index, center) in centers.iter().enumerate() {
        canvas.text_centered(&(index + 1).to_string(), *center, 528, SZ_SCREEN_NUM, INK);
    }
}

fn draw_brand(canvas: &mut Canvas) {
    // "步步高" in bold italic blue with the registered mark. The logo is
    // heavier than the plain face, so it is stamped twice with a small offset.
    for (dx, dy) in [(0, 0), (1, 0), (0, 1)] {
        canvas.text_sheared("步步高", 182 + dx, 147 + dy, SZ_BRAND, BRAND_BLUE, 0.20);
    }
    canvas.text("®", 360, 118, 20, BRAND_BLUE);
    // "朗文4980" in bold italic red.
    for (dx, dy) in [(0, 0), (1, 0)] {
        canvas.text_sheared("朗文4980", 400 + dx, 149 + dy, SZ_MODEL, BRAND_RED, 0.16);
    }
}

fn draw_side_labels(canvas: &mut Canvas) {
    // Two-column silk-screen legend to the right of the LCD.
    const ROWS: [(&str, &str); 7] = [
        ("释", "义"),
        ("例", "句"),
        ("例", "证"),
        ("反", "义"),
        ("片", "语"),
        ("用", "法"),
        ("句", "型"),
    ];
    for (index, (left, right)) in ROWS.iter().enumerate() {
        let y = 208 + index as i32 * 40;
        for (dx, dy) in [(0, 0), (1, 0)] {
            canvas.text_centered(left, 908 + dx, y + dy, SZ_SIDE, INK);
            canvas.text_centered(right, 940 + dx, y + dy, SZ_SIDE, INK);
        }
    }
}

fn draw_speaker(canvas: &mut Canvas) {
    // Ten tilted oval perforations in two drifting columns.
    const HOLES: [(i32, i32); 10] = [
        (1048, 151),
        (1070, 186),
        (1007, 198),
        (1082, 226),
        (1009, 236),
        (1088, 269),
        (1015, 277),
        (1088, 309),
        (1014, 317),
        (1084, 346),
    ];
    for (x, y) in HOLES {
        // Bright lip under the hole reads as a punched-through perforation.
        canvas.ellipse_rotated(x, y + 4, 22, 9, 0.19, 0xFDFDFF);
        canvas.ellipse_rotated(x, y + 1, 20, 8, 0.19, 0xC5CAD4);
        canvas.ellipse_rotated(x, y, 19, 6, 0.19, 0x0B0C0E);
        canvas.ellipse_rotated(x, y + 1, 16, 4, 0.19, 0x33373D);
    }
}

fn draw_inside_badge(canvas: &mut Canvas) {
    // White plate the books and badge are mounted on. Measured from the photo:
    // the plate is a rounded square whose lower edge is clipped by the badge.
    let plate = Rect {
        x: 988,
        y: 350,
        width: 144,
        height: 184,
    };
    canvas.rounded(
        Rect {
            x: plate.x + 2,
            y: plate.y + 4,
            ..plate
        },
        22,
        0xDADEE7,
    );
    canvas.rounded(plate, 20, 0xFFFFFF);
    canvas.rounded_ring(plate, 20, 2, 0xD5DAE3);
    // Recessed tray the stack sits in: a soft inner shadow along the top.
    canvas.rounded_ring(
        Rect {
            x: plate.x + 4,
            y: plate.y + 4,
            width: plate.width - 8,
            height: plate.height - 8,
        },
        16,
        3,
        0xE6EAF1,
    );

    // Stack of dictionary covers: black, red and navy, plus a small yellow
    // booklet in front. Each cover gets a bright top edge and text bars.
    cover(
        canvas,
        Book {
            x: 998,
            y: 356,
            width: 42,
            height: 112,
            angle: -0.06,
            color: 0x161616,
            accent: 0xE5B63C,
            lines: 3,
            vertical: false,
        },
    );
    cover(
        canvas,
        Book {
            x: 1020,
            y: 378,
            width: 60,
            height: 96,
            angle: -0.03,
            color: 0xC23A1E,
            accent: 0xFFF3DC,
            lines: 4,
            vertical: false,
        },
    );
    cover(
        canvas,
        Book {
            x: 1074,
            y: 382,
            width: 42,
            height: 92,
            angle: 0.0,
            color: 0x1B2559,
            accent: 0xE8ECF8,
            lines: 4,
            vertical: true,
        },
    );
    cover(
        canvas,
        Book {
            x: 1012,
            y: 428,
            width: 56,
            height: 30,
            angle: 0.0,
            color: 0xE9A31C,
            accent: 0xFFF7DE,
            lines: 2,
            vertical: false,
        },
    );

    // Badge: white oval with a navy ring and the "inside" wordmark.
    canvas.ellipse(1056, 484, 82, 48, 0xE2E6EE);
    canvas.ellipse(1056, 480, 79, 45, 0xFFFFFF);
    canvas.ellipse_ring(1056, 480, 76, 42, 4, NAVY);
    canvas.ellipse_ring(1056, 480, 80, 46, 1, 0xDFE3EA);
    canvas.ellipse_alpha(1056, 466, 56, 12, 0xFFFFFF, 170);
    for (dx, dy) in [(0, 0), (1, 0)] {
        canvas.text_centered_sheared("inside", 1056 + dx, 486 + dy, SZ_INSIDE, NAVY, 0.16);
    }
}

/// One dictionary cover in the `inside` badge stack.
struct Book {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    /// Rotation in radians, positive leaning right.
    angle: f32,
    color: u32,
    /// Colour of the printed bars and the bright top edge.
    accent: u32,
    lines: i32,
    /// Title bars run down the face instead of across it.
    vertical: bool,
}

/// A tilted book cover with a spine, a bright top edge and text bars.
fn cover(canvas: &mut Canvas, book: Book) {
    let Book {
        x,
        y,
        width,
        height,
        angle,
        color: cover_color,
        accent,
        lines,
        vertical,
    } = book;
    let (sin, cos) = angle.sin_cos();
    let cx = x + width / 2;
    let cy = y + height / 2;
    let project = |column: f32, row: f32| {
        (
            cx + (column * cos - row * sin) as i32,
            cy + (column * sin + row * cos) as i32,
        )
    };
    let half_w = width as f32 / 2.0;
    let half_h = height as f32 / 2.0;
    for row in -(height / 2)..height / 2 {
        for column in -(width / 2)..width / 2 {
            let (px, py) = project(column as f32, row as f32);
            let edge = row < -(height / 2) + 3;
            canvas.put(
                px,
                py,
                if edge {
                    tint(cover_color, 120)
                } else {
                    cover_color
                },
            );
        }
    }
    // Spine strip plus a cast shadow along the left edge.
    for row in -(height / 2) + 3..height / 2 - 2 {
        for column in -(width / 2) - 3..-(width / 2) + 5 {
            let (px, py) = project(column as f32, row as f32);
            let color = if column < -(width / 2) {
                0x9AA0AA
            } else {
                shade_color(cover_color, 70)
            };
            canvas.put(px, py, color);
        }
    }
    // Text bars on the cover: title lines across the face, or running down it
    // for the navy volume that lies sideways on the stack.
    for index in 0..lines {
        let length = if vertical {
            half_h * (0.95 - index as f32 * 0.12)
        } else {
            half_w * (1.5 - index as f32 * 0.16)
        };
        let start = -length / 2.0;
        let offset = if vertical {
            -half_w * 0.15 + index as f32 * 7.0
        } else {
            -half_h * 0.35 + index as f32 * 9.0
        };
        let mut step = start;
        while step < start + length {
            for thickness in 0..if vertical { 2 } else { 3 } {
                let (px, py) = if vertical {
                    project(offset + thickness as f32, step)
                } else {
                    project(step, offset + thickness as f32)
                };
                canvas.put(px, py, accent);
            }
            step += 1.0;
        }
    }
}

fn draw_keyboard(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();

    // --- top function row (coloured capsules) -----------------------------
    const FUNCTIONS: [(BbkKey, &str, u32); 8] = [
        (BbkKey::OnOff, "开关", 0xD0364A),
        (BbkKey::HomeMenu, "目录", 0x1C8A52),
        (BbkKey::EcSj, "双解", 0x1C8A52),
        (BbkKey::EcSw, "听力", 0x1C8A52),
        (BbkKey::Ce, "汉语", 0xBB8355),
        (BbkKey::Dlg, "英语", 0xBB8355),
        (BbkKey::Download, "下查", 0xAE7A54),
        (BbkKey::Spk, "上查", 0xAE7A54),
    ];
    const FUNCTION_X: [i32; 8] = [259, 359, 460, 563, 668, 775, 882, 990];
    for (index, (key, label, color)) in FUNCTIONS.iter().enumerate() {
        let x = FUNCTION_X[index];
        let style = CapStyle {
            top: tint(*color, 90),
            bottom: shade_color(*color, 30),
            edge: shade_color(*color, 165),
            band: None,
            rim: KEY_RIM,
        };
        cap(canvas, x, 708, 76, 50, style);
        canvas.text_centered(label, x, 708, SZ_FKEY, WHITE);
        add_key(&mut keys, *key, x, 708, 76, 50);
    }

    // --- labels above the number row --------------------------------------
    const ABOVE_NUM: [&str; 9] = [
        "复位", "朗文", "朗义", "朗义", "片语", "用法", "句型", "反查", "近查",
    ];
    const NUM_X: [i32; 9] = [159, 259, 359, 459, 561, 662, 766, 873, 986];
    for (index, label) in ABOVE_NUM.iter().enumerate() {
        canvas.text_centered(label, NUM_X[index] + 6, 748, SZ_TAG, INK);
    }

    // --- number row --------------------------------------------------------
    const DIGITS: [(BbkKey, &str); 9] = [
        (BbkKey::Key1, "1"),
        (BbkKey::Key2, "2"),
        (BbkKey::Key3, "3"),
        (BbkKey::Key4, "4"),
        (BbkKey::Key5, "5"),
        (BbkKey::Key6, "6"),
        (BbkKey::Key7, "7"),
        (BbkKey::Key8, "8"),
        (BbkKey::Key9, "9"),
    ];
    for (index, (key, label)) in DIGITS.iter().enumerate() {
        let x = NUM_X[index];
        cap(canvas, x, 792, 62, 46, BEIGE);
        canvas.text_centered(label, x, 791, SZ_NUM, INK);
        add_key(&mut keys, *key, x, 792, 62, 46);
    }
    // The 0 key sits a little higher, as it does on the photograph.
    cap(canvas, 1118, 773, 66, 46, BEIGE);
    canvas.text_centered("0", 1118, 772, SZ_NUM, INK);
    canvas.text_centered("O/I", 1118, 806, SZ_SUB, INK);
    add_key(&mut keys, BbkKey::Key0, 1118, 773, 66, 46);

    // RESET pinhole and the "**" marking above the 0 key.
    canvas.text_centered("RESET", 1113, 674, SZ_RESET, 0xDCE0E7);
    canvas.text_centered("RESET", 1112, 673, SZ_RESET, 0xB4BAC4);
    canvas.ellipse(1121, 706, 8, 7, 0x9AA0A8);
    canvas.ellipse(1121, 706, 6, 5, 0x2B2D31);
    canvas.text_centered("**", 1121, 731, 26, INK);

    // --- QWERTY row --------------------------------------------------------
    const QWERTY: [(BbkKey, &str, &str, &str, &str); 10] = [
        (BbkKey::Q, "Q", "Ac", "", "欧y"),
        (BbkKey::W, "W", "c", "", "词组"),
        (BbkKey::E, "E", "+/-", "", "词性"),
        (BbkKey::R, "R", "%", "", "用法"),
        (BbkKey::T, "T", "·", "", "句型"),
        (BbkKey::Y, "Y", "+", "", "词义"),
        (BbkKey::U, "U", "−", "", "同音"),
        (BbkKey::I, "I", "×", "", "搭配"),
        (BbkKey::O, "O", "÷", "", "缩略"),
        (BbkKey::K, "K", "√", "", "符号"),
    ];
    const QWERTY_X: [i32; 10] = [161, 270, 361, 459, 558, 658, 755, 850, 944, 1036];
    for (index, (key, letter, suffix, superscript, above)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        canvas.text_centered(above, x + 4, 830, SZ_TAG, INK);
        letter_cap(
            canvas,
            x,
            872,
            78,
            46,
            SZ_LETTER,
            BEIGE,
            INK,
            KeyText {
                glyph: letter,
                suffix,
                superscript,
            },
        );
        add_key(&mut keys, *key, x, 872, 78, 46);
    }

    // --- function labels under the QWERTY row ------------------------------
    superscript_label(canvas, "sin", "-1", SZ_MATH, SZ_SUP, INK, 172, 914);
    superscript_label(canvas, "cos", "-1", SZ_MATH, SZ_SUP, INK, 270, 914);
    superscript_label(canvas, "hyp", "", SZ_MATH, SZ_SUP, INK, 363, 914);
    superscript_label(canvas, "10", "x", SZ_MATH, SZ_SUP, INK, 460, 914);
    superscript_label(canvas, "x", "y", SZ_MATH, SZ_SUP, INK, 664, 914);
    superscript_label(canvas, "x", "2", SZ_MATH, SZ_SUP, INK, 756, 914);
    superscript_label(canvas, "x", "-1", SZ_MATH, SZ_SUP, INK, 850, 914);

    // --- home row ----------------------------------------------------------
    const HOME: [(BbkKey, &str, &str, &str); 9] = [
        (BbkKey::A, "A", "sin", ""),
        (BbkKey::S, "S", "cos", ""),
        (BbkKey::D, "D", "tan", ""),
        (BbkKey::F, "F", "1/x", ""),
        (BbkKey::G, "G", "log", ""),
        (BbkKey::H, "H", "ln", ""),
        (BbkKey::J, "J", "x", "y"),
        (BbkKey::X, "X", "y", "x"),
        (BbkKey::N, "N", "Mc", ""),
    ];
    const HOME_X: [i32; 9] = [161, 269, 374, 475, 574, 672, 767, 856, 946];
    for (index, (key, letter, suffix, superscript)) in HOME.iter().enumerate() {
        let x = HOME_X[index];
        letter_cap(
            canvas,
            x,
            952,
            84,
            46,
            SZ_LETTER,
            BEIGE,
            INK,
            KeyText {
                glyph: letter,
                suffix,
                superscript,
            },
        );
        add_key(&mut keys, *key, x, 952, 84, 46);
    }
    const HOME_TAGS: [(&str, i32); 4] = [("Caps", 163), ("in", 272), ("nPr", 384), ("nCr", 496)];
    for (label, x) in HOME_TAGS {
        canvas.text_centered(label, x, 994, SZ_TAG, INK);
    }

    // --- bottom letter row -------------------------------------------------
    const BOTTOM: [(BbkKey, &str, &str); 7] = [
        (BbkKey::Z, "Z", "("),
        (BbkKey::X, "X", ")"),
        (BbkKey::C, "C", ""),
        (BbkKey::V, "V", "M+"),
        (BbkKey::B, "B", "M−"),
        (BbkKey::N, "N", "Mc"),
        (BbkKey::M, "M", "Mr"),
    ];
    const BOTTOM_X: [i32; 7] = [164, 273, 385, 497, 615, 731, 842];
    for (index, (key, letter, suffix)) in BOTTOM.iter().enumerate() {
        let x = BOTTOM_X[index];
        letter_cap(
            canvas,
            x,
            1030,
            88,
            46,
            SZ_LETTER,
            BEIGE,
            INK,
            KeyText {
                glyph: letter,
                suffix,
                superscript: "",
            },
        );
        add_key(&mut keys, *key, x, 1030, 88, 46);
    }

    // --- purple command row ------------------------------------------------
    const COMMANDS: [(BbkKey, &str, i32, i32); 8] = [
        (BbkKey::Zy, "中英切", 163, 82),
        (BbkKey::Input, "输入法", 267, 82),
        (BbkKey::Help, "辅助", 369, 80),
        (BbkKey::Search, "查找", 469, 80),
        (BbkKey::Insert, "插入", 569, 80),
        (BbkKey::Modify, "修改", 668, 80),
        (BbkKey::Del, "删除", 766, 80),
        (BbkKey::Enter, "输入", 904, 156),
    ];
    for (key, label, x, width) in COMMANDS {
        cap(canvas, x, 1095, width, 38, PURPLE);
        canvas.text_centered(label, x, 1094, SZ_PURPLE, WHITE);
        add_key(&mut keys, key, x, 1095, width, 38);
    }

    // --- EXP / 码字 key ----------------------------------------------------
    let exp = Rect {
        x: 1090,
        y: 822,
        width: 76,
        height: 64,
    };
    canvas.rounded(exp, 16, KEY_EDGE);
    canvas.rounded_vgrad(
        Rect {
            x: exp.x + 2,
            y: exp.y + 2,
            width: exp.width - 4,
            height: exp.height - 4,
        },
        14,
        KEY_FACE_TOP,
        KEY_FACE_BOTTOM,
    );
    canvas.line(1097, 852, 1159, 852, 1, KEY_EDGE);
    canvas.text_centered("Exp", 1128, 837, SZ_EXP, INK);
    canvas.text_centered("码/字", 1128, 869, 24, INK);
    add_key(&mut keys, BbkKey::Input, 1128, 854, 76, 64);

    // --- navigation cluster ------------------------------------------------
    // Centres measured on the photograph; the four arrow keys are rounded
    // picks, the two page keys are circular.
    const NAV: [(BbkKey, (i32, i32), i32, i32); 6] = [
        (BbkKey::Up, (0, -1), 1034, 945),
        (BbkKey::PgUp, (0, -1), 1135, 932),
        (BbkKey::Left, (-1, 0), 969, 1010),
        (BbkKey::Right, (1, 0), 1098, 1006),
        (BbkKey::Down, (0, 1), 1034, 1070),
        (BbkKey::PgDn, (1, 0), 1138, 1075),
    ];
    for (key, direction, x, y) in NAV {
        let double = matches!(key, BbkKey::PgUp | BbkKey::PgDn);
        if double {
            canvas.ellipse_alpha(x + 1, y + 4, 31, 31, 0x000000, 55);
            canvas.ellipse(x, y, 31, 31, NAV_EDGE);
            canvas.ellipse(x, y, 30, 30, 0xC6C7D1);
            canvas.ellipse(x, y, 29, 29, NAV_EDGE);
            canvas.ellipse_vgrad(x, y, 27, 27, NAV_TOP, NAV_BOTTOM);
            canvas.ellipse_alpha(x, y - 14, 14, 4, WHITE, 40);
            let (dx, dy) = direction;
            for offset in [-7, 7] {
                let (ox, oy) = (x + dx * offset, y + dy * offset);
                canvas.triangle(ox, oy, 12, direction, NAV_EDGE);
                canvas.triangle(ox, oy, 10, direction, WHITE);
            }
        } else {
            canvas.pick(x + 1, y + 4, 29, direction, 0x9AA0AE);
            canvas.pick(x, y, 29, direction, NAV_EDGE);
            canvas.pick_vgrad(x, y, 27, direction, NAV_TOP, NAV_BOTTOM);
            canvas.triangle(x, y, 12, direction, NAV_EDGE);
            canvas.triangle(x, y, 10, direction, WHITE);
        }
        add_key(&mut keys, key, x, y, 62, 60);
    }

    keys
}
