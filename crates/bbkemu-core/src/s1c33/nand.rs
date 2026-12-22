//! Large-page NAND with a separate program cache and two 256-byte ECC lanes.
pub const PAGE: usize = 2112;
pub const BLOCK: usize = PAGE * 64;
pub const SIZE: usize = BLOCK * 2048;

pub(super) struct Nand {
    pub image: Vec<u8>,
    pub dirty: std::collections::BTreeSet<usize>,
    id: [u8; 4],
    cmd: u8,
    addr: [u8; 5],
    n: usize,
    page: usize,
    col: usize,
    cache: Vec<u8>,
    ecc_count: usize,
}
impl Nand {
    pub fn new(image: Vec<u8>, id: u32) -> Self {
        Self {
            image,
            dirty: Default::default(),
            id: id.to_be_bytes(),
            cmd: 0,
            addr: [0; 5],
            n: 0,
            page: 0,
            col: 0,
            cache: vec![255; PAGE],
            ecc_count: 0,
        }
    }
    fn command(&mut self, v: u8) {
        match v {
            0x00 | 0x60 | 0x80 | 0x90 | 0x05 | 0x85 | 0xff => {
                self.n = 0;
                self.addr.fill(0);
                self.col = 0;
                if v == 0x80 {
                    self.cache.fill(255)
                }
            }
            0x30 | 0x35 => {
                let off = self.page * PAGE;
                self.cache.copy_from_slice(&self.image[off..off + PAGE]);
                // Some file-assembled dumps omit ECC on programmed sectors.
                if self.col >= 2048 && self.id[0] == 0xec {
                    for sector in 0..4 {
                        let spare = 2048 + sector * 16;
                        if self.cache[spare + 1] != 0
                            || self.cache[spare + 8..spare + 11] != [255; 3]
                            || self.cache[spare + 13..spare + 16] != [255; 3]
                        {
                            continue;
                        }
                        let mut regs = [0; 0x10a];
                        regs[0x102] = 1;
                        let count = self.ecc_count;
                        self.reset_ecc(&mut regs);
                        for i in sector * 512..(sector + 1) * 512 {
                            self.ecc(&mut regs, self.cache[i]);
                        }
                        self.ecc_count = count;
                        regs[0x104..0x107].rotate_left(1);
                        regs[0x107..0x10a].rotate_left(1);
                        self.cache[spare + 8..spare + 11].copy_from_slice(&regs[0x107..0x10a]);
                        self.cache[spare + 13..spare + 16].copy_from_slice(&regs[0x104..0x107]);
                    }
                }
            }
            0x10 | 0x15 => {
                let off = self.page * PAGE;
                for (cell, value) in self.image[off..off + PAGE].iter_mut().zip(&self.cache) {
                    *cell &= value
                }
                self.dirty.insert(self.page / 64);
            }
            0xd0 => {
                let block = self.page / 64;
                self.image[block * BLOCK..(block + 1) * BLOCK].fill(255);
                self.dirty.insert(block);
            }
            _ => {}
        }
        self.cmd = v;
    }
    pub fn write(&mut self, pins: u8, v: u8) {
        if pins & 16 != 0 {
            self.command(v)
        } else if pins & 32 != 0 {
            if self.n >= 5 {
                return;
            }
            self.addr[self.n] = v;
            self.n += 1;
            let [a, b, c, d, e] = self.addr;
            let first = u16::from_le_bytes([a, b]) as usize;
            if self.cmd == 0x60 {
                self.page = first | (((c & 1) as usize) << 16)
            } else {
                self.col = first;
                if self.n >= 3 {
                    self.page = u16::from_le_bytes([c, d]) as usize | (((e & 1) as usize) << 16)
                }
            }
        } else if matches!(self.cmd, 0x80 | 0x85) && self.col < PAGE {
            self.cache[self.col] = v;
            self.col += 1;
        }
    }
    pub fn read(&mut self) -> u8 {
        if self.cmd == 0x70 {
            return 0xc0;
        }
        let data = if self.cmd == 0x90 {
            &self.id[..]
        } else {
            &self.cache[..]
        };
        let v = data.get(self.col).copied().unwrap_or(255);
        self.col = self.col.saturating_add(1);
        v
    }
    pub fn reset_ecc(&mut self, regs: &mut [u8]) {
        self.ecc_count = 0;
        regs[0x101] = 0;
        regs[0x104..0x10a].fill(255)
    }
    pub fn ecc(&mut self, regs: &mut [u8], v: u8) {
        let i = self.ecc_count;
        if regs[0x102] & 1 == 0 || i >= 512 {
            return;
        }
        let base = 0x104 + 3 * (i / 256);
        for (bit, mask) in [0x55, 0xaa, 0x33, 0xcc, 0x0f, 0xf0].into_iter().enumerate() {
            regs[base] ^= ((v & mask).count_ones() as u8 & 1) << (bit + 2);
        }
        if v.count_ones() & 1 != 0 {
            for bit in 0..8 {
                regs[base + 1 + bit / 4] ^= 1 << (2 * (bit % 4) + ((i >> bit) & 1))
            }
        }
        self.ecc_count += 1;
        if self.ecc_count == 512 {
            regs[0x101] = 1
        }
    }
}

use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
};
impl Nand {
    pub fn restore(&mut self, path: &Path) -> io::Result<()> {
        let mut file = match File::open(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            result => result?,
        };
        let len = file.metadata()?.len();
        let record = (BLOCK + 2) as u64;
        if len % record != 0 || len > 2048 * record {
            return Err(io::ErrorKind::InvalidData.into());
        }
        for _ in 0..len / record {
            let mut bytes = [0; 2];
            file.read_exact(&mut bytes)?;
            let block = u16::from_le_bytes(bytes) as usize;
            if block >= 2048 || !self.dirty.insert(block) {
                return Err(io::ErrorKind::InvalidData.into());
            }
            file.read_exact(&mut self.image[block * BLOCK..(block + 1) * BLOCK])?;
        }
        Ok(())
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if self.dirty.is_empty() {
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?
        }
        let temp = path.with_extension("nand.new");
        let mut file = File::create(&temp)?;
        for &block in &self.dirty {
            file.write_all(&(block as u16).to_le_bytes())?;
            file.write_all(&self.image[block * BLOCK..(block + 1) * BLOCK])?;
        }
        file.sync_all()?;
        drop(file);
        fs::rename(temp, path)
    }
}
