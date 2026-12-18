//! Raw NAND controller for the 9588's 528 MiB NAND image.
//!
//! The device exposes three windows inside a 0x20000 region: data at +0x0000,
//! command at +0x8000, address at +0x10000. Reads from the data window stream
//! a 4096-byte read buffer filled by READ PAGE (0x00/0x30), READ ID (0x90)
//! and READ STATUS (0x70). Page writes and block erase update the backing
//! image in place so firmware can persist state.

use std::cell::RefCell;
use std::rc::Rc;

mod model9388;

use super::bus::Device;
use super::soc::Soc;

pub const NAND_PAGE: usize = 2048;
pub const NAND_SPARE: usize = 64;
pub const NAND_STRIDE: usize = NAND_PAGE + NAND_SPARE;
pub const NAND_PAGES_PER_BLOCK: usize = 64;

const READ_BUFFER: usize = 4096;
const STATUS_READY: u8 = 0x40;

/// The NAND flash controller + backing image.
pub struct Nand {
    /// Raw image with 64-byte spare per 2048-byte page.
    pub image: Vec<u8>,
    command: u8,
    status: u8,
    address: [u8; 5],
    address_count: usize,
    read_buffer: [u8; READ_BUFFER],
    read_index: usize,
    /// Bytes staged by a SERIAL INPUT (0x80) before PROGRAM (0x10).
    program_buffer: Vec<u8>,
    /// Whether the backing image may be written (sessions use a copy).
    writable: bool,
    /// Board wiring: NAND operations pulse the ready line on GPIO port C.
    soc: Option<Rc<RefCell<Soc>>>,
}

impl Nand {
    /// Build a controller over a raw NAND image. The image is copied so the
    /// caller's buffer (e.g. a cached firmware blob) is never modified.
    pub fn new(image: &[u8]) -> Self {
        Self::from_owned(image.to_vec())
    }

    /// Take ownership of a raw image. The machine uses this to avoid copying
    /// the 528 MiB firmware blob a second time.
    pub fn from_owned(mut image: Vec<u8>) -> Self {
        let read_buffer = [0xffu8; READ_BUFFER];
        // A partial dump still boots as far as it can.
        if image.is_empty() {
            image = vec![0xff; NAND_STRIDE * NAND_PAGES_PER_BLOCK];
        }
        Self {
            image,
            command: 0xff,
            status: STATUS_READY,
            address: [0; 5],
            address_count: 0,
            read_buffer,
            read_index: 0,
            program_buffer: Vec::new(),
            writable: true,
            soc: None,
        }
    }

    /// Wire the ready/busy line to the SoC's GPIO port C.
    pub fn with_soc(mut self, soc: Rc<RefCell<Soc>>) -> Self {
        self.soc = Some(soc);
        self
    }

    fn pulse_busy(&mut self) {
        if let Some(soc) = &self.soc {
            soc.borrow_mut().nand_busy = true;
        }
    }

    /// Disable writes to the backing image (used for read-only verification).
    pub fn set_writable(&mut self, writable: bool) {
        self.writable = writable;
    }

    fn page(&self) -> usize {
        if self.address_count < 5 {
            return 0;
        }
        self.address[2] as usize
            | (self.address[3] as usize) << 8
            | (self.address[4] as usize) << 16
    }

    fn column(&self) -> usize {
        if self.address_count < 2 {
            return 0;
        }
        self.address[0] as usize | (self.address[1] as usize) << 8
    }

    fn fill_read(&mut self, data: &[u8]) {
        self.read_buffer.fill(0xff);
        let n = data.len().min(READ_BUFFER);
        self.read_buffer[..n].copy_from_slice(&data[..n]);
        self.read_index = 0;
    }

    fn prepare_page_read(&mut self) {
        if let Some(soc) = &self.soc {
            let mut soc = soc.borrow_mut();
            soc.nand_last_page = self.page() as u32;
            soc.nand_last_column = self.column() as u32;
            if soc.nand_ops.len() < 65_536 {
                soc.nand_ops
                    .push((self.command, self.page() as u32, self.column() as u32));
            }
        }
        if self.address_count < 5 {
            self.read_buffer.fill(0xff);
            self.read_index = 0;
            return;
        }
        let column = self.column();
        let offset = self.page() * NAND_STRIDE + column;
        self.read_buffer.fill(0xff);
        if column < NAND_STRIDE && offset < self.image.len() {
            // A page read only exposes the rest of that page: a real FIFO
            // returns 0xff once the 2112-byte buffer is drained.
            let span = NAND_STRIDE - column;
            let n = READ_BUFFER.min(span).min(self.image.len() - offset);
            self.read_buffer[..n].copy_from_slice(&self.image[offset..offset + n]);
        }
        self.read_index = 0;
    }

    fn read_id(&mut self, id_code: u8) {
        // 512 MiB Samsung-style large-page part. The firmware decodes bytes 2
        // and 3 into page size, block size and block count:
        //   byte 3 high nibble picks the block size shift, its low bits pick
        //   the page size shift, so 0x95 means 2048-byte pages and 64 pages
        //   per 128 KiB block, matching this image's raw layout.
        let id = [0xec, id_code, 0x90, 0x95, 0x56];
        self.fill_read(&id);
    }

    fn command(&mut self, command: u8, id_code: u8) {
        self.command = command;
        if matches!(
            command,
            0x00 | 0x35 | 0x50 | 0x60 | 0x80 | 0x85 | 0x90 | 0xff
        ) {
            self.address_count = 0;
            self.read_index = 0;
        }
        match command {
            0x30 => self.prepare_page_read(),
            0x00 => {
                // Some firmware issues 0x00 then reads immediately without a
                // confirm; prepare as a best effort.
                if self.address_count >= 5 {
                    self.prepare_page_read();
                }
            }
            0x80 => self.program_buffer.clear(),
            0x10 => self.commit_program(),
            0xd0 => self.commit_erase(),
            0x70 => {
                let status = self.status;
                self.fill_read(&[status]);
            }
            0x90 => self.read_id(id_code),
            0xff => {
                self.status = STATUS_READY;
                self.read_buffer.fill(0xff);
                self.read_index = 0;
            }
            _ => {}
        }
        if matches!(command, 0x10 | 0x30 | 0x35 | 0xd0) {
            self.pulse_busy();
        }
    }

    fn address_byte(&mut self, value: u8, id_code: u8) {
        if self.address_count < self.address.len() {
            self.address[self.address_count] = value;
            self.address_count += 1;
        }
        if self.command == 0x90 && self.address_count == 1 && value == 0 {
            self.read_id(id_code);
        }
    }

    fn commit_program(&mut self) {
        if !self.writable || self.address_count < 5 || self.program_buffer.is_empty() {
            self.status = STATUS_READY;
            return;
        }
        let column = self.column();
        let offset = self.page() * NAND_STRIDE + column;
        if offset + self.program_buffer.len() <= self.image.len() {
            self.image[offset..offset + self.program_buffer.len()]
                .copy_from_slice(&self.program_buffer);
            self.status = STATUS_READY;
        } else {
            self.status = STATUS_READY | 0x01;
        }
        self.program_buffer.clear();
    }

    fn commit_erase(&mut self) {
        if !self.writable || self.address_count < 2 {
            self.status = STATUS_READY;
            return;
        }
        let mut row = 0usize;
        for (i, byte) in self
            .address
            .iter()
            .enumerate()
            .take(self.address_count.min(3))
        {
            row |= (*byte as usize) << (i * 8);
        }
        let block_start = row & !(NAND_PAGES_PER_BLOCK - 1);
        let start = block_start * NAND_STRIDE;
        let end = (start + NAND_PAGES_PER_BLOCK * NAND_STRIDE).min(self.image.len());
        if start < self.image.len() {
            self.image[start..end].fill(0xff);
            self.status = STATUS_READY;
        } else {
            self.status = STATUS_READY | 0x01;
        }
        self.address_count = 0;
        self.read_index = 0;
    }
}

impl Device for Nand {
    fn read(&mut self, offset: u32, size: u32) -> u32 {
        if offset != 0 {
            return 0xffff_ffff;
        }
        let mut value = 0u32;
        for i in 0..size.min(4) as usize {
            let byte = self
                .read_buffer
                .get(self.read_index)
                .copied()
                .unwrap_or(0xff);
            self.read_index += 1;
            value |= (byte as u32) << (i * 8);
        }
        value
    }

    fn write(&mut self, offset: u32, size: u32, value: u32) {
        match offset {
            0x0000 => {
                for i in 0..size.min(4) as usize {
                    self.program_buffer.push((value >> (i * 8)) as u8);
                }
            }
            0x8000 => {
                if size == 1 {
                    self.command(value as u8, 0xdc);
                }
            }
            0x10000 if size == 1 => self.address_byte(value as u8, 0xdc),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw_image(pages: usize) -> Vec<u8> {
        let mut image = vec![0xff; pages * NAND_STRIDE];
        // Put a known pattern into page 3.
        for i in 0..NAND_PAGE {
            image[3 * NAND_STRIDE + i] = (i & 0xff) as u8;
        }
        image
    }

    #[test]
    fn read_id_returns_the_expected_chip_code() {
        let mut nand = Nand::new(&raw_image(8));
        nand.write(0x8000, 1, 0x90); // READ ID
        nand.write(0x10000, 1, 0); // address 0
        assert_eq!(nand.read(0, 4), 0x95_90_dc_ec);
    }

    #[test]
    fn page_read_returns_the_programmed_data() {
        let mut nand = Nand::new(&raw_image(8));
        // READ PAGE: 0x00, 5 address bytes (col=0, page=3), 0x30.
        nand.write(0x8000, 1, 0x00);
        for b in [0, 0, 3, 0, 0] {
            nand.write(0x10000, 1, b);
        }
        nand.write(0x8000, 1, 0x30);
        let word = nand.read(0, 4);
        // Little-endian first four data bytes: 00 01 02 03.
        assert_eq!(word, 0x0302_0100);
    }

    #[test]
    fn read_status_reports_ready() {
        let mut nand = Nand::new(&raw_image(8));
        nand.write(0x8000, 1, 0x70);
        assert_eq!(nand.read(0, 1), STATUS_READY as u32);
    }
}
