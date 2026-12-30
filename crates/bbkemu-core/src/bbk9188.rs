//! 9188 big-endian MIPS board with a small-page NAND on the external bus.
use crate::audio::{PcmResampler, AUDIO_SAMPLE_RATE};
use crate::bbk9588::{
    bus::{Bus, Device},
    cpu::Cpu,
};
use crate::input::BbkKey;
use crate::lcd::{Frame, Geometry};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, VecDeque},
    rc::Rc,
};

const PAGE: usize = 528;
const PAGES: usize = 8192 * 32;
const LCD: usize = 0x03f0_0000;
pub const FRAME_STEPS: u64 = 1_500_000;

#[derive(Default)]
struct Nand {
    pins: Rc<Cell<u8>>,
    pages: BTreeMap<usize, Box<[u8; PAGE]>>,
    command: u8,
    row: usize,
    column: usize,
    area: usize,
    cycles: usize,
    buffer: Vec<u8>,
}
impl Nand {
    fn with_volume(pins: Rc<Cell<u8>>, volume: Vec<u8>) -> Self {
        let mut nand = Self {
            pins,
            ..Self::default()
        };
        // Physical block 384 holds the logical-to-physical block map.
        // Two copies of the usable count follow the last block number.
        const COUNT: usize = 7807;
        for i in 0..=COUNT + 1 {
            let page = nand
                .pages
                .entry(0x3000 + i / 256)
                .or_insert_with(|| Box::new([255; PAGE]));
            let block = if i >= COUNT { COUNT } else { 384 + i };
            let offset = i % 256 * 2;
            page[offset..offset + 2].copy_from_slice(&(block as u16).to_be_bytes());
        }
        for (i, bytes) in volume.as_chunks::<512>().0.iter().enumerate() {
            let mut data = Box::new([255; PAGE]);
            data[..512].copy_from_slice(bytes);
            nand.pages.insert(0x3020 + i, data);
        }
        nand
    }

    fn command(&mut self, value: u8) {
        match value {
            0x00 | 0x01 | 0x50 => {
                self.area = match value {
                    0 => 0,
                    1 => 256,
                    _ => 512,
                }
            }
            0x10 if self.command == 0x80 && self.cycles >= 4 => {
                let data = self
                    .pages
                    .entry(self.row)
                    .or_insert_with(|| Box::new([255; PAGE]));
                for (dst, src) in data.iter_mut().skip(self.column).zip(&self.buffer) {
                    *dst &= *src
                }
                self.area = 0;
            }
            0xd0 if self.command == 0x60 && self.cycles >= 3 => {
                let block = self.row & !31;
                for i in block..block + 32 {
                    self.pages.remove(&i);
                }
            }
            0xff => self.area = 0,
            _ => {}
        }
        self.command = value;
        self.cycles = 0;
        self.buffer.clear();
        self.row = 0;
        self.column = 0;
    }
    fn address(&mut self, value: u8) {
        let col = usize::from(self.command != 0x60);
        if self.cycles < col {
            self.column = self.area + value as usize
        } else if self.cycles < col + 3 {
            self.row |= (value as usize) << (8 * (self.cycles - col));
            self.row &= PAGES - 1;
        }
        self.cycles += 1;
    }
}
impl Device for Nand {
    fn read(&mut self, _: u32, _: u32) -> u32 {
        let byte = match self.command {
            0x90 => [0xec, 0x79, 0, 0x15]
                .get(self.column)
                .copied()
                .unwrap_or(255),
            0x70 => return 0xc0,
            0x00 | 0x01 | 0x50 => self
                .pages
                .get(&self.row)
                .and_then(|p| p.get(self.column))
                .copied()
                .unwrap_or(255),
            _ => 255,
        };
        self.column += 1;
        if self.column >= PAGE {
            self.row = (self.row + 1) & (PAGES - 1);
            self.column = if self.area == 512 { 512 } else { 0 };
        }
        byte as u32
    }
    fn write(&mut self, _: u32, _: u32, value: u32) {
        match self.pins.get() & 7 {
            4 => self.command(value as u8),
            2 => self.address(value as u8),
            0 if self.command == 0x80 && self.buffer.len() < PAGE => self.buffer.push(value as u8),
            _ => {}
        }
    }
}

// The V1.12 dictionary programs a 32 kHz output and refills 30 stereo
// words per interrupt. The initial transfer primes the FIFO with 32 words.
const PCM_CONTROL: u32 = 0x140;
const PCM_DATA: u32 = 0x144;
const PCM_IRQ: u32 = 15;
const PCM_DEPTH: usize = 32;
const PCM_RATE: u32 = 32_000;
// Advance at most one sample per slice to service the FIFO at its threshold.
const SLICES: u32 = 600;
const IP7_MASK: u32 = 0x3c;

#[derive(Default)]
struct Playback {
    fifo: VecDeque<i16>,
    enabled: bool,
    irq_enabled: bool,
    phase: u32,
    pcm: PcmResampler,
}

impl Playback {
    fn write(&mut self, offset: u32, value: u32) {
        match offset {
            PCM_CONTROL => {
                self.enabled = value & 0x30 == 0x30;
                if value == 0 {
                    self.fifo.clear();
                    self.phase = 0;
                }
            }
            PCM_DATA if self.fifo.len() < PCM_DEPTH => {
                let left = (value >> 16) as i16;
                let right = value as i16;
                self.fifo
                    .push_back(((i32::from(left) + i32::from(right)) / 2) as i16);
            }
            // Interrupt source 17 is routed to the CPU's IP7 input.
            IP7_MASK => self.irq_enabled = value & (1 << 17) != 0,
            _ => {}
        }
    }

    fn advance(&mut self) -> bool {
        if !self.enabled {
            return false;
        }
        self.phase += PCM_RATE;
        if self.phase >= 60 * SLICES {
            self.phase -= 60 * SLICES;
            let sample = self.fifo.pop_front().unwrap_or(0);
            self.pcm.push(&[sample], PCM_RATE, 1);
        }
        self.irq_enabled && self.fifo.len() <= 2
    }
}

#[derive(Default)]
struct Signals {
    playback: RefCell<Playback>,
    audio_ack: Cell<bool>,
    key: Cell<Option<u8>>,
    timer: Cell<bool>,
    key_irq: Cell<bool>,
}
fn contact(key: BbkKey) -> Option<u8> {
    use BbkKey::*;
    let code = match key {
        Key1 | Key2 | Key3 | Key4 | Key5 | Key6 | Key7 | Key8 => 6 + key as u8 - Key1 as u8,
        Key9 => 14,
        Key0 => 15,
        Q | W | E | R | T | Y | U | I => 16 + key as u8 - Q as u8,
        O => 24,
        P => 25,
        A | S | D | F | G | H | J | K => 26 + key as u8 - A as u8,
        L => 34,
        Space => 35,
        Z | X | C | V | B | N | M => 39 + key as u8 - Z as u8,
        OnOff => 0,
        Input => 36,
        Del => 37,
        Exit => 38,
        HomeMenu => 49,
        Spk => 50,
        Up => 47,
        Down => 56,
        Left => 46,
        Right => 57,
        Enter => 55,
        _ => return None,
    };
    Some(code)
}

struct Registers {
    signals: Rc<Signals>,
    data: Vec<u8>,
    pins: Rc<Cell<u8>>,
}
impl Device for Registers {
    fn read(&mut self, offset: u32, size: u32) -> u32 {
        if offset == 0x6c && self.signals.timer.replace(false) {
            return 1 << 18;
        }
        if offset == 0x20 && self.signals.key_irq.replace(false) {
            self.data[0x20] |= 1;
        }
        // The firmware samples an active-low modifier alongside the matrix.
        self.data[0xb3] |= 0x80;
        self.data[0xa7] |= 15;
        if let Some(code) = self.signals.key.get() {
            // The four sense lines span three active-low row latches.
            let (port, bit) = match code & 15 {
                r @ 0..=5 => (0xb7, r),
                r @ 6..=7 => (0xaf, r - 6),
                r => (0xbb, r - 8),
            };
            if self.data[port] & (1 << bit) == 0 {
                self.data[0xa7] &= !(1 << (code / 16));
            }
        }
        self.data[0xa3] |= 8; // NAND ready
        self.data[0x80] |= 0x20; // UART TX ready
        self.data
            .iter()
            .skip(offset as usize)
            .take(size as usize)
            .fold(0, |v, &b| v << 8 | b as u32)
    }
    fn write(&mut self, offset: u32, size: u32, value: u32) {
        for (dst, src) in self
            .data
            .iter_mut()
            .skip(offset as usize)
            .zip(&value.to_be_bytes()[4 - size as usize..])
        {
            *dst = *src;
        }
        // Byte stores to the high control byte acknowledge the interrupt.
        if offset == PCM_CONTROL || offset == PCM_DATA {
            self.signals.audio_ack.set(true);
        }
        if size == 4 && matches!(offset, PCM_CONTROL | PCM_DATA | IP7_MASK) {
            self.signals.playback.borrow_mut().write(offset, value);
        }
        self.pins.set(self.data[0xa3]);
    }
}

pub struct Machine {
    pub cpu: Cpu,
    signals: Rc<Signals>,
    pub frames: u64,
    bus: Bus,
}
impl Machine {
    pub fn new(mut image: Vec<u8>, recovery: Vec<u8>) -> Result<Self, String> {
        if !(0x190..=0x400000).contains(&image.len())
            || image[4..8] != 0x10000062u32.to_be_bytes()
            || !image.len().is_multiple_of(4)
        {
            return Err("Expected the 9188 big-endian OS2 executable".into());
        }
        for word in image.as_chunks_mut::<4>().0 {
            word.reverse()
        }
        let mut bus = Bus::new();
        bus.big_endian = true;
        bus.load_phys(0x10000, &image);
        let signals = Rc::new(Signals::default());
        let pins = Rc::new(Cell::new(1));
        bus.map_device(
            0x1fbf0000,
            65536,
            Box::new(Registers {
                signals: signals.clone(),
                pins: pins.clone(),
                data: vec![0; 65536],
            }),
        );
        bus.map_device(0x10000001, 1, Box::new(Nand::with_volume(pins, recovery)));
        let mut cpu = Cpu::new(0x80010004);
        cpu.cp0.legacy = true;
        Ok(Self {
            signals,
            frames: 0,
            cpu,
            bus,
        })
    }
    pub fn set_key(&self, key: Option<BbkKey>) {
        let key = key.and_then(contact);
        if self.signals.key.replace(key) != key && key.is_some() {
            self.signals.key_irq.set(true)
        }
    }
    pub fn run_frame(&mut self) {
        self.frames += 1;
        if self.cpu.cp0.status() & 0x400 != 0 {
            self.signals.timer.set(true);
            self.cpu.cp0.set_irq(10);
        }
        if self.signals.key_irq.get() {
            self.cpu.cp0.set_irq(11);
        }

        // Keep the FIFO clock running even while the CPU waits for an IRQ.
        for _ in 0..SLICES {
            if self.signals.playback.borrow_mut().advance() {
                self.cpu.cp0.set_irq(PCM_IRQ);
            }
            for _ in 0..FRAME_STEPS / u64::from(SLICES) {
                if !self.signals.timer.get() {
                    self.cpu.cp0.clear_irq(10)
                }
                if !self.signals.key_irq.get() {
                    self.cpu.cp0.clear_irq(11)
                }
                if self.cpu.halted || self.cpu.cp0.wait_blocks() {
                    break;
                }
                self.cpu.step(&mut self.bus);
                self.cpu.cp0.tick();
                if self.signals.audio_ack.replace(false) {
                    self.cpu.cp0.clear_irq(PCM_IRQ);
                }
            }
        }
    }
    pub fn mix_audio(&mut self, out: &mut [f32]) {
        let mut playback = self.signals.playback.borrow_mut();
        for sample in out {
            *sample = playback.pcm.next_frame(AUDIO_SAMPLE_RATE)[0];
        }
    }

    pub fn frame(&self) -> Frame {
        let pixels = (0..320 * 240)
            .map(|i| (self.bus.ram[LCD + ((i / 4) ^ 3)] >> (6 - 2 * (i % 4))) & 3)
            .collect();
        Frame::new(Geometry::shades(320, 240, 4), pixels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dictionary_fifo_refills_after_thirty_words() {
        let mut playback = Playback::default();
        playback.write(IP7_MASK, 1 << 17);
        for _ in 0..=PCM_DEPTH {
            playback.write(PCM_DATA, 0x8000_0000);
        }
        assert_eq!(playback.fifo.len(), PCM_DEPTH);
        assert!(!playback.advance());
        playback.write(PCM_CONTROL, 0xc042_0071);
        for _ in 0..60 * SLICES {
            if playback.advance() {
                assert_eq!(playback.fifo.len(), 2);
                for _ in 0..30 {
                    playback.write(PCM_DATA, 0x8000_0000);
                }
            }
        }
        assert_eq!(playback.pcm.queued_frames(), PCM_RATE as usize);
        assert_eq!(playback.pcm.next_frame(PCM_RATE)[0], -0.5);
    }

    #[test]
    fn desktop_keys_scan_with_the_modifier_released() {
        let mut regs = Registers {
            signals: Rc::new(Signals::default()),
            data: vec![0; 256],
            pins: Rc::new(Cell::new(0)),
        };
        assert_ne!(regs.read(0xb3, 1) & 0x80, 0);
        for (key, code) in [
            (BbkKey::Key8, 13),
            (BbkKey::Left, 46),
            (BbkKey::Up, 47),
            (BbkKey::Down, 56),
            (BbkKey::Right, 57),
        ] {
            assert_eq!(contact(key), Some(code));
        }
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR with the 9188 V1.12 recovery games"]
    fn boot_9188_play_gomoku() {
        use BbkKey::*;
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut m = crate::Machine::boot_9188(&root, None).unwrap();
        for _ in 0..110 {
            m.run_frame();
        }
        // Visit the second row and return to Gomoku before starting the match.
        for key in [
            Key8, Right, Down, Up, Left, Right, Enter, Enter, Right, Enter, Down, Enter,
        ] {
            m.key_down(key);
            for _ in 0..6 {
                m.run_frame();
            }
            m.key_up();
            for _ in 0..if key == Enter { 50 } else { 30 } {
                m.run_frame();
            }
        }
        // Both player stones remain on the board after the computer replies.
        let frame = m.frame();
        for x in [122, 109] {
            let ink: usize = frame
                .pixels
                .as_chunks::<320>()
                .0
                .iter()
                .skip(125)
                .take(11)
                .flat_map(|row| &row[x - 5..=x + 5])
                .map(|&v| v as usize)
                .sum();
            assert_eq!(ink, 327);
        }
    }

    #[test]
    fn program_confirm_and_block_erase() {
        let mut nand = Nand::default();
        let select = |n: &mut Nand, cmd: u8| {
            n.command(cmd);
            if cmd != 0x60 {
                n.address(7);
            }
            for byte in [34, 0, 1] {
                n.address(byte);
            }
        };
        select(&mut nand, 0x80);
        nand.write(0, 1, 0x5a);
        assert!(nand.pages.is_empty());
        nand.command(0x10);
        select(&mut nand, 0);
        assert_eq!(nand.read(0, 1), 0x5a);
        select(&mut nand, 0x60);
        nand.command(0xd0);
        select(&mut nand, 0);
        assert_eq!(nand.read(0, 1), 0xff);
    }

    #[test]
    fn jalx_runs_delay_slot_before_compressed_code() {
        let mut bus = Bus::new();
        bus.big_endian = true;
        bus.write_phys(0, 4, 0x7400_0004);
        bus.write_phys(4, 4, 0x2402_0007);
        bus.write_phys(16, 2, 0x4a02); // ADDIU v0, 2
        let mut cpu = Cpu::new(0x80000000);
        for _ in 0..3 {
            cpu.step(&mut bus);
        }
        assert_eq!(cpu.gpr[31], 0x80000008);
        assert_eq!(cpu.gpr[2], 9);
        assert_eq!(cpu.pc, 0x80000013);
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and 9188 recovery data"]
    fn boot_9188_open_longman() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut m = crate::machine::Machine::boot_9188(&root, None).unwrap();
        for _ in 0..150 {
            m.run_frame();
        }
        let desktop = m.frame();
        assert_eq!(
            desktop.pixels[69 * 320 + 9..69 * 320 + 64]
                .iter()
                .filter(|&&p| p == 3)
                .count(),
            51
        );
        m.key_down(BbkKey::Enter);
        for _ in 0..28 {
            m.run_frame();
        }
        m.key_up();
        for _ in 0..150 {
            m.run_frame();
        }
        let dictionary = m.frame();
        // The Longman title and logo occupy the right half of the signals screen.
        let ink: usize = dictionary.pixels[80 * 320..180 * 320]
            .iter()
            .map(|&p| p as usize)
            .sum();
        assert_eq!(ink, 31787);

        let mut audible = 0;
        for key in [BbkKey::A, BbkKey::Enter, BbkKey::Spk] {
            m.key_down(key);
            for frame in 0..90 {
                if frame == 11 {
                    m.key_up();
                }
                m.run_frame();
                let mut block = [0.0; 735];
                m.mix_audio(&mut block);
                if block.iter().any(|sample| sample.abs() > 0.01) {
                    assert_eq!(key, BbkKey::Spk);
                    audible += 1;
                }
            }
        }
        assert!(audible >= 10, "expected sustained word pronunciation");
    }
}
