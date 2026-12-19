//! Code-drawn BBK 9688 shell.
//!
//! Coordinates are measured on res/9688.png (955x1603): a white bar-type
//! colour player with a black face, a tall dark panel, and a blue-accented
//! navigation ring between two oblong side keys.

use bbkemu_core::input::BbkKey;

use super::kit;
use super::{add_key, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (955, 1603);
pub(super) const DEVICE: Rect = Rect {
    x: 8,
    y: 4,
    width: 940,
    height: 1596,
};
pub(super) const GLASS: Rect = Rect {
    x: 100,
    y: 190,
    width: 755,
    height: 930,
};
pub(super) const COLOUR: bool = true;

const BODY_TOP: u32 = 0x00F2_F2F4;
const BODY_BOTTOM: u32 = 0x00DE_DFE3;
const BODY_EDGE: u32 = 0x00B2_B4BA;
const FACE_TOP: u32 = 0x0030_3237;
const FACE_BOTTOM: u32 = 0x001C_1E22;
const FACE_EDGE: u32 = 0x004C_4E55;
const GLASS_TOP: u32 = 0x0019_1C21;
const GLASS_BOTTOM: u32 = 0x000F_1114;
const BRAND: u32 = 0x00EC_EDF1;
const BLUE: u32 = 0x002E_8FD8;
const PILL_TOP: u32 = 0x0034_363C;
const PILL_BOTTOM: u32 = 0x0022_2429;

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 70, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Black face and tall panel.
    let face = Rect {
        x: 60,
        y: 86,
        width: 836,
        height: 1430,
    };
    canvas.rounded_vgrad(face, 92, FACE_TOP, FACE_BOTTOM);
    canvas.rounded_ring(face, 92, 4, FACE_EDGE);
    canvas.rounded_vgrad(GLASS, 36, GLASS_TOP, GLASS_BOTTOM);
    canvas.rounded_ring(GLASS, 36, 3, 0x000A_0B0D);
    kit::text(canvas, "步步高", 478, 148, 52, BRAND);

    // Navigation ring with its blue accents.
    canvas.ellipse_ring(478, 1310, 172, 172, 8, BLUE);
    canvas.ellipse_vgrad(478, 1310, 164, 164, 0x0034_363C, 0x0022_2429);
    canvas.ellipse_ring(478, 1310, 72, 72, 5, 0x008A_8C92);
    canvas.ellipse_vgrad(478, 1310, 67, 67, 0x003C_3E44, 0x0026_282D);
    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        canvas.triangle(478 + dx * 120, 1310 + dy * 120, 22, (dx, dy), BLUE);
    }
    add_key(&mut keys, BbkKey::Up, 478, 1200, 110, 80);
    add_key(&mut keys, BbkKey::Down, 478, 1420, 110, 80);
    add_key(&mut keys, BbkKey::Left, 365, 1310, 100, 100);
    add_key(&mut keys, BbkKey::Right, 591, 1310, 100, 100);
    add_key(&mut keys, BbkKey::Enter, 478, 1310, 96, 96);

    // Left and right oblong side keys with blue icons.
    canvas.rounded_vgrad(
        Rect {
            x: 60,
            y: 1270,
            width: 230,
            height: 84,
        },
        42,
        PILL_TOP,
        PILL_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 60,
            y: 1270,
            width: 230,
            height: 84,
        },
        42,
        4,
        FACE_EDGE,
    );
    canvas.triangle(150, 1312, 16, (-1, 0), BLUE);
    canvas.rounded(
        Rect {
            x: 150,
            y: 1306,
            width: 80,
            height: 12,
        },
        6,
        BLUE,
    );
    add_key(&mut keys, BbkKey::Exit, 175, 1312, 230, 84);

    canvas.rounded_vgrad(
        Rect {
            x: 665,
            y: 1270,
            width: 230,
            height: 84,
        },
        42,
        PILL_TOP,
        PILL_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 665,
            y: 1270,
            width: 230,
            height: 84,
        },
        42,
        4,
        FACE_EDGE,
    );
    for (offset, width) in [(0, 60), (18, 86), (36, 60)] {
        canvas.rounded(
            Rect {
                x: 730,
                y: 1294 + offset,
                width,
                height: 10,
            },
            5,
            BLUE,
        );
    }
    add_key(&mut keys, BbkKey::HomeMenu, 780, 1312, 230, 84);
    keys
}
