//! JZ4740 multimedia card (SD) controller.
//!
//! The 9588 firmware initialises the card slot during boot even when nothing
//! is inserted, so the controller has to answer the command handshake and
//! report the clock as running. Media itself is not attached by default: a
//! read returns zeros, exactly like an empty slot, and the firmware falls back
//! to its NAND content.
//!
//! Transfers are performed by the DMAC. The controller only records which
//! direction is pending; [`Msc::begin_dma`] hands that to the DMA engine and
//! [`Msc::finish_dma`] raises the data-ready bits the driver polls.

/// MSC register offsets.
pub mod reg {
    pub const STRPCL: u32 = 0x00;
    pub const STAT: u32 = 0x04;
    pub const RESTO: u32 = 0x10;
    pub const RDTO: u32 = 0x14;
    pub const IMASK: u32 = 0x24;
    pub const IREG: u32 = 0x28;
    pub const CMD: u32 = 0x2c;
    pub const ARG: u32 = 0x30;
    pub const RES: u32 = 0x34;

    /// Reset values.
    pub const STAT_RESET: u32 = 0x40;
    pub const RESTO_RESET: u32 = 0x40;
    pub const RDTO_RESET: u32 = 0xffff;
    pub const IMASK_RESET: u32 = 0xff;
    /// Status bits.
    pub const STAT_CLOCK_EN: u32 = 0x800;
    pub const STAT_CLOCK_STOP: u32 = 0x100;
    /// `STRPCL` value that starts a command.
    pub const STRPCL_START: u32 = 0x06;
    /// Interrupt bits the controller owns.
    pub const INTERRUPT_MASK: u32 = 0xff;
    /// `IREG` bits that mirror the data-ready handshake.
    pub const DATA_READY_MASK: u32 = 0x03;
}

/// Card commands that move data through the DMA engine.
pub mod cmd {
    pub const READ_SINGLE_BLOCK: u32 = 0x11;
    pub const READ_MULTIPLE_BLOCK: u32 = 0x12;
    pub const WRITE_BLOCK: u32 = 0x18;
    pub const WRITE_MULTIPLE_BLOCK: u32 = 0x19;
}

const RESPONSE_BYTES: usize = 16;
const REG_BYTES: usize = 0x1000;
const REG_COUNT: usize = REG_BYTES / 4;

/// Width mask for one MMIO access.
pub fn lane_mask(size: u32) -> u32 {
    match size {
        1 => 0xff,
        2 => 0xffff,
        _ => 0xffff_ffff,
    }
}

/// A block transfer the DMA engine has to carry out on the controller's
/// behalf.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MscTransfer {
    /// True for card-to-memory, false for memory-to-card.
    pub read: bool,
    pub lba: u32,
    pub bytes: u32,
    pub command: u32,
    pub argument: u32,
}

/// The card controller register file plus its command handshake.
pub struct Msc {
    regs: [u32; REG_COUNT],
    response: [u8; RESPONSE_BYTES],
    response_index: usize,
    response_len: usize,
    read_pending: bool,
    write_pending: bool,
    data_ready: bool,
    /// Diagnostics for the headless probe.
    pub last_command: u32,
    pub last_argument: u32,
    pub transfer_count: u32,
}

impl Default for Msc {
    fn default() -> Self {
        Self::new()
    }
}

impl Msc {
    pub fn new() -> Self {
        let mut msc = Self {
            regs: [0; REG_COUNT],
            response: [0; RESPONSE_BYTES],
            response_index: 0,
            response_len: 0,
            read_pending: false,
            write_pending: false,
            data_ready: false,
            last_command: 0,
            last_argument: 0,
            transfer_count: 0,
        };
        msc.reset();
        msc
    }

    fn reset(&mut self) {
        self.regs = [0; REG_COUNT];
        self.response = [0; RESPONSE_BYTES];
        self.response_index = 0;
        self.response_len = 0;
        self.read_pending = false;
        self.write_pending = false;
        self.data_ready = false;
        self.regs[reg::STAT as usize / 4] = reg::STAT_RESET;
        self.regs[reg::RESTO as usize / 4] = reg::RESTO_RESET;
        self.regs[reg::RDTO as usize / 4] = reg::RDTO_RESET;
        self.regs[reg::IMASK as usize / 4] = reg::IMASK_RESET;
    }

    fn get(&self, offset: u32) -> u32 {
        self.regs.get(offset as usize / 4).copied().unwrap_or(0)
    }

    fn set(&mut self, offset: u32, value: u32) {
        if let Some(reg) = self.regs.get_mut(offset as usize / 4) {
            *reg = value;
        }
    }

    /// Status the driver reads at `STAT`.
    pub fn status(&self) -> u32 {
        self.get(reg::STAT)
    }

    /// True once the firmware has started the card clock.
    pub fn clock_running(&self) -> bool {
        self.status() & reg::STAT_CLOCK_EN != 0
    }

    /// Pending interrupt and data handshake bits.
    fn interrupt_status(&self) -> u32 {
        let mut status = self.get(reg::IREG) & reg::INTERRUPT_MASK;
        if self.data_ready {
            status |= reg::DATA_READY_MASK;
        }
        status
    }

    /// Whether an interrupt line should be asserted for the driver.
    pub fn irq_level(&self) -> bool {
        let mask = self.get(reg::IMASK) & reg::INTERRUPT_MASK;
        (self.interrupt_status() & !mask) != 0
    }

    pub fn read(&mut self, offset: u32, size: u32) -> u32 {
        let aligned = offset & !3;
        if aligned == reg::RES {
            return self.read_response(size);
        }
        let raw = if aligned == reg::IREG {
            self.interrupt_status()
        } else {
            self.get(aligned)
        };
        let lane = (offset & 3) * 8;
        (raw >> lane) & lane_mask(size)
    }

    /// The response FIFO streams two bytes per halfword, high byte first.
    fn read_response(&mut self, size: u32) -> u32 {
        if size <= 1 {
            let value = self.response.get(self.response_index).copied().unwrap_or(0);
            self.response_index += 1;
            return value as u32;
        }
        let mut value = 0u32;
        let mut shift = 0;
        while shift < size * 8 {
            let hi = self.next_response_byte();
            let lo = self.next_response_byte();
            value |= ((hi << 8) | lo) << shift;
            shift += 16;
        }
        value
    }

    fn next_response_byte(&mut self) -> u32 {
        if self.response_index >= self.response_len {
            return 0;
        }
        let byte = self.response[self.response_index];
        self.response_index += 1;
        byte as u32
    }

    /// `write` merges the accessed lane into the register file, the same way
    /// the bus hands a store to every other device.
    pub fn write(&mut self, offset: u32, size: u32, value: u32) {
        let aligned = offset & !3;
        if aligned == reg::RES {
            return;
        }
        let lane = (offset & 3) * 8;
        let mask = lane_mask(size) << lane;
        let merged = (self.get(aligned) & !mask) | ((value << lane) & mask);
        if aligned == reg::IREG {
            self.set(
                reg::IREG,
                self.get(reg::IREG) & !(merged & reg::INTERRUPT_MASK),
            );
            if merged & reg::DATA_READY_MASK != 0 {
                self.data_ready = false;
            }
            return;
        }
        self.set(aligned, merged);
        if aligned == reg::STRPCL && merged & 0xffff == reg::STRPCL_START {
            self.prepare_command();
        }
    }

    /// Start a command: latch it and park the data direction.
    fn prepare_command(&mut self) {
        let command = self.get(reg::CMD) & 0xff;
        let argument = self.get(reg::ARG);
        self.response = [0; RESPONSE_BYTES];
        self.response[0] = command as u8;
        self.response_len = RESPONSE_BYTES;
        self.response_index = 0;
        self.last_command = command;
        self.last_argument = argument;
        self.read_pending = false;
        self.write_pending = false;
        self.data_ready = false;
        self.set(reg::IREG, self.get(reg::IREG) & !reg::DATA_READY_MASK);
        match command {
            cmd::READ_SINGLE_BLOCK | cmd::READ_MULTIPLE_BLOCK => self.read_pending = true,
            cmd::WRITE_BLOCK | cmd::WRITE_MULTIPLE_BLOCK => self.write_pending = true,
            _ => {}
        }
        // The controller reports the card clock as running once a command
        // has been issued; the driver spins on this bit before it continues.
        let status = self.get(reg::STAT);
        self.set(
            reg::STAT,
            (status & !reg::STAT_CLOCK_STOP) | reg::STAT_CLOCK_EN,
        );
    }

    /// Hand a DMA request for `channel` to the caller. Reads run on channel 0
    /// and writes on channel 1, matching the request wiring.
    pub fn begin_dma(&mut self, channel: usize, words: u32) -> Option<MscTransfer> {
        if !self.read_pending && !self.write_pending {
            return None;
        }
        let read = self.read_pending;
        if (read && channel != 0) || (!read && channel != 1) {
            return None;
        }
        let bytes = words.saturating_mul(4);
        self.transfer_count = self.transfer_count.wrapping_add(1);
        Some(MscTransfer {
            read,
            lba: self.last_argument >> 9,
            bytes,
            command: self.last_command,
            argument: self.last_argument,
        })
    }

    /// Retire the pending transfer and raise the data-ready handshake.
    pub fn finish_dma(&mut self, data_ready: bool) {
        self.read_pending = false;
        self.write_pending = false;
        self.data_ready = data_ready;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strpcl_start_runs_the_card_clock() {
        let mut msc = Msc::new();
        assert_eq!(msc.status() & reg::STAT_CLOCK_EN, 0);
        msc.write(reg::STRPCL, 4, reg::STRPCL_START);
        assert!(msc.clock_running(), "driver polls this bit after a command");
    }

    #[test]
    fn read_command_parks_a_dma_transfer_on_channel_zero() {
        let mut msc = Msc::new();
        msc.write(reg::CMD, 4, cmd::READ_SINGLE_BLOCK);
        msc.write(reg::ARG, 4, 0x200);
        msc.write(reg::STRPCL, 4, reg::STRPCL_START);

        let transfer = msc.begin_dma(0, 128).expect("read uses channel 0");
        assert!(transfer.read);
        assert_eq!(transfer.lba, 1, "argument is a byte address");
        assert_eq!(transfer.bytes, 512);
        assert!(
            msc.begin_dma(1, 128).is_none(),
            "a read must not claim the write channel"
        );
    }

    #[test]
    fn write_command_parks_a_dma_transfer_on_channel_one() {
        let mut msc = Msc::new();
        msc.write(reg::CMD, 4, cmd::WRITE_BLOCK);
        msc.write(reg::ARG, 4, 0);
        msc.write(reg::STRPCL, 4, reg::STRPCL_START);

        let transfer = msc.begin_dma(1, 128).expect("write uses channel 1");
        assert!(!transfer.read);
    }

    #[test]
    fn data_ready_sets_the_interrupt_bits_until_cleared() {
        let mut msc = Msc::new();
        msc.write(reg::CMD, 4, cmd::READ_SINGLE_BLOCK);
        msc.write(reg::STRPCL, 4, reg::STRPCL_START);
        assert_eq!(msc.interrupt_status() & reg::DATA_READY_MASK, 0);

        msc.finish_dma(true);
        assert_eq!(
            msc.interrupt_status() & reg::DATA_READY_MASK,
            reg::DATA_READY_MASK
        );

        msc.write(reg::IREG, 4, reg::DATA_READY_MASK);
        assert_eq!(msc.interrupt_status() & reg::DATA_READY_MASK, 0);
    }

    #[test]
    fn response_fifo_streams_bytes_high_byte_first() {
        let mut msc = Msc::new();
        msc.write(reg::CMD, 4, 0x33);
        msc.write(reg::STRPCL, 4, reg::STRPCL_START);
        // The model has no medium, so the response echoes the command in the
        // first byte pair and the remaining payload stays zero.
        assert_eq!(msc.read(reg::RES, 2), 0x3300);
        assert_eq!(msc.read(reg::RES, 2), 0);
    }
}
