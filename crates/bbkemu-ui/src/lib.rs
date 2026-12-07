//! Code-drawn A4980 device shell with a live LCD overlay.
//!
//! The skin is rendered entirely from raster primitives and embedded glyph
//! data — no image assets are loaded at runtime. A frontend copies its static
//! shell pixels, overlays the current 159x96 LCD framebuffer into the screen
//! rectangle, and optionally dims the key that is currently pressed.

use anyhow::{Context, Result};
use bbkemu_core::input::BbkKey;
use bbkemu_core::lcd::{LCD_HEIGHT, LCD_WIDTH};

mod code_skin;

/// Source-space dimensions, matched to the A4980 reference photograph so all
/// hand-measured key/screen coordinates can be used directly.
const SOURCE_WIDTH: usize = 1297;
const SOURCE_HEIGHT: usize = 1212;

/// The device silhouette inside the source canvas. Everything outside this box
/// is the empty backdrop of the photograph and is cropped away, so the shell
/// fills the window edge to edge like a real device photo.
const DEVICE_X: usize = 58;
const DEVICE_Y: usize = 42;
const DEVICE_WIDTH: usize = 1182;
const DEVICE_HEIGHT: usize = 1144;

const HEIGHT_PER_SCALE: usize = 150;

pub const DEFAULT_DEVICE_SCALE: u32 = 4;
pub const DEFAULT_DEVICE_SIZE: (usize, usize) = (
    DEVICE_WIDTH * DEFAULT_DEVICE_SCALE as usize * HEIGHT_PER_SCALE / DEVICE_HEIGHT,
    DEFAULT_DEVICE_SCALE as usize * HEIGHT_PER_SCALE,
);

#[derive(Clone, Copy, Debug)]
struct Rect {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

impl Rect {
    fn centered(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self {
            x: x.saturating_sub(width / 2),
            y: y.saturating_sub(height / 2),
            width,
            height,
        }
    }

    fn contains(self, x: usize, y: usize) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

#[derive(Clone, Copy)]
struct SkinSpec {
    /// Source-space rectangle of the monochrome LCD glass.
    screen: Rect,
    lcd_background: u32,
    lcd_foreground: u32,
}

fn spec() -> SkinSpec {
    // Measured from the reference photograph: x=175..872, y=189..505.
    SkinSpec {
        screen: Rect {
            x: 175,
            y: 189,
            width: 697,
            height: 316,
        },
        // Sampled from the unpowered glass in the photograph: ~#718677.
        lcd_background: 0x0076_897A,
        lcd_foreground: 0x0010_1410,
    }
}

/// Pixel-space button definition used for hit testing and press feedback.
#[derive(Clone, Copy, Debug)]
struct KeyRegion {
    key: BbkKey,
    rect: Rect,
}

/// A static A4980 shell plus live LCD/key highlighting.
pub struct DeviceSkin {
    width: usize,
    height: usize,
    pixels: Vec<u32>,
    spec: SkinSpec,
    keys: Vec<KeyRegion>,
}

impl DeviceSkin {
    /// Render the shell at `display_scale` (same scale meaning as the LCD
    /// window: 4 produces a 600px-tall device image by default).
    pub fn code(display_scale: u32) -> Result<Self> {
        anyhow::ensure!(
            display_scale > 0,
            "device skin scale must be greater than zero"
        );
        let height = (display_scale as usize)
            .checked_mul(HEIGHT_PER_SCALE)
            .context("device skin height overflow")?;
        let width = DEVICE_WIDTH
            .checked_mul(height)
            .context("device skin width overflow")?
            / DEVICE_HEIGHT;
        let spec = spec();
        let mut canvas = code_skin::Canvas::new();
        let keys = code_skin::draw_a4980(&mut canvas, spec.screen);
        let pixels = canvas.resize(
            (DEVICE_X, DEVICE_Y, DEVICE_WIDTH, DEVICE_HEIGHT),
            width,
            height,
        );

        Ok(Self {
            width,
            height,
            pixels,
            spec,
            keys,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Draw the shell, live LCD and pressed-key feedback into `output`.
    pub fn render_into(
        &self,
        lcd: &[bool; LCD_WIDTH * LCD_HEIGHT],
        pressed: Option<BbkKey>,
        output: &mut Vec<u32>,
    ) {
        output.clear();
        output.extend_from_slice(&self.pixels);
        self.render_lcd(output, lcd);
        if let Some(key) = pressed {
            if let Some(region) = self.keys.iter().find(|region| region.key == key) {
                self.darken(output, region.rect);
            }
        }
    }

    /// Translate a window-buffer coordinate into a BBK key press.
    pub fn hit_test(&self, x: usize, y: usize) -> Option<BbkKey> {
        if x >= self.width || y >= self.height {
            return None;
        }
        // Round instead of truncating: at the default scale a buffer pixel is
        // almost two source pixels wide, and truncation pushed clicks along
        // the right and bottom edges of a cap onto the neighbouring key.
        let source_x = (x * DEVICE_WIDTH + self.width / 2) / self.width + DEVICE_X;
        let source_y = (y * DEVICE_HEIGHT + self.height / 2) / self.height + DEVICE_Y;
        self.keys
            .iter()
            .find(|region| region.rect.contains(source_x, source_y))
            .map(|region| region.key)
    }

    fn render_lcd(&self, output: &mut [u32], lcd: &[bool; LCD_WIDTH * LCD_HEIGHT]) {
        let screen = self.spec.screen;
        let x0 = self.scale_x(screen.x);
        let y0 = self.scale_y(screen.y);
        let x1 = self.scale_x(screen.x + screen.width);
        let y1 = self.scale_y(screen.y + screen.height);

        for y in y0..y1 {
            let source_y = (y - y0) * LCD_HEIGHT / (y1 - y0);
            for x in x0..x1 {
                let source_x = (x - x0) * LCD_WIDTH / (x1 - x0);
                let pixel = lcd[source_y * LCD_WIDTH + source_x];
                output[y * self.width + x] = if pixel {
                    self.spec.lcd_foreground
                } else {
                    self.spec.lcd_background
                };
            }
        }
    }

    fn darken(&self, output: &mut [u32], region: Rect) {
        let x0 = self.scale_x(region.x);
        let y0 = self.scale_y(region.y);
        let x1 = self.scale_x(region.x + region.width).min(self.width);
        let y1 = self.scale_y(region.y + region.height).min(self.height);
        for y in y0..y1 {
            for x in x0..x1 {
                let pixel = output[y * self.width + x];
                let r = ((pixel >> 16) & 0xFF) * 3 / 4;
                let g = ((pixel >> 8) & 0xFF) * 3 / 4;
                let b = (pixel & 0xFF) * 3 / 4;
                output[y * self.width + x] = (r << 16) | (g << 8) | b;
            }
        }
    }

    /// Source-space x to buffer x, relative to the cropped device box.
    fn scale_x(&self, x: usize) -> usize {
        x.saturating_sub(DEVICE_X) * self.width / DEVICE_WIDTH
    }

    /// Source-space y to buffer y, relative to the cropped device box.
    fn scale_y(&self, y: usize) -> usize {
        y.saturating_sub(DEVICE_Y) * self.height / DEVICE_HEIGHT
    }
}

/// Render the shell into an RGB buffer for frontend/screenshot use.
pub fn render_rgb(output: &[u32]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(output.len() * 3);
    for &pixel in output {
        rgb.push(((pixel >> 16) & 0xFF) as u8);
        rgb.push(((pixel >> 8) & 0xFF) as u8);
        rgb.push((pixel & 0xFF) as u8);
    }
    rgb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_device_size_matches_the_device_aspect() {
        let (width, height) = DEFAULT_DEVICE_SIZE;
        assert_eq!(height, 600);
        // 1182x1144 device box, i.e. the shell fills the window with no margin.
        assert_eq!(width, 619);
    }

    #[test]
    fn the_rendered_shell_reaches_every_edge() {
        let skin = DeviceSkin::code(2).expect("skin must render");
        let width = skin.width();
        let height = skin.height();
        let corner = skin.pixels[0];
        // The crop is tight, so the shell must cover the outermost rows and
        // columns instead of leaving a backdrop frame around the device.
        let bottom_row = &skin.pixels[(height - 1) * width..height * width];
        assert!(bottom_row.iter().any(|&pixel| pixel != corner));
        let right_column = (0..height).map(|y| skin.pixels[y * width + width - 1]);
        assert!(right_column.into_iter().any(|pixel| pixel != corner));
    }

    /// Every drawn key must be clickable: the centre of its region has to
    /// hit-test back to that same key, at every scale the frontend uses.
    #[test]
    fn every_key_region_is_clickable() {
        for scale in [1, 2, 4] {
            let skin = DeviceSkin::code(scale).expect("skin must render");
            for region in &skin.keys {
                let centre_x = region.rect.x + region.rect.width / 2;
                let centre_y = region.rect.y + region.rect.height / 2;
                let buffer_x = skin.scale_x(centre_x);
                let buffer_y = skin.scale_y(centre_y);
                assert_eq!(
                    skin.hit_test(buffer_x, buffer_y),
                    Some(region.key),
                    "{} must be clickable at scale {scale}",
                    region.key.name()
                );
            }
        }
    }

    /// The keyboard deck has no dead spots inside a cap: clicks at the centre
    /// and at 1/4 and 3/4 across every key all land on that key.
    #[test]
    fn the_keyboard_deck_covers_every_cap() {
        let skin = DeviceSkin::code(4).expect("skin must render");
        let mut misses = Vec::new();
        for region in &skin.keys {
            for dx in [1, 2, 3] {
                for dy in [1, 2, 3] {
                    let x = region.rect.x + region.rect.width * dx / 4;
                    let y = region.rect.y + region.rect.height * dy / 4;
                    let hit = skin.hit_test(skin.scale_x(x), skin.scale_y(y));
                    if hit != Some(region.key) {
                        misses.push((region.key.name(), x, y, hit.map(|key| key.name())));
                    }
                }
            }
        }
        assert!(misses.is_empty(), "dead clicks on key caps: {misses:?}");
    }

    #[test]
    fn skin_renders_and_lcd_overlay_is_visible() {
        let skin = DeviceSkin::code(1).expect("skin must render");
        assert_eq!(skin.width(), 154);
        assert_eq!(skin.height(), 150);

        let mut output = Vec::new();
        let blank = [false; LCD_WIDTH * LCD_HEIGHT];
        skin.render_into(&blank, None, &mut output);
        let blank_buffer = output.clone();

        // At small scales the LCD is downsampled, so compare whole buffers
        // instead of probing a single pixel.
        let filled = [true; LCD_WIDTH * LCD_HEIGHT];
        skin.render_into(&filled, None, &mut output);
        assert_ne!(
            blank_buffer, output,
            "LCD overlay must change the screen rectangle"
        );

        // Everything that changed must sit inside the screen rectangle.
        let screen_x0 = skin.scale_x(skin.spec.screen.x);
        let screen_y0 = skin.scale_y(skin.spec.screen.y);
        let screen_x1 = skin.scale_x(skin.spec.screen.x + skin.spec.screen.width);
        let screen_y1 = skin.scale_y(skin.spec.screen.y + skin.spec.screen.height);
        for y in 0..skin.height() {
            for x in 0..skin.width() {
                if blank_buffer[y * skin.width + x] != output[y * skin.width + x] {
                    assert!(
                        (screen_x0..screen_x1).contains(&x) && (screen_y0..screen_y1).contains(&y),
                        "pixel ({x}, {y}) changed outside the screen rectangle"
                    );
                }
            }
        }
    }

    #[test]
    fn hit_test_maps_the_screen_center_to_no_key() {
        let skin = DeviceSkin::code(2).expect("skin must render");
        let x = skin.scale_x(skin.spec.screen.x) + 2;
        let y = skin.scale_y(skin.spec.screen.y) + 2;
        assert_eq!(skin.hit_test(x, y), None);
    }
}
