//! Część adresowa rozkazu: `[pierwszy] {(+|-) stała} {flagi}` [13 §2.7–2.9, G 346–352].

use super::MAX_WORD;

/// Pierwszy składnik adresu zmiennego [G 348].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Base {
    /// Brak: adres stały albo same flagi.
    None,
    /// `*`: adres tej instrukcji.
    Star,
    /// Zmienna z listy albo etykieta (klucz: 4 znaki).
    Name(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Addr {
    pub base: Base,
    /// Suma stałych ze znakami (przy `Base::None` to cały adres stały).
    pub add: i64,
    /// `+` = modyfikacja B-rejestrem [G 351].
    pub modify_b: bool,
    /// `*` po składniku = adresowanie pośrednie [G 351].
    pub indirect: bool,
}

impl Addr {
    /// Wartość, gdy adres nie zawiera zmiennych ani `*`.
    pub fn constant(&self) -> Option<i64> {
        (self.base == Base::None).then_some(self.add)
    }
}

type Err13 = (u32, String);

fn bad(s: &str, why: &str) -> Err13 {
    (13, format!("niepoprawna część adresowa `{s}`: {why}"))
}

/// Stała: liczba całkowita albo skalowana `a/b` = a·2^(23−b), 0 ≤ b ≤ 23; wartość
/// 0…2^23−1 [G 346–347].
fn constant(c: &[char], i: &mut usize, s: &str) -> Result<i64, Err13> {
    let mut a: i64 = 0;
    let mut n = 0;
    while let Some(d) = c.get(*i).and_then(|ch| ch.to_digit(10)) {
        a = a * 10 + i64::from(d);
        n += 1;
        *i += 1;
        if n > 10 {
            return Err(bad(s, "stała poza zakresem"));
        }
    }
    let mut v = a;
    if c.get(*i) == Some(&'/') {
        *i += 1;
        let mut b: u32 = 0;
        let mut m = 0;
        while let Some(d) = c.get(*i).and_then(|ch| ch.to_digit(10)) {
            b = b * 10 + d;
            m += 1;
            *i += 1;
            if m > 3 {
                return Err(bad(s, "pozycja b > 23"));
            }
        }
        if m == 0 || b > 23 {
            return Err(bad(s, "pozycja b musi być w 0..23"));
        }
        v = a << (23 - b);
    }
    if v > MAX_WORD {
        return Err(bad(s, "stała poza zakresem słowa"));
    }
    Ok(v)
}

/// Analiza części adresowej (bez spacji, wielkie litery). Błąd: (numer, opis); 54 dla `.funkcja`.
pub(crate) fn parse(s: &str) -> Result<Addr, Err13> {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut base = Base::None;
    let mut add: i64 = 0;
    let mut has_first = false;
    match c.first() {
        Some('*') => {
            base = Base::Star;
            has_first = true;
            i = 1;
        }
        Some(ch) if ch.is_ascii_alphabetic() => {
            let n = c.iter().take_while(|x| x.is_ascii_alphanumeric()).count();
            base = Base::Name(c[..n.min(4)].iter().collect());
            has_first = true;
            i = n;
        }
        // Funkcje S wymagają biblioteki SAS (brak w korpusie) [G 349].
        Some('.') if c.get(1).is_some_and(|x| x.is_ascii_alphabetic()) => {
            return Err((54, format!("brak funkcji biblioteki M-SAS w adresie `{s}`")));
        }
        Some(d) if d.is_ascii_digit() => {
            add = constant(&c, &mut i, s)?;
            has_first = true;
        }
        _ => {}
    }
    // Znak dopuszczalny tylko po składniku; stała po samym znaku (`UMB + 7`) to błąd [G 352].
    while has_first
        && matches!(c.get(i), Some('+' | '-'))
        && c.get(i + 1).is_some_and(char::is_ascii_digit)
    {
        let neg = c[i] == '-';
        i += 1;
        let v = constant(&c, &mut i, s)?;
        add += if neg { -v } else { v };
    }
    let (mut modify_b, mut indirect) = (false, false);
    for &ch in &c[i..] {
        match ch {
            '+' if !modify_b => modify_b = true,
            '*' if !indirect => indirect = true,
            _ => return Err(bad(s, "nieoczekiwany znak")),
        }
    }
    if base == Base::None && !(0..=MAX_WORD).contains(&add) {
        return Err(bad(s, "wartość adresu stałego poza zakresem słowa"));
    }
    Ok(Addr {
        base,
        add,
        modify_b,
        indirect,
    })
}
