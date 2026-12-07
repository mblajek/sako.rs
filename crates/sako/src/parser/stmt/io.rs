//! Wejście/wyjście: DRUKUJ, TEKST, LINIA, SPACJA, STRONA, CZYTAJ i pokrewne (07).

use super::*;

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
                    text: std::mem::take(cur).into(),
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
pub(super) fn parse_drukuj(rest: &[Token], eof: (u32, u32)) -> R<Stmt> {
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

/// Wejście/wyjście: TEKST, LINIA, SPACJA, STRONA, CZYTAJ, DRUKUJ OKTALNIE/WIERSZ (07).
pub(super) fn parse_io(kw: Keyword, c: &mut Cur<'_>) -> R<Option<Stmt>> {
    let stmt = match kw {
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
        _ => return Ok(None),
    };
    Ok(Some(stmt))
}
