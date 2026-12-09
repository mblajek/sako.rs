//! Wzorce kompilatora (docs/kompilator.md §5): każdy przypadek z `compile_diff` ma plik
//! `tests/golden/<nazwa>.out` z wynikiem kompilatora (wydruk, zakończenie, błędy miękkie, bęben).
//! Test uruchamia TYLKO kompilator i porównuje z wzorcem; brak wzorca to błąd.
//!
//! Odświeżanie: `SAKO_BLESS=1 cargo test --test compile_golden`. Wzorzec powstaje z kompilatora,
//! ale tylko gdy interpreter się zgadza (klasa ZGODNE) albo przypadek jest w `KNOWN_DIFF`
//! (patrz `tests/golden/README.md`); inna różnica przerywa odświeżanie.

mod common;
use common::{all_cases, diff_case, golden_path, golden_run, Class, KNOWN_DIFF};
use std::path::Path;

fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "out") {
            out.push(p);
        }
    }
}

#[test]
fn compiler_matches_golden() {
    let bless = std::env::var_os("SAKO_BLESS").is_some();
    let cases = all_cases();
    let mut failures = Vec::new();
    let mut expected_files = std::collections::BTreeSet::new();
    let mut checked = 0;
    for (name, code, data, limit) in &cases {
        let t0 = std::time::Instant::now();
        let text = match golden_run(code, data, *limit) {
            Ok(Some(t)) => t,
            Ok(None) => continue, // parser odrzuca: bez wzorca
            Err(msg) => {
                failures.push(format!("{name}: kompilator odmówił: {msg}"));
                continue;
            }
        };
        if t0.elapsed().as_secs_f32() > 1.0 {
            eprintln!("WOLNY {name}: {:?}", t0.elapsed());
        }
        let path = golden_path(name);
        expected_files.insert(path.clone());
        if bless {
            let (class, why) = diff_case(code, data, *limit);
            let known = KNOWN_DIFF.iter().any(|(k, _)| k == name);
            if class == Class::Differ && !known {
                failures.push(format!("{name}: RÓŻNE od interpretera: {why}"));
                continue;
            }
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &text).unwrap();
            continue;
        }
        checked += 1;
        match std::fs::read_to_string(&path) {
            Err(_) => failures.push(format!(
                "{name}: brak wzorca {} (SAKO_BLESS=1)",
                path.display()
            )),
            Ok(g) if g != text => failures.push(format!(
                "{name}: wynik kompilatora różni się od wzorca\n--- wzorzec\n{g}\n--- kompilator\n{text}"
            )),
            Ok(_) => {}
        }
    }
    // Osierocone wzorce (przypadku już nie ma).
    let mut files = Vec::new();
    let root = golden_path("x");
    walk(root.parent().unwrap(), &mut files);
    for f in files {
        if !expected_files.contains(&f) {
            if bless {
                std::fs::remove_file(&f).unwrap();
            } else {
                failures.push(format!("osierocony wzorzec {}", f.display()));
            }
        }
    }
    eprintln!("wzorce: {} przypadków sprawdzonych", checked);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
