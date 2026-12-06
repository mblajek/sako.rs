//! Interpreter języka SAKO (System Automatycznego KOdowania), dialekt maszyny ZAM-41.
//!
//! Projekt: `docs/interpreter.md`. Specyfikacja języka: `docs/sako/`.

pub mod ast;
pub mod compile;
pub mod hcode;
pub mod interp;
pub(crate) mod kw6;
pub mod lexer;
pub mod num;
pub mod parser;
pub mod runner;
pub mod sas;
pub mod source;
pub(crate) mod versions;
pub mod zam41;

/// Wersja biblioteki.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
