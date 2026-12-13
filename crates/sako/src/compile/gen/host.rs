//! Zdania związane z otoczeniem programu (K5, docs/kompilator.md §12): bęben, taśmy magnetyczne
//! (`CHR`, `BTM`) i `IDZ DO ROZDZIALU`. Liczy je gospodarz ([`Service::Beben`], [`Service::Tasma`],
//! [`Service::Rozdzial`]); kod przygotowuje adresy argumentów.

use super::blocks::Pos;
use super::*;
use crate::ast::{Name, TapeFrom};
use crate::compile::rt::{
    DRUM_POS, DRUM_TAG_INT, DRUM_TAG_LAST, DRUM_TAG_SHIFT, TAPE_FETCH, TAPE_FIND, TAPE_OPEN,
    TAPE_SEEK, TAPE_WRITE,
};

impl Gen<'_> {
    /// Wyrażenie całkowite jako operand w pamięci; ułamkowe to błąd wykonania w tym miejscu
    /// (interpreter: `eval_int`).
    fn int_operand(&mut self, e: &Expr, what: &str) -> Result<Operand, RunError> {
        self.expr(e)?;
        let v = self.pop();
        if v.flt {
            self.release(v);
            self.raise(None, &format!("{what} musi być całkowity, a jest ułamkowy"));
            let z = self.constant(0);
            return Ok(z);
        }
        let v = self.in_memory(v);
        // Miejsce robocze trzyma wartość do wywołania usługi; zwalnia je koniec zdania
        // (`POSUN`, `POBIERZ` liczą kilka operandów po kolei).
        self.stmt_temps.push(v);
        Ok(self.addr(v))
    }

    /// `IDZ DO ROZDZIALU n` [G 215]: gospodarz odtwarza rozdział i przekazuje sterowanie.
    pub(super) fn idz_do_rozdzialu(&mut self, e: &Expr) -> Result<(), RunError> {
        let a = self.int_operand(e, "numer rozdziału")?;
        self.out.call(Service::Rozdzial, &[Param::Addr(a)]);
        Ok(())
    }

    // --- Bęben ------------------------------------------------------------------------------

    /// `PISZ NA BEBEN OD a : lista` / `CZYTAJ Z BEBNA OD a : lista` [G 152–156].
    pub(super) fn drum_list(
        &mut self,
        op: u32,
        addr: &Expr,
        items: &[ReadItem],
    ) -> Result<(), RunError> {
        let a = self.int_operand(addr, "adres bębnowy")?;
        // Ustawienie adresu i kolejne zmienne proste (elementy o stałym miejscu) idą jednym
        // wywołaniem `BebenK` (słowo na pozycję); reszta jak dotąd, po kolei, bo indeks elementu
        // może czytać zmienną wczytaną wcześniej z tej samej listy.
        let mut pending = vec![(a, DRUM_POS << DRUM_TAG_SHIFT)];
        // Wyniki proste wczytane w tym wywołaniu: znacznik „ma wartość” po wywołaniu.
        let mut marks = Vec::new();
        for it in items {
            if let Some((o, int, slot)) = self.drum_simple(it) {
                let tag = op << DRUM_TAG_SHIFT | if int { DRUM_TAG_INT } else { 0 };
                pending.push((o, tag));
                if op != DRUM_WRITE {
                    marks.push(slot);
                }
                continue;
            }
            self.drum_flush(&mut pending, &mut marks);
            self.drum_item(op, it)?;
        }
        self.drum_flush(&mut pending, &mut marks);
        Ok(())
    }

    /// Pozycja listy bębna, której adres znany jest bez kodu: zmienna prosta albo element bloku
    /// o stałym miejscu (indeksy stałe).
    fn drum_simple(&mut self, it: &ReadItem) -> Option<(Operand, bool, u32)> {
        match it {
            ReadItem::Var(LValue::Var(name)) if self.view.block_id(name).is_none() => {
                let (slot, int) = self.view.simple_var(name)?;
                Some((self.slot_op(slot), int, slot))
            }
            _ => None,
        }
    }

    /// Wywołanie `BebenK` z zebranych słów (ostatnie z bitem końca), potem znaczniki wyników.
    fn drum_flush(&mut self, pending: &mut Vec<(Operand, u32)>, marks: &mut Vec<u32>) {
        let n = pending.len();
        if n == 0 {
            return;
        }
        let params: Vec<Param> = pending
            .drain(..)
            .enumerate()
            .map(|(i, (o, t))| Param::Tag(o, if i + 1 == n { t | DRUM_TAG_LAST } else { t }))
            .collect();
        self.out.call(Service::BebenK, &params);
        for slot in std::mem::take(marks) {
            self.mark_set(slot);
        }
    }

    fn drum_desc(op: u32, int: bool) -> u32 {
        op | u32::from(int) << 8 | 1 << 16
    }

    fn drum_item(&mut self, op: u32, it: &ReadItem) -> Result<(), RunError> {
        let write = op == DRUM_WRITE;
        match it {
            ReadItem::Var(LValue::Var(name)) => {
                if let Some(id) = self.view.block_id(name) {
                    let int = self.block(id).int;
                    let p = self.block_param(id);
                    self.out
                        .call(Service::Beben, &[Param::Imm(Self::drum_desc(op, int)), p]);
                } else if let Some((slot, int)) = self.view.simple_var(name) {
                    let o = self.slot_op(slot);
                    self.out.call(
                        Service::Beben,
                        &[Param::Imm(Self::drum_desc(op, int)), Param::Addr(o)],
                    );
                    if !write {
                        self.mark_set(slot);
                    }
                } else {
                    return Err(unsupported(self.line, "bęben: nieznana zmienna"));
                }
            }
            ReadItem::Var(LValue::Elem { name, indices }) => {
                let id = self
                    .view
                    .block_id(name)
                    .ok_or_else(|| unsupported(self.line, "bęben: nieznany blok"))?;
                let int = self.block(id).int;
                let desc = Param::Imm(Self::drum_desc(op, int));
                let idx = self.index_vals(indices)?;
                self.elem_name = Some(name.to_string());
                let pos = self.index_pos(id, idx)?;
                match self.pos_for(id, pos) {
                    Pos::Const(p) => match self.fixed(id, p) {
                        Some(rel) => self.out.call(
                            Service::Beben,
                            &[desc, Param::Addr(Self::pool_operand(rel))],
                        ),
                        None => self.pool_error(),
                    },
                    Pos::Val(pv) => {
                        // Słowa przechodzą przez miejsce robocze: usługa nie rusza A ani B.
                        let w = self.alloc_work();
                        let tmp = Operand::new(Sym::Work(w));
                        let (base, ind) = self.base_of(id);
                        if write {
                            self.load_b(pv);
                            self.out
                                .ins_mod(if int { "UMA" } else { "UAD" }, base, !ind, ind);
                            self.out.ins(if int { "PZA" } else { "PAM" }, tmp);
                            self.out.call(Service::Beben, &[desc, Param::Addr(tmp)]);
                        } else {
                            self.out.call(Service::Beben, &[desc, Param::Addr(tmp)]);
                            self.load_b(pv);
                            self.out.ins(if int { "UMA" } else { "UAM" }, tmp);
                            self.out
                                .ins_mod(if int { "PZA" } else { "PAD" }, base, !ind, ind);
                        }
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
                    .ok_or_else(|| unsupported(self.line, "bęben: nieznany blok"))?;
                let int = self.block(id).int;
                let n = self.rank(id) as u32;
                let bp = self.block_param(id);
                let desc = op | u32::from(int) << 8 | 1 << 9 | (1 + n) << 16;
                let mut params = vec![Param::Imm(desc), bp];
                for k in 0..n as usize {
                    let d = self.dim_val(id, k);
                    params.push(Param::Addr(self.addr(d)));
                }
                self.out.call(Service::Beben, &params);
            }
        }
        Ok(())
    }

    // --- Taśmy ------------------------------------------------------------------------------

    /// Wynik usługi `Tasma` w A jako całkowita.
    fn tape_call(&mut self, op: u32, arg: u32, params: Vec<Param>) {
        let desc = op | arg << 8 | (params.len() as u32) << 16;
        let mut all = vec![Param::Imm(desc)];
        all.extend(params);
        self.out.call(Service::Tasma, &all);
    }

    /// `CHR(n)` / `BTM(n)` [G 159, 307].
    pub(super) fn tape_function(&mut self, chr: bool, arg: Val) {
        if arg.flt {
            self.release(arg);
            self.raise(None, "funkcja CHR/BTM wymaga argumentu całkowitego");
            self.stack.push(Val::int_const(0));
            return;
        }
        // Usługa zapisuje wynik w A: wartość leżąca niżej w rejestrach idzie do pamięci.
        let v = self.in_memory(arg);
        self.spill();
        let a = self.addr(v);
        self.tape_call(
            if chr { TAPE_CHR } else { TAPE_BTM },
            0,
            vec![Param::Addr(a)],
        );
        self.release(v);
        self.stack.push(Val::int(Loc::Acc));
    }

    /// Zdanie z samym numerem stacji i opcjonalnymi dalszymi parametrami (`ZAMKNIJ`, `ZMIEN`).
    pub(super) fn tape_simple(
        &mut self,
        op_arg: u32,
        station: &Expr,
        rest: &[Param],
    ) -> Result<(), RunError> {
        let st = self.int_operand(station, "numer stacji taśmy")?;
        let mut params = vec![Param::Addr(st)];
        params.extend_from_slice(rest);
        self.tape_call(op_arg & 0xFF, op_arg >> 8, params);
        Ok(())
    }

    fn default_const(
        &mut self,
        e: Option<&Expr>,
        default: i32,
        what: &str,
    ) -> Result<Operand, RunError> {
        match e {
            Some(e) => self.int_operand(e, what),
            None => Ok(self.constant(Int24::from_i64(i64::from(default)).0.to_word())),
        }
    }

    /// `OTWORZ a [, {* | x}] : y [, s [, w]]` [G 160–162].
    pub(super) fn otworz(&mut self, st: &Stmt) -> Result<(), RunError> {
        let Stmt::Otworz {
            station,
            from,
            name,
            section,
            validity,
        } = st
        else {
            unreachable!()
        };
        let a = self.int_operand(station, "numer stacji taśmy")?;
        let s = self.default_const(section.as_ref(), 1, "numer sekcji")?;
        let w = self.default_const(validity.as_ref(), 0, "okres ważności")?;
        let y = self.out.add_text(name.text.clone());
        let (arg, x) = match from {
            TapeFrom::Start => (0, 0),
            TapeFrom::Star => (1, 0),
            TapeFrom::Name(x) => (2, self.out.add_text(x.text.clone())),
        };
        self.tape_call(
            TAPE_OPEN,
            arg,
            vec![
                Param::Addr(a),
                Param::Addr(s),
                Param::Addr(w),
                Param::Imm(y),
                Param::Imm(x),
            ],
        );
        Ok(())
    }

    /// Specyfikacje bloków `ZAPISZ`/`POBIERZ`: `[rząd | całkowity << 8, baza, wymiary…]`.
    fn tape_block_params(&mut self, blocks: &[Name]) -> Result<Vec<Param>, RunError> {
        let mut params = Vec::new();
        for b in blocks {
            let id = self
                .view
                .block_id(b)
                .ok_or_else(|| unsupported(self.line, "taśma: nieznany blok"))?;
            let int = self.block(id).int;
            let n = self.rank(id);
            params.push(Param::Imm(n as u32 | u32::from(int) << 8));
            let bp = self.block_param(id);
            params.push(bp);
            for k in 0..n {
                let d = self.dim_val(id, k);
                params.push(Param::Addr(self.addr(d)));
            }
        }
        Ok(params)
    }

    /// `ZAPISZ a [, z] : b1,…` (taśma) [G 163–165]: numer pierwszego bloku TM wraca w A (0 = nie
    /// zapisano), a przy sukcesie trafia do `z`.
    pub(super) fn zapisz_tasma(
        &mut self,
        station: &Expr,
        first: Option<&LValue>,
        blocks: &[Name],
    ) -> Result<(), RunError> {
        if blocks.len() > 255 {
            return Err(unsupported(self.line, "ZAPISZ z ponad 255 blokami"));
        }
        let a = self.int_operand(station, "numer stacji taśmy")?;
        let mut params = vec![Param::Addr(a)];
        params.extend(self.tape_block_params(blocks)?);
        if params.len() > 255 {
            return Err(unsupported(self.line, "ZAPISZ: za dużo parametrów"));
        }
        self.tape_call(TAPE_WRITE, blocks.len() as u32, params);
        if let Some(z) = first {
            let skip = self.fresh_label("TZ");
            let v = self.in_memory(Val::int(Loc::Acc));
            let at = self.addr(v);
            self.out.ins("UMA", at);
            self.out.ins("SZA", Sym::Label(skip));
            self.store_lvalue_int(z, v)?;
            self.out.place(skip);
        }
        Ok(())
    }

    /// Zapis liczby całkowitej `v` (w pamięci) do `z` z konwersją typu celu.
    fn store_lvalue_int(&mut self, z: &LValue, v: Val) -> Result<(), RunError> {
        match z {
            LValue::Var(name) => {
                if let Some(id) = self.view.block_id(name) {
                    self.store_elem(id, Pos::Const(0), v);
                } else if let Some((slot, int)) = self.view.simple_var(name) {
                    self.store_var(slot, int, v);
                } else {
                    return Err(unsupported(self.line, "ZAPISZ: nieznana zmienna"));
                }
            }
            LValue::Elem { name, indices } => {
                let id = self
                    .view
                    .block_id(name)
                    .ok_or_else(|| unsupported(self.line, "ZAPISZ: nieznany blok"))?;
                let idx = self.index_vals(indices)?;
                self.elem_name = Some(name.to_string());
                let pos = self.index_pos(id, idx)?;
                self.store_elem(id, pos, v);
            }
        }
        Ok(())
    }

    /// `ZNAJDZ a : y [, s]` [G 167–168].
    pub(super) fn znajdz(
        &mut self,
        station: &Expr,
        name: &Name,
        section: Option<&Expr>,
    ) -> Result<(), RunError> {
        let a = self.int_operand(station, "numer stacji taśmy")?;
        let s = self.default_const(section, 1, "numer sekcji")?;
        let y = self.out.add_text(name.text.clone());
        self.tape_call(
            TAPE_FIND,
            0,
            vec![Param::Addr(a), Param::Imm(y), Param::Addr(s)],
        );
        Ok(())
    }

    /// `POSUN a : n` [G 169].
    pub(super) fn posun(&mut self, station: &Expr, block: &Expr) -> Result<(), RunError> {
        let a = self.int_operand(station, "numer stacji taśmy")?;
        let n = self.int_operand(block, "numer bloku TM")?;
        self.tape_call(TAPE_SEEK, 0, vec![Param::Addr(a), Param::Addr(n)]);
        Ok(())
    }

    /// `POBIERZ a [, n] : b1,…` [G 170–171].
    pub(super) fn pobierz(
        &mut self,
        station: &Expr,
        from: Option<&Expr>,
        blocks: &[Name],
    ) -> Result<(), RunError> {
        if blocks.len() > 127 {
            return Err(unsupported(self.line, "POBIERZ z ponad 127 blokami"));
        }
        let a = self.int_operand(station, "numer stacji taśmy")?;
        let mut params = vec![Param::Addr(a)];
        if let Some(e) = from {
            let n = self.int_operand(e, "numer bloku TM")?;
            params.push(Param::Addr(n));
        }
        params.extend(self.tape_block_params(blocks)?);
        if params.len() > 255 {
            return Err(unsupported(self.line, "POBIERZ: za dużo parametrów"));
        }
        let arg = blocks.len() as u32 | u32::from(from.is_some()) << 7;
        self.tape_call(TAPE_FETCH, arg, params);
        Ok(())
    }
}
