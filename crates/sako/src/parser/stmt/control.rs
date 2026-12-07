//! Zdania sterujące: skoki, GDY, POWTORZ, STOP, KONIEC (05).

use super::*;

/// `POWTORZ [OD e] : i = j (k) l` (05 §6.1; [G 90]).
pub(super) fn parse_powtorz(rest: &[Token], with_od: bool, eof: (u32, u32)) -> R<Stmt> {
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
        // Stała całkowita poza ±8 388 607: błąd translacji 4, jak w wyrażeniach [03 §11.1 T3, G 23, 378].
        Some(Tok::Number(NumKind::Int))
            if !super::super::int_literal_fits(&c.peek().unwrap().text) =>
        {
            let t = c.bump().unwrap();
            return Err(ParseError::Translator {
                code: 4,
                line: t.line,
                col: t.col,
                message: format!("stała całkowita „{}” poza zakresem ±8388607", t.text),
            });
        }
        Some(Tok::Number(k)) if k != NumKind::Dotted => {
            let t = c.bump().unwrap();
            Expr::single(Item::Num(Number {
                int: int_value(&t.text, k),
                text: t.text.to_string(),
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

/// Sterowanie: skoki, GDY, STOP, KONIEC (05).
pub(super) fn parse_control(kw: Keyword, c: &mut Cur<'_>) -> R<Option<Stmt>> {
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
        _ => return Ok(None),
    };
    Ok(Some(stmt))
}
