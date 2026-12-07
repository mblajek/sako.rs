//! Interpreter SAKO, kamienie M1–M2 (docs/interpreter.md §2.5, §8.2): zdania sterujące,
//! arytmetyka całkowita ([`Int24`]) i ułamkowa ([`Flt48`]), `DRUKUJ (a1[,a2[,a3]])`, `TEKST`,
//! `LINIA`, `SPACJA`, `STRONA`, `CZYTAJ` zmiennych prostych, `NIWELUJ NADMIARY`.
//!
//! M3: `POWTORZ` z gwiazdkami [05 §6], `GDY KLUCZ` [05 §8], przypisanie wielokrotne [05 §2.2],
//! bloki i płaska pamięć, funkcje elementarne [04 §4.2], `TABLICA OKTALNA`, `CZYTAJ`/`DRUKUJ
//! OKTALNIE`, `CZYTAJ`/`DRUKUJ WIERSZ`, zdania logiczne `a [ b` [04 §5, 07 §3.6, §4.4–4.6].
//!
//! M4 (część pierwsza, moduł `units`): podprogramy, funkcje definiowane, formuły operacyjne,
//! `PODSTAW`, `WROC`, rozdziały i `IDZ DO ROZDZIALU` [08].
//!
//! Rdzeń nie używa `std::io`: wejście i wyjście to traity [`Input`] i [`Output`].
//! Wszystko, czego nie umie jeszcze (taśmy magnetyczne…), kończy wykonanie błędem [`ErrorKind::Unsupported`], odróżnialnym od
//! błędu programu.

mod analysis;
mod arith;
mod callplan;
mod code;
mod error;
mod eval;
mod exec;
mod io_stmts;
mod k1;
mod stmt_walk;
mod typecheck;

use analysis::{analyze_unit, header_keys, overflow_mode, UnitStatic};
use code::{CallTarget, CodeTable, Compiler, Op, StdFn, SumOp, Tgt, VarRef};
use error::{translator_error, unsupported};
pub use error::{ErrorKind, RunError, SoftError, Termination};
use io_stmts::{put_lines_verbatim, read_number, trim_insignificant};
use stmt_walk::{stmt_exprs, stmt_name, stmt_names};
use typecheck::Ty;

mod format;
mod io;
mod memory;
mod units;

pub(crate) use arith::{
    binary as arith_binary, convert as arith_convert, elem_result as arith_elem_result,
    std_check_args, std_eval, Env,
};
pub(crate) use code::StdFn as StdFnId;
pub(crate) use error::{flt_error, program_error};
pub(crate) use format::fmt_int;
pub use io::{Input, Output, StringInput};
pub(crate) use io_stmts::{print_value as print_value_fn, read_number as read_number_value};
pub(crate) use k1::{
    stmt_label, tekst_of, tekst_wierszy_of, K1Block, K1Call, K1Formal, K1Op, K1Sum, K1Target,
    K1Tgt, K1View,
};
pub(crate) use memory::{logic_eval, read_block_values};
mod dbl;
pub(crate) use dbl::is_dbl_function;
mod drum;
mod system;
mod tape;
pub use drum::{DEFAULT_DRUM_WORDS, DRUM_OUT_OF_RANGE_IS_ERROR, MAX_DRUM_WORDS};
pub use tape::{
    MemoryReelStore, ReelStore, Tape, TapeBlock, DEFAULT_TAPE_WORDS, TAPE_BLOCK_WORDS,
    TAPE_ERROR_IS_FATAL,
};

mod sas;
mod sas_macros;
pub use crate::hcode::{cause_number, DEFAULT_ERROR_CAUSE};
use memory::{parse_octal_value, plan_chapter, BlockDecl, UnitIn};
pub use memory::{IL_IS_FATAL, MAX_POOL_WORDS, OUT_OF_POOL_IS_ERROR};
pub use sas::{SAS_FLOAT_TRAPS_SAKO, SAS_LIST_CUMULATIVE, SAS_SHARES_OVERFLOW, SYS_WORDS};
pub use system::POST_MORTEM_BLOCK_LIMIT;
use system::{header_conditional, header_programs, Conditional};
use units::{fkey, split, BlockId, Chapter, Ctx, Flow, Io, Unit, UnitSpan};
pub use units::{MAX_CHAPTERS, RECURSION_IS_ERROR, STRICT_TYPES, UNSET_VALUE_IS_ERROR};

use crate::ast::*;
use crate::hcode::HCode;
use crate::kw6;
use crate::lexer::NumKind;
use crate::num::decimal::{
    format_fixed, format_float, parse_data_number, parse_flt_literal, DataNumber, PrintError,
};
use crate::num::elem::{self, ElemError};
use crate::num::flt48::{Flt48, FltError, OverflowMode};
use crate::num::int24::{Int24, OverflowFlag, PowError};
use crate::num::octal;
use crate::source::RawLine;
use crate::zam41::cpu::Cpu;
/// Szybki, niekryptograficzny hasher (FxHash) dla map nazw i indeksów: klucze pochodzą z
/// programu, nie od przeciwnika, a domyślny SipHash dominował koszt odczytu zmiennej.
#[derive(Default, Clone, Copy)]
pub(super) struct FxHasher(u64);

impl std::hash::Hasher for FxHasher {
    fn write(&mut self, bytes: &[u8]) {
        const K: u64 = 0x517c_c1b7_2722_0a95;
        for &b in bytes {
            self.0 = (self.0.rotate_left(5) ^ u64::from(b)).wrapping_mul(K);
        }
    }
    fn write_u32(&mut self, n: u32) {
        self.0 = (self.0.rotate_left(5) ^ u64::from(n)).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn write_usize(&mut self, n: usize) {
        self.0 = (self.0.rotate_left(5) ^ n as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn finish(&self) -> u64 {
        // Jedno mnożenie daje dobre bity tylko u góry, a tablica indeksuje dolnymi; klucze nazw
        // mają zera w młodszych bitach (krótkie nazwy), więc obracamy wynik.
        self.0.rotate_left(26)
    }
}

type FxBuild = std::hash::BuildHasherDefault<FxHasher>;
type HashMap<K, V> = std::collections::HashMap<K, V, FxBuild>;
type HashSet<K> = std::collections::HashSet<K, FxBuild>;
use std::fmt;
use std::rc::Rc;

/// Wartość na stosie wyrażenia i w zmiennej: całkowita albo ułamkowa [03 §5, §6].
#[derive(Clone, Copy, Debug)]
pub(crate) enum Value {
    Int(Int24),
    Flt(Flt48),
}

impl Value {
    /// Sprowadzenie do postaci ułamkowej bez zmiany wartości [G 62].
    pub(crate) fn to_flt(self) -> Flt48 {
        match self {
            Value::Int(i) => Flt48::from_int24(i),
            Value::Flt(f) => f,
        }
    }

    pub(crate) fn is_negative(self) -> bool {
        match self {
            Value::Int(i) => i.is_negative() && !i.is_zero(),
            Value::Flt(f) => f.is_negative() && !f.is_zero(),
        }
    }
}

/// Znak `SGN(X,Y)` dla `Y = 0`: `|X|·sgn 0` dałoby 0, ale konwencja (np. Fortran) daje `+|X|`.
// G 304 nie mówi, co dla Y = 0 (brak numeru w pytania-otwarte): przyjęto `+|X|`.
const SGN_ZERO_GIVES_ZERO: bool = false;

/// Dojście do `KONIEC` bez `STOP`: traktujemy jak normalne zakończenie (nie błąd).
// PO 3.1 — decyzja: jak `STOP` z przyczyną zakończenia; zmiana na `true` robi z tego błąd.
pub const KONIEC_WITHOUT_STOP_IS_ERROR: bool = false;

/// Skok z zewnątrz na zdanie wewnątrz zasięgu `POWTORZ` (za zdaniem wskaźnika `*)`) omija
/// `i = j`, więc zmienna sterująca nie ma wartości początkowej; G nazywa to „niedozwolonym”
/// [G 94 wniosek 4, G 98, 05 §6.2], ale nie podaje błędu translacji: `false` = bez kontroli.
// PO: brak numeru; przyjęto błąd wykonania.
pub const JUMP_INTO_LOOP_IS_ERROR: bool = true;

/// `CALKOWITE : Z` po użyciu `Z`. G 65 mówi, że `Z` przed deklaracją (ułamkowa, z wartością) i po
/// niej (całkowita, bez wartości) to dwie różne wielkości, ale nazywa przykład błędnym („błąd
/// programisty”), a SB 36 pisze „musi być przed użyciem”; przypadki z książek (`deklaracje/
/// g-deklaracje` #10, `wejscie/sb-czytaj` #3) oczekują odrzucenia programu [G 65, SB 36, 06 §2.3].
/// `true` (domyślnie) = odrzucamy program; `false` = dwie zmienne, rozdzielone w czasie translacji
/// po tekstowej kolejności zdań w jednostce (`crate::versions`). Zakres `false`: tylko zmienne
/// proste; deklaracja bloku, funkcji lub nazwy formalnej po użyciu zostaje błędem [G 68, G 80].
// PO: brak numeru; zob. docs/interpreter.md §6.2.
pub const DECLARE_AFTER_USE_IS_ERROR: bool = true;

/// Liczba kluczy rejestru kluczy ZAM-41: 0..=23 [G 105, 05 §8].
pub const KEY_COUNT: u8 = 24;

/// Numer błędu translatora dla złej listy kluczy [G 249, 381].
pub const KEY_LIST_ERROR: u32 = 206;

/// Lista numerów kluczy `n1,n2,…` (czołówka `KLUCZE`, opcja `klucze=` pliku konfiguracji)
/// [G 249, 10 §2.4]; każdy numer 0..=23; zły numer to błąd translatora [`KEY_LIST_ERROR`].
pub fn parse_key_list(text: &str) -> Result<Vec<u8>, String> {
    let mut keys = Vec::new();
    for part in text.split(',') {
        let t: String = part.chars().filter(|c| !c.is_whitespace()).collect();
        if t.is_empty() {
            continue;
        }
        match t.parse::<u8>() {
            Ok(n) if n < KEY_COUNT => keys.push(n),
            _ => return Err(format!("zły numer klucza „{t}” (0..23)")),
        }
    }
    Ok(keys)
}

/// Domyślny limit kroków (ochrona przed pętlą nieskończoną).
pub const DEFAULT_MAX_STEPS: u64 = 50_000_000;

/// Zewnętrzne przerwanie programu (limit czasu): wywołanie zwrotne gospodarza, sprawdzane co
/// 1024 kroki. Zwraca `Some(komunikat)`, gdy program ma się zakończyć przyczyną 513 [10 §3.4].
/// Rdzeń nie mierzy czasu sam (`Instant` nie działa w `wasm32-unknown-unknown`).
#[derive(Clone)]
pub struct AbortCheck(pub Rc<dyn Fn() -> Option<String>>);

impl std::fmt::Debug for AbortCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AbortCheck")
    }
}

/// Klucz zmiennej lub bloku (4 znaki) jako liczba.
fn key4(n: &Name) -> NameKey {
    n.key4()
}

pub struct Interp<'p> {
    prog: &'p Program,
    /// Aktywny kontekst: jednostka (program główny lub podprogram) właśnie wykonywana.
    ctx: Box<Ctx>,
    /// Konteksty pozostałych jednostek bieżącego rozdziału (wpis aktywnej jest pusty).
    // `Box`: przełączenie jednostki zamienia wskaźniki, nie kopiuje całego `Ctx` (wywołania).
    #[allow(clippy::vec_box)]
    ctxs: Vec<Box<Ctx>>,
    chapters: Vec<Chapter>,
    /// Indeks bieżącego rozdziału i jednostki w nim (0 = program główny).
    cur_ch: usize,
    cur_unit: usize,
    /// Podprogramy w trakcie wykonania: wywołanie aktywnego to rekurencja [PO 6.1].
    active: Vec<bool>,
    /// Wartość funkcji ustawiona zdaniem `n ( ) = a` [G 207].
    ret: Option<Value>,
    /// Powód przerwania wywołania zagnieżdżonego (`STOP` w podprogramie).
    halt: Option<Flow>,
    /// Numer rozdziału startowego z `KONIEC : n` [G 219].
    start_number: Option<u32>,
    steps: u64,
    /// Wyrażenia skompilowane (`Expr::id` → operacje), zob. [`code`].
    code: Rc<CodeTable>,
    /// Bufor stosu wartości `eval` (zob. tamże).
    eval_stacks: Vec<Vec<Value>>,
    /// `NIWELUJ NADMIARY` z czołówki [03 §7.2, G 253]; brak zdania = `NIE`.
    mode: OverflowMode,
    overflow: OverflowFlag,
    soft_errors: Vec<SoftError>,
    /// Komunikaty dla konsoli operatora (osobno od wydruku programu).
    console_log: String,
    max_steps: u64,
    /// Przerwanie z zewnątrz (limit czasu), sprawdzane co 1024 kroki.
    abort: Option<AbortCheck>,
    /// Rejestr kluczy: bit `n` = klucz `n` w stanie 1 [G 105].
    keys: u32,
    /// Czołówka miała `KLUCZE`: ma pierwszeństwo przed [`Interp::set_default_keys`] [10 §2.4].
    keys_from_header: bool,
    /// Indeks zdania z gwiazdką → zdania `POWTORZ` (kolejność: od zewnętrznego), inicjalizowane
    /// przy wejściu przez przejście (`pre`) albo także przez skok na etykietę (`post`).
    /// Wpis `(POWTORZ, po_etykiecie)`; kolejność: od zewnętrznego.
    /// Wektor po indeksie zdania (puste wpisy dla zdań bez gwiazdki).
    inits: Vec<Vec<(usize, bool)>>,
    /// Indeks zdania `POWTORZ` → indeks zdania z początkiem zasięgu (etykieta `e1`);
    /// `usize::MAX` dla innych zdań.
    loop_start: Vec<usize>,
    /// Dla każdego zdania: zasięgi `POWTORZ` `(początek, POWTORZ)`, do których wnętrza ono należy
    /// (`pc > początek && pc <= POWTORZ`); do sprawdzenia skoku z zewnątrz.
    loop_spans: Vec<Vec<(usize, usize)>>,
    /// Dla każdego zdania: czy trzeba wejść w wolną ścieżkę (`conditional`, inicjalizacje).
    stmt_special: Vec<bool>,
    /// Płaska pamięć bloków w słowach 24-bitowych [06 §10.1].
    mem: Vec<u32>,
    /// Wierzchołek pola bloków programu głównego; bloki główne leżą poniżej [06 §6.3].
    pool_top: usize,
    /// Słowa przed polem bloków (`shift` przydziału pamięci); kompilator liczy od niego adresy względne.
    pool_shift: usize,
    /// Procesor ZAM-41 wstawek SAS; rejestry trwają między wstawkami [§3.7].
    cpu: Cpu,
    /// Indeks zdania `JEZYK SAS` → ułożona wstawka.
    sas_inserts: HashMap<usize, sas::PlacedInsert>,
    /// Adresy zastępcze funkcji w ramkach podprogramów (wstawki, etap 2).
    sas_surr: sas::Surrogates,
    /// Adres znacznika makrorozkazu → makro (z asemblacji wstawek, interpreter.md §3.7 etap 3).
    sas_macros: HashMap<usize, crate::sas::Macro>,
    /// Indeks wykonywanego zdania (wymiary `STRUKTURA` zależą od położenia w tekście).
    cur: usize,
    /// Bęben: słowa 24-bitowe, trwa między rozdziałami i wykonaniami [09 §1].
    drum: Vec<u32>,
    /// Taśmy magnetyczne stacji 0–7: założona (bieżąca) szpula każdej stacji [09 §2].
    tapes: Vec<Tape>,
    /// Magazyn w pamięci: komplety szpul stacji bez magazynu zewnętrznego; miejsce szpuli
    /// założonej na stacji jest w nim puste, bo szpula leży w `tapes[s]`.
    mem_reels: MemoryReelStore,
    /// Magazyn zewnętrzny (np. pliki w CLI) i liczba szpul kompletu każdej stacji, którą obsługuje
    /// (0 = stacja w magazynie pamięciowym).
    ext_reels: Option<Box<dyn ReelStore>>,
    ext_kit: Vec<usize>,
    /// Czy szpula `tapes[s]` jest założona z magazynu zewnętrznego (do zwolnienia na końcu).
    ext_mounted: Vec<bool>,
    reel_cur: Vec<usize>,
    /// `URUCHAMIANIE`: które zdania warunkowe są tłumaczone [10 §2.3].
    conditional: Conditional,
    /// Liczba wykonań programu (`PROGRAM` w `PROBLEM`) [10 §1.1].
    programs: usize,
    /// Tryb diagnostyczny: przyczyna zakończenia i POST MORTEM po wykonaniu [10 §3.4].
    postmortem: bool,
    /// Zapamiętane parametry `DRD` [03 §8.4, G 319].
    drd: dbl::DrdParams,
    /// Reszta wiersza wejścia czytanego przez `CZD` [03 §8.3].
    czd_buf: dbl::CzdBuf,
}

impl<'p> Interp<'p> {
    /// Analiza statyczna (rozdziały, podprogramy, deklaracje, etykiety, typy) i przygotowanie do
    /// uruchomienia. Każda jednostka jest analizowana osobno [G 193, 08 §4.6].
    pub fn new(prog: &'p Program) -> Result<Self, RunError> {
        let (spans, start_number) = split(prog)?;
        // Translacja warunkowa jest nieobsługiwana (wykrywa ją wykonanie).
        let mode = overflow_mode(prog)?;
        let header_keys = header_keys(prog)?;
        // Analiza jednostek: deklaracje, etykiety, parowanie `POWTORZ`.
        let mut inits: HashMap<usize, Vec<(usize, bool)>> = HashMap::default();
        let mut loop_start: HashMap<usize, usize> = HashMap::default();
        let mut statics: Vec<Vec<UnitStatic>> = Vec::new();
        for ch in &spans {
            let mut v = Vec::new();
            for u in &ch.units {
                v.push(analyze_unit(prog, u, &mut inits, &mut loop_start)?);
            }
            statics.push(v);
        }
        // Najpierw zewnętrzny (późniejszy POWTORZ), potem wewnętrzny; kolejność PO 6 [05 §6.6].
        for v in inits.values_mut() {
            v.reverse();
        }
        let n_sent = prog.sentences.len();
        let mut inits_v: Vec<Vec<(usize, bool)>> = vec![Vec::new(); n_sent];
        for (k, v) in inits {
            inits_v[k] = v;
        }
        let mut loop_start_v = vec![usize::MAX; n_sent];
        let mut loop_spans: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n_sent];
        for (&p, &st) in &loop_start {
            loop_start_v[p] = st;
            for sp in loop_spans.iter_mut().take(p + 1).skip(st + 1) {
                sp.push((st, p));
            }
        }
        let stmt_special: Vec<bool> = prog
            .sentences
            .iter()
            .enumerate()
            .map(|(i, s)| s.conditional || !inits_v[i].is_empty())
            .collect();
        let mut literals = HashMap::default();
        for s in &prog.sentences {
            for e in stmt_exprs(&s.node) {
                for it in &e.items {
                    if let Item::Num(n) = it {
                        if n.kind != NumKind::Int {
                            let v = parse_flt_literal(&n.text).map_err(|err| {
                                program_error(
                                    s.line,
                                    None,
                                    format!("błędny literał ułamkowy {}: {err:?}", n.text),
                                )
                            })?;
                            literals.insert(n.text.clone(), v);
                        }
                    }
                }
            }
        }
        // Przydział pamięci: wspólny wierzchołek pola bloków programów głównych wszystkich
        // rozdziałów, więc te same deklaracje `BLOK` dają te same adresy [G 216, 08 §6.6].
        let mut plans = Vec::new();
        for (ch, sts) in spans.iter().zip(&statics) {
            let ins: Vec<UnitIn<'_>> = ch
                .units
                .iter()
                .zip(sts)
                .map(|(u, st)| UnitIn {
                    start: u.start,
                    end: u.end,
                    declared: &st.declared,
                    formal_blocks: u
                        .args
                        .iter()
                        .chain(&u.results)
                        .filter(|f| f.kind == FormalKind::Block)
                        .map(|f| key4(&f.name))
                        .collect(),
                })
                .collect();
            plans.push(plan_chapter(prog, &ins)?);
        }
        let pool_top = plans
            .iter()
            .map(|p| p.main_block_words())
            .max()
            .unwrap_or(0);
        // Wstawki SAS: obszar SO, kody i zmienne przed polem bloków [§3.7].
        let sas_plan = sas::plan(prog, &spans, &statics, &plans)?;
        let shift = sas_plan.shift;
        let mut layouts = Vec::new();
        for plan in plans {
            layouts.push(plan.place(pool_top, shift)?);
        }
        let sas::Assembled {
            inserts,
            images,
            surr,
            macros,
        } = sas::assemble(sas_plan, &layouts)?;
        let pool_top = pool_top + shift;
        let mut chapters = Vec::new();
        let mut mem_len = pool_top;
        let mut table = CodeTable::default();
        let mut n_exprs = 0usize;
        for s in &prog.sentences {
            for e in stmt_exprs(&s.node) {
                n_exprs = n_exprs.max(e.id as usize + 1);
            }
        }
        table.exprs.resize_with(n_exprs, Vec::new);
        table.targets.resize(n_exprs, Tgt::None);
        table.formulas.resize_with(n_exprs, Default::default);
        table.logic.resize_with(prog.sentences.len(), || None);
        for (((ch, sts), mut lay), img) in spans.into_iter().zip(statics).zip(layouts).zip(images) {
            lay.tables.extend(img);
            mem_len = mem_len.max(lay.mem_len);
            let mut by_name: HashMap<NameKey, usize> = HashMap::default();
            for (i, u) in ch.units.iter().enumerate() {
                if let Some(n) = &u.name {
                    by_name.insert(n.key3(), i);
                }
            }
            let mut units = Vec::new();
            for ((u, st), ul) in ch.units.into_iter().zip(sts).zip(lay.units) {
                let UnitSpan {
                    start,
                    end,
                    name,
                    results,
                    args,
                } = u;
                let formal_funcs = args
                    .iter()
                    .filter(|f| f.kind == FormalKind::Func)
                    .map(|f| f.name.key3())
                    .collect();
                let sas_names = prog.sentences[start..end]
                    .iter()
                    .filter_map(|s| match &s.node {
                        Stmt::Sas { names, .. } => Some(names.iter().map(key4)),
                        _ => None,
                    })
                    .flatten()
                    .collect();
                let (mut syms, blocks, struct_stmts) = units::build_syms(
                    prog,
                    start,
                    end,
                    &[args.as_slice(), results.as_slice()].concat(),
                    ul.blocks,
                    ul.struct_stmts,
                );
                let mut cc = Compiler {
                    declared: &st.declared,
                    formal_funcs: &formal_funcs,
                    by_name: &by_name,
                    literals: &literals,
                    syms: &mut syms,
                    names: &mut table.names,
                };
                for (i, s) in prog.sentences[start..end].iter().enumerate() {
                    compile_stmt(
                        &mut cc,
                        &mut table.exprs,
                        &mut table.targets,
                        &s.node,
                        s.line,
                    )?;
                    table.logic[start + i] = match &s.node {
                        Stmt::LogicAssign { target, value } => {
                            cc.compile_logic(value, Some(target))
                        }
                        Stmt::FuncValueLogic { value, .. } => cc.compile_logic(value, None),
                        _ => None,
                    };
                }
                units.push(Unit {
                    name: name.map(|n| n.text),
                    start,
                    end,
                    results,
                    args,
                    sas_names,
                    proto: Ctx {
                        declared: st.declared,
                        labels: st.labels,
                        vars: vec![None; syms.var_count()],
                        syms: Rc::new(syms),
                        blocks,
                        struct_stmts,
                        formal_funcs,
                        ..Ctx::default()
                    },
                });
            }
            chapters.push(Chapter {
                number: ch.number,
                units,
                by_name,
                tables: lay.tables,
                zero_flt: lay.zero_flt,
            });
        }
        let mut it = Interp {
            prog,
            ctx: Box::default(),
            ctxs: Vec::new(),
            chapters,
            cur_ch: 0,
            cur_unit: 0,
            active: Vec::new(),
            ret: None,
            halt: None,
            start_number,
            steps: 0,
            code: Rc::new(table),
            eval_stacks: Vec::new(),
            mode,
            overflow: OverflowFlag::new(),
            soft_errors: Vec::new(),
            console_log: String::new(),
            max_steps: DEFAULT_MAX_STEPS,
            abort: None,
            keys: header_keys.unwrap_or(0),
            keys_from_header: header_keys.is_some(),
            inits: inits_v,
            loop_start: loop_start_v,
            loop_spans,
            stmt_special,
            mem: vec![0; mem_len],
            pool_top,
            pool_shift: shift,
            cpu: Cpu::default(),
            sas_inserts: inserts,
            sas_surr: surr,
            sas_macros: macros,
            cur: 0,
            drum: vec![0; DEFAULT_DRUM_WORDS],
            tapes: vec![Tape::default(); 8],
            mem_reels: MemoryReelStore::default(),
            ext_reels: None,
            ext_kit: vec![0; 8],
            ext_mounted: vec![false; 8],
            reel_cur: vec![0; 8],
            conditional: header_conditional(prog)?,
            programs: header_programs(prog),
            postmortem: false,
            drd: dbl::DrdParams::default(),
            czd_buf: dbl::CzdBuf::new(),
        };
        it.init_so_area();
        it.check_all()?;
        Ok(it)
    }

    /// Zmienia limit kroków.
    pub fn set_max_steps(&mut self, n: u64) {
        self.max_steps = n;
    }

    /// Ustawia wywołanie zwrotne przerwania (limit czasu mierzony przez gospodarza).
    pub fn set_abort_check(&mut self, check: Option<AbortCheck>) {
        self.abort = check;
    }

    /// Ustawia klucze domyślne (opcja CLI, plik konfiguracji); czołówka `KLUCZE` ma pierwszeństwo
    /// [docs/interpreter.md §5.1]. Domyślnie wszystkie klucze są w stanie 0.
    pub fn set_default_keys(&mut self, keys: &[u8]) {
        if !self.keys_from_header {
            self.keys = keys
                .iter()
                .filter(|&&k| k < KEY_COUNT)
                .fold(0, |r, k| r | (1 << k));
        }
    }

    /// Stan klucza `n` (0..=23) w rejestrze kluczy.
    pub fn key(&self, n: u8) -> bool {
        n < KEY_COUNT && self.keys & (1 << n) != 0
    }

    /// Stan wskaźnika nadmiaru stałoprzecinkowego [03 §7.1].
    pub fn overflow(&self) -> bool {
        self.overflow.is_set()
    }

    /// Błędy miękkie zgłoszone podczas wykonania (komunikatów z gwiazdkami nie drukujemy).
    /// Wszystkie komunikaty konsoli operatora z tego wykonania (poza wydrukiem programu).
    pub fn console_text(&self) -> &str {
        &self.console_log
    }

    /// Jedyne miejsce zgłaszania błędu miękkiego: program liczy dalej z wartością zastępczą [10 §3.2].
    pub(super) fn soft(&mut self, code: HCode, line: u32) {
        self.soft_errors.push(SoftError { code, line });
    }

    pub fn soft_errors(&self) -> &[SoftError] {
        &self.soft_errors
    }

    /// Wartość zmiennej całkowitej po wykonaniu (do testów).
    pub fn int_var(&self, name: &str) -> Option<i32> {
        match self.ctx.get_var(var_key(name)) {
            Some(Value::Int(v)) => Some(v.to_i32()),
            _ => None,
        }
    }

    /// Wartość zmiennej ułamkowej po wykonaniu (do testów).
    pub fn flt_var(&self, name: &str) -> Option<Flt48> {
        match self.ctx.get_var(var_key(name)) {
            Some(Value::Flt(v)) => Some(v),
            _ => None,
        }
    }
}

/// Kompiluje wyrażenia zdania do `exprs[Expr::id]`; wyrażenie-wywołanie (`PODSTAW`, formuła
/// operacyjna) bez ostatniego elementu, który rozstrzyga wykonanie zdania.
fn compile_stmt(
    cc: &mut Compiler<'_>,
    exprs: &mut [Vec<Op>],
    targets: &mut [Tgt],
    s: &Stmt,
    line: u32,
) -> Result<(), RunError> {
    for e in stmt_exprs(s) {
        if e.id == Expr::NO_ID {
            return Err(program_error(
                line,
                None,
                "wewnętrzny błąd: wyrażenie bez numeru",
            ));
        }
        let is_call = matches!(s, Stmt::Podstaw { call } | Stmt::Operacyjna { call, .. } if std::ptr::eq(call, e));
        let items = if is_call {
            &e.items[..e.items.len().saturating_sub(1)]
        } else {
            &e.items[..]
        };
        exprs[e.id as usize] = cc.compile_items(items);
    }
    match s {
        Stmt::Assign { target, value } => {
            targets[value.id as usize] = match target {
                LValue::Var(n) => cc.target_var(n),
                LValue::Elem { name, .. } => cc.target_elem(name),
            };
        }
        Stmt::Powtorz { var, start, .. } => {
            targets[start.id as usize] = cc.target_var(var);
        }
        _ => {}
    }
    Ok(())
}

/// Klucz zmiennej (4 znaki, wielkie litery) z nazwy podanej tekstem.
fn var_key(name: &str) -> NameKey {
    NameKey::from_text(name)
}

/// Wygodny skrót: parsuje, analizuje i uruchamia program tekstowy z danymi w pamięci.
/// Zwraca wydruk także przy błędzie wykonania (jako część wyniku).
pub fn run_source(source: &str, data: &str) -> (String, Result<Termination, RunError>) {
    let mut out = String::new();
    let prog = match crate::parser::parse_program(source) {
        Ok(p) => p,
        Err(e) => return (out, Err(e.into())),
    };
    let res = Interp::new(&prog).and_then(|mut it| {
        let mut inp = StringInput::new(data);
        it.run(&mut inp, &mut out)
    });
    (out, res)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_dbl;

#[cfg(test)]
mod tests_system;

#[cfg(test)]
mod tests_tape;

#[cfg(test)]
mod tests_sas;
#[cfg(test)]
mod tests_sas_macros;

#[cfg(test)]
mod tests_units;
