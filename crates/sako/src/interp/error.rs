//! Typy błędów i zakończenia wykonania: `RunError`, `ErrorKind`, `Termination`, `SoftError` i konstruktory błędów.

use super::*;

/// Rodzaj błędu wykonania.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// M1 tego nie umie (to nie jest błąd programu).
    Unsupported,
    /// Błąd programu: typ, etykieta, błąd wykonania z Dodatku H…
    Program,
    /// Przekroczono limit kroków.
    StepLimit,
}

/// Błąd wykonania lub analizy statycznej.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunError {
    pub kind: ErrorKind,
    /// Dwuliterowy kod z Dodatku H (np. `BK`), gdy jest.
    pub code: Option<&'static str>,
    /// Wiersz źródła zdania (0 = nieznany).
    pub line: u32,
    pub message: String,
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "wiersz {}: ", self.line)?;
        if let Some(c) = self.code {
            write!(f, "[{c}] ")?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for RunError {}

/// Błąd translacji (parsowania) jako błąd programu: wiersz z `position()`, tekst z `Display`.
impl From<crate::parser::ParseError> for RunError {
    fn from(e: crate::parser::ParseError) -> Self {
        program_error(e.position().0, None, e.to_string())
    }
}

/// Jak zakończył się program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Termination {
    /// `STOP` (z etykietą, gdy podana).
    Stop(Option<String>),
    /// `KONIEC`.
    Koniec,
    /// Koniec tekstu programu bez `KONIEC`.
    EndOfText,
}

/// Błąd „miękki” z Dodatku H: program liczy dalej z wartością zastępczą [10 §3.2].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoftError {
    pub code: &'static str,
    pub line: u32,
}

pub(super) fn unsupported(line: u32, what: impl Into<String>) -> RunError {
    RunError {
        kind: ErrorKind::Unsupported,
        code: None,
        line,
        message: what.into(),
    }
}

pub(super) fn program_error(
    line: u32,
    code: Option<&'static str>,
    msg: impl Into<String>,
) -> RunError {
    RunError {
        kind: ErrorKind::Program,
        code,
        line,
        message: msg.into(),
    }
}

/// Błąd wykonania działania ułamkowego: `ZN`/`ZP`/`ZZ`, przyczyna zakończenia 77 [G 390, 10 §3.2].
pub(super) fn flt_error(e: FltError, line: u32) -> RunError {
    let what = match e {
        FltError::Overflow { .. } => "nadmiar zmiennoprzecinkowy",
        FltError::Underflow => "niedomiar zmiennoprzecinkowy",
        FltError::DivideByZero => "dzielenie przez zero ułamkowe",
    };
    program_error(
        line,
        Some(e.code()),
        format!("{what} (przyczyna 77, NIWELUJ NADMIARY: NIE)"),
    )
}
