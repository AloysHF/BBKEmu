//! BBKEmu libretro core

#[cfg(feature = "libnx")]
mod newlib;
// Used by newlib.rs, and tested on the host
mod microphone;
#[cfg_attr(not(feature = "libnx"), allow(dead_code))]
mod switch_dirent;
#[cfg(all(
    feature = "libnx",
    not(all(target_arch = "aarch64", target_os = "linux"))
))]
compile_error!("the libnx feature is only for the Switch build (aarch64-unknown-linux-gnu, see .gitlab-ci.yml)");

use std::ffi::CStr;
use std::os::raw::{c_char, c_void};
use std::panic;
use std::path::{Path, PathBuf};

use bbkemu_core::audio::PcmResampler;
use bbkemu_core::input::BbkKey;
use bbkemu_core::lcd::{Frame, LcdOrientation};
use bbkemu_core::{bbk7980, firmware, model, BbkModel, Emulator, Machine};

#[cfg(not(target_os = "emscripten"))]
mod presentation;
#[cfg(not(target_os = "emscripten"))]
use bbkemu_ui::MAX_DEVICE_SIZE;

// libretro constants
const RETRO_API_VERSION: u32 = 1;
const RETRO_REGION_NTSC: u32 = 0;
const RETRO_ENVIRONMENT_SET_MESSAGE: u32 = 6;
#[cfg(not(target_os = "emscripten"))]
const RETRO_ENVIRONMENT_GET_SYSTEM_DIRECTORY: u32 = 9;
const RETRO_ENVIRONMENT_SET_PIXEL_FORMAT: u32 = 10;
const RETRO_ENVIRONMENT_SET_INPUT_DESCRIPTORS: u32 = 11;
const RETRO_ENVIRONMENT_SET_KEYBOARD_CALLBACK: u32 = 12;
const RETRO_ENVIRONMENT_GET_VARIABLE: u32 = 15;
const RETRO_ENVIRONMENT_SET_VARIABLES: u32 = 16;
const RETRO_ENVIRONMENT_GET_VARIABLE_UPDATE: u32 = 17;
const RETRO_ENVIRONMENT_SET_SUPPORT_NO_GAME: u32 = 18;
#[cfg(not(target_os = "emscripten"))]
const RETRO_ENVIRONMENT_GET_LOG_INTERFACE: u32 = 27;
const RETRO_ENVIRONMENT_GET_SAVE_DIRECTORY: u32 = 31;
#[cfg(not(target_os = "emscripten"))]
const RETRO_ENVIRONMENT_SET_GEOMETRY: u32 = 37;

// libretro log levels
const RETRO_LOG_INFO: u32 = 1;
const RETRO_LOG_WARN: u32 = 2;
const RETRO_LOG_ERROR: u32 = 3;

// libretro pixel formats
const RETRO_PIXEL_FORMAT_RGB565: u32 = 2;

/// Sample rate reported in the AV info and used by the emulated sound chip.
const AUDIO_SAMPLE_RATE: usize = 44100;
/// The emulator runs at 60 fps, so one video frame carries 735 stereo frames.
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = AUDIO_SAMPLE_RATE / 60;

// libretro memory constants
const RETRO_MEMORY_SAVE_RAM: u32 = 0;
const RETRO_MEMORY_SYSTEM_RAM: u32 = 2;

// RetroArch keyboard constants
const RETROK_RETURN: u32 = 13;
const RETROK_ESCAPE: u32 = 27;
const RETROK_SPACE: u32 = 32;
const RETROK_UP: u32 = 273;
const RETROK_DOWN: u32 = 274;
const RETROK_RIGHT: u32 = 275;
const RETROK_LEFT: u32 = 276;
const RETROK_A: u32 = 97;
const RETROK_Z: u32 = 122;
const RETROK_0: u32 = 48;
const RETROK_1: u32 = 49;
const RETROK_2: u32 = 50;
const RETROK_3: u32 = 51;
const RETROK_4: u32 = 52;
const RETROK_5: u32 = 53;
const RETROK_6: u32 = 54;
const RETROK_7: u32 = 55;
const RETROK_8: u32 = 56;
const RETROK_9: u32 = 57;
const RETROK_BACKSPACE: u32 = 8;
const RETROK_DELETE: u32 = 127;
const RETROK_PAGEUP: u32 = 280;
const RETROK_PAGEDOWN: u32 = 281;
/// SDL 1.2 `SDLK_F1`, i.e. the RetroArch `RETROK_F1` value.
const RETROK_F1: u32 = 282;
const RETROK_F2: u32 = 283;
const RETROK_F3: u32 = 284;
const RETROK_F4: u32 = 285;
const RETROK_F6: u32 = 287;
const RETROK_F7: u32 = 288;
const RETROK_F8: u32 = 289;
const RETROK_F9: u32 = 290;
const RETROK_F10: u32 = 291;
const RETROK_F11: u32 = 292;
const RETROK_F12: u32 = 293;
const RETROK_CAPSLOCK: u32 = 301;
const RETROK_RSHIFT: u32 = 303;
const RETROK_LSHIFT: u32 = 304;
const RETROK_RCTRL: u32 = 305;
const RETROK_LCTRL: u32 = 306;

// libretro input constants
const RETRO_DEVICE_JOYPAD: u32 = 1;
const RETRO_DEVICE_ID_JOYPAD_UP: u32 = 4;
const RETRO_DEVICE_ID_JOYPAD_DOWN: u32 = 5;
const RETRO_DEVICE_ID_JOYPAD_LEFT: u32 = 6;
const RETRO_DEVICE_ID_JOYPAD_RIGHT: u32 = 7;
const RETRO_DEVICE_ID_JOYPAD_A: u32 = 8;
const RETRO_DEVICE_ID_JOYPAD_B: u32 = 0;
const RETRO_DEVICE_ID_JOYPAD_X: u32 = 9;
const RETRO_DEVICE_ID_JOYPAD_Y: u32 = 1;
const RETRO_DEVICE_ID_JOYPAD_L: u32 = 10;
const RETRO_DEVICE_ID_JOYPAD_R: u32 = 11;
const RETRO_DEVICE_ID_JOYPAD_SELECT: u32 = 2;
const RETRO_DEVICE_ID_JOYPAD_START: u32 = 3;

// Type aliases for libretro callbacks
type RetroEnvironmentT = Option<unsafe extern "C" fn(cmd: u32, data: *mut c_void) -> bool>;
type RetroVideoRefreshT =
    Option<unsafe extern "C" fn(data: *const c_void, width: u32, height: u32, pitch: usize)>;
type RetroAudioSampleT = Option<unsafe extern "C" fn(left: i16, right: i16)>;
type RetroAudioSampleBatchT =
    Option<unsafe extern "C" fn(data: *const i16, frames: usize) -> usize>;

unsafe fn send_audio(stereo: &[i16], batch: RetroAudioSampleBatchT, single: RetroAudioSampleT) {
    let (frames, _) = stereo.as_chunks::<2>();
    if let Some(send) = batch {
        send(stereo.as_ptr(), frames.len());
    } else if let Some(send) = single {
        for &[left, right] in frames {
            send(left, right);
        }
    }
}

#[test]
fn single_sample_frontends_receive_stereo_pairs() {
    use std::sync::Mutex;
    static RECEIVED: Mutex<Vec<(i16, i16)>> = Mutex::new(Vec::new());
    unsafe extern "C" fn collect(left: i16, right: i16) {
        RECEIVED.lock().unwrap().push((left, right));
    }
    unsafe extern "C" fn batch(_: *const i16, count: usize) -> usize {
        count
    }
    unsafe {
        send_audio(&[1, -2, 3, -4], None, Some(collect));
        send_audio(&[5, 6], Some(batch), Some(collect));
    }
    assert_eq!(*RECEIVED.lock().unwrap(), [(1, -2), (3, -4)]);
}

type RetroInputPollT = Option<unsafe extern "C" fn()>;
type RetroInputStateT =
    Option<unsafe extern "C" fn(port: u32, device: u32, index: u32, id: u32) -> i16>;
type RetroKeyboardCallbackT =
    Option<unsafe extern "C" fn(down: bool, keycode: u32, character: u32, key_modifiers: u16)>;
/// Frontend logging callback.
///
/// libretro declares it C-variadic, but over wasm the callee signature carries
/// a hidden varargs pointer, so calling it from Rust traps with "function
/// signature mismatch". Native builds call it with the message as the format
/// string and no arguments; Emscripten builds log to stderr instead.
#[cfg(not(target_os = "emscripten"))]
type RetroLogPrintfT = Option<unsafe extern "C" fn(level: u32, fmt: *const c_char)>;

// libretro structs
#[repr(C)]
pub struct RetroSystemInfo {
    library_name: *const c_char,
    library_version: *const c_char,
    valid_extensions: *const c_char,
    need_fullpath: bool,
    block_extract: bool,
}

#[repr(C)]
pub struct RetroGameGeometry {
    base_width: u32,
    base_height: u32,
    max_width: u32,
    max_height: u32,
    aspect_ratio: f32,
}

#[repr(C)]
pub struct RetroSystemTiming {
    fps: f64,
    sample_rate: f64,
}

#[repr(C)]
pub struct RetroSystemAvInfo {
    geometry: RetroGameGeometry,
    timing: RetroSystemTiming,
}

#[repr(C)]
pub struct RetroGameInfo {
    path: *const c_char,
    data: *const c_void,
    size: usize,
    meta: *const c_char,
}

/// Global machine instance: an A-series emulator or a 7980 board.
static mut EMULATOR: Option<Machine> = None;

/// Framebuffer for rendering (RGB565 format). Native builds allocate enough
/// for the full device shell; wasm stays LCD-only, which only has to hold the
/// largest panel.
#[cfg(not(target_os = "emscripten"))]
const MAX_FRAME_PIXELS: usize = MAX_DEVICE_SIZE.0 * MAX_DEVICE_SIZE.1;
#[cfg(target_os = "emscripten")]
const MAX_FRAME_PIXELS: usize = 240 * 320;
static mut FRAMEBUFFER: [u16; MAX_FRAME_PIXELS] = [0; MAX_FRAME_PIXELS];

/// Display presentation (device shell / LCD) for native builds.
#[cfg(not(target_os = "emscripten"))]
static mut PRESENTATION: Option<presentation::Presentation> = None;

/// Environment callback for querying system directory
static mut ENVIRONMENT_CB: RetroEnvironmentT = None;

/// Video callback for sending frames to frontend
static mut VIDEO_CB: RetroVideoRefreshT = None;

/// Audio callback for sending samples to frontend
static mut AUDIO_CB: RetroAudioSampleT = None;

/// Audio batch callback for sending sample buffers to frontend
static mut AUDIO_BATCH_CB: RetroAudioSampleBatchT = None;

/// Frontend logging callback, queried from the frontend's environment
#[cfg(not(target_os = "emscripten"))]
static mut LOG_CB: RetroLogPrintfT = None;

/// Input poll callback
static mut INPUT_POLL_CB: RetroInputPollT = None;

/// Input state callback
static mut INPUT_STATE_CB: RetroInputStateT = None;

/// Keyboard callback
#[allow(dead_code)]
static mut KEYBOARD_CB: RetroKeyboardCallbackT = None;

/// Battery save file chosen for the currently loaded game, if any.
static mut BATTERY_SAVE_PATH: Option<PathBuf> = None;

/// Full flash image kept for an A-series dictionary session booted without a
/// game card, if any.
static mut FLASH_IMAGE_PATH: Option<PathBuf> = None;

/// Size of the battery-backed flash sector.
///
/// Save data lives in the last 32 KiB of flash; the bus rotates that sector to
/// the front of the backing store, so it is the first `0x8000` bytes here.
const BATTERY_SAVE_LEN: usize = 0x8000;

/// Keyboard callback struct for RetroArch
#[repr(C)]
struct RetroKeyboardCallback {
    callback: RetroKeyboardCallbackT,
}

/// On-screen message shown by the frontend (RETRO_ENVIRONMENT_SET_MESSAGE).
#[repr(C)]
struct RetroMessage {
    msg: *const c_char,
    /// Duration in frames.
    frames: u32,
}

/// Frontend logging callback (RETRO_ENVIRONMENT_GET_LOG_INTERFACE).
#[cfg(not(target_os = "emscripten"))]
#[repr(C)]
struct RetroLogCallback {
    log: RetroLogPrintfT,
}

/// Core option definition for RetroArch
#[repr(C)]
struct RetroVariable {
    key: *const c_char,
    value: *const c_char,
}

// SAFETY: every pointer in a `RetroVariable` refers to a static C string and
// is never mutated; the table is shared read-only with the frontend.
unsafe impl Sync for RetroVariable {}

const MODEL_OPTION: &CStr =
    c"BBK Model; 4980|4988|5980|6988|7980|9588|9388|9188|9288|9288S|9288T|9688|A100|T800|T900";

/// Core options in the libretro `Label; choice1|choice2` format.
///
/// The strings must outlive the core: RetroArch keeps the `retro_variable`
/// pointers it is handed in `retro_set_environment` and reads them again when
/// it resolves `GET_VARIABLE` during `retro_load_game`, so a table built from
/// temporary strings would leave it looking up freed memory.
static CORE_OPTION_VARIABLES: &[RetroVariable] = &[
    RetroVariable {
        key: c"bbkemu_model".as_ptr(),
        value: MODEL_OPTION.as_ptr(),
    },
    #[cfg(not(target_os = "emscripten"))]
    RetroVariable {
        key: c"bbkemu_device_shell".as_ptr(),
        value: c"Device Shell (Full Keyboard); enabled|disabled".as_ptr(),
    },
    RetroVariable {
        key: c"bbkemu_microphone".as_ptr(),
        value: c"Point-reading Microphone; disabled|enabled".as_ptr(),
    },
    RetroVariable {
        key: c"bbkemu_lcd_color".as_ptr(),
        value: c"LCD Color Theme; grey|green|blue|yellow|random".as_ptr(),
    },
    RetroVariable {
        key: c"bbkemu_swap_lcd".as_ptr(),
        value: c"Swap LCD Width/Height (Restart); portrait|landscape".as_ptr(),
    },
    RetroVariable {
        key: c"bbkemu_cpu_rate".as_ptr(),
        value: c"CPU Clock Rate; 1.00|0.25|0.50|0.75|1.50|2.00|3.00|4.00|8.00".as_ptr(),
    },
    RetroVariable {
        key: c"bbkemu_timer_rate".as_ptr(),
        value: c"Timer Clock Rate; 1.00|0.25|0.50|0.75|1.50|2.00|3.00|4.00|8.00".as_ptr(),
    },
    RetroVariable {
        key: c"bbkemu_key_repeat_interval".as_ptr(),
        value: c"Key Repeat Interval (ms); 0|50|100|150|200|250|300|400|500".as_ptr(),
    },
    RetroVariable {
        key: std::ptr::null(),
        value: std::ptr::null(),
    },
];

/// Get the system directory from RetroArch
#[cfg(not(target_os = "emscripten"))]
fn get_system_directory() -> Option<PathBuf> {
    unsafe {
        let cb = ENVIRONMENT_CB?;
        let mut dir: *const c_char = std::ptr::null();
        if cb(
            RETRO_ENVIRONMENT_GET_SYSTEM_DIRECTORY,
            &mut dir as *mut _ as *mut c_void,
        ) && !dir.is_null()
        {
            let cstr = CStr::from_ptr(dir);
            return Some(PathBuf::from(cstr.to_str().ok()?));
        }
        None
    }
}

/// Mirror a message to the frontend's log and the `log` crate.
fn log_message(level: u32, message: &str) {
    match level {
        RETRO_LOG_ERROR => log::error!("{message}"),
        RETRO_LOG_WARN => log::warn!("{message}"),
        _ => log::info!("{message}"),
    }

    // EmulatorJS forwards stderr to the browser console.
    #[cfg(target_os = "emscripten")]
    eprintln!("{message}");

    // The message itself is the format string, so percent signs in game names
    // or paths have to be escaped before reaching the frontend's printf.
    #[cfg(not(target_os = "emscripten"))]
    unsafe {
        if let Some(log_cb) = LOG_CB {
            let escaped = message.replace('%', "%%");
            if let Ok(c_message) = std::ffi::CString::new(escaped) {
                log_cb(level, c_message.as_ptr());
            }
        }
    }
}

/// Ask the frontend to show a short on-screen message.
///
/// Frontends without an on-screen message facility (headless test harnesses)
/// simply return false; the message is already mirrored to the log by callers.
fn show_message(message: &str, frames: u32) {
    unsafe {
        let Some(env_cb) = ENVIRONMENT_CB else {
            return;
        };
        let Ok(c_message) = std::ffi::CString::new(message) else {
            return;
        };
        let msg = RetroMessage {
            msg: c_message.as_ptr(),
            frames,
        };
        env_cb(
            RETRO_ENVIRONMENT_SET_MESSAGE,
            &msg as *const _ as *mut c_void,
        );
    }
}

/// The error reported when the frontend supplies no content path.
const MISSING_CONTENT_PATH: &str =
    "The frontend passed no content path; this core loads content from a file path only.";

/// Report a load failure to both the log and the frontend's on-screen message.
fn fail(message: &str) -> bool {
    log_message(RETRO_LOG_ERROR, message);
    show_message(message, 240);
    false
}

/// Run `body`, turning a panic into `fallback`.
///
/// A panic must never unwind across the C ABI: the frontend is a host process
/// (RetroArch, a mobile app) that would be torn down with us. Swallowing the
/// panic keeps the session recoverable and leaves a log entry behind.
fn guard<T>(fallback: T, body: impl FnOnce() -> T) -> T {
    match panic::catch_unwind(panic::AssertUnwindSafe(body)) {
        Ok(value) => value,
        Err(payload) => {
            let detail = payload
                .downcast_ref::<&str>()
                .map(|text| (*text).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown panic".to_owned());
            log_message(
                RETRO_LOG_ERROR,
                &format!("BBKEmu libretro entry point panicked: {detail}"),
            );
            fallback
        }
    }
}

/// Get the save directory from the frontend.
///
/// Saves must never be written next to the content: Android hands the core a
/// disposable cache copy of the user's document, so the save would be lost.
fn get_save_directory() -> Option<PathBuf> {
    unsafe {
        let cb = ENVIRONMENT_CB?;
        let mut dir: *const c_char = std::ptr::null();
        if cb(
            RETRO_ENVIRONMENT_GET_SAVE_DIRECTORY,
            &mut dir as *mut _ as *mut c_void,
        ) && !dir.is_null()
        {
            let cstr = CStr::from_ptr(dir);
            return Some(PathBuf::from(cstr.to_str().ok()?));
        }
        None
    }
}

/// Battery save file for the given content, inside the frontend save directory.
fn battery_save_path(content_path: Option<&Path>) -> Option<PathBuf> {
    let stem = content_path?.file_stem()?.to_str()?;
    Some(get_save_directory()?.join(format!("{stem}.sav")))
}

/// Flash image for a firmware-only dictionary session on the given model.
fn dictionary_flash_path(model: &BbkModel) -> Option<PathBuf> {
    Some(get_save_directory()?.join(format!("bbkemu_{}.flash", model.id)))
}

/// Copy the persisted battery save into the emulated flash save sector.
fn restore_battery_save(emu: &mut Emulator, path: &Path) {
    match std::fs::read(path) {
        Ok(bytes) => {
            let len = bytes.len().min(BATTERY_SAVE_LEN);
            let flash = emu.cpu.memory_mut().flash.as_mut_slice();
            flash[..len].copy_from_slice(&bytes[..len]);
            log::info!(
                "Battery save loaded from {} ({} bytes)",
                path.display(),
                len
            );
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => log::warn!("Failed to read battery save {}: {error}", path.display()),
    }
}

/// Write the full flash chip of a dictionary session back to the save directory.
#[allow(static_mut_refs)]
fn persist_flash_image() {
    if let Some(board) = (unsafe { EMULATOR.as_ref() }).and_then(Machine::s1c33) {
        if let Some(path) = unsafe { FLASH_IMAGE_PATH.as_deref() } {
            if let Err(e) = board.save_blocks(path) {
                log::error!("Cannot save NAND changes: {e}")
            }
        }
        return;
    }
    let Some(path) = (unsafe { FLASH_IMAGE_PATH.clone() }) else {
        return;
    };
    if let Some(flash) = (unsafe { EMULATOR.as_ref() }).and_then(Machine::a100_flash) {
        if let Some(parent) = path.parent() {
            if let Err(error) = std::fs::create_dir_all(parent) {
                log::warn!(
                    "Failed to create save directory {}: {error}",
                    parent.display()
                );
                return;
            }
        }
        match std::fs::write(&path, flash) {
            Ok(()) => log::info!("Flash image written to {}", path.display()),
            Err(error) => log::warn!("Failed to write flash image {}: {error}", path.display()),
        }
        return;
    }
    let Some(emu) = (unsafe { EMULATOR.as_ref() }).and_then(Machine::emulator) else {
        return;
    };
    if let Some(parent) = path.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            log::warn!(
                "Failed to create save directory {}: {error}",
                parent.display()
            );
            return;
        }
    }
    match std::fs::write(&path, emu.flash()) {
        Ok(()) => log::info!("Flash image written to {}", path.display()),
        Err(error) => log::warn!("Failed to write flash image {}: {error}", path.display()),
    }
}

/// Write the emulated flash save sector to the frontend save directory.
#[allow(static_mut_refs)]
fn persist_battery_save() {
    let Some(path) = (unsafe { BATTERY_SAVE_PATH.clone() }) else {
        return;
    };
    // Only the A-series keeps its memory in a battery-backed flash sector; the
    // 7980's state lives in the NAND image, which is the content file itself.
    let Some(emu) = (unsafe { EMULATOR.as_ref() }).and_then(Machine::emulator) else {
        return;
    };
    if let Some(parent) = path.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            log::warn!(
                "Failed to create save directory {}: {error}",
                parent.display()
            );
            return;
        }
    }
    match std::fs::write(&path, &emu.cpu.memory().flash[..BATTERY_SAVE_LEN]) {
        Ok(()) => log::info!("Battery save written to {}", path.display()),
        Err(error) => log::warn!("Failed to write battery save {}: {error}", path.display()),
    }
}

/// Directory that holds firmware, as seen by the core.
///
/// EmulatorJS extracts `EJS_biosUrl` archives into the virtual filesystem
/// root and does not report a system directory, so `/` is the root there.
fn firmware_root() -> Option<PathBuf> {
    #[cfg(target_os = "emscripten")]
    {
        Some(PathBuf::from("/"))
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        get_system_directory()
    }
}

/// Load the firmware ROMs for the selected A-series model.
fn load_firmware(emu: &mut Emulator, model: &BbkModel) -> Result<(), String> {
    let root = firmware_root().ok_or_else(|| {
        format!(
            "the frontend did not report a system directory\n\
             Copy the model firmware into <system>/bbkemu/{}.",
            model.id
        )
    })?;
    let firmware = firmware::load(&root, model)?;
    emu.load_firmware(firmware);
    Ok(())
}

/// Load the 7980 firmware: the NOR image from the system directory, plus the
/// NAND image taken from the content file when one was supplied.
fn load_firmware_7980() -> Result<bbkemu_core::firmware::Firmware7980, String> {
    let root = firmware_root().ok_or_else(|| {
        "the frontend did not report a system directory\n\
         Copy nor.bin into <system>/bbkemu/7980."
            .to_owned()
    })?;
    firmware::load_7980(&root)
}

/// Load the 9588 firmware: the raw NAND image from the system directory.
fn load_firmware_9588() -> Result<Vec<u8>, String> {
    let root = firmware_root().ok_or_else(|| {
        "the frontend did not report a system directory\n\
         Copy nand.bin into <system>/bbkemu/9588."
            .to_owned()
    })?;
    firmware::load_9588(&root)
}

/// Load the 9388 firmware: the raw NAND image from the system directory.
fn load_firmware_9388() -> Result<Vec<u8>, String> {
    let root = firmware_root().ok_or_else(|| {
        "the frontend did not report a system directory\n\
         Copy nand.bin into <system>/bbkemu/9388."
            .to_owned()
    })?;
    firmware::load_9388(&root)
}

/// Model selected by the frontend, defaulting to the A4980.
unsafe fn selected_model() -> &'static BbkModel {
    get_variable_value(ENVIRONMENT_CB, "bbkemu_model")
        .and_then(|value| model::from_id(&value))
        .unwrap_or(&model::MODEL_4980)
}

/// Model named by the only `bbkemu/<model>/` folder below `root`.
///
/// EmulatorJS exposes no core-option UI, so the firmware archive layout
/// selects the model there. Several model folders are rejected instead of
/// guessed.
#[cfg(any(target_os = "emscripten", test))]
fn model_in_root(root: &Path) -> Result<Option<&'static BbkModel>, String> {
    let Some(core_dir) =
        firmware::exact_child(root, firmware::CORE_DIR).filter(|path| path.is_dir())
    else {
        return Ok(None);
    };

    let mut models: Vec<&'static BbkModel> = Vec::new();
    let entries = std::fs::read_dir(&core_dir)
        .map_err(|error| format!("cannot read {}: {error}", core_dir.display()))?;
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("cannot read {}: {error}", core_dir.display()))?;
        if !entry.path().is_dir() {
            continue;
        }
        if let Some(model) = entry.file_name().to_str().and_then(model::from_id) {
            models.push(model);
        }
    }
    models.sort_by_key(|model| model.id);
    models.dedup_by_key(|model| model.id);

    match models.as_slice() {
        [] => Ok(None),
        [model] => Ok(Some(*model)),
        _ => Err(format!(
            "multiple model folders in {}/{}: {}; keep only one model per archive",
            root.display(),
            firmware::CORE_DIR,
            models
                .iter()
                .map(|model| model.id)
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Read the bytes of the content being loaded.
///
/// The core advertises `need_fullpath = true`, so the frontend always hands
/// over a real file path. A memory buffer is ignored.
fn read_content(path: Option<&Path>) -> Result<Vec<u8>, String> {
    let Some(path) = path else {
        return Err(MISSING_CONTENT_PATH.to_owned());
    };
    std::fs::read(path).map_err(|error| format!("BBKEmu: cannot read {}.\n{error}", path.display()))
}

/// Helper function to get a core option value
unsafe fn get_variable_value(cb: RetroEnvironmentT, key: &str) -> Option<String> {
    let cb = cb?;
    let c_key = std::ffi::CString::new(key).ok()?;
    let mut var = RetroVariable {
        key: c_key.as_ptr(),
        value: std::ptr::null(),
    };
    if cb(
        RETRO_ENVIRONMENT_GET_VARIABLE,
        &mut var as *mut _ as *mut c_void,
    ) && !var.value.is_null()
    {
        let value = CStr::from_ptr(var.value);
        return value.to_str().ok().map(|s| s.to_string());
    }
    None
}

/// Convert a 0x00RRGGBB skin pixel to RGB565 for the libretro video callback.
fn rgb565(color: u32) -> u16 {
    let r = ((color >> 16) & 0xFF) as u16 >> 3;
    let g = ((color >> 8) & 0xFF) as u16 >> 2;
    let b = (color & 0xFF) as u16 >> 3;
    (r << 11) | (g << 5) | b
}

/// Blit a panel frame into the framebuffer at 1:1, mapping each shade through
/// the model's palette. A direct-colour panel is copied as RGB565. Used when
/// no device shell is drawn (wasm builds and the native fallback before the
/// shell exists).
fn blit_panel(frame: &Frame, shades: [u32; 4], out: &mut [u16]) -> (usize, usize) {
    let (width, height) = (frame.width(), frame.height());
    if frame.geometry().is_color() {
        for y in 0..height {
            for x in 0..width {
                out[y * width + x] = frame.rgb(x, y).unwrap_or(0);
            }
        }
        return (width, height);
    }
    for y in 0..height {
        for x in 0..width {
            let shade = usize::from(frame.shade(x, y)).min(shades.len() - 1);
            out[y * width + x] = rgb565(shades[shade]);
        }
    }
    (width, height)
}

/// Apply core options from RetroArch to the machine.
///
/// Every option drives an A-series setting (LCD orientation, LCD theme, CPU and
/// timer rate, key repeat). The 7980 board has none of those knobs, so the
/// options are ignored there instead of pretending to take effect.
fn apply_core_options(machine: &mut Machine) {
    unsafe {
        MIC_ENABLED = machine.model().is_pointread()
            && get_variable_value(ENVIRONMENT_CB, "bbkemu_microphone").as_deref()
                == Some("enabled");
        if !MIC_ENABLED {
            MICROPHONE = None;
        }
    }
    let Some(emu) = machine.emulator_mut() else {
        return;
    };
    unsafe {
        let Some(cb) = ENVIRONMENT_CB else {
            return;
        };

        // Check for swap_lcd option
        if let Some(value) = get_variable_value(Some(cb), "bbkemu_swap_lcd") {
            if value == "landscape" {
                emu.set_lcd_orientation(LcdOrientation::Landscape);
            } else {
                emu.set_lcd_orientation(LcdOrientation::Portrait);
            }
        }

        // Check for lcd_color option
        if let Some(value) = get_variable_value(Some(cb), "bbkemu_lcd_color") {
            use bbkemu_core::lcd::LcdTheme;
            let theme = match value.as_str() {
                "green" => LcdTheme::GREEN,
                "blue" => LcdTheme::BLUE,
                "yellow" => LcdTheme::YELLOW,
                "random" => LcdTheme::random(),
                _ => LcdTheme::GREY,
            };
            emu.set_lcd_theme(theme);
        }

        // Check for cpu_rate option
        if let Some(value) = get_variable_value(Some(cb), "bbkemu_cpu_rate") {
            if let Ok(rate) = value.parse::<f32>() {
                emu.set_cpu_rate(rate);
            }
        }

        // Check for timer_rate option
        if let Some(value) = get_variable_value(Some(cb), "bbkemu_timer_rate") {
            if let Ok(rate) = value.parse::<f32>() {
                emu.set_timer_rate(rate);
            }
        }

        // Check for key_repeat_interval option
        if let Some(value) = get_variable_value(Some(cb), "bbkemu_key_repeat_interval") {
            if let Ok(interval) = value.parse::<u64>() {
                emu.set_key_repeat_interval(interval);
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn retro_api_version() -> u32 {
    RETRO_API_VERSION
}

#[no_mangle]
pub extern "C" fn retro_init() {
    // Keep a diagnostic for panics that happen outside the guarded entry
    // points; guarded ones are logged with their payload instead.
    panic::set_hook(Box::new(|info| log::error!("BBKEmu panic: {info}")));

    guard((), || unsafe {
        let mut machine = Machine::new_emulator(&model::MODEL_4980);
        apply_core_options(&mut machine);
        EMULATOR = Some(machine);

        #[cfg(not(target_os = "emscripten"))]
        {
            match presentation::Presentation::new(&model::MODEL_4980) {
                Ok(presentation) => PRESENTATION = Some(presentation),
                Err(error) => log::error!("BBKEmu: cannot create device skin: {error}"),
            }
        }
    });
}

#[no_mangle]
pub extern "C" fn retro_deinit() {
    guard((), || {
        persist_battery_save();
        persist_flash_image();
        unsafe {
            MICROPHONE = None;
            EMULATOR = None;
            BATTERY_SAVE_PATH = None;
            FLASH_IMAGE_PATH = None;
            #[cfg(not(target_os = "emscripten"))]
            {
                PRESENTATION = None;
            }
        }
    });
}

#[no_mangle]
pub extern "C" fn retro_set_environment(cb: RetroEnvironmentT) {
    guard((), || unsafe {
        ENVIRONMENT_CB = cb;

        // Set keyboard callback
        let kbd = RetroKeyboardCallback {
            callback: Some(keyboard_callback),
        };
        if let Some(env_cb) = cb {
            // Query the log interface first so later failures reach the
            // frontend's log as well as the on-screen message. Over wasm the
            // callback is unusable (see `RetroLogPrintfT`), so it is native
            // only.
            #[cfg(not(target_os = "emscripten"))]
            {
                let mut log = RetroLogCallback { log: None };
                if env_cb(
                    RETRO_ENVIRONMENT_GET_LOG_INTERFACE,
                    &mut log as *mut _ as *mut c_void,
                ) {
                    LOG_CB = log.log;
                }
            }

            env_cb(
                RETRO_ENVIRONMENT_SET_KEYBOARD_CALLBACK,
                &kbd as *const _ as *mut c_void,
            );

            // Register core options in the libretro `Label; choice1|choice2`
            // format; the array must hold `retro_variable` pairs, not strings.
            env_cb(
                RETRO_ENVIRONMENT_SET_VARIABLES,
                CORE_OPTION_VARIABLES.as_ptr() as *mut c_void,
            );

            // All models can boot their firmware without a `.gam` card, and
            // the A100 has no game-card slot at all. RetroArch decides whether
            // a core can start without content from this call, not from the
            // `supports_no_game` field in the core info file.
            let supports_no_game = true;
            env_cb(
                RETRO_ENVIRONMENT_SET_SUPPORT_NO_GAME,
                &supports_no_game as *const bool as *mut c_void,
            );
        }
    });
}

#[no_mangle]
pub extern "C" fn retro_set_video_refresh(cb: RetroVideoRefreshT) {
    guard((), || unsafe {
        VIDEO_CB = cb;
    });
}

#[no_mangle]
pub extern "C" fn retro_set_audio_sample(cb: RetroAudioSampleT) {
    guard((), || unsafe {
        AUDIO_CB = cb;
    });
}

#[no_mangle]
pub extern "C" fn retro_set_audio_sample_batch(cb: RetroAudioSampleBatchT) {
    guard((), || unsafe {
        AUDIO_BATCH_CB = cb;
    });
}

#[no_mangle]
pub extern "C" fn retro_set_input_poll(cb: RetroInputPollT) {
    guard((), || unsafe {
        INPUT_POLL_CB = cb;
    });
}

#[no_mangle]
pub extern "C" fn retro_set_input_state(cb: RetroInputStateT) {
    guard((), || unsafe {
        INPUT_STATE_CB = cb;
    });
}

/// Map RetroArch keyboard key to BBK key
fn map_keyboard_to_bbk_key(keycode: u32) -> Option<BbkKey> {
    use BbkKey::*;
    const LETTERS: [BbkKey; 26] = [
        A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    ];
    const DIGITS: [BbkKey; 10] = [Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9];
    match keycode {
        RETROK_A..=RETROK_Z => Some(LETTERS[(keycode - RETROK_A) as usize]),
        RETROK_0..=RETROK_9 => Some(DIGITS[(keycode - RETROK_0) as usize]),
        RETROK_RETURN => Some(BbkKey::Enter),
        RETROK_ESCAPE => Some(BbkKey::Exit),
        RETROK_SPACE => Some(BbkKey::Space),
        RETROK_LEFT => Some(BbkKey::Left),
        RETROK_RIGHT => Some(BbkKey::Right),
        RETROK_UP => Some(BbkKey::Up),
        RETROK_DOWN => Some(BbkKey::Down),
        RETROK_BACKSPACE | RETROK_DELETE => Some(BbkKey::Del),
        RETROK_PAGEUP => Some(BbkKey::PgUp),
        RETROK_PAGEDOWN => Some(BbkKey::PgDn),
        RETROK_F1 => Some(BbkKey::OnOff),
        _ => None,
    }
}

/// RetroArch keyboard layout for the A100, following the legends printed on
/// the device (the digit keys share the letter keys printed with digits).
fn map_keyboard_to_a100_key(keycode: u32) -> Option<BbkKey> {
    use BbkKey::*;
    const LETTERS: [BbkKey; 26] = [
        A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    ];
    match keycode {
        RETROK_A..=RETROK_Z => Some(LETTERS[(keycode - RETROK_A) as usize]),
        RETROK_0 => Some(Key9), // 符号 0
        RETROK_1 => Some(B),    // B1
        RETROK_2 => Some(N),    // N2
        RETROK_3 => Some(M),    // M3
        RETROK_4 => Some(G),    // G4
        RETROK_5 => Some(H),    // H5
        RETROK_6 => Some(J),    // J6
        RETROK_7 => Some(T),    // T7
        RETROK_8 => Some(Y),    // Y8
        RETROK_9 => Some(U),    // U9
        RETROK_F1 => Some(Help),
        RETROK_F2 => Some(Ce),
        RETROK_F3 => Some(OnOff),
        RETROK_F4 => Some(EcSw),
        RETROK_F6 => Some(EcSj),
        RETROK_F7 => Some(HomeMenu),
        RETROK_F8 => Some(Key1),
        RETROK_F9 => Some(Insert),
        RETROK_F10 => Some(Del),
        RETROK_F11 => Some(Modify),
        RETROK_F12 => Some(Search),
        RETROK_ESCAPE | RETROK_BACKSPACE => Some(Exit),
        RETROK_RETURN => Some(Enter),
        RETROK_SPACE => Some(Space),
        RETROK_DELETE => Some(Del),
        RETROK_LEFT => Some(Left),
        RETROK_RIGHT => Some(Right),
        RETROK_UP => Some(Up),
        RETROK_DOWN => Some(Down),
        RETROK_PAGEUP => Some(PgUp),
        RETROK_PAGEDOWN => Some(PgDn),
        RETROK_LCTRL | RETROK_RCTRL => Some(Input),
        RETROK_CAPSLOCK => Some(Key5),
        RETROK_LSHIFT | RETROK_RSHIFT => Some(Zy),
        _ => None,
    }
}

#[test]
fn a100_keyboard_lookup_follows_printed_legends() {
    for (code, expected) in [
        (282, BbkKey::Help),
        (283, BbkKey::Ce),
        (284, BbkKey::OnOff),
        (285, BbkKey::EcSw),
        (287, BbkKey::EcSj),
        (288, BbkKey::HomeMenu),
        (289, BbkKey::Key1),
        (290, BbkKey::Insert),
        (291, BbkKey::Del),
        (292, BbkKey::Modify),
        (293, BbkKey::Search),
        (48, BbkKey::Key9),
        (49, BbkKey::B),
        (55, BbkKey::T),
        (27, BbkKey::Exit),
        (8, BbkKey::Exit),
        (306, BbkKey::Input),
        (301, BbkKey::Key5),
        (304, BbkKey::Zy),
    ] {
        assert_eq!(map_keyboard_to_a100_key(code), Some(expected));
    }
    assert_eq!(map_keyboard_to_a100_key(286), None, "F5 is unassigned");
}

#[test]
fn keyboard_lookup_and_navigation() {
    for (code, expected) in [
        (101, BbkKey::E),
        (97, BbkKey::A),
        (99, BbkKey::C),
        (104, BbkKey::H),
        (48, BbkKey::Key0),
        (57, BbkKey::Key9),
        (275, BbkKey::Right),
        (281, BbkKey::PgDn),
    ] {
        assert_eq!(map_keyboard_to_bbk_key(code), Some(expected));
    }
    assert_eq!(map_keyboard_to_bbk_key(0x165), None);
}

/// Keyboard callback function
unsafe extern "C" fn keyboard_callback(
    down: bool,
    keycode: u32,
    _character: u32,
    _key_modifiers: u16,
) {
    if let Some(ref mut machine) = EMULATOR {
        if machine.model().id == "9288T" && matches!(keycode, RETROK_LSHIFT | RETROK_RSHIFT) {
            machine.set_9288t_shift(down);
            return;
        }
        if machine.is_jz47x0() {
            if let Some(key) = map_keyboard_to_bbk_key(keycode) {
                machine.set_panel_keyboard(key, down);
            }
            return;
        }
    }
    // Auto-repeat must not flip the power switch back and forth while the key
    // is held down, so only the first press of a held key is delivered.
    static mut HELD_KEYCODE: u32 = 0;
    if !down {
        HELD_KEYCODE = 0;
        // The release must reach the machine, or a 7980 matrix contact stays
        // latched for the rest of the session.
        if let Some(ref mut machine) = EMULATOR {
            machine.key_up();
        }
        return;
    }
    if keycode == HELD_KEYCODE {
        return;
    }
    HELD_KEYCODE = keycode;

    if let Some(ref mut machine) = EMULATOR {
        let key = if machine.model().id == model::MODEL_A100.id {
            map_keyboard_to_a100_key(keycode)
        } else {
            map_keyboard_to_bbk_key(keycode)
        };
        if let Some(bbk_key) = key {
            machine.key_down(bbk_key);
        }
    }
}

/// # Safety
///
/// `info` must be a valid pointer to a `RetroSystemInfo` struct.
#[no_mangle]
pub unsafe extern "C" fn retro_get_system_info(info: *mut RetroSystemInfo) {
    guard((), || {
        (*info).library_name = c"BBKEmu".as_ptr();
        (*info).library_version =
            concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr() as *const c_char;
        (*info).valid_extensions = c"gam".as_ptr();
        (*info).need_fullpath = true;
        (*info).block_extract = false;
    });
}

/// # Safety
///
/// `info` must be a valid pointer to a `RetroSystemAvInfo` struct.
#[allow(static_mut_refs)]
#[no_mangle]
pub unsafe extern "C" fn retro_get_system_av_info(info: *mut RetroSystemAvInfo) {
    guard((), || {
        #[cfg(not(target_os = "emscripten"))]
        let geometry = PRESENTATION
            .as_ref()
            .map(|presentation| presentation.geometry())
            .unwrap_or_else(presentation::fallback_geometry);
        #[cfg(target_os = "emscripten")]
        let geometry = {
            let (width, height) = match EMULATOR.as_ref() {
                Some(machine) => (
                    machine.model().lcd_width.into(),
                    machine.model().lcd_height.into(),
                ),
                _ => (159, 96),
            };
            RetroGameGeometry {
                base_width: width,
                base_height: height,
                max_width: width,
                max_height: height,
                aspect_ratio: 0.0,
            }
        };
        (*info).geometry = geometry;
        (*info).timing.fps = 60.0;
        (*info).timing.sample_rate = AUDIO_SAMPLE_RATE as f64;
    });
}

/// Input descriptor for RetroArch
#[repr(C)]
struct RetroInputDescriptor {
    port: u32,
    device: u32,
    index: u32,
    id: u32,
    description: *const c_char,
}

/// # Safety
///
/// `info` must be a valid pointer to a `RetroGameInfo` struct whose `path` is
/// either null or a valid NUL-terminated string.
#[allow(static_mut_refs)]
#[no_mangle]
pub unsafe extern "C" fn retro_load_game(info: *const RetroGameInfo) -> bool {
    guard(false, || {
        // Frames are emitted as u16 RGB565 samples; the frontend has to know
        // that before it receives the first frame. Declare it before any
        // content is read so an unsupported format fails without doing I/O.
        let mut pixel_format = RETRO_PIXEL_FORMAT_RGB565;
        let declared = match ENVIRONMENT_CB {
            Some(cb) => cb(
                RETRO_ENVIRONMENT_SET_PIXEL_FORMAT,
                &mut pixel_format as *mut _ as *mut c_void,
            ),
            None => false,
        };
        if !declared {
            return fail("BBKEmu: this frontend does not support RGB565 video.");
        }

        // The model decides what the content file means, so it has to be known
        // before the file is interpreted: a `.gam` card for the A-series, a
        // NAND image (or nothing at all) for the 7980, and nothing at all for
        // the A100, which boots from its own firmware images.
        #[cfg(target_os = "emscripten")]
        let bbk_model = match model_in_root(Path::new("/")) {
            Ok(Some(model)) => model,
            Ok(None) => selected_model(),
            Err(message) => return fail(&format!("BBKEmu: {message}")),
        };
        #[cfg(not(target_os = "emscripten"))]
        let bbk_model = selected_model();
        let is_7980 = bbk_model.id == model::MODEL_7980.id;
        let is_jz47x0 = matches!(bbk_model.id, "9588" | "9388" | "9688" | "T800" | "T900");
        let is_a100 = bbk_model.id == model::MODEL_A100.id;

        let content_path = if info.is_null() || (*info).path.is_null() {
            None
        } else {
            match CStr::from_ptr((*info).path).to_str() {
                Ok(path) => Some(PathBuf::from(path)),
                Err(_) => return fail("BBKEmu: the content path is not valid UTF-8."),
            }
        };

        if (is_a100 || bbk_model.is_pointread()) && content_path.is_some() {
            return fail(&format!(
                "BBKEmu: the {} runs its own firmware and has no game-card slot.\nStart the core without content.",
                bbk_model.id
            ));
        }

        let mut content = match content_path.as_deref() {
            Some(path) => match read_content(Some(path)) {
                Ok(data) => Some(data),
                Err(message) => return fail(&message),
            },
            None => None,
        };

        // Rebuild the board when the frontend selected another model than the
        // one already running. A 7980 or JZ47x0 board is rebuilt on every load
        // because its content *is* its storage image.
        let needs_model = EMULATOR
            .as_ref()
            .is_none_or(|machine| machine.model().id != bbk_model.id);
        if needs_model
            || is_7980
            || is_jz47x0
            || is_a100
            || bbk_model.is_s1c33()
            || bbk_model.id == "9188"
        {
            let machine = if is_a100 {
                let loaded = firmware_root()
                    .ok_or_else(|| {
                        "the frontend did not report a system directory\n\
                         Copy rom.bin, flash.bin and ram.bin into <system>/bbkemu/A100."
                            .to_owned()
                    })
                    .and_then(|dir| firmware::load_a100(&dir));
                match loaded {
                    Ok(mut firmware) => {
                        // The firmware's own flash changes live in the save
                        // directory, leaving the system copy untouched.
                        let flash_path = dictionary_flash_path(bbk_model);
                        if let Some(path) = flash_path.as_deref() {
                            match std::fs::read(path) {
                                Ok(image) if image.len() == firmware.flash.len() => {
                                    firmware.flash = image;
                                    log_message(
                                        RETRO_LOG_INFO,
                                        &format!(
                                            "BBKEmu: A100 flash restored from {}",
                                            path.display()
                                        ),
                                    );
                                }
                                Ok(image) => log_message(
                                    RETRO_LOG_WARN,
                                    &format!(
                                        "BBKEmu: ignoring {}: expected {} bytes, got {}",
                                        path.display(),
                                        firmware.flash.len(),
                                        image.len()
                                    ),
                                ),
                                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                                Err(error) => log_message(
                                    RETRO_LOG_WARN,
                                    &format!("BBKEmu: cannot read {}: {error}", path.display()),
                                ),
                            }
                        }
                        unsafe {
                            FLASH_IMAGE_PATH = flash_path;
                        }
                        Machine::new_a100(firmware.rom, firmware.flash, firmware.ram)
                    }
                    Err(message) => return fail(&format!("BBKEmu: {message}")),
                }
            } else if bbk_model.id == "9688" {
                match firmware_root()
                    .ok_or_else(|| "Missing system directory".to_string())
                    .and_then(|dir| Machine::boot_9688(&dir, content.take()))
                {
                    Ok(board) => board,
                    Err(e) => return fail(&e),
                }
            } else if bbk_model.id == "9188" {
                match firmware_root()
                    .ok_or_else(|| "Missing system directory".to_string())
                    .and_then(|dir| Machine::boot_9188(&dir, content.take()))
                {
                    Ok(board) => board,
                    Err(e) => return fail(&e),
                }
            } else if bbk_model.is_s1c33() {
                let image = match content.take() {
                    Some(image) => image,
                    None => match firmware_root()
                        .ok_or("missing system directory".to_string())
                        .and_then(|dir| firmware::load_s1c33(&dir, bbk_model))
                    {
                        Ok(image) => image,
                        Err(e) => return fail(&e),
                    },
                };
                match Machine::boot_s1c33(bbk_model, image, get_save_directory().as_deref()) {
                    Ok((board, path)) => {
                        FLASH_IMAGE_PATH = path;
                        board
                    }
                    Err(e) => return fail(&e),
                }
            } else if matches!(bbk_model.id, "T800" | "T900") {
                let root = match firmware_root() {
                    Some(dir) => dir,
                    None => return fail("Missing system directory"),
                };
                let save = get_save_directory();
                let booted = if bbk_model.id == "T800" {
                    Machine::boot_t800(&root, save.as_deref())
                } else {
                    Machine::boot_t900(&root, save.as_deref())
                };
                match booted {
                    Ok(mut board) => {
                        board.sync_pointread_clock();
                        board
                    }
                    Err(e) => return fail(&format!("BBKEmu: {e}")),
                }
            } else if is_jz47x0 {
                // The NAND image is the whole system: a content file is the
                // dump itself, otherwise it is read from the system directory.
                let image = match content.take() {
                    Some(image) => image,
                    None => {
                        let loaded = if bbk_model.id == model::MODEL_9388.id {
                            load_firmware_9388()
                        } else {
                            load_firmware_9588()
                        };
                        match loaded {
                            Ok(image) => image,
                            Err(message) => return fail(&format!("BBKEmu: {message}")),
                        }
                    }
                };
                let booted = if bbk_model.id == model::MODEL_9388.id {
                    Machine::new_9388(image)
                } else {
                    Machine::new_9588(image)
                };
                match booted {
                    Ok(machine) => machine,
                    Err(error) => return fail(&format!("BBKEmu: {error}")),
                }
            } else if is_7980 {
                // Content is the NAND image. Anything else — a `.gam` card,
                // a stray file — would be silently padded or cut into the
                // chip, so it is refused instead.
                if let Some(image) = content.as_deref() {
                    if image.len() != bbk7980::nand::IMAGE_SIZE {
                        return fail(&format!(
                            "BBKEmu: the 7980 takes a {}-byte NAND image, not {} bytes.\n\
                             Start the core without content to boot from a blank chip.",
                            bbk7980::nand::IMAGE_SIZE,
                            image.len()
                        ));
                    }
                }
                let firmware = match load_firmware_7980() {
                    Ok(firmware) => firmware,
                    Err(message) => return fail(&format!("BBKEmu: {message}")),
                };
                Machine::new_7980(&firmware.nor, content.as_deref())
            } else {
                Machine::new_emulator(bbk_model)
            };
            EMULATOR = Some(machine);
        }

        // The shell is drawn per model, so it has to follow the selection made
        // above. Frontends read the geometry after loading, which is why the
        // swap happens here instead of in `retro_init`.
        #[cfg(not(target_os = "emscripten"))]
        if let Some(presentation) = PRESENTATION.as_mut() {
            presentation.sync_model(bbk_model);
        }

        let Some(ref mut machine) = EMULATOR else {
            return fail("BBKEmu: the core was not initialized by the frontend.");
        };
        apply_core_options(machine);

        // Set input descriptors
        let inputs = [
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_B,
                description: c"EXIT".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_Y,
                description: c"HELP".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_SELECT,
                description: c"INSERT".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_START,
                description: c"SEARCH".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_UP,
                description: c"UP".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_DOWN,
                description: c"DOWN".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_LEFT,
                description: c"LEFT".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_RIGHT,
                description: c"RIGHT".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_A,
                description: c"ENTER".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_X,
                description: c"R".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_L,
                description: c"PGUP".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: RETRO_DEVICE_JOYPAD,
                index: 0,
                id: RETRO_DEVICE_ID_JOYPAD_R,
                description: c"PGDN".as_ptr(),
            },
            RetroInputDescriptor {
                port: 0,
                device: 0,
                index: 0,
                id: 0,
                description: std::ptr::null(),
            },
        ];

        if let Some(env_cb) = ENVIRONMENT_CB {
            let buttons = pointread_buttons(bbk_model);
            let mut descriptors = Vec::new();
            let inputs = if buttons.is_empty() {
                &inputs[..]
            } else {
                for &(id, _, label) in buttons {
                    descriptors.push(RetroInputDescriptor {
                        port: 0,
                        device: RETRO_DEVICE_JOYPAD,
                        index: 0,
                        id: id as u32,
                        description: label.as_ptr(),
                    });
                }
                descriptors.push(RetroInputDescriptor {
                    port: 0,
                    device: 0,
                    index: 0,
                    id: 0,
                    description: std::ptr::null(),
                });
                &descriptors[..]
            };
            env_cb(
                RETRO_ENVIRONMENT_SET_INPUT_DESCRIPTORS,
                inputs.as_ptr() as *mut c_void,
            );
        }

        if is_jz47x0 || bbk_model.is_s1c33() || bbk_model.id == "9188" {
            // The joypad's directions, A and B land on the seven keys the
            // JZ47x0 panel carries; the A-series faces have no such pin.
            apply_joypad_remapping_for_model(bbk_model);
            log_message(
                RETRO_LOG_INFO,
                &format!("BBKEmu: {} firmware booted", bbk_model.id),
            );
            return true;
        }

        if is_7980 {
            apply_joypad_remapping_for_model(bbk_model);
            log_message(RETRO_LOG_INFO, "BBKEmu: 7980 firmware booted");
            return true;
        }

        if is_a100 {
            // Every default joypad button names a key the A100 shell carries.
            apply_joypad_remapping_for_model(bbk_model);
            log_message(RETRO_LOG_INFO, "BBKEmu: A100 firmware booted");
            return true;
        }

        // The A-series loads its ROMs, then either the game card or the
        // firmware's own dictionary UI when started without content.
        let Some(emu) = machine.emulator_mut() else {
            return fail("BBKEmu: the machine is not an A-series emulator.");
        };
        if let Err(message) = load_firmware(emu, bbk_model) {
            return fail(&format!("BBKEmu: {message}"));
        }
        apply_joypad_remapping_for_model(emu.model());

        let Some(game_data) = content.as_deref() else {
            let flash_path = dictionary_flash_path(bbk_model);
            let image = match flash_path.as_deref().map(std::fs::read) {
                Some(Ok(image)) => Some(image),
                Some(Err(error)) if error.kind() == std::io::ErrorKind::NotFound => None,
                Some(Err(error)) => {
                    let path = flash_path
                        .as_deref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default();
                    return fail(&format!("BBKEmu: cannot read flash image {path}: {error}"));
                }
                None => None,
            };
            emu.boot(image.as_deref());
            unsafe {
                BATTERY_SAVE_PATH = None;
                FLASH_IMAGE_PATH = flash_path;
            }
            log_message(
                RETRO_LOG_INFO,
                "BBKEmu: firmware booted without a game card (dictionary mode)",
            );
            return true;
        };

        match emu.load_gam(game_data) {
            Ok(()) => {
                log_message(RETRO_LOG_INFO, "BBKEmu: game loaded");
                // Content may live in a throwaway location (a browser MEMFS
                // tree or an Android app cache copy of a SAF document), so
                // keep battery saves in the frontend's persistent save
                // directory.
                if let Some(path) = battery_save_path(content_path.as_deref()) {
                    restore_battery_save(emu, &path);
                    unsafe {
                        BATTERY_SAVE_PATH = Some(path);
                        FLASH_IMAGE_PATH = None;
                    }
                }
                true
            }
            Err(error) => fail(&format!(
                "BBKEmu: failed to load this game.\n{error}\n\nSupported content: .gam"
            )),
        }
    })
}

#[no_mangle]
pub extern "C" fn retro_unload_game() {
    guard((), || {
        persist_battery_save();
        persist_flash_image();
        unsafe {
            BATTERY_SAVE_PATH = None;
            FLASH_IMAGE_PATH = None;
            // A subsequent load may switch between dictionary and game flash layouts.
            MICROPHONE = None;
            EMULATOR = None;
            JOYPAD_PRESSED = -1;
            JOYPAD_REPEAT = 0;
            POINTER_HELD = false;
            #[cfg(not(target_os = "emscripten"))]
            {
                POINTER_KEY = None;
            }
            POINTREAD_PCM = Vec::new();
            RESAMPLER = None;
        }
    });
}

/// RetroPad ids, semantic keys and frontend labels for the study panels.
fn pointread_buttons(model: &BbkModel) -> &'static [(usize, BbkKey, &'static CStr)] {
    use BbkKey::*;
    match model.id {
        "T800" => &[
            (0, Exit, c"菜单"),
            (1, Key2, c"跟读"),
            (2, Key3, c"辅导"),
            (3, B, c"换书"),
            (4, Up, c"音量+"),
            (5, Down, c"音量-"),
            (6, Left, c"上一页"),
            (7, Right, c"下一页"),
            (8, Enter, c"确定"),
            (9, Key1, c"学习"),
            (10, PgUp, c"上一页"),
            (11, PgDn, c"下一页"),
            (12, Key4, c"听力"),
            (13, Key5, c"听写"),
            (15, P, c"宠物"),
        ],
        "T900" => &[
            (0, Exit, c"菜单"),
            (1, Key1, c"学习"),
            (2, Key2, c"听课文"),
            (3, Key3, c"听写"),
            (4, Up, c"音量+"),
            (5, Down, c"音量-"),
            (8, Enter, c"重读"),
            (9, Key4, c"背单词"),
            (10, Key5, c"测验"),
            (11, Key6, c"发音练习"),
            (12, Key7, c"早晚听"),
            (13, Key8, c"家长助手"),
            (15, B, c"选书"),
        ],
        _ => &[],
    }
}

/// Default joypad button to BBK key mapping (A4980)
const DEFAULT_JOYK: [BbkKey; 16] = [
    BbkKey::Exit,   // RETRO_DEVICE_ID_JOYPAD_B (0) -> EXIT
    BbkKey::Help,   // RETRO_DEVICE_ID_JOYPAD_Y (1) -> HELP
    BbkKey::Insert, // RETRO_DEVICE_ID_JOYPAD_SELECT (2) -> INSERT
    BbkKey::Search, // RETRO_DEVICE_ID_JOYPAD_START (3) -> SEARCH
    BbkKey::Up,     // RETRO_DEVICE_ID_JOYPAD_UP (4) -> UP
    BbkKey::Down,   // RETRO_DEVICE_ID_JOYPAD_DOWN (5) -> DOWN
    BbkKey::Left,   // RETRO_DEVICE_ID_JOYPAD_LEFT (6) -> LEFT
    BbkKey::Right,  // RETRO_DEVICE_ID_JOYPAD_RIGHT (7) -> RIGHT
    BbkKey::Enter,  // RETRO_DEVICE_ID_JOYPAD_A (8) -> ENTER
    BbkKey::R,      // RETRO_DEVICE_ID_JOYPAD_X (9) -> R
    BbkKey::PgUp,   // RETRO_DEVICE_ID_JOYPAD_L (10) -> PGUP
    BbkKey::PgDn,   // RETRO_DEVICE_ID_JOYPAD_R (11) -> PGDN
    BbkKey::Modify, // RETRO_DEVICE_ID_JOYPAD_L2 (12) -> MODIFY
    BbkKey::Del,    // RETRO_DEVICE_ID_JOYPAD_R2 (13) -> DEL
    BbkKey::A,      // RETRO_DEVICE_ID_JOYPAD_L3 (14) -> A
    BbkKey::Z,      // RETRO_DEVICE_ID_JOYPAD_R3 (15) -> Z
];

static mut JOYK: [BbkKey; 16] = DEFAULT_JOYK;

/// Rebind the joypad for the model that is being loaded.
///
/// The table always starts from the A4980 defaults, so switching models in one
/// session cannot leave the previous model's bindings in place. The 7980 is
/// bound only to keys its shell actually carries; the rest of the A-series
/// legends (insert, search, modify, the maths keys) have no contact there.
unsafe fn apply_joypad_remapping_for_model(model: &BbkModel) {
    JOYPAD_PRESSED = -1;
    JOYPAD_REPEAT = 0;
    JOYK = DEFAULT_JOYK;
    if model.bank_sys_d == 0x0E88 {
        // A4988 has a different keyboard layout
        JOYK[1] = BbkKey::Z; // Y -> Z
        JOYK[2] = BbkKey::Del; // SELECT -> DEL (SHIFT on A4988)
        JOYK[3] = BbkKey::Zy; // START -> ZY
        JOYK[12] = BbkKey::Space; // L2 -> SPACE
        JOYK[13] = BbkKey::X; // R2 -> X
        JOYK[15] = BbkKey::S; // R3 -> S
    } else if model.id == model::MODEL_7980.id {
        JOYK[2] = BbkKey::Del; // SELECT -> DEL
        JOYK[3] = BbkKey::HomeMenu; // START -> 目录
        JOYK[9] = BbkKey::Space; // X -> SPACE
        JOYK[12] = BbkKey::Input; // L2 -> 输入法
        JOYK[13] = BbkKey::Zy; // R2 -> 中英
    } else {
        for &(i, key, _) in pointread_buttons(model) {
            JOYK[i] = key;
        }
    }
}

/// Static state for joypad input handling
static mut JOYPAD_PRESSED: i32 = -1;
static mut JOYPAD_REPEAT: i32 = 0;
#[cfg(not(target_os = "emscripten"))]
static mut POINTER_KEY: Option<u8> = None;
/// Whether the libretro pointer was down on the previous frame, so a board
/// click is reported once per press instead of every frame it is held.
static mut POINTER_HELD: bool = false;
/// Scratch buffer for PCM captured from a point-reading board.
static mut POINTREAD_PCM: Vec<i16> = Vec::new();
static mut MICROPHONE: Option<microphone::Input> = None;
static mut MIC_ENABLED: bool = false;
/// Resampler from the board's codec rate to the 44.1 kHz the core reports.
static mut RESAMPLER: Option<PcmResampler> = None;

/// Sample each panel contact. The firmware handles held directions.
fn update_panel_pad(machine: &mut Machine, down: impl Fn(u32) -> bool) -> i32 {
    let mut pressed = -1;
    if machine.model().is_pointread() {
        for &(i, key, _) in pointread_buttons(machine.model()) {
            let active = down(i as u32);
            machine.set_pointread_pad(i as u8, key, active);
            if active {
                pressed = i as i32;
            }
        }
        return pressed;
    }
    for i in [0, 4, 5, 6, 7, 8] {
        let key = DEFAULT_JOYK[i];
        if down(i as u32) {
            pressed = i as i32;
            machine.key_down(key);
        } else if let Some(code) = machine.key_code(key) {
            machine.key_up_code(code);
        }
    }
    pressed
}

#[allow(static_mut_refs)]
#[no_mangle]
pub extern "C" fn retro_run() {
    guard((), || {
        unsafe {
            // Polling may deliver keyboard callbacks that borrow the machine.
            if let Some(poll_cb) = INPUT_POLL_CB {
                poll_cb();
            }
            if let Some(ref mut machine) = EMULATOR {
                // Check for core option updates
                let mut updated = false;
                if let Some(cb) = ENVIRONMENT_CB {
                    if cb(
                        RETRO_ENVIRONMENT_GET_VARIABLE_UPDATE,
                        &mut updated as *mut _ as *mut c_void,
                    ) && updated
                    {
                        apply_core_options(machine);
                    }
                }

                #[cfg(not(target_os = "emscripten"))]
                let l3_down = PRESENTATION
                    .as_mut()
                    .map(|presentation| presentation.poll(INPUT_STATE_CB))
                    .unwrap_or(false);

                // A pointer press on the drawn device shell is a physical key
                // press. It takes priority over the joypad while held so the
                // two sources cannot overwrite each other's key_down/key_up.
                #[cfg(not(target_os = "emscripten"))]
                let pointer_key = PRESENTATION
                    .as_ref()
                    .filter(|_| !machine.model().is_pointread())
                    .and_then(|presentation| presentation.poll_pointer(INPUT_STATE_CB));
                #[cfg(not(target_os = "emscripten"))]
                let pointer_key = {
                    if let Some(code) = pointer_key {
                        if POINTER_KEY != Some(code) {
                            JOYPAD_PRESSED = -1;
                            JOYPAD_REPEAT = 0;
                            machine.key_down_code(code);
                            POINTER_KEY = Some(code);
                        }
                    } else if let Some(code) = POINTER_KEY.take() {
                        machine.key_up_code(code);
                    }
                    POINTER_KEY
                };
                #[cfg(not(target_os = "emscripten"))]
                let pointer_active = pointer_key.is_some();
                #[cfg(target_os = "emscripten")]
                let pointer_active = false;

                // 2. Handle joypad input
                if let Some(input_cb) = INPUT_STATE_CB {
                    if machine.model().has_touch() {
                        const POINTER: u32 = 6;
                        let pressed = input_cb(0, POINTER, 0, 2) != 0;
                        let (point, board) = if pressed {
                            let axis = |id| input_cb(0, POINTER, 0, id);
                            let (x, y) = (axis(0), axis(1));
                            #[cfg(not(target_os = "emscripten"))]
                            let point = PRESENTATION.as_ref().and_then(|p| p.panel_point(x, y));
                            #[cfg(target_os = "emscripten")]
                            let point = Some((
                                (i32::from(x) + 32768) as usize
                                    * machine.model().lcd_width as usize
                                    / 65536,
                                (i32::from(y) + 32768) as usize
                                    * machine.model().lcd_height as usize
                                    / 65536,
                            ));
                            // Outside the screen on a point-reading board, the
                            // pointer is the pen on the two book pages.
                            #[cfg(not(target_os = "emscripten"))]
                            let board = if point.is_none()
                                && machine.model().is_pointread()
                                && !POINTER_HELD
                            {
                                PRESENTATION.as_ref().and_then(|p| {
                                    if let Some(code) = p.panel_key(x, y) {
                                        machine.set_pointread_pointer(Some(code));
                                        None
                                    } else {
                                        p.point_board(x, y)
                                    }
                                })
                            } else {
                                None
                            };
                            #[cfg(target_os = "emscripten")]
                            let board = None;
                            if machine.pointread_pointer().is_some() {
                                (None, None)
                            } else {
                                (point, board)
                            }
                        } else {
                            if POINTER_HELD {
                                machine.set_pointread_pointer(None);
                            }
                            (None, None)
                        };
                        machine.set_touch(point);
                        if let Some((bx, by)) = board {
                            machine.point_board(bx, by);
                        }
                        POINTER_HELD = pressed;
                    }
                    if pointer_active {
                        // The shell pointer currently owns the key press.
                    } else if machine.is_jz47x0() {
                        JOYPAD_PRESSED = update_panel_pad(machine, |i| {
                            input_cb(0, RETRO_DEVICE_JOYPAD, 0, i) != 0
                        });
                    } else {
                        // Check if previously pressed button is still held
                        if JOYPAD_PRESSED >= 0 {
                            if input_cb(0, RETRO_DEVICE_JOYPAD, 0, JOYPAD_PRESSED as u32) == 0 {
                                // Button released. The release has to reach the
                                // machine: the 7980 latches a matrix contact and
                                // would otherwise keep it held forever.
                                JOYPAD_PRESSED = -1;
                                JOYPAD_REPEAT = 0;
                                machine.key_up();
                            } else {
                                // Button still held - handle repeat
                                JOYPAD_REPEAT += 1;
                                if JOYPAD_REPEAT > 20 {
                                    JOYPAD_REPEAT -= 5;
                                    machine.key_up();
                                    machine.key_down(JOYK[JOYPAD_PRESSED as usize]);
                                }
                            }
                        }

                        // Check for new button press
                        if JOYPAD_PRESSED == -1 {
                            for i in 0..16 {
                                #[cfg(not(target_os = "emscripten"))]
                                if i == 14 && l3_down {
                                    // L3 toggles the display mode instead of
                                    // acting as a regular joypad button.
                                    continue;
                                }
                                if input_cb(0, RETRO_DEVICE_JOYPAD, 0, i) != 0 {
                                    // New button pressed
                                    JOYPAD_PRESSED = i as i32;
                                    JOYPAD_REPEAT = 0;
                                    machine.key_down(JOYK[i as usize]);
                                    break;
                                }
                            }
                        }
                    }
                }
                if MIC_ENABLED && machine.microphone_active() {
                    if MICROPHONE.is_none() {
                        MICROPHONE = microphone::Input::open(ENVIRONMENT_CB);
                        if MICROPHONE.is_none() {
                            log::warn!("Frontend microphone unavailable");
                            MIC_ENABLED = false;
                        }
                    }
                    if let Some(input) = MICROPHONE.as_mut() {
                        input.poll(machine);
                    }
                } else {
                    MICROPHONE = None;
                }
                // 3. Run emulation frame
                machine.run_frame();

                // 4 & 5. Render and send video frame to frontend.
                let panel = machine.frame();
                let pressed_code = {
                    #[cfg(not(target_os = "emscripten"))]
                    let pointer_code = POINTER_KEY;
                    #[cfg(target_os = "emscripten")]
                    let pointer_code: Option<u8> = None;
                    pointer_code.or(machine.pointread_pointer()).or_else(|| {
                        (JOYPAD_PRESSED >= 0)
                            .then(|| machine.key_code(JOYK[JOYPAD_PRESSED as usize]))
                            .flatten()
                    })
                };

                #[cfg(not(target_os = "emscripten"))]
                {
                    let (frame, width, height) = PRESENTATION
                        .as_mut()
                        .map(|presentation| presentation.render(&panel, pressed_code))
                        .unwrap_or((&[][..], 0, 0));
                    if width > 0 {
                        let pixels = (width * height).min(MAX_FRAME_PIXELS);
                        #[allow(static_mut_refs)]
                        for (slot, color) in FRAMEBUFFER.iter_mut().zip(&frame[..pixels]) {
                            *slot = rgb565(*color);
                        }
                    } else if let Some(emu) = machine.emulator_mut() {
                        // No shell to composite into: show the bare LCD the
                        // way the A-series always did.
                        #[allow(static_mut_refs)]
                        emu.render_lcd_with_orientation(&mut FRAMEBUFFER, false);
                    } else {
                        #[allow(static_mut_refs)]
                        blit_panel(&panel, machine.model().panel_shades, &mut FRAMEBUFFER);
                    }
                    let (w, h) = if width > 0 {
                        (width, height)
                    } else if let Some(emu) = machine.emulator() {
                        (emu.display_width(), emu.display_height())
                    } else {
                        (panel.width(), panel.height())
                    };
                    if let Some(video_cb) = VIDEO_CB {
                        video_cb(
                            FRAMEBUFFER.as_ptr() as *const c_void,
                            w as u32,
                            h as u32,
                            w * 2,
                        );
                    }
                }

                #[cfg(target_os = "emscripten")]
                {
                    let (w, h) = match machine.emulator_mut() {
                        Some(emu) => {
                            #[allow(static_mut_refs)]
                            emu.render_lcd_with_orientation(&mut FRAMEBUFFER, false);
                            (emu.display_width(), emu.display_height())
                        }
                        None =>
                        {
                            #[allow(static_mut_refs)]
                            blit_panel(&panel, machine.model().panel_shades, &mut FRAMEBUFFER)
                        }
                    };
                    if let Some(video_cb) = VIDEO_CB {
                        video_cb(
                            FRAMEBUFFER.as_ptr() as *const c_void,
                            w as u32,
                            h as u32,
                            w * 2,
                        );
                    }
                }

                // 6. Send one frame of signed 16-bit stereo audio. Every
                // board is mixed, and the mix also drains the decoder queues,
                // so it runs even when the frontend registered no callback.
                // The point-reading boards instead capture the PCM they stream
                // to their codec, resampled here to the rate the core reports.
                let mut mono = [0.0f32; AUDIO_FRAMES_PER_VIDEO_FRAME];
                #[allow(static_mut_refs)]
                let mut pointread_pcm = std::mem::take(&mut POINTREAD_PCM);
                let pointread_format = machine.take_audio(&mut pointread_pcm);
                if pointread_format.is_none() {
                    machine.mix_audio(&mut mono);
                }
                let (batch, single) = (AUDIO_BATCH_CB, AUDIO_CB);
                if batch.is_some() || single.is_some() {
                    let mut stereo = [0i16; AUDIO_FRAMES_PER_VIDEO_FRAME * 2];
                    if let Some((rate, channels)) = pointread_format {
                        #[allow(static_mut_refs)]
                        let resampler =
                            RESAMPLER.get_or_insert_with(|| PcmResampler::with_delay(20));
                        resampler.push(&pointread_pcm, rate, channels);
                        let mut frames = [[0.0f32; 2]; AUDIO_FRAMES_PER_VIDEO_FRAME];
                        resampler.pull(AUDIO_SAMPLE_RATE as u32, &mut frames);
                        for (index, frame) in frames.iter().enumerate() {
                            stereo[index * 2] =
                                (frame[0].clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                            stereo[index * 2 + 1] =
                                (frame[1].clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                        }
                    } else {
                        for (frame, sample) in mono.iter().enumerate() {
                            let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                            stereo[frame * 2] = value;
                            stereo[frame * 2 + 1] = value;
                        }
                    }
                    send_audio(&stereo, batch, single);
                }
                #[allow(static_mut_refs)]
                {
                    pointread_pcm.clear();
                    POINTREAD_PCM = pointread_pcm;
                }
            }
        }
    })
}

/// Bytes advertised to the frontend for the serialized payload, excluding the
/// envelope. The state itself is roughly 115 KiB (RAM plus the saved flash).
const SAVE_STATE_CAPACITY: usize = 1024 * 1024;

/// Save-state envelope: 4-byte magic followed by a little-endian format
/// version. Bump the version whenever the core's state layout changes so stale
/// states are rejected instead of silently restoring into the wrong fields.
const SAVE_STATE_MAGIC: [u8; 4] = *b"BBKS";
const SAVE_STATE_FORMAT: u32 = 1;
const SAVE_STATE_HEADER_LEN: usize = SAVE_STATE_MAGIC.len() + std::mem::size_of::<u32>();

fn write_save_state_header(buffer: &mut [u8]) {
    buffer[..SAVE_STATE_MAGIC.len()].copy_from_slice(&SAVE_STATE_MAGIC);
    buffer[SAVE_STATE_MAGIC.len()..SAVE_STATE_HEADER_LEN]
        .copy_from_slice(&SAVE_STATE_FORMAT.to_le_bytes());
}

/// Returns `Some(payload)` when the envelope matches this build's format.
fn read_save_state_payload(data: &[u8]) -> Option<&[u8]> {
    if data.len() < SAVE_STATE_HEADER_LEN || data[..SAVE_STATE_MAGIC.len()] != SAVE_STATE_MAGIC {
        return None;
    }
    let version = u32::from_le_bytes(
        data[SAVE_STATE_MAGIC.len()..SAVE_STATE_HEADER_LEN]
            .try_into()
            .ok()?,
    );
    (version == SAVE_STATE_FORMAT).then(|| &data[SAVE_STATE_HEADER_LEN..])
}

#[allow(static_mut_refs)]
#[no_mangle]
pub extern "C" fn retro_serialize_size() -> usize {
    guard(0, || unsafe {
        // Only the A-series serializes. The 7980's 65C02 state is not part of
        // the save payload yet, so advertising a size would let a frontend
        // write a state that cannot be restored.
        match EMULATOR.as_ref() {
            Some(machine) if machine.emulator().is_some() => {
                SAVE_STATE_CAPACITY + SAVE_STATE_HEADER_LEN
            }
            _ => 0,
        }
    })
}

#[allow(static_mut_refs)]
#[no_mangle]
pub extern "C" fn retro_serialize(data: *mut c_void, size: usize) -> bool {
    guard(false, || unsafe {
        let Some(emu) = EMULATOR.as_ref().and_then(Machine::emulator) else {
            return false;
        };
        if data.is_null() || size < SAVE_STATE_CAPACITY + SAVE_STATE_HEADER_LEN {
            return false;
        }
        let bytes = emu.save_state().to_bytes();
        if bytes.len() > SAVE_STATE_CAPACITY {
            log_message(
                RETRO_LOG_ERROR,
                "BBKEmu: the save state does not fit in the advertised buffer.",
            );
            return false;
        }
        let buffer = std::slice::from_raw_parts_mut(data as *mut u8, size);
        write_save_state_header(buffer);
        buffer[SAVE_STATE_HEADER_LEN..].fill(0);
        buffer[SAVE_STATE_HEADER_LEN..SAVE_STATE_HEADER_LEN + bytes.len()].copy_from_slice(&bytes);
        true
    })
}

#[allow(static_mut_refs)]
#[no_mangle]
pub extern "C" fn retro_unserialize(data: *const c_void, size: usize) -> bool {
    guard(false, || unsafe {
        let Some(emu) = EMULATOR.as_mut().and_then(Machine::emulator_mut) else {
            return false;
        };
        if data.is_null() {
            return false;
        }
        let bytes = std::slice::from_raw_parts(data as *const u8, size);
        let Some(payload) = read_save_state_payload(bytes) else {
            log_message(
                RETRO_LOG_WARN,
                "BBKEmu: rejecting a save state with an unknown format or version.",
            );
            return false;
        };
        match bbkemu_core::save::SaveState::from_bytes(payload) {
            Ok(state) => emu.load_save_state(&state).is_ok(),
            Err(error) => {
                log_message(
                    RETRO_LOG_WARN,
                    &format!("BBKEmu: rejecting a corrupt save state ({error})."),
                );
                false
            }
        }
    })
}

#[no_mangle]
pub extern "C" fn retro_reset() {}

#[allow(static_mut_refs)]
#[no_mangle]
pub extern "C" fn retro_cheat_reset() {
    guard((), || unsafe {
        if let Some(emu) = EMULATOR.as_mut().and_then(Machine::emulator_mut) {
            emu.cheat.clear();
        }
    });
}

/// # Safety
///
/// `code` must be a valid pointer to a null-terminated C string, or null.
#[allow(static_mut_refs)]
#[no_mangle]
pub unsafe extern "C" fn retro_cheat_set(index: u32, enabled: bool, code: *const c_char) {
    guard((), || {
        if code.is_null() {
            return;
        }

        if let Some(emu) = EMULATOR.as_mut().and_then(Machine::emulator_mut) {
            let code_str = CStr::from_ptr(code);
            if let Ok(code_str) = code_str.to_str() {
                // If the code string is empty, disable the cheat at this index
                if code_str.is_empty() {
                    emu.cheat.set_cheat_enabled(index, false);
                    return;
                }

                // Try to add the cheat code
                if let Some(id) = emu.cheat.add_cheat(code_str) {
                    emu.cheat.set_cheat_enabled(id, enabled);
                    log::info!("Cheat {} set: {} (enabled: {})", id, code_str, enabled);
                } else {
                    log::warn!("Invalid cheat code: {}", code_str);
                }
            }
        }
    });
}

#[no_mangle]
pub extern "C" fn retro_load_game_special(
    _game_type: u32,
    _info: *const RetroGameInfo,
    _num_info: usize,
) -> bool {
    false
}

#[no_mangle]
pub extern "C" fn retro_set_controller_port_device(_port: u32, _device: u32) {}

#[no_mangle]
pub extern "C" fn retro_get_region() -> u32 {
    RETRO_REGION_NTSC
}

#[allow(static_mut_refs)]
#[no_mangle]
pub extern "C" fn retro_get_memory_data(id: u32) -> *mut c_void {
    guard(std::ptr::null_mut(), || unsafe {
        if let Some(emu) = EMULATOR.as_mut().and_then(Machine::emulator_mut) {
            match id {
                RETRO_MEMORY_SAVE_RAM => {
                    // Return flash memory pointer for save RAM
                    emu.cpu.memory_mut().flash.as_mut_ptr() as *mut c_void
                }
                RETRO_MEMORY_SYSTEM_RAM => {
                    // Return RAM pointer
                    emu.cpu.memory_mut().ram.as_mut_ptr() as *mut c_void
                }
                _ => std::ptr::null_mut(),
            }
        } else {
            std::ptr::null_mut()
        }
    })
}

#[allow(static_mut_refs)]
#[no_mangle]
pub extern "C" fn retro_get_memory_size(id: u32) -> usize {
    guard(0, || {
        #[allow(static_mut_refs)]
        unsafe {
            if EMULATOR
                .as_ref()
                .is_some_and(|machine| machine.emulator().is_some())
            {
                match id {
                    RETRO_MEMORY_SAVE_RAM => {
                        // Save area: first 0x14000 bytes of flash
                        0x14000
                    }
                    RETRO_MEMORY_SYSTEM_RAM => {
                        // Full RAM size
                        0x8000
                    }
                    _ => 0,
                }
            } else {
                0
            }
        }
    })
}

#[test]
#[ignore = "requires BBKEMU_SYSTEM_DIR with both point-reading firmwares"]
fn pointread_pad_polls_study_keys_once_per_press() {
    let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
    for t800 in [true, false] {
        let (mut m, button, code) = if t800 {
            (Machine::boot_t800(&root, None).unwrap(), 13, 8)
        } else {
            (Machine::boot_t900(&root, None).unwrap(), 2, 10)
        };
        for _ in 0..12 {
            let pressed = update_panel_pad(&mut m, |i| i == button);
            assert_eq!(pressed, button as i32);
        }
        let queue = &m.board_9588().unwrap().hle.as_ref().unwrap().key_queue;
        assert_eq!(queue.iter().copied().collect::<Vec<_>>(), [code]);
    }
}

#[cfg(test)]
mod save_state_tests {
    use super::*;

    #[test]
    fn save_state_envelope_rejects_other_versions() {
        let mut buffer = [0_u8; SAVE_STATE_HEADER_LEN + 3];
        buffer[SAVE_STATE_HEADER_LEN..].copy_from_slice(&[1, 2, 3]);
        write_save_state_header(&mut buffer);
        assert_eq!(
            read_save_state_payload(&buffer),
            Some(&[1_u8, 2, 3][..]),
            "a freshly written envelope must be accepted"
        );

        buffer[SAVE_STATE_MAGIC.len()] = 0xFF;
        assert_eq!(
            read_save_state_payload(&buffer),
            None,
            "a state from another format version must be rejected"
        );

        let truncated = [0_u8; SAVE_STATE_HEADER_LEN - 1];
        assert_eq!(
            read_save_state_payload(&truncated),
            None,
            "a buffer shorter than the envelope must be rejected"
        );
    }

    #[test]
    fn save_state_envelope_rejects_foreign_magic() {
        let mut buffer = [0_u8; SAVE_STATE_HEADER_LEN];
        write_save_state_header(&mut buffer);
        buffer[..SAVE_STATE_MAGIC.len()].copy_from_slice(b"N32S");
        assert_eq!(read_save_state_payload(&buffer), None);
    }

    #[test]
    fn zero_padded_envelope_round_trips() {
        use bbkemu_core::save::{BankState, CpuState, SaveState};

        let state = SaveState {
            ram: vec![0xAB; 64],
            flash: vec![0xCD; 32],
            cpu: CpuState {
                pc: 0x0400,
                sp: 0xFD,
                a: 1,
                x: 2,
                y: 3,
                status: 0x30,
                cycles: 12345,
            },
            bank_switch: BankState {
                banks: vec![0, 1, 2, 3],
                selected: 1,
            },
            bank_sys_d: 0x1234,
            flash_cmd: 0,
            flash_cycles: 0,
        };
        let bytes = state.to_bytes();

        let mut buffer = vec![0_u8; SAVE_STATE_CAPACITY + SAVE_STATE_HEADER_LEN];
        write_save_state_header(&mut buffer);
        buffer[SAVE_STATE_HEADER_LEN..SAVE_STATE_HEADER_LEN + bytes.len()].copy_from_slice(&bytes);

        let payload = read_save_state_payload(&buffer).expect("envelope must validate");
        let restored = SaveState::from_bytes(payload).expect("padded payload must decode");
        assert_eq!(restored.ram, state.ram);
        assert_eq!(restored.flash, state.flash);
        assert_eq!(restored.cpu.cycles, state.cpu.cycles);
        assert_eq!(restored.bank_switch.banks, state.bank_switch.banks);
        assert_eq!(restored.bank_sys_d, state.bank_sys_d);
    }
}

#[cfg(test)]
mod a100_load_tests {
    use super::*;
    use std::ffi::CString;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::OnceLock;

    static SYSTEM_DIR: OnceLock<CString> = OnceLock::new();
    static SAVE_DIR: OnceLock<CString> = OnceLock::new();
    static SUPPORT_NO_GAME_CALLS: AtomicU32 = AtomicU32::new(0);
    static SUPPORT_NO_GAME_VALUE: AtomicBool = AtomicBool::new(false);

    unsafe extern "C" fn env_cb(cmd: u32, data: *mut c_void) -> bool {
        match cmd {
            RETRO_ENVIRONMENT_SET_PIXEL_FORMAT | RETRO_ENVIRONMENT_SET_INPUT_DESCRIPTORS => true,
            RETRO_ENVIRONMENT_SET_SUPPORT_NO_GAME => {
                SUPPORT_NO_GAME_VALUE.store(*(data as *const bool), Ordering::SeqCst);
                SUPPORT_NO_GAME_CALLS.fetch_add(1, Ordering::SeqCst);
                true
            }
            RETRO_ENVIRONMENT_GET_SYSTEM_DIRECTORY => {
                let Some(dir) = SYSTEM_DIR.get() else {
                    return false;
                };
                *(data as *mut *const c_char) = dir.as_ptr();
                true
            }
            RETRO_ENVIRONMENT_GET_SAVE_DIRECTORY => {
                let Some(dir) = SAVE_DIR.get() else {
                    return false;
                };
                *(data as *mut *const c_char) = dir.as_ptr();
                true
            }
            RETRO_ENVIRONMENT_GET_VARIABLE => {
                let var = &mut *(data as *mut RetroVariable);
                if CStr::from_ptr(var.key).to_str() == Ok("bbkemu_model") {
                    var.value = c"A100".as_ptr();
                    true
                } else {
                    false
                }
            }
            RETRO_ENVIRONMENT_GET_VARIABLE_UPDATE => {
                *(data as *mut bool) = false;
                true
            }
            _ => false,
        }
    }

    #[test]
    #[allow(static_mut_refs)]
    fn declares_contentless_support_in_retro_set_environment() {
        retro_set_environment(Some(env_cb));
        assert!(
            SUPPORT_NO_GAME_CALLS.load(Ordering::SeqCst) > 0,
            "retro_set_environment must notify the frontend about contentless support"
        );
        assert!(
            SUPPORT_NO_GAME_VALUE.load(Ordering::SeqCst),
            "the core must opt in to running without content"
        );
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and the A100 firmware images"]
    #[allow(static_mut_refs)]
    fn loads_the_a100_board_without_content() {
        let root = PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let save = std::env::temp_dir().join(format!("bbkemu-a100-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        std::fs::create_dir_all(&save).unwrap();
        SYSTEM_DIR.get_or_init(|| CString::new(root.to_string_lossy().as_bytes()).unwrap());
        SAVE_DIR.get_or_init(|| CString::new(save.to_string_lossy().as_bytes()).unwrap());
        unsafe {
            retro_set_environment(Some(env_cb));
            assert!(
                retro_load_game(std::ptr::null()),
                "the A100 must load without content"
            );
            let machine = EMULATOR.as_ref().expect("machine built");
            assert_eq!(machine.model().id, "A100");
            retro_unload_game();
        }
        let saved = save.join("bbkemu_A100.flash");
        assert_eq!(
            std::fs::metadata(&saved).unwrap().len(),
            bbkemu_core::a100::bus::FLASH_SIZE as u64,
            "unloading must persist the A100 flash chip"
        );
        let _ = std::fs::remove_dir_all(&save);
    }
}

#[cfg(test)]
mod joypad_tests {
    use super::*;

    #[test]
    fn the_a100_joypad_maps_only_to_keys_the_board_accepts() {
        unsafe {
            apply_joypad_remapping_for_model(&model::MODEL_A100);
            for key in JOYK {
                assert!(
                    bbkemu_core::a100::input::key_code(key).is_some(),
                    "{key:?} has no A100 key code"
                );
            }
        }
    }
}

#[cfg(test)]
mod model_scan_tests {
    use super::*;

    #[test]
    fn retroarch_lists_pointread_firmware() {
        let info = include_str!("../bbkemu_libretro.info");
        let paths: Vec<_> = info
            .lines()
            .filter(|line| line.starts_with("firmware") && line.contains("_path = "))
            .collect();
        assert!(info
            .lines()
            .any(|line| line == format!("firmware_count = {}", paths.len())));
        for model in ["T800", "T900"] {
            for file in [
                firmware::POINTREAD_KERNEL,
                firmware::POINTREAD_MPLAYER,
                firmware::POINTREAD_ENGINE,
            ] {
                let path = format!("\"bbkemu/{model}/{file}\"");
                assert!(paths.iter().any(|line| line.ends_with(&path)), "{path}");
            }
        }
    }

    #[test]
    fn android_profile_matches_model_choices_and_firmware_folders() {
        let profile: serde_json::Value =
            serde_json::from_str(include_str!("../android.json")).unwrap();
        let option = &profile["boot_options"][0];
        assert_eq!(option["key"], "bbkemu_model");
        assert_eq!(
            option["game_values"],
            serde_json::json!(["4980", "4988", "5980"])
        );
        let values = MODEL_OPTION.to_str().unwrap();
        let choices: Vec<_> = values
            .strip_prefix("BBK Model; ")
            .unwrap()
            .split('|')
            .collect();
        assert_eq!(option["values"], serde_json::json!(choices));
        let mut expected = std::collections::BTreeSet::new();
        for model in choices.iter().copied().chain(["shared"]) {
            for spec in firmware::layout::files(model) {
                expected.insert(format!("bbkemu/{model}/{}", spec.name));
            }
        }
        let mut folders = std::collections::BTreeSet::new();
        for file in profile["firmware"].as_array().unwrap() {
            let path = file["file"].as_str().unwrap();
            assert!(expected.remove(path), "Unexpected firmware {path}");
            let parts: Vec<_> = path.split('/').collect();
            assert_eq!(
                parts.len(),
                3,
                "RetroDroid groups by immediate parent: {path}"
            );
            assert_eq!(parts[0], "bbkemu");
            if parts[1] != "shared" {
                folders.insert(parts[1]);
            }
            assert!(
                include_str!("../bbkemu_libretro.info")
                    .lines()
                    .any(|l| l.ends_with(&format!("_path = \"{path}\""))),
                "{path}"
            );
        }
        assert!(expected.is_empty(), "Missing firmware {expected:?}");
        assert_eq!(folders, choices.into_iter().collect());
    }

    fn temp_root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "bbkemu-model-scan-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn selects_the_only_model_folder() {
        let root = temp_root("single");
        std::fs::create_dir_all(root.join("bbkemu").join("4988")).unwrap();
        let model = model_in_root(&root).unwrap().expect("model folder");
        assert_eq!(model.id, "4988");
    }

    #[test]
    fn selects_a_9388_model_folder() {
        let root = temp_root("9388");
        std::fs::create_dir_all(root.join("bbkemu").join("9388")).unwrap();
        let model = model_in_root(&root).unwrap().expect("model folder");
        assert_eq!(model.id, "9388");
    }

    #[test]
    fn ignores_unknown_folders_and_requires_the_exact_core_dir() {
        let root = temp_root("unknown");
        std::fs::create_dir_all(root.join("BBKEmu").join("4980")).unwrap();
        assert!(model_in_root(&root).unwrap().is_none());

        std::fs::create_dir_all(root.join("bbkemu").join("other")).unwrap();
        assert!(model_in_root(&root).unwrap().is_none());
    }

    #[test]
    fn rejects_several_model_folders() {
        let root = temp_root("several");
        std::fs::create_dir_all(root.join("bbkemu").join("4980")).unwrap();
        std::fs::create_dir_all(root.join("bbkemu").join("4988")).unwrap();
        let Err(error) = model_in_root(&root) else {
            panic!("several model folders must be rejected");
        };
        assert!(error.contains("4980") && error.contains("4988"), "{error}");
    }
}

#[cfg(test)]
mod core_option_tests {
    use super::*;

    #[test]
    fn clock_rate_options_default_to_native_speed() {
        // RetroArch picks the first choice of a SET_VARIABLES entry when no
        // core option file exists, whereas the standalone frontend defaults
        // to 1.0. Listing 0.25 first slowed the whole machine down 4x.
        for key in [c"bbkemu_cpu_rate", c"bbkemu_timer_rate"] {
            let option = CORE_OPTION_VARIABLES
                .iter()
                .find(|var| !var.key.is_null() && unsafe { CStr::from_ptr(var.key) } == key)
                .expect("clock rate option must be registered");
            let value = unsafe { CStr::from_ptr(option.value) }.to_str().unwrap();
            let default = value
                .split_once(';')
                .expect("option must have a label")
                .1
                .trim()
                .split('|')
                .next()
                .unwrap();
            assert_eq!(default, "1.00", "{key:?} must default to native speed");
        }
    }
}
