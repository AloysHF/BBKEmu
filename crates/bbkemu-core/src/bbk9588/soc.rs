//! JZ4740 on-chip peripherals needed to run the 9588 firmware.
//!
//! Each peripheral occupies its own KSEG1 physical window and implements the
//! small register set the loader, U-Boot and C200 actually touch. Peripherals
//! that raise interrupts record a bit in [`Soc::irq`]; the machine feeds the
//! aggregated lines into CP0 after every step.

use std::cell::RefCell;
use std::rc::Rc;

use super::bus::Device;

/// INTC source numbers (from the JZ4740 interrupt map).
pub mod irq {
    pub const UART0: u32 = 9;
    pub const RTC: u32 = 15;
    pub const AIC: u32 = 18;
    pub const DMA: u32 = 20;
    pub const TCU0: u32 = 23;
    pub const TCU1: u32 = 22;
    pub const TCU2: u32 = 21;
    pub const UDC: u32 = 24;
    pub const GPIO0: u32 = 28;
    pub const LCD: u32 = 30;
}

/// Physical MMIO bases (KSEG1 addresses 0xb000_0000 / 0xb300_0000 with the
/// high three bits stripped). These sit above SDRAM, so physical zero remains
/// the boot loader's home.
pub const CPM_BASE: u32 = 0x1000_0000;
pub const INTC_BASE: u32 = 0x1000_1000;
pub const TCU_BASE: u32 = 0x1000_2000;
pub const RTC_BASE: u32 = 0x1000_3000;
pub const GPIO_BASE: u32 = 0x1001_0000;
pub const AIC_BASE: u32 = 0x1002_0000;
pub const MSC_BASE: u32 = 0x1002_1000;
pub const UART_BASE: u32 = 0x1003_0000;
pub const SADC_BASE: u32 = 0x1007_0000;
pub const EMC_BASE: u32 = 0x1301_0000;
pub const DMAC_BASE: u32 = 0x1302_0000;
pub const LCD_BASE: u32 = 0x1305_0000;
pub const NAND_BASE: u32 = 0x1800_0000;

/// One JZ4740 timer channel.
#[derive(Clone, Copy, Default)]
struct Timer {
    control: u32,
    preload: u32,
    counter: u32,
    compare: u32,
    /// Accumulated fractional cycles.
    fraction: u64,
}

/// The combined South/North bridge register state.
pub struct Soc {
    /// Latched interrupt lines pending for CP0 (bit index = INTC source).
    pub irq: u32,
    /// INTC interrupt mask.
    intc_mask: u32,
    /// CPM clock control.
    cpccr: u32,
    /// Clock gate register.
    clkgr: u32,
    /// TCU global timer enable / flag registers.
    tcu_ter: u32,
    tcu_tfr: u32,
    tcu_tfsr: u32,
    tcu_tmsr: u32,
    timers: [Timer; 8],
    /// GPIO sampled input levels. Port C bit 30 carries NAND ready/busy.
    gpio_pin: [u32; 4],
    /// One-shot NAND busy indication consumed by the next GPIO PIN read.
    pub nand_busy: bool,
    /// Diagnostics: last NAND page/column prepared by the controller.
    pub nand_last_page: u32,
    pub nand_last_column: u32,
    /// GPIO per-port registers: pin, dat, dir, func.
    gpio_dat: [u32; 4],
    gpio_dir: [u32; 4],
    gpio_func: [u32; 4],
    /// EMC/NAND controller registers.
    emc_regs: [u32; 128],
    /// RTC registers. Bit 7 of RCR reports the oscillator as ready, which the
    /// loader polls before it copies the NAND stage into SDRAM.
    rtc_regs: [u32; 16],
    /// UART receive/transmit holding and line status.
    uart_rx: u8,
    uart_lsr: u8,
    /// Bytes the firmware wrote to the UART, for diagnostics.
    pub uart_log: Vec<u8>,
}

impl Default for Soc {
    fn default() -> Self {
        Self::new()
    }
}

impl Soc {
    pub fn new() -> Self {
        Self {
            irq: 0,
            // Hardware reset mask is all-ones (all IRQs masked); firmware
            // clears bits to enable sources.
            intc_mask: 0xffff_ffff,
            cpccr: 0x0000_1007,
            clkgr: 0xffff_ffff,
            tcu_ter: 0,
            tcu_tfr: 0,
            tcu_tfsr: 0,
            tcu_tmsr: 0,
            timers: [Timer::default(); 8],
            gpio_pin: [0, 0x7804_0000, 0x4800_0000, 0x2020_0000],
            nand_busy: false,
            nand_last_page: 0,
            nand_last_column: 0,
            gpio_dat: [0; 4],
            gpio_dir: [0; 4],
            gpio_func: [0; 4],
            emc_regs: [0; 128],
            rtc_regs: [0; 16],
            uart_rx: 0,
            uart_lsr: 0x60, // THRE + TSRE
            uart_log: Vec::new(),
        }
    }

    /// Raise or clear an interrupt source.
    pub fn set_irq(&mut self, source: u32, level: bool) {
        if level {
            self.irq |= 1 << source;
        } else {
            self.irq &= !(1 << source);
        }
    }

    /// Advance timers by `cycles` CPU clocks. Called each frame by the
    /// machine; timer compare events raise TCU IRQs.
    pub fn advance(&mut self, cycles: u64) {
        let mut fired = 0u32;
        for (i, timer) in self.timers.iter_mut().enumerate() {
            if self.tcu_ter & (1 << i) == 0 {
                continue;
            }
            // Prescaler 1 for now; U-Boot uses timer 0 with a simple divisor.
            timer.fraction += cycles;
            let ticks = timer.fraction;
            timer.fraction = 0;
            let before = timer.counter;
            timer.counter = timer.counter.wrapping_add(ticks as u32);
            if timer.control & (1 << 5) != 0 {
                // Periodic: reload from TDFR on overflow/compare.
                if timer.counter >= timer.compare || timer.counter < before {
                    timer.counter = timer.preload;
                    fired |= 1 << i;
                }
            }
        }
        self.tcu_tfr |= fired;
        for i in 0..3 {
            if fired & (1 << i) != 0 && self.tcu_tmsr & (1 << i) == 0 {
                self.set_irq(
                    match i {
                        0 => irq::TCU0,
                        1 => irq::TCU1,
                        _ => irq::TCU2,
                    },
                    true,
                );
            }
        }
    }

    /// Aggregate the enabled INTC sources into a single IRQ2 line value.
    pub fn intc_pending(&self) -> bool {
        (self.irq & self.intc_mask) != 0
    }

    fn intc_read(&self, offset: u32) -> u32 {
        match offset {
            0x00 => self.irq,                  // ICSR: raw pending
            0x04 => self.intc_mask,            // ICMR
            0x08 => 0,                         // ICMSR: write-only
            0x0c => 0,                         // ICMCR: write-only
            0x10 => self.irq & self.intc_mask, // ICPR: masked pending
            _ => 0,
        }
    }

    fn intc_write(&mut self, offset: u32, value: u32) {
        match offset {
            0x04 => self.intc_mask = value,
            0x08 => self.intc_mask |= value,
            0x0c => self.intc_mask &= !value,
            _ => {}
        }
    }
}

/// The SoC is split across several MMIO windows; the machine wraps it in a
/// `Windowed` device that routes by physical base. See `machine.rs`.
impl Soc {
    pub fn read_at(&mut self, base: u32, offset: u32, _size: u32) -> u32 {
        match base {
            CPM_BASE => match offset {
                0x00 => self.cpccr,
                0x20 => self.clkgr,
                _ => 0,
            },
            INTC_BASE => self.intc_read(offset),
            RTC_BASE => self.rtc_read(offset),
            TCU_BASE => self.tcu_read(offset),
            GPIO_BASE => self.gpio_read(offset),
            UART_BASE => self.uart_read(offset),
            EMC_BASE => self.emc_read(offset),
            // Unmodelled peripherals read as zero rather than all-ones: a
            // floating 0xffff_ffff makes firmware spin forever on status bits.
            _ => 0,
        }
    }

    pub fn write_at(&mut self, base: u32, offset: u32, size: u32, value: u32) {
        match base {
            CPM_BASE => match offset {
                0x00 => self.cpccr = value,
                0x20 => self.clkgr = value,
                _ => {}
            },
            INTC_BASE => self.intc_write(offset, value),
            RTC_BASE => self.rtc_write(offset, value),
            TCU_BASE => self.tcu_write(offset, size, value),
            GPIO_BASE => self.gpio_write(offset, size, value),
            UART_BASE => self.uart_write(offset, size, value),
            EMC_BASE => self.emc_write(offset, value),
            _ => {}
        }
    }

    fn rtc_read(&self, offset: u32) -> u32 {
        let index = (offset / 4) as usize;
        let value = self.rtc_regs.get(index).copied().unwrap_or(0);
        if index == 0 {
            value | 0x80 // oscillator ready
        } else {
            value
        }
    }

    fn rtc_write(&mut self, offset: u32, value: u32) {
        let index = (offset / 4) as usize;
        if index < self.rtc_regs.len() {
            self.rtc_regs[index] = value;
        }
    }

    fn tcu_read(&self, offset: u32) -> u32 {
        match offset {
            0x00 => self.tcu_ter,
            0x10 => self.tcu_tfr,
            0x14 => self.tcu_tfsr,
            0x2c => self.tcu_tmsr,
            _ => {
                let channel = (offset / 0x10) as usize;
                let reg = offset % 0x10;
                if channel < 8 {
                    let t = &self.timers[channel];
                    match reg {
                        0x00 => t.control,
                        0x04 => t.preload,
                        0x08 => t.counter,
                        0x0c => t.compare,
                        _ => 0,
                    }
                } else {
                    0
                }
            }
        }
    }

    fn tcu_write(&mut self, offset: u32, _size: u32, value: u32) {
        match offset {
            0x04 => self.tcu_ter |= value,  // TESR: enable
            0x08 => self.tcu_ter &= !value, // TECR: disable
            0x10 => self.tcu_tfr &= !value, // TFCR: clear flags (W0C)
            0x20 => self.tcu_tfsr |= value,
            0x24 => self.tcu_tfsr &= !value,
            0x28 => self.tcu_tmsr |= value,
            0x2c => self.tcu_tmsr &= !value,
            _ => {
                let channel = (offset / 0x10) as usize;
                let reg = offset % 0x10;
                if channel < 8 {
                    let t = &mut self.timers[channel];
                    match reg {
                        0x00 => t.control = value,
                        0x04 => t.preload = value,
                        0x0c => t.compare = value,
                        _ => {}
                    }
                }
            }
        }
    }

    fn gpio_read(&mut self, offset: u32) -> u32 {
        let port = (offset >> 8) as usize;
        let reg = offset & 0xff;
        if port >= 4 {
            return 0;
        }
        match reg {
            0x00 => {
                let mut level = self.gpio_pin[port];
                if port == 2 && self.nand_busy {
                    level &= !(1 << 30);
                    self.nand_busy = false;
                }
                level
            }
            0x04 => self.gpio_dat[port],
            0x20 => self.gpio_func[port],
            0x30 => self.gpio_dir[port],
            _ => 0,
        }
    }

    fn gpio_write(&mut self, offset: u32, _size: u32, value: u32) {
        let port = (offset >> 8) as usize;
        let reg = offset & 0xff;
        if port >= 4 {
            return;
        }
        match reg {
            0x04 => self.gpio_dat[port] = value,
            0x20 => self.gpio_func[port] = value,
            0x30 => self.gpio_dir[port] = value,
            _ => {}
        }
    }

    fn uart_read(&mut self, offset: u32) -> u32 {
        match offset {
            0x00 => self.uart_rx as u32,
            0x14 => self.uart_lsr as u32,
            _ => 0,
        }
    }

    fn uart_write(&mut self, offset: u32, _size: u32, value: u32) {
        if offset == 0 {
            let byte = value as u8;
            self.uart_log.push(byte);
            self.uart_rx = byte;
        }
    }

    fn emc_read(&self, offset: u32) -> u32 {
        let index = (offset / 4) as usize;
        self.emc_regs.get(index).copied().unwrap_or(0)
    }

    fn emc_write(&mut self, offset: u32, value: u32) {
        let index = (offset / 4) as usize;
        if index >= self.emc_regs.len() {
            return;
        }
        self.emc_regs[index] = value;
        // NFCR.START: the NAND transfer completes immediately in the model,
        // so raise NFINTS.DONE which the loader polls at +0x114.
        if offset == 0x100 && value & 0x10 != 0 {
            self.emc_regs[0x114 / 4] |= 0x08 | 0x04;
        }
        if offset == 0x114 {
            self.emc_regs[index] = value & !0x3f; // interrupt flags are W1C
        }
    }
}

/// A shared handle so both the bus windows and the machine can reach the
/// same peripheral state (the machine needs the interrupt lines and timers).
pub type SocHandle = Rc<RefCell<Soc>>;

/// One MMIO window onto the shared SoC state.
pub struct SocWindow {
    pub base: u32,
    pub soc: SocHandle,
}

impl SocWindow {
    pub fn new(base: u32, soc: SocHandle) -> Self {
        Self { base, soc }
    }
}

impl Device for SocWindow {
    fn read(&mut self, offset: u32, size: u32) -> u32 {
        self.soc.borrow_mut().read_at(self.base, offset, size)
    }

    fn write(&mut self, offset: u32, size: u32, value: u32) {
        self.soc
            .borrow_mut()
            .write_at(self.base, offset, size, value)
    }
}
