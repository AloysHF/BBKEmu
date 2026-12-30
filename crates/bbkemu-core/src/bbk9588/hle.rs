//! High-level hooks for the JZ4740 point-reading boards (T800/T900).
//!
//! These firmwares keep their book volumes in raw FAT16 sector images and
//! reach them through a small flash-translation layer. Rather than modelling
//! the NAND chip, the board traps a fixed set of kernel entry points by PC —
//! the guest image is never modified — and services them here: block reads and
//! writes go to copy-on-write disk overlays, the settings block goes to
//! `sysinfo.bin`, and the media overlays are loaded straight into SDRAM.
//!
//! Most traps return to `ra`. Inlined loops and codec calls resume at
//! the next guest instruction after the accelerated work.

mod graphics;
mod media;
pub use graphics::Accelerator;

use std::collections::{BTreeMap, VecDeque};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use super::bus::RAM_SIZE;
use super::machine::Machine;

/// Kernel entry points that are serviced by the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hook {
    Printf,
    Udelay,
    NandInit,
    NandOpen,
    NandTotal,
    NandRead,
    NandWrite,
    NandFlush,
    SysInfoRead,
    SysInfoWrite,
    LoadAvi,
    LoadFlash,
    OverlayGetKey,
    IdleWait,
    Accelerate(Accelerator),
}

/// T800 trap table, sorted by address for binary search.
pub const T800_HOOKS: &[(u32, Hook)] = &[
    (0x8000_43a0, Hook::Udelay),
    (0x8000_5500, Hook::Accelerate(Accelerator::Priority)),
    (0x8000_5fdc, Hook::Printf),
    (0x8000_6f68, Hook::Accelerate(Accelerator::Fill)),
    (0x8000_6fbc, Hook::Accelerate(Accelerator::Copy)),
    (0x8001_1404, Hook::Accelerate(Accelerator::CalibrationWait)),
    (0x8001_16f8, Hook::Accelerate(Accelerator::CalibrationWait)),
    (0x8001_19c4, Hook::Accelerate(Accelerator::CalibrationWait)),
    (0x8001_1c98, Hook::Accelerate(Accelerator::CalibrationWait)),
    (0x8005_c098, Hook::LoadAvi),
    (0x8005_c1d8, Hook::LoadFlash),
    (0x800e_6e60, Hook::OverlayGetKey),
    (0x8014_3c2c, Hook::Accelerate(Accelerator::Rgb565)),
    (0x8019_2fd8, Hook::Accelerate(Accelerator::Jpeg)),
    (0x801a_cbd8, Hook::Accelerate(Accelerator::SolidRow)),
    (0x801a_cc5c, Hook::Accelerate(Accelerator::BitmapRow)),
    (0x801a_d684, Hook::Accelerate(Accelerator::PortraitRow)),
    (0x801b_b5cc, Hook::SysInfoRead),
    (0x801b_b6e0, Hook::SysInfoWrite),
    (0x801c_3810, Hook::NandRead),
    (0x801c_39ac, Hook::NandWrite),
    (0x801c_3b94, Hook::NandInit),
    (0x801c_3be8, Hook::NandOpen),
    (0x801c_3bf0, Hook::NandTotal),
    (0x801e_0db0, Hook::Accelerate(Accelerator::AudioWait)),
    (0x801e_acac, Hook::Accelerate(Accelerator::Move)),
];

/// T900 trap table, sorted by address for binary search.
pub const T900_HOOKS: &[(u32, Hook)] = &[
    (0x8000_4608, Hook::Udelay),
    (0x8000_586c, Hook::Accelerate(Accelerator::Priority)),
    (0x8000_78c4, Hook::Printf),
    (0x8000_78d8, Hook::Printf),
    (0x8000_78ec, Hook::Printf),
    (0x8000_9058, Hook::Accelerate(Accelerator::Fill)),
    (0x8000_9080, Hook::Accelerate(Accelerator::Copy)),
    (0x8000_9770, Hook::IdleWait),
    (0x8001_daac, Hook::SysInfoRead),
    (0x8001_dc50, Hook::SysInfoWrite),
    (0x8007_6e60, Hook::Accelerate(Accelerator::Png)),
    (0x8007_6f88, Hook::Accelerate(Accelerator::Rgba565)),
    (0x800b_1930, Hook::LoadAvi),
    (0x800b_1a38, Hook::LoadFlash),
    (0x8013_d9f8, Hook::Accelerate(Accelerator::Rgb565)),
    (0x8014_1848, Hook::Accelerate(Accelerator::Jpeg)),
    (0x8018_73ac, Hook::Accelerate(Accelerator::AlphaRow)),
    (0x8018_7518, Hook::Accelerate(Accelerator::KeyedRow)),
    (0x8018_7cc8, Hook::Accelerate(Accelerator::SolidRow)),
    (0x8018_7d4c, Hook::Accelerate(Accelerator::BitmapRow)),
    (0x8018_874c, Hook::Accelerate(Accelerator::LandscapeRow)),
    (0x8019_ab04, Hook::Accelerate(Accelerator::Copy)),
    (0x801a_7550, Hook::NandInit),
    (0x801a_773c, Hook::NandTotal),
    (0x801a_77f4, Hook::NandRead),
    (0x801a_7d20, Hook::NandWrite),
    (0x801a_8060, Hook::NandWrite),
    (0x801a_85c8, Hook::NandOpen),
    (0x801a_85d0, Hook::NandFlush),
    (0x801a_86f4, Hook::NandFlush),
    (0x801a_8d80, Hook::NandFlush),
    (0x801d_d9fc, Hook::Accelerate(Accelerator::Move)),
];

/// The four book volumes the firmware mounts.
pub const DISK_NAMES: [&str; 4] = ["disk_a.img", "disk_res.img", "disk_hide.img", "disk_3.img"];

/// Where a disk's unmodified contents come from.
enum DiskBase {
    Memory(Vec<u8>),
    File(PathBuf),
}

/// A sector-addressed virtual disk with copy-on-write persistence.
///
/// Reads come from the original image (or zeroes); writes never touch it.
/// Writes go to the attached overlay or stay in memory for unsaved sessions.
pub struct VirtualDisk {
    base: Option<DiskBase>,
    overlay: Option<(File, File)>,
    dirty: BTreeMap<u64, [u8; 512]>,
    base_sectors: u64,
    overlay_sectors: u64,
}

impl VirtualDisk {
    /// A blank disk with no backing file.
    pub fn empty() -> Self {
        Self {
            base: None,
            overlay: None,
            dirty: BTreeMap::new(),
            base_sectors: 0,
            overlay_sectors: 0,
        }
    }

    /// A disk backed by an in-memory image, for tests and small fixtures.
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        let base_sectors = (bytes.len() / 512) as u64;
        Self {
            base: Some(DiskBase::Memory(bytes)),
            overlay: None,
            dirty: BTreeMap::new(),
            base_sectors,
            overlay_sectors: 0,
        }
    }

    /// A disk backed by an existing image file. The file is opened lazily.
    pub fn from_file(path: &Path) -> Self {
        let base_sectors = std::fs::metadata(path).map(|m| m.len() / 512).unwrap_or(0);
        Self {
            base: Some(DiskBase::File(path.to_path_buf())),
            overlay: None,
            dirty: BTreeMap::new(),
            base_sectors,
            overlay_sectors: 0,
        }
    }

    /// Attach (or create) a copy-on-write overlay file.
    pub fn with_overlay(mut self, path: &Path) -> std::io::Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let open = |p: &Path| {
            OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(p)
        };
        let file = open(path)?;
        self.overlay_sectors = file.metadata()?.len() / 512;
        // One byte per sector distinguishes a written zero block from a hole.
        // An empty overlay starts with an empty map: `truncate(true)` drops a
        // stale map left behind by an earlier session through O_TRUNC.
        // `File::set_len` would do the same but pulls in `ftruncate64` on
        // Linux, which the Switch newlib does not provide.
        let map = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(self.overlay_sectors == 0)
            .open(path.with_added_extension("map"))?;
        self.overlay = Some((file, map));
        Ok(self)
    }

    /// Number of 512-byte sectors, never less than `minimum`.
    pub fn total_sectors(&self, minimum: u64) -> u64 {
        let last_dirty = self.dirty.keys().next_back().map_or(0, |lba| lba + 1);
        minimum
            .max(self.base_sectors)
            .max(self.overlay_sectors)
            .max(last_dirty)
    }

    fn read_base(&mut self, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        match &mut self.base {
            Some(DiskBase::Memory(bytes)) => {
                if offset < bytes.len() as u64 {
                    let start = offset as usize;
                    let n = buf.len().min(bytes.len() - start);
                    buf[..n].copy_from_slice(&bytes[start..start + n]);
                }
            }
            Some(DiskBase::File(path)) => {
                let size = (self.base_sectors * 512)
                    .saturating_sub(offset)
                    .min(buf.len() as u64);
                if size != 0 {
                    let mut file = File::open(&*path)?;
                    file.seek(SeekFrom::Start(offset))?;
                    file.read_exact(&mut buf[..size as usize])?;
                }
            }
            None => {}
        }
        Ok(())
    }

    /// Read `count` sectors starting at `lba`. The buffer must be
    /// `count * 512` bytes; sectors past the end of the disk read as zero.
    pub fn read_sectors(&mut self, lba: u64, buf: &mut [u8]) {
        if let Err(error) = self.try_read_sectors(lba, buf) {
            log::warn!("Failed to read sector {lba}: {error}");
        }
    }

    /// Propagate I/O failures when managing files outside the emulator.
    pub fn try_read_sectors(&mut self, lba: u64, buf: &mut [u8]) -> std::io::Result<()> {
        buf.fill(0);
        let offset = lba.saturating_mul(512);
        let len = buf.len();
        self.read_base(offset, buf)?;
        if let Some((file, map)) = self.overlay.as_mut() {
            let n = self
                .overlay_sectors
                .saturating_sub(lba)
                .min((len / 512) as u64) as usize;
            if n == 0 {
                return Ok(());
            }
            let mut data = vec![0; n * 512];
            let mut written = vec![0; n];
            {
                file.seek(SeekFrom::Start(offset))?;
                file.read_exact(&mut data)?;
                map.seek(SeekFrom::Start(lba))?;
                let marks = map.metadata()?.len().saturating_sub(lba).min(n as u64) as usize;
                map.read_exact(&mut written[..marks])?;
            }
            for ((base, sector), mark) in buf
                .as_chunks_mut::<512>()
                .0
                .iter_mut()
                .zip(data.as_chunks::<512>().0.iter())
                .zip(written)
            {
                // Older saves have no map. Only nonzero sectors are unambiguous.
                if mark == 1 || sector.iter().any(|&b| b != 0) {
                    base.copy_from_slice(sector);
                }
            }
            return Ok(());
        }
        let count = len / 512;
        for i in 0..count {
            if let Some(sector) = self.dirty.get(&(lba + i as u64)) {
                buf[i * 512..(i + 1) * 512].copy_from_slice(sector);
            }
        }
        Ok(())
    }

    /// Write `data` (a whole number of sectors) starting at `lba`.
    pub fn write_sectors(&mut self, lba: u64, data: &[u8]) -> std::io::Result<()> {
        let count = data.len() / 512;
        if let Some((file, map)) = self.overlay.as_mut() {
            file.seek(SeekFrom::Start(lba.saturating_mul(512)))?;
            file.write_all(&data[..count * 512])?;
            map.seek(SeekFrom::Start(lba))?;
            map.write_all(&vec![1; count])?;
            self.overlay_sectors = self.overlay_sectors.max(lba + count as u64);
        } else {
            for (i, sector) in data.as_chunks::<512>().0.iter().enumerate() {
                self.dirty.insert(lba + i as u64, *sector);
            }
        }
        Ok(())
    }
}

/// Firmware inputs for one point-reading board.
pub struct PointReadFirmware {
    pub kernel: Vec<u8>,
    pub mplayer: Vec<u8>,
    pub engine: Vec<u8>,
    pub sysinfo: Option<Vec<u8>>,
    /// Where settings writes are persisted; `None` keeps them in memory.
    pub sysinfo_path: Option<PathBuf>,
    pub disks: [VirtualDisk; 4],
}

impl PointReadFirmware {
    /// A fixture with empty disks and overlays, for tests.
    pub fn for_test(kernel: Vec<u8>, mplayer: Vec<u8>, engine: Vec<u8>) -> Self {
        Self {
            kernel,
            mplayer,
            engine,
            sysinfo: None,
            sysinfo_path: None,
            disks: [
                VirtualDisk::empty(),
                VirtualDisk::empty(),
                VirtualDisk::empty(),
                VirtualDisk::empty(),
            ],
        }
    }
}

/// Runtime state of the trap layer.
pub struct HleState {
    pub mplayer: Vec<u8>,
    pub engine: Vec<u8>,
    pub disks: [VirtualDisk; 4],
    pub sysinfo: Option<Vec<u8>>,
    pub sysinfo_path: Option<PathBuf>,
    pub(super) kernel: Vec<u8>,
    media: media::Overlay,
    /// Keys queued for the media overlay's key hook.
    pub key_queue: VecDeque<u32>,
    /// Text the firmware printed through the printf trap.
    pub printf_log: String,
    pub hook_calls: u64,
    pub(super) next_save: u64,
    pub(super) panel_target: Option<(u64, u32, u32)>,
    pub(super) mic_until: u64,
    pub(super) mic: Option<crate::audio::PcmResampler>,
    pub(super) capture: Vec<(super::dmac::DmaJob, u32, bool)>,
}

#[inline]
pub(super) fn hook_candidate(pc: u32) -> bool {
    const FILTER: [bool; 4096] = {
        let mut bits = [false; 4096];
        let tables = [T800_HOOKS, T900_HOOKS];
        let mut i = 0;
        while i < tables.len() {
            let mut j = 0;
            while j < tables[i].len() {
                bits[(tables[i][j].0 as usize >> 2) & 4095] = true;
                j += 1;
            }
            i += 1;
        }
        let mut j = 0;
        while j < media::ENTRIES.len() {
            bits[(media::ENTRIES[j].0 as usize >> 2) & 4095] = true;
            j += 1;
        }
        bits
    };
    FILTER[(pc as usize >> 2) & 4095]
}

impl HleState {
    fn save_settings(&mut self, settings: Vec<u8>) -> bool {
        if let Some(path) = &self.sysinfo_path {
            let save = || -> std::io::Result<()> {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let tmp = path.with_extension("bin.tmp");
                std::fs::write(&tmp, &settings)?;
                std::fs::rename(tmp, path)
            };
            if let Err(error) = save() {
                log::warn!("Cannot save {}: {error}", path.display());
                return false;
            }
        }
        self.sysinfo = Some(settings);
        true
    }

    pub(super) fn reset_player(&mut self) {
        self.media = media::Overlay::Unknown;
        self.key_queue.clear();
        self.panel_target = None;
        self.capture.clear();
        self.mic = None;
        self.mic_until = 0;
    }

    pub fn new(firmware: PointReadFirmware) -> Self {
        Self {
            kernel: firmware.kernel,
            media: media::Overlay::Unknown,
            mplayer: firmware.mplayer,
            engine: firmware.engine,
            disks: firmware.disks,
            sysinfo: firmware.sysinfo,
            sysinfo_path: firmware.sysinfo_path,
            key_queue: VecDeque::new(),
            printf_log: String::new(),
            hook_calls: 0,
            next_save: 336_000_000,
            panel_target: None,
            mic_until: 0,
            mic: None,
            capture: Vec::new(),
        }
    }
}

/// Frontend shortcuts for the three printed T800 labels below the glass.
pub const T800_PHONETICS: u8 = 0xf0;
pub const T800_DICTIONARY: u8 = 0xf1;
pub const T800_GAME: u8 = 0xf2;

/// Physical address the media overlays are loaded to.
const OVERLAY_PHYS: u32 = 0x01c0_0020;

impl Machine {
    pub(super) fn save_live_settings(&mut self) {
        use super::soc::Board;
        let Some(state) = self.hle.as_mut() else {
            return;
        };
        let (base, signature, tag, pet, slot, size) = match self.soc.borrow().board {
            Board::ModelT800 => (0x896280, 0x550, b"EEBBK_T800", 0x8b2640, 0x340, 68),
            Board::ModelT900 => (0xa712a0, 0x490, b"EEBBK_T900", 0x6959a0, 0x3f8, 136),
            _ => return,
        };
        let ram = &self.bus.ram;
        let mut settings = ram[base..base + 2048].to_vec();
        if &settings[signature..signature + tag.len()] != tag {
            return;
        }
        // The pet has its own working copy while the firmware is running.
        let live = &ram[pet..pet + size];
        if live.iter().any(|&v| v != 0) {
            settings[slot..slot + size].copy_from_slice(live);
        }
        if state.sysinfo.as_ref() != Some(&settings) {
            state.save_settings(settings);
        }
    }

    /// Send a key code to the point-reading firmware: every press is queued
    /// for the media overlay's key hook, codes below 14 drive the hardware
    /// keypad, and higher codes arrive as GUI key messages.
    pub fn point_key(&mut self, code: u32, down: bool) {
        if self.soc.borrow().board == super::soc::Board::ModelT800 {
            let target = match u8::try_from(code) {
                Ok(T800_PHONETICS) => Some((0, 5)),
                Ok(T800_DICTIONARY) => Some((34, 45)),
                Ok(T800_GAME) => Some((47, 28)),
                _ => None,
            };
            if let Some((x, y)) = target {
                // The firmware interprets these cells as book text until
                // the panel has opened. Give it twelve display intervals.
                if down && self.post_gui_msg(0, 0x10, 0x9d, 0) {
                    self.post_gui_msg(0, 0x12, 0x9d, 0);
                    if let Some(state) = self.hle.as_mut() {
                        state.panel_target = Some((
                            self.steps + 12 * super::soc::Board::ModelT800.frame_cycles(),
                            x,
                            y,
                        ));
                    }
                }
                return;
            }
        }
        if let Some(state) = self.hle.as_mut().filter(|_| down) {
            state.panel_target = None;
            if state.key_queue.len() < 16 {
                state.key_queue.push_back(code);
            }
        }
        let board = self.soc.borrow().board;
        if code < 14 {
            match board {
                super::soc::Board::ModelT800 => {
                    self.soc.borrow_mut().set_expander_key(code as u8, down);
                }
                super::soc::Board::ModelT900 => {
                    self.soc.borrow_mut().set_t900_key(code, down);
                }
                _ => {}
            }
        } else if down {
            self.post_gui_msg(0, 0x0010, code, 0);
        } else {
            self.post_gui_msg(0, 0x0012, code, 0);
        }
    }

    /// Report a click on the electromagnetic point board as a board cell.
    pub fn point_board(&mut self, bx: u32, by: u32) {
        if let Some(state) = self.hle.as_mut() {
            state.panel_target = None;
        }
        let bx = bx.min(53);
        let by = by.min(71);
        let wp = (bx << 16) | (by & 0xffff);
        let board = self.soc.borrow().board;
        match board {
            super::soc::Board::ModelT800 => {
                let mut hwnd = self.ram_u32(0x0062_90f0);
                if hwnd == 0 {
                    hwnd = self.ram_u32(0x0062_90ec);
                }
                if hwnd == 0 {
                    hwnd = self.ram_u32(0x006c_5178);
                }
                self.post_gui_msg(hwnd, 0x0843, wp, 0);
            }
            super::soc::Board::ModelT900 => {
                let mut hwnd = self.ram_u32(0x0067_5554);
                if hwnd == 0 {
                    hwnd = self.ram_u32(0x0067_5550);
                }
                self.ram_write_u32(0x0067_5450, wp);
                self.post_gui_msg(hwnd, 0x07f0, wp, 0);
            }
            _ => {}
        }
    }

    fn ram_u32(&self, phys: usize) -> u32 {
        if phys + 4 > self.bus.ram.len() {
            return 0;
        }
        u32::from_le_bytes([
            self.bus.ram[phys],
            self.bus.ram[phys + 1],
            self.bus.ram[phys + 2],
            self.bus.ram[phys + 3],
        ])
    }

    fn ram_write_u32(&mut self, phys: usize, value: u32) {
        if phys + 4 <= self.bus.ram.len() {
            self.bus.ram[phys..phys + 4].copy_from_slice(&value.to_le_bytes());
        }
    }

    /// Push one 28-byte GUI message into the firmware's message queue.
    fn post_gui_msg(&mut self, hwnd: u32, msg: u32, wparam: u32, lparam: u32) -> bool {
        let board = self.soc.borrow().board;
        let queue = match board {
            super::soc::Board::ModelT800 => 0x008b_7af0usize,
            super::soc::Board::ModelT900 => 0x00a7_a7f0usize,
            _ => return false,
        };
        let pmsg = (self.ram_u32(queue + 0x10) & 0x1fff_ffff) as usize;
        let len = self.ram_u32(queue + 0x14);
        let readpos = self.ram_u32(queue + 0x18);
        let writepos = self.ram_u32(queue + 0x1c);
        if pmsg == 0 || len == 0 || len > 1024 || writepos >= len {
            return false;
        }
        if pmsg + (len as usize) * 28 > RAM_SIZE {
            return false;
        }
        let next_w = if writepos + 1 < len { writepos + 1 } else { 0 };
        if next_w == readpos {
            return false;
        }
        let slot = pmsg + writepos as usize * 28;
        self.ram_write_u32(slot, hwnd);
        self.ram_write_u32(slot + 4, msg);
        self.ram_write_u32(slot + 8, wparam);
        self.ram_write_u32(slot + 12, lparam);
        self.ram_write_u32(queue + 0x1c, next_w);
        let state = self.ram_u32(queue);
        self.ram_write_u32(queue, state | 0x4000_0000);
        true
    }

    #[inline]
    pub(super) fn try_hook(&mut self) -> Option<u64> {
        self.try_hook_until(u64::MAX)
    }

    #[inline]
    pub(super) fn try_hook_until(&mut self, budget: u64) -> Option<u64> {
        // Most instruction fetches miss. Reject them with one indexed load.
        let pc = self.cpu.pc;
        if self.hooks.is_empty() || !hook_candidate(pc) {
            return None;
        }
        self.dispatch_hook(pc, budget)
    }

    #[inline(never)]
    fn dispatch_hook(&mut self, pc: u32, budget: u64) -> Option<u64> {
        if pc >= 0x81c0_0020 {
            return self.media_hook(pc, budget);
        }
        let index = self
            .hooks
            .binary_search_by_key(&pc, |&(address, _)| address)
            .ok()?;
        match self.hooks[index].1 {
            Hook::Udelay
                if (1000..=50_000).contains(&self.cpu.gpr[4])
                    && self.soc.borrow().touch_down
                    && self.cpu.cp0.status() & 0x407 == 0x401 =>
            {
                // Leave the delay at its entry point across ADC interrupts.
                // The caller-saved argument counts the remaining microseconds.
                if self.cpu.cp0.interrupt_pending() {
                    return None;
                }
                let remaining = self.cpu.gpr[4];
                let available = budget.min(self.cpu.cp0.cycles_to_compare());
                let used = (available / 336).min(u64::from(remaining)) as u32;
                if used == remaining {
                    self.cpu.return_from_hook();
                } else {
                    self.cpu.gpr[4] = remaining - used;
                }
                Some(if used == 0 {
                    available.saturating_sub(1)
                } else {
                    u64::from(used) * 336 - 1
                })
            }
            Hook::Accelerate(op) => self.accelerate(op),
            hook => Some(self.call_hook(hook)),
        }
    }

    /// Service one trap and return the extra CPU cycles it consumed.
    pub(super) fn call_hook(&mut self, hook: Hook) -> u64 {
        let Some(mut state) = self.hle.take() else {
            return 0;
        };
        let cycles = self.run_hook(&mut state, hook);
        state.hook_calls += 1;
        self.hle = Some(state);
        self.cpu.return_from_hook();
        cycles
    }

    fn run_hook(&mut self, state: &mut HleState, hook: Hook) -> u64 {
        match hook {
            Hook::Printf => {
                let pointer = self.cpu.gpr[4];
                let text = self.read_guest_string(pointer);
                if !text.is_empty() {
                    log::debug!(target: "bbkemu::hle", "guest printf: {text}");
                    if state.printf_log.len() < 8192 {
                        state.printf_log.push_str(&text);
                    }
                }
                self.cpu.gpr[2] = 0;
                0
            }
            Hook::Udelay => {
                let usec = self.cpu.gpr[4].clamp(1, 1000);
                // The core runs at 336 MHz on these boards.
                u64::from(usec) * 336
            }
            Hook::NandInit => {
                // The T900 kernel expects its flash geometry block pre-filled.
                if self.soc.borrow().board == super::soc::Board::ModelT900 {
                    self.ram_write_u32(0x0060_a170, 512);
                    self.ram_write_u32(0x0060_a178, 0);
                    self.ram_write_u32(0x007a_100c, 0x10_0000);
                    self.ram_write_u32(0x007a_1014, 1024);
                }
                self.cpu.gpr[2] = 0;
                0
            }
            Hook::NandOpen | Hook::NandFlush => {
                self.cpu.gpr[2] = 0;
                0
            }
            Hook::NandTotal => {
                let device = (self.cpu.gpr[4] as usize).min(3);
                let minimum = match self.cpu.gpr[4] {
                    0 => 0x10_0000,
                    2 => 0x1_0000,
                    _ => 0x8_0000,
                };
                let sectors = state.disks[device].total_sectors(minimum);
                self.cpu.gpr[2] = sectors as u32;
                0
            }
            Hook::NandRead => {
                let device = (self.cpu.gpr[4] as usize).min(3);
                let lba = u64::from(self.cpu.gpr[5]);
                let count = self.cpu.gpr[6];
                let buffer = self.cpu.gpr[7];
                if count == 0 || count as usize > RAM_SIZE / 512 {
                    self.cpu.gpr[2] = u32::MAX;
                    return 0;
                }
                let bytes = count as usize * 512;
                let mut data = vec![0u8; bytes];
                state.disks[device].read_sectors(lba, &mut data);
                self.cpu.gpr[2] = if self.write_guest_bytes(buffer, &data) {
                    0
                } else {
                    u32::MAX
                };
                0
            }
            Hook::NandWrite => {
                let device = (self.cpu.gpr[4] as usize).min(3);
                let lba = u64::from(self.cpu.gpr[5]);
                let count = self.cpu.gpr[6];
                let buffer = self.cpu.gpr[7];
                if count == 0 || count as usize > RAM_SIZE / 512 {
                    self.cpu.gpr[2] = u32::MAX;
                    return 0;
                }
                let bytes = count as usize * 512;
                let mut data = vec![0u8; bytes];
                if !self.read_guest_bytes(buffer, &mut data) {
                    self.cpu.gpr[2] = u32::MAX;
                    return 0;
                }
                self.cpu.gpr[2] = match state.disks[device].write_sectors(lba, &data) {
                    Ok(()) => 0,
                    Err(e) => {
                        log::warn!("Failed to save disk {device} at sector {lba}: {e}");
                        u32::MAX
                    }
                };
                0
            }
            Hook::SysInfoRead => {
                let buffer = self.cpu.gpr[4];
                let ok = match state.sysinfo.as_ref() {
                    Some(settings) if settings.len() >= 2048 => {
                        self.write_guest_bytes(buffer, &settings[..2048])
                    }
                    None if self.soc.borrow().board == super::soc::Board::ModelT900 => {
                        // An uninitialized settings block otherwise boots muted.
                        let mut defaults = [0; 2048];
                        defaults[0x1b4] = 9;
                        self.write_guest_bytes(buffer, &defaults)
                    }
                    _ => false,
                };
                self.cpu.gpr[2] = if ok { 0 } else { u32::MAX };
                0
            }
            Hook::SysInfoWrite => {
                let buffer = self.cpu.gpr[4];
                let mut settings = vec![0u8; 2048];
                if self.read_guest_bytes(buffer, &mut settings) {
                    self.cpu.gpr[2] = if state.save_settings(settings) {
                        0
                    } else {
                        u32::MAX
                    };
                } else {
                    self.cpu.gpr[2] = u32::MAX;
                }
                0
            }
            Hook::LoadAvi | Hook::LoadFlash => {
                state.key_queue.clear();
                state.media = media::Overlay::Unknown;
                let image = if hook == Hook::LoadAvi {
                    &state.mplayer
                } else {
                    &state.engine
                };
                let ok =
                    !image.is_empty() && (OVERLAY_PHYS as usize) + image.len() <= RAM_SIZE && {
                        if self.soc.borrow().board == super::soc::Board::ModelT900 {
                            state.media = media::Overlay::identify(image);
                        }
                        let start = OVERLAY_PHYS as usize;
                        self.bus.ram[start..start + image.len()].copy_from_slice(image);
                        true
                    };
                self.cpu.gpr[2] = if ok { 0 } else { u32::MAX };
                0
            }
            Hook::OverlayGetKey => {
                if let Some(key) = state.key_queue.pop_front() {
                    let out = self.cpu.gpr[4];
                    if out != 0 {
                        self.write_guest_u32(out, key);
                    }
                    self.cpu.gpr[2] = key;
                } else {
                    self.cpu.gpr[2] = 0;
                }
                0
            }
            Hook::Accelerate(_) => unreachable!("accelerators are dispatched separately"),
            Hook::IdleWait => {
                // Mirror the kernel's user-mode idle hint: if nothing is
                // pending or enabled, park the core until an interrupt.
                let status = self.cpu.cp0.status();
                let cause = self.cpu.cp0.cause();
                if status & 7 == 1 && (cause & status & 0xff00) == 0 {
                    self.cpu.cp0.waiting = true;
                }
                0
            }
        }
    }

    fn guest_ram_offset(va: u32) -> Option<usize> {
        // Buffers are passed as KSEG0/KSEG1 pointers.
        if (0x8000_0000..0xc000_0000).contains(&va) {
            Some((va & 0x1fff_ffff) as usize)
        } else {
            None
        }
    }

    fn read_guest_bytes(&self, va: u32, out: &mut [u8]) -> bool {
        let Some(offset) = Self::guest_ram_offset(va) else {
            return false;
        };
        if offset + out.len() <= RAM_SIZE {
            out.copy_from_slice(&self.bus.ram[offset..offset + out.len()]);
            return true;
        }
        if offset >= RAM_SIZE {
            return false;
        }
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = self.bus.ram[(offset + i) & (RAM_SIZE - 1)];
        }
        true
    }

    fn write_guest_bytes(&mut self, va: u32, data: &[u8]) -> bool {
        let Some(offset) = Self::guest_ram_offset(va) else {
            return false;
        };
        if offset + data.len() <= RAM_SIZE {
            self.bus.ram[offset..offset + data.len()].copy_from_slice(data);
            return true;
        }
        if offset >= RAM_SIZE {
            return false;
        }
        for (i, &byte) in data.iter().enumerate() {
            self.bus.ram[(offset + i) & (RAM_SIZE - 1)] = byte;
        }
        true
    }

    fn write_guest_u32(&mut self, va: u32, value: u32) {
        let _ = self.write_guest_bytes(va, &value.to_le_bytes());
    }

    fn read_guest_string(&self, va: u32) -> String {
        let Some(offset) = Self::guest_ram_offset(va) else {
            return String::new();
        };
        let mut bytes = Vec::new();
        for i in 0..1024usize {
            let byte = self.bus.ram[(offset + i) & (RAM_SIZE - 1)];
            if byte == 0 {
                break;
            }
            bytes.push(byte);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// Standard CRC-32 (IEEE), used to recognise the supported kernel builds.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::super::soc::Board;
    use super::*;

    fn machine_with(board: Board) -> Machine {
        let mut firmware = PointReadFirmware::for_test(vec![0; 16], vec![0xaa; 64], vec![0xbb; 64]);
        firmware.disks[0] = VirtualDisk::from_bytes(vec![0x11; 1024]);
        firmware.sysinfo = Some(vec![0x22; 2048]);
        Machine::new_pointread_for_test(board, firmware)
    }

    fn call(machine: &mut Machine, hook: Hook, args: [u32; 4]) -> u64 {
        let address = machine
            .hooks
            .iter()
            .find(|&&(_, h)| h == hook)
            .map(|&(a, _)| a)
            .expect("hook present");
        machine.cpu.gpr[4..8].copy_from_slice(&args);
        machine.cpu.gpr[31] = 0x8001_0000;
        machine.cpu.pc = address;
        let before = machine.steps;
        machine.step();
        assert_eq!(machine.cpu.pc, 0x8001_0000, "trap returns to ra");
        machine.steps - before - 1
    }

    #[test]
    fn t900_png_icon_preserves_alpha_and_the_next_resource() {
        use image::ImageEncoder;
        let mut m = machine_with(Board::ModelT900);
        let rgba = [255, 0, 0, 42, 0, 255, 0, 255];
        let mut data = vec![0; 510];
        image::codecs::png::PngEncoder::new(&mut data)
            .write_image(&rgba, 2, 1, image::ExtendedColorType::Rgba8)
            .unwrap();
        let next = data.len() as u32;
        data.extend_from_slice(&[1; 10]);
        let cursor = data.windows(4).position(|s| s == b"IDAT").unwrap() as u32 + 4;
        m.ram_write_u32(0xbd640c, cursor);
        m.ram_write_u32(0xbd6410, 17);
        m.ram_write_u32(0xbd6414, data.len() as u32 - 17);
        m.hle.as_mut().unwrap().disks[3] = VirtualDisk::from_bytes(data);
        m.cpu.pc = 0x8007_6e60;
        m.cpu.gpr[16] = 8;
        m.cpu.gpr[18] = 0x8000_6000;
        m.cpu.gpr[20] = 0x8000_6004;
        m.cpu.gpr[21] = 0x8000_6008;
        m.cpu.gpr[22] = 0x8000_7000;
        m.ram_write_u32(0x6000, 1);
        m.ram_write_u32(0x6004, 2);
        m.ram_write_u32(0x6008, 4);
        assert_eq!(m.try_hook(), Some(2));
        assert_eq!(m.cpu.pc, 0x8007_6e74);
        assert_eq!(&m.bus.ram[0xbd640c..0xbd6410], &next.to_le_bytes());
        assert_eq!(&m.bus.ram[0x7000..0x7008], &rgba);
        m.cpu.pc = 0x8007_6f88;
        m.cpu.gpr[16] = 2;
        m.cpu.gpr[18] = 1;
        m.cpu.gpr[2] = 0x8000_8000;
        assert_eq!(m.try_hook(), Some(2));
        assert_eq!(m.cpu.pc, 0x8007_7020);
        assert_eq!(m.cpu.gpr[9], 0x8000_8000);
        assert_eq!(&m.bus.ram[0x8000..0x8006], &[0, 248, 42, 224, 7, 255]);
    }

    #[test]
    fn bitmap_row_honours_pitch_colour_key_and_overlap() {
        let mut m = machine_with(Board::ModelT900);
        m.ram_write_u32(0x6000 + 24, 16);
        m.ram_write_u32(0x6000 + 0x44, 0x8000_7000);
        m.ram_write_u32(0x6000 + 0x48, 0x1234);
        m.ram_write_u32(0x6000 + 0x4c, 1);
        m.bus.load_phys(0x8000, &[1, 2, 0x34, 0x12, 3, 4]);
        m.bus.ram[0x7000..0x7020].fill(0xff);
        m.cpu.gpr[29] = 0x8000_9000;
        m.ram_write_u32(0x9010, 0x8000_8000);
        let args = [0x8000_6000, 1, 1, 3];
        call(&mut m, Hook::Accelerate(Accelerator::BitmapRow), args);
        assert_eq!(
            &m.bus.ram[0x7011..0x7019],
            &[255, 1, 2, 255, 255, 3, 4, 255]
        );
        m.ram_write_u32(0x9010, 0xa000_7010);
        m.cpu.pc = 0x8018_7d4c;
        assert_eq!(m.try_hook(), None);
        assert_eq!(
            &m.bus.ram[0x7011..0x7019],
            &[255, 1, 2, 255, 255, 3, 4, 255]
        );
    }

    #[test]
    fn t800_audio_wait_rechecks_the_flag_after_an_interrupt() {
        use crate::bbk9588::cp0::reg;
        let mut m = machine_with(Board::ModelT800);
        m.cpu.pc = 0x801e_0db0;
        m.cpu.gpr[16] = 2;
        m.cpu.cp0.write(reg::STATUS, 0x401);
        m.run(10_000);
        assert_eq!(m.cpu.pc, 0x801e_0db0);
        assert!(m.cpu.cp0.wait_blocks());
        m.cpu.cp0.set_irq(10);
        m.step();
        assert_eq!(m.cpu.cp0.epc(), 0x801e_0db0);
        m.cpu.pc = m.cpu.cp0.eret();
        m.bus.ram[0x82_bd33] = 2;
        assert_eq!(m.try_hook(), None);
        assert!(!m.cpu.cp0.waiting);
    }

    #[test]
    fn crc32_matches_the_standard_check_vector() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn hook_tables_are_sorted_for_binary_search() {
        for table in [T800_HOOKS, T900_HOOKS] {
            assert!(table.windows(2).all(|pair| pair[0].0 < pair[1].0));
        }
    }

    #[test]
    fn virtual_disk_writes_never_touch_the_base_image() {
        let mut disk = VirtualDisk::from_bytes(vec![0x11; 1024]);
        assert_eq!(disk.total_sectors(0x100), 0x100);
        let mut data = vec![0x55; 512];
        disk.write_sectors(1, &data).unwrap();
        data.fill(0);
        disk.read_sectors(0, &mut data);
        assert!(data[..512].iter().all(|&b| b == 0x11));
        assert!(data[512..].iter().all(|&b| b == 0x55));
        disk.read_sectors(1, &mut data);
        assert!(data.iter().all(|&b| b == 0x55));
        // A sector past the base image reads as zero until written.
        disk.read_sectors(4, &mut data);
        assert!(data.iter().all(|&b| b == 0));
        assert_eq!(disk.total_sectors(0), 2);
    }

    #[test]
    fn sparse_overlay_preserves_gaps_and_explicit_zeroes() {
        let dir = std::env::temp_dir().join(format!("bbkemu-gaps-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.overlay");
        let base = [0x55; 512 * 5];
        // A legacy raw overlay contains one hole followed by a write.
        let mut legacy = [0; 1024];
        legacy[512..].fill(0x11);
        std::fs::write(&path, legacy).unwrap();
        for first in [true, false] {
            let mut disk = VirtualDisk::from_bytes(base.to_vec())
                .with_overlay(&path)
                .unwrap();
            if first {
                disk.write_sectors(3, &[0; 512]).unwrap();
                disk.write_sectors(4, &[0x77; 512]).unwrap();
            }
            let mut buf = [0; 512 * 5];
            disk.read_sectors(0, &mut buf);
            for (sector, expected) in buf
                .as_chunks::<512>()
                .0
                .iter()
                .zip([0x55, 0x11, 0x55, 0, 0x77])
            {
                assert!(
                    sector.iter().all(|&v| v == expected),
                    "expected {expected}, got {}",
                    sector[0]
                );
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn virtual_disk_overlay_survives_reopen() {
        let dir = std::env::temp_dir().join(format!("bbkemu-vdisk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("disk_a.img.overlay");
        {
            let mut disk = VirtualDisk::from_bytes(vec![0x11; 512])
                .with_overlay(&path)
                .unwrap();
            disk.write_sectors(0, &vec![0x77; 512]).unwrap();
        }
        let mut disk = VirtualDisk::from_bytes(vec![0x11; 512])
            .with_overlay(&path)
            .unwrap();
        let mut data = vec![0u8; 512];
        disk.read_sectors(0, &mut data);
        assert!(data.iter().all(|&b| b == 0x77));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nand_traps_read_write_the_virtual_disk() {
        let mut m = machine_with(Board::ModelT800);
        assert_eq!(call(&mut m, Hook::NandInit, [0; 4]), 0);
        assert_eq!(m.cpu.gpr[2], 0);
        assert_eq!(call(&mut m, Hook::NandTotal, [0, 0, 0, 0]), 0);
        assert_eq!(m.cpu.gpr[2], 0x10_0000);
        assert_eq!(call(&mut m, Hook::NandTotal, [2, 0, 0, 0]), 0);
        assert_eq!(m.cpu.gpr[2], 0x1_0000);

        // Read sector 1 of disk 0 (base is all 0x11).
        assert_eq!(call(&mut m, Hook::NandRead, [0, 1, 1, 0x8000_0000]), 0);
        assert_eq!(m.cpu.gpr[2], 0);
        assert!(m.bus.ram[..512].iter().all(|&b| b == 0x11));

        // Overwrite it with 0x33 and read it back through the trap.
        for byte in &mut m.bus.ram[..512] {
            *byte = 0x33;
        }
        assert_eq!(call(&mut m, Hook::NandWrite, [0, 1, 1, 0x8000_0000]), 0);
        assert_eq!(m.cpu.gpr[2], 0);
        m.bus.ram[..512].fill(0);
        assert_eq!(call(&mut m, Hook::NandRead, [0, 1, 1, 0x8000_0000]), 0);
        assert!(m.bus.ram[..512].iter().all(|&b| b == 0x33));

        // A buffer outside KSEG fails.
        assert_eq!(call(&mut m, Hook::NandRead, [0, 0, 1, 0x0000_0100]), 0);
        assert_eq!(m.cpu.gpr[2], u32::MAX);
    }

    #[test]
    fn sysinfo_traps_round_trip_the_settings_block() {
        let mut m = machine_with(Board::ModelT800);
        assert_eq!(call(&mut m, Hook::SysInfoRead, [0x8000_0400, 0, 0, 0]), 0);
        assert_eq!(m.cpu.gpr[2], 0);
        assert!(m.bus.ram[0x400..0x400 + 2048].iter().all(|&b| b == 0x22));

        m.bus.ram[0x400..0x400 + 2048].fill(0x44);
        assert_eq!(call(&mut m, Hook::SysInfoWrite, [0x8000_0400, 0, 0, 0]), 0);
        assert_eq!(m.cpu.gpr[2], 0);
        assert!(m
            .hle
            .as_ref()
            .unwrap()
            .sysinfo
            .as_ref()
            .unwrap()
            .iter()
            .all(|&b| b == 0x44));
    }

    #[test]
    fn overlays_load_at_the_fixed_address_and_pop_keys() {
        let mut m = machine_with(Board::ModelT900);
        assert_eq!(call(&mut m, Hook::LoadAvi, [0; 4]), 0);
        assert_eq!(m.cpu.gpr[2], 0);
        assert_eq!(
            &m.bus.ram[OVERLAY_PHYS as usize..OVERLAY_PHYS as usize + 64],
            &[0xaa; 64]
        );
        assert_eq!(call(&mut m, Hook::LoadFlash, [0; 4]), 0);
        assert_eq!(m.cpu.gpr[2], 0);
        assert_eq!(
            &m.bus.ram[OVERLAY_PHYS as usize..OVERLAY_PHYS as usize + 64],
            &[0xbb; 64]
        );
    }

    #[test]
    fn overlay_key_trap_pops_the_pressed_key() {
        let mut m = machine_with(Board::ModelT800);
        m.point_key(0x12, true);
        assert_eq!(call(&mut m, Hook::OverlayGetKey, [0x8000_0200, 0, 0, 0]), 0);
        assert_eq!(m.cpu.gpr[2], 0x12);
        assert_eq!(
            u32::from_le_bytes(m.bus.ram[0x200..0x204].try_into().unwrap()),
            0x12
        );
        // The queue is empty now.
        assert_eq!(call(&mut m, Hook::OverlayGetKey, [0, 0, 0, 0]), 0);
        assert_eq!(m.cpu.gpr[2], 0);
    }

    #[test]
    fn printf_and_udelay_traps_behave_like_the_kernel() {
        let mut m = machine_with(Board::ModelT800);
        m.bus.ram[0x100..0x106].copy_from_slice(b"hello\0");
        assert_eq!(call(&mut m, Hook::Printf, [0x8000_0100, 0, 0, 0]), 0);
        assert_eq!(m.cpu.gpr[2], 0);
        assert!(m.hle.as_ref().unwrap().printf_log.contains("hello"));

        // 10 us at 336 MHz is 3360 cycles, plus the instruction itself.
        let cycles = call(&mut m, Hook::Udelay, [10, 0, 0, 0]);
        assert_eq!(cycles, 3360);
        assert_eq!(m.cpu.gpr[2], 0x0);
    }

    #[test]
    fn t900_nand_init_fills_the_flash_geometry_block() {
        let mut m = machine_with(Board::ModelT900);
        assert_eq!(call(&mut m, Hook::NandInit, [0; 4]), 0);
        let word =
            |m: &Machine, at: usize| u32::from_le_bytes(m.bus.ram[at..at + 4].try_into().unwrap());
        assert_eq!(word(&m, 0x60_a170), 512);
        assert_eq!(word(&m, 0x60_a178), 0);
        assert_eq!(word(&m, 0x7a_100c), 0x10_0000);
        assert_eq!(word(&m, 0x7a_1014), 1024);
    }

    #[test]
    fn point_board_clicks_land_in_the_gui_message_queue() {
        let mut m = machine_with(Board::ModelT800);
        let queue = 0x008b_7af0usize;
        m.ram_write_u32(queue + 0x10, 0x0090_0000);
        m.ram_write_u32(queue + 0x14, 8);
        m.ram_write_u32(0x0062_90f0, 0x1234);
        m.point_board(10, 20);
        assert_eq!(m.ram_u32(0x0090_0000), 0x1234);
        assert_eq!(m.ram_u32(0x0090_0004), 0x0843);
        assert_eq!(m.ram_u32(0x0090_0008), (10 << 16) | 20);
        assert_eq!(m.ram_u32(queue + 0x1c), 1);
        assert_eq!(m.ram_u32(queue) & 0x4000_0000, 0x4000_0000);

        // A high key code becomes a GUI key message.
        m.point_key(0x9d, true);
        assert_eq!(m.ram_u32(0x0090_001c + 4), 0x0010);
        assert_eq!(m.ram_u32(0x0090_001c + 8), 0x9d);
        assert_eq!(m.ram_u32(queue + 0x1c), 2);

        let mut m = machine_with(Board::ModelT900);
        let queue = 0x00a7_a7f0usize;
        m.ram_write_u32(queue + 0x10, 0x0090_0000);
        m.ram_write_u32(queue + 0x14, 8);
        m.ram_write_u32(0x0067_5550, 0x5678);
        m.point_board(53, 71);
        assert_eq!(m.ram_u32(0x0090_0000), 0x5678);
        assert_eq!(m.ram_u32(0x0090_0004), 0x07f0);
        assert_eq!(m.ram_u32(0x0090_0008), (53 << 16) | 71);
        assert_eq!(m.ram_u32(0x0067_5450), (53 << 16) | 71);
    }

    #[test]
    fn point_keys_drive_the_t800_expander_and_t900_matrix() {
        let mut m = machine_with(Board::ModelT800);
        let board = m.soc.clone();
        m.point_key(3, true);
        assert_eq!(board.borrow().pca9555_state & (1 << 3), 0);
        m.point_key(3, false);
        assert_eq!(board.borrow().pca9555_state & (1 << 3), 1 << 3);

        let mut m = machine_with(Board::ModelT900);
        let board = m.soc.clone();
        m.point_key(9, true);
        assert_eq!(board.borrow().key_matrix_state & (1 << 9), 0);
        m.point_key(9, false);
        assert_eq!(board.borrow().key_matrix_state & (1 << 9), 1 << 9);
    }
}
