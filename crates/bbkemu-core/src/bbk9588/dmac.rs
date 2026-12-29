//! JZ4740 DMA controller.
//!
//! The controller has six channels, each with a source address, a target
//! address, a unit count, a request number and a control/status word. The
//! 9588 firmware uses two kinds of transfer:
//!
//! * **auto** (`DRT == 8`): memory-to-memory copies, used by the panel driver
//!   to blit frames;
//! * **peripheral** (any other request): block moves between RAM and the SD
//!   controller's FIFO, driven by the card driver.
//!
//! The engine itself cannot touch RAM from inside the SoC, so a channel that
//! is ready records a [`DmaJob`]; the machine executes it against the bus and
//! calls [`Dmac::finish`] when the bytes are in place.

/// Register offsets.
pub mod reg {
    /// Channel stride.
    pub const CHANNEL_STRIDE: u32 = 0x20;
    pub const DSA: u32 = 0x00;
    pub const DTA: u32 = 0x04;
    pub const DTC: u32 = 0x08;
    pub const DRT: u32 = 0x0c;
    pub const DCS: u32 = 0x10;
    pub const DCM: u32 = 0x14;
    pub const DDA: u32 = 0x18;

    pub const DMACR: u32 = 0x300;
    pub const DIRQP: u32 = 0x304;
    pub const DDB: u32 = 0x308;
    pub const DDBS: u32 = 0x30c;
}

/// Number of channels.
pub const CHANNELS: usize = 6;

/// `DCS` bits.
pub mod dcs {
    pub const CTE: u32 = 0x0000_0001;
    pub const CT: u32 = 0x0000_0002;
    pub const HLT: u32 = 0x0000_0004;
    pub const TT: u32 = 0x0000_0008;
    pub const AR: u32 = 0x0000_0010;
    pub const INV: u32 = 0x0000_0040;
    pub const CDOA_MASK: u32 = 0x00ff_0000;
    pub const NDES: u32 = 0x8000_0000;
    pub const STATUS_MASK: u32 = INV | AR | TT | HLT | CT;
    pub const WRITE_MASK: u32 = NDES | CDOA_MASK | STATUS_MASK | CTE;
}

/// `DCM` bits.
pub mod dcm {
    pub const LINK: u32 = 0x0000_0001;
    pub const TIE: u32 = 0x0000_0002;
    pub const VIE: u32 = 0x0000_0004;
    pub const VM: u32 = 0x0000_0008;
    pub const V: u32 = 0x0000_0010;
    pub const TM: u32 = 0x0000_0080;
    pub const TSZ_MASK: u32 = 0x0000_0700;
    pub const TSZ_SHIFT: u32 = 8;
    pub const DP_SHIFT: u32 = 12;
    pub const SP_SHIFT: u32 = 14;
    pub const PORT_MASK: u32 = 0x3;
    pub const DAI: u32 = 0x0040_0000;
    pub const SAI: u32 = 0x0080_0000;
    pub const WRITE_MASK: u32 = 0x00ff_ffff;
}

/// `DMACR` bits.
pub mod dmacr {
    pub const DMAE: u32 = 0x0000_0001;
    pub const AR: u32 = 0x0000_0004;
    pub const HLT: u32 = 0x0000_0008;
    pub const WRITE_MASK: u32 = DMAE | 0x0000_0300;
}

/// `DRT` value that selects a memory-to-memory transfer.
pub const REQUEST_AUTO: u32 = 8;

/// DMA request numbers wired to the AIC FIFOs.
pub const REQUEST_AIC_TX: u32 = 24;
pub const REQUEST_AIC_RX: u32 = 25;
/// AIC data register (I2S TX/RX FIFO); a channel aimed at it is an audio
/// stream rather than a card or memory-to-memory move.
pub const AIC_DR: u32 = 0x1002_0034;

/// What the machine has to move for a channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaKind {
    /// Plain memory-to-memory copy inside SDRAM.
    Ram,
    /// Card to memory: the source is the untouched FIFO, the target is RAM.
    MscRead,
    /// Memory to card: the data is dropped, only the handshake matters.
    MscWrite,
    /// Memory to the AIC playback FIFO; completion is paced by the sample
    /// rate instead of happening immediately.
    AudioTx,
    /// AIC capture FIFO to memory; also paced by the sample rate.
    AudioRx,
}

/// One transfer the machine must carry out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DmaJob {
    pub channel: usize,
    pub kind: DmaKind,
    pub source: u32,
    pub target: u32,
    pub bytes: u32,
    /// Bytes per sample written to the AIC FIFO.
    pub sample_bytes: u32,
    /// DCMD.SAI: the source address advances between units. When clear the
    /// transfer repeats the same unit (a fill).
    pub source_inc: bool,
    /// Transfer unit size in bytes (DCMD.TSZ).
    pub unit: u32,
}

/// One channel's register state.
#[derive(Clone, Copy, Default)]
struct Channel {
    dsa: u32,
    dta: u32,
    dtc: u32,
    drt: u32,
    dcs: u32,
    dcm: u32,
    dda: u32,
    /// A job for this channel is queued or running.
    busy: bool,
}

impl Channel {
    fn reg(&self, offset: u32) -> u32 {
        match offset {
            reg::DSA => self.dsa,
            reg::DTA => self.dta,
            reg::DTC => self.dtc,
            reg::DRT => self.drt,
            reg::DCS => self.dcs,
            reg::DCM => self.dcm,
            reg::DDA => self.dda,
            _ => 0,
        }
    }

    fn set_reg(&mut self, offset: u32, value: u32) {
        match offset {
            reg::DSA => self.dsa = value,
            reg::DTA => self.dta = value,
            reg::DTC => self.dtc = value & 0x00ff_ffff,
            reg::DRT => self.drt = value & 0x1f,
            reg::DCS => self.dcs = value & dcs::WRITE_MASK,
            reg::DCM => self.dcm = value & dcm::WRITE_MASK,
            // Descriptor addresses are 16-byte aligned.
            reg::DDA => self.dda = value & !0xf,
            _ => {}
        }
    }
}

/// The DMA controller.
pub struct Dmac {
    channels: [Channel; CHANNELS],
    dmacr: u32,
    dirqp: u32,
    ddb: u32,
    /// Diagnostics for the headless probe.
    pub transfers: u32,
    pub last_kind: Option<DmaKind>,
}

impl Default for Dmac {
    fn default() -> Self {
        Self::new()
    }
}

impl Dmac {
    pub fn new() -> Self {
        Self {
            channels: [Channel::default(); CHANNELS],
            dmacr: 0,
            dirqp: 0,
            ddb: 0,
            transfers: 0,
            last_kind: None,
        }
    }

    /// Bytes moved per unit for a command word.
    fn unit_bytes(command: u32) -> u32 {
        match (command & dcm::TSZ_MASK) >> dcm::TSZ_SHIFT {
            0 => 4,
            1 => 1,
            2 => 2,
            3 => 16,
            4 => 32,
            _ => 0,
        }
    }

    fn enabled(&self, channel: usize) -> bool {
        self.dmacr & dmacr::DMAE != 0
            && self.channels[channel].dcs & dcs::CTE != 0
            && !self.channels[channel].busy
    }

    pub fn read(&self, offset: u32, size: u32) -> u32 {
        let aligned = offset & !3;
        let raw = if aligned >= reg::DMACR {
            match aligned {
                reg::DMACR => self.dmacr,
                reg::DIRQP => self.dirqp,
                reg::DDB => self.ddb,
                _ => 0,
            }
        } else {
            let channel = (aligned / reg::CHANNEL_STRIDE) as usize;
            match self.channels.get(channel) {
                Some(ch) if channel < CHANNELS => ch.reg(aligned % reg::CHANNEL_STRIDE),
                _ => 0,
            }
        };
        let lane = (offset & 3) * 8;
        (raw >> lane) & super::msc::lane_mask(size)
    }

    // The 9388 uses one control word for address increment, transfer size,
    // interrupt enable and status. Bit 1 enables interrupts, not count-end.
    fn legacy_offset(offset: u32) -> u32 {
        match offset {
            0xfc..=0xff => reg::DMACR + (offset & 3),
            _ => offset,
        }
    }

    pub fn read_9388(&self, offset: u32, size: u32) -> u32 {
        if offset < CHANNELS as u32 * reg::CHANNEL_STRIDE && offset & 0x1c == reg::DCS {
            let channel = &self.channels[(offset / reg::CHANNEL_STRIDE) as usize];
            let value = channel.dcm | channel.dcs;
            return (value >> ((offset & 3) * 8)) & super::msc::lane_mask(size);
        }
        self.read(Self::legacy_offset(offset), size)
    }

    pub fn write_9388(&mut self, offset: u32, size: u32, value: u32) -> bool {
        if offset < CHANNELS as u32 * reg::CHANNEL_STRIDE && offset & 0x1c == reg::DCS {
            let shift = (offset & 3) * 8;
            let mask = super::msc::lane_mask(size) << shift;
            let channel = &mut self.channels[(offset / reg::CHANNEL_STRIDE) as usize];
            let merged = ((channel.dcm | channel.dcs) & !mask) | ((value << shift) & mask);
            channel.dcm = merged & (dcm::TIE | 0x00ff_ff00);
            channel.dcs = merged & (dcs::CTE | dcs::TT | dcs::AR | dcs::HLT);
            return true;
        }
        self.write(Self::legacy_offset(offset), size, value)
    }

    /// Apply a register write. Returns true when the write may have made a
    /// channel ready to run.
    pub fn write(&mut self, offset: u32, size: u32, value: u32) -> bool {
        let aligned = offset & !3;
        let lane = (offset & 3) * 8;
        let mask = super::msc::lane_mask(size) << lane;
        let merged = (self.read_raw(aligned) & !mask) | ((value << lane) & mask);
        if aligned == reg::DMACR {
            self.dmacr = merged & dmacr::WRITE_MASK;
            return self.dmacr & dmacr::DMAE != 0;
        }
        if aligned == reg::DDB {
            self.ddb = merged & ((1 << CHANNELS) - 1);
            return self.ddb != 0;
        }
        if aligned == reg::DDBS {
            self.ddb |= merged & ((1 << CHANNELS) - 1);
            return self.ddb != 0;
        }
        if aligned == reg::DIRQP {
            // Interrupt flags are write-one-to-clear.
            self.dirqp &= !(merged & ((1 << CHANNELS) - 1));
            return false;
        }
        let channel = (aligned / reg::CHANNEL_STRIDE) as usize;
        let channel_reg = aligned % reg::CHANNEL_STRIDE;
        if channel >= CHANNELS || channel_reg > reg::DDA || !channel_reg.is_multiple_of(4) {
            return false;
        }
        self.channels[channel].set_reg(channel_reg, merged);
        true
    }

    fn read_raw(&self, aligned: u32) -> u32 {
        if aligned >= reg::DMACR {
            return match aligned {
                reg::DMACR => self.dmacr,
                reg::DIRQP => self.dirqp,
                reg::DDB => self.ddb,
                _ => 0,
            };
        }
        let channel = (aligned / reg::CHANNEL_STRIDE) as usize;
        match self.channels.get(channel) {
            Some(ch) if channel < CHANNELS => ch.reg(aligned % reg::CHANNEL_STRIDE),
            _ => 0,
        }
    }

    /// Bytes per peripheral sample selected by a `DCM` port-size field.
    fn port_bytes(command: u32, shift: u32) -> u32 {
        match (command >> shift) & dcm::PORT_MASK {
            0 => 4,
            1 => 1,
            2 => 2,
            _ => 0,
        }
    }

    /// Ask one channel for work. A channel only reports a job once per
    /// transfer: it stays busy until the machine calls [`Dmac::finish`] or
    /// [`Dmac::finish_partial`].
    pub fn poll(
        &mut self,
        channel: usize,
        msc: &mut super::msc::Msc,
        aic: &super::aic::Aic,
        pointread: bool,
    ) -> Option<DmaJob> {
        if channel >= CHANNELS || !self.enabled(channel) {
            return None;
        }
        let state = self.channels[channel];
        if state.dtc == 0 {
            return None;
        }
        let unit = Self::unit_bytes(state.dcm);
        if unit == 0 {
            self.complete(channel, false);
            return None;
        }
        let bytes = state.dtc * unit;
        let source = state.dsa & 0x1fff_ffff;
        let target = state.dta & 0x1fff_ffff;
        let source_inc = state.dcm & dcm::SAI != 0;
        let mut job = DmaJob {
            channel,
            kind: DmaKind::Ram,
            source: state.dsa,
            target: state.dta,
            bytes,
            sample_bytes: 0,
            source_inc,
            unit,
        };
        if pointread && target == AIC_DR {
            job.kind = DmaKind::AudioTx;
        } else if pointread && source == AIC_DR {
            job.kind = DmaKind::AudioRx;
        } else if !pointread && state.drt == REQUEST_AIC_TX {
            if !aic.tx_dma_requested() {
                return None;
            }
            let sample_bytes = Self::port_bytes(state.dcm, dcm::DP_SHIFT);
            if sample_bytes == 0 || !unit.is_multiple_of(sample_bytes) {
                self.complete(channel, false);
                return None;
            }
            let samples_per_unit = (unit / sample_bytes) as usize;
            let max_units = (aic.tx_free_slots() / samples_per_unit) as u32;
            let units = state.dtc.min(max_units);
            if units == 0 {
                return None;
            }
            job.kind = DmaKind::AudioTx;
            job.bytes = units * unit;
            job.sample_bytes = sample_bytes;
        } else if !pointread && state.drt == REQUEST_AIC_RX {
            // Recording is not modelled on the dictionary boards.
            return None;
        } else if state.drt != REQUEST_AUTO {
            let transfer = msc.begin_dma(channel, state.dtc)?;
            job.kind = if transfer.read {
                DmaKind::MscRead
            } else {
                DmaKind::MscWrite
            };
            job.bytes = transfer.bytes;
        }
        self.channels[channel].busy = true;
        self.transfers = self.transfers.wrapping_add(1);
        self.last_kind = Some(job.kind);
        Some(job)
    }

    /// Account for an AIC FIFO block: advance the source address and unit
    /// count, and raise the terminal count only when the whole block moved.
    pub fn finish_partial(&mut self, channel: usize, units: u32) {
        if channel >= CHANNELS {
            return;
        }
        let state = &mut self.channels[channel];
        state.dtc = state.dtc.saturating_sub(units);
        if state.dcm & dcm::SAI != 0 {
            let unit = Self::unit_bytes(state.dcm);
            state.dsa = state.dsa.wrapping_add(units * unit);
        }
        state.busy = false;
        if state.dtc == 0 {
            state.dcs &= !dcs::CTE;
            state.dcs |= dcs::TT;
        }
    }

    /// Mark the channel's transfer finished and raise its terminal flag.
    pub fn finish(&mut self, channel: usize) {
        if channel < CHANNELS {
            self.channels[channel].busy = false;
        }
        self.complete(channel, true);
    }

    fn complete(&mut self, channel: usize, terminal: bool) {
        if channel >= CHANNELS {
            return;
        }
        let state = &mut self.channels[channel];
        state.busy = false;
        state.dtc = 0;
        if terminal {
            state.dcs &= !dcs::CTE;
            state.dcs |= dcs::TT;
        }
    }

    /// Recompute `DIRQP` from the channel status words. Only channels that
    /// requested an interrupt (TIE/VIE) or stopped abnormally report pending;
    /// a polling channel that finished leaves its DIRQP bit clear, so the
    /// interrupt dispatcher only ever sees channels with a registered handler.
    fn sync(&mut self) {
        let mut pending = 0;
        for (index, channel) in self.channels.iter().enumerate() {
            let status = channel.dcs;
            let command = channel.dcm;
            if status & (dcs::AR | dcs::HLT) != 0
                || (status & dcs::INV != 0 && command & dcm::VIE != 0)
                || (status & (dcs::TT | dcs::CT) != 0 && command & dcm::TIE != 0)
            {
                pending |= 1 << index;
            }
        }
        self.dirqp = pending;
    }

    /// Whether the controller should assert its interrupt line.
    pub fn irq_level(&mut self) -> bool {
        self.sync();
        self.dirqp != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bbk9588::aic::Aic;
    use crate::bbk9588::msc::{cmd, reg as mreg, Msc};

    fn enable(dmac: &mut Dmac) {
        dmac.write(reg::DMACR, 4, dmacr::DMAE);
    }

    #[test]
    fn auto_transfer_reports_one_ram_job_then_finishes() {
        let mut dmac = Dmac::new();
        let mut msc = Msc::new();
        let aic = Aic::new();
        enable(&mut dmac);
        // Channel 2: RAM to RAM, 4-byte units, count 16.
        dmac.write(reg::CHANNEL_STRIDE * 2 + reg::DSA, 4, 0x1000);
        dmac.write(reg::CHANNEL_STRIDE * 2 + reg::DTA, 4, 0x2000);
        dmac.write(reg::CHANNEL_STRIDE * 2 + reg::DTC, 4, 16);
        dmac.write(reg::CHANNEL_STRIDE * 2 + reg::DRT, 4, REQUEST_AUTO);
        dmac.write(reg::CHANNEL_STRIDE * 2 + reg::DCS, 4, dcs::CTE);

        let job = dmac
            .poll(2, &mut msc, &aic, false)
            .expect("channel 2 has work");
        assert_eq!(job.kind, DmaKind::Ram);
        assert_eq!(job.bytes, 64);
        assert!(
            dmac.poll(2, &mut msc, &aic, false).is_none(),
            "a busy channel must not queue a second job"
        );

        dmac.finish(2);
        assert_eq!(dmac.read(reg::CHANNEL_STRIDE * 2 + reg::DTC, 4), 0);
        let status = dmac.read(reg::CHANNEL_STRIDE * 2 + reg::DCS, 4);
        assert_eq!(status & dcs::TT, dcs::TT, "terminal count flag");
        assert_eq!(status & dcs::CTE, 0, "channel stops after one transfer");
    }

    #[test]
    fn card_read_is_routed_to_the_msc_on_channel_zero() {
        let mut dmac = Dmac::new();
        let mut msc = Msc::new();
        let aic = Aic::new();
        enable(&mut dmac);
        msc.write(mreg::CMD, 4, cmd::READ_SINGLE_BLOCK);
        msc.write(mreg::ARG, 4, 0);
        msc.write(mreg::STRPCL, 4, mreg::STRPCL_START);

        // The driver's card-read channel: FIFO source, RAM target.
        dmac.write(reg::DSA, 4, 0x1002_1038);
        dmac.write(reg::DTA, 4, 0x20_0000);
        dmac.write(reg::DTC, 4, 128);
        dmac.write(reg::DRT, 4, 0x1b);
        dmac.write(reg::DCM, 4, dcm::DAI);
        dmac.write(reg::DCS, 4, dcs::NDES | dcs::CTE);

        let job = dmac
            .poll(0, &mut msc, &aic, false)
            .expect("card read on channel 0");
        assert_eq!(job.kind, DmaKind::MscRead);
        assert_eq!(job.bytes, 512);
        assert_eq!(job.target, 0x20_0000);
    }

    #[test]
    fn card_write_is_dropped_on_channel_one() {
        let mut dmac = Dmac::new();
        let mut msc = Msc::new();
        let aic = Aic::new();
        enable(&mut dmac);
        msc.write(mreg::CMD, 4, cmd::WRITE_BLOCK);
        msc.write(mreg::STRPCL, 4, mreg::STRPCL_START);

        dmac.write(reg::CHANNEL_STRIDE + reg::DSA, 4, 0x30_0000);
        dmac.write(reg::CHANNEL_STRIDE + reg::DTA, 4, 0x1002_1038);
        dmac.write(reg::CHANNEL_STRIDE + reg::DTC, 4, 128);
        dmac.write(reg::CHANNEL_STRIDE + reg::DRT, 4, 0x1c);
        dmac.write(reg::CHANNEL_STRIDE + reg::DCS, 4, dcs::NDES | dcs::CTE);

        let job = dmac
            .poll(1, &mut msc, &aic, false)
            .expect("card write on channel 1");
        assert_eq!(job.kind, DmaKind::MscWrite);
    }

    #[test]
    fn disabled_controller_never_reports_work() {
        let mut dmac = Dmac::new();
        let mut msc = Msc::new();
        let aic = Aic::new();
        dmac.write(reg::DSA, 4, 0);
        dmac.write(reg::DTC, 4, 4);
        dmac.write(reg::DRT, 4, REQUEST_AUTO);
        dmac.write(reg::DCS, 4, dcs::CTE);
        assert!(
            dmac.poll(0, &mut msc, &aic, false).is_none(),
            "DMAE is clear"
        );
    }

    #[test]
    fn audio_target_is_detected_before_the_card_path() {
        let mut dmac = Dmac::new();
        let mut msc = Msc::new();
        let mut aic = Aic::new();
        enable(&mut dmac);
        let base = 3 * reg::CHANNEL_STRIDE;
        dmac.write(base + reg::DSA, 4, 0x92_3aa0);
        dmac.write(base + reg::DTA, 4, AIC_DR);
        dmac.write(base + reg::DTC, 4, 0x240);
        dmac.write(base + reg::DRT, 4, 0x18);
        dmac.write(base + reg::DCM, 4, 0x0080_2200);
        dmac.write(base + reg::DCS, 4, dcs::NDES | dcs::CTE);

        // Point-reading board: the whole block is one job.
        let job = dmac.poll(3, &mut msc, &aic, true).expect("audio transfer");
        assert_eq!(job.kind, DmaKind::AudioTx);
        assert_eq!(job.bytes, 0x480);

        // NAND board: the same channel refills the AIC FIFO a slice at a time.
        aic.write(0x04, 4, 1 << 14);
        dmac.finish(3);
        dmac.write(base + reg::DTC, 4, 0x240);
        dmac.write(base + reg::DCS, 4, dcs::NDES | dcs::CTE);
        let job = dmac.poll(3, &mut msc, &aic, false).expect("fifo transfer");
        assert_eq!(job.kind, DmaKind::AudioTx);
        assert_eq!(job.bytes / job.unit, 32);
        assert_eq!(job.bytes, 64);
    }

    #[test]
    fn polling_channels_do_not_raise_the_dma_irq() {
        let mut dmac = Dmac::new();
        let mut msc = Msc::new();
        let aic = Aic::new();
        enable(&mut dmac);
        dmac.write(reg::DSA, 4, 0x1000);
        dmac.write(reg::DTA, 4, 0x2000);
        dmac.write(reg::DTC, 4, 4);
        dmac.write(reg::DRT, 4, REQUEST_AUTO);
        dmac.write(reg::DCS, 4, dcs::CTE);
        let _ = dmac.poll(0, &mut msc, &aic, false).expect("job queued");
        dmac.finish(0);
        assert!(!dmac.irq_level(), "TIE is clear");
        assert_eq!(dmac.read(reg::DIRQP, 4) & 1, 0);
    }

    #[test]
    fn terminal_count_raises_the_channel_interrupt() {
        let mut dmac = Dmac::new();
        let mut msc = Msc::new();
        let aic = Aic::new();
        enable(&mut dmac);
        dmac.write(reg::DSA, 4, 0);
        dmac.write(reg::DTA, 4, 0x100);
        dmac.write(reg::DTC, 4, 4);
        dmac.write(reg::DRT, 4, REQUEST_AUTO);
        dmac.write(reg::DCM, 4, dcm::TIE);
        dmac.write(reg::DCS, 4, dcs::CTE);

        assert!(!dmac.irq_level(), "no flag before the transfer completes");
        let _ = dmac.poll(0, &mut msc, &aic, false).expect("job queued");
        dmac.finish(0);
        assert!(dmac.irq_level(), "TIE reports the terminal count");
        assert_eq!(dmac.read(reg::DIRQP, 4) & 1, 1);
    }
}
