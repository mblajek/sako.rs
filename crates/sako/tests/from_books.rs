//! Harness książkowy (docs/interpreter.md §7.2): każdy przypadek z `tests/from-books/**/*.sako.md`
//! jest parsowany, uruchamiany z sekcją Dane i porównywany z Wynik albo Błąd.
//!
//! Klasy: PASS, FAIL, UNSUPPORTED (M1 nie umie: ułamkowe, bloki, `POWTORZ`…), PARSE-ERROR
//! (parser odrzuca program, a test nie oczekiwał błędu), SKIP (`pomiń:` lub dialekt ZAM-2).
//! Test przechodzi, gdy zbiór FAIL jest podzbiorem [`KNOWN_FAIL`] (i odwrotnie: wpis, który
//! już przechodzi, trzeba usunąć). Podsumowanie na stderr (`cargo test -- --nocapture`).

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
];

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

/// Wynik jednego przypadku: klasa i opis (pierwsza różnica / powód).
fn run_case(case: &sako_testfile::Case, mode: Compare) -> (Class, String) {
    let expects_error = matches!(
        &case.expect,
        Expect::Error(ErrorSpec::Translation(_) | ErrorSpec::Described(_))
    );
    let prog = match parse_program(&case.kod) {
        Ok(p) => p,
        // Opis słowny lub błąd translacji: odrzucenie programu przez parser jest oczekiwane.
        Err(_) if expects_error => return (Class::Pass, "błąd translacji".into()),
        Err(e) => return (Class::ParseError, e.to_string()),
    };
    let mut out = String::new();
    let res = Interp::new(&prog).and_then(|mut it| {
        let mut input = StringInput::new(case.dane.as_deref().unwrap_or(""));
        it.run(&mut input, &mut out)
    });
    match (&case.expect, res) {
        (_, Err(e)) if e.kind == ErrorKind::Unsupported => (Class::Unsupported, e.to_string()),
        (Expect::Error(spec), Err(e)) if e.kind == ErrorKind::Program => match spec {
            ErrorSpec::Runtime(code) if e.code != Some(code.as_str()) => {
                (Class::Fail, format!("oczekiwano błędu H:{code}, jest {e}"))
            }
            _ => (Class::Pass, String::new()),
        },
        (Expect::Error(spec), Ok(_)) => (
            Class::Fail,
            format!("oczekiwano błędu ({spec:?}), program zakończył się poprawnie"),
        ),
        (_, Err(e)) => (Class::Fail, e.to_string()),
        (Expect::Output(exp), Ok(_)) => {
            // Pierwszy NL z `LINIA` na początku wydruku G pomija (np. G 121); patrz 07 §7.5 L1.
            let actual = if exp.starts_with('\n') {
                out.as_str()
            } else {
                out.strip_prefix('\n').unwrap_or(&out)
            };
            match sako_testfile::outputs_match(exp, actual, mode) {
                Ok(()) => (Class::Pass, String::new()),
                Err(m) => (Class::Fail, m.to_string()),
            }
        }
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
    for (f, n, m) in &parse_errors {
        eprintln!("PARSE-ERROR {f} #{n}: {m}");
    }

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
