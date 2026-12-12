//! BBKEmu standalone frontend

use std::fs;
use std::io::ErrorKind;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use anyhow::Result;
use clap::Parser;

use bbkemu_core::input::BbkKey;
use bbkemu_core::lcd::LcdOrientation;
use bbkemu_core::save::SaveState;
use bbkemu_core::{model, BbkModel, Emulator};
use bbkemu_ui::DeviceSkin;
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

/// Flash image kept next to the firmware: the dictionary's own memory.
const FLASH_IMAGE: &str = "flash.bin";
/// Emulator save state for dictionary mode.
const STATE_FILE: &str = "state.sav";

#[derive(Parser)]
#[command(name = "bbkemu")]
#[command(about = "BBK electronic dictionary game emulator")]
struct Cli {
    /// GAM file to load; omit it to boot the stock firmware as a dictionary
    #[arg(value_name = "GAME")]
    game: Option<PathBuf>,

    /// System directory that holds bbkemu/<model>/
    #[arg(long, value_name = "DIR", default_value = "system")]
    system_dir: PathBuf,

    /// Display scale factor
    #[arg(short, long, default_value = "4", value_parser = clap::value_parser!(u32).range(1..=16))]
    scale: u32,

    /// Start in fullscreen mode
    #[arg(short, long)]
    fullscreen: bool,

    /// BBK model: 4980 or 4988
    #[arg(short, long, default_value = "4980")]
    model: String,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,

    /// Output PNG file path
    #[arg(short, long, default_value = "output.png")]
    output: PathBuf,

    /// Run headless for this many frames and write --output
    #[arg(long)]
    frames: Option<u64>,

    /// Swap LCD width and height for landscape display
    #[arg(long)]
    swap_lcd: bool,

    /// Show only the 159x96 LCD instead of the whole device
    #[arg(long = "lcd-only")]
    lcd_only: bool,

    /// CPU clock rate multiplier (0.25 - 8.0)
    #[arg(long, default_value = "1.0")]
    cpu_rate: f32,

    /// Timer clock rate multiplier (0.25 - 8.0)
    #[arg(long, default_value = "1.0")]
    timer_rate: f32,

    /// Minimum key repeat interval in milliseconds (0 = no limit)
    #[arg(long, default_value = "0")]
    key_repeat_interval: u64,

    /// Cheat codes (format: AAAAAAVV for address=value, can specify multiple)
    #[arg(long)]
    cheat: Vec<String>,

    /// Take a screenshot after N frames and exit (saves as PNG)
    #[arg(short = 'S', long = "screenshot", value_name = "PATH")]
    screenshot: Option<PathBuf>,

    /// Number of frames to run before taking screenshot (default: 30)
    #[arg(long = "screenshot-frames", default_value = "30")]
    screenshot_frames: u32,
}

/// Logger for the frontend.
///
/// Records are filtered by log *target*, which is the module path: this crate's
/// root is `bbk_emu` (the binary target is `bbk-emu`, hyphen folded to an
/// underscore), not the package name `bbkemu`. A `bbkemu` directive matched
/// nothing at all, so every message here — the boot banner, the flash image
/// path, the chosen save file — was dropped unless it was a warning.
///
/// `RUST_LOG`, when set, replaces this default wholesale, which is the usual
/// `env_logger` contract: `RUST_LOG=off` really is silent, and detail is
/// raised with `RUST_LOG=warn,bbkemu_core=debug`.
fn log_builder(level: log::LevelFilter, rust_log: Option<&str>) -> env_logger::Builder {
    let mut builder = env_logger::Builder::new();
    match rust_log {
        Some(directives) => {
            builder.parse_filters(directives);
        }
        None => {
            builder
                .filter_level(log::LevelFilter::Warn)
                .filter_module(module_path!(), level)
                .filter_module("bbkemu_core", level);
        }
    }
    builder
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Setup logging
    let log_level = if cli.debug {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    };
    let rust_log = std::env::var("RUST_LOG").ok();
    log_builder(log_level, rust_log.as_deref()).init();

    log::info!("BBKEmu starting...");

    // Select model
    let bbk_model: &'static BbkModel = model::from_id(&cli.model)
        .ok_or_else(|| anyhow::anyhow!("unknown model '{}': expected 4980 or 4988", cli.model))?;

    log::info!("Creating emulator...");
    let mut emu = Emulator::new(bbk_model);
    if cli.swap_lcd {
        emu.set_lcd_orientation(LcdOrientation::Landscape);
        log::info!("LCD orientation: Landscape (swapped)");
    }
    emu.set_cpu_rate(cli.cpu_rate);
    emu.set_timer_rate(cli.timer_rate);
    emu.set_key_repeat_interval(cli.key_repeat_interval);
    log::info!(
        "CPU rate: {}x, Timer rate: {}x, Key repeat interval: {}ms",
        emu.cpu_rate(),
        emu.timer_rate(),
        emu.key_repeat_interval()
    );

    // Add cheat codes
    for cheat_code in &cli.cheat {
        if let Some(id) = emu.cheat.add_cheat(cheat_code) {
            log::info!("Added cheat {}: {}", id, cheat_code);
        } else {
            log::warn!("Invalid cheat code: {}", cheat_code);
        }
    }

    log::info!("Emulator created");

    // Load the firmware from the fixed per-model directory.
    let firmware = bbkemu_core::firmware::load(&cli.system_dir, bbk_model)
        .map_err(|error| anyhow::anyhow!("{}: {error}", bbk_model.name))?;
    emu.load_rom_8(&firmware.font);
    emu.load_rom_e(&firmware.os);

    // Load the game, or boot the firmware on its own when no game is given:
    // without a card the OS comes up as the dictionary it is.
    let (save_path, flash_path) = match &cli.game {
        Some(game) => {
            let game_data = fs::read(game)?;
            emu.load_gam(&game_data)?;
            log::info!("Game: {}", game.display());
            (game.with_extension("sav"), None)
        }
        None => {
            let model_dir = bbkemu_core::firmware::firmware_dir(&cli.system_dir, bbk_model)
                .ok_or_else(|| {
                    anyhow::anyhow!("{}: firmware directory not found", bbk_model.name)
                })?;
            let flash_path = model_dir.join(FLASH_IMAGE);
            // The chip keeps whatever the last session left in it; a machine
            // that has never run boots from a blank, erased chip and formats
            // it itself.
            let image = match fs::read(&flash_path) {
                Ok(image) => {
                    log::info!("Flash image: {}", flash_path.display());
                    Some(image)
                }
                Err(error) if error.kind() == ErrorKind::NotFound => None,
                Err(error) => return Err(error.into()),
            };
            emu.boot(image.as_deref());
            log::info!("Dictionary mode: no game card");
            (model_dir.join(STATE_FILE), Some(flash_path))
        }
    };

    log::info!("Starting BBKEmu with model {}", bbk_model.name);
    log::info!("Scale: {}x", cli.scale);

    if let Some(frames) = cli.frames {
        run_headless(&mut emu, frames, &cli.output, cli.scale)?;
        write_flash_image(&emu, flash_path.as_deref());
        return Ok(());
    }

    // Screenshot mode: run N frames then save screenshot and exit
    if let Some(ref screenshot_path) = cli.screenshot {
        log::info!(
            "Running {} frames before taking screenshot...",
            cli.screenshot_frames
        );
        for _ in 0..cli.screenshot_frames {
            emu.run_frame();
        }
        let lcd_buffer = emu.render_lcd_buffer();
        save_png(
            screenshot_path,
            &lcd_buffer,
            cli.scale,
            emu.lcd_orientation(),
        )?;
        log::info!("Screenshot saved to {}", screenshot_path.display());
        write_flash_image(&emu, flash_path.as_deref());
        return Ok(());
    }

    log::info!("Save file: {}", save_path.display());

    // Build the code-drawn device skin unless --lcd-only was requested.
    let skin = if cli.lcd_only {
        log::info!("LCD-only mode: showing the 159x96 display");
        None
    } else {
        Some(DeviceSkin::code(bbk_model, cli.scale)?)
    };

    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App::new(emu, skin, cli.scale, cli.fullscreen, save_path, flash_path);
    event_loop.run_app(&mut app)?;
    Ok(())
}

/// Write the flash chip back to disk, so the next session resumes the
/// dictionary instead of formatting a blank one.
fn write_flash_image(emu: &Emulator, path: Option<&Path>) {
    let Some(path) = path else {
        return;
    };
    match fs::write(path, emu.flash()) {
        Ok(()) => log::info!("Flash image saved to {}", path.display()),
        Err(error) => log::error!("Failed to save flash image: {error}"),
    }
}

fn run_headless(emu: &mut Emulator, frames: u64, output: &PathBuf, scale: u32) -> Result<()> {
    for _ in 0..frames {
        emu.run_frame();
    }
    let lcd_buffer = emu.render_lcd_buffer();
    save_png(output, &lcd_buffer, scale, emu.lcd_orientation())?;
    log::info!(
        "Emulation complete after {} frames at PC=0x{:04X} ({} cycles)",
        emu.frame_count(),
        emu.cpu.pc(),
        emu.cpu.cycles()
    );
    log::info!("Output saved to {}", output.display());
    Ok(())
}

struct App {
    emu: Emulator,
    skin: Option<DeviceSkin>,
    skin_buffer: Vec<u32>,
    pressed_key: Option<BbkKey>,
    cursor_position: Option<(f64, f64)>,
    scale: u32,
    fullscreen: bool,
    window: Option<Rc<Window>>,
    context: Option<Context<Rc<Window>>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    next_frame: Instant,
    save_path: PathBuf,
    /// Flash image to write back on exit; only set in dictionary mode.
    flash_path: Option<PathBuf>,
}

impl App {
    fn new(
        emu: Emulator,
        skin: Option<DeviceSkin>,
        scale: u32,
        fullscreen: bool,
        save_path: PathBuf,
        flash_path: Option<PathBuf>,
    ) -> Self {
        Self {
            emu,
            skin,
            skin_buffer: Vec::new(),
            pressed_key: None,
            cursor_position: None,
            scale,
            fullscreen,
            window: None,
            context: None,
            surface: None,
            next_frame: Instant::now(),
            save_path,
            flash_path,
        }
    }

    fn draw(&mut self) -> std::result::Result<(), String> {
        let window = self.window.as_ref().expect("window must exist");
        let surface = self.surface.as_mut().expect("surface must exist");
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);
        surface
            .resize(
                NonZeroU32::new(width).unwrap(),
                NonZeroU32::new(height).unwrap(),
            )
            .map_err(|error| error.to_string())?;

        let mut buffer = surface.buffer_mut().map_err(|error| error.to_string())?;

        if let Some(skin) = &self.skin {
            // Whole-device mode: composite the live LCD into the code-drawn
            // shell, then map the skin buffer onto the surface.
            let pixels = self.emu.render_lcd_buffer();
            skin.render_into(&pixels, self.pressed_key, &mut self.skin_buffer);
            let skin_width = skin.width();
            let skin_height = skin.height();
            for y in 0..height as usize {
                let source_y = y * skin_height / height as usize;
                for x in 0..width as usize {
                    let source_x = x * skin_width / width as usize;
                    buffer[y * width as usize + x] =
                        self.skin_buffer[source_y * skin_width + source_x];
                }
            }
        } else {
            // LCD-only mode: preserve the existing direct LCD rendering.
            let pixels = self.emu.render_lcd_buffer();
            let display_width = self.emu.display_width();
            let display_height = self.emu.display_height();
            let orientation = self.emu.lcd_orientation();
            for y in 0..height as usize {
                for x in 0..width as usize {
                    let (source_x, source_y) = match orientation {
                        LcdOrientation::Portrait => {
                            (x * 159 / width as usize, y * 96 / height as usize)
                        }
                        LcdOrientation::Landscape => {
                            let orig_x = display_width - 1 - x * display_width / width as usize;
                            let orig_y = y * display_height / height as usize;
                            (orig_y.min(158), orig_x.min(95))
                        }
                    };
                    buffer[y * width as usize + x] = if pixels[source_y * 159 + source_x] {
                        0x0014_1814
                    } else {
                        0x00a8_b8a0
                    };
                }
            }
        }
        buffer.present().map_err(|error| error.to_string())?;
        Ok(())
    }

    /// Translate a physical window coordinate into a virtual key press.
    fn press_at(&mut self, x: f64, y: f64) {
        let Some(skin) = &self.skin else {
            return;
        };
        if let Some(key) = skin.hit_test(x as usize, y as usize) {
            log::debug!("virtual key press: {}", key.name());
            self.emu.key_down(key);
            self.pressed_key = Some(key);
        }
    }

    fn release_key(&mut self) {
        self.emu.key_up();
        self.pressed_key = None;
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let (window_width, min_width, min_height) = match &self.skin {
            Some(skin) => (
                skin.width() as u32,
                skin.width() as u32,
                skin.height() as u32,
            ),
            None => {
                let width = self.emu.display_width() as u32;
                (width * self.scale, width, self.emu.display_height() as u32)
            }
        };
        let window_height = match &self.skin {
            Some(skin) => skin.height() as u32,
            None => self.emu.display_height() as u32 * self.scale,
        };
        let mut attributes = Window::default_attributes()
            .with_title("BBKEmu")
            .with_inner_size(LogicalSize::new(window_width as f64, window_height as f64))
            .with_min_inner_size(LogicalSize::new(min_width as f64, min_height as f64));
        if self.fullscreen {
            attributes = attributes.with_fullscreen(Some(Fullscreen::Borderless(None)));
        }

        let window = match event_loop.create_window(attributes) {
            Ok(window) => Rc::new(window),
            Err(error) => {
                log::error!("Failed to create window: {error}");
                event_loop.exit();
                return;
            }
        };
        let context = match Context::new(window.clone()) {
            Ok(context) => context,
            Err(error) => {
                log::error!("Failed to create display context: {error}");
                event_loop.exit();
                return;
            }
        };
        let surface = match Surface::new(&context, window.clone()) {
            Ok(surface) => surface,
            Err(error) => {
                log::error!("Failed to create display surface: {error}");
                event_loop.exit();
                return;
            }
        };
        self.window = Some(window);
        self.context = Some(context);
        self.surface = Some(surface);
        self.next_frame = Instant::now();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.draw() {
                    log::error!("Failed to render frame: {error}");
                    event_loop.exit();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                // Mouse coordinates are physical pixels, matching the skin buffer.
                if self.skin.is_some() {
                    self.cursor_position = Some((position.x, position.y));
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                if self.skin.is_none() {
                    return;
                }
                match state {
                    ElementState::Pressed => {
                        if let Some((x, y)) = self.cursor_position {
                            self.press_at(x, y);
                        }
                    }
                    ElementState::Released => self.release_key(),
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                if code == KeyCode::F5 && event.state == ElementState::Pressed {
                    // Save state
                    let state = self.emu.save_state();
                    match std::fs::write(&self.save_path, state.to_bytes()) {
                        Ok(()) => log::info!("State saved to {}", self.save_path.display()),
                        Err(error) => log::error!("Failed to save state: {error}"),
                    }
                    return;
                }
                if code == KeyCode::F8 && event.state == ElementState::Pressed {
                    // Load state
                    if self.save_path.exists() {
                        match std::fs::read(&self.save_path) {
                            Ok(bytes) => match SaveState::from_bytes(&bytes) {
                                Ok(state) => match self.emu.load_save_state(&state) {
                                    Ok(()) => {
                                        log::info!("State loaded from {}", self.save_path.display())
                                    }
                                    Err(error) => log::error!("Failed to load state: {error}"),
                                },
                                Err(error) => log::error!("Failed to parse state: {error}"),
                            },
                            Err(error) => log::error!("Failed to read save file: {error}"),
                        }
                    } else {
                        log::warn!("No save file found at {}", self.save_path.display());
                    }
                    return;
                }
                if code == KeyCode::F12 && event.state == ElementState::Pressed {
                    let pixels = self.emu.render_lcd_buffer();
                    let path = PathBuf::from("bbkemu-screenshot.png");
                    match save_png(&path, &pixels, 1, self.emu.lcd_orientation()) {
                        Ok(()) => log::info!("Screenshot saved to {}", path.display()),
                        Err(error) => log::error!("Failed to save screenshot: {error}"),
                    }
                    return;
                }
                if code == KeyCode::Escape && event.state == ElementState::Pressed {
                    event_loop.exit();
                    return;
                }
                if let Some(key) = map_key(code) {
                    // Auto-repeat must not flip the power switch back and forth
                    // while the key is held down.
                    if event.repeat && key == BbkKey::OnOff {
                        return;
                    }
                    match event.state {
                        ElementState::Pressed => {
                            self.emu.key_down(key);
                            self.pressed_key = Some(key);
                        }
                        ElementState::Released => self.release_key(),
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        if now >= self.next_frame {
            self.emu.run_frame();
            if let Some(window) = &self.window {
                window.request_redraw();
            }
            self.next_frame = now + Duration::from_micros(16_667);
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }

    /// The dictionary keeps its memory in the flash chip, so the image has to
    /// go back to disk when the window closes.
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        write_flash_image(&self.emu, self.flash_path.as_deref());
    }
}

fn map_key(code: KeyCode) -> Option<BbkKey> {
    Some(match code {
        KeyCode::F1 => BbkKey::OnOff,
        KeyCode::ArrowUp => BbkKey::Up,
        KeyCode::ArrowDown => BbkKey::Down,
        KeyCode::ArrowLeft => BbkKey::Left,
        KeyCode::ArrowRight => BbkKey::Right,
        KeyCode::Enter => BbkKey::Enter,
        KeyCode::Backspace => BbkKey::Exit,
        KeyCode::Delete => BbkKey::Del,
        KeyCode::Space => BbkKey::Space,
        KeyCode::PageUp => BbkKey::PgUp,
        KeyCode::PageDown => BbkKey::PgDn,
        KeyCode::Digit0 => BbkKey::Key0,
        KeyCode::Digit1 => BbkKey::Key1,
        KeyCode::Digit2 => BbkKey::Key2,
        KeyCode::Digit3 => BbkKey::Key3,
        KeyCode::Digit4 => BbkKey::Key4,
        KeyCode::Digit5 => BbkKey::Key5,
        KeyCode::Digit6 => BbkKey::Key6,
        KeyCode::Digit7 => BbkKey::Key7,
        KeyCode::Digit8 => BbkKey::Key8,
        KeyCode::Digit9 => BbkKey::Key9,
        KeyCode::KeyQ => BbkKey::Q,
        KeyCode::KeyW => BbkKey::W,
        KeyCode::KeyE => BbkKey::E,
        KeyCode::KeyR => BbkKey::R,
        KeyCode::KeyT => BbkKey::T,
        KeyCode::KeyY => BbkKey::Y,
        KeyCode::KeyU => BbkKey::U,
        KeyCode::KeyI => BbkKey::I,
        KeyCode::KeyO => BbkKey::O,
        KeyCode::KeyP => BbkKey::P,
        KeyCode::KeyA => BbkKey::A,
        KeyCode::KeyS => BbkKey::S,
        KeyCode::KeyD => BbkKey::D,
        KeyCode::KeyF => BbkKey::F,
        KeyCode::KeyG => BbkKey::G,
        KeyCode::KeyH => BbkKey::H,
        KeyCode::KeyJ => BbkKey::J,
        KeyCode::KeyK => BbkKey::K,
        KeyCode::KeyL => BbkKey::L,
        KeyCode::KeyZ => BbkKey::Z,
        KeyCode::KeyX => BbkKey::X,
        KeyCode::KeyC => BbkKey::C,
        KeyCode::KeyV => BbkKey::V,
        KeyCode::KeyB => BbkKey::B,
        KeyCode::KeyN => BbkKey::N,
        KeyCode::KeyM => BbkKey::M,
        _ => return None,
    })
}

fn save_png(
    path: &PathBuf,
    pixels: &[bool; 159 * 96],
    scale: u32,
    orientation: LcdOrientation,
) -> Result<()> {
    let (img_width, img_height) = match orientation {
        LcdOrientation::Portrait => (159 * scale, 96 * scale),
        LcdOrientation::Landscape => (96 * scale, 159 * scale),
    };

    let mut img = image::RgbImage::new(img_width, img_height);

    // Colors (RGB format)
    let bg_color = image::Rgb([0xDA, 0xD6, 0x00]); // Grey background
    let fg_color = image::Rgb([0x00, 0x00, 0x00]); // Black foreground

    match orientation {
        LcdOrientation::Portrait => {
            for y in 0..96u32 {
                for dy in 0..scale {
                    for x in 0..159u32 {
                        let pixel = pixels[(y * 159 + x) as usize];
                        let color = if pixel { fg_color } else { bg_color };
                        for dx in 0..scale {
                            img.put_pixel(x * scale + dx, y * scale + dy, color);
                        }
                    }
                }
            }
        }
        LcdOrientation::Landscape => {
            // Rotated 90 degrees clockwise
            for x in 0..159u32 {
                for dx in 0..scale {
                    for y in (0..96u32).rev() {
                        let pixel = pixels[(y * 159 + x) as usize];
                        let color = if pixel { fg_color } else { bg_color };
                        for dy in 0..scale {
                            img.put_pixel((95 - y) * scale + dy, x * scale + dx, color);
                        }
                    }
                }
            }
        }
    }

    img.save(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The frontend's own records have to pass its own filter: the observable
    /// bug was a `bbkemu` directive against a `bbk_emu` target, which silently
    /// dropped every info message this crate logged.
    #[test]
    fn the_frontend_can_see_its_own_logs() {
        let logger = log_builder(log::LevelFilter::Info, None).build();
        let here = module_path!();
        for level in [log::Level::Info, log::Level::Warn] {
            let record = record(level, here);
            assert!(
                logger.matches(&record),
                "{level} from {here} must reach the console"
            );
        }

        // Everything else stays quiet unless it warns, so the dictionary's own
        // chatter does not drown out the frontend.
        assert!(!logger.matches(&record(log::Level::Info, "winit")));
    }

    fn record(level: log::Level, target: &str) -> log::Record<'_> {
        log::Record::builder()
            .level(level)
            .target(target)
            .args(format_args!("message"))
            .build()
    }

    /// `RUST_LOG` is the standard way to turn detail up for one investigation,
    /// so it has to be able to override the default level — and to silence the
    /// emulator entirely, which module directives in the builder would not
    /// allow.
    #[test]
    fn rust_log_replaces_the_default_filter() {
        let here = module_path!();

        let quieter = log_builder(log::LevelFilter::Info, Some("warn")).build();
        assert!(!quieter.matches(&record(log::Level::Info, here)));

        let off = log_builder(log::LevelFilter::Info, Some("off")).build();
        assert!(!off.matches(&record(log::Level::Error, here)));

        let louder = log_builder(log::LevelFilter::Info, Some("bbk_emu=debug")).build();
        assert!(louder.matches(&record(log::Level::Debug, here)));
    }

    #[test]
    fn maps_navigation_and_action_keys() {
        assert_eq!(map_key(KeyCode::ArrowUp), Some(BbkKey::Up));
        assert_eq!(map_key(KeyCode::Enter), Some(BbkKey::Enter));
        assert_eq!(map_key(KeyCode::Backspace), Some(BbkKey::Exit));
    }

    #[test]
    fn leaves_unmapped_host_keys_available_to_frontend() {
        assert_eq!(map_key(KeyCode::Tab), None);
        assert_eq!(map_key(KeyCode::Escape), None);
    }

    #[test]
    fn f1_is_the_power_switch() {
        assert_eq!(map_key(KeyCode::F1), Some(BbkKey::OnOff));
    }

    #[test]
    fn lcd_only_flag_is_off_by_default() {
        let cli = Cli::try_parse_from(["bbk-emu", "game.gam"]).expect("default CLI must parse");
        assert!(!cli.lcd_only);
    }

    #[test]
    fn lcd_only_flag_can_be_requested() {
        let cli = Cli::try_parse_from(["bbk-emu", "game.gam", "--lcd-only"])
            .expect("lcd-only CLI must parse");
        assert!(cli.lcd_only);
    }
}
