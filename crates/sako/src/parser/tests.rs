use super::*;

fn ex(s: &str) -> String {
    parse_expression(s).unwrap().to_string()
}

fn ex_err(s: &str) -> ParseError {
    parse_expression(s).expect_err(s)
}

fn stmt(src: &str) -> Stmt {
    let p = parse_program(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    assert_eq!(p.sentences.len(), 1, "{src}");
    p.sentences.into_iter().next().unwrap().node
}

fn stmt_err(src: &str) -> ParseError {
    parse_program(src).expect_err(src)
}

fn tgt(s: &Stmt) -> String {
    match s {
        Stmt::SkoczDo(Target::Next) => "NEXT".into(),
        Stmt::SkoczDo(Target::Label(l)) => l.text.clone(),
        _ => panic!("{s:?}"),
    }
}

// 04 §8.1 [G 54, 57, 50, 52, 56]
#[test]
fn priorities_04_8_1() {
    assert_eq!(ex("G ◊ H/F"), "((G◊H)/F)");
    assert_eq!(ex("A ◊ B/C ◊ D"), "((A◊B)/(C◊D))");
    assert_eq!(ex("7 - 3 + 8 - 4"), "((7-3)+(8-4))");
    assert_eq!(ex("A * B * 2"), "((A*B)*2)");
    assert_eq!(ex("(A+B) * 2"), "((A+B)*2)");
    assert_eq!(ex("2 ◊ A * B * 3"), "(2◊((A*B)*3))");
    assert_eq!(ex("I * 3 ◊ 6 * I"), "((I*3)◊(6*I))");
    assert_eq!(ex("G ◊ H / F - 4/3 -2"), "((((G◊H)/F)-(4/3))-2)");
    assert_eq!(ex("4/2"), "(4/2)");
    assert_eq!(ex("2 ◊ 3. 0"), "(2◊3.0)");
    assert_eq!(
        ex("7.E -2 * W(I,2) * (A - 3/Y + ALFA * 8)"),
        "((7.E-2*W[I,2])*((A-(3/Y))+(ALFA*8)))"
    );
}

// 04 §2.4b: `-` mocniejsze od `+`
#[test]
fn minus_binds_tighter_than_plus() {
    assert_eq!(ex("A+B-C"), "(A+(B-C))");
    assert_eq!(ex("A-B+C"), "((A-B)+C)");
    assert_eq!(ex("A+B+C"), "((A+B)+C)");
    assert_eq!(ex("A-B-C"), "((A-B)-C)");
    assert_eq!(ex("A/B/C"), "((A/B)/C)");
    assert_eq!(ex("A/B◊C"), "(A/(B◊C))");
}

// 04 §2.4a, §8.1 [G 56–57]: znak obejmuje całe wyrażenie
#[test]
fn unary_sign_covers_whole_expression() {
    assert_eq!(ex("-2-3"), "(-(2-3))");
    assert_eq!(ex("- 2 - 4"), "(-(2-4))");
    assert_eq!(ex("+ 7 + 2"), "(+(7+2))");
    assert_eq!(ex("-A+B"), "(-(A+B))");
    assert_eq!(ex("- SIN (X) ◊ 2 / PI"), "(-((SIN(X)◊2)/PI))");
    assert_eq!(ex("(-2)-3"), "((-2)-3)");
    assert_eq!(ex("A+(-B)"), "(A+(-B))");
    assert_eq!(ex("SIN(-X)"), "SIN((-X))");
    assert_eq!(ex("B(-1,+2)"), "B[(-1),(+2)]");
}

// Wielokrotne argumenty: przecinki na poziomie nawiasu (04 §9.1).
#[test]
fn multiple_arguments() {
    assert_eq!(ex("MAX(A,B,C)"), "MAX(A,B,C)");
    assert_eq!(ex("MAX(A+1,B(I,J),C)◊2"), "(MAX((A+1),B[I,J],C)◊2)");
    assert_eq!(ex("A(I,J)+A(1,2)"), "(A[I,J]+A[1,2])");
    assert_eq!(ex("DIV(MAX(1,2),-3)"), "DIV(MAX(1,2),(-3))");
    let e = parse_expression("MAX(A,B,C)").unwrap();
    assert!(matches!(e.root(), Some(Item::Call { argc: 3, .. })));
    assert!(parse_expression("MAX(A,)").is_err());
    assert!(parse_expression("MAX(,A)").is_err());
    assert!(parse_expression("(A,B)").is_err());
    assert!(parse_expression("F(*A+1)").is_err());
    assert!(parse_expression("F(.,*A,G())").is_ok());
}

// RPN: kolejność elementów i pozycje działań.
#[test]
fn rpn_shape_and_positions() {
    let e = parse_expression("A+B-C").unwrap();
    let k: Vec<String> = e
        .items
        .iter()
        .map(|i| match i {
            Item::Var(n) => n.text.clone(),
            Item::Bin { op, line, col } => format!("{}@{line}:{col}", op.symbol()),
            _ => "?".into(),
        })
        .collect();
    assert_eq!(k, ["A", "B", "C", "-@1:4", "+@1:2"]);
}

// Limit zagnieżdżenia: błąd translacji, bez przepełnienia stosu.
#[test]
fn nesting_limit() {
    let ok = format!("{}1{}", "(".repeat(MAX_NESTING), ")".repeat(MAX_NESTING));
    assert_eq!(ex(&ok).len(), 1);
    let bad = format!(
        "{}1{}",
        "(".repeat(MAX_NESTING + 1),
        ")".repeat(MAX_NESTING + 1)
    );
    assert_eq!(ex_err(&bad).translator_code(), Some(20));
    let calls = format!(
        "{}1{}",
        "A(".repeat(MAX_NESTING + 1),
        ")".repeat(MAX_NESTING + 1)
    );
    assert_eq!(ex_err(&calls).translator_code(), Some(20));
    // głębokie, ale legalne: Display i Drop iteracyjne
    let deep = format!("{}1{}", "ABS(".repeat(MAX_NESTING), ")".repeat(MAX_NESTING));
    let e = parse_expression(&deep).unwrap();
    assert_eq!(e.to_string().len(), 5 * MAX_NESTING + 1);
    // długi łańcuch działań
    let long = vec!["1"; 50_000].join("*");
    drop(parse_expression(&long).unwrap().to_string());
}

// 04 §8.1: znak tylko na początku (pod)wyrażenia
#[test]
fn sign_positions() {
    assert_eq!(ex("SIN(-X-1)"), "SIN((-(X-1)))");
    assert_eq!(ex("(-A-B)◊2"), "((-(A-B))◊2)");
    assert_eq!(ex("B(-1,-2)"), "B[(-1),(-2)]");
    assert!(parse_expression("--3").is_err());
    assert!(parse_expression("A◊(+-3)").is_err());
}

// 04 §1.1, §8.1, §9.1: pierwotne
#[test]
fn primaries() {
    assert_eq!(ex("123"), "123");
    assert_eq!(ex("1.23"), "1.23");
    assert_eq!(ex("7.e -2"), "7.E-2");
    assert_eq!(ex("(A+SIN(X◊B))"), "(A+SIN((X◊B)))");
    assert_eq!(ex("B(I,7+J)"), "B[I,(7+J)]");
    assert_eq!(ex("I(2,7)"), "I[2,7]");
    assert_eq!(
        ex("A (3, B (4, J), ENT (C + D)) + S"),
        "(A[3,B[4,J],ENT((C+D))]+S)"
    );
    assert_eq!(ex("SIN(SIN(X))"), "SIN(SIN(X))");
    // funkcja po kluczu 3 znaków: SINUS = SIN [G 40]
    assert!(matches!(
        parse_expression("SINUS(1.7)").unwrap().root(),
        Some(Item::Call { .. })
    ));
    assert!(matches!(
        parse_expression("TG(X)").unwrap().root(),
        Some(Item::Call { .. })
    ));
    assert!(matches!(
        parse_expression("SIA(1)").unwrap().root(),
        Some(Item::Index { argc: 1, .. })
    ));
    // klucze
    let e = parse_expression("ALFABET").unwrap();
    let Some(Item::Var(n)) = e.root() else {
        panic!()
    };
    assert_eq!(
        (n.key4().text(), n.key3().text()),
        ("ALFA".into(), "ALF".into())
    );
    // `ALF A` = `ALFA`
    assert_eq!(ex("ALF A + 1"), "(ALFA+1)");
    // PI to zwykła zmienna
    assert!(matches!(
        parse_expression("PI").unwrap().root(),
        Some(Item::Var(_))
    ));
}

#[test]
fn user_call_with_special_args() {
    assert_eq!(ex("F(*A, G(), .)"), "F(*A,G(),.)");
    assert_eq!(ex("F()"), "F()");
    assert!(matches!(
        parse_expression("F(*A)").unwrap().root(),
        Some(Item::UserCall { .. })
    ));
}

// 04 §8.1: poprawne przy parsowaniu (błędy wykonania, nie składni)
#[test]
fn syntactically_valid_runtime_errors() {
    assert_eq!(ex("A * (-3)"), "(A*(-3))");
    assert_eq!(ex("(-7.2) * B"), "((-7.2)*B)");
    assert_eq!(ex("A / B / 0.0"), "((A/B)/0.0)");
}

// 04 §8.2 [G 47, 51–56; SB 18; C1 41]
#[test]
fn invalid_expressions_04_8_2() {
    for s in [
        "1A",
        "77.77.00.12",
        "A * - 3.0",
        "2 A",
        "(A+B) (A-B)",
        "2 ◊ - 3",
        "A / - B",
        "5 + -7",
        "5 ◊ -7",
        "(2 - 7) 5",
        "2 * -3",
        "A + / B",
        "A + -4.5678",
        "A * * C",
        "(A + B)C",
        "(A+B",
        "A+B)",
        "A+",
        "",
        "A ◊ ◊ B",
        "(2) (3)",
    ] {
        assert!(parse_expression(s).is_err(), "{s} powinno być błędem");
    }
}

#[test]
fn expression_error_positions() {
    let e = ex_err("A+ -4");
    assert_eq!(e.position(), (1, 4));
    let e = ex_err("A+");
    assert_eq!(e.position(), (1, 3));
    let e = ex_err("77.77.00.12");
    assert_eq!(e.position(), (1, 1));
    let e = ex_err("(A+B");
    assert!(e.to_string().starts_with("wiersz 1, kolumna 5"), "{e}");
}

// 11 §5, 05 §2
#[test]
fn assignments() {
    let Stmt::Assign { target, value } = stmt("ALF A = 1 + B") else {
        panic!()
    };
    assert!(matches!(target, LValue::Var(n) if n.text == "ALFA"));
    assert_eq!(value.to_string(), "(1+B)");
    let Stmt::Assign { target, .. } = stmt("A(I+1, J) = B") else {
        panic!()
    };
    let LValue::Elem { name, indices } = target else {
        panic!()
    };
    assert_eq!((name.text.as_str(), indices.len()), ("A", 2));
    // kolizje nazwa/zwrot [11 §5]
    for src in [
        "GDYA=B",
        "STOP = 3",
        "LINIA = 1",
        "DRUKUJ(3) = 1",
        "GDY (2) = 5",
    ] {
        assert!(matches!(stmt(src), Stmt::Assign { .. }), "{src}");
    }
    let Stmt::Assign { target, .. } = stmt("GDYA=B") else {
        panic!()
    };
    assert!(matches!(target, LValue::Var(n) if n.text == "GDYA"));
    // `SIN = 2`: nazwa funkcji jako zmienna prosta [06 §1.5]
    assert!(matches!(stmt("SIN = 2"), Stmt::Assign { .. }));
}

// 05 §2.2 [G 99]
#[test]
fn multiple_assignment() {
    let Stmt::AssignMulti {
        name,
        indices,
        value,
    } = stmt("A(L1, =I2, =I3) = W + 1")
    else {
        panic!()
    };
    assert_eq!(name.text, "A");
    assert!(matches!(&indices[0], MultiIndex::Expr(_)));
    assert!(matches!(&indices[1], MultiIndex::Control(n) if n.text == "I2"));
    assert!(matches!(&indices[2], MultiIndex::Control(n) if n.text == "I3"));
    assert_eq!(value.to_string(), "(W+1)");
    assert!(matches!(stmt("A(=I) = 0"), Stmt::AssignMulti { .. }));
}

// 05 §3 [G 84]
#[test]
fn skocz_do() {
    assert_eq!(tgt(&stmt("SKOCZ DO 1A")), "1A");
    assert_eq!(tgt(&stmt("SKOCZ DO : NASTEPNY")), "NEXT");
    assert_eq!(tgt(&stmt("SKOCZ DO NASTEPNY")), "NEXT");
    assert_eq!(tgt(&stmt("skocz do 6")), "6");
    assert!(stmt_err("SKOCZ DO").position().0 == 1);
    assert!(parse_program("SKOCZ DO A").is_err());
}

// 05 §4.1 [G 85–88]
#[test]
fn gdy() {
    let Stmt::Gdy {
        rel,
        left,
        right,
        then_,
        else_,
    } = stmt("GDY A > .07 : 1, INACZEJ 2")
    else {
        panic!()
    };
    assert_eq!(rel, Rel::Greater);
    assert_eq!(
        (left.to_string(), right.to_string()),
        ("A".into(), ".07".into())
    );
    assert!(matches!(then_, Target::Label(l) if l.text == "1"));
    assert!(matches!(else_, Target::Label(l) if l.text == "2"));
    let Stmt::Gdy { then_, else_, .. } = stmt("GDY SIN (X) > 0 : NASTEPNY, INACZEJ 1A") else {
        panic!()
    };
    assert_eq!(then_, Target::Next);
    assert!(matches!(else_, Target::Label(l) if l.text == "1A"));
    let Stmt::Gdy {
        rel, left, else_, ..
    } = stmt("GDY A-B/C=0 : 77, INACZEJ NASTEPNY")
    else {
        panic!()
    };
    assert_eq!(rel, Rel::Equal);
    assert_eq!(left.to_string(), "(A-(B/C))");
    assert_eq!(else_, Target::Next);
    // `]` ≡ `>`
    let a = stmt("GDY A ] B : 1A, INACZEJ NASTEPNY");
    let b = stmt("GDY A > B : 1A, INACZEJ NASTEPNY");
    assert_eq!(a, b);
    // GDYA = B : … to zwrot GDY ze zmienną A [11 §5]
    let Stmt::Gdy { rel, left, .. } = stmt("GDYA = B : 1, INACZEJ 2") else {
        panic!()
    };
    assert_eq!((rel, left.to_string()), (Rel::Equal, "A".into()));
    let Stmt::Gdy { left, right, .. } = stmt("GDY DOKL (I,J) = EPSYLON : 1, INACZEJ 2") else {
        panic!()
    };
    assert_eq!(
        (left.to_string(), right.to_string()),
        ("DOKL[I,J]".into(), "EPSYLON".into())
    );
    // obie etykiety obowiązkowe [05 §4.1]
    assert!(parse_program("GDY A > B : 1").is_err());
    assert!(parse_program("GDY A > B : 1, 2").is_err());
    assert!(parse_program("GDY A < B : 1, INACZEJ 2").is_err());
}

// 05 §5 [G 89]
#[test]
fn skocz_wedlug() {
    let Stmt::SkoczWedlug { index, targets } = stmt("SKOCZ WEDLUG I-1 : 1A, NASTEPNY, 1, 2A7")
    else {
        panic!()
    };
    assert_eq!(index.to_string(), "(I-1)");
    assert_eq!(targets.len(), 4);
    assert_eq!(targets[1], Target::Next);
    assert!(parse_program("SKOCZ WEDLUG I 1A").is_err());
}

// 05 §6.1 [G 90, 97]
#[test]
fn powtorz() {
    let Stmt::Powtorz {
        from,
        var,
        start,
        step,
        limit,
    } = stmt("POWTORZ OD 1 : A = 0.1 (A1 ◊ (7 - B)) C + 1")
    else {
        panic!()
    };
    assert_eq!(from.unwrap().text, "1");
    assert_eq!(var.text, "A");
    assert_eq!(start.to_string(), "0.1");
    assert_eq!(step.to_string(), "(A1◊(7-B))");
    assert_eq!(limit.to_string(), "(C+1)");
    // j zmienna: `N (-1) 0` to nie indeks N(-1)
    let Stmt::Powtorz {
        from,
        start,
        step,
        limit,
        ..
    } = stmt("POWTORZ : I = N (-1) 0")
    else {
        panic!()
    };
    assert!(from.is_none());
    assert_eq!(
        (start.to_string(), step.to_string(), limit.to_string()),
        ("N".into(), "(-1)".into(), "0".into())
    );
    assert!(matches!(
        stmt("POWTORZ : I = 0 (1) 4"),
        Stmt::Powtorz { .. }
    ));
    assert!(matches!(
        stmt("POWTORZ OD 1 ERF : C3 = 0.01(0.01)1."),
        Stmt::Powtorz { .. }
    ));
    let Stmt::Powtorz { start, .. } = stmt("POWTORZ : Z = -3. (1) 5") else {
        panic!()
    };
    assert_eq!(start.to_string(), "(-3.)");
    assert!(parse_program("POWTORZ : I = 0 1 4").is_err());
}

// 05 §9–10 [G 107–108, 219–220]
#[test]
fn stop_i_koniec() {
    assert!(matches!(
        stmt("STOP 1ETY"),
        Stmt::Stop(Some(Target::Label(_)))
    ));
    assert!(matches!(
        stmt("STOP NASTEPNY"),
        Stmt::Stop(Some(Target::Next))
    ));
    assert!(matches!(
        stmt("STOP:1A"),
        Stmt::Stop(Some(Target::Label(_)))
    ));
    // N1: STOP bez etykiety jest błędem (05 §9, G 107).
    assert!(matches!(stmt_err("STOP"), ParseError::Syntax { .. }));
    assert_eq!(stmt("KONIEC"), Stmt::Koniec(None));
    assert_eq!(stmt("KONIEC  0"), Stmt::Koniec(Some(0)));
    assert_eq!(stmt("KONIEC : 3"), Stmt::Koniec(Some(3)));
    assert_eq!(stmt("KONIEC:O"), Stmt::Koniec(Some(0))); // SB 89
    assert!(parse_program("KONIEC : 32001").is_err());
}

// 07 §2.1 [G 110; SB 16, 38; JL 95]
#[test]
fn drukuj() {
    let Stmt::Drukuj { params, items } = stmt("DRUKUJ (1) : 123") else {
        panic!()
    };
    assert_eq!((params.len(), items.len()), (1, 1));
    let p = |s: &str| {
        let Stmt::Drukuj { params, items } = stmt(s) else {
            panic!("{s}")
        };
        (
            params
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join("|"),
            items
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join("|"),
        )
    };
    assert_eq!(p("DRUKUJ (5,2) : Y"), ("5|2".into(), "Y".into()));
    assert_eq!(p("DRUKUJ (5.2) : Y"), ("5|2".into(), "Y".into()));
    assert_eq!(p("DRUKUJ (3.4,5):Y"), ("3|4|5".into(), "Y".into()));
    assert_eq!(p("DRUKUJ (3,4.5):Y"), ("3|4|5".into(), "Y".into()));
    assert_eq!(p("DRUKUJ (3.4.5):Y"), ("3|4|5".into(), "Y".into()));
    assert_eq!(p("DRUKUJ (I. J) : A"), ("I|J".into(), "A".into()));
    assert_eq!(
        p("DRUKUJ (I+1,J) : A,B (3)"),
        ("(I+1)|J".into(), "A|B[3]".into())
    );
    assert_eq!(p("DRUKUJ(1):-7+X, 5"), ("1".into(), "(-(7+X))|5".into()));
    assert_eq!(p("DRUKUJ (A(1,2),3) : 4"), ("A[1,2]|3".into(), "4".into()));
    assert!(parse_program("DRUKUJ (1,2,3,4) : A").is_err());
    assert!(parse_program("DRUKUJ () : A").is_err());
    assert!(parse_program("DRUKUJ (1) :").is_err());
    assert!(parse_program("DRUKUJ 1 : A").is_err());
}

// 07 §3 [G 118–125]
#[test]
fn spacja_linia_strona() {
    assert_eq!(stmt("LINIA"), Stmt::Linia(None));
    assert!(matches!(stmt("LINIA : 5"), Stmt::Linia(Some(_))));
    assert!(matches!(stmt("LINII 2"), Stmt::Linia(Some(_))));
    assert_eq!(stmt("SPACJA"), Stmt::Spacja(None));
    let Stmt::Spacja(Some(e)) = stmt("SPACJI -I") else {
        panic!()
    };
    assert_eq!(e.to_string(), "(-I)");
    let Stmt::Spacja(Some(e)) = stmt("SPACJI I+2") else {
        panic!()
    };
    assert_eq!(e.to_string(), "(I+2)");
    assert_eq!(stmt("STRONA"), Stmt::Strona);
    assert!(parse_program("LINIA (1) (2)").is_err());
}

#[test]
fn tekst_takes_raw_lines() {
    let src = "LINIA\nTEKST\n  TO  JEST  TE\nTEKST\n  KST\nSTOP NASTEPNY\nKONIEC\n";
    let p = parse_program(src).unwrap();
    assert_eq!(p.sentences.len(), 5);
    let Stmt::Tekst { lines } = &p.sentences[1].node else {
        panic!()
    };
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text, "  TO  JEST  TE");
    assert_eq!(lines[0].no, 3);
    assert_eq!(p.sentences[2].line, 4);
    let src = "TEKST WIERSZY 2 :\nA = 1\n\nSTOP 1\nKONIEC\n";
    let p = parse_program(src).unwrap();
    let Stmt::TekstWierszy { count, lines } = &p.sentences[0].node else {
        panic!()
    };
    assert_eq!(*count, 2);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1].text, "");
    assert!(matches!(p.sentences[1].node, Stmt::Stop(_)));
    assert!(parse_program("TEKST WIERSZY\nA\n").is_err());
}

// 07 §4, 06 §2–3
#[test]
fn czytaj_calkowite_blok() {
    let Stmt::Czytaj(items) = stmt("CZYTAJ : A2, *I1, B(3), * C") else {
        panic!()
    };
    assert_eq!(items.len(), 4);
    assert!(matches!(&items[1], ReadItem::Block(n) if n.text == "I1"));
    assert!(matches!(&items[2], ReadItem::Var(LValue::Elem { .. })));
    let Stmt::Calkowite(items) = stmt("CALKOWITE : I,I2, * A, F ( ), MAT") else {
        panic!()
    };
    assert_eq!(items.len(), 5);
    assert!(matches!(&items[2], DeclItem::Block(_)));
    assert!(matches!(&items[3], DeclItem::Func(n) if n.text == "F"));
    let Stmt::Blok { dims, names } = stmt("BLOK (12 ◊ 2 + 7 + 2) : K") else {
        panic!()
    };
    assert_eq!(dims[0].to_string(), "(((12◊2)+7)+2)");
    assert_eq!(names.len(), 1);
    let Stmt::Blok { dims, names } = stmt("BLOK(3,8): ALFA, G2") else {
        panic!()
    };
    assert_eq!((dims.len(), names.len()), (2, 2));
    assert!(parse_program("BLOK 3 : A").is_err());
}

// 05 §7 [G 103–104]
#[test]
fn gdy_byl_nadmiar() {
    let Stmt::GdyBylNadmiar { then_, else_ } = stmt("GDY BYL NADMIAR : 1A, INACZEJ 2") else {
        panic!()
    };
    assert!(matches!(then_, Target::Label(_)));
    assert!(matches!(else_, Target::Label(_)));
    assert!(matches!(
        stmt("GDY BYL NADMIAR : NASTEPNY,, INACZEJ NASTEPNY"),
        Stmt::GdyBylNadmiar {
            then_: Target::Next,
            else_: Target::Next
        }
    ));
}

// N2: 03 §11.1 T3
#[test]
fn int_literal_range() {
    assert!(parse_program("A = 8388607\nSTOP 1A\n").is_ok());
    let e = stmt_err("A = 8388608");
    assert_eq!(e.translator_code(), Some(4));
    assert_eq!(
        stmt_err("A = 99999999999999999999999999").translator_code(),
        Some(4)
    );
    assert!(parse_program("A = 0000000000008388607").is_ok());
}

// W1, N3
#[test]
fn tekst_wierszy_too_few_lines() {
    let e = stmt_err("TEKST WIERSZY 18446744073709551615\nabc\nKONIEC");
    assert_eq!(e.translator_code(), Some(7));
    assert_eq!(
        stmt_err("TEKST WIERSZY 3\nabc\n").translator_code(),
        Some(7)
    );
    assert_eq!(stmt_err("TEKST").translator_code(), None);
    assert!(matches!(stmt_err("TEKST"), ParseError::Source(_)));
    assert_eq!(
        stmt_err("TEKST WIERSZY 99999999999999999999999\nx\n").translator_code(),
        Some(7)
    );
}

#[test]
fn unsupported_forms() {
    assert!(matches!(
        stmt("GDY KLUCZ 7 : 1A, INACZEJ 2"),
        Stmt::GdyKlucz { .. }
    ));
    // Bęben jest obsługiwany (M4b), taśmy dalej nie [09 §2].
    assert!(matches!(
        stmt("PISZ NA BEBEN OD 1 : A, *B"),
        Stmt::PiszNaBeben { .. }
    ));
    assert!(matches!(
        stmt("CZYTAJ Z BEBNA OD J*2 : *B,A"),
        Stmt::CzytajZBebna { .. }
    ));
    // Taśmy (M6) mają własne zdania [09 §2.5].
    assert!(matches!(stmt("ZNAJDZ 0 : DANE"), Stmt::Znajdz { .. }));
    assert!(matches!(
        stmt("OTWORZ 1, * : DAL, 1, 10"),
        Stmt::Otworz { .. }
    ));
    assert!(matches!(stmt("ZAMKNIJ (Z) TMA"), Stmt::Zamknij { .. }));
    assert!(matches!(
        stmt("ZAPISZ 0, I : B,A,D"),
        Stmt::ZapiszTasma { .. }
    ));
    // `ZAPISZ TMA, I : * A` — gwiazdka na liście jest błędem [G 165].
    assert!(parse_program("ZAPISZ TMA, I : * A").is_err());
    assert_eq!(
        parse_program("JEZYK SAKO").unwrap_err().translator_code(),
        Some(29)
    );
    assert_eq!(
        parse_program("JEZYK SAS : A,*")
            .unwrap_err()
            .translator_code(),
        Some(57)
    );
}

/// Zdania podprogramów i rozdziałów [08 §2–3, §5–6; G 180–215].
#[test]
fn subprogram_statements() {
    let formals = |v: &[Formal]| -> String {
        v.iter()
            .map(|f| match f.kind {
                FormalKind::Var => f.name.text.clone(),
                FormalKind::Block => format!("*{}", f.name),
                FormalKind::Func => format!("{}()", f.name),
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    let head = |s: &str| match stmt(s) {
        Stmt::Podprogram {
            results,
            name,
            args,
            formula,
        } => format!(
            "{}|{}|{}|{formula}",
            formals(&results),
            name,
            formals(&args)
        ),
        o => panic!("{s}: {o:?}"),
    };
    // Przykłady poprawne [G 198]: dwukropek i nawiasy opcjonalne.
    assert_eq!(head("PODPROGRAM : ALARM"), "|ALARM||false");
    assert_eq!(head("PODPROGRAM AL1 (A, * B,F())"), "|AL1|A,*B,F()|false");
    assert_eq!(head("PODPROGRAM : ( )= ALARM( )"), "|ALARM||true");
    assert_eq!(
        head("PODPROGRAM : (A,* B) = F (C, * D,F1())"),
        "A,*B|F|C,*D,F1()|true"
    );
    assert_eq!(
        head("PODPROGRAM: = F (A1, * C1, * B1)"),
        "|F|A1,*C1,*B1|true"
    );
    // Błędne [G 199]: wyrażenie jako parametr formalny.
    stmt_err("PODPROGRAM : ALA (A (3)* 2)");
    assert!(matches!(stmt("WROC"), Stmt::Wroc));
    assert!(matches!(stmt("ROZDZIAL : 12"), Stmt::Rozdzial(12)));
    assert!(matches!(stmt("ROZDZIAL 0"), Stmt::Rozdzial(0)));
    assert_eq!(stmt_err("ROZDZIAL : 32001").translator_code(), Some(8));
    assert!(matches!(
        stmt("IDZ DO ROZDZIALU : 2"),
        Stmt::IdzDoRozdzialu(_)
    ));
    assert!(matches!(stmt("KONIEC ROZDZIALU"), Stmt::KoniecRozdzialu));
    // Formuła operacyjna [G 184–185]: pusta lista wyników, argumenty specjalne.
    let Stmt::Operacyjna { results, call } = stmt("(*C) = FORM (K, *B, ., F())") else {
        panic!()
    };
    assert_eq!(formals(&results), "*C");
    assert_eq!(call.to_string(), "FORM(K,*B,.,F())");
    assert!(matches!(
        stmt("( )= F"),
        Stmt::Operacyjna { results, .. } if results.is_empty()
    ));
    assert!(matches!(
        stmt("( ) = F (. , K, ., * C)"),
        Stmt::Operacyjna { .. }
    ));
    // Kropka na liście wyników: błąd [G 186].
    stmt_err("(.) = F1 (., ., *C)");
    let Stmt::Podstaw { call } = stmt("PODSTAW : F (A, ., *B)") else {
        panic!()
    };
    assert_eq!(call.to_string(), "F(A,.,*B)");
    // Wartość funkcji [G 207, 210].
    assert!(matches!(stmt("F( ) = A + 1"), Stmt::FuncValue { .. }));
    assert!(matches!(
        stmt("A1B ( )[ 7.77.3 ◊ A"),
        Stmt::FuncValueLogic { .. }
    ));
}

#[test]
fn unsupported_takes_raw_lines() {
    let src = "TABLICA (2) : A\n1 2 3\n*\nA = 1\n";
    let p = parse_program(src).unwrap();
    assert_eq!(p.sentences.len(), 2);
    let Stmt::Tablica { dims, data, .. } = &p.sentences[0].node else {
        panic!()
    };
    assert_eq!(dims.len(), 1);
    assert_eq!(data.len(), 2);
    // druk G 74: zakresy bez nawiasów
    let p = parse_program("TABLICA 1,2 : A\n1 2 3 4 5 6\n*\n").unwrap();
    assert!(matches!(&p.sentences[0].node, Stmt::Tablica { dims, .. } if dims.len() == 2));
}

#[test]
fn prefix_and_program_parts() {
    let src = "TRANSLACJA\n1A) * ? A = 1\nDANE\n5 6\n";
    let p = parse_program(src).unwrap();
    assert_eq!(p.header.len(), 1);
    let s = &p.sentences[0];
    assert_eq!(
        (s.labels.len(), s.stars, s.line, s.conditional),
        (1, 1, 2, true)
    );
    assert_eq!(s.labels[0].text, "1A");
    assert_eq!(p.data.as_deref(), Some("5 6\n"));
}

#[test]
fn syntax_error_positions() {
    // błąd w drugim wierszu, kolumna tokenu
    let e = stmt_err("A = 1\nB = 2A\n");
    assert_eq!(e.position(), (2, 5));
    let e = stmt_err("A = 1 +\n");
    assert_eq!(e.position(), (1, 8));
    let e = stmt_err("SKOCZ DO\n");
    assert_eq!(e.position(), (1, 9));
    // błąd po przeniesieniu `,-`
    let e = stmt_err("DRUKUJ (1) : A, -\n   B + \n");
    assert_eq!(e.position().0, 2);
    // błędy leksyki i źródła przechodzą przez ParseError
    assert!(matches!(stmt_err("A = 1;\n"), ParseError::Lex(_)));
    assert!(stmt_err("A = 1;\n").to_string().contains("niedozwolony"));
    assert!(stmt_err("1A)\n").position().0 == 1);
}
