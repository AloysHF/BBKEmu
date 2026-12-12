//! Code-drawn BBK shells.
//!
//! Every visual element is produced from raster primitives and pre-rasterized
//! glyphs. Each model is drawn in the pixel space of its own reference
//! photograph, so the hand-measured key layouts, silk-screen labels and body
//! mouldings line up with the real device without rescaling the source art.

use bbkemu_core::input::BbkKey;
use bbkemu_core::model::BbkModel;
use image::{imageops::FilterType, ImageBuffer, Rgb};

use super::{KeyRegion, Rect};

mod bbk4980;
mod bbk4988;
mod font;

/// Letter, suffix and superscript sizes shared by the key caps of both models.
pub(super) const SZ_LETTER: u8 = 42;
pub(super) const SZ_SUB: u8 = 20;
pub(super) const SZ_MATH: u8 = 20;
pub(super) const SZ_SUP: u8 = 14;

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
    width: usize,
    height: usize,
    pixels: Vec<u32>,
}

impl Canvas {
    pub(super) fn new(width: usize, height: usize, backdrop: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![backdrop; width * height],
        }
    }

    fn put(&mut self, x: i32, y: i32, color: u32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        self.pixels[y as usize * self.width + x as usize] = color;
    }

    fn blend(&mut self, x: i32, y: i32, color: u32, alpha: u32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 || alpha == 0 {
            return;
        }
        let index = y as usize * self.width + x as usize;
        self.pixels[index] = mix(color, self.pixels[index], alpha, 255 - alpha);
    }

    fn fill(&mut self, rect: Rect, color: u32) {
        let x1 = (rect.x + rect.width).min(self.width);
        let y1 = (rect.y + rect.height).min(self.height);
        for y in rect.y.min(self.height)..y1 {
            for x in rect.x.min(self.width)..x1 {
                self.pixels[y * self.width + x] = color;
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
        let x1 = (rect.x + rect.width).min(self.width);
        let y1 = (rect.y + rect.height).min(self.height);
        let radius = radius.min(rect.width / 2).min(rect.height / 2) as i32;
        let left = rect.x as i32;
        let top = rect.y as i32;
        for y in rect.y.min(self.height)..y1 {
            let color = color(y - rect.y);
            let dy = if (y as i32) < top + radius {
                top + radius - y as i32
            } else if (y as i32) >= top + rect.height as i32 - radius {
                y as i32 - (top + rect.height as i32 - radius - 1)
            } else {
                0
            };
            for x in rect.x.min(self.width)..x1 {
                let dx = if (x as i32) < left + radius {
                    left + radius - x as i32
                } else if (x as i32) >= left + rect.width as i32 - radius {
                    x as i32 - (left + rect.width as i32 - radius - 1)
                } else {
                    0
                };
                if dx == 0 || dy == 0 || dx * dx + dy * dy <= radius * radius {
                    self.pixels[y * self.width + x] = color;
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
        let x1 = (outer.x + outer.width).min(self.width);
        let y1 = (outer.y + outer.height).min(self.height);
        for y in outer.y.min(self.height)..y1 {
            for x in outer.x.min(self.width)..x1 {
                if !inside_rounded(x, y, outer, r_out) {
                    continue;
                }
                if inside_rounded(x, y, inner, r_in) {
                    continue;
                }
                self.pixels[y * self.width + x] = color;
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

    /// One glyph per line, centred on `center_x`; used for the vertical
    /// legends beside the A4988 navigation pad.
    fn text_vertical_centered(
        &mut self,
        text: &str,
        center_x: i32,
        center_y: i32,
        size: u8,
        color: u32,
    ) {
        let count = text.chars().count().max(1) as i32;
        let step = size as i32 + 2;
        let top = center_y - count * step / 2;
        for (index, ch) in text.chars().enumerate() {
            let buffer = ch.to_string();
            self.text_centered(
                &buffer,
                center_x,
                top + index as i32 * step + step / 2,
                size,
                color,
            );
        }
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
                    || pixel_x >= self.width as i32
                    || pixel_y < 0
                    || pixel_y >= self.height as i32
                {
                    continue;
                }
                let index = pixel_y as usize * self.width + pixel_x as usize;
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
            let start = row * self.width + crop_x;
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
// Key caps shared by both models
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub(super) struct CapStyle {
    pub(super) top: u32,
    pub(super) bottom: u32,
    pub(super) edge: u32,
    /// Colour of the gloss band across the top of the cap; derived from `top`
    /// when left unset.
    pub(super) band: Option<u32>,
    pub(super) rim: u32,
}

/// Draw a capsule key: contact shadow, rim, printed outline, gradient face and
/// a gloss band across the top.
pub(super) fn cap(
    canvas: &mut Canvas,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
    style: CapStyle,
) {
    let rx = width / 2;
    let ry = height / 2;
    canvas.ellipse_alpha(center_x + 1, center_y + 5, rx + 2, ry + 2, 0x000000, 55);
    canvas.rounded(
        Rect::centered(
            center_x as usize,
            center_y as usize,
            (width + 5) as usize,
            (height + 5) as usize,
        ),
        (ry + 3) as usize,
        style.rim,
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
    canvas.rounded(
        band,
        band.height / 2,
        style.band.unwrap_or_else(|| tint(style.top, 90)),
    );
    let shade = Rect {
        x: face.x + 7,
        y: face.y + face.height.saturating_sub(5),
        width: face.width.saturating_sub(14),
        height: 3,
    };
    canvas.rounded(shade, 2, shade_color(style.bottom, 25));
}

pub(super) fn add_key(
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

/// The printed text of a key: the big glyph, the small suffix tucked under its
/// right shoulder, and an optional superscript such as `sin⁻¹`.
pub(super) struct KeyText<'a> {
    pub(super) glyph: &'a str,
    pub(super) suffix: &'a str,
    pub(super) superscript: &'a str,
}

/// A capsule key with a big letter on the left and a small suffix at the
/// bottom right, exactly like the printed letter keys.
#[allow(clippy::too_many_arguments)]
pub(super) fn letter_cap(
    canvas: &mut Canvas,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
    size: u8,
    style: CapStyle,
    ink: u32,
    text: KeyText<'_>,
) {
    let KeyText {
        glyph: letter,
        suffix,
        superscript,
    } = text;
    cap(canvas, center_x, center_y, width, height, style);
    let letter_width = Canvas::text_width(letter, size);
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
    canvas.text_sheared(letter, left, center_y + 12, size, ink, 0.08);
    if !suffix.is_empty() {
        canvas.text(suffix, left + letter_width + 1, center_y + 13, SZ_SUB, ink);
    }
    if !superscript.is_empty() {
        canvas.text(
            superscript,
            left + letter_width + suffix_width,
            center_y + 7,
            SZ_SUP,
            ink,
        );
    }
}

/// Centred label with a raised superscript, e.g. "sin⁻¹" or "10ˣ".
#[allow(clippy::too_many_arguments)]
pub(super) fn superscript_label(
    canvas: &mut Canvas,
    base: &str,
    sup: &str,
    base_size: u8,
    sup_size: u8,
    ink: u32,
    center_x: i32,
    y: i32,
) {
    let base_width = Canvas::text_width(base, base_size);
    let sup_width = if sup.is_empty() {
        0
    } else {
        Canvas::text_width(sup, sup_size)
    };
    let left = center_x - (base_width + sup_width) / 2;
    canvas.text(base, left, y, base_size, ink);
    if !sup.is_empty() {
        canvas.text(sup, left + base_width, y - 8, sup_size, ink);
    }
}

// ---------------------------------------------------------------------------
// Model dispatch
// ---------------------------------------------------------------------------

/// Draw one model's shell, returning the clickable key regions.
pub(super) fn draw(model: &BbkModel, canvas: &mut Canvas, screen: Rect) -> Vec<KeyRegion> {
    if model.id == bbk4988::MODEL_ID {
        bbk4988::draw(canvas, screen)
    } else {
        bbk4980::draw(canvas, screen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polygon_fills_its_interior() {
        let mut canvas = Canvas::new(1297, 1212, 0xEFF1F4);
        canvas.poly(&[(100, 100), (160, 100), (130, 160)], 0xFF0000);
        assert_eq!(canvas.pixels[120 * 1297 + 130], 0xFF0000);
        assert_eq!(canvas.pixels[105 * 1297 + 130], 0xFF0000);
        assert_ne!(canvas.pixels[155 * 1297 + 105], 0xFF0000);
    }
}
