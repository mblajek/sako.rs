//! Wiersz poleceń interpretera SAKO (docs/interpreter.md §4.5):
//! `sako [-z PLIK] [-d PLIK] [-m PLIK] [-b N[:PLIK]] [-t S:PLIK]… [--postmortem] kod.sako`.
//! Z `-z PLIK` zamiast uruchomić program buduje samodzielny plik wykonywalny (§8.3).
//! Planowane: `-k`/`--kompiluj` (zamiast interpretera emulator ZAM-41 ze skompilowanym kodem
//! maszynowym; ten sam interfejs). Jeszcze niezaimplementowane.
//!
//! Wynik programu idzie na stdout, błędy na stderr. Kod wyjścia: 0 = program zakończony,
//! 1 = błąd programu (składnia, typ, błąd wykonania), 2 = błąd wywołania lub pliku,
//! 3 = program używa czegoś, czego ten etap interpretera jeszcze nie obsługuje.

mod bundle;
mod ini;

use sako::interp::{ErrorKind, Input, Interp, Output, StringInput, Tape};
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

const USAGE: &str =
    "użycie: sako [-z PLIK] [-d PLIK] [-m PLIK] [-b N[:PLIK]] [-t S:PLIK]… [--postmortem] kod.sako
  -z, --zbuduj PLIK   zamiast uruchamiać, zbuduj samodzielny plik wykonywalny
  (planowane: -k, --kompiluj — kod maszynowy ZAM-41 zamiast interpretera)";

struct Args {
    data: Option<String>,
    machine: Option<String>,
    drum: Option<String>,
    tapes: Vec<String>,
    postmortem: bool,
    build: Option<String>,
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

/// `S:PLIK`, S = `A`–`H` (TMA–TMH) albo `0`–`7` [docs/interpreter.md §4.5].
fn parse_tape(spec: &str) -> Result<(usize, String), String> {
    let bad = || format!("zła taśma „{spec}” (oczekiwano S:PLIK, S = A–H lub 0–7)");
    let (s, f) = spec.split_once(':').ok_or_else(bad)?;
    let station = match s.trim().to_uppercase().as_bytes() {
        [c @ b'A'..=b'H'] => usize::from(c - b'A'),
        [c @ b'0'..=b'7'] => usize::from(c - b'0'),
        _ => return Err(bad()),
    };
    if f.is_empty() {
        return Err(bad());
    }
    Ok((station, f.to_string()))
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let (mut data, mut machine, mut program) = (None, None, None);
    let (mut drum, mut postmortem, mut tapes) = (None, false, Vec::new());
    let mut build = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-d" | "--dane" => data = Some(it.next().ok_or("brak PLIKU po -d")?.clone()),
            "-m" | "--maszyna" => machine = Some(it.next().ok_or("brak PLIKU po -m")?.clone()),
            "-b" | "--beben" => drum = Some(it.next().ok_or("brak N po -b")?.clone()),
            "-t" | "--tasma" => {
                let t = it.next().ok_or("brak S:PLIK po -t")?.clone();
                parse_tape(&t)?;
                tapes.push(t);
            }
            "-z" | "--zbuduj" => build = Some(it.next().ok_or("brak PLIKU po -z")?.clone()),
            "-k" | "--kompiluj" => {
                return Err("opcja -k/--kompiluj jest jeszcze niezaimplementowana".into())
            }
            "--postmortem" => postmortem = true,
            "-h" | "--help" => return Err(String::new()),
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("nieznana opcja {s}")),
            _ if program.is_none() => program = Some(a.clone()),
            _ => return Err("podano więcej niż jeden plik programu".into()),
        }
    }
    Ok(Args {
        build,
        data,
        machine,
        drum,
        tapes,
        postmortem,
        program: program.ok_or("brak pliku programu")?,
    })
}

/// Ustawienia maszyny z `sako.ini` / opcji (§4.5); klucze i bęben jako tekst, rozbierane przy starcie.
#[derive(Default)]
struct Settings {
    keys: String,
    drum: Option<String>,
    /// Stacja → plik taśmy (`-t`, `tasma_a=`…`tasma_h=` w pliku konfiguracji).
    tapes: Vec<(usize, String)>,
    postmortem: bool,
}

/// Wczytuje plik konfiguracji: `-m PLIK`, inaczej `sako.ini` z bieżącego katalogu, jeśli jest.
fn load_settings(machine: Option<&str>) -> Result<Settings, String> {
    let path = match machine {
        Some(p) => p.to_string(),
        None if std::path::Path::new("sako.ini").exists() => "sako.ini".to_string(),
        None => return Ok(Settings::default()),
    };
    let t = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let config = ini::Config::parse(&t);
    let keys = config.get("klucze").unwrap_or("").to_string();
    sako::interp::parse_key_list(&keys).map_err(|m| format!("{path}: klucze: {m}"))?;
    let mut tapes = Vec::new();
    for (i, c) in ('a'..='h').enumerate() {
        if let Some(f) = config.get(&format!("tasma_{c}")).filter(|f| !f.is_empty()) {
            tapes.push((i, f.to_string()));
        }
    }
    Ok(Settings {
        keys,
        drum: config.get("beben").map(str::to_string),
        tapes,
        postmortem: config
            .get("postmortem")
            .is_some_and(|v| matches!(v.to_lowercase().as_str(), "tak" | "1" | "true")),
    })
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    // Plik z osadzonym programem (§8.3) uruchamia go; inaczej zwykłe `sako`.
    match bundle::own_payload() {
        Ok(Some(p)) => return run_bundled(p, &argv),
        Ok(None) => {}
        Err(m) => {
            eprintln!("sako: {m}");
            return ExitCode::from(2);
        }
    }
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
    if args.build.is_some() {
        return match make_bundle(&args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(m) => {
                eprintln!("sako: -z: {m}");
                ExitCode::from(2)
            }
        };
    }
    let mut settings = match load_settings(args.machine.as_deref()) {
        Ok(s) => s,
        Err(m) => {
            eprintln!("sako: {m}");
            return ExitCode::from(2);
        }
    };
    // Bęben: opcja `-b` ma pierwszeństwo przed `beben=` pliku [§4.5].
    if args.drum.is_some() {
        settings.drum = args.drum.clone();
    }
    if let Err(m) = add_tapes(&mut settings, &args.tapes) {
        eprintln!("sako: {m}");
        return ExitCode::from(2);
    }
    settings.postmortem |= args.postmortem;
    let source = match std::fs::read_to_string(&args.program) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("sako: {}: {e}", args.program);
            return ExitCode::from(2);
        }
    };
    execute(
        &args.program,
        &source,
        &settings,
        None,
        args.data.as_deref(),
    )
}

/// Dodaje taśmy z opcji `-t`; opcja zastępuje wpis `tasma_x=` tej samej stacji.
fn add_tapes(settings: &mut Settings, specs: &[String]) -> Result<(), String> {
    for t in specs {
        let (st, f) = parse_tape(t)?;
        settings.tapes.retain(|(s, _)| *s != st);
        settings.tapes.push((st, f));
    }
    Ok(())
}

/// `sako -z PLIK`: kopia czystej binarki + ładunek (§8.3). Gdy sami jesteśmy takim plikiem,
/// bierzemy z siebie tylko część przed ładunkiem, więc ładunki się nie dublują.
/// Do pliku trafia to, co dałoby uruchomienie: program, dane z `-d` (zawartość), klucze,
/// postmortem oraz bęben i taśmy jako ustawienia domyślne (rozmiar/ścieżki, nie zawartość plików).
fn make_bundle(args: &Args) -> Result<(), String> {
    let out = args.build.clone().ok_or("brak PLIKU")?;
    let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let source = read(&args.program)?;
    sako::parser::parse_program(&source).map_err(|e| format!("{}: {e}", args.program))?;
    let mut settings = load_settings(args.machine.as_deref())?;
    if args.drum.is_some() {
        settings.drum = args.drum.clone();
    }
    add_tapes(&mut settings, &args.tapes)?;
    if let Some(d) = &settings.drum {
        parse_drum(d)?;
    }
    let payload = bundle::Payload {
        program: source,
        data: args.data.as_deref().map(read).transpose()?,
        keys: settings.keys,
        drum: settings.drum.unwrap_or_default(),
        tapes: settings
            .tapes
            .iter()
            .map(|(st, f)| format!("{st}:{f}"))
            .collect(),
        postmortem: settings.postmortem || args.postmortem,
    };
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut f = std::fs::File::open(&exe).map_err(|e| format!("{}: {e}", exe.display()))?;
    let clean_len = match bundle::locate(&mut f)? {
        Some((n, _)) => n,
        None => {
            std::io::Seek::seek(&mut f, std::io::SeekFrom::End(0)).map_err(|e| e.to_string())?
        }
    };
    let mut bytes = Vec::new();
    std::io::Seek::rewind(&mut f).map_err(|e| e.to_string())?;
    std::io::Read::read_to_end(&mut std::io::Read::take(&mut f, clean_len), &mut bytes)
        .map_err(|e| e.to_string())?;
    bytes.extend(bundle::encode_trailer(&payload));
    let _ = std::fs::remove_file(&out); // nowy i, jeśli trzeba, zapisywalny plik (np. bundle samego siebie)
    std::fs::write(&out, bytes).map_err(|e| format!("{out}: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("{out}: {e}"))?;
    }
    Ok(())
}

/// Uruchomienie osadzonego programu. Argumenty (§8.3) nadpisują ustawienia domyślne:
/// `-d PLIK` (dane zamiast osadzonych), `-b N[:PLIK]`, `-t S:PLIK`, `--postmortem`.
fn run_bundled(p: bundle::Payload, argv: &[String]) -> ExitCode {
    let mut settings = Settings {
        keys: p.keys,
        drum: Some(p.drum).filter(|d| !d.is_empty()),
        tapes: p.tapes.iter().filter_map(|t| parse_tape(t).ok()).collect(),
        postmortem: p.postmortem,
    };
    let mut tape_specs = Vec::new();
    let mut data_file = None;
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-d" | "--dane" | "-b" | "--beben" => {
                let Some(v) = it.next().cloned() else {
                    eprintln!("sako: brak wartości po {a}");
                    return ExitCode::from(2);
                };
                if a.starts_with("-d") || a == "--dane" {
                    data_file = Some(v);
                } else {
                    settings.drum = Some(v);
                }
            }
            "-t" | "--tasma" => {
                let Some(v) = it.next().cloned() else {
                    eprintln!("sako: brak wartości po {a}");
                    return ExitCode::from(2);
                };
                tape_specs.push(v);
            }
            "--postmortem" => settings.postmortem = true,
            _ => {
                eprintln!(
                    "sako: nieznany argument {a}; dozwolone: -d PLIK, -b N[:PLIK], -t S:PLIK, --postmortem"
                );
                return ExitCode::from(2);
            }
        }
    }
    if let Err(m) = add_tapes(&mut settings, &tape_specs) {
        eprintln!("sako: {m}");
        return ExitCode::from(2);
    }
    execute(
        "program",
        &p.program,
        &settings,
        p.data.as_deref(),
        data_file.as_deref(),
    )
}

/// Wspólne wykonanie programu (CLI i plik z osadzonym programem).
/// Dane: z programu (po `DANE`), potem plik `data_file` (nadpisuje osadzone), potem `embedded_data`, na końcu stdin (§4.5).
fn execute(
    name: &str,
    source: &str,
    settings: &Settings,
    embedded_data: Option<&str>,
    data_file: Option<&str>,
) -> ExitCode {
    let program = match sako::parser::parse_program(source) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("sako: {name}: {e}");
            return ExitCode::from(1);
        }
    };
    let mut interp = match Interp::new(&program) {
        Ok(i) => i,
        Err(e) => return report(name, &e),
    };
    let drum_spec = match settings.drum.as_deref().map(parse_drum) {
        Some(Ok(d)) => Some(d),
        Some(Err(m)) => {
            eprintln!("sako: {m}");
            return ExitCode::from(2);
        }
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
    for (st, f) in &settings.tapes {
        // Nieistniejący lub pusty plik = pusta taśma (nowa szpula) [§4.5].
        let tape = match std::fs::read(f).map(|b| Tape::from_bytes(&b)) {
            Ok(Ok(t)) => t,
            Ok(Err(m)) => {
                eprintln!("sako: {f}: {m}");
                return ExitCode::from(2);
            }
            Err(_) => Tape::default(),
        };
        interp.set_tape(*st, tape);
    }
    interp.set_postmortem(settings.postmortem);

    // Czołówka `KLUCZE` ma pierwszeństwo przed plikiem konfiguracji (§4.5).
    match sako::interp::parse_key_list(&settings.keys) {
        Ok(k) => interp.set_default_keys(&k),
        Err(m) => {
            eprintln!("sako: klucze: {m}");
            return ExitCode::from(2);
        }
    }

    let mut input: Box<dyn Input> = if let Some(d) = &program.data {
        Box::new(StringInput::new(d))
    } else if let (Some(d), None) = (embedded_data, data_file) {
        Box::new(StringInput::new(d))
    } else if let Some(p) = data_file {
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
    // Taśmy: na końcu zapis bieżącej szpuli; zdjęte `ZMIEN` szpule idą do PLIK.1, PLIK.2…
    for (st, f) in &settings.tapes {
        let reels = interp.retired_reels(*st).iter().enumerate();
        let files = reels
            .map(|(i, t)| (format!("{f}.{}", i + 1), t))
            .chain([(f.clone(), interp.tape(*st))]);
        for (path, t) in files {
            if let Err(e) = std::fs::write(&path, t.to_bytes()) {
                eprintln!("sako: {path}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    match res {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => report(name, &e),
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
        let r = parse_args(&a(&["-z", "prog", "p.sako"])).unwrap();
        assert_eq!(r.build.as_deref(), Some("prog"));
        assert!(parse_args(&a(&["-z"])).is_err());
        assert!(parse_args(&a(&["-k", "p.sako"])).is_err());
    }

    // docs/interpreter.md §4.5: `k` = 1024, `N:PLIK` = bęben trwały.
    #[test]
    fn tape_spec() {
        assert_eq!(parse_tape("A:t.bin"), Ok((0, "t.bin".to_string())));
        assert_eq!(parse_tape("h:x"), Ok((7, "x".to_string())));
        assert_eq!(parse_tape("3:x"), Ok((3, "x".to_string())));
        assert!(parse_tape("I:x").is_err() && parse_tape("8:x").is_err());
        assert!(parse_tape("A").is_err() && parse_tape("A:").is_err());
        let r = parse_args(&a(&["-t", "B:b.bin", "p.sako"])).unwrap();
        assert_eq!(r.tapes, ["B:b.bin"]);
    }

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
