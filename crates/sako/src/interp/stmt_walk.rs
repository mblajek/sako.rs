//! Przechodzenie po zdaniach AST: nazwy użyte w zdaniu i wszystkie jego wyrażenia.

use super::*;

/// Nazwy zmiennych, bloków i funkcji definiowanych użyte w zdaniu (do kontroli kolejności deklaracji).
pub(super) fn stmt_names(s: &Stmt, out: &mut HashSet<String>) {
    pub(super) fn expr(e: &Expr, out: &mut HashSet<String>) {
        for it in &e.items {
            match it {
                Item::Var(n) | Item::Index { name: n, .. } | Item::UserCall { name: n, .. } => {
                    out.insert(key4s(n));
                }
                _ => {}
            }
        }
    }
    pub(super) fn lvalue(l: &LValue, out: &mut HashSet<String>) {
        match l {
            LValue::Var(n) => {
                out.insert(key4s(n));
            }
            LValue::Elem { name, indices } => {
                out.insert(key4s(name));
                indices.iter().for_each(|a| expr(a, out));
            }
        }
    }
    match s {
        Stmt::Assign { target, value } => {
            lvalue(target, out);
            expr(value, out);
        }
        Stmt::SkoczWedlug { index, .. } | Stmt::GdyKlucz { key: index, .. } => expr(index, out),
        Stmt::Powtorz {
            var,
            start,
            step,
            limit,
            ..
        } => {
            out.insert(key4s(var));
            [start, step, limit].into_iter().for_each(|e| expr(e, out));
        }
        Stmt::AssignMulti {
            name,
            indices,
            value,
        } => {
            out.insert(key4s(name));
            expr(value, out);
            for m in indices {
                match m {
                    MultiIndex::Expr(e) => expr(e, out),
                    MultiIndex::Control(n) => {
                        out.insert(key4s(n));
                    }
                }
            }
        }
        Stmt::Gdy { left, right, .. } => {
            expr(left, out);
            expr(right, out);
        }
        Stmt::Drukuj { params, items } => params.iter().chain(items).for_each(|e| expr(e, out)),
        Stmt::Linia(Some(e)) | Stmt::Spacja(Some(e)) => expr(e, out),
        Stmt::DrukujOktalnie(items) => items.iter().for_each(|e| expr(e, out)),
        Stmt::Podstaw { call } | Stmt::Operacyjna { call, .. } => expr(call, out),
        Stmt::FuncValue { value, .. } | Stmt::IdzDoRozdzialu(value) => expr(value, out),
        Stmt::CzytajWiersz(names) | Stmt::DrukujWiersz(names) => names.iter().for_each(|n| {
            out.insert(key4s(n));
        }),
        Stmt::LogicAssign { target, value } => {
            out.insert(key4s(target));
            for it in &value.items {
                match it {
                    LogItem::Var(n) | LogItem::ShiftVar { name: n, .. } => {
                        out.insert(key4s(n));
                    }
                    _ => {}
                }
            }
        }
        Stmt::Czytaj(items) | Stmt::CzytajOktalnie(items) => {
            for it in items {
                match it {
                    ReadItem::Var(l) => lvalue(l, out),
                    ReadItem::Block(n) => {
                        out.insert(key4s(n));
                    }
                }
            }
        }
        Stmt::PiszNaBeben { addr, items } | Stmt::CzytajZBebna { addr, items } => {
            expr(addr, out);
            for it in items {
                match it {
                    ReadItem::Var(l) => lvalue(l, out),
                    ReadItem::Block(n) => {
                        out.insert(key4s(n));
                    }
                }
            }
        }
        _ => {}
    }
}

pub(super) fn stmt_name(s: &Stmt) -> String {
    match s {
        Stmt::Unsupported { kind, .. } => format!("{kind:?}"),
        _ => "?".into(),
    }
}

/// Wszystkie wyrażenia zdania (do kontroli typów i literałów).
pub(super) fn stmt_exprs(s: &Stmt) -> Vec<&Expr> {
    pub(super) fn lvalue<'a>(l: &'a LValue, out: &mut Vec<&'a Expr>) {
        if let LValue::Elem { indices, .. } = l {
            out.extend(indices);
        }
    }
    let mut v: Vec<&Expr> = Vec::new();
    match s {
        Stmt::Assign { target, value } => {
            lvalue(target, &mut v);
            v.push(value);
        }
        Stmt::AssignMulti { indices, value, .. } => {
            for m in indices {
                if let MultiIndex::Expr(e) = m {
                    v.push(e);
                }
            }
            v.push(value);
        }
        Stmt::SkoczWedlug { index, .. } | Stmt::GdyKlucz { key: index, .. } => v.push(index),
        Stmt::Gdy { left, right, .. } => v.extend([left, right]),
        Stmt::Powtorz {
            start, step, limit, ..
        } => v.extend([start, step, limit]),
        Stmt::Drukuj { params, items } => v.extend(params.iter().chain(items)),
        Stmt::Linia(Some(e)) | Stmt::Spacja(Some(e)) => v.push(e),
        Stmt::Otworz {
            station,
            section,
            validity,
            ..
        } => v.extend(std::iter::once(station).chain(section).chain(validity)),
        Stmt::ZapiszTasma { station, first, .. } => {
            v.push(station);
            if let Some(l) = first {
                lvalue(l, &mut v);
            }
        }
        Stmt::Zamknij { station, .. } | Stmt::Zmien(station) => v.push(station),
        Stmt::Znajdz {
            station, section, ..
        } => v.extend(std::iter::once(station).chain(section)),
        Stmt::Posun { station, block } => v.extend([station, block]),
        Stmt::Pobierz { station, from, .. } => v.extend(std::iter::once(station).chain(from)),
        Stmt::DrukujOktalnie(items) => v.extend(items),
        Stmt::Podstaw { call } | Stmt::Operacyjna { call, .. } => v.push(call),
        Stmt::FuncValue { value, .. } | Stmt::IdzDoRozdzialu(value) => v.push(value),
        Stmt::Czytaj(items) | Stmt::CzytajOktalnie(items) => {
            for it in items {
                if let ReadItem::Var(l) = it {
                    lvalue(l, &mut v);
                }
            }
        }
        Stmt::PiszNaBeben { addr, items } | Stmt::CzytajZBebna { addr, items } => {
            v.push(addr);
            for it in items {
                if let ReadItem::Var(l) = it {
                    lvalue(l, &mut v);
                }
            }
        }
        Stmt::Blok { dims, .. }
        | Stmt::Tablica { dims, .. }
        | Stmt::TablicaOktalna { dims, .. }
        | Stmt::Struktura { dims, .. } => v.extend(dims),
        _ => {}
    }
    v
}
