//! BBKEmu standalone frontend

mod audio;
mod books;

use std::fs;
use std::io::ErrorKind;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use anyhow::Result;
use clap::Parser;

use bbkemu_core::audio::AUDIO_SAMPLE_RATE;
use bbkemu_core::input::BbkKey;
use bbkemu_core::lcd::{Frame, LcdOrientation};
use bbkemu_core::save::SaveState;
use bbkemu_core::{firmware, model, BbkModel, Machine};
use bbkemu_ui::{panel_geometry, DeviceSkin};
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

/// Flash image kept in the device save directory: the dictionary's own memory.
const FLASH_IMAGE: &str = "flash.bin";
/// Emulator save state for dictionary mode.
const STATE_FILE: &str = "state.sav";
/// Mono samples mixed per 60 Hz video frame.
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = (AUDIO_SAMPLE_RATE / 60) as usize;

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

    /// Firmware models: 4980, 4988, 5980, 6988, 7980, 9188, 9288, 9288S, 9288T, 9388, 9588, 9688, A100, T800, T900.
    /// Shell previews: 3288, 3289, 3680, 3980, 3988, 4668, 4680, 5988, 6980.
    #[arg(short, long, default_value = "4980")]
    model: String,

    /// Save device data under DIR/bbkemu/<model> (default: saves beside the system directory)
    #[arg(long, value_name = "DIR")]
    save_dir: Option<PathBuf>,

    /// Import a file to drive A in the point-reading save overlay and exit
    #[arg(long, conflicts_with_all=["game","list_books","frames","screenshot"])]
    import_book: Option<PathBuf>,

    /// List files at the root of the point-reading book volume and exit
    #[arg(long,conflicts_with_all=["game","frames","screenshot"])]
    list_books: bool,

    /// Allow the T800/T900 firmware to record from the default microphone
    #[arg(long)]
    microphone: bool,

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

    /// Show only the LCD instead of the whole device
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

fn prepare_save_dir(system: &Path, dir: &Path) -> Result<()> {
    let bios = system.join(firmware::CORE_DIR).canonicalize()?;
    // Resolve existing parents before creating anything under a user-selected path.
    let parent = dir
        .ancestors()
        .find(|p| p.exists())
        .unwrap_or(Path::new("."));
    anyhow::ensure!(
        !parent.canonicalize()?.starts_with(&bios),
        "Save directory overlaps firmware"
    );
    fs::create_dir_all(dir)?;
    anyhow::ensure!(
        !dir.canonicalize()?.starts_with(bios),
        "Save directory overlaps firmware"
    );
    Ok(())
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
    let bbk_model: &'static BbkModel = model::from_id(&cli.model).ok_or_else(|| {
        anyhow::anyhow!(
            "unknown model '{}', see --help for supported models",
            cli.model
        )
    })?;
    let save_root = cli
        .save_dir
        .clone()
        .unwrap_or_else(|| cli.system_dir.with_file_name("saves"));
    let model_dir = save_root.join(firmware::CORE_DIR).join(bbk_model.id);
    if cli.game.is_none()
        && !bbk_model.is_shell_only()
        && firmware::firmware_dir(&cli.system_dir, bbk_model).is_some()
        && (bbk_model.is_s1c33()
            || bbk_model.is_pointread()
            || matches!(bbk_model.id, "4980" | "4988" | "5980" | "A100"))
    {
        prepare_save_dir(&cli.system_dir, &model_dir)?;
    }
    if cli.list_books || cli.import_book.is_some() {
        return books::run(
            &cli.system_dir,
            Some(&save_root),
            bbk_model,
            cli.import_book.as_deref(),
        );
    }
    if bbk_model.is_shell_only() {
        anyhow::ensure!(
            cli.game.is_none(),
            "{} only supports shell preview and cannot load games",
            bbk_model.id
        );
        log::info!("{} shell preview (no firmware or emulation)", bbk_model.id);
        let skin = DeviceSkin::code(bbk_model, cli.scale)?;
        if let Some(path) = cli.frames.map(|_| &cli.output).or(cli.screenshot.as_ref()) {
            save_preview(path, &skin, None)?;
            log::info!("Preview saved to {}", path.display());
            return Ok(());
        }
        return App::new(&cli, bbk_model, None, Some(skin), PathBuf::new(), None).run();
    }
    let is_7980 = bbk_model.id == model::MODEL_7980.id;
    let is_a100 = bbk_model.id == model::MODEL_A100.id;
    let is_jz47x0 = bbk_model.id == model::MODEL_9588.id || bbk_model.id == model::MODEL_9388.id;
    let is_pointread = bbk_model.id == model::MODEL_T800.id || bbk_model.id == model::MODEL_T900.id;

    log::info!("Creating emulator...");
    let (mut machine, save_path, flash_path) = if is_a100 {
        if cli.game.is_some() {
            anyhow::bail!(
                "the A100 runs its own firmware and has no game-card slot; \
                 run it without a GAME argument"
            );
        }
        let loaded = firmware::load_a100(&cli.system_dir)
            .map_err(|error| anyhow::anyhow!("{}: {error}", bbk_model.name))?;
        let flash_path = model_dir.join(FLASH_IMAGE);
        let flash = match fs::read(&flash_path) {
            Ok(data) => {
                anyhow::ensure!(data.len() == loaded.flash.len(), "Invalid A100 save size");
                data
            }
            Err(e) if e.kind() == ErrorKind::NotFound => loaded.flash,
            Err(e) => return Err(e.into()),
        };
        log::info!(
            "Firmware: {} bytes ROM, {} bytes flash, {} bytes RAM",
            loaded.rom.len(),
            flash.len(),
            loaded.ram.len()
        );
        (
            Machine::new_a100(loaded.rom, flash, loaded.ram),
            PathBuf::new(),
            // The chip keeps the firmware's own changes between sessions.
            Some(flash_path),
        )
    } else if bbk_model.id == "9688" {
        if cli.game.is_some() {
            anyhow::bail!("9688 takes no GAME argument")
        }
        (
            Machine::boot_9688(&cli.system_dir, None).map_err(anyhow::Error::msg)?,
            PathBuf::new(),
            None,
        )
    } else if bbk_model.id == "9188" {
        if cli.game.is_some() {
            anyhow::bail!("9188 takes no GAME argument")
        }
        (
            Machine::boot_9188(&cli.system_dir, None).map_err(anyhow::Error::msg)?,
            PathBuf::new(),
            None,
        )
    } else if bbk_model.is_s1c33() {
        if cli.game.is_some() {
            anyhow::bail!("{} takes no GAME argument", bbk_model.name)
        }
        let image = firmware::load_s1c33(&cli.system_dir, bbk_model).map_err(anyhow::Error::msg)?;
        let (board, path) =
            Machine::boot_s1c33(bbk_model, image, Some(&model_dir)).map_err(anyhow::Error::msg)?;
        (board, PathBuf::new(), path)
    } else if is_pointread {
        if cli.game.is_some() {
            anyhow::bail!(
                "the {} runs its own firmware and has no game-card slot; \
                 run it without a GAME argument",
                bbk_model.name
            );
        }
        let board = if bbk_model.id == model::MODEL_T800.id {
            Machine::boot_t800(&cli.system_dir, Some(&save_root))
        } else {
            Machine::boot_t900(&cli.system_dir, Some(&save_root))
        }
        .map_err(|error| anyhow::anyhow!("{}: {error}", bbk_model.name))?;
        (board, PathBuf::new(), None)
    } else if is_jz47x0 {
        if cli.game.is_some() {
            anyhow::bail!(
                "the {} runs its own firmware and has no game-card slot; \
                 run it without a GAME argument",
                bbk_model.name
            );
        }
        // Both JZ47x0 models keep their whole system on one NAND chip: the
        // image is firmware and storage, so there is no flash to write back.
        let image = if bbk_model.id == model::MODEL_9388.id {
            firmware::load_9388(&cli.system_dir)
        } else {
            firmware::load_9588(&cli.system_dir)
        }
        .map_err(|error| anyhow::anyhow!("{}: {error}", bbk_model.name))?;
        log::info!("Firmware: {} byte NAND image", image.len());
        let board = if bbk_model.id == model::MODEL_9388.id {
            Machine::new_9388(image)
        } else {
            Machine::new_9588(image)
        }
        .map_err(|error| anyhow::anyhow!("{}: {error}", bbk_model.name))?;
        (board, PathBuf::new(), None)
    } else if is_7980 {
        if cli.game.is_some() {
            anyhow::bail!(
                "the 7980 runs its own firmware and has no game-card slot; \
                 run it without a GAME argument"
            );
        }
        // The 7980 boots from NOR flash, with the NAND image (when one was
        // dumped next to it) standing in for its internal storage.
        let loaded = firmware::load_7980(&cli.system_dir)
            .map_err(|error| anyhow::anyhow!("{}: {error}", bbk_model.name))?;
        log::info!(
            "Firmware: {} bytes NOR, NAND {}",
            loaded.nor.len(),
            match loaded.nand.as_ref() {
                Some(nand) => format!("{} bytes", nand.len()),
                None => "blank".to_owned(),
            }
        );
        (
            Machine::new_7980(&loaded.nor, loaded.nand.as_deref()),
            PathBuf::new(),
            None,
        )
    } else {
        let mut emu = bbkemu_core::Emulator::new(bbk_model);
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

        // Load the firmware from the fixed per-model directory.
        let loaded = firmware::load(&cli.system_dir, bbk_model)
            .map_err(|error| anyhow::anyhow!("{}: {error}", bbk_model.name))?;
        emu.load_firmware(loaded);

        // Load the game, or boot the firmware on its own when no game is
        // given: without a card the OS comes up as the dictionary it is.
        let paths = match &cli.game {
            Some(game) => {
                let game_data = fs::read(game)?;
                emu.load_gam(&game_data)?;
                log::info!("Game: {}", game.display());
                (game.with_extension("sav"), None)
            }
            None => {
                let flash_path = model_dir.join(FLASH_IMAGE);
                // The chip keeps whatever the last session left in it; a
                // machine that has never run boots from a blank, erased chip
                // and formats it itself.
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
        (Machine::from_emulator(emu), paths.0, paths.1)
    };

    log::info!("Emulator created");
    log::info!("Starting BBKEmu with model {}", bbk_model.name);
    log::info!("Scale: {}x", cli.scale);

    let shades = bbk_model.panel_shades;

    if let Some(frames) = cli.frames {
        for _ in 0..frames {
            machine.run_frame();
            let mut block = [0.0f32; AUDIO_FRAMES_PER_VIDEO_FRAME];
            machine.mix_audio(&mut block);
        }
        let frame = machine.frame();
        save_png(
            &cli.output,
            &frame,
            shades,
            cli.scale,
            orientation_of(&machine),
        )?;
        log::info!(
            "Emulation complete after {frames} frames ({} cycles)",
            machine.cycles()
        );
        log::info!("Output saved to {}", cli.output.display());
        write_flash_image(&machine, flash_path.as_deref());
        return Ok(());
    }

    // Screenshot mode: run N frames then save screenshot and exit
    if let Some(ref screenshot_path) = cli.screenshot {
        log::info!(
            "Running {} frames before taking screenshot...",
            cli.screenshot_frames
        );
        for _ in 0..cli.screenshot_frames {
            machine.run_frame();
            let mut block = [0.0f32; AUDIO_FRAMES_PER_VIDEO_FRAME];
            machine.mix_audio(&mut block);
        }
        let frame = machine.frame();
        save_png(
            screenshot_path,
            &frame,
            shades,
            cli.scale,
            orientation_of(&machine),
        )?;
        log::info!("Screenshot saved to {}", screenshot_path.display());
        write_flash_image(&machine, flash_path.as_deref());
        return Ok(());
    }

    machine.sync_pointread_clock();
    if machine.emulator().is_some() {
        log::info!("Save file: {}", save_path.display());
    }

    // Build the code-drawn device skin unless --lcd-only was requested.
    let skin = if cli.lcd_only {
        let panel = panel_geometry(bbk_model);
        log::info!(
            "LCD-only mode: showing the {}x{} display",
            panel.width,
            panel.height
        );
        None
    } else {
        Some(DeviceSkin::code(bbk_model, cli.scale)?)
    };

    App::new(&cli, bbk_model, Some(machine), skin, save_path, flash_path).run()
}

fn save_preview(path: &Path, skin: &DeviceSkin, pressed: Option<u8>) -> Result<()> {
    let mut pixels = Vec::new();
    skin.render_preview(pressed, &mut pixels);
    image::save_buffer_with_format(
        path,
        &bbkemu_ui::render_rgb(&pixels),
        skin.width() as u32,
        skin.height() as u32,
        image::ColorType::Rgb8,
        image::ImageFormat::Png,
    )?;
    Ok(())
}

/// Write the flash chip back to disk, so the next session resumes the
/// dictionary instead of formatting a blank one. Only the A-series has one.
fn write_flash_image(machine: &Machine, path: Option<&Path>) {
    let Some(path) = path else {
        return;
    };
    if let Some(board) = machine.s1c33() {
        if let Err(e) = board.save_blocks(path) {
            log::error!("Failed to save NAND changes: {e}")
        }
        return;
    }
    if let Some(flash) = machine.a100_flash() {
        match fs::write(path, flash) {
            Ok(()) => log::info!("Flash image saved to {}", path.display()),
            Err(error) => log::error!("Failed to save flash image: {error}"),
        }
        return;
    }
    let Some(emu) = machine.emulator() else {
        return;
    };
    match fs::write(path, emu.flash()) {
        Ok(()) => log::info!("Flash image saved to {}", path.display()),
        Err(error) => log::error!("Failed to save flash image: {error}"),
    }
}

/// LCD orientation of the running machine. The 7980 panel is fixed landscape.
fn orientation_of(machine: &Machine) -> LcdOrientation {
    machine
        .emulator()
        .map(bbkemu_core::Emulator::lcd_orientation)
        .unwrap_or(LcdOrientation::Portrait)
}

struct App {
    machine: Option<Machine>,
    model: &'static BbkModel,
    skin: Option<DeviceSkin>,
    skin_buffer: Vec<u32>,
    skin_resize: Option<std::thread::JoinHandle<Result<DeviceSkin>>>,
    pressed_code: Option<u8>,
    mouse_code: Option<u8>,
    dragging_panel: bool,
    cursor_position: Option<(f64, f64)>,
    scale: u32,
    fullscreen: bool,
    window: Option<Rc<Window>>,
    context: Option<Context<Rc<Window>>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    next_frame: Instant,
    pointread_frame: Option<Frame>,
    save_path: PathBuf,
    /// Flash image to write back on exit; only set in dictionary mode.
    flash_path: Option<PathBuf>,
    /// Host audio output, started for the point-reading boards.
    audio: Option<audio::AudioOutput>,
    microphone_enabled: bool,
    microphone: Option<audio::Microphone>,
    /// Scratch buffer the board appends captured PCM to.
    audio_buffer: Vec<i16>,
}

impl App {
    fn new(
        cli: &Cli,
        model: &'static BbkModel,
        machine: Option<Machine>,
        skin: Option<DeviceSkin>,
        save_path: PathBuf,
        flash_path: Option<PathBuf>,
    ) -> Self {
        Self {
            machine,
            model,
            skin,
            skin_buffer: Vec::new(),
            skin_resize: None,
            pressed_code: None,
            mouse_code: None,
            dragging_panel: false,
            cursor_position: None,
            scale: cli.scale,
            fullscreen: cli.fullscreen,
            window: None,
            context: None,
            surface: None,
            next_frame: Instant::now(),
            pointread_frame: None,
            save_path,
            flash_path,
            audio: None,
            microphone_enabled: cli.microphone,
            microphone: None,
            audio_buffer: Vec::with_capacity(AUDIO_FRAMES_PER_VIDEO_FRAME),
        }
    }

    fn run(mut self) -> Result<()> {
        let event_loop = EventLoop::new()?;
        event_loop.set_control_flow(ControlFlow::Wait);
        event_loop.run_app(&mut self)?;
        Ok(())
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
            let fresh;
            let frame = if let Some(machine) = &mut self.machine {
                let frame = if let Some(frame) = &self.pointread_frame {
                    frame
                } else {
                    fresh = machine.frame();
                    &fresh
                };
                Some(frame)
            } else {
                None
            };
            let skin_width = skin.width();
            let skin_height = skin.height();
            if (width as usize, height as usize) == (skin_width, skin_height) {
                skin.render_to_surface(frame, self.pressed_code, &mut buffer);
            } else {
                // Keep the previous shell interactive while one resample is in flight.
                if self.model.is_pointread()
                    && self.skin_resize.is_none()
                    && size.width != 0
                    && size.height != 0
                {
                    let model = self.model;
                    self.skin_resize = Some(std::thread::spawn(move || {
                        DeviceSkin::pointread_at_size(model, width as usize, height as usize)
                    }));
                }
                self.skin_buffer.resize(skin_width * skin_height, 0);
                skin.render_to_surface(frame, self.pressed_code, &mut self.skin_buffer);
                for y in 0..height as usize {
                    let source_y = y * skin_height / height as usize;
                    for x in 0..width as usize {
                        let source_x = x * skin_width / width as usize;
                        buffer[y * width as usize + x] =
                            self.skin_buffer[source_y * skin_width + source_x];
                    }
                }
            }
        } else if let Some(machine) = &mut self.machine {
            let frame = machine.frame();
            // LCD-only mode: draw the panel itself, honouring the A-series
            // landscape swap.
            let shades = self.model.panel_shades;
            let (lcd_width, lcd_height) = (frame.width(), frame.height());
            let landscape = orientation_of(machine) == LcdOrientation::Landscape;
            for y in 0..height as usize {
                for x in 0..width as usize {
                    let (source_x, source_y) = if landscape {
                        let orig_x = lcd_width - 1 - x * lcd_width / width as usize;
                        let orig_y = y * lcd_height / height as usize;
                        (orig_y.min(lcd_width - 1), orig_x.min(lcd_height - 1))
                    } else {
                        (
                            x * lcd_width / width as usize,
                            y * lcd_height / height as usize,
                        )
                    };
                    let pixel = if frame.geometry().is_color() {
                        bbkemu_ui::rgb565_to_rgb(frame.rgb(source_x, source_y).unwrap_or(0))
                    } else {
                        let shade = frame.shade(source_x, source_y) as usize;
                        shades[shade.min(shades.len() - 1)]
                    };
                    buffer[y * width as usize + x] = pixel;
                }
            }
        }
        buffer.present().map_err(|error| error.to_string())?;
        Ok(())
    }

    /// Translate a physical window coordinate into a virtual key press.
    fn press_at(&mut self, x: f64, y: f64) {
        let (x, y) = match (&self.skin, &self.window) {
            (Some(skin), Some(window)) => {
                let size = window.inner_size();
                (
                    x * skin.width() as f64 / size.width.max(1) as f64,
                    y * skin.height() as f64 / size.height.max(1) as f64,
                )
            }
            _ => (x, y),
        };
        if let Some(machine) = self.machine.as_mut().filter(|_| self.model.has_touch()) {
            let point = match &self.skin {
                Some(skin) => skin.panel_point(x as usize, y as usize),
                None => self.window.as_ref().and_then(|window| {
                    let size = window.inner_size();
                    if size.width == 0 || size.height == 0 {
                        return None;
                    }
                    Some((
                        x as usize * self.model.lcd_width as usize / size.width as usize,
                        y as usize * self.model.lcd_height as usize / size.height as usize,
                    ))
                }),
            };
            if point.is_some() {
                self.dragging_panel = true;
                machine.set_touch(point);
                return;
            }
        }
        if self.dragging_panel {
            return;
        }
        let Some(skin) = &self.skin else {
            return;
        };
        if let Some(code) = skin.hit_test_code(x as usize, y as usize) {
            log::debug!("virtual key press: code {code}");
            if let Some(machine) = &mut self.machine {
                if self.model.is_pointread() {
                    machine.set_pointread_pointer(Some(code));
                } else {
                    machine.key_down_code(code);
                }
            }
            self.pressed_code = Some(code);
            self.mouse_code = Some(code);
            return;
        }
        // Not the screen and not a key: the two book pages are the
        // electromagnetic point board.
        if let Some((bx, by)) = skin.point_board(x as usize, y as usize) {
            log::debug!("point board click: cell ({bx}, {by})");
            if let Some(machine) = &mut self.machine {
                machine.point_board(bx, by);
            }
        }
    }

    fn release_key(&mut self, code: Option<u8>) {
        if self.pressed_code == code {
            self.pressed_code = None;
        }
        if let Some(machine) = &mut self.machine {
            machine.set_touch(None);
            match code {
                Some(_) if self.model.is_pointread() => machine.set_pointread_pointer(None),
                Some(code) => machine.key_up_code(code),
                None if !machine.is_jz47x0() => machine.key_up(),
                None => {}
            }
        }
    }

    fn save_state(&self) {
        let Some(emu) = self.machine.as_ref().and_then(Machine::emulator) else {
            log::warn!("The {} has no save-state support yet", self.model.name);
            return;
        };
        match fs::write(&self.save_path, emu.save_state().to_bytes()) {
            Ok(()) => log::info!("State saved to {}", self.save_path.display()),
            Err(error) => log::error!("Failed to save state: {error}"),
        }
    }

    fn load_state(&mut self) {
        let Some(emu) = self.machine.as_mut().and_then(Machine::emulator_mut) else {
            log::warn!("The {} has no save-state support yet", self.model.name);
            return;
        };
        if !self.save_path.exists() {
            log::warn!("No save file found at {}", self.save_path.display());
            return;
        }
        let bytes = match fs::read(&self.save_path) {
            Ok(bytes) => bytes,
            Err(error) => {
                log::error!("Failed to read save file: {error}");
                return;
            }
        };
        let state = match SaveState::from_bytes(&bytes) {
            Ok(state) => state,
            Err(error) => {
                log::error!("Failed to parse state: {error}");
                return;
            }
        };
        match emu.load_save_state(&state) {
            Ok(()) => log::info!("State loaded from {}", self.save_path.display()),
            Err(error) => log::error!("Failed to load state: {error}"),
        }
    }

    fn screenshot(&mut self) {
        let path = PathBuf::from("bbkemu-screenshot.png");
        let result = if let Some(machine) = &mut self.machine {
            save_png(
                &path,
                &machine.frame(),
                self.model.panel_shades,
                1,
                orientation_of(machine),
            )
        } else if let Some(skin) = &self.skin {
            save_preview(&path, skin, self.pressed_code)
        } else {
            return;
        };
        match result {
            Ok(()) => log::info!("Screenshot saved to {}", path.display()),
            Err(error) => log::error!("Failed to save screenshot: {error}"),
        }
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
                let panel = panel_geometry(self.model);
                (
                    panel.width as u32 * self.scale,
                    panel.width as u32,
                    panel.height as u32,
                )
            }
        };
        let window_height = match &self.skin {
            Some(skin) => skin.height() as u32,
            None => panel_geometry(self.model).height as u32 * self.scale,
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
        if self.machine.is_some() && self.audio.is_none() {
            match audio::AudioOutput::start(self.model.id == "T900") {
                Ok(output) => self.audio = Some(output),
                Err(error) => log::warn!("Audio output unavailable: {error}"),
            }
        }
        window.request_redraw();
        self.window = Some(window);
        self.context = Some(context);
        self.surface = Some(surface);
        self.next_frame = Instant::now();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let previous_key = self.pressed_code;
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.draw() {
                    log::error!("Failed to render frame: {error}");
                    event_loop.exit();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                // Convert from window pixels to skin coordinates on press.
                if self.skin.is_some() || self.model.has_touch() {
                    self.cursor_position = Some((position.x, position.y));
                    if self.dragging_panel {
                        self.press_at(position.x, position.y);
                    }
                }
            }
            WindowEvent::Focused(false) if self.dragging_panel || self.model.is_pointread() => {
                if self.model.is_pointread() {
                    self.pressed_code = None;
                    self.mouse_code = None;
                    if let Some(machine) = &mut self.machine {
                        machine.release_pointread_inputs();
                    }
                }
                self.dragging_panel = false;
                self.release_key(None);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                if self.skin.is_none() && !self.model.has_touch() {
                    return;
                }
                match state {
                    ElementState::Pressed => {
                        if let Some((x, y)) = self.cursor_position {
                            self.press_at(x, y);
                        }
                    }
                    ElementState::Released => {
                        self.dragging_panel = false;
                        let code = self.mouse_code.take();
                        self.release_key(code);
                    }
                }
            }
            WindowEvent::ModifiersChanged(modifiers) if self.model.id == "9288T" => {
                if let Some(machine) = &mut self.machine {
                    machine.set_9288t_shift(modifiers.state().shift_key());
                }
            }
            WindowEvent::Focused(false) if self.model.id == "9288T" => {
                if let Some(machine) = &mut self.machine {
                    machine.set_9288t_shift(false);
                }
                self.mouse_code = None;
                self.release_key(self.pressed_code);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                let a100 = self.model.id == model::MODEL_A100.id;
                // The A100's own legends claim F8, F12 and Escape, so the
                // frontend shortcuts step aside while it is selected.
                if !a100 {
                    if code == KeyCode::F5 && event.state == ElementState::Pressed {
                        self.save_state();
                        return;
                    }
                    if code == KeyCode::F8 && event.state == ElementState::Pressed {
                        self.load_state();
                        return;
                    }
                    if code == KeyCode::F12 && event.state == ElementState::Pressed {
                        self.screenshot();
                        return;
                    }
                    if code == KeyCode::Escape && event.state == ElementState::Pressed {
                        event_loop.exit();
                        return;
                    }
                }
                if let Some(key) = if a100 {
                    map_key_a100(code)
                } else {
                    map_key(code)
                } {
                    // Auto-repeat must not flip the power switch back and forth
                    // while the key is held down.
                    if event.repeat && key == BbkKey::OnOff {
                        return;
                    }
                    if let Some(machine) = self.machine.as_mut().filter(|m| m.is_jz47x0()) {
                        if !event.repeat {
                            let down = event.state == ElementState::Pressed;
                            machine.set_panel_keyboard(key, down);
                            if let Some(code) = machine.key_code(key) {
                                if down {
                                    self.pressed_code = Some(code);
                                } else if self.pressed_code == Some(code) {
                                    self.pressed_code = self.mouse_code;
                                }
                            }
                        }
                        return;
                    }
                    match event.state {
                        ElementState::Pressed => {
                            self.pressed_code = if let Some(machine) = &mut self.machine {
                                machine.key_down(key);
                                machine.key_code(key)
                            } else {
                                Some(key as u8)
                            };
                        }
                        ElementState::Released => self.release_key(self.pressed_code),
                    }
                }
            }
            _ => {}
        }
        if (self.machine.is_none() || self.model.is_pointread())
            && previous_key != self.pressed_code
        {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self
            .skin_resize
            .as_ref()
            .is_some_and(|job| job.is_finished())
        {
            let result = self.skin_resize.take().unwrap().join();
            if let Some(window) = &self.window {
                match result {
                    Ok(Ok(skin)) => {
                        let size = window.inner_size();
                        // A newer resize may have superseded this result.
                        if (skin.width(), skin.height())
                            == (size.width as usize, size.height as usize)
                        {
                            log::debug!(
                                "Updated {} shell at {}x{}",
                                self.model.id,
                                size.width,
                                size.height
                            );
                            self.skin = Some(skin);
                            self.skin_buffer = Vec::new();
                        }
                        window.request_redraw();
                    }
                    Ok(Err(error)) => log::warn!("Failed to resize shell: {error}"),
                    Err(_) => log::warn!("Shell resize worker panicked"),
                }
            }
        }
        let Some(machine) = &mut self.machine else {
            return;
        };
        let now = Instant::now();
        if now >= self.next_frame {
            if self.microphone_enabled && machine.microphone_active() {
                if self.microphone.is_none() {
                    match audio::Microphone::start() {
                        Ok(input) => self.microphone = Some(input),
                        Err(e) => {
                            log::warn!("Cannot start microphone: {e}");
                            self.microphone_enabled = false;
                        }
                    }
                }
                if let Some(input) = &self.microphone {
                    input.drain(machine);
                }
            } else {
                self.microphone = None;
            }
            machine.run_frame();
            let mut block = [0.0f32; AUDIO_FRAMES_PER_VIDEO_FRAME];
            self.audio_buffer.clear();
            if let Some((rate, channels)) = machine.take_audio(&mut self.audio_buffer) {
                if let Some(output) = &self.audio {
                    output.push(&self.audio_buffer, rate, channels);
                }
            } else {
                machine.mix_audio(&mut block);
                if let Some(output) = &self.audio {
                    self.audio_buffer.extend(
                        block
                            .iter()
                            .map(|&sample| (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16),
                    );
                    output.push(&self.audio_buffer, AUDIO_SAMPLE_RATE, 1);
                }
            }
            // A lesson often keeps the same LCD for several audio blocks.
            // Avoid rebuilding and presenting the full shell on those frames.
            let changed = if self.model.is_pointread() && self.skin.is_some() {
                let frame = machine.frame();
                let changed = self
                    .pointread_frame
                    .as_ref()
                    .is_none_or(|old| old.pixels != frame.pixels);
                if changed {
                    self.pointread_frame = Some(frame);
                }
                changed
            } else {
                true
            };
            if changed {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            let period = Duration::from_nanos(16_666_667);
            // Keep the audio clock moving across late redraws. Discard
            // accumulated debt after a long pause or a window drag.
            if self.model.is_pointread()
                && now.duration_since(self.next_frame) < Duration::from_millis(150)
            {
                self.next_frame += period;
            } else {
                self.next_frame = now + period;
            }
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }

    /// The dictionary keeps its memory in the flash chip, so the image has to
    /// go back to disk when the window closes.
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(machine) = &self.machine {
            write_flash_image(machine, self.flash_path.as_deref());
        }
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

/// Host keyboard layout for the A100, following the labels printed on the
/// device: F1..F12 pick the dictionary commands, Ctrl is 中英数, Caps is 输入法,
/// Shift is the A100's Shift key, Escape is 跳出, and the digit keys share the
/// physical keys printed with their digits (`B1`, `N2`, `M3`, ...).
fn map_key_a100(code: KeyCode) -> Option<BbkKey> {
    Some(match code {
        KeyCode::F1 => BbkKey::Help,
        KeyCode::F2 => BbkKey::Ce,
        KeyCode::F3 => BbkKey::OnOff,
        KeyCode::F4 => BbkKey::EcSw,
        KeyCode::F6 => BbkKey::EcSj,
        KeyCode::F7 => BbkKey::HomeMenu,
        KeyCode::F8 => BbkKey::Key1,
        KeyCode::F9 => BbkKey::Insert,
        KeyCode::F10 => BbkKey::Del,
        KeyCode::F11 => BbkKey::Modify,
        KeyCode::F12 => BbkKey::Search,
        KeyCode::Escape | KeyCode::Backspace => BbkKey::Exit,
        KeyCode::ControlLeft | KeyCode::ControlRight => BbkKey::Input,
        KeyCode::CapsLock => BbkKey::Key5,
        KeyCode::ShiftLeft | KeyCode::ShiftRight => BbkKey::Zy,
        KeyCode::Enter => BbkKey::Enter,
        KeyCode::Delete => BbkKey::Del,
        KeyCode::Space => BbkKey::Space,
        KeyCode::PageUp => BbkKey::PgUp,
        KeyCode::PageDown => BbkKey::PgDn,
        KeyCode::ArrowUp => BbkKey::Up,
        KeyCode::ArrowDown => BbkKey::Down,
        KeyCode::ArrowLeft => BbkKey::Left,
        KeyCode::ArrowRight => BbkKey::Right,
        KeyCode::Digit0 => BbkKey::Key9,
        KeyCode::Digit1 => BbkKey::B,
        KeyCode::Digit2 => BbkKey::N,
        KeyCode::Digit3 => BbkKey::M,
        KeyCode::Digit4 => BbkKey::G,
        KeyCode::Digit5 => BbkKey::H,
        KeyCode::Digit6 => BbkKey::J,
        KeyCode::Digit7 => BbkKey::T,
        KeyCode::Digit8 => BbkKey::Y,
        KeyCode::Digit9 => BbkKey::U,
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
    frame: &Frame,
    shades: [u32; 4],
    scale: u32,
    orientation: LcdOrientation,
) -> Result<()> {
    let levels = usize::from(frame.levels()).max(2);
    let (panel_width, panel_height) = (frame.width(), frame.height());
    let (img_width, img_height) = match orientation {
        LcdOrientation::Portrait => (panel_width as u32 * scale, panel_height as u32 * scale),
        LcdOrientation::Landscape => (panel_height as u32 * scale, panel_width as u32 * scale),
    };

    let mut img = image::RgbImage::new(img_width, img_height);
    for y in 0..img_height {
        for x in 0..img_width {
            let (source_x, source_y) = match orientation {
                LcdOrientation::Portrait => ((x / scale) as usize, (y / scale) as usize),
                // Rotated 90 degrees clockwise.
                LcdOrientation::Landscape => (
                    ((img_height - 1 - y) / scale) as usize,
                    (x / scale) as usize,
                ),
            };
            let pixel = if frame.geometry().is_color() {
                let color = bbkemu_ui::rgb565_to_rgb(frame.rgb(source_x, source_y).unwrap_or(0));
                [
                    ((color >> 16) & 0xFF) as u8,
                    ((color >> 8) & 0xFF) as u8,
                    (color & 0xFF) as u8,
                ]
            } else {
                let shade = usize::from(frame.shade(source_x, source_y));
                // Shade 0 is the paper and `levels - 1` the ink; the palette
                // runs from light to dark, so the index is used as-is.
                let color = shades[shade.min(levels - 1).min(shades.len() - 1)];
                [
                    ((color >> 16) & 0xFF) as u8,
                    ((color >> 8) & 0xFF) as u8,
                    (color & 0xFF) as u8,
                ]
            };
            img.put_pixel(x, y, image::Rgb(pixel));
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
    fn the_a100_host_layout_follows_its_printed_legends() {
        assert_eq!(map_key_a100(KeyCode::F1), Some(BbkKey::Help));
        assert_eq!(map_key_a100(KeyCode::F2), Some(BbkKey::Ce));
        assert_eq!(map_key_a100(KeyCode::F3), Some(BbkKey::OnOff));
        assert_eq!(map_key_a100(KeyCode::F4), Some(BbkKey::EcSw));
        assert_eq!(map_key_a100(KeyCode::F6), Some(BbkKey::EcSj));
        assert_eq!(map_key_a100(KeyCode::F7), Some(BbkKey::HomeMenu));
        assert_eq!(map_key_a100(KeyCode::F8), Some(BbkKey::Key1));
        assert_eq!(map_key_a100(KeyCode::F9), Some(BbkKey::Insert));
        assert_eq!(map_key_a100(KeyCode::F10), Some(BbkKey::Del));
        assert_eq!(map_key_a100(KeyCode::F11), Some(BbkKey::Modify));
        assert_eq!(map_key_a100(KeyCode::F12), Some(BbkKey::Search));
        assert_eq!(map_key_a100(KeyCode::Escape), Some(BbkKey::Exit));
        assert_eq!(map_key_a100(KeyCode::ControlLeft), Some(BbkKey::Input));
        assert_eq!(map_key_a100(KeyCode::CapsLock), Some(BbkKey::Key5));
        assert_eq!(map_key_a100(KeyCode::ShiftLeft), Some(BbkKey::Zy));
        assert_eq!(map_key_a100(KeyCode::Enter), Some(BbkKey::Enter));
        assert_eq!(map_key_a100(KeyCode::Digit0), Some(BbkKey::Key9));
        assert_eq!(map_key_a100(KeyCode::KeyQ), Some(BbkKey::Q));
        assert_eq!(map_key_a100(KeyCode::Tab), None);
    }

    #[test]
    fn a100_digit_keys_share_the_printed_letter_keys() {
        for (digit, letter) in [
            (KeyCode::Digit1, KeyCode::KeyB),
            (KeyCode::Digit2, KeyCode::KeyN),
            (KeyCode::Digit3, KeyCode::KeyM),
            (KeyCode::Digit4, KeyCode::KeyG),
            (KeyCode::Digit5, KeyCode::KeyH),
            (KeyCode::Digit6, KeyCode::KeyJ),
            (KeyCode::Digit7, KeyCode::KeyT),
            (KeyCode::Digit8, KeyCode::KeyY),
            (KeyCode::Digit9, KeyCode::KeyU),
        ] {
            assert_eq!(map_key_a100(digit), map_key_a100(letter));
        }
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

    #[test]
    fn a_screenshot_of_the_7980_panel_keeps_all_four_shades() {
        // A deep-to-light ramp across the 240x120 panel: every shade must map
        // to its own palette entry, at 1:1 and without the A-series sizes.
        let geometry = panel_geometry(&model::MODEL_7980);
        let mut pixels = Vec::with_capacity(geometry.pixels());
        for y in 0..geometry.height {
            for x in 0..geometry.width {
                pixels.push(((x + y) % 4) as u8);
            }
        }
        let frame = Frame::new(geometry, pixels);
        let path =
            std::env::temp_dir().join(format!("bbkemu-7980-ramp-{}.png", std::process::id()));
        save_png(
            &path,
            &frame,
            model::MODEL_7980.panel_shades,
            1,
            LcdOrientation::Portrait,
        )
        .expect("panel must render");
        let image = image::open(&path).expect("png must read back").to_rgb8();
        assert_eq!(image.dimensions(), (240, 120));
        for (index, shade) in model::MODEL_7980.panel_shades.iter().enumerate() {
            let color = image::Rgb([
                ((shade >> 16) & 0xFF) as u8,
                ((shade >> 8) & 0xFF) as u8,
                (shade & 0xFF) as u8,
            ]);
            assert!(
                image.pixels().any(|pixel| *pixel == color),
                "shade {index} is missing from the screenshot"
            );
        }
        let _ = std::fs::remove_file(path);
    }
}
