//! Interpreter SAKO, kamień M1 (docs/interpreter.md §2.5, §8.2): zdania sterujące,
//! arytmetyka całkowita na [`Int24`], `DRUKUJ (a1)`, `TEKST`, `LINIA`, `SPACJA`, `STRONA`,
//! `CZYTAJ` zmiennych całkowitych.
//!
//! Rdzeń nie używa `std::io`: wejście i wyjście to traity [`Input`] i [`Output`].
//! Wszystko, czego M1 nie umie (arytmetyka ułamkowa, bloki, `POWTORZ`, podprogramy…),
//! kończy wykonanie błędem [`ErrorKind::Unsupported`], odróżnialnym od błędu programu.

mod format;
mod io;

pub use format::fmt_int;
pub use io::{Input, Output, StringInput};

use crate::ast::*;
use crate::kw6;
use crate::lexer::{Keyword, NumKind};
use crate::num::int24::{Int24, OverflowFlag, PowError};
use crate::source::RawLine;
use std::collections::{HashMap, HashSet};
use std::fmt;

/// Wartość na stosie wyrażenia. M2: zamieni się w enum z liczbą ułamkową (Float48).
type Value = Int24;

/// Komunikat dla wszystkiego, co ułamkowe [docs/interpreter.md §8.2: Float48 = M2].
pub const FRACTION_UNSUPPORTED: &str = "nieobsługiwane w M1 (Float48 = M2)";

/// Dojście do `KONIEC` bez `STOP`: traktujemy jak normalne zakończenie (nie błąd).
// PO 3.1 — decyzja: jak `STOP` z przyczyną zakończenia; zmiana na `true` robi z tego błąd.
pub const KONIEC_WITHOUT_STOP_IS_ERROR: bool = false;

/// Domyślny limit kroków (ochrona przed pętlą nieskończoną).
pub const DEFAULT_MAX_STEPS: u64 = 50_000_000;

/// Rodzaj błędu wykonania.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// M1 tego nie umie (to nie jest błąd programu).
    Unsupported,
    /// Błąd programu: typ, etykieta, błąd wykonania z Dodatku H…
    Program,
    /// Przekroczono limit kroków.
    StepLimit,
}

/// Błąd wykonania lub analizy statycznej.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunError {
    pub kind: ErrorKind,
    /// Dwuliterowy kod z Dodatku H (np. `BK`), gdy jest.
    pub code: Option<&'static str>,
    /// Wiersz źródła zdania (0 = nieznany).
    pub line: u32,
    pub message: String,
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "wiersz {}: ", self.line)?;
        if let Some(c) = self.code {
            write!(f, "[{c}] ")?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for RunError {}

/// Jak zakończył się program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Termination {
    /// `STOP` (z etykietą, gdy podana).
    Stop(Option<String>),
    /// `KONIEC`.
    Koniec,
    /// Koniec tekstu programu bez `KONIEC`.
    EndOfText,
}

/// Błąd „miękki” z Dodatku H: program liczy dalej z wartością zastępczą [10 §3.2].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoftError {
    pub code: &'static str,
    pub line: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ty {
    Int,
    Frac,
}

fn key4(n: &Name) -> String {
    n.key4().to_uppercase()
}

fn unsupported(line: u32, what: impl Into<String>) -> RunError {
    RunError {
        kind: ErrorKind::Unsupported,
        code: None,
        line,
        message: what.into(),
    }
}

fn program_error(line: u32, code: Option<&'static str>, msg: impl Into<String>) -> RunError {
    RunError {
        kind: ErrorKind::Program,
        code,
        line,
        message: msg.into(),
    }
}

fn frac_unsupported(line: u32) -> RunError {
    unsupported(line, FRACTION_UNSUPPORTED)
}

/// Interpreter jednego programu.
pub struct Interp<'p> {
    prog: &'p Program,
    /// Klucze (4 znaki) nazw zadeklarowanych `CALKOWITE` [06 §2].
    declared: HashSet<String>,
    /// Klucz etykiety → indeks zdania.
    labels: HashMap<String, usize>,
    vars: HashMap<String, Int24>,
    overflow: OverflowFlag,
    soft_errors: Vec<SoftError>,
    max_steps: u64,
}

impl<'p> Interp<'p> {
    /// Analiza statyczna (deklaracje, etykiety, typy) i przygotowanie do uruchomienia.
    pub fn new(prog: &'p Program) -> Result<Self, RunError> {
        // Zasięg etykiet i typów zależy od rozdziałów i podprogramów (M4) [PO 3.4].
        for s in &prog.sentences {
            if let Stmt::Unsupported {
                kind:
                    UnsupportedKind::Keyword(
                        Keyword::Rozdzial | Keyword::Podprogram | Keyword::KoniecRozdzialu,
                    ),
                ..
            } = &s.node
            {
                return Err(unsupported(
                    s.line,
                    "rozdziały i podprogramy: nieobsługiwane w M1 (M4)",
                ));
            }
        }
        let mut declared = HashSet::new();
        for s in &prog.sentences {
            if let Stmt::Calkowite(items) = &s.node {
                for it in items {
                    match it {
                        DeclItem::Var(n) | DeclItem::Block(n) | DeclItem::Func(n) => {
                            declared.insert(key4(n));
                        }
                    }
                }
            }
        }
        // Deklaracja musi poprzedzać użycie [G 65, 06 §2.3].
        let mut used: HashSet<String> = HashSet::new();
        for s in &prog.sentences {
            if let Stmt::Calkowite(items) = &s.node {
                for it in items {
                    let (DeclItem::Var(n) | DeclItem::Block(n) | DeclItem::Func(n)) = it;
                    if used.contains(&key4(n)) {
                        return Err(program_error(
                            s.line,
                            None,
                            format!("CALKOWITE : {n} po użyciu tej nazwy (deklaracja musi poprzedzać użycie)"),
                        ));
                    }
                }
            } else {
                stmt_names(&s.node, &mut used);
            }
        }
        // Etykiety: klucz 4 znaki [G 42], unikalne [05 §1.3].
        let mut labels = HashMap::new();
        for (i, s) in prog.sentences.iter().enumerate() {
            for l in &s.labels {
                if labels.insert(l.key().to_uppercase(), i).is_some() {
                    return Err(program_error(
                        s.line,
                        None,
                        format!("etykieta „{}” zdefiniowana więcej niż raz", l.key()),
                    ));
                }
            }
        }
        let it = Interp {
            prog,
            declared,
            labels,
            vars: HashMap::new(),
            overflow: OverflowFlag::new(),
            soft_errors: Vec::new(),
            max_steps: DEFAULT_MAX_STEPS,
        };
        it.check()?;
        Ok(it)
    }

    /// Zmienia limit kroków.
    pub fn set_max_steps(&mut self, n: u64) {
        self.max_steps = n;
    }

    /// Stan wskaźnika nadmiaru stałoprzecinkowego [03 §7.1].
    pub fn overflow(&self) -> bool {
        self.overflow.is_set()
    }

    /// Błędy miękkie zgłoszone podczas wykonania (komunikatów z gwiazdkami nie drukujemy).
    pub fn soft_errors(&self) -> &[SoftError] {
        &self.soft_errors
    }

    /// Wartość zmiennej całkowitej po wykonaniu (do testów).
    pub fn int_var(&self, name: &str) -> Option<i32> {
        let k: String = name.chars().take(4).collect::<String>().to_uppercase();
        self.vars.get(&k).map(|v| v.to_i32())
    }

    // ---------------------------------------------------------------- analiza statyczna

    fn is_int_name(&self, n: &Name) -> bool {
        self.declared.contains(&key4(n))
    }

    /// Typ wyrażenia; `None` = nieznany. `/` i funkcje elementarne dają ułamkowe.
    /// Pętla po RPN ze stosem typów (bez rekurencji).
    fn type_of(&self, e: &Expr) -> Option<Ty> {
        let mut st: Vec<Option<Ty>> = Vec::new();
        for it in &e.items {
            match it {
                Item::Num(n) => st.push(Some(if n.kind == NumKind::Int {
                    Ty::Int
                } else {
                    Ty::Frac
                })),
                Item::Var(n) => st.push(Some(self.name_ty(n))),
                Item::Index { name, argc } => {
                    st.truncate(st.len().saturating_sub(*argc));
                    st.push(Some(self.name_ty(name)));
                }
                Item::UserCall { name, args } => {
                    let n = args.iter().filter(|a| matches!(a, ArgSpec::Expr)).count();
                    st.truncate(st.len().saturating_sub(n));
                    st.push(Some(self.name_ty(name)));
                }
                Item::Call { func, argc } => {
                    let at = st.len().saturating_sub(*argc);
                    let first = st.get(at).copied().flatten();
                    st.truncate(at);
                    st.push(match func.key3().to_uppercase().as_str() {
                        "DIV" | "MOD" => Some(Ty::Int),
                        "ABS" => first,
                        "SIN" | "COS" | "TG" | "ASN" | "ACS" | "ATG" | "ARC" | "PWK" | "PWS"
                        | "LN" | "EXP" => Some(Ty::Frac),
                        _ => None,
                    });
                }
                Item::Neg { .. } | Item::Pos { .. } => {}
                Item::Bin { op, .. } => {
                    let r = st.pop().flatten();
                    let l = st.pop().flatten();
                    st.push(if *op == BinOp::Div {
                        Some(Ty::Frac)
                    } else {
                        match (l, r) {
                            (Some(Ty::Int), Some(Ty::Int)) => Some(Ty::Int),
                            (Some(Ty::Frac), _) | (_, Some(Ty::Frac)) => Some(Ty::Frac),
                            _ => None,
                        }
                    });
                }
            }
        }
        st.pop().flatten()
    }

    fn name_ty(&self, n: &Name) -> Ty {
        if self.is_int_name(n) {
            Ty::Int
        } else {
            Ty::Frac
        }
    }

    fn need_int(&self, e: &Expr, line: u32, what: &str) -> Result<(), RunError> {
        if self.type_of(e) == Some(Ty::Frac) {
            return Err(program_error(
                line,
                None,
                format!("{what} musi być całkowite, a jest ułamkowe: {e}"),
            ));
        }
        Ok(())
    }

    fn check_target(&self, t: &Target, line: u32) -> Result<(), RunError> {
        if let Target::Label(l) = t {
            if !self.labels.contains_key(&l.key().to_uppercase()) {
                return Err(program_error(
                    line,
                    None,
                    format!("brak zdania z etykietą „{}”", l.key()),
                ));
            }
        }
        Ok(())
    }

    /// Błędy wykrywane przed uruchomieniem: etykiety i typy parametrów [G 111–112, 118–121].
    fn check(&self) -> Result<(), RunError> {
        for s in &self.prog.sentences {
            let line = s.line;
            match &s.node {
                Stmt::SkoczDo(t) => self.check_target(t, line)?,
                Stmt::Gdy { then_, else_, .. } | Stmt::GdyBylNadmiar { then_, else_ } => {
                    self.check_target(then_, line)?;
                    self.check_target(else_, line)?;
                }
                Stmt::SkoczWedlug { index, targets } => {
                    self.need_int(index, line, "numer w SKOCZ WEDLUG")?;
                    for t in targets {
                        self.check_target(t, line)?;
                    }
                }
                Stmt::Drukuj { params, items } => {
                    for p in params {
                        self.need_int(p, line, "parametr DRUKUJ")?;
                    }
                    if params.len() == 1 {
                        for it in items {
                            self.need_int(it, line, "wartość drukowana przez DRUKUJ (a1)")?;
                        }
                    }
                }
                Stmt::Linia(Some(e)) => self.need_int(e, line, "argument LINIA")?,
                Stmt::Spacja(Some(e)) => self.need_int(e, line, "argument SPACJA")?,
                _ => {}
            }
        }
        Ok(())
    }

    // ---------------------------------------------------------------- wartości

    /// Wartość wyrażenia: pętla po RPN ze stosem wartości (bez rekurencji).
    /// M2: tu pojawi się wartość ułamkowa; stos jest już stosem [`Value`].
    fn eval(&mut self, e: &Expr, line: u32) -> Result<Value, RunError> {
        let mut st: Vec<Value> = Vec::with_capacity(8);
        for it in &e.items {
            match it {
                Item::Num(n) => {
                    if n.kind != NumKind::Int {
                        return Err(frac_unsupported(line));
                    }
                    // Za długi zapis nie mieści się w i64: i tak jest nadmiarem.
                    let v = n.text.parse::<i64>().unwrap_or(i64::MAX);
                    st.push(self.overflow.absorb(Int24::from_i64(v)));
                }
                Item::Var(n) => {
                    if !self.is_int_name(n) {
                        return Err(frac_unsupported(line));
                    }
                    // Zmienna bez wartości: oryginał daje wartość przypadkową [G 58]; przyjmujemy 0.
                    st.push(self.vars.get(&key4(n)).copied().unwrap_or(Int24::ZERO));
                }
                Item::Index { .. } => {
                    return Err(unsupported(line, "elementy bloków: nieobsługiwane w M1"))
                }
                Item::UserCall { .. } => {
                    return Err(unsupported(
                        line,
                        "funkcje definiowane: nieobsługiwane w M1",
                    ))
                }
                Item::Neg { .. } => {
                    let v = st.pop().expect("RPN: brak operandu");
                    st.push(self.overflow.absorb(v.neg()));
                }
                Item::Pos { .. } => {}
                Item::Call { func, argc } => {
                    let at = st.len() - argc;
                    let v = self.eval_call(func, &st[at..], line)?;
                    st.truncate(at);
                    st.push(v);
                }
                Item::Bin { op, .. } => {
                    if *op == BinOp::Div {
                        return Err(frac_unsupported(line));
                    }
                    let b = st.pop().expect("RPN: brak operandu");
                    let a = st.pop().expect("RPN: brak operandu");
                    st.push(match op {
                        BinOp::Add => self.overflow.absorb(a.add(b)),
                        BinOp::Sub => self.overflow.absorb(a.sub(b)),
                        BinOp::Mul => self.overflow.absorb(a.mul(b)),
                        BinOp::Pow => match a.pow(b) {
                            Ok(r) => self.overflow.absorb(r),
                            // Ujemny wykładnik: błąd UW, wynik = podstawa, liczy dalej [03 §6.1, G 389].
                            Err(PowError::NegativeExponent) => {
                                self.soft_errors.push(SoftError { code: "UW", line });
                                a
                            }
                        },
                        BinOp::Div => unreachable!(),
                    });
                }
            }
        }
        Ok(st.pop().expect("RPN: puste wyrażenie"))
    }

    /// Funkcja standardowa na już obliczonych argumentach.
    fn eval_call(&mut self, func: &Name, args: &[Value], line: u32) -> Result<Value, RunError> {
        let key = func.key3().to_uppercase();
        let want = match key.as_str() {
            "DIV" | "MOD" => 2,
            "ABS" => 1,
            _ => {
                return Err(unsupported(
                    line,
                    format!("funkcja {key}: nieobsługiwana w M1"),
                ))
            }
        };
        if args.len() != want {
            return Err(program_error(
                line,
                None,
                format!("funkcja {key} wymaga {want} argumentów"),
            ));
        }
        let a = args[0];
        if want == 1 {
            return Ok(self.overflow.absorb(a.abs()));
        }
        let b = args[1];
        // Dzielenie przez zero: nadmiar i wartość 0 [G 303].
        Ok(self.overflow.absorb(if key == "DIV" {
            a.div_int(b)
        } else {
            a.mod_int(b)
        }))
    }

    // ---------------------------------------------------------------- wykonanie

    /// Wykonuje program od początku.
    pub fn run(
        &mut self,
        input: &mut dyn Input,
        out: &mut dyn Output,
    ) -> Result<Termination, RunError> {
        let prog = self.prog;
        let n = prog.sentences.len();
        let mut pc = 0usize;
        let mut steps = 0u64;
        while pc < n {
            steps += 1;
            if steps > self.max_steps {
                return Err(RunError {
                    kind: ErrorKind::StepLimit,
                    code: None,
                    line: prog.sentences[pc].line,
                    message: format!("przekroczono limit {} kroków", self.max_steps),
                });
            }
            let s = &prog.sentences[pc];
            let line = s.line;
            if s.conditional {
                return Err(unsupported(
                    line,
                    "translacja warunkowa (apostrof): nieobsługiwana w M1",
                ));
            }
            let mut next = pc + 1;
            match &s.node {
                Stmt::Assign { target, value } => match target {
                    LValue::Var(name) if self.is_int_name(name) => {
                        let v = self.eval(value, line)?;
                        self.vars.insert(key4(name), v);
                    }
                    LValue::Var(_) => return Err(frac_unsupported(line)),
                    LValue::Elem { .. } => {
                        return Err(unsupported(line, "elementy bloków: nieobsługiwane w M1"))
                    }
                },
                Stmt::AssignMulti { .. } => {
                    return Err(unsupported(
                        line,
                        "przypisanie wielokrotne (bloki = M3): nieobsługiwane w M1",
                    ))
                }
                Stmt::SkoczDo(t) => next = self.resolve(t, pc),
                Stmt::SkoczWedlug { index, targets } => {
                    let i = self.eval(index, line)?.to_i32();
                    // Numeracja od 0; poza zakresem błąd [05 §5, PO 3.3: 0..n, błąd poza].
                    let t = usize::try_from(i).ok().and_then(|i| targets.get(i));
                    match t {
                        Some(t) => next = self.resolve(t, pc),
                        None => {
                            return Err(program_error(
                                line,
                                None,
                                format!(
                                    "SKOCZ WEDLUG: numer {i} poza zakresem 0..{} (przyczyna 511)",
                                    targets.len().saturating_sub(1)
                                ),
                            ))
                        }
                    }
                }
                Stmt::Gdy {
                    rel,
                    left,
                    right,
                    then_,
                    else_,
                } => {
                    // Najpierw a, potem b [G 85]; dwa zera: `>` fałsz, `=` prawda [G 85, 87].
                    let a = self.eval(left, line)?;
                    let b = self.eval(right, line)?;
                    let yes = match rel {
                        Rel::Greater => a > b,
                        Rel::Equal => a == b,
                    };
                    next = self.resolve(if yes { then_ } else { else_ }, pc);
                }
                // Bada i kasuje wskaźnik nadmiaru; tylko to zdanie go kasuje [G 104, 03 §7.1].
                Stmt::GdyBylNadmiar { then_, else_ } => {
                    let yes = self.overflow.test_and_clear();
                    next = self.resolve(if yes { then_ } else { else_ }, pc);
                }
                Stmt::Stop(t) => {
                    let label = match t {
                        Some(Target::Label(l)) => Some(l.text.clone()),
                        Some(Target::Next) => Some("NASTEPNY".to_string()),
                        None => None,
                    };
                    return Ok(Termination::Stop(label));
                }
                Stmt::Koniec(_) => {
                    if KONIEC_WITHOUT_STOP_IS_ERROR {
                        return Err(program_error(line, None, "KONIEC bez STOP (PO 3.1)"));
                    }
                    return Ok(Termination::Koniec);
                }
                Stmt::Calkowite(_) => {}
                Stmt::Drukuj { params, items } => {
                    if params.len() != 1 {
                        return Err(unsupported(
                            line,
                            "DRUKUJ (a1,a2[,a3]) ułamkowe: nieobsługiwane w M1 (Float48 = M2)",
                        ));
                    }
                    // Parametr liczymy przed każdym wydrukiem [07 §8.4].
                    for it in items {
                        let a1 = self.eval(&params[0], line)?;
                        let x = self.eval(it, line)?;
                        out.put_str(&fmt_int(x, a1));
                    }
                }
                Stmt::Tekst { lines } => {
                    for l in lines {
                        out.put_str(trim_insignificant(&l.text));
                    }
                }
                Stmt::TekstWierszy { lines, .. } => put_lines_verbatim(out, lines),
                Stmt::Linia(arg) => {
                    let n = self.count_arg(arg.as_ref(), line)?;
                    if n == 0 {
                        out.put_str("\r"); // LINIA 0 = CR bez NL [G 120]
                    } else {
                        out.put_str(&"\n".repeat(n));
                    }
                }
                Stmt::Spacja(arg) => {
                    let n = self.count_arg(arg.as_ref(), line)?;
                    out.put_str(&" ".repeat(n));
                }
                Stmt::Strona => out.put_str("\x0c"),
                Stmt::Czytaj(items) => {
                    for it in items {
                        match it {
                            ReadItem::Var(LValue::Var(name)) if self.is_int_name(name) => {
                                let v = read_int(input, line, &mut self.soft_errors)?;
                                self.vars.insert(key4(name), v);
                            }
                            ReadItem::Var(LValue::Var(_)) => return Err(frac_unsupported(line)),
                            _ => {
                                return Err(unsupported(line, "CZYTAJ bloków: nieobsługiwane w M1"))
                            }
                        }
                    }
                }
                Stmt::Powtorz { .. } | Stmt::Blok { .. } | Stmt::Unsupported { .. } => {
                    return Err(unsupported(
                        line,
                        format!("zdanie {} nieobsługiwane w M1", stmt_name(&s.node)),
                    ))
                }
            }
            pc = next;
        }
        Ok(Termination::EndOfText)
    }

    fn resolve(&self, t: &Target, pc: usize) -> usize {
        match t {
            Target::Next => pc + 1,
            // Istnienie etykiet sprawdza `check`.
            Target::Label(l) => self.labels[&l.key().to_uppercase()],
        }
    }

    /// Liczba powtórzeń dla `SPACJA`/`LINIA`: wartość bezwzględna argumentu, domyślnie 1 [G 118, 120].
    fn count_arg(&mut self, arg: Option<&Expr>, line: u32) -> Result<usize, RunError> {
        Ok(match arg {
            None => 1,
            Some(e) => self.eval(e, line)?.to_i32().unsigned_abs() as usize,
        })
    }
}

/// Nazwy zmiennych, bloków i funkcji definiowanych użyte w zdaniu (do kontroli kolejności deklaracji).
fn stmt_names(s: &Stmt, out: &mut HashSet<String>) {
    fn expr(e: &Expr, out: &mut HashSet<String>) {
        for it in &e.items {
            match it {
                Item::Var(n) | Item::Index { name: n, .. } | Item::UserCall { name: n, .. } => {
                    out.insert(key4(n));
                }
                _ => {}
            }
        }
    }
    fn lvalue(l: &LValue, out: &mut HashSet<String>) {
        match l {
            LValue::Var(n) => {
                out.insert(key4(n));
            }
            LValue::Elem { name, indices } => {
                out.insert(key4(name));
                indices.iter().for_each(|a| expr(a, out));
            }
        }
    }
    match s {
        Stmt::Assign { target, value } => {
            lvalue(target, out);
            expr(value, out);
        }
        Stmt::SkoczWedlug { index, .. } => expr(index, out),
        Stmt::Gdy { left, right, .. } => {
            expr(left, out);
            expr(right, out);
        }
        Stmt::Drukuj { params, items } => params.iter().chain(items).for_each(|e| expr(e, out)),
        Stmt::Linia(Some(e)) | Stmt::Spacja(Some(e)) => expr(e, out),
        Stmt::Czytaj(items) => {
            for it in items {
                match it {
                    ReadItem::Var(l) => lvalue(l, out),
                    ReadItem::Block(n) => {
                        out.insert(key4(n));
                    }
                }
            }
        }
        _ => {}
    }
}

fn stmt_name(s: &Stmt) -> String {
    match s {
        Stmt::Powtorz { .. } => "POWTORZ".into(),
        Stmt::Blok { .. } => "BLOK".into(),
        Stmt::Unsupported { kind, .. } => format!("{kind:?}"),
        _ => "?".into(),
    }
}

/// `TEKST`: pomijane znaki nieistotne z początku i końca wiersza, wewnątrz zostają [G 123].
/// Klasa „nieistotne” wg tabeli KW6 (`kw6::class`), 07 §8.4; tabulator nie jest znakiem KW6.
fn trim_insignificant(s: &str) -> &str {
    s.trim_matches(|c| kw6::from_char(c).map(kw6::class) == Some(kw6::CharClass::Insignificant))
}

/// `TEKST WIERSZY n`: wszystkie znaki, każdy wiersz kończy NL [G 125].
fn put_lines_verbatim(out: &mut dyn Output, lines: &[RawLine]) {
    for l in lines {
        out.put_str(&l.text);
        out.put_str("\n");
    }
}

/// `CZYTAJ` zmiennej całkowitej: pierwsza liczba z wiersza, reszta pomijana; komentarz od litery
/// do `=`, `:` lub końca wiersza [07 §4.1–4.2, G 129–130]. Wiersze bez liczby pomijamy.
///
/// `BC` (błędna postać liczby) to błąd miękki jak `UW`: komunikat, wartość 0, program liczy
/// dalej [07 §5, G 387, Dodatek H]. Wartość zastępcza w G „nieokreślona”; przyjmujemy 0.
fn read_int(
    input: &mut dyn Input,
    line: u32,
    soft: &mut Vec<SoftError>,
) -> Result<Int24, RunError> {
    loop {
        let Some(text) = input.next_line() else {
            // BK: koniec danych, przyczyna zakończenia 62 [G 387].
            return Err(program_error(
                line,
                Some("BK"),
                "koniec danych w CZYTAJ (przyczyna 62)",
            ));
        };
        let mut rest = text.trim_start();
        // Komentarze (litera … do `=` lub `:`) przed liczbą.
        while rest.starts_with(|c: char| c.is_alphabetic()) {
            match rest.find(['=', ':']) {
                Some(p) => rest = rest[p + 1..].trim_start(),
                None => {
                    rest = "";
                    break;
                }
            }
        }
        if rest.is_empty() {
            continue;
        }
        let tok = rest.split_whitespace().next().unwrap_or("");
        let digits = tok.strip_prefix(['+', '-']).unwrap_or(tok);
        if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
            // Ułamkowa lub błędna postać w zmiennej całkowitej: BC [G 129, 387].
            soft.push(SoftError { code: "BC", line });
            return Ok(Int24::ZERO);
        }
        let v: i64 = tok.trim_start_matches('+').parse().unwrap_or(i64::MAX);
        // Poza zakresem całkowitych: dane błędne (BC).
        let (v, ovf) = Int24::from_i64(v);
        if ovf {
            soft.push(SoftError { code: "BC", line });
            return Ok(Int24::ZERO);
        }
        return Ok(v);
    }
}

/// Wygodny skrót: parsuje, analizuje i uruchamia program tekstowy z danymi w pamięci.
/// Zwraca wydruk także przy błędzie wykonania (jako część wyniku).
pub fn run_source(source: &str, data: &str) -> (String, Result<Termination, RunError>) {
    let mut out = String::new();
    let prog = match crate::parser::parse_program(source) {
        Ok(p) => p,
        Err(e) => return (out, Err(program_error(e.position().0, None, e.to_string()))),
    };
    let res = Interp::new(&prog).and_then(|mut it| {
        let mut inp = StringInput::new(data);
        it.run(&mut inp, &mut out)
    });
    (out, res)
}

#[cfg(test)]
mod tests;
