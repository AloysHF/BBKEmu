//! Drawing primitives shared by the BA739, BA777, BA3289 and 9688.
use super::{mix, Canvas, Rect};
pub(super) const fn rect(x: usize, y: usize, width: usize, height: usize) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}
pub(super) fn tone(t: usize, stops: &[(usize, u32)]) -> u32 {
    for pair in stops.windows(2) {
        let (a, left) = pair[0];
        let (b, right) = pair[1];
        if t <= b {
            return mix(left, right, (b - t) as u32, (t - a) as u32);
        }
    }
    stops[stops.len() - 1].1
}
pub(super) fn label(c: &mut Canvas, word: &str, x: i32, y: i32, size: u8, width: i32, ink: u32) {
    c.text_centered_stretched(
        word,
        x,
        y,
        size,
        ink,
        0.,
        width as f32 / Canvas::text_width(word, size) as f32,
    );
}
pub(super) fn italic(c: &mut Canvas, word: &str, x: i32, y: i32, size: u8, width: i32, ink: u32) {
    c.text_centered_stretched(
        word,
        x - 2,
        y,
        size,
        ink,
        0.18,
        width as f32 / Canvas::text_width(word, size) as f32,
    );
}
// Distance from the rounded shoulder where two edges meet.
pub(super) fn inset(x: i32, y: i32, r: i32) -> i32 {
    let u = (r - x).max(0);
    let v = (r - y).max(0);
    r - ((u * u + v * v) as f32).sqrt().round() as i32
}
pub(super) fn brand(c: &mut Canvas, x: i32, y: i32, h: i32, ink: u32) {
    scaled_brand(c, x, y, h, 1, ink);
}
pub(super) fn scaled_brand(c: &mut Canvas, x: i32, y: i32, h: i32, scale: i32, ink: u32) {
    brand_with_width(c, x, y, h, 181 * scale, ink);
}
pub(super) fn brand_with_width(c: &mut Canvas, x: i32, y: i32, h: i32, width: i32, ink: u32) {
    let mut stroke = |start: i32, points: &[(i32, i32)]| {
        let pts: Vec<_> = points
            .iter()
            .map(|&(u, v)| (x + width * (start + u + (40 - v) / 4) / 181, y + v * h / 40))
            .collect();
        c.poly(&pts, ink);
    };
    for start in [0, 60] {
        stroke(
            start,
            &[
                (21, 0),
                (32, 0),
                (32, 14),
                (51, 14),
                (51, 18),
                (32, 18),
                (32, 36),
                (36, 33),
                (41, 22),
                (52, 22),
                (50, 30),
                (44, 36),
                (35, 40),
                (0, 40),
                (0, 36),
                (21, 36),
                (21, 18),
                (0, 18),
                (0, 14),
                (6, 14),
                (6, 3),
                (15, 3),
                (15, 14),
                (21, 14),
            ],
        );
        stroke(start, &[(35, 3), (50, 3), (50, 10), (35, 10)]);
        stroke(
            start,
            &[(3, 30), (5, 24), (8, 22), (18, 22), (16, 28), (14, 30)],
        );
    }
    stroke(
        119,
        &[
            (0, 4),
            (21, 4),
            (21, 0),
            (33, 0),
            (33, 4),
            (52, 4),
            (52, 8),
            (0, 8),
        ],
    );
    stroke(119, &[(3, 11), (48, 11), (48, 16), (3, 16)]);
    stroke(
        119,
        &[
            (0, 40),
            (0, 18),
            (51, 18),
            (51, 35),
            (48, 40),
            (40, 40),
            (40, 23),
            (11, 23),
            (11, 40),
        ],
    );
    stroke(
        119,
        &[
            (15, 30),
            (17, 27),
            (35, 27),
            (36, 29),
            (36, 34),
            (34, 36),
            (15, 36),
        ],
    );
}
pub(super) fn radical(c: &mut Canvas, x: i32, y: i32, ink: u32) {
    let outline = [
        (0, 1),
        (4, -2),
        (8, 5),
        (12, -8),
        (26, -8),
        (26, -6),
        (14, -6),
        (9, 9),
        (7, 9),
        (3, 1),
        (1, 3),
    ];
    c.poly(&outline.map(|(u, v)| (x + u, y + v)), ink);
}
