//! Compressed instructions used by the big-endian firmware.
use super::{Bus, Cpu, Fault};

fn reg(n: u32) -> usize {
    [16, 17, 2, 3, 4, 5, 6, 7][n as usize & 7]
}
fn sx(n: u32, bits: u32) -> u32 {
    ((n << (32 - bits)) as i32 >> (32 - bits)) as u32
}
impl Cpu {
    pub(super) fn step16(&mut self, bus: &mut Bus, p: u32) -> Result<(), Fault> {
        let mut w = bus.read_phys(p & !1, 2);
        let pc = self.pc;
        let delay = self.branch_pending;
        self.branch_pending = false;
        self.in_delay_slot = delay;
        let extended = w >> 11 == 30;
        let prefix = if extended {
            let v = w;
            w = bus.read_phys((p & !1).wrapping_add(2), 2);
            v
        } else {
            0
        };
        let op = w >> 11;
        self.pc = if delay {
            self.branch_target
        } else {
            pc.wrapping_add(if extended || op == 3 { 4 } else { 2 })
        };
        let rx = reg(w >> 8);
        let ry = reg(w >> 5);
        let x = self.gpr[rx];
        let y = self.gpr[ry];
        let sp = self.gpr[29];
        let imm = ((prefix & 31) << 11) | (prefix & 0x7e0) | (w & 31);
        let off = |bits: u32, scale: u32| {
            if extended {
                sx(imm, 16)
            } else {
                (w & ((1 << bits) - 1)) << scale
            }
        };
        let simm = if extended { sx(imm, 16) } else { sx(w, 8) };
        let uimm = if extended { imm } else { w & 255 };
        let branch = self.pc.wrapping_add(simm << 1);
        let shift = |v: u32, n: u32, kind: u32| match kind {
            0 => v << n,
            2 => v >> n,
            _ => ((v as i32) >> n) as u32,
        };
        match op {
            0 => self.gpr[rx] = sp.wrapping_add(off(8, 2)),
            1 => self.gpr[rx] = (pc & !3).wrapping_add(off(8, 2)),
            2 => {
                self.pc = self
                    .pc
                    .wrapping_add(if extended { simm << 1 } else { sx(w, 11) << 1 })
            }
            3 => {
                let low = bus.read_phys((p & !1).wrapping_add(2), 2);
                self.gpr[31] = self.pc.wrapping_add(2);
                self.jump(
                    (pc & 0xf0000000)
                        | ((w & 31) << 23)
                        | ((w & 0x3e0) << 13)
                        | (low << 2)
                        | u32::from(w & 1024 == 0),
                );
            }
            4 | 5 => {
                if (x == 0) == (op == 4) {
                    self.pc = branch
                }
            }
            6 => {
                let n = if extended {
                    (prefix >> 6) & 31
                } else {
                    ((w >> 2).wrapping_sub(1) & 7) + 1
                };
                self.gpr[rx] = shift(y, n, w & 3)
            }
            8 => {
                self.gpr[ry] = x.wrapping_add(if extended {
                    sx(((prefix & 15) << 11) | (prefix & 0x7f0) | (w & 15), 15)
                } else {
                    sx(w, 4)
                })
            }
            9 => self.gpr[rx] = x.wrapping_add(simm),
            10 => self.gpr[24] = ((x as i32) < (uimm as i32)) as u32,
            11 => self.gpr[24] = (x < uimm) as u32,
            12 => match (w >> 8) & 7 {
                n @ 0..=1 => {
                    if (self.gpr[24] == 0) == (n == 0) {
                        self.pc = branch
                    }
                }
                2 => self.store(bus, sp.wrapping_add(off(8, 2)), 4, 31)?,
                3 => self.gpr[29] = sp.wrapping_add(if extended { simm } else { simm << 3 }),
                5 => self.gpr[((w & 24) | ((w >> 5) & 7)) as usize] = self.gpr[reg(w)],
                7 => self.gpr[ry] = self.r((w & 31) as usize),
                _ => self.halted = true,
            },
            13 => self.gpr[rx] = uimm,
            14 => self.gpr[24] = x ^ uimm,
            16..=22 | 24..=27 => {
                let scale = match op & 7 {
                    0 | 4 => 0,
                    1 | 5 => 1,
                    _ => 2,
                };
                let (base, r, bits) = match op {
                    18 | 26 => (sp, rx, 8),
                    22 => (pc & !3, rx, 8),
                    _ => (x, ry, 5),
                };
                let addr = base.wrapping_add(off(bits, scale));
                if op >= 24 {
                    self.store(bus, addr, 1 << scale, r)?
                } else {
                    self.load(bus, addr, 1 << scale, op < 18, r)?
                }
            }
            28 => {
                self.gpr[reg(w >> 2)] = if w & 2 == 0 {
                    x.wrapping_add(y)
                } else {
                    x.wrapping_sub(y)
                }
            }
            29 => match w & 31 {
                0 => {
                    let target = if w & 32 != 0 { self.gpr[31] } else { x };
                    if w & 64 != 0 {
                        self.gpr[31] = self.pc.wrapping_add(if w & 128 == 0 { 2 } else { 0 })
                    }
                    if w & 128 == 0 {
                        self.jump(target)
                    } else {
                        self.pc = target
                    }
                }
                2 => self.gpr[24] = ((x as i32) < (y as i32)) as u32,
                3 => self.gpr[24] = (x < y) as u32,
                4 | 6 | 7 => self.gpr[ry] = shift(y, x & 31, w & 3),
                10 => self.gpr[24] = x ^ y,
                11 => self.gpr[rx] = y.wrapping_neg(),
                12 => self.gpr[rx] = x & y,
                13 => self.gpr[rx] = x | y,
                14 => self.gpr[rx] = x ^ y,
                15 => self.gpr[rx] = !y,
                16 => self.gpr[rx] = self.hi,
                18 => self.gpr[rx] = self.lo,
                17 => {
                    self.gpr[rx] = match (w >> 5) & 7 {
                        0 => x & 255,
                        1 => x & 65535,
                        4 => sx(x, 8),
                        _ => sx(x, 16),
                    }
                }
                24..=27 => {
                    self.execute_special(w & 31, rx, ry, 0);
                }
                _ => self.halted = true,
            },
            _ => self.halted = true,
        }
        self.gpr[0] = 0;
        self.instructions += 1;
        Ok(())
    }
}
