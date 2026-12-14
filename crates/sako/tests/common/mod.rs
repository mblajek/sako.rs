//! Wspólne dla `compile_diff` i `compile_golden`: zbiór przypadków i uruchamianie kompilatora.
#![allow(dead_code)]

use sako::compile::{compile, run_host, Host, RunConfig};
use sako::hcode::HCode;
use sako::interp::{ErrorKind, Interp, RunError, StringInput, Termination};
use sako::parser::parse_program;
use sako_testfile::Dialect;
use std::path::{Path, PathBuf};

/// Znane RÓŻNE: (`plik#numer`, przyczyna). Każdy wpis musi mieć opis przyczyny.
pub const KNOWN_DIFF: &[(&str, &str)] = &[
    (
        "tests/compile/k4_sas_sin.sako#1",
        "przykład G 356: wypisuje adres `E'` funkcji SIN; kompilat daje prawdziwy adres zastępczego \
         słowa w obrazie, interpreter adres z własnej tablicy zastępczych (K4: E'/E\" z prawdziwymi adresami)",
    ),
];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Agree,
    Differ,
    Unsupported,
    Skipped,
}

/// Zakończenie do porównania.
#[derive(Debug, PartialEq, Eq)]
pub enum End {
    Term(Termination),
    Err {
        kind: ErrorKind,
        code: Option<HCode>,
        translator: Option<u32>,
        cause: Option<u16>,
        line: u32,
    },
}

pub fn end_of(r: Result<Termination, RunError>) -> End {
    match r {
        Ok(t) => End::Term(t),
        Err(e) => End::Err {
            kind: e.kind,
            code: e.code,
            translator: e.translator_code,
            cause: e.cause,
            line: e.line,
        },
    }
}

/// Pierwsza różnica dwóch tekstów (do raportu).
pub fn first_diff(a: &str, b: &str) -> String {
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
pub fn diff_case(code: &str, data: &str, limit: Option<u64>) -> (Class, String) {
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
            if let Some(n) = limit {
                it.set_max_steps(n);
            }
            let r = it.run(&mut StringInput::new(data), &mut o_int);
            drum_int = it.drum().to_vec();
            soft_int = it.soft_errors().to_vec();
            r
        }
        Err(e) => Err(e),
    };
    let int_unsupported = matches!(&r_int, Err(e) if e.kind == ErrorKind::Unsupported);
    let mut o_cmp = String::new();
    let mut host = Host::default();
    let (r_cmp, machine) = run_host(
        &image,
        &mut StringInput::new(data),
        &mut o_cmp,
        &cmp_config(limit),
        &mut host,
    );
    let (ei, ec) = (end_of(r_int), end_of(r_cmp));
    // Interpreter nie obsługuje przypadku: pomijamy, chyba że kompilator kończy tak samo
    // (np. wstawka SAS wchodzi do SO: ten sam rodzaj, wiersz i wydruk).
    if int_unsupported && !(o_int == o_cmp && ei == ec) {
        return (Class::Skipped, "interpreter: nieobsługiwane".into());
    }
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

pub fn collect(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            collect(&p, ext, out);
        } else if p.to_string_lossy().ends_with(ext) {
            out.push(p);
        }
    }
}

/// Konfiguracja kompilatora: limit kroków kompilatu to czterokrotność limitu interpretera,
/// jak w ustawieniach domyślnych (`rt::DEFAULT_MAX_STEPS`).
fn cmp_config(limit: Option<u64>) -> RunConfig {
    let mut c = RunConfig::default();
    if let Some(n) = limit {
        c.max_steps = 4 * n;
    }
    c
}

/// Przypadek: (nazwa `plik#n`, kod, dane, limit kroków interpretera).
pub type Case = (String, String, String, Option<u64>);

/// Wszystkie przypadki.
pub fn all_cases() -> Vec<Case> {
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
                    None,
                ));
            }
        }
    }
    let own = manifest.join("tests/compile");
    let mut files = Vec::new();
    collect(&own, ".sako", &mut files);
    files.sort();
    for f in files {
        let name = f
            .strip_prefix(&own)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        cases.push((
            format!("tests/compile/{name}#1"),
            std::fs::read_to_string(&f).unwrap(),
            // Dane dla `CZYTAJ`: plik `nazwa.dane` obok programu.
            std::fs::read_to_string(f.with_extension("dane")).unwrap_or_default(),
            // Limit kroków (krótkie programy z limitem): plik `nazwa.limit` z liczbą.
            std::fs::read_to_string(f.with_extension("limit"))
                .ok()
                .and_then(|t| t.trim().parse().ok()),
        ));
    }
    cases
}

/// Wynik samego kompilatora jako tekst wzorca (`None`: parser odrzuca program, wzorca nie ma;
/// `Err`: kompilator odmówił jako nieobsługiwane).
pub fn golden_run(code: &str, data: &str, limit: Option<u64>) -> Result<Option<String>, String> {
    let Ok(prog) = parse_program(code) else {
        return Ok(None);
    };
    let image = match compile(&prog) {
        Ok(i) => i,
        Err(e) if e.kind == ErrorKind::Unsupported => return Err(e.message),
        Err(e) => {
            return Ok(Some(format!(
                "## wydruk\n\n## zakończenie\nbłąd kompilacji: {:?}\n",
                end_of(Err(e))
            )))
        }
    };
    let mut out = String::new();
    let mut host = Host::default();
    let (r, machine) = run_host(
        &image,
        &mut StringInput::new(data),
        &mut out,
        &cmp_config(limit),
        &mut host,
    );
    let soft: Vec<_> = machine.soft.iter().map(|s| s.code).collect();
    Ok(Some(format!(
        "## wydruk\n{out}\n## zakończenie\n{:?}\n## błędy miękkie\n{soft:?}\n## bęben\n{}",
        end_of(r),
        drum_text(&host.drum)
    )))
}

/// Bęben we wzorcu: tylko niezerowe słowa (`adres: słowo` ósemkowo), żeby wzorzec nie miał
/// tysięcy zer; pusty bęben to „(zera)”.
fn drum_text(drum: &[u32]) -> String {
    let mut s = String::new();
    for (a, &w) in drum.iter().enumerate().filter(|(_, &w)| w != 0) {
        s.push_str(&format!("{a}: {w:08o}\n"));
    }
    if s.is_empty() {
        s.push_str("(zera)\n");
    }
    s
}

/// Ścieżka wzorca przypadku `nazwa` (np. `from-books/x.sako.md#3`).
pub fn golden_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{name}.out"))
}
