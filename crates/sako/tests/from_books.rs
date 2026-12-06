//! Harness książkowy (docs/interpreter.md §7.2): każdy przypadek z `tests/from-books/**/*.sako.md`
//! jest parsowany, uruchamiany z sekcją Dane i porównywany z Wynik albo Błąd.
//!
//! Klasy: PASS, FAIL, UNSUPPORTED (interpreter nie umie: bęben, taśmy, translacja warunkowa…), PARSE-ERROR
//! (parser odrzuca program, a test nie oczekiwał błędu), SKIP (`pomiń:` lub dialekt ZAM-2).
//! Test przechodzi, gdy zbiór FAIL jest równy [`KNOWN_FAIL`] (wpis, który już przechodzi, trzeba
//! usunąć), zbiór PARSE-ERROR równy [`KNOWN_PARSE_ERROR`], a liczności klas równe
//! [`EXPECTED_COUNTS`]. Dzięki temu każda zmiana klasy przypadku (np. PASS -> UNSUPPORTED) jest
//! widoczna: po świadomej zmianie (nowy kamień milowy) aktualizujemy liczby w jednym miejscu.
//! Wybrałem dokładne liczności zamiast listy KNOWN_UNSUPPORTED: lista ~100 wpisów rosłaby
//! i malała z każdym kamieniem milowym, a liczba i tak zmusza do obejrzenia zmiany (wypisy
//! `--nocapture`). PARSE-ERROR to z natury błędy do naprawy, więc ich lista jest krótka i jawna.
//! Podsumowanie na stderr (`cargo test -- --nocapture`).
//!
//! Wydruki maszynowe JL (docs/interpreter.md §7.1 p. 4): `## Wynik` zaczyna się nagłówkiem systemu
//! (`ZAM 41 - SO …`, `SUPERVISOR = …`), po wydruku programu następuje wiersz `====…`, a za nim
//! przyczyna zakończenia, słownik etykiet i POST MORTEM. Rozpoznajemy je po wierszu z `ZAM 41 - SO`
//! ([`program_slice`]) i porównujemy tylko wycinek między wierszem `SUPERVISOR` a pierwszym `====`.
//! Reguła brzegów: puste wiersze na początku i końcu wycinka (oraz wydruku interpretera) pomijamy
//! po obu stronach, bo system drukuje je inaczej niż program (np. wiersz po nagłówku, wiersze
//! przed `====`). Wnętrze porównujemy zwykłym trybem pliku. Litery: drukarka maszyny ma tylko
//! wielkie (KW6) i bez polskich znaków, więc wycinek porównujemy bez rozróżniania wielkości liter
//! i ogonków. Z wydruku
//! programu usuwamy też znak `STRONA` (`\x0c`), którego wydruk maszynowy nie pokazuje. Z wycinka
//! wyłączamy wydruk systemowy: wiersz tytułu (`TYTUL`) i blok `OPIS ROZDZIALU … WYMAGANY BEBEN`.
//!
//! Błędy: dla `G:nn` porównujemy numer translatora (`ParseError::translator_code`); `H:XX` to
//! kod błędu wykonania; opis słowny wymaga tylko, by błąd wystąpił. Przy UNSUPPORTED w połowie
//! programu dotychczasowy wydruk musi być prefiksem oczekiwanego.

use sako::hcode::HCode;
use sako::interp::{ErrorKind, Interp, StringInput};
use sako::parser::parse_program;
use sako_testfile::{Compare, Dialect, ErrorSpec, Expect};
use std::path::{Path, PathBuf};

/// Znane niepowodzenia: (ścieżka względem `tests/from-books`, numer przypadku, powód).
const KNOWN_FAIL: &[(&str, u32, &str)] = &[
    (
        "drukuj/g-calkowite.sako.md",
        8,
        "oczekiwany „błąd” to tylko wskaźnik nadmiaru (nie ma kodu H); sprawdza go test jednostkowy overflow_sets_flag",
    ),
    (
        "programy/g-123-tekst-przyklad.sako.md",
        1,
        "PO 4.4 / 07 §9 p. 3: druk G 124 bez spacji znaku przed 123, wbrew regule i G 121 (` 1234`)",
    ),
    (
        "drukuj/jl-formaty.sako.md",
        3,
        "rysunek JL 97 (`51.257 E - 01`): bez plusa i z wykładnikiem `-01`; reguła G 116: `+51.257E-1␣` (cyfry mantysy zgodne); 07 §2.9",
    ),
    (
        "drukuj/sb-formaty.sako.md",
        3,
        "SB 38 wymaga błędu dla `DRUKUJ (3.0)` przy zmiennej całkowitej, a 07 §2.1 (G 114: `(3,2) : 7` → `+7.00`) sprowadza całkowite do ułamkowego; przyjęto G",
    ),
    (
        "programy/sb-039-teksty-i-druk.sako.md",
        1,
        "oczekiwany wydruk SB 42 ma `+127` przed całkowitą (07 §2.9: G i JL dają spację), `N=` bez spacji i znaczniki `|`; liczby ułamkowe (`+6.000`, `+0.32100`) zgodne",
    ),
    (
        "drukuj/jl-oktalnie.sako.md",
        1,
        "cyfry zgodne; rysunek JL 96 rozsuwa pola i podpisuje je klamrami (ilustracja), a G 138 / 07 §4.6: kolejne wydruki oktalne bez odstępu",
    ),
    (
        "programy/g-127-drukuj-wiersz-120.sako.md",
        1,
        "błąd druku G 127: `A (=I) = 48` to kod cyfry `0` (KW6 48), nie `1` (49); interpreter drukuje 120 zer i NL (07 §3.6, PO 9); układ wydruku (pusty wiersz od `LINIA`) zgodny",
    ),
    (
        "wyrazenia/g-przypisanie.sako.md",
        3,
        "oczekiwany „błąd” to nadmiar stałoprzecinkowy 10^8 (03 §11.3 T29), nie błąd translacji ani wykonania; jak g-calkowite #8",
    ),
    (
        "programy/jl-139-przyklad09.sako.md",
        1,
        "wydruk JL 125: pierwsza liczba `+5913215.11047[?]` ma niepewny odczyt (plik testu: post mortem daje `5.915E+6[?]`, a zaokrąglenie 5.913E+6); interpreter `+5913213.11100`; program liczy `EXP`/`LN`/`PWK`, a 10 §7.3 każe tolerować ostatnie cyfry funkcji elementarnych; pozostałe liczby zgodne",
    ),
    (
        "programy/jl-151-przyklad12.sako.md",
        1,
        "sumowanie ułamkowe 100 kroków: maszyna `+4441446.32395` i `+2557365.58507`, interpreter `.32420` i `.58520` (rozbieżność ok. 5e-11 względnie); obcięcie zamiast zaokrąglenia (PO 1.1) daje `.32380`, więc żadna z polityk nie zgadza się z wydrukiem; część całkowita zgodna; przebieg programu (K=101, XR2=5.04) zgodny z post mortem; najbliżej wydruku jest obcinanie w dodawaniu i zaokrąglanie w mnożeniu (ślad w PO 1.1)",
    ),
    (
        "programy/jl-155-przyklad13.sako.md",
        1,
        "błędy odczytu wydruku JL 156: `12.30 04.56` zamiast `12.30.04.56` i `43.57.61.0[?]`; reszta wydruku programu (oktalne, `+3.600`, tabela) zgodna z interpreterem",
    ),
    (
        "podprogramy/g-beben.sako.md",
        4,
        "druk G 155 ma literę `O` zamiast cyfry 0 w `OD O` (plik testu: `[?]`); `O` to zmienna ułamkowa, więc adres bębnowy jest błędny; poprawny odczyt sprawdza test jednostkowy drum_t1_addresses",
    ),
    (
        "programy/sb-085-beben-bloki.sako.md",
        1,
        "plik testu: dane to szkic (`itd.`, 16 liczb), a program czyta pięć bloków po 200; pętla `K=0(400)1600` kończy się błędem BK; ten sam schemat sprawdza test jednostkowy drum_t5_blocks_between_chapters",
    ),
    (
        "podprogramy/g-rozdzialy.sako.md",
        4,
        "plik testu: fragment G 218 bez zdań z etykietami 1A, 1C, 1D (`SKOCZ WEDLUG I : 1A, 1C, 1D`), więc translacja odrzuca brak etykiet; mechanizm przekazania `I` przez `BLOK (0)` sprawdza test jednostkowy t13_simple_variable_through_block_zero",
    ),
    (
        "podprogramy/sb-rozdzialy-beben.sako.md",
        1,
        "plik testu: fragment SB 82 `KONIEC:1` bez rozdziału 1; start w nieistniejącym rozdziale to błąd RN (G 219, 389); poprawny przypadek: test jednostkowy t14_first_executed_chapter",
    ),
];

/// Znane PARSE-ERROR (program z książki, którego parser nie przyjmuje, choć test nie oczekuje błędu).
const KNOWN_PARSE_ERROR: &[&str] = &[
    "programy/g-130-czytaj-abc.sako.md#1",
    "programy/jl-016-przyklad-b.sako.md#1",
    "programy/jl-119-przyklad04.sako.md#1",
    "programy/sb-015-wyrazenie-arytmetyczne.sako.md#1",
    "programy/sb-024-sinus-hiperboliczny.sako.md#1",
    // druk SB 29: w `DLUGOSC () = PWK ((X-U)*2 + (Y-V)* 2` brak nawiasu zamykającego (uwaga w pliku testu);
    // wcześniej UNSUPPORTED, bo `F( ) = …` nie było jeszcze parsowane (błąd 39 przy parsowaniu)
    "programy/sb-029-obwod-trojkata.sako.md#1",
    "programy/sb-070-silnia.sako.md#1",
    "programy/sb-079-calka.sako.md#1",
    "sterowanie/jl-skocz-wedlug.sako.md#1",
    "tekst/jl-spacja-linia.sako.md#1",
];

/// Oczekiwane liczności klas: (PASS, FAIL, UNSUPPORTED, PARSE-ERROR, SKIP).
const EXPECTED_COUNTS: [usize; 5] = [127, 15, 0, 10, 0];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Class {
    Pass,
    Fail,
    Unsupported,
    ParseError,
    Skip,
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.to_string_lossy().ends_with(".sako.md") {
            out.push(p);
        }
    }
}

/// Czy `actual` (urwany w połowie programu) jest prefiksem `expected` (wiersze pełne zgodnie
/// z trybem porównania, ostatni niepełny wiersz jako prefiks).
fn is_output_prefix(expected: &str, actual: &str, mode: Compare) -> Result<(), String> {
    let a: Vec<&str> = actual.split('\n').collect();
    let e: Vec<&str> = expected.split('\n').collect();
    let full = a.len() - 1;
    if e.len() < a.len() {
        return Err(format!("wydruk dłuższy niż oczekiwany: {actual:?}"));
    }
    if let Err(m) = sako_testfile::outputs_match(&e[..full].join("\n"), &a[..full].join("\n"), mode)
    {
        return Err(m.to_string());
    }
    let squeeze = |t: &str| -> String {
        match mode {
            Compare::LooseSpaces => t.split_whitespace().collect(),
            _ => t.to_string(),
        }
    };
    if squeeze(e[full]).starts_with(&squeeze(a[full])) {
        Ok(())
    } else {
        Err(format!(
            "wiersz {}: oczekiwano \"{}\", jest \"{}\"",
            full + 1,
            e[full],
            a[full]
        ))
    }
}

/// Dla wydruku maszynowego JL (wiersz z `ZAM 41 - SO`) zwraca sam wydruk programu: wiersze między
/// `SUPERVISOR = …` a pierwszym wierszem `====`, bez wydruku systemowego, który ten odcinek też
/// zawiera: wiersza tytułu (`TYTUL`, pierwszy niepusty wiersz po nagłówku, 10 §1.3) i bloku
/// `OPIS ROZDZIALU` (od wiersza `OPIS … ROZDZIALU:` do `WYMAGANY BEBEN`, zdanie `OPISZ PROGRAM`).
/// Inne wydruki: `None`.
fn program_slice(expected: &str) -> Option<String> {
    let lines: Vec<&str> = expected.split('\n').collect();
    if !lines.iter().any(|l| l.contains("ZAM 41 - SO")) {
        return None;
    }
    let start = lines
        .iter()
        .position(|l| l.trim_start().starts_with("SUPERVISOR"))
        .map_or(0, |i| i + 1);
    let end = lines
        .iter()
        .skip(start)
        .position(|l| l.trim_start().starts_with("===="))
        .map_or(lines.len(), |i| i + start);
    let mut v: Vec<&str> = lines[start..end].to_vec();
    if let Some(i) = v.iter().position(|l| !l.trim().is_empty()) {
        v.remove(i);
    }
    if let Some(i) = v
        .iter()
        .position(|l| l.trim_start().starts_with("OPIS") && l.contains("ROZDZIALU:"))
    {
        let j = v
            .iter()
            .skip(i)
            .position(|l| l.trim_start().starts_with("WYMAGANY BEBEN"))
            .map_or(v.len(), |k| i + k + 1);
        v.drain(i..j);
    }
    Some(v.join("\n"))
}

/// Usuwa puste wiersze na brzegach i sprowadza do wielkich liter (reguła w nagłówku pliku).
fn trim_edges_upper(t: &str) -> String {
    t.replace('\x0c', "")
        .split('\n')
        .filter(|l| !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
        .to_uppercase()
        .chars()
        .map(|c| match c {
            'Ą' => 'A',
            'Ć' => 'C',
            'Ę' => 'E',
            'Ł' => 'L',
            'Ń' => 'N',
            'Ó' => 'O',
            'Ś' => 'S',
            'Ź' | 'Ż' => 'Z',
            c => c,
        })
        .collect()
}

/// Wynik jednego przypadku: klasa i opis (pierwsza różnica / powód).
fn run_case(case: &sako_testfile::Case, mode: Compare) -> (Class, String) {
    let prog = match parse_program(&case.kod) {
        Ok(p) => p,
        Err(e) => {
            return match &case.expect {
                Expect::Error(ErrorSpec::Translation(n)) => {
                    if e.translator_code() == Some(*n) {
                        (Class::Pass, String::new())
                    } else {
                        (
                            Class::Fail,
                            format!(
                                "oczekiwano błędu G:{n}, jest {e} (numer {:?})",
                                e.translator_code()
                            ),
                        )
                    }
                }
                // Opis słowny: wystarczy, że translacja odrzuca program.
                Expect::Error(ErrorSpec::Described(_)) => (Class::Pass, "błąd translacji".into()),
                Expect::Error(ErrorSpec::Runtime(c)) => (
                    Class::Fail,
                    format!("oczekiwano błędu wykonania H:{c}, jest błąd translacji: {e}"),
                ),
                _ => (Class::ParseError, e.to_string()),
            };
        }
    };
    let mut out = String::new();
    // Analiza statyczna (`Interp::new`) to faza translacji: numer G w `RunError::translator_code`.
    let mut it = match Interp::new(&prog) {
        Ok(it) => it,
        Err(e) if e.kind == ErrorKind::Unsupported => return (Class::Unsupported, e.to_string()),
        Err(e) => {
            return match &case.expect {
                Expect::Error(ErrorSpec::Translation(n)) if e.translator_code != Some(*n) => (
                    Class::Fail,
                    format!(
                        "oczekiwano błędu G:{n}, jest {e} (numer {:?})",
                        e.translator_code
                    ),
                ),
                Expect::Error(ErrorSpec::Translation(_) | ErrorSpec::Described(_)) => {
                    (Class::Pass, String::new())
                }
                _ => (Class::Fail, e.to_string()),
            }
        }
    };
    let mut input = StringInput::new(case.dane.as_deref().unwrap_or(""));
    let res = it.run(&mut input, &mut out);
    match (&case.expect, res) {
        (exp, Err(e)) if e.kind == ErrorKind::Unsupported => {
            if let Expect::Output(exp) = exp {
                let (e2, o2) = match program_slice(exp) {
                    Some(sl) => (trim_edges_upper(&sl), trim_edges_upper(&out)),
                    None => (exp.clone(), out.clone()),
                };
                if let Err(m) = is_output_prefix(&e2, &o2, mode) {
                    return (
                        Class::Fail,
                        format!("UNSUPPORTED, ale wydruk do tej pory: {m}"),
                    );
                }
            }
            (Class::Unsupported, e.to_string())
        }
        (Expect::Error(spec), Err(e)) if e.kind == ErrorKind::Program => match spec {
            ErrorSpec::Runtime(code)
                if e.code.map(HCode::as_str) != Some(code.to_uppercase().as_str()) =>
            {
                (Class::Fail, format!("oczekiwano błędu H:{code}, jest {e}"))
            }
            ErrorSpec::Translation(n) => (
                Class::Fail,
                format!("oczekiwano błędu translacji G:{n}, jest błąd wykonania: {e}"),
            ),
            _ => (Class::Pass, String::new()),
        },
        // Błąd miękki (G 388: „po sygnalizacji liczy dalej”, 07 §5): program mógł się zakończyć
        // poprawnie, a błąd zgłosić. `H:XX` wymaga tego kodu, opis słowny dowolnego błędu miękkiego.
        (Expect::Error(spec), Ok(_)) => {
            let soft = it.soft_errors();
            let seen = match spec {
                ErrorSpec::Runtime(code) => soft
                    .iter()
                    .any(|s| s.code.as_str().eq_ignore_ascii_case(code)),
                ErrorSpec::Described(_) => !soft.is_empty(),
                ErrorSpec::Translation(_) => false,
            };
            if seen {
                (Class::Pass, String::new())
            } else {
                (
                    Class::Fail,
                    format!("oczekiwano błędu ({spec:?}), program zakończył się poprawnie"),
                )
            }
        }
        (_, Err(e)) => (Class::Fail, e.to_string()),
        (Expect::Output(exp), Ok(_)) => match match program_slice(exp) {
            Some(sl) => {
                sako_testfile::outputs_match(&trim_edges_upper(&sl), &trim_edges_upper(&out), mode)
            }
            None => sako_testfile::outputs_match(exp, &out, mode),
        } {
            Ok(()) => (Class::Pass, String::new()),
            Err(m) => (Class::Fail, m.to_string()),
        },
        (Expect::None, Ok(_)) => (Class::Pass, String::new()),
    }
}

#[test]
fn book_cases_pass_or_are_known_failures() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/from-books");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    assert!(!files.is_empty());

    let mut counts = [0usize; 5];
    let mut fails: Vec<(String, u32, String)> = Vec::new();
    let mut parse_errors: Vec<(String, u32, String)> = Vec::new();
    let mut unsupported: Vec<(String, u32, String)> = Vec::new();
    for f in &files {
        let rel = f
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let tf = sako_testfile::parse(&std::fs::read_to_string(f).unwrap())
            .unwrap_or_else(|e| panic!("{rel}: {e}"));
        for case in &tf.cases {
            let (class, msg) = if tf.meta.pomin.is_some() || tf.meta.dialekt == Dialect::Zam2 {
                (Class::Skip, String::new())
            } else {
                run_case(case, tf.meta.porownanie)
            };
            counts[class as usize] += 1;
            match class {
                Class::Fail => fails.push((rel.clone(), case.n, msg)),
                Class::ParseError => parse_errors.push((rel.clone(), case.n, msg)),
                Class::Unsupported => unsupported.push((rel.clone(), case.n, msg)),
                _ => {}
            }
        }
    }
    eprintln!(
        "PASS {}, FAIL {}, UNSUPPORTED {}, PARSE-ERROR {}, SKIP {}",
        counts[Class::Pass as usize],
        counts[Class::Fail as usize],
        counts[Class::Unsupported as usize],
        counts[Class::ParseError as usize],
        counts[Class::Skip as usize],
    );
    for (f, n, m) in &fails {
        eprintln!("FAIL {f} #{n}: {m}");
    }
    for (f, n, m) in &unsupported {
        eprintln!("UNSUPPORTED {f} #{n}: {m}");
    }
    for (f, n, m) in &parse_errors {
        eprintln!("PARSE-ERROR {f} #{n}: {m}");
    }

    let counts_now: [usize; 5] = counts;
    assert_eq!(
        counts_now, EXPECTED_COUNTS,
        "zmiana liczności klas [PASS, FAIL, UNSUPPORTED, PARSE-ERROR, SKIP]; jeśli zamierzona, zaktualizuj EXPECTED_COUNTS"
    );
    let pe_now: Vec<String> = parse_errors
        .iter()
        .map(|(f, n, _)| format!("{f}#{n}"))
        .collect();
    let mut pe_known: Vec<String> = KNOWN_PARSE_ERROR.iter().map(|s| s.to_string()).collect();
    pe_known.sort();
    let mut pe_sorted = pe_now.clone();
    pe_sorted.sort();
    assert_eq!(
        pe_sorted, pe_known,
        "lista PARSE-ERROR różni się od KNOWN_PARSE_ERROR"
    );

    let known = |f: &str, n: u32| KNOWN_FAIL.iter().any(|(kf, kn, _)| *kf == f && *kn == n);
    let unexpected: Vec<_> = fails.iter().filter(|(f, n, _)| !known(f, *n)).collect();
    let stale: Vec<_> = KNOWN_FAIL
        .iter()
        .filter(|(kf, kn, _)| !fails.iter().any(|(f, n, _)| f == kf && n == kn))
        .collect();
    assert!(
        unexpected.is_empty(),
        "nowe FAIL poza KNOWN_FAIL: {unexpected:#?}"
    );
    assert!(
        stale.is_empty(),
        "wpisy KNOWN_FAIL, które już nie zawodzą (usuń): {stale:#?}"
    );
}
