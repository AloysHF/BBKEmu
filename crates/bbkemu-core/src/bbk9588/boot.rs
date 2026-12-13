//! The 9588 boot ROM's NAND first-stage loader path.
//!
//! The boot ROM reads pages from the beginning of the raw NAND, checks the
//! spare-area marker and decodes four 512-byte RS codewords per page. The
//! decoded bytes are copied to physical address zero; the first few
//! instructions relocate the loader before U-Boot takes over.

use super::ecc::{rs_decode, ECC_BLOCK_BYTES, RS_PARITY_BYTES};
use super::nand::{NAND_PAGE, NAND_SPARE, NAND_STRIDE};

/// Number of pages the boot ROM reads for the first stage.
pub const BOOT_PAGES: usize = 4;
/// Offset of the first RS parity triple inside the spare area.
const RS_PARITY_OFFSET: usize = 6;

/// Why the boot ROM could not load the first stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootError {
    ImageTooShort,
    NoValidPage,
    Uncorrectable { page: usize, chunk: usize },
}

impl core::fmt::Display for BootError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ImageTooShort => write!(f, "NAND image is too short"),
            Self::NoValidPage => write!(f, "no valid boot page in the first {BOOT_PAGES} pages"),
            Self::Uncorrectable { page, chunk } => {
                write!(
                    f,
                    "uncorrectable RS codeword at page {page:#x}, chunk {chunk}"
                )
            }
        }
    }
}

impl std::error::Error for BootError {}

/// A decoded boot page plus the number of corrected RS symbols.
#[derive(Clone, Copy, Debug)]
pub struct DecodedPage {
    pub data: [u8; NAND_PAGE],
    pub corrected: usize,
}

/// Decode one boot page, validating the spare marker first.
pub fn decode_page(image: &[u8], page: usize) -> Result<DecodedPage, BootError> {
    let base = page
        .checked_mul(NAND_STRIDE)
        .ok_or(BootError::ImageTooShort)?;
    let spare = base + NAND_PAGE;
    if spare + NAND_SPARE > image.len() {
        return Err(BootError::ImageTooShort);
    }
    let valid = (0..3).any(|i| image[spare + 2 + i] == 0);
    if !valid {
        return Err(BootError::NoValidPage);
    }

    let mut data = [0u8; NAND_PAGE];
    let mut corrected = 0usize;
    for chunk in 0..4 {
        let mut block = [0u8; ECC_BLOCK_BYTES];
        block.copy_from_slice(
            &image[base + chunk * ECC_BLOCK_BYTES..base + (chunk + 1) * ECC_BLOCK_BYTES],
        );
        let p = spare + RS_PARITY_OFFSET + chunk * RS_PARITY_BYTES;
        let mut packed = [0u8; RS_PARITY_BYTES];
        packed.copy_from_slice(&image[p..p + RS_PARITY_BYTES]);
        let errors =
            rs_decode(&mut block, &packed).ok_or(BootError::Uncorrectable { page, chunk })?;
        corrected += errors;
        data[chunk * ECC_BLOCK_BYTES..(chunk + 1) * ECC_BLOCK_BYTES].copy_from_slice(&block);
    }
    Ok(DecodedPage { data, corrected })
}

/// Reconstruct the first-stage loader bytes the boot ROM copies to address 0.
///
/// Decoding stops at the first page without a valid spare marker, so a short
/// dump still produces a (truncated) loader rather than failing wholesale.
pub fn first_stage(image: &[u8]) -> Result<Vec<u8>, BootError> {
    if image.len() < NAND_STRIDE {
        return Err(BootError::ImageTooShort);
    }
    let mut loader = Vec::with_capacity(BOOT_PAGES * NAND_PAGE);
    for page in 0..BOOT_PAGES {
        match decode_page(image, page) {
            Ok(decoded) => loader.extend_from_slice(&decoded.data),
            Err(BootError::NoValidPage | BootError::ImageTooShort) if page > 0 => break,
            Err(err) => return Err(err),
        }
    }
    if loader.is_empty() {
        return Err(BootError::NoValidPage);
    }
    Ok(loader)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn synthetic_image() -> Vec<u8> {
        let mut image = vec![0xffu8; NAND_STRIDE * 2];
        for page in 0..2 {
            for chunk in 0..4 {
                let mut block = [0u8; ECC_BLOCK_BYTES];
                for (i, byte) in block.iter_mut().enumerate() {
                    *byte = (page * 16 + chunk * 4 + i) as u8;
                }
                let parity = super::super::ecc::rs_encode(&block);
                let base = page * NAND_STRIDE;
                image[base + chunk * ECC_BLOCK_BYTES..base + (chunk + 1) * ECC_BLOCK_BYTES]
                    .copy_from_slice(&block);
                let p = base + NAND_PAGE + RS_PARITY_OFFSET + chunk * RS_PARITY_BYTES;
                image[p..p + RS_PARITY_BYTES].copy_from_slice(&parity);
            }
            image[page * NAND_STRIDE + NAND_PAGE + 2] = 0;
            image[page * NAND_STRIDE + NAND_PAGE + 3] = 0xff;
            image[page * NAND_STRIDE + NAND_PAGE + 4] = 0xff;
        }
        image
    }

    #[test]
    fn first_stage_decodes_all_valid_pages() {
        let loader = first_stage(&synthetic_image()).expect("loader");
        assert_eq!(loader.len(), 2 * NAND_PAGE);
        assert_eq!(loader[0], 0);
        assert_eq!(loader[ECC_BLOCK_BYTES], 4);
    }

    #[test]
    fn a_missing_marker_ends_the_loader() {
        let mut image = synthetic_image();
        let spare = NAND_STRIDE + NAND_PAGE;
        image[spare + 2] = 0xff;
        image[spare + 3] = 0xff;
        image[spare + 4] = 0xff;
        let loader = first_stage(&image).expect("loader");
        assert_eq!(loader.len(), NAND_PAGE);
    }
}
