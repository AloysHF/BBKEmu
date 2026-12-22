//! Read the boot file through the sector-tagged NAND translation layer.
use super::nand::{BLOCK, PAGE};

struct Volume<'a> {
    image: &'a [u8],
    blocks: Vec<Option<usize>>,
    fat: usize,
    data: usize,
    cluster: usize,
}
fn word(d: &[u8], i: usize) -> usize {
    u16::from_le_bytes([d[i], d[i + 1]]) as usize
}
impl<'a> Volume<'a> {
    fn read(&self, mut offset: usize, len: usize) -> Option<Vec<u8>> {
        let mut data = Vec::with_capacity(len);
        while data.len() < len {
            let block = self.blocks.get(offset / (64 * 2048))?.as_ref()?;
            let col = offset % 2048;
            let start = block * BLOCK + offset / 2048 % 64 * PAGE + col;
            let n = (2048 - col).min(len - data.len());
            data.extend(self.image.get(start..start + n)?);
            offset += n;
        }
        Some(data)
    }
    fn chain(&self, mut cluster: usize, len: usize) -> Option<Vec<u8>> {
        let mut data = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        while (2..0xfff8).contains(&cluster) && data.len() < len {
            if !seen.insert(cluster) {
                return None;
            }
            let relative = (cluster - 2).checked_mul(self.cluster)?;
            let start = self.data.checked_add(relative)?;
            if start > self.image.len() {
                return None;
            }
            data.extend(self.read(start, self.cluster.min(len - data.len()))?);
            cluster = word(&self.read(self.fat + 2 * cluster, 2)?, 0);
        }
        Some(data)
    }
    fn find(&self, dir: &[u8], depth: usize, budget: &mut usize) -> Option<Vec<u8>> {
        let entries = dir
            .as_chunks::<32>()
            .0
            .iter()
            .take_while(|e| e[0] != 0)
            .filter(|e| e[0] != 0xe5 && e[0] != b'.' && e[11] & 8 == 0);
        for e in entries.clone() {
            if e[11] & 16 == 0 && e[..11].eq_ignore_ascii_case(b"KERNEL  BIN") {
                let size = u32::from_le_bytes(e[28..32].try_into().ok()?) as usize;
                if size > 8 * 1024 * 1024 + 64 {
                    return None;
                }
                return self.chain(word(e, 26), size).filter(|d| d.len() == size);
            }
        }
        if depth > 0 {
            for e in entries.filter(|e| e[11] & 16 != 0) {
                *budget = budget.checked_sub(1)?;
                if let Some(subdir) = self.chain(word(e, 26), 65536) {
                    if let Some(kernel) = self.find(&subdir, depth - 1, budget) {
                        return Some(kernel);
                    }
                }
            }
        }
        None
    }
}

pub fn kernel(image: &[u8]) -> Option<Vec<u8>> {
    let mut volume = Volume {
        image,
        blocks: vec![None; 1968],
        fat: 0,
        data: 0,
        cluster: 0,
    };
    for (index, block) in image.as_chunks::<BLOCK>().0.iter().enumerate().skip(40) {
        let tags = block[..2 * PAGE]
            .as_chunks::<PAGE>()
            .0
            .iter()
            .flat_map(|p| p[2048..].as_chunks::<16>().0)
            .filter(|s| s[1] == 0 && s[6..8] == s[11..13])
            .map(|s| word(s, 6))
            .filter(|t| t.count_ones() % 2 == 0 && *t < 3936)
            .collect::<Vec<_>>();
        if let Some(tag) = tags
            .iter()
            .max_by_key(|t| tags.iter().filter(|v| v == t).count())
        {
            volume.blocks[tag / 2] = Some(index);
        }
    }
    let mbr = volume.read(0, 512)?;
    let base = u32::from_le_bytes(mbr[454..458].try_into().ok()?) as usize;
    if base > image.len() / 512 {
        return None;
    }
    let boot = volume.read(base * 512, 512)?;
    if word(&boot, 11) != 512 || word(&boot, 510) != 0xaa55 || !boot[13].is_power_of_two() {
        return None;
    }
    volume.cluster = boot[13] as usize * 512;
    volume.fat = (base + word(&boot, 14)) * 512;
    if boot[16] > 2 {
        return None;
    }
    let root = volume.fat + boot[16] as usize * word(&boot, 22) * 512;
    let size = word(&boot, 17) * 32;
    volume.data = root + size.next_multiple_of(512);
    volume.find(&volume.read(root, size)?, 8, &mut 256)
}
