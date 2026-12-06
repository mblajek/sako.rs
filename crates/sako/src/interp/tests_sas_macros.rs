//! Testy makrorozkazów funkcji elementarnych we wstawkach SAS (13 §2.10, §4; interpreter.md
//! §3.7 etap 3; PO 10.9). Wartości porównujemy bit w bit z tą samą funkcją SAKO.

use super::*;

fn run_it(src: &str) -> (Interp<'static>, Result<Termination, RunError>) {
    let prog = Box::leak(Box::new(crate::parser::parse_program(src).unwrap()));
    let mut it = Interp::new(prog).unwrap();
    it.set_max_steps(100_000);
    let mut o = String::new();
    let r = it.run(&mut StringInput::new(""), &mut o);
    (it, r)
}

fn words(f: Flt48) -> [u32; 2] {
    let (a, b) = f.to_words();
    [a, b]
}

/// Program: `R = <sako>`, a we wstawce `<mac>` (wynik do `Y`); zwraca (R, Y).
fn pair(x: &str, sako: &str, mac: &str, k: i32) -> (Flt48, Flt48) {
    let src = format!(
        "CALKOWITE : K\nX = {x}\nK = {k}\nR = {sako}\nJEZYK SAS : X,Y,K\n  {mac}\nJEZYK SAKO\nKONIEC"
    );
    let (it, r) = run_it(&src);
    r.unwrap_or_else(|e| panic!("{e}\n{src}"));
    (it.flt_var("R").unwrap(), it.flt_var("Y").unwrap())
}

fn same(x: &str, sako: &str, mac: &str, k: i32) {
    let (r, y) = pair(x, sako, mac, k);
    assert_eq!(words(r), words(y), "{mac} K={k} dla X={x}");
}

#[test]
fn sct_k_matches_sako_functions() {
    for x in ["0.7", "-2.5", "100."] {
        same(x, "SIN(X)", "SCT (X,Y,K)", 0);
        same(x, "COS(X)", "SCT (X,Y,K)", 4);
        same(x, "TG(X)", "SCT (X,Y,K)", 10);
    }
    // ctg: brak funkcji w SAKO, więc kontrola względem cos/sin z dokładnością 2 ulp
    let (_, y) = pair("0.7", "COS(X)", "SCT (X,Y,K)", 16);
    let want = 0.7f64.cos() / 0.7f64.sin();
    assert!((y.to_f64() - want).abs() < 1e-11, "{}", y.to_f64());
}

#[test]
fn inverse_exp_log_roots_match_sako() {
    same(
        "0.3",
        "ASN(X)",
        "ARS (X,Y,Q1)\n  SKO KONI\nQ1) STO 1\nKONI)",
        0,
    );
    same("-7.5", "ATG(X)", "ART (X,Y)", 0);
    same("2.5", "EXP(X)", "EXP (X,Y,K)", 0);
    same(
        "2.5",
        "LN(X)",
        "LNX (X,Q1,Y)\n  SKO KONI\nQ1) STO 1\nKONI)",
        0,
    );
    same(
        "2.",
        "PWK(X)",
        "PKS (X,Y,Q1,K)\n  SKO KONI\nQ1) STO 1\nKONI)",
        0,
    );
    same(
        "27.",
        "PWS(X)",
        "PKS (X,Y,Q1,K)\n  SKO KONI\nQ1) STO 1\nKONI)",
        4,
    );
    same(
        "-27.",
        "PWS(X)",
        "PKS (X,Y,Q1,K)\n  SKO KONI\nQ1) STO 1\nKONI)",
        4,
    );
    // PWN: n = 2, 3 to te same iteracje co PWK, PWS
    same(
        "2.",
        "PWK(X)",
        "PWN (X,Y,K,Q1)\n  SKO KONI\nQ1) STO 1\nKONI)",
        2,
    );
    same(
        "-27.",
        "PWS(X)",
        "PWN (X,Y,K,Q1)\n  SKO KONI\nQ1) STO 1\nKONI)",
        3,
    );
}

#[test]
fn exp2_and_nth_root_values() {
    let (_, y) = pair("3.", "X", "EXP (X,Y,K)", 4);
    assert_eq!(
        words(y),
        words(Flt48::from_int24(Int24::try_from_i32(8).unwrap()))
    );
    let (_, y) = pair("0.5", "X", "EXP (X,Y,K)", 4);
    assert!((y.to_f64() - 2f64.sqrt()).abs() < 1e-11);
    let q = "\n  SKO KONI\nQ1) STO 1\nKONI)";
    let (_, y) = pair("32.", "X", &format!("PWN (X,Y,K,Q1){q}"), 5);
    assert!((y.to_f64() - 2.0).abs() < 1e-11, "{}", y.to_f64());
    let (_, y) = pair("-32.", "X", &format!("PWN (X,Y,K,Q1){q}"), 5);
    assert!((y.to_f64() + 2.0).abs() < 1e-11);
}

/// Wstawka z makrem i ścieżką błędu: `F := 1` po skoku pod `Q`, `F := 0` w przeciwnym razie.
fn q_flag(x: &str, mac: &str, k: i32) -> (i32, Flt48) {
    let src = format!(
        "CALKOWITE : K,F\nX = {x}\nY = 5.\nK = {k}\nF = 0\nJEZYK SAS : X,Y,K,F\n  {mac}\n  SKO KONI\nERR1) UMA JED\n  PZA F\n  SKO KONI\nJED) 1\nKONI)\nJEZYK SAKO\nKONIEC"
    );
    let (it, r) = run_it(&src);
    r.unwrap_or_else(|e| panic!("{e}\n{src}"));
    (it.int_var("F").unwrap(), it.flt_var("Y").unwrap())
}

#[test]
fn q_jump_on_domain_error_leaves_result_unchanged() {
    let five = words(Flt48::from_int24(Int24::try_from_i32(5).unwrap()));
    for (x, mac, k) in [
        ("0.", "LNX (X,ERR1,Y)", 0),
        ("-1.", "LNX (X,ERR1,Y)", 0),
        ("2.", "ARS (X,Y,ERR1)", 0),
        ("-4.", "PKS (X,Y,ERR1,K)", 0),
        ("-16.", "PWN (X,Y,K,ERR1)", 4),
    ] {
        let (f, y) = q_flag(x, mac, k);
        assert_eq!((f, words(y)), (1, five), "{mac} dla {x}");
    }
    // bez błędu: brak skoku, wynik zapisany
    let (f, y) = q_flag("1.", "ARS (X,Y,ERR1)", 0);
    assert_eq!(f, 0);
    assert!((y.to_f64() - std::f64::consts::FRAC_PI_2).abs() < 1e-11);
    // nieparzysty pierwiastek z ujemnej jest poprawny
    let (f, y) = q_flag("-8.", "PWN (X,Y,K,ERR1)", 3);
    assert_eq!(f, 0);
    assert!((y.to_f64() + 2.0).abs() < 1e-11);
}

#[test]
fn error_without_q_behaves_like_sako_function() {
    // EXP bez Q: EX z wartością = argument, program liczy dalej (jak `EXP(X)` w wyrażeniu)
    let src = "X = 200.\nR = EXP(X)\nJEZYK SAS : X,Y\n  EXP (X,Y,KK)\n  SKO KONI\nKK) 0\nKONI)\nJEZYK SAKO\nKONIEC";
    let (it, r) = run_it(src);
    r.unwrap();
    assert_eq!(
        words(it.flt_var("Y").unwrap()),
        words(it.flt_var("R").unwrap())
    );
    let codes: Vec<_> = it.soft_errors().iter().map(|e| e.code).collect();
    assert_eq!(codes, [HCode::Ex, HCode::Ex]);
}

#[test]
fn unknown_k_is_run_error() {
    let src = "CALKOWITE : K\nX = 1.\nK = 7\nJEZYK SAS : X,Y,K\n  SCT (X,Y,K)\nJEZYK SAKO\nKONIEC";
    let (_, r) = run_it(src);
    let e = r.unwrap_err();
    assert_eq!(e.kind, ErrorKind::Program);
    assert!(
        e.message.contains("SCT") && e.message.contains("nieznana"),
        "{e}"
    );
    let src =
        "CALKOWITE : K\nX = 1.\nK = 0\nJEZYK SAS : X,Y,K\n  PWN (X,Y,K,K)\nJEZYK SAKO\nKONIEC";
    assert!(run_it(src).1.unwrap_err().message.contains("N"));
}

#[test]
fn argument_by_b_modification_and_indirect_address() {
    // `A+`: adres efektywny = A + B; element 1 bloku ułamkowego leży 2 słowa dalej
    let src = "BLOK (2) : A\nA (0) = 0.1\nA (1) = 0.7\nA (2) = 0.9\nCALKOWITE : K\nK = 0\nR = SIN(A(1))\nJEZYK SAS : A,Y,K\n  UEB 2\n  SCT (A+,Y,K)\nJEZYK SAKO\nKONIEC";
    let (it, r) = run_it(src);
    r.unwrap();
    assert_eq!(
        words(it.flt_var("Y").unwrap()),
        words(it.flt_var("R").unwrap())
    );
    // `P*`: słowo P ma adres X (jak rozkaz SKO X), więc ARG = X
    let src = "CALKOWITE : K\nX = 0.7\nK = 0\nR = SIN(X)\nJEZYK SAS : X,Y,K\n  SCT (PX*,Y,K)\n  SKO KONI\nPX) SKO X\nKONI)\nJEZYK SAKO\nKONIEC";
    let (it, r) = run_it(src);
    r.unwrap();
    assert_eq!(
        words(it.flt_var("Y").unwrap()),
        words(it.flt_var("R").unwrap())
    );
    // wynik też przez B: `Y+` z B = 2 zapisuje do dalszego bloku
    let src = "BLOK (2) : A\nCALKOWITE : K\nX = 0.7\nK = 4\nR = COS(X)\nJEZYK SAS : A,X,K\n  UEB 2\n  SCT (X,A+,K)\nJEZYK SAKO\nY = A(1)\nKONIEC";
    let (it, r) = run_it(src);
    r.unwrap();
    assert_eq!(
        words(it.flt_var("Y").unwrap()),
        words(it.flt_var("R").unwrap())
    );
}

#[test]
fn overwritten_marker_is_illegal_instruction() {
    // Kod samomodyfikujący: znacznik zastąpiony innym słowem nielegalnym (PLA) nie jest makrem
    let src = "X = 0.7\nJEZYK SAS : X,Y\n  UMA ILL\n  PZA MAK\nMAK) ART (X,Y)\n  SKO KONI\nILL) PLA\nKONI)\nJEZYK SAKO\nKONIEC";
    let (_, r) = run_it(src);
    let e = r.unwrap_err();
    assert_eq!(e.cause, Some(512), "{e}");
    // ten sam program bez nadpisania działa
    let src = src.replace("  UMA ILL\n  PZA MAK\n", "");
    run_it(&src).1.unwrap();
}

#[test]
fn argument_count_and_unknown_macro_are_translation_errors() {
    for (mac, code) in [
        ("SCT (X,Y)", 50),
        ("ART (X)", 50),
        ("LNX (X,Y)", 50),
        ("PWN (X,Y,K)", 50),
        ("SCT (X,Y,K,K)", 47),
        ("ART (X,Y,K)", 47),
        ("GAM (X,Y)", 48),
        ("DRUKUJ (X)", 48),
    ] {
        let src = format!("X = 1.\nCALKOWITE : K\nJEZYK SAS : X,Y,K\n  {mac}\nJEZYK SAKO\nKONIEC");
        let e = run_it_err(&src);
        assert_eq!(e.translator_code, Some(code), "{mac}: {e}");
    }
}

fn run_it_err(src: &str) -> RunError {
    let prog = Box::leak(Box::new(crate::parser::parse_program(src).unwrap()));
    Interp::new(prog).err().expect("błąd translacji")
}
