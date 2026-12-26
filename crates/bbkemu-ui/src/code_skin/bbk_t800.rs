//! Code-drawn BBK T800 point-reading pen shell.
//!
//! There is no reference photograph for this model in the repository, so the
//! shell is a clean studio rendering in its own source space: a white slab
//! with a 240x320 portrait colour panel, a five-way pad and the power key.
//! Key codes are `bbkemu_core::bbk9588::soc::Key` discriminants, matching the
//! way the point-reading board consumes panel keys.

use bbkemu_core::bbk9588::soc::Key;
use bbkemu_core::input::BbkKey;

use super::kit;
use super::{add_key_code, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1200, 1700);
pub(super) const DEVICE: Rect = Rect {
    x: 10,
    y: 10,
    width: 1180,
    height: 1680,
};
pub(super) const GLASS: Rect = Rect {
    x: 165,
    y: 155,
    width: 870,
    height: 1160,
};
pub(super) const COLOUR: bool = true;

const BODY_TOP: u32 = 0x00F5_F6F9;
const BODY_BOTTOM: u32 = 0x00DD_DFE6;
const BODY_EDGE: u32 = 0x00A4_A9B3;
const BEZEL: u32 = 0x0020_2328;
const BEZEL_EDGE: u32 = 0x0008_0A0D;
const GLASS_TOP: u32 = 0x0097_A9A0;
const GLASS_BOTTOM: u32 = 0x0087_9B92;
const INK: u32 = 0x0032_3640;
const CAP_TOP: u32 = 0x00F8_F9FB;
const CAP_BOTTOM: u32 = 0x00D3_D6DE;
const CAP_EDGE: u32 = 0x0075_7B87;
const ARROW: u32 = 0x0046_4B56;
const ORANGE: u32 = 0x00F4_6A14;

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 120, BODY_TOP, BODY_BOTTOM, BODY_EDGE);
    kit::text(canvas, "步步高", 600, 86, 54, INK);

    let bezel = Rect {
        x: 130,
        y: 120,
        width: 940,
        height: 1230,
    };
    kit::screen(
        canvas,
        bezel,
        64,
        BEZEL,
        BEZEL_EDGE,
        GLASS,
        40,
        GLASS_TOP,
        GLASS_BOTTOM,
    );

    // Five-way pad below the screen.
    let (pad_x, pad_y) = (390, 1480);
    canvas.ellipse_vgrad(pad_x, pad_y, 128, 128, CAP_TOP, CAP_BOTTOM);
    canvas.ellipse_ring(pad_x, pad_y, 128, 128, 6, CAP_EDGE);
    canvas.ellipse_vgrad(pad_x, pad_y, 52, 52, 0x00EA_ECF1, 0x00C9_CDD7);
    canvas.ellipse_ring(pad_x, pad_y, 52, 52, 4, CAP_EDGE);
    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        canvas.triangle(pad_x + dx * 90, pad_y + dy * 90, 18, (dx, dy), ARROW);
    }
    add_key_code(
        &mut keys,
        BbkKey::Up,
        Key::Up as u8,
        pad_x,
        pad_y - 90,
        88,
        84,
    );
    add_key_code(
        &mut keys,
        BbkKey::Down,
        Key::Down as u8,
        pad_x,
        pad_y + 90,
        88,
        84,
    );
    add_key_code(
        &mut keys,
        BbkKey::Left,
        Key::Left as u8,
        pad_x - 90,
        pad_y,
        84,
        88,
    );
    add_key_code(
        &mut keys,
        BbkKey::Right,
        Key::Right as u8,
        pad_x + 90,
        pad_y,
        84,
        88,
    );
    add_key_code(
        &mut keys,
        BbkKey::Enter,
        Key::Ok as u8,
        pad_x,
        pad_y,
        86,
        86,
    );

    // Exit key to the right of the pad.
    let cancel = Rect {
        x: 700,
        y: 1430,
        width: 260,
        height: 120,
    };
    canvas.rounded_vgrad(cancel, 60, 0x00FF_8A3A, ORANGE);
    canvas.rounded_ring(cancel, 60, 5, 0x00A8_4608);
    kit::text(canvas, "退出", 830, 1490, 52, 0x00FF_FFFF);
    add_key_code(
        &mut keys,
        BbkKey::Exit,
        Key::Cancel as u8,
        830,
        1490,
        260,
        120,
    );

    // Power key on the top edge.
    let power = Rect {
        x: 880,
        y: 42,
        width: 190,
        height: 78,
    };
    canvas.rounded_vgrad(power, 39, CAP_TOP, CAP_BOTTOM);
    canvas.rounded_ring(power, 39, 4, CAP_EDGE);
    kit::text(canvas, "开关", 975, 81, 34, INK);
    add_key_code(&mut keys, BbkKey::OnOff, Key::Power as u8, 975, 81, 190, 78);

    kit::text(canvas, "T800", 600, 1648, 44, 0x0072_7885);
    keys
}
