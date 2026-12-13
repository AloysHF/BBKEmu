//! Boot a BBK 7980 firmware image headlessly, print checkpoints and dump the
//! panel.
//!
//! ```bash
//! BBK7980_NOR=path/syscode.bin BBK7980_NAND=path/nand.bin \
//!   cargo run -p bbkemu-core --release --example bbk7980_boot -- 600 out.png
//! ```
//!
//! Environment:
//! - `BBK7980_NOR`: the 512 KiB firmware image (required).
//! - `BBK7980_NAND`: a 69,206,016-byte NAND image (optional; blank when unset).
//! - `BBK7980_CYCLES`: run a cycle budget instead of frames, printing the CPU
//!   state every `BBK7980_CHECKPOINT` cycles.
//! - `BBK7980_TRACE`: print the first N instructions and stop.

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let frames: u64 = args.next().unwrap_or_else(|| "600".into()).parse()?;
    let output = args.next();

    let nor_path = std::env::var("BBK7980_NOR")
        .map_err(|_| anyhow::anyhow!("BBK7980_NOR must name the 512 KiB firmware"))?;
    let nor = std::fs::read(&nor_path)?;
    let nand = std::env::var("BBK7980_NAND")
        .ok()
        .map(std::fs::read)
        .transpose()?;

    let mut machine = bbkemu_core::bbk7980::Bbk7980::new(&nor, nand.as_deref());
    println!(
        "firmware {} bytes, nand {}",
        nor.len(),
        nand.as_ref()
            .map_or("blank".to_string(), |n| format!("{} bytes", n.len()))
    );

    if let Ok(value) = std::env::var("BBK7980_TRACE") {
        let steps: u64 = value.parse()?;
        let mut printed = 0;
        while printed < steps {
            if machine.is_waiting() {
                // A `WAI` spends whole clock ticks without fetching, so it
                // produces no trace line; only real fetches are recorded.
                machine.step();
                continue;
            }
            println!(
                "pc=0x{:04X} op=0x{:02X} a=0x{:02X} x=0x{:02X} y=0x{:02X} sp=0x{:02X} \
                 p=0x{:02X} prr={:02X}{:02X} drr={:02X}{:02X}",
                machine.pc(),
                machine.opcode(),
                machine.a(),
                machine.x(),
                machine.y(),
                machine.sp(),
                machine.status(),
                machine.memory().io_byte(0x32),
                machine.memory().io_byte(0x33),
                machine.memory().io_byte(0x34),
                machine.memory().io_byte(0x35),
            );
            printed += 1;
            machine.step();
        }
        return Ok(());
    }

    if let Ok(value) = std::env::var("BBK7980_CYCLES") {
        let budget: u64 = value.parse()?;
        let step: u64 = std::env::var("BBK7980_CHECKPOINT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(100_000);
        let mut done = 0;
        while done < budget {
            machine.run_cycles(step);
            done += step;
            let panel = machine.capture();
            let lit = panel.pixels.iter().filter(|&&p| p != 0).count();
            println!(
                "clocks={} pc=0x{:04X} a=0x{:02X} p=0x{:02X} irq={} lit={}",
                machine.cycles(),
                machine.pc(),
                machine.a(),
                machine.status(),
                machine.irq_count(),
                lit
            );
        }
        if let Some(path) = output {
            write_panel(&mut machine, &path)?;
        }
        return Ok(());
    }

    if let Ok(value) = std::env::var("BBK7980_IO_LOG") {
        // Log every I/O register change with the program counter that made it.
        let steps: u64 = value.parse()?;
        let mut shadow = [0u8; 0x80];
        shadow.copy_from_slice(machine.memory().io());
        let mut seq = 0u64;
        while seq < steps {
            if machine.is_waiting() {
                machine.step();
                continue;
            }
            machine.step();
            let io = machine.memory().io();
            for addr in 0..io.len() {
                if io[addr] != shadow[addr] {
                    println!(
                        "{seq:06} pc=0x{:04X} io[{addr:02X}] {:02X}->{:02X}",
                        machine.pc(),
                        shadow[addr],
                        io[addr]
                    );
                    shadow[addr] = io[addr];
                }
            }
            seq += 1;
        }
        return Ok(());
    }

    if let Ok(value) = std::env::var("BBK7980_STOP_PC") {
        // Run until the CPU reaches a chosen address, then report the register
        // file. Handy when comparing a boot stage against a known-good run.
        let target = parse_address(&value)?;
        let limit: u64 = std::env::var("BBK7980_LIMIT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(200_000_000);
        let start = machine.cycles();
        while machine.pc() != target && !machine.is_stopped() && machine.cycles() - start < limit {
            machine.step();
        }
        println!(
            "pc=0x{:04X} a=0x{:02X} x=0x{:02X} y=0x{:02X} sp=0x{:02X} p=0x{:02X} \
             clocks={} irq={} waiting={}",
            machine.pc(),
            machine.a(),
            machine.x(),
            machine.y(),
            machine.sp(),
            machine.status(),
            machine.cycles(),
            machine.irq_count(),
            machine.is_waiting()
        );
        if let Some(path) = output {
            dump_memory(&machine, &path)?;
        }
        return Ok(());
    }

    for frame in 0..frames {
        machine.run_frame();
        if frame % 60 == 0 || frame + 1 == frames {
            let panel = machine.capture();
            let lit = panel.pixels.iter().filter(|&&p| p != 0).count();
            println!(
                "frame {:>5} pc=0x{:04X} a=0x{:02X} p=0x{:02X} irq={} levels={} lit={} waiting={}",
                frame,
                machine.pc(),
                machine.a(),
                machine.status(),
                machine.irq_count(),
                panel.levels(),
                lit,
                machine.is_waiting()
            );
        }
    }

    if let Some(path) = output {
        write_panel(&mut machine, &path)?;
    }

    Ok(())
}

/// Write the panel as a PNG. Shade `0` is the lightest (the paper of the
/// reflective LCD) and `levels - 1` the darkest, so the grey step runs from
/// white down to black.
fn write_panel(machine: &mut bbkemu_core::bbk7980::Bbk7980, path: &str) -> anyhow::Result<()> {
    let panel = machine.capture();
    let scale = 3u32;
    let (width, height) = (panel.width() as u32, panel.height() as u32);
    let mut image = image::GrayImage::new(width * scale, height * scale);
    let levels = u32::from(panel.levels()).max(2);
    for y in 0..height * scale {
        for x in 0..width * scale {
            let shade = panel.pixels[(y / scale) as usize * width as usize + (x / scale) as usize];
            let value = (255 * (levels - 1 - u32::from(shade)) / (levels - 1)) as u8;
            image.put_pixel(x, y, image::Luma([value]));
        }
    }
    image.save(path)?;
    println!("panel written to {path}");
    Ok(())
}

/// Parse an address written as `0x1234` or `1234`.
fn parse_address(text: &str) -> anyhow::Result<u16> {
    let trimmed = text.trim();
    let value = match trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        Some(hex) => u16::from_str_radix(hex, 16)?,
        None => trimmed.parse()?,
    };
    Ok(value)
}

/// Write the external SRAM, the on-chip RAM and the I/O registers, in that
/// order, so two runs can be compared byte for byte.
fn dump_memory(machine: &bbkemu_core::bbk7980::Bbk7980, path: &str) -> anyhow::Result<()> {
    let memory = machine.memory();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(memory.sram());
    bytes.extend_from_slice(memory.iram());
    bytes.extend_from_slice(memory.io());
    std::fs::write(path, &bytes)?;
    println!("memory written to {path} ({} bytes)", bytes.len());
    Ok(())
}
