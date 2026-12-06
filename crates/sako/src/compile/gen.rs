//! Generator kodu K1: zdania SAKO → postać symboliczna ZAM-41 (docs/kompilator.md §4).
//!
//! Wyrażenia wchodzą jako RPN interpretera ([`K1Op`], ta sama analiza i te same błędy translacji).
//! Generator prowadzi stos operandów czasu kompilacji: stała, zmienna, miejsce robocze, wartość
//! w akumulatorze A. Kod powstaje dopiero przy działaniu. Najwyżej jeden operand naraz leży
//! w A; zanim A zostanie nadpisane, wartość jest odkładana do miejsca roboczego (`PZA`).

use super::asm::{LabelId, Operand, Param, Program, Sym};
use super::rt::Service;
use crate::ast::{BinOp, Expr, Labeled, Program as Ast, Rel, Stmt, Target};
use crate::interp::{stmt_label, tekst_of, ErrorKind, K1Op, K1Tgt, K1View, RunError};
use crate::num::int24::Int24;

/// Słowo −0 (sam bit znaku): maska znaku dla `MNL` i wartość graniczna.
const SIGN_WORD: u32 = 0x80_0000;
/// Największa liczba całkowita: `MAX + MAX` daje przeniesienie, czyli ustawia N.
const MAX_WORD: u32 = 0x7F_FFFF;

/// Operand czasu kompilacji.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Val {
    /// Stała (słowo znak-moduł).
    Const(u32),
    /// Zmienna prosta (slot).
    Var(u32),
    /// Miejsce robocze.
    Work(u32),
    /// Wartość w A.
    Acc,
}

fn unsupported(line: u32, what: impl std::fmt::Display) -> RunError {
    RunError {
        kind: ErrorKind::Unsupported,
        code: None,
        translator_code: None,
        cause: None,
        line,
        message: format!("nieobsługiwane przez kompilator (K1): {what}"),
    }
}

struct Gen<'a> {
    ast: &'a Ast,
    view: &'a K1View,
    out: Program,
    /// Etykieta początku każdego zdania `start..=end` (indeks − `start`).
    stmt_labels: Vec<LabelId>,
    stack: Vec<Val>,
    /// Zajęte miejsca robocze.
    work_used: Vec<bool>,
    line: u32,
    seq: u32,
}

/// Generuje program symboliczny dla programu głównego pierwszego rozdziału.
pub(super) fn generate(ast: &Ast, view: &K1View) -> Result<Program, RunError> {
    let mut g = Gen {
        ast,
        view,
        out: Program::new(),
        stmt_labels: Vec::new(),
        stack: Vec::new(),
        work_used: Vec::new(),
        line: 0,
        seq: 0,
    };
    g.program()?;
    Ok(g.out)
}

impl Gen<'_> {
    fn program(&mut self) -> Result<(), RunError> {
        let v = self.view;
        if v.chapters > 1 {
            return Err(unsupported(
                0,
                "rozdziały (program ma więcej niż jeden rozdział)",
            ));
        }
        if v.units > 1 {
            return Err(unsupported(0, "podprogramy"));
        }
        if v.programs > 1 {
            return Err(unsupported(0, "PROBLEM z wieloma wykonaniami programu"));
        }
        if let Some(n) = v.start_number {
            if n != v.chapter_number {
                return Err(unsupported(0, format!("KONIEC : {n} (rozdział startowy)")));
            }
        }
        // Zmienne proste: wszystkie sloty jednostki (stałe adresy), indeks = slot.
        for name in &v.var_names {
            self.out.add_var(name.clone());
        }
        // Etykiety zdań. Nazwa ze źródła (jeśli jest), inaczej numer zdania.
        for i in v.start..=v.end {
            let (name, pinned) = match self.ast.sentences.get(i).and_then(|s| s.labels.first()) {
                Some(l) => (format!("E{}", l.key()), true),
                None => (format!("S{i}"), false),
            };
            let id = self.out.new_label(name, pinned);
            self.stmt_labels.push(id);
        }
        for i in v.start..v.end {
            let s = &self.ast.sentences[i];
            self.line = s.line;
            self.out.place(self.stmt_labels[i - v.start]);
            self.out.line(s.line);
            self.statement(i, s)?;
            debug_assert!(self.stack.is_empty());
        }
        // Koniec programu głównego: `KONIEC` tuż za zakresem albo koniec tekstu [exec: end_of_unit].
        self.out.place(self.stmt_labels[v.end - v.start]);
        let svc = match self.ast.sentences.get(v.end).map(|s| &s.node) {
            Some(Stmt::Koniec(_)) => Service::Koniec,
            _ => Service::KoniecTekstu,
        };
        self.out.call(svc, &[]);
        Ok(())
    }

    fn statement(&mut self, pc: usize, s: &Labeled<Stmt>) -> Result<(), RunError> {
        let line = s.line;
        if s.conditional {
            return Err(unsupported(
                line,
                "zdanie warunkowe (apostrof, URUCHAMIANIE)",
            ));
        }
        match &s.node {
            Stmt::Calkowite(_) => {}
            Stmt::Assign { value, .. } => match &self.view.targets[value.id as usize] {
                K1Tgt::Slot { slot, int: true } => {
                    let slot = *slot;
                    self.int_expr(value)?;
                    let v = self.pop();
                    self.load_acc(v);
                    self.out.ins("PZA", Sym::Var(slot));
                }
                K1Tgt::Slot { int: false, .. } => {
                    return Err(unsupported(line, "przypisanie do zmiennej ułamkowej"))
                }
                K1Tgt::Other(w) => return Err(unsupported(line, format!("przypisanie: {w}"))),
            },
            Stmt::SkoczDo(t) => {
                if let Some(l) = self.target(t, pc, true) {
                    self.out.ins("SKO", Sym::Label(l));
                }
            }
            Stmt::Gdy {
                rel,
                left,
                right,
                then_,
                else_,
            } => self.gdy(pc, *rel, left, right, then_, else_)?,
            Stmt::Drukuj { params, items } => {
                if params.len() != 1 {
                    return Err(unsupported(
                        line,
                        "DRUKUJ z formatem ułamkowym (2 lub 3 parametry)",
                    ));
                }
                for it in items {
                    self.int_expr(&params[0])?;
                    self.int_expr(it)?;
                    let x = self.pop();
                    let a1 = self.pop();
                    let a1 = self.in_memory(a1);
                    let x = self.in_memory(x);
                    let (pa, px) = (self.addr(a1), self.addr(x));
                    self.out
                        .call(Service::DrukujInt, &[Param::Addr(pa), Param::Addr(px)]);
                    self.release(a1);
                    self.release(x);
                }
            }
            Stmt::Tekst { lines } => {
                let t = tekst_of(lines);
                if !t.is_empty() {
                    let i = self.out.add_text(t);
                    self.out.call(Service::Tekst, &[Param::Imm(i)]);
                }
            }
            Stmt::Linia(arg) | Stmt::Spacja(arg) => {
                let svc = if matches!(s.node, Stmt::Linia(_)) {
                    Service::Linia
                } else {
                    Service::Spacja
                };
                let v = match arg {
                    None => Val::Const(Int24::ONE.to_word()),
                    Some(e) => {
                        self.int_expr(e)?;
                        let v = self.pop();
                        self.in_memory(v)
                    }
                };
                let p = self.addr(v);
                self.out.call(svc, &[Param::Addr(p)]);
                self.release(v);
            }
            Stmt::Stop(t) => {
                let label = match t {
                    Some(Target::Label(l)) => Some(l.text.clone()),
                    Some(Target::Next) => Some("NASTEPNY".to_string()),
                    None => None,
                };
                let idx = match label {
                    None => 0,
                    Some(l) => {
                        self.out.stop_labels.push(l);
                        self.out.stop_labels.len() as u32
                    }
                };
                self.out.call(Service::Stop, &[Param::Imm(idx)]);
            }
            Stmt::Koniec(_) => self.out.call(Service::Koniec, &[]),
            other => return Err(unsupported(line, format!("zdanie {}", stmt_label(other)))),
        }
        Ok(())
    }

    /// Etykieta celu skoku; `NASTEPNY` to początek następnego zdania. `jump` = czy skok z `SKO`
    /// (dla `NASTEPNY` zwraca `None`, bo wystarcza przejście dalej).
    fn target(&mut self, t: &Target, pc: usize, jump: bool) -> Option<LabelId> {
        let start = self.view.start;
        match t {
            Target::Next if jump => None,
            Target::Next => Some(self.stmt_labels[pc + 1 - start]),
            Target::Label(l) => {
                let i = self
                    .view
                    .label(l.id)
                    .expect("etykieta sprawdzona przez analizę");
                Some(self.stmt_labels[i - start])
            }
        }
    }

    // --- Zdanie GDY -------------------------------------------------------------------------

    /// `GDY a > b` / `GDY a = b`: obie strony sprowadzone do +0 (`x + 0`, bo −0 ≠ +0 dla `POB`),
    /// potem `UMB a; POB b` i trzy skoki (mniej, więcej, równo). Porównanie nie liczy różnicy,
    /// więc nie ma nadmiaru [rozkazy §4, POB].
    fn gdy(
        &mut self,
        pc: usize,
        rel: Rel,
        left: &Expr,
        right: &Expr,
        then_: &Target,
        else_: &Target,
    ) -> Result<(), RunError> {
        let l = self.normalized(left)?;
        let r = self.normalized(right)?;
        let (la, ra) = (self.addr(l), self.addr(r));
        self.out.ins("UMB", la);
        self.out.ins("POB", ra);
        self.release(l);
        self.release(r);
        let yes = self.target(then_, pc, false).expect("cel");
        let no = self.target(else_, pc, false).expect("cel");
        let (lt, gt, eq) = match rel {
            Rel::Greater => (no, yes, no),
            Rel::Equal => (no, no, yes),
        };
        // POB: b < p → +1, b > p → +2, równe → +3.
        self.out.ins("SKO", Sym::Label(lt));
        self.out.ins("SKO", Sym::Label(gt));
        self.out.ins("SKO", Sym::Label(eq));
        Ok(())
    }

    /// Wartość wyrażenia w pamięci, bez −0 (stała znormalizowana przy kompilacji).
    fn normalized(&mut self, e: &Expr) -> Result<Val, RunError> {
        self.int_expr(e)?;
        let v = self.pop();
        if let Val::Const(w) = v {
            return Ok(Val::Const(if w == SIGN_WORD { 0 } else { w }));
        }
        self.load_acc(v);
        let z = self.constant(0);
        self.out.ins("DOA", z);
        let w = self.alloc_work();
        self.out.ins("PZA", Sym::Work(w));
        Ok(Val::Work(w))
    }

    // --- Wyrażenia --------------------------------------------------------------------------

    fn pop(&mut self) -> Val {
        self.stack.pop().expect("RPN: brak operandu")
    }

    fn constant(&mut self, w: u32) -> Sym {
        self.out.constant(w)
    }

    fn alloc_work(&mut self) -> u32 {
        let i = match self.work_used.iter().position(|u| !u) {
            Some(i) => i,
            None => {
                self.work_used.push(false);
                self.work_used.len() - 1
            }
        };
        self.work_used[i] = true;
        self.out.reserve_work(self.work_used.len() as u32);
        i as u32
    }

    fn release(&mut self, v: Val) {
        if let Val::Work(i) = v {
            self.work_used[i as usize] = false;
        }
    }

    /// Adres operandu w pamięci (nie `Acc`).
    fn addr(&mut self, v: Val) -> Operand {
        Operand::new(match v {
            Val::Const(w) => self.out.constant(w),
            Val::Var(s) => Sym::Var(s),
            Val::Work(i) => Sym::Work(i),
            Val::Acc => unreachable!("operand w akumulatorze nie ma adresu"),
        })
    }

    /// Odkłada A do nowego miejsca roboczego.
    fn store_acc(&mut self) -> Val {
        let w = self.alloc_work();
        self.out.ins("PZA", Sym::Work(w));
        Val::Work(w)
    }

    /// Operand w pamięci: wartość z A trafia do miejsca roboczego.
    fn in_memory(&mut self, v: Val) -> Val {
        if v == Val::Acc {
            self.store_acc()
        } else {
            v
        }
    }

    /// Odkłada wartość z A leżącą gdzieś na stosie (przed nadpisaniem A).
    fn spill(&mut self) {
        if let Some(i) = self.stack.iter().position(|&v| v == Val::Acc) {
            self.stack[i] = self.store_acc();
        }
    }

    /// Ładuje operand do A. Wymaga, żeby żaden inny operand nie leżał w A (`spill`).
    fn load_acc(&mut self, v: Val) {
        if v == Val::Acc {
            return;
        }
        self.spill();
        let a = self.addr(v);
        self.out.ins("UMA", a);
        self.release(v);
    }

    /// Ustawia N: `MAX + MAX` daje przeniesienie. Niszczy A, więc A jest wcześniej odkładane.
    fn set_n(&mut self) {
        self.spill();
        let m = self.constant(MAX_WORD);
        self.out.ins("UMA", m);
        self.out.ins("DOA", m);
    }

    fn int_expr(&mut self, e: &Expr) -> Result<(), RunError> {
        let ops = self.view.exprs[e.id as usize].clone();
        let line = self.line;
        for op in &ops {
            match op {
                K1Op::Const(i) => self.stack.push(Val::Const(i.to_word())),
                K1Op::ConstOvf(i) => {
                    // Literał za duży na słowo: nadmiar przy każdym użyciu [03 §7.1].
                    self.set_n();
                    self.stack.push(Val::Const(i.to_word()));
                }
                K1Op::Var { slot, int } => {
                    if !int {
                        let name = &self.view.var_names[*slot as usize];
                        return Err(unsupported(line, format!("zmienna ułamkowa {name}")));
                    }
                    self.stack.push(Val::Var(*slot));
                }
                K1Op::Neg => self.neg(),
                K1Op::Bin(BinOp::Add) => self.add_sub("DOA"),
                K1Op::Bin(BinOp::Sub) => self.add_sub("ODA"),
                K1Op::Bin(BinOp::Mul) => self.mul(),
                K1Op::Bin(BinOp::Div) => {
                    return Err(unsupported(
                        line,
                        "dzielenie `/` (wynik ułamkowy; K2), całkowite dają DIV i MOD",
                    ))
                }
                K1Op::Bin(BinOp::Pow) => return Err(unsupported(line, "potęgowanie")),
                K1Op::Div => self.div_mod(true),
                K1Op::Mod => self.div_mod(false),
                K1Op::Other(w) => return Err(unsupported(line, w)),
            }
        }
        Ok(())
    }

    /// Minus jednoargumentowy: stała liczona przy kompilacji, reszta `0 − x`.
    fn neg(&mut self) {
        let v = self.pop();
        if let Val::Const(w) = v {
            let (n, ovf) = Int24::from_word(w).neg();
            if ovf {
                self.set_n();
            }
            self.stack.push(Val::Const(n.to_word()));
            return;
        }
        let v = self.in_memory(v);
        self.spill();
        let z = self.constant(0);
        self.out.ins("UMA", z);
        let a = self.addr(v);
        self.out.ins("ODA", a);
        self.release(v);
        self.stack.push(Val::Acc);
    }

    /// `l ± r`: `DOA`/`ODA`; przeniesienie z modułu ustawia N (PO 10.6, PO 1.2: wynik obcięty
    /// do 23 bitów modułu, nie zawinięty dopełnieniowo jak w interpreterze).
    fn add_sub(&mut self, op: &'static str) {
        let r = self.pop();
        let l = self.pop();
        if l == Val::Acc {
            let a = self.addr(r);
            self.out.ins(op, a);
            self.release(r);
        } else if r == Val::Acc && op == "DOA" {
            // Dodawanie jest przemienne: A już ma r.
            let a = self.addr(l);
            self.out.ins("DOA", a);
            self.release(l);
        } else {
            let r = self.in_memory(r);
            self.load_acc(l);
            let a = self.addr(r);
            self.out.ins(op, a);
            self.release(r);
        }
        self.stack.push(Val::Acc);
    }

    /// `l × r`: `MNM`; iloczyn 46-bitowy to A (starsze 23 bity modułu) i M (młodsze). Wynik
    /// całkowity to M; gdy |A| ≠ 0, nadmiar (N) [kompilator §6 pkt 3, wniosek].
    fn mul(&mut self) {
        let r = self.pop();
        let l = self.pop();
        let r = self.in_memory(r);
        let l = self.in_memory(l);
        self.spill();
        let (la, ra) = (self.addr(l), self.addr(r));
        self.out.ins("UMM", la);
        self.out.ins("MNM", ra);
        self.release(l);
        self.release(r);
        let ok = self.fresh_label("M");
        self.out.ins("SZA", Sym::Label(ok));
        let m = self.constant(MAX_WORD);
        self.out.ins("UMA", m);
        self.out.ins("DOA", m);
        self.out.place(ok);
        let t = self.alloc_work();
        self.out.ins("PMM", Sym::Work(t));
        self.out.ins("UMA", Sym::Work(t));
        self.release(Val::Work(t));
        self.stack.push(Val::Acc);
    }

    /// `DIV(l,r)` (iloraz, `quot`) albo `MOD(l,r)` (reszta) przez `DZD`. Dzielna w M, A ma sam
    /// znak dzielnej (reszta dostaje znak dzielnej); `DZD` omija następny rozkaz, gdy |r| > |A|,
    /// czyli gdy r ≠ 0. Dzielenie przez zero: wynik 0 i nadmiar [G 303].
    fn div_mod(&mut self, quot: bool) {
        let r = self.pop();
        let l = self.pop();
        let r = self.in_memory(r);
        let l = self.in_memory(l);
        self.spill();
        let (la, ra) = (self.addr(l), self.addr(r));
        self.out.ins("UMM", la);
        self.out.ins("UMA", la);
        let sign = self.constant(SIGN_WORD);
        self.out.ins("MNL", sign);
        self.out.ins("DZD", ra);
        self.release(l);
        self.release(r);
        let (fail, done) = (self.fresh_label("DF"), self.fresh_label("DE"));
        self.out.ins("SKO", Sym::Label(fail));
        if quot {
            let t = self.alloc_work();
            self.out.ins("PMM", Sym::Work(t));
            self.out.ins("UMA", Sym::Work(t));
            self.release(Val::Work(t));
        }
        self.out.ins("SKO", Sym::Label(done));
        self.out.place(fail);
        let m = self.constant(MAX_WORD);
        self.out.ins("UMA", m);
        self.out.ins("DOA", m);
        let z = self.constant(0);
        self.out.ins("UMA", z);
        self.out.place(done);
        self.stack.push(Val::Acc);
    }

    fn fresh_label(&mut self, prefix: &str) -> LabelId {
        self.seq += 1;
        self.out.new_label(format!("{prefix}{}", self.seq), false)
    }
}
