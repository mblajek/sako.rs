//! Postać symboliczna programu ZAM-41, konsolidacja do obrazu pamięci i listing SAS
//! (docs/kompilator.md §3, §4; składnia rozkazu: 13 §2.9, [G 351–352]).
//!
//! Program to ciąg pozycji ([`Item`]): rozkazów z adresami symbolicznymi, słów danych i znaczników
//! (etykieta, numer wiersza źródła). Adres symboliczny to symbol plus przesunięcie ([`Operand`]):
//! etykieta, zmienna prosta, stała z puli, miejsce robocze albo wejście usługi gospodarza.
//! [`Program::link`] układa obszary i podstawia adresy; [`Program::listing`] drukuje to samo
//! w składni SAS.

mod opt;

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
    /// Słowo parametru z adresem i opisem w bitach, których adres nie używa (pole rozkazu 15–20
    /// i bit 23): `SKO adres` z dodanymi bitami (usługa [`Service::BebenK`]).
    AddrWordTag(Operand, u32),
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
    /// Rozdział, w którym leży zdanie (adresy względne zależą od rozdziału).
    pub chapter: u32,
}

/// Zakresy puli stałych, miejsc roboczych i pola bloków należące do jednego rozdziału: każdy
/// rozdział ma własne (nakładają się w pamięci, docs/kompilator.md §3).
#[derive(Clone, Copy, Debug, Default)]
pub struct ChapterRanges {
    pub consts: (u32, u32),
    pub addr_consts: (u32, u32),
    pub work: u32,
    pub pool_blocks: (u32, u32),
    pub pool_init: (u32, u32),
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
    /// Zakresy stałych, miejsc roboczych i bloków oraz długość pola danych rozdziału (bloki
    /// programu głównego, tablice i bloki podprogramów) w słowach względnych.
    pub ranges: ChapterRanges,
    pub pool_len: u32,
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

/// Wstawka SAS w programie symbolicznym: kod, adresy nazw z listy i słowo `F'` ramki.
type AsmInsert = (crate::sas::Insert, Vec<(String, Operand)>, Option<Operand>);

/// Pole wstawki SAS w obrazie rozdziału (adresy bezwzględne): `start..end` to jej słowa, `frame`
/// to adres słowa `F'` ramki podprogramu, w którym leży wstawka (`None` = program główny).
/// Gospodarz pilnuje, by sterowanie opuszczało pole tylko na jego koniec albo pod adres powrotu
/// z `F'` (PO 10.7, docs/kompilator.md §19).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SasField {
    pub start: u32,
    pub end: u32,
    pub frame: Option<u32>,
}

/// Rozdział w obrazie (adresy bezwzględne): wejście, zakresy regenerowane przy wejściu i dane.
#[derive(Clone, Debug)]
pub struct ChapterInfo {
    pub number: u32,
    pub entry: u32,
    /// Obraz rozdziału (kod, stałe, miejsca robocze, zmienne w obrazie początkowym) ładowany pod
    /// adres `base` przy każdym wejściu: regeneracja [G 215]. Rozdziały nakładają się na siebie.
    pub base: u32,
    pub image: Vec<u32>,
    /// `(adres, wiersz źródła)` rosnąco po adresie i makrorozkazy wstawek SAS (adres → makro).
    pub lines: Vec<(u32, u32)>,
    pub macros: std::collections::HashMap<u32, crate::sas::Macro>,
    /// Pola wstawek SAS rosnąco po początku i adresy zastępcze funkcji (słowa `E'`, `E"` rozdziału
    /// i funkcji języka; skok pod nie ze wstawki to „wywołanie funkcji SAKO nieobsługiwane”).
    pub inserts: Vec<SasField>,
    pub surrogates: Vec<u32>,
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
    /// Wierzchołek bloków programu głównego (słowa): ten sam w każdym rozdziale, więc bloki
    /// programu głównego mają te same adresy [G 216]. Bloki (do listingu) i dane początkowe
    /// `(adres względny, słowa)` wszystkich rozdziałów; zakresy rozdziału w [`ChapterMeta`].
    pub pool_top: u32,
    /// Pierwsze niedostępne słowo pamięci (`PAO : n` z czołówki), 0 = [`ADDR_LIMIT`].
    pub top: u32,
    floors: ChapterRanges,
    pub pool_blocks: Vec<PoolBlock>,
    pub pool_init: Vec<(u32, Vec<u32>)>,
    /// Dane początkowe zmiennych (indeks zmiennej, słowa); reszta zmiennych to zera.
    var_inits: Vec<(u32, Vec<u32>)>,
    pub structs: Vec<StructDesc>,
    /// Operand, którego wartość leży w B po ostatnim `UMB` (powtórny `UMB` tego samego operandu
    /// bez zmiany B i operandu jest pomijany); czyszczone na etykiecie i po usłudze.
    b_cache: Option<Operand>,
    /// Wstawki SAS: kod i adresy nazw z listy `JEZYK SAS` (nazwa → operand w obrazie).
    inserts: Vec<AsmInsert>,
    /// Słowa zastępcze funkcji (`E'`, `E"`): skok pod nie ze wstawki jest błędem.
    surrogates: Vec<Operand>,
    /// Wiersz ostatniego znacznika [`Item::Line`]: wiersz, który tablica wierszy obrazu przypisze
    /// następnemu słowu (zaczepy błędów biorą wiersz z adresu wywołania).
    line_now: Option<u32>,
    /// Etykiety, na które `SSL` nie wraca (zaczepy błędów; wizjer, `opt.rs`).
    no_return: Vec<LabelId>,
}

/// Podział pamięci obrazu: kod każdego rozdziału od `code_base` w górę, bloki programu głównego
/// od `pool_base` do `end` (pierwsze niedostępne słowo), pole danych rozdziału tuż pod nimi
/// (docs/kompilator.md §3, [G 244]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub code_base: u32,
    /// Początek bloków programu głównego (wspólny dla rozdziałów).
    pub pool_base: u32,
    /// Pierwszy niedostępny adres (długość pamięci).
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
    /// Zmienne proste: nazwa i adres (w rozdziale, w którym leżą).
    pub vars: Vec<(String, u32)>,
    /// Listing SAS programu.
    pub listing: String,
}

impl Image {
    /// Słowa programu wynikowego, które leżą na bębnie (opcja `-b R:` programu `sako`): obrazy
    /// wszystkich rozdziałów (kod, stałe, miejsca robocze, zmienne początkowe; rozdziały
    /// nakładają się w pamięci operacyjnej, ale każdy ma swój obraz na bębnie, skąd jest
    /// regenerowany [G 215]) oraz dane początkowe `TABLICA` [09 §1, G 240–242].
    pub fn drum_code_words(&self) -> usize {
        self.chapters
            .iter()
            .map(|c| c.image.len() + c.tables.iter().map(|(_, w)| w.len()).sum::<usize>())
            .sum()
    }

    /// Adres zmiennej prostej o danej nazwie.
    pub fn var_addr(&self, name: &str) -> Option<u32> {
        self.vars.iter().find(|(n, _)| n == name).map(|&(_, a)| a)
    }

    /// Wiersz źródła rozkazu pod adresem w rozdziale `ch` (ostatni znacznik nie dalej niż adres).
    pub fn line_at(&self, ch: usize, addr: u32) -> u32 {
        let Some(c) = self.chapters.get(ch) else {
            return 0;
        };
        let i = c.lines.partition_point(|&(a, _)| a <= addr);
        if i == 0 {
            0
        } else {
            c.lines[i - 1].1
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

/// Zajętość pamięci przez jeden rozdział (kontrola rozmiaru i komunikat).
struct Fit {
    number: u32,
    code: u32,
    consts: u32,
    work: u32,
    vars: u32,
    /// Bloki programu głównego (wspólne) i własne pole rozdziału (tablice, bloki podprogramów).
    main: u32,
    own: u32,
    /// Początek kodu rozdziału i początek jego pola danych.
    base: u32,
    data_base: i64,
}

impl Fit {
    fn var_base(&self) -> u32 {
        self.base + self.code + self.consts + self.work
    }

    /// Słowa od początku kodu do końca zmiennych.
    fn used(&self) -> u32 {
        self.code + self.consts + self.work + self.vars
    }

    fn fits(&self) -> bool {
        i64::from(self.base + self.used()) <= self.data_base
    }
}

/// Układ symboli rozdziału przy konsolidacji.
#[derive(Default)]
struct Ctx {
    const_base: u32,
    const_lo: u32,
    n_consts: u32,
    addr_lo: u32,
    work_base: u32,
    pool_top: i64,
    main_base: i64,
    data_base: i64,
}

impl Ctx {
    /// Adres słowa pola bloków o adresie względnym `rel`: bloki programu głównego (`rel` poniżej
    /// `pool_top`) pod samą górą pamięci, reszta (tablice i bloki podprogramów) pod nimi.
    fn pool(&self, rel: i64) -> i64 {
        if rel < self.pool_top {
            self.main_base + rel
        } else {
            self.data_base + rel - self.pool_top
        }
    }
}

/// Błąd 21/99 [G 379]: program nie mieści się w PAO, z podziałem dla każdego rozdziału.
fn fit_error(fits: &[Fit], top: u32) -> RunError {
    let mut msg = format!(
        "błąd translacji 99: rozdział nie mieści się w pamięci programu (od {CODE_BASE} do {top}; kod od dołu, bloki i zmienne od góry, rozdziały nakładają się)"
    );
    for f in fits {
        let avail = i64::from(top) - i64::from(f.base);
        let need = i64::from(f.used()) + i64::from(f.main) + i64::from(f.own);
        let rest = if need <= avail {
            format!("wolne {}", avail - need)
        } else {
            format!("BRAK {}", need - avail)
        };
        msg.push_str(&format!(
            "\n  rozdział {}: kod {}, stałe {}, miejsca robocze {}, zmienne {}, bloki {} (program główny {}, rozdział {}); razem {need} z {avail}: {rest}",
            f.number, f.code, f.consts, f.work, f.vars, f.main + f.own, f.main, f.own
        ));
    }
    let mut e = link_error(msg);
    e.translator_code = Some(99);
    e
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
        self.line_now = Some(n);
        self.items.push(Item::Line(n));
    }

    /// Wiersz, który tablica wierszy przypisze następnemu słowu kodu.
    pub fn line_now(&self) -> Option<u32> {
        self.line_now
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
        let lo = self.floors.consts.0 as usize;
        let i = match self.consts[lo..].iter().position(|&c| c == word) {
            Some(i) => lo + i,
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

    /// Dwie kolejne stałe-adresy (para `E'`, `E"` funkcji przekazywanej przez nazwę), do
    /// skopiowania jednym `UAM`/`PAM`; bez powtórzeń pary.
    pub fn addr_constant_pair(&mut self, a: Operand, b: Operand) -> Sym {
        let lo = self.floors.addr_consts.0 as usize;
        let pair = [(a, false), (b, false)];
        let i = match self.addr_consts[lo..].windows(2).position(|w| w == pair) {
            Some(i) => lo + i,
            None => {
                self.addr_consts.extend(pair);
                self.addr_consts.len() - 2
            }
        };
        Sym::AddrConst(i as u32)
    }

    /// Stała-adres z bitem modyfikacji B: słowo `SKO adres +` (wskaźnik na blok [13 §5.2]).
    pub fn addr_constant_b(&mut self, o: Operand) -> Sym {
        self.addr_constant_mod(o, true)
    }

    fn addr_constant_mod(&mut self, o: Operand, b: bool) -> Sym {
        let lo = self.floors.addr_consts.0 as usize;
        let i = match self.addr_consts[lo..].iter().position(|&c| c == (o, b)) {
            Some(i) => lo + i,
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
        let lo = self.floors.consts.0 as usize;
        let i = match self.consts[lo..]
            .windows(2)
            .position(|w| w[0] == w1 && w[1] == w2)
        {
            Some(i) => lo + i,
            None => {
                self.consts.push(w1);
                self.consts.push(w2);
                self.consts.len() - 2
            }
        };
        Sym::Const(i as u32)
    }

    /// Początek rozdziału: stałe, miejsca robocze i bloki liczą się od zera dla każdego rozdziału
    /// (rozdziały nakładają się w pamięci), a stałe nie są współdzielone między nimi.
    pub fn begin_chapter(&mut self) {
        self.floors = ChapterRanges {
            consts: (self.consts.len() as u32, 0),
            addr_consts: (self.addr_consts.len() as u32, 0),
            work: 0,
            pool_blocks: (self.pool_blocks.len() as u32, 0),
            pool_init: (self.pool_init.len() as u32, 0),
        };
        self.work = 0;
        // Tablica wierszy jest osobna dla każdego rozdziału.
        self.line_now = None;
    }

    /// Zakresy bieżącego rozdziału (od [`Program::begin_chapter`]).
    pub fn chapter_ranges(&self) -> ChapterRanges {
        let f = self.floors;
        ChapterRanges {
            consts: (f.consts.0, self.consts.len() as u32),
            addr_consts: (f.addr_consts.0, self.addr_consts.len() as u32),
            work: self.work,
            pool_blocks: (f.pool_blocks.0, self.pool_blocks.len() as u32),
            pool_init: (f.pool_init.0, self.pool_init.len() as u32),
        }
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
                Param::Tag(o, t) => Item::AddrWordTag(o, t),
                Param::Imm(v) => Item::Word(v),
            });
        }
    }

    /// Wkleja wstawkę SAS; `names` wiąże nazwy z listy z adresami w obrazie [13 §1.4, §2.8].
    /// `frame` to słowo `F'` ramki podprogramu, w którym leży wstawka (`None` w programie głównym).
    pub fn add_insert(
        &mut self,
        insert: crate::sas::Insert,
        names: Vec<(String, Operand)>,
        frame: Option<Operand>,
    ) {
        self.inserts.push((insert, names, frame));
        let i = self.inserts.len() - 1;
        self.push(Item::Sas(i));
    }

    /// Zgłasza słowo zastępcze funkcji (`E'`, `E"`) do tabeli rozdziału.
    pub fn add_surrogate(&mut self, at: Operand) {
        self.surrogates.push(at);
    }

    /// Rozkazy i dane programu (do testów generatora).
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Zastępuje pozycję `i` ciągiem pozycji (rozwinięcie zaczepu w miejscu użycia).
    pub fn splice(&mut self, i: usize, with: Vec<Item>) {
        self.items.splice(i..=i, with);
        self.b_cache = None;
    }

    /// Wiersz ostatniego znacznika przed pozycją `i` (0, gdy go nie ma).
    pub fn line_before(&self, i: usize) -> u32 {
        self.items[..i]
            .iter()
            .rev()
            .find_map(|it| match it {
                Item::Line(n) => Some(*n),
                _ => None,
            })
            .unwrap_or(0)
    }

    /// Liczba pozycji (miejsce do [`Program::move_tail`]).
    pub fn mark(&self) -> usize {
        self.items.len()
    }

    /// Przenosi pozycje od `from` do końca na miejsce `at` (przed pozycje `at..from`): kod, który
    /// generator musi wstawić przed już wygenerowany. Etykiety są pozycjami, więc idą razem z nim.
    pub fn move_tail(&mut self, at: usize, from: usize) {
        let n = self.items.len() - from;
        self.items[at..].rotate_right(n);
        self.b_cache = None;
    }

    /// Konsolidacja z nakładaniem rozdziałów [G 215, 216, 244]. Kod każdego rozdziału leży od
    /// wspólnego adresu (za obszarem SO) w górę: `[kod][stałe][miejsca robocze][zmienne]`.
    /// Dane leżą od góry pamięci (`top`, `PAO : n`) w dół: bloki programu głównego (te same
    /// adresy w każdym rozdziale), pod nimi tablice i bloki podprogramów rozdziału. Rozmiar
    /// sprawdza się dla każdego rozdziału osobno (błąd translacji 99).
    pub fn link(&self) -> Result<Image, RunError> {
        if self.chapters.is_empty() && self.entry_label.is_none() {
            return self.as_one_chapter().link();
        }
        let top = match self.top {
            0 => ADDR_LIMIT as u32,
            n => n.min(ADDR_LIMIT as u32),
        };
        let pool_top = i64::from(self.pool_top);
        let main_base = i64::from(top) - pool_top;
        let mut label_item: Vec<Option<usize>> = vec![None; self.labels.len()];
        for (i, it) in self.items.iter().enumerate() {
            if let Item::Label(l) = it {
                label_item[*l as usize] = Some(i);
            }
        }
        let span = |c: &ChapterMeta| {
            let s = label_item[c.start as usize].expect("początek rozdziału");
            let e = label_item[c.end as usize].expect("koniec rozdziału");
            s..e + 1
        };
        let first = self
            .chapters
            .first()
            .map_or(self.items.len(), |c| span(c).start);
        let words_in = |r: std::ops::Range<usize>| -> u32 {
            self.items[r]
                .iter()
                .map(|i| match i {
                    Item::Ins { .. }
                    | Item::AddrWord(_)
                    | Item::AddrWordInd(_)
                    | Item::AddrWordTag(..)
                    | Item::Word(_) => 1,
                    Item::Sas(k) => self.inserts[*k].0.len() as u32,
                    _ => 0,
                })
                .sum()
        };
        let chap_base = CODE_BASE + words_in(0..first);
        // Układ i zajętość każdego rozdziału.
        let mut fits: Vec<Fit> = Vec::new();
        for c in &self.chapters {
            let r = &c.ranges;
            let code = words_in(span(c));
            let consts = (r.consts.1 - r.consts.0) + (r.addr_consts.1 - r.addr_consts.0);
            let work = 2 * r.work;
            let vars: u32 = self.vars[c.vars.0 as usize..c.vars.1 as usize]
                .iter()
                .map(|v| v.1)
                .sum();
            let chapter_data = i64::from(c.pool_len) - pool_top;
            fits.push(Fit {
                number: c.number,
                code,
                consts,
                work,
                vars,
                main: self.pool_top,
                own: chapter_data.max(0) as u32,
                base: chap_base,
                data_base: main_base - chapter_data.max(0),
            });
        }
        if fits.iter().any(|f| !f.fits()) {
            return Err(fit_error(&fits, top));
        }
        // Adresy etykiet i zmiennych.
        let mut label_addr: Vec<Option<u32>> = vec![None; self.labels.len()];
        let mut var_addr: Vec<u32> = vec![0; self.vars.len()];
        let mut place_labels = |r: std::ops::Range<usize>, base: u32| {
            let mut at = base;
            for it in &self.items[r] {
                match it {
                    Item::Label(l) => label_addr[*l as usize] = Some(at),
                    Item::Line(_) => {}
                    Item::Sas(k) => at += self.inserts[*k].0.len() as u32,
                    _ => at += 1,
                }
            }
        };
        place_labels(0..first, CODE_BASE);
        for c in &self.chapters {
            place_labels(span(c), chap_base);
        }
        for (c, f) in self.chapters.iter().zip(&fits) {
            let mut next = f.var_base();
            for i in c.vars.0..c.vars.1 {
                var_addr[i as usize] = next;
                next += self.vars[i as usize].1;
            }
        }
        let mut mem = vec![0u32; top as usize];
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
        // Wejście bez rozdziału startowego (błąd RN): kod przed rozdziałami.
        let none = Ctx::default();
        let (pre, ..) = self.build(0..first, CODE_BASE, &none, &label_addr, &var_addr)?;
        mem[CODE_BASE as usize..CODE_BASE as usize + pre.len()].copy_from_slice(&pre);
        let label = |l: LabelId| label_addr[l as usize].unwrap_or(0);
        let mut chapters: Vec<ChapterInfo> = Vec::new();
        for (c, f) in self.chapters.iter().zip(&fits) {
            let r = &c.ranges;
            let ctx = Ctx {
                const_base: f.base + f.code,
                const_lo: r.consts.0,
                n_consts: r.consts.1 - r.consts.0,
                addr_lo: r.addr_consts.0,
                work_base: f.base + f.code + f.consts,
                pool_top,
                main_base,
                data_base: f.data_base,
            };
            let (mut image, lines, macros, inserts) =
                self.build(span(c), f.base, &ctx, &label_addr, &var_addr)?;
            let mut surrogates: Vec<u32> = self
                .surrogates
                .iter()
                .filter_map(|&o| self.resolve(&ctx, &label_addr, &var_addr, o).ok())
                .filter(|a| (f.base..f.base + f.used()).contains(a))
                .collect();
            surrogates.sort_unstable();
            surrogates.dedup();
            let resolve = |o: Operand| self.resolve(&ctx, &label_addr, &var_addr, o);
            image.resize(f.used() as usize, 0);
            let cb = f.code as usize;
            for (i, k) in self.consts[r.consts.0 as usize..r.consts.1 as usize]
                .iter()
                .enumerate()
            {
                image[cb + i] = *k;
            }
            let ab = cb + ctx.n_consts as usize;
            for (i, o) in self.addr_consts[r.addr_consts.0 as usize..r.addr_consts.1 as usize]
                .iter()
                .enumerate()
            {
                image[ab + i] = resolve(o.0)? | if o.1 { BIT_B } else { 0 };
            }
            for (v, words) in &self.var_inits {
                if (c.vars.0..c.vars.1).contains(v) {
                    let at = (var_addr[*v as usize] - f.base) as usize;
                    image[at..at + words.len()].copy_from_slice(words);
                }
            }
            // Dane `TABLICA` i zero ułamkowe wpisuje wykonanie przy wejściu do rozdziału [G 215].
            let abs = |r: u32| ctx.pool(i64::from(r)) as u32;
            chapters.push(ChapterInfo {
                number: c.number,
                entry: label(c.entry),
                base: f.base,
                image,
                lines,
                macros,
                inserts,
                surrogates,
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
            });
        }
        let start_chapter =
            (self.entry_label.is_none() && !self.chapters.is_empty()).then_some(self.start_chapter);
        if let Some(c) = start_chapter.and_then(|c| chapters.get(c)) {
            let at = c.base as usize;
            mem[at..at + c.image.len()].copy_from_slice(&c.image);
        }
        let entry = match self.entry_label {
            Some(l) => label(l),
            None => chapters
                .get(self.start_chapter)
                .map_or(CODE_BASE, |c| c.entry),
        };
        let layout = Layout {
            code_base: CODE_BASE,
            pool_base: main_base as u32,
            end: top,
        };
        let structs = self
            .structs
            .iter()
            .map(|d| {
                let f = &fits[(d.chapter as usize).min(fits.len().saturating_sub(1))];
                let main = d.formal || i64::from(d.base) < pool_top;
                let ctx = Ctx {
                    pool_top,
                    main_base,
                    data_base: f.data_base,
                    ..Ctx::default()
                };
                StructDesc {
                    base: if d.formal {
                        0
                    } else {
                        ctx.pool(i64::from(d.base)) as u32
                    },
                    // Wierzchołek bloków programu głównego albo początek tych bloków (nad polem
                    // rozdziału) [G 82].
                    limit: if main { top } else { main_base as u32 },
                    ..d.clone()
                }
            })
            .collect();
        Ok(Image {
            chapters,
            data: None,
            start_chapter,
            programs: self.programs.max(1),
            structs,
            mem,
            entry,
            layout,
            texts: self.texts.clone(),
            stop_labels: self.stop_labels.clone(),
            errors: self.errors.clone(),
            mode: self.mode,
            header_keys: self.header_keys,
            vars: self
                .vars
                .iter()
                .zip(&var_addr)
                .map(|((n, _), &a)| (n.clone(), a))
                .collect(),
            listing: self.listing(),
        })
    }

    /// Program zbudowany ręcznie (bez rozdziałów, testy) jako jeden rozdział.
    fn as_one_chapter(&self) -> Program {
        let mut p = self.clone();
        let start = p.new_label("CH0", true);
        let end = p.new_label("CH0E", false);
        p.items.insert(0, Item::Label(start));
        p.items.push(Item::Label(end));
        p.chapters.push(ChapterMeta {
            number: 0,
            start,
            end,
            entry: start,
            vars: (0, p.vars.len() as u32),
            tables: Vec::new(),
            zero_flt: Vec::new(),
            pm_vars: Vec::new(),
            pm_blocks: Vec::new(),
            ranges: ChapterRanges {
                consts: (0, p.consts.len() as u32),
                addr_consts: (0, p.addr_consts.len() as u32),
                work: p.work,
                pool_blocks: (0, p.pool_blocks.len() as u32),
                pool_init: (0, p.pool_init.len() as u32),
            },
            pool_len: p.pool_top,
        });
        p
    }

    /// Adres symbolu w układzie rozdziału.
    fn resolve(
        &self,
        ctx: &Ctx,
        label_addr: &[Option<u32>],
        var_addr: &[u32],
        o: Operand,
    ) -> Result<u32, RunError> {
        let base = match o.sym {
            Sym::Abs(a) => i64::from(a),
            Sym::Label(l) => i64::from(label_addr[l as usize].ok_or_else(|| {
                link_error(format!(
                    "etykieta {} nie ma miejsca",
                    self.labels[l as usize].0
                ))
            })?),
            Sym::Var(i) => i64::from(var_addr[i as usize]),
            Sym::Const(i) => i64::from(ctx.const_base + i - ctx.const_lo),
            Sym::AddrConst(i) => i64::from(ctx.const_base + ctx.n_consts + i - ctx.addr_lo),
            Sym::Work(i) => i64::from(ctx.work_base + 2 * i),
            Sym::Rt(s) => i64::from(s.entry()),
            // Pole bloków: przesunięcie to adres względny (`Pool(0) + rel`), mapowany jako całość.
            Sym::Pool(r) => ctx.pool(i64::from(r) + i64::from(o.offset)),
        };
        let v = if matches!(o.sym, Sym::Pool(_)) {
            base
        } else {
            base + i64::from(o.offset)
        };
        if !(0..ADDR_LIMIT as i64).contains(&v) {
            return Err(link_error(format!("adres {v} poza pamięcią adresowalną")));
        }
        Ok(v as u32)
    }

    /// Słowa kodu pozycji `range` od adresu `base`, tablica wierszy i makra wstawek SAS.
    #[allow(clippy::type_complexity)]
    fn build(
        &self,
        range: std::ops::Range<usize>,
        base: u32,
        ctx: &Ctx,
        label_addr: &[Option<u32>],
        var_addr: &[u32],
    ) -> Result<
        (
            Vec<u32>,
            Vec<(u32, u32)>,
            std::collections::HashMap<u32, crate::sas::Macro>,
            Vec<SasField>,
        ),
        RunError,
    > {
        let resolve = |o: Operand| self.resolve(ctx, label_addr, var_addr, o);
        let mut buf: Vec<u32> = Vec::new();
        let mut lines: Vec<(u32, u32)> = Vec::new();
        let mut macros = std::collections::HashMap::new();
        let mut fields = Vec::new();
        for it in &self.items[range] {
            let at = base + buf.len() as u32;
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
                    buf.push(
                        o.word | part | if *b { BIT_B } else { 0 } | if *p { BIT_IND } else { 0 },
                    );
                }
                Item::AddrWord(o) => buf.push(resolve(*o)?),
                Item::AddrWordInd(o) => buf.push(resolve(*o)? | BIT_IND),
                Item::AddrWordTag(o, t) => buf.push(resolve(*o)? | t),
                Item::Word(v) => buf.push(v & WORD),
                Item::Sas(k) => {
                    let (ins, names, frame) = &self.inserts[*k];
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
                    let frame = match frame {
                        Some(f) => Some(resolve(*f)?),
                        None => None,
                    };
                    fields.push(SasField {
                        start: at,
                        end: at + words.len() as u32,
                        frame,
                    });
                    buf.extend_from_slice(&words);
                }
            }
        }
        Ok((buf, lines, macros, fields))
    }

    fn sym_name(&self, o: Operand, pb: (u32, u32)) -> String {
        let base = match o.sym {
            Sym::Abs(a) => a.to_string(),
            Sym::Label(l) => self.labels[l as usize].0.clone(),
            Sym::Var(i) => self.vars[i as usize].0.clone(),
            Sym::Const(i) => format!("K{}", i + 1),
            Sym::AddrConst(i) => format!("K{}", self.consts.len() as u32 + i + 1),
            Sym::Work(0) => "W".to_string(),
            Sym::Work(i) => return plus_text("W", 2 * i64::from(i) + i64::from(o.offset)),
            Sym::Rt(s) => s.name().to_string(),
            Sym::Pool(r) => return self.pool_name(i64::from(r) + i64::from(o.offset), pb),
        };
        plus_text(&base, i64::from(o.offset))
    }

    /// Adres w polu bloków jako `NAZWA + k` (blok, w którym leży) albo `POLE + k`.
    fn pool_name(&self, rel: i64, pb: (u32, u32)) -> String {
        match self.pool_blocks[pb.0 as usize..pb.1 as usize]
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
                Item::AddrWord(o) | Item::AddrWordInd(o) | Item::AddrWordTag(o, _) => {
                    std::slice::from_ref(o)
                }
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
        let mut label_item: Vec<usize> = vec![0; self.labels.len()];
        for (i, it) in self.items.iter().enumerate() {
            if let Item::Label(l) = it {
                label_item[*l as usize] = i;
            }
        }
        let first = self
            .chapters
            .first()
            .map_or(self.items.len(), |c| label_item[c.start as usize]);
        if first > 0 {
            self.listing_section(
                &mut s,
                &used,
                0..first,
                &ChapterRanges::default(),
                (0, 0),
                0,
            );
        }
        for c in &self.chapters {
            s.push_str(&format!(
                "/* ===== rozdział {}: nakłada się na inne od adresu {CODE_BASE}; bloki programu głównego {} słów, pole rozdziału {} ===== */\n",
                c.number,
                self.pool_top,
                i64::from(c.pool_len) - i64::from(self.pool_top)
            ));
            let r = label_item[c.start as usize]..label_item[c.end as usize] + 1;
            self.listing_section(&mut s, &used, r, &c.ranges, c.vars, c.pool_len);
        }
        s
    }

    /// Kod, stałe, miejsca robocze, zmienne i pole bloków jednego rozdziału.
    fn listing_section(
        &self,
        s: &mut String,
        used: &[bool],
        items: std::ops::Range<usize>,
        r: &ChapterRanges,
        vars: (u32, u32),
        pool_len: u32,
    ) {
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
        for it in &self.items[items] {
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
                        t.push_str(&self.sym_name(*arg, r.pool_blocks));
                    }
                    if *b {
                        t.push_str(" +");
                    }
                    if *p {
                        t.push_str(" *");
                    }
                    emit(s, &mut pending, t, line_note.take().map(|n| n.to_string()));
                }
                Item::AddrWord(o) => {
                    let t = format!("SKO {}", self.sym_name(*o, r.pool_blocks));
                    emit(s, &mut pending, t, None);
                }
                Item::AddrWordInd(o) => {
                    let t = format!("SKO {} *", self.sym_name(*o, r.pool_blocks));
                    emit(s, &mut pending, t, None);
                }
                Item::AddrWordTag(o, tag) => {
                    let t = format!("SKO {}", self.sym_name(*o, r.pool_blocks));
                    emit(s, &mut pending, t, Some(super::rt::drum_tag_text(*tag)));
                }
                Item::Word(v) => {
                    emit(s, &mut pending, word_text(*v), None);
                }
                Item::Sas(k) => {
                    let n = self.inserts[*k].0.len();
                    emit(
                        s,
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
        if r.consts.0 < r.consts.1 || r.addr_consts.0 < r.addr_consts.1 {
            s.push_str("/* stałe */\n");
            for i in r.consts.0..r.consts.1 {
                tail(s, format!("K{}", i + 1), word_text(self.consts[i as usize]));
            }
            for i in r.addr_consts.0..r.addr_consts.1 {
                let o = &self.addr_consts[i as usize];
                let i = i as usize;
                tail(
                    s,
                    format!("K{}", self.consts.len() + i + 1),
                    format!(
                        "SKO {}{}",
                        self.sym_name(o.0, r.pool_blocks),
                        if o.1 { " +" } else { "" }
                    ),
                );
            }
        }
        if r.work > 0 {
            s.push_str("/* miejsca robocze */\n");
            tail(s, "W".into(), format!("REZE {}", 2 * r.work));
        }
        if vars.0 < vars.1 {
            s.push_str("/* zmienne proste */\n");
            for i in vars.0 as usize..vars.1 as usize {
                let (n, words) = &self.vars[i];
                let init = self
                    .var_inits
                    .iter()
                    .find(|(v, _)| *v as usize == i)
                    .map(|(_, w)| w.as_slice());
                let word = |k: u32| init.and_then(|w| w.get(k as usize)).map_or(0, |&x| x);
                tail(s, n.clone(), word_text(word(0)));
                for k in 1..*words {
                    tail(s, String::new(), word_text(word(k)));
                }
            }
        }
        if pool_len > 0 {
            s.push_str("/* pole bloków (dane: TABLICA, zero ułamkowe; reszta zera) */\n");
            for b in &self.pool_blocks[r.pool_blocks.0 as usize..r.pool_blocks.1 as usize] {
                let mut data: Vec<String> = Vec::new();
                for (rel, w) in &self.pool_init[r.pool_init.0 as usize..r.pool_init.1 as usize] {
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
                tail(s, b.name.clone(), format!("REZE {}{note}", b.words));
            }
        }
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
    /// Adres z opisem w wolnych bitach słowa ([`Item::AddrWordTag`]).
    Tag(Operand, u32),
}

const _: () = assert!(RT_BASE as usize + RT_COUNT * RT_STRIDE as usize <= crate::interp::SYS_WORDS);
