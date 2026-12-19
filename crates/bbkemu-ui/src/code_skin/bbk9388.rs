//! Code-drawn BBK 9388 shell.
//!
//! Coordinates are in the 2122x2914 source space of `res/9388.png` and were
//! measured from it. The 9388 is a white slab inside a thick orange bumper,
//! with two recessed slots across the top, a dark-bezelled colour panel, and
//! a control cluster below it: a `退出` button, a `确认` button, and a square
//! directional pad whose centre is an orange confirm key.
//!
//! The key codes are the `bbkemu_core::bbk9588::soc::Key` discriminants - the
//! 9388 runs on the same JZ47x0 board as the 9588 - so a frontend can feed a
//! click straight to `Machine::key_down_code`.

use bbkemu_core::bbk9588::soc::Key;
use bbkemu_core::input::BbkKey;

use super::{add_key_code, Canvas, KeyRegion, Rect};

/// Stable id shared with the 9388 machine.
pub(super) const MODEL_ID: &str = "9388";

// ---------------------------------------------------------------------------
// Palette (sampled from res/9388.png)
// ---------------------------------------------------------------------------

const ORANGE_TOP: u32 = 0x00F97A1A;
const ORANGE_BOTTOM: u32 = 0x00EC_5E02;
const ORANGE_EDGE: u32 = 0x00A8_3602;

const PANEL_TOP: u32 = 0x00E6_E6E8;
const PANEL_BOTTOM: u32 = 0x00D8_D8DA;
const PANEL_EDGE: u32 = 0x00AE_AEB4;

const SLOT_FACE: u32 = 0x00C6_C6CA;
const SLOT_INNER: u32 = 0x00B0_B0B5;

const BEZEL: u32 = 0x002D_2D2E;
const BEZEL_EDGE: u32 = 0x0008_0808;

// The reference render draws a near-square glass even though the panel the
// firmware drives is 240x320; the glass rectangle below follows the photo.
const GLASS_TOP: u32 = 0x00A0_B5A6;
const GLASS_BOTTOM: u32 = 0x0095_ACA0;

const PAD_EDGE: u32 = 0x004A_4A4C;
const PAD_TOP: u32 = 0x00B0_B0B2;
const PAD_BOTTOM: u32 = 0x008C_8E90;
const ARROW: u32 = 0x0028_282A;

const CENTRE_EDGE: u32 = 0x00A8_3C02;
const CENTRE_TOP: u32 = 0x00F6_7A18;
const CENTRE_BOTTOM: u32 = 0x00E6_5A02;

const KEY_FACE_TOP: u32 = 0x00DC_DCDE;
const KEY_FACE_BOTTOM: u32 = 0x00C4_C4C8;
const KEY_EDGE: u32 = 0x004E_4E52;
const INK: u32 = 0x001A_1A1C;

const SZ_LABEL: u8 = 52;

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// The orange silhouette inside the 2122x2914 source space.
pub(super) const BODY: Rect = Rect {
    x: 2,
    y: 2,
    width: 2118,
    height: 2910,
};
const BODY_CORNER: usize = 180;

/// The white face plate inset inside the bumper.
const PANEL: Rect = Rect {
    x: 162,
    y: 4,
    width: 1801,
    height: 2778,
};
const PANEL_CORNER: usize = 110;

/// Small white tongue at the bottom centre of the bumper.
const PANEL_TAB: Rect = Rect {
    x: 790,
    y: 2700,
    width: 540,
    height: 92,
};

/// Recessed slots across the top of the face.
const SLOT_LEFT: Rect = Rect {
    x: 316,
    y: 96,
    width: 420,
    height: 52,
};
const SLOT_RIGHT: Rect = Rect {
    x: 1400,
    y: 96,
    width: 420,
    height: 52,
};

/// Dark bezel and the colour glass, both measured from the reference.
const BEZEL_RECT: Rect = Rect {
    x: 262,
    y: 306,
    width: 1600,
    height: 1676,
};
pub(super) const GLASS: Rect = Rect {
    x: 293,
    y: 341,
    width: 1537,
    height: 1605,
};

/// Directional pad: silver rounded square carrying four arrows around an
/// orange confirm key.
const PAD: Rect = Rect {
    x: 801,
    y: 2119,
    width: 518,
    height: 524,
};
const PAD_INNER: Rect = Rect {
    x: 818,
    y: 2136,
    width: 484,
    height: 490,
};
const PAD_CENTRE: (i32, i32) = (1060, 2371);
const CENTRE_BUTTON: Rect = Rect {
    x: 962,
    y: 2290,
    width: 198,
    height: 138,
};

/// The two labelled keys flanking the pad.
const EXIT_BUTTON: Rect = Rect {
    x: 384,
    y: 2300,
    width: 300,
    height: 180,
};
const CONFIRM_BUTTON: Rect = Rect {
    x: 1438,
    y: 2300,
    width: 300,
    height: 180,
};

// Key codes, taken from `bbkemu_core::bbk9588::soc::Key` so a click feeds the
// machine's own key table without a second mapping.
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

/// Draw the 9388 shell, returning its clickable key regions.
pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    draw_body(canvas);
    draw_screen(canvas);
    draw_pad(canvas);
    draw_labelled_keys(canvas);

    let mut keys = Vec::new();
    let (pad_x, pad_y) = PAD_CENTRE;
    add_key_code(&mut keys, BbkKey::Up, CODE_UP, pad_x, pad_y - 160, 92, 112);
    add_key_code(
        &mut keys,
        BbkKey::Down,
        CODE_DOWN,
        pad_x,
        pad_y + 81,
        46,
        56,
    );
    add_key_code(
        &mut keys,
        BbkKey::Left,
        CODE_LEFT,
        pad_x - 166,
        pad_y,
        112,
        92,
    );
    add_key_code(
        &mut keys,
        BbkKey::Right,
        CODE_RIGHT,
        pad_x + 166,
        pad_y,
        112,
        92,
    );
    // Both the labelled button and the orange centre are confirm keys.
    add_key_code(
        &mut keys,
        BbkKey::Enter,
        CODE_OK,
        CONFIRM_BUTTON.x as i32 + CONFIRM_BUTTON.width as i32 / 2,
        CONFIRM_BUTTON.y as i32 + CONFIRM_BUTTON.height as i32 / 2,
        CONFIRM_BUTTON.width as i32,
        CONFIRM_BUTTON.height as i32,
    );
    add_key_code(
        &mut keys,
        BbkKey::Enter,
        CODE_OK,
        CENTRE_BUTTON.x as i32 + CENTRE_BUTTON.width as i32 / 2,
        CENTRE_BUTTON.y as i32 + CENTRE_BUTTON.height as i32 / 2,
        CENTRE_BUTTON.width as i32,
        CENTRE_BUTTON.height as i32,
    );
    add_key_code(
        &mut keys,
        BbkKey::Exit,
        CODE_CANCEL,
        EXIT_BUTTON.x as i32 + EXIT_BUTTON.width as i32 / 2,
        EXIT_BUTTON.y as i32 + EXIT_BUTTON.height as i32 / 2,
        EXIT_BUTTON.width as i32,
        EXIT_BUTTON.height as i32,
    );
    // No front-facing power switch is visible; the slide is on the top edge,
    // so the top strip beside the slots is its hit box.
    add_key_code(&mut keys, BbkKey::OnOff, CODE_POWER, 1700, 60, 360, 100);
    keys
}

fn draw_body(canvas: &mut Canvas) {
    canvas.rounded_vgrad(BODY, BODY_CORNER, ORANGE_TOP, ORANGE_BOTTOM);
    canvas.rounded_ring(BODY, BODY_CORNER, 4, ORANGE_EDGE);
    canvas.rounded_vgrad(PANEL, PANEL_CORNER, PANEL_TOP, PANEL_BOTTOM);
    canvas.rounded_ring(PANEL, PANEL_CORNER, 4, PANEL_EDGE);
    // The tongue merges into the face plate, so only its lower edge is lined.
    canvas.rounded_vgrad(PANEL_TAB, 36, PANEL_TOP, PANEL_BOTTOM);
    canvas.rounded_ring(PANEL_TAB, 36, 4, PANEL_EDGE);

    for slot in [SLOT_LEFT, SLOT_RIGHT] {
        canvas.rounded(slot, 26, SLOT_INNER);
        let inner = Rect {
            x: slot.x + 3,
            y: slot.y + 3,
            width: slot.width - 6,
            height: slot.height - 7,
        };
        canvas.rounded(inner, 20, SLOT_FACE);
    }
}

fn draw_screen(canvas: &mut Canvas) {
    canvas.rounded(BEZEL_RECT, 40, BEZEL);
    canvas.rounded_ring(BEZEL_RECT, 40, 4, BEZEL_EDGE);
    canvas.rounded_vgrad(GLASS, 16, GLASS_TOP, GLASS_BOTTOM);
}

fn draw_pad(canvas: &mut Canvas) {
    canvas.rounded(PAD, 56, PAD_EDGE);
    canvas.rounded_vgrad(PAD_INNER, 44, PAD_TOP, PAD_BOTTOM);

    let (cx, cy) = PAD_CENTRE;
    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        canvas.triangle(cx + dx * 160, cy + dy * 160, 44, (dx, dy), ARROW);
    }

    canvas.rounded(CENTRE_BUTTON, 46, CENTRE_EDGE);
    let inner = Rect {
        x: CENTRE_BUTTON.x + 4,
        y: CENTRE_BUTTON.y + 4,
        width: CENTRE_BUTTON.width - 8,
        height: CENTRE_BUTTON.height - 8,
    };
    canvas.rounded_vgrad(inner, 42, CENTRE_TOP, CENTRE_BOTTOM);
}

fn draw_labelled_keys(canvas: &mut Canvas) {
    for (rect, label) in [(EXIT_BUTTON, "退出"), (CONFIRM_BUTTON, "确认")] {
        canvas.rounded_vgrad(rect, 32, KEY_FACE_TOP, KEY_FACE_BOTTOM);
        canvas.rounded_ring(rect, 32, 4, KEY_EDGE);
        canvas.text_centered(
            label,
            rect.x as i32 + rect.width as i32 / 2,
            rect.y as i32 + rect.height as i32 / 2,
            SZ_LABEL,
            INK,
        );
    }
}
