//! Podprogramy i funkcje (K4, docs/kompilator.md §11): ramka G 354, wywołanie `SSL F'`, powrót
//! `WRO F'`, argumenty przez wartość, bloki i funkcje przez nazwę, wyniki, wartość funkcji.
//!
//! Każda jednostka ma jedną statyczną ramkę [08 §4.8]: zmienne, w tym formalne, mają stałe
//! adresy i trwają między wywołaniami (jak w interpreterze), a rekurencja jest błędem (PO 6.1).
//! Ramka podprogramu leży w jego kodzie [13 §5.1]:
//!
//! ```text
//! F')   0              słowo na adres powrotu (zapisuje je SSL F')
//!       SKO F' + 2+2n  omija parametry
//!       p0, p0'        po dwa słowa na parametr: argumenty, potem wyniki
//!       ...
//! ```
//!
//! Wywołujący wpisuje do ramki: wartość proste (1 słowo całkowita, 2 ułamkowa), `SKO baza +`
//! dla bloku (słowo-wskaźnik; wymiary w osobnych słowach jednostki), adresy `E'`/`E"` dla
//! funkcji. Wartość funkcji wraca w A albo A,M [G 356]; wyniki proste kopiuje wołający po
//! powrocie z ramki podprogramu.

use super::*;
use crate::ast::{ArgSpec, Formal, Name};
use crate::compile::asm::Item as AsmItem;
use crate::compile::asm::PoolBlock;
use crate::interp::{K1Call, K1Formal};

/// Rząd widoku bloku formalnego: najwyżej tyle wymiarów (dalsze wchodzą do wymiaru zerowego).
const MAX_FORMAL_RANK: usize = 4;

/// Argument aktualny po obliczeniu [G 181–183].
#[derive(Clone, Debug)]
pub(super) enum Act {
    /// Kropka: zostaje poprzednie podstawienie [G 183].
    Skip,
    Val(Val),
    /// Blok bieżącej jednostki (numer).
    Block(u32),
    Func(FuncAct),
    /// Błąd wykonania przy podstawianiu (np. nierozwiązana nazwa): numer translatora i komunikat.
    Err(u32, String),
}

/// Funkcja przekazana przez nazwę.
#[derive(Clone, Debug)]
pub(super) enum FuncAct {
    Unit(usize),
    Std(String),
    /// Funkcja formalna bieżącej jednostki podstawiana dalej: słowo 0 jej pary w ramce.
    Copy(Operand),
}

/// Źródło wymiaru bloku przekazywanego przez nazwę.
#[derive(Clone, Copy)]
enum DimSrc {
    Const(i64),
    Mem(Operand),
}

/// Komunikat błędu rekurencji (PO 6.1).
fn recursion_msg(name: &str) -> String {
    format!("REKURENCJA NIEDOZWOLONA: podprogram {name} jest już aktywny (08 §4.8, PO 6.1)")
}

fn tr_msg(code: u32, msg: &str) -> String {
    format!("błąd translacji {code}: {msg}")
}

impl Gen<'_> {
    // --- Przygotowanie -----------------------------------------------------------------------

    /// Graf wywołań: funkcje przekazywane przez nazwę (możliwe cele wywołań funkcji formalnych)
    /// i jednostki, które mogą wywołać same siebie (te dostają znacznik aktywności).
    pub(super) fn analyze_calls(&mut self) {
        let n = self.views.len();
        for v in self.views {
            for t in &v.func_actuals {
                let c = match t {
                    K1Target::Unit(u) => FuncCand::Unit(*u),
                    K1Target::Std(k) => FuncCand::Std(k.clone()),
                    K1Target::Dynamic => continue,
                };
                if !self.func_cands.contains(&c) {
                    self.func_cands.push(c);
                }
            }
        }
        let unit_cands: Vec<usize> = self
            .func_cands
            .iter()
            .filter_map(|c| match c {
                FuncCand::Unit(u) => Some(*u),
                FuncCand::Std(_) => None,
            })
            .collect();
        let succ = |u: usize| -> Vec<usize> {
            let mut s = self.views[u].callees.clone();
            if self.views[u].dyn_calls {
                s.extend(&unit_cands);
            }
            s
        };
        let mut cyclic = vec![false; n];
        for (u, cyc) in cyclic.iter_mut().enumerate() {
            let mut seen = vec![false; n];
            let mut todo = succ(u);
            while let Some(x) = todo.pop() {
                if x == u {
                    *cyc = true;
                    break;
                }
                if !seen[x] {
                    seen[x] = true;
                    todo.extend(succ(x));
                }
            }
        }
        self.cyclic = cyclic;
    }

    /// Ramka, zmienne i bloki jednostki `u` w obrazie (zanim powstanie jakikolwiek kod).
    pub(super) fn alloc_unit(&mut self, u: usize) {
        let v = &self.views[u];
        let tag = v.name.clone().unwrap_or_default();
        let pre = |n: &str| {
            if u == 0 {
                n.to_string()
            } else {
                format!("{tag}_{n}")
            }
        };
        let frame = self.out.new_label(format!("{tag}'"), true);
        let formals: Vec<&K1Formal> = v.args.iter().chain(&v.results).collect();
        let param = |k: usize| Operand::new(Sym::Label(frame)).plus(2 + 2 * k as i32);
        let mut slot_ops = Vec::new();
        for (slot, name) in v.var_names.iter().enumerate() {
            let k = formals
                .iter()
                .position(|f| f.kind == FormalKind::Var && f.index as usize == slot);
            slot_ops.push(match k {
                Some(k) => param(k),
                None => {
                    let words = if v.var_int[slot] { 1 } else { 2 };
                    let s = self.out.add_var_words(pre(name), words);
                    // Zmienna ułamkowa bez wartości to kanoniczne zero (jak w interpreterze:
                    // bęben i taśma dostają te same słowa) [G 58].
                    if words == 2 {
                        let (z1, z2) = Flt48::ZERO.to_words();
                        self.out.init_var(s, vec![z1, z2]);
                    }
                    Operand::new(s)
                }
            });
        }
        // Bloki: pole (listing), wskaźnik i wymiary bloku formalnego, wymiary bloku ze STRUKTURA.
        let mut dim_ops: Vec<Vec<Operand>> = Vec::new();
        let mut block_ptr: Vec<Option<Operand>> = Vec::new();
        for (id, b) in v.blocks.iter().enumerate() {
            let mut dims = Vec::new();
            let mut ptr = None;
            if b.formal {
                let k = formals
                    .iter()
                    .position(|f| f.kind == FormalKind::Block && f.index as usize == id)
                    .expect("blok formalny jest na liście parametrów");
                ptr = Some(param(k));
                let r = v.block_rank[id].clamp(1, MAX_FORMAL_RANK);
                for k in 0..r {
                    dims.push(Operand::new(self.out.add_var(pre(&format!(
                        "{}_{}",
                        b.name,
                        k + 1
                    )))));
                }
            } else {
                let name = if v.var_names.contains(&b.name) {
                    format!("{}_B", b.name)
                } else {
                    b.name.clone()
                };
                self.out.pool_blocks.push(PoolBlock {
                    name: pre(&name),
                    rel: b.rel as u32,
                    words: blocks::block_words(b) as u32,
                });
                if b.has_struct {
                    let rank = self.struct_rank(u, id);
                    for k in 0..rank {
                        // Wymiary początkowe z `BLOK`, nadmiarowe (po zmianie rangi) 1: ELM = iloczyn.
                        let d = b.dims.get(k).copied().unwrap_or(1);
                        let s = self.out.add_var(pre(&format!("{}_{}", b.name, k + 1)));
                        self.out
                            .init_var(s, vec![Int24::from_i64(d as i64).0.to_word()]);
                        dims.push(Operand::new(s));
                    }
                }
            }
            dim_ops.push(dims);
            block_ptr.push(ptr);
        }
        let has_value = v.has_func_value;
        let (ret_val, ret_flag) = if has_value {
            (
                Operand::new(self.out.add_var_words(pre("RV"), 2)),
                // Znacznik leży w ramce za listą wyników (słowo `F' + 2 + 2n`): wołający przez
                // funkcję formalną czyta go przez `E'` w B (`call_formal`).
                Operand::new(Sym::Label(frame)).plus(2 + 2 * formals.len() as i32),
            )
        } else {
            (Operand::new(Sym::Abs(0)), Operand::new(Sym::Abs(0)))
        };
        let assigned = self.static_assigned(u);
        let res_flags = v
            .results
            .iter()
            .filter(|f| f.kind == FormalKind::Var)
            .filter(|f| !assigned.contains(&f.name.key))
            .map(|f| {
                let s = self.out.add_var(pre(&format!("{}_OK", f.name.text)));
                (f.index, Operand::new(s))
            })
            .collect();
        let active = self.cyclic[u].then(|| Operand::new(self.out.add_var(pre("AKT"))));
        let has_sas = self.ast.sentences[v.start..v.end]
            .iter()
            .any(|s| matches!(s.node, Stmt::Sas { .. }));
        self.ug.push(UnitGen {
            frame,
            slot_ops,
            dim_ops,
            block_ptr,
            ret_val,
            ret_flag,
            has_value,
            has_sas,
            res_flags,
            active,
            self_check: active.is_some() && !has_sas,
        });
    }

    /// Wyniki proste, które na pewno dostają wartość przed pierwszym `WROC` [G 194]: przypisane
    /// w początkowym ciągu zdań bez etykiet i skoków (tylko zdania z listy). Każde wykonanie
    /// jednostki przechodzi przez ten ciąg, a do jego zdań nie da się wejść skokiem, więc
    /// przypisanie jest na każdej ścieżce. Takie wyniki nie mają znacznika `*_OK`, a wołający nie
    /// płaci za kontrolę.
    fn static_assigned(&self, u: usize) -> Vec<crate::ast::NameKey> {
        let v = &self.views[u];
        let mut set: Vec<crate::ast::NameKey> = Vec::new();
        for s in &self.ast.sentences[v.start..v.end] {
            if !s.labels.is_empty() || s.stars > 0 || s.conditional {
                break;
            }
            match &s.node {
                Stmt::Assign {
                    target: crate::ast::LValue::Var(n),
                    ..
                }
                | Stmt::LogicAssign { target: n, .. } => set.push(n.key),
                Stmt::Operacyjna { results, .. } => {
                    set.extend(results.iter().map(|r| r.name.key));
                }
                // Zdania bez skoków (tylko `GDY`, `SKOCZ`, `POWTORZ`, `STOP`, `KONIEC`, `WROC`,
                // wstawka SAS i zdania rozdziałów niosą cel albo zmieniają bieg programu).
                Stmt::Assign { .. }
                | Stmt::AssignMulti { .. }
                | Stmt::Podprogram { .. }
                | Stmt::Calkowite(_)
                | Stmt::Blok { .. }
                | Stmt::Tablica { .. }
                | Stmt::TablicaOktalna { .. }
                | Stmt::Struktura { .. }
                | Stmt::Podstaw { .. }
                | Stmt::Drukuj { .. }
                | Stmt::DrukujOktalnie(_)
                | Stmt::DrukujWiersz(_)
                | Stmt::Czytaj(_)
                | Stmt::CzytajOktalnie(_)
                | Stmt::CzytajWiersz(_)
                | Stmt::PiszNaBeben { .. }
                | Stmt::CzytajZBebna { .. }
                | Stmt::Linia(_)
                | Stmt::Spacja(_)
                | Stmt::Strona
                | Stmt::Tekst { .. }
                | Stmt::TekstWierszy { .. }
                | Stmt::FuncValue { .. }
                | Stmt::FuncValueLogic { .. } => {}
                _ => break,
            }
        }
        set
    }

    /// Liczba słów wymiarów bloku ze `STRUKTURA` (największa liczba wymiarów z `BLOK` i `STRUKTURA`).
    fn struct_rank(&self, u: usize, id: usize) -> usize {
        let v = &self.views[u];
        let mut rank = v.blocks[id].dims.len();
        for s in &self.ast.sentences[v.start..v.end] {
            if let Stmt::Struktura { dims, names } = &s.node {
                for n in names {
                    if v.block_id(n) == Some(id as u32) {
                        rank = rank.max(dims.len());
                    }
                }
            }
        }
        rank
    }

    // --- Operandy jednostki ------------------------------------------------------------------

    /// Adres zmiennej prostej bieżącej jednostki (zmienna obrazu albo słowo ramki).
    pub(super) fn slot_op(&self, slot: u32) -> Operand {
        self.ug[self.cur].slot_ops[slot as usize]
    }

    /// Operand słowa 0 pary parametru `pos` w ramce podprogramu `u`.
    fn param_op(&self, u: usize, pos: usize) -> Operand {
        Operand::new(Sym::Label(self.ug[u].frame)).plus(2 + 2 * pos as i32)
    }

    /// Po zapisie do wyniku prostego jednostki: znacznik „wynik ma wartość” [G 194].
    pub(super) fn mark_set(&mut self, slot: u32) {
        if let Some(&(_, flag)) = self.ug[self.cur].res_flags.iter().find(|(s, _)| *s == slot) {
            let one = self.constant(1);
            self.out.ins("UMA", one);
            self.out.ins("PZA", flag);
        }
    }

    /// Adres zastępczy funkcji języka (`E'`; `E"` to następne słowo) [13 §5.1].
    fn std_surrogate(&mut self, key: &str) -> LabelId {
        if let Some((_, l)) = self.std_sur.iter().find(|(k, _)| k == key) {
            return *l;
        }
        let l = self.out.new_label(format!("{key}'"), true);
        self.std_sur.push((key.to_string(), l));
        l
    }

    pub(super) fn emit_surrogates(&mut self) {
        for (_, l) in std::mem::take(&mut self.std_sur) {
            self.out.place(l);
            self.out.push(AsmItem::Word(0));
            self.out.push(AsmItem::Word(0));
        }
    }

    // --- Błędy -------------------------------------------------------------------------------

    // --- Ramka i powrót ----------------------------------------------------------------------

    /// Początek podprogramu: ramka [13 §5.1] i zerowanie wyników (po wywołaniu wyniki „nie
    /// posiadają wartości” [G 194]; czytane przed przypisaniem dają 0).
    pub(super) fn unit_head(&mut self) -> Result<(), RunError> {
        let v = self.view;
        let ug = &self.ug[self.cur];
        let n = v.args.len() + v.results.len();
        let frame = ug.frame;
        let (has_value, ret_flag) = (ug.has_value, ug.ret_flag);
        let flags = ug.res_flags.clone();
        // Za parametrami: znacznik wartości funkcji (`RF`), jeśli jest.
        let extra = i32::from(has_value);
        self.out.place(frame);
        self.out.push(AsmItem::Word(0));
        self.out.ins(
            "SKO",
            Operand::new(Sym::Label(frame)).plus(2 + 2 * n as i32 + extra),
        );
        for _ in 0..2 * n + extra as usize {
            self.out.push(AsmItem::Word(0));
        }
        if let (true, Some(act)) = (ug.self_check, ug.active) {
            // Kontrola rekurencji przy wejściu: `F'` ma już ULR nowego wywołania, więc błąd ma
            // wiersz miejsca wywołania (usługa `BladSlad` ze słowem śladu `F'`).
            let name = v.name.clone().unwrap_or_default();
            let ok = self.fresh_label("RK");
            self.out.ins("UMA", act);
            self.out.ins("SZA", Sym::Label(ok));
            self.hook_raise(&(recursion_msg(&name), None, None), frame);
            self.out.place(ok);
            let one = self.constant(1);
            self.out.ins("UMA", one);
            self.out.ins("PZA", act);
        }
        let mut zeroed = false;
        let zero = self.constant(0);
        let mut clear = |g: &mut Self, dst: Operand| {
            if !zeroed {
                g.out.ins("UMA", zero);
                zeroed = true;
            }
            g.out.ins("PZA", dst);
        };
        if has_value {
            clear(self, ret_flag);
        }
        for (slot, flag) in flags {
            clear(self, flag);
            let dst = self.slot_op(slot);
            if v.var_int[slot as usize] {
                clear(self, dst);
            } else {
                clear(self, dst);
                clear(self, dst.plus(1));
            }
        }
        Ok(())
    }

    /// `WROC`: wartość funkcji do A albo A,M, potem `WRO F'` [G 191, 356].
    pub(super) fn wroc(&mut self) {
        let ug = &self.ug[self.cur];
        let (has_value, rv, frame) = (ug.has_value, ug.ret_val, ug.frame);
        if let (true, Some(act)) = (ug.self_check, ug.active) {
            // Znacznik aktywności zdejmowany przez B (A i M niosą wartość funkcji).
            let zero = self.constant(0);
            self.out.ins("UMB", zero);
            self.out.ins("PMB", act);
        }
        if has_value {
            self.out.ins("UAM", rv);
        }
        self.out.ins("WRO", Operand::new(Sym::Label(frame)));
    }

    /// `n ( ) = a`: wartość funkcji bez zamiany typów [G 207]; znacznik rodzaju (1 całkowita,
    /// 2 ułamkowa) sprawdza wołający.
    pub(super) fn func_value(&mut self, value: &Expr) -> Result<(), RunError> {
        self.expr(value)?;
        let v = self.pop();
        self.store_func_value(v);
        Ok(())
    }

    /// Wartość funkcji bez zamiany typów: słowa `RV` i znacznik `RF` [G 207].
    pub(super) fn store_func_value(&mut self, v: Val) {
        let (rv, rf) = (self.ug[self.cur].ret_val, self.ug[self.cur].ret_flag);
        if v.flt {
            self.load_am(v);
            self.out.ins("PAM", rv);
        } else {
            self.load_acc(v);
            self.out.ins("PZA", rv);
        }
        let k = self.constant(if v.flt { 2 } else { 1 });
        self.out.ins("UMA", k);
        self.out.ins("PZA", rf);
    }

    // --- Argumenty ---------------------------------------------------------------------------

    /// Argumenty aktualne po obliczeniu wyrażeń (kolejność jak na liście [G 181]).
    fn make_acts(&mut self, specs: &[ArgSpec], vals: Vec<Val>) -> Vec<Act> {
        let mut vals = vals.into_iter();
        let mut out = Vec::new();
        for s in specs {
            out.push(match s {
                ArgSpec::Expr => Act::Val(vals.next().expect("RPN: brak wartości argumentu")),
                ArgSpec::Empty => Act::Skip,
                ArgSpec::Block(n) => match self.view.block_id(n) {
                    Some(id) => Act::Block(id),
                    None => Act::Err(98, format!("brak deklaracji BLOK {n} (argument *{n})")),
                },
                ArgSpec::Func(n) => self.func_act(n),
            });
        }
        out
    }

    /// Rozwiązanie funkcji przekazywanej przez nazwę [08 §4.7, `resolve_func`].
    fn func_act(&mut self, n: &Name) -> Act {
        let k3 = n.key3();
        if self.view.formal_funcs.contains(&k3) {
            let pos = self
                .view
                .args
                .iter()
                .position(|f| f.kind == FormalKind::Func && f.name.key3() == k3);
            return match pos {
                Some(p) => Act::Func(FuncAct::Copy(self.param_op(self.cur, p))),
                None => Act::Err(98, format!("brak funkcji formalnej {n}")),
            };
        }
        if let Some(u) = self.view.unit_of(n) {
            return Act::Func(FuncAct::Unit(u));
        }
        if crate::ast::is_standard_function(&n.text) {
            return Act::Func(FuncAct::Std(n.fname().to_string()));
        }
        Act::Err(98, format!("brak deklaracji BLOK lub PODPROGRAM {n}"))
    }

    /// Operand wymiaru `k` bloku jako źródło przy przekazaniu.
    fn dim_sources(&self, id: u32) -> Vec<DimSrc> {
        let b = &self.view.blocks[id as usize];
        if b.formal || b.has_struct {
            self.ug[self.cur].dim_ops[id as usize]
                .iter()
                .map(|&o| DimSrc::Mem(o))
                .collect()
        } else {
            b.dims.iter().map(|&d| DimSrc::Const(d as i64)).collect()
        }
    }

    /// Zapis słowa `Val` pod adres.
    fn copy_to(&mut self, dst: Operand, v: Val) {
        self.load_acc(v);
        self.out.ins("PZA", dst);
    }

    /// Przekazanie bloku `id` wołającego do bloku formalnego `formal` podprogramu `callee`:
    /// wskaźnik `SKO baza +` i wymiary [13 §5.2].
    fn bind_block(&mut self, callee: usize, formal: &K1Formal, id: u32) {
        let cv = &self.views[callee];
        let fname = formal.name.clone();
        let actual = self.view.blocks[id as usize].clone();
        let untyped = cv.sas_names.contains(&fname.key4());
        if !untyped && actual.int != formal.int {
            let code = if formal.int { 30 } else { 23 };
            self.raise(
                Some(code),
                &tr_msg(
                    code,
                    &format!("typ bloku formalnego {fname} różny od aktualnego"),
                ),
            );
            return;
        }
        let ptr = self.ug[callee].block_ptr[formal.index as usize].expect("blok formalny");
        match self.ug[self.cur].block_ptr[id as usize] {
            Some(src) => self.copy_to(ptr, Val::int(Loc::Mem(src))),
            None => {
                let k = self
                    .out
                    .addr_constant_b(Operand::new(Sym::Pool(0)).plus(actual.rel as i32));
                self.copy_to(ptr, Val::int(Loc::Mem(Operand::new(k))));
            }
        }
        // Wymiary: R słów u odbiorcy; wymiary od R wchodzą do zerowego (ELM = iloczyn słów),
        // brakujące są jedynkami (kompilat nie wykrywa błędu 24 dla zbyt wielu indeksów).
        let dst = self.ug[callee].dim_ops[formal.index as usize].clone();
        let src = self.dim_sources(id);
        let r = dst.len();
        for (k, d) in dst.iter().enumerate() {
            let val = if k == 0 {
                self.folded_dim0(&src, r)
            } else {
                match src.get(k) {
                    Some(DimSrc::Const(c)) => Val::int_const(Int24::from_i64(*c).0.to_word()),
                    Some(DimSrc::Mem(o)) => Val::int(Loc::Mem(*o)),
                    None => Val::int_const(Int24::ONE.to_word()),
                }
            };
            self.copy_to(*d, val);
        }
    }

    /// Wymiar zerowy widoku o `r` wymiarach: iloczyn wymiaru 0 i wymiarów `r…` źródła.
    fn folded_dim0(&mut self, src: &[DimSrc], r: usize) -> Val {
        let extra = src.len().saturating_sub(r);
        let consts: Option<Vec<i64>> = src
            .iter()
            .map(|d| match d {
                DimSrc::Const(c) => Some(*c),
                DimSrc::Mem(_) => None,
            })
            .collect();
        if let Some(c) = consts {
            let mut p = c.first().copied().unwrap_or(1);
            for &d in c.iter().skip(r) {
                p = p.wrapping_mul(d);
            }
            return Val::int_const(Int24::from_i64(p).0.to_word());
        }
        let mem = |d: &DimSrc| match d {
            DimSrc::Const(c) => Val::int_const(Int24::from_i64(*c).0.to_word()),
            DimSrc::Mem(o) => Val::int(Loc::Mem(*o)),
        };
        let mut acc = mem(&src[0]);
        if extra == 0 {
            return acc;
        }
        for d in &src[r..] {
            let m = mem(d);
            acc = self.raw_mul(acc, m);
        }
        self.store_acc(false)
    }

    /// Przekazanie funkcji przez nazwę: `E'` i `E"` do pary parametru [13 §5.2].
    fn bind_func(&mut self, w0: Operand, f: &FuncAct) {
        let (a, b) = match f {
            FuncAct::Unit(u) => {
                let n = self.views[*u].args.len() as i32;
                let fr = self.ug[*u].frame;
                (
                    Operand::new(Sym::Label(fr)),
                    Operand::new(Sym::Label(fr)).plus(2 + 2 * n),
                )
            }
            FuncAct::Std(k) => {
                let l = self.std_surrogate(k);
                (
                    Operand::new(Sym::Label(l)),
                    Operand::new(Sym::Label(l)).plus(1),
                )
            }
            FuncAct::Copy(src) => {
                self.copy_pair(w0, *src);
                return;
            }
        };
        let c = self.out.addr_constant_pair(a, b);
        self.copy_pair(w0, Operand::new(c));
    }

    /// Para słów (`E'`, `E"`) jednym `UAM`/`PAM` (A i M wolne: wartości wołającego są w pamięci).
    fn copy_pair(&mut self, dst: Operand, src: Operand) {
        self.load_am(Val::flt(Loc::Mem(src)));
        self.out.ins("PAM", dst);
    }

    /// Podstawienie jednego argumentu do parametru `pos` podprogramu `callee` [08 §4].
    fn bind_one(&mut self, callee: usize, pos: usize, act: &Act) {
        if matches!(act, Act::Skip) {
            return;
        }
        let cv = &self.views[callee];
        let nargs = cv.args.len();
        let in_results = pos >= nargs;
        let formal = if !in_results {
            Some(cv.args[pos].clone())
        } else {
            cv.results.get(pos - nargs).cloned()
        };
        let cname = cv.name.clone().unwrap_or_default();
        let Some(formal) = formal else {
            self.raise(
                Some(20),
                &tr_msg(
                    20,
                    &format!("zbyt dużo argumentów wywołania podprogramu {cname}"),
                ),
            );
            return;
        };
        let kind_err = |g: &mut Self, what: &str| {
            g.raise(
                Some(20),
                &tr_msg(
                    20,
                    &format!(
                        "niezgodność rodzajów argumentów: {what} dla parametru {} [G 181, 186]",
                        formal.name
                    ),
                ),
            )
        };
        let w0 = self.param_op(callee, pos);
        match act {
            Act::Skip => {}
            Act::Err(code, msg) => self.raise(Some(*code), &tr_msg(*code, msg)),
            Act::Val(v) => {
                if formal.kind != FormalKind::Var || in_results {
                    kind_err(self, "wyrażenie");
                } else if v.flt == formal.int {
                    // STRICT_TYPES [PO 6.2, G 181].
                    let code = if formal.int { 30 } else { 23 };
                    let what = if formal.int {
                        "ułamkowa"
                    } else {
                        "całkowita"
                    };
                    self.raise(
                        Some(code),
                        &tr_msg(
                            code,
                            &format!(
                                "wartość {what} dla {} wielkości {} [G 181]",
                                if formal.int {
                                    "całkowitej"
                                } else {
                                    "ułamkowej"
                                },
                                formal.name
                            ),
                        ),
                    );
                } else {
                    self.store_to(w0, formal.int, *v);
                }
            }
            Act::Block(id) => {
                if formal.kind != FormalKind::Block {
                    kind_err(self, "blok");
                } else {
                    self.bind_block(callee, &formal, *id);
                }
            }
            Act::Func(f) => {
                if formal.kind != FormalKind::Func || in_results {
                    kind_err(self, "funkcja");
                } else {
                    self.bind_func(w0, f);
                }
            }
        }
    }

    /// Wartości pośrednie z pola bloków leżące na stosie zostają skopiowane do miejsc roboczych:
    /// wywołanie z blokiem przez nazwę może je zmienić, a interpreter czytał je wcześniej.
    fn materialize_pool(&mut self) {
        for i in 0..self.stack.len() {
            let v = self.stack[i];
            if matches!(v.loc, Loc::Pool(_)) {
                if v.flt {
                    self.load_am(v);
                } else {
                    self.load_acc(v);
                }
                self.stack[i] = self.store_acc(v.flt);
            }
        }
    }

    /// Podstawia argumenty i wywołuje podprogram `callee`: kontrola rekurencji, zapis do ramki,
    /// `SSL F'` [08 §4.8, G 354–356]. Miejsca robocze argumentów zwalnia wywołujący.
    fn bind_and_call(&mut self, callee: usize, acts: &[Act], call: bool) {
        if acts.iter().any(|a| matches!(a, Act::Block(_))) {
            self.materialize_pool();
        }
        self.spill();
        // Kontrola rekurencji: w podprogramie (`self_check`, prolog), a tu tylko wtedy, gdy samo
        // podstawienie zgłasza błąd (ten błąd ma przyjść po kontroli, jak dotąd) albo nie ma
        // wywołania (`PODSTAW`).
        let self_check = call && self.ug[callee].self_check;
        let active = if self_check {
            None
        } else {
            self.ug[callee].active
        };
        let check = |g: &mut Self, act: Operand| {
            let ok = g.fresh_label("RK");
            let name = g.views[callee].name.clone().unwrap_or_default();
            g.out.ins("UMA", act);
            g.out.ins("SZA", Sym::Label(ok));
            g.raise(None, &recursion_msg(&name));
            g.out.place(ok);
        };
        if let Some(act) = active {
            check(self, act);
        }
        let (at, raised) = (self.out.mark(), self.raised);
        for (pos, a) in acts.iter().enumerate() {
            self.bind_one(callee, pos, a);
        }
        if let (true, Some(act)) = (self_check && self.raised != raised, self.ug[callee].active) {
            let from = self.out.mark();
            check(self, act);
            self.out.move_tail(at, from);
        }
        for a in acts {
            if let Act::Val(v) = a {
                self.release(*v);
            }
        }
        if !call {
            return;
        }
        let frame = Operand::new(Sym::Label(self.ug[callee].frame));
        if let Some(act) = active {
            let one = self.constant(1);
            self.out.ins("UMA", one);
            self.out.ins("PZA", act);
        }
        self.out.ins("SSL", frame);
        if let Some(act) = active {
            // Znacznik zdejmowany przez B: A i M niosą wartość funkcji.
            let zero = self.constant(0);
            self.out.ins("UMB", zero);
            self.out.ins("PMB", act);
        }
    }

    /// Argumenty-wyrażenia ze stosu w kolejności listy i ich rozmieszczenie wg `specs`.
    fn pop_acts(&mut self, specs: &[ArgSpec]) -> Vec<Act> {
        let n = specs.iter().filter(|s| matches!(s, ArgSpec::Expr)).count();
        let mut vals: Vec<Val> = (0..n).map(|_| self.pop()).collect();
        vals.reverse();
        // Wartość z rejestrów trafia do pamięci, zanim zaczniemy pisać do ramki.
        let vals = vals.into_iter().map(|v| self.in_memory(v)).collect();
        self.make_acts(specs, vals)
    }

    // --- Wywołanie funkcji w wyrażeniu -------------------------------------------------------

    /// Wartość funkcji z A / A,M po powrocie: sprawdzenie, że została ustawiona (G 207) i że jest
    /// właściwego rodzaju (strict, PO 6.2). Rodzaj wartości = deklaracja funkcji u wołającego.
    fn value_after_call(&mut self, callee: usize, name: &Name) -> Val {
        let want_int = self.view.func_is_int(name);
        let res = Val {
            loc: Loc::Acc,
            flt: !want_int,
        };
        if self.ug[callee].has_sas && self.views[callee].results.is_empty() {
            return res;
        }
        if !self.ug[callee].has_value {
            self.raise(
                None,
                &format!(
                    "funkcja {name} nie otrzymała wartości (brak n ( ) = a przed WROC, G 207)"
                ),
            );
            return res;
        }
        let flag = self.ug[callee].ret_flag;
        self.check_value(flag, false, name, want_int);
        res
    }

    /// Kontrola znacznika wartości funkcji `flag` (z `bmod`: słowo ramki przez `E'` w B) po
    /// powrocie; A i M bez zmian.
    fn check_value(&mut self, flag: Operand, bmod: bool, name: &Name, want_int: bool) {
        let kind = if want_int { 1 } else { 2 };
        let noval_msg =
            format!("funkcja {name} nie otrzymała wartości (brak n ( ) = a przed WROC, G 207)");
        let code = if want_int { 30 } else { 23 };
        let mism_msg = tr_msg(
            code,
            &format!("wartość funkcji {name} innego rodzaju niż deklaracja [G 181]"),
        );
        if self.value_check_hook(
            (flag, bmod),
            kind,
            (noval_msg.clone(), None, None),
            (mism_msg.clone(), None, Some(code)),
        ) {
            return;
        }
        let k = self.constant(kind);
        let slow = self.fresh_label("RV");
        let noval = self.stub_label(None, &noval_msg, self.line);
        let mism = self.stub_label(Some(code), &mism_msg, self.line);
        // B ≠ znacznik → ścieżka wolna (rozróżnia brak wartości i zły rodzaj); A i M bez zmian.
        self.out.ins_mod("UMB", flag, bmod, false);
        self.out.ins("POB", k);
        self.out.ins("SKO", Sym::Label(slow));
        self.out.ins("SKO", Sym::Label(slow));
        self.slow.push((slow, (flag, bmod), noval, mism));
    }

    /// Wywołanie funkcji definiowanej w wyrażeniu [08 §3.1, G 202].
    pub(super) fn op_call(&mut self, c: &K1Call) -> Result<(), RunError> {
        match &c.target {
            K1Target::Std(k) if crate::interp::is_dbl_function(k) => {
                let acts = self.pop_acts(&c.specs);
                let v = self.dbl_emit(k, &c.specs, &acts, &[], false)?;
                self.release_acts(&acts);
                let v = v.unwrap_or_else(|| {
                    // Funkcja bez wartości użyta w wyrażeniu: najpierw działa, potem błąd [G 314].
                    self.raise(
                        None,
                        &format!("funkcja {k} nie ma wartości, tylko wynik w bloku [G 314]"),
                    );
                    Val::int_const(0)
                });
                self.stack.push(v);
                Ok(())
            }
            K1Target::Std(k) => {
                if !c.specs.iter().all(|s| matches!(s, ArgSpec::Expr)) {
                    return Err(unsupported(
                        self.line,
                        format!("funkcja języka {k} z argumentem innym niż wyrażenie"),
                    ));
                }
                let f = crate::interp::StdFnId::from_key(k);
                if matches!(f, StdFnId::Unsupported(_)) || crate::interp::is_dbl_function(k) {
                    return Err(unsupported(self.line, format!("funkcja {k}")));
                }
                self.std_call(f, c.specs.len() as u32)
            }
            K1Target::Unit(u) => {
                let acts = self.pop_acts(&c.specs);
                self.bind_and_call(*u, &acts, true);
                let v = self.value_after_call(*u, &c.name);
                self.stack.push(v);
                Ok(())
            }
            K1Target::Dynamic => self.call_formal(c),
        }
    }

    /// Wywołanie przez funkcję formalną: wybór celu po adresie `E'` w ramce spośród funkcji
    /// przekazywanych w programie przez nazwę [08 §4.7, G 195].
    fn call_formal(&mut self, c: &K1Call) -> Result<(), RunError> {
        let k3 = c.name.key3();
        let pos = self
            .view
            .args
            .iter()
            .position(|f| f.kind == FormalKind::Func && f.name.key3() == k3);
        let want_int = self.view.func_is_int(&c.name);
        let acts = self.pop_acts(&c.specs);
        let Some(pos) = pos else {
            self.release_acts(&acts);
            self.raise(
                Some(98),
                &tr_msg(
                    98,
                    &format!("brak deklaracji BLOK lub PODPROGRAM {}", c.name),
                ),
            );
            let w = self.alloc_work();
            self.stack.push(Val {
                loc: Loc::Work(w),
                flt: !want_int,
            });
            return Ok(());
        };
        let slot0 = self.param_op(self.cur, pos);
        // Argumenty i wynik trzymają miejsca robocze do końca wyboru celu.
        let mut pinned = Vec::new();
        for a in &acts {
            if let Act::Val(Val {
                loc: Loc::Work(i), ..
            }) = a
            {
                self.pinned.push(*i);
                pinned.push(*i);
            }
        }
        let w = self.alloc_work();
        self.pinned.push(w);
        let res = Val {
            loc: Loc::Work(w),
            flt: !want_int,
        };
        let done = self.fresh_label("FD");
        let cands = self.func_cands.clone();
        let (group, n) = self.shared_group(&cands, &acts, true, true);
        // `E'` do B raz: gałąź następnego kandydata zaczyna się tylko ze skoku po `POB`, więc
        // B dalej ma `E'` (kod kandydata może B zmieniać, ale wraca skokiem na koniec).
        let mut first = true;
        for cand in &cands {
            let (addr_label, unit) = match cand {
                FuncCand::Unit(u) if group.contains(u) => continue,
                FuncCand::Unit(u) => (self.ug[*u].frame, Some(*u)),
                FuncCand::Std(k) => (self.std_surrogate(k), None),
            };
            let next = self.fresh_label("FN");
            let k = self.out.addr_constant(Operand::new(Sym::Label(addr_label)));
            if first {
                self.out.ins("UMB", slot0);
                first = false;
            }
            self.out.ins("POB", k);
            self.out.ins("SKO", Sym::Label(next));
            self.out.ins("SKO", Sym::Label(next));
            match (cand, unit) {
                (_, Some(u)) => {
                    self.bind_and_call(u, &acts, true);
                    let v = self.value_after_call(u, &c.name);
                    self.store_result(res, v);
                }
                (FuncCand::Std(k), None) => self.std_branch(k, &acts, c, res)?,
                _ => unreachable!(),
            }
            self.out.ins("SKO", Sym::Label(done));
            self.out.place(next);
        }
        let nosub = format!("funkcja formalna {} nie ma podstawienia (G 195)", c.name);
        if group.is_empty() {
            self.raise(None, &nosub);
        } else {
            self.shared_call(slot0, &acts, &nosub, true);
            self.out.ins("UMB", slot0);
            let flag = Operand::new(Sym::Abs(0)).plus(2 + 2 * n as i32);
            self.check_value(flag, true, &c.name, want_int);
            self.store_result(
                res,
                Val {
                    loc: Loc::Acc,
                    flt: !want_int,
                },
            );
        }
        self.out.place(done);
        for i in pinned {
            self.pinned.retain(|&p| p != i);
        }
        self.pinned.retain(|&p| p != w);
        self.release_acts(&acts);
        self.stack.push(res);
        Ok(())
    }

    /// Kandydaci funkcji formalnej, które wołający może obsłużyć jednym podstawieniem i jednym
    /// `SSL` przez `E'` w B: podprogramy z wartością funkcji, którym wszystkie argumenty pasują
    /// rodzajem (bez kontroli w czasie wykonania), o tej samej liczbie parametrów i wyników
    /// (znacznik wartości leży za nimi). Zwraca najliczniejszą taką grupę (od dwóch) i jej `n`.
    fn shared_group(
        &self,
        cands: &[FuncCand],
        acts: &[Act],
        value: bool,
        call: bool,
    ) -> (Vec<usize>, usize) {
        let simple = |v: &Val| matches!(v.loc, Loc::Const(..) | Loc::Mem(_) | Loc::Work(_));
        let ok = acts.iter().all(|a| match a {
            Act::Skip => true,
            Act::Val(v) => simple(v),
            _ => false,
        });
        if !ok {
            return (Vec::new(), 0);
        }
        let mut by_n: Vec<(usize, Vec<usize>)> = Vec::new();
        for cand in cands {
            let FuncCand::Unit(u) = cand else { continue };
            let (cv, ug) = (&self.views[*u], &self.ug[*u]);
            // Bez `value` (formuła bez wyników, `PODSTAW`) liczą się tylko argumenty; `PODSTAW`
            // (bez `call`) nie dopuszcza znacznika aktywności.
            let bad_value = value && (!ug.has_value || ug.has_sas);
            if bad_value || (ug.active.is_some() && !(call && ug.self_check)) {
                continue;
            }
            let fits = acts.len() <= cv.args.len()
                && acts.iter().zip(&cv.args).all(|(a, f)| match a {
                    Act::Val(v) => f.kind == FormalKind::Var && v.flt != f.int,
                    _ => true,
                });
            if !fits {
                continue;
            }
            let n = if value {
                cv.args.len() + cv.results.len()
            } else {
                0
            };
            match by_n.iter_mut().find(|(m, _)| *m == n) {
                Some((_, us)) => us.push(*u),
                None => by_n.push((n, vec![*u])),
            }
        }
        by_n.into_iter()
            .filter(|(_, us)| us.len() >= 2)
            .max_by_key(|(_, us)| us.len())
            .map_or((Vec::new(), 0), |(n, us)| (us, n))
    }

    /// Wspólny zapis argumentów i (z `call`) wywołanie przez `E'` w B: pusty `E'` to błąd braku
    /// podstawienia. Układ ramki G 354: parametr `k` pod `E' + 2 + 2k`.
    fn shared_call(&mut self, slot0: Operand, acts: &[Act], nosub: &str, call: bool) {
        let stub = self.stub_label(None, nosub, self.line);
        self.out.ins("UMA", slot0);
        self.out.ins("SZA", Sym::Label(stub));
        self.out.ins("UMB", slot0);
        for (pos, a) in acts.iter().enumerate() {
            let Act::Val(v) = a else { continue };
            let dst = Operand::new(Sym::Abs(0)).plus(2 + 2 * pos as i32);
            if v.flt {
                self.load_am(*v);
                self.out.ins_mod("PAM", dst, true, false);
            } else {
                self.load_acc(*v);
                self.out.ins_mod("PZA", dst, true, false);
            }
        }
        if call {
            self.out
                .ins_mod("SSL", Operand::new(Sym::Abs(0)), true, false);
        }
    }

    fn release_acts(&mut self, acts: &[Act]) {
        for a in acts {
            if let Act::Val(v) = a {
                self.release(*v);
            }
        }
    }

    /// Wynik z A/AM do miejsca roboczego wyniku wywołania przez funkcję formalną.
    fn store_result(&mut self, res: Val, v: Val) {
        let Loc::Work(w) = res.loc else {
            unreachable!("wynik w miejscu roboczym")
        };
        if v.flt {
            self.out.ins("PAM", Sym::Work(w));
        } else {
            self.out.ins("PZA", Sym::Work(w));
        }
    }

    /// Gałąź funkcji języka przekazanej przez nazwę: argumenty jak w wywołaniu bezpośrednim.
    fn std_branch(&mut self, k: &str, acts: &[Act], c: &K1Call, res: Val) -> Result<(), RunError> {
        if crate::interp::is_dbl_function(k) {
            // Funkcja dwuprecyzyjna: usługa 25 z blokami z miejsca wywołania; wartość mają tylko
            // `IDK` i `CZD` [G 314].
            let Some(v) = self.dbl_emit(k, &c.specs, acts, &[], false)? else {
                self.raise(
                    None,
                    &format!("funkcja {k} nie ma wartości, tylko wynik w bloku [G 314]"),
                );
                return Ok(());
            };
            self.load_result(v);
            self.store_result(res, Val { loc: Loc::Acc, ..v });
            self.release(v);
            return Ok(());
        }
        let f = crate::interp::StdFnId::from_key(k);
        let vals: Option<Vec<Val>> = acts
            .iter()
            .map(|a| match a {
                Act::Val(v) => Some(*v),
                _ => None,
            })
            .collect();
        let bad = matches!(f, StdFnId::Unsupported(_))
            || vals.is_none()
            || crate::interp::std_check_args(f, acts.len(), self.line).is_err()
            || acts.len() as u32 > STD_MAX_ARGS
            || matches!(k, "CHR" | "BTM");
        if bad {
            self.raise(
                None,
                &format!(
                    "funkcja {k} podstawiona do {} z niewłaściwymi argumentami",
                    c.name
                ),
            );
            return Ok(());
        }
        let vals = vals.expect("sprawdzone");
        let saved = std::mem::take(&mut self.stack);
        self.stack = vals;
        let r = self.std_call(f, acts.len() as u32);
        let mut v = self.pop();
        self.stack = saved;
        r?;
        // Przekazanie rodzaju: wartość funkcji języka ma rodzaj obliczony, a wołający oczekuje
        // swojego (strict, PO 6.2).
        if v.flt == !res.flt {
            let code = if !res.flt { 30 } else { 23 };
            self.raise(
                Some(code),
                &tr_msg(
                    code,
                    &format!("wartość funkcji {} innego rodzaju niż deklaracja", c.name),
                ),
            );
            return Ok(());
        }
        if !v.is_acc() {
            // Wynik usługi leży w pamięci: kopia do miejsca wyniku.
            self.load_result(v);
            v = Val { loc: Loc::Acc, ..v };
        }
        self.store_result(res, v);
        Ok(())
    }

    /// Wartość z pamięci do A (całkowita) albo A, M (ułamkowa).
    fn load_result(&mut self, v: Val) {
        if v.flt {
            self.load_am(v);
        } else {
            self.load_acc(v);
        }
    }

    // --- Zdania: formuła operacyjna i PODSTAW -------------------------------------------------

    /// Nazwa i lista argumentów wywołania zapisanego w RPN (ostatni element) [G 189].
    fn call_parts(call: &Expr) -> (Name, Vec<ArgSpec>) {
        match call.items.last().expect("wywołanie: puste wyrażenie") {
            Item::UserCall { name, args } => (name.clone(), args.clone()),
            Item::Index { name, argc } | Item::Call { func: name, argc } => {
                (name.clone(), vec![ArgSpec::Expr; *argc])
            }
            Item::Var(name) => (name.clone(), Vec::new()),
            _ => unreachable!("parser: wywołanie kończy się wywołaniem"),
        }
    }

    /// Wartości argumentów-wyrażeń wywołania (ciąg operacji bez ostatniego elementu).
    fn call_args(&mut self, call: &Expr, specs: &[ArgSpec]) -> Result<Vec<Act>, RunError> {
        let ops = self.view.exprs[call.id as usize].clone();
        let saved = self.stack.len();
        self.expr_ops(&ops)?;
        debug_assert!(self.stack.len() >= saved);
        Ok(self.pop_acts(specs))
    }

    fn unit_target(&self, name: &Name) -> Result<usize, RunError> {
        match self.view.unit_of(name) {
            Some(u) if !self.view.formal_funcs.contains(&name.key3()) => Ok(u),
            _ => Err(unsupported(
                self.line,
                format!("{name} jako formuła operacyjna lub PODSTAW: cel inny niż podprogram"),
            )),
        }
    }

    /// `PODSTAW : n (a1,…)`: podstawienie bez wykonania [G 189, 08 §3.3].
    pub(super) fn podstaw(&mut self, call: &Expr) -> Result<(), RunError> {
        let (name, specs) = Self::call_parts(call);
        if self.view.formal_funcs.contains(&name.key3()) {
            return self.formal_target(&name, &specs, call, None);
        }
        if self.dbl_key(&name).as_deref() == Some("DRD") {
            let acts = self.call_args(call, &specs)?;
            self.dbl_emit("DRD", &specs, &acts, &[], true)?;
            self.release_acts(&acts);
            return Ok(());
        }
        let u = self.unit_target(&name)?;
        let acts = self.call_args(call, &specs)?;
        self.bind_and_call(u, &acts, false);
        Ok(())
    }

    /// Formuła operacyjna albo `PODSTAW` przez funkcję formalną: cel wybierany po adresie `E'`
    /// spośród podprogramów przekazywanych w programie przez nazwę [08 §4.7, G 195]; każdy cel ma
    /// własny ciąg podstawienia (i kopiowania wyników).
    fn formal_target(
        &mut self,
        name: &Name,
        specs: &[ArgSpec],
        call: &Expr,
        results: Option<&[Formal]>,
    ) -> Result<(), RunError> {
        let k3 = name.key3();
        let pos = self
            .view
            .args
            .iter()
            .position(|f| f.kind == FormalKind::Func && f.name.key3() == k3);
        let acts = self.call_args(call, specs)?;
        let Some(pos) = pos else {
            self.release_acts(&acts);
            self.raise(
                Some(98),
                &tr_msg(98, &format!("brak deklaracji BLOK lub PODPROGRAM {name}")),
            );
            return Ok(());
        };
        let slot0 = self.param_op(self.cur, pos);
        let mut pinned = Vec::new();
        for a in &acts {
            if let Act::Val(Val {
                loc: Loc::Work(i), ..
            }) = a
            {
                self.pinned.push(*i);
                pinned.push(*i);
            }
        }
        let done = self.fresh_label("FD");
        let mut first = true;
        let cands = self.func_cands.clone();
        let shared = results.is_none_or(|r| r.is_empty());
        let group = if shared {
            self.shared_group(&cands, &acts, false, results.is_some()).0
        } else {
            Vec::new()
        };
        for cand in cands {
            // Funkcje języka: tylko dwuprecyzyjne w formule (`DRD` także w `PODSTAW`).
            let (frame, unit) = match &cand {
                FuncCand::Unit(u) if group.contains(u) => continue,
                FuncCand::Unit(u) => (self.ug[*u].frame, Some(*u)),
                FuncCand::Std(k)
                    if crate::interp::is_dbl_function(k) && (results.is_some() || k == "DRD") =>
                {
                    (self.std_surrogate(k), None)
                }
                FuncCand::Std(_) => continue,
            };
            let next = self.fresh_label("FN");
            let k = self.out.addr_constant(Operand::new(Sym::Label(frame)));
            // `E'` w B od pierwszego `UMB` (jak w `call_formal`).
            if first {
                self.out.ins("UMB", slot0);
                first = false;
            }
            self.out.ins("POB", k);
            self.out.ins("SKO", Sym::Label(next));
            self.out.ins("SKO", Sym::Label(next));
            match (&cand, unit, results) {
                (_, Some(u), Some(r)) => self.formula_unit(u, r, acts.clone()),
                (_, Some(u), None) => self.bind_and_call(u, &acts, false),
                (FuncCand::Std(k), None, r) => {
                    let subst = r.is_none();
                    if let Some(v) = self.dbl_emit(k, specs, &acts, r.unwrap_or(&[]), subst)? {
                        self.release(v);
                    }
                }
                _ => unreachable!(),
            }
            self.out.ins("SKO", Sym::Label(done));
            self.out.place(next);
        }
        let nosub = format!("funkcja formalna {name} nie ma podstawienia (G 195)");
        if group.is_empty() {
            self.raise(None, &nosub);
        } else {
            self.shared_call(slot0, &acts, &nosub, results.is_some());
        }
        self.out.place(done);
        for i in pinned {
            self.pinned.retain(|&p| p != i);
        }
        self.release_acts(&acts);
        Ok(())
    }

    /// Formuła operacyjna `([w1,…]) = n (a1,…)` [G 180–184, 08 §3.2].
    pub(super) fn formula(&mut self, results: &[Formal], call: &Expr) -> Result<(), RunError> {
        let (name, specs) = Self::call_parts(call);
        if self.view.formal_funcs.contains(&name.key3()) {
            return self.formal_target(&name, &specs, call, Some(results));
        }
        if let Some(key) = self.dbl_key(&name) {
            let acts = self.call_args(call, &specs)?;
            if let Some(v) = self.dbl_emit(&key, &specs, &acts, results, false)? {
                self.release(v);
            }
            self.release_acts(&acts);
            return Ok(());
        }
        let u = self.unit_target(&name)?;
        let acts = self.call_args(call, &specs)?;
        self.formula_unit(u, results, acts);
        Ok(())
    }

    /// Podstawienie, wywołanie i pobranie wyników formuły operacyjnej dla podprogramu `u`.
    fn formula_unit(&mut self, u: usize, results: &[Formal], mut acts: Vec<Act>) {
        let (nargs, fres) = {
            let cv = &self.views[u];
            (cv.args.len(), cv.results.clone())
        };
        // Listy wyników równej długości; pusta = forma łączna [G 183–184].
        if !results.is_empty() && results.len() != fres.len() {
            self.release_acts(&acts);
            self.raise(
                Some(20),
                &tr_msg(
                    20,
                    &format!(
                        "lista wyników ({}) różna od listy wyników formalnych ({}) [G 183]",
                        results.len(),
                        fres.len()
                    ),
                ),
            );
            return;
        }
        for (i, (r, f)) in results.iter().zip(&fres).enumerate() {
            if r.kind != f.kind {
                self.release_acts(&acts);
                self.raise(
                    Some(20),
                    &tr_msg(
                        20,
                        &format!("niezgodność rodzajów wyniku {} [G 183, 186]", r.name),
                    ),
                );
                return;
            }
            if r.kind == FormalKind::Block {
                let a = match self.view.block_id(&r.name) {
                    Some(id) => Act::Block(id),
                    None => Act::Err(
                        98,
                        format!("brak deklaracji BLOK {} (argument *{})", r.name, r.name),
                    ),
                };
                while acts.len() <= nargs + i {
                    acts.push(Act::Skip);
                }
                acts[nargs + i] = a;
            }
        }
        self.bind_and_call(u, &acts, true);
        // Po powrocie wyniki proste są kopiowane, nie przekazywane przez nazwę [G 183, 08 §4.4].
        for (r, f) in results.iter().zip(&fres) {
            if r.kind != FormalKind::Var {
                continue;
            }
            let flag = self.ug[u]
                .res_flags
                .iter()
                .find(|(s, _)| *s == f.index)
                .map(|x| x.1);
            if let Some(flag) = flag {
                let unset_msg = format!(
                    "wynik {} nie otrzymał wartości w podprogramie (G 194)",
                    f.name
                );
                if !self.result_check_hook(flag, (unset_msg.clone(), None, None)) {
                    let unset = self.stub_label(None, &unset_msg, self.line);
                    self.out.ins("UMA", flag);
                    self.out.ins("SZA", Sym::Label(unset));
                }
            }
            let src = Val {
                loc: Loc::Mem(self.ug[u].slot_ops[f.index as usize]),
                flt: !f.int,
            };
            if let Some(id) = self.view.block_id(&r.name) {
                let bint = self.view.blocks[id as usize].int;
                if bint != f.int {
                    self.type_mismatch(&r.name, bint);
                    continue;
                }
                self.store_elem(id, blocks::Pos::Const(0), src);
            } else if let Some((slot, int)) = self.view.simple_var(&r.name) {
                if int != f.int {
                    self.type_mismatch(&r.name, int);
                    continue;
                }
                self.store_var(slot, int, src);
            } else {
                // Nazwa użyta tylko jako wynik: nikt jej nie czyta, więc własne słowa wystarczą.
                let int = self.is_int_result(&r.name);
                if int != f.int {
                    self.type_mismatch(&r.name, int);
                    continue;
                }
                let dst = Operand::new(
                    self.out
                        .add_var_words(r.name.text.clone(), if int { 1 } else { 2 }),
                );
                self.store_to(dst, int, src);
            }
        }
    }

    /// Typ zmiennej spoza tablicy symboli: tylko deklaracja `CALKOWITE` (klucze bez slotu nie są
    /// widoczne, więc domyślnie ułamkowa).
    fn is_int_result(&self, n: &Name) -> bool {
        let _ = n;
        false
    }

    fn type_mismatch(&mut self, who: &Name, want_int: bool) {
        let code = if want_int { 30 } else { 23 };
        self.raise(
            Some(code),
            &tr_msg(
                code,
                &format!("niezgodność rodzaju wyniku dla {who} [G 181]"),
            ),
        );
    }

    /// Skoki wstawki, które interpreter zgłasza jako błąd w chwili skoku (K8): poza wstawkę pod
    /// adres bezwzględny od `SYS_WORDS` albo `* ± n` poza `0..=długość`, oraz powrót z pułapki
    /// (`SKO 35`) w programie głównym [PO 10.7, 13 §5.2]. Taki skok dostaje cel w zaczepie błędu
    /// (rodzaj, numer translatora i wiersz jak w interpreterze), więc błąd wystąpi dopiero po
    /// wykonaniu skoku, razem z jego skutkami ubocznymi (`SUB`, `SLR`). Zwraca nazwy
    /// syntetyczne celów dla asemblera wstawki. Cele z nazwą, z modyfikacją B i pośrednie nie są
    /// statyczne i zostają bez zmian (`docs/kompilator.md` §18).
    fn sas_guard_jumps(&mut self, insert: &mut crate::sas::Insert) -> Vec<(String, Operand)> {
        use crate::sas::JumpTarget;
        let (sys, trap) = (
            crate::interp::SYS_WORDS as i64,
            crate::interp::TRAP_RET as i64,
        );
        let len = insert.len() as i64;
        let mut out = Vec::new();
        for j in insert.static_jumps() {
            let (translator, msg) = match j.target {
                JumpTarget::Abs(t) if t == trap && self.cur == 0 => (
                    Some(32),
                    "błąd translacji 32: WROC w programie głównym".to_string(),
                ),
                JumpTarget::Abs(t) if t >= sys => {
                    (None, format!("skok poza wstawkę SAS (adres {t})"))
                }
                JumpTarget::Rel(r) if !(0..=len).contains(&r) => {
                    (None, format!("skok poza wstawkę SAS (przesunięcie {r})"))
                }
                _ => continue,
            };
            let stub = self.stub_label(translator, &msg, self.line);
            let name = format!("\u{1}ZSKOK{}", out.len());
            insert.redirect_jump(j.index, &name);
            out.push((name, Operand::new(Sym::Label(stub))));
        }
        out
    }

    /// Wstawka SAS w miejscu zdania [13 §1, §5]: kod wklejony w obraz, nazwy z listy dostają
    /// prawdziwe adresy zmiennych, bloków i słów ramki (bez kopiowania jak w interpreterze).
    pub(super) fn sas(
        &mut self,
        pc: usize,
        raw: &[crate::source::RawLine],
    ) -> Result<(), RunError> {
        // Lista nazw obowiązuje we wszystkich dalszych wstawkach [PO 10.2].
        let mut list: std::collections::HashSet<String> = Default::default();
        for s in &self.ast.sentences[..=pc] {
            if let Stmt::Sas { names, .. } = &s.node {
                list.extend(names.iter().map(|n| n.key4().text()));
            }
        }
        let mut insert = crate::sas::parse(raw, &list)
            .map_err(|e| unsupported(self.line, format!("wstawka SAS: {}", e.message)))?;
        let guards = self.sas_guard_jumps(&mut insert);
        let v = self.view;
        let formals: Vec<&K1Formal> = v.args.iter().chain(&v.results).collect();
        let mut names = Vec::new();
        let mut set_results = Vec::new();
        for n in insert.var_names() {
            let k = formals.iter().position(|f| f.name.key4().text() == n);
            let op = if let Some(k) = k {
                if formals[k].kind == FormalKind::Var && k >= v.args.len() {
                    set_results.push(formals[k].index);
                }
                self.param_op(self.cur, k)
            } else if let Some(id) = v.block_by_text(&n) {
                Operand::new(Sym::Pool(0)).plus(v.blocks[id as usize].rel as i32)
            } else if let Some((slot, _)) = v.slot_by_text(&n) {
                self.slot_op(slot)
            } else {
                return Err(unsupported(self.line, format!("wstawka SAS: nazwa {n}")));
            };
            names.push((n, op));
        }
        names.extend(guards);
        self.spill();
        // Znacznik „wynik ma wartość” jeszcze przed wstawką: powrót z niej (`WRO`) opuszcza
        // jednostkę i kod po wstawce się nie wykona [G 194].
        for slot in set_results {
            self.mark_set(slot);
        }
        self.out.add_insert(insert, names);
        Ok(())
    }

    /// `SUM(I,N,W)` / `ILN(I,N,W)` ≡ `s = W(N); *) s = s ∘ W(I); POWTORZ : I = N−1(−1)0`; po wykonaniu
    /// `I = 0` [04 §4, G 305–306]. Pierwszy składnik zastępuje element neutralny; `W` liczy się
    /// dwa razy w kodzie (pierwszy obieg przed pętlą).
    pub(super) fn op_sum(&mut self, sp: &crate::interp::K1Sum) -> Result<(), RunError> {
        let fname = if sp.product { "ILN" } else { "SUM" };
        let var = match (sp.slot, sp.block) {
            (Some(s), _) => self.slot_op(s),
            (None, Some(b)) if !self.block(b).formal => {
                Operand::new(Sym::Pool(0)).plus(self.block(b).rel as i32)
            }
            _ => {
                return Err(unsupported(
                    self.line,
                    format!("{fname} ze zmienną bloku formalnego"),
                ))
            }
        };
        if !sp.int || (sp.block.is_some() && !self.block(sp.block.unwrap_or(0)).int) {
            self.raise(
                None,
                &format!("{fname}: zmienna kontrolująca musi być całkowita"),
            );
            self.stack.push(Val::flt_const(Flt48::ZERO));
            return Ok(());
        }
        self.expr_ops(&sp.n_code)?;
        let n = self.pop();
        if n.flt {
            self.release(n);
            self.raise(None, &format!("{fname}: N musi być całkowite"));
            self.stack.push(Val::flt_const(Flt48::ZERO));
            return Ok(());
        }
        let n = self.in_memory(n);
        // N < 0 daje pętlę bez końca: błąd.
        let neg = self.stub_label(
            None,
            &format!("{fname}: ujemne N daje pętlę bez końca"),
            self.line,
        );
        // `+ 0`: −0 (np. `N − N` przez `ODA`) nie jest ujemne i zmienna dostaje +0 jak
        // w interpreterze; `SMA` patrzy tylko na bit znaku.
        self.load_acc(n);
        let z = self.constant(0);
        self.out.ins("DOA", z);
        self.out.ins("SMA", Sym::Label(neg));
        self.out.ins("PZA", var);
        // Pierwszy składnik: W(N).
        self.expr_ops(&sp.w_code)?;
        let w = self.pop();
        let flt = w.flt;
        let accw = self.alloc_work();
        self.pinned.push(accw);
        let acc = Operand::new(Sym::Work(accw));
        self.store_to(acc, !flt, w);
        let (lp, done) = (self.fresh_label("SL"), self.fresh_label("SD"));
        let one = self.constant(Int24::ONE.to_word());
        self.out.place(lp);
        self.out.ins("UMA", var);
        self.out.ins("SZA", Sym::Label(done));
        self.out.ins("ODA", one);
        self.out.ins("PZA", var);
        self.expr_ops(&sp.w_code)?;
        let w2 = self.pop();
        let w2 = self.in_memory(w2);
        self.stack.push(Val {
            loc: Loc::Mem(acc),
            flt,
        });
        self.stack.push(w2);
        self.binop(if sp.product { BinOp::Mul } else { BinOp::Add })?;
        let r = self.pop();
        self.store_to(acc, !flt, r);
        self.out.ins("SKO", Sym::Label(lp));
        self.out.place(done);
        if let Some(slot) = sp.slot {
            self.mark_set(slot);
        }
        self.pinned.retain(|&p| p != accw);
        self.stack.push(Val {
            loc: Loc::Work(accw),
            flt,
        });
        Ok(())
    }

    /// Ścieżki wolne sprawdzenia wartości funkcji (na końcu jednostki): brak wartości (zero) albo
    /// zły rodzaj.
    pub(super) fn emit_slow(&mut self) {
        for (l, (flag, bmod), noval, mism) in std::mem::take(&mut self.slow) {
            self.out.place(l);
            if bmod {
                // B niesie znacznik (`UMB flag +`).
                self.out.ins("ZBA", Sym::Abs(0));
            } else {
                self.out.ins("UMA", flag);
            }
            self.out.ins("SZA", Sym::Label(noval));
            self.out.ins("SKO", Sym::Label(mism));
        }
    }
}
