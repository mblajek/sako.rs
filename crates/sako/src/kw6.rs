//! Kod KW6 (ZAM-41, 64 kody): 02 §1.1, §1.3, §1.4, §7.1; Dodatek A [G 293–296].
//!
//! `kod = 16·k + w`. Tablica jest kompletna (02 §7.1 podaje wszystkie 64 kody).

/// Klasa znaku wg kolumny „I” Dodatku A [G 293–296], 02 §1.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharClass {
    /// Istotny (analizowany), w tym znaki z par równoważnych `'`/`?`, `]`/`>`.
    Significant,
    /// Nieistotny (pomijany): NUL, SP, `<`, ESC, SO, SI, FF, CS, CR, DEL.
    Insignificant,
    /// Niedozwolony (błąd): `;` [G 296].
    Forbidden,
}

/// Kod spacji (SP).
pub const SP: u8 = 1;
/// Kod nowego wiersza (LF = NL).
pub const NL: u8 = 58;
/// Kod znaku mnożenia `◊`.
pub const MUL: u8 = 59;

/// Znaki kodów 0–63. Kody sterujące mają swoje odpowiedniki ASCII, a CS (61)
/// — brak odpowiednika, używamy `¤` (tak rysuje go KO 174).
const TABLE: [char; 64] = [
    '\0', ' ', '.', '(', '+', '*', ')', ';', '-', '/', ',', ':', '\'', '=', '[',
    ']', // 0–15
    '<', '>', '?', '\u{1b}', '\u{0e}', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J',
    'K', // 16–31
    'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
    '\u{0f}', // 32–47
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '\n', '◊', '\u{0c}', '¤', '\r',
    '\u{7f}', // 48–63
];

/// Kod KW6 dla znaku. Obsługuje glify z druków (02 §1.4): `×`, `◇` → `◊` (59);
/// `≡` → `[` (14); `>` → 17, `]` → 15 (osobne kody, równoważne: `canonical`).
/// Małe litery łacińskie dają kod wielkiej litery: KW6 ma jeden rodzaj liter,
/// a programy w JL są drukowane małymi literami (01 §2, 02 §1). Zwraca `None`
/// dla znaków spoza KW6.
pub fn from_char(c: char) -> Option<u8> {
    if c.is_ascii() {
        // Tablica 128 wpisów zamiast przeszukiwania liniowego (wczytywanie programu).
        let v = ASCII_CODES[c as usize];
        return (v != NONE).then_some(v);
    }
    match c {
        '×' | '◇' => Some(MUL),
        '≡' => Some(14),
        '◊' => Some(MUL),
        '¤' => Some(61),
        _ => None,
    }
}

const NONE: u8 = 255;

/// Wynik klasyfikacji znaku ASCII dla leksera: kod kanoniczny (0–63) znaku istotnego albo
/// jedna ze stałych [`LEX_INSIGNIFICANT`], [`LEX_FORBIDDEN`], [`LEX_UNKNOWN`].
pub const LEX_INSIGNIFICANT: u8 = 254;
pub const LEX_FORBIDDEN: u8 = 253;
pub const LEX_UNKNOWN: u8 = NONE;

/// Tablica `from_char` + `class` + `canonical` dla ASCII w jednym wyszukaniu (wczytywanie).
/// Tabulator liczy się jako nieistotny (S4, `source::is_insignificant`).
pub const ASCII_LEX: [u8; 128] = {
    let mut t = [LEX_UNKNOWN; 128];
    let mut i = 0;
    while i < 128 {
        let code = ASCII_CODES[i];
        if code != NONE {
            t[i] = match class(code) {
                CharClass::Significant => canonical(code),
                CharClass::Insignificant => LEX_INSIGNIFICANT,
                CharClass::Forbidden => LEX_FORBIDDEN,
            };
        }
        i += 1;
    }
    t[9] = LEX_INSIGNIFICANT;
    t
};

/// Kody dla znaków ASCII (małe litery jak wielkie); `NONE` = spoza KW6.
const ASCII_CODES: [u8; 128] = {
    let mut t = [NONE; 128];
    let mut i = 0;
    while i < 64 {
        let c = TABLE[i];
        if c.is_ascii() {
            t[c as usize] = i as u8;
        }
        i += 1;
    }
    let mut l = b'a';
    while l <= b'z' {
        t[l as usize] = t[(l - 32) as usize];
        l += 1;
    }
    t
};

#[cfg(test)]
mod case_tests {
    #[test]
    fn lowercase_letters_fold_to_uppercase_codes() {
        // A = 21 [02 §7]; programy JL piszą małymi literami.
        assert_eq!(super::from_char('a'), super::from_char('A'));
        assert_eq!(super::from_char('a'), Some(21));
    }
}

/// Znak kanoniczny dla kodu 0–63 (`None` dla większych).
/// Kody 14 i 15 → `[`, `]`; 17 → `>`; mnożenie → `◊`; gwiazdka zawsze `*`.
pub fn to_char(code: u8) -> Option<char> {
    TABLE.get(usize::from(code)).copied()
}

/// Klasa znaku. Kod spoza 0–63 traktowany jest jako niedozwolony.
pub const fn class(code: u8) -> CharClass {
    match code {
        7 => CharClass::Forbidden,
        0 | 1 | 16 | 19 | 20 | 47 | 60 | 61 | 62 | 63 => CharClass::Insignificant,
        2..=6 | 8..=15 | 17 | 18 | 21..=46 | 48..=59 => CharClass::Significant,
        _ => CharClass::Forbidden,
    }
}

/// Sprowadza do kodu kanonicznego pary znaków równoważnych [G 296]:
/// `?` (18) → `'` (12), `>` (17) → `]` (15). Pozostałe bez zmian.
pub const fn canonical(code: u8) -> u8 {
    match code {
        18 => 12,
        17 => 15,
        c => c,
    }
}

/// Polska litera drukowana przez `DDW2` dla sekwencji „litera + `◊`”
/// [G 295, 297], 02 §1.3 (`Z◊` = Ź jak w DW2; w DW1 byłoby Ż). Tylko wyjście.
#[cfg(test)]
pub fn polish_letter(base: char) -> Option<char> {
    Some(match base {
        'A' => 'Ą',
        'C' => 'Ć',
        'E' => 'Ę',
        'L' => 'Ł',
        'N' => 'Ń',
        'O' => 'Ó',
        'S' => 'Ś',
        'Z' => 'Ź',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_02_7_1() {
        assert_eq!(from_char('A'), Some(21));
        assert_eq!(from_char('Z'), Some(46));
        assert_eq!(from_char('0'), Some(48));
        assert_eq!(from_char('9'), Some(57));
        assert_eq!(from_char(' '), Some(SP));
        assert_eq!(from_char('\n'), Some(NL));
        assert_eq!(from_char('◊'), Some(59));
        assert_eq!(from_char('\r'), Some(62));
        assert_eq!(from_char('*'), Some(5));
        assert_eq!(from_char(';'), Some(7));
        assert_eq!(from_char('='), Some(13));
    }

    #[test]
    fn glyph_variants_02_1_4() {
        assert_eq!(from_char('×'), Some(59));
        assert_eq!(from_char('◇'), Some(59));
        assert_eq!(from_char('≡'), from_char('['));
        assert_eq!(from_char('>'), Some(17));
        assert_eq!(from_char(']'), Some(15));
        // `x` to zwykła litera X (mnożenie przez `x` to osobna opcja leksera).
        assert_eq!(from_char('x'), from_char('X'));
        assert_eq!(from_char('Ą'), None);
    }

    #[test]
    fn roundtrip_all_64() {
        for code in 0..64u8 {
            let c = to_char(code).unwrap();
            assert_eq!(from_char(c), Some(code), "kod {code}");
        }
        assert_eq!(to_char(64), None);
    }

    #[test]
    fn equivalent_pairs() {
        // 02 §1.1, [G 296]
        assert_eq!(canonical(from_char('?').unwrap()), from_char('\'').unwrap());
        assert_eq!(canonical(from_char('>').unwrap()), from_char(']').unwrap());
        assert_eq!(class(12), CharClass::Significant);
        assert_eq!(class(18), CharClass::Significant);
    }

    #[test]
    fn classes_02_1_1() {
        assert_eq!(class(SP), CharClass::Insignificant);
        assert_eq!(class(16), CharClass::Insignificant);
        assert_eq!(class(62), CharClass::Insignificant);
        assert_eq!(class(7), CharClass::Forbidden);
        assert_eq!(class(NL), CharClass::Significant);
        assert_eq!(class(59), CharClass::Significant);
        let sig = (0..64)
            .filter(|&c| class(c) == CharClass::Significant)
            .count();
        let ins = (0..64)
            .filter(|&c| class(c) == CharClass::Insignificant)
            .count();
        assert_eq!((sig, ins), (53, 10));
        assert_eq!(class(64), CharClass::Forbidden);
    }

    #[test]
    fn polish() {
        assert_eq!(polish_letter('A'), Some('Ą'));
        assert_eq!(polish_letter('Z'), Some('Ź'));
        assert_eq!(polish_letter('B'), None);
    }
}
