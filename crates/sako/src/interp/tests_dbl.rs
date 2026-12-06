//! Testy działań dwuprecyzyjnych: 03 §8, §11.5 (T44), [G 314–322].

use super::*;

fn run_in(src: &str, data: &str) -> String {
    let (o, r) = run_source(src, data);
    r.unwrap_or_else(|e| panic!("błąd: {e}\nwydruk: {o:?}"));
    o
}

fn vis(s: &str) -> String {
    s.replace(' ', "␣")
}

/// Program: blok `A` z liczbą 123456789 i jedno zdanie drukujące.
fn drd(stmt: &str) -> String {
    let src = format!("BLOK (2) : A\nS [ 5040.0000.0000.0000\n(*A) = IKD (123456789.)\n{stmt}");
    vis(&run_in(&src, ""))
}

#[test]
fn t44_drd_table() {
    // 03 §8.4 [G 319]; wiersze 4 i 5 tabeli mają w skanie nadmiarową spację przed znakiem
    // (druk `␣ +123…`), traktowaną jako błąd składu: pole `a1+1` znaków.
    assert_eq!(drd("( ) = DRD (*A,10,1)"), "␣+123456789.0");
    assert_eq!(drd("( ) = DRD (*A,-10,1)"), "␣␣123456789.0");
    assert_eq!(drd("( ) = DRD (*A,10,-1)"), "0123456789.0");
    assert_eq!(drd("( ) = DRD (*A,10,1,2)"), "␣+123456789.0␣␣␣␣");
    assert_eq!(drd("( ) = DRD (*A,-10,1,2)"), "␣␣123456789.0␣␣␣␣");
    assert_eq!(drd("( ) = DRD (*A,3,2)"), "+123.46E+6␣");
    assert_eq!(drd("( ) = DRD (*A,3,2,2,S)"), "+␣12␣3.46␣E+6␣");
    assert_eq!(drd("( ) = DRD (*A,-3,2,-2,S)"), "␣␣12␣3.46␣E␣6␣");
}

#[test]
fn drd_podstaw_remembers_parameters() {
    // 03 §8.4: `PODSTAW : DRD (.,-3,2,-2,S)` i `( ) = DRD (*A)` [G 319]
    let src = "BLOK (2) : A\nS [ 5040.0000.0000.0000\n(*A) = IKD (123456789.)\n\
               PODSTAW : DRD (.,-3,2,-2,S)\n( ) = DRD (*A)";
    assert_eq!(vis(&run_in(src, "")), "␣␣12␣3.46␣E␣6␣");
}

#[test]
fn drd_negative_and_missing_params() {
    let src = "BLOK (2) : A\n(*A) = IKD (-5.25)\n( ) = DRD (*A,3,2)";
    assert_eq!(run_in(src, ""), "  -5.25");
    let (_, r) = run_source("BLOK (2) : A\n( ) = DRD (*A)", "");
    assert!(r.is_err());
}

#[test]
fn dod_mnd_dzd_odd() {
    // 03 §8.2 [G 320–321]: oba zapisy wyniku
    let src = "BLOK (2) : A,B,C\n(*A) = IKD (1.)\n(*B) = IKD (3.)\n(*C) = DZD (*A,*B)\n\
               ( ) = DRD (*C,1,24)\n(*C) = MND (*C,*B)\n( ) = DRD (*C,1,24)\n\
               ( ) = DOD (*A,*B,*C)\n( ) = DRD (*C,1,2)\n(*C) = ODD (*A,*B)\n( ) = DRD (*C,1,2)";
    let o = run_in(src, "");
    let lines: Vec<&str> = o.split('+').collect();
    // 1/3 do 24 miejsc; (1/3)·3 = 1 do 24 miejsc (po zaokrągleniu cyfr)
    assert!(o.starts_with("+0.333333333333333333333333"), "{o}");
    assert!(o.contains("+0.999999999999999999999999") || o.contains("+1.000000000000000000000000"));
    assert!(o.contains("+4.00"), "{o}");
    assert!(o.ends_with("-2.00"), "{o}");
    assert!(lines.len() > 2);
}

#[test]
fn dbl_more_precise_than_single() {
    // 1/3 + 1/3 + 1/3 − 1 w dwuprecyzji ≈ 0, a w zwykłej nie musi
    let src = "BLOK (2) : A,B,C\n(*A) = IKD (1.)\n(*B) = IKD (3.)\n(*C) = DZD (*A,*B)\n\
               (*A) = DOD (*C,*C)\n(*A) = DOD (*A,*C)\n(*B) = IKD (1.)\n(*C) = ODD (*A,*B)\n\
               ( ) = DRD (*C,1,3,0)";
    let o = run_in(src, "");
    assert!(o == "+0.000" || o == "-0.000", "{o}");
}

#[test]
fn idk_truncates_and_ikd_extends() {
    // 03 §8.2 [G 321–322]
    let src = "BLOK (2) : A\n(*A) = IKD (2.5)\nX = IDK (*A)\nDRUKUJ (2,1) : X";
    assert_eq!(run_in(src, ""), " +2.5");
    let src = "BLOK (2) : A,B\n(*B) = IKD (1.)\n(*A) = IKD (3.)\n(*B) = DZD (*B,*A)\n\
               X = IDK (*B)\nDRUKUJ (1,12) : X";
    // obcięcie do 38 bitów (11 cyfr znaczących wydruku): 0.33333333333|0
    assert_eq!(run_in(src, ""), "+0.333333333330");
}

#[test]
fn dbl_overflow_error_codes() {
    // [G 315, 390]: nadmiar jak w zwykłych ułamkowych
    let src = "BLOK (2) : A\n(*A) = IKD (1.E70)\n(*A) = MND (*A,*A)";
    let (_, r) = run_source(src, "");
    assert_eq!(r.unwrap_err().code, Some(HCode::Zn));
    let src = "BLOK (2) : A,B\n(*A) = IKD (1.)\n(*B) = IKD (0.)\n(*A) = DZD (*A,*B)";
    let (_, r) = run_source(src, "");
    assert_eq!(r.unwrap_err().code, Some(HCode::Zz));
}

#[test]
fn czd_reads_and_returns_terminator() {
    // 03 §8.3 [G 315–316]: n = kod KW6 znaku kończącego; separatorem każdy inny znak
    let src = "BLOK (2) : A,B\nCALKOWITE : I,J\nI = CZD (*A)\nJ = CZD (*B)\n\
               ( ) = DRD (*A,1,3)\n( ) = DRD (*B,2,3)\nDRUKUJ (4) : I, J";
    // pierwszy kończy spacja (kod 1), drugi NL (kod 58)
    let o = run_in(src, "1.25 -3.5E1\n");
    assert_eq!(o, "+1.250-35.000    1   58");
}

#[test]
fn czd_formula_form_and_sum() {
    let src = "BLOK (2) : A,B\nCALKOWITE : I\n(*A) = CZD\nI = CZD (*B) + CZD (*B)\n\
               ( ) = DRD (*A,1,1)\n( ) = DRD (*B,1,1)\nDRUKUJ (3) : I";
    let o = run_in(src, "2.5\n7.5, 1\n");
    // I = kod `,` (NL = 58 przy pierwszym, drugi odczyt: `1` kończy NL)
    assert!(o.starts_with("+2.5+1.0"), "{o}");
}

#[test]
fn czd_errors_and_eof() {
    // [G 315]: liczba za duża → |n| ≥ 128; za mała → 64 ≤ |n| < 128; inne → |n| < 64
    let src = "BLOK (2) : A\nCALKOWITE : I\nI = CZD (*A)\nDRUKUJ (4) : I";
    assert_eq!(
        run_in(
            src, "1.E90 
"
        ),
        " -129"
    );
    assert_eq!(run_in(src, "1.E-90 \n"), "  -65");
    assert_eq!(run_in(src, "+-+ \n"), "   -1");
    let (_, r) = run_source(src, "");
    assert_eq!(r.unwrap_err().code, Some(HCode::Qq));
}
