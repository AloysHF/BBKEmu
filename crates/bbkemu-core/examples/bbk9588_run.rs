//! Headless 9588 boot trace: run the real NAND first stage for N instructions
//! and report where it gets stuck, what it prints on UART and which MMIO
//! registers it touches.

use std::collections::BTreeMap;

use bbkemu_core::bbk9588::machine::Machine;

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .expect("usage: bbk9588_run <nand.bin> [steps] [trace]");
    let steps: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(500_000);
    let mode = args.next().unwrap_or_default();
    let trace = mode == "trace";
    let warmup: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);

    let image = std::fs::read(&path).expect("read NAND image");
    eprintln!("NAND image: {} bytes", image.len());
    let mut machine = Machine::new(image).expect("boot ROM decode");
    eprintln!("first-stage loader: {} bytes", machine.loader_size);
    if mode == "pc" {
        for _ in 0..steps.min(120) {
            let pc = machine.cpu.pc;
            machine.step();
            println!(
                "{pc:#010x} -> {:#010x}  a0={:#010x} v1={:#010x}",
                machine.cpu.pc, machine.cpu.gpr[4], machine.cpu.gpr[3]
            );
        }
        return;
    }

    if warmup > 0 {
        machine.run(warmup);
        eprintln!("warmup done at {:#010x}", machine.cpu.pc);
        machine.bus.io_log.clear();
    }
    machine.trace_io(trace);

    let start = std::time::Instant::now();
    machine.run(steps);
    let elapsed = start.elapsed();

    println!("steps:      {}", machine.steps);
    println!("pc:         {:#010x}", machine.cpu.pc);
    println!("instructions: {}", machine.cpu.instructions);
    println!("halted:     {}", machine.cpu.halted);
    println!("status:     {:#010x}", machine.cpu.cp0.status());
    println!("cause:      {:#010x}", machine.cpu.cp0.cause());
    println!("badvaddr:   {:#010x}", machine.cpu.cp0.read(8));
    println!(
        "nand page:  {:#x} column {:#x}",
        machine.soc.borrow().nand_last_page,
        machine.soc.borrow().nand_last_column
    );
    for off in [
        0x1210u32, 0x1214, 0x1218, 0x121c, 0x1220, 0x12d4, 0x12d8, 0x12dc,
    ] {
        let w = u32::from_le_bytes(
            machine.bus.ram[off as usize..off as usize + 4]
                .try_into()
                .unwrap(),
        );
        println!("ram[{off:#06x}] = {w:#010x}");
    }
    println!("elapsed:    {elapsed:?}");

    let mut faults: BTreeMap<u32, usize> = BTreeMap::new();
    for &(_, code) in &machine.cpu.faults {
        *faults.entry(code).or_default() += 1;
    }
    println!("faults:     {}", machine.cpu.faults.len());
    for (code, count) in faults {
        let first = machine
            .cpu
            .faults
            .iter()
            .find(|(_, c)| *c == code)
            .map(|(pc, _)| format!("{pc:#010x}"))
            .unwrap_or_default();
        println!("  exc {code:2}: {count:6} first at {first}");
    }
    for &(pc, code) in machine.cpu.faults.iter().take(8) {
        println!("    fault {code:#04x} at {pc:#010x}");
    }

    for i in 0..12 {
        let word = u32::from_le_bytes(
            machine.bus.ram[0x900000 + i * 4..0x900000 + i * 4 + 4]
                .try_into()
                .unwrap(),
        );
        println!("uboot[{i:#04x}] = {word:#010x}");
    }

    let uart = machine.uart_output();
    println!("uart bytes: {}", uart.len());
    println!("uart: {:?}", &uart[..uart.len().min(2048)]);

    if trace {
        let mut counts: BTreeMap<u32, usize> = BTreeMap::new();
        for access in &machine.bus.io_log {
            *counts.entry(access.phys).or_default() += 1;
        }
        println!("mmio distinct registers: {}", counts.len());
        println!("mmio accesses: {}", machine.bus.io_log.len());
        for (phys, count) in counts.iter().take(60) {
            let sample = machine.bus.io_log.iter().find(|a| a.phys == *phys).unwrap();
            println!(
                "  reg {phys:#010x}: {count:6} accesses, first {} {:#010x}",
                if sample.write { "W" } else { "R" },
                sample.value
            );
        }
        for access in machine
            .bus
            .io_log
            .iter()
            .filter(|a| a.phys == 0x18008000 || a.phys == 0x18010000)
            .take(60)
        {
            println!(
                "  NANDIO {:#010x}: {} {:#010x} size {}",
                access.pc,
                if access.write { "W" } else { "R" },
                access.value,
                access.size
            );
        }
        for access in machine.bus.io_log.iter().take(80) {
            println!(
                "  {:#010x}: {} {:#06x} <- {:#010x} size {}",
                access.pc,
                if access.write { "W" } else { "R" },
                access.phys,
                access.value,
                access.size
            );
        }
    }
}
