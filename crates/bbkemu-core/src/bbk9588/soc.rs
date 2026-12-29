//! JZ4740 on-chip peripherals needed to run the 9588 firmware.
//!
//! Each peripheral occupies its own KSEG1 physical window and implements the
//! small register set the loader, U-Boot and C200 actually touch. Peripherals
//! that raise interrupts record a bit in [`Soc::irq`]; the machine feeds the
//! aggregated lines into CP0 when an event or register access can change them.

use std::cell::RefCell;
use std::rc::Rc;

use std::collections::VecDeque;

use super::aic::Aic;
use super::bus::Device;
use super::dmac::{DmaJob, Dmac};
use super::lcd::Lcd;
use super::msc::Msc;

/// Board-specific pin levels and peripheral register layouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Board {
    /// The 9588 board.
    Model9588,
    Model9688,
    /// The 9388 board.
    Model9388,
    /// The T800 point-reading board (240x320 portrait).
    ModelT800,
    /// The T900 point-reading board (320x240 landscape).
    ModelT900,
}

impl Board {
    /// Sampled GPIO input levels at reset, one word per port (A..D).
    pub fn gpio_pin(self) -> [u32; 4] {
        match self {
            // Port D bit 23 idles low; the 9588 firmware samples it at boot.
            Board::Model9588 => [0, 0x7800_0000, 0x4800_0000, 0x2020_0000],
            // PB26 is the active-low Up contact on the 9688.
            Board::Model9688 => [0, 0x7c00_0000, 0x4800_0000, 0x2020_0000],
            // PA24: no card. PC0/5/25: no alarm, pen or charger.
            // PC30 also supplies NAND ready to the shared boot loader.
            // PC26 idles low (power). PD0..6 idle high and PD7 is unlocked.
            Board::Model9388 => [0x0100_0000, 0x7800_0000, 0x4200_0021, 0xff],
            // PD29 idles high: the power key is released. The keypad sits
            // behind an I2C expander, not on the GPIO pins.
            Board::ModelT800 => [0, 0, 0, 0x2000_0000],
            // PB31 power key released; PC12/PC18 report a running battery;
            // PC23/PC24 are the idle key-matrix lines.
            Board::ModelT900 => [0, 0x8000_0000, 0x0184_1000, 0x2000_0000],
        }
    }

    /// CPU cycles per 60 Hz panel interval.
    pub const fn frame_cycles(self) -> u64 {
        match self {
            Board::ModelT800 | Board::ModelT900 => 5_600_000,
            _ => 1_400_000,
        }
    }

    /// True for the point-reading boards that boot a linked kernel directly.
    pub const fn is_pointread(self) -> bool {
        matches!(self, Board::ModelT800 | Board::ModelT900)
    }
}

/// INTC source numbers (from the JZ4740 interrupt map).
pub mod irq {
    pub const I2C: u32 = 2;
    pub const EMC: u32 = 3;
    pub const UART0: u32 = 9;
    pub const SADC: u32 = 12;
    pub const MSC: u32 = 14;
    pub const RTC: u32 = 15;
    pub const CIM: u32 = 17;
    pub const AIC: u32 = 18;
    pub const DMA: u32 = 20;
    pub const TCU2: u32 = 21;
    pub const TCU1: u32 = 22;
    pub const TCU0: u32 = 23;
    pub const UDC: u32 = 24;
    pub const GPIO3: u32 = 25;
    pub const GPIO2: u32 = 26;
    pub const GPIO1: u32 = 27;
    pub const GPIO0: u32 = 28;
    pub const IPU: u32 = 29;
    pub const LCD: u32 = 30;
}

/// GPIO register offsets, identical in every port; ports are 0x100 apart.
pub mod gpio {
    pub const PIN: u32 = 0x00;
    pub const DAT: u32 = 0x10;
    pub const DATS: u32 = 0x14;
    pub const DATC: u32 = 0x18;
    pub const IM: u32 = 0x20;
    pub const IMS: u32 = 0x24;
    pub const IMC: u32 = 0x28;
    pub const PE: u32 = 0x30;
    pub const PES: u32 = 0x34;
    pub const PEC: u32 = 0x38;
    pub const FUN: u32 = 0x40;
    pub const FUNS: u32 = 0x44;
    pub const FUNC: u32 = 0x48;
    pub const SEL: u32 = 0x50;
    pub const SELS: u32 = 0x54;
    pub const SELC: u32 = 0x58;
    pub const DIR: u32 = 0x60;
    pub const DIRS: u32 = 0x64;
    pub const DIRC: u32 = 0x68;
    pub const TRG: u32 = 0x70;
    pub const TRGS: u32 = 0x74;
    pub const TRGC: u32 = 0x78;
    pub const FLG: u32 = 0x80;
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
/// I2C controller (keypad expander on the T800).
pub const I2C_BASE: u32 = 0x1004_2000;
/// Board-specific panel/status block. It is not the JZ4740 LCD controller:
/// the firmware uses it as a ready/frame handshake around scanout.
pub const PANEL_BASE: u32 = 0x1004_3000;

pub use super::sadc;

/// Physical front-panel keys shared by the two shells.
///
/// The discriminants are the key codes a shell hands back from a click, so
/// they stay fixed even if the variants are reordered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Key {
    /// Power / on-off key.
    Power = 0,
    /// `确定` key beside the pad.
    Ok = 1,
    /// `退出` key beside the pad.
    Cancel = 2,
    /// Directional pad, left.
    Left = 3,
    /// Directional pad, down.
    Down = 4,
    /// Directional pad, right.
    Right = 5,
    /// Directional pad, up.
    Up = 6,
}

impl Key {
    /// GPIO port and bit mask on the original 9588 board.
    pub const fn wiring(self) -> (usize, u32) {
        self.wiring_for(Board::Model9588)
    }

    /// GPIO port and bit mask on the selected board.
    pub const fn wiring_for(self, board: Board) -> (usize, u32) {
        if let Board::Model9688 = board {
            return match self {
                Key::Power => (3, 1 << 29),
                Key::Left => (1, 1 << 27),
                Key::Cancel => (1, 1 << 28),
                Key::Ok => (1, 1 << 29),
                Key::Right => (2, 1 << 27),
                Key::Up => (1, 1 << 26),
                Key::Down => (1, 1 << 30),
            };
        }
        if board.is_pointread() {
            // Point-reading keys are served by the keypad expander / matrix,
            // not by direct GPIO lines.
            return (0, 0);
        }
        if let Board::Model9388 = board {
            // The 9388 keypad ISR labels PD3 as voice. Power has its own ISR.
            return match self {
                Key::Power => (2, 1 << 26),
                Key::Ok => (3, 1),
                Key::Cancel => (3, 1 << 5),
                Key::Left => (3, 1 << 4),
                Key::Down => (3, 1 << 1),
                Key::Right => (3, 1 << 2),
                Key::Up => (3, 1 << 6),
            };
        }
        match self {
            Key::Power => (3, 0x2000_0000),
            Key::Ok => (1, 0x4000_0000),
            Key::Cancel => (2, 0x0800_0000),
            Key::Left => (1, 0x2000_0000),
            Key::Down => (1, 0x1000_0000),
            Key::Right => (1, 0x0800_0000),
            Key::Up => (3, 0x0020_0000),
        }
    }

    /// The key a shell's click code stands for; `None` for a code that is not
    /// a key on this panel.
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Key::Power),
            1 => Some(Key::Ok),
            2 => Some(Key::Cancel),
            3 => Some(Key::Left),
            4 => Some(Key::Down),
            5 => Some(Key::Right),
            6 => Some(Key::Up),
            _ => None,
        }
    }

    /// The code a shell hands back for this key.
    pub const fn code(self) -> u8 {
        self as u8
    }
}

/// Shell click code that stands for the point-reading power switch. The
/// T800/T900 firmware key codes end at 0x9D, so 0xFE is free for the pin.
pub const POINTREAD_POWER_KEY: u8 = 0xfe;

/// Status bits of the panel block.
pub const PANEL_STATUS: u32 = 0x0c;
pub const PANEL_FRAME_DONE: u32 = 0x0000_0001;
pub const PANEL_READY: u32 = 0x0000_0080;
/// CPU cycles between panel frames (~60 Hz at the 84 MHz core clock).
pub const PANEL_FRAME_CYCLES: u64 = 1_400_000;

/// Cycles an SADC conversion takes (~1 ms at the 84 MHz core clock).
pub const SADC_CONVERSION_CYCLES: u64 = 84_000;
pub const SADC_BASE: u32 = 0x1007_0000;

/// Cycles per RTC second. The part counts a 32.768 kHz crystal, but the model
/// drives it from the same guest clock as the rest of the SoC so a headless
/// probe and a frontend agree on how fast the clock runs.
pub const RTC_CYCLES_PER_SECOND: u64 = tcu::PCLK_HZ as u64;

/// What the RTC reads before the host supplies a real time: 2018-04-21, the
/// date the firmware's own factory image carries. A counter without a
/// plausible date reads as "the backup battery went flat", and the firmware
/// then stops to ask the user to set the clock instead of booting.
pub const RTC_FACTORY_SECONDS: u32 = 0x5a99_773a;

/// RTC register offsets.
pub mod rtc {
    /// RTCCR: control and status. Writing a flag back clears it.
    pub const CONTROL: u32 = 0x00;
    /// RTCSR: seconds counter.
    pub const SECONDS: u32 = 0x04;
    /// RTCSAR: alarm seconds.
    pub const ALARM: u32 = 0x08;
    /// RTCGR: prescaler regulator.
    pub const REGULATOR: u32 = 0x0c;
    /// HCR: hibernate control.
    pub const HOLD: u32 = 0x20;
    /// HWFCR: hibernate wake-up frequency.
    pub const WAKE_FREQ: u32 = 0x24;
    /// HRCR: hibernate wake-up counter.
    pub const WAKE_COUNT: u32 = 0x28;
    /// HWCR: hibernate wake-up control.
    pub const WAKE_CONTROL: u32 = 0x2c;
    /// HWRSR: hibernate wake-up status, write one to clear.
    pub const WAKE_STATUS: u32 = 0x30;
    /// HSPR: scratch register, kept across a hibernate cycle.
    pub const SCRATCH: u32 = 0x34;

    /// Oscillator ready. The first-stage loader polls it before it starts.
    pub const CONTROL_WRDY: u32 = 0x80;
    /// One second elapsed.
    pub const CONTROL_1HZ: u32 = 0x40;
    /// Interrupt on the one second flag.
    pub const CONTROL_1HZIE: u32 = 0x20;
    /// Alarm matched.
    pub const CONTROL_AF: u32 = 0x10;
    /// Interrupt on the alarm flag.
    pub const CONTROL_AIE: u32 = 0x08;
    /// Alarm enabled.
    pub const CONTROL_AE: u32 = 0x04;
    /// Counter running.
    pub const CONTROL_RTCE: u32 = 0x01;
    /// Flags the firmware clears by writing them back.
    pub const CONTROL_W1C: u32 = CONTROL_1HZ | CONTROL_AF;
    /// Control bits a write can change.
    pub const CONTROL_WRITABLE: u32 = CONTROL_1HZIE | CONTROL_AIE | CONTROL_AE | CONTROL_RTCE;
    /// HCR.PD: power the part down.
    pub const HOLD_PD: u32 = 0x01;
    /// What the scratch register reads after reset.
    pub const SCRATCH_MAGIC: u32 = 0x8765_4321;
}

pub const EMC_BASE: u32 = 0x1301_0000;
pub const DMAC_BASE: u32 = 0x1302_0000;
pub const LCD_BASE: u32 = 0x1305_0000;
pub const IPU_BASE: u32 = 0x1308_0000;
pub const NAND_BASE: u32 = 0x1800_0000;

/// TCU register offsets. The timer block is not laid out channel-first: the
/// control/flag registers live at 0x10..0x3c and the eight channels start at
/// 0x40 with a 0x10 stride.
pub mod tcu {
    /// TER: enabled channels (read-only mirror of TESR/TECR).
    pub const TER: u32 = 0x10;
    /// TESR: enable a channel.
    pub const TESR: u32 = 0x14;
    /// TECR: disable a channel.
    pub const TECR: u32 = 0x18;
    /// TSR: stopped channels.
    pub const TSR: u32 = 0x1c;
    /// TFR: pending full/half match flags (low byte full, high byte half).
    pub const TFR: u32 = 0x20;
    pub const TFSR: u32 = 0x24;
    pub const TFCR: u32 = 0x28;
    /// TSSR: stop a running channel without clearing its enable bit.
    pub const TSSR: u32 = 0x2c;
    /// TMR: interrupt mask (a set bit suppresses the flag).
    pub const TMR: u32 = 0x30;
    pub const TMSR: u32 = 0x34;
    pub const TMCR: u32 = 0x38;
    pub const TSCR: u32 = 0x3c;
    /// Channel 0 counter alias used by the firmware's delay loops.
    pub const TCNT0: u32 = 0x08;
    pub const CHANNEL_BASE: u32 = 0x40;
    pub const CHANNEL_STRIDE: u32 = 0x10;
    /// TDFR: full compare value, also the counter period.
    pub const TDFR: u32 = 0x00;
    /// TDHR: half compare value.
    pub const TDHR: u32 = 0x04;
    /// TCNT: live counter.
    pub const TCNT: u32 = 0x08;
    /// TCSR: clock select and prescaler.
    pub const TCSR: u32 = 0x0c;

    /// TCSR clock select bits.
    pub const TCSR_PCK_EN: u32 = 0x0001;
    pub const TCSR_RTC_EN: u32 = 0x0002;
    pub const TCSR_EXT_EN: u32 = 0x0004;
    pub const TCSR_PRESCALE_SHIFT: u32 = 3;
    pub const TCSR_PRESCALE_MASK: u32 = 0x7 << TCSR_PRESCALE_SHIFT;
    /// Writable TCSR bits.
    pub const TCSR_WRITE_MASK: u32 = 0x03bf;
    /// Counter is 16 bits wide.
    pub const COUNTER_MASK: u32 = 0xffff;

    /// Source clock rates in Hz.
    pub const PCLK_HZ: u32 = 84_000_000;
    pub const EXTAL_HZ: u32 = 12_000_000;
    pub const RTCCLK_HZ: u32 = 32_768;
}

/// One JZ4740 timer channel.
///
/// The counter free-runs modulo [`Timer::tdfr`]; each wrap raises the full
/// match flag, and passing [`Timer::tdhr`] raises the half match flag.
#[derive(Clone, Copy, Default)]
pub struct Timer {
    /// TDFR: full compare value and counter period.
    pub tdfr: u32,
    /// TDHR: half compare value.
    pub tdhr: u32,
    /// TCNT: live counter.
    pub counter: u32,
    /// TCSR: clock select and prescaler.
    pub control: u32,
    /// Sub-tick remainder, in source-clock cycles.
    pub fraction: u64,
}

/// CPU clock of the XBurst point-reading boards.
pub const POINTREAD_CLOCK_HZ: u32 = 336_000_000;

impl Timer {
    /// Source clock in Hz selected by TCSR, before the prescaler.
    fn source_hz(&self) -> u32 {
        match self.control & (tcu::TCSR_PCK_EN | tcu::TCSR_RTC_EN | tcu::TCSR_EXT_EN) {
            tcu::TCSR_PCK_EN => tcu::PCLK_HZ,
            tcu::TCSR_RTC_EN => tcu::RTCCLK_HZ,
            tcu::TCSR_EXT_EN => tcu::EXTAL_HZ,
            _ => 0,
        }
    }

    /// Round up so a fractional tick never triggers an early interrupt.
    fn cycles_to_match_for(&self, board: Board) -> u64 {
        let hz = u64::from(self.tick_hz_for(board));
        if hz == 0 {
            return u64::MAX;
        }
        let mut ticks = self.tdfr.saturating_sub(self.counter).max(1);
        if self.tdhr > self.counter {
            ticks = ticks.min(self.tdhr - self.counter);
        }
        let base = u64::from(base_clock_hz(board));
        let clocks = u64::from(ticks) * base - self.fraction;
        clocks.div_ceil(hz)
    }

    /// Effective tick rate after the prescaler, or zero when the channel is
    /// not clocked at all.
    ///
    /// The point-reading kernels always count from the 12 MHz crystal, as
    /// their timer prescaler is documented: 28 core cycles per EXTAL tick at
    /// 336 MHz regardless of the TCSR clock-select bits.
    fn tick_hz_for(&self, board: Board) -> u32 {
        let source = if board.is_pointread() {
            tcu::EXTAL_HZ
        } else {
            self.source_hz()
        };
        let divisor = match (self.control & tcu::TCSR_PRESCALE_MASK) >> tcu::TCSR_PRESCALE_SHIFT {
            0 => 1,
            1 => 4,
            2 => 16,
            3 => 64,
            4 => 256,
            5 => 1024,
            _ => return 0,
        };
        if source == 0 {
            0
        } else {
            source / divisor
        }
    }
}

/// CPU clock feeding the peripheral timers.
fn base_clock_hz(board: Board) -> u32 {
    if board.is_pointread() {
        POINTREAD_CLOCK_HZ
    } else {
        tcu::PCLK_HZ
    }
}

/// The combined South/North bridge register state.
pub struct Soc {
    pub(crate) board: Board,
    /// Latched interrupt lines pending for CP0 (bit index = INTC source).
    pub irq: u32,
    /// INTC interrupt mask.
    pub intc_mask: u32,
    /// CPM clock control.
    cpccr: u32,
    /// Clock gate register.
    clkgr: u32,
    /// TCU global state: enabled channels, stopped channels, pending match
    /// flags (low byte full / high byte half) and the interrupt mask.
    pub tcu_ter: u32,
    pub tcu_tsr: u32,
    pub tcu_tfr: u32,
    pub tcu_tmr: u32,
    pub timers: [Timer; 8],
    /// GPIO sampled input levels. Port C bit 30 carries NAND ready/busy.
    gpio_pin: [u32; 4],
    /// One-shot NAND busy indication consumed by the next GPIO PIN read.
    pub nand_busy: bool,
    /// Diagnostics: last NAND page/column prepared by the controller.
    /// Ring buffer of recent NAND (command, page, column) triples, kept small
    /// so a long boot does not grow without bound.
    pub nand_ops: Vec<(u8, u32, u32)>,
    pub nand_last_page: u32,
    pub nand_last_column: u32,
    /// GPIO per-port registers. Offsets are the JZ4740 ones, so a write to
    /// `PES`/`PEC` lands on the pin-enable register and not on a data port.
    gpio_dat: [u32; 4],
    gpio_pe: [u32; 4],
    gpio_fun: [u32; 4],
    gpio_sel: [u32; 4],
    gpio_dir: [u32; 4],
    gpio_trg: [u32; 4],
    /// Two trigger bits per pin on the 9388, split into low and high halves.
    gpio_9388_trigger: [[u32; 2]; 4],
    /// A set bit masks the corresponding pin interrupt.
    gpio_im: [u32; 4],
    /// Latched port interrupts, cleared by writing ones to the flag register.
    gpio_flg: [u32; 4],
    /// EMC/NAND controller registers.
    emc_regs: [u32; 128],
    /// RTC control and flags. Bit 7 reports the oscillator as ready, which the
    /// loader polls before it copies the NAND stage into SDRAM.
    rtc_control: u32,
    /// RTC seconds counter.
    pub rtc_seconds: u32,
    /// Alarm seconds.
    rtc_alarm: u32,
    /// Prescaler regulator and the hibernate block.
    rtc_regulator: u32,
    rtc_hold: u32,
    rtc_wake_freq: u32,
    rtc_wake_count: u32,
    rtc_wake_control: u32,
    rtc_wake_status: u32,
    rtc_scratch: u32,
    /// Cycles counted into the next second.
    rtc_fraction: u64,
    /// UART receive/transmit holding and line status.
    uart_rx: u8,
    uart_lsr: u8,
    /// Bytes the firmware wrote to the UART, for diagnostics.
    pub uart_log: Vec<u8>,
    /// Board panel block: three control registers plus a status register.
    panel_regs: [u32; 64],
    panel_ready: bool,
    panel_frame_done: bool,
    /// Cycles remaining until the panel reports the next finished frame.
    panel_frame_countdown: u64,
    /// Emulated cycle count, used for time-based peripherals.
    cycles: u64,
    #[cfg(test)]
    pub(super) advances: u64,
    /// Dictionary ADC and touch FIFO.
    sadc: sadc::Sadc,
    /// Point-reader ADC registers and queued pen strokes.
    sadc_enable: u32,
    sadc_config: u32,
    sadc_control: u32,
    sadc_status: u32,
    sadc_battery: u32,
    sadc_same: u32,
    sadc_wait: u32,
    /// Channel bits still waiting for a conversion to finish.
    sadc_pending: u32,
    sadc_countdown: u64,
    /// Touch sample pushed to the firmware as (x, y) raw codes.
    sadc_touch: [u32; 2],
    sadc_touch_head: usize,
    sadc_touch_count: usize,
    /// Whether the panel currently reports a finger down.
    pub touch_down: bool,
    pen_queue: VecDeque<Option<u32>>,
    pen_remaining: u8,
    pen_delay: u64,
    /// Multimedia card controller.
    pub msc: Msc,
    /// Audio interface and internal codec.
    pub aic: Aic,
    /// DMA controller.
    pub dmac: Dmac,
    /// LCD controller.
    pub lcd: Lcd,
    /// Transfers the DMA engine has queued for the machine to carry out.
    pub dma_jobs: VecDeque<DmaJob>,
    /// Cycles left before each audio DMA channel retires its block.
    pub(super) audio_dma: [u32; super::dmac::CHANNELS],
    /// AIC register file (plus the JZ4750 ICDC window at 0xA4/0xA8).
    aic_regs: [u32; 64],
    /// ICDC register file addressed through RGADW/RGDATA.
    icdc_regs: [u8; 32],
    icdc_reg_addr: u8,
    /// I2C controller registers and the PCA9555 keypad expander.
    i2c_regs: [u32; 16],
    i2c_dev_addr: u8,
    i2c_reg_addr: u8,
    i2c_tx_phase: u8,
    i2c_rx_mode: bool,
    pub(crate) pca9555_state: u16,
    /// T900 keypad: 74HC595 shift register and latched column select.
    hc595_shift: u8,
    hc595_latch: u8,
    /// T900 2x7 key matrix, active low per contact (bit 0..6 = PC23 rows,
    /// bit 7..13 = PC24 rows).
    pub(crate) key_matrix_state: u16,
    /// CPM register at offset 0x10 (its bit 10 reads back forced high).
    cpm_reg_10: u32,
    /// JZ4750 IPU register file (0x1308_0000).
    ipu_regs: [u32; 32],
    /// A conversion was requested through IPU_CTRL.RUN and has not run yet.
    ipu_pending: bool,
    /// RTC hibernate control wrote HCR.PD: the board has powered down.
    power_off: bool,
    /// Watchdog enable written; the machine checks the PC it came from.
    wdt_power_off: bool,
    /// Cycles left before an injected power-key hold releases its pin.
    power_hold_cycles: u32,
}

impl Default for Soc {
    fn default() -> Self {
        Self::new()
    }
}

impl Soc {
    /// A 9588 board (the default).
    pub fn new() -> Self {
        Self::new_for(Board::Model9588)
    }

    /// A board of the given model, wiring its boot-time GPIO straps.
    pub fn new_for(board: Board) -> Self {
        let pins = board.gpio_pin();
        let pointread = board.is_pointread();
        let mut i2c_regs = [0u32; 16];
        i2c_regs[0x08 / 4] = 0x04; // I2C_SR: transfer done
        let mut icdc_regs = [0u8; 32];
        icdc_regs[4] = 0x55; // 22050 Hz DAC/ADC rate
        Self {
            board,
            irq: 0,
            // Hardware reset mask is all-ones (all IRQs masked); firmware
            // clears bits to enable sources.
            intc_mask: 0xffff_ffff,
            cpccr: 0x0000_1007,
            clkgr: 0xffff_ffff,
            tcu_ter: 0,
            tcu_tsr: 0,
            tcu_tfr: 0,
            tcu_tmr: 0,
            timers: [Timer::default(); 8],
            gpio_pin: pins,
            nand_busy: false,
            nand_ops: Vec::new(),
            nand_last_page: 0,
            nand_last_column: 0,
            gpio_dat: if pointread { pins } else { [0; 4] },
            gpio_pe: [0xffff_ffff; 4],
            gpio_fun: [0; 4],
            gpio_sel: [0; 4],
            gpio_dir: [0; 4],
            gpio_trg: [0; 4],
            gpio_9388_trigger: [[0; 2]; 4],
            gpio_im: [0xffff_ffff; 4],
            gpio_flg: [0; 4],
            emc_regs: [0; 128],
            rtc_control: rtc::CONTROL_WRDY | rtc::CONTROL_RTCE,
            rtc_seconds: RTC_FACTORY_SECONDS,
            rtc_alarm: 0,
            rtc_regulator: 0,
            rtc_hold: 0,
            rtc_wake_freq: 0,
            rtc_wake_count: 0,
            rtc_wake_control: 0,
            rtc_wake_status: 0,
            rtc_scratch: rtc::SCRATCH_MAGIC,
            rtc_fraction: 0,
            uart_rx: 0,
            uart_lsr: 0x60, // THRE + TSRE
            uart_log: Vec::new(),
            panel_regs: [0; 64],
            panel_ready: false,
            panel_frame_done: false,
            panel_frame_countdown: board.frame_cycles(),
            cycles: 0,
            #[cfg(test)]
            advances: 0,
            sadc: sadc::Sadc::new(),
            sadc_enable: 0,
            sadc_config: sadc::CONFIG_RESET,
            sadc_control: 0,
            sadc_status: 0,
            sadc_battery: 0,
            sadc_same: 0,
            sadc_wait: 0,
            sadc_pending: 0,
            sadc_countdown: 0,
            sadc_touch: [0; 2],
            sadc_touch_head: 0,
            sadc_touch_count: 0,
            touch_down: false,
            pen_queue: VecDeque::new(),
            pen_remaining: 0,
            pen_delay: 0,
            msc: Msc::new(),
            aic: Aic::new(),
            dmac: Dmac::new(),
            lcd: Lcd::with_frame_cycles(board.frame_cycles()),
            dma_jobs: VecDeque::new(),
            audio_dma: [0; super::dmac::CHANNELS],
            aic_regs: [0; 64],
            icdc_regs,
            icdc_reg_addr: 0,
            i2c_regs,
            i2c_dev_addr: 0,
            i2c_reg_addr: 0,
            i2c_tx_phase: 0,
            i2c_rx_mode: false,
            pca9555_state: 0xffff,
            hc595_shift: 0,
            hc595_latch: 0x07,
            key_matrix_state: 0xffff,
            cpm_reg_10: 0,
            ipu_regs: [0; 32],
            ipu_pending: false,
            power_off: false,
            wdt_power_off: false,
            power_hold_cycles: 0,
        }
    }

    /// Translate a logical interrupt source to this board's INTC bit.
    ///
    /// The T900's interrupt controller numbers its sources differently from
    /// the JZ4740: GPIO ports sit at bits 16..11 (one per port), SADC at 18,
    /// DMA at 29, and the timer channels share two lines (0 at 23, the rest
    /// at 21).
    fn irq_bit_for(&self, source: u32) -> u32 {
        if self.board == Board::Model9388 && source == irq::DMA {
            21
        } else if self.board == Board::ModelT900 {
            match source {
                irq::SADC => 18,
                irq::DMA => 29,
                irq::GPIO0 => 16,
                irq::GPIO1 => 15,
                irq::GPIO2 => 14,
                irq::GPIO3 => 13,
                other => other,
            }
        } else {
            source
        }
    }

    fn set_irq_bit(&mut self, bit: u32, level: bool) {
        if level {
            self.irq |= 1 << bit;
        } else {
            self.irq &= !(1 << bit);
        }
    }

    /// Raise or clear an interrupt source.
    pub fn set_irq(&mut self, source: u32, level: bool) {
        let bit = self.irq_bit_for(source);
        self.set_irq_bit(bit, level);
    }

    /// CCLK uses PLL / 1 and PCLK uses PLL / 3. Recovery boot skips
    /// the loader's divider setup, so assume the same ratio there.
    pub(super) fn fast_sdram_clock(&self) -> bool {
        self.cpccr & 0xf0f == 0x200 || (self.board == Board::Model9688 && self.cpccr == 0x0040_1007)
    }

    /// Stop at the first observable event, including masked timer matches.
    pub(super) fn cycles_to_event(&self) -> u64 {
        if !self.dma_jobs.is_empty() || self.lcd.wants_fetch() {
            return 1;
        }
        let mut limit = self.panel_frame_countdown.min(self.lcd.cycles_to_frame());
        for countdown in self.audio_dma {
            if countdown != 0 {
                limit = limit.min(u64::from(countdown));
            }
        }
        if self.sadc_pending != 0 {
            limit = limit.min(self.sadc_countdown);
        }
        if self.pen_ready() {
            limit = limit.min(self.pen_delay.max(1));
        }
        if let Some(cycles) = self.sadc.cycles_to_event() {
            limit = limit.min(cycles);
        }
        if self.power_hold_cycles != 0 {
            limit = limit.min(u64::from(self.power_hold_cycles));
        }
        let rtc_second = u64::from(base_clock_hz(self.board));
        if self.rtc_control & rtc::CONTROL_RTCE != 0 {
            limit = limit.min(rtc_second - self.rtc_fraction);
        }
        if let Some(cycles) = self.aic.cycles_to_next_frame() {
            limit = limit.min(cycles);
        }
        for (i, timer) in self.timers.iter().enumerate() {
            if self.tcu_ter & (1 << i) == 0 || timer.tdfr == 0 {
                continue;
            }
            if self.board == Board::Model9388 {
                let div = u64::from(tcu::PCLK_HZ / tcu::EXTAL_HZ);
                limit = limit.min(u64::from(timer.counter.max(1)) * div - timer.fraction);
            } else if self.tcu_tsr & (1 << i) == 0 {
                limit = limit.min(timer.cycles_to_match_for(self.board));
            }
        }
        limit.max(1)
    }

    /// Advance the peripherals up to the next event or register access.
    pub fn advance(&mut self, cycles: u64) {
        #[cfg(test)]
        {
            self.advances += 1;
        }
        self.cycles = self.cycles.wrapping_add(cycles);
        if self.power_hold_cycles != 0 {
            if u64::from(self.power_hold_cycles) <= cycles {
                self.power_hold_cycles = 0;
                self.release_power_key();
            } else {
                self.power_hold_cycles -= cycles as u32;
            }
        }
        if self.pen_ready() {
            self.pen_delay = self.pen_delay.saturating_sub(cycles);
            if self.pen_delay == 0 {
                self.sample_pen();
            }
        }
        if !self.board.is_pointread() {
            self.sadc.advance(cycles);
            self.sync_sadc_irq();
        }
        if self.sadc_pending != 0 {
            if self.sadc_countdown <= cycles {
                self.sadc_countdown = 0;
                if self.sadc_pending & sadc::ENABLE_PBAT != 0 {
                    self.sadc_battery = sadc::BATTERY_RAW & 0x0fff;
                    self.sadc_status |= sadc::STATE_DRDY;
                }
                self.sadc_pending = 0;
                self.sadc_enable &= sadc::ENABLE_TCH;
                self.sync_sadc_irq();
            } else {
                self.sadc_countdown -= cycles;
            }
        }
        if self.panel_frame_countdown <= cycles {
            self.panel_frame_done = true;
            self.panel_frame_countdown = self.board.frame_cycles();
        } else {
            self.panel_frame_countdown -= cycles;
        }
        let mut audio_done = false;
        for channel in 0..super::dmac::CHANNELS {
            let countdown = &mut self.audio_dma[channel];
            if *countdown == 0 {
                continue;
            }
            if u64::from(*countdown) <= cycles {
                *countdown = 0;
                self.dmac.finish(channel);
                audio_done = true;
            } else {
                *countdown -= cycles as u32;
            }
        }
        if audio_done {
            self.sync_dma_irq();
        }
        if self.board == Board::Model9388 {
            self.advance_9388_timers(cycles);
        } else {
            self.advance_tcu(cycles);
        }
        self.advance_rtc(cycles);
        self.lcd.advance(cycles);
        self.sync_lcd_irq();
        if !self.board.is_pointread() {
            let aic_request = self.aic.advance(cycles);
            self.sync_aic_irq();
            if aic_request {
                self.service_dma();
            }
        }
    }

    /// Advance every clocked timer channel by `cycles` PCLK cycles.
    ///
    /// Each channel counts at `source / prescaler`; the counter is 16 bits and
    /// wraps at `TDFR`. A wrap raises the channel's full-match flag, and
    /// crossing `TDHR` raises the half-match flag. Pending flags are what the
    /// TCU interrupt outputs report, gated by the TMR mask.
    fn advance_tcu(&mut self, cycles: u64) {
        let mut fired = 0u32;
        let board = self.board;
        let base = u64::from(base_clock_hz(board));
        for channel in 0..self.timers.len() {
            let bit = 1u32 << channel;
            if self.tcu_ter & bit == 0 || self.tcu_tsr & bit != 0 {
                continue;
            }
            let tick_hz = self.timers[channel].tick_hz_for(board) as u64;
            if tick_hz == 0 {
                continue;
            }
            let timer = &mut self.timers[channel];
            // Accumulate in source-clock cycles so a slow channel keeps its
            // remainder across calls instead of drifting.
            timer.fraction += cycles * tick_hz;
            let ticks = timer.fraction / base;
            if ticks == 0 {
                continue;
            }
            timer.fraction -= ticks * base;

            let full = timer.tdfr & tcu::COUNTER_MASK;
            let half = timer.tdhr & tcu::COUNTER_MASK;
            let start = timer.counter & tcu::COUNTER_MASK;
            if full == 0 {
                // No period programmed: the counter is free-running and
                // never matches.
                timer.counter = ((start as u64 + ticks) & tcu::COUNTER_MASK as u64) as u32;
                continue;
            }
            let advance = start as u64 + ticks;
            if advance / full as u64 > 0 {
                fired |= bit;
            }
            if half != 0 && half <= full {
                // An equal target is reached again after a whole period.
                let distance = if half > start {
                    half - start
                } else {
                    full - start % full + half
                };
                if ticks >= u64::from(distance) {
                    fired |= bit << 16;
                }
            }
            timer.counter = (advance % full as u64) as u32;
        }
        if fired != 0 {
            // Only newly raised flags wake the CPU; a flag already pending
            // stays asserted until firmware clears it through TFCR.
            self.tcu_tfr |= fired;
        }
        self.sync_tcu_irq();
    }

    /// Push the pending TCU flags onto the three aggregated interrupt lines.
    ///
    /// TCU0 carries channel 0, TCU1 channel 1, TCU2 channels 2..7; the half
    /// match flags ride the same lines.
    fn sync_tcu_irq(&mut self) {
        let active = self.tcu_tfr & !self.tcu_tmr;
        if self.board == Board::ModelT900 {
            self.set_irq_bit(23, active & 0x0001_0001 != 0);
            self.set_irq_bit(21, active & 0x003e_003e != 0);
            return;
        }
        for (output, source) in [(0u32, irq::TCU0), (1, irq::TCU1), (2, irq::TCU2)] {
            let channels: u32 = match output {
                0 => 0x0000_0001,
                1 => 0x0000_0002,
                _ => 0x0000_00fc,
            };
            let flags = channels | (channels << 16);
            self.set_irq(source, active & flags != 0);
        }
    }

    /// Ask every channel whether it has work, queueing one transfer per
    /// channel. A channel stays busy until the machine finishes the job.
    fn service_dma(&mut self) {
        let pointread = self.board.is_pointread();
        for channel in 0..super::dmac::CHANNELS {
            if let Some(job) = self.dmac.poll(channel, &mut self.msc, &self.aic, pointread) {
                self.dma_jobs.push_back(job);
            }
        }
        self.sync_dma_irq();
    }

    /// Retire a job the machine has carried out.
    pub fn finish_dma(&mut self, job: DmaJob) {
        use super::dmac::DmaKind;
        match job.kind {
            // The NAND boards refill the AIC FIFO a slice at a time; the
            // point-reading boards retire whole blocks paced by the codec.
            DmaKind::AudioTx if !self.board.is_pointread() => {
                self.dmac.finish_partial(job.channel, job.bytes / job.unit);
            }
            DmaKind::AudioTx | DmaKind::AudioRx => self.dmac.finish(job.channel),
            DmaKind::Ram | DmaKind::MscRead | DmaKind::MscWrite => {
                self.dmac.finish(job.channel);
                if job.kind != DmaKind::Ram {
                    // The card controller expects the handshake whichever
                    // direction the block moved; a read leaves the data-ready
                    // bits asserted.
                    self.msc.finish_dma(job.kind == DmaKind::MscRead);
                }
            }
        }
        self.sync_dma_irq();
    }

    /// Push a DMA block into the AIC TX FIFO.
    pub fn aic_dma_write(&mut self, bytes: &[u8], sample_bytes: usize) -> usize {
        let done = self.aic.dma_write_tx(bytes, sample_bytes);
        self.sync_aic_irq();
        done
    }

    /// Mix one block of the AIC output at 44.1 kHz mono.
    pub fn mix_audio(&mut self, out: &mut [f32]) {
        self.aic.mix(out);
    }

    fn sync_aic_irq(&mut self) {
        let level = self.aic.irq_level();
        self.set_irq(irq::AIC, level);
    }

    /// Start pacing an audio DMA block. The channel retires once its samples
    /// have had time to drain at the configured codec rate.
    pub(super) fn schedule_audio_dma(&mut self, job: DmaJob) {
        if job.channel >= super::dmac::CHANNELS {
            return;
        }
        let (rate, channels) = self.audio_format(job);
        let bytes = if job.kind == super::dmac::DmaKind::AudioRx && self.capture_8bit() {
            1
        } else {
            2
        };
        let samples = u64::from(job.bytes) / (u64::from(channels) * bytes);
        let mut chunk_cycles = samples * 336_000_000 / u64::from(rate.max(1));
        chunk_cycles = chunk_cycles.clamp(32_768, 60_000_000);
        self.audio_dma[job.channel] = chunk_cycles as u32;
    }

    pub(super) fn capture_8bit(&self) -> bool {
        (self.aic_regs[1] >> 16) & 7 == 0
    }

    /// Q15 output gains. T800 speech is already scaled by its firmware.
    pub(super) fn playback_gain(&self) -> [i32; 2] {
        const UNITY: i32 = 1 << 15;
        if self.board != Board::ModelT900 {
            return [UNITY; 2];
        }
        // Normalize the loudest observed T900 setting to unity. Approximate
        // the analog output with 1 dB steps below it, once per DMA block.
        [17, 18].map(|reg| {
            let level = self.icdc_regs[reg] & 31;
            let trim = (self.icdc_regs[10] >> ((reg - 17) * 4)) & 15;
            if level == 31 && trim == 15 {
                return 0;
            }
            let db = level.saturating_sub(12) + trim;
            (UNITY as f32 * 10f32.powf(-f32::from(db) / 20.)).round() as i32
        })
    }

    /// Sample rate and channel count of an audio DMA block on this board.
    ///
    /// The T900 takes its rate from the ICDC codec register and its channel
    /// count from AICCR.M2S; the T800 uses the JZ4740 AIC sample-rate nibble.
    pub fn audio_format(&self, job: DmaJob) -> (u32, u8) {
        const RATES_4740: [u32; 16] = [
            8000, 11025, 12000, 16000, 22050, 24000, 32000, 44100, 48000, 22050, 22050, 22050,
            22050, 22050, 22050, 22050,
        ];
        const RATES_ICDC: [u32; 16] = [
            96000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 9600, 8000, 22050,
            22050, 22050, 22050, 22050,
        ];
        let rate = match self.board {
            Board::ModelT900 => {
                let reg = self.icdc_regs[4];
                let nibble = if job.kind == super::dmac::DmaKind::AudioRx {
                    reg >> 4
                } else {
                    reg
                };
                RATES_ICDC[(nibble & 0xf) as usize]
            }
            _ => {
                let reg = self.aic_regs[0x84 / 4];
                RATES_4740[((reg >> 8) & 0xf) as usize]
            }
        };
        let stereo = job.kind == super::dmac::DmaKind::AudioRx || self.aic_regs[1] & (1 << 11) == 0;
        (rate, if stereo { 2 } else { 1 })
    }

    fn sync_lcd_irq(&mut self) {
        let level = self.lcd.irq_level();
        self.set_irq(irq::LCD, level);
    }

    fn sync_dma_irq(&mut self) {
        let level = self.dmac.irq_level();
        self.set_irq(irq::DMA, level);
    }

    /// Aggregate the enabled INTC sources into a single IRQ2 line value.
    /// Whether any unmasked interrupt source is pending.
    ///
    /// `ICMR` is an interrupt *mask*: a set bit disables its source, and the
    /// register resets to all ones. Delivering on `irq & mask` would invert
    /// the whole controller, so the un-mask is the complement.
    pub fn intc_pending(&self) -> bool {
        (self.irq & !self.intc_mask) != 0
    }

    fn intc_read(&self, offset: u32) -> u32 {
        match offset {
            0x00 => self.irq,                   // ICSR: raw pending
            0x04 => self.intc_mask,             // ICMR
            0x08 => 0,                          // ICMSR: write-only
            0x0c => 0,                          // ICMCR: write-only
            0x10 => self.irq & !self.intc_mask, // ICPR: unmasked pending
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
    pub fn read_at(&mut self, base: u32, offset: u32, size: u32) -> u32 {
        match base {
            CPM_BASE => match offset {
                0x00 => self.cpccr,
                0x10 => self.cpm_reg_10,
                0x20 => self.clkgr,
                _ => 0,
            },
            INTC_BASE => self.intc_read(offset),
            RTC_BASE => self.rtc_read(offset),
            TCU_BASE => self.tcu_read(offset),
            GPIO_BASE => self.gpio_read(offset),
            UART_BASE => self.uart_read(offset),
            PANEL_BASE => self.panel_read(offset),
            SADC_BASE => self.sadc_read(offset),
            AIC_BASE if self.board.is_pointread() => self.aic_read(offset),
            AIC_BASE => self.aic.read(offset, size),
            MSC_BASE => self.msc.read(offset, size),
            DMAC_BASE if self.board == Board::Model9388 => self.dmac.read_9388(offset, size),
            DMAC_BASE => self.dmac.read(offset, size),
            LCD_BASE => self.lcd.read(offset, size),
            EMC_BASE => self.emc_read(offset),
            I2C_BASE => self
                .i2c_regs
                .get((offset / 4) as usize)
                .copied()
                .unwrap_or(0),
            IPU_BASE => self
                .ipu_regs
                .get((offset / 4) as usize)
                .copied()
                .unwrap_or(0),
            // Unmodelled peripherals read as zero rather than all-ones: a
            // floating 0xffff_ffff makes firmware spin forever on status bits.
            _ => 0,
        }
    }

    pub fn write_at(&mut self, base: u32, offset: u32, size: u32, value: u32) {
        match base {
            CPM_BASE => match offset {
                0x00 => self.cpccr = value,
                // Bit 10 reads back forced high (USB/audio clock gate).
                0x10 => self.cpm_reg_10 = value | (1 << 10),
                0x20 => self.clkgr = value,
                _ => {}
            },
            INTC_BASE => self.intc_write(offset, value),
            RTC_BASE => self.rtc_write(offset, value),
            TCU_BASE => self.tcu_write(offset, size, value),
            GPIO_BASE => self.gpio_write(offset, size, value),
            UART_BASE => self.uart_write(offset, size, value),
            PANEL_BASE => self.panel_write(offset, value),
            SADC_BASE => self.sadc_write(offset, value),
            AIC_BASE if self.board.is_pointread() => self.aic_write(offset, value),
            AIC_BASE => {
                if self.board == Board::Model9388 && offset == super::aic::reg::I2SDIV {
                    self.aic
                        .select_external_rate(value, self.cpccr & (1 << 29) != 0);
                }
                self.aic.write(offset, size, value);
                self.sync_aic_irq();
                if self.aic.tx_dma_requested() {
                    self.service_dma();
                }
            }
            MSC_BASE => self.msc.write(offset, size, value),
            DMAC_BASE => {
                let ready = if self.board == Board::Model9388 {
                    self.dmac.write_9388(offset, size, value)
                } else {
                    self.dmac.write(offset, size, value)
                };
                if ready {
                    self.service_dma();
                }
            }
            LCD_BASE => {
                self.lcd.write(offset, size, value);
                self.sync_lcd_irq();
            }
            EMC_BASE => self.emc_write(offset, value),
            I2C_BASE => self.i2c_write(offset, value),
            IPU_BASE => self.ipu_write(offset, value),
            _ => {}
        }
    }

    /// JZ4750 IPU register write: CTRL.RST leaves OUT_END set and clears the
    /// reset/run bits; CTRL.RUN schedules a frame conversion.
    fn ipu_write(&mut self, offset: u32, value: u32) {
        let index = (offset / 4) as usize;
        if index >= self.ipu_regs.len() {
            return;
        }
        self.ipu_regs[index] = value;
        if offset == 0x00 {
            if value & 0x40 != 0 {
                self.ipu_regs[1] |= 1;
                self.ipu_regs[0] &= !0x42;
            } else if value & 0x02 != 0 {
                self.ipu_pending = true;
                self.ipu_regs[1] |= 1;
            }
        }
    }

    /// Take a pending IPU conversion request and return the first twelve
    /// registers (CTRL..OUT_STRIDE) the machine needs to run it.
    pub fn take_ipu_request(&mut self) -> Option<[u32; 12]> {
        if !std::mem::take(&mut self.ipu_pending) {
            return None;
        }
        let mut regs = [0u32; 12];
        regs.copy_from_slice(&self.ipu_regs[..12]);
        Some(regs)
    }

    /// True once the firmware has powered the board down (RTC hibernate).
    pub fn powered_off(&self) -> bool {
        self.power_off
    }

    /// Take the watchdog power-off write the firmware performed, if any.
    pub fn take_wdt_power_off(&mut self) -> bool {
        std::mem::take(&mut self.wdt_power_off)
    }

    /// AIC register file plus the JZ4750 ICDC codec window.
    fn aic_read(&self, offset: u32) -> u32 {
        match offset & !3 {
            0xa4 => self.aic_regs[0xa4 / 4] & !(1 << 16),
            0xa8 => u32::from(self.icdc_regs[(self.icdc_reg_addr & 0x1f) as usize]),
            aligned => self
                .aic_regs
                .get((aligned / 4) as usize)
                .copied()
                .unwrap_or(0),
        }
    }

    fn aic_write(&mut self, offset: u32, value: u32) {
        match offset & !3 {
            0xa4 => {
                let address = ((value >> 8) & 0x1f) as u8;
                self.icdc_reg_addr = address;
                if value & (1 << 16) != 0 {
                    self.icdc_regs[address as usize] = value as u8;
                }
                self.aic_regs[0xa4 / 4] = value & !(1 << 16);
            }
            0xa8 => self.aic_regs[0xa8 / 4] = value,
            aligned => {
                if let Some(reg) = self.aic_regs.get_mut((aligned / 4) as usize) {
                    *reg = value;
                }
            }
        }
    }

    fn i2c_read_slave(&self) -> u8 {
        if self.i2c_dev_addr == 0x24 {
            if self.i2c_reg_addr & 1 == 0 {
                (self.pca9555_state & 0xff) as u8
            } else {
                (self.pca9555_state >> 8) as u8
            }
        } else {
            0xff
        }
    }

    fn i2c_write(&mut self, offset: u32, value: u32) {
        match offset {
            0x00 => self.i2c_regs[0] = value & 0xff,
            0x04 => {
                self.i2c_regs[1] = value & !0x0c;
                if value & 0x08 != 0 {
                    // START: the next byte written is the slave address.
                    self.i2c_tx_phase = 0;
                    self.i2c_rx_mode = false;
                } else if self.i2c_rx_mode {
                    // Read phase: hand the CPU the next slave register.
                    self.i2c_regs[0] = u32::from(self.i2c_read_slave());
                    self.i2c_regs[0x08 / 4] = 0x06;
                    self.i2c_reg_addr = self.i2c_reg_addr.wrapping_add(1);
                }
                if value & 0x04 != 0 {
                    self.i2c_rx_mode = false;
                    self.i2c_tx_phase = 0;
                }
            }
            0x08 => {
                if value & 0x02 != 0 {
                    let dr = self.i2c_regs[0] as u8;
                    if self.i2c_tx_phase == 0 {
                        self.i2c_dev_addr = dr >> 1;
                        self.i2c_rx_mode = dr & 1 != 0;
                        self.i2c_tx_phase = 1;
                    } else if self.i2c_tx_phase == 1 {
                        self.i2c_reg_addr = dr;
                        self.i2c_tx_phase = 2;
                    }
                    self.i2c_regs[0x08 / 4] = 0x04;
                } else {
                    self.i2c_regs[0x08 / 4] = (value & !0x02) | 0x04;
                }
            }
            _ => {
                if let Some(reg) = self.i2c_regs.get_mut((offset / 4) as usize) {
                    *reg = value;
                }
            }
        }
    }

    /// Press or release one of the T800's 14 active-low expander keys.
    pub fn set_expander_key(&mut self, bit: u8, down: bool) {
        if bit >= 14 {
            return;
        }
        let mask = 1u16 << bit;
        if down {
            self.pca9555_state &= !mask;
        } else {
            self.pca9555_state |= mask;
        }
        // The expander interrupt is wired to PC25.
        if self.board == Board::ModelT800 && self.gpio_im[3] & (1 << 25) == 0 {
            self.gpio_flg[3] |= 1 << 25;
            self.sync_gpio_irq(3);
        }
    }

    fn rtc_read(&self, offset: u32) -> u32 {
        match offset & !3 {
            rtc::CONTROL => self.rtc_control | rtc::CONTROL_WRDY,
            rtc::SECONDS => self.rtc_seconds,
            rtc::ALARM => self.rtc_alarm,
            rtc::REGULATOR => self.rtc_regulator,
            rtc::HOLD => self.rtc_hold,
            rtc::WAKE_FREQ => self.rtc_wake_freq,
            rtc::WAKE_COUNT => self.rtc_wake_count,
            rtc::WAKE_CONTROL => self.rtc_wake_control,
            rtc::WAKE_STATUS => self.rtc_wake_status,
            rtc::SCRATCH => self.rtc_scratch,
            _ => 0,
        }
    }

    fn rtc_write(&mut self, offset: u32, value: u32) {
        match offset & !3 {
            rtc::CONTROL => {
                // T900 clears pending flags by writing back the register
                // with just the acknowledged bits cleared.
                let clear = if self.board == Board::ModelT900 {
                    !value
                } else {
                    value
                };
                let kept = self.rtc_control & !(clear & rtc::CONTROL_W1C);
                self.rtc_control =
                    (kept & !rtc::CONTROL_WRITABLE) | (value & rtc::CONTROL_WRITABLE);
            }
            rtc::SECONDS => {
                // Reloading the counter restarts the second, so the fraction
                // starts over with it.
                self.rtc_seconds = value;
                self.rtc_fraction = 0;
                self.rtc_control &= !rtc::CONTROL_1HZ;
            }
            rtc::ALARM => {
                self.rtc_alarm = value;
                self.rtc_control &= !rtc::CONTROL_AF;
            }
            rtc::REGULATOR => self.rtc_regulator = value & 0x83ff_ffff,
            rtc::HOLD => {
                self.rtc_hold = value & rtc::HOLD_PD;
                if self.rtc_hold & rtc::HOLD_PD != 0 {
                    self.power_off = true;
                }
            }
            rtc::WAKE_FREQ => self.rtc_wake_freq = value & 0x0000_ffe0,
            rtc::WAKE_COUNT => self.rtc_wake_count = value & 0x0000_0fe0,
            rtc::WAKE_CONTROL => self.rtc_wake_control = value & 0x0000_0001,
            rtc::WAKE_STATUS => self.rtc_wake_status &= !(value & 0x33),
            rtc::SCRATCH => self.rtc_scratch = value,
            _ => {}
        }
        self.sync_rtc_irq();
    }

    pub(super) fn watchdog_shutdown(&mut self) {
        self.power_off = true;
    }

    /// Keep only the battery-backed domain running during hibernation.
    pub(super) fn standby(&mut self, cycles: u64) -> bool {
        self.advance_rtc(cycles);
        self.rtc_wake_control & 1 != 0
            && self.rtc_control & (rtc::CONTROL_AE | rtc::CONTROL_AF)
                == rtc::CONTROL_AE | rtc::CONTROL_AF
    }

    pub(super) fn restart(&mut self, alarm: bool) {
        let mut fresh = Self::new_for(self.board);
        fresh.rtc_seconds = self.rtc_seconds;
        fresh.rtc_fraction = self.rtc_fraction;
        fresh.rtc_alarm = self.rtc_alarm;
        fresh.rtc_wake_control = if alarm { 0 } else { self.rtc_wake_control };
        fresh.rtc_control = self.rtc_control;
        fresh.rtc_regulator = self.rtc_regulator;
        fresh.rtc_scratch = self.rtc_scratch;
        // The linked kernel expects the loader to distinguish a scheduled
        // cold boot from an ordinary power key reset.
        if alarm && self.board == Board::ModelT900 && self.rtc_scratch == 0x1234_5679 {
            fresh.rtc_scratch = 0x1234_5670;
            fresh.rtc_control &= !rtc::CONTROL_AF;
        }
        fresh.rtc_wake_status = if alarm { 1 } else { 2 };
        fresh.sync_rtc_irq();
        *self = fresh;
    }

    /// Count the RTC's own clock and roll the seconds counter over.
    fn advance_rtc(&mut self, cycles: u64) {
        if self.rtc_control & rtc::CONTROL_RTCE == 0 {
            return;
        }
        let per_second = u64::from(base_clock_hz(self.board));
        self.rtc_fraction += cycles;
        if self.rtc_fraction < per_second {
            return;
        }
        let seconds = self.rtc_fraction / per_second;
        self.rtc_fraction -= seconds * per_second;
        self.rtc_seconds = self.rtc_seconds.wrapping_add(seconds as u32);
        self.rtc_control |= rtc::CONTROL_1HZ;
        if self.rtc_control & rtc::CONTROL_AE != 0 && self.rtc_seconds == self.rtc_alarm {
            self.rtc_control |= rtc::CONTROL_AF;
        }
        self.sync_rtc_irq();
    }

    /// Drive the RTC interrupt from its flags and their enables.
    fn sync_rtc_irq(&mut self) {
        let second =
            self.rtc_control & rtc::CONTROL_1HZIE != 0 && self.rtc_control & rtc::CONTROL_1HZ != 0;
        let alarm =
            self.rtc_control & rtc::CONTROL_AIE != 0 && self.rtc_control & rtc::CONTROL_AF != 0;
        self.set_irq(irq::RTC, second || alarm);
    }

    /// Set the wall clock the RTC reports at reset.
    ///
    /// A frontend passes the host time so the firmware does not conclude that
    /// its backup battery went flat; a headless probe keeps the factory date
    /// so runs stay reproducible.
    pub fn set_rtc_seconds(&mut self, seconds: u32) {
        self.rtc_seconds = seconds;
        self.rtc_fraction = 0;
    }

    /// The 9388 uses three 32-bit down counters on a 12 MHz clock.
    /// Channels 0..2 signal IRQs 24..22 and reload on underflow.
    fn advance_9388_timers(&mut self, cycles: u64) {
        const DIV: u64 = (tcu::PCLK_HZ / tcu::EXTAL_HZ) as u64;
        for i in 0..3 {
            let timer = &mut self.timers[i];
            if self.tcu_ter & (1 << i) == 0 || timer.tdfr == 0 {
                continue;
            }
            timer.fraction += cycles;
            if timer.fraction < DIV {
                continue;
            }
            let ticks = timer.fraction / DIV;
            timer.fraction %= DIV;
            if ticks >= timer.counter as u64 {
                let extra = (ticks - timer.counter as u64) % timer.tdfr as u64;
                timer.counter = timer.tdfr - extra as u32;
                timer.control |= 0x40;
                self.set_irq(24 - i as u32, true);
            } else {
                timer.counter -= ticks as u32;
            }
        }
    }

    fn tcu_read(&self, offset: u32) -> u32 {
        if self.board == Board::Model9388 {
            if offset == 0 {
                return self.tcu_ter;
            }
            if offset < 0x60 {
                let timer = &self.timers[(offset / 0x20) as usize];
                match offset % 0x20 {
                    0x10 => return timer.tdfr,
                    0x14 => return timer.counter,
                    0x18 => return timer.control,
                    _ => {}
                }
            }
        }
        match offset {
            tcu::TER => self.tcu_ter,
            tcu::TSR => self.tcu_tsr,
            tcu::TMR => self.tcu_tmr,
            tcu::TFR => self.tcu_tfr,
            // Channel 0's counter is mirrored at 0x08 for the firmware's
            // short delay loops, which read it without the 0x40 base.
            tcu::TCNT0 => self.timers[0].counter & tcu::COUNTER_MASK,
            tcu::TESR
            | tcu::TECR
            | tcu::TFSR
            | tcu::TFCR
            | tcu::TSSR
            | tcu::TMSR
            | tcu::TMCR
            | tcu::TSCR => 0,
            0x04 | 0x0c => 1,
            _ if offset >= tcu::CHANNEL_BASE => {
                let relative = offset - tcu::CHANNEL_BASE;
                let channel = (relative / tcu::CHANNEL_STRIDE) as usize;
                let reg = relative % tcu::CHANNEL_STRIDE;
                match self.timers.get(channel) {
                    Some(timer) => match reg {
                        tcu::TDFR => timer.tdfr & tcu::COUNTER_MASK,
                        tcu::TDHR => timer.tdhr & tcu::COUNTER_MASK,
                        tcu::TCNT => timer.counter & tcu::COUNTER_MASK,
                        tcu::TCSR => timer.control & tcu::TCSR_WRITE_MASK,
                        _ => 0,
                    },
                    None => 0,
                }
            }
            _ => 0,
        }
    }

    fn tcu_write(&mut self, offset: u32, _size: u32, value: u32) {
        if self.board == Board::Model9388 {
            let channel = offset / 0x20;
            if offset == 0 {
                self.tcu_ter = value & 7;
            } else if channel < 3 {
                let timer = &mut self.timers[channel as usize];
                match offset % 0x20 {
                    0x10 => timer.tdfr = value,
                    0x14 => timer.counter = value,
                    0x18 => {
                        timer.control = value;
                        self.set_irq(24 - channel, value & 0x40 != 0);
                    }
                    _ => {}
                }
            }
            return;
        }
        if self.board.is_pointread() && offset == 0x04 && value & 1 != 0 {
            // WDT_TCER enable: the firmware's power-off routine toggles the
            // watchdog from a tight loop, and the machine halts the CPU when
            // the write came from that routine.
            self.wdt_power_off = true;
        }
        match offset {
            tcu::TESR => self.tcu_ter |= value & 0xff,
            tcu::TECR => self.tcu_ter &= !(value & 0xff),
            tcu::TSSR => self.tcu_tsr |= value & 0xff,
            tcu::TSCR => self.tcu_tsr &= !(value & 0xff),
            tcu::TFSR => self.tcu_tfr |= value & 0x00ff_00ff,
            tcu::TFCR => self.tcu_tfr &= !(value & 0x00ff_00ff),
            tcu::TMSR => self.tcu_tmr |= value & 0x00ff_00ff,
            tcu::TMCR => self.tcu_tmr &= !(value & 0x00ff_00ff),
            _ if offset >= tcu::CHANNEL_BASE => {
                let relative = offset - tcu::CHANNEL_BASE;
                let channel = (relative / tcu::CHANNEL_STRIDE) as usize;
                let reg = relative % tcu::CHANNEL_STRIDE;
                if let Some(timer) = self.timers.get_mut(channel) {
                    match reg {
                        tcu::TDFR => timer.tdfr = value & tcu::COUNTER_MASK,
                        tcu::TDHR => timer.tdhr = value & tcu::COUNTER_MASK,
                        tcu::TCNT => timer.counter = value & tcu::COUNTER_MASK,
                        tcu::TCSR => {
                            // Keep the fractional remainder when the clock
                            // source changes: it belongs to the old rate, so
                            // drop it instead of carrying a stale phase.
                            timer.fraction = 0;
                            timer.control = value & tcu::TCSR_WRITE_MASK;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.sync_tcu_irq();
    }

    fn gpio_read(&mut self, offset: u32) -> u32 {
        let port = (offset >> 8) as usize;
        let reg = offset & 0xff;
        if port >= 4 {
            return 0;
        }
        // The kernel uses 0x30-byte GPIO banks. Keep the loader's
        // 0x100-stride PIN registers accessible during bootstrap.
        if self.board == Board::Model9388 && (0x60..0xc0).contains(&offset) {
            let bank = (offset / 0x30) as usize;
            return match offset % 0x30 {
                0x00 => self.gpio_pin[bank],
                0x18 => self.gpio_9388_trigger[bank][0],
                0x1c => self.gpio_9388_trigger[bank][1],
                0x20 => !self.gpio_im[bank],
                0x28 => self.gpio_flg[bank],
                _ => 0,
            };
        }
        match reg {
            gpio::PIN => {
                if self.board == Board::ModelT900 {
                    return self.t900_gpio_matrix(port);
                }
                if self.board.is_pointread() {
                    return self.gpio_dat[port];
                }
                let mut level = self.gpio_pin[port];
                if port == 2 && self.nand_busy {
                    level &= !(1 << 30);
                    self.nand_busy = false;
                }
                level
            }
            gpio::DAT => {
                if self.board == Board::ModelT900 {
                    return self.t900_gpio_matrix(port);
                }
                self.gpio_dat[port]
            }
            gpio::PE => self.gpio_pe[port],
            gpio::FUN => self.gpio_fun[port],
            gpio::SEL => self.gpio_sel[port],
            gpio::DIR => self.gpio_dir[port],
            gpio::TRG => self.gpio_trg[port],
            gpio::IM => self.gpio_im[port],
            gpio::FLG => self.gpio_flg[port],
            _ => 0,
        }
    }

    fn gpio_write(&mut self, offset: u32, _size: u32, value: u32) {
        if self.board == Board::Model9388 && (0x60..0xc0).contains(&offset) {
            let bank = (offset / 0x30) as usize;
            match offset % 0x30 {
                0x18 => self.gpio_9388_trigger[bank][0] = value,
                0x1c => self.gpio_9388_trigger[bank][1] = value,
                0x20 => self.gpio_im[bank] = !value,
                0x28 => self.gpio_flg[bank] &= !value,
                _ => return,
            }
            self.sync_gpio_irq(bank);
            return;
        }
        let port = (offset >> 8) as usize;
        let reg = offset & 0xff;
        if port >= 4 {
            return;
        }
        let prev_c = self.gpio_dat[2];
        let prev_d = self.gpio_dat[3];
        match reg {
            gpio::DAT => self.gpio_dat[port] = value,
            // Driving the output latch set is also how this firmware
            // acknowledges port interrupts: the bits it writes drop out of the
            // latch, and the port line follows.
            gpio::DATS => {
                self.gpio_dat[port] |= value;
                self.gpio_flg[port] &= !value;
            }
            gpio::DATC => self.gpio_dat[port] &= !value,
            gpio::PE => self.gpio_pe[port] = value,
            gpio::PES => self.gpio_pe[port] |= value,
            gpio::PEC => self.gpio_pe[port] &= !value,
            gpio::FUN => self.gpio_fun[port] = value,
            gpio::FUNS => self.gpio_fun[port] |= value,
            gpio::FUNC => self.gpio_fun[port] &= !value,
            gpio::SEL => self.gpio_sel[port] = value,
            gpio::SELS => self.gpio_sel[port] |= value,
            gpio::SELC => self.gpio_sel[port] &= !value,
            gpio::DIR => self.gpio_dir[port] = value,
            gpio::DIRS => self.gpio_dir[port] |= value,
            gpio::DIRC => self.gpio_dir[port] &= !value,
            gpio::TRG => self.gpio_trg[port] = value,
            gpio::TRGS => self.gpio_trg[port] |= value,
            gpio::TRGC => self.gpio_trg[port] &= !value,
            gpio::IM => self.gpio_im[port] = value,
            gpio::IMS => self.gpio_im[port] |= value,
            gpio::IMC => self.gpio_im[port] &= !value,
            // FLG is write-one-to-clear: the firmware acknowledges the pins it
            // has handled and leaves the rest latched.
            gpio::FLG => self.gpio_flg[port] &= !value,
            _ => {}
        }
        // The T900 keys are scanned through a 74HC595: PD25 clocks a serial
        // bit (PC31) in, PC30 latches it as the active matrix column.
        if self.board == Board::ModelT900 {
            if (prev_d & (1 << 25)) == 0 && (self.gpio_dat[3] & (1 << 25)) != 0 {
                let serial = ((self.gpio_dat[2] >> 31) & 1) as u8;
                self.hc595_shift = (self.hc595_shift >> 1) | (serial << 7);
            }
            if (prev_c & (1 << 30)) == 0 && (self.gpio_dat[2] & (1 << 30)) != 0 {
                self.hc595_latch = self.hc595_shift;
            }
        }
        self.sync_gpio_irq(port);
    }

    /// Port levels with the T900 key matrix overlaid on PC23/PC24.
    fn t900_gpio_matrix(&self, port: usize) -> u32 {
        let mut level = self.gpio_dat[port];
        // Clearing the IRQ latch must not release the physical power switch.
        if port == 1 && self.power_hold_cycles != 0 {
            level &= !(1 << 31);
        }
        if port != 2 {
            return level;
        }
        level &= !((1 << 23) | (1 << 24));
        let col = self.hc595_latch & 7;
        if col < 7 {
            if (self.key_matrix_state >> col) & 1 != 0 {
                level |= 1 << 23;
            }
            if (self.key_matrix_state >> (col + 7)) & 1 != 0 {
                level |= 1 << 24;
            }
        } else {
            if self.key_matrix_state & 0x007f == 0x007f {
                level |= 1 << 23;
            }
            if self.key_matrix_state & 0x3f80 == 0x3f80 {
                level |= 1 << 24;
            }
        }
        level
    }

    /// Raise or drop one port's interrupt line from its latched flags.
    ///
    /// The JZ4740 groups the four ports onto four INTC sources, so a key on
    /// port B arrives as GPIO1 rather than as some shared keyboard interrupt.
    /// `IM` is a mask that resets set, so the firmware has to clear a pin's bit
    /// (`IMC`) before that pin can interrupt.
    fn sync_gpio_irq(&mut self, port: usize) {
        let source = match port {
            0 => irq::GPIO0,
            1 => irq::GPIO1,
            2 => irq::GPIO2,
            _ => irq::GPIO3,
        };
        let level = self.gpio_flg[port] & !self.gpio_im[port] != 0;
        self.set_irq(source, level);
    }

    /// Latch a level change on one port and refresh its interrupt line.
    fn latch_gpio(&mut self, port: usize, changed: u32) {
        if changed == 0 || port >= 4 {
            return;
        }
        self.gpio_flg[port] |= changed;
        self.sync_gpio_irq(port);
    }

    /// True while any port holds a latched interrupt the CPU has not taken.
    pub fn gpio_pending(&self) -> bool {
        (0..4).any(|port| self.gpio_flg[port] & !self.gpio_im[port] != 0)
    }

    /// Read-only snapshot of the four ports as `(pin, dat, pe, im, flag)`.
    ///
    /// Sampling `pin` through [`Soc::read_at`] has side effects on port C, so
    /// diagnostics use this instead.
    pub fn gpio_snapshot(&self) -> [(u32, u32, u32, u32, u32); 4] {
        let mut ports = [(0, 0, 0, 0, 0); 4];
        for port in 0..4 {
            ports[port] = (
                self.gpio_pin[port],
                self.gpio_dat[port],
                self.gpio_pe[port],
                self.gpio_im[port],
                self.gpio_flg[port],
            );
        }
        ports
    }

    /// Drop every latched port flag once the CPU has taken the interrupt.
    ///
    /// The key stays readable through `PIN` for as long as it is held.
    pub fn acknowledge_gpio(&mut self) {
        for port in 0..4 {
            self.gpio_flg[port] = 0;
            self.sync_gpio_irq(port);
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

    /// The panel block: control writes latch a "ready" status, and the status
    /// register also reports frame completion the host would generate.
    fn panel_read(&self, offset: u32) -> u32 {
        // The 9388 uses this SSI port for the TSC2100. Two words are
        // clocked per register read. Bit 2 indicates receive data.
        if self.board == Board::Model9388 && offset == PANEL_STATUS {
            return PANEL_READY | 0x04;
        }
        if offset & !3 == 0x0c {
            let mut status = 0;
            if self.panel_ready {
                status |= PANEL_READY;
            }
            if self.panel_frame_done {
                status |= PANEL_FRAME_DONE;
            }
            return status;
        }
        let index = (offset / 4) as usize;
        self.panel_regs.get(index).copied().unwrap_or(0)
    }

    fn panel_write(&mut self, offset: u32, value: u32) {
        if self.board == Board::Model9388 && offset == 0 && value == 0xffff {
            self.panel_regs[0] = match self.panel_regs[0] {
                0x8820 => 0x40, // BAT1 conversion complete
                0x80a0 => 1092, // 4 V at 1875/512 mV per count
                _ => 0,
            };
            return;
        }
        if offset & !3 == 0x0c {
            if value & PANEL_FRAME_DONE != 0 {
                self.panel_frame_done = false;
            }
            return;
        }
        let index = (offset / 4) as usize;
        if let Some(reg) = self.panel_regs.get_mut(index) {
            *reg = value;
        }
        // Any control write means the panel accepted the previous command.
        if offset < 0x0c {
            self.panel_ready = true;
        }
    }

    /// SADC: a battery channel the firmware polls for pack voltage and a
    /// two-sample touch FIFO. Conversions complete after a short delay, like
    /// the real 1 ms ADC cycle.
    fn sadc_read(&mut self, offset: u32) -> u32 {
        if !self.board.is_pointread() {
            let value = self.sadc.read(offset);
            self.sync_sadc_irq();
            return value;
        }
        match offset {
            sadc::ENABLE => self.sadc_enable,
            sadc::CONFIG => self.sadc_config,
            sadc::CONTROL => self.sadc_control,
            sadc::STATE => self.sadc_status,
            sadc::SAME => self.sadc_same,
            sadc::WAIT => self.sadc_wait,
            sadc::TOUCH => self.sadc_touch_pop(),
            sadc::BATTERY => self.sadc_battery,
            _ => 0,
        }
    }

    fn sadc_write(&mut self, offset: u32, value: u32) {
        if !self.board.is_pointread() {
            self.sadc.write(offset, value);
            self.sync_sadc_irq();
            return;
        }
        match offset {
            sadc::ENABLE => {
                self.sadc_enable = value & 0x07;
                // The T900 polls AUX for at most 1000 iterations. An
                // unconnected input reads zero and is immediately ready.
                if self.board == Board::ModelT900 && self.sadc_enable & 1 != 0 {
                    self.sadc_status |= 1;
                    self.sadc_enable &= !1;
                }
                self.sadc_pending |= self.sadc_enable & !sadc::ENABLE_TCH;
                if self.sadc_pending != 0 && self.sadc_countdown == 0 {
                    self.sadc_countdown = SADC_CONVERSION_CYCLES;
                }
            }
            sadc::CONFIG => self.sadc_config = value,
            sadc::CONTROL => self.sadc_control = value & 0x1f,
            sadc::STATE => self.sadc_status &= !(value & 0x1f),
            sadc::SAME => self.sadc_same = value,
            sadc::WAIT => self.sadc_wait = value,
            sadc::TOUCH => {
                self.sadc_touch_count = 0;
                self.sadc_touch_head = 0;
            }
            sadc::BATTERY => self.sadc_battery = 0,
            _ => {}
        }
        self.sync_sadc_irq();
    }

    fn sync_sadc_irq(&mut self) {
        let pending = if self.board.is_pointread() {
            self.sadc_status & !self.sadc_control & 0x1f != 0
        } else {
            self.sadc.irq_pending()
        };
        self.set_irq(irq::SADC, pending);
    }

    fn pen_ready(&self) -> bool {
        self.board.is_pointread()
            && self.sadc_enable & sadc::ENABLE_TCH != 0
            && self.sadc_status & (4 | sadc::STATE_PENU) == 0
            && (self.touch_down || !self.pen_queue.is_empty())
    }

    // The firmware filters a burst of five coordinate/pressure pairs.
    // Keep each pair stable until the driver acknowledges data ready.
    fn sample_pen(&mut self) {
        if self.pen_remaining == 0 {
            match self.pen_queue.pop_front() {
                Some(None) => {
                    self.touch_down = false;
                    self.sadc_status |= sadc::STATE_PENU;
                    self.sync_sadc_irq();
                    return;
                }
                Some(Some(xy)) => {
                    if !self.touch_down {
                        self.sadc_status |= sadc::STATE_PEND;
                    }
                    self.touch_down = true;
                    self.sadc_touch = [xy, (2500 << 16) | 500];
                }
                None => {}
            }
            self.pen_remaining = 5;
        }
        self.sadc_touch_count = 2;
        self.sadc_touch_head = 0;
        self.pen_remaining -= 1;
        self.pen_delay = if self.pen_remaining == 0 && self.pen_queue.is_empty() {
            3_360_000 // 10 ms between stationary samples
        } else {
            8000
        };
        self.sadc_status |= 4;
        self.sync_sadc_irq();
    }

    fn sadc_touch_pop(&mut self) -> u32 {
        if self.sadc_touch_count == 0 {
            return 0;
        }
        let value = self.sadc_touch[self.sadc_touch_head % 2];
        self.sadc_touch_head += 1;
        self.sadc_touch_count -= 1;
        value
    }

    /// Press the power switch: pull its pin low and release it automatically
    /// after `hold_cycles` (800 ms-scale hold the firmware needs to power off).
    pub fn press_power_key(&mut self, hold_cycles: u32) {
        let (port, mask) = match self.board {
            Board::ModelT800 => (3, 1u32 << 29),
            Board::ModelT900 => (1, 1u32 << 31),
            _ => return,
        };
        self.power_hold_cycles = if hold_cycles == 0 {
            800_000_000
        } else {
            hold_cycles
        };
        self.drive_pin(port, mask, false);
    }

    /// Release the power switch immediately.
    pub fn release_power_key(&mut self) {
        self.power_hold_cycles = 0;
        match self.board {
            Board::ModelT800 => self.drive_pin(3, 1 << 29, true),
            Board::ModelT900 => self.drive_pin(1, 1 << 31, true),
            _ => {}
        }
    }

    /// Only the 9388 power switch is active high.
    pub fn set_key(&mut self, key: Key, down: bool) {
        if self.board == Board::ModelT800 {
            // Power is a direct active-low pin; the other keys sit on the
            // PCA9555 expander as firmware key codes.
            let bit = match key {
                Key::Power => {
                    if down {
                        self.press_power_key(0);
                    } else {
                        self.release_power_key();
                    }
                    return;
                }
                Key::Ok => 0,
                Key::Cancel => 0x9d,
                Key::Left => 0x05,
                Key::Right => 0x06,
                Key::Up => 0x03,
                Key::Down => 0x04,
            };
            if bit < 14 {
                self.set_expander_key(bit, down);
            }
            return;
        }
        if self.board == Board::ModelT900 {
            // Power is PB31 (active low); navigation keys are matrix codes.
            if key == Key::Power {
                if down {
                    self.press_power_key(0);
                } else {
                    self.release_power_key();
                }
                return;
            }
            let code = match key {
                Key::Up => 0x00,
                Key::Down => 0x04,
                Key::Ok => 0x06,
                Key::Cancel => 0x0d,
                Key::Left => 0x05,
                Key::Right => 0x0b,
                Key::Power => unreachable!(),
            };
            self.set_t900_key(code, down);
            return;
        }
        let (port, mask) = key.wiring_for(self.board);
        let active_high = self.board == Board::Model9388 && key == Key::Power;
        self.drive_pin(port, mask, down == active_high);
    }

    /// Press or release one of the T900's 14 keypad contacts. Keys below 14
    /// are scanned from the 2x7 matrix; higher codes are GUI key messages.
    pub fn set_t900_key(&mut self, code: u32, down: bool) {
        if self.board != Board::ModelT900 || code >= 14 {
            return;
        }
        let bit = 1u16 << code;
        if down {
            self.key_matrix_state &= !bit;
        } else {
            self.key_matrix_state |= bit;
        }
        let pin = if code < 7 { 1 << 23 } else { 1 << 24 };
        if self.gpio_im[2] & pin == 0 {
            self.gpio_flg[2] |= pin;
            self.sync_gpio_irq(2);
        }
    }

    fn drive_pin(&mut self, port: usize, mask: u32, high: bool) {
        let before = self.gpio_pin[port];
        if high {
            self.gpio_pin[port] |= mask;
        } else {
            self.gpio_pin[port] &= !mask;
        }
        if self.board.is_pointread() {
            // The point-reading boards read PIN/DAT from the output latch.
            if high {
                self.gpio_dat[port] |= mask;
            } else {
                self.gpio_dat[port] &= !mask;
            }
        }
        if self.board == Board::Model9388 {
            // The keypad ISR alternates falling (2) and rising (3) edges.
            let pin = mask.trailing_zeros() as usize;
            let trigger = self.gpio_9388_trigger[port][pin / 16] >> (2 * (pin % 16));
            if self.gpio_im[port] & mask != 0 || trigger & 3 != 2 + u32::from(high) {
                return;
            }
        }
        let changed = before ^ self.gpio_pin[port];
        self.latch_gpio(port, changed);
    }

    /// Drive the active-low USB/charger detect input.
    ///
    /// A connected charger pulls the pin low; the firmware reads it to decide
    /// between its charging idle state and a normal boot, and the level change
    /// also latches the port so a plugged cable wakes the idle loop.
    pub fn set_usb_power(&mut self, connected: bool) {
        let (port, mask) = match self.board {
            Board::Model9588 | Board::Model9688 => (1, 1 << 18),
            Board::Model9388 => (2, 1 << 25),
            Board::ModelT800 => (3, 1 << 29),
            Board::ModelT900 => (2, 1 << 12),
        };
        self.drive_pin(port, mask, !connected);
    }

    /// Report a pen position (raw SADC codes) or a pen-up event.
    pub fn set_touch(&mut self, x: u32, y: u32, down: bool) {
        if self.board.is_pointread() {
            let event = down.then_some(0x8000_0000 | ((y & 0xfff) << 16) | (x & 0xfff));
            let previous = self
                .pen_queue
                .back()
                .copied()
                .unwrap_or_else(|| self.touch_down.then_some(self.sadc_touch[0]));
            if event == previous {
                return;
            }
            if self.pen_queue.len() >= 128 {
                if previous.is_some() && down {
                    self.pen_queue.pop_back();
                } else {
                    self.pen_queue.pop_front();
                }
            }
            self.pen_queue.push_back(event);
            self.pen_delay = self.pen_delay.min(8000);
            return;
        }
        self.sadc
            .set_touch((x & 0x0fff) as u16, (y & 0x0fff) as u16, down);
        self.drive_pen_gpio(down);
        self.sync_sadc_irq();
    }

    /// Release the pen at its last reported position.
    pub fn release_touch(&mut self) {
        self.sadc.release();
        self.drive_pen_gpio(false);
        self.sync_sadc_irq();
    }

    fn drive_pen_gpio(&mut self, down: bool) {
        if self.board == Board::Model9588 {
            // The pen also drives PC27 low while it touches the panel.
            let pen = 1 << 27;
            if down {
                self.gpio_pin[2] &= !pen;
            } else {
                self.gpio_pin[2] |= pen;
            }
        }
    }

    /// Report a pen position in panel pixels on the 9688.
    pub fn touch_9688(&mut self, point: Option<(usize, usize)>) {
        match point {
            Some((x, y)) => {
                let (x, y) = sadc::sample_9688(x, y);
                self.sadc.set_touch(x as u16, y as u16, true);
            }
            None if self.sadc.touch_down() => self.sadc.release(),
            None => {}
        }
        self.sync_sadc_irq();
    }

    fn emc_read(&mut self, offset: u32) -> u32 {
        if self.board == Board::Model9388 && offset == 0x50 {
            // NFCSR bit 7 samples NAND ready/busy on the 9388.
            let ready = !std::mem::take(&mut self.nand_busy);
            return (self.emc_regs[0x50 / 4] & !0x80) | if ready { 0x80 } else { 0 };
        }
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
        if offset == 0x100
            && (value & 0x10 != 0 || self.board == Board::Model9688 && value & 1 != 0)
        {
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
    fn sync(&mut self, elapsed: &mut u64) {
        if *elapsed != 0 {
            self.soc.borrow_mut().advance(std::mem::take(elapsed));
        }
    }

    fn read(&mut self, offset: u32, size: u32) -> u32 {
        self.soc.borrow_mut().read_at(self.base, offset, size)
    }

    fn write(&mut self, offset: u32, size: u32, value: u32) {
        self.soc
            .borrow_mut()
            .write_at(self.base, offset, size, value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointread_stroke_keeps_moves_and_release_in_order() {
        for board in [Board::ModelT800, Board::ModelT900] {
            let mut soc = Soc::new_for(board);
            soc.sadc_write(sadc::ENABLE, 4);
            soc.set_touch(100, 200, true);
            soc.set_touch(300, 400, true);
            soc.set_touch(0, 0, false);
            for (x, y) in [(100, 200), (300, 400)] {
                for _ in 0..5 {
                    soc.advance(8000);
                    assert_ne!(soc.sadc_read(sadc::STATE) & 4, 0);
                    assert_eq!(soc.sadc_read(sadc::TOUCH), 0x8000_0000 | y << 16 | x);
                    assert_ne!(soc.sadc_read(sadc::TOUCH), 0);
                    soc.sadc_write(sadc::STATE, 0x1f);
                }
            }
            soc.advance(8000);
            assert_eq!(soc.sadc_read(sadc::STATE), sadc::STATE_PENU);
            soc.sadc_write(sadc::STATE, 0x1f);
            assert_eq!(soc.irq & (1 << soc.irq_bit_for(irq::SADC)), 0);
        }
    }

    #[test]
    fn model_9388_samples_the_charger_and_keypad_on_separate_banks() {
        let mut soc = Soc::new_for(Board::Model9388);
        assert_eq!(soc.read_at(GPIO_BASE, 0x60, 4) & 0x0200_0021, 0x0200_0021);
        assert_eq!(soc.read_at(GPIO_BASE, 0x90, 4) & 0xff, 0xff);
        soc.set_usb_power(true);
        assert_eq!(soc.read_at(GPIO_BASE, 0x60, 4) & (1 << 25), 0);
        soc.set_usb_power(false);
        assert_ne!(soc.read_at(GPIO_BASE, 0x60, 4) & (1 << 25), 0);

        let mut other = Soc::new();
        other.write_at(GPIO_BASE, gpio::DIR, 4, 7);
        assert_eq!(other.read_at(GPIO_BASE, 0x60, 4), 7);
        assert_eq!(other.read_at(GPIO_BASE, 0x90, 4), 0);
    }

    #[test]
    fn model_9388_emc_samples_nand_busy_once_before_ready() {
        let mut soc = Soc::new_for(Board::Model9388);
        soc.nand_busy = true;
        assert_eq!(soc.read_at(EMC_BASE, 0x50, 4) & 0x80, 0);
        assert_eq!(soc.read_at(EMC_BASE, 0x50, 4) & 0x80, 0x80);
    }

    #[test]
    fn model_9388_battery_conversion_is_read_over_ssi() {
        let mut soc = Soc::new_for(Board::Model9388);
        for (command, result) in [(0x8820, 0x40), (0x80a0, 1092)] {
            soc.write_at(PANEL_BASE, 0, 4, command);
            soc.write_at(PANEL_BASE, 0, 4, 0xffff);
            assert_eq!(soc.read_at(PANEL_BASE, PANEL_STATUS, 4) & 0x84, 0x84);
            assert_eq!(soc.read_at(PANEL_BASE, 0, 4), result);
        }
    }

    #[test]
    fn model_9388_gui_timer_reloads_and_acknowledges_irq_23() {
        let mut soc = Soc::new_for(Board::Model9388);
        soc.write_at(INTC_BASE, 0x0c, 4, 1 << 23);
        soc.write_at(TCU_BASE, 0x38, 2, 0x25);
        soc.write_at(TCU_BASE, 0x30, 4, 300_000);
        soc.write_at(TCU_BASE, 0x34, 4, 300_000);
        soc.write_at(TCU_BASE, 0, 1, 2);
        soc.advance(2_099_999);
        assert!(!soc.intc_pending());
        soc.advance(1);
        assert!(soc.intc_pending());
        assert_eq!(soc.read_at(TCU_BASE, 0x38, 2), 0x65);
        assert_eq!(soc.read_at(TCU_BASE, 0x34, 4), 300_000);
        soc.write_at(TCU_BASE, 0x38, 2, 0x25);
        assert!(!soc.intc_pending());
        soc.advance(2_100_000);
        assert!(soc.intc_pending());
    }

    /// Program channel 0 to tick at PCLK/64 and period 100, then run it.
    fn timer_period_100() -> Soc {
        let mut soc = Soc::new();
        // TCSR: PCLK source (bit 0), prescaler 64 (field 3).
        soc.write_at(TCU_BASE, tcu::CHANNEL_BASE + tcu::TCSR, 4, 0x19);
        soc.write_at(TCU_BASE, tcu::CHANNEL_BASE + tcu::TDFR, 4, 100);
        soc.write_at(TCU_BASE, tcu::TESR, 4, 0x01);
        soc
    }

    #[test]
    fn tcu_registers_use_the_channel_first_layout() {
        let mut soc = Soc::new();
        // A write to the globals must not land in a channel register.
        soc.write_at(TCU_BASE, tcu::TESR, 4, 0x01);
        assert_eq!(
            soc.read_at(TCU_BASE, tcu::CHANNEL_BASE + tcu::TCSR, 4),
            0,
            "TESR must not alias channel 0 TCSR"
        );
        assert_eq!(soc.read_at(TCU_BASE, tcu::TER, 4), 0x01);

        // Channel 5 TCSR is 0x40 + 5 * 0x10 + 0x0c.
        soc.write_at(TCU_BASE, 0x9c, 4, 0x19);
        assert_eq!(soc.read_at(TCU_BASE, 0x9c, 4), 0x19);
    }

    #[test]
    fn half_match_at_reload_survives_a_batched_period() {
        let mut s = timer_period_100();
        s.timers[0].tdhr = 100;
        assert_eq!(s.cycles_to_event(), 6400);
        s.advance(6400);
        assert_eq!(s.tcu_tfr, 0x10001);
    }

    #[test]
    fn tcu_count_rate_follows_the_prescaler() {
        let mut soc = timer_period_100();
        // 64 PCLK cycles == one timer tick at prescaler 64.
        soc.advance(64);
        assert_eq!(soc.timers[0].counter, 1);
        // 64 * 99 more ticks wrap the counter exactly once.
        soc.advance(64 * 99);
        assert_eq!(soc.timers[0].counter, 0);
        assert_eq!(soc.tcu_tfr & 0x01, 0x01, "wrap raises the full match flag");
    }

    /// TCU0 raises its INTC line, and the line only reaches the CPU once the
    /// mask register lets it through.
    #[test]
    fn tcu_reports_the_full_match_on_tcu0_only() {
        let mut soc = timer_period_100();
        soc.advance(64 * 100);
        assert_eq!(soc.irq & (1 << irq::TCU0), 1 << irq::TCU0);
        assert_eq!(soc.irq & (1 << irq::TCU1), 0);
        assert!(
            !soc.intc_pending(),
            "ICMR resets to all ones, so nothing is delivered yet"
        );

        soc.write_at(INTC_BASE, 0x0c, 4, 1 << irq::TCU0);
        assert!(soc.intc_pending(), "clearing the mask bit enables the line");
        assert_eq!(
            soc.read_at(INTC_BASE, 0x10, 4),
            1 << irq::TCU0,
            "ICPR reports the unmasked pending sources"
        );
    }

    /// `ICMR` is a mask, not an enable: a set bit hides its source, and it
    /// resets that way so a cold controller delivers nothing.
    #[test]
    fn intc_mask_bits_hide_their_source() {
        let mut soc = Soc::new();
        assert_eq!(soc.intc_mask, 0xffff_ffff);
        soc.set_irq(irq::LCD, true);
        assert!(!soc.intc_pending());

        soc.write_at(INTC_BASE, 0x0c, 4, 1 << irq::LCD);
        assert!(soc.intc_pending());

        soc.write_at(INTC_BASE, 0x08, 4, 1 << irq::LCD);
        assert!(!soc.intc_pending(), "masking again drops the line");
    }

    #[test]
    fn model_9388_keypad_uses_port_d_and_rearms_on_the_opposite_edge() {
        let mut soc = Soc::new_for(Board::Model9388);
        let idle = soc.read_at(GPIO_BASE, 0x90, 4);
        assert_eq!(idle & 0xff, 0xff);
        soc.write_at(INTC_BASE, 0x0c, 4, 1 << irq::GPIO3);
        soc.write_at(GPIO_BASE, 0xb0, 4, 0x7f);
        for (key, bit) in [
            (Key::Ok, 0),
            (Key::Down, 1),
            (Key::Right, 2),
            (Key::Left, 4),
            (Key::Cancel, 5),
            (Key::Up, 6),
        ] {
            let mask = 1u32 << bit;
            soc.write_at(GPIO_BASE, 0xa8, 4, 2 << (2 * bit));
            soc.set_key(key, true);
            assert_eq!(soc.read_at(GPIO_BASE, 0x90, 4), idle & !mask);
            assert_eq!(soc.read_at(GPIO_BASE, 0xb8, 4), mask);
            assert!(soc.intc_pending());
            soc.write_at(GPIO_BASE, 0xb8, 4, mask);
            soc.set_key(key, true);
            assert!(!soc.intc_pending());

            soc.write_at(GPIO_BASE, 0xa8, 4, 3 << (2 * bit));
            soc.set_key(key, false);
            assert_eq!(soc.read_at(GPIO_BASE, 0x90, 4), idle);
            assert_eq!(soc.read_at(GPIO_BASE, 0xb8, 4), mask);
            assert!(soc.intc_pending());
            soc.write_at(GPIO_BASE, 0xb8, 4, mask);
            assert!(!soc.intc_pending());
        }
    }

    #[test]
    fn model_9388_power_is_active_high_and_interrupts_only_on_press() {
        let mut soc = Soc::new_for(Board::Model9388);
        let idle = soc.read_at(GPIO_BASE, 0x60, 4);
        let power = 1 << 26;
        assert_eq!(idle & power, 0);
        soc.write_at(GPIO_BASE, 0x7c, 4, 3 << 20);
        soc.write_at(GPIO_BASE, 0x80, 4, power);
        soc.set_key(Key::Power, true);
        assert_eq!(soc.read_at(GPIO_BASE, 0x60, 4), idle | power);
        assert_eq!(soc.read_at(GPIO_BASE, 0x88, 4), power);
        assert_ne!(soc.irq & (1 << irq::GPIO2), 0);
        soc.write_at(GPIO_BASE, 0x88, 4, power);
        soc.set_key(Key::Power, false);
        assert_eq!(soc.read_at(GPIO_BASE, 0x60, 4), idle);
        assert_eq!(soc.read_at(GPIO_BASE, 0x88, 4), 0);
        assert_eq!(soc.irq & (1 << irq::GPIO2), 0);
    }

    #[test]
    fn model_9688_game_scan_starts_released_and_tracks_each_direction() {
        let mut soc = Soc::new_for(Board::Model9688);
        // Firmware scan order is right, left, down, up, cancel, confirm.
        let scan = |soc: &mut Soc| {
            let b = soc.read_at(GPIO_BASE, 0x100, 4);
            let c = soc.read_at(GPIO_BASE, 0x200, 4);
            [c >> 27, b >> 27, b >> 30, b >> 26, b >> 28, b >> 29].map(|pin| pin & 1 == 0)
        };
        assert_eq!(scan(&mut soc), [false; 6]);
        for (i, key) in [
            Key::Right,
            Key::Left,
            Key::Down,
            Key::Up,
            Key::Cancel,
            Key::Ok,
        ]
        .into_iter()
        .enumerate()
        {
            soc.set_key(key, true);
            assert_eq!(scan(&mut soc), std::array::from_fn(|j| i == j));
            soc.set_key(key, false);
            assert_eq!(scan(&mut soc), [false; 6]);
        }
    }

    #[test]
    fn model_9688_touch_latches_coordinates_and_pressure_until_pen_up() {
        let mut soc = Soc::new_for(Board::Model9688);
        let read = |soc: &mut Soc, offset| soc.read_at(SADC_BASE, offset, 4);
        let write = |soc: &mut Soc, offset, value| soc.write_at(SADC_BASE, offset, 4, value);
        // The kernel enables touch conversions and the Z1/Z2 pressure format.
        write(&mut soc, sadc::ENABLE, sadc::ENABLE_TCH);
        write(&mut soc, sadc::CONFIG, 0x0004_502c);
        write(&mut soc, sadc::SAME, 0x14);
        write(&mut soc, sadc::WAIT, 0x3e8);
        soc.touch_9688(Some((10, 10)));
        assert_eq!(read(&mut soc, sadc::STATE), sadc::STATE_PEND);
        write(&mut soc, sadc::STATE, sadc::STATE_PEND);
        assert_eq!(read(&mut soc, sadc::STATE), 0);
        // Same-point conversions use ADSAME (20 ticks -> 1 ms at 84 MHz).
        soc.advance(84_000);
        assert_eq!(read(&mut soc, sadc::STATE), sadc::STATE_DTCH);
        let xy = 3730 | 0x8000 | ((250 | 0x8000) << 16);
        let pressure = 0x0400 | 0x8000 | ((0x0c00 | 0x8000) << 16);
        // Pen-up keeps an unread sample and its DTCH flag in place.
        soc.touch_9688(None);
        assert_eq!(
            read(&mut soc, sadc::STATE),
            sadc::STATE_PENU | sadc::STATE_DTCH
        );
        assert_eq!(read(&mut soc, sadc::TOUCH), xy);
        assert_eq!(read(&mut soc, sadc::TOUCH), pressure);
        assert_eq!(read(&mut soc, sadc::TOUCH), 0);
    }

    #[test]
    fn model_9588_touch_pen_down_clears_and_samples_on_pen_up_marks_penu() {
        let mut soc = Soc::new();
        let read = |soc: &mut Soc, offset| soc.read_at(SADC_BASE, offset, 4);
        let write = |soc: &mut Soc, offset, value| soc.write_at(SADC_BASE, offset, 4, value);
        write(&mut soc, sadc::ENABLE, sadc::ENABLE_TCH);
        write(&mut soc, sadc::CONFIG, 0x0004_502c);
        write(&mut soc, sadc::SAME, 0x14);
        write(&mut soc, sadc::WAIT, 0x3e8);
        let (raw_x, raw_y) = sadc::sample_9588(150, 205);
        assert_eq!((raw_x, raw_y), (0x0629, 0x0577));
        soc.set_touch(raw_x, raw_y, true);
        assert_eq!(read(&mut soc, sadc::STATE), sadc::STATE_PEND);
        // Acknowledging PEND clears it: the guest must not see it again.
        write(&mut soc, sadc::STATE, sadc::STATE_PEND);
        assert_eq!(read(&mut soc, sadc::STATE), 0);
        soc.advance(84_000);
        assert_eq!(read(&mut soc, sadc::STATE), sadc::STATE_DTCH);
        let xy = 0x0629 | 0x8000 | ((0x0577 | 0x8000) << 16);
        assert_eq!(read(&mut soc, sadc::TOUCH), xy);
        assert_eq!(read(&mut soc, sadc::TOUCH), 0x8c00_8400);
        // PC27 follows the pen: low while down, high after release.
        let pen = 1 << 27;
        assert_eq!(soc.gpio_snapshot()[2].0 & pen, 0);
        soc.release_touch();
        assert_eq!(
            read(&mut soc, sadc::STATE) & sadc::STATE_PENU,
            sadc::STATE_PENU
        );
        assert_eq!(read(&mut soc, sadc::STATE) & sadc::STATE_PEND, 0);
        assert_eq!(soc.gpio_snapshot()[2].0 & pen, pen);
    }

    #[test]
    fn model_9588_keys_idle_released_and_round_trip_their_codes() {
        let soc = Soc::new();
        let ports = soc.gpio_snapshot();
        for key in [
            Key::Power,
            Key::Ok,
            Key::Cancel,
            Key::Left,
            Key::Down,
            Key::Right,
            Key::Up,
        ] {
            let (port, mask) = key.wiring();
            assert_eq!(
                ports[port].0 & mask,
                mask,
                "{key:?} must idle high so that a press pulls its pin down"
            );
            assert_eq!(
                Key::from_code(key.code()),
                Some(key),
                "{key:?} must round-trip through the code a shell hands back"
            );
        }
        assert_eq!(
            Key::from_code(7),
            None,
            "codes past the key table are not keys"
        );
    }

    /// A key press latches the port and lights the port's own INTC source, so
    /// the firmware wakes on `GPIO1` rather than on a shared keyboard line.
    #[test]
    fn a_key_press_latches_its_port_and_raises_gpio1() {
        let mut soc = Soc::new();
        assert!(!soc.gpio_pending());
        soc.write_at(GPIO_BASE, 0x100 + gpio::IMC, 4, 1 << 30);

        soc.set_key(Key::Ok, true);
        assert!(soc.gpio_pending(), "the press must latch port B");
        assert_eq!(soc.irq & (1 << irq::GPIO1), 1 << irq::GPIO1);
        assert_eq!(soc.irq & (1 << irq::GPIO0), 0, "port A stays quiet");

        // The pin itself stays readable while the key is held.
        assert_eq!(
            soc.read_at(GPIO_BASE, 0x100, 4) & (1 << 30),
            0,
            "B30 must read low while `确定` is down"
        );

        soc.set_key(Key::Ok, false);
        assert!(soc.gpio_pending(), "the release latches as well");
        soc.acknowledge_gpio();
        assert!(!soc.gpio_pending());
        assert_eq!(soc.irq & (1 << irq::GPIO1), 0);
        assert_eq!(
            soc.read_at(GPIO_BASE, 0x100, 4) & (1 << 30),
            1 << 30,
            "the release pulls the pin back up"
        );
    }

    /// Writing `DATS` drives the output latch and acknowledges the same pin,
    /// which is how this firmware clears a port interrupt.
    #[test]
    fn writing_dats_acknowledges_the_ported_pin() {
        let mut soc = Soc::new();
        soc.write_at(GPIO_BASE, 0x100 + gpio::IMC, 4, 1 << 30);
        soc.set_key(Key::Ok, true);
        assert!(soc.gpio_pending());

        // B27 is not the pressed pin, so acknowledging it leaves the latch.
        soc.write_at(GPIO_BASE, 0x114, 4, 1 << 27);
        assert!(soc.gpio_pending(), "an unrelated pin cannot ack the press");

        soc.write_at(GPIO_BASE, 0x114, 4, 1 << 30);
        assert!(!soc.gpio_pending());
        assert_eq!(
            soc.read_at(GPIO_BASE, 0x110, 4) & (1 << 30),
            1 << 30,
            "the write also drives the output latch"
        );
    }

    /// The port register file must answer at the JZ4740 offsets: `DAT` is
    /// 0x10, not 0x04, or firmware writes land on the wrong register.
    #[test]
    fn port_registers_answer_at_the_jz4740_offsets() {
        let mut soc = Soc::new();
        soc.write_at(GPIO_BASE, 0x100 + gpio::DATS, 4, 0x0000_0001);
        assert_eq!(soc.read_at(GPIO_BASE, 0x100 + gpio::DAT, 4), 1);
        soc.write_at(GPIO_BASE, 0x100 + gpio::DATC, 4, 0x0000_0001);
        assert_eq!(soc.read_at(GPIO_BASE, 0x100 + gpio::DAT, 4), 0);

        // A fresh port masks every pin, so the press alone must not reach the
        // INTC: the firmware clears the bit through `IMC` first.
        soc.set_key(Key::Ok, true);
        assert_eq!(
            soc.irq & (1 << irq::GPIO1),
            0,
            "a masked pin cannot raise the port line"
        );
        soc.write_at(GPIO_BASE, 0x100 + gpio::IMC, 4, 1 << 30);
        assert_eq!(soc.irq & (1 << irq::GPIO1), 1 << irq::GPIO1);
        soc.write_at(GPIO_BASE, 0x100 + gpio::IMS, 4, 1 << 30);
        assert_eq!(soc.irq & (1 << irq::GPIO1), 0, "IMS masks it again");
    }

    #[test]
    fn tcu_mask_and_flag_clear_drop_the_line() {
        let mut soc = timer_period_100();
        soc.advance(64 * 100);
        assert_eq!(soc.irq & (1 << irq::TCU0), 1 << irq::TCU0);

        soc.write_at(TCU_BASE, tcu::TMSR, 4, 0x01);
        assert_eq!(soc.irq & (1 << irq::TCU0), 0, "TMR masks the flag");

        soc.write_at(TCU_BASE, tcu::TMCR, 4, 0x01);
        assert_eq!(soc.irq & (1 << irq::TCU0), 1 << irq::TCU0);

        soc.write_at(TCU_BASE, tcu::TFCR, 4, 0x01);
        assert!(!soc.intc_pending(), "clearing the flag drops the line");
    }

    #[test]
    fn tcu_half_match_raises_the_upper_flag() {
        let mut soc = timer_period_100();
        soc.write_at(TCU_BASE, tcu::CHANNEL_BASE + tcu::TDHR, 4, 50);
        soc.advance(64 * 50);
        assert_eq!(soc.tcu_tfr, 0x0001_0000, "only the half flag is up");
        assert_eq!(soc.irq & (1 << irq::TCU0), 1 << irq::TCU0);
    }

    #[test]
    fn tcu_stopped_channel_does_not_count() {
        let mut soc = timer_period_100();
        soc.write_at(TCU_BASE, tcu::TSSR, 4, 0x01);
        soc.advance(64 * 100);
        assert_eq!(soc.timers[0].counter, 0);
        assert_eq!(soc.tcu_tfr, 0);
    }

    #[test]
    fn tcu_channel_zero_counter_alias_reads_through() {
        let mut soc = timer_period_100();
        soc.advance(64 * 7);
        assert_eq!(soc.read_at(TCU_BASE, tcu::TCNT0, 4), 7);
        assert_eq!(
            soc.read_at(TCU_BASE, tcu::CHANNEL_BASE + tcu::TCNT, 4),
            7,
            "alias and channel register must agree"
        );
    }

    #[test]
    fn t800_timer_counts_from_the_crystal_at_336mhz() {
        let mut soc = Soc::new_for(Board::ModelT800);
        // Channel 0 as the T800 kernel programs it: EXTAL / 4, period 130.
        soc.write_at(TCU_BASE, tcu::CHANNEL_BASE + tcu::TCSR, 4, 0x0c);
        soc.write_at(TCU_BASE, tcu::CHANNEL_BASE + tcu::TDFR, 4, 130);
        soc.write_at(TCU_BASE, tcu::CHANNEL_BASE + tcu::TDHR, 4, 130);
        soc.write_at(TCU_BASE, tcu::TESR, 4, 1);
        // 28 core cycles per EXTAL tick, prescaler /4: 112 cycles per count.
        soc.advance(112 * 129);
        assert_eq!(soc.timers[0].counter, 129);
        assert_eq!(soc.tcu_tfr & 1, 0);
        soc.advance(112);
        assert_eq!(soc.timers[0].counter, 0);
        assert_eq!(soc.tcu_tfr & 1, 1);
        assert_eq!(soc.irq & (1 << irq::TCU0), 1 << irq::TCU0);
    }

    #[test]
    fn t800_expander_key_pulls_the_state_low_and_raises_pc25() {
        let mut soc = Soc::new_for(Board::ModelT800);
        soc.write_at(GPIO_BASE, 0x300 + gpio::IMC, 4, 1 << 25);
        soc.set_expander_key(3, true);
        assert_eq!(soc.pca9555_state & (1 << 3), 0);
        assert_ne!(soc.gpio_flg[3] & (1 << 25), 0);
        assert_ne!(soc.irq & (1 << irq::GPIO3), 0);
        soc.write_at(GPIO_BASE, 0x300 + gpio::FLG, 4, 1 << 25);
        soc.set_expander_key(3, false);
        assert_eq!(soc.pca9555_state & (1 << 3), 1 << 3);
        assert_ne!(soc.gpio_flg[3] & (1 << 25), 0, "release latches too");
    }

    /// Shift one byte into the T900's 74HC595 and latch it as a column.
    fn t900_select_column(soc: &mut Soc, column: u8) {
        for bit in 0..8 {
            let serial = 1 << 31;
            if column >> bit & 1 != 0 {
                soc.write_at(GPIO_BASE, 0x200 + gpio::DATS, 4, serial);
            } else {
                soc.write_at(GPIO_BASE, 0x200 + gpio::DATC, 4, serial);
            }
            soc.write_at(GPIO_BASE, 0x300 + gpio::DATC, 4, 1 << 25);
            soc.write_at(GPIO_BASE, 0x300 + gpio::DATS, 4, 1 << 25);
        }
        soc.write_at(GPIO_BASE, 0x200 + gpio::DATC, 4, 1 << 30);
        soc.write_at(GPIO_BASE, 0x200 + gpio::DATS, 4, 1 << 30);
    }

    fn t900_matrix_bits(soc: &mut Soc, column: u8) -> (bool, bool) {
        t900_select_column(soc, column);
        let level = soc.read_at(GPIO_BASE, 0x200 + gpio::DAT, 4);
        (level & (1 << 23) != 0, level & (1 << 24) != 0)
    }

    #[test]
    fn t900_keys_are_scanned_through_the_shift_register_matrix() {
        let mut soc = Soc::new_for(Board::ModelT900);
        // Released: every column reads high on both sense lines.
        assert_eq!(t900_matrix_bits(&mut soc, 0), (true, true));
        assert_eq!(t900_matrix_bits(&mut soc, 6), (true, true));

        // Key 0 sits on column 0, PC23; key 7 on column 0, PC24.
        soc.set_t900_key(0, true);
        assert_eq!(t900_matrix_bits(&mut soc, 0), (false, true));
        assert_eq!(t900_matrix_bits(&mut soc, 1), (true, true));
        soc.set_t900_key(7, true);
        assert_eq!(t900_matrix_bits(&mut soc, 0), (false, false));

        // Key 13 is column 6, PC24.
        soc.set_t900_key(13, true);
        assert_eq!(t900_matrix_bits(&mut soc, 6), (true, false));
        assert_eq!(t900_matrix_bits(&mut soc, 0), (false, false));

        soc.set_t900_key(0, false);
        assert_eq!(t900_matrix_bits(&mut soc, 0), (true, false));
    }

    #[test]
    fn t900_key_press_latches_the_sense_line_irq() {
        let mut soc = Soc::new_for(Board::ModelT900);
        soc.write_at(GPIO_BASE, 0x200 + gpio::IMC, 4, 1 << 23);
        soc.set_t900_key(0, true);
        assert_ne!(soc.gpio_flg[2] & (1 << 23), 0);
        // T900 wires GPIO port 2 to INTC bit 14 (one bit per port, 16..11).
        assert_ne!(soc.irq & (1 << 14), 0);
    }

    #[test]
    fn t900_irq_sources_use_the_console_bit_numbers() {
        let mut soc = Soc::new_for(Board::ModelT900);
        soc.set_irq(irq::DMA, true);
        assert_ne!(soc.irq & (1 << 29), 0, "T900 DMA is INTC bit 29");
        assert_eq!(soc.irq & (1 << 20), 0);
        soc.set_irq(irq::SADC, true);
        assert_ne!(soc.irq & (1 << 18), 0, "T900 SADC is INTC bit 18");
        soc.set_irq(irq::GPIO3, true);
        assert_ne!(soc.irq & (1 << 13), 0, "port 3 is INTC bit 13");
    }

    #[test]
    fn model_9388_refills_external_codec_and_acknowledges_dma() {
        let mut soc = Soc::new_for(Board::Model9388);
        soc.write_at(CPM_BASE, 0, 4, 0x6032_7220);
        soc.write_at(AIC_BASE, 0x30, 4, 0x52);
        assert_eq!(soc.aic.sample_rate(), 8000);
        soc.write_at(AIC_BASE, 0, 4, 0x7717);
        soc.write_at(AIC_BASE, 4, 4, 0x4002);
        for (offset, value) in [
            (0xfc, 0x301),
            (0x2c, 24),
            (0x20, 0x4f8000),
            (0x24, crate::bbk9588::dmac::AIC_DR),
            (0x28, 1),
            (0x30, 0x802003),
        ] {
            soc.write_at(DMAC_BASE, offset, 4, value);
        }
        let job = soc.dma_jobs.pop_front().unwrap();
        assert_eq!((job.bytes, job.sample_bytes), (4, 2));
        soc.aic_dma_write(&[0, 64, 0, 64], 2);
        soc.finish_dma(job);
        assert_ne!(soc.irq & (1 << 21), 0);
        let status = soc.read_at(DMAC_BASE, 0x30, 4);
        assert_eq!(status, 0x80200a);
        soc.write_at(DMAC_BASE, 0x30, 4, status & !8);
        assert_eq!(soc.irq & (1 << 21), 0);
    }

    #[test]
    fn t800_audio_dma_is_paced_by_the_codec_rate() {
        let mut soc = Soc::new_for(Board::ModelT800);
        soc.aic_regs[0x04 / 4] = 1 << 11; // M2S: mono
        soc.aic_regs[0x84 / 4] = 0x0400; // 22050 Hz
        soc.write_at(DMAC_BASE, 0x300, 4, 1);
        let base = 3 * 0x20;
        soc.write_at(DMAC_BASE, base, 4, 0x8e_4000);
        soc.write_at(DMAC_BASE, base + 4, 4, crate::bbk9588::dmac::AIC_DR);
        soc.write_at(DMAC_BASE, base + 8, 4, 0x240);
        soc.write_at(DMAC_BASE, base + 12, 4, 0x18);
        soc.write_at(DMAC_BASE, base + 20, 4, 0x0080_2202); // 2-byte units, TIE
        soc.write_at(DMAC_BASE, base + 16, 4, 0x8000_0001);
        let job = soc.dma_jobs.pop_front().expect("audio transfer queued");
        assert_eq!(job.kind, crate::bbk9588::dmac::DmaKind::AudioTx);
        assert_eq!(job.bytes, 1152);
        soc.schedule_audio_dma(job);
        assert_eq!(soc.irq & (1 << 20), 0, "not finished immediately");
        soc.advance(4_000_000);
        assert_eq!(soc.irq & (1 << 20), 0);
        soc.advance(5_000_000);
        assert_ne!(soc.irq & (1 << 20), 0, "TIE raises DMA IRQ 20");
        assert_eq!(soc.dmac.read(0x304, 4) & (1 << 3), 1 << 3);
        assert_ne!(
            soc.dmac.read(base + 16, 4) & crate::bbk9588::dmac::dcs::TT,
            0,
            "channel reports terminal count"
        );
    }

    #[test]
    fn t900_audio_dma_raises_the_t900_dma_line() {
        let mut soc = Soc::new_for(Board::ModelT900);
        soc.aic_regs[0x04 / 4] = 1 << 11;
        soc.icdc_regs[4] = 0x55; // 22050 Hz DAC/ADC
        soc.write_at(DMAC_BASE, 0x300, 4, 1);
        let base = 3 * 0x20;
        soc.write_at(DMAC_BASE, base, 4, 0x92_3aa0);
        soc.write_at(DMAC_BASE, base + 4, 4, crate::bbk9588::dmac::AIC_DR);
        soc.write_at(DMAC_BASE, base + 8, 4, 0x240);
        soc.write_at(DMAC_BASE, base + 12, 4, 0x18);
        soc.write_at(DMAC_BASE, base + 20, 4, 0x0080_2202);
        soc.write_at(DMAC_BASE, base + 16, 4, 0x8000_0001);
        let job = soc.dma_jobs.pop_front().expect("audio transfer queued");
        assert_eq!(job.kind, crate::bbk9588::dmac::DmaKind::AudioTx);
        soc.schedule_audio_dma(job);
        soc.advance(10_000_000);
        assert_ne!(soc.irq & (1 << 29), 0, "T900 DMA IRQ is bit 29");
        assert_eq!(soc.irq & (1 << 20), 0);
    }

    #[test]
    fn t900_ram_dma_preserves_pending_touch_irq() {
        let mut soc = Soc::new_for(Board::ModelT900);
        soc.set_irq(irq::SADC, true);
        soc.write_at(DMAC_BASE, 0x300, 4, 1);
        soc.write_at(DMAC_BASE, 8, 4, 1);
        soc.write_at(DMAC_BASE, 12, 4, 8);
        soc.write_at(DMAC_BASE, 16, 4, 0x8000_0001);
        let job = soc.dma_jobs.pop_front().expect("copy queued");
        soc.finish_dma(job);
        assert_ne!(soc.irq & (1 << 18), 0);
    }

    #[test]
    fn polling_dma_channels_stay_out_of_dirqp() {
        let mut soc = Soc::new_for(Board::ModelT800);
        soc.write_at(DMAC_BASE, 0x300, 4, 1);
        let base = 4 * 0x20;
        soc.write_at(DMAC_BASE, base, 4, 0x88_5604);
        soc.write_at(DMAC_BASE, base + 4, 4, 0x92_baa0);
        soc.write_at(DMAC_BASE, base + 8, 4, 0x240);
        soc.write_at(DMAC_BASE, base + 12, 4, 8);
        soc.write_at(DMAC_BASE, base + 20, 4, 0x00c0_0400); // TIE clear
        soc.write_at(DMAC_BASE, base + 16, 4, 0x8000_0001);
        let job = soc.dma_jobs.pop_front().expect("copy queued");
        soc.finish_dma(job);
        assert_eq!(soc.dmac.read(0x304, 4) & (1 << 4), 0);
        assert_eq!(soc.irq & (1 << 20), 0);
    }
}
