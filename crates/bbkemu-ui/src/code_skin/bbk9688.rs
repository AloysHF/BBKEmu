//! White 9688 player, measured in the 955 × 1603 reference space.
use super::bbk7xx::{brand_with_width, inset, rect, tone};
use super::{add_key, mix, Canvas, KeyRegion, Rect};
use bbkemu_core::input::BbkKey;

pub(super) const SOURCE: (usize, usize) = (955, 1603);
pub(super) const DEVICE: Rect = rect(0, 1, 953, 1601);
pub(super) const GLASS: Rect = rect(123, 220, 726, 908);
pub(super) const COLOUR: bool = true;
const BLACK: u32 = 0x000A_090A;
const BLUE: u32 = 0x0000_84D6;
const LIGHT: u32 = 0x003C_A3E5;
const CY: i32 = 1327;
const CX: i32 = 486;

fn housing(c: &mut Canvas) {
    // The left grip rises smoothly out of the moulded rail.
    for y in 1i32..1602 {
        let t = ((y - 429) as f32 / 95.).clamp(-1., 1.);
        let grip = (22. * (1. - t * t).powi(2)).round() as i32;
        let dy = (y - 1).min(1601 - y);
        for x in 0i32..953 {
            let dx = (x - 22 + grip).min(952 - x);
            let d = dx.min(dy).min(inset(dx, dy, 141));
            if d < 0 {
                continue;
            }
            let lip = 4 + ((150 - y).clamp(0, 75) / 25) as usize;
            let body = tone(
                d as usize,
                &[
                    (0, 0x002F_2D2C),
                    (lip - 1, 0x0051_4F4E),
                    (lip, 0x00F8_F7FA),
                    (lip + 2, 0x00E3_E2E6),
                    (16, 0x00DB_DADE),
                    (42, 0x00F6_F5F9),
                    (67, 0x00E8_E7EB),
                    (82, 0x00F7_F6F9),
                ],
            );
            let body = if d > 7 && y > 1500 {
                mix(body, 0x00CE_CDD2, 100, ((y - 1500) * 2) as u32)
            } else {
                body
            };
            c.put(x, y, body);
        }
    }
    for y in [187, 289, 636, 986] {
        c.poly(&[(21, y - 6), (27, y), (21, y + 6)], 0x0054_5152);
    }
}

fn fascia(c: &mut Canvas) {
    // Fine vertical flutes continue around the screen recess and under the controls.
    for x in 80i32..893 {
        let dx = (x - 80).min(892 - x);
        let groove = std::f32::consts::TAU * x as f32 / 7.5;
        let shade = (5. * groove.cos() + 3. * (groove * 2.1).sin()) as i32;
        for y in 88i32..1507 {
            let dy = (y - 88).min(1506 - y);
            let d = dx.min(dy).min(inset(dx, dy, 109));
            if d < 0 {
                continue;
            }
            let level = 65 + shade - (y - 88) / 210;
            let face = level as u32 * 0x0001_0101;
            let rim = if !(101..=1492).contains(&y) {
                0x0023_2222
            } else {
                face
            };
            let ink = tone(
                d as usize,
                &[(0, BLACK), (3, 0x001E_1D1C), (7, rim), (14, face)],
            );
            c.put(x, y, ink);
        }
    }
    brand_with_width(c, 379, 119, 52, 223, 0x00F0_EFF0);
}

fn screen(c: &mut Canvas) {
    c.rounded(rect(110, 202, 755, 947), 31, 0x0077_7675);
    c.rounded_vgrad(rect(110, 200, 755, 947), 31, 0x0025_2525, 0x0029_2929);
    for y in 220i32..1128 {
        let dy = (y - 220).min(1127 - y);
        let glass = mix(
            0x0020_2022,
            0x001B_1B1D,
            (1128 - y) as u32,
            (y - 220) as u32,
        );
        for x in 123i32..849 {
            let dx = (x - 123).min(848 - x);
            let d = dx.min(dy).min(inset(dx, dy, 15));
            if d >= 0 {
                c.put(
                    x,
                    y,
                    tone(d as usize, &[(0, BLACK), (3, 0x0013_1315), (14, glass)]),
                );
            }
        }
    }
}
fn direction_pad(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (r, ink) in [
        (141, BLACK),
        (137, 0x0029_292A),
        (134, BLACK),
        (130, LIGHT),
        (128, BLUE),
        (123, 0x0002_6AB0),
        (122, 0x0026_2525),
    ] {
        c.ellipse(CX, CY, r, r, ink);
    }
    for (key, dx, dy) in [
        (BbkKey::Up, 0, -1),
        (BbkKey::Down, 0, 1),
        (BbkKey::Left, -1, 0),
        (BbkKey::Right, 1, 0),
    ] {
        for i in -2i32..=2 {
            let radius = 96 - 11 * i.abs();
            let x = CX + dx * radius - dy * i * 8;
            let y = CY + dy * radius + dx * i * 8;
            c.ellipse(x, y, 6, 6, BLACK);
            c.ellipse(x, y, 5, 5, LIGHT);
            c.ellipse(x, y, 4, 4, BLUE);
        }
        add_key(keys, key, CX + dx * 90, CY + dy * 90, 84, 84);
    }
    c.ellipse_vgrad(CX, CY, 47, 47, BLACK, 0x0056_5352);
    c.ellipse(CX, CY, 46, 46, BLACK);
    c.ellipse_paint(CX, CY, 41, 41, |u, v| {
        let radius = ((u * u + v * v) as f32).sqrt() as usize;
        let shine = 1800 / (18 + u * u / 4 + (v + 39).pow(2));
        let rim = mix(0x0078_7574, 0x00FF_FFFF, 100 - shine as u32, shine as u32);
        tone(
            radius,
            &[
                (0, 0x0026_2526),
                (33, 0x0020_1F20),
                (37, 0x003A_3939),
                (39, if v < 0 { rim } else { 0x002D_2C2C }),
                (41, BLACK),
            ],
        )
    });
    add_key(keys, BbkKey::Enter, CX, CY, 86, 86);
}

// Both arrows turn back to the left, with tips on opposite strokes.
fn return_arrow(c: &mut Canvas, x: i32, y: i32, dir: i32) {
    let hook = x + 62;
    for v in -18i32..=18 {
        for u in 0i32..=18 {
            if (121..=324).contains(&(u * u + v * v)) {
                c.put(hook + u, y + v, BLUE);
            }
        }
    }
    let head = y + dir * 14;
    let tail = y - dir * 14;
    c.fill(rect((x + 20) as usize, (head - 3) as usize, 43, 7), BLUE);
    c.fill(rect(x as usize, (tail - 3) as usize, 63, 7), BLUE);
    c.ellipse(x, tail, 4, 4, BLUE);
    c.poly(
        &[(x - 2, head), (x + 22, head - 8), (x + 22, head + 8)],
        BLUE,
    );
}

fn side_keys(c: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    for (left, key) in [(true, BbkKey::Exit), (false, BbkKey::HomeMenu)] {
        let end = if left { 248 } else { 723 };
        let outer = if left { 81 } else { 891 };
        for (r, ink) in [
            (56, BLACK),
            (52, 0x0025_2425),
            (49, BLACK),
            (47, LIGHT),
            (46, BLUE),
            (39, 0x0012_1212),
            (37, 0x0027_2727),
        ] {
            let edge = if left {
                outer + (56 - r).min(5)
            } else {
                outer - (56 - r).min(5)
            };
            c.ellipse(end, CY, r, r, ink);
            c.fill(
                rect(
                    end.min(edge) as usize,
                    (CY - r) as usize,
                    end.abs_diff(edge) as usize,
                    (2 * r + 1) as usize,
                ),
                ink,
            );
        }
        add_key(keys, key, if left { 189 } else { 783 }, CY, 206, 103);
    }
    return_arrow(c, 167, 1328, -1);
    return_arrow(c, 738, 1327, 1);
}

pub(super) fn draw(c: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::with_capacity(7);
    housing(c);
    fascia(c);
    screen(c);
    direction_pad(c, &mut keys);
    side_keys(c, &mut keys);
    keys
}
#[test]
fn touch_area_and_seven_button_highlights_match_the_faceplate() {
    use crate::DeviceSkin;
    use bbkemu_core::model::MODEL_9688;
    let skin = DeviceSkin::code(&MODEL_9688, 4).unwrap();
    for (x, y, key) in [
        (166, 1360, BbkKey::Exit),
        (780, 1360, BbkKey::HomeMenu),
        (486, 1236, BbkKey::Up),
        (486, 1422, BbkKey::Down),
        (394, 1327, BbkKey::Left),
        (578, 1327, BbkKey::Right),
        (486, 1327, BbkKey::Enter),
    ] {
        assert_eq!(skin.hit_test(skin.scale_x(x), skin.scale_y(y)), Some(key));
    }
    // The recessed border must not forward touches to the display.
    for (x, y) in [(116, 650), (855, 650), (486, 210), (486, 1138)] {
        assert_eq!(skin.panel_point(skin.scale_x(x), skin.scale_y(y)), None);
    }
    for (x, y) in [(129, 650), (842, 650), (486, 226), (486, 1122)] {
        assert!(skin.panel_point(skin.scale_x(x), skin.scale_y(y)).is_some());
    }
    let mut idle = Vec::new();
    let mut pressed = Vec::new();
    skin.render_preview(None, &mut idle);
    let mut codes = std::collections::HashSet::new();
    for button in &skin.keys {
        let x = skin.scale_x(button.rect.x + button.rect.width / 2);
        let y = skin.scale_y(button.rect.y + button.rect.height / 2);
        let code = skin.hit_test_code(x, y).unwrap();
        assert!(codes.insert(code), "shared highlight for {:?}", button.key);
        skin.render_preview(Some(code), &mut pressed);
        let start = (y - 4) * skin.width() + x - 4;
        assert_ne!(
            &idle[start..start + 8],
            &pressed[start..start + 8],
            "no highlight for {:?}",
            button.key
        );
    }
    assert_eq!(codes.len(), 7);
}
