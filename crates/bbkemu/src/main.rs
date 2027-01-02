//! BBKEmu standalone frontend

mod audio;
mod books;

use std::cell::RefCell;
use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use anyhow::Result;
use clap::Parser;

use bbkemu_core::audio::AUDIO_SAMPLE_RATE;
use bbkemu_core::input::BbkKey;
use bbkemu_core::lcd::Frame;
use bbkemu_core::save::SaveState;
use bbkemu_core::{firmware, model, BbkModel, Machine};
use bbkemu_ui::{panel_geometry, DeviceSkin};
use minifb::{InputCallback, Key, MouseButton, MouseMode, ScaleMode, Window, WindowOptions};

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
    /// Preview-only models: 3288, 3289, 3680, 3980, 3988, 4668, 4680, 5988, 6980, 717, 739, 757, 758, 759, 767, 768, 777.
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

    /// Show only the screen at the selected scale: the LCD panel, or the
    /// "当前机型未实际支持" notice for preview-only models
    #[arg(long = "lcd-only", conflicts_with = "shell_only")]
    lcd_only: bool,

    /// Show only the device shell with a blank screen; skips firmware and emulation
    #[arg(long = "shell-only")]
    shell_only: bool,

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

/// What the frontend draws and saves. The three states are mutually exclusive:
/// the default whole-device view, `--lcd-only`, and `--shell-only`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DisplayMode {
    /// Whole device: live LCD on emulated models, the preview notice on
    /// preview-only models.
    Default,
    /// Screen only: the LCD panel, or the preview notice as a screen image.
    LcdOnly,
    /// Whole device with a blank screen; no firmware or emulation runs.
    ShellOnly,
}

impl DisplayMode {
    fn from_cli(cli: &Cli) -> Self {
        if cli.shell_only {
            Self::ShellOnly
        } else if cli.lcd_only {
            Self::LcdOnly
        } else {
            Self::Default
        }
    }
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
    let mode = DisplayMode::from_cli(&cli);
    if cli.game.is_none()
        && mode != DisplayMode::ShellOnly
        && !bbk_model.is_preview_model()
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
    // Shell-only mode never touches firmware or emulation, for any model.
    // Emulation-only options (--save-dir, --cpu-rate, --timer-rate, --cheat)
    // are accepted and ignored.
    if mode == DisplayMode::ShellOnly {
        anyhow::ensure!(
            cli.game.is_none(),
            "--shell-only shows the device shell and cannot load games"
        );
        log::info!(
            "{} shell-only preview (no firmware or emulation)",
            bbk_model.id
        );
        let skin = DeviceSkin::code(bbk_model, cli.scale)?;
        if let Some(path) = headless_path(&cli) {
            save_device_png(path, &skin, DeviceScreen::Blank, None)?;
            log::info!("Shell saved to {}", path.display());
            return Ok(());
        }
        return App::new(&cli, bbk_model, None, Some(skin), PathBuf::new(), None).run();
    }
    if bbk_model.is_preview_model() {
        anyhow::ensure!(
            cli.game.is_none(),
            "{} only supports shell preview and cannot load games",
            bbk_model.id
        );
        if mode == DisplayMode::LcdOnly {
            return show_notice_screen(&cli, bbk_model);
        }
        log::info!("{} preview (no firmware or emulation)", bbk_model.id);
        let skin = DeviceSkin::code(bbk_model, cli.scale)?;
        if let Some(path) = headless_path(&cli) {
            save_device_png(path, &skin, DeviceScreen::Notice, None)?;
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

    if let Some(frames) = cli.frames {
        for _ in 0..frames {
            machine.run_frame();
            let mut block = [0.0f32; AUDIO_FRAMES_PER_VIDEO_FRAME];
            machine.mix_audio(&mut block);
        }
        let frame = machine.frame();
        save_output(&cli.output, bbk_model, mode, &frame, cli.scale)?;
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
        save_output(screenshot_path, bbk_model, mode, &frame, cli.scale)?;
        log::info!("Screenshot saved to {}", screenshot_path.display());
        write_flash_image(&machine, flash_path.as_deref());
        return Ok(());
    }

    machine.sync_pointread_clock();
    if machine.emulator().is_some() {
        log::info!("Save file: {}", save_path.display());
    }

    // Build the code-drawn device skin unless --lcd-only was requested.
    let skin = if mode == DisplayMode::LcdOnly {
        let panel = panel_geometry(bbk_model);
        log::info!(
            "LCD-only mode: showing the {}x{} screen",
            panel.width,
            panel.height
        );
        None
    } else {
        Some(DeviceSkin::code(bbk_model, cli.scale)?)
    };

    App::new(&cli, bbk_model, Some(machine), skin, save_path, flash_path).run()
}

/// Show the "当前机型未实际支持" notice as the screen alone, skipping firmware
/// and emulation. Used by `--lcd-only` for preview-only models.
fn show_notice_screen(cli: &Cli, model: &'static BbkModel) -> Result<()> {
    log::info!("{} screen preview (no firmware or emulation)", model.id);
    if let Some(path) = headless_path(cli) {
        save_notice_png(path, model, cli.scale)?;
        log::info!("Preview screen saved to {}", path.display());
        return Ok(());
    }
    App::new(cli, model, None, None, PathBuf::new(), None).run()
}

/// Output path for a headless preview or shell-only run: `--frames` writes
/// `--output`, otherwise `--screenshot` writes to its own path.
fn headless_path(cli: &Cli) -> Option<&PathBuf> {
    cli.frames.map(|_| &cli.output).or(cli.screenshot.as_ref())
}

/// Screen content composited into a whole-device image.
enum DeviceScreen<'a> {
    /// Blank glass: no LCD and no preview notice.
    Blank,
    /// The "当前机型未实际支持" preview notice.
    Notice,
    /// A live LCD frame.
    Lcd(&'a Frame),
}

/// Save a whole-device PNG for an emulated model, honouring `--lcd-only`.
fn save_output(
    path: &Path,
    model: &'static BbkModel,
    mode: DisplayMode,
    frame: &Frame,
    scale: u32,
) -> Result<()> {
    match mode {
        DisplayMode::LcdOnly => save_screen_png(path, frame, model.panel_shades, scale),
        DisplayMode::Default | DisplayMode::ShellOnly => {
            let skin = DeviceSkin::code(model, scale)?;
            let screen = match mode {
                DisplayMode::ShellOnly => DeviceScreen::Blank,
                _ => DeviceScreen::Lcd(frame),
            };
            save_device_png(path, &skin, screen, None)
        }
    }
}

/// Render a whole-device PNG: the shell with `screen` composited into it.
fn save_device_png(
    path: &Path,
    skin: &DeviceSkin,
    screen: DeviceScreen<'_>,
    pressed: Option<u8>,
) -> Result<()> {
    let mut pixels = Vec::new();
    match screen {
        DeviceScreen::Blank => skin.render_shell(pressed, &mut pixels),
        DeviceScreen::Notice => skin.render_preview(pressed, &mut pixels),
        DeviceScreen::Lcd(frame) => skin.render_into_code(frame, pressed, &mut pixels),
    }
    save_pixels(path, skin.width(), skin.height(), &pixels)
}

/// Convert a panel frame to RGB words in panel pixel space.
fn frame_pixels(frame: &Frame, shades: [u32; 4]) -> Vec<u32> {
    let levels = usize::from(frame.levels()).max(2);
    let color = frame.geometry().is_color();
    let mut pixels = Vec::with_capacity(frame.width() * frame.height());
    for y in 0..frame.height() {
        for x in 0..frame.width() {
            let pixel = if color {
                bbkemu_ui::rgb565_to_rgb(frame.rgb(x, y).unwrap_or(0))
            } else {
                let shade = usize::from(frame.shade(x, y));
                shades[shade.min(levels - 1).min(shades.len() - 1)]
            };
            pixels.push(pixel);
        }
    }
    pixels
}

/// Save the bare LCD frame at `panel pixels × scale`.
fn save_screen_png(path: &Path, frame: &Frame, shades: [u32; 4], scale: u32) -> Result<()> {
    let pixels = frame_pixels(frame, shades);
    save_scaled_png(path, &pixels, frame.width(), frame.height(), scale)
}

/// Save the bare preview notice at `panel pixels × scale`.
fn save_notice_png(path: &Path, model: &BbkModel, scale: u32) -> Result<()> {
    let panel = panel_geometry(model);
    let pixels = bbkemu_ui::notice_screen(model);
    save_scaled_png(path, &pixels, panel.width, panel.height, scale)
}

/// Nearest-neighbour integer upscale of a panel-resolution RGB image.
fn save_scaled_png(
    path: &Path,
    pixels: &[u32],
    width: usize,
    height: usize,
    scale: u32,
) -> Result<()> {
    let scale = scale as usize;
    let (out_width, out_height) = (width * scale, height * scale);
    let mut scaled = vec![0u32; out_width * out_height];
    for y in 0..out_height {
        let source_y = y / scale;
        for x in 0..out_width {
            scaled[y * out_width + x] = pixels[source_y * width + x / scale];
        }
    }
    save_pixels(path, out_width, out_height, &scaled)
}

fn save_pixels(path: &Path, width: usize, height: usize, pixels: &[u32]) -> Result<()> {
    image::save_buffer_with_format(
        path,
        &bbkemu_ui::render_rgb(pixels),
        width as u32,
        height as u32,
        image::ColorType::Rgb8,
        image::ImageFormat::Png,
    )?;
    Ok(())
}

/// Nearest-neighbour scale a panel-resolution image onto the window buffer.
fn blit_scaled(
    source: &[u32],
    source_width: usize,
    source_height: usize,
    dest: &mut [u32],
    width: usize,
    height: usize,
) {
    for y in 0..height {
        let source_row = (y * source_height / height) * source_width;
        let row = y * width;
        for x in 0..width {
            dest[row + x] = source[source_row + x * source_width / width];
        }
    }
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

#[cfg(target_os = "windows")]
mod screen {
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
    }

    pub fn size() -> Option<(usize, usize)> {
        unsafe {
            Some((
                GetSystemMetrics(0).max(1) as usize,
                GetSystemMetrics(1).max(1) as usize,
            ))
        }
    }
}

#[cfg(target_os = "linux")]
mod screen {
    use x11_dl::xlib;

    pub fn size() -> Option<(usize, usize)> {
        let Ok(xlib) = xlib::Xlib::open() else {
            return None;
        };
        unsafe {
            let display = (xlib.XOpenDisplay)(std::ptr::null());
            if display.is_null() {
                return None;
            }
            let screen = (xlib.XDefaultScreen)(display);
            let size = (
                (xlib.XDisplayWidth)(display, screen).max(1) as usize,
                (xlib.XDisplayHeight)(display, screen).max(1) as usize,
            );
            (xlib.XCloseDisplay)(display);
            Some(size)
        }
    }
}

#[cfg(target_os = "macos")]
mod screen {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayPixelsWide(display: u32) -> usize;
        fn CGDisplayPixelsHigh(display: u32) -> usize;
    }

    pub fn size() -> Option<(usize, usize)> {
        unsafe {
            let display = CGMainDisplayID();
            Some((
                CGDisplayPixelsWide(display).max(1),
                CGDisplayPixelsHigh(display).max(1),
            ))
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
mod screen {
    pub fn size() -> Option<(usize, usize)> {
        Some((800, 600))
    }
}

fn update_held_key(held_keys: &mut HashSet<Key>, key: Key, down: bool) -> bool {
    if down {
        !held_keys.insert(key)
    } else {
        held_keys.remove(&key);
        false
    }
}

struct KeyEvents(Rc<RefCell<Vec<(Key, bool)>>>);

impl InputCallback for KeyEvents {
    fn add_char(&mut self, _codepoint: u32) {}

    fn set_key_state(&mut self, key: Key, down: bool) {
        self.0.borrow_mut().push((key, down));
    }
}

/// Re-renders the device shell in the background when the window is resized,
/// so the window shows a shell drawn at its own physical pixel size instead of
/// an upscaled default-resolution bitmap. The previous shell stays visible
/// until the new one is ready.
struct SkinResizer {
    job: Option<std::thread::JoinHandle<Result<DeviceSkin>>>,
}

impl SkinResizer {
    fn new() -> Self {
        Self { job: None }
    }

    /// Poll a finished job, then start one when the shell no longer matches
    /// the window. Returns whether a freshly rendered shell was installed.
    fn update(
        &mut self,
        model: &'static BbkModel,
        width: usize,
        height: usize,
        can_resize: bool,
        skin: &mut DeviceSkin,
    ) -> bool {
        let mut replaced = false;
        if self.job.as_ref().is_some_and(|job| job.is_finished()) {
            let result = self.job.take().unwrap().join();
            match result {
                Ok(Ok(new_skin)) => {
                    if (new_skin.width(), new_skin.height()) == (width, height) {
                        log::debug!("Updated {} shell at {}x{}", model.id, width, height);
                        *skin = new_skin;
                        replaced = true;
                    }
                }
                Ok(Err(error)) => log::warn!("Failed to resize shell: {error}"),
                Err(_) => log::warn!("Shell resize worker panicked"),
            }
        }
        if can_resize
            && width > 0
            && height > 0
            && (skin.width(), skin.height()) != (width, height)
            && self.job.is_none()
        {
            self.job = Some(std::thread::spawn(move || {
                DeviceSkin::at_size(model, width, height)
            }));
        }
        replaced
    }
}

struct App {
    machine: Option<Machine>,
    model: &'static BbkModel,
    skin: Option<DeviceSkin>,
    mode: DisplayMode,
    window_buffer: Vec<u32>,
    skin_buffer: Vec<u32>,
    resizer: SkinResizer,
    pressed_code: Option<u8>,
    mouse_code: Option<u8>,
    dragging_panel: bool,
    scale: u32,
    fullscreen: bool,
    pointread_frame: Option<Frame>,
    /// Panel-resolution preview notice, built lazily for `--lcd-only`.
    notice_screen: Vec<u32>,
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
            mode: DisplayMode::from_cli(cli),
            window_buffer: Vec::new(),
            skin_buffer: Vec::new(),
            resizer: SkinResizer::new(),
            pressed_code: None,
            mouse_code: None,
            dragging_panel: false,
            scale: cli.scale,
            fullscreen: cli.fullscreen,
            pointread_frame: None,
            notice_screen: Vec::new(),
            save_path,
            flash_path,
            audio: None,
            microphone_enabled: cli.microphone,
            microphone: None,
            audio_buffer: Vec::with_capacity(AUDIO_FRAMES_PER_VIDEO_FRAME),
        }
    }

    fn run(mut self) -> Result<()> {
        let (window_width, window_height) = if self.fullscreen {
            screen::size().unwrap_or_else(|| {
                log::warn!("Could not query the desktop size; fullscreen uses 800x600");
                (800, 600)
            })
        } else if let Some(skin) = &self.skin {
            (skin.width(), skin.height())
        } else {
            let panel = panel_geometry(self.model);
            (
                panel.width * self.scale as usize,
                panel.height * self.scale as usize,
            )
        };
        let options = WindowOptions {
            borderless: self.fullscreen,
            resize: !self.fullscreen,
            topmost: self.fullscreen,
            scale_mode: ScaleMode::Stretch,
            ..WindowOptions::default()
        };
        let mut window = match Window::new("BBKEmu", window_width, window_height, options) {
            Ok(window) => window,
            Err(error) => {
                log::error!("Failed to create window: {error}");
                if let Some(machine) = &self.machine {
                    write_flash_image(machine, self.flash_path.as_deref());
                }
                return Ok(());
            }
        };
        if self.fullscreen {
            window.topmost(true);
            window.set_position(0, 0);
        }
        // Pacing stays in this loop so point-reader boards can carry small
        // frame-time debt without minifb's independent rate limiter drifting.
        window.set_target_fps(0);
        let key_events = Rc::new(RefCell::new(Vec::new()));
        window.set_input_callback(Box::new(KeyEvents(Rc::clone(&key_events))));
        if self.machine.is_some() && self.audio.is_none() {
            match audio::AudioOutput::start(self.model.id == "T900") {
                Ok(output) => self.audio = Some(output),
                Err(error) => log::warn!("Audio output unavailable: {error}"),
            }
        }

        let period = Duration::from_nanos(16_666_667);
        let mut next_frame = Instant::now();
        let mut held_keys = HashSet::new();
        let mut was_active = window.is_active();
        let mut left_down = false;
        let mut mouse_armed = true;
        let mut rendered_size = (0, 0);
        let mut rendered_pressed = None;
        let mut buffer_valid = false;
        let mut exit = false;

        while window.is_open() && !exit {
            let now = Instant::now();
            let (raw_width, raw_height) = window.get_size();
            let (width, height) = (raw_width.max(1), raw_height.max(1));
            let active = window.is_active();
            if was_active && !active {
                self.focus_lost(&mut held_keys);
                if left_down {
                    mouse_armed = false;
                }
            }
            was_active = active;

            {
                let mut events = key_events.borrow_mut();
                if active {
                    for (key, down) in events.drain(..) {
                        let repeat = update_held_key(&mut held_keys, key, down);
                        if self.model.id == "9288T" {
                            let shift = held_keys.contains(&Key::LeftShift)
                                || held_keys.contains(&Key::RightShift);
                            if let Some(machine) = &mut self.machine {
                                machine.set_9288t_shift(shift);
                            }
                        }
                        exit = self.key_event(key, down, repeat);
                        if exit {
                            break;
                        }
                    }
                } else {
                    events.clear();
                }
            }
            if exit {
                break;
            }

            let mouse_relevant = self.skin.is_some() || self.model.has_touch();
            let raw_mouse_down = window.get_mouse_down(MouseButton::Left);
            if !raw_mouse_down {
                mouse_armed = true;
            } else if !active {
                mouse_armed = false;
            }
            let mouse_down = active && mouse_relevant && raw_mouse_down && mouse_armed;
            let mouse_position = window
                .get_unscaled_mouse_pos(MouseMode::Clamp)
                .map(|(x, y)| (x as f64, y as f64));
            if mouse_down && !left_down {
                if let Some((x, y)) = mouse_position {
                    self.press_at(x, y, width, height);
                }
                left_down = true;
            } else if !mouse_down && left_down {
                left_down = false;
                self.dragging_panel = false;
                let code = self.mouse_code.take();
                self.release_key(code);
            } else if mouse_down && self.dragging_panel {
                if let Some((x, y)) = mouse_position {
                    self.press_at(x, y, width, height);
                }
            }

            if self.machine.is_none() {
                next_frame = now + period;
            }

            let mut frame_changed = false;
            if let Some(machine) = &mut self.machine {
                if now >= next_frame {
                    if self.microphone_enabled && machine.microphone_active() {
                        if self.microphone.is_none() {
                            match audio::Microphone::start() {
                                Ok(input) => self.microphone = Some(input),
                                Err(error) => {
                                    log::warn!("Cannot start microphone: {error}");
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
                                block.iter().map(|&sample| {
                                    (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16
                                }),
                            );
                            output.push(&self.audio_buffer, AUDIO_SAMPLE_RATE, 1);
                        }
                    }
                    if self.model.is_pointread() && self.skin.is_some() {
                        let frame = machine.frame();
                        frame_changed = self
                            .pointread_frame
                            .as_ref()
                            .is_none_or(|old| old.pixels != frame.pixels);
                        if frame_changed {
                            self.pointread_frame = Some(frame);
                        }
                    } else {
                        frame_changed = true;
                    }
                    if self.model.is_pointread()
                        && now.duration_since(next_frame) < Duration::from_millis(150)
                    {
                        next_frame += period;
                    } else {
                        next_frame = now + period;
                    }
                }
            }

            let mut skin_resized = false;
            if self.skin.is_some() {
                let model = self.model;
                let skin = self.skin.as_mut().expect("checked above");
                skin_resized = self.resizer.update(
                    model,
                    width,
                    height,
                    raw_width != 0 && raw_height != 0,
                    skin,
                );
            }

            let size = (width, height);
            let needs_render = !buffer_valid
                || size != rendered_size
                || self.pressed_code != rendered_pressed
                || frame_changed
                || skin_resized;
            if needs_render {
                self.render(width, height);
                rendered_size = size;
                rendered_pressed = self.pressed_code;
                buffer_valid = true;
            }
            if let Err(error) = window.update_with_buffer(&self.window_buffer, width, height) {
                log::error!("Failed to render frame: {error}");
                break;
            }

            let wait = next_frame.saturating_duration_since(Instant::now());
            if !wait.is_zero() {
                std::thread::sleep(wait);
            }
        }

        if let Some(machine) = &self.machine {
            write_flash_image(machine, self.flash_path.as_deref());
        }
        Ok(())
    }

    fn key_event(&mut self, key: Key, down: bool, repeat: bool) -> bool {
        let a100 = self.model.id == model::MODEL_A100.id;
        if !a100 && down {
            match key {
                Key::F5 => {
                    self.save_state();
                    return false;
                }
                Key::F8 => {
                    self.load_state();
                    return false;
                }
                Key::F12 => {
                    self.screenshot();
                    return false;
                }
                Key::Escape => return true,
                _ => {}
            }
        }
        let mapped_key = if a100 {
            map_key_a100(key)
        } else {
            map_key(key)
        };
        let Some(bbk_key) = mapped_key else {
            return false;
        };
        if repeat && bbk_key == BbkKey::OnOff {
            return false;
        }
        if let Some(machine) = self.machine.as_mut().filter(|machine| machine.is_jz47x0()) {
            if !repeat {
                machine.set_panel_keyboard(bbk_key, down);
                if let Some(code) = machine.key_code(bbk_key) {
                    if down {
                        self.pressed_code = Some(code);
                    } else if self.pressed_code == Some(code) {
                        self.pressed_code = self.mouse_code;
                    }
                }
            }
            return false;
        }
        if down {
            self.pressed_code = if let Some(machine) = &mut self.machine {
                machine.key_down(bbk_key);
                machine.key_code(bbk_key)
            } else {
                Some(bbk_key as u8)
            };
        } else {
            self.release_key(self.pressed_code);
        }
        false
    }

    fn render(&mut self, width: usize, height: usize) {
        self.window_buffer.resize(width * height, 0);
        if let Some(skin) = &self.skin {
            let fresh;
            let frame = if let Some(machine) = &mut self.machine {
                if let Some(frame) = &self.pointread_frame {
                    Some(frame)
                } else {
                    fresh = machine.frame();
                    Some(&fresh)
                }
            } else {
                None
            };
            let skin_width = skin.width();
            let skin_height = skin.height();
            if (width, height) == (skin_width, skin_height) {
                if self.mode == DisplayMode::ShellOnly {
                    skin.render_shell_to_surface(self.pressed_code, &mut self.window_buffer);
                } else {
                    skin.render_to_surface(frame, self.pressed_code, &mut self.window_buffer);
                }
            } else {
                self.skin_buffer.resize(skin_width * skin_height, 0);
                if self.mode == DisplayMode::ShellOnly {
                    skin.render_shell_to_surface(self.pressed_code, &mut self.skin_buffer);
                } else {
                    skin.render_to_surface(frame, self.pressed_code, &mut self.skin_buffer);
                }
                blit_scaled(
                    &self.skin_buffer,
                    skin_width,
                    skin_height,
                    &mut self.window_buffer,
                    width,
                    height,
                );
            }
        } else if let Some(machine) = &mut self.machine {
            let frame = machine.frame();
            let pixels = frame_pixels(&frame, self.model.panel_shades);
            blit_scaled(
                &pixels,
                frame.width(),
                frame.height(),
                &mut self.window_buffer,
                width,
                height,
            );
        } else {
            if self.notice_screen.is_empty() {
                self.notice_screen = bbkemu_ui::notice_screen(self.model);
            }
            let panel = panel_geometry(self.model);
            blit_scaled(
                &self.notice_screen,
                panel.width,
                panel.height,
                &mut self.window_buffer,
                width,
                height,
            );
        }
    }

    /// Translate a window coordinate into a virtual key or touchscreen press.
    fn press_at(&mut self, x: f64, y: f64, width: usize, height: usize) {
        let (x, y) = match &self.skin {
            Some(skin) => (
                x * skin.width() as f64 / width as f64,
                y * skin.height() as f64 / height as f64,
            ),
            None => (x, y),
        };
        if let Some(machine) = self.machine.as_mut().filter(|_| self.model.has_touch()) {
            let point = match &self.skin {
                Some(skin) => skin.panel_point(x as usize, y as usize),
                None => Some((
                    x as usize * self.model.lcd_width as usize / width,
                    y as usize * self.model.lcd_height as usize / height,
                )),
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

    fn focus_lost(&mut self, held_keys: &mut HashSet<Key>) {
        if self.model.is_pointread() {
            if let Some(machine) = &mut self.machine {
                machine.release_pointread_inputs();
            }
        }
        if self.model.id == "9288T" {
            if let Some(machine) = &mut self.machine {
                machine.set_9288t_shift(false);
            }
        }
        if let Some(code) = self.mouse_code.take() {
            self.release_key(Some(code));
        }
        for key in std::mem::take(held_keys) {
            self.key_event(key, false, false);
        }
        self.pressed_code = None;
        self.dragging_panel = false;
        if let Some(machine) = &mut self.machine {
            machine.set_touch(None);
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
                log::error!("Failed to read state: {error}");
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
        let frame = self.machine.as_mut().map(|machine| machine.frame());
        // Rebuild the skin at --scale so F12 always saves the same image as
        // --frames/--screenshot, even after a point-reader window resize.
        let result = match self.mode {
            DisplayMode::LcdOnly => match &frame {
                Some(frame) => save_screen_png(&path, frame, self.model.panel_shades, self.scale),
                None => save_notice_png(&path, self.model, self.scale),
            },
            DisplayMode::ShellOnly => DeviceSkin::code(self.model, self.scale).and_then(|skin| {
                save_device_png(&path, &skin, DeviceScreen::Blank, self.pressed_code)
            }),
            DisplayMode::Default => {
                DeviceSkin::code(self.model, self.scale).and_then(|skin| match &frame {
                    Some(frame) => {
                        save_device_png(&path, &skin, DeviceScreen::Lcd(frame), self.pressed_code)
                    }
                    None => save_device_png(&path, &skin, DeviceScreen::Notice, self.pressed_code),
                })
            }
        };
        match result {
            Ok(()) => log::info!("Screenshot saved to {}", path.display()),
            Err(error) => log::error!("Failed to save screenshot: {error}"),
        }
    }
}

fn map_key(key: Key) -> Option<BbkKey> {
    Some(match key {
        Key::F1 => BbkKey::OnOff,
        Key::Up => BbkKey::Up,
        Key::Down => BbkKey::Down,
        Key::Left => BbkKey::Left,
        Key::Right => BbkKey::Right,
        Key::Enter => BbkKey::Enter,
        Key::Backspace => BbkKey::Exit,
        Key::Delete => BbkKey::Del,
        Key::Space => BbkKey::Space,
        Key::PageUp => BbkKey::PgUp,
        Key::PageDown => BbkKey::PgDn,
        Key::Key0 => BbkKey::Key0,
        Key::Key1 => BbkKey::Key1,
        Key::Key2 => BbkKey::Key2,
        Key::Key3 => BbkKey::Key3,
        Key::Key4 => BbkKey::Key4,
        Key::Key5 => BbkKey::Key5,
        Key::Key6 => BbkKey::Key6,
        Key::Key7 => BbkKey::Key7,
        Key::Key8 => BbkKey::Key8,
        Key::Key9 => BbkKey::Key9,
        Key::Q => BbkKey::Q,
        Key::W => BbkKey::W,
        Key::E => BbkKey::E,
        Key::R => BbkKey::R,
        Key::T => BbkKey::T,
        Key::Y => BbkKey::Y,
        Key::U => BbkKey::U,
        Key::I => BbkKey::I,
        Key::O => BbkKey::O,
        Key::P => BbkKey::P,
        Key::A => BbkKey::A,
        Key::S => BbkKey::S,
        Key::D => BbkKey::D,
        Key::F => BbkKey::F,
        Key::G => BbkKey::G,
        Key::H => BbkKey::H,
        Key::J => BbkKey::J,
        Key::K => BbkKey::K,
        Key::L => BbkKey::L,
        Key::Z => BbkKey::Z,
        Key::X => BbkKey::X,
        Key::C => BbkKey::C,
        Key::V => BbkKey::V,
        Key::B => BbkKey::B,
        Key::N => BbkKey::N,
        Key::M => BbkKey::M,
        _ => return None,
    })
}

/// Host keyboard layout for the A100, following the labels printed on the
/// device: F1..F12 pick the dictionary commands, Ctrl is 中英数, Caps is 输入法,
/// Shift is the A100's Shift key, Escape is 跳出, and the digit keys share the
/// physical keys printed with their digits (`B1`, `N2`, `M3`, ...).
fn map_key_a100(key: Key) -> Option<BbkKey> {
    Some(match key {
        Key::F1 => BbkKey::Help,
        Key::F2 => BbkKey::Ce,
        Key::F3 => BbkKey::OnOff,
        Key::F4 => BbkKey::EcSw,
        Key::F6 => BbkKey::EcSj,
        Key::F7 => BbkKey::HomeMenu,
        Key::F8 => BbkKey::Key1,
        Key::F9 => BbkKey::Insert,
        Key::F10 => BbkKey::Del,
        Key::F11 => BbkKey::Modify,
        Key::F12 => BbkKey::Search,
        Key::Escape | Key::Backspace => BbkKey::Exit,
        Key::LeftCtrl | Key::RightCtrl => BbkKey::Input,
        Key::CapsLock => BbkKey::Key5,
        Key::LeftShift | Key::RightShift => BbkKey::Zy,
        Key::Enter => BbkKey::Enter,
        Key::Delete => BbkKey::Del,
        Key::Space => BbkKey::Space,
        Key::PageUp => BbkKey::PgUp,
        Key::PageDown => BbkKey::PgDn,
        Key::Up => BbkKey::Up,
        Key::Down => BbkKey::Down,
        Key::Left => BbkKey::Left,
        Key::Right => BbkKey::Right,
        Key::Key0 => BbkKey::Key9,
        Key::Key1 => BbkKey::B,
        Key::Key2 => BbkKey::N,
        Key::Key3 => BbkKey::M,
        Key::Key4 => BbkKey::G,
        Key::Key5 => BbkKey::H,
        Key::Key6 => BbkKey::J,
        Key::Key7 => BbkKey::T,
        Key::Key8 => BbkKey::Y,
        Key::Key9 => BbkKey::U,
        Key::Q => BbkKey::Q,
        Key::W => BbkKey::W,
        Key::E => BbkKey::E,
        Key::R => BbkKey::R,
        Key::T => BbkKey::T,
        Key::Y => BbkKey::Y,
        Key::U => BbkKey::U,
        Key::I => BbkKey::I,
        Key::O => BbkKey::O,
        Key::P => BbkKey::P,
        Key::A => BbkKey::A,
        Key::S => BbkKey::S,
        Key::D => BbkKey::D,
        Key::F => BbkKey::F,
        Key::G => BbkKey::G,
        Key::H => BbkKey::H,
        Key::J => BbkKey::J,
        Key::K => BbkKey::K,
        Key::L => BbkKey::L,
        Key::Z => BbkKey::Z,
        Key::X => BbkKey::X,
        Key::C => BbkKey::C,
        Key::V => BbkKey::V,
        Key::B => BbkKey::B,
        Key::N => BbkKey::N,
        Key::M => BbkKey::M,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Resizing the standalone window must redraw the shell at the window
    /// size instead of upscaling the default-resolution bitmap, for every
    /// model — not only the photo-backed point readers.
    #[test]
    fn skin_resizer_rerenders_at_the_window_size_for_every_model() {
        use std::time::{Duration, Instant};

        for model in [
            &bbkemu_core::model::MODEL_4980,
            &bbkemu_core::model::MODEL_9288,
            &bbkemu_core::model::MODEL_9588,
        ] {
            let target = (1280, 800);
            let mut skin = DeviceSkin::code(model, 4).unwrap();
            let mut resizer = SkinResizer::new();
            resizer.update(model, target.0, target.1, true, &mut skin);
            let deadline = Instant::now() + Duration::from_secs(30);
            while (skin.width(), skin.height()) != target {
                assert!(Instant::now() < deadline, "shell resize did not finish");
                let replaced = resizer.update(model, target.0, target.1, true, &mut skin);
                if replaced {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!((skin.width(), skin.height()), target);
        }
    }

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
        assert!(!logger.matches(&record(log::Level::Info, "minifb")));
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
    fn a100_shift_and_control_sides_map_to_the_same_contacts() {
        assert_eq!(map_key_a100(Key::LeftCtrl), map_key_a100(Key::RightCtrl));
        assert_eq!(map_key_a100(Key::LeftShift), map_key_a100(Key::RightShift));
    }

    #[test]
    fn callback_keeps_repeats_and_short_press_edges() {
        let events = Rc::new(RefCell::new(Vec::new()));
        let mut callback = KeyEvents(Rc::clone(&events));
        callback.set_key_state(Key::F1, true);
        callback.set_key_state(Key::F1, true);
        callback.set_key_state(Key::F1, false);
        assert_eq!(
            std::mem::take(&mut *events.borrow_mut()),
            [(Key::F1, true), (Key::F1, true), (Key::F1, false)]
        );
    }

    #[test]
    fn key_edges_distinguish_repeats_from_release() {
        let mut held = HashSet::new();
        assert!(!update_held_key(&mut held, Key::Enter, true));
        assert!(update_held_key(&mut held, Key::Enter, true));
        assert!(!update_held_key(&mut held, Key::Enter, false));
        assert!(!update_held_key(&mut held, Key::Enter, false));
    }

    #[test]
    fn maps_navigation_and_action_keys() {
        assert_eq!(map_key(Key::Up), Some(BbkKey::Up));
        assert_eq!(map_key(Key::Enter), Some(BbkKey::Enter));
        assert_eq!(map_key(Key::Backspace), Some(BbkKey::Exit));
    }

    #[test]
    fn leaves_unmapped_host_keys_available_to_frontend() {
        assert_eq!(map_key(Key::Tab), None);
        assert_eq!(map_key(Key::Escape), None);
    }

    #[test]
    fn f1_is_the_power_switch() {
        assert_eq!(map_key(Key::F1), Some(BbkKey::OnOff));
    }

    #[test]
    fn the_a100_host_layout_follows_its_printed_legends() {
        assert_eq!(map_key_a100(Key::F1), Some(BbkKey::Help));
        assert_eq!(map_key_a100(Key::F2), Some(BbkKey::Ce));
        assert_eq!(map_key_a100(Key::F3), Some(BbkKey::OnOff));
        assert_eq!(map_key_a100(Key::F4), Some(BbkKey::EcSw));
        assert_eq!(map_key_a100(Key::F6), Some(BbkKey::EcSj));
        assert_eq!(map_key_a100(Key::F7), Some(BbkKey::HomeMenu));
        assert_eq!(map_key_a100(Key::F8), Some(BbkKey::Key1));
        assert_eq!(map_key_a100(Key::F9), Some(BbkKey::Insert));
        assert_eq!(map_key_a100(Key::F10), Some(BbkKey::Del));
        assert_eq!(map_key_a100(Key::F11), Some(BbkKey::Modify));
        assert_eq!(map_key_a100(Key::F12), Some(BbkKey::Search));
        assert_eq!(map_key_a100(Key::Escape), Some(BbkKey::Exit));
        assert_eq!(map_key_a100(Key::LeftCtrl), Some(BbkKey::Input));
        assert_eq!(map_key_a100(Key::RightCtrl), Some(BbkKey::Input));
        assert_eq!(map_key_a100(Key::CapsLock), Some(BbkKey::Key5));
        assert_eq!(map_key_a100(Key::LeftShift), Some(BbkKey::Zy));
        assert_eq!(map_key_a100(Key::RightShift), Some(BbkKey::Zy));
        assert_eq!(map_key_a100(Key::Enter), Some(BbkKey::Enter));
        assert_eq!(map_key_a100(Key::Key0), Some(BbkKey::Key9));
        assert_eq!(map_key_a100(Key::Q), Some(BbkKey::Q));
        assert_eq!(map_key_a100(Key::Tab), None);
    }

    #[test]
    fn a100_digit_keys_share_the_printed_letter_keys() {
        for (digit, letter) in [
            (Key::Key1, Key::B),
            (Key::Key2, Key::N),
            (Key::Key3, Key::M),
            (Key::Key4, Key::G),
            (Key::Key5, Key::H),
            (Key::Key6, Key::J),
            (Key::Key7, Key::T),
            (Key::Key8, Key::Y),
            (Key::Key9, Key::U),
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
    fn shell_only_flag_is_off_by_default_and_can_be_requested() {
        let cli = Cli::try_parse_from(["bbk-emu"]).expect("default CLI must parse");
        assert!(!cli.shell_only);
        let cli =
            Cli::try_parse_from(["bbk-emu", "--shell-only"]).expect("shell-only CLI must parse");
        assert!(cli.shell_only);
    }

    #[test]
    fn lcd_only_and_shell_only_are_mutually_exclusive() {
        assert!(Cli::try_parse_from(["bbk-emu", "--lcd-only", "--shell-only"]).is_err());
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
        save_screen_png(&path, &frame, model::MODEL_7980.panel_shades, 1)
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
