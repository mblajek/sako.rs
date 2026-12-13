//! Widok wyników analizy interpretera dla kompilatora (`crate::compile`, docs/kompilator.md §4).
//!
//! Kompilator nie powtarza analizy statycznej: buduje [`Interp`] (te same błędy translacji),
//! a stąd bierze postać pośrednią wyrażeń ([`Op`] w RPN), sloty zmiennych i etykiety. Moduł
//! zawęża to do prostych typów `pub(crate)`, żeby wnętrze interpretera zostało prywatne.

use super::units::FuncRef;
use super::*;

/// Operacja wyrażenia w postaci widocznej dla kompilatora. Wszystko, czego K1 nie tłumaczy,
/// to [`K1Op::Other`] z opisem do komunikatu „nieobsługiwane”.
#[derive(Clone, Debug)]
pub(crate) enum K1Op {
    /// Stała całkowita.
    Const(Int24),
    /// Literał całkowity za duży na słowo: wartość po zawinięciu, a przy użyciu nadmiar.
    ConstOvf(Int24),
    /// Stała ułamkowa.
    FConst(Flt48),
    /// Zmienna prosta (slot jednostki, czy zadeklarowana jako całkowita).
    Var {
        slot: u32,
        int: bool,
    },
    /// Nazwa bloku bez indeksów: element zerowy (numer bloku).
    Block0(u32),
    /// Element bloku z `argc` indeksami na stosie.
    Elem {
        id: u32,
        argc: u32,
        /// Nazwa jak w źródle (komunikat błędu 24).
        name: String,
    },
    /// `ELM(A)` (liczba elementów bloku), `ADR(A)` (adres bloku); argument `A` leży na stosie.
    Elm(u32),
    Adr(u32),
    /// `ELM(x)` zmiennej prostej: 1.
    ElmOne,
    Neg,
    Bin(BinOp),
    /// Funkcja standardowa (poza `CHR`/`BTM`) na `argc` argumentach.
    Std {
        f: StdFn,
        argc: u32,
    },
    /// Wywołanie funkcji definiowanej (podprogramu, funkcji formalnej albo funkcji języka
    /// podstawionej przez nazwę): argumenty-wyrażenia leżą na stosie.
    Call(Box<K1Call>),
    /// `SUM(I,N,W)` / `ILN(I,N,W)` [04 §4, G 305–306].
    Sum(Box<K1Sum>),
    Other(String),
}

/// `SUM`/`ILN`: zmienna kontrolująca (slot albo blok), jej typ, ciągi operacji `N` i `W`.
#[derive(Clone, Debug)]
pub(crate) struct K1Sum {
    pub slot: Option<u32>,
    pub block: Option<u32>,
    pub int: bool,
    pub product: bool,
    pub n_code: Vec<K1Op>,
    pub w_code: Vec<K1Op>,
}

/// Cel wywołania rozstrzygnięty przy analizie.
#[derive(Clone, Debug)]
pub(crate) enum K1Target {
    /// Podprogram bieżącego rozdziału (indeks jednostki).
    Unit(usize),
    /// Funkcja języka (3 znaki).
    Std(String),
    /// Funkcja formalna albo nierozwiązana nazwa (błąd 98 przy wykonaniu).
    Dynamic,
}

/// Wywołanie funkcji definiowanej w wyrażeniu [08 §3].
#[derive(Clone, Debug)]
pub(crate) struct K1Call {
    pub name: Name,
    pub specs: Vec<ArgSpec>,
    pub target: K1Target,
}

/// Parametr formalny jednostki z rozwiązanym miejscem (slot zmiennej, numer bloku albo funkcja).
#[derive(Clone, Debug)]
pub(crate) struct K1Formal {
    pub name: Name,
    pub kind: FormalKind,
    /// Slot zmiennej prostej (`Var`), numer bloku (`Block`).
    pub index: u32,
    /// Typ całkowity (zmienna prosta albo blok formalny).
    pub int: bool,
}

/// Cel przypisania.
#[derive(Clone, Debug)]
pub(crate) enum K1Tgt {
    Slot {
        slot: u32,
        int: bool,
    },
    /// Nazwa bloku bez indeksów: element zerowy.
    Block {
        id: u32,
    },
    /// Element bloku z indeksami (wyrażenia w `LValue::Elem`).
    Elem {
        id: u32,
    },
    Other(String),
}

/// Blok lub tablica programu głównego z układem pamięci interpretera (adresy względem początku
/// pola bloków).
#[derive(Clone, Debug)]
pub(crate) struct K1Block {
    pub name: String,
    pub int: bool,
    /// Wymiary z `BLOK`/`TABLICA` (zakres + 1).
    pub dims: Vec<usize>,
    /// Adres pierwszego słowa względem początku pola bloków.
    pub rel: usize,
    /// Czy blok ma zdanie `STRUKTURA` (wymiary mogą się zmieniać).
    pub has_struct: bool,
    /// Blok formalny podprogramu: adres i wymiary przychodzą z wywołania.
    pub formal: bool,
}

/// Dane programu o jednym rozdziale i jednym programie głównym potrzebne generatorowi.
pub(crate) struct K1View {
    /// Numer rozdziału i liczba wykonań `PROBLEM : … PROGRAM`.
    pub chapter_number: u32,
    pub programs: usize,
    /// Czy zdania warunkowe (`'`, `?`) są w tym rozdziale tłumaczone (`URUCHAMIANIE`) [10 §2.3].
    pub conditional: bool,
    /// Zakres zdań programu głównego pierwszego rozdziału `[start, end)`.
    pub start: usize,
    pub end: usize,
    /// Operacje po numerze wyrażenia (`Expr::id`).
    pub exprs: Rc<Vec<Vec<K1Op>>>,
    /// Cel przypisania po numerze wyrażenia po prawej stronie.
    pub targets: Rc<Vec<K1Tgt>>,
    /// Nazwy zmiennych prostych po slotach.
    pub var_names: Vec<String>,
    /// Czy zmienna prosta (slot) jest całkowita.
    pub var_int: Vec<bool>,
    /// `NIWELUJ NADMIARY` i klucze z czołówki (`None` = brak zdania `KLUCZE`).
    pub mode: OverflowMode,
    pub header_keys: Option<u32>,
    /// Bloki po numerze, długość pola bloków i jego wierzchołek dla bloków programu głównego
    /// (`pool_top`, granica `STRUKTURA` [G 82]) w słowach, dane `TABLICA` i bloki ułamkowe bez
    /// danych (zero kanoniczne) jako `(adres względny, słowa)`.
    pub blocks: Vec<K1Block>,
    pub pool_len: usize,
    /// Długość pola danych tego rozdziału (bloki programu głównego do `pool_top`, nad nimi tablice
    /// i bloki podprogramów), bez części innych rozdziałów.
    pub chapter_len: usize,
    pub pool_top: usize,
    pub tables: Vec<(usize, Vec<u32>)>,
    pub zero_flt: Vec<(usize, usize)>,
    /// Zasięgi `POWTORZ` [05 §6.2]: inicjalizacje po zdaniu z gwiazdką `(POWTORZ, po_etykiecie)`
    /// (kolejność: od zewnętrznego) i zasięgi
    /// `(początek, POWTORZ)`, do których wnętrza należy zdanie.
    pub inits: Rc<Vec<Vec<(usize, bool)>>>,
    pub loop_spans: Rc<Vec<Vec<(usize, usize)>>>,
    /// Indeks jednostki w rozdziale (0 = program główny), jej nazwa i parametry formalne.
    pub name: Option<String>,
    pub args: Vec<K1Formal>,
    pub results: Vec<K1Formal>,
    /// Nazwy z list `JEZYK SAS` jednostki (klucze 4 znaków): typu tych bloków nie sprawdzamy.
    pub sas_names: HashSet<NameKey>,
    /// Klucze (3 znaki) formalnych funkcji jednostki.
    pub formal_funcs: HashSet<NameKey>,
    /// Jednostki wołane wprost (cel rozstrzygnięty przy analizie), czy jednostka woła funkcje
    /// formalne oraz funkcje przekazywane przez nazwę (`*F()` w listach argumentów).
    pub callees: Vec<usize>,
    pub dyn_calls: bool,
    pub func_actuals: Vec<K1Target>,
    /// Podprogram rozdziału po kluczu nazwy (3 znaki) → indeks jednostki.
    by_name: Rc<HashMap<NameKey, usize>>,
    /// Liczba indeksów używanych w jednostce dla bloku (po numerze): rząd widoku bloku formalnego.
    pub block_rank: Vec<usize>,
    /// Czy ciało ma zdania `n ( ) = a` (wartość funkcji).
    pub has_func_value: bool,
    /// Klucze deklaracji `CALKOWITE` jednostki (typ funkcji definiowanych wołanych z niej).
    declared: HashSet<NameKey>,
    var_slots: HashMap<NameKey, u32>,
    block_names: HashSet<NameKey>,
    block_ids: HashMap<NameKey, u32>,
    labels: HashMap<NameKey, usize>,
}

impl K1View {
    /// Podprogram rozdziału o danej nazwie (3 znaki).
    pub(crate) fn unit_of(&self, n: &Name) -> Option<usize> {
        self.by_name.get(&n.key3()).copied()
    }

    /// Slot zmiennej prostej o danej nazwie (`None` dla bloku albo nazwy bez zmiennej).
    pub(crate) fn simple_var(&self, n: &Name) -> Option<(u32, bool)> {
        let k = key4(n);
        if self.block_names.contains(&k) {
            return None;
        }
        self.var_slots
            .get(&k)
            .map(|&s| (s, self.var_int[s as usize]))
    }

    /// Zmienna prosta albo blok o kluczu danym tekstem (nazwy z wstawek SAS).
    pub(crate) fn slot_by_text(&self, t: &str) -> Option<(u32, bool)> {
        let k = NameKey::from_text(t);
        if self.block_names.contains(&k) {
            return None;
        }
        self.var_slots
            .get(&k)
            .map(|&s| (s, self.var_int[s as usize]))
    }

    pub(crate) fn block_by_text(&self, t: &str) -> Option<u32> {
        self.block_ids.get(&NameKey::from_text(t)).copied()
    }

    /// Numer bloku o danej nazwie.
    pub(crate) fn block_id(&self, n: &Name) -> Option<u32> {
        self.block_ids.get(&key4(n)).copied()
    }

    /// Czy wartość funkcji definiowanej `n` jest całkowita według deklaracji tej jednostki
    /// [G 39–40, PO 6.3].
    pub(crate) fn func_is_int(&self, n: &Name) -> bool {
        n.fname().eq_ignore_ascii_case("CZD")
            || self.declared.contains(&n.key.func())
            || self.declared.contains(&key4(n))
    }

    /// Indeks zdania z etykietą (istnienie etykiet sprawdziła analiza).
    pub(crate) fn label(&self, id: NameKey) -> Option<usize> {
        self.labels.get(&id).copied()
    }
}

fn k1_op(op: &Op, names: &[Name]) -> K1Op {
    match op {
        Op::Const(Value::Int(i)) => K1Op::Const(*i),
        Op::Const(Value::Flt(f)) => K1Op::FConst(*f),
        Op::ConstOvf(Value::Int(i)) => K1Op::ConstOvf(*i),
        Op::ConstOvf(Value::Flt(_)) => K1Op::Other("stała ułamkowa z nadmiarem".into()),
        Op::Var { slot, int } => K1Op::Var {
            slot: *slot,
            int: *int,
        },
        Op::Neg => K1Op::Neg,
        Op::Bin(b) => K1Op::Bin(*b),
        Op::Std {
            f: f @ StdFn::Unsupported(_),
            ..
        } => K1Op::Other(format!("funkcja {}", f.name())),
        Op::Std { f, argc } => K1Op::Std { f: *f, argc: *argc },
        Op::Block0(id) => K1Op::Block0(*id),
        Op::Elem { id, argc, name } => K1Op::Elem {
            id: *id,
            argc: *argc,
            name: names[*name as usize].to_string(),
        },
        Op::ElmBlock(id) => K1Op::Elm(*id),
        Op::AdrBlock(id) => K1Op::Adr(*id),
        Op::ElmOne => K1Op::ElmOne,
        Op::Sum(s) => K1Op::Sum(Box::new(K1Sum {
            slot: match s.var {
                VarRef::Slot(x) => Some(x),
                VarRef::Block(_) => None,
            },
            block: match s.var {
                VarRef::Block(b) => Some(b),
                VarRef::Slot(_) => None,
            },
            int: s.int,
            product: s.product,
            n_code: s.n_code.iter().map(|o| k1_op(o, names)).collect(),
            w_code: s.w_code.iter().map(|o| k1_op(o, names)).collect(),
        })),
        Op::Call(c) => K1Op::Call(Box::new(K1Call {
            name: c.name.clone(),
            specs: c.specs.clone(),
            target: match &c.target {
                CallTarget::Fixed(FuncRef::Unit(u)) => K1Target::Unit(*u),
                CallTarget::Fixed(FuncRef::Std(k)) => K1Target::Std(k.clone()),
                CallTarget::Dynamic => K1Target::Dynamic,
            },
        })),
    }
}

impl Interp<'_> {
    /// Widoki dla kompilatora: dla każdego rozdziału po jednym na jednostkę (0 = program główny).
    pub(crate) fn k1_views(&self) -> Vec<Vec<K1View>> {
        (0..self.chapters.len())
            .map(|ci| self.k1_chapter_views(ci))
            .collect()
    }

    /// Indeks rozdziału startowego (`KONIEC : n`), `None` gdy numer nie istnieje.
    pub(crate) fn k1_start_chapter(&self) -> Option<usize> {
        match self.start_number {
            None => Some(0),
            Some(n) => self.find_chapter(i64::from(n)),
        }
    }

    pub(crate) fn k1_start_number(&self) -> Option<u32> {
        self.start_number
    }

    fn k1_chapter_views(&self, ci: usize) -> Vec<K1View> {
        let ch = &self.chapters[ci];
        let shift = self.pool_shift;
        let tgt = |t: &Tgt| match t {
            Tgt::Slot { slot, int } => K1Tgt::Slot {
                slot: *slot,
                int: *int,
            },
            Tgt::Block { id, .. } => K1Tgt::Block { id: *id },
            Tgt::Elem { id, .. } => K1Tgt::Elem { id: *id },
            Tgt::None => K1Tgt::Other("nieznany cel".into()),
        };
        let exprs: Rc<Vec<Vec<K1Op>>> = Rc::new(
            self.code
                .exprs
                .iter()
                .map(|v| v.iter().map(|o| k1_op(o, &self.code.names)).collect())
                .collect(),
        );
        let targets: Rc<Vec<K1Tgt>> = Rc::new(self.code.targets.iter().map(tgt).collect());
        let inits = Rc::new(self.inits.clone());
        let loop_spans = Rc::new(self.loop_spans.clone());
        let tables: Vec<(usize, Vec<u32>)> = ch
            .tables
            .iter()
            .filter(|(a, _)| *a >= shift)
            .map(|(a, w)| (a - shift, w.clone()))
            .collect();
        let zero_flt: Vec<(usize, usize)> = ch
            .zero_flt
            .iter()
            .filter(|(a, _)| *a >= shift)
            .map(|&(a, n)| (a - shift, n))
            .collect();
        let by_name = Rc::new(ch.by_name.clone());
        let mut views: Vec<K1View> = Vec::new();
        for unit in &ch.units {
            let syms = &unit.proto.syms;
            let blocks: Vec<K1Block> = (0..unit.proto.blocks.len() as u32)
                .map(|b| {
                    let d = &unit.proto.blocks[b as usize];
                    let key = syms.block_key(b);
                    let formal = unit
                        .args
                        .iter()
                        .chain(&unit.results)
                        .any(|f| f.kind == FormalKind::Block && key4(&f.name) == key);
                    K1Block {
                        name: key.text(),
                        int: d.int,
                        dims: d.dims.clone(),
                        rel: d.base.wrapping_sub(shift),
                        has_struct: !unit.proto.struct_stmts[b as usize].is_empty(),
                        formal,
                    }
                })
                .collect();
            let formal = |f: &Formal| {
                let key = key4(&f.name);
                match f.kind {
                    FormalKind::Var => {
                        let slot = syms.var(key).expect("formalna zmienna ma slot");
                        K1Formal {
                            name: f.name.clone(),
                            kind: f.kind,
                            index: slot,
                            int: unit.proto.declared.contains(&key),
                        }
                    }
                    FormalKind::Block => {
                        let id = syms.block(key).expect("formalny blok ma numer");
                        K1Formal {
                            name: f.name.clone(),
                            kind: f.kind,
                            index: id,
                            int: unit.proto.blocks[id as usize].int,
                        }
                    }
                    FormalKind::Func => K1Formal {
                        name: f.name.clone(),
                        kind: f.kind,
                        index: 0,
                        int: false,
                    },
                }
            };
            let mut block_rank = vec![1usize; unit.proto.blocks.len()];
            let mut callees = Vec::new();
            let mut dyn_calls = false;
            let mut func_actuals = Vec::new();
            let mut has_func_value = false;
            let note_specs = |specs: &[ArgSpec], out: &mut Vec<K1Target>| {
                for sp in specs {
                    if let ArgSpec::Func(n) = sp {
                        if let Some(&u) = ch.by_name.get(&n.key3()) {
                            out.push(K1Target::Unit(u));
                        } else if is_standard_function(&n.text) {
                            out.push(K1Target::Std(n.fname().to_string()));
                        }
                    }
                }
            };
            for s in &self.prog.sentences[unit.start..unit.end] {
                if matches!(s.node, Stmt::FuncValue { .. } | Stmt::FuncValueLogic { .. }) {
                    has_func_value = true;
                }
                match &s.node {
                    Stmt::Assign {
                        target: LValue::Elem { name, indices },
                        ..
                    } => {
                        if let Some(b) = syms.block(key4(name)) {
                            block_rank[b as usize] = block_rank[b as usize].max(indices.len());
                        }
                    }
                    Stmt::AssignMulti { name, indices, .. } => {
                        if let Some(b) = syms.block(key4(name)) {
                            block_rank[b as usize] = block_rank[b as usize].max(indices.len());
                        }
                    }
                    Stmt::Struktura { dims, names } => {
                        for n in names {
                            if let Some(b) = syms.block(key4(n)) {
                                block_rank[b as usize] = block_rank[b as usize].max(dims.len());
                            }
                        }
                    }
                    _ => {}
                }
                for e in stmt_exprs(&s.node) {
                    for op in &self.code.exprs[e.id as usize] {
                        if let Op::Elem { id, argc, .. } = op {
                            block_rank[*id as usize] = block_rank[*id as usize].max(*argc as usize);
                        }
                        if let Op::Call(c) = op {
                            match &c.target {
                                CallTarget::Fixed(FuncRef::Unit(u)) => callees.push(*u),
                                CallTarget::Dynamic => dyn_calls = true,
                                CallTarget::Fixed(FuncRef::Std(_)) => {}
                            }
                            note_specs(&c.specs, &mut func_actuals);
                        }
                    }
                }
                if let Stmt::Podstaw { call } | Stmt::Operacyjna { call, .. } = &s.node {
                    let (name, specs): (Option<&Name>, Vec<ArgSpec>) = match call.items.last() {
                        Some(Item::UserCall { name, args }) => (Some(name), args.clone()),
                        Some(Item::Index { name, argc })
                        | Some(Item::Call { func: name, argc }) => {
                            (Some(name), vec![ArgSpec::Expr; *argc])
                        }
                        Some(Item::Var(name)) => (Some(name), Vec::new()),
                        _ => (None, Vec::new()),
                    };
                    if let Some(n) = name {
                        if unit.proto.formal_funcs.contains(&n.key3()) {
                            dyn_calls = true;
                        } else if let Some(&u) = ch.by_name.get(&n.key3()) {
                            callees.push(u);
                        }
                    }
                    note_specs(&specs, &mut func_actuals);
                }
            }
            views.push(K1View {
                by_name: Rc::clone(&by_name),
                block_rank,
                callees,
                dyn_calls,
                func_actuals,
                has_func_value,
                blocks,
                pool_len: self.mem.len() - shift,
                chapter_len: 0,
                pool_top: self.pool_top - shift,
                tables: tables.clone(),
                zero_flt: zero_flt.clone(),
                conditional: self.conditional.allows(ch.number),
                chapter_number: ch.number,
                programs: self.programs,
                start: unit.start,
                end: unit.end,
                exprs: Rc::clone(&exprs),
                targets: Rc::clone(&targets),
                var_names: (0..syms.var_count() as u32)
                    .map(|s| syms.var_key(s).text())
                    .collect(),
                var_int: (0..syms.var_count() as u32)
                    .map(|s| unit.proto.declared.contains(&syms.var_key(s)))
                    .collect(),
                mode: self.mode,
                header_keys: self.keys_from_header.then_some(self.keys),
                inits: Rc::clone(&inits),
                loop_spans: Rc::clone(&loop_spans),
                name: unit.name.clone(),
                args: unit.args.iter().map(formal).collect(),
                results: unit.results.iter().map(formal).collect(),
                sas_names: unit.sas_names.clone(),
                formal_funcs: unit.proto.formal_funcs.clone(),
                declared: unit.proto.declared.clone(),
                var_slots: (0..syms.var_count() as u32)
                    .map(|s| (syms.var_key(s), s))
                    .collect(),
                block_names: (0..unit.proto.blocks.len() as u32)
                    .map(|b| syms.block_key(b))
                    .collect(),
                block_ids: (0..unit.proto.blocks.len() as u32)
                    .map(|b| (syms.block_key(b), b))
                    .collect(),
                labels: unit.proto.labels.clone(),
            });
        }
        // Pole danych rozdziału: do wierzchołka bloków programu głównego, nad nim tablice i bloki
        // podprogramów (`ChapterPlan::place`).
        let mut len = self.pool_top - shift;
        for v in &views {
            for b in v.blocks.iter().filter(|b| !b.formal) {
                let w = b.dims.iter().product::<usize>() * if b.int { 1 } else { 2 };
                len = len.max(b.rel + w);
            }
        }
        for (a, w) in &tables {
            len = len.max(a + w.len());
        }
        for &(a, n) in &zero_flt {
            len = len.max(a + n);
        }
        for v in &mut views {
            v.chapter_len = len;
        }
        views
    }
}

/// Tekst zdania `TEKST`: wiersze bez znaków nieistotnych na brzegach, sklejone bez NL [G 123].
pub(crate) fn tekst_of(lines: &[RawLine]) -> String {
    lines
        .iter()
        .map(|l| io_stmts::trim_insignificant(&l.text))
        .collect()
}

/// Tekst zdania `TEKST WIERSZY`: wszystkie znaki, każdy wiersz kończy NL [G 125].
pub(crate) fn tekst_wierszy_of(lines: &[RawLine]) -> String {
    lines.iter().map(|l| format!("{}\n", l.text)).collect()
}

/// Nazwa rodzaju zdania do komunikatów (nazwa wariantu AST wielkimi literami, np. `POWTORZ`).
pub(crate) fn stmt_label(s: &Stmt) -> String {
    if let Stmt::Unsupported { kind, .. } = s {
        return format!("{kind:?}").to_uppercase();
    }
    let dbg = format!("{s:?}");
    let end = dbg
        .find(|c: char| !c.is_alphanumeric())
        .unwrap_or(dbg.len());
    dbg[..end].to_uppercase()
}
