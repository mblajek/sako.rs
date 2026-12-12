//! Konsola i rygor (docs/interpreter.md §4.5.1–§4.5.2): `sako` mówi wyłącznie w KW6.
//! `--rygor` pilnuje źródła (znaki, wielkość liter), `--konsola` urządzenia: wyjścia programu
//! na stdout oraz danych ze stdin i z pliku `-d`. Moduł nie zależy od stdin/stdout (testowalny);
//! podłączenie do procesu jest w `main.rs`.

use sako::kw6;
use std::cell::RefCell;
use std::rc::Rc;

/// Błąd urządzenia zgłoszony w trakcie przebiegu (znak spoza KW6 na wejściu albo wyjściu):
/// zatrzymuje program (przez `AbortCheck`) i kończy `sako` kodem 1.
pub type Fault = Rc<RefCell<Option<String>>>;

/// Wielkość liter przyjmowanych na wejściu konsoli.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InCase {
    Upper,
    Lower,
    Both,
}

/// Wartość `--konsola` / `konsola =`. Pierwsza litera nazwy to wielkość liter na wyjściu;
/// pisownia jednolita (`KW6`, `kw6`) przyjmuje na wejściu tylko tę wielkość, mieszana (`Kw6`, `kW6`) obie.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Console {
    /// `KW6`: wyjście wielkie, wejście tylko wielkie.
    Kw6Strict,
    /// `Kw6` (domyślny): wyjście wielkie, wejście dowolne.
    #[default]
    Kw6,
    /// `kw6`: wyjście małe, wejście tylko małe.
    LowStrict,
    /// `kW6`: wyjście małe, wejście dowolne.
    LowKw6,
}

/// Lista wartości do komunikatów o błędach.
pub const CONSOLE_LIST: &str = "KW6, Kw6, kW6, kw6";

impl Console {
    pub fn parse(v: &str) -> Option<Console> {
        Some(match v {
            "KW6" => Console::Kw6Strict,
            "Kw6" => Console::Kw6,
            "kW6" => Console::LowKw6,
            "kw6" => Console::LowStrict,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Console::Kw6Strict => "KW6",
            Console::Kw6 => "Kw6",
            Console::LowKw6 => "kW6",
            Console::LowStrict => "kw6",
        }
    }

    /// Błąd dla złej wartości (CLI, ini); `what` otwiera komunikat.
    pub fn bad(what: &str, v: &str) -> String {
        format!(
            "{what}: zły tryb konsoli „{v}” (oczekiwano jednego z: {CONSOLE_LIST}; wielkość liter ma znaczenie)"
        )
    }

    /// Litery na wyjściu wielkie (`KW6`, `Kw6`) czy małe.
    pub fn out_upper(self) -> bool {
        matches!(self, Console::Kw6Strict | Console::Kw6)
    }

    pub fn in_case(self) -> InCase {
        match self {
            Console::Kw6Strict => InCase::Upper,
            Console::LowStrict => InCase::Lower,
            Console::Kw6 | Console::LowKw6 => InCase::Both,
        }
    }

    /// Sprawdza jeden wiersz wejścia (bez końca wiersza); `name` to `stdin` albo nazwa pliku,
    /// `line_no` liczony od 1. Zwraca komunikat bez przedrostka `sako: `.
    pub fn check_input(self, name: &str, line_no: u32, line: &str) -> Result<(), String> {
        let case = self.in_case();
        for (i, ch) in line.chars().enumerate() {
            let col = i + 1;
            if ch.is_ascii_alphabetic() {
                let ok = match case {
                    InCase::Both => true,
                    InCase::Upper => ch.is_ascii_uppercase(),
                    InCase::Lower => ch.is_ascii_lowercase(),
                };
                if !ok {
                    let only = if case == InCase::Upper {
                        "wielkie"
                    } else {
                        "małe"
                    };
                    return Err(format!(
                        "{name}, wiersz {line_no}, kolumna {col}: znak „{ch}” niedozwolony przy --konsola {} (litery tylko {only})",
                        self.name()
                    ));
                }
            } else if kw6::from_char(ch).and_then(kw6::to_char) != Some(ch) {
                let shown = if ch.is_control() {
                    ch.escape_default().to_string()
                } else {
                    ch.to_string()
                };
                return Err(format!(
                    "{name}, wiersz {line_no}, kolumna {col}: znak „{shown}” spoza KW6 (--konsola {})",
                    self.name()
                ));
            }
        }
        Ok(())
    }

    /// Przetwarza tekst wyjścia programu: litery na wielkie albo małe, reszta bez zmian.
    /// `Err(znak)` dla pierwszego znaku bez kodu KW6 (to błąd wewnętrzny `sako`); `out`
    /// zawiera wtedy to, co poprzedzało ten znak.
    pub fn convert_output(self, s: &str, out: &mut String) -> Result<(), char> {
        for c in s.chars() {
            if c.is_ascii_alphabetic() {
                out.push(if self.out_upper() {
                    c.to_ascii_uppercase()
                } else {
                    c.to_ascii_lowercase()
                });
            } else if kw6::from_char(c).is_some() {
                out.push(c);
            } else {
                return Err(c);
            }
        }
        Ok(())
    }
}

/// Komunikat błędu wewnętrznego dla znaku spoza KW6 na wyjściu programu.
pub fn output_fault(c: char) -> String {
    let shown = if c.is_control() {
        c.escape_default().to_string()
    } else {
        c.to_string()
    };
    format!("błąd wewnętrzny: znak „{shown}” spoza KW6 na wyjściu programu")
}

/// Wartość `--rygor` / `rygor =`: lista `LITERA:WARTOŚĆ` po przecinku (jak `--limit`).
/// Na razie jeden przełącznik: `Z:` (znaki) z wartością `KW6` (litery tylko wielkie) albo `kw6` (tylko małe).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rigor {
    pub upper: bool,
}

impl Default for Rigor {
    fn default() -> Self {
        Rigor { upper: true }
    }
}

impl Rigor {
    pub fn parse(v: &str) -> Result<Rigor, String> {
        let bad = |why: &str| {
            format!("zły rygor „{v}” ({why}; oczekiwano Z:KW6 albo Z:kw6, np. --rygor Z:kw6)")
        };
        let mut r = None;
        for part in v.split(',') {
            let Some((kind, val)) = part.trim().split_once(':') else {
                return Err(bad("brak przełącznika, np. Z:"));
            };
            match kind.trim().to_uppercase().as_str() {
                "Z" => {
                    if r.is_some() {
                        return Err(bad("Z: podano dwa razy"));
                    }
                    r = Some(match val.trim() {
                        "KW6" => Rigor { upper: true },
                        "kw6" => Rigor { upper: false },
                        _ => {
                            return Err(bad(
                                "Z: przyjmuje KW6 albo kw6, wielkość liter ma znaczenie",
                            ))
                        }
                    });
                }
                _ => return Err(bad("nieznany przełącznik")),
            }
        }
        r.ok_or_else(|| bad("pusta lista"))
    }

    /// Komunikat dla złej wartości (CLI, ini); `what` otwiera komunikat.
    pub fn parse_for(what: &str, v: &str) -> Result<Rigor, String> {
        Rigor::parse(v).map_err(|m| format!("{what}: {m}"))
    }

    /// Sprawdza cały tekst źródła; komunikat gotowy do wypisania po nazwie pliku.
    pub fn check(self, text: &str) -> Result<(), String> {
        kw6::check_strict(text, self.upper).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn console_names() {
        for n in ["KW6", "Kw6", "kW6", "kw6"] {
            assert_eq!(Console::parse(n).unwrap().name(), n);
        }
        for bad in ["kw", "KW", "Dw2", "", "kw6 ", "KW7"] {
            assert!(Console::parse(bad).is_none(), "{bad}");
        }
        assert_eq!(Console::default(), Console::Kw6);
    }

    #[test]
    fn output_cases() {
        let mut o = String::new();
        Console::Kw6.convert_output("Ab◊ 1\n", &mut o).unwrap();
        assert_eq!(o, "AB◊ 1\n");
        o.clear();
        Console::LowStrict
            .convert_output("Ab◊ 1\n", &mut o)
            .unwrap();
        assert_eq!(o, "ab◊ 1\n");
        o.clear();
        assert_eq!(Console::Kw6.convert_output("Ab{c", &mut o), Err('{'));
        assert_eq!(o, "AB");
    }

    #[test]
    fn input_checks() {
        let c = Console::Kw6Strict;
        assert!(c.check_input("stdin", 1, "A◊ B 12 > ] ?").is_ok());
        let e = c.check_input("d.txt", 2, "a").unwrap_err();
        assert!(e.contains("d.txt, wiersz 2, kolumna 1") && e.contains("litery tylko wielkie"));
        assert!(Console::LowStrict.check_input("stdin", 1, "a b").is_ok());
        assert!(Console::LowStrict.check_input("stdin", 1, "aB").is_err());
        assert!(Console::Kw6.check_input("stdin", 1, "aB").is_ok());
        assert!(Console::LowKw6.check_input("stdin", 1, "aB").is_ok());
        for bad in ["ą", "×", "\t", "{", "≡"] {
            let e = Console::Kw6
                .check_input("stdin", 7, &format!("AB{bad}"))
                .unwrap_err();
            assert!(
                e.contains("stdin, wiersz 7, kolumna 3") && e.contains("spoza KW6"),
                "{e}"
            );
        }
    }

    #[test]
    fn rigor_syntax() {
        assert_eq!(Rigor::parse("Z:KW6"), Ok(Rigor { upper: true }));
        assert_eq!(Rigor::parse("z:kw6"), Ok(Rigor { upper: false }));
        for bad in ["", "KW6", "Z:", "Z:Kw6", "Z:KW6,Z:kw6", "Q:KW6", "Z:KW6,"] {
            assert!(
                Rigor::parse(bad).unwrap_err().contains("zły rygor"),
                "{bad}"
            );
        }
    }
}
