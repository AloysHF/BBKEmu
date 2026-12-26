//! Batch complete iterations of the JZ4740 kernels' SDRAM drawing loops.
//! Check the live code (including callees) before touching any state. Other
//! kernels, devices, aliases and uncommon paths stay in the interpreter.

use super::{Bus, Cpu};
use crate::bbk9588::soc::Board;
use std::ops::Range;

// The kernels relocate the same loops and their two global flags.
// Hashes include the relocated calls and loads. Offsets are relative
// to the single-pixel store helper.
const PUT: u32 = 0x170;
const GET: u32 = 0x1f4;
const KEYED: u32 = 0x6dc;
const PANEL: u32 = 0xb2c;
pub(in crate::bbk9588) struct Kernel {
    copy: u32,
    plot: u32,
    mode: usize,
    reverse: usize,
    plot_hash: u64,
    put_hash: u64,
    get_hash: u64,
    keyed_hash: u64,
    panel_hash: u64,
}

const KERNELS: [Kernel; 3] = [
    Kernel {
        copy: 0x8000_63fc,
        plot: 0x800f_2664,
        mode: 0x40ee7c,
        reverse: 0x429724,
        plot_hash: 0x04ecf25d615c907e,
        put_hash: 0xaebbb58db31675fa,
        get_hash: 0x251ae0521ae372b0,
        keyed_hash: 0x88de4197ef0ca0c2,
        panel_hash: 0xd53897fb84b1d504,
    },
    Kernel {
        copy: 0x8000_6c0c,
        plot: 0x8012_bdf4,
        mode: 0x474040,
        reverse: 0x4a6c64,
        plot_hash: 0x0b9a9dfa0c0f53dc,
        put_hash: 0x6dc3b31feb6b9c96,
        get_hash: 0x3796814506c26eb4,
        keyed_hash: 0x47ea8ef369450996,
        panel_hash: 0x2c8068ea02eb0eff,
    },
    Kernel {
        copy: 0x8000_6c5c,
        plot: 0x8013_4ff4,
        mode: 0x4a9b74,
        reverse: 0x4dc874,
        plot_hash: 0xaffd9cf45411d124,
        put_hash: 0xa8e0e8c81cacfa16,
        get_hash: 0x1aa8be565b23cf34,
        keyed_hash: 0x19e777cba20df416,
        panel_hash: 0xc302b098895cfc83,
    },
];

// FNV-1a over little-endian instruction words, including the last delay slot.
fn matches_code(ram: &[u8], pc: u32, words: usize, expected: u64) -> bool {
    let start = (pc & 0x1fff_ffff) as usize;
    let mut hash = 0xcbf29ce484222325u64;
    for bytes in ram[start..start + words * 4].as_chunks::<4>().0 {
        hash ^= u32::from_le_bytes(*bytes) as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash == expected
}

// Only direct KSEG0/1 data buffers above the kernel, globals and boot data.
fn buffer(addr: u32, size: usize, align: u32) -> Option<Range<usize>> {
    direct(addr, size, align).filter(|range| range.start >= 0x500000)
}

fn direct(addr: u32, size: usize, align: u32) -> Option<Range<usize>> {
    let start = (addr & 0x1fff_ffff) as usize;
    let end = start.checked_add(size)?;
    (addr >> 30 == 2 && addr.is_multiple_of(align) && end <= crate::bbk9588::bus::RAM_SIZE)
        .then_some(start..end)
}

fn overlaps(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

fn word(ram: &[u8], start: usize) -> u32 {
    u32::from_le_bytes(ram[start..start + 4].try_into().unwrap())
}

fn pixel(ram: &[u8], start: usize) -> u32 {
    u16::from_le_bytes([ram[start], ram[start + 1]]) as u32
}

impl Kernel {
    pub(in crate::bbk9588) fn for_board(board: Board) -> Option<&'static Self> {
        match board {
            Board::Model9388 => Some(&KERNELS[0]),
            Board::Model9588 => Some(&KERNELS[1]),
            Board::Model9688 => Some(&KERNELS[2]),
            Board::ModelT800 | Board::ModelT900 => None,
        }
    }

    #[inline]
    pub(in crate::bbk9588) fn is_blit(&self, pc: u32) -> bool {
        pc == self.copy || matches!(pc.wrapping_sub(self.plot), PUT | GET | KEYED | PANEL)
    }
}

impl Cpu {
    pub(in crate::bbk9588) fn blit(
        &mut self,
        bus: &mut Bus,
        kernel: &Kernel,
        limit: u64,
    ) -> Option<u64> {
        if self.branch_pending || self.cp0.interrupt_pending() || !bus.plain_sdram() {
            return None;
        }
        // Three core clocks per peripheral clock in this CPCCR configuration.
        let budget = limit.min(self.cp0.cycles_to_compare()) * 3;
        let (instructions, exit, done) = if self.pc == kernel.copy {
            self.copy_bytes(&mut bus.ram, budget)?
        } else {
            match self.pc.wrapping_sub(kernel.plot) {
                PANEL => self.panel_row(&mut bus.ram, budget, kernel)?,
                PUT | GET | KEYED => self.surface_row(&mut bus.ram, budget, kernel)?,
                _ => return None,
            }
        };
        self.instructions += instructions;
        self.in_delay_slot = !done;
        self.branch_target = self.pc;
        if done {
            self.pc = exit;
        }
        Some(instructions.div_ceil(3))
    }

    fn copy_bytes(&mut self, ram: &mut [u8], budget: u64) -> Option<(u64, u32, bool)> {
        let r = &mut self.gpr;
        let n = (budget / 6).min(u64::from(r[6]) + 1) as usize;
        if n < 2 || r[7] != u32::MAX || !matches_code(ram, self.pc, 6, 0xf8ec812d16d1b0f5) {
            return None;
        }
        let src = buffer(r[5], n, 1)?;
        let dst = buffer(r[3], n, 1)?;
        if overlaps(&src, &dst) {
            return None;
        }
        r[2] = ram[src.end - 1] as u32;
        ram.copy_within(src, dst.start);
        r[3] += n as u32;
        r[5] += n as u32;
        r[6] = r[6].wrapping_sub(n as u32);
        Some((6 * n as u64, self.pc + 24, r[6] == r[7]))
    }

    fn panel_row(&mut self, ram: &mut [u8], budget: u64, k: &Kernel) -> Option<(u64, u32, bool)> {
        let r = &mut self.gpr;
        let n = (budget / 13).min(240u64.checked_sub(r[6].into())?) as u32;
        if n < 2 || r[9] != 239 || !matches_code(ram, self.pc, 13, k.panel_hash) {
            return None;
        }
        let reverse = ram[k.reverse] != 0;
        let col = if reverse { 240 - r[6] - n } else { r[6] };
        let addr = r[7].checked_add(r[8].checked_add(col)?.checked_mul(2)?)?;
        let src = buffer(r[5], 2 * n as usize, 2)?;
        let dst = buffer(addr, 2 * n as usize, 2)?;
        if overlaps(&src, &dst) {
            return None;
        }
        if reverse {
            for (from, to) in src.clone().step_by(2).zip(dst.step_by(2).rev()) {
                ram[to] = ram[from];
                ram[to + 1] = ram[from + 1];
            }
            r[2] = addr;
        } else {
            ram.copy_within(src.clone(), dst.start);
            r[2] = addr + 2 * (n - 1);
        }
        r[4] = pixel(ram, src.end - 2);
        r[5] += 2 * n;
        r[6] += n;
        r[3] = u32::from(r[6] < 240);
        Some((13 * n as u64, self.pc + 52, r[3] == 0))
    }

    fn surface_row(&mut self, ram: &mut [u8], budget: u64, k: &Kernel) -> Option<(u64, u32, bool)> {
        let r = &mut self.gpr;
        let offset = self.pc - k.plot;
        let keyed = offset == KEYED;
        let (cost, words, hash) = match offset {
            GET => (17, 9, k.get_hash),
            PUT => (41, 9, k.put_hash),
            _ => (45, 13, k.keyed_hash),
        };
        let end = r[if keyed { 22 } else { 20 }];
        let n = (budget / cost).min(u64::from(end.checked_sub(r[17])?)) as u32;
        if n < 2 || end > i32::MAX as u32 || !matches_code(ram, self.pc, words, hash) {
            return None;
        }
        let surface = r[if keyed { 30 } else { 21 }];
        // The read-only surface descriptor can also live in kernel data.
        let header = direct(surface, 0x48, 4)?;
        let base = word(ram, header.start + 0x44);
        let row = word(ram, header.start + 0x18).checked_mul(r[18])?;
        let x = r[if keyed { 23 } else { 19 }].wrapping_add(r[17]);
        let addr = base.checked_add(row)?.checked_add(x.checked_mul(2)?)?;
        let line = buffer(addr, 2 * n as usize, 2)?;
        let data = buffer(r[16], 2 * n as usize, 2)?;
        if overlaps(&line, &data) || overlaps(&header, &line) || overlaps(&header, &data) {
            return None;
        }
        let mut instructions = cost * u64::from(n);
        if offset == GET {
            if !matches_code(ram, k.plot + 0x90, 8, 0x7541adb3f197dafd) {
                return None;
            }
            r[2] = pixel(ram, line.end - 2);
            r[3] = u32::from(r[17] + n < end);
            r[4] = row;
            r[5] = (x + n - 1) * 2;
            r[6] = addr + 2 * (n - 1);
            r[31] = self.pc + 20;
            ram.copy_within(line, data.start);
        } else {
            let stack = buffer(r[29].checked_sub(24)?, 20, 4)?;
            if overlaps(&stack, &header)
                || overlaps(&stack, &line)
                || overlaps(&stack, &data)
                || word(ram, k.mode) != 0
                || !matches_code(ram, k.plot, 32, k.plot_hash)
            {
                return None;
            }
            let mut last = None;
            if keyed {
                for i in 0..n {
                    let offset = 2 * i as usize;
                    let color = pixel(ram, data.start + offset);
                    if color == r[21] {
                        instructions -= 34;
                    } else {
                        ram[line.start + offset..line.start + offset + 2]
                            .copy_from_slice(&(color as u16).to_le_bytes());
                        last = Some(i);
                    }
                }
            } else {
                ram.copy_within(data.clone(), line.start);
                last = Some(n - 1);
            }
            // Preserve the last pixel helper's saved registers below SP.
            if let Some(i) = last {
                r[3] = 2 * (x + i);
                r[31] = self.pc + if keyed { 40 } else { 24 };
                let saved = [
                    r[16] + 2 * (i + u32::from(keyed)),
                    r[17] + i + 1,
                    r[18],
                    r[19],
                    r[31],
                ];
                for (to, value) in stack.step_by(4).zip(saved) {
                    ram[to..to + 4].copy_from_slice(&value.to_le_bytes());
                }
            }
            r[2] = u32::from(r[17] + n < end);
            r[7] = pixel(ram, data.end - 2);
            if last == Some(n - 1) {
                r[4] = base;
                r[5] = row;
                r[6] = r[7];
            } else {
                r[4] = surface;
                r[5] = x + n - 1;
                r[6] = r[18];
            }
        }
        r[16] += 2 * n;
        r[17] += n;
        Some((instructions, self.pc + words as u32 * 4, r[17] == end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bbk9588::cp0::reg;

    #[test]
    fn only_direct_aligned_disjoint_data_buffers_are_eligible() {
        assert_eq!(buffer(0xa050_0000, 64, 2), Some(0x500000..0x500040));
        for bad in [
            0x8050_0001,
            0x0050_0000,
            0x8000_12d4,
            0x83ff_ffe0,
            0xb000_0000,
            0xc050_0000,
        ] {
            assert!(buffer(bad, 64, 2).is_none());
        }
        assert!(overlaps(
            &buffer(0x8050_0000, 64, 2).unwrap(),
            &buffer(0xa050_003e, 16, 2).unwrap()
        ));
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and 9588 NAND"]
    fn batches_match_single_steps_including_delay_slots_and_stack() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut machine =
            crate::bbk9588::machine::Machine::new(crate::firmware::load_9588(&root).unwrap())
                .unwrap();
        let k = Kernel::for_board(Board::Model9588).unwrap();
        for _ in 0..600 {
            machine.run_frame();
            if matches_code(&machine.bus.ram, k.plot, 32, k.plot_hash) {
                break;
            }
        }
        let mut bus = Bus::new();
        let mut reference = Bus::new();
        for b in [&mut bus, &mut reference] {
            b.ram[..0x130000].copy_from_slice(&machine.bus.ram[..0x130000]);
            b.ram[k.reverse] = 1;
            b.write_phys(0x500018, 4, 480);
            b.write_phys(0x500044, 4, 0x8050_1000);
        }
        for pc in [
            k.copy,
            k.plot + GET,
            k.plot + PUT,
            k.plot + KEYED,
            k.plot + PANEL,
        ] {
            for limit in [51, 2000] {
                for mask in [0, 1, 3] {
                    for b in [&mut bus, &mut reference] {
                        b.ram[0x501000..0x504000].fill(0x37);
                        for i in 0..16 {
                            b.write_phys(
                                0x502000 + i * 2,
                                2,
                                if mask & (1 << (i % 2)) != 0 {
                                    0x1234
                                } else {
                                    0x6000 + i
                                },
                            );
                        }
                    }
                    let mut cpu = Cpu::new(pc);
                    let r = &mut cpu.gpr;
                    r[3] = 0x8050_1000;
                    r[5] = 0x8050_2000;
                    r[6] = if pc == k.copy { 31 } else { 224 };
                    r[7] = if pc == k.copy { u32::MAX } else { 0xa050_1000 };
                    r[9] = 239;
                    r[16] = 0x8050_2000;
                    r[18] = 2;
                    r[19] = 5;
                    r[20] = 16;
                    r[21] = if pc == k.plot + KEYED {
                        0x1234
                    } else {
                        0x8050_0000
                    };
                    r[22] = 16;
                    r[23] = 3;
                    r[29] = 0x8050_4000;
                    r[30] = 0x8050_0000;
                    let mut slow = Cpu::new(pc);
                    slow.gpr = cpu.gpr;
                    cpu.cp0.write(reg::COMPARE, limit);
                    let clocks = cpu.blit(&mut bus, k, 3000).unwrap();
                    assert!(clocks > 0 && clocks <= u64::from(limit));
                    for _ in 0..cpu.instructions {
                        slow.step(&mut reference);
                    }
                    assert_eq!(cpu.pc, slow.pc, "loop at {pc:x}");
                    assert_eq!(cpu.gpr, slow.gpr, "loop at {pc:x}");
                    assert_eq!(cpu.in_delay_slot, slow.in_delay_slot);
                    assert!(!slow.branch_pending);
                    assert_eq!(
                        bus.ram[0x500000..0x504000],
                        reference.ram[0x500000..0x504000]
                    );
                }
            }
        }
        let mut cpu = Cpu::new(k.copy);
        cpu.gpr[3] = 0x8050_1000;
        cpu.gpr[5] = 0x8050_2000;
        cpu.gpr[6] = 99;
        cpu.gpr[7] = u32::MAX;
        bus.ram[(k.copy & 0x1fff_ffff) as usize + 23] ^= 1;
        assert!(cpu.blit(&mut bus, k, 500).is_none());
        assert_eq!(cpu.instructions, 0);
    }
}
