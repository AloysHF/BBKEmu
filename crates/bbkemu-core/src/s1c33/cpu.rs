//! S1C33 PE interpreter. Prefixes and delay slots are atomic with respect to IRQs.
use super::Bus;

#[derive(Default, Debug)]
pub(super) struct Cpu {
    pub pc: u32,
    pub psr: u32,
    pub sp: u32,
    pub asleep: bool,
    r: [u32; 16],
    lo: u32,
    hi: u32,
    delay: Option<u32>,
}

fn signed(v: u32, bits: u32) -> u32 {
    ((v << (32 - bits)) as i32 >> (32 - bits)) as u32
}

impl Cpu {
    fn push(&mut self, b: &mut Bus, v: u32) {
        self.sp = self.sp.wrapping_sub(4);
        b.store(self.sp, v, 4)
    }
    fn pop(&mut self, b: &mut Bus) -> u32 {
        let v = b.load(self.sp, 4);
        self.sp = self.sp.wrapping_add(4);
        v
    }
    pub fn trap(&mut self, b: &mut Bus, vector: u32, level: Option<u32>) {
        self.push(b, self.pc);
        self.push(b, self.psr);
        self.asleep = false;
        self.psr = match level {
            Some(l) => (self.psr & !0xf10) | (l << 8),
            None => self.psr | 16,
        };
        let table = b.load(0x48134, 4) & 0xffffc00;
        self.pc = b.load(table + 4 * vector, 4);
    }
    pub fn accepts_irq(&self) -> bool {
        self.delay.is_none() && self.psr & 16 != 0
    }
    fn nz(&mut self, v: u32) {
        self.psr = (self.psr & !3) | (v >> 31) | (((v == 0) as u32) << 1)
    }
    fn alu(&mut self, op: u32, d: usize, x: u32, y: u32, carry: u32) {
        let v = match op {
            0..=2 => {
                let sub = op != 0;
                let rhs = if sub { !y } else { y };
                let wide = x as u64 + rhs as u64 + (carry ^ sub as u32) as u64;
                let result = wide as u32;
                let overflow = (!(x ^ rhs) & (x ^ result)) >> 31;
                self.psr = (self.psr & !15)
                    | (overflow << 2)
                    | ((((wide >> 32) as u32) ^ sub as u32) << 3);
                result
            }
            3 => y,
            4 => x & y,
            5 => x | y,
            6 => x ^ y,
            _ => !y,
        };
        if op != 3 {
            self.nz(v)
        }
        if op != 2 {
            self.r[d] = v
        }
    }
    fn condition(&self, code: u32) -> bool {
        let lt = (self.psr ^ (self.psr >> 2)) & 1 != 0;
        let z = self.psr & 2 != 0;
        let c = self.psr & 8 != 0;
        match code {
            4 => !lt && !z,
            5 => !lt,
            6 => lt,
            7 => lt || z,
            8 => !c && !z,
            9 => !c,
            10 => c,
            11 => c || z,
            12 => z,
            13 => !z,
            _ => true,
        }
    }
    fn divide(&mut self, op: u32, y: u32) {
        let neg = self.psr & 64 != 0;
        let divisor_neg = self.psr & 1 != 0;
        match op {
            2 | 3 => {
                self.psr &= !65;
                self.hi = 0;
                if op == 2 {
                    self.hi = ((self.lo as i32) >> 31) as u32;
                    self.psr |= (self.hi & 64) | (y >> 31);
                }
            }
            4 => {
                self.hi = (self.hi << 1) | (self.lo >> 31);
                self.lo <<= 1;
                let rem = self.hi as i64 - ((neg as i64) << 32);
                let div = y as i64 - ((divisor_neg as i64) << 32);
                let trial = if neg == divisor_neg {
                    rem - div
                } else {
                    rem + div
                };
                if (trial < 0) == neg {
                    self.hi = trial as u32;
                    self.lo |= 1
                }
            }
            5 if neg && self.hi == if divisor_neg { y } else { y.wrapping_neg() } => {
                self.hi = 0;
                self.lo = self.lo.wrapping_add(1)
            }
            6 if neg != divisor_neg => self.lo = self.lo.wrapping_neg(),
            _ => {}
        }
    }
    fn mac(&mut self, b: &mut Bus, s: usize) {
        let mut acc = ((self.hi as i64) << 32) | self.lo as i64;
        let mut term = 1;
        for i in [(s + 1) % 16, (s + 2) % 16] {
            term *= b.load(self.r[i], 2) as i16 as i64;
            self.r[i] = self.r[i].wrapping_add(2);
        }
        let overflow;
        (acc, overflow) = acc.overflowing_add(term);
        self.psr |= (overflow as u32) << 7;
        self.lo = acc as u32;
        self.hi = (acc >> 32) as u32;
        self.r[s] -= 1;
        if self.r[s] != 0 {
            self.pc = self.pc.wrapping_sub(2)
        }
    }
    pub fn step(&mut self, b: &mut Bus) {
        let mut ext = 0;
        let mut bits = 0;
        let mut w = b.fetch(self.pc);
        while w >> 13 == 6 && bits < 26 {
            ext = (ext << 13) | (w & 8191);
            bits += 13;
            self.pc = self.pc.wrapping_add(2);
            w = b.fetch(self.pc);
        }
        let pc = self.pc;
        self.pc = self.delay.take().unwrap_or(pc.wrapping_add(2));
        let d = (w & 15) as usize;
        let s = ((w >> 4) & 15) as usize;
        let (x, y) = (self.r[d], self.r[s]);
        let op = (w >> 10) & 7;
        let mode = (w >> 8) & 3;
        let imm = (ext << 6) | ((w >> 4) & 63);
        match w {
            0 => {}
            // The 9288T resume sequence uses SLP with interrupts masked
            // while restarting the oscillator. Approximate its settling time.
            0x80 if b.model.id == "9288T" && self.psr & 16 == 0 => {}
            0x40 | 0x80 => self.asleep = true,
            0x200..=0x20f => {
                for i in (0..=d).rev() {
                    self.push(b, self.r[i])
                }
            }
            0x240..=0x24f => {
                for i in 0..=d {
                    self.r[i] = self.pop(b)
                }
            }
            0x480..=0x483 => self.trap(b, 12 + (w & 3), None),
            0x4c0 => {
                self.psr = self.pop(b);
                self.pc = self.pop(b)
            }
            0x600..=0x1fff => {
                let delayed = w & 256 != 0;
                let next = pc.wrapping_add(if delayed { 4 } else { 2 });
                let target = if w < 0x800 {
                    match w & 0xf0 {
                        0x40 => self.pop(b),
                        0 => {
                            self.push(b, next);
                            x & 0xffffffe
                        }
                        _ => x & 0xffffffe,
                    }
                } else {
                    if w >> 9 == 14 {
                        self.push(b, next)
                    }
                    let low = (w & 255) << 1;
                    let disp = if bits == 26 {
                        ((ext >> 16) << 22) | ((ext & 8191) << 9) | low
                    } else {
                        signed((ext << 9) | low, 9 + bits)
                    };
                    if self.condition(w >> 9) {
                        pc.wrapping_add(disp)
                    } else {
                        next
                    }
                };
                if delayed {
                    self.delay = Some(target)
                } else {
                    self.pc = target
                }
            }
            0x2000..=0x3fff if mode == 2 => {
                let (a, rhs) = if bits == 0 || op == 3 {
                    (x, y)
                } else {
                    (y, ext)
                };
                self.alu(op, d, a, rhs, 0);
            }
            0x2000..=0x5fff => {
                let size = [1, 1, 2, 2, 4, 1, 2, 4][op as usize];
                let post = w < 0x4000 && mode == 1;
                let addr = if w >= 0x4000 {
                    self.sp
                        .wrapping_add(if bits == 0 { imm * size } else { imm })
                } else if post {
                    y
                } else {
                    y.wrapping_add(ext)
                };
                if op >= 5 {
                    b.store(addr, x, size)
                } else {
                    let value = b.load(addr, size);
                    self.r[d] = if op == 0 || op == 2 {
                        signed(value, size * 8)
                    } else {
                        value
                    };
                }
                if post {
                    self.r[s] = self.r[s].wrapping_add(size)
                }
            }
            0x6000..=0x7fff => self.alu(
                op,
                d,
                x,
                if op < 2 { imm } else { signed(imm, bits + 6) },
                0,
            ),
            0x8000..=0x83ff => self.sp = self.sp.wrapping_add((w & 1023) * 4),
            0x8400..=0x87ff => self.sp = self.sp.wrapping_sub((w & 1023) * 4),
            0x8800..=0x9dff if mode <= 1 => {
                let n = (if mode == 0 { s as u32 } else { y & 15 }).min(8);
                self.r[d] = match op {
                    2 => x >> n,
                    3 | 5 => x << n,
                    4 => ((x as i32) >> n) as u32,
                    6 => x.rotate_right(n),
                    _ => x.rotate_left(n),
                };
                self.nz(self.r[d]);
            }
            0x8a00..=0x9aff if mode == 2 => {
                self.r[d] = match op {
                    2 | 3 => {
                        let n = if op == 2 {
                            y.leading_ones()
                        } else {
                            y.leading_zeros()
                        }
                        .min(8);
                        self.psr =
                            (self.psr & !15) | (((n == 8) as u32) * 8) | (((n == 0) as u32) * 2);
                        n
                    }
                    4 => y.swap_bytes(),
                    5 => y.reverse_bits().swap_bytes(),
                    _ => y.swap_bytes().rotate_left(16),
                }
            }
            0x8b00..=0x9bf0 if mode == 3 => self.divide(op, y),
            0xa000..=0xa0ff if d < 4 => match d {
                0 => self.psr = y,
                1 => self.sp = y,
                2 => self.lo = y,
                _ => self.hi = y,
            },
            0xa400..=0xa43f => self.r[d] = [self.psr, self.sp, self.lo, self.hi][s],
            0xa100..=0xadff if mode == 1 => {
                self.r[d] = match op {
                    0 => y as i8 as u32,
                    1 => y & 255,
                    2 => y as i16 as u32,
                    _ => y & 65535,
                }
            }
            0xa200..=0xaeff if mode == 2 => {
                let product = match op {
                    0 => (x as i16 as i64 * y as i16 as i64) as u64,
                    1 => (x & 65535) as u64 * (y & 65535) as u64,
                    2 => (x as i32 as i64 * y as i32 as i64) as u64,
                    _ => x as u64 * y as u64,
                };
                self.lo = product as u32;
                if op >= 2 {
                    self.hi = (product >> 32) as u32
                }
            }
            0xa800..=0xb4ff if mode == 0 => {
                let addr = y.wrapping_add(ext);
                let v = b.load(addr, 1);
                let mask = 1 << (d & 7);
                if op == 2 {
                    self.psr = (self.psr & !2) | (((v & mask == 0) as u32) << 1)
                } else {
                    b.store(
                        addr,
                        match op {
                            3 => v & !mask,
                            4 => v | mask,
                            _ => v ^ mask,
                        },
                        1,
                    )
                }
            }
            0xb200..=0xb2f0 => {
                if self.r[s] != 0 {
                    self.mac(b, s)
                }
            }
            0xb800..=0xb8ff | 0xbc00..=0xbcff => self.alu(op - 6, d, x, y, (self.psr >> 3) & 1),
            0xbf40..=0xbf5f => self.psr |= 1 << (w & 31),
            0xbf60..=0xbf7f => self.psr &= !(1 << (w & 31)),
            _ => {
                log::warn!("S1C33 stopped at {pc:08x}, opcode {w:04x}");
                self.asleep = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carry_borrow_and_signed_overflow() {
        let mut cpu = Cpu::default();
        cpu.alu(0, 1, u32::MAX, 1, 0);
        assert_eq!((cpu.r[1], cpu.psr), (0, 10));
        cpu.alu(1, 1, 0, 1, 0);
        assert_eq!((cpu.r[1], cpu.psr), (u32::MAX, 9));
        cpu.alu(2, 1, 0x80000000, 1, 0);
        assert!(cpu.condition(6));
        assert_eq!(cpu.r[1], u32::MAX);
    }
}
