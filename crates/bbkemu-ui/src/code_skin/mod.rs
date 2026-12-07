//! Code-drawn A4980 shell.
//!
//! Every visual element is produced from raster primitives and pre-rasterized
//! glyphs. Coordinates are expressed in the 1297x1212 source space of the
//! reference photograph and were measured from it, so the drawing reproduces
//! the real key layout, silk-screen labels and body mouldings.

use bbkemu_core::input::BbkKey;
use image::{imageops::FilterType, ImageBuffer, Rgb};

use super::{KeyRegion, Rect, SOURCE_HEIGHT, SOURCE_WIDTH};

mod font;

// ---------------------------------------------------------------------------
// Palette (sampled from the reference photograph)
// ---------------------------------------------------------------------------

const BACKDROP: u32 = 0xEFF1F4;
const SHELL_TOP: u32 = 0xF3F5FA;
const SHELL_BOTTOM: u32 = 0xDCE1EA;
const SHELL_EDGE: u32 = 0xB9C0CC;
const DECK_TOP: u32 = 0xEAEDF4;
const DECK_BOTTOM: u32 = 0xE1E5EE;
const BEZEL: u32 = 0xFDFDFE;
const BEZEL_EDGE: u32 = 0xA6ADB9;
const SCREEN_FRAME: u32 = 0x0B0C0B;
const SCREEN_FRAME_BEVEL: u32 = 0x9BA3AC;
const LCD_GREEN_TOP: u32 = 0x6D8273;
const LCD_GREEN_BOTTOM: u32 = 0x63786A;

const KEY_FACE_TOP: u32 = 0xF8F7ED;
const KEY_FACE_BOTTOM: u32 = 0xC7C5AF;
const KEY_EDGE: u32 = 0x1E1E19;
const KEY_RIM: u32 = 0xCBCCC3;

const PURPLE_TOP: u32 = 0x63618A;
const PURPLE_BOTTOM: u32 = 0x3B3958;
const PURPLE_EDGE: u32 = 0x1F1D2E;

const INK: u32 = 0x1A1A1A;
const WHITE: u32 = 0xFFFFFF;
const NAVY: u32 = 0x1B2A6B;
const BRAND_BLUE: u32 = 0x0D49A4;
const BRAND_RED: u32 = 0xB42A3C;

// Text sizes, calibrated against the ink heights measured on the photograph.
const SZ_BRAND: u8 = 52;
const SZ_MODEL: u8 = 38;
const SZ_SIDE: u8 = 24;
const SZ_SCREEN_NUM: u8 = 26;
const SZ_FKEY: u8 = 28;
const SZ_NUM: u8 = 34;
const SZ_TAG: u8 = 22;
const SZ_LETTER: u8 = 42;
const SZ_SUB: u8 = 20;
const SZ_MATH: u8 = 20;
const SZ_SUP: u8 = 14;
const SZ_PURPLE: u8 = 22;
const SZ_RESET: u8 = 24;
const SZ_INSIDE: u8 = 34;
const SZ_EXP: u8 = 30;

fn mix(first: u32, second: u32, first_weight: u32, second_weight: u32) -> u32 {
    let total = first_weight + second_weight;
    let channel = |shift: u32| {
        (((first >> shift) & 0xFFu32) * first_weight
            + ((second >> shift) & 0xFFu32) * second_weight)
            / total
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

fn shade_color(color: u32, weight: u32) -> u32 {
    mix(color, 0x000000, 255 - weight, weight)
}

fn tint(color: u32, weight: u32) -> u32 {
    mix(color, 0xFFFFFF, 255 - weight, weight)
}

// ---------------------------------------------------------------------------
// Canvas
// ---------------------------------------------------------------------------

pub(super) struct Canvas {
    pixels: Vec<u32>,
}

impl Canvas {
    pub(super) fn new() -> Self {
        Self {
            pixels: vec![BACKDROP; SOURCE_WIDTH * SOURCE_HEIGHT],
        }
    }

    fn put(&mut self, x: i32, y: i32, color: u32) {
        if x < 0 || y < 0 || x >= SOURCE_WIDTH as i32 || y >= SOURCE_HEIGHT as i32 {
            return;
        }
        self.pixels[y as usize * SOURCE_WIDTH + x as usize] = color;
    }

    fn blend(&mut self, x: i32, y: i32, color: u32, alpha: u32) {
        if x < 0 || y < 0 || x >= SOURCE_WIDTH as i32 || y >= SOURCE_HEIGHT as i32 || alpha == 0 {
            return;
        }
        let index = y as usize * SOURCE_WIDTH + x as usize;
        self.pixels[index] = mix(color, self.pixels[index], alpha, 255 - alpha);
    }

    fn fill(&mut self, rect: Rect, color: u32) {
        let x1 = (rect.x + rect.width).min(SOURCE_WIDTH);
        let y1 = (rect.y + rect.height).min(SOURCE_HEIGHT);
        for y in rect.y.min(SOURCE_HEIGHT)..y1 {
            for x in rect.x.min(SOURCE_WIDTH)..x1 {
                self.pixels[y * SOURCE_WIDTH + x] = color;
            }
        }
    }

    fn rounded(&mut self, rect: Rect, radius: usize, color: u32) {
        self.rounded_paint(rect, radius, |_| color);
    }

    fn rounded_vgrad(&mut self, rect: Rect, radius: usize, top: u32, bottom: u32) {
        let span = rect.height.max(1) - 1;
        self.rounded_paint(rect, radius, |row| {
            let weight = row.min(span) as u32;
            mix(top, bottom, span as u32 - weight, weight)
        });
    }

    fn rounded_paint(&mut self, rect: Rect, radius: usize, color: impl Fn(usize) -> u32) {
        let x1 = (rect.x + rect.width).min(SOURCE_WIDTH);
        let y1 = (rect.y + rect.height).min(SOURCE_HEIGHT);
        let radius = radius.min(rect.width / 2).min(rect.height / 2) as i32;
        let left = rect.x as i32;
        let top = rect.y as i32;
        for y in rect.y.min(SOURCE_HEIGHT)..y1 {
            let color = color(y - rect.y);
            let dy = if (y as i32) < top + radius {
                top + radius - y as i32
            } else if (y as i32) >= top + rect.height as i32 - radius {
                y as i32 - (top + rect.height as i32 - radius - 1)
            } else {
                0
            };
            for x in rect.x.min(SOURCE_WIDTH)..x1 {
                let dx = if (x as i32) < left + radius {
                    left + radius - x as i32
                } else if (x as i32) >= left + rect.width as i32 - radius {
                    x as i32 - (left + rect.width as i32 - radius - 1)
                } else {
                    0
                };
                if dx == 0 || dy == 0 || dx * dx + dy * dy <= radius * radius {
                    self.pixels[y * SOURCE_WIDTH + x] = color;
                }
            }
        }
    }

    /// Outline drawn inside `rect`, `thickness` pixels wide.
    fn rounded_ring(&mut self, rect: Rect, radius: usize, thickness: usize, color: u32) {
        let outer = rect;
        let inner = Rect {
            x: rect.x + thickness,
            y: rect.y + thickness,
            width: rect.width.saturating_sub(thickness * 2),
            height: rect.height.saturating_sub(thickness * 2),
        };
        let r_out = radius.min(rect.width / 2).min(rect.height / 2) as i32;
        let r_in = r_out.saturating_sub(thickness as i32);
        let x1 = (outer.x + outer.width).min(SOURCE_WIDTH);
        let y1 = (outer.y + outer.height).min(SOURCE_HEIGHT);
        for y in outer.y.min(SOURCE_HEIGHT)..y1 {
            for x in outer.x.min(SOURCE_WIDTH)..x1 {
                if !inside_rounded(x, y, outer, r_out) {
                    continue;
                }
                if inside_rounded(x, y, inner, r_in) {
                    continue;
                }
                self.pixels[y * SOURCE_WIDTH + x] = color;
            }
        }
    }

    fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: u32) {
        self.ellipse_paint(cx, cy, rx, ry, |_, _| color);
    }

    fn ellipse_vgrad(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, top: u32, bottom: u32) {
        let span = (ry * 2).max(1);
        self.ellipse_paint(cx, cy, rx, ry, |_, row| {
            let weight = ((row + ry) * 255 / span).clamp(0, 255) as u32;
            mix(top, bottom, 255 - weight, weight)
        });
    }

    fn ellipse_alpha(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: u32, alpha: u32) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        for y in cy - ry..=cy + ry {
            for x in cx - rx..=cx + rx {
                let dx = (x - cx) as i64;
                let dy = (y - cy) as i64;
                if dx * dx * (ry as i64 * ry as i64) + dy * dy * (rx as i64 * rx as i64)
                    <= (rx as i64 * rx as i64 * ry as i64 * ry as i64)
                {
                    self.blend(x, y, color, alpha);
                }
            }
        }
    }

    fn ellipse_paint(
        &mut self,
        cx: i32,
        cy: i32,
        rx: i32,
        ry: i32,
        color: impl Fn(i32, i32) -> u32,
    ) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        for y in cy - ry..=cy + ry {
            let row = y - cy;
            for x in cx - rx..=cx + rx {
                let dx = (x - cx) as i64;
                let dy = row as i64;
                if dx * dx * (ry as i64 * ry as i64) + dy * dy * (rx as i64 * rx as i64)
                    <= (rx as i64 * rx as i64 * ry as i64 * ry as i64)
                {
                    let color = color(x - cx, row);
                    self.put(x, y, color);
                }
            }
        }
    }

    fn ellipse_ring(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, thickness: i32, color: u32) {
        for y in cy - ry..=cy + ry {
            for x in cx - rx..=cx + rx {
                if !in_ellipse(x, y, cx, cy, rx, ry) {
                    continue;
                }
                if in_ellipse(x, y, cx, cy, rx - thickness, ry - thickness) {
                    continue;
                }
                self.put(x, y, color);
            }
        }
    }

    /// Ellipse rotated by `angle` radians, used for the speaker perforations.
    fn ellipse_rotated(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, angle: f32, color: u32) {
        let (sin, cos) = angle.sin_cos();
        let reach = rx.max(ry) + 2;
        for y in cy - reach..=cy + reach {
            for x in cx - reach..=cx + reach {
                let dx = (x - cx) as f32;
                let dy = (y - cy) as f32;
                let u = dx * cos + dy * sin;
                let v = -dx * sin + dy * cos;
                if (u / rx as f32).powi(2) + (v / ry as f32).powi(2) <= 1.0 {
                    self.put(x, y, color);
                }
            }
        }
    }

    fn poly(&mut self, points: &[(i32, i32)], color: u32) {
        if points.len() < 3 {
            return;
        }
        let min_x = points.iter().map(|p| p.0).min().unwrap_or(0);
        let max_x = points.iter().map(|p| p.0).max().unwrap_or(0);
        let min_y = points.iter().map(|p| p.1).min().unwrap_or(0);
        let max_y = points.iter().map(|p| p.1).max().unwrap_or(0);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let mut inside = false;
                let mut previous = points.len() - 1;
                for current in 0..points.len() {
                    let (xi, yi) = points[current];
                    let (xj, yj) = points[previous];
                    if (yi > y) != (yj > y) {
                        let t = (y - yi) as f32 / (yj - yi) as f32;
                        if (x as f32) < xi as f32 + t * (xj - xi) as f32 {
                            inside = !inside;
                        }
                    }
                    previous = current;
                }
                if inside {
                    self.put(x, y, color);
                }
            }
        }
    }

    /// Guitar-pick shape of the navigation keys: a triangle dilated by a
    /// radius, which gives the rounded moulded silhouette of the real keys.
    /// `half` is half the key's height; the dilation makes the corners as
    /// round as the photograph's keys, which are almost circular with a point.
    fn pick_shape(cx: i32, cy: i32, half: i32, direction: (i32, i32)) -> PickShape {
        let (dx, dy) = direction;
        let (px, py) = (-dy, dx);
        let radius = half as f32 * 0.56;
        let reach = half - radius as i32;
        let spread = half * 55 / 100;
        let tip = (cx + dx * reach, cy + dy * reach);
        let base_x = cx - dx * reach;
        let base_y = cy - dy * reach;
        let a = (base_x + px * spread, base_y + py * spread);
        let b = (base_x - px * spread, base_y - py * spread);
        PickShape { tip, a, b, radius }
    }

    fn pick(&mut self, cx: i32, cy: i32, half: i32, direction: (i32, i32), color: u32) {
        let shape = Self::pick_shape(cx, cy, half, direction);
        let (min_x, min_y, max_x, max_y) = shape.bounds();
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if shape.coverage((x, y)) <= shape.radius {
                    self.put(x, y, color);
                }
            }
        }
    }

    fn pick_vgrad(
        &mut self,
        cx: i32,
        cy: i32,
        half: i32,
        direction: (i32, i32),
        top: u32,
        bottom: u32,
    ) {
        let shape = Self::pick_shape(cx, cy, half, direction);
        let (min_x, min_y, max_x, max_y) = shape.bounds();
        let span = (max_y - min_y).max(1) as u32;
        for y in min_y..=max_y {
            let down = ((y - min_y) as u32 * 255) / span;
            let color = mix(top, bottom, 255 - down, down);
            for x in min_x..=max_x {
                if shape.coverage((x, y)) <= shape.radius {
                    self.put(x, y, color);
                }
            }
        }
    }

    fn triangle(&mut self, cx: i32, cy: i32, size: i32, direction: (i32, i32), color: u32) {
        let (dx, dy) = direction;
        let tip = (cx + dx * size, cy + dy * size);
        let base_x = cx - dx * size * 55 / 100;
        let base_y = cy - dy * size * 55 / 100;
        let (px, py) = (-dy, dx);
        let spread = size * 85 / 100;
        self.poly(
            &[
                tip,
                (base_x + px * spread, base_y + py * spread),
                (base_x - px * spread, base_y - py * spread),
            ],
            color,
        );
    }

    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, width: i32, color: u32) {
        let steps = ((x1 - x0).abs()).max((y1 - y0).abs()).max(1);
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let x = x0 as f32 + t * (x1 - x0) as f32;
            let y = y0 as f32 + t * (y1 - y0) as f32;
            for oy in -width..=width {
                for ox in -width..=width {
                    if ox * ox + oy * oy <= width * width {
                        self.blend(x as i32 + ox, y as i32 + oy, color, 90);
                    }
                }
            }
        }
    }

    // -- text ---------------------------------------------------------------

    fn text_width(text: &str, size: u8) -> i32 {
        let count = text.chars().count();
        let mut width = 0;
        for (index, ch) in text.chars().enumerate() {
            match font::glyph(ch, size) {
                Some(glyph) => {
                    if index + 1 == count {
                        width += glyph.x_offset + glyph.width as i32;
                    } else {
                        width += glyph.advance;
                    }
                }
                None => width += size as i32 / 2,
            }
        }
        width
    }

    fn text(&mut self, text: &str, x: i32, baseline: i32, size: u8, color: u32) {
        self.text_sheared(text, x, baseline, size, color, 0.0);
    }

    fn text_sheared(
        &mut self,
        text: &str,
        x: i32,
        baseline: i32,
        size: u8,
        color: u32,
        shear: f32,
    ) {
        let mut pen = x;
        for ch in text.chars() {
            match font::glyph(ch, size) {
                Some(glyph) => {
                    let origin_x = pen + glyph.x_offset;
                    let origin_y = baseline + glyph.y_offset;
                    self.draw_glyph(glyph, origin_x, origin_y, baseline, color, shear);
                    pen += glyph.advance;
                }
                None => pen += size as i32 / 2,
            }
        }
    }

    fn text_centered(&mut self, text: &str, center_x: i32, center_y: i32, size: u8, color: u32) {
        self.text_centered_sheared(text, center_x, center_y, size, color, 0.0);
    }

    fn text_centered_sheared(
        &mut self,
        text: &str,
        center_x: i32,
        center_y: i32,
        size: u8,
        color: u32,
        shear: f32,
    ) {
        let width = Self::text_width(text, size);
        let (top, bottom) = text.chars().filter_map(|ch| font::glyph(ch, size)).fold(
            (i32::MAX, i32::MIN),
            |(top, bottom), glyph| {
                (
                    top.min(glyph.y_offset),
                    bottom.max(glyph.y_offset + glyph.height as i32),
                )
            },
        );
        if top == i32::MAX {
            return;
        }
        let baseline = center_y - (top + bottom) / 2;
        self.text_sheared(text, center_x - width / 2, baseline, size, color, shear);
    }

    fn draw_glyph(
        &mut self,
        glyph: &font::Glyph,
        x: i32,
        y: i32,
        baseline: i32,
        color: u32,
        shear: f32,
    ) {
        for row in 0..glyph.height {
            let pixel_y = y + row as i32;
            let slant = if shear == 0.0 {
                0
            } else {
                (shear * (baseline - pixel_y) as f32) as i32
            };
            for column in 0..glyph.width {
                let alpha = glyph.alpha[row * glyph.width + column] as u32;
                if alpha == 0 {
                    continue;
                }
                let pixel_x = x + column as i32 + slant;
                if pixel_x < 0
                    || pixel_x >= SOURCE_WIDTH as i32
                    || pixel_y < 0
                    || pixel_y >= SOURCE_HEIGHT as i32
                {
                    continue;
                }
                let index = pixel_y as usize * SOURCE_WIDTH + pixel_x as usize;
                let background = self.pixels[index];
                self.pixels[index] = mix(color, background, alpha, 255 - alpha);
            }
        }
    }

    /// Crop the canvas to `crop` (source-space `x, y, width, height`) and scale
    /// the result to `width`x`height`. Cropping drops the empty backdrop of the
    /// reference photograph so the shell can fill the whole window.
    pub(super) fn resize(
        self,
        crop: (usize, usize, usize, usize),
        width: usize,
        height: usize,
    ) -> Vec<u32> {
        let (crop_x, crop_y, crop_width, crop_height) = crop;
        let mut raw = Vec::with_capacity(crop_width * crop_height * 3);
        for row in crop_y..crop_y + crop_height {
            let start = row * SOURCE_WIDTH + crop_x;
            for &color in &self.pixels[start..start + crop_width] {
                raw.push(((color >> 16) & 0xFF) as u8);
                raw.push(((color >> 8) & 0xFF) as u8);
                raw.push((color & 0xFF) as u8);
            }
        }
        let source: ImageBuffer<Rgb<u8>, Vec<u8>> =
            ImageBuffer::from_raw(crop_width as u32, crop_height as u32, raw)
                .expect("cropped skin buffer dimensions must match");
        let resized =
            image::imageops::resize(&source, width as u32, height as u32, FilterType::Lanczos3);
        resized
            .pixels()
            .map(|pixel| {
                let [r, g, b] = pixel.0;
                ((r as u32) << 16) | ((g as u32) << 8) | b as u32
            })
            .collect()
    }
}

/// The dilated triangle that defines a navigation key's outline: the tip and
/// the two base corners of the source triangle, plus the dilation radius.
struct PickShape {
    tip: (i32, i32),
    a: (i32, i32),
    b: (i32, i32),
    radius: f32,
}

impl PickShape {
    fn bounds(&self) -> (i32, i32, i32, i32) {
        let radius = self.radius as i32;
        let min_x = self.tip.0.min(self.a.0).min(self.b.0) - radius;
        let max_x = self.tip.0.max(self.a.0).max(self.b.0) + radius;
        let min_y = self.tip.1.min(self.a.1).min(self.b.1) - radius;
        let max_y = self.tip.1.max(self.a.1).max(self.b.1) + radius;
        (min_x, min_y, max_x, max_y)
    }

    /// Distance from `point` to the shape's outline, zero when inside.
    fn coverage(&self, point: (i32, i32)) -> f32 {
        if point_in_triangle(point, self.tip, self.a, self.b) {
            return 0.0;
        }
        distance_to_segment(point, self.tip, self.a)
            .min(distance_to_segment(point, self.a, self.b))
            .min(distance_to_segment(point, self.b, self.tip))
    }
}

fn point_in_triangle(point: (i32, i32), a: (i32, i32), b: (i32, i32), c: (i32, i32)) -> bool {
    let sign = |p1: (i32, i32), p2: (i32, i32), p3: (i32, i32)| {
        (p1.0 - p3.0) * (p2.1 - p3.1) - (p2.0 - p3.0) * (p1.1 - p3.1)
    };
    let d1 = sign(point, a, b);
    let d2 = sign(point, b, c);
    let d3 = sign(point, c, a);
    let negative = d1 < 0 || d2 < 0 || d3 < 0;
    let positive = d1 > 0 || d2 > 0 || d3 > 0;
    !(negative && positive)
}

fn distance_to_segment(point: (i32, i32), a: (i32, i32), b: (i32, i32)) -> f32 {
    let px = (point.0 - a.0) as f32;
    let py = (point.1 - a.1) as f32;
    let bx = (b.0 - a.0) as f32;
    let by = (b.1 - a.1) as f32;
    let length = bx * bx + by * by;
    let t = if length <= 0.0 {
        0.0
    } else {
        ((px * bx + py * by) / length).clamp(0.0, 1.0)
    };
    let dx = px - bx * t;
    let dy = py - by * t;
    (dx * dx + dy * dy).sqrt()
}

fn in_ellipse(x: i32, y: i32, cx: i32, cy: i32, rx: i32, ry: i32) -> bool {
    if rx <= 0 || ry <= 0 {
        return false;
    }
    let dx = (x - cx) as i64;
    let dy = (y - cy) as i64;
    dx * dx * (ry as i64 * ry as i64) + dy * dy * (rx as i64 * rx as i64)
        <= (rx as i64 * rx as i64 * ry as i64 * ry as i64)
}

fn inside_rounded(x: usize, y: usize, rect: Rect, radius: i32) -> bool {
    if x < rect.x || y < rect.y || x >= rect.x + rect.width || y >= rect.y + rect.height {
        return false;
    }
    let left = rect.x as i32;
    let top = rect.y as i32;
    let dx = if (x as i32) < left + radius {
        left + radius - x as i32
    } else if (x as i32) >= left + rect.width as i32 - radius {
        x as i32 - (left + rect.width as i32 - radius - 1)
    } else {
        0
    };
    let dy = if (y as i32) < top + radius {
        top + radius - y as i32
    } else if (y as i32) >= top + rect.height as i32 - radius {
        y as i32 - (top + rect.height as i32 - radius - 1)
    } else {
        0
    };
    dx == 0 || dy == 0 || dx * dx + dy * dy <= radius * radius
}

// ---------------------------------------------------------------------------
// Shell
// ---------------------------------------------------------------------------

/// Draw the whole A4980 device. Returns the clickable key regions.
pub(super) fn draw_a4980(canvas: &mut Canvas, screen: Rect) -> Vec<KeyRegion> {
    draw_shell(canvas);
    draw_display(canvas, screen);
    draw_brand(canvas);
    draw_side_labels(canvas);
    draw_speaker(canvas);
    draw_inside_badge(canvas);
    draw_keyboard(canvas)
}

fn draw_shell(canvas: &mut Canvas) {
    // Body slab. No drop shadow: the shell is cropped to its own silhouette and
    // fills the window, so there is no backdrop left for a shadow to fall on.
    canvas.rounded_vgrad(
        Rect {
            x: 60,
            y: 42,
            width: 1178,
            height: 1144,
        },
        46,
        SHELL_TOP,
        SHELL_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 60,
            y: 42,
            width: 1178,
            height: 1144,
        },
        46,
        3,
        0xA7AEBA,
    );
    canvas.rounded_ring(
        Rect {
            x: 64,
            y: 46,
            width: 1170,
            height: 1136,
        },
        42,
        2,
        tint(SHELL_TOP, 120),
    );

    // Upper cover: a very slightly raised panel with a bright inner bevel.
    canvas.rounded(
        Rect {
            x: 78,
            y: 58,
            width: 1142,
            height: 512,
        },
        34,
        mix(SHELL_TOP, WHITE, 200, 55),
    );
    canvas.rounded_ring(
        Rect {
            x: 78,
            y: 58,
            width: 1142,
            height: 512,
        },
        34,
        2,
        tint(SHELL_TOP, 90),
    );

    // Moulded latch on the top edge, centred over the screen.
    canvas.rounded(
        Rect {
            x: 613,
            y: 49,
            width: 82,
            height: 22,
        },
        6,
        0xC3C7D0,
    );
    canvas.rounded(
        Rect {
            x: 613,
            y: 46,
            width: 82,
            height: 22,
        },
        5,
        0x7A8090,
    );
    canvas.rounded_vgrad(
        Rect {
            x: 615,
            y: 48,
            width: 78,
            height: 18,
        },
        4,
        0xFCFDFF,
        0xE4E7EE,
    );
    canvas.fill(
        Rect {
            x: 616,
            y: 64,
            width: 76,
            height: 2,
        },
        0xAFB4BF,
    );

    // Shadow gap in front of the hinge.
    canvas.fill(
        Rect {
            x: 66,
            y: 562,
            width: 1166,
            height: 16,
        },
        mix(SHELL_BOTTOM, 0x5F6570, 90, 165),
    );

    // Hinge barrel with bright top highlight and dark under-edge.
    canvas.rounded_vgrad(
        Rect {
            x: 104,
            y: 578,
            width: 1090,
            height: 72,
        },
        32,
        0xFFFEF6,
        0xBFBCB0,
    );
    canvas.rounded(
        Rect {
            x: 112,
            y: 582,
            width: 1074,
            height: 30,
        },
        15,
        mix(0xFFFFFF, 0xF4F1E4, 150, 105),
    );
    canvas.rounded_ring(
        Rect {
            x: 104,
            y: 578,
            width: 1090,
            height: 72,
        },
        32,
        2,
        mix(0x8E8B82, 0xFFFFFF, 120, 135),
    );
    // Cylinder shading: dark line along the bottom, specular band on top.
    for offset in 0..10 {
        let alpha = 120 - offset * 11;
        canvas.line(
            120,
            636 + offset,
            1178,
            636 + offset,
            1,
            mix(
                0x6B6862,
                0xFFFFFF,
                alpha.max(0) as u32,
                255 - alpha.max(0) as u32,
            ),
        );
    }
    for offset in 0..4 {
        canvas.line(
            120,
            586 + offset,
            1178,
            586 + offset,
            1,
            tint(0xFFFDF2, 200),
        );
    }

    // Hinge end caps.
    for x in [58usize, 1180] {
        canvas.rounded_vgrad(
            Rect {
                x,
                y: 556,
                width: 60,
                height: 100,
            },
            16,
            0xFFFFFF,
            0xD7DCE5,
        );
        canvas.rounded_ring(
            Rect {
                x,
                y: 556,
                width: 60,
                height: 100,
            },
            16,
            2,
            SHELL_EDGE,
        );
    }
    // Seam lines where the caps meet the barrel.
    canvas.line(118, 566, 118, 652, 1, 0xA8AEBA);
    canvas.line(1180, 566, 1180, 652, 1, 0xA8AEBA);

    // Keyboard deck.
    canvas.rounded_vgrad(
        Rect {
            x: 62,
            y: 650,
            width: 1174,
            height: 530,
        },
        40,
        DECK_TOP,
        DECK_BOTTOM,
    );
    canvas.rounded_ring(
        Rect {
            x: 62,
            y: 650,
            width: 1174,
            height: 530,
        },
        40,
        2,
        tint(SHELL_BOTTOM, 40),
    );

    // Moulded creases at the top corners of the deck.
    canvas.line(1106, 654, 1052, 736, 1, 0xCDD2DB);
    canvas.line(196, 654, 250, 736, 1, 0xCDD2DB);

    // Battery-door latch slot under the keyboard.
    canvas.rounded(
        Rect {
            x: 596,
            y: 1158,
            width: 98,
            height: 16,
        },
        7,
        0x141414,
    );
    canvas.rounded(
        Rect {
            x: 596,
            y: 1154,
            width: 98,
            height: 6,
        },
        3,
        0xC8CDD6,
    );
}

fn draw_display(canvas: &mut Canvas, screen: Rect) {
    // Raised bezel panel around the LCD.
    canvas.rounded(
        Rect {
            x: 148,
            y: 159,
            width: 821,
            height: 387,
        },
        18,
        BEZEL,
    );
    canvas.rounded_ring(
        Rect {
            x: 148,
            y: 159,
            width: 821,
            height: 387,
        },
        18,
        2,
        BEZEL_EDGE,
    );
    canvas.rounded_ring(
        Rect {
            x: 151,
            y: 162,
            width: 815,
            height: 381,
        },
        16,
        2,
        tint(BEZEL, 110),
    );

    // Recessed screen frame.
    canvas.rounded(
        Rect {
            x: 169,
            y: 183,
            width: 708,
            height: 326,
        },
        8,
        SCREEN_FRAME_BEVEL,
    );
    canvas.rounded(
        Rect {
            x: 170,
            y: 184,
            width: 706,
            height: 324,
        },
        7,
        SCREEN_FRAME,
    );

    // Green LCD glass: almost flat with a faint diagonal sheen.
    canvas.rounded_vgrad(screen, 3, LCD_GREEN_TOP, LCD_GREEN_BOTTOM);
    for y in screen.y..screen.y + screen.height {
        let t = (y - screen.y) as f32 / screen.height as f32;
        for x in screen.x..screen.x + screen.width {
            let u = (x - screen.x) as f32 / screen.width as f32;
            let sheen = (1.0 - (u * 0.8 + t * 0.2)) * 10.0;
            if sheen > 1.0 {
                let color = tint(LCD_GREEN_TOP, sheen as u32);
                canvas.blend(x as i32, y as i32, color, (sheen * 1.4) as u32);
            }
        }
    }
    // Soft inner shadow where the glass meets the frame.
    for inset in 0..6 {
        let alpha = 26 - inset * 4;
        canvas.rounded_ring(
            Rect {
                x: screen.x + inset,
                y: screen.y + inset,
                width: screen.width.saturating_sub(inset * 2),
                height: screen.height.saturating_sub(inset * 2),
            },
            3,
            1,
            mix(LCD_GREEN_BOTTOM, 0x000000, 255 - alpha as u32, alpha as u32),
        );
    }

    // Numerals printed on the bezel beneath the glass (1..10).
    let centers = [349, 398, 448, 496, 545, 593, 642, 691, 741, 800];
    for (index, center) in centers.iter().enumerate() {
        canvas.text_centered(&(index + 1).to_string(), *center, 528, SZ_SCREEN_NUM, INK);
    }
}

fn draw_brand(canvas: &mut Canvas) {
    // "步步高" in bold italic blue with the registered mark. The logo is
    // heavier than the plain face, so it is stamped twice with a small offset.
    for (dx, dy) in [(0, 0), (1, 0), (0, 1)] {
        canvas.text_sheared("步步高", 182 + dx, 147 + dy, SZ_BRAND, BRAND_BLUE, 0.20);
    }
    canvas.text("®", 360, 118, 20, BRAND_BLUE);
    // "朗文4980" in bold italic red.
    for (dx, dy) in [(0, 0), (1, 0)] {
        canvas.text_sheared("朗文4980", 400 + dx, 149 + dy, SZ_MODEL, BRAND_RED, 0.16);
    }
}

fn draw_side_labels(canvas: &mut Canvas) {
    // Two-column silk-screen legend to the right of the LCD.
    const ROWS: [(&str, &str); 7] = [
        ("释", "义"),
        ("例", "句"),
        ("例", "证"),
        ("反", "义"),
        ("片", "语"),
        ("用", "法"),
        ("句", "型"),
    ];
    for (index, (left, right)) in ROWS.iter().enumerate() {
        let y = 208 + index as i32 * 40;
        for (dx, dy) in [(0, 0), (1, 0)] {
            canvas.text_centered(left, 908 + dx, y + dy, SZ_SIDE, INK);
            canvas.text_centered(right, 940 + dx, y + dy, SZ_SIDE, INK);
        }
    }
}

fn draw_speaker(canvas: &mut Canvas) {
    // Ten tilted oval perforations in two drifting columns.
    const HOLES: [(i32, i32); 10] = [
        (1048, 151),
        (1070, 186),
        (1007, 198),
        (1082, 226),
        (1009, 236),
        (1088, 269),
        (1015, 277),
        (1088, 309),
        (1014, 317),
        (1084, 346),
    ];
    for (x, y) in HOLES {
        // Bright lip under the hole reads as a punched-through perforation.
        canvas.ellipse_rotated(x, y + 4, 22, 9, 0.19, 0xFDFDFF);
        canvas.ellipse_rotated(x, y + 1, 20, 8, 0.19, 0xC5CAD4);
        canvas.ellipse_rotated(x, y, 19, 6, 0.19, 0x0B0C0E);
        canvas.ellipse_rotated(x, y + 1, 16, 4, 0.19, 0x33373D);
    }
}

fn draw_inside_badge(canvas: &mut Canvas) {
    // White plate the books and badge are mounted on. Measured from the photo:
    // the plate is a rounded square whose lower edge is clipped by the badge.
    let plate = Rect {
        x: 988,
        y: 350,
        width: 144,
        height: 184,
    };
    canvas.rounded(
        Rect {
            x: plate.x + 2,
            y: plate.y + 4,
            ..plate
        },
        22,
        0xDADEE7,
    );
    canvas.rounded(plate, 20, 0xFFFFFF);
    canvas.rounded_ring(plate, 20, 2, 0xD5DAE3);
    // Recessed tray the stack sits in: a soft inner shadow along the top.
    canvas.rounded_ring(
        Rect {
            x: plate.x + 4,
            y: plate.y + 4,
            width: plate.width - 8,
            height: plate.height - 8,
        },
        16,
        3,
        0xE6EAF1,
    );

    // Stack of dictionary covers: black, red and navy, plus a small yellow
    // booklet in front. Each cover gets a bright top edge and text bars.
    cover(
        canvas,
        Book {
            x: 998,
            y: 356,
            width: 42,
            height: 112,
            angle: -0.06,
            color: 0x161616,
            accent: 0xE5B63C,
            lines: 3,
            vertical: false,
        },
    );
    cover(
        canvas,
        Book {
            x: 1020,
            y: 378,
            width: 60,
            height: 96,
            angle: -0.03,
            color: 0xC23A1E,
            accent: 0xFFF3DC,
            lines: 4,
            vertical: false,
        },
    );
    cover(
        canvas,
        Book {
            x: 1074,
            y: 382,
            width: 42,
            height: 92,
            angle: 0.0,
            color: 0x1B2559,
            accent: 0xE8ECF8,
            lines: 4,
            vertical: true,
        },
    );
    cover(
        canvas,
        Book {
            x: 1012,
            y: 428,
            width: 56,
            height: 30,
            angle: 0.0,
            color: 0xE9A31C,
            accent: 0xFFF7DE,
            lines: 2,
            vertical: false,
        },
    );

    // Badge: white oval with a navy ring and the "inside" wordmark.
    canvas.ellipse(1056, 484, 82, 48, 0xE2E6EE);
    canvas.ellipse(1056, 480, 79, 45, 0xFFFFFF);
    canvas.ellipse_ring(1056, 480, 76, 42, 4, NAVY);
    canvas.ellipse_ring(1056, 480, 80, 46, 1, 0xDFE3EA);
    canvas.ellipse_alpha(1056, 466, 56, 12, 0xFFFFFF, 170);
    for (dx, dy) in [(0, 0), (1, 0)] {
        canvas.text_centered_sheared("inside", 1056 + dx, 486 + dy, SZ_INSIDE, NAVY, 0.16);
    }
}

/// One dictionary cover in the `inside` badge stack.
struct Book {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    /// Rotation in radians, positive leaning right.
    angle: f32,
    color: u32,
    /// Colour of the printed bars and the bright top edge.
    accent: u32,
    lines: i32,
    /// Title bars run down the face instead of across it.
    vertical: bool,
}

/// A tilted book cover with a spine, a bright top edge and text bars.
fn cover(canvas: &mut Canvas, book: Book) {
    let Book {
        x,
        y,
        width,
        height,
        angle,
        color: cover_color,
        accent,
        lines,
        vertical,
    } = book;
    let (sin, cos) = angle.sin_cos();
    let cx = x + width / 2;
    let cy = y + height / 2;
    let project = |column: f32, row: f32| {
        (
            cx + (column * cos - row * sin) as i32,
            cy + (column * sin + row * cos) as i32,
        )
    };
    let half_w = width as f32 / 2.0;
    let half_h = height as f32 / 2.0;
    for row in -(height / 2)..height / 2 {
        for column in -(width / 2)..width / 2 {
            let (px, py) = project(column as f32, row as f32);
            let edge = row < -(height / 2) + 3;
            canvas.put(
                px,
                py,
                if edge {
                    tint(cover_color, 120)
                } else {
                    cover_color
                },
            );
        }
    }
    // Spine strip plus a cast shadow along the left edge.
    for row in -(height / 2) + 3..height / 2 - 2 {
        for column in -(width / 2) - 3..-(width / 2) + 5 {
            let (px, py) = project(column as f32, row as f32);
            let color = if column < -(width / 2) {
                0x9AA0AA
            } else {
                shade_color(cover_color, 70)
            };
            canvas.put(px, py, color);
        }
    }
    // Text bars on the cover: title lines across the face, or running down it
    // for the navy volume that lies sideways on the stack.
    for index in 0..lines {
        let length = if vertical {
            half_h * (0.95 - index as f32 * 0.12)
        } else {
            half_w * (1.5 - index as f32 * 0.16)
        };
        let start = -length / 2.0;
        let offset = if vertical {
            -half_w * 0.15 + index as f32 * 7.0
        } else {
            -half_h * 0.35 + index as f32 * 9.0
        };
        let mut step = start;
        while step < start + length {
            for thickness in 0..if vertical { 2 } else { 3 } {
                let (px, py) = if vertical {
                    project(offset + thickness as f32, step)
                } else {
                    project(step, offset + thickness as f32)
                };
                canvas.put(px, py, accent);
            }
            step += 1.0;
        }
    }
}

// ---------------------------------------------------------------------------
// Keys
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct CapStyle {
    top: u32,
    bottom: u32,
    edge: u32,
}

const BEIGE: CapStyle = CapStyle {
    top: KEY_FACE_TOP,
    bottom: KEY_FACE_BOTTOM,
    edge: KEY_EDGE,
};
const PURPLE: CapStyle = CapStyle {
    top: PURPLE_TOP,
    bottom: PURPLE_BOTTOM,
    edge: PURPLE_EDGE,
};

// The navigation keys are a lighter, glossier moulding than the command row.
const NAV_TOP: u32 = 0x0080_7EA6;
const NAV_BOTTOM: u32 = 0x0050_4E73;
const NAV_EDGE: u32 = 0x001B_1A2C;

fn cap(
    canvas: &mut Canvas,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
    style: CapStyle,
) {
    let rx = width / 2;
    let ry = height / 2;
    // Contact shadow, light rim and the printed black outline.
    canvas.ellipse_alpha(center_x + 1, center_y + 5, rx + 2, ry + 2, 0x000000, 55);
    canvas.rounded(
        Rect::centered(
            center_x as usize,
            center_y as usize,
            (width + 5) as usize,
            (height + 5) as usize,
        ),
        (ry + 3) as usize,
        KEY_RIM,
    );
    canvas.rounded(
        Rect::centered(
            center_x as usize,
            center_y as usize,
            (width + 2) as usize,
            (height + 2) as usize,
        ),
        (ry + 1) as usize,
        style.edge,
    );
    // Face with a bright band across the top and a shaded lower edge.
    let face = Rect::centered(
        center_x as usize,
        center_y as usize,
        width as usize,
        height as usize,
    );
    canvas.rounded_vgrad(face, ry as usize, style.top, style.bottom);
    let band = Rect {
        x: face.x + 6,
        y: face.y + 4,
        width: face.width.saturating_sub(12),
        height: (height as usize / 4).max(3),
    };
    canvas.rounded(band, band.height / 2, mix(style.top, WHITE, 165, 90));
    let shade = Rect {
        x: face.x + 7,
        y: face.y + face.height.saturating_sub(5),
        width: face.width.saturating_sub(14),
        height: 3,
    };
    canvas.rounded(shade, 2, shade_color(style.bottom, 25));
}

fn add_key(
    keys: &mut Vec<KeyRegion>,
    key: BbkKey,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
) {
    keys.push(KeyRegion {
        key,
        rect: Rect::centered(
            center_x.max(0) as usize,
            center_y.max(0) as usize,
            width.max(1) as usize,
            height.max(1) as usize,
        ),
    });
}

/// The printed text of a letter key: the big glyph, the small suffix tucked
/// under its right shoulder, and an optional superscript such as `sin⁻¹`.
struct KeyText<'a> {
    glyph: &'a str,
    suffix: &'a str,
    superscript: &'a str,
}

/// A capsule key with a big letter on the left and a small suffix at the
/// bottom right, exactly like the printed A4980 letter keys.
fn letter_cap(
    canvas: &mut Canvas,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
    text: KeyText<'_>,
) {
    let KeyText {
        glyph: letter,
        suffix,
        superscript,
    } = text;
    cap(canvas, center_x, center_y, width, height, BEIGE);
    let letter_width = Canvas::text_width(letter, SZ_LETTER);
    let suffix_width = if suffix.is_empty() {
        0
    } else {
        Canvas::text_width(suffix, SZ_SUB)
    };
    let sup_width = if superscript.is_empty() {
        0
    } else {
        Canvas::text_width(superscript, SZ_SUP)
    };
    let total = letter_width + suffix_width + sup_width + 2;
    let left = center_x - total / 2;
    // The printed legends lean slightly to the right.
    canvas.text_sheared(letter, left, center_y + 12, SZ_LETTER, INK, 0.08);
    if !suffix.is_empty() {
        canvas.text(suffix, left + letter_width + 1, center_y + 13, SZ_SUB, INK);
    }
    if !superscript.is_empty() {
        canvas.text(
            superscript,
            left + letter_width + suffix_width,
            center_y + 7,
            SZ_SUP,
            INK,
        );
    }
}

/// Centred label with a raised superscript, e.g. "sin⁻¹" or "10ˣ".
fn superscript_label(canvas: &mut Canvas, base: &str, sup: &str, center_x: i32, y: i32) {
    let base_width = Canvas::text_width(base, SZ_MATH);
    let sup_width = if sup.is_empty() {
        0
    } else {
        Canvas::text_width(sup, SZ_SUP)
    };
    let left = center_x - (base_width + sup_width) / 2;
    canvas.text(base, left, y, SZ_MATH, INK);
    if !sup.is_empty() {
        canvas.text(sup, left + base_width, y - 8, SZ_SUP, INK);
    }
}

fn draw_keyboard(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();

    // --- top function row (coloured capsules) -----------------------------
    const FUNCTIONS: [(BbkKey, &str, u32); 8] = [
        (BbkKey::OnOff, "开关", 0xD0364A),
        (BbkKey::HomeMenu, "目录", 0x1C8A52),
        (BbkKey::EcSj, "双解", 0x1C8A52),
        (BbkKey::EcSw, "听力", 0x1C8A52),
        (BbkKey::Ce, "汉语", 0xBB8355),
        (BbkKey::Dlg, "英语", 0xBB8355),
        (BbkKey::Download, "下查", 0xAE7A54),
        (BbkKey::Spk, "上查", 0xAE7A54),
    ];
    const FUNCTION_X: [i32; 8] = [259, 359, 460, 563, 668, 775, 882, 990];
    for (index, (key, label, color)) in FUNCTIONS.iter().enumerate() {
        let x = FUNCTION_X[index];
        let style = CapStyle {
            top: tint(*color, 90),
            bottom: shade_color(*color, 30),
            edge: shade_color(*color, 165),
        };
        cap(canvas, x, 708, 76, 50, style);
        canvas.text_centered(label, x, 708, SZ_FKEY, WHITE);
        add_key(&mut keys, *key, x, 708, 76, 50);
    }

    // --- labels above the number row --------------------------------------
    const ABOVE_NUM: [&str; 9] = [
        "复位", "朗文", "朗义", "朗义", "片语", "用法", "句型", "反查", "近查",
    ];
    const NUM_X: [i32; 9] = [159, 259, 359, 459, 561, 662, 766, 873, 986];
    for (index, label) in ABOVE_NUM.iter().enumerate() {
        canvas.text_centered(label, NUM_X[index] + 6, 748, SZ_TAG, INK);
    }

    // --- number row --------------------------------------------------------
    const DIGITS: [(BbkKey, &str); 9] = [
        (BbkKey::Key1, "1"),
        (BbkKey::Key2, "2"),
        (BbkKey::Key3, "3"),
        (BbkKey::Key4, "4"),
        (BbkKey::Key5, "5"),
        (BbkKey::Key6, "6"),
        (BbkKey::Key7, "7"),
        (BbkKey::Key8, "8"),
        (BbkKey::Key9, "9"),
    ];
    for (index, (key, label)) in DIGITS.iter().enumerate() {
        let x = NUM_X[index];
        cap(canvas, x, 792, 62, 46, BEIGE);
        canvas.text_centered(label, x, 791, SZ_NUM, INK);
        add_key(&mut keys, *key, x, 792, 62, 46);
    }
    // The 0 key sits a little higher, as it does on the photograph.
    cap(canvas, 1118, 773, 66, 46, BEIGE);
    canvas.text_centered("0", 1118, 772, SZ_NUM, INK);
    canvas.text_centered("O/I", 1118, 806, SZ_SUB, INK);
    add_key(&mut keys, BbkKey::Key0, 1118, 773, 66, 46);

    // RESET pinhole and the "**" marking above the 0 key.
    canvas.text_centered("RESET", 1113, 674, SZ_RESET, 0xDCE0E7);
    canvas.text_centered("RESET", 1112, 673, SZ_RESET, 0xB4BAC4);
    canvas.ellipse(1121, 706, 8, 7, 0x9AA0A8);
    canvas.ellipse(1121, 706, 6, 5, 0x2B2D31);
    canvas.text_centered("**", 1121, 731, 26, INK);

    // --- QWERTY row --------------------------------------------------------
    const QWERTY: [(BbkKey, &str, &str, &str, &str); 10] = [
        (BbkKey::Q, "Q", "Ac", "", "欧y"),
        (BbkKey::W, "W", "c", "", "词组"),
        (BbkKey::E, "E", "+/-", "", "词性"),
        (BbkKey::R, "R", "%", "", "用法"),
        (BbkKey::T, "T", "·", "", "句型"),
        (BbkKey::Y, "Y", "+", "", "词义"),
        (BbkKey::U, "U", "−", "", "同音"),
        (BbkKey::I, "I", "×", "", "搭配"),
        (BbkKey::O, "O", "÷", "", "缩略"),
        (BbkKey::K, "K", "√", "", "符号"),
    ];
    const QWERTY_X: [i32; 10] = [161, 270, 361, 459, 558, 658, 755, 850, 944, 1036];
    for (index, (key, letter, suffix, superscript, above)) in QWERTY.iter().enumerate() {
        let x = QWERTY_X[index];
        canvas.text_centered(above, x + 4, 830, SZ_TAG, INK);
        letter_cap(
            canvas,
            x,
            872,
            78,
            46,
            KeyText {
                glyph: letter,
                suffix,
                superscript,
            },
        );
        add_key(&mut keys, *key, x, 872, 78, 46);
    }

    // --- function labels under the QWERTY row ------------------------------
    superscript_label(canvas, "sin", "-1", 172, 914);
    superscript_label(canvas, "cos", "-1", 270, 914);
    superscript_label(canvas, "hyp", "", 363, 914);
    superscript_label(canvas, "10", "x", 460, 914);
    superscript_label(canvas, "x", "y", 664, 914);
    superscript_label(canvas, "x", "2", 756, 914);
    superscript_label(canvas, "x", "-1", 850, 914);

    // --- home row ----------------------------------------------------------
    const HOME: [(BbkKey, &str, &str, &str); 9] = [
        (BbkKey::A, "A", "sin", ""),
        (BbkKey::S, "S", "cos", ""),
        (BbkKey::D, "D", "tan", ""),
        (BbkKey::F, "F", "1/x", ""),
        (BbkKey::G, "G", "log", ""),
        (BbkKey::H, "H", "ln", ""),
        (BbkKey::J, "J", "x", "y"),
        (BbkKey::X, "X", "y", "x"),
        (BbkKey::N, "N", "Mc", ""),
    ];
    const HOME_X: [i32; 9] = [161, 269, 374, 475, 574, 672, 767, 856, 946];
    for (index, (key, letter, suffix, superscript)) in HOME.iter().enumerate() {
        let x = HOME_X[index];
        letter_cap(
            canvas,
            x,
            952,
            84,
            46,
            KeyText {
                glyph: letter,
                suffix,
                superscript,
            },
        );
        add_key(&mut keys, *key, x, 952, 84, 46);
    }
    const HOME_TAGS: [(&str, i32); 4] = [("Caps", 163), ("in", 272), ("nPr", 384), ("nCr", 496)];
    for (label, x) in HOME_TAGS {
        canvas.text_centered(label, x, 994, SZ_TAG, INK);
    }

    // --- bottom letter row -------------------------------------------------
    const BOTTOM: [(BbkKey, &str, &str); 7] = [
        (BbkKey::Z, "Z", "("),
        (BbkKey::X, "X", ")"),
        (BbkKey::C, "C", ""),
        (BbkKey::V, "V", "M+"),
        (BbkKey::B, "B", "M−"),
        (BbkKey::N, "N", "Mc"),
        (BbkKey::M, "M", "Mr"),
    ];
    const BOTTOM_X: [i32; 7] = [164, 273, 385, 497, 615, 731, 842];
    for (index, (key, letter, suffix)) in BOTTOM.iter().enumerate() {
        let x = BOTTOM_X[index];
        letter_cap(
            canvas,
            x,
            1030,
            88,
            46,
            KeyText {
                glyph: letter,
                suffix,
                superscript: "",
            },
        );
        add_key(&mut keys, *key, x, 1030, 88, 46);
    }

    // --- purple command row ------------------------------------------------
    const COMMANDS: [(BbkKey, &str, i32, i32); 8] = [
        (BbkKey::Zy, "中英切", 163, 82),
        (BbkKey::Input, "输入法", 267, 82),
        (BbkKey::Help, "辅助", 369, 80),
        (BbkKey::Search, "查找", 469, 80),
        (BbkKey::Insert, "插入", 569, 80),
        (BbkKey::Modify, "修改", 668, 80),
        (BbkKey::Del, "删除", 766, 80),
        (BbkKey::Enter, "输入", 904, 156),
    ];
    for (key, label, x, width) in COMMANDS {
        cap(canvas, x, 1095, width, 38, PURPLE);
        canvas.text_centered(label, x, 1094, SZ_PURPLE, WHITE);
        add_key(&mut keys, key, x, 1095, width, 38);
    }

    // --- EXP / 码字 key ----------------------------------------------------
    let exp = Rect {
        x: 1090,
        y: 822,
        width: 76,
        height: 64,
    };
    canvas.rounded(exp, 16, KEY_EDGE);
    canvas.rounded_vgrad(
        Rect {
            x: exp.x + 2,
            y: exp.y + 2,
            width: exp.width - 4,
            height: exp.height - 4,
        },
        14,
        KEY_FACE_TOP,
        KEY_FACE_BOTTOM,
    );
    canvas.line(1097, 852, 1159, 852, 1, KEY_EDGE);
    canvas.text_centered("Exp", 1128, 837, SZ_EXP, INK);
    canvas.text_centered("码/字", 1128, 869, 24, INK);
    add_key(&mut keys, BbkKey::Input, 1128, 854, 76, 64);

    // --- navigation cluster ------------------------------------------------
    // Centres measured on the photograph; the four arrow keys are rounded
    // picks, the two page keys are circular.
    const NAV: [(BbkKey, (i32, i32), i32, i32); 6] = [
        (BbkKey::Up, (0, -1), 1034, 945),
        (BbkKey::PgUp, (0, -1), 1135, 932),
        (BbkKey::Left, (-1, 0), 969, 1010),
        (BbkKey::Right, (1, 0), 1098, 1006),
        (BbkKey::Down, (0, 1), 1034, 1070),
        (BbkKey::PgDn, (1, 0), 1138, 1075),
    ];
    for (key, direction, x, y) in NAV {
        let double = matches!(key, BbkKey::PgUp | BbkKey::PgDn);
        if double {
            canvas.ellipse_alpha(x + 1, y + 4, 31, 31, 0x000000, 55);
            canvas.ellipse(x, y, 31, 31, NAV_EDGE);
            canvas.ellipse(x, y, 30, 30, 0xC6C7D1);
            canvas.ellipse(x, y, 29, 29, NAV_EDGE);
            canvas.ellipse_vgrad(x, y, 27, 27, NAV_TOP, NAV_BOTTOM);
            canvas.ellipse_alpha(x, y - 14, 14, 4, WHITE, 40);
            let (dx, dy) = direction;
            for offset in [-7, 7] {
                let (ox, oy) = (x + dx * offset, y + dy * offset);
                canvas.triangle(ox, oy, 12, direction, NAV_EDGE);
                canvas.triangle(ox, oy, 10, direction, WHITE);
            }
        } else {
            canvas.pick(x + 1, y + 4, 29, direction, 0x9AA0AE);
            canvas.pick(x, y, 29, direction, NAV_EDGE);
            canvas.pick_vgrad(x, y, 27, direction, NAV_TOP, NAV_BOTTOM);
            canvas.triangle(x, y, 12, direction, NAV_EDGE);
            canvas.triangle(x, y, 10, direction, WHITE);
        }
        add_key(&mut keys, key, x, y, 62, 60);
    }

    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polygon_fills_its_interior() {
        let mut canvas = Canvas::new();
        canvas.poly(&[(100, 100), (160, 100), (130, 160)], 0xFF0000);
        assert_eq!(canvas.pixels[120 * SOURCE_WIDTH + 130], 0xFF0000);
        assert_eq!(canvas.pixels[105 * SOURCE_WIDTH + 130], 0xFF0000);
        assert_ne!(canvas.pixels[155 * SOURCE_WIDTH + 105], 0xFF0000);
    }
}
