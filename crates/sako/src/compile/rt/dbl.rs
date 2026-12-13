//! Usługa `Dbl`: funkcje dwuprecyzyjne `DOD`, `ODD`, `MND`, `DZD`, `ABD`, `IKD`, `IDK`, `CZD`
//! i `DRD` (docs/sako/03 §8, [G 314–322]). Liczba dwuprecyzyjna to cztery kolejne słowa pamięci
//! programu spod adresu elementu zerowego bloku [G 314]. Arytmetyka, `CZD` i `DRD` to te same
//! funkcje co w interpreterze (`num::dbl`, `interp::dbl`).

use super::*;
use crate::ast::ArgSpec;
use crate::num::dbl::Dbl;

/// Operacje usługi [`Service::Dbl`] (bity 0–7 słowa opisu).
pub const DBL_DOD: u32 = 1;
pub const DBL_ODD: u32 = 2;
pub const DBL_MND: u32 = 3;
pub const DBL_DZD: u32 = 4;
pub const DBL_ABD: u32 = 5;
pub const DBL_IKD: u32 = 6;
pub const DBL_IDK: u32 = 7;
pub const DBL_CZD: u32 = 8;
pub const DBL_DRD: u32 = 9;
/// `PODSTAW : DRD (.,I,J,K,S)`: tylko zapamiętanie parametrów.
pub const DBL_DRD_SUBST: u32 = 10;

/// Kod operacji po kluczu funkcji (3 znaki).
pub fn dbl_op(key: &str) -> Option<u32> {
    Some(match key {
        "DOD" => DBL_DOD,
        "ODD" => DBL_ODD,
        "MND" => DBL_MND,
        "DZD" => DBL_DZD,
        "ABD" => DBL_ABD,
        "IKD" => DBL_IKD,
        "IDK" => DBL_IDK,
        "CZD" => DBL_CZD,
        "DRD" => DBL_DRD,
        _ => return None,
    })
}

fn load(m: &Machine, at: u32) -> Result<Dbl, Stop> {
    let a = param_addr(m, at)?;
    Ok(Dbl::from_words([
        imm(m, a)?,
        imm(m, a + 1)?,
        imm(m, a + 2)?,
        imm(m, a + 3)?,
    ]))
}

fn store(m: &mut Machine, at: u32, x: Dbl) -> Result<(), Stop> {
    let a = param_addr(m, at)?;
    // Zakres przed zapisem: poza pamięcią nic się nie zmienia, jak w interpreterze.
    imm(m, a + 3)?;
    for (k, w) in x.to_words().into_iter().enumerate() {
        put(m, a + k as u32, w)?;
    }
    Ok(())
}

/// Wykonuje usługę. Parametry spod `first`: słowo opisu (bity 0–7 operacja, 8–15 maska pozycji
/// argumentów-wyrażeń `DRD`, bit 8 przy `IKD` = argument całkowity), potem parametry operacji.
pub(super) fn dbl_service(
    img: &Image,
    m: &mut Machine,
    host: &mut Host,
    first: u32,
    input: &mut dyn Input,
    out: &mut dyn Output,
    line: u32,
) -> Result<(), RunError> {
    let st = |s: Stop| stop_error(s, line);
    let h = imm(m, first).map_err(st)?;
    let (op, mask) = (h & 0xFF, (h >> 8) & 0xFF);
    let p = first + 1;
    match op {
        DBL_DOD | DBL_ODD | DBL_MND | DBL_DZD => {
            let x = load(m, p).map_err(st)?;
            let y = load(m, p + 1).map_err(st)?;
            let r = match op {
                DBL_DOD => x.add(y, img.mode),
                DBL_ODD => x.sub(y, img.mode),
                DBL_MND => x.mul(y, img.mode),
                _ => x.div(y, img.mode),
            };
            let r = r.map_err(|e| flt_error(e, line))?;
            store(m, p + 2, r).map_err(st)?;
        }
        DBL_ABD => {
            let r = load(m, p).map_err(st)?.abs();
            store(m, p + 1, r).map_err(st)?;
        }
        DBL_IKD => {
            let v = if mask & 1 != 0 {
                Value::Int(addr_value(m, p + 1).map_err(st)?)
            } else {
                Value::Flt(addr_flt(m, p + 1).map_err(st)?)
            };
            store(m, p, Dbl::from_flt(v.to_flt())).map_err(st)?;
        }
        DBL_IDK => {
            let x = load(m, p).map_err(st)?.to_flt_trunc();
            store_value(m, p + 1, Value::Flt(x)).map_err(st)?;
        }
        DBL_CZD => {
            let (n, x) = crate::interp::czd_read(&mut host.czd, || input.next_line(), line)?;
            if let Some(x) = x {
                store(m, p, x).map_err(st)?;
            }
            store_value(m, p + 1, Value::Int(Int24::from_i32(n).0)).map_err(st)?;
        }
        DBL_DRD | DBL_DRD_SUBST => {
            // Parametr 0: maska rodzajów (bit `pos` = całkowity), potem (dla `DRD`) adres bloku
            // i adresy argumentów-wyrażeń w kolejności pozycji.
            let ints = imm(m, p).map_err(st)?;
            let mut at = p + 1;
            let block = if op == DBL_DRD {
                at += 1;
                Some(p + 1)
            } else {
                None
            };
            let (mut specs, mut vals) = (Vec::new(), Vec::new());
            for pos in 0..8u32 {
                if mask & (1 << pos) == 0 {
                    specs.push(ArgSpec::Empty);
                    continue;
                }
                specs.push(ArgSpec::Expr);
                vals.push(if ints & (1 << pos) != 0 {
                    Value::Int(addr_value(m, at).map_err(st)?)
                } else {
                    Value::Flt(addr_flt(m, at).map_err(st)?)
                });
                at += 1;
            }
            let params = crate::interp::drd_merge(host.drd, &specs, &vals, line)?;
            if let Some(b) = block {
                let x = if params.has_ij() {
                    load(m, b).map_err(st)?
                } else {
                    Dbl::ZERO
                };
                out.put_str(&crate::interp::drd_format(params, x, line)?);
            } else {
                host.drd = params;
            }
        }
        _ => {
            return Err(run_error(
                line,
                format!("usługa Dbl: nieznana operacja {op}"),
            ))
        }
    }
    Ok(())
}
