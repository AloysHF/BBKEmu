//! Memory bus of the BBK 7980.
//!
//! Unlike the A-series machines the 7980 does not bank-switch 4 KiB pages from
//! page-0 registers. It relocates two windows instead:
//!
//! ```text
//! 0x0000-0x007F   on-chip I/O registers (128 bytes)
//! 0x0080-0x3FFF   on-chip RAM (16 KiB, stack and zero page live here)
//! 0x4000-0x7FFF   program window, 16 KiB of the 512 KiB NOR at (PRR ^ 1) * 16 KiB
//! 0x8000-0xFFFF   data window, 32 KiB of external space at DRR * 32 KiB
//! ```
//!
//! The external space behind the data window holds the 512 KiB NOR, the
//! 128 KiB SRAM and the NAND window:
//!
//! ```text
//! 0x000000-0x3FFFFF   NOR (512 KiB, mirrored below 0x400000)
//! 0x400000-0x7FFFFF   SRAM (128 KiB, mirrored across the 4 MiB span)
//! 0x500000-0x50FFFF   NAND data / address / command registers
//! ```
//!
//! The program window is exclusive-ORed with one because the boot code starts
//! executing in the half of the bank pair that holds the reset vector, and the
//! firmware's relocation helper assumes the partner half follows.

use mos6502::memory::Bus;

use crate::bbk7980::audio::Psg;
use crate::bbk7980::nand::Nand;

/// Size of the NOR flash that holds the firmware.
pub const NOR_SIZE: usize = 0x80000;
/// Size of the external SRAM.
pub const SRAM_SIZE: usize = 0x20000;
/// Size of the on-chip RAM.
pub const IRAM_SIZE: usize = 0x4000;
/// Size of the I/O register window.
pub const IO_SIZE: usize = 0x80;

/// I/O register addresses inside the first 128 bytes of the address space.
pub mod register {
    /// Port 0: key-matrix row inputs.
    pub const PORT_KEY_ROW: u16 = 0x00;
    /// Port 1: key-matrix column drive, active low.
    pub const PORT_KEY_COLUMN: u16 = 0x01;
    /// Port 2..4: touch pen and battery inputs.
    pub const PORT_3: u16 = 0x03;
    /// Direction register of port 0; ports 0-4 are at `PORT_DIR + n`.
    pub const PORT_DIR: u16 = 0x08;
    /// First tone channel (two channels, two bytes each).
    pub const TONE_CHANNEL: u16 = 0x10;
    /// Tone enable and clock select.
    pub const TONE_CONTROL: u16 = 0x16;
    /// Tone volume, four bits per channel.
    pub const TONE_VOLUME: u16 = 0x17;
    /// Base-timer enable and interrupt mask.
    pub const BASE_TIMER_CONTROL: u16 = 0x20;
    /// Base-timer underflow flags (write 1 to clear).
    pub const BASE_TIMER_STATUS: u16 = 0x21;
    /// Free-running counter, high byte; advances every 256 CPU cycles.
    pub const TIMER_COUNTER: u16 = 0x23;
    /// Programmable timer 0/1 reload values.
    pub const TIMER_RELOAD: u16 = 0x24;
    /// DMA source address, low byte first.
    pub const DMA_SOURCE: u16 = 0x28;
    /// DMA destination address, low byte first.
    pub const DMA_DESTINATION: u16 = 0x2a;
    /// DMA count low byte; writing here starts the transfer.
    pub const DMA_COUNT: u16 = 0x2c;
    /// DMA count high nibble, direction and repeat flag.
    pub const DMA_CONTROL: u16 = 0x2d;
    /// SYS-bank select for interrupt service.
    pub const INTERRUPT_BANK: u16 = 0x30;
    /// Interrupt service bank (IRR).
    pub const IRR: u16 = 0x31;
    /// Program relocation register (PRR), low byte first.
    pub const PRR: u16 = 0x32;
    /// Data relocation register (DRR), low byte first.
    pub const DRR: u16 = 0x34;
    /// DMA bank, low byte first.
    pub const DMA_BANK: u16 = 0x36;
    /// Interrupt request flags, 16 bits.
    pub const IREQ: u16 = 0x3c;
    /// Interrupt enable mask, 16 bits.
    pub const IENA: u16 = 0x3e;
    /// LCD framebuffer base address, low byte first.
    pub const LCD_BASE: u16 = 0x40;
    /// LCD bytes per line divided by two.
    pub const LCD_PITCH: u16 = 0x42;
    /// LCD control: bits 2-3 select the bit depth.
    pub const LCD_CONTROL: u16 = 0x47;
    /// UART data register.
    pub const UART: u16 = 0x64;
}

/// Interrupt levels used by the board.
pub mod irq {
    /// Key press or pen interrupt.
    pub const KEY: u8 = 4;
    /// Base timer underflow.
    pub const BASE_TIMER: u8 = 5;
    /// LCD frame start.
    pub const LCD: u8 = 6;
    /// Serial transmit complete.
    pub const UART_TX: u8 = 10;
    /// Serial receive ready.
    pub const UART_RX: u8 = 11;
}

/// CPU clock, in cycles per second.
pub const CPU_HZ: u32 = 4_000_000;

/// Cycles the UART takes to move one byte.
const UART_CYCLES: u64 = 400;

/// Memory and I/O of a 7980 board.
pub struct Memory7980 {
    nor: Vec<u8>,
    sram: Vec<u8>,
    iram: Vec<u8>,
    io: [u8; IO_SIZE],
    keys: [u8; 8],
    pins: [u8; 5],
    nand: Nand,
    flash_id: bool,
    /// Set while an interrupt handler runs; makes program fetches use the
    /// interrupt bank when the firmware has enabled it.
    irq_service: bool,
    /// CPU cycles executed so far.
    pub clocks: u64,
    next_base_timer: [u64; 5],
    next_timer: [u64; 2],
    next_lcd: u64,
    uart_rx: Vec<u8>,
    uart_tx: Vec<u8>,
    uart_latch: u8,
    uart_ready: bool,
    uart_busy: bool,
    next_rx: u64,
    next_tx: u64,
    audio: Psg,
}

impl Memory7980 {
    /// A board with `nor` installed as firmware and `nand` as the device image.
    pub fn new(nor: &[u8], nand: Option<&[u8]>) -> Self {
        let mut board = Self {
            nor: vec![0xFF; NOR_SIZE],
            sram: vec![0; SRAM_SIZE],
            iram: vec![0; IRAM_SIZE],
            io: [0; IO_SIZE],
            keys: [0; 8],
            pins: [0xFF; 5],
            nand: nand.map_or_else(Nand::new, Nand::from_image),
            flash_id: false,
            irq_service: false,
            clocks: 0,
            next_base_timer: [0; 5],
            next_timer: [0; 2],
            next_lcd: 0,
            uart_rx: Vec::new(),
            uart_tx: Vec::new(),
            uart_latch: 0,
            uart_ready: false,
            uart_busy: false,
            next_rx: 0,
            next_tx: 0,
            audio: Psg::new(),
        };
        let len = nor.len().min(NOR_SIZE);
        board.nor[..len].copy_from_slice(&nor[..len]);
        board.reset();
        board
    }

    /// Power-on state: registers cleared, LCD disabled until the firmware
    /// enables it, keys released.
    pub fn reset(&mut self) {
        self.io.fill(0);
        self.iram.fill(0);
        self.sram.fill(0);
        self.pins.fill(0xFF);
        self.keys = [0; 8];
        self.flash_id = false;
        self.irq_service = false;
        self.clocks = 0;
        self.next_base_timer = [0; 5];
        self.next_timer = [0; 2];
        self.uart_rx.clear();
        self.uart_tx.clear();
        self.uart_ready = false;
        self.uart_busy = false;
        self.next_rx = 0;
        self.next_tx = 0;
        // The firmware checks bit 7 to decide whether the panel is powered;
        // the stock boot code finds it set and turns the panel on itself.
        self.io[register::LCD_CONTROL as usize] = 0x80;
        self.next_lcd = 0;
        self.audio.reset();
    }

    /// Mix one block of the board's tone output at 44.1 kHz mono.
    pub fn mix_audio(&mut self, out: &mut [f32]) {
        self.audio.mix(out);
    }

    /// Number of generated samples waiting to be mixed.
    pub fn audio_queued(&self) -> usize {
        self.audio.queued_frames()
    }

    /// The firmware currently installed.
    pub fn nor(&self) -> &[u8] {
        &self.nor
    }

    /// External SRAM, saved between sessions because the dictionary keeps its
    /// settings there.
    pub fn sram(&self) -> &[u8] {
        &self.sram
    }

    /// On-chip RAM, which holds the zero page, the stack and the boot code's
    /// working set.
    pub fn iram(&self) -> &[u8] {
        &self.iram
    }

    /// The 128 I/O registers.
    pub fn io(&self) -> &[u8] {
        &self.io
    }

    /// NAND image, saved between sessions.
    pub fn nand(&self) -> &Nand {
        &self.nand
    }

    /// Replace the NAND image.
    pub fn set_nand(&mut self, image: &[u8]) {
        self.nand = Nand::from_image(image);
    }

    /// Translate a CPU address to external space. `vector` selects the mapping
    /// used for interrupt vectors: the hardware always fetches those through
    /// the program window, even for `0xFFFx`.
    fn physical(&self, addr: u16, vector: bool) -> u32 {
        if (0x4000..0x8000).contains(&addr) || vector {
            let bank = if self.irq_service && (self.io[register::INTERRUPT_BANK as usize] & 2) != 0
            {
                u16::from(self.io[register::IRR as usize])
            } else {
                u16::from(self.io[register::PRR as usize])
                    | (u16::from(self.io[register::PRR as usize + 1] & 0x0F) << 8)
            };
            (u32::from(bank ^ 1) << 14) | u32::from(addr & 0x3FFF)
        } else {
            let bank = u16::from(self.io[register::DRR as usize])
                | (u16::from(self.io[register::DRR as usize + 1] & 0x07) << 8);
            (u32::from(bank) << 15) | u32::from(addr & 0x7FFF)
        }
    }

    fn external_read(&mut self, addr: u32) -> u8 {
        if addr & 0xFF_0000 == 0x50_0000 {
            return self.nand.read();
        }
        if addr < 0x40_0000 {
            if self.flash_id {
                return if addr & 1 != 0 { 0xA4 } else { 0x01 };
            }
            return self.nor[(addr as usize) & (NOR_SIZE - 1)];
        }
        if addr < 0x80_0000 {
            return self.sram[((addr - 0x40_0000) as usize) & (SRAM_SIZE - 1)];
        }
        0xFF
    }

    fn external_write(&mut self, addr: u32, value: u8) {
        if addr & 0xFF_0000 == 0x50_0000 {
            self.nand.write((addr & 0xFFFF) as u16, value);
        } else if addr < 0x40_0000 {
            // NOR is read-only apart from the software-ID latch the firmware
            // uses to identify the chip.
            match value {
                0x90 => self.flash_id = true,
                0xF0 => self.flash_id = false,
                _ => {}
            }
        } else if addr < 0x80_0000 {
            self.sram[((addr - 0x40_0000) as usize) & (SRAM_SIZE - 1)] = value;
        }
    }

    /// Read a port register: driven bits come from the register, the rest from
    /// the pins. Port 0 additionally pulls a row low for every selected column.
    fn read_port(&self, port: u16) -> u8 {
        let direction = self.io[register::PORT_DIR as usize + port as usize];
        let index = port as usize;
        let mut input = self.pins[index];
        if port == 0 {
            let column_select = self.io[register::PORT_KEY_COLUMN as usize];
            for (row, key) in self.keys.iter().enumerate() {
                if column_select & (1 << row) == 0 {
                    input &= !key;
                }
            }
        }
        (self.io[index] & direction) | (input & !direction)
    }

    /// Read a 16-bit little-endian value through the bus.
    pub fn read16(&mut self, addr: u16) -> u16 {
        let low = self.read(addr);
        let high = self.read(addr.wrapping_add(1));
        u16::from(low) | (u16::from(high) << 8)
    }

    /// Read an I/O register without any of the read-side effects.
    pub fn io_byte(&self, addr: u16) -> u8 {
        self.io[addr as usize]
    }

    /// Read an instruction byte without the read-side effects of the bus.
    ///
    /// The firmware copies routines into the external SRAM and then executes
    /// them through the data window, so a peek has to follow the same
    /// relocation as a real fetch. Only the NAND is left alone: reading it
    /// advances the chip's internal pointer, so it peeks as `0xFF`.
    pub fn peek_code(&self, addr: u16) -> u8 {
        self.peek(addr, false)
    }

    /// Read a byte through the relocation windows without side effects.
    pub fn peek(&self, addr: u16, vector: bool) -> u8 {
        if addr < IO_SIZE as u16 {
            return self.io[addr as usize];
        }
        if addr < IRAM_SIZE as u16 {
            return self.iram[addr as usize];
        }
        let physical = self.physical(addr, vector);
        if physical & 0xFF_0000 == 0x50_0000 {
            // The NAND pointer would move on a real read.
            return 0xFF;
        }
        if physical < 0x40_0000 {
            if self.flash_id {
                return if physical & 1 != 0 { 0xA4 } else { 0x01 };
            }
            return self.nor[(physical as usize) & (NOR_SIZE - 1)];
        }
        if physical < 0x80_0000 {
            return self.sram[((physical - 0x40_0000) as usize) & (SRAM_SIZE - 1)];
        }
        0xFF
    }

    /// Fetch an interrupt vector: always through the program window.
    pub fn vector(&mut self, addr: u16) -> u16 {
        let low = self.external_read(self.physical(addr, true));
        let high = self.external_read(self.physical(addr.wrapping_add(1), true));
        u16::from(low) | (u16::from(high) << 8)
    }

    /// Press or release a key-matrix contact.
    pub fn set_key(&mut self, row: usize, column: usize, down: bool) {
        if row >= 8 || column >= 8 {
            return;
        }
        if down {
            self.keys[row] |= 1 << column;
        } else {
            self.keys[row] &= !(1 << column);
        }
        self.request_irq(irq::KEY);
    }

    /// Whether the key at `row`/`column` is held down.
    pub fn key(&self, row: usize, column: usize) -> bool {
        row < 8 && column < 8 && self.keys[row] & (1 << column) != 0
    }

    /// Raise an interrupt level.
    pub fn request_irq(&mut self, level: u8) {
        if level < 16 {
            let index = register::IREQ as usize + usize::from(level / 8);
            self.io[index] |= 1 << (level % 8);
        }
    }

    /// The highest-priority enabled and requested interrupt, if any. The
    /// status chip ranks the high byte above the low one and, inside a byte,
    /// the lowest bit first.
    pub fn pending_irq(&self) -> Option<u8> {
        let request = self.io[register::IREQ as usize] as u16
            | (u16::from(self.io[register::IREQ as usize + 1]) << 8);
        let enable = self.io[register::IENA as usize] as u16
            | (u16::from(self.io[register::IENA as usize + 1]) << 8);
        let active = request & enable;
        if active == 0 {
            return None;
        }
        let start = if active & 0xFF00 != 0 { 8 } else { 0 };
        (start..start + 8).find(|level| active & (1 << level) != 0)
    }

    /// Clear one requested interrupt level.
    pub fn acknowledge_irq(&mut self, level: u8) {
        let index = register::IREQ as usize + usize::from(level / 8);
        self.io[index] &= !(1 << (level % 8));
    }

    /// Whether the CPU is currently servicing an interrupt.
    pub fn irq_service(&self) -> bool {
        self.irq_service
    }

    /// Mark the start or the end of interrupt service.
    pub fn set_irq_service(&mut self, value: bool) {
        self.irq_service = value;
    }

    /// Queue bytes for the guest to read from the serial port.
    pub fn uart_push(&mut self, bytes: &[u8]) {
        self.uart_rx.extend_from_slice(bytes);
    }

    /// Bytes the guest has written to the serial port and the host has not
    /// collected yet.
    pub fn uart_take(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.uart_tx)
    }

    /// Advance the board's timers and serial port to the current cycle count.
    pub fn tick(&mut self) {
        if self.uart_busy && self.clocks >= self.next_tx {
            self.uart_busy = false;
            self.request_irq(irq::UART_TX);
        }
        if !self.uart_ready && !self.uart_rx.is_empty() && self.clocks >= self.next_rx {
            self.uart_latch = self.uart_rx.remove(0);
            self.uart_ready = true;
            self.request_irq(irq::UART_RX);
        }
        if self.uart_ready {
            self.request_irq(irq::UART_RX);
        }

        const DIVISORS: [u32; 5] = [16384, 4096, 512, 128, 16];
        for (index, divisor) in DIVISORS.iter().enumerate() {
            if self.clocks >= self.next_base_timer[index] {
                let period = u64::from(CPU_HZ) * u64::from(*divisor) / 32768;
                self.next_base_timer[index] = self.clocks + period;
                self.io[register::BASE_TIMER_STATUS as usize] |= 1 << index;
                if self.io[register::BASE_TIMER_CONTROL as usize] & (1 << index) != 0 {
                    self.request_irq(irq::BASE_TIMER);
                }
            }
        }

        for index in 0..2 {
            if self.clocks >= self.next_timer[index] {
                self.next_timer[index] = self.clocks + u64::from(CPU_HZ) / 100;
                if self.io[register::TIMER_RELOAD as usize + index * 2] & 0x07 != 0 {
                    self.request_irq(2 + index as u8);
                }
            }
        }

        if self.clocks >= self.next_lcd {
            self.next_lcd = self.clocks + u64::from(CPU_HZ) / 60;
            if self.io[register::LCD_CONTROL as usize] & 0x80 == 0 {
                self.request_irq(irq::LCD);
            }
        }

        self.audio.sync(self.clocks, &self.io);
    }

    /// Run a DMA transfer. The count register holds the low byte that starts
    /// the transfer plus the high nibble and the flags.
    fn dma(&mut self, low: u8) {
        let mut source = self.read16(register::DMA_SOURCE);
        let mut destination = self.read16(register::DMA_DESTINATION);
        let control = self.io[register::DMA_CONTROL as usize];
        let count = (u32::from(control & 0x0F) << 8 | u32::from(low)) + 1;
        let mut bank = self.io[register::DMA_BANK as usize] as u32
            | (u32::from(self.io[register::DMA_BANK as usize + 1] & 0x07) << 8);
        let fixed_destination = control & 0x10 != 0;

        for _ in 0..count {
            let value = if source >= 0x8000 {
                self.external_read((bank << 15) | u32::from(source & 0x7FFF))
            } else {
                self.read(source)
            };
            self.write(destination, value);
            let (next, carry) = source.overflowing_add(1);
            source = if carry { 0x8000 } else { next };
            if carry {
                bank = (bank + 1) & 0x7FF;
            }
            if !fixed_destination {
                destination = destination.wrapping_add(1);
            }
        }

        self.io[register::DMA_SOURCE as usize] = source as u8;
        self.io[register::DMA_SOURCE as usize + 1] = (source >> 8) as u8;
        self.io[register::DMA_DESTINATION as usize] = destination as u8;
        self.io[register::DMA_DESTINATION as usize + 1] = (destination >> 8) as u8;
        self.io[register::DMA_BANK as usize] = bank as u8;
        self.io[register::DMA_BANK as usize + 1] = (bank >> 8) as u8;
    }

    /// Read one byte from the CPU's address space.
    pub fn read(&mut self, addr: u16) -> u8 {
        if addr < IO_SIZE as u16 {
            if addr < 5 {
                return self.read_port(addr);
            }
            match addr {
                register::INTERRUPT_BANK => return self.io[addr as usize] | 1,
                register::TIMER_COUNTER => return (self.clocks / 256) as u8,
                // Port 0 status bits read back as zero.
                0x39 => return 0,
                // Bit 4 reads high: the firmware polls it while probing.
                0x61 => return self.io[0x61] | 0x10,
                register::UART => {
                    self.uart_ready = false;
                    self.next_rx = self.clocks + UART_CYCLES;
                    return self.uart_latch;
                }
                _ => return self.io[addr as usize],
            }
        }
        if addr < 0x4000 {
            return self.iram[addr as usize];
        }
        // Interrupt vectors are always fetched through the program window, and
        // the machine places them anywhere from 0xFFDE upwards.
        let vector = addr >= 0xFFC0;
        let physical = self.physical(addr, vector);
        self.external_read(physical)
    }

    /// Write one byte to the CPU's address space.
    pub fn write(&mut self, addr: u16, value: u8) {
        if addr < IO_SIZE as u16 {
            // Catch the generator up before a tone register changes so the
            // waveform stays continuous across the write.
            let tone_register = (0x10..=0x14).contains(&addr)
                || addr == register::TONE_CONTROL
                || addr == register::TONE_VOLUME;
            if tone_register {
                self.audio.sync(self.clocks, &self.io);
            }
            let previous = self.io[addr as usize];
            match addr {
                0x3C | 0x3D => {
                    self.io[addr as usize] &= value;
                    return;
                }
                register::BASE_TIMER_STATUS => {
                    // Writing a one clears the underflow flag.
                    if value & 0x80 != 0 {
                        self.io[addr as usize] = 0;
                        return;
                    }
                }
                register::UART => {
                    self.uart_tx.push(value);
                    self.uart_busy = true;
                    self.next_tx = self.clocks + UART_CYCLES;
                }
                _ => {}
            }
            self.io[addr as usize] = value;
            if addr == register::TONE_CONTROL {
                self.audio.enable_changed(previous, value);
            }
            if addr == register::DMA_COUNT {
                self.dma(value);
            }
            return;
        }
        if addr < 0x4000 {
            self.iram[addr as usize] = value;
            return;
        }
        let physical = self.physical(addr, false);
        self.external_write(physical, value);
    }
}

impl Bus for Memory7980 {
    fn get_byte(&mut self, address: u16) -> u8 {
        self.read(address)
    }

    fn set_byte(&mut self, address: u16, value: u8) {
        self.write(address, value);
    }

    fn irq_pending(&mut self) -> bool {
        self.pending_irq().is_some()
    }

    /// The 7980 does not vector every interrupt through `0xFFFE`. The status
    /// chip numbers its 16 sources and the handler addresses run backwards
    /// from `0xFFFE`, three slots per level, so the vector *address* has to be
    /// computed when the interrupt is taken. Acknowledging the source is part
    /// of taking the interrupt: the flag is edge-cleared, never level-held.
    fn irq_vector(&mut self) -> u16 {
        let level = self.pending_irq().unwrap_or(0);
        self.irq_service = true;
        self.acknowledge_irq(level);
        0xFFFEu16.wrapping_sub((u16::from(level) + 3) << 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board() -> Memory7980 {
        Memory7980::new(&[], None)
    }

    /// The program window is XORed with one, so PRR 0 reaches the second
    /// 16 KiB half of the NOR and PRR 1 the first.
    #[test]
    fn the_program_window_xors_the_bank() {
        let mut board = board();
        board.nor[0x4000] = 0x42;
        board.nor[0x0000] = 0x24;
        board.io[register::PRR as usize] = 0;
        assert_eq!(board.read(0x4000), 0x42);
        board.io[register::PRR as usize] = 1;
        assert_eq!(board.read(0x4000), 0x24);
    }

    /// The data window is a full 32 KiB and follows DRR.
    #[test]
    fn the_data_window_follows_the_relocation_register() {
        let mut board = board();
        board.nor[0x0000] = 0x11;
        board.nor[0x8000] = 0x22;
        board.io[register::DRR as usize] = 0;
        assert_eq!(board.read(0x8000), 0x11);
        board.io[register::DRR as usize] = 1;
        assert_eq!(board.read(0x8000), 0x22);
    }

    /// SRAM is mirrored across its 4 MiB span, so the firmware's two 64 KiB
    /// allocation arenas alias as the hardware does.
    #[test]
    fn sram_mirrors_across_the_external_span() {
        let mut board = board();
        board.external_write(0x40_0100, 0x5A);
        assert_eq!(board.external_read(0x42_0100), 0x5A);
    }

    /// Interrupts rank the high byte above the low byte.
    #[test]
    fn the_high_interrupt_byte_wins() {
        let mut board = board();
        board.io[register::IENA as usize] = 0xFF;
        board.io[register::IENA as usize + 1] = 0x03;
        board.request_irq(4);
        board.request_irq(9);
        assert_eq!(board.pending_irq(), Some(9));
        board.acknowledge_irq(9);
        assert_eq!(board.pending_irq(), Some(4));
    }

    /// A key is only visible while its row is driven low; the firmware scans
    /// one row at a time and reads the eight columns of that row back.
    #[test]
    fn only_selected_key_rows_are_pulled_low() {
        let mut board = board();
        board.io[register::PORT_KEY_COLUMN as usize] = 0xFF;
        board.io[register::PORT_DIR as usize] = 0x00;
        board.set_key(2, 3, true);
        assert_eq!(
            board.read(register::PORT_KEY_ROW) & 0x08,
            0x08,
            "an undriven row must not show the key"
        );

        board.io[register::PORT_KEY_COLUMN as usize] = !(1 << 2);
        assert_eq!(board.read(register::PORT_KEY_ROW) & 0x08, 0x00);
        board.set_key(2, 3, false);
        assert_eq!(board.read(register::PORT_KEY_ROW) & 0x08, 0x08);
    }
}
