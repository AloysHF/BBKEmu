//! The whole 9588 machine: boot ROM path, CPU, bus, SoC and NAND.
//!
//! [`Machine::new`] performs the boot ROM's first-stage decode from a raw
//! NAND dump, installs the loader at physical zero and wires up the JZ4740
//! peripherals. `step` advances exactly one CPU instruction, which keeps the
//! headless boot probe deterministic and makes it useful for comparing against
//! hardware traces.

use std::cell::RefCell;
use std::rc::Rc;

use super::boot::{self, BootError};
use super::bus::{self, Bus};
use super::cpu::Cpu;
use super::dmac::{self, DmaJob};
use super::hle::{self, HleState, Hook, PointReadFirmware, T800_HOOKS, T900_HOOKS};
use super::lcd;
use super::nand::{Nand, NAND_PAGE, NAND_PAGES_PER_BLOCK};
use super::soc::{self, Board, Key, Soc, SocHandle, SocWindow};
use crate::lcd::Frame;

/// Reset PC used by the 9588 boot ROM: the first instruction of the first-stage
/// loader lives at offset 4 (offset 0 is the loader header).
pub const RESET_PC: u32 = 0x8000_0004;
/// Size and CRC-32 of the supported T900 kernel build.
pub const T900_KERNEL: (usize, u32) = (6_757_888, 0xbc4d_acbf);

/// MMIO windows that route into the shared SoC state.
const SOC_WINDOWS: &[(u32, u32)] = &[
    (soc::CPM_BASE, 0x1000),
    (soc::INTC_BASE, 0x1000),
    (soc::TCU_BASE, 0x1000),
    (soc::RTC_BASE, 0x1000),
    (soc::GPIO_BASE, 0x1000),
    (soc::AIC_BASE, 0x1000),
    (soc::MSC_BASE, 0x1000),
    (soc::UART_BASE, 0x1000),
    (soc::PANEL_BASE, 0x1000),
    (soc::SADC_BASE, 0x1000),
    (soc::EMC_BASE, 0x1000),
    (soc::DMAC_BASE, 0x1000),
    (soc::LCD_BASE, 0x1000),
    (soc::I2C_BASE, 0x1000),
    (soc::IPU_BASE, 0x1000),
];

/// Entry point of the linked T800/T900 OS kernel (`sec0_kernel.bin`).
pub const POINTREAD_ENTRY: u32 = 0x8000_4000;
/// Size and CRC-32 of the supported T800 kernel build.
pub const T800_KERNEL: (usize, u32) = (6_446_592, 0x0438_3748);

/// A running 9588.
pub struct Machine {
    pub cpu: Cpu,
    pub bus: Bus,
    pub soc: SocHandle,
    /// Number of first-stage bytes installed at physical zero.
    pub loader_size: usize,
    /// CPU clocks since reset, including WAIT.
    pub steps: u64,
    /// Host traps installed for the point-reading boards.
    pub hooks: &'static [(u32, Hook)],
    /// Trap-layer state (disks, overlays, settings); `None` on the NAND boards.
    pub hle: Option<HleState>,
    /// PCM captured from the audio DMA stream (interleaved i16).
    audio_samples: Vec<i16>,
    /// Sample rate of `audio_samples`.
    audio_rate: u32,
    /// Channel count of `audio_samples`.
    audio_channels: u8,
}

impl Drop for Machine {
    fn drop(&mut self) {
        self.save_live_settings();
    }
}

impl Machine {
    /// Build a 9588 machine from a raw NAND image.
    pub fn new(image: Vec<u8>) -> Result<Self, BootError> {
        Self::new_for_board(image, Board::Model9588)
    }

    /// Build a 9388 machine from a raw NAND image.
    pub fn new_9388(image: Vec<u8>) -> Result<Self, BootError> {
        Self::new_for_board(image, Board::Model9388)
    }

    fn new_for_board(image: Vec<u8>, board: Board) -> Result<Self, BootError> {
        let loader = boot::first_stage(&image)?;
        let mut bus = Bus::new();
        bus.load_phys(0, &loader);

        // The boot ROM leaves the NAND geometry in a scratch area that the
        // first-stage loader reads before it locates U-Boot. Use the real
        // image geometry rather than the loader's ID-derived approximation.
        let block_bytes = (NAND_PAGES_PER_BLOCK * NAND_PAGE) as u32;
        bus.load_phys(0x12d4, &(NAND_PAGES_PER_BLOCK as u32).to_le_bytes());
        bus.load_phys(0x12d8, &block_bytes.to_le_bytes());
        bus.load_phys(0x12dc, &1u32.to_le_bytes());

        Ok(Self::with_bus(bus, board, image, RESET_PC, loader.len()))
    }

    /// A T800 point-reading board booting a linked kernel.
    pub fn new_t800(firmware: PointReadFirmware) -> Result<Self, String> {
        Self::new_pointread(Board::ModelT800, firmware)
    }

    /// A T900 point-reading board booting a linked kernel.
    pub fn new_t900(firmware: PointReadFirmware) -> Result<Self, String> {
        Self::new_pointread(Board::ModelT900, firmware)
    }

    fn new_pointread(board: Board, firmware: PointReadFirmware) -> Result<Self, String> {
        let (expected, model) = match board {
            Board::ModelT800 => (T800_KERNEL, "T800"),
            Board::ModelT900 => (T900_KERNEL, "T900"),
            _ => unreachable!("point-reading constructor on another board"),
        };
        if firmware.kernel.len() != expected.0 || hle::crc32(&firmware.kernel) != expected.1 {
            return Err(format!(
                "unsupported {model} firmware: expected the {model} OS kernel \
                 (sec0_kernel.bin, {} bytes)",
                expected.0
            ));
        }
        let mut bus = Bus::new();
        bus.load_phys(0x4000, &firmware.kernel);
        let mut machine = Self::with_bus(
            bus,
            board,
            Vec::new(),
            POINTREAD_ENTRY,
            firmware.kernel.len(),
        );
        machine.hooks = match board {
            Board::ModelT800 => T800_HOOKS,
            Board::ModelT900 => T900_HOOKS,
            _ => &[],
        };
        machine.hle = Some(HleState::new(firmware));
        machine.seed_pointread_boot();
        Ok(machine)
    }

    /// A point-reading machine without the firmware CRC check, for tests that
    /// exercise the trap layer and panel layout with synthetic images.
    #[cfg(test)]
    pub(crate) fn new_pointread_for_test(board: Board, firmware: PointReadFirmware) -> Self {
        let bus = Bus::new();
        let mut machine = Self::with_bus(bus, board, Vec::new(), POINTREAD_ENTRY, 0);
        machine.hooks = match board {
            Board::ModelT800 => T800_HOOKS,
            Board::ModelT900 => T900_HOOKS,
            _ => &[],
        };
        machine.hle = Some(HleState::new(firmware));
        machine
    }

    /// Reproduce the bootloader's last act before it jumps to the kernel:
    /// copy the splash bitmap embedded in the kernel into the framebuffer
    /// (rotated for the panel) and install the initial LCDC descriptor.
    fn seed_pointread_boot(&mut self) {
        let board = self.soc.borrow().board;
        match board {
            Board::ModelT800 => {
                const SPLASH_PA: usize = 0x0042_af50;
                const FB_PA: usize = 0x01f8_2000;
                const DESC_PA: u32 = 0x0062_9aa0;
                let total = 240 * 320;
                if SPLASH_PA + total * 2 > bus::RAM_SIZE {
                    return;
                }
                let mut source = vec![0u16; total];
                for (i, pixel) in source.iter_mut().enumerate() {
                    let at = SPLASH_PA + i * 2;
                    *pixel = u16::from_le_bytes([self.bus.ram[at], self.bus.ram[at + 1]]);
                }
                if (0..total).step_by(64).filter(|&i| source[i] != 0).count() < 100 {
                    return;
                }
                for (i, &pixel) in source.iter().enumerate() {
                    let at = FB_PA + (total - 1 - i) * 2;
                    self.bus.ram[at..at + 2].copy_from_slice(&pixel.to_le_bytes());
                }
                self.write_ram_u32(DESC_PA as usize, DESC_PA);
                self.write_ram_u32(DESC_PA as usize + 4, FB_PA as u32);
                self.soc.borrow_mut().lcd.seed(DESC_PA, FB_PA as u32);
            }
            Board::ModelT900 => {
                // The bootloader leaves DMA enabled for the first LCD copy.
                self.soc.borrow_mut().write_at(
                    soc::DMAC_BASE,
                    dmac::reg::DMACR,
                    4,
                    dmac::dmacr::DMAE,
                );
                const SPLASH_PA: usize = 0x0044_6e10;
                const FB_PA: usize = 0x01f8_0000;
                const DESC_PA: u32 = 0x0067_6a90;
                let width = 320usize;
                let height = 240usize;
                let total = width * height;
                if SPLASH_PA + total * 2 > bus::RAM_SIZE {
                    return;
                }
                let mut source = vec![0u16; total];
                for (i, pixel) in source.iter_mut().enumerate() {
                    let at = SPLASH_PA + i * 2;
                    *pixel = u16::from_le_bytes([self.bus.ram[at], self.bus.ram[at + 1]]);
                }
                if (0..total).step_by(64).filter(|&i| source[i] != 0).count() < 100 {
                    return;
                }
                // The panel scans a transposed 240x320 buffer.
                for y in 0..height {
                    let row = height - 1 - y;
                    for x in 0..width {
                        let pixel = source[y * width + x];
                        let at = FB_PA + (x * height + row) * 2;
                        self.bus.ram[at..at + 2].copy_from_slice(&pixel.to_le_bytes());
                    }
                }
                self.write_ram_u32(DESC_PA as usize, DESC_PA);
                self.write_ram_u32(DESC_PA as usize + 4, FB_PA as u32);
                self.soc.borrow_mut().lcd.seed(DESC_PA, FB_PA as u32);
            }
            _ => {}
        }
    }

    fn write_ram_u32(&mut self, phys: usize, value: u32) {
        if phys + 4 <= bus::RAM_SIZE {
            self.bus.ram[phys..phys + 4].copy_from_slice(&value.to_le_bytes());
        }
    }

    /// The recovery package supplies a linked kernel without the NAND boot stages.
    pub(crate) fn new_9688(kernel: &[u8], image: Vec<u8>) -> Result<Self, String> {
        if !(0x4000..=0x800000).contains(&kernel.len())
            || kernel[..8] != [0, 128, 31, 60, 0, 64, 255, 39]
            || kernel[16..20] != [128, 0, 9, 60]
        {
            return Err("Expected the JZ4740 version of kernel.bin for 9688".into());
        }
        let mut bus = Bus::new();
        bus.load_phys(0x4000, kernel);
        Ok(Self::with_bus(
            bus,
            Board::Model9688,
            image,
            0x80004000,
            kernel.len(),
        ))
    }

    fn with_bus(
        mut bus: Bus,
        board: Board,
        image: Vec<u8>,
        entry: u32,
        loader_size: usize,
    ) -> Self {
        let soc: SocHandle = Rc::new(RefCell::new(Soc::new_for(board)));
        for &(base, size) in SOC_WINDOWS {
            bus.map_device(base, size, Box::new(SocWindow::new(base, soc.clone())));
        }
        if !board.is_pointread() {
            let nand = Nand::from_owned(image).with_soc(soc.clone());
            if board == Board::Model9388 {
                nand.map_9388(&mut bus);
            } else {
                bus.map_device(soc::NAND_BASE, 0x2_0000, Box::new(nand));
            }
        }

        Self {
            cpu: Cpu::new(entry),
            bus,
            soc,
            loader_size,
            steps: 0,
            hooks: &[],
            hle: None,
            audio_samples: Vec::new(),
            audio_rate: 22050,
            audio_channels: 2,
        }
    }

    /// Run one instruction and advance the peripherals by one CPU cycle.
    pub fn step(&mut self) {
        self.bus.trace_pc = self.cpu.pc;
        if let Some(extra) = self.try_hook() {
            self.cpu.cp0.advance_by(extra as u32);
            self.cpu.cp0.tick();
            self.finish_cycles(1 + extra);
            return;
        }
        self.cpu.step(&mut self.bus);

        self.cpu.cp0.tick();
        self.finish_cycles(1);
    }

    fn finish_cycles(&mut self, elapsed: u64) {
        let job = {
            let mut soc = self.soc.borrow_mut();
            soc.advance(elapsed);
            soc.dma_jobs.pop_front()
        };
        // Make the samples visible before the CPU handles the completion IRQ.
        if let Some(state) = self.hle.as_mut().filter(|s| !s.capture.is_empty()) {
            let soc = self.soc.borrow();
            state.capture.retain(|&(job, rate, narrow)| {
                if soc.audio_dma[job.channel] != 0 {
                    return true;
                }
                let addr = (job.target & 0x1fff_ffff) as usize;
                if let Some(data) = self.bus.ram.get_mut(addr..addr + job.bytes as usize) {
                    data.fill(0);
                    if let Some(input) = state.mic.as_mut() {
                        input.capture_into(rate, narrow, data);
                    }
                }
                false
            });
        }
        if let Some(job) = job {
            self.run_dma(job);
        }
        if self.soc.borrow().lcd.wants_fetch() {
            self.serve_lcd_descriptor();
        }
        let ipu_request = self.soc.borrow_mut().take_ipu_request();
        if let Some(regs) = ipu_request {
            self.ipu_execute(&regs);
        }
        let wdt_off = self.soc.borrow_mut().take_wdt_power_off();
        let (board, powered_off) = {
            let soc = self.soc.borrow();
            (soc.board, soc.powered_off())
        };
        if wdt_off
            && board == Board::ModelT900
            && (0x8001_CB30..=0x8001_CBD0).contains(&self.bus.trace_pc)
        {
            // The T900 power-off routine enables the watchdog from its own
            // tight loop; that write is the firmware's way of switching off.
            log::debug!(target: "bbkemu::hle", "T900 firmware power-off (WDT)");
            self.soc.borrow_mut().watchdog_shutdown();
            self.cpu.halted = true;
        }
        if powered_off {
            self.cpu.halted = true;
        }

        // The INTC is wired to hardware interrupt 2 (Cause.IP2).
        if self.soc.borrow().intc_pending() {
            self.cpu.cp0.set_irq(10);
        } else {
            self.cpu.cp0.clear_irq(10);
        }

        self.steps += elapsed;
    }

    /// Carry out one queued DMA transfer against physical memory.
    ///
    /// The DMA engine lives inside the SoC and cannot reach SDRAM, so it
    /// records the transfer and the machine performs it here, right after the
    /// instruction that started it.
    fn run_dma(&mut self, job: DmaJob) {
        use dmac::DmaKind;
        let bytes = job.bytes as usize;
        match job.kind {
            DmaKind::Ram => {
                let unit = job.unit.max(1) as usize;
                if job.source_inc {
                    // Copy through a temporary buffer so overlapping or
                    // unaligned ranges behave like the real engine's units.
                    let mut scratch = vec![0u8; bytes];
                    for (index, byte) in scratch.iter_mut().enumerate() {
                        *byte = self.read_phys_byte(job.source.wrapping_add(index as u32));
                    }
                    for (index, byte) in scratch.iter().enumerate() {
                        self.write_phys_byte(job.target.wrapping_add(index as u32), *byte);
                    }
                } else {
                    // Fixed source (DCMD.SAI clear): repeat the same unit into
                    // the destination, the hardware's memset/fill path.
                    let mut pattern = vec![0u8; unit];
                    for (index, byte) in pattern.iter_mut().enumerate() {
                        *byte = self.read_phys_byte(job.source.wrapping_add(index as u32));
                    }
                    for chunk in 0..bytes / unit {
                        let base = job.target.wrapping_add((chunk * unit) as u32);
                        for (index, byte) in pattern.iter().enumerate() {
                            self.write_phys_byte(base.wrapping_add(index as u32), *byte);
                        }
                    }
                }
            }
            DmaKind::MscRead => {
                // No medium is inserted, so a card read yields zeros.
                for index in 0..bytes as u32 {
                    self.write_phys_byte(job.target.wrapping_add(index), 0);
                }
            }
            DmaKind::MscWrite => {}
            DmaKind::AudioTx if !self.soc.borrow().board.is_pointread() => {
                let mut scratch = vec![0u8; bytes];
                for (index, byte) in scratch.iter_mut().enumerate() {
                    *byte = self.read_phys_byte(job.source.wrapping_add(index as u32));
                }
                self.soc
                    .borrow_mut()
                    .aic_dma_write(&scratch, job.sample_bytes as usize);
            }
            DmaKind::AudioTx => {
                let (rate, channels) = self.soc.borrow().audio_format(job);
                if rate != self.audio_rate || channels != self.audio_channels {
                    self.audio_rate = rate;
                    self.audio_channels = channels;
                    self.audio_samples.clear();
                }
                let source = (job.source & 0x1fff_ffff) as usize;
                let end = source.saturating_add(bytes).min(self.bus.ram.len());
                // Keep at most about two seconds buffered: a frontend that
                // never drains must not grow the buffer without bound.
                let cap = rate as usize * channels as usize;
                if source < end && self.audio_samples.len() < cap {
                    let gain = self.soc.borrow().playback_gain();
                    let samples = self.bus.ram[source..end].as_chunks::<2>().0;
                    let room = cap - self.audio_samples.len();
                    self.audio_samples
                        .extend(samples.iter().take(room).enumerate().map(|(i, bytes)| {
                            let sample = i32::from(i16::from_le_bytes(*bytes));
                            let channel = i & (channels as usize - 1);
                            ((sample * gain[channel]) / 32768) as i16
                        }));
                }
                self.soc.borrow_mut().schedule_audio_dma(job);
                return;
            }
            DmaKind::AudioRx => {
                if let Some(state) = self.hle.as_mut() {
                    let soc = self.soc.borrow();
                    state.mic_until = self.steps + 168_000_000;
                    state
                        .capture
                        .retain(|(pending, _, _)| pending.channel != job.channel);
                    state
                        .capture
                        .push((job, soc.audio_format(job).0, soc.capture_8bit()));
                } else {
                    for index in 0..bytes as u32 {
                        self.write_phys_byte(job.target.wrapping_add(index), 0);
                    }
                }
                self.soc.borrow_mut().schedule_audio_dma(job);
                return;
            }
        }
        self.soc.borrow_mut().finish_dma(job);
    }

    fn read_phys_byte(&self, phys: u32) -> u8 {
        let addr = (phys & 0x1fff_ffff) as usize & (bus::RAM_SIZE - 1);
        self.bus.ram[addr]
    }

    fn write_phys_byte(&mut self, phys: u32, value: u8) {
        let addr = (phys & 0x1fff_ffff) as usize & (bus::RAM_SIZE - 1);
        self.bus.ram[addr] = value;
    }

    /// Read the raised level descriptor block and hand it back to the LCD.
    ///
    /// The firmware stores addresses as either physical or KSEG pointers, so
    /// try the value as written and with the two cached segment bases on top.
    fn serve_lcd_descriptor(&mut self) {
        let Some(fetch) = self.soc.borrow_mut().lcd.take_fetch() else {
            return;
        };
        let descriptor = self
            .resolve_guest(fetch.address, lcd::desc::BYTES)
            .map(|base| {
                let next = self.read_word(base + lcd::desc::NEXT);
                let source = self.read_word(base + lcd::desc::SOURCE);
                let fid = self.read_word(base + lcd::desc::FID);
                let command = self.read_word(base + lcd::desc::CMD);
                let framebuffer = self.resolve_guest(source, lcd::FRAME_BYTES);
                lcd::Descriptor {
                    next,
                    source,
                    fid,
                    command,
                    framebuffer,
                }
            });
        self.soc
            .borrow_mut()
            .lcd
            .complete_descriptor(fetch, descriptor);
    }

    /// Resolve a guest pointer to a physical address inside SDRAM.
    fn resolve_guest(&self, value: u32, bytes: u32) -> Option<u32> {
        let candidates = [value, value | 0x8000_0000, value | 0xa000_0000];
        for candidate in candidates {
            if candidate & 3 != 0 {
                continue;
            }
            let phys = candidate & 0x1fff_ffff;
            if phys >= 0x1000 && (phys as usize) + bytes as usize <= bus::RAM_SIZE {
                return Some(phys);
            }
        }
        None
    }

    fn read_word(&self, phys: u32) -> u32 {
        let base = (phys & 0x1fff_ffff) as usize & (bus::RAM_SIZE - 1);
        u32::from_le_bytes([
            self.bus.ram[base],
            self.bus.ram[base + 1],
            self.bus.ram[base + 2],
            self.bus.ram[base + 3],
        ])
    }

    /// Run at most `steps` clocks. Keep peripheral time in sync at event
    /// boundaries and before register accesses. WAIT retires no instructions.
    pub fn run(&mut self, steps: u64) {
        let mut remaining = steps;
        // Sample external input on the same edge as single stepping.
        if remaining != 0 && !self.cpu.halted {
            self.step();
            remaining -= 1;
        }
        while remaining != 0 && !self.cpu.halted {
            let limit = self.soc.borrow().cycles_to_event().min(remaining);
            if self.cpu.cp0.wait_blocks() {
                self.bus.trace_pc = self.cpu.pc;
                let elapsed = limit.min(self.cpu.cp0.cycles_to_compare());
                self.cpu.cp0.advance_count(elapsed);
                self.finish_cycles(elapsed);
                remaining -= elapsed;
                continue;
            }
            remaining -= self.run_until_event(limit);
        }
    }

    fn run_until_event(&mut self, limit: u64) -> u64 {
        self.bus.resample_irq = false;
        let fast_clock = self.soc.borrow().fast_sdram_clock();
        let kernel = super::cpu::blit::Kernel::for_board(self.soc.borrow().board);
        let direct = !self.hooks.is_empty() && self.bus.plain_sdram();
        let mut used = 0;
        while used < limit {
            self.bus.trace_pc = self.cpu.pc;
            if let Some(extra) = self.try_hook_until(limit - used) {
                let charge = (1 + extra).min(limit - used);
                self.cpu.cp0.advance_by((charge - 1) as u32);
                self.cpu.cp0.tick();
                used += charge;
                self.bus.elapsed += charge;
                if self.bus.resample_irq || self.cpu.halted || self.cpu.cp0.wait_blocks() {
                    break;
                }
                continue;
            }
            if fast_clock {
                if let Some(kernel) = kernel {
                    if kernel.is_blit(self.cpu.pc) {
                        if let Some(clocks) = self.cpu.blit(&mut self.bus, kernel, limit - used) {
                            self.cpu.cp0.advance_count(clocks);
                            used += clocks;
                            self.bus.elapsed += clocks;
                            continue;
                        }
                    }
                }
            }
            if direct {
                let n = self.cpu.run_direct(&mut self.bus, limit - used);
                if n != 0 {
                    used += n;
                    if self.bus.resample_irq || self.cpu.halted {
                        break;
                    }
                    continue;
                }
            }
            self.cpu.step(&mut self.bus);
            self.cpu.cp0.tick();
            used += 1;
            self.bus.elapsed += 1;
            if self.bus.resample_irq || self.cpu.halted || self.cpu.cp0.wait_blocks() {
                break;
            }
        }
        // A register access may have already consumed the earlier cycles.
        let elapsed = std::mem::take(&mut self.bus.elapsed);
        self.steps += used - elapsed;
        self.finish_cycles(elapsed);
        used
    }

    /// Seed a local wall clock before the point-reading kernel starts.
    pub fn seed_clock(&mut self, seconds: u32) {
        let Some(state) = self.hle.as_mut() else {
            return;
        };
        let mut soc = self.soc.borrow_mut();
        soc.set_rtc_seconds(seconds);
        if soc.board == Board::ModelT900 {
            // Both the backup signature and the last timestamp must be valid.
            // A discrepancy over a year triggers a factory date reset.
            soc.write_at(soc::RTC_BASE, soc::rtc::SCRATCH, 4, 0x1234_5678);
            if let Some(settings) = state
                .sysinfo
                .as_mut()
                .filter(|s| s.get(0x490..0x49a) == Some(b"EEBBK_T900") && s.len() >= 2048)
            {
                settings[0x74b] = 0;
                settings[0x74c..0x750].copy_from_slice(&seconds.to_le_bytes());
            }
        }
    }

    /// Mix one block of the AIC output at 44.1 kHz mono.
    pub fn mix_audio(&mut self, out: &mut [f32]) {
        self.soc.borrow_mut().mix_audio(out);
    }

    /// Mono AIC frames produced since reset.
    pub fn audio_frames(&self) -> u64 {
        self.soc.borrow().aic.output_frames()
    }

    /// Samples pushed into the AIC TX FIFO by DMA since reset.
    pub fn audio_dma_samples(&self) -> u64 {
        self.soc.borrow().aic.tx_dma_samples()
    }

    /// Frames popped from an empty AIC TX FIFO since reset.
    pub fn audio_underruns(&self) -> u64 {
        self.soc.borrow().aic.underruns()
    }

    fn wake_pointread(&mut self, alarm: bool) {
        let Some(state) = self.hle.as_mut() else {
            return;
        };
        state.reset_player();
        self.bus.ram.fill(0);
        self.bus.load_phys(0x4000, &state.kernel);
        self.cpu = Cpu::new(POINTREAD_ENTRY);
        self.soc.borrow_mut().restart(alarm);
        self.audio_samples.clear();
        self.seed_pointread_boot();
    }

    /// Run one 60 Hz panel interval, including any idle clocks.
    pub fn run_frame(&mut self) {
        let cycles = self.soc.borrow().board.frame_cycles();
        if self.hle.is_some() && self.is_powered_off() {
            let wake = self.soc.borrow_mut().standby(cycles);
            if wake {
                self.wake_pointread(true);
            }
            return;
        }
        if let Some((at, x, y)) = self.hle.as_ref().and_then(|s| s.panel_target) {
            if self.steps >= at {
                self.point_board(x, y);
            }
        }
        self.run(cycles);
        if let Some(state) = self.hle.as_mut() {
            if self.steps >= state.mic_until || self.cpu.halted {
                state.mic = None;
                state.mic_until = 0;
            }
            if self.steps >= state.next_save || self.cpu.halted {
                state.next_save = self.steps + 336_000_000;
                self.save_live_settings();
            }
        }
    }

    pub fn microphone_active(&self) -> bool {
        self.hle
            .as_ref()
            .is_some_and(|state| self.steps < state.mic_until)
    }

    /// Supply mono PCM only while the firmware is recording.
    pub fn push_microphone(&mut self, samples: &[i16], rate: u32) {
        if let Some(state) = self.hle.as_mut().filter(|s| self.steps < s.mic_until) {
            let mic = state
                .mic
                .get_or_insert_with(crate::audio::PcmResampler::new);
            mic.push(samples, rate, 1);
            mic.retain_recent_input();
        }
    }

    /// Decode the current panel image into a model-neutral RGB565 frame.
    ///
    /// The 9588/9688/T800 panels are mounted upside down, the 9388 scans
    /// left-to-right, and the T900 stores its 320x240 landscape image
    /// transposed in a 240x320 buffer. A 32-bit RGB source is reduced to
    /// RGB565 for the frontend.
    pub fn frame(&self) -> Frame {
        let soc = self.soc.borrow();
        let lcd = &soc.lcd;
        let (width, height) = match soc.board {
            Board::ModelT900 => (320u32, 240u32),
            _ => (lcd::WIDTH, lcd::HEIGHT),
        };
        let geometry = crate::lcd::Geometry::rgb565(width as usize, height as usize);
        let Some(base) = lcd.frame_address() else {
            return Frame::blank(geometry);
        };
        let mut frame = Frame::blank(geometry);
        let bpp32 = lcd.bpp_code() == 5;
        match soc.board {
            Board::ModelT900 => {
                for y in 0..height {
                    let row = height - 1 - y;
                    for x in 0..width {
                        let index = x * height + row;
                        let pixel = self.read_pixel(base, index, bpp32);
                        let offset = ((y * width + x) * 2) as usize;
                        frame.pixels[offset..offset + 2].copy_from_slice(&pixel.to_le_bytes());
                    }
                }
            }
            board => {
                for y in 0..height {
                    for x in 0..width {
                        let index = y * width + x;
                        let column = match board {
                            Board::Model9388 => x,
                            _ => width - 1 - x,
                        };
                        let out_index = (height - 1 - y) * width + column;
                        let pixel = self.read_pixel(base, index, bpp32);
                        let offset = out_index as usize * 2;
                        frame.pixels[offset..offset + 2].copy_from_slice(&pixel.to_le_bytes());
                    }
                }
            }
        }
        frame
    }

    /// Read one panel pixel as RGB565. The 32-bit format stores `0x00RRGGBB`
    /// in little-endian order.
    fn read_pixel(&self, base: u32, index: u32, bpp32: bool) -> u16 {
        if bpp32 {
            let addr = base.wrapping_add(index.wrapping_mul(4));
            let value = u32::from_le_bytes([
                self.read_phys_byte(addr),
                self.read_phys_byte(addr + 1),
                self.read_phys_byte(addr + 2),
                self.read_phys_byte(addr + 3),
            ]) & 0x00ff_ffff;
            let r = ((value >> 16) & 0xff) as u16;
            let g = ((value >> 8) & 0xff) as u16;
            let b = (value & 0xff) as u16;
            ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
        } else {
            let addr = base.wrapping_add(index.wrapping_mul(2));
            u16::from_le_bytes([self.read_phys_byte(addr), self.read_phys_byte(addr + 1)])
        }
    }

    /// Frames the controller has completed since reset.
    pub fn frame_count(&self) -> u64 {
        self.soc.borrow().lcd.frames
    }

    /// Drive the selected board's front-panel GPIO input.
    pub fn set_key(&mut self, key: Key, down: bool) {
        let board = self.soc.borrow().board;
        if board.is_pointread() {
            if key == Key::Power && down && self.is_powered_off() {
                self.wake_pointread(false);
                return;
            }
            let code = match board {
                Board::ModelT800 => match key {
                    Key::Ok => 0x00,
                    Key::Cancel => 0x9d,
                    Key::Left => 0x05,
                    Key::Right => 0x06,
                    Key::Up => 0x03,
                    Key::Down => 0x04,
                    Key::Power => {
                        self.soc.borrow_mut().set_key(key, down);
                        return;
                    }
                },
                Board::ModelT900 => match key {
                    Key::Up => 0x00,
                    Key::Down => 0x04,
                    Key::Ok => 0x06,
                    Key::Cancel => 0x0d,
                    Key::Left => 0x05,
                    Key::Right => 0x0b,
                    Key::Power => {
                        self.soc.borrow_mut().set_key(key, down);
                        return;
                    }
                },
                _ => unreachable!(),
            };
            self.point_key(code, down);
            return;
        }
        self.soc.borrow_mut().set_key(key, down);
    }

    /// Report whether a charger is plugged into the USB port.
    pub fn set_usb_power(&mut self, connected: bool) {
        self.soc.borrow_mut().set_usb_power(connected);
    }

    /// Report a touch position in raw SADC codes, or release the panel.
    pub fn set_touch(&mut self, x: u32, y: u32, down: bool) {
        self.soc.borrow_mut().set_touch(x, y, down);
    }

    /// Release the pen at its last raw position.
    pub fn release_touch(&mut self) {
        self.soc.borrow_mut().release_touch();
    }

    /// Sample rate and channel count of the captured audio stream.
    pub fn audio_format(&self) -> (u32, u8) {
        (self.audio_rate, self.audio_channels)
    }

    /// Append all captured PCM samples (interleaved signed 16-bit) to `out`
    /// and clear the internal buffer.
    pub fn take_audio(&mut self, out: &mut Vec<i16>) {
        out.append(&mut self.audio_samples);
    }

    /// True once the firmware has powered the board down.
    pub fn is_powered_off(&self) -> bool {
        self.soc.borrow().powered_off()
    }

    /// JZ4750 IPU frame conversion: YUV (planar, optional scaling) in SDRAM to
    /// packed RGB in SDRAM. `regs` holds CTRL..OUT_STRIDE.
    fn ipu_execute(&mut self, regs: &[u32; 12]) {
        let d_fmt = regs[2];
        let y_addr = (regs[3] & 0x1fff_ffff) as usize;
        let u_addr = (regs[4] & 0x1fff_ffff) as usize;
        let v_addr = (regs[5] & 0x1fff_ffff) as usize;
        let in_gs = regs[6];
        let y_stride = regs[7];
        let uv_stride = regs[8];
        let out_addr = (regs[9] & 0x1fff_ffff) as usize;
        let out_gs = regs[10];
        let out_stride = regs[11];

        let in_fmt = d_fmt & 3;
        let out_fmt = (d_fmt >> 19) & 3;
        let in_w = ((in_gs >> 16) & 0xfff) as usize;
        let in_h = (in_gs & 0xfff) as usize;
        let out_w_bytes = ((out_gs >> 16) & 0x1fff) as usize;
        let out_h = (out_gs & 0xfff) as usize;
        let bpp = if out_fmt == 2 { 4usize } else { 2usize };
        let out_w = out_w_bytes / bpp;
        let ram_size = self.bus.ram.len();
        if in_w == 0
            || in_h == 0
            || out_w == 0
            || out_h == 0
            || out_w > 1024
            || out_h > 1024
            || y_addr >= ram_size
            || u_addr >= ram_size
            || v_addr >= ram_size
            || out_addr >= ram_size
        {
            return;
        }
        let u_stride = ((uv_stride >> 16) & 0xfff) as usize;
        let v_stride = (uv_stride & 0xfff) as usize;
        let cx_shift = if in_fmt == 0 || in_fmt == 1 {
            1usize
        } else if in_fmt == 3 {
            2usize
        } else {
            0usize
        };
        let cy_shift = usize::from(in_fmt == 0);
        let y_stride = if y_stride == 0 {
            in_w
        } else {
            y_stride as usize
        };
        let u_stride = if u_stride == 0 {
            in_w >> cx_shift
        } else {
            u_stride
        };
        let v_stride = if v_stride == 0 {
            in_w >> cx_shift
        } else {
            v_stride
        };
        let out_stride = if out_stride == 0 {
            out_w * bpp
        } else {
            out_stride as usize
        };
        let ix_tbl: Vec<usize> = (0..out_w).map(|ox| ox * in_w / out_w).collect();
        let cx_tbl: Vec<usize> = ix_tbl.iter().map(|&ix| ix >> cx_shift).collect();
        let uv_max = (in_w - 1) >> cx_shift;

        for oy in 0..out_h {
            let iy = oy * in_h / out_h;
            let cy = iy >> cy_shift;
            let y_row = y_addr + iy * y_stride;
            let u_row = u_addr + cy * u_stride;
            let v_row = v_addr + cy * v_stride;
            let o_row = out_addr + oy * out_stride;
            if y_row + in_w > ram_size || o_row + out_w * bpp > ram_size {
                break;
            }
            let has_uv = u_row + uv_max < ram_size && v_row + uv_max < ram_size;
            for ox in 0..out_w {
                let yv = i32::from(self.bus.ram[y_row + ix_tbl[ox]]);
                let (uv, vv) = if has_uv {
                    (
                        i32::from(self.bus.ram[u_row + cx_tbl[ox]]),
                        i32::from(self.bus.ram[v_row + cx_tbl[ox]]),
                    )
                } else {
                    (128, 128)
                };
                let c = yv - 16;
                let d = uv - 128;
                let e = vv - 128;
                let r = ((298 * c + 409 * e + 128) >> 8).clamp(0, 255) as u8;
                let g = ((298 * c - 100 * d - 208 * e + 128) >> 8).clamp(0, 255) as u8;
                let b = ((298 * c + 516 * d + 128) >> 8).clamp(0, 255) as u8;
                let dst = o_row + ox * bpp;
                match out_fmt {
                    2 => {
                        self.bus.ram[dst] = b;
                        self.bus.ram[dst + 1] = g;
                        self.bus.ram[dst + 2] = r;
                        self.bus.ram[dst + 3] = 0;
                    }
                    0 => {
                        let px = (u16::from(r >> 3) << 10)
                            | (u16::from(g >> 3) << 5)
                            | u16::from(b >> 3);
                        self.bus.ram[dst..dst + 2].copy_from_slice(&px.to_le_bytes());
                    }
                    _ => {
                        let px = (u16::from(r & 0xf8) << 8)
                            | (u16::from(g & 0xfc) << 3)
                            | u16::from(b >> 3);
                        self.bus.ram[dst..dst + 2].copy_from_slice(&px.to_le_bytes());
                    }
                }
            }
        }
    }

    /// Bytes the firmware has written to the emulated UART, lossily decoded.
    pub fn uart_output(&self) -> String {
        String::from_utf8_lossy(&self.soc.borrow().uart_log).into_owned()
    }

    /// Enable MMIO tracing for the next run.
    pub fn trace_io(&mut self, enable: bool) {
        self.bus.trace_io = enable;
        if enable {
            self.bus.io_log.clear();
        }
    }

    /// Restrict MMIO tracing to one physical window.
    pub fn trace_window(&mut self, window: Option<(u32, u32)>) {
        self.bus.trace_filter = window;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wait_stops_at_count_match_and_resumes_without_polling_each_clock() {
        use super::super::cp0::reg;
        let mut m = Machine::new(boot::tests::synthetic_image()).unwrap();
        m.cpu.cp0.write(reg::STATUS, 1 << 15);
        m.cpu.cp0.write(reg::COUNT, u32::MAX - 7);
        m.cpu.cp0.write(reg::COMPARE, 992);
        m.cpu.cp0.waiting = true;
        m.bus.write_phys(4, 4, 0x2402_0007); // addiu v0, zero, 7
        m.run(1001);
        assert_eq!(m.steps, 1001);
        assert_eq!(m.cpu.cp0.read(reg::COUNT), 993);
        assert_eq!(m.cpu.instructions, 1);
        assert_eq!(m.cpu.gpr[2], 7);
        assert!(m.soc.borrow().advances < 10);
    }

    #[test]
    fn timer_reads_and_writes_observe_the_executing_clock() {
        use soc::tcu;
        let mut m = Machine::new(boot::tests::synthetic_image()).unwrap();
        m.cpu.gpr[4] = 0xb000_2000;
        m.bus.load_phys(4, &[0; 128]);
        m.bus.write_phys(24, 4, 0x8c82_0008); // lw v0, TCNT0(a0)
        m.bus.write_phys(40, 4, 0xac82_0048); // sw v0, TCNT(a0)
        m.bus.write_phys(64, 4, 0x8c83_0008); // lw v1, TCNT0(a0)
        {
            let mut s = m.soc.borrow_mut();
            s.timers[0].control = tcu::TCSR_PCK_EN;
            s.timers[0].tdfr = 100;
            s.timers[0].tdhr = 50;
            s.tcu_ter = 1;
        }
        m.run(104);
        assert_eq!(m.cpu.gpr[2], 5);
        assert_eq!(m.cpu.gpr[3], 11);
        assert_eq!(m.soc.borrow().tcu_tfr, 0x10001);
        assert_eq!(m.soc.borrow().timers[0].counter, 0);
        assert!(m.soc.borrow().advances < 12);
    }

    #[test]
    fn waiting_9388_wakes_on_the_exact_timer_edge() {
        use super::super::cp0::reg;
        let mut m = Machine::new_9388(boot::tests::synthetic_image()).unwrap();
        m.cpu.cp0.write(reg::STATUS, 1 << 10);
        m.cpu.cp0.waiting = true;
        {
            let mut s = m.soc.borrow_mut();
            s.intc_mask = !(1 << 23);
            s.timers[1].tdfr = 100;
            s.timers[1].counter = 100;
            s.tcu_ter = 2;
        }
        m.run(699);
        assert!(m.cpu.cp0.wait_blocks());
        m.run(1);
        assert!(!m.cpu.cp0.wait_blocks());
        assert_eq!(m.cpu.instructions, 0);
        assert_eq!(m.soc.borrow().timers[1].counter, 100);
    }

    #[test]
    fn model_9388_scans_the_bottom_row_left_to_right() {
        let mut machine = Machine::new_9388(boot::tests::synthetic_image()).unwrap();
        let base = 0x1f8_0000;
        {
            let mut soc = machine.soc.borrow_mut();
            soc.lcd.framebuffer = base;
            soc.lcd.framebuffer_valid = true;
        }
        machine.bus.load_phys(base, &0x1234u16.to_le_bytes());
        let frame = machine.frame();
        assert_eq!(frame.rgb(0, frame.height() - 1), Some(0x1234));
    }

    #[test]
    fn reset_state_installs_the_loader_at_physical_zero() {
        let image = boot::tests::synthetic_image();
        let machine = Machine::new(image).expect("machine");
        assert_eq!(machine.cpu.pc, RESET_PC);
        assert_eq!(machine.loader_size, 4096);
    }

    /// The panel is mounted rotated, so the first word of the scan buffer is
    /// the bottom-right pixel of the frame a frontend draws.
    #[test]
    fn the_panel_reads_back_rotated_from_the_scan_buffer() {
        let image = boot::tests::synthetic_image();
        let mut machine = Machine::new(image).expect("machine");
        let base = 0x1f8_0000u32;
        {
            let mut soc = machine.soc.borrow_mut();
            soc.lcd.framebuffer = base;
            soc.lcd.framebuffer_valid = true;
        }
        machine.write_phys_byte(base, 0x34);
        machine.write_phys_byte(base + 1, 0x12);

        let frame = machine.frame();
        assert_eq!(frame.width(), lcd::WIDTH as usize);
        assert_eq!(frame.height(), lcd::HEIGHT as usize);
        assert_eq!(
            frame.rgb(lcd::WIDTH as usize - 1, lcd::HEIGHT as usize - 1),
            Some(0x1234)
        );
        assert_eq!(frame.rgb(0, 0), Some(0));
    }

    /// Before the controller has scanned anything there is no frame to show,
    /// and the capture has to stay blank rather than read address zero.
    #[test]
    fn an_idle_controller_captures_a_blank_panel() {
        let image = boot::tests::synthetic_image();
        let machine = Machine::new(image).expect("machine");
        assert!(machine.frame().is_blank());
        assert_eq!(machine.frame_count(), 0);
    }

    fn pointread_machine(board: Board) -> Machine {
        Machine::new_pointread_for_test(
            board,
            PointReadFirmware::for_test(vec![0; 16], vec![0; 16], vec![0; 16]),
        )
    }

    #[test]
    fn t800_panel_scans_upside_down() {
        let mut machine = pointread_machine(Board::ModelT800);
        let base = 0x1f8_2000u32;
        {
            let mut soc = machine.soc.borrow_mut();
            soc.lcd.framebuffer = base;
            soc.lcd.framebuffer_valid = true;
        }
        machine.bus.load_phys(base, &0x1234u16.to_le_bytes());
        let frame = machine.frame();
        assert_eq!((frame.width(), frame.height()), (240, 320));
        assert_eq!(frame.rgb(239, 319), Some(0x1234));
        assert_eq!(frame.rgb(0, 0), Some(0));
    }

    #[test]
    fn t900_panel_scans_transposed_landscape() {
        let mut machine = pointread_machine(Board::ModelT900);
        let base = 0x1f8_0000u32;
        {
            let mut soc = machine.soc.borrow_mut();
            soc.lcd.framebuffer = base;
            soc.lcd.framebuffer_valid = true;
        }
        let (x, y) = (5u32, 7u32);
        let index = x * 240 + (240 - 1 - y);
        machine
            .bus
            .load_phys(base + index * 2, &0x4321u16.to_le_bytes());
        let frame = machine.frame();
        assert_eq!((frame.width(), frame.height()), (320, 240));
        assert_eq!(frame.rgb(5, 7), Some(0x4321));
        assert_eq!(frame.rgb(0, 0), Some(0));
    }

    #[test]
    fn pointread_32bpp_pixels_are_reduced_to_rgb565() {
        let mut machine = pointread_machine(Board::ModelT800);
        let base = 0x1f8_2000u32;
        {
            let mut soc = machine.soc.borrow_mut();
            soc.lcd.write(lcd::reg::CTRL, 4, 5);
            soc.lcd.framebuffer = base;
            soc.lcd.framebuffer_valid = true;
        }
        // The first buffer word is the bottom-right pixel on this panel.
        machine.bus.load_phys(base, &0x00ff_8040u32.to_le_bytes());
        let frame = machine.frame();
        assert_eq!(frame.rgb(239, 319), Some(0xfc08));
    }

    #[test]
    fn t900_aux_conversion_reports_ready_until_acknowledged() {
        let mut soc = Soc::new_for(Board::ModelT900);
        soc.write_at(soc::SADC_BASE, soc::sadc::ENABLE, 1, 1);
        assert_eq!(soc.read_at(soc::SADC_BASE, soc::sadc::STATE, 1) & 1, 1);
        soc.write_at(soc::SADC_BASE, soc::sadc::STATE, 1, 1);
        assert_eq!(soc.read_at(soc::SADC_BASE, soc::sadc::STATE, 1) & 1, 0);
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR with both point-reading firmwares"]
    fn pointread_first_boot_accepts_four_corners_and_plays_audio() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        for t800 in [true, false] {
            let model = if t800 {
                &crate::model::MODEL_T800
            } else {
                &crate::model::MODEL_T900
            };
            let mut fw = crate::firmware::load_pointread(&root, model, None).unwrap();
            fw.sysinfo = None;
            let mut machine = if t800 {
                Machine::new_t800(fw)
            } else {
                Machine::new_t900(fw)
            }
            .unwrap();
            let (right, bottom) = if t800 { (230, 310) } else { (310, 230) };
            let mut pcm = Vec::new();
            let mut voiced = false;
            for i in 0..400 {
                if i == 50 {
                    assert!(
                        machine.cpu.instructions < 50_000_000,
                        "busy calibration wait on {}",
                        model.id
                    );
                }
                for (j, (x, y)) in [(10, 10), (right, 10), (right, bottom), (10, bottom)]
                    .into_iter()
                    .enumerate()
                {
                    let at = 50 + j * 32;
                    if i == at || i == at + 8 {
                        let (x, y) = if t800 {
                            (3940 - x * 3700 / 240, 50 + y * 3260 / 320)
                        } else {
                            (302 + y * 3250 / 220, 3907 - x * 3200 / 300)
                        };
                        machine.set_touch(x, y, i == at);
                    }
                }
                machine.run_frame();
                pcm.clear();
                machine.take_audio(&mut pcm);
                voiced |= pcm.iter().any(|v| v.unsigned_abs() > 100);
            }
            let settings = machine.hle.as_ref().unwrap().sysinfo.as_ref().unwrap();
            let (offset, tag) = if t800 {
                (0x550, b"EEBBK_T800")
            } else {
                (0x490, b"EEBBK_T900")
            };
            assert_eq!(&settings[offset..offset + 10], tag);
            assert!(voiced, "silent after calibration on {}", model.id);
            assert!(machine.cpu.faults.is_empty());
        }
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR with the T800 firmware"]
    fn t800_real_firmware_boots_and_animates_the_splash() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut machine = Machine::new_t800(crate::firmware::calibrated_reader(
            &root,
            &crate::model::MODEL_T800,
        ))
        .unwrap();
        for _ in 0..30 {
            machine.run_frame();
        }
        assert!(
            machine.cpu.instructions < 40_000_000,
            "splash should use accelerated bitmap operations"
        );
        let first = machine.frame();
        assert!(!first.is_blank());
        assert!(!machine.cpu.halted);
        assert!(machine.cpu.faults.is_empty(), "{:?}", machine.cpu.faults);
        // The boot voice streams through the codec; the machine captures it.
        let mut pcm = Vec::new();
        let mut captured = 0usize;
        machine.take_audio(&mut pcm);
        captured += pcm.len();
        for _ in 0..20 {
            machine.run_frame();
            pcm.clear();
            machine.take_audio(&mut pcm);
            captured += pcm.len();
        }
        let second = machine.frame();
        assert_ne!(first.pixels, second.pixels, "the boot animation advances");
        assert!(!machine.cpu.halted);
        assert!(machine.cpu.faults.is_empty(), "{:?}", machine.cpu.faults);
        assert!(captured > 0, "the T800 boot voice must be captured");
        assert_eq!(machine.audio_format(), (22050, 1));
    }

    /// The IPU converts a planar YUV frame to packed RGB in SDRAM, scaling by
    /// nearest neighbour on the way; CTRL.RST leaves the end flag set.
    #[test]
    fn ipu_converts_yuv_to_rgb565_and_rgb32_in_sdram() {
        let mut machine = pointread_machine(Board::ModelT800);
        let y_base = 0x0100_0000u32;
        let u_base = 0x0100_1000u32;
        let v_base = 0x0100_2000u32;
        let out_base = 0x0100_3000u32;
        // 2x2 YUV420: black and white columns, neutral chroma.
        machine.bus.load_phys(y_base, &[16, 235, 16, 235]);
        machine.bus.load_phys(u_base, &[128, 128]);
        machine.bus.load_phys(v_base, &[128, 128]);
        {
            let mut soc = machine.soc.borrow_mut();
            // Reset leaves the end flag set and clears RST/RUN.
            soc.write_at(soc::IPU_BASE, 0x00, 4, 0x42);
            assert_eq!(soc.read_at(soc::IPU_BASE, 0x00, 4) & 0x42, 0);
            assert_ne!(soc.read_at(soc::IPU_BASE, 0x04, 4) & 1, 0);
            // D_FMT: YUV420 in (0), RGB565 out (0).
            soc.write_at(soc::IPU_BASE, 0x08, 4, 0);
            soc.write_at(soc::IPU_BASE, 0x0c, 4, y_base);
            soc.write_at(soc::IPU_BASE, 0x10, 4, u_base);
            soc.write_at(soc::IPU_BASE, 0x14, 4, v_base);
            // Input 2x2, output 4 pixels wide (8 bytes) by 2 rows: 2x scale.
            soc.write_at(soc::IPU_BASE, 0x18, 4, (2 << 16) | 2);
            soc.write_at(soc::IPU_BASE, 0x1c, 4, 2);
            soc.write_at(soc::IPU_BASE, 0x20, 4, 1);
            soc.write_at(soc::IPU_BASE, 0x24, 4, out_base);
            soc.write_at(soc::IPU_BASE, 0x28, 4, (8 << 16) | 2);
            soc.write_at(soc::IPU_BASE, 0x2c, 4, 0);
            soc.write_at(soc::IPU_BASE, 0x00, 4, 0x02); // RUN
        }
        machine.finish_cycles(1);
        let px = |machine: &Machine, index: u32| {
            let at = (out_base & 0x1fff_ffff) as usize + index as usize * 2;
            u16::from_le_bytes([machine.bus.ram[at], machine.bus.ram[at + 1]])
        };
        // Each source column is doubled: black, black, white, white.
        assert_eq!(px(&machine, 0), 0x0000);
        assert_eq!(px(&machine, 1), 0x0000);
        assert_eq!(px(&machine, 2), 0x7fff);
        assert_eq!(px(&machine, 3), 0x7fff);
        assert_eq!(px(&machine, 4), 0x0000);
        assert_eq!(px(&machine, 7), 0x7fff);

        // Output format 2 is 32-bit 0x00RRGGBB written little-endian.
        let out32 = 0x0100_4000u32;
        machine.bus.load_phys(y_base, &[235]);
        machine.bus.load_phys(u_base, &[128]);
        machine.bus.load_phys(v_base, &[128]);
        {
            let mut soc = machine.soc.borrow_mut();
            soc.write_at(soc::IPU_BASE, 0x08, 4, 2 << 19);
            soc.write_at(soc::IPU_BASE, 0x18, 4, (1 << 16) | 1);
            soc.write_at(soc::IPU_BASE, 0x1c, 4, 1);
            soc.write_at(soc::IPU_BASE, 0x20, 4, 1);
            soc.write_at(soc::IPU_BASE, 0x24, 4, out32);
            soc.write_at(soc::IPU_BASE, 0x28, 4, (4 << 16) | 1);
            soc.write_at(soc::IPU_BASE, 0x2c, 4, 4);
            soc.write_at(soc::IPU_BASE, 0x00, 4, 0x02);
        }
        machine.finish_cycles(1);
        let at = (out32 & 0x1fff_ffff) as usize;
        assert_eq!(&machine.bus.ram[at..at + 4], &[0xff, 0xff, 0xff, 0x00]);
    }

    #[test]
    fn pointread_microphone_dma_paces_stereo_independently_of_speaker_mode() {
        for board in [Board::ModelT800, Board::ModelT900] {
            let mut m = pointread_machine(board);
            {
                let mut soc = m.soc.borrow_mut();
                soc.write_at(soc::AIC_BASE, 0xa4, 4, (4 << 8) | (1 << 16) | 0x65);
                soc.write_at(soc::AIC_BASE, 0x84, 4, 3 << 8);
                soc.write_at(soc::AIC_BASE, 4, 4, (1 << 11) | (1 << 16));
            }
            let mut job = DmaJob {
                channel: 2,
                kind: dmac::DmaKind::AudioRx,
                source: dmac::AIC_DR,
                target: 0x10000,
                bytes: 640,
                source_inc: false,
                unit: 2,
                sample_bytes: 0,
            };
            assert_eq!(m.soc.borrow().audio_format(job), (16000, 2));
            m.bus.ram[0x10000..0x10280].fill(0x55);
            m.run_dma(job);
            assert!(m.microphone_active());
            m.push_microphone(&[0x1234, -32768], 16000);
            m.finish_cycles(3_359_999);
            assert_eq!(m.bus.ram[0x10000], 0x55);
            m.finish_cycles(1);
            assert_eq!(
                &m.bus.ram[0x10000..0x10008],
                &[0x34, 0x12, 0x34, 0x12, 0, 128, 0, 128]
            );
            assert!(m.bus.ram[0x10008..0x10280].iter().all(|&b| b == 0));
            job.bytes = 320;
            m.soc.borrow_mut().write_at(soc::AIC_BASE, 4, 4, 0);
            m.run_dma(job);
            m.push_microphone(&[0x1234, -32768], 8000);
            m.finish_cycles(3_360_000);
            assert_eq!(&m.bus.ram[0x10000..0x10006], &[18, 18, 201, 201, 128, 128]);
        }
    }

    #[test]
    fn pointread_saves_live_settings_and_pet_on_exit_only_after_initialization() {
        for (board, base, signature, marker, pet, slot) in [
            (
                Board::ModelT800,
                0x896280,
                0x550,
                b"EEBBK_T800",
                0x8b2640,
                0x340,
            ),
            (
                Board::ModelT900,
                0xa712a0,
                0x490,
                b"EEBBK_T900",
                0x6959a0,
                0x3f8,
            ),
        ] {
            let dir =
                std::env::temp_dir().join(format!("bbkemu-live-{}-{board:?}", std::process::id()));
            let path = dir.join("sysinfo.bin");
            let new = || {
                let mut m = pointread_machine(board);
                m.hle.as_mut().unwrap().sysinfo_path = Some(path.clone());
                m
            };
            let mut m = new();
            m.bus.ram[base] = 0xaa;
            drop(m);
            assert!(!path.exists());
            let mut m = new();
            m.bus.load_phys((base + signature) as u32, marker);
            m.bus.ram[base + 17] = 0x42;
            m.bus.ram[pet + 4] = 2;
            m.hle.as_mut().unwrap().next_save = 0;
            m.cpu.cp0.waiting = true;
            m.run_frame();
            assert_eq!(std::fs::read(&path).unwrap()[slot + 4], 2);
            m.bus.ram[pet + 4] = 3;
            drop(m);
            let data = std::fs::read(&path).unwrap();
            assert_eq!(data.len(), 2048);
            assert_eq!(data[17], 0x42);
            assert_eq!(data[slot + 4], 3);
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn t900_codec_gain_changes_pcm_without_touching_the_dma_source() {
        let mut machine = pointread_machine(Board::ModelT900);
        let mut play = |left: u32, right: u32, gain: u32| {
            for (reg, value) in [(17, left), (18, right), (10, gain)] {
                machine.soc.borrow_mut().write_at(
                    soc::AIC_BASE,
                    0xa4,
                    4,
                    0x10000 | reg << 8 | value,
                );
            }
            machine.bus.load_phys(0x10000, &[0, 64, 0, 192]);
            machine.run_dma(DmaJob {
                channel: 1,
                kind: dmac::DmaKind::AudioTx,
                source: 0x10000,
                target: dmac::AIC_DR,
                bytes: 4,
                source_inc: true,
                unit: 2,
                sample_bytes: 0,
            });
            assert_eq!(&machine.bus.ram[0x10000..0x10004], &[0, 64, 0, 192]);
            let mut pcm = Vec::new();
            machine.take_audio(&mut pcm);
            pcm
        };
        let normal = play(23, 23, 0);
        let quiet = play(26, 31, 0);
        assert!(normal[0] > quiet[0] && quiet[0] > -quiet[1] && quiet[1] < 0);
        assert_eq!(normal[0], -normal[1]);
        let mut previous = i16::MAX;
        for (level, trim) in [
            (12, 0),
            (14, 0),
            (16, 0),
            (17, 0),
            (19, 0),
            (21, 0),
            (23, 0),
            (25, 0),
            (26, 0),
            (28, 0),
            (30, 0),
            (31, 0x11),
            (31, 0x55),
            (31, 0x99),
            (31, 0xdd),
            (31, 0xff),
        ] {
            let pcm = play(level, level, trim);
            assert!(pcm[0] >= 0 && pcm[0] < previous);
            assert_eq!(pcm[0], -pcm[1]);
            previous = pcm[0];
        }
        assert_eq!(previous, 0);
        assert!(play(12, 12, 0)[0] > normal[0]);
    }

    /// Audio DMA blocks are captured as PCM and report the codec's format.
    #[test]
    fn audio_dma_captures_pcm_and_reports_the_codec_format() {
        let mut machine = pointread_machine(Board::ModelT900);
        {
            let mut soc = machine.soc.borrow_mut();
            // ICDC register 4: playback nibble 2 = 44100 Hz, AICCR.M2S = mono.
            soc.write_at(soc::AIC_BASE, 0xa4, 4, (4 << 8) | (1 << 16) | 2);
            soc.write_at(soc::AIC_BASE, 0x04, 4, 1 << 11);
        }
        machine
            .bus
            .load_phys(0x0100_0000, &[0x34, 0x12, 0x78, 0x56]);
        machine.run_dma(DmaJob {
            channel: 1,
            kind: dmac::DmaKind::AudioTx,
            source: 0x0100_0000,
            target: dmac::AIC_DR,
            bytes: 4,
            source_inc: true,
            unit: 2,
            sample_bytes: 0,
        });
        assert_eq!(machine.audio_format(), (44100, 1));
        let mut pcm = Vec::new();
        machine.take_audio(&mut pcm);
        assert_eq!(pcm, vec![0x1234, 0x5678]);
        pcm.clear();
        machine.take_audio(&mut pcm);
        assert!(pcm.is_empty(), "a second take does not repeat the block");

        // The T800 reads its rate from the AIC sample-rate nibble (3 = 16 kHz)
        // and is stereo unless AICCR.M2S is set.
        let t800 = pointread_machine(Board::ModelT800);
        t800.soc
            .borrow_mut()
            .write_at(soc::AIC_BASE, 0x84, 4, 3 << 8);
        let job = DmaJob {
            channel: 0,
            kind: dmac::DmaKind::AudioTx,
            source: 0,
            target: dmac::AIC_DR,
            bytes: 2,
            source_inc: true,
            unit: 2,
            sample_bytes: 0,
        };
        assert_eq!(t800.soc.borrow().audio_format(job), (16000, 2));
    }

    /// The power key pulls its GPIO pin low and lets go on its own once the
    /// hold budget has elapsed, or immediately when released.
    #[test]
    fn the_power_key_holds_then_releases_automatically() {
        for (board, port, mask) in [
            (Board::ModelT800, 3, 1u32 << 29),
            (Board::ModelT900, 1, 1u32 << 31),
        ] {
            let mut soc = Soc::new_for(board);
            let pin = |soc: &Soc| soc.gpio_snapshot()[port].0 & mask;
            assert_eq!(pin(&soc), mask, "power pin idles high");
            soc.set_key(Key::Power, true);
            assert_eq!(pin(&soc), 0, "pressing the power key pulls it low");
            // An explicit short hold expires on schedule.
            soc.press_power_key(100);
            soc.advance(50);
            assert_eq!(pin(&soc), 0, "still held halfway through the budget");
            soc.advance(50);
            assert_eq!(pin(&soc), mask, "auto-released at the budget's end");
            // Releasing early is immediate.
            soc.set_key(Key::Power, true);
            soc.set_key(Key::Power, false);
            assert_eq!(pin(&soc), mask);
        }
    }

    /// The T900 firmware switches itself off by enabling the watchdog from its
    /// power-off loop; the same write from anywhere else is an ordinary timer
    /// write, and the T800 does not use this path at all.
    #[test]
    fn t900_watchdog_write_powers_off_only_from_the_power_off_loop() {
        let mut machine = pointread_machine(Board::ModelT900);
        machine.bus.trace_pc = 0x8001_0000;
        machine.soc.borrow_mut().write_at(soc::TCU_BASE, 0x04, 4, 1);
        machine.finish_cycles(1);
        assert!(!machine.cpu.halted, "ordinary watchdog write must not halt");

        machine.bus.trace_pc = 0x8001_CB40;
        machine.soc.borrow_mut().write_at(soc::TCU_BASE, 0x04, 4, 1);
        machine.finish_cycles(1);
        assert!(machine.cpu.halted, "power-off loop halts the CPU");
        assert!(machine.is_powered_off());

        let mut t800 = pointread_machine(Board::ModelT800);
        t800.bus.trace_pc = 0x8001_CB40;
        t800.soc.borrow_mut().write_at(soc::TCU_BASE, 0x04, 4, 1);
        t800.finish_cycles(1);
        assert!(!t800.cpu.halted, "the T800 has no WDT power-off path");
    }

    #[test]
    fn pointread_alarm_wakes_only_after_matching_when_enabled() {
        use soc::rtc::*;
        for enabled in [false, true] {
            let mut m = pointread_machine(Board::ModelT900);
            m.seed_clock(1234);
            let mut regs = m.soc.borrow_mut();
            for (addr, value) in [
                (CONTROL, CONTROL_AE | CONTROL_RTCE),
                (ALARM, 1235),
                (WAKE_CONTROL, u32::from(enabled)),
                (HOLD, HOLD_PD),
            ] {
                regs.write_at(soc::RTC_BASE, addr, 4, value);
            }
            drop(regs);
            m.finish_cycles(0);
            for _ in 0..59 {
                m.run_frame();
            }
            assert!(m.is_powered_off());
            m.run_frame();
            assert_eq!(m.is_powered_off(), !enabled);
            assert_eq!(m.soc.borrow().rtc_seconds, 1235);
            if !enabled {
                m.set_key(Key::Power, true);
            }
            assert!(!m.cpu.halted);
            assert_eq!(m.cpu.pc, POINTREAD_ENTRY);
            assert_eq!(
                m.bus.read_phys(soc::RTC_BASE + WAKE_STATUS, 4),
                if enabled { 1 } else { 2 }
            );
        }
    }

    /// Putting the RTC into hibernate mode powers the board down and halts it.
    #[test]
    fn rtc_hibernate_hold_powers_the_board_down() {
        let mut machine = pointread_machine(Board::ModelT800);
        assert!(!machine.is_powered_off());
        machine
            .soc
            .borrow_mut()
            .write_at(soc::RTC_BASE, soc::rtc::HOLD, 4, soc::rtc::HOLD_PD);
        assert!(machine.is_powered_off());
        machine.finish_cycles(1);
        assert!(machine.cpu.halted);
    }

    /// A memory-to-memory DMA with SAI clear repeats its source unit across
    /// the destination instead of copying one contiguous block.
    #[test]
    fn fixed_source_dma_fills_the_destination() {
        let mut machine = pointread_machine(Board::ModelT800);
        machine.bus.load_phys(0x0100_0000, &[0xaa, 0xbb]);
        machine.bus.load_phys(0x0100_1000, &[0; 16]);
        machine.run_dma(DmaJob {
            channel: 0,
            kind: dmac::DmaKind::Ram,
            source: 0x0100_0000,
            target: 0x0100_1000,
            bytes: 8,
            source_inc: false,
            unit: 2,
            sample_bytes: 0,
        });
        let at = 0x0100_1000;
        assert_eq!(
            &machine.bus.ram[at..at + 8],
            &[0xaa, 0xbb, 0xaa, 0xbb, 0xaa, 0xbb, 0xaa, 0xbb]
        );
    }

    /// Writing the CPM clock-gate register reads bit 10 back forced high.
    #[test]
    fn cpm_clock_gate_reads_back_set() {
        let mut soc = Soc::new_for(Board::ModelT800);
        soc.write_at(soc::CPM_BASE, 0x10, 4, 0);
        assert_eq!(soc.read_at(soc::CPM_BASE, 0x10, 4), 1 << 10);
        soc.write_at(soc::CPM_BASE, 0x10, 4, 0x55);
        assert_eq!(soc.read_at(soc::CPM_BASE, 0x10, 4), 0x55 | (1 << 10));
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR with the T900 learning book and settings"]
    fn t900_morning_lesson_wakes_from_power_off_and_rearms() {
        use soc::rtc::*;
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut machine = Machine::new_t900(crate::firmware::calibrated_reader(
            &root,
            &crate::model::MODEL_T900,
        ))
        .unwrap();
        // Monday, 07:08 on the firmware calendar. Select the first English
        // book for the weekday 07:10 lesson and save both settings pages.
        let now = 1_798_528_080;
        machine.seed_clock(now);
        let mut pcm = Vec::new();
        for frame in 0..4200 {
            match frame {
                1200 | 1209 => machine.point_key(2, frame == 1200),
                3550 | 3750 => machine.set_key(Key::Power, frame == 3550),
                _ => {}
            }
            for (at, x, y) in [
                (1480, 156, 54),
                (1700, 80, 55),
                (1930, 276, 52),
                (2160, 108, 107),
                (2400, 160, 215),
                (2600, 160, 215),
                (2800, 160, 215),
                (3100, 302, 15),
            ] {
                if frame == at || frame == at + 9 {
                    machine.set_touch(302 + y * 3250 / 220, 3907 - x * 3200 / 300, frame == at);
                }
            }
            machine.run_frame();
            pcm.clear();
            machine.take_audio(&mut pcm);
        }
        assert!(machine.is_powered_off());
        let alarm = machine.bus.read_phys(soc::RTC_BASE + ALARM, 4);
        assert_eq!(alarm, now + 86400 + 120);
        machine.soc.borrow_mut().set_rtc_seconds(alarm - 2);
        for _ in 0..119 {
            machine.run_frame();
        }
        assert!(machine.is_powered_off());
        machine.run_frame();
        assert!(!machine.is_powered_off());
        assert_eq!(
            machine.bus.read_phys(soc::RTC_BASE + SCRATCH, 4),
            0x1234_5670
        );
        pcm.clear();
        for _ in 0..600 {
            machine.run_frame();
            machine.take_audio(&mut pcm);
        }
        assert!(machine.cpu.faults.is_empty() && !machine.cpu.halted);
        assert!(pcm.iter().any(|&s| s != 0));
        assert_eq!(
            machine.bus.read_phys(soc::RTC_BASE + ALARM, 4),
            alarm + 86400
        );
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR with the T800 learning book"]
    fn t800_pronunciation_arms_capture_and_returns_to_audio() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut machine = Machine::new_t800(crate::firmware::calibrated_reader(
            &root,
            &crate::model::MODEL_T800,
        ))
        .unwrap();
        let mut recorded = 0;
        let mut resumed = false;
        let mut pcm = Vec::new();
        for frame in 0..3400 {
            match frame {
                1200 => machine.point_board(1, 6),
                1400 | 1409 => machine.point_key(12, frame == 1400),
                2700 | 2709 => machine.point_key(0, frame == 2700),
                _ => {}
            }
            machine.run_frame();
            pcm.clear();
            machine.take_audio(&mut pcm);
            if machine.microphone_active() {
                recorded += 1;
                machine.push_microphone(&[1234; 368], 22050);
            } else if recorded > 100 && pcm.iter().any(|&s| s != 0) {
                resumed = true;
            }
        }
        assert!(recorded > 100 && resumed);
        assert!(!machine.cpu.halted && machine.cpu.faults.is_empty());
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR with the T900 firmware and stock AVI and IWF lists"]
    fn t900_media_decoders_produce_audio_and_motion() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        for (name, x, y) in [("AVI", 3, 55), ("IWF", 20, 54)] {
            let mut machine = Machine::new_t900(crate::firmware::calibrated_reader(
                &root,
                &crate::model::MODEL_T900,
            ))
            .unwrap();
            let mut pcm = Vec::new();
            let mut voiced_blocks = 0;
            let mut first = Vec::new();
            let mut audio_seconds = 0.0;
            for frame in 0..1620 {
                // Open the media list from the panel and confirm its first item.
                match frame {
                    1200 | 1209 => machine.point_key(13, frame == 1200),
                    1300 => machine.point_board(x, y),
                    1400 | 1409 => machine.set_touch(
                        302 + 218 * 3250 / 220,
                        3907 - 160 * 3200 / 300,
                        frame == 1400,
                    ),
                    _ => {}
                }
                machine.run_frame();
                assert!(
                    machine.cpu.faults.is_empty(),
                    "{name} frame {frame}: {:?}",
                    machine.cpu.faults
                );
                pcm.clear();
                machine.take_audio(&mut pcm);
                if frame >= 1440 {
                    let (rate, channels) = machine.audio_format();
                    audio_seconds += pcm.len() as f64 / (rate as f64 * channels as f64);
                    if frame % 60 == 59 {
                        let expected = (frame - 1439) as f64 / 60.;
                        assert!(
                            (audio_seconds - expected).abs() < 0.1,
                            "{name}: {audio_seconds} seconds of PCM at {expected}"
                        );
                    }
                }
                if frame >= 1440 && pcm.iter().any(|&sample| sample != 0) {
                    voiced_blocks += 1;
                }
                if frame == 1460 {
                    first = machine.frame().pixels;
                }
            }
            assert!(voiced_blocks >= 3, "{name} decoder did not sustain audio");
            let last = machine.frame();
            let changed = first
                .as_chunks::<2>()
                .0
                .iter()
                .zip(last.pixels.as_chunks::<2>().0)
                .filter(|(a, b)| a != b)
                .count();
            assert!(changed > 1000, "{name} playback did not advance");
        }
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR with the T900 firmware"]
    fn t900_real_firmware_boots_to_a_landscape_splash() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut machine = Machine::new_t900(crate::firmware::calibrated_reader(
            &root,
            &crate::model::MODEL_T900,
        ))
        .unwrap();
        let mut pcm = Vec::new();
        let mut captured = 0usize;
        for frame in 0..60 {
            machine.run_frame();
            if frame == 1 {
                assert_ne!(
                    machine.soc.borrow().dmac.transfers,
                    0,
                    "the boot panel copy must complete"
                );
            }
            pcm.clear();
            machine.take_audio(&mut pcm);
            captured += pcm.len();
        }
        let frame = machine.frame();
        assert_eq!((frame.width(), frame.height()), (320, 240));
        assert!(!frame.is_blank());
        assert!(!machine.cpu.halted);
        assert!(machine.cpu.faults.is_empty(), "{:?}", machine.cpu.faults);
        assert!(captured > 0, "the T900 boot voice must be captured");
        assert_eq!(machine.audio_format(), (22050, 1));

        // Wait for the learning screen, then press 听课文 on the matrix.
        for _ in 60..1200 {
            machine.run_frame();
            pcm.clear();
            machine.take_audio(&mut pcm);
        }
        assert!(pcm.is_empty());
        machine.point_key(0x0a, true);
        let mut last = None;
        let mut voiced = 0;
        let mut instructions = 0;
        for frame in 0..180 {
            if frame == 9 {
                machine.point_key(0x0a, false);
            }
            let before = machine.cpu.instructions;
            machine.run_frame();
            pcm.clear();
            machine.take_audio(&mut pcm);
            if last.is_some() {
                instructions += machine.cpu.instructions - before;
            }
            if !pcm.is_empty() {
                assert_eq!(machine.audio_format(), (22050, 1));
                if let Some(previous) = last {
                    assert!(frame - previous <= 2, "gap between {previous} and {frame}");
                } else {
                    assert!(frame < 10, "speech started late at frame {frame}");
                }
                last = Some(frame);
                voiced += pcm.iter().filter(|&&sample| sample != 0).count();
            }
        }
        assert!(
            voiced > 40000,
            "expected continuous speech, got {voiced} samples"
        );
        assert!(instructions < 180_000_000, "bitmap work starved playback");

        // Tap the record button after the prompt and wait for capture DMA.
        for frame in 1380..1540 {
            if frame == 1420 || frame == 1429 {
                machine.set_touch(
                    302 + 210 * 3250 / 220,
                    3907 - 47 * 3200 / 300,
                    frame == 1420,
                );
            }
            machine.run_frame();
        }
        assert!(
            machine.microphone_active(),
            "the recording button must arm RX DMA"
        );
        // Record a square wave, then tap Play and check its frequency.
        let input = std::array::from_fn::<_, 368, _>(|x| if x % 48 < 24 { 8000 } else { -8000 });
        let mut samples = Vec::new();
        for frame in 1540..2030 {
            if [1750, 1759].contains(&frame) {
                machine.set_touch(
                    302 + 210 * 3250 / 220,
                    3907 - 160 * 3200 / 300,
                    frame == 1750,
                );
            }
            if machine.microphone_active() {
                machine.push_microphone(&input, 22050);
            }
            machine.run_frame();
            pcm.clear();
            machine.take_audio(&mut pcm);
            if (1820..1980).contains(&frame) {
                samples.extend_from_slice(&pcm);
            }
        }
        assert!(!machine.microphone_active() && samples.len() > 30000);
        assert!(samples.iter().any(|&s| s > 1000) && samples.iter().any(|&s| s < -1000));
        let crossings = samples.windows(2).filter(|p| p[0] > 0 && p[1] <= 0).count();
        assert!(
            (950..1450).contains(&crossings),
            "unexpected playback frequency: {crossings} crossings"
        );
        assert!(machine.cpu.faults.is_empty() && !machine.cpu.halted);
    }
}
