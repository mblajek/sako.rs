//! Zdania logiczne `a [ wyrażenie` jako rozkazy ZAM-41 (K5, docs/kompilator.md §14) [G 140–151,
//! 04 §5]. Słowo krótkie (zmienna całkowita, liczba oktalna krótka) leży w A, długie (zmienna
//! ułamkowa, liczba oktalna długa) w A i M. `◊` to `MNL`, `+` to `DOL`, negacja to `OSL` z maską
//! (`XOR` z samymi jedynkami), obrót o stałą to `LCA`/`LCD`, a obrót o zmienną liczbę idzie
//! przez B (`LCA 0 +`, `PCA 0 +`); liczba spoza zakresu rozkazu wywołuje usługę [`Service::Obrot`].
//! Wyniki są bit w bit te same co w interpreterze (`interp::memory::logic_eval`).

use super::*;
use crate::ast::{LogExpr, LogItem, Name};
use crate::interp::{log_and_or, log_not, log_shift};
use crate::num::octal::OctWord;

const W24: u32 = 0xFF_FFFF;

impl Gen<'_> {
    /// Zdanie logiczne `a [ w`.
    pub(super) fn logic_assign(&mut self, target: &Name, value: &LogExpr) -> Result<(), RunError> {
        let (tgt, tflt) = self.logic_var(target)?;
        for (i, it) in value.items.iter().enumerate() {
            let raw = matches!(it, LogItem::Var(_)) && Self::sign_masked(&value.items, i);
            self.log_item(it, raw)?;
        }
        let v = self.pop();
        self.log_store(tgt, tflt, v);
        if let Some((slot, _)) = self.view.simple_var(target) {
            self.mark_set(slot);
        }
        Ok(())
    }

    /// `n ( ) [ a`: wartość oktalna funkcji; słowo krótkie to wartość całkowita, długie ułamkowa
    /// [G 210].
    pub(super) fn func_value_logic(&mut self, value: &LogExpr) -> Result<(), RunError> {
        for (i, it) in value.items.iter().enumerate() {
            let raw = matches!(it, LogItem::Var(_)) && Self::sign_masked(&value.items, i);
            self.log_item(it, raw)?;
        }
        let v = self.pop();
        self.store_func_value(v);
        Ok(())
    }

    fn oct_of(v: Val) -> Option<OctWord> {
        match v.loc {
            Loc::Const(a, b) => Some(if v.flt {
                OctWord::Long(a, b)
            } else {
                OctWord::Short(a)
            }),
            _ => None,
        }
    }

    fn oct_val(w: OctWord) -> Val {
        match w {
            OctWord::Short(a) => Val::int_const(a),
            OctWord::Long(a, b) => Val {
                loc: Loc::Const(a, b),
                flt: true,
            },
        }
    }

    /// Czy bit znaku zmiennej `items[i]` zniknie w iloczynie ze stałą krótką: po zmiennej idą
    /// obroty o stałe, stała krótka i `◊` (albo stała stoi przed zmienną). Wtedy −0 i +0 dają ten
    /// sam wynik i `+ 0` jest zbędne.
    fn sign_masked(items: &[LogItem], i: usize) -> bool {
        let mut sign = OctWord::Short(0x80_0000);
        let mut j = i + 1;
        while let Some(LogItem::ShiftConst(n)) = items.get(j) {
            sign = log_shift(sign, *n);
            j += 1;
        }
        let mask = match (items.get(j), items.get(j + 1)) {
            (Some(LogItem::Const(OctWord::Short(c))), Some(LogItem::And)) => Some(*c),
            _ => match (j == i + 1, i.checked_sub(1).and_then(|k| items.get(k))) {
                (true, Some(LogItem::Const(OctWord::Short(c))))
                    if items.get(j) == Some(&LogItem::And) =>
                {
                    Some(*c)
                }
                _ => None,
            },
        };
        match (mask, sign) {
            (Some(c), OctWord::Short(b)) => c & b == 0,
            _ => false,
        }
    }

    fn log_item(&mut self, it: &LogItem, raw: bool) -> Result<(), RunError> {
        match it {
            LogItem::Const(w) => self.stack.push(Self::oct_val(*w)),
            LogItem::Var(n) => {
                let (o, flt) = self.logic_var(n)?;
                let v = Val {
                    loc: Loc::Mem(o),
                    flt,
                };
                if flt {
                    self.stack.push(v);
                } else {
                    // Bity zmiennej całkowitej: −0 z arytmetyki maszyny (`ODA`, `MNM`, negacja)
                    // jako +0, jak w interpreterze (`+ 0`, bez nadmiaru) [ROZK §1.3].
                    self.load_acc(v);
                    if !raw {
                        let z = self.constant(0);
                        self.out.ins("DOA", z);
                    }
                    self.stack.push(Val::int(Loc::Acc));
                }
            }
            LogItem::ShiftConst(n) => {
                let v = self.pop();
                let r = self.log_rotate_const(v, *n);
                self.stack.push(r);
            }
            LogItem::ShiftVar { name, neg } => {
                let Some((slot, int)) = self.view.simple_var(name) else {
                    return Err(unsupported(self.line, "przesunięcie o element bloku"));
                };
                let v = self.pop();
                if !int {
                    self.release(v);
                    self.raise(
                        Some(38),
                        "błąd translacji 38: ułamkowa liczba przesunięć (G 148)",
                    );
                    self.stack.push(v);
                    return Ok(());
                }
                let n = self.slot_op(slot);
                let r = self.log_rotate_var(v, n, *neg);
                self.stack.push(r);
            }
            LogItem::Not => {
                let v = self.pop();
                let r = self.log_not(v);
                self.stack.push(r);
            }
            LogItem::And | LogItem::Or => {
                let r = self.pop();
                let l = self.pop();
                let v = self.log_bin(matches!(it, LogItem::And), l, r);
                self.stack.push(v);
            }
        }
        Ok(())
    }

    /// Obrót o stałą liczbę bitów (dodatnia: w lewo) [G 148].
    fn log_rotate_const(&mut self, v: Val, n: i64) -> Val {
        if let Some(w) = Self::oct_of(v) {
            return Self::oct_val(log_shift(w, n));
        }
        let bits = if v.flt { 48 } else { 24 };
        let k = n.rem_euclid(bits) as u32;
        if k == 0 {
            return v;
        }
        if v.flt {
            self.load_am(v);
            self.out.ins("LCD", Operand::new(Sym::Abs(k)));
        } else {
            self.load_acc(v);
            self.out.ins("LCA", Operand::new(Sym::Abs(k)));
        }
        Val { loc: Loc::Acc, ..v }
    }

    /// Obrót o wartość zmiennej całkowitej `n`: liczba do B, `LCA 0 +` / `PCA 0 +` (kierunek
    /// z znaku B); |n| poza zakresem rozkazu (> 23 dla A, > 47 dla AM) robi usługa `Obrot`.
    fn log_rotate_var(&mut self, v: Val, n: Operand, neg: bool) -> Val {
        let long = v.flt;
        if long {
            self.load_am(v);
        } else {
            self.load_acc(v);
        }
        let (left, right) = if long { ("LCD", "PCD") } else { ("LCA", "PCA") };
        let (pos_op, neg_op) = if neg { (right, left) } else { (left, right) };
        let negl = self.fresh_label("LN");
        let slow = self.fresh_label("LS");
        let done = self.fresh_label("LD");
        self.out.ins("UMB", n);
        self.out
            .ins("PEB", Operand::new(Sym::Abs(if long { 47 } else { 23 })));
        self.out.ins("SKO", Sym::Label(slow));
        self.out.ins("PPB", Operand::new(Sym::Abs(0)));
        self.out.ins("SKO", Sym::Label(negl));
        self.out
            .ins_mod(pos_op, Operand::new(Sym::Abs(0)), true, false);
        self.out.ins("SKO", Sym::Label(done));
        self.out.place(negl);
        self.out.ins("NZB", Operand::new(Sym::Abs(0)));
        self.out
            .ins_mod(neg_op, Operand::new(Sym::Abs(0)), true, false);
        self.out.ins("SKO", Sym::Label(done));
        self.out.place(slow);
        let desc = u32::from(long) | u32::from(neg) << 1;
        self.out
            .call(Service::Obrot, &[Param::Imm(desc), Param::Addr(n)]);
        self.out.place(done);
        Val { loc: Loc::Acc, ..v }
    }

    /// Negacja [G 146]: `XOR` z samymi jedynkami (każde słowo).
    fn log_not(&mut self, v: Val) -> Val {
        if let Some(w) = Self::oct_of(v) {
            return Self::oct_val(log_not(w));
        }
        let mask = self.constant(W24);
        if v.flt {
            self.load_am(v);
            self.out.ins("OSL", mask);
            self.out.ins("ZAM", Operand::new(Sym::Abs(0)));
            self.out.ins("OSL", mask);
            self.out.ins("ZAM", Operand::new(Sym::Abs(0)));
        } else {
            self.load_acc(v);
            self.out.ins("OSL", mask);
        }
        Val { loc: Loc::Acc, ..v }
    }

    /// Iloczyn (`MNL`) albo suma logiczna (`DOL`); krótkie z długim daje długie (młodsze słowo
    /// krótkiego to zero) [G 146].
    fn log_bin(&mut self, and: bool, l: Val, r: Val) -> Val {
        if let (Some(a), Some(b)) = (Self::oct_of(l), Self::oct_of(r)) {
            return Self::oct_val(log_and_or(and, a, b));
        }
        let op = if and { "MNL" } else { "DOL" };
        match (l.flt, r.flt) {
            (false, false) => {
                // Przemienne: wartość już w A zostaje, druga idzie z pamięci.
                let (a, b) = if r.is_acc() { (r, l) } else { (l, r) };
                self.load_acc(a);
                let m = self.addr(b);
                self.out.ins(op, m);
                self.release(b);
                Val::int(Loc::Acc)
            }
            (true, true) => {
                let (a, b) = if r.is_acc() { (r, l) } else { (l, r) };
                // `b` w pamięci: jeśli leży w AM, a `a` nie, została zamieniona wyżej.
                self.load_am(a);
                let m = self.addr(b);
                self.out.ins(op, m);
                self.out.ins("ZAM", Operand::new(Sym::Abs(0)));
                self.out.ins(op, m.plus(1));
                self.out.ins("ZAM", Operand::new(Sym::Abs(0)));
                self.release(b);
                Val::flt(Loc::Acc)
            }
            _ => {
                // Jedno długie (L) i jedno krótkie (S): S w pamięci, L w AM.
                let (long, short) = if l.flt { (l, r) } else { (r, l) };
                let short = self.in_memory(short);
                self.load_am(long);
                let m = self.addr(short);
                self.out.ins(op, m);
                if and {
                    // Młodsze słowo iloczynu z (S, 0) to zero.
                    let z = self.constant(0);
                    self.out.ins("ZAM", Operand::new(Sym::Abs(0)));
                    self.out.ins("MNL", z);
                    self.out.ins("ZAM", Operand::new(Sym::Abs(0)));
                }
                self.release(short);
                Val::flt(Loc::Acc)
            }
        }
    }

    /// Zapis wyniku: cel całkowity bierze starsze słowo, ułamkowy dwa słowa (krótki wynik to
    /// `(a, 0)`) [G 146].
    fn log_store(&mut self, tgt: Operand, tflt: bool, v: Val) {
        if let Some(w) = Self::oct_of(v) {
            let (hi, lo) = match w {
                OctWord::Short(a) => (a, 0),
                OctWord::Long(a, b) => (a, b),
            };
            let k = self.constant(hi);
            self.out.ins("UMA", k);
            self.out.ins("PZA", tgt);
            if tflt {
                let k = self.constant(lo);
                self.out.ins("UMA", k);
                self.out.ins("PZA", tgt.plus(1));
            }
            return;
        }
        match (tflt, v.flt) {
            (false, _) => {
                // Starsze słowo: A (krótki, długi w AM) albo pierwsze słowo w pamięci.
                self.load_acc(Val { flt: false, ..v });
                self.out.ins("PZA", tgt);
            }
            (true, true) => {
                self.load_am(v);
                self.out.ins("PAM", tgt);
            }
            (true, false) => {
                self.load_acc(v);
                self.out.ins("PZA", tgt);
                let z = self.constant(0);
                self.out.ins("UMA", z);
                self.out.ins("PZA", tgt.plus(1));
            }
        }
    }
}
