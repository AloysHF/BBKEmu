//! Code-drawn BBK 9288S shell.
//!
//! Coordinates are measured on res/9288S.png (982x1544): a white bar-type
//! colour dictionary with black side rails, a large portrait panel, and an
//! oval five-way cluster between two oblong side keys.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (982, 1544);
pub(super) const DEVICE: Rect = Rect {
    x: 6,
    y: 2,
    width: 970,
    height: 1540,
};
pub(super) const GLASS: Rect = Rect {
    x: 144,
    y: 192,
    width: 688,
    height: 868,
};
pub(super) const COLOUR: bool = true;

const BODY_TOP: u32 = 0x00F4_F4F6;
const BODY_BOTTOM: u32 = 0x00E2_E3E6;
const BODY_EDGE: u32 = 0x00B4_B6BB;
const RAIL_TOP: u32 = 0x0022_2428;
const RAIL_BOTTOM: u32 = 0x0011_1215;
const BEZEL: u32 = 0x003A_3D42;
const BEZEL_EDGE: u32 = 0x0022_242A;
const GLASS_TOP: u32 = 0x0070_7C77;
const GLASS_BOTTOM: u32 = 0x0061_6D68;
const BRAND: u32 = 0x003A_3C40;
const INK: u32 = 0x005A_5C62;

const SILVER: Cap = Cap::new(0x00EC_EDF0, 0x00C4_C6CB, 0x007C_7E84, 0x002A_2C32);

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 64, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Black side rails.
    for x in [0, 912] {
        canvas.rounded_vgrad(
            Rect {
                x,
                y: 60,
                width: 52,
                height: 1410,
            },
            26,
            RAIL_TOP,
            RAIL_BOTTOM,
        );
    }

    // Portrait panel.
    kit::screen(
        canvas,
        Rect {
            x: 126,
            y: 176,
            width: 724,
            height: 900,
        },
        24,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        12,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    canvas.text_centered_sheared("步步高", 480, 88, 62, BRAND, 0.2);
    kit::text(canvas, "MIC", 770, 44, 14, INK);
    canvas.ellipse(770, 78, 5, 5, 0x0028_2A2E);
    canvas.ellipse(770, 96, 5, 5, 0x0028_2A2E);

    // Oval navigation cluster and the two oblong side keys.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Up,
        478,
        1180,
        116,
        70,
        -1,
        &SILVER,
        "",
        20,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Down,
        478,
        1338,
        116,
        70,
        -1,
        &SILVER,
        "",
        20,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Left,
        365,
        1262,
        136,
        80,
        -1,
        &SILVER,
        "",
        20,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Right,
        595,
        1262,
        136,
        80,
        -1,
        &SILVER,
        "",
        20,
    );
    canvas.triangle(478, 1180, 18, (0, -1), INK);
    canvas.triangle(478, 1338, 18, (0, 1), INK);
    canvas.triangle(365, 1262, 18, (-1, 0), INK);
    canvas.triangle(595, 1262, 18, (1, 0), INK);

    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        185,
        1262,
        180,
        68,
        -1,
        &SILVER,
        "",
        20,
    );
    canvas.ellipse_ring(185, 1262, 30, 20, 4, INK);
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        795,
        1262,
        180,
        68,
        -1,
        &SILVER,
        "",
        20,
    );
    canvas.triangle(795, 1262, 16, (1, 0), INK);
    canvas.rounded(
        Rect {
            x: 420,
            y: 1488,
            width: 140,
            height: 18,
        },
        9,
        0x002A_2A2E,
    );
    keys
}
