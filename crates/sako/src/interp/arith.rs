//! Działania wspólne interpretera i usług gospodarza skompilowanego programu
//! (`crate::compile::rt`): działania dwuargumentowe, konwersje typów i funkcje standardowe.
//! Jedna implementacja, więc wynik kompilatora jest identyczny z interpreterem z konstrukcji
//! (docs/kompilator.md §1, §4).

use super::*;

/// Stan, na którym działają funkcje: tryb nadmiaru (`NIWELUJ NADMIARY`), wskaźnik nadmiaru
/// stałoprzecinkowego i lista błędów miękkich.
pub(crate) struct Env<'a> {
    pub mode: OverflowMode,
    pub overflow: &'a mut OverflowFlag,
    pub soft: &'a mut Vec<SoftError>,
}

impl Env<'_> {
    fn soft(&mut self, code: HCode, line: u32) {
        self.soft.push(SoftError { code, line });
    }
}

/// Wynik działania ułamkowego: błąd `ZN`/`ZP`/`ZZ` kończy program [03 §7.2].
pub(crate) fn flt(r: crate::num::flt48::FltResult, line: u32) -> Result<Value, RunError> {
    r.map(Value::Flt).map_err(|e| flt_error(e, line))
}

/// Działanie dwuargumentowe z regułami typu wyniku [03 §6.1, G 58].
pub(crate) fn binary(
    env: &mut Env<'_>,
    op: BinOp,
    a: Value,
    b: Value,
    line: u32,
) -> Result<Value, RunError> {
    let mode = env.mode;
    if let (Value::Int(x), Value::Int(y), false) = (a, b, op == BinOp::Div) {
        return Ok(Value::Int(match op {
            BinOp::Add => env.overflow.absorb(x.add(y)),
            BinOp::Sub => env.overflow.absorb(x.sub(y)),
            BinOp::Mul => env.overflow.absorb(x.mul(y)),
            BinOp::Pow => match x.pow(y) {
                Ok(r) => env.overflow.absorb(r),
                // Ujemny wykładnik: błąd UW, wynik = podstawa, liczy dalej [03 §6.1, G 389].
                Err(PowError::NegativeExponent) => {
                    env.soft(HCode::Uw, line);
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
                Ok(r) => flt(r, line),
                Err(PowError::NegativeExponent) => {
                    env.soft(HCode::Uw, line);
                    Ok(Value::Flt(a.to_flt()))
                }
            },
            // x^y = EXP(y·LN x) [04 §4.6, G 51, 387–389, JL 81]; błędy `LN`/`EX` jak funkcje.
            Value::Flt(y) => {
                let r = elem::pow(a.to_flt(), y);
                elem_result(env, r, line)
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
    flt(r, line)
}

/// Konwersja przy przypisaniu do zmiennej danego typu [03 §6.3, G 61–62]:
/// ułamkowa → całkowita przez zaokrąglenie do całości (nadmiar ustawia wskaźnik),
/// całkowita → ułamkowa bez zmiany wartości.
pub(crate) fn convert(env: &mut Env<'_>, int_target: bool, v: Value) -> Value {
    match (int_target, v) {
        (true, Value::Flt(f)) => Value::Int(env.overflow.absorb(f.to_int24_round())),
        (false, Value::Int(i)) => Value::Flt(Flt48::from_int24(i)),
        _ => v,
    }
}

/// Wynik funkcji elementarnej. Błędy `LN`, `EX`, `TG`, `AR`, `AC` są miękkie: sygnał i wartość
/// zastępcza z Dodatku H (`ElemError::value`), program liczy dalej [04 §4.2, G 388–389,
/// 10 §3.2]. `ZN`/`ZP` kończą program (przyczyna 77), chyba że `NIWELUJ NADMIARY: TAK`:
/// wtedy nadmiar daje największą liczbę ze znakiem, niedomiar zero [03 §7.2, G 390].
pub(crate) fn elem_result(
    env: &mut Env<'_>,
    r: elem::ElemResult,
    line: u32,
) -> Result<Value, RunError> {
    match r {
        Ok(v) => Ok(Value::Flt(v)),
        Err(e) => {
            if let Some(v) = e.value() {
                env.soft(e.code(), line);
                return Ok(Value::Flt(v));
            }
            match (env.mode, e) {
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

/// Liczba argumentów funkcji standardowej: `Some(n)` dokładnie `n`, `None` co najmniej jeden.
pub(crate) fn std_arity(f: StdFn) -> Option<usize> {
    use StdFn::*;
    match f {
        Abs | Ent => Some(1),
        Sin | Cos | Tg | Asn | Acs | Atg | Pwk | Pws | Ln | Exp => Some(1),
        Div | Mod | Sgn | Arc => Some(2),
        Max | Min => None,
        Chr | Btm => Some(1),
        Unsupported(_) => Some(0),
    }
}

/// Kontrola liczby argumentów funkcji standardowej.
pub(crate) fn std_check_args(f: StdFn, argc: usize, line: u32) -> Result<(), RunError> {
    if let StdFn::Unsupported(_) = f {
        return Err(unsupported(
            line,
            format!("funkcja {}: nieobsługiwana", f.name()),
        ));
    }
    let bad = match std_arity(f) {
        Some(n) => argc != n,
        None => argc == 0,
    };
    if bad {
        return Err(program_error(
            line,
            None,
            format!("funkcja {}: zła liczba argumentów ({argc})", f.name()),
        ));
    }
    Ok(())
}

/// Funkcja standardowa (poza `CHR` i `BTM`, które czytają stan taśm interpretera) na już
/// obliczonych argumentach [04 §4.2, 03 §6.4].
pub(crate) fn std_eval(
    env: &mut Env<'_>,
    f: StdFn,
    args: &[Value],
    line: u32,
) -> Result<Value, RunError> {
    use StdFn::*;
    let key = f.name();
    std_check_args(f, args.len(), line)?;
    match f {
        Chr | Btm | Unsupported(_) => Err(unsupported(
            line,
            format!("funkcja {key}: poza usługami gospodarza"),
        )),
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
            elem_result(env, r, line)
        }
        Arc => {
            let r = elem::arc(args[0].to_flt(), args[1].to_flt());
            elem_result(env, r, line)
        }
        Abs => Ok(match args[0] {
            Value::Int(i) => Value::Int(env.overflow.absorb(i.abs())),
            Value::Flt(f) => Value::Flt(f.abs()),
        }),
        // Część całkowita bez zaokrąglenia; możliwy nadmiar stałoprzecinkowy [G 304].
        Ent => Ok(match args[0] {
            Value::Flt(f) => Value::Int(env.overflow.absorb(f.ent())),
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
                    let a = env.overflow.absorb(i.abs());
                    Value::Int(if zero && SGN_ZERO_GIVES_ZERO {
                        Int24::ZERO
                    } else if flip {
                        env.overflow.absorb(a.neg())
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
            Ok(Value::Int(env.overflow.absorb(if f == Div {
                a.div_int(b)
            } else {
                a.mod_int(b)
            })))
        }
        // MAX/MIN: całkowite tylko, gdy wszystkie argumenty całkowite [04 §4.2, G 302].
        Max | Min => {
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
