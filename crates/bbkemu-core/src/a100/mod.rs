//! The BBK A100 board: a 6502-compatible CPU, the paged bus from
//! [`super::bus`] and the 160x96 panel.

pub mod bus;
pub mod input;
pub mod lcd;

use mos6502::cpu::CPU;
use mos6502::instruction::Nmos6502;
use mos6502::registers::Status;

use crate::a100::bus::{A100Bus, CPU_HZ};
use crate::input::BbkKey;
use crate::lcd::Frame;

/// Cycles in one 60 Hz frame.
pub const FRAME_CYCLES: u64 = (CPU_HZ / 60) as u64;

/// Reset vector entry point used by the A100 firmware.
const RESET_PC: u16 = 0x0350;

type Cpu = CPU<A100Bus, Nmos6502>;

/// A running A100.
pub struct A100 {
    cpu: Cpu,
    frame_count: u64,
}

impl A100 {
    /// Power on with the three firmware images: program ROM, flash and the
    /// initial RAM contents.
    pub fn new(rom: Vec<u8>, flash: Vec<u8>, ram: Vec<u8>) -> Self {
        let memory = A100Bus::new(rom, flash, ram);
        let mut machine = Self {
            cpu: CPU::new(memory, Nmos6502),
            frame_count: 0,
        };
        machine.reset();
        machine
    }

    /// Reset the CPU and the bank controller to their power-on state.
    pub fn reset(&mut self) {
        self.cpu.memory.reset_banks();
        self.cpu.registers.program_counter = RESET_PC;
        self.cpu.registers.stack_pointer.0 = 0xff;
        self.cpu.registers.status = Status::PS_UNUSED;
        self.cpu.registers.accumulator = 0;
        self.cpu.registers.index_x = 0;
        self.cpu.registers.index_y = 0;
        self.cpu.cycles = 0;
        self.frame_count = 0;
    }

    /// The board's memory and I/O.
    pub fn memory(&self) -> &A100Bus {
        &self.cpu.memory
    }

    /// The board's memory and I/O, mutably.
    pub fn memory_mut(&mut self) -> &mut A100Bus {
        &mut self.cpu.memory
    }

    /// The flash chip's current contents.
    pub fn flash(&self) -> &[u8] {
        &self.cpu.memory.flash
    }

    /// Program counter.
    pub fn pc(&self) -> u16 {
        self.cpu.registers.program_counter
    }

    /// Cycles executed since reset.
    pub fn cycles(&self) -> u64 {
        self.cpu.cycles
    }

    /// Frames completed.
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Press a key. The reset button resets the board; every other key is
    /// pushed into the firmware's key ring.
    pub fn key_down(&mut self, key: BbkKey) {
        if key == BbkKey::Ce {
            self.reset();
            return;
        }
        if let Some(code) = input::key_code(key) {
            input::push_key(&mut self.cpu.memory.ram, code);
        }
    }

    /// Release a key. The firmware only sees press events.
    pub fn key_up(&mut self) {}

    /// Run one instruction.
    fn step(&mut self) {
        let pc = self.cpu.registers.program_counter;
        self.cpu.memory.y = self.cpu.registers.index_y;
        if let Some(decoded) = self.cpu.fetch_next_and_decode() {
            self.cpu.execute_instruction(decoded);
        } else {
            // Every NMOS 6502 opcode decodes; bail out rather than spin.
            self.cpu.registers.program_counter = pc;
            self.cpu.cycles += 1;
        }
    }

    /// Run until `cycles` more cycles have been executed.
    pub fn run_cycles(&mut self, cycles: u64) {
        let target = self.cpu.cycles + cycles;
        while self.cpu.cycles < target {
            self.step();
        }
    }

    /// Run one 60 Hz frame.
    pub fn run_frame(&mut self) {
        self.run_cycles(FRAME_CYCLES);
        self.frame_count += 1;
    }

    /// Capture the panel as it stands.
    pub fn frame(&mut self) -> Frame {
        lcd::capture(&self.cpu.memory.ram)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::a100::bus::{FLASH_SIZE, RAM_SIZE, ROM_SIZE};

    fn blank_board() -> A100 {
        A100::new(vec![0; ROM_SIZE], vec![0xff; FLASH_SIZE], vec![0; RAM_SIZE])
    }

    #[test]
    fn reset_starts_at_the_firmware_entry_point() {
        let machine = blank_board();
        assert_eq!(machine.pc(), 0x0350);
        assert_eq!(machine.cycles(), 0);
        assert_eq!(machine.frame_count(), 0);
    }

    #[test]
    fn a_key_press_lands_in_the_firmware_ring() {
        let mut machine = blank_board();
        machine.key_down(BbkKey::Y);
        assert_eq!(machine.memory().ram[0x2008], 0x15);
        assert_eq!(machine.memory().ram[0x2003], 1);
    }

    #[test]
    fn the_reset_button_restarts_the_board() {
        let mut machine = blank_board();
        machine.run_cycles(100);
        machine.key_down(BbkKey::Ce);
        assert_eq!(machine.pc(), 0x0350);
        assert_eq!(machine.cycles(), 0);
    }
}
