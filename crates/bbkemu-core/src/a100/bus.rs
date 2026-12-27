//! The A100 board: a 6502-compatible CPU behind a paged bank controller,
//! 32 KiB of RAM, a 2 MiB flash chip and an 8 MiB ROM, driving a 160x96
//! monochrome panel.

use mos6502::memory::Bus;

/// Size of the program ROM in bytes.
pub const ROM_SIZE: usize = 8 * 1024 * 1024;
/// Size of the flash chip in bytes.
pub const FLASH_SIZE: usize = 2 * 1024 * 1024;
/// Size of the RAM in bytes.
pub const RAM_SIZE: usize = 32 * 1024;

/// CPU clock in hertz.
pub const CPU_HZ: u32 = 4_000_000;

/// The bus the A100 CPU sees.
///
/// The 16-bit address space is split into sixteen 4 KiB pages. Each page has
/// an entry in the A and B tables; the A entry selects the device (RAM,
/// flash, ROM) and the B entry the bank inside it. A few low addresses are
/// register windows into the bank controller.
pub struct A100Bus {
    /// Physical RAM.
    pub ram: Vec<u8>,
    /// Physical flash.
    pub flash: Vec<u8>,
    /// Program ROM.
    pub rom: Vec<u8>,
    a: [u8; 16],
    b: [u8; 16],
    cur: u8,
    /// Flash command state and step.
    flash_state: u8,
    flash_step: u8,
    /// Y index mirrored by the CPU wrapper for the pointer channel.
    pub y: u8,
}

impl A100Bus {
    pub fn new(rom: Vec<u8>, flash: Vec<u8>, ram: Vec<u8>) -> Self {
        let mut bus = Self {
            ram,
            flash,
            rom,
            a: [0; 16],
            b: [0; 16],
            cur: 0,
            flash_state: 0,
            flash_step: 1,
            y: 0,
        };
        bus.reset_banks();
        bus
    }

    /// Restore the power-on bank tables.
    pub fn reset_banks(&mut self) {
        self.a = [0; 16];
        self.b = [0; 16];
        self.a[5..13].fill(2);
        self.a[13..16].fill(0x0e);
        self.b[0..5].copy_from_slice(&[0, 1, 2, 3, 4]);
        self.b[5..13].copy_from_slice(&[0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab]);
        self.b[13..16].copy_from_slice(&[0xd8, 0xd9, 0xda]);
        self.cur = 0;
        self.flash_state = 0;
        self.flash_step = 1;
    }

    /// Current bank index.
    pub fn bank(&self) -> u8 {
        self.cur
    }

    /// The A table (device select per page).
    pub fn a_table(&self) -> [u8; 16] {
        self.a
    }

    /// The B table (bank select per page).
    pub fn b_table(&self) -> [u8; 16] {
        self.b
    }

    fn page(&self, addr: u16) -> usize {
        (addr >> 12) as usize
    }

    fn off(&self, addr: u16) -> usize {
        (addr & 0x0fff) as usize
    }

    fn rom_address(a: usize, b: usize, off: usize) -> usize {
        ((((a + 0xff8) << 8) + b) << 12).wrapping_add(off) & 0x7fff_ffff
    }

    fn flash_address(a: usize, b: usize, off: usize) -> usize {
        ((a - 2) << 20) | (b << 12) | off
    }

    fn read_mapped(&mut self, addr: u16) -> u8 {
        let p = self.page(addr);
        let a = self.a[p] as usize;
        let b = self.b[p] as usize;
        let off = self.off(addr);
        match a {
            0 => {
                let addr = (b << 12) | off;
                self.ram.get(addr).copied().unwrap_or(0)
            }
            1 => {
                let addr = Self::rom_address(a, b, off);
                self.rom.get(addr).copied().unwrap_or(0)
            }
            2 | 3 => {
                let addr = Self::flash_address(a, b, off);
                if addr <= 0x1f_ffff {
                    self.flash.get(addr).copied().unwrap_or(0)
                } else {
                    0
                }
            }
            _ => {
                let addr = Self::rom_address(a, b, off);
                self.rom.get(addr).copied().unwrap_or(0)
            }
        }
    }

    fn write_mapped(&mut self, addr: u16, value: u8) {
        let p = self.page(addr);
        let a = self.a[p] as usize;
        let b = self.b[p] as usize;
        let off = self.off(addr);
        match a {
            0 => {
                let addr = (b << 12) | off;
                if let Some(slot) = self.ram.get_mut(addr) {
                    *slot = value;
                }
            }
            2 | 3 => {
                let addr = Self::flash_address(a, b, off);
                self.flash_write(addr, value);
            }
            _ => {
                let addr = Self::rom_address(a, b, off);
                if let Some(slot) = self.rom.get_mut(addr) {
                    *slot = value;
                }
            }
        }
    }

    /// AMD/Fujitsu-style command state machine for the flash chip.
    fn flash_write(&mut self, addr: usize, value: u8) {
        if addr > 0x1f_ffff {
            return;
        }
        match self.flash_step {
            1 => {
                if addr == 0x5555 && value == 0xaa {
                    self.flash_step = 2;
                } else if value == 0xf0 {
                    self.flash_state = 0;
                }
            }
            2 => {
                if addr == 0x2aaa && value == 0x55 {
                    self.flash_step = 3;
                }
            }
            3 => {
                if addr == 0x5555 {
                    match value {
                        0x90 => {
                            self.flash_state = 2;
                            self.flash_step = 1;
                        }
                        0x98 => {
                            self.flash_state = 3;
                            self.flash_step = 1;
                        }
                        0xa0 => {
                            self.flash_state = 1;
                            self.flash_step = 4;
                        }
                        0xf0 => {
                            self.flash_state = 0;
                            self.flash_step = 1;
                        }
                        _ => self.flash_step = 4,
                    }
                }
            }
            4 => {
                if self.flash_state == 1 {
                    if let Some(slot) = self.flash.get_mut(addr) {
                        *slot = value;
                    }
                    self.flash_state = 0;
                    self.flash_step = 1;
                } else if addr == 0x5555 && value == 0xaa {
                    self.flash_step = 5;
                }
            }
            5 => {
                if addr == 0x2aaa && value == 0x55 {
                    self.flash_step = 6;
                }
            }
            6 => {
                match value {
                    0x10 => self.flash.fill(0xff),
                    0x30 => {
                        let base = addr & 0x1f_f000;
                        let end = (base + 0x1000).min(self.flash.len());
                        if base < self.flash.len() {
                            self.flash[base..end].fill(0xff);
                        }
                    }
                    0x50 => {
                        let base = addr & 0x1f_0000;
                        let end = (base + 0x10000).min(self.flash.len());
                        if base < self.flash.len() {
                            self.flash[base..end].fill(0xff);
                        }
                    }
                    _ => {}
                }
                self.flash_state = 0;
                self.flash_step = 1;
            }
            _ => {}
        }
    }
}

impl Bus for A100Bus {
    fn get_byte(&mut self, address: u16) -> u8 {
        match address {
            0x0003 => {
                let lo = self.ram[0x211] as usize + self.y as usize;
                let mid = (self.ram[0x212] as usize) << 8;
                let hi = ((self.ram[0x213] as usize + 0xff80) << 16) & 0x00ff_ffff;
                let p = hi + mid + lo;
                self.rom.get(p).copied().unwrap_or(0)
            }
            0x000c => self.cur,
            0x000d => self.b[self.cur as usize & 0x0f],
            0x000e => self.a[self.cur as usize & 0x0f],
            _ => self.read_mapped(address),
        }
    }

    fn set_byte(&mut self, address: u16, value: u8) {
        match address {
            0x000c => self.cur = value,
            0x000d => self.b[self.cur as usize & 0x0f] = value,
            0x000e => self.a[self.cur as usize & 0x0f] = value,
            _ => self.write_mapped(address, value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_on_tables_map_ram_flash_and_rom() {
        let bus = A100Bus::new(vec![0; ROM_SIZE], vec![0; FLASH_SIZE], vec![0; RAM_SIZE]);
        assert_eq!(
            bus.a_table(),
            [0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 0x0e, 0x0e, 0x0e]
        );
        assert_eq!(
            bus.b_table(),
            [0, 1, 2, 3, 4, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xd8, 0xd9, 0xda]
        );
    }

    #[test]
    fn bank_registers_are_visible_at_low_addresses() {
        let mut bus = A100Bus::new(vec![0; ROM_SIZE], vec![0; FLASH_SIZE], vec![0; RAM_SIZE]);
        bus.set_byte(0x000c, 3);
        assert_eq!(bus.get_byte(0x000c), 3);
        assert_eq!(bus.get_byte(0x000d), 3);
        assert_eq!(bus.get_byte(0x000e), 0);
        bus.set_byte(0x000d, 0x42);
        assert_eq!(bus.b_table()[3], 0x42);
        bus.set_byte(0x000e, 2);
        assert_eq!(bus.a_table()[3], 2);
    }

    #[test]
    fn a_ram_page_reads_and_writes_physical_ram() {
        let mut bus = A100Bus::new(vec![0; ROM_SIZE], vec![0; FLASH_SIZE], vec![0; RAM_SIZE]);
        // Page 2 has A=0, B=2: address 0x2008 is RAM[0x2008].
        bus.set_byte(0x2008, 0x5a);
        assert_eq!(bus.ram[0x2008], 0x5a);
        assert_eq!(bus.get_byte(0x2008), 0x5a);
    }

    /// Map page 12 onto flash bank 5 (so `0xc555` is flash `0x5555`) and
    /// page 9 onto flash bank 2 (so `0x9aaa` is flash `0x2aaa`).
    fn with_command_window() -> A100Bus {
        let mut bus = A100Bus::new(vec![0; ROM_SIZE], vec![0x12; FLASH_SIZE], vec![0; RAM_SIZE]);
        bus.a[12] = 2;
        bus.b[12] = 5;
        bus.a[9] = 2;
        bus.b[9] = 2;
        bus
    }

    #[test]
    fn chip_erase_returns_the_flash_to_ones() {
        let mut bus = with_command_window();
        for (addr, value) in [
            (0xc555, 0xaa),
            (0x9aaa, 0x55),
            (0xc555, 0x80),
            (0xc555, 0xaa),
            (0x9aaa, 0x55),
            (0xc555, 0x10),
        ] {
            bus.set_byte(addr, value);
        }
        assert!(bus.flash.iter().all(|&b| b == 0xff));
    }

    #[test]
    fn sector_erase_only_clears_its_sector() {
        let mut bus = with_command_window();
        // The command address is 0x5555, so the 4 KiB sector is 0x5000.
        for (addr, value) in [
            (0xc555, 0xaa),
            (0x9aaa, 0x55),
            (0xc555, 0x80),
            (0xc555, 0xaa),
            (0x9aaa, 0x55),
            (0xc555, 0x30),
        ] {
            bus.set_byte(addr, value);
        }
        assert!(bus.flash[0x5000..0x6000].iter().all(|&b| b == 0xff));
        assert_eq!(bus.flash[0x4fff], 0x12);
        assert_eq!(bus.flash[0x6000], 0x12);
    }
}
