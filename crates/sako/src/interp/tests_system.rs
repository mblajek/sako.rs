//! Testy bębna (docs/sako/09 §1, „Przypadki testowe” T1–T5), translacji warunkowej
//! (10 §2.3, G 221, 239), wielokrotnego `PROGRAM` (10 §1.1) i przyczyny zakończenia z POST MORTEM
//! (10 §3.3–3.4, docs/interpreter.md §5.2).

use super::*;
use crate::num::decimal::parse_flt_literal;

fn prog(src: &str) -> &'static Program {
    Box::leak(Box::new(crate::parser::parse_program(src).unwrap()))
}

fn run_it(src: &str, data: &str) -> (Interp<'static>, String) {
    let mut it = Interp::new(prog(src)).unwrap();
    let mut o = String::new();
    it.run(&mut StringInput::new(data), &mut o)
        .unwrap_or_else(|e| panic!("błąd: {e}\nwydruk: {o:?}"));
    (it, o)
}

fn err(src: &str) -> RunError {
    run_source(src, "").1.unwrap_err()
}

fn words(s: &str) -> [u32; 2] {
    let (a, b) = parse_flt_literal(s).unwrap().to_words();
    [a, b]
}

// ---------------------------------------------------------------- bęben

#[test]
fn drum_t1_addresses() {
    // 09 T1 [G 153]: `C` → 0–1, `B` (BLOK (3), 4 elementy ułamkowe) → 2–9, `A` → 10–11.
    let src = "BLOK (3) : A,B\nC=7.5\nB(0)=1.5\nB(1)=2.5\nB(2)=3.5\nB(3)=4.5\nA(0)=9.25\n\
               PISZ NA BEBEN OD 0 : C,*B, A\n\
               CZYTAJ Z BEBNA OD 0 : D,*E,F\nBLOK (3) : E";
    // `E` zadeklarowane po użyciu: błąd translacji; poprawna kolejność poniżej
    assert!(run_source(src, "").1.is_err());
    let src = "BLOK (3) : A,B,E\nC=7.5\nB(0)=1.5\nB(1)=2.5\nB(2)=3.5\nB(3)=4.5\nA(0)=9.25\n\
               PISZ NA BEBEN OD 0 : C,*B, A\nCZYTAJ Z BEBNA OD 0 : D,*E,F";
    let (it, _) = run_it(src, "");
    let d = it.drum();
    assert_eq!(d[0..2], words("7.5"));
    assert_eq!(d[2..4], words("1.5"));
    assert_eq!(d[8..10], words("4.5"));
    assert_eq!(d[10..12], words("9.25"));
    assert_eq!(d[12], 0, "pierwsze wolne miejsce: 12");
    // odczyt tą samą listą daje te same wartości (typ i rozmiar z celu)
    assert_eq!(it.flt_var("D").unwrap().to_f64(), 7.5);
    assert_eq!(it.flt_var("F").unwrap().to_f64(), 9.25);
}

#[test]
fn drum_t2_sizes_and_computed_address() {
    // 09 T2 [G 154]: `A` (BLOK (2), 3 el. ułamkowe) = 6 miejsc, `I` (całkowity) = 3, wolne od 1009;
    // `PISZ NA BEBEN OD J◊2 : *A` z J = 1009 zapisuje od 2018.
    let src = "CALKOWITE : I,J\nBLOK (2) :A,I\nA(2)=1.5\nI(0)=5\nI(2)=7\nJ=1009\n\
               PISZ NA BEBEN OD 1000 : *A,*I\nPISZ NA BEBEN OD J◊2 : *A";
    let (it, _) = run_it(src, "");
    let d = it.drum();
    assert_eq!(d[1004..1006], words("1.5"));
    assert_eq!(d[1006..1009], [5, 0, 7]);
    assert_eq!(d[1009], 0);
    assert_eq!(d[2022..2024], words("1.5"));
}

#[test]
fn drum_block_written_whole_read_as_variables() {
    // 09 §1.4: zapis i odczyt dopuszczają różne podziały [G 154, 156].
    let src = "BLOK (1) : A\nA(0)=2.5\nA(1)=-4.25\nPISZ NA BEBEN OD 7 : *A\n\
               CZYTAJ Z BEBNA OD 7 : X,Y";
    let (it, _) = run_it(src, "");
    assert_eq!(it.flt_var("X").unwrap().to_f64(), 2.5);
    assert_eq!(it.flt_var("Y").unwrap().to_f64(), -4.25);
}

#[test]
fn drum_fractional_address_is_error() {
    // 09 §1.3 [G 154]: adres ułamkowy (`J/2`) błędny.
    let e = err("BLOK (3) : A\nPISZ NA BEBEN OD J/2 : *A");
    assert!(e.message.contains("całkowite"), "{e}");
    // adres ujemny: poza pojemnością
    let e = err("PISZ NA BEBEN OD -127 : C");
    assert!(e.message.contains("poza pojemnością"), "{e}");
    // `*` przy nie-bloku: błąd translacji 33
    let e = err("PISZ NA BEBEN OD 0 : *Q");
    assert!(e.translator_code == Some(33), "{e}");
}

#[test]
fn drum_size_and_initial_contents_via_api() {
    // 09 hints pkt 2–3: pojemność parametrem, adres poza nią to błąd własny (PO 7.4).
    let p = prog("CALKOWITE : N\nCZYTAJ Z BEBNA OD 2 : N,K\nPISZ NA BEBEN OD 8 : N");
    let mut it = Interp::new(p).unwrap();
    assert_eq!(it.drum().len(), DEFAULT_DRUM_WORDS);
    it.set_drum_size(8);
    it.set_drum_contents(&[0, 0, 42, 0o1_0000_0000, 5]); // słowa 24-bitowe: maska
    let mut o = String::new();
    let e = it
        .run(&mut StringInput::new(""), &mut o)
        .expect_err("zapis od 8 przy pojemności 8");
    assert!(e.message.contains("poza pojemnością"), "{e}");
    assert_eq!(it.int_var("N"), Some(42));
    assert_eq!(it.drum()[3], 0, "bity ponad 24 odcięte");
    assert_eq!(it.drum().len(), 8);
}

#[test]
fn drum_t5_blocks_between_chapters() {
    // 09 §1.7 [JL 155–156]: bęben przenosi dane między rozdziałami.
    let src = "ROZDZIAL : 1\nBLOK (1) : A\nA(0)=1.5\nA(1)=2.5\nPISZ NA BEBEN OD 100 : *A\n\
               IDZ DO ROZDZIALU : 2\nROZDZIAL : 2\nBLOK (1) : A\nCZYTAJ Z BEBNA OD 100 : *A\n\
               S=A(0)+A(1)\nSTOP 1\nKONIEC : 1";
    let (it, _) = run_it(src, "");
    assert_eq!(it.flt_var("S").unwrap().to_f64(), 4.0);
}

// ---------------------------------------------------------------- translacja warunkowa

#[test]
fn conditional_sentences_skipped_without_uruchamianie() {
    // 10 §2.3 [G 221, 239]: zdanie z apostrofem lub `?` nie jest tłumaczone; nie podlega kontroli
    // (tu nieokreślone `ALARM` i ułamkowy adres), a etykieta pozostaje.
    let src = "S=1\n'S=5\n?DRUKUJ (2,4) : ALARM\n'DRUKUJ (2,3) : Z * 2\nSTOP 1";
    let (it, o) = run_it(src, "");
    assert_eq!(it.flt_var("S").unwrap().to_f64(), 1.0);
    assert_eq!(o, "");
}

#[test]
fn conditional_sentences_run_with_uruchamianie() {
    let head = |h: &str| format!("{h}\nTRANSLACJA\nS=1\n'S=5\nSTOP 1");
    let s = |src: String| run_it(&src, "").0.flt_var("S").unwrap().to_f64();
    assert_eq!(s(head("URUCHAMIANIE")), 5.0);
    assert_eq!(s(head("URUCH")), 5.0); // 4 pierwsze litery [10 §2.1]
    assert_eq!(s(head("URUCHAMIANIE : 0")), 5.0);
    // rozdział 0 (bezimienny) nie jest na liście: pomijane
    assert_eq!(s(head("URUCHAMIANIE : 3,4")), 1.0);
    assert_eq!(s("TRANSLACJA\nS=1\n'S=5\nSTOP 1".into()), 1.0);
}

// ---------------------------------------------------------------- PROGRAM wielokrotnie

#[test]
fn problem_with_repeated_program_runs_many_times() {
    // 10 §1.1 [G 228]: `PROBLEM : SAKO, PROGRAM, PROGRAM, ZAKO`; dane czytane kolejno,
    // pamięć wraca do stanu początkowego (Z = 0 przed `Z=Z+X`).
    let src =
        |h: &str| format!("{h}\nTRANSLACJA\nCZYTAJ : X\nZ=Z+X\nDRUKUJ (4.1) : Z\nLINIA\nSTOP 1");
    let o = run_it(&src("PROBLEM : SAKO, PROGRAM, PROGRAM, ZAKO"), "1.5\n2.5\n").1;
    assert_eq!(o.matches('\n').count(), 2, "{o:?}");
    assert!(o.contains("+1.5") && o.contains("+2.5"), "{o:?}");
    let o = run_it(&src("P:SAKO,PROGRAM,PROGRAM,PROGRAM,ZAKO;"), "1\n2\n3\n").1;
    assert_eq!(o.matches('\n').count(), 3, "{o:?}");
    let o = run_it(&src("PROBLEM : SAKO, PROGRAM"), "1\n2\n").1;
    assert_eq!(o.matches('\n').count(), 1, "{o:?}");
}

// ---------------------------------------------------------------- przyczyna zakończenia, POST MORTEM

#[test]
fn postmortem_is_off_by_default() {
    let (_, o) = run_it("N=3\nSTOP 7", "");
    assert_eq!(o, "");
}

#[test]
fn postmortem_stop_label_and_variables() {
    // 10 §3.4 (a): `STOP etykieta` i numer rozdziału; (b) zmienne bez adresów, całkowite bez
    // znaku i kropki, ułamkowe `+x.xxx`/`+x.xxxE+n` [JL 111, 124].
    let src = "CALKOWITE : N\nBLOK (19) : A\nN=2\nB=2.5\nC=16.5\nA(0)=1.5\nSTOP 111A";
    let prog = prog(src);
    let mut it = Interp::new(prog).unwrap();
    it.set_postmortem(true);
    let mut o = String::new();
    let r = it.run(&mut StringInput::new(""), &mut o).unwrap();
    assert_eq!(r, Termination::Stop(Some("111A".into())));
    assert!(
        o.contains("PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO STOP 111A W ROZDZIALE 0"),
        "{o}"
    );
    assert!(o.contains("POST MORTEM."), "{o}");
    assert!(o.contains("   N 2\n"), "{o}");
    assert!(o.contains("   B +2.500\n"), "{o}");
    assert!(o.contains("   C +1.650E+1\n"), "{o}");
    // blok: najwyżej 15 elementów z 20
    let a = o
        .lines()
        .find(|l| l.trim_start().starts_with("A "))
        .unwrap();
    assert_eq!(
        a.split_whitespace().count() - 1,
        POST_MORTEM_BLOCK_LIMIT,
        "{a}"
    );
    assert!(a.contains("+1.500"));
}

#[test]
fn postmortem_hard_error_gets_cause_number() {
    // 10 §3.3: koniec danych (`BK`) = przyczyna 62; dzielenie ułamkowe przez 0 (`ZZ`) = 77.
    let mut it = Interp::new(prog("CZYTAJ : X\nSTOP 1")).unwrap();
    it.set_postmortem(true);
    let mut o = String::new();
    let e = it.run(&mut StringInput::new(""), &mut o).unwrap_err();
    assert_eq!(e.code, Some(HCode::Bk));
    assert!(o.contains("PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO 62"), "{o}");
    assert_eq!(cause_number(Some(HCode::Zz)), 77);
}

#[test]
fn postmortem_step_limit_cause_513() {
    // 10 §3.3: wyczerpany czas programu = 513.
    let mut it = Interp::new(prog("1) SKOCZ DO 1\nKONIEC")).unwrap();
    it.set_postmortem(true);
    it.set_max_steps(100);
    let mut o = String::new();
    let e = it.run(&mut StringInput::new(""), &mut o).unwrap_err();
    assert_eq!(e.kind, ErrorKind::StepLimit);
    assert!(o.contains("PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO 513"), "{o}");
}
