//! XBurst MXU SIMD extension used by the JZ4740-era point-reading firmware.
//!
//! The MXU shares the SPECIAL2 opcode space: `S32MADD`/`S32MADDU`/`S32MSUB`/
//! `S32MSUBU` are selected by bits 15:14 = 10, and every other function code
//! that is not a scalar MIPS32 instruction is decoded here. The vector
//! register file is X0..X15 plus the control register X16; X0 is hard-wired
//! to zero. Apart from `S32M2I`/`S32I2M`, instructions are NOPs until X16
//! bit 0 (MXU_EN) is set.

use super::{Cpu, Fault};
use crate::bbk9588::bus::Bus;

#[inline]
fn ext32(v: u32, pos: u32, len: u32) -> u32 {
    if len >= 32 {
        v >> pos
    } else {
        (v >> pos) & ((1u32 << len) - 1)
    }
}

#[inline]
fn sext32(v: u32, pos: u32, len: u32) -> i32 {
    let raw = ext32(v, pos, len);
    let shift = 32 - len;
    ((raw << shift) as i32) >> shift
}

#[inline]
fn bswap32(v: u32) -> u32 {
    v.swap_bytes()
}

#[inline]
fn clamp_u8(v: i32) -> u32 {
    v.clamp(0, 255) as u32
}

#[inline]
fn s16(v: u32) -> i32 {
    v as i16 as i32
}

#[inline]
fn s8(v: u32) -> i32 {
    v as u8 as i8 as i32
}

impl Cpu {
    #[inline]
    fn x(&self, r: u32) -> u32 {
        if (1..=15).contains(&r) {
            self.mxu[r as usize]
        } else {
            0
        }
    }

    #[inline]
    fn set_x(&mut self, r: u32, v: u32) {
        if (1..=15).contains(&r) {
            self.mxu[r as usize] = v;
        }
    }

    #[inline]
    fn set_g(&mut self, r: u32, v: u32) {
        if (1..32).contains(&r) {
            self.gpr[r as usize] = v;
        }
    }

    fn mxu_load8(&mut self, bus: &mut Bus, addr: u32) -> Result<u32, Fault> {
        let phys = self.data_addr(bus, addr, 1, false)?;
        Ok(bus.read_phys(phys, 1))
    }

    fn mxu_load16(&mut self, bus: &mut Bus, addr: u32) -> Result<u32, Fault> {
        let phys = self.data_addr(bus, addr, 2, false)?;
        Ok(bus.read_phys(phys, 2))
    }

    fn mxu_load32(&mut self, bus: &mut Bus, addr: u32) -> Result<u32, Fault> {
        let phys = self.data_addr(bus, addr, 4, false)?;
        Ok(bus.read_phys(phys, 4))
    }

    fn mxu_store8(&mut self, bus: &mut Bus, addr: u32, value: u32) -> Result<(), Fault> {
        let phys = self.data_addr(bus, addr, 1, true)?;
        bus.write_phys(phys, 1, value);
        Ok(())
    }

    fn mxu_store16(&mut self, bus: &mut Bus, addr: u32, value: u32) -> Result<(), Fault> {
        let phys = self.data_addr(bus, addr, 2, true)?;
        bus.write_phys(phys, 2, value);
        Ok(())
    }

    fn mxu_store32(&mut self, bus: &mut Bus, addr: u32, value: u32) -> Result<(), Fault> {
        let phys = self.data_addr(bus, addr, 4, true)?;
        bus.write_phys(phys, 4, value);
        Ok(())
    }

    fn mxu_d16mul(&mut self, inst: u32, fractional: bool, packed: bool) {
        let xra = ext32(inst, 6, 4);
        let xrb = ext32(inst, 10, 4);
        let xrc = ext32(inst, 14, 4);
        let xrd = ext32(inst, 18, 4);
        let optn2 = ext32(inst, 22, 2);

        let vb = self.x(xrb);
        let vc = self.x(xrc);
        let b0 = s16(vb & 0xffff);
        let b1 = s16(vb >> 16);
        let c0 = s16(vc & 0xffff);
        let c1 = s16(vc >> 16);

        let (lop, rop) = match optn2 {
            0 => (b1 * c1, b0 * c0),
            1 => (b0 * c1, b0 * c0),
            2 => (b1 * c1, b1 * c0),
            _ => (b0 * c1, b1 * c0),
        };

        let mut t3 = lop as u32;
        let mut t2 = rop as u32;
        if fractional {
            t3 <<= 1;
            t2 <<= 1;
            if self.mxu[16] & 0x2 != 0 {
                if packed {
                    let bias = self.mxu[16] & 0x4 != 0;
                    if bias || (t3 & 0x1ffff) != 0x8000 {
                        t3 = t3.wrapping_add(0x8000);
                    }
                    if bias || (t2 & 0x1ffff) != 0x8000 {
                        t2 = t2.wrapping_add(0x8000);
                    }
                } else {
                    t3 = t3.wrapping_add(0x8000);
                    t2 = t2.wrapping_add(0x8000);
                }
            }
        }
        if packed {
            self.set_x(xra, (t3 & 0xffff_0000) | (t2 >> 16));
        } else {
            self.set_x(xra, t3);
            self.set_x(xrd, t2);
        }
    }

    fn mxu_d16mac(&mut self, inst: u32, fractional: bool, packed: bool) {
        let xra = ext32(inst, 6, 4);
        let xrb = ext32(inst, 10, 4);
        let xrc = ext32(inst, 14, 4);
        let xrd = ext32(inst, 18, 4);
        let optn2 = ext32(inst, 22, 2);
        let aptn2 = ext32(inst, 24, 2);

        let vb = self.x(xrb);
        let vc = self.x(xrc);
        let b0 = s16(vb & 0xffff);
        let b1 = s16(vb >> 16);
        let c0 = s16(vc & 0xffff);
        let c1 = s16(vc >> 16);

        let (mut t3, mut t2) = match optn2 {
            0 => ((b1 * c1) as u32, (b0 * c0) as u32),
            1 => ((b0 * c1) as u32, (b0 * c0) as u32),
            2 => ((b1 * c1) as u32, (b1 * c0) as u32),
            _ => ((b0 * c1) as u32, (b1 * c0) as u32),
        };
        if fractional {
            t3 <<= 1;
            t2 <<= 1;
        }
        let va = self.x(xra);
        let vd = self.x(xrd);
        t3 = if aptn2 & 2 != 0 { va - t3 } else { va + t3 };
        t2 = if aptn2 & 1 != 0 { vd - t2 } else { vd + t2 };

        if fractional && self.mxu[16] & 0x2 != 0 {
            if packed {
                let bias = self.mxu[16] & 0x4 != 0;
                if bias || (t3 & 0x1ffff) != 0x8000 {
                    t3 = t3.wrapping_add(0x8000);
                }
                if bias || (t2 & 0x1ffff) != 0x8000 {
                    t2 = t2.wrapping_add(0x8000);
                }
            } else {
                t3 = t3.wrapping_add(0x8000);
                t2 = t2.wrapping_add(0x8000);
            }
        }
        if packed {
            self.set_x(xra, (t3 & 0xffff_0000) | (t2 >> 16));
        } else {
            self.set_x(xra, t3);
            self.set_x(xrd, t2);
        }
    }

    /// Execute one MXU instruction. `Ok(false)` means the encoding is not an
    /// MXU instruction and must be treated as reserved.
    pub(super) fn mxu_exec(&mut self, bus: &mut Bus, inst: u32) -> Result<bool, Fault> {
        let func = inst & 0x3f;

        // S32M2I and S32I2M always execute regardless of MXU_EN.
        if func == 0x2e {
            let xra = ext32(inst, 6, 5);
            let rb = ext32(inst, 16, 5);
            let value = if xra <= 15 {
                self.x(xra)
            } else if xra == 16 {
                self.mxu[16]
            } else {
                0
            };
            self.set_g(rb, value);
            return Ok(true);
        }
        if func == 0x2f {
            let xra = ext32(inst, 6, 5);
            let rb = ext32(inst, 16, 5) as usize;
            let value = self.gpr[rb];
            if xra <= 15 {
                self.set_x(xra, value);
            } else if xra == 16 {
                self.mxu[16] = value;
            }
            return Ok(true);
        }

        if self.mxu[16] & 1 == 0 {
            return Ok(true);
        }

        match func {
            0x00..=0x01 | 0x04..=0x05 => {
                if ext32(inst, 14, 2) != 2 {
                    return Ok(false);
                }
                let xra = ext32(inst, 6, 4);
                let xrd = ext32(inst, 10, 4);
                let rb = ext32(inst, 16, 5) as usize;
                let rc = ext32(inst, 21, 5) as usize;
                if rb == 0 || rc == 0 || (xra == 0 && xrd == 0) {
                    return Ok(true);
                }
                let sub = func == 0x04 || func == 0x05;
                let uns = func == 0x01 || func == 0x05;
                let prod = if uns {
                    (self.gpr[rb] as u64).wrapping_mul(self.gpr[rc] as u64)
                } else {
                    ((self.gpr[rb] as i32 as i64).wrapping_mul(self.gpr[rc] as i32 as i64)) as u64
                };
                let acc = ((self.x(xra) as u64) << 32) | self.x(xrd) as u64;
                let acc = if sub {
                    acc.wrapping_sub(prod)
                } else {
                    acc.wrapping_add(prod)
                };
                self.hi = (acc >> 32) as u32;
                self.lo = acc as u32;
                self.set_x(xrd, self.lo);
                self.set_x(xra, self.hi);
                Ok(true)
            }

            0x03 => {
                // POOL00: integer min/max and byte compares.
                let sub = ext32(inst, 18, 3);
                let pad = ext32(inst, 21, 5);
                let xrc = ext32(inst, 14, 4);
                let xrb = ext32(inst, 10, 4);
                let xra = ext32(inst, 6, 4);
                if pad != 0 || xra == 0 {
                    return Ok(true);
                }
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                let res = match sub {
                    0 => {
                        if (vb as i32) > (vc as i32) {
                            vb
                        } else {
                            vc
                        }
                    }
                    1 => {
                        if (vb as i32) < (vc as i32) {
                            vb
                        } else {
                            vc
                        }
                    }
                    2 | 3 => {
                        let pick_max = sub == 2;
                        let mut out = 0u32;
                        for i in 0..2 {
                            let b = s16((vb >> (16 * i)) & 0xffff);
                            let c = s16((vc >> (16 * i)) & 0xffff);
                            let r = if pick_max { b.max(c) } else { b.min(c) };
                            out |= ((r as u16) as u32) << (16 * i);
                        }
                        out
                    }
                    4 | 5 => {
                        let pick_max = sub == 4;
                        let mut out = 0u32;
                        for i in 0..4 {
                            let b = s8((vb >> (8 * i)) & 0xff);
                            let c = s8((vc >> (8 * i)) & 0xff);
                            let r = if pick_max { b.max(c) } else { b.min(c) };
                            out |= ((r as u8) as u32) << (8 * i);
                        }
                        out
                    }
                    _ => {
                        let signed = sub == 6;
                        let mut out = 0u32;
                        for i in 0..4 {
                            let b = (vb >> (8 * i)) & 0xff;
                            let c = (vc >> (8 * i)) & 0xff;
                            let less = if signed { s8(b) < s8(c) } else { b < c };
                            if less {
                                out |= 1 << (8 * i);
                            }
                        }
                        out
                    }
                };
                self.set_x(xra, res);
                Ok(true)
            }

            0x06 => {
                // POOL01: compares, averages and byte-wise add/sub.
                let sub = ext32(inst, 18, 3);
                let pad = ext32(inst, 21, 5);
                let xrc = ext32(inst, 14, 4);
                let xrb = ext32(inst, 10, 4);
                let xra = ext32(inst, 6, 4);
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                if sub == 7 {
                    let qpad = ext32(inst, 21, 3);
                    let aptn2 = ext32(inst, 24, 2);
                    if qpad != 0 || xra == 0 {
                        return Ok(true);
                    }
                    let mut res = 0u32;
                    for i in 0..4 {
                        let b = (vb >> (8 * i)) & 0xff;
                        let c = (vc >> (8 * i)) & 0xff;
                        let is_sub = if i < 2 {
                            aptn2 & 1 != 0
                        } else {
                            aptn2 & 2 != 0
                        };
                        let r = if is_sub {
                            b.wrapping_sub(c)
                        } else {
                            b.wrapping_add(c)
                        } & 0xff;
                        res |= r << (8 * i);
                    }
                    self.set_x(xra, res);
                    return Ok(true);
                }
                if pad != 0 || xra == 0 {
                    return Ok(true);
                }
                let res = match sub {
                    0 => u32::from((vb as i32) < (vc as i32)),
                    1 => {
                        let mut out = 0u32;
                        for i in 0..2 {
                            let b = s16((vb >> (16 * i)) & 0xffff);
                            let c = s16((vc >> (16 * i)) & 0xffff);
                            if b < c {
                                out |= 1 << (16 * i);
                            }
                        }
                        out
                    }
                    2 | 3 => {
                        let rnd = i32::from(sub == 3);
                        let mut out = 0u32;
                        for i in 0..2 {
                            let b = s16((vb >> (16 * i)) & 0xffff);
                            let c = s16((vc >> (16 * i)) & 0xffff);
                            let r = ((b + c + rnd) as u32) >> 1;
                            out |= (r & 0xffff) << (16 * i);
                        }
                        out
                    }
                    4 | 5 => {
                        let rnd = u32::from(sub == 5);
                        let mut out = 0u32;
                        for i in 0..4 {
                            let b = (vb >> (8 * i)) & 0xff;
                            let c = (vc >> (8 * i)) & 0xff;
                            let r = ((b + c + rnd) >> 1) & 0xff;
                            out |= r << (8 * i);
                        }
                        out
                    }
                    _ => return Ok(false),
                };
                self.set_x(xra, res);
                Ok(true)
            }

            0x07 => {
                // POOL02: conditional negate, absolute difference, saturation.
                let sub = ext32(inst, 18, 3);
                let xrc = ext32(inst, 14, 4);
                let xrb = ext32(inst, 10, 4);
                let xra = ext32(inst, 6, 4);
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                let res = match sub {
                    0 => {
                        if ext32(inst, 21, 5) != 0 {
                            return Ok(true);
                        }
                        if (vc as i32) < 0 {
                            (vb as i32).wrapping_neg() as u32
                        } else {
                            vb
                        }
                    }
                    2 => {
                        if ext32(inst, 21, 5) != 0 {
                            return Ok(true);
                        }
                        let mut out = 0u32;
                        for i in 0..2 {
                            let b = s16((vb >> (16 * i)) & 0xffff);
                            let c = s16((vc >> (16 * i)) & 0xffff);
                            let r = if c < 0 { b.wrapping_neg() } else { b };
                            out |= ((r as u16) as u32) << (16 * i);
                        }
                        out
                    }
                    4 => {
                        if ext32(inst, 21, 3) != 0 {
                            return Ok(true);
                        }
                        let mut out = 0u32;
                        for i in 0..4 {
                            let b = ((vb >> (8 * i)) & 0xff) as i32;
                            let c = ((vc >> (8 * i)) & 0xff) as i32;
                            let d = (b - c).unsigned_abs() & 0xff;
                            out |= d << (8 * i);
                        }
                        out
                    }
                    6 => {
                        if ext32(inst, 21, 3) != 0 {
                            return Ok(true);
                        }
                        let b1 = clamp_u8(s16(vb >> 16));
                        let b0 = clamp_u8(s16(vb & 0xffff));
                        let c1 = clamp_u8(s16(vc >> 16));
                        let c0 = clamp_u8(s16(vc & 0xffff));
                        (b1 << 24) | (b0 << 16) | (c1 << 8) | c0
                    }
                    _ => return Ok(false),
                };
                self.set_x(xra, res);
                Ok(true)
            }

            0x08 => {
                self.mxu_d16mul(inst, false, false);
                Ok(true)
            }
            0x09 => {
                let sub = ext32(inst, 24, 2);
                match sub {
                    0 => self.mxu_d16mul(inst, true, true),
                    1 => self.mxu_d16mul(inst, true, false),
                    _ => return Ok(false),
                }
                Ok(true)
            }
            0x0a => {
                self.mxu_d16mac(inst, false, false);
                Ok(true)
            }
            0x0b => {
                self.mxu_d16mac(inst, true, true);
                Ok(true)
            }
            0x0f => {
                self.mxu_d16mac(inst, true, false);
                Ok(true)
            }

            0x0c => {
                // D16MADL
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let xrd = ext32(inst, 18, 4);
                let optn2 = ext32(inst, 22, 2);
                let aptn2 = ext32(inst, 24, 2);
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                let va = self.x(xra);
                let b0 = s16(vb & 0xffff);
                let b1 = s16(vb >> 16);
                let c0 = s16(vc & 0xffff);
                let c1 = s16(vc >> 16);
                let (mut p1, mut p0) = match optn2 {
                    0 => (b1 * c1, b0 * c0),
                    1 => (b0 * c1, b0 * c0),
                    2 => (b1 * c1, b1 * c0),
                    _ => (b0 * c1, b1 * c0),
                };
                p1 &= 0xffff;
                p0 &= 0xffff;
                let a1 = (va >> 16) as i32;
                let a0 = (va & 0xffff) as i32;
                let r1 = if aptn2 & 2 != 0 { a1 - p1 } else { a1 + p1 } as u32;
                let r0 = if aptn2 & 1 != 0 { a0 - p0 } else { a0 + p0 } as u32;
                self.set_x(xrd, ((r1 & 0xffff) << 16) | (r0 & 0xffff));
                Ok(true)
            }

            0x0d => {
                // S16MAD
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let xrd = ext32(inst, 18, 4);
                let optn2 = ext32(inst, 22, 2);
                let aptn1 = ext32(inst, 24, 1);
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                let b0 = s16(vb & 0xffff);
                let b1 = s16(vb >> 16);
                let c0 = s16(vc & 0xffff);
                let c1 = s16(vc >> 16);
                let p = match optn2 {
                    0 => b1 * c1,
                    1 => b0 * c0,
                    2 => b1 * c0,
                    _ => b0 * c1,
                };
                let va = self.x(xra);
                self.set_x(
                    xrd,
                    if aptn1 != 0 {
                        va.wrapping_sub(p as u32)
                    } else {
                        va.wrapping_add(p as u32)
                    },
                );
                Ok(true)
            }

            0x0e => {
                // Q16ADD
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let xrd = ext32(inst, 18, 4);
                let optn2 = ext32(inst, 22, 2);
                let aptn2 = ext32(inst, 24, 2);
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                let b0 = vb & 0xffff;
                let b1 = vb >> 16;
                let c0 = vc & 0xffff;
                let c1 = vc >> 16;
                let t4 = if optn2 & 1 != 0 { b0 } else { b1 };
                let t5 = if optn2 & 2 != 0 { b1 } else { b0 };
                let add = |x: u32, y: u32, sub: bool| {
                    if sub {
                        x.wrapping_sub(y)
                    } else {
                        x.wrapping_add(y)
                    }
                };
                let r_a1 = add(t4, c1, aptn2 & 2 != 0);
                let r_a0 = add(t5, c0, aptn2 & 2 != 0);
                let r_d1 = add(t4, c1, aptn2 & 1 != 0);
                let r_d0 = add(t5, c0, aptn2 & 1 != 0);
                self.set_x(xra, ((r_a1 & 0xffff) << 16) | (r_a0 & 0xffff));
                self.set_x(xrd, ((r_d1 & 0xffff) << 16) | (r_d0 & 0xffff));
                Ok(true)
            }

            0x10 | 0x14 => {
                // S32LDD / S32LDI
                let rev = ext32(inst, 20, 1) != 0;
                let post = func == 0x14;
                let xra = ext32(inst, 6, 4);
                let offset = sext32(inst, 10, 10).wrapping_mul(4);
                let rb = ext32(inst, 21, 5) as usize;
                let addr = self.gpr[rb].wrapping_add(offset as u32);
                let mut val = self.mxu_load32(bus, addr)?;
                if rev {
                    val = bswap32(val);
                }
                self.set_x(xra, val);
                if post {
                    self.set_g(rb as u32, addr);
                }
                Ok(true)
            }

            0x11 | 0x15 => {
                // S32STD / S32SDI
                let rev = ext32(inst, 20, 1) != 0;
                let post = func == 0x15;
                let xra = ext32(inst, 6, 4);
                let offset = sext32(inst, 10, 10).wrapping_mul(4);
                let rb = ext32(inst, 21, 5) as usize;
                let addr = self.gpr[rb].wrapping_add(offset as u32);
                let mut val = self.x(xra);
                if rev {
                    val = bswap32(val);
                }
                self.mxu_store32(bus, addr, val)?;
                if post {
                    self.set_g(rb as u32, addr);
                }
                Ok(true)
            }

            0x12 | 0x16 => {
                // S32LDDV / S32LDIV
                let sub = ext32(inst, 10, 4);
                let strd2 = ext32(inst, 14, 2);
                if sub > 1 || strd2 > 2 {
                    return Ok(false);
                }
                let post = func == 0x16;
                let xra = ext32(inst, 6, 4);
                let rc = ext32(inst, 16, 5) as usize;
                let rb = ext32(inst, 21, 5) as usize;
                let addr = self.gpr[rb].wrapping_add(self.gpr[rc] << strd2);
                let mut val = self.mxu_load32(bus, addr)?;
                if sub == 1 {
                    val = bswap32(val);
                }
                self.set_x(xra, val);
                if post {
                    self.set_g(rb as u32, addr);
                }
                Ok(true)
            }

            0x13 | 0x17 => {
                // S32STDV / S32SDIV
                let sub = ext32(inst, 10, 4);
                let strd2 = ext32(inst, 14, 2);
                if sub > 1 || strd2 > 2 {
                    return Ok(false);
                }
                let post = func == 0x17;
                let xra = ext32(inst, 6, 4);
                let rc = ext32(inst, 16, 5) as usize;
                let rb = ext32(inst, 21, 5) as usize;
                let addr = self.gpr[rb].wrapping_add(self.gpr[rc] << strd2);
                let mut val = self.x(xra);
                if sub == 1 {
                    val = bswap32(val);
                }
                self.mxu_store32(bus, addr, val)?;
                if post {
                    self.set_g(rb as u32, addr);
                }
                Ok(true)
            }

            0x18 => {
                // D32ADD / D32ADDC
                let aptn2 = ext32(inst, 24, 2);
                let addc = ext32(inst, 22, 2);
                let xrd = ext32(inst, 18, 4);
                let xrc = ext32(inst, 14, 4);
                let xrb = ext32(inst, 10, 4);
                let xra = ext32(inst, 6, 4);
                if addc > 1 || (xra == 0 && xrd == 0) {
                    return Ok(true);
                }
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                let mut cr = self.mxu[16];
                if addc == 1 {
                    if xra != 0 {
                        let v = self.x(xra).wrapping_add(vb).wrapping_add((cr >> 31) & 1);
                        self.set_x(xra, v);
                    }
                    if xrd != 0 {
                        let v = self.x(xrd).wrapping_add(vc).wrapping_add((cr >> 30) & 1);
                        self.set_x(xrd, v);
                    }
                } else {
                    if xra != 0 {
                        let (res, carry) = if aptn2 & 2 != 0 {
                            (vb.wrapping_sub(vc), u32::from(vb > vc))
                        } else {
                            let res = vb.wrapping_add(vc);
                            (res, u32::from(vb > res))
                        };
                        cr = (cr & 0x7fff_ffff) | (carry << 31);
                        self.set_x(xra, res);
                    }
                    if xrd != 0 {
                        let (res, carry) = if aptn2 & 1 != 0 {
                            (vb.wrapping_sub(vc), u32::from(vb > vc))
                        } else {
                            let res = vb.wrapping_add(vc);
                            (res, u32::from(vb > res))
                        };
                        cr = (cr & 0xbfff_ffff) | (carry << 30);
                        self.set_x(xrd, res);
                    }
                    self.mxu[16] = cr;
                }
                Ok(true)
            }

            0x19 => {
                // POOL12: D32ACC / D32ACCM / D32ASUM
                let sub = ext32(inst, 22, 2);
                let aptn2 = ext32(inst, 24, 2);
                let xrd = ext32(inst, 18, 4);
                let xrc = ext32(inst, 14, 4);
                let xrb = ext32(inst, 10, 4);
                let xra = ext32(inst, 6, 4);
                if sub > 2 {
                    return Ok(false);
                }
                if xra == 0 && xrd == 0 {
                    return Ok(true);
                }
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                match sub {
                    0 => {
                        if xra != 0 {
                            let d = if aptn2 & 2 != 0 {
                                vb.wrapping_sub(vc)
                            } else {
                                vb.wrapping_add(vc)
                            };
                            let v = self.x(xra).wrapping_add(d);
                            self.set_x(xra, v);
                        }
                        if xrd != 0 {
                            let d = if aptn2 & 1 != 0 {
                                vb.wrapping_sub(vc)
                            } else {
                                vb.wrapping_add(vc)
                            };
                            let v = self.x(xrd).wrapping_add(d);
                            self.set_x(xrd, v);
                        }
                    }
                    1 => {
                        if xra != 0 {
                            let d = vb.wrapping_add(vc);
                            let v = if aptn2 & 2 != 0 {
                                self.x(xra).wrapping_sub(d)
                            } else {
                                self.x(xra).wrapping_add(d)
                            };
                            self.set_x(xra, v);
                        }
                        if xrd != 0 {
                            let d = vb.wrapping_sub(vc);
                            let v = if aptn2 & 1 != 0 {
                                self.x(xrd).wrapping_sub(d)
                            } else {
                                self.x(xrd).wrapping_add(d)
                            };
                            self.set_x(xrd, v);
                        }
                    }
                    _ => {
                        if xra != 0 {
                            let v = if aptn2 & 2 != 0 {
                                self.x(xra).wrapping_sub(vb)
                            } else {
                                self.x(xra).wrapping_add(vb)
                            };
                            self.set_x(xra, v);
                        }
                        if xrd != 0 {
                            let v = if aptn2 & 1 != 0 {
                                self.x(xrd).wrapping_sub(vc)
                            } else {
                                self.x(xrd).wrapping_add(vc)
                            };
                            self.set_x(xrd, v);
                        }
                    }
                }
                Ok(true)
            }

            0x1b => {
                // POOL13: Q16ACC / Q16ACCM / D16ASUM
                let sub = ext32(inst, 22, 2);
                let aptn2 = ext32(inst, 24, 2);
                let xrd = ext32(inst, 18, 4);
                let xrc = ext32(inst, 14, 4);
                let xrb = ext32(inst, 10, 4);
                let xra = ext32(inst, 6, 4);
                if sub > 2 {
                    return Ok(false);
                }
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                match sub {
                    0 => {
                        let b0 = vb & 0xffff;
                        let b1 = vb >> 16;
                        let c0 = vc & 0xffff;
                        let c1 = vc >> 16;
                        let s3 = if aptn2 & 1 != 0 {
                            b1.wrapping_sub(c1)
                        } else {
                            b1.wrapping_add(c1)
                        };
                        let s2 = if aptn2 & 1 != 0 {
                            b0.wrapping_sub(c0)
                        } else {
                            b0.wrapping_add(c0)
                        };
                        let s1 = if aptn2 & 2 != 0 {
                            b1.wrapping_sub(c1)
                        } else {
                            b1.wrapping_add(c1)
                        };
                        let s0 = if aptn2 & 2 != 0 {
                            b0.wrapping_sub(c0)
                        } else {
                            b0.wrapping_add(c0)
                        };
                        if xra != 0 {
                            let va = self.x(xra);
                            let r0 = ((va & 0xffff).wrapping_add(s0)) & 0xffff;
                            let r1 = ((va >> 16).wrapping_add(s1)) & 0xffff;
                            self.set_x(xra, (r1 << 16) | r0);
                        }
                        if xrd != 0 {
                            let vd = self.x(xrd);
                            let r0 = ((vd & 0xffff).wrapping_add(s2)) & 0xffff;
                            let r1 = ((vd >> 16).wrapping_add(s3)) & 0xffff;
                            self.set_x(xrd, (r1 << 16) | r0);
                        }
                    }
                    1 => {
                        if xra != 0 {
                            let b0 = vb & 0xffff;
                            let b1 = vb >> 16;
                            let va = self.x(xra);
                            let a0 = va & 0xffff;
                            let a1 = va >> 16;
                            let r0 = if aptn2 & 2 != 0 {
                                a0.wrapping_sub(b0)
                            } else {
                                a0.wrapping_add(b0)
                            };
                            let r1 = if aptn2 & 2 != 0 {
                                a1.wrapping_sub(b1)
                            } else {
                                a1.wrapping_add(b1)
                            };
                            self.set_x(xra, ((r1 & 0xffff) << 16) | (r0 & 0xffff));
                        }
                        if xrd != 0 {
                            let c0 = vc & 0xffff;
                            let c1 = vc >> 16;
                            let vd = self.x(xrd);
                            let a0 = vd & 0xffff;
                            let a1 = vd >> 16;
                            let r0 = if aptn2 & 1 != 0 {
                                a0.wrapping_sub(c0)
                            } else {
                                a0.wrapping_add(c0)
                            };
                            let r1 = if aptn2 & 1 != 0 {
                                a1.wrapping_sub(c1)
                            } else {
                                a1.wrapping_add(c1)
                            };
                            self.set_x(xrd, ((r1 & 0xffff) << 16) | (r0 & 0xffff));
                        }
                    }
                    _ => {
                        if xra != 0 {
                            let s = (s16(vb & 0xffff).wrapping_add(s16(vb >> 16))) as u32;
                            let va = self.x(xra);
                            let v = if aptn2 & 2 != 0 {
                                va.wrapping_sub(s)
                            } else {
                                va.wrapping_add(s)
                            };
                            self.set_x(xra, v);
                        }
                        if xrd != 0 {
                            let s = (s16(vc & 0xffff).wrapping_add(s16(vc >> 16))) as u32;
                            let vd = self.x(xrd);
                            let v = if aptn2 & 1 != 0 {
                                vd.wrapping_sub(s)
                            } else {
                                vd.wrapping_add(s)
                            };
                            self.set_x(xrd, v);
                        }
                    }
                }
                Ok(true)
            }

            0x1c | 0x1d => {
                // POOL14: Q8ADDE / D8SUM / D8SUMC; Q8ACCE
                let sub = if func == 0x1d { 0 } else { ext32(inst, 22, 2) };
                let acc = func == 0x1d;
                let xrd = ext32(inst, 18, 4);
                let xrc = ext32(inst, 14, 4);
                let xrb = ext32(inst, 10, 4);
                let xra = ext32(inst, 6, 4);
                if sub == 0 {
                    let aptn2 = ext32(inst, 24, 2);
                    let vb = self.x(xrb);
                    let vc = self.x(xrc);
                    if xrb == 0 && xrc == 0 {
                        self.set_x(xra, 0);
                        self.set_x(xrd, 0);
                        return Ok(true);
                    }
                    if xra != 0 {
                        let b2 = (vb >> 16) & 0xff;
                        let c2 = (vc >> 16) & 0xff;
                        let b3 = (vb >> 24) & 0xff;
                        let c3 = (vc >> 24) & 0xff;
                        let mut r0 = if aptn2 & 2 != 0 {
                            b2.wrapping_sub(c2)
                        } else {
                            b2.wrapping_add(c2)
                        };
                        let mut r1 = if aptn2 & 2 != 0 {
                            b3.wrapping_sub(c3)
                        } else {
                            b3.wrapping_add(c3)
                        };
                        if acc {
                            let va = self.x(xra);
                            r0 = r0.wrapping_add(va & 0xffff);
                            r1 = r1.wrapping_add(va >> 16);
                        }
                        self.set_x(xra, ((r1 & 0xffff) << 16) | (r0 & 0xffff));
                    }
                    if xrd != 0 {
                        let b0 = vb & 0xff;
                        let c0 = vc & 0xff;
                        let b1 = (vb >> 8) & 0xff;
                        let c1 = (vc >> 8) & 0xff;
                        let mut r0 = if aptn2 & 1 != 0 {
                            b0.wrapping_sub(c0)
                        } else {
                            b0.wrapping_add(c0)
                        };
                        let mut r1 = if aptn2 & 1 != 0 {
                            b1.wrapping_sub(c1)
                        } else {
                            b1.wrapping_add(c1)
                        };
                        if acc {
                            let vd = self.x(xrd);
                            r0 = r0.wrapping_add(vd & 0xffff);
                            r1 = r1.wrapping_add(vd >> 16);
                        }
                        self.set_x(xrd, ((r1 & 0xffff) << 16) | (r0 & 0xffff));
                    }
                    return Ok(true);
                } else if sub == 1 || sub == 2 {
                    if ext32(inst, 24, 2) != 0 || ext32(inst, 18, 4) != 0 || xra == 0 {
                        return Ok(true);
                    }
                    let vb = self.x(xrb);
                    let vc = self.x(xrc);
                    let mut sb = (vb & 0xff)
                        + ((vb >> 8) & 0xff)
                        + ((vb >> 16) & 0xff)
                        + ((vb >> 24) & 0xff);
                    let mut sc = (vc & 0xff)
                        + ((vc >> 8) & 0xff)
                        + ((vc >> 16) & 0xff)
                        + ((vc >> 24) & 0xff);
                    if sub == 2 {
                        sb += 2;
                        sc += 2;
                    }
                    self.set_x(xra, (sb << 16) | (sc & 0xffff));
                    return Ok(true);
                }
                Ok(false)
            }

            0x22 | 0x24 => {
                // S8LDD / S8LDI
                let post = func == 0x24;
                let xra = ext32(inst, 6, 4);
                let offset = ext32(inst, 10, 8) as u8 as i8 as i32;
                let optn3 = ext32(inst, 18, 3);
                let rb = ext32(inst, 21, 5) as usize;
                let addr = self.gpr[rb].wrapping_add(offset as u32);
                if post {
                    self.set_g(rb as u32, addr);
                }
                let b = self.mxu_load8(bus, addr)? & 0xff;
                let va = self.x(xra);
                let res = match optn3 {
                    0 => (va & 0xffff_ff00) | b,
                    1 => (va & 0xffff_00ff) | (b << 8),
                    2 => (va & 0xff00_ffff) | (b << 16),
                    3 => (va & 0x00ff_ffff) | (b << 24),
                    4 => (b << 16) | b,
                    5 => (b << 24) | (b << 8),
                    6 => {
                        let sb = (b as u8 as i8 as i32) as u32;
                        (sb & 0xff00_ffff) | (sb << 16)
                    }
                    _ => b.wrapping_mul(0x0101_0101),
                };
                self.set_x(xra, res);
                Ok(true)
            }

            0x23 | 0x25 => {
                // S8STD / S8SDI
                let post = func == 0x25;
                let xra = ext32(inst, 6, 4);
                let offset = ext32(inst, 10, 8) as u8 as i8 as i32;
                let optn3 = ext32(inst, 18, 3);
                let rb = ext32(inst, 21, 5) as usize;
                if optn3 > 3 {
                    return Ok(true);
                }
                let addr = self.gpr[rb].wrapping_add(offset as u32);
                if post {
                    self.set_g(rb as u32, addr);
                }
                let b = (self.x(xra) >> (8 * optn3)) & 0xff;
                self.mxu_store8(bus, addr, b)?;
                Ok(true)
            }

            0x26 => {
                // POOL15: S32MUL / S32MULU / S32EXTR / S32EXTRV
                let sub = ext32(inst, 14, 2);
                let xra = ext32(inst, 6, 4);
                let xrd = ext32(inst, 10, 4);
                match sub {
                    0 | 1 => {
                        let rs = ext32(inst, 16, 5) as usize;
                        let rt = ext32(inst, 21, 5) as usize;
                        let p = if sub == 1 {
                            (self.gpr[rs] as u64).wrapping_mul(self.gpr[rt] as u64)
                        } else {
                            ((self.gpr[rs] as i32 as i64).wrapping_mul(self.gpr[rt] as i32 as i64))
                                as u64
                        };
                        let hi = (p >> 32) as u32;
                        let lo = p as u32;
                        self.hi = hi;
                        self.lo = lo;
                        self.set_x(xra, hi);
                        self.set_x(xrd, lo);
                    }
                    2 => {
                        let bits5 = ext32(inst, 16, 5);
                        let rs = ext32(inst, 21, 5) as usize;
                        if bits5 == 0 {
                            self.set_x(xra, 0);
                            return Ok(true);
                        }
                        let pair = ((self.x(xra) as u64) << 32) | self.x(xrd) as u64;
                        let sh = 64u32.wrapping_sub(self.gpr[rs] & 0x1f).wrapping_sub(bits5);
                        let val = if sh < 64 { (pair >> sh) as u32 } else { 0 };
                        let mask = if bits5 == 32 {
                            u32::MAX
                        } else {
                            (1u32 << bits5) - 1
                        };
                        self.set_x(xra, val & mask);
                    }
                    _ => {
                        let rt = ext32(inst, 16, 5) as usize;
                        let rs = ext32(inst, 21, 5) as usize;
                        if self.gpr[rt] == 0 {
                            self.set_x(xra, 0);
                            return Ok(true);
                        }
                        let mut nbits = self.gpr[rt] & 0x1f;
                        if nbits == 0 {
                            nbits = 32;
                        }
                        let pair = ((self.x(xra) as u64) << 32) | self.x(xrd) as u64;
                        let sh = 64u32.wrapping_sub(self.gpr[rs] & 0x1f).wrapping_sub(nbits);
                        let val = if sh < 64 { (pair >> sh) as u32 } else { 0 };
                        let mask = if nbits >= 32 {
                            u32::MAX
                        } else {
                            (1u32 << nbits) - 1
                        };
                        self.set_x(xra, val & mask);
                    }
                }
                Ok(true)
            }

            0x27 => {
                // POOL16: shifts, byte alignment, logic.
                let sub = ext32(inst, 18, 3);
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                match sub {
                    0 => {
                        let rb = ext32(inst, 21, 5) as usize;
                        let sh = self.gpr[rb] & 0x0f;
                        let vb = ((self.x(xrb) as i32) >> sh) as u32;
                        let vc = ((self.x(xrc) as i32) >> sh) as u32;
                        self.set_x(xra, ((vb & 0xffff) << 16) | (vc & 0xffff));
                        Ok(true)
                    }
                    1 => {
                        let rs = ext32(inst, 21, 5) as usize;
                        let sh = self.gpr[rs] & 0x07;
                        if sh >= 5 {
                            return Ok(true);
                        }
                        let vb = self.x(xrb);
                        let vc = self.x(xrc);
                        let v = if sh == 0 {
                            vb
                        } else if sh == 4 {
                            vc
                        } else {
                            (vb << (sh * 8)) | (vc >> (32 - sh * 8))
                        };
                        self.set_x(xra, v);
                        Ok(true)
                    }
                    2 => {
                        if ext32(inst, 21, 2) != 0 {
                            return Ok(true);
                        }
                        let optn3 = ext32(inst, 23, 3);
                        let vb = self.x(xrb);
                        let vc = self.x(xrc);
                        let v = match optn3 {
                            0 => vb,
                            4 => vc,
                            1..=3 => (vb << (optn3 * 8)) | (vc >> (32 - optn3 * 8)),
                            _ => return Ok(true),
                        };
                        self.set_x(xra, v);
                        Ok(true)
                    }
                    3 => {
                        if ext32(inst, 21, 2) != 0 {
                            return Ok(true);
                        }
                        let s8 = ext32(inst, 10, 8);
                        let optn3 = ext32(inst, 23, 3);
                        let res = match optn3 {
                            0 => s8,
                            1 => s8 << 8,
                            2 => s8 << 16,
                            3 => s8 << 24,
                            4 => (s8 << 16) | s8,
                            5 => (s8 << 24) | (s8 << 8),
                            6 => {
                                let s16v = s8 as u8 as i8 as i16 as u16 as u32;
                                (s16v << 16) | s16v
                            }
                            _ => s8.wrapping_mul(0x0101_0101),
                        };
                        self.set_x(xra, res);
                        Ok(true)
                    }
                    4..=7 => {
                        if ext32(inst, 21, 5) != 0 {
                            return Ok(true);
                        }
                        let vb = self.x(xrb);
                        let vc = self.x(xrc);
                        let res = match sub {
                            4 => !(vb | vc),
                            5 => vb & vc,
                            6 => vb | vc,
                            _ => vb ^ vc,
                        };
                        self.set_x(xra, res);
                        Ok(true)
                    }
                    _ => Ok(false),
                }
            }

            0x28 => {
                // POOL17: indexed loads.
                let sub = ext32(inst, 6, 3);
                let strd2 = ext32(inst, 9, 2);
                if strd2 > 2 {
                    return Ok(false);
                }
                let ra = ext32(inst, 11, 5);
                let rc = ext32(inst, 16, 5) as usize;
                let rb = ext32(inst, 21, 5) as usize;
                let addr = self.gpr[rb].wrapping_add(self.gpr[rc] << strd2);
                let value = match sub {
                    0 => self.mxu_load8(bus, addr)? as u8 as i8 as i32 as u32,
                    1 => self.mxu_load16(bus, addr)? as u16 as i16 as i32 as u32,
                    3 => self.mxu_load32(bus, addr)?,
                    4 => self.mxu_load8(bus, addr)?,
                    5 => self.mxu_load16(bus, addr)?,
                    _ => return Ok(false),
                };
                self.set_g(ra, value);
                Ok(true)
            }

            0x2a | 0x2c => {
                // S16LDD / S16LDI
                let post = func == 0x2c;
                let xra = ext32(inst, 6, 4);
                let offset = sext32(inst, 10, 9).wrapping_mul(2);
                let optn2 = ext32(inst, 19, 2);
                let rb = ext32(inst, 21, 5) as usize;
                let addr = self.gpr[rb].wrapping_add(offset as u32);
                if post {
                    self.set_g(rb as u32, addr);
                }
                let w = self.mxu_load16(bus, addr)? & 0xffff;
                let va = self.x(xra);
                let v = match optn2 {
                    0 => (va & 0xffff_0000) | w,
                    1 => (va & 0x0000_ffff) | (w << 16),
                    2 => (w as u16 as i16 as i32) as u32,
                    _ => (w << 16) | w,
                };
                self.set_x(xra, v);
                Ok(true)
            }

            0x2b | 0x2d => {
                // S16STD / S16SDI
                let post = func == 0x2d;
                let xra = ext32(inst, 6, 4);
                let offset = sext32(inst, 10, 9).wrapping_mul(2);
                let optn2 = ext32(inst, 19, 2);
                let rb = ext32(inst, 21, 5) as usize;
                if optn2 > 1 {
                    return Ok(true);
                }
                let addr = self.gpr[rb].wrapping_add(offset as u32);
                if post {
                    self.set_g(rb as u32, addr);
                }
                let w = (self.x(xra) >> (16 * optn2)) & 0xffff;
                self.mxu_store16(bus, addr, w)?;
                Ok(true)
            }

            0x30 | 0x31 | 0x33 => {
                // D32SLL / D32SLR / D32SAR
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let xrd = ext32(inst, 18, 4);
                let sft = ext32(inst, 22, 4);
                let mut vb = self.x(xrb);
                let mut vc = self.x(xrc);
                if func == 0x30 {
                    vb <<= sft;
                    vc <<= sft;
                } else if func == 0x31 {
                    vb >>= sft;
                    vc >>= sft;
                } else {
                    vb = ((vb as i32) >> sft) as u32;
                    vc = ((vc as i32) >> sft) as u32;
                }
                self.set_x(xra, vb);
                self.set_x(xrd, vc);
                Ok(true)
            }

            0x32 => {
                // D32SARL
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let sft = ext32(inst, 21, 5) >> 1;
                let vb = ((self.x(xrb) as i32) >> sft) as u32;
                let vc = ((self.x(xrc) as i32) >> sft) as u32;
                self.set_x(xra, ((vb & 0xffff) << 16) | (vc & 0xffff));
                Ok(true)
            }

            0x34 | 0x35 | 0x37 => {
                // Q16SLL / Q16SLR / Q16SAR
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let xrd = ext32(inst, 18, 4);
                let sft = ext32(inst, 22, 4);
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                let mut b0 = vb & 0xffff;
                let mut b1 = vb >> 16;
                let mut c0 = vc & 0xffff;
                let mut c1 = vc >> 16;
                if func == 0x34 {
                    b0 <<= sft;
                    b1 <<= sft;
                    c0 <<= sft;
                    c1 <<= sft;
                } else if func == 0x35 {
                    b0 >>= sft;
                    b1 >>= sft;
                    c0 >>= sft;
                    c1 >>= sft;
                } else {
                    b0 = ((b0 as u16 as i16 >> sft) as u16) as u32;
                    b1 = ((b1 as u16 as i16 >> sft) as u16) as u32;
                    c0 = ((c0 as u16 as i16 >> sft) as u16) as u32;
                    c1 = ((c1 as u16 as i16 >> sft) as u16) as u32;
                }
                self.set_x(xra, ((b1 & 0xffff) << 16) | (b0 & 0xffff));
                self.set_x(xrd, ((c1 & 0xffff) << 16) | (c0 & 0xffff));
                Ok(true)
            }

            0x36 => {
                // POOL18: register-shift variants.
                let sub = ext32(inst, 18, 3);
                let xra = ext32(inst, 10, 4);
                let xrd = ext32(inst, 14, 4);
                let rs = ext32(inst, 21, 5) as usize;
                let sh = self.gpr[rs] & 0x0f;
                let va = self.x(xra);
                let vd = self.x(xrd);
                match sub {
                    0 => {
                        self.set_x(xra, va << sh);
                        self.set_x(xrd, vd << sh);
                    }
                    1 => {
                        self.set_x(xra, va >> sh);
                        self.set_x(xrd, vd >> sh);
                    }
                    3 => {
                        self.set_x(xra, ((va as i32) >> sh) as u32);
                        self.set_x(xrd, ((vd as i32) >> sh) as u32);
                    }
                    4 | 5 | 7 => {
                        let mut a = [0u32; 2];
                        let mut d = [0u32; 2];
                        for i in 0..2 {
                            let a0 = (va >> (16 * i)) & 0xffff;
                            let d0 = (vd >> (16 * i)) & 0xffff;
                            let (ra, rd) = match sub {
                                4 => ((a0 << sh) & 0xffff, (d0 << sh) & 0xffff),
                                5 => (a0 >> sh, d0 >> sh),
                                _ => {
                                    let sa = ((a0 as u16 as i16 >> sh) as u16) as u32;
                                    let sd = ((d0 as u16 as i16 >> sh) as u16) as u32;
                                    (sa & 0xffff, sd & 0xffff)
                                }
                            };
                            a[i] = ra;
                            d[i] = rd;
                        }
                        self.set_x(xra, (a[1] << 16) | a[0]);
                        self.set_x(xrd, (d[1] << 16) | d[0]);
                    }
                    _ => return Ok(false),
                }
                Ok(true)
            }

            0x38 | 0x3a => {
                // POOL19/21: Q8MUL / Q8MULSU / Q8MAC / Q8MACSU
                let mac = func == 0x3a;
                let sub = if mac {
                    ext32(inst, 22, 2)
                } else {
                    ext32(inst, 22, 4)
                };
                if sub != 0 && sub != 2 {
                    return Ok(false);
                }
                let su = sub == 2;
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let xrd = ext32(inst, 18, 4);
                let aptn2 = ext32(inst, 24, 2);
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                let mut p = [0u32; 4];
                for (i, slot) in p.iter_mut().enumerate() {
                    let b = if su {
                        s8((vb >> (8 * i)) & 0xff)
                    } else {
                        ((vb >> (8 * i)) & 0xff) as i32
                    };
                    let c = ((vc >> (8 * i)) & 0xff) as i32;
                    *slot = (b * c) as u32;
                }
                if mac {
                    let vd = self.x(xrd);
                    let va = self.x(xra);
                    let d0 = vd & 0xffff;
                    let d1 = vd >> 16;
                    let a0 = va & 0xffff;
                    let a1 = va >> 16;
                    p[0] = if aptn2 & 1 != 0 {
                        d0.wrapping_sub(p[0])
                    } else {
                        d0.wrapping_add(p[0])
                    };
                    p[1] = if aptn2 & 1 != 0 {
                        d1.wrapping_sub(p[1])
                    } else {
                        d1.wrapping_add(p[1])
                    };
                    p[2] = if aptn2 & 2 != 0 {
                        a0.wrapping_sub(p[2])
                    } else {
                        a0.wrapping_add(p[2])
                    };
                    p[3] = if aptn2 & 2 != 0 {
                        a1.wrapping_sub(p[3])
                    } else {
                        a1.wrapping_add(p[3])
                    };
                }
                self.set_x(xrd, ((p[1] & 0xffff) << 16) | (p[0] & 0xffff));
                self.set_x(xra, ((p[3] & 0xffff) << 16) | (p[2] & 0xffff));
                Ok(true)
            }

            0x39 => {
                // POOL20: conditional moves.
                let sub = ext32(inst, 18, 3);
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let mut va = self.x(xra);
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                match sub {
                    0 | 1 => {
                        let movn = sub == 1;
                        for i in 0..4 {
                            let cond = (vb >> (8 * i)) & 0xff;
                            if if movn { cond != 0 } else { cond == 0 } {
                                va = (va & !(0xff << (8 * i))) | (vc & (0xff << (8 * i)));
                            }
                        }
                        self.set_x(xra, va);
                    }
                    2 | 3 => {
                        let movn = sub == 3;
                        for i in 0..2 {
                            let cond = (vb >> (16 * i)) & 0xffff;
                            if if movn { cond != 0 } else { cond == 0 } {
                                va = (va & !(0xffff << (16 * i))) | (vc & (0xffff << (16 * i)));
                            }
                        }
                        self.set_x(xra, va);
                    }
                    4 => {
                        if vb == 0 {
                            self.set_x(xra, vc);
                        }
                    }
                    5 => {
                        if vb != 0 {
                            self.set_x(xra, vc);
                        }
                    }
                    _ => return Ok(false),
                }
                Ok(true)
            }

            0x3b => {
                // Q16SCOP
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let xrd = ext32(inst, 18, 4);
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                let sign = |v: i32| -> u32 {
                    if v < 0 {
                        0xffff
                    } else if v > 0 {
                        1
                    } else {
                        0
                    }
                };
                let rb0 = sign(s16(vb & 0xffff));
                let rb1 = sign(s16(vb >> 16));
                let rc0 = sign(s16(vc & 0xffff));
                let rc1 = sign(s16(vc >> 16));
                self.set_x(xra, (rb1 << 16) | rb0);
                self.set_x(xrd, (rc1 << 16) | rc0);
                Ok(true)
            }

            0x3c => {
                // Q8MADL
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let xrd = ext32(inst, 18, 4);
                let aptn2 = ext32(inst, 24, 2);
                let va = self.x(xra);
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                let mut res = 0u32;
                for i in 0..4 {
                    let a = (va >> (8 * i)) & 0xff;
                    let b = (vb >> (8 * i)) & 0xff;
                    let c = (vc >> (8 * i)) & 0xff;
                    let p = b * c;
                    let sub = if i < 2 {
                        aptn2 & 1 != 0
                    } else {
                        aptn2 & 2 != 0
                    };
                    let r = if sub {
                        a.wrapping_sub(p)
                    } else {
                        a.wrapping_add(p)
                    } & 0xff;
                    res |= r << (8 * i);
                }
                self.set_x(xrd, res);
                Ok(true)
            }

            0x3d => {
                // S32SFL
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let xrd = ext32(inst, 18, 4);
                let ptn2 = ext32(inst, 24, 2);
                let b = self.x(xrb);
                let c = self.x(xrc);
                let b3 = (b >> 24) & 0xff;
                let b2 = (b >> 16) & 0xff;
                let b1 = (b >> 8) & 0xff;
                let b0 = b & 0xff;
                let c3 = (c >> 24) & 0xff;
                let c2 = (c >> 16) & 0xff;
                let c1 = (c >> 8) & 0xff;
                let c0 = c & 0xff;
                let (ra, rd) = match ptn2 {
                    0 => (
                        (b3 << 24) | (c3 << 16) | (b2 << 8) | c2,
                        (b1 << 24) | (c1 << 16) | (b0 << 8) | c0,
                    ),
                    1 => (
                        (b3 << 24) | (b1 << 16) | (c3 << 8) | c1,
                        (b2 << 24) | (b0 << 16) | (c2 << 8) | c0,
                    ),
                    2 => (
                        (b3 << 24) | (c3 << 16) | (b1 << 8) | c1,
                        (b2 << 24) | (c2 << 16) | (b0 << 8) | c0,
                    ),
                    _ => ((b & 0xffff_0000) | (c >> 16), (b << 16) | (c & 0xffff)),
                };
                self.set_x(xra, ra);
                self.set_x(xrd, rd);
                Ok(true)
            }

            0x3e => {
                // Q8SAD
                let xra = ext32(inst, 6, 4);
                let xrb = ext32(inst, 10, 4);
                let xrc = ext32(inst, 14, 4);
                let xrd = ext32(inst, 18, 4);
                let vb = self.x(xrb);
                let vc = self.x(xrc);
                let vd = self.x(xrd);
                let mut sum = 0u32;
                for i in 0..4 {
                    let d = (((vb >> (8 * i)) & 0xff) as i32 - ((vc >> (8 * i)) & 0xff) as i32)
                        .unsigned_abs();
                    sum = sum.wrapping_add(d);
                }
                self.set_x(xra, sum);
                self.set_x(xrd, vd.wrapping_add(sum));
                Ok(true)
            }

            _ => Ok(false),
        }
    }
}
