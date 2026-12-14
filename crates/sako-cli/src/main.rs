//! Wiersz poleceń programu SAKO (docs/interpreter.md §4.5):
//! `sako [--interpretuj] [--sprawdz] [--do-sas PLIK] [-z PLIK] [-d PLIK] [-m PLIK] [-b N[:PLIK]] [-t S[:N]:PLIK[,…]]… [--limit S:N,K:N,C:N] [--klucze LISTA] [--konsola TRYB] [--rygor Z:KW6|Z:kw6] [--postmortem] kod.sako`.
//! Domyślnie program jest kompilowany do kodu ZAM-41 i wykonywany na emulatorze;
//! `--interpretuj` (eksperymentalne) wykonuje go interpreterem, `-k` jest przestarzałe i bez skutku,
//! `--do-sas PLIK` zapisuje listing SAS (wymusza kompilację). `--pomoc [TEMAT]`, `--help`, `--wersja`: moduł `help`.
//! Z `-z PLIK` zamiast uruchomić program buduje samodzielny plik wykonywalny (§8.3).
//! `sako` mówi wyłącznie w KW6: `--rygor Z:KW6|Z:kw6` (domyślnie `Z:KW6`) wymaga, by cały plik
//! źródłowy był zapisany w KW6 (litery jednej wielkości, polskie litery jako `A◊`);
//! `--konsola KW6|Kw6|kW6|kw6` (domyślnie `Kw6`) ustala wielkość liter wyjścia programu i to, co
//! przyjmuje wejście (stdin, `-d`) (moduł `console`, §4.5.1–§4.5.2). `--sprawdz` tylko kompiluje
//! (z rygorem) i kończy: bez wykonania, bez pliku wyjściowego, bez czytania danych.
//!
//! Wynik programu idzie na stdout, błędy na stderr. Kod wyjścia: 0 = program zakończony,
//! 1 = błąd programu (składnia, typ, błąd wykonania), 2 = błąd wywołania lub pliku,
//! 3 = program używa czegoś, czego ten etap interpretera jeszcze nie obsługuje.
//! Plik zajęty przez inny proces po upływie `C:` przy starcie to błąd pliku (2),
//! a przy `ZMIEN` błąd wykonania (1).

mod bundle;
mod console;
mod drum;
mod files;
mod help;
mod ini;

use console::{Console, Fault, Rigor};
use files::Wait;

use sako::interp::{ErrorKind, Input, Output, StringInput};
use sako::runner::{run_program, Phase, RunSettings};
use std::io::{BufRead, Write};
use std::process::ExitCode;

/// Błąd odczytu danych (zły UTF-8, błąd wejścia), współdzielony z `execute`, bo `Input`
/// umie tylko „koniec danych”. Taki błąd to błąd wywołania (kod 2), a nie cichy koniec danych.
type InputError = std::rc::Rc<std::cell::RefCell<Option<String>>>;

/// Czas spędzony w oczekiwaniu (odczyt wejścia, blokady plików), odejmowany od limitu czasu
/// `S:` [docs/interpreter.md §4.5]: limit mierzy pracę programu, nie czekanie.
type Pause = std::rc::Rc<std::cell::Cell<std::time::Duration>>;

/// Początek odmierzania limitu czasu `S:`; odczyt ze standardowego wejścia przesuwa go na „teraz”.
type Start = std::rc::Rc<std::cell::Cell<Option<std::time::Instant>>>;

/// Odczyt ze stdin, który czekał na dane co najmniej tyle milisekund, uznajemy za interakcję
/// z człowiekiem (np. po drugiej stronie potoku: ssh, socat) i zerujemy limity S i K
/// [docs/interpreter.md §4.5].
const INTERACTION_WAIT_MS: u64 = 200;

/// Dzieli wartość `-t` na taśmy tylko na przecinku, po którym zaczyna się nowa stacja (`S:`,
/// S = A–H, a–h, 0–7); inne przecinki należą do nazwy pliku.
fn split_tapes(v: &str) -> Vec<&str> {
    let b = v.as_bytes();
    let (mut out, mut from) = (Vec::new(), 0);
    for i in 0..b.len().saturating_sub(2) {
        if b[i] == b','
            && matches!(b[i + 1], b'A'..=b'H' | b'a'..=b'h' | b'0'..=b'7')
            && b[i + 2] == b':'
        {
            out.push(&v[from..i]);
            from = i + 1;
        }
    }
    out.push(&v[from..]);
    out
}

/// Wejście z dowolnego `BufRead` (stdin, plik). BOM UTF-8 na początku danych jest usuwany
/// [docs/interpreter.md §4.1].
struct ReaderInput<R: BufRead> {
    reader: R,
    first: bool,
    error: InputError,
    name: String,
    pause: Pause,
    /// Tylko standardowe wejście: po odczycie będącym interakcją zeruje czas i kroki.
    restart: Option<(Start, sako::interp::StepReset)>,
    /// Wejście jest terminalem: każdy odczyt jest interakcją.
    terminal: bool,
}

impl<R: BufRead> ReaderInput<R> {
    fn new(reader: R, name: &str, error: InputError, pause: Pause) -> Self {
        ReaderInput {
            restart: None,
            terminal: false,
            pause,
            reader,
            first: true,
            error,
            name: name.to_string(),
        }
    }
}

impl<R: BufRead> Input for ReaderInput<R> {
    fn next_line(&mut self) -> Option<String> {
        if self.error.borrow().is_some() {
            return None;
        }
        let mut b = Vec::new();
        // Standardowe wejście: najpierw wydruk zaległy w buforze (zachęta bez końca wiersza).
        if self.restart.is_some() {
            let _ = std::io::stdout().flush();
        }
        let started = std::time::Instant::now();
        let read = self.reader.read_until(b'\n', &mut b);
        let waited = started.elapsed();
        self.pause.set(self.pause.get() + waited);
        if let Some((start, steps)) = &self.restart {
            if self.terminal || waited >= std::time::Duration::from_millis(INTERACTION_WAIT_MS) {
                start.set(Some(std::time::Instant::now()));
                self.pause.set(std::time::Duration::ZERO);
                steps.set(true);
            }
        }
        match read {
            Ok(0) => None,
            Ok(_) => {
                if std::mem::take(&mut self.first) {
                    if let Some(rest) = b.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
                        b = rest.to_vec();
                    }
                }
                match String::from_utf8(b) {
                    Ok(s) => Some(s.trim_end_matches(['\n', '\r']).to_string()),
                    Err(_) => {
                        *self.error.borrow_mut() = Some(format!(
                            "{}: dane nie są poprawnym UTF-8 (zapisz plik jako UTF-8)",
                            self.name
                        ));
                        None
                    }
                }
            }
            Err(e) => {
                *self.error.borrow_mut() = Some(format!("{}: błąd odczytu danych: {e}", self.name));
                None
            }
        }
    }
}

/// Wejście z konsoli: każdy wiersz z `inner` jest sprawdzany przy odczycie ([`Console::check_input`]).
/// Naruszenie to błąd urządzenia ([`Fault`]): zatrzymuje program i kończy `sako` kodem 1;
/// wejście udaje wtedy koniec danych. Błąd samego `inner` (zły UTF-8) zostaje błędem wywołania.
struct CheckedInput {
    inner: Box<dyn Input>,
    console: Console,
    name: String,
    line_no: u32,
    fault: Fault,
}

impl Input for CheckedInput {
    fn next_line(&mut self) -> Option<String> {
        if self.fault.borrow().is_some() {
            return None;
        }
        let line = self.inner.next_line()?;
        self.line_no += 1;
        if let Err(m) = self.console.check_input(&self.name, self.line_no, &line) {
            *self.fault.borrow_mut() = Some(m);
            return None;
        }
        Some(line)
    }
}

/// Wyjście programu przez konsolę: litery na wielkie albo małe wg trybu. Znak bez kodu KW6 nie
/// ma skąd przyjść (rygor), więc to błąd wewnętrzny `sako`: zapisujemy go we [`Fault`], a dalsze
/// wyjście jest ignorowane (program zatrzymuje `AbortCheck`).
struct ConsoleOutput {
    inner: StdoutOutput,
    console: Console,
    fault: Fault,
    buf: String,
}

impl Output for ConsoleOutput {
    fn put_str(&mut self, s: &str) {
        if self.fault.borrow().is_some() {
            return;
        }
        self.buf.clear();
        let res = self.console.convert_output(s, &mut self.buf);
        self.inner.put_str(&self.buf);
        if let Err(c) = res {
            *self.fault.borrow_mut() = Some(console::output_fault(c));
        }
    }

    fn console(&mut self, s: &str) {
        self.inner.console(s);
    }
}

/// Wyjście na stdout, buforowane wierszami przez sam `std::io::Stdout`. Bufor jest wspólny dla
/// całego procesu, więc wejście ze stdin może go opróżnić przed czekaniem na dane: zachęta bez
/// `LINIA` (`TEKST` + `CZYTAJ`) jest widoczna, zanim użytkownik odpowie. Błąd zapisu (np. zamknięty
/// potok) nie przerywa programu.
struct StdoutOutput;

impl Output for StdoutOutput {
    fn put_str(&mut self, s: &str) {
        let _ = std::io::stdout().write_all(s.as_bytes());
    }

    /// Konsola operatora na stderr, od razu (przed wydrukiem programu zaległym w buforze wierszy nie czekamy).
    fn console(&mut self, s: &str) {
        let _ = std::io::stdout().flush();
        eprint!("{s}");
    }
}

struct Args {
    data: Option<String>,
    machine: Option<String>,
    drum: Option<String>,
    tapes: Vec<String>,
    postmortem: bool,
    limit: Limits,
    /// `--klucze LISTA`: jak `klucze=` w `sako.ini`, ale ma pierwszeństwo przed plikiem.
    keys: Option<String>,
    /// `--konsola TRYB`: ma pierwszeństwo przed `konsola=` pliku.
    console: Option<Console>,
    /// `--rygor Z:KW6|Z:kw6`: ma pierwszeństwo przed `rygor=` pliku.
    rigor: Option<Rigor>,
    /// `--sprawdz`: tylko kompilacja (z rygorem), bez wykonania.
    check_only: bool,
    build: Option<String>,
    /// Kompilator (domyślnie) zamiast interpretera (`--interpretuj`).
    compile: bool,
    /// `--do-sas PLIK`: listing SAS.
    sas: Option<String>,
    program: String,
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

/// Taśma stacji: komplet szpul w plikach (`-t S:N:PLIK` albo `S:PLIK`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct TapeSpec {
    station: usize,
    /// Największy numer szpuli `N` (0–99), jak `BLOK(N)`: szpule 0..=N, czyli N+1 szpul;
    /// `None` = jedna szpula w pliku `file` bez numeru w nazwie.
    reels: Option<usize>,
    file: String,
}

impl TapeSpec {
    fn reel_count(&self) -> usize {
        self.reels.map_or(1, |n| n + 1)
    }

    /// Plik szpuli o numerze `i` (0..=N) [docs/interpreter.md §4.5].
    fn reel_path(&self, i: usize) -> String {
        match self.reels {
            None => self.file.clone(),
            Some(_) => numbered_name(&self.file, i),
        }
    }

    /// Tekst w formacie `-t` (do ładunku pliku wykonywalnego), stacja jako cyfra.
    fn to_text(&self) -> String {
        match self.reels {
            None => format!("{}:{}", self.station, self.file),
            Some(n) => format!("{}:{n}:{}", self.station, self.file),
        }
    }
}

/// Numer szpuli przed ostatnim rozszerzeniem nazwy pliku: `a.xxx` → `a.2.xxx`, `a` → `a.2`.
/// Kropka w katalogu ani początkowa kropka nazwy nie jest rozszerzeniem.
fn numbered_name(file: &str, n: usize) -> String {
    let name_start = file.rfind(['/', '\\']).map_or(0, |i| i + 1);
    match file[name_start..].rfind('.').filter(|&d| d > 0) {
        Some(d) => {
            let at = name_start + d;
            format!("{}.{n}{}", &file[..at], &file[at..])
        }
        None => format!("{file}.{n}"),
    }
}

/// `N:PLIK` albo `PLIK` (część po stacji; także wartość `tasma_x=` w ini).
fn parse_kit(rest: &str, whole: &str) -> Result<(Option<usize>, String), String> {
    // Ścieżka z literą dysku Windows (`C:\x`, `C:/x`) to plik, a nie `N:PLIK`.
    let drive = |n: &str, f: &str| {
        n.len() == 1 && n.as_bytes()[0].is_ascii_alphabetic() && f.starts_with(['\\', '/'])
    };
    let (reels, file) = match rest.split_once(':') {
        Some((n, f)) if !drive(n, f) => {
            let v = n
                .trim()
                .parse::<usize>()
                .ok()
                .filter(|v| *v <= 99)
                .ok_or_else(|| format!("zła liczba szpul „{n}” w „{whole}” (oczekiwano 0–99)"))?;
            (Some(v), f)
        }
        _ => (None, rest),
    };
    if file.is_empty() {
        return Err(format!("brak pliku w „{whole}”"));
    }
    Ok((reels, file.to_string()))
}

/// `S:PLIK` albo `S:N:PLIK`, S = `A`–`H` (TMA–TMH) albo `0`–`7` [docs/interpreter.md §4.5].
fn parse_tape(spec: &str) -> Result<TapeSpec, String> {
    let bad = || format!("zła taśma „{spec}” (oczekiwano S:PLIK lub S:N:PLIK, S = A–H lub 0–7)");
    let (s, rest) = spec.split_once(':').ok_or_else(bad)?;
    let station = match s.trim().to_uppercase().as_bytes() {
        [c @ b'A'..=b'H'] => usize::from(c - b'A'),
        [c @ b'0'..=b'7'] => usize::from(c - b'0'),
        _ => return Err(bad()),
    };
    let (reels, file) = parse_kit(rest, spec)?;
    Ok(TapeSpec {
        station,
        reels,
        file,
    })
}

/// Limity uruchomienia: czas (milisekundy), kroki i czekanie na zajęte pliki (milisekundy);
/// `None` = nie podano (domyślny), `Some(0)` = bez limitu (dla `C:` = nie czekaj)
/// [docs/interpreter.md §4.5].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Limits {
    millis: Option<u64>,
    steps: Option<u64>,
    wait: Option<u64>,
}

/// Domyślny limit czasu w milisekundach (oryginał miał limit czasu, przyczyna 513 [10 §3.4]).
const DEFAULT_MILLIS: u64 = 60_000;

/// Czas w tekście: `2` = 2 s, `500m` = 500 ms (przedrostek SI `m`); bez ułamków.
fn fmt_millis(ms: u64) -> String {
    if ms.is_multiple_of(1000) {
        (ms / 1000).to_string()
    } else {
        format!("{ms}m")
    }
}

impl Limits {
    /// Składniki `other` (podane) wygrywają ze składnikami `self`.
    fn or(self, other: Limits) -> Limits {
        Limits {
            millis: other.millis.or(self.millis),
            steps: other.steps.or(self.steps),
            wait: other.wait.or(self.wait),
        }
    }

    /// Czekanie na zajęte pliki: domyślnie bez limitu.
    fn wait(self) -> Wait {
        self.wait.map_or(Wait::Forever, |ms| {
            Wait::Max(std::time::Duration::from_millis(ms))
        })
    }

    /// Tekst w składni `--limit` (do ładunku `-z`), np. `S:2,K:20000,C:500m`.
    fn to_text(self) -> Option<String> {
        let mut v = Vec::new();
        if let Some(s) = self.millis {
            v.push(format!("S:{}", fmt_millis(s)));
        }
        if let Some(k) = self.steps {
            v.push(format!("K:{k}"));
        }
        if let Some(c) = self.wait {
            v.push(format!("C:{}", fmt_millis(c)));
        }
        (!v.is_empty()).then(|| v.join(","))
    }
}

/// Składnia `--limit`: lista po przecinku `S:czas`, `K:kroki`, `C:czas`, każdy rodzaj najwyżej
/// raz. Czas to liczba całkowita sekund z opcjonalnym przedrostkiem `m` (mili): `2`, `500m`;
/// ułamki są błędem. Kroki: przyrostki `k`/`K` = ×1000, `m`/`M` = ×1 000 000. `0` = bez limitu
/// (`C:0` = nie czekaj). Goła liczba to błąd (nie wiadomo, jaki rodzaj).
fn parse_limit(v: &str) -> Result<Limits, String> {
    let bad = |why: &str| {
        format!(
            "zły limit „{v}” ({why}; oczekiwano S:czas, K:kroki, C:czas po przecinku, np. S:2,K:20k,C:5; czas to liczba całkowita z opcjonalnym m, np. S:500m)"
        )
    };
    let mut l = Limits::default();
    for part in v.split(',') {
        let part = part.trim();
        let Some((kind, val)) = part.split_once(':') else {
            return Err(bad(if part.parse::<f64>().is_ok() {
                "goła liczba nie wskazuje rodzaju: S:czas, K:kroki albo C:czas, bez limitu to S:0 / K:0"
            } else {
                "brak S:, K: lub C:"
            }));
        };
        let val = val.trim().replace('_', "");
        let time = |what: &str| -> Result<u64, String> {
            let (digits, mult) = match val.strip_suffix('m') {
                Some(d) => (d, 1),
                None => (&val[..], 1000),
            };
            if digits.contains(['.', ',']) {
                return Err(bad(&format!(
                    "{what} bez ułamków; ułamek sekundy podaj w milisekundach, np. S:500m zamiast S:0.5"
                )));
            }
            let n: u64 = digits
                .parse()
                .map_err(|_| bad(&format!("zła liczba: {what}")))?;
            n.checked_mul(mult).ok_or_else(|| bad("za duża liczba"))
        };
        match kind.trim().to_uppercase().as_str() {
            "S" => {
                if l.millis.is_some() {
                    return Err(bad("S: podano dwa razy"));
                }
                l.millis = Some(time("sekundy")?);
            }
            "C" => {
                if l.wait.is_some() {
                    return Err(bad("C: podano dwa razy"));
                }
                l.wait = Some(time("czekanie")?);
            }
            "K" => {
                if l.steps.is_some() {
                    return Err(bad("K: podano dwa razy"));
                }
                let (digits, mult) = match val.chars().last() {
                    Some('k' | 'K') => (&val[..val.len() - 1], 1_000u64),
                    Some('m' | 'M') => (&val[..val.len() - 1], 1_000_000),
                    _ => (&val[..], 1),
                };
                let n: u64 = digits.parse().map_err(|_| bad("zła liczba kroków"))?;
                l.steps = Some(n.checked_mul(mult).ok_or_else(|| bad("za duża liczba"))?);
            }
            _ => return Err(bad("nieznany rodzaj limitu")),
        }
    }
    Ok(l)
}

/// `tak` / `nie` (wielkość liter bez znaczenia); inna wartość to błąd, a nie ciche „nie”.
fn parse_bool(v: &str) -> Option<bool> {
    match v.trim().to_lowercase().as_str() {
        "tak" => Some(true),
        "nie" => Some(false),
        _ => None,
    }
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let (mut data, mut machine, mut program) = (None, None, None);
    let (mut drum, mut postmortem, mut tapes) = (None, false, Vec::new());
    let (mut build, mut limit) = (None, Limits::default());
    let (mut interpret, mut k_seen, mut sas) = (false, false, None);
    let (mut keys, mut console, mut rigor, mut check_only) = (None, None, None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-d" | "--dane" => data = Some(it.next().ok_or("brak PLIKU po -d")?.clone()),
            "-m" | "--maszyna" => machine = Some(it.next().ok_or("brak PLIKU po -m")?.clone()),
            "-b" | "--beben" => drum = Some(it.next().ok_or("brak N po -b")?.clone()),
            "-t" | "--tasma" => {
                // Kilka taśm po przecinku w jednej opcji (`A:p.tape,B:2:q.tape`).
                for t in split_tapes(it.next().ok_or("brak S:PLIK po -t")?) {
                    parse_tape(t)?;
                    tapes.push(t.to_string());
                }
            }
            "-z" | "--zbuduj" => build = Some(it.next().ok_or("brak PLIKU po -z")?.clone()),
            // `-k` jest przestarzałe: kompilacja jest domyślna.
            "-k" | "--kompiluj" => k_seen = true,
            "--interpretuj" => interpret = true,
            "--do-sas" => sas = Some(it.next().ok_or("brak PLIKU po --do-sas")?.clone()),
            "--limit" => {
                limit = limit.or(parse_limit(
                    it.next().ok_or("brak S:N, K:N lub C:N po --limit")?,
                )?)
            }
            "--postmortem" => postmortem = true,
            "--klucze" => {
                let v = it.next().ok_or("brak LISTY po --klucze")?;
                check_keys(v, "--klucze")?;
                keys = Some(v.clone());
            }
            "--konsola" => {
                let v = it.next().ok_or("brak TRYBU po --konsola")?;
                console = Some(Console::parse(v).ok_or_else(|| Console::bad("--konsola", v))?);
            }
            "--rygor" => {
                let v = it.next().ok_or("brak LISTY po --rygor")?;
                rigor = Some(Rigor::parse_for("--rygor", v)?);
            }
            "--sprawdz" => check_only = true,
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("nieznana opcja {s}")),
            _ if program.is_none() => program = Some(a.clone()),
            _ => return Err("podano więcej niż jeden plik programu".into()),
        }
    }
    if interpret && sas.is_some() {
        return Err("--do-sas wymaga kompilacji i nie łączy się z --interpretuj".into());
    }
    if interpret && k_seen {
        return Err("-k (kompilacja) i --interpretuj wykluczają się".into());
    }
    if check_only && build.is_some() {
        return Err("--sprawdz nie łączy się z -z (nic nie jest budowane)".into());
    }
    if check_only && sas.is_some() {
        return Err("--sprawdz nie łączy się z --do-sas (nic nie jest zapisywane)".into());
    }
    Ok(Args {
        console,
        rigor,
        check_only,
        compile: !interpret,
        sas,
        build,
        data,
        machine,
        drum,
        tapes,
        postmortem,
        limit,
        keys,
        program: program.ok_or("brak pliku programu")?,
    })
}

/// Ustawienia maszyny z `sako.ini` / opcji (§4.5); klucze i bęben jako tekst, rozbierane przy starcie.
#[derive(Default)]
struct Settings {
    keys: String,
    drum: Option<String>,
    /// Komplety szpul stacji (`-t`, `tasma_a=`…`tasma_h=` w pliku konfiguracji).
    tapes: Vec<TapeSpec>,
    postmortem: bool,
    /// Limity (`limit=`, `--limit`, w tym `C:` = czekanie na zajęte pliki); niepodane = domyślne, `0` = bez limitu.
    limit: Limits,
    /// Wykonanie przez kompilator i emulator ZAM-41 (domyślne; `--interpretuj` wyłącza).
    compile: bool,
    /// `--do-sas`: plik listingu SAS.
    sas: Option<String>,
    /// Tryb konsoli (`konsola=`, `--konsola`); `None` = domyślny (`Kw6`).
    console: Option<Console>,
    /// Rygor źródła (`rygor=`, `--rygor`); `None` = domyślny (`Z:KW6`); nie trafia do pliku z `-z`.
    rigor: Option<Rigor>,
}

/// Sprawdza listę kluczy (`klucze=` w pliku, `--klucze`); `what` otwiera komunikat błędu.
fn check_keys(list: &str, what: &str) -> Result<(), String> {
    sako::interp::parse_key_list(list)
        .map(drop)
        .map_err(|m| format!("{what}: {m} (błąd {})", sako::interp::KEY_LIST_ERROR))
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
    check_keys(&keys, &format!("{path}: klucze"))?;
    let mut tapes = Vec::new();
    for (i, c) in ('a'..='h').enumerate() {
        if let Some(f) = config.get(&format!("tasma_{c}")).filter(|f| !f.is_empty()) {
            let (reels, file) =
                parse_kit(f, &format!("tasma_{c}={f}")).map_err(|m| format!("{path}: {m}"))?;
            tapes.push(TapeSpec {
                station: i,
                reels,
                file,
            });
        }
    }
    // Nieznany klucz to najczęściej literówka (`beb=`): ostrzeżenie na stderr, bez przerywania.
    for (k, _) in &config.values {
        let known = matches!(
            k.as_str(),
            "klucze" | "beben" | "postmortem" | "limit" | "konsola" | "rygor"
        ) || k
            .strip_prefix("tasma_")
            .is_some_and(|c| matches!(c, "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h"));
        if !known {
            eprintln!("sako: {path}: nieznany klucz „{k}” (ignoruję)");
        }
    }
    let mut limit = Limits::default();
    if let Some(v) = config.get("limit") {
        limit = limit.or(parse_limit(v).map_err(|m| format!("{path}: {m}"))?);
    }
    let postmortem = config
        .get("postmortem")
        .map(|v| {
            parse_bool(v).ok_or_else(|| {
                format!("{path}: zła wartość postmortem „{v}” (oczekiwano tak albo nie)")
            })
        })
        .transpose()?
        .unwrap_or(false);
    let console = config
        .get("konsola")
        .map(|v| Console::parse(v).ok_or_else(|| Console::bad(&format!("{path}: konsola"), v)))
        .transpose()?;
    let rigor = config
        .get("rygor")
        .map(|v| Rigor::parse_for(&format!("{path}: rygor"), v))
        .transpose()?;
    Ok(Settings {
        limit,
        keys,
        console,
        rigor,
        drum: config.get("beben").map(str::to_string),
        tapes,
        postmortem,
        ..Default::default()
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
    if argv.is_empty() {
        eprintln!("{}", help::SHORT);
        return ExitCode::from(2);
    }
    if let Some(code) = meta_option(&argv) {
        return code;
    }
    let args = match parse_args(&argv) {
        Ok(a) => a,
        Err(m) => {
            eprintln!("sako: {m}\n{}", help::SHORT);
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
    if let Some(k) = &args.keys {
        settings.keys = k.clone();
    }
    if let Err(m) = add_tapes(&mut settings, &args.tapes) {
        eprintln!("sako: {m}");
        return ExitCode::from(2);
    }
    settings.console = args.console.or(settings.console);
    settings.rigor = args.rigor.or(settings.rigor);
    settings.postmortem |= args.postmortem;
    settings.compile = args.compile;
    settings.sas = args.sas.clone();
    settings.limit = settings.limit.or(args.limit);
    let source = match std::fs::read_to_string(&args.program) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("sako: {}: {e}", args.program);
            return ExitCode::from(2);
        }
    };
    // Rygor: przed parsowaniem, na całym tekście, w każdym trybie (domyślnie `Z:KW6`).
    if let Err(m) = settings.rigor.unwrap_or_default().check(&source) {
        eprintln!("sako: {}: {m}", args.program);
        return ExitCode::from(1);
    }
    if args.check_only {
        return check_only(&args.program, &source, args.compile);
    }
    execute(
        &args.program,
        Code::Source(&source),
        &settings,
        None,
        args.data.as_deref(),
    )
}

/// `--sprawdz`: przygotowanie programu jak przed wykonaniem (kompilacja, z `--interpretuj` parsowanie
/// i budowa interpretera), bez wykonania i bez czytania danych. Błędy jak zwykle.
fn check_only(name: &str, source: &str, compile: bool) -> ExitCode {
    let syntax = |m: &str| {
        eprintln!("sako: {name}: {m}");
        ExitCode::from(1)
    };
    if compile {
        return match sako::runner::compile_source(source) {
            Ok(_) => ExitCode::SUCCESS,
            Err(f) if f.phase == Phase::Syntax => syntax(&f.error.message),
            Err(f) => report(name, &f.error, true),
        };
    }
    match sako::parser::parse_program(source) {
        Err(e) => syntax(&sako::interp::RunError::from(e).message),
        Ok(p) => match sako::interp::Interp::new(&p) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => report(name, &e, false),
        },
    }
}

/// `--pomoc [TEMAT]`, `--help`, `--wersja`: wypisuje i kończy (`Some(kod)`), gdy któraś z nich
/// występuje jako opcja (nie jako wartość innej opcji, np. nazwa pliku po `-d`).
fn meta_option(argv: &[String]) -> Option<ExitCode> {
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-d" | "--dane" | "-m" | "--maszyna" | "-b" | "--beben" | "-t" | "--tasma" | "-z"
            | "--zbuduj" | "--do-sas" | "--limit" | "--klucze" | "--konsola" | "--rygor" => {
                it.next();
            }
            "--pomoc" | "--help" => {
                let (text, known) = help::help(it.next().map(String::as_str), a == "--help");
                if known {
                    print!("{text}");
                    return Some(ExitCode::SUCCESS);
                }
                eprint!("{text}");
                return Some(ExitCode::from(2));
            }
            "--wersja" => {
                print!("{}", help::version());
                return Some(ExitCode::SUCCESS);
            }
            _ => {}
        }
    }
    None
}

/// Dodaje taśmy z opcji `-t`; opcja zastępuje wpis `tasma_x=` tej samej stacji.
fn add_tapes(settings: &mut Settings, specs: &[String]) -> Result<(), String> {
    for t in specs {
        let spec = parse_tape(t)?;
        settings.tapes.retain(|s| s.station != spec.station);
        settings.tapes.push(spec);
    }
    Ok(())
}

/// `sako -z PLIK`: kopia czystej binarki + ładunek (§8.3). Gdy sami jesteśmy takim plikiem,
/// bierzemy z siebie tylko część przed ładunkiem, więc ładunki się nie dublują.
/// Do pliku trafia to, co dałoby uruchomienie: program, dane z `-d` (zawartość), klucze,
/// postmortem oraz bęben i taśmy jako ustawienia domyślne (rozmiar/ścieżki, nie zawartość plików).
fn make_bundle(args: &Args) -> Result<(), String> {
    let out = args.build.clone().ok_or("brak PLIKU")?;
    // `-z` usuwa i zapisuje plik wyjściowy, więc nie może to być żaden z plików wejściowych.
    let machine_file = args
        .machine
        .clone()
        .or_else(|| Some("sako.ini".to_string()).filter(|p| std::path::Path::new(p).exists()));
    let inputs = std::iter::once(&args.program)
        .chain(args.data.as_ref())
        .chain(machine_file.as_ref());
    for i in inputs {
        if same_file(&out, i) {
            return Err(format!(
                "{out}: plik wyjściowy jest jednocześnie wejściowym ({i})"
            ));
        }
    }
    let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let source = read(&args.program)?;
    let mut settings = load_settings(args.machine.as_deref())?;
    // Rygor sprawdzamy przy budowaniu i nie zapisujemy go w pliku.
    args.rigor
        .or(settings.rigor)
        .unwrap_or_default()
        .check(&source)
        .map_err(|m| format!("{}: {m}", args.program))?;
    // `-z -k`: ładunek niesie kod maszynowy ZAM-41 (`SAKOEXE2`), program jest tłumaczony teraz.
    let image = if args.compile {
        let img = sako::runner::compile_source(&source)
            .map_err(|f| format!("{}: {}{}", args.program, f.error, hint(&f.error, true)))?;
        Some(img.to_bytes())
    } else {
        sako::parser::parse_program(&source).map_err(|e| format!("{}: {e}", args.program))?;
        None
    };
    if args.drum.is_some() {
        settings.drum = args.drum.clone();
    }
    if let Some(k) = &args.keys {
        settings.keys = k.clone();
    }
    add_tapes(&mut settings, &args.tapes)?;
    settings.limit = settings.limit.or(args.limit);
    if let Some(d) = &settings.drum {
        // `R:` wymaga programu, który się kompiluje; błąd (też bilansu) zgłaszamy już przy budowaniu.
        let d = drum::parse(d)?;
        if d.is_real() {
            match &image {
                Some(img) => {
                    d.words(|| Ok(sako::compile::Image::from_bytes(img)?.drum_code_words()))?;
                }
                None => {
                    d.words(|| real_code_words(&source))?;
                }
            }
        }
    }
    let payload = bundle::Payload {
        program: if image.is_some() {
            String::new()
        } else {
            source
        },
        image,
        data: args.data.as_deref().map(read).transpose()?,
        keys: settings.keys,
        drum: settings.drum.unwrap_or_default(),
        tapes: settings.tapes.iter().map(TapeSpec::to_text).collect(),
        postmortem: settings.postmortem || args.postmortem,
        limit: settings.limit.to_text(),
        console: args
            .console
            .or(settings.console)
            .map(|m| m.name().to_string()),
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

/// Czy dwie ścieżki wskazują ten sam plik (po `canonicalize`; nieistniejący plik to nie to samo).
fn same_file(a: &str, b: &str) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

/// Uruchomienie osadzonego programu. Argumenty (§8.3) nadpisują ustawienia domyślne:
/// `-d PLIK` (dane zamiast osadzonych), `-b N[:PLIK]`, `-t S[:N]:PLIK`, `--limit`, `--klucze`, `--postmortem`.
/// Ustawienia z ładunku pliku wykonywalnego; uszkodzony ładunek to błąd, nie ciche domyślne.
fn settings_from_payload(p: &bundle::Payload) -> Result<Settings, String> {
    Ok(Settings {
        keys: p.keys.clone(),
        drum: Some(p.drum.clone()).filter(|d| !d.is_empty()),
        tapes: p
            .tapes
            .iter()
            .map(|t| parse_tape(t))
            .collect::<Result<_, _>>()?,
        postmortem: p.postmortem,
        console: p
            .console
            .as_deref()
            .map(|c| Console::parse(c).ok_or_else(|| Console::bad("tryb konsoli w ładunku", c)))
            .transpose()?,
        limit: p
            .limit
            .as_deref()
            .map(parse_limit)
            .transpose()?
            .unwrap_or_default(),
        ..Default::default()
    })
}

fn run_bundled(p: bundle::Payload, _argv: &[String]) -> ExitCode {
    let settings = match settings_from_payload(&p) {
        Ok(s) => s,
        Err(m) => {
            eprintln!("sako: ładunek pliku jest uszkodzony: {m}");
            return ExitCode::from(2);
        }
    };
    // 1.0: plik zbudowany przez `-z` działa jak `sako kod.sako` z wbudowaną konfiguracją
    // i ignoruje argumenty wiersza poleceń (docelowo `-z` poda listę przyjmowanych opcji).
    // `SAKOEXE2`: gotowy obraz, bez parsowania i analizy.
    let image = match p.image.as_deref().map(sako::compile::Image::from_bytes) {
        Some(Ok(i)) => Some(i),
        Some(Err(m)) => {
            eprintln!("sako: ładunek pliku jest uszkodzony: {m}");
            return ExitCode::from(2);
        }
        None => None,
    };
    let code = match &image {
        Some(i) => Code::Image(i),
        None => Code::Source(&p.program),
    };
    execute("program", code, &settings, p.data.as_deref(), None)
}

/// Limit czasu mierzony tu, w gospodarzu (rdzeń nie używa `Instant`, bo WASM go nie ma);
/// licznik rusza przy wywołaniu, a czas z `pause` (czekanie na wejście i blokady) jest odejmowany.
/// Odczyt ze standardowego wejścia przesuwa początek (`start`) i zeruje `pause`.
/// `0` = bez limitu, brak = domyślne [`DEFAULT_MILLIS`].
fn time_abort(
    millis: Option<u64>,
    pause: Pause,
    start: &Start,
) -> Option<sako::interp::AbortCheck> {
    let millis = millis.unwrap_or(DEFAULT_MILLIS);
    if millis == 0 {
        return None;
    }
    start.set(Some(std::time::Instant::now()));
    let start = start.clone();
    let limit = std::time::Duration::from_millis(millis);
    Some(sako::interp::AbortCheck(std::rc::Rc::new(move || {
        let from = start.get()?;
        (from.elapsed().saturating_sub(pause.get()) >= limit)
            .then(|| format!("przekroczono limit czasu {} s", fmt_millis_s(millis)))
    })))
}

/// Czas w sekundach do komunikatu (`2`, `0.5`).
fn fmt_millis_s(ms: u64) -> String {
    (ms as f64 / 1000.0).to_string()
}

/// Obraz programu do wyliczenia obszaru danych bębna `R:` (sama kompilacja, bez wykonania).
fn real_image(source: &str) -> Result<sako::compile::Image, String> {
    sako::runner::compile_source(source).map_err(|f| match f.phase {
        Phase::Syntax => f.error.message,
        _ => format!(
            "bęben R: wymaga programu, który się kompiluje: {}",
            f.error.message
        ),
    })
}

fn real_code_words(source: &str) -> Result<usize, String> {
    real_image(source).map(|i| i.drum_code_words())
}

/// Co wykonać: tekst programu (interpreter albo kompilacja przy starcie) albo gotowy obraz ZAM-41.
enum Code<'a> {
    Source(&'a str),
    Image(&'a sako::compile::Image),
}

/// Wspólne wykonanie programu (CLI i plik z osadzonym programem).
/// Dane: z programu (po `DANE`), potem plik `data_file` (nadpisuje osadzone), potem `embedded_data`, na końcu stdin (§4.5).
fn execute(
    name: &str,
    code: Code<'_>,
    settings: &Settings,
    embedded_data: Option<&str>,
    data_file: Option<&str>,
) -> ExitCode {
    if let (Some(path), Code::Source(source)) = (&settings.sas, &code) {
        match sako::runner::listing_source(source) {
            Ok(listing) => {
                if let Err(e) = std::fs::write(path, &listing) {
                    eprintln!("sako: {path}: {e}");
                    return ExitCode::from(2);
                }
            }
            Err(f) if f.phase == Phase::Syntax => {
                eprintln!("sako: {name}: {}", f.error.message);
                return ExitCode::from(1);
            }
            Err(f) => return report(name, &f.error, settings.compile),
        }
    }
    let drum_spec = match settings.drum.as_deref().map(drum::parse) {
        Some(Ok(d)) => Some(d),
        Some(Err(m)) => {
            eprintln!("sako: {m}");
            return ExitCode::from(2);
        }
        None => None,
    };
    // `R:`: obszar danych = pojemność − system − program wynikowy; program liczy kompilator
    // (bez wykonania). Skompilowany obraz służy potem do uruchomienia w trybie kompilacji.
    let mut compiled_image = None;
    let mut code_words = 0;
    let mut drum_words = None;
    if let Some(d) = &drum_spec {
        let words = d.words(|| {
            code_words = match &code {
                Code::Image(i) => i.drum_code_words(),
                Code::Source(src) => {
                    let img = real_image(src)?;
                    let n = img.drum_code_words();
                    compiled_image = Some(img);
                    n
                }
            };
            Ok(code_words)
        });
        match words {
            Ok(w) => drum_words = Some(w),
            Err(m) => {
                eprintln!("sako: {m}");
                return ExitCode::from(2);
            }
        }
    }
    let code = match (&compiled_image, code) {
        (Some(img), Code::Source(_)) if settings.compile => Code::Image(img),
        (_, code) => code,
    };
    let wait = settings.limit.wait();
    let pause = Pause::default();
    // Kolejność blokad stała: bęben, potem stacje A–H (unikanie zakleszczeń) [§4.5].
    // Plik krótszy niż N jest dopełniany zerami; nieistniejący = bęben pusty.
    let mut run = RunSettings {
        max_steps: Some(match settings.limit.steps {
            None | Some(0) => u64::MAX,
            Some(n) => n,
        }),
        postmortem: settings.postmortem,
        compiled: settings.compile,
        // Czołówka `KLUCZE` ma pierwszeństwo przed plikiem konfiguracji (§4.5).
        keys: settings.keys.clone(),
        // Proces kończy się zaraz po przebiegu: nie zwalniaj AST i interpretera.
        leak_at_exit: true,
        ..Default::default()
    };
    let mut drum_file = None;
    if let Some(d) = &drum_spec {
        let dwords = drum_words.unwrap_or_default();
        run.drum_words = Some(dwords);
        if let Some(f) = &d.file {
            match files::open_locked(f, wait) {
                Ok((h, bytes)) => {
                    // Pełny bęben (dopełniony zerami lub obcięty), do porównania po wykonaniu.
                    let mut words = drum_from_bytes(&bytes);
                    if d.is_real() && words.len() > dwords {
                        h.unlock();
                        eprintln!(
                            "sako: {f}: {}",
                            d.file_error(code_words, dwords, words.len())
                        );
                        return ExitCode::from(2);
                    }
                    words.resize(dwords, 0);
                    drum_file = Some((h, bytes, words.clone()));
                    run.drum_contents = Some(words);
                }
                Err(m) => {
                    eprintln!("sako: {m}");
                    return ExitCode::from(2);
                }
            }
        }
    }
    // Zegar limitu czasu rusza dopiero po założeniu bębna (oczekiwanie na blokadę się nie liczy).
    let start = Start::default();
    let step_reset = sako::interp::StepReset::default();
    run.step_reset = Some(step_reset.clone());
    // Błąd urządzenia (znak spoza KW6 na wejściu albo wyjściu) zatrzymuje program przy najbliższym
    // sprawdzeniu `AbortCheck`, obok limitu czasu.
    let fault = Fault::default();
    let timeout = time_abort(settings.limit.millis, pause.clone(), &start);
    let fault_check = fault.clone();
    run.abort = Some(sako::interp::AbortCheck(std::rc::Rc::new(move || {
        fault_check
            .borrow()
            .clone()
            .or_else(|| timeout.as_ref().and_then(|c| (c.0)()))
    })));
    let console = settings.console.unwrap_or_default();
    let reels: Option<Box<dyn sako::interp::ReelStore>> = if settings.tapes.is_empty() {
        None
    } else {
        Some(Box::new(files::FileReelStore::new(
            &settings.tapes,
            wait,
            pause.clone(),
        )))
    };

    let input_error: InputError = Default::default();
    // Dane z programu (po `DANE`) runner bierze sam; to wejście powstaje tylko bez nich.
    let open_input = || -> Result<Box<dyn Input>, String> {
        let (name, inner): (&str, Box<dyn Input>) =
            if let (Some(d), None) = (embedded_data, data_file) {
                (
                    "dane z pliku wykonywalnego",
                    Box::new(StringInput::new(d.trim_start_matches('\u{feff}'))),
                )
            } else if let Some(p) = data_file {
                let f = std::fs::File::open(p).map_err(|e| format!("{p}: {e}"))?;
                (
                    p,
                    Box::new(ReaderInput::new(
                        std::io::BufReader::new(f),
                        p,
                        input_error.clone(),
                        pause.clone(),
                    )),
                )
            } else {
                // Odczyt z terminala to interakcja z użytkownikiem: zeruje limity S i K (potok nie).
                let mut input = ReaderInput::new(
                    std::io::BufReader::new(std::io::stdin()),
                    "stdin",
                    input_error.clone(),
                    pause.clone(),
                );
                input.terminal = std::io::IsTerminal::is_terminal(&std::io::stdin());
                input.restart = Some((start.clone(), step_reset.clone()));
                ("stdin", Box::new(input))
            };
        Ok(Box::new(CheckedInput {
            inner,
            console,
            name: name.to_string(),
            line_no: 0,
            fault: fault.clone(),
        }))
    };

    let mut out = ConsoleOutput {
        inner: StdoutOutput,
        console,
        fault: fault.clone(),
        buf: String::new(),
    };
    let outcome = match code {
        Code::Source(source) => run_program(source, &run, open_input, &mut out, reels),
        Code::Image(image) => sako::runner::run_image(image, &run, open_input, &mut out, reels),
    };
    let _ = std::io::stdout().flush();
    if let Err(f) = &outcome.result {
        match f.phase {
            Phase::Call => {
                eprintln!("sako: {}", f.error.message);
                return ExitCode::from(2);
            }
            Phase::Syntax => {
                eprintln!("sako: {name}: {}", f.error.message);
                return ExitCode::from(1);
            }
            Phase::Translation => return report(name, &f.error, settings.compile),
            Phase::Execution => {}
        }
    }
    // Bęben trwały: na końcu zapis pierwszych N słów (reszta pliku ponad N słów zostaje
    // nietknięta [§4.5]), tylko gdy bęben się zmienił. Zapis także po błędzie wykonania.
    // Błąd jednego pliku nie przerywa zapisu pozostałych; wypisujemy wszystkie błędy.
    let mut write_errors = Vec::new();
    if let (Some((h, mut bytes, initial)), Some(drum)) = (drum_file, &outcome.drum) {
        if drum == &initial {
            h.unlock();
        } else {
            let new = drum_to_bytes(drum);
            if bytes.len() < new.len() {
                bytes.resize(new.len(), 0);
            }
            bytes[..new.len()].copy_from_slice(&new);
            if let Err(m) = h.write_unlock(&bytes) {
                write_errors.push(m);
            }
        }
    }
    // Taśmy: zapis zmienionych i zwolnienie szpul założonych na stacjach.
    write_errors.extend(outcome.release_errors);
    for m in &write_errors {
        eprintln!("sako: {m}");
    }
    // Błędy miękkie (`BC`, `XZ`, `UW`…): program liczył dalej, ale ślad zostaje na stderr w stylu
    // komunikatu systemu: 64 gwiazdki i kod [10 §3.2, docs/interpreter.md §5.2].
    for s in &outcome.soft_errors {
        eprintln!("{} {} (wiersz {})", "*".repeat(64), s.code, s.line);
    }
    let input_failed = input_error.borrow().clone();
    if let Some(m) = &input_failed {
        eprintln!("sako: {m}");
    }
    // Błąd danych wyprzedza `BK`, który jest tylko jego skutkiem (udawany koniec danych).
    if input_failed.is_some() || (!write_errors.is_empty() && outcome.result.is_ok()) {
        return ExitCode::from(2);
    }
    // Błąd urządzenia zatrzymał program (wtórny błąd z `AbortCheck` albo „koniec danych” pomijamy).
    if let Some(m) = fault.borrow().as_ref() {
        eprintln!("sako: {m}");
        return ExitCode::from(1);
    }
    match outcome.result {
        Ok(_) => ExitCode::SUCCESS,
        // Błąd wykonania: bez podpowiedzi o `--interpretuj` (ta dotyczy tylko odmowy kompilatora;
        // nieobsługiwane w czasie wykonania, np. wejście wstawki SAS do SO, interpreter zgłasza tak samo).
        Err(f) => report(name, &f.error, false),
    }
}

/// Podpowiedź po odmowie kompilatora (przy translacji): program za duży dla pamięci ZAM-41
/// (błąd translacji 99) albo nieobsługiwane (docs/kompilator.md §12).
fn hint(e: &sako::interp::RunError, compiled: bool) -> &'static str {
    if compiled && (e.kind == ErrorKind::Unsupported || e.translator_code == Some(99)) {
        "\nEksperymentalnie można spróbować wykonać program interpreterem: --interpretuj."
    } else {
        ""
    }
}

fn report(file: &str, e: &sako::interp::RunError, compiled: bool) -> ExitCode {
    eprintln!("sako: {file}: {e}{}", hint(e, compiled));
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
        let d = parse_args(&a(&["p.sako"])).unwrap();
        assert!(d.compile && d.sas.is_none());
        let k = parse_args(&a(&["-k", "p.sako"])).unwrap();
        assert!(k.compile && k.sas.is_none());
        let i = parse_args(&a(&["--interpretuj", "p.sako"])).unwrap();
        assert!(!i.compile);
        assert!(parse_args(&a(&["--interpretuj", "--do-sas", "l.sas", "p.sako"])).is_err());
        assert!(parse_args(&a(&["--interpretuj", "-k", "p.sako"])).is_err());
        assert!(parse_args(&a(&["-h", "p.sako"])).is_err());
        let s = parse_args(&a(&["--do-sas", "l.sas", "p.sako"])).unwrap();
        assert!(s.compile && s.sas.as_deref() == Some("l.sas"));
        assert!(parse_args(&a(&["--do-sas"])).is_err());
    }

    // docs/interpreter.md §4.5: `S:PLIK` (jedna szpula) i `S:N:PLIK` (szpule 0..=N).
    #[test]
    fn tape_spec() {
        let t = |st, reels, f: &str| {
            Ok(TapeSpec {
                station: st,
                reels,
                file: f.to_string(),
            })
        };
        assert_eq!(parse_tape("A:t.bin"), t(0, None, "t.bin"));
        assert_eq!(parse_tape("h:x"), t(7, None, "x"));
        assert_eq!(parse_tape("3:x"), t(3, None, "x"));
        assert_eq!(parse_tape("A:C:\\t.bin"), t(0, None, "C:\\t.bin"));
        assert_eq!(parse_tape("A:2:C:/t.bin"), t(0, Some(2), "C:/t.bin"));
        assert_eq!(parse_tape("A:3:t.bin"), t(0, Some(3), "t.bin"));
        assert_eq!(parse_tape("A:0:t.bin"), t(0, Some(0), "t.bin"));
        assert_eq!(parse_tape("B:99:x"), t(1, Some(99), "x"));
        assert!(parse_tape("I:x").is_err() && parse_tape("8:x").is_err());
        assert!(parse_tape("A").is_err() && parse_tape("A:").is_err());
        for bad in ["A:-1:x", "A:100:x", "A:abc:x", "A::x", "A:3:"] {
            assert!(parse_tape(bad).is_err(), "{bad}");
        }
        let r = parse_args(&a(&["-t", "B:2:b.bin", "p.sako"])).unwrap();
        assert_eq!(r.tapes, ["B:2:b.bin"]);
        let r = parse_args(&a(&["-t", "A:p.tape,B:2:q.tape", "-t", "C:r", "p.sako"])).unwrap();
        assert_eq!(r.tapes, ["A:p.tape", "B:2:q.tape", "C:r"]);
        let r = parse_args(&a(&["-t", "A:a,b.c", "p.sako"])).unwrap();
        assert_eq!(r.tapes, ["A:a,b.c"]);
        assert!(parse_args(&a(&["--czekaj", "1", "p.sako"])).is_err());
        assert!(parse_args(&a(&["--sas", "l", "p.sako"])).is_err());
        assert!(parse_args(&a(&["-t", "B:100:b.bin", "p.sako"])).is_err());
        let spec = parse_tape("C:3:x.y").unwrap();
        assert_eq!(parse_tape(&spec.to_text()), Ok(spec));
    }

    #[test]
    fn reel_file_names() {
        assert_eq!(numbered_name("plik_a.xxx", 3), "plik_a.3.xxx");
        assert_eq!(numbered_name("a.tar.gz", 2), "a.tar.2.gz");
        assert_eq!(numbered_name("plik", 1), "plik.1");
        assert_eq!(numbered_name("kat.d/plik", 2), "kat.d/plik.2");
        assert_eq!(numbered_name("kat.d/plik.bin", 2), "kat.d/plik.2.bin");
        assert_eq!(numbered_name(".ukryty", 2), ".ukryty.2");
        let one = parse_tape("A:plik.xxx").unwrap();
        // przecinek w nazwie pliku vs. przecinek przed nową stacją
        assert_eq!(split_tapes("A:a,b.c"), ["A:a,b.c"]);
        assert_eq!(
            split_tapes("A:p.tape,B:2:q.tape"),
            ["A:p.tape", "B:2:q.tape"]
        );
        assert_eq!(split_tapes("A:1:a,b.tape,3:c"), ["A:1:a,b.tape", "3:c"]);
        assert_eq!(parse_tape("A:1:a,b.tape").unwrap().file, "a,b.tape");
        assert_eq!((one.reel_count(), one.reel_path(0)), (1, "plik.xxx".into()));
        let set = parse_tape("A:3:plik.xxx").unwrap();
        assert_eq!(
            (set.reel_count(), set.reel_path(0)),
            (4, "plik.0.xxx".into())
        );
        assert_eq!(set.reel_path(3), "plik.3.xxx");
        let zero = parse_tape("A:0:plik.xxx").unwrap();
        assert_eq!(
            (zero.reel_count(), zero.reel_path(0)),
            (1, "plik.0.xxx".into())
        );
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

#[cfg(test)]
mod limit_tests {
    use super::*;

    fn lim(s: Option<u64>, k: Option<u64>, c: Option<u64>) -> Limits {
        Limits {
            millis: s,
            steps: k,
            wait: c,
        }
    }

    #[test]
    fn parse_limit_forms() {
        assert_eq!(parse_limit("S:2"), Ok(lim(Some(2000), None, None)));
        assert_eq!(parse_limit("s:500m"), Ok(lim(Some(500), None, None)));
        assert_eq!(parse_limit("K:20k"), Ok(lim(None, Some(20_000), None)));
        assert_eq!(parse_limit("K:3M"), Ok(lim(None, Some(3_000_000), None)));
        assert_eq!(parse_limit("K:1234"), Ok(lim(None, Some(1234), None)));
        assert_eq!(
            parse_limit("S:2, K:20k,C:200m"),
            Ok(lim(Some(2000), Some(20_000), Some(200)))
        );
        assert_eq!(
            parse_limit("S:0,K:0,C:0"),
            Ok(lim(Some(0), Some(0), Some(0)))
        );
        for bad in [
            "",
            "2",
            "K:",
            "K:k",
            "K:1.5k",
            "S:0.5",
            "S:1,5",
            "S:inf",
            "S:-1",
            "S:m",
            "C:0.5",
            "Q:1",
            "K:99999999999999999999M",
        ] {
            let e = parse_limit(bad).unwrap_err();
            assert!(e.contains("zły limit"), "{bad}: {e}");
        }
        assert!(parse_limit("S:0.5").unwrap_err().contains("S:500m"));
    }

    #[test]
    fn limit_syntax_strict() {
        // K:3m jak K:3M; goła liczba i powtórzony rodzaj to jasny błąd
        assert_eq!(parse_limit("K:3m"), Ok(lim(None, Some(3_000_000), None)));
        for bad in ["5", "0", "S:1,S:2", "K:1,K:2k", "C:1,C:2"] {
            let e = parse_limit(bad).unwrap_err();
            assert!(e.contains("zły limit"), "{bad}: {e}");
        }
        assert!(parse_limit("5").unwrap_err().contains("goła liczba"));
        assert!(parse_limit("K:1,K:2").unwrap_err().contains("dwa razy"));
    }

    #[test]
    fn bad_payload_limit_is_error() {
        let mut p = bundle::Payload {
            limit: Some("1000".into()),
            ..Default::default()
        };
        assert!(settings_from_payload(&p).is_err());
        p.limit = Some("S:2,K:20k,C:1".into());
        assert!(settings_from_payload(&p).is_ok());
    }

    #[test]
    fn limit_text_roundtrip() {
        let l = lim(Some(2500), Some(20_000), Some(3000));
        assert_eq!(l.to_text().as_deref(), Some("S:2500m,K:20000,C:3"));
        assert_eq!(parse_limit("S:2500m,K:20000,C:3"), Ok(l));
        assert_eq!(Limits::default().to_text(), None);
    }
}
