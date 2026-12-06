//! Typy liczbowe ZAM-41 (rozdz. 03 specyfikacji).

pub mod flt48;
pub mod int24;

pub use flt48::{Flt48, FltError, FltResult, OverflowMode};
pub use int24::{Int24, OverflowFlag};
