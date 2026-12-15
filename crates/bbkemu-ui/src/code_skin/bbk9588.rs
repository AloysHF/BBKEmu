//! Code-drawn BBK 9588 shell.
//!
//! Coordinates are expressed in the 1086x1448 source space of the reference
//! photograph and were measured from it. The 9588 is a white slab with a pair
//! of orange grips down its sides, a portrait 240x320 colour panel under a
//! dark bezel that carries the eebbk.com wordmark, and three controls
//! underneath: two curved shoulder caps either side of an orange-ringed
//! directional pad.
//!
//! The key codes handed back here are the `bbkemu_core::bbk9588::soc::Key`
//! discriminants, so a frontend can feed `Machine::set_key` straight from a
//! click.

use bbkemu_core::bbk9588::soc::Key;
use bbkemu_core::input::BbkKey;

use super::{add_key_code, Canvas, KeyRegion, Rect};

/// Stable id shared with the 9588 machine.
pub(super) const MODEL_ID: &str = "9588";

// ---------------------------------------------------------------------------
// Palette (sampled from the reference photograph)
// ---------------------------------------------------------------------------

const BODY_TOP: u32 = 0x00E3_E4EB;
const BODY_BOTTOM: u32 = 0x00CF_D1D9;
const BODY_EDGE: u32 = 0x00B9_BAC0;

const ORANGE_TOP: u32 = 0x00FD_5F20;
const ORANGE_BOTTOM: u32 = 0x00EF_4402;
const ORANGE_EDGE: u32 = 0x00A8_2E02;

const BEZEL: u32 = 0x0014_1416;
const BEZEL_EDGE: u32 = 0x0000_0000;
const HEADER: u32 = 0x0010_1012;
const WORDMARK: u32 = 0x00AB_ACB3;

const GLASS_TOP: u32 = 0x006C_7A76;
const GLASS_BOTTOM: u32 = 0x005E_7070;

const LOGO: u32 = 0x0073_747A;
const MIC_HOLE: u32 = 0x002A_2A2E;

const CAP_TOP: u32 = 0x00F2_F2F6;
const CAP_BOTTOM: u32 = 0x00DE_DFE4;
const CAP_EDGE: u32 = 0x00B0_B0B7;

const ARROW: u32 = 0x006A_6A6F;
const CENTRE_TOP: u32 = 0x00F7_F7FA;
const CENTRE_BOTTOM: u32 = 0x00E4_E5EC;

// Text sizes, calibrated against the ink heights on the photograph.
const SZ_LOGO: u8 = 62;
const SZ_WORDMARK: u8 = 34;
// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// The device silhouette inside the 1086x1448 source space.
pub(super) const BODY: Rect = Rect {
    x: 88,
    y: 12,
    width: 918,
    height: 1424,
};

const CORNER: usize = 118;

/// Orange grip down the left edge; the right one mirrors it.
const GRIP_LEFT: Rect = Rect {
    x: 107,
    y: 96,
    width: 36,
    height: 1256,
};
const GRIP_RIGHT: Rect = Rect {
    x: 941,
    y: 96,
    width: 36,
    height: 1256,
};

/// Dark bezel around the panel, and the wordmark band across its top. The
/// frame is only about 15 px wide; the band is what makes the top look thick.
const BEZEL_RECT: Rect = Rect {
    x: 226,
    y: 187,
    width: 626,
    height: 841,
};
const HEADER_RECT: Rect = Rect {
    x: 226,
    y: 187,
    width: 626,
    height: 70,
};

/// The panel glass itself.
pub(super) const GLASS: Rect = Rect {
    x: 240,
    y: 257,
    width: 598,
    height: 754,
};

/// Microphone hole near the top right, above the bezel: centre and radii.
const MIC_CENTRE: (i32, i32) = (787, 85);
const MIC_RADII: (i32, i32) = (23, 10);

/// Directional pad: outer orange ring, white plate, raised centre.
const DPAD_CENTRE: (i32, i32) = (539, 1205);
const DPAD_OUTER: i32 = 135;
const DPAD_RING: i32 = 20;
const DPAD_CENTRE_RADIUS: i32 = 62;

/// Shoulder caps either side of the pad.
const CAP_LEFT_CENTRE: (i32, i32) = (281, 1197);
const CAP_RIGHT_CENTRE: (i32, i32) = (811, 1197);
const CAP_SIZE: (i32, i32) = (140, 156);

// Key codes, taken from `bbkemu_core::bbk9588::soc::Key` so a click on the
// shell feeds the machine's own key table without a second mapping.
const CODE_POWER: u8 = Key::Power as u8;
const CODE_OK: u8 = Key::Ok as u8;
const CODE_CANCEL: u8 = Key::Cancel as u8;
const CODE_LEFT: u8 = Key::Left as u8;
const CODE_DOWN: u8 = Key::Down as u8;
const CODE_RIGHT: u8 = Key::Right as u8;
const CODE_UP: u8 = Key::Up as u8;

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Draw the 9588 shell, returning the clickable key regions.
pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    draw_body(canvas);
    draw_screen(canvas);
    draw_pad(canvas);
    draw_caps(canvas);
    draw_markings(canvas);

    let mut keys = Vec::new();
    let (pad_x, pad_y) = DPAD_CENTRE;
    // The pad's arms are narrow triangles near the ring, so their hit boxes sit
    // between the centre boss and the ring rather than across the whole face.
    add_key_code(&mut keys, BbkKey::Up, CODE_UP, pad_x, pad_y - 96, 78, 62);
    add_key_code(
        &mut keys,
        BbkKey::Down,
        CODE_DOWN,
        pad_x,
        pad_y + 96,
        78,
        62,
    );
    add_key_code(
        &mut keys,
        BbkKey::Left,
        CODE_LEFT,
        pad_x - 96,
        pad_y,
        62,
        78,
    );
    add_key_code(
        &mut keys,
        BbkKey::Right,
        CODE_RIGHT,
        pad_x + 96,
        pad_y,
        62,
        78,
    );
    add_key_code(
        &mut keys,
        BbkKey::Exit,
        CODE_CANCEL,
        CAP_LEFT_CENTRE.0,
        CAP_LEFT_CENTRE.1,
        CAP_SIZE.0,
        CAP_SIZE.1,
    );
    add_key_code(
        &mut keys,
        BbkKey::Enter,
        CODE_OK,
        CAP_RIGHT_CENTRE.0,
        CAP_RIGHT_CENTRE.1,
        CAP_SIZE.0,
        CAP_SIZE.1,
    );
    // The power switch is a slide on the top edge and is not visible from the
    // front, so its hit box is the top strip of the body beside the mic hole.
    add_key_code(&mut keys, BbkKey::OnOff, CODE_POWER, 860, 60, 180, 60);
    keys
}

fn draw_body(canvas: &mut Canvas) {
    canvas.rounded_vgrad(BODY, CORNER, BODY_TOP, BODY_BOTTOM);
    canvas.rounded_ring(BODY, CORNER, 2, BODY_EDGE);
    canvas.rounded_vgrad(GRIP_LEFT, 18, ORANGE_TOP, ORANGE_BOTTOM);
    canvas.rounded_ring(GRIP_LEFT, 18, 2, ORANGE_EDGE);
    canvas.rounded_vgrad(GRIP_RIGHT, 18, ORANGE_TOP, ORANGE_BOTTOM);
    canvas.rounded_ring(GRIP_RIGHT, 18, 2, ORANGE_EDGE);
}

fn draw_screen(canvas: &mut Canvas) {
    canvas.rounded(BEZEL_RECT, 16, BEZEL);
    canvas.rounded_ring(BEZEL_RECT, 16, 2, BEZEL_EDGE);
    canvas.fill(HEADER_RECT, HEADER);
    canvas.text_centered(
        "www.eebbk.com",
        (HEADER_RECT.x + HEADER_RECT.width / 2) as i32,
        (HEADER_RECT.y + HEADER_RECT.height / 2) as i32,
        SZ_WORDMARK,
        WORDMARK,
    );
    canvas.rounded_vgrad(GLASS, 4, GLASS_TOP, GLASS_BOTTOM);
}

/// The pad: an orange ring around a white plate carrying four arrows and a
/// raised centre boss.
fn draw_pad(canvas: &mut Canvas) {
    let (cx, cy) = DPAD_CENTRE;
    canvas.ellipse(cx, cy, DPAD_OUTER, DPAD_OUTER, ORANGE_BOTTOM);
    canvas.ellipse_vgrad(
        cx,
        cy,
        DPAD_OUTER - 2,
        DPAD_OUTER - 2,
        ORANGE_TOP,
        ORANGE_BOTTOM,
    );
    let plate = DPAD_OUTER - DPAD_RING;
    canvas.ellipse(cx, cy, plate + 1, plate + 1, CAP_EDGE);
    canvas.ellipse_vgrad(cx, cy, plate, plate, CAP_TOP, CAP_BOTTOM);

    for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
        canvas.triangle(cx + dx * 92, cy + dy * 92, 22, (dx, dy), ARROW);
    }

    canvas.ellipse(
        cx,
        cy,
        DPAD_CENTRE_RADIUS + 1,
        DPAD_CENTRE_RADIUS + 1,
        CAP_EDGE,
    );
    canvas.ellipse_vgrad(
        cx,
        cy,
        DPAD_CENTRE_RADIUS,
        DPAD_CENTRE_RADIUS,
        CENTRE_TOP,
        CENTRE_BOTTOM,
    );
}

/// The two shoulder caps, each carrying a U-turn return arrow.
fn draw_caps(canvas: &mut Canvas) {
    // The left cap prints its arrow head on the upper run, the right cap on the
    // lower one; both hooks curl down on the cap's outer side.
    for (centre, head_on_top) in [(CAP_LEFT_CENTRE, true), (CAP_RIGHT_CENTRE, false)] {
        let (cx, cy) = centre;
        let (w, h) = CAP_SIZE;
        canvas.ellipse(cx, cy, w / 2 + 1, h / 2 + 1, CAP_EDGE);
        canvas.ellipse_vgrad(cx, cy, w / 2, h / 2, CAP_TOP, CAP_BOTTOM);
        draw_return_arrow(canvas, cx, cy, head_on_top);
    }
}

/// A squared-off U-turn: two runs joined by a hook, with one run carrying the
/// arrow head, the way the photograph's caps are printed. Drawn as filled
/// polygons so the ink stays solid instead of building up from blended dabs.
fn draw_return_arrow(canvas: &mut Canvas, cx: i32, cy: i32, head_on_top: bool) {
    let (half, reach) = (6, 17);
    let (top, bottom) = (cy - 11, cy + 21);
    let (left, right) = (cx - 30, cx + reach);
    canvas.poly(
        &[
            (left, top - half),
            (right + half, top - half),
            (right + half, bottom + half),
            (left, bottom + half),
            (left, bottom - half),
            (right - half, bottom - half),
            (right - half, top + half),
            (left, top + half),
        ],
        ARROW,
    );
    let head_y = if head_on_top { top } else { bottom };
    canvas.poly(
        &[
            (left - 13, head_y),
            (left + 5, head_y - 15),
            (left + 5, head_y + 15),
        ],
        ARROW,
    );
}

/// The brand wordmark and the microphone hole.
fn draw_markings(canvas: &mut Canvas) {
    // The silk-screened wordmark is a slanted bold face on the photograph.
    canvas.text_centered_sheared("步步高", 539, 74, SZ_LOGO, LOGO, 0.16);
    canvas.ellipse(
        MIC_CENTRE.0,
        MIC_CENTRE.1,
        MIC_RADII.0,
        MIC_RADII.1,
        MIC_HOLE,
    );
}
