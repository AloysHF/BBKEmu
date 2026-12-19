//! Code-drawn BBK 4668 shell.
//!
//! Coordinates are measured on res/4668.png (2078x2515): a cream-white
//! clamshell with a silver lid frame, a column of dictionary labels beside the
//! panel, a pale hinge, and a light deck with charcoal keys, a dark green
//! command row and a silver navigation oval.

use bbkemu_core::input::BbkKey;

use super::kit::{self, Cap};
use super::{add_key, Canvas, KeyRegion, Rect};

pub(super) const SOURCE: (usize, usize) = (2078, 2515);
pub(super) const DEVICE: Rect = Rect {
    x: 4,
    y: 2,
    width: 2070,
    height: 2508,
};
pub(super) const GLASS: Rect = Rect {
    x: 310,
    y: 200,
    width: 1500,
    height: 704,
};
pub(super) const COLOUR: bool = false;

const BODY_TOP: u32 = 0x00F4_F1EC;
const BODY_BOTTOM: u32 = 0x00E4_E0D9;
const BODY_EDGE: u32 = 0x00B8_B4AD;
const FRAME_TOP: u32 = 0x00C4_C9CD;
const FRAME_BOTTOM: u32 = 0x00AF_B5BA;
const FRAME_EDGE: u32 = 0x008C_9196;
const GLASS_TOP: u32 = 0x0061_6B66;
const GLASS_BOTTOM: u32 = 0x0056_605A;
const BRAND: u32 = 0x0028_2E35;
const HINGE_TOP: u32 = 0x00EE_EBE4;
const HINGE_BOTTOM: u32 = 0x00D0_CCC4;
const HINGE_EDGE: u32 = 0x00A9_A59E;
const DECK_TOP: u32 = 0x00EC_E8E1;
const DECK_BOTTOM: u32 = 0x00E0_DCD5;
const DECK_EDGE: u32 = 0x00B6_B2AB;
const SILVER_EDGE: u32 = 0x0088_8589;
const SILVER_TOP: u32 = 0x00E6_E4E6;
const SILVER_BOTTOM: u32 = 0x00C2_BFC4;
const SLOT: u32 = 0x004A_4744;

const DARK: Cap = Cap::new(0x0033_363E, 0x001F_2127, 0x000D_0E12, 0x00E8_EAEE);
const LIGHT: Cap = Cap::new(0x00F7_F4EE, 0x00DD_D9D1, 0x009A_958C, 0x002A_2A30);
const PILL: Cap = Cap::new(0x0030_4A3A, 0x001C_2E24, 0x000D_1611, 0x00E6_F0EA);
const SILVER: Cap = Cap::new(0x00E4_E2E4, 0x00BE_BBC0, 0x0088_8589, 0x002A_2C32);

const LABELS: [&str; 8] = [
    "释义", "例句", "例证", "习语", "复合", "派生", "用法", "同反",
];

pub(super) fn draw(canvas: &mut Canvas) -> Vec<KeyRegion> {
    let mut keys = Vec::new();
    kit::body(canvas, DEVICE, 96, BODY_TOP, BODY_BOTTOM, BODY_EDGE);

    // Top latch.
    canvas.rounded_vgrad(
        Rect {
            x: 1000,
            y: 28,
            width: 150,
            height: 46,
        },
        14,
        SILVER_TOP,
        SILVER_BOTTOM,
    );

    // Silver lid frame, panel and the label column on its right edge.
    let frame = Rect {
        x: 190,
        y: 116,
        width: 1760,
        height: 920,
    };
    canvas.rounded_vgrad(frame, 56, FRAME_TOP, FRAME_BOTTOM);
    canvas.rounded_ring(frame, 56, 5, FRAME_EDGE);
    canvas.rounded_vgrad(GLASS, 18, GLASS_TOP, GLASS_BOTTOM);
    for (index, label) in LABELS.iter().enumerate() {
        kit::text(canvas, label, 1866, 250 + index as i32 * 83, 36, BRAND);
    }
    canvas.text_centered_sheared("步步高", 1060, 980, 62, BRAND, 0.22);

    // Pale hinge band.
    let hinge = Rect {
        x: 40,
        y: 1096,
        width: 1998,
        height: 248,
    };
    canvas.rounded_vgrad(hinge, 60, HINGE_TOP, HINGE_BOTTOM);
    canvas.rounded_ring(hinge, 60, 4, HINGE_EDGE);

    // Light deck with the decorative left tab.
    let deck = Rect {
        x: 48,
        y: 1352,
        width: 1982,
        height: 1150,
    };
    canvas.rounded_vgrad(deck, 56, DECK_TOP, DECK_BOTTOM);
    canvas.rounded_ring(deck, 56, 4, DECK_EDGE);
    canvas.rounded_vgrad(
        Rect {
            x: 50,
            y: 2100,
            width: 130,
            height: 404,
        },
        60,
        SILVER_TOP,
        SILVER_BOTTOM,
    );
    canvas.ellipse(115, 2455, 44, 44, 0x009A_9798);
    canvas.ellipse(115, 2455, 34, 34, 0x00F2_F0EC);

    // Command row: round power key and ten cream function keys.
    kit::key(
        canvas,
        &mut keys,
        BbkKey::OnOff,
        204,
        1436,
        110,
        104,
        -1,
        &SILVER,
        "开关",
        22,
    );
    kit::row(
        canvas,
        &mut keys,
        1436,
        304,
        2010,
        84,
        -1,
        &LIGHT,
        &[
            "1释义", "2例句", "3例证", "4习语", "5同反", "6用法", "7书签", "8反查", "9答案",
            "0存词",
        ],
        &[
            BbkKey::Help,
            BbkKey::Search,
            BbkKey::Zy,
            BbkKey::Input,
            BbkKey::HomeMenu,
            BbkKey::Insert,
            BbkKey::Modify,
            BbkKey::Del,
            BbkKey::Spk,
            BbkKey::Key0,
        ],
        22,
    );

    // Charcoal key rows.
    kit::row(
        canvas,
        &mut keys,
        1580,
        144,
        1964,
        112,
        34,
        &DARK,
        &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        &kit::ROW_QWERTY,
        38,
    );
    kit::row(
        canvas,
        &mut keys,
        1740,
        144,
        1796,
        112,
        34,
        &DARK,
        &["A", "S", "D", "F", "G", "H", "J", "K", "L"],
        &kit::ROW_ASDF,
        38,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Modify,
        1912,
        1740,
        136,
        112,
        34,
        &DARK,
        "Shift",
        26,
    );
    kit::row(
        canvas,
        &mut keys,
        1910,
        144,
        1424,
        108,
        34,
        &DARK,
        &["Z", "X", "C", "V", "B", "N", "M"],
        &kit::ROW_ZXCV,
        38,
    );
    for (label, code, x, width) in [
        ("空格", BbkKey::Space, 1530, 180),
        ("输入法", BbkKey::Input, 1726, 180),
        ("中英符", BbkKey::Zy, 1905, 150),
    ] {
        kit::key(
            canvas, &mut keys, code, x, 1910, width, 108, 34, &DARK, label, 26,
        );
    }

    // Dark green command row.
    kit::row(
        canvas,
        &mut keys,
        2041,
        196,
        1964,
        84,
        42,
        &PILL,
        &[
            "目录", "双解", "十万", "四级", "六级", "考研", "口语", "下载",
        ],
        &[
            BbkKey::HomeMenu,
            BbkKey::Dlg,
            BbkKey::EcSw,
            BbkKey::EcSj,
            BbkKey::Ce,
            BbkKey::Help,
            BbkKey::Spk,
            BbkKey::Download,
        ],
        28,
    );

    // Bottom: wordmark, Exit/Enter, navigation oval and page keys.
    for (x, y, width) in [(160, 2216, 110), (150, 2244, 120), (160, 2272, 110)] {
        canvas.rounded(
            Rect {
                x,
                y,
                width,
                height: 16,
            },
            8,
            BRAND,
        );
    }
    canvas.rounded(
        Rect {
            x: 150,
            y: 2216,
            width: 18,
            height: 72,
        },
        9,
        BRAND,
    );
    kit::text(canvas, "E-DICTIONARY", 490, 2252, 44, BRAND);
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Exit,
        783,
        2264,
        134,
        120,
        -1,
        &SILVER,
        "Exit",
        30,
    );
    kit::key(
        canvas,
        &mut keys,
        BbkKey::Enter,
        1050,
        2264,
        280,
        120,
        -1,
        &SILVER,
        "Enter",
        34,
    );

    canvas.ellipse_ring(1500, 2280, 244, 140, 6, SILVER_EDGE);
    canvas.ellipse_vgrad(1500, 2280, 238, 134, SILVER_TOP, SILVER_BOTTOM);
    canvas.ellipse_ring(1500, 2280, 214, 110, 3, 0x00B4_B1B6);
    canvas.text_centered("修改", 1500, 2200, 36, 0x002A_2C32);
    canvas.text_centered("删除", 1366, 2280, 36, 0x002A_2C32);
    canvas.text_centered("插入", 1634, 2280, 36, 0x002A_2C32);
    canvas.text_centered("查找", 1500, 2362, 36, 0x002A_2C32);
    canvas.triangle(1500, 2146, 16, (0, -1), 0x002A_2C32);
    canvas.triangle(1318, 2280, 16, (-1, 0), 0x002A_2C32);
    canvas.triangle(1682, 2280, 16, (1, 0), 0x002A_2C32);
    canvas.triangle(1500, 2410, 14, (0, 1), 0x002A_2C32);
    add_key(&mut keys, BbkKey::Modify, 1500, 2180, 130, 70);
    add_key(&mut keys, BbkKey::Del, 1366, 2280, 110, 90);
    add_key(&mut keys, BbkKey::Insert, 1634, 2280, 110, 90);
    add_key(&mut keys, BbkKey::Search, 1500, 2374, 130, 70);

    for (code, center_y) in [(BbkKey::PgUp, 2200), (BbkKey::PgDn, 2366)] {
        kit::key(
            canvas, &mut keys, code, 1890, center_y, 160, 100, 26, &SILVER, "", 24,
        );
        let direction = if center_y == 2200 { -1 } else { 1 };
        for offset in [0, 18] {
            canvas.triangle(
                1890,
                center_y - 9 + offset * direction,
                18,
                (0, direction),
                0x002A_2C32,
            );
        }
    }
    canvas.rounded(
        Rect {
            x: 960,
            y: 2412,
            width: 160,
            height: 44,
        },
        20,
        SLOT,
    );
    keys
}
