//! Wspólne zaczepy rozdziału (docs/kompilator.md §16): wywołania błędów i kontrole po wywołaniu
//! podprogramu, które zamiast kodu w każdym miejscu mają jeden kawałek kodu na rozdział.
//!
//! Zaczep zaczyna się słowem śladu: miejsce użycia robi `SSL Z` (jedno słowo), więc ULR miejsca
//! użycia trafia do słowa `Z`. Błąd z zaczepu idzie przez usługę [`Service::BladSlad`], która
//! bierze wiersz z adresu w słowie śladu, a nie z adresu samego zaczepu, więc komunikat i wiersz
//! są te same co przy wywołaniu błędu w miejscu. Kontrola, która przechodzi, wraca `WRO Z`
//! (A, M i N bez zmian: `SSL` zapisuje N w ULR, a `WRO` je odtwarza).
//!
//! ```text
//! EZ)   0                 błąd: SSL EZ w miejscu błędu
//!       SSL RT_BladSlad
//!       indeks, SKO EZ
//!
//! KW)   0                 wartość funkcji: SSL KW po powrocie z podprogramu
//!       UMB znacznik
//!       POB rodzaj
//!       SKO KW1
//!       SKO KW1
//!       WRO KW            znacznik = rodzaj: powrót
//! KW1)  UMA znacznik
//!       SZA KW2
//!       SSL RT_BladSlad   zły rodzaj
//!       indeks, SKO KW
//! KW2)  SSL RT_BladSlad   brak wartości
//!       indeks, SKO KW
//!
//! KU)   0                 wynik prosty: SSL KU po powrocie z podprogramu
//!       UMA znacznik
//!       SZA KU1
//!       WRO KU
//! KU1)  SSL RT_BladSlad
//!       indeks, SKO KU
//! ```
//!
//! Wiersz miejsca użycia to wiersz z tablicy wierszy obrazu, więc zaczep jest używany tylko wtedy,
//! gdy ostatni znacznik wiersza w programie to wiersz bieżącego zdania (inaczej zostaje
//! wywołanie błędu w miejscu). Wywołania błędów, do których skacze się z kodu (`SZA ERRn`), mają
//! przed sobą własny znacznik wiersza i wołają zaczep jednym słowem.

use super::*;
use crate::compile::asm::Item as AsmItem;
use crate::hcode::HCode;

/// Opis błędu bez wiersza: klucz zaczepu.
type ErrKey = (String, Option<HCode>, Option<u32>);

/// Znacznik wartości funkcji: operand i czy adresowany z B (`E'` ramki wołanego w B).
pub(super) type FlagRef = (Operand, bool);

/// Rozwinięcie użycia zaczepu z powrotem w miejscu (`emit_hooks`).
enum Inline {
    Error(u32),
    Result(Operand, ErrKey),
    Value(FlagRef, u32, ErrKey, ErrKey),
}

/// Zaczepy bieżącego rozdziału.
#[derive(Default)]
pub(super) struct Hooks {
    /// Błędy: opis → etykieta zaczepu i indeks błędu.
    errors: Vec<(ErrKey, LabelId, u32)>,
    /// Wartość funkcji: (znacznik, rodzaj, błąd braku, błąd rodzaju) → etykieta.
    values: Vec<(FlagRef, u32, ErrKey, ErrKey, LabelId)>,
    /// Wynik prosty: (znacznik, błąd) → etykieta.
    results: Vec<(Operand, ErrKey, LabelId)>,
}

impl Gen<'_> {
    /// Czy wiersz miejsca użycia zaczepu (adres następnego słowa kodu) to wiersz bieżącego zdania.
    fn hook_line_ok(&self) -> bool {
        self.line != 0 && self.out.line_now() == Some(self.line)
    }

    /// Nowy opis błędu wykonania (wiersz 0: wiersz rozkazu wywołania albo słowa śladu zaczepu);
    /// zwraca indeks w [`Program::errors`](crate::compile::Program).
    pub(super) fn push_error(&mut self, key: &ErrKey, line: u32) -> u32 {
        let idx = self.out.errors.len() as u32;
        self.out.errors.push(RtError {
            message: key.0.clone(),
            code: key.1,
            translator: key.2,
            line,
        });
        idx
    }

    /// Etykieta wywołania błędu na końcu jednostki, do którego skacze kod (`SZA ERRn`);
    /// `line` to wiersz błędu (0: wiersz rozkazu wywołania). Liczy się do `raised`, jak każde
    /// wywołanie błędu.
    pub(super) fn stub_label(&mut self, translator: Option<u32>, msg: &str, line: u32) -> LabelId {
        self.raised += 1;
        self.seq += 1;
        let l = self.out.new_label(format!("ERR{}", self.seq), false);
        self.stubs.push((
            l,
            RtError {
                message: msg.to_string(),
                code: None,
                translator,
                line,
            },
        ));
        l
    }

    /// Etykieta zaczepu błędu o danym opisie (jeden na rozdział).
    fn error_hook(&mut self, key: ErrKey) -> LabelId {
        if let Some(&(_, l, _)) = self.hooks.errors.iter().find(|(k, _, _)| *k == key) {
            return l;
        }
        let idx = self.push_error(&key, 0);
        self.seq += 1;
        let l = self.out.new_label(format!("EZ{}", self.seq), false);
        self.out.mark_no_return(l);
        self.hooks.errors.push((key, l, idx));
        l
    }

    /// Wywołanie błędu wykonania w tym miejscu: `SSL EZ` (zaczep rozdziału), a gdy wiersza nie da
    /// się odtworzyć z adresu, `SSL RT_Blad` z indeksem.
    pub(super) fn raise(&mut self, translator: Option<u32>, msg: &str) {
        self.raised += 1;
        if self.hook_line_ok() {
            let l = self.error_hook((msg.to_string(), None, translator));
            self.out.ins("SSL", Sym::Label(l));
            return;
        }
        let idx = self.push_error(&(msg.to_string(), None, translator), self.line);
        self.out.call(Service::Blad, &[Param::Imm(idx)]);
    }

    /// Wywołania błędów na końcu jednostki (skaczą do nich zdania): z wierszem błędu jako
    /// znacznikiem i zaczepem (jedno słowo), a bez wiersza jak dotąd.
    pub(super) fn emit_stubs(&mut self) {
        let stubs = std::mem::take(&mut self.stubs);
        let restore = self.out.line_now();
        let mut marked = false;
        for (l, e) in stubs {
            if e.line != 0 && restore.is_some() {
                self.out.line(e.line);
                marked = true;
                let h = self.error_hook((e.message, e.code, e.translator));
                self.out.place(l);
                self.out.ins("SSL", Sym::Label(h));
            } else {
                let idx = self.push_error(&(e.message, e.code, e.translator), e.line);
                self.out.place(l);
                self.out.call(Service::Blad, &[Param::Imm(idx)]);
            }
        }
        // Kod za wywołaniami błędów ma dalej wiersz sprzed nich (jak bez znaczników).
        if let (true, Some(n)) = (marked, restore) {
            self.out.line(n);
        }
    }

    /// Kontrola wartości funkcji po powrocie (G 207, PO 6.2): `SSL KW` albo `None`, gdy zaczepu
    /// nie da się użyć (wiersz) i wołający ma zrobić kontrolę w miejscu.
    pub(super) fn value_check_hook(
        &mut self,
        flag: FlagRef,
        kind: u32,
        noval: ErrKey,
        mism: ErrKey,
    ) -> bool {
        if !self.hook_line_ok() {
            return false;
        }
        let found = self
            .hooks
            .values
            .iter()
            .find(|(f, k, n, m, _)| *f == flag && *k == kind && *n == noval && *m == mism)
            .map(|x| x.4);
        let l = match found {
            Some(l) => l,
            None => {
                self.seq += 1;
                let l = self.out.new_label(format!("KW{}", self.seq), false);
                self.hooks.values.push((flag, kind, noval, mism, l));
                l
            }
        };
        self.out.ins("SSL", Sym::Label(l));
        true
    }

    /// Kontrola „wynik prosty otrzymał wartość” (G 194) po powrocie: `SSL KU` albo `false`.
    pub(super) fn result_check_hook(&mut self, flag: Operand, unset: ErrKey) -> bool {
        if !self.hook_line_ok() {
            return false;
        }
        let found = self
            .hooks
            .results
            .iter()
            .find(|(f, e, _)| *f == flag && *e == unset)
            .map(|x| x.2);
        let l = match found {
            Some(l) => l,
            None => {
                self.seq += 1;
                let l = self.out.new_label(format!("KU{}", self.seq), false);
                self.hooks.results.push((flag, unset, l));
                l
            }
        };
        self.out.ins("SSL", Sym::Label(l));
        true
    }

    /// Wywołanie błędu z zaczepu `trace`: usługa bierze wiersz z jego słowa śladu (zaczep albo
    /// ramka `F'` podprogramu: ULR wywołania).
    pub(super) fn hook_raise(&mut self, key: &ErrKey, trace: LabelId) {
        let idx = self.push_error(key, 0);
        self.out.call(
            Service::BladSlad,
            &[
                Param::Imm(idx),
                Param::Addr(Operand::new(Sym::Label(trace))),
            ],
        );
    }

    /// Kod zaczepów rozdziału (na jego końcu). Zaczep z małą liczbą użyć jest dłuższy niż kod
    /// w miejscu, więc takie użycia są rozwijane z powrotem (zaczep błędu: do 3 użyć; wynik
    /// prosty: do 2; wartość funkcji: 1). Rozwinięcie ma ten sam komunikat i wiersz: błąd
    /// w miejscu bierze wiersz z rozkazu `SSL RT_Blad` (znacznik wiersza miejsca użycia), a skoki
    /// do wywołań błędów na końcu rozdziału mają wiersz w opisie błędu.
    pub(super) fn emit_hooks(&mut self) {
        let hooks = std::mem::take(&mut self.hooks);
        // Użycia zaczepów w rozdziale: pozycje `SSL Z`.
        let mut uses: std::collections::HashMap<LabelId, Vec<usize>> = Default::default();
        for (i, it) in self.out.items().iter().enumerate().skip(self.chapter_item) {
            if let AsmItem::Ins {
                op: "SSL",
                arg:
                    Operand {
                        sym: Sym::Label(l),
                        offset: 0,
                    },
                ..
            } = it
            {
                uses.entry(*l).or_default().push(i);
            }
        }
        let count = |l: LabelId| uses.get(&l).map_or(0, Vec::len);
        // Rozwinięcia: (pozycja użycia, rodzaj); wykonywane od końca, żeby pozycje się nie zmieniały.
        let mut sites: Vec<(usize, Inline)> = Vec::new();
        let mut values = Vec::new();
        for (flag, kind, noval, mism, l) in hooks.values {
            if count(l) == 1 {
                sites.push((uses[&l][0], Inline::Value(flag, kind, noval, mism)));
            } else if count(l) > 1 {
                values.push((flag, kind, noval, mism, l));
            }
        }
        let mut results = Vec::new();
        for (flag, unset, l) in hooks.results {
            if count(l) <= 2 {
                for &i in uses.get(&l).into_iter().flatten() {
                    sites.push((i, Inline::Result(flag, unset.clone())));
                }
            } else {
                results.push((flag, unset, l));
            }
        }
        let mut errors = Vec::new();
        for (key, l, idx) in hooks.errors {
            if count(l) <= 3 {
                for &i in uses.get(&l).into_iter().flatten() {
                    sites.push((i, Inline::Error(idx)));
                }
            } else {
                errors.push((key, l, idx));
            }
        }
        sites.sort_by_key(|s| std::cmp::Reverse(s.0));
        for (i, how) in sites {
            self.inline_hook(i, how);
        }
        for (flag, kind, noval, mism, l) in values {
            let k = self.constant(kind);
            let (bad, none) = (self.fresh_label("KW"), self.fresh_label("KW"));
            self.out.place(l);
            self.out.push(AsmItem::Word(0));
            self.out.ins_mod("UMB", flag.0, flag.1, false);
            self.out.ins("POB", k);
            self.out.ins("SKO", Sym::Label(bad));
            self.out.ins("SKO", Sym::Label(bad));
            self.out.ins("WRO", Sym::Label(l));
            self.out.place(bad);
            if flag.1 {
                self.out.ins("ZBA", Sym::Abs(0));
            } else {
                self.out.ins("UMA", flag.0);
            }
            self.out.ins("SZA", Sym::Label(none));
            self.hook_raise(&mism, l);
            self.out.place(none);
            self.hook_raise(&noval, l);
        }
        for (flag, unset, l) in results {
            let bad = self.fresh_label("KU");
            self.out.place(l);
            self.out.push(AsmItem::Word(0));
            self.out.ins("UMA", flag);
            self.out.ins("SZA", Sym::Label(bad));
            self.out.ins("WRO", Sym::Label(l));
            self.out.place(bad);
            self.hook_raise(&unset, l);
        }
        for (_, l, idx) in errors {
            self.out.place(l);
            self.out.push(AsmItem::Word(0));
            self.out.call(
                Service::BladSlad,
                &[Param::Imm(idx), Param::Addr(Operand::new(Sym::Label(l)))],
            );
        }
    }

    /// Rozwinięcie użycia zaczepu na pozycji `i`: kod w miejscu (zamiast `SSL Z`) i wywołania
    /// błędów na końcu rozdziału.
    fn inline_hook(&mut self, i: usize, how: Inline) {
        let ins = |op: &'static str, arg: Operand| AsmItem::Ins {
            op,
            arg,
            b: false,
            p: false,
        };
        let label = |l: LabelId| Operand::new(Sym::Label(l));
        match how {
            Inline::Error(idx) => {
                // Opis bez wiersza: wiersz rozkazu `SSL RT_Blad` to wiersz miejsca użycia.
                let with = vec![
                    ins("SSL", Operand::new(Sym::Rt(Service::Blad))),
                    AsmItem::Word(idx),
                ];
                self.out.splice(i, with);
            }
            Inline::Result(flag, unset) => {
                let line = self.out.line_before(i);
                let stub = self.fresh_label("ERR");
                self.out
                    .splice(i, vec![ins("UMA", flag), ins("SZA", label(stub))]);
                let idx = self.push_error(&unset, line);
                self.out.place(stub);
                self.out.call(Service::Blad, &[Param::Imm(idx)]);
            }
            Inline::Value(flag, kind, noval, mism) => {
                let line = self.out.line_before(i);
                let k = self.constant(kind);
                let (bad, none) = (self.fresh_label("RV"), self.fresh_label("ERR"));
                self.out.splice(
                    i,
                    vec![
                        AsmItem::Ins {
                            op: "UMB",
                            arg: flag.0,
                            b: flag.1,
                            p: false,
                        },
                        ins("POB", k),
                        ins("SKO", label(bad)),
                        ins("SKO", label(bad)),
                    ],
                );
                let (im, inv) = (self.push_error(&mism, line), self.push_error(&noval, line));
                self.out.place(bad);
                if flag.1 {
                    self.out.ins("ZBA", Sym::Abs(0));
                } else {
                    self.out.ins("UMA", flag.0);
                }
                self.out.ins("SZA", Sym::Label(none));
                self.out.call(Service::Blad, &[Param::Imm(im)]);
                self.out.place(none);
                self.out.call(Service::Blad, &[Param::Imm(inv)]);
            }
        }
    }
}
