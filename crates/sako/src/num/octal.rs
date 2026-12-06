//! Liczby oktalne i słowa logiczne ZAM-41 (03 §4.1–4.2, [G 26–29, 140–151]).
//!
//! Słowo krótkie ma 24 bity (1–8 cyfr oktalnych), długie 48 bitów (9–16 cyfr).
//! Kropki w zapisie są pomijane, ale nie mogą stać przed pierwszą ani po ostatniej cyfrze.

/// Słowo logiczne: krótkie (24 bity, typ całkowity) albo długie (48 bitów, typ ułamkowy).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OctWord {
    Short(u32),
    /// Dwa słowa 24-bitowe: starsze, młodsze.
    Long(u32, u32),
}

/// Błąd zapisu liczby oktalnej.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OctError {
    /// Pusty zapis, kropka na początku lub na końcu, znak inny niż cyfra i kropka [G 27].
    Malformed,
    /// Cyfra 8 lub 9 albo więcej niż 16 cyfr: błąd translacji 9 [G 378].
    Digit,
}

const W24: u32 = 0xFF_FFFF;

impl OctWord {
    /// Słowo długie jako jedna liczba 48-bitowa; krótkie dopisuje zerowe młodsze słowo [G 146].
    pub fn to_long(self) -> u64 {
        match self {
            OctWord::Short(w) => u64::from(w & W24) << 24,
            OctWord::Long(a, b) => (u64::from(a & W24) << 24) | u64::from(b & W24),
        }
    }

    pub fn from_long(v: u64) -> OctWord {
        OctWord::Long(((v >> 24) as u32) & W24, (v as u32) & W24)
    }

    pub fn is_long(self) -> bool {
        matches!(self, OctWord::Long(..))
    }
}

/// Stała oktalna (`77.77`, `12345670.2`): do 8 cyfr krótka, 9–16 długa; z lewej uzupełniana
/// zerami [G 26–29, 03 §4.1].
pub fn parse_octal(text: &str) -> Result<OctWord, OctError> {
    let t = text.trim();
    if t.is_empty() || t.starts_with('.') || t.ends_with('.') {
        return Err(OctError::Malformed);
    }
    let mut v: u64 = 0;
    let mut digits = 0usize;
    for c in t.chars() {
        match c {
            '.' => {}
            '0'..='7' => {
                v = (v << 3) | u64::from(c as u8 - b'0');
                digits += 1;
            }
            '8' | '9' => return Err(OctError::Digit),
            _ => return Err(OctError::Malformed),
        }
        if digits > 16 {
            return Err(OctError::Digit);
        }
    }
    Ok(if digits <= 8 {
        OctWord::Short(v as u32)
    } else {
        OctWord::from_long(v)
    })
}

/// Jak [`parse_octal`], ale cyfry 8 i 9 są pomijane (dane `CZYTAJ OKTALNIE`, błąd `ZP` pkt 2
/// [G 390]); drugi wynik mówi, czy coś pominięto.
pub fn parse_octal_lenient(text: &str) -> Result<(OctWord, bool), OctError> {
    let cleaned: String = text.chars().filter(|c| !matches!(c, '8' | '9')).collect();
    let skipped = cleaned.len() != text.len();
    if cleaned.chars().all(|c| c == '.') {
        return Err(OctError::Malformed);
    }
    parse_octal(&cleaned).map(|w| (w, skipped))
}

/// Wydruk słowa 24-bitowego: `dd.dd.dd.dd` (11 znaków) [G 138].
pub fn fmt_octal_short(w: u32) -> String {
    fmt_octal(u64::from(w & W24), 4)
}

/// Wydruk dwóch słów: `dd.dd.dd.dd.dd.dd.dd.dd` (23 znaki) [G 138].
pub fn fmt_octal_long(w1: u32, w2: u32) -> String {
    fmt_octal(OctWord::Long(w1, w2).to_long(), 8)
}

fn fmt_octal(v: u64, pairs: u32) -> String {
    let mut s = String::with_capacity(pairs as usize * 3);
    for k in (0..pairs).rev() {
        let pair = (v >> (6 * k)) & 0o77;
        s.push(char::from(b'0' + (pair >> 3) as u8));
        s.push(char::from(b'0' + (pair & 7) as u8));
        if k > 0 {
            s.push('.');
        }
    }
    s
}

/// Przesunięcie cykliczne o `n` w lewo (`n < 0`: w prawo) na słowie `bits`-bitowym
/// [G 143–144]; przesunięcie o 0 lub o całą długość nie zmienia słowa.
pub fn rotate(v: u64, n: i64, bits: u32) -> u64 {
    let mask = if bits == 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    };
    let k = n.rem_euclid(i64::from(bits)) as u32;
    if k == 0 {
        return v & mask;
    }
    ((v << k) | (v >> (bits - k))) & mask
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_short_and_long() {
        // 03 §4.1 [G 27–29]
        assert_eq!(parse_octal("37.1.2"), Ok(OctWord::Short(0o3712)));
        assert_eq!(parse_octal("4.000.000.0"), Ok(OctWord::Short(0o4000_0000)));
        assert_eq!(parse_octal("77.77"), Ok(OctWord::Short(0o7777)));
        assert_eq!(
            parse_octal("123456701"),
            Ok(OctWord::Long(0o0000_0001, 0o2345_6701))
        );
        assert_eq!(
            parse_octal("76.54.32.10.12.34.56.70").unwrap().to_long(),
            0o7654_3210_1234_5670
        );
    }

    #[test]
    fn parse_errors() {
        // 03 §4.1: kropka na końcu, cyfra 8/9, 17 cyfr [G 27, 29, 378]
        assert_eq!(parse_octal("37.12."), Err(OctError::Malformed));
        assert_eq!(parse_octal("1234581"), Err(OctError::Digit));
        assert_eq!(parse_octal("19"), Err(OctError::Digit));
        assert_eq!(parse_octal("12345670123456701"), Err(OctError::Digit));
        assert_eq!(parse_octal("1E5"), Err(OctError::Malformed));
    }

    #[test]
    fn lenient_skips_89() {
        // 07 §4.5: cyfra 8/9 pominięta, `ZP` pkt 2 [G 390]
        assert_eq!(
            parse_octal_lenient("1289"),
            Ok((OctWord::Short(0o12), true))
        );
        assert_eq!(parse_octal_lenient("12"), Ok((OctWord::Short(0o12), false)));
    }

    #[test]
    fn format_words() {
        // 07 §4.6 [G 139]
        assert_eq!(fmt_octal_short(50), "00.00.00.62");
        assert_eq!(
            fmt_octal_long(0o2000_0000, 0o0000_0001),
            "20.00.00.00.00.00.00.01"
        );
    }

    #[test]
    fn rotation() {
        // 04 §8.4: `77 * 3` = 770; obrót o 24 i 0 bez zmian [G 143–145]
        assert_eq!(rotate(0o77, 3, 24), 0o770);
        assert_eq!(rotate(0o77, 24, 24), 0o77);
        assert_eq!(rotate(0o77, -24, 24), 0o77);
        assert_eq!(rotate(1, -1, 24), 1 << 23);
        assert_eq!(rotate(1 << 23, 1, 24), 1);
        assert_eq!(rotate(1, -1, 48), 1 << 47);
    }
}
