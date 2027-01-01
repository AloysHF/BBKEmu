//! BBK model definitions

/// BBK electronic dictionary model configuration
pub struct BbkModel {
    /// Stable lowercase id (e.g., "4980") used for firmware directories,
    /// core options and command-line arguments.
    pub id: &'static str,
    /// Model name (e.g., "A4980", "A4988")
    pub name: &'static str,
    /// LCD width in pixels
    pub lcd_width: u16,
    /// LCD height in pixels
    pub lcd_height: u16,
    /// Model identifier (bank_sys_d value)
    /// 0x0EA8 = A4980 or 5980, 0x0E88 = A4988
    pub bank_sys_d: u16,
    /// CPU entry point after OS init
    pub entry_point: u16,
    /// Paint colours for the panel, lightest first: index 0 is the unpowered
    /// paper of the reflective LCD and the last used entry is the ink. The
    /// A-series drives two shades and leaves the rest unused; the 7980 drives
    /// all four. Frontends share this table so the glass in the shell and the
    /// LCD-only view are the same colour.
    pub panel_shades: [u32; 4],
}

/// BBK A4980 model
pub const MODEL_4980: BbkModel = BbkModel {
    id: "4980",
    name: "A4980",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0x0EA8,
    entry_point: 0x350,
    // Sampled from the unpowered glass in res/4980.png: ~#8A988D.
    panel_shades: [0x008A_988D, 0x0010_1410, 0, 0],
};

/// BBK A4988 model
pub const MODEL_4988: BbkModel = BbkModel {
    id: "4988",
    name: "A4988",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0x0E88,
    entry_point: 0x350,
    // Sampled from the unpowered glass in res/4988.png.
    panel_shades: [0x0073_897C, 0x0014_1814, 0, 0],
};

/// BBK 7980 model. It is a different machine from the A-series: no
/// `bank_sys_d`, a 240x120 four-shade panel and a reset vector instead of an
/// entry point, so the board fields are left at zero and only the id, name and
/// panel size are meaningful here.
pub const MODEL_7980: BbkModel = BbkModel {
    id: "7980",
    name: "7980",
    lcd_width: 240,
    lcd_height: 120,
    bank_sys_d: 0,
    entry_point: 0,
    // Four grey steps measured on the reference panel: paper, light, mid, ink.
    panel_shades: [0x00D8_E4DC, 0x00A9_BCB2, 0x005E_766C, 0x0012_1613],
};

/// BBK 外语通 9588. Like the 7980 it is not an A-series board: an Ingenic
/// JZ4740 runs its own firmware from NAND and drives a 240x320 direct-colour
/// panel, so only the id, name and panel size mean anything here.
pub const MODEL_9588: BbkModel = BbkModel {
    id: "9588",
    name: "9588",
    lcd_width: 240,
    lcd_height: 320,
    bank_sys_d: 0,
    entry_point: 0,
    // A colour panel has no shade palette; the entries stay empty.
    panel_shades: [0; 4],
};

/// BBK 外语通 9388. It shares the JZ47x0 NAND-booting board with the 9588
/// (same CPU family, U-Boot chain and 240x320 direct-colour panel), so like
/// the 9588 only the id, name and panel size are meaningful here. The board
/// itself is selected through `Machine::new_9388`.
pub const MODEL_9388: BbkModel = BbkModel {
    id: "9388",
    name: "9388",
    lcd_width: 240,
    lcd_height: 320,
    bank_sys_d: 0,
    entry_point: 0,
    // A colour panel has no shade palette; the entries stay empty.
    panel_shades: [0; 4],
};

/// BBK 3288. A monochrome flip-top dictionary. Its board is not wired up yet,
/// so only the id, name and panel size are meaningful; the panel size is
/// inferred from the reference art (159x96 like the A-series).
pub const MODEL_3288: BbkModel = BbkModel {
    id: "3288",
    name: "3288",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/3288.png.
    panel_shades: [0x006A_7869, 0x0010_1410, 0, 0],
};

/// BBK 3289. A monochrome flip-top dictionary. Its board is not wired up yet,
/// so only the id, name and panel size are meaningful; the panel size is
/// inferred from the reference art (159x96 like the A-series).
pub const MODEL_3289: BbkModel = BbkModel {
    id: "3289",
    name: "3289",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/3289.png.
    panel_shades: [0x006f_807a, 0x0010_1410, 0, 0],
};

/// BBK 3680. A monochrome flip-top dictionary. Its board is not wired up yet,
/// so only the id, name and panel size are meaningful; the panel size is
/// inferred from the reference art (159x96 like the A-series).
pub const MODEL_3680: BbkModel = BbkModel {
    id: "3680",
    name: "3680",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/3680.png.
    panel_shades: [0x006d_726f, 0x0010_1410, 0, 0],
};

/// BBK 3980. A monochrome flip-top dictionary. Its board is not wired up yet,
/// so only the id, name and panel size are meaningful; the panel size is
/// inferred from the reference art (159x96 like the A-series).
pub const MODEL_3980: BbkModel = BbkModel {
    id: "3980",
    name: "3980",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/3980.png.
    panel_shades: [0x006f_796b, 0x0010_1410, 0, 0],
};

/// BBK 3988. A monochrome flip-top dictionary. Its board is not wired up yet,
/// so only the id, name and panel size are meaningful; the panel size is
/// inferred from the reference art (159x96 like the A-series).
pub const MODEL_3988: BbkModel = BbkModel {
    id: "3988",
    name: "3988",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/3988.png.
    panel_shades: [0x0065_7167, 0x0010_1410, 0, 0],
};

/// BBK 4668. A monochrome flip-top dictionary. Its board is not wired up yet,
/// so only the id, name and panel size are meaningful; the panel size is
/// inferred from the reference art (159x96 like the A-series).
pub const MODEL_4668: BbkModel = BbkModel {
    id: "4668",
    name: "4668",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/4668.png.
    panel_shades: [0x0060_6963, 0x0010_1410, 0, 0],
};

/// BBK 4680. A monochrome flip-top dictionary. Its board is not wired up yet,
/// so only the id, name and panel size are meaningful; the panel size is
/// inferred from the reference art (159x96 like the A-series).
pub const MODEL_4680: BbkModel = BbkModel {
    id: "4680",
    name: "4680",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/4680.png.
    panel_shades: [0x006F_7667, 0x0010_1410, 0, 0],
};

/// BBK 5980 shares bank D with the A4980 and adds a banked dictionary ROM.
pub const MODEL_5980: BbkModel = BbkModel {
    id: "5980",
    name: "5980",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0x0EA8,
    entry_point: 0x350,
    // Sampled from the unpowered glass in res/5980.png.
    panel_shades: [0x0097_A394, 0x0010_1410, 0, 0],
};

/// BBK 5988. A monochrome flip-top dictionary. Its board is not wired up yet,
/// so only the id, name and panel size are meaningful; the panel size is
/// inferred from the reference art (159x96 like the A-series).
pub const MODEL_5988: BbkModel = BbkModel {
    id: "5988",
    name: "5988",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/5988.png.
    panel_shades: [0x0090_A09A, 0x0010_1410, 0, 0],
};

/// BBK 6980. A monochrome flip-top dictionary. Its board is not wired up yet,
/// so only the id, name and panel size are meaningful; the panel size is
/// inferred from the reference art (159x96 like the A-series).
pub const MODEL_6980: BbkModel = BbkModel {
    id: "6980",
    name: "6980",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/6980.png.
    panel_shades: [0x005C_655B, 0x0010_1410, 0, 0],
};

/// BBK BA717. A monochrome flip-top dictionary with a measured shell and no
/// emulated board; only the id, name, panel size and glass shade are used.
pub const MODEL_717: BbkModel = BbkModel {
    id: "717",
    name: "BA717",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/717.png.
    panel_shades: [0x003E_4E43, 0x0010_1410, 0, 0],
};

/// BBK BA739. A blue-rimmed monochrome flip-top dictionary with a measured
/// shell and no emulated board.
pub const MODEL_739: BbkModel = BbkModel {
    id: "739",
    name: "BA739",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/739.png.
    panel_shades: [0x00A5_B9B1, 0x0010_1410, 0, 0],
};

/// BBK BA757. A yellow monochrome flip-top dictionary with a measured shell
/// and no emulated board.
pub const MODEL_757: BbkModel = BbkModel {
    id: "757",
    name: "BA757",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/757.png.
    panel_shades: [0x0091_A191, 0x0010_1410, 0, 0],
};

/// BBK BA758. A shell-only dictionary with a measured shell and no emulated board.
pub const MODEL_758: BbkModel = BbkModel {
    id: "758",
    name: "BA758",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/758.png.
    panel_shades: [0x00A2_B4AD, 0x0010_1410, 0, 0],
};

/// BBK BA759. A shell-only dictionary with a measured shell and no emulated board.
pub const MODEL_759: BbkModel = BbkModel {
    id: "759",
    name: "BA759",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/759.png.
    panel_shades: [0x00A2_AD9D, 0x0010_1410, 0, 0],
};

/// BBK BA767. A shell-only dictionary with a measured shell and no emulated board.
pub const MODEL_767: BbkModel = BbkModel {
    id: "767",
    name: "BA767",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/767.png.
    panel_shades: [0x0087_988E, 0x0010_1410, 0, 0],
};

/// BBK BA768. A shell-only dictionary with a measured shell and no emulated board.
pub const MODEL_768: BbkModel = BbkModel {
    id: "768",
    name: "BA768",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/768.png.
    panel_shades: [0x0085_948E, 0x0010_1410, 0, 0],
};

/// BBK BA777. A shell-only dictionary with a measured shell and no emulated board.
pub const MODEL_777: BbkModel = BbkModel {
    id: "777",
    name: "BA777",
    lcd_width: 159,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/777.png.
    panel_shades: [0x0096_A59E, 0x0010_1410, 0, 0],
};

/// BBK 6988 with a landscape four-shade panel.
pub const MODEL_6988: BbkModel = BbkModel {
    id: "6988",
    name: "6988",
    lcd_width: 240,
    lcd_height: 160,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/6988.png.
    panel_shades: [0x006D_7864, 0x0010_1410, 0, 0],
};

/// BBK 9188 with a four-shade landscape display.
pub const MODEL_9188: BbkModel = BbkModel {
    id: "9188",
    name: "9188",
    lcd_width: 320,
    lcd_height: 240,
    bank_sys_d: 0,
    entry_point: 0,
    panel_shades: [0x0094_A29C, 0x0068_756F, 0x003C_4540, 0x0010_1410],
};

/// BBK 9288 with a landscape S1C33 LCD controller.
pub const MODEL_9288: BbkModel = BbkModel {
    id: "9288",
    name: "9288",
    lcd_width: 320,
    lcd_height: 240,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/9288.png.
    panel_shades: [0x0088_9E95, 0x0010_1410, 0, 0],
};

/// BBK 9688 with a portrait RGB565 touch panel.
pub const MODEL_9688: BbkModel = BbkModel {
    id: "9688",
    name: "9688",
    lcd_width: 240,
    lcd_height: 320,
    bank_sys_d: 0,
    entry_point: 0,
    // A colour panel has no shade palette; the entries stay empty.
    panel_shades: [0; 4],
};

/// BBK T800 point-reading pen. An Ingenic XBurst (MIPS32) board running its
/// own RTOS kernel from a linked binary, with a 240x320 portrait panel, a
/// PCA9555 I2C keypad expander and an electromagnetic point board.
pub const MODEL_T800: BbkModel = BbkModel {
    id: "T800",
    name: "T800",
    lcd_width: 240,
    lcd_height: 320,
    bank_sys_d: 0,
    entry_point: 0,
    panel_shades: [0; 4],
};

/// BBK T900 point-reading pen. Same XBurst family and RTOS as the T800 but a
/// 320x240 landscape panel, a 74HC595-driven key matrix and the ICDC codec.
pub const MODEL_T900: BbkModel = BbkModel {
    id: "T900",
    name: "T900",
    lcd_width: 320,
    lcd_height: 240,
    bank_sys_d: 0,
    entry_point: 0,
    panel_shades: [0; 4],
};

/// BBK 9288T with a 240 by 160 landscape panel.
pub const MODEL_9288T: BbkModel = BbkModel {
    id: "9288T",
    name: "9288T",
    lcd_width: 240,
    lcd_height: 160,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/9288T.png.
    panel_shades: [0x0080_9696, 0x0010_1410, 0, 0],
};

/// BBK 9288S with a portrait grayscale touch panel.
pub const MODEL_9288S: BbkModel = BbkModel {
    id: "9288S",
    name: "9288S",
    lcd_width: 160,
    lcd_height: 240,
    bank_sys_d: 0,
    entry_point: 0,
    // A colour panel has no shade palette; the entries stay empty.
    panel_shades: [0; 4],
};

/// BBK 下载王 A100. A monochrome flip-top dictionary with a 160x96 panel
/// and a QWERTY/calculator keyboard. Its board runs its own firmware from a
/// program ROM, a flash chip and an initial RAM image.
pub const MODEL_A100: BbkModel = BbkModel {
    id: "A100",
    name: "A100",
    lcd_width: 160,
    lcd_height: 96,
    bank_sys_d: 0,
    entry_point: 0,
    // Sampled from the unpowered glass in res/A100.png.
    panel_shades: [0x0079_887E, 0x0010_1410, 0, 0],
};

impl BbkModel {
    /// Models with a measured shell but no emulated board. The standalone
    /// frontend runs these as previews: the shell plus the unsupported-model
    /// notice instead of a live LCD.
    pub fn is_preview_model(&self) -> bool {
        matches!(
            self.id,
            "3288"
                | "3289"
                | "3680"
                | "3980"
                | "3988"
                | "4668"
                | "4680"
                | "5988"
                | "6980"
                | "717"
                | "739"
                | "757"
                | "758"
                | "759"
                | "767"
                | "768"
                | "777"
        )
    }

    pub fn has_touch(&self) -> bool {
        matches!(self.id, "9288S" | "9588" | "9688" | "T800" | "T900")
    }

    /// Point-reading pens: XBurst RTOS boards driven from a firmware folder.
    pub fn is_pointread(&self) -> bool {
        matches!(self.id, "T800" | "T900")
    }

    pub fn is_s1c33(&self) -> bool {
        matches!(self.id, "6988" | "9288" | "9288S" | "9288T")
    }
}

/// Look up a model by its stable id. Names are matched byte-for-byte; the
/// same lowercase ids name the model folders below the system directory.
pub fn from_id(id: &str) -> Option<&'static BbkModel> {
    match id {
        "A100" | "a100" => Some(&MODEL_A100),
        "4980" => Some(&MODEL_4980),
        "4988" => Some(&MODEL_4988),
        "7980" => Some(&MODEL_7980),
        "9588" => Some(&MODEL_9588),
        "9388" => Some(&MODEL_9388),
        "3288" => Some(&MODEL_3288),
        "3289" => Some(&MODEL_3289),
        "3680" => Some(&MODEL_3680),
        "3980" => Some(&MODEL_3980),
        "3988" => Some(&MODEL_3988),
        "4668" => Some(&MODEL_4668),
        "4680" => Some(&MODEL_4680),
        "5980" => Some(&MODEL_5980),
        "5988" => Some(&MODEL_5988),
        "6980" => Some(&MODEL_6980),
        "6988" => Some(&MODEL_6988),
        "717" => Some(&MODEL_717),
        "739" => Some(&MODEL_739),
        "757" => Some(&MODEL_757),
        "758" => Some(&MODEL_758),
        "759" => Some(&MODEL_759),
        "767" => Some(&MODEL_767),
        "768" => Some(&MODEL_768),
        "777" => Some(&MODEL_777),
        "9188" => Some(&MODEL_9188),
        "9288" => Some(&MODEL_9288),
        "9288S" | "9288s" => Some(&MODEL_9288S),
        "9288T" | "9288t" => Some(&MODEL_9288T),
        "9688" => Some(&MODEL_9688),
        "T800" | "t800" => Some(&MODEL_T800),
        "T900" | "t900" => Some(&MODEL_T900),
        _ => None,
    }
}

/// Bank D alone cannot distinguish a 5980 from an A4980. Prefer the explicit model.
pub fn detect_model(bank_sys_d: u16) -> &'static BbkModel {
    match bank_sys_d {
        0x0EA8 => &MODEL_4980,
        0x0E88 => &MODEL_4988,
        _ => {
            log::warn!(
                "Unknown model (bank_sys_d=0x{:04X}), defaulting to A4980",
                bank_sys_d
            );
            &MODEL_4980
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a100_is_registered_as_an_emulated_model() {
        let a100 = from_id("A100").expect("A100 is registered");
        assert_eq!((a100.id, a100.name), ("A100", "A100"));
        assert_eq!((a100.lcd_width, a100.lcd_height), (160, 96));
        assert!(!a100.is_preview_model());
        assert_eq!(from_id("a100").map(|model| model.id), Some("A100"));
    }

    #[test]
    fn t800_and_t900_are_pointread_colour_models() {
        let t800 = from_id("T800").expect("T800 is registered");
        assert_eq!((t800.id, t800.name), ("T800", "T800"));
        assert_eq!(from_id("t800").unwrap().id, MODEL_T800.id);
        assert_eq!((t800.lcd_width, t800.lcd_height), (240, 320));
        assert!(t800.is_pointread() && t800.has_touch());
        assert!(!t800.is_s1c33());

        let t900 = from_id("T900").expect("T900 is registered");
        assert_eq!((t900.id, t900.name), ("T900", "T900"));
        assert_eq!(from_id("t900").unwrap().id, MODEL_T900.id);
        assert_eq!((t900.lcd_width, t900.lcd_height), (320, 240));
        assert!(t900.is_pointread() && t900.has_touch());
        assert!(!t900.is_s1c33());
    }
}
