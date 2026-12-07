//! Widok wyników analizy interpretera dla kompilatora (`crate::compile`, docs/kompilator.md §4).
//!
//! Kompilator nie powtarza analizy statycznej: buduje [`Interp`] (te same błędy translacji),
//! a stąd bierze postać pośrednią wyrażeń ([`Op`] w RPN), sloty zmiennych i etykiety. Moduł
//! zawęża to do prostych typów `pub(crate)`, żeby wnętrze interpretera zostało prywatne.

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
    Other(String),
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
}

/// Dane programu o jednym rozdziale i jednym programie głównym potrzebne generatorowi.
pub(crate) struct K1View {
    /// Liczba rozdziałów i jednostek w pierwszym rozdziale.
    pub chapters: usize,
    pub units: usize,
    /// Numer pierwszego rozdziału, `KONIEC : n` i liczba wykonań `PROBLEM : … PROGRAM`.
    pub chapter_number: u32,
    pub start_number: Option<u32>,
    pub programs: usize,
    /// Zakres zdań programu głównego pierwszego rozdziału `[start, end)`.
    pub start: usize,
    pub end: usize,
    /// Operacje po numerze wyrażenia (`Expr::id`).
    pub exprs: Vec<Vec<K1Op>>,
    /// Cel przypisania po numerze wyrażenia po prawej stronie.
    pub targets: Vec<K1Tgt>,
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
    pub pool_top: usize,
    pub tables: Vec<(usize, Vec<u32>)>,
    pub zero_flt: Vec<(usize, usize)>,
    /// Zasięgi `POWTORZ` [05 §6.2]: inicjalizacje po zdaniu z gwiazdką `(POWTORZ, po_etykiecie)`
    /// (kolejność: od zewnętrznego) i zasięgi
    /// `(początek, POWTORZ)`, do których wnętrza należy zdanie.
    pub inits: Vec<Vec<(usize, bool)>>,
    pub loop_spans: Vec<Vec<(usize, usize)>>,
    var_slots: HashMap<NameKey, u32>,
    block_names: HashSet<NameKey>,
    block_ids: HashMap<NameKey, u32>,
    labels: HashMap<NameKey, usize>,
}

impl K1View {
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

    /// Numer bloku o danej nazwie.
    pub(crate) fn block_id(&self, n: &Name) -> Option<u32> {
        self.block_ids.get(&key4(n)).copied()
    }

    /// Indeks zdania z etykietą (istnienie etykiet sprawdziła analiza).
    pub(crate) fn label(&self, id: NameKey) -> Option<usize> {
        self.labels.get(&id).copied()
    }
}

fn k1_op(op: &Op) -> K1Op {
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
            f: f @ (StdFn::Chr | StdFn::Btm | StdFn::Unsupported(_)),
            ..
        } => K1Op::Other(format!("funkcja {}", f.name())),
        Op::Std { f, argc } => K1Op::Std { f: *f, argc: *argc },
        Op::Block0(id) => K1Op::Block0(*id),
        Op::Elem { id, argc, .. } => K1Op::Elem {
            id: *id,
            argc: *argc,
        },
        Op::ElmBlock(id) => K1Op::Elm(*id),
        Op::AdrBlock(id) => K1Op::Adr(*id),
        Op::ElmOne => K1Op::ElmOne,
        Op::Sum(s) => K1Op::Other(if s.product { "ILN" } else { "SUM" }.into()),
        Op::Call(c) => K1Op::Other(format!("wywołanie funkcji definiowanej {}", c.name)),
    }
}

impl Interp<'_> {
    /// Widok dla kompilatora: pierwszy rozdział, program główny.
    pub(crate) fn k1_view(&self) -> K1View {
        let ch = &self.chapters[0];
        let unit = &ch.units[0];
        let syms = &unit.proto.syms;
        let tgt = |t: &Tgt| match t {
            Tgt::Slot { slot, int } => K1Tgt::Slot {
                slot: *slot,
                int: *int,
            },
            Tgt::Block { id, .. } => K1Tgt::Block { id: *id },
            Tgt::Elem { id, .. } => K1Tgt::Elem { id: *id },
            Tgt::None => K1Tgt::Other("nieznany cel".into()),
        };
        let shift = self.pool_shift;
        let blocks: Vec<K1Block> = (0..unit.proto.blocks.len() as u32)
            .map(|b| {
                let d = &unit.proto.blocks[b as usize];
                K1Block {
                    name: syms.block_key(b).text(),
                    int: d.int,
                    dims: d.dims.clone(),
                    rel: d.base.wrapping_sub(shift),
                    has_struct: !unit.proto.struct_stmts[b as usize].is_empty(),
                }
            })
            .collect();
        K1View {
            blocks,
            pool_len: self.mem.len() - shift,
            pool_top: self.pool_top - shift,
            tables: ch
                .tables
                .iter()
                .filter(|(a, _)| *a >= shift)
                .map(|(a, w)| (a - shift, w.clone()))
                .collect(),
            zero_flt: ch
                .zero_flt
                .iter()
                .filter(|(a, _)| *a >= shift)
                .map(|&(a, n)| (a - shift, n))
                .collect(),
            chapters: self.chapters.len(),
            units: ch.units.len(),
            chapter_number: ch.number,
            start_number: self.start_number,
            programs: self.programs,
            start: unit.start,
            end: unit.end,
            exprs: self
                .code
                .exprs
                .iter()
                .map(|v| v.iter().map(k1_op).collect())
                .collect(),
            targets: self.code.targets.iter().map(tgt).collect(),
            var_names: (0..syms.var_count() as u32)
                .map(|s| syms.var_key(s).text())
                .collect(),
            var_int: (0..syms.var_count() as u32)
                .map(|s| unit.proto.declared.contains(&syms.var_key(s)))
                .collect(),
            mode: self.mode,
            header_keys: self.keys_from_header.then_some(self.keys),
            inits: self.inits.clone(),
            loop_spans: self.loop_spans.clone(),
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
        }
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
