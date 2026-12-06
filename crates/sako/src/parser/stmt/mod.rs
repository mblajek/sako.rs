//! Zdania: rozdzielanie zwrotów na grupy, przypisania i wspólne elementy
//! (cele skoków, listy, lvalue). Grupy zwrotów w podmodułach.

use super::*;

mod control;
mod declarations;
mod drum_tape;
mod io;
mod subprograms;

use control::{parse_control, parse_powtorz};
use declarations::parse_declaration;
use drum_tape::parse_drum_tape;
use io::{parse_drukuj, parse_io};
use subprograms::parse_subprogram;

impl<'a> Cur<'a> {
    /// Lista formalna w nawiasach: `( [*]nazwa | nazwa( ) , … )`; `(` już zjedzony, zjada `)`.
    /// `allow_func`: nazwy podprogramów `F()` (tylko argumenty, nie wyniki) [G 192].
    pub(super) fn formal_list(&mut self, allow_func: bool) -> R<Vec<Formal>> {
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
    pub(super) fn result_list(&mut self) -> R<Vec<Formal>> {
        if self.kind() == Some(Tok::Dot) {
            return self.err("na liście wyników nie może wystąpić kropka [G 186]");
        }
        self.formal_list(false)
    }

    /// Lista `CZYTAJ`-podobna: `a`, `*A`, `B(3)` rozdzielone przecinkami [G 129, 152].
    pub(super) fn read_items(&mut self) -> R<Vec<ReadItem>> {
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
    pub(super) fn target(&mut self) -> R<Target> {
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
    pub(super) fn inaczej_target(&mut self) -> R<Target> {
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
    pub(super) fn index_list(&mut self, multi: bool) -> R<Vec<MultiIndex>> {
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

    pub(super) fn lvalue(&mut self) -> R<LValue> {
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
    pub(super) fn dims_list(&mut self) -> R<Vec<Expr>> {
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

    pub(super) fn name_list(&mut self) -> R<Vec<Name>> {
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

/// Zdanie ze zwrotem; zwroty nieobsługiwane w M1 dają [`Stmt::Unsupported`].
/// Rozdziela zwrot do funkcji grup; każda zwraca `None` dla cudzego zwrotu.
pub(super) fn parse_keyword(kw: Keyword, len: usize, rest: &[Token], eof: (u32, u32)) -> R<Stmt> {
    match kw {
        // `POWTORZOD` (9 znaków) = z `OD e`; `OD` bez znaczenia [G 90].
        Keyword::Powtorz => return parse_powtorz(rest, len == "POWTORZOD".len(), eof),
        Keyword::Drukuj => return parse_drukuj(rest, eof),
        _ => {}
    }
    let mut c = Cur::new(rest, eof);
    let groups: [KeywordGroup; 5] = [
        parse_control,
        parse_declaration,
        parse_io,
        parse_subprogram,
        parse_drum_tape,
    ];
    for group in groups {
        if let Some(stmt) = group(kw, &mut c)? {
            c.finish()?;
            return Ok(stmt);
        }
    }
    Ok(Stmt::Unsupported {
        kind: UnsupportedKind::Keyword(kw),
        tokens: rest.to_vec(),
        raw: Vec::new(),
    })
}

/// Funkcja grupy zwrotów: `None`, gdy zwrot do niej nie należy.
type KeywordGroup = fn(Keyword, &mut Cur<'_>) -> R<Option<Stmt>>;

/// Przypisanie (bez zwrotu): `A = w`, `A(i,…) = w`, wielokrotne `A(l,=i) = w`;
/// formuła operacyjna `( … ) = F (…)`, wartość funkcji `F( ) = a` i `F( ) [ a` (11 §3.5).
pub(super) fn parse_assignment(tokens: &[Token], eof: (u32, u32)) -> R<Stmt> {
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
