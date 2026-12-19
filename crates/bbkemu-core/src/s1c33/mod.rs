//! Epson S1C33L05 dictionary board.
mod cpu;
mod fat;
mod nand;
use crate::{
    input::BbkKey,
    lcd::{Frame, Geometry},
};
use cpu::Cpu;
use nand::Nand;

const SDRAM: u32 = 0x02000000;
const IO: usize = 0x40000;
const EXT: usize = 0x300000;
const LCD: usize = 0x380000;
const VRAM: usize = 0x3c0000;
const BOARD: usize = 0x1000000;
const HZ: u64 = 48_000_000;

pub struct Machine {
    pub model: &'static crate::BbkModel,
    cpu: Cpu,
    bus: Bus,
    pub cycles: u64,
}
struct Bus {
    mem: Vec<u8>,
    ram: Vec<u8>,
    nand: Nand,
    portrait: bool,
    compact: bool,
    touch: Option<(usize, usize)>,
    last_touch: (usize, usize),
    serial: u16,
    bit: u8,
    key: Option<BbkKey>,
    latch: usize,
    phase: [u64; 10],
    dma_busy: bool,
}

fn matrix(key: BbkKey, compact: bool) -> Option<(usize, u8)> {
    use BbkKey::*;
    const ROWS: [[BbkKey; 7]; 8] = [
        [Key0, Q, A, Z, O, Help, Exit],
        [Key1, W, S, X, P, EcSj, Enter],
        [Key2, E, D, C, L, Spk, PgUp],
        [Key3, R, F, V, Key8, Input, PgDn],
        [Key4, T, G, B, Key9, HomeMenu, OnOff],
        [Key5, Y, H, N, OnOff, Del, OnOff],
        [Key6, U, J, M, OnOff, Space, OnOff],
        [Key7, I, K, Up, Down, Left, Right],
    ];
    const COMPACT: [[BbkKey; 7]; 8] = [
        [Dlg, Modify, Space, OnOff, Help, J, Key8],
        [Key1, Q, OnOff, OnOff, Del, K, Key9],
        [Key2, W, A, Input, Insert, L, Key0],
        [Key3, E, S, Z, HomeMenu, PgUp, Spk],
        [Key4, R, D, X, Exit, N, I],
        [Key5, T, F, C, Enter, M, O],
        [Key6, Y, G, V, Left, Up, P],
        [Key7, U, H, B, Down, PgDn, Ce],
    ];
    if key == OnOff {
        return None;
    }
    if compact {
        // P0.7 carries the extra eighth column on the T board.
        if let Some(row) = [EcSj, Search, EcSw, Download, OnOff, OnOff, OnOff, Right]
            .iter()
            .position(|&v| v == key)
        {
            return Some((row, 128));
        }
    }
    let rows = if compact { COMPACT } else { ROWS };
    rows.iter()
        .enumerate()
        .find_map(|(i, row)| row.iter().position(|k| *k == key).map(|j| (i, 1 << j)))
}

impl Machine {
    pub fn new(model: &'static crate::BbkModel, image: Vec<u8>) -> Result<Self, String> {
        if !model.is_s1c33() {
            return Err("Not an S1C33 board".into());
        }
        if image.len() != nand::SIZE {
            return Err(format!(
                "Expected a {} byte NAND dump, got {}",
                nand::SIZE,
                image.len()
            ));
        }
        let mut bus = Bus {
            mem: vec![0; BOARD + 65536],
            ram: vec![0; 8 << 20],
            nand: Nand::new(
                image,
                if model.id == "9288S" {
                    0xecda1095
                } else {
                    0xadda8015
                },
            ),
            portrait: model.id == "9288S",
            compact: model.id == "9288T",
            touch: None,
            last_touch: (80, 120),
            serial: 0,
            bit: 0,
            key: None,
            latch: 4,
            phase: [0; 10],
            dma_busy: false,
        };
        bus.mem[IO + 0x8137] = 2;
        bus.mem[EXT + 0xf46] = 255;
        bus.mem[EXT + 0x100] = 128;
        bus.mem[BOARD + 0x85] = 4;
        bus.nand.reset_ecc(&mut bus.mem[EXT..]);
        // Reset hardware strips the check byte from each 17-byte ROM record.
        for (dst, record) in bus.mem[..240]
            .as_chunks_mut::<16>()
            .0
            .iter_mut()
            .zip(bus.nand.image.as_chunks::<17>().0)
        {
            dst.copy_from_slice(&record[..16]);
        }
        if !bus.portrait && bus.mem[..240].iter().all(|&v| v == 255) {
            return Err("Missing NAND boot records".into());
        }
        let mut cpu = Cpu::default();
        cpu.sp = 0x3f80;
        if bus.portrait {
            bus.boot_kernel(&mut cpu)?;
        }
        Ok(Self {
            model,
            cpu,
            bus,
            cycles: 0,
        })
    }
    pub fn restore_blocks(&mut self, dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
        let chip = &mut self.bus.nand;
        let hash = chip
            .image
            .as_chunks::<8>()
            .0
            .iter()
            .fold(0xcbf29ce484222325u64, |h, w| {
                (h ^ u64::from_le_bytes(*w)).wrapping_mul(0x100000001b3)
            });
        let path = dir.join(format!("bbkemu_{}_{hash:016x}.nand", self.model.id));
        chip.restore(&path)?;
        if self.bus.portrait {
            self.bus
                .boot_kernel(&mut self.cpu)
                .map_err(std::io::Error::other)?;
        }
        Ok(path)
    }
    pub fn save_blocks(&self, path: &std::path::Path) -> std::io::Result<()> {
        self.bus.nand.save(path)
    }
    pub fn pc(&self) -> u32 {
        self.cpu.pc
    }
    pub fn run_frame(&mut self) {
        for _ in 0..800 {
            self.bus.tick();
            if self.cpu.accepts_irq() {
                if let Some((vector, level)) = self.bus.irq() {
                    if level > (self.cpu.psr >> 8) & 15 {
                        self.cpu.trap(&mut self.bus, vector, Some(level))
                    }
                }
            }
            for _ in 0..1000 {
                if self.cpu.asleep {
                    break;
                }
                self.cpu.step(&mut self.bus)
            }
            self.cycles += 1000;
        }
    }
    pub fn set_touch(&mut self, point: Option<(usize, usize)>) {
        if self.bus.portrait {
            if point.is_some() && self.bus.touch.is_none() {
                self.bus.mem[IO + 0x287] |= 16;
            }
            if let Some(pos) = point {
                self.bus.last_touch = pos;
            }
            self.bus.touch = point;
        }
    }
    pub fn set_key(&mut self, key: Option<BbkKey>) {
        if key.is_some() && self.bus.key.is_none() {
            self.bus.mem[IO + 0x287] |= 4
        }
        self.bus.key = key;
    }
    pub fn frame(&self) -> Frame {
        let geometry = Geometry::rgb565(self.model.lcd_width.into(), self.model.lcd_height.into());
        let mem = &self.bus.mem;
        let mode = mem[LCD + 0x200];
        let bits = 1usize << (mode & 3);
        let mask = (1usize << bits) - 1;
        let mut pixels = Vec::with_capacity(geometry.bytes());
        for i in 0..geometry.pixels() {
            let pixel = (mem[VRAM + i * bits / 8] as usize >> (8 - bits - i * bits % 8)) & mask;
            let gray = if mode & 16 != 0 {
                (pixel * 255 / mask) as u16
            } else {
                mem[LCD + 0x401 + pixel * 4] as u16
            };
            let rgb = ((gray >> 3) * 0x801) | (gray >> 2) << 5;
            pixels.extend(rgb.to_le_bytes());
        }
        Frame::new(geometry, pixels)
    }
}

impl Bus {
    #[inline]
    fn fetch(&self, pc: u32) -> u32 {
        let (mem, i) = if pc >= SDRAM {
            (&self.ram, (pc - SDRAM) as usize)
        } else {
            (&self.mem, pc as usize)
        };
        if i < mem.len() - 1 {
            u16::from_le_bytes([mem[i], mem[i + 1]]) as u32
        } else {
            65535
        }
    }
    fn boot_kernel(&mut self, cpu: &mut Cpu) -> Result<(), String> {
        let kernel =
            fat::kernel(&self.nand.image).ok_or("Cannot read FAT16 kernel.bin from NAND")?;
        if kernel.len() < 68 || !kernel.starts_with(b"KNL ") {
            return Err("Invalid kernel.bin header".into());
        }
        let size = u32::from_le_bytes(kernel[20..24].try_into().unwrap()) as usize;
        if size > self.ram.len() || size != kernel.len() - 64 {
            return Err("Invalid kernel.bin length".into());
        }
        // The file loader hands off an initialized, four-shade display.
        self.mem[LCD + 0x42] = 19;
        self.mem[LCD + 0x4c] = 239;
        self.mem[LCD + 0x200] = 1;
        for index in 0..4 {
            self.mem[LCD + 0x401 + 4 * index] = 84 * index as u8
        }
        self.mem[..240].fill(0);
        self.ram[..size].copy_from_slice(&kernel[64..]);
        cpu.pc = u32::from_le_bytes(self.ram[..4].try_into().unwrap());
        if !(SDRAM..SDRAM + size as u32).contains(&cpu.pc) || cpu.pc & 1 != 0 {
            return Err("Invalid kernel reset vector".into());
        }
        Ok(())
    }
    fn columns(&self) -> u8 {
        if self.portrait {
            return match self.key {
                Some(BbkKey::Right) => 1,
                Some(BbkKey::Left) => 2,
                Some(BbkKey::Down) => 4,
                Some(BbkKey::Up) => 8,
                Some(BbkKey::Exit) if self.mem[IO + 0x2d5] & 8 == 0 => 16,
                Some(BbkKey::Enter) if self.mem[IO + 0x2d5] & 8 == 0 => 32,
                _ => 0,
            };
        }
        match self.key.and_then(|k| matrix(k, self.compact)) {
            Some((row, col)) if self.mem[EXT + 0xf46] & (1 << row) == 0 => col,
            _ => 0,
        }
    }
    #[inline]
    fn load(&mut self, addr: u32, size: u32) -> u32 {
        let mut result = 0;
        for i in 0..size {
            let a = addr.wrapping_add(i);
            let value = if (SDRAM..SDRAM + 0x800000).contains(&a) {
                self.ram[(a - SDRAM) as usize]
            } else if a < 0x40000 {
                self.mem[a as usize]
            } else {
                self.read_port(a as usize)
            };
            result |= (value as u32) << (8 * i);
        }
        result
    }
    fn read_port(&mut self, a: usize) -> u8 {
        let v = self.mem.get(a).copied().unwrap_or(0);
        match a {
            0x4000000..=0x4000fff => {
                let x = self.nand.read();
                self.nand.ecc(&mut self.mem[EXT..], x);
                x
            }
            0x402c1 => 0x1f & !self.mem[a - 1] & !(self.columns() & 15),
            0x402c4 => {
                !self.mem[a - 1]
                    & if self.touch.is_some() { 0xbf } else { 255 }
                    & if self.key.is_some() { 0xef } else { 255 }
            }
            0x402d1 | 0x402d5 | 0x402d9 | 0x402dd => {
                let ctrl = self.mem[a + 1];
                let input = if a == 0x402d1 {
                    !(self.columns() & if self.compact { 0xf0 } else { 0x70 })
                        & if self.touch.is_some() { 0xbf } else { 255 }
                } else {
                    255
                };
                (v & ctrl) | (input & !ctrl)
            }
            0x401e2 | 0x401e7 | 0x401f2 | 0x401f7 => 2,
            0x3a000a => 0x14,
            0x1000083 if self.latch < 4 => {
                let data = [0, 255, 85, 170][self.latch];
                self.latch += 1;
                data
            }
            _ => v,
        }
    }
    #[inline]
    fn store(&mut self, addr: u32, value: u32, size: u32) {
        for i in 0..size {
            let a = addr.wrapping_add(i);
            let v = (value >> (8 * i)) as u8;
            if (SDRAM..SDRAM + 0x800000).contains(&a) {
                self.ram[(a - SDRAM) as usize] = v
            } else if a < 0x40000 {
                self.mem[a as usize] = v
            } else {
                self.write_port(a as usize, v)
            }
        }
    }
    fn write_port(&mut self, a: usize, v: u8) {
        match a {
            0x4000000..=0x4000fff => {
                let pins = self.mem[IO + 0x2d9];
                if pins & 48 == 0 {
                    self.nand.ecc(&mut self.mem[EXT..], v)
                }
                self.nand.write(pins, v)
            }
            0x300020 if self.portrait => {
                let old = self.mem[a];
                self.mem[a] = (v & !16) | (old & 16);
                if v & 128 != 0 && old & 128 == 0 {
                    // Wait for the ADC start bit before sampling the command.
                    if self.bit == 0 && self.mem[IO + 0x2d5] & 8 == 0 {
                        return;
                    }
                    let mut out = 0;
                    match self.bit {
                        0..=7 => {
                            self.serial =
                                (self.serial << 1) | ((self.mem[IO + 0x2d5] >> 3) & 1) as u16;
                            if self.bit == 7 {
                                let (x, y) = self.last_touch;
                                self.serial = match self.serial & 0xf0 {
                                    0xd0 => ((x.min(159) * 1023 + 79) / 159 * 4) as u16,
                                    0x90 => (((239 - y.min(239)) * 1023 + 119) / 239 * 4) as u16,
                                    _ => 0,
                                };
                            }
                        }
                        9..=20 => out = ((self.serial >> (20 - self.bit)) as u8 & 1) << 4,
                        _ => {}
                    }
                    self.mem[a] = (v & !16) | out;
                    self.bit = (self.bit + 1) % 24;
                }
            }
            0x300101 if v & 1 != 0 => self.nand.reset_ecc(&mut self.mem[EXT..]),
            0x1000082 => {
                if v & 1 != 0 && self.mem[a] & 1 == 0 {
                    self.latch = 0
                }
                if v & 1 == 0 && self.mem[a] & 1 != 0 {
                    self.mem[BOARD + 0x85] = 0
                }
                self.mem[a] = v
            }
            0x3a0202 if v == 4 => self.mem[a] = 8,
            0x40280..=0x40287 | 0x40246 => self.mem[a] &= !v,
            0x40242 => {
                self.mem[a] = (self.mem[a + 1] >> 3) & 7;
                for i in [
                    0x240, 0x248, 0x24a, 0x24c, 0x24e, 0x250, 0x252, 0x254, 0x256,
                ] {
                    self.mem[IO + i..IO + i + 2].copy_from_slice(&0x3c0u16.to_le_bytes());
                }
                self.mem[IO + 0x246] = 255;
                self.mem[IO + 0x244] |= 8;
                self.mem[IO + 0x287] |= 1;
            }
            0x40160..=0x4016c if a.is_multiple_of(4) => {
                self.mem[a] = v & 5;
                if v & 2 != 0 {
                    self.mem[a + 2] = self.mem[a + 1];
                    self.phase[6 + (a - 0x40160) / 4] = 0;
                }
            }
            0x48186..=0x481ae if a % 8 == 6 => {
                self.mem[a] = v & 0x7d;
                if v & 2 != 0 {
                    self.mem[a - 2..a].fill(0);
                    self.phase[(a - 0x48186) / 8] = 0
                }
            }
            0x4029a if !self.dma_busy => {
                self.dma_busy = true;
                for i in 0..4 {
                    if v & (1 << i) != 0 {
                        self.dma(i)
                    }
                }
                self.dma_busy = false;
            }
            _ => {
                if let Some(p) = self.mem.get_mut(a) {
                    *p = v
                }
            }
        }
    }
    fn dma(&mut self, i: u32) {
        let base = 0x48220 + i * 16;
        if self.load(base + 12, 1) & 1 == 0 {
            return;
        }
        let ctrl = self.load(base, 4);
        let mut src = self.load(base + 4, 4);
        let mut dst = self.load(base + 8, 4);
        let width = 1 + ((src >> 30) & 1);
        let mode = dst >> 30;
        let mut count = ctrl & 0xffffff;
        let units = match mode {
            0 => count.min(1),
            1 => count,
            2 if count >= 256 => (count - 1) % 256 + 1,
            _ => 0,
        };
        let advance = |addr: u32| match (addr >> 28) & 3 {
            0 => addr,
            1 => addr.wrapping_sub(width),
            _ => addr.wrapping_add(width),
        };
        for _ in 0..units {
            let data = self.load(src & 0xfffffff, width);
            if ctrl >> 31 != 0 {
                self.store(dst & 0xfffffff, data, width);
                dst = advance(dst)
            }
            src = advance(src);
        }
        if mode != 2 || src >> 28 & 3 != 2 {
            self.store(base + 4, src, 4)
        }
        if mode != 2 || dst >> 28 & 3 != 2 {
            self.store(base + 8, dst, 4)
        }
        count = count.saturating_sub(if mode == 2 { 256 } else { units });
        if count == 0 || mode == 2 && count < 256 {
            count = 0;
            self.mem[base as usize + 12] &= !1;
            self.mem[IO + 0x281] |= 1 << i;
        }
        self.store(base, count, 3);
    }
    fn tick(&mut self) {
        let io = &mut self.mem[IO..IO + 65536];
        let hz = if io[0x181] & 1 == 0 { HZ } else { 32768 };
        for i in 0..4 {
            let clock = io[0x14d + i / 2] >> (4 * (i % 2));
            let base = 0x160 + i * 4;
            if clock & 8 == 0 || io[base] & 1 == 0 {
                continue;
            }
            let select = clock & 7;
            let div = if io[0x146] & (1 << i) != 0 {
                1
            } else {
                (if i == 1 || i == 2 && select >= 6 {
                    32
                } else {
                    2
                }) << select
            };
            self.phase[6 + i] += 1000 * hz;
            let n = self.phase[6 + i] / (HZ * div);
            self.phase[6 + i] %= HZ * div;
            let left = io[base + 2] as u64 + 1;
            if n >= left {
                io[0x285] |= 1 << i;
                io[base + 2] = io[base + 1] - ((n - left) % (io[base + 1] as u64 + 1)) as u8;
            } else {
                io[base + 2] -= n as u8
            }
        }
        for i in 0..6 {
            let base = 0x8180 + i * 8;
            let clock = io[0x147 + i];
            let control = io[base + 6];
            if clock & 8 == 0 || control & 9 != 1 {
                continue;
            }
            let div = [1, 2, 4, 16, 64, 256, 1024, 4096][(clock & 7) as usize];
            self.phase[i] += 1000 * hz;
            let ticks = self.phase[i] / (HZ * div);
            self.phase[i] %= HZ * div;
            let read =
                |offset| u16::from_le_bytes([io[base + offset], io[base + offset + 1]]) as u64;
            let (a, b, prev) = (read(0), read(2), read(4));
            let mut now = prev + ticks;
            let shift = 4 * (i % 2);
            if prev < a && now >= a {
                io[0x282 + i / 2] |= 8 << shift
            }
            if prev < b && now >= b {
                io[0x282 + i / 2] |= 4 << shift;
                now %= b
            }
            io[base + 4..base + 6].copy_from_slice(&(now as u16).to_le_bytes());
        }
    }
    fn irq(&self) -> Option<(u32, u32)> {
        let io = &self.mem[IO..];
        for (reg, mask, vector, priority) in [
            (2, 4, 30, 12),
            (2, 8, 31, 12),
            (2, 64, 34, 13),
            (2, 128, 35, 13),
            (3, 4, 38, 14),
            (3, 64, 42, 15),
            (4, 4, 46, 16),
            (5, 1, 52, 18),
            (5, 2, 53, 18),
            (5, 4, 54, 18),
            (5, 8, 55, 18),
            (7, 1, 64, 21),
            (7, 4, 68, 24),
            (7, 16, 70, 26),
        ] {
            if io[0x270 + reg] & io[0x280 + reg] & mask != 0 {
                let level = (io[0x260 + priority / 2] >> (4 * (priority % 2))) & 15;
                return Some((vector, level.max(1) as u32));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::MODEL_9288;
    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and 9288S firmware"]
    fn boot_9288s_and_calibrate() {
        let model = &crate::model::MODEL_9288S;
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let image = crate::firmware::read_image(&root, model, "nand.bin").unwrap();
        let mut m = Machine::new(model, image).unwrap();
        for point in [(15, 23), (143, 215), (80, 120)] {
            for _ in 0..15 {
                m.run_frame()
            }
            m.set_touch(Some(point));
            for _ in 0..20 {
                m.run_frame()
            }
            m.set_touch(None);
            for _ in 0..15 {
                m.run_frame()
            }
        }
        // Calibration stores the three raw samples in screen order.
        let samples = &m.bus.ram[0x292328..0x292334];
        assert_eq!(samples[0..4], [8, 3, 232, 28]);
        assert_eq!(samples[4..8], [24, 16, 232, 15]);
        assert_eq!(samples[8..12], [192, 28, 56, 3]);
        assert_eq!(m.frame().geometry(), Geometry::rgb565(160, 240));
    }
    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and 9288T firmware"]
    fn boot_9288t_and_select_second_dictionary() {
        let model = &crate::model::MODEL_9288T;
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let image = crate::firmware::read_image(&root, model, "nand.bin").unwrap();
        let mut m = Machine::new(model, image).unwrap();
        for _ in 0..100 {
            m.run_frame()
        }
        assert_eq!(m.bus.mem[LCD + 0x42], 29);
        assert_eq!(m.bus.mem[LCD + 0x4c], 159);
        let mut press = |key| {
            m.set_key(Some(key));
            for _ in 0..12 {
                m.run_frame()
            }
            m.set_key(None);
            for _ in 0..24 {
                m.run_frame()
            }
            m.frame()
        };
        press(BbkKey::Enter);
        let first = press(BbkKey::Enter);
        let second = press(BbkKey::Right);
        assert_eq!(first.rgb(13, 22), Some(0));
        assert_eq!(second.rgb(90, 22), Some(0));
        assert_ne!(first.rgb(90, 22), second.rgb(90, 22));
    }
    #[test]
    fn rejects_a_partial_dump() {
        assert!(Machine::new(&MODEL_9288, vec![0; 240]).is_err());
    }
    #[test]
    fn scan_lines_distinguish_navigation_and_confirmation() {
        assert_eq!(matrix(BbkKey::Right, false), Some((7, 64)));
        assert_eq!(matrix(BbkKey::Enter, false), Some((1, 64)));
        assert_eq!(matrix(BbkKey::Exit, false), Some((0, 64)));
    }
    #[test]
    fn nand_program_erase_and_overlay() {
        let blank = || Nand::new(vec![255; nand::BLOCK], 0xadda8015);
        let mut chip = blank();
        chip.write(16, 0x80);
        for v in [3, 0, 2, 0, 0] {
            chip.write(32, v)
        }
        chip.write(0, 0x5a);
        chip.write(16, 0x10);
        let path = std::env::temp_dir().join(format!("bbk-{}-overlay.nand", std::process::id()));
        chip.save(&path).unwrap();
        let mut loaded = blank();
        loaded.restore(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let index = 2 * nand::PAGE + 3;
        assert_eq!(loaded.image[index], 0x5a);
        loaded.write(16, 0x60);
        loaded.write(32, 0);
        loaded.write(16, 0xd0);
        assert_eq!(loaded.image[index], 255);
    }
    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and 9288 firmware"]
    fn boot_9288_and_select_next_calendar_day() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let image = crate::firmware::read_image(&root, &MODEL_9288, "nand.bin").unwrap();
        let mut m = Machine::new(&MODEL_9288, image).unwrap();
        for _ in 0..100 {
            m.run_frame()
        }
        assert_eq!(m.bus.mem[LCD + 0x42], 39);
        let mut press = |key| {
            m.set_key(Some(key));
            for _ in 0..12 {
                m.run_frame()
            }
            m.set_key(None);
            for _ in 0..24 {
                m.run_frame()
            }
            m.frame()
        };
        let first = press(BbkKey::Enter);
        let second = press(BbkKey::Right);
        // The inverse-video selection wraps from Saturday to Sunday.
        for (x, y) in [(291, 93), (140, 119)] {
            assert_ne!(first.rgb(x, y), second.rgb(x, y));
        }
    }
}
