//! JZ4740 NAND error-correction codes.
//!
//! The SoC's NAND controller uses two independent codes on each 512-byte
//! sub-page: a 24-bit Hamming code produced by the hardware ECC register and a
//! software Reed-Solomon code stored in the spare area. The boot ROM only
//! trusts the RS code when loading the first-stage loader, so an exact port is
//! required for cold boot.
//!
//! RS parameters: RS(511, 503) over GF(2^9), primitive polynomial 0x211,
//! first root 1, primitive step 1. The 503 data symbols are packed from 456
//! nine-bit symbols (the 48 remaining data-symbol slots stay zero) and the
//! eight parity symbols are packed into nine bytes.

/// Bytes covered by one ECC block.
pub const ECC_BLOCK_BYTES: usize = 512;
/// Bytes occupied by the packed RS parity.
pub const RS_PARITY_BYTES: usize = 9;
/// Maximum symbol errors the RS code corrects.
pub const RS_MAX_ERRORS: usize = 4;

const SYMBOL_BITS: u32 = 9;
const NN: u32 = 511;
const NROOTS: usize = 8;
const DATA_SYMBOLS: usize = 503;
const GF_POLY: u32 = 0x211;
const FCR: u32 = 1;
const PRIM: u32 = 1;
const IPRIM: u32 = 1;

/// One correctable RS symbol error: a 9-bit symbol index and the value to
/// XOR into that symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RsCorrection {
    pub index: u16,
    pub mask: u16,
}

struct RsCodec {
    alpha_to: [u16; NN as usize + 1],
    index_of: [u16; NN as usize + 1],
    genpoly: [u16; NROOTS + 1],
}

impl RsCodec {
    fn new() -> Self {
        let mut rs = Self {
            alpha_to: [0; NN as usize + 1],
            index_of: [0; NN as usize + 1],
            genpoly: [0; NROOTS + 1],
        };
        let mut sr = 1u32;
        let mut root = FCR * PRIM;
        rs.index_of[0] = NN as u16;
        rs.alpha_to[NN as usize] = 0;
        for i in 0..NN as usize {
            rs.index_of[sr as usize] = i as u16;
            rs.alpha_to[i] = sr as u16;
            sr <<= 1;
            if sr & (1 << SYMBOL_BITS) != 0 {
                sr ^= GF_POLY;
            }
            sr &= NN;
        }

        rs.genpoly[0] = 1;
        for i in 0..NROOTS {
            rs.genpoly[i + 1] = 1;
            for j in (1..=i).rev() {
                if rs.genpoly[j] != 0 {
                    let idx = (rs.index_of[rs.genpoly[j] as usize] as u32 + root) % NN;
                    rs.genpoly[j] = rs.genpoly[j - 1] ^ rs.alpha_to[idx as usize];
                } else {
                    rs.genpoly[j] = rs.genpoly[j - 1];
                }
            }
            let idx = (rs.index_of[rs.genpoly[0] as usize] as u32 + root) % NN;
            rs.genpoly[0] = rs.alpha_to[idx as usize];
            root += 1;
        }
        for g in &mut rs.genpoly {
            *g = rs.index_of[*g as usize];
        }
        rs
    }

    fn alpha(&self, exponent: u32) -> u16 {
        self.alpha_to[(exponent % NN) as usize]
    }
}

fn rs_data_symbols(data: &[u8]) -> [u16; DATA_SYMBOLS] {
    let mut symbols = [0u16; DATA_SYMBOLS];
    for (i, symbol) in symbols.iter_mut().enumerate().take(456) {
        let bit = i * SYMBOL_BITS as usize;
        let byte = bit >> 3;
        let shift = (bit & 7) as u32;
        let mut value = (data[byte] >> shift) as u16;
        if byte + 1 < ECC_BLOCK_BYTES {
            value |= (data[byte + 1] as u16) << (8 - shift);
        }
        *symbol = value & NN as u16;
    }
    symbols
}

fn rs_pack_parity(parity: &[u16; NROOTS]) -> [u8; RS_PARITY_BYTES] {
    let mut par = [0u16; NROOTS];
    for i in 0..NROOTS {
        par[i] = parity[NROOTS - 1 - i] & NN as u16;
    }
    let par0 = par[7] as u32
        | ((par[6] as u32) << 9)
        | ((par[5] as u32) << 18)
        | (((par[4] & 0x1f) as u32) << 27);
    let par1 = ((par[4] >> 5) & 0x0f) as u32
        | ((par[3] as u32) << 4)
        | ((par[2] as u32) << 13)
        | ((par[1] as u32) << 22)
        | (((par[0] & 1) as u32) << 31);
    let mut packed = [0u8; RS_PARITY_BYTES];
    packed[..4].copy_from_slice(&par0.to_le_bytes());
    packed[4..8].copy_from_slice(&par1.to_le_bytes());
    packed[8] = (par[0] >> 1) as u8;
    packed
}

fn rs_unpack_parity(packed: &[u8; RS_PARITY_BYTES]) -> [u16; NROOTS] {
    let par0 = u32::from_le_bytes([packed[0], packed[1], packed[2], packed[3]]);
    let par1 = u32::from_le_bytes([packed[4], packed[5], packed[6], packed[7]]);
    let mut par = [0u16; NROOTS];
    par[7] = (par0 & NN) as u16;
    par[6] = ((par0 >> 9) & NN) as u16;
    par[5] = ((par0 >> 18) & NN) as u16;
    par[4] = (((par0 >> 27) & 0x1f) | ((par1 & 0x0f) << 5)) as u16;
    par[3] = ((par1 >> 4) & NN) as u16;
    par[2] = ((par1 >> 13) & NN) as u16;
    par[1] = ((par1 >> 22) & NN) as u16;
    par[0] = (((par1 >> 31) & 1) | ((packed[8] as u32) << 1)) as u16;
    let mut parity = [0u16; NROOTS];
    for i in 0..NROOTS {
        parity[i] = par[NROOTS - 1 - i];
    }
    parity
}

/// Encode a 512-byte block into the nine-byte spare parity.
pub fn rs_encode(data: &[u8; ECC_BLOCK_BYTES]) -> [u8; RS_PARITY_BYTES] {
    let rs = RsCodec::new();
    let symbols = rs_data_symbols(data);
    let mut parity = [0u16; NROOTS];
    for &symbol in &symbols {
        let feedback = rs.index_of[(symbol ^ parity[0]) as usize];
        if feedback != NN as u16 {
            for j in 1..NROOTS {
                let idx = (feedback as u32 + rs.genpoly[NROOTS - j] as u32) % NN;
                parity[j] ^= rs.alpha(idx);
            }
        }
        parity.rotate_left(1);
        parity[NROOTS - 1] = if feedback == NN as u16 {
            0
        } else {
            rs.alpha(feedback as u32 + rs.genpoly[0] as u32)
        };
    }
    rs_pack_parity(&parity)
}

/// Decode and correct a 512-byte block from its nine-byte spare parity.
///
/// Returns the number of corrected symbol errors, or `None` when the codeword
/// is uncorrectable. Corrections are applied in place to `data`.
pub fn rs_decode(
    data: &mut [u8; ECC_BLOCK_BYTES],
    packed: &[u8; RS_PARITY_BYTES],
) -> Option<usize> {
    let rs = RsCodec::new();
    let data_symbols = rs_data_symbols(data);
    let parity = rs_unpack_parity(packed);

    let mut lambda = [0u16; NROOTS + 1];
    let mut syndrome = [0u16; NROOTS];
    let mut b = [0u16; NROOTS + 1];
    let mut t = [0u16; NROOTS + 1];
    let mut omega = [0u16; NROOTS + 1];
    let mut root = [0u16; NROOTS];
    let mut reg = [0u16; NROOTS + 1];
    let mut location = [0u16; NROOTS];
    let mut correction = [0u16; NROOTS];
    let mut degree_lambda = 0usize;
    let mut count = 0usize;
    let mut el = 0usize;
    let mut syndrome_error = false;

    for s in &mut syndrome {
        *s = data_symbols[0];
    }
    for &symbol in data_symbols.iter().skip(1) {
        for i in 0..NROOTS {
            syndrome[i] = symbol
                ^ if syndrome[i] == 0 {
                    0
                } else {
                    rs.alpha(rs.index_of[syndrome[i] as usize] as u32 + FCR + i as u32)
                };
        }
    }
    for &p in &parity {
        for i in 0..NROOTS {
            syndrome[i] = p ^ if syndrome[i] == 0 {
                0
            } else {
                rs.alpha(rs.index_of[syndrome[i] as usize] as u32 + FCR + i as u32)
            };
        }
    }
    for i in 0..NROOTS {
        syndrome_error |= syndrome[i] != 0;
        syndrome[i] = rs.index_of[syndrome[i] as usize];
    }
    if !syndrome_error {
        return Some(0);
    }

    lambda[0] = 1;
    for i in 0..=NROOTS {
        b[i] = rs.index_of[lambda[i] as usize];
    }
    for step in 1..=NROOTS {
        let mut discrepancy = 0u16;
        for i in 0..step {
            if lambda[i] != 0 && syndrome[step - i - 1] != NN as u16 {
                discrepancy ^= rs
                    .alpha(rs.index_of[lambda[i] as usize] as u32 + syndrome[step - i - 1] as u32);
            }
        }
        discrepancy = rs.index_of[discrepancy as usize];
        if discrepancy == NN as u16 {
            b.rotate_right(1);
            b[0] = NN as u16;
            continue;
        }
        t[0] = lambda[0];
        for i in 0..NROOTS {
            t[i + 1] = lambda[i + 1]
                ^ if b[i] == NN as u16 {
                    0
                } else {
                    rs.alpha(discrepancy as u32 + b[i] as u32)
                };
        }
        if 2 * el < step {
            el = step - el;
            for i in 0..=NROOTS {
                b[i] = if lambda[i] == 0 {
                    NN as u16
                } else {
                    ((rs.index_of[lambda[i] as usize] as u32 + NN - discrepancy as u32) % NN) as u16
                };
            }
        } else {
            b.rotate_right(1);
            b[0] = NN as u16;
        }
        lambda = t;
    }

    for i in 0..=NROOTS {
        lambda[i] = rs.index_of[lambda[i] as usize];
        if lambda[i] != NN as u16 {
            degree_lambda = i;
        }
    }
    if degree_lambda == 0 || degree_lambda > RS_MAX_ERRORS {
        return None;
    }

    reg[1..=NROOTS].copy_from_slice(&lambda[1..=NROOTS]);
    let mut k = IPRIM - 1;
    for i in 1..=NN {
        let mut q = 1u16;
        for j in (1..=degree_lambda).rev() {
            if reg[j] != NN as u16 {
                reg[j] = (reg[j] as u32 + j as u32) as u16 % NN as u16;
                q ^= rs.alpha(reg[j] as u32);
            }
        }
        if q == 0 {
            root[count] = i as u16;
            location[count] = k as u16;
            count += 1;
            if count == degree_lambda {
                break;
            }
        }
        k = (k + IPRIM) % NN;
    }
    if count != degree_lambda {
        return None;
    }

    let degree_omega = degree_lambda - 1;
    for i in 0..=degree_omega {
        let mut value = 0u16;
        for j in 0..=i {
            if syndrome[i - j] != NN as u16 && lambda[j] != NN as u16 {
                value ^= rs.alpha(syndrome[i - j] as u32 + lambda[j] as u32);
            }
        }
        omega[i] = rs.index_of[value as usize];
    }

    for j in (0..count).rev() {
        let mut numerator = 0u16;
        let mut denominator = 0u16;
        for i in (0..=degree_omega).rev() {
            if omega[i] != NN as u16 {
                numerator ^= rs.alpha(omega[i] as u32 + i as u32 * root[j] as u32);
            }
        }
        let mut i = (degree_lambda.min(NROOTS - 1)) & !1;
        loop {
            if lambda[i + 1] != NN as u16 {
                denominator ^= rs.alpha(lambda[i + 1] as u32 + i as u32 * root[j] as u32);
            }
            if i == 0 {
                break;
            }
            i -= 2;
        }
        if numerator != 0 && denominator != 0 {
            correction[j] = rs.alpha(
                rs.index_of[numerator as usize] as u32 + NN
                    - rs.index_of[denominator as usize] as u32,
            );
        }
    }

    for (i, &syndrome_value) in syndrome.iter().enumerate().take(NROOTS) {
        let mut expected = 0u16;
        for j in 0..count {
            if correction[j] != 0 {
                let exponent = (FCR + i as u32) * (NN - location[j] as u32 - 1);
                expected ^= rs.alpha(rs.index_of[correction[j] as usize] as u32 + exponent);
            }
        }
        if expected != rs.alpha(syndrome_value as u32) {
            return None;
        }
    }

    for i in 0..count {
        apply_correction_symbol(data, location[i] as usize + 1, correction[i]);
    }
    Some(count)
}

fn apply_correction_symbol(data: &mut [u8; ECC_BLOCK_BYTES], index: usize, mask: u16) {
    if index == 0 {
        return;
    }
    let symbol = index - 1;
    let byte = symbol + (symbol >> 3);
    if byte >= ECC_BLOCK_BYTES {
        return;
    }
    let shift = symbol & 7;
    let mask = (mask & NN as u16) << shift;
    data[byte] ^= mask as u8;
    if byte + 1 < ECC_BLOCK_BYTES {
        data[byte + 1] ^= (mask >> 8) as u8;
    }
}

/// Compute the hardware-style 24-bit Hamming ECC for a block.
pub fn hamming_encode(data: &[u8]) -> u32 {
    let mut parity = [[0u8; 2]; 12];
    for (byte_index, &byte) in data.iter().take(ECC_BLOCK_BYTES).enumerate() {
        for bit in 0..8u32 {
            if byte & (1 << bit) == 0 {
                continue;
            }
            for axis in 0..3u32 {
                parity[axis as usize][((bit >> axis) & 1) as usize] ^= 1;
            }
            for axis in 0..9u32 {
                parity[(axis + 3) as usize][((byte_index as u32 >> axis) & 1) as usize] ^= 1;
            }
        }
    }
    // The hardware stores the inverse of each parity bit.
    let bit = |position: u32, number: usize, prime: usize| -> u32 {
        ((parity[number][prime] ^ 1) as u32) << position
    };
    let mut ecc = 0u32;
    ecc |= bit(7, 6, 1)
        | bit(6, 6, 0)
        | bit(5, 5, 1)
        | bit(4, 5, 0)
        | bit(3, 4, 1)
        | bit(2, 4, 0)
        | bit(1, 3, 1)
        | bit(0, 3, 0);
    ecc |= bit(15, 10, 1)
        | bit(14, 10, 0)
        | bit(13, 9, 1)
        | bit(12, 9, 0)
        | bit(11, 8, 1)
        | bit(10, 8, 0)
        | bit(9, 7, 1)
        | bit(8, 7, 0);
    ecc |= bit(23, 2, 1)
        | bit(22, 2, 0)
        | bit(21, 1, 1)
        | bit(20, 1, 0)
        | bit(19, 0, 1)
        | bit(18, 0, 0)
        | bit(17, 11, 1)
        | bit(16, 11, 0);
    ecc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_block() -> [u8; ECC_BLOCK_BYTES] {
        let mut block = [0u8; ECC_BLOCK_BYTES];
        for (i, byte) in block.iter_mut().enumerate() {
            *byte = ((i * 37 + (i >> 5) * 11) & 0xff) as u8;
        }
        block
    }

    #[test]
    fn a_clean_codeword_decodes_without_correction() {
        let block = sample_block();
        let parity = rs_encode(&block);
        let mut received = block;
        assert_eq!(rs_decode(&mut received, &parity), Some(0));
        assert_eq!(received, block);
    }

    #[test]
    fn single_symbol_errors_are_corrected() {
        let block = sample_block();
        let parity = rs_encode(&block);
        // Flip a bit in symbol 100 (byte 112, since symbol = byte + byte/8).
        for symbol in [0usize, 100, 455] {
            let mut received = block;
            let byte = symbol + (symbol >> 3);
            received[byte] ^= 0x04;
            let errors = rs_decode(&mut received, &parity).expect("correctable");
            assert_eq!(errors, 1, "symbol {symbol}");
            assert_eq!(received, block, "symbol {symbol}");
        }
    }

    #[test]
    fn up_to_four_symbol_errors_are_corrected() {
        let block = sample_block();
        let parity = rs_encode(&block);
        let mut received = block;
        for (n, &symbol) in [3usize, 70, 200, 400].iter().enumerate() {
            let byte = symbol + (symbol >> 3);
            received[byte] ^= (1u8) << n;
        }
        let errors = rs_decode(&mut received, &parity).expect("correctable");
        assert_eq!(errors, 4);
        assert_eq!(received, block);
    }

    #[test]
    fn hamming_ecc_is_zero_for_a_zero_block() {
        // Each parity bit is inverted before storage, so an all-zero block
        // produces all ones.
        assert_eq!(hamming_encode(&[0u8; ECC_BLOCK_BYTES]), 0x00ff_ffff);
    }
}
