//! Testy jednostkowe interpretera: krótkie programy (07 §7, 05 §3–5, 03 §7.1).

use super::*;
use crate::num::decimal::parse_flt_literal;
use crate::num::elem;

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
    assert_eq!(it.soft_errors()[0].code, HCode::Uw);
}

#[test]
fn unsupported_is_not_program_error() {
    // `SDY` we wstawce SAS czeka na etap 3 [§3.7]; taśmy, bęben i wstawki są obsługiwane
    let src = "JEZYK SAS\n  SDY 5\nJEZYK SAKO\nSTOP NASTEPNY\nKONIEC";
    assert_eq!(err(src).kind, ErrorKind::Unsupported, "{src}");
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
    assert_eq!(it.soft_errors()[0].code, HCode::Uw);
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
    assert_eq!((e.kind, e.code), (ErrorKind::Program, Some(HCode::Zn)));
    assert_eq!(o, "");
    let e = err("A = 1.E-70\nB = A ◊ A");
    assert_eq!(e.code, Some(HCode::Zp));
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
    assert_eq!(e.code, Some(HCode::Zn));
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
        assert_eq!(
            (e.kind, e.code),
            (ErrorKind::Program, Some(HCode::Zz)),
            "{src}"
        );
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
    assert_eq!(it.soft_errors()[0].code, HCode::Bc);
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
    assert_eq!(r.unwrap_err().code, Some(HCode::Bk));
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
        assert_eq!(it.soft_errors()[0].code, HCode::Bc);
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
    assert!(e.translator_code == Some(10), "{e}");
    let e = err("CALKOWITE : I\n*) I = 0");
    assert!(e.translator_code == Some(26), "{e}");
    let e = err("CALKOWITE : I\n*) I = 0\nPOWTORZ : I = 0 (1.) 2");
    assert!(e.translator_code == Some(31), "{e}");
    let e = err("*) A = 0.\nPOWTORZ : A = 0 (1.) 2.");
    assert!(e.translator_code == Some(31), "{e}");
}

#[test]
fn multi_assign_checked_statically_t9() {
    // T9 [G 102]: identyczne zmienne kontrolujące = błąd; poprawne wymaga bloków (UNSUPPORTED)
    let e = err("CALKOWITE : I\nBLOK (3,3) : A\nA (=I, =I) = 0");
    assert_eq!(e.kind, ErrorKind::Program);
    assert!(run("CALKOWITE : I\nBLOK (3) : A\nA (=I) = 0").1.is_ok());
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

// ---------------------------------------------------------------- bloki i pamięć (06)

/// Uruchamia program z danymi i przekazuje interpreter (do odczytu pamięci) do `f`.
fn with_it(src: &str, data: &str, f: impl FnOnce(&mut Interp)) {
    let prog = crate::parser::parse_program(src).unwrap();
    let mut it = Interp::new(&prog).unwrap();
    let mut o = String::new();
    it.run(&mut StringInput::new(data), &mut o)
        .unwrap_or_else(|e| panic!("błąd: {e}\nwydruk: {o:?}"));
    f(&mut it);
}

fn name(s: &str) -> Name {
    Name::new(s.into(), 1, 1)
}

fn int_at(it: &Interp, n: &str, idx: &[i64]) -> i32 {
    match it.read_elem(&name(n), idx, 1).unwrap() {
        Value::Int(i) => i.to_i32(),
        v => panic!("nie całkowita: {v:?}"),
    }
}

fn flt_at(it: &Interp, n: &str, idx: &[i64]) -> Flt48 {
    match it.read_elem(&name(n), idx, 1).unwrap() {
        Value::Flt(f) => f,
        v => panic!("nie ułamkowa: {v:?}"),
    }
}

fn lit(s: &str) -> Flt48 {
    parse_flt_literal(s).unwrap()
}

const FIELD: &str = "CALKOWITE : I,J\nBLOK (2) : M,N,I\nBLOK (3) : J,K\nBLOK (1,2) : L\n";

#[test]
fn block_sizes_and_layout() {
    // 06 §9.1 p. 1–4, §6.3 (rys. 6, G 69–70): L, K, J, I, N, M od najniższego adresu; 39 słów
    // za obszarem SO (adresy maszynowe, §3.7)
    with_it(FIELD, "", |it| {
        assert_eq!(it.mem.len(), SYS_WORDS + 39);
        let base = |n: &str| it.ctx.blk(var_key(n)).base - SYS_WORDS;
        assert_eq!(
            [
                base("L"),
                base("K"),
                base("J"),
                base("I"),
                base("N"),
                base("M")
            ],
            [0, 12, 20, 24, 27, 33]
        );
        assert_eq!(it.ctx.blk(var_key("L")).dims, vec![2, 3]);
    });
    // 06 §9.1 p. 6, p. 7 (ELM), p. 8
    assert_eq!(
        out("CALKOWITE : B\nBLOK (0) : A,B,C\nBLOK (3) : D\nDRUKUJ (1) : ELM (D)"),
        " 4"
    );
    assert_eq!(out("BLOK (24-1) : A\nDRUKUJ (2) : ELM (A)"), " 24");
}

#[test]
fn block_aliases_flat_memory() {
    // 06 §9.2 [G 70]: L(2,2) = K(2); L(1,3) = K(0); K(4) niszczy J(0), J(1); K(7) ~ I(2)
    let src = format!(
        "{FIELD}K (2) = 7.5\nK (0) = 1.5\nJ (0) = 5\nJ (1) = 2\nI (2) = 9\nA = L (2,2)\nB = L (1,3)\nK (4) = 12.1\n"
    );
    with_it(&src, "", |it| {
        assert_eq!(it.flt_var("A").unwrap(), lit("7.5"));
        assert_eq!(it.flt_var("B").unwrap(), lit("1.5"));
        // K(4) leży na słowach 20–21 = J(0), J(1)
        assert_eq!(it.mem[SYS_WORDS + 20..SYS_WORDS + 22], {
            let (a, b) = lit("12.1").to_words();
            [a, b]
        });
        // I(2) = słowo 26 = pierwsze słowo K(7) (adres 12 + 7·2 = 26)
        assert_eq!(it.mem[SYS_WORDS + 26], Int24::from_i32(9).0.to_word());
    });
}

#[test]
fn row_major_and_partial_indices() {
    // 06 §3.6, §9.1 p. 3: B(2,4), 3×5; B(1,0) na pozycji 5; mniej indeksów: B(1) = B(0,1) [P1]
    let src = "CALKOWITE : B\nBLOK (2,4) : B\nB (1,0) = 5\nB (2,4) = 14\nB (0,4) = 4\nB (1) = 77";
    with_it(src, "", |it| {
        let b = it.ctx.blk(var_key("B")).base;
        assert_eq!(it.mem[b + 5], 5);
        assert_eq!(it.mem[b + 14], 14);
        assert_eq!(it.mem[b + 4], 4);
        assert_eq!(it.mem[b + 1], 77);
        assert_eq!(int_at(it, "B", &[1, 0]), 5);
    });
    // wzór (1), 06 §9.1 p. 4: blok 2×3×4, C(1,2,3) na pozycji 23
    with_it("CALKOWITE : C\nBLOK (1,2,3) : C\nC (1,2,3) = 8", "", |it| {
        assert_eq!(it.mem[it.ctx.blk(var_key("C")).base + 23], 8);
    });
}

#[test]
fn block_vs_function_by_declaration() {
    // review-M1 N6: blok SUMA(I) to element, nie funkcja SUM
    assert_eq!(
        out("CALKOWITE : SUMA, I\nBLOK (3) : SUMA\nI = 2\nSUMA (I) = 6\nDRUKUJ (2) : SUMA (I) + SUMA (2)"),
        " 12"
    );
}

#[test]
fn block_name_without_index_is_element_zero() {
    // 06 §3.10 [G 67]: BLOK (0) : A ≡ zmienna prosta; A(0) = 1. i A to to samo
    with_it("BLOK (0) : A\nA (0) = 1.5\nB = A + A", "", |it| {
        assert_eq!(it.flt_var("B").unwrap(), lit("3."));
    });
}

#[test]
fn multi_assign_all_elements() {
    // 05 §2.2 [G 100–102]: A(=I,=J) = W nadaje wartość wszystkim elementom; zmienne kontrolujące = 0
    let src = "CALKOWITE : A,I,J\nBLOK (1,2) : A\nA (=I,=J) = I ◊ 10 + J";
    with_it(src, "", |it| {
        for i in 0..2 {
            for j in 0..3 {
                assert_eq!(int_at(it, "A", &[i, j]), (i * 10 + j) as i32);
            }
        }
        assert_eq!(it.int_var("I"), Some(0));
        assert_eq!(it.int_var("J"), Some(0));
    });
    // wyrażenie na pozycji 1, zmienna kontrolująca na 2.
    with_it("CALKOWITE : A,I\nBLOK (1,2) : A\nA (1,=I) = 7", "", |it| {
        assert_eq!(int_at(it, "A", &[1, 2]), 7);
        assert_eq!(int_at(it, "A", &[0, 2]), 0);
    });
}

#[test]
fn tablica_values() {
    // 06 §9.5 p. 1–3 [G 74]
    let a = "TABLICA (0) : ALA\n1.7\n*\nDRUKUJ (1,2) : ALA";
    assert_eq!(out(a), "+1.70");
    // tablica całkowita z komentarzem, po `I = 3` tablica jest ominięta
    let b = "CALKOWITE : B\nI = 3\nTABLICA (3) : B\n1  TO JEST TABLICA CALKOWITA\n2\n3    4\n*\nI = I + B (3)\nDRUKUJ (1) : B (0), B (3)";
    assert_eq!(out(b), " 1 4");
    // ułamkowa, zakresy bez nawiasów i komentarze z `=`, `:` (druk G 74)
    let c = "TABLICA 1,2 : A\n3.7 + 4.2 -3.2\nA (1,0) = 3.5\nA (1,1) : 14\nA (1,2) = -12\n*\nX = A (1,1)";
    with_it(c, "", |it| {
        assert_eq!(it.flt_var("X").unwrap(), lit("14."));
        assert_eq!(flt_at(it, "A", &[0, 1]), lit("4.2"));
        assert_eq!(flt_at(it, "A", &[1, 2]), lit("-12."));
    });
}

#[test]
fn tablica_errors() {
    // 06 §4.3 błędne [G 74–75]: 28 (za mało), 36 (ułamek w całkowitej), brak `*`
    let e = err("TABLICA (4) : K\n1 2\n3 4\n*");
    assert!(e.translator_code == Some(28), "{e}");
    let e = err("CALKOWITE : B\nTABLICA (1) : B\n1\n-2.\n*");
    assert!(e.translator_code == Some(36), "{e}");
    let e = err("TABLICA (1) : B\n1 2\nSTOP 1");
    assert!(e.translator_code == Some(11), "{e}");
}

#[test]
fn declaration_errors() {
    // 06 §3.10 [G 68]: zakres zmienny/ułamkowy, ujemny, blok po użyciu zmiennej, powtórka
    assert!(err("BLOK (I,6, 0.3) : C").translator_code == Some(27));
    assert!(err("BLOK (-7) : B").translator_code == Some(27));
    assert!(err("A = 7.7\nBLOK (3) : A").message.contains("BLOK"));
    assert!(err("BLOK (3) : A\nBLOK (2) : A").translator_code == Some(78));
    // indeks ułamkowy (30) i brak deklaracji (33)
    assert!(err("BLOK (3) : A\nX = A (1.3)").translator_code == Some(30));
    assert!(err("A (1) = 3").translator_code == Some(33));
    // zbyt wiele indeksów (24)
    assert!(err("BLOK (3) : A\nA (1,1) = 3").translator_code == Some(24));
    // STRUKTURA przed BLOK [G 82]
    assert!(
        err("CALKOWITE : I\nI = 7\nSTRUKTURA (I) : A\nBLOK (100) : A").translator_code == Some(33)
    );
}

#[test]
fn out_of_pool_is_error() {
    // 06 §3.8, §10.2: poza całą pamięć programu błąd (polityka OUT_OF_POOL_IS_ERROR)
    assert_eq!(err("BLOK (3) : A\nA (1000) = 1").kind, ErrorKind::Program);
    // (A(-1) leży już w obszarze SO, §3.7; poniżej adresu 0 jest błąd)
    assert_eq!(err("BLOK (3) : A\nA (-1000) = 1").kind, ErrorKind::Program);
    // w obrębie puli bez kontroli: B leży niżej niż A, więc A(-1) = B(3) [G 70]
    let src = "CALKOWITE : A,B\nBLOK (3) : A\nBLOK (3) : B\nB (3) = 9\nX = A (-1)";
    with_it(src, "", |it| {
        assert_eq!(it.flt_var("X").unwrap(), lit("9."))
    });
}

#[test]
fn struktura_changes_dims() {
    // 06 §9.6 p. 1 [G 81]: A(99) = 199, STRUKTURA (9,9): A(9,9) to ten sam element
    let src = "BLOK (99) : A\nA (99) = 199\nSTRUKTURA (9,9) : A\nZ = A (9,9)\nSTRUKTURA (2,3,1) : A\nA (1,1,1) = 3";
    with_it(src, "", |it| {
        assert_eq!(it.flt_var("Z").unwrap(), lit("199."));
        // pozycja 11, 2 słowa na element
        assert_eq!(flt_at(it, "A", &[1, 1, 1]), lit("3."));
        assert_eq!(it.dims_of(&var_key("A")), &[3, 4, 2]);
    });
    // p. 2: STRUKTURA (I-1,J) z I=3, J=4: wymiary 3×5, A(1,2) na pozycji 7
    let src = "CALKOWITE : I,J\nBLOK (49) : A\nI = 3\nJ = 4\nSTRUKTURA (I-1,J) : A\nA (I-2,2) = 1.7\nX = ELM (A)";
    with_it(src, "", |it| {
        let b = it.ctx.blk(var_key("A")).base;
        assert_eq!(it.mem[b + 14..b + 16], {
            let (x, y) = lit("1.7").to_words();
            [x, y]
        });
        assert_eq!(it.int_var("X"), None);
        assert_eq!(it.flt_var("X").unwrap(), lit("15."));
    });
    // p. 4 zasięg tekstowy: wymiary 4×6 w odcinku 1, 3×4×2 w odcinku 2, BLOK przed nimi
    let src = "BLOK (24-1) : A\nA (12) = 12\nSTRUKTURA (4-1, 6-1) : A\nA (2,1) = 13\nSTRUKTURA (3-1,4-1,2-1) : A\nA (1,3,1) = 15";
    with_it(src, "", |it| {
        assert_eq!(flt_at(it, "A", &[13]), lit("13."));
        assert_eq!(flt_at(it, "A", &[15]), lit("15."));
        assert_eq!(flt_at(it, "A", &[12]), lit("12."));
    });
    // przekroczenie pola [G 82]
    assert!(err("BLOK (4) : A\nBLOK (5) : B\nSTRUKTURA (5) : A")
        .message
        .contains("pole"));
}

#[test]
fn czytaj_blocks() {
    // 06 §9.8 [SB 56–58]: BLOK (2,3) : A, dane wierszami; suma 5787,186
    let data = "-2.\n3.5\n20.\n131.1\n-0.051\n10.2\n8.777\n1.\n155.\n5600.\n-99.9\n-40.44\n*\n";
    with_it("BLOK (2,3) : A\nCZYTAJ : *A", data, |it| {
        assert_eq!(flt_at(it, "A", &[0, 0]), lit("-2."));
        assert_eq!(flt_at(it, "A", &[1, 0]), lit("-0.051"));
        assert_eq!(flt_at(it, "A", &[2, 3]), lit("-40.44"));
    });
    // 07 §4.3 przykład 2 [G 131]: zmienne proste, bloki, komentarze, blok całkowity i B(0) = 12.
    let src = "CALKOWITE : I1,I2\nBLOK (3) : A1,I1,A3\nBLOK (0) : B\nCZYTAJ : A2, * I1, * A1, I2, A3, * B";
    let data = "DANA DLA A2 = 123.4\nDANE DLA BLOKU I1:\n   1     -2\nI (2) = 3   +4\n   *\n\nDANE DLA  A1 :\nA1 (0) = 1.1    A1 (1) = 1.2    A1 (2) = 1.3    A1 (3) = -1.4\n   *\n\nI2 = 12\nA3 = 123.4\nTU NIE PISALISMY GWIAZDKI GDYŻ Z PUNKTU WIDZENIA CZYTAJ\nA3 JEST ZMIENNA PROSTA:\nB = 12\n*\n";
    with_it(src, data, |it| {
        assert_eq!(it.flt_var("A2").unwrap(), lit("123.4"));
        assert_eq!(
            (0..4).map(|k| int_at(it, "I1", &[k])).collect::<Vec<_>>(),
            [1, -2, 3, 4]
        );
        assert_eq!(flt_at(it, "A1", &[3]), lit("-1.4"));
        assert_eq!(it.int_var("I2"), Some(12));
        assert_eq!(flt_at(it, "A3", &[0]), lit("123.4"));
        assert_eq!(flt_at(it, "B", &[0]), lit("12."));
    });
    // STRUKTURA(N) przed CZYTAJ czyta N+1 liczb [SB 68–69, 06 §9.6 p. 5]
    let src = "CALKOWITE:N,I\nCZYTAJ:N\nBLOK(99):A\nSTRUKTURA(N):A\nCZYTAJ: *A\nS=0\n *) S=S+A(I)*2\nPOWTORZ:I=0(1)N\nDRUKUJ(3.3,6):S";
    let (o, r) = run_source(src, "N=2\nA= 1.2  3.4  5.6\n*\n");
    r.unwrap();
    // S = 1,44 + 11,56 + 31,36 = 44,36 (format wykładniczy przy a3 = 6 jest poza tematem)
    assert!(o.contains("443.6"), "{o}");
}

#[test]
fn czytaj_block_il() {
    // 07 §4.3 p. 5–6, §5 [G 132–133, 388]: błędna liczba danych to IL, po sygnale liczy dalej
    let (it, _) = run_it("BLOK (4) : A\nCZYTAJ : * A\nB = 7.", "1 2\n3\n4\n*\n");
    assert_eq!(it.soft_errors()[0].code, HCode::Il);
    assert_eq!(it.flt_var("B"), Some(lit("7.")));
    let (it, _) = run_it(
        "BLOK (3) : A,B\nCZYTAJ : * A, * B",
        "1 2 3 4\n1.1 1.2 1.3 1.4\n*\n*\n",
    );
    assert!(it.soft_errors().iter().any(|e| e.code == HCode::Il));
    // brak gwiazdki do końca danych: BK
    let e = run_source("BLOK (1) : A\nCZYTAJ : * A", "1 2\n")
        .1
        .unwrap_err();
    assert_eq!(e.code, Some(HCode::Bk));
}

// ---------------------------------------------------------------- funkcje elementarne

fn flt_of(src: &str) -> (Flt48, Vec<HCode>) {
    let (it, _) = run_it(src, "");
    let codes = it.soft_errors().iter().map(|e| e.code).collect();
    (it.flt_var("A").unwrap(), codes)
}

#[test]
fn elementary_values_04_4_2() {
    // 04 §4.2 [G 298–302]: wartości dokładne i zgodne z `num::elem`
    for (src, want) in [
        ("A = PWK(4.)", "2."),
        ("A = PWK(4)", "2."), // argument całkowity sprowadzany do ułamkowego
        ("A = PWK(-9.)", "-3."),
        ("A = PWS(8.)", "2."),
        ("A = PWS(-27.)", "-3."),
        ("A = SIN(0.)", "0."),
        ("A = COS(0.)", "1."),
        ("A = EXP(0.)", "1."),
        ("A = LN(1.)", "0."),
        ("A = ATG(0.)", "0."),
    ] {
        let (v, soft) = flt_of(src);
        assert!(v.eq_value(lit(want)), "{src}: {v:?}");
        assert!(soft.is_empty(), "{src}");
    }
    let (v, _) = flt_of("A = ARC(0., 1.)");
    assert!(v.eq_value(elem::arc(Flt48::ZERO, lit("1.")).unwrap()));
    let (v, _) = flt_of("A = SIN(1.) * 2 + COS(1.) * 2");
    assert!(v.eq_value(lit("1.")));
}

#[test]
fn elementary_soft_errors_10_3_2() {
    // 10 §3.2, 04 §4.2 [G 386–389]: błędy `LN`, `AC`, `EX`, `AR` liczą dalej z wartością z Dodatku H
    let (v, soft) = flt_of("A = LN(-2.)");
    assert!(v.eq_value(lit("-2.")) && soft == [HCode::Ln]);
    let (v, soft) = flt_of("A = LN(0.)");
    assert!(v.is_zero() && soft == [HCode::Ln]);
    let (v, soft) = flt_of("A = ASN(2.)");
    assert!(v.eq_value(lit("2.")) && soft == [HCode::Ac]);
    let (v, soft) = flt_of("A = EXP(200.)");
    assert!(v.eq_value(lit("200.")) && soft == [HCode::Ex]);
    let (v, soft) = flt_of("A = ARC(0., 0.)");
    assert!(v.is_zero() && soft == [HCode::Ar]);
    // program liczy dalej po błędzie miękkim
    let (v, _) = flt_of("A = LN(0.)\nA = A + 1.");
    assert!(v.eq_value(lit("1.")));
}

#[test]
fn elementary_underflow_zp_and_niweluj() {
    // 10 §3.2 [G 390]: ZP kończy program (77); NIWELUJ NADMIARY: TAK daje zero
    let e = err("A = EXP(-200.)");
    assert_eq!((e.kind, e.code), (ErrorKind::Program, Some(HCode::Zp)));
    let src = "PROBLEM:SAKO,PROGRAM.\nNIWELUJ NADMIARY:TAK\nTRANSLACJA\n\nA = EXP(-200.)";
    let (it, _) = run_it(src, "");
    assert!(it.flt_var("A").unwrap().is_zero());
}

#[test]
fn fractional_power_04_4_6() {
    // 04 §4.6 [G 51, 387–389]: wykładnik ułamkowy przez LN i EXP; ujemna podstawa: błąd `LN`
    let (v, soft) = flt_of("A = 2. * 0.5");
    assert!(v.eq_value(elem::pow(lit("2."), lit("0.5")).unwrap()) && soft.is_empty());
    let (v, _) = flt_of("A = 4 * 0.5");
    assert!(v.eq_value(lit("2.")));
    let (v, soft) = flt_of("A = (-2.) * 0.5");
    assert!(v.eq_value(lit("-2.")) && soft == [HCode::Ln]);
    // wykładnik całkowity zostaje potęgą całkowitą
    let (v, _) = flt_of("A = 2. * 3");
    assert!(v.eq_value(lit("8.")));
}

// ---------------------------------------------------------------- oktalne

fn words(f: Flt48) -> (u32, u32) {
    f.to_words()
}

#[test]
fn drukuj_oktalnie_07_7_7() {
    // 07 §7.7 D1–D3 [G 139]
    assert_eq!(out("DRUKUJ OKTALNIE : (16 + 9) ◊ 2"), "00.00.00.62");
    assert_eq!(out("DRUKUJ OKTALNIE : 1.0"), "20.00.00.00.00.00.00.01");
    assert_eq!(out("DRUKUJ OKTALNIE : 9,2"), "00.00.00.1100.00.00.02");
    // D4–D5 [JL 97] (A całkowite, B ułamkowe)
    assert_eq!(
        out("CALKOWITE : A\nA [ 00024673\nB [ 7152034643215760\nDRUKUJ OKTALNIE : A,B"),
        "00.02.46.73".to_string() + "71.52.03.46.43.21.57.60"
    );
    // D6 [G 139]: `*A` i stała oktalna nie są wyrażeniami arytmetycznymi
    for src in ["DRUKUJ OKTALNIE : * A", "DRUKUJ OKTALNIE : 77.77.02"] {
        assert!(run(src).1.is_err(), "{src}");
    }
}

#[test]
fn tablica_oktalna_06_9_p4_5() {
    // 06 §9 p. 4–5 [G 77]
    let src = "TABLICA OKTALNA (2) : A\nA (0) = 77.77.77.00.12.34.56.70\nA (1) = 77.77.77.00.1\nA (2) = 77.00.77\n*\nB = 1.";
    with_it(src, "", |it| {
        assert_eq!(words(flt_at(it, "A", &[0])), (0o77777700, 0o12345670));
        assert_eq!(words(flt_at(it, "A", &[1])), (0o7, 0o77777001));
        assert_eq!(words(flt_at(it, "A", &[2])), (0o00770077, 0));
    });
    let src = "CALKOWITE : C\nTABLICA OKTALNA (1,2) : C\n1 2 3\n4 5 66\n*\nA = C (1,2) + 10";
    with_it(src, "", |it| {
        assert_eq!(int_at(it, "C", &[1, 2]), 54);
        assert!(it.flt_var("A").unwrap().eq_value(lit("64.")));
    });
    // cyfra 8 i 9 cyfr w tablicy całkowitej: błędy translacji 9 i 36 [G 78, 378]
    for (data, code) in [("12345678", "9"), ("123456700", "36")] {
        let src = format!("CALKOWITE : C\nTABLICA OKTALNA (0) : C\n{data}\n*");
        let e = err(&src);
        assert!(e.message.contains(&format!("translacji {code}")), "{e}");
    }
}

#[test]
fn czytaj_oktalnie_07_7_6_o1() {
    // 07 §7.6 O1 [G 136–137]
    let src = "CALKOWITE : I,J\nBLOK (2) : J,A,C\nCZYTAJ OKTALNIE : B, *J, *A, C, I";
    let data = "WARTOSC B : 11. 22. 11. 1\nDANE DLA J:\n   1234.1234  111.222.33  1234\n      *\nA (0) = 1234567.012\nA (1) = 1234\nA (2) = 12345.12345.12345.1\n      *\nC DLA CZYTAJ OKTALNIE JEST ZMIENNA\nPROSTA = 12345.12345670\nI : 12    KONIEC DANYCH.\n";
    with_it(src, data, |it| {
        assert_eq!(words(it.flt_var("B").unwrap()), (0o01122111, 0));
        assert_eq!(
            [0, 1, 2].map(|k| int_at(it, "J", &[k])),
            [0o12341234, 0o11122233, 0o1234]
        );
        assert_eq!(words(flt_at(it, "A", &[0])), (0o12, 0o34567012));
        assert_eq!(words(flt_at(it, "A", &[1])), (0o00001234, 0));
        assert_eq!(words(flt_at(it, "A", &[2])), (0o12345123, 0o45123451));
        assert_eq!(words(flt_at(it, "C", &[0])), (0o00012345, 0o12345670));
        assert_eq!(it.int_var("I"), Some(0o12));
        assert!(it.soft_errors().is_empty());
    });
    // koniec danych: NC; cyfra 9: pominięta z ZP [G 388, 390]
    let e = err("CZYTAJ OKTALNIE : B");
    assert_eq!(e.code, Some(HCode::Nc));
    let (it, _) = run_it("CALKOWITE : I\nCZYTAJ OKTALNIE : I", "129\n");
    assert_eq!(it.int_var("I"), Some(0o12));
    assert_eq!(it.soft_errors()[0].code, HCode::Zp);
}

// ---------------------------------------------------------------- zdania logiczne

/// Surowe słowo 24-bitowe zmiennej `I` (słowo logiczne, nie liczba ze znakiem).
fn int_after(src: &str) -> i32 {
    match run_it(src, "")
        .0
        .ctx
        .get_var(var_key("I"))
        .expect("I ma wartość")
    {
        Value::Int(i) => i.to_word() as i32,
        v => panic!("nie całkowita: {v:?}"),
    }
}

#[test]
fn logic_assign_04_8_4() {
    // 04 §5.2, §8.4 [G 150–151]: typy w `a [ b`
    with_it("A [ 77.77.77.77.1", "", |it| {
        assert_eq!(words(it.flt_var("A").unwrap()), (0o7, 0o77777771));
    });
    with_it("A [ 77.77", "", |it| {
        assert_eq!(words(it.flt_var("A").unwrap()), (0o7777, 0));
    });
    assert_eq!(int_after("CALKOWITE : I\nI [ 77"), 0o77);
    assert_eq!(int_after("CALKOWITE : I\nI [ 12345670.2"), 0o1);
    // przesunięcia, iloczyn, negacja [G 145–148]
    assert_eq!(int_after("CALKOWITE : I\nI [ 77 * 3"), 0o770);
    assert_eq!(int_after("CALKOWITE : I\nI [ 77 * 9 * (-9)"), 0o77);
    assert_eq!(int_after("CALKOWITE : I\nI [ 77 * 3 * 9 * 1"), 0o77 << 13);
    assert_eq!(
        int_after("CALKOWITE : I\nI [ 765.765.40 ◊ 012.345.67"),
        0o34540
    );
    assert_eq!(int_after("CALKOWITE : I\nI [ -76.54.32.10"), 0o01234567);
    with_it("A [ 654321 ◊ 77.77.77.77.7", "", |it| {
        assert_eq!(words(it.flt_var("A").unwrap()), (1, 0));
    });
    // `A * I`, I = -2: w prawo o 2
    assert_eq!(int_after("CALKOWITE : I,J\nJ = -2\nI [ 1 * J"), 1 << 22);
    // priorytety: `-A*3◊B*4+C` = (-((A*3)◊(B*4))) + C [G 148, 150]
    assert_eq!(
        int_after("CALKOWITE : I,A,B,C\nA [ 17\nB [ 17\nC [ 0\nI [ -A*3◊B*4+C"),
        0o77777617
    );
}

#[test]
fn logic_jl_przyklad_13() {
    // 04 §8.4 [JL 155–157]: c = 43.57.61.02, d = -c, e = c+d, f = c*(-2), g = c*2, h = c◊e
    let src = "CALKOWITE : C,D,E,F,G,H\nCZYTAJ OKTALNIE : C\nD [ -C\nE [ C+D\nF [ C*(-2)\nG [ C*2\nH [ C◊E\nDRUKUJ OKTALNIE : C,D,E,F,G,H";
    let (o, r) = run_source(src, "43576102\n");
    r.unwrap();
    assert_eq!(
        o,
        "43.57.61.02".to_string()
            + "34.20.16.75"
            + "77.77.77.77"
            + "50.73.74.20"
            + "16.77.04.12"
            + "43.57.61.02"
    );
}

#[test]
fn logic_translation_errors() {
    // 04 §8.4, tests/from-books/logiczne [G 142, 145, 378, 380]
    for (src, msg) in [
        ("A [ 19.0", "9"),
        ("A (I) [ 12.30", "indeksowana"),
        ("B [ 1\nA [ 7 * B", "38"),
        ("A [ 7 * 77.77.6", "38"),
        ("A [ (7", "39"),
        ("A [ SIN(2)", ""),
    ] {
        let e = err(src);
        assert_eq!(e.kind, ErrorKind::Program, "{src}");
        assert!(e.message.contains(msg), "{src}: {e}");
    }
}

// ---------------------------------------------------------------- wiersze

#[test]
fn czytaj_i_drukuj_wiersz_07_3_6_4_4() {
    // 07 §4.4: kody KW6 znaków i NL (58) od elementu zerowego; §3.6: druk do NL włącznie
    let src = "CALKOWITE : A\nBLOK (20) : A\nCZYTAJ WIERSZ : A\nDRUKUJ WIERSZ : A";
    let (it, o) = run_it(src, "Ala ma kota\n");
    assert_eq!(o, "ALA MA KOTA\n");
    assert_eq!(int_at(&it, "A", &[0]), 21);
    assert_eq!(int_at(&it, "A", &[3]), 1);
    assert_eq!(int_at(&it, "A", &[11]), 58);
    // wiersz pusty też jest czytany (sam NL)
    let (it, _) = run_it(src, "\n");
    assert_eq!(int_at(&it, "A", &[0]), 58);
    // koniec danych: NU [G 388]
    assert_eq!(run_source(src, "").1.unwrap_err().code, Some(HCode::Nu));
    // G 127: `A (=I) = 48`, `A (120) = 58` daje 120 znaków kodu 48 (cyfra `0`) i NL
    let src = "CALKOWITE: A,I\nBLOK (120) : A\nA (=I)= 48\nA (120) = 58\nDRUKUJ WIERSZ : A";
    assert_eq!(out(src), "0".repeat(120) + "\n");
    // brak NL w pamięci: błąd [G 128]; blok ułamkowy: błąd translacji 30
    let e = err("CALKOWITE: A,I\nBLOK (3) : A\nA (=I)= 48\nDRUKUJ WIERSZ : A");
    assert!(e.message.contains("brak NL"), "{e}");
    let e = err("BLOK (3) : A\nDRUKUJ WIERSZ : A");
    assert!(e.message.contains("translacji 30"), "{e}");
}

#[test]
fn multi_assign_index_expr_recomputed_g102_example3() {
    // 05 §2.2 [G 102, przykład 3]: A(=I, I) = I daje A(k,k) = k; indeks `I` liczony po
    // zmiennej kontrolującej w każdym kroku, nie raz przed pętlami.
    let src = "CALKOWITE : A,I\nBLOK (3,3) : A\nA (=I, I) = I";
    with_it(src, "", |it| {
        for i in 0..4 {
            for j in 0..4 {
                assert_eq!(int_at(it, "A", &[i, j]), if i == j { i as i32 } else { 0 });
            }
        }
        assert_eq!(it.int_var("I"), Some(0));
    });
}

#[test]
fn sum_and_iln_g305() {
    // 04 §4 [G 305–306]: SUM = Σ W(I), I = N..0, typ jak W; ILN od 1; po wykonaniu I = 0.
    let src =
        "CALKOWITE : I,N,K\nN = 3\nX = SUM (I, N, I + 0.5)\nDRUKUJ (4.1) : X\nDRUKUJ (1) : I\n\
               K = SUM (I, N, I ◊ I)\nDRUKUJ (2) : K\nK = ILN (I, N, I + 1)\nDRUKUJ (2) : K, I\n\
               N = 0\nK = SUM (I, N, 7)\nDRUKUJ (1) : K\nSTOP : 1\nKONIEC";
    assert_eq!(out(src), "   +8.0 0 14 24  0 7");
}

#[test]
fn jump_into_powtorz_scope_is_error() {
    // 05 §6.2 [G 94 wniosek 4, G 98]: skok z zewnątrz do wnętrza zasięgu jest niedozwolony.
    let bad = "CALKOWITE : I,N\nSKOCZ DO 5\n*) N = 1\n5) N = N + 1\nPOWTORZ : I = 0 (1) 2\nSTOP : 1\nKONIEC";
    assert!(err(bad).message.contains("wnętrza zasięgu POWTORZ"));
    // skok wewnątrz zasięgu i na zdanie ze wskaźnikiem jest w porządku
    let ok = "CALKOWITE : I,N\nN = 0\nSKOCZ DO 5\n*) 5) N = N + 1\nPOWTORZ : I = 0 (1) 2\nDRUKUJ (1) : N\nSTOP : 1\nKONIEC";
    assert_eq!(out(ok), " 3");
}

#[test]
fn struktura_limited_to_block_field_g82() {
    // 06 §5.5 [G 82]: pole bloków kończy się nad ostatnim blokiem; tablica nad nim nie jest polem.
    let src = "BLOK (4) : A\nTABLICA (3) : T\n1. 2. 3. 4.\n*\nSTRUKTURA (5) : A\nSTOP : 1\nKONIEC";
    assert!(err(src).message.contains("pole bloków"));
}

// ---------------------------------------------------------------- CALKOWITE po użyciu (06 §2.3)

/// Jak `with_it`, ale z wersjonowaniem zmiennych niezależnie od stałej polityki.
fn with_ver(src: &str, data: &str, f: impl FnOnce(&mut Interp)) {
    let prog = crate::parser::parse_program_versioned(src, true).unwrap();
    let mut it = Interp::new(&prog).unwrap();
    let mut o = String::new();
    it.run(&mut StringInput::new(data), &mut o)
        .unwrap_or_else(|e| panic!("błąd: {e}\nwydruk: {o:?}"));
    f(&mut it);
}

/// Błąd translacji programu z wersjonowaniem zmiennych.
fn err_ver(src: &str) -> RunError {
    let prog = crate::parser::parse_program_versioned(src, true).unwrap();
    match Interp::new(&prog) {
        Err(e) => e,
        Ok(mut it) => it
            .run(&mut StringInput::new(""), &mut String::new())
            .unwrap_err(),
    }
}

/// Wartość zmiennej ułamkowej sprzed deklaracji `CALKOWITE` (osobna wielkość [G 65, 06 §2.3]).
fn flt_before(it: &Interp<'_>, name: &str) -> Option<Flt48> {
    it.flt_var(&crate::versions::before_declaration(name).unwrap())
}

#[test]
fn declare_after_use_g65_two_variables() {
    // 06 §2.3 [G 65]: `Z = 5` (ułamkowa), `CALKOWITE : Z,M`, `M = Z + 2`: Z po deklaracji to inna
    // wielkość (całkowita, bez wartości = 0 w interpreterze), więc M = 2, a nie 7.
    with_ver("Z = 5\nCALKOWITE : Z,M\nM = Z + 2", "", |it| {
        assert_eq!(flt_before(it, "Z").unwrap(), lit("5."));
        assert_eq!(it.int_var("M"), Some(2));
        assert_eq!(it.int_var("Z"), None, "całkowita Z nie dostała wartości");
        assert!(it.flt_var("Z").is_none());
    });
}

#[test]
fn declare_after_use_is_textual_not_execution_order() {
    // 06 §2.3 [G 65]: „miejsce w tekście”: skok nad deklaracją nie zmienia wersji zmiennej.
    let src = "SKOCZ DO 1A\nZ = 2\nSTOP 1\nCALKOWITE : Z\n1A) Y = Z + 1\nSTOP 1";
    with_ver(src, "", |it| {
        assert_eq!(it.flt_var("Y").unwrap(), lit("1."));
        assert!(
            flt_before(it, "Z").is_none(),
            "przypisanie sprzed deklaracji nie wykonane"
        );
    });
    // pętla wstecz: `Z` po deklaracji w tekście pozostaje całkowita przy każdym obiegu
    let src = "CALKOWITE : N\nN = 0\n1A) Z = 1.5\nCALKOWITE : Z\nZ = 2\nN = N + Z\nGDY N > 5 : 1B, INACZEJ 1A\n1B) STOP 1";
    with_ver(src, "", |it| {
        assert_eq!(it.int_var("Z"), Some(2));
        assert_eq!(flt_before(it, "Z").unwrap(), lit("1.5"));
        assert_eq!(it.int_var("N"), Some(6));
    });
}

#[test]
fn declare_after_use_in_powtorz() {
    // 06 §2.3 [G 65] z `POWTORZ` (05 §6): zmienna sterująca pętli sprzed deklaracji jest
    // ułamkowa, a `I` po `CALKOWITE : I` to osobna całkowita.
    let src = "S = 0\n*) S = S + I\nPOWTORZ : I = 1. (1.) 3.\nCALKOWITE : I\nI = 7";
    with_ver(src, "", |it| {
        assert_eq!(it.flt_var("S").unwrap(), lit("6."));
        assert_eq!(it.int_var("I"), Some(7));
        assert_eq!(flt_before(it, "I").unwrap(), lit("3."));
    });
}

#[test]
fn declare_after_use_in_subprogram_is_per_unit() {
    // 06 §2.3, §1.4 [G 65, G 193]: kolejność liczy się osobno w podprogramie; `CALKOWITE : Z`
    // w podprogramie nie dotyczy programu głównego i odwrotnie.
    let src = "\
Z = 5.5
Y = F(1.)
STOP 1
PODPROGRAM : F(X)
Z = 2.5
U = Z
CALKOWITE : Z
V = Z + 1
F() = U + V
WROC
KONIEC";
    with_ver(src, "", |it| {
        // U = 2,5 (ułamkowa Z), V = 0 + 1 (całkowita Z bez wartości)
        assert_eq!(it.flt_var("Y").unwrap(), lit("3.5"));
        assert_eq!(
            it.flt_var("Z").unwrap(),
            lit("5.5"),
            "Z programu głównego bez zmian"
        );
    });
    // deklaracja w programie głównym nie obejmuje podprogramu, który używa `Z` jako ułamkowej
    let src = "\
CALKOWITE : Z
Z = 1
Y = F(1.)
STOP 1
PODPROGRAM : F(X)
Z = 2.5
F() = Z
WROC
KONIEC";
    with_ver(src, "", |it| {
        assert_eq!(it.flt_var("Y").unwrap(), lit("2.5"))
    });
}

#[test]
fn declare_after_use_twice_and_block() {
    // 06 §2.3 [G 64–65]: powtórna deklaracja tej samej nazwy nic nie zmienia
    let src = "Z = 5\nCALKOWITE : Z\nZ = 3\nCALKOWITE : Z\nY = Z + 1";
    with_ver(src, "", |it| {
        assert_eq!(it.int_var("Z"), Some(3));
        assert_eq!(it.flt_var("Y").unwrap(), lit("4."));
        assert_eq!(flt_before(it, "Z").unwrap(), lit("5."));
    });
    // 06 §1.6, §3.10 [G 68]: `BLOK` po użyciu nazwy jako zmiennej prostej zostaje błędem,
    // także gdy między użyciem a `BLOK` jest `CALKOWITE`
    assert!(err_ver("Z = 5\nCALKOWITE : Z\nBLOK (3) : Z")
        .message
        .contains("BLOK"));
    // deklaracja bloku po użyciu bloku nie jest wersjonowana [G 68, G 80]
    assert!(err_ver("A = 1\nCALKOWITE : *A\nBLOK (3) : A")
        .message
        .contains("BLOK"));
}

#[test]
fn declare_after_use_unversioned_is_rejected() {
    // 06 §2.3 [G 65, SB 36]: bez wersjonowania (`DECLARE_AFTER_USE_IS_ERROR = true`) program
    // z `CALKOWITE` po użyciu jest odrzucany.
    let prog =
        crate::parser::parse_program_versioned("Z = 5\nCALKOWITE : Z,M\nM = Z + 2", false).unwrap();
    let e = Interp::new(&prog).err().expect("błąd translacji");
    assert!(e.message.contains("po użyciu"), "{e}");
}

#[test]
fn static_analysis_error_carries_translator_code() {
    // 06 §3.10 [G 68, 380]: numer błędu translatora jest w polu, a tekst zachowuje „błąd translacji N”
    let e = err("BLOK (3) : A\nBLOK (2) : A");
    assert_eq!(e.translator_code, Some(78), "{e}");
    assert!(e.to_string().contains("błąd translacji 78"), "{e}");
    // numer z parsera przechodzi przez `From<ParseError>`
    let pe = crate::parser::parse_program("A = 99999999").unwrap_err();
    assert_eq!(RunError::from(pe).translator_code, Some(4));
}

// --- review5 (work/review5/t04.sako, t06.sako) ---

#[test]
fn review5_1_nested_sum_counts_steps() {
    // t06b: `SUM` zagnieżdżone liczy iteracje jako kroki, więc limit kroków je zatrzymuje.
    let src = "CALKOWITE : I,J,S\nS=SUM(I,3000,SUM(J,3000,J))\nDRUKUJ (4) : S\nLINIA\nSTOP NASTEPNY\nKONIEC\n";
    let prog = crate::parser::parse_program(src).unwrap();
    let mut it = Interp::new(&prog).unwrap();
    it.set_max_steps(10_000);
    let mut o = String::new();
    let e = it.run(&mut StringInput::new(""), &mut o).unwrap_err();
    assert_eq!(e.kind, ErrorKind::StepLimit, "{e}");
}

#[test]
fn review5_1_abort_check_stops_sum() {
    let src = "CALKOWITE : I,S\nS=SUM(I,8000000,I)\nSTOP NASTEPNY\nKONIEC\n";
    let prog = crate::parser::parse_program(src).unwrap();
    let mut it = Interp::new(&prog).unwrap();
    it.set_abort_check(Some(AbortCheck(Rc::new(|| Some("przerwano".to_string())))));
    let mut o = String::new();
    let e = it.run(&mut StringInput::new(""), &mut o).unwrap_err();
    assert_eq!(e.message, "przerwano");
}

#[test]
fn review5_3_powtorz_start_constant_out_of_range_is_error_4() {
    let src = "CALKOWITE : I,N\nN=8388607\n*) DRUKUJ (4) : I\nPOWTORZ : I=99999999(1)N\nKONIEC\n";
    match crate::parser::parse_program(src) {
        Err(crate::parser::ParseError::Translator { code, .. }) => assert_eq!(code, 4),
        other => panic!(
            "oczekiwano błędu translacji 4, jest {:?}",
            other.map(|_| ())
        ),
    }
}
