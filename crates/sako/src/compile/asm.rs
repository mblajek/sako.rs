//! Postać symboliczna programu ZAM-41, konsolidacja do obrazu pamięci i listing SAS
//! (docs/kompilator.md §3, §4; składnia rozkazu: 13 §2.9, [G 351–352]).
//!
//! Program to ciąg pozycji ([`Item`]): rozkazów z adresami symbolicznymi, słów danych i znaczników
//! (etykieta, numer wiersza źródła). Adres symboliczny to symbol plus przesunięcie ([`Operand`]):
//! etykieta, zmienna prosta, stała z puli, miejsce robocze albo wejście usługi gospodarza.
//! [`Program::link`] układa obszary i podstawia adresy; [`Program::listing`] drukuje to samo
//! w składni SAS.

use super::rt::{Service, RT_BASE, RT_COUNT, RT_STRIDE};
use crate::hcode::HCode;
use crate::interp::{ErrorKind, RunError};
use crate::num::flt48::OverflowMode;
use crate::zam41::opcodes::{self, Kind};
use crate::zam41::ADDR_LIMIT;

/// Początek kodu rozdziału: za obszarem SO (docs/interpreter.md §3.7, `SYS_WORDS`).
pub const CODE_BASE: u32 = crate::interp::SYS_WORDS as u32;

/// Bit modyfikacji B-rejestrem i adresowania pośredniego w słowie rozkazu [ARCH §3.1].
const BIT_B: u32 = 1 << 22;
const BIT_IND: u32 = 1 << 21;
const WORD: u32 = 0xFF_FFFF;

/// Numer etykiety (indeks w [`Program`]).
pub type LabelId = u32;

/// Symbol adresowy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sym {
    /// Adres bezwzględny.
    Abs(u32),
    Label(LabelId),
    /// Zmienna prosta (indeks z [`Program::add_var`]).
    Var(u32),
    /// Stała z puli (indeks z [`Program::constant`]).
    Const(u32),
    /// Miejsce robocze (od zera; liczba miejsc to [`Program::reserve_work`]).
    Work(u32),
    /// Wejście usługi gospodarza `RT_n`.
    Rt(Service),
}

/// Adres rozkazu: symbol z przesunięciem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Operand {
    pub sym: Sym,
    pub offset: i32,
}

impl Operand {
    pub const fn new(sym: Sym) -> Operand {
        Operand { sym, offset: 0 }
    }

    pub const fn plus(self, n: i32) -> Operand {
        Operand {
            sym: self.sym,
            offset: self.offset + n,
        }
    }
}

impl From<Sym> for Operand {
    fn from(sym: Sym) -> Operand {
        Operand::new(sym)
    }
}

/// Pozycja programu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// Etykieta stoi na następnym słowie.
    Label(LabelId),
    /// Znacznik: dalsze rozkazy pochodzą z wiersza źródła (do listingu i komunikatów błędów).
    Line(u32),
    /// Rozkaz `ope adres [+] [*]`.
    Ins {
        op: &'static str,
        arg: Operand,
        b: bool,
        p: bool,
    },
    /// Słowo parametru usługi z adresem: ma postać słowa `SKO adres` (jak parametry ramki
    /// podprogramu [G 355]), czyli same bity adresu.
    AddrWord(Operand),
    /// Słowo danych (parametr natychmiastowy usługi).
    Word(u32),
}

/// Błąd wykonania zgłaszany przez usługę `BLAD` (parametr: indeks w [`Program::errors`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RtError {
    pub message: String,
    pub code: Option<HCode>,
    pub line: u32,
}

/// Program symboliczny.
#[derive(Clone, Debug, Default)]
pub struct Program {
    items: Vec<Item>,
    /// Nazwa i znacznik „zawsze drukuj” (etykiety ze źródła) po numerze etykiety.
    labels: Vec<(String, bool)>,
    consts: Vec<u32>,
    /// Liczba miejsc roboczych; każde ma dwa słowa (liczba ułamkowa), `Sym::Work(i)` to `W + 2i`.
    work: u32,
    /// Zmienne proste: nazwa i liczba słów (1 całkowita, 2 ułamkowa).
    vars: Vec<(String, u32)>,
    /// `NIWELUJ NADMIARY` i klucze z czołówki (`None` = brak zdania `KLUCZE`).
    pub mode: OverflowMode,
    pub header_keys: Option<u32>,
    /// Teksty `TEKST` (indeks = parametr usługi `TEKST`).
    pub texts: Vec<String>,
    /// Etykiety `STOP` (parametr usługi `STOP` to indeks + 1, 0 = bez etykiety).
    pub stop_labels: Vec<String>,
    pub errors: Vec<RtError>,
}

/// Podział pamięci obrazu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub code_base: u32,
    pub const_base: u32,
    pub work_base: u32,
    pub var_base: u32,
    /// Pierwszy wolny adres (długość obrazu).
    pub end: u32,
}

/// Obraz pamięci po konsolidacji i dane gospodarza potrzebne do wykonania.
#[derive(Clone, Debug)]
pub struct Image {
    pub mem: Vec<u32>,
    /// Adres pierwszego rozkazu.
    pub entry: u32,
    pub layout: Layout,
    pub texts: Vec<String>,
    pub stop_labels: Vec<String>,
    pub errors: Vec<RtError>,
    pub mode: OverflowMode,
    pub header_keys: Option<u32>,
    /// `(adres, wiersz źródła)` rosnąco po adresie.
    pub lines: Vec<(u32, u32)>,
    /// Zmienne proste: nazwa i adres.
    pub vars: Vec<(String, u32)>,
    /// Listing SAS programu.
    pub listing: String,
}

impl Image {
    /// Adres zmiennej prostej o danej nazwie.
    pub fn var_addr(&self, name: &str) -> Option<u32> {
        self.vars.iter().find(|(n, _)| n == name).map(|&(_, a)| a)
    }

    /// Wiersz źródła rozkazu pod adresem (ostatni znacznik nie dalej niż adres).
    pub fn line_at(&self, addr: u32) -> u32 {
        let i = self.lines.partition_point(|&(a, _)| a <= addr);
        if i == 0 {
            0
        } else {
            self.lines[i - 1].1
        }
    }
}

fn link_error(msg: impl Into<String>) -> RunError {
    RunError {
        kind: ErrorKind::Program,
        code: None,
        translator_code: None,
        cause: None,
        line: 0,
        message: msg.into(),
    }
}

impl Program {
    pub fn new() -> Program {
        Program::default()
    }

    /// Nowa etykieta; `pinned` = zawsze w listingu (inaczej tylko gdy użyta w adresie).
    pub fn new_label(&mut self, name: impl Into<String>, pinned: bool) -> LabelId {
        self.labels.push((name.into(), pinned));
        (self.labels.len() - 1) as LabelId
    }

    /// Ustawia etykietę na następnym słowie.
    pub fn place(&mut self, l: LabelId) {
        self.items.push(Item::Label(l));
    }

    pub fn line(&mut self, n: u32) {
        self.items.push(Item::Line(n));
    }

    /// Rozkaz bez modyfikacji.
    pub fn ins(&mut self, op: &'static str, arg: impl Into<Operand>) {
        self.ins_mod(op, arg, false, false);
    }

    pub fn ins_mod(&mut self, op: &'static str, arg: impl Into<Operand>, b: bool, p: bool) {
        debug_assert!(opcodes::by_name(op).is_some(), "nieznany rozkaz {op}");
        self.items.push(Item::Ins {
            op,
            arg: arg.into(),
            b,
            p,
        });
    }

    pub fn push(&mut self, item: Item) {
        self.items.push(item);
    }

    /// Stała w puli (bez powtórzeń); zwraca symbol.
    pub fn constant(&mut self, word: u32) -> Sym {
        let word = word & WORD;
        let i = match self.consts.iter().position(|&c| c == word) {
            Some(i) => i,
            None => {
                self.consts.push(word);
                self.consts.len() - 1
            }
        };
        Sym::Const(i as u32)
    }

    /// Zmienna prosta całkowita (jedno słowo); zwraca symbol (indeks = numer dodania).
    pub fn add_var(&mut self, name: impl Into<String>) -> Sym {
        self.add_var_words(name, 1)
    }

    /// Zmienna prosta o `words` słowach (2 = ułamkowa).
    pub fn add_var_words(&mut self, name: impl Into<String>, words: u32) -> Sym {
        self.vars.push((name.into(), words));
        Sym::Var((self.vars.len() - 1) as u32)
    }

    /// Stała dwusłowowa (liczba ułamkowa) w puli: dwa kolejne słowa, bez powtórzeń.
    pub fn constant2(&mut self, w1: u32, w2: u32) -> Sym {
        let (w1, w2) = (w1 & WORD, w2 & WORD);
        let i = match self
            .consts
            .windows(2)
            .position(|w| w[0] == w1 && w[1] == w2)
        {
            Some(i) => i,
            None => {
                self.consts.push(w1);
                self.consts.push(w2);
                self.consts.len() - 2
            }
        };
        Sym::Const(i as u32)
    }

    /// Zapewnia co najmniej `n` miejsc roboczych.
    pub fn reserve_work(&mut self, n: u32) {
        self.work = self.work.max(n);
    }

    pub fn add_text(&mut self, s: impl Into<String>) -> u32 {
        self.texts.push(s.into());
        (self.texts.len() - 1) as u32
    }

    /// Wywołanie usługi: `SSL RT_n` i słowa parametrów (adres jako `SKO adres`, liczba wprost).
    pub fn call(&mut self, svc: Service, params: &[Param]) {
        debug_assert!(svc.params().is_none_or(|n| n == params.len()));
        self.ins("SSL", Sym::Rt(svc));
        for p in params {
            self.items.push(match *p {
                Param::Addr(o) => Item::AddrWord(o),
                Param::Imm(v) => Item::Word(v),
            });
        }
    }

    /// Rozkazy i dane programu (do testów generatora).
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    fn words(&self) -> u32 {
        self.items
            .iter()
            .filter(|i| matches!(i, Item::Ins { .. } | Item::AddrWord(_) | Item::Word(_)))
            .count() as u32
    }

    /// Konsolidacja: układ [kod][stałe][miejsca robocze][zmienne] od [`CODE_BASE`], podstawienie
    /// adresów, obszar SO (wejścia usług). Brak obszaru bloków w K1 (docs/kompilator.md §3).
    pub fn link(&self) -> Result<Image, RunError> {
        let code = self.words();
        let var_words: u32 = self.vars.iter().map(|v| v.1).sum();
        let work_words = 2 * self.work;
        let layout = Layout {
            code_base: CODE_BASE,
            const_base: CODE_BASE + code,
            work_base: CODE_BASE + code + self.consts.len() as u32,
            var_base: CODE_BASE + code + self.consts.len() as u32 + work_words,
            end: CODE_BASE + code + self.consts.len() as u32 + work_words + var_words,
        };
        // Adres pierwszego słowa każdej zmiennej.
        let mut var_addr: Vec<u32> = Vec::with_capacity(self.vars.len());
        let mut next = layout.var_base;
        for v in &self.vars {
            var_addr.push(next);
            next += v.1;
        }
        if layout.end as usize > ADDR_LIMIT {
            return Err(link_error(format!(
                "obraz programu ({} słów) przekracza pamięć adresowalną ({ADDR_LIMIT} słów)",
                layout.end
            )));
        }
        // Adresy etykiet.
        let mut label_addr: Vec<Option<u32>> = vec![None; self.labels.len()];
        let mut at = CODE_BASE;
        for it in &self.items {
            match it {
                Item::Label(l) => label_addr[*l as usize] = Some(at),
                Item::Line(_) => {}
                _ => at += 1,
            }
        }
        let resolve = |o: Operand| -> Result<u32, RunError> {
            let base = match o.sym {
                Sym::Abs(a) => i64::from(a),
                Sym::Label(l) => i64::from(label_addr[l as usize].ok_or_else(|| {
                    link_error(format!(
                        "etykieta {} nie ma miejsca",
                        self.labels[l as usize].0
                    ))
                })?),
                Sym::Var(i) => i64::from(var_addr[i as usize]),
                Sym::Const(i) => i64::from(layout.const_base + i),
                Sym::Work(i) => i64::from(layout.work_base + 2 * i),
                Sym::Rt(s) => i64::from(s.entry()),
            };
            let v = base + i64::from(o.offset);
            if !(0..ADDR_LIMIT as i64).contains(&v) {
                return Err(link_error(format!("adres {v} poza pamięcią adresowalną")));
            }
            Ok(v as u32)
        };
        let mut mem = vec![0u32; layout.end as usize];
        // Obszar SO jak w interpreterze (`init_so_area`). Wektory 4 i 5 (błąd zmiennoprzecinkowy,
        // dzielenie przez zero) przechwytuje gospodarz (`rt`: LR = 4 albo 5 daje błąd `ZN`/`ZP`/`ZZ`
        // jak w interpreterze); słowa `STO 504/505` zostają na wypadek wejścia bez gospodarza.
        let w = |name: &str, x: u32| opcodes::by_name(name).expect("rozkaz").word | x;
        mem[4] = w("STO", 504);
        mem[5] = w("STO", 505);
        mem[6..=11].fill(w("STO", 506));
        mem[16..=30].fill(w("STO", 511));
        mem[31] = w("SKO", 34);
        // Wejścia usług: słowo na ULR (zapisze je `SSL`) i słowo pułapki gospodarza.
        for s in Service::ALL {
            mem[s.entry() as usize + 1] = w("STO", 508);
        }
        let mut lines: Vec<(u32, u32)> = Vec::new();
        let mut at = CODE_BASE;
        for it in &self.items {
            match it {
                Item::Label(_) => {}
                Item::Line(n) => {
                    if lines.last().map(|&(_, l)| l) != Some(*n) {
                        lines.push((at, *n));
                    }
                }
                Item::Ins { op, arg, b, p } => {
                    let o = opcodes::by_name(op).expect("rozkaz");
                    let v = resolve(*arg)?;
                    let part = match o.kind {
                        Kind::Ext if o.name == "STO" => v & 0x1FF,
                        Kind::Ext => v & 0xFF,
                        _ => v,
                    };
                    mem[at as usize] =
                        o.word | part | if *b { BIT_B } else { 0 } | if *p { BIT_IND } else { 0 };
                    at += 1;
                }
                Item::AddrWord(o) => {
                    mem[at as usize] = resolve(*o)?;
                    at += 1;
                }
                Item::Word(v) => {
                    mem[at as usize] = v & WORD;
                    at += 1;
                }
            }
        }
        for (i, c) in self.consts.iter().enumerate() {
            mem[layout.const_base as usize + i] = *c;
        }
        Ok(Image {
            mem,
            entry: CODE_BASE,
            layout,
            texts: self.texts.clone(),
            stop_labels: self.stop_labels.clone(),
            errors: self.errors.clone(),
            mode: self.mode,
            header_keys: self.header_keys,
            lines,
            vars: self
                .vars
                .iter()
                .zip(&var_addr)
                .map(|((n, _), &a)| (n.clone(), a))
                .collect(),
            listing: self.listing(),
        })
    }

    fn sym_name(&self, o: Operand) -> String {
        let base = match o.sym {
            Sym::Abs(a) => a.to_string(),
            Sym::Label(l) => self.labels[l as usize].0.clone(),
            Sym::Var(i) => self.vars[i as usize].0.clone(),
            Sym::Const(i) => format!("K{}", i + 1),
            Sym::Work(0) => "W".to_string(),
            Sym::Work(i) => return plus_text("W", 2 * i64::from(i) + i64::from(o.offset)),
            Sym::Rt(s) => s.name().to_string(),
        };
        plus_text(&base, i64::from(o.offset))
    }

    /// Listing w składni SAS: `ETYK) ope adres [+] [*]`, numer wiersza źródła w komentarzu
    /// `/* … */` przy pierwszym rozkazie zdania; stałe, miejsca robocze i zmienne na końcu.
    /// Etykiety znaczą pierwsze cztery znaki [13 §2.1]; listing służy do czytania i porównań
    /// (nazwy dłuższe mogą się powtarzać w czterech pierwszych znakach).
    pub fn listing(&self) -> String {
        let mut used = vec![false; self.labels.len()];
        for it in &self.items {
            let ops: &[Operand] = match it {
                Item::Ins { arg, .. } => std::slice::from_ref(arg),
                Item::AddrWord(o) => std::slice::from_ref(o),
                _ => &[],
            };
            for o in ops {
                if let Sym::Label(l) = o.sym {
                    used[l as usize] = true;
                }
            }
        }
        let mut s = String::from("/* SAKO -> ZAM-41, kompilator K2: listing SAS */\n");
        s.push_str("/* usługi gospodarza (SSL RT_n, potem słowa parametrów): */\n");
        for svc in Service::ALL {
            s.push_str(&format!(
                "/*   {} = {}  {} */\n",
                svc.name(),
                svc.entry(),
                svc.describe()
            ));
        }
        let mut pending: Vec<String> = Vec::new();
        let mut line_note: Option<u32> = None;
        let emit =
            |s: &mut String, pending: &mut Vec<String>, text: String, note: Option<String>| {
                let lab = if pending.is_empty() {
                    String::new()
                } else {
                    // Kilka etykiet na jednym słowie: każda w osobnym wierszu.
                    let (last, rest) = pending.split_last().expect("niepuste");
                    for r in rest {
                        s.push_str(&format!("{r})\n"));
                    }
                    format!("{last})")
                };
                pending.clear();
                let mut row = format!("{lab:<8}{text}");
                if let Some(n) = note {
                    if row.len() < 34 {
                        row.push_str(&" ".repeat(34 - row.len()));
                    } else {
                        row.push(' ');
                    }
                    row.push_str(&format!("/* {n} */"));
                }
                s.push_str(row.trim_end());
                s.push('\n');
            };
        for it in &self.items {
            match it {
                Item::Label(l) => {
                    let (name, pinned) = &self.labels[*l as usize];
                    if *pinned || used[*l as usize] {
                        pending.push(name.clone());
                    }
                }
                Item::Line(n) => line_note = Some(*n),
                Item::Ins { op, arg, b, p } => {
                    let mut t = (*op).to_string();
                    let o = opcodes::by_name(op).expect("rozkaz");
                    if o.kind == Kind::Ext || *arg != Operand::new(Sym::Abs(0)) {
                        t.push(' ');
                        t.push_str(&self.sym_name(*arg));
                    }
                    if *b {
                        t.push_str(" +");
                    }
                    if *p {
                        t.push_str(" *");
                    }
                    emit(
                        &mut s,
                        &mut pending,
                        t,
                        line_note.take().map(|n| n.to_string()),
                    );
                }
                Item::AddrWord(o) => {
                    let t = format!("SKO {}", self.sym_name(*o));
                    emit(&mut s, &mut pending, t, None);
                }
                Item::Word(v) => {
                    emit(&mut s, &mut pending, word_text(*v), None);
                }
            }
        }
        // Etykiety bez słowa (na końcu kodu) wskazują początek puli stałych.
        let tail = |s: &mut String, name: String, text: String| {
            let lab = if name.is_empty() {
                String::new()
            } else {
                format!("{name})")
            };
            s.push_str(&format!("{lab:<8}{text}\n"));
        };
        for l in pending.drain(..) {
            s.push_str(&format!("{l})\n"));
        }
        if !self.consts.is_empty() {
            s.push_str("/* stałe */\n");
            for (i, c) in self.consts.iter().enumerate() {
                tail(&mut s, format!("K{}", i + 1), word_text(*c));
            }
        }
        if self.work > 0 {
            s.push_str("/* miejsca robocze */\n");
            tail(&mut s, "W".into(), format!("REZE {}", 2 * self.work));
        }
        if !self.vars.is_empty() {
            s.push_str("/* zmienne proste */\n");
            for (n, words) in &self.vars {
                tail(&mut s, n.clone(), "0".into());
                for _ in 1..*words {
                    tail(&mut s, String::new(), "0".into());
                }
            }
        }
        s
    }
}

fn plus_text(base: &str, n: i64) -> String {
    match n {
        0 => base.to_string(),
        n if n > 0 => format!("{base} + {n}"),
        n => format!("{base} - {}", -n),
    }
}

/// Słowo jako liczba całkowita SAS ze znakiem; −0 to `-0` [13 §2.3].
fn word_text(w: u32) -> String {
    let m = w & 0x7F_FFFF;
    if w & 0x80_0000 != 0 {
        format!("-{m}")
    } else {
        m.to_string()
    }
}

/// Parametr wywołania usługi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Param {
    /// Adres wartości (w słowie bity B i P działają jak w rozkazie).
    Addr(Operand),
    /// Liczba wprost (indeks tekstu itp.).
    Imm(u32),
}

const _: () = assert!(RT_BASE as usize + RT_COUNT * RT_STRIDE as usize <= crate::interp::SYS_WORDS);
