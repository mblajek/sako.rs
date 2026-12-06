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
    /// Kod błędu wykonania z Dodatku H (np. `BK`), gdy jest.
    pub code: Option<HCode>,
    /// Numer błędu translatora z Dodatku G [G 377–382] (analiza statyczna, translacja), gdy jest.
    pub translator_code: Option<u32>,
    /// Własny numer przyczyny zakończenia (np. `STO x` z wstawki SAS, x ≥ 400), gdy nie wynika z `code`.
    pub cause: Option<u16>,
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
        let mut r = program_error(e.position().0, None, e.to_string());
        r.translator_code = e.translator_code();
        r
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
    /// `STO x` we wstawce SAS, x ≤ 399: zakończenie programu z przyczyną x [rozkazy §7.2].
    Sto(u32),
}

/// Błąd „miękki” z Dodatku H: program liczy dalej z wartością zastępczą [10 §3.2].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoftError {
    pub code: HCode,
    pub line: u32,
}

pub(super) fn unsupported(line: u32, what: impl Into<String>) -> RunError {
    RunError {
        kind: ErrorKind::Unsupported,
        code: None,
        translator_code: None,
        cause: None,
        line,
        message: what.into(),
    }
}

pub(crate) fn program_error(line: u32, code: Option<HCode>, msg: impl Into<String>) -> RunError {
    RunError {
        kind: ErrorKind::Program,
        code,
        translator_code: None,
        cause: None,
        line,
        message: msg.into(),
    }
}

/// Błąd translatora z numerem z Dodatku G [G 377–382]: numer w polu `translator_code`, a w tekście
/// komunikatu jako „błąd translacji N: …”.
pub(super) fn translator_error(line: u32, code: u32, msg: impl fmt::Display) -> RunError {
    let mut e = program_error(line, None, format!("błąd translacji {code}: {msg}"));
    e.translator_code = Some(code);
    e
}

/// Błąd wykonania działania ułamkowego: `ZN`/`ZP`/`ZZ`, przyczyna zakończenia 77 [G 390, 10 §3.2].
pub(crate) fn flt_error(e: FltError, line: u32) -> RunError {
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
