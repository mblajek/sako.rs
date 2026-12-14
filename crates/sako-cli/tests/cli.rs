//! Testy end-to-end CLI: błędy miękkie, dane (UTF-8, BOM), limity (`--limit`, `-b`), `-z` i `sako.ini`.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const SAKO: &str = env!("CARGO_BIN_EXE_sako");

fn dir(name: &str) -> PathBuf {
    let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/cli-test")
        .join(name);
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

const READ: &str = "CALKOWITE : N\nCZYTAJ : N\nDRUKUJ (3) : N\nLINIA\nKONIEC\n";

#[test]
fn soft_errors_on_stderr_exit_zero() {
    // 10 §3.2: XZ (zbiór nie znaleziony) to błąd miękki: program liczy dalej, kod wyjścia 0.
    let d = dir("soft");
    std::fs::write(
        d.join("p.sako"),
        "ZNAJDZ 0 : NIMA\nDRUKUJ (2) : CHR(0)\nLINIA\nKONIEC\n",
    )
    .unwrap();
    let (out, err, code) = run(Command::new(SAKO).arg(d.join("p.sako")), b"");
    assert_eq!(code, 0, "{err}");
    assert!(out.contains('1') || out.contains('3'), "{out}");
    assert!(
        err.contains(&format!("{} XZ (wiersz 1)", "*".repeat(64))),
        "{err}"
    );
}

#[test]
fn invalid_utf8_data_is_call_error() {
    let d = dir("utf8");
    std::fs::write(d.join("p.sako"), READ).unwrap();
    std::fs::write(d.join("bad.txt"), b"\xe9\n7\n").unwrap();
    let mut c = Command::new(SAKO);
    c.arg("-d").arg(d.join("bad.txt")).arg(d.join("p.sako"));
    let (_, err, code) = run(&mut c, b"");
    assert_eq!(code, 2);
    assert!(err.contains("UTF-8"), "{err}");
    // To samo na stdin.
    let (_, err, code) = run(Command::new(SAKO).arg(d.join("p.sako")), b"\xe9\n");
    assert_eq!(code, 2);
    assert!(err.contains("stdin") && err.contains("UTF-8"), "{err}");
}

#[test]
fn bom_in_data_is_stripped() {
    let d = dir("bom");
    std::fs::write(d.join("p.sako"), READ).unwrap();
    std::fs::write(d.join("d.txt"), b"\xef\xbb\xbf42\n").unwrap();
    let (out, err, code) = run(
        Command::new(SAKO)
            .arg("-d")
            .arg(d.join("d.txt"))
            .arg(d.join("p.sako")),
        b"",
    );
    assert_eq!((code, out.trim()), (0, "42"), "{err}");
    assert!(!err.contains("**"), "{err}");
    let (out, _, code) = run(Command::new(SAKO).arg(d.join("p.sako")), b"\xef\xbb\xbf7\n");
    assert_eq!((code, out.trim()), (0, "7"));
}

#[test]
fn step_limit_option_ini_and_bundle() {
    let d = dir("steps");
    std::fs::write(d.join("loop.sako"), "1) SKOCZ DO 1\nKONIEC\n").unwrap();
    let p = d.join("loop.sako");
    let (_, err, code) = run(Command::new(SAKO).args(["--limit", "K:1000"]).arg(&p), b"");
    assert_eq!(code, 1);
    assert!(err.contains("limit 1000 kroków"), "{err}");
    // `limit=` w sako.ini
    std::fs::write(d.join("m.ini"), "limit = K:500\n").unwrap();
    let (_, err, code) = run(
        Command::new(SAKO).arg("-m").arg(d.join("m.ini")).arg(&p),
        b"",
    );
    assert_eq!(code, 1);
    assert!(err.contains("limit 500 kroków"), "{err}");
    // opcja ma pierwszeństwo przed plikiem
    let (_, err, _) = run(
        Command::new(SAKO)
            .arg("-m")
            .arg(d.join("m.ini"))
            .args(["--limit", "K:700"])
            .arg(&p),
        b"",
    );
    assert!(err.contains("limit 700 kroków"), "{err}");
    // wbudowany w plik `-z`
    let exe = d.join("loop");
    let (_, err, code) = run(
        Command::new(SAKO)
            .arg("-z")
            .arg(&exe)
            .args(["--limit", "K:300"])
            .arg(&p),
        b"",
    );
    assert_eq!(code, 0, "{err}");
    let (_, err, code) = run(&mut Command::new(&exe), b"");
    assert_eq!(code, 1);
    assert!(err.contains("limit 300 kroków"), "{err}");
    // argumenty zbudowanego pliku są ignorowane
    let (_, err, _) = run(Command::new(&exe).args(["--limit", "K:400"]), b"");
    assert!(err.contains("limit 300 kroków"), "{err}");
    // usunięty alias `--kroki` i stary klucz `kroki=`
    let (_, _, code) = run(Command::new(SAKO).args(["--kroki", "5"]).arg(&p), b"");
    assert_eq!(code, 2);
}

#[test]
fn limit_option_time_steps_ini_and_bundle() {
    let d = dir("limit");
    std::fs::write(d.join("loop.sako"), "1) SKOCZ DO 1\nKONIEC\n").unwrap();
    let p = d.join("loop.sako");
    // K: z przyrostkiem
    let (_, err, code) = run(Command::new(SAKO).args(["--limit", "K:20k"]).arg(&p), b"");
    assert_eq!(code, 1);
    assert!(err.contains("limit 20000 kroków"), "{err}");
    // czas: pętla nieskończona kończy się w rozsądnym czasie
    let t = std::time::Instant::now();
    let (_, err, code) = run(Command::new(SAKO).args(["--limit", "S:300m"]).arg(&p), b"");
    assert_eq!(code, 1);
    assert!(err.contains("przekroczono limit czasu 0.3 s"), "{err}");
    assert!(t.elapsed().as_secs_f64() < 10.0);
    // dwa limity: pierwszy, który padnie, kończy
    let (_, err, _) = run(
        Command::new(SAKO)
            .args(["--limit", "S:30", "--limit", "K:5k"])
            .arg(&p),
        b"",
    );
    assert!(err.contains("limit 5000 kroków"), "{err}");
    // POST MORTEM: przyczyna 513 także dla czasu
    let (out, _, _) = run(
        Command::new(SAKO)
            .args(["--limit", "S:200m", "--postmortem"])
            .arg(&p),
        b"",
    );
    assert!(out.contains("513"), "{out}");
    // `limit=` w ini (kilka wartości), opcja nadpisuje składnik
    std::fs::write(d.join("m.ini"), "limit = S:30, K:20k\n").unwrap();
    let m = d.join("m.ini");
    let (_, err, _) = run(Command::new(SAKO).arg("-m").arg(&m).arg(&p), b"");
    assert!(err.contains("limit 20000 kroków"), "{err}");
    let (_, err, _) = run(
        Command::new(SAKO)
            .arg("-m")
            .arg(&m)
            .args(["--limit", "S:200m,K:0"])
            .arg(&p),
        b"",
    );
    assert!(err.contains("limit czasu 0.2 s"), "{err}");
    // -z: limit wbudowany i nadpisywany
    let exe = d.join("loop");
    let (_, err, code) = run(
        Command::new(SAKO)
            .arg("-z")
            .arg(&exe)
            .args(["--limit", "K:2k"])
            .arg(&p),
        b"",
    );
    assert_eq!(code, 0, "{err}");
    let (_, err, _) = run(&mut Command::new(&exe), b"");
    assert!(err.contains("limit 2000 kroków"), "{err}");
    // argumenty zbudowanego pliku są ignorowane
    let (_, err, _) = run(Command::new(&exe).args(["--limit", "K:1M"]), b"");
    assert!(err.contains("limit 2000 kroków"), "{err}");
    // błędy składni: kod 2 i jasny komunikat
    for bad in ["20k", "X:1", "K:abc", "S:-1", "S:x"] {
        let (_, err, code) = run(Command::new(SAKO).args(["--limit", bad]).arg(&p), b"");
        assert_eq!(code, 2, "{bad}");
        assert!(err.contains("zły limit"), "{err}");
    }
}

#[test]
fn drum_size_limit() {
    let d = dir("drum");
    std::fs::write(d.join("p.sako"), "KONIEC\n").unwrap();
    let (_, err, code) = run(
        Command::new(SAKO)
            .args(["-b", "4000000000k"])
            .arg(d.join("p.sako")),
        b"",
    );
    assert_eq!(code, 2);
    assert!(err.contains("pojemność"), "{err}");
}

#[test]
fn bundle_refuses_to_overwrite_inputs_and_detects_damage() {
    let d = dir("z");
    let p = d.join("p.sako");
    std::fs::write(&p, "KONIEC\n").unwrap();
    let (_, err, code) = run(Command::new(SAKO).arg("-z").arg(&p).arg(&p), b"");
    assert_eq!(code, 2);
    assert!(err.contains("wejściowym"), "{err}");
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "KONIEC\n");
    // uszkodzony plik wykonywalny (dopisany bajt) daje błąd, nie zwykłe `sako`
    let exe = d.join("prog");
    let (_, _, code) = run(Command::new(SAKO).arg("-z").arg(&exe).arg(&p), b"");
    assert_eq!(code, 0);
    let mut bytes = std::fs::read(&exe).unwrap();
    bytes.push(b'\n');
    std::fs::write(&exe, &bytes).unwrap();
    let (_, err, code) = run(&mut Command::new(&exe), b"");
    assert_eq!(code, 2);
    assert!(err.contains("uszkodzony"), "{err}");
}

#[test]
fn ini_bom_hash_unknown_key_and_bad_postmortem() {
    let d = dir("ini");
    let p = d.join("p.sako");
    std::fs::write(&p, "KONIEC\n").unwrap();
    std::fs::write(d.join("a.ini"), "\u{feff}beben = 100:out#1.bin\nbeb = 5\n").unwrap();
    let mut c = Command::new(SAKO);
    c.current_dir(&d).args(["-m", "a.ini", "p.sako"]);
    let (_, err, code) = run(&mut c, b"");
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("nieznany klucz „beb”"), "{err}");
    assert!(d.join("out#1.bin").exists() || !d.join("out").exists());
    std::fs::write(d.join("b.ini"), "postmortem = yess\n").unwrap();
    let (_, err, code) = run(
        Command::new(SAKO).arg("-m").arg(d.join("b.ini")).arg(&p),
        b"",
    );
    assert_eq!(code, 2);
    assert!(err.contains("postmortem"), "{err}");
}

/// Review IR 1: `SUM` zagnieżdżone liczy kroki, więc `K:` i `S:` je zatrzymują.
#[test]
fn limits_stop_nested_sum() {
    let d = dir("sum");
    let p = d.join("t06.sako");
    std::fs::write(
        &p,
        "CALKOWITE : I,J,S\nS=SUM(I,8000000,SUM(J,8000000,J))\nDRUKUJ (4) : S\nLINIA\nSTOP NASTEPNY\nKONIEC\n",
    )
    .unwrap();
    let (_, err, code) = run(Command::new(SAKO).args(["--limit", "K:1000"]).arg(&p), b"");
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("limit 1000 kroków"), "{err}");
    let t = std::time::Instant::now();
    let (_, err, code) = run(Command::new(SAKO).args(["--limit", "S:500m"]).arg(&p), b"");
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("przekroczono limit czasu"), "{err}");
    assert!(t.elapsed().as_secs_f64() < 20.0);
}

/// Review IR 2: czekanie na wejście nie wlicza się do limitu czasu.
#[test]
fn time_limit_ignores_waiting_for_input() {
    let d = dir("wait_input");
    let p = d.join("t07.sako");
    std::fs::write(
        &p,
        "CALKOWITE : I,N,S\nCZYTAJ : N\nS=0\n*) S=S+1\nPOWTORZ : I=1(1)N\nDRUKUJ (6) : S\nLINIA\nSTOP NASTEPNY\nKONIEC\n",
    )
    .unwrap();
    let mut child = Command::new(SAKO)
        .args(["--limit", "S:1"])
        .arg(&p)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut si = child.stdin.take().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(2500));
    si.write_all(b"200000\n").unwrap();
    drop(si);
    let o = child.wait_with_output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(0), "{err}");
}

/// Review IR 4: `limit=5` w ini i `K:3m` / powtórzony rodzaj.
#[test]
fn limit_syntax_in_ini_is_strict() {
    let d = dir("limit_strict");
    let p = d.join("p.sako");
    std::fs::write(&p, "KONIEC\n").unwrap();
    for (ini, ok) in [
        ("limit = 5\n", false),
        ("limit = K:3m\n", true),
        ("limit = S:1,S:2\n", false),
    ] {
        std::fs::write(d.join("m.ini"), ini).unwrap();
        let (_, err, code) = run(
            Command::new(SAKO).arg("-m").arg(d.join("m.ini")).arg(&p),
            b"",
        );
        assert_eq!(code == 0, ok, "{ini}: {err}");
        if !ok {
            assert!(err.contains("zły limit"), "{err}");
        }
    }
}

/// Tryb domyślny (kompilator, kod ZAM-41; `-k` bez skutku), `--do-sas` zapisuje listing;
/// zdanie spoza K3 daje kod wyjścia 3 (docs/kompilator.md, etap K3).
#[test]
fn compile_option_and_sas_listing() {
    let d = dir("kompiluj");
    let p = d.join("p.sako");
    std::fs::write(
        &p,
        "CALKOWITE : A,B\nA=6\nB=A◊7-2\nDRUKUJ (3) : B\nLINIA\nSTOP 1\nKONIEC\n",
    )
    .unwrap();
    let (plain, _, code) = run(Command::new(SAKO).arg(&p), b"");
    assert_eq!(code, 0);
    let (out, err, code) = run(Command::new(SAKO).arg("-k").arg(&p), b"");
    assert_eq!((code, &out), (0, &plain), "{err}");
    assert!(out.contains("40"), "{out}");
    let sas = d.join("p.sas");
    let (out, err, code) = run(Command::new(SAKO).arg("--do-sas").arg(&sas).arg(&p), b"");
    assert_eq!((code, &out), (0, &plain), "{err}");
    let l = std::fs::read_to_string(&sas).unwrap();
    assert!(l.contains("MNM") && l.contains("SSL"), "{l}");
}

/// Nieobsługiwane w czasie wykonania (wstawka SAS skacze do SO) to nie odmowa kompilatora: bez
/// podpowiedzi o `--interpretuj`, bo interpreter zgłasza to samo.
#[test]
fn runtime_unsupported_has_no_interpreter_hint() {
    let d = dir("bez-podpowiedzi");
    let p = d.join("so.sako");
    std::fs::write(
        &p,
        "CALKOWITE : X\nX = 35\nJEZYK SAS : X\n  SKO X*\nJEZYK SAKO\nKONIEC\n",
    )
    .unwrap();
    for mode in [None, Some("--interpretuj")] {
        let mut c = Command::new(SAKO);
        c.args(mode).arg(&p);
        let (_, err, code) = run(&mut c, b"");
        assert_eq!(code, 3, "{err}");
        assert!(
            err.contains("wejście do systemu operacyjnego (adres 35)"),
            "{err}"
        );
        assert!(!err.contains("--interpretuj"), "{err}");
    }
}

/// Program za duży dla pamięci ZAM-41 (blok 40000 słów): kompilator odmawia, interpreter nie.
const TOO_BIG: &str =
    "CALKOWITE : I\nBLOK (40000) : T\nT(5) = 7\nI = T(5)\nDRUKUJ (3) : I\nLINIA\nKONIEC\n";

/// Tryb domyślny to kompilacja (odmowa kompilatora z podpowiedzią), `--interpretuj` wykonuje
/// interpreterem, `-k` jest przyjmowane bez skutku, `--do-sas` z `--interpretuj` to błąd wywołania.
#[test]
fn default_mode_compiles_and_interpretuj_interprets() {
    let d = dir("tryby");
    let p = d.join("duzy.sako");
    std::fs::write(&p, TOO_BIG).unwrap();
    let (_, err, code) = run(Command::new(SAKO).arg(&p), b"");
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("nie mieści się"), "{err}");
    assert!(err.trim_end().ends_with("--interpretuj."), "{err}");
    // `-k` bez skutku: ta sama odmowa
    let (_, err_k, code) = run(Command::new(SAKO).arg("-k").arg(&p), b"");
    assert_eq!((code, &err_k), (1, &err));
    let (out, err, code) = run(Command::new(SAKO).arg("--interpretuj").arg(&p), b"");
    assert_eq!((code, out.trim()), (0, "7"), "{err}");
    // `--do-sas` wymusza kompilację
    let sas = d.join("x.sas");
    let (_, err, code) = run(
        Command::new(SAKO)
            .arg("--interpretuj")
            .arg("--do-sas")
            .arg(&sas)
            .arg(&p),
        b"",
    );
    assert_eq!(code, 2, "{err}");
    assert!(!sas.exists());
    // `-z`: domyślnie `SAKOEXE2`, z `--interpretuj` `SAKOEXE1`
    let q = d.join("q.sako");
    std::fs::write(&q, "CALKOWITE : A\nA = 4\nDRUKUJ (3) : A\nLINIA\nKONIEC\n").unwrap();
    for (flags, marker) in [(&[][..], "SAKOEXE2"), (&["--interpretuj"][..], "SAKOEXE1")] {
        let exe = d.join("exe");
        let (_, err, code) = run(
            Command::new(SAKO).arg("-z").arg(&exe).args(flags).arg(&q),
            b"",
        );
        assert_eq!(code, 0, "{err}");
        let bytes = std::fs::read(&exe).unwrap();
        assert_eq!(&bytes[bytes.len() - 8..], marker.as_bytes());
        let (out, _, code) = run(&mut Command::new(&exe), b"");
        assert_eq!((code, out.trim()), (0, "4"));
    }
    // `-z` z odmową kompilatora: błąd z podpowiedzią, brak pliku
    let exe = d.join("duzy_exe");
    let (_, err, code) = run(Command::new(SAKO).arg("-z").arg(&exe).arg(&p), b"");
    assert_eq!(code, 2);
    assert!(err.contains("--interpretuj"), "{err}");
    assert!(!exe.exists());
}

fn assert_full(out: &str) {
    for s in [
        "Uruchamianie",
        "Dane i wydruk",
        "Bęben",
        "Taśmy",
        "Limity",
        "Plik wykonywalny",
        "Tryby",
        "Plik sako.ini",
        "tasma_h",
        "klucze",
    ] {
        assert!(out.contains(s), "brak „{s}”");
    }
}

#[test]
fn help_version_and_unknown_options() {
    let d = dir("pomoc");
    let p = d.join("p.sako");
    std::fs::write(&p, "KONIEC\n").unwrap();
    // --pomoc: jeden ekran
    let (short, _, code) = run(Command::new(SAKO).arg("--pomoc"), b"");
    assert_eq!(code, 0);
    assert!(short.starts_with("sako [...] program.sako\nDomyślnie:"));
    assert!(short.lines().count() <= 30, "{}", short.lines().count());
    for s in [
        "--do-sas",
        "--maszyna",
        "--limit S:N,K:N,C:N",
        "--klucze 1,5,7",
        "--pomoc --",
    ] {
        assert!(short.contains(s), "brak „{s}”");
    }
    // pełna pomoc: `--`; dawne `wszystko` i `*` to nieznany temat
    let (out, _, code) = run(Command::new(SAKO).args(["--pomoc", "--"]), b"");
    assert_eq!(code, 0);
    assert_full(&out);
    for w in ["wszystko", "*"] {
        let (out, err, code) = run(Command::new(SAKO).args(["--pomoc", w]), b"");
        assert_eq!((code, out.as_str()), (2, ""));
        assert!(err.contains("nieznany temat"), "{err}");
    }
    let (k, _, _) = run(Command::new(SAKO).args(["--pomoc", "--klucze"]), b"");
    let (k2, _, _) = run(Command::new(SAKO).args(["--pomoc", "klucze"]), b"");
    assert!(k.starts_with("Klucze stolika") && k == k2, "{k}");
    let (b1, _, _) = run(Command::new(SAKO).args(["--pomoc", "beben"]), b"");
    let (b2, _, _) = run(Command::new(SAKO).args(["--pomoc", "--beben"]), b"");
    let (b3, _, _) = run(Command::new(SAKO).args(["--pomoc", "-b"]), b"");
    assert!(b1.starts_with("Bęben") && b1 == b2 && b1 == b3, "{b1}");
    let (lim, _, _) = run(Command::new(SAKO).args(["--pomoc", "limit"]), b"");
    assert!(lim.contains("S:500m") && lim.contains("zeruje"), "{lim}");
    let out = {
        let (out, _, _) = run(Command::new(SAKO).args(["--pomoc", "--"]), b"");
        out
    };
    assert!(!out.contains("--czekaj") && !out.contains("--sas"));
    // jedna sekcja: po opcji i po nazwie (też bez polskich znaków)
    let (t_opt, _, code) = run(Command::new(SAKO).args(["--pomoc", "-t"]), b"");
    assert_eq!(code, 0);
    assert!(
        t_opt.starts_with("Taśmy") && !t_opt.contains("Limity"),
        "{t_opt}"
    );
    let (t_name, _, _) = run(Command::new(SAKO).args(["--pomoc", "tasmy"]), b"");
    assert_eq!(t_name, t_opt);
    let (ini, _, _) = run(Command::new(SAKO).args(["--pomoc", "ini"]), b"");
    assert!(
        ini.starts_with("Plik sako.ini") && ini.contains("postmortem"),
        "{ini}"
    );
    // nieznany temat: lista tematów, kod 2
    let (out, err, code) = run(Command::new(SAKO).args(["--pomoc", "nieznany"]), b"");
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(
        err.contains("nieznany temat") && err.contains("tasmy"),
        "{err}"
    );
    // --help: ta sama pomoc po angielsku (krótka, temat, wszystko)
    let (en, _, code) = run(Command::new(SAKO).arg("--help"), b"");
    assert_eq!(code, 0);
    assert!(en.starts_with("sako [...] program.sako") && en.contains("Data and devices"));
    assert!(!en.contains("Uruchamianie") && en.lines().count() <= 30);
    let (en, _, _) = run(Command::new(SAKO).args(["--help", "--"]), b"");
    assert!(en.contains("Running") && en.contains("Tapes") && en.contains("Executable file"));
    let (en, _, _) = run(Command::new(SAKO).args(["--help", "beben"]), b"");
    assert!(en.starts_with("Drum"), "{en}");
    // `-h` to nieznana opcja
    let (_, err, code) = run(Command::new(SAKO).arg("-h").arg(&p), b"");
    assert_eq!(code, 2);
    assert!(err.contains("nieznana opcja -h"), "{err}");
    // bez argumentów: dokładny tekst, kod 2
    let (out, err, code) = run(&mut Command::new(SAKO), b"");
    assert_eq!((code, out.as_str()), (2, ""));
    assert_eq!(
        err,
        "sako [...] program.sako\n  --help   help\n  --pomoc  pomoc\n"
    );
    // --wersja: w pierwszym wierszu sama liczba
    let (out, _, code) = run(Command::new(SAKO).arg("--wersja"), b"");
    assert_eq!(code, 0);
    assert_eq!(out.lines().next().unwrap(), env!("CARGO_PKG_VERSION"));
    assert_eq!(out.lines().count(), 1);
}

/// Zachowanie specyficzne dla interpretera (limit kroków liczy zdania), jawnie `--interpretuj`.
#[test]
fn interpreter_step_limit_counts_statements() {
    let d = dir("interp_steps");
    let p = d.join("loop.sako");
    std::fs::write(&p, "1) SKOCZ DO 1\nKONIEC\n").unwrap();
    let (_, err, code) = run(
        Command::new(SAKO)
            .args(["--interpretuj", "--limit", "K:1000"])
            .arg(&p),
        b"",
    );
    assert_eq!(code, 1);
    assert!(err.contains("limit 1000 kroków"), "{err}");
}

/// `--limit` jako lista, `S:500m`, ułamek w `S:` to błąd z podpowiedzią, stare opcje zniknęły.
#[test]
fn limit_list_milliseconds_and_removed_options() {
    let d = dir("limit_list");
    let p = d.join("loop.sako");
    std::fs::write(&p, "1) SKOCZ DO 1\nKONIEC\n").unwrap();
    let (_, err, code) = run(
        Command::new(SAKO)
            .args(["--limit", "S:30,K:7k,C:2"])
            .arg(&p),
        b"",
    );
    assert_eq!(code, 1);
    assert!(err.contains("limit 7000 kroków"), "{err}");
    let (_, err, code) = run(Command::new(SAKO).args(["--limit", "S:500m"]).arg(&p), b"");
    assert_eq!(code, 1);
    assert!(err.contains("limit czasu 0.5 s"), "{err}");
    let (_, err, code) = run(Command::new(SAKO).args(["--limit", "S:0.5"]).arg(&p), b"");
    assert_eq!(code, 2);
    assert!(err.contains("S:500m"), "{err}");
    for old in [["--czekaj", "1"], ["--sas", "x.sas"]] {
        let (_, err, code) = run(Command::new(SAKO).args(old).arg(&p), b"");
        assert_eq!(code, 2, "{old:?}");
        assert!(err.contains("nieznana opcja"), "{err}");
    }
}

/// Zerowanie limitów tylko przy terminalu: z potoku (jak CGI) ani z `-d` nie zeruje.
#[test]
fn stdin_pipe_does_not_reset_step_limits() {
    let d = dir("stdin_reset");
    let p = d.join("p.sako");
    // trzy liczby, między nimi pętla ok. 3000 powtórzeń
    std::fs::write(
        &p,
        "CALKOWITE : A,I,S\nS=0\nCZYTAJ : A\n*) S=S+A\nPOWTORZ : I=1(1)3000\nCZYTAJ : A\n*) S=S+A\nPOWTORZ : I=1(1)3000\nCZYTAJ : A\n*) S=S+A\nPOWTORZ : I=1(1)3000\nDRUKUJ (6) : S\nLINIA\nKONIEC\n",
    )
    .unwrap();
    let steps = |k: &str, data: &[u8]| run(Command::new(SAKO).args(["--limit", k]).arg(&p), data);
    // odcinek między odczytami zajmuje 20–40 tys. kroków, a suma trzech ponad 40 tys.
    let (out, err, code) = steps("K:0", b"1\n2\n3\n");
    assert_eq!((code, out.trim()), (0, "18000"), "{err}");
    // potok (nie terminal): limit obejmuje cały przebieg, suma przekracza K:40000
    let (_, err, code) = steps("K:40000", b"1\n2\n3\n");
    assert_eq!(code, 1, "potok nie zeruje: {err}");
    assert!(err.contains("limit 40000 kroków"), "{err}");
    // te same dane z pliku -d: bez zerowania, suma przekracza K:40000
    let data = d.join("d.txt");
    std::fs::write(&data, "1\n2\n3\n").unwrap();
    let (_, err, code) = run(
        Command::new(SAKO)
            .args(["--limit", "K:40000", "-d"])
            .arg(&data)
            .arg(&p),
        b"",
    );
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("limit 40000 kroków"), "{err}");
}

/// `postmortem` w ini: tylko `tak` / `nie`; `-m` i `--maszyna` to ta sama opcja.
#[test]
fn ini_postmortem_tak_nie_and_machine_option() {
    let d = dir("ini_pm");
    let p = d.join("p.sako");
    std::fs::write(&p, "CALKOWITE : A\nA=5\nKONIEC\n").unwrap();
    let m = d.join("m.ini");
    for (v, ok, pm) in [
        ("tak", true, true),
        ("nie", true, false),
        ("1", false, false),
    ] {
        std::fs::write(&m, format!("postmortem = {v}\n")).unwrap();
        for opt in ["-m", "--maszyna"] {
            let (out, err, code) = run(Command::new(SAKO).arg(opt).arg(&m).arg(&p), b"");
            assert_eq!(code == 0, ok, "{v} {opt}: {err}");
            if ok {
                assert_eq!(out.contains("POST MORTEM"), pm, "{v}: {out}");
            } else {
                assert!(err.contains("postmortem"), "{err}");
            }
        }
    }
}

/// `--klucze LISTA` jak `klucze=` w `sako.ini`: te same błędy, pierwszeństwo przed plikiem, `-z`.
#[test]
fn keys_option_overrides_ini() {
    let d = dir("klucze_opcja");
    let p = d.join("p.sako");
    std::fs::write(
        &p,
        "GDY KLUCZ 5 : 1A, INACZEJ 2A\n1A) DRUKUJ (3) : 11\nLINIA\nSTOP NASTEPNY\n2A) DRUKUJ (3) : 22\nLINIA\nKONIEC\n",
    )
    .unwrap();
    let ini = d.join("sako.ini");
    std::fs::write(&ini, "klucze = 1\n").unwrap();
    let go = |args: &[&str]| run(Command::new(SAKO).args(args).arg(&p).current_dir(&d), b"");
    let (a, _, _) = go(&[]);
    let (b, _, _) = go(&["--klucze", "5"]);
    assert_ne!(a, b, "{a} / {b}");
    std::fs::write(&ini, "klucze = 5\n").unwrap();
    let (c, _, _) = go(&[]);
    let (e, _, _) = go(&["--klucze", "1"]);
    assert_eq!((c, e), (b.clone(), a.clone()));
    // zły numer: ten sam błąd co w ini
    let (_, err, code) = go(&["--klucze", "99"]);
    assert_eq!(code, 2);
    assert!(err.contains("--klucze:"), "{err}");
    // wbudowane przez -z
    let exe = d.join("exe");
    let (_, _, code) = run(
        Command::new(SAKO)
            .args(["--klucze", "5", "-z"])
            .arg(&exe)
            .arg(&p)
            .current_dir(&d),
        b"",
    );
    assert_eq!(code, 0);
    let (z, _, _) = run(&mut Command::new(&exe), b"");
    assert_eq!(z, b);
    // plik wykonywalny ignoruje argumenty (także błędne)
    let (z1, _, _) = run(Command::new(&exe).args(["--klucze", "1"]), b"");
    assert_eq!(z1, b);
    let (z2, _, code) = run(Command::new(&exe).args(["--klucze", "99"]), b"");
    assert_eq!((z2, code), (b, 0));
}

/// Interakcja empiryczna: odczyt ze stdin, który czekał dłużej niż `INTERACTION_WAIT_MS`
/// (człowiek po drugiej stronie potoku), zeruje limit kroków; szybki potok nie.
#[test]
fn slow_pipe_resets_step_limit() {
    let d = dir("slowpipe");
    let rd = "CZYTAJ : A\n*) S=S+A\nPOWTORZ : I=1(1)3000\n";
    let src = format!("CALKOWITE : A,I,S\nS=0\n{rd}{rd}{rd}DRUKUJ (6) : S\nLINIA\nKONIEC\n");
    let p = d.join("p.sako");
    std::fs::write(&p, src).unwrap();
    let go = |feed: &str| {
        let o = Command::new("sh")
            .arg("-c")
            .arg(format!("({feed}) | \"$0\" --limit K:40000 \"$1\""))
            .arg(SAKO)
            .arg(&p)
            .output()
            .unwrap();
        (
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    let (out, err) = go("echo 1; sleep 0.4; echo 2; sleep 0.4; echo 3");
    assert!(
        out.contains("18000") && !err.contains("limit"),
        "{out} {err}"
    );
    let (_, err) = go("echo 1; echo 2; echo 3");
    assert!(err.contains("limit 40000 kroków"), "{err}");
}
