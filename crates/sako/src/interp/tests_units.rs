//! Testy podprogramów, funkcji definiowanych i rozdziałów: „Przypadki testowe” z
//! docs/sako/08 §10 (T1–T17) i reguły z §2–6 (odsyłacze `[G n]`, `[SB n]`, `[JL n]`, `[W2 n]`).
//! Programy ZAM-2 (T1, T2) przepisano na składnię ZAM-41 (bez `USTAW SKALE`, mnożenie `◊`;
//! w ZAM-41 minus jednoargumentowy obejmuje całe wyrażenie [G 56–57], więc `-B+x` zapisano `x-B`).

use super::*;
use crate::num::decimal::parse_flt_literal;

fn run(src: &str, data: &str) -> (String, Result<Termination, RunError>) {
    run_source(src, data)
}

fn out(src: &str, data: &str) -> String {
    let (o, r) = run(src, data);
    r.unwrap_or_else(|e| panic!("błąd: {e}\nwydruk: {o:?}"));
    o
}

/// Błąd analizy statycznej (faza translacji, `Interp::new`) albo wykonania.
fn err(src: &str) -> RunError {
    run(src, "").1.unwrap_err()
}

fn flt(s: &str) -> Flt48 {
    parse_flt_literal(s).unwrap()
}

fn run_it(src: &str, data: &str) -> (Interp<'static>, String) {
    let prog = Box::leak(Box::new(crate::parser::parse_program(src).unwrap()));
    let mut it = Interp::new(prog).unwrap();
    let mut o = String::new();
    it.run(&mut StringInput::new(data), &mut o)
        .unwrap_or_else(|e| panic!("błąd: {e}\nwydruk: {o:?}"));
    (it, o)
}

fn f64_of(it: &Interp<'_>, name: &str) -> f64 {
    it.flt_var(name).expect(name).to_f64()
}

// ---------------------------------------------------------------- T1, T2 [W2 69–77]

#[test]
fn t1_function_two_wroc_shared_label() {
    // 08 T1 [W2 69–70]: nazwy lokalne (A,B,C vs U,V,T), etykieta `1)` w programie głównym
    // i w podprogramie, dwa `WROC`, funkcja woła funkcję języka `PWK`.
    let src = "\
CZYTAJ: U,V,T
Z=U+V◊WP(U,V+U,T)◊WP(U,V-U,T)
LINIA
DRUKUJ(4.3): Z
STOP 1
PODPROGRAM: WP(A,B,C)
GDY A>0: NASTEPNY,INACZEJ 1
WP()=(PWK(B*2-4◊A◊C)-B)/(2◊A)
WROC
1) WP()=(-B-PWK(B*2-4◊A◊C))/(2◊A)
WROC
KONIEC";
    // WP(1,5,2.25) = -0.5, WP(1,3,2.25) = -1.5, Z = 1 + 4(-0.5)(-1.5) = 4 [W2 70]
    let (it, o) = run_it(src, "1.\n4.\n2.25");
    assert_eq!(f64_of(&it, "Z"), 4.0);
    assert!(o.ends_with("+4.000"), "{o:?}");
}

#[test]
fn t2_formal_function_with_podstaw() {
    // 08 T2 [W2 75–77]: `PODSTAW : FUNKCJA(.,ALFA)` zostawia pierwszy argument pusty, `PMS` woła
    // `F(A)` z jednym argumentem; ALFA zapamiętane w podprogramie wołanym [G 195, SB 80].
    let src = "\
PODSTAW : FUNKCJA(.,ALFA)
X = PMS(1., 2., FUNKCJA(), 0.00001)
DRUKUJ(10.5): ALFA, X
STOP 1
PODPROGRAM: PMS(A, B, F(), DOKLADNOSC)
X = F(A)
Y = F(B)
1) C = (Y◊A-X◊B)/(Y-X)
Z = F(C)
GDY ABS(Z) > DOKLADNOSC: NASTEPNY, INACZEJ 3
GDY SGN(1,Z) = SGN(1,Y): NASTEPNY, INACZEJ 2
Y = Z
B = C
SKOCZ DO 1
2) X = Z
A = C
SKOCZ DO 1
3) PMS() = C
WROC
PODPROGRAM: FUNKCJA(X, ALFA)
FUNKCJA() = SIN(1.570796◊X)-ALFA◊X
WROC
KONIEC";
    // ALFA = 0: pierwiastek 2 (sin(π/2·x) = 0 dla x = 2) [W2 76]
    let (it, o) = run_it(
        &src.replace(
            "PODSTAW : FUNKCJA(.,ALFA)",
            "ALFA = 0.\nPODSTAW : FUNKCJA(.,ALFA)",
        ),
        "",
    );
    assert!((f64_of(&it, "X") - 2.0).abs() < 1e-4, "{o}");
    // ALFA = 1: pierwiastek 1 [W2 76]
    let (it, _) = run_it(
        &src.replace(
            "PODSTAW : FUNKCJA(.,ALFA)",
            "ALFA = 1.\nPODSTAW : FUNKCJA(.,ALFA)",
        ),
        "",
    );
    assert!((f64_of(&it, "X") - 1.0).abs() < 1e-4);
    // ALFA = 0.5: pierwiastek równania sin(πx/2) = αx (druk W2 76: `+0.50000 +1.5…`)
    let (it, _) = run_it(
        &src.replace(
            "PODSTAW : FUNKCJA(.,ALFA)",
            "ALFA = 0.5\nPODSTAW : FUNKCJA(.,ALFA)",
        ),
        "",
    );
    let x = f64_of(&it, "X");
    assert!(
        ((std::f64::consts::FRAC_PI_2 * x).sin() - 0.5 * x).abs() < 1e-3,
        "x = {x}"
    );
}

// ---------------------------------------------------------------- T6, T7 [SB 24–30]

#[test]
fn t6_sh_function_and_nested_calls() {
    // 08 T6 [SB 24–28]: `SH` z lokalnymi A, B; nazwa krótsza niż 3 znaki; `Y ≈ 94.0722`.
    let src = "\
X = 0.2
FI = 1.5
Y = SIN(X - FI)◊SH(X - FI)+COS(2◊X)◊(SH(2◊FI))*2
STOP 1
PODPROGRAM : SH(X)
A = EXP(X)
B = EXP(-X)
SH() = (A - B) / 2
WROC
KONIEC";
    let (it, _) = run_it(src, "");
    assert!(
        (f64_of(&it, "Y") - 94.0722).abs() < 1e-3,
        "{}",
        f64_of(&it, "Y")
    );
    // funkcja woła funkcję: `TH() = SH(X)/CH(X)` jest dozwolone [SB 28]
    let src = "\
X = 0.5
Y = TH(X)
STOP 1
PODPROGRAM : SH(X)
SH() = (EXP(X) - EXP(-X)) / 2
WROC
PODPROGRAM : CH(X)
CH() = (EXP(X) + EXP(-X)) / 2
WROC
PODPROGRAM : TH(X)
TH() = SH(X)/CH(X)
WROC
KONIEC";
    let (it, _) = run_it(src, "");
    assert!((f64_of(&it, "Y") - 0.5f64.tanh()).abs() < 1e-8);
}

#[test]
fn t7_dlugosc_four_args() {
    // 08 T7 [SB 29–30]: DLUGOSC(0,1,3,2) + DLUGOSC(3,2,5,-1) + DLUGOSC(5,-1,0,1) = 12.1530
    let src = "\
X=0
Y=1
U=3
V=2
P=5
Q=-1
A=DLUGOSC(X,Y,U,V)
B=DLUGOSC(U,V,P,Q)
C=DLUGOSC(P,Q,X,Y)
S=A+B+C
STOP NASTEPNY
PODPROGRAM : DLUGOSC (X,Y,U,V)
DLUGOSC () = PWK ((X-U)*2 + (Y-V)* 2)
WROC
KONIEC";
    let (it, _) = run_it(src, "");
    assert!((f64_of(&it, "S") - 12.1530).abs() < 1e-3);
}

// ---------------------------------------------------------------- T8, T10 [SB 64–76]

#[test]
fn t8_block_formal_and_struktura() {
    // 08 T8 [SB 64–67]: blok przez nazwę, `STRUKTURA` formalnego; ten sam blok jako dwa argumenty.
    let src = "\
BLOK (2) : A,B
CZYTAJ: *A, *B
P = ILOCZYN(*A, *B)
Q = ILOCZYN(*A, *A)
R = ILOCZYN(*B, *B)
C = P/PWK (Q◊R)
STOP NASTEPNY
PODPROGRAM : ILOCZYN (*U, *V)
CALKOWITE : I
STRUKTURA (2) : U,V
S=0
*) S = S + U(I)◊V(I)
POWTORZ : I=0(1)2
ILOCZYN ( ) = S
WROC
KONIEC";
    let (it, _) = run_it(src, "-1. 2.5 -0.76 *\n10. 8.1 -3.01 *\n");
    assert!((f64_of(&it, "C") - 0.339071).abs() < 1e-5);
}

#[test]
fn t10_results_simple_and_block() {
    // 08 T10 / 4.4 [SB 72–76, G 183]: wyniki proste kopiowane po powrocie (`(X,Y)=TRANS(X,…)`),
    // blokowe przez nazwę; wyrażenie jako argument; `2.0` i `6/3` to błąd typu, `ENT(6/3)` poprawne.
    let trans = "\
PODPROGRAM:(U,V)=TRANS(X,Y,ALFA)
U=X◊COS(ALFA) + Y◊SIN(ALFA)
V=Y◊COS(ALFA) - X◊SIN(ALFA)
WROC
KONIEC";
    let (it, _) = run_it(
        &format!("P=1.\nQ=2.\nBETA=0.5\n(R,S)=TRANS(P,Q,BETA)\nSTOP 1\n{trans}"),
        "",
    );
    let (c, s) = (0.5f64.cos(), 0.5f64.sin());
    assert!((f64_of(&it, "R") - (c + 2.0 * s)).abs() < 1e-8);
    assert!((f64_of(&it, "S") - (2.0 * c - s)).abs() < 1e-8);
    // wynik i argument o tej samej nazwie: argument skopiowany przed wywołaniem, wynik po [W2 166]
    let (it, _) = run_it(
        &format!("X=1.\nY=2.\nBETA=0.5\n(X,Y)=TRANS(X,Y,BETA)\nSTOP 1\n{trans}"),
        "",
    );
    assert!((f64_of(&it, "X") - (c + 2.0 * s)).abs() < 1e-8);
    assert!((f64_of(&it, "Y") - (2.0 * c - s)).abs() < 1e-8);

    let su = "\
PODPROGRAM:(*R)=SU(*X, *Y,N)
CALKOWITE:N,I
STRUKTURA(N):R,X,Y
*)R(I)=X(I)+Y(I)
POWTORZ:I=0(1)N
WROC
KONIEC";
    let main = "BLOK(2):U,V,W,T\nCZYTAJ:*U,*V\n(*T)=SU(*U, *V,2)\n";
    let (it, _) = run_it(
        &format!("{main}STOP 1\n{su}"),
        "1. 2. 3. *\n10. 20. 30. *\n",
    );
    let t = it.ctx.blocks[&var_key("T")].base;
    for (k, want) in ["11.", "22.", "33."].iter().enumerate() {
        assert_eq!(
            it.load(t as i64 + 2 * k as i64, false, 0).unwrap().to_flt(),
            flt(want)
        );
    }
    // wyrażenie jako argument [SB 75]
    let (it, _) = run_it(
        &format!("BLOK(2):U,V,T\nCZYTAJ:*U,*V\n(*T)=SU(*U,*V,1+1)\nSTOP 1\n{su}"),
        "1. 2. 3. *\n1. 1. 1. *\n",
    );
    assert_eq!(
        it.load(it.ctx.blocks[&var_key("T")].base as i64 + 4, false, 0)
            .unwrap()
            .to_flt(),
        flt("4.")
    );
    // błędne: `2.0` i `6/3` dla całkowitego N; poprawne `ENT(6/3)` [SB 75–76]
    for bad in ["2.0", "6/3"] {
        let e = err(&format!(
            "BLOK(2):U,V,T\n(*T)=SU(*U,*V,{bad})\nSTOP 1\n{su}"
        ));
        assert_eq!(e.kind, ErrorKind::Program);
        assert!(e.message.contains("błąd translacji 30"), "{e}");
    }
    let (o, r) = run(
        &format!("BLOK(2):U,V,T\n(*T)=SU(*U,*V,ENT(6/3))\nSTOP 1\n{su}"),
        "",
    );
    r.unwrap_or_else(|e| panic!("{e} {o}"));
}

#[test]
fn t9_integer_function_and_declaration_per_unit() {
    // 08 T9 [SB 70–71, G 193]: `CALKOWITE : SILNIA` w obu jednostkach; C(10,3) = 120.
    let src = "\
CALKOWITE:N,M,C,SILNIA
CZYTAJ:N,M
C=SILNIA(N)/(SILNIA(M)◊SILNIA(N-M))
DRUKUJ(10):C
STOP NASTEPNY
PODPROGRAM:SILNIA(K)
CALKOWITE:SILNIA,K,I,J
*)GDY I=0:NASTEPNY,INACZEJ 1
J=1
SKOCZ DO 2
1)J=J◊I
2)POWTORZ:I=0(1)K
SILNIA()=J
WROC
KONIEC:O";
    assert_eq!(out(src, "10\n3"), "        120"); // pole 10 + odstęp [07 §2.9]
}

#[test]
fn t11_integral_with_function_argument() {
    // 08 T11 / 4.5 [SB 78–80]: `CALKA(A,B,F())`; `PODSTAW:H(.,K)` dostarcza drugi argument H.
    let src = "\
CZYTAJ:K
I1=CALKA(0.0,1.0,G())
PODSTAW:H(.,K)
I2=CALKA(0.5,1.0,H())
STOP NASTEPNY
PODPROGRAM:CALKA(A,B,F())
DX=(B-A)/8
S=0
*)S=S+F(X)
POWTORZ:X=A(DX)B
CALKA()=(B-A)◊S/9
WROC
PODPROGRAM:G(X)
G()=PWK(1-X*3)
WROC
PODPROGRAM:H(X, K)
H()=PWK(1-K◊SIN(X)*2)
WROC
KONIEC:O";
    let (it, _) = run_it(src, "0.5");
    assert!(
        (f64_of(&it, "I1") - 0.789349).abs() < 1e-4,
        "{}",
        f64_of(&it, "I1")
    );
    assert!(
        (f64_of(&it, "I2") - 0.437258).abs() < 1e-3,
        "{}",
        f64_of(&it, "I2")
    );
}

#[test]
fn t12_three_results_and_name_clash() {
    // 08 T12 [JL 143–145]: trzy wyniki całkowite; `beta` całkowita w programie głównym i formalna
    // ułamkowa w podprogramie; lokalne `btst`, `btm`; obcięcie `ent`.
    let src = "\
calkowite:alfa,beta,gama
fi=6.4
(alfa,beta,gama)=rad(fi)
stop 100
podprogram:(st,min,sek)=rad(beta)
calkowite:st,min,sek
btst=(180/3.141592654)◊beta
st=ent(btst)
btm=(btst-st)◊60
min=ent(btm)
sek=ent((btm-min)◊60+0.5)
wroc
koniec:0";
    let (it, _) = run_it(src, "");
    assert_eq!(
        (it.int_var("ALFA"), it.int_var("BETA"), it.int_var("GAMA")),
        (Some(366), Some(41), Some(35))
    );
}

// ---------------------------------------------------------------- T15, T16 [G 202, 206]

#[test]
fn t15_side_effect_order_of_operands() {
    // 08 T15 [G 202]: pierwszy `B(1)` ma 3, trzeci 2 (funkcja ustawia B1(1)=2); G nie ustawia
    // wartości `F`, więc dopisano `F() = 0.` (inaczej błąd, UNSET_VALUE_IS_ERROR).
    let src = "\
BLOK (1) : B
B (1) = 3.
1) A = B (1) + F (*B) + B (1)
STOP NASTEPNY
PODPROGRAM : F (* B1)
STRUKTURA (1) : B1
B1 (1) = 2.
F () = 0.
WROC
KONIEC";
    let (it, _) = run_it(src, "");
    assert_eq!(it.flt_var("A"), Some(flt("5.")));
    // bez `F() = …` wartość jest nieokreślona: błąd (08 §11 pkt 9)
    let e = err(&src.replace("F () = 0.\n", ""));
    assert!(e.message.contains("nie otrzymała wartości"), "{e}");
}

#[test]
fn t16_zero_field_of_given_size() {
    // 08 T16 / 4.2 [G 206]: blok 7×4 przez nazwę i liczba elementów przez wartość.
    let sub = "\
PODPROGRAM : ( )= F(*A,N)
CALKOWITE : N,I
STRUKTURA (N-1) : A
A (=I) = 0.
WROC
KONIEC";
    let main = "\
CALKOWITE : I,J
BLOK (6,3) : A,B
A (=I,=J) = 1.
B (=I,=J) = 1.
";
    let (it, _) = run_it(&format!("{main}( )= F(*A, 7◊4)\nSTOP 1\n{sub}"), "");
    let (a, b) = (
        it.ctx.blocks[&var_key("A")].base as i64,
        it.ctx.blocks[&var_key("B")].base as i64,
    );
    // wszystkie 28 elementów A wyzerowane, B bez zmian
    for k in 0..28 {
        assert_eq!(
            it.load(a + 2 * k, false, 0).unwrap().to_flt(),
            flt("0."),
            "A {k}"
        );
        assert_eq!(
            it.load(b + 2 * k, false, 0).unwrap().to_flt(),
            flt("1."),
            "B {k}"
        );
    }
    // 56 elementów od B wchodzi w sąsiedni blok A (B leży niżej) [G 206, PO 6.4]
    let (it, _) = run_it(&format!("{main}( )= F(*B, 7◊4◊2)\nSTOP 1\n{sub}"), "");
    let (a, b) = (
        it.ctx.blocks[&var_key("A")].base as i64,
        it.ctx.blocks[&var_key("B")].base as i64,
    );
    assert_eq!(it.load(b + 2 * 27, false, 0).unwrap().to_flt(), flt("0."));
    assert_eq!(it.load(a + 2 * 27, false, 0).unwrap().to_flt(), flt("0."));
}

// ---------------------------------------------------------------- argumenty i PODSTAW [G 181–190]

#[test]
fn podstaw_keeps_arguments_between_calls() {
    // G 189–190: kropka = „nie podstawiaj”, podstawienia trwają; forma łączna z wynikiem blokowym.
    let src = "\
BLOK (0) : B,C
B = 100.
A = 1.
PODSTAW : F (A, ., *B)
(*C) = F( ., 2.)
R1 = C
(*C) = F( ., 5.)
R2 = C
A = 7.
PODSTAW : F (A)
( )= F (., 5., ., * C)
R3 = C
STOP 1
PODPROGRAM : (*C1) = F (A1, K1, *B1)
STRUKTURA (0) : B1, C1
C1 = A1 + K1 + B1
WROC
KONIEC";
    let (it, _) = run_it(src, "");
    // F(A=1,K=2,B=100) = 103; F(A=1,K=5,B) = 106; po `PODSTAW : F (A)` A=7: 112
    assert_eq!(it.flt_var("R1"), Some(flt("103.")));
    assert_eq!(it.flt_var("R2"), Some(flt("106.")));
    assert_eq!(it.flt_var("R3"), Some(flt("112.")));
}

#[test]
fn formal_value_args_persist_and_changes_stay() {
    // G 196, 204: zmiana formalnej w podprogramie zostaje do następnego podstawienia, ale nie
    // zmienia zmiennej aktualnej [G 194].
    let src = "\
X = 10.
PODSTAW : INC (X)
( ) = INC
( ) = INC
Y = INC (.)
STOP 1
PODPROGRAM : INC (A)
A = A + 1.
INC () = A
WROC
KONIEC";
    let (it, _) = run_it(src, "");
    assert_eq!(it.flt_var("X"), Some(flt("10.")));
    assert_eq!(it.flt_var("Y"), Some(flt("13.")));
}

#[test]
fn function_passed_through_levels() {
    // G 204–205: formalna formuła operacyjna FF w F2 zastąpiona przez F1; trzeci argument to
    // `M` z F2 (nazwy lokalne), nie z programu głównego.
    let src = "\
M = 1.
B = 2.
C = 0.
PODSTAW: F1 (M, B)
(L) = F2 (F1 ( ), C)
STOP 1
PODPROGRAM : (L1) = F2 (FF ( ), C1)
M = 7.
(Z) = FF (. , . , M)
L1 = Z
WROC
PODPROGRAM : (Z1) = F1 (A1, A2, A3)
Z1 = A1 + 10.◊A2 + 100.◊A3
WROC
KONIEC";
    let (it, _) = run_it(src, "");
    assert_eq!(it.flt_var("L"), Some(flt("721.")));
}

#[test]
fn language_function_by_name_and_value_only_functions() {
    // G 182, 185: `SIN()` przez nazwę; `MAX()` nie wolno [G 188, 302].
    let src = "\
Y = APPLY(SIN(), 0.5)
STOP 1
PODPROGRAM : APPLY(F(), X)
APPLY() = F(X)
WROC
KONIEC";
    let (it, _) = run_it(src, "");
    assert!((f64_of(&it, "Y") - 0.5f64.sin()).abs() < 1e-8);
    let e = err(&src.replace("SIN()", "MAX()"));
    assert!(e.message.contains("błąd translacji 20"), "{e}");
}

#[test]
fn function_value_types_g207() {
    // G 208: przykład 1 — typ wartości z wyrażenia, program wołający deklaruje typ funkcji.
    let src = "\
CALKOWITE : SI()
A = SI (X)
STOP 1
PODPROGRAM : SI (Z)
CALKOWITE : A
SI( ) = A + 2
WROC
KONIEC";
    let (it, _) = run_it(src, "");
    assert_eq!(it.flt_var("A"), Some(flt("2."))); // A główne ułamkowe: 2 → 2.
                                                  // przykład 2 — ułamkowa SA, `CALKOWITE : SA( )` w podprogramie nie ma wpływu [G 208, PO 6.3]
    let src = "\
CALKOWITE : A
A = 1
B = SA (X)
STOP 2
PODPROGRAM : SA (X)
CALKOWITE : SA( )
SA( ) = A
WROC
KONIEC";
    // A w podprogramie jest lokalne i ułamkowe (deklaracje nie przechodzą) [G 193]
    let (it, _) = run_it(src, "");
    assert_eq!(it.flt_var("B"), Some(flt("0.")));
    // G 209: `SI( ) = 2.0` z `CALKOWITE : SI( )` w programie głównym: typ wartości ≠ deklaracji
    let e = err(
        "CALKOWITE : SI( )\nA = SI (X)\nSTOP 1\nPODPROGRAM : SI (Z)\nSI ( ) = 2.0\nWROC\nKONIEC",
    );
    assert!(e.message.contains("błąd translacji 30"), "{e}");
}

#[test]
fn function_value_logical_g210() {
    // G 210: `n ( ) [ a` — wartość oktalna (słowo krótkie = całkowite).
    let src = "\
CALKOWITE : A1B(), K
K = A1B (.)
STOP 1
PODPROGRAM : A1B
A1B ( ) [ 7.77.3
WROC
KONIEC";
    let (it, _) = run_it(src, "");
    assert_eq!(it.int_var("K"), Some(0o7773));
}

#[test]
fn procedure_with_io_inside_expression() {
    // funkcja w wyrażeniu może sama drukować i czytać (wejście i wyjście przekazywane jawnie)
    let src = "\
CALKOWITE : N, R()
N = R(.) + R(.)
DRUKUJ(1): N
STOP 1
PODPROGRAM : R
CALKOWITE : K, R()
CZYTAJ : K
DRUKUJ(1): K
R() = K
WROC
KONIEC";
    assert_eq!(out(src, "3\n4"), " 3 4 7");
}

#[test]
fn stop_inside_function_ends_program() {
    // `STOP` w podprogramie wołanym z wyrażenia kończy cały program [G 196]
    let src = "\
A = F(.) + 1.
DRUKUJ(1): 5
STOP 1
PODPROGRAM : F
TEKST
KONIEC TEKSTU
STOP 2
KONIEC";
    let (o, r) = run(src, "");
    assert_eq!(r.unwrap(), Termination::Stop(Some("2".into())));
    assert_eq!(o, "KONIEC TEKSTU");
}

// ---------------------------------------------------------------- rozdziały [G 211–220]

#[test]
fn t13_blocks_shared_between_chapters() {
    // 08 T13 / 6.6 [G 217]: `K(0), K(7), K(8), K(21)` w rozdziale 1 = `C(0), C(7), B(0), A(0)`.
    let src = "\
BLOK (12) : A,B
BLOK ( 7) : C
A = 1.
B = 2.
C = 3.
C(7) = 4.
IDZ DO ROZDZIALU : 1
ROZDZIAL : 1
BLOK (12◊2+7+2) : K
DRUKUJ(3,1): K, K(7), K(7+1), K(7+1+12+1)
STOP NASTEPNY
KONIEC";
    assert_eq!(out(src, ""), "  +3.0  +4.0  +2.0  +1.0");
    // inna nazwa, ta sama struktura [G 217]
    let src = "\
BLOK (12) : A,B
BLOK ( 7) : C
A = 1.
IDZ DO ROZDZIALU : 1
ROZDZIAL : 1
BLOK (12) : A1,B1
BLOK  (7) : C1
DRUKUJ(3,1): A1
STOP NASTEPNY
KONIEC";
    assert_eq!(out(src, ""), "  +1.0");
}

#[test]
fn t13_simple_variable_through_block_zero() {
    // G 218: `CALKOWITE : A` + `BLOK (0) : A` w rozdz. 0, `I` w rozdz. 1: I = 2, wykona się `1D`.
    let src = "\
CALKOWITE : A
BLOK (0) : A
A = 2
IDZ DO ROZDZIALU : 1
ROZDZIAL : 1
CALKOWITE : I
BLOK (0) : I
SKOCZ WEDLUG I : 1A, 1C, 1D
1A) STOP 1A
1C) STOP 1C
1D) STOP 1D
KONIEC";
    assert_eq!(
        run(src, "").1.unwrap(),
        Termination::Stop(Some("1D".into()))
    );
}

#[test]
fn t14_first_executed_chapter() {
    // G 219–220: bez `KONIEC : n` — pierwszy w tekście; `KONIEC : 3` — rozdział 3;
    // rozdział 0 (bezimienny) istnieje, ale nie jest uruchamiany.
    let chap = |n: u32| format!("ROZDZIAL : {n}\nSTOP {n}A\n");
    let src = format!("{}{}KONIEC", chap(2), chap(3));
    assert_eq!(
        run(&src, "").1.unwrap(),
        Termination::Stop(Some("2A".into()))
    );
    let src = format!("STOP 0A\n{}{}KONIEC : 3", chap(1), chap(3));
    assert_eq!(
        run(&src, "").1.unwrap(),
        Termination::Stop(Some("3A".into()))
    );
    let src = format!("{}{}KONIEC", chap(25), chap(16));
    assert_eq!(
        run(&src, "").1.unwrap(),
        Termination::Stop(Some("25A".into()))
    );
    // jednorozdziałowy: `KONIEC` i `KONIEC 0` [G 219]
    for k in ["KONIEC", "KONIEC 0", "KONIEC : 0"] {
        assert_eq!(
            run(&format!("STOP 1\n{k}"), "").1.unwrap(),
            Termination::Stop(Some("1".into()))
        );
    }
    // nieistniejący rozdział startowy: RN, przyczyna 2 [G 389]
    let e = err("ROZDZIAL : 1\nSTOP 1\nKONIEC : 4");
    assert_eq!(e.code, Some(HCode::Rn));
}

#[test]
fn chapter_cycle_regenerates_chapter() {
    // G 215–216: cykl 1 → 2 → 1; powrót do rozdziału to regeneracja (zmienne proste i tablice
    // jak przed pierwszym wykonaniem), a `BLOK` zachowuje wartości. Licznik w `BLOK (0)`.
    let src = "\
ROZDZIAL : 1
CALKOWITE : N
BLOK (0) : N
TABLICA (1) : T
 5. 6.
*
DRUKUJ(3,1): T(0), X
X = 9.
T(0) = 100.
N = N + 1
GDY N > 2: 3, INACZEJ NASTEPNY
IDZ DO ROZDZIALU : 2
3) STOP 3
ROZDZIAL : 2
CALKOWITE : N
BLOK (0) : N
IDZ DO ROZDZIALU : 1
KONIEC";
    // T i X przy każdym wejściu jak w źródle (5. i brak wartości); N rośnie
    assert_eq!(out(src, ""), "  +5.0  +0.0  +5.0  +0.0  +5.0  +0.0");
}

#[test]
fn goto_chapter_with_expression_and_unknown() {
    // PO 6.5: `IDZ DO ROZDZIALU` z wyrażeniem całkowitym [G 278]; nieznany numer → RN
    let src = "\
CALKOWITE : K
K = 1
IDZ DO ROZDZIALU : K + 1
ROZDZIAL : 2
STOP 2A
KONIEC";
    assert_eq!(
        run(src, "").1.unwrap(),
        Termination::Stop(Some("2A".into()))
    );
    let e = err("IDZ DO ROZDZIALU : 9\nROZDZIAL : 1\nSTOP 1\nKONIEC");
    assert_eq!(e.code, Some(HCode::Rn));
}

#[test]
fn subprograms_belong_to_their_chapter() {
    // G 212: podprogramy z innego rozdziału są niedostępne; ten sam podprogram w dwóch rozdziałach
    // musi być dołączony do obu [G 213–214]; błąd 98 dla nieznanego.
    let src = "\
ROZDZIAL : 3
X = F(2.)
DRUKUJ(3,1): X
IDZ DO ROZDZIALU : 1
PODPROGRAM : F (A)
F() = A + 1.
WROC
ROZDZIAL : 1
Y = F(5.)
DRUKUJ(3,1): Y
STOP 1
PODPROGRAM : F (A)
F() = A + 10.
WROC
KONIEC : 3";
    assert_eq!(out(src, ""), "  +3.0 +15.0");
    let e = err("ROZDZIAL : 3\nX = F(2.)\nSTOP 1\nROZDZIAL : 1\nPODPROGRAM : F (A)\nF() = A\nWROC\nKONIEC : 3");
    assert!(e.message.contains("błąd translacji 98"), "{e}");
    // formalne nie mają wartości po regeneracji rozdziału [G 215]
    let src = "\
ROZDZIAL : 1
CALKOWITE : N
BLOK (0) : N
GDY N > 0 : 1, INACZEJ NASTEPNY
PODSTAW : P (7.)
1) ( ) = P
N = N + 1
GDY N > 1 : 2, INACZEJ NASTEPNY
IDZ DO ROZDZIALU : 2
2) STOP 2
PODPROGRAM : P (A)
DRUKUJ(3,1): A
A = 5.
WROC
ROZDZIAL : 2
CALKOWITE : N
BLOK (0) : N
IDZ DO ROZDZIALU : 1
KONIEC";
    // drugie wejście do rozdziału 1: A nie ma wartości (nie 7. i nie 5.)
    assert_eq!(out(src, ""), "  +7.0  +0.0");
}

// ---------------------------------------------------------------- błędy [G 378–382, 10 §3.1]

fn tr(src: &str) -> String {
    let e = err(src);
    assert_eq!(e.kind, ErrorKind::Program, "{e}");
    e.message
}

#[test]
fn translation_errors_from_08() {
    // T17: numery z 10 §3.1 [G 378–382]
    assert!(tr("WROC\nKONIEC").contains("błąd translacji 32"));
    assert!(tr("F( ) = 1.\nKONIEC").contains("błąd translacji 34"));
    assert!(
        tr("STOP 1\nPODPROGRAM : F\nWROC\nPODPROGRAM : F\nWROC\nKONIEC")
            .contains("błąd translacji 76")
    );
    assert!(
        tr("STOP 1\nPODPROGRAM : SINUS (X)\nSINUS() = X\nWROC\nKONIEC")
            .contains("błąd translacji 101")
    );
    assert!(tr("A = G(1.)\nSTOP 1\nKONIEC").contains("błąd translacji 98"));
    assert!(tr("( ) = G(1.)\nSTOP 1\nKONIEC").contains("błąd translacji 98"));
    assert!(tr("IDZ DO ROZDZIALU : 32001\nKONIEC").contains("błąd translacji 35"));
    // 8: ROZDZIAL z niepoprawnym parametrem — błąd składni z numerem 8 przy parsowaniu
    let e = crate::parser::parse_program("ROZDZIAL : 32001\nKONIEC").unwrap_err();
    assert_eq!(e.translator_code(), Some(8));
    // rozdziały o tych samych numerach [G 212]
    assert!(tr("ROZDZIAL : 1\nSTOP 1\nROZDZIAL : 1\nSTOP 2\nKONIEC").contains("powtórnie"));
    // 89: za dużo rozdziałów [G 381, JL 83]
    let many: String = (0..=MAX_CHAPTERS)
        .map(|k| format!("ROZDZIAL : {k}\nSTOP 1\n"))
        .collect();
    assert!(tr(&many).contains("błąd translacji 89"));
}

#[test]
fn argument_errors_from_g186_g188() {
    // G 186 i G 188: niezgodne rodzaje, typy, liczby i funkcje języka przez nazwę
    let sub = "\
PODPROGRAM : (* C1) = FOR (AA, * CB)
STRUKTURA (0) : C1, CB
WROC
KONIEC";
    let main = |call: &str| format!("BLOK (0) : B, C, D\nCALKOWITE : K\n{call}\nSTOP 1\n{sub}");
    // poprawne [G 184]
    let (o, r) = run(&main("(*C) = FOR (A, * B)"), "");
    r.unwrap_or_else(|e| panic!("{e} {o}"));
    assert!(tr(&main("(A) = FOR (*B, K)")).contains("błąd translacji 20"));
    assert!(tr(&main("( ) = FOR (A, * B, * D, * C)")).contains("zbyt dużo"));
    assert!(tr(&main("(* C) = FOR (K, * B)")).contains("błąd translacji 23")); // typ AA ułamkowy
    assert!(tr(&main("Z = FOR (A, B)")).contains("błąd translacji 20")); // pominięto gwiazdkę
    assert!(tr(&main("(.) = FOR (A, * B)")).contains("kropka"));
    // lista wyników innej długości [G 183]
    assert!(tr(&main("(*C, *D) = FOR (A, * B)")).contains("lista wyników"));
}

#[test]
fn header_errors_from_g199() {
    // G 199: wyrażenie jako parametr formalny, te same nazwy na listach wyników i argumentów
    let e = crate::parser::parse_program("STOP 1\nPODPROGRAM : ALA (A (3)* 2)\nWROC\nKONIEC");
    assert!(e.is_err());
    assert!(
        tr("STOP 1\nPODPROGRAM : (A,* B) = F (A, *D, F1())\nWROC\nKONIEC")
            .contains("powtórzona nazwa")
    );
}

#[test]
fn control_flow_errors_and_recursion() {
    // G 197–198: spadanie z programu głównego do podprogramu i z podprogramu bez WROC
    let e = err("A = 1.\nPODPROGRAM : F\nWROC\nKONIEC");
    assert!(e.message.contains("spadło poza koniec"), "{e}");
    let e = err("( ) = F\nSTOP 1\nPODPROGRAM : F\nA = 1.\nPODPROGRAM : G\nWROC\nKONIEC");
    assert!(e.message.contains("spadło poza koniec"), "{e}");
    // rekurencja: bezpośrednia i przez funkcję formalną (08 §4.8, PO 6.1)
    let e = err("A = F(1.)\nSTOP 1\nPODPROGRAM : F (X)\nF() = F(X)\nWROC\nKONIEC");
    assert!(e.message.contains("REKURENCJA"), "{e}");
    let e = err("( ) = P (Q())\nSTOP 1\nPODPROGRAM : P (FF())\n( ) = FF\nWROC\nPODPROGRAM : Q\n( ) = P (Q())\nWROC\nKONIEC");
    assert!(e.message.contains("REKURENCJA"), "{e}");
    // formalna funkcja bez podstawienia [G 195]
    let e = err("( ) = P\nSTOP 1\nPODPROGRAM : P (FF())\n( ) = FF\nWROC\nKONIEC");
    assert!(e.message.contains("nie ma podstawienia"), "{e}");
    // pusty program główny z samymi definicjami kończy się od razu (fragmenty książkowe)
    assert!(run("PODPROGRAM : F\nWROC\nKONIEC", "").1.is_ok());
}

#[test]
fn result_without_value_is_error() {
    // G 194: wynik prosty bez przypisania w podprogramie; typ wyniku inny niż zmiennej (G 183)
    let e = err("(R) = F\nSTOP 1\nPODPROGRAM : (X) = F\nWROC\nKONIEC");
    assert!(e.message.contains("nie otrzymał wartości"), "{e}");
    let e = err("CALKOWITE : R\n(R) = F\nSTOP 1\nPODPROGRAM : (X) = F\nX = 1.5\nWROC\nKONIEC");
    assert!(e.message.contains("błąd translacji 30"), "{e}");
}
