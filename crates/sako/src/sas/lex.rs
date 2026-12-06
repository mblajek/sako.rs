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

/// Dzieli wiersze na instrukcje. Separatory: `,`, koniec wiersza, komentarz `/* … */`
/// (także wielowierszowy); wiersz zaczynający się od `:` to komentarz SAKO, nie separator.
/// Przecinki w `'…'` i w nawiasach makrorozkazu nie dzielą; lista w nawiasach jest
/// przenoszona końcowym `-` [13 §2.10]. Analiza kończy się na wierszu `JEZYK SAKO`.
pub(crate) fn split(lines: &[RawLine]) -> Result<Vec<Stmt>, SasError> {
    let mut out: Vec<Stmt> = Vec::new();
    let mut cur = String::new();
    let mut cur_line = 0u32;
    let mut depth = 0u32;
    let mut in_comment = false;
    let mut in_text = false;
    let mut comment_line = 0u32;

    fn flush(out: &mut Vec<Stmt>, cur: &mut String, line: u32) {
        if !cur.is_empty() {
            out.push(Stmt {
                line,
                text: std::mem::take(cur),
            });
        }
    }

    for l in lines {
        if !in_comment && depth == 0 && cur.is_empty() {
            let sig: String = l
                .text
                .chars()
                .filter(|&c| !insignificant(c))
                .map(|c| c.to_ascii_uppercase())
                .collect();
            if sig.starts_with(':') {
                continue;
            }
            if sig.starts_with("JEZYKSAKO") {
                return Ok(out);
            }
        }
        let c: Vec<char> = l.text.chars().collect();
        let mut i = 0;
        while i < c.len() {
            let ch = c[i];
            if in_comment {
                if ch == '*' && c.get(i + 1) == Some(&'/') {
                    in_comment = false;
                    i += 1;
                }
                i += 1;
                continue;
            }
            if in_text {
                if !insignificant(ch) {
                    cur.push(ch.to_ascii_uppercase());
                    if ch == '\'' {
                        in_text = false;
                    }
                }
                i += 1;
                continue;
            }
            if ch == '/' && c.get(i + 1) == Some(&'*') {
                if depth == 0 {
                    flush(&mut out, &mut cur, cur_line);
                }
                in_comment = true;
                comment_line = l.no;
                i += 2;
                continue;
            }
            if insignificant(ch) {
                i += 1;
                continue;
            }
            if ch == ',' && depth == 0 {
                flush(&mut out, &mut cur, cur_line);
                i += 1;
                continue;
            }
            if cur.is_empty() {
                cur_line = l.no;
            }
            match ch {
                '\'' => in_text = true,
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                _ => {}
            }
            cur.push(ch.to_ascii_uppercase());
            i += 1;
        }
        // Koniec wiersza. Tekst nie przechodzi do następnego wiersza (błąd 15 przy analizie).
        in_text = false;
        if depth > 0 && !in_comment && cur.ends_with('-') {
            cur.pop();
            continue;
        }
        if !in_comment {
            depth = 0;
            flush(&mut out, &mut cur, cur_line);
        }
    }
    if in_comment {
        // [wniosek] G nie opisuje; niezamknięty komentarz pochłonąłby resztę programu.
        return Err(SasError::new(
            14,
            comment_line,
            "niezamknięty komentarz /* we wstawce",
        ));
    }
    flush(&mut out, &mut cur, cur_line);
    Ok(out)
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
