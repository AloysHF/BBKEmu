//! Samsung-compatible 64 MiB small-page NAND behind the 7980's I/O window.
//!
//! One page is 512 bytes of data plus 16 bytes of spare area, and one erase
//! block is 32 pages. The stock formatter builds a 4096-entry block map on top
//! of that geometry, so the sizes are not negotiable: 131072 pages of 528
//! bytes make the 69,206,016-byte image the device exports.

/// Bytes of user data in one page.
pub const PAGE_DATA: usize = 512;
/// Spare bytes (ECC, bad-block marker) in one page.
pub const PAGE_SPARE: usize = 16;
/// Distance between the start of two pages.
pub const PAGE_STRIDE: usize = PAGE_DATA + PAGE_SPARE;
/// Pages in the device.
pub const PAGES: usize = 131_072;
/// Pages per erase block.
pub const BLOCK_PAGES: usize = 32;
/// Whole device, data and spare areas interleaved.
pub const IMAGE_SIZE: usize = PAGES * PAGE_STRIDE;

/// Manufacturer/device ID the firmware probes for.
const ID: [u8; 4] = [0xEC, 0x76, 0x00, 0x00];
/// Status byte: ready, not write protected.
const STATUS_READY: u8 = 0xC0;
/// Column offset of each read area, selected by commands `00`, `01` and `50`.
const AREA_MAIN: u32 = 0;
/// Command `01` opens the spare area from column 256 of the address register.
const AREA_SPARE_LOW: u32 = 256;
/// Command `50` opens the whole spare area.
const AREA_SPARE: u32 = PAGE_DATA as u32;

/// NAND chip state: the open command, the last address written and the read
/// cursor. Nothing here is timing-sensitive yet; the firmware polls status and
/// always finds the chip ready.
pub struct Nand {
    data: Vec<u8>,
    command: u8,
    address: [u8; 5],
    address_count: usize,
    position: usize,
    row: u32,
    column: u32,
    area: u32,
    id_cursor: usize,
}

impl Nand {
    /// A blank chip: every page erased to `0xFF`.
    pub fn new() -> Self {
        Self {
            data: vec![0xFF; IMAGE_SIZE],
            command: 0,
            address: [0; 5],
            address_count: 0,
            position: 0,
            row: 0,
            column: 0,
            area: AREA_MAIN,
            id_cursor: 0,
        }
    }

    /// Wrap an existing device image. A short or long image is padded or cut
    /// to the exact device size so addressing can never run off the end.
    pub fn from_image(image: &[u8]) -> Self {
        let mut nand = Self::new();
        let len = image.len().min(IMAGE_SIZE);
        nand.data[..len].copy_from_slice(&image[..len]);
        nand
    }

    /// The whole device, ready to be written back to disk.
    pub fn image(&self) -> &[u8] {
        &self.data
    }

    /// Read the data register (`0x500000`).
    pub fn read(&mut self) -> u8 {
        match self.command {
            // Status: ready and not protected.
            0x70 => STATUS_READY,
            // Device ID, cycling through the four bytes on every read.
            0x90 => {
                let byte = ID[self.id_cursor & 3];
                self.id_cursor += 1;
                byte
            }
            _ => {
                let byte = self.data[self.position % IMAGE_SIZE];
                self.position = (self.position + 1) % IMAGE_SIZE;
                byte
            }
        }
    }

    /// Write one byte of the command (`0x504000`), address (`0x502000`) or
    /// data (`0x500000`) register. `offset` is the address within the 64 KiB
    /// window that selects which register is being written.
    pub fn write(&mut self, offset: u16, value: u8) {
        if offset & 0x4000 != 0 {
            self.command_write(value);
        } else if offset & 0x2000 != 0 {
            if self.address_count < self.address.len() {
                self.address[self.address_count] = value;
                self.address_count += 1;
            }
            self.locate();
        } else if self.command == 0x80 {
            // Program: the cell is only cleared, never set.
            self.data[self.position % IMAGE_SIZE] &= value;
            self.position = (self.position + 1) % IMAGE_SIZE;
        }
    }

    fn command_write(&mut self, value: u8) {
        match value {
            // Reset: nothing to do, the chip is always ready.
            0x10 => return,
            // Block erase of the block that holds the addressed row.
            0xD0 => {
                let row = self.row_now();
                let base = ((row & !(BLOCK_PAGES as u32 - 1)) as usize % PAGES) * PAGE_STRIDE;
                let end = base + BLOCK_PAGES * PAGE_STRIDE;
                self.data[base..end].fill(0xFF);
                return;
            }
            // Read-area select: main area, spare area, or the spare area at
            // column 256 of the command-register address.
            0x00 | 0x01 | 0x50 => {
                self.area = match value {
                    0x50 => AREA_SPARE,
                    0x01 => AREA_SPARE_LOW,
                    _ => AREA_MAIN,
                };
            }
            _ => {}
        }
        self.command = value;
        self.address_count = 0;
        self.id_cursor = 0;
        self.address = [0; 5];
    }

    /// Row named by the address bytes written so far.
    fn row_now(&self) -> u32 {
        u32::from(self.address[1])
            | (u32::from(self.address[2]) << 8)
            | (u32::from(self.address[3]) << 16)
    }

    /// Recompute the read cursor from the address bytes.
    fn locate(&mut self) {
        self.column = u32::from(self.address[0]) + self.area;
        self.row = self.row_now();
        self.position =
            ((self.row & (PAGES as u32 - 1)) as usize * PAGE_STRIDE + self.column as usize)
                % IMAGE_SIZE;
    }
}

impl Default for Nand {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes the five address bytes the way the firmware does, through the
    /// address register.
    fn address(nand: &mut Nand, bytes: &[u8]) {
        for byte in bytes {
            nand.write(0x2000, *byte);
        }
    }

    #[test]
    fn a_blank_chip_reads_erased() {
        let mut nand = Nand::new();
        nand.write(0x4000, 0x00);
        address(&mut nand, &[0, 0, 0, 0, 0]);
        assert_eq!(nand.read(), 0xFF);
    }

    #[test]
    fn a_program_only_clears_bits() {
        let mut nand = Nand::new();
        nand.write(0x4000, 0x80);
        address(&mut nand, &[0, 0, 0, 0, 0]);
        nand.write(0x0000, 0x0F);
        nand.write(0x4000, 0x80);
        address(&mut nand, &[0, 0, 0, 0, 0]);
        nand.write(0x0000, 0xF0);
        nand.write(0x4000, 0x00);
        address(&mut nand, &[0, 0, 0, 0, 0]);
        assert_eq!(nand.read(), 0x00);
    }

    /// `0x50` selects the spare area, so the same column reaches a different
    /// byte than the main area does.
    #[test]
    fn the_spare_area_is_reachable_through_command_fifty() {
        let mut nand = Nand::new();
        nand.data[3] = 0x11;
        nand.data[PAGE_DATA + 3] = 0x22;

        nand.write(0x4000, 0x00);
        address(&mut nand, &[3, 0, 0, 0, 0]);
        assert_eq!(nand.read(), 0x11);

        nand.write(0x4000, 0x50);
        address(&mut nand, &[3, 0, 0, 0, 0]);
        assert_eq!(nand.read(), 0x22);
    }

    #[test]
    fn a_block_erase_clears_exactly_one_block() {
        let mut nand = Nand::new();
        nand.data[..4 * BLOCK_PAGES * PAGE_STRIDE].fill(0x00);
        // Row 40 lives in the second block (rows 32..63).
        address(&mut nand, &[0, 40, 0, 0, 0]);
        nand.write(0x4000, 0xD0);

        let block = BLOCK_PAGES * PAGE_STRIDE;
        assert_eq!(
            nand.data[block - 1],
            0x00,
            "the first block must stay untouched"
        );
        assert_eq!(nand.data[block], 0xFF, "the erased block starts here");
        assert_eq!(
            nand.data[2 * block - 1],
            0xFF,
            "the whole erased block must be blank"
        );
        assert_eq!(
            nand.data[2 * block],
            0x00,
            "the third block must stay untouched"
        );
    }

    #[test]
    fn the_device_id_cycles_through_its_four_bytes() {
        let mut nand = Nand::new();
        nand.write(0x4000, 0x90);
        let id: Vec<u8> = (0..6).map(|_| nand.read()).collect();
        assert_eq!(id, vec![0xEC, 0x76, 0x00, 0x00, 0xEC, 0x76]);
    }
}
