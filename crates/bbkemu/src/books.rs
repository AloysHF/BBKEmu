//! Offline FAT16 access to the same copy-on-write book volume as the emulator.
use anyhow::{ensure, Context, Result};
use bbkemu_core::{bbk9588::hle::VirtualDisk, firmware, BbkModel};
use fatfs::{FatType, FileSystem, FsOptions};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

const SECTOR: usize = 512;

// Stage changes until FAT allocation, directory creation and readback all succeed.
struct Volume<'a> {
    disk: &'a mut VirtualDisk,
    first: u64,
    len: u64,
    pos: u64,
    cached: Option<(u64, [u8; SECTOR])>,
    pending: BTreeMap<u64, [u8; SECTOR]>,
}

impl<'a> Volume<'a> {
    fn mount(disk: &'a mut VirtualDisk) -> Result<Self> {
        let mut mbr = [0; SECTOR];
        disk.try_read_sectors(0, &mut mbr)?;
        let mut first = 0;
        let mut sectors = disk.total_sectors(0);
        if &mbr[54..62] != b"FAT16   " {
            ensure!(mbr[510..] == [0x55, 0xaa], "Missing partition table");
            let part = mbr[446..510]
                .as_chunks::<16>()
                .0
                .iter()
                .find(|p| matches!(p[4], 4 | 6 | 14))
                .context("No FAT16 partition")?;
            first = u32::from_le_bytes(part[8..12].try_into()?) as u64;
            let count = u32::from_le_bytes(part[12..16].try_into()?) as u64;
            ensure!(
                first > 0 && count > 0 && first + count <= sectors,
                "Partition outside disk image"
            );
            sectors = count;
        }
        Ok(Self {
            disk,
            first,
            len: sectors * 512,
            pos: 0,
            cached: None,
            pending: BTreeMap::new(),
        })
    }

    fn sector(&mut self, lba: u64) -> io::Result<[u8; SECTOR]> {
        if let Some(data) = self.pending.get(&lba) {
            return Ok(*data);
        }
        if let Some((key, data)) = &self.cached {
            if *key == lba {
                return Ok(*data);
            }
        }
        let mut data = [0; SECTOR];
        self.disk.try_read_sectors(lba, &mut data)?;
        self.cached = Some((lba, data));
        Ok(data)
    }

    fn commit(self) -> io::Result<()> {
        // Publish data clusters before directory entries and allocation tables.
        let mut sectors = self.pending.into_iter().rev().peekable();
        let mut batch = Vec::with_capacity(128);
        let mut data = Vec::with_capacity(128 * SECTOR);
        while let Some((mut first, bytes)) = sectors.next() {
            batch.push(bytes);
            while batch.len() < 128 && sectors.peek().is_some_and(|(lba, _)| *lba + 1 == first) {
                let (lba, bytes) = sectors.next().unwrap();
                batch.push(bytes);
                first = lba;
            }
            for bytes in batch.drain(..).rev() {
                data.extend_from_slice(&bytes);
            }
            self.disk.write_sectors(first, &data)?;
            data.clear();
        }
        Ok(())
    }
}
impl Seek for Volume<'_> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let pos = match from {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(n) => self.len.checked_add_signed(n),
            SeekFrom::Current(n) => self.pos.checked_add_signed(n),
        };
        self.pos = pos
            .filter(|&n| n <= self.len)
            .ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.pos)
    }
}
impl Read for Volume<'_> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos == self.len || out.is_empty() {
            return Ok(0);
        }
        let sector = self.sector(self.first + self.pos / 512)?;
        let offset = (self.pos % 512) as usize;
        let n = out.len().min(SECTOR - offset);
        out[..n].copy_from_slice(&sector[offset..offset + n]);
        self.pos += n as u64;
        Ok(n)
    }
}
impl Write for Volume<'_> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if self.pos == self.len || data.is_empty() {
            return Ok(0);
        }
        let lba = self.first + self.pos / 512;
        let offset = (self.pos % 512) as usize;
        let n = data.len().min(SECTOR - offset);
        let mut sector = if n == SECTOR {
            [0; SECTOR]
        } else {
            self.sector(lba)?
        };
        sector[offset..offset + n].copy_from_slice(&data[..n]);
        self.pending.insert(lba, sector);
        self.pos += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

type Book<'a> = (&'a str, &'a mut dyn Read, u64);

fn update(disk: &mut VirtualDisk, book: Option<Book<'_>>) -> Result<Vec<String>> {
    let mut volume = Volume::mount(disk)?;
    let fs = FileSystem::new(&mut volume, FsOptions::new())?;
    ensure!(
        fs.fat_type() == FatType::Fat16,
        "Expected a FAT16 book volume"
    );
    let mut names = Vec::new();
    for entry in fs.root_dir().iter() {
        let entry = entry?;
        if entry.is_file() {
            names.push(entry.file_name());
        }
    }
    let importing = book.is_some();
    if let Some((name, source, len)) = book {
        ensure!(len > 0 && len <= u32::MAX as u64, "Invalid book length");
        ensure!(
            !name.contains(['/', '\\']) && !name.ends_with([' ', '.']),
            "Expected a single file name"
        );
        let root = fs.root_dir();
        match root.open_file(name) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
            Ok(_) => anyhow::bail!("File already exists on drive A ({name})"),
        }
        let stats = fs.stats()?;
        ensure!(
            len <= u64::from(stats.free_clusters()) * u64::from(stats.cluster_size()),
            "Not enough space on drive A"
        );
        {
            let mut dest = root.create_file(name)?;
            let count = io::copy(&mut source.take(len + 1), &mut dest)?;
            ensure!(count == len, "Book size changed during import");
            dest.flush()?;
        }
        ensure!(
            root.open_file(name)?.seek(SeekFrom::End(0))? == len,
            "Incorrect file length after import"
        );
        names.push(name.to_owned());
    }
    fs.unmount()?;
    if importing {
        volume.commit()?;
    }
    Ok(names)
}

pub fn run(
    system: &Path,
    save: Option<&Path>,
    model: &BbkModel,
    path: Option<&Path>,
) -> Result<()> {
    ensure!(
        model.is_pointread(),
        "Book management requires T800 or T900"
    );
    let dir = firmware::firmware_dir(system, model).context("Missing firmware directory")?;
    let image = firmware::exact_child(&dir, "disk_a.img").context("Missing disk_a.img")?;
    let mut disk = VirtualDisk::from_file(&image);
    if let Some(base) = save {
        let overlay = base
            .join(firmware::CORE_DIR)
            .join(model.id)
            .join("disk_a.img.overlay");
        if path.is_some() || overlay.exists() {
            disk = disk.with_overlay(&overlay)?;
        }
    }
    if let Some(path) = path {
        ensure!(save.is_some(), "Import requires --nand-save");
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .context("Invalid book name")?;
        let mut file = File::open(path)?;
        let len = file.metadata()?.len();
        update(&mut disk, Some((name, &mut file, len)))?;
        log::info!(
            "Imported {name} ({len} bytes) into the {} save overlay",
            model.id
        );
    } else {
        for name in update(&mut disk, None)? {
            log::info!("{name}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn disk() -> VirtualDisk {
        let mut bytes = vec![0; 8 * 1024 * 1024];
        fatfs::format_volume(
            Cursor::new(&mut bytes),
            fatfs::FormatVolumeOptions::new()
                .fat_type(FatType::Fat16)
                .bytes_per_cluster(1024),
        )
        .unwrap();
        VirtualDisk::from_bytes(bytes)
    }

    #[test]
    fn import_keeps_long_names_and_rejects_replacement() -> Result<()> {
        let mut disk = disk();
        let data: Vec<u8> = (0..133129).map(|i| (i / 512 + i % 251) as u8).collect();
        let name = "英语 三年级.bin";
        update(
            &mut disk,
            Some((name, &mut data.as_slice(), data.len() as u64)),
        )?;
        assert!(update(&mut disk, Some(("英语 三年级.BIN", &mut &[1][..], 1))).is_err());
        assert_eq!(update(&mut disk, None)?, [name]);
        let mut volume = Volume::mount(&mut disk)?;
        let fs = FileSystem::new(&mut volume, FsOptions::new())?;
        let mut bytes = vec![];
        fs.root_dir().open_file(name)?.read_to_end(&mut bytes)?;
        assert_eq!(bytes, data);
        Ok(())
    }

    #[test]
    fn failed_import_does_not_publish_allocations() -> Result<()> {
        let mut disk = disk();
        for (name, len) in [
            ("invalid/path", 1),
            ("huge.bin", 99999999),
            ("short.bin", 3000),
        ] {
            assert!(update(&mut disk, Some((name, &mut &[1][..], len))).is_err());
        }
        assert!(update(&mut disk, None)?.is_empty());
        assert!(Volume::mount(&mut VirtualDisk::empty()).is_err());
        Ok(())
    }
}
