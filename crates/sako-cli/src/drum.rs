//! Opcja `-b` / `beben=`: pojemność bębna [docs/interpreter.md §4.5].
//! `N[:PLIK]` to obszar danych dokładnie N słów; `R:M[:PLIK]` to pojemność fizyczna bębnów M,
//! z której odejmujemy system i program wynikowy (bilans: [`Drum::words`]).

/// Słowa bębna zajęte przez system: 65 536 − 42 384 (JL 32: `BEB = 42384` dla programu na
/// bębnie 64k) [docs/zam-41/architektura.md §1.2]. Zależy od wersji SO [G 152], stąd stała
/// polityki, a nie wartość z maszyny.
pub const SYSTEM_DRUM_WORDS: usize = 23_152;

/// Rozmiar bębna z opcji.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum DrumSize {
    /// `N`: obszar danych dokładnie tyle słów.
    Words(usize),
    /// `R:M`: pojemność fizyczna; `label` to zapis do bilansu (`3 × 64k`), gdy podano `k` lub `x`.
    Real { total: usize, label: Option<String> },
}

/// Bęben: rozmiar i opcjonalny plik trwały.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Drum {
    pub size: DrumSize,
    pub file: Option<String>,
}

/// Liczba słów: `N` albo `Nk` (k = 1024).
fn words_of(n: &str) -> Option<usize> {
    let n = n.trim().to_lowercase();
    let (digits, mult) = match n.strip_suffix('k') {
        Some(d) => (d, 1024),
        None => (n.as_str(), 1),
    };
    digits
        .parse::<usize>()
        .ok()
        .and_then(|v| v.checked_mul(mult))
        .filter(|&w| w > 0)
}

/// `N[:PLIK]` albo `R:M[:PLIK]`, gdzie `M` to `64k`, `2x32k`, `3x64k` lub liczba słów.
pub fn parse(spec: &str) -> Result<Drum, String> {
    let (head, rest) = match spec.split_once(':') {
        Some((h, r)) => (h, Some(r)),
        None => (spec, None),
    };
    let file_of = |f: &str| Some(f.to_string()).filter(|f| !f.is_empty());
    let bad = |what: &str| format!("zła pojemność bębna „{spec}” ({what})");
    if head.trim().eq_ignore_ascii_case("r") {
        let rest = rest.ok_or_else(|| bad("po R: oczekiwano M, np. R:64k, R:3x64k"))?;
        let (m, file) = match rest.split_once(':') {
            Some((m, f)) => (m, file_of(f)),
            None => (rest, None),
        };
        let m = m.trim().to_lowercase();
        let err = || bad("oczekiwano R:M, gdzie M to Nk, AxNk albo liczba słów");
        let (total, label) = match m.split_once('x') {
            Some((a, b)) => {
                let n = a.parse::<usize>().ok().filter(|&a| a > 0);
                let (n, w) = n.zip(words_of(b)).ok_or_else(err)?;
                (
                    n.checked_mul(w).ok_or_else(err)?,
                    Some(format!("{n} × {b}")),
                )
            }
            None => (
                words_of(&m).ok_or_else(err)?,
                m.ends_with('k').then(|| m.clone()),
            ),
        };
        return Ok(Drum {
            size: DrumSize::Real { total, label },
            file,
        });
    }
    let (n, file) = match rest {
        Some(f) => (head, file_of(f)),
        None => (head, None),
    };
    let words = words_of(n).ok_or_else(|| bad("oczekiwano N, Nk albo R:M"))?;
    if words > sako::interp::MAX_DRUM_WORDS {
        return Err(format!(
            "zła pojemność bębna „{spec}” (największa: {} słów)",
            sako::interp::MAX_DRUM_WORDS
        ));
    }
    Ok(Drum {
        size: DrumSize::Words(words),
        file,
    })
}

/// Liczba ze spacjami co trzy cyfry (`196 608`).
pub fn num(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

impl Drum {
    pub fn is_real(&self) -> bool {
        matches!(self.size, DrumSize::Real { .. })
    }

    /// Obszar danych w słowach. Dla `R:` liczy `code()` (słowa programu wynikowego na bębnie)
    /// i zwraca błąd z bilansem, gdy obszar danych jest pusty albo większy od największego.
    pub fn words(&self, code: impl FnOnce() -> Result<usize, String>) -> Result<usize, String> {
        match &self.size {
            DrumSize::Words(w) => Ok(*w),
            DrumSize::Real { total, label } => {
                let code = code()?;
                let data = *total as i64 - SYSTEM_DRUM_WORDS as i64 - code as i64;
                let max = sako::interp::MAX_DRUM_WORDS;
                if data <= 0 || data as usize > max {
                    let more = if data > 0 {
                        format!(" (największy obszar danych: {} słów)", num(max))
                    } else {
                        String::new()
                    };
                    let bal = balance(*total, label.as_deref(), code, data);
                    return Err(format!("{bal}{more}"));
                }
                Ok(data as usize)
            }
        }
    }

    /// Bilans dla błędu „plik bębna większy niż obszar danych”.
    pub fn file_error(&self, code: usize, data: usize, file_words: usize) -> String {
        let DrumSize::Real { total, label } = &self.size else {
            return String::new();
        };
        format!(
            "plik bębna ma {} słów, a obszar danych tylko {}: {}",
            num(file_words),
            num(data),
            balance(*total, label.as_deref(), code, data as i64)
        )
    }
}

/// Bilans w jednym wierszu: `bębny 3 × 64k = 196 608, system 23 152, kod 62 725, dane 110 731`.
fn balance(total: usize, label: Option<&str>, code: usize, data: i64) -> String {
    let drums = match label {
        Some(l) => format!("bębny {l} = {}", num(total)),
        None => format!("bębny {}", num(total)),
    };
    let data = if data < 0 {
        format!("-{}", num(data.unsigned_abs() as usize))
    } else {
        num(data as usize)
    };
    format!(
        "{drums}, system {}, kod {}, dane {data}",
        num(SYSTEM_DRUM_WORDS),
        num(code)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real(total: usize, label: Option<&str>, file: Option<&str>) -> Drum {
        Drum {
            size: DrumSize::Real {
                total,
                label: label.map(Into::into),
            },
            file: file.map(Into::into),
        }
    }

    #[test]
    fn plain_syntax() {
        assert_eq!(
            parse("40k"),
            Ok(Drum {
                size: DrumSize::Words(40960),
                file: None
            })
        );
        assert_eq!(parse("100:b.bin").unwrap().file.as_deref(), Some("b.bin"));
        assert!(parse("0").is_err() && parse("abc").is_err());
        assert!(parse("8192k").is_ok() && parse("8193k").is_err());
        assert!(parse("4000000000k").is_err());
    }

    #[test]
    fn real_syntax() {
        assert_eq!(parse("R:64k"), Ok(real(65536, Some("64k"), None)));
        assert_eq!(parse("r:2x32k"), Ok(real(65536, Some("2 × 32k"), None)));
        assert_eq!(
            parse("R:3x64k:d/b.bin"),
            Ok(real(196608, Some("3 × 64k"), Some("d/b.bin")))
        );
        assert_eq!(parse("R:196608"), Ok(real(196608, None, None)));
        assert_eq!(parse("R:196608:x"), Ok(real(196608, None, Some("x"))));
        assert_eq!(parse("R:64k:"), Ok(real(65536, Some("64k"), None)));
    }

    #[test]
    fn real_syntax_errors() {
        for bad in [
            "R", "R:", "R:0", "R:x", "R:3x", "R:x64k", "R:0x64k", "R:-1", "R:3x64q",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn balance_and_numbers() {
        assert_eq!(num(196608), "196 608");
        assert_eq!(num(5), "5");
        let d = parse("R:3x64k").unwrap();
        assert_eq!(d.words(|| Ok(62725)), Ok(110731));
        let e = d.words(|| Ok(1_000_000)).unwrap_err();
        assert_eq!(
            e,
            "bębny 3 × 64k = 196 608, system 23 152, kod 1 000 000, dane -826 544"
        );
        assert_eq!(
            parse("R:64k").unwrap().words(|| Ok(42384)),
            Err("bębny 64k = 65 536, system 23 152, kod 42 384, dane 0".to_string())
        );
        assert_eq!(
            parse("R:64k").unwrap().words(|| Ok(10)),
            Ok(65536 - 23152 - 10)
        );
        assert_eq!(parse("5").unwrap().words(|| Err("nie".into())), Ok(5));
    }
}
