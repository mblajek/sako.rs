//! Obliczanie wyrażeń: działania, RPN, `SUM`/`ILN`, funkcje standardowe, konwersje typów.

use super::*;

impl<'p> Interp<'p> {
    /// Wynik działania ułamkowego: błąd `ZN`/`ZP`/`ZZ` kończy program [03 §7.2].
    pub(super) fn flt(
        &self,
        r: crate::num::flt48::FltResult,
        line: u32,
    ) -> Result<Value, RunError> {
        r.map(Value::Flt).map_err(|e| flt_error(e, line))
    }

    /// Działanie dwuargumentowe z regułami typu wyniku [03 §6.1, G 58].
    pub(super) fn binary(
        &mut self,
        op: BinOp,
        a: Value,
        b: Value,
        line: u32,
    ) -> Result<Value, RunError> {
        let mode = self.mode;
        if let (Value::Int(x), Value::Int(y), false) = (a, b, op == BinOp::Div) {
            return Ok(Value::Int(match op {
                BinOp::Add => self.overflow.absorb(x.add(y)),
                BinOp::Sub => self.overflow.absorb(x.sub(y)),
                BinOp::Mul => self.overflow.absorb(x.mul(y)),
                BinOp::Pow => match x.pow(y) {
                    Ok(r) => self.overflow.absorb(r),
                    // Ujemny wykładnik: błąd UW, wynik = podstawa, liczy dalej [03 §6.1, G 389].
                    Err(PowError::NegativeExponent) => {
                        self.soft(HCode::Uw, line);
                        x
                    }
                },
                BinOp::Div => unreachable!(),
            }));
        }
        // Co najmniej jeden argument ułamkowy albo `/`: wynik ułamkowy [G 58].
        if op == BinOp::Pow {
            return match b {
                Value::Int(e) => match a.to_flt().pow_int(e, mode) {
                    Ok(r) => self.flt(r, line),
                    Err(PowError::NegativeExponent) => {
                        self.soft(HCode::Uw, line);
                        Ok(Value::Flt(a.to_flt()))
                    }
                },
                // x^y = EXP(y·LN x) [04 §4.6, G 51, 387–389, JL 81]; błędy `LN`/`EX` jak funkcje.
                Value::Flt(y) => {
                    let r = elem::pow(a.to_flt(), y);
                    self.elem_result(r, line)
                }
            };
        }
        let (x, y) = (a.to_flt(), b.to_flt());
        let r = match op {
            BinOp::Add => x.add(y, mode),
            BinOp::Sub => x.sub(y, mode),
            BinOp::Mul => x.mul(y, mode),
            BinOp::Div => x.div(y, mode),
            BinOp::Pow => unreachable!(),
        };
        self.flt(r, line)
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
        let mut st = std::mem::take(&mut self.eval_stack);
        st.clear();
        let r = self.run_ops(io, &table, &table.exprs[e.id as usize], &mut st, line);
        let v = st.pop();
        self.eval_stack = st;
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

    /// Konwersja przy przypisaniu do zmiennej danego typu [03 §6.3, G 61–62]:
    /// ułamkowa → całkowita przez zaokrąglenie do całości (nadmiar ustawia wskaźnik),
    /// całkowita → ułamkowa bez zmiany wartości.
    pub(super) fn convert(&mut self, int_target: bool, v: Value) -> Value {
        match (int_target, v) {
            (true, Value::Flt(f)) => Value::Int(self.overflow.absorb(f.to_int24_round())),
            (false, Value::Int(i)) => Value::Flt(Flt48::from_int24(i)),
            _ => v,
        }
    }

    /// Wynik funkcji elementarnej. Błędy `LN`, `EX`, `TG`, `AR`, `AC` są miękkie: sygnał i wartość
    /// zastępcza z Dodatku H (`ElemError::value`), program liczy dalej [04 §4.2, G 388–389,
    /// 10 §3.2]. `ZN`/`ZP` kończą program (przyczyna 77), chyba że `NIWELUJ NADMIARY: TAK`:
    /// wtedy nadmiar daje największą liczbę ze znakiem, niedomiar zero [03 §7.2, G 390].
    pub(super) fn elem_result(
        &mut self,
        r: elem::ElemResult,
        line: u32,
    ) -> Result<Value, RunError> {
        match r {
            Ok(v) => Ok(Value::Flt(v)),
            Err(e) => {
                if let Some(v) = e.value() {
                    self.soft(e.code(), line);
                    return Ok(Value::Flt(v));
                }
                match (self.mode, e) {
                    (OverflowMode::Saturate, ElemError::Underflow) => Ok(Value::Flt(Flt48::ZERO)),
                    (OverflowMode::Saturate, ElemError::Overflow { negative }) => {
                        Ok(Value::Flt(if negative { Flt48::MIN } else { Flt48::MAX }))
                    }
                    (_, ElemError::Underflow) => Err(flt_error(FltError::Underflow, line)),
                    (_, ElemError::Overflow { negative }) => {
                        Err(flt_error(FltError::Overflow { negative }, line))
                    }
                    _ => unreachable!("błędy z wartością obsłużono wyżej"),
                }
            }
        }
    }

    /// Funkcja standardowa na już obliczonych argumentach [04 §4.2, 03 §6.4].
    pub(super) fn eval_std(
        &mut self,
        f: StdFn,
        args: &[Value],
        line: u32,
    ) -> Result<Value, RunError> {
        use StdFn::*;
        let key = f.name();
        let want = match f {
            Abs | Ent => Some(1),
            Sin | Cos | Tg | Asn | Acs | Atg | Pwk | Pws | Ln | Exp => Some(1),
            Div | Mod | Sgn | Arc => Some(2),
            Max | Min => None,
            Chr | Btm => Some(1),
            Unsupported(_) => {
                return Err(unsupported(line, format!("funkcja {key}: nieobsługiwana")))
            }
        };
        let bad_count = match want {
            Some(n) => args.len() != n,
            None => args.is_empty(),
        };
        if bad_count {
            return Err(program_error(
                line,
                None,
                format!("funkcja {key}: zła liczba argumentów ({})", args.len()),
            ));
        }
        match f {
            // Stan taśmy stacji `n` [G 159, 307].
            Chr | Btm => {
                let Value::Int(n) = args[0] else {
                    return Err(program_error(
                        line,
                        None,
                        format!("funkcja {key} wymaga argumentu całkowitego"),
                    ));
                };
                self.tape_function(&key, n.to_i32(), line)
            }
            // Funkcje elementarne: argument całkowity sprowadzany do ułamkowego [04 §4.2, G 298–302].
            Sin | Cos | Tg | Asn | Acs | Atg | Pwk | Pws | Ln | Exp => {
                let x = args[0].to_flt();
                let r = match f {
                    Sin => elem::sin(x),
                    Cos => elem::cos(x),
                    Tg => elem::tg(x),
                    Asn => elem::asn(x),
                    Acs => elem::acs(x),
                    Atg => elem::atg(x),
                    Pwk => elem::pwk(x),
                    Pws => elem::pws(x),
                    Ln => elem::ln(x),
                    _ => elem::exp(x),
                };
                self.elem_result(r, line)
            }
            Arc => {
                let r = elem::arc(args[0].to_flt(), args[1].to_flt());
                self.elem_result(r, line)
            }
            Abs => Ok(match args[0] {
                Value::Int(i) => Value::Int(self.overflow.absorb(i.abs())),
                Value::Flt(f) => Value::Flt(f.abs()),
            }),
            // Część całkowita bez zaokrąglenia; możliwy nadmiar stałoprzecinkowy [G 304].
            Ent => Ok(match args[0] {
                Value::Flt(f) => Value::Int(self.overflow.absorb(f.ent())),
                v => v,
            }),
            // |X| · sgn Y, typ jak X [G 304].
            Sgn => {
                let y = args[1];
                let negative = y.is_negative();
                let zero = match y {
                    Value::Int(i) => i.is_zero(),
                    Value::Flt(f) => f.is_zero(),
                };
                let flip = negative || (zero && SGN_ZERO_GIVES_ZERO);
                Ok(match args[0] {
                    Value::Int(i) => {
                        let a = self.overflow.absorb(i.abs());
                        Value::Int(if zero && SGN_ZERO_GIVES_ZERO {
                            Int24::ZERO
                        } else if flip {
                            self.overflow.absorb(a.neg())
                        } else {
                            a
                        })
                    }
                    Value::Flt(f) => Value::Flt(if zero && SGN_ZERO_GIVES_ZERO {
                        Flt48::ZERO
                    } else if flip {
                        f.abs().neg()
                    } else {
                        f.abs()
                    }),
                })
            }
            Div | Mod => {
                let (Value::Int(a), Value::Int(b)) = (args[0], args[1]) else {
                    return Err(program_error(
                        line,
                        None,
                        format!("funkcja {key} wymaga argumentów całkowitych"),
                    ));
                };
                // Dzielenie przez zero: nadmiar i wartość 0 [G 303].
                Ok(Value::Int(self.overflow.absorb(if f == Div {
                    a.div_int(b)
                } else {
                    a.mod_int(b)
                })))
            }
            // MAX/MIN: całkowite tylko, gdy wszystkie argumenty całkowite [04 §4.2, G 302].
            _ => {
                let want_max = f == Max;
                let all_int = args.iter().all(|a| matches!(a, Value::Int(_)));
                let mut best = args[0];
                for &a in &args[1..] {
                    let better = if all_int {
                        let (Value::Int(x), Value::Int(y)) = (a, best) else {
                            unreachable!()
                        };
                        if want_max {
                            x > y
                        } else {
                            x < y
                        }
                    } else if want_max {
                        a.to_flt() > best.to_flt()
                    } else {
                        a.to_flt() < best.to_flt()
                    };
                    if better {
                        best = a;
                    }
                }
                Ok(if all_int {
                    best
                } else {
                    Value::Flt(best.to_flt())
                })
            }
        }
    }
}
