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
    /// Stała-adres z puli ([`Program::addr_constant`]): słowo z adresem rozwiązanym przy konsolidacji.
    AddrConst(u32),
    /// Słowo pola bloków: adres względem jego początku (za zmiennymi prostymi).
    Pool(u32),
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
    /// Słowo parametru usługi z adresem pośrednim (bit P): wskazuje słowo-wskaźnik `SKO baza +`
    /// (blok formalny podprogramu); przy B = 0 daje adres bazy.
    AddrWordInd(Operand),
    /// Słowo danych (parametr natychmiastowy usługi).
    Word(u32),
    /// Wstawka SAS wklejona w miejscu zdania (indeks w [`Program::inserts`]); zajmuje tyle słów,
    /// ile ma wstawka.
    Sas(usize),
}

/// Błąd wykonania zgłaszany przez usługę `BLAD` (parametr: indeks w [`Program::errors`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RtError {
    pub message: String,
    pub code: Option<HCode>,
    /// Numer błędu translatora (np. 20, 23, 30, 98): błąd wykonania zgłaszany jak w interpreterze.
    pub translator: Option<u32>,
    pub line: u32,
}

/// Blok pola bloków: nazwa, adres względny i liczba słów (do listingu).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoolBlock {
    pub name: String,
    pub rel: u32,
    pub words: u32,
}

/// Opis zdania `STRUKTURA` dla bloku (usługa `Struktura`): granice obszaru bloku w polu
/// [G 82, 06 §5.5]. Adresy względne w [`Program`], bezwzględne w [`Image`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructDesc {
    pub name: String,
    pub int: bool,
    /// Adres pierwszego słowa bloku i pierwszy adres za dozwolonym obszarem.
    pub base: u32,
    pub limit: u32,
    /// Blok formalny: adres bazy czyta usługa ze słowa-wskaźnika, `limit` to wierzchołek bloków
    /// programu głównego (nad nim granicą jest koniec obrazu).
    pub formal: bool,
}

/// Rozdział w programie symbolicznym (K5): zakres kodu i zmiennych, który regeneruje się przy
/// wejściu [G 215], dane tablic i zmienne programu głównego do POST MORTEM.
#[derive(Clone, Debug)]
pub struct ChapterMeta {
    pub number: u32,
    /// Początek i koniec kodu rozdziału (etykiety) oraz wejście (pierwsze zdanie programu głównego).
    pub start: LabelId,
    pub end: LabelId,
    pub entry: LabelId,
    /// Zakres zmiennych `[first, end)` (indeksy [`Program::add_var`]) rozdziału.
    pub vars: (u32, u32),
    /// Dane `TABLICA` (zawsze wpisywane przy wejściu) i zero ułamkowe (tylko pary zerowe): adresy
    /// względne pola bloków.
    pub tables: Vec<(u32, Vec<u32>)>,
    pub zero_flt: Vec<(u32, u32)>,
    /// Zmienne proste programu głównego do POST MORTEM: nazwa, symbol, całkowita, czy przypisywana
    /// gdziekolwiek w programie głównym (zmienna bez przypisania nie ma wartości [G 58]).
    pub pm_vars: Vec<PmVar>,
    pub pm_blocks: Vec<PmBlock>,
}

#[derive(Clone, Debug)]
pub struct PmVar {
    pub name: String,
    pub sym: Sym,
    pub int: bool,
    pub assigned: bool,
}

#[derive(Clone, Debug)]
pub struct PmBlock {
    pub name: String,
    pub rel: u32,
    pub int: bool,
    pub elems: u32,
}

/// Rozdział w obrazie (adresy bezwzględne): wejście, zakresy regenerowane przy wejściu i dane.
#[derive(Clone, Debug)]
pub struct ChapterInfo {
    pub number: u32,
    pub entry: u32,
    /// Zakresy `[od, do)` odtwarzane z obrazu początkowego przy wejściu: kod i zmienne.
    pub code: (u32, u32),
    pub vars: (u32, u32),
    pub tables: Vec<(u32, Vec<u32>)>,
    pub zero_flt: Vec<(u32, u32)>,
    /// POST MORTEM: zmienne (nazwa, adres, całkowita, przypisywana) i bloki (nazwa, adres, całkowity,
    /// liczba elementów).
    pub pm_vars: Vec<(String, u32, bool, bool)>,
    pub pm_blocks: Vec<(String, u32, bool, u32)>,
}

/// Program symboliczny.
#[derive(Clone, Debug, Default)]
pub struct Program {
    /// Rozdziały w kolejności tekstu i indeks rozdziału startowego (`KONIEC : n`).
    pub chapters: Vec<ChapterMeta>,
    pub start_chapter: usize,
    pub programs: usize,
    /// Wejście programu, gdy rozdział startowy nie istnieje (błąd RN).
    pub entry_label: Option<LabelId>,
    items: Vec<Item>,
    /// Nazwa i znacznik „zawsze drukuj” (etykiety ze źródła) po numerze etykiety.
    labels: Vec<(String, bool)>,
    consts: Vec<u32>,
    /// Stałe-adresy (np. `ADR(A)`): leżą w puli tuż za stałymi.
    addr_consts: Vec<(Operand, bool)>,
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
    /// Pole bloków: długość w słowach, bloki (do listingu) i dane początkowe `(adres względny, słowa)`.
    pub pool_len: u32,
    pub pool_blocks: Vec<PoolBlock>,
    pub pool_init: Vec<(u32, Vec<u32>)>,
    /// Dane początkowe zmiennych (indeks zmiennej, słowa); reszta zmiennych to zera.
    var_inits: Vec<(u32, Vec<u32>)>,
    pub structs: Vec<StructDesc>,
    /// Operand, którego wartość leży w B po ostatnim `UMB` (powtórny `UMB` tego samego operandu
    /// bez zmiany B i operandu jest pomijany); czyszczone na etykiecie i po usłudze.
    b_cache: Option<Operand>,
    /// Wstawki SAS: kod i adresy nazw z listy `JEZYK SAS` (nazwa → operand w obrazie).
    inserts: Vec<(crate::sas::Insert, Vec<(String, Operand)>)>,
}

/// Podział pamięci obrazu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub code_base: u32,
    pub const_base: u32,
    pub work_base: u32,
    pub var_base: u32,
    /// Początek pola bloków (`Sym::Pool(0)`).
    pub pool_base: u32,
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
    /// Opisy `STRUKTURA` (adresy bezwzględne) i wyrażeń logicznych.
    pub structs: Vec<StructDesc>,
    pub mode: OverflowMode,
    pub header_keys: Option<u32>,
    /// Rozdziały i rozdział startowy.
    pub chapters: Vec<ChapterInfo>,
    /// Dane programu po zdaniu `DANE` (czytane przed wejściem z zewnątrz) [§4.5].
    pub data: Option<String>,
    /// Rozdział startowy; `None`, gdy `KONIEC : n` wskazuje nieistniejący (wejście to błąd RN).
    pub start_chapter: Option<usize>,
    /// Liczba wykonań programu (`PROGRAM` w `PROBLEM`) [10 §1.1].
    pub programs: usize,
    /// `(adres, wiersz źródła)` rosnąco po adresie.
    pub lines: Vec<(u32, u32)>,
    /// Zmienne proste: nazwa i adres.
    pub vars: Vec<(String, u32)>,
    /// Listing SAS programu.
    pub listing: String,
    /// Makrorozkazy wstawek SAS: adres znacznika → makro (usługa gospodarza).
    pub macros: std::collections::HashMap<u32, crate::sas::Macro>,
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
        self.b_cache = None;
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
        let arg = arg.into();
        // Śledzenie B: pomijamy powtórny `UMB x`, gdy B już ma wartość z `x`. Rozkazy spoza listy
        // bezpiecznych (zmieniające B albo nieznane skutki) czyszczą pamięć.
        const KEEPS_B: &[&str] = &[
            "UMA", "UAM", "UAD", "DOA", "ODA", "DOM", "ODM", "DOZ", "ODZ", "MNZ", "DZZ", "MNM",
            "DZD", "MNL", "DOL", "OSL", "POL", "UMM", "ZAM", "SZA", "SMA", "SKO", "POB", "PZN",
            "PPB", "PEB", "CKA", "PZA", "PAM", "PAD", "PMM", "PMB",
        ];
        if op == "UMB" && !b && !p {
            if self.b_cache == Some(arg) {
                return;
            }
            self.b_cache = Some(arg);
        } else if !KEEPS_B.contains(&op)
            || (matches!(op, "PZA" | "PAM" | "PAD" | "PMM" | "PMB") && self.b_cache == Some(arg))
        {
            self.b_cache = None;
        }
        self.items.push(Item::Ins { op, arg, b, p });
    }

    pub fn push(&mut self, item: Item) {
        self.b_cache = None;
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

    /// Liczba dotąd dodanych zmiennych (indeks następnej).
    pub fn var_count(&self) -> u32 {
        self.vars.len() as u32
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

    /// Stała, której wartością jest adres (np. `ADR(A)`); bez powtórzeń.
    pub fn addr_constant(&mut self, o: Operand) -> Sym {
        self.addr_constant_mod(o, false)
    }

    /// Stała-adres z bitem modyfikacji B: słowo `SKO adres +` (wskaźnik na blok [13 §5.2]).
    pub fn addr_constant_b(&mut self, o: Operand) -> Sym {
        self.addr_constant_mod(o, true)
    }

    fn addr_constant_mod(&mut self, o: Operand, b: bool) -> Sym {
        let i = match self.addr_consts.iter().position(|&c| c == (o, b)) {
            Some(i) => i,
            None => {
                self.addr_consts.push((o, b));
                self.addr_consts.len() - 1
            }
        };
        Sym::AddrConst(i as u32)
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
        self.b_cache = None;
        for p in params {
            self.items.push(match *p {
                Param::Addr(o) => Item::AddrWord(o),
                Param::Ind(o) => Item::AddrWordInd(o),
                Param::Imm(v) => Item::Word(v),
            });
        }
    }

    /// Wkleja wstawkę SAS; `names` wiąże nazwy z listy z adresami w obrazie [13 §1.4, §2.8].
    pub fn add_insert(&mut self, insert: crate::sas::Insert, names: Vec<(String, Operand)>) {
        self.inserts.push((insert, names));
        let i = self.inserts.len() - 1;
        self.push(Item::Sas(i));
    }

    /// Rozkazy i dane programu (do testów generatora).
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    fn words(&self) -> u32 {
        self.items
            .iter()
            .map(|i| match i {
                Item::Ins { .. } | Item::AddrWord(_) | Item::AddrWordInd(_) | Item::Word(_) => 1,
                Item::Sas(k) => self.inserts[*k].0.len() as u32,
                _ => 0,
            })
            .sum()
    }

    /// Konsolidacja: układ [kod][stałe][miejsca robocze][zmienne] od [`CODE_BASE`], podstawienie
    /// adresów, obszar SO (wejścia usług). Brak obszaru bloków w K1 (docs/kompilator.md §3).
    pub fn link(&self) -> Result<Image, RunError> {
        let code = self.words();
        let var_words: u32 = self.vars.iter().map(|v| v.1).sum();
        let work_words = 2 * self.work;
        let n_const = (self.consts.len() + self.addr_consts.len()) as u32;
        let pool_base = CODE_BASE + code + n_const + work_words + var_words;
        let layout = Layout {
            code_base: CODE_BASE,
            const_base: CODE_BASE + code,
            work_base: CODE_BASE + code + n_const,
            var_base: CODE_BASE + code + n_const + work_words,
            pool_base,
            end: pool_base + self.pool_len,
        };
        // Adres pierwszego słowa każdej zmiennej.
        let mut var_addr: Vec<u32> = Vec::with_capacity(self.vars.len());
        let mut next = layout.var_base;
        for v in &self.vars {
            var_addr.push(next);
            next += v.1;
        }
        if layout.end as usize > ADDR_LIMIT {
            // Adres i B mają 15 bitów: większy obraz nie daje się zaadresować (K3).
            let mut e = link_error(format!(
                "nieobsługiwane przez kompilator (K5): obraz programu ({} słów: kod {code}, stałe {n_const}, miejsca robocze {work_words}, zmienne {var_words}, pole bloków {}) przekracza pamięć adresowalną ({ADDR_LIMIT} słów)",
                layout.end, self.pool_len
            ));
            e.kind = ErrorKind::Unsupported;
            return Err(e);
        }
        // Adresy etykiet.
        let mut label_addr: Vec<Option<u32>> = vec![None; self.labels.len()];
        let mut at = CODE_BASE;
        for it in &self.items {
            match it {
                Item::Label(l) => label_addr[*l as usize] = Some(at),
                Item::Line(_) => {}
                Item::Sas(k) => at += self.inserts[*k].0.len() as u32,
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
                Sym::AddrConst(i) => i64::from(layout.const_base + self.consts.len() as u32 + i),
                Sym::Work(i) => i64::from(layout.work_base + 2 * i),
                Sym::Rt(s) => i64::from(s.entry()),
                Sym::Pool(r) => i64::from(layout.pool_base + r),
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
        let mut macros = std::collections::HashMap::new();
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
                Item::AddrWordInd(o) => {
                    mem[at as usize] = resolve(*o)? | BIT_IND;
                    at += 1;
                }
                Item::Word(v) => {
                    mem[at as usize] = v & WORD;
                    at += 1;
                }
                Item::Sas(k) => {
                    let (ins, names) = &self.inserts[*k];
                    let err: std::cell::RefCell<Option<RunError>> = Default::default();
                    let words = ins.assemble(at, &|n| {
                        let o = names.iter().find(|(x, _)| x == n)?.1;
                        match resolve(o) {
                            Ok(a) => Some(a),
                            Err(e) => {
                                *err.borrow_mut() = Some(e);
                                None
                            }
                        }
                    });
                    let words = words.map_err(|e| {
                        err.borrow_mut()
                            .take()
                            .unwrap_or_else(|| link_error(format!("wstawka SAS: {}", e.message)))
                    })?;
                    for (a, m) in ins.macro_sites(at) {
                        macros.insert(a, m);
                    }
                    mem[at as usize..at as usize + words.len()].copy_from_slice(&words);
                    at += words.len() as u32;
                }
            }
        }
        for (i, c) in self.consts.iter().enumerate() {
            mem[layout.const_base as usize + i] = *c;
        }
        for (i, o) in self.addr_consts.iter().enumerate() {
            mem[layout.const_base as usize + self.consts.len() + i] =
                resolve(o.0)? | if o.1 { BIT_B } else { 0 };
        }
        for (v, words) in &self.var_inits {
            let at = var_addr[*v as usize] as usize;
            mem[at..at + words.len()].copy_from_slice(words);
        }
        // Dane `TABLICA` i zero ułamkowe wpisuje wykonanie przy wejściu do rozdziału [G 215].
        let var_start = |i: u32| {
            var_addr
                .get(i as usize)
                .copied()
                .unwrap_or(layout.pool_base)
        };
        let label = |l: LabelId| label_addr[l as usize].unwrap_or(0);
        let abs = |r: u32| layout.pool_base + r;
        let chapters: Vec<ChapterInfo> = self
            .chapters
            .iter()
            .map(|c| ChapterInfo {
                number: c.number,
                entry: label(c.entry),
                code: (label(c.start), label(c.end)),
                vars: (var_start(c.vars.0), var_start(c.vars.1)),
                tables: c.tables.iter().map(|(r, w)| (abs(*r), w.clone())).collect(),
                zero_flt: c.zero_flt.iter().map(|&(r, n)| (abs(r), n)).collect(),
                pm_vars: c
                    .pm_vars
                    .iter()
                    .filter_map(|v| match v.sym {
                        Sym::Var(i) => {
                            Some((v.name.clone(), var_addr[i as usize], v.int, v.assigned))
                        }
                        _ => None,
                    })
                    .collect(),
                pm_blocks: c
                    .pm_blocks
                    .iter()
                    .map(|b| (b.name.clone(), abs(b.rel), b.int, b.elems))
                    .collect(),
            })
            .collect();
        let entry = match self.entry_label {
            Some(l) => label(l),
            None => chapters
                .get(self.start_chapter)
                .map_or(CODE_BASE, |c| c.entry),
        };
        Ok(Image {
            chapters,
            data: None,
            start_chapter: (self.entry_label.is_none() && !self.chapters.is_empty())
                .then_some(self.start_chapter),
            programs: self.programs.max(1),
            structs: self
                .structs
                .iter()
                .map(|d| StructDesc {
                    base: layout.pool_base + d.base,
                    limit: layout.pool_base + d.limit,
                    ..d.clone()
                })
                .collect(),
            mem,
            entry,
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
            macros,
        })
    }

    fn sym_name(&self, o: Operand) -> String {
        let base = match o.sym {
            Sym::Abs(a) => a.to_string(),
            Sym::Label(l) => self.labels[l as usize].0.clone(),
            Sym::Var(i) => self.vars[i as usize].0.clone(),
            Sym::Const(i) => format!("K{}", i + 1),
            Sym::AddrConst(i) => format!("K{}", self.consts.len() as u32 + i + 1),
            Sym::Work(0) => "W".to_string(),
            Sym::Work(i) => return plus_text("W", 2 * i64::from(i) + i64::from(o.offset)),
            Sym::Rt(s) => s.name().to_string(),
            Sym::Pool(r) => return self.pool_name(i64::from(r) + i64::from(o.offset)),
        };
        plus_text(&base, i64::from(o.offset))
    }

    /// Adres w polu bloków jako `NAZWA + k` (blok, w którym leży) albo `POLE + k`.
    fn pool_name(&self, rel: i64) -> String {
        match self
            .pool_blocks
            .iter()
            .find(|b| (i64::from(b.rel)..i64::from(b.rel + b.words)).contains(&rel))
        {
            Some(b) => plus_text(&b.name, rel - i64::from(b.rel)),
            None => plus_text("POLE", rel),
        }
    }

    /// Dane początkowe zmiennej (`Image` zeruje resztę); słowa od pierwszego słowa zmiennej.
    pub fn init_var(&mut self, v: Sym, words: Vec<u32>) {
        if let Sym::Var(i) = v {
            self.var_inits.push((i, words));
        }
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
                Item::AddrWord(o) | Item::AddrWordInd(o) => std::slice::from_ref(o),
                _ => &[],
            };
            for o in ops {
                if let Sym::Label(l) = o.sym {
                    used[l as usize] = true;
                }
            }
        }
        let mut s = String::from("/* SAKO -> ZAM-41, kompilator K3: listing SAS */\n");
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
                Item::AddrWordInd(o) => {
                    let t = format!("SKO {} *", self.sym_name(*o));
                    emit(&mut s, &mut pending, t, None);
                }
                Item::Word(v) => {
                    emit(&mut s, &mut pending, word_text(*v), None);
                }
                Item::Sas(k) => {
                    let n = self.inserts[*k].0.len();
                    emit(
                        &mut s,
                        &mut pending,
                        format!("REZE {n}"),
                        Some("wstawka SAS (kod w obrazie)".into()),
                    );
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
        if !self.consts.is_empty() || !self.addr_consts.is_empty() {
            s.push_str("/* stałe */\n");
            for (i, c) in self.consts.iter().enumerate() {
                tail(&mut s, format!("K{}", i + 1), word_text(*c));
            }
            for (i, o) in self.addr_consts.iter().enumerate() {
                tail(
                    &mut s,
                    format!("K{}", self.consts.len() + i + 1),
                    format!("SKO {}{}", self.sym_name(o.0), if o.1 { " +" } else { "" }),
                );
            }
        }
        if self.work > 0 {
            s.push_str("/* miejsca robocze */\n");
            tail(&mut s, "W".into(), format!("REZE {}", 2 * self.work));
        }
        if !self.vars.is_empty() {
            s.push_str("/* zmienne proste */\n");
            for (i, (n, words)) in self.vars.iter().enumerate() {
                let init = self
                    .var_inits
                    .iter()
                    .find(|(v, _)| *v as usize == i)
                    .map(|(_, w)| w.as_slice());
                let word = |k: u32| init.and_then(|w| w.get(k as usize)).map_or(0, |&x| x);
                tail(&mut s, n.clone(), word_text(word(0)));
                for k in 1..*words {
                    tail(&mut s, String::new(), word_text(word(k)));
                }
            }
        }
        if self.pool_len > 0 {
            s.push_str("/* pole bloków (dane: TABLICA, zero ułamkowe; reszta zera) */\n");
            for b in &self.pool_blocks {
                let mut data: Vec<String> = Vec::new();
                for (rel, w) in &self.pool_init {
                    if (b.rel..b.rel + b.words).contains(rel) {
                        data = w.iter().take(8).map(|&x| word_text(x)).collect();
                        if w.len() > 8 {
                            data.push("…".into());
                        }
                    }
                }
                let note = if data.is_empty() {
                    String::new()
                } else {
                    format!(" /* dane: {} */", data.join(" "))
                };
                tail(&mut s, b.name.clone(), format!("REZE {}{note}", b.words));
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
    /// Adres pośredni: słowo wskazuje słowo-wskaźnik (blok formalny); usługa czyta adres przy B = 0.
    Ind(Operand),
    /// Liczba wprost (indeks tekstu itp.).
    Imm(u32),
}

const _: () = assert!(RT_BASE as usize + RT_COUNT * RT_STRIDE as usize <= crate::interp::SYS_WORDS);
