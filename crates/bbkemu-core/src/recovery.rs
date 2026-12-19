//! Build FAT16 volumes in memory from a recovery tree.
//! Guest writes never reach the host directory.
use std::{
    fs,
    io::{self, Read},
    path::Path,
};

#[derive(Clone, Copy)]
struct Layout {
    part: usize,
    sectors: usize,
    fat: usize,
    root_sectors: usize,
    large_page: bool,
}
impl Layout {
    fn root(self) -> usize {
        self.part + 1 + 2 * self.fat
    }
    fn data(self) -> usize {
        self.root() + self.root_sectors
    }
}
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
        if self.layout.large_page {
            return self.write_nand(pos, bytes);
        }
        if pos + bytes.len() > self.image.len() {
            self.image.resize(pos + bytes.len(), 0);
        }
        self.image[pos..pos + bytes.len()].copy_from_slice(bytes)
    }
    // The 9688 translation layer reads a generation and logical block
    // number at spare offsets 58 and 60. Leave unused pages erased.
    const STRIDE: usize = 2112;
    fn write_nand(&mut self, mut pos: usize, mut bytes: &[u8]) {
        const STRIDE: usize = Volume::STRIDE;
        const BLOCK: usize = 113;
        while !bytes.is_empty() {
            let page = pos / 2048;
            let off = pos % 2048;
            let n = bytes.len().min(2048 - off);
            let start = (page + BLOCK * 64) * STRIDE;
            let data = &mut self.image[start..start + STRIDE];
            if data[2049] == 255 {
                data[..2048].fill(0);
                data[2049..2052].copy_from_slice(&[0, 63, 0]);
                data[2106..2108].copy_from_slice(&1u16.to_le_bytes());
                data[2108..2110].copy_from_slice(&((page / 64) as u16).to_le_bytes());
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
            large_page: false,
        },
    )
}

pub fn build_9688(path: &Path) -> io::Result<Vec<u8>> {
    build_fat(
        path,
        Layout {
            part: 32,
            sectors: 0xf7ae0,
            fat: 124,
            root_sectors: 32,
            large_page: true,
        },
    )
}

fn build_fat(path: &Path, layout: Layout) -> io::Result<Vec<u8>> {
    let Layout {
        part,
        sectors,
        fat: fat_len,
        root_sectors,
        large_page,
    } = layout;
    let mut v = Volume {
        layout,
        image: if large_page {
            vec![255; 4096 * 64 * Volume::STRIDE]
        } else {
            Vec::new()
        },
        fat: vec![0; 512 * fat_len],
        next: 2,
    };
    // OS2 checks the MBR prefix before accepting an existing disk.
    let mut mbr = [0; 512];
    if large_page {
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
    boot[43..62].copy_from_slice(if large_page {
        b"BBK9688    FAT16   "
    } else {
        b"BBK9188    FAT16   "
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
