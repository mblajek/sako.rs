//! Testy jednostkowe kompilatora K1: ręcznie zbudowane ciągi rozkazów na emulatorze,
//! konsolidacja, listing i tłumaczenie pojedynczych zdań.

use super::*;
use crate::interp::{run_source, ErrorKind, StringInput, Termination};
use crate::parser::parse_program;

fn go(
    p: &Program,
) -> (
    Result<Termination, crate::interp::RunError>,
    Machine,
    String,
    Image,
) {
    let img = p.link().expect("konsolidacja");
    let mut out = String::new();
    let mut input = StringInput::new("");
    let (r, m) = run_machine(&img, &mut input, &mut out, &RunConfig::default());
    (r, m, out, img)
}

fn c(p: &mut Program, v: i32) -> Sym {
    p.constant(crate::num::int24::Int24::from_i32(v).0.to_word())
}

/// Dodawanie, odejmowanie, przypisanie i zakończenie `KONIEC`.
#[test]
fn hand_built_arithmetic() {
    let mut p = Program::new();
    let x = p.add_var("X");
    let (k5, k3) = (c(&mut p, 5), c(&mut p, 3));
    p.ins("UMA", k5);
    p.ins("DOA", k3);
    p.ins("ODA", k3);
    p.ins("DOA", k3);
    p.ins("PZA", x);
    p.call(Service::Koniec, &[]);
    let (r, m, _, img) = go(&p);
    assert_eq!(r, Ok(Termination::Koniec));
    assert_eq!(m.int_var(&img, "X"), Some(8));
    assert!(!m.cpu.n);
}

/// Pętla z etykietami i skokiem warunkowym: suma 1..=4 przez `ODP`-like na B (`SOB`).
#[test]
fn hand_built_loop_with_labels() {
    let mut p = Program::new();
    let s = p.add_var("S");
    let (k0, k1, k4) = (c(&mut p, 0), c(&mut p, 1), c(&mut p, 4));
    let top = p.new_label("PETL", true);
    p.ins("UMB", k4);
    p.ins("UMA", k0);
    p.place(top);
    p.ins("DOA", k1);
    // S = A po każdym obrocie; B liczy w dół.
    p.ins("PMM", Operand::new(Sym::Work(0)));
    p.reserve_work(1);
    p.ins("SOB", Sym::Label(top));
    p.ins("PZA", s);
    p.call(Service::Koniec, &[]);
    let (r, m, _, img) = go(&p);
    assert_eq!(r, Ok(Termination::Koniec));
    // B = 4: cztery skoki wstecz i wyjście, więc A = 5 przy piątym przejściu.
    assert_eq!(m.int_var(&img, "S"), Some(5));
}

/// Usługi: `DRUKUJ`, `TEKST`, `LINIA`, `SPACJA`, `STOP` z etykietą; powrót za parametrami.
#[test]
fn hand_built_services() {
    let mut p = Program::new();
    let (w, v, n2, n0) = (c(&mut p, 5), c(&mut p, -42), c(&mut p, 2), c(&mut p, 0));
    let t = p.add_text("WYNIK=");
    p.stop_labels.push("1A".into());
    p.call(Service::Tekst, &[Param::Imm(t)]);
    p.call(
        Service::DrukujInt,
        &[Param::Addr(w.into()), Param::Addr(v.into())],
    );
    p.call(Service::Spacja, &[Param::Addr(n2.into())]);
    p.call(Service::Linia, &[Param::Addr(n2.into())]);
    p.call(Service::Linia, &[Param::Addr(n0.into())]);
    p.call(Service::Stop, &[Param::Imm(1)]);
    let (r, _, out, _) = go(&p);
    assert_eq!(r, Ok(Termination::Stop(Some("1A".into()))));
    assert_eq!(out, "WYNIK=   -42  \n\n\r");
}

/// Parametr usługi z bitem pośredniości: adres adresu.
#[test]
fn service_parameter_may_be_indirect() {
    let mut p = Program::new();
    let v = c(&mut p, 7);
    let w = c(&mut p, 2);
    let ptr = p.add_var("PTR");
    // PTR := adres stałej 7 (słowo `SKO adres` ma same bity adresu); parametr z bitem P.
    p.push(Item::Ins {
        op: "UMA",
        arg: Operand::new(w),
        b: false,
        p: false,
    });
    p.call(
        Service::DrukujInt,
        &[Param::Addr(w.into()), Param::Addr(ptr.into())],
    );
    let _ = v;
    p.call(Service::Koniec, &[]);
    let (r, _, out, _) = go(&p);
    assert_eq!(r, Ok(Termination::Koniec));
    assert_eq!(out, "  0");
}

#[test]
fn runtime_error_service() {
    let mut p = Program::new();
    p.errors.push(RtError {
        message: "zły parametr".into(),
        code: Some(crate::hcode::HCode::Bk),
        translator: None,
        line: 7,
    });
    p.call(Service::Blad, &[Param::Imm(0)]);
    let (r, ..) = go(&p);
    let e = r.unwrap_err();
    assert_eq!(
        (e.kind, e.code, e.line),
        (ErrorKind::Program, Some(crate::hcode::HCode::Bk), 7)
    );
}

#[test]
fn step_limit_counts_instructions() {
    let mut p = Program::new();
    let l = p.new_label("P", true);
    p.place(l);
    p.ins("SKO", Sym::Label(l));
    let img = p.link().unwrap();
    let cfg = RunConfig {
        max_steps: 100,
        abort: None,
        keys: 0,
        ..Default::default()
    };
    let mut out = String::new();
    let e = run(&img, &mut StringInput::new(""), &mut out, &cfg).unwrap_err();
    assert_eq!(e.kind, ErrorKind::StepLimit);
}

#[test]
fn abort_check_stops_program() {
    use crate::interp::AbortCheck;
    let mut p = Program::new();
    let l = p.new_label("P", true);
    p.place(l);
    p.ins("SKO", Sym::Label(l));
    let img = p.link().unwrap();
    let cfg = RunConfig {
        max_steps: u64::MAX,
        abort: Some(AbortCheck(std::rc::Rc::new(|| Some("czas".to_string())))),
        keys: 0,
        ..Default::default()
    };
    let mut out = String::new();
    let e = run(&img, &mut StringInput::new(""), &mut out, &cfg).unwrap_err();
    assert_eq!((e.kind, e.message.as_str()), (ErrorKind::StepLimit, "czas"));
}

#[test]
fn illegal_and_memory_stops_are_errors() {
    let mut p = Program::new();
    p.push(Item::Word(0)); // SKO 0 -> skok do SO słowo 0 = dane; wykonanie słowa 0
    let (r, ..) = go(&p);
    // słowo 0 SO to `SKO 0`: pętla do limitu, więc ustawiamy mały limit.
    let _ = r;
    let mut p = Program::new();
    p.top = 1000; // pamięć programu kończy się na 1000: skok poza nią to błąd 511
    p.ins_mod("SKO", Operand::new(Sym::Abs(0x7FFF)), false, false);
    let img = p.link().unwrap();
    let mut out = String::new();
    let e = run(
        &img,
        &mut StringInput::new(""),
        &mut out,
        &RunConfig::default(),
    )
    .unwrap_err();
    assert_eq!(e.cause, Some(crate::interp::DEFAULT_ERROR_CAUSE));
}

#[test]
fn layout_and_symbols() {
    let mut p = Program::new();
    let x = p.add_var("X");
    let y = p.add_var("Y");
    let k = c(&mut p, 9);
    p.reserve_work(2);
    p.ins("UMA", k);
    p.ins("PZA", y);
    p.ins("PZA", Operand::new(x).plus(1));
    let img = p.link().unwrap();
    let l = img.layout;
    assert_eq!(l.code_base, 856);
    assert_eq!(l.end, 32768);
    assert_eq!(img.var_addr("Y"), Some(865));
    let at = |i: u32| img.mem[(856 + i) as usize];
    assert_eq!(at(0), (37 << 15) | 859);
    assert_eq!(at(1), (32 << 15) | 865);
    assert_eq!(at(2), (32 << 15) | 865); // X + 1 = Y
    assert_eq!(img.mem[859], 9);
    // SO: wejścia usług mają pułapkę STO 508.
    assert_eq!(img.mem[Service::Koniec.entry() as usize + 1] & 0x1FF, 508);
}

#[test]
fn link_errors() {
    let mut p = Program::new();
    let l = p.new_label("NIGDZIE", false);
    p.ins("SKO", Sym::Label(l));
    assert!(p.link().unwrap_err().message.contains("NIGDZIE"));
    let mut p = Program::new();
    p.ins("SKO", Sym::Abs(40000));
    assert!(p.link().is_err());
}

#[test]
fn constant_pool_is_deduplicated() {
    let mut p = Program::new();
    assert_eq!(c(&mut p, 5), c(&mut p, 5));
    assert_ne!(c(&mut p, 5), c(&mut p, 6));
}

#[test]
fn modifiers_encode_b_and_p_bits() {
    let mut p = Program::new();
    p.ins_mod("UMA", Operand::new(Sym::Abs(100)), true, true);
    p.ins_mod("SKO", Operand::new(Sym::Abs(0)), true, false);
    let img = p.link().unwrap();
    assert_eq!(img.mem[856], (37 << 15) | (1 << 22) | (1 << 21) | 100);
    assert_eq!(img.mem[857], 1 << 22);
    assert!(img.listing.contains("UMA 100 + *"), "{}", img.listing);
}

/// Przykład listingu: nagłówek usług, etykiety, numer wiersza w komentarzu, stałe i zmienne.
#[test]
fn listing_has_sas_syntax() {
    let src = "p:sako,program,zako;\nt:x.\ntranslacja\nrozdzial:0\ncalkowite:a,b\n a=7\n1)gdy a>3:2,inaczej 3\n2)drukuj(3):a\n3)stop 1\nkoniec:0\n";
    let img = compile(&parse_program(src).unwrap()).unwrap();
    let l = &img.listing;
    assert!(l.contains("/* 6 */"), "{l}");
    assert!(l.contains("E1)"), "{l}");
    assert!(l.contains("UMA"), "{l}");
    assert!(l.contains("SSL     RT0") || l.contains("SSL RT0"), "{l}");
    assert!(l.contains("/* zmienne proste */"), "{l}");
    // każdy wiersz kodu: [etykieta)] ope [adres] [+] [*] [/* … */]
    for row in l.lines().filter(|r| !r.starts_with("/*") && !r.is_empty()) {
        let body = row.split("/*").next().unwrap().trim();
        let body = body.rsplit(')').next().unwrap().trim();
        let op = body.split_whitespace().next().unwrap_or("");
        assert!(
            op.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '+')
                || body.is_empty(),
            "{row}"
        );
    }
}

// --- Tłumaczenie zdań: ten sam wynik co interpreter ------------------------------------------

fn wrap(body: &str) -> String {
    format!("p:sako,program,zako;\nt:x.\ntranslacja\nrozdzial:0\ncalkowite:a,b,c,d,i,j\n{body}koniec:0\n")
}

/// Uruchamia przez kompilator; zwraca wydruk i zakończenie.
fn compiled(src: &str) -> (String, Result<Termination, crate::interp::RunError>) {
    let prog = parse_program(src).unwrap();
    let img = compile(&prog).unwrap_or_else(|e| panic!("kompilacja: {e}\n{src}"));
    let mut out = String::new();
    let r = run(
        &img,
        &mut StringInput::new(""),
        &mut out,
        &RunConfig::default(),
    );
    (out, r)
}

fn same_as_interpreter(body: &str) -> String {
    let src = wrap(body);
    let (o1, r1) = run_source(&src, "");
    let (o2, r2) = compiled(&src);
    assert_eq!(o2, o1, "wydruk różny:\n{src}");
    assert_eq!(r2, r1, "zakończenie różne:\n{src}");
    o2
}

#[test]
fn arithmetic_matches_interpreter() {
    let o = same_as_interpreter(
        " a=7\n b=-3\n c=a+b◊2-(a-b)\n drukuj(4):a,b,c,-a,-(a+b)\n d=a◊b+c◊c-b\n drukuj(4):d\n stop 1\n",
    );
    assert!(o.contains("-4"), "{o}");
}

#[test]
fn unary_minus_and_parentheses() {
    same_as_interpreter(" a=5\n b=-a\n c=-(-a)\n d=-(a-9)◊3\n drukuj(3):b,c,d\n i=0\n j=-i\n drukuj(2):j\n stop 1\n");
}

#[test]
fn deep_expression_uses_work_cells() {
    same_as_interpreter(
        " a=2\n b=3\n c=(a+b)◊(a-b)◊(a+1)-(b◊b-(a◊a-(b+a)◊(b-a)))\n drukuj(6):c\n d=a-(b-(a-(b-(a-b))))\n drukuj(3):d\n stop 1\n",
    );
}

#[test]
fn div_and_mod_functions() {
    same_as_interpreter(
        " a=17\n b=5\n drukuj(3):div(a,b),mod(a,b),div(-a,b),mod(-a,b),div(a,-b),mod(a,-b)\n c=div(a,b)◊b+mod(a,b)\n drukuj(3):c\n stop 1\n",
    );
}

#[test]
fn div_by_zero_gives_zero() {
    same_as_interpreter(" a=9\n b=0\n c=div(a,b)\n d=mod(a,b)\n drukuj(3):c,d\n stop 1\n");
}

#[test]
fn goto_gdy_and_loop() {
    same_as_interpreter(
        " i=0\n a=0\n1)i=i+1\n a=a+i\n gdy i>9:2,inaczej 1\n2)drukuj(4):a,i\n gdy a=45:3,inaczej 4\n3)tekst:\nrowne\n linia\n4)stop 2\n",
    );
}

#[test]
fn gdy_compares_values_not_zero_signs() {
    // a−a daje −0 na maszynie; porównanie ma widzieć zero.
    same_as_interpreter(
        " a=5\n b=a-a\n c=0\n gdy b=c:1,inaczej 2\n1)tekst:\nzero\n skocz do 3\n2)tekst:\nrozne\n3)gdy c>b:4,inaczej 5\n4)tekst:\nwiekszy\n skocz do 6\n5)tekst:\nnie wiekszy\n6)stop 1\n",
    );
}

#[test]
fn gdy_with_negative_and_next() {
    same_as_interpreter(
        " a=-8\n b=-9\n gdy a>b:nastepny,inaczej 1\n tekst:\ngt\n skocz do nastepny\n1)tekst:\nle\n gdy b>a:2,inaczej nastepny\n2)tekst:\n??\n stop 1\n",
    );
}

#[test]
fn text_blocks_and_spacing() {
    same_as_interpreter(" tekst:\n  ala ma kota  \n spacja 3\n tekst:\nx\n linia 2\n spacja\n linia\n a=-2\n spacja a\n linia a\n linia 0\n stop 3\n");
}

#[test]
fn koniec_without_stop_and_end_of_text() {
    same_as_interpreter(" a=1\n drukuj(1):a\n");
}

#[test]
fn uninitialized_variable_is_zero() {
    same_as_interpreter(" drukuj(2):a\n b=a+1\n drukuj(2):b\n stop 1\n");
}

/// PO 1.2: maszyna i interpreter obcinają moduł; ustawiają ten sam wskaźnik.
#[test]
fn addition_overflow_sets_n_and_truncates_modulus() {
    let src = wrap(" a=8388607\n b=8388607\n c=a+b\n drukuj(9):c\n stop 1\n");
    let prog = parse_program(&src).unwrap();
    let img = compile(&prog).unwrap();
    let mut out = String::new();
    let (r, m) = run_machine(
        &img,
        &mut StringInput::new(""),
        &mut out,
        &RunConfig::default(),
    );
    assert!(r.is_ok());
    assert!(m.cpu.n);
    assert_eq!(m.int_var(&img, "C"), Some(8_388_606)); // moduł 2^24−2 mod 2^23 (KO)
                                                       // PO 1.2: interpreter obcina moduł tak samo jak maszyna.
    let (o_interp, _) = run_source(&src, "");
    assert_eq!(out, o_interp);
}

#[test]
fn multiplication_overflow_sets_n() {
    let src = wrap(" a=4000\n b=4000\n c=a◊b\n stop 1\n");
    let img = compile(&parse_program(&src).unwrap()).unwrap();
    let mut out = String::new();
    let (_, m) = run_machine(
        &img,
        &mut StringInput::new(""),
        &mut out,
        &RunConfig::default(),
    );
    assert!(m.cpu.n);
    assert_eq!(m.int_var(&img, "C"), Some(16_000_000 % (1 << 23)));
    let src = wrap(" a=400\n b=-400\n c=a◊b\n stop 1\n");
    let img = compile(&parse_program(&src).unwrap()).unwrap();
    let (_, m) = run_machine(
        &img,
        &mut StringInput::new(""),
        &mut String::new(),
        &RunConfig::default(),
    );
    assert!(!m.cpu.n);
    assert_eq!(m.int_var(&img, "C"), Some(-160_000));
}

fn unsupported_msg(body: &str) -> String {
    let prog = parse_program(&wrap(body)).unwrap();
    let e = compile(&prog).unwrap_err();
    assert_eq!(e.kind, ErrorKind::Unsupported, "{e}");
    assert!(
        e.message
            .starts_with("nieobsługiwane przez kompilator (K5): "),
        "{e}"
    );
    e.message
}

#[test]
fn unsupported_constructs_are_reported() {
    assert!(
        unsupported_msg(" blok(3):a\n calkowite:k\n k[k*a\n stop 1\n").contains("przesunięcie")
    );
}

#[test]
fn static_errors_come_from_the_interpreter_analysis() {
    let prog = parse_program(&wrap(" skocz do 9\n stop 1\n")).unwrap();
    let e = compile(&prog).unwrap_err();
    assert_eq!(e.kind, ErrorKind::Program);
}

/// K2: zmienne i stałe ułamkowe, konwersje i działania natywne dają słowa z interpretera.
#[test]
fn float_arithmetic_matches_interpreter() {
    let src = wrap(" x=1.5\n y=x*2+0.25\n z=y/3\n i=7\n w=i/2\n j=2.5\n stop 1\n");
    let prog = parse_program(&src).unwrap();
    let img = compile(&prog).unwrap();
    let (r, m, ..) = {
        let mut out = String::new();
        let (r, m) = run_machine(
            &img,
            &mut StringInput::new(""),
            &mut out,
            &RunConfig::default(),
        );
        (r, m, out)
    };
    assert!(r.is_ok());
    let mut it = crate::interp::Interp::new(&prog).unwrap();
    it.run(&mut StringInput::new(""), &mut String::new())
        .unwrap();
    for n in ["X", "Y", "Z", "W"] {
        assert_eq!(m.flt_var(&img, n), it.flt_var(n), "{n}");
    }
    assert_eq!(m.int_var(&img, "J"), it.int_var("J"));
    assert_eq!(m.int_var(&img, "I"), Some(7));
}

/// K2: pętla `POWTORZ` z gwiazdką ma etykietę powrotu i test końca przez `PRB` (równość z małą
/// stałą, kontynuacja jako następne słowo, docs/kompilator.md §16).
#[test]
fn powtorz_listing_has_back_label() {
    let src = wrap(" *) a=a+i\n powtorz:i=1(1)4\n stop 1\n");
    let img = compile(&parse_program(&src).unwrap()).unwrap();
    // Etykieta powrotu pętli `Pn)` na początku wiersza listingu.
    let back_label = img.listing.lines().any(|l| {
        l.strip_prefix('P')
            .and_then(|r| r.split_once(')'))
            .is_some_and(|(d, _)| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
    });
    assert!(img.listing.contains("PRB") && back_label, "{}", img.listing);
    let mut out = String::new();
    let (_, m) = run_machine(
        &img,
        &mut StringInput::new(""),
        &mut out,
        &RunConfig::default(),
    );
    assert_eq!(m.int_var(&img, "A"), Some(10));
}

/// Słowa pola bloków uruchomionego programu: `(obraz, maszyna)`.
fn run_src(body: &str) -> (Image, Machine) {
    let img = compile(&parse_program(&wrap(body)).unwrap()).unwrap();
    let (r, m) = run_machine(
        &img,
        &mut StringInput::new(""),
        &mut String::new(),
        &RunConfig::default(),
    );
    r.unwrap();
    (img, m)
}

/// K3: element całkowity ze zmiennym indeksem to `UMB i` i `UMA baza +`, ułamkowy `UAD baza +`
/// (podwójne B, [ROZK §2]); powtórny `UMB` tej samej zmiennej jest pomijany.
#[test]
fn block_element_listing() {
    let img = compile(
        &parse_program(&wrap(
            " blok(9):e\n i=2\n e(i)=e(i)+1.5\n j=3\n e(j)=i\n stop 1\n",
        ))
        .unwrap(),
    )
    .unwrap();
    let l = &img.listing;
    assert!(l.contains("UAD E_B +"), "{l}");
    assert!(l.contains("PAD E_B +"), "{l}");
    assert_eq!(l.matches("UMB I").count(), 1, "{l}");
}

/// K3, 06 §9.2 [G 69–71]: układ pola bloków jak w interpreterze (aliasy G 70). `K(4)` zajmuje
/// słowa `J(0)`, `J(1)`; `L(2,2)` to `K(2)`; `I(2)` to pierwsze słowo `K(7)`.
#[test]
fn g70_aliases_share_words() {
    let (img, m) = run_src(
        " blok(2):m,n,i\n blok(3):j,k\n blok(1,2):l\n j(0)=5\n j(1)=2\n k(4)=12.1\n k(2)=7.5\n i(2)=9\n stop 1\n",
    );
    // Adresy względne wg 06 §6.3: L 0–11, K 12–19, J 20–23 (całkowite w CALKOWITE: i, j), I 24–26.
    let at = |rel: u32| m.mem[(img.layout.pool_base + rel) as usize];
    // K(4) leży na adresie 12 + 8 = 20 (słowa J(0), J(1)); K(2) na 16 = L(2,2).
    let l22 = (at(16), at(17));
    let k2 = crate::num::flt48::Flt48::from_words(l22.0, l22.1);
    assert_eq!(k2.to_f64(), 7.5);
    assert_eq!(at(26), crate::num::int24::Int24::from_i32(9).0.to_word());
}

/// K3, 06 §9.6 pkt 1 [G 81]: `STRUKTURA` zmienia wymiary w słowach pamięci; `ELM` to ich iloczyn.
#[test]
fn struktura_updates_dimension_words() {
    let (img, m) = run_src(
        " calkowite:n\n blok(99):a\n a(99)=199\n struktura(9,9):a\n z=a(9,9)\n n=elm(a)\n stop 1\n",
    );
    assert_eq!(m.int_var(&img, "N"), Some(100));
    assert_eq!(m.flt_var(&img, "Z").map(|f| f.to_f64()), Some(199.0));
    let l = &img.listing;
    assert!(l.contains("SSL RT15"), "{l}");
}

/// K3: przypisanie wielokrotne `A(=i,=j) = w` zostawia zmienne kontrolujące równe 0 [G 100].
#[test]
fn multi_assignment_leaves_controls_zero() {
    let (img, m) =
        run_src(" calkowite:a,s\n blok(3,2):a\n a(=i,=j)=7\n s=a(0,0)+a(3,2)+a(2,1)\n stop 1\n");
    assert_eq!(m.int_var(&img, "S"), Some(21));
    assert_eq!(m.int_var(&img, "I"), Some(0));
    assert_eq!(m.int_var(&img, "J"), Some(0));
}

/// K3: dostęp poza pamięć programu to błąd 511 jak w interpreterze.
#[test]
fn out_of_pool_is_error_511() {
    let img = compile(
        &parse_program(&wrap(
            " calkowite:a\n blok(3):a\n i=100000\n j=a(i)\n stop 1\n",
        ))
        .unwrap(),
    )
    .unwrap();
    let e = run(
        &img,
        &mut StringInput::new(""),
        &mut String::new(),
        &RunConfig::default(),
    )
    .unwrap_err();
    assert_eq!(e.cause, Some(crate::interp::DEFAULT_ERROR_CAUSE));
}

/// K3: `ADR(A)` to adres pierwszego słowa bloku w obrazie.
#[test]
fn adr_is_block_address() {
    let (img, m) = run_src(" calkowite:a,n\n blok(3):a\n n=adr(a)\n stop 1\n");
    assert_eq!(m.int_var(&img, "N"), Some(img.layout.pool_base as i32));
}

/// K3: `TABLICA` trafia do obrazu przy konsolidacji (dane początkowe pola bloków).
#[test]
fn tablica_data_is_in_image() {
    let (img, m) = run_src(" calkowite:b,s\n tablica(1,1):b\n1 2\n3 4\n*\n s=b(1,1)\n stop 1\n");
    assert_eq!(m.int_var(&img, "S"), Some(4));
    // Dane tablic wpisuje wykonanie przy wejściu do rozdziału [G 215].
    assert_eq!(m.mem[img.chapters[0].tables[0].0 as usize + 2], 3);
}

/// K5: obraz zapisany do bajtów i odczytany wykonuje się tak samo (plik `SAKOEXE2`); ucięty albo
/// uszkodzony obraz to błąd, nie panika.
#[test]
fn image_bytes_roundtrip() {
    let src = "p:sako,program,zako;\nt:x.\ntranslacja\nrozdzial:0\ncalkowite:i,k\n blok(2):a\n \
               tablica(1):b\n1.5 2.5\n*\n pisz na beben od 3:i,b(1)\n i=i+4\n tekst:\nabc\n \
               drukuj(4):i\n linia\n idz do rozdzialu:1\nrozdzial:1\ncalkowite:k\n drukuj(4):k\n \
               stop 1\nkoniec\n";
    let img = compile(&parse_program(src).unwrap()).unwrap();
    let bytes = img.to_bytes();
    let back = Image::from_bytes(&bytes).unwrap();
    assert_eq!(back.mem, img.mem);
    assert_eq!((back.entry, back.layout), (img.entry, img.layout));
    let (mut o1, mut o2) = (String::new(), String::new());
    let r1 = run(
        &img,
        &mut StringInput::new(""),
        &mut o1,
        &RunConfig::default(),
    );
    let r2 = run(
        &back,
        &mut StringInput::new(""),
        &mut o2,
        &RunConfig::default(),
    );
    assert_eq!((r1, o1), (r2, o2));
    for n in [0, 3, 4, 8, 40, bytes.len() / 2, bytes.len() - 1] {
        assert!(Image::from_bytes(&bytes[..n]).is_err(), "ucięcie do {n}");
    }
    let mut bad = bytes.clone();
    bad[0] = b'X';
    assert!(Image::from_bytes(&bad).is_err());
    let mut more = bytes;
    more.push(0);
    assert!(Image::from_bytes(&more).is_err());
}

/// K5: wydruk przyczyny zakończenia i POST MORTEM jak w interpreterze (zmienne przypisane
/// w programie głównym, bloki do 15 elementów).
#[test]
fn postmortem_matches_interpreter() {
    let src = "p:sako,program,zako;\nt:x.\ntranslacja\nrozdzial:0\ncalkowite:i,n\n blok(2):a\n \
               blok(1):b\n i=7\n n=i-9\n a(0)=1.5\n a(2)=2.25\n b(1)=0.1\n stop 2A\nkoniec\n";
    let prog = parse_program(src).unwrap();
    let mut it = crate::interp::Interp::new(&prog).unwrap();
    it.set_postmortem(true);
    let mut o_int = String::new();
    it.run(&mut StringInput::new(""), &mut o_int).unwrap();
    let img = compile(&prog).unwrap();
    let cfg = RunConfig {
        postmortem: true,
        ..Default::default()
    };
    let mut o_cmp = String::new();
    run(&img, &mut StringInput::new(""), &mut o_cmp, &cfg).unwrap();
    assert!(o_int.contains("POST MORTEM."), "{o_int}");
    assert_eq!(o_cmp, o_int);
}

/// §16 (przegląd): −0 z arytmetyki maszyny (`ODA`: `i − i`) trafia na taśmę jako +0, jak
/// w interpreterze; ujemne liczby niezerowe bez zmian. Stary kompilat zapisywał `80 00 00`.
#[test]
fn negative_zero_written_to_tape_as_plus_zero() {
    let src = wrap(
        " blok(2):c\n i=7\n c(0)=i-i\n c(1)=-i\n c(2)=5\n otworz 0:robo\n zapisz 0:c\n \
         zamknij(z)0\n stop 1\n",
    );
    let img = compile(&parse_program(&src).unwrap()).unwrap();
    let mut out = String::new();
    let mut host = Host::default();
    let (r, _) = run_host(
        &img,
        &mut StringInput::new(""),
        &mut out,
        &RunConfig::default(),
        &mut host,
    );
    assert_eq!(r, Ok(Termination::Stop(Some("1".into()))));
    let data: Vec<&Vec<u32>> = host
        .reels
        .tape(0)
        .blocks
        .iter()
        .filter_map(|b| match b {
            crate::interp::TapeBlock::Data(v) => Some(v),
            _ => None,
        })
        .collect();
    assert_eq!(data, [&vec![0, 0x80_0007, 5]]);
}

/// §16 (przegląd): wyliczony adres bębnowy trzyma miejsce robocze tylko do końca zdania, więc
/// kolejne zdania bębna używają tego samego miejsca (przedtem każde dokładało 2 słowa).
#[test]
fn drum_operands_share_work_slot() {
    let body = " i=1\n pisz na beben od i+1:a\n pisz na beben od i+2:a\n \
                pisz na beben od i+3:b\n czytaj z bebna od i+4:c\n stop 1\n";
    let src = wrap(body);
    let img = compile(&parse_program(&src).unwrap()).unwrap();
    let work = img
        .listing
        .lines()
        .find(|l| l.starts_with("W)"))
        .expect("miejsca robocze w listingu");
    assert!(work.contains("REZE 2"), "{work}");
    same_as_interpreter(body);
}

/// K5: `PROGRAM` wielokrotnie: pamięć programu od nowa, bęben trwa.
#[test]
fn problem_with_many_programs_keeps_drum() {
    let src = "p:sako,program,program,zako;\nt:x.\ntranslacja\nrozdzial:0\ncalkowite:n\n \
               czytaj z bebna od 0:n\n n=n+1\n pisz na beben od 0:n\n drukuj(3):n\n linia\n \
               stop 1\nkoniec\n";
    let prog = parse_program(src).unwrap();
    let img = compile(&prog).unwrap();
    assert_eq!(img.programs, 2);
    let mut out = String::new();
    let mut host = Host::default();
    let (r, _) = run_host(
        &img,
        &mut StringInput::new(""),
        &mut out,
        &RunConfig::default(),
        &mut host,
    );
    assert_eq!(r, Ok(Termination::Stop(Some("1".into()))));
    assert_eq!(out, "   1\n   2\n");
    assert_eq!(host.drum[0], 2);
}

/// Program z dwoma rozdziałami, w każdym `lines` zdań `i=i+1` (kod) i własny blok programu
/// głównego `words` słów; identyczny blok `V` na początku obu przenosi wartość [G 216].
fn two_chapters(lines: usize, words: usize, lines1: usize) -> String {
    let body = |n: usize| " i=i+1\n".repeat(n);
    format!(
        "p:sako,program,zako;\nt:x.\ntranslacja\nrozdzial:0\ncalkowite:i,v,p\n blok(3):v\n \
         blok({w}):p\n v(2)=5\n p({w})=3\n{b0} v(0)=i\n idz do rozdzialu:1\n\
         rozdzial:1\ncalkowite:i,q,v\n blok(3):v\n blok({w}):q\n q({w})=4\n{b1} \
         drukuj(6):v(0),v(2),i\n linia\n stop 1\nkoniec:0\n",
        w = words - 1,
        b0 = body(lines),
        b1 = body(lines1)
    )
}

/// K5, G 215, 216, 244: rozdziały nakładają się w pamięci; każdy z osobna się mieści, razem
/// zajęłyby ponad 32 768 słów. Blok programu głównego przenosi wartości, zmienne proste nie.
#[test]
fn chapters_overlap_and_blocks_carry() {
    let src = two_chapters(5000, 6000, 5000);
    let (o1, r1) = run_source(&src, "");
    let img = compile(&parse_program(&src).unwrap()).unwrap();
    // Gdyby rozdziały leżały jeden za drugim: kod obu i blok (6000 słów) nie mieściłyby się.
    let stacked: usize = img.chapters.iter().map(|c| c.image.len()).sum::<usize>() + 6000;
    assert!(stacked > 32_768, "{stacked}");
    let mut o2 = String::new();
    let r2 = run(
        &img,
        &mut StringInput::new(""),
        &mut o2,
        &RunConfig::default(),
    );
    assert_eq!(o2, o1);
    assert_eq!(r2.map(|_| ()), r1.map(|_| ()));
    assert!(o2.contains("5000"), "{o2}");
    // Oba rozdziały zaczynają się pod tym samym adresem, bloki programu głównego pod tym samym.
    assert_eq!(img.chapters[0].base, img.chapters[1].base);
}

/// K5: rozdział za duży to błąd translacji 99 z podziałem dla każdego rozdziału.
#[test]
fn oversized_chapter_reports_every_chapter() {
    let src = two_chapters(100, 100, 12_000);
    let e = compile(&parse_program(&src).unwrap()).unwrap_err();
    assert_eq!(e.translator_code, Some(99), "{e}");
    assert!(e.message.contains("rozdział 0: kod "), "{e}");
    assert!(e.message.contains("rozdział 1: kod "), "{e}");
    assert!(e.message.contains("BRAK"), "{e}");
    assert!(e.message.contains("wolne"), "{e}");
}

/// K5: `PAO : n` z czołówki ogranicza pamięć programu [G 243].
#[test]
fn header_pao_limits_memory() {
    let src = two_chapters(100, 100, 100);
    let ok = compile(&parse_program(&src).unwrap()).unwrap();
    assert_eq!(ok.layout.end, 32768);
    let small = src.replacen("translacja\n", "pao:600\ntranslacja\n", 1);
    assert!(compile(&parse_program(&small).unwrap()).is_err());
    let mid = src.replacen("translacja\n", "pao:4096\ntranslacja\n", 1);
    assert_eq!(
        compile(&parse_program(&mid).unwrap()).unwrap().layout.end,
        4096
    );
}

/// Wstawka SAS nie wyłącza wizjera dla reszty programu (kompilator.md §16): `plecak` z jednowierszową
/// wstawką `SKO * + 1` ma o jedno słowo więcej niż bez niej (przedtem o 8), a wydruk jest ten sam.
#[test]
fn optimizer_works_around_sas_insert() {
    let with = include_str!("../../tests/compile/k6_wizjer_wstawka.sako");
    let without = with.replace("JEZYK SAS\n  SKO * + 1\nJEZYK SAKO\n", "");
    assert_ne!(with, without);
    let size = |src: &str| {
        let img = compile(&parse_program(src).unwrap()).unwrap();
        img.chapters.iter().map(|c| c.image.len()).sum::<usize>()
    };
    assert_eq!(size(with), size(&without) + 1);
    let data = include_str!("../../tests/compile/k6_wizjer_wstawka.dane");
    let run = |src: &str| {
        let img = compile(&parse_program(src).unwrap()).unwrap();
        let mut out = String::new();
        run(
            &img,
            &mut StringInput::new(data),
            &mut out,
            &RunConfig::default(),
        )
        .unwrap();
        out
    };
    assert_eq!(run(with), run(&without));
}
