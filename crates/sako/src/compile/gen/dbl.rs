//! Funkcje dwuprecyzyjne `DOD`, `ODD`, `MND`, `DZD`, `ABD`, `IKD`, `IDK`, `CZD`, `DRD`
//! (docs/sako/03 §8, [G 314–322]): wywołanie usługi [`Service::Dbl`] z adresami bloków
//! (element zerowy, cztery słowa liczby) i argumentów. Postać wywołania i błędy kształtu listy
//! argumentów jak w `interp/dbl.rs`; liczy gospodarz (`compile/rt/dbl.rs`).

use super::calls::Act;
use super::*;
use crate::ast::{is_standard_function, ArgSpec, Formal, Name};
use crate::compile::rt::{
    dbl_op, DBL_ABD, DBL_CZD, DBL_DOD, DBL_DRD, DBL_DRD_SUBST, DBL_DZD, DBL_IDK, DBL_IKD,
};

impl Gen<'_> {
    /// Klucz funkcji dwuprecyzyjnej, gdy `name` oznacza funkcję języka (nie podprogram ani
    /// funkcję formalną) z tej rodziny.
    pub(super) fn dbl_key(&self, name: &Name) -> Option<String> {
        let k = name.fname();
        (self.view.unit_of(name).is_none()
            && !self.view.formal_funcs.contains(&name.key3())
            && is_standard_function(&name.text)
            && crate::interp::is_dbl_function(k))
        .then(|| k.to_string())
    }

    /// Wartość zastępcza po błędzie wykonania zgłoszonym w tym miejscu (kod za nim jest martwy).
    fn dbl_dummy(&mut self, key: &str) -> Option<Val> {
        match key {
            "IDK" | "CZD" => {
                let w = self.alloc_work();
                Some(Val {
                    loc: Loc::Work(w),
                    flt: key == "IDK",
                })
            }
            _ => None,
        }
    }

    /// `(…) = F (…)`, wywołanie w wyrażeniu albo `PODSTAW : DRD (…)` (`subst`) dla funkcji
    /// dwuprecyzyjnej `key`. Zwraca wartość funkcji (`IDK`: ułamkowa, `CZD`: kod powrotu) w miejscu
    /// roboczym; reszta funkcji nie ma wartości. `acts` to argumenty już obliczone.
    pub(super) fn dbl_emit(
        &mut self,
        key: &str,
        specs: &[ArgSpec],
        acts: &[Act],
        results: &[Formal],
        subst: bool,
    ) -> Result<Option<Val>, RunError> {
        let op = dbl_op(key).expect("funkcja dwuprecyzyjna");
        let blocks: Vec<&Name> = specs
            .iter()
            .filter_map(|s| match s {
                ArgSpec::Block(n) => Some(n),
                _ => None,
            })
            .collect();
        let res_block = results
            .first()
            .filter(|f| f.kind == FormalKind::Block)
            .map(|f| &f.name);
        let vals: Vec<Val> = acts
            .iter()
            .filter_map(|a| match a {
                Act::Val(v) => Some(*v),
                _ => None,
            })
            .collect();
        let shape = |what: &str| format!("{key}: {what} [G 314–322]");
        // Nazwy bloków w kolejności parametrów usługi albo opis błędu kształtu.
        let names: Result<Vec<&Name>, String> = match (op, blocks.len(), res_block) {
            (DBL_DOD..=DBL_DZD, 3, _) | (DBL_ABD, 2, _) | (DBL_IKD, 1, _) => Ok(blocks.clone()),
            (DBL_DOD..=DBL_DZD, 2, Some(a)) => Ok(vec![blocks[0], blocks[1], a]),
            (DBL_DOD..=DBL_DZD, _, _) => {
                Err(shape("oczekiwano (*A) = F (*B, *C) albo F (*B, *C, *A)"))
            }
            (DBL_ABD, 1, Some(a)) => Ok(vec![blocks[0], a]),
            (DBL_ABD, _, _) => Err(shape("oczekiwano (*A) = ABD (*B)")),
            (DBL_IKD, 0, Some(a)) | (DBL_CZD, 0, Some(a)) => Ok(vec![a]),
            (DBL_IKD, _, _) => Err(shape("oczekiwano (*A) = IKD (B)")),
            (DBL_IDK | DBL_CZD, 1.., _) => Ok(vec![blocks[0]]),
            (DBL_IDK, _, _) => Err(shape("oczekiwano IDK (*A)")),
            (DBL_CZD, _, _) => Err(shape("oczekiwano CZD (*A) albo (*A) = CZD")),
            (DBL_DRD, _, _) if subst => Ok(Vec::new()),
            (DBL_DRD, _, _) => match specs.first() {
                Some(ArgSpec::Block(a)) => Ok(vec![a]),
                _ => Err("DRD: brak bloku (*A) [G 316]".to_string()),
            },
            _ => unreachable!("dbl_op"),
        };
        let names = match names {
            Ok(n) => n,
            Err(msg) => {
                self.raise(None, &msg);
                return Ok(self.dbl_dummy(key));
            }
        };
        if op == DBL_IKD && vals.is_empty() {
            self.raise(None, &shape("brak argumentu B"));
            return Ok(self.dbl_dummy(key));
        }
        let mut ids = Vec::new();
        for n in names {
            match self.view.block_id(n) {
                Some(id) => ids.push(id),
                None => {
                    self.raise(
                        Some(98),
                        &format!("błąd translacji 98: brak deklaracji BLOK {n}"),
                    );
                    return Ok(self.dbl_dummy(key));
                }
            }
        }
        let mut mask = 0u32;
        let mut rest: Vec<Param> = Vec::new();
        let mut result = None;
        match op {
            DBL_DRD => {
                // Rodzaje i pozycje argumentów-wyrażeń (pozycje 0–7); blok `A` (bez `PODSTAW`).
                let mut ints = 0u32;
                let mut exprs: Vec<Param> = Vec::new();
                let mut next = vals.iter();
                for (pos, s) in specs.iter().enumerate() {
                    if !matches!(s, ArgSpec::Expr) {
                        continue;
                    }
                    let v = *next.next().expect("RPN: brak wartości argumentu");
                    if pos >= 8 {
                        self.raise(None, "DRD: za dużo argumentów [G 316]");
                        return Ok(None);
                    }
                    mask |= 1 << pos;
                    if !v.flt {
                        ints |= 1 << pos;
                    }
                    let o = self.addr(v);
                    exprs.push(Param::Addr(o));
                }
                rest.push(Param::Imm(ints));
                for &id in &ids {
                    rest.push(self.block_param(id));
                }
                rest.extend(exprs);
            }
            _ => {
                for &id in &ids {
                    rest.push(self.block_param(id));
                }
                match op {
                    DBL_IKD => {
                        let v = vals[0];
                        if !v.flt {
                            mask |= 1;
                        }
                        let o = self.addr(v);
                        rest.push(Param::Addr(o));
                    }
                    DBL_IDK | DBL_CZD => {
                        let w = self.alloc_work();
                        rest.push(Param::Addr(Operand::new(Sym::Work(w))));
                        result = Some(Val {
                            loc: Loc::Work(w),
                            flt: op == DBL_IDK,
                        });
                    }
                    _ => {}
                }
            }
        }
        let op = if subst { DBL_DRD_SUBST } else { op };
        let mut params = vec![Param::Imm(op | mask << 8 | (rest.len() as u32) << 16)];
        params.extend(rest);
        self.out.call(Service::Dbl, &params);
        Ok(result)
    }
}
