//! Code-drawn A4980 shell.
//!
//! Coordinates are expressed in the 2181x2550 source space of `res/4980.png`
//! and were measured from it, so the drawing reproduces the real key layout,
//! silk-screen labels and body mouldings.

use bbkemu_core::input::BbkKey;

use super::{add_key, cap, mix, superscript_label_raised, tint, Canvas, CapStyle, KeyRegion, Rect};

/// Stable id shared with `bbkemu_core::model`.
pub(super) const MODEL_ID: &str = "4980";

// ---------------------------------------------------------------------------
// Palette (sampled from the reference photograph)
// ---------------------------------------------------------------------------

const SHELL_TOP: u32 = 0x00D9_DAE0;
const SHELL_BOTTOM: u32 = 0x00D7_D8DE;
const SHELL_EDGE: u32 = 0x00A8_A8B2;
const DECK_TOP: u32 = 0x00E3_E4EA;
const DECK_BOTTOM: u32 = 0x00E1_E2E8;
const BEZEL: u32 = 0x00E2_E2E8;
const BEZEL_EDGE: u32 = 0x00A0_A2AC;
const SCREEN_FRAME: u32 = 0x002E_3832;
const SCREEN_FRAME_BEVEL: u32 = 0x00C2_C8D0;
const LCD_GREEN_TOP: u32 = 0x008A_988D;
const LCD_GREEN_BOTTOM: u32 = 0x007C_8C84;

const KEY_FACE_TOP: u32 = 0x00DB_D5B8;
const KEY_FACE_BOTTOM: u32 = 0x00CD_C7A6;
const KEY_EDGE: u32 = 0x003A_3528;

const PURPLE_TOP: u32 = 0x005A_5472;
const PURPLE_BOTTOM: u32 = 0x004F_4A68;
const PURPLE_EDGE: u32 = 0x001E_1A2C;

const NAV_TOP: u32 = 0x005C_5471;
const NAV_BOTTOM: u32 = 0x004E_4868;
const NAV_EDGE: u32 = 0x001D_1622;
const NAV_BEVEL_TOP: u32 = 0x009A_96B2;
const NAV_BEVEL_BOTTOM: u32 = 0x0072_6E8A;
const NAV_ARROW: u32 = 0x00E4_E6EC;

const INK: u32 = 0x0014_120E;
const WHITE: u32 = 0x00FF_FFFF;
const NAVY: u32 = 0x001B_2A78;
const BRAND_BLUE: u32 = 0x000A_4CC0;
const BRAND_RED: u32 = 0x00C0_1E2A;
const BRAND_FACE: u32 = 0x00F4_F8FC;

// Text sizes, calibrated against the ink heights measured on the photograph.
const SZ_BRAND: u8 = 78;
const SZ_MODEL: u8 = 60;
const SZ_SIDE: u8 = 44;
const SZ_SCREEN_NUM: u8 = 48;
const SZ_FKEY: u8 = 54;
const SZ_LABEL: u8 = 42;
const SZ_NUM: u8 = 72;
const SZ_LETTER: u8 = 70;
const SZ_SUB: u8 = 46;
const SZ_SUP: u8 = 36;
const SZ_MATH: u8 = 44;
const SZ_MATH_SUP: u8 = 30;
const SZ_TAG: u8 = 40;
const SZ_PURPLE: u8 = 48;
const SZ_RESET: u8 = 38;
const SZ_INSIDE: u8 = 100;
const STRETCH_BRAND: f32 = 1.36;
const STRETCH_PURPLE: f32 = 1.16;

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

const RED_CAP: CapStyle = CapStyle {
    top: 0x00DC_5446,
    bottom: 0x00D2_4A3E,
    edge: 0x00C1_281C,
};

const GREEN_CAP: CapStyle = CapStyle {
    top: 0x0016_9C70,
    bottom: 0x0008_7A50,
    edge: 0x0004_4A32,
};

const BROWN_CAP: CapStyle = CapStyle {
    top: 0x00CC_9870,
    bottom: 0x00A8_7454,
    edge: 0x006C_4830,
};

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

const BODY: Rect = Rect {
    x: 2,
    y: 2,
    width: 2177,
    height: 2546,
};

const LID_PANEL: Rect = Rect {
    x: 26,
    y: 24,
    width: 2128,
    height: 1100,
};

const LATCH: Rect = Rect {
    x: 925,
    y: 18,
    width: 150,
    height: 62,
};

const BEZEL_RECT: Rect = Rect {
    x: 130,
    y: 212,
    width: 1585,
    height: 820,
};

/// LCD glass plate; the active panel sits ten pixels inside it so the gasket
/// and its soft inner shadow stay visible around the framebuffer overlay.
const GLASS: Rect = Rect {
    x: 188,
    y: 272,
    width: 1378,
    height: 674,
};

/// Full-width hinge barrel between the lid and the keyboard deck. The end
/// caps are part of the same tube, separated by vertical seam grooves.
const HINGE_BARREL: Rect = Rect {
    x: 14,
    y: 1130,
    width: 2152,
    height: 172,
};

const DECK: Rect = Rect {
    x: 18,
    y: 1290,
    width: 2145,
    height: 1218,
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

fn inset(rect: Rect, by: usize) -> Rect {
    Rect {
        x: rect.x + by,
        y: rect.y + by,
        width: rect.width.saturating_sub(by * 2),
        height: rect.height.saturating_sub(by * 2),
    }
}

fn expand(rect: Rect, by: usize) -> Rect {
    Rect {
        x: rect.x.saturating_sub(by),
        y: rect.y.saturating_sub(by),
        width: rect.width + by * 2,
        height: rect.height + by * 2,
    }
}

/// Vertical colour ramp helper for the cylindrical hinge barrel.
fn ramp(v: f32, stops: &[(f32, u32)]) -> u32 {
    let v = v.clamp(0.0, 1.0);
    for pair in stops.windows(2) {
        let (t0, c0) = pair[0];
        let (t1, c1) = pair[1];
        if v <= t1 {
            let k = if t1 > t0 { (v - t0) / (t1 - t0) } else { 0.0 };
            let k = (k * 255.0) as u32;
            return mix(c0, c1, 255 - k, k);
        }
    }
    stops.last().map_or(0, |&(_, color)| color)
}

const HINGE_STOPS: [(f32, u32); 20] = [
    (0.00, 0x00CE_CED2),
    (0.02, 0x00C0_C0C4),
    (0.03, 0x0000_0000),
    (0.06, 0x0000_0000),
    (0.08, 0x00C2_C1C3),
    (0.13, 0x00D4_D4D9),
    (0.17, 0x00D8_D9DE),
    (0.27, 0x00DA_DAE1),
    (0.36, 0x00DB_DDE4),
    (0.45, 0x00DF_DFE7),
    (0.50, 0x00E4_E7ED),
    (0.55, 0x00EE_F0F6),
    (0.59, 0x00F9_FAFC),
    (0.64, 0x00F4_F5FA),
    (0.69, 0x00E3_E4EB),
    (0.73, 0x00DA_D9E1),
    (0.78, 0x00D5_D5DB),
    (0.83, 0x00D2_D2D8),
    (0.92, 0x00CF_CFD3),
    (1.00, 0x00C9_C9CD),
];

fn draw_shell(canvas: &mut Canvas) {
    // Body slab.
    canvas.rounded_vgrad(BODY, 200, SHELL_TOP, SHELL_BOTTOM);
    canvas.rounded_ring(BODY, 200, 4, SHELL_EDGE);
    canvas.rounded_ring(inset(BODY, 6), 194, 2, tint(SHELL_TOP, 130));

    // Upper cover: a slightly raised white panel with a bright inner bevel.
    canvas.rounded_vgrad(LID_PANEL, 60, 0x00E4_E5EC, 0x00DB_DCE4);
    canvas.rounded_ring(LID_PANEL, 60, 3, 0x00B8_B8C2);
    canvas.rounded_ring(inset(LID_PANEL, 12), 52, 2, 0x00F4_F4F9);

    // Moulded latch on the top edge, centred over the screen.
    canvas.rounded(LATCH, 16, 0x00A0_A0AA);
    canvas.rounded(
        Rect {
            x: LATCH.x + 4,
            y: LATCH.y + 2,
            width: LATCH.width - 8,
            height: LATCH.height - 10,
        },
        14,
        0x00F2_F2F7,
    );
    canvas.rounded(
        Rect {
            x: LATCH.x + 16,
            y: LATCH.y + 8,
            width: LATCH.width - 32,
            height: 14,
        },
        7,
        0x00FC_FCFE,
    );

    // Hinge barrel: a full-width silver tube with a dark gap at the top, a
    // bright band just above the middle and a soft underside.
    canvas.rounded_paint(HINGE_BARREL, 40, |row| {
        ramp(row as f32 / HINGE_BARREL.height as f32, &HINGE_STOPS)
    });
    canvas.rounded_ring(HINGE_BARREL, 40, 2, 0x009E_9EA8);
    for seam_x in [248, 1930] {
        let top = HINGE_BARREL.y as i32 + 12;
        let bottom = (HINGE_BARREL.y + HINGE_BARREL.height) as i32 - 14;
        canvas.line(seam_x, top, seam_x, bottom, 2, 0x008E_8E96);
        canvas.line(seam_x + 3, top, seam_x + 3, bottom, 2, 0x00FA_FAFD);
    }

    // Keyboard deck.
    canvas.rounded_vgrad(DECK, 44, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(DECK, 44, 3, 0x00B8_BAC4);
    // Soft shadow cast by the hinge onto the deck.
    canvas.rounded_vgrad(
        Rect {
            x: 70,
            y: 1292,
            width: 2040,
            height: 110,
        },
        18,
        0x00CD_CDD2,
        DECK_TOP,
    );

    // Battery-door latch slot under the keyboard.
    canvas.rounded(
        Rect {
            x: 955,
            y: 2450,
            width: 212,
            height: 64,
        },
        14,
        0x00C2_C4CC,
    );
    canvas.rounded(
        Rect {
            x: 958,
            y: 2452,
            width: 206,
            height: 60,
        },
        12,
        0x00E8_E9EF,
    );
    canvas.rounded(
        Rect {
            x: 977,
            y: 2457,
            width: 169,
            height: 49,
        },
        10,
        0x000A_0A0B,
    );
    canvas.rounded(
        Rect {
            x: 990,
            y: 2509,
            width: 145,
            height: 3,
        },
        1,
        0x00FA_FAFC,
    );
}

fn draw_display(canvas: &mut Canvas, screen: Rect) {
    // Raised bezel panel around the LCD.
    canvas.rounded(BEZEL_RECT, 24, BEZEL);
    canvas.rounded_ring(BEZEL_RECT, 24, 3, BEZEL_EDGE);
    canvas.rounded_ring(inset(BEZEL_RECT, 5), 20, 2, tint(BEZEL, 120));

    // Glass plate with a soft inset shadow that darkens toward the gasket.
    canvas.rounded_vgrad(GLASS, 6, LCD_GREEN_TOP, LCD_GREEN_BOTTOM);
    for step in 0..10usize {
        let k = step as u32 * 255 / 10;
        let color = mix(0x004A_5A50, LCD_GREEN_TOP, 255 - k, k);
        canvas.rounded_ring(
            inset(GLASS, step),
            6usize.saturating_sub(step / 3),
            1,
            color,
        );
    }
    // Thin dark gasket and its bright chamfer.
    canvas.rounded_ring(expand(GLASS, 3), 8, 3, SCREEN_FRAME);
    canvas.rounded_ring(expand(GLASS, 5), 10, 2, SCREEN_FRAME_BEVEL);
    let _ = screen;

    // Numerals printed on the bezel beneath the glass (1..10).
    let centers = [424, 529, 635, 739, 846, 950, 1056, 1162, 1265, 1376];
    for (index, center) in centers.iter().enumerate() {
        canvas.text_centered_bold(
            &(index + 1).to_string(),
            *center,
            988,
            SZ_SCREEN_NUM,
            INK,
            2,
            1,
        );
    }
}

fn draw_brand(canvas: &mut Canvas) {
    // "步步高" in bold italic blue with a light contour. The logo is heavier
    // than the plain face, so it is stamped with small offsets.
    for dy in -4..=4 {
        for dx in -4..=4 {
            if dx * dx + dy * dy <= 16 {
                canvas.text_sheared_scaled(
                    "步步高",
                    240 + dx,
                    185 + dy,
                    SZ_BRAND,
                    BRAND_FACE,
                    0.22,
                    STRETCH_BRAND,
                );
            }
        }
    }
    for dy in 0..3 {
        for dx in 0..5 {
            canvas.text_sheared_scaled(
                "步步高",
                240 + dx,
                185 + dy,
                SZ_BRAND,
                BRAND_BLUE,
                0.22,
                STRETCH_BRAND,
            );
        }
    }
    // "朗文4980" in bold italic red.
    for dy in 0..2 {
        for dx in 0..2 {
            canvas.text_sheared("朗文4980", 599 + dx, 186 + dy, SZ_MODEL, BRAND_RED, 0.14);
        }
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
        let y = 299 + index as i32 * 77;
        canvas.text_centered_bold(left, 1622, y, SZ_SIDE, INK, 2, 1);
        canvas.text_centered_bold(right, 1671, y, SZ_SIDE, INK, 2, 1);
    }
}

fn draw_speaker(canvas: &mut Canvas) {
    // Two drifting columns of tilted oval perforations; alternating holes are
    // wider, and three catch the light and read pale.
    const HOLES: [(i32, i32, i32, i32, bool); 12] = [
        (1785, 331, 33, 13, true),
        (1797, 395, 41, 13, false),
        (1806, 463, 26, 9, false),
        (1807, 532, 27, 10, false),
        (1796, 601, 42, 13, false),
        (1796, 670, 30, 11, true),
        (1901, 285, 37, 11, true),
        (1922, 347, 28, 11, false),
        (1936, 422, 30, 10, false),
        (1938, 498, 42, 12, false),
        (1935, 574, 27, 10, false),
        (1922, 650, 26, 10, false),
    ];
    for (x, y, rx, ry, pale) in HOLES {
        if pale {
            canvas.ellipse_rotated(x, y + 2, rx + 2, ry + 2, -0.14, 0x00D0_D2DC);
            canvas.ellipse_rotated(x, y, rx, ry, -0.14, 0x00ECECF4);
        } else {
            canvas.ellipse_rotated(x, y + 4, rx + 3, ry + 3, -0.14, 0x00C8_C8D2);
            canvas.ellipse_rotated(x, y, rx + 2, ry + 2, -0.14, 0x0074_7480);
            canvas.ellipse_rotated(x, y, rx, ry, -0.14, 0x000A_0C0E);
        }
    }
    // Raised crescent of the speaker grille, curving around the holes.
    for step in 0..=100 {
        let t = step as f32 / 100.0;
        let y = 205.0 + 570.0 * t;
        let x = 1970.0 + 88.0 * (std::f32::consts::PI * t).sin();
        canvas.ellipse(x as i32 + 5, y as i32 + 3, 5, 7, 0x00B8_BAC6);
        canvas.ellipse(x as i32, y as i32, 5, 7, 0x00FA_FBFE);
    }
}

fn draw_inside_badge(canvas: &mut Canvas) {
    // White card the books are mounted on.
    let plate = Rect {
        x: 1788,
        y: 668,
        width: 190,
        height: 232,
    };
    canvas.rounded(
        Rect {
            x: plate.x + 3,
            y: plate.y + 5,
            ..plate
        },
        12,
        0x00C8_C8D2,
    );
    canvas.rounded(plate, 10, 0x00F2_F2F7);
    canvas.rounded_ring(plate, 10, 2, 0x00CC_CCD6);
    canvas.rounded_ring(inset(plate, 4), 8, 1, 0x00FF_FFFF);

    // Stack of dictionary covers: black on top, red in front, navy behind on
    // the right and a small cream booklet resting at the bottom.
    const BLACK_SPINE: [(i32, i32); 4] = [(1796, 700), (1820, 698), (1822, 772), (1800, 774)];
    const BLACK_FRONT: [(i32, i32); 4] = [(1820, 698), (1948, 686), (1944, 766), (1822, 772)];
    const RED_SPINE: [(i32, i32); 4] = [(1800, 780), (1822, 776), (1826, 900), (1804, 902)];
    const RED_FRONT: [(i32, i32); 4] = [(1822, 776), (1925, 770), (1922, 900), (1826, 900)];
    const NAVY_FRONT: [(i32, i32); 4] = [(1925, 770), (1970, 766), (1966, 900), (1922, 900)];
    const YELLOW_FRONT: [(i32, i32); 4] = [(1868, 864), (1950, 876), (1948, 904), (1872, 902)];

    // Black volume: spine, front cover, pink label and grey title bars.
    canvas.poly(&BLACK_SPINE, 0x002E_2E34);
    canvas.poly_vgrad(&BLACK_FRONT, 0x0028_282E, 0x0016_161C);
    canvas.line(1820, 698, 1948, 686, 2, 0x0058_5860);
    cover_rect(canvas, BLACK_FRONT, 0.14, 0.14, 0.34, 0.30, 0x0088_2C40);
    cover_rect(canvas, BLACK_FRONT, 0.17, 0.17, 0.31, 0.26, 0x00A0_4258);
    for v in [0.36f32, 0.50, 0.64, 0.78] {
        for col in 0..4 {
            let u0 = 0.42 + col as f32 * 0.14;
            cover_rect(canvas, BLACK_FRONT, u0, v, u0 + 0.09, v + 0.05, 0x0088_847A);
        }
    }
    cover_rect(canvas, BLACK_SPINE, 0.15, 0.14, 0.85, 0.32, 0x00B8_4A60);
    for v in [0.42f32, 0.55, 0.68, 0.80] {
        cover_rect(canvas, BLACK_SPINE, 0.25, v, 0.75, v + 0.07, 0x00C8_C4BC);
    }

    // Red volume: spine and front cover with an orange edge, gold seal and
    // dark photo block on the right.
    canvas.poly_vgrad(&RED_SPINE, 0x00D8_7030, 0x00A8_3420);
    canvas.poly_vgrad(&RED_FRONT, 0x00B8_321C, 0x0090_2014);
    cover_rect(canvas, RED_FRONT, 0.0, 0.0, 0.22, 1.0, 0x00C8_6428);
    cover_rect(canvas, RED_FRONT, 0.0, 0.0, 0.07, 1.0, 0x00D4_7430);
    canvas.line(1822, 776, 1925, 770, 2, 0x00D8_8848);
    let seal = bilinear(RED_FRONT, 0.42, 0.48);
    canvas.ellipse(seal.0, seal.1, 33, 31, 0x00B8_8040);
    canvas.ellipse(seal.0, seal.1, 29, 27, 0x00A8_2C18);
    canvas.ellipse_ring(seal.0, seal.1, 22, 20, 2, 0x00C8_9050);
    canvas.ellipse(seal.0, seal.1, 8, 8, 0x00C0_8848);
    // Photo block and small captions on the right half of the cover.
    cover_rect(canvas, RED_FRONT, 0.72, 0.30, 0.98, 0.72, 0x0028_1C2C);
    for v in [0.36f32, 0.48, 0.60] {
        cover_rect(canvas, RED_FRONT, 0.76, v, 0.94, v + 0.04, 0x0088_7078);
    }
    for v in [0.80f32, 0.88] {
        cover_rect(canvas, RED_FRONT, 0.56, v, 0.90, v + 0.04, 0x00D8_B880);
    }
    for v in [0.30f32, 0.45, 0.60, 0.75] {
        cover_rect(canvas, RED_SPINE, 0.2, v, 0.8, v + 0.06, 0x00A8_4020);
    }

    // Navy volume peeking out on the right, with pale vertical title marks.
    canvas.poly_vgrad(&NAVY_FRONT, 0x0022_2C54, 0x0014_1C3C);
    cover_rect(canvas, NAVY_FRONT, 0.26, 0.16, 0.68, 0.28, 0x006E_2832);
    for u in [0.32f32, 0.48, 0.64] {
        cover_rect(canvas, NAVY_FRONT, u, 0.42, u + 0.06, 0.82, 0x006E_7A9C);
    }

    // Small cream booklet at the bottom front.
    canvas.poly_vgrad(&YELLOW_FRONT, 0x00D4_B86C, 0x00A8_8440);
    cover_rect(canvas, YELLOW_FRONT, 0.12, 0.18, 0.44, 0.80, 0x0060_4028);
    cover_rect(canvas, YELLOW_FRONT, 0.52, 0.22, 0.88, 0.50, 0x00B8_4830);
    cover_rect(canvas, YELLOW_FRONT, 0.52, 0.58, 0.88, 0.78, 0x0070_5030);
    canvas.line(1868, 864, 1950, 876, 2, 0x00F8_E8B8);

    // Badge: white oval with a navy double ring and the "inside" wordmark.
    let (cx, cy) = (1924, 934);
    canvas.ellipse(cx, cy + 5, 168, 88, 0x00C6_C6D2);
    canvas.ellipse(cx, cy, 166, 86, 0x00F8_F8FC);
    canvas.ellipse(cx, cy, 164, 84, 0x00FA_FAFE);
    // Fine horizontal ribs across the oval face.
    for y in (cy - 72..cy + 72).step_by(7) {
        let dy = (y - cy) as f32 / 72.0;
        let half = (152.0 * (1.0 - dy * dy).max(0.0).sqrt()) as i32;
        if half > 4 {
            canvas.line(cx - half, y, cx + half, y, 1, 0x00DC_DCE6);
        }
    }
    canvas.ellipse_ring(cx, cy, 160, 80, 8, NAVY);
    canvas.ellipse_ring(cx, cy, 151, 71, 2, 0x00FA_FAFE);
    canvas.ellipse_ring(cx, cy, 166, 86, 2, 0x00B0_B0BC);
    for dx in 0..2 {
        canvas.text_centered_stretched(
            "inside",
            cx + 19 + dx,
            cy + 12,
            SZ_INSIDE,
            NAVY,
            0.22,
            0.68,
        );
    }
}

/// Bilinear point inside a cover quad given as [top-left, top-right,
/// bottom-right, bottom-left].
fn bilinear(quad: [(i32, i32); 4], u: f32, v: f32) -> (i32, i32) {
    let top_x = quad[0].0 as f32 + (quad[1].0 - quad[0].0) as f32 * u;
    let top_y = quad[0].1 as f32 + (quad[1].1 - quad[0].1) as f32 * u;
    let bot_x = quad[3].0 as f32 + (quad[2].0 - quad[3].0) as f32 * u;
    let bot_y = quad[3].1 as f32 + (quad[2].1 - quad[3].1) as f32 * u;
    (
        (top_x + (bot_x - top_x) * v).round() as i32,
        (top_y + (bot_y - top_y) * v).round() as i32,
    )
}

/// Fill the `[u0..u1] x [v0..v1]` patch of a cover quad with a solid colour.
fn cover_rect(
    canvas: &mut Canvas,
    quad: [(i32, i32); 4],
    u0: f32,
    v0: f32,
    u1: f32,
    v1: f32,
    color: u32,
) {
    let points = [
        bilinear(quad, u0, v0),
        bilinear(quad, u1, v0),
        bilinear(quad, u1, v1),
        bilinear(quad, u0, v1),
    ];
    canvas.poly(&points, color);
}

// ---------------------------------------------------------------------------
// Keyboard
// ---------------------------------------------------------------------------

/// Rounded-rectangle key with a printed edge and gradient face.
fn rect_key(canvas: &mut Canvas, x: i32, y: i32, width: i32, height: i32, style: CapStyle) {
    let outer = Rect::centered(x as usize, y as usize, width as usize, height as usize);
    canvas.rounded(outer, 30, style.edge);
    canvas.rounded_vgrad(inset(outer, 5), 26, style.top, style.bottom);
    canvas.rounded(
        Rect {
            x: outer.x + 16,
            y: outer.y + 10,
            width: outer.width.saturating_sub(32),
            height: 10,
        },
        5,
        tint(style.top, 110),
    );
}

/// Coloured oval capsule with a light rim, a glossy top and a soft shadow.
fn capsule(canvas: &mut Canvas, cx: i32, cy: i32, w: i32, h: i32, style: CapStyle) {
    let (rx, ry) = (w / 2, h / 2);
    canvas.ellipse_alpha(cx, cy + 8, rx + 4, ry + 1, 0x0060_6470, 70);
    canvas.ellipse(cx, cy, rx + 1, ry + 1, style.edge);
    canvas.ellipse(cx, cy, rx, ry, tint(style.top, 150));
    canvas.ellipse(cx, cy, rx - 5, ry - 5, style.edge);
    canvas.ellipse_vgrad(cx, cy - 1, rx - 6, ry - 6, style.top, style.bottom);
    canvas.ellipse_alpha(cx, cy - ry * 55 / 100, rx * 55 / 100, ry / 4, WHITE, 80);
}

fn draw_keyboard(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();

    // --- top function row (coloured capsules) -----------------------------
    const FUNCTIONS: [(BbkKey, &str, CapStyle); 8] = [
        (BbkKey::OnOff, "开关", RED_CAP),
        (BbkKey::HomeMenu, "目录", GREEN_CAP),
        (BbkKey::EcSj, "双解", GREEN_CAP),
        (BbkKey::EcSw, "十万", GREEN_CAP),
        (BbkKey::Ce, "汉英", BROWN_CAP),
        (BbkKey::Dlg, "对话", BROWN_CAP),
        (BbkKey::Download, "下载", BROWN_CAP),
        (BbkKey::Spk, "发音", BROWN_CAP),
    ];
    const FUNCTION_X: [i32; 8] = [381, 581, 779, 978, 1177, 1375, 1574, 1774];
    for (index, (key, label, style)) in FUNCTIONS.iter().enumerate() {
        let x = FUNCTION_X[index];
        capsule(canvas, x, 1484, 142, 108, *style);
        canvas.text_centered_bold(label, x, 1484, SZ_FKEY, WHITE, 2, 2);
        add_key(&mut keys, *key, x, 1484, 142, 108);
    }

    // --- labels above the number row --------------------------------------
    const ABOVE_NUM: [&str; 10] = [
        "释义", "例句", "例证", "反义", "片语", "用法", "句型", "反查", "语速", "复读",
    ];
    const NUM_X: [i32; 10] = [167, 373, 579, 781, 982, 1181, 1381, 1588, 1794, 2004];
    for (index, label) in ABOVE_NUM.iter().enumerate() {
        canvas.text_centered_bold(label, NUM_X[index], 1572, SZ_LABEL, INK, 2, 1);
    }

    // --- number row --------------------------------------------------------
    const DIGITS: [(&str, BbkKey); 10] = [
        ("1", BbkKey::Key1),
        ("2", BbkKey::Key2),
        ("3", BbkKey::Key3),
        ("4", BbkKey::Key4),
        ("5", BbkKey::Key5),
        ("6", BbkKey::Key6),
        ("7", BbkKey::Key7),
        ("8", BbkKey::Key8),
        ("9", BbkKey::Key9),
        ("0", BbkKey::Key0),
    ];
    for (index, (label, key)) in DIGITS.iter().enumerate() {
        let x = NUM_X[index];
        let y = if *key == BbkKey::Key0 { 1653 } else { 1656 };
        cap(canvas, x, y, 110, 110, BEIGE);
        canvas.text_centered_bold(label, x, y - 2, SZ_NUM, INK, 2, 1);
        add_key(&mut keys, *key, x, y, 110, 110);
    }
    // The 0 key carries the "O/II" marking underneath it.
    canvas.text_centered_bold("O / II", 1997, 1724, SZ_TAG, INK, 2, 1);

    // RESET pinhole and its embossed legend.
    canvas.text_centered_bold("RESET", 2010, 1473, SZ_RESET, 0x00F6_FAFE, 2, 1);
    canvas.text_centered_bold("RESET", 2009, 1472, SZ_RESET, 0x0088_94A4, 2, 1);
    canvas.ellipse(2000, 1522, 11, 11, 0x00B0_B0BA);
    canvas.ellipse(2000, 1522, 7, 7, 0x001E_1E22);

    // --- QWERTY row --------------------------------------------------------
    const QWERTY: [(BbkKey, &str, &str); 10] = [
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
    const QWERTY_X: [i32; 10] = [160, 344, 528, 714, 896, 1081, 1264, 1446, 1629, 1811];
    for (index, (key, letter, suffix)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        rect_key(canvas, x, 1799, 154, 118, BEIGE);
        draw_letter(canvas, x, 1799, 118, letter, suffix, "");
        add_key(&mut keys, *key, x, 1799, 154, 118);
    }
    // Space key at the right end of the row, with its stacked 空格 legend.
    rect_key(canvas, 2007, 1799, 162, 118, BEIGE);
    canvas.text_centered_bold("空", 1978, 1790, SZ_SUB, INK, 2, 1);
    canvas.text_centered_bold("格", 1978, 1834, SZ_SUB, INK, 2, 1);
    canvas.text_centered_bold("Exp", 2040, 1812, SZ_TAG, INK, 2, 1);
    add_key(&mut keys, BbkKey::Space, 2007, 1799, 162, 118);

    // --- function legends under the QWERTY row -----------------------------
    const MATH: [(&str, &str, bool); 9] = [
        ("sin", "-1", false),
        ("cos", "-1", false),
        ("tan", "-1", false),
        ("hyp", "", false),
        ("10", "x", false),
        ("e", "x", false),
        ("√y", "x", true),
        ("X", "2", false),
        ("X", "!", false),
    ];
    for (index, (base, sup, before)) in MATH.iter().enumerate() {
        let center = QWERTY_X[index];
        if *before {
            let base_width = Canvas::text_width(base, SZ_MATH);
            let sup_width = Canvas::text_width(sup, SZ_MATH_SUP);
            let left = center - (base_width + sup_width) / 2;
            canvas.text_bold(base, left + sup_width, 1900, SZ_MATH, INK, 2, 1);
            canvas.text_bold(sup, left, 1900 - 20, SZ_MATH_SUP, INK, 2, 1);
        } else {
            for dx in 0..2 {
                superscript_label_raised(
                    canvas,
                    base,
                    sup,
                    SZ_MATH,
                    SZ_MATH_SUP,
                    INK,
                    center + dx,
                    1900,
                    20,
                );
            }
        }
    }

    // --- home row ----------------------------------------------------------
    const HOME: [(BbkKey, &str, &str, &str); 9] = [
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
    const HOME_X: [i32; 9] = [161, 345, 527, 710, 892, 1070, 1252, 1432, 1612];
    for (index, (key, letter, suffix, superscript)) in HOME.iter().enumerate() {
        let x = HOME_X[index];
        rect_key(canvas, x, 1967, 154, 118, BEIGE);
        draw_letter(canvas, x, 1967, 118, letter, suffix, superscript);
        add_key(&mut keys, *key, x, 1967, 154, 118);
    }

    // --- small legends above the bottom letter row -------------------------
    const TAGS: [(&str, i32); 8] = [
        ("Caps", 162),
        (")", 362),
        (",", 535),
        (".", 725),
        ("_", 915),
        ("/", 1100),
        ("?", 1300),
        ("*", 1475),
    ];
    for (label, x) in TAGS {
        canvas.text_centered_bold(label, x, 2056, SZ_TAG, INK, 2, 1);
    }

    // --- bottom letter row -------------------------------------------------
    const BOTTOM: [(BbkKey, &str, &str); 7] = [
        (BbkKey::Z, "Z", "("),
        (BbkKey::X, "X", ")"),
        (BbkKey::C, "C", ""),
        (BbkKey::V, "V", "M+"),
        (BbkKey::B, "B", "M−"),
        (BbkKey::N, "N", "Mc"),
        (BbkKey::M, "M", "MR"),
    ];
    const BOTTOM_X: [i32; 7] = [350, 535, 724, 914, 1104, 1292, 1483];
    for (index, (key, letter, suffix)) in BOTTOM.iter().enumerate() {
        let x = BOTTOM_X[index];
        rect_key(canvas, x, 2141, 158, 128, BEIGE);
        draw_letter(canvas, x, 2141, 128, letter, suffix, "");
        add_key(&mut keys, *key, x, 2141, 158, 128);
    }

    // --- purple command keys ------------------------------------------------
    // Left column: 输入法 above, then Shift and 中英符.
    rect_key(canvas, 159, 2145, 166, 114, PURPLE);
    canvas.text_centered_bold_stretched(
        "输入法",
        159,
        2142,
        SZ_PURPLE,
        WHITE,
        0.0,
        STRETCH_PURPLE,
        2,
        1,
    );
    add_key(&mut keys, BbkKey::Input, 159, 2145, 166, 114);
    canvas.text_centered_bold("Shift", 160, 2225, SZ_LABEL, INK, 2, 1);

    const COMMANDS: [(BbkKey, &str, i32); 6] = [
        (BbkKey::Zy, "中英符", 152),
        (BbkKey::Help, "帮助", 341),
        (BbkKey::Search, "查找", 519),
        (BbkKey::Insert, "插入", 701),
        (BbkKey::Modify, "修改", 879),
        (BbkKey::Del, "删除", 1060),
    ];
    for (key, label, x) in COMMANDS {
        rect_key(canvas, x, 2317, 160, 122, PURPLE);
        canvas.text_centered_bold_stretched(
            label,
            x,
            2314,
            SZ_PURPLE,
            WHITE,
            0.0,
            STRETCH_PURPLE,
            2,
            1,
        );
        add_key(&mut keys, key, x, 2317, 160, 122);
    }

    // 跳出 and 输入 are leaf-shaped keys: a rounded outer end and a tapered tip.
    let exit_shape = exit_leaf();
    leaf_key(canvas, &exit_shape, 1262, 2317);
    canvas.text_centered_bold_stretched(
        "跳出",
        1262,
        2313,
        SZ_PURPLE,
        WHITE,
        0.0,
        STRETCH_PURPLE,
        2,
        1,
    );
    add_key(&mut keys, BbkKey::Exit, 1262, 2317, 214, 127);
    let enter_shape = enter_leaf();
    leaf_key(canvas, &enter_shape, 1518, 2317);
    // 输 and 入 are spaced wide apart on the real key.
    canvas.text_centered_bold_stretched(
        "输",
        1461,
        2313,
        SZ_PURPLE,
        WHITE,
        0.0,
        STRETCH_PURPLE,
        2,
        1,
    );
    canvas.text_centered_bold_stretched(
        "入",
        1568,
        2314,
        SZ_PURPLE,
        WHITE,
        0.0,
        STRETCH_PURPLE,
        2,
        1,
    );
    add_key(&mut keys, BbkKey::Enter, 1518, 2317, 337, 132);

    // --- navigation cluster -------------------------------------------------
    // Purple egg-shaped keys with white arrows.
    let nav = [
        (BbkKey::Up, (0, -1), 1801, 1994, 64, 80, false, 1802, 2005),
        (BbkKey::PgUp, (0, -1), 2028, 1993, 63, 78, true, 2031, 1996),
        (BbkKey::Left, (-1, 0), 1677, 2146, 66, 79, false, 1686, 2145),
        (BbkKey::Right, (1, 0), 1923, 2146, 66, 81, false, 1923, 2145),
        (BbkKey::Down, (0, 1), 1802, 2300, 64, 85, false, 1804, 2282),
        (BbkKey::PgDn, (0, 1), 2028, 2300, 65, 84, true, 2031, 2296),
    ];
    for (key, direction, x, y, half_wid, half_len, double, arrow_x, arrow_y) in nav {
        egg_key(canvas, x, y, half_wid, half_len, direction);
        if double {
            for offset in [-20, 20] {
                nav_arrow(
                    canvas,
                    arrow_x,
                    arrow_y + offset,
                    50,
                    38,
                    direction,
                    NAV_ARROW,
                );
            }
        } else {
            let (across, along) = if direction.0 == 0 { (53, 49) } else { (56, 47) };
            nav_arrow(
                canvas, arrow_x, arrow_y, across, along, direction, NAV_ARROW,
            );
        }
        add_key(&mut keys, key, x, y, half_wid * 2 + 12, half_len * 2 + 12);
    }

    keys
}

/// Big letter, small suffix and optional superscript printed inside a beige
/// key of the given height, centred on `center_x`.
fn draw_letter(
    canvas: &mut Canvas,
    center_x: i32,
    center_y: i32,
    height: i32,
    letter: &str,
    suffix: &str,
    superscript: &str,
) {
    let letter_width = Canvas::text_width(letter, SZ_LETTER);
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
    let total = letter_width + suffix_width + sup_width + 4;
    let left = center_x - total / 2;
    let baseline = center_y + height * 19 / 100;
    for dy in 0..2 {
        for dx in 0..2 {
            canvas.text_sheared(letter, left + dx, baseline + dy, SZ_LETTER, INK, 0.08);
        }
    }
    if !suffix.is_empty() {
        for dy in 0..2 {
            for dx in 0..2 {
                canvas.text(
                    suffix,
                    left + letter_width + 4 + dx,
                    baseline + height * 2 / 100 + dy,
                    SZ_SUB,
                    INK,
                );
            }
        }
    }
    if !superscript.is_empty() {
        for dx in 0..2 {
            canvas.text(
                superscript,
                left + letter_width + suffix_width + dx,
                center_y - height * 6 / 100,
                SZ_SUP,
                INK,
            );
        }
    }
}

/// Quadratic Bezier point between three control points.
fn quad_point(p0: (i32, i32), p1: (i32, i32), p2: (i32, i32), t: f32) -> (i32, i32) {
    let a = (1.0 - t) * (1.0 - t);
    let b = 2.0 * (1.0 - t) * t;
    let c = t * t;
    (
        (a * p0.0 as f32 + b * p1.0 as f32 + c * p2.0 as f32).round() as i32,
        (a * p0.1 as f32 + b * p1.1 as f32 + c * p2.1 as f32).round() as i32,
    )
}

/// Shrink a polygon about a point for the layered bevel and face fills.
fn scaled_points(points: &[(i32, i32)], cx: i32, cy: i32, keep: f32) -> Vec<(i32, i32)> {
    points
        .iter()
        .map(|&(x, y)| {
            (
                cx + ((x - cx) as f32 * keep) as i32,
                cy + ((y - cy) as f32 * keep) as i32,
            )
        })
        .collect()
}

/// Outline of the 跳出 leaf: a round left end and a tip pointing right-down.
fn exit_leaf() -> Vec<(i32, i32)> {
    let mut pts = Vec::new();
    for step in 0..=20 {
        let angle = std::f32::consts::FRAC_PI_2 + step as f32 / 20.0 * std::f32::consts::PI;
        pts.push((
            1222 + (66.0 * angle.cos()) as i32,
            2316 + (62.0 * angle.sin()) as i32,
        ));
    }
    pts.push((1260, 2254));
    pts.push((1305, 2255));
    for step in 1..=10 {
        let t = step as f32 / 10.0;
        pts.push(quad_point((1310, 2255), (1354, 2270), (1369, 2359), t));
    }
    for step in 1..=8 {
        let t = step as f32 / 8.0;
        pts.push(quad_point((1369, 2359), (1352, 2380), (1310, 2379), t));
    }
    pts.push((1260, 2378));
    pts
}

/// Outline of the 输入 leaf: slanted left edge and a long tip on the right.
fn enter_leaf() -> Vec<(i32, i32)> {
    let mut pts = vec![(1350, 2264), (1400, 2255), (1460, 2254), (1500, 2254)];
    for step in 1..=14 {
        let t = step as f32 / 14.0;
        pts.push(quad_point((1500, 2254), (1630, 2262), (1686, 2320), t));
    }
    for step in 1..=14 {
        let t = step as f32 / 14.0;
        pts.push(quad_point((1686, 2320), (1640, 2378), (1500, 2381), t));
    }
    pts.push((1450, 2382));
    pts.push((1412, 2382));
    pts
}

/// Leaf-shaped purple key with a light bevel and a soft cast shadow.
fn leaf_key(canvas: &mut Canvas, points: &[(i32, i32)], cx: i32, cy: i32) {
    let shadow: Vec<(i32, i32)> = points.iter().map(|&(x, y)| (x + 2, y + 5)).collect();
    canvas.poly(&shadow, 0x00B4_B4BE);
    canvas.poly(points, PURPLE_EDGE);
    let bevel = scaled_points(points, cx, cy, 0.965);
    canvas.poly_vgrad(&bevel, NAV_BEVEL_TOP, NAV_BEVEL_BOTTOM);
    let face = scaled_points(points, cx, cy, 0.925);
    canvas.poly_vgrad(&face, PURPLE_TOP, PURPLE_BOTTOM);
}

/// Half-width profile of an egg-shaped key: `t` runs from the pointed tip (0)
/// to the rounded back (1).
fn egg_profile(t: f32) -> f32 {
    const TIP: f32 = 0.6;
    if t <= TIP {
        (std::f32::consts::FRAC_PI_2 * t / TIP)
            .sin()
            .max(0.0)
            .sqrt()
    } else {
        let u = (t - TIP) / (1.0 - TIP);
        (1.0 - u.powi(4)).max(0.0).sqrt()
    }
}

fn egg_points(
    cx: i32,
    cy: i32,
    half_wid: i32,
    half_len: i32,
    direction: (i32, i32),
) -> Vec<(i32, i32)> {
    let (dx, dy) = (direction.0 as f32, direction.1 as f32);
    let (px, py) = (-dy, dx);
    let steps = 72;
    let mut first = Vec::with_capacity(steps + 1);
    let mut second = Vec::with_capacity(steps + 1);
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let along = half_len as f32 * (1.0 - 2.0 * t);
        let wide = half_wid as f32 * egg_profile(t);
        let bx = cx as f32 + along * dx;
        let by = cy as f32 + along * dy;
        first.push(((bx + wide * px) as i32, (by + wide * py) as i32));
        second.push(((bx - wide * px) as i32, (by - wide * py) as i32));
    }
    second.reverse();
    first.extend(second);
    first
}

/// Purple egg-shaped navigation key with a light bevel ring.
fn egg_key(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    half_wid: i32,
    half_len: i32,
    direction: (i32, i32),
) {
    let shadow = egg_points(cx, cy + 5, half_wid, half_len, direction);
    canvas.poly(&shadow, 0x00B6_B6C0);
    let outer = egg_points(cx, cy, half_wid, half_len, direction);
    canvas.poly(&outer, NAV_EDGE);
    let bevel = egg_points(cx, cy, half_wid - 3, half_len - 3, direction);
    canvas.poly_vgrad(&bevel, NAV_BEVEL_TOP, NAV_BEVEL_BOTTOM);
    let face = egg_points(cx, cy, half_wid - 7, half_len - 7, direction);
    canvas.poly_vgrad(&face, NAV_TOP, NAV_BOTTOM);
}

/// White navigation arrow: an isosceles triangle pointing along `direction`,
/// with `along` the extent in the pointing direction and `across` its base.
fn nav_arrow(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    across: i32,
    along: i32,
    direction: (i32, i32),
    color: u32,
) {
    let (dx, dy) = direction;
    let tip = (cx + dx * along / 2, cy + dy * along / 2);
    let base_x = cx - dx * along / 2;
    let base_y = cy - dy * along / 2;
    let (px, py) = (-dy, dx);
    let spread = across / 2;
    canvas.poly(
        &[
            tip,
            (base_x + px * spread, base_y + py * spread),
            (base_x - px * spread, base_y - py * spread),
        ],
        color,
    );
}

#[cfg(test)]
mod tests {
    /// Every cap row keeps a gap between neighbouring keys.
    #[test]
    fn key_rows_keep_a_gap_between_keys() {
        let rows: [(&[i32], i32); 3] = [
            (
                &[160, 344, 528, 714, 896, 1081, 1264, 1446, 1629, 1811],
                154,
            ),
            (&[161, 345, 527, 710, 892, 1070, 1252, 1432, 1612], 154),
            (&[350, 535, 724, 914, 1104, 1292, 1483], 158),
        ];
        for (row, width) in rows {
            for pair in row.windows(2) {
                let gap = pair[1] - pair[0] - width;
                assert!(
                    gap >= 16,
                    "keys of {width} px on a {} px pitch leave only {gap} px",
                    pair[1] - pair[0]
                );
            }
        }
    }

    /// The maths legends sit in the gap between the QWERTY and home rows.
    #[test]
    fn maths_legends_sit_between_the_letter_rows() {
        let q_bottom = 1799 + 118 / 2;
        let home_top = 1967 - 118 / 2;
        assert!(1900 > q_bottom && 1900 < home_top);
    }
}
