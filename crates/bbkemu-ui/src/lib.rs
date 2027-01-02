//! Code-drawn BBK device shells with a live LCD overlay.
//!
//! Most shells are rendered from raster primitives and embedded glyph data;
//! the T800 and T900 shells embed their original product photograph (decoded
//! once at skin construction) with clickable regions measured on it. A
//! frontend copies its static shell pixels, overlays the current panel
//! framebuffer into the screen rectangle, and optionally dims the key that is
//! currently pressed.
//!
//! Every supported model gets its own shell, drawn in the pixel space of its
//! own reference photo: the monochrome A4980 and A4988, the four-shade 7980
//! and the colour 9588.

use anyhow::{Context, Result};
use bbkemu_core::input::BbkKey;
use bbkemu_core::lcd::{Frame, Geometry};
use bbkemu_core::model::{BbkModel, MODEL_4988, MODEL_7980, MODEL_9388, MODEL_9588};

mod code_skin;

const HEIGHT_PER_SCALE: usize = 150;

pub const DEFAULT_DEVICE_SCALE: u32 = 4;

/// Largest device shell at the default scale. Frontends that allocate one
/// buffer for any model use this upper bound.
pub const MAX_DEVICE_SIZE: (usize, usize) = (982, 600);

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
    /// The reference photograph's pixel space, in which the shell is drawn.
    source: Rect,
    /// The device silhouette inside that space. Everything outside this box is
    /// the empty backdrop of the photograph and is cropped away, so the shell
    /// fills the window edge to edge like a real device photo.
    device: Rect,
    /// Source-space rectangle of the LCD glass.
    screen: Rect,
    /// Panel shades, darkest index is the ink. The A-series drives two shades
    /// (light paper, dark ink); the 7980 drives four grey steps.
    lcd_shades: [u32; 4],
}

fn spec(model: &BbkModel) -> SkinSpec {
    if let Some(shell) = code_skin::new_shell(model.id) {
        return SkinSpec {
            source: Rect {
                x: 0,
                y: 0,
                width: shell.source.0,
                height: shell.source.1,
            },
            device: shell.device,
            screen: shell.glass,
            lcd_shades: model.panel_shades,
        };
    }
    if model.id == MODEL_9588.id {
        spec_9588()
    } else if model.id == MODEL_9388.id {
        spec_9388()
    } else if model.id == MODEL_4988.id {
        // Keep the active LCD inside the recessed A4988 glass.
        SkinSpec {
            source: Rect {
                x: 0,
                y: 0,
                width: 2220,
                height: 2666,
            },
            device: Rect {
                x: 2,
                y: 2,
                width: 2216,
                height: 2662,
            },
            screen: Rect {
                x: 324,
                y: 230,
                width: 1572,
                height: 716,
            },
            lcd_shades: model.panel_shades,
        }
    } else if model.id == MODEL_7980.id {
        // Measured on res/7980.png (2238x2683): a tall silver clamshell with a
        // 240x120 four-shade panel; the glass spans x=310..1923, y=203..1055.
        SkinSpec {
            source: Rect {
                x: 0,
                y: 0,
                width: 2238,
                height: 2683,
            },
            device: Rect {
                x: 0,
                y: 0,
                width: 2237,
                height: 2682,
            },
            screen: Rect {
                x: 324,
                y: 223,
                width: 1588,
                height: 829,
            },
            lcd_shades: model.panel_shades,
        }
    } else {
        // Measured on res/4980.png (2181x2550), device from (2,2); the glass
        // spans x=188..1566, y=272..946 and the active panel sits 10 px inside
        // it, leaving the glass edge and its soft inner shadow visible.
        SkinSpec {
            source: Rect {
                x: 0,
                y: 0,
                width: 2181,
                height: 2550,
            },
            device: Rect {
                x: 2,
                y: 2,
                width: 2177,
                height: 2546,
            },
            screen: Rect {
                x: 198,
                y: 282,
                width: 1358,
                height: 654,
            },
            lcd_shades: model.panel_shades,
        }
    }
}

/// The panel a model drives, in its own pixel space: monochrome 159x96 for the
/// A-series, four shades at 240x120 for the 7980. Frontends that show the bare
/// LCD size their buffer and geometry from this.
pub fn panel_geometry(model: &BbkModel) -> Geometry {
    if model.id == "9188" {
        return Geometry::shades(320, 240, 4);
    }
    if model.is_pointread() {
        return Geometry::rgb565(model.lcd_width.into(), model.lcd_height.into());
    }
    if model.is_s1c33() {
        return Geometry::rgb565(model.lcd_width.into(), model.lcd_height.into());
    }
    if let Some(shell) = code_skin::new_shell(model.id) {
        return if shell.colour {
            bbkemu_core::bbk9588::lcd::geometry()
        } else {
            Geometry::monochrome(usize::from(model.lcd_width), usize::from(model.lcd_height))
        };
    }
    if model.id == MODEL_7980.id {
        bbkemu_core::bbk7980::lcd::geometry()
    } else if model.id == MODEL_9588.id || model.id == MODEL_9388.id {
        bbkemu_core::bbk9588::lcd::geometry()
    } else {
        Geometry::monochrome(usize::from(model.lcd_width), usize::from(model.lcd_height))
    }
}

/// Source space and layout of the 9588 reference photo: a JZ4740 machine with
/// a direct-colour panel, so its skin carries no shade palette.
fn spec_9588() -> SkinSpec {
    SkinSpec {
        source: Rect {
            x: 0,
            y: 0,
            width: 1804,
            height: 2824,
        },
        device: code_skin::BODY_9588,
        screen: code_skin::GLASS_9588,
        lcd_shades: [0; 4],
    }
}

/// The 9588's panel: a 240x320 RGB565 portrait display.
pub fn panel_geometry_9588() -> Geometry {
    bbkemu_core::bbk9588::lcd::geometry()
}

/// Source space and layout of the 9388 reference photo: a JZ47x0 machine
/// with a direct-colour panel, so its skin carries no shade palette.
fn spec_9388() -> SkinSpec {
    SkinSpec {
        source: Rect {
            x: 0,
            y: 0,
            width: 2122,
            height: 2914,
        },
        device: code_skin::BODY_9388,
        screen: code_skin::GLASS_9388,
        lcd_shades: [0; 4],
    }
}

/// The 9388's panel: the same 240x320 RGB565 display the 9588 drives.
pub fn panel_geometry_9388() -> Geometry {
    bbkemu_core::bbk9588::lcd::geometry()
}

/// Render the "当前机型未实际支持" preview notice as a standalone screen image
/// in panel pixel space: `panel_geometry(model)` RGB pixels, paper background
/// and the model id plus message in ink. Used when the screen itself is shown
/// (`--lcd-only`) for a preview-only model.
pub fn notice_screen(model: &BbkModel) -> Vec<u32> {
    let panel = panel_geometry(model);
    code_skin::notice_screen(model, panel.width, panel.height)
}

/// Size of the composited device image for `model` at `display_scale`.
pub fn device_size(model: &BbkModel, display_scale: u32) -> Result<(usize, usize)> {
    anyhow::ensure!(
        display_scale > 0,
        "device skin scale must be greater than zero"
    );
    let spec = spec(model);
    let height = (display_scale as usize)
        .checked_mul(HEIGHT_PER_SCALE)
        .context("device skin height overflow")?;
    let width = spec
        .device
        .width
        .checked_mul(height)
        .context("device skin width overflow")?
        / spec.device.height;
    Ok((width, height))
}

/// Pixel-space button definition used for hit testing and press feedback.
#[derive(Clone, Copy, Debug)]
struct KeyRegion {
    key: BbkKey,
    /// Device key code: the `BbkKey` discriminant for the A-series, or the
    /// 64-contact matrix position for the 7980.
    code: u8,
    rect: Rect,
}

/// A static device shell plus live LCD/key highlighting.
pub struct DeviceSkin {
    model_id: &'static str,
    width: usize,
    height: usize,
    pixels: Vec<u32>,
    spec: SkinSpec,
    panel: Geometry,
    keys: Vec<KeyRegion>,
    /// Source-space rectangle of the two-page touch board, on models that
    /// have one (T800/T900).
    board: Option<Rect>,
    /// Screen-area overlay with the "当前机型未实际支持" notice, rendered only
    /// for preview models. Occupies the same screen slot as `render_lcd`; the
    /// shell is drawn without it by [`Self::render_shell`].
    notice: Option<Vec<u32>>,
}

impl DeviceSkin {
    /// Render the shell of `model` at `display_scale` (same scale meaning as
    /// the LCD window: 4 produces a 600px-tall device image by default).
    pub fn code(model: &'static BbkModel, display_scale: u32) -> Result<Self> {
        let (width, height) = device_size(model, display_scale)?;
        Self::at_size(model, width, height)
    }

    /// Render the shell of `model` directly at `width` x `height` pixels.
    ///
    /// The standalone window uses this when resized, so every shell (drawn or
    /// photographed) is resampled from its source at the window's physical
    /// resolution instead of upscaling the default-resolution bitmap.
    pub fn at_size(model: &'static BbkModel, width: usize, height: usize) -> Result<Self> {
        anyhow::ensure!(width > 0 && height > 0, "empty shell size");
        if let Some(shell) = code_skin::new_shell(model.id) {
            return Self::shell_measured(model, shell, width, height);
        }
        if model.id == MODEL_9588.id {
            return Self::shell_9588_at_size(width, height);
        }
        if model.id == MODEL_9388.id {
            return Self::shell_9388_at_size(width, height);
        }
        let spec = spec(model);
        let mut canvas = code_skin::Canvas::new(spec.source.width, spec.source.height, 0x00EF_F1F4);
        let keys = code_skin::draw(model, &mut canvas, spec.screen);
        let pixels = canvas.resize(
            (
                spec.device.x,
                spec.device.y,
                spec.device.width,
                spec.device.height,
            ),
            width,
            height,
        );

        Ok(Self {
            model_id: model.id,
            width,
            height,
            pixels,
            spec,
            panel: panel_geometry(model),
            keys,
            board: None,
            notice: None,
        })
    }

    fn shell_measured(
        model: &'static BbkModel,
        shell: code_skin::NewShell,
        width: usize,
        height: usize,
    ) -> Result<Self> {
        let spec = spec(model);
        let mut canvas = match shell.photo {
            Some(bytes) => code_skin::Canvas::from_photo(
                bytes,
                spec.source.width,
                spec.source.height,
                (spec.device.x, spec.device.y),
                0x00EF_F1F4,
            )
            .with_context(|| format!("cannot decode the {} reference photo", model.id))?,
            None => code_skin::Canvas::new(spec.source.width, spec.source.height, 0x00EF_F1F4),
        };
        let keys = (shell.draw)(&mut canvas);
        let crop = (
            spec.device.x,
            spec.device.y,
            spec.device.width,
            spec.device.height,
        );
        // Render the notice on a cloned canvas and resize the whole frame the
        // same way as `pixels` below, then keep only the screen rectangle. This
        // keeps `pixels` clean while producing byte-for-byte the same notice
        // pixels as when the text was baked into the shell.
        let notice = if model.is_preview_model() {
            let mut overlay = canvas.clone();
            overlay.preview_notice(model, spec.screen);
            let full = overlay.resize(crop, width, height);
            let screen = spec.screen;
            let x0 = screen.x.saturating_sub(spec.device.x) * width / spec.device.width;
            let y0 = screen.y.saturating_sub(spec.device.y) * height / spec.device.height;
            let x1 =
                (screen.x + screen.width).saturating_sub(spec.device.x) * width / spec.device.width;
            let y1 = (screen.y + screen.height).saturating_sub(spec.device.y) * height
                / spec.device.height;
            let row_width = x1 - x0;
            let mut screen_pixels = Vec::with_capacity(row_width * (y1 - y0));
            for y in y0..y1 {
                let start = y * width + x0;
                screen_pixels.extend_from_slice(&full[start..start + row_width]);
            }
            Some(screen_pixels)
        } else {
            None
        };
        let pixels = canvas.resize(crop, width, height);
        Ok(Self {
            model_id: model.id,
            width,
            height,
            pixels,
            spec,
            panel: panel_geometry(model),
            keys,
            board: shell.board,
            notice,
        })
    }

    /// Stable id of the model this skin was drawn for.
    pub fn model_id(&self) -> &'static str {
        self.model_id
    }

    /// Render the 9588 shell at `display_scale`.
    ///
    /// The 9588 runs its own machine, so its shell is built from the same
    /// measured layout the other models use, and its key codes are
    /// `bbkemu_core::bbk9588::soc::Key` discriminants.
    pub fn shell_9588(display_scale: u32) -> Result<Self> {
        let (width, height) = device_size(&MODEL_9588, display_scale)?;
        Self::shell_9588_at_size(width, height)
    }

    fn shell_9588_at_size(width: usize, height: usize) -> Result<Self> {
        anyhow::ensure!(width > 0 && height > 0, "empty shell size");
        let spec = spec_9588();
        let mut canvas = code_skin::Canvas::new(spec.source.width, spec.source.height, 0x00EF_F1F4);
        let keys = code_skin::draw_9588(&mut canvas);
        let pixels = canvas.resize(
            (
                spec.device.x,
                spec.device.y,
                spec.device.width,
                spec.device.height,
            ),
            width,
            height,
        );

        Ok(Self {
            model_id: code_skin::MODEL_ID_9588,
            width,
            height,
            pixels,
            spec,
            panel: panel_geometry_9588(),
            keys,
            board: None,
            notice: None,
        })
    }

    /// Render the 9388 shell at `display_scale`. It shares the JZ47x0 machine
    /// with the 9588, so its key codes are `bbk9588::soc::Key` discriminants.
    pub fn shell_9388(display_scale: u32) -> Result<Self> {
        let (width, height) = device_size(&MODEL_9388, display_scale)?;
        Self::shell_9388_at_size(width, height)
    }

    fn shell_9388_at_size(width: usize, height: usize) -> Result<Self> {
        anyhow::ensure!(width > 0 && height > 0, "empty shell size");
        let spec = spec_9388();
        let mut canvas = code_skin::Canvas::new(spec.source.width, spec.source.height, 0x00EF_F1F4);
        let keys = code_skin::draw_9388(&mut canvas);
        let pixels = canvas.resize(
            (
                spec.device.x,
                spec.device.y,
                spec.device.width,
                spec.device.height,
            ),
            width,
            height,
        );

        Ok(Self {
            model_id: code_skin::MODEL_ID_9388,
            width,
            height,
            pixels,
            spec,
            panel: panel_geometry_9388(),
            keys,
            board: None,
            notice: None,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// The panel shades this model draws with, lightest first. LCD-only
    /// frontends use the same palette as the glass in the shell.
    pub fn lcd_shades(&self) -> [u32; 4] {
        self.spec.lcd_shades
    }

    /// The panel this shell surrounds.
    pub fn panel(&self) -> Geometry {
        self.panel
    }

    /// Draw the shell, live LCD and pressed-key feedback into `output`. The
    /// pressed key is a `BbkKey`; use [`Self::render_into_code`] for the 7980,
    /// whose keys are matrix contacts.
    pub fn render_into(&self, lcd: &Frame, pressed: Option<BbkKey>, output: &mut Vec<u32>) {
        self.render_into_code(lcd, pressed.map(|key| key as u8), output);
    }

    /// Draw the shell, live LCD and pressed-key feedback, addressed by the
    /// device key code (a matrix position on the 7980).
    pub fn render_into_code(&self, lcd: &Frame, pressed: Option<u8>, output: &mut Vec<u32>) {
        self.composite(Some(lcd), false, pressed, output);
    }

    /// Render the shell without a live LCD frame, showing the "当前机型未实际
    /// 支持" notice on preview models.
    pub fn render_preview(&self, pressed: Option<u8>, output: &mut Vec<u32>) {
        self.composite(None, true, pressed, output);
    }

    /// Render the shell with a blank glass: neither a live LCD frame nor the
    /// preview notice is drawn. Used by `--shell-only`.
    pub fn render_shell(&self, pressed: Option<u8>, output: &mut Vec<u32>) {
        self.composite(None, false, pressed, output);
    }

    fn composite(
        &self,
        lcd: Option<&Frame>,
        notice: bool,
        pressed: Option<u8>,
        output: &mut Vec<u32>,
    ) {
        output.resize(self.pixels.len(), 0);
        self.render_surface(lcd, notice, pressed, output);
    }

    /// Composite directly onto a surface with the same dimensions as this skin.
    /// A live LCD frame and the preview notice occupy the same screen slot:
    /// the frame wins when present, otherwise the notice is drawn if requested.
    pub fn render_to_surface(&self, lcd: Option<&Frame>, pressed: Option<u8>, output: &mut [u32]) {
        self.render_surface(lcd, lcd.is_none(), pressed, output);
    }

    /// Composite the blank shell directly onto a surface with this skin's
    /// dimensions, without any screen content.
    pub fn render_shell_to_surface(&self, pressed: Option<u8>, output: &mut [u32]) {
        self.render_surface(None, false, pressed, output);
    }

    fn render_surface(
        &self,
        lcd: Option<&Frame>,
        notice: bool,
        pressed: Option<u8>,
        output: &mut [u32],
    ) {
        output.copy_from_slice(&self.pixels);
        if let Some(lcd) = lcd {
            self.render_lcd(output, lcd);
        } else if notice {
            self.render_notice(output);
        }
        if let Some(code) = pressed {
            self.darken(output, code);
        }
    }

    /// Translate a window-buffer coordinate into a BBK key press.
    pub fn hit_test(&self, x: usize, y: usize) -> Option<BbkKey> {
        self.region_at(x, y).map(|region| region.key)
    }

    /// Map a point on the glass to native LCD coordinates.
    pub fn panel_point(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        let screen = self.spec.screen;
        let (x0, y0) = (self.scale_x(screen.x), self.scale_y(screen.y));
        let (x1, y1) = (
            self.scale_x(screen.x + screen.width),
            self.scale_y(screen.y + screen.height),
        );
        if !(x0..x1).contains(&x) || !(y0..y1).contains(&y) {
            return None;
        }
        Some((
            (x - x0) * self.panel.width / (x1 - x0),
            (y - y0) * self.panel.height / (y1 - y0),
        ))
    }
    /// Map a click to a physical key code.
    pub fn hit_test_code(&self, x: usize, y: usize) -> Option<u8> {
        self.region_at(x, y).map(|region| region.code)
    }

    /// Map a click on the two-page book panel to a cell of the 54x72
    /// electromagnetic board. Returns `None` outside the book panel.
    pub fn point_board(&self, x: usize, y: usize) -> Option<(u32, u32)> {
        let board = self.board?;
        if x >= self.width || y >= self.height {
            return None;
        }
        let source_x =
            (x * self.spec.device.width + self.width / 2) / self.width + self.spec.device.x;
        let source_y =
            (y * self.spec.device.height + self.height / 2) / self.height + self.spec.device.y;
        if !board.contains(source_x, source_y) {
            return None;
        }
        code_skin::board_cell(self.model_id, source_x, source_y)
    }

    fn region_at(&self, x: usize, y: usize) -> Option<&KeyRegion> {
        if x >= self.width || y >= self.height {
            return None;
        }
        // Round instead of truncating: at the default scale a buffer pixel is
        // almost two source pixels wide, and truncation pushed clicks along
        // the right and bottom edges of a cap onto the neighbouring key.
        let source_x =
            (x * self.spec.device.width + self.width / 2) / self.width + self.spec.device.x;
        let source_y =
            (y * self.spec.device.height + self.height / 2) / self.height + self.spec.device.y;
        self.keys
            .iter()
            .find(|region| region.rect.contains(source_x, source_y))
    }

    fn render_lcd(&self, output: &mut [u32], frame: &Frame) {
        let screen = self.spec.screen;
        let x0 = self.scale_x(screen.x);
        let y0 = self.scale_y(screen.y);
        let x1 = self.scale_x(screen.x + screen.width);
        let y1 = self.scale_y(screen.y + screen.height);
        let color = frame.geometry().is_color();

        for y in y0..y1 {
            let source_y = (y - y0) * frame.height() / (y1 - y0);
            for x in x0..x1 {
                let source_x = (x - x0) * frame.width() / (x1 - x0);
                output[y * self.width + x] = if color {
                    rgb565_to_rgb(frame.rgb(source_x, source_y).unwrap_or(0))
                } else {
                    let shade = frame.shade(source_x, source_y) as usize;
                    self.spec.lcd_shades[shade.min(3)]
                };
            }
        }
    }

    /// Overlay the pre-rendered preview notice onto the screen rectangle,
    /// using the same geometry as `render_lcd`.
    fn render_notice(&self, output: &mut [u32]) {
        let Some(notice) = &self.notice else {
            return;
        };
        let screen = self.spec.screen;
        let x0 = self.scale_x(screen.x);
        let y0 = self.scale_y(screen.y);
        let x1 = self.scale_x(screen.x + screen.width);
        let y1 = self.scale_y(screen.y + screen.height);
        let row_width = x1 - x0;
        for y in y0..y1 {
            let src = (y - y0) * row_width;
            let dst = y * self.width + x0;
            output[dst..dst + row_width].copy_from_slice(&notice[src..src + row_width]);
        }
    }

    fn darken(&self, output: &mut [u32], code: u8) {
        // The A4988 confirm pad and Enter key share a firmware contact.
        for region in self.keys.iter().filter(|region| region.code == code) {
            self.darken_rect(output, region.rect);
            if self.model_id != MODEL_4988.id {
                break;
            }
        }
    }

    fn darken_rect(&self, output: &mut [u32], rect: Rect) {
        let x0 = self.scale_x(rect.x);
        let y0 = self.scale_y(rect.y);
        let x1 = self.scale_x(rect.x + rect.width).min(self.width);
        let y1 = self.scale_y(rect.y + rect.height).min(self.height);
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
        x.saturating_sub(self.spec.device.x) * self.width / self.spec.device.width
    }

    /// Source-space y to buffer y, relative to the cropped device box.
    fn scale_y(&self, y: usize) -> usize {
        y.saturating_sub(self.spec.device.y) * self.height / self.spec.device.height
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

/// Expand a panel's RGB565 word to an 8-bit-per-channel pixel.
///
/// Frontends share this so the colour a shell shows matches the colour a bare
/// panel or a screenshot shows.
pub fn rgb565_to_rgb(color: u16) -> u32 {
    let color = u32::from(color);
    let r = ((color >> 11) & 0x1F) * 255 / 31;
    let g = ((color >> 5) & 0x3F) * 255 / 63;
    let b = (color & 0x1F) * 255 / 31;
    (r << 16) | (g << 8) | b
}

#[cfg(test)]
mod tests {
    use super::*;
    use bbkemu_core::model::{MODEL_4980, MODEL_4988, MODEL_7980};

    const MODELS: [&BbkModel; 3] = [&MODEL_4980, &MODEL_4988, &MODEL_7980];

    /// Every model draws the panel its own hardware drives, and the shell
    /// reports the same geometry a bare-LCD frontend would use.
    #[test]
    fn the_shell_reports_the_panel_of_its_model() {
        for model in MODELS {
            let skin = DeviceSkin::code(model, 2).expect("skin must render");
            assert_eq!(skin.panel(), panel_geometry(model));
            assert_eq!(skin.lcd_shades(), model.panel_shades);
        }
        assert_eq!(panel_geometry(&MODEL_7980).levels, 4);
        assert_eq!(panel_geometry(&MODEL_4980).levels, 2);
        assert_eq!(
            (
                panel_geometry(&MODEL_7980).width,
                panel_geometry(&MODEL_7980).height
            ),
            (240, 120)
        );
    }

    /// FNV-1a over the rendered pixels. The shell is redrawn from code, so any
    /// accidental change to a coordinate or a colour shows up here even when
    /// the geometry tests still pass.
    fn fingerprint(pixels: &[u32]) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for &pixel in pixels {
            for byte in pixel.to_le_bytes() {
                hash ^= byte as u64;
                hash = hash.wrapping_mul(0x100_0000_01b3);
            }
        }
        hash
    }

    #[test]
    fn the_4980_shell_renders_byte_for_byte_the_same_shell() {
        let skin = DeviceSkin::code(&MODEL_4980, 1).expect("skin must render");
        assert_eq!(skin.model_id(), "4980");
        assert_eq!(skin.pixels.len(), 128 * 150);
        assert_eq!(
            fingerprint(&skin.pixels),
            0xe50d_a6d3_b2da_e20f,
            "the A4980 shell changed; re-check every measured coordinate"
        );
    }

    /// The 9588 draws its own shell in its own source space, and its panel is
    /// the one colour screen in the range.
    #[test]
    fn the_9588_shell_renders_byte_for_byte_the_same_shell() {
        let skin = DeviceSkin::shell_9588(1).expect("skin must render");
        assert_eq!(skin.model_id(), "9588");
        assert_eq!(skin.panel(), panel_geometry_9588());
        assert!(skin.panel().is_color());
        assert_eq!(
            fingerprint(&skin.pixels),
            0x39a6_1c15_d8e7_313f,
            "the 9588 shell changed; re-check every measured coordinate"
        );
    }

    /// The 9588 shell hands back the machine's own key codes, and every key
    /// the machine defines can be reached by clicking the drawn shell.
    #[test]
    fn the_9588_shell_reaches_every_key_of_the_machine() {
        use bbkemu_core::bbk9588::soc::Key;

        let skin = DeviceSkin::shell_9588(1).expect("skin must render");
        for key in [
            Key::Power,
            Key::Ok,
            Key::Cancel,
            Key::Left,
            Key::Down,
            Key::Right,
            Key::Up,
        ] {
            let region = skin
                .keys
                .iter()
                .find(|region| region.code == key.code())
                .unwrap_or_else(|| panic!("{key:?} has no clickable region"));
            let x = skin.scale_x(region.rect.x + region.rect.width / 2);
            let y = skin.scale_y(region.rect.y + region.rect.height / 2);
            assert_eq!(
                skin.hit_test_code(x, y),
                Some(key.code()),
                "clicking the middle of {key:?} must hand back its own code"
            );
        }
    }

    /// The 9388 draws its own shell in the 1073x1466 reference space, with
    /// the same colour panel the JZ47x0 board drives.
    #[test]
    fn the_9388_shell_renders_byte_for_byte_the_same_shell() {
        let skin = DeviceSkin::shell_9388(1).expect("skin must render");
        assert_eq!(skin.model_id(), "9388");
        assert_eq!(skin.panel(), panel_geometry_9388());
        assert!(skin.panel().is_color());
        assert_eq!(
            fingerprint(&skin.pixels),
            0xe931_3a56_a32b_8f63,
            "the 9388 shell changed; re-check every measured coordinate"
        );
    }

    /// Every visible 9388 key - the two labelled buttons, the four pad arrows
    /// and the orange centre - hands back its machine key code.
    #[test]
    fn the_9388_shell_reaches_every_key_of_the_machine() {
        use bbkemu_core::bbk9588::soc::Key;

        let skin = DeviceSkin::shell_9388(1).expect("skin must render");
        for key in [
            Key::Power,
            Key::Ok,
            Key::Cancel,
            Key::Left,
            Key::Down,
            Key::Right,
            Key::Up,
        ] {
            let region = skin
                .keys
                .iter()
                .find(|region| region.code == key.code())
                .unwrap_or_else(|| panic!("{key:?} has no clickable region"));
            let x = skin.scale_x(region.rect.x + region.rect.width / 2);
            let y = skin.scale_y(region.rect.y + region.rect.height / 2);
            assert_eq!(
                skin.hit_test_code(x, y),
                Some(key.code()),
                "clicking the middle of {key:?} must hand back its own code"
            );
        }
    }

    /// Every model is drawn from its own measurements, so no two shells may
    /// share a drawing.
    #[test]
    fn every_model_renders_a_distinct_shell() {
        let skins: Vec<DeviceSkin> = MODELS
            .iter()
            .map(|model| DeviceSkin::code(model, 2).expect("skin must render"))
            .collect();
        for (index, skin) in skins.iter().enumerate() {
            assert_eq!(skin.model_id(), MODELS[index].id);
            for other in &skins[index + 1..] {
                assert_ne!(
                    fingerprint(&skin.pixels),
                    fingerprint(&other.pixels),
                    "{} and {} must not share one drawing",
                    skin.model_id(),
                    other.model_id()
                );
            }
        }
    }

    #[test]
    fn default_device_size_matches_each_device_aspect() {
        for model in MODELS {
            let (width, height) = device_size(model, DEFAULT_DEVICE_SCALE).expect("size");
            assert_eq!(height, 600);
            let spec = spec(model);
            let expected = spec.device.width * height / spec.device.height;
            assert_eq!(width, expected);
        }
        // The default scale keeps every shell inside the window buffer; the
        // constant is the upper bound frontends allocate.
        let widest = MODELS
            .iter()
            .map(|model| device_size(model, DEFAULT_DEVICE_SCALE).expect("size").0)
            .max()
            .expect("there is at least one model");
        assert!(widest <= MAX_DEVICE_SIZE.0);
    }

    /// The device box is the crop that normalises the shell before comparing
    /// it with its reference photo, so its aspect ratio must stay within 1%
    /// of the reference silhouette. The normalised `res/` photos are tight to
    /// the device box with a binary, shadow-free alpha channel.
    #[test]
    fn device_box_aspect_matches_each_reference_photo() {
        let res_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../res");
        let mut checked = 0;
        for entry in std::fs::read_dir(&res_dir).expect("res directory") {
            let path = entry.expect("res entry").path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("png") {
                continue;
            }
            let stem = path.file_stem().and_then(|stem| stem.to_str()).unwrap();
            let Some(model) = bbkemu_core::model::from_id(stem) else {
                continue;
            };
            let image = image::open(&path).expect("reference photo");
            let rgba = image.to_rgba8();
            let (width, height) = rgba.dimensions();
            let opaque = |x: u32, y: u32| rgba.get_pixel(x, y)[3] > 16;
            // The normalised photo is cropped tight: every edge touches an
            // opaque pixel, so the silhouette box is the whole image.
            assert!(
                (0..width).any(|x| opaque(x, 0)),
                "{stem}.png has a top margin"
            );
            assert!(
                (0..width).any(|x| opaque(x, height - 1)),
                "{stem}.png has a bottom margin"
            );
            assert!(
                (0..height).any(|y| opaque(0, y)),
                "{stem}.png has a left margin"
            );
            assert!(
                (0..height).any(|y| opaque(width - 1, y)),
                "{stem}.png has a right margin"
            );
            let reference_ratio = width as f64 / height as f64;
            let spec = spec(model);
            let device_ratio = spec.device.width as f64 / spec.device.height as f64;
            let deviation = ((device_ratio - reference_ratio) / reference_ratio).abs();
            assert!(
                deviation <= 0.01,
                "{} device ratio {device_ratio:.4} vs reference {reference_ratio:.4} ({:.2}%)",
                model.id,
                deviation * 100.0
            );
            checked += 1;
        }
        assert_eq!(checked, 32);
    }

    #[test]
    fn max_device_size_holds_every_model() {
        for model in MODELS {
            let (width, height) = device_size(model, DEFAULT_DEVICE_SCALE).expect("size");
            assert!(width <= MAX_DEVICE_SIZE.0, "{} is wider", model.id);
            assert!(height <= MAX_DEVICE_SIZE.1, "{} is taller", model.id);
        }
    }

    #[test]
    fn the_rendered_shell_reaches_every_edge() {
        for model in MODELS {
            let skin = DeviceSkin::code(model, 2).expect("skin must render");
            let width = skin.width();
            let height = skin.height();
            let corner = skin.pixels[0];
            // The crop is tight, so the shell must cover the outermost rows and
            // columns instead of leaving a backdrop frame around the device.
            let bottom_row = &skin.pixels[(height - 1) * width..height * width];
            assert!(
                bottom_row.iter().any(|&pixel| pixel != corner),
                "{} leaves a backdrop below the shell",
                model.id
            );
            let right_column = (0..height).map(|y| skin.pixels[y * width + width - 1]);
            assert!(
                right_column.into_iter().any(|pixel| pixel != corner),
                "{} leaves a backdrop right of the shell",
                model.id
            );
        }
    }

    /// Every drawn key must be clickable: the centre of its region has to
    /// hit-test back to that same key, at every scale the frontend uses.
    #[test]
    fn every_key_region_is_clickable() {
        for model in MODELS {
            for scale in [1, 2, 4] {
                let skin = DeviceSkin::code(model, scale).expect("skin must render");
                for region in &skin.keys {
                    let centre_x = region.rect.x + region.rect.width / 2;
                    let centre_y = region.rect.y + region.rect.height / 2;
                    let buffer_x = skin.scale_x(centre_x);
                    let buffer_y = skin.scale_y(centre_y);
                    assert_eq!(
                        skin.hit_test(buffer_x, buffer_y),
                        Some(region.key),
                        "{}/{} must be clickable at scale {scale}",
                        model.id,
                        region.key.name()
                    );
                }
            }
        }
    }

    /// The keyboard deck has no dead spots inside a cap: clicks at the centre
    /// and at 1/4 and 3/4 across every key all land on that key.
    #[test]
    fn the_keyboard_deck_covers_every_cap() {
        for model in MODELS {
            let skin = DeviceSkin::code(model, 4).expect("skin must render");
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
            assert!(
                misses.is_empty(),
                "dead clicks on {} key caps: {misses:?}",
                model.id
            );
        }
    }

    #[test]
    fn every_letter_key_of_every_model_is_reachable() {
        let wants: [(u8, &[BbkKey]); 3] = [
            (
                0,
                &[
                    BbkKey::Q,
                    BbkKey::W,
                    BbkKey::A,
                    BbkKey::Z,
                    BbkKey::Key1,
                    BbkKey::Enter,
                ],
            ),
            (
                1,
                &[
                    BbkKey::Q,
                    BbkKey::P,
                    BbkKey::L,
                    BbkKey::Space,
                    BbkKey::Zy,
                    BbkKey::Input,
                    BbkKey::Key0,
                    BbkKey::Exit,
                    BbkKey::Enter,
                ],
            ),
            (
                2,
                &[
                    BbkKey::Q,
                    BbkKey::P,
                    BbkKey::A,
                    BbkKey::M,
                    BbkKey::Key1,
                    BbkKey::Key0,
                    BbkKey::Space,
                    BbkKey::Enter,
                    BbkKey::Exit,
                    BbkKey::Help,
                    BbkKey::Del,
                    BbkKey::HomeMenu,
                    BbkKey::Input,
                    BbkKey::Zy,
                    BbkKey::PgUp,
                    BbkKey::PgDn,
                    BbkKey::Up,
                    BbkKey::Down,
                    BbkKey::Left,
                    BbkKey::Right,
                ],
            ),
        ];
        for (index, model) in MODELS.iter().enumerate() {
            let skin = DeviceSkin::code(model, 2).expect("skin must render");
            for key in wants[index].1 {
                assert!(
                    skin.keys.iter().any(|region| region.key == *key),
                    "{} must draw a {} key",
                    model.id,
                    key.name()
                );
            }
        }
    }

    #[test]
    fn skin_renders_and_lcd_overlay_is_visible() {
        for model in MODELS {
            let skin = DeviceSkin::code(model, 1).expect("skin must render");
            assert_eq!(skin.width(), device_size(model, 1).expect("size").0);
            assert_eq!(skin.height(), 150);

            let geometry = panel_geometry(model);
            let mut output = Vec::new();
            let blank = Frame::blank(geometry);
            skin.render_into(&blank, None, &mut output);
            let blank_buffer = output.clone();

            // At small scales the LCD is downsampled, so compare whole buffers
            // instead of probing a single pixel.
            let fill = if geometry.is_color() {
                // Direct-colour panels store two bytes per pixel; fill with
                // white so the overlay has something to draw over.
                0xFF
            } else {
                geometry.levels - 1
            };
            let filled = Frame::new(geometry, vec![fill; geometry.bytes()]);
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
                            (screen_x0..screen_x1).contains(&x)
                                && (screen_y0..screen_y1).contains(&y),
                            "pixel ({x}, {y}) changed outside the screen rectangle"
                        );
                    }
                }
            }
        }
    }

    /// Models whose shells are measured from the newer reference art and
    /// registered in `BbkModel`.
    const NEW_MODEL_IDS: [&str; 27] = [
        "A100", "3288", "3289", "3680", "3980", "3988", "4668", "4680", "5980", "5988", "6980",
        "6988", "9188", "9288", "9288S", "9288T", "9688", "T800", "T900", "717", "739", "757",
        "758", "759", "767", "768", "777",
    ];

    fn new_models() -> Vec<&'static BbkModel> {
        NEW_MODEL_IDS
            .iter()
            .map(|id| bbkemu_core::model::from_id(id).expect("model must be registered"))
            .collect()
    }

    #[test]
    fn pronunciation_keys_send_the_speaker_code() {
        use bbkemu_core::model::{MODEL_6988, MODEL_9288, MODEL_9288T};
        for (model, x, y) in [
            (&MODEL_6988, 110, 1140),
            (&MODEL_9288, 267, 1247),
            (&MODEL_9288T, 1043, 883),
        ] {
            let skin = DeviceSkin::code(model, 2).unwrap();
            assert_eq!(
                skin.hit_test_code(skin.scale_x(x), skin.scale_y(y)),
                Some(BbkKey::Spk as u8),
                "{}",
                model.id
            );
        }
    }

    #[test]
    fn dictionary_shortcuts_5980_send_the_firmware_key_codes() {
        let skin = DeviceSkin::code(&bbkemu_core::model::MODEL_5980, 2).unwrap();
        for (x, code) in [(410, 2), (518, 3), (626, 4), (733, 5)] {
            assert_eq!(
                skin.hit_test_code(skin.scale_x(x), skin.scale_y(800)),
                Some(code)
            );
        }
    }

    #[test]
    fn dictionary_9288t_photo_key_centres_are_distinct() {
        use BbkKey::*;
        let rows: &[(usize, &[usize], &[BbkKey])] = &[
            (
                770,
                &[501, 585, 667, 749, 831, 947],
                &[Dlg, Search, HomeMenu, EcSw, Ce, OnOff],
            ),
            (
                883,
                &[88, 175, 262, 349, 436, 523, 610, 697, 784, 870, 957, 1043],
                &[
                    Download, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9, Key0, Spk,
                ],
            ),
            (
                950,
                &[88, 175, 262, 349, 436, 523, 610, 697, 784, 870, 957, 1043],
                &[Modify, Q, W, E, R, T, Y, U, I, O, P, EcSj],
            ),
            (
                1022,
                &[131, 261, 348, 435, 522, 609, 696, 783, 870, 957, 1043],
                &[Space, A, S, D, F, G, H, J, K, L, PgUp],
            ),
            (
                1089,
                &[131, 261, 347, 434, 521, 609, 696, 783, 870, 957, 1043],
                &[Zy, Font, Z, X, C, V, B, N, M, Up, PgDn],
            ),
            (
                1161,
                &[87, 174, 260, 348, 480, 697, 871, 957, 1043],
                &[Insert, Del, Input, Help, Exit, Enter, Left, Down, Right],
            ),
        ];
        for scale in [1, 4] {
            let skin = DeviceSkin::code(&bbkemu_core::model::MODEL_9288T, scale).unwrap();
            let mut seen = std::collections::HashSet::new();
            for &(y, xs, keys) in rows {
                assert_eq!(xs.len(), keys.len());
                for (&x, &key) in xs.iter().zip(keys) {
                    let code = skin
                        .hit_test_code(skin.scale_x(x), skin.scale_y(y))
                        .unwrap();
                    assert_eq!(BbkKey::from_code(code), Some(key), "{x},{y} at {scale}x");
                    assert!(seen.insert(code));
                }
            }
            assert_eq!(seen.len(), 61);
        }
    }

    #[test]
    fn dictionary_9288t_exit_and_input_send_exit_and_enter() {
        let skin = DeviceSkin::code(&bbkemu_core::model::MODEL_9288T, 2).unwrap();
        for (x, key) in [(480, BbkKey::Exit), (697, BbkKey::Enter)] {
            assert_eq!(
                skin.hit_test(skin.scale_x(x), skin.scale_y(1161)),
                Some(key)
            );
        }
    }

    #[test]
    fn new_models_render_distinct_measured_shells() {
        let models = new_models();
        let skins: Vec<DeviceSkin> = models
            .iter()
            .map(|model| DeviceSkin::code(model, 2).expect("skin must render"))
            .collect();
        for (index, skin) in skins.iter().enumerate() {
            let model = models[index];
            assert_eq!(skin.model_id(), model.id);
            assert_eq!(skin.panel(), panel_geometry(model));
            assert_eq!(skin.lcd_shades(), model.panel_shades);
            assert!(skin.width() <= MAX_DEVICE_SIZE.0, "{} is wider", model.id);
            for other in &skins[index + 1..] {
                assert_ne!(
                    fingerprint(&skin.pixels),
                    fingerprint(&other.pixels),
                    "{} and {} must not share one drawing",
                    skin.model_id(),
                    other.model_id()
                );
            }
        }
    }

    #[test]
    fn new_model_keys_are_clickable_and_clear_of_the_screen() {
        for model in new_models() {
            for scale in [1, 2, 4] {
                let skin = DeviceSkin::code(model, scale).expect("skin must render");
                for region in &skin.keys {
                    for dx in [1, 2, 3] {
                        for dy in [1, 2, 3] {
                            let x = region.rect.x + region.rect.width * dx / 4;
                            let y = region.rect.y + region.rect.height * dy / 4;
                            assert_eq!(
                                skin.hit_test(skin.scale_x(x), skin.scale_y(y)),
                                Some(region.key),
                                "{}/{} dead at scale {scale}",
                                model.id,
                                region.key.name()
                            );
                        }
                    }
                }
                let screen = skin.spec.screen;
                let x = skin.scale_x(screen.x + screen.width / 2);
                let y = skin.scale_y(screen.y + screen.height / 2);
                assert_eq!(
                    skin.hit_test(x, y),
                    None,
                    "{} screen is clickable",
                    model.id
                );
            }
        }
    }

    #[test]
    fn new_model_lcd_overlay_stays_inside_the_screen() {
        for model in new_models() {
            let skin = DeviceSkin::code(model, 1).expect("skin must render");
            let geometry = panel_geometry(model);
            let blank = Frame::blank(geometry);
            let mut output = Vec::new();
            skin.render_into(&blank, None, &mut output);
            let blank_buffer = output.clone();
            let fill = if geometry.is_color() {
                // Direct-colour panels store two bytes per pixel; fill with
                // white so the overlay has something to draw over.
                0xFF
            } else {
                geometry.levels - 1
            };
            let filled = Frame::new(geometry, vec![fill; geometry.bytes()]);
            skin.render_into(&filled, None, &mut output);
            assert_ne!(blank_buffer, output, "{} LCD overlay must show", model.id);
            let screen = skin.spec.screen;
            let (x0, y0) = (skin.scale_x(screen.x), skin.scale_y(screen.y));
            let (x1, y1) = (
                skin.scale_x(screen.x + screen.width),
                skin.scale_y(screen.y + screen.height),
            );
            for y in 0..skin.height() {
                for x in 0..skin.width() {
                    if blank_buffer[y * skin.width + x] != output[y * skin.width + x] {
                        assert!(
                            (x0..x1).contains(&x) && (y0..y1).contains(&y),
                            "{} changed pixel ({x}, {y}) outside the screen",
                            model.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn hit_test_maps_the_screen_center_to_no_key() {
        for model in MODELS {
            let skin = DeviceSkin::code(model, 2).expect("skin must render");
            let x = skin.scale_x(skin.spec.screen.x) + 2;
            let y = skin.scale_y(skin.spec.screen.y) + 2;
            assert_eq!(
                skin.hit_test(x, y),
                None,
                "{} screen is clickable",
                model.id
            );
        }
    }

    #[test]
    fn t800_bezel_targets_are_distinct_from_the_touch_screen() {
        use bbkemu_core::bbk9588::hle::{T800_DICTIONARY, T800_GAME, T800_PHONETICS};
        for scale in [1, 4] {
            let skin = DeviceSkin::code(&bbkemu_core::model::MODEL_T800, scale).unwrap();
            let d = skin.spec.device;
            for (x, y, code) in [
                (1505, 292, 0),
                (1457, 324, 13),
                (1520, 335, 12),
                (1425, 568, T800_PHONETICS),
                (1468, 568, T800_DICTIONARY),
                (1512, 568, T800_GAME),
                (1455, 639, 0),
                (1503, 668, 10),
                (1420, 717, 2),
                (1457, 760, 2),
                (1424, 797, 5),
                (1491, 797, 6),
                (1457, 828, 0x9d),
                (1430, 880, 4),
                (1495, 880, 3),
                (1421, 266, 4),
                (1528, 204, 3),
            ] {
                let x = (x - d.x) * skin.width() / d.width;
                let y = (y - d.y) * skin.height() / d.height;
                assert_eq!(skin.panel_point(x, y), None);
                assert_eq!(skin.hit_test_code(x, y), Some(code), "{scale}x ({x},{y})");
            }
        }
    }

    #[test]
    fn pointread_window_preserves_photo_detail_and_input_alignment() {
        use bbkemu_core::model::{MODEL_T800, MODEL_T900};
        for (model, kx, ky, code) in [(&MODEL_T800, 1505, 293, 0), (&MODEL_T900, 1338, 842, 10)] {
            let d = spec(model).device;
            let native = DeviceSkin::at_size(model, d.width, d.height).unwrap();
            let bytes = code_skin::new_shell(model.id).unwrap().photo.unwrap();
            let photo = image::load_from_memory(bytes).unwrap().to_rgba8();
            // Printed text must survive a return to native size without an intermediate downscale.
            for y in 300..360 {
                for x in 250..450 {
                    let [r, g, b, alpha] = photo.get_pixel(x as u32, y as u32).0;
                    let a = u32::from(alpha);
                    let blend = |v: u8, bg: u32| ((u32::from(v) * a + bg * (255 - a)) / 255) as u8;
                    let expected = [0, blend(r, 0xef), blend(g, 0xf1), blend(b, 0xf4)];
                    assert_eq!(native.pixels[y * d.width + x], u32::from_be_bytes(expected));
                }
            }
            let skin = DeviceSkin::at_size(model, 1920, 1080).unwrap();
            let at = |x, y| ((x - d.x) * 1920 / d.width, (y - d.y) * 1080 / d.height);
            let (x, y) = at(kx, ky);
            assert_eq!(skin.hit_test_code(x, y), Some(code));
            let board = skin.board.unwrap();
            let (x, y) = at(board.x + board.width / 20, board.y + board.height / 20);
            assert_eq!(skin.point_board(x, y), Some((0, 0)));
            let s = skin.spec.screen;
            let (x, y) = at(s.x + s.width / 2, s.y + s.height / 2);
            assert!(skin.panel_point(x, y).is_some());
            let mut surface = vec![0; 1920 * 1080];
            let frame = Frame::blank(skin.panel());
            skin.render_to_surface(Some(&frame), Some(code), &mut surface);
            assert_eq!(surface[y * 1920 + x], 0);
        }
    }

    /// The standalone window renders every shell kind (legacy measured,
    /// 9588/9388, measured code-drawn and photographed) directly at the
    /// window size instead of upscaling the default-resolution bitmap.
    #[test]
    fn at_size_renders_every_shell_kind_directly_from_its_source() {
        use bbkemu_core::model::{
            MODEL_4980, MODEL_7980, MODEL_9288, MODEL_9388, MODEL_9588, MODEL_A100, MODEL_T800,
        };
        for model in [
            &MODEL_4980,
            &MODEL_4988,
            &MODEL_7980,
            &MODEL_9288,
            &MODEL_9588,
            &MODEL_9388,
            &MODEL_T800,
            &MODEL_A100,
        ] {
            let (width, height) = device_size(model, 8).unwrap();
            let direct = DeviceSkin::at_size(model, width, height).unwrap();
            let scaled = DeviceSkin::code(model, 8).unwrap();
            assert_eq!((direct.width(), direct.height()), (width, height));
            assert_eq!(direct.pixels, scaled.pixels, "{} at 8x", model.id);
        }

        // A large render must come from the source artwork, not from
        // nearest-neighbour upscaling the default 600px shell.
        let (width, height) = device_size(&MODEL_4980, 8).unwrap();
        let large = DeviceSkin::at_size(&MODEL_4980, width, height).unwrap();
        let base = DeviceSkin::code(&MODEL_4980, 4).unwrap();
        let (base_width, base_height, base_pixels) = (base.width(), base.height(), &base.pixels);
        let upscaled: Vec<u32> = (0..height)
            .flat_map(|y| {
                let source_y = y * base_height / height;
                (0..width).map(move |x| base_pixels[source_y * base_width + x * base_width / width])
            })
            .collect();
        assert_ne!(large.pixels, upscaled);
    }

    #[test]
    fn every_point_board_cell_is_reachable_even_at_minimum_scale() {
        use bbkemu_core::model::{MODEL_T800, MODEL_T900};
        for model in [&MODEL_T800, &MODEL_T900] {
            let skin = DeviceSkin::code(model, 1).unwrap();
            let mut seen = [[false; 54]; 72];
            for y in 0..skin.height() {
                for x in 0..skin.width() {
                    if let Some((col, row)) = skin.point_board(x, y) {
                        seen[row as usize][col as usize] = true;
                    }
                }
            }
            for (y, row) in seen.iter().enumerate() {
                assert!(row.iter().all(|v| *v), "{} row {y}: {row:?}", model.id);
            }
        }
    }

    #[test]
    fn printed_panel_regions_and_gap_follow_the_photos() {
        use bbkemu_core::model::{MODEL_T800, MODEL_T900};
        for model in [&MODEL_T800, &MODEL_T900] {
            for scale in [1, 4] {
                let skin = DeviceSkin::code(model, scale).unwrap();
                let d = skin.spec.device;
                let at = |x: usize, y: usize| {
                    skin.point_board(
                        (x - d.x) * skin.width() / d.width,
                        (y - d.y) * skin.height() / d.height,
                    )
                };
                let check = |x, y, x0, x1, y0, y1| {
                    let (col, row) = at(x, y).unwrap();
                    assert!(
                        (x0..=x1).contains(&col) && (y0..=y1).contains(&row),
                        "{} {scale}x ({x},{y}) got ({col},{row})",
                        model.id
                    );
                };
                if model.id == "T800" {
                    for (line, y) in [155, 210, 264, 318, 372, 489, 543, 596, 650, 703, 757, 810]
                        .into_iter()
                        .enumerate()
                    {
                        let row = if line < 5 {
                            5 + line * 5
                        } else {
                            35 + (line - 5) * 5
                        } as u32;
                        for col in 0..4 {
                            let start = col as u32 * 6;
                            for (delta, lo, hi) in [(0, 0, 1), (50, 2, 4)] {
                                check(
                                    167 + 128 * col + delta,
                                    y,
                                    start + lo,
                                    start + hi,
                                    row,
                                    row + 2,
                                );
                            }
                        }
                    }
                    for zone in [
                        (190, 100, 0, 5, 0, 3),
                        (352, 106, 6, 12, 0, 3),
                        (195, 430, 0, 6, 30, 33),
                        (374, 430, 7, 14, 30, 33),
                        (882, 106, 29, 38, 0, 3),
                        (1240, 103, 48, 53, 0, 4),
                        (891, 234, 31, 38, 7, 19),
                        (1064, 218, 39, 46, 8, 18),
                        (1222, 242, 47, 53, 10, 21),
                        (1010, 380, 37, 44, 21, 34),
                        (1190, 392, 45, 52, 25, 30),
                        (871, 482, 31, 36, 28, 41),
                        (1260, 527, 50, 53, 37, 43),
                        (886, 565, 30, 39, 43, 46),
                        (1068, 573, 41, 44, 44, 46),
                        (1175, 573, 46, 49, 44, 46),
                    ] {
                        let (x, y, l, r, t, b) = zone;
                        check(x, y, l, r, t, b);
                    }
                    assert_eq!(at(724, 420), None);
                } else {
                    for (x, y, l, r, t, b) in [
                        (114, 157, 0, 2, 6, 9),
                        (221, 242, 3, 10, 10, 20),
                        (371, 111, 11, 17, 0, 4),
                        (513, 155, 18, 25, 4, 19),
                        (127, 334, 0, 4, 21, 24),
                        (201, 440, 1, 8, 25, 40),
                        (338, 428, 9, 15, 23, 36),
                        (459, 359, 16, 20, 21, 29),
                        (524, 503, 16, 25, 35, 41),
                        (152, 573, 0, 6, 43, 47),
                        (390, 563, 8, 22, 42, 46),
                        (150, 785, 0, 6, 52, 67),
                        (309, 717, 8, 15, 47, 61),
                        (492, 723, 16, 24, 47, 61),
                        (273, 826, 7, 11, 66, 71),
                        (958, 96, 36, 46, 0, 3),
                        (800, 174, 29, 36, 4, 18),
                        (963, 201, 39, 43, 5, 18),
                        (1183, 197, 51, 53, 0, 17),
                        (1081, 358, 45, 49, 19, 31),
                        (822, 361, 32, 36, 19, 36),
                        (817, 553, 31, 36, 39, 46),
                        (925, 567, 37, 40, 39, 47),
                        (1007, 568, 42, 44, 39, 46),
                        (1089, 570, 46, 48, 39, 46),
                        (1173, 567, 50, 53, 39, 46),
                    ] {
                        check(x, y, l, r, t, b);
                    }
                    assert_eq!(at(650, 420), None);
                }
                let (x, y, dx, dy, top) = if model.id == "T800" {
                    (836, 615, 42, 52, 50)
                } else {
                    (777, 635, 40, 54, 49)
                };
                for (col, row, l, r, t, b) in [
                    (10, 0, 51, 53, 0, 8),
                    (10, 1, 51, 53, 0, 8),
                    (10, 2, 49, 53, 10, 18),
                    (10, 3, 49, 53, 10, 18),
                    (0, 3, 31, 34, 14, 18),
                    (2, 3, 35, 40, 15, 18),
                    (5, 3, 41, 42, 15, 18),
                    (6, 3, 43, 44, 15, 18),
                    (7, 3, 45, 46, 15, 18),
                    (8, 3, 47, 48, 15, 18),
                ] {
                    check(x + dx * col, y + dy * row, l, r, top + t, top + b);
                }
            }
        }
    }

    #[test]
    fn printed_dictionary_keys_hit_their_own_cells_at_both_scales() {
        use bbkemu_core::model::{MODEL_T800, MODEL_T900};
        for (model, x0, y0, dx, dy, first_row) in [
            (&MODEL_T800, 836, 615, 42, 52, 50),
            (&MODEL_T900, 777, 635, 40, 54, 49),
        ] {
            for scale in [1, 4] {
                let skin = DeviceSkin::code(model, scale).unwrap();
                let d = skin.spec.device;
                let at = |x: usize, y: usize| {
                    skin.point_board(
                        (x - d.x) * skin.width() / d.width,
                        (y - d.y) * skin.height() / d.height,
                    )
                    .unwrap()
                };
                for row in 0..3 {
                    for col in 0..if row == 2 { 9 } else { 10 } {
                        let (x, y) = at(x0 + dx * col, y0 + dy * row);
                        assert_eq!(
                            (x - 31) / 2,
                            col as u32,
                            "{} scale {scale} row {row}",
                            model.id
                        );
                        let top = first_row + 5 * row as u32;
                        assert!(
                            (top..top + 4).contains(&y),
                            "{} row {row} got {y}",
                            model.id
                        );
                    }
                }
                let (x, y) = at(x0 + dx * 3, y0 + dy * 3);
                assert!((35..=40).contains(&x) && (first_row + 15..first_row + 19).contains(&y));
            }
        }
    }

    /// The book pages of the point-reading shells map to the 54x72 board: the
    /// first and last cells sit at the page corners, and clicks on the screen
    /// or outside the pages are not board clicks.
    #[test]
    fn point_board_clicks_land_on_the_book_pages() {
        use bbkemu_core::model::{MODEL_T800, MODEL_T900};
        for model in [&MODEL_T800, &MODEL_T900] {
            for scale in [1, 4] {
                let skin = DeviceSkin::code(model, scale).expect("skin must render");
                let device = skin.spec.device;
                let board = skin.board.expect("point-reading shell has a board");
                let at = |sx: usize, sy: usize| {
                    let x = (sx - device.x) * skin.width() / device.width;
                    let y = (sy - device.y) * skin.height() / device.height;
                    skin.point_board(x, y)
                };
                assert_eq!(
                    at(board.x + board.width / 20, board.y + board.height / 20),
                    Some((0, 0)),
                    "{} scale {scale} first cell",
                    model.id
                );
                assert_eq!(
                    at(board.x + board.width - 4, board.y + board.height - 4),
                    Some((53, 71)),
                    "{} scale {scale} last cell",
                    model.id
                );
                assert_eq!(
                    skin.point_board(skin.width() - 1, 0),
                    None,
                    "{} scale {scale} outside the pages",
                    model.id
                );
                let screen = skin.spec.screen;
                let x = skin.scale_x(screen.x + screen.width / 2);
                let y = skin.scale_y(screen.y + screen.height / 2);
                assert_eq!(
                    skin.point_board(x, y),
                    None,
                    "{} scale {scale} screen is not a board cell",
                    model.id
                );
            }
        }
    }

    #[test]
    fn preview_notice_is_part_of_the_preview_shell_only() {
        use bbkemu_core::model::{MODEL_4980, MODEL_717};

        let shell = DeviceSkin::code(&MODEL_717, 4).expect("skin");
        assert!(shell.notice.is_some());

        let mut with_notice = Vec::new();
        shell.render_preview(None, &mut with_notice);
        let mut blank = Vec::new();
        shell.render_shell(None, &mut blank);

        assert_ne!(
            with_notice, blank,
            "the notice must change the preview shell"
        );
        assert_eq!(blank, shell.pixels, "the blank shell must stay clean");

        let screen = shell.spec.screen;
        let x0 = shell.scale_x(screen.x);
        let y0 = shell.scale_y(screen.y);
        let x1 = shell.scale_x(screen.x + screen.width);
        let y1 = shell.scale_y(screen.y + screen.height);
        let mut changed = 0;
        for y in 0..shell.height() {
            for x in 0..shell.width() {
                if with_notice[y * shell.width() + x] != blank[y * shell.width() + x] {
                    assert!(
                        (x0..x1).contains(&x) && (y0..y1).contains(&y),
                        "notice changed pixels outside the screen at ({x},{y})"
                    );
                    changed += 1;
                }
            }
        }
        assert!(changed > 0, "the notice must draw text");

        let firmware = DeviceSkin::code(&MODEL_4980, 4).expect("skin");
        assert!(firmware.notice.is_none());
        let mut preview = Vec::new();
        firmware.render_preview(None, &mut preview);
        assert_eq!(preview, firmware.pixels);
    }

    #[test]
    fn the_notice_screen_fills_the_panel_with_ink_on_paper() {
        use bbkemu_core::model::MODEL_717;

        let model = &MODEL_717;
        let panel = panel_geometry(model);
        let pixels = notice_screen(model);
        assert_eq!(pixels.len(), panel.width * panel.height);
        assert!(
            pixels.iter().any(|&pixel| pixel == model.panel_shades[0]),
            "the paper background must remain visible"
        );
        assert!(
            pixels.iter().any(|&pixel| pixel == model.panel_shades[1]),
            "the notice text must be drawn"
        );
    }
}
