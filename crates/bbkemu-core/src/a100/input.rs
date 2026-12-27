//! Host key to A100 key-code mapping.
//!
//! The A100 firmware reads its keys from a 16-byte ring buffer in RAM
//! (`0x2008..0x2017`), with the head at `0x2003` and the tail at `0x2004`.
//! The host pushes a key code into the ring; the firmware's scan routine
//! drains it on its next pass.

use crate::input::BbkKey;

/// Translate a semantic key into the A100 key code the firmware expects.
///
/// The shell assigns its click regions codes in `BbkKey`'s code space; the
/// same codes arrive from the standalone keyboard map, so this table is keyed
/// by the physical key the shell represents.
pub fn key_code(key: BbkKey) -> Option<u8> {
    Some(match key {
        // Upper-left function cluster.
        BbkKey::OnOff => 0x03,           // 开关
        BbkKey::EcSw => 0x01,            // 英汉
        BbkKey::EcSj => 0x02,            // 汉英
        BbkKey::HomeMenu => 0x00,        // 目录
        BbkKey::Download => return None, // 下载
        BbkKey::Key1 => 0x05,            // 名片

        // Upper-right function cluster.
        BbkKey::Insert => 0x08, // 插入
        BbkKey::Del => 0x09,    // 删除
        BbkKey::Modify => 0x0a, // 修改
        BbkKey::Search => 0x0b, // 查找
        BbkKey::Help => 0x0c,   // 帮助

        // Letter rows.
        BbkKey::Q => 0x10,
        BbkKey::W => 0x11,
        BbkKey::E => 0x12,
        BbkKey::R => 0x13,
        BbkKey::T => 0x14,
        BbkKey::Y => 0x15,
        BbkKey::U => 0x16,
        BbkKey::I => 0x17,
        BbkKey::O => 0x30,
        BbkKey::P => 0x31,
        BbkKey::A => 0x18,
        BbkKey::S => 0x19,
        BbkKey::D => 0x1a,
        BbkKey::F => 0x1b,
        BbkKey::G => 0x1c,
        BbkKey::H => 0x1d,
        BbkKey::J => 0x1e,
        BbkKey::K => 0x1f,
        BbkKey::L => 0x32,
        BbkKey::Z => 0x20,
        BbkKey::X => 0x21,
        BbkKey::C => 0x22,
        BbkKey::V => 0x23,
        BbkKey::B => 0x24,
        BbkKey::N => 0x25,
        BbkKey::M => 0x26,

        // Cursor and page keys.
        BbkKey::Up => 0x27,
        BbkKey::Left => 0x2e,
        BbkKey::Down => 0x2f,
        BbkKey::Right => 0x36,
        BbkKey::PgUp => 0x33,
        BbkKey::PgDn => 0x35,
        BbkKey::Space => 0x34,
        BbkKey::Enter => 0x37,

        // Bottom row.
        BbkKey::Exit => 0x28,
        BbkKey::Input => 0x29,
        BbkKey::Key5 => 0x2a,
        BbkKey::Zy => 0x2b,
        BbkKey::Key9 => 0x2c,
        BbkKey::Key0 => 0x2d,

        // The shell's RESET button resets the board instead of sending a key.
        BbkKey::Ce => return None,

        _ => return None,
    })
}

/// Push `code` into the firmware's key ring.
pub fn push_key(ram: &mut [u8], code: u8) {
    let head = (ram[0x2003] & 0x0f) as usize;
    ram[0x2008 + head] = code;
    ram[0x2003] = ((head + 1) & 0x0f) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shell_key_has_a_distinct_a100_code() {
        let keys = [
            BbkKey::OnOff,
            BbkKey::EcSw,
            BbkKey::EcSj,
            BbkKey::HomeMenu,
            BbkKey::Key1,
            BbkKey::Insert,
            BbkKey::Del,
            BbkKey::Modify,
            BbkKey::Search,
            BbkKey::Help,
            BbkKey::Q,
            BbkKey::W,
            BbkKey::E,
            BbkKey::R,
            BbkKey::T,
            BbkKey::Y,
            BbkKey::U,
            BbkKey::I,
            BbkKey::O,
            BbkKey::P,
            BbkKey::A,
            BbkKey::S,
            BbkKey::D,
            BbkKey::F,
            BbkKey::G,
            BbkKey::H,
            BbkKey::J,
            BbkKey::K,
            BbkKey::L,
            BbkKey::Z,
            BbkKey::X,
            BbkKey::C,
            BbkKey::V,
            BbkKey::B,
            BbkKey::N,
            BbkKey::M,
            BbkKey::Up,
            BbkKey::Left,
            BbkKey::Down,
            BbkKey::Right,
            BbkKey::PgUp,
            BbkKey::PgDn,
            BbkKey::Space,
            BbkKey::Enter,
            BbkKey::Exit,
            BbkKey::Input,
            BbkKey::Key5,
            BbkKey::Zy,
            BbkKey::Key9,
            BbkKey::Key0,
        ];
        let mut codes: Vec<u8> = keys.iter().map(|&k| key_code(k).unwrap()).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), keys.len(), "duplicate A100 key codes");
    }

    #[test]
    fn pushing_a_key_advances_the_ring_head() {
        let mut ram = vec![0u8; crate::a100::bus::RAM_SIZE];
        push_key(&mut ram, 0x15);
        assert_eq!(ram[0x2008], 0x15);
        assert_eq!(ram[0x2003], 1);
        push_key(&mut ram, 0x37);
        assert_eq!(ram[0x2009], 0x37);
        assert_eq!(ram[0x2003], 2);
    }
}
