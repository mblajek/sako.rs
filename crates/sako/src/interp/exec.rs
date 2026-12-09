//! Wykonanie programu: `run`, pętla zdań `exec_stmts`, skoki, `POWTORZ`.

use super::*;

/// Limit czasu sprawdzamy co 1024 kroki (tani zegar, a zdanie może być kosztowne).
const ABORT_CHECK_MASK: u64 = 0x3FF;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Entry {
    /// Kolejne zdanie lub `NASTEPNY`: wszystkie wskaźniki zasięgu.
    Fall,
    /// Skok na etykietę: tylko wskaźniki stojące po etykiecie [05 §6.2 p. 7, G 95].
    Jump,
    /// Powrót pętli `p` na etykietę `e1` rozwinięcia: tuż po jej `i = j`, więc inicjalizacje
    /// zasięgów wewnętrznych (późniejszych na liście) wykonują się znów [G 93, 05 §6.3].
    After(usize),
}

impl<'p> Interp<'p> {
    /// Wykonuje program: od rozdziału wskazanego `KONIEC : n`, inaczej od pierwszego w tekście
    /// [G 219]. `IDZ DO ROZDZIALU` wczytuje rozdział na nowo [G 215].
    pub fn run(
        &mut self,
        input: &mut dyn Input,
        out: &mut dyn Output,
    ) -> Result<Termination, RunError> {
        // `PROBLEM : SAKO, PROGRAM, PROGRAM` wykonuje program kilka razy, dane czytane kolejno
        // [G 228, 10 §1.1]; przerwanie błędem kończy całość.
        let mut res = self.run_once(input, out);
        for _ in 1..self.programs {
            if res.is_err() {
                break;
            }
            self.reset_for_rerun();
            res = self.run_once(input, out);
        }
        if self.postmortem {
            self.print_postmortem(&res, out);
        }
        res
    }

    /// Jedno wykonanie programu od rozdziału startowego.
    pub(super) fn run_once(
        &mut self,
        input: &mut dyn Input,
        out: &mut dyn Output,
    ) -> Result<Termination, RunError> {
        let mut io = Io { input, out };
        let rn = |n: i64, line: u32| {
            // Błąd RN: nie istnieje rozdział o tym numerze; stop, przyczyna 2 [G 389, 10 §3.2].
            program_error(
                line,
                Some(HCode::Rn),
                format!("nie istnieje rozdział o numerze {n} (przyczyna 2)"),
            )
        };
        let mut ch = match self.start_number {
            None => 0,
            Some(n) => self
                .find_chapter(i64::from(n))
                .ok_or_else(|| rn(i64::from(n), 0))?,
        };
        self.steps = 0;
        loop {
            self.enter_chapter(ch);
            let start = self.chapters[ch].units[0].start;
            match self.exec(&mut io, start)? {
                Flow::Term(t) => return Ok(t),
                Flow::Chapter(n, line) => ch = self.find_chapter(n).ok_or_else(|| rn(n, line))?,
                Flow::Return => {
                    return Err(program_error(0, None, "WROC poza podprogramem"));
                }
            }
        }
    }

    /// Zlicza krok (zdanie SAKO albo rozkaz wstawki SAS); ponad limit to błąd `StepLimit`.
    pub(super) fn count_step(&mut self, line: u32) -> Result<(), RunError> {
        if self.step_reset.as_ref().is_some_and(|f| f.replace(false)) {
            self.steps = 0;
        }
        self.steps += 1;
        if self.steps > self.max_steps {
            return Err(RunError {
                kind: ErrorKind::StepLimit,
                code: None,
                translator_code: None,
                cause: None,
                line,
                message: format!("przekroczono limit {} kroków", self.max_steps),
            });
        }
        // Limit czasu: gospodarz sprawdzany rzadko, koszt pomijalny.
        if self.steps & ABORT_CHECK_MASK == 0 {
            if let Some(check) = &self.abort {
                if let Some(message) = (check.0)() {
                    return Err(RunError {
                        kind: ErrorKind::StepLimit,
                        code: None,
                        translator_code: None,
                        cause: None,
                        line,
                        message,
                    });
                }
            }
        }
        Ok(())
    }

    /// Wykonuje zdania bieżącej jednostki od `pc` do `WROC`, `STOP`, `KONIEC` lub
    /// `IDZ DO ROZDZIALU`. Przerwanie z zagnieżdżonego wywołania (`halt`) wraca jako wynik.
    pub(super) fn exec(&mut self, io: &mut Io<'_>, pc: usize) -> Result<Flow, RunError> {
        match self.exec_stmts(io, pc) {
            Err(_) if self.halt.is_some() => Ok(self.halt.take().expect("halt")),
            r => r,
        }
    }

    pub(super) fn exec_stmts(&mut self, io: &mut Io<'_>, start: usize) -> Result<Flow, RunError> {
        let prog = self.prog;
        let unit_end = self.chapters[self.cur_ch].units[self.cur_unit].end;
        let mut pc = start;
        let mut entry = Entry::Fall;
        let mut prev = pc;
        loop {
            // Koniec jednostki: program główny kończy się na `KONIEC`/końcu tekstu, a spadanie
            // do podprogramu lub z podprogramu bez `WROC` jest błędem programisty [G 197–198, 08 §2.2].
            if pc >= unit_end {
                return self.end_of_unit(pc, start, unit_end);
            }
            self.count_step(prog.sentences[pc].line)?;
            let s = &prog.sentences[pc];
            let line = s.line;
            self.cur = pc;
            // Zdanie `'`/`?` bez `URUCHAMIANIE` nie istnieje w programie wynikowym [G 221, 239].
            // PO 4.10: jego etykiety zostają w tablicy i skok na nie trafia w pusty krok.
            let special = self.stmt_special[pc];
            if special
                && s.conditional
                && !self.conditional.allows(self.chapters[self.cur_ch].number)
            {
                pc += 1;
                continue;
            }
            // Skok do wnętrza zasięgu `POWTORZ` z zewnątrz jest „niedozwolony” [G 94 wniosek 4, G 98].
            if JUMP_INTO_LOOP_IS_ERROR && entry == Entry::Jump && !self.loop_spans[pc].is_empty() {
                self.check_jump_into_loop(pc, prev, line)?;
            }
            // Inicjalizacje zasięgów `*)` zastępują zdania `i = j` [05 §6.3, G 93].
            if special {
                self.run_inits(io, pc, entry)?;
            }
            entry = Entry::Fall;
            let mut next = pc + 1;
            match &s.node {
                Stmt::Assign { target, value } => self.exec_assign(io, target, value, line)?,
                Stmt::AssignMulti {
                    name,
                    indices,
                    value,
                } => self.assign_multi(io, name, indices, value, line)?,
                Stmt::Struktura { dims, names } => {
                    self.exec_struktura(io, pc, dims, names, line)?
                }
                // Deklaracje działają statycznie; dane `TABLICA` omijane przy wykonaniu [G 73–74].
                Stmt::Blok { .. } | Stmt::Tablica { .. } | Stmt::TablicaOktalna { .. } => {}
                Stmt::SkoczDo(t) => next = self.resolve(t, pc, &mut entry),
                Stmt::SkoczWedlug { index, targets } => {
                    let t = self.skocz_wedlug_target(io, index, targets, line)?;
                    next = self.resolve(t, pc, &mut entry);
                }
                Stmt::Gdy {
                    rel,
                    left,
                    right,
                    then_,
                    else_,
                } => {
                    let yes = self.gdy_holds(io, rel, left, right, line)?;
                    next = self.resolve(if yes { then_ } else { else_ }, pc, &mut entry);
                }
                // Bada i kasuje wskaźnik nadmiaru; tylko to zdanie go kasuje [G 104, 03 §7.1].
                Stmt::GdyBylNadmiar { then_, else_ } => {
                    let yes = self.overflow.test_and_clear();
                    next = self.resolve(if yes { then_ } else { else_ }, pc, &mut entry);
                }
                // Stan klucza w rejestrze kluczy; numer 0..23 [G 105, 05 §8].
                Stmt::GdyKlucz { key, then_, else_ } => {
                    let yes = self.gdy_key_holds(io, key, line)?;
                    next = self.resolve(if yes { then_ } else { else_ }, pc, &mut entry);
                }
                Stmt::Powtorz { .. } => {
                    if let Some(start) = self.step_loop(io, pc)? {
                        next = start;
                        entry = Entry::After(pc);
                    }
                }
                Stmt::Stop(t) => {
                    let label = match t {
                        Some(Target::Label(l)) => Some(l.text.clone()),
                        Some(Target::Next) => Some("NASTEPNY".to_string()),
                        None => None,
                    };
                    return Ok(Flow::Term(Termination::Stop(label)));
                }
                Stmt::Koniec(_) => {
                    if KONIEC_WITHOUT_STOP_IS_ERROR {
                        return Err(program_error(line, None, "KONIEC bez STOP (PO 3.1)"));
                    }
                    return Ok(Flow::Term(Termination::Koniec));
                }
                Stmt::Calkowite(_) => {}
                Stmt::Drukuj { params, items } => self.exec_drukuj(io, params, items, line)?,
                Stmt::Tekst { lines } => {
                    for l in lines {
                        io.out.put_str(trim_insignificant(&l.text));
                    }
                }
                Stmt::TekstWierszy { lines, .. } => put_lines_verbatim(&mut *io.out, lines),
                Stmt::Linia(arg) => {
                    let n = self.count_arg(io, arg.as_ref(), line)?;
                    if n == 0 {
                        io.out.put_str("\r"); // LINIA 0 = CR bez NL [G 120]
                    } else {
                        io.out.put_str(&"\n".repeat(n));
                    }
                }
                Stmt::Spacja(arg) => {
                    let n = self.count_arg(io, arg.as_ref(), line)?;
                    io.out.put_str(&" ".repeat(n));
                }
                Stmt::Strona => io.out.put_str("\x0c"),
                Stmt::PiszNaBeben { addr, items } => {
                    self.exec_pisz_na_beben(io, addr, items, line)?
                }
                Stmt::CzytajZBebna { addr, items } => {
                    self.exec_czytaj_z_bebna(io, addr, items, line)?
                }
                Stmt::Czytaj(items) => self.exec_czytaj(io, items, line, false)?,
                Stmt::CzytajOktalnie(items) => self.exec_czytaj(io, items, line, true)?,
                Stmt::DrukujOktalnie(items) => self.exec_drukuj_oktalnie(io, items, line)?,
                Stmt::CzytajWiersz(names) => {
                    for n in names {
                        self.read_line_block(&mut *io.input, n, line)?;
                    }
                }
                Stmt::DrukujWiersz(names) => {
                    for n in names {
                        let text = self.print_line_block(n, line)?;
                        io.out.put_str(&text);
                    }
                }
                Stmt::LogicAssign { target, value } => {
                    let table = Rc::clone(&self.code);
                    if let Some(lc) = &table.logic[pc] {
                        let w = self.eval_logic_code(lc, &table, line)?;
                        if let Some(t) = &lc.target {
                            self.assign_logic_code(t, &table, w, line)?;
                        }
                    } else {
                        let w = self.eval_logic(value, line)?;
                        self.assign_logic(target, w, line)?;
                    }
                }
                Stmt::Wroc => return Ok(Flow::Return),
                Stmt::KoniecRozdzialu => {}
                Stmt::IdzDoRozdzialu(e) => {
                    let n = self.eval_int(io, e, line, "numer rozdziału")?.to_i32();
                    return Ok(Flow::Chapter(i64::from(n), line));
                }
                Stmt::Operacyjna { results, call } => self.exec_formula(io, results, call, line)?,
                Stmt::Podstaw { call } => self.exec_podstaw(io, call, line)?,
                // Wartość funkcji bez zamiany typów [G 207].
                Stmt::FuncValue { value, .. } => {
                    let v = self.eval(io, value, line)?;
                    self.ret = Some(v);
                }
                Stmt::FuncValueLogic { value, .. } => {
                    let w = match &self.code.logic[pc] {
                        Some(lc) => {
                            let table = Rc::clone(&self.code);
                            self.eval_logic_code(lc, &table, line)?
                        }
                        None => self.eval_logic(value, line)?,
                    };
                    let v = match w {
                        octal::OctWord::Short(a) => Value::Int(Int24::from_word(a)),
                        octal::OctWord::Long(a, b) => Value::Flt(Flt48::from_words(a, b)),
                    };
                    self.ret = Some(v);
                }
                // Granice jednostek wyznacza `split`; te zdania nie trafiają do ciała.
                Stmt::Podprogram { .. } | Stmt::Rozdzial(_) => {
                    return Err(program_error(
                        line,
                        None,
                        "wewnętrzny błąd: zdanie granicy jednostki w ciele",
                    ));
                }
                Stmt::Otworz { .. } => self.exec_otworz(io, &s.node, line)?,
                Stmt::ZapiszTasma {
                    station,
                    first,
                    blocks,
                } => self.exec_zapisz_tasma(io, station, first.as_ref(), blocks, line)?,
                Stmt::Zamknij {
                    end_of_reel,
                    station,
                } => self.exec_zamknij(io, *end_of_reel, station, line)?,
                Stmt::Znajdz {
                    station,
                    name,
                    section,
                } => self.exec_znajdz(io, (station, name, section.as_ref()), line)?,
                Stmt::Posun { station, block } => self.exec_posun(io, station, block, line)?,
                Stmt::Pobierz {
                    station,
                    from,
                    blocks,
                } => self.exec_pobierz(io, (station, from.as_ref(), blocks), line)?,
                Stmt::Zmien(station) => self.exec_zmien(io, station, line)?,
                Stmt::Sas { .. } => match self.exec_sas(pc, line)? {
                    sas::SasEnd::Next => {}
                    sas::SasEnd::Term(t) => return Ok(Flow::Term(t)),
                    sas::SasEnd::Return => return Ok(Flow::Return),
                },
                Stmt::Unsupported { .. } => {
                    return Err(unsupported(
                        line,
                        format!("zdanie {} nieobsługiwane", stmt_name(&s.node)),
                    ))
                }
            }
            prev = pc;
            pc = next;
        }
    }

    /// Koniec jednostki: program główny kończy się na `KONIEC`/końcu tekstu, a spadanie do
    /// podprogramu lub z podprogramu bez `WROC` jest błędem programisty [G 197–198, 08 §2.2].
    fn end_of_unit(&self, pc: usize, start: usize, unit_end: usize) -> Result<Flow, RunError> {
        let prog = self.prog;
        let last_line = prog
            .sentences
            .get(pc)
            .or(prog.sentences.last())
            .map_or(0, |s| s.line);
        let next = prog.sentences.get(pc).map(|s| &s.node);
        // Pusty program główny (same definicje podprogramów, np. fragmenty z podręczników)
        // kończy się od razu: nie ma zdania, z którego można „spaść” (polityka własna).
        let empty_main = self.cur_unit == 0 && start >= unit_end;
        if !empty_main && (self.cur_unit != 0 || matches!(next, Some(Stmt::Podprogram { .. }))) {
            return Err(program_error(
                last_line,
                None,
                "wykonanie spadło poza koniec jednostki: brak WROC lub STOP przed następnym podprogramem (G 197–198)",
            ));
        }
        if matches!(next, Some(Stmt::Koniec(_))) {
            if KONIEC_WITHOUT_STOP_IS_ERROR {
                return Err(program_error(last_line, None, "KONIEC bez STOP (PO 3.1)"));
            }
            return Ok(Flow::Term(Termination::Koniec));
        }
        Ok(Flow::Term(Termination::EndOfText))
    }

    /// Skok do wnętrza zasięgu `POWTORZ` z zewnątrz jest „niedozwolony” [G 94 wniosek 4, G 98].
    fn check_jump_into_loop(&self, pc: usize, prev: usize, line: u32) -> Result<(), RunError> {
        let into = self.loop_spans[pc]
            .iter()
            .any(|&(st, p)| !(st..=p).contains(&prev));
        if into {
            return Err(program_error(
                line,
                None,
                "skok do wnętrza zasięgu POWTORZ z zewnątrz (G 94, 98)",
            ));
        }
        Ok(())
    }

    /// Inicjalizacje zasięgów `*)` zastępują zdania `i = j` [05 §6.3, G 93].
    fn run_inits(&mut self, io: &mut Io<'_>, pc: usize, entry: Entry) -> Result<(), RunError> {
        let n = self.inits[pc].len();
        if n == 0 {
            return Ok(());
        }
        let (from, only_post) = match entry {
            Entry::Fall => (0, false),
            Entry::Jump => (0, true),
            Entry::After(q) => (
                self.inits[pc]
                    .iter()
                    .position(|e| e.0 == q)
                    .map_or(0, |k| k + 1),
                false,
            ),
        };
        for k in from..n {
            let (p, post) = self.inits[pc][k];
            if !only_post || post {
                self.init_loop(io, p)?;
            }
        }
        self.cur = pc;
        Ok(())
    }

    /// Przypisanie `x = wyrażenie` do zmiennej prostej, bloku lub elementu [03 §6, 05 §2];
    /// cel rozwiązany przy kompilacji ([`Tgt`]).
    fn exec_assign(
        &mut self,
        io: &mut Io<'_>,
        target: &LValue,
        value: &Expr,
        line: u32,
    ) -> Result<(), RunError> {
        let table = Rc::clone(&self.code);
        match table.targets[value.id as usize] {
            Tgt::Block { id, .. } => {
                let v = self.eval(io, value, line)?;
                self.write_elem_vals(id, &[], None, v, line)?;
            }
            Tgt::Slot { slot, int } => {
                let v = self.eval(io, value, line)?;
                let v = self.convert(int, v);
                self.ctx.vars[slot as usize] = Some(v);
            }
            Tgt::Elem { id, name } => {
                let LValue::Elem { indices, .. } = target else {
                    unreachable!("cel elementu tylko dla LValue::Elem")
                };
                let mut buf = [Value::Int(Int24::ZERO); 4];
                let mut big: Vec<Value> = Vec::new();
                let small = indices.len() <= buf.len();
                for (k, e) in indices.iter().enumerate() {
                    let i = Value::Int(self.eval_int(io, e, line, "indeks")?);
                    if small {
                        buf[k] = i;
                    } else {
                        big.push(i);
                    }
                }
                let v = self.eval(io, value, line)?;
                let idx = if small {
                    &buf[..indices.len()]
                } else {
                    &big[..]
                };
                self.write_elem_vals(id, idx, Some(&table.names[name as usize]), v, line)?;
            }
            Tgt::None => {
                return Err(unsupported(line, "zmienna indeksowana nieznanego bloku"));
            }
        }
        Ok(())
    }

    /// Wybór celu `SKOCZ WEDLUG`: numeracja od 0, poza zakresem błąd.
    fn skocz_wedlug_target<'t>(
        &mut self,
        io: &mut Io<'_>,
        index: &Expr,
        targets: &'t [Target],
        line: u32,
    ) -> Result<&'t Target, RunError> {
        let i = self
            .eval_int(io, index, line, "numer w SKOCZ WEDLUG")?
            .to_i32();
        // Numeracja od 0; poza zakresem błąd [05 §5, PO 3.3: 0..n, błąd poza].
        usize::try_from(i)
            .ok()
            .and_then(|i| targets.get(i))
            .ok_or_else(|| {
                program_error(
                    line,
                    None,
                    format!(
                        "SKOCZ WEDLUG: numer {i} poza zakresem 0..{} (przyczyna 511)",
                        targets.len().saturating_sub(1)
                    ),
                )
            })
    }

    /// Warunek `GDY a > b` / `GDY a = b`.
    fn gdy_holds(
        &mut self,
        io: &mut Io<'_>,
        rel: &Rel,
        left: &Expr,
        right: &Expr,
        line: u32,
    ) -> Result<bool, RunError> {
        // Najpierw a, potem b [G 85]; dwa zera: `>` fałsz, `=` prawda [G 85, 87].
        let a = self.eval(io, left, line)?;
        let b = self.eval(io, right, line)?;
        let (gt, eq) = match (a, b) {
            (Value::Int(x), Value::Int(y)) => (x > y, x == y),
            // Mieszane typy: całkowita sprowadzana do ułamkowej [04 §6].
            _ => {
                let (x, y) = (a.to_flt(), b.to_flt());
                (x.gt(y), x.eq_value(y))
            }
        };
        let yes = match rel {
            Rel::Greater => gt,
            Rel::Equal => eq,
        };
        Ok(yes)
    }

    /// Warunek `GDY KLUCZ n`: stan klucza w rejestrze kluczy; numer 0..23 [G 105, 05 §8].
    fn gdy_key_holds(&mut self, io: &mut Io<'_>, key: &Expr, line: u32) -> Result<bool, RunError> {
        let k = self.eval_int(io, key, line, "numer klucza")?.to_i32();
        let Some(k) = u8::try_from(k).ok().filter(|&k| k < KEY_COUNT) else {
            return Err(program_error(
                line,
                None,
                format!("GDY KLUCZ: numer {k} poza zakresem 0..23"),
            ));
        };
        let yes = self.key(k);
        Ok(yes)
    }

    pub(super) fn resolve(&self, t: &Target, pc: usize, entry: &mut Entry) -> usize {
        match t {
            Target::Next => pc + 1,
            // Istnienie etykiet sprawdza `check`.
            Target::Label(l) => {
                *entry = Entry::Jump;
                self.ctx.labels[&l.id]
            }
        }
    }

    /// Wartość zmiennej sterującej (bez wartości: 0 [G 58]).
    pub(super) fn var_value(&self, n: &Name) -> Value {
        self.ctx.get_var(key4(n)).unwrap_or(if self.is_int_name(n) {
            Value::Int(Int24::ZERO)
        } else {
            Value::Flt(Flt48::ZERO)
        })
    }

    /// Zapis zmiennej prostej; nazwa bloku `BLOK (0)` oznacza jego element zerowy [G 38].
    pub(super) fn set_simple(&mut self, n: &Name, v: Value, line: u32) -> Result<(), RunError> {
        if self.ctx.has_block(key4(n)) {
            self.write_elem(n, &[], v, line)
        } else {
            self.ctx.set_var(key4(n), v);
            Ok(())
        }
    }

    /// Wartość zmiennej sterującej `POWTORZ` po celu z kompilacji (bez wartości: 0 [G 58]).
    fn loop_read(&self, t: Tgt, line: u32) -> Result<Value, RunError> {
        match t {
            Tgt::Slot { slot, int } => Ok(match self.ctx.vars[slot as usize] {
                Some(v) => v,
                None if int => Value::Int(Int24::ZERO),
                None => Value::Flt(Flt48::ZERO),
            }),
            Tgt::Block { id, .. } => {
                let b = &self.ctx.blocks[id as usize];
                self.load(b.base as i64, b.int, line)
            }
            _ => unreachable!("zmienna sterująca: slot lub blok"),
        }
    }

    /// Zapis zmiennej sterującej po celu z kompilacji (konwersja do typu nazwy).
    fn loop_write(&mut self, t: Tgt, v: Value, line: u32) -> Result<(), RunError> {
        match t {
            Tgt::Slot { slot, int } => {
                let v = self.convert(int, v);
                self.ctx.vars[slot as usize] = Some(v);
                Ok(())
            }
            Tgt::Block { id, int } => {
                let v = self.convert(int, v);
                self.write_elem_vals(id, &[], None, v, line)
            }
            _ => unreachable!("zmienna sterująca: slot lub blok"),
        }
    }

    /// `i = j` wskaźnika zasięgu dla zdania `POWTORZ` o indeksie `p` [G 93, 96].
    pub(super) fn init_loop(&mut self, io: &mut Io<'_>, p: usize) -> Result<(), RunError> {
        let s = &self.prog.sentences[p];
        let Stmt::Powtorz { start, .. } = &s.node else {
            unreachable!("parowanie wskazuje tylko POWTORZ")
        };
        self.cur = p;
        let t = self.code.targets[start.id as usize];
        let v = self.eval(io, start, s.line)?;
        self.loop_write(t, v, s.line)
    }

    /// Zdanie `POWTORZ` o indeksie `p`: test po ciele, krok, powrót [05 §6.3–6.4, G 93, 96].
    /// Zwraca indeks zdania, na które wraca pętla, albo `None` przy wyjściu.
    pub(super) fn step_loop(
        &mut self,
        io: &mut Io<'_>,
        p: usize,
    ) -> Result<Option<usize>, RunError> {
        let s = &self.prog.sentences[p];
        let line = s.line;
        let Stmt::Powtorz {
            start, step, limit, ..
        } = &s.node
        else {
            unreachable!()
        };
        let t = self.code.targets[start.id as usize];
        let i = self.loop_read(t, line)?;
        let l = self.eval(io, limit, line)?;
        let done = match (i, l) {
            // Całkowite: `GDY i = l` [G 93].
            (Value::Int(a), Value::Int(b)) => a == b,
            // Ułamkowe: `GDY ABS(k/2) > ABS(i-l)` [G 96–97]; k liczone przy każdym teście.
            _ => {
                let k = self.eval(io, step, line)?;
                let half = self.binary(BinOp::Div, k, Value::Int(Int24::from_i64(2).0), line)?;
                let diff = self.binary(BinOp::Sub, i, l, line)?;
                half.to_flt().abs().gt(diff.to_flt().abs())
            }
        };
        if done {
            return Ok(None);
        }
        let k = self.eval(io, step, line)?;
        let v = self.binary(BinOp::Add, i, k, line)?;
        self.loop_write(t, v, line)?;
        Ok(Some(self.loop_start[p]))
    }
}
