//! Test end-to-end `sako -z` (docs/interpreter.md §8.3).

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
    let (_, ok) = run(Command::new(SAKO).arg("-z").arg(&out).arg(&src), "");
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
            .arg("-z")
            .arg(&out)
            .arg("-d")
            .arg(&data)
            .arg(&src),
        "",
    );
    assert!(ok);
    let (got, ok) = run(&mut Command::new(&out), "");
    assert!(ok && got.contains('7'), "{got:?}");
    let (_, ok) = run(Command::new(&out).arg("--nieznany"), "");
    assert!(!ok);
    // `-d` przy uruchomieniu nadpisuje dane osadzone.
    let other = dir.join("d2.txt");
    std::fs::write(&other, "A=9\n").unwrap();
    let (got, ok) = run(Command::new(&out).arg("-d").arg(&other), "");
    assert!(ok && got.contains('9'), "{got:?}");
}

#[test]
fn bundle_embeds_tape_paths_as_defaults() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/bundle-test");
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("prog_t.sako");
    std::fs::write(&src, "CALKOWITE : A\nA = 1\nDRUKUJ (3) A\nKONIEC\n").unwrap();
    let (t1, t2) = (dir.join("t1.bin"), dir.join("t2.bin"));
    let _ = (std::fs::remove_file(&t1), std::fs::remove_file(&t2));
    let out = dir.join("prog_t");
    let tape = format!("A:{}", t1.display());
    let (_, ok) = run(
        Command::new(SAKO)
            .args(["-z"])
            .arg(&out)
            .arg("-t")
            .arg(&tape)
            .arg(&src),
        "",
    );
    assert!(ok);
    // Bez opcji plik używa wbudowanej ścieżki taśmy (zapisuje ją na końcu)...
    let (_, ok) = run(&mut Command::new(&out), "");
    assert!(ok && lock_of(&t1).exists());
    // ...a `-t` nadpisuje tę stację.
    let (_, ok) = run(
        Command::new(&out)
            .arg("-t")
            .arg(format!("A:{}", t2.display())),
        "",
    );
    assert!(ok && lock_of(&t2).exists());
    // Liczba szpul jest wbudowana: `-t A:1:PLIK` daje PLIK.0 i PLIK.1; `-t` przy starcie nadpisuje.
    let base = dir.join("kit.bin");
    let reels: Vec<_> = (0..2).map(|i| dir.join(format!("kit.{i}.bin"))).collect();
    for r in &reels {
        let _ = std::fs::remove_file(r);
    }
    let out2 = dir.join("prog_kit");
    let (_, ok) = run(
        Command::new(SAKO)
            .arg("-z")
            .arg(&out2)
            .arg("-t")
            .arg(format!("B:1:{}", base.display()))
            .arg(&src),
        "",
    );
    assert!(ok);
    let (_, ok) = run(&mut Command::new(&out2), "");
    // Blokowana (plik `.lock`) jest tylko założona szpula 0; szpula 1 czeka na ZMIEN.
    assert!(ok && lock_of(&reels[0]).exists() && !lock_of(&reels[1]).exists());
    let one = dir.join("kit_one.bin");
    let _ = std::fs::remove_file(&one);
    let (_, ok) = run(
        Command::new(&out2)
            .arg("-t")
            .arg(format!("B:{}", one.display())),
        "",
    );
    assert!(ok && lock_of(&one).exists());
    // `-z` z `-k` (plik wykonywalny z kodem maszynowym) to etap K5: odmowa.
    let (_, ok) = run(
        Command::new(SAKO).arg("-k").arg("-z").arg(&out2).arg(&src),
        "",
    );
    assert!(!ok);
}

/// Plik blokady `PLIK.lock` (szpule bez zmian nie są zapisywane, blokada zostaje).
fn lock_of(p: &std::path::Path) -> std::path::PathBuf {
    std::path::PathBuf::from(format!("{}.lock", p.display()))
}
