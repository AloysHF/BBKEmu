//! The BBK 7980 board: a 65C02, the bus from [`super::bus`], the NAND chip and
//! the 240x120 panel.

use mos6502::cpu::{WaitState, CPU};
use mos6502::instruction::Mos65C02;

use crate::bbk7980::bus::{Memory7980, CPU_HZ};
use crate::bbk7980::lcd;
use crate::lcd::Frame;

/// Cycles in one 60 Hz frame.
pub const FRAME_CYCLES: u64 = (CPU_HZ / 60) as u64;

/// The 7980 runs a 65C02 that understands both extension sets: its idle loops
/// are `WAI` (WDC low-power) and its text and bit-map helpers use the Rockwell
/// bit instructions `RMB`/`SMB`/`BBR`/`BBS`.
type Cpu = CPU<Memory7980, Mos65C02<true, true>>;

/// A running 7980.
pub struct Bbk7980 {
    cpu: Cpu,
    frame_count: u64,
    /// Cycles already run towards the next whole frame; 4 MHz does not divide
    /// into 60 exactly, so the remainder is carried.
    frame_remainder: u64,
    irq_count: u64,
}

impl Bbk7980 {
    /// Power on with `nor` as the firmware and, optionally, an existing NAND
    /// image.
    pub fn new(nor: &[u8], nand: Option<&[u8]>) -> Self {
        let memory = Memory7980::new(nor, nand);
        let mut cpu = CPU::new(memory, Mos65C02::<true, true>);
        cpu.reset();
        Self {
            cpu,
            frame_count: 0,
            frame_remainder: 0,
            irq_count: 0,
        }
    }

    /// Reset the CPU, which re-reads the reset vector through the program
    /// window.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.frame_count = 0;
        self.frame_remainder = 0;
        self.irq_count = 0;
    }

    /// The board's memory and I/O.
    pub fn memory(&self) -> &Memory7980 {
        &self.cpu.memory
    }

    /// The board's memory and I/O, mutably.
    pub fn memory_mut(&mut self) -> &mut Memory7980 {
        &mut self.cpu.memory
    }

    /// Program counter.
    pub fn pc(&self) -> u16 {
        self.cpu.registers.program_counter
    }

    /// Accumulator.
    pub fn a(&self) -> u8 {
        self.cpu.registers.accumulator
    }

    /// X index.
    pub fn x(&self) -> u8 {
        self.cpu.registers.index_x
    }

    /// Y index.
    pub fn y(&self) -> u8 {
        self.cpu.registers.index_y
    }

    /// Stack pointer.
    pub fn sp(&self) -> u8 {
        self.cpu.registers.stack_pointer.0
    }

    /// The opcode the program counter points at, read through the program
    /// window. Used by the tracing examples and by tests.
    pub fn opcode(&self) -> u8 {
        self.cpu
            .memory
            .peek_code(self.cpu.registers.program_counter)
    }

    /// Processor status bits.
    pub fn status(&self) -> u8 {
        self.cpu.registers.status.bits()
    }

    /// Cycles executed since power-on.
    pub fn cycles(&self) -> u64 {
        self.cpu.cycles
    }

    /// Frames completed.
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Interrupts serviced since power-on.
    pub fn irq_count(&self) -> u64 {
        self.irq_count
    }

    /// Whether the CPU has executed `WAI` and is waiting for an interrupt.
    pub fn is_waiting(&self) -> bool {
        self.cpu.wait_state() == WaitState::WaitingForInterrupt
    }

    /// Whether the CPU has executed `STP` and will stay halted until reset.
    pub fn is_stopped(&self) -> bool {
        self.cpu.wait_state() == WaitState::WaitingForReset
    }

    /// Press a key-matrix contact.
    pub fn key_down(&mut self, row: usize, column: usize) {
        self.cpu.memory.set_key(row, column, true);
    }

    /// Release a key-matrix contact.
    pub fn key_up(&mut self, row: usize, column: usize) {
        self.cpu.memory.set_key(row, column, false);
    }

    /// Capture the panel as it stands.
    pub fn capture(&mut self) -> Frame {
        lcd::capture(&mut self.cpu.memory)
    }

    /// Mix one block of the board's tone output at 44.1 kHz mono.
    pub fn mix_audio(&mut self, out: &mut [f32]) {
        self.cpu.memory.mix_audio(out);
    }

    /// Run one instruction. Returns the cycles it took.
    pub fn step(&mut self) -> u64 {
        let before = self.cpu.cycles;
        let opcode = self
            .cpu
            .memory
            .peek_code(self.cpu.registers.program_counter);
        let pending = self.cpu.memory.pending_irq();
        self.cpu.single_step();
        if pending.is_some() && self.cpu.memory.pending_irq().is_none() {
            // The level the CPU just serviced has been acknowledged.
            self.irq_count += 1;
        }
        match opcode {
            // BRK enters interrupt service exactly as an interrupt does.
            0x00 => self.cpu.memory.set_irq_service(true),
            // RTI leaves it, so program fetches go back to the PRR bank.
            0x40 => self.cpu.memory.set_irq_service(false),
            _ => {}
        }
        let cycles = self.cpu.cycles - before;
        self.cpu.memory.clocks = self.cpu.cycles;
        self.cpu.memory.tick();
        cycles
    }

    /// Run until `cycles` more cycles have been executed.
    pub fn run_cycles(&mut self, cycles: u64) {
        let target = self.cpu.cycles + cycles;
        while self.cpu.cycles < target && !self.is_stopped() {
            self.step();
        }
    }

    /// Run one 60 Hz frame.
    pub fn run_frame(&mut self) {
        let target = self.frame_remainder + FRAME_CYCLES;
        let whole = target;
        self.frame_remainder = 0;
        self.run_cycles(whole);
        self.frame_count += 1;
    }

    /// The interrupt vector the board returns for the highest pending level.
    /// Exposed for tests that drive the bus without a CPU.
    pub fn pending_irq(&self) -> Option<u8> {
        self.cpu.memory.pending_irq()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny program in the NOR image: the reset vector points at code that
    /// stores a value into on-chip RAM and then spins.
    fn firmware(code: &[u8], origin: u16) -> Vec<u8> {
        let mut nor = vec![0xFFu8; 0x8000];
        nor[origin as usize..origin as usize + code.len()].copy_from_slice(code);
        // Bank 1 of the program window is the second 16 KiB half of the NOR.
        let vector = 0x4000 + (origin as usize - 0x4000);
        nor[vector + 0x3FFC] = (origin & 0xFF) as u8;
        nor[vector + 0x3FFD] = (origin >> 8) as u8;
        nor
    }

    #[test]
    fn the_reset_vector_runs_through_the_program_window() {
        // LDA #$42 ; STA $0010 ; JMP $4004
        let code = [0xA9, 0x42, 0x85, 0x10, 0x4C, 0x04, 0x40];
        let board = firmware(&code, 0x4000);
        let mut machine = Bbk7980::new(&board, None);

        machine.run_cycles(100);

        assert_eq!(machine.memory_mut().read(0x0010), 0x42);
        assert_eq!(machine.pc(), 0x4004);
    }

    /// Key contacts reach the firmware through port 0 once the column is
    /// selected, and pressing raises the key interrupt.
    #[test]
    fn a_key_press_pulls_its_row_low_and_raises_the_irq() {
        let mut machine = Bbk7980::new(&firmware(&[0x4C, 0x00, 0x40], 0x4000), None);
        machine.memory_mut().write(0x08, 0x00);
        machine.memory_mut().write(0x01, 0x00);
        machine.memory_mut().write(0x3E, 0x10);
        machine.key_down(1, 2);

        assert_eq!(
            machine.memory_mut().read(0x00) & 0x04,
            0x00,
            "the pressed contact pulls its column low"
        );
        assert_eq!(machine.pending_irq(), Some(4));

        machine.memory_mut().write(0x01, 0xFF);
        assert_eq!(machine.memory_mut().read(0x00) & 0x04, 0x04);
    }

    /// `RMB`/`SMB` are Rockwell bit instructions: two bytes, zero page, and
    /// they leave every register alone. Treating them as the NMOS `RLA`/`SRA`
    /// opcodes that share their encoding corrupts the accumulator and memory,
    /// and the stock firmware relies on them while it draws.
    #[test]
    fn the_bit_instructions_touch_memory_only() {
        // LDA #$FF ; STA $20 ; RMB3 $20 ; JMP $4006
        let clear = [0xA9, 0xFF, 0x85, 0x20, 0x37, 0x20, 0x4C, 0x06, 0x40];
        let mut machine = Bbk7980::new(&firmware(&clear, 0x4000), None);
        machine.run_cycles(40);
        assert_eq!(machine.memory_mut().read(0x0020), 0xF7);
        assert_eq!(machine.a(), 0xFF, "RMB must not touch the accumulator");

        // LDA #$00 ; STA $20 ; SMB1 $20 ; JMP $4006
        let set = [0xA9, 0x00, 0x85, 0x20, 0x97, 0x20, 0x4C, 0x06, 0x40];
        let mut machine = Bbk7980::new(&firmware(&set, 0x4000), None);
        machine.run_cycles(40);
        assert_eq!(machine.memory_mut().read(0x0020), 0x02);
        assert_eq!(machine.a(), 0x00, "SMB must not touch the accumulator");
    }

    /// `WAI` parks the CPU until a pending interrupt is serviced.
    #[test]
    fn wai_waits_and_wakes_on_an_interrupt() {
        // CLI ; WAI ; JMP $4002
        let code = [0x58, 0xCB, 0x4C, 0x02, 0x40];
        let mut machine = Bbk7980::new(&firmware(&code, 0x4000), None);
        machine.run_cycles(20);
        assert!(machine.is_waiting(), "WAI parks the core");
        assert_eq!(machine.pc(), 0x4002, "the idle loop never advances");

        machine.memory_mut().write(0x3E, 0x10);
        machine.key_down(0, 0);
        machine.run_cycles(20);
        assert!(!machine.is_waiting(), "a pending interrupt wakes the core");
        assert!(machine.irq_count() >= 1);
    }
}
