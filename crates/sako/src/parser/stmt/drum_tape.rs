//! Bęben i taśmy magnetyczne: PISZ NA BEBEN, CZYTAJ Z BEBNA, OTWORZ… (09).

use super::*;

/// Bęben i taśmy magnetyczne: PISZ NA BEBEN, CZYTAJ Z BEBNA, OTWORZ… (09).
pub(super) fn parse_drum_tape(kw: Keyword, c: &mut Cur<'_>) -> R<Option<Stmt>> {
    let stmt = match kw {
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
        _ => return Ok(None),
    };
    Ok(Some(stmt))
}
