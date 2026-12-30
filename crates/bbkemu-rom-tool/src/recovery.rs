//! Build FAT16 volumes in memory from a recovery tree.
//! Guest writes never reach the host directory.
use std::{
    fs,
    io::{self, Read},
    path::Path,
};

#[derive(Clone, Copy)]
enum Storage {
    Flat,
    Epson(&'static [u8; 19]),
    Jz4740,
}

#[derive(Clone, Copy)]
struct Layout {
    part: usize,
    sectors: usize,
    fat: usize,
    root_sectors: usize,
    storage: Storage,
}
impl Layout {
    fn root(self) -> usize {
        self.part + 1 + 2 * self.fat
    }
    fn data(self) -> usize {
        self.root() + self.root_sectors
    }
}
pub const SIZE_6988: usize = 2048 * 64 * Volume::STRIDE;
pub const SIZE_9688: usize = 4096 * 64 * Volume::STRIDE;
const CLUSTER: usize = 16384;
struct Volume {
    layout: Layout,
    image: Vec<u8>,
    fat: Vec<u8>,
    next: usize,
}
fn entry(name: &[u8; 11], cluster: usize, len: usize, dir: bool) -> [u8; 32] {
    let mut data = [0; 32];
    data[..11].copy_from_slice(name);
    data[11] = if dir { 16 } else { 32 };
    data[26..28].copy_from_slice(&(cluster as u16).to_le_bytes());
    data[28..].copy_from_slice(&(len as u32).to_le_bytes());
    data
}

// Store non-8.3 names as UTF-16 VFAT slots with a unique short alias.
fn name_entries(name: &str, number: usize, entries: &mut Vec<u8>) -> io::Result<[u8; 11]> {
    let (base, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let short = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    };
    if short(base) && short(ext) && !base.is_empty() && base.len() <= 8 && ext.len() <= 3 {
        return Ok(format!("{base:<8}{ext:<3}")
            .to_ascii_uppercase()
            .as_bytes()
            .try_into()
            .unwrap());
    }
    let mut alias = [b' '; 11];
    alias[..8].copy_from_slice(format!("BB~{number:05}").as_bytes());
    for (slot, ch) in alias[8..]
        .iter_mut()
        .zip(ext.bytes().filter(u8::is_ascii_alphanumeric))
    {
        *slot = ch.to_ascii_uppercase()
    }
    let check = alias
        .iter()
        .fold(0u8, |n, b| n.rotate_right(1).wrapping_add(*b));
    let mut units: Vec<_> = name.encode_utf16().collect();
    if units.len() > 255 {
        return Err(io::Error::other("FAT filename too long"));
    }
    if !units.len().is_multiple_of(13) {
        units.push(0)
    }
    units.resize(units.len().next_multiple_of(13), 0xffff);
    for (i, part) in units.as_chunks::<13>().0.iter().enumerate().rev() {
        let mut e = [0; 32];
        e[0] = (i + 1) as u8 | if i * 13 + 13 == units.len() { 64 } else { 0 };
        e[11] = 15;
        e[13] = check;
        for (off, ch) in [1, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30]
            .into_iter()
            .zip(part)
        {
            e[off..off + 2].copy_from_slice(&ch.to_le_bytes())
        }
        entries.extend(e);
    }
    Ok(alias)
}
impl Volume {
    fn write(&mut self, pos: usize, bytes: &[u8]) {
        if !matches!(self.layout.storage, Storage::Flat) {
            return self.write_nand(pos, bytes);
        }
        if pos + bytes.len() > self.image.len() {
            self.image.resize(pos + bytes.len(), 0);
        }
        self.image[pos..pos + bytes.len()].copy_from_slice(bytes)
    }
    const STRIDE: usize = 2112;
    fn write_nand(&mut self, mut pos: usize, mut bytes: &[u8]) {
        const STRIDE: usize = Volume::STRIDE;
        let first_block = match self.layout.storage {
            Storage::Epson(_) => EPSON_BOOT_BLOCKS,
            Storage::Jz4740 => FIRST_BLOCK_9688,
            Storage::Flat => unreachable!(),
        };
        while !bytes.is_empty() {
            let page = pos / 2048;
            let off = pos % 2048;
            let n = bytes.len().min(2048 - off);
            let start = (page + first_block * 64) * STRIDE;
            let data = &mut self.image[start..start + STRIDE];
            if matches!(self.layout.storage, Storage::Epson(_)) {
                // Each 512-byte sector has two copies of the block tag
                // with an even parity bit in the least significant position.
                let block = (page / 64) as u16;
                let tag = ((block << 1) | (block.count_ones() as u16 & 1)).to_le_bytes();
                for spare in data[2048..].as_chunks_mut::<16>().0 {
                    spare[1] = 0;
                    spare[6..8].copy_from_slice(&tag);
                    spare[11..13].copy_from_slice(&tag);
                }
            } else if data[2049] == 255 {
                init_page_9688(data, page / 64);
            }
            data[off..off + n].copy_from_slice(&bytes[..n]);
            pos += n;
            bytes = &bytes[n..];
        }
    }
    fn allocate(&mut self, count: usize) -> io::Result<usize> {
        let start = self.next;
        if count > 2 + (self.layout.part + self.layout.sectors - self.layout.data()) / 32 - start {
            return Err(io::Error::other("recovery tree exceeds NAND capacity"));
        }
        self.next += count;
        for i in start..self.next {
            let next = if i + 1 == self.next {
                0xffff
            } else {
                (i + 1) as u16
            };
            self.fat[i * 2..i * 2 + 2].copy_from_slice(&next.to_le_bytes());
        }
        Ok(start)
    }
    fn directory(&mut self, path: &Path, cluster: usize, parent: usize) -> io::Result<()> {
        let mut entries = Vec::new();
        if cluster != 0 {
            entries.extend(entry(b".          ", cluster, 0, true));
            entries.extend(entry(b"..         ", parent, 0, true));
        }
        let mut items = fs::read_dir(path)?.collect::<io::Result<Vec<_>>>()?;
        // Exclude unrelated files before assigning aliases and hashing the volume.
        if cluster == 0 && matches!(self.layout.storage, Storage::Epson(_)) {
            items.retain(|item| item.file_name() == "系统");
        }
        items.sort_by_key(|i| i.file_name());
        for (number, item) in items.into_iter().enumerate() {
            let ty = item.file_type()?;
            if !ty.is_file() && !ty.is_dir() {
                continue;
            }
            let name = item
                .file_name()
                .into_string()
                .map_err(|_| io::Error::other("invalid recovery filename"))?;
            let alias = name_entries(&name, number, &mut entries)?;
            let (first, len) = if ty.is_dir() {
                let child = self.allocate(1)?;
                self.directory(&item.path(), child, cluster)?;
                (child, 0)
            } else {
                let mut file = fs::File::open(item.path())?;
                let size = usize::try_from(file.metadata()?.len()).map_err(io::Error::other)?;
                let first = if size == 0 {
                    0
                } else {
                    self.allocate(size.div_ceil(CLUSTER))?
                };
                let mut buffer = vec![0; CLUSTER];
                for offset in (0..size).step_by(CLUSTER) {
                    let n = CLUSTER.min(size - offset);
                    file.read_exact(&mut buffer[..n])?;
                    self.write(
                        self.layout.data() * 512 + (first - 2) * CLUSTER + offset,
                        &buffer[..n],
                    );
                }
                (first, size)
            };
            entries.extend(entry(&alias, first, len, ty.is_dir()));
            if entries.len()
                > if cluster == 0 {
                    self.layout.root_sectors * 512
                } else {
                    CLUSTER
                }
            {
                return Err(io::Error::other(format!(
                    "Too many entries in {}",
                    path.display()
                )));
            }
        }
        entries.resize(
            if cluster == 0 {
                self.layout.root_sectors * 512
            } else {
                CLUSTER
            },
            0,
        );
        self.write(
            if cluster == 0 {
                self.layout.root() * 512
            } else {
                self.layout.data() * 512 + (cluster - 2) * CLUSTER
            },
            &entries,
        );
        Ok(())
    }
}

pub fn build(path: &Path) -> io::Result<Vec<u8>> {
    build_fat(
        path,
        Layout {
            part: 31,
            sectors: 0x3cfe0,
            fat: 32,
            root_sectors: 28,
            storage: Storage::Flat,
        },
    )
}

const EPSON_BOOT_BLOCKS: usize = 40;
pub fn build_6988(path: &Path) -> io::Result<Vec<u8>> {
    build_epson(path, b"BBK6988    FAT16   ")
}

pub fn build_9288t(path: &Path, nand: &Path) -> io::Result<Vec<u8>> {
    let mut source = fs::File::open(nand)?;
    if source.metadata()?.len() != SIZE_6988 as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected a 276824064-byte programmer NAND",
        ));
    }
    let mut image = build_epson(path, b"BBK9288T   FAT16   ")?;
    // Keep the programmer boot chain and kernel. Rebuild only the user volume.
    let (boot, volume) = image.split_at_mut(EPSON_BOOT_BLOCKS * 64 * Volume::STRIDE);
    source.read_exact(boot)?;
    for page in volume.as_chunks_mut::<{ Volume::STRIDE }>().0 {
        if page[2049] == 0 {
            bbkemu_core::s1c33::fill_page_ecc(page);
        }
    }
    Ok(image)
}

fn build_epson(path: &Path, label: &'static [u8; 19]) -> io::Result<Vec<u8>> {
    build_fat(
        path,
        Layout {
            part: 32,
            sectors: 1968 * 256 - 32,
            fat: 64,
            root_sectors: 32,
            storage: Storage::Epson(label),
        },
    )
}

const FIRST_BLOCK_9688: usize = 113;
const LAYOUT_9688: Layout = Layout {
    part: 32,
    sectors: 0xf7ae0,
    fat: 124,
    root_sectors: 32,
    storage: Storage::Jz4740,
};

pub fn build_9688(path: &Path) -> io::Result<Vec<u8>> {
    build_fat(path, LAYOUT_9688)
}

fn init_page_9688(page: &mut [u8], block: usize) {
    // Generation and logical block number live at spare offsets 58 and 60.
    page[..2048].fill(0);
    page[2049..2052].copy_from_slice(&[0, 63, 0]);
    page[2106..2108].copy_from_slice(&1u16.to_le_bytes());
    page[2108..2110].copy_from_slice(&(block as u16).to_le_bytes());
}

// The firmware indexes entire erase blocks. A hole in the page tags can
// make later files in the same block read as zeros, including SysTp.cfg.
pub(crate) fn prepare_9688(image: &mut [u8]) {
    let (blocks, _) = image.as_chunks_mut::<{ 64 * Volume::STRIDE }>();
    for (number, block) in blocks.iter_mut().skip(FIRST_BLOCK_9688).enumerate() {
        let (pages, _) = block.as_chunks_mut::<{ Volume::STRIDE }>();
        if !pages.iter().any(|page| page[2049] == 0) {
            continue;
        }
        for page in pages {
            if page[2049] == 255 && page.iter().all(|&b| b == 255) {
                init_page_9688(page, number);
            }
        }
    }
    calibrate_9688(image);
}

// Invert the panel ADC at the firmware's calibration crosses. SysTp.cfg
// stores two affine rows and a common divisor as seven little-endian i64s.
fn calibration_9688() -> [u8; 71] {
    use bbkemu_core::bbk9588::sadc::sample_9688;

    let (left, top) = sample_9688(10, 10);
    let (right, bottom) = sample_9688(230, 310);
    let dx = i64::from(right) - i64::from(left);
    let dy = i64::from(bottom) - i64::from(top);
    let divisor = dx * dy;
    let a = 220 * dy;
    let c = 10 * divisor - a * i64::from(left);
    let e = 300 * dx;
    let f = 10 * divisor - e * i64::from(top);
    let mut record = [0; 71];
    record[..10].copy_from_slice(b"eebbk 4740");
    for (slot, value) in record[10..66]
        .as_chunks_mut::<8>()
        .0
        .iter_mut()
        .zip([a, 0, c, 0, e, f, divisor])
    {
        slot.copy_from_slice(&value.to_le_bytes());
    }
    let checksum: u32 = record[10..66].iter().map(|&b| u32::from(b)).sum();
    record[66..70].copy_from_slice(format!("{checksum:04}").as_bytes());
    record
}

// The V2.32 recovery tree ships a 9388 calibration. Locate its FAT entry
// in the in-memory volume so previously exported NAND files work too.
fn calibrate_9688(image: &mut [u8]) {
    let data = LAYOUT_9688.data() * 512;
    let raw_offset =
        |pos: usize| (FIRST_BLOCK_9688 * 64 + pos / 2048) * Volume::STRIDE + pos % 2048;
    for pos in (data..(LAYOUT_9688.part + LAYOUT_9688.sectors) * 512).step_by(CLUSTER) {
        let start = raw_offset(pos);
        let Some(dot) = image.get(start..start + 12) else {
            break;
        };
        if &dot[..11] != b".          " || dot[11] != 0x10 {
            continue;
        }
        for off in (pos + 64..pos + CLUSTER).step_by(32) {
            let p = raw_offset(off);
            let Some(entry) = image.get(p..p + 32) else {
                return;
            };
            if entry[0] == 0 {
                break;
            }
            if &entry[..11] != b"SYSTP   CFG"
                || entry[11] != 0x20
                || entry[28..] != 71u32.to_le_bytes()
            {
                continue;
            }
            let cluster = u16::from_le_bytes([entry[26], entry[27]]) as usize;
            if cluster < 2 {
                continue;
            }
            let p = raw_offset(data + (cluster - 2) * CLUSTER);
            if let Some(record) = image
                .get_mut(p..p + 71)
                .filter(|record| record.starts_with(b"eebbk 9388"))
            {
                record.copy_from_slice(&calibration_9688());
                return;
            }
        }
    }
}

fn build_fat(path: &Path, layout: Layout) -> io::Result<Vec<u8>> {
    let Layout {
        part,
        sectors,
        fat: fat_len,
        root_sectors,
        storage,
    } = layout;
    let mut v = Volume {
        layout,
        image: match storage {
            Storage::Flat => Vec::new(),
            Storage::Jz4740 => vec![255; SIZE_9688],
            Storage::Epson(_) => vec![255; SIZE_6988],
        },
        fat: vec![0; 512 * fat_len],
        next: 2,
    };
    // OS2 checks the MBR prefix before accepting an existing disk.
    let mut mbr = [0; 512];
    if !matches!(storage, Storage::Flat) {
        mbr[446..454].copy_from_slice(&[0, 1, 1, 0, 6, 254, 255, 255]);
    } else {
        mbr[0] = 0xfb;
        mbr[446..454].copy_from_slice(&[128, 1, 1, 0, 6, 4, 12, 15]);
    }
    mbr[454..458].copy_from_slice(&(part as u32).to_le_bytes());
    mbr[458..462].copy_from_slice(&(sectors as u32).to_le_bytes());
    mbr[510..].copy_from_slice(&[85, 170]);
    v.write(0, &mbr);
    let mut boot = [0; 512];
    boot[..11].copy_from_slice(b"\xeb\x3c\x90MSWIN4.1");
    boot[11..28].copy_from_slice(&[
        0,
        2,
        32,
        1,
        0,
        2,
        192,
        1,
        0,
        0,
        248,
        fat_len as u8,
        0,
        63,
        0,
        255,
        0,
    ]);
    boot[17..19].copy_from_slice(&((root_sectors * 16) as u16).to_le_bytes());
    boot[28..36].copy_from_slice(&mbr[454..462]);
    boot[36..43].copy_from_slice(&[128, 0, 41, 64, 71, 136, 150]);
    boot[43..62].copy_from_slice(match storage {
        Storage::Flat => b"BBK9188    FAT16   ",
        Storage::Jz4740 => b"BBK9688    FAT16   ",
        Storage::Epson(label) => label,
    });
    boot[510..].copy_from_slice(&[85, 170]);
    v.write(part * 512, &boot);
    v.fat[..4].copy_from_slice(&[248, 255, 255, 255]);
    v.directory(path, 0, 0)?;
    let fat = std::mem::take(&mut v.fat);
    for sector in [part + 1, part + 1 + fat_len] {
        v.write(sector * 512, &fat)
    }
    Ok(v.image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_9688_fills_sparse_blocks_and_replaces_only_legacy_calibration() {
        let block = 64 * Volume::STRIDE;
        let mut v = Volume {
            layout: LAYOUT_9688,
            image: vec![255; (FIRST_BLOCK_9688 + 3) * block],
            fat: Vec::new(),
            next: 2,
        };
        let dir = LAYOUT_9688.data() * 512;
        v.write(dir, &entry(b".          ", 2, 0, true));
        v.write(dir + 32, &entry(b"..         ", 0, 0, true));
        v.write(dir + 64, &entry(b"SYSTP   CFG", 8, 71, false));
        v.write(dir + 6 * CLUSTER, b"eebbk 9388");
        let start = (FIRST_BLOCK_9688 + 1) * block;
        let file = start + 62 * Volume::STRIDE + 512;
        prepare_9688(&mut v.image);
        for page in v.image[start..start + block]
            .as_chunks::<{ Volume::STRIDE }>()
            .0
        {
            assert_eq!(&page[2106..2110], &[1, 0, 1, 0]);
        }
        assert!(v.image[start + block..].iter().all(|&b| b == 255));
        assert_eq!(&v.image[file..file + 71], &calibration_9688());
        v.image[file + 10] = 42;
        prepare_9688(&mut v.image);
        assert_eq!(v.image[file + 10], 42);
    }

    #[test]
    fn model_9688_calibration_maps_adc_samples_back_to_lcd_pixels() {
        let data = calibration_9688();
        assert_eq!(&data[..10], b"eebbk 4740");
        assert_eq!(&data[66..], b"5703\0");
        let [a, b, c, d, e, f, divisor] = std::array::from_fn(|i| {
            let start = 10 + 8 * i;
            i64::from_le_bytes(data[start..start + 8].try_into().unwrap())
        });
        for (x, y) in [(10, 10), (230, 10), (230, 310), (10, 310), (120, 160)] {
            let (u, v) = bbkemu_core::bbk9588::sadc::sample_9688(x, y);
            let (u, v) = (i64::from(u), i64::from(v));
            assert_eq!((a * u + b * v + c) / divisor, x as i64);
            assert_eq!((d * u + e * v + f) / divisor, y as i64);
        }
    }

    #[test]
    fn epson_writes_data_and_redundant_tags_across_a_block_boundary() {
        let stride = Volume::STRIDE;
        let mut v = Volume {
            layout: Layout {
                part: 32,
                sectors: 480,
                fat: 1,
                root_sectors: 32,
                storage: Storage::Epson(b"BBK6988    FAT16   "),
            },
            image: vec![255; 42 * 64 * stride],
            fat: Vec::new(),
            next: 2,
        };
        v.write(64 * 2048 - 1, &[42, 43]);
        let boundary = 41 * 64 * stride;
        assert_eq!(v.image[boundary - 65], 42);
        assert_eq!(v.image[boundary], 43);
        for (page, tag) in [(boundary - stride, 0), (boundary, 3)] {
            for spare in v.image[page + 2048..page + stride].as_chunks::<16>().0 {
                assert_eq!(spare[1], 0);
                assert_eq!(&spare[6..8], &[tag, 0]);
                assert_eq!(&spare[11..13], &[tag, 0]);
            }
        }
    }
}
