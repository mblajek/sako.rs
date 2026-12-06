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

/// Błąd 57: zła lista parametrów `JEZYK SAS` [G 380].
fn bad_sas_list(c: &Cur<'_>) -> R<Stmt> {
    Err(ParseError::Translator {
        code: 57,
        line: c.peek().map_or(c.eof.0, |t| t.line),
        col: c.peek().map_or(c.eof.1, |t| t.col),
        message: "zła lista parametrów JEZYK SAS".into(),
    })
}

/// Czy stała całkowita (same cyfry) mieści się w Int24 (moduł <= 8 388 607).
fn int_literal_fits(text: &str) -> bool {
    let t = text.trim_start_matches('0');
    t.len() <= 7 && t.parse::<u32>().map_or(t.is_empty(), |v| v <= 8_388_607)
}

fn name_of(t: &Token) -> Name {
    Name {
        text: t.text.clone(),
        line: t.line,
        col: t.col,
    }
}

/// Maksymalne zagnieżdżenie nawiasów i wywołań funkcji w jednym wyrażeniu. Przekroczenie to
/// błąd translacji 20 (błędna składnia, 10 §„błędy translacji”). Wartość własna: źródła
/// nie podają limitu; stos translatora ZAM-41 był skończony, a program o głębszym
/// zagnieżdżeniu nie mieści się w 120-znakowych wierszach zdania w żadnym realnym przypadku.
pub const MAX_NESTING: usize = 256;

fn nesting_error(t: &Token) -> ParseError {
    ParseError::Translator {
        code: 20,
        line: t.line,
        col: t.col,
        message: format!("zagnieżdżenie nawiasów głębsze niż {MAX_NESTING}"),
    }
}

/// Element stosu operatorów shunting-yard.
enum Op {
    Bin {
        op: BinOp,
        line: u32,
        col: u32,
    },
    /// Znak jednoargumentowy: ma najniższy priorytet, więc zdejmuje się go dopiero na końcu grupy.
    Sign {
        neg: bool,
        line: u32,
        col: u32,
    },
    /// Znacznik `(`.
    Paren,
    /// Znacznik `NAZWA(` z dotychczasowymi argumentami.
    Call {
        name: Name,
        args: Vec<ArgSpec>,
    },
}

impl Op {
    fn into_item(self) -> Item {
        match self {
            Op::Bin { op, line, col } => Item::Bin { op, line, col },
            Op::Sign {
                neg: true,
                line,
                col,
            } => Item::Neg { line, col },
            Op::Sign {
                neg: false,
                line,
                col,
            } => Item::Pos { line, col },
            Op::Paren | Op::Call { .. } => unreachable!("znacznik grupy nie trafia do RPN"),
        }
    }
}

/// Najbliższy znacznik grupy na stosie operatorów.
fn innermost_group(ops: &[Op]) -> Option<&Op> {
    ops.iter()
        .rev()
        .find(|o| matches!(o, Op::Paren | Op::Call { .. }))
}

/// Przenosi działania i znaki do wyniku aż do znacznika grupy (znacznik zostaje).
fn flush_to_group(ops: &mut Vec<Op>, out: &mut Vec<Item>) {
    while let Some(op) = ops.pop() {
        if matches!(op, Op::Paren | Op::Call { .. }) {
            ops.push(op);
            return;
        }
        out.push(op.into_item());
    }
}

/// `NAZWA ( … )`: funkcja standardowa po nazwie, inaczej element bloku (04 §9.1);
/// argumenty specjalne lub brak argumentów to wywołanie funkcji definiowanej.
fn call_item(name: Name, args: Vec<ArgSpec>) -> Item {
    if args.is_empty() || args.iter().any(|a| !matches!(a, ArgSpec::Expr)) {
        Item::UserCall { name, args }
    } else if is_standard_function(&name.text) {
        Item::Call {
            argc: args.len(),
            func: name,
        }
    } else {
        Item::Index {
            argc: args.len(),
            name,
        }
    }
}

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

    // ---- wyrażenia ------------------------------------------------------

    /// `wyr := [±] suma` (04 §9.1) algorytmem shunting-yard; wynik w RPN, bez rekurencji.
    ///
    /// Stos operatorów trzyma działania, znaki jednoargumentowe oraz znaczniki otwartych
    /// grup: `(` i `NAZWA(`. Przecinek na poziomie nawiasu wywołania zamyka kolejny argument
    /// (zliczanie argumentów, `argc`). Wyrażenie kończy się na pierwszym tokenie, który nie
    /// pasuje (np. `)` lub `,` poza nawiasem), o czym decyduje wołający.
    fn expr(&mut self) -> R<Expr> {
        let mut out: Vec<Item> = Vec::new();
        let mut ops: Vec<Op> = Vec::new();
        // Liczba otwartych grup (nawiasów i wywołań) — limit MAX_NESTING.
        let mut depth = 0usize;
        // Czekamy na operand (inaczej na działanie lub zamknięcie).
        let mut operand = true;
        // Początek (pod)wyrażenia: tu wolno postawić znak [G 57, 04 §1.3].
        let mut start = true;
        // Pierwszy token argumentu wywołania: dopuszczalne `*A`, `F()`, `.` [G 180].
        let mut arg_start = false;
        // Ostatni argument był specjalny: dalej tylko `,` lub `)`.
        let mut special = false;
        loop {
            if operand {
                let Some(t) = self.peek() else {
                    return self.err("oczekiwano wyrażenia");
                };
                let at_arg = std::mem::take(&mut arg_start);
                if at_arg {
                    if let Some(Op::Call { args, .. }) = ops.last_mut() {
                        let spec = match t.tok {
                            Tok::Star => {
                                self.pos += 1;
                                Some(ArgSpec::Block(self.expect_name("nazwa bloku po „*”")?))
                            }
                            Tok::Dot => {
                                self.pos += 1;
                                Some(ArgSpec::Empty)
                            }
                            Tok::Name
                                if self.kind_at(1) == Some(Tok::LParen)
                                    && self.kind_at(2) == Some(Tok::RParen) =>
                            {
                                let n = name_of(t);
                                self.pos += 3;
                                Some(ArgSpec::Func(n))
                            }
                            _ => None,
                        };
                        if let Some(spec) = spec {
                            args.push(spec);
                            special = true;
                            operand = false;
                            continue;
                        }
                    }
                }
                match t.tok {
                    Tok::Plus | Tok::Minus if start => {
                        self.pos += 1;
                        ops.push(Op::Sign {
                            neg: t.tok == Tok::Minus,
                            line: t.line,
                            col: t.col,
                        });
                        start = false;
                    }
                    Tok::Number(NumKind::Dotted) => {
                        return syntax(
                            t.line,
                            t.col,
                            format!(
                                "stała oktalna „{}” w wyrażeniu arytmetycznym [G 47]",
                                t.text
                            ),
                        )
                    }
                    // Stała całkowita poza ±8 388 607: błąd translacji 4 [03 §11.1 T3, G 23, 378].
                    Tok::Number(NumKind::Int) if !int_literal_fits(&t.text) => {
                        return Err(ParseError::Translator {
                            code: 4,
                            line: t.line,
                            col: t.col,
                            message: format!("stała całkowita „{}” poza zakresem ±8388607", t.text),
                        })
                    }
                    Tok::Number(kind) => {
                        self.pos += 1;
                        out.push(Item::Num(Number {
                            text: t.text.clone(),
                            kind,
                            line: t.line,
                            col: t.col,
                        }));
                        operand = false;
                    }
                    Tok::Label => {
                        return syntax(
                            t.line,
                            t.col,
                            format!("etykieta „{}” zamiast wyrażenia [G 47]", t.text),
                        )
                    }
                    Tok::Name if self.kind_at(1) != Some(Tok::LParen) => {
                        self.pos += 1;
                        out.push(Item::Var(name_of(t)));
                        operand = false;
                    }
                    Tok::Name | Tok::LParen => {
                        if depth >= MAX_NESTING {
                            return Err(nesting_error(t));
                        }
                        depth += 1;
                        if t.tok == Tok::LParen {
                            self.pos += 1;
                            ops.push(Op::Paren);
                        } else {
                            self.pos += 2;
                            if self.eat(Tok::RParen) {
                                // `F()`: wywołanie bez argumentów.
                                depth -= 1;
                                out.push(Item::UserCall {
                                    name: name_of(t),
                                    args: Vec::new(),
                                });
                                operand = false;
                                continue;
                            }
                            ops.push(Op::Call {
                                name: name_of(t),
                                args: Vec::new(),
                            });
                            arg_start = true;
                        }
                        start = true;
                    }
                    _ => return self.err("oczekiwano wyrażenia"),
                }
                continue;
            }
            // Mamy lewy operand: działanie, przecinek, zamknięcie albo koniec.
            let Some(t) = self.peek() else { break };
            let bin = if special {
                None
            } else {
                match t.tok {
                    Tok::Plus => Some(BinOp::Add),
                    Tok::Minus => Some(BinOp::Sub),
                    Tok::Slash => Some(BinOp::Div),
                    Tok::Mul => Some(BinOp::Mul),
                    Tok::Star => Some(BinOp::Pow),
                    _ => None,
                }
            };
            if let Some(op) = bin {
                self.pos += 1;
                // Wszystkie działania są lewostronne: zdejmujemy równe i mocniejsze.
                while let Some(Op::Bin { op: top, line, col }) = ops.last() {
                    if top.precedence() < op.precedence() {
                        break;
                    }
                    out.push(Item::Bin {
                        op: *top,
                        line: *line,
                        col: *col,
                    });
                    ops.pop();
                }
                ops.push(Op::Bin {
                    op,
                    line: t.line,
                    col: t.col,
                });
                operand = true;
                start = false;
                continue;
            }
            let in_call = matches!(innermost_group(&ops), Some(Op::Call { .. }));
            match t.tok {
                Tok::Comma if in_call => {
                    self.pos += 1;
                    flush_to_group(&mut ops, &mut out);
                    if let Some(Op::Call { args, .. }) = ops.last_mut() {
                        if !special {
                            args.push(ArgSpec::Expr);
                        }
                    }
                    special = false;
                    operand = true;
                    start = true;
                    arg_start = true;
                }
                Tok::RParen if depth > 0 => {
                    self.pos += 1;
                    flush_to_group(&mut ops, &mut out);
                    depth -= 1;
                    if let Some(Op::Call { name, mut args }) = ops.pop() {
                        if !special {
                            args.push(ArgSpec::Expr);
                        }
                        special = false;
                        out.push(call_item(name, args));
                    }
                }
                _ => break,
            }
        }
        if depth > 0 {
            return match innermost_group(&ops) {
                Some(Op::Call { .. }) => self.err("oczekiwano „,” lub „)”"),
                _ => self.err("oczekiwano „)” (brak nawiasu zamykającego)"),
            };
        }
        while let Some(op) = ops.pop() {
            out.push(op.into_item());
        }
        Ok(Expr { items: out })
    }

    /// Wywołanie podprogramu: wyrażenie, którego ostatni element to wywołanie
    /// (`n(…)`, `n()`, `n` bez nawiasów) [G 180, 184, 189].
    fn call_expr(&mut self) -> R<Expr> {
        let at = self.peek().map(|t| (t.line, t.col));
        let e = self.expr()?;
        match e.items.last() {
            Some(Item::UserCall { .. } | Item::Index { .. } | Item::Call { .. } | Item::Var(_)) => {
                Ok(e)
            }
            _ => {
                let (l, c) = at.unwrap_or(self.eof);
                syntax(l, c, "oczekiwano wywołania podprogramu „n (argumenty)”")
            }
        }
    }

    /// Lista formalna w nawiasach: `( [*]nazwa | nazwa( ) , … )`; `(` już zjedzony, zjada `)`.
    /// `allow_func`: nazwy podprogramów `F()` (tylko argumenty, nie wyniki) [G 192].
    fn formal_list(&mut self, allow_func: bool) -> R<Vec<Formal>> {
        let mut v = Vec::new();
        if self.eat(Tok::RParen) {
            return Ok(v);
        }
        loop {
            let f = if self.eat(Tok::Star) {
                Formal {
                    kind: FormalKind::Block,
                    name: self.expect_name("nazwa bloku po „*”")?,
                }
            } else {
                let name = self.expect_name("nazwa parametru formalnego")?;
                if allow_func
                    && self.kind() == Some(Tok::LParen)
                    && self.kind_at(1) == Some(Tok::RParen)
                {
                    self.pos += 2;
                    Formal {
                        kind: FormalKind::Func,
                        name,
                    }
                } else {
                    Formal {
                        kind: FormalKind::Var,
                        name,
                    }
                }
            };
            v.push(f);
            if self.eat(Tok::Comma) {
                continue;
            }
            self.expect(Tok::RParen, "„,” lub „)” na liście parametrów formalnych")?;
            return Ok(v);
        }
    }

    /// Lista wyników formuły operacyjnej: `( [*]nazwa , … )`; `(` już zjedzony.
    /// Kropka na liście wyników jest błędem [G 186].
    fn result_list(&mut self) -> R<Vec<Formal>> {
        if self.kind() == Some(Tok::Dot) {
            return self.err("na liście wyników nie może wystąpić kropka [G 186]");
        }
        self.formal_list(false)
    }

    /// Lista wyrażeń rozdzielonych przecinkami (co najmniej jedno).
    fn expr_list(&mut self) -> R<Vec<Expr>> {
        let mut v = vec![self.expr()?];
        while self.eat(Tok::Comma) {
            v.push(self.expr()?);
        }
        Ok(v)
    }

    // ---- elementy zdań --------------------------------------------------

    fn opt_colon(&mut self) {
        self.eat(Tok::Colon);
    }

    /// Lista `CZYTAJ`-podobna: `a`, `*A`, `B(3)` rozdzielone przecinkami [G 129, 152].
    fn read_items(&mut self) -> R<Vec<ReadItem>> {
        let mut items = Vec::new();
        loop {
            if self.eat(Tok::Star) {
                items.push(ReadItem::Block(self.expect_name("nazwa bloku po „*”")?));
            } else {
                items.push(ReadItem::Var(self.lvalue()?));
            }
            if !self.eat(Tok::Comma) {
                break;
            }
        }
        Ok(items)
    }

    /// Etykieta lub `NASTEPNY` [G 42].
    fn target(&mut self) -> R<Target> {
        let Some(t) = self.peek() else {
            return self.err("oczekiwano etykiety lub NASTEPNY");
        };
        let ok = match t.tok {
            Tok::Name if t.text == "NASTEPNY" => {
                self.pos += 1;
                return Ok(Target::Next);
            }
            Tok::Label => true,
            // `1`, `77`, `3E5`: etykiety złożone z cyfr (i `E`), leksyka widzi liczbę.
            Tok::Number(k) => k != NumKind::Dotted && t.text.chars().all(|c| c.is_alphanumeric()),
            _ => false,
        };
        if !ok {
            return self.err("oczekiwano etykiety lub NASTEPNY");
        }
        self.pos += 1;
        Ok(Target::Label(LabelRef {
            text: t.text.clone(),
            line: t.line,
            col: t.col,
        }))
    }

    /// `INACZEJ e`: spacje są nieistotne, więc `INACZEJ 2` to jeden token nazwy `INACZEJ2`.
    fn inaczej_target(&mut self) -> R<Target> {
        let Some(t) = self.peek() else {
            return self.err("oczekiwano INACZEJ");
        };
        if t.tok != Tok::Name || !t.text.starts_with("INACZEJ") {
            return self.err("oczekiwano INACZEJ");
        }
        let rest = &t.text["INACZEJ".len()..];
        if rest.is_empty() {
            self.pos += 1;
            self.opt_colon();
            return self.target();
        }
        let col = t.col + "INACZEJ".len() as u32;
        self.pos += 1;
        if rest == "NASTEPNY" {
            Ok(Target::Next)
        } else if rest.starts_with(|c: char| c.is_ascii_digit()) {
            Ok(Target::Label(LabelRef {
                text: rest.to_string(),
                line: t.line,
                col,
            }))
        } else {
            syntax(
                t.line,
                col,
                format!("niepoprawna etykieta „{rest}” po INACZEJ"),
            )
        }
    }

    /// Indeksy lewej strony: wyrażenia, a gdy `multi` — także `=i` [G 99].
    fn index_list(&mut self, multi: bool) -> R<Vec<MultiIndex>> {
        self.expect(Tok::LParen, "„(”")?;
        let mut v = Vec::new();
        loop {
            if multi && self.eat(Tok::Eq) {
                v.push(MultiIndex::Control(
                    self.expect_name("zmienna kontrolująca po „=”")?,
                ));
            } else {
                v.push(MultiIndex::Expr(self.expr()?));
            }
            if self.eat(Tok::Comma) {
                continue;
            }
            self.expect(Tok::RParen, "„,” lub „)”")?;
            return Ok(v);
        }
    }

    fn lvalue(&mut self) -> R<LValue> {
        let name = self.expect_name("nazwa zmiennej")?;
        if self.kind() == Some(Tok::LParen) {
            let indices = self
                .index_list(false)?
                .into_iter()
                .map(|m| match m {
                    MultiIndex::Expr(e) => e,
                    MultiIndex::Control(_) => unreachable!(),
                })
                .collect();
            Ok(LValue::Elem { name, indices })
        } else {
            Ok(LValue::Var(name))
        }
    }

    /// Lista zakresów `(w1,…)`; nawiasy zewnętrzne opcjonalne, bo druk G ma `TABLICA 1,2 : A`
    /// i `STRUKTURA a1,…` (06 §4.3, §5.2, P8). Nawias otwierający na początku jest zewnętrzny,
    /// gdy pasujący do niego stoi tuż przed `:` lub nazwą.
    fn dims_list(&mut self) -> R<Vec<Expr>> {
        let outer = self.kind() == Some(Tok::LParen)
            && matching_paren(self.toks, self.pos)
                .and_then(|m| self.toks.get(m + 1))
                .is_none_or(|t| matches!(t.tok, Tok::Colon | Tok::Name));
        if outer {
            self.pos += 1;
            let v = self.expr_list()?;
            self.expect(Tok::RParen, "„)” po zakresach")?;
            Ok(v)
        } else {
            self.expr_list()
        }
    }

    /// Wyrażenie logiczne ZAM-41 (04 §5.2, [G 140–151]) algorytmem shunting-yard, wynik w RPN.
    /// Priorytety od najsilniejszego: przesunięcie `*` (obsługiwane od razu, jako przyrostek),
    /// iloczyn `◊`, negacja `-` (obejmuje cały iloczyn), suma `+`.
    fn log_expr(&mut self) -> R<LogExpr> {
        #[derive(PartialEq, Clone, Copy)]
        enum LOp {
            Paren,
            Not,
            And,
            Or,
        }
        fn emit(out: &mut Vec<LogItem>, op: LOp) {
            out.push(match op {
                LOp::Not => LogItem::Not,
                LOp::And => LogItem::And,
                LOp::Or => LogItem::Or,
                LOp::Paren => unreachable!(),
            });
        }
        let mut out: Vec<LogItem> = Vec::new();
        let mut ops: Vec<LOp> = Vec::new();
        let mut operand = true;
        let mut depth = 0usize;
        loop {
            let Some(t) = self.peek() else {
                if operand {
                    return self.err("oczekiwano wyrażenia logicznego");
                }
                break;
            };
            if operand {
                match t.tok {
                    Tok::Minus => {
                        self.pos += 1;
                        ops.push(LOp::Not);
                    }
                    Tok::LParen => {
                        self.pos += 1;
                        depth += 1;
                        if depth > MAX_NESTING {
                            return Err(ParseError::Translator {
                                code: 20,
                                line: t.line,
                                col: t.col,
                                message: "zbyt głębokie zagnieżdżenie nawiasów".into(),
                            });
                        }
                        ops.push(LOp::Paren);
                    }
                    Tok::Number(_) => {
                        self.pos += 1;
                        let w = match crate::num::octal::parse_octal(&t.text) {
                            Ok(w) => w,
                            Err(crate::num::octal::OctError::Digit) => {
                                return Err(ParseError::Translator {
                                    code: 9,
                                    line: t.line,
                                    col: t.col,
                                    message: format!(
                                        "liczba oktalna „{}”: cyfra 8 lub 9 albo ponad 16 cyfr",
                                        t.text
                                    ),
                                })
                            }
                            Err(_) => {
                                return Err(ParseError::Translator {
                                    code: 4,
                                    line: t.line,
                                    col: t.col,
                                    message: format!("niepoprawna liczba oktalna „{}”", t.text),
                                })
                            }
                        };
                        out.push(LogItem::Const(w));
                        operand = false;
                    }
                    // Pierwotne wyrażenie: tylko zmienna prosta, nie funkcja ani element [G 142].
                    Tok::Name if self.kind_at(1) != Some(Tok::LParen) => {
                        self.pos += 1;
                        out.push(LogItem::Var(name_of(t)));
                        operand = false;
                    }
                    _ => return self.err("oczekiwano pierwotnego wyrażenia logicznego"),
                }
                continue;
            }
            match t.tok {
                // Przesunięcie stosuje się od razu do ostatniego operandu [G 142–145].
                Tok::Star => {
                    self.pos += 1;
                    let item = self.shift_amount()?;
                    out.push(item);
                }
                Tok::Mul => {
                    self.pos += 1;
                    while ops.last() == Some(&LOp::And) {
                        emit(&mut out, ops.pop().unwrap());
                    }
                    ops.push(LOp::And);
                    operand = true;
                }
                Tok::Plus => {
                    self.pos += 1;
                    while matches!(ops.last(), Some(LOp::And | LOp::Not | LOp::Or)) {
                        emit(&mut out, ops.pop().unwrap());
                    }
                    ops.push(LOp::Or);
                    operand = true;
                }
                Tok::RParen if depth > 0 => {
                    self.pos += 1;
                    depth -= 1;
                    while let Some(op) = ops.pop() {
                        if op == LOp::Paren {
                            break;
                        }
                        emit(&mut out, op);
                    }
                }
                _ => break,
            }
        }
        while let Some(op) = ops.pop() {
            if op == LOp::Paren {
                // Błąd 39: brak nawiasu zamykającego [G 380].
                return Err(ParseError::Translator {
                    code: 39,
                    line: self.eof.0,
                    col: self.eof.1,
                    message: "brak nawiasu zamykającego w wyrażeniu logicznym".into(),
                });
            }
            emit(&mut out, op);
        }
        Ok(LogExpr { items: out })
    }

    /// Argument przesunięcia: liczba całkowita bez znaku, zmienna prosta albo `(-1)`, `(-i)`
    /// [G 142–143]; ułamkowy lub oktalny: błąd translacji 38 [G 380].
    fn shift_amount(&mut self) -> R<LogItem> {
        let bad = |t: &Token| ParseError::Translator {
            code: 38,
            line: t.line,
            col: t.col,
            message: format!(
                "niewłaściwy argument przesunięcia „{}” [G 145, 380]",
                t.text
            ),
        };
        match self.kind() {
            Some(Tok::Number(NumKind::Int)) => {
                let t = self.bump().unwrap();
                t.text
                    .parse::<i64>()
                    .map(LogItem::ShiftConst)
                    .map_err(|_| bad(t))
            }
            Some(Tok::Number(_)) => Err(bad(self.peek().unwrap())),
            Some(Tok::Name) if self.kind_at(1) != Some(Tok::LParen) => Ok(LogItem::ShiftVar {
                name: name_of(self.bump().unwrap()),
                neg: false,
            }),
            Some(Tok::LParen) if self.kind_at(1) == Some(Tok::Minus) => {
                self.pos += 2;
                let item = match self.kind() {
                    Some(Tok::Number(NumKind::Int)) => {
                        let t = self.bump().unwrap();
                        let v = t.text.parse::<i64>().map_err(|_| bad(t))?;
                        LogItem::ShiftConst(-v)
                    }
                    Some(Tok::Name) => LogItem::ShiftVar {
                        name: name_of(self.bump().unwrap()),
                        neg: true,
                    },
                    _ => return self.err("oczekiwano liczby lub zmiennej w „(-…)”"),
                };
                self.expect(Tok::RParen, "„)” po „(-…”")?;
                Ok(item)
            }
            _ => self.err("oczekiwano argumentu przesunięcia"),
        }
    }

    fn name_list(&mut self) -> R<Vec<Name>> {
        let mut v = vec![self.expect_name("nazwa")?];
        while self.eat(Tok::Comma) {
            v.push(self.expect_name("nazwa")?);
        }
        Ok(v)
    }
}

/// Indeks tokenu `)` pasującego do `(` na pozycji `open`.
fn matching_paren(toks: &[Token], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, t) in toks.iter().enumerate().skip(open) {
        match t.tok {
            Tok::LParen => depth += 1,
            Tok::RParen => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Wewnątrz `DRUKUJ (…)` kropka jest separatorem tak jak przecinek [JL 95; 07 §2.1]:
/// liczba `5.2` oznacza parametry `5` i `2`. Rozbija liczby z kropką (bez `E`) na cyfry i `Dot`.
fn split_decimal_points(inner: &[Token]) -> Vec<Token> {
    let mut out = Vec::new();
    for t in inner {
        let splittable =
            matches!(t.tok, Tok::Number(_)) && t.text.contains('.') && !t.text.contains('E');
        if !splittable {
            out.push(t.clone());
            continue;
        }
        let mut cur = String::new();
        let mut start = t.col;
        let flush = |cur: &mut String, start: u32, out: &mut Vec<Token>| {
            if !cur.is_empty() {
                out.push(Token {
                    tok: Tok::Number(NumKind::Int),
                    text: std::mem::take(cur),
                    line: t.line,
                    col: start,
                });
            }
        };
        for (col, ch) in (t.col..).zip(t.text.chars()) {
            if ch == '.' {
                flush(&mut cur, start, &mut out);
                out.push(Token {
                    tok: Tok::Dot,
                    text: ".".into(),
                    line: t.line,
                    col,
                });
            } else {
                if cur.is_empty() {
                    start = col;
                }
                cur.push(ch);
            }
        }
        flush(&mut cur, start, &mut out);
    }
    out
}

/// `DRUKUJ ( a1 [,a2 [,a3]] ) : lista` (07 §2.1): separator parametrów to przecinek lub kropka.
fn parse_drukuj(rest: &[Token], eof: (u32, u32)) -> R<Stmt> {
    let mut c = Cur::new(rest, eof);
    if c.kind() != Some(Tok::LParen) {
        return c.err("oczekiwano „(” z parametrami DRUKUJ");
    }
    let Some(close) = matching_paren(rest, 0) else {
        return syntax(
            rest[0].line,
            rest[0].col,
            "brak nawiasu zamykającego parametrów DRUKUJ",
        );
    };
    let inner = split_decimal_points(&rest[1..close]);
    let mut params = Vec::new();
    let mut seg: Vec<Token> = Vec::new();
    let mut depth = 0i32;
    let parse_seg = |seg: &mut Vec<Token>, at: (u32, u32), params: &mut Vec<Expr>| -> R<()> {
        if seg.is_empty() {
            return syntax(at.0, at.1, "pusty parametr DRUKUJ");
        }
        let mut sc = Cur::new(seg, at);
        let e = sc.expr()?;
        sc.finish()?;
        params.push(e);
        seg.clear();
        Ok(())
    };
    for t in &inner {
        match t.tok {
            Tok::LParen => depth += 1,
            Tok::RParen => depth -= 1,
            _ => {}
        }
        if depth == 0 && matches!(t.tok, Tok::Comma | Tok::Dot) {
            parse_seg(&mut seg, (t.line, t.col), &mut params)?;
        } else {
            seg.push(t.clone());
        }
    }
    let close_pos = (rest[close].line, rest[close].col);
    parse_seg(&mut seg, close_pos, &mut params)?;
    if params.len() > 3 {
        return syntax(
            rest[0].line,
            rest[0].col,
            "DRUKUJ ma co najwyżej 3 parametry",
        );
    }
    c.pos = close + 1;
    c.opt_colon();
    let items = c.expr_list()?;
    c.finish()?;
    Ok(Stmt::Drukuj { params, items })
}

/// `POWTORZ [OD e] : i = j (k) l` (05 §6.1; [G 90]).
fn parse_powtorz(rest: &[Token], with_od: bool, eof: (u32, u32)) -> R<Stmt> {
    let mut c = Cur::new(rest, eof);
    let from = if with_od {
        match c.target()? {
            Target::Label(l) => Some(l),
            Target::Next => return c.err("etykieta po OD"),
        }
    } else {
        None
    };
    c.opt_colon();
    let var = c.expect_name("zmienna kontrolująca")?;
    c.expect(Tok::Eq, "„=”")?;
    // j: zmienna prosta albo liczba ze znakiem — bez indeksu, bo po niej stoi „(” kroku.
    let neg = match c.peek() {
        Some(t) if matches!(t.tok, Tok::Minus | Tok::Plus) => {
            c.pos += 1;
            Some((t.tok == Tok::Minus, t.line, t.col))
        }
        _ => None,
    };
    let start = match c.kind() {
        Some(Tok::Name) => Expr::single(Item::Var(name_of(c.bump().unwrap()))),
        Some(Tok::Number(k)) if k != NumKind::Dotted => {
            let t = c.bump().unwrap();
            Expr::single(Item::Num(Number {
                text: t.text.clone(),
                kind: k,
                line: t.line,
                col: t.col,
            }))
        }
        _ => return c.err("oczekiwano wartości początkowej POWTORZ"),
    };
    let start = match neg {
        Some((neg, line, col)) => start.with_sign(neg, line, col),
        None => start,
    };
    c.expect(Tok::LParen, "„(” kroku POWTORZ")?;
    let step = c.expr()?;
    c.expect(Tok::RParen, "„)” kroku POWTORZ")?;
    let limit = c.expr()?;
    c.finish()?;
    Ok(Stmt::Powtorz {
        from,
        var,
        start,
        step,
        limit,
    })
}

/// PO 3.5: czy dopuszczać `STOP` bez etykiety (dialekt M22/brief). Dla ZAM-41 `false`.
pub const STOP_WITHOUT_LABEL_ALLOWED: bool = false;

/// Zdanie ze zwrotem; zwroty nieobsługiwane w M1 dają [`Stmt::Unsupported`].
fn parse_keyword(kw: Keyword, len: usize, rest: &[Token], eof: (u32, u32)) -> R<Stmt> {
    let mut c = Cur::new(rest, eof);
    let stmt = match kw {
        Keyword::SkoczDo => {
            c.opt_colon();
            Stmt::SkoczDo(c.target()?)
        }
        Keyword::SkoczWedlug => {
            c.opt_colon();
            let index = c.expr()?;
            c.expect(Tok::Colon, "„:” po wyrażeniu SKOCZ WEDLUG")?;
            let mut targets = vec![c.target()?];
            while c.eat(Tok::Comma) {
                targets.push(c.target()?);
            }
            Stmt::SkoczWedlug { index, targets }
        }
        Keyword::Gdy => {
            let left = c.expr()?;
            let rel = match c.kind() {
                Some(Tok::Greater) => Rel::Greater,
                Some(Tok::Eq) => Rel::Equal,
                _ => return c.err("oczekiwano „>”, „]” lub „=” w GDY"),
            };
            c.pos += 1;
            let right = c.expr()?;
            c.expect(Tok::Colon, "„:” w GDY")?;
            let then_ = c.target()?;
            c.expect(Tok::Comma, "„,” przed INACZEJ")?;
            let else_ = c.inaczej_target()?;
            Stmt::Gdy {
                rel,
                left,
                right,
                then_,
                else_,
            }
        }
        // `GDY BYL NADMIAR : e1, INACZEJ e2` [G 103–104, 05 §7].
        Keyword::GdyBylNadmiar => {
            c.opt_colon();
            let then_ = c.target()?;
            c.expect(Tok::Comma, "„,” przed INACZEJ")?;
            // W druku G bywa „e1,,” (05 §8); drugi przecinek jest zbędny.
            c.eat(Tok::Comma);
            let else_ = c.inaczej_target()?;
            Stmt::GdyBylNadmiar { then_, else_ }
        }
        // `GDY KLUCZ w : e1, INACZEJ e2` [G 105, 05 §8].
        Keyword::GdyKlucz => {
            let key = c.expr()?;
            c.expect(Tok::Colon, "„:” w GDY KLUCZ")?;
            let then_ = c.target()?;
            c.expect(Tok::Comma, "„,” przed INACZEJ")?;
            // W druku G „e1,,” (05 §8); drugi przecinek jest zbędny.
            c.eat(Tok::Comma);
            let else_ = c.inaczej_target()?;
            Stmt::GdyKlucz { key, then_, else_ }
        }
        // `POWTORZOD` (9 znaków) = z `OD e`; `OD` bez znaczenia [G 90].
        Keyword::Powtorz => return parse_powtorz(rest, len == "POWTORZOD".len(), eof),
        Keyword::Stop => {
            c.opt_colon();
            // PO 3.5, 05 §9 [G 107]: w ZAM-41 `STOP` wymaga etykiety. Korpus `tests/from-books`
            // nie ma `STOP` bez etykiety (N1), więc domyślnie błąd.
            if c.peek().is_none() && !STOP_WITHOUT_LABEL_ALLOWED {
                return c.err("STOP wymaga etykiety (05 §9, G 107)");
            }
            Stmt::Stop(if c.peek().is_some() {
                Some(c.target()?)
            } else {
                None
            })
        }
        Keyword::Koniec => {
            c.opt_colon();
            let n = match c.kind() {
                Some(Tok::Number(NumKind::Int)) => {
                    let t = c.bump().unwrap();
                    match t.text.parse::<u32>() {
                        Ok(n) if n <= 32000 => Some(n),
                        _ => return syntax(t.line, t.col, "numer rozdziału KONIEC poza 0..32000"),
                    }
                }
                // `KONIEC:O` — w druku SB litera `O` jak zero [SB 15–16, 89]; PO 10.x.
                Some(Tok::Name) if c.peek().is_some_and(|t| t.text == "O") => {
                    c.pos += 1;
                    Some(0)
                }
                _ => None,
            };
            Stmt::Koniec(n)
        }
        Keyword::Drukuj => return parse_drukuj(rest, eof),
        Keyword::Tekst => {
            c.opt_colon();
            Stmt::Tekst { lines: Vec::new() }
        }
        Keyword::TekstWierszy => {
            c.opt_colon();
            let t = c.expect(Tok::Number(NumKind::Int), "liczba wierszy TEKST WIERSZY")?;
            let Ok(count) = t.text.parse::<usize>() else {
                // Błąd 7: niepoprawny parametr TEKST WIERSZY [G 378].
                return Err(ParseError::Translator {
                    code: 7,
                    line: t.line,
                    col: t.col,
                    message: "niepoprawna liczba wierszy TEKST WIERSZY".into(),
                });
            };
            c.opt_colon();
            Stmt::TekstWierszy {
                count,
                lines: Vec::new(),
            }
        }
        Keyword::Linia | Keyword::Spacja => {
            c.opt_colon();
            let n = if c.peek().is_some() {
                Some(c.expr()?)
            } else {
                None
            };
            if kw == Keyword::Linia {
                Stmt::Linia(n)
            } else {
                Stmt::Spacja(n)
            }
        }
        Keyword::Strona => {
            c.opt_colon();
            Stmt::Strona
        }
        // `PISZ NA BEBEN OD a : lista`, `CZYTAJ Z BEBNA OD a : lista`: lista jak w `CZYTAJ`,
        // pozycje to zmienne proste lub bloki z gwiazdką [G 152, 155, 09 §1.3–1.4].
        Keyword::PiszNaBeben | Keyword::CzytajZBebna => {
            let addr = c.expr()?;
            c.opt_colon();
            let items = c.read_items()?;
            if kw == Keyword::PiszNaBeben {
                Stmt::PiszNaBeben { addr, items }
            } else {
                Stmt::CzytajZBebna { addr, items }
            }
        }
        Keyword::Czytaj | Keyword::CzytajOktalnie => {
            c.opt_colon();
            let items = c.read_items()?;
            if kw == Keyword::CzytajOktalnie {
                Stmt::CzytajOktalnie(items)
            } else {
                Stmt::Czytaj(items)
            }
        }
        // `DRUKUJ OKTALNIE : a1,…`: wyrażenia arytmetyczne (nie `*A`, nie stałe oktalne) [G 138–139].
        Keyword::DrukujOktalnie => {
            c.opt_colon();
            Stmt::DrukujOktalnie(c.expr_list()?)
        }
        // `CZYTAJ WIERSZ` / `DRUKUJ WIERSZ`: nazwy bloków bez gwiazdki [G 127, 134].
        Keyword::CzytajWiersz | Keyword::DrukujWiersz => {
            c.opt_colon();
            let names = c.name_list()?;
            if kw == Keyword::CzytajWiersz {
                Stmt::CzytajWiersz(names)
            } else {
                Stmt::DrukujWiersz(names)
            }
        }
        // `TABLICA OKTALNA (w1,…) : nazwa`; dane dopisuje `set_raw` [G 76, 06 §4.4].
        Keyword::TablicaOktalna => {
            let dims = c.dims_list()?;
            c.opt_colon();
            Stmt::TablicaOktalna {
                dims,
                name: c.expect_name("nazwa tablicy")?,
                data: Vec::new(),
            }
        }
        Keyword::Calkowite => {
            c.opt_colon();
            let mut items = Vec::new();
            loop {
                if c.eat(Tok::Star) {
                    items.push(DeclItem::Block(c.expect_name("nazwa bloku po „*”")?));
                } else {
                    let n = c.expect_name("nazwa")?;
                    if c.kind() == Some(Tok::LParen) && c.kind_at(1) == Some(Tok::RParen) {
                        c.pos += 2;
                        items.push(DeclItem::Func(n));
                    } else {
                        items.push(DeclItem::Var(n));
                    }
                }
                if !c.eat(Tok::Comma) {
                    break;
                }
            }
            Stmt::Calkowite(items)
        }
        Keyword::Blok => {
            c.expect(Tok::LParen, "„(” z wymiarami BLOK")?;
            let dims = c.expr_list()?;
            c.expect(Tok::RParen, "„)” po wymiarach BLOK")?;
            c.opt_colon();
            Stmt::Blok {
                dims,
                names: c.name_list()?,
            }
        }
        // `TABLICA (w1,…) : nazwa`; dane (wiersze dosłowne) dopisuje `set_raw` [G 72, 06 §4.1].
        Keyword::Tablica => {
            let dims = c.dims_list()?;
            c.opt_colon();
            Stmt::Tablica {
                dims,
                name: c.expect_name("nazwa tablicy")?,
                data: Vec::new(),
            }
        }
        // `STRUKTURA (w1,…) : nazwy` [G 79, 06 §5.2].
        Keyword::Struktura => {
            let dims = c.dims_list()?;
            c.opt_colon();
            Stmt::Struktura {
                dims,
                names: c.name_list()?,
            }
        }
        // `PODPROGRAM : [([w,…]) =] n [([a,…])]` [G 192, 08 §2.1]; dwukropek opcjonalny,
        // pusta lista wyników także bez nawiasów (`= F (…)`, G 203).
        Keyword::Podprogram => {
            c.opt_colon();
            let mut results = Vec::new();
            let mut formula = false;
            if c.eat(Tok::LParen) {
                results = c.formal_list(false)?;
                c.expect(Tok::Eq, "„=” po liście wyników PODPROGRAM")?;
                formula = true;
            } else if c.eat(Tok::Eq) {
                formula = true;
            }
            let name = c.expect_name("nazwa podprogramu")?;
            let mut args = Vec::new();
            if c.eat(Tok::LParen) {
                args = c.formal_list(true)?;
            }
            Stmt::Podprogram {
                results,
                name,
                args,
                formula,
            }
        }
        Keyword::Wroc => Stmt::Wroc,
        Keyword::Podstaw => {
            c.opt_colon();
            Stmt::Podstaw {
                call: c.call_expr()?,
            }
        }
        Keyword::Rozdzial => {
            c.opt_colon();
            let t = c.expect(Tok::Number(NumKind::Int), "numer rozdziału")?;
            match t.text.parse::<u32>() {
                Ok(n) if n <= 32000 => Stmt::Rozdzial(n),
                // Błąd 8: ROZDZIAL z niepoprawnym parametrem [G 212, 378].
                _ => {
                    return Err(ParseError::Translator {
                        code: 8,
                        line: t.line,
                        col: t.col,
                        message: "numer rozdziału poza 0..32000".into(),
                    })
                }
            }
        }
        Keyword::IdzDoRozdzialu => {
            c.opt_colon();
            Stmt::IdzDoRozdzialu(c.expr()?)
        }
        Keyword::KoniecRozdzialu => Stmt::KoniecRozdzialu,
        // Zdania taśm magnetycznych [G 160–173, 09 §2.5].
        Keyword::Otworz => {
            let station = c.expr()?;
            let from = if c.eat(Tok::Comma) {
                if c.eat(Tok::Star) {
                    TapeFrom::Star
                } else {
                    TapeFrom::Name(c.expect_name("nazwa zbioru x w OTWORZ")?)
                }
            } else {
                TapeFrom::Start
            };
            c.expect(Tok::Colon, "„:” w OTWORZ")?;
            let name = c.expect_name("nazwa nowego zbioru y w OTWORZ")?;
            let (mut section, mut validity) = (None, None);
            if c.eat(Tok::Comma) {
                section = Some(c.expr()?);
                if c.eat(Tok::Comma) {
                    validity = Some(c.expr()?);
                }
            }
            Stmt::Otworz {
                station,
                from,
                name,
                section,
                validity,
            }
        }
        // Na liście tylko nazwy bloków, bez `*` [G 165].
        Keyword::Zapisz => {
            let station = c.expr()?;
            let first = if c.eat(Tok::Comma) {
                Some(c.lvalue()?)
            } else {
                None
            };
            c.expect(Tok::Colon, "„:” w ZAPISZ")?;
            Stmt::ZapiszTasma {
                station,
                first,
                blocks: c.name_list()?,
            }
        }
        Keyword::Zamknij => {
            c.expect(Tok::LParen, "„(” w ZAMKNIJ")?;
            let t = c.expect(Tok::Name, "S lub Z w ZAMKNIJ")?;
            let end_of_reel = match t.text.as_str() {
                "S" => true,
                "Z" => false,
                _ => return syntax(t.line, t.col, "w ZAMKNIJ oczekiwano (S) lub (Z)"),
            };
            c.expect(Tok::RParen, "„)” w ZAMKNIJ")?;
            Stmt::Zamknij {
                end_of_reel,
                station: c.expr()?,
            }
        }
        Keyword::Znajdz => {
            let station = c.expr()?;
            c.expect(Tok::Colon, "„:” w ZNAJDZ")?;
            let name = c.expect_name("nazwa zbioru w ZNAJDZ")?;
            let section = if c.eat(Tok::Comma) {
                Some(c.expr()?)
            } else {
                None
            };
            Stmt::Znajdz {
                station,
                name,
                section,
            }
        }
        Keyword::Posun => {
            let station = c.expr()?;
            c.expect(Tok::Colon, "„:” w POSUN")?;
            Stmt::Posun {
                station,
                block: c.expr()?,
            }
        }
        Keyword::Pobierz => {
            let station = c.expr()?;
            let from = if c.eat(Tok::Comma) {
                Some(c.expr()?)
            } else {
                None
            };
            c.expect(Tok::Colon, "„:” w POBIERZ")?;
            Stmt::Pobierz {
                station,
                from,
                blocks: c.name_list()?,
            }
        }
        Keyword::Zmien => Stmt::Zmien(c.expr()?),
        // `JEZYK SAS [:] [b1,…]`: nazwy z opcjonalną `*`; zła lista to błąd 57 [G 178, 380].
        Keyword::JezykSas => {
            c.opt_colon();
            let mut names = Vec::new();
            while c.peek().is_some() {
                c.eat(Tok::Star);
                match c.expect_name("nazwa na liście JEZYK SAS") {
                    Ok(n) => names.push(n),
                    Err(_) => return bad_sas_list(&c),
                }
                if c.peek().is_some() && !c.eat(Tok::Comma) {
                    return bad_sas_list(&c);
                }
            }
            Stmt::Sas {
                names,
                raw: Vec::new(),
            }
        }
        // `JEZYK SAKO` poza wstawką [G 379, błąd 29].
        Keyword::JezykSako => {
            return Err(ParseError::Translator {
                code: 29,
                line: c.peek().map_or(eof.0, |t| t.line),
                col: c.peek().map_or(eof.1, |t| t.col),
                message: "JEZYK SAKO w programie, który jest w SAKO".into(),
            })
        }
        _ => {
            return Ok(Stmt::Unsupported {
                kind: UnsupportedKind::Keyword(kw),
                tokens: rest.to_vec(),
                raw: Vec::new(),
            })
        }
    };
    c.finish()?;
    Ok(stmt)
}

/// Przypisanie (bez zwrotu): `A = w`, `A(i,…) = w`, wielokrotne `A(l,=i) = w`;
/// formuła operacyjna `( … ) = F (…)`, wartość funkcji `F( ) = a` i `F( ) [ a` (11 §3.5).
fn parse_assignment(tokens: &[Token], eof: (u32, u32)) -> R<Stmt> {
    let mut c = Cur::new(tokens, eof);
    match c.kind() {
        Some(Tok::Name) => {
            let name = name_of(c.bump().unwrap());
            let mut indices = None;
            let mut empty_parens = false;
            if c.kind() == Some(Tok::LParen) {
                if c.kind_at(1) == Some(Tok::RParen) {
                    c.pos += 2;
                    empty_parens = true;
                } else {
                    indices = Some(c.index_list(true)?);
                }
            }
            match c.kind() {
                // `n ( ) [ a`: wartość oktalna funkcji [G 210].
                Some(Tok::LBracket) if empty_parens => {
                    c.pos += 1;
                    let value = c.log_expr()?;
                    c.finish()?;
                    Ok(Stmt::FuncValueLogic { name, value })
                }
                // `a [ b`: po lewej tylko zmienna prosta [G 141, 04 §5.2].
                Some(Tok::LBracket) if indices.is_some() => {
                    c.err("zmienna indeksowana po lewej stronie zdania logicznego [G 141]")
                }
                Some(Tok::LBracket) => {
                    c.pos += 1;
                    let value = c.log_expr()?;
                    c.finish()?;
                    Ok(Stmt::LogicAssign {
                        target: name,
                        value,
                    })
                }
                // `n ( ) = a`: wartość funkcji definiowanej [G 207].
                Some(Tok::Eq) if empty_parens => {
                    c.pos += 1;
                    let value = c.expr()?;
                    c.finish()?;
                    Ok(Stmt::FuncValue { name, value })
                }
                Some(Tok::Eq) => {
                    c.pos += 1;
                    let value = c.expr()?;
                    c.finish()?;
                    Ok(match indices {
                        None => Stmt::Assign {
                            target: LValue::Var(name),
                            value,
                        },
                        Some(v) if v.iter().any(|m| matches!(m, MultiIndex::Control(_))) => {
                            Stmt::AssignMulti {
                                name,
                                indices: v,
                                value,
                            }
                        }
                        Some(v) => Stmt::Assign {
                            target: LValue::Elem {
                                name,
                                indices: v
                                    .into_iter()
                                    .map(|m| match m {
                                        MultiIndex::Expr(e) => e,
                                        MultiIndex::Control(_) => unreachable!(),
                                    })
                                    .collect(),
                            },
                            value,
                        },
                    })
                }
                _ => c.err("oczekiwano „=” lub „[” w przypisaniu"),
            }
        }
        // Formuła operacyjna `([w,…]) = n [(a,…)]` [G 180].
        Some(Tok::LParen) => {
            c.pos += 1;
            let results = c.result_list()?;
            c.expect(Tok::Eq, "„=” w formule operacyjnej")?;
            let call = c.call_expr()?;
            c.finish()?;
            Ok(Stmt::Operacyjna { results, call })
        }
        _ => c.err("zdanie nie zaczyna się zwrotem ani nazwą zmiennej"),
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
                parse_keyword(k.keyword, k.len, &k.rest, eof),
                lexer::raw_follow(k.keyword, &k.rest),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn ex(s: &str) -> String {
        parse_expression(s).unwrap().to_string()
    }

    fn ex_err(s: &str) -> ParseError {
        parse_expression(s).expect_err(s)
    }

    fn stmt(src: &str) -> Stmt {
        let p = parse_program(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert_eq!(p.sentences.len(), 1, "{src}");
        p.sentences.into_iter().next().unwrap().node
    }

    fn stmt_err(src: &str) -> ParseError {
        parse_program(src).expect_err(src)
    }

    fn tgt(s: &Stmt) -> String {
        match s {
            Stmt::SkoczDo(Target::Next) => "NEXT".into(),
            Stmt::SkoczDo(Target::Label(l)) => l.text.clone(),
            _ => panic!("{s:?}"),
        }
    }

    // 04 §8.1 [G 54, 57, 50, 52, 56]
    #[test]
    fn priorities_04_8_1() {
        assert_eq!(ex("G ◊ H/F"), "((G◊H)/F)");
        assert_eq!(ex("A ◊ B/C ◊ D"), "((A◊B)/(C◊D))");
        assert_eq!(ex("7 - 3 + 8 - 4"), "((7-3)+(8-4))");
        assert_eq!(ex("A * B * 2"), "((A*B)*2)");
        assert_eq!(ex("(A+B) * 2"), "((A+B)*2)");
        assert_eq!(ex("2 ◊ A * B * 3"), "(2◊((A*B)*3))");
        assert_eq!(ex("I * 3 ◊ 6 * I"), "((I*3)◊(6*I))");
        assert_eq!(ex("G ◊ H / F - 4/3 -2"), "((((G◊H)/F)-(4/3))-2)");
        assert_eq!(ex("4/2"), "(4/2)");
        assert_eq!(ex("2 ◊ 3. 0"), "(2◊3.0)");
        assert_eq!(
            ex("7.E -2 * W(I,2) * (A - 3/Y + ALFA * 8)"),
            "((7.E-2*W[I,2])*((A-(3/Y))+(ALFA*8)))"
        );
    }

    // 04 §2.4b: `-` mocniejsze od `+`
    #[test]
    fn minus_binds_tighter_than_plus() {
        assert_eq!(ex("A+B-C"), "(A+(B-C))");
        assert_eq!(ex("A-B+C"), "((A-B)+C)");
        assert_eq!(ex("A+B+C"), "((A+B)+C)");
        assert_eq!(ex("A-B-C"), "((A-B)-C)");
        assert_eq!(ex("A/B/C"), "((A/B)/C)");
        assert_eq!(ex("A/B◊C"), "(A/(B◊C))");
    }

    // 04 §2.4a, §8.1 [G 56–57]: znak obejmuje całe wyrażenie
    #[test]
    fn unary_sign_covers_whole_expression() {
        assert_eq!(ex("-2-3"), "(-(2-3))");
        assert_eq!(ex("- 2 - 4"), "(-(2-4))");
        assert_eq!(ex("+ 7 + 2"), "(+(7+2))");
        assert_eq!(ex("-A+B"), "(-(A+B))");
        assert_eq!(ex("- SIN (X) ◊ 2 / PI"), "(-((SIN(X)◊2)/PI))");
        assert_eq!(ex("(-2)-3"), "((-2)-3)");
        assert_eq!(ex("A+(-B)"), "(A+(-B))");
        assert_eq!(ex("SIN(-X)"), "SIN((-X))");
        assert_eq!(ex("B(-1,+2)"), "B[(-1),(+2)]");
    }

    // Wielokrotne argumenty: przecinki na poziomie nawiasu (04 §9.1).
    #[test]
    fn multiple_arguments() {
        assert_eq!(ex("MAX(A,B,C)"), "MAX(A,B,C)");
        assert_eq!(ex("MAX(A+1,B(I,J),C)◊2"), "(MAX((A+1),B[I,J],C)◊2)");
        assert_eq!(ex("A(I,J)+A(1,2)"), "(A[I,J]+A[1,2])");
        assert_eq!(ex("DIV(MAX(1,2),-3)"), "DIV(MAX(1,2),(-3))");
        let e = parse_expression("MAX(A,B,C)").unwrap();
        assert!(matches!(e.root(), Some(Item::Call { argc: 3, .. })));
        assert!(parse_expression("MAX(A,)").is_err());
        assert!(parse_expression("MAX(,A)").is_err());
        assert!(parse_expression("(A,B)").is_err());
        assert!(parse_expression("F(*A+1)").is_err());
        assert!(parse_expression("F(.,*A,G())").is_ok());
    }

    // RPN: kolejność elementów i pozycje działań.
    #[test]
    fn rpn_shape_and_positions() {
        let e = parse_expression("A+B-C").unwrap();
        let k: Vec<String> = e
            .items
            .iter()
            .map(|i| match i {
                Item::Var(n) => n.text.clone(),
                Item::Bin { op, line, col } => format!("{}@{line}:{col}", op.symbol()),
                _ => "?".into(),
            })
            .collect();
        assert_eq!(k, ["A", "B", "C", "-@1:4", "+@1:2"]);
    }

    // Limit zagnieżdżenia: błąd translacji, bez przepełnienia stosu.
    #[test]
    fn nesting_limit() {
        let ok = format!("{}1{}", "(".repeat(MAX_NESTING), ")".repeat(MAX_NESTING));
        assert_eq!(ex(&ok).len(), 1);
        let bad = format!(
            "{}1{}",
            "(".repeat(MAX_NESTING + 1),
            ")".repeat(MAX_NESTING + 1)
        );
        assert_eq!(ex_err(&bad).translator_code(), Some(20));
        let calls = format!(
            "{}1{}",
            "A(".repeat(MAX_NESTING + 1),
            ")".repeat(MAX_NESTING + 1)
        );
        assert_eq!(ex_err(&calls).translator_code(), Some(20));
        // głębokie, ale legalne: Display i Drop iteracyjne
        let deep = format!("{}1{}", "ABS(".repeat(MAX_NESTING), ")".repeat(MAX_NESTING));
        let e = parse_expression(&deep).unwrap();
        assert_eq!(e.to_string().len(), 5 * MAX_NESTING + 1);
        // długi łańcuch działań
        let long = vec!["1"; 50_000].join("*");
        drop(parse_expression(&long).unwrap().to_string());
    }

    // 04 §8.1: znak tylko na początku (pod)wyrażenia
    #[test]
    fn sign_positions() {
        assert_eq!(ex("SIN(-X-1)"), "SIN((-(X-1)))");
        assert_eq!(ex("(-A-B)◊2"), "((-(A-B))◊2)");
        assert_eq!(ex("B(-1,-2)"), "B[(-1),(-2)]");
        assert!(parse_expression("--3").is_err());
        assert!(parse_expression("A◊(+-3)").is_err());
    }

    // 04 §1.1, §8.1, §9.1: pierwotne
    #[test]
    fn primaries() {
        assert_eq!(ex("123"), "123");
        assert_eq!(ex("1.23"), "1.23");
        assert_eq!(ex("7.e -2"), "7.E-2");
        assert_eq!(ex("(A+SIN(X◊B))"), "(A+SIN((X◊B)))");
        assert_eq!(ex("B(I,7+J)"), "B[I,(7+J)]");
        assert_eq!(ex("I(2,7)"), "I[2,7]");
        assert_eq!(
            ex("A (3, B (4, J), ENT (C + D)) + S"),
            "(A[3,B[4,J],ENT((C+D))]+S)"
        );
        assert_eq!(ex("SIN(SIN(X))"), "SIN(SIN(X))");
        // funkcja po kluczu 3 znaków: SINUS = SIN [G 40]
        assert!(matches!(
            parse_expression("SINUS(1.7)").unwrap().root(),
            Some(Item::Call { .. })
        ));
        assert!(matches!(
            parse_expression("TG(X)").unwrap().root(),
            Some(Item::Call { .. })
        ));
        assert!(matches!(
            parse_expression("SIA(1)").unwrap().root(),
            Some(Item::Index { argc: 1, .. })
        ));
        // klucze
        let e = parse_expression("ALFABET").unwrap();
        let Some(Item::Var(n)) = e.root() else {
            panic!()
        };
        assert_eq!((n.key4(), n.key3()), ("ALFA", "ALF"));
        // `ALF A` = `ALFA`
        assert_eq!(ex("ALF A + 1"), "(ALFA+1)");
        // PI to zwykła zmienna
        assert!(matches!(
            parse_expression("PI").unwrap().root(),
            Some(Item::Var(_))
        ));
    }

    #[test]
    fn user_call_with_special_args() {
        assert_eq!(ex("F(*A, G(), .)"), "F(*A,G(),.)");
        assert_eq!(ex("F()"), "F()");
        assert!(matches!(
            parse_expression("F(*A)").unwrap().root(),
            Some(Item::UserCall { .. })
        ));
    }

    // 04 §8.1: poprawne przy parsowaniu (błędy wykonania, nie składni)
    #[test]
    fn syntactically_valid_runtime_errors() {
        assert_eq!(ex("A * (-3)"), "(A*(-3))");
        assert_eq!(ex("(-7.2) * B"), "((-7.2)*B)");
        assert_eq!(ex("A / B / 0.0"), "((A/B)/0.0)");
    }

    // 04 §8.2 [G 47, 51–56; SB 18; C1 41]
    #[test]
    fn invalid_expressions_04_8_2() {
        for s in [
            "1A",
            "77.77.00.12",
            "A * - 3.0",
            "2 A",
            "(A+B) (A-B)",
            "2 ◊ - 3",
            "A / - B",
            "5 + -7",
            "5 ◊ -7",
            "(2 - 7) 5",
            "2 * -3",
            "A + / B",
            "A + -4.5678",
            "A * * C",
            "(A + B)C",
            "(A+B",
            "A+B)",
            "A+",
            "",
            "A ◊ ◊ B",
            "(2) (3)",
        ] {
            assert!(parse_expression(s).is_err(), "{s} powinno być błędem");
        }
    }

    #[test]
    fn expression_error_positions() {
        let e = ex_err("A+ -4");
        assert_eq!(e.position(), (1, 4));
        let e = ex_err("A+");
        assert_eq!(e.position(), (1, 3));
        let e = ex_err("77.77.00.12");
        assert_eq!(e.position(), (1, 1));
        let e = ex_err("(A+B");
        assert!(e.to_string().starts_with("wiersz 1, kolumna 5"), "{e}");
    }

    // 11 §5, 05 §2
    #[test]
    fn assignments() {
        let Stmt::Assign { target, value } = stmt("ALF A = 1 + B") else {
            panic!()
        };
        assert!(matches!(target, LValue::Var(n) if n.text == "ALFA"));
        assert_eq!(value.to_string(), "(1+B)");
        let Stmt::Assign { target, .. } = stmt("A(I+1, J) = B") else {
            panic!()
        };
        let LValue::Elem { name, indices } = target else {
            panic!()
        };
        assert_eq!((name.text.as_str(), indices.len()), ("A", 2));
        // kolizje nazwa/zwrot [11 §5]
        for src in [
            "GDYA=B",
            "STOP = 3",
            "LINIA = 1",
            "DRUKUJ(3) = 1",
            "GDY (2) = 5",
        ] {
            assert!(matches!(stmt(src), Stmt::Assign { .. }), "{src}");
        }
        let Stmt::Assign { target, .. } = stmt("GDYA=B") else {
            panic!()
        };
        assert!(matches!(target, LValue::Var(n) if n.text == "GDYA"));
        // `SIN = 2`: nazwa funkcji jako zmienna prosta [06 §1.5]
        assert!(matches!(stmt("SIN = 2"), Stmt::Assign { .. }));
    }

    // 05 §2.2 [G 99]
    #[test]
    fn multiple_assignment() {
        let Stmt::AssignMulti {
            name,
            indices,
            value,
        } = stmt("A(L1, =I2, =I3) = W + 1")
        else {
            panic!()
        };
        assert_eq!(name.text, "A");
        assert!(matches!(&indices[0], MultiIndex::Expr(_)));
        assert!(matches!(&indices[1], MultiIndex::Control(n) if n.text == "I2"));
        assert!(matches!(&indices[2], MultiIndex::Control(n) if n.text == "I3"));
        assert_eq!(value.to_string(), "(W+1)");
        assert!(matches!(stmt("A(=I) = 0"), Stmt::AssignMulti { .. }));
    }

    // 05 §3 [G 84]
    #[test]
    fn skocz_do() {
        assert_eq!(tgt(&stmt("SKOCZ DO 1A")), "1A");
        assert_eq!(tgt(&stmt("SKOCZ DO : NASTEPNY")), "NEXT");
        assert_eq!(tgt(&stmt("SKOCZ DO NASTEPNY")), "NEXT");
        assert_eq!(tgt(&stmt("skocz do 6")), "6");
        assert!(stmt_err("SKOCZ DO").position().0 == 1);
        assert!(parse_program("SKOCZ DO A").is_err());
    }

    // 05 §4.1 [G 85–88]
    #[test]
    fn gdy() {
        let Stmt::Gdy {
            rel,
            left,
            right,
            then_,
            else_,
        } = stmt("GDY A > .07 : 1, INACZEJ 2")
        else {
            panic!()
        };
        assert_eq!(rel, Rel::Greater);
        assert_eq!(
            (left.to_string(), right.to_string()),
            ("A".into(), ".07".into())
        );
        assert!(matches!(then_, Target::Label(l) if l.text == "1"));
        assert!(matches!(else_, Target::Label(l) if l.text == "2"));
        let Stmt::Gdy { then_, else_, .. } = stmt("GDY SIN (X) > 0 : NASTEPNY, INACZEJ 1A") else {
            panic!()
        };
        assert_eq!(then_, Target::Next);
        assert!(matches!(else_, Target::Label(l) if l.text == "1A"));
        let Stmt::Gdy {
            rel, left, else_, ..
        } = stmt("GDY A-B/C=0 : 77, INACZEJ NASTEPNY")
        else {
            panic!()
        };
        assert_eq!(rel, Rel::Equal);
        assert_eq!(left.to_string(), "(A-(B/C))");
        assert_eq!(else_, Target::Next);
        // `]` ≡ `>`
        let a = stmt("GDY A ] B : 1A, INACZEJ NASTEPNY");
        let b = stmt("GDY A > B : 1A, INACZEJ NASTEPNY");
        assert_eq!(a, b);
        // GDYA = B : … to zwrot GDY ze zmienną A [11 §5]
        let Stmt::Gdy { rel, left, .. } = stmt("GDYA = B : 1, INACZEJ 2") else {
            panic!()
        };
        assert_eq!((rel, left.to_string()), (Rel::Equal, "A".into()));
        let Stmt::Gdy { left, right, .. } = stmt("GDY DOKL (I,J) = EPSYLON : 1, INACZEJ 2") else {
            panic!()
        };
        assert_eq!(
            (left.to_string(), right.to_string()),
            ("DOKL[I,J]".into(), "EPSYLON".into())
        );
        // obie etykiety obowiązkowe [05 §4.1]
        assert!(parse_program("GDY A > B : 1").is_err());
        assert!(parse_program("GDY A > B : 1, 2").is_err());
        assert!(parse_program("GDY A < B : 1, INACZEJ 2").is_err());
    }

    // 05 §5 [G 89]
    #[test]
    fn skocz_wedlug() {
        let Stmt::SkoczWedlug { index, targets } = stmt("SKOCZ WEDLUG I-1 : 1A, NASTEPNY, 1, 2A7")
        else {
            panic!()
        };
        assert_eq!(index.to_string(), "(I-1)");
        assert_eq!(targets.len(), 4);
        assert_eq!(targets[1], Target::Next);
        assert!(parse_program("SKOCZ WEDLUG I 1A").is_err());
    }

    // 05 §6.1 [G 90, 97]
    #[test]
    fn powtorz() {
        let Stmt::Powtorz {
            from,
            var,
            start,
            step,
            limit,
        } = stmt("POWTORZ OD 1 : A = 0.1 (A1 ◊ (7 - B)) C + 1")
        else {
            panic!()
        };
        assert_eq!(from.unwrap().text, "1");
        assert_eq!(var.text, "A");
        assert_eq!(start.to_string(), "0.1");
        assert_eq!(step.to_string(), "(A1◊(7-B))");
        assert_eq!(limit.to_string(), "(C+1)");
        // j zmienna: `N (-1) 0` to nie indeks N(-1)
        let Stmt::Powtorz {
            from,
            start,
            step,
            limit,
            ..
        } = stmt("POWTORZ : I = N (-1) 0")
        else {
            panic!()
        };
        assert!(from.is_none());
        assert_eq!(
            (start.to_string(), step.to_string(), limit.to_string()),
            ("N".into(), "(-1)".into(), "0".into())
        );
        assert!(matches!(
            stmt("POWTORZ : I = 0 (1) 4"),
            Stmt::Powtorz { .. }
        ));
        assert!(matches!(
            stmt("POWTORZ OD 1 ERF : C3 = 0.01(0.01)1."),
            Stmt::Powtorz { .. }
        ));
        let Stmt::Powtorz { start, .. } = stmt("POWTORZ : Z = -3. (1) 5") else {
            panic!()
        };
        assert_eq!(start.to_string(), "(-3.)");
        assert!(parse_program("POWTORZ : I = 0 1 4").is_err());
    }

    // 05 §9–10 [G 107–108, 219–220]
    #[test]
    fn stop_i_koniec() {
        assert!(matches!(
            stmt("STOP 1ETY"),
            Stmt::Stop(Some(Target::Label(_)))
        ));
        assert!(matches!(
            stmt("STOP NASTEPNY"),
            Stmt::Stop(Some(Target::Next))
        ));
        assert!(matches!(
            stmt("STOP:1A"),
            Stmt::Stop(Some(Target::Label(_)))
        ));
        // N1: STOP bez etykiety jest błędem (05 §9, G 107).
        assert!(matches!(stmt_err("STOP"), ParseError::Syntax { .. }));
        assert_eq!(stmt("KONIEC"), Stmt::Koniec(None));
        assert_eq!(stmt("KONIEC  0"), Stmt::Koniec(Some(0)));
        assert_eq!(stmt("KONIEC : 3"), Stmt::Koniec(Some(3)));
        assert_eq!(stmt("KONIEC:O"), Stmt::Koniec(Some(0))); // SB 89
        assert!(parse_program("KONIEC : 32001").is_err());
    }

    // 07 §2.1 [G 110; SB 16, 38; JL 95]
    #[test]
    fn drukuj() {
        let Stmt::Drukuj { params, items } = stmt("DRUKUJ (1) : 123") else {
            panic!()
        };
        assert_eq!((params.len(), items.len()), (1, 1));
        let p = |s: &str| {
            let Stmt::Drukuj { params, items } = stmt(s) else {
                panic!("{s}")
            };
            (
                params
                    .iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join("|"),
                items
                    .iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join("|"),
            )
        };
        assert_eq!(p("DRUKUJ (5,2) : Y"), ("5|2".into(), "Y".into()));
        assert_eq!(p("DRUKUJ (5.2) : Y"), ("5|2".into(), "Y".into()));
        assert_eq!(p("DRUKUJ (3.4,5):Y"), ("3|4|5".into(), "Y".into()));
        assert_eq!(p("DRUKUJ (3,4.5):Y"), ("3|4|5".into(), "Y".into()));
        assert_eq!(p("DRUKUJ (3.4.5):Y"), ("3|4|5".into(), "Y".into()));
        assert_eq!(p("DRUKUJ (I. J) : A"), ("I|J".into(), "A".into()));
        assert_eq!(
            p("DRUKUJ (I+1,J) : A,B (3)"),
            ("(I+1)|J".into(), "A|B[3]".into())
        );
        assert_eq!(p("DRUKUJ(1):-7+X, 5"), ("1".into(), "(-(7+X))|5".into()));
        assert_eq!(p("DRUKUJ (A(1,2),3) : 4"), ("A[1,2]|3".into(), "4".into()));
        assert!(parse_program("DRUKUJ (1,2,3,4) : A").is_err());
        assert!(parse_program("DRUKUJ () : A").is_err());
        assert!(parse_program("DRUKUJ (1) :").is_err());
        assert!(parse_program("DRUKUJ 1 : A").is_err());
    }

    // 07 §3 [G 118–125]
    #[test]
    fn spacja_linia_strona() {
        assert_eq!(stmt("LINIA"), Stmt::Linia(None));
        assert!(matches!(stmt("LINIA : 5"), Stmt::Linia(Some(_))));
        assert!(matches!(stmt("LINII 2"), Stmt::Linia(Some(_))));
        assert_eq!(stmt("SPACJA"), Stmt::Spacja(None));
        let Stmt::Spacja(Some(e)) = stmt("SPACJI -I") else {
            panic!()
        };
        assert_eq!(e.to_string(), "(-I)");
        let Stmt::Spacja(Some(e)) = stmt("SPACJI I+2") else {
            panic!()
        };
        assert_eq!(e.to_string(), "(I+2)");
        assert_eq!(stmt("STRONA"), Stmt::Strona);
        assert!(parse_program("LINIA (1) (2)").is_err());
    }

    #[test]
    fn tekst_takes_raw_lines() {
        let src = "LINIA\nTEKST\n  TO  JEST  TE\nTEKST\n  KST\nSTOP NASTEPNY\nKONIEC\n";
        let p = parse_program(src).unwrap();
        assert_eq!(p.sentences.len(), 5);
        let Stmt::Tekst { lines } = &p.sentences[1].node else {
            panic!()
        };
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "  TO  JEST  TE");
        assert_eq!(lines[0].no, 3);
        assert_eq!(p.sentences[2].line, 4);
        let src = "TEKST WIERSZY 2 :\nA = 1\n\nSTOP 1\nKONIEC\n";
        let p = parse_program(src).unwrap();
        let Stmt::TekstWierszy { count, lines } = &p.sentences[0].node else {
            panic!()
        };
        assert_eq!(*count, 2);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[1].text, "");
        assert!(matches!(p.sentences[1].node, Stmt::Stop(_)));
        assert!(parse_program("TEKST WIERSZY\nA\n").is_err());
    }

    // 07 §4, 06 §2–3
    #[test]
    fn czytaj_calkowite_blok() {
        let Stmt::Czytaj(items) = stmt("CZYTAJ : A2, *I1, B(3), * C") else {
            panic!()
        };
        assert_eq!(items.len(), 4);
        assert!(matches!(&items[1], ReadItem::Block(n) if n.text == "I1"));
        assert!(matches!(&items[2], ReadItem::Var(LValue::Elem { .. })));
        let Stmt::Calkowite(items) = stmt("CALKOWITE : I,I2, * A, F ( ), MAT") else {
            panic!()
        };
        assert_eq!(items.len(), 5);
        assert!(matches!(&items[2], DeclItem::Block(_)));
        assert!(matches!(&items[3], DeclItem::Func(n) if n.text == "F"));
        let Stmt::Blok { dims, names } = stmt("BLOK (12 ◊ 2 + 7 + 2) : K") else {
            panic!()
        };
        assert_eq!(dims[0].to_string(), "(((12◊2)+7)+2)");
        assert_eq!(names.len(), 1);
        let Stmt::Blok { dims, names } = stmt("BLOK(3,8): ALFA, G2") else {
            panic!()
        };
        assert_eq!((dims.len(), names.len()), (2, 2));
        assert!(parse_program("BLOK 3 : A").is_err());
    }

    // 05 §7 [G 103–104]
    #[test]
    fn gdy_byl_nadmiar() {
        let Stmt::GdyBylNadmiar { then_, else_ } = stmt("GDY BYL NADMIAR : 1A, INACZEJ 2") else {
            panic!()
        };
        assert!(matches!(then_, Target::Label(_)));
        assert!(matches!(else_, Target::Label(_)));
        assert!(matches!(
            stmt("GDY BYL NADMIAR : NASTEPNY,, INACZEJ NASTEPNY"),
            Stmt::GdyBylNadmiar {
                then_: Target::Next,
                else_: Target::Next
            }
        ));
    }

    // N2: 03 §11.1 T3
    #[test]
    fn int_literal_range() {
        assert!(parse_program("A = 8388607\nSTOP 1A\n").is_ok());
        let e = stmt_err("A = 8388608");
        assert_eq!(e.translator_code(), Some(4));
        assert_eq!(
            stmt_err("A = 99999999999999999999999999").translator_code(),
            Some(4)
        );
        assert!(parse_program("A = 0000000000008388607").is_ok());
    }

    // W1, N3
    #[test]
    fn tekst_wierszy_too_few_lines() {
        let e = stmt_err("TEKST WIERSZY 18446744073709551615\nabc\nKONIEC");
        assert_eq!(e.translator_code(), Some(7));
        assert_eq!(
            stmt_err("TEKST WIERSZY 3\nabc\n").translator_code(),
            Some(7)
        );
        assert_eq!(stmt_err("TEKST").translator_code(), None);
        assert!(matches!(stmt_err("TEKST"), ParseError::Source(_)));
        assert_eq!(
            stmt_err("TEKST WIERSZY 99999999999999999999999\nx\n").translator_code(),
            Some(7)
        );
    }

    #[test]
    fn unsupported_forms() {
        assert!(matches!(
            stmt("GDY KLUCZ 7 : 1A, INACZEJ 2"),
            Stmt::GdyKlucz { .. }
        ));
        // Bęben jest obsługiwany (M4b), taśmy dalej nie [09 §2].
        assert!(matches!(
            stmt("PISZ NA BEBEN OD 1 : A, *B"),
            Stmt::PiszNaBeben { .. }
        ));
        assert!(matches!(
            stmt("CZYTAJ Z BEBNA OD J*2 : *B,A"),
            Stmt::CzytajZBebna { .. }
        ));
        // Taśmy (M6) mają własne zdania [09 §2.5].
        assert!(matches!(stmt("ZNAJDZ 0 : DANE"), Stmt::Znajdz { .. }));
        assert!(matches!(
            stmt("OTWORZ 1, * : DAL, 1, 10"),
            Stmt::Otworz { .. }
        ));
        assert!(matches!(stmt("ZAMKNIJ (Z) TMA"), Stmt::Zamknij { .. }));
        assert!(matches!(
            stmt("ZAPISZ 0, I : B,A,D"),
            Stmt::ZapiszTasma { .. }
        ));
        // `ZAPISZ TMA, I : * A` — gwiazdka na liście jest błędem [G 165].
        assert!(parse_program("ZAPISZ TMA, I : * A").is_err());
        assert_eq!(
            parse_program("JEZYK SAKO").unwrap_err().translator_code(),
            Some(29)
        );
        assert_eq!(
            parse_program("JEZYK SAS : A,*")
                .unwrap_err()
                .translator_code(),
            Some(57)
        );
    }

    /// Zdania podprogramów i rozdziałów [08 §2–3, §5–6; G 180–215].
    #[test]
    fn subprogram_statements() {
        let formals = |v: &[Formal]| -> String {
            v.iter()
                .map(|f| match f.kind {
                    FormalKind::Var => f.name.text.clone(),
                    FormalKind::Block => format!("*{}", f.name),
                    FormalKind::Func => format!("{}()", f.name),
                })
                .collect::<Vec<_>>()
                .join(",")
        };
        let head = |s: &str| match stmt(s) {
            Stmt::Podprogram {
                results,
                name,
                args,
                formula,
            } => format!(
                "{}|{}|{}|{formula}",
                formals(&results),
                name,
                formals(&args)
            ),
            o => panic!("{s}: {o:?}"),
        };
        // Przykłady poprawne [G 198]: dwukropek i nawiasy opcjonalne.
        assert_eq!(head("PODPROGRAM : ALARM"), "|ALARM||false");
        assert_eq!(head("PODPROGRAM AL1 (A, * B,F())"), "|AL1|A,*B,F()|false");
        assert_eq!(head("PODPROGRAM : ( )= ALARM( )"), "|ALARM||true");
        assert_eq!(
            head("PODPROGRAM : (A,* B) = F (C, * D,F1())"),
            "A,*B|F|C,*D,F1()|true"
        );
        assert_eq!(
            head("PODPROGRAM: = F (A1, * C1, * B1)"),
            "|F|A1,*C1,*B1|true"
        );
        // Błędne [G 199]: wyrażenie jako parametr formalny.
        stmt_err("PODPROGRAM : ALA (A (3)* 2)");
        assert!(matches!(stmt("WROC"), Stmt::Wroc));
        assert!(matches!(stmt("ROZDZIAL : 12"), Stmt::Rozdzial(12)));
        assert!(matches!(stmt("ROZDZIAL 0"), Stmt::Rozdzial(0)));
        assert_eq!(stmt_err("ROZDZIAL : 32001").translator_code(), Some(8));
        assert!(matches!(
            stmt("IDZ DO ROZDZIALU : 2"),
            Stmt::IdzDoRozdzialu(_)
        ));
        assert!(matches!(stmt("KONIEC ROZDZIALU"), Stmt::KoniecRozdzialu));
        // Formuła operacyjna [G 184–185]: pusta lista wyników, argumenty specjalne.
        let Stmt::Operacyjna { results, call } = stmt("(*C) = FORM (K, *B, ., F())") else {
            panic!()
        };
        assert_eq!(formals(&results), "*C");
        assert_eq!(call.to_string(), "FORM(K,*B,.,F())");
        assert!(matches!(
            stmt("( )= F"),
            Stmt::Operacyjna { results, .. } if results.is_empty()
        ));
        assert!(matches!(
            stmt("( ) = F (. , K, ., * C)"),
            Stmt::Operacyjna { .. }
        ));
        // Kropka na liście wyników: błąd [G 186].
        stmt_err("(.) = F1 (., ., *C)");
        let Stmt::Podstaw { call } = stmt("PODSTAW : F (A, ., *B)") else {
            panic!()
        };
        assert_eq!(call.to_string(), "F(A,.,*B)");
        // Wartość funkcji [G 207, 210].
        assert!(matches!(stmt("F( ) = A + 1"), Stmt::FuncValue { .. }));
        assert!(matches!(
            stmt("A1B ( )[ 7.77.3 ◊ A"),
            Stmt::FuncValueLogic { .. }
        ));
    }

    #[test]
    fn unsupported_takes_raw_lines() {
        let src = "TABLICA (2) : A\n1 2 3\n*\nA = 1\n";
        let p = parse_program(src).unwrap();
        assert_eq!(p.sentences.len(), 2);
        let Stmt::Tablica { dims, data, .. } = &p.sentences[0].node else {
            panic!()
        };
        assert_eq!(dims.len(), 1);
        assert_eq!(data.len(), 2);
        // druk G 74: zakresy bez nawiasów
        let p = parse_program("TABLICA 1,2 : A\n1 2 3 4 5 6\n*\n").unwrap();
        assert!(matches!(&p.sentences[0].node, Stmt::Tablica { dims, .. } if dims.len() == 2));
    }

    #[test]
    fn prefix_and_program_parts() {
        let src = "TRANSLACJA\n1A) * ? A = 1\nDANE\n5 6\n";
        let p = parse_program(src).unwrap();
        assert_eq!(p.header.len(), 1);
        let s = &p.sentences[0];
        assert_eq!(
            (s.labels.len(), s.stars, s.line, s.conditional),
            (1, 1, 2, true)
        );
        assert_eq!(s.labels[0].text, "1A");
        assert_eq!(p.data.as_deref(), Some("5 6\n"));
    }

    #[test]
    fn syntax_error_positions() {
        // błąd w drugim wierszu, kolumna tokenu
        let e = stmt_err("A = 1\nB = 2A\n");
        assert_eq!(e.position(), (2, 5));
        let e = stmt_err("A = 1 +\n");
        assert_eq!(e.position(), (1, 8));
        let e = stmt_err("SKOCZ DO\n");
        assert_eq!(e.position(), (1, 9));
        // błąd po przeniesieniu `,-`
        let e = stmt_err("DRUKUJ (1) : A, -\n   B + \n");
        assert_eq!(e.position().0, 2);
        // błędy leksyki i źródła przechodzą przez ParseError
        assert!(matches!(stmt_err("A = 1;\n"), ParseError::Lex(_)));
        assert!(stmt_err("A = 1;\n").to_string().contains("niedozwolony"));
        assert!(stmt_err("1A)\n").position().0 == 1);
    }
}
