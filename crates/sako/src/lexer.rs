//! Lexer zdania SAKO (02 §1, §4, §6, §9–10; 11 §3.1, §5; interpreter §2.1).
//!
//! Wejściem jest [`Sentence`] z modułu `source`. Lexer usuwa znaki nieistotne,
//! składa litery do wielkich i kanonizuje pary równoważne (`>` → `]`, `?` → `'`).
//! Spacje są nieistotne wszędzie w zdaniu (wiersze surowe lexer w ogóle nie widzi).
//!
//! Lexer **nie** rozstrzyga nazwa/zwrot ani typu liczby (dziesiętna/oktalna):
//! * [`Lexed::tokens`] to strumień bez zwrotu (początek zdania jest zwykłą nazwą,
//!   np. `GDYA`), a [`Lexed::keywords`] to kandydaci na zwrot (najdłuższy pierwszy),
//!   każdy z tokenami reszty zdania;
//! * [`Lexed::assignment`] to heurystyka z 11 §5: jest `=`/`[` na poziomie zerowym
//!   nawiasów i nie ma `:` na poziomie zerowym — wtedy przypisanie wygrywa ze zwrotem;
//! * liczby dają surowy tekst i rodzaj ([`NumKind`]); `77` (Int) to oktalna lub dziesiętna
//!   zależnie od kontekstu, `77.77.00.1` ([`NumKind::Dotted`]) to tylko oktalna.

use crate::kw6::{self, CharClass};
use crate::source::{Sentence, SrcChar};
use std::fmt;

/// Rodzaj liczby w zapisie (03 §2.1, §3.1.1, §4.1; 11 §3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumKind {
    /// Same cyfry.
    Int,
    /// Jedna kropka i/lub wykładnik `E[±]n`.
    Fraction,
    /// Co najmniej dwie kropki, bez wykładnika (oktalna `dd.dd.dd.dd`).
    Dotted,
}

/// Rodzaj tokenu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tok {
    Number(NumKind),
    /// Nazwa: litera i ciąg liter/cyfr (po usunięciu spacji).
    Name,
    /// Cyfra i ciąg liter/cyfr, który nie jest liczbą (odwołanie do etykiety: `1A`, `2A7`).
    /// `1E5` jest liczbą; parser może odczytać ją jako etykietę z [`Token::text`].
    Label,
    Plus,
    Minus,
    /// `*`
    Star,
    Slash,
    /// `◊`, `×`, `◇`
    Mul,
    LParen,
    RParen,
    Comma,
    Colon,
    Eq,
    /// `[` (także `≡`)
    LBracket,
    /// `]` i `>` (para równoważna)
    Greater,
    /// `'` i `?` (para równoważna) poza początkiem zdania
    Quote,
    /// Kropka niebędąca częścią liczby, np. `(.)`.
    Dot,
}

/// Tekst tokenu: krótkie (do 22 bajtów, czyli prawie wszystkie) leżą w samym tokenie,
/// bez alokacji; dłuższe na stercie. Zachowuje się jak `&str` (`Deref`).
#[derive(Clone)]
pub enum TokText {
    Inline { len: u8, buf: [u8; 22] },
    Heap(Box<str>),
}

impl TokText {
    fn from_chars(cs: &[C]) -> TokText {
        let mut buf = [0u8; 22];
        let mut n = 0;
        for c in cs {
            let l = c.ch.len_utf8();
            if n + l > buf.len() {
                return TokText::Heap(text_of(cs).into_boxed_str());
            }
            c.ch.encode_utf8(&mut buf[n..]);
            n += l;
        }
        TokText::Inline { len: n as u8, buf }
    }

    pub fn as_str(&self) -> &str {
        match self {
            // SAFETY: bufor wypełniono wyłącznie przez `encode_utf8` (poprawne UTF-8).
            TokText::Inline { len, buf } => unsafe {
                std::str::from_utf8_unchecked(&buf[..usize::from(*len)])
            },
            TokText::Heap(b) => b,
        }
    }
}

impl std::ops::Deref for TokText {
    type Target = str;
    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Debug for TokText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl fmt::Display for TokText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl PartialEq for TokText {
    fn eq(&self, o: &TokText) -> bool {
        self.as_str() == o.as_str()
    }
}

impl Eq for TokText {}

impl PartialEq<str> for TokText {
    fn eq(&self, o: &str) -> bool {
        self.as_str() == o
    }
}

impl PartialEq<&str> for TokText {
    fn eq(&self, o: &&str) -> bool {
        self.as_str() == *o
    }
}

impl From<&str> for TokText {
    fn from(t: &str) -> TokText {
        let b = t.as_bytes();
        if b.len() <= 22 {
            let mut buf = [0u8; 22];
            buf[..b.len()].copy_from_slice(b);
            TokText::Inline {
                len: b.len() as u8,
                buf,
            }
        } else {
            TokText::Heap(t.into())
        }
    }
}

impl From<String> for TokText {
    fn from(t: String) -> TokText {
        TokText::from(t.as_str())
    }
}

impl From<&TokText> for String {
    fn from(t: &TokText) -> String {
        t.as_str().to_string()
    }
}

/// Token z pozycją pierwszego znaku.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub tok: Tok,
    /// Tekst bez spacji, wielkimi literami, w postaci kanonicznej.
    pub text: TokText,
    pub line: u32,
    pub col: u32,
}

impl Token {
    /// Klucz nazwy lub etykiety: pierwsze `n` znaków (zmienne, bloki, etykiety: 4;
    /// funkcje, podprogramy: 3 — [G 32], 02 §10 pkt 7).
    pub fn key(&self, n: usize) -> &str {
        &self.text[..self.text.len().min(n)]
    }
}

/// Rodzaj błędu leksykalnego.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LexErrorKind {
    /// Znak niedozwolony w KW6 (`;`) [G 296].
    Forbidden(char),
    /// Znak spoza KW6 (poza komentarzem i tekstem).
    Unknown(char),
    /// Niepoprawna liczba (np. kilka kropek z wykładnikiem).
    BadNumber(String),
}

/// Błąd z numerem wiersza i kolumny źródła.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexError {
    pub line: u32,
    pub col: u32,
    pub kind: LexErrorKind,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "wiersz {}, kolumna {}: ", self.line, self.col)?;
        match &self.kind {
            LexErrorKind::Forbidden(c) => write!(f, "znak niedozwolony „{c}”"),
            LexErrorKind::Unknown(c) => write!(f, "znak spoza KW6 „{c}”"),
            LexErrorKind::BadNumber(t) => write!(f, "niepoprawna liczba „{t}”"),
        }
    }
}

impl std::error::Error for LexError {}

/// Zwroty zdań ZAM-41 (02 §6.2, 11 §3.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Keyword {
    SkoczDo,
    SkoczWedlug,
    Powtorz,
    Gdy,
    GdyBylNadmiar,
    GdyKlucz,
    Stop,
    Wroc,
    Calkowite,
    Blok,
    PiszNaBeben,
    CzytajZBebna,
    Otworz,
    Zapisz,
    Zamknij,
    Znajdz,
    Posun,
    Pobierz,
    Zmien,
    Tablica,
    TablicaOktalna,
    Tekst,
    TekstWierszy,
    Struktura,
    Podprogram,
    Rozdzial,
    Koniec,
    /// Pomijane jak komentarz [G 326–327].
    KoniecRozdzialu,
    IdzDoRozdzialu,
    JezykSas,
    JezykSako,
    Biblioteka,
    Przestaw,
    Czytaj,
    Drukuj,
    CzytajWiersz,
    DrukujWiersz,
    CzytajOktalnie,
    DrukujOktalnie,
    /// `SPACJA` i `SPACJI` [G 118].
    Spacja,
    /// `LINIA` i `LINII` [G 120].
    Linia,
    Strona,
    Podstaw,
}

/// Zwroty zapisane bez spacji (spacje są nieistotne, [G 21]). Skracanie zwrotów
/// niedozwolone (02 §6.1). `POWTORZ OD` — `OD` jest pomijalne [G 90].
const KEYWORDS: &[(&str, Keyword)] = &[
    ("SKOCZDO", Keyword::SkoczDo),
    ("SKOCZWEDLUG", Keyword::SkoczWedlug),
    ("POWTORZ", Keyword::Powtorz),
    ("POWTORZOD", Keyword::Powtorz),
    ("GDY", Keyword::Gdy),
    ("GDYBYLNADMIAR", Keyword::GdyBylNadmiar),
    ("GDYKLUCZ", Keyword::GdyKlucz),
    ("STOP", Keyword::Stop),
    ("WROC", Keyword::Wroc),
    ("CALKOWITE", Keyword::Calkowite),
    ("BLOK", Keyword::Blok),
    ("PISZNABEBENOD", Keyword::PiszNaBeben),
    ("CZYTAJZBEBNAOD", Keyword::CzytajZBebna),
    ("OTWORZ", Keyword::Otworz),
    ("ZAPISZ", Keyword::Zapisz),
    ("ZAMKNIJ", Keyword::Zamknij),
    ("ZNAJDZ", Keyword::Znajdz),
    ("POSUN", Keyword::Posun),
    ("POBIERZ", Keyword::Pobierz),
    ("ZMIEN", Keyword::Zmien),
    ("TABLICA", Keyword::Tablica),
    ("TABLICAOKTALNA", Keyword::TablicaOktalna),
    ("TEKST", Keyword::Tekst),
    ("TEKSTWIERSZY", Keyword::TekstWierszy),
    ("STRUKTURA", Keyword::Struktura),
    ("PODPROGRAM", Keyword::Podprogram),
    ("ROZDZIAL", Keyword::Rozdzial),
    ("KONIEC", Keyword::Koniec),
    ("KONIECROZDZIALU", Keyword::KoniecRozdzialu),
    ("IDZDOROZDZIALU", Keyword::IdzDoRozdzialu),
    ("JEZYKSAS", Keyword::JezykSas),
    ("JEZYKSAKO", Keyword::JezykSako),
    ("BIBLIOTEKA", Keyword::Biblioteka),
    ("PRZESTAW", Keyword::Przestaw),
    ("CZYTAJ", Keyword::Czytaj),
    ("DRUKUJ", Keyword::Drukuj),
    ("CZYTAJWIERSZ", Keyword::CzytajWiersz),
    ("DRUKUJWIERSZ", Keyword::DrukujWiersz),
    ("CZYTAJOKTALNIE", Keyword::CzytajOktalnie),
    ("DRUKUJOKTALNIE", Keyword::DrukujOktalnie),
    ("SPACJA", Keyword::Spacja),
    ("SPACJI", Keyword::Spacja),
    ("LINIA", Keyword::Linia),
    ("LINII", Keyword::Linia),
    ("STRONA", Keyword::Strona),
    ("PODSTAW", Keyword::Podstaw),
];

/// Kandydat na zwrot: zwrot, liczba pochłoniętych znaków istotnych i tokeny reszty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeywordMatch {
    pub keyword: Keyword,
    pub len: usize,
    /// Tokeny reszty: ogon `Lexed::tokens` od tego indeksu, gdy zwrot kończy się na granicy
    /// tokenu (leksyka od początku tokenu daje te same tokeny); inaczej `own`.
    from: usize,
    own: Option<Vec<Token>>,
}

/// Zdanie po leksyce.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lexed {
    /// Apostrof lub `?` na początku zdania: translacja warunkowa [G 221].
    pub conditional: bool,
    /// Tokeny całej treści; zwrot nie jest wydzielony.
    pub tokens: Vec<Token>,
    /// Kandydaci na zwrot, najdłuższy pierwszy (11 §5: najdłuższe dopasowanie).
    pub keywords: Vec<KeywordMatch>,
    /// Zdanie wygląda jak przypisanie (11 §5, [`looks_like_assignment`]).
    pub assignment: bool,
}

impl Lexed {
    /// Tokeny reszty zdania po zwrocie `k`.
    pub fn rest<'a>(&'a self, k: &'a KeywordMatch) -> &'a [Token] {
        k.own.as_deref().unwrap_or(&self.tokens[k.from..])
    }

    /// Najdłuższy zwrot, jeśli zdanie nie wygląda na przypisanie. Parser może
    /// przy niepowodzeniu spróbować dalszych kandydatów z [`Lexed::keywords`],
    /// a na końcu przypisania.
    pub fn preferred_keyword(&self) -> Option<&KeywordMatch> {
        if self.assignment {
            None
        } else {
            self.keywords.first()
        }
    }
}

/// Znak istotny po klasyfikacji.
#[derive(Clone, Copy, Debug)]
struct C {
    ch: char,
    code: u8,
    line: u32,
    col: u32,
}

fn compact_chars(body: &[SrcChar]) -> Result<Vec<C>, LexError> {
    let mut out = Vec::with_capacity(body.len());
    compact_chars_into(body, &mut out)?;
    Ok(out)
}

fn compact_chars_into(body: &[SrcChar], out: &mut Vec<C>) -> Result<(), LexError> {
    out.clear();
    out.reserve(body.len());
    for sc in body {
        // Znaki ASCII: jedno wyszukanie w tablicy (tabulator = nieistotny, S4).
        if sc.ch.is_ascii() {
            let v = kw6::ASCII_LEX[sc.ch as usize];
            if v < 64 {
                out.push(C {
                    ch: kw6::to_char(v).unwrap_or(sc.ch),
                    code: v,
                    line: sc.line,
                    col: sc.col,
                });
                continue;
            }
            if v == kw6::LEX_INSIGNIFICANT {
                continue;
            }
        }
        let err = |kind| LexError {
            line: sc.line,
            col: sc.col,
            kind,
        };
        if sc.ch == '\t' {
            continue;
        }
        let Some(code) = kw6::from_char(sc.ch) else {
            return Err(err(LexErrorKind::Unknown(sc.ch)));
        };
        match kw6::class(code) {
            CharClass::Insignificant => {}
            CharClass::Forbidden => return Err(err(LexErrorKind::Forbidden(sc.ch))),
            CharClass::Significant => {
                let code = kw6::canonical(code);
                out.push(C {
                    ch: kw6::to_char(code).unwrap_or(sc.ch),
                    code,
                    line: sc.line,
                    col: sc.col,
                });
            }
        }
    }
    Ok(())
}

fn is_letter(c: &C) -> bool {
    (21..=46).contains(&c.code)
}

fn is_digit(c: &C) -> bool {
    (48..=57).contains(&c.code)
}

fn text_of(cs: &[C]) -> String {
    let mut s = String::with_capacity(cs.len());
    s.extend(cs.iter().map(|c| c.ch));
    s
}

/// Wykładnik `E[±]cyfry` od pozycji `j` (litera `E`); zwraca koniec wykładnika.
/// Po cyfrach nie może stać litera (wtedy to nazwa/etykieta).
fn try_exponent(cs: &[C], j: usize) -> Option<usize> {
    if cs.get(j)?.ch != 'E' {
        return None;
    }
    let mut k = j + 1;
    if cs.get(k).is_some_and(|c| c.code == 4 || c.code == 8) {
        k += 1;
    }
    let digits_start = k;
    while cs.get(k).is_some_and(is_digit) {
        k += 1;
    }
    if k == digits_start || cs.get(k).is_some_and(is_letter) {
        return None;
    }
    Some(k)
}

/// Liczba, etykieta albo kropka od pozycji `i`. Zwraca (token, koniec).
fn scan_numeric(cs: &[C], i: usize) -> Result<(Tok, usize), LexError> {
    let mut j = i;
    let mut dots = 0;
    let mut digits = 0;
    while let Some(c) = cs.get(j) {
        if is_digit(c) {
            digits += 1;
        } else if c.code == 2 {
            dots += 1;
        } else {
            break;
        }
        j += 1;
    }
    if digits == 0 {
        return Ok((Tok::Dot, i + 1));
    }
    let mut end = j;
    let mut exponent = false;
    if let Some(k) = try_exponent(cs, j) {
        end = k;
        exponent = true;
    } else if dots == 0 && cs.get(j).is_some_and(is_letter) {
        // 12AB, 2A7: odwołanie do etykiety (digit + alnum).
        while cs.get(end).is_some_and(|c| is_digit(c) || is_letter(c)) {
            end += 1;
        }
        return Ok((Tok::Label, end));
    }
    let kind = match (dots, exponent) {
        (0, false) => NumKind::Int,
        (0, true) | (1, _) => NumKind::Fraction,
        (_, false) => NumKind::Dotted,
        (_, true) => {
            return Err(LexError {
                line: cs[i].line,
                col: cs[i].col,
                kind: LexErrorKind::BadNumber(text_of(&cs[i..end])),
            })
        }
    };
    Ok((Tok::Number(kind), end))
}

fn tokenize_chars(cs: &[C]) -> Result<Vec<Token>, LexError> {
    tokenize_chars_starts(cs, &mut Vec::new())
}

/// Jak [`tokenize_chars`]; `starts` dostaje indeks pierwszego znaku każdego tokenu.
fn tokenize_chars_starts(cs: &[C], starts: &mut Vec<usize>) -> Result<Vec<Token>, LexError> {
    let mut out = Vec::with_capacity(cs.len() / 2 + 1);
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let (tok, end) = match c.code {
            21..=46 => {
                let mut e = i + 1;
                while cs.get(e).is_some_and(|c| is_digit(c) || is_letter(c)) {
                    e += 1;
                }
                (Tok::Name, e)
            }
            48..=57 | 2 => scan_numeric(cs, i)?,
            4 => (Tok::Plus, i + 1),
            8 => (Tok::Minus, i + 1),
            5 => (Tok::Star, i + 1),
            9 => (Tok::Slash, i + 1),
            kw6::MUL => (Tok::Mul, i + 1),
            3 => (Tok::LParen, i + 1),
            6 => (Tok::RParen, i + 1),
            10 => (Tok::Comma, i + 1),
            11 => (Tok::Colon, i + 1),
            13 => (Tok::Eq, i + 1),
            14 => (Tok::LBracket, i + 1),
            15 => (Tok::Greater, i + 1),
            12 => (Tok::Quote, i + 1),
            _ => {
                return Err(LexError {
                    line: c.line,
                    col: c.col,
                    kind: LexErrorKind::Unknown(c.ch),
                })
            }
        };
        starts.push(i);
        out.push(Token {
            tok,
            text: TokText::from_chars(&cs[i..end]),
            line: c.line,
            col: c.col,
        });
        i = end;
    }
    Ok(out)
}

/// Tokenizuje ciąg znaków źródła (np. treść zdania bez zwrotu).
pub fn tokenize(body: &[SrcChar]) -> Result<Vec<Token>, LexError> {
    tokenize_chars(&compact_chars(body)?)
}

/// Heurystyka z 11 §5 „Kolizje nazwa↔zwrot”: przypisanie ma `=` lub `[` na poziomie
/// zerowym nawiasów i nigdy nie ma `:` na tym poziomie. Dlatego `STOP = 3`,
/// `GDYA = B` (bez `:`) to przypisania, a `GDYA = B : 1, INACZEJ 2` to zwrot `GDY`.
pub fn looks_like_assignment(tokens: &[Token]) -> bool {
    let mut depth = 0i32;
    let mut eq = false;
    for t in tokens {
        match t.tok {
            Tok::LParen => depth += 1,
            Tok::RParen => depth -= 1,
            Tok::Eq | Tok::LBracket if depth == 0 => eq = true,
            Tok::Colon if depth == 0 => return false,
            _ => {}
        }
    }
    eq
}

/// Leksyka zdania: błędy znaków, tokeny, kandydaci na zwrot (po usunięciu spacji).
pub fn lex_sentence(s: &Sentence) -> Result<Lexed, LexError> {
    thread_local! {
        /// Bufory robocze używane przy każdym zdaniu (bez alokacji na zdanie).
        static SCRATCH: std::cell::RefCell<(Vec<C>, Vec<usize>)> = const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
    }
    SCRATCH.with(|sc| {
        let (all, starts) = &mut *sc.borrow_mut();
        lex_sentence_with(s, all, starts)
    })
}

fn lex_sentence_with(
    s: &Sentence,
    all: &mut Vec<C>,
    starts: &mut Vec<usize>,
) -> Result<Lexed, LexError> {
    compact_chars_into(&s.body, all)?;
    let (conditional, cs) = match all.first() {
        Some(c) if c.code == 12 => (true, &all[1..]),
        _ => (false, &all[..]),
    };
    starts.clear();
    let tokens = tokenize_chars_starts(cs, starts)?;
    let assignment = looks_like_assignment(&tokens);
    let mut keywords: Vec<KeywordMatch> = Vec::new();
    for &(sp, keyword) in KEYWORDS {
        let len = sp.len();
        if cs.len() < len || !sp.bytes().zip(cs).all(|(b, c)| u32::from(b) == c.ch as u32) {
            continue;
        }
        let (from, own) = match starts.binary_search(&len) {
            Ok(k) => (k, None),
            Err(_) if len == cs.len() => (tokens.len(), None),
            Err(_) => match tokenize_chars(&cs[len..]) {
                Ok(t) => (0, Some(t)),
                Err(_) => continue,
            },
        };
        keywords.push(KeywordMatch {
            keyword,
            len,
            from,
            own,
        });
    }
    keywords.sort_by_key(|k| std::cmp::Reverse(k.len));
    Ok(Lexed {
        conditional,
        tokens,
        keywords,
        assignment,
    })
}

/// Co parser musi pobrać ze źródła po zdaniu (wiersze dosłowne, 02 §10 pkt 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawFollow {
    /// Nic.
    None,
    /// `n` wierszy (`Source::take_raw`): `TEKST` = 1, `TEKST WIERSZY n` = n.
    Lines(usize),
    /// Do wiersza z `*` (`Source::take_raw_until_star`): `TABLICA`, `TABLICA OKTALNA`.
    UntilStar,
    /// Do `JEZYK SAKO` (`Source::take_raw_until_jezyk_sako`): `JEZYK SAS`.
    UntilJezykSako,
}

/// Wiersze dosłowne po zdaniu ze zwrotem `kw` i tokenami reszty `rest`
/// (07 §3.5, 11 §3.5). `TEKST WIERSZY` bez poprawnej liczby (błąd 7 [G 378]) daje `None`.
pub fn raw_follow(kw: Keyword, rest: &[Token]) -> RawFollow {
    match kw {
        Keyword::Tekst => RawFollow::Lines(1),
        Keyword::TekstWierszy => {
            let n = rest
                .iter()
                .find(|t| t.tok != Tok::Colon)
                .filter(|t| t.tok == Tok::Number(NumKind::Int))
                .and_then(|t| t.text.parse::<usize>().ok());
            n.map_or(RawFollow::None, RawFollow::Lines)
        }
        Keyword::Tablica | Keyword::TablicaOktalna => RawFollow::UntilStar,
        Keyword::JezykSas => RawFollow::UntilJezykSako,
        _ => RawFollow::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::Source;

    fn lex(src: &str) -> Lexed {
        let mut s = Source::new(src);
        lex_sentence(&s.next_sentence().unwrap().unwrap()).unwrap()
    }

    fn kinds(l: &Lexed) -> Vec<Tok> {
        l.tokens.iter().map(|t| t.tok).collect()
    }

    fn texts(l: &Lexed) -> Vec<&str> {
        l.tokens.iter().map(|t| t.text.as_str()).collect()
    }

    // 02 §9 #1
    #[test]
    fn spaced_keyword() {
        let a = lex("L I N I A");
        assert_eq!(a.tokens[0].text, "LINIA");
        assert_eq!(a.preferred_keyword().unwrap().keyword, Keyword::Linia);
        assert_eq!(texts(&a), texts(&lex("LINIA")));
    }

    // 02 §9 #2
    #[test]
    fn skoczdo_forms() {
        for src in ["SKOCZDO 1A", "SKOCZ DO 1A", "skocz do 1a"] {
            let l = lex(src);
            let k = l.preferred_keyword().unwrap();
            assert_eq!(k.keyword, Keyword::SkoczDo, "{src}");
            let rest = l.rest(k);
            assert_eq!(rest.len(), 1);
            assert_eq!((rest[0].tok, rest[0].text.as_str()), (Tok::Label, "1A"));
        }
    }

    // 02 §9 #3–4
    #[test]
    fn names_by_four_chars() {
        let l = lex("ALF A = 1");
        assert_eq!(kinds(&l), [Tok::Name, Tok::Eq, Tok::Number(NumKind::Int)]);
        assert_eq!(l.tokens[0].text, "ALFA");
        assert!(l.assignment);
        assert!(l.preferred_keyword().is_none());
        let b = lex("ALFABET");
        assert_eq!(b.tokens[0].text, "ALFABET");
        assert_eq!(b.tokens[0].key(4), l.tokens[0].key(4));
        assert_eq!(b.tokens[0].key(3), "ALF");
    }

    // 11 §5: kolizje nazwa/zwrot
    #[test]
    fn keyword_name_collisions() {
        assert!(lex("GDYA=B").assignment);
        assert!(lex("STOP = 3").assignment);
        assert!(lex("LINIA = 1").assignment);
        assert!(lex("GDY (2) = 5").assignment);
        assert!(lex("A(I+1) = B").assignment);
        assert!(lex("(*A,B) = F(X)").assignment);
        assert!(lex("A [ B ] C").assignment);
        let g = lex("GDYA = B : 1, INACZEJ 2");
        assert!(!g.assignment);
        let k = g.preferred_keyword().unwrap();
        assert_eq!(k.keyword, Keyword::Gdy);
        assert_eq!(g.rest(k)[0].text, "A");
        // GDY BYL NADMIAR: najdłuższy zwrot pierwszy, GDY dalej jako kandydat
        let n = lex("GDY BYL NADMIAR : 1A, INACZEJ 2");
        assert_eq!(n.keywords[0].keyword, Keyword::GdyBylNadmiar);
        assert_eq!(n.keywords[1].keyword, Keyword::Gdy);
        // DRUKUJ (3) : A to zwrot, a DRUKUJ(3) = 1 element bloku
        assert!(!lex("DRUKUJ (3) : A").assignment);
        assert!(lex("DRUKUJ(3) = 1").assignment);
    }

    #[test]
    fn multiword_keywords() {
        let cases = [
            ("TEKST WIERSZY 2", Keyword::TekstWierszy),
            ("TABLICA OKTALNA (2) : A", Keyword::TablicaOktalna),
            ("TABLICA (2) : A", Keyword::Tablica),
            ("CZYTAJ WIERSZ : A", Keyword::CzytajWiersz),
            ("DRUKUJ OKTALNIE : A", Keyword::DrukujOktalnie),
            ("IDZ DO ROZDZIALU : 2", Keyword::IdzDoRozdzialu),
            ("PISZ NA BEBEN OD 1 : A", Keyword::PiszNaBeben),
            ("SPACJI 3", Keyword::Spacja),
            ("LINII : 5", Keyword::Linia),
            ("POWTORZ OD 1 : K = 0 (1) N", Keyword::Powtorz),
            ("JEZYK SAS", Keyword::JezykSas),
        ];
        for (src, kw) in cases {
            assert_eq!(lex(src).keywords[0].keyword, kw, "{src}");
        }
        assert_eq!(lex("CZYTAJ : A").keywords[0].keyword, Keyword::Czytaj);
    }

    #[test]
    fn numbers_03() {
        let k = |s: &str| {
            let l = lex(&format!("X={s}"));
            (l.tokens[2].tok, l.tokens[2].text.clone(), l.tokens.len())
        };
        assert_eq!(
            k("8 388 607"),
            (Tok::Number(NumKind::Int), "8388607".into(), 3)
        );
        assert_eq!(
            k("3.14"),
            (Tok::Number(NumKind::Fraction), "3.14".into(), 3)
        );
        assert_eq!(k("5."), (Tok::Number(NumKind::Fraction), "5.".into(), 3));
        assert_eq!(k(".5"), (Tok::Number(NumKind::Fraction), ".5".into(), 3));
        assert_eq!(
            k("1.5E-3"),
            (Tok::Number(NumKind::Fraction), "1.5E-3".into(), 3)
        );
        assert_eq!(k("2E3"), (Tok::Number(NumKind::Fraction), "2E3".into(), 3));
        assert_eq!(
            k("7.2e+4"),
            (Tok::Number(NumKind::Fraction), "7.2E+4".into(), 3)
        );
        assert_eq!(
            k("77.77.00.1"),
            (Tok::Number(NumKind::Dotted), "77.77.00.1".into(), 3)
        );
        // `-` to osobny token (znak liczby decyduje parser, 02 §9 #9)
        let l = lex("DRUKUJ(1):-7.2E-4");
        let rest = l.rest(&l.keywords[0]);
        assert_eq!(rest.last().unwrap().text, "7.2E-4");
        assert_eq!(rest[rest.len() - 2].tok, Tok::Minus);
    }

    #[test]
    fn labels_vs_numbers() {
        let l = lex("SKOCZ WEDLUG I-1 : 1A, NASTEPNY, 1, 2A7, 1E, 3E5");
        let r = l.rest(&l.keywords[0]);
        let lab: Vec<(Tok, &str)> = r
            .iter()
            .filter(|t| matches!(t.tok, Tok::Label | Tok::Number(_)))
            .map(|t| (t.tok, t.text.as_str()))
            .collect();
        assert_eq!(
            lab,
            [
                (Tok::Number(NumKind::Int), "1"), // z `I-1`
                (Tok::Label, "1A"),
                (Tok::Number(NumKind::Int), "1"),
                (Tok::Label, "2A7"),
                (Tok::Label, "1E"),
                (Tok::Number(NumKind::Fraction), "3E5"),
            ]
        );
    }

    #[test]
    fn dot_token() {
        let l = lex("PODSTAW : F(.)");
        assert!(l.tokens.iter().any(|t| t.tok == Tok::Dot));
    }

    // 02 §9 #17
    #[test]
    fn greater_pair() {
        let a = lex("GDY A ] B : 1A, INACZEJ NASTEPNY");
        let b = lex("GDY A > B : 1A, INACZEJ NASTEPNY");
        assert_eq!(kinds(&a), kinds(&b));
        assert!(a.tokens.iter().any(|t| t.tok == Tok::Greater));
        assert_eq!(texts(&a), texts(&b));
        let q = lex("? A = 1");
        let q2 = lex("' A = 1");
        assert!(q.conditional && q2.conditional);
        assert_eq!(q.tokens, q2.tokens);
    }

    #[test]
    fn operators_and_glyphs() {
        let l = lex("A = B ◊ C × D * E / F + G - H");
        let k = kinds(&l);
        assert_eq!(k.iter().filter(|t| **t == Tok::Mul).count(), 2);
        let l = lex("A ≡ B");
        assert_eq!(l.tokens[1].tok, Tok::LBracket);
        // wielkość liter bez znaczenia
        assert_eq!(lex("alfa=1").tokens[0].text, "ALFA");
    }

    // 02 §9 #16
    #[test]
    fn forbidden_semicolon() {
        let mut s = Source::new("  A = 1;\n");
        let e = lex_sentence(&s.next_sentence().unwrap().unwrap()).unwrap_err();
        assert_eq!(e.kind, LexErrorKind::Forbidden(';'));
        assert_eq!((e.line, e.col), (1, 8));
    }

    #[test]
    fn unknown_char_position() {
        let mut s = Source::new("A=1\nB=Ż\n");
        s.next_sentence().unwrap();
        let e = lex_sentence(&s.next_sentence().unwrap().unwrap()).unwrap_err();
        assert_eq!(e.kind, LexErrorKind::Unknown('Ż'));
        assert_eq!((e.line, e.col), (2, 3));
    }

    #[test]
    fn error_position_after_continuation() {
        let mut s = Source::new("CALKOWITE : A, -\n   B;\n");
        let e = lex_sentence(&s.next_sentence().unwrap().unwrap()).unwrap_err();
        assert_eq!((e.line, e.col), (2, 5));
    }

    // 02 §9 #18–19, 07 §3.5
    #[test]
    fn raw_follow_rules() {
        let l = lex("TEKST WIERSZY 3 :");
        let k = l.preferred_keyword().unwrap();
        assert_eq!(raw_follow(k.keyword, l.rest(k)), RawFollow::Lines(3));
        let l = lex("tekst wierszy 1:");
        let k = l.preferred_keyword().unwrap();
        assert_eq!(raw_follow(k.keyword, l.rest(k)), RawFollow::Lines(1));
        let l = lex("TEKST WIERSZY");
        let k = l.preferred_keyword().unwrap();
        assert_eq!(raw_follow(k.keyword, l.rest(k)), RawFollow::None);
        assert_eq!(raw_follow(Keyword::Tekst, &[]), RawFollow::Lines(1));
        assert_eq!(raw_follow(Keyword::Tablica, &[]), RawFollow::UntilStar);
        assert_eq!(raw_follow(Keyword::Stop, &[]), RawFollow::None);
    }

    #[test]
    fn token_positions() {
        let mut s = Source::new("1) ALF A = 12\n");
        let l = lex_sentence(&s.next_sentence().unwrap().unwrap()).unwrap();
        assert_eq!((l.tokens[0].line, l.tokens[0].col), (1, 4));
        assert_eq!(l.tokens[2].col, 12);
    }
}
