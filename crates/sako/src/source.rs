//! Przygotowanie wierszy źródła: podział na zdania (02 §2–§5, §10; interpreter §2.1).
//!
//! [`Source`] działa jak kursor po wierszach fizycznych. Parser zdaniowy bierze
//! kolejne zdania przez [`Source::next_sentence`], a gdy zdanie wymaga wierszy
//! dosłownych (`TEKST`, `TEKST WIERSZY n`, dane `TABLICA`, wstawka `JEZYK SAS`),
//! pobiera je z tego samego kursora ([`Source::next_raw`] i pokrewne) — dopiero
//! potem prosi o następne zdanie. Dzięki temu wiersze surowe nie przechodzą
//! przez klasyfikację znaków (02 §10 pkt 5).
//!
//! Czołówka (wiersze do `TRANSLACJA` włącznie) i dane (po wierszu `DANE`) są
//! wydzielone bez interpretacji.

use crate::kw6::{self, CharClass};
use std::fmt;

/// Limit znaków istotnych w wierszu (02 §2, [G 17]). Spacje i inne znaki
/// nieistotne nie liczą się (PO 9.1: przyjęta wykładnia „istotnych”).
pub const MAX_SIGNIFICANT: usize = 120;

/// Znak źródła z pozycją (wiersz i kolumna liczone od 1, kolumna w znakach).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrcChar {
    pub ch: char,
    pub line: u32,
    pub col: u32,
}

/// Wiersz fizyczny źródła (bez końcowego `\r`/`\n`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawLine {
    /// Numer wiersza fizycznego (od 1).
    pub no: u32,
    pub text: String,
}

/// Etykieta z prefiksu zdania (02 §4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    /// Pełny tekst: wielkie litery, bez spacji, np. `1ALARM`.
    pub text: String,
    pub line: u32,
    pub col: u32,
}

impl Label {
    /// Klucz: 4 pierwsze znaki (identyfikujące) [G 42].
    pub fn key(&self) -> &str {
        &self.text[..self.text.len().min(4)]
    }

    /// Klucz liczbowy etykiety (do map interpretera).
    pub fn id(&self) -> crate::ast::NameKey {
        crate::ast::NameKey::from_text(&self.text)
    }
}

/// Zdanie: prefiks (etykiety, gwiazdki) i treść. Treść zachowuje znaki
/// nieistotne (spacje) oraz oryginalną wielkość liter — tym zajmuje się lexer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence {
    /// Pierwszy wiersz fizyczny treści zdania.
    pub line: u32,
    /// Ostatni wiersz fizyczny zdania (po przeniesieniach).
    pub last_line: u32,
    /// Etykiety w kolejności zapisu (także z wcześniejszych wierszy złożonych
    /// tylko z etykiet, 02 §4).
    pub labels: Vec<Label>,
    /// Liczba gwiazdek w prefiksie (wskaźnik zasięgu `POWTORZ`, 02 §4, 05 §6.2).
    pub stars: u8,
    /// Ile z `stars` stoi „po etykiecie” (`3)*)`, `* 3)`): skok na etykietę wykonuje
    /// inicjalizację zasięgu (05 §6.2 p. 7, [G 91, 95]).
    pub stars_after: u8,
    /// Treść po prefiksie, z przeniesieniami scalonymi (`,-` + NL → `,`).
    pub body: Vec<SrcChar>,
}

/// Zdanie czołówki — surowy tekst bez interpretacji (02 §6.4, 10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderSentence {
    pub line: u32,
    pub text: String,
}

/// Rodzaj błędu przygotowania wiersza.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceErrorKind {
    /// Więcej niż 120 znaków istotnych — błąd translatora nr 1 [G 378].
    LineTooLong { significant: usize },
    /// `,-` na końcu ostatniego wiersza: brak wiersza do przeniesienia.
    ContinuationAtEnd,
    /// Samotny `)` w prefiksie bez etykiety i bez gwiazdki przed nim (02 §4; N7).
    StrayParen,
    /// Za mało wierszy dosłownych dla `TEKST` (`with_count == false`) albo
    /// `TEKST WIERSZY n` (`true`): 07 §3.4–3.5 [G 125, 378].
    MissingRawLines {
        wanted: usize,
        got: usize,
        with_count: bool,
    },
}

/// Błąd z pozycją.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceError {
    pub line: u32,
    pub col: u32,
    pub kind: SourceErrorKind,
}

impl SourceError {
    /// Numer błędu translatora (Dodatek G), jeśli jest jednoznaczny.
    pub fn translator_code(&self) -> Option<u32> {
        match self.kind {
            SourceErrorKind::LineTooLong { .. } => Some(1),
            SourceErrorKind::ContinuationAtEnd | SourceErrorKind::StrayParen => None,
            // Błąd 7: niepoprawny parametr `TEKST WIERSZY` [G 378]; dla `TEKST` brak numeru.
            SourceErrorKind::MissingRawLines { with_count, .. } => with_count.then_some(7),
        }
    }
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "wiersz {}, kolumna {}: ", self.line, self.col)?;
        match &self.kind {
            SourceErrorKind::LineTooLong { significant } => write!(
                f,
                "wiersz ma {significant} znaków istotnych (limit {MAX_SIGNIFICANT}), błąd 1"
            ),
            SourceErrorKind::ContinuationAtEnd => {
                write!(f, "przeniesienie „,-” na końcu źródła")
            }
            SourceErrorKind::StrayParen => {
                write!(
                    f,
                    "samotny „)” w prefiksie zdania (bez etykiety i gwiazdki)"
                )
            }
            SourceErrorKind::MissingRawLines {
                wanted,
                got,
                with_count,
            } => {
                let what = if *with_count {
                    "TEKST WIERSZY"
                } else {
                    "TEKST"
                };
                write!(
                    f,
                    "{what}: brak wierszy tekstu (potrzeba {wanted}, jest {got})"
                )?;
                if *with_count {
                    write!(f, ", błąd 7")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for SourceError {}

fn class_of(ch: char) -> Option<CharClass> {
    kw6::from_char(ch).map(kw6::class)
}

/// Znak nieistotny wg KW6. Znaki spoza KW6 nie są nieistotne (zgłosi je lexer,
/// chyba że stoją w komentarzu lub w wierszu surowym).
///
/// Tabulator traktujemy jak spację (S4): w KW6 go nie ma, ale pliki z edytorów
/// windowsowych go zawierają. Decyzja interpretera, nie reguła G; nie dotyczy wierszy
/// surowych (`TEKST` itd.), które nie przechodzą przez tę klasyfikację.
pub(crate) fn is_insignificant(ch: char) -> bool {
    if ch.is_ascii() {
        return kw6::ASCII_LEX[ch as usize] == kw6::LEX_INSIGNIFICANT;
    }
    class_of(ch) == Some(CharClass::Insignificant)
}

/// Znaki istotne wiersza, wielkimi literami.
fn significant_upper(text: &str) -> Vec<char> {
    text.chars()
        .filter(|&c| !is_insignificant(c))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Znaki istotne wiersza, wielkimi literami (bez alokacji).
fn significant_iter(text: &str) -> impl Iterator<Item = char> + '_ {
    text.chars()
        .filter(|&c| !is_insignificant(c))
        .map(|c| c.to_ascii_uppercase())
}

fn is_blank(text: &str) -> bool {
    text.chars().all(is_insignificant)
}

/// Czy wiersz kończy czołówkę: `TRANSLACJA` lub `TRANSLACJA : …` (02 §6.4).
/// `ZAPISZ` też kończy czołówkę, ale programu po nim nie interpretujemy (10).
fn is_translacja(sig: &[char]) -> bool {
    let s: String = sig.iter().collect();
    s == "TRANSLACJA" || s.starts_with("TRANSLACJA:")
}

/// Początki zdań programu: ich obecność przed `TRANSLACJA` oznacza, że to nie czołówka (S1).
const PROGRAM_STARTS: &[&str] = &[
    "TEKST",
    "CZYTAJ",
    "DRUKUJ",
    "STOP",
    "GDY",
    "SKOCZ",
    "POWTORZ",
    "CALKOWITE",
    "BLOK",
    "LINIA",
    "SPACJA",
    "STRONA",
    "KONIEC",
    "TABLICA",
    "JEZYKSAS",
    "DANE",
];

/// Czy wiersz (znaki istotne) wygląda na zdanie programu, a nie czołówki (02 §6.4):
/// zaczyna się zwrotem programu albo jest przypisaniem (`=` przed `:`/`;`, litera na początku).
fn looks_like_program(sig: &[char]) -> bool {
    let s: String = sig.iter().collect();
    if PROGRAM_STARTS.iter().any(|p| s.starts_with(p)) {
        return true;
    }
    s.starts_with(|c: char| c.is_ascii_alphabetic())
        && s.find('=').is_some_and(|eq| !s[..eq].contains([':', ';']))
}

/// Indeks wiersza `TRANSLACJA` kończącego czołówkę. Czołówka to wiersze przed pierwszym
/// zdaniem programu (S1): `TRANSLACJA` w wierszu surowym `TEKST` albo w danych po `DANE`
/// nie liczy się. Szukamy do pierwszego wiersza wyglądającego na program.
fn find_header_end(text: &str, lines: &[Line]) -> Option<usize> {
    for (i, l) in lines.iter().enumerate() {
        let sig = significant_upper(l.of(text));
        if is_translacja(&sig) {
            return Some(i);
        }
        if looks_like_program(&sig) {
            return None;
        }
    }
    None
}

/// Wiersz fizyczny jako zakres bajtów w tekście źródła (bez kopiowania każdego wiersza).
#[derive(Clone, Copy, Debug)]
struct Line {
    no: u32,
    start: u32,
    end: u32,
}

impl Line {
    fn of(self, text: &str) -> &str {
        &text[self.start as usize..self.end as usize]
    }

    fn raw(self, text: &str) -> RawLine {
        RawLine {
            no: self.no,
            text: self.of(text).to_string(),
        }
    }
}

/// Kursor po źródle programu.
#[derive(Clone, Debug)]
pub struct Source {
    /// Tekst źródła bez BOM (jedna kopia); wiersze to zakresy w nim.
    text: String,
    lines: Vec<Line>,
    header: Vec<HeaderSentence>,
    pos: usize,
    data_from: Option<usize>,
}

impl Source {
    /// Tworzy źródło z tekstu. Wiersze dzielone po `\n`, końcowe `\r` obcinane.
    /// Jeśli któryś wiersz to `TRANSLACJA` (po usunięciu spacji), wszystko do
    /// niego włącznie jest czołówką ([`Source::header`]); inaczej czołówki nie ma.
    pub fn new(text: &str) -> Source {
        // Wiodący BOM UTF-8 nie jest znakiem programu (S4).
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut lines: Vec<Line> = Vec::with_capacity(text.len() / 24 + 1);
        for (i, l) in text.split('\n').enumerate() {
            let start = l.as_ptr() as usize - text.as_ptr() as usize;
            let l = l.strip_suffix('\r').unwrap_or(l);
            lines.push(Line {
                no: i as u32 + 1,
                start: start as u32,
                end: (start + l.len()) as u32,
            });
        }
        if text.is_empty() || text.ends_with('\n') {
            lines.pop();
        }
        let header_end = find_header_end(text, &lines);
        let mut header = Vec::new();
        let mut pos = 0;
        if let Some(end) = header_end {
            header = Self::build_header(text, &lines[..=end]);
            pos = end + 1;
        }
        Source {
            text: text.to_string(),
            lines,
            header,
            pos,
            data_from: None,
        }
    }

    /// Czołówka: surowe zdania (wiersze z przeniesieniami `,-` scalonymi,
    /// bez pustych i bez komentarzy `:`), ostatnie to `TRANSLACJA`.
    /// Zdania rozdzielone `;` w jednym wierszu nie są dzielone.
    pub fn header(&self) -> &[HeaderSentence] {
        &self.header
    }

    fn build_header(text: &str, lines: &[Line]) -> Vec<HeaderSentence> {
        let mut out: Vec<HeaderSentence> = Vec::new();
        let mut open: Option<HeaderSentence> = None;
        for l in lines {
            let t = l.of(text).trim();
            if t.is_empty() {
                continue;
            }
            let mut cur = match open.take() {
                Some(mut h) => {
                    h.text.push_str(t);
                    h
                }
                None => {
                    if t.starts_with(':') {
                        continue;
                    }
                    HeaderSentence {
                        line: l.no,
                        text: t.to_string(),
                    }
                }
            };
            let compact: String = cur.text.chars().filter(|c| !c.is_whitespace()).collect();
            if compact.ends_with(",-") {
                let cut = cur.text.rfind('-').unwrap_or(cur.text.len());
                cur.text.truncate(cut);
                open = Some(cur);
            } else {
                out.push(cur);
            }
        }
        out.extend(open);
        out
    }

    /// Dane po wierszu `DANE` (surowy tekst, każdy wiersz zakończony `\n`).
    /// Dostępne dopiero, gdy [`Source::next_sentence`] doszło do tego wiersza.
    pub fn data(&self) -> Option<String> {
        let from = self.data_from?;
        let mut s = String::new();
        for l in &self.lines[from..] {
            s.push_str(l.of(&self.text));
            s.push('\n');
        }
        Some(s)
    }

    /// Czy kursor jest na końcu (źródło wyczerpane lub trafiono na `DANE`).
    pub fn at_end(&self) -> bool {
        self.pos >= self.lines.len()
    }

    /// Numer następnego wiersza fizycznego do przeczytania.
    pub fn position(&self) -> Option<u32> {
        self.lines.get(self.pos).map(|l| l.no)
    }

    /// Następne zdanie albo `None` na końcu źródła lub przed wierszem `DANE`.
    ///
    /// Pomija wiersze puste i komentarze (02 §2, §5). Scala przeniesienia
    /// `,-` (02 §2). Wydziela etykiety i gwiazdki z początku (02 §4).
    /// Wiersz złożony wyłącznie z etykiet/gwiazdek przekazuje do następnego zdania.
    pub fn next_sentence(&mut self) -> Result<Option<Sentence>, SourceError> {
        let mut labels: Vec<Label> = Vec::new();
        let mut stars: u32 = 0;
        let mut stars_after: u32 = 0;
        loop {
            // 1. Pominięcie pustych i komentarzy, wykrycie DANE.
            let first = loop {
                let Some(line) = self.lines.get(self.pos) else {
                    return Ok(self.leftover(labels, stars, stars_after));
                };
                let mut sig = significant_iter(line.of(&self.text));
                let Some(c0) = sig.next() else {
                    self.pos += 1;
                    continue;
                };
                let c1 = sig.next();
                // Komentarz: `:` lub `K)` jako pierwsze znaki istotne (02 §5, [G 177]).
                if c0 == ':' || (c0 == 'K' && c1 == Some(')')) {
                    self.pos += 1;
                    continue;
                }
                // Separator danych: `DANE` albo `DANE:` (jak pierwszy wiersz arkuszy danych SB, np. SB 54).
                if c0 == 'D' {
                    let rest: Vec<char> = c1.into_iter().chain(sig.take(5)).collect();
                    if rest == ['A', 'N', 'E'] || rest == ['A', 'N', 'E', ':'] {
                        self.data_from = Some(self.pos + 1);
                        self.pos = self.lines.len();
                        return Ok(self.leftover(labels, stars, stars_after));
                    }
                }
                break self.pos;
            };

            // 2. Zebranie zdania z przeniesieniami.
            let start_line = self.lines[first].no;
            let mut body: Vec<SrcChar> = Vec::with_capacity(
                self.lines[first].end as usize - self.lines[first].start as usize,
            );
            let mut last_line: u32;
            loop {
                let line = &self.lines[self.pos];
                last_line = line.no;
                let line_no = line.no;
                let text = line.of(&self.text);
                // Jedno przejście: pozycje dwóch ostatnich znaków istotnych i limit 02 §2.
                let mut count = 0usize;
                let (mut last, mut prev): (Option<usize>, Option<usize>) = (None, None);
                let (mut last_ch, mut prev_ch) = ('\0', '\0');
                for (i, ch) in text.chars().enumerate() {
                    if !is_insignificant(ch) {
                        count += 1;
                        if count == MAX_SIGNIFICANT + 1 {
                            return Err(SourceError {
                                line: line_no,
                                col: i as u32 + 1,
                                kind: SourceErrorKind::LineTooLong {
                                    significant: text
                                        .chars()
                                        .filter(|&c| !is_insignificant(c))
                                        .count(),
                                },
                            });
                        }
                        prev = last;
                        prev_ch = last_ch;
                        last = Some(i);
                        last_ch = ch;
                    }
                }
                self.pos += 1;
                let mut chars = text.chars();
                let continued = prev.is_some() && last_ch == '-' && prev_ch == ',';
                let skip = if continued { last } else { None };
                body.reserve(text.len());
                body.extend(chars.by_ref().enumerate().filter_map(|(i, ch)| {
                    (Some(i) != skip).then_some(SrcChar {
                        ch,
                        line: line_no,
                        col: i as u32 + 1,
                    })
                }));
                if !continued {
                    break;
                }
                // Następny niepusty wiersz (02 §10 pkt 4).
                while self
                    .lines
                    .get(self.pos)
                    .is_some_and(|l| is_blank(l.of(&self.text)))
                {
                    self.pos += 1;
                }
                if self.pos >= self.lines.len() {
                    let last = body.last().copied().unwrap_or(SrcChar {
                        ch: ',',
                        line: last_line,
                        col: 1,
                    });
                    return Err(SourceError {
                        line: last.line,
                        col: last.col,
                        kind: SourceErrorKind::ContinuationAtEnd,
                    });
                }
            }

            // 3. Prefiks: gwiazdki i etykiety.
            let rest = Self::split_prefix(&body, &mut labels, &mut stars, &mut stars_after)?;
            body.drain(..rest);
            if body.iter().all(|c| is_insignificant(c.ch)) {
                // Same etykiety/gwiazdki: dotyczą następnego zdania (02 §4).
                continue;
            }
            return Ok(Some(Sentence {
                line: start_line,
                last_line,
                labels,
                stars: stars.min(255) as u8,
                stars_after: stars_after.min(255) as u8,
                body,
            }));
        }
    }

    /// Zdanie z samymi etykietami na końcu źródła (parser zgłosi brak treści).
    fn leftover(&self, labels: Vec<Label>, stars: u32, stars_after: u32) -> Option<Sentence> {
        if labels.is_empty() && stars == 0 {
            return None;
        }
        let line = labels.last().map_or(0, |l| l.line);
        Some(Sentence {
            line,
            last_line: line,
            labels,
            stars: stars.min(255) as u8,
            stars_after: stars_after.min(255) as u8,
            body: Vec::new(),
        })
    }

    /// Odczytuje prefiks `{ '*' | etykieta ')' }*`; zwraca indeks początku treści.
    /// Etykieta zaczyna się cyfrą (dzięki temu `K)` to nie etykieta, 02 §10 pkt 6).
    /// Samotny `)` dopuszczamy tylko tuż po gwiazdce (`*)`, `**)`, 02 §4); inaczej błąd (N7).
    fn split_prefix(
        body: &[SrcChar],
        labels: &mut Vec<Label>,
        stars: &mut u32,
        stars_after: &mut u32,
    ) -> Result<usize, SourceError> {
        let mut i = 0;
        let mut after_star = false;
        loop {
            let mut j = i;
            while j < body.len() && is_insignificant(body[j].ch) {
                j += 1;
            }
            let Some(c) = body.get(j) else { return Ok(j) };
            let was_star = std::mem::replace(&mut after_star, false);
            match c.ch {
                '*' => {
                    *stars += 1;
                    // „Po etykiecie”: gwiazdka za etykietą albo ciąg gwiazdek bez `)` (`* 3)`).
                    let mut k = j + 1;
                    while body
                        .get(k)
                        .is_some_and(|c| is_insignificant(c.ch) || c.ch == '*')
                    {
                        k += 1;
                    }
                    if !labels.is_empty() || body.get(k).is_none_or(|c| c.ch != ')') {
                        *stars_after += 1;
                    }
                    i = j + 1;
                    after_star = true;
                }
                ')' if was_star => i = j + 1,
                ')' => {
                    return Err(SourceError {
                        line: c.line,
                        col: c.col,
                        kind: SourceErrorKind::StrayParen,
                    })
                }
                d if d.is_ascii_digit() => {
                    let mut text = String::new();
                    let mut k = j;
                    while k < body.len() {
                        let ch = body[k].ch;
                        if is_insignificant(ch) {
                            k += 1;
                        } else if ch.is_ascii_alphanumeric() {
                            text.push(ch.to_ascii_uppercase());
                            k += 1;
                        } else {
                            break;
                        }
                    }
                    if body.get(k).is_some_and(|c| c.ch == ')') {
                        labels.push(Label {
                            text,
                            line: c.line,
                            col: c.col,
                        });
                        i = k + 1;
                    } else {
                        return Ok(i);
                    }
                }
                _ => return Ok(i),
            }
        }
    }

    /// Następny wiersz fizyczny dosłownie (bez pomijania pustych i komentarzy),
    /// dla `TEKST` i podobnych (02 §2, 07 §3). `None` na końcu źródła.
    pub fn next_raw(&mut self) -> Option<RawLine> {
        let l = self.lines.get(self.pos)?.raw(&self.text);
        self.pos += 1;
        Some(l)
    }

    /// `n` następnych wierszy dosłownie (`TEKST WIERSZY n`; `TEKST` = 1). Puste wiersze
    /// liczą się [G 125]. Gdy źródło ma mniej wierszy, błąd (07 §3.4–3.5; W1, N3):
    /// `line` to wiersz zdania, `with_count` odróżnia `TEKST WIERSZY` (błąd 7).
    pub fn take_raw(
        &mut self,
        n: usize,
        line: u32,
        with_count: bool,
    ) -> Result<Vec<RawLine>, SourceError> {
        let end = self.pos.saturating_add(n).min(self.lines.len());
        let got = end - self.pos;
        if got < n {
            return Err(SourceError {
                line,
                col: 1,
                kind: SourceErrorKind::MissingRawLines {
                    wanted: n,
                    got,
                    with_count,
                },
            });
        }
        let v = self.lines[self.pos..end]
            .iter()
            .map(|l| l.raw(&self.text))
            .collect();
        self.pos = end;
        Ok(v)
    }

    /// Wiersze dosłowne do wiersza zaczynającego się od `*` włącznie (dane
    /// `TABLICA`, 02 §10 pkt 5). Flaga `true` = znaleziono terminator.
    pub fn take_raw_until_star(&mut self) -> (Vec<RawLine>, bool) {
        self.take_raw_until(|sig| sig.first() == Some(&'*'))
    }

    /// Wiersze dosłowne do wiersza `JEZYK SAKO` włącznie (wstawka SAS, 13). Koniec wstawki wyznacza
    /// ten sam automat co `sas::lex::split` (`JEZYK SAKO` w komentarzu `/* … */` go nie kończy).
    pub fn take_raw_until_jezyk_sako(&mut self) -> (Vec<RawLine>, bool) {
        let mut sc = crate::sas::lex::Scanner::new();
        let mut out = Vec::new();
        while let Some(l) = self.next_raw() {
            let done = sc.feed(&l);
            out.push(l);
            if done {
                return (out, true);
            }
        }
        (out, false)
    }

    fn take_raw_until(&mut self, stop: impl Fn(&[char]) -> bool) -> (Vec<RawLine>, bool) {
        let mut out = Vec::new();
        while let Some(l) = self.next_raw() {
            let done = stop(&significant_upper(&l.text));
            out.push(l);
            if done {
                return (out, true);
            }
        }
        (out, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body_text(s: &Sentence) -> String {
        s.body.iter().map(|c| c.ch).collect()
    }

    fn sentences(src: &str) -> Vec<Sentence> {
        let mut s = Source::new(src);
        let mut v = Vec::new();
        while let Some(x) = s.next_sentence().unwrap() {
            v.push(x);
        }
        v
    }

    // 02 §9 #7
    #[test]
    fn two_labels_one_sentence() {
        let v = sentences("1A) 2B) A = 1\n");
        assert_eq!(v.len(), 1);
        let keys: Vec<&str> = v[0].labels.iter().map(|l| l.key()).collect();
        assert_eq!(keys, ["1A", "2B"]);
        assert_eq!(body_text(&v[0]).trim(), "A = 1");
    }

    // 02 §9 #5
    #[test]
    fn label_key_is_four_chars() {
        for src in ["1 ALA)X=1", "1ALA)X=1", "1ALARM)X=1", "1 a l a r m ) X=1"] {
            let v = sentences(src);
            assert_eq!(v[0].labels[0].key(), "1ALA", "{src}");
        }
        assert_eq!(sentences("1ALARM)X=1")[0].labels[0].text, "1ALARM");
    }

    // 02 §9 #6: `1.)` nie jest etykietą, `A12)` też nie (zaczyna się literą).
    #[test]
    fn invalid_labels_are_not_labels() {
        for src in ["1.)X=1", "A12)X=1"] {
            let v = sentences(src);
            assert!(v[0].labels.is_empty(), "{src}");
        }
    }

    // 02 §4, [G 91]: gwiazdki przed i po etykiecie.
    #[test]
    fn stars_and_labels() {
        let v = sentences("*1)drukuj(5.3):z(k)");
        assert_eq!((v[0].stars, v[0].labels.len()), (1, 1));
        assert_eq!(body_text(&v[0]), "drukuj(5.3):z(k)");
        let v = sentences("**2)A=1");
        assert_eq!((v[0].stars, v[0].labels[0].text.as_str()), (2, "2"));
        let v = sentences("* 3) A=1");
        assert_eq!((v[0].stars, v[0].labels[0].text.as_str()), (1, "3"));
        let v = sentences("* * 1A)X=1");
        let w = sentences("1A)* *X=1");
        assert_eq!((v[0].stars, w[0].stars), (2, 2));
        assert_eq!(v[0].labels[0].key(), w[0].labels[0].key());
        let v = sentences("**)POWTORZ 1: I=1(1)3");
        assert_eq!((v[0].stars, v[0].labels.len()), (2, 0));
    }

    // 02 §4: etykieta w osobnym wierszu dotyczy następnego zdania.
    #[test]
    fn label_on_own_line() {
        let v = sentences("111a)\n\n: komentarz\nSTOP\n");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].labels[0].text, "111A");
        assert_eq!(v[0].line, 4);
    }

    // 02 §9 #11–13
    #[test]
    fn comments_skipped() {
        let v =
            sentences("K) TO JEST KOMENTARZ\n : TO TEŻ JEST\n: :   - WSTAWKA -\nk) mały\nSTOP\n");
        assert_eq!(v.len(), 1);
        assert_eq!(body_text(&v[0]), "STOP");
        assert_eq!(v[0].line, 5);
    }

    // 02 §9 #15
    #[test]
    fn blank_lines_skipped() {
        // S4: tabulator to znak nieistotny, więc wiersz z samym `\t` jest pusty.
        let v = sentences("\n   \n\t\nA=1\n");
        assert_eq!(v.len(), 1);
        let v = sentences("\n   \n\nA=1\n");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].line, 4);
    }

    // 02 §9 #8
    #[test]
    fn continuation_calkowite() {
        let v = sentences("CALKOWITE : A1,A2,A3, -\n            B1,K,L, -\n            Z\n");
        assert_eq!(v.len(), 1);
        let compact: String = body_text(&v[0]).chars().filter(|c| *c != ' ').collect();
        assert_eq!(compact, "CALKOWITE:A1,A2,A3,B1,K,L,Z");
        assert_eq!((v[0].line, v[0].last_line), (1, 3));
        // pozycje znaków z kolejnych wierszy
        assert_eq!(v[0].body.last().unwrap().line, 3);
    }

    // 02 §9 #9: `,-` na końcu to przeniesienie, `-241` to liczba ujemna.
    #[test]
    fn continuation_drukuj() {
        let v = sentences("DRUKUJ (4) : 5,17,-241,-\n             4321,100\n");
        let compact: String = body_text(&v[0]).chars().filter(|c| *c != ' ').collect();
        assert_eq!(compact, "DRUKUJ(4):5,17,-241,4321,100");
    }

    // 02 §9 #10
    #[test]
    fn continuation_skoczwedlug() {
        let v = sentences("SKOCZ WEDLUG I-1 : 1A, NASTEPNY, 1,2A7,-\n NASTEPNY, 1A\nSTOP\n");
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].last_line, 2);
        assert_eq!(v[1].line, 3);
    }

    #[test]
    fn continuation_at_end_is_error() {
        let mut s = Source::new("A=1,-\n\n");
        let e = s.next_sentence().unwrap_err();
        assert_eq!(e.kind, SourceErrorKind::ContinuationAtEnd);
    }

    // 02 §9 #14
    #[test]
    fn line_limit_120_significant() {
        let exact = format!("A=1{}", "+1".repeat(58) + "+"); // 120
        assert_eq!(exact.len(), 120);
        let mut s = Source::new(&format!("{exact}\n"));
        assert!(s.next_sentence().is_ok());

        let long = "A=1".to_string() + &"+1".repeat(59); // 3 + 118 = 121
        assert_eq!(long.len(), 121);
        let mut s = Source::new(&format!("{long}\n"));
        let e = s.next_sentence().unwrap_err();
        assert_eq!(e.kind, SourceErrorKind::LineTooLong { significant: 121 });
        assert_eq!((e.line, e.col, e.translator_code()), (1, 121, Some(1)));
        // spacje się nie liczą
        let spaced = "A = 1".to_string() + &" + 1".repeat(58); // 3 + 116 = 119 istotnych
        let mut s = Source::new(&format!("{spaced}{}\n", " ".repeat(50)));
        assert!(s.next_sentence().is_ok());
    }

    // 02 §9 #18–19: wiersze dosłowne po TEKST, także pusty.
    #[test]
    fn raw_lines_after_tekst() {
        let mut s = Source::new("TEKST\n  TO  JEST  TE\nTEKST\n\nMOWA\nSTOP\n");
        let t = s.next_sentence().unwrap().unwrap();
        assert_eq!(body_text(&t), "TEKST");
        assert_eq!(s.next_raw().unwrap().text, "  TO  JEST  TE");
        s.next_sentence().unwrap().unwrap();
        let r = s.next_raw().unwrap();
        assert_eq!((r.no, r.text.as_str()), (4, ""));
        let m = s.next_sentence().unwrap().unwrap();
        assert_eq!(body_text(&m), "MOWA");
        assert_eq!(body_text(&s.next_sentence().unwrap().unwrap()), "STOP");
        assert!(s.next_sentence().unwrap().is_none());
    }

    #[test]
    fn raw_until_star() {
        let mut s = Source::new("TABLICA(2):A\n1 2\nA(1)=3\n*\nSTOP\n");
        s.next_sentence().unwrap().unwrap();
        let (v, ok) = s.take_raw_until_star();
        assert!(ok);
        assert_eq!(v.len(), 3);
        assert_eq!(body_text(&s.next_sentence().unwrap().unwrap()), "STOP");
    }

    #[test]
    fn header_and_data() {
        let src = "p:sako,program,zako;\n: komentarz\nt:przyklad,-\n nr 2.\ntranslacja\nA=1\nKONIEC\nDANE\n1 2\n3\n";
        let mut s = Source::new(src);
        let h: Vec<(u32, &str)> = s
            .header()
            .iter()
            .map(|h| (h.line, h.text.as_str()))
            .collect();
        assert_eq!(
            h,
            [
                (1, "p:sako,program,zako;"),
                (3, "t:przyklad,nr 2."),
                (5, "translacja")
            ]
        );
        assert_eq!(body_text(&s.next_sentence().unwrap().unwrap()), "A=1");
        assert_eq!(body_text(&s.next_sentence().unwrap().unwrap()), "KONIEC");
        assert!(s.next_sentence().unwrap().is_none());
        assert_eq!(s.data().unwrap(), "1 2\n3\n");
    }

    #[test]
    fn data_separator_with_colon() {
        let mut s = Source::new("A=1\nKONIEC\nDANE :\n5\n");
        assert_eq!(body_text(&s.next_sentence().unwrap().unwrap()), "A=1");
        assert_eq!(body_text(&s.next_sentence().unwrap().unwrap()), "KONIEC");
        assert!(s.next_sentence().unwrap().is_none());
        assert_eq!(s.data().unwrap(), "5\n");
    }

    #[test]
    fn no_header_no_data() {
        let mut s = Source::new("LINIA\nSTOP\n");
        assert!(s.header().is_empty());
        s.next_sentence().unwrap();
        s.next_sentence().unwrap();
        assert!(s.next_sentence().unwrap().is_none());
        assert_eq!(s.data(), None);
    }

    // S4: BOM i tabulator.
    #[test]
    fn bom_and_tab() {
        let v = sentences("\u{feff}\tA = 1\n");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].line, 1);
    }

    // W1, N3: za mało wierszy to błąd, bez paniki przy ogromnym n.
    #[test]
    fn take_raw_too_few_lines() {
        let mut s = Source::new("a\nb\n");
        let e = s.take_raw(usize::MAX, 1, true).unwrap_err();
        assert_eq!(e.translator_code(), Some(7));
        let mut s = Source::new("");
        let e = s.take_raw(1, 1, false).unwrap_err();
        assert_eq!(e.translator_code(), None);
        let mut s = Source::new("a\nb\n");
        assert_eq!(s.take_raw(2, 1, true).unwrap().len(), 2);
    }

    // S1: `TRANSLACJA` w wierszu surowym TEKST albo w danych nie jest czołówką.
    #[test]
    fn translacja_only_in_header() {
        let s = Source::new("TEKST\ntranslacja\nSTOP 1A\n");
        assert!(s.header().is_empty());
        let s = Source::new("CZYTAJ A\nKONIEC\nDANE\ntranslacja\n");
        assert!(s.header().is_empty());
        let s = Source::new("A=1\ntranslacja\n");
        assert!(s.header().is_empty());
    }

    // N7: samotny `)` w prefiksie to błąd, `*)` nie.
    #[test]
    fn stray_paren() {
        assert_eq!(
            Source::new(")A=1").next_sentence().unwrap_err().kind,
            SourceErrorKind::StrayParen
        );
        assert!(Source::new("1A) )A=1").next_sentence().is_err());
        assert!(Source::new("**)A=1").next_sentence().is_ok());
    }
}
