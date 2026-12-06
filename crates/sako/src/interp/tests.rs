//! Testy jednostkowe interpretera: krótkie programy (07 §7, 05 §3–5, 03 §7.1).

use super::*;
use crate::num::decimal::parse_flt_literal;

fn run(src: &str) -> (String, Result<Termination, RunError>) {
    run_source(src, "")
}

fn out(src: &str) -> String {
    let (o, r) = run(src);
    r.unwrap_or_else(|e| panic!("błąd: {e}\nwydruk: {o:?}"));
    o
}

fn err(src: &str) -> RunError {
    run(src).1.unwrap_err()
}

#[test]
fn print_basic_fields() {
    // 07 §7.1 I1, I4 [G 112]
    assert_eq!(out("DRUKUJ (3) : 5"), "   5");
    assert_eq!(
        out("DRUKUJ (1) : -4, 125, 3456, - 1234"),
        "-4 125 3456-1234"
    );
}

#[test]
fn print_variable_param() {
    // I3: a1 jako zmienna całkowita [G 112]
    assert_eq!(out("CALKOWITE : A,B\nB=12\nA=3\nDRUKUJ (A) : 5+B"), "  17");
}

#[test]
fn print_wide_field_cap() {
    // I5: a1 > 50 traktowane jak 50 [G 111]
    assert_eq!(
        out("DRUKUJ (100) : 1234"),
        format!("{}1234", " ".repeat(47))
    );
}

#[test]
fn text_linia_spacja_strona() {
    // 07 §7.5 L1, L3, S1, S4, TW1
    assert_eq!(out("SPACJA"), " ");
    assert_eq!(out("SPACJA : 0"), "");
    assert_eq!(out("LINIA 2"), "\n\n");
    assert_eq!(out("LINIA 0"), "\r");
    assert_eq!(out("STRONA"), "\x0c");
    assert_eq!(
        out("CALKOWITE : I\nI = 4\nDRUKUJ (1) : 123\nSPACJI I+2\nDRUKUJ (1) : 4567\nSPACJI -I"),
        " 123      ".to_string() + " 4567" + "    "
    );
    assert_eq!(
        out("TEKST\n  TO  JEST  TE\nTEKST\n  KST"),
        "TO  JEST  TEKST"
    );
    assert_eq!(out("TEKST WIERSZY 2\n  a\nb "), "  a\nb \n");
}

#[test]
fn goto_and_gdy() {
    // pętla zliczająca: GDY > i SKOCZ DO
    let src = "CALKOWITE : I\nI = 0\n1) I = I + 1\nDRUKUJ (1) : I\nGDY I > 2 : NASTEPNY, INACZEJ 1\nSTOP NASTEPNY\nKONIEC";
    assert_eq!(out(src), " 1 2 3");
    // GDY = i SKOCZ DO [G 88]
    let src = "CALKOWITE : I\nSKOCZ DO 2\nDRUKUJ (1) : 9\n2) I = 3\nGDY I = 3 : 3, INACZEJ NASTEPNY\nDRUKUJ (1) : 8\n3) DRUKUJ (1) : 1";
    assert_eq!(out(src), " 1");
}

#[test]
fn skocz_wedlug_zero_based() {
    // numeracja od 0 [G 89]
    let src = "CALKOWITE : I\nI = 1\nSKOCZ WEDLUG I : 1, 2, 3\n1) DRUKUJ (1) : 1\nSTOP NASTEPNY\n2) DRUKUJ (1) : 2\nSTOP NASTEPNY\n3) DRUKUJ (1) : 3\nSTOP NASTEPNY";
    assert_eq!(out(src), " 2");
    let e = err("CALKOWITE : I\nI = 3\nSKOCZ WEDLUG I : 1, 2, 3\n1) STOP NASTEPNY\n2) STOP NASTEPNY\n3) STOP NASTEPNY");
    assert_eq!(e.kind, ErrorKind::Program);
}

#[test]
fn stop_and_end_of_text() {
    let (_, r) = run("STOP 1A");
    assert_eq!(r.unwrap(), Termination::Stop(Some("1A".into())));
    let (_, r) = run("KONIEC");
    assert_eq!(r.unwrap(), Termination::Koniec);
    let (o, r) = run("DRUKUJ (1) : 1");
    assert_eq!((o.as_str(), r.unwrap()), (" 1", Termination::EndOfText));
}

#[test]
fn integer_arithmetic_and_funcs() {
    // 03 §6.1: potęga, DIV/MOD/ABS [G 41, 303]
    assert_eq!(out("DRUKUJ (1) : 2*10"), " 1024");
    assert_eq!(out("DRUKUJ (1) : 0*0"), " 1");
    assert_eq!(out("DRUKUJ (1) : DIV(10,4), MOD(10,4), ABS(-7)"), " 2 2 7");
    // minus jednoargumentowy obejmuje całość: -2-3 = -(2-3) [04 §2.4a]
    assert_eq!(out("DRUKUJ (1) : -2-3"), " 1");
    // priorytety: * > ◊ > - [04 §2.2]
    assert_eq!(out("DRUKUJ (1) : 2+3◊4"), " 14");
}

#[test]
fn overflow_sets_flag() {
    // 07 §7.1 I7: 8000000 + 7000000 ustawia wskaźnik nadmiaru [G 113]
    let prog = crate::parser::parse_program("CALKOWITE : A\nA = 8000 000 + 7000 000").unwrap();
    let mut it = Interp::new(&prog).unwrap();
    assert!(!it.overflow());
    let mut o = String::new();
    it.run(&mut StringInput::new(""), &mut o).unwrap();
    assert!(it.overflow());
    // DIV przez zero: nadmiar i 0 [G 303]
    let prog = crate::parser::parse_program("CALKOWITE : A\nA = DIV(5,0)").unwrap();
    let mut it = Interp::new(&prog).unwrap();
    it.run(&mut StringInput::new(""), &mut o).unwrap();
    assert!(it.overflow());
    assert_eq!(it.int_var("A"), Some(0));
}

#[test]
fn negative_power_is_soft_error() {
    // UW: wynik = podstawa, liczy dalej [03 §6.1, G 389]
    let prog = crate::parser::parse_program("CALKOWITE : A\nA = 3*(0-2)").unwrap();
    let mut it = Interp::new(&prog).unwrap();
    it.run(&mut StringInput::new(""), &mut String::new())
        .unwrap();
    assert_eq!(it.int_var("A"), Some(3));
    assert_eq!(it.soft_errors()[0].code, "UW");
}

#[test]
fn unsupported_is_not_program_error() {
    // funkcje elementarne = M3, POWTORZ, potęga ułamkowa
    for src in [
        "A = SIN(1.)",
        "A = 2. * 0.5",
        "A = LN(2)",
        "CALKOWITE : I\nBLOK (3) : A",
    ] {
        assert_eq!(err(src).kind, ErrorKind::Unsupported, "{src}");
    }
}

/// Uruchamia program i zwraca interpreter (do odczytu zmiennych).
fn run_it(src: &str, data: &str) -> (Interp<'static>, String) {
    let prog = Box::leak(Box::new(crate::parser::parse_program(src).unwrap()));
    let mut it = Interp::new(prog).unwrap();
    let mut o = String::new();
    it.run(&mut StringInput::new(data), &mut o).unwrap();
    (it, o)
}

fn flt(s: &str) -> Flt48 {
    parse_flt_literal(s).unwrap()
}

#[test]
fn result_types_03_6_1() {
    // T21–T23: `/` zawsze ułamkowe, całkowite tylko z całkowitych [G 52–58]
    let (it, _) = run_it("A = 4/2\nB = 2 + 3\nC = 2 + 3.\nCALKOWITE : I\nI = 6/3", "");
    assert_eq!(it.flt_var("A"), Some(flt("2.")));
    assert_eq!(it.flt_var("B"), Some(flt("5.")));
    assert_eq!(it.flt_var("C"), Some(flt("5.")));
    assert_eq!(it.int_var("I"), Some(2));
    // 4/2 drukowane jako ułamkowe; jako całkowite to błąd typu [G 112]
    assert_eq!(out("DRUKUJ (3,1) : 4/2"), "  +2.0");
    assert_eq!(err("DRUKUJ (3) : 4/2").kind, ErrorKind::Program);
    // potęga: ułamkowa podstawa, całkowity wykładnik [G 49–50]
    let (it, _) = run_it("A = 2.5 * 2\nB = 3. * 0\nC = 0. * 0", "");
    assert_eq!(it.flt_var("A"), Some(flt("6.25")));
    assert_eq!(it.flt_var("B"), Some(flt("1.")));
    assert_eq!(it.flt_var("C"), Some(flt("1.")));
    // wykładnik ujemny całkowity: UW, wynik = podstawa
    let (it, _) = run_it("A = 2.5 * (0-2)", "");
    assert_eq!(it.flt_var("A"), Some(flt("2.5")));
    assert_eq!(it.soft_errors()[0].code, "UW");
}

#[test]
fn assignment_conversions_03_6_3() {
    // T25–T27 [G 62]
    let (it, _) = run_it("CALKOWITE : I\nA = 7.6\nI = A\nA = I + 1", "");
    assert_eq!(it.int_var("I"), Some(8));
    assert_eq!(it.flt_var("A"), Some(flt("9.")));
    let (it, _) = run_it("CALKOWITE : I\nI = 7.5", "");
    assert_eq!(it.int_var("I"), Some(8));
    // poza zakresem całkowitych: nadmiar stałoprzecinkowy [G 62]
    let (it, _) = run_it("CALKOWITE : I\nA = 1.E9\nI = A", "");
    assert!(it.overflow());
    // zmienna ułamkowa bez wartości = 0.
    let (it, _) = run_it("A = B + 1", "");
    assert_eq!(it.flt_var("A"), Some(flt("1.")));
}

#[test]
fn bad_fraction_literal_is_translation_error() {
    // 1.2 E 125 przekracza zakres [03 §3.1.1, G 25]; błąd przed uruchomieniem
    let (o, r) = run("DRUKUJ (1) : 1\nA = 1.2E125");
    assert_eq!(o, "");
    assert_eq!(r.unwrap_err().kind, ErrorKind::Program);
    assert_eq!(err("A = .1E-100").kind, ErrorKind::Program);
}

#[test]
fn gdy_on_fractions() {
    // [G 85–87]: `>` i `=` na ułamkowych i mieszanych
    let src = |rel: &str, l: &str, r: &str| {
        format!("GDY {l} {rel} {r} : 1A, INACZEJ 1B\n1A) DRUKUJ (1) : 1\nSTOP NASTEPNY\n1B) DRUKUJ (1) : 0\nSTOP NASTEPNY")
    };
    assert_eq!(out(&src(">", "1.5", "1")), " 1");
    assert_eq!(out(&src(">", "1", "1.5")), " 0");
    assert_eq!(out(&src("=", "2", "4/2")), " 1");
    assert_eq!(out(&src(">", "0.", "-0.")), " 0");
    assert_eq!(out(&src("=", "0.", "-0.")), " 1");
}

#[test]
fn niwelu_overflow_03_7_2() {
    // T38–T39 [G 253]: brak zdania = NIE: błąd ZN/ZP, koniec programu
    let ovf = "A = 1.E75\nB = A ◊ A\nDRUKUJ (1) : 7";
    let (o, r) = run(ovf);
    let e = r.unwrap_err();
    assert_eq!((e.kind, e.code), (ErrorKind::Program, Some("ZN")));
    assert_eq!(o, "");
    let e = err("A = 1.E-70\nB = A ◊ A");
    assert_eq!(e.code, Some("ZP"));
    // TAK (także bez parametru): wartość graniczna ze znakiem, niedomiar = 0
    for head in ["NIWELUJ NADMIARY : TAK", "NIWELUJ NADMIARY"] {
        let src = |body: &str| format!("{head}\nTRANSLACJA\n{body}");
        let (it, o) = run_it(&src(ovf), "");
        assert_eq!(it.flt_var("B"), Some(Flt48::MAX));
        assert_eq!(o, " 7");
        let (it, _) = run_it(&src("A = 1.E75\nB = A ◊ (0-A)"), "");
        assert_eq!(it.flt_var("B"), Some(Flt48::MIN));
        let (it, _) = run_it(&src("A = 1.E-70\nB = A ◊ A"), "");
        assert_eq!(it.flt_var("B"), Some(Flt48::ZERO));
        // nadmiar ułamkowy nie ustawia wskaźnika stałoprzecinkowego [03 §7.2]
        assert!(!it.overflow());
    }
    // NIE jawnie
    let e = run("NIWELUJ NADMIARY : NIE\nTRANSLACJA\nA = 1.E75\nB = A ◊ A")
        .1
        .unwrap_err();
    assert_eq!(e.code, Some("ZN"));
}

#[test]
fn division_by_zero_zz() {
    // ZZ [G 390, 03 §7.3]; NIWELUJ: TAK go nie łagodzi (PO 1.5)
    for src in [
        "A = 1/0",
        "A = 1./0.",
        "NIWELUJ NADMIARY : TAK\nTRANSLACJA\nA = 1/0",
    ] {
        let e = err(src);
        assert_eq!((e.kind, e.code), (ErrorKind::Program, Some("ZZ")), "{src}");
    }
}

#[test]
fn print_fixed_and_float_07_7() {
    // F1, F2, F3, F4, F7, F9 [G 114–115]
    assert_eq!(out("DRUKUJ (3,2) : 24.789"), " +24.79");
    assert_eq!(out("DRUKUJ (3,2) : -1.744"), "  -1.74");
    assert_eq!(out("DRUKUJ (3,2) : 0.002"), "  +0.00");
    assert_eq!(out("DRUKUJ (3,0) : 24.789"), " +25");
    assert_eq!(out("DRUKUJ (1,2) : 23.7"), "+2.37E+1 ");
    // całkowite sprowadzane do ułamkowego (F7)
    assert_eq!(out("DRUKUJ (3,2) : 7"), "  +7.00");
    assert_eq!(out("CALKOWITE : N\nN = 7\nDRUKUJ (3,2) : N"), "  +7.00");
    // kropka jako separator w dowolnym miejscu [07 §2.1]
    assert_eq!(out("DRUKUJ (3.2) : 7"), "  +7.00");
    assert_eq!(out("DRUKUJ (3.4.5) : 1.5"), "  +1.5000    ");
    // E1, E2, E3, E5 [G 117]
    assert_eq!(out("DRUKUJ (3,2,4) : 12345.67"), "+123.46E+2 ");
    assert_eq!(out("DRUKUJ (3,2,4) : 0.1234567"), " +12.35E-2 ");
    assert_eq!(out("DRUKUJ (4,2,4) : 123.4567"), " +123.46    ");
    assert_eq!(out("DRUKUJ (3,2,0) : 0.002"), "  +0.00    ");
    // parametr wyrażeniem, kilka wartości bez separatora
    assert_eq!(
        out("CALKOWITE : K\nK = 1\nDRUKUJ (K+1,K) : 1.5, 2.5"),
        " +1.5 +2.5"
    );
    // E6: błąd użycia [G 117; PO 4.6]
    assert_eq!(err("DRUKUJ (4,2,7) : 4321").kind, ErrorKind::Program);
    assert_eq!(err("DRUKUJ (4,2,0-1) : 4321").kind, ErrorKind::Program);
    // parametr ułamkowy to błąd typu [G 115]
    assert_eq!(err("DRUKUJ (A,2) : 3.45").kind, ErrorKind::Program);
}

#[test]
fn czytaj_fraction() {
    // ułamkowa przyjmuje całkowite i ułamkowe [G 129, 07 §4.2]
    let (it, o) = run_it(
        "CZYTAJ : A\nCZYTAJ : B\nCZYTAJ : C\nDRUKUJ (2,1) : A, B, C",
        "6.\n12\nC = -7.2E-1\n",
    );
    assert_eq!(it.flt_var("B"), Some(flt("12.")));
    assert_eq!(o, " +6.0+12.0 -0.7");
    // BC miękki: wartość 0, liczy dalej
    let (it, _) = run_it("CZYTAJ : A\nB = A + 1", "1.5E\n");
    assert_eq!(it.flt_var("B"), Some(flt("1.")));
    assert_eq!(it.soft_errors()[0].code, "BC");
}

#[test]
fn standard_functions_03_6_4() {
    // ENT bez zaokrąglenia, ku zeru (PO 1.4) [G 304]
    assert_eq!(out("DRUKUJ (1) : ENT(2.7), ENT(-2.7), ENT(0.5)"), " 2-2 0");
    // ABS, SGN: typ jak pierwszy argument [G 304]
    assert_eq!(
        out("DRUKUJ (1,1) : ABS(-1.5), SGN(3.,-2), SGN(2.5,1)"),
        "+1.5-3.0+2.5"
    );
    assert_eq!(out("DRUKUJ (1) : SGN(3,-2), ABS(-4)"), "-3 4");
    // MAX/MIN: całkowite tylko dla samych całkowitych [04 §4.2]
    assert_eq!(out("DRUKUJ (1) : MAX(1,3,2), MIN(4,2,9)"), " 3 2");
    assert_eq!(out("DRUKUJ (1,1) : MAX(1,2.5,2), MIN(1,2.5)"), "+2.5+1.0");
    assert_eq!(err("DRUKUJ (1) : MAX(1,2.5)").kind, ErrorKind::Program);
    // DIV/MOD tylko całkowite, ENT tylko ułamkowe: błędy translacji 30 i 23 [G 379]
    assert_eq!(err("DRUKUJ (1) : DIV(7.,2)").kind, ErrorKind::Program);
    assert_eq!(err("DRUKUJ (1) : ENT(3)").kind, ErrorKind::Program);
    // ENT poza zakresem całkowitych: nadmiar stałoprzecinkowy
    let (it, _) = run_it("CALKOWITE : I\nI = ENT(1.E9)", "");
    assert!(it.overflow());
}

#[test]
fn type_errors_are_program_errors() {
    // G 112, 118–121: parametr i wartość muszą być całkowite
    assert_eq!(err("DRUKUJ (D) : 4").kind, ErrorKind::Program);
    assert_eq!(err("A = 4321\nDRUKUJ (5) : A").kind, ErrorKind::Program);
    assert_eq!(err("SPACJA A").kind, ErrorKind::Program);
    assert_eq!(err("LINIA : A1").kind, ErrorKind::Program);
}

#[test]
fn label_errors_are_static() {
    // brak etykiety: błąd przed uruchomieniem (nic nie wydrukowane)
    let (o, r) = run("DRUKUJ (1) : 1\nSKOCZ DO 7");
    assert_eq!(o, "");
    assert_eq!(r.unwrap_err().kind, ErrorKind::Program);
    assert_eq!(err("1) SPACJA\n1) SPACJA").kind, ErrorKind::Program);
    // klucz etykiety to 4 znaki [G 42]
    assert_eq!(out("SKOCZ DO 1ABC1\nSPACJA\n1ABC2) TEKST\nX"), "X");
}

#[test]
fn czytaj_integer() {
    let (o, r) = run_source(
        "CALKOWITE : A,B\nCZYTAJ : A\nCZYTAJ : B\nDRUKUJ (2) : A+B",
        "7  reszta pomijana\nB = -5\n",
    );
    r.unwrap();
    assert_eq!(o, "  2");
    // koniec danych: BK [G 387]
    let (_, r) = run_source("CALKOWITE : A\nCZYTAJ : A", "");
    assert_eq!(r.unwrap_err().code, Some("BK"));
}

#[test]
fn step_limit() {
    let prog = crate::parser::parse_program("1) SKOCZ DO 1").unwrap();
    let mut it = Interp::new(&prog).unwrap();
    it.set_max_steps(100);
    let e = it
        .run(&mut StringInput::new(""), &mut String::new())
        .unwrap_err();
    assert_eq!(e.kind, ErrorKind::StepLimit);
}

// 03 §7.1 T35 [G 104]: GDY BYL NADMIAR zeruje wskaźnik, bez zmiany biegu.
#[test]
fn t35_gdy_byl_nadmiar_clears_flag() {
    let src = "CALKOWITE : A\nA = 8388607\nA = A + 1\nGDY BYL NADMIAR : NASTEPNY, INACZEJ NASTEPNY\nDRUKUJ (1) : 7\nSTOP NASTEPNY";
    let prog = crate::parser::parse_program(src).unwrap();
    let mut it = Interp::new(&prog).unwrap();
    let mut o = String::new();
    it.run(&mut StringInput::new(""), &mut o).unwrap();
    assert_eq!(o, " 7");
    assert!(!it.overflow());
}

// 03 §7.1 T36 [G 104]: po przekroczeniu zakresu skok do 1E, bez przekroczenia dalej.
#[test]
fn t36_gdy_byl_nadmiar_branches() {
    let prog = |b: &str, c: &str| {
        format!("CALKOWITE : A,B,C\nB = {b}\nC = {c}\nA = B + C\nGDY BYL NADMIAR : NASTEPNY, INACZEJ 1E\nDRUKUJ (1) : 1\nSTOP NASTEPNY\n1E) DRUKUJ (1) : 2\nSTOP NASTEPNY")
    };
    assert_eq!(out(&prog("8000000", "7000000")), " 1");
    assert_eq!(out(&prog("1", "2")), " 2");
    // wskaźnik kasowany tylko tym zdaniem: drugie badanie widzi już NIE
    let src = "CALKOWITE : A\nA = 8388607 + 1\nGDY BYL NADMIAR : 1A, INACZEJ 1B\n1A) GDY BYL NADMIAR : 1C, INACZEJ 1B\n1B) DRUKUJ (1) : 5\nSTOP NASTEPNY\n1C) DRUKUJ (1) : 9\nSTOP NASTEPNY";
    assert_eq!(out(src), " 5");
}

// S5: BC w CZYTAJ to błąd miękki: wartość 0, program liczy dalej [07 §5, G 387].
#[test]
fn czytaj_bc_is_soft() {
    for data in ["5.\n", "8388608\n"] {
        let prog =
            crate::parser::parse_program("CALKOWITE : A\nCZYTAJ : A\nDRUKUJ (1) : A + 1").unwrap();
        let mut it = Interp::new(&prog).unwrap();
        let mut o = String::new();
        it.run(&mut StringInput::new(data), &mut o).unwrap();
        assert_eq!(o, " 1", "{data}");
        assert_eq!(it.soft_errors()[0].code, "BC");
    }
}

// N4: TEKST przycina znaki nieistotne wg KW6 (ESC, DEL…), nie tylko spacje.
#[test]
fn tekst_trims_kw6_insignificant() {
    assert_eq!(out("TEKST\n \u{7f} AB C \n"), "AB C");
}

// S4: BOM i tabulator nie wywalają programu.
#[test]
fn bom_and_tab_program() {
    assert_eq!(out("\u{feff}\tDRUKUJ (1) :\t5"), " 5");
}

// ---------------------------------------------------------------- POWTORZ, GDY KLUCZ (05 §2.2, §6, §8)

fn ivar(src: &str, name: &str) -> i32 {
    run_it(src, "").0.int_var(name).unwrap()
}

#[test]
fn powtorz_t11_sum_and_final_value() {
    // 05 §12 T11 [JL 88]: S = 15+35+62 = 112, K = 2 po pętli (całkowite: zostaje wartość l, §6.4)
    let src = "CALKOWITE : K, S, A\nA = 1\nS = 0\n*) S = S + 10 ◊ K + 5\nPOWTORZ : K = 0 (1) 2";
    assert_eq!(ivar(src, "K"), 2);
    assert_eq!(ivar(src, "S"), 5 + 15 + 25);
}

#[test]
fn powtorz_body_runs_at_least_once() {
    // 05 §6.4 wnioski 1–2 [G 94]: j = l daje jedno wykonanie, niezależnie od kroku
    let src = "CALKOWITE : I, N\n*) N = N + 1\nPOWTORZ : I = 3 (5) 3";
    assert_eq!((ivar(src, "N"), ivar(src, "I")), (1, 3));
}

#[test]
fn powtorz_t3_zero_block_like_loop_final_i() {
    // T3 [G 88, 94]: `I` po zakończeniu = 4; ciało 5 razy (0..4)
    let src = "CALKOWITE : I, N\n*) N = N + 1\nPOWTORZ : I = 0 (1) 4";
    assert_eq!((ivar(src, "N"), ivar(src, "I")), (5, 4));
}

#[test]
fn powtorz_t23_descending() {
    // T23 [G 305]: `POWTORZ : I = N(-1)0`
    let src = "CALKOWITE : I, N, S\nN = 4\n*) S = S ◊ 10 + I\nPOWTORZ : I = N (-1) 0";
    assert_eq!((ivar(src, "S"), ivar(src, "I")), (43210, 0));
}

#[test]
fn powtorz_t16_fractional_negative_start() {
    // T16 [G 97]: Z = -3., -2., -1., 0. (4 razy)
    let (it, o) = run_it("*) DRUKUJ (2.0) : Z\nPOWTORZ : Z = -3. (1.) 0.", "");
    assert_eq!(o.split_whitespace().count(), 4);
    assert!(it.flt_var("Z").unwrap().is_zero());
}

#[test]
fn powtorz_fractional_stops_at_nearest_to_limit() {
    // 05 §6.4 [G 96–97]: `0. (0.3) 1.`: 0., 0.3, 0.6, 0.9, koniec przy 0.9 (|0.15| > |0.9-1.|)
    let (it, _) = run_it("N = 0.\n*) N = N + 1.\nPOWTORZ : X = 0. (0.3) 1.", "");
    assert_eq!(it.flt_var("N"), Some(flt("4.")));
    let x = it.flt_var("X").unwrap().to_f64();
    assert!((x - 0.9).abs() < 1e-9, "{x}");
}

#[test]
fn powtorz_t13_fraction_accumulated_error() {
    // T13 [SB 50]: cztery wykonania `X = 0.2 (0.2) 0.8` mimo błędu 0.2+0.2+0.2+0.2
    let (_, o) = run_it("*) DRUKUJ (3.1) : X\nPOWTORZ : X = 0.2 (0.2) 0.8", "");
    assert_eq!(o.split_whitespace().count(), 4, "{o:?}");
}

#[test]
fn powtorz_t17_twenty_one_runs() {
    // T17 [W2 74]: 0.(0.05)1. = 21 wykonań (reguła `|k/2| > |i-l|`)
    let (it, _) = run_it("N = 0.\n*) N = N + 1.\nPOWTORZ : A = 0. (0.05) 1.", "");
    assert_eq!(it.flt_var("N"), Some(flt("21.")));
}

#[test]
fn powtorz_t18_wrong_step_sign_never_ends_but_break_works() {
    // T18 [G 98]: `L = 0. (-1.) 2.` nie kończy się samo; przerwanie przez GDY
    let prog = crate::parser::parse_program("*) N = N + 1.\nPOWTORZ : L = 0. (-1.) 2.").unwrap();
    let mut it = Interp::new(&prog).unwrap();
    it.set_max_steps(1000);
    let e = it.run(&mut StringInput::new(""), &mut String::new());
    assert_eq!(e.unwrap_err().kind, ErrorKind::StepLimit);
    let src = "CALKOWITE : I\n*) N = N + 1.\nGDY N > 3. : 9, INACZEJ NASTEPNY\nPOWTORZ : L = 0. (-1.) 2.\n9) STOP 1";
    assert!(matches!(run(src).1, Ok(Termination::Stop(_))));
}

#[test]
fn powtorz_t14_common_start_nested_loops() {
    // T14 [SB 59]: `* *)` — dwa zasięgi o wspólnym początku, J wewnętrzne; 3*4 = 12 ciał
    let src = "CALKOWITE : I, J, N\n* *) N = N + 1\nPOWTORZ : J = 0 (1) 3\nPOWTORZ : I = 0 (1) 2";
    assert_eq!((ivar(src, "N"), ivar(src, "I"), ivar(src, "J")), (12, 2, 3));
}

#[test]
fn powtorz_separate_stars_nested() {
    // 05 §6.2 p. 3–4: `*)` … `*)` … POWTORZ … POWTORZ paruje pozycyjnie (stos)
    let src =
        "CALKOWITE : I, J, N\n*) J = 0\n*) N = N + 1\nPOWTORZ : J = 0 (1) 1\nPOWTORZ : I = 0 (1) 2";
    assert_eq!(ivar(src, "N"), 6);
}

#[test]
fn powtorz_t24_triangle_inner_limit_depends_on_outer() {
    // T24 [G 94]: `POWTORZ : J = 0 (1) I` w zasięgu zewnętrznym; wspólny początek
    let src = "CALKOWITE : I, J, N\n* *) N = N + 1\nPOWTORZ : J = 0 (1) I\nPOWTORZ : I = 0 (1) 3";
    assert_eq!(ivar(src, "N"), 1 + 2 + 3 + 4);
}

#[test]
fn powtorz_t15_label_on_powtorz_runs_test() {
    // T15 [SB 70]: etykieta na POWTORZ = test; skok na nią z wnętrza; 4! = 24, 0! = 1
    let body = |k: i32| {
        format!(
            "CALKOWITE : I, J, K\nK = {k}\n*)GDY I = 0 : NASTEPNY, INACZEJ 1\nJ = 1\nSKOCZ DO 2\n1) J = J ◊ I\n2) POWTORZ : I = 0 (1) K"
        )
    };
    assert_eq!(ivar(&body(4), "J"), 24);
    assert_eq!(ivar(&body(0), "J"), 1);
}

#[test]
fn powtorz_jump_out_keeps_value() {
    // 05 §6.5 [W2 131, SB 63]: wyskok z zasięgu dozwolony, zmienna zachowuje ostatnią wartość
    let src = "CALKOWITE : I\n*) GDY I = 2 : 9, INACZEJ NASTEPNY\nPOWTORZ : I = 0 (1) 5\n9) A = 1";
    assert_eq!(ivar(src, "I"), 2);
}

#[test]
fn powtorz_star_position_relative_to_label() {
    // 05 §6.2 p. 7, §6.5 [G 95]: `*) 3)` — skok na 3 omija inicjalizację; `* 3)` ≡ `3)*)` ją wykonuje
    let pre = "CALKOWITE : I, N\nI = 2\nSKOCZ DO 3\n*) 3) N = N + 1\nPOWTORZ : I = 0 (1) 4";
    let post = "CALKOWITE : I, N\nI = 2\nSKOCZ DO 3\n* 3) N = N + 1\nPOWTORZ : I = 0 (1) 4";
    let post2 = "CALKOWITE : I, N\nI = 2\nSKOCZ DO 3\n3)*) N = N + 1\nPOWTORZ : I = 0 (1) 4";
    assert_eq!(ivar(pre, "N"), 3); // I = 2, 3, 4
    assert_eq!(ivar(post, "N"), 5);
    assert_eq!(ivar(post2, "N"), 5);
    // przejście przez zdanie (bez skoku) inicjalizuje w obu postaciach
    let fall = "CALKOWITE : I, N\nI = 2\n*) 3) N = N + 1\nPOWTORZ : I = 0 (1) 4";
    assert_eq!(ivar(fall, "N"), 5);
}

#[test]
fn powtorz_t19_skoczdo_resets_variable_forever() {
    // T19 [G 95–96]: `*4) GDY I = 2 …` / `SKOCZ DO 4` zeruje I przy każdym skoku: bez końca
    let src = "CALKOWITE : I\n*4) GDY I = 2 : 5A, INACZEJ 6\n5A) I = I + 1\nSKOCZ DO 4\n6) POWTORZ OD 4 : I = 0 (1) 4";
    let prog = crate::parser::parse_program(src).unwrap();
    let mut it = Interp::new(&prog).unwrap();
    it.set_max_steps(10_000);
    let e = it
        .run(&mut StringInput::new(""), &mut String::new())
        .unwrap_err();
    assert_eq!(e.kind, ErrorKind::StepLimit);
}

#[test]
fn powtorz_translation_errors() {
    // 05 §6.2 p. 5 [G 378–379]: 10 = POWTORZ bez gwiazdki, 26 = nadmiar gwiazdek, 31 = typy
    let e = err("CALKOWITE : I\nPOWTORZ : I = 0 (1) 2");
    assert!(e.message.contains("10"), "{e}");
    let e = err("CALKOWITE : I\n*) I = 0");
    assert!(e.message.contains("26"), "{e}");
    let e = err("CALKOWITE : I\n*) I = 0\nPOWTORZ : I = 0 (1.) 2");
    assert!(e.message.contains("31"), "{e}");
    let e = err("*) A = 0.\nPOWTORZ : A = 0 (1.) 2.");
    assert!(e.message.contains("31"), "{e}");
}

#[test]
fn multi_assign_checked_statically_t9() {
    // T9 [G 102]: identyczne zmienne kontrolujące = błąd; poprawne wymaga bloków (UNSUPPORTED)
    let e = err("CALKOWITE : I\nBLOK (3,3) : A\nA (=I, =I) = 0");
    assert_eq!(e.kind, ErrorKind::Program);
    let e = err("CALKOWITE : I\nBLOK (3) : A\nA (=I) = 0");
    assert_eq!(e.kind, ErrorKind::Unsupported);
}

#[test]
fn gdy_klucz_default_all_off() {
    // 05 §8 [G 105]: bez `KLUCZE` wszystkie klucze 0 → INACZEJ
    let src = "GDY KLUCZ 7 : 1A, INACZEJ 1B\n1A) DRUKUJ (1) : 1\nSTOP 1\n1B) DRUKUJ (1) : 2";
    assert_eq!(out(src), " 2");
}

#[test]
fn gdy_klucz_header_and_default_precedence() {
    // 05 §8, 10 §2.4 [G 249]: czołówka `KLUCZE : 4,7` ustawia klucze; ma pierwszeństwo przed domyślnymi
    let body =
        "TRANSLACJA\nGDY KLUCZ 7 : 1A, INACZEJ 1B\n1A) DRUKUJ (1) : 1\nSTOP 1\n1B) DRUKUJ (1) : 2";
    let run_with = |src: &str, def: Option<&[u8]>| {
        let prog = crate::parser::parse_program(src).unwrap();
        let mut it = Interp::new(&prog).unwrap();
        if let Some(d) = def {
            it.set_default_keys(d);
        }
        let mut o = String::new();
        it.run(&mut StringInput::new(""), &mut o).unwrap();
        o
    };
    let with_hdr = format!("KLUCZE : 4,7\n{body}");
    assert_eq!(run_with(&with_hdr, None), " 1");
    assert_eq!(run_with(&with_hdr, Some(&[])), " 1");
    assert_eq!(run_with(&format!("KLUCZE : 4\n{body}"), None), " 2");
    assert_eq!(run_with(body, Some(&[7])), " 1");
    assert_eq!(run_with(body, Some(&[6])), " 2");
}

#[test]
fn gdy_klucz_index_expression_and_range() {
    // 05 §8 [G 106]: numer = wyrażenie całkowite (0..23); poza zakresem błąd
    let prog = crate::parser::parse_program(
        "CALKOWITE : I\nI = 8\nGDY KLUCZ I - 1 : 1A, INACZEJ 1B\n1A) STOP 1\n1B) STOP 2",
    )
    .unwrap();
    let mut it = Interp::new(&prog).unwrap();
    it.set_default_keys(&[7]);
    assert!(it.key(7) && !it.key(8));
    assert_eq!(
        it.run(&mut StringInput::new(""), &mut String::new())
            .unwrap(),
        Termination::Stop(Some("1".into()))
    );
    assert_eq!(
        err("GDY KLUCZ 24 : 1A, INACZEJ 1A\n1A) STOP 1").kind,
        ErrorKind::Program
    );
    assert!(parse_key_list("1, 5,7").unwrap() == vec![1, 5, 7]);
    assert!(parse_key_list("24").is_err());
}
