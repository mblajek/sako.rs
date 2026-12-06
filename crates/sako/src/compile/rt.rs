//! Usługi gospodarza (`RT_n`) i pętla uruchomienia skompilowanego programu: emulator ZAM-41
//! plus dyspozytor usług (docs/kompilator.md §2, §3).
//!
//! Wywołanie usługi to `SSL RT_n` i słowa parametrów; `SSL` zapisuje ULR (adres rozkazu `SSL`)
//! w słowie `RT_n` i skacze na `RT_n + 1`, gdzie czeka pułapka gospodarza. Gospodarz czyta
//! parametry spod adresu `SSL + 1`, wykonuje usługę i wraca na pierwsze słowo za parametrami
//! (to samo robi `WRO RT_n` w podprogramie bibliotecznym, więc usługę można zastąpić kodem SAS
//! bez zmiany kodu wywołującego). Parametr adresowy to słowo z adresem i bitami B/P jak w rozkazie
//! (czytane przez [`Cpu::effective_address`]), parametr natychmiastowy to liczba.

use super::asm::Image;
use crate::ast::BinOp;
use crate::interp::{
    arith_binary, arith_convert, flt_error, fmt_int, print_value_fn, read_number_value, std_eval,
    AbortCheck, Env, ErrorKind, Input, Output, RunError, SoftError, StdFnId, Termination, Value,
};
use crate::num::flt48::{Flt48, FltError};
use crate::num::int24::{Int24, OverflowFlag};
use crate::zam41::cpu::{Cpu, Stop};
use std::cmp::Ordering;

/// Adres wejścia pierwszej usługi w obszarze SO. Słowa 96–111 leżą w SO między wejściami
/// P_kl (≤ 31), słowami 35 (pułapka `WRO` interpretera) i 38/57 (SWW) a polem rozdzielacza
/// symbolicznych we/wy (128–855) [rozkazy §7.1].
pub const RT_BASE: u32 = 96;
/// Odstęp wejść: słowo `RT_n` (ULR) i słowo pułapki `RT_n + 1`.
pub const RT_STRIDE: u32 = 2;
/// Liczba usług (słowa 96–123; 124–127 wolne, od 128 pole rozdzielacza we/wy).
pub const RT_COUNT: usize = 14;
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
}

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
            Service::DrukujInt | Service::Itof | Service::Fcmp | Service::Czytaj => Some(2),
            Service::Koniec | Service::KoniecTekstu => Some(0),
            Service::DrukujFlt => Some(5),
            Service::Std => None,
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
    /// Domyślny rejestr kluczy (bit `n` = klucz `n`); czołówka `KLUCZE` ([`Image::header_keys`])
    /// ma pierwszeństwo [10 §2.4].
    pub keys: u32,
}

impl Default for RunConfig {
    fn default() -> Self {
        RunConfig {
            max_steps: DEFAULT_MAX_STEPS,
            abort: None,
            keys: 0,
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
    let keys = img.header_keys.unwrap_or(cfg.keys);
    let mut m = Machine {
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
    };
    let r = exec(img, &mut m, input, out, cfg);
    (r, m)
}

/// Co zrobić po usłudze.
enum Next {
    /// Wróć na pierwsze słowo za parametrami (plus `skip` słów: wybór gałęzi przez `Fcmp`).
    Resume(u32),
    /// Koniec programu.
    End(Termination),
}

fn exec(
    img: &Image,
    m: &mut Machine,
    input: &mut dyn Input,
    out: &mut dyn Output,
    cfg: &RunConfig,
) -> Result<Termination, RunError> {
    // Adres ostatnio wykonanego rozkazu (wiersz błędu zmiennoprzecinkowego, wektory 4/5).
    let mut last_pc = 0;
    loop {
        m.steps += 1;
        let pc = m.cpu.lr & 0x7FFF;
        if m.steps > cfg.max_steps {
            return Err(RunError {
                kind: ErrorKind::StepLimit,
                code: None,
                translator_code: None,
                cause: None,
                line: img.line_at(pc),
                message: format!("przekroczono limit {} kroków", cfg.max_steps),
            });
        }
        if m.steps & ABORT_CHECK_MASK == 0 {
            if let Some(check) = &cfg.abort {
                if let Some(message) = (check.0)() {
                    return Err(RunError {
                        kind: ErrorKind::StepLimit,
                        code: None,
                        translator_code: None,
                        cause: None,
                        line: img.line_at(pc),
                        message,
                    });
                }
            }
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
                return Err(flt_error(e, img.line_at(last_pc)));
            }
            if let Some(svc) = Service::from_trap(pc) {
                // ULR zapisane przez SSL: bity 9–23 = adres rozkazu SSL.
                let ssl = m.mem[svc.entry() as usize] & 0x7FFF;
                let first = ssl + 1;
                let at_line = img.line_at(ssl);
                let n = match svc.params() {
                    Some(n) => n as u32,
                    None => {
                        // `Std`: 2 + liczba argumentów z opisu.
                        let h = imm(m, first).map_err(|s| stop_error(s, at_line))?;
                        2 + ((h >> 8) & 0xFF)
                    }
                };
                match service(img, m, svc, first, input, out, at_line)? {
                    Next::End(t) => return Ok(t),
                    Next::Resume(skip) => m.cpu.lr = first + n + skip,
                }
                continue;
            }
        }
        last_pc = pc;
        match m.cpu.step(&mut m.mem) {
            Ok(()) => {}
            Err(Stop::Sto(x)) if x <= 399 => return Ok(Termination::Sto(x)),
            Err(st) => return Err(stop_error(st, img.line_at(pc))),
        }
    }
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
fn service(
    img: &Image,
    m: &mut Machine,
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
        Service::Blad => {
            let i = imm(m, first).map_err(st)? as usize;
            let e = img
                .errors
                .get(i)
                .ok_or_else(|| run_error(line, format!("błąd wykonania {i}")))?;
            let mut err = run_error(if e.line != 0 { e.line } else { line }, e.message.clone());
            err.code = e.code;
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
            let int = imm(m, first).map_err(st)? != 0;
            let (v, soft) = read_number_value(input, line, int, false)?;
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
    }
    Ok(Next::Resume(0))
}

/// Kod funkcji standardowej w usłudze [`Service::Std`].
pub fn std_code(key: &str) -> Option<u32> {
    STD_FUNCS.iter().position(|&k| k == key).map(|i| i as u32)
}
