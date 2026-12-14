//! Generator kodu K2: zdania SAKO → postać symboliczna ZAM-41 (docs/kompilator.md §4).
//!
//! Wyrażenia wchodzą jako RPN interpretera ([`K1Op`], ta sama analiza i te same błędy translacji).
//! Generator prowadzi stos operandów czasu kompilacji: stała, zmienna, miejsce robocze, wartość
//! w akumulatorze (całkowita w A, ułamkowa w AM). Kod powstaje dopiero przy działaniu. Najwyżej
//! jeden operand naraz leży w A/AM; zanim rejestry zostaną nadpisane, wartość jest odkładana
//! do miejsca roboczego (`PZA`/`PAM`).
//!
//! Działania ułamkowe to `DOZ`/`ODZ`/`MNZ`/`DZZ` (te same działania `Flt48` co w interpreterze);
//! konwersje, porównania ułamkowych, funkcje standardowe i `DRUKUJ`/`CZYTAJ` ułamkowe to usługi
//! gospodarza ([`Service`]).

mod blocks;
mod calls;
mod dbl;
mod hooks;
mod host;
mod logic;

use super::asm::{ChapterMeta, LabelId, Operand, Param, PmBlock, PmVar, Program, RtError, Sym};
use super::rt::{
    std_code, Service, DRUM_READ, DRUM_WRITE, STD_MAX_ARGS, STD_POW, TAPE_BTM, TAPE_CHANGE,
    TAPE_CHR, TAPE_CLOSE,
};
use crate::ast::{BinOp, Expr, LValue, Labeled, Program as Ast, ReadItem, Rel, Stmt, Target};
use crate::ast::{FormalKind, Item};
use crate::interp::{
    stmt_label, tekst_of, tekst_wierszy_of, ErrorKind, K1Op, K1Target, K1Tgt, K1View, RunError,
    StdFnId, JUMP_INTO_LOOP_IS_ERROR,
};
use crate::num::flt48::Flt48;
use crate::num::int24::Int24;

/// Słowo −0 (sam bit znaku): maska znaku dla `MNL` i wartość graniczna.
const SIGN_WORD: u32 = 0x80_0000;
/// Największa liczba całkowita: `MAX + MAX` daje przeniesienie, czyli ustawia N.
const MAX_WORD: u32 = 0x7F_FFFF;
/// Maska modułu słowa (do `MNL`): zdejmuje znak z pierwszego słowa liczby ułamkowej.
const MAG_MASK: u32 = 0x7F_FFFF;

/// Miejsce wartości operandu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Loc {
    /// Stała: słowo (całkowita) albo para słów (ułamkowa).
    Const(u32, u32),
    /// Zmienna prosta, słowo ramki albo wymiaru bloku (operand w pamięci).
    Mem(Operand),
    /// Miejsce robocze (dwa słowa).
    Work(u32),
    /// Wartość w A (całkowita) albo AM (ułamkowa).
    Acc,
    /// Słowo pola bloków (adres względem jego początku, może być ujemny): element o stałej
    /// pozycji albo element zerowy.
    Pool(i32),
    /// Stała-adres z puli (`ADR(A)`).
    AddrConst(u32),
}

/// Operand czasu kompilacji: miejsce i typ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Val {
    loc: Loc,
    flt: bool,
}

impl Val {
    fn int(loc: Loc) -> Val {
        Val { loc, flt: false }
    }

    fn flt(loc: Loc) -> Val {
        Val { loc, flt: true }
    }

    fn int_const(w: u32) -> Val {
        Val::int(Loc::Const(w, 0))
    }

    fn flt_const(f: Flt48) -> Val {
        let (a, b) = f.to_words();
        Val::flt(Loc::Const(a, b))
    }

    fn is_acc(self) -> bool {
        self.loc == Loc::Acc
    }
}

fn unsupported(line: u32, what: impl std::fmt::Display) -> RunError {
    RunError {
        kind: ErrorKind::Unsupported,
        code: None,
        translator_code: None,
        cause: None,
        line,
        message: format!("nieobsługiwane przez kompilator (K5): {what}"),
    }
}

/// Dane jednostki (programu głównego albo podprogramu) potrzebne generatorowi przed i w trakcie
/// generowania kodu: miejsca zmiennych, ramka G 354 i blok formalny.
struct UnitGen {
    /// Etykieta `F'` ramki (słowo adresu powrotu); program główny jej nie używa.
    frame: LabelId,
    /// Operand zmiennej po slocie: zmienna obrazu albo słowo ramki (formalna prosta).
    slot_ops: Vec<Operand>,
    /// Słowa wymiarów po numerze bloku (bloki ze `STRUKTURA` i formalne), inaczej puste.
    dim_ops: Vec<Vec<Operand>>,
    /// Słowo-wskaźnik `SKO baza +` bloku formalnego (słowo 0 pary w ramce).
    block_ptr: Vec<Option<Operand>>,
    /// Wartość funkcji (2 słowa) i znacznik jej ustawienia (0 brak, 1 całkowita, 2 ułamkowa).
    ret_val: Operand,
    ret_flag: Operand,
    /// Czy jednostka ma zdania `n ( ) = a`.
    has_value: bool,
    /// Czy ciało ma wstawkę SAS: wartość funkcji bez wyniku listowego wraca w A / A,M (`WRO F'`)
    /// bez znacznika [13 §5.2, G 356].
    has_sas: bool,
    /// Znaczniki „wynik prosty ma wartość” po slocie (wyniki proste jednostki).
    res_flags: Vec<(u32, Operand)>,
    /// Znacznik aktywności (tylko jednostki mogące wywołać same siebie: kontrola rekurencji).
    active: Option<Operand>,
    /// Kontrola rekurencji i znacznik aktywności w samym podprogramie (prolog i `WROC`), a nie
    /// u każdego wołającego: jednostki z `active` bez wstawek SAS (wstawka może wracać sama).
    self_check: bool,
}

struct Gen<'a> {
    ast: &'a Ast,
    /// Widoki jednostek wszystkich rozdziałów i bieżącego rozdziału.
    chapters: &'a [Vec<K1View>],
    views: &'a [K1View],
    /// Widok bieżącej jednostki.
    view: &'a K1View,
    cur: usize,
    ug: Vec<UnitGen>,
    out: Program,
    /// Etykieta wejścia „przez przejście” na początek zdania `start..=end` (indeks − `start`)
    /// i wejścia „przez skok na etykietę” (za inicjalizacjami zasięgów przed etykietą).
    fall: Vec<LabelId>,
    jump: Vec<LabelId>,
    /// Zdanie `POWTORZ` → etykieta powrotu pętli: tuż za jego `i = j` w zdaniu z gwiazdką.
    back: std::collections::HashMap<usize, LabelId>,
    stack: Vec<Val>,
    /// Zajęte miejsca robocze bieżącej jednostki (od `work_base`; każda jednostka ma własne,
    /// bo wywołanie w środku wyrażenia nie może zniszczyć wartości pośrednich wołającego).
    work_used: Vec<bool>,
    work_base: u32,
    /// Indeks bieżącego rozdziału.
    chap: u32,
    /// Miejsca robocze, których `release` nie zwalnia (indeksy przypisania wielokrotnego).
    pinned: Vec<u32>,
    /// Operandy usług wyliczone w bieżącym zdaniu (`int_operand`): zwalniane po zdaniu.
    stmt_temps: Vec<Val>,
    /// Wejścia na końcowe wywołania błędów (skoki do wnętrza zasięgu, zły numer w `SKOCZ WEDLUG`)
    /// z opisem błędu (wiersz 0: wiersz rozkazu wywołania).
    stubs: Vec<(LabelId, RtError)>,
    /// Wspólne zaczepy błędów i kontroli bieżącego rozdziału (`gen/hooks.rs`).
    hooks: hooks::Hooks,
    /// Liczba wywołań błędów wygenerowanych dotąd (czy podstawienie argumentów zgłasza błąd).
    raised: u32,
    /// Pierwsza pozycja programu w bieżącym rozdziale (użycia zaczepów liczy `emit_hooks`).
    chapter_item: usize,
    /// Ścieżki wolne sprawdzenia wartości funkcji: etykieta, znacznik, błędy (brak, rodzaj).
    slow: Vec<(LabelId, hooks::FlagRef, LabelId, LabelId)>,
    /// Jednostki, które mogą (pośrednio) wywołać same siebie.
    cyclic: Vec<bool>,
    /// Funkcje przekazywane przez nazwę w programie: możliwe cele wywołań funkcji formalnych.
    func_cands: Vec<FuncCand>,
    /// Adresy zastępcze funkcji języka (słowa `E'`, `E"`), etykiety po kluczu.
    std_sur: Vec<(String, LabelId)>,
    /// Etykieta pierwszego zdania programu głównego bieżącego rozdziału (wejście).
    main_entry: LabelId,
    line: u32,
    seq: u32,
    /// Nazwa bloku z bieżącego użycia (komunikat błędu 24); `None` = nazwa 4-znakowa bloku.
    elem_name: Option<String>,
}

/// Zmienna sterująca `POWTORZ`.
#[derive(Clone, Copy)]
struct LoopVar {
    op: Operand,
    slot: Option<u32>,
    int: bool,
}

/// Cel wywołania przez funkcję formalną.
#[derive(Clone, Debug, PartialEq, Eq)]
enum FuncCand {
    Unit(usize),
    Std(String),
}

/// Generuje program symboliczny: rozdziały po kolei (program główny i podprogramy każdego).
/// `start` to indeks rozdziału startowego (`KONIEC : n`); `None` = rozdział o tym numerze nie
/// istnieje i wykonanie zaczyna się błędem RN [G 389].
pub(super) fn generate(
    ast: &Ast,
    chapters: &[Vec<K1View>],
    start: Option<usize>,
    start_number: Option<u32>,
) -> Result<Program, RunError> {
    let views = &chapters[0][..];
    let view = &views[0];
    let mut g = Gen {
        ast,
        chapters,
        views,
        view,
        cur: 0,
        ug: Vec::new(),
        out: Program::new(),
        fall: Vec::new(),
        jump: Vec::new(),
        back: Default::default(),
        stack: Vec::new(),
        work_used: Vec::new(),
        work_base: 0,
        chap: 0,
        pinned: Vec::new(),
        stmt_temps: Vec::new(),
        stubs: Vec::new(),
        hooks: Default::default(),
        raised: 0,
        chapter_item: 0,
        slow: Vec::new(),
        cyclic: Vec::new(),
        func_cands: Vec::new(),
        std_sur: Vec::new(),
        main_entry: 0,
        line: 0,
        seq: 0,
        elem_name: None,
    };
    g.out.mode = view.mode;
    g.out.header_keys = view.header_keys;
    g.out.programs = view.programs;
    g.out.start_chapter = start.unwrap_or(0);
    g.program(start, start_number)?;
    g.out.optimize();
    Ok(g.out)
}

impl Gen<'_> {
    fn program(&mut self, start: Option<usize>, start_number: Option<u32>) -> Result<(), RunError> {
        // Rozdział startowy nie istnieje: wykonanie zaczyna się błędem RN (stop, przyczyna 2).
        if start.is_none() {
            let l = self.out.new_label("START", true);
            self.out.place(l);
            self.out.entry_label = Some(l);
            let n = start_number.unwrap_or(0);
            let idx = self.out.errors.len() as u32;
            self.out.errors.push(RtError {
                message: format!("nie istnieje rozdział o numerze {n} (przyczyna 2)"),
                code: Some(crate::hcode::HCode::Rn),
                translator: None,
                line: 0,
            });
            self.out.call(Service::Blad, &[Param::Imm(idx)]);
        }
        for ci in 0..self.chapters.len() {
            self.chapter(ci)?;
        }
        Ok(())
    }

    /// Kod jednego rozdziału: program główny i podprogramy; zakres kodu i zmiennych regeneruje
    /// się przy wejściu do rozdziału [G 215].
    fn chapter(&mut self, ci: usize) -> Result<(), RunError> {
        self.views = &self.chapters[ci];
        self.view = &self.views[0];
        self.chap = ci as u32;
        // Rozdziały nakładają się w pamięci: stałe, miejsca robocze i bloki liczą się od zera.
        self.out.begin_chapter();
        self.work_base = 0;
        self.ug.clear();
        self.cyclic.clear();
        self.func_cands.clear();
        let v = self.view;
        let start = self.out.new_label(format!("CH{}", v.chapter_number), true);
        let end = self
            .out
            .new_label(format!("CH{}E", v.chapter_number), false);
        self.out.place(start);
        self.chapter_item = self.out.mark();
        let first_var = self.out.var_count();
        self.analyze_calls();
        for u in 0..self.views.len() {
            self.alloc_unit(u);
        }
        let mut tables: Vec<(u32, Vec<u32>)> = Vec::new();
        for (rel, words) in &v.tables {
            tables.push((*rel as u32, words.clone()));
        }
        self.out.pool_top = v.pool_top as u32;
        let mut entry = None;
        for u in 0..self.views.len() {
            self.gen_unit(u)?;
            if u == 0 {
                entry = Some(self.main_entry);
            }
        }
        self.emit_surrogates();
        self.emit_hooks();
        self.out.place(end);
        let v = self.view;
        let mut zero_flt = Vec::new();
        for &(rel, n) in &v.zero_flt {
            zero_flt.push((rel as u32, n as u32));
        }
        for t in &tables {
            self.out.pool_init.push(t.clone());
        }
        let (z1, z2) = Flt48::ZERO.to_words();
        for &(rel, n) in &v.zero_flt {
            let words = (0..n).map(|i| if i % 2 == 0 { z1 } else { z2 }).collect();
            self.out.pool_init.push((rel as u32, words));
        }
        let (pm_vars, pm_blocks) = self.postmortem_data();
        self.out.chapters.push(ChapterMeta {
            number: v.chapter_number,
            start,
            end,
            entry: entry.expect("program główny"),
            vars: (first_var, self.out.var_count()),
            tables,
            zero_flt,
            pm_vars,
            pm_blocks,
            ranges: self.out.chapter_ranges(),
            pool_len: v.chapter_len as u32,
        });
        Ok(())
    }

    /// Zmienne i bloki programu głównego do POST MORTEM: zmienna bez przypisania w programie
    /// głównym nie ma wartości [G 58] i nie jest drukowana (przybliżenie: interpreter pomija tylko
    /// te, do których nie doszło w czasie wykonania).
    fn postmortem_data(&mut self) -> (Vec<PmVar>, Vec<PmBlock>) {
        let v = &self.views[0];
        let assigned = self.assigned_slots();
        let mut vars = Vec::new();
        for (slot, name) in v.var_names.iter().enumerate() {
            if v.blocks.iter().any(|b| &b.name == name) {
                continue;
            }
            if let Operand {
                sym: sym @ Sym::Var(_),
                ..
            } = self.ug[0].slot_ops[slot]
            {
                vars.push(PmVar {
                    name: name.clone(),
                    sym,
                    int: v.var_int[slot],
                    assigned: assigned.contains(&(slot as u32)),
                });
            }
        }
        let blocks = v
            .blocks
            .iter()
            .filter(|b| !b.formal)
            .map(|b| PmBlock {
                name: b.name.clone(),
                rel: b.rel as u32,
                int: b.int,
                elems: b.dims.iter().product::<usize>() as u32,
            })
            .collect();
        (vars, blocks)
    }

    /// Sloty zmiennych programu głównego, do których przypisuje którekolwiek jego zdanie
    /// (przypisanie, `POWTORZ`, `CZYTAJ`, odczyt z bębna, wynik formuły, zdanie logiczne).
    fn assigned_slots(&self) -> std::collections::HashSet<u32> {
        let v = &self.views[0];
        let mut set = std::collections::HashSet::new();
        let add_name = |set: &mut std::collections::HashSet<u32>, n: &crate::ast::Name| {
            if let Some((s, _)) = v.simple_var(n) {
                set.insert(s);
            }
        };
        for s in &self.ast.sentences[v.start..v.end] {
            match &s.node {
                Stmt::Assign { value: e, .. } | Stmt::Powtorz { start: e, .. } => {
                    if let K1Tgt::Slot { slot, .. } = &v.targets[e.id as usize] {
                        set.insert(*slot);
                    }
                }
                Stmt::Czytaj(its)
                | Stmt::CzytajOktalnie(its)
                | Stmt::CzytajZBebna { items: its, .. } => {
                    for it in its {
                        if let ReadItem::Var(LValue::Var(n)) = it {
                            add_name(&mut set, n);
                        }
                    }
                }
                Stmt::LogicAssign { target, .. } => add_name(&mut set, target),
                Stmt::ZapiszTasma {
                    first: Some(LValue::Var(n)),
                    ..
                } => add_name(&mut set, n),
                Stmt::Operacyjna { results, .. } => {
                    for r in results {
                        add_name(&mut set, &r.name);
                    }
                }
                _ => {}
            }
        }
        set
    }

    /// Przełącza generator na jednostkę `u` (stan wyrażeń i miejsc roboczych od nowa).
    fn enter_unit(&mut self, u: usize) {
        self.cur = u;
        self.view = &self.views[u];
        self.stack.clear();
        self.work_used.clear();
        self.pinned.clear();
        self.fall.clear();
        self.jump.clear();
        self.back.clear();
    }

    /// Kod jednostki: ramka (podprogram), zdania, koniec.
    fn gen_unit(&mut self, u: usize) -> Result<(), RunError> {
        self.enter_unit(u);
        let v = self.view;
        let main = u == 0;
        // Etykiety zdań. Nazwa ze źródła (jeśli jest), inaczej numer zdania. Zdanie z inicjalizacjami
        // zasięgów `*)` ma dwa wejścia: przez przejście i przez skok.
        for i in v.start..=v.end {
            let named = self.ast.sentences.get(i).and_then(|s| s.labels.first());
            let (name, pinned) = match named {
                Some(l) => (format!("E{}", l.key()), true),
                None => (format!("S{i}"), false),
            };
            let has_inits = v.inits.get(i).is_some_and(|l| !l.is_empty());
            if has_inits {
                let f = self.out.new_label(format!("S{i}"), false);
                let j = if pinned {
                    self.out.new_label(name, true)
                } else {
                    self.out.new_label(format!("J{i}"), false)
                };
                self.fall.push(f);
                self.jump.push(j);
            } else {
                let id = self.out.new_label(name, pinned);
                self.fall.push(id);
                self.jump.push(id);
            }
        }
        // Etykiety powrotu pętli.
        for i in v.start..v.end {
            for &(p, _) in v.inits.get(i).map_or(&[][..], |l| l.as_slice()) {
                let id = self.out.new_label(format!("P{p}"), false);
                self.back.insert(p, id);
            }
        }
        if main {
            self.main_entry = self.fall[0];
            self.line = self.ast.sentences.get(v.start).map_or(0, |s| s.line);
        } else {
            self.unit_head()?;
        }
        for i in v.start..v.end {
            let s = &self.ast.sentences[i];
            self.line = s.line;
            self.out.line(s.line);
            // Zdanie `'`/`?` bez `URUCHAMIANIE` nie istnieje w programie wynikowym [G 221, 239];
            // jego etykiety zostają (skok na nie trafia w pusty krok, PO 4.10).
            if s.conditional && !v.conditional {
                let idx = i - v.start;
                self.out.place(self.fall[idx]);
                if self.jump[idx] != self.fall[idx] {
                    self.out.place(self.jump[idx]);
                }
                for &(p, _) in v.inits.get(i).map_or(&[][..], |l| l.as_slice()) {
                    self.out.place(self.back[&p]);
                }
                continue;
            }
            self.prologue(i)?;
            self.statement(i, s)?;
            for v in std::mem::take(&mut self.stmt_temps) {
                self.release(v);
            }
            debug_assert!(self.stack.is_empty());
        }
        // Koniec jednostki: `KONIEC` tuż za zakresem albo koniec tekstu [exec: end_of_unit];
        // spadnięcie z podprogramu albo do następnego podprogramu to błąd [G 197–198].
        let last = v.end - v.start;
        self.out.place(self.fall[last]);
        if self.jump[last] != self.fall[last] {
            self.out.place(self.jump[last]);
        }
        let next = self.ast.sentences.get(v.end).map(|s| &s.node);
        let empty_main = main && v.start >= v.end;
        if !empty_main && (!main || matches!(next, Some(Stmt::Podprogram { .. }))) {
            // Wiersz zdania za jednostką (następny `PODPROGRAM`, `KONIEC`), jak w interpreterze
            // (`end_of_unit`); znacznik, żeby błąd poszedł przez zaczep rozdziału.
            self.line = self
                .ast
                .sentences
                .get(v.end)
                .or(self.ast.sentences.last())
                .map_or(0, |s| s.line);
            self.out.line(self.line);
            self.raise(
                None,
                "wykonanie spadło poza koniec jednostki: brak WROC lub STOP przed następnym podprogramem (G 197–198)",
            );
        } else {
            let svc = match next {
                Some(Stmt::Koniec(_)) => Service::Koniec,
                _ => Service::KoniecTekstu,
            };
            self.out.call(svc, &[]);
        }
        self.emit_slow();
        // Wywołania błędów, do których skaczą zdania.
        self.emit_stubs();
        self.work_base += self.work_used.len() as u32;
        Ok(())
    }

    /// Początek zdania: etykiety wejść i inicjalizacje zasięgów `*)` (`i = j` zdania `POWTORZ`)
    /// [05 §6.3, G 93; exec: `run_inits`]. Wejście przez przejście wykonuje wszystkie, przez skok
    /// na etykietę tylko te po etykiecie (`post`), powrót pętli `p` te za jej `i = j`.
    fn prologue(&mut self, i: usize) -> Result<(), RunError> {
        let idx = i - self.view.start;
        let list: Vec<(usize, bool)> = self.view.inits.get(i).cloned().unwrap_or_default();
        self.out.place(self.fall[idx]);
        if list.is_empty() {
            return Ok(());
        }
        let n_pre = list.iter().take_while(|e| !e.1).count();
        if list[n_pre..].iter().any(|e| !e.1) {
            return Err(unsupported(
                self.line,
                "gwiazdki przed i po etykiecie w nieregularnej kolejności",
            ));
        }
        if n_pre == 0 {
            self.out.place(self.jump[idx]);
        }
        let own_line = self.line;
        for (k, &(p, _)) in list.iter().enumerate() {
            self.init_loop(p)?;
            self.out.place(self.back[&p]);
            if k + 1 == n_pre {
                self.out.place(self.jump[idx]);
            }
        }
        self.line = own_line;
        self.out.line(own_line);
        Ok(())
    }

    /// `i = j` pętli `POWTORZ` w zdaniu `p`.
    fn init_loop(&mut self, p: usize) -> Result<(), RunError> {
        let s = &self.ast.sentences[p];
        let Stmt::Powtorz { start, .. } = &s.node else {
            unreachable!("parowanie wskazuje tylko POWTORZ")
        };
        self.line = s.line;
        self.out.line(s.line);
        let lv = self.loop_var(start)?;
        self.expr(start)?;
        let v = self.pop();
        self.store_loop_var(lv, v);
        Ok(())
    }

    /// Zapis zmiennej sterującej pętli (zmienna prosta albo zerowy element bloku).
    fn store_loop_var(&mut self, lv: LoopVar, v: Val) {
        match lv.slot {
            Some(slot) => self.store_var(slot, lv.int, v),
            None => self.store_to(lv.op, lv.int, v),
        }
    }

    /// Zmienna sterująca pętli: operand, slot (zmienna prosta) i czy całkowita.
    fn loop_var(&self, start: &Expr) -> Result<LoopVar, RunError> {
        match &self.view.targets[start.id as usize] {
            K1Tgt::Slot { slot, int } => Ok(LoopVar {
                op: self.slot_op(*slot),
                slot: Some(*slot),
                int: *int,
            }),
            // Nazwa bloku bez indeksów: element zerowy bloku [G 38].
            K1Tgt::Block { id } if !self.view.blocks[*id as usize].formal => {
                let b = &self.view.blocks[*id as usize];
                Ok(LoopVar {
                    op: Self::pool_operand(b.rel as i32),
                    slot: None,
                    int: b.int,
                })
            }
            K1Tgt::Block { .. } | K1Tgt::Other(_) | K1Tgt::Elem { .. } => Err(unsupported(
                self.line,
                "POWTORZ ze zmienną sterującą spoza zmiennych prostych i zerowych elementów bloków",
            )),
        }
    }

    fn statement(&mut self, pc: usize, s: &Labeled<Stmt>) -> Result<(), RunError> {
        let line = s.line;
        match &s.node {
            Stmt::Calkowite(_) => {}
            Stmt::Assign { value, .. } => match &self.view.targets[value.id as usize] {
                K1Tgt::Slot { slot, int } => {
                    let (slot, int) = (*slot, *int);
                    self.expr(value)?;
                    let v = self.pop();
                    self.store_var(slot, int, v);
                }
                K1Tgt::Block { id } if self.view.blocks[*id as usize].formal => {
                    self.assign_elem(*id, vec![Val::int_const(0)], value)?;
                }
                K1Tgt::Block { id } => {
                    let id = *id;
                    let int = self.view.blocks[id as usize].int;
                    let dst = self.block0(id);
                    self.expr(value)?;
                    let v = self.pop();
                    let Loc::Pool(r) = dst.loc else {
                        unreachable!("element zerowy bloku")
                    };
                    self.store_to(Operand::new(Sym::Pool(0)).plus(r), int, v);
                }
                K1Tgt::Elem { id } => {
                    let Stmt::Assign {
                        target: LValue::Elem { name, indices },
                        ..
                    } = &s.node
                    else {
                        unreachable!("cel elementu tylko dla LValue::Elem")
                    };
                    self.elem_name = Some(name.to_string());
                    self.assign_indexed(*id, indices, value)?;
                }
                K1Tgt::Other(w) => return Err(unsupported(line, format!("przypisanie: {w}"))),
            },
            Stmt::AssignMulti {
                name,
                indices,
                value,
            } => self.assign_multi(name, indices, value)?,
            Stmt::Struktura { dims, names } => self.struktura(dims, names)?,
            Stmt::Blok { .. } | Stmt::Tablica { .. } | Stmt::TablicaOktalna { .. } => {}
            Stmt::CzytajOktalnie(items) => {
                for it in items {
                    self.czytaj_item(it, true)?;
                }
            }
            Stmt::CzytajWiersz(names) => self.wiersz(names, true)?,
            Stmt::DrukujWiersz(names) => self.wiersz(names, false)?,
            Stmt::DrukujOktalnie(items) => self.drukuj_oktalnie(items)?,
            Stmt::LogicAssign { target, value } => self.logic_assign(target, value)?,
            Stmt::SkoczDo(t) => {
                if !matches!(t, Target::Next) {
                    let l = self.dest(t, pc);
                    self.out.ins("SKO", Sym::Label(l));
                }
            }
            Stmt::SkoczWedlug { index, targets } => self.skocz_wedlug(pc, index, targets)?,
            Stmt::Gdy {
                rel,
                left,
                right,
                then_,
                else_,
            } => self.gdy(pc, *rel, left, right, then_, else_)?,
            Stmt::GdyBylNadmiar { then_, else_ } => {
                // `PZN`: N = 1 → kasuje N i wykonuje następny rozkaz, N = 0 → pomija go [ROZK §3.1].
                let yes = self.dest(then_, pc);
                self.out.ins("PZN", Operand::new(Sym::Abs(0)));
                self.out.ins("SKO", Sym::Label(yes));
                if !matches!(else_, Target::Next) {
                    let no = self.dest(else_, pc);
                    self.out.ins("SKO", Sym::Label(no));
                }
            }
            Stmt::GdyKlucz { key, then_, else_ } => self.gdy_klucz(pc, key, then_, else_)?,
            Stmt::Powtorz {
                start, step, limit, ..
            } => self.powtorz(pc, start, step, limit)?,
            Stmt::Drukuj { params, items } => self.drukuj(params, items)?,
            Stmt::Czytaj(items) => {
                for it in items {
                    self.czytaj_item(it, false)?;
                }
            }
            Stmt::Tekst { lines } => {
                let t = tekst_of(lines);
                if !t.is_empty() {
                    let i = self.out.add_text(t);
                    self.out.call(Service::Tekst, &[Param::Imm(i)]);
                }
            }
            Stmt::TekstWierszy { lines, .. } => {
                let i = self.out.add_text(tekst_wierszy_of(lines));
                self.out.call(Service::Tekst, &[Param::Imm(i)]);
            }
            Stmt::Strona => {
                let i = self.out.add_text("\x0c");
                self.out.call(Service::Tekst, &[Param::Imm(i)]);
            }
            Stmt::Linia(arg) | Stmt::Spacja(arg) => {
                let svc = if matches!(s.node, Stmt::Linia(_)) {
                    Service::Linia
                } else {
                    Service::Spacja
                };
                let v = match arg {
                    None => Val::int_const(Int24::ONE.to_word()),
                    Some(e) => {
                        self.expr(e)?;
                        let v = self.pop();
                        if v.flt {
                            self.release(v);
                            self.raise(None, "argument musi być całkowite, a jest ułamkowe");
                            return Ok(());
                        }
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
            Stmt::KoniecRozdzialu => {}
            Stmt::IdzDoRozdzialu(e) => self.idz_do_rozdzialu(e)?,
            Stmt::PiszNaBeben { addr, items } => self.drum_list(DRUM_WRITE, addr, items)?,
            Stmt::CzytajZBebna { addr, items } => self.drum_list(DRUM_READ, addr, items)?,
            Stmt::Otworz { .. } => self.otworz(&s.node)?,
            Stmt::ZapiszTasma {
                station,
                first,
                blocks,
            } => self.zapisz_tasma(station, first.as_ref(), blocks)?,
            Stmt::Zamknij {
                end_of_reel,
                station,
            } => self.tape_simple(TAPE_CLOSE | u32::from(*end_of_reel) << 8, station, &[])?,
            Stmt::Znajdz {
                station,
                name,
                section,
            } => self.znajdz(station, name, section.as_ref())?,
            Stmt::Posun { station, block } => self.posun(station, block)?,
            Stmt::Pobierz {
                station,
                from,
                blocks,
            } => self.pobierz(station, from.as_ref(), blocks)?,
            Stmt::Zmien(station) => self.tape_simple(TAPE_CHANGE, station, &[])?,
            Stmt::Wroc => self.wroc(),
            Stmt::Sas { raw, .. } => self.sas(pc, raw)?,
            Stmt::FuncValue { value, .. } => self.func_value(value)?,
            Stmt::FuncValueLogic { value, .. } => self.func_value_logic(value)?,
            Stmt::Operacyjna { results, call } => self.formula(results, call)?,
            Stmt::Podstaw { call } => self.podstaw(call)?,
            other => return Err(unsupported(line, format!("zdanie {}", stmt_label(other)))),
        }
        Ok(())
    }

    // --- Cele skoków ------------------------------------------------------------------------

    /// Etykieta celu: `NASTEPNY` to przejście do następnego zdania, etykieta to wejście przez skok.
    /// Skok z zewnątrz do wnętrza zasięgu `POWTORZ` jest błędem wykonania [G 94, G 98]; źródło
    /// (zdanie `pc`) i cel są znane przy kompilacji, więc taki skok idzie na wywołanie błędu.
    fn dest(&mut self, t: &Target, pc: usize) -> LabelId {
        let start = self.view.start;
        match t {
            Target::Next => self.fall[pc + 1 - start],
            Target::Label(l) => {
                let i = self
                    .view
                    .label(l.id)
                    .expect("etykieta sprawdzona przez analizę");
                let into = JUMP_INTO_LOOP_IS_ERROR
                    && self.view.loop_spans[i]
                        .iter()
                        .any(|&(st, p)| !(st..=p).contains(&pc));
                if into {
                    let line = self.ast.sentences[i].line;
                    return self.stub_label(
                        None,
                        "skok do wnętrza zasięgu POWTORZ z zewnątrz (G 94, 98)",
                        line,
                    );
                }
                self.jump[i - start]
            }
        }
    }

    // --- Zdania sterujące -------------------------------------------------------------------

    /// `SKOCZ WEDLUG i : e0, e1, …`: numer od 0, poza zakresem błąd [05 §5, PO 3.3]. Tablica
    /// skoków za `SKO tab +` z B = numer; kontrola zakresu przez `PPB` (znak) i `PEB` (moduł).
    fn skocz_wedlug(
        &mut self,
        pc: usize,
        index: &Expr,
        targets: &[Target],
    ) -> Result<(), RunError> {
        if targets.len() > 256 {
            return Err(unsupported(self.line, "SKOCZ WEDLUG z ponad 256 celami"));
        }
        self.expr(index)?;
        let v = self.pop();
        if v.flt {
            self.release(v);
            self.raise(
                None,
                "numer w SKOCZ WEDLUG musi być całkowite, a jest ułamkowe",
            );
            return Ok(());
        }
        let n = targets.len() as u32;
        let labels: Vec<LabelId> = targets.iter().map(|t| self.dest(t, pc)).collect();
        if let Loc::Const(w, _) = v.loc {
            let k = Int24::from_word(w).to_i32();
            let l = match usize::try_from(k).ok().and_then(|k| labels.get(k)) {
                Some(&l) => l,
                None => self.stub_label(
                    None,
                    &format!(
                        "SKOCZ WEDLUG: numer {k} poza zakresem 0..{} (przyczyna 511)",
                        n - 1
                    ),
                    self.line,
                ),
            };
            self.out.ins("SKO", Sym::Label(l));
            return Ok(());
        }
        let err = self.stub_label(
            None,
            &format!(
                "SKOCZ WEDLUG: numer poza zakresem 0..{} (przyczyna 511)",
                n - 1
            ),
            self.line,
        );
        let table = self.fresh_label("SW");
        // Numer bez −0 (znak B rozstrzyga o błędzie) do B.
        self.load_acc(v);
        let z = self.constant(0);
        self.out.ins("DOA", z);
        self.out.ins("ZBA", Operand::new(Sym::Abs(0)));
        self.out.ins("PPB", Operand::new(Sym::Abs(0)));
        self.out.ins("SKO", Sym::Label(err));
        self.out.ins("PEB", Operand::new(Sym::Abs(n - 1)));
        self.out.ins("SKO", Sym::Label(err));
        self.out.ins_mod("SKO", Sym::Label(table), true, false);
        self.out.place(table);
        for l in labels {
            self.out.ins("SKO", Sym::Label(l));
        }
        Ok(())
    }

    /// `GDY a > b` / `GDY a = b` [05 §3, G 85–87].
    fn gdy(
        &mut self,
        pc: usize,
        rel: Rel,
        left: &Expr,
        right: &Expr,
        then_: &Target,
        else_: &Target,
    ) -> Result<(), RunError> {
        self.expr(left)?;
        self.expr(right)?;
        let r = self.pop();
        let l = self.pop();
        let yes = self.dest(then_, pc);
        let no = self.dest(else_, pc);
        let (lt, gt, eq) = match rel {
            Rel::Greater => (no, yes, no),
            Rel::Equal => (no, no, yes),
        };
        // Za zdaniem stoi etykieta przejścia następnego zdania.
        let fall = self.fall.get(pc + 1 - self.view.start).copied();
        self.compare(l, r, lt, gt, eq, fall);
        Ok(())
    }

    /// `GDY KLUCZ n`: `CKA` daje rejestr kluczy (klucz n na bicie 23 − n), obrót `LCA` o n stawia go na znaku.
    /// Numer stały: maska z góry; niestały: sprawdzany w czasie wykonania (0..23, inaczej błąd
    /// wykonania), a klucz wędruje na bit znaku obrotem rejestru kluczy o `n` w lewo [05 §8, G 105].
    fn gdy_klucz(
        &mut self,
        pc: usize,
        key: &Expr,
        then_: &Target,
        else_: &Target,
    ) -> Result<(), RunError> {
        let yes = self.dest(then_, pc);
        let no = self.dest(else_, pc);
        let [K1Op::Const(k)] = self.view.exprs[key.id as usize].as_slice() else {
            return self.gdy_klucz_dyn(key, yes, no);
        };
        let k = k.to_i32();
        if !(0..24).contains(&k) {
            let e = self.stub_label(
                None,
                &format!("GDY KLUCZ: numer {k} poza zakresem 0..23"),
                self.line,
            );
            self.out.ins("SKO", Sym::Label(e));
            return Ok(());
        }
        // Obrót o `k` w lewo stawia klucz `k` (bit 23 − k) na bicie znaku; `SMA` patrzy tylko na ten
        // bit. Maska i `SZA` zawodziły dla klucza 0: sam bit znaku to −0, a `SZA` bada moduł.
        self.out.ins("CKA", Operand::new(Sym::Abs(0)));
        self.out.ins("LCA", Operand::new(Sym::Abs(k as u32)));
        self.out.ins("SMA", Sym::Label(yes));
        self.out.ins("SKO", Sym::Label(no));
        Ok(())
    }

    /// `GDY KLUCZ` z numerem liczonym w czasie wykonania. Komunikat błędu nie podaje numeru
    /// (jest w czasie wykonania, a błąd ma jedną treść).
    fn gdy_klucz_dyn(&mut self, key: &Expr, yes: LabelId, no: LabelId) -> Result<(), RunError> {
        self.expr(key)?;
        let v = self.pop();
        if v.flt {
            self.release(v);
            self.raise(None, "numer klucza musi być całkowite, a jest ułamkowe");
            return Ok(());
        }
        let v = self.in_memory(v);
        let range = self.stub_label(None, "GDY KLUCZ: numer poza zakresem 0..23", self.line);
        let ok = self.fresh_label("GK");
        let (zero, c24) = (self.constant(0), self.constant(24));
        let n = self.addr(v);
        // `n + 0` zamienia −0 na +0; ujemny i ≥ 24 (`n − 24` nieujemne) to błąd.
        self.out.ins("UMA", n);
        self.out.ins("DOA", zero);
        self.out.ins("SMA", Sym::Label(range));
        self.out.ins("ODA", c24);
        // Zero (24 − 24) bywa −0, więc przed testem znaku osobno.
        self.out.ins("SZA", Sym::Label(range));
        self.out.ins("SMA", Sym::Label(ok));
        self.out.ins("SKO", Sym::Label(range));
        self.out.place(ok);
        self.out.ins("UMB", n);
        self.out.ins("CKA", Operand::new(Sym::Abs(0)));
        self.out
            .ins_mod("LCA", Operand::new(Sym::Abs(0)), true, false);
        // Klucz jest teraz na bicie znaku: `SMA` (maska i `SZA` widziałyby −0 jako zero).
        self.out.ins("SMA", Sym::Label(yes));
        self.out.ins("SKO", Sym::Label(no));
        self.release(v);
        Ok(())
    }

    /// `POWTORZ : i = j (k) l` w zdaniu `pc` [05 §6.3–6.4, G 93, 96; exec: `step_loop`]:
    /// test po ciele, krok i powrót na etykietę za `i = j` zdania z gwiazdką.
    /// Całkowite: koniec, gdy `i = l`. Ułamkowe: koniec, gdy `|k/2| > |i − l|`.
    fn powtorz(
        &mut self,
        pc: usize,
        start: &Expr,
        step: &Expr,
        limit: &Expr,
    ) -> Result<(), RunError> {
        let lv = self.loop_var(start)?;
        let (int, slot) = (lv.int, lv.slot);
        let _ = slot;
        let back = self.back[&pc];
        let exit = self.fall[pc + 1 - self.view.start];
        let cont = self.fresh_label("PS");
        let var = Val {
            loc: Loc::Mem(lv.op),
            flt: !int,
        };
        self.stack.push(var);
        self.expr(limit)?;
        let l = self.pop();
        let i = self.pop();
        if !i.flt && !l.flt {
            self.compare(i, l, cont, cont, exit, Some(cont));
        } else {
            // |k/2| > |i − l| → koniec.
            self.stack.push(i);
            self.stack.push(l);
            self.binop(BinOp::Sub)?;
            self.abs_flt();
            let diff = self.pop();
            let diff = self.in_memory(diff);
            self.expr(step)?;
            self.stack
                .push(Val::int_const(Int24::from_i64(2).0.to_word()));
            self.binop(BinOp::Div)?;
            self.abs_flt();
            let half = self.pop();
            self.compare(half, diff, cont, exit, cont, Some(cont));
        }
        self.out.place(cont);
        self.stack.push(var);
        self.expr(step)?;
        self.binop(BinOp::Add)?;
        let v = self.pop();
        self.store_loop_var(lv, v);
        self.out.ins("SKO", Sym::Label(back));
        Ok(())
    }

    /// Moduł liczby ułamkowej z wierzchu stosu: zdjęcie bitu znaku pierwszego słowa (`MNL`).
    fn abs_flt(&mut self) {
        let v = self.pop();
        debug_assert!(v.flt);
        if let Loc::Const(a, b) = v.loc {
            self.stack
                .push(Val::flt_const(Flt48::from_words(a, b).abs()));
            return;
        }
        self.load_am(v);
        let m = self.constant(MAG_MASK);
        self.out.ins("MNL", m);
        self.stack.push(Val::flt(Loc::Acc));
    }

    // --- DRUKUJ -----------------------------------------------------------------------------

    /// `DRUKUJ (a1[,a2[,a3]]) x, y…`: parametry liczymy przed każdym wydrukiem [07 §8.4].
    /// Parametr ułamkowy albo `x` ułamkowe przy jednym parametrze to błąd wykonania (jak
    /// w interpreterze).
    fn drukuj(&mut self, params: &[Expr], items: &[Expr]) -> Result<(), RunError> {
        for it in items {
            let mut vals: Vec<Val> = Vec::new();
            let mut bad = false;
            for p in params {
                self.expr(p)?;
                let v = self.pop();
                if v.flt {
                    bad = true;
                    self.release(v);
                    continue;
                }
                let v = self.in_memory(v);
                self.stack.push(v);
                vals.push(v);
            }
            if bad {
                for _ in 0..vals.len() {
                    let v = self.pop();
                    self.release(v);
                }
                self.raise(None, "parametr DRUKUJ musi być całkowite, a jest ułamkowe");
                continue;
            }
            self.expr(it)?;
            let x = self.pop();
            let x = self.in_memory(x);
            for _ in 0..vals.len() {
                self.stack.pop();
            }
            if params.len() == 1 {
                if x.flt {
                    self.raise(
                        None,
                        "DRUKUJ (a1): wartość musi być całkowita, a jest ułamkowa",
                    );
                } else {
                    let (pa, px) = (self.addr(vals[0]), self.addr(x));
                    self.out
                        .call(Service::DrukujInt, &[Param::Addr(pa), Param::Addr(px)]);
                }
            } else {
                let a1 = self.addr(vals[0]);
                let a2 = self.addr(vals[1]);
                let a3 = if vals.len() > 2 {
                    self.addr(vals[2])
                } else {
                    a1
                };
                let px = self.addr(x);
                let h = params.len() as u32 | if x.flt { 0 } else { 0x100 };
                self.out.call(
                    Service::DrukujFlt,
                    &[
                        Param::Imm(h),
                        Param::Addr(a1),
                        Param::Addr(a2),
                        Param::Addr(a3),
                        Param::Addr(px),
                    ],
                );
            }
            for v in vals {
                self.release(v);
            }
            self.release(x);
        }
        Ok(())
    }

    // --- Porównania -------------------------------------------------------------------------

    /// Trójgałęziowe porównanie `l` z `r`: skok na `lt`, `gt` albo `eq`.
    /// Porównanie i skok na `lt`/`gt`/`eq`; `fall` to etykieta tuż za kodem porównania (jeśli
    /// wiadomo), na którą skok jest zbędny.
    fn compare(
        &mut self,
        l: Val,
        r: Val,
        lt: LabelId,
        gt: LabelId,
        eq: LabelId,
        fall: Option<LabelId>,
    ) {
        if l.flt || r.flt {
            self.compare_flt(l, r, lt, gt, eq);
        } else {
            self.compare_int(l, r, lt, gt, eq, fall);
        }
    }

    /// Po załadowaniu `x` (w A): `SZA` zero, `SMA` ujemna, inaczej dodatnia. Porównanie z zerem
    /// bez odejmowania (nie ma nadmiaru); `SZA` zna −0 [ROZK §4].
    fn zero_branch(&mut self, neg: LabelId, pos: LabelId, zero: LabelId) {
        self.out.ins("SZA", Sym::Label(zero));
        if neg != pos {
            self.out.ins("SMA", Sym::Label(neg));
        }
        self.out.ins("SKO", Sym::Label(pos));
    }

    /// Całkowite: z zerem przez `SZA`/`SMA`; inaczej `POB` (`B` kontra słowo), który odróżnia −0
    /// od +0, więc przy obu stronach zmiennych zera sprowadzane są do +0 (`x + 0`). Gdy jedna
    /// strona jest niezerową stałą, −0 nie ma znaczenia i normalizacji nie ma. Porównanie nie
    /// liczy różnicy, więc nie ma nadmiaru [rozkazy §4, POB].
    fn compare_int(
        &mut self,
        l: Val,
        r: Val,
        lt: LabelId,
        gt: LabelId,
        eq: LabelId,
        fall: Option<LabelId>,
    ) {
        let zero = |v: Val| matches!(v.loc, Loc::Const(w, _) if w & MAG_MASK == 0);
        let nonzero_const = |v: Val| matches!(v.loc, Loc::Const(w, _) if w & MAG_MASK != 0);
        if zero(l) && zero(r) {
            self.out.ins("SKO", Sym::Label(eq));
            return;
        }
        if zero(r) || zero(l) {
            let (x, x_left) = if zero(r) { (l, true) } else { (r, false) };
            self.load_acc(x);
            let (neg, pos) = if x_left { (lt, gt) } else { (gt, lt) };
            self.zero_branch(neg, pos, eq);
            return;
        }
        // Równość z małą dodatnią stałą (1…255): `PRB c` porównuje cały rejestr B z parametrem, a taka
        // liczba ma jeden zapis, więc `UMB x; PRB c; SKO eq` (bez stałej w puli i bez `SMA`/`SZA`).
        let small = |v: Val| match v.loc {
            Loc::Const(w, _) if w & !MAG_MASK == 0 && (1..=255).contains(&w) => Some(w),
            _ => None,
        };
        let pair = [(l, r), (r, l)]
            .into_iter()
            .find(|&(x, c)| small(c).is_some() && !matches!(x.loc, Loc::Const(..)));
        if let (true, Some((x, c))) = (lt == gt, pair) {
            if x.is_acc() {
                self.out.ins("ZBA", Operand::new(Sym::Abs(0)));
            } else {
                let a = self.addr(x);
                self.out.ins("UMB", a);
                self.release(x);
            }
            self.out
                .ins("PRB", Operand::new(Sym::Abs(small(c).expect("stała"))));
            self.out.ins("SKO", Sym::Label(eq));
            self.out.ins("SKO", Sym::Label(lt));
            return;
        }
        if lt == gt && fall == Some(lt) {
            self.equal_int(l, r, lt, eq);
            return;
        }
        let norm = !(nonzero_const(l) || nonzero_const(r));
        // `b` do B (zwykle przez A), `p` jako słowo pamięci dla `POB`; `(x1, x2)` to cele
        // „b < p” i „b > p”.
        let (p, x1, x2) = if norm && (gt == eq || lt == eq) {
            // Dwa operandy zmienne, a `=` idzie tam co `<` albo `>`: wystarczy `+ 0` jednego
            // z nich. `POB` daje dla zer (b = −0, p = +0) → „<” i (b = +0, p = −0) → „>”. Po
            // `+ 0` na b zostaje tylko drugi przypadek, dobry, gdy „b > p” prowadzi do `eq`.
            let (nb, p, x1, x2) = if gt == eq {
                (l, r, lt, gt)
            } else {
                (r, l, gt, lt)
            };
            let p = if p.is_acc() { self.in_memory(p) } else { p };
            let z = self.constant(0);
            self.load_acc(nb);
            self.out.ins("DOA", z);
            self.out.ins("ZBA", Operand::new(Sym::Abs(0)));
            (p, x1, x2)
        } else {
            // Pierwszy operand do B (ten z A, jeśli któryś w A); przy dwóch zmiennych oba `+ 0`.
            let (first, second, swapped) = if r.is_acc() && !l.is_acc() {
                (r, l, true)
            } else {
                (l, r, false)
            };
            match first.loc {
                Loc::Const(..) => {
                    let a = self.addr(first);
                    self.out.ins("UMB", a);
                }
                Loc::Acc => {
                    if norm {
                        let z = self.constant(0);
                        self.out.ins("DOA", z);
                    }
                    self.out.ins("ZBA", Operand::new(Sym::Abs(0)));
                }
                _ if norm => {
                    self.load_acc(first);
                    let z = self.constant(0);
                    self.out.ins("DOA", z);
                    self.out.ins("ZBA", Operand::new(Sym::Abs(0)));
                }
                _ => {
                    let a = self.addr(first);
                    self.out.ins("UMB", a);
                    self.release(first);
                }
            }
            let p = if norm && !matches!(second.loc, Loc::Const(..)) {
                self.load_acc(second);
                let z = self.constant(0);
                self.out.ins("DOA", z);
                self.store_acc(false)
            } else {
                second
            };
            let (x1, x2) = if swapped { (gt, lt) } else { (lt, gt) };
            (p, x1, x2)
        };
        // POB: b < p → +1, b > p → +2, równe → +3.
        let a = self.addr(p);
        self.out.ins("POB", a);
        self.release(p);
        self.out.ins("SKO", Sym::Label(x1));
        self.out.ins("SKO", Sym::Label(x2));
        self.out.ins("SKO", Sym::Label(eq));
    }

    /// Równość całkowitych, gdy gałąź „różne” jest następnym słowem (`POWTORZ`, `GDY x = c : L,
    /// INACZEJ NASTEPNY`): różnica bitów `OSL`, potem `SMA` (różne znaki: różne liczby, bo zero
    /// jest tylko po jednej stronie) i `SZA` (zero bitów modułu przy równych znakach: równe), bez
    /// trzech skoków `POB`. Liczba niezerowa ma jeden zapis, więc ze stałą niezerową bity równe ⇔
    /// liczby równe; dwie zmienne najpierw `+ 0` (−0 → +0, bez nadmiaru). A się zmienia, B nie.
    /// `OSL` nie liczy, więc nie ma nadmiaru [rozkazy §2]. Słowo −0 po `OSL` (moduły równe, znaki
    /// różne) `SZA` uznałby za zero, dlatego `SMA` stoi przed nim.
    fn equal_int(&mut self, l: Val, r: Val, ne: LabelId, eq: LabelId) {
        let nonzero_const = |v: Val| matches!(v.loc, Loc::Const(w, _) if w & MAG_MASK != 0);
        if nonzero_const(l) || nonzero_const(r) {
            let (x, c) = if nonzero_const(r) { (l, r) } else { (r, l) };
            self.load_acc(x);
            let a = self.addr(c);
            self.out.ins("OSL", a);
        } else {
            let (first, second) = if r.is_acc() { (r, l) } else { (l, r) };
            let z = self.constant(0);
            self.load_acc(first);
            self.out.ins("DOA", z);
            let w = self.store_acc(false);
            self.load_acc(second);
            self.out.ins("DOA", z);
            let a = self.addr(w);
            self.out.ins("OSL", a);
            self.release(w);
        }
        self.out.ins("SMA", Sym::Label(ne));
        self.out.ins("SZA", Sym::Label(eq));
        self.out.ins("SKO", Sym::Label(ne));
    }

    /// Ułamkowe: z zerem przez `SZA`/`SMA` na pierwszym słowie (liczba znormalizowana ma zero
    /// tylko jako `w1 = 0`); inaczej usługa `Fcmp` (te same reguły co interpreter: ±0 równe).
    fn compare_flt(&mut self, l: Val, r: Val, lt: LabelId, gt: LabelId, eq: LabelId) {
        let l = self.as_flt(l);
        let r = self.as_flt(r);
        let zero = |v: Val| matches!(v.loc, Loc::Const(a, b) if Flt48::from_words(a, b).is_zero());
        if zero(l) && zero(r) {
            self.out.ins("SKO", Sym::Label(eq));
            return;
        }
        if zero(l) || zero(r) {
            let (x, x_left) = if zero(r) { (l, true) } else { (r, false) };
            if !x.is_acc() {
                self.spill();
                let a = self.addr(x);
                self.out.ins("UMA", a);
                self.release(x);
            }
            let (neg, pos) = if x_left { (lt, gt) } else { (gt, lt) };
            self.zero_branch(neg, pos, eq);
            return;
        }
        let (l, r) = if l.is_acc() {
            (self.in_memory(l), r)
        } else {
            (l, self.in_memory(r))
        };
        let (a, b) = (self.addr(l), self.addr(r));
        self.out
            .call(Service::Fcmp, &[Param::Addr(a), Param::Addr(b)]);
        self.release(l);
        self.release(r);
        self.out.ins("SKO", Sym::Label(lt));
        self.out.ins("SKO", Sym::Label(gt));
        self.out.ins("SKO", Sym::Label(eq));
    }

    // --- Stos operandów ---------------------------------------------------------------------

    fn pop(&mut self) -> Val {
        self.stack.pop().expect("RPN: brak operandu")
    }

    fn constant(&mut self, w: u32) -> Operand {
        Operand::new(self.out.constant(w))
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
        self.out
            .reserve_work(self.work_base + self.work_used.len() as u32);
        self.work_base + i as u32
    }

    fn release(&mut self, v: Val) {
        if let Loc::Work(i) = v.loc {
            if !self.pinned.contains(&i) {
                self.work_used[(i - self.work_base) as usize] = false;
            }
        }
    }

    /// Adres operandu w pamięci (nie `Acc`).
    fn addr(&mut self, v: Val) -> Operand {
        if let Loc::Pool(r) = v.loc {
            return Operand::new(Sym::Pool(0)).plus(r);
        }
        if let Loc::Mem(o) = v.loc {
            return o;
        }
        Operand::new(match v.loc {
            Loc::Const(a, b) => {
                if v.flt {
                    self.out.constant2(a, b)
                } else {
                    self.out.constant(a)
                }
            }
            Loc::Mem(_) => unreachable!("operand w pamięci"),
            Loc::Work(i) => Sym::Work(i),
            Loc::AddrConst(i) => Sym::AddrConst(i),
            Loc::Pool(_) | Loc::Acc => unreachable!("operand bez adresu symbolicznego"),
        })
    }

    /// Odkłada A (całkowita) albo AM (ułamkowa) do nowego miejsca roboczego.
    fn store_acc(&mut self, flt: bool) -> Val {
        let w = self.alloc_work();
        self.out.ins(if flt { "PAM" } else { "PZA" }, Sym::Work(w));
        Val {
            loc: Loc::Work(w),
            flt,
        }
    }

    /// Operand w pamięci: wartość z rejestrów trafia do miejsca roboczego.
    fn in_memory(&mut self, v: Val) -> Val {
        if v.is_acc() {
            self.store_acc(v.flt)
        } else {
            v
        }
    }

    /// Odkłada wartość z rejestrów leżącą gdzieś na stosie (przed ich nadpisaniem).
    fn spill(&mut self) {
        if let Some(i) = self.stack.iter().position(|v| v.is_acc()) {
            let flt = self.stack[i].flt;
            self.stack[i] = self.store_acc(flt);
        }
    }

    /// Ładuje liczbę całkowitą do A. Wymaga, żeby żaden inny operand nie leżał w rejestrach.
    fn load_acc(&mut self, v: Val) {
        debug_assert!(!v.flt);
        if v.is_acc() {
            return;
        }
        self.spill();
        let a = self.addr(v);
        self.out.ins("UMA", a);
        self.release(v);
    }

    /// Ładuje liczbę ułamkową do AM.
    fn load_am(&mut self, v: Val) {
        debug_assert!(v.flt);
        if v.is_acc() {
            return;
        }
        self.spill();
        let a = self.addr(v);
        self.out.ins("UAM", a);
        self.release(v);
    }

    /// Ustawia N: `MAX + MAX` daje przeniesienie. Niszczy A, więc rejestry są wcześniej odkładane.
    fn set_n(&mut self) {
        self.spill();
        let m = self.constant(MAX_WORD);
        self.out.ins("UMA", m);
        self.out.ins("DOA", m);
    }

    fn fresh_label(&mut self, prefix: &str) -> LabelId {
        self.seq += 1;
        self.out.new_label(format!("{prefix}{}", self.seq), false)
    }

    // --- Konwersje i zapis ------------------------------------------------------------------

    /// Wartość do postaci ułamkowej bez zmiany wartości [G 62]: stała przy kompilacji, reszta
    /// usługą `Itof` do miejsca roboczego (rejestry bez zmian).
    fn as_flt(&mut self, v: Val) -> Val {
        if v.flt {
            return v;
        }
        if let Loc::Const(w, _) = v.loc {
            return Val::flt_const(Flt48::from_int24(Int24::from_word(w)));
        }
        let src = self.in_memory(v);
        let w = self.alloc_work();
        let a = self.addr(src);
        self.out.call(
            Service::Itof,
            &[Param::Addr(a), Param::Addr(Operand::new(Sym::Work(w)))],
        );
        self.release(src);
        Val::flt(Loc::Work(w))
    }

    /// Przypisanie do zmiennej prostej z konwersją typu [03 §6.3, G 61–62; exec: `convert`].
    fn store_var(&mut self, slot: u32, int_target: bool, v: Val) {
        let dst = self.slot_op(slot);
        self.store_to(dst, int_target, v);
        self.mark_set(slot);
    }

    /// Zapis do słowa (dwóch słów) pod adresem stałym `dst` z konwersją typu.
    fn store_to(&mut self, dst: Operand, int_target: bool, v: Val) {
        match (int_target, v.flt) {
            (true, false) => {
                self.load_acc(v);
                self.out.ins("PZA", dst);
            }
            (false, true) => {
                self.load_am(v);
                self.out.ins("PAM", dst);
            }
            (false, false) => {
                if let Loc::Const(w, _) = v.loc {
                    let k = Operand::new(self.out.constant2(
                        Flt48::from_int24(Int24::from_word(w)).to_words().0,
                        Flt48::from_int24(Int24::from_word(w)).to_words().1,
                    ));
                    self.out.ins("UAM", k);
                    self.out.ins("PAM", dst);
                } else {
                    let src = self.in_memory(v);
                    let a = self.addr(src);
                    self.out
                        .call(Service::Itof, &[Param::Addr(a), Param::Addr(dst)]);
                    self.release(src);
                }
            }
            (true, true) => {
                if let Loc::Const(a, b) = v.loc {
                    let (i, ovf) = Flt48::from_words(a, b).to_int24_round();
                    if ovf {
                        self.set_n();
                    }
                    let k = Operand::new(self.out.constant(i.to_word()));
                    self.out.ins("UMA", k);
                } else {
                    let src = self.in_memory(v);
                    let a = self.addr(src);
                    self.out.call(Service::Ftoi, &[Param::Addr(a)]);
                    self.release(src);
                }
                self.out.ins("PZA", dst);
            }
        }
    }

    // --- Wyrażenia --------------------------------------------------------------------------

    fn expr(&mut self, e: &Expr) -> Result<(), RunError> {
        let ops = self.view.exprs[e.id as usize].clone();
        self.expr_ops(&ops)
    }

    fn expr_ops(&mut self, ops: &[K1Op]) -> Result<(), RunError> {
        let line = self.line;
        for op in ops {
            match op {
                K1Op::Const(i) => self.stack.push(Val::int_const(i.to_word())),
                K1Op::ConstOvf(i) => {
                    // Literał za duży na słowo: nadmiar przy każdym użyciu [03 §7.1].
                    self.set_n();
                    self.stack.push(Val::int_const(i.to_word()));
                }
                K1Op::FConst(f) => self.stack.push(Val::flt_const(*f)),
                K1Op::Var { slot, int } => {
                    let loc = Loc::Mem(self.slot_op(*slot));
                    self.stack.push(Val { loc, flt: !int })
                }
                K1Op::Call(c) => self.op_call(c)?,
                K1Op::Sum(sp) => self.op_sum(sp)?,
                K1Op::Block0(id) => {
                    let v = if self.block(*id).formal {
                        self.elem_read(*id, vec![Val::int_const(0)])?
                    } else {
                        self.block0(*id)
                    };
                    self.stack.push(v);
                }
                K1Op::Elem { id, argc, name } => self.op_elem(*id, *argc, name)?,
                K1Op::Elm(id) => self.op_elm(*id),
                K1Op::Adr(id) => self.op_adr(*id),
                K1Op::ElmOne => {
                    self.pop();
                    self.stack.push(Val::int_const(Int24::ONE.to_word()));
                }
                K1Op::Neg => self.neg(),
                K1Op::Bin(op) => self.binop(*op)?,
                K1Op::Std { f, argc } => self.std_call(*f, *argc)?,
                K1Op::Other(w) => return Err(unsupported(line, w)),
            }
        }
        Ok(())
    }

    /// Minus jednoargumentowy: stała liczona przy kompilacji, reszta `0 − x` (`ODA`, `ODZ`).
    fn neg(&mut self) {
        let v = self.pop();
        if let Loc::Const(a, b) = v.loc {
            if v.flt {
                self.stack
                    .push(Val::flt_const(Flt48::from_words(a, b).neg()));
            } else {
                let (n, ovf) = Int24::from_word(a).neg();
                if ovf {
                    self.set_n();
                }
                self.stack.push(Val::int_const(n.to_word()));
            }
            return;
        }
        let v = self.in_memory(v);
        self.spill();
        if v.flt {
            let (z1, z2) = Flt48::ZERO.to_words();
            let z = Operand::new(self.out.constant2(z1, z2));
            self.out.ins("UAM", z);
            let a = self.addr(v);
            self.out.ins("ODZ", a);
        } else {
            let z = self.constant(0);
            self.out.ins("UMA", z);
            let a = self.addr(v);
            self.out.ins("ODA", a);
        }
        self.release(v);
        self.stack.push(Val {
            loc: Loc::Acc,
            flt: v.flt,
        });
    }

    /// Działanie dwuargumentowe: całkowite tylko dla dwóch całkowitych poza `/` [G 58].
    fn binop(&mut self, op: BinOp) -> Result<(), RunError> {
        let r = self.pop();
        let l = self.pop();
        match op {
            BinOp::Pow => self.pow(l, r),
            BinOp::Div => self.flt_binop(op, l, r),
            _ if l.flt || r.flt => self.flt_binop(op, l, r),
            BinOp::Add => self.add_sub("DOA", l, r),
            BinOp::Sub => self.add_sub("ODA", l, r),
            BinOp::Mul => self.mul(l, r),
        }
        Ok(())
    }

    /// `l ± r` całkowite: `DOA`/`ODA`; przeniesienie z modułu ustawia N (PO 10.6, PO 1.2: wynik
    /// obcięty do 23 bitów modułu).
    fn add_sub(&mut self, op: &'static str, l: Val, r: Val) {
        if l.is_acc() {
            let a = self.addr(r);
            self.out.ins(op, a);
            self.release(r);
        } else if r.is_acc() && op == "DOA" {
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
        self.stack.push(Val::int(Loc::Acc));
    }

    /// `l × r` całkowite: `MNM`; iloczyn 46-bitowy to A (starsze 23 bity modułu) i M (młodsze). Wynik
    /// całkowity to M (`ZAM`); gdy |A| ≠ 0, nadmiar (N) [kompilator §6 pkt 3, wniosek].
    fn mul(&mut self, l: Val, r: Val) {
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
        self.out.ins("ZAM", Operand::new(Sym::Abs(0)));
        self.stack.push(Val::int(Loc::Acc));
    }

    /// `DIV(l,r)` (iloraz, `quot`) albo `MOD(l,r)` (reszta) przez `DZD`. Dzielna w M, A ma sam
    /// znak dzielnej (reszta dostaje znak dzielnej); `DZD` omija następny rozkaz, gdy |r| > |A|,
    /// czyli gdy r ≠ 0. Dzielenie przez zero: wynik 0 i nadmiar [G 303].
    fn div_mod(&mut self, quot: bool, l: Val, r: Val) {
        // Dzielnik będący niezerową stałą: |r| > |A| (A ma sam znak), więc nadmiar jest
        // niemożliwy i ścieżki `DF` nie ma.
        let nonzero = matches!(r.loc, Loc::Const(w, _) if w & MAG_MASK != 0);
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
        if nonzero {
            // Słowo przeskakiwane przez `DZD` (nie wykonuje się nigdy).
            self.out.ins("SKO", Sym::Label(done));
            if quot {
                self.out.ins("ZAM", Operand::new(Sym::Abs(0)));
            }
            self.out.place(done);
            self.stack.push(Val::int(Loc::Acc));
            return;
        }
        self.out.ins("SKO", Sym::Label(fail));
        if quot {
            self.out.ins("ZAM", Operand::new(Sym::Abs(0)));
        }
        self.out.ins("SKO", Sym::Label(done));
        self.out.place(fail);
        let m = self.constant(MAX_WORD);
        self.out.ins("UMA", m);
        self.out.ins("DOA", m);
        let z = self.constant(0);
        self.out.ins("UMA", z);
        self.out.place(done);
        self.stack.push(Val::int(Loc::Acc));
    }

    /// Działanie ułamkowe `DOZ`/`ODZ`/`MNZ`/`DZZ`; dwie stałe liczone przy kompilacji, gdy wynik
    /// nie jest błędem (błąd ma wystąpić dopiero przy wykonaniu).
    fn flt_binop(&mut self, op: BinOp, l: Val, r: Val) {
        let l = self.as_flt(l);
        let r = self.as_flt(r);
        if let (Loc::Const(a, b), Loc::Const(c, d)) = (l.loc, r.loc) {
            let (x, y) = (Flt48::from_words(a, b), Flt48::from_words(c, d));
            let mode = self.view.mode;
            let res = match op {
                BinOp::Add => x.add(y, mode),
                BinOp::Sub => x.sub(y, mode),
                BinOp::Mul => x.mul(y, mode),
                _ => x.div(y, mode),
            };
            if let Ok(v) = res {
                self.stack.push(Val::flt_const(v));
                return;
            }
        }
        let ins = match op {
            BinOp::Add => "DOZ",
            BinOp::Sub => "ODZ",
            BinOp::Mul => "MNZ",
            _ => "DZZ",
        };
        if l.is_acc() {
            let a = self.addr(r);
            self.out.ins(ins, a);
            self.release(r);
        } else if r.is_acc() && matches!(op, BinOp::Add | BinOp::Mul) {
            // Dodawanie i mnożenie są przemienne (te same słowa wyniku).
            let a = self.addr(l);
            self.out.ins(ins, a);
            self.release(l);
        } else {
            let r = self.in_memory(r);
            self.load_am(l);
            let a = self.addr(r);
            self.out.ins(ins, a);
            self.release(r);
        }
        self.stack.push(Val::flt(Loc::Acc));
    }

    /// Potęgowanie `l * r` [04 §4.6, G 49–51]. Ułamkowa podstawa i wykładnik stały 1…3: mnożenia
    /// (`pow_int` mnoży po kolei, więc te same słowa wyniku). Reszta (w tym całkowite, ujemny
    /// wykładnik `UW`, wykładnik ułamkowy) przez usługę `Std` z kodem [`STD_POW`].
    fn pow(&mut self, l: Val, r: Val) {
        if l.flt && !r.flt {
            if let Loc::Const(e, _) = r.loc {
                let e = Int24::from_word(e).to_i32();
                if (1..=3).contains(&e) {
                    if e == 1 {
                        self.stack.push(l);
                        return;
                    }
                    let x = self.in_memory(l);
                    self.load_am(x);
                    let a = self.addr(x);
                    for _ in 1..e {
                        self.out.ins("MNZ", a);
                    }
                    self.release(x);
                    self.stack.push(Val::flt(Loc::Acc));
                    return;
                }
            }
        }
        let res_flt = l.flt || r.flt;
        self.std_service(STD_POW, &[l, r], res_flt);
    }

    /// Funkcja standardowa [04 §4.2]; `DIV`/`MOD` całkowite natywnie, reszta usługą `Std`.
    fn std_call(&mut self, f: StdFnId, argc: u32) -> Result<(), RunError> {
        let line = self.line;
        crate::interp::std_check_args(f, argc as usize, line)
            .map_err(|e| unsupported(line, e.message))?;
        if argc > STD_MAX_ARGS {
            return Err(unsupported(line, "funkcja z ponad 8 argumentami"));
        }
        let mut vals: Vec<Val> = (0..argc).map(|_| self.pop()).collect();
        vals.reverse();
        let name = f.name();
        if matches!(name.as_str(), "CHR" | "BTM") {
            self.tape_function(name == "CHR", vals[0]);
            return Ok(());
        }
        if matches!(name.as_str(), "DIV" | "MOD") && vals.iter().all(|v| !v.flt) {
            self.div_mod(name == "DIV", vals[0], vals[1]);
            return Ok(());
        }
        let code = std_code(&name).ok_or_else(|| unsupported(line, format!("funkcja {name}")))?;
        let res_flt = match name.as_str() {
            "ENT" | "DIV" | "MOD" => false,
            "ABS" | "SGN" => vals[0].flt,
            "MAX" | "MIN" => vals.iter().any(|v| v.flt),
            _ => true,
        };
        self.std_service(code, &vals, res_flt);
        Ok(())
    }

    /// Wywołanie usługi `Std`: argumenty w pamięci, wynik w nowym miejscu roboczym.
    fn std_service(&mut self, code: u32, args: &[Val], res_flt: bool) {
        // Co najwyżej jeden argument leży w rejestrach; reszta już w pamięci.
        let args: Vec<Val> = args.iter().map(|&v| self.in_memory(v)).collect();
        let mask = args
            .iter()
            .enumerate()
            .filter(|(_, v)| !v.flt)
            .fold(0u32, |m, (k, _)| m | (1 << k));
        let h = code | (args.len() as u32) << 8 | mask << 16;
        let w = self.alloc_work();
        let mut params = vec![Param::Imm(h), Param::Addr(Operand::new(Sym::Work(w)))];
        for &a in &args {
            let o = self.addr(a);
            params.push(Param::Addr(o));
        }
        self.out.call(Service::Std, &params);
        for a in args {
            self.release(a);
        }
        self.stack.push(Val {
            loc: Loc::Work(w),
            flt: res_flt,
        });
    }
}
