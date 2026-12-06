//! Deklaracje i pamięć: CALKOWITE, BLOK, TABLICA, STRUKTURA, JEZYK SAS/SAKO (06).

use super::*;

/// Błąd 57: zła lista parametrów `JEZYK SAS` [G 380].
fn bad_sas_list<T>(c: &Cur<'_>) -> R<T> {
    Err(ParseError::Translator {
        code: 57,
        line: c.peek().map_or(c.eof.0, |t| t.line),
        col: c.peek().map_or(c.eof.1, |t| t.col),
        message: "zła lista parametrów JEZYK SAS".into(),
    })
}

/// Deklaracje i pamięć: CALKOWITE, BLOK, TABLICA, STRUKTURA, JEZYK SAS/SAKO (06).
pub(super) fn parse_declaration(kw: Keyword, c: &mut Cur<'_>) -> R<Option<Stmt>> {
    let stmt = match kw {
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
        // `JEZYK SAS [:] [b1,…]`: nazwy z opcjonalną `*`; zła lista to błąd 57 [G 178, 380].
        Keyword::JezykSas => {
            c.opt_colon();
            let mut names = Vec::new();
            while c.peek().is_some() {
                c.eat(Tok::Star);
                match c.expect_name("nazwa na liście JEZYK SAS") {
                    Ok(n) => names.push(n),
                    Err(_) => return bad_sas_list(c),
                }
                if c.peek().is_some() && !c.eat(Tok::Comma) {
                    return bad_sas_list(c);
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
                line: c.peek().map_or(c.eof.0, |t| t.line),
                col: c.peek().map_or(c.eof.1, |t| t.col),
                message: "JEZYK SAKO w programie, który jest w SAKO".into(),
            })
        }
        _ => return Ok(None),
    };
    Ok(Some(stmt))
}
