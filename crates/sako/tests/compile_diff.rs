//! Harness różnicowy kompilatora (docs/kompilator.md §5, etap K1): każdy program z
//! `tests/from-books`, `examples/` i `crates/sako/tests/compile/*.sako` idzie przez interpreter
//! (wzorzec) i przez kompilator ZAM-41 z emulatorem.
//!
//! Klasy: ZGODNE (ten sam wydruk i rodzaj zakończenia), RÓŻNE, NIEOBSŁUGIWANE (kompilator
//! odmówił: `ErrorKind::Unsupported`). Przypadki, w których interpreter sam zgłasza
//! `Unsupported` albo parser odrzuca program, nie mają wzorca i są liczone osobno (POMINIĘTE).
//!
//! Test pada, gdy: RÓŻNE spoza [`KNOWN_DIFF`], wpis [`KNOWN_DIFF`], który już nie różni,
//! albo liczba ZGODNYCH poniżej [`MIN_AGREE`]. Wypisuje podsumowanie i listę RÓŻNYCH z pierwszą
//! różnicą (`cargo test --test compile_diff -- --nocapture`).
//!
//! Porównanie zakończenia: `Termination` równe, a błędy: ten sam rodzaj, kod H, numer translatora
//! i wiersz (treść komunikatu może się różnić). Wiersz liczy się od zaczepów błędów (§16): kompilat
//! bierze go z adresu wywołania, więc różny wiersz to błąd tablicy wierszy albo zaczepu.

mod common;
use common::{all_cases, diff_case, Class, KNOWN_DIFF};

/// Najmniejsza liczba ZGODNYCH (osiągnięty wynik; zmniejszenie oznacza regresję kompilatora).
const MIN_AGREE: usize = 200;

#[test]
fn compiler_agrees_with_interpreter() {
    let cases = all_cases();
    assert!(!cases.is_empty());
    let mut counts = [0usize; 4];
    let mut differ: Vec<(String, String)> = Vec::new();
    let mut agree_names: Vec<String> = Vec::new();
    let mut unsupported_reasons: std::collections::BTreeMap<String, usize> = Default::default();
    for (name, code, data, limit) in &cases {
        let (class, msg) = diff_case(code, data, *limit);
        counts[class as usize] += 1;
        match class {
            Class::Differ => differ.push((name.clone(), msg)),
            Class::Agree => agree_names.push(name.clone()),
            Class::Unsupported => {
                eprintln!("ODMOWA {name}: {msg}");
                let reason = msg
                    .trim_start_matches("nieobsługiwane przez kompilator (K5): ")
                    .to_string();
                *unsupported_reasons.entry(reason).or_default() += 1;
            }
            Class::Skipped => {}
        }
    }
    eprintln!(
        "ZGODNE {}, RÓŻNE {}, NIEOBSŁUGIWANE {}, POMINIĘTE {} (razem {})",
        counts[Class::Agree as usize],
        counts[Class::Differ as usize],
        counts[Class::Unsupported as usize],
        counts[Class::Skipped as usize],
        cases.len()
    );
    for n in &agree_names {
        eprintln!("ZGODNE {n}");
    }
    for (n, m) in &differ {
        eprintln!("RÓŻNE {n}: {m}");
    }
    let mut by_count: Vec<_> = unsupported_reasons.iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (reason, n) in by_count.iter().take(15) {
        eprintln!("NIEOBSŁUGIWANE {n}x: {reason}");
    }

    assert!(
        KNOWN_DIFF.iter().all(|(_, why)| !why.is_empty()),
        "każdy wpis KNOWN_DIFF ma mieć opis przyczyny"
    );
    let known = |n: &str| KNOWN_DIFF.iter().any(|(k, _)| *k == n);
    let unexpected: Vec<_> = differ.iter().filter(|(n, _)| !known(n)).collect();
    assert!(
        unexpected.is_empty(),
        "RÓŻNE spoza KNOWN_DIFF: {unexpected:#?}"
    );
    let stale: Vec<_> = KNOWN_DIFF
        .iter()
        .filter(|(k, _)| !differ.iter().any(|(n, _)| n == k))
        .collect();
    assert!(
        stale.is_empty(),
        "wpisy KNOWN_DIFF, które już nie różnią (usuń): {stale:#?}"
    );
    assert!(
        counts[Class::Agree as usize] >= MIN_AGREE,
        "ZGODNE {} < {MIN_AGREE}: regresja kompilatora",
        counts[Class::Agree as usize]
    );
}
