//! Test end-to-end `sako bundle` (docs/interpreter.md §8.3).

use std::io::Write;
use std::process::{Command, Stdio};

const SAKO: &str = env!("CARGO_BIN_EXE_sako");

fn run(cmd: &mut Command, stdin: &str) -> (String, bool) {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    (String::from_utf8(o.stdout).unwrap(), o.status.success())
}

#[test]
fn bundle_runs_like_plain_sako() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/bundle-test");
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("prog.sako");
    std::fs::write(
        &src,
        "CALKOWITE : A, B, C\nCZYTAJ : A, B\nC = A + B\nDRUKUJ (3) C\nLINIA\nKONIEC\n",
    )
    .unwrap();
    let out = dir.join("prog");
    let (_, ok) = run(
        Command::new(SAKO)
            .arg("bundle")
            .arg(&src)
            .arg("-o")
            .arg(&out),
        "",
    );
    assert!(ok);
    let input = "A=2\nB=3\n";
    let (expected, ok) = run(Command::new(SAKO).arg(&src), input);
    assert!(ok && !expected.trim().is_empty(), "{expected:?}");
    let (got, ok) = run(&mut Command::new(&out), input);
    assert!(ok);
    assert_eq!(got, expected);

    // Plik = czysta binarka + ładunek; tryb wykonywalny na Uniksie.
    let (plain, bundle) = (std::fs::read(SAKO).unwrap(), std::fs::read(&out).unwrap());
    assert!(bundle.len() > plain.len() && bundle[..plain.len()] == plain[..]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&out).unwrap().permissions().mode() & 0o111,
            0o111
        );
    }
}

#[test]
fn bundle_with_embedded_data_and_bad_args() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/bundle-test");
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("prog_d.sako");
    std::fs::write(
        &src,
        "CALKOWITE : A\nCZYTAJ : A\nDRUKUJ (3) A\nLINIA\nKONIEC\n",
    )
    .unwrap();
    let data = dir.join("d.txt");
    std::fs::write(&data, "A=7\n").unwrap();
    let out = dir.join("prog_d");
    let (_, ok) = run(
        Command::new(SAKO)
            .arg("bundle")
            .arg(&src)
            .arg("-d")
            .arg(&data)
            .arg("-o")
            .arg(&out),
        "",
    );
    assert!(ok);
    let (got, ok) = run(&mut Command::new(&out), "");
    assert!(ok && got.contains('7'), "{got:?}");
    let (_, ok) = run(Command::new(&out).arg("--nieznany"), "");
    assert!(!ok);
}
