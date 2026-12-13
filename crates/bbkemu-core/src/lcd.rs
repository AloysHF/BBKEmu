//! LCD display emulation (159x96 monochrome), plus the model-neutral frame
//! that frontends render from.

pub const LCD_WIDTH: usize = 159;
pub const LCD_HEIGHT: usize = 96;
pub const FRAMEBUFFER_SIZE: usize = LCD_WIDTH * LCD_HEIGHT;

/// LCD display orientation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LcdOrientation {
    /// Normal portrait orientation (159x96)
    Portrait,
    /// Swapped landscape orientation (96x159)
    Landscape,
}

impl LcdOrientation {
    /// Get the display width for this orientation
    pub fn width(&self) -> usize {
        match self {
            Self::Portrait => LCD_WIDTH,
            Self::Landscape => LCD_HEIGHT,
        }
    }

    /// Get the display height for this orientation
    pub fn height(&self) -> usize {
        match self {
            Self::Portrait => LCD_HEIGHT,
            Self::Landscape => LCD_WIDTH,
        }
    }
}

/// LCD color theme
#[derive(Clone, Copy)]
pub struct LcdTheme {
    /// Background color (RGB565)
    pub bg: u16,
    /// Foreground color (RGB565)
    pub fg: u16,
    /// Ghosting effect intensity (0 = off, higher = more ghosting)
    pub ghosting: u8,
}

impl LcdTheme {
    pub const GREY: Self = Self {
        bg: 0xD6DA,
        fg: 0x0000,
        ghosting: 20,
    };
    pub const GREEN: Self = Self {
        bg: 0x96E1,
        fg: 0x0882,
        ghosting: 20,
    };
    pub const BLUE: Self = Self {
        bg: 0x3EDD,
        fg: 0x09A8,
        ghosting: 20,
    };
    pub const YELLOW: Self = Self {
        bg: 0xF72C,
        fg: 0x2920,
        ghosting: 20,
    };

    /// Generate a random LCD color theme with sufficient contrast.
    ///
    /// Ensures each RGB channel of the background is at least 18 units
    /// brighter than the foreground, matching the hardware LCD behavior.
    pub fn random() -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();

        // Simple LCG seeded from system time
        let mut state = seed as u64;
        let mut next = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((state >> 33) & 0xFFFF) as u16
        };

        loop {
            let bg = next();
            let fg = next();
            let bg_r = ((bg >> 11) & 0x1F) as i16;
            let bg_g = ((bg >> 6) & 0x1F) as i16;
            let bg_b = (bg & 0x1F) as i16;
            let fg_r = ((fg >> 11) & 0x1F) as i16;
            let fg_g = ((fg >> 6) & 0x1F) as i16;
            let fg_b = (fg & 0x1F) as i16;
            if bg_r >= fg_r + 18 && bg_g >= fg_g + 18 && bg_b >= fg_b + 18 {
                return Self {
                    bg,
                    fg,
                    ghosting: 20,
                };
            }
        }
    }
}

/// LCD framebuffer
pub struct Lcd {
    /// Pixel buffer (true = foreground, false = background)
    pixels: [bool; FRAMEBUFFER_SIZE],
    /// Ghosting effect accumulator
    ghosting: [i8; FRAMEBUFFER_SIZE],
    /// Cursor X position
    cursor_x: u8,
    /// Cursor Y position
    cursor_y: u8,
    /// Whether the display has been updated since last render
    dirty: bool,
}

impl Default for Lcd {
    fn default() -> Self {
        Self::new()
    }
}

impl Lcd {
    pub fn new() -> Self {
        Self {
            pixels: [false; FRAMEBUFFER_SIZE],
            ghosting: [0; FRAMEBUFFER_SIZE],
            cursor_x: 0,
            cursor_y: 0,
            dirty: true,
        }
    }

    /// Clear the entire display
    pub fn clear(&mut self) {
        self.pixels.fill(false);
        self.dirty = true;
    }

    /// Set a single pixel
    pub fn set_pixel(&mut self, x: u8, y: u8, color: bool) {
        if (x as usize) < LCD_WIDTH && (y as usize) < LCD_HEIGHT {
            self.pixels[y as usize * LCD_WIDTH + x as usize] = color;
            self.dirty = true;
        }
    }

    /// Get a single pixel
    pub fn get_pixel(&self, x: u8, y: u8) -> bool {
        if (x as usize) < LCD_WIDTH && (y as usize) < LCD_HEIGHT {
            self.pixels[y as usize * LCD_WIDTH + x as usize]
        } else {
            false
        }
    }

    /// Set cursor position
    pub fn set_cursor(&mut self, x: u8, y: u8) {
        self.cursor_x = x;
        self.cursor_y = y;
    }

    /// Get cursor X position
    pub fn cursor_x(&self) -> u8 {
        self.cursor_x
    }

    /// Get cursor Y position
    pub fn cursor_y(&self) -> u8 {
        self.cursor_y
    }

    /// Draw a character at cursor position and advance cursor
    pub fn draw_char(&mut self, ch: u8, font: &FontData) {
        if let Some(glyph) = font.get_glyph(ch) {
            for row in 0..font.height {
                for col in 0..font.width {
                    if glyph.get_pixel(col, row) {
                        self.set_pixel(self.cursor_x + col, self.cursor_y + row, true);
                    }
                }
            }
            self.cursor_x = self.cursor_x.saturating_add(font.width);
        }
    }

    /// Draw a string at cursor position
    pub fn draw_string(&mut self, s: &[u8], font: &FontData) {
        for &ch in s {
            self.draw_char(ch, font);
        }
    }

    /// Fill a rectangle
    pub fn fill_rect(&mut self, x: u8, y: u8, w: u8, h: u8, color: bool) {
        for dy in 0..h {
            for dx in 0..w {
                self.set_pixel(x + dx, y + dy, color);
            }
        }
    }

    /// Scroll the display up by N lines
    pub fn scroll_up(&mut self, lines: u8) {
        let offset = lines as usize * LCD_WIDTH;
        if offset < FRAMEBUFFER_SIZE {
            self.pixels.copy_within(offset.., 0);
            self.pixels[FRAMEBUFFER_SIZE - offset..].fill(false);
        }
        self.dirty = true;
    }

    /// Render to RGB565 buffer for frontend display
    pub fn render(&self, buf: &mut [u16], theme: &LcdTheme) {
        for (i, pixel) in buf.iter_mut().enumerate().take(FRAMEBUFFER_SIZE) {
            let color = if self.pixels[i] { theme.fg } else { theme.bg };
            *pixel = color;
        }
    }

    /// Render to RGB565 buffer with specified orientation
    pub fn render_with_orientation(
        &self,
        buf: &mut [u16],
        theme: &LcdTheme,
        orientation: LcdOrientation,
    ) {
        match orientation {
            LcdOrientation::Portrait => self.render(buf, theme),
            LcdOrientation::Landscape => {
                // Rotate 90 degrees clockwise: pixel[x][y] -> pixel[y][LCD_WIDTH-1-x]
                for y in 0..LCD_HEIGHT {
                    for x in 0..LCD_WIDTH {
                        let src_idx = y * LCD_WIDTH + x;
                        let dst_idx = x * LCD_HEIGHT + (LCD_HEIGHT - 1 - y);
                        buf[dst_idx] = if self.pixels[src_idx] {
                            theme.fg
                        } else {
                            theme.bg
                        };
                    }
                }
            }
        }
    }

    /// Render with ghosting effect
    pub fn render_with_ghosting(
        &mut self,
        buf: &mut [u16],
        pixels: &[bool; FRAMEBUFFER_SIZE],
        theme: &LcdTheme,
    ) {
        let bg_r = ((theme.bg >> 11) & 0x1F) as i16;
        let bg_g = ((theme.bg >> 6) & 0x1F) as i16;
        let bg_b = (theme.bg & 0x1F) as i16;
        let fg_r = ((theme.fg >> 11) & 0x1F) as i16;
        let fg_g = ((theme.fg >> 6) & 0x1F) as i16;
        let fg_b = (theme.fg & 0x1F) as i16;

        for (i, pixel) in buf.iter_mut().enumerate().take(FRAMEBUFFER_SIZE) {
            // Update ghosting accumulator
            if pixels[i] {
                if self.ghosting[i] < theme.ghosting as i8 {
                    self.ghosting[i] += 1;
                }
            } else if self.ghosting[i] > 0 {
                self.ghosting[i] -= 1;
            }

            // Blend colors
            let a = self.ghosting[i] as f32 / theme.ghosting.max(1) as f32;
            let r = ((1.0 - a) * bg_r as f32 + a * fg_r as f32) as u16 & 0x1F;
            let g = ((1.0 - a) * bg_g as f32 + a * fg_g as f32) as u16 & 0x1F;
            let b = ((1.0 - a) * bg_b as f32 + a * fg_b as f32) as u16 & 0x1F;
            *pixel = (r << 11) | (g << 6) | b;
        }
    }

    /// Get pixel buffer reference
    pub fn pixels(&self) -> &[bool; FRAMEBUFFER_SIZE] {
        &self.pixels
    }

    /// The current display as a model-neutral frame. Lit pixels map to the
    /// darkest shade, exactly as the panel draws them.
    pub fn frame(&self) -> Frame {
        Frame::from_mono(&self.pixels, LCD_WIDTH, LCD_HEIGHT)
    }

    /// Check if display has been updated
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Clear dirty flag
    pub fn clear_dirty(&mut self) {
        self.dirty = false;
    }
}

/// How a panel encodes one pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// Indexed shades: one byte per pixel, each value in `0..levels`.
    Shade,
    /// Direct colour: one little-endian RGB565 word per pixel.
    Rgb565,
}

impl PixelFormat {
    /// Bytes one pixel occupies in a frame buffer.
    pub const fn bytes(self) -> usize {
        match self {
            Self::Shade => 1,
            Self::Rgb565 => 2,
        }
    }
}

/// The size and shading of a panel, independent of the machine driving it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    /// Panel width in pixels.
    pub width: usize,
    /// Panel height in pixels.
    pub height: usize,
    /// Distinct shades per pixel: 2 for the monochrome A-series, 4 for the
    /// 7980's two-bit grey panel. Unused by direct-colour panels.
    pub levels: u8,
    /// How a pixel is encoded.
    pub format: PixelFormat,
}

impl Geometry {
    /// A monochrome panel of the given size.
    pub const fn monochrome(width: usize, height: usize) -> Self {
        Self::shades(width, height, 2)
    }

    /// An indexed panel with the given number of shades.
    pub const fn shades(width: usize, height: usize, levels: u8) -> Self {
        Self {
            width,
            height,
            levels,
            format: PixelFormat::Shade,
        }
    }

    /// A direct-colour RGB565 panel.
    pub const fn rgb565(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            levels: 0,
            format: PixelFormat::Rgb565,
        }
    }

    /// Number of pixels in one frame.
    pub const fn pixels(self) -> usize {
        self.width * self.height
    }

    /// Bytes one whole frame occupies.
    pub const fn bytes(self) -> usize {
        self.pixels() * self.format.bytes()
    }

    /// Whether the panel carries colour instead of indexed shades.
    pub const fn is_color(self) -> bool {
        matches!(self.format, PixelFormat::Rgb565)
    }
}

/// One decoded panel frame.
///
/// For indexed panels the pixels are row-major, one byte per pixel, and each
/// value is in `0..levels`. Shade `0` is the lightest (the paper of a
/// reflective LCD) and `levels - 1` the darkest (the ink). The A-series maps
/// its unlit pixels to `0` and its lit pixels to `1`; the 7980's two-bit
/// framebuffer already stores `0` for a cleared pixel, so a blank panel is all
/// zeroes.
///
/// For direct-colour panels the buffer holds two bytes per pixel, little-endian
/// RGB565, and [`Frame::rgb`] is the accessor. Either way the row order is the
/// one the user sees, never the scan order of the glass: a model whose panel is
/// mounted rotated normalises that during capture.
pub struct Frame {
    geometry: Geometry,
    /// Pixels, row-major, in the panel's own encoding.
    pub pixels: Vec<u8>,
}

impl Frame {
    /// Build a frame from its geometry and a full row-major pixel buffer. The
    /// pixel values are trusted to stay in `0..levels`.
    pub fn new(geometry: Geometry, pixels: Vec<u8>) -> Self {
        Self { geometry, pixels }
    }

    /// A blank frame of the given geometry: the lightest shade, or black.
    pub fn blank(geometry: Geometry) -> Self {
        Self {
            pixels: vec![0; geometry.bytes()],
            geometry,
        }
    }

    /// A monochrome frame from an A-series bit plane: `true` means lit, which
    /// is the darkest shade, so it maps to `levels - 1`.
    pub fn from_mono(pixels: &[bool], width: usize, height: usize) -> Self {
        let mut frame = Self::blank(Geometry::monochrome(width, height));
        for (index, &lit) in pixels.iter().enumerate() {
            frame.pixels[index] = if lit { 1 } else { 0 };
        }
        frame
    }

    /// Panel width in pixels.
    pub fn width(&self) -> usize {
        self.geometry.width
    }

    /// Panel height in pixels.
    pub fn height(&self) -> usize {
        self.geometry.height
    }

    /// Number of distinct shades per pixel; zero for a direct-colour panel.
    pub fn levels(&self) -> u8 {
        self.geometry.levels
    }

    /// The frame's geometry.
    pub fn geometry(&self) -> Geometry {
        self.geometry
    }

    /// Shade at a pixel; out-of-range points, and every point of a
    /// direct-colour frame, read as the lightest shade.
    pub fn shade(&self, x: usize, y: usize) -> u8 {
        if self.geometry.is_color() || x >= self.geometry.width || y >= self.geometry.height {
            return 0;
        }
        self.pixels[y * self.geometry.width + x]
    }

    /// RGB565 colour at a pixel; `None` for an indexed frame or an
    /// out-of-range point.
    pub fn rgb(&self, x: usize, y: usize) -> Option<u16> {
        if !self.geometry.is_color() || x >= self.geometry.width || y >= self.geometry.height {
            return None;
        }
        let offset = (y * self.geometry.width + x) * 2;
        Some(u16::from_le_bytes([
            self.pixels[offset],
            self.pixels[offset + 1],
        ]))
    }

    /// Whether nothing at all is drawn: every pixel is at the lightest shade,
    /// or every colour is black.
    pub fn is_blank(&self) -> bool {
        self.pixels.iter().all(|&level| level == 0)
    }
}

/// Bitmap font data
pub struct FontData {
    pub width: u8,
    pub height: u8,
    /// Glyph data, each glyph is width*height bits packed into bytes
    glyphs: Vec<u8>,
}

impl FontData {
    pub fn new(width: u8, height: u8) -> Self {
        Self {
            width,
            height,
            glyphs: vec![0; 256 * (width as usize * height as usize).div_ceil(8)],
        }
    }

    /// Get glyph bitmap for a character
    pub fn get_glyph(&self, ch: u8) -> Option<GlyphView<'_>> {
        let glyph_size = (self.width as usize * self.height as usize).div_ceil(8);
        let offset = ch as usize * glyph_size;
        if offset + glyph_size <= self.glyphs.len() {
            Some(GlyphView {
                data: &self.glyphs[offset..offset + glyph_size],
                width: self.width,
                height: self.height,
            })
        } else {
            None
        }
    }
}

/// View into a single glyph's bitmap data
pub struct GlyphView<'a> {
    data: &'a [u8],
    width: u8,
    height: u8,
}

impl<'a> GlyphView<'a> {
    /// Check if a pixel is set in the glyph
    pub fn get_pixel(&self, x: u8, y: u8) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let bit = y as usize * self.width as usize + x as usize;
        let byte = bit / 8;
        let bit = bit % 8;
        if byte < self.data.len() {
            (self.data[byte] >> (7 - bit)) & 1 != 0
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The neutral shade order is light-first: `0` is the paper, `levels - 1`
    /// the ink. The A-series lit pixel is ink, so it maps to the darker shade.
    #[test]
    fn a_monochrome_frame_maps_lit_pixels_to_the_dark_shade() {
        let frame = Frame::from_mono(&[false, true, false], 3, 1);
        assert_eq!(frame.levels(), 2);
        assert_eq!(&frame.pixels, &[0, 1, 0]);
        assert!(!frame.is_blank());
    }

    /// A cleared panel reads all `0`, the lightest shade, and counts as blank.
    #[test]
    fn a_blank_frame_is_all_light() {
        let frame = Frame::blank(Geometry::monochrome(4, 2));
        assert!(frame.is_blank());
        assert_eq!(frame.shade(0, 0), 0);
        assert_eq!(frame.shade(3, 1), 0);
    }

    /// A direct-colour panel stores two bytes per pixel and reads them back as
    /// RGB565 words; the indexed shade accessor has no meaning there.
    #[test]
    fn a_direct_colour_frame_stores_rgb565_words() {
        let geometry = Geometry::rgb565(2, 2);
        assert_eq!(geometry.format, PixelFormat::Rgb565);
        assert_eq!(geometry.bytes(), 8);

        let mut frame = Frame::blank(geometry);
        assert!(frame.is_blank());
        frame.pixels = vec![0x21, 0xf8, 0x00, 0x00, 0xff, 0xff, 0x00, 0x08];

        assert_eq!(frame.rgb(0, 0), Some(0xf821));
        assert_eq!(frame.rgb(1, 0), Some(0x0000));
        assert_eq!(frame.rgb(0, 1), Some(0xffff));
        assert_eq!(frame.rgb(1, 1), Some(0x0800));
        assert_eq!(frame.rgb(2, 0), None);
        assert_eq!(frame.shade(0, 0), 0);
        assert!(!frame.is_blank());
    }

    /// An indexed frame has no colour to report, so every point reads `None`.
    #[test]
    fn an_indexed_frame_reports_no_colour() {
        let frame = Frame::from_mono(&[true, false], 2, 1);
        assert!(!frame.geometry().is_color());
        assert_eq!(frame.rgb(0, 0), None);
    }
}
