//! Model pamięci interpretera: bloki, tablice, `STRUKTURA` (docs/sako/06, docs/interpreter.md §3.4).
//!
//! Pamięć to płaska tablica słów 24-bitowych (adres = indeks słowa): całkowita zajmuje 1 słowo,
//! ułamkowa 2 kolejne [06 §6.1, §10.1 p. 1]. Dzięki temu działają aliasy z G 70
//! (`K(4)` niszczy `J(0)`, `L(2,2)` ≡ `K(2)`). Zmienne proste żyją osobno (`Interp::vars`):
//! ich adresy nie są określone przez źródła [06 §6.4, P5]; wyjątkiem jest nazwa bloku użyta
//! bez indeksów, która oznacza element zerowy [06 §3.7, G 38].

use super::*;
use crate::num::decimal::DataError;

/// Co robić z dostępem do słowa poza całą pamięcią programu (poza wszystkimi blokami).
/// G nie sprawdza zakresów w ogóle [G 70, 06 §3.8], ale w modelu płaskim adres poza pulą nie ma
/// odpowiednika w pamięci; 06 §10.2 zaleca błąd interpretera („nielegalny rozkaz”, przyczyna 511).
// Polityka własna (06 §10.2, bez numeru PO): `true` = błąd, `false` = odczyt 0, zapis pomijany.
pub const OUT_OF_POOL_IS_ERROR: bool = true;

/// Górna granica rozmiaru pola bloków i tablic w słowach (błąd translacji 21 [G 379]).
// PO 7 (P7): granicy źródła nie podają; 4 Mi słów chroni tylko przed wyczerpaniem pamięci hosta.
pub const MAX_POOL_WORDS: usize = 1 << 22;

/// `IL` (liczba danych bloku ≠ rozmiar) kończy program. G 388 pisze „po sygnalizacji liczy dalej”,
/// ale dane za blokiem trafiłyby w obcą pamięć; pliki testów książkowych (G 132–133) oczekują błędu.
// Polityka własna: `false` = błąd miękki (`SoftError`), blok bez zmian, program liczy dalej.
pub const IL_IS_FATAL: bool = true;

/// Zadeklarowany blok lub tablica.
pub(super) struct BlockDecl {
    pub int: bool,
    /// Wymiary z `BLOK`/`TABLICA` (zakres + 1) [06 §3.2].
    pub dims: Vec<usize>,
    /// Adres pierwszego słowa elementu zerowego.
    pub base: usize,
}

/// Wynik przydziału pamięci.
pub(super) struct Layout {
    pub blocks: HashMap<String, BlockDecl>,
    pub mem: Vec<u32>,
    /// Klucz bloku → indeksy zdań `STRUKTURA` w kolejności tekstu [06 §5.4].
    pub struct_stmts: HashMap<String, Vec<usize>>,
}

fn err_tr(line: u32, code: u32, msg: &str) -> RunError {
    program_error(line, None, format!("błąd translacji {code}: {msg}"))
}

/// Zakres z `BLOK`/`TABLICA`: stałe wyrażenie całkowite z `+`, `-`, `◊` [G 66, 06 §3.4].
fn const_range(e: &Expr, line: u32) -> Result<usize, RunError> {
    let bad = || {
        err_tr(
            line,
            27,
            "błędny zakres bloku lub tablicy (stała całkowita ≥ 0)",
        )
    };
    let mut st: Vec<i64> = Vec::new();
    for it in &e.items {
        match it {
            Item::Num(n) if n.kind == NumKind::Int => {
                st.push(n.text.parse::<i64>().map_err(|_| bad())?)
            }
            Item::Pos { .. } => {}
            Item::Neg { .. } => {
                let v = st.pop().ok_or_else(bad)?;
                st.push(-v);
            }
            Item::Bin { op, .. } => {
                let b = st.pop().ok_or_else(bad)?;
                let a = st.pop().ok_or_else(bad)?;
                st.push(
                    match op {
                        BinOp::Add => a.checked_add(b),
                        BinOp::Sub => a.checked_sub(b),
                        BinOp::Mul => a.checked_mul(b),
                        _ => None,
                    }
                    .ok_or_else(bad)?,
                );
            }
            _ => return Err(bad()),
        }
    }
    let v = st.pop().ok_or_else(bad)?;
    if v < 0 || v as u64 > MAX_POOL_WORDS as u64 {
        return Err(if v < 0 {
            bad()
        } else {
            err_tr(line, 21, "zbyt dużo miejsc zajmuje zdanie BLOK lub TABLICA")
        });
    }
    Ok(v as usize)
}

/// Element danych: liczba (tekst) albo gwiazdka kończąca blok.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum DataTok {
    Num(String),
    Star,
}

/// Rozbija wiersz danych na liczby i gwiazdkę. Komentarz zaczyna się od litery i kończy na `=`,
/// `:` lub końcu wiersza [G 73, 130; 07 §4.2]. `lenient_sign`: osobny znak `+`/`-` przed liczbą
/// łączy się z nią (druk `+ 4.2` w G 74, 06 §4.3); w `CZYTAJ` spacja po znaku jest błędem [G 130].
pub(super) fn scan_data_line(line: &str, lenient_sign: bool) -> Vec<DataTok> {
    let mut out = Vec::new();
    let mut rest = line;
    let mut sign: Option<&str> = None;
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        if rest.starts_with(|c: char| c.is_alphabetic()) {
            match rest.find(['=', ':']) {
                Some(p) => {
                    rest = &rest[p + 1..];
                    continue;
                }
                None => break,
            }
        }
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let tok = &rest[..end];
        rest = &rest[end..];
        if tok == "*" {
            out.push(DataTok::Star);
        } else if lenient_sign && (tok == "+" || tok == "-") {
            sign = Some(tok);
        } else {
            match sign.take() {
                Some(s) if tok.starts_with(|c: char| c.is_ascii_digit() || c == '.') => {
                    out.push(DataTok::Num(format!("{s}{tok}")))
                }
                Some(s) => {
                    out.push(DataTok::Num(s.to_string()));
                    out.push(DataTok::Num(tok.to_string()));
                }
                None => out.push(DataTok::Num(tok.to_string())),
            }
        }
    }
    if let Some(s) = sign {
        out.push(DataTok::Num(s.to_string()));
    }
    out
}

/// Słowa pamięci z danych zdania `TABLICA`: dokładnie `size` liczb i wiersz `*` [G 72–74].
fn table_words(data: &[RawLine], int: bool, size: usize, line: u32) -> Result<Vec<u32>, RunError> {
    let mut nums: Vec<String> = Vec::new();
    let mut closed = false;
    'lines: for l in data {
        for t in scan_data_line(&l.text, true) {
            match t {
                DataTok::Star => {
                    closed = true;
                    break 'lines;
                }
                DataTok::Num(s) => nums.push(s),
            }
        }
    }
    if !closed {
        return Err(err_tr(line, 11, "w zdaniu TABLICA brak wiersza z gwiazdką"));
    }
    if nums.len() != size {
        return Err(err_tr(
            line,
            28,
            &format!(
                "liczba danych TABLICY ({}) różna od zadeklarowanej ({size})",
                nums.len()
            ),
        ));
    }
    let mut words = Vec::with_capacity(size * 2);
    for t in &nums {
        match parse_data_number(t) {
            Ok(DataNumber::Int(i)) if int => words.push(i.to_word()),
            Ok(DataNumber::Int(i)) => {
                let (a, b) = Flt48::from_int24(i).to_words();
                words.extend([a, b]);
            }
            Ok(DataNumber::Flt(_)) if int => {
                return Err(err_tr(
                    line,
                    36,
                    "w tablicy typu całkowitego wystąpiła stała ułamkowa",
                ))
            }
            Ok(DataNumber::Flt(f)) => {
                let (a, b) = f.to_words();
                words.extend([a, b]);
            }
            Err(DataError::Bc) => {
                return Err(err_tr(line, 4, &format!("niepoprawna liczba „{t}”")))
            }
        }
    }
    Ok(words)
}

struct Entry {
    key: String,
    int: bool,
    dims: Vec<usize>,
    words: usize,
    data: Option<Vec<u32>>,
}

/// Przydział pamięci w kolejności tekstu [06 §6.3, G 68–70]: stos malejący, pierwszy
/// zadeklarowany blok leży najwyżej. Tablice (`TABLICA`) mają osobny obszar ponad blokami:
/// „nie zajmują spójnego obszaru” z polem bloków [G 73, 06 §4.2]. Sprawdza też `STRUKTURA`
/// przed deklaracją bloku [G 82].
pub(super) fn layout(prog: &Program, declared: &HashSet<String>) -> Result<Layout, RunError> {
    let mut blocks_e: Vec<Entry> = Vec::new();
    let mut tables_e: Vec<Entry> = Vec::new();
    let mut known: HashSet<String> = HashSet::new();
    let mut struct_stmts: HashMap<String, Vec<usize>> = HashMap::new();
    let make = |name: &Name, dims: &[Expr], line: u32| -> Result<Entry, RunError> {
        let d: Vec<usize> = dims
            .iter()
            .map(|e| const_range(e, line).map(|r| r + 1))
            .collect::<Result<_, _>>()?;
        let key = key4(name);
        let int = declared.contains(&key);
        let elems = d.iter().try_fold(1usize, |a, &x| a.checked_mul(x));
        let words = elems
            .and_then(|e| e.checked_mul(if int { 1 } else { 2 }))
            .filter(|&w| w <= MAX_POOL_WORDS)
            .ok_or_else(|| err_tr(line, 21, "zbyt dużo miejsc zajmuje zdanie BLOK lub TABLICA"))?;
        Ok(Entry {
            key,
            int,
            dims: d,
            words,
            data: None,
        })
    };
    for (i, s) in prog.sentences.iter().enumerate() {
        match &s.node {
            Stmt::Blok { dims, names } => {
                for n in names {
                    let e = make(n, dims, s.line)?;
                    known.insert(e.key.clone());
                    blocks_e.push(e);
                }
            }
            Stmt::Tablica { dims, name, data } => {
                let mut e = make(name, dims, s.line)?;
                let size: usize = e.dims.iter().product();
                e.data = Some(table_words(data, e.int, size, s.line)?);
                known.insert(e.key.clone());
                tables_e.push(e);
            }
            Stmt::Struktura { names, .. } => {
                for n in names {
                    let k = key4(n);
                    if !known.contains(&k) {
                        return Err(err_tr(
                            s.line,
                            33,
                            &format!("STRUKTURA {n}: blok niezadeklarowany (wcześniej)"),
                        ));
                    }
                    struct_stmts.entry(k).or_default().push(i);
                }
            }
            _ => {}
        }
    }
    let total_b: usize = blocks_e.iter().map(|e| e.words).sum();
    let total: usize = total_b + tables_e.iter().map(|e| e.words).sum::<usize>();
    if total > MAX_POOL_WORDS {
        return Err(err_tr(0, 21, "zbyt dużo miejsc zajmują bloki i tablice"));
    }
    let mut mem = vec![0u32; total];
    let mut blocks = HashMap::new();
    let (zw1, zw2) = Flt48::ZERO.to_words();
    for (list, top) in [(blocks_e, total_b), (tables_e, total)] {
        let mut cum = 0;
        for e in list {
            cum += e.words;
            let base = top - cum;
            match &e.data {
                Some(w) => mem[base..base + w.len()].copy_from_slice(w),
                // Pamięć niezainicjowana: zero kanoniczne [06 §10.1 p. 4, P1.5.1].
                None if !e.int => {
                    for k in 0..e.words / 2 {
                        mem[base + 2 * k] = zw1;
                        mem[base + 2 * k + 1] = zw2;
                    }
                }
                None => {}
            }
            blocks.insert(
                e.key,
                BlockDecl {
                    int: e.int,
                    dims: e.dims,
                    base,
                },
            );
        }
    }
    Ok(Layout {
        blocks,
        mem,
        struct_stmts,
    })
}

impl Interp<'_> {
    /// Wymiary bloku obowiązujące w bieżącym zdaniu: ostatnie *wykonane* zdanie `STRUKTURA`
    /// tekstowo poprzedzające zdanie, inaczej wymiary z `BLOK` [G 82–83, 06 §5.4].
    pub(super) fn dims_of(&self, key: &str) -> &[usize] {
        if let Some(list) = self.struct_stmts.get(key) {
            if let Some(&idx) = list.iter().rev().find(|&&i| i < self.cur) {
                if let Some(d) = self.struct_dims.get(&idx).and_then(|m| m.get(key)) {
                    return d;
                }
            }
        }
        &self.blocks[key].dims
    }

    /// Adres słowa elementu `name(idx…)` wg wzoru (1) [G 37, 06 §3.6]; mniej indeksów niż
    /// wymiarów liczy się dla pierwszych `m` wymiarów, bez dopełniania zerami [G 38, P1].
    pub(super) fn elem_addr(&self, name: &Name, idx: &[i64], line: u32) -> Result<i64, RunError> {
        let key = key4(name);
        let b = &self.blocks[&key];
        let dims = self.dims_of(&key);
        if idx.len() > dims.len() {
            return Err(err_tr(
                line,
                24,
                &format!("niewłaściwa ilość indeksów zmiennej {name}"),
            ));
        }
        let mut pos: i64 = 0;
        for (k, &i) in idx.iter().enumerate() {
            pos = if k == 0 {
                i
            } else {
                pos.wrapping_mul(dims[k] as i64).wrapping_add(i)
            };
        }
        let w = if b.int { 1 } else { 2 };
        Ok((b.base as i64).wrapping_add(pos.wrapping_mul(w)))
    }

    fn out_of_pool(&self, line: u32) -> Result<(), RunError> {
        if OUT_OF_POOL_IS_ERROR {
            Err(program_error(
                line,
                None,
                "dostęp poza pamięć programu (nielegalny rozkaz, przyczyna 511; G 70, 396)",
            ))
        } else {
            Ok(())
        }
    }

    fn in_pool(&self, addr: i64, w: usize) -> bool {
        addr >= 0 && (addr as u64) + w as u64 <= self.mem.len() as u64
    }

    pub(super) fn load(&self, addr: i64, int: bool, line: u32) -> Result<Value, RunError> {
        let w = if int { 1 } else { 2 };
        if !self.in_pool(addr, w) {
            self.out_of_pool(line)?;
            return Ok(if int {
                Value::Int(Int24::ZERO)
            } else {
                Value::Flt(Flt48::ZERO)
            });
        }
        let a = addr as usize;
        Ok(if int {
            Value::Int(Int24::from_word(self.mem[a]))
        } else {
            Value::Flt(Flt48::from_words(self.mem[a], self.mem[a + 1]))
        })
    }

    /// Zapis wartości już sprowadzonej do typu bloku.
    pub(super) fn store(&mut self, addr: i64, v: Value, line: u32) -> Result<(), RunError> {
        let w = if matches!(v, Value::Int(_)) { 1 } else { 2 };
        if !self.in_pool(addr, w) {
            return self.out_of_pool(line);
        }
        let a = addr as usize;
        match v {
            Value::Int(i) => self.mem[a] = i.to_word(),
            Value::Flt(f) => {
                let (w1, w2) = f.to_words();
                self.mem[a] = w1;
                self.mem[a + 1] = w2;
            }
        }
        Ok(())
    }

    pub(super) fn int_indices(&self, vals: &[Value], line: u32) -> Result<Vec<i64>, RunError> {
        vals.iter()
            .map(|v| match v {
                Value::Int(i) => Ok(i64::from(i.to_i32())),
                // Błąd translacji 30 wykrywa analiza statyczna; to zabezpieczenie.
                Value::Flt(_) => Err(err_tr(line, 30, "indeks ułamkowy")),
            })
            .collect()
    }

    pub(super) fn eval_indices(&mut self, es: &[Expr], line: u32) -> Result<Vec<i64>, RunError> {
        let mut v = Vec::with_capacity(es.len());
        for e in es {
            v.push(i64::from(self.eval_int(e, line, "indeks")?.to_i32()));
        }
        Ok(v)
    }

    pub(super) fn read_elem(&self, name: &Name, idx: &[i64], line: u32) -> Result<Value, RunError> {
        let a = self.elem_addr(name, idx, line)?;
        self.load(a, self.blocks[&key4(name)].int, line)
    }

    pub(super) fn write_elem(
        &mut self,
        name: &Name,
        idx: &[i64],
        v: Value,
        line: u32,
    ) -> Result<(), RunError> {
        let a = self.elem_addr(name, idx, line)?;
        let v = self.convert(self.blocks[&key4(name)].int, v);
        self.store(a, v, line)
    }

    /// `ELM(A)` i `ADR(A)` dla nazwy bloku [G 308–309, 06 §3.9]; `None` = nie ta postać.
    pub(super) fn elm_adr(&self, func: &str, n: &Name) -> Option<Value> {
        let k = key4(n);
        let v = match (self.blocks.get(&k), func) {
            (Some(_), "ELM") => self.dims_of(&k).iter().product::<usize>() as i64,
            (Some(b), "ADR") => b.base as i64,
            (None, "ELM") => 1,
            _ => return None,
        };
        Some(Value::Int(self.overflow_free(v)))
    }

    fn overflow_free(&self, v: i64) -> Int24 {
        Int24::from_i64(v).0
    }

    /// Zdanie przypisujące wielokrotne `A(l1,=i2,…) = w` [G 99–102, 05 §2.2]: zmienne
    /// kontrolujące biegną od zakresu do 0, ostatnia najszybciej, po zakończeniu mają 0;
    /// zwykłe indeksy liczone raz przed pętlami.
    pub(super) fn assign_multi(
        &mut self,
        name: &Name,
        indices: &[MultiIndex],
        value: &Expr,
        line: u32,
    ) -> Result<(), RunError> {
        let key = key4(name);
        if !self.blocks.contains_key(&key) {
            return Err(unsupported(line, "przypisanie wielokrotne: nie blok"));
        }
        let dims = self.dims_of(&key).to_vec();
        if indices.len() > dims.len() {
            return Err(err_tr(
                line,
                24,
                &format!("niewłaściwa ilość indeksów zmiennej {name}"),
            ));
        }
        let mut idx: Vec<i64> = Vec::new();
        let mut ctrl: Vec<(usize, &Name)> = Vec::new();
        for (p, m) in indices.iter().enumerate() {
            match m {
                MultiIndex::Expr(e) => {
                    idx.push(i64::from(self.eval_int(e, line, "indeks")?.to_i32()))
                }
                MultiIndex::Control(n) => {
                    idx.push(0);
                    ctrl.push((p, n));
                }
            }
        }
        let mut cnt: Vec<i64> = ctrl.iter().map(|&(p, _)| dims[p] as i64 - 1).collect();
        loop {
            for (&(p, n), &c) in ctrl.iter().zip(&cnt) {
                idx[p] = c;
                self.vars.insert(key4(n), Value::Int(Int24::from_i64(c).0));
            }
            let v = self.eval(value, line)?;
            self.write_elem(name, &idx, v, line)?;
            let mut k = cnt.len();
            loop {
                if k == 0 {
                    return Ok(());
                }
                k -= 1;
                if cnt[k] > 0 {
                    cnt[k] -= 1;
                    break;
                }
                cnt[k] = dims[ctrl[k].0] as i64 - 1;
            }
        }
    }

    /// `STRUKTURA (w1,…) : nazwy` w zdaniu `pc` [G 79–82, 06 §5].
    pub(super) fn exec_struktura(
        &mut self,
        pc: usize,
        dims: &[Expr],
        names: &[Name],
        line: u32,
    ) -> Result<(), RunError> {
        let mut d = Vec::with_capacity(dims.len());
        for e in dims {
            let v = self.eval_int(e, line, "zakres STRUKTURA")?.to_i32();
            if v < 0 {
                return Err(program_error(
                    line,
                    None,
                    format!("STRUKTURA: ujemny zakres {v}"),
                ));
            }
            d.push(v as usize + 1);
        }
        let elems = d.iter().try_fold(1usize, |a, &x| a.checked_mul(x));
        for n in names {
            let k = key4(n);
            let b = &self.blocks[&k];
            let words = elems.and_then(|e| e.checked_mul(if b.int { 1 } else { 2 }));
            // Nowy rozmiar nie może wyjść poza pole [G 82, 06 §5.5].
            if words.is_none_or(|w| b.base + w > self.mem.len()) {
                return Err(program_error(
                    line,
                    None,
                    format!("STRUKTURA {n}: obszar przekracza pole bloków (G 82)"),
                ));
            }
            self.struct_dims.entry(pc).or_default().insert(k, d.clone());
        }
        Ok(())
    }

    /// `CZYTAJ : *A`: liczby do wiersza z `*`, dokładnie tyle co elementów [G 129–132, 07 §4.1–4.2].
    pub(super) fn read_block(
        &mut self,
        input: &mut dyn Input,
        name: &Name,
        line: u32,
    ) -> Result<(), RunError> {
        let key = key4(name);
        let int = self.blocks[&key].int;
        let size: usize = self.dims_of(&key).iter().product();
        let mut nums: Vec<String> = Vec::new();
        'read: loop {
            let Some(text) = input.next_line() else {
                return Err(program_error(
                    line,
                    Some("BK"),
                    "koniec danych w CZYTAJ (przyczyna 62)",
                ));
            };
            for t in scan_data_line(&text, false) {
                match t {
                    DataTok::Star => break 'read,
                    DataTok::Num(s) => nums.push(s),
                }
            }
        }
        if nums.len() != size {
            let msg = format!(
                "IL: liczba danych bloku {name} ({}) różna od rozmiaru ({size})",
                nums.len()
            );
            if IL_IS_FATAL {
                return Err(program_error(line, Some("IL"), msg));
            }
            self.soft_errors.push(SoftError { code: "IL", line });
            return Ok(());
        }
        let b = &self.blocks[&key];
        let base = b.base as i64;
        for (k, t) in nums.iter().enumerate() {
            let parsed = parse_data_number(t).and_then(|n| {
                if int {
                    n.to_int().map(Value::Int)
                } else {
                    Ok(Value::Flt(n.to_flt()))
                }
            });
            // `BC` w elemencie bloku: błąd miękki, element dostaje 0 [G 387, 07 §5].
            let v = parsed.unwrap_or_else(|e| {
                self.soft_errors.push(SoftError {
                    code: e.code(),
                    line,
                });
                if int {
                    Value::Int(Int24::ZERO)
                } else {
                    Value::Flt(Flt48::ZERO)
                }
            });
            self.store(base + (k as i64) * if int { 1 } else { 2 }, v, line)?;
        }
        Ok(())
    }
}
