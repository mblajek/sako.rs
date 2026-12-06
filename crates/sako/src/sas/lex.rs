//! Podział wiersza wstawki na instrukcje [13 §2.1–2.2, G 339–340].

use super::SasError;
use crate::kw6::{self, CharClass};
use crate::source::RawLine;

/// Instrukcja (z etykietami) bez znaków nieistotnych, wielkimi literami.
pub(crate) struct Stmt {
    pub line: u32,
    pub text: String,
}

/// Znak nieistotny: spacja, tabulacja, a także znaki KW6 klasy nieistotnej [02 §1.1, G 339].
fn insignificant(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
        || kw6::from_char(c).is_some_and(|k| kw6::class(k) == CharClass::Insignificant)
}

/// Stan podziału wiersza po wierszu. Jedyna definicja końca wstawki: tym automatem posługują się
/// `split` i `Source::take_raw_until_jezyk_sako` [13 §2.1–2.2], więc `JEZYK SAKO` w komentarzu
/// wielowierszowym ani wewnątrz instrukcji nie kończy wstawki.
pub(crate) struct Scanner {
    out: Vec<Stmt>,
    cur: String,
    cur_line: u32,
    depth: u32,
    in_comment: bool,
    in_text: bool,
    comment_line: u32,
}

impl Scanner {
    pub(crate) fn new() -> Self {
        Scanner {
            out: Vec::new(),
            cur: String::new(),
            cur_line: 0,
            depth: 0,
            in_comment: false,
            in_text: false,
            comment_line: 0,
        }
    }

    fn flush(&mut self) {
        if !self.cur.is_empty() {
            self.out.push(Stmt {
                line: self.cur_line,
                text: std::mem::take(&mut self.cur),
            });
        }
    }

    /// Przetwarza wiersz; `true` = to wiersz `JEZYK SAKO` kończący wstawkę (nie jest przetwarzany).
    pub(crate) fn feed(&mut self, l: &RawLine) -> bool {
        if !self.in_comment && self.depth == 0 && self.cur.is_empty() {
            let sig: String = l
                .text
                .chars()
                .filter(|&c| !insignificant(c))
                .map(|c| c.to_ascii_uppercase())
                .collect();
            if sig.starts_with(':') {
                return false;
            }
            if sig.starts_with("JEZYKSAKO") {
                return true;
            }
        }
        let c: Vec<char> = l.text.chars().collect();
        let mut i = 0;
        while i < c.len() {
            let ch = c[i];
            if self.in_comment {
                if ch == '*' && c.get(i + 1) == Some(&'/') {
                    self.in_comment = false;
                    i += 1;
                }
                i += 1;
                continue;
            }
            if self.in_text {
                if !insignificant(ch) {
                    self.cur.push(ch.to_ascii_uppercase());
                    if ch == '\'' {
                        self.in_text = false;
                    }
                }
                i += 1;
                continue;
            }
            if ch == '/' && c.get(i + 1) == Some(&'*') {
                if self.depth == 0 {
                    self.flush();
                }
                self.in_comment = true;
                self.comment_line = l.no;
                i += 2;
                continue;
            }
            if insignificant(ch) {
                i += 1;
                continue;
            }
            if ch == ',' && self.depth == 0 {
                self.flush();
                i += 1;
                continue;
            }
            if self.cur.is_empty() {
                self.cur_line = l.no;
            }
            match ch {
                '\'' => self.in_text = true,
                '(' => self.depth += 1,
                ')' => self.depth = self.depth.saturating_sub(1),
                _ => {}
            }
            self.cur.push(ch.to_ascii_uppercase());
            i += 1;
        }
        // Koniec wiersza. Tekst nie przechodzi do następnego wiersza (błąd 15 przy analizie).
        self.in_text = false;
        if self.depth > 0 && !self.in_comment && self.cur.ends_with('-') {
            self.cur.pop();
            return false;
        }
        if !self.in_comment {
            self.depth = 0;
            self.flush();
        }
        false
    }

    pub(crate) fn finish(mut self) -> Result<Vec<Stmt>, SasError> {
        if self.in_comment {
            // [wniosek] G nie opisuje; niezamknięty komentarz pochłonąłby resztę programu.
            return Err(SasError::new(
                14,
                self.comment_line,
                "niezamknięty komentarz /* we wstawce",
            ));
        }
        self.flush();
        Ok(self.out)
    }
}

/// Dzieli wiersze na instrukcje. Separatory: `,`, koniec wiersza, komentarz `/* … */`
/// (także wielowierszowy); wiersz zaczynający się od `:` to komentarz SAKO, nie separator.
/// Przecinki w `'…'` i w nawiasach makrorozkazu nie dzielą; lista w nawiasach jest
/// przenoszona końcowym `-` [13 §2.10]. Analiza kończy się na wierszu `JEZYK SAKO`
/// (poza komentarzem i poza instrukcją, zob. [`Scanner`]).
pub(crate) fn split(lines: &[RawLine]) -> Result<Vec<Stmt>, SasError> {
    let mut sc = Scanner::new();
    for l in lines {
        if sc.feed(l) {
            return Ok(sc.out);
        }
    }
    sc.finish()
}

/// Odcina etykietę `IDENT)` z początku instrukcji; zwraca klucz (4 znaki) i resztę [G 339].
pub(crate) fn take_label(s: &str) -> Option<(String, &str)> {
    let b = s.as_bytes();
    if !b.first()?.is_ascii_alphabetic() {
        return None;
    }
    let n = b.iter().take_while(|c| c.is_ascii_alphanumeric()).count();
    if b.get(n) != Some(&b')') {
        return None;
    }
    Some((s[..n.min(4)].to_string(), &s[n + 1..]))
}
