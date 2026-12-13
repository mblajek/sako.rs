//! Działania dwuprecyzyjne ZAM-41: `DOD`, `ODD`, `MND`, `DZD`, `IKD`, `IDK`, `ABD`, `CZD`, `DRD`
//! (docs/sako/03 §8, [G 314–322]). Liczba dwuprecyzyjna to cztery kolejne słowa bloku
//! (blok ułamkowy dwuelementowy albo całkowity czteroelementowy) [G 314]; argumenty
//! przekazywane przez nazwę (`*A`).

use super::*;
use crate::num::dbl::Dbl;
use crate::num::decimal::{format_dbl, parse_dbl_literal, LiteralError};
use std::collections::VecDeque;

/// Funkcje dwuprecyzyjne po kluczu 3 znaków.
pub(crate) fn is_dbl_function(key: &str) -> bool {
    matches!(
        key,
        "DOD" | "ODD" | "MND" | "DZD" | "IKD" | "IDK" | "ABD" | "CZD" | "DRD"
    )
}

/// Parametry `DRD` (`I`, `J`, `K`, `S`), zapamiętywane przez `PODSTAW : DRD (…)` [G 317–319].
/// `K = 0` i `S = 0` są podstawiane automatycznie na starcie [G 317–318].
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DrdParams {
    i: Option<i32>,
    j: Option<i32>,
    k: i32,
    /// 48 bitów układu spacji (słowo 1 = bity starsze).
    s: u64,
}

impl DrdParams {
    /// Czy podstawiono `I` i `J` (bez nich `DRD` jest błędem).
    pub(crate) fn has_ij(&self) -> bool {
        self.i.is_some() && self.j.is_some()
    }
}

/// Stan odczytu `CZD`: reszta bieżącego wiersza danych (z końcowym NL).
// PO 1.12: `CZD` czyta znak po znaku z bieżącego wejścia symbolicznego [G 315–316]; wejście
// rdzenia jest wierszowe, więc reszta wiersza zostaje tu i `CZYTAJ` jej nie widzi.
pub(crate) type CzdBuf = VecDeque<char>;

fn kw6_code(c: char) -> i32 {
    i32::from(kw6::from_char(c).unwrap_or(kw6::SP))
}

/// Znak liczby w danych `CZD` [G 315].
fn is_num_char(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'E')
}

/// Następny znak bieżącego wejścia symbolicznego (wiersz kończy NL); `None` = koniec danych.
fn czd_char(buf: &mut CzdBuf, next_line: &mut impl FnMut() -> Option<String>) -> Option<char> {
    if buf.is_empty() {
        let text = next_line()?;
        buf.extend(text.chars());
        buf.push_back('\n');
    }
    buf.pop_front()
}

/// `CZD`: wartość funkcji `n` i (przy poprawnym czytaniu) liczba [G 315], 03 §8.3.
/// Koniec danych: błąd `QQ`, przyczyna 62 [G 389]. Wspólne dla interpretera i kompilatora.
pub(crate) fn czd_read(
    buf: &mut CzdBuf,
    mut next_line: impl FnMut() -> Option<String>,
    line: u32,
) -> Result<(i32, Option<Dbl>), RunError> {
    let eof = || {
        program_error(
            line,
            Some(HCode::Qq),
            "koniec danych w funkcji CZD (przyczyna 62)",
        )
    };
    let mut tok = String::new();
    let mut last;
    loop {
        let c = czd_char(buf, &mut next_line).ok_or_else(eof)?;
        if is_num_char(c) {
            tok.push(c);
            break;
        }
    }
    loop {
        let c = czd_char(buf, &mut next_line).ok_or_else(eof)?;
        last = kw6_code(c);
        if !is_num_char(c) {
            break;
        }
        tok.push(c);
    }
    Ok(match parse_dbl_literal(&tok) {
        Ok(x) => (last, Some(x)),
        // Liczba za duża / za mała / inny błąd; kod ostatniego znaku w module [G 315].
        Err(LiteralError::Overflow) => (-(128 + last), None),
        Err(LiteralError::Underflow) => (-(64 + last), None),
        Err(LiteralError::Syntax) => (-last, None),
    })
}

impl Interp<'_> {
    fn dbl_addr(&self, name: &Name, line: u32) -> Result<i64, RunError> {
        match self.block_base(name) {
            Some(b) => Ok(b as i64),
            None => Err(translator_error(
                line,
                98,
                format!("brak deklaracji BLOK {name}"),
            )),
        }
    }

    fn block_base(&self, name: &Name) -> Option<usize> {
        self.ctx.block(key4(name)).map(|b| b.base)
    }

    fn dbl_load(&self, name: &Name, line: u32) -> Result<Dbl, RunError> {
        let a = self.dbl_addr(name, line)?;
        if a < 0 || a as usize + 4 > self.mem.len() {
            self.out_of_pool_error(line)?;
            return Ok(Dbl::ZERO);
        }
        let a = a as usize;
        Ok(Dbl::from_words([
            self.mem[a],
            self.mem[a + 1],
            self.mem[a + 2],
            self.mem[a + 3],
        ]))
    }

    fn dbl_store(&mut self, name: &Name, x: Dbl, line: u32) -> Result<(), RunError> {
        let a = self.dbl_addr(name, line)?;
        if a < 0 || a as usize + 4 > self.mem.len() {
            return self.out_of_pool_error(line);
        }
        let a = a as usize;
        self.mem[a..a + 4].copy_from_slice(&x.to_words());
        Ok(())
    }

    fn dbl_result(&self, r: Result<Dbl, FltError>, line: u32) -> Result<Dbl, RunError> {
        r.map_err(|e| flt_error(e, line))
    }

    /// Wywołanie funkcji dwuprecyzyjnej (zdanie `(*A) = F (…)` albo wyrażenie). `results`:
    /// lista wyników formuły operacyjnej, `specs`/`vals`: argumenty. Zwraca wartość funkcji
    /// (`CZD`: kod powrotu, `IDK`: liczba ułamkowa), `None` dla funkcji bez wartości.
    pub(super) fn dbl_call(
        &mut self,
        io: &mut Io<'_>,
        key: &str,
        results: &[Formal],
        specs: &[ArgSpec],
        vals: &[Value],
        line: u32,
    ) -> Result<Option<Value>, RunError> {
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
        let bad = |msg: &str| program_error(line, None, format!("{key}: {msg} [G 314–322]"));
        let mode = self.mode;
        match key {
            "DOD" | "ODD" | "MND" | "DZD" => {
                let (b, c, a) = match (&blocks[..], res_block) {
                    ([b, c, a], _) => (*b, *c, *a),
                    ([b, c], Some(a)) => (*b, *c, a),
                    _ => return Err(bad("oczekiwano (*A) = F (*B, *C) albo F (*B, *C, *A)")),
                };
                let (x, y) = (self.dbl_load(b, line)?, self.dbl_load(c, line)?);
                let r = match key {
                    "DOD" => x.add(y, mode),
                    "ODD" => x.sub(y, mode),
                    "MND" => x.mul(y, mode),
                    _ => x.div(y, mode),
                };
                let r = self.dbl_result(r, line)?;
                self.dbl_store(a, r, line)?;
                Ok(None)
            }
            "ABD" => {
                // PO 1.12: `ABD` wymieniona w G 314, bez opisu; przyjęto (*A) = ABD (*B).
                let (b, a) = match (&blocks[..], res_block) {
                    ([b, a], _) => (*b, *a),
                    ([b], Some(a)) => (*b, a),
                    _ => return Err(bad("oczekiwano (*A) = ABD (*B)")),
                };
                let r = self.dbl_load(b, line)?.abs();
                self.dbl_store(a, r, line)?;
                Ok(None)
            }
            "IKD" => {
                let a = match (&blocks[..], res_block) {
                    ([a], _) => *a,
                    ([], Some(a)) => a,
                    _ => return Err(bad("oczekiwano (*A) = IKD (B)")),
                };
                let Some(v) = vals.first() else {
                    return Err(bad("brak argumentu B"));
                };
                self.dbl_store(a, Dbl::from_flt(v.to_flt()), line)?;
                Ok(None)
            }
            "IDK" => {
                let Some(a) = blocks.first() else {
                    return Err(bad("oczekiwano IDK (*A)"));
                };
                Ok(Some(Value::Flt(self.dbl_load(a, line)?.to_flt_trunc())))
            }
            "CZD" => {
                let a = match (&blocks[..], res_block) {
                    ([a, ..], _) => *a,
                    ([], Some(a)) => a,
                    _ => return Err(bad("oczekiwano CZD (*A) albo (*A) = CZD")),
                };
                let (n, x) = self.czd_read(io, line)?;
                if let Some(x) = x {
                    self.dbl_store(a, x, line)?;
                }
                Ok(Some(Value::Int(Int24::from_i32(n).0)))
            }
            "DRD" => {
                let text = self.drd_print(specs, vals, line)?;
                io.out.put_str(&text);
                Ok(None)
            }
            _ => unreachable!("is_dbl_function"),
        }
    }

    /// `CZD`: wartość funkcji `n` i (przy poprawnym czytaniu) liczba [G 315], 03 §8.3.
    fn czd_read(&mut self, io: &mut Io<'_>, line: u32) -> Result<(i32, Option<Dbl>), RunError> {
        czd_read(&mut self.czd_buf, || io.input.next_line(), line)
    }

    /// `DRD`: tekst do wydruku z bieżących i zapamiętanych parametrów.
    fn drd_print(
        &mut self,
        specs: &[ArgSpec],
        vals: &[Value],
        line: u32,
    ) -> Result<String, RunError> {
        let Some(ArgSpec::Block(a)) = specs.first() else {
            return Err(program_error(line, None, "DRD: brak bloku (*A) [G 316]"));
        };
        let p = drd_merge(self.drd, specs, vals, line)?;
        let x = if p.has_ij() {
            self.dbl_load(a, line)?
        } else {
            Dbl::ZERO
        };
        drd_format(p, x, line)
    }

    /// `PODSTAW : DRD (.,I,J,K,S)`: zapamiętuje parametry [G 319].
    pub(super) fn drd_substitute(
        &mut self,
        specs: &[ArgSpec],
        vals: &[Value],
        line: u32,
    ) -> Result<(), RunError> {
        self.drd = drd_merge(self.drd, specs, vals, line)?;
        Ok(())
    }
}

fn drd_int(v: &Value, line: u32) -> Result<i32, RunError> {
    match v {
        Value::Int(i) => Ok(i.to_i32()),
        Value::Flt(_) => Err(program_error(
            line,
            None,
            "DRD: parametr I, J, K ma być całkowity [G 316]",
        )),
    }
}

/// Parametry z listy argumentów (pozycje 2–5: `I`, `J`, `K`, `S`) na tle zapamiętanych `p`.
/// Wspólne dla interpretera i kompilatora.
pub(crate) fn drd_merge(
    mut p: DrdParams,
    specs: &[ArgSpec],
    vals: &[Value],
    line: u32,
) -> Result<DrdParams, RunError> {
    let mut vals = vals.iter();
    for (pos, s) in specs.iter().enumerate() {
        let v = match s {
            ArgSpec::Expr => vals.next(),
            _ => None,
        };
        let Some(v) = v else { continue };
        match pos {
            1 => p.i = Some(drd_int(v, line)?),
            2 => p.j = Some(drd_int(v, line)?),
            3 => p.k = drd_int(v, line)?,
            // S: 48 bitów zmiennej ułamkowej (`S [ 5040.0000.…`); całkowita: słowo wyżej.
            4 => {
                p.s = match v {
                    Value::Flt(f) => {
                        let (w1, w2) = f.to_words();
                        (u64::from(w1) << 24) | u64::from(w2)
                    }
                    Value::Int(i) => u64::from(i.to_word()) << 24,
                }
            }
            _ => return Err(program_error(line, None, "DRD: za dużo argumentów [G 316]")),
        }
    }
    Ok(p)
}

/// Brak `I`, `J` to błąd (zanim czytamy blok); inaczej tekst `DRD` liczby `x`.
pub(crate) fn drd_format(p: DrdParams, x: Dbl, line: u32) -> Result<String, RunError> {
    let (Some(i), Some(j)) = (p.i, p.j) else {
        return Err(program_error(
            line,
            None,
            "DRD: brak parametrów I, J (podstaw je zdaniem PODSTAW) [G 316]",
        ));
    };
    format_dbl(x, i, j, p.k, p.s).map_err(|e| {
        // PO 4.6: reakcja maszyny na błędne parametry nieopisana.
        program_error(
            line,
            None,
            format!("DRD: błędne parametry ({e:?}), 03 §8.4"),
        )
    })
}
