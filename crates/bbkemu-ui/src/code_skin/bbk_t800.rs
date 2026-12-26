//! BBK T800 point-reading machine shell.
//!
//! The shell is the original product photograph (`res/T800.png`, 1572x1001)
//! embedded as the backdrop, so the open book panel, the control strip, its
//! speaker grille, printed keys and the LCD bezel are pixel-accurate. This
//! module only overlays the small power key (the switch sits on the top edge
//! of the real device and is not visible in the photo) and registers the
//! clickable regions on the strip.
//!
//! The clickable codes are the T800 firmware key codes (`0x00..=0x9D`) that
//! the point-reading board's keypad expander and GUI message queue expect,
//! plus [`POINTREAD_POWER_KEY`] for the power switch. The two-page touch board
//! is reported through [`BOARD`] so a click on a printed page becomes a board
//! cell.

use bbkemu_core::bbk9588::soc::POINTREAD_POWER_KEY;
use bbkemu_core::input::BbkKey;

use super::{add_key_code, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1572, 1001);

/// Alpha-trimmed silhouette of the photograph (x 28..1564, y 8..969).
pub(super) const DEVICE: Rect = Rect {
    x: 28,
    y: 8,
    width: 1537,
    height: 962,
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
const KEY_REPEAT: u8 = 0x00; // 复读 / 对比播放
const KEY_SPEED: u8 = 0x02; // 语速 / 切换
const KEY_VOL_UP: u8 = 0x03; // 音量+
const KEY_VOL_DOWN: u8 = 0x04; // 音量-
const KEY_PREV: u8 = 0x05; // 上一页
const KEY_NEXT: u8 = 0x06; // 下一页
const KEY_TUTOR: u8 = 0x0A; // 辅导讲解 (帮助)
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
    add_key_code(&mut keys, BbkKey::Enter, KEY_REPEAT, 1501, 288, 46, 28);
    add_key_code(&mut keys, BbkKey::Key2, KEY_FOLLOW, 1457, 318, 46, 28);
    add_key_code(&mut keys, BbkKey::Key6, KEY_REPEAT, 1515, 333, 44, 28);

    // Below the LCD.
    add_key_code(&mut keys, BbkKey::Enter, KEY_REPEAT, 1455, 639, 48, 30);
    add_key_code(&mut keys, BbkKey::Help, KEY_TUTOR, 1503, 668, 46, 28);

    // Round mode key and the diamond cluster.
    add_key_code(&mut keys, BbkKey::EcSw, KEY_SPEED, 1420, 708, 42, 42);
    add_key_code(&mut keys, BbkKey::HomeMenu, KEY_SPEED, 1443, 757, 40, 26);
    add_key_code(&mut keys, BbkKey::Left, KEY_PREV, 1424, 797, 32, 46);
    add_key_code(&mut keys, BbkKey::Right, KEY_NEXT, 1471, 797, 32, 46);
    add_key_code(&mut keys, BbkKey::Exit, KEY_MENU, 1443, 833, 40, 26);

    // Volume rocker: "− 音量 +".
    add_key_code(&mut keys, BbkKey::Down, KEY_VOL_DOWN, 1430, 875, 56, 42);
    add_key_code(&mut keys, BbkKey::Up, KEY_VOL_UP, 1495, 875, 56, 42);

    keys
}
