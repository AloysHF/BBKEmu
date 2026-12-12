//! Capture of the 7980's 240x120 panel.
//!
//! The panel is a plain window on memory: the firmware writes a framebuffer
//! base address to `0x40`/`0x41`, the line pitch divided by two to `0x42`, and
//! the bit depth to bits 2-3 of `0x47`. A capture therefore reads back through
//! the same bus the CPU uses, so a framebuffer placed in on-chip RAM or in
//! external SRAM both come out the same.

use crate::bbk7980::bus::{register, Memory7980};

/// Panel width in pixels.
pub const WIDTH: usize = 240;
/// Panel height in pixels.
pub const HEIGHT: usize = 120;
/// Pixels on the panel.
pub const PIXELS: usize = WIDTH * HEIGHT;

/// One captured frame: the panel's grey levels, one byte per pixel, plus how
/// many levels the current mode uses.
pub struct Frame {
    /// Pixels, row-major, values in `0..levels` (`0` is the darkest).
    pub pixels: Vec<u8>,
    /// Number of distinct levels the panel is driving.
    pub levels: u8,
}

impl Frame {
    /// Width in pixels.
    pub const fn width(&self) -> usize {
        WIDTH
    }

    /// Height in pixels.
    pub const fn height(&self) -> usize {
        HEIGHT
    }

    /// Whether anything at all is lit, used to tell a blank panel from a
    /// drawn one.
    pub fn is_blank(&self) -> bool {
        self.pixels.iter().all(|&level| level == 0)
    }
}

/// Bits per pixel the panel is currently driving. The firmware writes the
/// value itself to bits 2-3 of the control register, so a control byte of
/// `0x04` means two bits per pixel and four shades.
fn depth(control: u8) -> u32 {
    1 << ((control >> 2) & 0x03)
}

/// Decode the panel from the current bus state.
pub fn capture(board: &mut Memory7980) -> Frame {
    let control = board.io_byte(register::LCD_CONTROL);
    let bits = depth(control);
    let levels = (1u32 << bits) as u8;

    let base = board.read16(register::LCD_BASE);
    let mut pitch = u32::from(board.io_byte(register::LCD_PITCH)) * 2 * bits;
    if pitch == 0 {
        pitch = (WIDTH as u32) * bits / 8;
    }

    let mut pixels = vec![0u8; PIXELS];
    for y in 0..HEIGHT {
        let row = u32::from(base).wrapping_add(y as u32 * pitch);
        for x in 0..WIDTH {
            let bit = (x as u32) * bits;
            let byte = board.read(row.wrapping_add(bit >> 3) as u16);
            let shift = 8i32 - bits as i32 - (bit & 7) as i32;
            let shade = if shift >= 0 {
                (byte >> shift as u32) & ((1 << bits) - 1) as u8
            } else {
                0
            };
            pixels[y * WIDTH + x] = shade;
        }
    }

    Frame { pixels, levels }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A four-level panel packs four pixels per byte, so the byte `0b0001_1011`
    /// reads back as 0, 1, 2, 3 left to right.
    #[test]
    fn a_four_level_row_unpacks_most_significant_bits_first() {
        let mut board = Memory7980::new(&[], None);
        board.write(register::LCD_CONTROL, 0x04);
        board.write(register::LCD_BASE, 0x00);
        board.write(register::LCD_BASE + 1, 0x01);
        board.write(register::LCD_PITCH, 15);
        board.write(0x0100, 0b0001_1011);

        let frame = capture(&mut board);
        assert_eq!(frame.levels, 4);
        assert_eq!(&frame.pixels[..4], &[0, 1, 2, 3]);
    }

    /// A one-bit panel packs eight pixels per byte.
    #[test]
    fn a_monochrome_row_unpacks_eight_pixels() {
        let mut board = Memory7980::new(&[], None);
        board.write(register::LCD_CONTROL, 0x00);
        board.write(register::LCD_BASE, 0x00);
        board.write(register::LCD_BASE + 1, 0x01);
        board.write(register::LCD_PITCH, 15);
        board.write(0x0100, 0b1000_0001);

        let frame = capture(&mut board);
        assert_eq!(frame.levels, 2);
        assert_eq!(frame.pixels[0], 1);
        assert_eq!(&frame.pixels[1..7], &[0, 0, 0, 0, 0, 0]);
        assert_eq!(frame.pixels[7], 1);
    }

    /// Reading the panel must not disturb the bus: the same capture twice in a
    /// row has to produce the same pixels.
    #[test]
    fn a_capture_is_repeatable() {
        let mut board = Memory7980::new(&[], None);
        board.write(register::LCD_CONTROL, 0x04);
        board.write(0x0100, 0xE4);
        assert_eq!(capture(&mut board).pixels, capture(&mut board).pixels);
    }
}
