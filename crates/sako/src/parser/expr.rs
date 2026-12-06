//! Wyrażenia: zejście rekurencyjne i shunting-yard do RPN (04 §2.2, §9.1).

use super::*;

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

fn nesting_error(t: &Token) -> ParseError {
    ParseError::Translator {
        code: 20,
        line: t.line,
        col: t.col,
        message: format!("zagnieżdżenie nawiasów głębsze niż {MAX_NESTING}"),
    }
}

impl<'a> Cur<'a> {
    // ---- wyrażenia ------------------------------------------------------

    /// `wyr := [±] suma` (04 §9.1) algorytmem shunting-yard; wynik w RPN, bez rekurencji.
    ///
    /// Stos operatorów trzyma działania, znaki jednoargumentowe oraz znaczniki otwartych
    /// grup: `(` i `NAZWA(`. Przecinek na poziomie nawiasu wywołania zamyka kolejny argument
    /// (zliczanie argumentów, `argc`). Wyrażenie kończy się na pierwszym tokenie, który nie
    /// pasuje (np. `)` lub `,` poza nawiasem), o czym decyduje wołający.
    pub(super) fn expr(&mut self) -> R<Expr> {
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
                            int: int_value(&t.text, kind),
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
    pub(super) fn call_expr(&mut self) -> R<Expr> {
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

    /// Lista wyrażeń rozdzielonych przecinkami (co najmniej jedno).
    pub(super) fn expr_list(&mut self) -> R<Vec<Expr>> {
        let mut v = vec![self.expr()?];
        while self.eat(Tok::Comma) {
            v.push(self.expr()?);
        }
        Ok(v)
    }

    /// Wyrażenie logiczne ZAM-41 (04 §5.2, [G 140–151]) algorytmem shunting-yard, wynik w RPN.
    /// Priorytety od najsilniejszego: przesunięcie `*` (obsługiwane od razu, jako przyrostek),
    /// iloczyn `◊`, negacja `-` (obejmuje cały iloczyn), suma `+`.
    pub(super) fn log_expr(&mut self) -> R<LogExpr> {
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
    pub(super) fn shift_amount(&mut self) -> R<LogItem> {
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
}
