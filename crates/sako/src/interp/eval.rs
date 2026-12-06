//! Obliczanie wyrażeń: działania, RPN, `SUM`/`ILN`, funkcje standardowe, konwersje typów.

use super::*;

/// Rozkład `SUM`/`ILN` w RPN: `N` w `[n, w)`, `W` w `[w, call)`, `call` = indeks wywołania.
#[derive(Clone, Copy)]
pub(super) struct SumPlan {
    n: usize,
    w: usize,
    call: usize,
    product: bool,
}

/// Jak sterowanie wchodzi na zdanie: decyduje, które inicjalizacje zasięgów `POWTORZ` się wykonują.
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

    /// Wartość wyrażenia: pętla po RPN ze stosem wartości (bez rekurencji wyrażeń).
    pub(super) fn eval(&mut self, io: &mut Io<'_>, e: &Expr, line: u32) -> Result<Value, RunError> {
        // Stos wielokrotnego użytku: bez alokacji przy każdym wyrażeniu (zagnieżdżone wywołanie
        // zastaje pusty `Vec` i alokuje własny).
        let mut st = std::mem::take(&mut self.eval_stack);
        st.clear();
        let r = self.eval_items(io, &e.items, &mut st, line);
        let v = st.pop();
        self.eval_stack = st;
        r?;
        Ok(v.expect("RPN: puste wyrażenie"))
    }

    /// Wykonuje elementy RPN na podanym stosie. Wywołanie funkcji definiowanej uruchamia jej
    /// podprogram w miejscu, a po powrocie wyrażenie liczy się dalej [G 202].
    pub(super) fn eval_items(
        &mut self,
        io: &mut Io<'_>,
        items: &[Item],
        st: &mut Vec<Value>,
        line: u32,
    ) -> Result<(), RunError> {
        let sums = self.find_sums(items);
        let no_sums = sums.is_empty();
        let mut skip_to = 0;
        for (pi, it) in items.iter().enumerate() {
            if pi < skip_to {
                continue;
            }
            if let Some(&sp) = if no_sums { None } else { sums.get(&pi) } {
                let v = self.eval_sum(io, items, sp, line)?;
                st.push(v);
                skip_to = sp.call + 1;
                continue;
            }
            match it {
                Item::Num(n) => {
                    if n.kind == NumKind::Int {
                        // Wartość policzona przy parsowaniu (za długi zapis: i64::MAX, nadmiar).
                        st.push(Value::Int(self.overflow.absorb(Int24::from_i64(n.int))));
                    } else {
                        // Literały sprawdziła analiza statyczna.
                        st.push(Value::Flt(self.literals[&n.text]));
                    }
                }
                // Nazwa bloku bez indeksów to element zerowy [G 38, 06 §3.7].
                Item::Var(n) if self.ctx.blocks.contains_key(&key4(n)) => {
                    let v = self.read_elem(n, &[], line)?;
                    st.push(v);
                }
                Item::Var(n) => {
                    // Zmienna bez wartości: oryginał daje wartość przypadkową [G 58]; przyjmujemy 0.
                    let zero = if self.is_int_name(n) {
                        Value::Int(Int24::ZERO)
                    } else {
                        Value::Flt(Flt48::ZERO)
                    };
                    st.push(self.ctx.vars.get(&key4(n)).copied().unwrap_or(zero));
                }
                Item::Index { name, argc } | Item::Call { func: name, argc }
                    if self.ctx.blocks.contains_key(&key4(name)) =>
                {
                    let at = st.len() - argc;
                    let idx = self.int_indices(&st[at..], line)?;
                    st.truncate(at);
                    let v = self.read_elem(name, &idx, line)?;
                    st.push(v);
                }
                Item::Index { name, argc } => {
                    let at = st.len() - argc;
                    let vals = st.split_off(at);
                    let specs = vec![ArgSpec::Expr; *argc];
                    let v = self.call_function(io, name, &specs, vals, line)?;
                    st.push(v);
                }
                Item::UserCall { name, args } => {
                    let n = args.iter().filter(|a| matches!(a, ArgSpec::Expr)).count();
                    let at = st.len() - n;
                    let vals = st.split_off(at);
                    let v = self.call_function(io, name, args, vals, line)?;
                    st.push(v);
                }
                Item::Neg { .. } => {
                    let v = st.pop().expect("RPN: brak operandu");
                    st.push(match v {
                        Value::Int(i) => Value::Int(self.overflow.absorb(i.neg())),
                        Value::Flt(f) => Value::Flt(f.neg()),
                    });
                }
                Item::Pos { .. } => {}
                Item::Call { func, argc } => {
                    // `ELM(A)`, `ADR(A)`: argumentem jest nazwa bloku, nie wartość [G 308–309].
                    let k3 = func.fname();
                    if *argc == 1 && pi > 0 && (k3 == "ELM" || k3 == "ADR") {
                        if let Item::Var(n) = &items[pi - 1] {
                            if let Some(v) = self.elm_adr(k3, n) {
                                st.pop();
                                st.push(v);
                                continue;
                            }
                        }
                    }
                    let at = st.len() - argc;
                    let v = self.eval_call(func, &st[at..], line)?;
                    st.truncate(at);
                    st.push(v);
                }
                Item::Bin { op, .. } => {
                    let b = st.pop().expect("RPN: brak operandu");
                    let a = st.pop().expect("RPN: brak operandu");
                    let v = self.binary(*op, a, b, line)?;
                    st.push(v);
                }
            }
        }
        Ok(())
    }

    /// Początek (indeks) wyrażenia kończącego się tuż przed `end` w RPN: cofanie ze zliczaniem
    /// operandów (każdy element zdejmuje `pops` i kładzie jeden).
    pub(super) fn expr_start(items: &[Item], end: usize) -> usize {
        let mut need = 1usize;
        let mut i = end;
        while need > 0 && i > 0 {
            i -= 1;
            let pops = match &items[i] {
                Item::Num(_) | Item::Var(_) => 0,
                Item::Index { argc, .. } | Item::Call { argc, .. } => *argc,
                Item::UserCall { args, .. } => {
                    args.iter().filter(|a| matches!(a, ArgSpec::Expr)).count()
                }
                Item::Neg { .. } | Item::Pos { .. } => 1,
                Item::Bin { .. } => 2,
            };
            need = need + pops - 1;
        }
        i
    }

    /// Miejsca `SUM(I,N,W)` / `ILN(I,N,W)` w RPN: klucz to indeks zmiennej `I`. Argumenty tych
    /// funkcji nie są obliczane z góry, bo `W` liczy się przy każdej wartości `I` [G 305–306].
    pub(super) fn find_sums(&self, items: &[Item]) -> HashMap<usize, SumPlan> {
        let mut m = HashMap::default();
        for (ci, it) in items.iter().enumerate() {
            let Item::Call { func, argc: 3 } = it else {
                continue;
            };
            let k3 = func.fname();
            if (k3 != "SUM" && k3 != "ILN") || self.ctx.blocks.contains_key(&key4(func)) {
                continue;
            }
            let w = Self::expr_start(items, ci);
            let n = Self::expr_start(items, w);
            if n == 0 || !matches!(items[n - 1], Item::Var(_)) {
                continue;
            }
            m.insert(
                n - 1,
                SumPlan {
                    n,
                    w,
                    call: ci,
                    product: k3 == "ILN",
                },
            );
        }
        m
    }

    /// `SUM(I,N,W)` ≡ `SUM = 0; *) SUM = SUM + W(I); POWTORZ : I = N(-1)0`; `ILN` analogicznie
    /// od 1; po wykonaniu `I = 0` [04 §4, G 305–306]. Typ wyniku jak typ `W`.
    pub(super) fn eval_sum(
        &mut self,
        io: &mut Io<'_>,
        items: &[Item],
        sp: SumPlan,
        line: u32,
    ) -> Result<Value, RunError> {
        let Item::Var(var) = &items[sp.n - 1] else {
            unreachable!("find_sums sprawdza zmienną kontrolującą")
        };
        let fname = if sp.product { "ILN" } else { "SUM" };
        if !self.is_int_name(var) {
            return Err(program_error(
                line,
                None,
                format!("{fname}: zmienna kontrolująca {var} musi być całkowita"),
            ));
        }
        let mut tmp = Vec::new();
        self.eval_items(io, &items[sp.n..sp.w], &mut tmp, line)?;
        let n = match tmp.pop().expect("RPN: puste wyrażenie") {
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
            self.set_simple(var, Value::Int(Int24::from_i64(i64::from(i)).0), line)?;
            let mut st = Vec::new();
            self.eval_items(io, &items[sp.w..sp.call], &mut st, line)?;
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
    pub(super) fn eval_call(
        &mut self,
        func: &Name,
        args: &[Value],
        line: u32,
    ) -> Result<Value, RunError> {
        let key = func.fname();
        let want = match key {
            "ABS" | "ENT" => Some(1),
            "SIN" | "COS" | "TG" | "ASN" | "ACS" | "ATG" | "PWK" | "PWS" | "LN" | "EXP" => Some(1),
            "DIV" | "MOD" | "SGN" | "ARC" => Some(2),
            "MAX" | "MIN" => None,
            "CHR" | "BTM" => Some(1),
            _ => return Err(unsupported(line, format!("funkcja {key}: nieobsługiwana"))),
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
        match key {
            // Stan taśmy stacji `n` [G 159, 307].
            "CHR" | "BTM" => {
                let Value::Int(n) = args[0] else {
                    return Err(program_error(
                        line,
                        None,
                        format!("funkcja {key} wymaga argumentu całkowitego"),
                    ));
                };
                self.tape_function(key, n.to_i32(), line)
            }
            // Funkcje elementarne: argument całkowity sprowadzany do ułamkowego [04 §4.2, G 298–302].
            "SIN" | "COS" | "TG" | "ASN" | "ACS" | "ATG" | "PWK" | "PWS" | "LN" | "EXP" => {
                let x = args[0].to_flt();
                let r = match key {
                    "SIN" => elem::sin(x),
                    "COS" => elem::cos(x),
                    "TG" => elem::tg(x),
                    "ASN" => elem::asn(x),
                    "ACS" => elem::acs(x),
                    "ATG" => elem::atg(x),
                    "PWK" => elem::pwk(x),
                    "PWS" => elem::pws(x),
                    "LN" => elem::ln(x),
                    _ => elem::exp(x),
                };
                self.elem_result(r, line)
            }
            "ARC" => {
                let r = elem::arc(args[0].to_flt(), args[1].to_flt());
                self.elem_result(r, line)
            }
            "ABS" => Ok(match args[0] {
                Value::Int(i) => Value::Int(self.overflow.absorb(i.abs())),
                Value::Flt(f) => Value::Flt(f.abs()),
            }),
            // Część całkowita bez zaokrąglenia; możliwy nadmiar stałoprzecinkowy [G 304].
            "ENT" => Ok(match args[0] {
                Value::Flt(f) => Value::Int(self.overflow.absorb(f.ent())),
                v => v,
            }),
            // |X| · sgn Y, typ jak X [G 304].
            "SGN" => {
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
            "DIV" | "MOD" => {
                let (Value::Int(a), Value::Int(b)) = (args[0], args[1]) else {
                    return Err(program_error(
                        line,
                        None,
                        format!("funkcja {key} wymaga argumentów całkowitych"),
                    ));
                };
                // Dzielenie przez zero: nadmiar i wartość 0 [G 303].
                Ok(Value::Int(self.overflow.absorb(if key == "DIV" {
                    a.div_int(b)
                } else {
                    a.mod_int(b)
                })))
            }
            // MAX/MIN: całkowite tylko, gdy wszystkie argumenty całkowite [04 §4.2, G 302].
            _ => {
                let want_max = key == "MAX";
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
