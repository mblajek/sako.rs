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
use crate::interp::{fmt_int, AbortCheck, ErrorKind, Input, Output, RunError, Termination};
use crate::num::flt48::OverflowMode;
use crate::num::int24::Int24;
use crate::zam41::cpu::{Cpu, Stop};

/// Adres wejścia pierwszej usługi w obszarze SO. Słowa 96–111 leżą w SO między wejściami
/// P_kl (≤ 31), słowami 35 (pułapka `WRO` interpretera) i 38/57 (SWW) a polem rozdzielacza
/// symbolicznych we/wy (128–855) [rozkazy §7.1].
pub const RT_BASE: u32 = 96;
/// Odstęp wejść: słowo `RT_n` (ULR) i słowo pułapki `RT_n + 1`.
pub const RT_STRIDE: u32 = 2;
/// Liczba usług.
pub const RT_COUNT: usize = 8;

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

    /// Liczba słów parametrów.
    pub fn params(self) -> usize {
        match self {
            Service::DrukujInt => 2,
            Service::Koniec | Service::KoniecTekstu => 0,
            _ => 1,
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
        }
    }

    /// Usługa, której pułapka (`RT_n + 1`) leży pod adresem `lr`.
    fn from_trap(lr: u32) -> Option<Service> {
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
}

impl Default for RunConfig {
    fn default() -> Self {
        RunConfig {
            max_steps: DEFAULT_MAX_STEPS,
            abort: None,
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
}

impl Machine {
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
    let mut m = Machine {
        mem: img.mem.clone(),
        cpu: Cpu {
            lr: img.entry,
            mode: OverflowMode::Error,
            ..Cpu::default()
        },
        steps: 0,
    };
    let r = exec(img, &mut m, input, out, cfg);
    (r, m)
}

fn exec(
    img: &Image,
    m: &mut Machine,
    input: &mut dyn Input,
    out: &mut dyn Output,
    cfg: &RunConfig,
) -> Result<Termination, RunError> {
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
        if let Some(svc) = Service::from_trap(pc) {
            // ULR zapisane przez SSL: bity 9–23 = adres rozkazu SSL.
            let ssl = m.mem[svc.entry() as usize] & 0x7FFF;
            let first = ssl + 1;
            let n = svc.params() as u32;
            let at_line = img.line_at(ssl);
            if let Some(t) = service(img, m, svc, first, input, out, at_line)? {
                return Ok(t);
            }
            m.cpu.lr = first + n;
            continue;
        }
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

/// Wartość całkowita spod adresu z parametru adresowego.
fn addr_value(m: &Machine, at: u32) -> Result<Int24, Stop> {
    let w = imm(m, at)?;
    let a = m.cpu.effective_address(&m.mem, w)?;
    Ok(Int24::from_word(imm(m, a)?))
}

/// Wykonuje usługę; `Some` = program się kończy.
fn service(
    img: &Image,
    m: &mut Machine,
    svc: Service,
    first: u32,
    _input: &mut dyn Input,
    out: &mut dyn Output,
    line: u32,
) -> Result<Option<Termination>, RunError> {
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
            return Ok(Some(Termination::Stop(label)));
        }
        Service::Koniec => return Ok(Some(Termination::Koniec)),
        Service::KoniecTekstu => return Ok(Some(Termination::EndOfText)),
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
    }
    Ok(None)
}
