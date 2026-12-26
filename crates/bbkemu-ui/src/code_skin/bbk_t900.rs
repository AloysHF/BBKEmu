//! Code-drawn BBK T900 point-reading pen shell.
//!
//! A landscape studio rendering in its own source space: a white slab with a
//! 320x240 colour panel, a five-way pad, an exit key and the power key. Key
//! codes are `bbkemu_core::bbk9588::soc::Key` discriminants.

use bbkemu_core::bbk9588::soc::Key;
use bbkemu_core::input::BbkKey;

use super::kit;
use super::{add_key_code, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1800, 1300);
pub(super) const DEVICE: Rect = Rect {
    x: 10,
    y: 10,
    width: 1780,
    height: 1280,
};
pub(super) const GLASS: Rect = Rect {
    x: 180,
    y: 140,
    width: 1000,
    height: 750,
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

    let bezel = Rect {
        x: 145,
        y: 105,
        width: 1070,
        height: 820,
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

    kit::text(canvas, "步步高", 1500, 220, 58, INK);
    kit::text(canvas, "T900", 1500, 320, 46, 0x0072_7885);
    canvas.ellipse(1500, 520, 120, 120, 0x00C9_CDD7);
    canvas.ellipse_ring(1500, 520, 120, 120, 6, CAP_EDGE);
    for (offset, radius) in [(0, 86), (40, 66), (80, 46)] {
        canvas.ellipse(1500, 520, radius, radius, 0x0034_3841 + offset);
    }

    // Five-way pad under the panel.
    let (pad_x, pad_y) = (360, 1100);
    canvas.ellipse_vgrad(pad_x, pad_y, 132, 132, CAP_TOP, CAP_BOTTOM);
    canvas.ellipse_ring(pad_x, pad_y, 132, 132, 6, CAP_EDGE);
    canvas.ellipse_vgrad(pad_x, pad_y, 52, 52, 0x00EA_ECF1, 0x00C9_CDD7);
    canvas.ellipse_ring(pad_x, pad_y, 52, 52, 4, CAP_EDGE);
    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        canvas.triangle(pad_x + dx * 92, pad_y + dy * 92, 18, (dx, dy), ARROW);
    }
    add_key_code(
        &mut keys,
        BbkKey::Up,
        Key::Up as u8,
        pad_x,
        pad_y - 92,
        90,
        84,
    );
    add_key_code(
        &mut keys,
        BbkKey::Down,
        Key::Down as u8,
        pad_x,
        pad_y + 92,
        90,
        84,
    );
    add_key_code(
        &mut keys,
        BbkKey::Left,
        Key::Left as u8,
        pad_x - 92,
        pad_y,
        84,
        90,
    );
    add_key_code(
        &mut keys,
        BbkKey::Right,
        Key::Right as u8,
        pad_x + 92,
        pad_y,
        84,
        90,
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

    let cancel = Rect {
        x: 650,
        y: 1040,
        width: 260,
        height: 120,
    };
    canvas.rounded_vgrad(cancel, 60, 0x00FF_8A3A, ORANGE);
    canvas.rounded_ring(cancel, 60, 5, 0x00A8_4608);
    kit::text(canvas, "退出", 780, 1100, 52, 0x00FF_FFFF);
    add_key_code(
        &mut keys,
        BbkKey::Exit,
        Key::Cancel as u8,
        780,
        1100,
        260,
        120,
    );

    let power = Rect {
        x: 1480,
        y: 40,
        width: 190,
        height: 78,
    };
    canvas.rounded_vgrad(power, 39, CAP_TOP, CAP_BOTTOM);
    canvas.rounded_ring(power, 39, 4, CAP_EDGE);
    kit::text(canvas, "开关", 1575, 79, 34, INK);
    add_key_code(
        &mut keys,
        BbkKey::OnOff,
        Key::Power as u8,
        1575,
        79,
        190,
        78,
    );

    keys
}
