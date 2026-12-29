//! MIPS32 CP0 for the JZ4740: exception model, interrupts and configuration.
//!
//! Only the registers the loader/U-Boot/C200 firmware actually reads or
//! writes are modelled as named fields; the rest are addressable via the
//! register-file helpers so a `.mtc0` to an unmodelled register does not trap.

/// CP0 register numbers used by the firmware.
pub mod reg {
    pub const INDEX: u8 = 0;
    pub const RANDOM: u8 = 1;
    pub const ENTRYLO0: u8 = 2;
    pub const ENTRYLO1: u8 = 3;
    pub const CONTEXT: u8 = 4;
    pub const PAGEGRAD: u8 = 5;
    pub const WIRED: u8 = 6;
    pub const BADVADDR: u8 = 8;
    pub const COUNT: u8 = 9;
    pub const ENTRYHI: u8 = 10;
    pub const COMPARE: u8 = 11;
    pub const STATUS: u8 = 12;
    pub const CAUSE: u8 = 13;
    pub const EPC: u8 = 14;
    pub const PRID: u8 = 15;
    pub const CONFIG0: u8 = 16;
    pub const CONFIG1: u8 = 17;
    pub const CONFIG2: u8 = 18;
    pub const CONFIG3: u8 = 19;
    pub const CONFIG7: u8 = 31;
    pub const ERROREPC: u8 = 30;
}

/// Exception cause codes (Cause.ExcCode).
pub mod exc {
    pub const INT: u32 = 0;
    pub const TLBL: u32 = 2;
    pub const TLBS: u32 = 3;
    pub const ADEL: u32 = 4;
    pub const ADES: u32 = 5;
    pub const IBE: u32 = 6;
    pub const DBE: u32 = 7;
    pub const SYSCALL: u32 = 8;
    pub const BREAK: u32 = 9;
    pub const RI: u32 = 10;
    pub const CPU: u32 = 11;
    pub const OV: u32 = 12;
    pub const TR: u32 = 13;
}

/// Bit in Cause/IP and Status IM that carries external interrupt 2, the line
/// the JZ4740 INTC is wired to.
pub const IP2: u32 = 1 << 10;

/// Encode a CP0 `(register, select)` pair into a flat index.
pub const fn encode(rd: u8, sel: u8) -> u8 {
    (sel << 5) | rd
}

/// JZ4740 PRId: Ingenic, MIPS32 R1.
pub const PRID_JZ4740: u32 = 0x0ad0_024f;
/// Config0 with MMU type R4000 and the MIPS32 "M" bit.
pub const CONFIG0_JZ4740: u32 = (1 << 31) | (1 << 3) | (1 << 7);
/// Config1: MMU=31 (32 entries), I/D caches 16 KiB, 4-way, 32-byte lines.
pub const CONFIG1_JZ4740: u32 =
    (1 << 31) | (31 << 25) | (1 << 22) | (4 << 19) | (3 << 16) | (1 << 15) | (4 << 12) | (3 << 9);
/// Config7 bit 31: wait ignores Status.IE, required by C200's idle loop.
pub const CONFIG7_WII: u32 = 1 << 31;

/// Where an exception vector begins for `BEV=1` (bootstrap) or `BEV=0`.
///
/// The base is the general vector; interrupts live one page into it.
pub const VECTOR_BASE_BEV1: u32 = 0xbfc0_0200;
pub const VECTOR_BASE_BEV0: u32 = 0x8000_0000;

#[derive(Clone, Debug)]
pub struct Cp0 {
    pub(crate) legacy: bool,
    /// CP0 register file indexed by `encode(rd, sel)`.
    regs: [u32; 256],
    /// Random register counter for TLB fills.
    random: u8,
    /// Set while the CPU is stopped in WAIT; a pending enabled IRQ wakes it.
    pub waiting: bool,
}

impl Default for Cp0 {
    fn default() -> Self {
        Self::new()
    }
}

impl Cp0 {
    pub fn new() -> Self {
        let mut regs = [0u32; 256];
        regs[reg::PRID as usize] = PRID_JZ4740;
        regs[reg::CONFIG0 as usize] = CONFIG0_JZ4740;
        regs[reg::CONFIG1 as usize] = CONFIG1_JZ4740;
        regs[reg::CONFIG7 as usize] = CONFIG7_WII;
        // BEV=1, kernel mode, interrupts masked at reset. The Status RW mask
        // from the hardware model is 0x1278FF17; reset sets BEV and CU0.
        regs[reg::STATUS as usize] = 0x0040_0000;
        regs[reg::WIRED as usize] = 0;
        regs[reg::RANDOM as usize] = 0;
        Self {
            legacy: false,
            regs,
            random: 0,
            waiting: false,
        }
    }

    pub fn read(&self, reg_num: u8) -> u32 {
        if reg_num == reg::RANDOM {
            self.random as u32
        } else {
            self.regs[reg_num as usize]
        }
    }

    pub fn write(&mut self, reg_num: u8, value: u32) {
        match reg_num {
            reg::RANDOM
            | reg::PRID
            | reg::CONFIG0
            | reg::CONFIG1
            | reg::CONFIG2
            | reg::CONFIG3
            | reg::CONFIG7 => {
                // Read-only or partially read-only in hardware; firmware only
                // probes these, so ignore writes.
            }
            reg::COUNT => self.regs[reg::COUNT as usize] = value,
            reg::COMPARE => {
                self.regs[reg::COMPARE as usize] = value;
                // Writing Compare clears the timer interrupt pending bit.
                self.regs[reg::CAUSE as usize] &= !(1 << 15);
            }
            reg::CAUSE => {
                // Only the interrupt-enable mask (IM7..IM0) is writable.
                let mask = self.regs[reg::CAUSE as usize] & !0x0000_ff03;
                self.regs[reg::CAUSE as usize] = mask | (value & 0x0000_ff03);
            }
            reg::STATUS => {
                // Honour the hardware's RW bitmask.
                self.regs[reg::STATUS as usize] = if self.legacy {
                    value
                } else {
                    value & 0x1278_ff17
                };
            }
            _ => self.regs[reg_num as usize] = value,
        }
    }

    /// Advance the CP0 Count register by one CPU cycle and latch the timer
    /// interrupt (IP7) on a compare match.
    #[inline]
    pub fn tick(&mut self) {
        let count = self.read(reg::COUNT).wrapping_add(1);
        self.write(reg::COUNT, count);
        if count == self.read(reg::COMPARE) {
            self.set_irq(15);
        }
    }

    pub(super) fn cycles_to_compare(&self) -> u64 {
        match self.read(reg::COMPARE).wrapping_sub(self.read(reg::COUNT)) {
            0 => 1 << 32,
            distance => u64::from(distance),
        }
    }

    /// Advance Count by `clocks`, latching the timer interrupt if the
    /// Compare value is crossed.
    pub fn advance_by(&mut self, clocks: u32) {
        if clocks == 0 {
            return;
        }
        let count = self.read(reg::COUNT);
        let compare = self.read(reg::COMPARE);
        let distance = compare.wrapping_sub(count);
        let next = count.wrapping_add(clocks);
        self.regs[reg::COUNT as usize] = next;
        if distance == 0 || u64::from(clocks) >= u64::from(distance) {
            self.set_irq(15);
        }
    }

    /// Advance no further than the next Count match.
    pub(super) fn advance_count(&mut self, clocks: u64) {
        debug_assert!(clocks <= self.cycles_to_compare());
        let next = self.read(reg::COUNT).wrapping_add(clocks as u32);
        self.write(reg::COUNT, next);
        if next == self.read(reg::COMPARE) {
            self.set_irq(15);
        }
    }

    /// Advance the Random register by one step, as the hardware does on each
    /// TLB write. Kept between `wired` and 31.
    pub fn step_random(&mut self) {
        let wired = self.regs[reg::WIRED as usize] as u8;
        if self.random <= wired || self.random == 0 {
            self.random = 31;
        } else {
            self.random -= 1;
        }
    }

    pub fn status(&self) -> u32 {
        self.regs[reg::STATUS as usize]
    }

    pub fn cause(&self) -> u32 {
        self.regs[reg::CAUSE as usize]
    }

    pub fn epc(&self) -> u32 {
        self.regs[reg::EPC as usize]
    }

    /// True when interrupts are enabled in kernel mode.
    fn interrupts_enabled(&self) -> bool {
        let status = self.status();
        status & 1 != 0 && status & (1 << 1) == 0
    }

    /// Latch an external interrupt line into Cause.IP.
    pub fn set_irq(&mut self, line: u32) {
        self.regs[reg::CAUSE as usize] |= 1 << line;
    }

    pub fn clear_irq(&mut self, line: u32) {
        self.regs[reg::CAUSE as usize] &= !(1 << line);
    }

    /// Determine whether a maskable interrupt is pending and enabled.
    #[inline]
    pub fn interrupt_pending(&self) -> bool {
        let cause = self.cause();
        let status = self.status();
        let pending = (cause >> 8) & 0xff;
        let enabled = (status >> 8) & 0xff;
        (pending & enabled) != 0 && self.interrupts_enabled()
    }

    /// True when a WAIT instruction should currently block the CPU. With
    /// Config7.WII set, WAIT ignores Status.IE but still respects the interrupt
    /// mask: an enabled pending interrupt wakes the core.
    #[inline]
    pub fn wait_blocks(&self) -> bool {
        if !self.waiting {
            return false;
        }
        let cause = self.cause();
        let status = self.status();
        let pending = (cause >> 8) & 0xff;
        let enabled = (status >> 8) & 0xff;
        (pending & enabled) == 0
    }

    /// Vector address for an exception. `epc` is the instruction that faulted;
    /// `exc_code` the Cause.ExcCode. Interrupts use the common vector.
    pub fn exception_vector(&self, exc_code: u32) -> u32 {
        let base = if self.status() & (1 << 22) != 0 {
            VECTOR_BASE_BEV1
        } else {
            VECTOR_BASE_BEV0
        };
        if self.legacy {
            base + 0x80
        } else if exc_code == exc::INT {
            base + 0x180
        } else {
            base
        }
    }

    /// Raise an exception: record Cause.ExcCode, save the restart PC into EPC
    /// (or ErrorEPC for reset/NMI), switch to kernel mode, and return the
    /// vector to jump to.
    pub fn raise(&mut self, exc_code: u32, epc: u32, bd: bool) -> u32 {
        let cause = (self.regs[reg::CAUSE as usize] & !0x7f)
            | (exc_code << 2)
            | if bd { 1 << 31 } else { 0 };
        self.regs[reg::CAUSE as usize] = cause;
        self.regs[reg::EPC as usize] = if bd { epc.wrapping_sub(4) } else { epc };
        // The C200's interrupt stub saves Status as it finds it, restores it
        // verbatim and returns with ERET, so IE has to survive the exception:
        // EXL alone keeps the core from nesting until that ERET runs.
        let status = self.status();
        self.regs[reg::STATUS as usize] = if self.legacy {
            (status & !63) | ((status << 2) & 63)
        } else {
            status | (1 << 1)
        };
        self.waiting = false;
        self.exception_vector(exc_code)
    }

    /// Return from an exception, restoring EPC and user/kernel mode.
    pub fn eret(&mut self) -> u32 {
        let epc = self.regs[reg::EPC as usize];
        let status = self.status() & !(1 << 1);
        self.regs[reg::STATUS as usize] = status;
        epc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_state_is_bootstrap_kernel_mode() {
        let cp0 = Cp0::new();
        assert_eq!(cp0.read(reg::PRID), PRID_JZ4740);
        assert_eq!(cp0.read(reg::CONFIG0) & (0xf << 3), 1 << 3);
        assert_ne!(cp0.status() & (1 << 22), 0, "BEV set at reset");
        assert!(!cp0.interrupt_pending());
    }

    /// A normal-vector interrupt lands at 0x8000_0180, one page into the
    /// general exception vector, not at 0x8000_0300.
    #[test]
    fn an_enabled_pending_interrupt_raises() {
        let mut cp0 = Cp0::new();
        // Enable IE and IM2, clear BEV for a normal vector.
        cp0.write(reg::STATUS, 1 | IP2);
        cp0.set_irq(10);
        assert!(cp0.interrupt_pending());
        let vector = cp0.raise(exc::INT, 0x8000_0100, false);
        assert_eq!(vector, 0x8000_0180);
        assert_eq!(cp0.epc(), 0x8000_0100);
    }

    /// A non-interrupt exception takes the base vector itself, so a syscall
    /// from the same status must not land in the interrupt page.
    #[test]
    fn a_general_exception_uses_the_base_vector() {
        let mut cp0 = Cp0::new();
        cp0.write(reg::STATUS, 1 | IP2);
        assert_eq!(cp0.raise(exc::SYSCALL, 0x8000_0100, false), 0x8000_0000);
    }

    #[test]
    fn wait_wakes_on_enabled_interrupt() {
        let mut cp0 = Cp0::new();
        cp0.write(reg::STATUS, 1 | IP2);
        cp0.waiting = true;
        assert!(cp0.wait_blocks(), "no interrupt latched");
        cp0.set_irq(10);
        assert!(!cp0.wait_blocks(), "interrupt should wake WAIT");
    }

    #[test]
    fn writing_compare_clears_the_timer_irq() {
        let mut cp0 = Cp0::new();
        cp0.regs[reg::CAUSE as usize] |= 1 << 15;
        cp0.write(reg::COMPARE, 1000);
        assert_eq!(cp0.cause() & (1 << 15), 0);
        assert_eq!(cp0.read(reg::COMPARE), 1000);
    }

    #[test]
    fn eret_restores_epc() {
        let mut cp0 = Cp0::new();
        cp0.raise(exc::SYSCALL, 0x8000_2000, false);
        assert_eq!(cp0.eret(), 0x8000_2000);
    }
}
