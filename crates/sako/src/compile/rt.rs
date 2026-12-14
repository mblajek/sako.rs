//! Usługi gospodarza (`RT_n`) i pętla uruchomienia skompilowanego programu: emulator ZAM-41
//! plus dyspozytor usług (docs/kompilator.md §2, §3).
//!
//! Wywołanie usługi to `SSL RT_n` i słowa parametrów; `SSL` zapisuje ULR (adres rozkazu `SSL`)
//! w słowie `RT_n` i skacze na `RT_n + 1`, gdzie czeka pułapka gospodarza. Gospodarz czyta
//! parametry spod adresu `SSL + 1`, wykonuje usługę i wraca na pierwsze słowo za parametrami
//! (to samo robi `WRO RT_n` w podprogramie bibliotecznym, więc usługę można zastąpić kodem SAS
//! bez zmiany kodu wywołującego). Parametr adresowy to słowo z adresem i bitami B/P jak w rozkazie
//! (czytane przez [`Cpu::effective_address`]), parametr natychmiastowy to liczba.

mod dbl;
pub use dbl::*;

use super::asm::Image;
use crate::ast::BinOp;
use crate::hcode::HCode;
use crate::interp::{
    arith_binary, arith_convert, flt_error, fmt_int, fmt_pm_value, open_signal, postmortem_print,
    print_value_fn, program_error, read_block_values, read_number_value, std_eval,
    termination_text_of, AbortCheck, Env, ErrorKind, Input, Output, ReelSet, RunError, SoftError,
    StdFnId, Termination, Value, DEFAULT_DRUM_WORDS, DRUM_OUT_OF_RANGE_IS_ERROR, MAX_DRUM_WORDS,
    POST_MORTEM_BLOCK_LIMIT, TAPE_ERROR_IS_FATAL,
};
use crate::kw6;
use crate::num::flt48::{Flt48, FltError};
use crate::num::int24::{Int24, OverflowFlag};
use crate::num::octal::{fmt_octal_long, fmt_octal_short};
use crate::zam41::cpu::{Cpu, Stop};
use std::cmp::Ordering;

/// Adres wejścia pierwszej usługi w obszarze SO. Słowa 58–97 leżą w SO za SWW (38, 57) i przed
/// słowem 123 (podprogramy SO) i polem rozdzielacza we/wy (128–855) [rozkazy §7.1]; K1/K2 miały
/// wejścia od 96, ale od K3 usług jest 20 (zakres 96–123 starczał na 14).
pub const RT_BASE: u32 = 58;
/// Odstęp wejść: słowo `RT_n` (ULR) i słowo pułapki `RT_n + 1`.
pub const RT_STRIDE: u32 = 2;
/// Liczba usług (słowa 58–107).
pub const RT_COUNT: usize = 26;
/// Pierwszy adres za wejściami usług.
const RT_END: u32 = RT_BASE + RT_STRIDE * RT_COUNT as u32;

/// Funkcje standardowe dostępne przez usługę [`Service::Std`], w kolejności kodów 0…; kod
/// [`STD_POW`] to potęgowanie `^`.
pub const STD_FUNCS: [&str; 18] = [
    "ABS", "ENT", "SIN", "COS", "TG", "ASN", "ACS", "ATG", "PWK", "PWS", "LN", "EXP", "DIV", "MOD",
    "SGN", "ARC", "MAX", "MIN",
];
/// Kod potęgowania w usłudze `Std`.
pub const STD_POW: u32 = 32;
/// Największa liczba argumentów usługi `Std`.
pub const STD_MAX_ARGS: u32 = 8;

/// Usługa gospodarza.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    /// `DRUKUJ (a1) x` dla całkowitych. Parametry: adres `a1`, adres `x`.
    DrukujInt,
    /// `TEKST`. Parametr: indeks tekstu w [`Image::texts`].
    Tekst,
    /// `LINIA n`. Parametr: adres `n`.
    Linia,
    /// `SPACJA n`. Parametr: adres `n`.
    Spacja,
    /// `STOP etykieta`. Parametr: 0 bez etykiety, inaczej indeks + 1 w [`Image::stop_labels`].
    Stop,
    /// `KONIEC`.
    Koniec,
    /// Koniec tekstu programu bez `KONIEC`.
    KoniecTekstu,
    /// Błąd wykonania. Parametr: indeks w [`Image::errors`].
    Blad,
    /// Liczba całkowita → ułamkowa. Parametry: adres źródła (1 słowo), adres wyniku (2 słowa).
    Itof,
    /// Ułamkowa → całkowita przez zaokrąglenie do całości [G 61–62]. Parametr: adres źródła
    /// (2 słowa). Wynik w A, nadmiar ustawia N.
    Ftoi,
    /// Porównanie liczb ułamkowych. Parametry: adresy `a`, `b`; za nimi trzy słowa `SKO` (dla
    /// `a < b`, `a > b`, `a = b`): gospodarz wraca na pierwsze, drugie albo trzecie z nich.
    Fcmp,
    /// `DRUKUJ (a1,a2[,a3]) x`. Parametry: słowo opisu (młodszy bajt: liczba parametrów 2 albo 3,
    /// bit 8: `x` całkowite), adresy `a1`, `a2`, `a3` (przy dwóch parametrach wskazuje cokolwiek),
    /// adres `x`.
    DrukujFlt,
    /// `CZYTAJ x` zmiennej prostej. Parametry: 1 = całkowita, 0 = ułamkowa; adres zmiennej.
    Czytaj,
    /// Funkcja standardowa albo potęgowanie. Parametry: słowo opisu (bity 0–7: kod z
    /// [`STD_FUNCS`] albo [`STD_POW`], 8–15: liczba argumentów, 16–23: maska argumentów
    /// całkowitych, bit `k` = argument `k`), adres wyniku (1 słowo dla całkowitego, 2 dla
    /// ułamkowego), adresy argumentów.
    Std,
    /// `CZYTAJ *A` / `CZYTAJ OKTALNIE *A` bloku. Parametry: opis (bit 0: całkowity, bit 1:
    /// oktalnie, bity 8–15: liczba wymiarów `n`), adres elementu zerowego, adresy `n` słów
    /// wymiarów (zakres + 1; rozmiar to ich iloczyn).
    CzytajBlok,
    /// `STRUKTURA`. Parametry: opis (bity 0–7: liczba zakresów `n`, bity 8–15: liczba słów
    /// wymiarów bloku `m ≥ n`), indeks w [`Image::structs`], adresy `n` obliczonych zakresów,
    /// adresy `m` słów wymiarów bloku (wpisuje tam zakres + 1, a nadmiarowe słowa dostają 1).
    Struktura,
    /// `CZYTAJ WIERSZ : a`. Parametr: adres elementu zerowego bloku.
    CzytajWiersz,
    /// `DRUKUJ WIERSZ : a`. Parametr: adres elementu zerowego bloku.
    DrukujWiersz,
    /// `DRUKUJ OKTALNIE x`. Parametry: 1 = całkowite, 0 = ułamkowe; adres `x`.
    DrukujOkt,
    /// Obrót cykliczny A (albo AM) o liczbę przesunięć spoza zakresu rozkazów `LCA`/`LCD`
    /// z parametrem w B (zdania logiczne, `X*n` ze zmienną `n`, |n| > 23 albo > 47). Parametry:
    /// opis (bit 0: AM jako 48 bitów, bit 1: przeciwny kierunek), adres liczby przesunięć.
    Obrot,
    /// Bęben (K5). Parametry: opis (bity 0–7: operacja 0 = ustaw adres bębnowy, 1 = zapis pozycji,
    /// 2 = odczyt pozycji; bit 8: całkowita; bit 9: cały blok; bity 16–23: liczba dalszych
    /// parametrów `k`), adres wartości (dla operacji 0 adres numeru słowa bębna), dla bloku adresy
    /// `k − 1` wymiarów.
    Beben,
    /// Taśmy magnetyczne i `CHR`/`BTM` (K5). Parametry: opis (bity 0–7: operacja [`TAPE_OPEN`]…,
    /// bity 8–15: argument operacji, bity 16–23: liczba dalszych parametrów), potem parametry
    /// operacji (adres stacji itd.). Wynik (`CHR`, `BTM`, `ZAPISZ`) w A.
    Tasma,
    /// `IDZ DO ROZDZIALU n`. Parametr: adres numeru rozdziału.
    Rozdzial,
    /// Błąd wykonania ze wspólnego zaczepu rozdziału (kompilator.md §16). Parametry: indeks
    /// w [`Image::errors`], adres słowa śladu: wiersz błędu to wiersz rozkazu `SSL`, który zapisał
    /// tam ULR (miejsce wywołania zaczepu), a nie wiersz samego zaczepu.
    BladSlad,
    /// Bęben krótko (kompilator.md §16): ciąg słów `SKO adres` z opisem w bitach, których adres
    /// nie używa: bity 15–16 operacja ([`DRUM_POS`], [`DRUM_WRITE`], [`DRUM_READ`]), bit 17
    /// całkowita, bit 23 ostatnie słowo ciągu. Ustawienie adresu i zmienne proste (albo elementy
    /// o stałym miejscu) jednej listy `PISZ NA BEBEN` / `CZYTAJ Z BEBNA` w jednym wywołaniu.
    BebenK,
    /// Funkcje dwuprecyzyjne (`rt/dbl.rs`). Parametry: słowo opisu (bity 0–7 operacja `DBL_*`,
    /// bity 8–15 maska pozycji argumentów-wyrażeń, bity 16–23 liczba dalszych parametrów `k`),
    /// potem adresy bloków i argumentów zależnie od operacji.
    Dbl,
}

/// Bity opisu słowa usługi [`Service::BebenK`].
pub const DRUM_TAG_SHIFT: u32 = 15;
pub const DRUM_TAG_INT: u32 = 1 << 17;
pub const DRUM_TAG_LAST: u32 = 1 << 23;
const DRUM_TAG_MASK: u32 = 0x3F << DRUM_TAG_SHIFT | DRUM_TAG_LAST;

/// Opis słowa usługi [`Service::BebenK`] do listingu.
pub fn drum_tag_text(tag: u32) -> String {
    let op = match (tag >> DRUM_TAG_SHIFT) & 3 {
        DRUM_POS => "adres bębnowy",
        DRUM_WRITE => "pisz",
        _ => "czytaj",
    };
    let kind = match ((tag >> DRUM_TAG_SHIFT) & 3, tag & DRUM_TAG_INT != 0) {
        (DRUM_POS, _) => "",
        (_, true) => ", całkowita",
        (_, false) => ", ułamkowa",
    };
    let last = if tag & DRUM_TAG_LAST != 0 {
        ", ostatnie"
    } else {
        ""
    };
    format!("bęben: {op}{kind}{last}")
}

/// Operacje usługi [`Service::Tasma`].
pub const TAPE_OPEN: u32 = 1;
pub const TAPE_WRITE: u32 = 2;
pub const TAPE_CLOSE: u32 = 3;
pub const TAPE_FIND: u32 = 4;
pub const TAPE_SEEK: u32 = 5;
pub const TAPE_FETCH: u32 = 6;
pub const TAPE_CHANGE: u32 = 7;
pub const TAPE_CHR: u32 = 8;
pub const TAPE_BTM: u32 = 9;
/// Operacje usługi [`Service::Beben`].
pub const DRUM_POS: u32 = 0;
pub const DRUM_WRITE: u32 = 1;
pub const DRUM_READ: u32 = 2;

impl Service {
    pub const ALL: [Service; RT_COUNT] = [
        Service::DrukujInt,
        Service::Tekst,
        Service::Linia,
        Service::Spacja,
        Service::Stop,
        Service::Koniec,
        Service::KoniecTekstu,
        Service::Blad,
        Service::Itof,
        Service::Ftoi,
        Service::Fcmp,
        Service::DrukujFlt,
        Service::Czytaj,
        Service::Std,
        Service::CzytajBlok,
        Service::Struktura,
        Service::CzytajWiersz,
        Service::DrukujWiersz,
        Service::DrukujOkt,
        Service::Obrot,
        Service::Beben,
        Service::Tasma,
        Service::Rozdzial,
        Service::BladSlad,
        Service::BebenK,
        Service::Dbl,
    ];

    pub fn index(self) -> u32 {
        Service::ALL
            .iter()
            .position(|&s| s == self)
            .expect("na liście") as u32
    }

    /// Adres słowa `RT_n`.
    pub fn entry(self) -> u32 {
        RT_BASE + RT_STRIDE * self.index()
    }

    /// Liczba słów parametrów; `None` dla usługi o zmiennej liczbie ([`Service::Std`]).
    pub fn params(self) -> Option<usize> {
        match self {
            Service::DrukujInt
            | Service::Itof
            | Service::Fcmp
            | Service::Czytaj
            | Service::Obrot
            | Service::BladSlad => Some(2),
            Service::Koniec | Service::KoniecTekstu => Some(0),
            Service::DrukujFlt => Some(5),
            Service::Std
            | Service::CzytajBlok
            | Service::Struktura
            | Service::Beben
            | Service::Tasma
            | Service::BebenK
            | Service::Dbl => None,
            Service::DrukujOkt => Some(2),
            _ => Some(1),
        }
    }

    /// Nazwa symbolu w listingu.
    pub fn name(self) -> String {
        format!("RT{}", self.index())
    }

    pub fn describe(self) -> &'static str {
        match self {
            Service::DrukujInt => "DRUKUJ (a1) x: adres a1, adres x",
            Service::Tekst => "TEKST: indeks tekstu",
            Service::Linia => "LINIA n: adres n",
            Service::Spacja => "SPACJA n: adres n",
            Service::Stop => "STOP: 0 albo indeks etykiety + 1",
            Service::Koniec => "KONIEC",
            Service::KoniecTekstu => "koniec tekstu programu",
            Service::Blad => "błąd wykonania: indeks opisu",
            Service::Itof => "całkowita -> ułamkowa: adres źródła, adres wyniku (2 słowa)",
            Service::Ftoi => "ułamkowa -> całkowita w A, nadmiar w N: adres źródła",
            Service::Fcmp => "porównanie ułamkowych: adres a, adres b, SKO <, SKO >, SKO =",
            Service::DrukujFlt => "DRUKUJ (a1,a2[,a3]) x: opis, adresy a1 a2 a3 x",
            Service::Czytaj => "CZYTAJ x: 1 = całkowita, adres zmiennej",
            Service::Std => "funkcja standardowa: opis (kod, argc, maska), adres wyniku, argumenty",
            Service::CzytajBlok => "CZYTAJ *A: opis (typ, tryb, n), adres bloku, adresy wymiarów",
            Service::Struktura => "STRUKTURA: opis (n, indeks), adresy zakresów, adresy wymiarów",
            Service::CzytajWiersz => "CZYTAJ WIERSZ: adres bloku",
            Service::DrukujWiersz => "DRUKUJ WIERSZ: adres bloku",
            Service::DrukujOkt => "DRUKUJ OKTALNIE: 1 = całkowite, adres x",
            Service::Obrot => {
                "obrót cykliczny A/AM o dowolną liczbę: opis (długie, kierunek), adres n"
            }
            Service::Beben => "bęben: opis (operacja, typ, k), adres, adresy wymiarów bloku",
            Service::Tasma => "taśmy: opis (operacja, argument, k), parametry operacji",
            Service::Rozdzial => "IDZ DO ROZDZIALU: adres numeru",
            Service::BladSlad => "błąd wykonania z zaczepu: indeks opisu, adres słowa śladu",
            Service::Dbl => "funkcje dwuprecyzyjne: opis (operacja, maska, k), adresy bloków i argumentów",
            Service::BebenK => {
                "bęben krótko: słowa SKO adres z opisem (bity 15-16 operacja, 17 całkowita, 23 ostatnie)"
            }
        }
    }

    /// Usługa, której pułapka (`RT_n + 1`) leży pod adresem `lr`.
    fn from_trap(lr: u32) -> Option<Service> {
        if lr >= RT_END {
            return None;
        }
        let off = lr.checked_sub(RT_BASE + 1)?;
        if off % RT_STRIDE != 0 {
            return None;
        }
        Service::ALL.get((off / RT_STRIDE) as usize).copied()
    }
}

/// Ustawienia uruchomienia.
#[derive(Clone, Debug)]
pub struct RunConfig {
    /// Limit rozkazów emulatora (trafienie w pułapkę usługi też liczy się jako krok).
    pub max_steps: u64,
    /// Przerwanie czasowe (sprawdzane co 1024 kroki), jak w interpreterze.
    pub abort: Option<AbortCheck>,
    /// Znacznik zerowania licznika kroków po odczycie ze standardowego wejścia.
    pub step_reset: Option<crate::interp::StepReset>,
    /// Domyślny rejestr kluczy (bit `n` = klucz `n`); czołówka `KLUCZE` ([`Image::header_keys`])
    /// ma pierwszeństwo [10 §2.4].
    pub keys: u32,
    /// Wydruk przyczyny zakończenia i POST MORTEM po wykonaniu [10 §3.4].
    pub postmortem: bool,
    /// Liczba wykonań programu (`PROGRAM` w `PROBLEM`): ładunek `SAKOEXE2` nie ma tekstu
    /// programu, więc niesie ją tu; `None` = z obrazu.
    pub programs: Option<usize>,
}

impl Default for RunConfig {
    fn default() -> Self {
        RunConfig {
            max_steps: DEFAULT_MAX_STEPS,
            abort: None,
            step_reset: None,
            keys: 0,
            postmortem: false,
            programs: None,
        }
    }
}

/// Otoczenie wykonania poza pamięcią programu: bęben, taśmy, konsola operatora i bieżący rozdział.
/// Tak jak w interpreterze bęben i taśmy trwają między kolejnymi wykonaniami `PROGRAM`.
pub struct Host {
    pub drum: Vec<u32>,
    pub reels: ReelSet,
    /// Komunikaty konsoli operatora (poza wydrukiem programu).
    pub console: String,
    /// Indeks bieżącego rozdziału w [`Image::chapters`].
    pub chapter: usize,
    /// Kursor bębna: adres kolejnej pozycji listy `PISZ`/`CZYTAJ` [G 154].
    cursor: i64,
    /// Parametry `DRD` zapamiętane przez `PODSTAW` i reszta wiersza `CZD` (jak w interpreterze).
    drd: crate::interp::DrdParams,
    czd: crate::interp::CzdBuf,
}

impl Default for Host {
    fn default() -> Self {
        Host {
            drum: vec![0; DEFAULT_DRUM_WORDS],
            reels: ReelSet::default(),
            console: String::new(),
            chapter: 0,
            cursor: 0,
            drd: Default::default(),
            czd: Default::default(),
        }
    }
}

impl Host {
    /// Ustawia pojemność bębna (jak [`Interp::set_drum_size`](crate::interp::Interp::set_drum_size)).
    pub fn set_drum_size(&mut self, words: usize) {
        self.drum.resize(words.min(MAX_DRUM_WORDS), 0);
    }

    /// Wpisuje początkowe słowa bębna od adresu 0.
    pub fn set_drum_contents(&mut self, words: &[u32]) {
        let n = words.len().min(self.drum.len());
        for (d, w) in self.drum.iter_mut().zip(&words[..n]) {
            *d = w & 0xFF_FFFF;
        }
    }
}

/// Domyślny limit rozkazów: zdanie SAKO to kilka rozkazów, więc większy niż limit zdań
/// interpretera.
pub const DEFAULT_MAX_STEPS: u64 = 4 * crate::interp::DEFAULT_MAX_STEPS;

const ABORT_CHECK_MASK: u64 = 0x3FF;

/// Stan maszyny po zakończeniu (do testów i diagnostyki).
#[derive(Debug)]
pub struct Machine {
    pub mem: Vec<u32>,
    pub cpu: Cpu,
    pub steps: u64,
    /// Błędy miękkie (`UW`, `LN`, `BC`…) zgłoszone przez usługi.
    pub soft: Vec<SoftError>,
}

impl Machine {
    /// Zmienna prosta o danej nazwie jako liczba ułamkowa.
    pub fn flt_var(&self, img: &Image, name: &str) -> Option<Flt48> {
        img.var_addr(name)
            .map(|a| Flt48::from_words(self.mem[a as usize], self.mem[a as usize + 1]))
    }

    /// Słowo zmiennej prostej o danej nazwie jako liczba całkowita.
    pub fn int_var(&self, img: &Image, name: &str) -> Option<i32> {
        img.var_addr(name)
            .map(|a| Int24::from_word(self.mem[a as usize]).to_i32())
    }
}

fn run_error(line: u32, message: impl Into<String>) -> RunError {
    RunError {
        kind: ErrorKind::Program,
        code: None,
        translator_code: None,
        cause: None,
        line,
        message: message.into(),
    }
}

/// Komunikat dostępu poza pamięć programu (jak interpreter, 06 §10.2); przyczyna 511.
pub(super) const OUT_OF_POOL: &str =
    "dostęp poza pamięć programu (nielegalny rozkaz, przyczyna 511; G 70, 396)";

/// Zatrzymanie procesora jako błąd wykonania [rozkazy §7.2].
fn stop_error(st: Stop, line: u32) -> RunError {
    match st {
        Stop::Illegal { addr, word } => {
            let mut e = run_error(
                line,
                format!("nielegalny rozkaz (adres {addr}, słowo {word:08o}; przyczyna 512)"),
            );
            e.cause = Some(512);
            e
        }
        Stop::Memory { addr } => {
            let mut e = run_error(
                line,
                format!(
                    "dostęp poza pamięć programu (adres {addr}; nielegalny rozkaz, przyczyna 511)"
                ),
            );
            e.cause = Some(crate::interp::DEFAULT_ERROR_CAUSE);
            e
        }
        Stop::Sdy { param } => RunError {
            kind: ErrorKind::Unsupported,
            ..run_error(line, format!("SDY z parametrem {param}"))
        },
        Stop::Sto(x) => {
            let mut e = run_error(line, format!("STO {x} (przyczyna {x})"));
            e.cause = Some(x as u16);
            e
        }
    }
}

/// Wykonuje obraz; zwraca zakończenie programu.
pub fn run(
    img: &Image,
    input: &mut dyn Input,
    out: &mut dyn Output,
    cfg: &RunConfig,
) -> Result<Termination, RunError> {
    run_machine(img, input, out, cfg).0
}

/// Jak [`run`], ale zwraca też końcowy stan maszyny.
pub fn run_machine(
    img: &Image,
    input: &mut dyn Input,
    out: &mut dyn Output,
    cfg: &RunConfig,
) -> (Result<Termination, RunError>, Machine) {
    run_host(img, input, out, cfg, &mut Host::default())
}

fn fresh_machine(img: &Image, cfg: &RunConfig) -> Machine {
    let keys = img.header_keys.unwrap_or(cfg.keys);
    Machine {
        mem: img.mem.clone(),
        cpu: Cpu {
            lr: img.entry,
            mode: img.mode,
            // Klucz n na bicie 23 − n [rozkazy §5].
            keys: (0..24)
                .filter(|&n| keys & (1 << n) != 0)
                .fold(0, |r, n| r | (1 << (23 - n))),
            ..Cpu::default()
        },
        steps: 0,
        soft: Vec::new(),
    }
}

/// Wejście do rozdziału: kod i zmienne wracają do obrazu początkowego (regeneracja [G 215]),
/// dane `TABLICA` i zero ułamkowe są wpisywane, pole bloków poza tym zostaje [G 216].
fn enter_chapter(img: &Image, m: &mut Machine, host: &mut Host, ci: usize) {
    let c = &img.chapters[ci];
    // Kod i zmienne rozdziału wracają na swoje miejsce (rozdziały nakładają się); bloki programu
    // głównego zostają nietknięte [G 216].
    let a = c.base as usize;
    m.mem[a..a + c.image.len()].copy_from_slice(&c.image);
    for (addr, words) in &c.tables {
        let a = *addr as usize;
        m.mem[a..a + words.len()].copy_from_slice(words);
    }
    // Zero ułamkowe kanoniczne w parach, których nikt nie zapisał (obie połowy zerowe).
    let (z1, z2) = Flt48::ZERO.to_words();
    for &(addr, words) in &c.zero_flt {
        for k in 0..(words / 2) {
            let a = (addr + 2 * k) as usize;
            if m.mem[a] == 0 && m.mem[a + 1] == 0 {
                m.mem[a] = z1;
                m.mem[a + 1] = z2;
            }
        }
    }
    host.chapter = ci;
    m.cpu.lr = c.entry;
}

/// Wykonuje program (wszystkie wykonania `PROGRAM`, rozdziały, POST MORTEM) w danym otoczeniu.
pub fn run_host(
    img: &Image,
    input: &mut dyn Input,
    out: &mut dyn Output,
    cfg: &RunConfig,
    host: &mut Host,
) -> (Result<Termination, RunError>, Machine) {
    let mut m = fresh_machine(img, cfg);
    let mut res;
    let mut runs = 0;
    loop {
        runs += 1;
        host.cursor = 0;
        if let Some(c) = img.start_chapter {
            enter_chapter(img, &mut m, host, c);
        }
        m.steps = 0;
        res = exec(img, &mut m, host, input, out, cfg);
        // Przerwanie błędem kończy całość; inaczej program ładuje się od nowa, bęben, taśmy i dane
        // zostają [10 §1.1].
        if res.is_err() || runs >= cfg.programs.unwrap_or(img.programs).max(1) {
            break;
        }
        let soft = std::mem::take(&mut m.soft);
        m = fresh_machine(img, cfg);
        m.soft = soft;
    }
    if cfg.postmortem {
        print_postmortem(img, &m, host, &res, out);
    }
    (res, m)
}

/// POST MORTEM: zmienne i bloki programu głównego bieżącego rozdziału [10 §3.4 (b)]. Zmienna bez
/// przypisania w programie nie ma wartości [G 58] i jest pomijana (jak w interpreterze).
fn print_postmortem(
    img: &Image,
    m: &Machine,
    host: &Host,
    res: &Result<Termination, RunError>,
    out: &mut dyn Output,
) {
    let Some(c) = img.chapters.get(host.chapter) else {
        return;
    };
    let word = |a: u32| m.mem.get(a as usize).copied().unwrap_or(0);
    let value = |a: u32, int: bool| {
        fmt_pm_value(if int {
            Value::Int(Int24::from_word(int_word(word(a))))
        } else {
            Value::Flt(Flt48::from_words(word(a), word(a + 1)))
        })
    };
    let mut lines: Vec<(String, String)> = Vec::new();
    for (name, addr, int, assigned) in &c.pm_vars {
        if *assigned {
            lines.push((crate::versions::display_text(name), value(*addr, *int)));
        }
    }
    for (name, addr, int, elems) in &c.pm_blocks {
        let w = if *int { 1 } else { 2 };
        let vals: Vec<String> = (0..(*elems as usize).min(POST_MORTEM_BLOCK_LIMIT))
            .map(|k| value(addr + (k as u32) * w, *int))
            .collect();
        lines.push((name.clone(), vals.join(" ")));
    }
    let number = c.number;
    postmortem_print(&termination_text_of(number, res), lines, out);
}

/// Co zrobić po usłudze.
enum Next {
    /// Wróć na pierwsze słowo za parametrami (plus `skip` słów: wybór gałęzi przez `Fcmp`).
    Resume(u32),
    /// Koniec programu.
    End(Termination),
    /// Skok pod adres (wejście do rozdziału).
    Goto(u32),
}

#[cold]
#[inline(never)]
fn abort_message(cfg: &RunConfig) -> Option<String> {
    cfg.abort.as_ref().and_then(|check| (check.0)())
}

fn exec(
    img: &Image,
    m: &mut Machine,
    host: &mut Host,
    input: &mut dyn Input,
    out: &mut dyn Output,
    cfg: &RunConfig,
) -> Result<Termination, RunError> {
    // Pola wstawek SAS po adresach (0 = poza wstawką, k = wstawka k − 1 rozdziału) i wstawka,
    // której kod właśnie się wykonuje (PO 10.7, docs/kompilator.md §19).
    let maps = insert_maps(img);
    let mut tab: &[u16] = maps.get(host.chapter).map_or(&[], Vec::as_slice);
    let mut active = ActiveInsert::default();
    // Adres ostatnio wykonanego rozkazu (wiersz błędu zmiennoprzecinkowego, wektory 4/5).
    let mut last_pc = 0;
    // Adres ostatniego rozkazu spoza obszaru wektorów i usług (wiersz błędu po skoku w niego).
    let mut last_code_pc = 0;
    loop {
        if cfg.step_reset.as_ref().is_some_and(|f| f.replace(false)) {
            m.steps = 0;
        }
        m.steps += 1;
        let pc = m.cpu.lr & 0x7FFF;
        if m.steps > cfg.max_steps {
            return Err(RunError {
                kind: ErrorKind::StepLimit,
                code: None,
                translator_code: None,
                cause: None,
                line: img.line_at(host.chapter, pc),
                message: format!("przekroczono limit {} kroków", cfg.max_steps),
            });
        }
        if m.steps & ABORT_CHECK_MASK == 0 {
            if let Some(message) = abort_message(cfg) {
                return Err(RunError {
                    kind: ErrorKind::StepLimit,
                    code: None,
                    translator_code: None,
                    cause: None,
                    line: img.line_at(host.chapter, pc),
                    message,
                });
            }
        }
        let field = tab.get(pc as usize).copied().unwrap_or(0);
        if field != active.id {
            active.transition(img, m, host.chapter, field, pc)?;
        }
        if pc < RT_END {
            // Wektory 4 i 5: błąd zmiennoprzecinkowy / dzielenie przez zero ułamkowe. Kod błędu
            // jak w interpreterze (`ZN`, `ZP`, `ZZ`, przyczyna 77) [ROZK §5.2, G 390].
            if pc == 4 || pc == 5 {
                let e = m.cpu.flt_error.take().unwrap_or(if pc == 5 {
                    FltError::DivideByZero
                } else {
                    FltError::Underflow
                });
                return Err(flt_error(e, img.line_at(host.chapter, last_pc)));
            }
            if let Some(svc) = Service::from_trap(pc) {
                // ULR zapisane przez SSL: bity 9–23 = adres rozkazu SSL.
                let ssl = m.mem[svc.entry() as usize] & 0x7FFF;
                let first = ssl + 1;
                let at_line = img.line_at(host.chapter, ssl);
                let n = match svc.params() {
                    Some(n) => n as u32,
                    None => {
                        // Usługi o zmiennej liczbie parametrów: liczba wynika ze słowa opisu.
                        let h = imm(m, first).map_err(|s| stop_error(s, at_line))?;
                        match svc {
                            Service::Std | Service::CzytajBlok => 2 + ((h >> 8) & 0xFF),
                            Service::Beben | Service::Tasma | Service::Dbl => {
                                1 + ((h >> 16) & 0xFF)
                            }
                            Service::Struktura => {
                                2 + (h & 0xFF) + ((h >> 8) & 0xFF) + ((h >> 16) & 1)
                            }
                            Service::BebenK => {
                                let mut k = 0;
                                loop {
                                    let w =
                                        imm(m, first + k).map_err(|s| stop_error(s, at_line))?;
                                    k += 1;
                                    if w & DRUM_TAG_LAST != 0 || k >= 256 {
                                        break k;
                                    }
                                }
                            }
                            _ => unreachable!("usługa o stałej liczbie parametrów"),
                        }
                    }
                };
                match service(img, m, host, svc, first, input, out, at_line)? {
                    Next::End(t) => return Ok(t),
                    Next::Resume(skip) => m.cpu.lr = first + n + skip,
                    Next::Goto(a) => m.cpu.lr = a,
                }
                // Wejście do rozdziału zmienia tabelę pól wstawek.
                tab = maps.get(host.chapter).map_or(&[], Vec::as_slice);
                active = ActiveInsert::default();
                continue;
            }
        }
        last_pc = pc;
        if pc >= RT_END {
            last_code_pc = pc;
        }
        match m.cpu.step(&mut m.mem) {
            Ok(()) => {}
            Err(Stop::Sto(x)) if x <= 399 => return Ok(Termination::Sto(x)),
            // Znacznik makrorozkazu wstawki SAS wykonuje gospodarza [13 §2.10, §4].
            Err(Stop::Illegal { addr, word })
                if img
                    .chapters
                    .get(host.chapter)
                    .and_then(|c| c.macros.get(&addr))
                    .is_some_and(|mac| mac.marker() == word) =>
            {
                let mac = img.chapters[host.chapter].macros[&addr];
                exec_macro(img, m, mac, addr, img.line_at(host.chapter, addr))?;
            }
            Err(st) => {
                // Skok wstawki SAS poza kod rozdziału (np. `SKO 6`): adres nie ma wiersza,
                // błąd dostaje wiersz ostatniego wykonanego rozkazu, jak w interpreterze.
                let line = match img.line_at(host.chapter, pc) {
                    0 => img.line_at(host.chapter, last_code_pc),
                    n => n,
                };
                return Err(stop_error(st, line));
            }
        }
    }
}

/// Tablice „adres → wstawka” rozdziałów (numer pola + 1, 0 = brak); pusta dla rozdziału bez wstawek.
fn insert_maps(img: &Image) -> Vec<Vec<u16>> {
    img.chapters
        .iter()
        .map(|c| {
            if c.inserts.is_empty() {
                return Vec::new();
            }
            let mut t = vec![0u16; img.mem.len()];
            for (i, f) in c.inserts.iter().enumerate() {
                let end = (f.end as usize).min(t.len());
                if (f.start as usize) < end {
                    t[f.start as usize..end].fill(i as u16 + 1);
                }
            }
            t
        })
        .collect()
}

/// Wstawka SAS, której kod się wykonuje: numer pola (0 = żadna) i adres powrotu z `F'` w chwili
/// wejścia (tylko wstawka w podprogramie). Sterowanie może opuścić pole tylko na jego koniec
/// albo pod adres powrotu; inny cel poza polem to błąd klasyfikowany jak w interpreterze
/// (`interp/sas.rs`, `sas_loop`). Słowa wektorów (4–11, 16–31) działają jak w interpreterze.
#[derive(Default)]
struct ActiveInsert {
    id: u16,
    ret: Option<u32>,
}

impl ActiveInsert {
    /// Wywoływana, gdy pole adresu `pc` (`field`) różni się od pola bieżącej wstawki.
    fn transition(
        &mut self,
        img: &Image,
        m: &Machine,
        chapter: usize,
        field: u16,
        pc: u32,
    ) -> Result<(), RunError> {
        let ch = &img.chapters[chapter];
        if self.id != 0 {
            let cur = ch.inserts[self.id as usize - 1];
            if pc == cur.end || Some(pc) == self.ret {
                self.id = 0;
            } else if matches!(pc, 4..=11 | 16..=31) {
                return Ok(());
            } else {
                let line = img.line_at(chapter, cur.start);
                let at = |what: String| RunError {
                    kind: ErrorKind::Unsupported,
                    ..run_error(line, what)
                };
                return Err(match pc {
                    0..=3 | 12..=15 | 32..=855 => {
                        at(format!("wejście do systemu operacyjnego (adres {pc})"))
                    }
                    _ if ch.surrogates.binary_search(&pc).is_ok() => {
                        at("wywołanie funkcji SAKO z wstawki nieobsługiwane".into())
                    }
                    _ => run_error(line, format!("skok poza wstawkę SAS (adres {pc})")),
                });
            }
        }
        if field != 0 {
            // `WRO F'` prowadzi pod adres ULR + 1 [G 354–356].
            self.id = field;
            self.ret = ch.inserts[field as usize - 1]
                .frame
                .and_then(|a| m.mem.get(a as usize))
                .map(|w| (w & 0x7FFF) + 1);
        }
        Ok(())
    }
}

/// Makro elementarne wstawki: wynik do `WYNIK` i LR := `addr + 1 + n`; przy błędzie dziedziny
/// z parametrem `Q` LR := `Q` [wniosek, PO 10.9]. Te same funkcje `num::elem` co w interpreterze
/// (`interp/sas_macros.rs`).
fn exec_macro(
    img: &Image,
    m: &mut Machine,
    mac: crate::sas::Macro,
    addr: u32,
    line: u32,
) -> Result<(), RunError> {
    use crate::num::elem::{self, ElemError};
    use crate::sas::Macro;
    let st = |s: Stop| stop_error(s, line);
    let p = |m: &Machine, i: u32| param_addr(m, addr + 1 + i).map_err(st);
    let (arg, res, q, k) = match mac {
        Macro::Sct | Macro::Exp => (p(m, 0)?, p(m, 1)?, None, Some(p(m, 2)?)),
        Macro::Ars => (p(m, 0)?, p(m, 1)?, Some(p(m, 2)?), None),
        Macro::Art => (p(m, 0)?, p(m, 1)?, None, None),
        Macro::Lnx => (p(m, 0)?, p(m, 2)?, Some(p(m, 1)?), None),
        Macro::Pks => (p(m, 0)?, p(m, 1)?, Some(p(m, 2)?), Some(p(m, 3)?)),
        Macro::Pwn => (p(m, 0)?, p(m, 1)?, Some(p(m, 3)?), Some(p(m, 2)?)),
    };
    let rd = |m: &Machine, a: u32| imm(m, a).map_err(st);
    let x = Flt48::from_words(rd(m, arg)?, rd(m, arg + 1)?);
    let k = match k {
        Some(a) => Some(Int24::from_word(rd(m, a)?).to_i32()),
        None => None,
    };
    let bad_k = |what: &str, k: i32| {
        run_error(
            line,
            format!("makrorozkaz {}: nieznana wartość {what} = {k}", mac.name()),
        )
    };
    let r = match (mac, k) {
        (Macro::Sct, Some(0)) => elem::sin(x),
        (Macro::Sct, Some(4)) => elem::cos(x),
        (Macro::Sct, Some(10)) => elem::tg(x),
        (Macro::Sct, Some(16)) => elem::ctg(x),
        (Macro::Exp, Some(0)) => elem::exp(x),
        (Macro::Exp, Some(4)) => elem::exp2(x),
        (Macro::Pks, Some(0)) => elem::root(x, 2),
        (Macro::Pks, Some(4)) => elem::root(x, 3),
        (Macro::Pwn, Some(n)) if n >= 1 => elem::root(x, n as u32),
        (Macro::Pwn, Some(n)) => return Err(bad_k("N (stopień pierwiastka ≥ 1)", n)),
        (Macro::Sct | Macro::Exp | Macro::Pks, Some(k)) => return Err(bad_k("K", k)),
        (Macro::Ars, _) => elem::asn(x),
        (Macro::Art, _) => elem::atg(x),
        (Macro::Lnx, _) => elem::ln(x),
        (_, None) => unreachable!("makro z K ma parametr K"),
    };
    if let (Err(e), Some(qa)) = (&r, q) {
        if e.value().is_some() && !matches!(e, ElemError::Ex { .. }) {
            if qa >= 1 << 15 {
                return Err(run_error(
                    line,
                    format!("makrorozkaz: adres błędu Q poza zakresem ({qa})"),
                ));
            }
            m.cpu.lr = qa;
            return Ok(());
        }
    }
    let mut ovf = OverflowFlag::new();
    let mut env = Env {
        mode: img.mode,
        overflow: &mut ovf,
        soft: &mut m.soft,
    };
    let Value::Flt(v) = crate::interp::arith_elem_result(&mut env, r, line)? else {
        unreachable!("funkcje elementarne dają liczbę ułamkową")
    };
    let (w1, w2) = v.to_words();
    put(m, res, w1).map_err(st)?;
    put(m, res + 1, w2).map_err(st)?;
    m.cpu.lr = addr + 1 + mac.arity() as u32;
    Ok(())
}

/// Parametr natychmiastowy (słowo bez zmian).
fn imm(m: &Machine, at: u32) -> Result<u32, Stop> {
    m.mem
        .get(at as usize)
        .copied()
        .ok_or(Stop::Memory { addr: at })
}

/// Adres wartości z parametru adresowego.
fn param_addr(m: &Machine, at: u32) -> Result<u32, Stop> {
    let w = imm(m, at)?;
    m.cpu.effective_address(&m.mem, w)
}

/// Wartość całkowita spod adresu z parametru adresowego.
fn addr_value(m: &Machine, at: u32) -> Result<Int24, Stop> {
    let a = param_addr(m, at)?;
    Ok(Int24::from_word(imm(m, a)?))
}

/// Liczba ułamkowa (dwa słowa) spod adresu z parametru adresowego.
fn addr_flt(m: &Machine, at: u32) -> Result<Flt48, Stop> {
    let a = param_addr(m, at)?;
    Ok(Flt48::from_words(imm(m, a)?, imm(m, a + 1)?))
}

fn put(m: &mut Machine, a: u32, w: u32) -> Result<(), Stop> {
    match m.mem.get_mut(a as usize) {
        Some(s) => {
            *s = w & 0xFF_FFFF;
            Ok(())
        }
        None => Err(Stop::Memory { addr: a }),
    }
}

/// Zapis wartości pod adres z parametru adresowego: całkowita 1 słowo, ułamkowa 2 słowa.
fn store_value(m: &mut Machine, at: u32, v: Value) -> Result<(), Stop> {
    let a = param_addr(m, at)?;
    match v {
        Value::Int(i) => put(m, a, i.to_word()),
        Value::Flt(f) => {
            let (w1, w2) = f.to_words();
            put(m, a, w1)?;
            put(m, a + 1, w2)
        }
    }
}

/// Wykonuje usługę.
#[allow(clippy::too_many_arguments)]
fn service(
    img: &Image,
    m: &mut Machine,
    host: &mut Host,
    svc: Service,
    first: u32,
    input: &mut dyn Input,
    out: &mut dyn Output,
    line: u32,
) -> Result<Next, RunError> {
    let st = |s: Stop| stop_error(s, line);
    match svc {
        Service::DrukujInt => {
            let width = addr_value(m, first).map_err(st)?;
            let x = addr_value(m, first + 1).map_err(st)?;
            out.put_str(&fmt_int(x, width));
        }
        Service::Tekst => {
            let i = imm(m, first).map_err(st)? as usize;
            let t = img
                .texts
                .get(i)
                .ok_or_else(|| run_error(line, format!("TEKST: brak tekstu {i}")))?;
            out.put_str(t);
        }
        // `LINIA 0` to CR bez NL [G 120]; liczba powtórzeń to wartość bezwzględna [G 118].
        Service::Linia | Service::Spacja => {
            let n = addr_value(m, first).map_err(st)?.to_i32().unsigned_abs() as usize;
            if svc == Service::Spacja {
                out.put_str(&" ".repeat(n));
            } else if n == 0 {
                out.put_str("\r");
            } else {
                out.put_str(&"\n".repeat(n));
            }
        }
        Service::Stop => {
            let i = imm(m, first).map_err(st)? as usize;
            let label = if i == 0 {
                None
            } else {
                Some(
                    img.stop_labels
                        .get(i - 1)
                        .ok_or_else(|| run_error(line, format!("STOP: brak etykiety {i}")))?
                        .clone(),
                )
            };
            return Ok(Next::End(Termination::Stop(label)));
        }
        Service::Koniec => return Ok(Next::End(Termination::Koniec)),
        Service::KoniecTekstu => return Ok(Next::End(Termination::EndOfText)),
        Service::Blad | Service::BladSlad => {
            let i = imm(m, first).map_err(st)? as usize;
            let e = img
                .errors
                .get(i)
                .ok_or_else(|| run_error(line, format!("błąd wykonania {i}")))?;
            // Zaczep: wiersz miejsca, z którego `SSL` weszło do zaczepu (ULR w słowie śladu).
            let line = if svc == Service::BladSlad {
                let trace = param_addr(m, first + 1).map_err(st)?;
                let caller = imm(m, trace).map_err(st)? & 0x7FFF;
                img.line_at(host.chapter, caller)
            } else {
                line
            };
            let mut err = run_error(if e.line != 0 { e.line } else { line }, e.message.clone());
            err.code = e.code;
            err.translator_code = e.translator;
            // Stały indeks poza polem bloków: ta sama przyczyna 511 co przy `Stop::Memory` (06 §10.2).
            if e.message == OUT_OF_POOL {
                err.cause = Some(crate::interp::DEFAULT_ERROR_CAUSE);
            }
            return Err(err);
        }
        Service::Itof => {
            let x = addr_value(m, first).map_err(st)?;
            store_value(m, first + 1, Value::Flt(Flt48::from_int24(x))).map_err(st)?;
        }
        Service::Ftoi => {
            let x = addr_flt(m, first).map_err(st)?;
            let mut ovf = OverflowFlag::new();
            let mut soft = Vec::new();
            let mut env = Env {
                mode: img.mode,
                overflow: &mut ovf,
                soft: &mut soft,
            };
            let Value::Int(i) = arith_convert(&mut env, true, Value::Flt(x)) else {
                unreachable!("konwersja do całkowitej")
            };
            m.cpu.a = i.to_word();
            m.cpu.n |= ovf.is_set();
        }
        Service::Fcmp => {
            let a = addr_flt(m, first).map_err(st)?;
            let b = addr_flt(m, first + 1).map_err(st)?;
            return Ok(Next::Resume(match a.compare(b) {
                Ordering::Less => 0,
                Ordering::Greater => 1,
                Ordering::Equal => 2,
            }));
        }
        Service::DrukujFlt => {
            let h = imm(m, first).map_err(st)?;
            let n = (h & 0xFF) as usize;
            let mut a = [0i32; 3];
            for (k, slot) in a.iter_mut().enumerate().take(n) {
                *slot = addr_value(m, first + 1 + k as u32).map_err(st)?.to_i32();
            }
            let x = if h & 0x100 != 0 {
                Value::Int(addr_value(m, first + 4).map_err(st)?)
            } else {
                Value::Flt(addr_flt(m, first + 4).map_err(st)?)
            };
            out.put_str(&print_value_fn(x, &a[..n], line)?);
        }
        Service::Czytaj => {
            let h = imm(m, first).map_err(st)?;
            let (v, soft) = read_number_value(input, line, h & 1 != 0, h & 2 != 0)?;
            if let Some(code) = soft {
                m.soft.push(SoftError { code, line });
            }
            store_value(m, first + 1, v).map_err(st)?;
        }
        Service::Std => {
            let h = imm(m, first).map_err(st)?;
            let (code, argc, mask) = (h & 0xFF, (h >> 8) & 0xFF, h >> 16);
            let mut args: Vec<Value> = Vec::with_capacity(argc as usize);
            for k in 0..argc {
                let at = first + 2 + k;
                args.push(if mask & (1 << k) != 0 {
                    Value::Int(addr_value(m, at).map_err(st)?)
                } else {
                    Value::Flt(addr_flt(m, at).map_err(st)?)
                });
            }
            let mut ovf = OverflowFlag::new();
            let mut env = Env {
                mode: img.mode,
                overflow: &mut ovf,
                soft: &mut m.soft,
            };
            let v = if code == STD_POW {
                arith_binary(&mut env, BinOp::Pow, args[0], args[1], line)?
            } else {
                let name = STD_FUNCS
                    .get(code as usize)
                    .ok_or_else(|| run_error(line, format!("funkcja standardowa {code}")))?;
                std_eval(&mut env, StdFnId::from_key(name), &args, line)?
            };
            m.cpu.n |= ovf.is_set();
            store_value(m, first + 1, v).map_err(st)?;
        }
        Service::CzytajBlok => {
            let h = imm(m, first).map_err(st)?;
            let (int, octal, n) = (h & 1 != 0, h & 2 != 0, (h >> 8) & 0xFF);
            let base = param_addr(m, first + 1).map_err(st)?;
            let mut size = 1usize;
            for k in 0..n {
                let d = addr_value(m, first + 2 + k).map_err(st)?.to_i32();
                size = size.saturating_mul(d.max(0) as usize);
            }
            let data = read_block_values(input, "bloku", int, size, line, octal)?;
            for code in data.soft {
                m.soft.push(SoftError { code, line });
            }
            for (k, v) in data.values.unwrap_or_default().into_iter().enumerate() {
                let at = base + (k as u32) * if int { 1 } else { 2 };
                match v {
                    Value::Int(i) => put(m, at, i.to_word()).map_err(st)?,
                    Value::Flt(f) => {
                        let (a, b) = f.to_words();
                        put(m, at, a).map_err(st)?;
                        put(m, at + 1, b).map_err(st)?;
                    }
                }
            }
        }
        Service::Struktura => {
            let h = imm(m, first).map_err(st)?;
            let (n, mw) = (h & 0xFF, (h >> 8) & 0xFF);
            let formal = (h >> 16) & 1 != 0;
            let idx = imm(m, first + 1).map_err(st)? as usize;
            let desc = img
                .structs
                .get(idx)
                .ok_or_else(|| run_error(line, format!("STRUKTURA {idx}")))?;
            let mut dims = Vec::with_capacity(n as usize);
            for k in 0..n {
                let v = addr_value(m, first + 2 + k).map_err(st)?.to_i32();
                if v < 0 {
                    return Err(run_error(line, format!("STRUKTURA: ujemny zakres {v}")));
                }
                dims.push(v as usize + 1);
            }
            // Nowy rozmiar nie może wyjść poza pole [G 82, 06 §5.5].
            let elems = dims.iter().try_fold(1usize, |a, &x| a.checked_mul(x));
            let words = elems.and_then(|e| e.checked_mul(if desc.int { 1 } else { 2 }));
            let (base, limit) = if formal {
                let b = param_addr(m, first + 2 + n + mw).map_err(st)?;
                (
                    b,
                    if b < desc.limit {
                        desc.limit
                    } else {
                        img.layout.end
                    },
                )
            } else {
                (desc.base, desc.limit)
            };
            if words.is_none_or(|w| base as usize + w > limit as usize) {
                return Err(run_error(
                    line,
                    format!(
                        "STRUKTURA {}: obszar przekracza pole bloków (G 82)",
                        desc.name
                    ),
                ));
            }
            for k in 0..mw {
                let a = param_addr(m, first + 2 + n + k).map_err(st)?;
                let d = dims.get(k as usize).copied().unwrap_or(1);
                put(m, a, Int24::from_i64(d as i64).0.to_word()).map_err(st)?;
            }
        }
        Service::CzytajWiersz => {
            let base = param_addr(m, first).map_err(st)?;
            let Some(text) = input.next_line() else {
                let mut e = run_error(line, "koniec danych w CZYTAJ WIERSZ (przyczyna 62)");
                e.code = Some(HCode::Nu);
                return Err(e);
            };
            let codes = text
                .chars()
                .map(|c| u32::from(kw6::from_char(c).unwrap_or(kw6::SP)))
                .chain([u32::from(kw6::NL)]);
            for (k, code) in codes.enumerate() {
                put(m, base + k as u32, Int24::from_i32(code as i32).0.to_word()).map_err(st)?;
            }
        }
        Service::DrukujWiersz => {
            let base = param_addr(m, first).map_err(st)? as usize;
            let mut s = String::new();
            let mut closed = false;
            for &w in &m.mem[base.min(m.mem.len())..] {
                if w == u32::from(kw6::NL) {
                    s.push('\n');
                    closed = true;
                    break;
                }
                if let Some(c) = kw6::to_char((w & 0o77) as u8) {
                    s.push(c);
                }
            }
            if !closed {
                let mut e = run_error(
                    line,
                    "DRUKUJ WIERSZ: brak NL w bloku (przyczyna 511, G 127–128)",
                );
                e.cause = Some(crate::interp::DEFAULT_ERROR_CAUSE);
                return Err(e);
            }
            out.put_str(&s);
        }
        Service::DrukujOkt => {
            let int = imm(m, first).map_err(st)? != 0;
            let text = if int {
                fmt_octal_short(int_word(addr_value(m, first + 1).map_err(st)?.to_word()))
            } else {
                let f = addr_flt(m, first + 1).map_err(st)?;
                let (a, b) = f.to_words();
                fmt_octal_long(a, b)
            };
            out.put_str(&text);
        }
        Service::Obrot => {
            let h = imm(m, first).map_err(st)?;
            let n = i64::from(addr_value(m, first + 1).map_err(st)?.to_i32());
            let n = if h & 2 != 0 { -n } else { n };
            if h & 1 != 0 {
                let v = (u64::from(m.cpu.a) << 24) | u64::from(m.cpu.m);
                let r = crate::num::octal::rotate(v, n, 48);
                m.cpu.a = (r >> 24) as u32 & 0xFF_FFFF;
                m.cpu.m = r as u32 & 0xFF_FFFF;
            } else {
                m.cpu.a = crate::num::octal::rotate(u64::from(m.cpu.a), n, 24) as u32;
            }
        }
        Service::Beben => drum_service(m, host, first, line)?,
        Service::BebenK => {
            let mut at = first;
            loop {
                let w = imm(m, at).map_err(st)?;
                let op = (w >> DRUM_TAG_SHIFT) & 3;
                let int = w & DRUM_TAG_INT != 0;
                let base = m
                    .cpu
                    .effective_address(&m.mem, w & !DRUM_TAG_MASK)
                    .map_err(st)?;
                drum_op(m, host, op, int, base, 1 + u32::from(!int), line)?;
                if w & DRUM_TAG_LAST != 0 {
                    break;
                }
                at += 1;
            }
        }
        Service::Tasma => return tape_service(img, m, host, first, out, line),
        Service::Dbl => dbl::dbl_service(img, m, host, first, input, out, line)?,
        Service::Rozdzial => {
            let n = addr_value(m, first).map_err(st)?.to_i32();
            // Błąd RN: nie istnieje rozdział o tym numerze; stop, przyczyna 2 [G 389, 10 §3.2].
            let ci = u32::try_from(n)
                .ok()
                .and_then(|n| img.chapters.iter().position(|c| c.number == n))
                .ok_or_else(|| {
                    program_error(
                        line,
                        Some(HCode::Rn),
                        format!("nie istnieje rozdział o numerze {n} (przyczyna 2)"),
                    )
                })?;
            enter_chapter(img, m, host, ci);
            return Ok(Next::Goto(img.chapters[ci].entry));
        }
    }
    Ok(Next::Resume(0))
}

/// Liczba słów bloku z parametrów: `k` adresów wymiarów od `at`, razy 1 albo 2.
fn block_size(m: &Machine, at: u32, k: u32, int: bool) -> Result<usize, Stop> {
    let mut size = 1usize;
    for j in 0..k {
        let d = addr_value(m, at + j)?.to_i32();
        size = size.saturating_mul(d.max(0) as usize);
    }
    Ok(size.saturating_mul(if int { 1 } else { 2 }))
}

/// Zakres `a .. a+n` bębna jako indeks początku albo `None` przy polityce ignorowania
/// [`DRUM_OUT_OF_RANGE_IS_ERROR`] (jak `Interp::drum_span`).
fn drum_span(
    host: &Host,
    a: i64,
    n: usize,
    line: u32,
    op: &str,
) -> Result<Option<usize>, RunError> {
    if a >= 0 && (a as u64) + n as u64 <= host.drum.len() as u64 {
        return Ok(Some(a as usize));
    }
    if DRUM_OUT_OF_RANGE_IS_ERROR {
        Err(program_error(
            line,
            None,
            format!(
                "{op}: adres bębnowy {a}..{} poza pojemnością 0..{} (oryginał nie sygnalizował; PO 7.4, 09 §1.5)",
                a + n as i64,
                host.drum.len()
            ),
        ))
    } else {
        Ok(None)
    }
}

/// `PISZ NA BEBEN` / `CZYTAJ Z BEBNA`: pozycja listy (zmienna, element, blok) na kursorze bębna.
fn drum_service(m: &mut Machine, host: &mut Host, first: u32, line: u32) -> Result<(), RunError> {
    let st = |s: Stop| stop_error(s, line);
    let h = imm(m, first).map_err(st)?;
    let (op, int, block, k) = (h & 0xFF, h & 0x100 != 0, h & 0x200 != 0, (h >> 16) & 0xFF);
    let base = param_addr(m, first + 1).map_err(st)?;
    let n = if block {
        block_size(m, first + 2, k - 1, int).map_err(st)?
    } else if int {
        1
    } else {
        2
    };
    drum_op(m, host, op, int, base, n as u32, line)
}

/// Słowo liczby całkowitej widziane na zewnątrz (wydruk ósemkowy, bęben, taśma, POST MORTEM):
/// −0 jako +0. Maszyna daje −0 (np. `a − a` przez `ODA` [ROZK §1.3]), a interpreter trzyma
/// wyniki jako +0 (docs/kompilator.md §6 pkt 2); bez tego bity różniłyby się od interpretera.
fn int_word(w: u32) -> u32 {
    if w & 0xFF_FFFF == 0x80_0000 {
        0
    } else {
        w
    }
}

/// Jedna operacja bębna: ustawienie adresu bębnowego (wartość całkowita spod `base`) albo zapis
/// lub odczyt `n` słów od `base` od kursora (zapis słów całkowitych bez −0, [`int_word`]).
fn drum_op(
    m: &mut Machine,
    host: &mut Host,
    op: u32,
    int: bool,
    base: u32,
    n: u32,
    line: u32,
) -> Result<(), RunError> {
    let st = |s: Stop| stop_error(s, line);
    if op == DRUM_POS {
        let v = imm(m, base).map_err(st)?;
        host.cursor = i64::from(Int24::from_word(v).to_i32());
        return Ok(());
    }
    let n = n as usize;
    let write = op == DRUM_WRITE;
    let name = if write {
        "PISZ NA BEBEN"
    } else {
        "CZYTAJ Z BEBNA"
    };
    let span = drum_span(host, host.cursor, n, line, name)?;
    if write {
        if let Some(at) = span {
            for i in 0..n {
                let w = imm(m, base + i as u32).map_err(st)? & 0xFF_FFFF;
                host.drum[at + i] = if int { int_word(w) } else { w };
            }
        }
    } else {
        for i in 0..n {
            let w = span.map_or(0, |at| host.drum[at + i]);
            put(m, base + i as u32, w).map_err(st)?;
        }
    }
    host.cursor += n as i64;
    Ok(())
}

/// Błąd miękki po zdaniu taśmowym albo błąd twardy [`TAPE_ERROR_IS_FATAL`] [G 167, 390].
fn tape_signal(
    m: &mut Machine,
    host: &Host,
    st: usize,
    code: Option<HCode>,
    line: u32,
) -> Result<(), RunError> {
    let Some(code) = code else { return Ok(()) };
    if TAPE_ERROR_IS_FATAL {
        return Err(program_error(
            line,
            Some(code),
            format!("taśma {st}: CHR = {}", host.reels.tapes[st].chr),
        ));
    }
    m.soft.push(SoftError { code, line });
    Ok(())
}

/// Bloki `ZAPISZ`/`POBIERZ`: od `at` `n` specyfikacji `[rank | int << 8, baza, wymiary…]`;
/// zwraca `(baza, liczba słów, całkowity)` każdego.
#[allow(clippy::type_complexity)]
fn tape_blocks(
    m: &Machine,
    mut at: u32,
    n: u32,
    line: u32,
) -> Result<Vec<(u32, usize, bool)>, RunError> {
    let st = |s: Stop| stop_error(s, line);
    let mut v = Vec::new();
    for _ in 0..n {
        let d = imm(m, at).map_err(st)?;
        let (rank, int) = (d & 0xFF, d & 0x100 != 0);
        let base = param_addr(m, at + 1).map_err(st)?;
        v.push((base, block_size(m, at + 2, rank, int).map_err(st)?, int));
        at += 2 + rank;
    }
    Ok(v)
}

/// Taśmy magnetyczne, `CHR` i `BTM` (jak `interp/tape.rs`).
fn tape_service(
    img: &Image,
    m: &mut Machine,
    host: &mut Host,
    first: u32,
    out: &mut dyn Output,
    line: u32,
) -> Result<Next, RunError> {
    let st = |s: Stop| stop_error(s, line);
    let h = imm(m, first).map_err(st)?;
    let (op, arg) = (h & 0xFF, (h >> 8) & 0xFF);
    let station = ReelSet::check_station(addr_value(m, first + 1).map_err(st)?.to_i32(), line)?;
    let text = |m: &Machine, at: u32| -> Result<String, RunError> {
        let i = imm(m, at).map_err(st)? as usize;
        img.texts
            .get(i)
            .cloned()
            .ok_or_else(|| run_error(line, format!("taśma: brak tekstu {i}")))
    };
    match op {
        TAPE_CHR | TAPE_BTM => {
            let t = &host.reels.tapes[station];
            let v = if op == TAPE_CHR { t.chr } else { t.head as i32 };
            m.cpu.a = Int24::try_from_i32(v).unwrap_or(Int24::ZERO).to_word();
        }
        TAPE_OPEN => {
            let s = addr_value(m, first + 2).map_err(st)?.to_i32().max(0) as u32;
            let w = addr_value(m, first + 3).map_err(st)?.to_i32().max(0) as u32;
            let y = text(m, first + 4)?;
            let t = &mut host.reels.tapes[station];
            match arg {
                0 => t.open_start(&y, s, w),
                1 => t.open_after_last(&y, s, w),
                _ => t.open_replace(&text(m, first + 5)?, &y, s, w),
            }
            let code = open_signal(host.reels.tapes[station].chr);
            tape_signal(m, host, station, code, line)?;
        }
        TAPE_WRITE => {
            let blocks = tape_blocks(m, first + 2, arg, line)?;
            let mut data = Vec::new();
            for (base, n, int) in blocks {
                let mut w = Vec::with_capacity(n);
                for i in 0..n {
                    let x = imm(m, base + i as u32).map_err(st)?;
                    w.push(if int { int_word(x) } else { x });
                }
                data.push(w);
            }
            let first_block = host.reels.tapes[station].write_data(&data);
            m.cpu.a = first_block.map_or(0, |n| n as u32);
        }
        TAPE_CLOSE => {
            host.reels.tapes[station].close(arg & 1 != 0);
            let code = (host.reels.tapes[station].chr == 1).then_some(HCode::Xp);
            tape_signal(m, host, station, code, line)?;
        }
        TAPE_FIND => {
            let name = text(m, first + 2)?;
            let s = addr_value(m, first + 3).map_err(st)?.to_i32().max(0) as u32;
            let r = host.reels.tapes[station].find(&name, s);
            let code = match r {
                1 => Some(HCode::Xz),
                3 => Some(HCode::Xc),
                _ => None,
            };
            tape_signal(m, host, station, code, line)?;
        }
        TAPE_SEEK => {
            let n = addr_value(m, first + 2).map_err(st)?.to_i32();
            host.reels.seek(station, n, line, "POSUN")?;
        }
        TAPE_FETCH => {
            let has_from = arg & 0x80 != 0;
            let mut at = first + 2;
            if has_from {
                let n = addr_value(m, at).map_err(st)?.to_i32();
                host.reels.seek(station, n, line, "POBIERZ")?;
                at += 1;
            }
            let blocks = tape_blocks(m, at, arg & 0x7F, line)?;
            let wants: Vec<usize> = blocks.iter().map(|b| b.1).collect();
            let head = host.reels.tapes[station].head;
            let g = host.reels.tapes[station]
                .gather(head, &wants)
                .map_err(|(k, got)| {
                    program_error(
                        line,
                        None,
                        format!(
                            "POBIERZ: blok {} słów, a bloki TM dały {got} (G 171; PO 7.7)",
                            wants[k]
                        ),
                    )
                })?;
            for (&(base, _, _), w) in blocks.iter().zip(&g.blocks) {
                for (i, &x) in w.iter().enumerate() {
                    put(m, base + i as u32, x).map_err(st)?;
                }
            }
            let t = &mut host.reels.tapes[station];
            t.head = g.head;
            t.chr = g.chr;
            let code = (g.chr == 4).then_some(HCode::Xc);
            tape_signal(m, host, station, code, line)?;
        }
        TAPE_CHANGE => {
            // Komunikat dla konsoli operatora, nie dla wydruku programu [09 §2.5, G 172–173].
            let msg = host.reels.change_reel(station, line)?;
            out.console(&msg);
            host.console.push_str(&msg);
        }
        _ => return Err(run_error(line, format!("taśma: operacja {op}"))),
    }
    Ok(Next::Resume(0))
}

/// Kod funkcji standardowej w usłudze [`Service::Std`].
pub fn std_code(key: &str) -> Option<u32> {
    STD_FUNCS.iter().position(|&k| k == key).map(|i| i as u32)
}
