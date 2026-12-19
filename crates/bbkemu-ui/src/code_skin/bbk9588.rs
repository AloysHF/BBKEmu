//! Code-drawn BBK 9588 shell.
//!
//! Coordinates are expressed in the 1804x2824 source space of the reference
//! photograph and were measured from it. The 9588 is a white slab with a pair
//! of orange grips down its sides, a portrait 240x320 colour panel under a
//! dark bezel that carries the eebbk.com wordmark, and three controls
//! underneath: two D-shaped shoulder caps either side of an orange-ringed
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

const BODY_TOP: u32 = 0x00E3_E4EA;
const BODY_BOTTOM: u32 = 0x00D6_D7DE;
const BODY_EDGE: u32 = 0x00AE_AFB4;

const ORANGE_TOP: u32 = 0x00F7_4B10;
const ORANGE_BOTTOM: u32 = 0x00E8_4204;
const ORANGE_EDGE: u32 = 0x00A8_3308;

const BEZEL: u32 = 0x0016_1717;
const BEZEL_EDGE: u32 = 0x0000_0000;
const WORDMARK: u32 = 0x00D8_D8DA;

const GLASS_TOP: u32 = 0x006F_807A;
const GLASS_BOTTOM: u32 = 0x005E_6E6B;

const LOGO: u32 = 0x0034_363C;
const MIC_HOLE: u32 = 0x002A_2223;

const CAP_TOP: u32 = 0x00E9_EAEF;
const CAP_BOTTOM: u32 = 0x00DA_DBE2;
const CAP_EDGE: u32 = 0x0025_211E;

const RING_EDGE: u32 = 0x0088_1C04;
const PLATE_TOP: u32 = 0x00EC_EDF2;
const PLATE_BOTTOM: u32 = 0x00DF_E0E7;
const CENTRE_EDGE: u32 = 0x00DC_DDE3;
const CENTRE_TOP: u32 = 0x00E8_E9EF;
const CENTRE_BOTTOM: u32 = 0x00E1_E2E9;
const ARROW: u32 = 0x0071_7277;

// Text sizes, calibrated against the ink heights on the photograph, and the
// horizontal stretch that matches the printed ink widths.
const SZ_LOGO: u8 = 104;
const STRETCH_LOGO: f32 = 1.65;
const SZ_WORDMARK: u8 = 78;
const STRETCH_WORDMARK: f32 = 1.22;

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// The device silhouette inside the 1804x2824 source space.
pub(super) const BODY: Rect = Rect {
    x: 2,
    y: 2,
    width: 1802,
    height: 2820,
};

const CORNER: usize = 230;

/// Orange grip down the left edge; the right one mirrors it.
const GRIP_LEFT: Rect = Rect {
    x: 36,
    y: 155,
    width: 68,
    height: 2550,
};
const GRIP_RIGHT: Rect = Rect {
    x: 1701,
    y: 155,
    width: 68,
    height: 2550,
};

/// Dark bezel around the panel. Its top band carries the wordmark; the frame
/// is about 28 px wide on the sides and 45 px along the bottom.
const BEZEL_RECT: Rect = Rect {
    x: 272,
    y: 338,
    width: 1255,
    height: 1686,
};

/// The panel glass itself.
pub(super) const GLASS: Rect = Rect {
    x: 300,
    y: 478,
    width: 1196,
    height: 1508,
};

/// Microphone hole near the top right, above the bezel: centre and radii.
const MIC_CENTRE: (i32, i32) = (1389, 120);
const MIC_RADII: (i32, i32) = (32, 11);

/// Directional pad: outer orange ring, white plate, raised centre.
const DPAD_CENTRE: (i32, i32) = (898, 2383);
const DPAD_OUTER: i32 = 277;
const DPAD_INNER: i32 = 241;
const DPAD_CENTRE_RADIUS: i32 = 130;

/// Shoulder caps either side of the pad. Each is a D: a flat edge on the
/// outside of the device and a semicircular arc facing the pad.
const CAP_LEFT: Rect = Rect {
    x: 235,
    y: 2224,
    width: 263,
    height: 316,
};
const CAP_RIGHT: Rect = Rect {
    x: 1300,
    y: 2227,
    width: 260,
    height: 315,
};
/// Corner radius where the flat edge meets the cap's top and bottom runs.
const CAP_CORNER: usize = 48;
/// Width of the printed outline around each cap.
const CAP_EDGE_WIDTH: usize = 5;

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
    // The pad's arms are narrow triangles between the centre boss and the
    // ring, so their hit boxes sit on the arrow itself.
    add_key_code(&mut keys, BbkKey::Up, CODE_UP, pad_x, pad_y - 159, 90, 90);
    add_key_code(
        &mut keys,
        BbkKey::Down,
        CODE_DOWN,
        pad_x,
        pad_y + 159,
        90,
        90,
    );
    add_key_code(
        &mut keys,
        BbkKey::Left,
        CODE_LEFT,
        pad_x - 159,
        pad_y,
        90,
        90,
    );
    add_key_code(
        &mut keys,
        BbkKey::Right,
        CODE_RIGHT,
        pad_x + 159,
        pad_y,
        90,
        90,
    );
    add_key_code(
        &mut keys,
        BbkKey::Exit,
        CODE_CANCEL,
        (CAP_LEFT.x + CAP_LEFT.width / 2) as i32,
        (CAP_LEFT.y + CAP_LEFT.height / 2) as i32,
        CAP_LEFT.width as i32,
        CAP_LEFT.height as i32,
    );
    add_key_code(
        &mut keys,
        BbkKey::Enter,
        CODE_OK,
        (CAP_RIGHT.x + CAP_RIGHT.width / 2) as i32,
        (CAP_RIGHT.y + CAP_RIGHT.height / 2) as i32,
        CAP_RIGHT.width as i32,
        CAP_RIGHT.height as i32,
    );
    // The power switch is a slide on the top edge and is not visible from the
    // front, so its hit box is the top strip of the body beside the mic hole.
    add_key_code(&mut keys, BbkKey::OnOff, CODE_POWER, 1516, 96, 350, 118);
    keys
}

fn draw_body(canvas: &mut Canvas) {
    canvas.rounded_vgrad(BODY, CORNER, BODY_TOP, BODY_BOTTOM);
    canvas.rounded_ring(BODY, CORNER, 3, BODY_EDGE);
    canvas.rounded_vgrad(GRIP_LEFT, 34, ORANGE_TOP, ORANGE_BOTTOM);
    canvas.rounded_ring(GRIP_LEFT, 34, 2, ORANGE_EDGE);
    canvas.rounded_vgrad(GRIP_RIGHT, 34, ORANGE_TOP, ORANGE_BOTTOM);
    canvas.rounded_ring(GRIP_RIGHT, 34, 2, ORANGE_EDGE);
}

fn draw_screen(canvas: &mut Canvas) {
    // The whole bezel is one near-black plate; the wordmark band is not a
    // separate colour, only a taller run of the same plastic above the glass.
    canvas.rounded(BEZEL_RECT, 28, BEZEL);
    canvas.rounded_ring(BEZEL_RECT, 28, 3, BEZEL_EDGE);
    canvas.text_centered_stretched(
        "www.eebbk.com",
        898,
        400,
        SZ_WORDMARK,
        WORDMARK,
        0.0,
        STRETCH_WORDMARK,
    );
    canvas.rounded_vgrad(GLASS, 12, GLASS_TOP, GLASS_BOTTOM);
}

/// The pad: an orange ring around a white plate carrying four arrows and a
/// raised centre boss.
fn draw_pad(canvas: &mut Canvas) {
    let (cx, cy) = DPAD_CENTRE;
    canvas.ellipse(cx, cy, DPAD_OUTER, DPAD_OUTER, ORANGE_EDGE);
    canvas.ellipse_vgrad(
        cx,
        cy,
        DPAD_OUTER - 3,
        DPAD_OUTER - 3,
        ORANGE_TOP,
        ORANGE_BOTTOM,
    );
    canvas.ellipse(cx, cy, DPAD_INNER + 1, DPAD_INNER + 1, RING_EDGE);
    canvas.ellipse_vgrad(cx, cy, DPAD_INNER, DPAD_INNER, PLATE_TOP, PLATE_BOTTOM);

    for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
        canvas.triangle(cx + dx * 150, cy + dy * 150, 40, (dx, dy), ARROW);
    }

    canvas.ellipse(
        cx,
        cy,
        DPAD_CENTRE_RADIUS + 1,
        DPAD_CENTRE_RADIUS + 1,
        CENTRE_EDGE,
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

/// The two D-shaped shoulder caps and the return arrows printed on them.
fn draw_caps(canvas: &mut Canvas) {
    draw_shoulder_cap(canvas, CAP_LEFT, true);
    draw_shoulder_cap(canvas, CAP_RIGHT, false);
    // Both arrows point left and hook on the right; the left cap prints its
    // arrow head on the upper run, the right cap on the lower one.
    draw_return_arrow(canvas, 286, 433, 2384, true);
    draw_return_arrow(canvas, 1382, 1510, 2385, false);
}

/// A shoulder cap: a rounded block on the outer side fused with a semicircular
/// arc facing the pad, painted with a dark outline around a pale face.
fn draw_shoulder_cap(canvas: &mut Canvas, rect: Rect, flat_left: bool) {
    canvas.poly(&cap_outline(rect, flat_left), CAP_EDGE);
    let inset = CAP_EDGE_WIDTH;
    let face = Rect {
        x: rect.x + inset,
        y: rect.y + inset,
        width: rect.width - inset * 2,
        height: rect.height - inset * 2,
    };
    canvas.poly_vgrad(&cap_outline(face, flat_left), CAP_TOP, CAP_BOTTOM);
}

/// Outline of a D-shaped cap: a block whose corners on the flat side are
/// rounded by `CAP_CORNER`, joined to a semicircle facing the pad.
fn cap_outline(rect: Rect, flat_left: bool) -> Vec<(i32, i32)> {
    let x0 = rect.x as i32;
    let y0 = rect.y as i32;
    let x1 = (rect.x + rect.width) as i32;
    let y1 = (rect.y + rect.height) as i32;
    let radius = rect.height as i32 / 2;
    let corner = (CAP_CORNER as i32)
        .min(rect.width as i32 / 2)
        .min(radius)
        .max(1);
    let cy = (y0 + y1) / 2;
    let arc_x = x1 - radius;
    let mut points = Vec::new();
    // Top-left corner, from the left edge up to the top edge.
    for step in 0..=4 {
        let angle = std::f32::consts::PI + step as f32 * (std::f32::consts::FRAC_PI_2 / 4.0);
        points.push((
            x0 + corner + (corner as f32 * angle.cos()) as i32,
            y0 + corner + (corner as f32 * angle.sin()) as i32,
        ));
    }
    // Semicircle facing the pad, from the top edge round to the bottom edge.
    let steps = 16;
    for step in 0..=steps {
        let angle =
            -std::f32::consts::FRAC_PI_2 + step as f32 * (std::f32::consts::PI / steps as f32);
        points.push((
            arc_x + (radius as f32 * angle.cos()) as i32,
            cy + (radius as f32 * angle.sin()) as i32,
        ));
    }
    // Bottom-left corner, from the bottom edge back up to the left edge.
    for step in 0..=4 {
        let angle = std::f32::consts::FRAC_PI_2 + step as f32 * (std::f32::consts::FRAC_PI_2 / 4.0);
        points.push((
            x0 + corner + (corner as f32 * angle.cos()) as i32,
            y1 - corner + (corner as f32 * angle.sin()) as i32,
        ));
    }
    if !flat_left {
        let mirror = x0 + x1;
        for point in &mut points {
            point.0 = mirror - point.0;
        }
    }
    points
}

/// A squared-off U-turn: two runs joined by a hooked end, with one run
/// carrying the arrow head, the way the photograph's caps are printed.
/// `tip_x` is the point of the arrow head, `hook_x` the outer edge of the
/// hook, and `cy` the middle of the U.
fn draw_return_arrow(canvas: &mut Canvas, tip_x: i32, hook_x: i32, cy: i32, head_on_top: bool) {
    let half = 12;
    let reach = 24;
    let head = 48;
    let outer = reach + half;
    let inner = reach - half;
    let hook_centre = hook_x - outer;
    let head_base = tip_x + head;
    let tail_x = tip_x + 6;

    // Trace the whole arrow as one simple outline: upper outer run, outer
    // hook, lower outer run, round tail, lower inner run, inner hook, upper
    // inner run and finally the arrow head. The polygon is mirrored vertically
    // for caps whose arrow head sits on the lower run.
    let mut points = Vec::new();
    let mut push = |x: i32, y: i32| points.push((x, y));
    push(head_base, cy - outer);
    for step in 0..=18 {
        let angle = -std::f32::consts::FRAC_PI_2 + step as f32 * (std::f32::consts::PI / 18.0);
        push(
            hook_centre + (outer as f32 * angle.cos()) as i32,
            cy + (outer as f32 * angle.sin()) as i32,
        );
    }
    push(tail_x, cy + outer);
    for step in 0..=12 {
        let angle = std::f32::consts::FRAC_PI_2 + step as f32 * (std::f32::consts::PI / 12.0);
        push(
            tail_x + (half as f32 * angle.cos()) as i32,
            cy + reach + (half as f32 * angle.sin()) as i32,
        );
    }
    push(hook_centre, cy + inner);
    for step in 0..=18 {
        let angle = std::f32::consts::FRAC_PI_2 - step as f32 * (std::f32::consts::PI / 18.0);
        push(
            hook_centre + (inner as f32 * angle.cos()) as i32,
            cy + (inner as f32 * angle.sin()) as i32,
        );
    }
    push(head_base, cy - inner);
    push(head_base, cy);
    push(tip_x, cy - reach);
    push(head_base, cy - reach - 24);
    push(head_base, cy - outer);

    if !head_on_top {
        for point in &mut points {
            point.1 = cy - (point.1 - cy);
        }
    }
    canvas.poly(&points, ARROW);
}

/// The brand wordmark and the microphone hole.
fn draw_markings(canvas: &mut Canvas) {
    // The silk-screened wordmark is a slanted, wide bold face on the photo.
    canvas.text_centered_stretched("步步高", 898, 112, SZ_LOGO, LOGO, 0.16, STRETCH_LOGO);
    canvas.ellipse(
        MIC_CENTRE.0,
        MIC_CENTRE.1,
        MIC_RADII.0,
        MIC_RADII.1,
        MIC_HOLE,
    );
}
