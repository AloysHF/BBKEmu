//! The 9388 kernel and the C200 loader use different chip selects and
//! spare-area formats for the same large-page NAND.

use std::cell::RefCell;
use std::rc::Rc;

use super::{Nand, NAND_PAGE, NAND_PAGES_PER_BLOCK, NAND_SPARE, NAND_STRIDE};
use crate::bbk9588::bus::{Bus, Device};
use crate::bbk9588::soc::NAND_BASE;

const BLOCK_BYTES: usize = NAND_STRIDE * NAND_PAGES_PER_BLOCK;
const SECTORS_PER_BLOCK: u32 = (NAND_PAGE * NAND_PAGES_PER_BLOCK / 512) as u32;

enum Port {
    Loader,
    Data,
    Command(Option<C200Volume>),
    Address,
}

struct Window {
    nand: Rc<RefCell<Nand>>,
    port: Port,
}

impl Nand {
    pub(crate) fn map_9388(self, bus: &mut Bus) {
        let volume = C200Volume::detect(&self.image);
        let nand = Rc::new(RefCell::new(self));
        for (base, size, port) in [
            (NAND_BASE, 0x2_0000, Port::Loader),
            (0x1400_0000, 4, Port::Data),
            (0x1404_0000, 4, Port::Command(volume)),
            (0x1408_0000, 4, Port::Address),
        ] {
            bus.map_device(
                base,
                size,
                Box::new(Window {
                    nand: nand.clone(),
                    port,
                }),
            );
        }
    }
}

impl Device for Window {
    fn read(&mut self, offset: u32, size: u32) -> u32 {
        self.nand.borrow_mut().read(offset, size)
    }

    fn write(&mut self, offset: u32, size: u32, value: u32) {
        let mut nand = self.nand.borrow_mut();
        match &self.port {
            Port::Loader | Port::Data => nand.write(offset, size, value),
            Port::Address => nand.write(0x10000, size, value),
            Port::Command(volume) => {
                let command = value as u8;
                if size != 1 || !matches!(command, 0x30 | 0x35) {
                    return nand.write(0x8000, size, value);
                }
                nand.command(0x30, 0xdc);
                if let Some(volume) = volume {
                    volume.present_page(&mut nand);
                }
                // COPYBACK READ stages the whole page, including all four
                // sector tags, for the following 0x85 / address / 0x10.
                if command == 0x35 {
                    let nand = &mut *nand;
                    nand.program_buffer.clear();
                    nand.program_buffer
                        .extend_from_slice(&nand.read_buffer[..NAND_STRIDE]);
                }
            }
        }
    }
}

/// A C200 combined image stores one logical block number per erase block.
/// The 9388 FTL expects two even-parity copies in each 16-byte sector spare.
/// Adapt the read FIFO only. U-Boot still sees the original page and ECC.
struct C200Volume {
    boot_block: usize,
    boot_data: Vec<u8>,
}

fn c200_block(block: &[u8]) -> Option<u16> {
    let spare = block.get(NAND_PAGE..NAND_STRIDE)?;
    let id = u16::from_le_bytes([spare[60], spare[61]]);
    // C200 leaves a gap after its ECC. Native 9388 writes put sector
    // tags here and must not be translated a second time.
    (spare[0] == 0xff
        && spare[40..58] == [0xff; 18]
        && spare[58..60] != [0xff; 2]
        && spare[62..] == [0xff; 2]
        && id < 4096)
        .then_some(id)
}

impl C200Volume {
    fn detect(image: &[u8]) -> Option<Self> {
        let (blocks, _) = image.as_chunks::<BLOCK_BYTES>();
        let first = blocks
            .iter()
            .position(|block| c200_block(block) == Some(0))?;
        let start = first * BLOCK_BYTES;
        let mbr = &image[start..start + 512];
        // Combined FAT16 images put the partition at LBA 32.
        let boot_offset = 32 * 512 / NAND_PAGE * NAND_STRIDE;
        let bpb = &image[start + boot_offset..start + boot_offset + 512];
        if mbr[510..] != [0x55, 0xaa]
            || mbr[454..458] != 32u32.to_le_bytes()
            || bpb[510..] != [0x55, 0xaa]
            || &bpb[54..62] != b"FAT16   "
            || bpb[11..13] != 512u16.to_le_bytes()
            || bpb[14..16] != 1u16.to_le_bytes()
        {
            return None;
        }
        // The 9388 protects LBAs 0..255 from normal writes. Give the volume
        // header its own erased block so both writable FATs lie beyond it.
        // Moving every mapped block by one preserves the file cluster chains.
        let boot_block = first.checked_sub(1)?;
        if !image[boot_block * BLOCK_BYTES..start]
            .iter()
            .all(|&b| b == 0xff)
        {
            return None;
        }
        let sectors = u32::from_le_bytes(bpb[32..36].try_into().ok()?);
        let total = sectors.checked_add(SECTORS_PER_BLOCK)?;
        let mut boot_data = vec![0xff; BLOCK_BYTES];
        boot_data[..512].copy_from_slice(mbr);
        boot_data[458..462].copy_from_slice(&total.to_le_bytes());
        let header = &mut boot_data[boot_offset..boot_offset + 512];
        header.copy_from_slice(bpb);
        header[14..16].copy_from_slice(&(1 + SECTORS_PER_BLOCK as u16).to_le_bytes());
        header[32..36].copy_from_slice(&total.to_le_bytes());
        Some(Self {
            boot_block,
            boot_data,
        })
    }

    fn present_page(&self, nand: &mut Nand) {
        let page = nand.page();
        let block = page / NAND_PAGES_PER_BLOCK;
        let column = nand.column();
        if column >= NAND_STRIDE || nand.address_count != 5 {
            return;
        }
        let id = if block == self.boot_block {
            let start = (page % NAND_PAGES_PER_BLOCK) * NAND_STRIDE;
            nand.fill_read(&self.boot_data[start + column..start + NAND_STRIDE]);
            0
        } else {
            let Some(id) = nand.image.get(block * BLOCK_BYTES..).and_then(c200_block) else {
                return;
            };
            id + 1
        };
        let tag = ((id << 1) | (id.count_ones() as u16 & 1)).to_le_bytes();
        let mut spare = [0xff; NAND_SPARE];
        for sector in spare.as_chunks_mut::<16>().0 {
            sector[1] = 0; // Programmed sector
            sector[6..8].copy_from_slice(&tag);
            sector[11..13].copy_from_slice(&tag);
        }
        let tail = &spare[column.saturating_sub(NAND_PAGE)..];
        nand.read_buffer[NAND_PAGE.saturating_sub(column)..NAND_STRIDE - column]
            .copy_from_slice(tail);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: u32 = 0x1400_0000;
    const CMD: u32 = 0x1404_0000;
    const ADDR: u32 = 0x1408_0000;

    fn address(bus: &mut Bus, page: u8, column: u16) {
        for byte in [column as u8, (column >> 8) as u8, page, 0, 0] {
            bus.write_phys(ADDR, 1, byte.into());
        }
    }

    fn read_page(bus: &mut Bus, page: u8, column: u16) {
        bus.write_phys(CMD, 1, 0);
        address(bus, page, column);
        bus.write_phys(CMD, 1, 0x30);
    }

    #[test]
    fn native_sector_tags_are_not_c200_block_numbers() {
        let mut page = [0xff; NAND_STRIDE];
        let spare = &mut page[NAND_PAGE..];
        spare[54..56].copy_from_slice(&3u16.to_le_bytes());
        spare[59..61].copy_from_slice(&3u16.to_le_bytes());
        spare[61] = 0;
        assert_eq!(c200_block(&page), None);
    }

    #[test]
    fn native_copyback_preserves_data_and_each_sector_spare() {
        let mut image = vec![0xff; BLOCK_BYTES];
        for (i, b) in image[..NAND_STRIDE].iter_mut().enumerate() {
            *b = i as u8;
        }
        let mut bus = Bus::new();
        Nand::from_owned(image).map_9388(&mut bus);
        bus.write_phys(CMD, 1, 0);
        address(&mut bus, 0, 0);
        bus.write_phys(CMD, 1, 0x35);
        bus.write_phys(CMD, 1, 0x85);
        address(&mut bus, 1, 0);
        bus.write_phys(CMD, 1, 0x10);
        read_page(&mut bus, 1, 0);
        for i in 0..NAND_STRIDE {
            assert_eq!(bus.read_phys(DATA, 1), i as u8 as u32);
        }
    }

    #[test]
    fn combined_volume_keeps_loader_bytes_and_moves_fats_out_of_block_zero() {
        let mut image = vec![0xff; 2 * BLOCK_BYTES];
        let block = &mut image[BLOCK_BYTES..];
        block[454..458].copy_from_slice(&32u32.to_le_bytes());
        block[510..512].copy_from_slice(&[0x55, 0xaa]);
        block[NAND_STRIDE - 6..NAND_STRIDE].copy_from_slice(&[1, 0, 0, 0, 255, 255]);
        let header = &mut block[8 * NAND_STRIDE..];
        header[11..13].copy_from_slice(&512u16.to_le_bytes());
        header[14..16].copy_from_slice(&1u16.to_le_bytes());
        header[32..36].copy_from_slice(&65536u32.to_le_bytes());
        header[54..62].copy_from_slice(b"FAT16   ");
        header[510..512].copy_from_slice(&[0x55, 0xaa]);
        header[512] = 0xf8;
        let mut bus = Bus::new();
        Nand::from_owned(image).map_9388(&mut bus);

        read_page(&mut bus, 8, 14);
        assert_eq!(bus.read_phys(DATA, 2), 257);
        read_page(&mut bus, 72, 512);
        assert_eq!(bus.read_phys(DATA, 1), 0xf8);
        for sector in 0..4 {
            read_page(&mut bus, 64, 2048 + sector * 16);
            let spare: Vec<_> = (0..16).map(|_| bus.read_phys(DATA, 1)).collect();
            assert_eq!(spare[1], 0);
            assert_eq!(&spare[6..8], &[3, 0]);
            assert_eq!(&spare[11..13], &[3, 0]);
        }

        bus.write_phys(NAND_BASE + 0x8000, 1, 0);
        for byte in [14, 0, 72, 0, 0] {
            bus.write_phys(NAND_BASE + 0x10000, 1, byte);
        }
        bus.write_phys(NAND_BASE + 0x8000, 1, 0x30);
        assert_eq!(bus.read_phys(NAND_BASE, 2), 1);
    }
}
