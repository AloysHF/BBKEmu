//! Code-drawn BBK shells.
//!
//! Every visual element is produced from raster primitives and pre-rasterized
//! glyphs. Each model is drawn in the pixel space of its own reference
//! photograph, so the hand-measured key layouts, silk-screen labels and body
//! mouldings line up with the real device without rescaling the source art.

use bbkemu_core::input::BbkKey;
use bbkemu_core::model::BbkModel;

use super::{KeyRegion, Rect};

mod bbk3288;
mod bbk3289;
mod bbk3680;
mod bbk3980;
mod bbk3988;
mod bbk4668;
mod bbk4680;
mod bbk4980;
mod bbk4988;
mod bbk5980;
mod bbk5988;
mod bbk6980;
mod bbk6988;
mod bbk717;
mod bbk739;
mod bbk757;
mod bbk758;
mod bbk759;
mod bbk767;
mod bbk768;
mod bbk777;
mod bbk7980;
mod bbk7xx;
mod bbk9188;
mod bbk9288;
mod bbk9288s;
mod bbk9288t;
mod bbk9388;
mod bbk9588;
mod bbk9688;
mod bbk_a100;
mod bbk_t800;
mod bbk_t900;
mod font;
mod kit;

/// Glyph sizes stored in the generated font table. `font::glyph` only knows
/// exact sizes; when a shell asks for an in-between size the nearest stored
/// glyph is returned together with the scale factor that stretches it to the
/// requested size.
const GLYPH_SIZES: [u8; 20] = [
    14, 18, 20, 22, 24, 26, 28, 30, 32, 34, 36, 38, 42, 44, 52, 54, 62, 78, 96, 104,
];

fn glyph_scaled(ch: char, size: u8) -> Option<(&'static font::Glyph, f32)> {
    if let Some(glyph) = font::glyph(ch, size) {
        return Some((glyph, 1.0));
    }
    let mut best: Option<(u8, &'static font::Glyph)> = None;
    for candidate in GLYPH_SIZES {
        if let Some(glyph) = font::glyph(ch, candidate) {
            let distance = (i32::from(candidate) - i32::from(size)).abs();
            let replace = match best {
                None => true,
                Some((current, _)) => distance < (i32::from(current) - i32::from(size)).abs(),
            };
            if replace {
                best = Some((candidate, glyph));
            }
        }
    }
    best.map(|(actual, glyph)| (glyph, size as f32 / actual as f32))
}

fn mix(first: u32, second: u32, first_weight: u32, second_weight: u32) -> u32 {
    let total = first_weight + second_weight;
    let channel = |shift: u32| {
        (((first >> shift) & 0xFFu32) * first_weight
            + ((second >> shift) & 0xFFu32) * second_weight)
            / total
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

fn tint(color: u32, weight: u32) -> u32 {
    mix(color, 0xFFFFFF, 255 - weight, weight)
}

// ---------------------------------------------------------------------------
// Canvas
// ---------------------------------------------------------------------------

#[derive(Clone)]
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

    /// Decode an embedded reference photograph (PNG) into a canvas of exactly
    /// `width` x `height` pixels. Transparent pixels are composited over the
    /// backdrop so the silhouette blends into the window background.
    pub(super) fn from_photo(
        bytes: &[u8],
        width: usize,
        height: usize,
        backdrop: u32,
    ) -> Option<Self> {
        let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
            .ok()?
            .to_rgba8();
        if image.width() as usize != width || image.height() as usize != height {
            return None;
        }
        let mut canvas = Self::new(width, height, backdrop);
        for (pixel, rgba) in canvas.pixels.iter_mut().zip(image.pixels()) {
            let alpha = u32::from(rgba[3]);
            if alpha == 0 {
                continue;
            }
            let color = (u32::from(rgba[0]) << 16) | (u32::from(rgba[1]) << 8) | u32::from(rgba[2]);
            *pixel = if alpha == 255 {
                color
            } else {
                mix(color, *pixel, alpha, 255 - alpha)
            };
        }
        Some(canvas)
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

    /// Rounded rectangle with an individual radius per corner, ordered
    /// top-left, top-right, bottom-right, bottom-left. The 4988 silhouette is
    /// narrower at the lid than at the deck and pinches in at the hinge, so a
    /// single radius cannot trace it.
    fn rounded_corners_paint(
        &mut self,
        rect: Rect,
        radii: [usize; 4],
        color: impl Fn(usize) -> u32,
    ) {
        let x1 = (rect.x + rect.width).min(self.width);
        let y1 = (rect.y + rect.height).min(self.height);
        for y in rect.y.min(self.height)..y1 {
            let color = color(y - rect.y);
            for x in rect.x.min(self.width)..x1 {
                if inside_rounded_corners(x, y, rect, radii) {
                    self.pixels[y * self.width + x] = color;
                }
            }
        }
    }

    fn rounded_corners_vgrad(&mut self, rect: Rect, radii: [usize; 4], top: u32, bottom: u32) {
        let span = rect.height.max(1) - 1;
        self.rounded_corners_paint(rect, radii, |row| {
            let weight = row.min(span) as u32;
            mix(top, bottom, span as u32 - weight, weight)
        });
    }

    fn rounded_corners_ring(
        &mut self,
        rect: Rect,
        radii: [usize; 4],
        thickness: usize,
        color: u32,
    ) {
        let inner = Rect {
            x: rect.x + thickness,
            y: rect.y + thickness,
            width: rect.width.saturating_sub(thickness * 2),
            height: rect.height.saturating_sub(thickness * 2),
        };
        let inner_radii = radii.map(|r| r.saturating_sub(thickness));
        let x1 = (rect.x + rect.width).min(self.width);
        let y1 = (rect.y + rect.height).min(self.height);
        for y in rect.y.min(self.height)..y1 {
            for x in rect.x.min(self.width)..x1 {
                if !inside_rounded_corners(x, y, rect, radii) {
                    continue;
                }
                if inside_rounded_corners(x, y, inner, inner_radii) {
                    continue;
                }
                self.pixels[y * self.width + x] = color;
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

    fn ellipse_vgrad(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, top: u32, bottom: u32) {
        let span = (ry * 2).max(1);
        self.ellipse_paint(cx, cy, rx, ry, |_, row| {
            let weight = ((row + ry) * 255 / span).clamp(0, 255) as u32;
            mix(top, bottom, 255 - weight, weight)
        });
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

    /// Elliptical arc: the part of the `rx`/`ry` ellipse outline of the given
    /// `thickness` whose polar angle lies between `start` and `end` degrees
    /// (0 at the right, growing clockwise on screen).
    #[allow(clippy::too_many_arguments)]
    fn ellipse_arc(
        &mut self,
        cx: i32,
        cy: i32,
        rx: i32,
        ry: i32,
        thickness: i32,
        start: f32,
        end: f32,
        color: u32,
    ) {
        for y in cy - ry..=cy + ry {
            for x in cx - rx..=cx + rx {
                if !in_ellipse(x, y, cx, cy, rx, ry) {
                    continue;
                }
                if in_ellipse(x, y, cx, cy, rx - thickness, ry - thickness) {
                    continue;
                }
                let mut angle = ((y - cy) as f32).atan2((x - cx) as f32).to_degrees();
                if angle < 0.0 {
                    angle += 360.0;
                }
                if angle >= start && angle <= end {
                    self.put(x, y, color);
                }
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
                if point_in_polygon(points, x, y) {
                    self.put(x, y, color);
                }
            }
        }
    }

    /// Polygon filled with a vertical gradient, used for the D-shaped shoulder
    /// caps whose flat edge and curved side have to be painted as one shape.
    fn poly_vgrad(&mut self, points: &[(i32, i32)], top: u32, bottom: u32) {
        if points.len() < 3 {
            return;
        }
        let min_x = points.iter().map(|p| p.0).min().unwrap_or(0);
        let max_x = points.iter().map(|p| p.0).max().unwrap_or(0);
        let min_y = points.iter().map(|p| p.1).min().unwrap_or(0);
        let max_y = points.iter().map(|p| p.1).max().unwrap_or(0);
        let span = (max_y - min_y).max(1) as u32;
        for y in min_y..=max_y {
            let down = ((y - min_y) as u32 * 255) / span;
            let color = mix(top, bottom, 255 - down, down);
            for x in min_x..=max_x {
                if point_in_polygon(points, x, y) {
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
            match glyph_scaled(ch, size) {
                Some((glyph, scale)) => {
                    if index + 1 == count {
                        width += (glyph.x_offset as f32 * scale).round() as i32
                            + (glyph.width as f32 * scale).round() as i32;
                    } else {
                        width += (glyph.advance as f32 * scale).round() as i32;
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
        self.text_sheared_scaled(text, x, baseline, size, color, shear, 1.0);
    }

    /// Sheared text with an optional horizontal stretch. The 9588's silk
    /// screen prints a wide brand wordmark and a wide URL, so their glyphs are
    /// stretched sideways to match the ink width on the photograph.
    #[allow(clippy::too_many_arguments)]
    fn text_sheared_scaled(
        &mut self,
        text: &str,
        x: i32,
        baseline: i32,
        size: u8,
        color: u32,
        shear: f32,
        stretch: f32,
    ) {
        let mut pen = x;
        for ch in text.chars() {
            match glyph_scaled(ch, size) {
                Some((glyph, scale)) => {
                    let horizontal = stretch * scale;
                    let origin_x = pen + (glyph.x_offset as f32 * horizontal) as i32;
                    let origin_y = baseline + (glyph.y_offset as f32 * scale) as i32;
                    self.draw_glyph(
                        glyph, origin_x, origin_y, baseline, color, shear, horizontal, scale,
                    );
                    pen += (glyph.advance as f32 * horizontal).round() as i32;
                }
                None => pen += (size as f32 * stretch / 2.0) as i32,
            }
        }
    }

    /// Bold text: the glyph is stamped on a small grid, the way the shells
    /// thicken their legends to match the weight printed on the device.
    #[allow(clippy::too_many_arguments)]
    fn text_bold(
        &mut self,
        text: &str,
        x: i32,
        baseline: i32,
        size: u8,
        color: u32,
        weight_x: i32,
        weight_y: i32,
    ) {
        for dy in 0..weight_y {
            for dx in 0..weight_x {
                self.text(text, x + dx, baseline + dy, size, color);
            }
        }
    }

    /// Centred variant of [`Canvas::text_bold`].
    #[allow(clippy::too_many_arguments)]
    fn text_centered_bold(
        &mut self,
        text: &str,
        center_x: i32,
        center_y: i32,
        size: u8,
        color: u32,
        weight_x: i32,
        weight_y: i32,
    ) {
        for dy in 0..weight_y {
            for dx in 0..weight_x {
                self.text_centered(
                    text,
                    center_x + dx - (weight_x - 1) / 2,
                    center_y + dy - (weight_y - 1) / 2,
                    size,
                    color,
                );
            }
        }
    }

    /// Stretched bold text on a horizontally stretched face, for legends
    /// printed wider than the base font.
    #[allow(clippy::too_many_arguments)]
    fn text_centered_bold_stretched(
        &mut self,
        text: &str,
        center_x: i32,
        center_y: i32,
        size: u8,
        color: u32,
        shear: f32,
        stretch: f32,
        weight_x: i32,
        weight_y: i32,
    ) {
        for dy in 0..weight_y {
            for dx in 0..weight_x {
                self.text_centered_stretched(
                    text,
                    center_x + dx - (weight_x - 1) / 2,
                    center_y + dy - (weight_y - 1) / 2,
                    size,
                    color,
                    shear,
                    stretch,
                );
            }
        }
    }

    /// Draw the status on the glass before scaling the complete device.
    pub(super) fn preview_notice(&mut self, model: &BbkModel, screen: Rect) {
        let x = (screen.x + screen.width / 2) as i32;
        let y = (screen.y + screen.height / 2) as i32;
        let size = (screen.width / 15).min(screen.height / 5) as u8;
        let offset = i32::from(size) * 4 / 5;
        let ink = model.panel_shades[1];
        self.text_centered(model.id, x, y - offset, size, ink);
        self.text_centered("当前机型未实际支持", x, y + offset, size, ink);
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
        self.text_centered_stretched(text, center_x, center_y, size, color, shear, 1.0);
    }

    #[allow(clippy::too_many_arguments)]
    fn text_centered_stretched(
        &mut self,
        text: &str,
        center_x: i32,
        center_y: i32,
        size: u8,
        color: u32,
        shear: f32,
        stretch: f32,
    ) {
        let width = (Self::text_width(text, size) as f32 * stretch).round() as i32;
        let (top, bottom) = text.chars().filter_map(|ch| glyph_scaled(ch, size)).fold(
            (i32::MAX, i32::MIN),
            |(top, bottom), (glyph, scale)| {
                (
                    top.min((glyph.y_offset as f32 * scale) as i32),
                    bottom.max(((glyph.y_offset + glyph.height as i32) as f32 * scale) as i32),
                )
            },
        );
        if top == i32::MAX {
            return;
        }
        let baseline = center_y - (top + bottom) / 2;
        self.text_sheared_scaled(
            text,
            center_x - width / 2,
            baseline,
            size,
            color,
            shear,
            stretch,
        );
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

    #[allow(clippy::too_many_arguments)]
    fn draw_glyph(
        &mut self,
        glyph: &font::Glyph,
        x: i32,
        y: i32,
        baseline: i32,
        color: u32,
        shear: f32,
        stretch: f32,
        scale_y: f32,
    ) {
        let out_width = (glyph.width as f32 * stretch).ceil() as i32;
        let out_height = (glyph.height as f32 * scale_y).ceil() as i32;
        for row in 0..out_height {
            let pixel_y = y + row;
            let slant = if shear == 0.0 {
                0
            } else {
                (shear * (baseline - pixel_y) as f32) as i32
            };
            let source_row =
                (((row as f32 + 0.5) / scale_y) as usize).min(glyph.height.saturating_sub(1));
            for column in 0..out_width {
                let source_column =
                    (((column as f32 + 0.5) / stretch) as usize).min(glyph.width.saturating_sub(1));
                let alpha = glyph.alpha[source_row * glyph.width + source_column] as u32;
                if alpha == 0 {
                    continue;
                }
                let pixel_x = x + column + slant;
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
    ///
    /// The resampling is a self-contained Lanczos-3 pass in `f64` with its own
    /// sine series, so the shell pixels are identical on every platform: a
    /// platform `sinf` (MSVC CRT, glibc, ...) can differ in the last bit, which
    /// is enough to flip a rounded pixel and change the shell fingerprint.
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
        let resized = lanczos3_resize(&raw, crop_width, crop_height, width, height);
        resized
            .as_chunks::<3>()
            .0
            .iter()
            .map(|pixel| ((pixel[0] as u32) << 16) | ((pixel[1] as u32) << 8) | pixel[2] as u32)
            .collect()
    }
}

/// Sine of `x` using a Taylor series after reduction to `[-pi, pi]`.
///
/// The Lanczos kernel only evaluates `sin` on arguments up to about `3*pi`, so
/// eleven odd terms keep the absolute error below `2e-13` — far inside the
/// rounding margin of an 8-bit channel — while avoiding the platform libm.
fn sin_series(mut x: f64) -> f64 {
    let turn = std::f64::consts::TAU;
    x -= (x / turn).round() * turn;
    let x2 = x * x;
    let mut term = x;
    let mut sum = x;
    let mut n = 1.0f64;
    while n < 12.0 {
        term *= -x2 / ((2.0 * n) * (2.0 * n + 1.0));
        sum += term;
        n += 1.0;
    }
    sum
}

fn sinc(x: f64) -> f64 {
    let a = x * std::f64::consts::PI;
    if x == 0.0 {
        1.0
    } else {
        sin_series(a) / a
    }
}

fn lanczos3_kernel(x: f64) -> f64 {
    if x.abs() < 3.0 {
        sinc(x) * sinc(x / 3.0)
    } else {
        0.0
    }
}

/// The Lanczos-3 taps for output index `out` along an axis of `out_len`
/// samples resampled from `in_len` samples: `(input index, normalised weight)`.
fn lanczos3_taps(in_len: usize, out_len: usize, out: usize) -> Vec<(usize, f64)> {
    let ratio = in_len as f64 / out_len as f64;
    let sratio = if ratio < 1.0 { 1.0 } else { ratio };
    let support = 3.0 * sratio;
    let center = (out as f64 + 0.5) * ratio;
    let left = ((center - support).floor() as i64).clamp(0, in_len as i64 - 1) as usize;
    let right = ((center + support).ceil() as i64).clamp(left as i64 + 1, in_len as i64) as usize;
    let center = center - 0.5;
    let mut taps: Vec<(usize, f64)> = (left..right)
        .map(|i| (i, lanczos3_kernel((i as f64 - center) / sratio)))
        .collect();
    let sum: f64 = taps.iter().map(|&(_, w)| w).sum();
    for (_, w) in &mut taps {
        *w /= sum;
    }
    taps
}

/// Resample an RGB8 buffer with Lanczos-3, vertically first into an `f64`
/// intermediate and then horizontally, rounding each channel to nearest.
fn lanczos3_resize(
    source: &[u8],
    source_width: usize,
    source_height: usize,
    width: usize,
    height: usize,
) -> Vec<u8> {
    let mut vertical = vec![0.0f64; source_width * height * 3];
    for out_y in 0..height {
        let taps = lanczos3_taps(source_height, height, out_y);
        for x in 0..source_width {
            for channel in 0..3 {
                let mut value = 0.0;
                for &(i, weight) in &taps {
                    value += source[(i * source_width + x) * 3 + channel] as f64 * weight;
                }
                vertical[(out_y * source_width + x) * 3 + channel] = value;
            }
        }
    }
    let mut out = vec![0u8; width * height * 3];
    for out_x in 0..width {
        let taps = lanczos3_taps(source_width, width, out_x);
        for y in 0..height {
            for channel in 0..3 {
                let mut value = 0.0;
                for &(i, weight) in &taps {
                    value += vertical[(y * source_width + i) * 3 + channel] * weight;
                }
                out[(y * width + out_x) * 3 + channel] = value.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// Even-odd test for a point against a closed polygon.
fn point_in_polygon(points: &[(i32, i32)], x: i32, y: i32) -> bool {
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
    inside
}

/// Per-corner rounded-rectangle test. `radii` is ordered top-left, top-right,
/// bottom-right, bottom-left.
fn inside_rounded_corners(x: usize, y: usize, rect: Rect, radii: [usize; 4]) -> bool {
    if x < rect.x || y < rect.y || x >= rect.x + rect.width || y >= rect.y + rect.height {
        return false;
    }
    let ix = x as i32;
    let iy = y as i32;
    let left = rect.x as i32;
    let top = rect.y as i32;
    let right = (rect.x + rect.width) as i32;
    let bottom = (rect.y + rect.height) as i32;
    let limit = (rect.width / 2).min(rect.height / 2);
    let r = radii.map(|r| r.min(limit) as i32);
    let (dx, dy, radius) = if ix < left + r[0] && iy < top + r[0] {
        (left + r[0] - ix, top + r[0] - iy, r[0])
    } else if ix >= right - r[1] && iy < top + r[1] {
        (ix - (right - r[1] - 1), top + r[1] - iy, r[1])
    } else if ix >= right - r[2] && iy >= bottom - r[2] {
        (ix - (right - r[2] - 1), iy - (bottom - r[2] - 1), r[2])
    } else if ix < left + r[3] && iy >= bottom - r[3] {
        (left + r[3] - ix, iy - (bottom - r[3] - 1), r[3])
    } else {
        return true;
    };
    dx * dx + dy * dy <= radius * radius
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
}

/// Draw an oval key: printed outline and a gradient face, nothing more. Both
/// reference photos show a flat cap whose only relief is the face gradient; a
/// rim, a drop shadow or a gloss band across the top all read as plastic that
/// is not there in the photos.
///
/// The cap is an ellipse rather than a rounded rectangle. With radius
/// `height / 2` a rounded rectangle is a stadium, and a stadium keeps a flat
/// run between its two end arcs along the top and bottom edges; painted with a
/// 1 px outline that run comes out as a bar under every key, which is what the
/// keys used to have. An ellipse tapers to a point at both ends and the outline
/// follows it.
///
/// The only thing drawn outside the requested oval is the 1 px `edge` outline,
/// which is what keeps neighbouring caps from fusing.
pub(super) fn cap(
    canvas: &mut Canvas,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
    style: CapStyle,
) {
    let (rx, ry) = (width / 2, height / 2);
    canvas.ellipse(center_x, center_y, rx + 1, ry + 1, style.edge);
    canvas.ellipse_vgrad(center_x, center_y, rx, ry, style.top, style.bottom);
}

/// Draw a rounded-rectangle key cap with a 1 px `edge` outline, the
/// counterpart of [`cap`] for keyboards whose caps are squarer than ovals.
pub(super) fn round_cap(
    canvas: &mut Canvas,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
    radius: usize,
    style: CapStyle,
) {
    let left = center_x - width / 2;
    let top = center_y - height / 2;
    let outer = Rect {
        x: left.max(0) as usize,
        y: top.max(0) as usize,
        width: (width + 2).max(1) as usize,
        height: (height + 2).max(1) as usize,
    };
    let inner = Rect {
        x: (left + 1).max(0) as usize,
        y: (top + 1).max(0) as usize,
        width: width.max(1) as usize,
        height: height.max(1) as usize,
    };
    canvas.rounded(outer, radius + 1, style.edge);
    canvas.rounded_vgrad(inner, radius, style.top, style.bottom);
}

pub(super) fn add_key(
    keys: &mut Vec<KeyRegion>,
    key: BbkKey,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
) {
    add_key_code(keys, key, key as u8, center_x, center_y, width, height);
}

/// Register a clickable key by its device code. The A-series uses the `BbkKey`
/// discriminant; the 7980 passes the matrix position in `code` and a harmless
/// placeholder `key`.
pub(super) fn add_key_code(
    keys: &mut Vec<KeyRegion>,
    key: BbkKey,
    code: u8,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
) {
    keys.push(KeyRegion {
        key,
        code,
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
/// bottom right, exactly like the printed letter keys. `stretch` widens the
/// letter face, `sub_size` and `sup_size` scale with the source photo the
/// shell is drawn in.
#[allow(clippy::too_many_arguments)]
pub(super) fn letter_cap(
    canvas: &mut Canvas,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
    size: u8,
    stretch: f32,
    sub_size: u8,
    sup_size: u8,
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
    let letter_width = (Canvas::text_width(letter, size) as f32 * stretch).round() as i32;
    let suffix_width = if suffix.is_empty() {
        0
    } else {
        Canvas::text_width(suffix, sub_size)
    };
    let sup_width = if superscript.is_empty() {
        0
    } else {
        Canvas::text_width(superscript, sup_size)
    };
    let total = letter_width + suffix_width + sup_width + 2;
    let left = center_x - total / 2;
    let baseline = center_y + height * 13 / 100;
    // The printed legends lean slightly to the right and are printed in a
    // heavy face, so the glyphs are stamped on a small grid to thicken them.
    for dy in 0..2 {
        for dx in 0..3 {
            canvas.text_sheared_scaled(letter, left + dx, baseline + dy, size, ink, 0.08, stretch);
        }
    }
    if !suffix.is_empty() {
        for dy in 0..2 {
            for dx in 0..2 {
                canvas.text(
                    suffix,
                    left + letter_width + 1 + dx,
                    baseline + height * 2 / 100 + dy,
                    sub_size,
                    ink,
                );
            }
        }
    }
    if !superscript.is_empty() {
        for dx in 0..2 {
            canvas.text(
                superscript,
                left + letter_width + suffix_width + dx,
                center_y + height * 4 / 100,
                sup_size,
                ink,
            );
        }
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
    superscript_label_raised(canvas, base, sup, base_size, sup_size, ink, center_x, y, 8);
}

/// [`superscript_label`] with an explicit rise of the superscript, for shells
/// whose source photo is large enough that 8 px is no longer the right lift.
#[allow(clippy::too_many_arguments)]
pub(super) fn superscript_label_raised(
    canvas: &mut Canvas,
    base: &str,
    sup: &str,
    base_size: u8,
    sup_size: u8,
    ink: u32,
    center_x: i32,
    y: i32,
    rise: i32,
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
        canvas.text(sup, left + base_width, y - rise, sup_size, ink);
    }
}

// ---------------------------------------------------------------------------
// Model dispatch
// ---------------------------------------------------------------------------

/// Draw one model's shell, returning the clickable key regions.
pub(super) fn draw(model: &BbkModel, canvas: &mut Canvas, screen: Rect) -> Vec<KeyRegion> {
    if model.id == bbk4988::MODEL_ID {
        bbk4988::draw(canvas, screen)
    } else if model.id == bbk7980::MODEL_ID {
        bbk7980::draw(canvas, screen)
    } else {
        debug_assert_eq!(model.id, bbk4980::MODEL_ID);
        bbk4980::draw(canvas, screen)
    }
}

/// Draw the 9588 shell. It is not part of the `BbkModel` table — it runs its
/// own JZ4740 machine — so it has its own entry point.
pub(super) fn draw_9588(canvas: &mut Canvas) -> Vec<KeyRegion> {
    bbk9588::draw(canvas)
}

/// The 9588's silhouette and panel glass, in its own 1804x2824 source space.
pub(super) const BODY_9588: Rect = bbk9588::BODY;
pub(super) const GLASS_9588: Rect = bbk9588::GLASS;
pub(super) const MODEL_ID_9588: &str = bbk9588::MODEL_ID;

/// Geometry and drawing entry point of a reference-measured shell.
pub(super) struct NewShell {
    pub(super) source: (usize, usize),
    pub(super) device: Rect,
    pub(super) glass: Rect,
    pub(super) colour: bool,
    /// Original model photograph (PNG) used as the shell backdrop.
    pub(super) photo: Option<&'static [u8]>,
    /// Source-space rectangle of the two-page touch board, if the model has one.
    pub(super) board: Option<Rect>,
    pub(super) draw: fn(&mut Canvas) -> Vec<KeyRegion>,
}

// Interpolate between printed boundaries in the original photograph. The
// last knot is the exclusive edge of the grid. Clamp within each page.
fn axis(pixel: usize, knots: &[(usize, usize)]) -> u32 {
    for pair in knots.windows(2) {
        let (start, cell) = pair[0];
        let (end, next) = pair[1];
        if pixel < end {
            return (cell + pixel.saturating_sub(start) * (next - cell) / (end - start)) as u32;
        }
    }
    (knots[knots.len() - 1].1 - 1) as u32
}

pub(super) fn board_cell(model: &str, x: usize, y: usize) -> Option<(u32, u32)> {
    let (col, row) = match model {
        // The left page pairs a two-cell phoneme with a three-cell word.
        // The firmware selects a row before testing the printed hit boxes.
        "T800" if x < 674 => (
            axis(
                x,
                &[
                    (136, 0),
                    (195, 2),
                    (255, 5),
                    (264, 6),
                    (325, 8),
                    (386, 11),
                    (396, 12),
                    (456, 14),
                    (516, 17),
                    (524, 18),
                    (580, 20),
                    (639, 23),
                    (674, 27),
                ],
            ),
            axis(
                y,
                &[
                    (97, 0),
                    (126, 4),
                    (134, 5),
                    (173, 8),
                    (187, 10),
                    (227, 13),
                    (241, 15),
                    (281, 18),
                    (295, 20),
                    (335, 23),
                    (349, 25),
                    (390, 28),
                    (410, 30),
                    (450, 34),
                    (465, 35),
                    (509, 39),
                    (519, 40),
                    (562, 44),
                    (573, 45),
                    (615, 49),
                    (626, 50),
                    (670, 54),
                    (679, 55),
                    (723, 59),
                    (734, 60),
                    (777, 64),
                    (788, 65),
                    (830, 68),
                    (891, 72),
                ],
            ),
        ),
        "T800" if x >= 775 => (
            axis(x, &[(775, 27), (815, 31), (1239, 51), (1305, 54)]),
            axis(
                y,
                &[
                    (95, 0),
                    (138, 5),
                    (299, 20),
                    (491, 37),
                    (544, 43),
                    (578, 47),
                    (598, 50),
                    (796, 70),
                    (870, 72),
                ],
            ),
        ),
        "T900" if x < 603 => (
            axis(x, &[(102, 0), (596, 26), (603, 27)]),
            axis(
                y,
                &[
                    (86, 0),
                    (315, 21),
                    (539, 42),
                    (595, 47),
                    (754, 62),
                    (860, 72),
                ],
            ),
        ),
        "T900" if x >= 702 => (
            axis(x, &[(702, 27), (758, 31), (1158, 51), (1216, 54)]),
            axis(
                y,
                &[
                    (78, 0),
                    (131, 5),
                    (280, 19),
                    (510, 39),
                    (611, 49),
                    (825, 69),
                    (875, 72),
                ],
            ),
        ),
        // The plastic hinge is not a page.
        _ => return None,
    };
    Some((col, row))
}

macro_rules! new_shells {
    ($($module:ident => $id:literal),* $(,)?) => {
        /// Look up the measured shell of one of the newer models by its id.
        pub(super) fn new_shell(id: &str) -> Option<NewShell> {
            match id {
                $($id => Some(NewShell {
                    source: $module::SOURCE,
                    device: $module::DEVICE,
                    glass: $module::GLASS,
                    colour: $module::COLOUR,
                    photo: None,
                    board: None,
                    draw: $module::draw,
                }),)*
                "A100" => Some(NewShell {
                    source: bbk_a100::SOURCE,
                    device: bbk_a100::DEVICE,
                    glass: bbk_a100::GLASS,
                    colour: bbk_a100::COLOUR,
                    photo: bbk_a100::PHOTO,
                    board: None,
                    draw: bbk_a100::draw,
                }),
                "T800" => Some(NewShell {
                    source: bbk_t800::SOURCE,
                    device: bbk_t800::DEVICE,
                    glass: bbk_t800::GLASS,
                    colour: bbk_t800::COLOUR,
                    photo: bbk_t800::PHOTO,
                    board: bbk_t800::BOARD,
                    draw: bbk_t800::draw,
                }),
                "T900" => Some(NewShell {
                    source: bbk_t900::SOURCE,
                    device: bbk_t900::DEVICE,
                    glass: bbk_t900::GLASS,
                    colour: bbk_t900::COLOUR,
                    photo: bbk_t900::PHOTO,
                    board: bbk_t900::BOARD,
                    draw: bbk_t900::draw,
                }),
                _ => None,
            }
        }
    };
}

new_shells! {
    bbk9288s => "9288S",
    bbk9288t => "9288T",
    bbk9688 => "9688",
    bbk9288 => "9288",
    bbk9188 => "9188",
    bbk6988 => "6988",
    bbk6980 => "6980",
    bbk5988 => "5988",
    bbk5980 => "5980",
    bbk4680 => "4680",
    bbk4668 => "4668",
    bbk3988 => "3988",
    bbk3980 => "3980",
    bbk3680 => "3680",
    bbk3289 => "3289",
    bbk3288 => "3288",
    bbk717 => "717",
    bbk739 => "739",
    bbk757 => "757",
    bbk758 => "758",
    bbk759 => "759",
    bbk767 => "767",
    bbk768 => "768",
    bbk777 => "777",
}

/// Draw the 9388 shell. Like the 9588 it runs its own JZ47x0 machine and has
/// its own entry point.
pub(super) fn draw_9388(canvas: &mut Canvas) -> Vec<KeyRegion> {
    bbk9388::draw(canvas)
}

/// The 9388's silhouette and panel glass, in its own 1073x1466 source space.
pub(super) const BODY_9388: Rect = bbk9388::BODY;
pub(super) const GLASS_9388: Rect = bbk9388::GLASS;
pub(super) const MODEL_ID_9388: &str = bbk9388::MODEL_ID;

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

    /// A cap may paint its 1 px outline but nothing beyond it. It used to carry
    /// a pale rim (5 px wider than the face) and a drop shadow, which together
    /// ate the deck the printed legends sit on between neighbouring keys.
    #[test]
    fn a_cap_paints_nothing_beyond_its_outline() {
        let backdrop = 0x00FF_FFFF;
        let mut canvas = Canvas::new(200, 120, backdrop);
        let style = CapStyle {
            top: 0x0040_4040,
            bottom: 0x0000_0000,
            edge: 0x0010_1010,
        };
        let (cx, cy, w, h) = (100usize, 60usize, 60usize, 40usize);
        cap(&mut canvas, cx as i32, cy as i32, w as i32, h as i32, style);

        // Nothing may be painted outside the oval itself. The cap used to be a
        // rounded rectangle with radius `height / 2`, which leaves a flat run
        // along the bottom edge, and anything drawn on that run stuck out past
        // the end arcs as a bar under the key.
        let (cx, cy) = (cx as i32, cy as i32);
        let (rx, ry) = (w as i32 / 2 + 1, h as i32 / 2 + 1);
        for y in 0..120usize {
            for x in 0..200usize {
                if !in_ellipse(x as i32, y as i32, cx, cy, rx, ry) {
                    assert_eq!(
                        canvas.pixels[y * 200 + x],
                        backdrop,
                        "({x}, {y}) was painted outside the cap outline"
                    );
                }
            }
        }
    }

    /// The cap face is one smooth vertical gradient. It used to carry a gloss
    /// band — a brighter stripe along the top quarter — which no reference
    /// photo has; any stripe breaks the monotonic fall from `top` to `bottom`.
    #[test]
    fn a_cap_face_is_one_smooth_gradient() {
        let mut canvas = Canvas::new(200, 120, 0x00FF_FFFF);
        let style = CapStyle {
            top: 0x00C0_BCB4,
            bottom: 0x0068_645C,
            edge: 0x0010_1010,
        };
        let (cx, cy, w, h) = (100usize, 60usize, 60usize, 40usize);
        cap(&mut canvas, cx as i32, cy as i32, w as i32, h as i32, style);

        let brightness = |x: usize, y: usize| {
            let p = canvas.pixels[y * 200 + x];
            ((p >> 16) & 0xFF) + ((p >> 8) & 0xFF) + (p & 0xFF)
        };
        let (first, last) = (cy - h / 2 + 3, cy + h / 2 - 5);
        for y in first..=last {
            assert!(
                brightness(cx, y + 1) <= brightness(cx, y),
                "the cap face brightens at y={y}: a glossy stripe came back"
            );
        }
    }
}
