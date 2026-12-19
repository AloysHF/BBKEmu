//! Build the 9188's FAT16 volume in memory from a recovery tree.
//! Guest writes never reach the host directory.
use std::{
    fs,
    io::{self, Read},
    path::Path,
};

const PART: usize = 31;
const SECTORS: usize = 0x3cfe0;
const FAT: usize = 32;
const ROOT: usize = PART + 1 + 2 * FAT;
const DATA: usize = ROOT + 28;
const CLUSTER: usize = 16384;
struct Volume {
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
        if pos + bytes.len() > self.image.len() {
            self.image.resize(pos + bytes.len(), 0);
        }
        self.image[pos..pos + bytes.len()].copy_from_slice(bytes)
    }
    fn allocate(&mut self, count: usize) -> io::Result<usize> {
        let start = self.next;
        if count > 2 + (PART + SECTORS - DATA) / 32 - start {
            return Err(io::Error::other("9188 recovery tree exceeds NAND capacity"));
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
                    self.write(DATA * 512 + (first - 2) * CLUSTER + offset, &buffer[..n]);
                }
                (first, size)
            };
            entries.extend(entry(&alias, first, len, ty.is_dir()));
            if entries.len()
                > if cluster == 0 {
                    (DATA - ROOT) * 512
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
                (DATA - ROOT) * 512
            } else {
                CLUSTER
            },
            0,
        );
        self.write(
            if cluster == 0 {
                ROOT * 512
            } else {
                DATA * 512 + (cluster - 2) * CLUSTER
            },
            &entries,
        );
        Ok(())
    }
}

pub fn build(path: &Path) -> io::Result<Vec<u8>> {
    let mut v = Volume {
        image: Vec::new(),
        fat: vec![0; 512 * FAT],
        next: 2,
    };
    // OS2 checks the MBR prefix before accepting an existing disk.
    let mut mbr = [0; 512];
    mbr[0] = 0xfb;
    mbr[446..454].copy_from_slice(&[128, 1, 1, 0, 6, 4, 12, 15]);
    mbr[454..458].copy_from_slice(&(PART as u32).to_le_bytes());
    mbr[458..462].copy_from_slice(&(SECTORS as u32).to_le_bytes());
    mbr[510..].copy_from_slice(&[85, 170]);
    v.write(0, &mbr);
    let mut boot = [0; 512];
    boot[..11].copy_from_slice(b"\xeb\x3c\x90MSWIN4.1");
    boot[11..28].copy_from_slice(&[
        0, 2, 32, 1, 0, 2, 192, 1, 0, 0, 248, FAT as u8, 0, 63, 0, 255, 0,
    ]);
    boot[28..36].copy_from_slice(&mbr[454..462]);
    boot[36..43].copy_from_slice(&[128, 0, 41, 64, 71, 136, 150]);
    boot[43..62].copy_from_slice(b"BBK9188    FAT16   ");
    boot[510..].copy_from_slice(&[85, 170]);
    v.write(PART * 512, &boot);
    v.fat[..4].copy_from_slice(&[248, 255, 255, 255]);
    v.directory(path, 0, 0)?;
    let fat = std::mem::take(&mut v.fat);
    for sector in [PART + 1, PART + 1 + FAT] {
        v.write(sector * 512, &fat)
    }
    Ok(v.image)
}
