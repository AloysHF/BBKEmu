//! Headless 9588 boot probe.
//!
//! Runs the real NAND image for a number of instructions and reports where the
//! machine ended up, what it printed on the UART and which MMIO registers it
//! touched.
//!
//! Usage:
//!   bbk9588_run <nand.bin> [steps] [mode] [arg]
//!
//! Modes:
//!   summary  (default) end state, UART output, NAND geometry parameters
//!   trace    additionally dump the MMIO access log
//!   hot      instruction-count histogram of the hottest PCs
//!   pc       print the first `steps` executed PCs
//!   watch    print every execution of the PC given in `arg`
//!   skip     run `arg` instructions first, then summarise the next `steps`

use std::collections::BTreeMap;

use bbkemu_core::bbk9588::machine::Machine;
use bbkemu_core::bbk9588::soc::Key;

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .expect("usage: bbk9588_run <nand.bin> [steps] [mode] [arg] [skip]");
    let steps: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(500_000);
    let mode = args.next().unwrap_or_else(|| "summary".to_string());
    let arg = args.next().unwrap_or_default();
    let skip: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);

    let image = std::fs::read(&path).expect("read NAND image");
    let mut machine = Machine::new(image).expect("boot ROM decode");
    eprintln!(
        "NAND image: {} bytes, first-stage loader {} bytes",
        std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
        machine.loader_size
    );
    if std::env::var("BBK9588_USB_POWER").as_deref() == Ok("0") {
        machine.set_usb_power(false);
        eprintln!("USB power: not connected");
    }
    if let Ok(name) = std::env::var("BBK9588_HOLD") {
        let key = parse_key(&name).expect("BBK9588_HOLD key name");
        machine.set_key(key, true);
        eprintln!("holding {key:?} for the whole run");
    }
    if skip > 0 {
        drive(&mut machine, skip);
        eprintln!("skipped {skip} instructions, pc {:#010x}", machine.cpu.pc);
    }

    match mode.as_str() {
        "pc" => {
            for _ in 0..steps.min(4096) {
                let pc = machine.cpu.pc;
                machine.step();
                println!(
                    "{pc:#010x} -> {:#010x}  a0={:#010x} a1={:#010x} v0={:#010x}",
                    machine.cpu.pc, machine.cpu.gpr[4], machine.cpu.gpr[5], machine.cpu.gpr[2]
                );
            }
            return;
        }
        "jumps" => {
            // Report every discontinuity that leaves U-Boot and lands back in
            // low memory: that is how a reset or a stray jump shows up.
            let mut prev = machine.cpu.pc;
            let mut seen = 0;
            for _ in 0..steps {
                machine.step();
                let pc = machine.cpu.pc;
                if pc < 0x8010_0000 && prev >= 0x8090_0000 {
                    println!(
                        "jump {prev:#010x} -> {pc:#010x} @ step {} ra={:#010x} a0={:#010x}",
                        machine.steps, machine.cpu.gpr[31], machine.cpu.gpr[4]
                    );
                    seen += 1;
                    if seen >= 16 {
                        return;
                    }
                }
                prev = pc;
            }
            println!("{seen} discontinuities in {steps} instructions");
            return;
        }
        "save" => {
            // `arg` is "phys:len" and the bytes are written to the file in the
            // next argument.
            let mut parts = arg.split(':');
            let addr = parse_u32(parts.next().unwrap_or("0")) & 0x1fff_ffff;
            let len = parse_u32(parts.next().unwrap_or("0x1000")) as usize;
            let out = parts.collect::<Vec<_>>().join(":");
            drive(&mut machine, steps);
            std::fs::write(&out, &machine.bus.ram[addr as usize..addr as usize + len])
                .expect("write dump");
            eprintln!(
                "wrote {len} bytes from {addr:#x} to {out} after {steps} instructions (pc {:#010x})",
                machine.cpu.pc
            );
            return;
        }
        "scan" => {
            // Count every MMIO register over the whole run by sampling the
            // access log in slices, so a hot polling loop cannot crowd the
            // trace buffer.
            const SLICE: u64 = 200_000;
            machine.trace_io(true);
            let mut counts: BTreeMap<u32, (u64, bool, u32, u64)> = BTreeMap::new();
            let mut done = 0u64;
            while done < steps {
                let slice = SLICE.min(steps - done);
                machine.bus.io_log.clear();
                machine.run(slice);
                for access in &machine.bus.io_log {
                    let step = machine.steps - slice;
                    counts
                        .entry(access.phys)
                        .or_insert((0, access.write, access.value, step))
                        .0 += 1;
                }
                done += slice;
            }
            println!("pc           {:#010x}", machine.cpu.pc);
            println!("{} distinct MMIO registers", counts.len());
            for (phys, (count, write, value, step)) in &counts {
                println!(
                    "  {phys:#010x}: {count:8} accesses, first {} {:#010x} at step {step}",
                    if *write { "W" } else { "R" },
                    value
                );
            }
            return;
        }
        "seq" => {
            // Print every access to one register, in order, with its value.
            let target = parse_u32(&arg) & 0x1fff_ffff;
            machine.trace_io(true);
            machine.trace_window(Some((target & !0xfff, 0x1000)));
            let mut shown = 0;
            for _ in 0..steps {
                machine.step();
                for access in machine.bus.io_log.drain(..) {
                    if access.phys != target {
                        continue;
                    }
                    println!(
                        "step {} pc {:#010x} {} {:#010x}",
                        machine.steps,
                        access.pc,
                        if access.write { "W" } else { "R" },
                        access.value
                    );
                    shown += 1;
                    if shown >= 200 {
                        return;
                    }
                }
            }
            println!(
                "{shown} accesses to {target:#010x}, pc {:#010x}",
                machine.cpu.pc
            );
            return;
        }
        "press" => {
            // `arg` is the hold count, `skip` the run-up, and the next argument
            // the post-key run. Reports where the firmware ends up and which
            // PCs dominate the phase after the key tap.
            let hold: u64 = arg.parse().unwrap_or(50_000_000);
            let extra: u64 = std::env::args()
                .nth(6)
                .and_then(|s| s.parse().ok())
                .unwrap_or(400_000_000);
            eprintln!("pre-key pc {:#010x}", machine.cpu.pc);
            machine.set_key(Key::Power, true);
            machine.run(hold);
            machine.set_key(Key::Power, false);
            eprintln!("key released at {:#010x}", machine.cpu.pc);

            let mut counts: BTreeMap<u32, u64> = BTreeMap::new();
            machine.trace_io(true);
            machine.trace_window(Some((0x1305_0000, 0x1000)));
            for _ in 0..extra {
                *counts.entry(machine.cpu.pc).or_default() += 1;
                machine.step();
            }
            let lcd_writes = machine.bus.io_log.len();
            let mut ranked: Vec<(u32, u64)> = counts.into_iter().collect();
            ranked.sort_by_key(|a| std::cmp::Reverse(a.1));
            println!("pc           {:#010x}", machine.cpu.pc);
            println!("lcd accesses {lcd_writes}");
            for (phys, count) in top_registers(&machine, 12) {
                println!("  lcd reg {phys:#010x}: {count}");
            }
            println!("hottest PCs after the key tap:");
            for (pc, count) in ranked.iter().take(12) {
                println!("  {pc:#010x}: {count}");
            }
            let soc = machine.soc.borrow();
            println!(
                "tcu ter     {:#010x} tfr {:#010x} tmr {:#010x}",
                soc.tcu_ter, soc.tcu_tfr, soc.tcu_tmr
            );
            println!(
                "soc irq     {:#010x} intc mask {:#010x}",
                soc.irq, soc.intc_mask
            );
            println!(
                "dma         {} transfers, last {:?}",
                soc.dmac.transfers, soc.dmac.last_kind
            );
            println!(
                "msc         cmd {:#04x} arg {:#010x} transfers {}",
                soc.msc.last_command, soc.msc.last_argument, soc.msc.transfer_count
            );
            drop(soc);
            println!("uart        {:?}", machine.uart_output());
            return;
        }
        "boot" => {
            // Power-on like a real unit: wait for C200 to reach its standby
            // loop, tap the power key, then let it boot the shell.
            let hold: u64 = arg.parse().unwrap_or(50_000_000);
            drive(&mut machine, steps);
            eprintln!("standby at {:#010x}", machine.cpu.pc);
            machine.set_key(Key::Power, true);
            machine.run(hold);
            machine.set_key(Key::Power, false);
            eprintln!("released at {:#010x}", machine.cpu.pc);
            let extra: u64 = std::env::args()
                .nth(6)
                .and_then(|s| s.parse().ok())
                .unwrap_or(1_500_000_000);
            machine.run(extra);
            let soc = machine.soc.borrow();
            println!("pc          {:#010x}", machine.cpu.pc);
            println!("cause       {:#010x}", machine.cpu.cp0.cause());
            println!("waiting     {}", machine.cpu.cp0.waiting);
            println!("lcd regs    {:#010x} {:#010x}", 0, 0);
            drop(soc);
            println!("uart        {:?}", machine.uart_output());
            return;
        }
        "ports" => {
            // Every GPIO port register plus the interrupt lines, so a key that
            // does nothing can be traced to the pin, the mask or the INTC.
            drive(&mut machine, steps);
            let soc = machine.soc.borrow();
            println!("pc          {:#010x}", machine.cpu.pc);
            println!(
                "soc irq     {:#010x} intc mask {:#010x} deliv {}",
                soc.irq,
                soc.intc_mask,
                soc.intc_pending()
            );
            println!(
                "cp0 status  {:#010x} cause {:#010x} waiting {} blocks {}",
                machine.cpu.cp0.status(),
                machine.cpu.cp0.cause(),
                machine.cpu.cp0.waiting,
                machine.cpu.cp0.wait_blocks()
            );
            for port in 0..4 {
                let (pin, dat, pe, im, flg) = soc.gpio_snapshot()[port];
                println!(
                    "port {port}: pin {pin:#010x} dat {dat:#010x} pe {pe:#010x} im {im:#010x} flg {flg:#010x}"
                );
            }
            return;
        }
        "state" => {
            drive(&mut machine, steps);
            let soc = machine.soc.borrow();
            println!("pc          {:#010x}", machine.cpu.pc);
            println!("cp0 status  {:#010x}", machine.cpu.cp0.status());
            println!("cp0 cause   {:#010x}", machine.cpu.cp0.cause());
            println!("cp0 waiting {}", machine.cpu.cp0.waiting);
            println!("wait blocks {}", machine.cpu.cp0.wait_blocks());
            println!("soc irq     {:#010x}", soc.irq);
            println!("intc mask   {:#010x}", soc.intc_mask);
            println!("intc deliv  {}", soc.intc_pending());
            println!(
                "lcd         enabled {} frames {} fb {:#010x} valid {} irq {}",
                soc.lcd.enabled(),
                soc.lcd.frames,
                soc.lcd.framebuffer,
                soc.lcd.framebuffer_valid,
                soc.lcd.irq_level()
            );
            println!(
                "lcd regs    ctrl {:#010x} state {:#010x} iid {:#010x} da0 {:#010x} cmd0 {:#010x}",
                soc.lcd.read(0x30, 4),
                soc.lcd.read(0x34, 4),
                soc.lcd.read(0x38, 4),
                soc.lcd.read(0x40, 4),
                soc.lcd.read(0x4c, 4)
            );
            println!(
                "tcu ter     {:#010x} tsr {:#010x} tfr {:#010x} tmr {:#010x}",
                soc.tcu_ter, soc.tcu_tsr, soc.tcu_tfr, soc.tcu_tmr
            );
            for (i, timer) in soc.timers.iter().enumerate() {
                if timer.control != 0 || timer.tdfr != 0 || timer.tdhr != 0 {
                    println!(
                        "  timer {i}: tcsr {:#010x} tdfr {:#010x} tdhr {:#010x} tcnt {:#010x}",
                        timer.control, timer.tdfr, timer.tdhr, timer.counter
                    );
                }
            }
            drop(soc);
            println!("uart        {:?}", machine.uart_output());
            return;
        }
        "nand" => {
            drive(&mut machine, steps);
            let ops: Vec<(u8, u32, u32)> = machine.soc.borrow().nand_ops.clone();
            println!("{} NAND page reads", ops.len());
            let mut block_pages = BTreeMap::new();
            for (cmd, page, column) in &ops {
                if page % 64 == 0 {
                    block_pages
                        .entry(*page)
                        .or_insert_with(Vec::new)
                        .push((*cmd, *column));
                }
            }
            let blocks: Vec<u32> = block_pages.keys().map(|p| p / 64).collect();
            println!("{} distinct block-first pages touched", blocks.len());
            if let (Some(first), Some(last)) = (blocks.first(), blocks.last()) {
                println!("  range {first:#06x}..{last:#06x}");
            }
            let mut gaps = 0;
            for pair in blocks.windows(2) {
                if pair[1] != pair[0] + 1 {
                    gaps += 1;
                    if gaps <= 8 {
                        println!("  gap after {:#06x} -> {:#06x}", pair[0], pair[1]);
                    }
                }
            }
            println!("  {gaps} gaps");
            return;
        }
        "dump" => {
            // `arg` is "phys:len", both hex friendly.
            let mut parts = arg.split(':');
            let addr = parse_u32(parts.next().unwrap_or("0"));
            let len = parse_u32(parts.next().unwrap_or("0x100"));
            dump(&machine, addr, len);
            return;
        }
        "count" => {
            // How often does one PC run inside the window? Unlike `watch`,
            // which stops after its first few hits, this reports the whole
            // window plus a per-tenth breakdown so a periodic re-entry cannot
            // hide behind a total.
            let target = parse_u32(&arg);
            let mut hits = 0u64;
            let mut buckets = [0u64; 10];
            let mut first = None;
            let mut last = 0u64;
            for _ in 0..steps {
                if machine.cpu.pc == target {
                    if first.is_none() {
                        first = Some(machine.steps);
                    }
                    last = machine.steps;
                    hits += 1;
                    let bucket =
                        ((machine.steps - first.unwrap_or(0)) * 10 / steps.max(1)) as usize;
                    buckets[bucket.min(9)] += 1;
                }
                machine.step();
            }
            println!(
                "{hits} hits at {target:#010x} in {steps} instructions, first {:?} last {last}, pc {:#010x}",
                first,
                machine.cpu.pc
            );
            println!("  per tenth: {buckets:?}");
            return;
        }
        "watch" => {
            let target = parse_u32(&arg);
            let mut hits = 0;
            let limit: u64 = std::env::var("BBK9588_WATCH_LIMIT")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(32);
            for _ in 0..steps {
                if machine.cpu.pc == target {
                    println!(
                        "hit {hits} @ step {}: a0={:#010x} a1={:#010x} a2={:#010x} a3={:#010x} v0={:#010x}",
                        machine.steps,
                        machine.cpu.gpr[4],
                        machine.cpu.gpr[5],
                        machine.cpu.gpr[6],
                        machine.cpu.gpr[7],
                        machine.cpu.gpr[2]
                    );
                    hits += 1;
                    if hits >= limit {
                        println!("stopped after {limit} hits (BBK9588_WATCH_LIMIT)");
                        return;
                    }
                }
                machine.step();
            }
            println!(
                "{hits} hits in {steps} instructions, pc {:#010x}",
                machine.cpu.pc
            );
            return;
        }
        "frame" => {
            // `arg` is the PNG path; run first, then capture the panel the way
            // a frontend would.
            drive(&mut machine, steps);
            let panel = machine.frame();
            write_frame(&panel, &arg);
            eprintln!(
                "wrote {}x{} frame to {arg} after {} instructions (pc {:#010x}, {} frames, blank {})",
                panel.width(),
                panel.height(),
                steps,
                machine.cpu.pc,
                machine.frame_count(),
                panel.is_blank()
            );
            return;
        }
        "tap" => {
            // `arg` is "<key>:<hold>:<after>:<png>": tap one front-panel key
            // and then capture the panel, so a shell response can be checked
            // against the screen instead of inferred from the PC.
            let mut parts = arg.split(':');
            let key = parse_key(parts.next().unwrap_or("enter")).expect("key name");
            let hold: u64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(400_000);
            let after: u64 = parts
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(20_000_000);
            let out = parts.collect::<Vec<_>>().join(":");

            eprintln!("tap {:?} at {:#010x}", key, machine.cpu.pc);
            machine.set_key(key, true);
            // `BBK9588_TAP_TRACE=n` prints the first n PCs from the press on,
            // which is how an interrupt handler that swallows a key is found.
            let trace: u64 = std::env::var("BBK9588_TAP_TRACE")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            let traced = trace.min(hold);
            for _ in 0..traced {
                println!(
                    "{:#010x} a0={:#010x} a1={:#010x} v0={:#010x}",
                    machine.cpu.pc, machine.cpu.gpr[4], machine.cpu.gpr[5], machine.cpu.gpr[2]
                );
                machine.step();
            }
            machine.run(hold - traced);
            {
                // Sample the port while the key is still down: a key that does
                // nothing is then either an unmasked pin or a silent INTC.
                let soc = machine.soc.borrow();
                let (port, mask) = key.wiring();
                let (pin, _, _, im, flg) = soc.gpio_snapshot()[port];
                eprintln!(
                    "  held: port {port} pin {pin:#010x} mask {mask:#010x} im {im:#010x} flg {flg:#010x}"
                );
                eprintln!(
                    "  soc irq {:#010x} intc mask {:#010x} deliv {} pc {:#010x}",
                    soc.irq,
                    soc.intc_mask,
                    soc.intc_pending(),
                    machine.cpu.pc
                );
            }
            machine.set_key(key, false);
            machine.run(after);

            let panel = machine.frame();
            write_frame(&panel, &out);
            eprintln!(
                "released at {:#010x} after {after} more instructions; frame {} ({})",
                machine.cpu.pc,
                machine.frame_count(),
                out
            );
            return;
        }
        "firstlow" => {
            // Report the first time the PC drops below `arg` (hex), with the
            // handful of instructions that led there. A firmware that jumps
            // into its own trampolines is easiest to catch this way.
            let threshold = parse_u32(&arg);
            let mut recent: Vec<u32> = Vec::with_capacity(16);
            for _ in 0..steps {
                let pc = machine.cpu.pc;
                if pc < threshold {
                    println!("pc {pc:#010x} at step {}", machine.steps);
                    for entry in &recent {
                        println!("  before {entry:#010x}");
                    }
                    println!(
                        "epc {:#010x} status {:#010x} cause {:#010x}",
                        machine.cpu.cp0.epc(),
                        machine.cpu.cp0.status(),
                        machine.cpu.cp0.cause()
                    );
                    return;
                }
                recent.push(pc);
                if recent.len() > 12 {
                    recent.remove(0);
                }
                machine.step();
            }
            println!("pc never dropped below {threshold:#010x}");
            return;
        }
        "hot" => {
            let mut counts: BTreeMap<u32, u64> = BTreeMap::new();
            for _ in 0..steps {
                *counts.entry(machine.cpu.pc).or_default() += 1;
                machine.step();
            }
            let mut ranked: Vec<(u32, u64)> = counts.into_iter().collect();
            ranked.sort_by_key(|a| std::cmp::Reverse(a.1));
            println!("hottest PCs over {} instructions:", steps);
            for (pc, count) in ranked.iter().take(24) {
                println!("  {pc:#010x}: {count}");
            }
            println!("pc:  {:#010x}", machine.cpu.pc);
            return;
        }
        _ => {}
    }

    machine.trace_io(mode == "trace" || mode == "wio");
    if mode == "wio" {
        let base = parse_u32(&arg) & 0x1fff_ffff;
        machine.trace_window(Some((base, 0x1000)));
    }

    let start = std::time::Instant::now();
    drive(&mut machine, steps);
    let elapsed = start.elapsed();

    println!("steps:       {}", machine.steps);
    println!("pc:          {:#010x}", machine.cpu.pc);
    println!("halted:      {}", machine.cpu.halted);
    println!("status:      {:#010x}", machine.cpu.cp0.status());
    println!("cause:       {:#010x}", machine.cpu.cp0.cause());
    println!("badvaddr:    {:#010x}", machine.cpu.cp0.read(8));
    println!(
        "nand page:   {:#x} column {:#x}",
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
        println!("ram[{off:#06x}]  = {w:#010x}");
    }
    println!("elapsed:     {elapsed:?}");

    let mut faults: BTreeMap<u32, usize> = BTreeMap::new();
    for &(_, code) in &machine.cpu.faults {
        *faults.entry(code).or_default() += 1;
    }
    println!("faults:      {}", machine.cpu.faults.len());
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

    let uart = machine.uart_output();
    println!("uart bytes:  {}", uart.len());
    println!("uart: {:?}", &uart[..uart.len().min(2048)]);

    if mode == "trace" {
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
    }
}

/// Write a panel capture as a PNG, twice up so the glyphs stay readable.
fn write_frame(panel: &bbkemu_core::lcd::Frame, path: &str) {
    let scale = 2u32;
    let (width, height) = (panel.width() as u32, panel.height() as u32);
    let mut image = image::RgbImage::new(width * scale, height * scale);
    for y in 0..height * scale {
        for x in 0..width * scale {
            let pixel = u32::from(
                panel
                    .rgb((x / scale) as usize, (y / scale) as usize)
                    .unwrap_or(0),
            );
            let r = (((pixel >> 11) & 0x1f) * 255 / 31) as u8;
            let g = (((pixel >> 5) & 0x3f) * 255 / 63) as u8;
            let b = ((pixel & 0x1f) * 255 / 31) as u8;
            image.put_pixel(x, y, image::Rgb([r, g, b]));
        }
    }
    image.save(path).expect("write frame PNG");
}

/// Resolve a front-panel key from its name, for the `tap` probe.
fn parse_key(name: &str) -> Option<Key> {
    match name.to_ascii_lowercase().as_str() {
        "power" => Some(Key::Power),
        "ok" | "enter" => Some(Key::Ok),
        "cancel" | "back" => Some(Key::Cancel),
        "centre" | "center" => Some(Key::Centre),
        "left" => Some(Key::Left),
        "down" => Some(Key::Down),
        "right" => Some(Key::Right),
        "up" => Some(Key::Up),
        _ => None,
    }
}

/// Run `steps` instructions, optionally with a scripted key press on the way.
///
/// `BBK9588_KEY_AT=<step>:<key>:<hold>` presses a front-panel key *during* the
/// run, which is the only way to probe a screen that is already waiting: a key
/// held from reset is latched long before the firmware unmasks its pin.
fn drive(machine: &mut Machine, steps: u64) {
    let Ok(spec) = std::env::var("BBK9588_KEY_AT") else {
        machine.run(steps);
        return;
    };
    // "<step>:<key>:<hold>" entries, separated by `;`, in any order.
    let mut events: Vec<(u64, Key, u64)> = spec
        .split(';')
        .filter_map(|entry| {
            let mut parts = entry.split(':');
            let at: u64 = parts.next().and_then(|s| s.parse().ok())?;
            let key = parse_key(parts.next().unwrap_or("ok"))?;
            let hold: u64 = parts
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(1_000_000);
            Some((at, key, hold))
        })
        .collect();
    events.sort_by_key(|event| event.0);

    let mut done = 0;
    for (at, key, hold) in events {
        if at < done {
            continue;
        }
        machine.run(at - done);
        done = at;
        eprintln!(
            "  drive: press {key:?} at step {} pc {:#010x}",
            machine.steps, machine.cpu.pc
        );
        machine.set_key(key, true);
        machine.run(hold);
        machine.set_key(key, false);
        done += hold;
        eprintln!(
            "  drive: release at step {} pc {:#010x}",
            machine.steps, machine.cpu.pc
        );
    }
    machine.run(steps.saturating_sub(done));
}

fn parse_u32(text: &str) -> u32 {
    let text = text.trim();
    match text.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16).unwrap_or(0),
        None => text.parse().unwrap_or(0),
    }
}

/// MMIO registers touched in the trace window, most active first.
fn top_registers(machine: &Machine, limit: usize) -> Vec<(u32, usize)> {
    let mut counts: BTreeMap<u32, usize> = BTreeMap::new();
    for access in &machine.bus.io_log {
        *counts.entry(access.phys).or_default() += 1;
    }
    let mut ranked: Vec<(u32, usize)> = counts.into_iter().collect();
    ranked.sort_by_key(|a| std::cmp::Reverse(a.1));
    ranked.truncate(limit);
    ranked
}

fn dump(machine: &Machine, addr: u32, len: u32) {
    let addr = (addr & 0x1fff_ffff) as usize;
    let len = len.min(0x4000) as usize;
    let mut offset = 0;
    while offset < len {
        let base = addr + offset;
        print!("{base:#08x}:");
        for i in 0..16 {
            if offset + i >= len {
                break;
            }
            print!(" {:02x}", machine.bus.ram[base + i]);
        }
        print!("  |");
        for i in 0..16 {
            if offset + i >= len {
                break;
            }
            let byte = machine.bus.ram[base + i];
            print!(
                "{}",
                if (0x20..0x7f).contains(&byte) {
                    byte as char
                } else {
                    '.'
                }
            );
        }
        println!("|");
        offset += 16;
    }
}
