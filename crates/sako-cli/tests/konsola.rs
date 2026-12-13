//! Testy end-to-end `--konsola`, `--rygor` i `--sprawdz` (docs/interpreter.md §4.5.1–§4.5.3):
//! kompilator (domyślnie) i `--interpretuj`.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const SAKO: &str = env!("CARGO_BIN_EXE_sako");

fn dir(name: &str) -> PathBuf {
    let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/cli-test")
        .join(format!("konsola-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// (stdout, stderr, kod wyjścia)
fn run(cmd: &mut Command, stdin: &[u8]) -> (String, String, i32) {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut si = child.stdin.take().unwrap();
    let _ = si.write_all(stdin);
    drop(si);
    let o = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.code().unwrap(),
    )
}

/// Wywołanie `sako` z opcjami i plikiem programu, w trybie kompilatora albo `--interpretuj`.
fn sako(
    interp: bool,
    args: &[&str],
    prog: &std::path::Path,
    stdin: &[u8],
) -> (String, String, i32) {
    let mut c = Command::new(SAKO);
    if interp {
        c.arg("--interpretuj");
    }
    c.args(args).arg(prog);
    run(&mut c, stdin)
}

const READ: &str = "CALKOWITE : N\nCZYTAJ : N\nDRUKUJ (3) : N\nLINIA\nKONIEC\n";
const READ2: &str = "CALKOWITE : N,M\nCZYTAJ : N\nCZYTAJ : M\nDRUKUJ (3) : N\nLINIA\nKONIEC\n";
const HELLO: &str = "TEKST :\nAbC ◊ 1\nLINIA\nKONIEC\n";
const HELLO_LOW: &str = "tekst :\nAbC ◊ 1\nlinia\nkoniec\n";

fn both(f: impl Fn(bool)) {
    f(false);
    f(true);
}

#[test]
fn output_in_each_mode() {
    let d = dir("out");
    let p = d.join("h.sako");
    // Domyślny rygor wymaga wielkich liter w źródle.
    std::fs::write(&p, HELLO.replace("AbC", "ABC")).unwrap();
    both(|i| {
        for (mode, want) in [
            ("KW6", "ABC ◊ 1\n"),
            ("Kw6", "ABC ◊ 1\n"),
            ("kw6", "abc ◊ 1\n"),
            ("kW6", "abc ◊ 1\n"),
        ] {
            let (out, err, code) = sako(i, &["--konsola", mode], &p, b"");
            assert_eq!((out.as_str(), code), (want, 0), "{mode} interp={i}: {err}");
        }
        // Domyślnie Kw6.
        let (out, _, code) = sako(i, &[], &p, b"");
        assert_eq!((out.as_str(), code), ("ABC ◊ 1\n", 0));
    });
}

#[test]
fn input_case_rules() {
    let d = dir("in");
    let p = d.join("r.sako");
    std::fs::write(&p, READ).unwrap();
    both(|i| {
        // KW6: tylko wielkie; kw6: tylko małe; Kw6 i kW6: obie.
        let (_, err, code) = sako(i, &["--konsola", "KW6"], &p, b"7 a\n");
        assert_eq!(code, 1, "{err}");
        assert!(
            err.contains("stdin, wiersz 1, kolumna 3: znak „a” niedozwolony przy --konsola KW6 (litery tylko wielkie)"),
            "{err}"
        );
        assert!(!err.contains("koniec danych"), "{err}");
        let (_, err, code) = sako(i, &["--konsola", "kw6"], &p, b"7 A\n");
        assert_eq!(code, 1, "{err}");
        assert!(
            err.contains("niedozwolony przy --konsola kw6 (litery tylko małe)"),
            "{err}"
        );
        for (mode, line) in [
            ("KW6", "7 A\n"),
            ("kw6", "7 a\n"),
            ("Kw6", "7 a\n"),
            ("Kw6", "7 A\n"),
            ("kW6", "7 a\n"),
            ("kW6", "7 A\n"),
        ] {
            let (out, err, code) = sako(i, &["--konsola", mode], &p, line.as_bytes());
            assert_eq!((out.trim(), code), ("7", 0), "{mode} {line:?}: {err}");
        }
    });
}

#[test]
fn input_outside_kw6_is_error_with_position() {
    let d = dir("in-bad");
    let p = d.join("r.sako");
    std::fs::write(&p, READ2).unwrap();
    std::fs::write(d.join("dane.txt"), "7\n8 ą\n").unwrap();
    both(|i| {
        // stdin: wiersz 2, kolumna 3 (po poprawnym wierszu); `×`, tabulator i polska litera.
        for bad in ["ą", "×", "\t", "{"] {
            let data = format!("5\n7 {bad}\n");
            let (_, err, code) = sako(i, &[], &p, data.as_bytes());
            assert_eq!(code, 1, "{bad:?}: {err}");
            assert!(
                err.contains("stdin, wiersz 2, kolumna 3: znak „"),
                "{bad:?}: {err}"
            );
            assert!(err.contains("spoza KW6 (--konsola Kw6)"), "{bad:?}: {err}");
        }
        // Plik -d: komunikat z nazwą pliku.
        let dane = d.join("dane.txt");
        let (out, err, code) = sako(i, &["-d", dane.to_str().unwrap()], &p, b"");
        assert_eq!(code, 1, "{err}");
        assert!(
            err.contains("dane.txt, wiersz 2, kolumna 3: znak „ą” spoza KW6"),
            "{err}"
        );
        assert!(
            !out.contains("koniec danych") && !err.contains("koniec danych"),
            "{err}"
        );
    });
}

#[test]
fn utf8_error_stays_call_error() {
    let d = dir("utf8");
    let p = d.join("r.sako");
    std::fs::write(&p, READ).unwrap();
    let (_, err, code) = sako(false, &[], &p, b"\xe9\n");
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("UTF-8"), "{err}");
}

#[test]
fn default_rigor_rejects_lowercase_polish_tab_and_times() {
    let d = dir("rigor");
    let p = d.join("p.sako");
    both(|i| {
        for (src, ch, hint) in [
            ("K) komentarz\nKONIEC\n", 'k', "litery muszą być wielkie"),
            ("K) KOMENTARZ ą\nKONIEC\n", 'ą', "pisz A◊"),
            ("K) A\tB\nKONIEC\n", '\t', "tabulator"),
            ("CALKOWITE : A\nA = 2 × 3\nKONIEC\n", '×', "pisz ◊"),
        ] {
            std::fs::write(&p, src).unwrap();
            let (out, err, code) = sako(i, &[], &p, b"");
            assert_eq!((out.as_str(), code), ("", 1), "{src:?}: {err}");
            assert!(err.contains("p.sako: wiersz "), "{err}");
            let shown = if ch == '\t' {
                "\\t".to_string()
            } else {
                ch.to_string()
            };
            assert!(
                err.contains(&format!("znak „{shown}” niedozwolony przy --rygor Z:KW6")),
                "{err}"
            );
            assert!(err.contains(hint), "{err}");
        }
        // Pozycja: wiersz 3, kolumna 5.
        std::fs::write(&p, "K) A\nK) B\nK) CCą\nKONIEC\n").unwrap();
        let (_, err, _) = sako(i, &[], &p, b"");
        assert!(err.contains("wiersz 3, kolumna 6: znak „ą”"), "{err}");
    });
}

#[test]
fn rigor_checks_whole_file_including_data_and_text() {
    let d = dir("rigor-all");
    let p = d.join("p.sako");
    std::fs::write(&p, "CZYTAJ : N\nCALKOWITE : N\nDANE\n5 a\nKONIEC\n").unwrap();
    let (_, err, code) = sako(false, &[], &p, b"");
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("wiersz 4, kolumna 3: znak „a”"), "{err}");
    std::fs::write(&p, "TEKST :\nZAŻÓŁĆ\nKONIEC\n").unwrap();
    let (_, err, code) = sako(false, &[], &p, b"");
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("wiersz 2, kolumna 3"), "{err}");
}

#[test]
fn rigor_lowercase_accepts_lowercase_program() {
    let d = dir("rigor-low");
    let p = d.join("l.sako");
    std::fs::write(&p, HELLO_LOW.replace("AbC", "abc")).unwrap();
    both(|i| {
        let (out, err, code) = sako(i, &["--rygor", "Z:kw6"], &p, b"");
        assert_eq!((out.as_str(), code), ("ABC ◊ 1\n", 0), "{err}");
        let (out, _, code) = sako(i, &["--rygor", "Z:kw6", "--konsola", "kw6"], &p, b"");
        assert_eq!((out.as_str(), code), ("abc ◊ 1\n", 0));
        // Wielka litera przy Z:kw6 to błąd.
        std::fs::write(d.join("m.sako"), "tekst :\nAbc\nkoniec\n").unwrap();
        let (_, err, code) = sako(i, &["--rygor", "Z:kw6"], &d.join("m.sako"), b"");
        assert_eq!(code, 1, "{err}");
        assert!(
            err.contains("niedozwolony przy --rygor Z:kw6 (litery muszą być małe)"),
            "{err}"
        );
    });
}

#[test]
fn bad_option_values_are_call_errors() {
    let d = dir("bad");
    let p = d.join("p.sako");
    std::fs::write(&p, "KONIEC\n").unwrap();
    for (opt, val, want) in [
        ("--konsola", "kw", "KW6, Kw6, kW6, kw6"),
        ("--konsola", "Dw2", "zły tryb konsoli"),
        ("--konsola", "KW6 ", "zły tryb konsoli"),
        ("--rygor", "KW6", "zły rygor"),
        ("--rygor", "Z:Kw6", "Z:KW6 albo Z:kw6"),
        ("--rygor", "Q:KW6", "nieznany przełącznik"),
        ("--rygor", "Z:KW6,Z:kw6", "dwa razy"),
    ] {
        let (_, err, code) = sako(false, &[opt, val], &p, b"");
        assert_eq!(code, 2, "{opt} {val}: {err}");
        assert!(err.contains(want), "{opt} {val}: {err}");
    }
    let (_, err, code) = sako(false, &["--konsola"], &p, b"");
    assert_eq!(code, 2, "{err}");
}

#[test]
fn ini_keys_and_cli_precedence() {
    let d = dir("ini");
    let p = d.join("h.sako");
    std::fs::write(&p, HELLO.replace("AbC", "ABC")).unwrap();
    let m = d.join("m.ini");
    std::fs::write(&m, "konsola = kw6\n").unwrap();
    let (out, err, code) = sako(false, &["-m", m.to_str().unwrap()], &p, b"");
    assert_eq!((out.as_str(), code), ("abc ◊ 1\n", 0), "{err}");
    // CLI wygrywa z ini.
    let (out, _, _) = sako(
        false,
        &["-m", m.to_str().unwrap(), "--konsola", "KW6"],
        &p,
        b"",
    );
    assert_eq!(out, "ABC ◊ 1\n");
    // rygor z ini; CLI wygrywa.
    std::fs::write(&m, "rygor = Z:kw6\n").unwrap();
    let (_, err, code) = sako(false, &["-m", m.to_str().unwrap()], &p, b"");
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("--rygor Z:kw6"), "{err}");
    let (_, err, code) = sako(
        false,
        &["-m", m.to_str().unwrap(), "--rygor", "Z:KW6"],
        &p,
        b"",
    );
    assert_eq!(code, 0, "{err}");
    // Złe wartości w ini: komunikat z nazwą pliku, kod 2; klucze są znane (bez ostrzeżenia).
    for (line, want) in [
        ("konsola = Dw2", "m.ini: konsola"),
        ("rygor = KW6", "m.ini: rygor"),
    ] {
        std::fs::write(&m, format!("{line}\n")).unwrap();
        let (_, err, code) = sako(false, &["-m", m.to_str().unwrap()], &p, b"");
        assert_eq!(code, 2, "{err}");
        assert!(err.contains(want), "{err}");
    }
    std::fs::write(&m, "konsola = kW6\nrygor = Z:KW6\n").unwrap();
    let (_, err, code) = sako(false, &["-m", m.to_str().unwrap()], &p, b"");
    assert_eq!(code, 0, "{err}");
    assert!(!err.contains("nieznany klucz"), "{err}");
}

#[test]
fn check_only() {
    let d = dir("check");
    let ok = d.join("ok.sako");
    std::fs::write(&ok, READ).unwrap();
    both(|i| {
        // Poprawny: kod 0, pusty stdout, nie czeka na dane (stdin to terminal-potok, którego nikt nie zamyka).
        let mut c = Command::new(SAKO);
        if i {
            c.arg("--interpretuj");
        }
        let mut child = c
            .arg("--sprawdz")
            .arg(&ok)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _stdin = child.stdin.take();
        let o = child.wait_with_output().unwrap();
        assert_eq!(
            o.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(o.stdout.is_empty() && o.stderr.is_empty());
        // Błąd składni i rygoru: 1.
        std::fs::write(d.join("syn.sako"), "CALKOWITE : \nA = = 2\nKONIEC\n").unwrap();
        let (out, err, code) = sako(i, &["--sprawdz"], &d.join("syn.sako"), b"");
        assert_eq!((out.as_str(), code), ("", 1), "{err}");
        std::fs::write(d.join("low.sako"), "k) a\nKONIEC\n").unwrap();
        let (out, err, code) = sako(i, &["--sprawdz"], &d.join("low.sako"), b"");
        assert_eq!((out.as_str(), code), ("", 1), "{err}");
        assert!(err.contains("--rygor"), "{err}");
        // Złe wywołanie: brak pliku programu.
        let (_, _, code) = run(Command::new(SAKO).arg("--sprawdz"), b"");
        assert_eq!(code, 2);
        // Dane nie są czytane: zły UTF-8 w -d nie przeszkadza.
        std::fs::write(d.join("bad.txt"), b"\xe9\n").unwrap();
        let (out, err, code) = sako(
            i,
            &["--sprawdz", "-d", d.join("bad.txt").to_str().unwrap()],
            &ok,
            b"",
        );
        assert_eq!((out.as_str(), code), ("", 0), "{err}");
    });
    // Z -z albo --do-sas: błąd wywołania.
    let exe = d.join("prog");
    let (_, err, code) = sako(false, &["--sprawdz", "-z", exe.to_str().unwrap()], &ok, b"");
    assert_eq!(code, 2, "{err}");
    assert!(!exe.exists());
    let sas = d.join("l.sas");
    let (_, err, code) = sako(
        false,
        &["--sprawdz", "--do-sas", sas.to_str().unwrap()],
        &ok,
        b"",
    );
    assert_eq!(code, 2, "{err}");
    assert!(!sas.exists());
}

#[test]
fn bundle_stores_console_mode_and_checks_rigor() {
    let d = dir("bundle");
    let p = d.join("h.sako");
    std::fs::write(&p, HELLO.replace("AbC", "ABC")).unwrap();
    let exe = d.join("prog");
    let (_, err, code) = sako(
        false,
        &["--konsola", "kw6", "-z", exe.to_str().unwrap()],
        &p,
        b"",
    );
    assert_eq!(code, 0, "{err}");
    let (out, err, code) = run(&mut Command::new(&exe), b"");
    assert_eq!((out.as_str(), code), ("abc ◊ 1\n", 0), "{err}");
    // Bez opcji: tryb domyślny.
    let exe2 = d.join("prog2");
    let (_, err, code) = sako(false, &["-z", exe2.to_str().unwrap()], &p, b"");
    assert_eq!(code, 0, "{err}");
    let (out, _, _) = run(&mut Command::new(&exe2), b"");
    assert_eq!(out, "ABC ◊ 1\n");
    // Dane z -d zapisane w pliku są sprawdzane trybem z ładunku.
    let r = d.join("r.sako");
    std::fs::write(&r, READ).unwrap();
    std::fs::write(d.join("dane.txt"), "7 a\n").unwrap();
    let exe3 = d.join("prog3");
    let dane = d.join("dane.txt");
    let args = [
        "--konsola",
        "KW6",
        "-d",
        dane.to_str().unwrap(),
        "-z",
        exe3.to_str().unwrap(),
    ];
    let (_, err, code) = sako(false, &args, &r, b"");
    assert_eq!(code, 0, "{err}");
    let (_, err, code) = run(&mut Command::new(&exe3), b"");
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains("znak „a” niedozwolony przy --konsola KW6"),
        "{err}"
    );
    // Rygor przy budowaniu: błąd jak inne błędy budowania (kod 2).
    std::fs::write(d.join("low.sako"), "k) a\nKONIEC\n").unwrap();
    let (_, err, code) = sako(
        false,
        &["-z", exe.to_str().unwrap()],
        &d.join("low.sako"),
        b"",
    );
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("--rygor Z:KW6"), "{err}");
}

#[test]
fn help_topics() {
    for (topic, start, word) in [
        ("konsola", "Konsola (--konsola)", "kW6"),
        ("--rygor", "Rygor źródła (--rygor)", "Z:kw6"),
        ("sprawdz", "Sprawdzanie (--sprawdz)", "--interpretuj"),
    ] {
        let (out, _, code) = run(Command::new(SAKO).args(["--pomoc", topic]), b"");
        assert_eq!(code, 0);
        assert!(out.starts_with(start) && out.contains(word), "{out}");
    }
    let (en, _, _) = run(Command::new(SAKO).args(["--help", "konsola"]), b"");
    assert!(en.starts_with("Console (--konsola)"), "{en}");
    let (short, _, _) = run(Command::new(SAKO).arg("--pomoc"), b"");
    for s in ["--konsola TRYB", "--rygor Z:KW6|Z:kw6", "--sprawdz"] {
        assert!(short.contains(s), "brak „{s}”");
    }
    let (full, _, _) = run(Command::new(SAKO).args(["--pomoc", "--"]), b"");
    assert!(!full.contains("BOM") && full.contains("Rygor źródła"));
}

#[test]
fn prompt_visible_before_reading_stdin() {
    // Zachęta bez LINIA (TEKST, potem CZYTAJ) ma być na stdout, zanim program zaczeka na dane.
    use std::io::Read;
    use std::time::Duration;
    let d = dir("zacheta");
    let p = d.join("p.sako");
    std::fs::write(
        &p,
        "CALKOWITE : X\nTEKST\nPODAJ A\nCZYTAJ : X\nDRUKUJ (3) : X\nLINIA\nKONIEC\n",
    )
    .unwrap();
    both(|interp| {
        let mut c = Command::new(SAKO);
        if interp {
            c.arg("--interpretuj");
        }
        let mut child = c
            .arg(&p)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut out = child.stdout.take().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (mut got, mut buf) = (Vec::new(), [0u8; 64]);
            while !got.ends_with(b"PODAJ A") {
                match out.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => got.extend_from_slice(&buf[..n]),
                }
            }
            let _ = tx.send(got);
            let mut rest = Vec::new();
            let _ = out.read_to_end(&mut rest);
            let _ = tx.send(rest);
        });
        // Dane podajemy dopiero po zobaczeniu zachęty.
        let prompt = match rx.recv_timeout(Duration::from_secs(10)) {
            Ok(p) => p,
            Err(_) => {
                let _ = child.kill();
                panic!("interp={interp}: zachęta nie pojawiła się przed czekaniem na dane");
            }
        };
        assert_eq!(
            String::from_utf8_lossy(&prompt),
            "PODAJ A",
            "interp={interp}"
        );
        let mut si = child.stdin.take().unwrap();
        si.write_all(b"5\n").unwrap();
        drop(si);
        let rest = rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(String::from_utf8_lossy(&rest), "   5\n", "interp={interp}");
        assert!(child.wait().unwrap().success(), "interp={interp}");
    });
}
