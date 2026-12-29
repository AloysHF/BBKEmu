//! MIPS32 interpreter for the Ingenic XBurstR1 (JZ4740).
//!
//! The integer decode follows the JZ4740's MIPS32 R1 instruction set. Unlike
//! an HLE core, this one routes every fetch and data access through the CP0
//! and TLB, raises real exceptions, and implements the coprocessor-0
//! instructions the loader, U-Boot and C200 rely on to bring up paging.

pub(super) mod blit;
mod mips16;
mod mxu;
use super::bus::{Bus, Translate};
use super::cp0::{exc, reg as c0, Cp0};
use super::tlb::Tlb;

/// A raised exception that must be taken through CP0.
#[derive(Clone, Copy, Debug)]
struct Fault {
    code: u32,
    /// Virtual address for BadVAddr (0 when irrelevant).
    badvaddr: u32,
}

/// MIPS32 CPU state.
pub struct Cpu {
    /// General-purpose registers; R0 is always zero.
    pub gpr: [u32; 32],
    pub pc: u32,
    pub hi: u32,
    pub lo: u32,
    /// CP0 and TLB.
    pub cp0: Cp0,
    pub tlb: Tlb,
    /// A branch is pending; the next instruction is its delay slot.
    branch_pending: bool,
    branch_target: u32,
    /// The instruction currently executing is a delay slot (for Cause.BD).
    in_delay_slot: bool,
    /// The CPU halted (BREAK or a fatal fault).
    pub halted: bool,
    /// Retired instructions, for diagnostics.
    pub instructions: u64,
    /// Exceptions taken so far: (faulting PC, Cause.ExcCode).
    pub faults: Vec<(u32, u32)>,
    /// MXU vector registers X0..X15 plus the control register X16.
    pub mxu: [u32; 17],
    /// A branch-likely that was not taken nullifies its delay slot.
    skip_delay: bool,
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new(0x8000_0004)
    }
}

impl Cpu {
    pub fn new(reset_pc: u32) -> Self {
        Self {
            gpr: [0; 32],
            pc: reset_pc,
            hi: 0,
            lo: 0,
            cp0: Cp0::new(),
            tlb: Tlb::new(),
            branch_pending: false,
            branch_target: 0,
            in_delay_slot: false,
            halted: false,
            instructions: 0,
            faults: Vec::new(),
            mxu: [0; 17],
            skip_delay: false,
        }
    }

    #[inline]
    fn r(&self, reg: usize) -> u32 {
        if reg == 0 {
            0
        } else {
            self.gpr[reg]
        }
    }

    #[inline]
    fn w(&mut self, reg: usize, value: u32) {
        if reg != 0 {
            self.gpr[reg] = value;
        }
    }

    /// Execute one instruction.
    pub fn step(&mut self, bus: &mut Bus) {
        if self.halted {
            return;
        }

        // Deliver an enabled external interrupt before the next instruction,
        // except inside a branch delay slot. `in_delay_slot` still describes
        // the instruction that just ran, so the interrupt is never taken with
        // BD set: the return address is the instruction about to execute.
        if !self.branch_pending && !self.cp0.wait_blocks() && self.cp0.interrupt_pending() {
            let vector = self.cp0.raise(exc::INT, self.pc, false);
            self.pc = vector;
            self.branch_pending = false;
            self.in_delay_slot = false;
        }

        // A WAIT that still blocks consumes no further steps.
        if self.cp0.wait_blocks() {
            return;
        }

        let pc = self.pc;
        let physical = match bus.translate(pc, false, &self.cp0, &self.tlb) {
            Translate::Physical(p) => p,
            other => {
                let code = match other {
                    Translate::Adel | Translate::Tlbl => exc::TLBL,
                    _ => exc::ADEL,
                };
                self.take_fault(Fault { code, badvaddr: pc }, pc);
                return;
            }
        };
        if bus.big_endian && pc & 1 != 0 {
            if let Err(fault) = self.step16(bus, physical) {
                self.take_fault(fault, pc);
            }
            return;
        }
        let instr = bus.read_phys(physical, 4);

        self.retire(instr, bus, pc);
    }

    // Directly mapped instruction fetches can share a single interrupt
    // check up to the next peripheral, CP0 operation or Count match.
    pub(super) fn run_direct(&mut self, bus: &mut Bus, limit: u64) -> u64 {
        if self.cp0.interrupt_pending() || self.cp0.waiting {
            return 0;
        }
        let limit = limit.min(self.cp0.cycles_to_compare());
        let mut count = 0;
        while count < limit {
            let pc = self.pc;
            if !(0x8000_0000..0x8200_0000).contains(&pc)
                || pc & 3 != 0
                || (count != 0 && super::hle::hook_candidate(pc))
            {
                break;
            }
            let i = (pc & 0x01ff_fffc) as usize;
            let instr = u32::from_le_bytes(bus.ram[i..i + 4].try_into().unwrap());
            if instr >> 26 == 0x10 {
                break;
            }
            bus.trace_pc = pc;
            self.retire(instr, bus, pc);
            count += 1;
            bus.elapsed += 1;
            if bus.resample_irq || self.halted {
                break;
            }
        }
        if count > 0 {
            self.cp0.advance_count(count);
        }
        count
    }

    #[inline(always)]
    fn retire(&mut self, instr: u32, bus: &mut Bus, pc: u32) {
        // Apply a pending branch: the instruction at `pc` is its delay slot.
        let was_delay = self.branch_pending;
        self.in_delay_slot = was_delay;
        let mut next_pc = if was_delay {
            self.branch_pending = false;
            self.branch_target
        } else {
            pc.wrapping_add(4)
        };

        let fault = self.execute(instr, bus, pc);
        if std::mem::take(&mut self.skip_delay) && !was_delay {
            // A branch-likely that fell through skips its delay slot.
            next_pc = pc.wrapping_add(8);
        }
        self.gpr[0] = 0;
        self.instructions += 1;
        self.pc = next_pc;

        if let Some(fault) = fault {
            self.take_fault(fault, pc);
        }
    }

    /// Raise an exception through CP0, redirecting the PC to its vector.
    fn take_fault(&mut self, fault: Fault, epc: u32) {
        if self.faults.len() < 4096 {
            self.faults.push((epc, fault.code));
        }
        if fault.badvaddr != 0 || fault.code == exc::ADEL || fault.code == exc::ADES {
            self.cp0.write(c0::BADVADDR, fault.badvaddr);
        }
        let vector = self.cp0.raise(fault.code, epc, self.in_delay_slot);
        self.pc = vector;
        self.branch_pending = false;
        self.in_delay_slot = false;
    }

    /// Branch with a 16-bit signed offset relative to the instruction after
    /// the branch. `self.pc` still points at the branch while `execute` runs,
    /// so the base is `pc + 4`.
    fn branch(&mut self, offset: i32) {
        self.branch_pending = true;
        self.branch_target = self
            .pc
            .wrapping_add(4)
            .wrapping_add(((offset as i64) << 2) as u32);
    }

    /// Jump to an absolute target with a delay slot.
    fn jump(&mut self, target: u32) {
        self.branch_pending = true;
        self.branch_target = target;
    }

    /// A branch-likely: take the branch when `condition` holds, otherwise
    /// nullify the delay slot.
    fn branch_likely(&mut self, condition: bool, offset: i32) {
        if condition {
            self.branch(offset);
        } else {
            self.skip_delay = true;
        }
    }

    /// Return from a host trap: continue at `ra` as if the trapped function
    /// had just returned.
    pub(super) fn return_from_hook(&mut self) {
        self.pc = self.r(31);
        self.branch_pending = false;
        self.in_delay_slot = false;
        self.skip_delay = false;
    }

    /// Translate and validate a data access, returning its physical address
    /// or a fault.
    #[inline]
    fn data_addr(&self, bus: &Bus, vaddr: u32, size: u32, store: bool) -> Result<u32, Fault> {
        if vaddr & (size - 1) != 0 {
            return Err(Fault {
                code: if store { exc::ADES } else { exc::ADEL },
                badvaddr: vaddr,
            });
        }
        match bus.translate(vaddr, store, &self.cp0, &self.tlb) {
            Translate::Physical(p) => Ok(p),
            Translate::Tlbl => Err(Fault {
                code: exc::TLBL,
                badvaddr: vaddr,
            }),
            Translate::Tlbs => Err(Fault {
                code: exc::TLBS,
                badvaddr: vaddr,
            }),
            Translate::Adel => Err(Fault {
                code: exc::ADEL,
                badvaddr: vaddr,
            }),
            Translate::Ades => Err(Fault {
                code: exc::ADES,
                badvaddr: vaddr,
            }),
        }
    }

    #[inline]
    fn load(
        &mut self,
        bus: &mut Bus,
        vaddr: u32,
        size: u32,
        signed: bool,
        rt: usize,
    ) -> Result<(), Fault> {
        let phys = self.data_addr(bus, vaddr, size, false)?;
        let raw = bus.read_phys(phys, size);
        let value = if signed {
            match size {
                1 => raw as i8 as i32 as u32,
                2 => raw as i16 as i32 as u32,
                _ => raw,
            }
        } else {
            raw
        };
        self.w(rt, value);
        Ok(())
    }

    #[inline]
    fn store(&mut self, bus: &mut Bus, vaddr: u32, size: u32, rt: usize) -> Result<(), Fault> {
        let phys = self.data_addr(bus, vaddr, size, true)?;
        let value = self.r(rt);
        bus.write_phys(phys, size, value);
        Ok(())
    }

    /// Decode and execute one instruction. Returns a fault to be taken after
    /// the delay slot and PC update.
    #[inline(always)]
    fn execute(&mut self, instr: u32, bus: &mut Bus, pc: u32) -> Option<Fault> {
        if instr == 0 {
            return None; // SLL $zero, $zero, 0 == NOP
        }
        let op = (instr >> 26) & 0x3f;
        let rs = ((instr >> 21) & 0x1f) as usize;
        let rt = ((instr >> 16) & 0x1f) as usize;
        let rd = ((instr >> 11) & 0x1f) as usize;
        let imm = instr as i16 as i32;
        let imm_u = instr as u16 as u32;

        match op {
            0x00 => self.execute_special(instr, rs, rt, rd),
            0x01 => {
                // REGIMM
                match rt as u32 {
                    0x00 => {
                        if (self.r(rs) as i32) < 0 {
                            self.branch(imm);
                        }
                    }
                    0x01 => {
                        if (self.r(rs) as i32) >= 0 {
                            self.branch(imm);
                        }
                    }
                    0x02 => self.branch_likely((self.r(rs) as i32) < 0, imm),
                    0x03 => self.branch_likely((self.r(rs) as i32) >= 0, imm),
                    0x10 => {
                        self.w(31, self.pc.wrapping_add(8));
                        if (self.r(rs) as i32) < 0 {
                            self.branch(imm);
                        }
                    }
                    0x11 => {
                        self.w(31, self.pc.wrapping_add(8));
                        if (self.r(rs) as i32) >= 0 {
                            self.branch(imm);
                        }
                    }
                    0x12 => {
                        self.w(31, self.pc.wrapping_add(8));
                        self.branch_likely((self.r(rs) as i32) < 0, imm);
                    }
                    0x13 => {
                        self.w(31, self.pc.wrapping_add(8));
                        self.branch_likely((self.r(rs) as i32) >= 0, imm);
                    }
                    _ => {
                        return Some(Fault {
                            code: exc::RI,
                            badvaddr: pc,
                        })
                    }
                }
                None
            }
            0x02 => {
                // J
                let target = (pc & 0xf000_0000) | ((instr & 0x03ff_ffff) << 2);
                self.jump(target);
                None
            }
            0x03 | 0x1d if op == 3 || bus.big_endian => {
                // JALX switches to compressed mode after the delay slot.
                self.w(31, self.pc.wrapping_add(8));
                let target = (pc & 0xf000_0000) | ((instr & 0x03ff_ffff) << 2);
                self.jump(target | u32::from(instr >> 26 == 0x1d));
                None
            }
            0x04 => {
                if self.r(rs) == self.r(rt) {
                    self.branch(imm);
                }
                None
            }
            0x05 => {
                if self.r(rs) != self.r(rt) {
                    self.branch(imm);
                }
                None
            }
            0x06 => {
                if (self.r(rs) as i32) <= 0 {
                    self.branch(imm);
                }
                None
            }
            0x07 => {
                if (self.r(rs) as i32) > 0 {
                    self.branch(imm);
                }
                None
            }
            0x08 => {
                // ADDI (wrapping; overflow not fatal for firmware)
                self.w(rt, self.r(rs).wrapping_add(imm as u32));
                None
            }
            0x09 => {
                self.w(rt, self.r(rs).wrapping_add(imm as u32));
                None
            }
            0x0a => {
                self.w(rt, ((self.r(rs) as i32) < imm) as u32);
                None
            }
            0x0b => {
                self.w(rt, (self.r(rs) < imm as u32) as u32);
                None
            }
            0x0c => {
                self.w(rt, self.r(rs) & imm_u);
                None
            }
            0x0d => {
                self.w(rt, self.r(rs) | imm_u);
                None
            }
            0x0e => {
                self.w(rt, self.r(rs) ^ imm_u);
                None
            }
            0x0f => {
                self.w(rt, imm_u << 16);
                None
            }
            0x10 => self.execute_cop0(bus, instr, rs, rt, rd, pc),
            0x14 => {
                // BEQL
                self.branch_likely(self.r(rs) == self.r(rt), imm);
                None
            }
            0x15 => {
                // BNEL
                self.branch_likely(self.r(rs) != self.r(rt), imm);
                None
            }
            0x16 => {
                // BLEZL
                self.branch_likely((self.r(rs) as i32) <= 0, imm);
                None
            }
            0x17 => {
                // BGTZL
                self.branch_likely((self.r(rs) as i32) > 0, imm);
                None
            }
            0x1c => self.execute_special2(instr, bus, rs, rt, rd, pc),
            0x1f => self.execute_special3(instr, rs, rt, rd, pc),
            0x2f => None, // CACHE: caches are not modelled; firmware only probes them
            0x20 => self
                .load(bus, self.r(rs).wrapping_add(imm as u32), 1, true, rt)
                .err(),
            0x21 => self
                .load(bus, self.r(rs).wrapping_add(imm as u32), 2, true, rt)
                .err(),
            0x22 => self.load_unaligned(bus, self.r(rs).wrapping_add(imm as u32), rt, false),
            0x23 => self
                .load(bus, self.r(rs).wrapping_add(imm as u32), 4, false, rt)
                .err(),
            0x24 => self
                .load(bus, self.r(rs).wrapping_add(imm as u32), 1, false, rt)
                .err(),
            0x25 => self
                .load(bus, self.r(rs).wrapping_add(imm as u32), 2, false, rt)
                .err(),
            0x26 => self.load_unaligned(bus, self.r(rs).wrapping_add(imm as u32), rt, true),
            0x28 => self
                .store(bus, self.r(rs).wrapping_add(imm as u32), 1, rt)
                .err(),
            0x29 => self
                .store(bus, self.r(rs).wrapping_add(imm as u32), 2, rt)
                .err(),
            0x2a => self.store_unaligned(bus, self.r(rs).wrapping_add(imm as u32), rt, false),
            0x2b => self
                .store(bus, self.r(rs).wrapping_add(imm as u32), 4, rt)
                .err(),
            0x2e => self.store_unaligned(bus, self.r(rs).wrapping_add(imm as u32), rt, true),
            0x30 => {
                // LL: plain load; single CPU, reservation always holds
                self.load(bus, self.r(rs).wrapping_add(imm as u32), 4, false, rt)
                    .err()
            }
            0x33 => None, // PREF
            0x38 => {
                // SC: store and report success
                let result = self.store(bus, self.r(rs).wrapping_add(imm as u32), 4, rt);
                if result.is_ok() {
                    self.w(rt, 1);
                }
                result.err()
            }
            _ => Some(Fault {
                code: exc::RI,
                badvaddr: pc,
            }),
        }
    }

    #[inline(always)]
    fn execute_special(&mut self, instr: u32, rs: usize, rt: usize, rd: usize) -> Option<Fault> {
        let funct = instr & 0x3f;
        let shamt = (instr >> 6) & 0x1f;
        match funct {
            0x00 => self.w(rd, self.r(rt) << shamt),
            0x02 => self.w(rd, self.r(rt) >> shamt),
            0x03 => self.w(rd, ((self.r(rt) as i32) >> shamt) as u32),
            0x04 => self.w(rd, self.r(rt) << (self.r(rs) & 0x1f)),
            0x06 => self.w(rd, self.r(rt) >> (self.r(rs) & 0x1f)),
            0x07 => self.w(rd, ((self.r(rt) as i32) >> (self.r(rs) & 0x1f)) as u32),
            0x08 => {
                let t = self.r(rs);
                self.jump(t);
            }
            0x09 => {
                let t = self.r(rs);
                self.w(rd, self.pc.wrapping_add(8));
                self.jump(t);
            }
            0x0a => {
                if self.r(rt) == 0 {
                    self.w(rd, self.r(rs));
                }
            }
            0x0b => {
                if self.r(rt) != 0 {
                    self.w(rd, self.r(rs));
                }
            }
            0x0c => {
                return Some(Fault {
                    code: exc::SYSCALL,
                    badvaddr: 0,
                })
            }
            0x0d => {
                self.halted = true;
            }
            0x0f => {} // SYNC
            0x10 => self.w(rd, self.hi),
            0x11 => self.hi = self.r(rs),
            0x12 => self.w(rd, self.lo),
            0x13 => self.lo = self.r(rs),
            0x18 => {
                let result = (self.r(rs) as i32 as i64) * (self.r(rt) as i32 as i64);
                self.hi = (result >> 32) as u32;
                self.lo = result as u32;
            }
            0x19 => {
                let result = (self.r(rs) as u64) * (self.r(rt) as u64);
                self.hi = (result >> 32) as u32;
                self.lo = result as u32;
            }
            0x1a => {
                let n = self.r(rs) as i32;
                let d = self.r(rt) as i32;
                if d != 0 && !(n == i32::MIN && d == -1) {
                    self.lo = (n / d) as u32;
                    self.hi = (n % d) as u32;
                }
            }
            0x1b => {
                let n = self.r(rs);
                let d = self.r(rt);
                if let Some(q) = n.checked_div(d) {
                    self.lo = q;
                    self.hi = n % d;
                }
            }
            0x20 => self.w(rd, self.r(rs).wrapping_add(self.r(rt))),
            0x21 => self.w(rd, self.r(rs).wrapping_add(self.r(rt))),
            0x22 => self.w(rd, self.r(rs).wrapping_sub(self.r(rt))),
            0x23 => self.w(rd, self.r(rs).wrapping_sub(self.r(rt))),
            0x24 => self.w(rd, self.r(rs) & self.r(rt)),
            0x25 => self.w(rd, self.r(rs) | self.r(rt)),
            0x26 => self.w(rd, self.r(rs) ^ self.r(rt)),
            0x27 => self.w(rd, !(self.r(rs) | self.r(rt))),
            0x2a => self.w(rd, ((self.r(rs) as i32) < (self.r(rt) as i32)) as u32),
            0x2b => self.w(rd, (self.r(rs) < self.r(rt)) as u32),
            0x34 => {
                return Some(Fault {
                    code: exc::TR,
                    badvaddr: 0,
                })
            }
            _ => {
                return Some(Fault {
                    code: exc::RI,
                    badvaddr: 0,
                })
            }
        }
        None
    }

    fn execute_special2(
        &mut self,
        instr: u32,
        bus: &mut Bus,
        rs: usize,
        rt: usize,
        rd: usize,
        pc: u32,
    ) -> Option<Fault> {
        let funct = instr & 0x3f;
        // The MXU extension lives in the SPECIAL2 space. The multiply-accumulate
        // opcodes are shared with the scalar instructions and selected by bits
        // 15:14 = 10; every other function code not handled below belongs to it.
        let mxu_shared = matches!(funct, 0x00 | 0x01 | 0x04 | 0x05) && (instr & 0xc000) == 0x8000;
        if mxu_shared || matches!(funct, 0x2e | 0x2f) {
            return match self.mxu_exec(bus, instr) {
                Ok(true) => None,
                Ok(false) => Some(Fault {
                    code: exc::RI,
                    badvaddr: pc,
                }),
                Err(fault) => Some(fault),
            };
        }
        match funct {
            0x00 => {
                let a = self.r(rs) as i64;
                let b = self.r(rt) as i64;
                let acc = ((self.hi as i64) << 32) | (self.lo as i64);
                let result = acc.wrapping_add(a * b);
                self.hi = (result >> 32) as u32;
                self.lo = result as u32;
            }
            0x01 => {
                let a = self.r(rs) as u64;
                let b = self.r(rt) as u64;
                let acc = ((self.hi as u64) << 32) | (self.lo as u64);
                let result = acc.wrapping_add(a * b);
                self.hi = (result >> 32) as u32;
                self.lo = result as u32;
            }
            0x02 => {
                self.w(
                    rd,
                    (self.r(rs) as i32).wrapping_mul(self.r(rt) as i32) as u32,
                );
            }
            0x04 => {
                let a = self.r(rs) as i64;
                let b = self.r(rt) as i64;
                let acc = ((self.hi as i64) << 32) | (self.lo as i64);
                let result = acc.wrapping_sub(a * b);
                self.hi = (result >> 32) as u32;
                self.lo = result as u32;
            }
            0x05 => {
                let a = self.r(rs) as u64;
                let b = self.r(rt) as u64;
                let acc = ((self.hi as u64) << 32) | (self.lo as u64);
                let result = acc.wrapping_sub(a * b);
                self.hi = (result >> 32) as u32;
                self.lo = result as u32;
            }
            0x20 => self.w(rd, self.r(rs).leading_zeros()),
            0x21 => self.w(rd, (!self.r(rs)).leading_zeros()),
            _ => match self.mxu_exec(bus, instr) {
                Ok(true) => {}
                Ok(false) | Err(_) => {
                    return Some(Fault {
                        code: exc::RI,
                        badvaddr: pc,
                    })
                }
            },
        }
        None
    }

    /// SPECIAL3: bit-field insert/extract and byte/halfword sign operations.
    fn execute_special3(
        &mut self,
        instr: u32,
        rs: usize,
        rt: usize,
        rd: usize,
        pc: u32,
    ) -> Option<Fault> {
        let funct = instr & 0x3f;
        let shamt = (instr >> 6) & 0x1f;
        match funct {
            0x00 => {
                // EXT rt, rs, pos, size: size = rd + 1
                let pos = shamt;
                let size = rd as u32 + 1;
                let mask = if size >= 32 {
                    u32::MAX
                } else {
                    (1u32 << size) - 1
                };
                self.w(rt, (self.r(rs) >> pos) & mask);
            }
            0x04 => {
                // INS rt, rs, pos, size: pos = shamt, msb = rd
                let pos = shamt;
                let msb = rd as u32;
                if msb < pos {
                    return Some(Fault {
                        code: exc::RI,
                        badvaddr: pc,
                    });
                }
                let size = msb - pos + 1;
                let mask = if size >= 32 {
                    u32::MAX
                } else {
                    (1u32 << size) - 1
                };
                let field = mask.checked_shl(pos).unwrap_or(0);
                self.w(rt, (self.r(rt) & !field) | ((self.r(rs) & mask) << pos));
            }
            0x20 => match shamt {
                0x02 => {
                    // WSBH
                    let v = self.r(rt);
                    self.w(rd, ((v & 0x00ff_00ff) << 8) | ((v & 0xff00_ff00) >> 8));
                }
                0x10 => self.w(rd, self.r(rt) as u8 as i8 as i32 as u32), // SEB
                0x18 => self.w(rd, self.r(rt) as u16 as i16 as i32 as u32), // SEH
                _ => {
                    return Some(Fault {
                        code: exc::RI,
                        badvaddr: pc,
                    })
                }
            },
            _ => {
                return Some(Fault {
                    code: exc::RI,
                    badvaddr: pc,
                })
            }
        }
        None
    }

    /// Coprocessor-0: MFC0/MTC0 and the CO function field.
    fn execute_cop0(
        &mut self,
        bus: &mut Bus,
        instr: u32,
        rs: usize,
        rt: usize,
        rd: usize,
        pc: u32,
    ) -> Option<Fault> {
        let sel = (instr & 7) as u8;
        let reg_num = super::cp0::encode(rd as u8, sel);
        match rs {
            0x00 => {
                // MFC0
                let value = self.cp0.read(reg_num);
                self.w(rt, value);
                None
            }
            0x04 => {
                // MTC0
                let value = self.r(rt);
                self.cp0.write(reg_num, value);
                // The external IP2 line overrides software writes to Cause.
                if reg_num == c0::CAUSE {
                    bus.resample_irq = true;
                }
                if reg_num == c0::RANDOM {
                    self.tlb.set_random(value as usize);
                }
                None
            }
            0x0b => {
                // MFMC0: return Status and set/clear IE (di/ei).
                let status = self.cp0.status();
                self.w(rt, status);
                let next = if instr & (1 << 5) != 0 {
                    status | 1
                } else {
                    status & !1
                };
                self.cp0.write(c0::STATUS, next);
                None
            }
            0x10 => {
                // CO function (TLB / ERET / WAIT)
                let funct = instr & 0x3f;
                match funct {
                    0x01 => {
                        // TLBR
                        let index = (self.cp0.read(c0::INDEX) as usize) & 0x3f;
                        if index < 32 {
                            self.cp0.write(c0::ENTRYLO0, 0); // overwritten below
                            self.cp0.write(c0::ENTRYLO1, 0);
                            let (hi, lo0, lo1, mask) = self.tlb.raw(index);
                            self.cp0.write(c0::ENTRYHI, hi);
                            self.cp0.write(c0::PAGEGRAD, mask);
                            self.cp0.write(c0::ENTRYLO0, lo0);
                            self.cp0.write(c0::ENTRYLO1, lo1);
                        }
                        None
                    }
                    0x02 | 0x06 => {
                        // TLBWI / TLBWR
                        let hi = self.cp0.read(c0::ENTRYHI);
                        let lo0 = self.cp0.read(c0::ENTRYLO0);
                        let lo1 = self.cp0.read(c0::ENTRYLO1);
                        let mask = self.cp0.read(c0::PAGEGRAD);
                        if funct == 0x02 {
                            let index = (self.cp0.read(c0::INDEX) as usize) & 0x3f;
                            self.tlb.write_indexed(index, hi, lo0, lo1, mask);
                        } else {
                            self.tlb.write_random(hi, lo0, lo1, mask);
                            self.cp0.step_random();
                        }
                        None
                    }
                    0x08 => {
                        // TLBP: probe; index or 0x8000_0000 on miss
                        let hi = self.cp0.read(c0::ENTRYHI);
                        let asid = (hi & 0xff) as u8;
                        let index = self.tlb.probe(hi >> 13, asid);
                        self.cp0.write(c0::INDEX, index);
                        None
                    }
                    0x18 => {
                        // ERET
                        let target = self.cp0.eret();
                        self.jump(target);
                        None
                    }
                    0x10 if self.cp0.legacy => {
                        // RFE restores the previous mode in the JR delay slot.
                        let status = self.cp0.status();
                        self.cp0
                            .write(c0::STATUS, (status & !15) | ((status >> 2) & 15));
                        None
                    }
                    0x38 if self.cp0.legacy => {
                        self.cp0.waiting = true;
                        None
                    }
                    0x20 => {
                        // WAIT
                        self.cp0.waiting = true;
                        None
                    }
                    _ => Some(Fault {
                        code: exc::RI,
                        badvaddr: pc,
                    }),
                }
            }
            _ => Some(Fault {
                code: exc::CPU,
                badvaddr: pc,
            }),
        }
    }

    fn load_unaligned(
        &mut self,
        bus: &mut Bus,
        vaddr: u32,
        rt: usize,
        right: bool,
    ) -> Option<Fault> {
        let aligned = vaddr & !3;
        let byte = (vaddr & 3) ^ if bus.big_endian { 3 } else { 0 };
        let phys = match self.data_addr(bus, aligned, 4, false) {
            Ok(p) => p,
            Err(f) => return Some(f),
        };
        let mem = bus.read_phys(phys, 4);
        let cur = self.r(rt);
        let value = if right {
            match byte {
                0 => mem,
                1 => (cur & 0xff00_0000) | (mem >> 8),
                2 => (cur & 0xffff_0000) | (mem >> 16),
                _ => (cur & 0xffff_ff00) | (mem >> 24),
            }
        } else {
            match byte {
                0 => (mem << 24) | (cur & 0x00ff_ffff),
                1 => (mem << 16) | (cur & 0x0000_ffff),
                2 => (mem << 8) | (cur & 0x0000_00ff),
                _ => mem,
            }
        };
        self.w(rt, value);
        None
    }

    fn store_unaligned(
        &mut self,
        bus: &mut Bus,
        vaddr: u32,
        rt: usize,
        right: bool,
    ) -> Option<Fault> {
        let aligned = vaddr & !3;
        let byte = (vaddr & 3) ^ if bus.big_endian { 3 } else { 0 };
        let phys = match self.data_addr(bus, aligned, 4, true) {
            Ok(p) => p,
            Err(f) => return Some(f),
        };
        let mem = bus.read_phys(phys, 4);
        let value = self.r(rt);
        let result = if right {
            match byte {
                0 => value,
                1 => (mem & 0x0000_00ff) | (value << 8),
                2 => (mem & 0x0000_ffff) | (value << 16),
                _ => (mem & 0x00ff_ffff) | (value << 24),
            }
        } else {
            match byte {
                0 => (mem & 0xffff_ff00) | (value >> 24),
                1 => (mem & 0xffff_0000) | (value >> 16),
                2 => (mem & 0xff00_0000) | (value >> 8),
                _ => value,
            }
        };
        bus.write_phys(phys, 4, result);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cpu_with_code(code: &[u32]) -> Cpu {
        let mut bus = Bus::new();
        for (i, &word) in code.iter().enumerate() {
            bus.load_phys((i * 4) as u32, &word.to_le_bytes());
        }
        let _ = bus;
        Cpu::new(0x8000_0000) // kseg0 -> physical 0; callers build their own bus
    }

    #[test]
    fn pointread_batch_preserves_delay_slot_and_stops_for_compare_cp0_and_hooks() {
        let mut bus = Bus::new();
        let code = [
            0x2408_0003u32, // li t0,3
            0x2508_ffff,    // addiu t0,t0,-1
            0x1500_fffe,    // bnez t0,-2
            0x2529_0001,    // addiu t1,t1,1 (delay)
            0x400a_4800,    // mfc0 t2,Count
        ];
        for (i, word) in code.iter().enumerate() {
            bus.load_phys(i as u32 * 4, &word.to_le_bytes());
        }
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.cp0.write(c0::COUNT, 0);
        cpu.cp0.write(c0::COMPARE, 3);
        assert_eq!(cpu.run_direct(&mut bus, 100), 3);
        assert_eq!(cpu.pc, 0x8000_000c);
        assert_ne!(cpu.cp0.cause() & (1 << 15), 0);
        cpu.cp0.write(c0::COMPARE, 100);
        assert_eq!(cpu.run_direct(&mut bus, 100), 7);
        assert_eq!(cpu.gpr[9], 3);
        assert_eq!(bus.elapsed, 10);
        assert_eq!(cpu.pc, 0x8000_0010);
        assert_eq!(cpu.run_direct(&mut bus, 10), 0);
        cpu.step(&mut bus);
        assert_eq!(cpu.gpr[10], 10);
        cpu.pc = 0x8000_54fc;
        assert_eq!(cpu.run_direct(&mut bus, 10), 1);
        assert_eq!(cpu.pc, 0x8000_5500);
    }

    #[test]
    fn sltiu_sign_extends_before_unsigned_comparison() {
        let mut bus = Bus::new();
        // sltiu $t1, $t0, -1
        bus.load_phys(0, &0x2d09_ffffu32.to_le_bytes());
        for (input, expected) in [(0x10000, 1), (0xffff_fffe, 1), (u32::MAX, 0)] {
            let mut cpu = Cpu::new(0x8000_0000);
            cpu.gpr[8] = input;
            cpu.step(&mut bus);
            assert_eq!(cpu.r(9), expected);
        }
    }

    #[test]
    fn reset_cpu_starts_at_reset_vector() {
        let cpu = cpu_with_code(&[0]);
        assert_eq!(cpu.pc, 0x8000_0000);
        assert_eq!(cpu.r(0), 0);
    }

    #[test]
    fn addiu_and_nop_advance_pc() {
        let mut bus = Bus::new();
        bus.load_phys(0, &(0x09u32 << 26 | 8 << 16 | 0x1234).to_le_bytes());
        bus.load_phys(4, &0u32.to_le_bytes());
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.step(&mut bus);
        assert_eq!(cpu.r(8), 0x1234);
        assert_eq!(cpu.pc, 0x8000_0004);
        cpu.step(&mut bus);
        assert_eq!(cpu.pc, 0x8000_0008);
    }

    #[test]
    fn jal_sets_ra_and_honours_delay_slot() {
        let mut bus = Bus::new();
        bus.load_phys(0, &(0x03u32 << 26 | 0x04).to_le_bytes()); // JAL 0x10
        bus.load_phys(4, &0u32.to_le_bytes()); // delay slot
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.step(&mut bus);
        assert_eq!(cpu.r(31), 0x8000_0008);
        cpu.step(&mut bus);
        assert_eq!(cpu.pc, 0x8000_0010);
    }

    #[test]
    fn branch_targets_are_relative_to_the_delay_slot() {
        let mut bus = Bus::new();
        // BEQ $zero, $zero, +3: target is 0x10, not 0x0c.
        bus.load_phys(0, &(0x04u32 << 26 | 3).to_le_bytes());
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.step(&mut bus);
        assert_eq!(cpu.pc, 0x8000_0004, "delay slot executes next");
        cpu.step(&mut bus);
        assert_eq!(cpu.pc, 0x8000_0010, "branch target skips three words");
    }

    #[test]
    fn a_syscall_raises_through_cp0() {
        let mut bus = Bus::new();
        bus.load_phys(0, &0x0cu32.to_le_bytes()); // SYSCALL
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.step(&mut bus);
        // BEV=1 vector at 0xbfc0_0200; PC becomes that after the fault.
        assert_eq!(cpu.pc, 0xbfc0_0200);
        assert_eq!(cpu.cp0.epc(), 0x8000_0000);
    }

    /// An interrupt taken on the instruction after a delay slot has nothing
    /// to do with that delay slot: `EPC` is the instruction about to run and
    /// `Cause.BD` is clear, even though the delay slot was the instruction
    /// executed last.
    #[test]
    fn an_interrupt_after_a_delay_slot_clears_bd_and_keeps_the_epc() {
        let mut bus = Bus::new();
        // BEQ $zero, $zero, +2: branch to 0x8000_000c through its delay slot.
        bus.load_phys(0, &(0x04u32 << 26 | 2).to_le_bytes());
        bus.load_phys(4, &0u32.to_le_bytes());
        bus.load_phys(8, &0u32.to_le_bytes());
        bus.load_phys(0xc, &0u32.to_le_bytes());
        let mut cpu = Cpu::new(0x8000_0000);
        // IE + IM2, EXL clear.
        cpu.cp0.write(c0::STATUS, 0x0000_0401);

        cpu.step(&mut bus);
        cpu.step(&mut bus); // delay slot
        assert_eq!(cpu.pc, 0x8000_000c);
        cpu.cp0.set_irq(10);
        cpu.step(&mut bus); // interrupt is taken before the target runs

        assert_eq!(cpu.cp0.epc(), 0x8000_000c);
        assert_eq!(
            cpu.cp0.cause() & (1 << 31),
            0,
            "interrupt after a delay slot must not set Cause.BD"
        );
        // The step delivers the interrupt (BEV clear -> 0x8000_0180) and then
        // runs the first instruction at the vector, leaving PC one word on.
        assert_eq!(cpu.pc, 0x8000_0184);
    }

    #[test]
    fn load_word_through_kseg0() {
        let mut bus = Bus::new();
        bus.load_phys(0, &(0x23u32 << 26 | 4 << 21 | 8 << 16).to_le_bytes()); // LW $t0, 0($a0)
        bus.load_phys(0x100, &0xcafe_babeu32.to_le_bytes());
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.gpr[4] = 0x8000_0100; // kseg0 -> phys 0x100
        cpu.step(&mut bus);
        assert_eq!(cpu.r(8), 0xcafe_babe);
    }

    #[test]
    fn an_unknown_instruction_raises_reserved_instruction() {
        let mut bus = Bus::new();
        bus.load_phys(0, &0xfc00_0000u32.to_le_bytes());
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.step(&mut bus);
        assert_eq!(cpu.pc, 0xbfc0_0200);
    }

    #[test]
    fn special3_ext_ins_and_bitfield_reverse_operations() {
        // ext t0, t1, 8, 8
        let ext: u32 = (0x1f << 26) | (9 << 21) | (8 << 16) | (7 << 11) | (8 << 6);
        let mut bus = Bus::new();
        bus.load_phys(0, &ext.to_le_bytes());
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.gpr[9] = 0xaabb_ccdd;
        cpu.step(&mut bus);
        assert_eq!(cpu.gpr[8], 0xcc);

        // ins t0, t1, 8, 8
        let ins: u32 = (0x1f << 26) | (9 << 21) | (8 << 16) | (15 << 11) | (8 << 6) | 0x04;
        let mut bus = Bus::new();
        bus.load_phys(0, &ins.to_le_bytes());
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.gpr[8] = 0x1122_3344;
        cpu.gpr[9] = 0xffff_ffff;
        cpu.step(&mut bus);
        assert_eq!(cpu.gpr[8], 0x1122_ff44);

        // wsbh t0, t1
        let wsbh: u32 = (0x1f << 26) | (9 << 16) | (8 << 11) | (0x02 << 6) | 0x20;
        let mut bus = Bus::new();
        bus.load_phys(0, &wsbh.to_le_bytes());
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.gpr[9] = 0x1122_3344;
        cpu.step(&mut bus);
        assert_eq!(cpu.gpr[8], 0x2211_4433);

        // seb t0, t1 and seh t0, t1
        let seb: u32 = (0x1f << 26) | (9 << 16) | (8 << 11) | (0x10 << 6) | 0x20;
        let mut bus = Bus::new();
        bus.load_phys(0, &seb.to_le_bytes());
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.gpr[9] = 0x80;
        cpu.step(&mut bus);
        assert_eq!(cpu.gpr[8], 0xffff_ff80);

        let seh: u32 = (0x1f << 26) | (9 << 16) | (8 << 11) | (0x18 << 6) | 0x20;
        let mut bus = Bus::new();
        bus.load_phys(0, &seh.to_le_bytes());
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.gpr[9] = 0x8001;
        cpu.step(&mut bus);
        assert_eq!(cpu.gpr[8], 0xffff_8001);
    }

    #[test]
    fn branch_likely_nullifies_its_delay_slot_only_when_not_taken() {
        let beql: u32 = (0x14 << 26) | (8 << 21) | (9 << 16) | 2;
        let slot: u32 = (0x09 << 26) | (2 << 16) | 5; // addiu v0, zero, 5
        let target: u32 = (0x09 << 26) | (3 << 16) | 9; // addiu v1, zero, 9
        let mut bus = Bus::new();
        for (i, word) in [beql, slot, 0u32, target].iter().enumerate() {
            bus.load_phys((i * 4) as u32, &word.to_le_bytes());
        }
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.gpr[8] = 1;
        cpu.gpr[9] = 1;
        cpu.step(&mut bus);
        cpu.step(&mut bus);
        assert_eq!(cpu.pc, 0x8000_000c, "taken: skips to the target");
        assert_eq!(cpu.gpr[2], 5, "taken: delay slot runs");
        cpu.step(&mut bus);
        assert_eq!(cpu.gpr[3], 9);

        let mut bus = Bus::new();
        for (i, word) in [beql, slot, 0u32, target].iter().enumerate() {
            bus.load_phys((i * 4) as u32, &word.to_le_bytes());
        }
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.gpr[8] = 1;
        cpu.gpr[9] = 2;
        cpu.step(&mut bus);
        cpu.step(&mut bus);
        assert_eq!(cpu.pc, 0x8000_000c, "not taken: nullifies the delay slot");
        assert_eq!(cpu.gpr[2], 0, "not taken: delay slot skipped");
        cpu.step(&mut bus);
        assert_eq!(cpu.gpr[3], 9);
        assert!(cpu.faults.is_empty());
    }

    #[test]
    fn mfmc0_reads_status_and_toggles_interrupt_enable() {
        use super::super::cp0::reg;
        let ei: u32 = (0x10 << 26) | (0x0b << 21) | (8 << 16) | 0x20;
        let di: u32 = (0x10 << 26) | (0x0b << 21) | (8 << 16);
        let mut bus = Bus::new();
        bus.load_phys(0, &ei.to_le_bytes());
        bus.load_phys(4, &di.to_le_bytes());
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.cp0.write(reg::STATUS, 0x0000_8000);
        cpu.step(&mut bus);
        assert_eq!(cpu.gpr[8], 0x0000_8000);
        assert_eq!(cpu.cp0.status() & 1, 1, "ei sets IE");
        cpu.step(&mut bus);
        assert_eq!(cpu.cp0.status() & 1, 0, "di clears IE");
    }

    #[test]
    fn mxu_moves_registers_and_runs_vector_max() {
        let i2m = |xra: u32, rb: u32| (0x1c << 26) | (rb << 16) | (xra << 6) | 0x2f;
        let m2i = |xra: u32, rb: u32| (0x1c << 26) | (rb << 16) | (xra << 6) | 0x2e;
        // POOL00 sub=0: X3 = max(X1, X2)
        let pool = (0x1c << 26) | (2 << 14) | (1 << 10) | (3 << 6) | 0x03;
        let mut bus = Bus::new();
        for (i, word) in [i2m(1, 5), i2m(2, 6), i2m(16, 8), pool, m2i(3, 7)]
            .iter()
            .enumerate()
        {
            bus.load_phys((i * 4) as u32, &word.to_le_bytes());
        }
        let mut cpu = Cpu::new(0x8000_0000);
        cpu.gpr[5] = 5;
        cpu.gpr[6] = 9;
        cpu.gpr[8] = 1;
        for _ in 0..5 {
            cpu.step(&mut bus);
        }
        assert_eq!(cpu.mxu[1], 5);
        assert_eq!(cpu.mxu[2], 9);
        assert_eq!(cpu.mxu[3], 9);
        assert_eq!(cpu.gpr[7], 9);
        assert!(cpu.faults.is_empty());
    }
}
