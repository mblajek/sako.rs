//! Typy liczbowe ZAM-41 (rozdz. 03 specyfikacji).

pub mod dbl;
pub mod decimal;
pub mod elem;
pub mod flt48;
pub mod int24;
pub mod octal;

pub use dbl::{Dbl, DblResult, DBL_ROUNDING};
pub use decimal::{
    format_dbl, format_fixed, format_float, parse_data_number, parse_dbl_literal,
    parse_flt_literal, DataError, DataNumber, LiteralError, PrintError,
};
pub use elem::{
    acs, arc, asn, atg, cos, ctg, exp, exp2, ln, pow as pow_frac, pwk, pws, root, sin, tg,
    ElemError, ElemResult,
};
pub use flt48::{Flt48, FltError, FltResult, OverflowMode};
pub use int24::{Int24, OverflowFlag};
