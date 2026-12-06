//! Bęben: `PISZ NA BEBEN OD a : lista` i `CZYTAJ Z BEBNA OD a : lista` (docs/sako/09 §1, G 152–156).
//!
//! Bęben to jeden logiczny ciąg słów krótkich (24 bity) numerowanych od 0 [09 §1.1]. Zmienna
//! całkowita zajmuje 1 słowo, ułamkowa 2, blok tyle słów, ile w pamięci operacyjnej [G 153].
//! Każda pozycja listy ma osobny dostęp, ale kolejne leżą bezpośrednio jedna za drugą, więc
//! zapis blokiem i odczyt zmiennymi (albo przez inną `STRUKTURA`) daje te same słowa [G 154, 156].
//! Bęben trwa między rozdziałami i między kolejnymi wykonaniami `PROGRAM` [09 §1.7].

use super::*;

/// Domyślna pojemność bębna w słowach: `40k` (docs/interpreter.md §3.6, JL pokazują
/// `BEB = 42384`). Zmienia ją [`Interp::set_drum_size`] (CLI: `-b`, `beben=` w `sako.ini`).
pub const DEFAULT_DRUM_WORDS: usize = 40 * 1024;

/// Największa pojemność bębna w słowach: adresy bębna to Int24 (≤ 8 388 607), więc więcej jest
/// bezużyteczne, a większa wartość z opcji `-b` kończyłaby się przerwaniem procesu (brak pamięci).
pub const MAX_DRUM_WORDS: usize = 1 << 23;

/// Adres bębnowy poza pojemnością (lub ujemny): źródła milczą, w Dodatku H nie ma kodu [09 §1.5].
// PO 7.4: `true` = błąd wykonania własny (zalecenie 09 hints pkt 2); `false` = zapis pomijany,
// odczyt daje zera („przypadkowa zawartość”), bez sygnalizacji jak w oryginale.
pub const DRUM_OUT_OF_RANGE_IS_ERROR: bool = true;

impl Interp<'_> {
    /// Ustawia pojemność bębna w słowach; zachowuje dotychczasową zawartość (ucina nadwyżkę,
    /// dopełnia zerami). Zdanie `BEBEN : k` czołówki, `WYMAGANY BEBEN`, opcja `-b` [10 §2.2].
    pub fn set_drum_size(&mut self, words: usize) {
        self.drum.resize(words.min(MAX_DRUM_WORDS), 0);
    }

    /// Wpisuje początkowe słowa bębna od adresu 0 (słowa 24-bitowe; nadwyżka ponad pojemność
    /// jest ucinana, reszta bębna zostaje bez zmian) [docs/interpreter.md §4.5].
    pub fn set_drum_contents(&mut self, words: &[u32]) {
        let n = words.len().min(self.drum.len());
        for (d, w) in self.drum.iter_mut().zip(&words[..n]) {
            *d = w & 0xFF_FFFF;
        }
    }

    /// Zawartość bębna (słowa 24-bitowe), np. do zapisu w pliku po zakończeniu programu.
    pub fn drum(&self) -> &[u32] {
        &self.drum
    }

    fn drum_addr(&mut self, io: &mut Io<'_>, e: &Expr, line: u32) -> Result<i64, RunError> {
        Ok(i64::from(
            self.eval_int(io, e, line, "adres bębnowy")?.to_i32(),
        ))
    }

    /// Sprawdza zakres `a .. a+n` i zwraca początek jako indeks, albo `None` przy polityce
    /// ignorowania [`DRUM_OUT_OF_RANGE_IS_ERROR`].
    fn drum_span(&self, a: i64, n: usize, line: u32, op: &str) -> Result<Option<usize>, RunError> {
        if a >= 0 && (a as u64) + n as u64 <= self.drum.len() as u64 {
            return Ok(Some(a as usize));
        }
        if DRUM_OUT_OF_RANGE_IS_ERROR {
            Err(program_error(
                line,
                None,
                format!(
                    "{op}: adres bębnowy {a}..{} poza pojemnością 0..{} (oryginał nie sygnalizował; PO 7.4, 09 §1.5)",
                    a + n as i64,
                    self.drum.len()
                ),
            ))
        } else {
            Ok(None)
        }
    }

    /// Słowa pozycji listy: zmienna prosta (nazwa bloku bez `*` to element 0 [G 153]),
    /// element bloku albo cały blok. Zmienna bez wartości daje zera („wartość przypadkowa”,
    /// bez sygnalizacji [G 153–154]).
    pub(super) fn drum_item_words(
        &mut self,
        io: &mut Io<'_>,
        it: &ReadItem,
        line: u32,
    ) -> Result<Vec<u32>, RunError> {
        let words_of = |v: Value| -> Vec<u32> {
            match v {
                Value::Int(i) => vec![i.to_word()],
                Value::Flt(f) => {
                    let (a, b) = f.to_words();
                    vec![a, b]
                }
            }
        };
        Ok(match it {
            ReadItem::Var(LValue::Var(name)) => {
                if self.ctx.blocks.contains_key(key4(name)) {
                    words_of(self.read_elem(name, &[], line)?)
                } else {
                    match self.ctx.vars.get(key4(name)) {
                        Some(v) => words_of(*v),
                        None if self.is_int_name(name) => vec![0],
                        None => {
                            let (a, b) = Flt48::ZERO.to_words();
                            vec![a, b]
                        }
                    }
                }
            }
            ReadItem::Var(LValue::Elem { name, indices }) => {
                let idx = self.eval_indices(io, indices, line)?;
                words_of(self.read_elem(name, &idx, line)?)
            }
            ReadItem::Block(name) => {
                let key = key4s(name);
                let b = &self.ctx.blocks[&key];
                let size: usize = self.dims_of(&key).iter().product();
                let (base, n) = (b.base, size * if b.int { 1 } else { 2 });
                if base + n > self.mem.len() {
                    self.out_of_pool_error(line)?;
                    vec![0; n]
                } else {
                    self.mem[base..base + n].to_vec()
                }
            }
        })
    }

    /// `PISZ NA BEBEN OD a : lista` [G 152–154].
    pub(super) fn exec_pisz_na_beben(
        &mut self,
        io: &mut Io<'_>,
        addr: &Expr,
        items: &[ReadItem],
        line: u32,
    ) -> Result<(), RunError> {
        let mut a = self.drum_addr(io, addr, line)?;
        for it in items {
            let words = self.drum_item_words(io, it, line)?;
            if let Some(at) = self.drum_span(a, words.len(), line, "PISZ NA BEBEN")? {
                self.drum[at..at + words.len()].copy_from_slice(&words);
            }
            a += words.len() as i64;
        }
        Ok(())
    }

    /// `CZYTAJ Z BEBNA OD a : lista` [G 155–156]: typ i rozmiar z deklaracji celu.
    pub(super) fn exec_czytaj_z_bebna(
        &mut self,
        io: &mut Io<'_>,
        addr: &Expr,
        items: &[ReadItem],
        line: u32,
    ) -> Result<(), RunError> {
        let mut a = self.drum_addr(io, addr, line)?;
        for it in items {
            match it {
                ReadItem::Var(l) => {
                    let (name, idx) = match l {
                        LValue::Var(n) => (n, Vec::new()),
                        LValue::Elem { name, indices } => {
                            (name, self.eval_indices(io, indices, line)?)
                        }
                    };
                    let int = self.is_int_name(name);
                    let n = if int { 1 } else { 2 };
                    let w = self
                        .drum_span(a, n, line, "CZYTAJ Z BEBNA")?
                        .map(|at| (self.drum[at], self.drum.get(at + 1).copied().unwrap_or(0)));
                    let (w1, w2) = w.unwrap_or((0, 0));
                    let v = if int {
                        Value::Int(Int24::from_word(w1))
                    } else {
                        Value::Flt(Flt48::from_words(w1, w2))
                    };
                    if self.ctx.blocks.contains_key(key4(name)) {
                        self.write_elem(name, &idx, v, line)?;
                    } else {
                        self.ctx.vars.insert(key4s(name), v);
                    }
                    a += n as i64;
                }
                ReadItem::Block(name) => {
                    let key = key4s(name);
                    let b = &self.ctx.blocks[&key];
                    let size: usize = self.dims_of(&key).iter().product();
                    let (base, n) = (b.base, size * if b.int { 1 } else { 2 });
                    if base + n > self.mem.len() {
                        self.out_of_pool_error(line)?;
                    } else if let Some(at) = self.drum_span(a, n, line, "CZYTAJ Z BEBNA")? {
                        self.mem[base..base + n].copy_from_slice(&self.drum[at..at + n]);
                    }
                    a += n as i64;
                }
            }
        }
        Ok(())
    }
}
