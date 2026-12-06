//! Interpreter SAKO, kamienie M1–M2 (docs/interpreter.md §2.5, §8.2): zdania sterujące,
//! arytmetyka całkowita ([`Int24`]) i ułamkowa ([`Flt48`]), `DRUKUJ (a1[,a2[,a3]])`, `TEKST`,
//! `LINIA`, `SPACJA`, `STRONA`, `CZYTAJ` zmiennych prostych, `NIWELUJ NADMIARY`.
//!
//! M3: `POWTORZ` z gwiazdkami [05 §6], `GDY KLUCZ` [05 §8], przypisanie wielokrotne [05 §2.2],
//! bloki i płaska pamięć, funkcje elementarne [04 §4.2], `TABLICA OKTALNA`, `CZYTAJ`/`DRUKUJ
//! OKTALNIE`, `CZYTAJ`/`DRUKUJ WIERSZ`, zdania logiczne `a [ b` [04 §5, 07 §3.6, §4.4–4.6].
//!
//! Rdzeń nie używa `std::io`: wejście i wyjście to traity [`Input`] i [`Output`].
//! Wszystko, czego nie umie jeszcze (funkcje elementarne = M3, bloki, `POWTORZ`,
//! podprogramy…), kończy wykonanie błędem [`ErrorKind::Unsupported`], odróżnialnym od
//! błędu programu.

mod format;
mod io;
mod memory;

pub use format::fmt_int;
pub use io::{Input, Output, StringInput};
use memory::{layout, parse_octal_value, BlockDecl};
pub use memory::{IL_IS_FATAL, MAX_POOL_WORDS, OUT_OF_POOL_IS_ERROR};

use crate::ast::*;
use crate::kw6;
use crate::lexer::{Keyword, NumKind};
use crate::num::decimal::{
    format_fixed, format_float, parse_data_number, parse_flt_literal, DataNumber, PrintError,
};
use crate::num::elem::{self, ElemError};
use crate::num::flt48::{Flt48, FltError, OverflowMode};
use crate::num::int24::{Int24, OverflowFlag, PowError};
use crate::num::octal;
use crate::source::RawLine;
use std::collections::{HashMap, HashSet};
use std::fmt;

/// Wartość na stosie wyrażenia i w zmiennej: całkowita albo ułamkowa [03 §5, §6].
#[derive(Clone, Copy, Debug)]
enum Value {
    Int(Int24),
    Flt(Flt48),
}

impl Value {
    /// Sprowadzenie do postaci ułamkowej bez zmiany wartości [G 62].
    fn to_flt(self) -> Flt48 {
        match self {
            Value::Int(i) => Flt48::from_int24(i),
            Value::Flt(f) => f,
        }
    }

    fn is_negative(self) -> bool {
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

/// Liczba kluczy rejestru kluczy ZAM-41: 0..=23 [G 105, 05 §8].
pub const KEY_COUNT: u8 = 24;

/// Lista numerów kluczy `n1,n2,…` (czołówka `KLUCZE`, opcja `klucze=` pliku konfiguracji)
/// [G 249, 10 §2.4]; każdy numer 0..=23, błąd 206 dla złego numeru.
pub fn parse_key_list(text: &str) -> Result<Vec<u8>, String> {
    let mut keys = Vec::new();
    for part in text.split(',') {
        let t: String = part.chars().filter(|c| !c.is_whitespace()).collect();
        if t.is_empty() {
            continue;
        }
        match t.parse::<u8>() {
            Ok(n) if n < KEY_COUNT => keys.push(n),
            _ => return Err(format!("zły numer klucza „{t}” (0..23), błąd 206")),
        }
    }
    Ok(keys)
}

/// Domyślny limit kroków (ochrona przed pętlą nieskończoną).
pub const DEFAULT_MAX_STEPS: u64 = 50_000_000;

/// Rodzaj błędu wykonania.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// M1 tego nie umie (to nie jest błąd programu).
    Unsupported,
    /// Błąd programu: typ, etykieta, błąd wykonania z Dodatku H…
    Program,
    /// Przekroczono limit kroków.
    StepLimit,
}

/// Błąd wykonania lub analizy statycznej.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunError {
    pub kind: ErrorKind,
    /// Dwuliterowy kod z Dodatku H (np. `BK`), gdy jest.
    pub code: Option<&'static str>,
    /// Wiersz źródła zdania (0 = nieznany).
    pub line: u32,
    pub message: String,
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "wiersz {}: ", self.line)?;
        if let Some(c) = self.code {
            write!(f, "[{c}] ")?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for RunError {}

/// Jak zakończył się program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Termination {
    /// `STOP` (z etykietą, gdy podana).
    Stop(Option<String>),
    /// `KONIEC`.
    Koniec,
    /// Koniec tekstu programu bez `KONIEC`.
    EndOfText,
}

/// Błąd „miękki” z Dodatku H: program liczy dalej z wartością zastępczą [10 §3.2].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoftError {
    pub code: &'static str,
    pub line: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ty {
    Int,
    Frac,
}

fn key4(n: &Name) -> String {
    n.key4().to_uppercase()
}

fn unsupported(line: u32, what: impl Into<String>) -> RunError {
    RunError {
        kind: ErrorKind::Unsupported,
        code: None,
        line,
        message: what.into(),
    }
}

fn program_error(line: u32, code: Option<&'static str>, msg: impl Into<String>) -> RunError {
    RunError {
        kind: ErrorKind::Program,
        code,
        line,
        message: msg.into(),
    }
}

/// Błąd wykonania działania ułamkowego: `ZN`/`ZP`/`ZZ`, przyczyna zakończenia 77 [G 390, 10 §3.2].
fn flt_error(e: FltError, line: u32) -> RunError {
    let what = match e {
        FltError::Overflow { .. } => "nadmiar zmiennoprzecinkowy",
        FltError::Underflow => "niedomiar zmiennoprzecinkowy",
        FltError::DivideByZero => "dzielenie przez zero ułamkowe",
    };
    program_error(
        line,
        Some(e.code()),
        format!("{what} (przyczyna 77, NIWELUJ NADMIARY: NIE)"),
    )
}

/// Czołówka: `NIWELUJ NADMIARY [: TAK|NIE]`; bez parametru `TAK`, bez zdania `NIE` [G 253].
fn overflow_mode(prog: &Program) -> Result<OverflowMode, RunError> {
    let mut mode = OverflowMode::Error;
    for h in &prog.header {
        let t: String = h
            .text
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_uppercase();
        // Zwrot rozpoznają pierwsze cztery litery [10 §3.1].
        if !t.starts_with("NIWE") {
            continue;
        }
        mode = match t.split_once(':').map(|(_, p)| p) {
            None | Some("") | Some("TAK") => OverflowMode::Saturate,
            Some("NIE") => OverflowMode::Error,
            Some(p) => {
                return Err(program_error(
                    h.line,
                    None,
                    format!("NIWELUJ NADMIARY: parametr „{p}” (oczekiwano TAK lub NIE)"),
                ))
            }
        };
    }
    Ok(mode)
}

/// Czołówka `KLUCZE [: n1,…]`: `None`, gdy zdania nie ma [G 249]. Rozpoznają 4 pierwsze litery.
fn header_keys(prog: &Program) -> Result<Option<u32>, RunError> {
    let mut found = None;
    for h in &prog.header {
        let t: String = h.text.chars().filter(|c| !c.is_whitespace()).collect();
        if !t.to_uppercase().starts_with("KLUC") {
            continue;
        }
        let list = t.split_once(':').map_or("", |(_, l)| l);
        let ks = parse_key_list(list).map_err(|m| program_error(h.line, None, m))?;
        found = Some(ks.iter().fold(0u32, |r, k| r | (1 << k)));
    }
    Ok(found)
}

/// Jak sterowanie wchodzi na zdanie: decyduje, które inicjalizacje zasięgów `POWTORZ` się wykonują.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    /// Kolejne zdanie lub `NASTEPNY`: wszystkie wskaźniki zasięgu.
    Fall,
    /// Skok na etykietę: tylko wskaźniki stojące po etykiecie [05 §6.2 p. 7, G 95].
    Jump,
    /// Powrót pętli `p` na etykietę `e1` rozwinięcia: tuż po jej `i = j`, więc inicjalizacje
    /// zasięgów wewnętrznych (późniejszych na liście) wykonują się znów [G 93, 05 §6.3].
    After(usize),
}

/// Interpreter jednego programu.
pub struct Interp<'p> {
    prog: &'p Program,
    /// Klucze (4 znaki) nazw zadeklarowanych `CALKOWITE` [06 §2].
    declared: HashSet<String>,
    /// Klucz etykiety → indeks zdania.
    labels: HashMap<String, usize>,
    vars: HashMap<String, Value>,
    /// Literały ułamkowe programu (tekst → wartość), sprawdzone przy analizie [03 §3.1.1].
    literals: HashMap<String, Flt48>,
    /// `NIWELUJ NADMIARY` z czołówki [03 §7.2, G 253]; brak zdania = `NIE`.
    mode: OverflowMode,
    overflow: OverflowFlag,
    soft_errors: Vec<SoftError>,
    max_steps: u64,
    /// Rejestr kluczy: bit `n` = klucz `n` w stanie 1 [G 105].
    keys: u32,
    /// Czołówka miała `KLUCZE`: ma pierwszeństwo przed [`Interp::set_default_keys`] [10 §2.4].
    keys_from_header: bool,
    /// Indeks zdania z gwiazdką → zdania `POWTORZ` (kolejność: od zewnętrznego), inicjalizowane
    /// przy wejściu przez przejście (`pre`) albo także przez skok na etykietę (`post`).
    /// Wpis `(POWTORZ, po_etykiecie)`; kolejność: od zewnętrznego.
    inits: HashMap<usize, Vec<(usize, bool)>>,
    /// Indeks zdania `POWTORZ` → indeks zdania z początkiem zasięgu (etykieta `e1`).
    loop_start: HashMap<usize, usize>,
    /// Bloki i tablice po kluczu (4 znaki) [06 §3, §4].
    blocks: HashMap<String, BlockDecl>,
    /// Płaska pamięć bloków w słowach 24-bitowych [06 §10.1].
    mem: Vec<u32>,
    /// Klucz bloku → indeksy zdań `STRUKTURA` w tekście [06 §5.4].
    struct_stmts: HashMap<String, Vec<usize>>,
    /// Indeks zdania `STRUKTURA` → klucz bloku → wymiary z ostatniego wykonania.
    struct_dims: HashMap<usize, HashMap<String, Vec<usize>>>,
    /// Indeks wykonywanego zdania (wymiary `STRUKTURA` zależą od położenia w tekście).
    cur: usize,
}

impl<'p> Interp<'p> {
    /// Analiza statyczna (deklaracje, etykiety, typy) i przygotowanie do uruchomienia.
    pub fn new(prog: &'p Program) -> Result<Self, RunError> {
        // Zasięg etykiet i typów zależy od rozdziałów i podprogramów (M4) [PO 3.4].
        for s in &prog.sentences {
            if let Stmt::Unsupported {
                kind:
                    UnsupportedKind::Keyword(
                        Keyword::Rozdzial | Keyword::Podprogram | Keyword::KoniecRozdzialu,
                    ),
                ..
            } = &s.node
            {
                return Err(unsupported(
                    s.line,
                    "rozdziały i podprogramy: nieobsługiwane (M4)",
                ));
            }
        }
        let mut declared = HashSet::new();
        for s in &prog.sentences {
            if let Stmt::Calkowite(items) = &s.node {
                for it in items {
                    match it {
                        DeclItem::Var(n) | DeclItem::Block(n) | DeclItem::Func(n) => {
                            declared.insert(key4(n));
                        }
                    }
                }
            }
        }
        // Deklaracja musi poprzedzać użycie [G 65, 06 §2.3].
        let mut used: HashSet<String> = HashSet::new();
        let mut blocks_seen: HashSet<String> = HashSet::new();
        for s in &prog.sentences {
            match &s.node {
                Stmt::Calkowite(items) => {
                    for it in items {
                        let (DeclItem::Var(n) | DeclItem::Block(n) | DeclItem::Func(n)) = it;
                        if used.contains(&key4(n)) {
                            return Err(program_error(
                                s.line,
                                None,
                                format!("CALKOWITE : {n} po użyciu tej nazwy (deklaracja musi poprzedzać użycie)"),
                            ));
                        }
                    }
                }
                // Blok deklarowany raz (78), nie po użyciu zmiennej o tej nazwie [G 68, 80].
                Stmt::Blok { names, .. } => {
                    for n in names {
                        let k = key4(n);
                        if !blocks_seen.insert(k.clone()) {
                            return Err(program_error(
                                s.line,
                                None,
                                format!("błąd translacji 78: blok {n} zadeklarowany powtórnie"),
                            ));
                        }
                        if !used.insert(k) {
                            return Err(program_error(
                                s.line,
                                None,
                                format!("BLOK {n} po użyciu zmiennej o tej nazwie (G 68)"),
                            ));
                        }
                    }
                }
                Stmt::Tablica { name, .. } | Stmt::TablicaOktalna { name, .. } => {
                    if !blocks_seen.insert(key4(name)) || !used.insert(key4(name)) {
                        return Err(program_error(
                            s.line,
                            None,
                            format!("błąd translacji 77: nazwa tablicy {name} już użyta"),
                        ));
                    }
                }
                other => stmt_names(other, &mut used),
            }
        }
        // Etykiety: klucz 4 znaki [G 42], unikalne [05 §1.3].
        let mut labels = HashMap::new();
        for (i, s) in prog.sentences.iter().enumerate() {
            for l in &s.labels {
                if labels.insert(l.key().to_uppercase(), i).is_some() {
                    return Err(program_error(
                        s.line,
                        None,
                        format!("etykieta „{}” zdefiniowana więcej niż raz", l.key()),
                    ));
                }
            }
        }
        let mode = overflow_mode(prog)?;
        let header_keys = header_keys(prog)?;
        // Parowanie `POWTORZ` ze wskaźnikami zasięgu: stos, najbliższy niesparowany [05 §6.2 p. 3].
        let mut inits: HashMap<usize, Vec<(usize, bool)>> = HashMap::new();
        let mut loop_start = HashMap::new();
        let mut stack: Vec<(usize, bool)> = Vec::new();
        for (i, s) in prog.sentences.iter().enumerate() {
            for k in 0..s.stars {
                stack.push((i, k >= s.stars - s.stars_after));
            }
            if matches!(s.node, Stmt::Powtorz { .. }) {
                let Some((start, post)) = stack.pop() else {
                    // Błąd translacji 10 [G 378].
                    return Err(program_error(
                        s.line,
                        None,
                        "błąd translacji 10: POWTORZ bez wskaźnika zasięgu (gwiazdki)",
                    ));
                };
                loop_start.insert(i, start);
                inits.entry(start).or_default().push((i, post));
            }
        }
        if let Some(&(i, _)) = stack.last() {
            // Błąd translacji 26 [G 379].
            return Err(program_error(
                prog.sentences[i].line,
                None,
                "błąd translacji 26: więcej gwiazdek niż zdań POWTORZ",
            ));
        }
        // Najpierw zewnętrzny (późniejszy POWTORZ), potem wewnętrzny; kolejność PO 6 [05 §6.6].
        for v in inits.values_mut() {
            v.reverse();
        }
        let mut literals = HashMap::new();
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
        let lay = layout(prog, &declared)?;
        let it = Interp {
            prog,
            declared,
            labels,
            vars: HashMap::new(),
            literals,
            mode,
            overflow: OverflowFlag::new(),
            soft_errors: Vec::new(),
            max_steps: DEFAULT_MAX_STEPS,
            keys: header_keys.unwrap_or(0),
            keys_from_header: header_keys.is_some(),
            inits,
            loop_start,
            blocks: lay.blocks,
            mem: lay.mem,
            struct_stmts: lay.struct_stmts,
            struct_dims: HashMap::new(),
            cur: 0,
        };
        it.check()?;
        Ok(it)
    }

    /// Zmienia limit kroków.
    pub fn set_max_steps(&mut self, n: u64) {
        self.max_steps = n;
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
    pub fn soft_errors(&self) -> &[SoftError] {
        &self.soft_errors
    }

    /// Wartość zmiennej całkowitej po wykonaniu (do testów).
    pub fn int_var(&self, name: &str) -> Option<i32> {
        match self.vars.get(&var_key(name)) {
            Some(Value::Int(v)) => Some(v.to_i32()),
            _ => None,
        }
    }

    /// Wartość zmiennej ułamkowej po wykonaniu (do testów).
    pub fn flt_var(&self, name: &str) -> Option<Flt48> {
        match self.vars.get(&var_key(name)) {
            Some(Value::Flt(v)) => Some(*v),
            _ => None,
        }
    }

    // ---------------------------------------------------------------- analiza statyczna

    fn is_int_name(&self, n: &Name) -> bool {
        self.declared.contains(&key4(n))
    }

    /// Typ wyrażenia (`None` = nieznany) z kontrolą typów argumentów funkcji standardowych
    /// [04 §4.2, §9.4; G 379: błędy translacji 23 i 30]. `/` i funkcje elementarne dają
    /// ułamkowe, `ENT`/`DIV`/`MOD` całkowite. Pętla po RPN ze stosem typów (bez rekurencji).
    fn typecheck(&self, e: &Expr, line: u32) -> Result<Option<Ty>, RunError> {
        let mut st: Vec<Option<Ty>> = Vec::new();
        for it in &e.items {
            match it {
                Item::Num(n) => st.push(Some(if n.kind == NumKind::Int {
                    Ty::Int
                } else {
                    Ty::Frac
                })),
                Item::Var(n) => st.push(Some(self.name_ty(n))),
                Item::Index { name, argc } => {
                    self.check_indices(name, &mut st, *argc, line)?;
                    st.push(Some(self.name_ty(name)));
                }
                Item::UserCall { name, args } => {
                    let n = args.iter().filter(|a| matches!(a, ArgSpec::Expr)).count();
                    st.truncate(st.len().saturating_sub(n));
                    st.push(Some(self.name_ty(name)));
                }
                // Nazwa zadeklarowanego bloku to element, nie funkcja [04 §9.1, review-M1 N6].
                Item::Call { func, argc } if self.blocks.contains_key(&key4(func)) => {
                    self.check_indices(func, &mut st, *argc, line)?;
                    st.push(Some(self.name_ty(func)));
                }
                Item::Call { func, argc } => {
                    let at = st.len().saturating_sub(*argc);
                    let args: Vec<Option<Ty>> = st.split_off(at);
                    let key = func.key3().to_uppercase();
                    let bad = |code: u8, what: &str| {
                        program_error(
                            line,
                            None,
                            format!("błąd translacji {code}: {what} (funkcja {key})"),
                        )
                    };
                    st.push(match key.as_str() {
                        "DIV" | "MOD" => {
                            if args.contains(&Some(Ty::Frac)) {
                                return Err(bad(
                                    30,
                                    "typ wyrażenia jest ułamkowy, a powinien być całkowity",
                                ));
                            }
                            Some(Ty::Int)
                        }
                        "ENT" => {
                            if args.contains(&Some(Ty::Int)) {
                                return Err(bad(
                                    23,
                                    "argument jest całkowity, a powinien być ułamkowy",
                                ));
                            }
                            Some(Ty::Int)
                        }
                        "ABS" | "SGN" => args.first().copied().flatten(),
                        // Całkowite tylko, gdy wszystkie argumenty całkowite [04 §4.2].
                        "MAX" | "MIN" => {
                            if args.iter().all(|a| *a == Some(Ty::Int)) {
                                Some(Ty::Int)
                            } else if args.contains(&Some(Ty::Frac)) {
                                Some(Ty::Frac)
                            } else {
                                None
                            }
                        }
                        "SIN" | "COS" | "TG" | "ASN" | "ACS" | "ATG" | "ARC" | "PWK" | "PWS"
                        | "LN" | "EXP" => Some(Ty::Frac),
                        _ => None,
                    });
                }
                Item::Neg { .. } | Item::Pos { .. } => {}
                Item::Bin { op, .. } => {
                    let r = st.pop().flatten();
                    let l = st.pop().flatten();
                    st.push(if *op == BinOp::Div {
                        Some(Ty::Frac)
                    } else {
                        match (l, r) {
                            (Some(Ty::Int), Some(Ty::Int)) => Some(Ty::Int),
                            (Some(Ty::Frac), _) | (_, Some(Ty::Frac)) => Some(Ty::Frac),
                            _ => None,
                        }
                    });
                }
            }
        }
        Ok(st.pop().flatten())
    }

    /// Zdejmuje typy indeksów elementu bloku; ułamkowy indeks to błąd translacji 30 [G 38, 379].
    fn check_indices(
        &self,
        name: &Name,
        st: &mut Vec<Option<Ty>>,
        argc: usize,
        line: u32,
    ) -> Result<(), RunError> {
        let at = st.len().saturating_sub(argc);
        let args = st.split_off(at);
        if self.blocks.contains_key(&key4(name)) && args.contains(&Some(Ty::Frac)) {
            return Err(program_error(
                line,
                None,
                format!("błąd translacji 30: indeks ułamkowy w {name}"),
            ));
        }
        Ok(())
    }

    fn name_ty(&self, n: &Name) -> Ty {
        if self.is_int_name(n) {
            Ty::Int
        } else {
            Ty::Frac
        }
    }

    fn need_int(&self, e: &Expr, line: u32, what: &str) -> Result<(), RunError> {
        if self.typecheck(e, line)? == Some(Ty::Frac) {
            return Err(program_error(
                line,
                None,
                format!("{what} musi być całkowite, a jest ułamkowe: {e}"),
            ));
        }
        Ok(())
    }

    /// Zmienna indeksowana wymaga zadeklarowanego bloku: błąd translacji 33 [G 380].
    fn need_block(&self, n: &Name, line: u32) -> Result<(), RunError> {
        if self.blocks.contains_key(&key4(n)) {
            Ok(())
        } else {
            Err(program_error(
                line,
                None,
                format!("błąd translacji 33: niezadeklarowany BLOK lub STRUKTURA {n}"),
            ))
        }
    }

    fn check_target(&self, t: &Target, line: u32) -> Result<(), RunError> {
        if let Target::Label(l) = t {
            if !self.labels.contains_key(&l.key().to_uppercase()) {
                return Err(program_error(
                    line,
                    None,
                    format!("brak zdania z etykietą „{}”", l.key()),
                ));
            }
        }
        Ok(())
    }

    /// Błędy wykrywane przed uruchomieniem: etykiety i typy parametrów [G 111–112, 118–121].
    fn check(&self) -> Result<(), RunError> {
        for s in &self.prog.sentences {
            let line = s.line;
            for e in stmt_exprs(&s.node) {
                self.typecheck(e, line)?;
            }
            match &s.node {
                Stmt::SkoczDo(t) => self.check_target(t, line)?,
                Stmt::Gdy { then_, else_, .. } | Stmt::GdyBylNadmiar { then_, else_ } => {
                    self.check_target(then_, line)?;
                    self.check_target(else_, line)?;
                }
                Stmt::GdyKlucz { key, then_, else_ } => {
                    self.need_int(key, line, "numer klucza w GDY KLUCZ")?;
                    self.check_target(then_, line)?;
                    self.check_target(else_, line)?;
                }
                // Wszystkie parametry jednego typu: błąd translacji 31 [G 93, 379].
                Stmt::Powtorz {
                    var,
                    start,
                    step,
                    limit,
                    ..
                } => {
                    let tys = [
                        Some(self.name_ty(var)),
                        self.typecheck(start, line)?,
                        self.typecheck(step, line)?,
                        self.typecheck(limit, line)?,
                    ];
                    let known: Vec<Ty> = tys.iter().flatten().copied().collect();
                    if known.windows(2).any(|w| w[0] != w[1]) {
                        return Err(program_error(
                            line,
                            None,
                            "błąd translacji 31: parametry POWTORZ różnych typów",
                        ));
                    }
                }
                // Zmienne kontrolujące całkowite i różne [05 §2.2, G 100–102 przykład 5].
                Stmt::AssignMulti { name, indices, .. } => {
                    self.need_block(name, line)?;
                    for m in indices {
                        if let MultiIndex::Expr(e) = m {
                            self.need_int(e, line, "indeks")?;
                        }
                    }
                    let mut seen = HashSet::new();
                    for m in indices {
                        if let MultiIndex::Control(n) = m {
                            if !self.is_int_name(n) {
                                return Err(program_error(
                                    line,
                                    None,
                                    format!("zmienna kontrolująca {n} musi być całkowita"),
                                ));
                            }
                            if !seen.insert(key4(n)) {
                                return Err(program_error(
                                    line,
                                    None,
                                    format!(
                                        "zmienna kontrolująca {n} powtórzona (G 102, przykład 5)"
                                    ),
                                ));
                            }
                        }
                    }
                }
                Stmt::Struktura { dims, names } => {
                    for d in dims {
                        self.need_int(d, line, "zakres STRUKTURA")?;
                    }
                    for n in names {
                        self.need_block(n, line)?;
                    }
                }
                // `CZYTAJ WIERSZ` / `DRUKUJ WIERSZ`: tylko bloki całkowite [G 127–128, 134–135].
                Stmt::CzytajWiersz(names) | Stmt::DrukujWiersz(names) => {
                    for n in names {
                        self.need_block(n, line)?;
                        if !self.blocks[&key4(n)].int {
                            return Err(program_error(
                                line,
                                None,
                                format!(
                                    "błąd translacji 30: blok {n} jest ułamkowy, a powinien być całkowity"
                                ),
                            ));
                        }
                    }
                }
                // Argument przesunięcia ma być całkowity [G 145, błąd translacji 38].
                Stmt::LogicAssign { value, .. } => {
                    for it in &value.items {
                        if let LogItem::ShiftVar { name, .. } = it {
                            if !self.is_int_name(name) {
                                return Err(program_error(
                                    line,
                                    None,
                                    format!(
                                        "błąd translacji 38: ułamkowa liczba przesunięć ({name})"
                                    ),
                                ));
                            }
                        }
                    }
                }
                Stmt::Czytaj(items) | Stmt::CzytajOktalnie(items) => {
                    for it in items {
                        match it {
                            ReadItem::Block(n) => self.need_block(n, line)?,
                            ReadItem::Var(LValue::Elem { name, indices }) => {
                                self.need_block(name, line)?;
                                for i in indices {
                                    self.need_int(i, line, "indeks")?;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                Stmt::Assign {
                    target: LValue::Elem { name, indices },
                    ..
                } => {
                    self.need_block(name, line)?;
                    for i in indices {
                        self.need_int(i, line, "indeks")?;
                    }
                }
                Stmt::SkoczWedlug { index, targets } => {
                    self.need_int(index, line, "numer w SKOCZ WEDLUG")?;
                    for t in targets {
                        self.check_target(t, line)?;
                    }
                }
                Stmt::Drukuj { params, items } => {
                    for p in params {
                        self.need_int(p, line, "parametr DRUKUJ")?;
                    }
                    if params.len() == 1 {
                        for it in items {
                            self.need_int(it, line, "wartość drukowana przez DRUKUJ (a1)")?;
                        }
                    }
                }
                Stmt::Linia(Some(e)) => self.need_int(e, line, "argument LINIA")?,
                Stmt::Spacja(Some(e)) => self.need_int(e, line, "argument SPACJA")?,
                _ => {}
            }
        }
        Ok(())
    }

    // ---------------------------------------------------------------- wartości

    /// Wynik działania ułamkowego: błąd `ZN`/`ZP`/`ZZ` kończy program [03 §7.2].
    fn flt(&self, r: crate::num::flt48::FltResult, line: u32) -> Result<Value, RunError> {
        r.map(Value::Flt).map_err(|e| flt_error(e, line))
    }

    /// Działanie dwuargumentowe z regułami typu wyniku [03 §6.1, G 58].
    fn binary(&mut self, op: BinOp, a: Value, b: Value, line: u32) -> Result<Value, RunError> {
        let mode = self.mode;
        if let (Value::Int(x), Value::Int(y), false) = (a, b, op == BinOp::Div) {
            return Ok(Value::Int(match op {
                BinOp::Add => self.overflow.absorb(x.add(y)),
                BinOp::Sub => self.overflow.absorb(x.sub(y)),
                BinOp::Mul => self.overflow.absorb(x.mul(y)),
                BinOp::Pow => match x.pow(y) {
                    Ok(r) => self.overflow.absorb(r),
                    // Ujemny wykładnik: błąd UW, wynik = podstawa, liczy dalej [03 §6.1, G 389].
                    Err(PowError::NegativeExponent) => {
                        self.soft_errors.push(SoftError { code: "UW", line });
                        x
                    }
                },
                BinOp::Div => unreachable!(),
            }));
        }
        // Co najmniej jeden argument ułamkowy albo `/`: wynik ułamkowy [G 58].
        if op == BinOp::Pow {
            return match b {
                Value::Int(e) => match a.to_flt().pow_int(e, mode) {
                    Ok(r) => self.flt(r, line),
                    Err(PowError::NegativeExponent) => {
                        self.soft_errors.push(SoftError { code: "UW", line });
                        Ok(Value::Flt(a.to_flt()))
                    }
                },
                // x^y = EXP(y·LN x) [04 §4.6, G 51, 387–389, JL 81]; błędy `LN`/`EX` jak funkcje.
                Value::Flt(y) => {
                    let r = elem::pow(a.to_flt(), y);
                    self.elem_result(r, line)
                }
            };
        }
        let (x, y) = (a.to_flt(), b.to_flt());
        let r = match op {
            BinOp::Add => x.add(y, mode),
            BinOp::Sub => x.sub(y, mode),
            BinOp::Mul => x.mul(y, mode),
            BinOp::Div => x.div(y, mode),
            BinOp::Pow => unreachable!(),
        };
        self.flt(r, line)
    }

    /// Wartość wyrażenia: pętla po RPN ze stosem wartości (bez rekurencji).
    fn eval(&mut self, e: &Expr, line: u32) -> Result<Value, RunError> {
        let mut st: Vec<Value> = Vec::with_capacity(8);
        for (pi, it) in e.items.iter().enumerate() {
            match it {
                Item::Num(n) => {
                    if n.kind == NumKind::Int {
                        // Za długi zapis nie mieści się w i64: i tak jest nadmiarem.
                        let v = n.text.parse::<i64>().unwrap_or(i64::MAX);
                        st.push(Value::Int(self.overflow.absorb(Int24::from_i64(v))));
                    } else {
                        // Literały sprawdziła analiza statyczna.
                        st.push(Value::Flt(self.literals[&n.text]));
                    }
                }
                // Nazwa bloku bez indeksów to element zerowy [G 38, 06 §3.7].
                Item::Var(n) if self.blocks.contains_key(&key4(n)) => {
                    let v = self.read_elem(n, &[], line)?;
                    st.push(v);
                }
                Item::Var(n) => {
                    // Zmienna bez wartości: oryginał daje wartość przypadkową [G 58]; przyjmujemy 0.
                    let zero = if self.is_int_name(n) {
                        Value::Int(Int24::ZERO)
                    } else {
                        Value::Flt(Flt48::ZERO)
                    };
                    st.push(self.vars.get(&key4(n)).copied().unwrap_or(zero));
                }
                Item::Index { name, argc } | Item::Call { func: name, argc }
                    if self.blocks.contains_key(&key4(name)) =>
                {
                    let at = st.len() - argc;
                    let idx = self.int_indices(&st[at..], line)?;
                    st.truncate(at);
                    let v = self.read_elem(name, &idx, line)?;
                    st.push(v);
                }
                Item::Index { .. } => {
                    return Err(unsupported(
                        line,
                        "funkcja definiowana lub niezadeklarowany blok (M4)",
                    ))
                }
                Item::UserCall { .. } => {
                    return Err(unsupported(
                        line,
                        "funkcje definiowane: nieobsługiwane (M4)",
                    ))
                }
                Item::Neg { .. } => {
                    let v = st.pop().expect("RPN: brak operandu");
                    st.push(match v {
                        Value::Int(i) => Value::Int(self.overflow.absorb(i.neg())),
                        Value::Flt(f) => Value::Flt(f.neg()),
                    });
                }
                Item::Pos { .. } => {}
                Item::Call { func, argc } => {
                    // `ELM(A)`, `ADR(A)`: argumentem jest nazwa bloku, nie wartość [G 308–309].
                    let k3 = func.key3().to_uppercase();
                    if *argc == 1 && pi > 0 && (k3 == "ELM" || k3 == "ADR") {
                        if let Item::Var(n) = &e.items[pi - 1] {
                            if let Some(v) = self.elm_adr(&k3, n) {
                                st.pop();
                                st.push(v);
                                continue;
                            }
                        }
                    }
                    let at = st.len() - argc;
                    let v = self.eval_call(func, &st[at..], line)?;
                    st.truncate(at);
                    st.push(v);
                }
                Item::Bin { op, .. } => {
                    let b = st.pop().expect("RPN: brak operandu");
                    let a = st.pop().expect("RPN: brak operandu");
                    let v = self.binary(*op, a, b, line)?;
                    st.push(v);
                }
            }
        }
        Ok(st.pop().expect("RPN: puste wyrażenie"))
    }

    /// Wartość wyrażenia wymaganego jako całkowite (parametr wydruku, indeks…).
    fn eval_int(&mut self, e: &Expr, line: u32, what: &str) -> Result<Int24, RunError> {
        match self.eval(e, line)? {
            Value::Int(i) => Ok(i),
            Value::Flt(_) => Err(program_error(
                line,
                None,
                format!("{what} musi być całkowite, a jest ułamkowe"),
            )),
        }
    }

    /// Konwersja przy przypisaniu do zmiennej danego typu [03 §6.3, G 61–62]:
    /// ułamkowa → całkowita przez zaokrąglenie do całości (nadmiar ustawia wskaźnik),
    /// całkowita → ułamkowa bez zmiany wartości.
    fn convert(&mut self, int_target: bool, v: Value) -> Value {
        match (int_target, v) {
            (true, Value::Flt(f)) => Value::Int(self.overflow.absorb(f.to_int24_round())),
            (false, Value::Int(i)) => Value::Flt(Flt48::from_int24(i)),
            _ => v,
        }
    }

    /// Wynik funkcji elementarnej. Błędy `LN`, `EX`, `TG`, `AR`, `AC` są miękkie: sygnał i wartość
    /// zastępcza z Dodatku H (`ElemError::value`), program liczy dalej [04 §4.2, G 388–389,
    /// 10 §3.2]. `ZN`/`ZP` kończą program (przyczyna 77), chyba że `NIWELUJ NADMIARY: TAK`:
    /// wtedy nadmiar daje największą liczbę ze znakiem, niedomiar zero [03 §7.2, G 390].
    fn elem_result(&mut self, r: elem::ElemResult, line: u32) -> Result<Value, RunError> {
        match r {
            Ok(v) => Ok(Value::Flt(v)),
            Err(e) => {
                if let Some(v) = e.value() {
                    self.soft_errors.push(SoftError {
                        code: e.code(),
                        line,
                    });
                    return Ok(Value::Flt(v));
                }
                match (self.mode, e) {
                    (OverflowMode::Saturate, ElemError::Underflow) => Ok(Value::Flt(Flt48::ZERO)),
                    (OverflowMode::Saturate, ElemError::Overflow { negative }) => {
                        Ok(Value::Flt(if negative { Flt48::MIN } else { Flt48::MAX }))
                    }
                    (_, ElemError::Underflow) => Err(flt_error(FltError::Underflow, line)),
                    (_, ElemError::Overflow { negative }) => {
                        Err(flt_error(FltError::Overflow { negative }, line))
                    }
                    _ => unreachable!("błędy z wartością obsłużono wyżej"),
                }
            }
        }
    }

    /// Funkcja standardowa na już obliczonych argumentach [04 §4.2, 03 §6.4].
    fn eval_call(&mut self, func: &Name, args: &[Value], line: u32) -> Result<Value, RunError> {
        let key = func.key3().to_uppercase();
        let want = match key.as_str() {
            "ABS" | "ENT" => Some(1),
            "SIN" | "COS" | "TG" | "ASN" | "ACS" | "ATG" | "PWK" | "PWS" | "LN" | "EXP" => Some(1),
            "DIV" | "MOD" | "SGN" | "ARC" => Some(2),
            "MAX" | "MIN" => None,
            _ => return Err(unsupported(line, format!("funkcja {key}: nieobsługiwana"))),
        };
        let bad_count = match want {
            Some(n) => args.len() != n,
            None => args.is_empty(),
        };
        if bad_count {
            return Err(program_error(
                line,
                None,
                format!("funkcja {key}: zła liczba argumentów ({})", args.len()),
            ));
        }
        match key.as_str() {
            // Funkcje elementarne: argument całkowity sprowadzany do ułamkowego [04 §4.2, G 298–302].
            "SIN" | "COS" | "TG" | "ASN" | "ACS" | "ATG" | "PWK" | "PWS" | "LN" | "EXP" => {
                let x = args[0].to_flt();
                let r = match key.as_str() {
                    "SIN" => elem::sin(x),
                    "COS" => elem::cos(x),
                    "TG" => elem::tg(x),
                    "ASN" => elem::asn(x),
                    "ACS" => elem::acs(x),
                    "ATG" => elem::atg(x),
                    "PWK" => elem::pwk(x),
                    "PWS" => elem::pws(x),
                    "LN" => elem::ln(x),
                    _ => elem::exp(x),
                };
                self.elem_result(r, line)
            }
            "ARC" => {
                let r = elem::arc(args[0].to_flt(), args[1].to_flt());
                self.elem_result(r, line)
            }
            "ABS" => Ok(match args[0] {
                Value::Int(i) => Value::Int(self.overflow.absorb(i.abs())),
                Value::Flt(f) => Value::Flt(f.abs()),
            }),
            // Część całkowita bez zaokrąglenia; możliwy nadmiar stałoprzecinkowy [G 304].
            "ENT" => Ok(match args[0] {
                Value::Flt(f) => Value::Int(self.overflow.absorb(f.ent())),
                v => v,
            }),
            // |X| · sgn Y, typ jak X [G 304].
            "SGN" => {
                let y = args[1];
                let negative = y.is_negative();
                let zero = match y {
                    Value::Int(i) => i.is_zero(),
                    Value::Flt(f) => f.is_zero(),
                };
                let flip = negative || (zero && SGN_ZERO_GIVES_ZERO);
                Ok(match args[0] {
                    Value::Int(i) => {
                        let a = self.overflow.absorb(i.abs());
                        Value::Int(if zero && SGN_ZERO_GIVES_ZERO {
                            Int24::ZERO
                        } else if flip {
                            self.overflow.absorb(a.neg())
                        } else {
                            a
                        })
                    }
                    Value::Flt(f) => Value::Flt(if zero && SGN_ZERO_GIVES_ZERO {
                        Flt48::ZERO
                    } else if flip {
                        f.abs().neg()
                    } else {
                        f.abs()
                    }),
                })
            }
            "DIV" | "MOD" => {
                let (Value::Int(a), Value::Int(b)) = (args[0], args[1]) else {
                    return Err(program_error(
                        line,
                        None,
                        format!("funkcja {key} wymaga argumentów całkowitych"),
                    ));
                };
                // Dzielenie przez zero: nadmiar i wartość 0 [G 303].
                Ok(Value::Int(self.overflow.absorb(if key == "DIV" {
                    a.div_int(b)
                } else {
                    a.mod_int(b)
                })))
            }
            // MAX/MIN: całkowite tylko, gdy wszystkie argumenty całkowite [04 §4.2, G 302].
            _ => {
                let want_max = key == "MAX";
                let all_int = args.iter().all(|a| matches!(a, Value::Int(_)));
                let mut best = args[0];
                for &a in &args[1..] {
                    let better = if all_int {
                        let (Value::Int(x), Value::Int(y)) = (a, best) else {
                            unreachable!()
                        };
                        if want_max {
                            x > y
                        } else {
                            x < y
                        }
                    } else if want_max {
                        a.to_flt() > best.to_flt()
                    } else {
                        a.to_flt() < best.to_flt()
                    };
                    if better {
                        best = a;
                    }
                }
                Ok(if all_int {
                    best
                } else {
                    Value::Flt(best.to_flt())
                })
            }
        }
    }

    // ---------------------------------------------------------------- wykonanie

    /// Wykonuje program od początku.
    pub fn run(
        &mut self,
        input: &mut dyn Input,
        out: &mut dyn Output,
    ) -> Result<Termination, RunError> {
        let prog = self.prog;
        let n = prog.sentences.len();
        let mut pc = 0usize;
        let mut steps = 0u64;
        let mut entry = Entry::Fall;
        while pc < n {
            steps += 1;
            if steps > self.max_steps {
                return Err(RunError {
                    kind: ErrorKind::StepLimit,
                    code: None,
                    line: prog.sentences[pc].line,
                    message: format!("przekroczono limit {} kroków", self.max_steps),
                });
            }
            let s = &prog.sentences[pc];
            let line = s.line;
            self.cur = pc;
            if s.conditional {
                return Err(unsupported(
                    line,
                    "translacja warunkowa (apostrof): nieobsługiwana",
                ));
            }
            // Inicjalizacje zasięgów `*)` zastępują zdania `i = j` [05 §6.3, G 93].
            if let Some(list) = self.inits.get(&pc) {
                let todo: Vec<usize> = match entry {
                    Entry::Fall => list.iter().map(|&(p, _)| p).collect(),
                    Entry::Jump => list.iter().filter(|e| e.1).map(|&(p, _)| p).collect(),
                    Entry::After(q) => {
                        let at = list.iter().position(|e| e.0 == q).map_or(0, |k| k + 1);
                        list[at..].iter().map(|&(p, _)| p).collect()
                    }
                };
                for p in todo {
                    self.init_loop(p)?;
                }
                self.cur = pc;
            }
            entry = Entry::Fall;
            let mut next = pc + 1;
            match &s.node {
                Stmt::Assign { target, value } => match target {
                    LValue::Var(name) if self.blocks.contains_key(&key4(name)) => {
                        let v = self.eval(value, line)?;
                        self.write_elem(name, &[], v, line)?;
                    }
                    LValue::Var(name) => {
                        let v = self.eval(value, line)?;
                        let v = self.convert(self.is_int_name(name), v);
                        self.vars.insert(key4(name), v);
                    }
                    LValue::Elem { name, indices } => {
                        if !self.blocks.contains_key(&key4(name)) {
                            return Err(unsupported(line, "zmienna indeksowana nieznanego bloku"));
                        }
                        let idx = self.eval_indices(indices, line)?;
                        let v = self.eval(value, line)?;
                        self.write_elem(name, &idx, v, line)?;
                    }
                },
                Stmt::AssignMulti {
                    name,
                    indices,
                    value,
                } => self.assign_multi(name, indices, value, line)?,
                Stmt::Struktura { dims, names } => self.exec_struktura(pc, dims, names, line)?,
                // Deklaracje działają statycznie; dane `TABLICA` omijane przy wykonaniu [G 73–74].
                Stmt::Blok { .. } | Stmt::Tablica { .. } | Stmt::TablicaOktalna { .. } => {}
                Stmt::SkoczDo(t) => next = self.resolve(t, pc, &mut entry),
                Stmt::SkoczWedlug { index, targets } => {
                    let i = self.eval_int(index, line, "numer w SKOCZ WEDLUG")?.to_i32();
                    // Numeracja od 0; poza zakresem błąd [05 §5, PO 3.3: 0..n, błąd poza].
                    let t = usize::try_from(i).ok().and_then(|i| targets.get(i));
                    match t {
                        Some(t) => next = self.resolve(t, pc, &mut entry),
                        None => {
                            return Err(program_error(
                                line,
                                None,
                                format!(
                                    "SKOCZ WEDLUG: numer {i} poza zakresem 0..{} (przyczyna 511)",
                                    targets.len().saturating_sub(1)
                                ),
                            ))
                        }
                    }
                }
                Stmt::Gdy {
                    rel,
                    left,
                    right,
                    then_,
                    else_,
                } => {
                    // Najpierw a, potem b [G 85]; dwa zera: `>` fałsz, `=` prawda [G 85, 87].
                    let a = self.eval(left, line)?;
                    let b = self.eval(right, line)?;
                    let (gt, eq) = match (a, b) {
                        (Value::Int(x), Value::Int(y)) => (x > y, x == y),
                        // Mieszane typy: całkowita sprowadzana do ułamkowej [04 §6].
                        _ => {
                            let (x, y) = (a.to_flt(), b.to_flt());
                            (x.gt(y), x.eq_value(y))
                        }
                    };
                    let yes = match rel {
                        Rel::Greater => gt,
                        Rel::Equal => eq,
                    };
                    next = self.resolve(if yes { then_ } else { else_ }, pc, &mut entry);
                }
                // Bada i kasuje wskaźnik nadmiaru; tylko to zdanie go kasuje [G 104, 03 §7.1].
                Stmt::GdyBylNadmiar { then_, else_ } => {
                    let yes = self.overflow.test_and_clear();
                    next = self.resolve(if yes { then_ } else { else_ }, pc, &mut entry);
                }
                // Stan klucza w rejestrze kluczy; numer 0..23 [G 105, 05 §8].
                Stmt::GdyKlucz { key, then_, else_ } => {
                    let k = self.eval_int(key, line, "numer klucza")?.to_i32();
                    let Some(k) = u8::try_from(k).ok().filter(|&k| k < KEY_COUNT) else {
                        return Err(program_error(
                            line,
                            None,
                            format!("GDY KLUCZ: numer {k} poza zakresem 0..23"),
                        ));
                    };
                    let yes = self.key(k);
                    next = self.resolve(if yes { then_ } else { else_ }, pc, &mut entry);
                }
                Stmt::Powtorz { .. } => {
                    if let Some(start) = self.step_loop(pc)? {
                        next = start;
                        entry = Entry::After(pc);
                    }
                }
                Stmt::Stop(t) => {
                    let label = match t {
                        Some(Target::Label(l)) => Some(l.text.clone()),
                        Some(Target::Next) => Some("NASTEPNY".to_string()),
                        None => None,
                    };
                    return Ok(Termination::Stop(label));
                }
                Stmt::Koniec(_) => {
                    if KONIEC_WITHOUT_STOP_IS_ERROR {
                        return Err(program_error(line, None, "KONIEC bez STOP (PO 3.1)"));
                    }
                    return Ok(Termination::Koniec);
                }
                Stmt::Calkowite(_) => {}
                Stmt::Drukuj { params, items } => {
                    // Parametry liczymy przed każdym wydrukiem [07 §8.4].
                    for it in items {
                        let mut a = [0i32; 3];
                        for (k, p) in params.iter().enumerate() {
                            a[k] = self.eval_int(p, line, "parametr DRUKUJ")?.to_i32();
                        }
                        let x = self.eval(it, line)?;
                        out.put_str(&self.print_value(x, &a[..params.len()], line)?);
                    }
                }
                Stmt::Tekst { lines } => {
                    for l in lines {
                        out.put_str(trim_insignificant(&l.text));
                    }
                }
                Stmt::TekstWierszy { lines, .. } => put_lines_verbatim(out, lines),
                Stmt::Linia(arg) => {
                    let n = self.count_arg(arg.as_ref(), line)?;
                    if n == 0 {
                        out.put_str("\r"); // LINIA 0 = CR bez NL [G 120]
                    } else {
                        out.put_str(&"\n".repeat(n));
                    }
                }
                Stmt::Spacja(arg) => {
                    let n = self.count_arg(arg.as_ref(), line)?;
                    out.put_str(&" ".repeat(n));
                }
                Stmt::Strona => out.put_str("\x0c"),
                Stmt::Czytaj(items) => self.exec_czytaj(items, input, line, false)?,
                Stmt::CzytajOktalnie(items) => self.exec_czytaj(items, input, line, true)?,
                Stmt::DrukujOktalnie(items) => {
                    for it in items {
                        let text = match self.eval(it, line)? {
                            Value::Int(i) => octal::fmt_octal_short(i.to_word()),
                            Value::Flt(f) => {
                                let (a, b) = f.to_words();
                                octal::fmt_octal_long(a, b)
                            }
                        };
                        out.put_str(&text);
                    }
                }
                Stmt::CzytajWiersz(names) => {
                    for n in names {
                        self.read_line_block(input, n, line)?;
                    }
                }
                Stmt::DrukujWiersz(names) => {
                    for n in names {
                        let text = self.print_line_block(n, line)?;
                        out.put_str(&text);
                    }
                }
                Stmt::LogicAssign { target, value } => {
                    let w = self.eval_logic(value, line)?;
                    self.assign_logic(target, w, line)?;
                }
                Stmt::Unsupported { .. } => {
                    return Err(unsupported(
                        line,
                        format!("zdanie {} nieobsługiwane", stmt_name(&s.node)),
                    ))
                }
            }
            pc = next;
        }
        Ok(Termination::EndOfText)
    }

    fn resolve(&self, t: &Target, pc: usize, entry: &mut Entry) -> usize {
        match t {
            Target::Next => pc + 1,
            // Istnienie etykiet sprawdza `check`.
            Target::Label(l) => {
                *entry = Entry::Jump;
                self.labels[&l.key().to_uppercase()]
            }
        }
    }

    /// Wartość zmiennej sterującej (bez wartości: 0 [G 58]).
    fn var_value(&self, n: &Name) -> Value {
        self.vars
            .get(&key4(n))
            .copied()
            .unwrap_or(if self.is_int_name(n) {
                Value::Int(Int24::ZERO)
            } else {
                Value::Flt(Flt48::ZERO)
            })
    }

    /// `i = j` wskaźnika zasięgu dla zdania `POWTORZ` o indeksie `p` [G 93, 96].
    fn init_loop(&mut self, p: usize) -> Result<(), RunError> {
        let s = &self.prog.sentences[p];
        let Stmt::Powtorz { var, start, .. } = &s.node else {
            unreachable!("parowanie wskazuje tylko POWTORZ")
        };
        self.cur = p;
        let v = self.eval(start, s.line)?;
        let v = self.convert(self.is_int_name(var), v);
        self.vars.insert(key4(var), v);
        Ok(())
    }

    /// Zdanie `POWTORZ` o indeksie `p`: test po ciele, krok, powrót [05 §6.3–6.4, G 93, 96].
    /// Zwraca indeks zdania, na które wraca pętla, albo `None` przy wyjściu.
    fn step_loop(&mut self, p: usize) -> Result<Option<usize>, RunError> {
        let s = &self.prog.sentences[p];
        let line = s.line;
        let Stmt::Powtorz {
            var, step, limit, ..
        } = &s.node
        else {
            unreachable!()
        };
        let i = self.var_value(var);
        let l = self.eval(limit, line)?;
        let done = match (i, l) {
            // Całkowite: `GDY i = l` [G 93].
            (Value::Int(a), Value::Int(b)) => a == b,
            // Ułamkowe: `GDY ABS(k/2) > ABS(i-l)` [G 96–97]; k liczone przy każdym teście.
            _ => {
                let k = self.eval(step, line)?;
                let half = self.binary(BinOp::Div, k, Value::Int(Int24::from_i64(2).0), line)?;
                let diff = self.binary(BinOp::Sub, i, l, line)?;
                half.to_flt().abs().gt(diff.to_flt().abs())
            }
        };
        if done {
            return Ok(None);
        }
        let k = self.eval(step, line)?;
        let v = self.binary(BinOp::Add, i, k, line)?;
        let v = self.convert(self.is_int_name(var), v);
        self.vars.insert(key4(var), v);
        Ok(Some(self.loop_start[&p]))
    }

    /// Wydruk jednej wartości wg liczby parametrów `DRUKUJ` [07 §2.1–2.5].
    fn print_value(&self, x: Value, a: &[i32], line: u32) -> Result<String, RunError> {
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

    /// Liczba powtórzeń dla `SPACJA`/`LINIA`: wartość bezwzględna argumentu, domyślnie 1 [G 118, 120].
    fn count_arg(&mut self, arg: Option<&Expr>, line: u32) -> Result<usize, RunError> {
        Ok(match arg {
            None => 1,
            Some(e) => self.eval_int(e, line, "argument")?.to_i32().unsigned_abs() as usize,
        })
    }
}

/// Nazwy zmiennych, bloków i funkcji definiowanych użyte w zdaniu (do kontroli kolejności deklaracji).
fn stmt_names(s: &Stmt, out: &mut HashSet<String>) {
    fn expr(e: &Expr, out: &mut HashSet<String>) {
        for it in &e.items {
            match it {
                Item::Var(n) | Item::Index { name: n, .. } | Item::UserCall { name: n, .. } => {
                    out.insert(key4(n));
                }
                _ => {}
            }
        }
    }
    fn lvalue(l: &LValue, out: &mut HashSet<String>) {
        match l {
            LValue::Var(n) => {
                out.insert(key4(n));
            }
            LValue::Elem { name, indices } => {
                out.insert(key4(name));
                indices.iter().for_each(|a| expr(a, out));
            }
        }
    }
    match s {
        Stmt::Assign { target, value } => {
            lvalue(target, out);
            expr(value, out);
        }
        Stmt::SkoczWedlug { index, .. } | Stmt::GdyKlucz { key: index, .. } => expr(index, out),
        Stmt::Powtorz {
            var,
            start,
            step,
            limit,
            ..
        } => {
            out.insert(key4(var));
            [start, step, limit].into_iter().for_each(|e| expr(e, out));
        }
        Stmt::AssignMulti {
            name,
            indices,
            value,
        } => {
            out.insert(key4(name));
            expr(value, out);
            for m in indices {
                match m {
                    MultiIndex::Expr(e) => expr(e, out),
                    MultiIndex::Control(n) => {
                        out.insert(key4(n));
                    }
                }
            }
        }
        Stmt::Gdy { left, right, .. } => {
            expr(left, out);
            expr(right, out);
        }
        Stmt::Drukuj { params, items } => params.iter().chain(items).for_each(|e| expr(e, out)),
        Stmt::Linia(Some(e)) | Stmt::Spacja(Some(e)) => expr(e, out),
        Stmt::DrukujOktalnie(items) => items.iter().for_each(|e| expr(e, out)),
        Stmt::CzytajWiersz(names) | Stmt::DrukujWiersz(names) => names.iter().for_each(|n| {
            out.insert(key4(n));
        }),
        Stmt::LogicAssign { target, value } => {
            out.insert(key4(target));
            for it in &value.items {
                match it {
                    LogItem::Var(n) | LogItem::ShiftVar { name: n, .. } => {
                        out.insert(key4(n));
                    }
                    _ => {}
                }
            }
        }
        Stmt::Czytaj(items) | Stmt::CzytajOktalnie(items) => {
            for it in items {
                match it {
                    ReadItem::Var(l) => lvalue(l, out),
                    ReadItem::Block(n) => {
                        out.insert(key4(n));
                    }
                }
            }
        }
        _ => {}
    }
}

fn stmt_name(s: &Stmt) -> String {
    match s {
        Stmt::Unsupported { kind, .. } => format!("{kind:?}"),
        _ => "?".into(),
    }
}

/// `TEKST`: pomijane znaki nieistotne z początku i końca wiersza, wewnątrz zostają [G 123].
/// Klasa „nieistotne” wg tabeli KW6 (`kw6::class`), 07 §8.4; tabulator nie jest znakiem KW6.
fn trim_insignificant(s: &str) -> &str {
    s.trim_matches(|c| kw6::from_char(c).map(kw6::class) == Some(kw6::CharClass::Insignificant))
}

/// `TEKST WIERSZY n`: wszystkie znaki, każdy wiersz kończy NL [G 125].
fn put_lines_verbatim(out: &mut dyn Output, lines: &[RawLine]) {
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
fn read_number(
    input: &mut dyn Input,
    line: u32,
    int_target: bool,
    soft: &mut Vec<SoftError>,
    octal: bool,
) -> Result<Value, RunError> {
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
                Some(if octal { "NC" } else { "BK" }),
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
            return Ok(match parse_octal_value(&tok, int_target, soft, line) {
                Ok(v) => v,
                Err(code) => {
                    soft.push(SoftError { code, line });
                    zero
                }
            });
        }
        let parsed = parse_data_number(&tok).and_then(|n| match (int_target, n) {
            (true, n) => n.to_int().map(Value::Int),
            (false, DataNumber::Int(i)) => Ok(Value::Flt(Flt48::from_int24(i))),
            (false, DataNumber::Flt(f)) => Ok(Value::Flt(f)),
        });
        return Ok(parsed.unwrap_or_else(|e| {
            soft.push(SoftError {
                code: e.code(),
                line,
            });
            zero
        }));
    }
}

/// Klucz zmiennej (4 znaki, wielkie litery) z nazwy podanej tekstem.
fn var_key(name: &str) -> String {
    name.chars().take(4).collect::<String>().to_uppercase()
}

/// Wszystkie wyrażenia zdania (do kontroli typów i literałów).
fn stmt_exprs(s: &Stmt) -> Vec<&Expr> {
    fn lvalue<'a>(l: &'a LValue, out: &mut Vec<&'a Expr>) {
        if let LValue::Elem { indices, .. } = l {
            out.extend(indices);
        }
    }
    let mut v: Vec<&Expr> = Vec::new();
    match s {
        Stmt::Assign { target, value } => {
            lvalue(target, &mut v);
            v.push(value);
        }
        Stmt::AssignMulti { indices, value, .. } => {
            for m in indices {
                if let MultiIndex::Expr(e) = m {
                    v.push(e);
                }
            }
            v.push(value);
        }
        Stmt::SkoczWedlug { index, .. } | Stmt::GdyKlucz { key: index, .. } => v.push(index),
        Stmt::Gdy { left, right, .. } => v.extend([left, right]),
        Stmt::Powtorz {
            start, step, limit, ..
        } => v.extend([start, step, limit]),
        Stmt::Drukuj { params, items } => v.extend(params.iter().chain(items)),
        Stmt::Linia(Some(e)) | Stmt::Spacja(Some(e)) => v.push(e),
        Stmt::DrukujOktalnie(items) => v.extend(items),
        Stmt::Czytaj(items) | Stmt::CzytajOktalnie(items) => {
            for it in items {
                if let ReadItem::Var(l) = it {
                    lvalue(l, &mut v);
                }
            }
        }
        Stmt::Blok { dims, .. }
        | Stmt::Tablica { dims, .. }
        | Stmt::TablicaOktalna { dims, .. }
        | Stmt::Struktura { dims, .. } => v.extend(dims),
        _ => {}
    }
    v
}

/// Wygodny skrót: parsuje, analizuje i uruchamia program tekstowy z danymi w pamięci.
/// Zwraca wydruk także przy błędzie wykonania (jako część wyniku).
pub fn run_source(source: &str, data: &str) -> (String, Result<Termination, RunError>) {
    let mut out = String::new();
    let prog = match crate::parser::parse_program(source) {
        Ok(p) => p,
        Err(e) => return (out, Err(program_error(e.position().0, None, e.to_string()))),
    };
    let res = Interp::new(&prog).and_then(|mut it| {
        let mut inp = StringInput::new(data);
        it.run(&mut inp, &mut out)
    });
    (out, res)
}

#[cfg(test)]
mod tests;
