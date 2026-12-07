//! Obliczanie wyrażeń: działania, RPN, `SUM`/`ILN`, funkcje standardowe, konwersje typów.

use super::*;

impl<'p> Interp<'p> {
    /// Działanie dwuargumentowe z regułami typu wyniku [03 §6.1, G 58] (`arith::binary`).
    pub(super) fn binary(
        &mut self,
        op: BinOp,
        a: Value,
        b: Value,
        line: u32,
    ) -> Result<Value, RunError> {
        let mut env = arith::Env {
            mode: self.mode,
            overflow: &mut self.overflow,
            soft: &mut self.soft_errors,
        };
        arith::binary(&mut env, op, a, b, line)
    }

    /// Wartość wyrażenia: pętla po skompilowanych operacjach ze stosem wartości (bez rekurencji
    /// wyrażeń). Wyrażenie musi mieć numer ([`Expr::id`]) i być skompilowane w `Interp::new`.
    pub(super) fn eval(&mut self, io: &mut Io<'_>, e: &Expr, line: u32) -> Result<Value, RunError> {
        // Szybka ścieżka: wyrażenie z jednego operandu (stała, zmienna) nie potrzebuje stosu.
        match self.code.exprs[e.id as usize].as_slice() {
            [Op::Const(v)] => return Ok(*v),
            [Op::Var { slot, int }] => {
                return Ok(match self.ctx.vars[*slot as usize] {
                    Some(v) => v,
                    None if *int => Value::Int(Int24::ZERO),
                    None => Value::Flt(Flt48::ZERO),
                });
            }
            [Op::Var { slot: a, int: ai }, Op::Var { slot: b, int: bi }, Op::Bin(op)] => {
                let rd = |s: &Self, slot: _, int: bool| match s.ctx.vars[slot as usize] {
                    Some(v) => v,
                    None if int => Value::Int(Int24::ZERO),
                    None => Value::Flt(Flt48::ZERO),
                };
                let (x, y) = (rd(self, *a, *ai), rd(self, *b, *bi));
                return self.binary(*op, x, y, line);
            }
            _ => {}
        }
        let table = Rc::clone(&self.code);
        // Stos wielokrotnego użytku: bez alokacji przy każdym wyrażeniu (zagnieżdżone wywołanie
        // zastaje pusty `Vec` i alokuje własny).
        let mut st = self.take_stack();
        let r = self.run_ops(io, &table, &table.exprs[e.id as usize], &mut st, line);
        let v = st.pop();
        self.give_stack(st);
        r?;
        Ok(v.expect("RPN: puste wyrażenie"))
    }

    /// Oblicza wszystko poza ostatnim elementem wyrażenia-wywołania (`PODSTAW`, formuła
    /// operacyjna): wartości argumentów zostają na stosie `st`.
    pub(super) fn eval_call_args(
        &mut self,
        io: &mut Io<'_>,
        call: &Expr,
        st: &mut Vec<Value>,
        line: u32,
    ) -> Result<(), RunError> {
        let table = Rc::clone(&self.code);
        self.run_ops(io, &table, &table.exprs[call.id as usize], st, line)
    }

    /// Wykonuje operacje na podanym stosie. Wywołanie funkcji definiowanej uruchamia jej
    /// podprogram w miejscu, a po powrocie wyrażenie liczy się dalej [G 202].
    pub(super) fn run_ops(
        &mut self,
        io: &mut Io<'_>,
        table: &CodeTable,
        code: &[Op],
        st: &mut Vec<Value>,
        line: u32,
    ) -> Result<(), RunError> {
        for op in code {
            match op {
                Op::Const(v) => st.push(*v),
                Op::ConstOvf(v) => {
                    self.overflow.set();
                    st.push(*v);
                }
                Op::Var { slot, int } => {
                    // Zmienna bez wartości: oryginał daje wartość przypadkową [G 58]; przyjmujemy 0.
                    st.push(match self.ctx.vars[*slot as usize] {
                        Some(v) => v,
                        None if *int => Value::Int(Int24::ZERO),
                        None => Value::Flt(Flt48::ZERO),
                    });
                }
                Op::Block0(id) => {
                    let b = &self.ctx.blocks[*id as usize];
                    let v = self.load(b.base as i64, b.int, line)?;
                    st.push(v);
                }
                Op::Elem { id, argc, name } => {
                    let at = st.len() - *argc as usize;
                    let v =
                        self.read_elem_vals(*id, &st[at..], &table.names[*name as usize], line)?;
                    st.truncate(at);
                    st.push(v);
                }
                Op::ElmBlock(id) => {
                    st.pop();
                    let n = self.dims_of_id(*id).iter().product::<usize>() as i64;
                    st.push(Value::Int(self.overflow_free(n)));
                }
                Op::AdrBlock(id) => {
                    st.pop();
                    let a = self.ctx.blocks[*id as usize].base as i64;
                    st.push(Value::Int(self.overflow_free(a)));
                }
                Op::ElmOne => {
                    st.pop();
                    st.push(Value::Int(self.overflow_free(1)));
                }
                Op::Neg => {
                    let v = st.pop().expect("RPN: brak operandu");
                    st.push(match v {
                        Value::Int(i) => Value::Int(self.overflow.absorb(i.neg())),
                        Value::Flt(f) => Value::Flt(f.neg()),
                    });
                }
                Op::Bin(op) => {
                    let b = st.pop().expect("RPN: brak operandu");
                    let a = st.pop().expect("RPN: brak operandu");
                    let v = self.binary(*op, a, b, line)?;
                    st.push(v);
                }
                // `MOD`/`DIV` na dwóch całkowitych: bez kontroli arności i `Env` [G 303].
                Op::Std {
                    f: f @ (StdFn::Mod | StdFn::Div),
                    argc: 2,
                } if matches!(st[st.len() - 2..], [Value::Int(_), Value::Int(_)]) => {
                    let (Some(Value::Int(b)), Some(Value::Int(a))) = (st.pop(), st.pop()) else {
                        unreachable!()
                    };
                    let r = if *f == StdFn::Div {
                        a.div_int(b)
                    } else {
                        a.mod_int(b)
                    };
                    st.push(Value::Int(self.overflow.absorb(r)));
                }
                Op::Std { f, argc } => {
                    let at = st.len() - *argc as usize;
                    let v = self.eval_std(*f, &st[at..], line)?;
                    st.truncate(at);
                    st.push(v);
                }
                Op::Sum(sp) => {
                    let v = self.eval_sum(io, table, sp, st, line)?;
                    st.push(v);
                }
                Op::Call(c) => {
                    if let CallTarget::Fixed(units::FuncRef::Unit(_)) = c.target {
                        let plan = c
                            .plan
                            .get_or_init(|| self.build_plan(&c.name, &c.specs, None));
                        if let Some(plan) = plan {
                            self.call_plan(io, plan, &c.name, st, line)?;
                            continue;
                        }
                    }
                    let n = c
                        .specs
                        .iter()
                        .filter(|a| matches!(a, ArgSpec::Expr))
                        .count();
                    let at = st.len() - n;
                    let vals = st.split_off(at);
                    let target = match &c.target {
                        CallTarget::Fixed(f) => f.clone(),
                        CallTarget::Dynamic => self.resolve_func(&c.name, line)?,
                    };
                    let v = self.call_target(io, target, &c.name, &c.specs, vals, line)?;
                    st.push(v);
                }
            }
        }
        Ok(())
    }

    /// `SUM(I,N,W)` ≡ `SUM = 0; *) SUM = SUM + W(I); POWTORZ : I = N(-1)0`; `ILN` analogicznie
    /// od 1; po wykonaniu `I = 0` [04 §4, G 305–306]. Typ wyniku jak typ `W`.
    fn eval_sum(
        &mut self,
        io: &mut Io<'_>,
        table: &CodeTable,
        sp: &SumOp,
        st: &mut Vec<Value>,
        line: u32,
    ) -> Result<Value, RunError> {
        let fname = if sp.product { "ILN" } else { "SUM" };
        if !sp.int {
            return Err(program_error(
                line,
                None,
                format!(
                    "{fname}: zmienna kontrolująca {} musi być całkowita",
                    sp.name
                ),
            ));
        }
        self.run_ops(io, table, &sp.n_code, st, line)?;
        let n = match st.pop().expect("RPN: puste wyrażenie") {
            Value::Int(i) => i.to_i32(),
            Value::Flt(_) => {
                return Err(program_error(
                    line,
                    None,
                    format!("{fname}: N musi być całkowite"),
                ))
            }
        };
        // POWTORZ : I = N(-1)0 wykonuje się co najmniej raz i dla N < 0 nie kończy się [05 §6.3].
        if n < 0 {
            return Err(program_error(
                line,
                None,
                format!("{fname}: ujemne N ({n}) daje pętlę bez końca"),
            ));
        }
        let op = if sp.product { BinOp::Mul } else { BinOp::Add };
        let mut acc: Option<Value> = None;
        for i in (0..=n).rev() {
            // Każda iteracja to krok: `K:` i `S:` zatrzymują też zagnieżdżone `SUM`/`ILN`.
            self.count_step(line)?;
            let iv = Value::Int(Int24::from_i64(i64::from(i)).0);
            match sp.var {
                VarRef::Slot(s) => self.ctx.vars[s as usize] = Some(iv),
                VarRef::Block(b) => self.write_elem_vals(b, &[], None, iv, line)?,
            }
            self.run_ops(io, table, &sp.w_code, st, line)?;
            let w = st.pop().expect("RPN: puste wyrażenie");
            // 0 + w1 = w1, 1 · w1 = w1: pierwszy składnik zastępuje element neutralny.
            acc = Some(match acc {
                None => w,
                Some(a) => self.binary(op, a, w, line)?,
            });
        }
        Ok(acc.expect("co najmniej jedno wykonanie"))
    }

    /// Wartość wyrażenia wymaganego jako całkowite (parametr wydruku, indeks…).
    pub(super) fn eval_int(
        &mut self,
        io: &mut Io<'_>,
        e: &Expr,
        line: u32,
        what: &str,
    ) -> Result<Int24, RunError> {
        match self.eval(io, e, line)? {
            Value::Int(i) => Ok(i),
            Value::Flt(_) => Err(program_error(
                line,
                None,
                format!("{what} musi być całkowite, a jest ułamkowe"),
            )),
        }
    }

    /// Konwersja przy przypisaniu do zmiennej danego typu [03 §6.3, G 61–62] (`arith::convert`).
    pub(super) fn convert(&mut self, int_target: bool, v: Value) -> Value {
        let mut env = arith::Env {
            mode: self.mode,
            overflow: &mut self.overflow,
            soft: &mut self.soft_errors,
        };
        arith::convert(&mut env, int_target, v)
    }

    /// Wynik funkcji elementarnej (`arith::elem_result`).
    pub(super) fn elem_result(
        &mut self,
        r: elem::ElemResult,
        line: u32,
    ) -> Result<Value, RunError> {
        let mut env = arith::Env {
            mode: self.mode,
            overflow: &mut self.overflow,
            soft: &mut self.soft_errors,
        };
        arith::elem_result(&mut env, r, line)
    }

    /// Funkcja standardowa na już obliczonych argumentach [04 §4.2, 03 §6.4]; `CHR` i `BTM`
    /// czytają stan taśm, resztę liczy `arith::std_eval`.
    pub(super) fn eval_std(
        &mut self,
        f: StdFn,
        args: &[Value],
        line: u32,
    ) -> Result<Value, RunError> {
        match f {
            // Stan taśmy stacji `n` [G 159, 307].
            StdFn::Chr | StdFn::Btm => {
                arith::std_check_args(f, args.len(), line)?;
                let Value::Int(n) = args[0] else {
                    return Err(program_error(
                        line,
                        None,
                        format!("funkcja {} wymaga argumentu całkowitego", f.name()),
                    ));
                };
                self.tape_function(&f.name(), n.to_i32(), line)
            }
            _ => {
                let mut env = arith::Env {
                    mode: self.mode,
                    overflow: &mut self.overflow,
                    soft: &mut self.soft_errors,
                };
                arith::std_eval(&mut env, f, args, line)
            }
        }
    }
}
