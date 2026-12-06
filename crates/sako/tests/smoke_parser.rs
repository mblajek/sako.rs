//! Test pokrycia parsera: programy z tests/from-books/programy parsują się bez błędu
//! (poza znanymi literówkami druku). Statystyka zdań i zwrotów nieobsługiwanych na stderr
//! (`cargo test -- --nocapture`).

use sako::ast::{Stmt, UnsupportedKind};
use sako::parser::parse_program;
use std::collections::BTreeMap;
use std::path::Path;

/// Literówki druku, które translator słusznie odrzuca: (plik, fragment komunikatu).
/// Pierwsze trzy odrzuca już lekser (jak w smoke_lexer), pozostałe parser.
const KNOWN_PRINT_TYPOS: &[(&str, &str)] = &[
    // brak nawiasów w `DRUKUJ  3,3  : A,B,C` [G 130]
    (
        "g-130-czytaj-abc.sako.md",
        "oczekiwano „(” z parametrami DRUKUJ",
    ),
    // nieczytelny znak `[?]` w druku: `POWTORZ OD 1P:([?]=0(1)N` [JL 119]
    (
        "jl-119-przyklad04.sako.md",
        "oczekiwano zmienna kontrolująca",
    ),
    // `457*-0.35))` — znak w potędze i niezbilansowany nawias [SB 15]
    (
        "sb-015-wyrazenie-arytmetyczne.sako.md",
        "oczekiwano wyrażenia",
    ),
    // `SH(2xFI)` — `x` jako mnożenie (kod Ferrantiego, 04 §1.2); lekser go nie rozpoznaje
    ("sb-024-sinus-hiperboliczny.sako.md", "etykieta „2XFI”"),
    ("jl-016-przyklad-b.sako.md", "znak spoza KW6 „Ł”"),
    ("sb-070-silnia.sako.md", "znak niedozwolony „;”"),
    ("sb-079-calka.sako.md", "znak niedozwolony „;”"),
    // `DLUGOSC () = PWK ((X-U)*2 + (Y-V)* 2` — brak nawiasu zamykającego [SB 29, błąd 39]
    ("sb-029-obwod-trojkata.sako.md", "oczekiwano „,” lub „)”"),
];

#[test]
fn programs_from_books_parse_cleanly() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/from-books/programy");
    let mut failures = Vec::new();
    let (mut files, mut sentences, mut unsupported, mut known) = (0, 0, 0, 0);
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    let mut entries: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().collect();
    entries.sort_by_key(|e| e.path());
    for e in entries {
        let path = e.path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if !name.ends_with(".sako.md") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let tf = sako_testfile::parse(&text).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        if tf.meta.pomin.is_some() {
            continue;
        }
        files += 1;
        for c in &tf.cases {
            match parse_program(&c.kod) {
                Ok(p) => {
                    for s in &p.sentences {
                        sentences += 1;
                        if let Stmt::Unsupported { kind, .. } = &s.node {
                            unsupported += 1;
                            let key = match kind {
                                UnsupportedKind::Keyword(k) => format!("{k:?}"),
                                other => format!("{other:?}"),
                            };
                            *by_kind.entry(key).or_default() += 1;
                        }
                    }
                }
                Err(m)
                    if KNOWN_PRINT_TYPOS
                        .iter()
                        .any(|(f, frag)| *f == name && m.to_string().contains(frag)) =>
                {
                    known += 1
                }
                Err(m) => failures.push(format!("{name} (przypadek {}): {m}", c.n)),
            }
        }
    }
    let mut kinds: Vec<_> = by_kind.into_iter().collect();
    kinds.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    eprintln!(
        "plików: {files}, zdań: {sentences}, Unsupported: {unsupported}, znane literówki: {known}"
    );
    for (k, n) in &kinds {
        eprintln!("  {n:5}  {k}");
    }
    assert_eq!(known, KNOWN_PRINT_TYPOS.len());
    assert!(files > 0);
    assert!(
        failures.is_empty(),
        "błędy parsera:\n{}",
        failures.join("\n")
    );
}
