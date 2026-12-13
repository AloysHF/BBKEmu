//! Headless probe: verify the boot ROM can decode the first-stage loader
//! from a raw 9588 NAND image. Prints the loader's reset vector words.

use bbkemu_core::bbk9588::ecc::{rs_decode, ECC_BLOCK_BYTES, RS_PARITY_BYTES};

const STRIDE: usize = 2048 + 64;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: bbk9588_boot_probe <nand.bin>");
    let image = std::fs::read(&path).expect("read NAND image");
    eprintln!(
        "NAND image: {} bytes, {} pages",
        image.len(),
        image.len() / STRIDE
    );

    let page_valid = |page: usize| -> bool {
        let spare = page * STRIDE + 2048;
        spare + 5 <= image.len()
            && (image[spare + 2] == 0 || image[spare + 3] == 0 || image[spare + 4] == 0)
    };

    let first_valid = (0..8).find(|&p| page_valid(p));
    eprintln!("first valid page in 0..8: {first_valid:?}");

    let page = first_valid.expect("no valid boot page");
    let base = page * STRIDE;
    let mut decoded = vec![0u8; 2048];
    let mut total_errors = 0usize;
    for chunk in 0..4 {
        let mut block = [0u8; ECC_BLOCK_BYTES];
        block.copy_from_slice(
            &image[base + chunk * ECC_BLOCK_BYTES..base + (chunk + 1) * ECC_BLOCK_BYTES],
        );
        let mut packed = [0u8; RS_PARITY_BYTES];
        packed.copy_from_slice(
            &image[base + 2048 + 6 + chunk * RS_PARITY_BYTES
                ..base + 2048 + 6 + (chunk + 1) * RS_PARITY_BYTES],
        );
        let errors = rs_decode(&mut block, &packed).expect("uncorrectable RS codeword");
        total_errors += errors;
        decoded[chunk * ECC_BLOCK_BYTES..(chunk + 1) * ECC_BLOCK_BYTES].copy_from_slice(&block);
    }
    eprintln!("decoded page {page:#x}, corrected {total_errors} RS symbol errors");
    eprintln!("first 64 decoded bytes: {:02x?}", &decoded[..64]);

    // Boot ROM loads up to 0x2000 bytes to physical 0. Decode the first 8 pages.
    let mut loader = Vec::new();
    for p in 0..8usize {
        if !page_valid(p) {
            break;
        }
        let base = p * STRIDE;
        for chunk in 0..4 {
            let mut block = [0u8; ECC_BLOCK_BYTES];
            block.copy_from_slice(
                &image[base + chunk * ECC_BLOCK_BYTES..base + (chunk + 1) * ECC_BLOCK_BYTES],
            );
            let mut packed = [0u8; RS_PARITY_BYTES];
            packed.copy_from_slice(
                &image[base + 2048 + 6 + chunk * RS_PARITY_BYTES
                    ..base + 2048 + 6 + (chunk + 1) * RS_PARITY_BYTES],
            );
            rs_decode(&mut block, &packed).expect("uncorrectable RS codeword");
            loader.extend_from_slice(&block);
        }
    }
    eprintln!("loader size: {} bytes", loader.len());
    let word =
        |i: usize| u32::from_le_bytes([loader[i], loader[i + 1], loader[i + 2], loader[i + 3]]);
    for i in [0, 4, 8, 0x10, 0x100] {
        if i + 4 <= loader.len() {
            eprintln!("  loader[+{i:#05x}] = {:#010x}", word(i));
        }
    }
}
