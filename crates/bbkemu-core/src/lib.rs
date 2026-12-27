//! BBKEmu Core - Platform-independent BBK game emulator engine
//!
//! This crate implements a BBK electronic dictionary game emulator. The
//! A-series machines (4980, 4988, 5980) live at the crate root; the 7980 is a
//! different design and keeps its own module tree under [`bbk7980`].

pub mod a100;
pub mod audio;
pub mod bbk7980;
mod bbk9188;
pub mod bbk9588;
pub mod cheat;
pub mod cpu;
pub mod debug;
pub mod emulator;
pub mod firmware;
pub mod font_data;
pub mod gam;
pub mod input;
pub mod lcd;
pub mod machine;
pub mod memory;
pub mod model;
mod recovery;
pub mod s1c33;
pub mod save;

pub use emulator::Emulator;
pub use machine::Machine;
pub use model::BbkModel;
