//! Code-drawn BBK 9388 shell.
//!
//! Coordinates are in the 1073x1466 source space of `res/9388.png` and were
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

const ORANGE_TOP: u32 = 0x00FD_8220;
const ORANGE_BOTTOM: u32 = 0x00F2_5A02;
const ORANGE_EDGE: u32 = 0x00A8_3602;

const PANEL_TOP: u32 = 0x00ED_EDF0;
const PANEL_BOTTOM: u32 = 0x00DC_DCE0;
const PANEL_EDGE: u32 = 0x00B4_B4BA;

const SLOT_FACE: u32 = 0x00CF_CFD3;
const SLOT_INNER: u32 = 0x00BD_BDC2;

const BEZEL: u32 = 0x002D_2D2E;
const BEZEL_EDGE: u32 = 0x0008_0808;

// The reference render draws a near-square glass even though the panel the
// firmware drives is 240x320; the glass rectangle below follows the photo.
const GLASS_TOP: u32 = 0x007D_8D81;
const GLASS_BOTTOM: u32 = 0x009B_B0A2;

const PAD_EDGE: u32 = 0x004A_4A4C;
const PAD_TOP: u32 = 0x00A0_A2A4;
const PAD_BOTTOM: u32 = 0x0083_8688;
const ARROW: u32 = 0x0028_282A;

const CENTRE_EDGE: u32 = 0x00A8_3C02;
const CENTRE_TOP: u32 = 0x00FD_7A16;
const CENTRE_BOTTOM: u32 = 0x00EE_5B02;

const KEY_FACE_TOP: u32 = 0x00F2_F2F4;
const KEY_FACE_BOTTOM: u32 = 0x00DE_DEE2;
const KEY_EDGE: u32 = 0x004E_4E52;
const INK: u32 = 0x001A_1A1C;

const SZ_LABEL: u8 = 36;

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// The orange silhouette inside the 1073x1466 source space.
pub(super) const BODY: Rect = Rect {
    x: 6,
    y: 4,
    width: 1060,
    height: 1440,
};
const BODY_CORNER: usize = 90;

/// The white face plate inset inside the bumper.
const PANEL: Rect = Rect {
    x: 86,
    y: 10,
    width: 900,
    height: 1378,
};
const PANEL_CORNER: usize = 55;

/// Small white tongue at the bottom centre of the bumper.
const PANEL_TAB: Rect = Rect {
    x: 397,
    y: 1368,
    width: 278,
    height: 46,
};

/// Recessed slots across the top of the face.
const SLOT_LEFT: Rect = Rect {
    x: 160,
    y: 48,
    width: 210,
    height: 26,
};
const SLOT_RIGHT: Rect = Rect {
    x: 715,
    y: 48,
    width: 210,
    height: 26,
};

/// Dark bezel and the colour glass, both measured from the reference.
const BEZEL_RECT: Rect = Rect {
    x: 135,
    y: 156,
    width: 803,
    height: 838,
};
pub(super) const GLASS: Rect = Rect {
    x: 152,
    y: 174,
    width: 769,
    height: 803,
};

/// Directional pad: silver rounded square carrying four arrows around an
/// orange confirm key.
const PAD: Rect = Rect {
    x: 405,
    y: 1071,
    width: 262,
    height: 265,
};
const PAD_INNER: Rect = Rect {
    x: 414,
    y: 1080,
    width: 244,
    height: 247,
};
const PAD_CENTRE: (i32, i32) = (536, 1193);
const CENTRE_BUTTON: Rect = Rect {
    x: 486,
    y: 1158,
    width: 100,
    height: 70,
};

/// The two labelled keys flanking the pad.
const EXIT_BUTTON: Rect = Rect {
    x: 197,
    y: 1154,
    width: 170,
    height: 90,
};
const CONFIRM_BUTTON: Rect = Rect {
    x: 690,
    y: 1148,
    width: 185,
    height: 95,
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
    add_key_code(&mut keys, BbkKey::Up, CODE_UP, pad_x, pad_y - 81, 46, 56);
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
        pad_x - 84,
        pad_y,
        56,
        46,
    );
    add_key_code(
        &mut keys,
        BbkKey::Right,
        CODE_RIGHT,
        pad_x + 84,
        pad_y,
        56,
        46,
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
    add_key_code(&mut keys, BbkKey::OnOff, CODE_POWER, 860, 30, 180, 50);
    keys
}

fn draw_body(canvas: &mut Canvas) {
    canvas.rounded_vgrad(BODY, BODY_CORNER, ORANGE_TOP, ORANGE_BOTTOM);
    canvas.rounded_ring(BODY, BODY_CORNER, 2, ORANGE_EDGE);
    canvas.rounded_vgrad(PANEL, PANEL_CORNER, PANEL_TOP, PANEL_BOTTOM);
    canvas.rounded_ring(PANEL, PANEL_CORNER, 2, PANEL_EDGE);
    // The tongue merges into the face plate, so only its lower edge is lined.
    canvas.rounded_vgrad(PANEL_TAB, 18, PANEL_TOP, PANEL_BOTTOM);
    canvas.rounded_ring(PANEL_TAB, 18, 2, PANEL_EDGE);

    for slot in [SLOT_LEFT, SLOT_RIGHT] {
        canvas.rounded(slot, 13, SLOT_INNER);
        let inner = Rect {
            x: slot.x + 3,
            y: slot.y + 3,
            width: slot.width - 6,
            height: slot.height - 7,
        };
        canvas.rounded(inner, 10, SLOT_FACE);
    }
}

fn draw_screen(canvas: &mut Canvas) {
    canvas.rounded(BEZEL_RECT, 20, BEZEL);
    canvas.rounded_ring(BEZEL_RECT, 20, 2, BEZEL_EDGE);
    canvas.rounded_vgrad(GLASS, 8, GLASS_TOP, GLASS_BOTTOM);
}

fn draw_pad(canvas: &mut Canvas) {
    canvas.rounded(PAD, 28, PAD_EDGE);
    canvas.rounded_vgrad(PAD_INNER, 22, PAD_TOP, PAD_BOTTOM);

    let (cx, cy) = PAD_CENTRE;
    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        canvas.triangle(cx + dx * 81, cy + dy * 81, 22, (dx, dy), ARROW);
    }

    canvas.rounded(CENTRE_BUTTON, 24, CENTRE_EDGE);
    let inner = Rect {
        x: CENTRE_BUTTON.x + 2,
        y: CENTRE_BUTTON.y + 2,
        width: CENTRE_BUTTON.width - 4,
        height: CENTRE_BUTTON.height - 4,
    };
    canvas.rounded_vgrad(inner, 22, CENTRE_TOP, CENTRE_BOTTOM);
}

fn draw_labelled_keys(canvas: &mut Canvas) {
    for (rect, label) in [(EXIT_BUTTON, "退出"), (CONFIRM_BUTTON, "确认")] {
        canvas.rounded_vgrad(rect, 16, KEY_FACE_TOP, KEY_FACE_BOTTOM);
        canvas.rounded_ring(rect, 16, 2, KEY_EDGE);
        canvas.text_centered(
            label,
            rect.x as i32 + rect.width as i32 / 2,
            rect.y as i32 + rect.height as i32 / 2,
            SZ_LABEL,
            INK,
        );
    }
}
