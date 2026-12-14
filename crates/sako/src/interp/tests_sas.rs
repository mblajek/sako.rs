//! Testy wstawek SAS wykonywanych na emulowanym ZAM-41 (docs/interpreter.md §3.7, docs/sako/13).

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

/// Uruchamia program (z limitem kroków i kluczami) i zwraca interpreter, wydruk i wynik.
fn run_it(
    src: &str,
    keys: &[u8],
    max_steps: u64,
) -> (Interp<'static>, String, Result<Termination, RunError>) {
    let prog = Box::leak(Box::new(crate::parser::parse_program(src).unwrap()));
    let mut it = Interp::new(prog).unwrap();
    it.set_max_steps(max_steps);
    it.set_default_keys(keys);
    let mut o = String::new();
    let r = it.run(&mut StringInput::new(""), &mut o);
    (it, o, r)
}

fn words(f: Flt48) -> [u32; 2] {
    let (a, b) = f.to_words();
    [a, b]
}

#[test]
fn sums_integer_block_with_sob_and_b_modification() {
    // Pętla `DOA A +` z B jako indeksem i `SOB` [rozkazy §2]; wynik w zmiennej prostej.
    let src = "\
CALKOWITE : N,S,A
BLOK (3) : A
A (0) = 1
A (1) = 20
A (2) = 300
A (3) = 4000
N = 3
S = 0
JEZYK SAS : A,N,S
  UMB N
  UMA S
PETL) DOA A +
  SOB PETL
  PZA S
JEZYK SAKO
DRUKUJ (4) : S
STOP NASTEPNY
KONIEC";
    assert_eq!(out(src), " 4321");
}

#[test]
fn float_add_and_multiply_match_sako_bit_for_bit() {
    // `DOZ`/`MNZ` na zmiennych ułamkowych dają to samo co działanie w SAKO.
    let src = "\
X = 1.5
Y = 2.25
Z = 0.1
W = 3.7
JEZYK SAS : X,Y,Z,W,R,Q
  UAD X
  DOZ Y
  PAD R
  UAD Z
  MNZ W
  PAD Q
JEZYK SAKO
R2 = X + Y
Q2 = Z ◊ W
STOP NASTEPNY
KONIEC";
    let (it, _, r) = run_it(src, &[], 10_000);
    r.unwrap();
    assert_eq!(
        words(it.flt_var("R").unwrap()),
        words(it.flt_var("R2").unwrap())
    );
    assert_eq!(
        words(it.flt_var("Q").unwrap()),
        words(it.flt_var("Q2").unwrap())
    );
}

#[test]
fn text_constants_written_to_integer_block() {
    // 13 §7 T1: `'TO.BJ'` = 0o50430136; kopiowane do bloku całkowitego i drukowane w SAKO.
    let src = "\
CALKOWITE : T
BLOK (1) : T
JEZYK SAS : T
  UMA TEKS
  PZA T
  UMA TEKS + 1
  PZA T + 1
  SKO KONI
TEKS) 'TO.BJ', '[7] '
KONI)
JEZYK SAKO
DRUKUJ OKTALNIE : T (0), T (1)
STOP NASTEPNY
KONIEC";
    assert_eq!(out(src), "50.43.01.3616.67.17.00");
}

#[test]
fn reze_counter_persists_and_resets_on_chapter_reentry() {
    // `REZE` trzyma stan między wykonaniami w `POWTORZ`; ponowne wejście do rozdziału
    // ładuje obraz od nowa [G 215, §3.7]. Flaga w bloku (pamięć nie jest zerowana) odróżnia
    // pierwsze wejście od drugiego.
    let src = "\
CALKOWITE : S,K,F
BLOK (0) : F
*) S = 0
JEZYK SAS : S
  UMA LICZ
  DOA JEDN
  PZA LICZ
  UMA LICZ
  PZA S
  SKO KONI
LICZ) REZE 1
JEDN) 1
KONI)
JEZYK SAKO
DRUKUJ (1) : S
POWTORZ : K = 1(1)3
F (0) = F (0) + 1
GDY F (0) > 1 : 9E, INACZEJ 8E
8E) IDZ DO ROZDZIALU : 0
9E) STOP NASTEPNY
KONIEC";
    let o = out(src);
    let nums: Vec<&str> = o.split_whitespace().collect();
    assert_eq!(nums, ["1", "2", "3", "1", "2", "3"], "{o:?}");
}

#[test]
fn sto_ends_program_with_cause() {
    // `STO x`, x ≤ 399: zakończenie z przyczyną x [rozkazy §7.2]
    let src = "JEZYK SAS\n  STO 7\nJEZYK SAKO\nDRUKUJ (1) : 5\nKONIEC";
    let prog = crate::parser::parse_program(src).unwrap();
    let mut it = Interp::new(&prog).unwrap();
    let mut o = String::new();
    let r = it.run(&mut StringInput::new(""), &mut o);
    assert_eq!(r, Ok(Termination::Sto(7)));
    assert!(o.is_empty(), "po STO nic się nie wykonuje: {o:?}");
    assert_eq!(
        it.termination_text(&r),
        "PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO 7 W ROZDZIALE 0"
    );
}

#[test]
fn sto_400_and_above_is_runtime_error() {
    let src = "JEZYK SAS\n  STO 504\nJEZYK SAKO\nKONIEC";
    let prog = crate::parser::parse_program(src).unwrap();
    let mut it = Interp::new(&prog).unwrap();
    let r = it.run(&mut StringInput::new(""), &mut String::new());
    let e = r.clone().unwrap_err();
    assert_eq!(
        (e.kind, e.cause, e.code),
        (ErrorKind::Program, Some(504), None)
    );
    assert_eq!(
        it.termination_text(&r),
        "PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO 504"
    );
}

#[test]
fn illegal_instruction_is_cause_512() {
    // `PLA` jest nielegalne przy F = 0 [rozkazy §3.3]
    let e = err("JEZYK SAS\n  PLA\nJEZYK SAKO\nKONIEC");
    assert_eq!((e.kind, e.cause), (ErrorKind::Program, Some(512)));
    // słowo z obszaru SO: rozkaz spod adresu 6 to `STO 506`
    let e = err("JEZYK SAS\n  SKO 6\nJEZYK SAKO\nKONIEC");
    assert_eq!(e.cause, Some(506));
}

const FLT_OVERFLOW: &str = "\
X = 1.E75
JEZYK SAS : X,R
  UAD X
  MNZ X
  PAD R
JEZYK SAKO
DRUKUJ (1) : 5
STOP NASTEPNY
KONIEC";

#[test]
fn float_overflow_in_sas_is_zn_like_sako() {
    // PO 10.5: błąd zmiennoprzecinkowy we wstawce to ten sam `ZN` co w wyrażeniu SAKO
    let e = err(FLT_OVERFLOW);
    let sako = err("X = 1.E75\nR = X ◊ X");
    assert_eq!(e.code, Some(HCode::Zn));
    assert_eq!((e.code, &e.message), (sako.code, &sako.message));
    // dzielenie przez zero
    let e = err("X = 1.\nY = 0.\nJEZYK SAS : X,Y,R\n  UAD X\n  DZZ Y\n  PAD R\nJEZYK SAKO\nKONIEC");
    assert_eq!(e.code, Some(HCode::Zz));
}

#[test]
fn niweluj_nadmiary_silences_sas_overflow() {
    let src = format!("NIWELUJ NADMIARY : TAK\nTRANSLACJA\n{FLT_OVERFLOW}");
    let (it, o, r) = run_it(&src, &[], 10_000);
    r.unwrap();
    assert_eq!(o.trim(), "5");
    let sako = {
        let (it, _, r) = run_it(
            "NIWELUJ NADMIARY : TAK\nTRANSLACJA\nX = 1.E75\nR = X ◊ X",
            &[],
            100,
        );
        r.unwrap();
        it.flt_var("R").unwrap()
    };
    assert_eq!(words(it.flt_var("R").unwrap()), words(sako));
}

#[test]
fn sas_overflow_seen_by_gdy_byl_nadmiar_and_back() {
    // PO 10.6: wskaźnik nadmiaru SAKO i N to jedna wielkość
    let src = "\
CALKOWITE : X
X = 8000000
JEZYK SAS : X
  UMA X
  DOA X
JEZYK SAKO
GDY BYL NADMIAR : 1A, INACZEJ 1B
1A) DRUKUJ (1) : 1
STOP 1
1B) DRUKUJ (1) : 2
STOP 2
KONIEC";
    assert_eq!(out(src).trim(), "1");
    // odwrotnie: nadmiar SAKO widziany przez `PZN`, który go czyści
    let src = "\
CALKOWITE : X,R
X = 8000000 + 8000000
R = 0
JEZYK SAS : R
  PZN
  SKO TAK
  SKO KONI
TAK) UMA JEDN
  PZA R
  SKO KONI
JEDN) 1
KONI)
JEZYK SAKO
DRUKUJ (1) : R
GDY BYL NADMIAR : 1A, INACZEJ 1B
1A) DRUKUJ (1) : 7
STOP 1
1B) DRUKUJ (1) : 8
STOP 2
KONIEC";
    let o = out(src);
    let n: Vec<&str> = o.split_whitespace().collect();
    assert_eq!(n, ["1", "8"], "{o:?}");
}

#[test]
fn sko_to_end_label_leaves_insert() {
    let src = "\
CALKOWITE : R
R = 1
JEZYK SAS : R
  SKO KONI
  UMA DWA
  PZA R
DWA) 2
KONI)
JEZYK SAKO
DRUKUJ (1) : R
STOP NASTEPNY
KONIEC";
    assert_eq!(out(src).trim(), "1");
}

#[test]
fn jump_outside_insert_is_error() {
    // PO 10.7
    let e = err("JEZYK SAS\n  SKO 1000\nJEZYK SAKO\nKONIEC");
    assert_eq!(e.kind, ErrorKind::Program);
    assert!(e.message.contains("skok poza wstawkę"), "{e}");
    // wejście do SO (adres 34 = pułapka symbolicznego we/wy) jest nieobsługiwane
    let e = err("JEZYK SAS\n  SKO 34\nJEZYK SAKO\nKONIEC");
    assert_eq!(e.kind, ErrorKind::Unsupported);
    assert!(
        e.message
            .contains("wejście do systemu operacyjnego (adres 34)"),
        "{e}"
    );
}

#[test]
fn translation_errors_have_numbers() {
    for (src, code) in [
        ("  FOO 1", 12),
        ("  UMA 99999999", 13),
        ("  PISZ2 (A)", 48),
        ("  SSL .SS1", 54),
    ] {
        let e = err(&format!("JEZYK SAS : A\n{src}\nJEZYK SAKO\nKONIEC"));
        assert_eq!(e.translator_code, Some(code), "{src}: {e}");
        assert!(
            e.message.starts_with(&format!("błąd translacji {code}")),
            "{e}"
        );
        assert_eq!(e.line, 2, "{src}");
    }
}

#[test]
fn insert_in_subprogram_on_local_variable() {
    let src = "\
Y = WP(2.)
STOP NASTEPNY
PODPROGRAM : WP(A)
CALKOWITE : T
JEZYK SAS : T
  UMA STA
  PZA T
  SKO KONI
STA) 77
KONI)
JEZYK SAKO
DRUKUJ (2) : T
WP() = A
WROC
KONIEC";
    assert_eq!(out(src).trim(), "77");
}

// ---- Etap 2: ramka podprogramu [13 §5], interpreter §3.7 ----

#[test]
fn sin_address_example_from_g356() {
    // Przykład z [G 356] dosłownie (13 §5.3). G nie podaje wydruku (druk bez komentarza).
    // Blok całkowity `A` idzie za formalny ułamkowy: tryb ścisły (PO 6.2) nie sprawdza typu
    // bloków formalnych z listy `JEZYK SAS`, bo wstawka typu nie uwzględnia [G 349].
    // Oczekujemy adresu zastępczego `SIN` zamaskowanego do 12 bitów (`B) = 7777`).
    let src = "\
CALKOWITE : A
BLOK (0) : A
(*A) = F (SIN( ))
LINIA
DRUKUJ (5) : A
LINIA
STOP NASTEPNY
PODPROGRAM: (*A) = F (SI( ))
JEZYK SAS : A
UMA  A - 2
MNL  B
UEB  0
PZA  A*
WRO  A-4
B) = 7777
JEZYK SAKO
KONIEC";
    let (it, o, r) = run_it(src, &[], 10_000);
    r.unwrap_or_else(|e| panic!("{e}; wydruk {o:?}"));
    let e = it.sas_surr.get(&sas::SurrKey::Std("SIN".into())).unwrap();
    assert_eq!(o.trim().parse::<usize>().unwrap(), e & 0o7777, "{o:?}");
}

#[test]
fn sas_function_sum_fractional_and_integer() {
    // Funkcja w SAS: wartość w A,M (ułamkowa) albo A (całkowita) [G 356, 13 §5.2].
    let src = "\
Z = PLUS(1.5, 2.25)
STOP NASTEPNY
PODPROGRAM: PLUS(X,Y)
JEZYK SAS : X,Y
  UAM X
  DOZ Y
  WRO X-2
JEZYK SAKO
KONIEC";
    let (it, o, r) = run_it(src, &[], 10_000);
    r.unwrap_or_else(|e| panic!("{e}; {o:?}"));
    assert_eq!(it.flt_var("Z").unwrap().to_f64(), 3.75);
    let src = "\
CALKOWITE : PLUS, Z
Z = PLUS(3, 4)
STOP NASTEPNY
PODPROGRAM: PLUS(X,Y)
CALKOWITE : PLUS, X, Y
JEZYK SAS : X,Y
  UMA X
  DOA Y
  WRO X-2
JEZYK SAKO
KONIEC";
    let (it, o, r) = run_it(src, &[], 10_000);
    r.unwrap_or_else(|e| panic!("{e}; {o:?}"));
    assert_eq!(it.int_var("Z"), Some(7));
}

#[test]
fn sas_writes_caller_block_through_indirect_b() {
    // `PZA C*` z `UEB`: adres pośredni z bitem B zmienia blok wywołującego.
    let src = "\
CALKOWITE : I
BLOK (3) : T
T (0) = 0.
T (1) = 0.
T (2) = 0.
T (3) = 0.
I = 2
(*T) = ZAP(*T, I)
STOP NASTEPNY
PODPROGRAM: (*C) = ZAP(*D, N)
CALKOWITE : N
JEZYK SAS : C,N
  UMB N
  UAM STA
  PAD C*
  SKO KONI
STA) 5.
KONI)
JEZYK SAKO
WROC
KONIEC";
    let (it, o, r) = run_it(src, &[], 10_000);
    r.unwrap_or_else(|e| panic!("{e}; {o:?}"));
    let t = it.ctx.blk(var_key("T")).base;
    let at = |k: usize| {
        it.load(t as i64 + 2 * k as i64, false, 0)
            .unwrap()
            .to_flt()
            .to_f64()
    };
    assert_eq!((at(0), at(1), at(2), at(3)), (0.0, 0.0, 5.0, 0.0));
}

#[test]
fn simple_result_set_in_insert_reaches_caller() {
    // Wynik prosty ustawiony we wstawce: po `WROC` w SAKO i po `WRO` z wstawki.
    let body = "\
PODPROGRAM: (R) = P(X)
CALKOWITE : R, X
JEZYK SAS : R,X
  UMA X
  DOA X
  PZA R
";
    let main = "CALKOWITE : S\n(S) = P(21)\nDRUKUJ (3) : S\nSTOP NASTEPNY\n";
    let o = out(&format!("{main}{body}JEZYK SAKO\nWROC\nKONIEC"));
    assert_eq!(o.trim(), "42");
    let o = out(&format!("{main}{body}  WRO X-2\nJEZYK SAKO\nKONIEC"));
    assert_eq!(o.trim(), "42");
}

#[test]
fn calling_function_surrogate_is_error() {
    let src = "\
(*A) = F (SIN( ))
STOP NASTEPNY
PODPROGRAM: (*A) = F (SI( ))
BLOK (0) : A
JEZYK SAS : A
  SKO A-2*
JEZYK SAKO
WROC
KONIEC";
    let e = err(&format!("BLOK (0) : A\n{src}"));
    assert!(
        e.message
            .contains("wywołanie funkcji SAKO z wstawki nieobsługiwane"),
        "{e}"
    );
}

#[test]
fn address_35_is_plain_system_entry_in_main_program() {
    // PO 10.7: słowo 35 to zwykłe wejście do SO jak 34 i 36; program główny nie ma powrotu.
    for a in [34, 35, 36] {
        let e = err(&format!("JEZYK SAS\n  SKO {a}\nJEZYK SAKO\nKONIEC"));
        assert!(
            e.message
                .contains(&format!("wejście do systemu operacyjnego (adres {a})")),
            "{e}"
        );
    }
}

#[test]
fn address_35_is_plain_system_entry_in_subprogram() {
    let src = "\
(S) = P(1)
STOP NASTEPNY
PODPROGRAM: (R) = P(X)
CALKOWITE : R, X
JEZYK SAS : R,X
  SKO 35
JEZYK SAKO
WROC
KONIEC";
    let e = err(&format!("CALKOWITE : S\n{src}"));
    assert!(
        e.message
            .contains("wejście do systemu operacyjnego (adres 35)"),
        "{e}"
    );
}

#[test]
fn frame_return_address_is_only_what_f_holds_at_entry() {
    // Nadpisane `F'` + `WRO F'`: cel inny niż adres z chwili wejścia, więc skok poza wstawkę.
    let src = "\
CALKOWITE : S
(S) = P(3000)
STOP NASTEPNY
PODPROGRAM: (R) = P(X)
CALKOWITE : R, X
JEZYK SAS : R,X
  UMA X
  PZA X-2
  WRO X-2
JEZYK SAKO
KONIEC";
    let e = err(src);
    assert!(e.message.contains("skok poza wstawkę SAS"), "{e}");
}

#[test]
fn list_is_cumulative_over_later_inserts() {
    // PO 10.2: druga wstawka bez listy widzi nazwy z pierwszej
    let src = "\
CALKOWITE : N
N = 5
JEZYK SAS : N
  SKO KONI
KONI)
JEZYK SAKO
JEZYK SAS
  UMA N
  DOA N
  PZA N
JEZYK SAKO
DRUKUJ (2) : N
STOP NASTEPNY
KONIEC";
    assert_eq!(out(src).trim(), "10");
}

#[test]
fn infinite_loop_hits_step_limit() {
    let (_, _, r) = run_it("JEZYK SAS\n  SKO *\nJEZYK SAKO\nKONIEC", &[], 1000);
    assert_eq!(r.unwrap_err().kind, ErrorKind::StepLimit);
}

#[test]
fn cka_reads_keys_from_the_left() {
    // klucz n na bicie n od lewej: klucz 3 → 1 << 20, klucz 5 → 1 << 18
    let src = "\
CALKOWITE : R
JEZYK SAS : R
  CKA
  PZA R
JEZYK SAKO
DRUKUJ (8) : R
STOP NASTEPNY
KONIEC";
    let (_, o, r) = run_it(src, &[3, 5], 1000);
    r.unwrap();
    assert_eq!(o.trim(), ((1 << 20) + (1 << 18)).to_string());
}

#[test]
fn insert_addresses_are_machine_addresses() {
    // `ADR` zwraca adres maszynowy: za obszarem SO i kodem wstawek [§3.7]
    let src = "CALKOWITE : R\nBLOK (3) : A\nJEZYK SAS\n  SKO KONI\nKONI)\nJEZYK SAKO\nR = ADR (A)\nKONIEC";
    let (it, _, _) = run_it(src, &[], 100);
    let base = it.ctx.blk(var_key("A")).base;
    assert!(base > SYS_WORDS);
    assert_eq!(it.int_var("R"), Some(base as i32));
}

#[test]
fn bad_sas_text_is_translation_error() {
    let e = err("JEZYK SAS\n  ----------\nJEZYK SAKO\nKONIEC");
    assert_eq!(e.translator_code, Some(14));
}

// --- Poprawki z przeglądu review4 (work/review4/*.sako) ---

#[test]
fn review4_1_simple_result_zeroed_in_insert_is_set() {
    // r5.sako: `PZA R` przy A = 0 daje wartość równą początkowej, a wynik ma być ustawiony.
    let src = "\
CALKOWITE : S
S = 99
(S) = P(21)
DRUKUJ (3) : S
LINIA
STOP NASTEPNY
PODPROGRAM: (R) = P(X)
CALKOWITE : R, X
JEZYK SAS : R,X
  PZA R
JEZYK SAKO
WROC
KONIEC";
    assert_eq!(out(src).trim(), "0");
}

#[test]
fn review4_2_insert_ending_at_32768_exits() {
    // e2.sako: 856 + 31912 = 32768; wyjście przez LR = 0 (15 bitów).
    let src = "\
JEZYK SAS
  SKO L2
  REZE 31910
L2) NNR
JEZYK SAKO
TEKST :
DONE
STOP NASTEPNY
KONIEC";
    assert!(out(src).contains("DONE"));
}

#[test]
fn review4_2_variables_beyond_address_space_are_error_21() {
    // e1.sako: zmienna dostaje adres >= 32768; błąd translacji 21 już w planie.
    let src = "\
CALKOWITE : S
S = 1
JEZYK SAS : S
  UMA S
  DOA S
  PZA S
  SKO KONI
  REZE 31908
KONI)
JEZYK SAKO
DRUKUJ (4) : S
LINIA
STOP NASTEPNY
KONIEC";
    let e = Interp::new(Box::leak(Box::new(
        crate::parser::parse_program(src).unwrap(),
    )))
    .err()
    .expect("błąd");
    assert_eq!(e.translator_code, Some(21), "{e}");
}

#[test]
fn review4_3_jezyk_sako_inside_comment_does_not_end_insert() {
    // c1.sako
    let src = "\
JEZYK SAS
/* komentarz
JEZYK SAKO jest nizej
*/
  SKO KONI
KONI)
JEZYK SAKO
TEKST :
OK
STOP NASTEPNY
KONIEC";
    assert!(out(src).contains("OK"));
}

#[test]
fn review4_4_jump_to_undefined_so_words_is_error() {
    for target in [0, 3, 12, 15, 32, 33] {
        let src = format!("JEZYK SAS\n  SKO {target}\nJEZYK SAKO\nSTOP NASTEPNY\nKONIEC");
        let e = err(&src);
        assert!(
            e.message.contains("wejście do systemu operacyjnego"),
            "SKO {target}: {e}"
        );
    }
}
