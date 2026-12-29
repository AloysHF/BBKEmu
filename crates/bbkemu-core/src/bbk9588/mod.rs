//! BBK 9588: an Ingenic JZ4740 (XBurst MIPS32) study device.
//!
//! Unlike the A-series and the 7980, the 9588 boots a full software stack:
//! boot ROM -> first-stage loader -> U-Boot -> the C200 system, all from a
//! raw NAND. Its core therefore models a MIPS32 CPU with CP0 and a TLB, a set
//! of JZ4740 peripherals, and a 528 MiB NAND image.

pub mod aic;
pub mod boot;
pub mod bus;
pub mod cp0;
pub mod cpu;
pub mod dmac;
pub mod ecc;
pub mod hle;
pub mod lcd;
pub mod machine;
pub mod msc;
pub mod nand;
pub mod sadc;
pub mod soc;
pub mod tlb;
