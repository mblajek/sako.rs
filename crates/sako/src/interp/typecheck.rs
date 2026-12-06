//! Kontrola typów i składni wyrażeń przed wykonaniem (błędy translacji), `check_all`/`check_range`.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Ty {
    Int,
    Frac,
}

/// Funkcje języka podstawiane do podprogramów tylko przez wartość, nie przez nazwę [G 302–312].
pub(super) fn is_value_only_function(name: &str) -> bool {
    let k: String = name.chars().take(3).collect::<String>().to_uppercase();
    matches!(
        k.as_str(),
        "MAX"
            | "MIN"
            | "MOD"
            | "DIV"
            | "SGN"
            | "ABS"
            | "ENT"
            | "SUM"
            | "ILN"
            | "CHR"
            | "BTM"
            | "ADR"
            | "ELM"
            | "ODL"
    )
}

impl<'p> Interp<'p> {
    pub(super) fn is_int_name(&self, n: &Name) -> bool {
        self.ctx.declared.contains(&key4(n))
    }

    /// Typ wyrażenia (`None` = nieznany) z kontrolą typów argumentów funkcji standardowych
    /// [04 §4.2, §9.4; G 379: błędy translacji 23 i 30]. `/` i funkcje elementarne dają
    /// ułamkowe, `ENT`/`DIV`/`MOD` całkowite. Pętla po RPN ze stosem typów (bez rekurencji).
    pub(super) fn typecheck(&self, e: &Expr, line: u32) -> Result<Option<Ty>, RunError> {
        let mut st: Vec<Option<Ty>> = Vec::new();
        for it in &e.items {
            match it {
                Item::Num(n) => st.push(Some(if n.kind == NumKind::Int {
                    Ty::Int
                } else {
                    Ty::Frac
                })),
                Item::Var(n) => st.push(Some(self.name_ty(n))),
                Item::Index { name, argc } if self.ctx.blocks.contains_key(&key4(name)) => {
                    self.check_indices(name, &mut st, *argc, line)?;
                    st.push(Some(self.name_ty(name)));
                }
                // Wywołanie funkcji definiowanej: rodzaje i typy argumentów [G 181, 186–188].
                Item::Index { name, argc } => {
                    let at = st.len().saturating_sub(*argc);
                    let tys = st.split_off(at);
                    self.check_call(name, &vec![ArgSpec::Expr; *argc], &tys, line)?;
                    st.push(Some(self.call_ty(name)));
                }
                Item::UserCall { name, args } => {
                    let n = args.iter().filter(|a| matches!(a, ArgSpec::Expr)).count();
                    let at = st.len().saturating_sub(n);
                    let tys = st.split_off(at);
                    self.check_call(name, args, &tys, line)?;
                    st.push(Some(self.call_ty(name)));
                }
                // Nazwa zadeklarowanego bloku to element, nie funkcja [04 §9.1, review-M1 N6].
                Item::Call { func, argc } if self.ctx.blocks.contains_key(&key4(func)) => {
                    self.check_indices(func, &mut st, *argc, line)?;
                    st.push(Some(self.name_ty(func)));
                }
                Item::Call { func, argc } => {
                    let at = st.len().saturating_sub(*argc);
                    let args: Vec<Option<Ty>> = st.split_off(at);
                    let key = func.key3().to_uppercase();
                    let bad = |code: u8, what: &str| {
                        program_error(
                            line,
                            None,
                            format!("błąd translacji {code}: {what} (funkcja {key})"),
                        )
                    };
                    st.push(match key.as_str() {
                        "DIV" | "MOD" => {
                            if args.contains(&Some(Ty::Frac)) {
                                return Err(bad(
                                    30,
                                    "typ wyrażenia jest ułamkowy, a powinien być całkowity",
                                ));
                            }
                            Some(Ty::Int)
                        }
                        "ENT" => {
                            if args.contains(&Some(Ty::Int)) {
                                return Err(bad(
                                    23,
                                    "argument jest całkowity, a powinien być ułamkowy",
                                ));
                            }
                            Some(Ty::Int)
                        }
                        "ABS" | "SGN" => args.first().copied().flatten(),
                        // Całkowite tylko, gdy wszystkie argumenty całkowite [04 §4.2].
                        "MAX" | "MIN" => {
                            if args.iter().all(|a| *a == Some(Ty::Int)) {
                                Some(Ty::Int)
                            } else if args.contains(&Some(Ty::Frac)) {
                                Some(Ty::Frac)
                            } else {
                                None
                            }
                        }
                        "SIN" | "COS" | "TG" | "ASN" | "ACS" | "ATG" | "ARC" | "PWK" | "PWS"
                        | "LN" | "EXP" => Some(Ty::Frac),
                        "CHR" | "BTM" => Some(Ty::Int),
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
        Ok(st.pop().flatten())
    }

    /// Kontrola statyczna wywołania `n (a1,…)`: nazwa musi być podprogramem rozdziału, funkcją
    /// formalną lub funkcją języka (błąd 98), a rodzaje i typy argumentów zgodne z nagłówkiem
    /// [G 181–188]. Brak numeru w G dla niezgodności: używamy 20 (błędna składnia), a dla typów
    /// 30 i 23 jak przy funkcjach języka.
    pub(super) fn check_call(
        &self,
        name: &Name,
        specs: &[ArgSpec],
        tys: &[Option<Ty>],
        line: u32,
    ) -> Result<(), RunError> {
        let k3 = name.key3().to_uppercase();
        for s in specs {
            match s {
                ArgSpec::Block(b) if !self.ctx.blocks.contains_key(&key4(b)) => {
                    return Err(program_error(
                        line,
                        None,
                        format!("błąd translacji 98: brak deklaracji BLOK {b}"),
                    ));
                }
                // Funkcje języka podstawiane tylko przez wartość [G 188, 302–312].
                ArgSpec::Func(f) if is_value_only_function(&f.text) => {
                    return Err(program_error(
                        line,
                        None,
                        format!(
                            "błąd translacji 20: funkcji języka {f} nie wolno podstawiać przez nazwę [G 188]"
                        ),
                    ));
                }
                ArgSpec::Func(f) if !self.known_func(f) => {
                    return Err(program_error(
                        line,
                        None,
                        format!("błąd translacji 98: brak deklaracji PODPROGRAM {f}"),
                    ));
                }
                _ => {}
            }
        }
        if self.ctx.formal_funcs.contains(&k3) {
            return Ok(());
        }
        let ch = &self.chapters[self.cur_ch];
        let Some(&u) = ch.by_name.get(&k3) else {
            return if is_standard_function(&name.text) {
                Ok(())
            } else {
                Err(program_error(
                    line,
                    None,
                    format!("błąd translacji 98: brak deklaracji BLOK lub PODPROGRAM {name}"),
                ))
            };
        };
        let unit = &ch.units[u];
        let nargs = unit.args.len();
        let bad = |code: u32, msg: String| {
            program_error(line, None, format!("błąd translacji {code}: {msg}"))
        };
        // Kropki na końcu nie podstawiają niczego (`F(.)` dla funkcji bez argumentów) [G 183, 187].
        let used = specs
            .iter()
            .rposition(|s| !matches!(s, ArgSpec::Empty))
            .map_or(0, |p| p + 1);
        if used > nargs + unit.results.len() {
            return Err(bad(
                20,
                format!("zbyt dużo argumentów wywołania {name} [G 186]"),
            ));
        }
        let mut tys = tys.iter();
        for (pos, spec) in specs.iter().enumerate().take(used) {
            let formal = if pos < nargs {
                &unit.args[pos]
            } else {
                &unit.results[pos - nargs]
            };
            let ty = if matches!(spec, ArgSpec::Expr) {
                tys.next().copied().flatten()
            } else {
                None
            };
            let ok = match (spec, formal.kind) {
                (ArgSpec::Empty, _) => true,
                (ArgSpec::Expr, FormalKind::Var) | (ArgSpec::Func(_), FormalKind::Func) => {
                    pos < nargs
                }
                (ArgSpec::Block(_), FormalKind::Block) => true,
                _ => false,
            };
            if !ok {
                return Err(bad(
                    20,
                    format!(
                        "niezgodność rodzajów argumentów w wywołaniu {name}, pozycja {} [G 181, 186]",
                        pos + 1
                    ),
                ));
            }
            let fk = key4(&formal.name);
            if let (Some(t), FormalKind::Var) = (ty, formal.kind) {
                let want = if unit.proto.declared.contains(&fk) {
                    Ty::Int
                } else {
                    Ty::Frac
                };
                if t != want {
                    return Err(bad(
                        if want == Ty::Int { 30 } else { 23 },
                        format!(
                            "niezgodność typów argumentu {} wywołania {name} [G 181, PO 6.2]",
                            formal.name
                        ),
                    ));
                }
            }
            if let (ArgSpec::Block(b), FormalKind::Block) = (spec, formal.kind) {
                let actual_int = self.ctx.blocks[&key4(b)].int;
                if unit.proto.declared.contains(&fk) != actual_int {
                    return Err(bad(
                        20,
                        format!("niezgodność typów bloków {b} i {} [G 181]", formal.name),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Czy nazwa oznacza funkcję formalną, podprogram rozdziału albo funkcję języka.
    pub(super) fn known_func(&self, n: &Name) -> bool {
        let k3 = n.key3().to_uppercase();
        self.ctx.formal_funcs.contains(&k3)
            || self.chapters[self.cur_ch].by_name.contains_key(&k3)
            || is_standard_function(&n.text)
    }

    /// Formuła operacyjna: lista wyników zgodna z nagłówkiem [G 183, 186].
    pub(super) fn check_formula(
        &self,
        results: &[Formal],
        call: &Expr,
        line: u32,
    ) -> Result<(), RunError> {
        let name = match call.items.last() {
            Some(
                Item::UserCall { name, .. }
                | Item::Index { name, .. }
                | Item::Call { func: name, .. }
                | Item::Var(name),
            ) => name,
            _ => return Ok(()),
        };
        let ch = &self.chapters[self.cur_ch];
        let Some(&u) = ch.by_name.get(&name.key3().to_uppercase()) else {
            return Ok(());
        };
        let formal = &ch.units[u].results;
        let bad = |msg: String| program_error(line, None, format!("błąd translacji 20: {msg}"));
        if !results.is_empty() && results.len() != formal.len() {
            return Err(bad(format!(
                "lista wyników formuły ({}) różna od listy wyników podprogramu {name} ({}) [G 183]",
                results.len(),
                formal.len()
            )));
        }
        for (r, f) in results.iter().zip(formal) {
            if r.kind != f.kind {
                return Err(bad(format!(
                    "niezgodność rodzajów wyniku {} [G 183, 186]",
                    r.name
                )));
            }
            if r.kind == FormalKind::Block && !self.ctx.blocks.contains_key(&key4(&r.name)) {
                return Err(program_error(
                    line,
                    None,
                    format!("błąd translacji 98: brak deklaracji BLOK {}", r.name),
                ));
            }
        }
        Ok(())
    }

    /// Zdejmuje typy indeksów elementu bloku; ułamkowy indeks to błąd translacji 30 [G 38, 379].
    pub(super) fn check_indices(
        &self,
        name: &Name,
        st: &mut Vec<Option<Ty>>,
        argc: usize,
        line: u32,
    ) -> Result<(), RunError> {
        let at = st.len().saturating_sub(argc);
        let args = st.split_off(at);
        if self.ctx.blocks.contains_key(&key4(name)) && args.contains(&Some(Ty::Frac)) {
            return Err(program_error(
                line,
                None,
                format!("błąd translacji 30: indeks ułamkowy w {name}"),
            ));
        }
        Ok(())
    }

    pub(super) fn name_ty(&self, n: &Name) -> Ty {
        if self.is_int_name(n) {
            Ty::Int
        } else {
            Ty::Frac
        }
    }

    pub(super) fn need_int(&self, e: &Expr, line: u32, what: &str) -> Result<(), RunError> {
        if self.typecheck(e, line)? == Some(Ty::Frac) {
            return Err(program_error(
                line,
                None,
                format!("{what} musi być całkowite, a jest ułamkowe: {e}"),
            ));
        }
        Ok(())
    }

    /// Zmienna indeksowana wymaga zadeklarowanego bloku: błąd translacji 33 [G 380].
    pub(super) fn need_block(&self, n: &Name, line: u32) -> Result<(), RunError> {
        if self.ctx.blocks.contains_key(&key4(n)) {
            Ok(())
        } else {
            Err(program_error(
                line,
                None,
                format!("błąd translacji 33: niezadeklarowany BLOK lub STRUKTURA {n}"),
            ))
        }
    }

    pub(super) fn check_target(&self, t: &Target, line: u32) -> Result<(), RunError> {
        if let Target::Label(l) = t {
            if !self.ctx.labels.contains_key(&l.key().to_uppercase()) {
                return Err(program_error(
                    line,
                    None,
                    format!("brak zdania z etykietą „{}”", l.key()),
                ));
            }
        }
        Ok(())
    }

    /// Błędy wykrywane przed uruchomieniem, osobno dla każdej jednostki każdego rozdziału.
    pub(super) fn check_all(&mut self) -> Result<(), RunError> {
        for ch in 0..self.chapters.len() {
            for u in 0..self.chapters[ch].units.len() {
                let unit = &self.chapters[ch].units[u];
                let (start, end) = (unit.start, unit.end);
                self.ctx = unit.proto.clone();
                self.cur_ch = ch;
                self.cur_unit = u;
                self.check_range(start, end)?;
            }
        }
        self.ctx = Ctx::default();
        self.cur_ch = 0;
        self.cur_unit = 0;
        Ok(())
    }

    /// Błędy wykrywane przed uruchomieniem: etykiety i typy parametrów [G 111–112, 118–121].
    pub(super) fn check_range(&self, start: usize, end: usize) -> Result<(), RunError> {
        for s in &self.prog.sentences[start..end] {
            // Zdanie warunkowe nietłumaczone nie podlega kontroli [G 221, 10 §2.3].
            if s.conditional && !self.conditional.allows(self.chapters[self.cur_ch].number) {
                continue;
            }
            let line = s.line;
            for e in stmt_exprs(&s.node) {
                self.typecheck(e, line)?;
            }
            match &s.node {
                Stmt::SkoczDo(t) => self.check_target(t, line)?,
                Stmt::Gdy { then_, else_, .. } | Stmt::GdyBylNadmiar { then_, else_ } => {
                    self.check_target(then_, line)?;
                    self.check_target(else_, line)?;
                }
                Stmt::GdyKlucz { key, then_, else_ } => {
                    self.need_int(key, line, "numer klucza w GDY KLUCZ")?;
                    self.check_target(then_, line)?;
                    self.check_target(else_, line)?;
                }
                // Wszystkie parametry jednego typu: błąd translacji 31 [G 93, 379].
                Stmt::Powtorz {
                    var,
                    start,
                    step,
                    limit,
                    ..
                } => {
                    let tys = [
                        Some(self.name_ty(var)),
                        self.typecheck(start, line)?,
                        self.typecheck(step, line)?,
                        self.typecheck(limit, line)?,
                    ];
                    let known: Vec<Ty> = tys.iter().flatten().copied().collect();
                    if known.windows(2).any(|w| w[0] != w[1]) {
                        return Err(program_error(
                            line,
                            None,
                            "błąd translacji 31: parametry POWTORZ różnych typów",
                        ));
                    }
                }
                // Zmienne kontrolujące całkowite i różne [05 §2.2, G 100–102 przykład 5].
                Stmt::AssignMulti { name, indices, .. } => {
                    self.need_block(name, line)?;
                    for m in indices {
                        if let MultiIndex::Expr(e) = m {
                            self.need_int(e, line, "indeks")?;
                        }
                    }
                    let mut seen = HashSet::new();
                    for m in indices {
                        if let MultiIndex::Control(n) = m {
                            if !self.is_int_name(n) {
                                return Err(program_error(
                                    line,
                                    None,
                                    format!("zmienna kontrolująca {n} musi być całkowita"),
                                ));
                            }
                            if !seen.insert(key4(n)) {
                                return Err(program_error(
                                    line,
                                    None,
                                    format!(
                                        "zmienna kontrolująca {n} powtórzona (G 102, przykład 5)"
                                    ),
                                ));
                            }
                        }
                    }
                }
                Stmt::Struktura { dims, names } => {
                    for d in dims {
                        self.need_int(d, line, "zakres STRUKTURA")?;
                    }
                    for n in names {
                        self.need_block(n, line)?;
                    }
                }
                // `CZYTAJ WIERSZ` / `DRUKUJ WIERSZ`: tylko bloki całkowite [G 127–128, 134–135].
                Stmt::CzytajWiersz(names) | Stmt::DrukujWiersz(names) => {
                    for n in names {
                        self.need_block(n, line)?;
                        if !self.ctx.blocks[&key4(n)].int {
                            return Err(program_error(
                                line,
                                None,
                                format!(
                                    "błąd translacji 30: blok {n} jest ułamkowy, a powinien być całkowity"
                                ),
                            ));
                        }
                    }
                }
                // Argument przesunięcia ma być całkowity [G 145, błąd translacji 38].
                Stmt::LogicAssign { value, .. } => {
                    for it in &value.items {
                        if let LogItem::ShiftVar { name, .. } = it {
                            if !self.is_int_name(name) {
                                return Err(program_error(
                                    line,
                                    None,
                                    format!(
                                        "błąd translacji 38: ułamkowa liczba przesunięć ({name})"
                                    ),
                                ));
                            }
                        }
                    }
                }
                Stmt::PiszNaBeben { addr, items } | Stmt::CzytajZBebna { addr, items } => {
                    // Adres całkowity (`J/2` to błąd) [G 152, 154, 09 §1.3].
                    self.need_int(addr, line, "adres bębnowy")?;
                    for it in items {
                        match it {
                            ReadItem::Block(n) => self.need_block(n, line)?,
                            ReadItem::Var(LValue::Elem { name, indices }) => {
                                self.need_block(name, line)?;
                                for i in indices {
                                    self.need_int(i, line, "indeks")?;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                Stmt::Sas { .. } if SAS_INSERT_IS_ERROR => {
                    return Err(unsupported(
                        line,
                        "błąd translacji: wstawka SAS nieobsługiwana (wymaga emulatora ZAM-41)",
                    ));
                }
                Stmt::ZapiszTasma { blocks, .. } | Stmt::Pobierz { blocks, .. } => {
                    for b in blocks {
                        self.need_block(b, line)?;
                    }
                }
                Stmt::Czytaj(items) | Stmt::CzytajOktalnie(items) => {
                    for it in items {
                        match it {
                            ReadItem::Block(n) => self.need_block(n, line)?,
                            ReadItem::Var(LValue::Elem { name, indices }) => {
                                self.need_block(name, line)?;
                                for i in indices {
                                    self.need_int(i, line, "indeks")?;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                Stmt::Assign {
                    target: LValue::Elem { name, indices },
                    ..
                } => {
                    self.need_block(name, line)?;
                    for i in indices {
                        self.need_int(i, line, "indeks")?;
                    }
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
                // Numer rozdziału: całkowity, stała ≤ 32000 (błąd 35) [G 212, 378–380].
                Stmt::IdzDoRozdzialu(e) => {
                    self.need_int(e, line, "numer rozdziału")?;
                    if let [Item::Num(n)] = &e.items[..] {
                        if n.text.parse::<u64>().is_ok_and(|v| v > 32000) {
                            return Err(program_error(
                                line,
                                None,
                                "błąd translacji 35: za duży parametr IDZ DO ROZDZIALU",
                            ));
                        }
                    }
                }
                // Lista wyników zgodna z nagłówkiem podprogramu [G 183, 186].
                Stmt::Operacyjna { results, call } => self.check_formula(results, call, line)?,
                Stmt::FuncValueLogic { value, .. } => {
                    for it in &value.items {
                        if let LogItem::ShiftVar { name, .. } = it {
                            if !self.is_int_name(name) {
                                return Err(program_error(
                                    line,
                                    None,
                                    format!(
                                        "błąd translacji 38: ułamkowa liczba przesunięć ({name})"
                                    ),
                                ));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    // ---------------------------------------------------------------- wartości
}
