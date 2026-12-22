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
    x: 3,
    y: 4,
    width: 976,
    height: 1536,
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
const RAIL_TOP: u32 = 0x0039_3B3F;
const RAIL_BOTTOM: u32 = 0x0028_292C;
const BEZEL: u32 = 0x003A_3D42;
const BEZEL_EDGE: u32 = 0x0022_242A;
const GLASS_TOP: u32 = 0x009A_A8A3;
const GLASS_BOTTOM: u32 = 0x0097_A5A0;
const BRAND: u32 = 0x003A_3C40;
const INK: u32 = 0x0048_4A50;

const SILVER: Cap = Cap::new(0x00EC_EDF0, 0x00C4_C6CB, 0x007C_7E84, 0x002A_2C32);
const DARK: Cap = Cap::new(0x005A_5B60, 0x002C_2D31, 0x00E4_E5E7, 0x00F0_F0F2);

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 64, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Black side rails.
    for x in [16, 912] {
        canvas.rounded_vgrad(
            Rect {
                x,
                y: 50,
                width: 52,
                height: 1431,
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
            x: 138,
            y: 188,
            width: 712,
            height: 884,
        },
        12,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        12,
        GLASS_TOP,
        GLASS_BOTTOM,
    );
    canvas.text_centered_bold_stretched("步步高", 440, 74, 62, BRAND, 0.2, 1.35, 3, 2);
    kit::text(canvas, "MIC", 770, 44, 14, INK);
    canvas.ellipse(770, 78, 5, 5, 0x0028_2A2E);
    canvas.ellipse(770, 96, 5, 5, 0x0028_2A2E);

    // Four-way cluster between the two oblong side keys.
    for (code, x, y, w, h) in [
        (BbkKey::Up, 478, 1180, 116, 70),
        (BbkKey::Down, 478, 1338, 116, 70),
        (BbkKey::Left, 365, 1262, 136, 80),
        (BbkKey::Right, 595, 1262, 136, 80),
    ] {
        kit::key(canvas, &mut keys, code, x, y, w, h, -1, &SILVER, "", 20);
    }
    canvas.triangle(478, 1180, 18, (0, -1), INK);
    canvas.triangle(478, 1338, 18, (0, 1), INK);
    canvas.triangle(365, 1262, 18, (-1, 0), INK);
    canvas.triangle(595, 1262, 18, (1, 0), INK);

    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        204,
        1269,
        164,
        84,
        -1,
        &DARK,
        "",
        20,
    );
    canvas.ellipse_ring(204, 1269, 30, 20, 4, 0x00F0_F0F2);
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        778,
        1269,
        161,
        84,
        -1,
        &DARK,
        "",
        20,
    );
    canvas.triangle(778, 1269, 16, (1, 0), 0x00F0_F0F2);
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
