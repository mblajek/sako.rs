//! Podprogramy, funkcje definiowane i rozdziały (docs/sako/08, docs/interpreter.md §3.5–3.6).
//!
//! Program to ciąg rozdziałów, rozdział to program główny i podprogramy po nim [G 193, 211].
//! Każda jednostka (program główny, podprogram) ma własny [`Ctx`]: deklaracje, etykiety, bloki,
//! zmienne proste i parametry formalne. To jedna **statyczna ramka** na jednostkę [08 §4.8]:
//! wartości zmiennych, w tym formalnych, trwają między wywołaniami, a rekurencja jest błędem
//! (PO 6.1). Aktywny kontekst leży w `Interp::ctx`, pozostałe w `Interp::ctxs`.
//!
//! Wywołanie wykonuje ciało podprogramu zagnieżdżonym [`Interp::exec`] (także z wnętrza
//! wyrażenia), dlatego wejście i wyjście są przekazywane jawnie jako [`Io`].

use super::*;

/// Maksymalna liczba rozdziałów programu: błąd translacji 89 [G 381, JL 83].
pub const MAX_CHAPTERS: usize = 50;

/// Wywołanie rekurencyjne (także pośrednie, przez funkcję formalną): błąd wykonania.
/// G, SB, JL i W2 nie mówią nic; model ramek statycznych nie pozwala [08 §4.8, PO 6.1].
// PO 6.1: `true` = błąd (decyzja domyślna); `false` jest niemożliwe w modelu statycznym.
pub const RECURSION_IS_ERROR: bool = true;

/// Zgodność typów argumentów, wyników i wartości funkcji: `true` = błąd przy niezgodności
/// całkowita/ułamkowa. G nie sprawdza typów („programista powinien sam zapewnić”, G 181), a maszyna
/// przeniosłaby bity; tryb ścisły proponuje 08 §11 pkt 8 [PO 6.2].
pub const STRICT_TYPES: bool = true;

/// Podprogram wywołany jako funkcja bez zdania `n ( ) = a` przed `WROC` oraz wynik prosty bez
/// przypisania: wartość nieokreślona [G 207]; zalecany błąd [08 §11 pkt 9].
pub const UNSET_VALUE_IS_ERROR: bool = true;

/// Wejście i wyjście wykonania, przekazywane przez wszystkie funkcje obliczające wyrażenia,
/// bo funkcja definiowana w wyrażeniu może sama drukować i czytać.
pub(super) struct Io<'a> {
    pub input: &'a mut dyn Input,
    pub out: &'a mut dyn Output,
}

/// Wskazanie podprogramu przekazywanego przez nazwę [G 182, 195].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum FuncRef {
    /// Podprogram bieżącego rozdziału (indeks jednostki).
    Unit(usize),
    /// Funkcja języka (klucz 3 znaków), np. `SIN()` podstawione przez nazwę.
    Std(String),
}

/// Numer bloku w jednostce (indeks w [`Ctx::blocks`]).
pub(super) type BlockId = u32;

/// Tablica symboli jednostki: klucz nazwy → slot zmiennej prostej i → numer bloku. Powstaje raz
/// przy analizie i jest współdzielona (`Rc`) przez wszystkie kopie kontekstu jednostki; wyrażenia
/// skompilowane ([`super::code`]) niosą już gotowe sloty i numery, a mapy służą wolnym ścieżkom.
#[derive(Default)]
pub(super) struct Syms {
    var_slot: HashMap<NameKey, u32>,
    var_keys: Vec<NameKey>,
    block_id: HashMap<NameKey, BlockId>,
    block_keys: Vec<NameKey>,
}

impl Syms {
    /// Slot zmiennej prostej o danym kluczu (dodaje, jeśli jeszcze go nie ma).
    pub(super) fn intern_var(&mut self, key: NameKey) -> u32 {
        if let Some(&s) = self.var_slot.get(&key) {
            return s;
        }
        let s = self.var_keys.len() as u32;
        self.var_keys.push(key);
        self.var_slot.insert(key, s);
        s
    }

    pub(super) fn var(&self, key: NameKey) -> Option<u32> {
        self.var_slot.get(&key).copied()
    }

    pub(super) fn var_count(&self) -> usize {
        self.var_keys.len()
    }

    pub(super) fn add_block(&mut self, key: NameKey) -> BlockId {
        let id = self.block_keys.len() as BlockId;
        self.block_keys.push(key);
        self.block_id.insert(key, id);
        id
    }

    pub(super) fn block(&self, key: NameKey) -> Option<BlockId> {
        self.block_id.get(&key).copied()
    }

    /// Klucz zmiennej prostej o danym slocie (kompilator: nazwy w listingu).
    pub(super) fn var_key(&self, slot: u32) -> NameKey {
        self.var_keys[slot as usize]
    }

    pub(super) fn block_key(&self, id: BlockId) -> NameKey {
        self.block_keys[id as usize]
    }
}

/// Kontekst jednostki: wszystko, co zależy od jednostki [08 §4.6, G 193].
#[derive(Clone, Default)]
pub(super) struct Ctx {
    pub syms: Rc<Syms>,
    /// Klucze (4 znaki) nazw zadeklarowanych `CALKOWITE`; dla funkcji także klucz `XYZ()` (3 znaki).
    pub declared: HashSet<NameKey>,
    /// Klucz etykiety → indeks zdania.
    pub labels: HashMap<NameKey, usize>,
    /// Zmienne proste po slotach (`None` = bez wartości).
    pub vars: Vec<Option<Value>>,
    /// Zmienne spoza tablicy symboli (wolne ścieżki; w praktyce puste).
    pub extra_vars: Vec<(NameKey, Value)>,
    /// Bloki i tablice po numerze ([`Syms::block`]); formalne mają adres z ostatniego podstawienia.
    pub blocks: Vec<BlockDecl>,
    /// Numer bloku → indeksy zdań `STRUKTURA` w tekście [06 §5.4].
    pub struct_stmts: Vec<Vec<usize>>,
    /// Indeks zdania `STRUKTURA` → klucz bloku → wymiary z ostatniego wykonania.
    pub struct_dims: HashMap<usize, HashMap<NameKey, Vec<usize>>>,
    /// Klucze (3 znaki) formalnych funkcji `F()` tej jednostki.
    pub formal_funcs: HashSet<NameKey>,
    /// Podstawienia formalnych funkcji; trwają między wywołaniami [G 195].
    pub funcs: HashMap<NameKey, FuncRef>,
}

impl Ctx {
    pub(super) fn get_var(&self, key: NameKey) -> Option<Value> {
        match self.syms.var(key) {
            Some(s) => self.vars[s as usize],
            None => self
                .extra_vars
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| *v),
        }
    }

    pub(super) fn set_var(&mut self, key: NameKey, v: Value) {
        match self.syms.var(key) {
            Some(s) => self.vars[s as usize] = Some(v),
            None => match self.extra_vars.iter_mut().find(|(k, _)| *k == key) {
                Some(e) => e.1 = v,
                None => self.extra_vars.push((key, v)),
            },
        }
    }

    pub(super) fn remove_var(&mut self, key: NameKey) {
        match self.syms.var(key) {
            Some(s) => self.vars[s as usize] = None,
            None => self.extra_vars.retain(|(k, _)| *k != key),
        }
    }

    /// Zmienne mające wartość (kolejność dowolna).
    pub(super) fn vars_with_values(&self) -> impl Iterator<Item = (NameKey, Value)> + '_ {
        let slots = self
            .vars
            .iter()
            .enumerate()
            .filter_map(|(i, v)| v.map(|v| (self.syms.var_keys[i], v)));
        slots.chain(self.extra_vars.iter().copied())
    }

    pub(super) fn has_block(&self, key: NameKey) -> bool {
        self.syms.block(key).is_some()
    }

    pub(super) fn block(&self, key: NameKey) -> Option<&BlockDecl> {
        self.syms.block(key).map(|b| &self.blocks[b as usize])
    }

    /// Blok o danym kluczu; nie istnieje = błąd wewnętrzny (wywołujący sprawdził wcześniej).
    pub(super) fn blk(&self, key: NameKey) -> &BlockDecl {
        self.block(key).expect("blok sprawdzony wcześniej")
    }

    pub(super) fn block_mut(&mut self, key: NameKey) -> Option<&mut BlockDecl> {
        self.syms.block(key).map(|b| &mut self.blocks[b as usize])
    }

    /// Bloki z kluczami (kolejność numerów).
    pub(super) fn blocks_with_keys(&self) -> impl Iterator<Item = (NameKey, &BlockDecl)> + '_ {
        self.blocks
            .iter()
            .enumerate()
            .map(|(i, b)| (self.syms.block_key(i as BlockId), b))
    }
}

/// Tablica symboli jednostki z nazw zdań (zmienne, bloki, deklaracje, nazwy formalne i listy
/// wstawek SAS) oraz bloki ułożone po numerach (kolejność kluczy: porządek `NameKey`).
pub(super) fn build_syms(
    prog: &Program,
    start: usize,
    end: usize,
    formals: &[Formal],
    layout_blocks: HashMap<NameKey, BlockDecl>,
    layout_structs: HashMap<NameKey, Vec<usize>>,
) -> (Syms, Vec<BlockDecl>, Vec<Vec<usize>>) {
    let mut names: HashSet<NameKey> = HashSet::default();
    for s in &prog.sentences[start..end] {
        stmt_names(&s.node, &mut names);
        match &s.node {
            Stmt::Calkowite(items) => {
                for it in items {
                    if let DeclItem::Var(n) | DeclItem::Block(n) = it {
                        names.insert(key4(n));
                    }
                }
            }
            Stmt::Sas { names: ns, .. } => names.extend(ns.iter().map(key4)),
            _ => {}
        }
    }
    names.extend(formals.iter().map(|f| key4(&f.name)));
    let mut sorted: Vec<NameKey> = names.into_iter().collect();
    sorted.sort();
    let mut syms = Syms::default();
    for k in sorted {
        syms.intern_var(k);
    }
    let mut keys: Vec<NameKey> = layout_blocks.keys().copied().collect();
    keys.sort();
    let mut blocks = Vec::with_capacity(keys.len());
    let mut structs = Vec::with_capacity(keys.len());
    let mut layout_blocks = layout_blocks;
    for k in keys {
        syms.add_block(k);
        blocks.push(layout_blocks.remove(&k).expect("klucz z mapy"));
        structs.push(layout_structs.get(&k).cloned().unwrap_or_default());
    }
    (syms, blocks, structs)
}

/// Jednostka: program główny (indeks 0 w rozdziale) albo podprogram.
pub(super) struct Unit {
    /// Nazwa podprogramu (`None` = program główny).
    pub name: Option<String>,
    /// Zakres zdań ciała `[start, end)` (bez nagłówka `PODPROGRAM`).
    pub start: usize,
    pub end: usize,
    pub results: Vec<Formal>,
    pub args: Vec<Formal>,
    /// Klucze nazw z list `JEZYK SAS` w ciele: typu tych bloków formalnych nie sprawdzamy, bo
    /// wstawka go nie uwzględnia [G 349] (przykład G 356 podstawia blok całkowity za formalny
    /// ułamkowy).
    pub sas_names: HashSet<NameKey>,
    /// Stan początkowy kontekstu (po wejściu do rozdziału lub jego regeneracji) [G 215].
    pub proto: Ctx,
}

/// Rozdział programu.
pub(super) struct Chapter {
    pub number: u32,
    pub units: Vec<Unit>,
    /// Klucz podprogramu (3 znaki) → indeks jednostki.
    pub by_name: HashMap<NameKey, usize>,
    /// Dane tablic wpisywane przy każdym wejściu [G 215].
    pub tables: Vec<(usize, Vec<u32>)>,
    pub zero_flt: Vec<(usize, usize)>,
}

/// Jak zakończyło się wykonanie ciągu zdań.
pub(super) enum Flow {
    Term(Termination),
    /// `WROC`.
    Return,
    /// `IDZ DO ROZDZIALU n` (numer, wiersz zdania).
    Chapter(i64, u32),
}

/// Argument po obliczeniu, gotowy do podstawienia [G 181–183].
pub(super) enum Arg {
    /// Kropka: zostaje poprzednie podstawienie [G 183].
    Skip,
    Val(Value),
    Block {
        base: usize,
        int: bool,
        dims: Vec<usize>,
    },
    Func(FuncRef),
}

/// Zakres jednostki w tekście programu i dane z nagłówka (wynik podziału na rozdziały).
pub(super) struct UnitSpan {
    pub start: usize,
    pub end: usize,
    pub name: Option<Name>,
    pub results: Vec<Formal>,
    pub args: Vec<Formal>,
}

pub(super) struct ChapterSpan {
    pub number: u32,
    pub units: Vec<UnitSpan>,
}

/// Klucz funkcji definiowanej w `declared` (`CALKOWITE : F()`), 3 znaki [G 39–40].
pub(super) fn fkey(n: &Name) -> NameKey {
    n.key.func()
}

fn tr_err(line: u32, code: u32, msg: impl fmt::Display) -> RunError {
    translator_error(line, code, msg)
}

/// Dzieli program na rozdziały i podprogramy [08 §1, §6.1–6.2]. Brak `ROZDZIAL` przed pierwszym
/// zdaniem to rozdział 0 [G 212]; `KONIEC` zamyka program (zwraca jego parametr `n`).
/// Błędy translacji: 32 (`WROC` w programie głównym), 34 (`F( ) =` w programie głównym),
/// 76 (powtórny `PODPROGRAM`), 101 (nazwa jak funkcja języka), 89 (za dużo rozdziałów),
/// 20 (identyczne nazwy na listach wyników i argumentów [G 199]).
pub(super) fn split(prog: &Program) -> Result<(Vec<ChapterSpan>, Option<u32>), RunError> {
    let n = prog.sentences.len();
    let mut chapters: Vec<ChapterSpan> = Vec::new();
    let mut start_number = None;
    let main_span = |start| UnitSpan {
        start,
        end: n,
        name: None,
        results: Vec::new(),
        args: Vec::new(),
    };
    if !matches!(
        prog.sentences.first().map(|s| &s.node),
        Some(Stmt::Rozdzial(_))
    ) {
        chapters.push(ChapterSpan {
            number: 0,
            units: vec![main_span(0)],
        });
    }
    for (i, s) in prog.sentences.iter().enumerate() {
        let close = |chapters: &mut Vec<ChapterSpan>| {
            if let Some(u) = chapters.last_mut().and_then(|c| c.units.last_mut()) {
                u.end = i;
            }
        };
        match &s.node {
            Stmt::Rozdzial(num) => {
                close(&mut chapters);
                if chapters.iter().any(|c| c.number == *num) {
                    return Err(program_error(
                        s.line,
                        None,
                        format!("rozdział {num} występuje powtórnie (G 212)"),
                    ));
                }
                chapters.push(ChapterSpan {
                    number: *num,
                    units: vec![main_span(i + 1)],
                });
            }
            Stmt::Podprogram {
                results,
                name,
                args,
                ..
            } => {
                close(&mut chapters);
                let ch = chapters.last_mut().expect("rozdział 0 lub ROZDZIAL");
                // Błąd 101: nazwa jak funkcja języka [G 40, 382].
                if is_standard_function(&name.text) {
                    return Err(tr_err(
                        s.line,
                        101,
                        format!("nazwa podprogramu {name} jak nazwa funkcji języka"),
                    ));
                }
                // Błąd 76: powtórny PODPROGRAM [G 381].
                if ch
                    .units
                    .iter()
                    .any(|u| u.name.as_ref().is_some_and(|m| m.key3() == name.key3()))
                {
                    return Err(tr_err(
                        s.line,
                        76,
                        format!("podprogram {name} zdefiniowany powtórnie"),
                    ));
                }
                let ids: Vec<NameKey> = results.iter().chain(args).map(key4_of).collect();
                for (k, id) in ids.iter().enumerate() {
                    if ids[..k].contains(id) {
                        return Err(tr_err(
                            s.line,
                            20,
                            format!("powtórzona nazwa formalna w nagłówku {name} [G 199]"),
                        ));
                    }
                }
                ch.units.push(UnitSpan {
                    start: i + 1,
                    end: n,
                    name: Some(name.clone()),
                    results: results.clone(),
                    args: args.clone(),
                });
            }
            Stmt::Koniec(k) => {
                close(&mut chapters);
                start_number = *k;
                break;
            }
            _ => {}
        }
    }
    if chapters.len() > MAX_CHAPTERS {
        return Err(tr_err(0, 89, "za dużo rozdziałów (JL 83: najwyżej 50)"));
    }
    for ch in &chapters {
        for (ui, u) in ch.units.iter().enumerate() {
            for s in &prog.sentences[u.start..u.end] {
                match (&s.node, ui) {
                    (Stmt::Wroc, 0) => {
                        return Err(tr_err(s.line, 32, "WROC w programie głównym"));
                    }
                    (Stmt::FuncValue { .. } | Stmt::FuncValueLogic { .. }, 0) => {
                        return Err(tr_err(s.line, 34, "F( ) = … w programie głównym"));
                    }
                    _ => {}
                }
            }
        }
    }
    Ok((chapters, start_number))
}

fn key4_of(f: &Formal) -> NameKey {
    key4(&f.name)
}

impl<'p> Interp<'p> {
    /// Czy nazwa funkcji jest całkowita według deklaracji bieżącej jednostki [G 39–40, PO 6.3].
    pub(super) fn func_is_int(&self, n: &Name) -> bool {
        self.ctx.declared.contains(&fkey(n)) || self.ctx.declared.contains(&key4(n))
    }

    /// Typ wartości wywołania funkcji w wyrażeniu.
    pub(super) fn call_ty(&self, n: &Name) -> Ty {
        // `CZD` jest funkcją całkowitą (kod powrotu) [G 315].
        if n.fname().eq_ignore_ascii_case("CZD") || self.func_is_int(n) {
            Ty::Int
        } else {
            Ty::Frac
        }
    }

    /// Cel wywołania po nazwie, w bieżącej jednostce: formalna funkcja → jej podstawienie,
    /// podprogram rozdziału, funkcja języka [G 193, 195]. Błąd 98, gdy nic nie pasuje [G 381].
    pub(super) fn resolve_func(&self, name: &Name, line: u32) -> Result<FuncRef, RunError> {
        let k3 = name.key3();
        if let Some(f) = self.ctx.funcs.get(&k3) {
            return Ok(f.clone());
        }
        if self.ctx.formal_funcs.contains(&k3) {
            return Err(program_error(
                line,
                None,
                format!("funkcja formalna {name} nie ma podstawienia (G 195)"),
            ));
        }
        if let Some(&u) = self.chapters[self.cur_ch].by_name.get(&k3) {
            return Ok(FuncRef::Unit(u));
        }
        if is_standard_function(&name.text) {
            return Ok(FuncRef::Std(name.fname().to_string()));
        }
        Err(tr_err(
            line,
            98,
            format!("brak deklaracji BLOK lub PODPROGRAM {name}"),
        ))
    }

    /// Wskazanie `*B` w bieżącej jednostce: adres początku pola i bieżące wymiary [G 182].
    fn block_arg(&self, name: &Name, line: u32) -> Result<Arg, RunError> {
        let key = key4(name);
        match self.ctx.block(key) {
            Some(b) => Ok(Arg::Block {
                base: b.base,
                int: b.int,
                dims: self.dims_of(&key).to_vec(),
            }),
            None => Err(tr_err(
                line,
                98,
                format!("brak deklaracji BLOK {name} (argument *{name})"),
            )),
        }
    }

    /// Argumenty aktualne po obliczeniu wyrażeń: kolejność jak na liście [G 181].
    fn make_args(
        &self,
        specs: &[ArgSpec],
        vals: Vec<Value>,
        line: u32,
    ) -> Result<Vec<Arg>, RunError> {
        let mut vals = vals.into_iter();
        let mut out = Vec::with_capacity(specs.len());
        for s in specs {
            out.push(match s {
                ArgSpec::Expr => Arg::Val(vals.next().expect("RPN: brak wartości argumentu")),
                ArgSpec::Empty => Arg::Skip,
                ArgSpec::Block(n) => self.block_arg(n, line)?,
                ArgSpec::Func(n) => Arg::Func(self.resolve_func(n, line)?),
            });
        }
        Ok(out)
    }

    pub(super) fn recursion_error(&self, u: usize, line: u32) -> RunError {
        let n = self.chapters[self.cur_ch].units[u]
            .name_text()
            .unwrap_or_default();
        program_error(
            line,
            None,
            format!("REKURENCJA NIEDOZWOLONA: podprogram {n} jest już aktywny (08 §4.8, PO 6.1)"),
        )
    }

    /// Podstawia argumenty do formalnych podprogramu `u` (pozycje: argumenty, potem wyniki
    /// w formie łącznej [G 184]). Zmienia tylko niepuste pozycje [G 183, 196].
    fn bind_all(&mut self, u: usize, args: Vec<Arg>, line: u32) -> Result<(), RunError> {
        if u == self.cur_unit || self.active[u] {
            return Err(self.recursion_error(u, line));
        }
        for (pos, a) in args.into_iter().enumerate() {
            self.bind_one(u, pos, a, line)?;
        }
        Ok(())
    }

    fn bind_one(&mut self, u: usize, pos: usize, arg: Arg, line: u32) -> Result<(), RunError> {
        // Kropka zostawia poprzednie podstawienie; dla funkcji bez argumentów `F(.)` [G 183, 187].
        if matches!(arg, Arg::Skip) {
            return Ok(());
        }
        let unit = &self.chapters[self.cur_ch].units[u];
        let nargs = unit.args.len();
        let in_results = pos >= nargs;
        let formal = if !in_results {
            unit.args[pos].clone()
        } else if let Some(f) = unit.results.get(pos - nargs) {
            f.clone()
        } else {
            // Zbyt dużo argumentów [G 186].
            return Err(tr_err(
                line,
                20,
                format!(
                    "zbyt dużo argumentów wywołania podprogramu {}",
                    unit.name_text().unwrap_or_default()
                ),
            ));
        };
        let kind_err = |what: &str| {
            tr_err(
                line,
                20,
                format!(
                    "niezgodność rodzajów argumentów: {what} dla parametru {} [G 181, 186]",
                    formal.name
                ),
            )
        };
        let key = key4(&formal.name);
        match arg {
            Arg::Skip => unreachable!("pominięto wyżej"),
            Arg::Val(v) => {
                if formal.kind != FormalKind::Var || in_results {
                    return Err(kind_err("wyrażenie"));
                }
                let int = self.ctxs[u].declared.contains(&key);
                self.check_type(v, int, &formal.name, line)?;
                self.ctxs[u].set_var(key, v);
            }
            Arg::Block { base, int, dims } => {
                if formal.kind != FormalKind::Block {
                    return Err(kind_err("blok"));
                }
                let ctx = &mut self.ctxs[u];
                if let Some(d) = ctx.block_mut(key) {
                    let untyped = self.chapters[self.cur_ch].units[u].sas_names.contains(&key);
                    if STRICT_TYPES && d.int != int && !untyped {
                        return Err(tr_err(
                            line,
                            if d.int { 30 } else { 23 },
                            format!("typ bloku formalnego {} różny od aktualnego", formal.name),
                        ));
                    }
                    d.base = base;
                    d.dims = dims;
                }
                // Wymiary ustala `STRUKTURA` w podprogramie przy każdym podstawieniu [G 194].
                for m in ctx.struct_dims.values_mut() {
                    m.remove(&key);
                }
            }
            Arg::Func(f) => {
                if formal.kind != FormalKind::Func || in_results {
                    return Err(kind_err("funkcja"));
                }
                self.ctxs[u].funcs.insert(formal.name.key3(), f);
            }
        }
        Ok(())
    }

    /// Zgodność typu wartości z typem parametru [G 181, 187; PO 6.2].
    pub(super) fn check_type(
        &self,
        v: Value,
        want_int: bool,
        who: &Name,
        line: u32,
    ) -> Result<(), RunError> {
        let is_int = matches!(v, Value::Int(_));
        if STRICT_TYPES && is_int != want_int {
            return Err(if want_int {
                tr_err(
                    line,
                    30,
                    format!("wartość ułamkowa dla całkowitej wielkości {who} [G 181]"),
                )
            } else {
                tr_err(
                    line,
                    23,
                    format!("wartość całkowita dla ułamkowej wielkości {who} [G 181]"),
                )
            });
        }
        Ok(())
    }

    /// Przełącza aktywny kontekst na jednostkę `u` (`u` ≠ bieżąca).
    fn switch_to(&mut self, u: usize) {
        debug_assert_ne!(u, self.cur_unit);
        // Dwie zamiany zamiast `mem::take` (który tworzył `Ctx::default()` z nowym `Rc<Syms>`):
        // wpis aktywnej jednostki zostaje pustym znacznikiem, który leżał pod `cur_unit`.
        std::mem::swap(&mut self.ctx, &mut self.ctxs[u]);
        self.ctxs.swap(u, self.cur_unit);
        self.cur_unit = u;
    }

    /// Uruchamia ciało podprogramu `u` aż do `WROC`; zwraca wartość funkcji ustawioną zdaniem
    /// `n ( ) = a` (albo `None`). `STOP` i `IDZ DO ROZDZIALU` w podprogramie kończą całość.
    fn invoke(&mut self, io: &mut Io<'_>, u: usize, line: u32) -> Result<Option<Value>, RunError> {
        if u == self.cur_unit || self.active[u] {
            return Err(self.recursion_error(u, line));
        }
        // Wyniki proste „po wywołaniu nie posiadają wartości” [G 194].
        // (rozłączne pola `chapters` i `ctxs`: bez klonowania listy wyników przy każdym wywołaniu)
        let results = &self.chapters[self.cur_ch].units[u].results;
        for f in results.iter().filter(|f| f.kind == FormalKind::Var) {
            self.ctxs[u].remove_var(key4(&f.name));
        }
        self.run_unit(io, u)
    }

    /// Wykonanie ciała `u` po przygotowaniu wywołania (kontrola rekurencji i wyniki już załatwione).
    pub(super) fn run_unit(
        &mut self,
        io: &mut Io<'_>,
        u: usize,
    ) -> Result<Option<Value>, RunError> {
        let start = self.chapters[self.cur_ch].units[u].start;
        let (saved_cur, saved_unit) = (self.cur, self.cur_unit);
        let prev_ret = self.ret.take();
        self.switch_to(u);
        self.active[u] = true;
        let r = self.exec(io, start);
        self.active[u] = false;
        self.switch_to(saved_unit);
        self.cur = saved_cur;
        let value = std::mem::replace(&mut self.ret, prev_ret);
        match r? {
            Flow::Return => Ok(value),
            other => {
                self.halt = Some(other);
                Err(halted())
            }
        }
    }

    /// Wartość funkcji po powrocie: brak `n ( ) = a` to błąd [G 207], typ sprawdzany [G 181].
    pub(super) fn func_result(
        &self,
        v: Option<Value>,
        int: bool,
        name: &Name,
        line: u32,
    ) -> Result<Value, RunError> {
        let Some(v) = v else {
            if UNSET_VALUE_IS_ERROR {
                return Err(program_error(
                    line,
                    None,
                    format!(
                        "funkcja {name} nie otrzymała wartości (brak n ( ) = a przed WROC, G 207)"
                    ),
                ));
            }
            return Ok(if int {
                Value::Int(Int24::ZERO)
            } else {
                Value::Flt(Flt48::ZERO)
            });
        };
        self.check_type(v, int, name, line)?;
        Ok(v)
    }

    /// Wywołanie funkcji o rozstrzygniętym celu (kompilacja rozstrzyga cele statyczne raz).
    pub(super) fn call_target(
        &mut self,
        io: &mut Io<'_>,
        target: FuncRef,
        name: &Name,
        specs: &[ArgSpec],
        vals: Vec<Value>,
        line: u32,
    ) -> Result<Value, RunError> {
        let u = match target {
            FuncRef::Unit(u) => u,
            // Funkcje dwuprecyzyjne: argumenty przez nazwę bloku [03 §8, G 314–322].
            FuncRef::Std(k) if dbl::is_dbl_function(&k) => {
                return match self.dbl_call(io, &k, &[], specs, &vals, line)? {
                    Some(v) => Ok(v),
                    None => Err(program_error(
                        line,
                        None,
                        format!("funkcja {k} nie ma wartości, tylko wynik w bloku [G 314]"),
                    )),
                };
            }
            // Funkcja języka podstawiona przez nazwę, wołana jako formalna: `F(X)` ≡ `SIN(X)`.
            FuncRef::Std(k) => {
                return self.eval_std(StdFn::from_key(&k), &vals, line);
            }
        };
        let args = self.make_args(specs, vals, line)?;
        self.bind_all(u, args, line)?;
        let v = self.invoke(io, u, line)?;
        self.func_result(v, self.func_is_int(name), name, line)
    }

    /// Oblicza argumenty-wyrażenia wywołania zapisanego w RPN i zwraca nazwę, listę rodzajów
    /// argumentów oraz wartości wyrażeń (kolejność od lewej, jak w G 181).
    fn split_call<'e>(
        &mut self,
        io: &mut Io<'_>,
        call: &'e Expr,
        line: u32,
    ) -> Result<(&'e Name, Vec<ArgSpec>, Vec<Value>), RunError> {
        let (last, _) = call.items.split_last().expect("wywołanie: puste wyrażenie");
        let mut st: Vec<Value> = Vec::new();
        self.eval_call_args(io, call, &mut st, line)?;
        Ok(match last {
            Item::UserCall { name, args } => {
                let n = args.iter().filter(|a| matches!(a, ArgSpec::Expr)).count();
                (name, args.clone(), st.split_off(st.len() - n))
            }
            Item::Index { name, argc } | Item::Call { func: name, argc } => (
                name,
                vec![ArgSpec::Expr; *argc],
                st.split_off(st.len() - argc),
            ),
            Item::Var(name) => (name, Vec::new(), Vec::new()),
            _ => unreachable!("parser: wywołanie kończy się wywołaniem"),
        })
    }

    fn unit_target(&self, name: &Name, line: u32) -> Result<usize, RunError> {
        match self.resolve_func(name, line)? {
            FuncRef::Unit(u) => Ok(u),
            FuncRef::Std(_) => Err(unsupported(
                line,
                format!("funkcja języka {name} jako formuła operacyjna lub PODSTAW"),
            )),
        }
    }

    /// Formuła operacyjna `([w1,…]) = n (a1,…)` [G 180–183, 08 §3.2, §11 pkt 5].
    pub(super) fn exec_formula(
        &mut self,
        io: &mut Io<'_>,
        results: &[Formal],
        call: &Expr,
        line: u32,
    ) -> Result<(), RunError> {
        let table = Rc::clone(&self.code);
        let plan =
            table.formulas[call.id as usize].get_or_init(|| self.formula_plan(results, call));
        if let Some(plan) = plan {
            return self.exec_formula_plan(io, plan, results, call, &table, line);
        }
        let (name, specs, vals) = self.split_call(io, call, line)?;
        if let FuncRef::Std(k) = self.resolve_func(name, line)? {
            if dbl::is_dbl_function(&k) {
                self.dbl_call(io, &k, results, &specs, &vals, line)?;
                return Ok(());
            }
        }
        let u = self.unit_target(name, line)?;
        let (nargs, formal_results) = {
            let unit = &self.chapters[self.cur_ch].units[u];
            (unit.args.len(), unit.results.clone())
        };
        // Listy wyników muszą mieć równe długości [G 183]; pusta lista = forma łączna [G 184].
        if !results.is_empty() && results.len() != formal_results.len() {
            return Err(tr_err(
                line,
                20,
                format!(
                    "lista wyników ({}) różna od listy wyników formalnych ({}) [G 183]",
                    results.len(),
                    formal_results.len()
                ),
            ));
        }
        let mut args = self.make_args(&specs, vals, line)?;
        for (i, (r, f)) in results.iter().zip(&formal_results).enumerate() {
            if r.kind != f.kind {
                return Err(tr_err(
                    line,
                    20,
                    format!("niezgodność rodzajów wyniku {} [G 183, 186]", r.name),
                ));
            }
            if r.kind == FormalKind::Block {
                let a = self.block_arg(&r.name, line)?;
                let pos = nargs + i;
                while args.len() <= pos {
                    args.push(Arg::Skip);
                }
                args[pos] = a;
            }
        }
        self.bind_all(u, args, line)?;
        self.invoke(io, u, line)?;
        // Po powrocie „pobranie” wyników prostych: kopiowanie, nie referencja [G 183, 08 §4.4].
        for (r, f) in results.iter().zip(&formal_results) {
            if r.kind != FormalKind::Var {
                continue;
            }
            let Some(v) = self.ctxs[u].get_var(key4(&f.name)) else {
                if UNSET_VALUE_IS_ERROR {
                    return Err(program_error(
                        line,
                        None,
                        format!(
                            "wynik {} nie otrzymał wartości w podprogramie (G 194)",
                            f.name
                        ),
                    ));
                }
                continue;
            };
            let int = match self.ctx.block(key4(&r.name)) {
                Some(b) => b.int,
                None => self.is_int_name(&r.name),
            };
            self.check_type(v, int, &r.name, line)?;
            if self.ctx.has_block(key4(&r.name)) {
                self.write_elem(&r.name, &[], v, line)?;
            } else {
                self.ctx.set_var(key4(&r.name), v);
            }
        }
        Ok(())
    }

    /// `PODSTAW : n (a1,…)`: podstawienie bez wykonania [G 189, 08 §3.3].
    pub(super) fn exec_podstaw(
        &mut self,
        io: &mut Io<'_>,
        call: &Expr,
        line: u32,
    ) -> Result<(), RunError> {
        let (name, specs, vals) = self.split_call(io, call, line)?;
        if let FuncRef::Std(k) = self.resolve_func(name, line)? {
            if k == "DRD" {
                return self.drd_substitute(&specs, &vals, line);
            }
        }
        let u = self.unit_target(name, line)?;
        let args = self.make_args(&specs, vals, line)?;
        self.bind_all(u, args, line)
    }

    /// Numer rozdziału → indeks w `chapters`.
    pub(super) fn find_chapter(&self, n: i64) -> Option<usize> {
        self.chapters.iter().position(|c| i64::from(c.number) == n)
    }

    /// Wejście do rozdziału: stan jednostek jak przed pierwszym wykonaniem (regeneracja:
    /// zmienne i podstawienia formalnych znikają, tablice wracają do danych źródłowych), pamięć
    /// bloków bez zmian [G 215–216, 08 §6.5–6.6].
    pub(super) fn enter_chapter(&mut self, ch: usize) {
        self.cur_ch = ch;
        let c = &self.chapters[ch];
        self.ctxs = c.units.iter().map(|u| Box::new(u.proto.clone())).collect();
        for (base, data) in &c.tables {
            self.mem[*base..*base + data.len()].copy_from_slice(data);
        }
        // Zero ułamkowe kanoniczne w parach, których nikt nie zapisał (obie połowy zerowe).
        let (zw1, zw2) = Flt48::ZERO.to_words();
        for &(base, words) in &c.zero_flt {
            for k in 0..words / 2 {
                if self.mem[base + 2 * k] == 0 && self.mem[base + 2 * k + 1] == 0 {
                    self.mem[base + 2 * k] = zw1;
                    self.mem[base + 2 * k + 1] = zw2;
                }
            }
        }
        self.active = vec![false; self.ctxs.len()];
        self.cur_unit = 0;
        self.ctx = std::mem::take(&mut self.ctxs[0]);
        self.ret = None;
        self.halt = None;
    }
}

impl Unit {
    /// Nazwa podprogramu do komunikatów (tekst z nagłówka).
    pub(super) fn name_text(&self) -> Option<String> {
        self.name.clone()
    }
}

/// Znacznik przerwania nadrzędnego wykonania (`STOP`, `IDZ DO ROZDZIALU` w podprogramie
/// wołanym z wyrażenia): prawdziwy powód leży w `Interp::halt`.
pub(super) fn halted() -> RunError {
    RunError {
        kind: ErrorKind::Program,
        code: None,
        translator_code: None,
        cause: None,
        line: 0,
        message: "przerwanie wykonania (wewnętrzne)".into(),
    }
}
