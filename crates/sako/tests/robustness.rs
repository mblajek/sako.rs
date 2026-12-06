//! Test odporności: interpreter nie może się wywalić (panic, przepełnienie stosu, pętla bez limitu,
//! ogromna alokacja) na żadnym wejściu; błędne wejście daje błąd translacji albo wykonania.
//!
//! Mutacje programów z `tests/from-books/**/*.sako.md` generuje prosty generator pseudolosowy
//! (xorshift, ustalone ziarno). Liczba iteracji: zmienna `SAKO_FUZZ_ITERS` (domyślnie krótko),
//! ziarno początkowe: `SAKO_FUZZ_SEED`. Każdy przypadek jest łapany przez `catch_unwind`;
//! test zgłasza wszystkie panic z ziarnem i wejściem.

use sako::interp::{parse_key_list, Input, Interp, Output, StringInput};
use sako::parser::parse_program;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

/// Generator xorshift64*.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() >> 11) as usize % n
        }
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.below(v.len())]
    }
}

/// Wyjście z obcięciem (żeby test nie jadł RAM przy `TEKST WIERSZY` z ogromnym n).
struct CappedOut {
    len: usize,
}

impl Output for CappedOut {
    fn put_str(&mut self, s: &str) {
        self.len = self.len.saturating_add(s.len());
    }
}

const EXTREME_NUMBERS: &[&str] = &[
    "0",
    "-0",
    "1",
    "-1",
    "8388607",
    "8388608",
    "-8388608",
    "-8388609",
    "16777215",
    "2147483647",
    "2147483648",
    "-2147483648",
    "4294967296",
    "9223372036854775807",
    "9223372036854775808",
    "99999999999999999999",
    "1E999",
    "-1E999",
    "1E-999",
    "1E38",
    "1E-38",
    "0.0000000000000000000001",
    "123456789012345678901234567890.5",
    "1E",
    "E5",
    ".",
    "..",
    "1.2.3",
    "18446744073709551615",
    "18446744073709551616",
];

const SNIPPETS: &[&str] = &[
    "BLOK(8388607,8388607):A",
    "BLOK(8388607):A",
    "BLOK(99999999999999999999):A",
    "BLOK(0):A",
    "BLOK(-1):A",
    "BLOK(4294967295,4294967295,4294967295):A",
    "BLOK(8388607,8388607,8388607,8388607,8388607,8388607,8388607,8388607):A",
    "BLOK(1000,1000,1000):A,B,C",
    "CALKOWITE:A(8388607,8388607)",
    "ULAMKOWE:A(99999,99999)",
    "TABLICA(8388607,8388607):T",
    "STRUKTURA(8388607):A",
    "STRUKTURA(0):A",
    "TEKST WIERSZY 8388607:\nabc",
    "TEKST WIERSZY 99999999999999999999:\nabc",
    "TEKST WIERSZY -1:\nabc",
    "TEKST WIERSZY 0:",
    "SKOCZ DO 99999",
    "SKOCZ DO 0",
    "SKOCZ DO -1",
    "SKOCZ DO 99999999999999999999",
    "SKOCZ WEDLUG I : 1,2,3",
    "SKOCZ WEDLUG I : 99999,0,-1",
    "SKOCZ WEDLUG 8388607 : 1",
    "SKOCZ WEDLUG -5 : 1,2",
    "SKOCZ WEDLUG I :",
    "IDZ DO ROZDZIALU 99999",
    "IDZ DO ROZDZIALU -1",
    "IDZ DO ROZDZIALU 0",
    "ROZDZIAL : 99999999999999999999",
    "ROZDZIAL : 1",
    "ROZDZIAL : 1/2",
    "ROZDZIAL : -3",
    "PISZ NA BEBEN OD 99999999999 : *A",
    "PISZ NA BEBEN OD -1 : *A",
    "CZYTAJ Z BEBNA OD 8388607 : *A,*A,*A",
    "BLOK(8388607) : A\nPISZ NA BEBEN OD 8388607 : *A",
    "I=8388607+8388607",
    "I=-8388608-8388608",
    "I=8388607*8388607",
    "I=8388607*8388607*8388607",
    "I=I/0",
    "A=A/0",
    "A=1E999*1E999",
    "A=1E999-1E999",
    "A=PWK(-1)",
    "A=LN(0)",
    "A=EXP(1E999)",
    "A=A**99999",
    "I=I**99999",
    "A=ASIN(5)",
    "A=SIN(1E999)",
    "A=8388607/0.0000001",
    "I=ABS(-8388608)",
    "I=-(-8388608)",
    "I=8388608",
    "I=1E999",
    "I=99999999999999999999",
    "A(8388607)=1",
    "A(-1)=1",
    "A(0,0,0,0,0,0,0,0,0)=1",
    "POWTORZ:I=0(1)8388607",
    "POWTORZ:I=0(0)10",
    "POWTORZ:I=0(1)-1",
    "POWTORZ:I=8388607(8388607)8388607",
    "POWTORZ:I=-8388608(-8388608)8388607",
    "POWTORZ:I=0(1)99999999999999999999",
    "POWTORZ:A=0(1E-999)1",
    "POWTORZ:A=0(1E999)1E999",
    "DRUKUJ(99999.99999):A",
    "DRUKUJ(0.0):A",
    "DRUKUJ(8388607):I",
    "DRUKUJ(1E999):A",
    "DRUKUJ(-1,-1):A",
    "DRUKUJ(3.3,99999999):A",
    "DRUKUJ(99999999999999999999.3):A",
    "DRUKUJ:*A",
    "DRUKUJ(10):I,I,I,I,I,I,I,I,I,I,I,I,I,I,I",
    "SPACJA 99999999999999999999",
    "SPACJA 8388607",
    "SPACJA -1",
    "LINIA 99999999999999999999",
    "LINIA 8388607",
    "LINIA -1",
    "CZYTAJ:*A",
    "CZYTAJ:A,B,C,D,E,F,G",
    "CZYTAJ:I\n99999999999999999999",
    "STOP 99999999999999999999",
    "STOP -1",
    "KLUCZE:99999999999999999999",
    "KLUCZE:0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,255,-1",
    "PROBLEM:SAKO,PROGRAM,PROGRAM,PROGRAM,PROGRAM,PROGRAM,PROGRAM,PROGRAM,PROGRAM,PROGRAM",
    "PROBLEM:SAKO,PROGRAM",
    "PROBLEM:99999999999999999999",
    "WYJSCIE:O=PDW(DW,DDW1);",
    "WYJSCIE:",
    "WYJSCIE:O=;;;",
    "TRANSLACJA",
    "TRANSLACJA\nTRANSLACJA",
    "KONIEC:99999999999999999999",
    "KONIEC:-1",
    "KONIEC",
    "WROC",
    "NASTEPNY",
    "GDY I=0:NASTEPNY,INACZEJ 99999",
    "GDY I=0:99999,INACZEJ 0",
    "GDY A>B:1,INACZEJ 1",
    "GDY :",
    "GDY",
    "1)SKOCZ DO 1",
    "1)SKOCZ DO 2\n2)SKOCZ DO 1",
    "1)1)1)1)I=1",
    "99999999999999999999)I=1",
    "-1)I=1",
    "*)*)*)I=1",
    "PODPROGRAM:F(X)\nX=F(X)\nWROC",
    "PODPROGRAM:F(X)\nF()=F(X)\nWROC\nKONIEC:0",
    "PODPROGRAM:F(X)\nCALKOWITE:F,X\nF()=F(X)+1\nWROC\nI=F(1)",
    "PODPROGRAM:F(X)\nUŁAMKOWE:F,X\nF()=F(X-1)+F(X+1)\nWROC\nA=F(1)",
    "PODPROGRAM:F(X)\nUŁAMKOWE:F,X\nF()=F(X)\nWROC\nKONIEC:0",
    "A=F(F(F(F(F(F(F(F(F(F(1)))))))))))",
    "F(X)=F(X)",
    "F(X)=G(X)\nG(X)=F(X)\nA=F(1)",
    "F()=F()\nA=F()",
    "OBLICZ F(1)",
    "WYKONAJ F",
    "TEKST :\n\n\n",
    "TEKST",
    "TEKST :AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
    "DRUKUJ(8)\nTEKST:",
    "OPISZ PROGRAM",
    "NIWELUJ",
    "TASMA 99999999",
    "TASMA -1",
    "CZYTAJ TASMA 5",
    "PISZ TASMA 5",
    "BLOK(10):A\nPISZ NA BEBEN OD 0 : *A\nCZYTAJ Z BEBNA OD 5 : *A",
    "BLOK(10):A\nPISZ NA BEBEN OD 8388600 : *A,*A\nCZYTAJ Z BEBNA OD 0 : *A",
    "BLOK(10):A\nBLOK(10):A",
    "BLOK(10):A,A,A,A,A,A,A,A,A,A",
    "BLOK(*):A",
    "BLOK():A",
    "BLOK:A",
    "BLOK(1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20):A",
    "BLOK(4294967296):A",
    "BLOK(65536,65536):A",
    "BLOK(2048,2048,2048):A",
    "BLOK(10):A\nA(10)=1\nA(11)=1\nA(-1)=1",
    "BLOK(10):A\nPOWTORZ:I=0(1)10\nA(I)=A(I)+1",
    "BLOK(10):A\nPOWTORZ:I=0(1)99999999999\nA(I)=A(I)+1",
    "BLOK(10):A\nPOWTORZ:I=0(8388607)99999999999\nA(I)=A(I)+1",
    "BLOK(3,3):A\nA(I,J)=A(J,I)",
    "BLOK(3,3):A\nA(1)=A(1,1,1)",
    "BLOK(3,3):A\nA(8388607,8388607)=1",
    "STRUKTURA(3):A\nA(4)=1",
    "CALKOWITE:A\nA=1.5",
    "CALKOWITE:A,A",
    "CALKOWITE:A\nUŁAMKOWE:A",
    "CALKOWITE:",
    "CALKOWITE:A(5)\nA(6)=1",
    "CALKOWITE:A(8388607,8388607,8388607)",
    "CALKOWITE:A(3)\nCALKOWITE:B(A(1))",
    "UŁAMKOWE:A(99999,99999)\nA(1,1)=1",
    "TABLICA OKTALNA(8388607):T",
    "TABLICA OKTALNA(3):T\nT(4)=1",
    "TABLICA OKTALNA(3):T\nT(1)=77777777777777777777",
    "OKTALNIE:A",
    "I=00000000000000000000000000000000",
    "I=0B1",
    "I=1_000",
    "I=(((((((((((((((((((((((((((((((((((((((((((((((((((1)))))))))))))))))))))))))))))))))))))))))))))))))))",
    "A=1+-+-+-+-+-+-+-+-+-+-+-+-+-+-1",
    "A=(",
    "A=)",
    "A=()",
    "A=(1",
    "A=1)",
    "A=1+",
    "A=+",
    "A=◊",
    "A=1◊◊2",
    "A=1 2 3",
    "A=1,2",
    "A==1",
    "=1",
    "A=",
    "A",
    ")",
    "(",
    ":",
    ";",
    ",",
    "*",
    "◊",
    "\"",
    "\u{0}",
    "\u{1b}[31m",
    "\u{feff}",
    "ĄĘŚĆŻŹÓŁŃ",
    "😀😀😀",
];

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd {
            let p = e.unwrap().path();
            if p.is_dir() {
                collect(&p, out);
            } else if p.to_string_lossy().ends_with(".sako.md") {
                out.push(p);
            }
        }
    }
}

/// Program z danymi wejściowymi do mutacji.
#[derive(Clone)]
struct Seed {
    code: String,
    data: String,
}

fn load_seeds() -> Vec<Seed> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/from-books");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    let mut seeds = Vec::new();
    for f in files {
        let Ok(tf) = sako_testfile::parse(&std::fs::read_to_string(&f).unwrap()) else {
            continue;
        };
        for c in tf.cases {
            seeds.push(Seed {
                code: c.kod,
                data: c.dane.unwrap_or_default(),
            });
        }
    }
    seeds
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

/// Granice liczb (ciągów cyfr) w tekście.
fn number_spans(t: &[char]) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    let mut i = 0;
    while i < t.len() {
        if is_digit(t[i]) {
            let s = i;
            while i < t.len() && (is_digit(t[i]) || t[i] == '.') {
                i += 1;
            }
            v.push((s, i));
        } else {
            i += 1;
        }
    }
    v
}

fn line_starts(t: &[char]) -> Vec<usize> {
    let mut v = vec![0];
    for (i, &c) in t.iter().enumerate() {
        if c == '\n' {
            v.push(i + 1);
        }
    }
    v
}

fn splice(t: &mut Vec<char>, a: usize, b: usize, with: &str) {
    let a = a.min(t.len());
    let b = b.clamp(a, t.len());
    t.splice(a..b, with.chars());
}

/// Jedna mutacja tekstu (programu albo danych).
fn mutate_once(rng: &mut Rng, t: &mut Vec<char>) {
    let alphabet: Vec<char> = "0123456789 \n:;,.()*+-/◊=<>])ABIXE'\"\t".chars().collect();
    match rng.below(16) {
        0 => {
            // usunięcie znaków
            if !t.is_empty() {
                let a = rng.below(t.len());
                let n = 1 + rng.below(8);
                splice(t, a, a + n, "");
            }
        }
        1 => {
            // duplikacja fragmentu
            if !t.is_empty() {
                let a = rng.below(t.len());
                let b = (a + 1 + rng.below(40)).min(t.len());
                let frag: String = t[a..b].iter().collect();
                splice(t, a, a, &frag);
            }
        }
        2 => {
            // zamiana znaku
            if !t.is_empty() {
                let a = rng.below(t.len());
                t[a] = *rng.pick(&alphabet);
            }
        }
        3 => {
            // usunięcie wiersza
            let ls = line_starts(t);
            let k = rng.below(ls.len());
            let end = ls.get(k + 1).copied().unwrap_or(t.len());
            splice(t, ls[k], end, "");
        }
        4 => {
            // duplikacja wiersza (kilka razy)
            let ls = line_starts(t);
            let k = rng.below(ls.len());
            let end = ls.get(k + 1).copied().unwrap_or(t.len());
            let mut line: String = t[ls[k]..end].iter().collect();
            if !line.ends_with('\n') {
                line.push('\n');
            }
            let reps = 1 + rng.below(5);
            splice(t, ls[k], ls[k], &line.repeat(reps));
        }
        5 => {
            // zamiana dwóch wierszy
            let ls = line_starts(t);
            if ls.len() > 2 {
                let (a, b) = (rng.below(ls.len() - 1), rng.below(ls.len() - 1));
                if a != b {
                    let (a, b) = (a.min(b), a.max(b));
                    let la: String = t[ls[a]..ls[a + 1]].iter().collect();
                    let lb: String = t[ls[b]..ls[b + 1]].iter().collect();
                    splice(t, ls[b], ls[b + 1], &la);
                    splice(t, ls[a], ls[a + 1], &lb);
                }
            }
        }
        6 | 7 => {
            // liczba skrajna w miejsce liczby
            let sp = number_spans(t);
            let n = *rng.pick(EXTREME_NUMBERS);
            if sp.is_empty() {
                let a = rng.below(t.len() + 1);
                splice(t, a, a, n);
            } else {
                let (a, b) = *rng.pick(&sp);
                splice(t, a, b, n);
            }
        }
        8 => {
            // liczba +-1 lub *10
            let sp = number_spans(t);
            if !sp.is_empty() {
                let (a, b) = *rng.pick(&sp);
                let s: String = t[a..b].iter().collect();
                let r = match rng.below(3) {
                    0 => format!("{s}0000000000"),
                    1 => format!("-{s}"),
                    _ => format!("{s}E{}", *rng.pick(&["99", "-99", "999", "9999999999"])),
                };
                splice(t, a, b, &r);
            }
        }
        9 | 10 => {
            // wstawienie wiersza-fragmentu na początek wiersza
            let ls = line_starts(t);
            let k = rng.below(ls.len());
            let mut s = rng.pick(SNIPPETS).to_string();
            s.push('\n');
            splice(t, ls[k], ls[k], &s);
        }
        11 => {
            // głębokie nawiasy w miejscu
            let d = *rng.pick(&[10usize, 100, 1000, 1000, 10000, 100000]);
            let kind = rng.below(3);
            let s = match kind {
                0 => format!("{}1{}", "(".repeat(d), ")".repeat(d)),
                1 => "(".repeat(d),
                _ => format!("{}1", "-(".repeat(d)),
            };
            let a = rng.below(t.len() + 1);
            splice(t, a, a, &format!("A={s}\n"));
        }
        12 => {
            // długi wiersz
            let n = *rng.pick(&[1000usize, 1000, 10_000, 100_000]);
            let unit = *rng.pick(&["A+", "1", " ", ",", "(", "9", "A(1)*", "TEKST "]);
            let a = rng.below(t.len() + 1);
            splice(t, a, a, &format!("{}\n", unit.repeat(n)));
        }
        13 => {
            // złożenie wywołań rekurencyjnych/długich łańcuchów
            let n = *rng.pick(&[100usize, 1000, 5000, 100_000]);
            let s = match rng.below(3) {
                0 => format!("A={}1{}", "F(".repeat(n), ")".repeat(n)),
                1 => format!("A=1{}", "+1".repeat(n)),
                _ => format!("A=1{}", "*A".repeat(n)),
            };
            let a = rng.below(t.len() + 1);
            splice(t, a, a, &format!("{s}\n"));
        }
        14 => {
            // obcięcie
            let a = rng.below(t.len() + 1);
            t.truncate(a);
        }
        _ => {
            // wstawienie losowych znaków
            let a = rng.below(t.len() + 1);
            let n = 1 + rng.below(6);
            let s: String = (0..n).map(|_| *rng.pick(&alphabet)).collect();
            splice(t, a, a, &s);
        }
    }
}

fn mutate(rng: &mut Rng, text: &str) -> String {
    let mut t: Vec<char> = text.chars().collect();
    let n = 1 + rng.below(4);
    for _ in 0..n {
        mutate_once(rng, &mut t);
    }
    t.into_iter().collect()
}

/// Wejście jednego przypadku.
struct Case {
    code: String,
    data: String,
    max_steps: u64,
    keys: Vec<u8>,
    key_text: String,
}

fn make_case(rng: &mut Rng, seeds: &[Seed]) -> Case {
    let seed = rng.pick(seeds).clone();
    let (code, data) = match rng.below(10) {
        0 => {
            // sam fragment do wypełnienia
            let n = 1 + rng.below(4);
            let code: Vec<&str> = (0..n).map(|_| *rng.pick(SNIPPETS)).collect();
            (code.join("\n"), seed.data)
        }
        1 => (seed.code, mutate(rng, &seed.data)),
        2 => {
            // sklejenie dwóch programów
            let o = rng.pick(seeds);
            (format!("{}\n{}", seed.code, o.code), seed.data)
        }
        _ => (mutate(rng, &seed.code), seed.data),
    };
    let max_steps = *rng.pick(&[0u64, 1, 10, 1000, 20_000, 20_000, 200_000, u64::MAX]);
    let keys: Vec<u8> = (0..rng.below(6)).map(|_| rng.below(256) as u8).collect();
    let key_text = mutate(rng, "1,2,3-5,23,24,300,-1,99999999999999999999");
    Case {
        code,
        data,
        max_steps: max_steps.min(300_000),
        keys,
        key_text,
    }
}

/// Wykonuje przypadek; błędy (translacji, wykonania) są dozwolone, panic nie.
fn run_case(c: &Case, stats: &mut [u32; 4]) {
    let _ = parse_key_list(&c.key_text);
    stats[0] += 1;
    let Ok(prog) = parse_program(&c.code) else {
        return;
    };
    stats[1] += 1;
    let Ok(mut it) = Interp::new(&prog) else {
        return;
    };
    stats[2] += 1;
    it.set_max_steps(c.max_steps);
    it.set_default_keys(&c.keys);
    let mut input = StringInput::new(&c.data);
    let mut out = CappedOut { len: 0 };
    if it.run(&mut input as &mut dyn Input, &mut out).is_ok() {
        stats[3] += 1;
    }
}

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn show(c: &Case, seed: u64) -> String {
    let cut = |s: &str| -> String {
        if s.len() > 600 {
            let mut e = 600;
            while !s.is_char_boundary(e) {
                e -= 1;
            }
            format!("{}… ({} bajtów)", &s[..e], s.len())
        } else {
            s.to_string()
        }
    };
    format!(
        "ziarno {seed}, max_steps {}, klucze {:?}, key_text {:?}\n--- kod ---\n{}\n--- dane ---\n{}\n---",
        c.max_steps,
        c.keys,
        c.key_text,
        cut(&c.code),
        cut(&c.data)
    )
}

#[test]
fn mutated_programs_never_crash() {
    let iters = env_u64("SAKO_FUZZ_ITERS", 500);
    let base = env_u64("SAKO_FUZZ_SEED", 1);
    let seeds = load_seeds();
    assert!(!seeds.is_empty());

    // Ciche panic: zbieramy je sami.
    std::panic::set_hook(Box::new(|_| {}));
    let mut failures: Vec<String> = Vec::new();
    let mut stats = [0u32; 4];
    for i in 0..iters {
        let seed = base.wrapping_add(i);
        let mut rng = Rng::new(seed);
        let case = make_case(&mut rng, &seeds);
        if std::env::var("SAKO_FUZZ_TRACE").is_ok() {
            eprintln!("{}", show(&case, seed));
        }
        let t0 = std::time::Instant::now();
        let res = catch_unwind(AssertUnwindSafe(|| run_case(&case, &mut stats)));
        if t0.elapsed().as_secs_f64() > 1.0 {
            eprintln!("WOLNY ({:?}): {}", t0.elapsed(), show(&case, seed));
        }
        if let Err(p) = res {
            let msg = p
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            failures.push(format!("PANIC: {msg}\n{}", show(&case, seed)));
            if failures.len() >= 20 {
                break;
            }
        }
    }
    let _ = std::panic::take_hook();
    eprintln!(
        "iteracji {}, parsuje się {}, przechodzi analizę {}, kończy się poprawnie {}",
        stats[0], stats[1], stats[2], stats[3]
    );
    assert!(
        failures.is_empty(),
        "{} paniki:\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}

/// Ogromne bloki muszą dać błąd (limit pamięci), a nie zjeść RAM (zadanie 3).
#[test]
fn huge_allocations_are_errors() {
    for snippet in [
        "BLOK(8388607,8388607):A",
        "BLOK(8388607):A",
        "BLOK(4294967295,4294967295,4294967295):A",
        "BLOK(8388607,8388607,8388607,8388607,8388607,8388607,8388607,8388607):A",
        "BLOK(2048,2048,2048):A,B,C",
        "CALKOWITE:A(8388607,8388607)",
        "STRUKTURA(8388607):A",
    ] {
        let src = format!("PROBLEM:SAKO,PROGRAM.\nTRANSLACJA\n{snippet}\nSTOP\nKONIEC:0\n");
        let (_, r) = sako::interp::run_source(&src, "");
        assert!(r.is_err(), "{snippet:?} powinno dać błąd (limit pamięci)");
    }
}

/// Poprawne programy wymierzone w znane słabe punkty: rekurencja, głębokie wyrażenia, skoki,
/// ogromne bloki, `TEKST WIERSZY`, bęben, skrajne liczby.
#[test]
fn crafted_programs_never_crash() {
    let head = "PROBLEM:SAKO,PROGRAM.\nTRANSLACJA\n";
    let mut progs: Vec<String> = Vec::new();
    let deep = |n: usize| format!("{}1{}", "(".repeat(n), ")".repeat(n));
    for n in [10usize, 1000, 100_000] {
        progs.push(format!(
            "{head}A={}\nDRUKUJ(3.3):A\nSTOP NASTEPNY\nKONIEC:0\n",
            deep(n)
        ));
        progs.push(format!(
            "{head}A={}1\nDRUKUJ(3.3):A\nSTOP NASTEPNY\nKONIEC:0\n",
            "-(".repeat(n)
        ));
        progs.push(format!(
            "{head}A=1{}\nDRUKUJ(3.3):A\nSTOP NASTEPNY\nKONIEC:0\n",
            "+1".repeat(n)
        ));
        progs.push(format!(
            "{head}A=1{}\nDRUKUJ(3.3):A\nSTOP NASTEPNY\nKONIEC:0\n",
            "◊2◊3+1".repeat(n)
        ));
    }
    // Rekurencja podprogramu (bez końca i z głębokością zależną od danych).
    progs.push(format!(
        "{head}CALKOWITE:I,F\nI=F(1)\nDRUKUJ(5):I\nSTOP\nPODPROGRAM:F(X)\nCALKOWITE:F,X\nF()=F(X+1)\nWROC\nKONIEC:0\n"
    ));
    progs.push(format!(
        "{head}CALKOWITE:I,F\nCZYTAJ:I\nI=F(I)\nDRUKUJ(5):I\nSTOP\nPODPROGRAM:F(X)\nCALKOWITE:F,X\nGDY X=0:NASTEPNY,INACZEJ 1\nF()=0\nWROC\n1)F()=F(X-1)+1\nWROC\nKONIEC:0\n"
    ));
    progs.push(format!(
        "{head}A=G(1)\nSTOP\nPODPROGRAM:G(X)\nG()=G(X)+G(X)\nWROC\nKONIEC:0\n"
    ));
    // Funkcja zdaniowa rekurencyjna.
    progs.push(format!(
        "{head}F(X)=F(X)+1\nA=F(1)\nSTOP NASTEPNY\nKONIEC:0\n"
    ));
    // Skoki.
    progs.push(format!("{head}1)SKOCZ DO 1\nKONIEC:0\n"));
    progs.push(format!("{head}SKOCZ DO 7\nKONIEC:0\n"));
    progs.push(format!(
        "{head}CALKOWITE:I\nI=99999\nSKOCZ WEDLUG I : 1,2\n1)STOP NASTEPNY\n2)STOP NASTEPNY\nKONIEC:0\n"
    ));
    progs.push(format!(
        "{head}CALKOWITE:I\nI=-5\nSKOCZ WEDLUG I : 1,2\n1)STOP NASTEPNY\n2)STOP NASTEPNY\nKONIEC:0\n"
    ));
    progs.push(format!(
        "{head}CALKOWITE:I\nI=-8388608\nSKOCZ WEDLUG I : 1,2\n1)STOP NASTEPNY\n2)STOP NASTEPNY\nKONIEC:0\n"
    ));
    progs.push(format!("{head}IDZ DO ROZDZIALU 5\nKONIEC:0\n"));
    progs.push(format!(
        "{head}ROZDZIAL:1\nIDZ DO ROZDZIALU 1\nROZDZIAL:2\nSTOP NASTEPNY\nKONIEC:1\n"
    ));
    // Ogromne bloki, tablice, pętle.
    for dims in [
        "8388607,8388607",
        "8388607",
        "4294967295,4294967295,4294967295",
        "99999999999999999999",
        "2048,2048,2048",
        "65536,65536",
    ] {
        progs.push(format!(
            "{head}BLOK({dims}):A\nA(1)=1\nSTOP NASTEPNY\nKONIEC:0\n"
        ));
        progs.push(format!(
            "{head}CALKOWITE:A({dims})\nA(1)=1\nSTOP NASTEPNY\nKONIEC:0\n"
        ));
        progs.push(format!(
            "{head}TABLICA({dims}):A\nSTOP NASTEPNY\nKONIEC:0\n"
        ));
    }
    progs.push(format!(
        "{head}TEKST WIERSZY 8388607:\nabc\nSTOP NASTEPNY\nKONIEC:0\n"
    ));
    progs.push(format!(
        "{head}TEKST WIERSZY 99999999999999999999:\nabc\nSTOP NASTEPNY\nKONIEC:0\n"
    ));
    progs.push(format!(
        "{head}SPACJA 99999999999999999999\nSTOP NASTEPNY\nKONIEC:0\n"
    ));
    progs.push(format!(
        "{head}LINIA 99999999999999999999\nSTOP NASTEPNY\nKONIEC:0\n"
    ));
    // Arytmetyka na granicach.
    for e in [
        "8388607+8388607",
        "-8388608-8388608",
        "8388607*8388607",
        "-8388608*-8388608",
        "-8388608/-1",
        "5/0",
        "5-5/0",
        "0-(-8388608)",
        "8388607**8388607",
        "(-8388608)**2",
        "2**-1",
        "2**99999999999999999999",
    ] {
        progs.push(format!(
            "{head}CALKOWITE:I,J\nI=8388607\nJ={e}\nDRUKUJ(10):J\nSTOP NASTEPNY\nKONIEC:0\n"
        ));
        progs.push(format!(
            "{head}A={e}\nDRUKUJ(3.3):A\nSTOP NASTEPNY\nKONIEC:0\n"
        ));
    }
    for e in [
        "1E999",
        "1E-999",
        "99999999999999999999",
        "99999999999999999999.99999999999999999999",
        "1E38*1E38",
        "LN(0)",
        "PWK(-1)",
        "EXP(1000)",
        "SIN(1E30)",
        "ATG(1E38)",
        "0/0",
        "1/0.0000000000000001",
    ] {
        progs.push(format!(
            "{head}A={e}\nDRUKUJ(3.3):A\nDRUKUJ(99.99):A\nDRUKUJ(0.0):A\nSTOP NASTEPNY\nKONIEC:0\n"
        ));
    }
    // Pętle z krokiem 0, ujemnym i ogromnym.
    for l in [
        "I=0(0)10",
        "I=0(1)-1",
        "I=8388607(8388607)8388607",
        "I=-8388608(-1)8388607",
        "I=0(1)8388607",
        "I=-8388608(1)8388607",
    ] {
        progs.push(format!(
            "{head}CALKOWITE:I,S\n*)S=S+1\nPOWTORZ:{l}\nSTOP NASTEPNY\nKONIEC:0\n"
        ));
    }
    // Indeksy poza zakresem.
    for ix in ["0", "-1", "11", "8388607", "-8388608"] {
        progs.push(format!(
            "{head}BLOK(10):A\nCALKOWITE:I\nI={ix}\nA(I)=1\nA(I,I)=2\nSTOP NASTEPNY\nKONIEC:0\n"
        ));
    }
    // Bęben poza zakresem.
    for n in ["0", "-1", "99999", "8388607", "99999999999999999999"] {
        progs.push(format!(
            "{head}BLOK(10):A\nPISZ NA BEBEN OD {n}:*A\nSTOP NASTEPNY\nKONIEC:0\n"
        ));
        progs.push(format!(
            "{head}BLOK(10):A\nPISZ NA BEBEN OD {n}:*A\nCZYTAJ Z BEBNA OD {n}:*A\nSTOP NASTEPNY\nKONIEC:0\n"
        ));
    }

    std::panic::set_hook(Box::new(|_| {}));
    let mut failures = Vec::new();
    let mut stats = [0u32; 4];
    for p in &progs {
        let case = Case {
            code: p.clone(),
            data: "5\n3\n".into(),
            max_steps: 200_000,
            keys: vec![],
            key_text: String::new(),
        };
        let r = catch_unwind(AssertUnwindSafe(|| run_case(&case, &mut stats)));
        if r.is_err() {
            failures.push(show(&case, 0));
        }
    }
    let _ = std::panic::take_hook();
    eprintln!(
        "programów {}, parsuje się {}, przechodzi analizę {}, kończy się poprawnie {}",
        stats[0], stats[1], stats[2], stats[3]
    );
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}
