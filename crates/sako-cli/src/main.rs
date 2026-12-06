//! Wiersz poleceń interpretera SAKO (docs/interpreter.md §4.5):
//! `sako [-d PLIK] [-m PLIK] [-b N[:PLIK]] [--postmortem] kod.sako`.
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

const USAGE: &str = "użycie: sako [-d PLIK] [-m PLIK] [-b N[:PLIK]] [--postmortem] kod.sako";

struct Args {
    data: Option<String>,
    machine: Option<String>,
    drum: Option<String>,
    postmortem: bool,
    program: String,
}

/// Bęben: pojemność w słowach (`40k` = 40·1024) i opcjonalny plik trwały [§4.5].
#[derive(Debug, PartialEq, Eq)]
struct DrumSpec {
    words: usize,
    file: Option<String>,
}

/// `N` albo `N:PLIK`; przyrostek `k` znaczy 1024 [docs/interpreter.md §4.5].
fn parse_drum(spec: &str) -> Result<DrumSpec, String> {
    let (n, file) = match spec.split_once(':') {
        Some((n, f)) if !f.is_empty() => (n, Some(f.to_string())),
        Some((n, _)) => (n, None),
        None => (spec, None),
    };
    let n = n.trim().to_lowercase();
    let (digits, mult) = match n.strip_suffix('k') {
        Some(d) => (d, 1024),
        None => (n.as_str(), 1),
    };
    let words = digits
        .parse::<usize>()
        .ok()
        .and_then(|v| v.checked_mul(mult))
        .filter(|&w| w > 0)
        .ok_or_else(|| format!("zła pojemność bębna „{spec}” (oczekiwano N lub Nk)"))?;
    Ok(DrumSpec { words, file })
}

/// Plik bębna: słowa 24-bitowe po 3 bajty, big-endian; słowo n zajmuje bajty 3n…3n+2.
fn drum_from_bytes(bytes: &[u8]) -> Vec<u32> {
    bytes
        .chunks(3)
        .map(|c| c.iter().fold(0u32, |r, &b| r << 8 | u32::from(b)) << (8 * (3 - c.len())))
        .collect()
}

fn drum_to_bytes(words: &[u32]) -> Vec<u8> {
    words
        .iter()
        .flat_map(|w| [(w >> 16) as u8, (w >> 8) as u8, *w as u8])
        .collect()
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let (mut data, mut machine, mut program) = (None, None, None);
    let (mut drum, mut postmortem) = (None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-d" | "--dane" => data = Some(it.next().ok_or("brak PLIKU po -d")?.clone()),
            "-m" | "--maszyna" => machine = Some(it.next().ok_or("brak PLIKU po -m")?.clone()),
            "-b" | "--beben" => drum = Some(it.next().ok_or("brak N po -b")?.clone()),
            "--postmortem" => postmortem = true,
            "-h" | "--help" => return Err(String::new()),
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("nieznana opcja {s}")),
            _ if program.is_none() => program = Some(a.clone()),
            _ => return Err("podano więcej niż jeden plik programu".into()),
        }
    }
    Ok(Args {
        data,
        machine,
        drum,
        postmortem,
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
    let mut config_drum: Option<String> = None;
    let mut config_postmortem = false;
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
                config_drum = config.get("beben").map(str::to_string);
                if let Some(v) = config.get("postmortem") {
                    config_postmortem = matches!(v.to_lowercase().as_str(), "tak" | "1" | "true");
                }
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

    // Bęben: opcja `-b` ma pierwszeństwo przed `beben=` pliku [§4.5].
    let drum_spec = match args.drum.as_deref().or(config_drum.as_deref()) {
        Some(t) => match parse_drum(t) {
            Ok(d) => Some(d),
            Err(m) => {
                eprintln!("sako: {m}");
                return ExitCode::from(2);
            }
        },
        None => None,
    };
    if let Some(d) = &drum_spec {
        interp.set_drum_size(d.words);
        if let Some(f) = &d.file {
            // Plik krótszy niż N jest dopełniany zerami; nieistniejący = bęben pusty [§4.5].
            if let Ok(bytes) = std::fs::read(f) {
                interp.set_drum_contents(&drum_from_bytes(&bytes));
            }
        }
    }
    interp.set_postmortem(args.postmortem || config_postmortem);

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
    // Bęben trwały: na końcu zapis pierwszych N słów; reszta pliku zostaje nietknięta [§4.5].
    if let Some(DrumSpec { file: Some(f), .. }) = &drum_spec {
        let mut bytes = std::fs::read(f).unwrap_or_default();
        let new = drum_to_bytes(interp.drum());
        if bytes.len() < new.len() {
            bytes.resize(new.len(), 0);
        }
        bytes[..new.len()].copy_from_slice(&new);
        if let Err(e) = std::fs::write(f, bytes) {
            eprintln!("sako: {f}: {e}");
            return ExitCode::from(2);
        }
    }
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
        let r = parse_args(&a(&["-b", "2k:b.bin", "--postmortem", "p.sako"])).unwrap();
        assert_eq!((r.drum.as_deref(), r.postmortem), (Some("2k:b.bin"), true));
        assert!(parse_args(&a(&["-b"])).is_err());
    }

    // docs/interpreter.md §4.5: `k` = 1024, `N:PLIK` = bęben trwały.
    #[test]
    fn drum_spec() {
        assert_eq!(
            parse_drum("40k"),
            Ok(DrumSpec {
                words: 40960,
                file: None
            })
        );
        assert_eq!(
            parse_drum("100:beben.bin"),
            Ok(DrumSpec {
                words: 100,
                file: Some("beben.bin".into())
            })
        );
        assert!(parse_drum("0").is_err() && parse_drum("abc").is_err());
    }

    // §4.5: słowa po 3 bajty, big-endian; krótki ogon dopełniany zerami po prawej.
    #[test]
    fn drum_file_format() {
        assert_eq!(
            drum_from_bytes(&[0, 0, 1, 0x12, 0x34, 0x56]),
            vec![1, 0x123456]
        );
        assert_eq!(
            drum_to_bytes(&[1, 0x123456]),
            vec![0, 0, 1, 0x12, 0x34, 0x56]
        );
    }
}
