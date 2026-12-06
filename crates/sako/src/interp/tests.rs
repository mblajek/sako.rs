//! Testy jednostkowe interpretera: krótkie programy (07 §7, 05 §3–5, 03 §7.1).

use super::*;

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
fn fractional_is_unsupported_not_program_error() {
    for src in [
        "A = 1.5",
        "CALKOWITE : A\nA = 1/2",
        "CALKOWITE : A\nA = 2.5",
        "X = 1",
        "DRUKUJ (3,2) : 1",
        "POWTORZ : I = 1 (1) 3",
    ] {
        assert_eq!(err(src).kind, ErrorKind::Unsupported, "{src}");
    }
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
