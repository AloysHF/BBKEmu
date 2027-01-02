//! BBK T900 point-reading machine shell.
//!
//! The shell is the original product photograph (`res/T900.png`, normalised
//! to a tight 1552x946 silhouette) embedded as the backdrop in its original
//! 1552x948 source space: the open book panel, the mint control strip, its
//! speaker grille, printed keys and the LCD bezel are pixel-accurate. This
//! module registers the clickable regions on the strip; their codes are the
//! T900 firmware key codes (`0x00..=0x0D`) that the 74HC595/GPIO key matrix
//! scans, plus [`POINTREAD_POWER_KEY`] for the power key. The two-page touch
//! board is reported through [`BOARD`] so a click on a printed page becomes a
//! board cell.

use bbkemu_core::bbk9588::soc::POINTREAD_POWER_KEY;
use bbkemu_core::input::BbkKey;

use super::{add_key_code, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1552, 948);

/// Normalised photograph cropped to the device silhouette, placed at (0, 1)
/// in the original 1552x948 source space.
pub(super) const DEVICE: Rect = Rect {
    x: 0,
    y: 1,
    width: 1552,
    height: 946,
};

/// Active 320x240 panel inside the black LCD glass.
pub(super) const GLASS: Rect = Rect {
    x: 1324,
    y: 405,
    width: 187,
    height: 140,
};

pub(super) const COLOUR: bool = true;

/// Original product photograph used as the shell backdrop.
pub(super) const PHOTO: Option<&'static [u8]> = Some(include_bytes!("../../../../res/T900.png"));

/// Two-page electromagnetic touch board (left page + right page).
pub(super) const BOARD: Option<Rect> = Some(Rect {
    x: 37,
    y: 42,
    width: 1229,
    height: 851,
});

// T900 firmware key codes (from the board's 2x7 key matrix tables).
const KEY_VOL_UP: u8 = 0x00; // 音量+
const KEY_TEST: u8 = 0x01; // 测验
const KEY_MORNING: u8 = 0x02; // 早晚听
const KEY_WORDS: u8 = 0x03; // 背单词
const KEY_VOL_DOWN: u8 = 0x04; // 音量-
const KEY_STUDY: u8 = 0x05; // 学习
const KEY_REPEAT: u8 = 0x06; // 复读
const KEY_PARENT: u8 = 0x07; // 家长助手
const KEY_BOOK: u8 = 0x09; // 选书
const KEY_TEXT: u8 = 0x0A; // 听课文
const KEY_DICTATION: u8 = 0x0B; // 听写
const KEY_PHONICS: u8 = 0x0C; // 发音练习
const KEY_PANEL: u8 = 0x0D; // 面板

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let _ = canvas;
    let mut keys = Vec::new();

    // Top row: power pill and the "− +" volume rocker.
    add_key_code(
        &mut keys,
        BbkKey::OnOff,
        POINTREAD_POWER_KEY,
        1337,
        171,
        50,
        30,
    );
    add_key_code(&mut keys, BbkKey::Down, KEY_VOL_DOWN, 1427, 172, 48, 34);
    add_key_code(&mut keys, BbkKey::Up, KEY_VOL_UP, 1479, 172, 48, 34);

    // Keys above the LCD.
    add_key_code(&mut keys, BbkKey::Key3, KEY_DICTATION, 1366, 367, 42, 36);
    add_key_code(&mut keys, BbkKey::Key8, KEY_PARENT, 1414, 341, 52, 36);
    add_key_code(&mut keys, BbkKey::Key7, KEY_MORNING, 1481, 365, 56, 32);

    // Keys below the LCD.
    add_key_code(&mut keys, BbkKey::B, KEY_BOOK, 1371, 584, 52, 32);
    add_key_code(&mut keys, BbkKey::Exit, KEY_PANEL, 1422, 611, 50, 28);
    add_key_code(&mut keys, BbkKey::Enter, KEY_REPEAT, 1478, 585, 56, 40);

    // Bottom deck: four diamond keys around the round 学习 key.
    add_key_code(&mut keys, BbkKey::Key1, KEY_STUDY, 1473, 781, 52, 52);
    add_key_code(&mut keys, BbkKey::Key4, KEY_WORDS, 1364, 792, 64, 44);
    add_key_code(&mut keys, BbkKey::Key5, KEY_TEST, 1422, 801, 46, 50);
    add_key_code(&mut keys, BbkKey::Key2, KEY_TEXT, 1338, 842, 44, 50);
    add_key_code(&mut keys, BbkKey::Key6, KEY_PHONICS, 1401, 852, 48, 52);

    keys
}
