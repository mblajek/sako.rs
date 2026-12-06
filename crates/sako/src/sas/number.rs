//! Liczby i stałe tekstowe wstawki [13 §2.3–2.5, G 340–343].

use super::{SasError, MAX_WORD};
use crate::kw6;
use crate::num::decimal::parse_flt_literal;
use crate::num::octal::{parse_octal, OctError, OctWord};

/// Liczba dziesiętna: całkowita (1 słowo, znak-moduł) albo ułamkowa (2 słowa Flt48) [G 340].
/// Zła liczba: błąd 4 „niepoprawna liczba” [wniosek: G Dodatek G nie wskazuje numeru dla SAS].
pub(crate) fn parse_decimal(s: &str, line: u32) -> Result<Vec<u32>, SasError> {
    let bad = || SasError::new(4, line, format!("niepoprawna liczba: {s}"));
    if s.contains(['.', 'E']) {
        let f = parse_flt_literal(s).map_err(|_| bad())?;
        let (a, b) = f.to_words();
        return Ok(vec![a, b]);
    }
    let (neg, digits) = match s.as_bytes()[0] {
        b'-' => (true, &s[1..]),
        b'+' => (false, &s[1..]),
        _ => (false, s),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(SasError::new(
            14,
            line,
            format!("wiersz nie został rozpoznany: {s}"),
        ));
    }
    if digits.len() > 10 {
        return Err(bad());
    }
    let v: i64 = digits.parse().map_err(|_| bad())?;
    if v > MAX_WORD {
        return Err(bad());
    }
    // `-0` to słowo z samym bitem znaku [13 §2.3, wniosek].
    Ok(vec![if neg { 0x80_0000 | v as u32 } else { v as u32 }])
}

/// Liczba oktalna `=cyfry`: krótka (≤ 8 cyfr) 1 słowo, długa (9+ cyfr albo kropka na końcu)
/// 2 słowa; kropek między cyframi nie ma [G 341, 03 §4.1]. Cyfra 8/9 albo > 16 cyfr: błąd 9
/// [G 378].
pub(crate) fn parse_octal_literal(s: &str, line: u32) -> Result<Vec<u32>, SasError> {
    let body = &s[1..];
    let (digits, dot) = match body.strip_suffix('.') {
        Some(d) => (d, true),
        None => (body, false),
    };
    let w = parse_octal(digits).map_err(|e| match e {
        OctError::Digit => SasError::new(
            9,
            line,
            format!("liczba oktalna z cyfrą 8/9 lub > 16 cyframi: {s}"),
        ),
        OctError::Malformed => SasError::new(14, line, format!("niepoprawna liczba oktalna: {s}")),
    })?;
    if digits.contains('.') {
        return Err(SasError::new(
            14,
            line,
            format!("kropki między cyframi liczby oktalnej są niedozwolone: {s}"),
        ));
    }
    Ok(match w {
        OctWord::Short(a) if dot => {
            let OctWord::Long(h, l) = OctWord::from_long(u64::from(a)) else {
                unreachable!()
            };
            vec![h, l]
        }
        OctWord::Short(a) => vec![a],
        OctWord::Long(a, b) => vec![a, b],
    })
}

/// Reprezentacje złożone `.A`…`.R` [G 342].
fn composed(c: char) -> Option<u32> {
    Some(match c {
        'A' => 12,
        'B' => 1,
        'C' => 58,
        'D' => 2,
        'E' => 0,
        'F' => 14,
        'G' => 15,
        'H' => 16,
        'I' => 17,
        'J' => 18,
        'K' => 19,
        'L' => 20,
        'M' => 47,
        'N' => 60,
        'O' => 61,
        'P' => 62,
        'Q' => 63,
        'R' => 59,
        _ => return None,
    })
}

/// Stała tekstowa `'…'`: 1–4 reprezentacje, pierwsza na bitach 0–5 (najstarsze), reszta zera
/// [G 342–343]. `None` = błąd 15.
pub(crate) fn parse_text(s: &str) -> Option<u32> {
    let inner = s.strip_prefix('\'')?.strip_suffix('\'')?;
    let c: Vec<char> = inner.chars().collect();
    let mut codes: Vec<u32> = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        let code = if ch == '.' {
            i += 1;
            composed(*c.get(i)?)?
        } else if ch.is_ascii_alphanumeric() || ",+-:/;=◊[]>?".contains(ch) {
            u32::from(kw6::from_char(ch)?)
        } else {
            return None;
        };
        codes.push(code);
        i += 1;
    }
    if !(1..=4).contains(&codes.len()) {
        return None;
    }
    Some(
        codes
            .iter()
            .enumerate()
            .fold(0, |w, (k, &code)| w | (code << (18 - 6 * k))),
    )
}
