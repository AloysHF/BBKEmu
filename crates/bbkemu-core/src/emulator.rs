//! Main emulator orchestrator

use anyhow::Result;

use crate::audio::Audio;
use crate::cheat::CheatEngine;
use crate::cpu::CpuWrapper;
use crate::debug::Debugger;
use crate::gam::GamFile;
use crate::input::{BbkKey, Input};
use crate::lcd::{Lcd, LcdOrientation, LcdTheme};
use crate::memory::Memory;
use crate::model::{BbkModel, MODEL_4980};
use crate::save::SaveState;

/// Main emulator struct
pub struct Emulator {
    /// 6502 CPU (owns memory)
    pub cpu: CpuWrapper,
    /// LCD display
    pub lcd: Lcd,
    /// Input system
    pub input: Input,
    /// Audio system
    pub audio: Audio,
    /// Debugger
    pub debug: Debugger,
    /// Cheat engine
    pub cheat: CheatEngine,
    /// Current model
    model: &'static BbkModel,
    /// LCD display orientation
    lcd_orientation: LcdOrientation,
    /// LCD color theme
    lcd_theme: LcdTheme,
    /// CPU clock rate multiplier (1.0 = normal speed)
    cpu_rate: f32,
    /// Timer clock rate multiplier (1.0 = normal speed)
    timer_rate: f32,
    /// Whether the emulator is running
    running: bool,
    /// Whether the machine is powered on. The ON/OFF key is the power switch
    /// rather than a key-matrix contact, so the firmware never sees it and the
    /// emulator owns the state.
    powered: bool,
    /// Frame counter
    frame_count: u64,
    /// CPU cycles accumulated toward the next 400-cycle timer tick.
    timer_cycle_remainder: u32,
    /// Return points for compiler-runtime far calls handled by HLE.
    hle_far_calls: Vec<HleFarCall>,
    /// Whether a BRK instruction ends the session, as it does for a game that
    /// returns to the shell. The stock firmware uses BRK for its own purposes,
    /// so a firmware boot leaves it to the CPU.
    brk_ends_session: bool,
}

struct HleFarCall {
    return_pc: u16,
    banks: [u32; 4],
}

const HLE_FAR_RETURN: u16 = 0x02F0;

impl Emulator {
    /// Create a new emulator instance
    pub fn new(model: &'static BbkModel) -> Self {
        let audio = Audio::new(44100);
        let memory = Memory::new();
        let cpu = CpuWrapper::new(memory);

        Self {
            cpu,
            lcd: Lcd::new(),
            input: Input::new(),
            audio,
            debug: Debugger::new(),
            cheat: CheatEngine::new(),
            model,
            lcd_orientation: LcdOrientation::Portrait,
            lcd_theme: LcdTheme::GREY,
            cpu_rate: 1.0,
            timer_rate: 1.0,
            running: false,
            powered: true,
            frame_count: 0,
            timer_cycle_remainder: 0,
            hle_far_calls: Vec::new(),
            brk_ends_session: true,
        }
    }

    /// Create emulator with default model (A4980)
    pub fn new_default() -> Self {
        Self::new(&MODEL_4980)
    }
}

impl Default for Emulator {
    fn default() -> Self {
        Self::new(&MODEL_4980)
    }
}

impl Emulator {
    /// Load a GAM file
    pub fn load_gam(&mut self, data: &[u8]) -> Result<()> {
        let gam = GamFile::parse(data)?;
        log::info!(
            "Loading game: {} (entry: 0x{:04X})",
            gam.name(),
            gam.entry_point
        );

        // Initialize memory and run OS init
        self.audio.stop();
        self.cpu.memory_mut().init();
        self.cpu.reset();
        self.run_os_init();

        // A direct GAM launch skips the desktop's calendar setup. Day zero
        // makes the firmware's month loop underflow. Use its cold-boot date.
        let ram = &mut self.cpu.memory_mut().ram;
        let (year, day): (u16, u16) = if self.model.id == "4988" {
            (2004, 275)
        } else {
            (2003, 60)
        };
        ram[0x2b04..0x2b06].copy_from_slice(&year.to_le_bytes());
        ram[crate::memory::registers::RTCHR as usize] = 12;
        let rtc_day = crate::memory::registers::RTCDAYL as usize;
        ram[rtc_day..rtc_day + 2].copy_from_slice(&day.to_le_bytes());

        // Keep the battery prefix outside the guest file system.
        self.cpu.memory_mut().game_flash = true;
        self.brk_ends_session = true;
        let flash_base = crate::memory::flash_index(0, true) as usize;
        let flash_offset = flash_base + 0xD000;
        let game_data = &gam.data;
        let end = (flash_offset + game_data.len()).min(self.cpu.memory().flash.len());
        self.cpu.memory_mut().flash[flash_offset..end]
            .copy_from_slice(&game_data[..end - flash_offset]);

        // Setup flash headers
        let sys_hdr = [
            0xC0u8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10,
            0x00, 0x2F,
        ];
        let mut gam_hdr = [0u8; 16];
        gam_hdr[0] = 0xD0;
        gam_hdr[1] = 0x00;
        gam_hdr[2..12].copy_from_slice(&gam.info);
        let size = game_data.len();
        gam_hdr[12] = (size & 0xFF) as u8;
        gam_hdr[13] = ((size >> 8) & 0xFF) as u8;
        gam_hdr[14] = ((size >> 16) & 0xFF) as u8;
        gam_hdr[15] = 0x3D;

        self.cpu.memory_mut().flash[flash_base..flash_base + 16].copy_from_slice(&sys_hdr);
        self.cpu.memory_mut().flash[flash_base + 16..flash_base + 32].copy_from_slice(&gam_hdr);

        // Setup bank mappings
        self.cpu.memory_mut().bank_switch.set(0x5, 0x20D);
        self.cpu.memory_mut().bank_switch.set(0x6, 0x20E);
        self.cpu.memory_mut().bank_switch.set(0x7, 0x20F);
        self.cpu.memory_mut().bank_switch.set(0x8, 0x210);

        let data_bank = 0x20D + (gam.data_offset >> 12);
        self.cpu.memory_mut().bank_switch.set(0x9, data_bank);
        self.cpu.memory_mut().bank_switch.set(0xA, data_bank + 1);
        self.cpu.memory_mut().bank_switch.set(0xB, data_bank + 2);
        self.cpu.memory_mut().bank_switch.set(0xC, data_bank + 3);

        // Setup save area (offset differs between models)
        let save_base = if self.model.bank_sys_d == 0x0E88 {
            0x8000 // A4988
        } else {
            0x7000 // A4980 and 5980
        };
        let markers = flash_base + save_base + 0xF8;
        self.cpu.memory_mut().flash[markers..markers + 8]
            .copy_from_slice(&[2, 2, 2, 2, 2, 2, 3, 2]);

        // Set system control
        self.cpu.memory_mut().write(0x2029, 0x0D);
        self.cpu.memory_mut().write(0x202A, 0x02);

        // Push BRK exit handler address onto stack
        let sp = self.cpu.sp();
        self.cpu.memory_mut().ram[0x100 | sp as usize] = 0x02;
        self.cpu.memory_mut().ram[0x100 | sp.wrapping_sub(1) as usize] = 0x60;
        self.cpu.set_sp(sp.wrapping_sub(2));
        self.cpu.set_pc(gam.entry_point);

        // Debug: check what's at the entry point
        let entry_opcode = self.cpu.memory().read(gam.entry_point);
        log::info!(
            "Entry point 0x{:04X} opcode: 0x{:02X}",
            gam.entry_point,
            entry_opcode
        );

        // Debug: check bank mapping
        let bank5 = self.cpu.memory().bank_switch.banks[5];
        log::info!("Bank 5 mapped to: 0x{:04X}", bank5);

        // Debug: check flash content at expected location
        let flash_offset = flash_offset + gam.entry_point.wrapping_sub(0x5000) as usize;
        if flash_offset < self.cpu.memory().flash.len() {
            log::info!(
                "Flash[0x{:04X}] = 0x{:02X}",
                flash_offset,
                self.cpu.memory().flash[flash_offset]
            );
        }

        // Debug: check physical address translation
        let paddr = self.cpu.memory().bank_switch.translate(gam.entry_point);
        log::info!(
            "Physical address for 0x{:04X}: 0x{:08X}",
            gam.entry_point,
            paddr
        );

        // Debug: check read_physical
        let read_result = self.cpu.memory().read_physical(paddr);
        log::info!("read_physical(0x{:08X}) = 0x{:02X}", paddr, read_result);

        self.running = true;
        log::info!(
            "Game loaded, starting execution at 0x{:04X}",
            gam.entry_point
        );

        Ok(())
    }

    /// Install the selected model's ROMs without copying the dictionary data.
    pub fn load_firmware(&mut self, firmware: crate::firmware::Firmware) {
        self.load_rom_8(&firmware.font);
        self.load_rom_e(&firmware.os);
        self.cpu.memory_mut().rom_4 = firmware.dictionary;
        self.cpu.memory_mut().speech_rom = firmware.speech_rom;
        self.audio.speech = firmware.speech_bank.and_then(|path| {
            crate::audio::speech::Bank::open(&path)
                .map_err(|e| log::warn!("Cannot open {}: {e}", path.display()))
                .ok()
        });
    }

    /// Load font ROM (8.BIN) - optional
    pub fn load_rom_8(&mut self, data: &[u8]) {
        self.cpu.memory_mut().load_rom_8(data);
        log::info!("Font ROM loaded ({} bytes)", data.len());
    }

    /// Load OS ROM (E.BIN) - optional, for LLE fallback
    pub fn load_rom_e(&mut self, data: &[u8]) {
        self.cpu.memory_mut().load_rom_e(data);
        log::info!("OS ROM loaded ({} bytes)", data.len());
    }

    /// Run OS initialization sequence
    /// This runs the OS code at 0x350 until _MTCT register becomes 0xFE
    pub fn run_os_init(&mut self) {
        log::info!("Running OS initialization...");

        // Set PC to OS entry point
        self.cpu.set_pc(0x350);

        // Run until _MTCT becomes 0xFE
        let mut max_cycles = 10_000_000; // Safety limit
        while max_cycles > 0 {
            let cycles = self.cpu.step();
            max_cycles -= cycles as i64;

            // Check if OS init is complete
            let mtct = self.cpu.memory().ram[0x22B]; // _MTCT register
            if mtct == 0xFE {
                log::info!("OS initialization complete");
                return;
            }
        }

        log::warn!("OS initialization timed out");
    }

    /// Boot the stock firmware with no game card inserted.
    ///
    /// This is the same reset the game loader performs, minus the jump into a
    /// game: the CPU is reset, the OS initialisation runs, and execution is
    /// left wherever the firmware parked it — its own idle loop, i.e. the
    /// dictionary UI.
    ///
    /// `flash` is the contents of the 2 MiB chip: pass the image kept from the
    /// last session to resume the dictionary, or `None` for a factory-blank
    /// chip. The firmware formats a blank chip itself before showing its menu.
    pub fn boot(&mut self, flash: Option<&[u8]>) {
        self.cpu.memory_mut().game_flash = false;
        match flash {
            Some(image) => self.load_flash(image),
            None => self.erase_flash(),
        }
        self.audio.stop();
        self.cpu.memory_mut().init();
        self.cpu.reset();
        self.run_os_init();
        // The firmware uses BRK for its own purposes; a game's BRK means it
        // wants to go back to the shell, which is not what a dictionary page
        // is asking for.
        self.brk_ends_session = false;
        self.running = true;
        log::info!("Firmware booted, PC=0x{:04X}", self.cpu.pc());
    }

    /// The 2 MiB flash image: system header, dictionary data and save area.
    pub fn flash(&self) -> &[u8] {
        &self.cpu.memory().flash
    }

    /// Replace the flash contents, keeping the chip's size.
    pub fn load_flash(&mut self, image: &[u8]) {
        let flash = &mut self.cpu.memory_mut().flash;
        let len = image.len().min(flash.len());
        flash[..len].copy_from_slice(&image[..len]);
    }

    /// Put the flash chip into its erased state, as it comes from the factory.
    pub fn erase_flash(&mut self) {
        self.cpu.memory_mut().flash.fill(0xFF);
    }

    /// Run one frame (~16.67ms at 60fps)
    pub fn run_frame(&mut self) {
        // A powered-off machine executes nothing. The RTC keeps its own
        // crystal, so the clock still advances while the rest is frozen.
        if !self.powered {
            self.frame_count += 1;
            if self.frame_count.is_multiple_of(60) {
                self.cpu.memory_mut().update_rtc();
            }
            return;
        }

        // Apply cheats at the start of each frame
        if self.cheat.has_active_cheats() {
            let memory = self.cpu.memory_mut();
            self.cheat
                .apply_mapped(&mut memory.ram, &mut memory.flash, memory.game_flash);
        }

        // BBK runs at 4MHz, 60fps = 66666.67 cycles per frame
        // Apply CPU rate multiplier
        let cycles_per_frame = (4_000_000.0 / 60.0 * self.cpu_rate) as u32;
        let mut cycles_run = 0u32;

        // Calculate timer step based on timer rate
        // Timer ticks every 400 CPU cycles at normal speed
        let timer_step = (400.0 / self.timer_rate) as u32;

        while cycles_run < cycles_per_frame && self.running {
            let halted = self.cpu.memory().ram[0x200] & 0x08 != 0;
            let cycles = if halted { 400 } else { self.step() };
            cycles_run += cycles;
            self.timer_cycle_remainder += cycles;
            let ticks = self.timer_cycle_remainder / timer_step;
            if ticks > 0 {
                self.cpu.memory_mut().update_timers(ticks);
                self.timer_cycle_remainder %= timer_step;
            }
        }

        // Update RTC once per second (every 60 frames)
        if self.frame_count.is_multiple_of(60) {
            self.cpu.memory_mut().update_rtc();
        }

        self.frame_count += 1;
    }

    /// Execute a single CPU step
    fn step(&mut self) -> u32 {
        let pc = self.cpu.pc();

        if pc == HLE_FAR_RETURN {
            if let Some(call) = self.hle_far_calls.pop() {
                for (index, bank) in call.banks.into_iter().enumerate() {
                    self.cpu.memory_mut().bank_switch.set(5 + index as u8, bank);
                }
                self.cpu.set_pc(call.return_pc);
                return 1;
            }
        }

        // Check for breakpoint
        if self.debug.has_breakpoint(pc) {
            log::info!("Breakpoint hit at 0x{:04X}", pc);
            self.debug.set_stepping(true);
        }

        // Check for BRK instruction (game exit)
        let opcode = self.cpu.memory().read(pc);
        if opcode == 0x00 && self.brk_ends_session {
            // Log the return address on stack for debugging
            let sp = self.cpu.sp();
            let ret_lo = self.cpu.memory().read(0x100 | (sp.wrapping_add(1) as u16));
            let ret_hi = self.cpu.memory().read(0x100 | (sp.wrapping_add(2) as u16));
            let ret_addr = ret_lo as u16 | (ret_hi as u16) << 8;
            log::info!(
                "BRK at 0x{:04X} SP=0x{:02X} ret=0x{:04X}, game exiting",
                pc,
                sp,
                ret_addr
            );
            self.running = false;
            return 1;
        }

        // Check for JSR instruction - potential syscall
        if opcode == 0x20 {
            let target = self.cpu.memory().read16(pc + 1);
            if target >= 0xD000 {
                log::info!(
                    "OS call caller=0x{pc:04X} target=0x{target:04X} A={:02X} X={:02X} Y={:02X}",
                    self.cpu.a(),
                    self.cpu.x(),
                    self.cpu.y()
                );
            }

            // Other JSR calls execute normally
        }

        // Execute the instruction normally
        let cycles = self.cpu.step();

        // Handle interrupts
        self.handle_interrupts();

        cycles
    }

    fn handle_interrupts(&mut self) {
        let isr = self.cpu.memory().ram[0x04]; // ISR register
        let ier = self.cpu.memory().ram[0x23A]; // IER register
        let tisr = self.cpu.memory().ram[0x05]; // TISR register
        let tier = self.cpu.memory().ram[0x23B]; // TIER register
        let status = self.cpu.status();

        // Check if interrupts are disabled
        if status & 0x04 != 0 {
            return;
        }

        // 1. Keyboard interrupt (PI) — highest priority
        if (isr & 0x80) != 0 && (ier & 0x80) != 0 {
            self.cpu.memory_mut().ram[0x04] &= 0x7F; // Clear PI flag
            return;
        }

        // 2. Alarm interrupt (ALM)
        if (isr & 0x01) != 0 && (ier & 0x01) != 0 {
            self.trigger_interrupt(0x13); // ALM
            return;
        }

        // 3. Counter interrupt (CT)
        if (isr & 0x02) != 0 && (ier & 0x02) != 0 {
            self.trigger_interrupt(0x12); // CT
            return;
        }

        // 4. Main timer (MT)
        if (tisr & 0x20) != 0 && (tier & 0x20) != 0 {
            self.trigger_interrupt(0x11); // MT
            return;
        }

        // 5. General timer high (GTH)
        if (tisr & 0x80) != 0 && (tier & 0x80) != 0 {
            self.trigger_interrupt(0x10); // GTH
            return;
        }

        // 6. General timer low (GTL)
        if (tisr & 0x40) != 0 && (tier & 0x40) != 0 {
            self.trigger_interrupt(0x0F); // GTL
            return;
        }

        // 7. Software timer 1 (ST1) — inline counter handling
        if (tisr & 0x01) != 0 && (tier & 0x01) != 0 {
            let ram = &mut self.cpu.memory_mut().ram;
            ram[0x05] &= 0xFE;
            ram[0x2018] = ram[0x2018].wrapping_add(1);
            if ram[0x2018] >= ram[0x2019] {
                ram[0x201E] |= 0x01;
                ram[0x2018] = 0;
            }
            return;
        }

        // 8-10. Software timers 2-4 (ST2-ST4)
        if (tisr & 0x02) != 0 && (tier & 0x02) != 0 {
            self.trigger_interrupt(0x04); // ST2
            return;
        }
        if (tisr & 0x04) != 0 && (tier & 0x04) != 0 {
            self.trigger_interrupt(0x05); // ST3
            return;
        }
        if (tisr & 0x08) != 0 && (tier & 0x08) != 0 {
            self.trigger_interrupt(0x06); // ST4
        }
    }

    /// Trigger an interrupt
    fn trigger_interrupt(&mut self, vector_idx: u8) {
        // Push PC and status to stack
        let pc = self.cpu.pc();
        let status = self.cpu.status();
        let sp = self.cpu.sp();

        // Write to stack
        self.cpu.memory_mut().ram[0x100 | sp as usize] = (pc >> 8) as u8;
        self.cpu.memory_mut().ram[0x100 | sp.wrapping_sub(1) as usize] = (pc & 0xFF) as u8;
        self.cpu.memory_mut().ram[0x100 | sp.wrapping_sub(2) as usize] = status;
        self.cpu.set_sp(sp.wrapping_sub(3));

        // Each vector slot contains an executable ROM jump stub.
        self.cpu.set_pc(0x0300 + (vector_idx as u16) * 4);
        // Take the interrupt the way the hardware does: with interrupts
        // disabled until the handler returns. Without this the handler is
        // pre-empted at its first instruction and the pending flag it clears
        // is injected again forever.
        self.cpu.disable_interrupts();
    }

    /// Handle key down event
    pub fn key_down(&mut self, key: BbkKey) {
        // The ON/OFF key is wired to the power switch, not to the key matrix:
        // the firmware never receives it, so it must not reach the registers.
        if key == BbkKey::OnOff {
            self.toggle_power();
            return;
        }

        // A powered-off machine does not scan the key matrix.
        if !self.powered {
            return;
        }

        let code = key as u8;
        let ram = &mut self.cpu.memory_mut().ram;

        // The keyboard is a hardware controller with its own interrupt
        // handler. The OS handler (E.BIN 0x9E687) does exactly this:
        //
        //   LDA $24E / AND #$80      ; wait for the "key latched" bit
        //   AND #$3F / STA $24E      ; take the code, clear the latch
        //   LDY $2003                ; write cursor
        //   STA ($2F),Y              ; buffer[$2003] = code
        //   INC $2003 / AND #$0F     ; advance, 16 entries
        //   ORA $2021 #$01           ; raise "a key is waiting"
        //
        // Interrupts are not dispatched by the CPU core, so the handler never
        // runs and the emulator performs its effect directly. Doing it the
        // cheap way — reset both cursors and drop the code in the last slot —
        // overwrote keys the firmware had not read yet (a six-key burst lost
        // two of them) and dropped every key outright whenever the OS had
        // interrupts masked in IER.

        // Latch the code for code paths that poll the register instead of the
        // buffer. Bit 7 marks "a key is present".
        ram[0x24E] = code | 0x80;

        // Push onto the 16-entry ring buffer at 0x2008.
        let write = ram[0x2003] & 0x0F;
        let next = (write + 1) & 0x0F;
        if next != ram[0x2004] & 0x0F {
            ram[0x2008 + write as usize] = code & 0x3F;
            ram[0x2003] = next;
            ram[0x2021] |= 0x01;
        }

        // Raise the keyboard interrupt and wake a halted CPU.
        ram[0x04] |= 0x80;
        ram[0x200] &= 0xF7;

        self.input.key_down(key, self.frame_count * 16);
    }

    /// Handle key up event
    pub fn key_up(&mut self) {
        self.cpu.memory_mut().ram[0x24E] = 0;
        self.input.key_up();
    }

    /// Get the LCD framebuffer
    pub fn get_framebuffer(&self) -> &[bool; 159 * 96] {
        // TODO: Return actual framebuffer from RAM
        static FB: [bool; 159 * 96] = [false; 159 * 96];
        &FB
    }

    /// Set LCD display orientation
    pub fn set_lcd_orientation(&mut self, orientation: LcdOrientation) {
        self.lcd_orientation = orientation;
    }

    /// Get LCD display orientation
    pub fn lcd_orientation(&self) -> LcdOrientation {
        self.lcd_orientation
    }

    /// Set LCD color theme
    pub fn set_lcd_theme(&mut self, theme: LcdTheme) {
        self.lcd_theme = theme;
    }

    /// Get LCD color theme
    pub fn lcd_theme(&self) -> &LcdTheme {
        &self.lcd_theme
    }

    /// Get the display width considering orientation
    pub fn display_width(&self) -> usize {
        self.lcd_orientation.width()
    }

    /// Get the display height considering orientation
    pub fn display_height(&self) -> usize {
        self.lcd_orientation.height()
    }

    /// Set CPU clock rate multiplier
    pub fn set_cpu_rate(&mut self, rate: f32) {
        self.cpu_rate = rate.clamp(0.25, 8.0);
    }

    /// Get CPU clock rate multiplier
    pub fn cpu_rate(&self) -> f32 {
        self.cpu_rate
    }

    /// Set timer clock rate multiplier
    pub fn set_timer_rate(&mut self, rate: f32) {
        self.timer_rate = rate.clamp(0.25, 8.0);
    }

    /// Get timer clock rate multiplier
    pub fn timer_rate(&self) -> f32 {
        self.timer_rate
    }

    /// Set minimum key repeat interval in milliseconds
    pub fn set_key_repeat_interval(&mut self, ms: u64) {
        self.input.set_min_repeat_interval(ms);
    }

    /// Get minimum key repeat interval in milliseconds
    pub fn key_repeat_interval(&self) -> u64 {
        self.input.min_repeat_interval()
    }

    /// Render LCD to boolean buffer (true = foreground, false = background)
    pub fn render_lcd_buffer(&mut self) -> [bool; 159 * 96] {
        // With the power off the glass holds no charge, so it shows nothing.
        if !self.powered {
            return [false; 159 * 96];
        }

        let mut pixels = [false; 159 * 96];

        self.cpu.memory_mut().ram[0x400] = self.cpu.memory().ram[0x1000];
        let ram = &self.cpu.memory().ram;
        let mut v = 0x400;

        for j in (-30i32..=65).rev() {
            let y = if j >= 0 { j } else { -j + 65 } as usize;
            for i in 1..20 {
                decode_lcd_byte(&mut pixels, y, i * 8, ram[v]);
                v += 1;
            }
            v += 13;
        }

        v = 0x413;
        for j in (-30i32..=64).rev() {
            let y = if j >= 0 { j } else { -j + 65 } as usize;
            decode_lcd_byte(&mut pixels, y, 0, ram[v]);
            v += 32;
        }
        decode_lcd_byte(&mut pixels, 65, 0, ram[0x0ff3]);

        pixels
    }

    /// Render LCD to RGB565 buffer
    pub fn render_lcd(&mut self, buf: &mut [u16], ghosting: bool) {
        let theme = self.lcd_theme;
        let pixels = self.render_lcd_buffer();

        if ghosting {
            self.lcd.render_with_ghosting(buf, &pixels, &theme);
        } else {
            for i in 0..159 * 96 {
                buf[i] = if pixels[i] { theme.fg } else { theme.bg };
            }
        }
    }

    /// Render LCD to RGB565 buffer with orientation support
    pub fn render_lcd_with_orientation(&mut self, buf: &mut [u16], ghosting: bool) {
        let theme = self.lcd_theme;
        let pixels = self.render_lcd_buffer();

        match self.lcd_orientation {
            LcdOrientation::Portrait => {
                if ghosting {
                    self.lcd.render_with_ghosting(buf, &pixels, &theme);
                } else {
                    for i in 0..159 * 96 {
                        buf[i] = if pixels[i] { theme.fg } else { theme.bg };
                    }
                }
            }
            LcdOrientation::Landscape => {
                let mut portrait = [0u16; 159 * 96];
                if ghosting {
                    self.lcd
                        .render_with_ghosting(&mut portrait, &pixels, &theme);
                } else {
                    for i in 0..159 * 96 {
                        portrait[i] = if pixels[i] { theme.fg } else { theme.bg };
                    }
                }
                // Rotate 90 degrees clockwise: portrait[y*159+x] -> buf[x*96+(95-y)]
                for y in 0..96 {
                    for x in 0..159 {
                        buf[x * 96 + (95 - y)] = portrait[y * 159 + x];
                    }
                }
            }
        }
    }

    /// Get current model
    pub fn model(&self) -> &'static BbkModel {
        self.model
    }

    /// Check if emulator is running
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Check whether the machine is powered on
    pub fn is_powered_on(&self) -> bool {
        self.powered
    }

    /// Power the machine on or off
    ///
    /// Powering off freezes the CPU, mutes the speaker and blanks the LCD, but
    /// keeps RAM and flash intact, so powering back on resumes the running game
    /// instead of rebooting it.
    pub fn set_powered(&mut self, powered: bool) {
        if self.powered == powered {
            return;
        }
        self.powered = powered;

        // Either way the key matrix is not being scanned, so drop anything the
        // firmware has not read yet and cancel a pending key interrupt.
        self.input.clear_buffer();
        self.cpu.memory_mut().ram[0x24E] = 0;
        self.cpu.memory_mut().ram[0x04] &= 0x7F;

        if !powered {
            self.audio.stop();
        }
    }

    /// Toggle the power state, returning the new one
    pub fn toggle_power(&mut self) -> bool {
        self.set_powered(!self.powered);
        self.powered
    }

    /// Stop the emulator
    pub fn stop(&mut self) {
        self.running = false;
    }

    /// Get frame count
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Create a save state
    pub fn save_state(&self) -> SaveState {
        SaveState {
            ram: self.cpu.memory().ram.to_vec(),
            flash: self.cpu.memory().flash[..0x14000].to_vec(),
            cpu: crate::save::CpuState {
                pc: self.cpu.pc(),
                sp: self.cpu.sp(),
                a: self.cpu.a(),
                x: self.cpu.x(),
                y: self.cpu.y(),
                status: self.cpu.status(),
                cycles: self.cpu.cycles(),
            },
            bank_switch: crate::save::BankState {
                banks: self.cpu.memory().bank_switch.banks.to_vec(),
                selected: self.cpu.memory().bank_switch.selected(),
            },
            bank_sys_d: self.model.bank_sys_d,
            flash_cmd: self.cpu.memory().flash_cmd(),
            flash_cycles: self.cpu.memory().flash_cycles(),
        }
    }

    /// Load a save state
    pub fn load_save_state(&mut self, state: &SaveState) -> Result<()> {
        self.cpu.memory_mut().ram.copy_from_slice(&state.ram);
        let len = state.flash.len().min(self.cpu.memory().flash.len());
        self.cpu.memory_mut().flash[..len].copy_from_slice(&state.flash[..len]);
        self.cpu.set_pc(state.cpu.pc);
        self.cpu.set_sp(state.cpu.sp);
        self.cpu
            .memory_mut()
            .set_flash_state(state.flash_cmd, state.flash_cycles);
        Ok(())
    }

    /// Get debugger
    pub fn debugger(&mut self) -> &mut Debugger {
        &mut self.debug
    }
}

fn decode_lcd_byte(pixels: &mut [bool; 159 * 96], y: usize, x: usize, byte: u8) {
    for bit in 0..8 {
        if x + bit < 159 {
            pixels[y * 159 + x + bit] = byte & (1 << (7 - bit)) != 0;
        }
    }
}

#[cfg(test)]
mod firmware_tests {
    use super::*;

    fn with_reset_stub(model: &'static BbkModel) -> Emulator {
        let mut emu = Emulator::new(model);
        // Signal completion of OS initialization with LDA #$FE / STA $022B.
        let mut os = vec![0; crate::memory::ROME_SIZE];
        os[0x1fff50..0x1fff55].copy_from_slice(&[0xa9, 0xfe, 0x8d, 0x2b, 0x02]);
        emu.load_rom_e(&os);
        emu
    }

    #[test]
    fn gam_save_markers_do_not_overwrite_game_code() {
        for model in [
            &MODEL_4980,
            &crate::model::MODEL_4988,
            &crate::model::MODEL_5980,
        ] {
            let mut emu = with_reset_stub(model);
            let mut game = vec![0xea; 0x4000];
            game[0x40..0x46].copy_from_slice(&[0x46, 0x50, 0, 0, 0, 0]);
            emu.load_gam(&game).unwrap();
            let mem = emu.cpu.memory();
            for (offset, &byte) in game.iter().enumerate() {
                assert_eq!(
                    mem.read(0x5000 + offset as u16),
                    byte,
                    "{} at {offset:#x}",
                    model.id
                );
            }
            let marker = if model.id == "4988" {
                0x2080fe
            } else {
                0x2070fe
            };
            assert_eq!(mem.read_physical(marker), 3);
            assert_eq!(mem.read_physical(0x200010), 0xd0);
            assert_eq!(mem.read_physical(0x3f8000), 0xff);
            emu.cheat.add_cheat("20F0F842").unwrap();
            emu.cpu.set_pc(0x0261);
            emu.run_frame();
            assert_eq!(emu.cpu.memory().read(0x70f8), 0x42);
        }
    }

    #[test]
    fn gam_starts_with_the_firmware_calendar_date() {
        for (model, year, day) in [
            (&MODEL_4980, 2003, 60),
            (&crate::model::MODEL_4988, 2004, 275),
            (&crate::model::MODEL_5980, 2003, 60),
        ] {
            let mut emu = with_reset_stub(model);
            emu.load_gam(&[0; 0x46]).unwrap();
            let mem = emu.cpu.memory();
            assert_eq!(mem.read16(0x2b04), year);
            assert_eq!(mem.read16(crate::memory::registers::RTCDAYL), day);
        }
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR with all three A-series firmware sets"]
    fn boot_a_series_drop_first_eros_piece_without_a_card() {
        use crate::model::{MODEL_4988, MODEL_5980};
        use BbkKey::*;

        fn press(emu: &mut Emulator, key: BbkKey, frames: usize) {
            emu.key_down(key);
            for i in 0..frames {
                if i == 2 {
                    emu.key_up();
                }
                emu.run_frame();
            }
        }

        // The bottom seven rows of the ten-column well exclude the frame and preview.
        fn occupied_pixels(emu: &mut Emulator) -> usize {
            emu.render_lcd_buffer()
                .as_chunks::<159>()
                .0
                .iter()
                .skip(60)
                .take(28)
                .flat_map(|row| &row[60..100])
                .filter(|&&pixel| pixel)
                .count()
        }

        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        for (model, pages) in [(&MODEL_4980, 5), (&MODEL_4988, 9), (&MODEL_5980, 5)] {
            let mut emu = Emulator::new(model);
            emu.load_firmware(crate::firmware::load(&root, model).unwrap());
            emu.boot(None);
            for _ in 0..50 {
                emu.run_frame();
            }
            press(&mut emu, Enter, 182);
            press(&mut emu, Enter, 62);
            if model.id == "4988" {
                // Dismiss the two October holiday notices before the splash.
                press(&mut emu, Enter, 62);
                press(&mut emu, HomeMenu, 62);
            }
            for _ in 0..pages {
                press(&mut emu, PgDn, 30);
            }
            press(&mut emu, Enter, 180);
            press(&mut emu, Enter, 30);
            assert_eq!(occupied_pixels(&mut emu), 0, "{}", model.id);
            press(&mut emu, Down, 30);
            // Each of the four cells has fourteen dark pixels.
            assert_eq!(occupied_pixels(&mut emu), 4 * 14, "{}", model.id);
        }
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR with the 5980 firmware"]
    fn boot_5980_and_look_up_each() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let model = &crate::model::MODEL_5980;
        let mut emu = Emulator::new(model);
        emu.load_firmware(crate::firmware::load(&root, model).unwrap());
        emu.boot(None);
        assert_eq!(
            emu.cpu.memory().bank_switch.banks[0xd],
            u32::from(model.bank_sys_d)
        );
        for _ in 0..45 {
            emu.run_frame();
        }
        // Accept the default memory prompt, dismiss the splash and open Longman.
        for (key, frames) in [
            (BbkKey::Enter, 180),
            (BbkKey::Enter, 40),
            (BbkKey::EcSj, 40),
            (BbkKey::E, 40),
            (BbkKey::A, 40),
            (BbkKey::C, 40),
            (BbkKey::H, 40),
            (BbkKey::Enter, 90),
        ] {
            emu.key_down(key);
            for i in 0..frames {
                emu.run_frame();
                if i == 1 {
                    emu.key_up();
                }
            }
        }
        let ram = emu.cpu.memory().ram();
        assert!(ram.windows(5).any(|w| w == b"each\0"));
        let definition = b"every single one of two or more";
        assert!(ram.windows(definition.len()).any(|w| w == definition));

        // Request pronunciation and verify the actual stream from the external ROM.
        emu.key_down(BbkKey::Spk);
        emu.run_frame();
        emu.key_up();
        for _ in 0..90 {
            emu.run_frame();
        }
        let mem = emu.cpu.memory();
        let data = mem.rom_4.as_ref().unwrap();
        assert_eq!(mem.speech.encoded.len(), 108);
        assert_eq!(mem.speech.encoded, data[0x997fcf..0x997fcf + 108]);
        assert_eq!(mem.read(crate::memory::registers::PB) & 4, 0);
    }
}

#[cfg(test)]
mod lcd_render_tests {
    use super::*;

    #[test]
    fn decodes_most_significant_bit_on_left() {
        let mut pixels = [false; 159 * 96];
        decode_lcd_byte(&mut pixels, 2, 8, 0b1000_0001);
        assert!(pixels[2 * 159 + 8]);
        assert!(pixels[2 * 159 + 15]);
        assert!(!pixels[2 * 159 + 9]);
    }

    #[test]
    fn clips_the_unused_160th_column() {
        let mut pixels = [false; 159 * 96];
        decode_lcd_byte(&mut pixels, 0, 152, 0xff);
        assert_eq!(pixels[..159].iter().filter(|pixel| **pixel).count(), 7);
    }
}

#[cfg(test)]
mod power_tests {
    use super::*;

    #[test]
    fn the_on_off_key_toggles_the_power_state() {
        let mut emu = Emulator::new_default();
        assert!(emu.is_powered_on());

        emu.key_down(BbkKey::OnOff);
        assert!(
            !emu.is_powered_on(),
            "the power key must switch the machine off"
        );

        emu.key_up();
        emu.key_down(BbkKey::OnOff);
        assert!(
            emu.is_powered_on(),
            "pressing it again must switch it back on"
        );
    }

    #[test]
    fn the_power_key_never_reaches_the_key_registers() {
        let mut emu = Emulator::new_default();
        emu.key_down(BbkKey::OnOff);
        assert_eq!(emu.cpu.memory().ram[0x24E], 0);
        assert_eq!(emu.cpu.memory().ram[0x04] & 0x80, 0);
    }

    #[test]
    fn powering_off_freezes_the_cpu_and_blanks_the_screen() {
        let mut emu = Emulator::new_default();
        // Give the LCD RAM a lit byte so the frame is not blank to begin with.
        emu.cpu.memory_mut().ram[0x1000] = 0xFF;
        assert!(emu.render_lcd_buffer().iter().any(|pixel| *pixel));

        emu.set_powered(false);
        assert!(
            emu.render_lcd_buffer().iter().all(|pixel| !pixel),
            "the glass must be blank while the power is off"
        );

        let pc = emu.cpu.pc();
        emu.run_frame();
        assert_eq!(emu.cpu.pc(), pc, "the CPU must not execute while off");

        emu.set_powered(true);
        assert!(
            emu.render_lcd_buffer().iter().any(|pixel| *pixel),
            "the picture must come back when the power returns"
        );
    }

    #[test]
    fn matrix_keys_do_nothing_while_powered_off() {
        let mut emu = Emulator::new_default();
        emu.set_powered(false);

        emu.key_down(BbkKey::Enter);
        assert_eq!(emu.cpu.memory().ram[0x24E], 0);
        assert!(
            !emu.is_powered_on(),
            "a matrix key must not wake the machine"
        );
    }
}

#[cfg(test)]
mod interrupt_tests {
    use super::*;

    /// The vector table holds a `JMP` stub per interrupt, and the vector is
    /// entered through `trigger_interrupt` rather than by the CPU, so the
    /// dispatch has to mask interrupts itself. Without the mask a pending flag
    /// re-enters the stub after every single instruction and the handler never
    /// runs — the firmware's own boot sat in that livelock.
    #[test]
    fn dispatching_an_interrupt_masks_further_ones() {
        let mut emu = Emulator::new_default();
        let sp = emu.cpu.sp();

        emu.trigger_interrupt(0x13);

        assert_eq!(emu.cpu.pc(), 0x0300 + 0x13 * 4, "entry is a vector stub");
        assert_eq!(
            emu.cpu.sp(),
            sp.wrapping_sub(3),
            "pc and status are stacked"
        );
        assert_ne!(
            emu.cpu.status() & 0x04,
            0,
            "the interrupt mask must be set until the handler returns"
        );
    }
}

/// The keyboard model, checked against the OS handler in E.BIN (0x9E687):
/// a key is latched in KEYCODE with bit 7 set and pushed onto the 16-entry
/// ring buffer at 0x2008, and 0x2021 bit 0 announces that a key is waiting.
#[cfg(test)]
mod key_model_tests {
    use super::*;

    /// Pop one key the way the OS routine at 0x9E6CC does.
    fn pop(emu: &mut Emulator) -> Option<u8> {
        let ram = &mut emu.cpu.memory_mut().ram;
        let read = ram[0x2004] & 0x0F;
        if read == ram[0x2003] & 0x0F {
            return None;
        }
        let code = ram[0x2008 + read as usize];
        ram[0x2004] = (read + 1) & 0x0F;
        Some(code)
    }

    #[test]
    fn a_press_lands_in_the_ring_buffer() {
        let mut emu = Emulator::new_default();
        assert_eq!(emu.cpu.memory().ram[0x2003], 0, "buffer starts empty");

        emu.key_down(BbkKey::Key1);

        assert_eq!(
            emu.cpu.memory().ram[0x2003],
            1,
            "the write cursor must advance"
        );
        assert_eq!(
            emu.cpu.memory().ram[0x2008],
            BbkKey::Key1 as u8,
            "the code must be stored at the cursor"
        );
        assert_ne!(
            emu.cpu.memory().ram[0x2021] & 0x01,
            0,
            "the OS gates its key wait on this flag"
        );
        assert_eq!(
            emu.cpu.memory().ram[0x24E],
            (BbkKey::Key1 as u8) | 0x80,
            "KEYCODE must be latched with the present bit"
        );
    }

    #[test]
    fn keys_keep_their_order_when_pressed_faster_than_they_are_read() {
        let mut emu = Emulator::new_default();
        let typed = [BbkKey::Key1, BbkKey::Key2, BbkKey::Key3, BbkKey::Key4];
        for key in typed {
            emu.key_down(key);
        }

        for key in typed {
            assert_eq!(pop(&mut emu), Some(key as u8), "keys must not be lost");
        }
        assert_eq!(pop(&mut emu), None, "the buffer must be empty again");
    }

    #[test]
    fn the_ring_buffer_wraps_at_sixteen_entries() {
        let mut emu = Emulator::new_default();
        // Fill the buffer completely; a full buffer keeps 15 keys, because a
        // cursor that reached the read cursor would look empty.
        for _ in 0..15 {
            emu.key_down(BbkKey::A);
        }
        assert_eq!(emu.cpu.memory().ram[0x2003], 15);

        // The sixteenth press has nowhere to go and must be dropped rather
        // than overwrite a key that is still waiting.
        emu.key_down(BbkKey::Enter);
        assert_eq!(emu.cpu.memory().ram[0x2003], 15);
        assert_eq!(
            emu.cpu.memory().ram[0x2017],
            0,
            "the slot before the write cursor must stay untouched"
        );
        for _ in 0..15 {
            assert_eq!(pop(&mut emu), Some(BbkKey::A as u8));
        }
        assert_eq!(pop(&mut emu), None);
    }

    #[test]
    fn a_key_is_delivered_even_when_the_os_interrupt_is_disabled() {
        // The keyboard controller is independent of the interrupt enable
        // register; gating the push on IER bit 7 silently dropped every key
        // whenever the OS had interrupts masked.
        let mut emu = Emulator::new_default();
        emu.cpu.memory_mut().ram[0x23A] &= 0x7F;

        emu.key_down(BbkKey::Up);

        assert_eq!(pop(&mut emu), Some(BbkKey::Up as u8));
    }

    #[test]
    fn releasing_a_key_clears_the_latch_but_not_the_queue() {
        let mut emu = Emulator::new_default();
        emu.key_down(BbkKey::Q);
        emu.key_up();

        assert_eq!(emu.cpu.memory().ram[0x24E], 0, "the latch must clear");
        assert_eq!(
            pop(&mut emu),
            Some(BbkKey::Q as u8),
            "a key pressed and released before the next frame must survive"
        );
    }
}
