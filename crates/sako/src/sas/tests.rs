use super::*;

fn lines(src: &str) -> Vec<RawLine> {
    src.lines()
        .enumerate()
        .map(|(i, t)| RawLine {
            no: i as u32 + 1,
            text: t.to_string(),
        })
        .collect()
}

fn names(v: &[&str]) -> HashSet<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn parse_with(src: &str, vars: &[&str]) -> Result<Insert, SasError> {
    parse(&lines(src), &names(vars))
}

/// Wstawka bez zmiennych, złożona od adresu 0.
fn words(src: &str) -> Vec<u32> {
    parse_with(src, &[])
        .unwrap()
        .assemble(0, &|_| None)
        .unwrap()
}

fn words_vars(src: &str, vars: &[(&str, u32)], base: u32) -> Vec<u32> {
    let keys: Vec<&str> = vars.iter().map(|v| v.0).collect();
    let ins = parse_with(src, &keys).unwrap();
    ins.assemble(base, &|n| vars.iter().find(|v| v.0 == n).map(|v| v.1))
        .unwrap()
}

fn code(src: &str) -> u32 {
    parse_with(src, &["A", "B", "I"]).unwrap_err().code
}

fn op(name: &str) -> u32 {
    opcodes::by_name(name).unwrap().word
}

// 13 §7 T1
#[test]
fn t1_text_to_bj() {
    assert_eq!(words("'TO.BJ'"), [0o50430136]);
}

// 13 §7 T2
#[test]
fn t2_text_words() {
    assert_eq!(
        words("'EST.B', 'CIAG', 'STAL', 'YCH.C'"),
        [0o31475001, 0o27352533, 0o47502540, 0o55273472]
    );
}

// 13 §7 T3
#[test]
fn t3_text_brackets_two_ways() {
    assert_eq!(words("'[7] '"), [0o16671700]);
    assert_eq!(words("'.F7.G'"), [0o16671700]);
}

// 13 §7 T4
#[test]
fn t4_bad_text_is_error_15() {
    for s in ["'ALAMA'", "'ALA\"'", "'BCK.'", "'ALA\"", "'", "''", "'.S'"] {
        assert_eq!(code(s), 15, "{s}");
    }
}

// 13 §7 T5, T6, T7: adres stały (przez rozkaz LAR; część adresowa to cały zapis)
fn laddr(a: &str) -> Result<u32, u32> {
    parse_with(&format!("UMA {a}"), &[])
        .and_then(|i| i.assemble(0, &|_| None))
        .map(|w| w[0] & 0o77777)
        .map_err(|e| e.code)
}

#[test]
fn t5_t6_scaled_constants() {
    // 12 - 1/21 = 8; 12/21 - 12/22 - 4 = 20 [G 346]
    assert_eq!(laddr("12 - 1/21"), Ok(8));
    assert_eq!(laddr("12/21 - 12/22-4"), Ok(20));
    assert_eq!(laddr("4"), Ok(4));
    assert_eq!(laddr("7 - 2"), Ok(5));
}

#[test]
fn t7_bad_constants() {
    for a in [
        "+4", "3/24", "123/4", "1/0", "1/1+1/1", "1/", "/3", "-4", "8388608",
    ] {
        assert_eq!(laddr(a), Err(13), "{a}");
    }
}

// 13 §7 T8
#[test]
fn t8_bad_numbers() {
    for s in ["8766543", "1 E93", "E70"] {
        assert!(parse_with(s, &[]).is_err(), "{s}");
    }
    assert_eq!(code("8766543"), 4);
    assert_eq!(code("1 E93"), 4);
    assert_eq!(code("E70"), 12);
}

#[test]
fn good_decimal_numbers() {
    // [G 340]: poprawne całkowite
    assert_eq!(words("+7, 2456"), [7, 2456]);
    assert_eq!(words("-0"), [0x80_0000]);
    assert_eq!(words("-5"), [0x80_0005]);
    assert_eq!(words("8388607"), [8388607]);
    // ułamkowe: dwa słowa Flt48
    for s in ["0.4", "-13.2 E12", "1 E - 7", "1.E+3", "1 E3"] {
        let w = words(s);
        let f = crate::num::decimal::parse_flt_literal(s).unwrap();
        assert_eq!(w, [f.to_words().0, f.to_words().1], "{s}");
    }
    assert_eq!(words("0, -0432"), [0, 0x80_0000 | 432]);
    assert_eq!(parse_with("0.4", &[]).unwrap().len(), 2);
}

// 13 §7 T9
#[test]
fn t9_octal_short_spaces() {
    assert_eq!(words("=12 34 56 70"), [0o12345670]);
    assert_eq!(words("=12345670"), [0o12345670]);
    assert_eq!(words("=00776502"), [0o00776502]);
    assert_eq!(words("=7777"), [0o7777]);
}

// 13 §7 T10
#[test]
fn t10_octal_long() {
    assert_eq!(words("=123456701"), [0o1, 0o23456701]);
    let ins = parse_with("=000777666.", &[]).unwrap();
    assert_eq!(ins.len(), 2);
    assert_eq!(ins.assemble(0, &|_| None).unwrap(), [0o0, 0o00777666]);
    // kropka wymusza długą także przy krótkim zapisie
    assert_eq!(parse_with("=12.", &[]).unwrap().len(), 2);
}

#[test]
fn bad_octal() {
    assert_eq!(code("=129"), 9);
    assert_eq!(code("=12345670123456701"), 9);
    assert_eq!(code("="), 14);
    assert_eq!(code("=12.34"), 14);
}

// 13 §7 T11
#[test]
fn t11_label_four_chars() {
    let a = words("ETYK)PZA 5\nUMM ETYKIETA");
    let b = words("ETYK)PZA 5\nUMM ETYK");
    assert_eq!(a, b);
    assert_eq!(a[1], op("UMM"));
}

// 13 §7 T12
#[test]
fn t12_bad_variable_addresses() {
    for a in ["A+B", "3+A", "A.7", "A+", "A+4+B", "A**"] {
        let r = parse_with(&format!("LAR {a}"), &["A", "B"]);
        match a {
            // `A+` to poprawna modyfikacja B; `A**` dwa razy pośrednie
            "A+" => assert!(r.is_ok()),
            _ => assert_eq!(r.unwrap_err().code, 13, "{a}"),
        }
    }
    // poprawne [G 348]
    let w = words_vars("LAR A+7+2/20", &[("A", 100)], 0);
    assert_eq!(w, [op("LAR") | (100 + 7 + 16)]);
    assert_eq!(words_vars("LAR B-3", &[("B", 10)], 0), [op("LAR") | 7]);
}

// 13 §7 T13
#[test]
fn t13_no_constants_in_address() {
    assert_eq!(code("UMB + 7"), 13);
    assert_eq!(code("UMB '.3B1'"), 13);
    assert_eq!(code("UMB 'A'"), 13);
}

// 13 §7 T14
#[test]
fn t14_bad_macros() {
    assert_eq!(code("DRUKUJ (+1, +5, 'Z')"), 47);
    assert_eq!(code("DRUKUJ (A,B * - 4)"), 47);
    assert_eq!(code("DRUKUJ (A,B"), 47);
    assert_eq!(code("DRUKUJ ()"), 47);
    assert_eq!(code("ABCDEFGHIJKLMNOPQRSTU (A)"), 16);
}

// 13 §7 T15
#[test]
fn t15_macro_continuation_and_missing_library() {
    // poprawna składnia, brak biblioteki: 48
    assert_eq!(code("PISZ2 (A,B,-\nC,D)"), 48);
    assert_eq!(code("PISZ2 (A,B,C,D)"), 48);
    assert_eq!(code("DRUKUJ (A,B+,C*)"), 48);
    assert_eq!(code("CZYTAJ4 (A)"), 48);
    // przeniesiona lista jest jednym makrorozkazem: błąd w drugim wierszu ma numer wiersza 1
    let e = parse_with("PISZ2 (A,B,-\nC,D)", &["A", "B", "C", "D"]).unwrap_err();
    assert_eq!((e.code, e.line), (48, 1));
    // funkcja S w argumencie: 54
    assert_eq!(code("PISZ2 (A,.SIN)"), 54);
}

#[test]
fn opcode_and_address_errors() {
    assert_eq!(code("XYZ 1"), 12);
    assert_eq!(code("AB"), 12);
    assert_eq!(code("SSL .SS1"), 54);
    assert_eq!(code("UMA NIEMA"), 13);
    assert_eq!(code("UMA 32768"), 13);
    assert_eq!(code("*"), 14);
    // rozkazy rozszerzone: parametr ≤ 255, STO ≤ 511
    assert_eq!(words("STO 511"), [op("STO") | 511]);
    assert_eq!(code("STO 512"), 13);
    assert_eq!(code("NNR 256"), 13);
}

// 13 §2.9: skróty ope, ope *, ope * +, ope + *, ope +, ope * * +
#[test]
fn shorthand_forms() {
    let o = op("UMA");
    let w = parse_with(
        "UMA\nUMA *\nUMA * +\nUMA + *\nUMA +\nUMA * * +\nUMA * + *\nUMA +*",
        &[],
    )
    .unwrap()
    .assemble(100, &|_| None)
    .unwrap();
    let (b, p) = (1 << 22, 1 << 21);
    assert_eq!(
        w,
        [
            o,
            o | 101,
            o | b | 102,
            o | b | p,
            o | b,
            o | b | p | 105,
            o | b | p | 106,
            o | b | p,
        ]
    );
}

#[test]
fn star_and_flags_any_order() {
    // DOA * -12 (adres względny) [G 352]; `*` na pozycji 3 (adres 103)
    let w = parse_with("UMA 0\nUMA 0\nUMA 0\nDOA * +20", &[])
        .unwrap()
        .assemble(0, &|_| None)
        .unwrap();
    assert_eq!(w[3], op("DOA") | 23);
    // PMM A1* pośrednio; ETYK)UMA Z + 2 - 4/20 +
    let w = words_vars("PMM A1*", &[("A1", 50)], 0);
    assert_eq!(w, [op("PMM") | (1 << 21) | 50]);
    let w = words_vars("ETYK)UMA Z + 2 - 4/20 +", &[("Z", 40)], 0);
    assert_eq!(w, [op("UMA") | (1 << 22) | (40 + 2 - 32)]);
    // kolejność flag nieistotna
    let w1 = words_vars("PZA A + *", &[("A", 9)], 0);
    let w2 = words_vars("PZA A * +", &[("A", 9)], 0);
    assert_eq!(w1, w2);
    // adres względny ujemny: skok wstecz od adresu bazowego
    let w = words_vars("UMA 0\nDOA * - 1", &[], 10);
    assert_eq!(w[1], op("DOA") | 10);
}

#[test]
fn examples_from_g_352() {
    let ins = parse_with("UEB 71, PMB .PUS", &[]);
    assert_eq!(ins.unwrap_err().code, 54);
    assert_eq!(words("UEB 71, LAR 4"), [op("UEB") | 71, op("LAR") | 4]);
    let w = words_vars("PZA A7 + 3", &[("A7", 1000)], 0);
    assert_eq!(w, [op("PZA") | 1003]);
}

#[test]
fn reze_and_label_on_reserve() {
    let ins = parse_with("SKO POLE\nPOLE) REZE 3\nKON) UMA POLE+1\nREZE 0", &[]).unwrap();
    assert_eq!(ins.len(), 5);
    assert_eq!(ins.label_offset("POLE"), Some(1));
    let w = ins.assemble(200, &|_| None).unwrap();
    assert_eq!(w, [op("SKO") | 201, 0, 0, 0, op("UMA") | 202]);
    assert_eq!(code("REZE"), 13);
    assert_eq!(code("REZE A"), 13);
    assert_eq!(code("REZE 3+"), 13);
    assert_eq!(code("REZE 99999"), 13);
}

#[test]
fn label_at_end_and_multiple_labels() {
    let ins = parse_with("SKO KONI\nUMA 1\nKONI)", &[]).unwrap();
    assert_eq!(ins.len(), 2);
    assert_eq!(ins.label_offset("KONI"), Some(2));
    assert_eq!(ins.assemble(10, &|_| None).unwrap()[0], op("SKO") | 12);
    // kilka etykiet z rzędu i etykieta przed separatorem
    let ins = parse_with("X1) Y2)\n, Z3) UMA 1\nSKO Y2, SKO Z3, SKO X1", &[]).unwrap();
    let w = ins.assemble(0, &|_| None).unwrap();
    assert_eq!(&w[1..], [op("SKO"), op("SKO"), op("SKO")]);
    // pusta wstawka
    assert_eq!(parse_with("", &[]).unwrap().len(), 0);
}

#[test]
fn label_errors() {
    assert_eq!(code("A1) UMA 1\nA1) UMA 2"), 14);
    // etykieta o nazwie zmiennej z listy
    assert_eq!(code("A) UMA 1"), 14);
    // klucz 4 znaków: ETYK1 i ETYK2 to ta sama etykieta
    assert_eq!(code("ETYK1) UMA 1\nETYK2) UMA 1"), 14);
    // nieznana nazwa w adresie
    assert_eq!(code("UMA NIE"), 13);
}

#[test]
fn comments_and_separators() {
    let src = "UMA 1 /* komentarz */ UMA 2\n/* wielo\n   wierszowy, UMA 9\n : - */ UMA 3, UMA 4\n: UMA 5, UMA 6\nUMA 7";
    assert_eq!(words(src), [1, 2, 3, 4, 7].map(|n| op("UMA") | n));
    // ciąg separatorów to jeden
    assert_eq!(words("UMA 1,,,\n\n,UMA 2").len(), 2);
    // przecinek i nawias w tekście nie dzielą
    assert_eq!(words("'A,B'").len(), 1);
    // niezamknięty komentarz
    assert_eq!(code("UMA 1 /* ..."), 14);
    // wiersz `:` nie jest separatorem: etykieta przed nim łączy się z następną instrukcją
    let ins = parse_with("ETK)\n: komentarz\nUMA 1\nSKO ETK", &[]).unwrap();
    assert_eq!(ins.label_offset("ETK"), Some(0));
}

#[test]
fn stops_at_jezyk_sako() {
    let w = words("UMA 1\nJEZYK SAKO\nA = 1\n");
    assert_eq!(w, [op("UMA") | 1]);
    let w = words("UMA 1\n  j e z y k   s a k o");
    assert_eq!(w.len(), 1);
}

#[test]
fn spaces_insignificant_everywhere() {
    assert_eq!(words("U M A   1 2"), [op("UMA") | 12]);
    assert_eq!(words("' T O . B J '"), [0o50430136]);
    assert_eq!(words("uma 1"), [op("UMA") | 1]);
    // spacja w tekście to `.B`, jej zapis jest pomijany
    assert_eq!(words("'A B'"), words("'AB'"));
}

// 13 §5.3 (G 356): wstawka podprogramu SIN
#[test]
fn sin_example_parses() {
    let src = "UMA  A - 2\nMNL  B\nUEB  0\nPZA  A*\nWRO  A-4\nB) = 7777\nJEZYK SAKO\n";
    let ins = parse_with(src, &["A"]).unwrap();
    assert_eq!(ins.len(), 6);
    assert_eq!(ins.var_names(), ["A"]);
    assert_eq!(ins.label_offset("B"), Some(5));
    let w = ins.assemble(1000, &|n| (n == "A").then_some(500)).unwrap();
    assert_eq!(
        w,
        [
            op("UMA") | 498,
            op("MNL") | 1005,
            op("UEB"),
            op("PZA") | (1 << 21) | 500,
            op("WRO") | 496,
            0o7777,
        ]
    );
}

#[test]
fn var_names_and_missing_var_addr() {
    let ins = parse_with("UMA I\nUMA A\nUMA I+1\nUMA 4", &["A", "I", "ZZ"]).unwrap();
    assert_eq!(ins.var_names(), ["I", "A"]);
    let e = ins.assemble(0, &|n| (n == "I").then_some(5)).unwrap_err();
    assert_eq!((e.code, e.line), (13, 2));
    assert!(e.message.contains('A'));
    // adres poza 15 bitami po dodaniu adresu zmiennej
    let e = ins.assemble(0, &|_| Some(32767)).unwrap_err();
    assert_eq!(e.code, 13);
    // `A-4` poniżej zera
    let ins = parse_with("UMA A-4", &["A"]).unwrap();
    assert_eq!(ins.assemble(0, &|_| Some(3)).unwrap_err().code, 13);
}

#[test]
fn error_lines() {
    let e = parse_with("UMA 1\n\nXYZ 2", &[]).unwrap_err();
    assert_eq!((e.code, e.line), (12, 3));
    let s = e.to_string();
    assert!(s.contains("12"));
}

// Test odporności: zmutowane wiersze nie powodują paniki, a długość zgadza się z asemblacją.
#[test]
fn mutated_lines_never_panic() {
    let corpus = [
        "UMA A - 2",
        "ETYK)UMA Z + 2 - 4/20 +",
        "PISZ2 (A,B,-\nC,D)",
        "'TO.BJ', 'EST.B'",
        "=12 34 56 70, =123456701, =000777666.",
        "+7, 2456, 0.4, -13.2 E12, 1 E - 7, -0",
        "REZE 5, X) REZE 0",
        "/* a\nb */ UMA * -12 /* c */",
        ": komentarz\nSKO KON\nKON)",
        "UMB + 7, UMB '.3B1', DOA * * +, PMM A1*",
        "12/21 - 12/22-4, SSL .SS1, STO 511",
    ];
    let pool: Vec<char> = "ABEZ09 ,.'/*()+-=:;\n\"E<>?\u{105}\t".chars().collect();
    let mut seed: u64 = 0x1234_5678_9abc_def1;
    let mut next = move |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((seed >> 33) as usize) % n
    };
    let vars = names(&["A", "B", "Z", "A1", "KON"]);
    let mut ok = 0;
    for round in 0..1500 {
        let mut c: Vec<char> = corpus[round % corpus.len()].chars().collect();
        for _ in 0..=next(4) {
            let pos = next(c.len() + 1);
            match next(3) {
                0 if pos < c.len() => {
                    c.remove(pos);
                }
                1 if pos < c.len() => c[pos] = pool[next(pool.len())],
                _ => c.insert(pos, pool[next(pool.len())]),
            }
        }
        let src: String = c.into_iter().collect();
        if let Ok(ins) = parse(&lines(&src), &vars) {
            ok += 1;
            for base in [0, 100, 32000] {
                if let Ok(w) = ins.assemble(base, &|_| Some(7)) {
                    assert_eq!(w.len(), ins.len(), "{src:?}");
                }
            }
            let _ = ins.var_names();
        }
    }
    assert!(ok > 50, "za mało poprawnych wstawek: {ok}");
}

// 13 §2.10, §4: makrorozkazy funkcji elementarnych (etap 3)
#[test]
fn elementary_macros_expand_to_marker_and_parameter_words() {
    let ins = parse_with("SCT (A,B+,I*)\nART (A,B)", &["A", "B", "I"]).unwrap();
    // 1 + 3 oraz 1 + 2 słowa (długość różna od oryginału, który nie jest znany)
    assert_eq!(ins.len(), 7);
    let w = ins
        .assemble(100, &|n| Some(200 + (n.as_bytes()[0] - b'A') as u32))
        .unwrap();
    assert_eq!(w[0], Macro::Sct.marker());
    assert_eq!(&w[1..4], [200, (1 << 22) | 201, (1 << 21) | 208]);
    assert_eq!(w[4], Macro::Art.marker());
    assert_eq!(ins.macro_sites(100), [(100, Macro::Sct), (104, Macro::Art)]);
    // znacznik to OWW (rozkaz nielegalny dla procesora) z numerem makra
    assert_eq!(Macro::Sct.marker() & !0xFF, op("OWW"));
    assert_eq!(Macro::from_marker(Macro::Pwn.marker()), Some(Macro::Pwn));
    assert_eq!(Macro::from_marker(op("OWW")), None);
    // LNX ma Q przed WYNIK, ale to tylko kolejność parametrów: arność 3
    assert_eq!(
        parse_with("LNX (A,B,I)", &["A", "B", "I"]).unwrap().len(),
        4
    );
}

#[test]
fn macro_argument_count_errors() {
    assert_eq!(code("SCT (A,B)"), 50);
    assert_eq!(code("PWN (A,B,I)"), 50);
    assert_eq!(code("SCT (A,B,I,A)"), 47);
    assert_eq!(code("ART (A,B,I)"), 47);
    assert_eq!(code("SCT (A,*,I)"), 47);
    assert_eq!(code("GAM (A,B)"), 48);
}
