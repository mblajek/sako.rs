//! Wiersz poleceń interpretera SAKO (docs/interpreter.md §4.5):
//! `sako [-d PLIK] [-m PLIK] kod.sako`.
//!
//! Wynik programu idzie na stdout, błędy na stderr. Kod wyjścia: 0 = program zakończony,
//! 1 = błąd programu (składnia, typ, błąd wykonania), 2 = błąd wywołania lub pliku,
//! 3 = program używa czegoś, czego ten etap interpretera jeszcze nie obsługuje.

mod ini;

use sako::interp::{ErrorKind, Input, Interp, Output, StringInput};
use std::io::{BufRead, Write};
use std::process::ExitCode;

/// Wejście z dowolnego `BufRead` (stdin, plik).
struct ReaderInput<R: BufRead>(R);

impl<R: BufRead> Input for ReaderInput<R> {
    fn next_line(&mut self) -> Option<String> {
        let mut s = String::new();
        match self.0.read_line(&mut s) {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(s.trim_end_matches(['\n', '\r']).to_string()),
        }
    }
}

/// Wyjście na stdout z buforowaniem; błąd zapisu (np. zamknięty potok) nie przerywa programu.
struct StdoutOutput(std::io::BufWriter<std::io::Stdout>);

impl Output for StdoutOutput {
    fn put_str(&mut self, s: &str) {
        let _ = self.0.write_all(s.as_bytes());
    }
}

const USAGE: &str = "użycie: sako [-d PLIK] [-m PLIK] kod.sako";

struct Args {
    data: Option<String>,
    machine: Option<String>,
    program: String,
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let (mut data, mut machine, mut program) = (None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-d" | "--dane" => data = Some(it.next().ok_or("brak PLIKU po -d")?.clone()),
            "-m" | "--maszyna" => machine = Some(it.next().ok_or("brak PLIKU po -m")?.clone()),
            "-h" | "--help" => return Err(String::new()),
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("nieznana opcja {s}")),
            _ if program.is_none() => program = Some(a.clone()),
            _ => return Err("podano więcej niż jeden plik programu".into()),
        }
    }
    Ok(Args {
        data,
        machine,
        program: program.ok_or("brak pliku programu")?,
    })
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = match parse_args(&argv) {
        Ok(a) => a,
        Err(m) => {
            if !m.is_empty() {
                eprintln!("sako: {m}");
            }
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    // Konfiguracja maszyny (§4.5): na razie używamy tylko `klucze=` (rejestr kluczy GDY KLUCZ).
    let mut config_keys: Vec<u8> = Vec::new();
    let config_path = match &args.machine {
        Some(p) => Some(p.clone()),
        None => std::path::Path::new("sako.ini")
            .exists()
            .then(|| "sako.ini".to_string()),
    };
    if let Some(p) = config_path {
        match std::fs::read_to_string(&p) {
            Ok(t) => {
                let config = ini::Config::parse(&t);
                if let Some(k) = config.get("klucze") {
                    match sako::interp::parse_key_list(k) {
                        Ok(v) => config_keys = v,
                        Err(m) => {
                            eprintln!("sako: {p}: klucze: {m}");
                            return ExitCode::from(2);
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("sako: {p}: {e}");
                return ExitCode::from(2);
            }
        }
    }

    let source = match std::fs::read_to_string(&args.program) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("sako: {}: {e}", args.program);
            return ExitCode::from(2);
        }
    };
    let program = match sako::parser::parse_program(&source) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("sako: {}: {e}", args.program);
            return ExitCode::from(1);
        }
    };
    let mut interp = match Interp::new(&program) {
        Ok(i) => i,
        Err(e) => return report(&args.program, &e),
    };

    // Czołówka `KLUCZE` ma pierwszeństwo przed plikiem konfiguracji (§4.5).
    interp.set_default_keys(&config_keys);

    // Dane: te z programu (po `DANE`), jeśli są; inaczej plik z -d, inaczej stdin (§4.5).
    let mut input: Box<dyn Input> = if let Some(d) = &program.data {
        Box::new(StringInput::new(d))
    } else if let Some(p) = &args.data {
        match std::fs::File::open(p) {
            Ok(f) => Box::new(ReaderInput(std::io::BufReader::new(f))),
            Err(e) => {
                eprintln!("sako: {p}: {e}");
                return ExitCode::from(2);
            }
        }
    } else {
        Box::new(ReaderInput(std::io::BufReader::new(std::io::stdin())))
    };

    let mut out = StdoutOutput(std::io::BufWriter::new(std::io::stdout()));
    let res = interp.run(input.as_mut(), &mut out);
    let _ = out.0.flush();
    match res {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => report(&args.program, &e),
    }
}

fn report(file: &str, e: &sako::interp::RunError) -> ExitCode {
    eprintln!("sako: {file}: {e}");
    ExitCode::from(match e.kind {
        ErrorKind::Unsupported => 3,
        ErrorKind::Program | ErrorKind::StepLimit => 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn args() {
        let r = parse_args(&a(&["-d", "x.txt", "-m", "m.ini", "p.sako"])).unwrap();
        assert_eq!(
            (r.data.as_deref(), r.machine.as_deref(), r.program.as_str()),
            (Some("x.txt"), Some("m.ini"), "p.sako")
        );
        assert!(parse_args(&a(&["-d"])).is_err());
        assert!(parse_args(&a(&[])).is_err());
        assert!(parse_args(&a(&["a.sako", "b.sako"])).is_err());
        assert!(parse_args(&a(&["-x", "a.sako"])).is_err());
    }
}
