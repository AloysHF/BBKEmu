//! JZ4740 LCD controller.
//!
//! The C200 drives the panel through a descriptor ring: `DA0` points at a
//! 16-byte descriptor (`next`, `source`, `fid`, `cmd`), the controller scans
//! the RGB565 frame out of `source`, and each completed frame raises the EOF
//! interrupt and reloads `DA0` from the descriptor's `next` field, which is
//! how the firmware double-buffers.
//!
//! Descriptor and frame addresses live in SDRAM, which this block cannot
//! reach, so a frame boundary parks a fetch request that the machine resolves
//! and hands back through [`Lcd::complete_descriptor`].

use crate::lcd::Geometry;

/// Register offsets.
pub mod reg {
    pub const CFG: u32 = 0x00;
    pub const VSYNC: u32 = 0x04;
    pub const HSYNC: u32 = 0x08;
    pub const VAT: u32 = 0x0c;
    pub const DAH: u32 = 0x10;
    pub const DAV: u32 = 0x14;
    pub const PS: u32 = 0x18;
    pub const CLS: u32 = 0x1c;
    pub const SPL: u32 = 0x20;
    pub const REV: u32 = 0x24;
    pub const CTRL: u32 = 0x30;
    pub const STATE: u32 = 0x34;
    pub const IID: u32 = 0x38;
    /// First channel descriptor block: next / source / fid / cmd.
    pub const DA0: u32 = 0x40;
    pub const SA0: u32 = 0x44;
    pub const FID0: u32 = 0x48;
    pub const CMD0: u32 = 0x4c;
    /// Second channel descriptor block.
    pub const DA1: u32 = 0x50;
    pub const SA1: u32 = 0x54;
    pub const FID1: u32 = 0x58;
    pub const CMD1: u32 = 0x5c;

    /// Control bits.
    pub const CTRL_EOFM: u32 = 0x0000_2000;
    pub const CTRL_SOFM: u32 = 0x0000_1000;
    pub const CTRL_OFUM: u32 = 0x0000_0800;
    pub const CTRL_IFUM0: u32 = 0x0000_0400;
    pub const CTRL_IFUM1: u32 = 0x0000_0200;
    pub const CTRL_LDDM: u32 = 0x0000_0100;
    pub const CTRL_QDM: u32 = 0x0000_0080;
    pub const CTRL_DIS: u32 = 0x0000_0010;
    pub const CTRL_ENA: u32 = 0x0000_0008;
    pub const CTRL_WRITE_MASK: u32 = 0x3fff_3fff;

    /// State bits; writing one back acknowledges it.
    pub const STATE_QD: u32 = 0x0000_0080;
    pub const STATE_EOF: u32 = 0x0000_0020;
    pub const STATE_SOF: u32 = 0x0000_0010;
    pub const STATE_OUF: u32 = 0x0000_0008;
    pub const STATE_IFU0: u32 = 0x0000_0004;
    pub const STATE_IFU1: u32 = 0x0000_0002;
    pub const STATE_LDD: u32 = 0x0000_0001;
    pub const STATE_MASK: u32 = 0x0000_00bf;

    /// Command bits in a descriptor.
    pub const CMD_SOFINT: u32 = 0x8000_0000;
    pub const CMD_EOFINT: u32 = 0x4000_0000;
    pub const CMD_PAL: u32 = 0x1000_0000;
    pub const CMD_LEN_MASK: u32 = 0x00ff_ffff;

    /// Addresses in the descriptor block are 4-byte aligned; the descriptor
    /// itself is 16-byte aligned.
    pub const DA_ALIGN_MASK: u32 = 0x0000_000f;
}

/// Descriptor field offsets inside the 16-byte block.
pub mod desc {
    pub const NEXT: u32 = 0x00;
    pub const SOURCE: u32 = 0x04;
    pub const FID: u32 = 0x08;
    pub const CMD: u32 = 0x0c;
    pub const BYTES: u32 = 16;
}

/// Panel geometry: a 240x320 RGB565 portrait display.
pub const WIDTH: u32 = 240;
pub const HEIGHT: u32 = 320;
pub const STRIDE: u32 = WIDTH * 2;
pub const FRAME_BYTES: u32 = STRIDE * HEIGHT;

/// Looks like the C200 wants a frame roughly every 60 Hz of emulated time.
pub const FRAME_CYCLES: u64 = 1_400_000;

/// Geometry of the panel as a model-neutral frame.
pub fn geometry() -> Geometry {
    Geometry::rgb565(WIDTH as usize, HEIGHT as usize)
}

const REG_COUNT: usize = 0x1000 / 4;

/// One pending descriptor read the machine has to perform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DescriptorFetch {
    pub channel: usize,
    /// Guest address of the descriptor block.
    pub address: u32,
}

/// A descriptor the machine has read back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub next: u32,
    pub source: u32,
    pub fid: u32,
    pub command: u32,
    /// Physical address of the frame the descriptor points at, when the
    /// machine could resolve it inside SDRAM.
    pub framebuffer: Option<u32>,
}

/// The LCD controller.
pub struct Lcd {
    regs: [u32; REG_COUNT],
    /// Current command words, one per channel.
    command: [u32; 2],
    /// Descriptor the frame source came from.
    pub descriptor: u32,
    pub descriptor_valid: bool,
    /// Physical address of the frame the frontend should scan out.
    pub framebuffer: u32,
    pub framebuffer_valid: bool,
    /// Completed frames, for diagnostics.
    pub frames: u64,
    /// Frame fetch waiting for the machine.
    pending: Option<DescriptorFetch>,
    countdown: u64,
    /// Cycles between completed frames (60 Hz at the board's CPU clock).
    frame_cycles: u64,
}

impl Default for Lcd {
    fn default() -> Self {
        Self::new()
    }
}

impl Lcd {
    pub fn new() -> Self {
        Self::with_frame_cycles(FRAME_CYCLES)
    }

    pub fn with_frame_cycles(frame_cycles: u64) -> Self {
        Self {
            regs: [0; REG_COUNT],
            command: [0; 2],
            descriptor: 0,
            descriptor_valid: false,
            framebuffer: 0,
            framebuffer_valid: false,
            frames: 0,
            pending: None,
            countdown: frame_cycles,
            frame_cycles,
        }
    }

    /// Install a boot-time descriptor and framebuffer so the panel shows the
    /// boot splash before the kernel programs the controller itself.
    pub fn seed(&mut self, descriptor: u32, framebuffer: u32) {
        self.set(reg::DA0, descriptor & !reg::DA_ALIGN_MASK);
        self.descriptor = descriptor;
        self.descriptor_valid = true;
        self.framebuffer = framebuffer;
        self.framebuffer_valid = true;
    }

    /// Pixel format code in the control register: 5 selects 32-bit RGB.
    pub fn bpp_code(&self) -> u32 {
        self.get(reg::CTRL) & 7
    }

    fn get(&self, offset: u32) -> u32 {
        self.regs.get(offset as usize / 4).copied().unwrap_or(0)
    }

    fn set(&mut self, offset: u32, value: u32) {
        if let Some(reg) = self.regs.get_mut(offset as usize / 4) {
            *reg = value;
        }
    }

    /// Base register of a channel's descriptor block.
    fn channel_base(channel: usize) -> u32 {
        if channel == 0 {
            reg::DA0
        } else {
            reg::DA1
        }
    }

    /// Whether the controller is scanning frames out.
    pub fn enabled(&self) -> bool {
        self.get(reg::CTRL) & reg::CTRL_ENA != 0
    }

    /// Interrupt line level.
    pub fn irq_level(&self) -> bool {
        let state = self.get(reg::STATE);
        let ctrl = self.get(reg::CTRL);
        (state & reg::STATE_EOF != 0 && ctrl & reg::CTRL_EOFM != 0)
            || (state & reg::STATE_SOF != 0 && ctrl & reg::CTRL_SOFM != 0)
            || (state & reg::STATE_OUF != 0 && ctrl & reg::CTRL_OFUM != 0)
            || (state & reg::STATE_IFU0 != 0 && ctrl & reg::CTRL_IFUM0 != 0)
            || (state & reg::STATE_IFU1 != 0 && ctrl & reg::CTRL_IFUM1 != 0)
            || (state & reg::STATE_LDD != 0 && ctrl & reg::CTRL_LDDM != 0)
            || (state & reg::STATE_QD != 0 && ctrl & reg::CTRL_QDM != 0)
    }

    pub fn read(&self, offset: u32, size: u32) -> u32 {
        let aligned = offset & !3;
        let lane = (offset & 3) * 8;
        (self.get(aligned) >> lane) & super::msc::lane_mask(size)
    }

    pub fn write(&mut self, offset: u32, size: u32, value: u32) {
        let aligned = offset & !3;
        let lane = (offset & 3) * 8;
        let mask = super::msc::lane_mask(size) << lane;
        let old = self.get(aligned);
        let merged = (old & !mask) | ((value << lane) & mask);
        match aligned {
            reg::STATE => {
                // Status bits are cleared by writing one.
                self.set(reg::STATE, old & !(merged & reg::STATE_MASK));
            }
            reg::CTRL => {
                let mut ctrl = merged & reg::CTRL_WRITE_MASK;
                let state = self.get(reg::STATE);
                if ctrl & reg::CTRL_DIS != 0 {
                    ctrl &= !reg::CTRL_ENA;
                    self.set(reg::STATE, state | reg::STATE_LDD);
                } else if old & reg::CTRL_ENA != 0 && ctrl & reg::CTRL_ENA == 0 {
                    self.set(reg::STATE, state | reg::STATE_QD);
                }
                self.set(reg::CTRL, ctrl);
                if ctrl & reg::CTRL_ENA != 0 {
                    let state = self.get(reg::STATE);
                    self.set(reg::STATE, state & !(reg::STATE_LDD | reg::STATE_QD));
                    self.countdown = self.frame_cycles;
                    self.queue_fetch(0);
                    if self.get(reg::DA1) != 0 {
                        self.queue_fetch(1);
                    }
                }
            }
            reg::DA0 | reg::DA1 => {
                self.set(aligned, merged & !reg::DA_ALIGN_MASK);
                let channel = if aligned == reg::DA1 { 1 } else { 0 };
                if self.enabled() {
                    self.queue_fetch(channel);
                }
            }
            // Descriptor payload registers are read-only: the controller
            // writes them when it loads a descriptor.
            reg::SA0 | reg::FID0 | reg::CMD0 | reg::SA1 | reg::FID1 | reg::CMD1 | reg::IID => {}
            reg::CFG => self.set(aligned, merged & 0x80ff_ffbf),
            reg::VSYNC => self.set(aligned, merged & 0x0000_07ff),
            reg::HSYNC | reg::VAT | reg::DAH | reg::DAV | reg::PS | reg::CLS | reg::SPL => {
                self.set(aligned, merged & 0x07ff_07ff)
            }
            reg::REV => self.set(aligned, merged & 0x07ff_0000),
            _ => self.set(aligned, merged),
        }
    }

    /// Ask the machine to read a descriptor block.
    fn queue_fetch(&mut self, channel: usize) {
        let base = Self::channel_base(channel);
        let address = self.get(base);
        if address == 0 {
            return;
        }
        self.pending = Some(DescriptorFetch { channel, address });
    }

    /// Whether a descriptor read is waiting for the machine.
    pub fn wants_fetch(&self) -> bool {
        self.pending.is_some()
    }

    /// Take the pending descriptor read, if any.
    pub fn take_fetch(&mut self) -> Option<DescriptorFetch> {
        self.pending.take()
    }

    /// Load a descriptor the machine has read back.
    pub fn complete_descriptor(&mut self, fetch: DescriptorFetch, descriptor: Option<Descriptor>) {
        let Some(descriptor) = descriptor else {
            // The ring is not in SDRAM: report a descriptor-fetch underrun and
            // stop retrying until the firmware reprograms the channel.
            let state = self.get(reg::STATE);
            self.set(
                reg::STATE,
                state
                    | if fetch.channel == 0 {
                        reg::STATE_IFU0
                    } else {
                        reg::STATE_IFU1
                    },
            );
            return;
        };
        let base = Self::channel_base(fetch.channel);
        let command = descriptor.command
            & (reg::CMD_SOFINT | reg::CMD_EOFINT | reg::CMD_PAL | reg::CMD_LEN_MASK);
        self.set(base + desc::NEXT, descriptor.next);
        self.set(base + desc::SOURCE, descriptor.source);
        self.set(base + desc::FID, descriptor.fid);
        self.set(base + desc::CMD, command);
        self.command[fetch.channel] = command;
        self.descriptor = fetch.address;
        self.descriptor_valid = true;

        if command & reg::CMD_SOFINT != 0 {
            let state = self.get(reg::STATE);
            self.set(reg::STATE, state | reg::STATE_SOF);
            self.set(reg::IID, descriptor.fid);
        }
        if let Some(framebuffer) = descriptor.framebuffer {
            self.framebuffer = framebuffer;
            self.framebuffer_valid = true;
        } else {
            let state = self.get(reg::STATE);
            self.set(
                reg::STATE,
                state
                    | if fetch.channel == 0 {
                        reg::STATE_IFU0
                    } else {
                        reg::STATE_IFU1
                    },
            );
            self.framebuffer_valid = false;
        }
    }

    /// Advance the scanout clock. Called once per emulated instruction.
    pub fn advance(&mut self, cycles: u64) {
        if !self.enabled() || self.pending.is_some() {
            return;
        }
        if self.countdown > cycles {
            self.countdown -= cycles;
            return;
        }
        self.countdown = self.frame_cycles;
        self.frames = self.frames.wrapping_add(1);
        self.finish_channel(0);
        if self.get(reg::DA1) != 0 || self.command[1] != 0 {
            self.finish_channel(1);
        }
    }

    /// Complete a channel's frame: raise EOF if the descriptor asked for it and
    /// reload the descriptor pointer from the ring.
    fn finish_channel(&mut self, channel: usize) {
        let command = self.command[channel];
        if command == 0 {
            return;
        }
        // The length field is consumed as the frame is scanned out.
        self.command[channel] = command & !reg::CMD_LEN_MASK;
        let base = Self::channel_base(channel);
        self.set(base + desc::CMD, self.command[channel]);
        if command & reg::CMD_EOFINT != 0 {
            let state = self.get(reg::STATE);
            self.set(reg::STATE, state | reg::STATE_EOF);
            self.set(reg::IID, self.get(base + desc::FID));
        }
        if self.get(base) != 0 {
            self.queue_fetch(channel);
        }
    }

    pub(super) fn cycles_to_frame(&self) -> u64 {
        if self.enabled() {
            self.countdown
        } else {
            u64::MAX
        }
    }

    /// Physical address of the current frame, when one is available.
    pub fn frame_address(&self) -> Option<u32> {
        if self.framebuffer_valid {
            Some(self.framebuffer)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enabled_lcd() -> Lcd {
        let mut lcd = Lcd::new();
        lcd.write(
            reg::CTRL,
            4,
            reg::CTRL_ENA | reg::CTRL_EOFM | reg::CTRL_SOFM,
        );
        lcd
    }

    #[test]
    fn enabling_the_controller_requests_channel_zero() {
        let mut lcd = enabled_lcd();
        assert!(
            lcd.take_fetch().is_none(),
            "DA0 is still zero, nothing to fetch"
        );

        lcd.write(reg::DA0, 4, 0x0047_7d10);
        let fetch = lcd.take_fetch().expect("descriptor read");
        assert_eq!(fetch.channel, 0);
        assert_eq!(fetch.address, 0x0047_7d10);
        assert!(lcd.take_fetch().is_none(), "one fetch at a time");
    }

    #[test]
    fn a_descriptor_loads_the_frame_source_and_raises_sof() {
        let mut lcd = enabled_lcd();
        lcd.write(reg::DA0, 4, 0x0047_7d10);
        let fetch = lcd.take_fetch().expect("descriptor read");
        lcd.complete_descriptor(
            fetch,
            Some(Descriptor {
                next: 0x0047_7d20,
                source: 0x0048_0000,
                fid: 7,
                command: reg::CMD_SOFINT | reg::CMD_EOFINT | 0x9600,
                framebuffer: Some(0x0048_0000),
            }),
        );
        assert_eq!(lcd.frame_address(), Some(0x0048_0000));
        assert_eq!(lcd.read(reg::STATE, 4) & reg::STATE_SOF, reg::STATE_SOF);
        assert_eq!(lcd.read(reg::IID, 4), 7);
        assert!(lcd.irq_level(), "SOFM is enabled");
    }

    #[test]
    fn a_frame_completes_the_descriptor_and_follows_the_ring() {
        let mut lcd = enabled_lcd();
        lcd.write(reg::DA0, 4, 0x0047_7d10);
        let fetch = lcd.take_fetch().expect("descriptor read");
        lcd.complete_descriptor(
            fetch,
            Some(Descriptor {
                next: 0x0047_7d20,
                source: 0x0048_0000,
                fid: 1,
                command: reg::CMD_EOFINT | 0x9600,
                framebuffer: Some(0x0048_0000),
            }),
        );
        assert!(!lcd.irq_level());

        lcd.advance(FRAME_CYCLES);
        assert_eq!(lcd.read(reg::STATE, 4) & reg::STATE_EOF, reg::STATE_EOF);
        assert!(lcd.irq_level(), "EOF interrupt after a frame");
        assert_eq!(lcd.frames, 1);

        // The ring advances to the descriptor's next block.
        let next = lcd.take_fetch().expect("next descriptor");
        assert_eq!(next.address, 0x0047_7d20);
        assert_eq!(lcd.read(reg::CMD0, 4) & reg::CMD_LEN_MASK, 0);
    }

    #[test]
    fn writing_the_state_acknowledges_the_interrupt() {
        let mut lcd = enabled_lcd();
        lcd.write(reg::STATE, 4, reg::STATE_EOF);
        assert!(!lcd.irq_level());
    }

    #[test]
    fn disabling_the_controller_reports_the_load_done_flag() {
        let mut lcd = enabled_lcd();
        lcd.write(reg::CTRL, 4, reg::CTRL_DIS | reg::CTRL_LDDM);
        assert!(!lcd.enabled());
        assert!(lcd.irq_level(), "LDDM reports the load-done flag");
    }

    #[test]
    fn a_missing_descriptor_reports_an_input_underrun() {
        let mut lcd = enabled_lcd();
        lcd.write(reg::DA0, 4, 0x0040_0000);
        let fetch = lcd.take_fetch().expect("descriptor read");
        lcd.complete_descriptor(fetch, None);
        assert_eq!(lcd.read(reg::STATE, 4) & reg::STATE_IFU0, reg::STATE_IFU0);
        assert_eq!(lcd.frame_address(), None);
    }
}
