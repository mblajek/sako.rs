//! Szybkie ścieżki wywołań podprogramów i zdań logicznych (docs/interpreter.md §2.5).
//!
//! Wywołanie ze statycznym celem (`Item::UserCall`/formuła operacyjna na podprogram rozdziału,
//! argumenty-wyrażenia, wyniki proste) dostaje przy pierwszym wykonaniu [`CallPlan`]: sloty
//! formalnych wywoływanego i wyników wywołującego, typy i lista wyników do skasowania są
//! policzone raz, więc wykonanie nie szuka nazw w mapach ani nie klonuje list formalnych.
//! Każdy przypadek, który mógłby dać błąd rodzaju lub liczby argumentów, nie dostaje planu i
//! idzie wolną ścieżką ([`Interp::exec_formula`], [`Interp::call_target`]) z tymi samymi
//! komunikatami; błędy typu wartości i rekurencji zgłasza ta sama funkcja co poprzednio.

use super::code::{LOp, LTgt, LogCode, LOG_STACK};
use super::memory::{log_and_or, log_not, log_shift};
use super::*;

/// Podstawienie argumentu-wyrażenia do formalnej wywoływanego.
pub(super) struct Bind {
    /// Slot formalnej w kontekście wywoływanego.
    slot: u32,
    int: bool,
    /// Pozycja na liście argumentów (do komunikatu o typie).
    pos: u32,
}

enum ResDst {
    Slot(u32),
    Block,
}

/// Skopiowanie wyniku prostego po powrocie z formuły operacyjnej.
struct Res {
    /// Slot wyniku formalnego w kontekście wywoływanego.
    slot: u32,
    /// Indeks na liście wyników (formalnych i aktualnych).
    idx: usize,
    dst: ResDst,
    int: bool,
}

/// Plan wywołania podprogramu `u` z danego miejsca.
pub(super) struct CallPlan {
    u: usize,
    binds: Vec<Bind>,
    /// Sloty wyników prostych wywoływanego, kasowane przed wykonaniem [G 194].
    clear: Vec<u32>,
    results: Vec<Res>,
    /// Czy funkcja jest całkowita (`func_is_int` wywołującego).
    ret_int: bool,
}

impl<'p> Interp<'p> {
    /// Stos wartości z puli (zagnieżdżone obliczenia biorą kolejne, bez alokacji).
    pub(super) fn take_stack(&mut self) -> Vec<Value> {
        self.eval_stacks.pop().unwrap_or_default()
    }

    pub(super) fn give_stack(&mut self, mut st: Vec<Value>) {
        st.clear();
        self.eval_stacks.push(st);
    }

    /// Plan wywołania podprogramu `name` z argumentami `specs`; `results` to lista wyników
    /// formuły operacyjnej (`None` dla funkcji). `None`, gdy wywołanie wymaga wolnej ścieżki.
    pub(super) fn build_plan(
        &self,
        name: &Name,
        specs: &[ArgSpec],
        results: Option<&[Formal]>,
    ) -> Option<CallPlan> {
        let k3 = name.key3();
        if self.ctx.formal_funcs.contains(&k3) || self.ctx.funcs.contains_key(&k3) {
            return None;
        }
        let &u = self.chapters[self.cur_ch].by_name.get(&k3)?;
        let unit = &self.chapters[self.cur_ch].units[u];
        let syms = &unit.proto.syms;
        let mut binds = Vec::new();
        for (pos, s) in specs.iter().enumerate() {
            match s {
                ArgSpec::Empty => {}
                ArgSpec::Expr => {
                    let f = unit.args.get(pos)?;
                    if f.kind != FormalKind::Var {
                        return None;
                    }
                    let key = key4(&f.name);
                    binds.push(Bind {
                        slot: syms.var(key)?,
                        int: unit.proto.declared.contains(&key),
                        pos: pos as u32,
                    });
                }
                _ => return None,
            }
        }
        let mut clear = Vec::new();
        for f in unit.results.iter().filter(|f| f.kind == FormalKind::Var) {
            clear.push(syms.var(key4(&f.name))?);
        }
        let mut res = Vec::new();
        if let Some(rs) = results.filter(|r| !r.is_empty()) {
            if rs.len() != unit.results.len() {
                return None;
            }
            for (idx, (r, f)) in rs.iter().zip(&unit.results).enumerate() {
                if r.kind != f.kind || r.kind != FormalKind::Var {
                    return None;
                }
                let rk = key4(&r.name);
                let (int, dst) = match self.ctx.block(rk) {
                    Some(b) => (b.int, ResDst::Block),
                    None => (
                        self.is_int_name(&r.name),
                        ResDst::Slot(self.ctx.syms.var(rk)?),
                    ),
                };
                res.push(Res {
                    slot: syms.var(key4(&f.name))?,
                    idx,
                    dst,
                    int,
                });
            }
        }
        Some(CallPlan {
            u,
            binds,
            clear,
            results: res,
            ret_int: self.func_is_int(name),
        })
    }

    /// Plan formuły operacyjnej `(w…) = n (a…)` z postaci wyrażenia-wywołania.
    pub(super) fn formula_plan(&self, results: &[Formal], call: &Expr) -> Option<CallPlan> {
        let (name, specs) = match call.items.last()? {
            Item::UserCall { name, args } => (name, args.clone()),
            Item::Index { name, argc } | Item::Call { func: name, argc } => {
                (name, vec![ArgSpec::Expr; *argc])
            }
            Item::Var(name) => (name, Vec::new()),
            _ => return None,
        };
        self.build_plan(name, &specs, Some(results))
    }

    /// Podstawia wartości argumentów (`vals`: po jednej na wyrażenie) do formalnych wywoływanego.
    pub(super) fn bind_plan(
        &mut self,
        plan: &CallPlan,
        vals: &[Value],
        line: u32,
    ) -> Result<(), RunError> {
        let u = plan.u;
        if u == self.cur_unit || self.active[u] {
            return Err(self.recursion_error(u, line));
        }
        for (b, &v) in plan.binds.iter().zip(vals) {
            let unit = &self.chapters[self.cur_ch].units[u];
            self.check_type(v, b.int, &unit.args[b.pos as usize].name, line)?;
            self.ctxs[u].vars[b.slot as usize] = Some(v);
        }
        Ok(())
    }

    /// Wykonanie podprogramu po `bind_plan`; zwraca wartość funkcji.
    pub(super) fn invoke_plan(
        &mut self,
        io: &mut Io<'_>,
        plan: &CallPlan,
    ) -> Result<Option<Value>, RunError> {
        for &s in &plan.clear {
            self.ctxs[plan.u].vars[s as usize] = None;
        }
        self.run_unit(io, plan.u)
    }

    /// Funkcja definiowana z planem: argumenty ze stosu `st` (zdejmowane), wartość na stos.
    pub(super) fn call_plan(
        &mut self,
        io: &mut Io<'_>,
        plan: &CallPlan,
        name: &Name,
        st: &mut Vec<Value>,
        line: u32,
    ) -> Result<(), RunError> {
        let at = st.len() - plan.binds.len();
        self.bind_plan(plan, &st[at..], line)?;
        st.truncate(at);
        let v = self.invoke_plan(io, plan)?;
        let v = self.func_result(v, plan.ret_int, name, line)?;
        st.push(v);
        Ok(())
    }

    /// Formuła operacyjna z planem.
    pub(super) fn exec_formula_plan(
        &mut self,
        io: &mut Io<'_>,
        plan: &CallPlan,
        results: &[Formal],
        call: &Expr,
        table: &CodeTable,
        line: u32,
    ) -> Result<(), RunError> {
        let mut st = self.take_stack();
        let r = self
            .run_ops(io, table, &table.exprs[call.id as usize], &mut st, line)
            .and_then(|()| self.bind_plan(plan, &st, line));
        self.give_stack(st);
        r?;
        self.invoke_plan(io, plan)?;
        let u = plan.u;
        for r in &plan.results {
            let Some(v) = self.ctxs[u].vars[r.slot as usize] else {
                if UNSET_VALUE_IS_ERROR {
                    let unit = &self.chapters[self.cur_ch].units[u];
                    return Err(program_error(
                        line,
                        None,
                        format!(
                            "wynik {} nie otrzymał wartości w podprogramie (G 194)",
                            unit.results[r.idx].name
                        ),
                    ));
                }
                continue;
            };
            let name = &results[r.idx].name;
            self.check_type(v, r.int, name, line)?;
            match r.dst {
                ResDst::Slot(s) => self.ctx.vars[s as usize] = Some(v),
                ResDst::Block => self.write_elem(name, &[], v, line)?,
            }
        }
        Ok(())
    }

    /// Wartość wyrażenia logicznego ze skompilowanych operacji [G 140–151] (jak `logic_eval`).
    pub(super) fn eval_logic_code(
        &self,
        code: &LogCode,
        table: &CodeTable,
        line: u32,
    ) -> Result<octal::OctWord, RunError> {
        use octal::OctWord;
        let to_word = |v: Value| match v {
            Value::Int(i) => OctWord::Short(i.to_word()),
            Value::Flt(f) => {
                let (a, b) = f.to_words();
                OctWord::Long(a, b)
            }
        };
        let var = |slot: u32, int: bool| match self.ctx.vars[slot as usize] {
            Some(v) => v,
            None if int => Value::Int(Int24::ZERO),
            None => Value::Flt(Flt48::ZERO),
        };
        let mut st = [OctWord::Short(0); LOG_STACK];
        let mut sp = 0usize;
        for op in &code.ops {
            match op {
                LOp::Const(w) => {
                    st[sp] = *w;
                    sp += 1;
                }
                LOp::Var { slot, int } => {
                    st[sp] = to_word(var(*slot, *int));
                    sp += 1;
                }
                LOp::Block { id, name } => {
                    let v = self.read_elem_vals(*id, &[], &table.names[*name as usize], line)?;
                    st[sp] = to_word(v);
                    sp += 1;
                }
                LOp::ShiftConst(n) => st[sp - 1] = log_shift(st[sp - 1], *n),
                LOp::ShiftVar { slot, int, neg } => {
                    let Value::Int(i) = var(*slot, *int) else {
                        return Err(translator_error(line, 38, "ułamkowa liczba przesunięć"));
                    };
                    let n = i64::from(i.to_i32());
                    st[sp - 1] = log_shift(st[sp - 1], if *neg { -n } else { n });
                }
                LOp::ShiftBlock { id, name, neg } => {
                    let v = self.read_elem_vals(*id, &[], &table.names[*name as usize], line)?;
                    let Value::Int(i) = v else {
                        return Err(translator_error(line, 38, "ułamkowa liczba przesunięć"));
                    };
                    let n = i64::from(i.to_i32());
                    st[sp - 1] = log_shift(st[sp - 1], if *neg { -n } else { n });
                }
                LOp::Not => st[sp - 1] = log_not(st[sp - 1]),
                LOp::And | LOp::Or => {
                    sp -= 1;
                    st[sp - 1] = log_and_or(matches!(op, LOp::And), st[sp - 1], st[sp]);
                }
            }
        }
        debug_assert!(sp >= 1 && code.depth <= LOG_STACK);
        Ok(st[sp - 1])
    }

    /// `a [ …`: zapis słowa logicznego do celu skompilowanego [G 150–151, 03 §4.2].
    pub(super) fn assign_logic_code(
        &mut self,
        tgt: &LTgt,
        table: &CodeTable,
        w: octal::OctWord,
        line: u32,
    ) -> Result<(), RunError> {
        let (hi, lo) = match w {
            octal::OctWord::Short(a) => (a, 0),
            octal::OctWord::Long(a, b) => (a, b),
        };
        let word = |int: bool| {
            if int {
                Value::Int(Int24::from_word(hi))
            } else {
                Value::Flt(Flt48::from_words(hi, lo))
            }
        };
        match tgt {
            LTgt::Slot { slot, int } => {
                self.ctx.vars[*slot as usize] = Some(word(*int));
                Ok(())
            }
            LTgt::Block { id, name } => {
                let v = word(self.ctx.blocks[*id as usize].int);
                let a = self.addr_vals(*id, &[], Some(&table.names[*name as usize]), line)?;
                self.store(a, v, line)
            }
        }
    }
}
