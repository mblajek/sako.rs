//! Podprogramy i rozdziały: PODPROGRAM, WROC, PODSTAW, ROZDZIAL (08).

use super::*;

/// Podprogramy i rozdziały: PODPROGRAM, WROC, PODSTAW, ROZDZIAL (08).
pub(super) fn parse_subprogram(kw: Keyword, c: &mut Cur<'_>) -> R<Option<Stmt>> {
    let stmt = match kw {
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
        _ => return Ok(None),
    };
    Ok(Some(stmt))
}
