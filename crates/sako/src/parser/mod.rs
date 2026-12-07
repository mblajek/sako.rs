//! Parser zdań i wyrażeń SAKO (docs/interpreter.md §2.2; 04 §9.1; 05; 07; 11 §3, §5).
//!
//! Wejściem jest tekst programu; [`parse_program`] prowadzi [`Source`], leksykę
//! ([`lexer::lex_sentence`]) i parsowanie zdań. Rozstrzyganie nazwa/zwrot wg 11 §5:
//! gdy leksyka uznała zdanie za przypisanie ([`Lexed::assignment`]), najpierw próbujemy
//! przypisania; inaczej zwrotów (najdłuższy pierwszy), a na końcu przypisania.
//! Pierwszy błąd z tej listy jest zgłaszany.
//!
//! Wyrażenia — zejście rekurencyjne wg priorytetów ZAM-41 (04 §2.2, §9.1):
//! `wyr := [±] suma`, `suma := różnica {+ różnica}`, `różnica := iloraz {- iloraz}`,
//! `iloraz := iloczyn {/ iloczyn}`, `iloczyn := potęga {◊ potęga}`,
//! `potęga := pierwotne {* pierwotne}` (wszystko lewostronnie). Znak jednoargumentowy
//! obejmuje całe wyrażenie (`-2-3` = `-(2-3)`, 04 §2.4a, [G 56–57]) i może stać
//! tylko na początku wyrażenia (także po `(`, `,`, `=`, `:`).
//!
//! Podział: `expr` (wyrażenia, shunting-yard), `stmt` (zdania; grupy zwrotów),
//! `tests`. Tu: [`ParseError`], kursor [`Cur`] i funkcje wejściowe.

use crate::ast::*;
use crate::lexer::{self, Keyword, LexError, LexErrorKind, Lexed, NumKind, RawFollow, Tok, Token};
use crate::source::{RawLine, Sentence, Source, SourceError, SrcChar};
use std::fmt;

/// Błąd parsera: źródła (wiersze), leksyki albo składni — zawsze z wierszem i kolumną.
/// Numer błędu translatora (Dodatek G) podajemy tylko tam, gdzie reguła jest jednoznaczna
/// (10 §3.1, [`ParseError::translator_code`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    Source(SourceError),
    Lex(LexError),
    /// Błąd z jednoznacznym numerem translatora [G 377–382].
    Translator {
        code: u32,
        line: u32,
        col: u32,
        message: String,
    },
    Syntax {
        line: u32,
        col: u32,
        message: String,
    },
}

impl ParseError {
    /// Numer błędu translatora (Dodatek G), jeśli jest jednoznaczny.
    pub fn translator_code(&self) -> Option<u32> {
        match self {
            ParseError::Source(e) => e.translator_code(),
            // Niepoprawna liczba [G 378, 07 §9].
            ParseError::Lex(e) => matches!(e.kind, LexErrorKind::BadNumber(_)).then_some(4),
            ParseError::Translator { code, .. } => Some(*code),
            ParseError::Syntax { .. } => None,
        }
    }

    /// (wiersz, kolumna) błędu.
    pub fn position(&self) -> (u32, u32) {
        match self {
            ParseError::Source(e) => (e.line, e.col),
            ParseError::Lex(e) => (e.line, e.col),
            ParseError::Translator { line, col, .. } => (*line, *col),
            ParseError::Syntax { line, col, .. } => (*line, *col),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Source(e) => write!(f, "{e}"),
            ParseError::Lex(e) => write!(f, "{e}"),
            ParseError::Translator {
                code,
                line,
                col,
                message,
            } => write!(f, "wiersz {line}, kolumna {col}: {message} (błąd {code})"),
            ParseError::Syntax { line, col, message } => {
                write!(f, "wiersz {line}, kolumna {col}: {message}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

impl From<SourceError> for ParseError {
    fn from(e: SourceError) -> Self {
        ParseError::Source(e)
    }
}

impl From<LexError> for ParseError {
    fn from(e: LexError) -> Self {
        ParseError::Lex(e)
    }
}

type R<T> = Result<T, ParseError>;

fn syntax<T>(line: u32, col: u32, message: impl Into<String>) -> R<T> {
    Err(ParseError::Syntax {
        line,
        col,
        message: message.into(),
    })
}

/// Czy stała całkowita (same cyfry) mieści się w Int24 (moduł <= 8 388 607).
fn int_literal_fits(text: &str) -> bool {
    let t = text.trim_start_matches('0');
    t.len() <= 7 && t.parse::<u32>().map_or(t.is_empty(), |v| v <= 8_388_607)
}

fn name_of(t: &Token) -> Name {
    Name::new(t.text.to_string(), t.line, t.col)
}

/// Maksymalne zagnieżdżenie nawiasów i wywołań funkcji w jednym wyrażeniu. Przekroczenie to
/// błąd translacji 20 (błędna składnia, 10 §„błędy translacji”). Wartość własna: źródła
/// nie podają limitu; stos translatora ZAM-41 był skończony, a program o głębszym
/// zagnieżdżeniu nie mieści się w 120-znakowych wierszach zdania w żadnym realnym przypadku.
pub const MAX_NESTING: usize = 256;

/// PO 3.5: czy dopuszczać `STOP` bez etykiety (dialekt M22/brief). Dla ZAM-41 `false`.
pub const STOP_WITHOUT_LABEL_ALLOWED: bool = false;

mod expr;
mod stmt;
#[cfg(test)]
mod tests;

use stmt::{parse_assignment, parse_keyword};

/// Kursor po tokenach zdania.
struct Cur<'a> {
    toks: &'a [Token],
    pos: usize,
    /// Pozycja za ostatnim tokenem (dla błędów „nieoczekiwany koniec”).
    eof: (u32, u32),
}

impl<'a> Cur<'a> {
    fn new(toks: &'a [Token], eof: (u32, u32)) -> Self {
        Cur { toks, pos: 0, eof }
    }

    fn peek(&self) -> Option<&'a Token> {
        self.toks.get(self.pos)
    }

    fn kind(&self) -> Option<Tok> {
        self.peek().map(|t| t.tok)
    }

    fn kind_at(&self, n: usize) -> Option<Tok> {
        self.toks.get(self.pos + n).map(|t| t.tok)
    }

    fn bump(&mut self) -> Option<&'a Token> {
        let t = self.toks.get(self.pos);
        self.pos += 1;
        t
    }

    fn eat(&mut self, k: Tok) -> bool {
        if self.kind() == Some(k) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn err<T>(&self, msg: &str) -> R<T> {
        match self.peek() {
            Some(t) => syntax(t.line, t.col, format!("{msg} (jest „{}”)", t.text)),
            None => syntax(self.eof.0, self.eof.1, format!("{msg} (koniec zdania)")),
        }
    }

    fn expect(&mut self, k: Tok, what: &str) -> R<&'a Token> {
        if self.kind() == Some(k) {
            Ok(self.bump().unwrap())
        } else {
            self.err(&format!("oczekiwano {what}"))
        }
    }

    fn expect_name(&mut self, what: &str) -> R<Name> {
        let t = self.expect(Tok::Name, what)?;
        Ok(name_of(t))
    }

    /// Zdanie musi się tu kończyć.
    fn finish(&self) -> R<()> {
        if self.pos < self.toks.len() {
            self.err("nieoczekiwany znak po końcu zdania")
        } else {
            Ok(())
        }
    }

    // ---- elementy zdań --------------------------------------------------

    fn opt_colon(&mut self) {
        self.eat(Tok::Colon);
    }
}

/// Parsuje jedno zdanie. Zwraca zdanie i informację, jakie wiersze dosłowne po nim czytać.
pub fn parse_sentence(s: &Sentence, lexed: &Lexed) -> R<(Stmt, RawFollow)> {
    if lexed.tokens.is_empty() {
        return syntax(s.line, 1, "brak treści zdania");
    }
    // Pozycja tuż za ostatnim niebiałym znakiem zdania (spacje nieistotne nie liczą się).
    let eof = s
        .body
        .iter()
        .rev()
        .find(|c| !c.ch.is_whitespace())
        .map_or((s.line, 1), |c| (c.line, c.col + 1));
    let tokens = &lexed.tokens[..];

    enum Cand<'a> {
        Assign,
        Kw(&'a lexer::KeywordMatch),
    }
    let mut cands: Vec<Cand> = Vec::new();
    if lexed.assignment {
        cands.push(Cand::Assign);
    }
    cands.extend(lexed.keywords.iter().map(Cand::Kw));
    if !lexed.assignment {
        cands.push(Cand::Assign);
    }
    let mut first_err = None;
    for cand in cands {
        let (res, follow) = match cand {
            Cand::Assign => (parse_assignment(tokens, eof), RawFollow::None),
            Cand::Kw(k) => (
                parse_keyword(k.keyword, k.len, lexed.rest(k), eof),
                lexer::raw_follow(k.keyword, lexed.rest(k)),
            ),
        };
        match res {
            Ok(stmt) => return Ok((stmt, follow)),
            Err(e) => {
                first_err.get_or_insert(e);
            }
        }
    }
    Err(first_err.expect("co najmniej kandydat „przypisanie”"))
}

fn set_raw(stmt: &mut Stmt, raw: Vec<RawLine>) {
    match stmt {
        Stmt::Tekst { lines } | Stmt::TekstWierszy { lines, .. } => *lines = raw,
        Stmt::TablicaOktalna { data, .. } => *data = raw,
        Stmt::Unsupported { raw: r, .. } | Stmt::Sas { raw: r, .. } => *r = raw,
        Stmt::Tablica { data, .. } => *data = raw,
        _ => {}
    }
}

/// Parsuje cały program (czołówka, zdania, dane). Zatrzymuje się na pierwszym błędzie.
/// Wersje zmiennych względem `CALKOWITE` rozstrzyga zgodnie z `DECLARE_AFTER_USE_IS_ERROR`.
pub fn parse_program(text: &str) -> R<Program> {
    parse_program_versioned(text, !crate::interp::DECLARE_AFTER_USE_IS_ERROR)
}

/// Jak [`parse_program`]; `versioned` = użycia nazw przed `CALKOWITE` to osobne zmienne
/// [G 65, 06 §2.3, `crate::versions`], niezależnie od stałej polityki.
pub fn parse_program_versioned(text: &str, versioned: bool) -> R<Program> {
    let mut src = Source::new(text);
    let mut sentences = Vec::new();
    while let Some(s) = src.next_sentence()? {
        let lexed = lexer::lex_sentence(&s)?;
        let (mut stmt, follow) = parse_sentence(&s, &lexed)?;
        let raw = match follow {
            RawFollow::None => Vec::new(),
            RawFollow::Lines(n) => {
                let with_count = matches!(stmt, Stmt::TekstWierszy { .. });
                src.take_raw(n, s.last_line, with_count)?
            }
            RawFollow::UntilStar => src.take_raw_until_star().0,
            RawFollow::UntilJezykSako => src.take_raw_until_jezyk_sako().0,
        };
        set_raw(&mut stmt, raw);
        sentences.push(Labeled {
            labels: s.labels,
            stars: s.stars,
            stars_after: s.stars_after,
            line: s.line,
            conditional: lexed.conditional,
            node: stmt,
        });
    }
    let mut prog = Program {
        header: src.header().to_vec(),
        sentences,
        data: src.data(),
    };
    // Użycie nazwy przed `CALKOWITE` to osobna zmienna ułamkowa [G 65, 06 §2.3].
    if versioned {
        crate::versions::resolve(&mut prog);
    }
    assign_expr_ids(&mut prog);
    Ok(prog)
}

/// Parsuje samo wyrażenie arytmetyczne (testy, narzędzia). Kolumny liczone od 1 w jednym wierszu.
pub fn parse_expression(text: &str) -> R<Expr> {
    let chars: Vec<SrcChar> = text
        .chars()
        .enumerate()
        .map(|(i, ch)| SrcChar {
            ch,
            line: 1,
            col: i as u32 + 1,
        })
        .collect();
    let toks = lexer::tokenize(&chars)?;
    let mut c = Cur::new(&toks, (1, chars.len() as u32 + 1));
    let e = c.expr()?;
    c.finish()?;
    Ok(e)
}
