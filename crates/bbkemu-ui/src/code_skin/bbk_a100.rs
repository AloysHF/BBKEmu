//! BBK 下载王 A100 shell.
//!
//! The shell is the original product photograph (`res/A100.png`, normalised
//! to a tight 1073x1311 silhouette) embedded as the backdrop in its original
//! 1075x1313 source space, so the silver clamshell, the LCD glass and bezel,
//! the function clusters and the full QWERTY/calculator keyboard are
//! pixel-accurate. This module registers the clickable key regions on top of
//! the photograph; each region carries a `BbkKey` code so key highlights and
//! the A100 board's input mapping share the same layout.
//!
//! The codes are physical-key identifiers in `BbkKey`'s code space, assigned
//! so every printed key on the device has a distinct hit region.

use bbkemu_core::input::BbkKey;

use super::{add_key_code, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (1075, 1313);

/// Normalised photograph cropped to the device silhouette, placed at (1, 1)
/// in the original 1075x1313 source space.
pub(super) const DEVICE: Rect = Rect {
    x: 1,
    y: 1,
    width: 1073,
    height: 1311,
};

/// Active 160x96 monochrome panel inside the greenish LCD glass
/// (x 124..904, y 118..492), leaving the glass edge and its inner shadow
/// visible.
pub(super) const GLASS: Rect = Rect {
    x: 124,
    y: 118,
    width: 780,
    height: 374,
};

pub(super) const COLOUR: bool = false;

/// Original product photograph used as the shell backdrop.
pub(super) const PHOTO: Option<&'static [u8]> = Some(include_bytes!("../../../../res/A100.png"));

fn add(keys: &mut Vec<KeyRegion>, code: u8, x: i32, y: i32, w: i32, h: i32) {
    let key = BbkKey::from_code(code).expect("A100 key code fits BbkKey");
    add_key_code(keys, key, code, x, y, w, h);
}

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let _ = canvas;
    let mut keys = Vec::with_capacity(52);

    // Upper-left function cluster: 开关, 英汉, 汉英, 目录, 下载, 名片.
    add(&mut keys, 0x00, 82, 760, 44, 44); // 开关 (power)
    add(&mut keys, 0x03, 185, 760, 72, 40); // 英汉
    add(&mut keys, 0x02, 295, 760, 72, 40); // 汉英
    add(&mut keys, 0x01, 105, 842, 72, 40); // 目录
    add(&mut keys, 0x06, 215, 842, 72, 40); // 下载
    add(&mut keys, 0x08, 325, 842, 72, 40); // 名片

    // Upper-right function cluster: 生词/插入, 同反/删除, RESET, 派复/修改,
    // 习例/查找, 帮助.
    add(&mut keys, 0x2B, 775, 760, 72, 40); // 插入
    add(&mut keys, 0x2D, 890, 760, 72, 40); // 删除
    add(&mut keys, 0x04, 985, 770, 22, 22); // RESET
    add(&mut keys, 0x2C, 735, 842, 72, 40); // 修改
    add(&mut keys, 0x2A, 850, 842, 72, 40); // 查找
    add(&mut keys, 0x29, 965, 842, 72, 40); // 帮助

    // Four rows of letter / calculator keys.
    let row1 = [0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x32, 0x33];
    let row2 = [0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x34, 0x35];
    let row3 = [0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x3A, 0x36, 0x3B];
    let row4 = [0x2E, 0x20, 0x0C, 0x28, 0x30, 0x31, 0x37, 0x38, 0x39, 0x2F];
    for (row, y) in [row1, row2, row3, row4]
        .into_iter()
        .zip([960, 1050, 1140, 1225])
    {
        for (col, code) in row.into_iter().enumerate() {
            add(&mut keys, code, 82 + col as i32 * 102, y, 72, 48);
        }
    }

    keys
}
