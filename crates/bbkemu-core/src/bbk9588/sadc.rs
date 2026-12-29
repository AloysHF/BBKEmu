//! Ingenic JZ4740 SADC: battery channel, auxiliary input and touchscreen FIFO.
//!
//! The controller converts one selected channel at a time and latches status
//! bits in [`STATE`]. Touch sampling is a small state machine: a pen-down
//! latches `PEND`, then each queued conversion fills the two-word FIFO and
//! raises `DTCH`; the guest pops samples from [`TOUCH`] and acknowledges
//! `DTCH` through [`STATE`]. The pen-up transition latches `PENU` and leaves
//! any unread sample in the FIFO.
//!
//! Conversion delays use the `SAME` and `WAIT` counters with the manual's
//! 12 MHz / 128 clock, rounded up to whole milliseconds and then scaled to
//! the emulated 84 MHz peripheral clock.

use super::soc::tcu::PCLK_HZ;

/// Register offsets inside the SADC window.
pub const ENABLE: u32 = 0x00;
pub const CONFIG: u32 = 0x04;
pub const CONTROL: u32 = 0x08;
pub const STATE: u32 = 0x0c;
pub const SAME: u32 = 0x10;
pub const WAIT: u32 = 0x14;
pub const TOUCH: u32 = 0x18;
pub const BATTERY: u32 = 0x1c;
pub const SADCIN: u32 = 0x20;

/// Channel bits in [`ENABLE`].
pub const ENABLE_SADCIN: u32 = 0x01;
pub const ENABLE_PBAT: u32 = 0x02;
pub const ENABLE_TCH: u32 = 0x04;

/// Status bits in [`STATE`].
pub const STATE_SRDY: u32 = 0x01;
pub const STATE_DRDY: u32 = 0x02;
pub const STATE_DTCH: u32 = 0x04;
pub const STATE_PENU: u32 = 0x08;
pub const STATE_PEND: u32 = 0x10;
pub const STATE_MASK: u32 = 0x1f;

/// Touch coordinate format selected by [`CONFIG`] bits 13-14.
const CONFIG_XYZ_MASK: u32 = 0x0000_6000;
const CONFIG_XYZ_SHIFT: u32 = 13;
const CONFIG_XYZ_ZS: u32 = 1;
const CONFIG_XYZ_Z12: u32 = 2;

/// Default [`CONFIG`] value after reset.
pub const CONFIG_RESET: u32 = 0x0002_002c;

/// Battery sample the firmware treats as a healthy pack.
pub const BATTERY_RAW: u32 = 0x0e68;
/// Auxiliary input reads zero, matching the board's grounded SADCIN pin.
const SADCIN_RAW: u32 = 0x0000;

/// Packed touch word markers for pressure samples.
const TOUCH_TYPE0: u32 = 0x0000_8000;
const TOUCH_TYPE1: u32 = 0x8000_0000;
const TOUCH_ZS_RAW: u32 = 0x0800;
const TOUCH_Z1_RAW: u32 = 0x0400;
const TOUCH_Z2_RAW: u32 = 0x0c00;

/// Raw pen coordinates after reset, matching the panel's calibrated centre.
pub const TOUCH_X: u32 = 0x0e74;
pub const TOUCH_Y: u32 = 0x0dde;

/// Depth of the touch sample FIFO.
pub const FIFO_DEPTH: usize = 2;

/// Pen-down conversion burst before samples wait for movement.
const PEN_DOWN_CONVERSIONS: u32 = 5;

/// Emulated clocks per millisecond of the SADC conversion timer.
const CYCLES_PER_MS: u64 = PCLK_HZ as u64 / 1_000;

/// Map a 9688 panel coordinate to the raw codes its kernel expects.
pub(crate) fn sample_9688(x: usize, y: usize) -> (u32, u32) {
    (
        3884 - x.min(239) as u32 * 154 / 10,
        132 + y.min(319) as u32 * 118 / 10,
    )
}

/// Map a 9588 panel pixel to raw SADC codes.
///
/// The four corner samples come from the panel calibration: the raw axes run
/// opposite to the upright panel, so raw X falls from left to right and raw Y
/// falls from top to bottom.
pub fn sample_9588(x: usize, y: usize) -> (u32, u32) {
    const CORNERS: [(f64, f64, f64, f64); 4] = [
        (10.0, 10.0, 0x0e74 as f64, 0x0dde as f64),
        (230.0, 10.0, 0x0177 as f64, 0x0dde as f64),
        (230.0, 310.0, 0x0172 as f64, 0x00f0 as f64),
        (10.0, 310.0, 0x0e60 as f64, 0x00f0 as f64),
    ];
    let panel_x = x.min(239) as f64;
    let panel_y = y.min(319) as f64;
    let [(x0, y0, rx00, ry00), (x1, _, rx10, ry10), (_, y1, rx11, ry11), (_, _, rx01, ry01)] =
        CORNERS;
    let tx = (panel_x - x0) / (x1 - x0).max(1.0);
    let ty = (panel_y - y0) / (y1 - y0).max(1.0);
    let rx_top = rx00 + (rx10 - rx00) * tx;
    let rx_bottom = rx01 + (rx11 - rx01) * tx;
    let ry_top = ry00 + (ry10 - ry00) * tx;
    let ry_bottom = ry01 + (ry11 - ry01) * tx;
    let raw_x = (rx_top + (rx_bottom - rx_top) * ty).round();
    let raw_y = (ry_top + (ry_bottom - ry_top) * ty).round();
    (
        raw_x.clamp(0.0, 0x0fff as f64) as u32,
        raw_y.clamp(0.0, 0x0fff as f64) as u32,
    )
}

/// SADC controller state.
pub struct Sadc {
    touch_down: bool,
    touch_move_pending: bool,
    touch_raw_x: u16,
    touch_raw_y: u16,
    enable: u32,
    config: u32,
    control: u32,
    status: u32,
    pending_enable: u32,
    same_time: u16,
    wait_time: u16,
    touch_sample_is_move: bool,
    battery_data: u16,
    sadcin_data: u16,
    touch_fifo: [u32; FIFO_DEPTH],
    touch_fifo_head: usize,
    touch_fifo_count: usize,
    next_axis: u32,
    conversion_events_remaining: u32,
    /// Clocks until the conversion timer fires; zero when idle.
    timer: u64,
}

impl Default for Sadc {
    fn default() -> Self {
        Self::new()
    }
}

impl Sadc {
    pub fn new() -> Self {
        Self {
            touch_down: false,
            touch_move_pending: false,
            touch_raw_x: TOUCH_X as u16,
            touch_raw_y: TOUCH_Y as u16,
            enable: 0,
            config: CONFIG_RESET,
            control: 0,
            status: 0,
            pending_enable: 0,
            same_time: 0,
            wait_time: 0,
            touch_sample_is_move: false,
            battery_data: 0,
            sadcin_data: 0,
            touch_fifo: [0; FIFO_DEPTH],
            touch_fifo_head: 0,
            touch_fifo_count: 0,
            next_axis: 0,
            conversion_events_remaining: 0,
            timer: 0,
        }
    }

    /// True while the pen is reported down.
    pub fn touch_down(&self) -> bool {
        self.touch_down
    }

    /// True when an unmasked status bit is pending.
    pub fn irq_pending(&self) -> bool {
        self.status & !self.control & STATE_MASK != 0
    }

    /// Clocks until the next conversion completes, if one is scheduled.
    pub fn cycles_to_event(&self) -> Option<u64> {
        (self.timer != 0).then_some(self.timer)
    }

    /// Advance the conversion timer by `cycles` peripheral clocks.
    pub fn advance(&mut self, mut cycles: u64) {
        while self.timer != 0 && cycles >= self.timer {
            cycles -= self.timer;
            self.timer = 0;
            self.timer_fire();
        }
        if self.timer != 0 {
            self.timer -= cycles;
        }
    }

    fn schedule_timer(&mut self, delay_ms: u32) {
        self.timer = u64::from(delay_ms.max(1)) * CYCLES_PER_MS;
    }

    fn touch_delay_ms(&self, same_point: bool) -> u32 {
        let ticks = u64::from(if same_point {
            self.same_time
        } else {
            self.wait_time
        });
        // ADSAME/ADWAIT count 12 MHz / 128 ticks.
        let scaled = ticks * 128;
        scaled.div_ceil(12_000).max(1) as u32
    }

    fn timer_fire(&mut self) {
        let requested = self.pending_enable;
        self.pending_enable = 0;
        self.complete_cpu_samples(requested);
        if requested & ENABLE_TCH != 0 && self.touch_down {
            self.queue_touch_sample();
            if self.touch_sample_is_move {
                self.touch_move_pending = false;
            }
        }
        self.touch_sample_is_move = false;
    }

    fn complete_cpu_samples(&mut self, requested: u32) {
        if requested & ENABLE_SADCIN != 0 {
            self.sadcin_data = (SADCIN_RAW & 0x0fff) as u16;
            self.status |= STATE_SRDY;
            self.enable &= !ENABLE_SADCIN;
        }
        if requested & ENABLE_PBAT != 0 {
            self.battery_data = (BATTERY_RAW & 0x0fff) as u16;
            self.status |= STATE_DRDY;
            self.enable &= !ENABLE_PBAT;
        }
    }

    fn schedule_conversion(&mut self, requested: u32) {
        const CPU_CHANNELS: u32 = ENABLE_SADCIN | ENABLE_PBAT;
        let previous_pending = self.pending_enable;
        let new_cpu_channels = requested & CPU_CHANNELS & !previous_pending;
        self.pending_enable |= requested;
        if previous_pending != 0 && new_cpu_channels == 0 {
            return;
        }
        let delay_ms = if new_cpu_channels != 0 {
            1
        } else {
            self.touch_delay_ms(false)
        };
        self.schedule_timer(delay_ms);
    }

    fn touch_xyz_mode(&self) -> u32 {
        (self.config & CONFIG_XYZ_MASK) >> CONFIG_XYZ_SHIFT
    }

    fn pack_touch_pair(data0: u16, data1: u16, type0: bool, type1: bool) -> u32 {
        let mut value = (u32::from(data1 & 0x0fff) << 16) | u32::from(data0 & 0x0fff);
        if type0 {
            value |= TOUCH_TYPE0;
        }
        if type1 {
            value |= TOUCH_TYPE1;
        }
        value
    }

    fn touch_fifo_clear(&mut self) {
        self.touch_fifo = [0; FIFO_DEPTH];
        self.touch_fifo_head = 0;
        self.touch_fifo_count = 0;
    }

    fn touch_fifo_push(&mut self, sample: u32) {
        if self.touch_fifo_count == FIFO_DEPTH {
            self.touch_fifo_head = (self.touch_fifo_head + 1) % FIFO_DEPTH;
            self.touch_fifo_count -= 1;
        }
        let index = (self.touch_fifo_head + self.touch_fifo_count) % FIFO_DEPTH;
        self.touch_fifo[index] = sample;
        self.touch_fifo_count += 1;
    }

    fn touch_fifo_pop(&mut self) -> u32 {
        if self.touch_fifo_count == 0 {
            return 0;
        }
        let sample = self.touch_fifo[self.touch_fifo_head];
        self.touch_fifo[self.touch_fifo_head] = 0;
        self.touch_fifo_head = (self.touch_fifo_head + 1) % FIFO_DEPTH;
        self.touch_fifo_count -= 1;
        self.next_axis += 1;
        sample
    }

    fn queue_touch_sample(&mut self) {
        self.touch_fifo_clear();
        self.next_axis = 0;
        let (x, y) = (self.touch_raw_x, self.touch_raw_y);
        match self.touch_xyz_mode() {
            CONFIG_XYZ_ZS => {
                self.touch_fifo_push(Self::pack_touch_pair(x, y, false, false));
                self.touch_fifo_push(Self::pack_touch_pair(TOUCH_ZS_RAW as u16, 0, false, false));
            }
            CONFIG_XYZ_Z12 => {
                self.touch_fifo_push(Self::pack_touch_pair(x, y, true, true));
                self.touch_fifo_push(Self::pack_touch_pair(
                    TOUCH_Z1_RAW as u16,
                    TOUCH_Z2_RAW as u16,
                    true,
                    true,
                ));
            }
            _ => {
                self.touch_fifo_push(Self::pack_touch_pair(x, y, false, false));
            }
        }
        self.status |= STATE_DTCH;
    }

    fn queue_next_touch_sample(&mut self) -> bool {
        if !self.touch_down
            || self.enable & ENABLE_TCH == 0
            || self.status & STATE_DTCH != 0
            || self.touch_fifo_count != 0
            || self.pending_enable & ENABLE_TCH != 0
        {
            return false;
        }
        let conversion_pending = self.pending_enable != 0;
        if self.conversion_events_remaining > 0 {
            self.touch_sample_is_move = false;
            self.pending_enable |= ENABLE_TCH;
            if !conversion_pending {
                let delay = self.touch_delay_ms(true);
                self.schedule_timer(delay);
            }
            return true;
        }
        if self.touch_move_pending {
            self.touch_sample_is_move = true;
            self.pending_enable |= ENABLE_TCH;
            if !conversion_pending {
                let delay = self.touch_delay_ms(false);
                self.schedule_timer(delay);
            }
            return true;
        }
        false
    }

    /// Release the pen while keeping its last raw position latched.
    pub fn release(&mut self) {
        self.set_touch(self.touch_raw_x, self.touch_raw_y, false);
    }

    /// Report a pen position in raw SADC codes or a pen-up event.
    pub fn set_touch(&mut self, raw_x: u16, raw_y: u16, down: bool) {
        let was_down = self.touch_down;
        let position_changed = self.touch_raw_x != raw_x || self.touch_raw_y != raw_y;
        self.touch_raw_x = raw_x;
        self.touch_raw_y = raw_y;
        self.touch_down = down;
        if down {
            if !was_down {
                self.status = (self.status & !STATE_PENU) | STATE_PEND;
                self.touch_move_pending = false;
                self.conversion_events_remaining = PEN_DOWN_CONVERSIONS;
                self.queue_next_touch_sample();
            } else if position_changed {
                self.touch_move_pending = true;
                self.queue_next_touch_sample();
            }
        } else if was_down {
            self.touch_move_pending = false;
            self.pending_enable &= !ENABLE_TCH;
            self.touch_sample_is_move = false;
            self.conversion_events_remaining = 0;
            self.status = (self.status & !STATE_PEND) | STATE_PENU;
        }
    }

    pub fn read(&mut self, offset: u32) -> u32 {
        match offset {
            ENABLE => self.enable,
            CONFIG => self.config,
            CONTROL => self.control,
            STATE => self.status,
            SAME => u32::from(self.same_time),
            WAIT => u32::from(self.wait_time),
            TOUCH => {
                let sample = self.touch_fifo_pop();
                if self.touch_fifo_count == 0 {
                    self.queue_next_touch_sample();
                }
                sample
            }
            BATTERY => u32::from(self.battery_data) & 0x0fff,
            SADCIN => u32::from(self.sadcin_data) & 0x0fff,
            _ => 0,
        }
    }

    pub fn write(&mut self, offset: u32, value: u32) {
        match offset {
            ENABLE => {
                let requested = value & (ENABLE_SADCIN | ENABLE_PBAT | ENABLE_TCH);
                self.enable = requested;
                if requested != 0 {
                    self.schedule_conversion(requested);
                } else {
                    self.pending_enable = 0;
                    self.timer = 0;
                }
            }
            CONFIG => self.config = value,
            CONTROL => self.control = value & STATE_MASK,
            STATE => {
                let cleared_conversion = value & STATE_DTCH != 0;
                self.status &= !(value & STATE_MASK);
                if cleared_conversion {
                    if self.conversion_events_remaining > 0 {
                        self.conversion_events_remaining -= 1;
                    }
                    self.queue_next_touch_sample();
                }
            }
            SAME => self.same_time = value as u16,
            WAIT => self.wait_time = value as u16,
            TOUCH => self.touch_fifo_clear(),
            BATTERY => {
                self.battery_data = 0;
                self.status &= !STATE_DRDY;
            }
            SADCIN => {
                self.sadcin_data = 0;
                self.status &= !STATE_SRDY;
            }
            _ => {}
        }
    }
}
