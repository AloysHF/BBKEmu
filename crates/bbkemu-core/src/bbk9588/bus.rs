//! JZ4740 address space and RAM for the 9588.
//!
//! The CPU sees the standard MIPS32 segment map: kuseg (0x0000_0000..0x7fff_
//! ffff) goes through the TLB, kseg0 (0x8000_0000..0x9fff_ffff) maps to
//! physical RAM cached, kseg1 (0xa000_0000..0xbfff_ffff) maps uncached, and
//! kseg2/3 (0xc000_0000+) go through the TLB. Physical addresses here are the
//! low 29 bits (`addr & 0x1fff_ffff`), matching the SoC's 512 MiB window.
//!
//! Device MMIO is dispatched through a [`Device`] trait so the CPU core stays
//! independent of the individual peripherals.

use super::cp0::{exc, reg as c0, Cp0};
use super::tlb::Tlb;

/// RAM size: the JZ4740 in the 9588 has 64 MiB of SDRAM mirrored over the
/// 512 MiB physical window. We allocate 64 MiB and mask physical addresses.
pub const RAM_SIZE: usize = 64 * 1024 * 1024;
const RAM_MASK: u32 = (RAM_SIZE as u32) - 1;

/// A memory-mapped device the bus can dispatch reads and writes to.
pub trait Device {
    /// Read `size` bytes (1, 2 or 4) at the device-relative offset.
    fn read(&mut self, offset: u32, size: u32) -> u32;
    /// Write `size` bytes at the device-relative offset.
    fn write(&mut self, offset: u32, size: u32, value: u32);
}

/// Address translation result: a physical address, or an exception code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Translate {
    /// Translated physical address.
    Physical(u32),
    /// Address error on load.
    Adel,
    /// Address error on store.
    Ades,
    /// TLB miss on load.
    Tlbl,
    /// TLB miss on store.
    Tlbs,
}

/// The JZ4740 memory bus.
pub struct Bus<D: Device> {
    /// Main SDRAM, mirrored across the physical window.
    pub ram: Vec<u8>,
    /// The one device currently mapped (dynamically selected per access by
    /// the machine before calling the CPU; see `device_base`).
    pub device: Option<D>,
    /// Base physical address of the mapped device window.
    pub device_base: u32,
    pub device_size: u32,
}

impl<D: Device> Default for Bus<D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<D: Device> Bus<D> {
    pub fn new() -> Self {
        Self {
            ram: vec![0; RAM_SIZE],
            device: None,
            device_base: 0,
            device_size: 0,
        }
    }

    /// Install a device at a physical window.
    pub fn map_device(&mut self, base: u32, size: u32, device: D) {
        self.device_base = base;
        self.device_size = size;
        self.device = Some(device);
    }

    /// Take the device back (needed when the machine swaps windows).
    pub fn take_device(&mut self) -> Option<D> {
        self.device.take()
    }

    /// Translate a virtual address using the CP0 and TLB. `store` selects the
    /// TLB-miss/address-error code for writes. Aligned word accesses are
    /// required; the CPU checks alignment separately.
    pub fn translate(&self, vaddr: u32, store: bool, cp0: &Cp0, tlb: &Tlb) -> Translate {
        let region = vaddr >> 29;
        let physical = match region {
            // kuseg: through TLB.
            0..=3 => {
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
            // kseg0: cached, physical = addr - 0x8000_0000.
            4 | 5 => vaddr & 0x1fff_ffff,
            // kseg1: uncached, physical = addr - 0xa000_0000.
            6 | 7 => vaddr & 0x1fff_ffff,
            // kseg2/3: through TLB.
            _ => {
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
        };
        let _ = (exc::ADEL, exc::ADES); // doc linkage; codes live in cp0
        Translate::Physical(physical)
    }

    /// Read a physical address of `size` bytes from RAM or the mapped device.
    pub fn read_phys(&mut self, phys: u32, size: u32) -> u32 {
        let phys = phys & 0x1fff_ffff;
        if let Some(device) = self.device.as_mut() {
            if phys >= self.device_base && phys < self.device_base.wrapping_add(self.device_size) {
                return device.read(phys - self.device_base, size);
            }
        }
        let addr = (phys & RAM_MASK) as usize;
        read_le(&self.ram, addr, size)
    }

    /// Write a physical address of `size` bytes to RAM or the mapped device.
    pub fn write_phys(&mut self, phys: u32, size: u32, value: u32) {
        let phys = phys & 0x1fff_ffff;
        if let Some(device) = self.device.as_mut() {
            if phys >= self.device_base && phys < self.device_base.wrapping_add(self.device_size) {
                device.write(phys - self.device_base, size, value);
                return;
            }
        }
        let addr = (phys & RAM_MASK) as usize;
        write_le(&mut self.ram, addr, size, value);
    }

    /// Copy bytes into physical RAM (used by the boot ROM to install the
    /// first-stage loader).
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

    struct NullDevice;
    impl Device for NullDevice {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            0
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {}
    }

    #[test]
    fn kseg_addresses_map_to_physical() {
        let bus = Bus::<NullDevice>::new();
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
        let bus = Bus::<NullDevice>::new();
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
        let mut bus = Bus::<NullDevice>::new();
        bus.write_phys(0x1000, 4, 0xdead_beef);
        assert_eq!(bus.read_phys(0x1000, 4), 0xdead_beef);
        assert_eq!(bus.read_phys(0x1000, 1), 0xef);
        bus.write_phys(0x1000, 1, 0x12);
        assert_eq!(bus.read_phys(0x1000, 4), 0xdead_be12);
    }
}
