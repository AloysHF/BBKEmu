//! One frontend-facing handle over the machines BBKEmu can run.
//!
//! The A-series (`Emulator`) and the 7980 (`Bbk7980`) share a keyboard
//! vocabulary and a "run one frame, take one frame" shape, but nothing else.
//! Frontends address both through [`Machine`] so their display, input and
//! main-loop code stays model-neutral; anything A-series-only (cheats, flash
//! saves) matches on [`Machine::emulator_mut`]. Audio is mixed through
//! [`Machine::mix_audio`] for every board that has a sound source.

use crate::a100::A100;
use crate::bbk7980::{self, Bbk7980};
use crate::bbk9588::machine::Machine as Bbk9588;
use crate::bbk9588::soc::{Board as Board9588, Key as Key9588, POINTREAD_POWER_KEY};
use crate::emulator::Emulator;
use crate::input::BbkKey;
use crate::lcd::Frame;
use crate::model::{BbkModel, MODEL_7980, MODEL_9388, MODEL_9588, MODEL_T800, MODEL_T900};

/// The board behind a [`Machine`].
///
/// The emulator is boxed: it carries the whole 32 KiB RAM and 2 MiB flash
/// inline, and a machine is moved (into a frontend's global, across a match
/// arm) far more often than it is dereferenced.
enum Board {
    A(Box<Emulator>),
    A100(Box<A100>),
    B7980(Box<Bbk7980>),
    B9188(Box<crate::bbk9188::Machine>),
    Epson(Box<crate::s1c33::Machine>),
    Jz9588(Box<Bbk9588>),
}

/// A running machine of either family.
pub struct Machine {
    board: Board,
    /// Matrix position the 7980 is holding, so `key_up` releases the same
    /// contact the press selected.
    pressed_7980: Option<u8>,
    panel: PanelKeys,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PointSource {
    Keyboard(BbkKey),
    Pad(u8),
    Pointer,
}

// Keyboard events and the skin or RetroPad can hold the same GPIO.
#[derive(Default)]
struct PanelKeys {
    keyboard: u8,
    buttons: u8,
    /// Firmware key code currently held on a point-reading board.
    pointread: Option<u8>,
    contacts: Vec<(PointSource, u8)>,
    scan_frames: [u8; 14],
}

impl PanelKeys {
    fn held(&self, code: u8) -> bool {
        self.contacts.iter().any(|&(_, c)| c == code)
    }

    fn set_contact(&mut self, board: &mut Bbk9588, source: PointSource, code: Option<u8>) {
        if let Some(i) = self.contacts.iter().position(|&(s, _)| s == source) {
            if Some(self.contacts[i].1) == code {
                return;
            }
            let (_, old) = self.contacts.swap_remove(i);
            if !self.held(old) && self.scan_frames.get(old as usize).copied().unwrap_or(0) == 0 {
                press_pointread(board, old, false);
            }
        }
        let Some(code) = code else { return };
        if !self.held(code) {
            // Keep even a sub-frame tap visible through the firmware's
            // debounce scans. Power and GUI commands are edge-triggered.
            if let Some(frames) = self.scan_frames.get_mut(code as usize) {
                if *frames == 0 {
                    press_pointread(board, code, true);
                }
                *frames = if board.soc.borrow().board == Board9588::ModelT800 {
                    2
                } else {
                    7
                };
            } else {
                press_pointread(board, code, true);
            }
        }
        self.contacts.push((source, code));
    }

    fn finish_frame(&mut self, board: &mut Bbk9588) {
        for i in 0..self.scan_frames.len() {
            if self.scan_frames[i] > 0 {
                self.scan_frames[i] -= 1;
                if self.scan_frames[i] == 0 && !self.held(i as u8) {
                    press_pointread(board, i as u8, false);
                }
            }
        }
    }

    fn update(&mut self, board: &mut Bbk9588, keyboard: bool, key: Key9588, down: bool) {
        let mask = 1 << key.code();
        let before = self.keyboard | self.buttons;
        let source = if keyboard {
            &mut self.keyboard
        } else {
            &mut self.buttons
        };
        if down {
            *source |= mask;
        } else {
            *source &= !mask;
        }
        let after = self.keyboard | self.buttons;
        if (before ^ after) & mask != 0 {
            board.set_key(key, after & mask != 0);
        }
    }
}

/// Raw SADC codes for a panel coordinate on a point-reading board.
fn pointread_touch(board: crate::bbk9588::soc::Board, x: usize, y: usize) -> (u32, u32) {
    use crate::bbk9588::soc::Board;
    match board {
        Board::ModelT900 => {
            let (x, y) = (x.min(319) as u32, y.min(239) as u32);
            (302 + y * 3250 / 220, 3907 - x * 3200 / 300)
        }
        _ => {
            let (x, y) = (x.min(239) as u32, y.min(319) as u32);
            (3940 - x * 3700 / 240, 50 + y * 3260 / 320)
        }
    }
}

/// The 9388 and 9588 share front-panel codes. The SoC selects the wiring.
fn key_9588(key: BbkKey) -> Option<Key9588> {
    Some(match key {
        BbkKey::OnOff => Key9588::Power,
        BbkKey::Enter => Key9588::Ok,
        BbkKey::Exit => Key9588::Cancel,
        BbkKey::Up => Key9588::Up,
        BbkKey::Down => Key9588::Down,
        BbkKey::Left => Key9588::Left,
        BbkKey::Right => Key9588::Right,
        _ => return None,
    })
}

/// Firmware key code for a semantic key on a point-reading board, or the
/// [`POINTREAD_POWER_KEY`] sentinel for the power switch.
fn pointread_key_code(board: Board9588, key: BbkKey) -> Option<u8> {
    if key == BbkKey::OnOff {
        return Some(POINTREAD_POWER_KEY);
    }
    Some(match board {
        Board9588::ModelT800 => match key {
            BbkKey::Up => 0x03,
            BbkKey::Down => 0x04,
            BbkKey::Left | BbkKey::PgUp => 0x05,
            BbkKey::Right | BbkKey::PgDn => 0x06,
            BbkKey::Enter | BbkKey::Space => 0x00,
            BbkKey::Exit | BbkKey::M => 0x9d,
            BbkKey::P => 0x9c,
            BbkKey::B => 0x9b,
            BbkKey::Key1 => 0x0b,
            BbkKey::Key2 => 0x0d,
            BbkKey::Key3 => 0x0a,
            BbkKey::Key4 => 0x09,
            BbkKey::Key5 => 0x08,
            BbkKey::Key6 => 0x07,
            BbkKey::Key7 => 0x01,
            BbkKey::Key8 => 0x0c,
            BbkKey::EcSw | BbkKey::HomeMenu => 0x02,
            BbkKey::Help => 0x0a,
            BbkKey::Zy => crate::bbk9588::hle::T800_PHONETICS,
            BbkKey::Search => crate::bbk9588::hle::T800_DICTIONARY,
            BbkKey::G => crate::bbk9588::hle::T800_GAME,
            _ => return None,
        },
        Board9588::ModelT900 => match key {
            BbkKey::Up => 0x00,
            BbkKey::Down => 0x04,
            BbkKey::Enter | BbkKey::Space => 0x06,
            BbkKey::Exit | BbkKey::M => 0x0d,
            BbkKey::B => 0x09,
            BbkKey::Key1 => 0x05,
            BbkKey::Key2 => 0x0a,
            BbkKey::Key3 => 0x0b,
            BbkKey::Key4 => 0x03,
            BbkKey::Key5 => 0x01,
            BbkKey::Key6 => 0x0c,
            BbkKey::Key7 => 0x02,
            BbkKey::Key8 => 0x07,
            _ => return None,
        },
        _ => return None,
    })
}

/// Send a press or release of a point-reading key code to the board.
fn press_pointread(board: &mut Bbk9588, code: u8, down: bool) {
    if code == POINTREAD_POWER_KEY {
        board.set_key(Key9588::Power, down);
    } else {
        board.point_key(code as u32, down);
    }
}

impl Machine {
    /// An A-series machine of `model`.
    pub fn new_emulator(model: &'static BbkModel) -> Self {
        Self::from_emulator(Emulator::new(model))
    }

    /// Wrap an A-series emulator the caller has already configured (firmware,
    /// core options, game card).
    pub fn from_emulator(emulator: Emulator) -> Self {
        Self {
            board: Board::A(Box::new(emulator)),
            pressed_7980: None,
            panel: PanelKeys::default(),
        }
    }

    /// An A100 board booting its program ROM, flash and initial RAM.
    pub fn new_a100(rom: Vec<u8>, flash: Vec<u8>, ram: Vec<u8>) -> Self {
        Self {
            board: Board::A100(Box::new(A100::new(rom, flash, ram))),
            pressed_7980: None,
            panel: PanelKeys::default(),
        }
    }

    /// A 7980 board booting `nor` with an optional `nand` image.
    pub fn new_7980(nor: &[u8], nand: Option<&[u8]>) -> Self {
        Self {
            board: Board::B7980(Box::new(Bbk7980::new(nor, nand))),
            pressed_7980: None,
            panel: PanelKeys::default(),
        }
    }

    /// A 9588 board booting a raw NAND image.
    pub fn new_9588(image: Vec<u8>) -> Result<Self, crate::bbk9588::boot::BootError> {
        Ok(Self {
            board: Board::Jz9588(Box::new(Bbk9588::new(image)?)),
            pressed_7980: None,
            panel: PanelKeys::default(),
        })
    }

    /// A 9388 board booting a raw NAND image. The 9388 shares the JZ47x0
    /// board with the 9588; only the boot-time GPIO strapping differs.
    pub fn new_9388(image: Vec<u8>) -> Result<Self, crate::bbk9588::boot::BootError> {
        Ok(Self {
            board: Board::Jz9588(Box::new(Bbk9588::new_9388(image)?)),
            pressed_7980: None,
            panel: PanelKeys::default(),
        })
    }

    /// A T800 point-reading board from its firmware directory.
    pub fn boot_t800(
        root: &std::path::Path,
        save_dir: Option<&std::path::Path>,
    ) -> Result<Self, String> {
        let firmware = crate::firmware::load_pointread(root, &MODEL_T800, save_dir)?;
        Self::new_t800(firmware)
    }

    /// A T900 point-reading board from its firmware directory.
    pub fn boot_t900(
        root: &std::path::Path,
        save_dir: Option<&std::path::Path>,
    ) -> Result<Self, String> {
        let firmware = crate::firmware::load_pointread(root, &MODEL_T900, save_dir)?;
        Self::new_t900(firmware)
    }

    /// A T800 point-reading board from already loaded firmware.
    pub fn new_t800(firmware: crate::bbk9588::hle::PointReadFirmware) -> Result<Self, String> {
        Ok(Self {
            board: Board::Jz9588(Box::new(Bbk9588::new_t800(firmware)?)),
            pressed_7980: None,
            panel: PanelKeys::default(),
        })
    }

    /// A T900 point-reading board from already loaded firmware.
    pub fn new_t900(firmware: crate::bbk9588::hle::PointReadFirmware) -> Result<Self, String> {
        Ok(Self {
            board: Board::Jz9588(Box::new(Bbk9588::new_t900(firmware)?)),
            pressed_7980: None,
            panel: PanelKeys::default(),
        })
    }

    pub fn boot_9688(root: &std::path::Path, kernel: Option<Vec<u8>>) -> Result<Self, String> {
        let dir = crate::firmware::firmware_dir(root, &crate::model::MODEL_9688)
            .ok_or("Missing 9688 firmware directory")?;
        let kernel = match kernel {
            Some(bytes) => bytes,
            None => crate::firmware::read_image(root, &crate::model::MODEL_9688, "kernel.bin")?,
        };
        let image = crate::firmware::recovery_volume(&dir, &crate::model::MODEL_9688)?;
        let board = Bbk9588::new_9688(&kernel, image)?;
        Ok(Self {
            board: Board::Jz9588(Box::new(board)),
            pressed_7980: None,
            panel: PanelKeys::default(),
        })
    }

    pub fn boot_9188(root: &std::path::Path, image: Option<Vec<u8>>) -> Result<Self, String> {
        let model = &crate::model::MODEL_9188;
        let image = match image {
            Some(bytes) => bytes,
            None => crate::firmware::read_image(root, model, "kernel.bin")?,
        };
        let dir =
            crate::firmware::firmware_dir(root, model).ok_or("Missing 9188 firmware directory")?;
        let recovery = crate::firmware::recovery_volume(&dir, model)?;
        Ok(Self {
            board: Board::B9188(Box::new(crate::bbk9188::Machine::new(image, recovery)?)),
            pressed_7980: None,
            panel: PanelKeys::default(),
        })
    }

    /// Keep writable blocks separate from the original dump.
    pub fn boot_s1c33(
        model: &'static BbkModel,
        image: Vec<u8>,
        save_dir: Option<&std::path::Path>,
    ) -> Result<(Self, Option<std::path::PathBuf>), String> {
        let mut machine = Self::new_s1c33(model, image)?;
        let path = if let (Some(dir), Board::Epson(board)) = (save_dir, &mut machine.board) {
            Some(
                board
                    .restore_blocks(dir)
                    .map_err(|e| format!("Cannot load NAND changes: {e}"))?,
            )
        } else {
            None
        };
        Ok((machine, path))
    }
    pub fn new_s1c33(model: &'static BbkModel, image: Vec<u8>) -> Result<Self, String> {
        Ok(Self {
            board: Board::Epson(Box::new(crate::s1c33::Machine::new(model, image)?)),
            pressed_7980: None,
            panel: PanelKeys::default(),
        })
    }
    pub fn s1c33(&self) -> Option<&crate::s1c33::Machine> {
        if let Board::Epson(board) = &self.board {
            Some(board)
        } else {
            None
        }
    }
    pub fn model(&self) -> &'static BbkModel {
        match &self.board {
            Board::A(emu) => emu.model(),
            Board::A100(_) => &crate::model::MODEL_A100,
            Board::B7980(_) => &MODEL_7980,
            Board::B9188(_) => &crate::model::MODEL_9188,
            Board::Epson(b) => b.model,
            Board::Jz9588(board) => {
                use crate::bbk9588::soc::Board::*;
                match board.soc.borrow().board {
                    Model9388 => &MODEL_9388,
                    Model9588 => &MODEL_9588,
                    Model9688 => &crate::model::MODEL_9688,
                    ModelT800 => &MODEL_T800,
                    ModelT900 => &MODEL_T900,
                }
            }
        }
    }

    pub fn is_7980(&self) -> bool {
        matches!(self.board, Board::B7980(_))
    }

    /// True for the JZ4740 board that runs the 9588 firmware.
    pub fn is_9588(&self) -> bool {
        self.model().id == "9588"
    }

    /// True for the JZ4740 board that runs the 9388 firmware.
    pub fn is_9388(&self) -> bool {
        self.model().id == "9388"
    }

    /// True for any model built on the JZ47x0 board.
    pub fn is_jz47x0(&self) -> bool {
        matches!(self.board, Board::Jz9588(_))
    }

    pub fn emulator(&self) -> Option<&Emulator> {
        match &self.board {
            Board::A(emu) => Some(emu),
            _ => None,
        }
    }

    pub fn emulator_mut(&mut self) -> Option<&mut Emulator> {
        match &mut self.board {
            Board::A(emu) => Some(emu),
            _ => None,
        }
    }

    pub fn board_7980(&self) -> Option<&Bbk7980> {
        match &self.board {
            Board::B7980(board) => Some(board),
            _ => None,
        }
    }

    pub fn board_7980_mut(&mut self) -> Option<&mut Bbk7980> {
        match &mut self.board {
            Board::B7980(board) => Some(board),
            _ => None,
        }
    }

    /// The JZ4740 board behind a 9588, for its probe-only inputs.
    pub fn board_9588(&self) -> Option<&Bbk9588> {
        match &self.board {
            Board::Jz9588(board) => Some(board),
            _ => None,
        }
    }

    pub fn board_9588_mut(&mut self) -> Option<&mut Bbk9588> {
        match &mut self.board {
            Board::Jz9588(board) => Some(board),
            _ => None,
        }
    }

    /// Mix one video frame of audio at 44.1 kHz mono. Frontends must call
    /// this once per frame even when they have no output device, because the
    /// decoder ports pace the guest from their output queue.
    pub fn mix_audio(&mut self, out: &mut [f32]) {
        match &mut self.board {
            Board::A(emu) => {
                emu.audio.mix_samples(out);
                if let Some(bank) = &mut emu.audio.speech {
                    bank.mix(&mut emu.cpu.memory_mut().speech, out);
                }
            }
            Board::A100(_) => out.fill(0.0),
            Board::B9188(board) => board.mix_audio(out),
            Board::B7980(board) => board.mix_audio(out),
            Board::Epson(board) => board.mix_audio(out),
            Board::Jz9588(board) => board.mix_audio(out),
        }
    }

    /// The A100's flash chip, for writing changes back to disk.
    pub fn a100_flash(&self) -> Option<&[u8]> {
        match &self.board {
            Board::A100(board) => Some(board.flash()),
            _ => None,
        }
    }

    /// Run one 60 Hz frame.
    pub fn run_frame(&mut self) {
        match &mut self.board {
            Board::A(emu) => emu.run_frame(),
            Board::A100(board) => board.run_frame(),
            Board::B7980(board) => board.run_frame(),
            Board::B9188(b) => b.run_frame(),
            Board::Epson(b) => b.run_frame(),
            Board::Jz9588(board) => {
                board.run_frame();
                self.panel.finish_frame(board);
            }
        }
    }

    /// Clock cycles the board has executed since reset.
    pub fn cycles(&self) -> u64 {
        match &self.board {
            Board::A(emu) => emu.cpu.cycles(),
            Board::A100(board) => board.cycles(),
            Board::B7980(board) => board.cycles(),
            Board::B9188(b) => b.cpu.instructions,
            Board::Epson(b) => b.cycles,
            Board::Jz9588(board) => board.steps,
        }
    }

    /// Frames the board has run since reset.
    pub fn frame_count(&self) -> u64 {
        match &self.board {
            Board::A(emu) => emu.frame_count(),
            Board::A100(board) => board.frame_count(),
            Board::B7980(board) => board.frame_count(),
            Board::B9188(b) => b.frames,
            Board::Epson(b) => b.cycles / 800_000,
            Board::Jz9588(board) => board.frame_count(),
        }
    }

    /// Program counter, for diagnostics.
    pub fn pc(&self) -> u16 {
        match &self.board {
            Board::A(emu) => emu.cpu.pc(),
            Board::A100(board) => board.pc(),
            Board::B7980(board) => board.pc(),
            // The JZ4740 addresses 32 bits; the low half is enough for a label.
            Board::B9188(b) => b.cpu.pc as u16,
            Board::Epson(b) => b.pc() as u16,
            Board::Jz9588(board) => board.cpu.pc as u16,
        }
    }

    /// Decode the panel as a model-neutral frame.
    pub fn frame(&mut self) -> Frame {
        match &mut self.board {
            Board::A(emu) => {
                let pixels = emu.render_lcd_buffer();
                Frame::from_mono(&pixels, crate::lcd::LCD_WIDTH, crate::lcd::LCD_HEIGHT)
            }
            Board::A100(board) => board.frame(),
            Board::B7980(board) => board.capture(),
            Board::B9188(b) => b.frame(),
            Board::Epson(b) => b.frame(),
            Board::Jz9588(board) => board.frame(),
        }
    }

    /// Device key code for a semantic key, used for skin press feedback.
    pub fn key_code(&self, key: BbkKey) -> Option<u8> {
        match &self.board {
            Board::B9188(_) | Board::A(_) | Board::A100(_) | Board::Epson(_) => Some(key as u8),
            Board::B7980(_) => bbk7980::position(key),
            Board::Jz9588(_) if self.model().id == "9688" => Some(key as u8),
            Board::Jz9588(board) => {
                let kind = board.soc.borrow().board;
                if kind.is_pointread() {
                    pointread_key_code(kind, key)
                } else {
                    key_9588(key).map(Key9588::code)
                }
            }
        }
    }

    /// Use the host clock in China Standard Time for the Chinese firmware.
    /// Headless runs skip this call to keep their inputs deterministic.
    pub fn sync_pointread_clock(&mut self) {
        if let Some(board) = self.board_9588_mut().filter(|b| b.hle.is_some()) {
            if let Ok(time) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
                // The T900 calendar displays Unix day N as day N-1.
                let epoch = if board.soc.borrow().board == Board9588::ModelT900 {
                    86400
                } else {
                    0
                };
                board.seed_clock((time.as_secs() + 8 * 3600 + epoch) as u32);
            }
        }
    }

    /// True once the point-reading firmware has powered the board down.
    pub fn is_powered_off(&self) -> bool {
        match &self.board {
            Board::Jz9588(board) => board.is_powered_off(),
            _ => false,
        }
    }

    /// Append captured point-reading PCM (interleaved i16) to `out` and return
    /// the stream format `(rate, channels)`. Returns `None` on other boards.
    pub fn take_audio(&mut self, out: &mut Vec<i16>) -> Option<(u32, u8)> {
        match &mut self.board {
            Board::Jz9588(board) if board.soc.borrow().board.is_pointread() => {
                board.take_audio(out);
                Some(board.audio_format())
            }
            _ => None,
        }
    }

    pub fn microphone_active(&self) -> bool {
        self.board_9588().is_some_and(Bbk9588::microphone_active)
    }

    pub fn push_microphone(&mut self, samples: &[i16], rate: u32) {
        if let Some(board) = self.board_9588_mut() {
            board.push_microphone(samples, rate);
        }
    }

    pub fn set_touch(&mut self, point: Option<(usize, usize)>) {
        match &mut self.board {
            Board::Epson(b) => b.set_touch(point),
            Board::Jz9588(b) if b.soc.borrow().board == Board9588::Model9588 => {
                if let Some((x, y)) = point {
                    let (x, y) = crate::bbk9588::sadc::sample_9588(x, y);
                    b.set_touch(x, y, true);
                } else {
                    b.release_touch();
                }
            }
            Board::Jz9588(b) if b.soc.borrow().board == crate::bbk9588::soc::Board::Model9688 => {
                b.soc.borrow_mut().touch_9688(point)
            }
            Board::Jz9588(b) if b.soc.borrow().board.is_pointread() => {
                let board = b.soc.borrow().board;
                match point {
                    Some((x, y)) => {
                        let (x, y) = pointread_touch(board, x, y);
                        b.set_touch(x, y, true);
                    }
                    None => b.set_touch(0, 0, false),
                }
            }
            _ => {}
        }
    }

    /// Report a click on the electromagnetic point board (54x72 cells).
    pub fn point_board(&mut self, bx: u32, by: u32) {
        if let Board::Jz9588(b) = &mut self.board {
            if b.soc.borrow().board.is_pointread() {
                b.point_board(bx, by);
            }
        }
    }

    /// Send a raw point-reading key code to the firmware.
    pub fn point_key(&mut self, code: u32, down: bool) {
        if let Board::Jz9588(b) = &mut self.board {
            if b.soc.borrow().board.is_pointread() {
                b.point_key(code, down);
            }
        }
    }

    /// Track individual RetroPad buttons even when their mappings overlap.
    pub fn set_pointread_pad(&mut self, button: u8, key: BbkKey, down: bool) {
        let code = if down { self.key_code(key) } else { None };
        self.set_point_source(PointSource::Pad(button), code);
    }

    pub fn set_pointread_pointer(&mut self, code: Option<u8>) {
        self.set_point_source(PointSource::Pointer, code);
    }

    pub fn pointread_pointer(&self) -> Option<u8> {
        self.panel
            .contacts
            .iter()
            .find(|(s, _)| *s == PointSource::Pointer)
            .map(|&(_, code)| code)
    }

    fn set_point_source(&mut self, source: PointSource, code: Option<u8>) {
        if let Board::Jz9588(board) = &mut self.board {
            if board.soc.borrow().board.is_pointread() {
                self.panel.set_contact(board, source, code);
            }
        }
    }

    pub fn release_pointread_inputs(&mut self) {
        while let Some(&(source, _)) = self.panel.contacts.last() {
            self.set_point_source(source, None);
        }
    }

    /// Drive a JZ47x0 keyboard contact independently of the skin or joypad.
    pub fn set_panel_keyboard(&mut self, key: BbkKey, down: bool) {
        if let Board::Jz9588(board) = &self.board {
            if board.soc.borrow().board.is_pointread() {
                let code = if down { self.key_code(key) } else { None };
                self.set_point_source(PointSource::Keyboard(key), code);
                return;
            }
        }
        if let (Board::Jz9588(board), Some(key)) = (&mut self.board, key_9588(key)) {
            self.panel.update(board, true, key, down);
        }
    }

    /// Drive the independent KEY6 modifier without replacing the matrix key.
    pub fn set_9288t_shift(&mut self, down: bool) {
        if let Board::Epson(board) = &mut self.board {
            if board.model.id == "9288T" {
                board.set_shift(down);
            }
        }
    }

    pub fn key_down(&mut self, key: BbkKey) {
        match &mut self.board {
            Board::A(emu) => emu.key_down(key),
            Board::A100(board) => board.key_down(key),
            Board::B9188(b) => b.set_key(Some(key)),
            Board::Epson(b) => b.set_key(Some(key)),
            Board::B7980(board) => {
                if let Some(position) = bbk7980::position(key) {
                    let (row, column) = bbk7980::matrix(position);
                    board.key_down(row, column);
                    self.pressed_7980 = Some(position);
                }
            }
            Board::Jz9588(board) => {
                let kind = board.soc.borrow().board;
                if kind.is_pointread() {
                    if let Some(code) = pointread_key_code(kind, key) {
                        press_pointread(board, code, true);
                        self.panel.pointread = Some(code);
                    }
                } else if let Some(key) = key_9588(key) {
                    self.panel.update(board, false, key, true);
                }
            }
        }
    }

    pub fn key_up(&mut self) {
        match &mut self.board {
            Board::A(emu) => emu.key_up(),
            Board::A100(board) => board.key_up(),
            Board::B9188(b) => b.set_key(None),
            Board::Epson(b) => b.set_key(None),
            Board::B7980(board) => {
                if let Some(position) = self.pressed_7980.take() {
                    let (row, column) = bbk7980::matrix(position);
                    board.key_up(row, column);
                }
            }
            Board::Jz9588(board) => {
                if board.soc.borrow().board.is_pointread() {
                    if let Some(code) = self.panel.pointread.take() {
                        press_pointread(board, code, false);
                    }
                } else {
                    while self.panel.buttons != 0 {
                        let code = self.panel.buttons.trailing_zeros() as u8;
                        self.panel
                            .update(board, false, Key9588::from_code(code).unwrap(), false);
                    }
                }
            }
        }
    }

    /// Press a device key code from a skin click.
    pub fn key_down_code(&mut self, code: u8) {
        if self.model().id == "9688" {
            if let Some(key) = BbkKey::from_code(code) {
                self.key_down(key)
            }
            return;
        }
        match &mut self.board {
            Board::B9188(b) => b.set_key(BbkKey::from_code(code)),
            Board::Epson(b) => b.set_key(BbkKey::from_code(code)),
            Board::A(emu) => {
                if let Some(key) = BbkKey::from_code(code) {
                    emu.key_down(key);
                }
            }
            Board::A100(board) => {
                if let Some(key) = BbkKey::from_code(code) {
                    board.key_down(key);
                }
            }
            Board::B7980(board) => {
                let (row, column) = bbk7980::matrix(code);
                board.key_down(row, column);
                self.pressed_7980 = Some(code);
            }
            Board::Jz9588(board) => {
                let kind = board.soc.borrow().board;
                if kind.is_pointread() {
                    press_pointread(board, code, true);
                    self.panel.pointread = Some(code);
                } else if let Some(key) = Key9588::from_code(code) {
                    self.panel.update(board, false, key, true);
                }
            }
        }
    }

    /// Release a device key code.
    pub fn key_up_code(&mut self, code: u8) {
        match &mut self.board {
            Board::B9188(b) => b.set_key(None),
            Board::Epson(b) => b.set_key(None),
            Board::A(emu) => {
                let _ = code;
                emu.key_up();
            }
            Board::A100(board) => {
                let _ = code;
                board.key_up();
            }
            Board::B7980(board) => {
                let (row, column) = bbk7980::matrix(code);
                board.key_up(row, column);
                if self.pressed_7980 == Some(code) {
                    self.pressed_7980 = None;
                }
            }
            Board::Jz9588(board) => {
                let kind = board.soc.borrow().board;
                if kind.is_pointread() {
                    press_pointread(board, code, false);
                    if self.panel.pointread == Some(code) {
                        self.panel.pointread = None;
                    }
                } else {
                    let key = if kind == Board9588::Model9688 {
                        BbkKey::from_code(code).and_then(key_9588)
                    } else {
                        Key9588::from_code(code)
                    };
                    if let Some(key) = key {
                        self.panel.update(board, false, key, false);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{MODEL_4980, MODEL_7980};

    #[test]
    #[ignore = "requires A-series dictionary ROMs and speech.pcm"]
    fn a_series_longman_plays_the_selected_word() {
        use crate::model::{MODEL_4988, MODEL_5980};
        use BbkKey::*;
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        for model in [&MODEL_4980, &MODEL_4988, &MODEL_5980] {
            let mut machine = Machine::new_emulator(model);
            let emu = machine.emulator_mut().unwrap();
            emu.load_firmware(crate::firmware::load(&root, model).unwrap());
            emu.boot(None);
            let mut run = |key: Option<BbkKey>, frames: usize| {
                if let Some(k) = key {
                    machine.key_down(k);
                }
                let mut audible = 0;
                for i in 0..frames {
                    if i == 2 {
                        machine.key_up();
                    }
                    machine.run_frame();
                    let mut block = [0.; 735];
                    machine.mix_audio(&mut block);
                    if block.iter().any(|v| v.abs() > 0.01) {
                        audible += 1;
                    }
                }
                audible
            };
            run(None, 45);
            for (key, frames) in [(Enter, 180), (Enter, 40), (EcSj, 40), (A, 40), (Enter, 90)] {
                assert_eq!(run(Some(key), frames), 0);
            }
            let speak = if model.id == "4988" { Key0 } else { Spk };
            assert!(run(Some(speak), 120) > 15, "{} pronunciation", model.id);
            assert_eq!(run(None, 30), 0, "{} audio did not stop", model.id);
        }
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and the 9688 JZ4740 recovery package"]
    fn boot_9688_reaches_desktop_without_input_and_opens_dictionary() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut machine = Machine::boot_9688(&root, None).unwrap();
        assert_eq!(machine.model().id, "9688");
        let run_to = |m: &mut Machine, millions: u64| {
            let b = m.board_9588_mut().unwrap();
            b.run(millions * 1_000_000 - b.steps);
            assert!(!b.cpu.halted);
            assert!(b.cpu.faults.is_empty());
        };
        run_to(&mut machine, 950);
        let label = |m: &mut Machine| {
            m.frame().pixels[240 * 2 * 140..240 * 2 * 174]
                .iter()
                .map(|&p| p as usize)
                .sum::<usize>()
        };
        // The desktop carousel starts on the Searching application.
        assert_eq!(label(&mut machine), 848017);
        machine.key_down(BbkKey::Enter);
        run_to(&mut machine, 990);
        machine.key_up();
        run_to(&mut machine, 1110);
        // The dictionary opens its full on-screen keyboard.
        let keys: usize = machine.frame().pixels[240 * 2 * 201..240 * 2 * 288]
            .iter()
            .map(|&p| p as usize)
            .sum();
        assert_eq!(keys, 3922545);
        machine.key_down(BbkKey::Exit);
        run_to(&mut machine, 1130);
        machine.key_up();
        run_to(&mut machine, 1280);
        assert_eq!(label(&mut machine), 848017);
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and the 9688 JZ4740 recovery package"]
    fn touch_9688_opens_the_dictionary_from_the_desktop() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut machine = Machine::boot_9688(&root, None).unwrap();
        {
            let b = machine.board_9588_mut().unwrap();
            b.run(950 * 1_000_000 - b.steps);
            assert!(!b.cpu.halted);
            assert!(b.cpu.faults.is_empty());
        }
        machine.set_touch(Some((120, 100)));
        for _ in 0..15 {
            machine.run_frame();
        }
        machine.set_touch(None);
        for _ in 0..15 {
            machine.run_frame();
        }
        // The dictionary opens its full on-screen keyboard.
        let keys: usize = machine.frame().pixels[240 * 2 * 201..240 * 2 * 288]
            .iter()
            .map(|&p| p as usize)
            .sum();
        assert_eq!(keys, 3922545);
        assert!(machine.board_9588().unwrap().cpu.faults.is_empty());
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and the A100 firmware images"]
    fn a100_boots_through_the_clear_memory_prompt_to_the_main_menu() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let loaded = crate::firmware::load_a100(&root).unwrap();
        let mut machine = Machine::new_a100(loaded.rom, loaded.flash, loaded.ram);
        assert_eq!(machine.model().id, "A100");
        assert_eq!(machine.pc(), 0x0350);
        for _ in 0..100 {
            machine.run_frame();
        }
        let prompt = machine.frame();
        assert_eq!((prompt.width(), prompt.height()), (160, 96));
        let ink: usize = prompt.pixels.iter().map(|&p| p as usize).sum();
        assert!(ink > 200, "the prompt must be drawn, got {ink} dark pixels");

        // The first Y asks for confirmation, the second starts the chip erase.
        machine.key_down(BbkKey::Y);
        for _ in 0..100 {
            machine.run_frame();
        }
        machine.key_up();
        let confirm = machine.frame();
        assert_ne!(
            confirm.pixels, prompt.pixels,
            "Y must ask for confirmation before clearing"
        );

        machine.key_down(BbkKey::Y);
        for _ in 0..100 {
            machine.run_frame();
        }
        machine.key_up();
        let after = machine.frame();
        assert_ne!(
            after.pixels, confirm.pixels,
            "the second Y must clear the memory"
        );

        // After the erase and self-check the firmware draws its landscape
        // splash; a key press leaves it for the main menu.
        for _ in 0..400 {
            machine.run_frame();
        }
        let splash = machine.frame();
        let splash_ink: usize = splash.pixels.iter().map(|&p| p as usize).sum();
        assert!(
            splash_ink > 1000,
            "the boot splash must be drawn, got {splash_ink} dark pixels"
        );

        machine.key_down(BbkKey::Enter);
        for _ in 0..100 {
            machine.run_frame();
        }
        machine.key_up();
        let menu = machine.frame();
        let menu_ink: usize = menu.pixels.iter().map(|&p| p as usize).sum();
        assert!(
            menu_ink > 500 && menu.pixels != splash.pixels,
            "a key press must open the main menu, got {menu_ink} dark pixels"
        );
    }

    #[test]
    fn the_machine_reports_the_model_it_runs() {
        let a = Machine::new_emulator(&MODEL_4980);
        assert_eq!(a.model().id, "4980");
        assert!(!a.is_7980());
        assert!(a.emulator().is_some());
        assert!(a.board_7980().is_none());

        let b = Machine::new_7980(&[0xFF; 64], None);
        assert_eq!(b.model().id, MODEL_7980.id);
        assert!(b.is_7980());
        assert!(b.emulator().is_none());
        assert!(b.board_7980().is_some());
    }

    #[test]
    fn a_held_7980_key_is_released_by_key_up() {
        let mut machine = Machine::new_7980(&[0xFF; 64], None);
        machine.key_down(BbkKey::Enter);
        let position = bbk7980::position(BbkKey::Enter).unwrap();
        let (row, column) = bbk7980::matrix(position);
        assert!(machine.board_7980().unwrap().memory().key(row, column));

        machine.key_up();
        assert!(!machine.board_7980().unwrap().memory().key(row, column));
    }

    #[test]
    fn keys_absent_from_the_7980_shell_are_ignored() {
        let mut machine = Machine::new_7980(&[0xFF; 64], None);
        assert_eq!(machine.key_code(BbkKey::Insert), None);
        machine.key_down(BbkKey::Insert);
        let memory = machine.board_7980().unwrap().memory();
        for position in 0..64 {
            let (row, column) = bbk7980::matrix(position);
            assert!(!memory.key(row, column), "contact {position} was pressed");
        }
    }

    #[test]
    fn the_9588_machine_reports_its_model_and_has_no_emulator() {
        let machine = Machine::new_9588(crate::bbk9588::boot::tests::synthetic_image())
            .expect("machine must boot");
        assert_eq!(machine.model().id, "9588");
        assert!(machine.is_9588());
        assert!(machine.emulator().is_none());
        assert!(machine.board_9588().is_some());
        assert_eq!(machine.key_code(BbkKey::Enter), Some(Key9588::Ok.code()));
        assert_eq!(machine.key_code(BbkKey::Insert), None);
        assert!(machine.board_7980().is_none());
    }

    /// The 9388 reuses the JZ47x0 board but reports its own model, and boots
    /// with the 9388 card-detect strap set.
    #[test]
    fn the_9388_machine_reports_its_model_and_boots() {
        let machine = Machine::new_9388(crate::bbk9588::boot::tests::synthetic_image())
            .expect("machine must boot");
        assert_eq!(machine.model().id, "9388");
        assert!(machine.is_9388());
        assert!(machine.is_jz47x0());
        assert!(!machine.is_9588());
        assert!(machine.emulator().is_none());
        assert!(machine.board_9588().is_some());

        // The 9388 boot strap holds PA24 high; the 9588 leaves port A low.
        let strap = machine.board_9588().unwrap().soc.borrow().gpio_snapshot()[0].0;
        assert_eq!(strap & 0x0100_0000, 0x0100_0000);

        let m9588 = Machine::new_9588(crate::bbk9588::boot::tests::synthetic_image())
            .expect("machine must boot");
        let strap_9588 = m9588.board_9588().unwrap().soc.borrow().gpio_snapshot()[0].0;
        assert_eq!(strap_9588 & 0x0100_0000, 0);
    }

    #[test]
    fn model_9388_skin_and_semantic_keys_drive_the_same_pins() {
        let mut machine =
            Machine::new_9388(crate::bbk9588::boot::tests::synthetic_image()).unwrap();
        let pins = |m: &Machine| {
            m.board_9588()
                .unwrap()
                .soc
                .borrow()
                .gpio_snapshot()
                .map(|p| p.0)
        };
        let released = pins(&machine);
        for (code, key, port, bit) in [
            (0, BbkKey::OnOff, 2, 26),
            (1, BbkKey::Enter, 3, 0),
            (2, BbkKey::Exit, 3, 5),
            (3, BbkKey::Left, 3, 4),
            (4, BbkKey::Down, 3, 1),
            (5, BbkKey::Right, 3, 2),
            (6, BbkKey::Up, 3, 6),
        ] {
            let mut pressed = released;
            pressed[port] ^= 1 << bit;
            assert_eq!(machine.key_code(key), Some(code));
            machine.key_down_code(code);
            assert_eq!(pins(&machine), pressed);
            machine.key_up_code(code);
            assert_eq!(pins(&machine), released);
            machine.key_down(key);
            assert_eq!(pins(&machine), pressed);
            machine.key_up();
            assert_eq!(pins(&machine), released);
        }
    }

    /// A click on the 9588 shell is a click code; it has to pull that key's
    /// GPIO pin low and let go of it again on release.
    #[test]
    fn a_click_code_presses_and_releases_a_9588_pin() {
        let mut machine = Machine::new_9588(crate::bbk9588::boot::tests::synthetic_image())
            .expect("machine must boot");
        let pin = |machine: &Machine| {
            let (port, mask) = Key9588::Ok.wiring();
            machine.board_9588().unwrap().soc.borrow().gpio_snapshot()[port].0 & mask
        };
        assert_eq!(pin(&machine), Key9588::Ok.wiring().1, "released at rest");

        machine.key_down_code(Key9588::Ok.code());
        assert_eq!(pin(&machine), 0, "the press pulls the pin down");
        machine.key_up_code(Key9588::Ok.code());
        assert_eq!(
            pin(&machine),
            Key9588::Ok.wiring().1,
            "the release lets it rise"
        );
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and the 9588 NAND with 雷霆战机"]
    fn mission_one_steers_in_both_directions() {
        use BbkKey::*;
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut machine = Machine::new_9588(crate::firmware::load_9588(&root).unwrap()).unwrap();
        let mut run = |key: Option<BbkKey>, frames: usize| {
            if let Some(key) = key {
                machine.key_down(key);
            }
            for _ in 0..frames {
                machine.run_frame();
            }
            machine.key_up();
        };
        run(None, 850);
        // Open Games, acknowledge credits, start the first mission.
        for (key, frames) in [
            (Left, 30),
            (Left, 30),
            (Left, 30),
            (Enter, 80),
            (Enter, 230),
            (Enter, 100),
            (Enter, 210),
            (Enter, 90),
            (Left, 30),
            (Right, 30),
        ] {
            run(Some(key), 10);
            run(None, frames - 10);
        }
        run(None, 350);
        // Track the blue fuselage along the bottom, ignoring the scrolling map.
        let plane_x = |m: &mut Machine| {
            let frame = m.frame();
            let mut xs = Vec::new();
            for (i, p) in frame.pixels[278 * 480..301 * 480]
                .as_chunks::<2>()
                .0
                .iter()
                .enumerate()
            {
                let rgb = u16::from_le_bytes(*p);
                let blue = rgb & 31;
                if blue > 19 && blue > (rgb >> 11) + 9 && (rgb >> 5) & 63 > 10 {
                    xs.push(i % 240);
                }
            }
            assert!(xs.len() >= 80, "aircraft missing");
            xs.sort_unstable();
            xs[xs.len() / 2]
        };
        let start = plane_x(&mut machine);
        assert!((60..90).contains(&start));
        machine.key_down(Right);
        for _ in 0..70 {
            machine.run_frame();
        }
        let right = plane_x(&mut machine);
        assert!(right > start + 100, "right: {start} -> {right}");
        machine.key_up();
        machine.key_down(Left);
        for _ in 0..60 {
            machine.run_frame();
        }
        let left = plane_x(&mut machine);
        assert!(left + 90 < right, "left: {right} -> {left}");
        assert!(machine.board_9588().unwrap().cpu.faults.is_empty());
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and the 9588 NAND with 雷霆战机"]
    fn enabling_thunder_sound_starts_aic_playback() {
        use BbkKey::*;
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let machine = Machine::new_9588(crate::firmware::load_9588(&root).unwrap()).unwrap();
        check_thunder_audio(
            machine,
            850,
            &[
                (Left, 30),
                (Left, 30),
                (Left, 30),
                (Enter, 80),
                (Enter, 230),
            ],
        );
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and the 9388 NAND with 雷霆战机"]
    fn enabling_thunder_sound_on_9388() {
        use BbkKey::*;
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let machine = Machine::new_9388(crate::firmware::load_9388(&root).unwrap()).unwrap();
        check_thunder_audio(machine, 750, &[(Exit, 200), (Left, 50), (Enter, 250)]);
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and 9688 V2.32"]
    fn enabling_thunder_sound_on_9688() {
        use BbkKey::*;
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let machine = Machine::boot_9688(&root, None).unwrap();
        check_thunder_audio(
            machine,
            850,
            &[
                (Left, 50),
                (Left, 50),
                (Left, 50),
                (Left, 50),
                (Enter, 100),
                (Enter, 250),
            ],
        );
    }

    fn check_thunder_audio(mut machine: Machine, boot: usize, keys: &[(BbkKey, usize)]) {
        use BbkKey::*;
        let mut peak = 0.0f32;
        let run = |machine: &mut Machine, peak: &mut f32, key: Option<BbkKey>, frames: usize| {
            if let Some(key) = key {
                machine.key_down(key);
            }
            let mut block = [0.0f32; 735];
            for _ in 0..frames {
                machine.run_frame();
                machine.mix_audio(&mut block);
                for sample in block {
                    *peak = peak.max(sample.abs());
                }
            }
            machine.key_up();
        };
        run(&mut machine, &mut peak, None, boot);
        for &(key, frames) in keys {
            run(&mut machine, &mut peak, Some(key), 10);
            run(&mut machine, &mut peak, None, frames - 10);
        }
        assert_eq!(machine.board_9588().unwrap().audio_dma_samples(), 0);
        // 游戏设置 → 音效开关 → 开 → 确定. The release NAND ships with
        // Thunder's sound switch off, so nothing reaches the AIC until the
        // dialog applies it; doing so starts the menu music.
        for (key, frames) in [(Down, 30), (Enter, 60), (Down, 30), (Left, 50), (Enter, 50)] {
            run(&mut machine, &mut peak, Some(key), 10);
            run(&mut machine, &mut peak, None, frames - 10);
        }
        run(&mut machine, &mut peak, None, 300);

        let board = machine.board_9588().unwrap();
        let frames = board.audio_frames();
        let dma = board.audio_dma_samples();
        let underruns = board.audio_underruns();
        eprintln!("[audio] frames={frames} dma={dma} underruns={underruns} peak={peak}");
        assert!(frames > 0, "AIC produced no frames");
        assert!(dma > 0, "DMA never fed the AIC TX FIFO");
        assert_eq!(underruns, 0, "AIC ran dry while the music played");
        assert!(peak > 0.01, "AIC output stayed silent");
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and the 9588 NAND with 雷霆战机"]
    fn touch_opens_and_closes_the_thunder_settings_dialog() {
        use BbkKey::*;
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut machine = Machine::new_9588(crate::firmware::load_9588(&root).unwrap()).unwrap();
        assert!(machine.model().has_touch());
        let run = |machine: &mut Machine, frames: usize| {
            for _ in 0..frames {
                machine.run_frame();
            }
        };
        run(&mut machine, 850);
        // 玩游戏 → 雷霆战机 payment prompt → Thunder menu.
        for (key, frames) in [
            (Left, 30),
            (Left, 30),
            (Left, 30),
            (Enter, 80),
            (Enter, 230),
        ] {
            machine.key_down(key);
            run(&mut machine, 10);
            machine.key_up();
            run(&mut machine, frames - 10);
        }
        // A pixel inside the settings dialog that the menu photo never shows.
        let probe = (30, 200);
        let menu = machine.frame();
        let menu_pixel = menu.rgb(probe.0, probe.1);
        assert!(menu_pixel.is_some());

        // Touch 游戏设置.
        machine.set_touch(Some((150, 205)));
        run(&mut machine, 15);
        machine.set_touch(None);
        run(&mut machine, 15);
        let dialog = machine.frame();
        assert_ne!(
            dialog.rgb(probe.0, probe.1),
            menu_pixel,
            "touching 游戏设置 must open the settings dialog"
        );

        // Select sound on, then confirm with the pen.
        machine.set_touch(Some((151, 154)));
        run(&mut machine, 15);
        machine.set_touch(None);
        run(&mut machine, 15);
        machine.set_touch(Some((120, 217)));
        run(&mut machine, 15);
        machine.set_touch(None);
        run(&mut machine, 15);
        // The firmware initializes playback before returning to the menu.
        let mut peak = 0.0_f32;
        for _ in 0..300 {
            machine.run_frame();
            let mut block = [0.0; 735];
            machine.mix_audio(&mut block);
            for sample in block {
                peak = peak.max(sample.abs());
            }
        }
        assert!(peak > 0.01, "touch did not enable sound");
        let closed = machine.frame();
        assert_eq!(
            closed.rgb(probe.0, probe.1),
            menu_pixel,
            "touching 确定 must close the dialog back to the menu"
        );
        assert!(machine.board_9588().unwrap().cpu.faults.is_empty());
    }

    #[test]
    fn rolling_directions_release_their_own_panel_contacts() {
        let mut machine =
            Machine::new_9588(crate::bbk9588::boot::tests::synthetic_image()).unwrap();
        let held = |m: &Machine, key: Key9588| {
            let (port, mask) = key.wiring();
            m.board_9588().unwrap().soc.borrow().gpio_snapshot()[port].0 & mask == 0
        };
        machine.key_down(BbkKey::Right);
        machine.key_down(BbkKey::Left);
        machine.key_up_code(Key9588::Right.code());
        assert!(!held(&machine, Key9588::Right));
        assert!(held(&machine, Key9588::Left));
        machine.key_down(BbkKey::Enter);
        machine.key_up();
        assert!(!held(&machine, Key9588::Ok));
        assert!(!held(&machine, Key9588::Left));

        machine.set_panel_keyboard(BbkKey::Left, true);
        machine.set_panel_keyboard(BbkKey::Right, true);
        machine.set_panel_keyboard(BbkKey::Left, false);
        assert!(!held(&machine, Key9588::Left));
        assert!(held(&machine, Key9588::Right));
        machine.key_down(BbkKey::Right);
        machine.set_panel_keyboard(BbkKey::Right, false);
        assert!(held(&machine, Key9588::Right));
        machine.key_up();
        assert!(!held(&machine, Key9588::Right));
    }
    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR with both point-reading firmwares and settings"]
    fn pointread_subframe_taps_reach_firmware_volume_controls() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        for t800 in [true, false] {
            let (mut m, volume) = if t800 {
                (
                    Machine::new_t800(crate::firmware::calibrated_reader(
                        &root,
                        &crate::model::MODEL_T800,
                    ))
                    .unwrap(),
                    0x896280 + 0x1bc,
                )
            } else {
                (
                    Machine::new_t900(crate::firmware::calibrated_reader(
                        &root,
                        &crate::model::MODEL_T900,
                    ))
                    .unwrap(),
                    0xa712a0 + 0x1b4,
                )
            };
            let mut pcm = Vec::new();
            for _ in 0..1200 {
                m.run_frame();
                pcm.clear();
                m.take_audio(&mut pcm);
            }
            let before = m.board_9588().unwrap().bus.ram[volume];
            // The T800 stores attenuation, the T900 stores gain.
            let code = match (t800, before == 0) {
                (true, true) | (false, false) => 4,
                (true, false) => 3,
                (false, true) => 0,
            };
            m.set_pointread_pointer(Some(code));
            m.set_pointread_pointer(None);
            for _ in 0..40 {
                m.run_frame();
            }
            assert_ne!(
                m.board_9588().unwrap().bus.ram[volume],
                before,
                "{}",
                m.model().id
            );
        }
    }

    #[test]
    fn pointread_machines_route_panel_keys_and_touch() {
        use crate::bbk9588::hle::PointReadFirmware;
        use crate::bbk9588::soc::{sadc, SADC_BASE};
        let firmware = || PointReadFirmware::for_test(vec![0; 16], vec![0; 16], vec![0; 16]);
        let test_machine = |board| Machine {
            board: Board::Jz9588(Box::new(Bbk9588::new_pointread_for_test(board, firmware()))),
            pressed_7980: None,
            panel: PanelKeys::default(),
        };

        let mut m = test_machine(crate::bbk9588::soc::Board::ModelT800);
        assert_eq!(m.model().id, "T800");
        let soc = m.board_9588().unwrap().soc.clone();
        m.key_down(BbkKey::Enter);
        assert_eq!(soc.borrow().pca9555_state & 1, 0, "Ok is expander bit 0");
        m.key_up();
        assert_eq!(soc.borrow().pca9555_state & 1, 1);

        soc.borrow_mut().write_at(SADC_BASE, sadc::ENABLE, 1, 4);
        m.set_touch(Some((120, 160)));
        soc.borrow_mut().advance(8000);
        assert!(soc.borrow().touch_down);
        let xy = soc.borrow_mut().read_at(SADC_BASE, sadc::TOUCH, 4);
        let (x, y) = (xy & 0xfff, (xy >> 16) & 0xfff);
        assert_eq!((x, y), (3940 - 120 * 3700 / 240, 50 + 160 * 3260 / 320));
        assert_ne!(soc.borrow().irq & (1 << 12), 0, "T800 SADC is IRQ 12");
        m.set_touch(None);
        for _ in 0..5 {
            soc.borrow_mut().write_at(SADC_BASE, sadc::STATE, 1, 0x1f);
            soc.borrow_mut().advance(8000);
        }
        assert!(!soc.borrow().touch_down);

        let mut m = test_machine(crate::bbk9588::soc::Board::ModelT900);
        assert_eq!(m.model().id, "T900");
        let soc = m.board_9588().unwrap().soc.clone();
        m.set_panel_keyboard(BbkKey::Up, true);
        m.set_pointread_pad(4, BbkKey::Up, true);
        m.set_pointread_pointer(Some(0));
        m.set_panel_keyboard(BbkKey::Up, false);
        m.set_pointread_pointer(None);
        for _ in 0..8 {
            m.set_pointread_pad(4, BbkKey::Up, true);
            m.run_frame();
        }
        assert_eq!(soc.borrow().key_matrix_state & 1, 0);
        m.set_pointread_pad(4, BbkKey::Up, false);
        assert_eq!(soc.borrow().key_matrix_state & 1, 1);
        m.set_pointread_pad(2, BbkKey::Key2, true);
        m.set_pointread_pad(2, BbkKey::Key2, false);
        for _ in 0..7 {
            assert_eq!(soc.borrow().key_matrix_state & (1 << 10), 0);
            m.run_frame();
        }
        assert_ne!(soc.borrow().key_matrix_state & (1 << 10), 0);
        m.key_down(BbkKey::Up);
        assert_eq!(
            soc.borrow().key_matrix_state & 1,
            0,
            "Up is matrix contact 0"
        );
        m.key_up();
        assert_eq!(soc.borrow().key_matrix_state & 1, 1);

        soc.borrow_mut().write_at(SADC_BASE, sadc::ENABLE, 1, 4);
        m.set_touch(Some((160, 120)));
        soc.borrow_mut().advance(8000);
        assert!(soc.borrow().touch_down);
        let xy = soc.borrow_mut().read_at(SADC_BASE, sadc::TOUCH, 4);
        let (x, y) = (xy & 0xfff, (xy >> 16) & 0xfff);
        assert_eq!((x, y), (302 + 120 * 3250 / 220, 3907 - 160 * 3200 / 300));
        assert_ne!(soc.borrow().irq & (1 << 18), 0, "T900 SADC is IRQ 18");
    }

    #[test]
    fn pointread_machine_forwards_board_clicks_audio_and_power() {
        use crate::bbk9588::hle::PointReadFirmware;
        let firmware = || PointReadFirmware::for_test(vec![0; 16], vec![0; 16], vec![0; 16]);
        let test_machine = |board| Machine {
            board: Board::Jz9588(Box::new(Bbk9588::new_pointread_for_test(board, firmware()))),
            pressed_7980: None,
            panel: PanelKeys::default(),
        };

        let mut m = test_machine(crate::bbk9588::soc::Board::ModelT800);
        // Audio starts silent but reports the codec format.
        let mut pcm = Vec::new();
        assert_eq!(m.take_audio(&mut pcm), Some((22050, 2)));
        assert!(pcm.is_empty());
        assert!(!m.is_powered_off());
        // A board click is forwarded; the message itself is covered by the
        // point-reading firmware tests.
        m.point_board(10, 20);

        // The power key is a hold on the power pin, released by key_up.
        let soc = m.board_9588().unwrap().soc.clone();
        let power = || soc.borrow().gpio_snapshot()[3].0 & (1 << 29);
        assert_eq!(m.key_code(BbkKey::OnOff), Some(POINTREAD_POWER_KEY));
        assert_eq!(power(), 1 << 29);
        m.key_down(BbkKey::OnOff);
        assert_eq!(power(), 0);
        m.key_up();
        assert_eq!(power(), 1 << 29);

        // Panel key codes route through the same hold/release pair.
        assert_eq!(m.key_code(BbkKey::Enter), Some(0x00));
        m.key_down_code(0x00);
        assert_eq!(soc.borrow().pca9555_state & 1, 0);
        m.key_up_code(0x00);
        assert_eq!(soc.borrow().pca9555_state & 1, 1);
    }
}
