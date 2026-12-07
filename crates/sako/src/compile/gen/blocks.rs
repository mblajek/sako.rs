//! Bloki, tablice i zdania na nich (K3, docs/kompilator.md §10): elementy z indeksem liczonym
//! wierszami do rejestru B, `STRUKTURA`, przypisanie wielokrotne, `CZYTAJ`/`DRUKUJ` bloków,
//! zdania logiczne.
//!
//! Układ pola bloków jest ten sam co w interpreterze (`K1View::blocks`), więc aliasy z G 70
//! działają tak samo. Element całkowity `A(i)` to `UMA baza +` z B = pozycja, ułamkowy to
//! `UAD baza +` (podwójna modyfikacja B, `2b`: [ROZK §2]). Pozycja z wielu indeksów:
//! `((i0·d1 + i1)·d2 + i2)…` [06 §3.6, G 37]; wymiary `dk` to stałe albo (przy bloku ze zdaniem
//! `STRUKTURA`) słowa pamięci, które zdanie `STRUKTURA` zmienia usługą.

use super::*;
use crate::ast::{LogItem, MultiIndex, Name};
use crate::compile::asm::{LogicDesc, PoolBlock, StructDesc, CODE_BASE};
use crate::interp::K1Block;

/// Pozycja elementu w bloku (liczona w elementach, nie w słowach).
#[derive(Clone, Copy)]
pub(super) enum Pos {
    /// Znana przy kompilacji.
    Const(i64),
    /// Wartość całkowita (zmienna, miejsce robocze albo A).
    Val(Val),
}

/// Komunikat dostępu poza pamięć programu (jak interpreter, 06 §10.2).
const OUT_OF_POOL: &str =
    "dostęp poza pamięć programu (nielegalny rozkaz, przyczyna 511; G 70, 396)";

impl Gen<'_> {
    /// Pole bloków obrazu: bloki do listingu, dane `TABLICA` i zero kanoniczne bloków
    /// ułamkowych bez danych [G 72–74, 06 §10.3] oraz słowa wymiarów bloków ze `STRUKTURA`.
    pub(super) fn setup_blocks(&mut self) {
        let v = self.view;
        self.out.pool_len = v.pool_len as u32;
        let mut rank: Vec<usize> = v.blocks.iter().map(|b| b.dims.len()).collect();
        for s in &self.ast.sentences[v.start..v.end] {
            if let Stmt::Struktura { dims, names } = &s.node {
                for n in names {
                    if let Some(id) = v.block_id(n) {
                        rank[id as usize] = rank[id as usize].max(dims.len());
                    }
                }
            }
        }
        for (id, b) in v.blocks.iter().enumerate() {
            // Zmienna prosta o tej samej nazwie (np. na liście `CALKOWITE`) to inna pozycja.
            let name = if v.var_names.contains(&b.name) {
                format!("{}_B", b.name)
            } else {
                b.name.clone()
            };
            self.out.pool_blocks.push(PoolBlock {
                name,
                rel: b.rel as u32,
                words: block_words(b) as u32,
            });
            let mut vars = Vec::new();
            if b.has_struct {
                for k in 0..rank[id] {
                    // Wymiary początkowe z `BLOK`, nadmiarowe (po zmianie rangi) 1: ELM = iloczyn.
                    let d = b.dims.get(k).copied().unwrap_or(1);
                    let Sym::Var(i) = self.out.add_var(format!("{}_{}", b.name, k + 1)) else {
                        unreachable!("add_var daje zmienną")
                    };
                    self.out
                        .init_var(Sym::Var(i), vec![Int24::from_i64(d as i64).0.to_word()]);
                    vars.push(i);
                }
            }
            self.dim_vars.push(vars);
        }
        for (rel, words) in &v.tables {
            self.out.pool_init.push((*rel as u32, words.clone()));
        }
        let (z1, z2) = Flt48::ZERO.to_words();
        for &(rel, n) in &v.zero_flt {
            let words = (0..n).map(|i| if i % 2 == 0 { z1 } else { z2 }).collect();
            self.out.pool_init.push((rel as u32, words));
        }
    }

    fn block(&self, id: u32) -> &K1Block {
        &self.view.blocks[id as usize]
    }

    fn width(&self, id: u32) -> i64 {
        if self.block(id).int {
            1
        } else {
            2
        }
    }

    /// Liczba wymiarów (największa liczba z `BLOK` i `STRUKTURA`).
    fn rank(&self, id: u32) -> usize {
        let b = self.block(id);
        if b.has_struct {
            self.dim_vars[id as usize].len()
        } else {
            b.dims.len()
        }
    }

    /// Wymiar `k` bloku: stała albo słowo pamięci (blok ze `STRUKTURA`).
    fn dim_val(&self, id: u32, k: usize) -> Val {
        if self.block(id).has_struct {
            Val::int(Loc::Var(self.dim_vars[id as usize][k]))
        } else {
            Val::int_const(Int24::from_i64(self.block(id).dims[k] as i64).0.to_word())
        }
    }

    /// Adres operandu elementu zerowego bloku + `rel` słów.
    fn pool_operand(rel: i32) -> Operand {
        Operand::new(Sym::Pool(0)).plus(rel)
    }

    /// Element zerowy bloku jako operand w pamięci (nazwa bloku bez indeksów [G 38]).
    pub(super) fn block0(&self, id: u32) -> Val {
        Val {
            loc: Loc::Pool(self.block(id).rel as i32),
            flt: !self.block(id).int,
        }
    }

    /// Wartość wyrażenia indeksowego (całkowita); ułamkowy indeks to błąd analizy w interpreterze.
    fn index_vals(&mut self, es: &[Expr]) -> Result<Vec<Val>, RunError> {
        for e in es {
            self.expr(e)?;
            let v = self.pop();
            if v.flt {
                return Err(unsupported(self.line, "indeks ułamkowy"));
            }
            self.stack.push(v);
        }
        let mut vals: Vec<Val> = (0..es.len()).map(|_| self.pop()).collect();
        vals.reverse();
        Ok(vals)
    }

    /// `l · r` bez nadmiaru (do pozycji elementu): `M := l`, `MNM r`, wynik z M do A.
    fn raw_mul(&mut self, l: Val, r: Val) -> Val {
        if l.is_acc() {
            self.out.ins("ZAM", Operand::new(Sym::Abs(0)));
        } else {
            let a = self.addr(l);
            self.out.ins("UMM", a);
            self.release(l);
        }
        let a = self.addr(r);
        self.out.ins("MNM", a);
        self.release(r);
        self.out.ins("ZAM", Operand::new(Sym::Abs(0)));
        Val::int(Loc::Acc)
    }

    /// Pozycja elementu z indeksów wierszami [06 §3.6]; mniej indeksów niż wymiarów liczy się dla
    /// pierwszych wymiarów [G 38]. Wymaga, by operand w rejestrach (poza indeksami) nie istniał
    /// albo został odłożony (`spill`).
    pub(super) fn index_pos(&mut self, id: u32, mut idx: Vec<Val>) -> Result<Pos, RunError> {
        let n = idx.len();
        if n > self.rank(id) || n == 0 {
            return Err(unsupported(
                self.line,
                "liczba indeksów większa od liczby wymiarów bloku",
            ));
        }
        let all_const: Option<Vec<i64>> = idx
            .iter()
            .map(|v| match v.loc {
                Loc::Const(w, _) => Some(i64::from(Int24::from_word(w).to_i32())),
                _ => None,
            })
            .collect();
        if let Some(c) = all_const {
            if n == 1 || !self.block(id).has_struct {
                let mut pos = c[0];
                for (k, &ck) in c.iter().enumerate().skip(1) {
                    pos = pos
                        .wrapping_mul(self.block(id).dims[k] as i64)
                        .wrapping_add(ck);
                }
                return Ok(Pos::Const(pos));
            }
        }
        if n == 1 {
            return Ok(Pos::Val(idx[0]));
        }
        for v in idx.iter_mut() {
            *v = self.in_memory(*v);
        }
        self.spill();
        let mut acc = idx[0];
        for (k, &i) in idx.iter().enumerate().skip(1) {
            let d = self.dim_val(id, k);
            acc = self.raw_mul(acc, d);
            if !matches!(i.loc, Loc::Const(w, _) if w & MAG_MASK == 0) {
                let a = self.addr(i);
                self.out.ins("DOA", a);
                self.release(i);
            }
        }
        Ok(Pos::Val(acc))
    }

    /// Adres względny elementu o znanej pozycji; `None`, gdy poza polem bloków (błąd 511).
    fn fixed(&self, id: u32, pos: i64) -> Option<i32> {
        let w = self.width(id);
        let rel = (self.block(id).rel as i64).wrapping_add(pos.wrapping_mul(w));
        let in_pool = rel + w <= self.view.pool_len as i64 && rel >= -i64::from(CODE_BASE);
        in_pool.then_some(rel as i32)
    }

    /// Pozycja do rejestru B (A zostaje, gdy pozycja jest w pamięci; z A: `ZBA` zamienia je).
    fn load_b(&mut self, pv: Val) {
        if pv.is_acc() {
            self.out.ins("ZBA", Operand::new(Sym::Abs(0)));
        } else {
            let a = self.addr(pv);
            self.out.ins("UMB", a);
            self.release(pv);
        }
    }

    /// Błąd wykonania „poza pamięć programu” w tym miejscu.
    fn pool_error(&mut self) {
        self.runtime_error(OUT_OF_POOL);
    }

    /// Odczyt elementu `A(idx…)`: stała pozycja to operand w pamięci, inaczej `UMA`/`UAD baza +`.
    pub(super) fn elem_read(&mut self, id: u32, idx: Vec<Val>) -> Result<Val, RunError> {
        let flt = !self.block(id).int;
        match self.index_pos(id, idx)? {
            Pos::Const(p) => match self.fixed(id, p) {
                Some(rel) => Ok(Val {
                    loc: Loc::Pool(rel),
                    flt,
                }),
                None => {
                    self.pool_error();
                    Ok(if flt {
                        Val::flt_const(Flt48::ZERO)
                    } else {
                        Val::int_const(0)
                    })
                }
            },
            Pos::Val(pv) => {
                self.spill();
                self.load_b(pv);
                let base = Self::pool_operand(self.block(id).rel as i32);
                self.out
                    .ins_mod(if flt { "UAD" } else { "UMA" }, base, true, false);
                Ok(Val { loc: Loc::Acc, flt })
            }
        }
    }

    /// Zapis `v` do elementu o pozycji `pos` (z konwersją typu [03 §6.3]).
    pub(super) fn store_elem(&mut self, id: u32, pos: Pos, v: Val) {
        let int_t = self.block(id).int;
        match pos {
            Pos::Const(p) => match self.fixed(id, p) {
                Some(rel) => self.store_to(Self::pool_operand(rel), int_t, v),
                None => {
                    self.release(v);
                    self.pool_error();
                }
            },
            Pos::Val(pv) => {
                // Pozycja z A trafia do B pierwsza (v nie jest wtedy w rejestrach).
                let b_done = pv.is_acc();
                if b_done {
                    self.out.ins("ZBA", Operand::new(Sym::Abs(0)));
                }
                let cv = match (int_t, v.flt) {
                    (true, false) | (false, true) => v,
                    (false, false) => self.as_flt(v),
                    (true, true) => self.flt_to_int(v),
                };
                if !b_done {
                    self.load_b(pv);
                }
                if int_t {
                    self.load_acc(cv);
                } else {
                    self.load_am(cv);
                }
                let base = Self::pool_operand(self.block(id).rel as i32);
                self.out
                    .ins_mod(if int_t { "PZA" } else { "PAD" }, base, true, false);
            }
        }
    }

    /// Ułamkowa → całkowita (zaokrąglenie, nadmiar → N) [G 61–62]: stała przy kompilacji, reszta
    /// usługą `Ftoi` (wynik w A).
    fn flt_to_int(&mut self, v: Val) -> Val {
        if let Loc::Const(a, b) = v.loc {
            let (i, ovf) = Flt48::from_words(a, b).to_int24_round();
            if ovf {
                self.set_n();
            }
            return Val::int_const(i.to_word());
        }
        let src = self.in_memory(v);
        let a = self.addr(src);
        self.out.call(Service::Ftoi, &[Param::Addr(a)]);
        self.release(src);
        Val::int(Loc::Acc)
    }

    /// `A(i…) = w`, indeksy już policzone.
    pub(super) fn assign_elem(
        &mut self,
        id: u32,
        idx: Vec<Val>,
        value: &Expr,
    ) -> Result<(), RunError> {
        let pos = self.index_pos(id, idx)?;
        if let Pos::Val(pv) = pos {
            self.stack.push(pv);
        }
        self.expr(value)?;
        let v = self.pop();
        let pos = match pos {
            Pos::Val(_) => Pos::Val(self.pop()),
            c => c,
        };
        self.store_elem(id, pos, v);
        Ok(())
    }

    /// Zdanie przypisania do elementu bloku `A(i…) = w`.
    pub(super) fn assign_indexed(
        &mut self,
        id: u32,
        indices: &[Expr],
        value: &Expr,
    ) -> Result<(), RunError> {
        let idx = self.index_vals(indices)?;
        self.assign_elem(id, idx, value)
    }

    // --- Operacje RPN na blokach ------------------------------------------------------------

    /// `Op::Elem`: indeksy ze stosu.
    pub(super) fn op_elem(&mut self, id: u32, argc: u32) -> Result<(), RunError> {
        let mut idx: Vec<Val> = (0..argc).map(|_| self.pop()).collect();
        idx.reverse();
        let v = self.elem_read(id, idx)?;
        self.stack.push(v);
        Ok(())
    }

    /// `ELM(A)`: liczba elementów bloku (iloczyn wymiarów) [G 308].
    pub(super) fn op_elm(&mut self, id: u32) {
        self.pop();
        let b = self.block(id);
        if !b.has_struct {
            let n: i64 = b.dims.iter().product::<usize>() as i64;
            self.stack
                .push(Val::int_const(Int24::from_i64(n).0.to_word()));
            return;
        }
        self.spill();
        let mut acc = self.dim_val(id, 0);
        for k in 1..self.rank(id) {
            let d = self.dim_val(id, k);
            acc = self.raw_mul(acc, d);
        }
        self.stack.push(acc);
    }

    /// `ADR(A)`: adres elementu zerowego bloku [G 309] (bezwzględny w obrazie).
    pub(super) fn op_adr(&mut self, id: u32) {
        self.pop();
        let o = Self::pool_operand(self.block(id).rel as i32);
        let Sym::AddrConst(i) = self.out.addr_constant(o) else {
            unreachable!("addr_constant")
        };
        self.stack.push(Val::int(Loc::AddrConst(i)));
    }

    // --- Zdania -----------------------------------------------------------------------------

    /// `STRUKTURA (w1,…) : A, B…` [06 §5, G 79–82]: zakresy do pamięci, usługa na każdy blok.
    pub(super) fn struktura(&mut self, dims: &[Expr], names: &[Name]) -> Result<(), RunError> {
        let n = dims.len();
        let mut vals = self.index_vals(dims)?;
        for v in vals.iter_mut() {
            *v = self.in_memory(*v);
        }
        for name in names {
            let id = self
                .view
                .block_id(name)
                .ok_or_else(|| unsupported(self.line, "STRUKTURA: nie blok"))?;
            let m = self.dim_vars[id as usize].len();
            let b = self.block(id).clone();
            let limit = if b.rel < self.view.pool_top {
                self.view.pool_top
            } else {
                self.view.pool_len
            };
            let idx = self.out.structs.len() as u32;
            self.out.structs.push(StructDesc {
                name: b.name.clone(),
                int: b.int,
                base: b.rel as u32,
                limit: limit as u32,
            });
            let mut params = vec![Param::Imm((n | m << 8) as u32), Param::Imm(idx)];
            for &v in &vals {
                let a = self.addr(v);
                params.push(Param::Addr(a));
            }
            for &d in &self.dim_vars[id as usize].clone() {
                params.push(Param::Addr(Operand::new(Sym::Var(d))));
            }
            self.out.call(Service::Struktura, &params);
        }
        for v in vals {
            self.release(v);
        }
        Ok(())
    }

    /// `A(l1, =i2, …) = w` [G 99–102, 05 §2.2]: zmienne kontrolujące biegną od zakresu do 0
    /// (ostatnia najszybciej), wyrażenia indeksowe liczone na głębokości równej liczbie zmiennych
    /// kontrolujących na lewo od nich.
    pub(super) fn assign_multi(
        &mut self,
        name: &Name,
        indices: &[MultiIndex],
        value: &Expr,
    ) -> Result<(), RunError> {
        let id = self
            .view
            .block_id(name)
            .ok_or_else(|| unsupported(self.line, "przypisanie wielokrotne: nie blok"))?;
        let mut ctrl: Vec<(usize, u32)> = Vec::new();
        let mut exprs: Vec<(usize, usize, &Expr)> = Vec::new();
        for (p, m) in indices.iter().enumerate() {
            match m {
                MultiIndex::Expr(e) => exprs.push((ctrl.len(), p, e)),
                MultiIndex::Control(n) => {
                    let Some((slot, true)) = self.view.simple_var(n) else {
                        return Err(unsupported(self.line, "zmienna kontrolująca nie całkowita"));
                    };
                    ctrl.push((p, slot));
                }
            }
        }
        let mut idx: Vec<Option<Val>> = vec![None; indices.len()];
        for &(p, slot) in &ctrl {
            idx[p] = Some(Val::int(Loc::Var(slot)));
        }
        let mut held = Vec::new();
        self.multi_level(id, &ctrl, &exprs, value, 0, &mut idx, &mut held)?;
        for v in held {
            if let Loc::Work(i) = v.loc {
                self.pinned.retain(|&p| p != i);
                self.work_used[i as usize] = false;
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn multi_level(
        &mut self,
        id: u32,
        ctrl: &[(usize, u32)],
        exprs: &[(usize, usize, &Expr)],
        value: &Expr,
        k: usize,
        idx: &mut Vec<Option<Val>>,
        held: &mut Vec<Val>,
    ) -> Result<(), RunError> {
        for &(d, p, e) in exprs {
            if d == k {
                self.expr(e)?;
                let v = self.pop();
                if v.flt {
                    return Err(unsupported(self.line, "indeks ułamkowy"));
                }
                let v = match v.loc {
                    Loc::Const(..) => v,
                    _ => {
                        // Własne miejsce na cały czas zdania (pętle wewnętrzne liczą dalej).
                        let w = self.in_memory(v);
                        if let Loc::Work(i) = w.loc {
                            self.pinned.push(i);
                            held.push(w);
                        }
                        w
                    }
                };
                idx[p] = Some(v);
            }
        }
        if k == ctrl.len() {
            let vals: Vec<Val> = idx.iter().map(|v| v.expect("indeks")).collect();
            return self.assign_elem(id, vals, value);
        }
        let (p, slot) = ctrl[k];
        let var = Operand::new(Sym::Var(slot));
        // Zmienna := wymiar − 1.
        let one = self.constant(Int24::ONE.to_word());
        match self.dim_val(id, p).loc {
            Loc::Const(w, _) => {
                let c = self.constant(
                    Int24::from_i64(i64::from(Int24::from_word(w).to_i32()) - 1)
                        .0
                        .to_word(),
                );
                self.out.ins("UMA", c);
            }
            _ => {
                self.spill();
                let d = self.dim_val(id, p);
                let a = self.addr(d);
                self.out.ins("UMA", a);
                self.out.ins("ODA", one);
            }
        }
        self.out.ins("PZA", var);
        let body = self.fresh_label("MB");
        let exit = self.fresh_label("ME");
        self.out.place(body);
        self.multi_level(id, ctrl, exprs, value, k + 1, idx, held)?;
        self.out.ins("UMA", var);
        self.out.ins("SZA", Sym::Label(exit));
        self.out.ins("ODA", one);
        self.out.ins("PZA", var);
        self.out.ins("SKO", Sym::Label(body));
        self.out.place(exit);
        Ok(())
    }

    /// `CZYTAJ`/`CZYTAJ OKTALNIE` jednej pozycji listy: zmienna, element bloku albo `*A`.
    pub(super) fn czytaj_item(&mut self, it: &ReadItem, octal: bool) -> Result<(), RunError> {
        let flags = |int: bool| u32::from(int) | u32::from(octal) << 1;
        match it {
            ReadItem::Var(LValue::Var(name)) => {
                if let Some(id) = self.view.block_id(name) {
                    let b = self.block(id);
                    let (rel, int) = (b.rel as i32, b.int);
                    self.out.call(
                        Service::Czytaj,
                        &[Param::Imm(flags(int)), Param::Addr(Self::pool_operand(rel))],
                    );
                } else if let Some((slot, int)) = self.view.simple_var(name) {
                    self.out.call(
                        Service::Czytaj,
                        &[
                            Param::Imm(flags(int)),
                            Param::Addr(Operand::new(Sym::Var(slot))),
                        ],
                    );
                } else {
                    return Err(unsupported(self.line, "CZYTAJ: nieznana zmienna"));
                }
            }
            ReadItem::Var(LValue::Elem { name, indices }) => {
                let id = self
                    .view
                    .block_id(name)
                    .ok_or_else(|| unsupported(self.line, "CZYTAJ: nieznany blok"))?;
                let int = self.block(id).int;
                let idx = self.index_vals(indices)?;
                match self.index_pos(id, idx)? {
                    Pos::Const(p) => match self.fixed(id, p) {
                        Some(rel) => self.out.call(
                            Service::Czytaj,
                            &[Param::Imm(flags(int)), Param::Addr(Self::pool_operand(rel))],
                        ),
                        None => self.pool_error(),
                    },
                    Pos::Val(pv) => {
                        // Liczba do miejsca roboczego (usługa nie rusza A ani B), potem do elementu.
                        let w = self.alloc_work();
                        self.out.call(
                            Service::Czytaj,
                            &[
                                Param::Imm(flags(int)),
                                Param::Addr(Operand::new(Sym::Work(w))),
                            ],
                        );
                        self.load_b(pv);
                        let tmp = Operand::new(Sym::Work(w));
                        let base = Self::pool_operand(self.block(id).rel as i32);
                        self.out.ins(if int { "UMA" } else { "UAM" }, tmp);
                        self.out
                            .ins_mod(if int { "PZA" } else { "PAD" }, base, true, false);
                        self.release(Val {
                            loc: Loc::Work(w),
                            flt: false,
                        });
                    }
                }
            }
            ReadItem::Block(name) => {
                let id = self
                    .view
                    .block_id(name)
                    .ok_or_else(|| unsupported(self.line, "CZYTAJ: nieznany blok"))?;
                let b = self.block(id);
                let (rel, int) = (b.rel as i32, b.int);
                let n = self.rank(id);
                let mut params = vec![
                    Param::Imm(flags(int) | (n as u32) << 8),
                    Param::Addr(Self::pool_operand(rel)),
                ];
                for k in 0..n {
                    let d = self.dim_val(id, k);
                    params.push(Param::Addr(self.addr(d)));
                }
                self.out.call(Service::CzytajBlok, &params);
            }
        }
        Ok(())
    }

    /// `CZYTAJ WIERSZ : a` / `DRUKUJ WIERSZ : a`.
    pub(super) fn wiersz(&mut self, names: &[Name], read: bool) -> Result<(), RunError> {
        for n in names {
            let id = self
                .view
                .block_id(n)
                .ok_or_else(|| unsupported(self.line, "WIERSZ: nie blok"))?;
            let a = Self::pool_operand(self.block(id).rel as i32);
            let svc = if read {
                Service::CzytajWiersz
            } else {
                Service::DrukujWiersz
            };
            self.out.call(svc, &[Param::Addr(a)]);
        }
        Ok(())
    }

    /// `DRUKUJ OKTALNIE x, y…`.
    pub(super) fn drukuj_oktalnie(&mut self, items: &[Expr]) -> Result<(), RunError> {
        for it in items {
            self.expr(it)?;
            let x = self.pop();
            let x = self.in_memory(x);
            let a = self.addr(x);
            self.out.call(
                Service::DrukujOkt,
                &[Param::Imm(u32::from(!x.flt)), Param::Addr(a)],
            );
            self.release(x);
        }
        Ok(())
    }

    /// Operand i typ zmiennej logicznej: zmienna prosta albo element zerowy bloku.
    fn logic_var(&self, n: &Name) -> Result<(Operand, bool), RunError> {
        if let Some(id) = self.view.block_id(n) {
            let b = self.block(id);
            return Ok((Self::pool_operand(b.rel as i32), !b.int));
        }
        match self.view.simple_var(n) {
            Some((slot, int)) => Ok((Operand::new(Sym::Var(slot)), !int)),
            None => Err(unsupported(self.line, "zdanie logiczne: nieznana zmienna")),
        }
    }

    /// Zdanie logiczne `a [ wyrażenie` [G 140–151]: usługa liczy na słowach (`logic_eval`).
    pub(super) fn logic_assign(
        &mut self,
        target: &Name,
        value: &crate::ast::LogExpr,
    ) -> Result<(), RunError> {
        let (tgt, tflt) = self.logic_var(target)?;
        let mut flt = Vec::new();
        let mut addrs = Vec::new();
        for it in &value.items {
            match it {
                LogItem::Var(n) => {
                    let (o, f) = self.logic_var(n)?;
                    flt.push(f);
                    addrs.push(Param::Addr(o));
                }
                LogItem::ShiftVar { name, .. } => {
                    let Some((slot, int)) = self.view.simple_var(name) else {
                        return Err(unsupported(self.line, "przesunięcie o element bloku"));
                    };
                    flt.push(!int);
                    addrs.push(Param::Addr(Operand::new(Sym::Var(slot))));
                }
                _ => {}
            }
        }
        let idx = self.out.logics.len() as u32;
        self.out.logics.push(LogicDesc {
            expr: value.clone(),
            flt,
        });
        let mut params = vec![
            Param::Imm(idx | if tflt { 0 } else { 0x80_0000 }),
            Param::Addr(tgt),
        ];
        params.extend(addrs);
        self.out.call(Service::Logika, &params);
        Ok(())
    }
}

/// Liczba słów bloku (iloczyn wymiarów razy 1 albo 2).
fn block_words(b: &K1Block) -> usize {
    b.dims.iter().product::<usize>() * if b.int { 1 } else { 2 }
}
