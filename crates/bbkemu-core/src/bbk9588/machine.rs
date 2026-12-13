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
use super::bus::Bus;
use super::cpu::Cpu;
use super::nand::{Nand, NAND_PAGE, NAND_PAGES_PER_BLOCK};
use super::soc::{self, Soc, SocHandle, SocWindow};

/// Reset PC used by the 9588 boot ROM: the first instruction of the first-stage
/// loader lives at offset 4 (offset 0 is the loader header).
pub const RESET_PC: u32 = 0x8000_0004;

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
    (soc::SADC_BASE, 0x1000),
    (soc::EMC_BASE, 0x1000),
    (soc::DMAC_BASE, 0x1000),
    (soc::LCD_BASE, 0x1000),
];

/// A running 9588.
pub struct Machine {
    pub cpu: Cpu,
    pub bus: Bus,
    pub soc: SocHandle,
    /// Number of first-stage bytes installed at physical zero.
    pub loader_size: usize,
    /// Instructions executed since reset.
    pub steps: u64,
}

impl Machine {
    /// Build a machine from a raw NAND image.
    pub fn new(image: Vec<u8>) -> Result<Self, BootError> {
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

        let soc: SocHandle = Rc::new(RefCell::new(Soc::new()));
        for &(base, size) in SOC_WINDOWS {
            bus.map_device(base, size, Box::new(SocWindow::new(base, soc.clone())));
        }
        let nand = Nand::from_owned(image).with_soc(soc.clone());
        bus.map_device(soc::NAND_BASE, 0x2_0000, Box::new(nand));

        Ok(Self {
            cpu: Cpu::new(RESET_PC),
            bus,
            soc,
            loader_size: loader.len(),
            steps: 0,
        })
    }

    /// Run one instruction and advance the peripherals by one CPU cycle.
    pub fn step(&mut self) {
        self.bus.trace_pc = self.cpu.pc;
        self.cpu.step(&mut self.bus);

        self.cpu.cp0.tick();
        self.soc.borrow_mut().advance(1);

        // The INTC is wired to hardware interrupt 2 (Cause.IP2).
        if self.soc.borrow().intc_pending() {
            self.cpu.cp0.set_irq(10);
        } else {
            self.cpu.cp0.clear_irq(10);
        }
        self.steps += 1;
    }

    /// Run at most `steps` instructions, stopping on a halt instruction.
    pub fn run(&mut self, steps: u64) {
        for _ in 0..steps {
            if self.cpu.halted {
                break;
            }
            self.step();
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_state_installs_the_loader_at_physical_zero() {
        let image = boot::tests::synthetic_image();
        let machine = Machine::new(image).expect("machine");
        assert_eq!(machine.cpu.pc, RESET_PC);
        assert_eq!(machine.loader_size, 4096);
    }
}
