//! BBK T800 point-reading machine shell.
//!
//! The shell is the original product photograph (`res/T800.png`, normalised
//! to a tight 1538x964 silhouette) embedded as the backdrop in its original
//! 1572x1001 source space, so the open book panel, the control strip, its
//! speaker grille, printed keys and the LCD bezel are pixel-accurate. This
//! module only overlays the small power key (the switch sits on the top edge
//! of the real device and is not visible in the photo) and registers the
//! clickable regions on the strip.
//!
//! The clickable codes are the T800 firmware key codes (`0x00..=0x9D`) that
//! the point-reading board's keypad expander and GUI message queue expect,
//! plus three panel shortcuts and [`POINTREAD_POWER_KEY`]. The touch board
//! is reported through [`BOARD`] so a click on a printed page becomes a board
//! cell.

use bbkemu_core::bbk9588::hle::{T800_DICTIONARY, T800_GAME, T800_PHONETICS};
use bbkemu_core::bbk9588::soc::POINTREAD_POWER_KEY;
use bbkemu_core::input::BbkKey;

use super::{add_key_code, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1572, 1001);

/// Normalised photograph cropped to the device silhouette, placed at (28, 7)
/// in the original 1572x1001 source space.
pub(super) const DEVICE: Rect = Rect {
    x: 28,
    y: 7,
    width: 1538,
    height: 964,
};

/// Active 240x320 panel inside the black LCD glass; the printed
/// 音标/词典/游戏 strip under it stays visible.
pub(super) const GLASS: Rect = Rect {
    x: 1407,
    y: 394,
    width: 122,
    height: 163,
};

pub(super) const COLOUR: bool = true;

/// Original product photograph used as the shell backdrop.
pub(super) const PHOTO: Option<&'static [u8]> = Some(include_bytes!("../../../../res/T800.png"));

/// Two-page electromagnetic touch board (left page + right page).
pub(super) const BOARD: Option<Rect> = Some(Rect {
    x: 87,
    y: 59,
    width: 1258,
    height: 856,
});

// T800 firmware key codes (from the board's keypad tables).
const KEY_REPEAT: u8 = 0x00; // 复读
const KEY_SPEED: u8 = 0x02; // 语速 / 切换
const KEY_VOL_UP: u8 = 0x03; // 音量+
const KEY_VOL_DOWN: u8 = 0x04; // 音量-
const KEY_PREV: u8 = 0x05; // 上一页
const KEY_NEXT: u8 = 0x06; // 下一页
const KEY_TUTOR: u8 = 0x0A; // 辅导讲解 (帮助)
const KEY_COMPARE: u8 = 0x0C; // 发音练习
const KEY_FOLLOW: u8 = 0x0D; // 跟读
const KEY_MENU: u8 = 0x9D; // 主菜单 / 返回

const POWER_TOP: u32 = 0x00F6_F7FA;
const POWER_BOTTOM: u32 = 0x00E2_E4EA;
const POWER_EDGE: u32 = 0x00A6_ABB4;
const POWER_INK: u32 = 0x0038_3C45;

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();

    // Power switch: the real one sits on the top edge, so draw a small cap
    // in the free white corner above the speaker grille.
    let power = Rect::centered(1524, 24, 46, 24);
    canvas.rounded_vgrad(power, 12, POWER_TOP, POWER_BOTTOM);
    canvas.rounded_ring(power, 12, 2, POWER_EDGE);
    canvas.text_centered("开关", 1524, 24, 16, POWER_INK);
    add_key_code(
        &mut keys,
        BbkKey::OnOff,
        POINTREAD_POWER_KEY,
        1524,
        24,
        46,
        24,
    );

    // Speaker grille volume keys: "−" lower left, "+" upper right.
    add_key_code(&mut keys, BbkKey::Down, KEY_VOL_DOWN, 1417, 266, 36, 36);
    add_key_code(&mut keys, BbkKey::Up, KEY_VOL_UP, 1533, 204, 36, 36);

    // Top recitation cluster.
    add_key_code(&mut keys, BbkKey::Enter, KEY_REPEAT, 1505, 293, 46, 28);
    add_key_code(&mut keys, BbkKey::Key2, KEY_FOLLOW, 1457, 325, 46, 28);
    add_key_code(&mut keys, BbkKey::Key8, KEY_COMPARE, 1520, 335, 44, 28);

    // Printed strip, outside the active LCD.
    add_key_code(&mut keys, BbkKey::Zy, T800_PHONETICS, 1425, 568, 39, 21);
    add_key_code(
        &mut keys,
        BbkKey::Search,
        T800_DICTIONARY,
        1468,
        568,
        39,
        21,
    );
    add_key_code(&mut keys, BbkKey::G, T800_GAME, 1512, 568, 39, 21);

    // Below the LCD.
    add_key_code(&mut keys, BbkKey::Enter, KEY_REPEAT, 1455, 639, 48, 30);
    add_key_code(&mut keys, BbkKey::Help, KEY_TUTOR, 1503, 668, 46, 28);

    // Round mode key and the diamond cluster.
    add_key_code(&mut keys, BbkKey::EcSw, KEY_SPEED, 1419, 717, 42, 42);
    add_key_code(&mut keys, BbkKey::HomeMenu, KEY_SPEED, 1457, 762, 58, 32);
    add_key_code(&mut keys, BbkKey::Left, KEY_PREV, 1424, 796, 32, 32);
    add_key_code(&mut keys, BbkKey::Right, KEY_NEXT, 1492, 795, 36, 32);
    add_key_code(&mut keys, BbkKey::Exit, KEY_MENU, 1457, 828, 58, 32);

    // Volume rocker: "− 音量 +".
    add_key_code(&mut keys, BbkKey::Down, KEY_VOL_DOWN, 1430, 875, 56, 42);
    add_key_code(&mut keys, BbkKey::Up, KEY_VOL_UP, 1495, 875, 56, 42);

    keys
}
