//! Code-drawn A4980 shell.
//!
//! Every visual element is produced from raster primitives and pre-rasterized
//! glyphs. Coordinates are expressed in the 1297x1212 source space of the
//! reference photograph and were measured from it.

use bbkemu_core::input::BbkKey;
use image::{imageops::FilterType, ImageBuffer, Rgb};

use super::{KeyRegion, Rect, SOURCE_HEIGHT, SOURCE_WIDTH};

mod font;

const WINDOW_BACKGROUND: u32 = 0xF0F0F0;
const WHITE: u32 = 0xFFFFFF;
const BLACK: u32 = 0x1A1A1A;
const BODY_TOP: u32 = 0xFAFBFD;
const BODY_BOTTOM: u32 = 0xDDE2E9;
const PANEL_BORDER: u32 = 0xC9CFD8;
const KEY_FACE_TOP: u32 = 0xFDFCF2;
const KEY_FACE_BOTTOM: u32 = 0xE4E3D6;
const KEY_BORDER: u32 = 0xAEb0A8;
const PURPLE_TOP: u32 = 0x6E6A8F;
const PURPLE_BOTTOM: u32 = 0x3E3B5A;
const LCD_BEZEL: u32 = 0x8E9E85;

const SZ_TAG: u8 = 14;
const SZ_NUM: u8 = 24;
const SZ_KEY: u8 = 24;
const SZ_BRAND: u8 = 40;
const SZ_MODEL: u8 = 32;
const SZ_SIDE: u8 = 20;

#[derive(Clone, Copy)]
struct Style {
    face_top: u32,
    face_bottom: u32,
    border: u32,
}

const BEIGE: Style = Style {
    face_top: KEY_FACE_TOP,
    face_bottom: KEY_FACE_BOTTOM,
    border: KEY_BORDER,
};
const PURPLE: Style = Style {
    face_top: PURPLE_TOP,
    face_bottom: PURPLE_BOTTOM,
    border: 0x2E2B45,
};

fn mix(first: u32, second: u32, first_weight: u32, second_weight: u32) -> u32 {
    let total = first_weight + second_weight;
    let channel = |shift: u32| {
        (((first >> shift) & 0xFFu32) * first_weight
            + ((second >> shift) & 0xFFu32) * second_weight)
            / total
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

fn text_width(text: &str, size: u8) -> i32 {
    let mut width = 0;
    let count = text.chars().count();
    for (index, ch) in text.chars().enumerate() {
        match font::glyph(ch, size) {
            Some(glyph) => {
                if index + 1 == count {
                    width += glyph.x_offset + glyph.width as i32;
                } else {
                    width += glyph.advance;
                }
            }
            None => width += size as i32 / 2,
        }
    }
    width
}

pub(super) struct Canvas {
    pixels: Vec<u32>,
}

impl Canvas {
    pub(super) fn new() -> Self {
        Self {
            pixels: vec![WINDOW_BACKGROUND; SOURCE_WIDTH * SOURCE_HEIGHT],
        }
    }

    fn rounded_rect(&mut self, rect: Rect, radius: usize, color: u32) {
        self.paint_rounded_rect(rect, radius, |_| color);
    }

    fn gradient_rounded_rect(&mut self, rect: Rect, radius: usize, top: u32, bottom: u32) {
        let span = rect.height.max(1).saturating_sub(1);
        self.paint_rounded_rect(rect, radius, |row| {
            let weight = row.min(span);
            mix(top, bottom, (span - weight) as u32, weight as u32)
        });
    }

    fn paint_rounded_rect(&mut self, rect: Rect, radius: usize, color: impl Fn(usize) -> u32) {
        let x1 = (rect.x + rect.width).min(SOURCE_WIDTH);
        let y1 = (rect.y + rect.height).min(SOURCE_HEIGHT);
        let radius = radius.min(rect.width / 2).min(rect.height / 2);
        for y in rect.y.min(SOURCE_HEIGHT)..y1 {
            let color = color(y.saturating_sub(rect.y));
            for x in rect.x.min(SOURCE_WIDTH)..x1 {
                let dx = if x < rect.x + radius {
                    rect.x + radius - x
                } else {
                    x.saturating_sub(rect.x + rect.width - radius - 1)
                };
                let dy = if y < rect.y + radius {
                    rect.y + radius - y
                } else {
                    y.saturating_sub(rect.y + rect.height - radius - 1)
                };
                if dx == 0 || dy == 0 || dx * dx + dy * dy <= radius * radius {
                    self.pixels[y * SOURCE_WIDTH + x] = color;
                }
            }
        }
    }

    fn circle(&mut self, center_x: usize, center_y: usize, radius: usize, color: u32) {
        let rect = Rect::centered(center_x, center_y, radius * 2 + 1, radius * 2 + 1);
        for y in rect.y..(rect.y + rect.height).min(SOURCE_HEIGHT) {
            for x in rect.x..(rect.x + rect.width).min(SOURCE_WIDTH) {
                let dx = x as isize - center_x as isize;
                let dy = y as isize - center_y as isize;
                if dx * dx + dy * dy <= (radius * radius) as isize {
                    self.pixels[y * SOURCE_WIDTH + x] = color;
                }
            }
        }
    }

    fn triangle(
        &mut self,
        center_x: usize,
        center_y: usize,
        radius: usize,
        direction: (isize, isize),
        color: u32,
    ) {
        let cx = center_x as isize;
        let cy = center_y as isize;
        let r = radius as isize;
        let perpendicular = (-direction.1, direction.0);
        let tip = (cx + direction.0 * r, cy + direction.1 * r);
        let base = (cx - direction.0 * r, cy - direction.1 * r);
        let points = [
            tip,
            (base.0 + perpendicular.0 * r, base.1 + perpendicular.1 * r),
            (base.0 - perpendicular.0 * r, base.1 - perpendicular.1 * r),
        ];
        for y in (cy - r).max(0)..=(cy + r).min(SOURCE_HEIGHT as isize - 1) {
            for x in (cx - r).max(0)..=(cx + r).min(SOURCE_WIDTH as isize - 1) {
                let edge = |first: (isize, isize), second: (isize, isize)| {
                    (x - second.0) * (first.1 - second.1) - (first.0 - second.0) * (y - second.1)
                };
                let signs = [
                    edge(points[0], points[1]),
                    edge(points[1], points[2]),
                    edge(points[2], points[0]),
                ];
                if signs.iter().all(|sign| *sign >= 0) || signs.iter().all(|sign| *sign <= 0) {
                    self.pixels[y as usize * SOURCE_WIDTH + x as usize] = color;
                }
            }
        }
    }

    fn draw_text(&mut self, text: &str, x: i32, baseline_y: i32, size: u8, color: u32) {
        let mut pen = x;
        for ch in text.chars() {
            match font::glyph(ch, size) {
                Some(glyph) => {
                    self.draw_glyph(
                        glyph,
                        pen + glyph.x_offset,
                        baseline_y + glyph.y_offset,
                        color,
                    );
                    pen += glyph.advance;
                }
                None => pen += size as i32 / 2,
            }
        }
    }

    fn text_centered(
        &mut self,
        text: &str,
        center_x: usize,
        center_y: usize,
        size: u8,
        color: u32,
    ) {
        let width = text_width(text, size);
        let Some(top) = text
            .chars()
            .filter_map(|ch| font::glyph(ch, size))
            .map(|glyph| glyph.y_offset)
            .min()
        else {
            return;
        };
        let bottom = text
            .chars()
            .filter_map(|ch| font::glyph(ch, size))
            .map(|glyph| glyph.y_offset + glyph.height as i32)
            .max()
            .unwrap_or(0);
        self.draw_text(
            text,
            center_x as i32 - width / 2,
            center_y as i32 - (top + bottom) / 2,
            size,
            color,
        );
    }

    fn draw_glyph(&mut self, glyph: &font::Glyph, x: i32, y: i32, color: u32) {
        for row in 0..glyph.height {
            let pixel_y = y + row as i32;
            if pixel_y < 0 || pixel_y >= SOURCE_HEIGHT as i32 {
                continue;
            }
            for column in 0..glyph.width {
                let alpha = glyph.alpha[row * glyph.width + column] as u32;
                if alpha == 0 {
                    continue;
                }
                let pixel_x = x + column as i32;
                if pixel_x < 0 || pixel_x >= SOURCE_WIDTH as i32 {
                    continue;
                }
                let index = pixel_y as usize * SOURCE_WIDTH + pixel_x as usize;
                let background = self.pixels[index];
                self.pixels[index] = mix(color, background, alpha, 255 - alpha);
            }
        }
    }

    pub(super) fn resize(self, width: usize, height: usize) -> Vec<u32> {
        let mut raw = Vec::with_capacity(self.pixels.len() * 3);
        for color in self.pixels {
            raw.push(((color >> 16) & 0xFF) as u8);
            raw.push(((color >> 8) & 0xFF) as u8);
            raw.push((color & 0xFF) as u8);
        }
        let source: ImageBuffer<Rgb<u8>, Vec<u8>> =
            ImageBuffer::from_raw(SOURCE_WIDTH as u32, SOURCE_HEIGHT as u32, raw)
                .expect("code skin buffer dimensions must match");
        let resized =
            image::imageops::resize(&source, width as u32, height as u32, FilterType::Lanczos3);
        resized
            .pixels()
            .map(|pixel| {
                let [r, g, b] = pixel.0;
                ((r as u32) << 16) | ((g as u32) << 8) | b as u32
            })
            .collect()
    }
}

/// Draw the whole A4980 device. Returns the clickable key regions.
pub(super) fn draw_a4980(canvas: &mut Canvas, screen: Rect) -> Vec<KeyRegion> {
    draw_body(canvas, screen);
    draw_branding(canvas);
    draw_speaker(canvas);
    let mut keys = Vec::new();
    draw_keyboard(canvas, &mut keys);
    keys
}

fn draw_body(canvas: &mut Canvas, screen: Rect) {
    // Main shell: a tall rounded slab with a subtle vertical gradient.
    canvas.gradient_rounded_rect(
        Rect {
            x: 44,
            y: 36,
            width: 1210,
            height: 1146,
        },
        60,
        BODY_TOP,
        BODY_BOTTOM,
    );
    // Upper half (display cover) and lower half (keyboard deck) seam.
    canvas.rounded_rect(
        Rect {
            x: 48,
            y: 620,
            width: 1202,
            height: 22,
        },
        10,
        mix(BODY_BOTTOM, 0x9AA2AD, 3, 1),
    );
    canvas.gradient_rounded_rect(
        Rect {
            x: 60,
            y: 642,
            width: 1178,
            height: 540,
        },
        34,
        0xF7F9FC,
        0xE3E7EE,
    );

    // Screen bezel and recessed LCD frame.
    canvas.rounded_rect(
        Rect {
            x: 148,
            y: 158,
            width: 830,
            height: 386,
        },
        24,
        WHITE,
    );
    canvas.rounded_rect(
        Rect {
            x: 148,
            y: 158,
            width: 830,
            height: 386,
        },
        24,
        PANEL_BORDER,
    );
    canvas.rounded_rect(
        Rect {
            x: 152,
            y: 162,
            width: 822,
            height: 378,
        },
        20,
        WHITE,
    );
    canvas.rounded_rect(
        Rect {
            x: screen.x - 6,
            y: screen.y - 6,
            width: screen.width + 12,
            height: screen.height + 12,
        },
        6,
        LCD_BEZEL,
    );
    canvas.rounded_rect(screen, 2, 0x708474);

    // Shortcut numerals printed beneath the LCD.
    for index in 1..=10u32 {
        canvas.text_centered(
            &index.to_string(),
            220 + (index as usize - 1) * 67,
            541,
            SZ_TAG,
            BLACK,
        );
    }
}

fn draw_branding(canvas: &mut Canvas) {
    canvas.text_centered("步步高", 258, 130, SZ_BRAND, 0x1B4C9B);
    canvas.text_centered("朗文4980", 500, 132, SZ_MODEL, 0xB02020);

    // "释义 / 例句 / ..." silk-screen printed vertically beside the LCD.
    let rows = [
        "释", "义", "例", "句", "例", "证", "反", "义", "片", "语", "用", "法", "句", "型",
    ];
    let columns = [910, 951];
    for (index, text) in rows.iter().enumerate() {
        let column = if index % 2 == 0 {
            columns[0]
        } else {
            columns[1]
        };
        canvas.text_centered(text, column, 213 + (index / 2) * 48, SZ_SIDE, 0x2A2A2A);
    }
}

fn draw_speaker(canvas: &mut Canvas) {
    // Staggered speaker perforations, mirroring the reference photo.
    for row in 0..6 {
        let count = if row % 2 == 0 { 3 } else { 2 };
        for column in 0..count {
            let x = 1050 + column * 62 + if row % 2 == 0 { 0 } else { 31 };
            let y = 190 + row * 46;
            canvas.circle(x, y, 13, 0x2E3238);
            canvas.circle(x, y - 2, 9, 0x4A4E55);
        }
    }
    // Simplified "inside" badge beneath the speaker grill.
    canvas.rounded_rect(
        Rect {
            x: 1000,
            y: 470,
            width: 178,
            height: 96,
        },
        28,
        0xEDF0F6,
    );
    canvas.rounded_rect(
        Rect {
            x: 1006,
            y: 476,
            width: 166,
            height: 84,
        },
        24,
        0x2D3B72,
    );
    canvas.text_centered("inside", 1089, 518, SZ_TAG, WHITE);
}

fn styled_button(canvas: &mut Canvas, rect: Rect, style: Style) -> Rect {
    let border = Rect {
        x: rect.x.saturating_sub(3),
        y: rect.y.saturating_sub(3),
        width: rect.width + 6,
        height: rect.height + 6,
    };
    let radius = border.height / 2;
    canvas.rounded_rect(border, radius, style.border);
    let face = Rect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    };
    canvas.gradient_rounded_rect(face, rect.height / 2, style.face_top, style.face_bottom);
    face
}

fn add_key(
    keys: &mut Vec<KeyRegion>,
    key: BbkKey,
    center_x: usize,
    center_y: usize,
    width: usize,
    height: usize,
) {
    keys.push(KeyRegion {
        key,
        rect: Rect::centered(center_x, center_y, width, height),
    });
}

fn draw_keyboard(canvas: &mut Canvas, keys: &mut Vec<KeyRegion>) {
    // Top function row (colored capsules), measured x centers 259..989 @ y=705.
    let functions: [(BbkKey, &str, u32); 8] = [
        (BbkKey::OnOff, "开关", 0xD94047),
        (BbkKey::HomeMenu, "目录", 0x2E9B62),
        (BbkKey::EcSj, "双解", 0x2E9B62),
        (BbkKey::EcSw, "听力", 0x2E9B62),
        (BbkKey::Ce, "汉语", 0xDCA26B),
        (BbkKey::Dlg, "英语", 0xDCA26B),
        (BbkKey::Download, "下查", 0xB98C70),
        (BbkKey::Spk, "上查", 0xB98C70),
    ];
    for (index, (key, label, color)) in functions.iter().enumerate() {
        let center = 259 + index * 104;
        let rect = Rect::centered(center, 705, 76, 54);
        let border = Rect {
            x: rect.x.saturating_sub(3),
            y: rect.y.saturating_sub(3),
            width: rect.width + 6,
            height: rect.height + 6,
        };
        canvas.rounded_rect(border, border.height / 2, mix(*color, BLACK, 2, 1));
        canvas.gradient_rounded_rect(
            rect,
            rect.height / 2,
            mix(*color, WHITE, 3, 1),
            mix(*color, BLACK, 5, 1),
        );
        canvas.text_centered(label, center, 705, SZ_TAG, WHITE);
        add_key(keys, *key, center, 705, 76, 54);
    }

    // Number row: 1..9 and 0 at the far right.
    let digits: [(BbkKey, &str); 10] = [
        (BbkKey::Key1, "1"),
        (BbkKey::Key2, "2"),
        (BbkKey::Key3, "3"),
        (BbkKey::Key4, "4"),
        (BbkKey::Key5, "5"),
        (BbkKey::Key6, "6"),
        (BbkKey::Key7, "7"),
        (BbkKey::Key8, "8"),
        (BbkKey::Key9, "9"),
        (BbkKey::Key0, "0"),
    ];
    for (index, (key, label)) in digits.iter().enumerate() {
        let center = if index == 9 { 1130 } else { 130 + index * 100 };
        let rect = styled_button(canvas, Rect::centered(center, 810, 68, 56), BEIGE);
        canvas.text_centered(label, center, 810, SZ_NUM, BLACK);
        add_key(keys, *key, center, 810, rect.width, rect.height);
    }

    // QWERTY row.
    let qwerty: [(BbkKey, &str); 10] = [
        (BbkKey::Q, "Q"),
        (BbkKey::W, "W"),
        (BbkKey::E, "E"),
        (BbkKey::R, "R"),
        (BbkKey::T, "T"),
        (BbkKey::Y, "Y"),
        (BbkKey::U, "U"),
        (BbkKey::I, "I"),
        (BbkKey::O, "O"),
        (BbkKey::P, "P"),
    ];
    for (index, (key, label)) in qwerty.iter().enumerate() {
        let center = 130 + index * 100;
        let rect = styled_button(canvas, Rect::centered(center, 875, 68, 52), BEIGE);
        canvas.text_centered(label, center, 873, SZ_KEY, BLACK);
        add_key(keys, *key, center, 875, rect.width, rect.height);
    }

    // Home row.
    let home: [(BbkKey, &str); 9] = [
        (BbkKey::A, "A"),
        (BbkKey::S, "S"),
        (BbkKey::D, "D"),
        (BbkKey::F, "F"),
        (BbkKey::G, "G"),
        (BbkKey::H, "H"),
        (BbkKey::J, "J"),
        (BbkKey::K, "K"),
        (BbkKey::L, "L"),
    ];
    for (index, (key, label)) in home.iter().enumerate() {
        let center = 130 + index * 100;
        let rect = styled_button(canvas, Rect::centered(center, 950, 68, 52), BEIGE);
        canvas.text_centered(label, center, 948, SZ_KEY, BLACK);
        add_key(keys, *key, center, 950, rect.width, rect.height);
    }

    // Bottom letter row.
    let bottom: [(BbkKey, &str); 7] = [
        (BbkKey::Z, "Z"),
        (BbkKey::X, "X"),
        (BbkKey::C, "C"),
        (BbkKey::V, "V"),
        (BbkKey::B, "B"),
        (BbkKey::N, "N"),
        (BbkKey::M, "M"),
    ];
    for (index, (key, label)) in bottom.iter().enumerate() {
        let center = 130 + index * 100;
        let rect = styled_button(canvas, Rect::centered(center, 1025, 68, 52), BEIGE);
        canvas.text_centered(label, center, 1023, SZ_KEY, BLACK);
        add_key(keys, *key, center, 1025, rect.width, rect.height);
    }

    // Bottom purple function row: 中英切, 输入法, 辅助, 查找, 插入, 修改, 删除, 输入.
    let purple: [(BbkKey, &str); 8] = [
        (BbkKey::Zy, "中英切"),
        (BbkKey::Input, "输入法"),
        (BbkKey::Help, "辅助"),
        (BbkKey::Search, "查找"),
        (BbkKey::Insert, "插入"),
        (BbkKey::Modify, "修改"),
        (BbkKey::Del, "删除"),
        (BbkKey::Enter, "输入"),
    ];
    for (index, (key, label)) in purple.iter().enumerate() {
        let center = if index == 7 { 920 } else { 130 + index * 100 };
        let width = if index == 7 { 170 } else { 86 };
        let rect = styled_button(canvas, Rect::centered(center, 1100, width, 52), PURPLE);
        canvas.text_centered(label, center, 1100, SZ_TAG, WHITE);
        add_key(keys, *key, center, 1100, rect.width, rect.height);
    }

    // Six navigation keys on the right: Up/PgUp, Left/Right, Down/PgDn.
    let arrows: [(BbkKey, (isize, isize), usize, usize); 6] = [
        (BbkKey::Up, (0, -1), 1044, 960),
        (BbkKey::PgUp, (0, -1), 1150, 960),
        (BbkKey::Left, (-1, 0), 990, 1020),
        (BbkKey::Right, (1, 0), 1100, 1020),
        (BbkKey::Down, (0, 1), 1044, 1080),
        (BbkKey::PgDn, (1, 0), 1150, 1080),
    ];
    for (key, direction, x, y) in arrows {
        let rect = Rect::centered(x, y, 62, 62);
        canvas.gradient_rounded_rect(rect, 30, PURPLE_TOP, PURPLE_BOTTOM);
        canvas.circle(x, y, 28, mix(PURPLE_TOP, BLACK, 3, 1));
        canvas.triangle(x, y, 17, direction, WHITE);
        add_key(keys, key, x, y, 62, 62);
    }

    // RESET pinhole above the 0 key.
    canvas.circle(1130, 755, 12, 0x8A8F98);
    canvas.circle(1130, 755, 6, 0x4A4E55);
}
