//! Maszyna ZAM-41 w zakresie potrzebnym do wykonania wstawek SAS (docs/zam-41/, docs/interpreter.md §3.7).
//!
//! Moduł nie zależy od interpretera: zna tylko słowa 24-bitowe, rejestry i liczby z `num`.

pub mod cpu;
pub mod opcodes;
