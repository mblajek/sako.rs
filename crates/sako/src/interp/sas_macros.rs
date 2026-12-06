//! Wykonanie makrorozkazów funkcji elementarnych wstawek SAS (13 §2.10, §4; interpreter.md
//! §3.7 etap 3; PO 10.9). Makro i funkcja języka korzystają z jednego podprogramu
//! bibliotecznego [G 338], więc liczymy je tymi samymi funkcjami `num::elem`.

use super::sas::stop_error;
use super::*;
use crate::sas::Macro;
use crate::zam41::cpu::Stop;

/// Błąd w obrębie makra: albo błąd programu (do zgłoszenia), albo zatrzymanie procesora.
type MacroResult<T> = Result<T, RunError>;

impl Interp<'_> {
    /// Adres efektywny `i`-tego parametru makra z znacznikiem pod `addr`: „adres lub adres
    /// adresu” z modyfikacją B jak w rozkazie [13 §4, §2.10]; słowo parametru ma kod 0.
    fn macro_param(&self, addr: u32, i: usize, line: u32) -> MacroResult<usize> {
        let w = self
            .mem
            .get(addr as usize + 1 + i)
            .copied()
            .ok_or_else(|| {
                stop_error(
                    Stop::Memory {
                        addr: addr + 1 + i as u32,
                    },
                    line,
                )
            })?;
        self.cpu
            .effective_address(&self.mem, w)
            .map(|a| a as usize)
            .map_err(|st| stop_error(st, line))
    }

    fn macro_flt(&self, a: usize, line: u32) -> MacroResult<Flt48> {
        match (self.mem.get(a), self.mem.get(a + 1)) {
            (Some(&w1), Some(&w2)) => Ok(Flt48::from_words(w1, w2)),
            _ => Err(stop_error(Stop::Memory { addr: a as u32 }, line)),
        }
    }

    fn macro_int(&self, a: usize, line: u32) -> MacroResult<i32> {
        match self.mem.get(a) {
            Some(&w) => Ok(Int24::from_word(w).to_i32()),
            None => Err(stop_error(Stop::Memory { addr: a as u32 }, line)),
        }
    }

    fn macro_store(&mut self, a: usize, v: Flt48, line: u32) -> MacroResult<()> {
        let (w1, w2) = v.to_words();
        match self.mem.get_mut(a..a + 2) {
            Some(s) => {
                s[0] = w1;
                s[1] = w2;
                Ok(())
            }
            None => Err(stop_error(Stop::Memory { addr: a as u32 }, line)),
        }
    }

    /// Wykonuje makro ze znacznikiem pod `addr`: wynik do `WYNIK` i LR := `addr + 1 + n`, a przy
    /// błędzie dziedziny z parametrem `Q` LR := `Q` i `WYNIK` bez zmian [wniosek, PO 10.9]. Bez
    /// `Q` błąd działa jak ten sam błąd funkcji SAKO (`elem_result`: kody H, `NIWELUJ NADMIARY`).
    pub(super) fn exec_macro(&mut self, m: Macro, addr: u32, line: u32) -> MacroResult<()> {
        let p = |i: usize| self.macro_param(addr, i, line);
        // Kolejność parametrów wg druku [G 357–358]; `LNX` ma `Q` przed `WYNIK`.
        let (arg, res, q, k) = match m {
            Macro::Sct | Macro::Exp => (p(0)?, p(1)?, None, Some(p(2)?)),
            Macro::Ars => (p(0)?, p(1)?, Some(p(2)?), None),
            Macro::Art => (p(0)?, p(1)?, None, None),
            Macro::Lnx => (p(0)?, p(2)?, Some(p(1)?), None),
            Macro::Pks => (p(0)?, p(1)?, Some(p(2)?), Some(p(3)?)),
            Macro::Pwn => (p(0)?, p(1)?, Some(p(3)?), Some(p(2)?)),
        };
        let x = self.macro_flt(arg, line)?;
        let k = match k {
            Some(a) => Some(self.macro_int(a, line)?),
            None => None,
        };
        let bad_k = |what: &str, k: i32| {
            program_error(
                line,
                None,
                format!("makrorozkaz {}: nieznana wartość {what} = {k}", m.name()),
            )
        };
        let r = match (m, k) {
            (Macro::Sct, Some(0)) => elem::sin(x),
            (Macro::Sct, Some(4)) => elem::cos(x),
            (Macro::Sct, Some(10)) => elem::tg(x),
            (Macro::Sct, Some(16)) => elem::ctg(x),
            (Macro::Exp, Some(0)) => elem::exp(x),
            (Macro::Exp, Some(4)) => elem::exp2(x),
            (Macro::Pks, Some(0)) => elem::root(x, 2),
            (Macro::Pks, Some(4)) => elem::root(x, 3),
            (Macro::Pwn, Some(n)) if n >= 1 => elem::root(x, n as u32),
            (Macro::Pwn, Some(n)) => return Err(bad_k("N (stopień pierwiastka ≥ 1)", n)),
            (Macro::Sct | Macro::Exp | Macro::Pks, Some(k)) => return Err(bad_k("K", k)),
            (Macro::Ars, _) => elem::asn(x),
            (Macro::Art, _) => elem::atg(x),
            (Macro::Lnx, _) => elem::ln(x),
            (_, None) => unreachable!("makro z K ma parametr K"),
        };
        // PKS: pierwiastek kwadratowy z ujemnej to błąd dziedziny, w odróżnieniu od `PWK`.
        // Błąd z wartością zastępczą (LN, AC, TG, AR, EX) przy podanym `Q` to skok pod `Q`.
        let next = match (&r, q) {
            (Err(e), Some(_)) if e.value().is_some() && !matches!(e, ElemError::Ex { .. }) => {
                self.cpu.lr = self.macro_q(q, line)?;
                return Ok(());
            }
            _ => addr + 1 + m.arity() as u32,
        };
        let v = self.elem_result(r, line)?;
        let Value::Flt(v) = v else {
            unreachable!("funkcje elementarne dają liczbę ułamkową")
        };
        self.macro_store(res, v, line)?;
        self.cpu.lr = next;
        Ok(())
    }

    fn macro_q(&self, q: Option<usize>, line: u32) -> MacroResult<u32> {
        match q {
            Some(a) if a < (1 << 15) => Ok(a as u32),
            Some(a) => Err(program_error(
                line,
                None,
                format!("makrorozkaz: adres błędu Q poza zakresem ({a})"),
            )),
            None => unreachable!("Q sprawdzone wyżej"),
        }
    }
}
