//! BBK 7980: a 65C02 pocket dictionary with a 240x120 four-shade panel, 128 KiB
//! of external SRAM and a 64 MiB NAND.
//!
//! The machine shares the 65C02 instruction set with the A-series but nothing
//! else: its memory map relocates a 16 KiB program window and a 32 KiB data
//! window instead of bank-switching 4 KiB pages, its panel is a 2 bit-per-pixel
//! framebuffer in RAM rather than a decoded bit plane, and its keyboard is a
//! 64-contact matrix that the firmware scans itself.
//!
//! ```text
//! Bbk7980                 board
//!  ├── CPU<Mos65C02>      65C02 core from the mos6502 crate
//!  ├── Memory7980         I/O registers, on-chip RAM, NOR, SRAM, NAND window
//!  └── lcd::capture()     240x120 panel decoded from RAM
//! ```

mod audio;
pub mod bus;
pub mod lcd;
pub mod machine;
pub mod nand;

pub use bus::{Memory7980, CPU_HZ};
pub use lcd::{HEIGHT as LCD_HEIGHT, WIDTH as LCD_WIDTH};
pub use machine::{Bbk7980, FRAME_CYCLES};
pub use nand::Nand;

/// The model-neutral frame a frontend renders.
pub use crate::lcd::Frame;

/// Contacts of the key matrix, numbered by the firmware's own table: row and
/// column of the matrix are `position / 8` and `position % 8`.
///
/// The stock shell groups them in reading order: the digits and the power key,
/// then the three letter rows with their command keys, then the flat row and
/// the navigation cluster.
pub mod key {
    /// `1`.
    pub const KEY_1: u8 = 0;
    /// `2`.
    pub const KEY_2: u8 = 1;
    /// `3`.
    pub const KEY_3: u8 = 2;
    /// `4`.
    pub const KEY_4: u8 = 3;
    /// `5`.
    pub const KEY_5: u8 = 4;
    /// `6`.
    pub const KEY_6: u8 = 5;
    /// `7`.
    pub const KEY_7: u8 = 6;
    /// `8`.
    pub const KEY_8: u8 = 7;
    /// `9`.
    pub const KEY_9: u8 = 8;
    /// `0`.
    pub const KEY_0: u8 = 9;
    /// Power: the firmware toggles the panel.
    pub const POWER: u8 = 10;
    /// `Q`.
    pub const Q: u8 = 11;
    /// `W`.
    pub const W: u8 = 12;
    /// `E`.
    pub const E: u8 = 13;
    /// `R`.
    pub const R: u8 = 14;
    /// `T`.
    pub const T: u8 = 15;
    /// `Y`.
    pub const Y: u8 = 16;
    /// `U`.
    pub const U: u8 = 17;
    /// `I`.
    pub const I: u8 = 18;
    /// `O`.
    pub const O: u8 = 19;
    /// `P`.
    pub const P: u8 = 20;
    /// Shift.
    pub const SHIFT: u8 = 21;
    /// 发音.
    pub const SPEAK: u8 = 22;
    /// `A`.
    pub const A: u8 = 23;
    /// `S`.
    pub const S: u8 = 24;
    /// `D`.
    pub const D: u8 = 25;
    /// `F`.
    pub const F: u8 = 26;
    /// `G`.
    pub const G: u8 = 27;
    /// `H`.
    pub const H: u8 = 28;
    /// `J`.
    pub const J: u8 = 29;
    /// `K`.
    pub const K: u8 = 30;
    /// `L`.
    pub const L: u8 = 31;
    /// Caps: toggles case in the dictionary search.
    pub const CAPS: u8 = 32;
    /// 字体: cycles the glyph size.
    pub const FONT: u8 = 33;
    /// Space.
    pub const SPACE: u8 = 34;
    /// `Z`.
    pub const Z: u8 = 35;
    /// `X`.
    pub const X: u8 = 36;
    /// `C`.
    pub const C: u8 = 37;
    /// `V`.
    pub const V: u8 = 38;
    /// `B`.
    pub const B: u8 = 39;
    /// `N`.
    pub const N: u8 = 40;
    /// `M`.
    pub const M: u8 = 41;
    /// Page up.
    pub const PAGE_UP: u8 = 42;
    /// Page down.
    pub const PAGE_DOWN: u8 = 43;
    /// `F1`.
    pub const F1: u8 = 44;
    /// `F2`.
    pub const F2: u8 = 45;
    /// `F3`.
    pub const F3: u8 = 46;
    /// `F4`.
    pub const F4: u8 = 47;
    /// `F5`.
    pub const F5: u8 = 48;
    /// Esc.
    pub const ESC: u8 = 49;
    /// Enter.
    pub const ENTER: u8 = 50;
    /// Up.
    pub const UP: u8 = 51;
    /// 目录.
    pub const MENU: u8 = 52;
    /// 中英符.
    pub const ZH_EN: u8 = 53;
    /// 输入法.
    pub const METHOD: u8 = 54;
    /// 帮助.
    pub const HELP: u8 = 55;
    /// 删除.
    pub const DELETE: u8 = 56;
    /// Left.
    pub const LEFT: u8 = 57;
    /// Down.
    pub const DOWN: u8 = 58;
    /// Right.
    pub const RIGHT: u8 = 59;
}

/// Matrix position as row and column.
pub fn matrix(position: u8) -> (usize, usize) {
    ((position / 8) as usize, (position % 8) as usize)
}

/// Matrix position of a semantic [`BbkKey`] on the stock 7980 keyboard, or
/// `None` when the shell has no such key.
pub fn position(key: crate::input::BbkKey) -> Option<u8> {
    use crate::input::BbkKey;
    use key::*;

    Some(match key {
        BbkKey::OnOff => POWER,
        BbkKey::HomeMenu => MENU,
        BbkKey::EcSw => SHIFT,
        BbkKey::Ce => CAPS,
        BbkKey::Dlg => FONT,
        BbkKey::Spk => SPEAK,
        BbkKey::Key1 => KEY_1,
        BbkKey::Key2 => KEY_2,
        BbkKey::Key3 => KEY_3,
        BbkKey::Key4 => KEY_4,
        BbkKey::Key5 => KEY_5,
        BbkKey::Key6 => KEY_6,
        BbkKey::Key7 => KEY_7,
        BbkKey::Key8 => KEY_8,
        BbkKey::Key9 => KEY_9,
        BbkKey::Key0 => KEY_0,
        BbkKey::Q => Q,
        BbkKey::W => W,
        BbkKey::E => E,
        BbkKey::R => R,
        BbkKey::T => T,
        BbkKey::Y => Y,
        BbkKey::U => U,
        BbkKey::I => I,
        BbkKey::O => O,
        BbkKey::P => P,
        BbkKey::A => A,
        BbkKey::S => S,
        BbkKey::D => D,
        BbkKey::F => F,
        BbkKey::G => G,
        BbkKey::H => H,
        BbkKey::J => J,
        BbkKey::K => K,
        BbkKey::L => L,
        BbkKey::Input => METHOD,
        BbkKey::Z => Z,
        BbkKey::X => X,
        BbkKey::C => C,
        BbkKey::V => V,
        BbkKey::B => B,
        BbkKey::N => N,
        BbkKey::M => M,
        BbkKey::Zy => ZH_EN,
        BbkKey::Help => HELP,
        BbkKey::Del => DELETE,
        BbkKey::Exit => ESC,
        BbkKey::Enter => ENTER,
        BbkKey::Up => UP,
        BbkKey::Down => DOWN,
        BbkKey::Left => LEFT,
        BbkKey::Right => RIGHT,
        BbkKey::Space => SPACE,
        BbkKey::PgUp => PAGE_UP,
        BbkKey::PgDn => PAGE_DOWN,
        BbkKey::Font
        | BbkKey::EcSj
        | BbkKey::Download
        | BbkKey::Search
        | BbkKey::Insert
        | BbkKey::Modify => {
            return None;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The matrix positions the firmware's key table names must stay inside the
    /// 8x8 scan the board performs.
    #[test]
    fn every_position_fits_the_matrix() {
        for position in 0..=63u8 {
            let (row, column) = matrix(position);
            assert!(row < 8 && column < 8);
        }
    }

    /// Every semantic key the 7980 shell carries maps to a distinct contact.
    #[test]
    fn semantic_keys_map_one_to_one() {
        use crate::input::BbkKey;
        let mut seen = [false; 64];
        for key in (0..=0x3Bu8).filter_map(BbkKey::from_code) {
            let Some(position) = super::position(key) else {
                continue;
            };
            assert!(position < 60, "{key:?} maps outside the wired contacts");
            assert!(!seen[position as usize], "{key:?} reuses matrix {position}");
            seen[position as usize] = true;
        }
        // Everything a gamepad frontend needs is reachable.
        for key in [
            BbkKey::Exit,
            BbkKey::Enter,
            BbkKey::Up,
            BbkKey::Down,
            BbkKey::Left,
            BbkKey::Right,
            BbkKey::Del,
            BbkKey::Help,
            BbkKey::HomeMenu,
        ] {
            assert!(super::position(key).is_some(), "{key:?} is unreachable");
        }
    }
}
