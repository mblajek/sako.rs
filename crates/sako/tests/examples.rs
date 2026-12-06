//! Programy przykładowe z `examples/*.sako.md` (format jak w `tests/from-books`): każdy ma się
//! przetłumaczyć, wykonać bez błędu i dać wydruk zgodny z sekcją Wynik.

use sako::interp::{Interp, StringInput};
use sako::parser::parse_program;
use std::path::Path;

#[test]
fn examples_match_expected_output() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().ends_with(".sako.md"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "brak przykładów w examples/");
    for f in &files {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        let tf = sako_testfile::parse(&std::fs::read_to_string(f).unwrap())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        for case in &tf.cases {
            let prog = parse_program(&case.kod).unwrap_or_else(|e| panic!("{name}: {e}"));
            let mut it = Interp::new(&prog).unwrap_or_else(|e| panic!("{name}: {e}"));
            let mut input = StringInput::new(case.dane.as_deref().unwrap_or(""));
            let mut out = String::new();
            it.run(&mut input, &mut out)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            match &case.expect {
                sako_testfile::Expect::Output(exp) => {
                    if let Err(m) = sako_testfile::outputs_match(exp, &out, tf.meta.porownanie) {
                        panic!("{name}: {m}");
                    }
                }
                _ => panic!("{name}: przykład musi mieć sekcję Wynik"),
            }
        }
    }
}
