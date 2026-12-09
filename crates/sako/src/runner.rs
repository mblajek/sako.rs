//! Wspólny runner: ustawienie interpretera, uruchomienie i zebranie wyniku w jednym miejscu
//! (docs/interpreter.md §8.1). Używają go CLI i WASM; pliki (bęben, taśmy, blokady) zostają
//! po stronie wywołującego, który podaje dane bębna i magazyn szpul, a stan bębna dostaje z powrotem.

use crate::interp::{
    parse_key_list, AbortCheck, Input, Interp, Output, ReelStore, RunError, SoftError, StringInput,
    Termination, KEY_LIST_ERROR, MAX_DRUM_WORDS,
};
use crate::parser::parse_program;

/// Ustawienia uruchomienia (wszystko poza programem, wejściem i wyjściem).
#[derive(Clone, Debug, Default)]
pub struct RunSettings {
    /// Limit kroków; `None` = domyślny interpretera, `Some(u64::MAX)` = praktycznie bez limitu.
    pub max_steps: Option<u64>,
    /// Limit czasu: wywołanie zwrotne gospodarza (rdzeń nie mierzy czasu), patrz [`AbortCheck`].
    pub abort: Option<AbortCheck>,
    /// Znacznik zerowania licznika kroków (po odczycie ze standardowego wejścia), patrz [`crate::interp::StepReset`].
    pub step_reset: Option<crate::interp::StepReset>,
    /// Pojemność bębna w słowach; `None` = domyślna.
    pub drum_words: Option<usize>,
    /// Początkowa zawartość bębna (np. z pliku); gdy podana, wynik zwraca końcowy stan bębna.
    pub drum_contents: Option<Vec<u32>>,
    /// POST MORTEM [10 §6].
    pub postmortem: bool,
    /// Klucze (czołówka `KLUCZE` ma pierwszeństwo), tekst jak w `parse_key_list`.
    pub keys: String,
    /// Zamiast interpretera: kompilator i emulator ZAM-41 (docs/kompilator.md). Limit kroków
    /// to wtedy rozkazy emulatora.
    pub compiled: bool,
    /// Gospodarz kończy proces zaraz po przebiegu: program (AST) i interpreter nie są zwalniane
    /// (pamięć oddaje system), co oszczędza ok. 1–2 ms na dużych programach. Dla bibliotek,
    /// które uruchamiają wiele przebiegów w jednym procesie, zostaje `false` (wyciek).
    pub leak_at_exit: bool,
}

/// Faza, w której zakończył się błędem (do komunikatów i JSON-a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Zły parametr wywołania (klucze, bęben, wejście, magazyn szpul), nie program.
    Call,
    /// Błąd składni (parser).
    Syntax,
    /// Błąd analizy statycznej (`Interp::new`).
    Translation,
    /// Błąd wykonania.
    Execution,
}

impl Phase {
    /// Nazwa fazy w JSON-ie WASM: składnia i analiza to wspólnie „translacja”.
    pub fn name(self) -> &'static str {
        match self {
            Phase::Call => "wywolanie",
            Phase::Syntax | Phase::Translation => "translacja",
            Phase::Execution => "wykonanie",
        }
    }
}

/// Błąd z fazą. W fazie `Call` komunikat jest gotowy do wypisania, bez numeru wiersza.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunFailure {
    pub phase: Phase,
    pub error: RunError,
}

/// Wynik uruchomienia.
#[derive(Debug)]
pub struct RunOutcome {
    pub result: Result<Termination, RunFailure>,
    /// Błędy miękkie (program liczył dalej) [10 §3.2].
    pub soft_errors: Vec<SoftError>,
    /// Komunikaty konsoli operatora.
    pub console: String,
    /// Końcowy stan bębna, gdy podano `drum_contents`.
    pub drum: Option<Vec<u32>>,
    /// Błędy zdejmowania szpul z magazynu (zapis, zwolnienie).
    pub release_errors: Vec<String>,
}

fn call_error(message: String) -> RunFailure {
    RunFailure {
        phase: Phase::Call,
        error: RunError {
            kind: crate::interp::ErrorKind::Program,
            code: None,
            translator_code: None,
            cause: None,
            line: 0,
            message,
        },
    }
}

fn failed(f: RunFailure) -> RunOutcome {
    RunOutcome {
        result: Err(f),
        soft_errors: Vec::new(),
        console: String::new(),
        drum: None,
        release_errors: Vec::new(),
    }
}

/// Parsuje i wykonuje program. `input` jest wywoływane tylko wtedy, gdy program nie ma
/// własnych danych po `DANE` (te mają pierwszeństwo [§4.5]); jego błąd to błąd fazy `Call`.
/// `reels` to magazyn szpul (po wykonaniu szpule są zdejmowane, także po błędzie).
pub fn run_program<'a, F>(
    source: &str,
    settings: &RunSettings,
    input: F,
    out: &mut dyn Output,
    reels: Option<Box<dyn ReelStore>>,
) -> RunOutcome
where
    F: FnOnce() -> Result<Box<dyn Input + 'a>, String>,
{
    let keys = match parse_key_list(&settings.keys) {
        Ok(k) => k,
        Err(m) => {
            let mut f = call_error(format!("klucze: {m} (błąd {KEY_LIST_ERROR})"));
            f.error.translator_code = Some(KEY_LIST_ERROR);
            return failed(f);
        }
    };
    let program = match parse_program(source) {
        Ok(p) => p,
        Err(e) => {
            return failed(RunFailure {
                phase: Phase::Syntax,
                error: e.into(),
            })
        }
    };
    if settings.compiled {
        let outcome = run_compiled(&program, settings, input, out, reels);
        if settings.leak_at_exit {
            std::mem::forget(program);
        }
        return outcome;
    }
    let mut interp = match Interp::new(&program) {
        Ok(i) => i,
        Err(error) => {
            return failed(RunFailure {
                phase: Phase::Translation,
                error,
            })
        }
    };
    if let Some(n) = settings.max_steps {
        interp.set_max_steps(n);
    }
    interp.set_abort_check(settings.abort.clone());
    interp.set_step_reset(settings.step_reset.clone());
    if let Some(w) = settings.drum_words {
        if w > MAX_DRUM_WORDS {
            return failed(call_error(format!(
                "zła pojemność bębna {w} (największa: {MAX_DRUM_WORDS} słów)"
            )));
        }
        interp.set_drum_size(w);
    }
    if let Some(c) = &settings.drum_contents {
        interp.set_drum_contents(c);
    }
    if let Some(store) = reels {
        if let Err(m) = interp.set_reel_store(store) {
            return failed(call_error(m));
        }
    }
    interp.set_postmortem(settings.postmortem);
    interp.set_default_keys(&keys);
    let mut input: Box<dyn Input + 'a> = match &program.data {
        Some(d) => Box::new(StringInput::new(d)),
        None => match input() {
            Ok(i) => i,
            Err(m) => {
                let _ = interp.release_reels();
                return failed(call_error(m));
            }
        },
    };
    let res = interp.run(input.as_mut(), out);
    let release_errors = interp.release_reels().err().unwrap_or_default();
    drop(input);
    let outcome = RunOutcome {
        result: res.map_err(|error| RunFailure {
            phase: Phase::Execution,
            error,
        }),
        soft_errors: interp.soft_errors().to_vec(),
        console: interp.console_text().to_string(),
        drum: settings
            .drum_contents
            .as_ref()
            .map(|_| interp.drum().to_vec()),
        release_errors,
    };
    if settings.leak_at_exit {
        std::mem::forget(interp);
        std::mem::forget(program);
    }
    outcome
}

/// Kompiluje program na kod ZAM-41 (faza `Translation`); błąd to `Unsupported`, gdy program
/// wychodzi poza zakres kompilatora.
pub fn compile_program(program: &crate::ast::Program) -> Result<crate::compile::Image, RunFailure> {
    crate::compile::compile(program).map_err(|error| RunFailure {
        phase: Phase::Translation,
        error,
    })
}

/// Tłumaczy tekst programu na obraz (parser i kompilator).
pub fn compile_source(source: &str) -> Result<crate::compile::Image, RunFailure> {
    let program = parse_program(source).map_err(|e| RunFailure {
        phase: Phase::Syntax,
        error: e.into(),
    })?;
    compile_program(&program)
}

/// Listing SAS programu (parser i generator bez konsolidacji), do `--sas`: powstaje też wtedy,
/// gdy obraz nie mieści się w pamięci adresowalnej.
pub fn listing_source(source: &str) -> Result<String, RunFailure> {
    let program = parse_program(source).map_err(|e| RunFailure {
        phase: Phase::Syntax,
        error: e.into(),
    })?;
    crate::compile::listing(&program).map_err(|error| RunFailure {
        phase: Phase::Translation,
        error,
    })
}

/// Ścieżka `compiled`: kompilacja i wykonanie obrazu na emulatorze.
fn run_compiled<'a, F>(
    program: &crate::ast::Program,
    settings: &RunSettings,
    input: F,
    out: &mut dyn Output,
    reels: Option<Box<dyn ReelStore>>,
) -> RunOutcome
where
    F: FnOnce() -> Result<Box<dyn Input + 'a>, String>,
{
    let image = match compile_program(program) {
        Ok(i) => i,
        Err(f) => return failed(f),
    };
    run_image(&image, settings, input, out, reels)
}

/// Wykonuje gotowy obraz ZAM-41 w otoczeniu z `settings` (bęben, taśmy, POST MORTEM, limity,
/// klucze); wspólne dla `-k` i pliku wykonywalnego `SAKOEXE2` (docs/kompilator.md §13). Dane po
/// `DANE` w programie ([`Image::data`](crate::compile::Image::data)) mają pierwszeństwo przed `input`.
pub fn run_image<'a, F>(
    image: &crate::compile::Image,
    settings: &RunSettings,
    input: F,
    out: &mut dyn Output,
    reels: Option<Box<dyn ReelStore>>,
) -> RunOutcome
where
    F: FnOnce() -> Result<Box<dyn Input + 'a>, String>,
{
    let keys = match parse_key_list(&settings.keys) {
        Ok(k) => k.iter().fold(0u32, |r, &k| r | (1 << k)),
        Err(m) => {
            let mut f = call_error(format!("klucze: {m} (błąd {KEY_LIST_ERROR})"));
            f.error.translator_code = Some(KEY_LIST_ERROR);
            return failed(f);
        }
    };
    let data = image.data.as_deref();
    let mut host = crate::compile::Host::default();

    if let Some(w) = settings.drum_words {
        if w > MAX_DRUM_WORDS {
            return failed(call_error(format!(
                "zła pojemność bębna {w} (największa: {MAX_DRUM_WORDS} słów)"
            )));
        }
        host.set_drum_size(w);
    }
    if let Some(c) = &settings.drum_contents {
        host.set_drum_contents(c);
    }
    if let Some(store) = reels {
        if let Err(m) = host.reels.set_reel_store(store) {
            return failed(call_error(m));
        }
    }
    let mut input: Box<dyn Input + 'a> = match data {
        Some(d) => Box::new(StringInput::new(d)),
        None => match input() {
            Ok(i) => i,
            Err(m) => {
                let _ = host.reels.release_reels();
                return failed(call_error(m));
            }
        },
    };
    let cfg = crate::compile::RunConfig {
        max_steps: settings
            .max_steps
            .unwrap_or(crate::compile::rt::DEFAULT_MAX_STEPS),
        abort: settings.abort.clone(),
        step_reset: settings.step_reset.clone(),
        keys,
        postmortem: settings.postmortem,
        programs: None,
    };
    let (res, machine) = crate::compile::run_host(image, input.as_mut(), out, &cfg, &mut host);
    let release_errors = host.reels.release_reels().err().unwrap_or_default();
    RunOutcome {
        result: res.map_err(|error| RunFailure {
            phase: Phase::Execution,
            error,
        }),
        soft_errors: machine.soft.clone(),
        console: host.console.clone(),
        drum: settings.drum_contents.as_ref().map(|_| host.drum.clone()),
        release_errors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: &str = "p:sako,program,zako;\nt:x.\ntranslacja\nrozdzial:0\nblok(0):a\n1)czytaj:a\ntekst:\na=\ndrukuj(4.5):a\nstop 1\nkoniec:0\n";

    fn run(src: &str, s: &RunSettings, data: &'static str) -> (String, RunOutcome) {
        let mut out = String::new();
        let o = run_program(
            src,
            s,
            || Ok(Box::new(StringInput::new(data))),
            &mut out,
            None,
        );
        (out, o)
    }

    #[test]
    fn runs_with_input() {
        let (out, o) = run(P, &RunSettings::default(), "2\n");
        assert_eq!(o.result, Ok(Termination::Stop(Some("1".into()))));
        assert!(out.contains("a=   +2.0"), "{out}");
        assert!(o.drum.is_none());
    }

    #[test]
    fn phases() {
        let s = RunSettings::default();
        let (_, o) = run("p:sako,program,zako;\nrozdzial:0\n@@@\n", &s, "");
        assert_eq!(o.result.unwrap_err().phase, Phase::Syntax);
        let bad_keys = RunSettings {
            keys: "x".into(),
            ..Default::default()
        };
        let f = run(P, &bad_keys, "").1.result.unwrap_err();
        assert_eq!(f.phase, Phase::Call);
        assert!(f.error.message.starts_with("klucze: "));
        let big = RunSettings {
            drum_words: Some(MAX_DRUM_WORDS + 1),
            ..Default::default()
        };
        assert_eq!(run(P, &big, "").1.result.unwrap_err().phase, Phase::Call);
        let low = RunSettings {
            max_steps: Some(1),
            ..Default::default()
        };
        assert_eq!(
            run(P, &low, "2\n").1.result.unwrap_err().phase,
            Phase::Execution
        );
    }

    #[test]
    fn drum_is_passed_and_returned() {
        let s = RunSettings {
            drum_words: Some(4),
            drum_contents: Some(vec![1, 2]),
            ..Default::default()
        };
        let (_, o) = run(P, &s, "2\n");
        assert_eq!(o.drum, Some(vec![1, 2, 0, 0]));
    }

    #[test]
    fn input_error_is_call_error() {
        let mut out = String::new();
        let o = run_program(
            P,
            &RunSettings::default(),
            || Err("brak pliku".to_string()),
            &mut out,
            None,
        );
        let f = o.result.unwrap_err();
        assert_eq!(
            (f.phase, f.error.message.as_str()),
            (Phase::Call, "brak pliku")
        );
    }
}
