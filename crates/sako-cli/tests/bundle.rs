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
    // Zbudowany plik ignoruje argumenty wiersza poleceń (także `-d` i nieznane).
    let other = dir.join("d2.txt");
    std::fs::write(&other, "A=9\n").unwrap();
    for args in [
        vec!["--nieznany".to_string()],
        vec!["-d".into(), other.display().to_string()],
    ] {
        let (got, ok) = run(Command::new(&out).args(&args), "");
        assert!(ok && got.contains('7'), "{got:?}");
    }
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
    // ...a `-t` przy uruchomieniu jest ignorowane (1.0: plik nie przyjmuje argumentów).
    let _ = std::fs::remove_file(lock_of(&t2));
    let (_, ok) = run(
        Command::new(&out)
            .arg("-t")
            .arg(format!("A:{}", t2.display())),
        "",
    );
    assert!(ok && !lock_of(&t2).exists());
    // Liczba szpul jest wbudowana: `-t A:1:PLIK` daje PLIK.0 i PLIK.1; `-t` przy starcie jest ignorowane.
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
    let _ = (
        std::fs::remove_file(&one),
        std::fs::remove_file(lock_of(&one)),
    );
    let (_, ok) = run(
        Command::new(&out2)
            .arg("-t")
            .arg(format!("B:{}", one.display())),
        "",
    );
    assert!(ok && !lock_of(&one).exists());
    // `-z` z `-k`: plik wykonywalny z kodem maszynowym (`SAKOEXE2`), te same ustawienia domyślne.
    let out3 = dir.join("prog_kk");
    let (_, ok) = run(
        Command::new(SAKO)
            .arg("-k")
            .arg("-z")
            .arg(&out3)
            .arg("-t")
            .arg(format!("A:{}", t1.display()))
            .arg(&src),
        "",
    );
    assert!(ok);
    let _ = std::fs::remove_file(lock_of(&t1));
    let (_, ok) = run(&mut Command::new(&out3), "");
    assert!(ok && lock_of(&t1).exists());
}

/// Plik blokady `PLIK.lock` (szpule bez zmian nie są zapisywane, blokada zostaje).
fn lock_of(p: &std::path::Path) -> std::path::PathBuf {
    std::path::PathBuf::from(format!("{}.lock", p.display()))
}

/// `sako -z -k` (docs/kompilator.md §13): ładunek `SAKOEXE2` z obrazem kodu maszynowego zamiast
/// tekstu programu; uruchomienie bez parsowania, z bębnem w pliku, taśmą, kilkoma rozdziałami
/// i danymi z programu.
#[test]
fn compiled_bundle_runs_without_source() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/bundle-test-k");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("prog_k.sako");
    let code = "\
K) UNIKATOWYKOMENTARZ
CALKOWITE : A, B, N, K
BLOK (1) : T
CZYTAJ Z BEBNA OD 0 : N
N = N + 1
PISZ NA BEBEN OD 0 : N
OTWORZ 0 : PLIK
T(0) = N
T(1) = 7
ZAPISZ 0, K : T
ZAMKNIJ (Z) 0
CZYTAJ : A, B
DRUKUJ (3) : N, A, B, K
LINIA
IDZ DO ROZDZIALU : 1
ROZDZIAL : 1
CALKOWITE : N
DRUKUJ (3) : N
LINIA
STOP 1
KONIEC
";
    std::fs::write(&src, code).unwrap();
    let out = dir.join("prog_k");
    let drum = dir.join("b.bin");
    let tape = dir.join("t.bin");
    let (_, ok) = run(
        Command::new(SAKO)
            .arg("-z")
            .arg(&out)
            .arg("-k")
            .arg("-b")
            .arg(format!("1k:{}", drum.display()))
            .arg("-t")
            .arg(format!("A:{}", tape.display()))
            .arg(&src),
        "",
    );
    assert!(ok);
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(&bytes[bytes.len() - 8..], b"SAKOEXE2");
    assert!(
        !bytes.windows(13).any(|w| w == b"UNIKATOWYKOME".as_slice()),
        "ładunek ma obraz, nie tekst programu"
    );
    // Bez źródła; bęben trwały w pliku zachowuje licznik między uruchomieniami.
    std::fs::remove_file(&src).unwrap();
    let input = "A=2\nB=3\n";
    let mut results = Vec::new();
    for _ in 0..2 {
        let (got, ok) = run(&mut Command::new(&out), input);
        assert!(ok, "{got}");
        results.push(got);
    }
    assert_eq!(results[0], "   1   2   3   1\n   0\n");
    assert_eq!(results[1], "   2   2   3   1\n   0\n");
    // Ten sam wynik daje interpreter (inny bęben i taśma).
    let src2 = dir.join("prog_i.sako");
    std::fs::write(&src2, code).unwrap();
    let (expected, ok) = run(
        Command::new(SAKO)
            .arg("-b")
            .arg(format!("1k:{}", dir.join("b2.bin").display()))
            .arg("-t")
            .arg(format!("A:{}", dir.join("t2.bin").display()))
            .arg(&src2),
        input,
    );
    assert!(ok);
    assert_eq!(expected, results[0]);
    // Zły obraz w ładunku to błąd, nie panika: uszkodzony bajt obrazu przy poprawnym CRC jest trudny
    // do zrobienia z zewnątrz, więc sprawdzamy odrzucenie ucięcia stopki.
    let mut cut = bytes.clone();
    cut.truncate(bytes.len() - 3);
    let broken = dir.join("broken");
    std::fs::write(&broken, cut).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&broken, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let (_, ok) = run(&mut Command::new(&broken), "");
    assert!(!ok);
}

/// `-z -k` odrzuca program, którego kompilator nie przyjmuje (błąd translacji), bez pliku.
#[test]
fn compiled_bundle_reports_translation_errors() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/bundle-test-k2");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("bad.sako");
    std::fs::write(&src, "SKOCZ DO 9\nKONIEC\n").unwrap();
    let out = dir.join("bad");
    let (_, ok) = run(
        Command::new(SAKO).arg("-z").arg(&out).arg("-k").arg(&src),
        "",
    );
    assert!(!ok && !out.exists());
}

/// `-z -k` z rozdziałami, które razem nie zmieściłyby się w pamięci (każdy osobno tak): obrazy
/// rozdziałów osobno w ładunku, blok programu głównego przenosi wartość [G 216, 244].
#[test]
fn compiled_bundle_overlays_chapters() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/bundle-test-k3");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let lines = " I=I+1\n".repeat(5000);
    let code = format!(
        "CALKOWITE : I, V\nBLOK (3) : V\nBLOK (5999) : P\nV(2) = 5\n{lines}V(0) = I\n\
         IDZ DO ROZDZIALU : 1\nROZDZIAL : 1\nCALKOWITE : I, V\nBLOK (3) : V\nBLOK (5999) : Q\n\
         {lines}DRUKUJ (6) : V(0), V(2), I\nLINIA\nSTOP 1\nKONIEC\n"
    );
    let src = dir.join("ch.sako");
    std::fs::write(&src, &code).unwrap();
    let out = dir.join("ch");
    let (msg, ok) = run(
        Command::new(SAKO).arg("-z").arg(&out).arg("-k").arg(&src),
        "",
    );
    assert!(ok, "{msg}");
    std::fs::remove_file(&src).unwrap();
    let (got, ok) = run(&mut Command::new(&out), "");
    assert!(ok, "{got}");
    assert_eq!(got.trim(), "5000      5   5000");
}
