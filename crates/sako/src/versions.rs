//! Wersje zmiennych prostych względem `CALKOWITE`, rozstrzygane w czasie translacji.
//!
//! Typ zmiennej jest własnością miejsca w tekście programu, a nie wartości: użycie nazwy przed
//! `CALKOWITE : Z` i po nim to dwie różne wielkości (przed: ułamkowa, po: całkowita, bez wartości)
//! [G 65, 06 §2.3]. Przejście [`resolve`] przepisuje każde użycie zmiennej prostej, które w tekście
//! jednostki (program główny albo podprogram, rozdziały osobno) poprzedza pierwszą deklarację tej
//! nazwy, na nazwę „sprzed deklaracji” ([`before_declaration`]). Dalej interpreter nie musi
//! niczego zgadywać: nazwa z `declared` jest całkowita, nazwa „sprzed” to osobny klucz
//! ułamkowy. Kolejność jest tekstowa, a nie kolejność wykonania (skoki i pętle jej nie zmieniają).

use crate::ast::*;
use std::collections::{HashMap, HashSet};

/// Pierwszy znak nazwy sprzed deklaracji: litera `A..Z` zastąpiona znakiem sterującym 1..26
/// (wzajemnie jednoznacznie, jeden bajt, więc klucze 4-znakowe się nie sklejają).
fn mark(c: u8) -> Option<char> {
    c.is_ascii_uppercase().then(|| (c - 0x40) as char)
}

/// Nazwa „sprzed deklaracji” `CALKOWITE` dla tekstu nazwy (`None`, gdy nie zaczyna się od litery).
pub fn before_declaration(text: &str) -> Option<String> {
    let first = *text.as_bytes().first()?;
    Some(format!("{}{}", mark(first)?, &text[1..]))
}

/// Tekst nazwy do wyświetlenia: cofa znak zastępczy z [`before_declaration`].
pub fn display_text(text: &str) -> String {
    match text.as_bytes().first() {
        Some(&b) if (1..=26).contains(&b) => format!("{}{}", (b + 0x40) as char, &text[1..]),
        _ => text.to_string(),
    }
}

/// Czy tekst jest nazwą sprzed deklaracji.
#[cfg(test)]
pub fn is_before_declaration(text: &str) -> bool {
    matches!(text.as_bytes().first(), Some(1..=26))
}

fn key4(n: &Name) -> String {
    n.key4().to_string()
}

fn items_expr(e: &mut Expr, f: &mut dyn FnMut(&mut Name)) {
    for it in &mut e.items {
        if let Item::Var(n) = it {
            f(n);
        }
    }
}

fn items_log(e: &mut LogExpr, f: &mut dyn FnMut(&mut Name)) {
    for it in &mut e.items {
        if let LogItem::Var(n) | LogItem::ShiftVar { name: n, .. } = it {
            f(n);
        }
    }
}

fn lvalue(l: &mut LValue, f: &mut dyn FnMut(&mut Name)) {
    match l {
        LValue::Var(n) => f(n),
        LValue::Elem { indices, .. } => indices.iter_mut().for_each(|e| items_expr(e, f)),
    }
}

fn read_items(items: &mut [ReadItem], f: &mut dyn FnMut(&mut Name)) {
    for it in items {
        if let ReadItem::Var(l) = it {
            lvalue(l, f);
        }
    }
}

/// Odwiedza zmienne proste zdania (nazwy elementów bloków, funkcji i bloków pomija).
fn vars_mut(s: &mut Stmt, f: &mut dyn FnMut(&mut Name)) {
    match s {
        Stmt::Assign { target, value } => {
            lvalue(target, f);
            items_expr(value, f);
        }
        Stmt::AssignMulti { indices, value, .. } => {
            for m in indices {
                match m {
                    MultiIndex::Expr(e) => items_expr(e, f),
                    MultiIndex::Control(n) => f(n),
                }
            }
            items_expr(value, f);
        }
        Stmt::SkoczWedlug { index: e, .. }
        | Stmt::GdyKlucz { key: e, .. }
        | Stmt::Zmien(e)
        | Stmt::IdzDoRozdzialu(e)
        | Stmt::Zamknij { station: e, .. }
        | Stmt::Podstaw { call: e }
        | Stmt::FuncValue { value: e, .. } => items_expr(e, f),
        Stmt::Linia(e) | Stmt::Spacja(e) => e.iter_mut().for_each(|e| items_expr(e, f)),
        Stmt::Gdy { left, right, .. } => {
            items_expr(left, f);
            items_expr(right, f);
        }
        Stmt::Powtorz {
            var,
            start,
            step,
            limit,
            ..
        } => {
            f(var);
            [start, step, limit]
                .into_iter()
                .for_each(|e| items_expr(e, f));
        }
        Stmt::Drukuj { params, items } => params
            .iter_mut()
            .chain(items)
            .for_each(|e| items_expr(e, f)),
        Stmt::DrukujOktalnie(items) => items.iter_mut().for_each(|e| items_expr(e, f)),
        Stmt::Czytaj(items) | Stmt::CzytajOktalnie(items) => read_items(items, f),
        Stmt::PiszNaBeben { addr, items } | Stmt::CzytajZBebna { addr, items } => {
            items_expr(addr, f);
            read_items(items, f);
        }
        Stmt::Otworz {
            station,
            section,
            validity,
            ..
        } => {
            items_expr(station, f);
            section
                .iter_mut()
                .chain(validity)
                .for_each(|e| items_expr(e, f));
        }
        Stmt::ZapiszTasma { station, first, .. } => {
            items_expr(station, f);
            if let Some(l) = first {
                lvalue(l, f);
            }
        }
        Stmt::Znajdz {
            station, section, ..
        } => {
            items_expr(station, f);
            section.iter_mut().for_each(|e| items_expr(e, f));
        }
        Stmt::Posun { station, block } => {
            items_expr(station, f);
            items_expr(block, f);
        }
        Stmt::Pobierz { station, from, .. } => {
            items_expr(station, f);
            from.iter_mut().for_each(|e| items_expr(e, f));
        }
        Stmt::LogicAssign { target, value } => {
            f(target);
            items_log(value, f);
        }
        Stmt::FuncValueLogic { value, .. } => items_log(value, f),
        Stmt::Operacyjna { results, call } => {
            results
                .iter_mut()
                .filter(|r| r.kind == FormalKind::Var)
                .for_each(|r| f(&mut r.name));
            items_expr(call, f);
        }
        _ => {}
    }
}

/// Przepisuje użycia zmiennych prostych poprzedzające `CALKOWITE` ich nazwy na nazwy sprzed
/// deklaracji, osobno w każdej jednostce [G 193, 06 §2.3]. Nazwy formalne podprogramu, funkcje,
/// bloki i elementy bloków nie są wersjonowane: ich deklaracja po użyciu zostaje błędem
/// (sprawdza to analiza jednostki).
pub fn resolve(prog: &mut Program) {
    let n = prog.sentences.len();
    let mut start = 0;
    let mut formals: HashSet<String> = HashSet::new();
    for i in 0..=n {
        let boundary = i == n
            || matches!(
                prog.sentences[i].node,
                Stmt::Rozdzial(_) | Stmt::Podprogram { .. } | Stmt::Koniec(_)
            );
        if !boundary {
            continue;
        }
        resolve_unit(&mut prog.sentences[start..i], &formals);
        if i == n {
            break;
        }
        formals.clear();
        if let Stmt::Podprogram { results, args, .. } = &prog.sentences[i].node {
            formals.extend(results.iter().chain(args).map(|f| key4(&f.name)));
        }
        if matches!(prog.sentences[i].node, Stmt::Koniec(_)) {
            break;
        }
        start = i + 1;
    }
}

fn resolve_unit(sentences: &mut [Labeled<Stmt>], formals: &HashSet<String>) {
    // Pierwsza deklaracja każdej nazwy w tekście jednostki (indeks zdania).
    let mut first: HashMap<String, usize> = HashMap::new();
    for (i, s) in sentences.iter().enumerate() {
        if let Stmt::Calkowite(items) = &s.node {
            for it in items {
                if let DeclItem::Var(n) | DeclItem::Block(n) = it {
                    first.entry(key4(n)).or_insert(i);
                }
            }
        }
    }
    first.retain(|k, _| !formals.contains(k));
    if first.is_empty() {
        return;
    }
    for (i, s) in sentences.iter_mut().enumerate() {
        vars_mut(&mut s.node, &mut |n: &mut Name| {
            if first.get(&key4(n)).is_some_and(|&d| i < d) {
                if let Some(t) = before_declaration(&n.text) {
                    n.text = t;
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_program_versioned;

    fn var_names(p: &Program, i: usize) -> Vec<String> {
        let mut out = Vec::new();
        if let Stmt::Assign { target, value } = &p.sentences[i].node {
            if let LValue::Var(n) = target {
                out.push(n.text.clone());
            }
            for it in &value.items {
                if let Item::Var(n) = it {
                    out.push(n.text.clone());
                }
            }
        }
        out
    }

    #[test]
    fn rename_only_before_declaration() {
        // 06 §2.3 [G 65]: użycia przed `CALKOWITE : Z` to nazwa sprzed deklaracji
        let p = parse_program_versioned("Z = 5\nCALKOWITE : Z,M\nM = Z + 2", true).unwrap();
        assert_eq!(var_names(&p, 0), vec!["\u{1a}"]);
        assert_eq!(var_names(&p, 2), vec!["M", "Z"]);
    }

    #[test]
    fn units_are_independent() {
        // 06 §1.4 [G 193]: kolejność liczona osobno w podprogramie
        let src = "CALKOWITE : Z\nZ = 1\nSTOP 1\nPODPROGRAM : F(X)\nZ = 2\nCALKOWITE : Z\nF() = Z\nWROC\nKONIEC";
        let p = parse_program_versioned(src, true).unwrap();
        assert_eq!(var_names(&p, 1), vec!["Z"]);
        assert_eq!(var_names(&p, 4), vec!["\u{1a}"]);
    }

    #[test]
    fn name_roundtrip() {
        let b = before_declaration("ZETA").unwrap();
        assert!(is_before_declaration(&b));
        assert_eq!(display_text(&b), "ZETA");
        assert_ne!(b, before_declaration("YETA").unwrap());
    }
}
