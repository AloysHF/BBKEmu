//! JZ4740 address space and RAM for the 9588.
//!
//! The CPU sees the standard MIPS32 segment map: kuseg (0x0000_0000..0x7fff_
//! ffff) and kseg2/3 (0xc000_0000+) go through the TLB, kseg0 (0x8000_0000)
//! maps to physical RAM cached, kseg1 (0xa000_0000) maps uncached. Physical
//! addresses are the low 29 bits (`addr & 0x1fff_ffff`), matching the SoC's
//! 512 MiB window.
//!
//! Device MMIO is dispatched through a [`Device`] trait; the machine installs
//! one window per peripheral at its physical base.

use super::cp0::{reg as c0, Cp0};
use super::tlb::Tlb;

/// RAM size: 64 MiB of SDRAM, mirrored across the 512 MiB physical window.
pub const RAM_SIZE: usize = 64 * 1024 * 1024;
const RAM_MASK: u32 = (RAM_SIZE as u32) - 1;

/// A memory-mapped device.
pub trait Device {
    /// Bring clocked registers up to the start of the accessing instruction.
    fn sync(&mut self, _elapsed: &mut u64) {}

    /// Read `size` bytes (1, 2 or 4) at the device-relative offset.
    fn read(&mut self, offset: u32, size: u32) -> u32;
    /// Write `size` bytes at the device-relative offset.
    fn write(&mut self, offset: u32, size: u32, value: u32);
}

/// One MMIO window.
struct Window {
    base: u32,
    size: u32,
    device: Box<dyn Device>,
}

/// Address translation result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Translate {
    Physical(u32),
    Adel,
    Ades,
    Tlbl,
    Tlbs,
}

/// One observed MMIO access (used by the headless boot probe).
#[derive(Clone, Copy, Debug)]
pub struct IoAccess {
    pub pc: u32,
    pub phys: u32,
    pub size: u32,
    pub value: u32,
    pub write: bool,
}

/// The JZ4740 memory bus.
pub struct Bus {
    /// The 9188 has a direct-mapped, big-endian CPU bus.
    pub(crate) big_endian: bool,
    /// Main SDRAM, mirrored across the physical window.
    pub ram: Vec<u8>,
    windows: Vec<Window>,
    first_device: u32,
    /// CPU clocks accumulated since the last peripheral update.
    pub(super) elapsed: u64,
    pub(super) resample_irq: bool,
    /// PC of the instruction currently executing, for I/O traces.
    pub trace_pc: u32,
    /// Record MMIO accesses when true.
    pub trace_io: bool,
    /// Capped log of MMIO accesses.
    pub io_log: Vec<IoAccess>,
    /// When set, only log accesses inside this physical window.
    pub trace_filter: Option<(u32, u32)>,
}

impl Default for Bus {
    fn default() -> Self {
        Self::new()
    }
}

impl Bus {
    pub fn new() -> Self {
        Self {
            big_endian: false,
            ram: vec![0; RAM_SIZE],
            windows: Vec::new(),
            first_device: u32::MAX,
            elapsed: 0,
            resample_irq: false,
            trace_pc: 0,
            trace_io: false,
            io_log: Vec::new(),
            trace_filter: None,
        }
    }

    pub(super) fn plain_sdram(&self) -> bool {
        !self.big_endian && self.first_device as usize >= RAM_SIZE && self.ram.len() == RAM_SIZE
    }

    /// Install a device at a physical window. Later windows take priority.
    pub fn map_device(&mut self, base: u32, size: u32, device: Box<dyn Device>) {
        self.first_device = self.first_device.min(base);
        self.windows.push(Window { base, size, device });
    }

    fn log_io(&mut self, phys: u32, size: u32, value: u32, write: bool) {
        if let Some((base, size_of)) = self.trace_filter {
            if phys < base || phys >= base.wrapping_add(size_of) {
                return;
            }
        }
        if self.trace_io && self.io_log.len() < 8192 {
            self.io_log.push(IoAccess {
                pc: self.trace_pc,
                phys,
                size,
                value,
                write,
            });
        }
    }

    /// Translate a virtual address using the CP0 and TLB.
    #[inline]
    pub fn translate(&self, vaddr: u32, store: bool, cp0: &Cp0, tlb: &Tlb) -> Translate {
        if self.big_endian {
            return Translate::Physical(vaddr & 0x1fff_ffff);
        }
        let region = vaddr >> 29;
        let physical = match region {
            0..=3 | 6 | 7 => {
                // kuseg and kseg2/3: through the TLB.
                let asid = (cp0.read(c0::ENTRYHI) & 0xff) as u8;
                match tlb.lookup(vaddr, asid) {
                    Some(hit) => (hit.pfn << 12) | (vaddr & 0xfff),
                    None => {
                        return if store {
                            Translate::Tlbs
                        } else {
                            Translate::Tlbl
                        }
                    }
                }
            }
            4 | 5 => vaddr & 0x1fff_ffff,
            _ => unreachable!(),
        };
        Translate::Physical(physical)
    }

    // RAM words are stored in host-independent little-endian order.
    // Reverse the byte lanes within a word on a big-endian bus.
    fn ram_index(&self, phys: u32, size: u32) -> usize {
        ((phys & RAM_MASK) ^ if self.big_endian { 4 - size } else { 0 }) as usize
    }

    /// Read a physical address of `size` bytes from RAM or a device.
    #[inline]
    pub fn read_phys(&mut self, phys: u32, size: u32) -> u32 {
        let phys = phys & 0x1fff_ffff;
        if phys < self.first_device {
            return read_le(&self.ram, self.ram_index(phys, size), size);
        }
        self.read_mapped(phys, size)
    }

    fn read_mapped(&mut self, phys: u32, size: u32) -> u32 {
        for window in self.windows.iter_mut().rev() {
            if phys >= window.base && phys < window.base.wrapping_add(window.size) {
                self.resample_irq = true;
                window.device.sync(&mut self.elapsed);
                let value = window.device.read(phys - window.base, size);
                self.log_io(phys, size, value, false);
                return value;
            }
        }
        let addr = self.ram_index(phys, size);
        read_le(&self.ram, addr, size)
    }

    /// Write a physical address of `size` bytes to RAM or a device.
    #[inline]
    pub fn write_phys(&mut self, phys: u32, size: u32, value: u32) {
        let phys = phys & 0x1fff_ffff;
        // The boot ROM's NAND geometry block is initialised before the first
        // stage runs. Keep it authoritative: the loader's ID probe derives a
        // different (wrong for this image) geometry and would otherwise
        // overwrite it before locating U-Boot.
        if !self.big_endian && matches!(phys, 0x12d4 | 0x12d8 | 0x12dc) {
            return;
        }
        if phys < self.first_device {
            let addr = self.ram_index(phys, size);
            write_le(&mut self.ram, addr, size, value);
            return;
        }
        self.write_mapped(phys, size, value)
    }

    fn write_mapped(&mut self, phys: u32, size: u32, value: u32) {
        for window in self.windows.iter_mut().rev() {
            if phys >= window.base && phys < window.base.wrapping_add(window.size) {
                self.resample_irq = true;
                window.device.sync(&mut self.elapsed);
                window.device.write(phys - window.base, size, value);
                self.log_io(phys, size, value, true);
                return;
            }
        }
        let addr = self.ram_index(phys, size);
        write_le(&mut self.ram, addr, size, value);
    }

    /// Copy bytes into physical RAM (boot ROM installs the loader here).
    pub fn load_phys(&mut self, phys: u32, bytes: &[u8]) {
        for (i, &byte) in bytes.iter().enumerate() {
            let addr = ((phys.wrapping_add(i as u32)) & RAM_MASK) as usize;
            self.ram[addr] = byte;
        }
    }
}

fn read_le(buf: &[u8], addr: usize, size: u32) -> u32 {
    match size {
        1 => buf.get(addr).copied().unwrap_or(0) as u32,
        2 => {
            let b = buf.get(addr..addr + 2).unwrap_or(&[0, 0]);
            u16::from_le_bytes([b[0], b[1]]) as u32
        }
        _ => {
            let b = buf.get(addr..addr + 4).unwrap_or(&[0, 0, 0, 0]);
            u32::from_le_bytes([b[0], b[1], b[2], b[3]])
        }
    }
}

fn write_le(buf: &mut [u8], addr: usize, size: u32, value: u32) {
    match size {
        1 => {
            if addr < buf.len() {
                buf[addr] = value as u8;
            }
        }
        2 => {
            if addr + 2 <= buf.len() {
                buf[addr..addr + 2].copy_from_slice(&(value as u16).to_le_bytes());
            }
        }
        _ => {
            if addr + 4 <= buf.len() {
                buf[addr..addr + 4].copy_from_slice(&value.to_le_bytes());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kseg_addresses_map_to_physical() {
        let bus = Bus::new();
        let cp0 = Cp0::new();
        let tlb = Tlb::new();
        assert_eq!(
            bus.translate(0x8000_1234, false, &cp0, &tlb),
            Translate::Physical(0x1234)
        );
        assert_eq!(
            bus.translate(0xb000_5678, false, &cp0, &tlb),
            Translate::Physical(0x1000_5678)
        );
    }

    #[test]
    fn kuseg_without_tlb_entry_misses() {
        let bus = Bus::new();
        let cp0 = Cp0::new();
        let tlb = Tlb::new();
        assert_eq!(
            bus.translate(0x0040_0000, false, &cp0, &tlb),
            Translate::Tlbl
        );
        assert_eq!(
            bus.translate(0x0040_0000, true, &cp0, &tlb),
            Translate::Tlbs
        );
    }

    #[test]
    fn ram_reads_and_writes_little_endian() {
        let mut bus = Bus::new();
        bus.write_phys(0x1000, 4, 0xdead_beef);
        assert_eq!(bus.read_phys(0x1000, 4), 0xdead_beef);
        assert_eq!(bus.read_phys(0x1000, 1), 0xef);
    }

    #[test]
    fn a_mapped_device_routes_its_window() {
        struct Counter(u32);
        impl Device for Counter {
            fn read(&mut self, offset: u32, _: u32) -> u32 {
                self.0 + offset
            }
            fn write(&mut self, offset: u32, _: u32, value: u32) {
                self.0 = value + offset;
            }
        }
        let mut bus = Bus::new();
        bus.map_device(0x1000, 0x100, Box::new(Counter(10)));
        bus.write_phys(0x1020, 4, 100);
        assert_eq!(bus.read_phys(0x1005, 4), 137);
        assert_eq!(bus.read_phys(0x2000, 4), 0);
    }
}
