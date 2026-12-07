//! Zdania czołówki wpływające na wykonanie i zakończenie programu (docs/sako/10 §2.3, §3.3–3.4;
//! docs/interpreter.md §5.2): `URUCHAMIANIE`, liczba `PROGRAM` w `PROBLEM`, przyczyna zakończenia
//! i opcjonalny POST MORTEM.

use super::*;

/// Najwyżej tyle elementów bloku w POST MORTEM [10 §3.4, G 290].
pub const POST_MORTEM_BLOCK_LIMIT: usize = 15;

/// Które zdania `'`/`?` są tłumaczone [10 §2.3, G 239].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Conditional {
    /// Brak `URUCHAMIANIE`: pomijane wszędzie.
    Off,
    /// `URUCHAMIANIE` bez parametru: we wszystkich rozdziałach.
    All,
    /// `URUCHAMIANIE : n,…`: tylko w wymienionych rozdziałach.
    Chapters(Vec<u32>),
}

impl Conditional {
    pub(super) fn allows(&self, chapter: u32) -> bool {
        match self {
            Conditional::Off => false,
            Conditional::All => true,
            Conditional::Chapters(v) => v.contains(&chapter),
        }
    }
}

fn squeezed(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_uppercase()
}

/// `URUCHAMIANIE [: n1,…]` (rozpoznają 4 litery, `URUC`) [G 239, 10 §2.2].
pub(super) fn header_conditional(prog: &Program) -> Result<Conditional, RunError> {
    let mut cond = Conditional::Off;
    for h in &prog.header {
        let t = squeezed(&h.text);
        if !t.starts_with("URUC") {
            continue;
        }
        let list = t.split_once(':').map_or("", |(_, l)| l);
        if list.is_empty() {
            cond = Conditional::All;
            continue;
        }
        let mut chapters = match &cond {
            Conditional::Chapters(v) => v.clone(),
            _ => Vec::new(),
        };
        for p in list.split(',').filter(|p| !p.is_empty()) {
            let n = p.parse::<u32>().map_err(|_| {
                program_error(
                    h.line,
                    None,
                    format!("URUCHAMIANIE: zły numer rozdziału „{p}”"),
                )
            })?;
            chapters.push(n);
        }
        if cond != Conditional::All {
            cond = Conditional::Chapters(chapters);
        }
    }
    Ok(cond)
}

/// Liczba wykonań programu: ile razy `PROGRAM` występuje w zdaniu `PROBLEM : SAKO, PROGRAM,
/// PROGRAM, ZAKO` [G 228, 10 §1.1]. Brak zdania `PROBLEM` = jedno wykonanie. Zwrot `PROBLEM`
/// bywa skracany do `P` (pliki JL: `p:sako,program,zako`).
pub(super) fn header_programs(prog: &Program) -> usize {
    let mut n = 0;
    for h in &prog.header {
        let t = squeezed(&h.text);
        let Some((head, list)) = t.split_once(':') else {
            continue;
        };
        if head != "P" && !head.starts_with("PROB") {
            continue;
        }
        n += list.split(',').filter(|p| p.starts_with("PROG")).count();
    }
    n.max(1)
}

/// Wartość ułamkowa w POST MORTEM: `+x.xxx` dla 1 ≤ |x| < 10 i zera, inaczej `+x.xxxE+n`;
/// poniżej 1 mantysa 0,1…1: `+0.400E-1` [10 §3.4, JL 111, 124, 132].
// PO 4.10: układ liczb w wydruku maszynowym wzorowany na JL; liczby 0,1…1 nie mają
// przykładu, przyjęto tę samą postać wykładniczą.
fn fmt_pm_flt(f: Flt48) -> String {
    let x = f.to_f64();
    let sign = if x < 0.0 { '-' } else { '+' };
    let a = x.abs();
    if a == 0.0 {
        return "+0.000".into();
    }
    // Zaokrąglenie do 4 cyfr znaczących przed wyborem postaci: 9.9996 → 1.000E+1, nie `+10.000`.
    let a = if a >= 1.0 {
        format!("{a:.3e}").parse().unwrap_or(a)
    } else {
        a
    };
    if (1.0..10.0).contains(&a) {
        return format!("{sign}{a:.3}");
    }
    // a < 1: mantysa 0,ddd (trzy cyfry po przecinku): d.dd·10^e = 0.ddd·10^(e+1).
    let (digits, e) = if a < 1.0 {
        let t = format!("{a:.2e}");
        let (m, e) = t.split_once('e').unwrap_or((&t, "0"));
        let e: i32 = e.parse().unwrap_or(0);
        (format!("0.{}", m.replace('.', "")), e + 1)
    } else {
        let t = format!("{a:.3e}");
        let (m, e) = t.split_once('e').unwrap_or((&t, "0"));
        (m.to_string(), e.parse().unwrap_or(0))
    };
    format!(
        "{sign}{digits}E{}{}",
        if e < 0 { '-' } else { '+' },
        e.abs()
    )
}

pub(crate) fn fmt_pm_value(v: Value) -> String {
    match v {
        Value::Int(i) => i.to_i32().to_string(),
        Value::Flt(f) => fmt_pm_flt(f),
    }
}

impl Interp<'_> {
    /// Włącza wydruk przyczyny zakończenia i POST MORTEM po wykonaniu [docs/interpreter.md §5.2].
    /// Domyślnie wyłączony (wydruki testów z książek nie mają dodatkowego tekstu).
    pub fn set_postmortem(&mut self, on: bool) {
        self.postmortem = on;
    }

    /// Przygotowanie do kolejnego wykonania `PROGRAM`: program ładuje się od nowa (pamięć i
    /// zmienne zerowe), bęben i dane wejściowe zostają [10 §1.1].
    pub(super) fn reset_for_rerun(&mut self) {
        self.mem.iter_mut().for_each(|w| *w = 0);
        self.init_so_area();
        self.cpu = Cpu::default();
        self.overflow = OverflowFlag::new();
        *self.ctx = Ctx::default();
        self.ctxs.clear();
        self.active.clear();
        self.ret = None;
        self.halt = None;
        self.cur_ch = 0;
        self.cur_unit = 0;
    }

    /// Przyczyna zakończenia: tekst jak z `ZAKO` [10 §3.4 (a)], bez adresu `LR` i czasu.
    pub fn termination_text(&self, res: &Result<Termination, RunError>) -> String {
        let chapter = self.chapters.get(self.cur_ch).map_or(0, |c| c.number);
        termination_text_of(chapter, res)
    }
}

/// Przyczyna zakończenia po numerze rozdziału (wspólna z kompilatorem, docs/kompilator.md §12).
pub(crate) fn termination_text_of(chapter: u32, res: &Result<Termination, RunError>) -> String {
    {
        match res {
            Ok(Termination::Stop(l)) => format!(
                "PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO STOP {} W ROZDZIALE {chapter}",
                l.as_deref().unwrap_or("NASTEPNY").to_uppercase()
            ),
            Ok(Termination::Koniec | Termination::EndOfText) => {
                format!("PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO KONIEC W ROZDZIALE {chapter}")
            }
            Ok(Termination::Sto(x)) => {
                format!("PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO {x} W ROZDZIALE {chapter}")
            }
            // Limit kroków = „wyczerpany czas programu”, przyczyna 513 [10 §3.3].
            Err(e) if e.kind == ErrorKind::StepLimit => {
                "PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO 513".to_string()
            }
            Err(e) => format!(
                "PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO {}",
                e.cause.unwrap_or_else(|| cause_number(e.code))
            ),
        }
    }
}

/// Układ wydruku końcowego POST MORTEM (wiersze `====`, przyczyna, zmienne): wspólny z kompilatorem.
pub(crate) fn postmortem_print(
    termination: &str,
    mut lines: Vec<(String, String)>,
    out: &mut dyn Output,
) {
    lines.sort();
    let bar = "=".repeat(64);
    out.put_str(&format!("{bar}\n    {termination}\n{bar}\n"));
    out.put_str("POST MORTEM.\n");
    for (n, v) in lines {
        out.put_str(&format!("{n:>4} {v}\n"));
    }
    out.put_str(&format!("{bar}\n"));
}

impl Interp<'_> {
    /// POST MORTEM: zmienne i bloki programu głównego bieżącego rozdziału (nazwa, wartość) bez
    /// adresów, alfabetycznie; bloki do [`POST_MORTEM_BLOCK_LIMIT`] elementów [10 §3.4 (b)].
    // PO 4.10: oryginał drukuje w kolejności deklaracji z adresami; tu adresów nie ma (kod poza
    // pamięcią), a kolejność jest alfabetyczna (interpreter nie pamięta kolejności deklaracji).
    pub fn postmortem_text(&self) -> String {
        let ctx = if self.cur_unit == 0 {
            &self.ctx
        } else {
            self.ctxs.first().unwrap_or(&self.ctx)
        };
        let mut lines: Vec<(String, String)> = Vec::new();
        for (name, v) in ctx.vars_with_values() {
            if !ctx.has_block(name) {
                lines.push((crate::versions::display_text(&name.text()), fmt_pm_value(v)));
            }
        }
        for (name, b) in ctx.blocks_with_keys() {
            let size: usize = b.dims.iter().product();
            let w = if b.int { 1 } else { 2 };
            let vals: Vec<String> = (0..size.min(POST_MORTEM_BLOCK_LIMIT))
                .filter_map(|k| {
                    let a = b.base + k * w;
                    let word = |i: usize| self.mem.get(a + i).copied();
                    Some(if b.int {
                        fmt_pm_value(Value::Int(Int24::from_word(word(0)?)))
                    } else {
                        fmt_pm_value(Value::Flt(Flt48::from_words(word(0)?, word(1)?)))
                    })
                })
                .collect();
            lines.push((name.text(), vals.join(" ")));
        }
        lines.sort();
        let mut s = String::from("POST MORTEM.\n");
        for (n, v) in lines {
            s.push_str(&format!("{n:>4} {v}\n"));
        }
        s
    }

    /// Wydruk końcowy trybu `postmortem`: wiersz `====`, przyczyna, POST MORTEM [10 §3.4].
    pub(super) fn print_postmortem(
        &self,
        res: &Result<Termination, RunError>,
        out: &mut dyn Output,
    ) {
        let bar = "=".repeat(64);
        out.put_str(&format!(
            "{bar}\n    {}\n{bar}\n",
            self.termination_text(res)
        ));
        out.put_str(&self.postmortem_text());
        out.put_str(&format!("{bar}\n"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flt(s: &str) -> Flt48 {
        parse_flt_literal(s).unwrap()
    }

    // 10 §3.4: format liczb w post mortem (JL 111, 124, 132).
    #[test]
    fn post_mortem_number_format() {
        assert_eq!(fmt_pm_flt(flt("2.5")), "+2.500");
        assert_eq!(fmt_pm_flt(flt("0.0")), "+0.000");
        assert_eq!(fmt_pm_flt(flt("16.5")), "+1.650E+1");
        assert_eq!(fmt_pm_flt(flt("-1088.5")), "-1.088E+3");
        assert_eq!(fmt_pm_flt(flt("0.04")), "+0.400E-1");
        assert_eq!(fmt_pm_flt(flt("9.9996")), "+1.000E+1");
        assert_eq!(fmt_pm_flt(flt("9.9994")), "+9.999");
    }
}
