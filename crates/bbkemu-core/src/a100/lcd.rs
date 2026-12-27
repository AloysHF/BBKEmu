//! Capture of the A100's 160x96 monochrome panel.
//!
//! The firmware draws into a 96x32-byte source buffer in RAM at `0x400`.
//! The display maps each of the 96 visible rows onto that buffer through a
//! row permutation and inverts the bits: a set bit in the source is a dark
//! pixel on the glass. The centre row takes its first two bytes from the tail
//! of the buffer and from `RAM[0x1000]`, and every other row leaves its first
//! byte at `0xff` so panel column 0 stays light there.

use crate::lcd::{Frame, Geometry};

/// Panel width in pixels.
pub const WIDTH: usize = 160;
/// Panel height in pixels.
pub const HEIGHT: usize = 96;
/// Bytes per source row.
const SRC_STRIDE: usize = 32;

/// Build the 96x20-byte working buffer from the RAM source buffer.
fn working(ram: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; HEIGHT * 20];
    let src = &ram[0x400..0x400 + HEIGHT * SRC_STRIDE];
    for wr in 0..HEIGHT {
        let row = &mut out[wr * 20..wr * 20 + 20];
        row.fill(0xff);
        if wr == 65 {
            row[0] = !src[95 * SRC_STRIDE + 19];
            row[1] = !ram[0x1000];
            for i in 0..18 {
                row[2 + i] = !src[i + 1];
            }
        } else {
            let sr = if wr < 65 { 65 - wr } else { wr };
            for i in 0..19 {
                row[1 + i] = !src[sr * SRC_STRIDE + i];
            }
        }
    }
    out
}

/// Decode the panel from the current RAM contents.
pub fn capture(ram: &[u8]) -> Frame {
    let work = working(ram);
    let mut pixels = vec![0u8; WIDTH * HEIGHT];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let byte = work[y * 20 + x / 8];
            let bit = (byte >> (7 - (x % 8))) & 1;
            // A set bit is a light pixel, which is shade 0.
            pixels[y * WIDTH + x] = if bit == 1 { 0 } else { 1 };
        }
    }
    Frame::new(Geometry::monochrome(WIDTH, HEIGHT), pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank_ram() -> Vec<u8> {
        vec![0; crate::a100::bus::RAM_SIZE]
    }

    /// With every source bit clear, the panel is entirely light.
    #[test]
    fn a_clear_source_is_a_light_panel() {
        let ram = blank_ram();
        let frame = capture(&ram);
        assert_eq!((frame.width(), frame.height()), (WIDTH, HEIGHT));
        assert_eq!(frame.levels(), 2);
        assert!(frame.is_blank());
    }

    /// Clearing a source bit darkens the matching panel pixel, and the
    /// centre row follows its own mapping.
    #[test]
    fn source_bits_map_to_panel_rows() {
        let mut ram = blank_ram();
        // The byte just past the source buffer -> working row 65, byte 1.
        ram[0x1000] = 0xff;
        // Source row 65, byte 0 -> working row 0, byte 1.
        ram[0x400 + 65 * SRC_STRIDE] = 0xff;
        let frame = capture(&ram);
        // Working row 65, byte 1 covers columns 8..16.
        for x in 8..16 {
            assert_eq!(frame.shade(x, 65), 1, "pixel {x} on the centre row");
        }
        assert_eq!(frame.shade(7, 65), 0);
        assert_eq!(frame.shade(16, 65), 0);
        // Working row 0, byte 1 covers columns 8..16.
        for x in 8..16 {
            assert_eq!(frame.shade(x, 0), 1, "pixel {x} on the top row");
        }
        // Column 0 is always light.
        assert_eq!(frame.shade(0, 65), 0);
        assert_eq!(frame.shade(0, 0), 0);
    }

    /// The centre row byte 0 is sourced from the tail of the buffer and byte
    /// 1 from the byte just past the source buffer.
    #[test]
    fn the_centre_row_reads_the_tail_bytes() {
        let mut ram = blank_ram();
        ram[0x400 + 95 * SRC_STRIDE + 19] = 0xff;
        ram[0x1000] = 0xff;
        let frame = capture(&ram);
        assert_eq!(frame.shade(0, 65), 1);
        for x in 8..16 {
            assert_eq!(frame.shade(x, 65), 1);
        }
    }
}
