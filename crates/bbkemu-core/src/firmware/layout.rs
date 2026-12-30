//! Shared runtime inventory. Variable-sized images have format-specific checks.
use super::*;
use crate::{
    a100::bus,
    bbk7980,
    bbk9588::{hle, machine},
    memory, s1c33,
};

pub const MODELS: &[&str] = &[
    "4980", "4988", "5980", "6988", "7980", "9188", "9288", "9288S", "9288T", "9388", "9588",
    "9688", "A100", "T800", "T900",
];
pub const JZ_NAND_SIZE: usize = 4096 * 64 * 2112;
pub const KERNEL: &str = "kernel.bin";
pub const DISK: &str = "disk.img";
pub const SPEECH: &str = "speech.pcm";

#[derive(Clone, Copy)]
pub struct FileSpec {
    pub name: &'static str,
    pub required: bool,
    pub size: Option<usize>,
}
const fn required(name: &'static str, size: Option<usize>) -> FileSpec {
    FileSpec {
        name,
        size,
        required: true,
    }
}
const fn optional(name: &'static str, size: Option<usize>) -> FileSpec {
    FileSpec {
        name,
        size,
        required: false,
    }
}

pub fn files(model: &str) -> Vec<FileSpec> {
    let font = required(FONT_ROM, Some(memory::ROM8_SIZE));
    let os = required(OS_ROM, Some(memory::ROME_SIZE));
    let kernel = required(KERNEL, None);
    let jz = required("nand.bin", Some(JZ_NAND_SIZE));
    match model {
        "4980" | "4988" => vec![
            font,
            os,
            optional(DICTIONARY_5980, Some(memory::ROM4_SIZE)),
            optional("A.BIN", font.size),
            optional("C.BIN", font.size),
        ],
        "5980" => vec![font, os, required(DICTIONARY_5980, Some(memory::ROM4_SIZE))],
        "6988" | "9288" | "9288S" | "9288T" => vec![required("nand.bin", Some(s1c33::NAND_SIZE))],
        "7980" => vec![
            required(NOR_7980, Some(bbk7980::bus::NOR_SIZE)),
            optional(NAND_7980, Some(bbk7980::nand::IMAGE_SIZE)),
        ],
        "9188" => vec![kernel, required(DISK, None)],
        "9388" | "9588" => vec![jz],
        "9688" => vec![kernel, jz],
        "A100" => vec![
            required(ROM_A100, Some(bus::ROM_SIZE)),
            required(FLASH_A100, Some(bus::FLASH_SIZE)),
            required(RAM_A100, Some(bus::RAM_SIZE)),
        ],
        "T800" | "T900" => {
            let size = if model == "T800" {
                machine::T800_KERNEL.0
            } else {
                machine::T900_KERNEL.0
            };
            let mut result = vec![
                required(POINTREAD_KERNEL, Some(size)),
                required(POINTREAD_MPLAYER, None),
                required(POINTREAD_ENGINE, None),
            ];
            result.extend(hle::DISK_NAMES.map(|name| optional(name, None)));
            result
        }
        "shared" => vec![optional(SPEECH, None)],
        _ => vec![],
    }
}

pub fn validate_size(model: &str, name: &str, len: u64) -> Result<(), String> {
    let spec = files(model)
        .into_iter()
        .find(|spec| spec.name == name)
        .ok_or_else(|| format!("Unknown firmware {model}/{name}"))?;
    if let Some(size) = spec.size {
        if len != size as u64 {
            return Err(format!("{model}/{name}: expected {size} bytes, got {len}"));
        }
    } else {
        let valid = match (model, name) {
            ("9188", DISK) => (32 * 512..=0x3cfff * 512).contains(&len) && len.is_multiple_of(512),
            ("9188", KERNEL) => (0x190..=0x400000).contains(&len) && len.is_multiple_of(4),
            ("9688", KERNEL) => (0x4000..=0x800000).contains(&len),
            ("T800" | "T900", n) if hle::DISK_NAMES.contains(&n) => len.is_multiple_of(512),
            _ => len > 0,
        };
        if !valid {
            return Err(format!("Invalid length for {model}/{name}: {len}"));
        }
    }
    Ok(())
}
