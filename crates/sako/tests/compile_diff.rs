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
//! Porównanie zakończenia: `Termination` równe, a błędy: ten sam rodzaj, kod H i numer translatora
//! (komunikaty mogą się różnić, np. wiersz).

use sako::compile::{compile, run_host, Host, RunConfig};
use sako::hcode::HCode;
use sako::interp::{ErrorKind, Interp, RunError, StringInput, Termination};
use sako::parser::parse_program;
use sako_testfile::Dialect;
use std::path::{Path, PathBuf};

/// Znane RÓŻNE: (`plik#numer`, przyczyna). Każdy wpis musi mieć opis przyczyny.
const KNOWN_DIFF: &[(&str, &str)] = &[
    (
        "tests/compile/k4_sas_sin.sako#1",
        "przykład G 356: wypisuje adres `E'` funkcji SIN; kompilat daje prawdziwy adres zastępczego \
         słowa w obrazie, interpreter adres z własnej tablicy zastępczych (K4: E'/E\" z prawdziwymi adresami)",
    ),
    // PO 1.2 (nadmiar całkowity) rozstrzygnięty: interpreter obcina moduł jak maszyna.
    (
        "tests/compile/bloki_ujemny_poza.sako#1",
        "indeks ujemny poza pole bloków: kompilat czyta słowo pod polem (zmienne proste obrazu), \
         interpreter słowo obszaru SO; kod nie sprawdza zakresów jak maszyna [G 70, K3]",
    ),
];

/// Najmniejsza liczba ZGODNYCH (osiągnięty wynik; zmniejszenie oznacza regresję kompilatora).
const MIN_AGREE: usize = 187;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Class {
    Agree,
    Differ,
    Unsupported,
    Skipped,
}

/// Zakończenie do porównania.
#[derive(Debug, PartialEq, Eq)]
enum End {
    Term(Termination),
    Err {
        kind: ErrorKind,
        code: Option<HCode>,
        translator: Option<u32>,
        cause: Option<u16>,
    },
}

fn end_of(r: Result<Termination, RunError>) -> End {
    match r {
        Ok(t) => End::Term(t),
        Err(e) => End::Err {
            kind: e.kind,
            code: e.code,
            translator: e.translator_code,
            cause: e.cause,
        },
    }
}

/// Pierwsza różnica dwóch tekstów (do raportu).
fn first_diff(a: &str, b: &str) -> String {
    let n = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    let ctx = |s: &str| {
        s.chars()
            .skip(n.saturating_sub(12))
            .take(40)
            .collect::<String>()
    };
    format!(
        "pierwsza różnica na znaku {n}: interpreter {:?}, kompilator {:?}",
        ctx(a),
        ctx(b)
    )
}

/// Jeden program z danymi: klasa i opis.
fn diff_case(code: &str, data: &str) -> (Class, String) {
    let Ok(prog) = parse_program(code) else {
        return (Class::Skipped, "parser odrzuca program".into());
    };
    let image = match compile(&prog) {
        Ok(i) => Some(i),
        Err(e) if e.kind == ErrorKind::Unsupported => {
            return (Class::Unsupported, e.message);
        }
        Err(e) => {
            // Błąd analizy statycznej: ma być ten sam co w interpreterze.
            let wzorzec = Interp::new(&prog).err();
            return match wzorzec {
                Some(w) if end_of(Err(w.clone())) == end_of(Err(e.clone())) => {
                    (Class::Agree, "ten sam błąd translacji".into())
                }
                _ => (Class::Differ, format!("błąd kompilacji: {e}")),
            };
        }
    };
    let image = image.expect("obraz");
    let mut o_int = String::new();
    let (mut drum_int, mut soft_int) = (Vec::new(), Vec::new());
    let r_int = match Interp::new(&prog) {
        Ok(mut it) => {
            let r = it.run(&mut StringInput::new(data), &mut o_int);
            drum_int = it.drum().to_vec();
            soft_int = it.soft_errors().to_vec();
            r
        }
        Err(e) => Err(e),
    };
    if matches!(&r_int, Err(e) if e.kind == ErrorKind::Unsupported) {
        return (Class::Skipped, "interpreter: nieobsługiwane".into());
    }
    let mut o_cmp = String::new();
    let mut host = Host::default();
    let (r_cmp, machine) = run_host(
        &image,
        &mut StringInput::new(data),
        &mut o_cmp,
        &RunConfig::default(),
        &mut host,
    );
    let (ei, ec) = (end_of(r_int), end_of(r_cmp));
    // Bęben i błędy miękkie (kody) też muszą się zgadzać.
    let soft_int: Vec<_> = soft_int.iter().map(|s| s.code).collect();
    let soft_cmp: Vec<_> = machine.soft.iter().map(|s| s.code).collect();
    if o_int == o_cmp && ei == ec && drum_int != host.drum {
        return (Class::Differ, "zawartość bębna po wykonaniu".into());
    }
    if o_int == o_cmp && ei == ec && soft_int != soft_cmp {
        return (
            Class::Differ,
            format!("błędy miękkie: interpreter {soft_int:?}, kompilator {soft_cmp:?}"),
        );
    }
    if o_int == o_cmp && ei == ec {
        (Class::Agree, String::new())
    } else if o_int != o_cmp {
        (Class::Differ, first_diff(&o_int, &o_cmp))
    } else {
        (
            Class::Differ,
            format!("zakończenie: interpreter {ei:?}, kompilator {ec:?}"),
        )
    }
}

fn collect(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            collect(&p, ext, out);
        } else if p.to_string_lossy().ends_with(ext) {
            out.push(p);
        }
    }
}

/// Wszystkie przypadki: (nazwa `plik#n`, kod, dane).
fn all_cases() -> Vec<(String, String, String)> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.join("../..");
    let mut cases = Vec::new();
    for (dir, prefix) in [
        (root.join("tests/from-books"), "from-books"),
        (root.join("examples"), "examples"),
    ] {
        let mut files = Vec::new();
        collect(&dir, ".sako.md", &mut files);
        files.sort();
        for f in files {
            let rel = f
                .strip_prefix(&dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if rel == "README.md" {
                continue;
            }
            let tf = sako_testfile::parse(&std::fs::read_to_string(&f).unwrap())
                .unwrap_or_else(|e| panic!("{rel}: {e}"));
            if tf.meta.pomin.is_some() || tf.meta.dialekt == Dialect::Zam2 {
                continue;
            }
            for c in &tf.cases {
                cases.push((
                    format!("{prefix}/{rel}#{}", c.n),
                    c.kod.clone(),
                    c.dane.clone().unwrap_or_default(),
                ));
            }
        }
    }
    let own = manifest.join("tests/compile");
    let mut files = Vec::new();
    collect(&own, ".sako", &mut files);
    files.sort();
    for f in files {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        cases.push((
            format!("tests/compile/{name}#1"),
            std::fs::read_to_string(&f).unwrap(),
            // Dane dla `CZYTAJ`: plik `nazwa.dane` obok programu.
            std::fs::read_to_string(f.with_extension("dane")).unwrap_or_default(),
        ));
    }
    cases
}

#[test]
fn compiler_agrees_with_interpreter() {
    let cases = all_cases();
    assert!(!cases.is_empty());
    let mut counts = [0usize; 4];
    let mut differ: Vec<(String, String)> = Vec::new();
    let mut agree_names: Vec<String> = Vec::new();
    let mut unsupported_reasons: std::collections::BTreeMap<String, usize> = Default::default();
    for (name, code, data) in &cases {
        let (class, msg) = diff_case(code, data);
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
