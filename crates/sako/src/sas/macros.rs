//! Makrorozkazy funkcji elementarnych (13 §2.10, §4; [G 353–358]; interpreter.md §3.7, etap 3).
//!
//! Biblioteki makrorozwinięć M-SAS nie ma w korpusie, więc makro nie jest rozwijane w kod
//! maszynowy, tylko liczone przez gospodarza (`interp/sas.rs`) tymi samymi funkcjami co SAKO.
//! [wniosek] Rozwinięcie ma postać: 1 słowo znacznika + po jednym słowie na parametr.
//! Długość rozwinięcia oryginału nie jest znana, więc `* + n` obok makra liczy się wg naszej
//! długości (`1 + n`), nie wg SAS41 [SAS41 14]. PO 10.9.

use crate::zam41::opcodes;

/// Makrorozkaz liczony przez gospodarza.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Macro {
    /// `SCT (ARG, WYNIK, K)`: K = 0 sin, 4 cos, 10 tg, 16 ctg.
    Sct,
    /// `ARS (ARG, WYNIK, Q)`: arcsin.
    Ars,
    /// `ART (ARG, WYNIK)`: arctg.
    Art,
    /// `EXP (ARG, WYNIK, K)`: K = 0 e^x, 4 2^x.
    Exp,
    /// `LNX (ARG, Q, WYNIK)`: ln (uwaga: Q przed WYNIK).
    Lnx,
    /// `PKS (ARG, WYNIK, Q, K)`: K = 0 pierwiastek kwadratowy, 4 sześcienny.
    Pks,
    /// `PWN (ARG, WYNIK, N, Q)`: pierwiastek n-tego stopnia.
    Pwn,
}

impl Macro {
    pub const ALL: [Macro; 7] = [
        Macro::Sct,
        Macro::Ars,
        Macro::Art,
        Macro::Exp,
        Macro::Lnx,
        Macro::Pks,
        Macro::Pwn,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Macro::Sct => "SCT",
            Macro::Ars => "ARS",
            Macro::Art => "ART",
            Macro::Exp => "EXP",
            Macro::Lnx => "LNX",
            Macro::Pks => "PKS",
            Macro::Pwn => "PWN",
        }
    }

    /// Makro o danej nazwie (wielkie litery, pełna nazwa) [G 376].
    pub fn from_name(name: &str) -> Option<Macro> {
        Macro::ALL.into_iter().find(|m| m.name() == name)
    }

    /// Liczba parametrów [G 357–358].
    pub fn arity(self) -> usize {
        match self {
            Macro::Art => 2,
            Macro::Sct | Macro::Ars | Macro::Exp | Macro::Lnx => 3,
            Macro::Pks | Macro::Pwn => 4,
        }
    }

    /// Słowo znacznika: `OWW` z numerem makra (1…7) w parametrze. Emulator zatrzymuje je jako
    /// `Stop::Illegal`, a gospodarz je rozpoznaje [wniosek, PO 10.9].
    pub fn marker(self) -> u32 {
        let id = Macro::ALL
            .iter()
            .position(|m| *m == self)
            .expect("makro z ALL") as u32
            + 1;
        opcodes::by_name("OWW").expect("OWW").word | id
    }

    /// Makro o danym słowie znacznika (`None`, gdy słowo nie jest znacznikiem).
    pub fn from_marker(word: u32) -> Option<Macro> {
        Macro::ALL.into_iter().find(|m| m.marker() == word)
    }
}
