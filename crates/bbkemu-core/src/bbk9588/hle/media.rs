//! T900 overlay entry points. Both players occupy the same SDRAM window.
use super::{crc32, Accelerator, Machine};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Overlay {
    Unknown,
    Avi,
    Iwf,
}

impl Overlay {
    pub(super) fn identify(image: &[u8]) -> Self {
        match (image.len(), crc32(image)) {
            (3170304, 0xe86a_3608) => Self::Avi,
            (1884160, 0x56de_c77c) => Self::Iwf,
            _ => Self::Unknown,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Op {
    Fill,
    Copy,
    Move,
    AviRow,
    IwfRow,
    MaskScan,
    Edges,
    WalkEdges,
    Sprite,
    Compare32,
    Compare64,
    Add32,
    Sub32,
    Mul32,
    Div32,
    IntTo32,
    From32,
    Widen,
    Add64,
    Sub64,
    Mul64,
    Div64,
    IntTo64,
    From64,
    Neg64,
    Narrow,
}

use Op::*;
use Overlay::{Avi, Iwf};

// Estimated guest clocks, measured by single-stepping the soft-float routines.
pub(super) const ENTRIES: &[(u32, Overlay, Op, u64)] = &[
    (0x81c0_0450, Iwf, Fill, 0),
    (0x81c0_0478, Iwf, Copy, 0),
    (0x81c0_32d0, Avi, Copy, 0),
    (0x81c0_3384, Avi, Move, 0),
    (0x81c0_3408, Avi, Fill, 0),
    (0x81c0_5c5c, Iwf, IwfRow, 0),
    (0x81c4_2dc8, Avi, AviRow, 0),
    (0x81c8_59b0, Iwf, MaskScan, 0),
    (0x81c9_1c3c, Iwf, Sprite, 0),
    (0x81c9_b59c, Iwf, Edges, 0),
    (0x81c9_c89c, Iwf, WalkEdges, 0),
    (0x81d2_7c80, Iwf, Add64, 250),
    (0x81d2_7ce8, Iwf, Sub64, 265),
    (0x81d2_7d60, Iwf, Mul64, 300),
    (0x81d2_80f0, Iwf, Div64, 1330),
    (0x81d2_8320, Iwf, Compare64, 130),
    (0x81d2_83b0, Iwf, Compare64, 130),
    (0x81d2_8440, Iwf, Compare64, 130),
    (0x81d2_84d0, Iwf, Compare64, 130),
    (0x81d2_8560, Iwf, Compare64, 130),
    (0x81d2_85f0, Iwf, Compare64, 130),
    (0x81d2_8680, Iwf, IntTo64, 800),
    (0x81d2_8770, Iwf, From64, 72),
    (0x81d2_8850, Iwf, Neg64, 112),
    (0x81e0_eaec, Avi, Add32, 185),
    (0x81e0_eb4c, Avi, Sub32, 198),
    (0x81e0_ebc0, Avi, Mul32, 170),
    (0x81e0_edb0, Avi, Div32, 370),
    (0x81e0_ef20, Avi, Compare32, 130),
    (0x81e0_efb0, Avi, Compare32, 130),
    (0x81e0_f040, Avi, Compare32, 130),
    (0x81e0_f0d0, Avi, Compare32, 130),
    (0x81e0_f160, Avi, Compare32, 130),
    (0x81e0_f1f0, Avi, Compare32, 130),
    (0x81e0_f280, Avi, IntTo32, 204),
    (0x81e0_f340, Avi, From32, 56),
    (0x81e0_f420, Avi, Widen, 125),
    (0x81e0_f7e0, Avi, Add64, 250),
    (0x81e0_f848, Avi, Sub64, 265),
    (0x81e0_f8c0, Avi, Mul64, 300),
    (0x81e0_fc50, Avi, Div64, 1330),
    (0x81e0_fe80, Avi, Compare64, 130),
    (0x81e0_ff10, Avi, Compare64, 130),
    (0x81e0_ffa0, Avi, Compare64, 130),
    (0x81e1_0030, Avi, Compare64, 130),
    (0x81e1_00c0, Avi, Compare64, 130),
    (0x81e1_0150, Avi, Compare64, 130),
    (0x81e1_01e0, Avi, IntTo64, 800),
    (0x81e1_02d0, Avi, From64, 72),
    (0x81e1_03b0, Avi, Neg64, 112),
    (0x81e1_0440, Avi, Narrow, 121),
];

impl Machine {
    pub(super) fn media_hook(&mut self, pc: u32, budget: u64) -> Option<u64> {
        let index = ENTRIES.binary_search_by_key(&pc, |e| e.0).ok()?;
        let (_, overlay, op, clocks) = ENTRIES[index];
        if self.hle.as_ref()?.media != overlay
            || self.cpu.cp0.interrupt_pending()
            || self.cpu.cp0.waiting
        {
            return None;
        }
        match op {
            Fill => self.accelerate(Accelerator::Fill),
            Copy => self.accelerate(Accelerator::Copy),
            Move => self.accelerate(Accelerator::Move),
            AviRow => self.accelerate(Accelerator::AviRow),
            IwfRow => self.accelerate(Accelerator::IwfRow),
            WalkEdges => self.walk_edges(budget.min(self.cpu.cp0.cycles_to_compare())),
            Edges => self.advance_edges(budget.min(self.cpu.cp0.cycles_to_compare())),
            MaskScan => self.scan_mask(budget.min(self.cpu.cp0.cycles_to_compare())),
            Sprite => self.draw_sprite(budget.min(self.cpu.cp0.cycles_to_compare())),
            _ => {
                let r = &mut self.cpu.gpr;
                let (lo, hi) = op.eval([r[4], r[5], r[6], r[7]])?;
                r[2] = lo;
                if let Some(hi) = hi {
                    r[3] = hi;
                }
                self.cpu.return_from_hook();
                Some(clocks - 1)
            }
        }
    }
}

impl Op {
    // O32 passes each double in a little-endian register pair. Delegate
    // exceptional inputs and results to the guest library.
    fn eval(self, [a, b, c, d]: [u32; 4]) -> Option<(u32, Option<u32>)> {
        let single = |bits| {
            let v = f32::from_bits(bits);
            v.is_finite().then_some(v)
        };
        let double = |lo, hi| {
            let v = f64::from_bits(u64::from(lo) | (u64::from(hi) << 32));
            v.is_finite().then_some(v)
        };
        let int = |v: f64| {
            ((i32::MIN as f64..=i32::MAX as f64).contains(&v)).then_some((v as i32 as u32, None))
        };
        let x = || single(a);
        let y = || single(b);
        let p = || double(a, b);
        let q = || double(c, d);
        let small = |v: f32| v.is_finite().then_some((v.to_bits(), None));
        let v = match self {
            Compare32 => return Some((x()?.partial_cmp(&y()?)? as i32 as u32, None)),
            Compare64 => return Some((p()?.partial_cmp(&q()?)? as i32 as u32, None)),
            Add32 => return small(x()? + y()?),
            Sub32 => return small(x()? - y()?),
            Mul32 => return small(x()? * y()?),
            Div32 => return small(x()? / y()?),
            IntTo32 => return small(a as i32 as f32),
            From32 => return int(f64::from(x()?)),
            Widen => f64::from(x()?),
            Add64 => p()? + q()?,
            Sub64 => p()? - q()?,
            Mul64 => p()? * q()?,
            Div64 => p()? / q()?,
            IntTo64 => f64::from(a as i32),
            From64 => return int(p()?),
            Neg64 => -p()?,
            Narrow => return small(p()? as f32),
            _ => return None,
        };
        let bits = v.to_bits();
        v.is_finite()
            .then_some((bits as u32, Some((bits >> 32) as u32)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bbk9588::{cpu::Cpu, hle::Hook};

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and the T900 media overlays"]
    fn t900_media_rows_match_guest_pixels_and_loop_exits() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut m = Machine::new_t900(
            crate::firmware::load_pointread(&root, &crate::model::MODEL_T900, None).unwrap(),
        )
        .unwrap();
        let src = 0x8100_0000;
        let dst = 0x8101_0000;
        let area = 0x1010000..0x1012000;
        for i in 0..24 {
            m.bus.ram[0x1000000 + i] = (i * 53) as u8;
        }
        for (pc, offset) in [
            (0x81c4_2dc8, 0x30),
            (0x81c0_5c5c, 0x50),
            (0x8018_7518, 0x38),
            (0x8018_73ac, 0x108),
        ] {
            for flag in [0, 1] {
                let mut cpu = Cpu::new(pc);
                let r = &mut cpu.gpr;
                r[29] = 0x8103_0000;
                match pc {
                    0x81c4_2dc8 => {
                        m.call_hook(Hook::LoadAvi);
                        r[3] = 8;
                        r[4] = dst + 7 * 480;
                        r[5] = src + 14;
                        r[6] = 6;
                        r[9] = flag;
                    }
                    0x81c0_5c5c => {
                        m.call_hook(Hook::LoadFlash);
                        r[5] = src;
                        r[6] = 8;
                        r[7] = 224;
                        r[17] = 0x8102_0000;
                        r[19] = dst;
                        r[24] = flag;
                    }
                    _ => {
                        r[4] = src;
                        r[6] = dst + flag * 14;
                        r[7] = 8;
                        r[10] = 1;
                        r[12] = flag;
                        if pc == 0x8018_7518 {
                            r[13] = 0x3500;
                        } else {
                            r[14] = src;
                            r[15] = 0xffff_f800;
                            r[24] = 255;
                            r[25] = 0xf800;
                        }
                    }
                }
                m.bus.ram[area.clone()].fill(0x55);
                let mut guest = Cpu::new(pc);
                guest.gpr = cpu.gpr;
                while guest.pc != pc + offset {
                    assert!(
                        guest.instructions < 1000 && guest.faults.is_empty(),
                        "{pc:x} at {:x}",
                        guest.pc
                    );
                    guest.step(&mut m.bus);
                }
                let expected = m.bus.ram[area.clone()].to_vec();
                m.bus.ram[area.clone()].fill(0x55);
                m.cpu = cpu;
                assert!(m.try_hook().is_some());
                assert_eq!(m.cpu.pc, guest.pc);
                for (a, b) in m.bus.ram[area.clone()].iter().zip(expected) {
                    assert_eq!(*a, b, "{pc:x} flag={flag}");
                }
                // Kernel rows return immediately and discard caller-saved scratch registers.
                let first = if pc >= 0x81c0_0000 {
                    2
                } else {
                    assert_eq!(&m.cpu.gpr[6..8], &guest.gpr[6..8]);
                    12
                };
                assert_eq!(
                    &m.cpu.gpr[first..],
                    &guest.gpr[first..],
                    "{pc:x} flag={flag}"
                );
            }
        }
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and the T900 IWF overlay"]
    fn t900_iwf_spans_match_guest_cycles_pixels_and_coordinates() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut m = Machine::new_t900(
            crate::firmware::load_pointread(&root, &crate::model::MODEL_T900, None).unwrap(),
        )
        .unwrap();
        m.call_hook(Hook::LoadFlash);
        for end in [None, Some(5), Some(6)] {
            let pc = 0x81c9_b59c;
            let ctx = 0x81000000;
            let node = 0x81060000;
            let mut guest = Cpu::new(pc);
            guest.gpr[7] = ctx;
            guest.gpr[18] = 0x81070000;
            let init = guest.gpr;
            let setup = |bus: &mut crate::bbk9588::bus::Bus| {
                bus.write_phys(ctx + 0x42c, 4, 0x81050000);
                bus.write_phys(ctx + 0x430, 4, if end.is_some() { node } else { 0 });
                bus.write_phys(ctx + 0x440, 4, 0);
                bus.write_phys(ctx + 0x3fe10, 4, 0);
                bus.write_phys(ctx + 0x3fd7c, 4, 0x81c9c888);
                bus.write_phys(0x810700f0, 4, ctx);
                bus.write_phys(node + 0x14, 4, end.unwrap_or(0));
                bus.write_phys(node + 0x30, 4, 9);
                bus.write_phys(node + 0x34, 4, 3);
            };
            setup(&mut m.bus);
            while ![0x81c9_b65c, 0x81c9_b660].contains(&guest.pc) {
                assert!(guest.instructions < 60);
                guest.step(&mut m.bus);
            }
            let range = 0x1000000..0x1060038;
            let expected = m.bus.ram[range.clone()].to_vec();
            setup(&mut m.bus);
            m.cpu = Cpu::new(pc);
            m.cpu.gpr = init;
            assert!(m.try_hook_until(18).is_none());
            let cycles = m.try_hook().unwrap() + 1;
            assert_eq!(m.cpu.pc, guest.pc);
            assert_eq!(m.cpu.gpr, guest.gpr);
            assert_eq!(m.bus.ram[range], expected);
            assert_eq!(cycles, guest.instructions);
        }
        // An expired edge between two live ones must update the preceding link.
        let pc = 0x81c9_c89c;
        let mut guest = Cpu::new(pc);
        guest.gpr[3] = 0x81000000;
        guest.gpr[4] = 0x81070000;
        guest.gpr[5] = 0x81060000;
        guest.gpr[6] = 0x81000430;
        let init = guest.gpr;
        for (i, end) in [9, 5, 8].into_iter().enumerate() {
            let node = 0x81060000 + i as u32 * 64;
            m.bus
                .write_phys(node, 4, if i == 2 { 0 } else { node + 64 });
            m.bus.write_phys(node + 0x14, 4, end);
            m.bus.write_phys(node + 0x30, 4, 3);
        }
        let range = 0x1060000..0x10600c0;
        let original = m.bus.ram[range.clone()].to_vec();
        while guest.pc != 0x81c9_c8ec {
            assert!(guest.instructions < 60);
            guest.step(&mut m.bus);
        }
        let expected = m.bus.ram[range.clone()].to_vec();
        m.bus.ram[range.clone()].copy_from_slice(&original);
        m.cpu = Cpu::new(pc);
        m.cpu.gpr = init;
        let first = m.try_hook_until(18).unwrap() + 1;
        assert_eq!(first, 18);
        assert_eq!(m.cpu.pc, pc);
        assert_eq!(first + m.try_hook().unwrap() + 1, guest.instructions);
        assert_eq!(m.cpu.pc, guest.pc);
        assert_eq!(m.cpu.gpr, guest.gpr);
        assert_eq!(m.bus.ram[range], expected);
        for alpha in [0, 16] {
            let pc = 0x81c9_1c3c;
            let mut guest = Cpu::new(pc);
            let r = &mut guest.gpr;
            r[14] = 8;
            r[15] = alpha;
            r[17] = 256;
            r[16] = 0xffff_0000;
            r[21] = 0x8000;
            r[22] = 0x8103_0000;
            r[29] = 0x8102_0000;
            r[30] = 0x8101_0000;
            let init = guest.gpr;
            let dst = 0x1010000..0x1010010;
            m.bus.write_phys(0x1000000, 4, 0x20004);
            for i in 0..24 {
                m.bus.ram[0x1000008 + i] = (i * 79) as u8;
            }
            m.bus.write_phys(0x1020028, 4, 0x8100_0000);
            m.bus.write_phys(0x1020030, 4, 0x10000);
            m.bus.write_phys(0x102002c, 4, 0xfffe_0000);
            m.bus.ram[dst.clone()].fill(0x79);
            while guest.pc != 0x81c9_1d54 {
                assert!(guest.instructions < 1000 && guest.faults.is_empty());
                guest.step(&mut m.bus);
            }
            let expected = m.bus.ram[dst.clone()].to_vec();
            let x = m.bus.read_phys(0x102002c, 4);
            m.bus.ram[dst.clone()].fill(0x79);
            m.bus.write_phys(0x102002c, 4, 0xfffe_0000);
            m.cpu = Cpu::new(pc);
            m.cpu.gpr = init;
            assert!(m.try_hook_until(3).is_none());
            let mut cycles = 0;
            while m.cpu.pc == pc {
                let used = m.try_hook_until(150).unwrap() + 1;
                assert!(used <= 150);
                cycles += used;
                assert!(cycles < 1000);
            }
            assert_eq!(m.cpu.pc, guest.pc);
            assert_eq!(m.bus.ram[dst], expected);
            assert_eq!(m.bus.read_phys(0x102002c, 4), x);
            for index in [2, 14, 16, 23, 30] {
                assert_eq!(m.cpu.gpr[index], guest.gpr[index]);
            }
            assert_eq!(cycles, guest.instructions);
        }
        m.cpu = Cpu::new(0x81c8_59b0);
        m.cpu.gpr[9] = 0x8100_0000;
        m.cpu.gpr[14] = 255;
        m.cpu.gpr[7] = 8;
        m.bus.load_phys(0x1000000, &[1, 2, 3, 4, 5, 255, 6, 7]);
        assert_eq!(m.try_hook_until(17), Some(15));
        assert_eq!(m.try_hook(), Some(23));
        assert_eq!(m.cpu.gpr[6], 5);
        assert!(m.try_hook().is_none());
    }

    #[test]
    fn unknown_overlays_and_exceptional_operands_fall_back() {
        assert!(ENTRIES.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(Overlay::identify(&[0; 32]) == Overlay::Unknown);
        assert!(Div64.eval([0, 0x3ff00000, 0, 0]).is_none());
        assert!(Compare32.eval([f32::NAN.to_bits(), 0, 0, 0]).is_none());
        assert!(From64.eval([0, 0x42000000, 0, 0]).is_none());
    }

    #[test]
    #[ignore = "requires BBKEMU_SYSTEM_DIR and the T900 media overlays"]
    fn t900_media_math_matches_guest_subroutines() {
        let root = std::path::PathBuf::from(std::env::var_os("BBKEMU_SYSTEM_DIR").unwrap());
        let mut m = Machine::new_t900(
            crate::firmware::load_pointread(&root, &crate::model::MODEL_T900, None).unwrap(),
        )
        .unwrap();
        for (hook, image) in [(Hook::LoadAvi, Avi), (Hook::LoadFlash, Iwf)] {
            m.call_hook(hook);
            for &(pc, overlay, op, cycles) in ENTRIES {
                if cycles == 0 {
                    continue;
                }
                if image != overlay {
                    m.cpu = Cpu::new(pc);
                    assert!(m.try_hook().is_none());
                    continue;
                }
                for (x, y) in [
                    (2.75f64, 1.5f64),
                    (-0.125, 2.),
                    (0., -1.),
                    (1., 1.),
                    (-123.125, -3.5),
                ] {
                    let args = match op {
                        IntTo32 | IntTo64 => [x as i32 as u32, 0, 0, 0],
                        Add32 | Sub32 | Mul32 | Div32 | Compare32 | From32 | Widen => {
                            [(x as f32).to_bits(), (y as f32).to_bits(), 0, 0]
                        }
                        _ => [
                            x.to_bits() as u32,
                            (x.to_bits() >> 32) as u32,
                            y.to_bits() as u32,
                            (y.to_bits() >> 32) as u32,
                        ],
                    };
                    let init = || {
                        let mut cpu = Cpu::new(pc);
                        cpu.gpr[4..8].copy_from_slice(&args);
                        cpu.gpr[29] = 0x8100_0000;
                        cpu.gpr[31] = 0x8000_0000;
                        cpu
                    };
                    let mut guest = init();
                    while guest.pc != 0x8000_0000 {
                        assert!(
                            guest.instructions < 5000 && guest.faults.is_empty(),
                            "{pc:x}"
                        );
                        guest.step(&mut m.bus);
                    }
                    m.cpu = init();
                    assert!(m.try_hook().is_some(), "{pc:x}");
                    assert_eq!(m.cpu.pc, guest.pc);
                    let end =
                        if matches!(op, Add64 | Sub64 | Mul64 | Div64 | Widen | IntTo64 | Neg64) {
                            4
                        } else {
                            3
                        };
                    assert_eq!(&m.cpu.gpr[2..end], &guest.gpr[2..end], "{pc:x} {x} {y}");
                }
            }
        }
    }
}
