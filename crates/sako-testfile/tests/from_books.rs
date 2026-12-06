use std::path::{Path, PathBuf};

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

#[test]
fn all_book_files_parse() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/from-books");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    let mut cases = 0;
    let mut failures = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        match sako_testfile::parse(&text) {
            Ok(t) => cases += t.cases.len(),
            Err(e) => failures.push(format!("{}: {e}", f.display())),
        }
    }
    println!("plików: {}, przypadków: {cases}", files.len());
    assert!(
        failures.is_empty(),
        "błędy formatu:\n{}",
        failures.join("\n")
    );
    assert!(!files.is_empty());
}
