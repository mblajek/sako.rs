//! Wejście i wyjście zdań: wydruk wartości `DRUKUJ`, liczba powtórzeń `SPACJA`/`LINIA`, `TEKST`, `CZYTAJ`.

use super::*;

impl<'p> Interp<'p> {
    /// Wydruk jednej wartości wg liczby parametrów `DRUKUJ` [07 §2.1–2.5].
    pub(super) fn print_value(&self, x: Value, a: &[i32], line: u32) -> Result<String, RunError> {
        print_value(x, a, line)
    }

    /// Liczba powtórzeń dla `SPACJA`/`LINIA`: wartość bezwzględna argumentu, domyślnie 1 [G 118, 120].
    pub(super) fn count_arg(
        &mut self,
        io: &mut Io<'_>,
        arg: Option<&Expr>,
        line: u32,
    ) -> Result<usize, RunError> {
        Ok(match arg {
            None => 1,
            Some(e) => self
                .eval_int(io, e, line, "argument")?
                .to_i32()
                .unsigned_abs() as usize,
        })
    }

    /// `DRUKUJ (a1[,a2[,a3]]) x, y…`: parametry liczymy przed każdym wydrukiem [07 §8.4].
    pub(super) fn exec_drukuj(
        &mut self,
        io: &mut Io<'_>,
        params: &[Expr],
        items: &[Expr],
        line: u32,
    ) -> Result<(), RunError> {
        for it in items {
            let mut a = [0i32; 3];
            for (k, p) in params.iter().enumerate() {
                a[k] = self.eval_int(io, p, line, "parametr DRUKUJ")?.to_i32();
            }
            let x = self.eval(io, it, line)?;
            io.out
                .put_str(&self.print_value(x, &a[..params.len()], line)?);
        }
        Ok(())
    }

    /// `DRUKUJ OKTALNIE x, y…`.
    pub(super) fn exec_drukuj_oktalnie(
        &mut self,
        io: &mut Io<'_>,
        items: &[Expr],
        line: u32,
    ) -> Result<(), RunError> {
        for it in items {
            let text = match self.eval(io, it, line)? {
                Value::Int(i) => octal::fmt_octal_short(i.to_word()),
                Value::Flt(f) => {
                    let (a, b) = f.to_words();
                    octal::fmt_octal_long(a, b)
                }
            };
            io.out.put_str(&text);
        }
        Ok(())
    }
}

/// Wydruk jednej wartości wg liczby parametrów `DRUKUJ` [07 §2.1–2.5]; wspólny dla interpretera
/// i usługi gospodarza kompilatora.
pub(crate) fn print_value(x: Value, a: &[i32], line: u32) -> Result<String, RunError> {
    let fmt_err = |e: PrintError| {
        // Reakcji maszyny G nie podaje (07 §2.5): błąd użycia kończy program.
        // PO 4.6
        program_error(
            line,
            None,
            format!("DRUKUJ: błędne parametry ({e:?}), 07 §2.5"),
        )
    };
    match a {
        [a1] => match x {
            Value::Int(i) => Ok(fmt_int(i, Int24::from_i32(*a1).0)),
            Value::Flt(_) => Err(program_error(
                line,
                None,
                "DRUKUJ (a1): wartość musi być całkowita, a jest ułamkowa",
            )),
        },
        // Całkowite `b` sprowadzane do ułamkowego [07 §2.1, G 114].
        [a1, a2] => format_fixed(x.to_flt(), *a1, *a2).map_err(fmt_err),
        [a1, a2, a3] => format_float(x.to_flt(), *a1, *a2, *a3).map_err(fmt_err),
        _ => unreachable!("parser: 1–3 parametry"),
    }
}

/// `TEKST`: pomijane znaki nieistotne z początku i końca wiersza, wewnątrz zostają [G 123].
/// Klasa „nieistotne” wg tabeli KW6 (`kw6::class`), 07 §8.4; tabulator nie jest znakiem KW6.
pub(super) fn trim_insignificant(s: &str) -> &str {
    s.trim_matches(|c| kw6::from_char(c).map(kw6::class) == Some(kw6::CharClass::Insignificant))
}

/// `TEKST WIERSZY n`: wszystkie znaki, każdy wiersz kończy NL [G 125].
pub(super) fn put_lines_verbatim(out: &mut dyn Output, lines: &[RawLine]) {
    for l in lines {
        out.put_str(&l.text);
        out.put_str("\n");
    }
}

/// `CZYTAJ` zmiennej prostej: pierwsza liczba z wiersza, reszta pomijana; komentarz od litery
/// do `=`, `:` lub końca wiersza [07 §4.1–4.2, G 129–130]. Wiersze bez liczby pomijamy.
/// Zmienna całkowita przyjmuje tylko liczbę całkowitą, ułamkowa także całkowitą [G 129].
///
/// `BC` (błędna postać liczby) to błąd miękki jak `UW`: komunikat, wartość 0, program liczy
/// dalej [07 §5, G 387, Dodatek H]. Wartość zastępcza w G „nieokreślona”; przyjmujemy 0.
pub(crate) fn read_number(
    input: &mut dyn Input,
    line: u32,
    int_target: bool,
    octal: bool,
) -> Result<(Value, Option<HCode>), RunError> {
    let zero = if int_target {
        Value::Int(Int24::ZERO)
    } else {
        Value::Flt(Flt48::ZERO)
    };
    loop {
        let Some(text) = input.next_line() else {
            // BK (`CZYTAJ`) / NC (`CZYTAJ OKTALNIE`): koniec danych, przyczyna 62 [G 387–388].
            return Err(program_error(
                line,
                Some(if octal { HCode::Nc } else { HCode::Bk }),
                "koniec danych w CZYTAJ (przyczyna 62)",
            ));
        };
        let mut rest = text.trim_start();
        // Komentarze (litera … do `=` lub `:`) przed liczbą.
        while rest.starts_with(|c: char| c.is_alphabetic()) {
            match rest.find(['=', ':']) {
                Some(p) => rest = rest[p + 1..].trim_start(),
                None => {
                    rest = "";
                    break;
                }
            }
        }
        if rest.is_empty() {
            continue;
        }
        let mut words = rest.split_whitespace();
        let mut tok = words.next().unwrap_or("").to_string();
        // Dane oktalne: liczba kończąca się kropką ciągnie się dalej [07 §4.5].
        while octal && tok.ends_with('.') {
            match words.next() {
                Some(w) => tok.push_str(w),
                None => break,
            }
        }
        if octal {
            let mut soft = None;
            return Ok(match parse_octal_value(&tok, int_target, &mut soft) {
                Ok(v) => (v, soft),
                Err(code) => (zero, Some(code)),
            });
        }
        let parsed = parse_data_number(&tok).and_then(|n| match (int_target, n) {
            (true, n) => n.to_int().map(Value::Int),
            (false, DataNumber::Int(i)) => Ok(Value::Flt(Flt48::from_int24(i))),
            (false, DataNumber::Flt(f)) => Ok(Value::Flt(f)),
        });
        return Ok(match parsed {
            Ok(v) => (v, None),
            Err(e) => (zero, Some(e.code())),
        });
    }
}
