//! Optional accelerators for the CRC-checked point-reading kernels.
//! Validate the complete operation before writing any guest memory.

use super::{Machine, RAM_SIZE};
use crate::bbk9588::soc::Board;
use image::{codecs::jpeg::JpegDecoder, ColorType, ImageDecoder};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accelerator {
    Fill,
    Copy,
    Move,
    KeyedRow,
    AlphaRow,
    Priority,
    AviRow,
    IwfRow,
    Jpeg,
    Png,
    Rgba565,
    Rgb565,
    SolidRow,
    BitmapRow,
    PortraitRow,
    LandscapeRow,
    AudioWait,
    CalibrationWait,
}

fn buffer(addr: u32, len: usize) -> Option<Range<usize>> {
    let start = Machine::guest_ram_offset(addr)?;
    let end = start.checked_add(len)?;
    (start >= 0x4000 && end <= RAM_SIZE).then_some(start..end)
}

fn word(ram: &[u8], addr: u32, offset: u32) -> Option<u32> {
    let range = buffer(addr.checked_add(offset)?, 4)?;
    Some(u32::from_le_bytes(ram[range].try_into().ok()?))
}

fn separate(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.end <= b.start || b.end <= a.start
}

impl Machine {
    // Advance one IWF subscanline when no new edge starts and the
    // active list has at most one entry. Leave sorting to the firmware.
    pub(super) fn advance_edges(&mut self, budget: u64) -> Option<u64> {
        let ram = &mut self.bus.ram;
        let r = &mut self.cpu.gpr;
        let ctx = r[7];
        if ctx & 3 != 0 || r[19] >= 4 || budget < 19 {
            return None;
        }
        let table = word(ram, ctx, 0x42c)?;
        let index = r[20].checked_add(r[19])?;
        let offset = index.checked_mul(4)?;
        if table & 3 != 0 || word(ram, table, offset)? != 0 {
            return None;
        }
        let head = word(ram, ctx, 0x430)?;
        let cursor = buffer(ctx.checked_add(0x3fe10)?, 4)?;
        let next = word(ram, ctx, 0x3fe10)?.wrapping_add(5);
        let clocks = if head == 0 {
            r[3] = table.wrapping_add(offset);
            r[4] = next;
            r[5] = 0;
            r[8] = ctx + 0x438;
            r[9] = table;
            r[12] = next.wrapping_sub(5);
            r[19] += 1;
            self.cpu.pc = 0x81c9_b660;
            19
        } else {
            if budget < 51
                || (r[22] as i32) < 0
                || head & 3 != 0
                || r[18] & 3 != 0
                || word(ram, head, 0)? != 0
                || word(ram, ctx, 0x3fd7c)? != 0x81c9_c888
                || word(ram, r[18], 0xf0)? != ctx
            {
                return None;
            }
            let info = buffer(ctx, 0x3fe14)?;
            let edge = buffer(head, 0x38)?;
            let owner = buffer(r[18].checked_add(0xf0)?, 4)?;
            if !separate(&edge, &info) || !separate(&owner, &info) {
                return None;
            }
            let end = word(ram, head, 0x14)?;
            let active = (next as i32) < (end as i32);
            let link = ctx + 0x430;
            let anchor = ctx + 0x438;
            if active {
                let step = word(ram, head, 0x30)?;
                let x = word(ram, head, 0x34)?;
                let updated = x.wrapping_add(step);
                ram[edge.start + 0x34..edge.end].copy_from_slice(&updated.to_le_bytes());
                r[6] = head;
                r[9] = updated;
                r[10] = x;
                r[11] = step;
            } else {
                ram[info.start + 0x430..info.start + 0x434].fill(0);
                r[6] = link;
                r[9] = table;
                r[10] = 0x81c9_c888;
                r[11] = next.wrapping_sub(5);
            }
            ram[info.start + 0x440..info.start + 0x444].copy_from_slice(&anchor.to_le_bytes());
            r[2] = end;
            r[3] = if active { ctx } else { 0 };
            r[4] = r[18];
            r[5] = 0;
            r[7] = u32::from(active);
            r[8] = next;
            r[12] = 0;
            r[16] = head;
            r[24] = 0;
            r[31] = 0x81c9_b65c;
            self.cpu.pc = r[31];
            if active {
                51
            } else {
                47
            }
        };
        ram[cursor].copy_from_slice(&next.to_le_bytes());
        r[1] = ctx.wrapping_add(0x40000);
        r[14] = offset;
        r[15] = index;
        r[17] = head;
        Some(clocks - 1)
    }

    // Traverse active edges after the player has sorted a multi-edge row.
    // Each iteration either advances a fixed-point X or unlinks an expired edge.
    pub(super) fn walk_edges(&mut self, budget: u64) -> Option<u64> {
        let ram = &mut self.bus.ram;
        let r = &mut self.cpu.gpr;
        let mut clocks = 0;
        while clocks + 18 <= budget && clocks < 4096 {
            let (ctx, node, link) = (r[3], r[5], r[6]);
            if (ctx | node | link | r[4]) & 3 != 0 {
                break;
            }
            let Some(row) = word(ram, ctx, 0x3fe10) else {
                break;
            };
            let Some(edge) = buffer(node, 0x38) else {
                break;
            };
            let Some(prev) = buffer(link, 4) else { break };
            let Some(owner) = r[4].checked_add(0xf0).and_then(|p| buffer(p, 4)) else {
                break;
            };
            if !separate(&edge, &prev) || !separate(&owner, &prev) || !separate(&owner, &edge) {
                break;
            }
            let read = |i: usize| u32::from_le_bytes(ram[i..i + 4].try_into().unwrap());
            let next = read(edge.start);
            let parent = read(owner.start);
            let end = read(edge.start + 0x14);
            let active = (row as i32) < (end as i32);
            if active {
                let dx = read(edge.start + 0x30);
                let x = read(edge.start + 0x34);
                let pos = x.wrapping_add(dx);
                ram[edge.start + 0x34..edge.end].copy_from_slice(&pos.to_le_bytes());
                r[6] = node;
                r[9] = pos;
                r[10] = x;
                r[11] = dx;
                clocks += 16;
            } else {
                ram[prev].copy_from_slice(&next.to_le_bytes());
                r[3] = next;
                clocks += 12;
            }
            r[2] = end;
            r[5] = next;
            r[7] = u32::from(active);
            r[8] = row;
            r[12] = next;
            if next == 0 {
                self.cpu.pc = 0x81c9_c8ec;
                break;
            }
            r[3] = parent;
            clocks += 2;
        }
        clocks.checked_sub(1)
    }

    // Skip non-opaque mask bytes. Leave the first opaque byte to the guest.
    pub(super) fn scan_mask(&mut self, budget: u64) -> Option<u64> {
        let r = &mut self.cpu.gpr;
        let len = r[7].checked_sub(r[6])?.min((budget / 8).min(4096) as u32);
        if r[14] != 255 || len == 0 {
            return None;
        }
        let addr = r[9].checked_add(r[6])?;
        let bytes = &self.bus.ram[buffer(addr, len as usize)?];
        let n = bytes.iter().position(|&v| v == 255).unwrap_or(bytes.len()) as u32;
        if n == 0 {
            return None;
        }
        r[3] = addr + n - 1;
        r[6] += n;
        r[8] = 1;
        r[5] = u32::from(r[6] < r[7]);
        if r[5] == 0 {
            self.cpu.pc += 32;
        }
        Some(u64::from(n) * 8 - 1)
    }

    // Fixed-point texture coordinates, optional alpha plane, RGB565 destination.
    // Resume at the next pixel if a peripheral event splits the span.
    pub(super) fn draw_sprite(&mut self, budget: u64) -> Option<u64> {
        let r = &mut self.cpu.gpr;
        let ram = &mut self.bus.ram;
        let n = r[14];
        if !(1..=320).contains(&n) || r[17] != 256 || r[29] & 3 != 0 || r[30] & 1 != 0 {
            return None;
        }
        let sp = r[29];
        let stack = buffer(sp, 0x34)?;
        let info = buffer(r[22], 0x21)?;
        let image = word(ram, sp, 0x28)?;
        if image & 1 != 0 || ram[info.start + 32] != 0 {
            return None;
        }
        let size = word(ram, image, 0)?;
        let (w, h) = (size & 65535, size >> 16);
        if w == 0 || h == 0 {
            return None;
        }
        let pixels = w * h;
        let alpha = r[15];
        let bytes = pixels.checked_mul(2)?.max(if alpha == 0 {
            0
        } else {
            alpha.checked_add(pixels)?
        });
        let src = buffer(image, bytes.checked_add(8)? as usize)?;
        let dst = buffer(r[30], n as usize * 2)?;
        if !separate(&dst, &src)
            || !separate(&dst, &stack)
            || !separate(&dst, &info)
            || !separate(&stack, &src)
            || !separate(&stack, &info)
        {
            return None;
        }
        let mut x = word(ram, sp, 0x2c)?;
        let dx = word(ram, sp, 0x30)?;
        let mut y = r[16];
        let mut clocks = 0;
        let mut done = 0;
        while done < n {
            let u = (x as i32) >> 16;
            let v = (y as i32) >> 16;
            let cost = if alpha == 0 { 36 } else { 70 }
                + 2 * u64::from(u < w as i32)
                + u64::from(v < h as i32);
            if clocks + cost > budget {
                break;
            }
            let idx =
                (v.clamp(0, h as i32 - 1) as u32 * w + u.clamp(0, w as i32 - 1) as u32) as usize;
            let a = src.start + 8 + 2 * idx;
            let out = dst.start + 2 * done as usize;
            let fg = u16::from_le_bytes([ram[a], ram[a + 1]]);
            let pixel = if alpha == 0 {
                r[2] = u32::from(fg);
                fg
            } else {
                let bg = u16::from_le_bytes([ram[out], ram[out + 1]]);
                let weight = u32::from(ram[src.start + 8 + alpha as usize + idx]);
                let blend = |mask: u16| {
                    (((u32::from(bg & mask) * (256 - weight) + u32::from(fg & mask) * weight) >> 8)
                        as u16)
                        & mask
                };
                blend(0xf800) | blend(0x7e0) | blend(31)
            };
            ram[out..out + 2].copy_from_slice(&pixel.to_le_bytes());
            x = x.wrapping_add(dx);
            y = y.wrapping_add(r[21]);
            clocks += cost;
            done += 1;
        }
        if done == 0 {
            return None;
        }
        ram[stack.start + 0x2c..stack.start + 0x30].copy_from_slice(&x.to_le_bytes());
        r[14] -= done;
        r[16] = y;
        r[23] = x;
        r[30] += 2 * done;
        if r[14] == 0 {
            self.cpu.pc = 0x81c9_1d54;
        }
        Some(clocks - 1)
    }

    pub(super) fn accelerate(&mut self, op: Accelerator) -> Option<u64> {
        if self.cpu.cp0.interrupt_pending() || self.cpu.cp0.waiting {
            return None;
        }
        let r = &mut self.cpu.gpr;
        let ram = &mut self.bus.ram;
        let pc = self.cpu.pc;
        let clocks = match op {
            Accelerator::CalibrationWait => {
                // Each corner polls the same pen flag with interrupts enabled.
                // Resume before entering the firmware's critical section.
                if self.cpu.cp0.status() & 0x407 != 0x401 || ram[0x89_61c0] != 0 {
                    return None;
                }
                self.cpu.cp0.waiting = true;
                return Some(0);
            }
            Accelerator::AudioWait => {
                // The T800 loops on a byte set by the playback interrupt.
                // Wake at the same load so the guest rechecks the flag.
                if self.cpu.cp0.status() & 0x407 != 0x401 || r[16] != 2 || ram[0x82_bd33] == 2 {
                    return None;
                }
                self.cpu.cp0.waiting = true;
                return Some(0);
            }
            Accelerator::Fill | Accelerator::Copy | Accelerator::Move => {
                let len = r[6] as usize;
                let dst = buffer(r[4], len)?;
                if op == Accelerator::Fill {
                    ram[dst].fill(r[5] as u8);
                } else {
                    let src = buffer(r[5], len)?;
                    if op != Accelerator::Move && !separate(&src, &dst) {
                        return None;
                    }
                    ram.copy_within(src, dst.start);
                }
                r[2] = r[4];
                len
            }
            Accelerator::AviRow if (1..=320).contains(&r[3]) && (r[4] | r[5]) & 1 == 0 => {
                // Descending RGB565 row with a black border, transposed to LCD memory.
                let n = r[3];
                let dst = buffer(r[4].checked_sub((n - 1) * 480)?, (n as usize - 1) * 480 + 2)?;
                let src = buffer(r[5].checked_sub((n - 1) * 2)?, 2 * n as usize)?;
                if !separate(&src, &dst) {
                    return None;
                }
                let visible = r[7] == 0 && r[9] != 0;
                for i in 0..n as usize {
                    let p = dst.start + 480 * i;
                    if visible && ((i + 1) as i32) < r[6] as i32 {
                        let s = src.start + 2 * i;
                        ram.copy_within(s..s + 2, p);
                    } else {
                        ram[p..p + 2].fill(0);
                    }
                }
                r[2] = if visible && r[6] as i32 > 1 {
                    u16::from_le_bytes([ram[src.start], ram[src.start + 1]]) as u32
                } else {
                    u32::from(r[6] as i32 > 1)
                };
                r[3] = 0;
                r[4] -= 480 * n;
                r[5] -= 2 * n;
                self.cpu.pc = pc + 0x30;
                return Some(u64::from(n) * 13 - 1);
            }
            Accelerator::IwfRow
                if r[15] == 0
                    && r[17] & 3 == 0
                    && (1..=280).contains(&r[6])
                    && (r[5] | r[19]) & 1 == 0
                    && r[7] == 224 =>
            {
                let n = r[6];
                let x = word(ram, r[17], 0x24)?;
                let y = word(ram, r[17], 0x28)?.checked_add(r[24])?;
                if x > 320 - n || y > 224 {
                    return None;
                }
                let base = r[19].checked_add(480 * x + 2 * (224 - y))?;
                let src = buffer(r[5], n as usize * 2)?;
                let dst = buffer(base.checked_add(0x780)?, (n as usize - 1) * 480 + 2)?;
                let info = buffer(r[17], 0x2c)?;
                if !separate(&src, &dst) || !separate(&info, &dst) {
                    return None;
                }
                for i in 0..n as usize {
                    let s = src.start + 2 * i;
                    ram.copy_within(s..s + 2, dst.start + 480 * i);
                }
                r[2] = r[19] + 480 * (x + n - 1);
                r[3] = base + 480 * (n - 1);
                r[4] = 0;
                r[5] += 2 * n;
                r[15] = n;
                r[16] = u16::from_le_bytes([ram[src.end - 2], ram[src.end - 1]]) as u32;
                self.cpu.pc = pc + 0x50;
                return Some(u64::from(n) * 20 - 1);
            }
            Accelerator::Priority => {
                // Find the highest pending interrupt and resume after the scan.
                let portrait = self.soc.borrow().board == Board::ModelT800;
                let mask = if portrait { r[3] } else { r[5] };
                let bit = mask.checked_ilog2()?;
                if !portrait && r[4] != 31 {
                    return None;
                }
                r[4] = bit;
                if portrait {
                    r[5] = 1;
                    r[2] = 1 << bit;
                    self.cpu.pc = pc + 0x30;
                    return Some(5 + u64::from(31 - bit) * 7);
                }

                r[3] = 1;
                r[2] = 0x3021_0000;
                self.cpu.pc = pc + 0x1c;
                return Some(4 + u64::from(31 - bit) * 6);
            }
            Accelerator::KeyedRow | Accelerator::AlphaRow => {
                let alpha = op == Accelerator::AlphaRow;
                let n = r[7];
                if !(1..=320).contains(&n) || r[6] & 1 != 0 {
                    return None;
                }
                let src = if alpha {
                    if r[24] != 255 || r[15] != 0xffff_f800 || r[25] != 0xf800 {
                        return None;
                    }
                    buffer(r[14].checked_add(r[13])?, n as usize * 3)?
                } else {
                    if r[4] & 1 != 0 {
                        return None;
                    }
                    buffer(r[4], n as usize * 2)?
                };
                let reverse = r[12] != 0;
                let base = if reverse {
                    r[6].checked_sub(2 * n - 2)?
                } else {
                    r[6]
                };
                let dst = buffer(base, 2 * n as usize)?;
                if !separate(&src, &dst) {
                    return None;
                }
                for i in 0..n as usize {
                    let p = src.start + i * if alpha { 3 } else { 2 };
                    let pixel = u16::from_le_bytes([ram[p], ram[p + 1]]);
                    let out = if reverse {
                        dst.end - 2 - i * 2
                    } else {
                        dst.start + i * 2
                    };
                    let value = if alpha {
                        let bg = u16::from_le_bytes([ram[out], ram[out + 1]]);
                        blend565(bg, pixel, ram[p + 2])
                    } else if r[10] != 0 && u32::from(pixel) == r[13] {
                        continue;
                    } else {
                        pixel
                    };
                    ram[out..out + 2].copy_from_slice(&value.to_le_bytes());
                }
                // Both loops jump directly to the row function's epilogue.
                r[7] = 0;
                r[6] = if reverse { base - 2 } else { base + 2 * n };
                if alpha {
                    r[13] = r[13].wrapping_add(3 * n);
                    self.cpu.pc = pc + 0x108;
                } else {
                    r[4] += 2 * n;
                    self.cpu.pc = pc + 0x38;
                }
                return Some(u64::from(n));
            }
            Accelerator::Png => {
                // T900 has already processed the header and allocated the rows.
                // Resume at the guest's row table and decoder cleanup.
                let pixels = png(ram, r, &mut self.hle.as_mut()?.disks[3])?;
                self.cpu.pc = pc + 0x14;
                return Some(pixels as u64);
            }
            Accelerator::Rgba565 => {
                // Convert RGBA icons to RGB565 with a separate alpha byte.
                let (w, h) = (r[16] as usize, r[18] as usize);
                if !(1..=640).contains(&w) || !(1..=640).contains(&h) {
                    return None;
                }
                let src = buffer(r[22], w * h * 4)?;
                let dst = buffer(r[2], w * h * 3)?;
                if !separate(&src, &dst) {
                    return None;
                }
                for (i, j) in src.step_by(4).zip(dst.step_by(3)) {
                    let pixel = rgb565(&ram[i..i + 3]);
                    ram[j..j + 2].copy_from_slice(&pixel);
                    ram[j + 2] = ram[i + 3];
                }
                r[9] = r[2];
                self.cpu.pc = pc + 0x98;
                return Some((w * h) as u64);
            }
            Accelerator::Jpeg => {
                // The guest parsed the header and allocated the bitmap.
                // Resume at jpeg_destroy_decompress with a success result.
                let pixels = jpeg(ram, r[21], r[19], r[20])?;
                r[16] = 0;
                self.cpu.pc = pc + 0xbc;
                return Some(pixels as u64);
            }
            Accelerator::Rgb565 => {
                let pixels = pack(ram, r, self.soc.borrow().board == Board::ModelT800)?;
                r[2] = 0;
                pixels
            }
            Accelerator::SolidRow | Accelerator::BitmapRow => {
                let mode = if self.soc.borrow().board == Board::ModelT800 {
                    0x8062_90e4
                } else {
                    0x8067_5548
                };
                if word(ram, mode, 0)? != 0 {
                    return None;
                }
                row(ram, r, op == Accelerator::SolidRow)?
            }
            // Resume just past the branch delay slot with the loop's final
            // pixel, pointers and counter in their original registers.
            Accelerator::PortraitRow if r[5] == 239 && (r[4] | r[3]) & 1 == 0 => {
                let src = buffer(r[4], 480)?;
                let dst = buffer(r[3].checked_sub(478)?, 480)?;
                if !separate(&src, &dst) {
                    return None;
                }
                for x in 0..240 {
                    let i = src.start + x * 2;
                    ram.copy_within(i..i + 2, dst.end - 2 - x * 2);
                }
                r[2] = u16::from_le_bytes([ram[src.end - 2], ram[src.end - 1]]) as u32;
                r[3] -= 480;
                r[4] += 480;
                r[5] = u32::MAX;
                self.cpu.pc = pc + 24;
                return Some(240);
            }
            Accelerator::LandscapeRow if r[4] == 319 && (r[5] | r[3]) & 1 == 0 => {
                let src = buffer(r[5], 640)?;
                let dst = buffer(r[3], 319 * 480 + 2)?;
                if !separate(&src, &dst) {
                    return None;
                }
                for x in 0..320 {
                    let i = src.start + x * 2;
                    ram.copy_within(i..i + 2, dst.start + x * 480);
                }
                r[2] = u16::from_le_bytes([ram[src.end - 2], ram[src.end - 1]]) as u32;
                r[3] += 320 * 480;
                r[4] = u32::MAX;
                r[5] += 640;
                self.cpu.pc = pc + 24;
                return Some(320);
            }
            _ => return None,
        };
        self.cpu.return_from_hook();
        Some(clocks as u64)
    }
}

// The T900 resource reader uses handle 1 on volume 3. Its descriptor
// stores the current byte offset, resource start and byte length.
fn png(ram: &mut [u8], r: &[u32; 32], disk: &mut super::VirtualDisk) -> Option<usize> {
    const HANDLE: u32 = 0x80bd_640c;
    let cursor = buffer(HANDLE, 4)?;
    let current = word(ram, HANDLE, 0)?;
    let start = word(ram, HANDLE, 4)?;
    let end = start.checked_add(word(ram, HANDLE, 8)?)?;
    if !(start..end).contains(&current) {
        return None;
    }
    let w = word(ram, r[20], 0)?;
    let h = word(ram, r[18], 0)?;
    let channels = word(ram, r[21], 0)?;
    if !(1..=640).contains(&w)
        || !(1..=640).contains(&h)
        || !matches!(channels, 3 | 4)
        || r[16] != w * channels
    {
        return None;
    }
    let dst = buffer(r[22], (w * h * channels) as usize)?;
    // The handle points just past the first IDAT header inside a larger
    // archive. Only handle small icons with a nearby, matching PNG header.
    let base = current.saturating_sub(4096).max(start);
    let limit = end.min(current.saturating_add(256 * 1024));
    let skip = base as usize % 512;
    let len = skip + (limit - base) as usize;
    let mut sectors = vec![0; len.next_multiple_of(512)];
    disk.read_sectors(u64::from(base / 512), &mut sectors);
    let bytes = &sectors[skip..len];
    let offset = (current - base) as usize;
    let header = bytes[..offset]
        .windows(8)
        .rposition(|b| b == b"\x89PNG\r\n\x1a\n")?;
    let mut pos = header + 8;
    let mut first_data = None;
    loop {
        let chunk = bytes.get(pos..)?.get(..8)?;
        let size = u32::from_be_bytes(chunk[..4].try_into().ok()?) as usize;
        if &chunk[4..] == b"IDAT" {
            first_data.get_or_insert(pos + 8);
        }
        pos = pos.checked_add(12)?.checked_add(size)?;
        if &chunk[4..] == b"IEND" {
            break;
        }
    }
    if first_data != Some(offset) || !separate(&cursor, &dst) {
        return None;
    }
    let bytes = bytes.get(header..pos)?;
    let decoder = image::codecs::png::PngDecoder::new(std::io::Cursor::new(bytes)).ok()?;
    let format = if channels == 3 {
        ColorType::Rgb8
    } else {
        ColorType::Rgba8
    };
    if decoder.dimensions() != (w, h) || decoder.color_type() != format {
        return None;
    }
    let mut pixels = vec![0; dst.len()];
    decoder.read_image(&mut pixels).ok()?;
    ram[dst].copy_from_slice(&pixels);
    ram[cursor].copy_from_slice(&(base + pos as u32).to_le_bytes());
    Some((w * h) as usize)
}

fn jpeg(ram: &mut [u8], info: u32, bitmap: u32, scale: u32) -> Option<usize> {
    let w = word(ram, bitmap, 4)?;
    let h = word(ram, bitmap, 8)?;
    let pitch = word(ram, bitmap, 16)? as usize;
    if scale != 0
        || w == 0
        || h == 0
        || w > 640
        || h > 640
        || word(ram, bitmap, 0)? != 24
        || pitch < w as usize * 3
        || pitch > 2048
    {
        return None;
    }
    let src = word(ram, info, 0x18)?;
    let size = word(ram, src, 0x24)? as usize;
    if size > 2 * 1024 * 1024 {
        return None;
    }
    let input = buffer(word(ram, src, 0x20)?, size)?;
    let dst = buffer(word(ram, bitmap, 0x24)?, pitch * h as usize)?;
    if !separate(&input, &dst) {
        return None;
    }
    let decoder = JpegDecoder::new(std::io::Cursor::new(&ram[input])).ok()?;
    if decoder.dimensions() != (w, h) || decoder.color_type() != ColorType::Rgb8 {
        return None;
    }
    let mut rgb = vec![0; decoder.total_bytes() as usize];
    decoder.read_image(&mut rgb).ok()?;
    for (out, line) in ram[dst]
        .chunks_exact_mut(pitch)
        .zip(rgb.chunks_exact(w as usize * 3))
    {
        out[..line.len()].copy_from_slice(line);
    }
    Some(w as usize * h as usize)
}

// The firmware interpolates each masked field before truncating to RGB565.
fn blend565(bg: u16, fg: u16, alpha: u8) -> u16 {
    if alpha == 255 {
        return fg;
    }
    let channel = |mask: u16| {
        let a = bg & mask;
        let b = fg & mask;
        let step = ((u32::from(a.abs_diff(b)) * u32::from(alpha)) >> 8) as u16;
        (if b > a { a + step } else { a - step }) & mask
    };
    channel(0xf800) | channel(0x7e0) | channel(31)
}

fn rgb565(rgb: &[u8]) -> [u8; 2] {
    ((u16::from(rgb[0] & 0xf8) << 8) | (u16::from(rgb[1] & 0xfc) << 3) | u16::from(rgb[2] >> 3))
        .to_le_bytes()
}

// RGB triples and row stride come from the bitmap conversion call.
// Only the top-down RGB565 destination is handled here.
fn pack(ram: &mut [u8], r: &[u32; 32], portrait: bool) -> Option<usize> {
    let (w, h) = (r[5] as usize, r[6] as usize);
    let pitch = word(ram, r[29], 20)? as usize;
    let dst = word(ram, r[29], 24)?;
    let context = if r[4] != 0 {
        r[4]
    } else if portrait {
        0x808b_7940
    } else {
        0x80a7_a640
    };
    let surface = word(ram, context, 16)?;
    if w == 0
        || w > 640
        || h == 0
        || h > 640
        || pitch < w * 3
        || pitch > 2048
        || word(ram, surface, 20)? != 16
        || word(ram, r[29], 16)? != 1
        || word(ram, r[29], 28)? != 0
        || dst & 1 != 0
    {
        return None;
    }
    let src = buffer(r[7], pitch * h)?;
    let dst = buffer(dst, w * h * 2)?;
    if !separate(&src, &dst) {
        return None;
    }
    for y in 0..h {
        for x in 0..w {
            let i = src.start + y * pitch + x * 3;
            let pixel = rgb565(&ram[i..i + 3]);
            let j = dst.start + (y * w + x) * 2;
            ram[j..j + 2].copy_from_slice(&pixel);
        }
    }
    Some(w * h)
}

// The fifth argument is either a solid colour or a pointer to one row.
fn row(ram: &mut [u8], r: &[u32; 32], fill: bool) -> Option<usize> {
    let (surface, x, y, n) = (r[4], r[5], r[6], r[7]);
    let pitch = word(ram, surface, 24)?;
    if n == 0 || n > 640 || x > 640 || y > 640 || (x + n) * 2 > pitch || pitch > 2048 {
        return None;
    }
    let addr = word(ram, surface, 0x44)?.checked_add(y * pitch + x * 2)?;
    if addr & 1 != 0 {
        return None;
    }
    let dst = buffer(addr, n as usize * 2)?;
    let key = if word(ram, surface, 0x4c)? != 0 {
        Some(word(ram, surface, 0x48)?)
    } else {
        None
    };
    let value = word(ram, r[29], 16)?;
    if fill {
        if key == Some(value) {
            return Some(n as usize);
        }
        ram[dst]
            .as_chunks_mut::<2>()
            .0
            .fill((value as u16).to_le_bytes());
    } else {
        if value & 1 != 0 {
            return None;
        }
        let src = buffer(value, n as usize * 2)?;
        if !separate(&src, &dst) {
            return None;
        }
        if let Some(key) = key {
            for (i, j) in src.step_by(2).zip(dst.step_by(2)) {
                let pixel = u16::from_le_bytes([ram[i], ram[i + 1]]);
                if u32::from(pixel) != key {
                    ram[j..j + 2].copy_from_slice(&pixel.to_le_bytes());
                }
            }
        } else {
            ram.copy_within(src, dst.start);
        }
    }
    Some(n as usize)
}
