//! Model pamięci interpretera: bloki, tablice, `STRUKTURA` (docs/sako/06, docs/interpreter.md §3.4).
//!
//! Pamięć to płaska tablica słów 24-bitowych (adres = indeks słowa): całkowita zajmuje 1 słowo,
//! ułamkowa 2 kolejne [06 §6.1, §10.1 p. 1]. Dzięki temu działają aliasy z G 70
//! (`K(4)` niszczy `J(0)`, `L(2,2)` ≡ `K(2)`). Zmienne proste żyją osobno (`Interp::vars`):
//! ich adresy nie są określone przez źródła [06 §6.4, P5]; wyjątkiem jest nazwa bloku użyta
//! bez indeksów, która oznacza element zerowy [06 §3.7, G 38].

use super::*;
use crate::num::decimal::DataError;
use crate::num::octal::{parse_octal, parse_octal_lenient, OctError, OctWord};

/// Kontekst pętli przypisania wielokrotnego: nazwa bloku, zakresy, zmienne kontrolujące,
/// wyrażenia indeksowe (głębokość, pozycja, wyrażenie) i prawa strona.
type MultiCtx<'a> = (
    &'a Name,
    &'a [usize],
    &'a [(usize, &'a Name)],
    &'a [(usize, usize, &'a Expr)],
    &'a Expr,
);

/// Co robić z dostępem do słowa poza całą pamięcią programu (poza wszystkimi blokami).
/// G nie sprawdza zakresów w ogóle [G 70, 06 §3.8], ale w modelu płaskim adres poza pulą nie ma
/// odpowiednika w pamięci; 06 §10.2 zaleca błąd interpretera („nielegalny rozkaz”, przyczyna 511).
// Polityka własna (06 §10.2, bez numeru PO): `true` = błąd, `false` = odczyt 0, zapis pomijany.
pub const OUT_OF_POOL_IS_ERROR: bool = true;

/// Górna granica rozmiaru pola bloków i tablic w słowach (błąd translacji 21 [G 379]).
// PO 7 (P7): granicy źródła nie podają; 4 Mi słów chroni tylko przed wyczerpaniem pamięci hosta.
pub const MAX_POOL_WORDS: usize = 1 << 22;

/// `IL` (liczba danych bloku ≠ rozmiar): G 388 pisze „po sygnalizacji liczy dalej” [07 §5], więc
/// domyślnie błąd miękki (`SoftError`): blok bez zmian, program liczy dalej. `true` = kończy program
/// (zbyt wiele danych w oryginale wchodziłoby w obcą pamięć).
// Polityka własna (bez numeru PO).
pub const IL_IS_FATAL: bool = false;

/// Zadeklarowany blok lub tablica.
#[derive(Clone)]
pub(super) struct BlockDecl {
    pub int: bool,
    /// Wymiary z `BLOK`/`TABLICA` (zakres + 1) [06 §3.2].
    pub dims: Vec<usize>,
    /// Adres pierwszego słowa elementu zerowego.
    pub base: usize,
}

fn err_tr(line: u32, code: u32, msg: &str) -> RunError {
    translator_error(line, code, msg)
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
fn table_words(
    data: &[RawLine],
    int: bool,
    size: usize,
    line: u32,
    octal: bool,
) -> Result<Vec<u32>, RunError> {
    let mut nums: Vec<String> = Vec::new();
    let mut closed = false;
    'lines: for l in data {
        let toks = scan_data_line(&l.text, !octal);
        let toks = if octal { join_dots(toks) } else { toks };
        for t in toks {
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
        if octal {
            push_octal_words(&mut words, t, int, line)?;
            continue;
        }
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

/// Liczba oktalna z danych `TABLICA OKTALNA` jako słowa pamięci: całkowita tylko krótka,
/// ułamkowa długa albo krótka dopełniona zerami z prawej [G 76–78, 03 §4.1].
fn push_octal_words(words: &mut Vec<u32>, t: &str, int: bool, line: u32) -> Result<(), RunError> {
    match parse_octal(t) {
        Ok(OctWord::Short(w)) if int => words.push(w),
        // PO 6 (brak numeru): długa liczba w tablicy całkowitej jak „stała ułamkowa” (36).
        Ok(OctWord::Long(..)) if int => {
            return Err(err_tr(
                line,
                36,
                "w tablicy oktalnej typu całkowitego wystąpiła liczba długa",
            ))
        }
        Ok(w) => {
            let v = w.to_long();
            words.extend([(v >> 24) as u32 & 0xFF_FFFF, v as u32 & 0xFF_FFFF]);
        }
        Err(OctError::Digit) => {
            return Err(err_tr(
                line,
                9,
                &format!("liczba oktalna „{t}”: cyfra 8 lub 9 albo ponad 16 cyfr"),
            ))
        }
        Err(OctError::Malformed) => {
            return Err(err_tr(line, 4, &format!("niepoprawna liczba „{t}”")))
        }
    }
    Ok(())
}

/// Dane oktalne: liczba kończąca się kropką łączy się z następną (`11. 22. 11. 1` = `11.22.11.1`).
// 07 §4.5: spacje po kropkach w danych G 136 uznajemy za nieistotne (pytanie p. 9 tamże).
pub(super) fn join_dots(toks: Vec<DataTok>) -> Vec<DataTok> {
    let mut out: Vec<DataTok> = Vec::new();
    let mut glue = false;
    for t in toks {
        match (t, glue) {
            (DataTok::Num(s), true) => {
                if let Some(DataTok::Num(prev)) = out.last_mut() {
                    prev.push_str(&s);
                    glue = prev.ends_with('.');
                }
            }
            (DataTok::Num(s), false) => {
                glue = s.ends_with('.');
                out.push(DataTok::Num(s));
            }
            (t, _) => {
                glue = false;
                out.push(t);
            }
        }
    }
    out
}

/// Wartość z danych oktalnych dla zmiennej danego typu [07 §4.5, G 136–137]: cyfry 8 i 9
/// pomijane z błędem miękkim `ZP` [G 390]; zła postać lub liczba długa dla całkowitej: `BC`.
pub(super) fn parse_octal_value(
    t: &str,
    int: bool,
    soft: &mut Option<HCode>,
) -> Result<Value, HCode> {
    let (w, skipped) = parse_octal_lenient(t).map_err(|_| HCode::Bc)?;
    if skipped {
        *soft = Some(HCode::Zp);
    }
    Ok(match (int, w) {
        (true, OctWord::Short(w)) => Value::Int(Int24::from_word(w)),
        (true, OctWord::Long(..)) => return Err(HCode::Bc),
        (false, w) => {
            let v = w.to_long();
            Value::Flt(Flt48::from_words(
                (v >> 24) as u32 & 0xFF_FFFF,
                v as u32 & 0xFF_FFFF,
            ))
        }
    })
}

struct Entry {
    key: NameKey,
    int: bool,
    dims: Vec<usize>,
    words: usize,
    data: Option<Vec<u32>>,
}

/// Wejście przydziału pamięci dla jednej jednostki (program główny albo podprogram).
pub(super) struct UnitIn<'a> {
    /// Zakres zdań ciała jednostki `[start, end)`.
    pub start: usize,
    pub end: usize,
    pub declared: &'a HashSet<NameKey>,
    /// Klucze (4 znaki) formalnych bloków: ich `STRUKTURA` nie wymaga `BLOK` [G 79, 08 §4.3].
    pub formal_blocks: Vec<NameKey>,
}

/// Plan przydziału jednej jednostki: wpisy w kolejności tekstu.
struct UnitPlan {
    blocks_e: Vec<Entry>,
    tables_e: Vec<Entry>,
    formal: Vec<(NameKey, bool)>,
    struct_stmts: HashMap<NameKey, Vec<usize>>,
}

/// Plan przydziału rozdziału: pola bloków i tablic wszystkich jednostek rozdziału.
pub(super) struct ChapterPlan {
    units: Vec<UnitPlan>,
}

/// Zadeklarowane bloki jednostki i jej zdania `STRUKTURA`.
pub(super) struct UnitLayout {
    pub blocks: HashMap<NameKey, BlockDecl>,
    pub struct_stmts: HashMap<NameKey, Vec<usize>>,
}

/// Wynik przydziału pamięci rozdziału.
pub(super) struct ChapterLayout {
    pub units: Vec<UnitLayout>,
    /// Dane tablic do wpisania przy każdym wejściu do rozdziału: (adres, słowa) [G 215, 06 §10.3].
    pub tables: Vec<(usize, Vec<u32>)>,
    /// Bloki ułamkowe bez danych: (adres, liczba słów); niezapisane pary dostają zero kanoniczne.
    pub zero_flt: Vec<(usize, usize)>,
    /// Potrzebna długość pamięci.
    pub mem_len: usize,
}

/// Plan przydziału w kolejności tekstu [06 §6.3, G 68–70]. Sprawdza też `STRUKTURA` przed
/// deklaracją bloku [G 82]; w podprogramie formalne bloki są „znane” z nagłówka.
pub(super) fn plan_chapter(prog: &Program, units: &[UnitIn<'_>]) -> Result<ChapterPlan, RunError> {
    let mut plans = Vec::new();
    for u in units {
        let mut blocks_e: Vec<Entry> = Vec::new();
        let mut tables_e: Vec<Entry> = Vec::new();
        let mut known: HashSet<NameKey> = u.formal_blocks.iter().cloned().collect();
        let mut struct_stmts: HashMap<NameKey, Vec<usize>> = HashMap::default();
        let make = |name: &Name, dims: &[Expr], line: u32| -> Result<Entry, RunError> {
            let d: Vec<usize> = dims
                .iter()
                .map(|e| const_range(e, line).map(|r| r + 1))
                .collect::<Result<_, _>>()?;
            let key = key4(name);
            let int = u.declared.contains(&key);
            let elems = d.iter().try_fold(1usize, |a, &x| a.checked_mul(x));
            let words = elems
                .and_then(|e| e.checked_mul(if int { 1 } else { 2 }))
                .filter(|&w| w <= MAX_POOL_WORDS)
                .ok_or_else(|| {
                    err_tr(line, 21, "zbyt dużo miejsc zajmuje zdanie BLOK lub TABLICA")
                })?;
            Ok(Entry {
                key,
                int,
                dims: d,
                words,
                data: None,
            })
        };
        for (i, s) in prog.sentences.iter().enumerate().take(u.end).skip(u.start) {
            match &s.node {
                Stmt::Blok { dims, names } => {
                    for n in names {
                        let e = make(n, dims, s.line)?;
                        known.insert(e.key);
                        blocks_e.push(e);
                    }
                }
                Stmt::Tablica { dims, name, data } | Stmt::TablicaOktalna { dims, name, data } => {
                    let octal = matches!(s.node, Stmt::TablicaOktalna { .. });
                    let mut e = make(name, dims, s.line)?;
                    let size: usize = e.dims.iter().product();
                    e.data = Some(table_words(data, e.int, size, s.line, octal)?);
                    known.insert(e.key);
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
        let formal = u
            .formal_blocks
            .iter()
            .map(|k| (*k, u.declared.contains(k)))
            .collect();
        plans.push(UnitPlan {
            blocks_e,
            tables_e,
            formal,
            struct_stmts,
        });
    }
    Ok(ChapterPlan { units: plans })
}

impl ChapterPlan {
    /// Słowa bloków programu głównego: wyznaczają wspólny wierzchołek pola bloków rozdziałów
    /// („ten sam algorytm od tego samego miejsca pamięci”) [G 216, 08 §6.6].
    /// Klucze bloków i tablic jednostki `ui` (własnych i formalnych) oraz klucze formalnych.
    pub(super) fn block_keys(&self, ui: usize) -> HashSet<NameKey> {
        let u = &self.units[ui];
        u.blocks_e
            .iter()
            .chain(&u.tables_e)
            .map(|e| e.key)
            .chain(u.formal.iter().map(|(k, _)| *k))
            .collect()
    }

    pub(super) fn main_block_words(&self) -> usize {
        self.units[0].blocks_e.iter().map(|e| e.words).sum()
    }

    /// Przydział adresów. Bloki programu głównego: stos malejący od `pool_top` (pierwszy
    /// zadeklarowany najwyżej, 06 §6.3); tablice programu głównego tuż ponad `pool_top`;
    /// bloki i tablice podprogramów (własne `BLOK`, G 65 SB) dalej, rosnąco.
    ///
    /// `shift` to słowa przed polem bloków (obszar SO, kody i zmienne wstawek SAS, §3.7):
    /// wszystkie adresy leżą o `shift` wyżej, a limit [`MAX_POOL_WORDS`] liczy się bez niego.
    pub(super) fn place(self, pool_top: usize, shift: usize) -> Result<ChapterLayout, RunError> {
        let pool_top = pool_top + shift;
        let mut units = Vec::new();
        let mut tables = Vec::new();
        let mut zero_flt = Vec::new();
        let mut cursor = pool_top;
        for (ui, p) in self.units.into_iter().enumerate() {
            let mut blocks = HashMap::default();
            let tables_total: usize = p.tables_e.iter().map(|e| e.words).sum();
            let mut place_one = |e: Entry, base: usize| {
                match &e.data {
                    Some(w) => tables.push((base, w.clone())),
                    None if !e.int => zero_flt.push((base, e.words)),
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
            };
            if ui == 0 {
                let mut cum = 0;
                for e in p.blocks_e {
                    cum += e.words;
                    place_one(e, pool_top - cum);
                }
                let top = pool_top + tables_total;
                let mut cum = 0;
                for e in p.tables_e {
                    cum += e.words;
                    place_one(e, top - cum);
                }
                cursor = top;
            } else {
                for e in p.blocks_e.into_iter().chain(p.tables_e) {
                    let base = cursor;
                    cursor += e.words;
                    place_one(e, base);
                }
            }
            for (k, int) in p.formal {
                blocks.insert(
                    k,
                    BlockDecl {
                        int,
                        dims: vec![1],
                        base: 0,
                    },
                );
            }
            units.push(UnitLayout {
                blocks,
                struct_stmts: p.struct_stmts,
            });
        }
        if cursor - shift > MAX_POOL_WORDS {
            return Err(err_tr(0, 21, "zbyt dużo miejsc zajmują bloki i tablice"));
        }
        Ok(ChapterLayout {
            units,
            tables,
            zero_flt,
            mem_len: cursor,
        })
    }
}

impl Interp<'_> {
    /// Wymiary bloku obowiązujące w bieżącym zdaniu: ostatnie *wykonane* zdanie `STRUKTURA`
    /// tekstowo poprzedzające zdanie, inaczej wymiary z `BLOK` [G 82–83, 06 §5.4].
    pub(super) fn dims_of(&self, key: &NameKey) -> &[usize] {
        self.dims_of_id(
            self.ctx
                .syms
                .block(*key)
                .expect("blok sprawdzony wcześniej"),
        )
    }

    /// To samo po numerze bloku.
    pub(super) fn dims_of_id(&self, id: BlockId) -> &[usize] {
        let list = &self.ctx.struct_stmts[id as usize];
        if !list.is_empty() {
            let key = self.ctx.syms.block_key(id);
            if let Some(&idx) = list.iter().rev().find(|&&i| i < self.cur) {
                if let Some(d) = self.ctx.struct_dims.get(&idx).and_then(|m| m.get(&key)) {
                    return d;
                }
            }
        }
        &self.ctx.blocks[id as usize].dims
    }

    /// Adres słowa elementu `name(idx…)` wg wzoru (1) [G 37, 06 §3.6]; mniej indeksów niż
    /// wymiarów liczy się dla pierwszych `m` wymiarów, bez dopełniania zerami [G 38, P1].
    pub(super) fn elem_addr(&self, name: &Name, idx: &[i64], line: u32) -> Result<i64, RunError> {
        let id = self
            .ctx
            .syms
            .block(key4(name))
            .expect("blok sprawdzony wcześniej");
        self.addr_from(id, idx.len(), |k| idx[k], Some(name), line)
    }

    /// Adres elementu bloku `id` z `len` indeksów danych funkcją `get`.
    fn addr_from(
        &self,
        id: BlockId,
        len: usize,
        get: impl Fn(usize) -> i64,
        name: Option<&Name>,
        line: u32,
    ) -> Result<i64, RunError> {
        let b = &self.ctx.blocks[id as usize];
        let dims = self.dims_of_id(id);
        if len > dims.len() {
            return Err(err_tr(
                line,
                24,
                &match name {
                    Some(n) => format!("niewłaściwa ilość indeksów zmiennej {n}"),
                    None => format!(
                        "niewłaściwa ilość indeksów zmiennej {}",
                        self.ctx.syms.block_key(id)
                    ),
                },
            ));
        }
        let mut pos: i64 = 0;
        for (k, &d) in dims.iter().enumerate().take(len) {
            let i = get(k);
            pos = if k == 0 {
                i
            } else {
                pos.wrapping_mul(d as i64).wrapping_add(i)
            };
        }
        let w = if b.int { 1 } else { 2 };
        Ok((b.base as i64).wrapping_add(pos.wrapping_mul(w)))
    }

    /// Adres elementu z indeksów-wartości; ułamkowy indeks to błąd 30 (zabezpieczenie, analiza
    /// statyczna wykrywa go wcześniej).
    pub(super) fn addr_vals(
        &self,
        id: BlockId,
        vals: &[Value],
        name: Option<&Name>,
        line: u32,
    ) -> Result<i64, RunError> {
        if vals.iter().any(|v| matches!(v, Value::Flt(_))) {
            return Err(err_tr(line, 30, "indeks ułamkowy"));
        }
        self.addr_from(
            id,
            vals.len(),
            |k| match vals[k] {
                Value::Int(i) => i64::from(i.to_i32()),
                Value::Flt(_) => unreachable!(),
            },
            name,
            line,
        )
    }

    /// Odczyt elementu bloku po numerze, indeksy jako wartości ze stosu.
    pub(super) fn read_elem_vals(
        &self,
        id: BlockId,
        vals: &[Value],
        name: &Name,
        line: u32,
    ) -> Result<Value, RunError> {
        let a = self.addr_vals(id, vals, Some(name), line)?;
        self.load(a, self.ctx.blocks[id as usize].int, line)
    }

    /// Zapis elementu zerowego/indeksowanego po numerze bloku (typ wartości zamieniany na typ bloku).
    pub(super) fn write_elem_vals(
        &mut self,
        id: BlockId,
        vals: &[Value],
        name: Option<&Name>,
        v: Value,
        line: u32,
    ) -> Result<(), RunError> {
        let a = self.addr_vals(id, vals, name, line)?;
        let v = self.convert(self.ctx.blocks[id as usize].int, v);
        self.store(a, v, line)
    }

    pub(super) fn out_of_pool_error(&self, line: u32) -> Result<(), RunError> {
        self.out_of_pool(line)
    }

    fn out_of_pool(&self, line: u32) -> Result<(), RunError> {
        if OUT_OF_POOL_IS_ERROR {
            let mut e = program_error(
                line,
                None,
                "dostęp poza pamięć programu (nielegalny rozkaz, przyczyna 511; G 70, 396)",
            );
            e.cause = Some(DEFAULT_ERROR_CAUSE);
            Err(e)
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

    pub(super) fn eval_indices(
        &mut self,
        io: &mut Io<'_>,
        es: &[Expr],
        line: u32,
    ) -> Result<Vec<i64>, RunError> {
        let mut v = Vec::with_capacity(es.len());
        for e in es {
            v.push(i64::from(self.eval_int(io, e, line, "indeks")?.to_i32()));
        }
        Ok(v)
    }

    pub(super) fn read_elem(&self, name: &Name, idx: &[i64], line: u32) -> Result<Value, RunError> {
        let a = self.elem_addr(name, idx, line)?;
        self.load(a, self.ctx.blk(key4(name)).int, line)
    }

    pub(super) fn write_elem(
        &mut self,
        name: &Name,
        idx: &[i64],
        v: Value,
        line: u32,
    ) -> Result<(), RunError> {
        let a = self.elem_addr(name, idx, line)?;
        let v = self.convert(self.ctx.blk(key4(name)).int, v);
        self.store(a, v, line)
    }

    pub(super) fn overflow_free(&self, v: i64) -> Int24 {
        Int24::from_i64(v).0
    }

    /// Zdanie przypisujące wielokrotne `A(l1,=i2,…) = w` [G 99–102, 05 §2.2]: zmienne
    /// kontrolujące biegną od zakresu do 0, ostatnia najszybciej, po zakończeniu mają 0;
    /// wyrażenia indeksowe liczone na głębokości równej liczbie zmiennych kontrolujących na lewo
    /// od nich (te bez takich zmiennych raz, przed pętlami).
    pub(super) fn assign_multi(
        &mut self,
        io: &mut Io<'_>,
        name: &Name,
        indices: &[MultiIndex],
        value: &Expr,
        line: u32,
    ) -> Result<(), RunError> {
        let key = key4(name);
        if !self.ctx.has_block(key) {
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
        let mut idx: Vec<i64> = vec![0; indices.len()];
        let mut ctrl: Vec<(usize, &Name)> = Vec::new();
        // Wyrażenia indeksowe z głębokością = liczba zmiennych kontrolujących na lewo [G 102, przykład 3].
        let mut exprs: Vec<(usize, usize, &Expr)> = Vec::new();
        for (p, m) in indices.iter().enumerate() {
            match m {
                MultiIndex::Expr(e) => exprs.push((ctrl.len(), p, e)),
                MultiIndex::Control(n) => ctrl.push((p, n)),
            }
        }
        self.multi_level(io, (name, &dims, &ctrl, &exprs, value), 0, &mut idx, line)
    }

    /// Poziom `k` pętli przypisania wielokrotnego: najpierw wyrażenia o głębokości `k`, potem
    /// (dla `k` = liczba zmiennych kontrolujących) zapis, inaczej pętla zmiennej `k` od zakresu do 0.
    fn multi_level(
        &mut self,
        io: &mut Io<'_>,
        ctx: MultiCtx<'_>,
        k: usize,
        idx: &mut [i64],
        line: u32,
    ) -> Result<(), RunError> {
        let (name, dims, ctrl, exprs, value) = ctx;
        for &(d, p, e) in exprs {
            if d == k {
                idx[p] = i64::from(self.eval_int(io, e, line, "indeks")?.to_i32());
            }
        }
        if k == ctrl.len() {
            let v = self.eval(io, value, line)?;
            return self.write_elem(name, idx, v, line);
        }
        let (p, n) = ctrl[k];
        for c in (0..dims[p] as i64).rev() {
            idx[p] = c;
            self.set_simple(n, Value::Int(Int24::from_i64(c).0), line)?;
            self.multi_level(io, ctx, k + 1, idx, line)?;
        }
        Ok(())
    }

    /// `STRUKTURA (w1,…) : nazwy` w zdaniu `pc` [G 79–82, 06 §5].
    pub(super) fn exec_struktura(
        &mut self,
        io: &mut Io<'_>,
        pc: usize,
        dims: &[Expr],
        names: &[Name],
        line: u32,
    ) -> Result<(), RunError> {
        let mut d = Vec::with_capacity(dims.len());
        for e in dims {
            let v = self.eval_int(io, e, line, "zakres STRUKTURA")?.to_i32();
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
            let b = &self.ctx.blk(k);
            let words = elems.and_then(|e| e.checked_mul(if b.int { 1 } else { 2 }));
            // Nowy rozmiar nie może wyjść poza pole [G 82, 06 §5.5]: dla bloku programu głównego
            // polem są bloki do `pool_top`, nad nim leżą tablice i bloki podprogramów.
            let limit = if b.base < self.pool_top {
                self.pool_top
            } else {
                self.mem.len()
            };
            if words.is_none_or(|w| b.base + w > limit) {
                return Err(program_error(
                    line,
                    None,
                    format!("STRUKTURA {n}: obszar przekracza pole bloków (G 82)"),
                ));
            }
            self.ctx
                .struct_dims
                .entry(pc)
                .or_default()
                .insert(k, d.clone());
        }
        Ok(())
    }

    /// Wartość wyrażenia logicznego [G 140–151, 04 §5.2] (`logic_eval`).
    pub(super) fn eval_logic(&self, e: &LogExpr, line: u32) -> Result<OctWord, RunError> {
        logic_eval(
            e,
            &|n, block_aware| {
                Ok(if block_aware && self.ctx.has_block(key4(n)) {
                    self.read_elem(n, &[], line)?
                } else {
                    self.var_value(n)
                })
            },
            line,
        )
    }

    /// `a [ b`: słowo krótkie rozszerzone do długiego (druga połowa zero), z długiego do
    /// całkowitej trafia starsza połowa [G 150–151, 03 §4.2]. Bity zapisywane są bez zmian.
    pub(super) fn assign_logic(
        &mut self,
        target: &Name,
        w: OctWord,
        line: u32,
    ) -> Result<(), RunError> {
        let int = if let Some(b) = self.ctx.block(key4(target)) {
            b.int
        } else {
            self.is_int_name(target)
        };
        let (hi, lo) = match w {
            OctWord::Short(a) => (a, 0),
            OctWord::Long(a, b) => (a, b),
        };
        let v = if int {
            Value::Int(Int24::from_word(hi))
        } else {
            Value::Flt(Flt48::from_words(hi, lo))
        };
        if self.ctx.has_block(key4(target)) {
            let a = self.elem_addr(target, &[], line)?;
            self.store(a, v, line)
        } else {
            self.ctx.set_var(key4(target), v);
            Ok(())
        }
    }

    /// `CZYTAJ`/`CZYTAJ OKTALNIE`: lista zmiennych i bloków [G 129–137, 07 §4.1–4.5].
    pub(super) fn exec_czytaj(
        &mut self,
        io: &mut Io<'_>,
        items: &[ReadItem],
        line: u32,
        octal: bool,
    ) -> Result<(), RunError> {
        for it in items {
            match it {
                ReadItem::Var(LValue::Var(name)) => {
                    let int_target = self.is_int_name(name);
                    let (v, soft) = read_number(&mut *io.input, line, int_target, octal)?;
                    if let Some(code) = soft {
                        self.soft(code, line);
                    }
                    if self.ctx.has_block(key4(name)) {
                        self.write_elem(name, &[], v, line)?;
                    } else {
                        self.ctx.set_var(key4(name), v);
                    }
                }
                ReadItem::Var(LValue::Elem { name, indices }) => {
                    if !self.ctx.has_block(key4(name)) {
                        return Err(unsupported(line, "CZYTAJ: nieznany blok"));
                    }
                    let idx = self.eval_indices(io, indices, line)?;
                    let (v, soft) =
                        read_number(&mut *io.input, line, self.is_int_name(name), octal)?;
                    if let Some(code) = soft {
                        self.soft(code, line);
                    }
                    self.write_elem(name, &idx, v, line)?;
                }
                ReadItem::Block(name) => {
                    if !self.ctx.has_block(key4(name)) {
                        return Err(unsupported(line, "CZYTAJ: nieznany blok"));
                    }
                    self.read_block(&mut *io.input, name, line, octal)?;
                }
            }
        }
        Ok(())
    }

    /// `CZYTAJ WIERSZ : a`: kody KW6 znaków wiersza i NL do kolejnych słów bloku od elementu
    /// zerowego, bez kontroli rozmiaru bloku [G 134–135, 07 §4.4]; koniec danych: `NU`, 62.
    // Znak spoza KW6 (np. tabulator, polska litera) czytamy jako spację (PO 2.x: brak reguły w G).
    pub(super) fn read_line_block(
        &mut self,
        input: &mut dyn Input,
        name: &Name,
        line: u32,
    ) -> Result<(), RunError> {
        let Some(text) = input.next_line() else {
            return Err(program_error(
                line,
                Some(HCode::Nu),
                "koniec danych w CZYTAJ WIERSZ (przyczyna 62)",
            ));
        };
        let base = self.ctx.blk(key4(name)).base as i64;
        let codes = text
            .chars()
            .map(|c| i32::from(kw6::from_char(c).unwrap_or(kw6::SP)))
            .chain([i32::from(kw6::NL)]);
        for (k, code) in codes.enumerate() {
            let v = Value::Int(Int24::from_i32(code).0);
            // Zbyt długi wiersz wychodzi poza pamięć: przyczyna 511 [G 135, 396].
            self.store(base + k as i64, v, line)?;
        }
        Ok(())
    }

    /// `DRUKUJ WIERSZ : a`: słowa bloku jako kody KW6 do pierwszego NL włącznie [G 127, 07 §3.6];
    /// brak NL do końca pamięci programu: błąd (przyczyna 511).
    // Znak = 6 młodszych bitów słowa [W2 148]; w G wartość spoza 0–63 nie jest opisana.
    pub(super) fn print_line_block(&self, name: &Name, line: u32) -> Result<String, RunError> {
        let base = self.ctx.blk(key4(name)).base;
        let mut s = String::new();
        for &w in &self.mem[base.min(self.mem.len())..] {
            let code = (w & 0o77) as u8;
            if w == u32::from(kw6::NL) {
                s.push('\n');
                return Ok(s);
            }
            if let Some(c) = kw6::to_char(code) {
                s.push(c);
            }
        }
        let mut e = program_error(
            line,
            None,
            format!("DRUKUJ WIERSZ {name}: brak NL w bloku (przyczyna 511, G 127–128)"),
        );
        e.cause = Some(DEFAULT_ERROR_CAUSE);
        Err(e)
    }

    /// `CZYTAJ : *A`: liczby do wiersza z `*`, dokładnie tyle co elementów [G 129–132, 07 §4.1–4.2].
    pub(super) fn read_block(
        &mut self,
        input: &mut dyn Input,
        name: &Name,
        line: u32,
        octal: bool,
    ) -> Result<(), RunError> {
        let key = key4(name);
        let int = self.ctx.blk(key).int;
        let size: usize = self.dims_of(&key).iter().product();
        let data = read_block_values(input, &name.to_string(), int, size, line, octal)?;
        for code in &data.soft {
            self.soft(*code, line);
        }
        let Some(values) = data.values else {
            return Ok(());
        };
        let base = self.ctx.blk(key).base as i64;
        for (k, v) in values.into_iter().enumerate() {
            self.store(base + (k as i64) * if int { 1 } else { 2 }, v, line)?;
        }
        Ok(())
    }
}

/// Wynik czytania danych bloku ([`read_block_values`]): wartości (`None` = liczba danych różna od
/// rozmiaru, błąd miękki `IL`) i błędy miękkie w kolejności zgłoszenia.
pub(crate) struct BlockData {
    pub values: Option<Vec<Value>>,
    pub soft: Vec<HCode>,
}

/// Czyta dane `CZYTAJ : *A` aż do wiersza z `*`: dokładnie `size` liczb [G 129–132, 07 §4.1–4.2].
/// Wspólne dla interpretera i usługi gospodarza kompilatora; `name` tylko do komunikatu.
pub(crate) fn read_block_values(
    input: &mut dyn Input,
    name: &str,
    int: bool,
    size: usize,
    line: u32,
    octal: bool,
) -> Result<BlockData, RunError> {
    let mut nums: Vec<String> = Vec::new();
    'read: loop {
        let Some(text) = input.next_line() else {
            // BK (`CZYTAJ`) / NC (`CZYTAJ OKTALNIE`): przyczyna 62 [G 387–388].
            return Err(program_error(
                line,
                Some(if octal { HCode::Nc } else { HCode::Bk }),
                "koniec danych w CZYTAJ (przyczyna 62)",
            ));
        };
        let toks = scan_data_line(&text, false);
        let toks = if octal { join_dots(toks) } else { toks };
        for t in toks {
            match t {
                DataTok::Star => break 'read,
                DataTok::Num(s) => nums.push(s),
            }
        }
    }
    let mut soft = Vec::new();
    if nums.len() != size {
        let msg = format!(
            "IL: liczba danych bloku {name} ({}) różna od rozmiaru ({size})",
            nums.len()
        );
        if IL_IS_FATAL {
            return Err(program_error(line, Some(HCode::Il), msg));
        }
        soft.push(HCode::Il);
        return Ok(BlockData { values: None, soft });
    }
    let mut values = Vec::with_capacity(size);
    for t in &nums {
        let mut skipped = None;
        let parsed = if octal {
            parse_octal_value(t, int, &mut skipped)
        } else {
            parse_data_number(t)
                .and_then(|n| {
                    if int {
                        n.to_int().map(Value::Int)
                    } else {
                        Ok(Value::Flt(n.to_flt()))
                    }
                })
                .map_err(|e| e.code())
        };
        if let Some(code) = skipped {
            soft.push(code);
        }
        // `BC` w elemencie bloku: błąd miękki, element dostaje 0 [G 387, 07 §5].
        values.push(parsed.unwrap_or_else(|code| {
            soft.push(code);
            if int {
                Value::Int(Int24::ZERO)
            } else {
                Value::Flt(Flt48::ZERO)
            }
        }));
    }
    Ok(BlockData {
        values: Some(values),
        soft,
    })
}

/// Wartość wyrażenia logicznego [G 140–151, 04 §5.2]: słowo krótkie (24 bity) albo długie
/// (48 bitów); iloczyn i suma sprowadzają krótkie do długiego dopisując zerowe słowo [G 146].
/// `get(nazwa, blok)` daje wartość zmiennej; `blok` = nazwa bloku znaczy element zerowy
/// (operand), inaczej to zmienna przesunięcia. Wspólne dla interpretera i usługi kompilatora.
pub(crate) fn logic_eval(
    e: &LogExpr,
    get: &dyn Fn(&Name, bool) -> Result<Value, RunError>,
    line: u32,
) -> Result<OctWord, RunError> {
    let mut st: Vec<OctWord> = Vec::with_capacity(8);
    let pop = |st: &mut Vec<OctWord>| st.pop().expect("RPN logiczne: brak operandu");
    for it in &e.items {
        match it {
            LogItem::Const(w) => st.push(*w),
            LogItem::Var(n) => {
                st.push(match get(n, true)? {
                    Value::Int(i) => OctWord::Short(i.to_word()),
                    Value::Flt(f) => {
                        let (a, b) = f.to_words();
                        OctWord::Long(a, b)
                    }
                });
            }
            LogItem::ShiftConst(_) | LogItem::ShiftVar { .. } => {
                let n = match it {
                    LogItem::ShiftConst(n) => *n,
                    LogItem::ShiftVar { name, neg } => {
                        let Value::Int(i) = get(name, false)? else {
                            return Err(err_tr(line, 38, "ułamkowa liczba przesunięć"));
                        };
                        let v = i64::from(i.to_i32());
                        if *neg {
                            -v
                        } else {
                            v
                        }
                    }
                    _ => unreachable!(),
                };
                let r = log_shift(pop(&mut st), n);
                st.push(r);
            }
            LogItem::Not => {
                let r = log_not(pop(&mut st));
                st.push(r);
            }
            LogItem::And | LogItem::Or => {
                let b = pop(&mut st);
                let a = pop(&mut st);
                st.push(log_and_or(matches!(it, LogItem::And), a, b));
            }
        }
    }
    Ok(st.pop().expect("RPN logiczne: puste wyrażenie"))
}

/// Przesunięcie cykliczne słowa o `n` bitów (dodatnie: w lewo) [G 148].
pub(crate) fn log_shift(w: OctWord, n: i64) -> OctWord {
    use crate::num::octal::rotate;
    match w {
        OctWord::Short(w) => OctWord::Short(rotate(u64::from(w), n, 24) as u32),
        l => OctWord::from_long(rotate(l.to_long(), n, 48)),
    }
}

/// Negacja słowa logicznego [G 146].
pub(crate) fn log_not(w: OctWord) -> OctWord {
    match w {
        OctWord::Short(w) => OctWord::Short(!w & 0xFF_FFFF),
        l => OctWord::from_long(!l.to_long() & 0xFFFF_FFFF_FFFF),
    }
}

/// Iloczyn (`and`) albo suma logiczna dwóch słów; krótkie z długim daje długie [G 146].
pub(crate) fn log_and_or(and: bool, a: OctWord, b: OctWord) -> OctWord {
    let f = |x: u64, y: u64| if and { x & y } else { x | y };
    match (a, b) {
        (OctWord::Short(x), OctWord::Short(y)) => {
            OctWord::Short(f(u64::from(x), u64::from(y)) as u32)
        }
        (a, b) => OctWord::from_long(f(a.to_long(), b.to_long())),
    }
}
