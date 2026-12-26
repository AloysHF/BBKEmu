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
const T900_KERNEL: (usize, u32) = (6_757_888, 0xbc4d_acbf);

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
];

/// Entry point of the linked T800/T900 OS kernel (`sec0_kernel.bin`).
pub const POINTREAD_ENTRY: u32 = 0x8000_4000;
/// Size and CRC-32 of the supported T800 kernel build.
const T800_KERNEL: (usize, u32) = (6_446_592, 0x0438_3748);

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
            return Err("Expected the JZ4740 version of C100.bin for 9688".into());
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
        }
    }

    /// Run one instruction and advance the peripherals by one CPU cycle.
    pub fn step(&mut self) {
        self.bus.trace_pc = self.cpu.pc;
        if let Some(hook) = self.hook_at(self.cpu.pc) {
            let extra = self.call_hook(hook);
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
        if let Some(job) = job {
            self.run_dma(job);
        }
        if self.soc.borrow().lcd.wants_fetch() {
            self.serve_lcd_descriptor();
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
                // Copy through a temporary buffer so overlapping or
                // unaligned ranges behave like the real engine's units.
                let mut scratch = vec![0u8; bytes];
                for (index, byte) in scratch.iter_mut().enumerate() {
                    *byte = self.read_phys_byte(job.source.wrapping_add(index as u32));
                }
                for (index, byte) in scratch.iter().enumerate() {
                    self.write_phys_byte(job.target.wrapping_add(index as u32), *byte);
                }
            }
            DmaKind::MscRead => {
                // No medium is inserted, so a card read yields zeros.
                for index in 0..bytes as u32 {
                    self.write_phys_byte(job.target.wrapping_add(index), 0);
                }
            }
            DmaKind::MscWrite => {}
            DmaKind::AudioTx => {
                self.soc.borrow_mut().schedule_audio_dma(job);
                return;
            }
            DmaKind::AudioRx => {
                for index in 0..bytes as u32 {
                    self.write_phys_byte(job.target.wrapping_add(index), 0);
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
        let mut used = 0;
        while used < limit {
            self.bus.trace_pc = self.cpu.pc;
            if let Some(hook) = self.hook_at(self.cpu.pc) {
                let extra = self.call_hook(hook);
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

    /// Run one 60 Hz panel interval, including any idle clocks.
    pub fn run_frame(&mut self) {
        let cycles = self.soc.borrow().board.frame_cycles();
        self.run(cycles);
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
    #[ignore = "requires BBKEMU_SYSTEM_DIR with the T800 firmware"]
    fn t800_real_firmware_boots_and_animates_the_splash() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut machine = Machine::new_t800(
            crate::firmware::load_pointread(&root, &crate::model::MODEL_T800, None).unwrap(),
        )
        .unwrap();
        for _ in 0..30 {
            machine.run_frame();
        }
        let first = machine.frame();
        assert!(!first.is_blank());
        assert!(!machine.cpu.halted);
        assert!(machine.cpu.faults.is_empty(), "{:?}", machine.cpu.faults);
        for _ in 0..20 {
            machine.run_frame();
        }
        let second = machine.frame();
        assert_ne!(first.pixels, second.pixels, "the boot animation advances");
        assert!(!machine.cpu.halted);
        assert!(machine.cpu.faults.is_empty(), "{:?}", machine.cpu.faults);
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR with the T900 firmware"]
    fn t900_real_firmware_boots_to_a_landscape_splash() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut machine = Machine::new_t900(
            crate::firmware::load_pointread(&root, &crate::model::MODEL_T900, None).unwrap(),
        )
        .unwrap();
        for _ in 0..30 {
            machine.run_frame();
        }
        let frame = machine.frame();
        assert_eq!((frame.width(), frame.height()), (320, 240));
        assert!(!frame.is_blank());
        assert!(!machine.cpu.halted);
        assert!(machine.cpu.faults.is_empty(), "{:?}", machine.cpu.faults);
    }
}
