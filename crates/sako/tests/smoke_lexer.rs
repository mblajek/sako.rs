//! Test dymny: programy z tests/from-books/programy przechodzą przez
//! `source` + `lexer` bez błędu leksykalnego (poza plikami z metadaną `pomiń`).

use sako::lexer::{lex_sentence, raw_follow, RawFollow};
use sako::source::Source;
use std::path::Path;

/// Lexuje cały kod; zwraca liczbę zdań albo opis pierwszego błędu.
fn run(code: &str) -> Result<usize, String> {
    let mut src = Source::new(code);
    let mut n = 0;
    while let Some(s) = src.next_sentence().map_err(|e| e.to_string())? {
        let l = lex_sentence(&s).map_err(|e| e.to_string())?;
        n += 1;
        if let Some(k) = l.preferred_keyword() {
            match raw_follow(k.keyword, l.rest(k)) {
                RawFollow::None => {}
                RawFollow::Lines(c) => {
                    src.take_raw(c, s.last_line, true)
                        .map_err(|e| e.to_string())?;
                }
                RawFollow::UntilStar => {
                    src.take_raw_until_star();
                }
                RawFollow::UntilJezykSako => {
                    src.take_raw_until_jezyk_sako();
                }
            }
        }
    }
    Ok(n)
}

/// Pliki z literówkami druku (zachowanymi w testach), których lexer słusznie
/// odrzuca: (plik, fragment komunikatu).
const KNOWN_PRINT_TYPOS: &[(&str, &str)] = &[
    ("jl-016-przyklad-b.sako.md", "znak spoza KW6 „Ł”"), // ROZDZIAŁ, CAŁKOWITE: druk z ogonkami
    ("sb-070-silnia.sako.md", "znak niedozwolony „;”"),  // PODPROGRAM;SILNIA(K)
    ("sb-079-calka.sako.md", "znak niedozwolony „;”"),   // PODPROGRAM:CALKA(A;B,...)
];

#[test]
fn programs_from_books_lex_cleanly() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/from-books/programy");
    let mut failures = Vec::new();
    let mut files = 0;
    let mut sentences = 0;
    let mut known = 0;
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
        if let Some(why) = &tf.meta.pomin {
            eprintln!("POMINIĘTY {name}: {why}");
            continue;
        }
        files += 1;
        for c in &tf.cases {
            match run(&c.kod) {
                Ok(n) => sentences += n,
                Err(m)
                    if KNOWN_PRINT_TYPOS
                        .iter()
                        .any(|(f, frag)| *f == name && m.contains(frag)) =>
                {
                    known += 1
                }
                Err(m) => failures.push(format!("{name} (przypadek {}): {m}", c.n)),
            }
        }
    }
    eprintln!("plików: {files}, zdań: {sentences}, znane literówki druku: {known}");
    assert_eq!(known, KNOWN_PRINT_TYPOS.len());
    assert!(files > 0);
    assert!(
        failures.is_empty(),
        "błędy leksykalne:\n{}",
        failures.join("\n")
    );
}
