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
        "POWTORZ : I = 1 (1) 3",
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
