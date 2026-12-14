//! Wstawki SAS: układ pamięci maszyny, przekazywanie zmiennych, pętla wykonania na emulowanym
//! ZAM-41 i mapowanie zatrzymań procesora na błędy SAKO (docs/interpreter.md §3.7, [13]).

use super::*;
use crate::sas as asm;
use crate::zam41::cpu::Stop;
use crate::zam41::opcodes;
use analysis::UnitStatic;
use memory::ChapterPlan;
use units::{ChapterSpan, FuncRef};

/// Błąd zmiennoprzecinkowy (słowa 4 i 5 obszaru SO) zgłasza błąd SAKO `ZN`/`ZP`/`ZZ` jak działanie
/// w wyrażeniu; `false` = `STO 504`/`STO 505` jak w gołym SO.
// PO 10.5.
pub const SAS_FLOAT_TRAPS_SAKO: bool = true;

/// Wskaźnik nadmiaru SAKO i rejestr N procesora to jedna wielkość: wejście do wstawki kopiuje
/// wskaźnik do N, wyjście N do wskaźnika (`false` = niezależne).
// PO 10.6.
pub const SAS_SHARES_OVERFLOW: bool = true;

/// Lista nazw `JEZYK SAS` obowiązuje we wszystkich dalszych wstawkach tekstu programu
/// (`false` = tylko w swojej wstawce).
// PO 10.2.
pub const SAS_LIST_CUMULATIVE: bool = true;

/// Słowa obszaru systemu operacyjnego przed kodem wstawek [JL 32].
pub const SYS_WORDS: usize = 856;

/// Adres powrotu z wstawki w podprogramie: `F'` ramki zawiera ULR z `SAS_RETURN − 1`, więc
/// `WRO F'` daje LR = `SAS_RETURN` [13 §5.1, §5.2, G 354–356; interpreter §3.7]. Adres leży poza
/// obszarem SO, poza polami wstawek i adresami zastępczymi (plan przy ramkach tego pilnuje);
/// powrót następuje tylko przy LR równym adresowi ze słowa `F'` z chwili wejścia do wstawki
/// (PO 10.7), a nie przy każdym skoku pod ten adres.
pub const SAS_RETURN: usize = ADDR_LIMIT - 1;

use crate::zam41::ADDR_LIMIT;

/// Miejsce zmiennej prostej wstawki w pamięci maszyny.
#[derive(Clone)]
pub(super) struct Slot {
    key: NameKey,
    addr: usize,
    int: bool,
}

/// Wstawka po ułożeniu w pamięci.
pub(super) struct PlacedInsert {
    base: usize,
    len: usize,
    slots: Vec<Slot>,
    /// Adres `F'` ramki podprogramu, w którym leży wstawka (`None` = program główny).
    frame: Option<usize>,
    /// Nazwy formalne użyte we wstawce (uznawane za ustawione po jej wykonaniu).
    used_formals: Vec<NameKey>,
}

/// Klucz funkcji, której adresy zastępcze dostaje ramka [13 §5.1, `E'`/`E"`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum SurrKey {
    /// Podprogram (rozdział, jednostka).
    Unit(usize, usize),
    /// Funkcja języka (klucz 3 znaków).
    Std(String),
}

/// Adresy zastępcze funkcji: po dwa słowa na funkcję; wykonanie rozkazu spod takiego adresu
/// jest błędem (wywołanie funkcji SAKO z wstawki nie jest obsługiwane).
#[derive(Default)]
pub(super) struct Surrogates {
    map: HashMap<SurrKey, usize>,
    start: usize,
    end: usize,
}

impl Surrogates {
    pub(super) fn contains(&self, addr: usize) -> bool {
        (self.start..self.end).contains(&addr)
    }

    pub(super) fn get(&self, k: &SurrKey) -> Option<usize> {
        self.map.get(k).copied()
    }
}

/// Znaczenie nazwy z listy w jednostce wstawki.
enum VarRes {
    Block,
    Slot(usize),
    /// Miejsce nazwy formalnej w ramce podprogramu (adres pierwszego słowa pary) [13 §2.8].
    Formal(usize),
}

struct Pending {
    stmt: usize,
    line: u32,
    ch: usize,
    unit: usize,
    insert: asm::Insert,
    base: usize,
    vars: Vec<(String, VarRes, bool)>,
    frame: Option<usize>,
}

/// Jak skończyło się wykonanie wstawki.
enum LoopEnd {
    End,
    Term(Termination),
    /// LR = adres powrotu z `F'`: powrót z podprogramu.
    Trap,
}

/// Wynik zdania `JEZYK SAS` dla pętli wykonania zdań.
pub(super) enum SasEnd {
    Next,
    Term(Termination),
    /// Powrót z podprogramu jak `WROC`.
    Return,
}

/// Miejsce zmiennej prostej w ramce: stan z wejścia pozwala rozpoznać zmianę.
struct FrameCell {
    key: NameKey,
    addr: usize,
    int: bool,
    entry: [u32; 2],
}

/// Wynik pierwszej fazy: długości, adresy kodu i zmiennych, bez adresów bloków.
pub(super) struct SasPlan {
    /// Liczba słów przed polem bloków.
    pub shift: usize,
    items: Vec<Pending>,
    surr: Surrogates,
}

/// Zatrzymanie procesora, które jest błędem programu: rozkaz nielegalny (512) i dostęp poza
/// pamięć (511) [rozkazy §7.2].
pub(super) fn stop_error(st: Stop, line: u32) -> RunError {
    match st {
        Stop::Illegal { addr, word } => {
            let mut e = program_error(
                line,
                None,
                format!(
                    "nielegalny rozkaz we wstawce SAS (adres {addr}, słowo {word:08o}; przyczyna 512)"
                ),
            );
            e.cause = Some(512);
            e
        }
        Stop::Memory { addr } => {
            let mut e = program_error(
                line,
                None,
                format!(
                    "dostęp poza pamięć programu (adres {addr}; nielegalny rozkaz, przyczyna 511)"
                ),
            );
            e.cause = Some(DEFAULT_ERROR_CAUSE);
            e
        }
        Stop::Sto(_) | Stop::Sdy { .. } => unreachable!("obsługiwane w pętli wstawki"),
    }
}

fn sas_error(line: u32, e: asm::SasError) -> RunError {
    translator_error(if e.line == 0 { line } else { e.line }, e.code, e.message)
}

/// Faza 1 (przed przydziałem bloków): zbiera wstawki w kolejności tekstu, parsuje je, ustala
/// kody i miejsca zmiennych prostych [§3.7]. Błąd składni to błąd translacji z numerem G.
pub(super) fn plan(
    prog: &Program,
    spans: &[ChapterSpan],
    statics: &[Vec<UnitStatic>],
    plans: &[ChapterPlan],
) -> Result<SasPlan, RunError> {
    let mut cumulative: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut items = Vec::new();
    let mut code_end = SYS_WORDS;
    for (i, s) in prog.sentences.iter().enumerate() {
        let Stmt::Sas { names, raw } = &s.node else {
            continue;
        };
        // Granica z `sas::parse`: zbiór kluczy jako napisy.
        let own: std::collections::HashSet<String> = names.iter().map(|n| key4(n).text()).collect();
        cumulative.extend(own.iter().cloned());
        let list = if SAS_LIST_CUMULATIVE {
            &cumulative
        } else {
            &own
        };
        let insert = asm::parse(raw, list).map_err(|e| sas_error(s.line, e))?;
        let (ch, unit) = locate(spans, i)
            .ok_or_else(|| unsupported(s.line, "wstawka SAS poza jednostką programu"))?;
        let base = code_end;
        code_end += insert.len();
        if code_end > ADDR_LIMIT {
            return Err(translator_error(
                s.line,
                21,
                "wstawki SAS zajmują więcej miejsca, niż adresuje rozkaz (32768 słów)",
            ));
        }
        items.push(Pending {
            stmt: i,
            line: s.line,
            ch,
            unit,
            insert,
            base,
            vars: Vec::new(),
            frame: None,
        });
    }
    // Miejsca zmiennych prostych: klucz (rozdział, jednostka, nazwa) [§3.7].
    let mut slots: HashMap<(usize, usize, NameKey), usize> = HashMap::default();
    let mut next = code_end;
    for p in &mut items {
        let u = &spans[p.ch].units[p.unit];
        let formal: Vec<NameKey> = u
            .args
            .iter()
            .chain(&u.results)
            .map(|f| key4(&f.name))
            .collect();
        let blocks = plans[p.ch].block_keys(p.unit);
        let st = &statics[p.ch][p.unit];
        for n in p.insert.var_names() {
            let key = NameKey::from_text(&n);
            if let Some(i) = formal.iter().position(|f| *f == key) {
                // Ramka jest przydzielana niżej; tu tylko numer pary.
                p.vars.push((n, VarRes::Formal(i), false));
                continue;
            }
            if blocks.contains(&key) {
                p.vars.push((n, VarRes::Block, true));
                continue;
            }
            let int = st.declared.contains(&key);
            let addr = *slots.entry((p.ch, p.unit, key)).or_insert_with(|| {
                let a = next;
                next += if int { 1 } else { 2 };
                a
            });
            p.vars.push((n, VarRes::Slot(addr), int));
        }
    }
    // Zmienne proste muszą się mieścić w 15 bitach adresu rozkazu (błąd 21 już tu, nie przy asemblacji).
    if next > ADDR_LIMIT {
        return Err(translator_error(
            0,
            21,
            "kody i zmienne wstawek SAS wykraczają poza 32768 słów (adres rozkazu ma 15 bitów)",
        ));
    }
    // Ramki podprogramów z wstawkami: `F'`, `SKO`, po 2 słowa na parametr [13 §5.1].
    let mut frames: HashMap<(usize, usize), usize> = HashMap::default();
    for p in &mut items {
        let u = &spans[p.ch].units[p.unit];
        if u.name.is_none() {
            continue;
        }
        let words = 2 + 2 * (u.args.len() + u.results.len());
        let base = *frames.entry((p.ch, p.unit)).or_insert_with(|| {
            let a = next;
            next += words;
            a
        });
        p.frame = Some(base);
        for (_, res, _) in &mut p.vars {
            if let VarRes::Formal(i) = res {
                *i = base + 2 + 2 * *i;
            }
        }
    }
    // Adresy zastępcze funkcji (podprogramy i funkcje języka) tylko, gdy są ramki.
    let mut surr = Surrogates::default();
    if !frames.is_empty() {
        // Adres powrotu `SAS_RETURN` nie może leżeć w polu wstawki ani w obszarze ramek
        // i adresów zastępczych (wtedy powrót byłby nie do odróżnienia od skoku w to pole).
        if code_end >= SAS_RETURN || next > SAS_RETURN {
            return Err(translator_error(
                0,
                21,
                "wstawki i ramki podprogramów SAS zajmują adres powrotu (32767)",
            ));
        }
        surr.start = next;
        for (ci, ch) in spans.iter().enumerate() {
            for (ui, u) in ch.units.iter().enumerate() {
                if u.name.is_some() {
                    surr.map.insert(SurrKey::Unit(ci, ui), next);
                    next += 2;
                }
            }
        }
        for f in crate::ast::STANDARD_FUNCTIONS {
            surr.map.insert(SurrKey::Std((*f).to_string()), next);
            next += 2;
        }
        surr.end = next;
        if next > SAS_RETURN {
            return Err(translator_error(
                0,
                21,
                "ramki podprogramów wstawek SAS wykraczają poza 32767 słów",
            ));
        }
    }
    Ok(SasPlan {
        shift: next,
        items,
        surr,
    })
}

fn locate(spans: &[ChapterSpan], stmt: usize) -> Option<(usize, usize)> {
    for (ci, ch) in spans.iter().enumerate() {
        for (ui, u) in ch.units.iter().enumerate() {
            if (u.start..u.end).contains(&stmt) {
                return Some((ci, ui));
            }
        }
    }
    None
}

/// Wstawki gotowe do wykonania i obrazy kodu do wpisania przy wejściu do każdego rozdziału.
pub(super) struct Assembled {
    pub inserts: HashMap<usize, PlacedInsert>,
    /// Dla każdego rozdziału: (adres, słowa).
    pub images: Vec<Vec<(usize, Vec<u32>)>>,
    pub surr: Surrogates,
    /// Adres znacznika makrorozkazu → makro.
    pub macros: HashMap<usize, asm::Macro>,
}

/// Faza 2 (po przydziale bloków): asemblacja z adresami bloków i zmiennych [§3.7].
pub(super) fn assemble(
    plan: SasPlan,
    layouts: &[memory::ChapterLayout],
) -> Result<Assembled, RunError> {
    let mut inserts = HashMap::default();
    let mut images = vec![Vec::new(); layouts.len()];
    let mut macros = HashMap::default();
    for p in plan.items {
        let mut addrs: HashMap<&str, u32> = HashMap::default();
        let mut slots = Vec::new();
        for (n, res, int) in &p.vars {
            match res {
                VarRes::Block => {
                    // Blok lub tablica jednostki: adres elementu 0.
                    let b = &layouts[p.ch].units[p.unit].blocks[&NameKey::from_text(n)];
                    addrs.insert(n, b.base as u32);
                }
                VarRes::Formal(a) => {
                    addrs.insert(n, *a as u32);
                }
                VarRes::Slot(a) => {
                    addrs.insert(n, *a as u32);
                    slots.push(Slot {
                        key: NameKey::from_text(n),
                        addr: *a,
                        int: *int,
                    });
                }
            }
        }
        let words = p
            .insert
            .assemble(p.base as u32, &|n| addrs.get(n).copied())
            .map_err(|e| sas_error(p.line, e))?;
        let len = words.len();
        let used_formals = p
            .vars
            .iter()
            .filter(|(_, r, _)| matches!(r, VarRes::Formal(_)))
            .map(|(n, _, _)| NameKey::from_text(n))
            .collect();
        for (a, m) in p.insert.macro_sites(p.base as u32) {
            macros.insert(a as usize, m);
        }
        images[p.ch].push((p.base, words));
        inserts.insert(
            p.stmt,
            PlacedInsert {
                base: p.base,
                len,
                slots,
                frame: p.frame,
                used_formals,
            },
        );
    }
    Ok(Assembled {
        inserts,
        images,
        surr: plan.surr,
        macros,
    })
}

impl Interp<'_> {
    /// Obszar SO [0, 856): wektory błędów i pułapki [§3.7, JL 32, rozkazy §7.1]. Raz przy starcie
    /// (i po ponownym załadowaniu programu).
    pub(super) fn init_so_area(&mut self) {
        let w = |name: &str, x: u32| opcodes::by_name(name).expect("rozkaz").word | x;
        let (z, d) = if SAS_FLOAT_TRAPS_SAKO {
            (w("SKO", 32), w("SKO", 33))
        } else {
            (w("STO", 504), w("STO", 505))
        };
        self.mem[4] = z;
        self.mem[5] = d;
        self.mem[6..=11].fill(w("STO", 506));
        self.mem[16..=30].fill(w("STO", 511));
        self.mem[31] = w("SKO", 34);
    }

    /// Wykonanie zdania `JEZYK SAS` na procesorze [§3.7].
    pub(super) fn exec_sas(&mut self, stmt: usize, line: u32) -> Result<SasEnd, RunError> {
        let Some(ins) = self.sas_inserts.get(&stmt) else {
            return Err(unsupported(line, "wstawka SAS bez układu pamięci"));
        };
        let (base, end, slots, frame, used) = (
            ins.base,
            ins.base + ins.len,
            ins.slots.clone(),
            ins.frame,
            ins.used_formals.clone(),
        );
        for s in &slots {
            let v = self.ctx.get_var(s.key).unwrap_or(if s.int {
                Value::Int(Int24::ZERO)
            } else {
                Value::Flt(Flt48::ZERO)
            });
            self.put_cell(s.addr, s.int, v);
        }
        let cells = match frame {
            Some(f) => self.build_frame(f, line)?,
            None => Vec::new(),
        };
        if SAS_SHARES_OVERFLOW {
            self.cpu.n = self.overflow.is_set();
        }
        // Klucz n na bicie n od lewej [wniosek, rozkazy §5].
        self.cpu.keys = (0..KEY_COUNT)
            .filter(|&n| self.keys & (1 << n) != 0)
            .fold(0, |r, n| r | (1 << (23 - n)));
        self.cpu.mode = self.mode;
        self.cpu.flt_error = None;
        self.cpu.lr = base as u32;
        // Adres powrotu z `F'` w chwili wejścia (WRO F' prowadzi pod adres ULR + 1) [G 354–356].
        let ret = frame.map(|f| (self.mem[f] as usize & (ADDR_LIMIT - 1)) + 1);
        let res = self.sas_loop(base, end, ret, line);
        for s in &slots {
            let v = self.get_cell(s.addr, s.int);
            self.ctx.set_var(s.key, v);
        }
        for c in &cells {
            let v = self.get_cell(c.addr, c.int);
            let words = [self.mem[c.addr], self.mem[c.addr + 1]];
            // Zapis rozpoznajemy po użyciu nazwy we wstawce, nie po porównaniu słów (zapis zera
            // równego wartości początkowej też jest zapisem).
            if words != c.entry || used.contains(&c.key) || self.ctx.get_var(c.key).is_some() {
                self.ctx.set_var(c.key, v);
            }
        }
        if SAS_SHARES_OVERFLOW {
            if self.cpu.n {
                self.overflow.set();
            } else {
                self.overflow = OverflowFlag::new();
            }
        }
        match res? {
            LoopEnd::End => Ok(SasEnd::Next),
            LoopEnd::Term(t) => Ok(SasEnd::Term(t)),
            LoopEnd::Trap => self.sas_return(line),
        }
    }

    /// Powrót z podprogramu pod adres z `F'` (`SAS_RETURN`): wartość funkcji z A albo A,M, potem tak jak
    /// `WROC` [13 §5.2, G 356].
    fn sas_return(&mut self, line: u32) -> Result<SasEnd, RunError> {
        let unit = &self.chapters[self.cur_ch].units[self.cur_unit];
        if unit.results.is_empty() {
            let name = Name::new(unit.name.clone().unwrap_or_default(), line, 0);
            self.ret = Some(if self.func_is_int(&name) {
                Value::Int(Int24::from_word(self.cpu.a))
            } else {
                Value::Flt(Flt48::from_words(self.cpu.a, self.cpu.m))
            });
        }
        Ok(SasEnd::Return)
    }

    fn put_cell(&mut self, addr: usize, int: bool, v: Value) {
        match self.convert(int, v) {
            Value::Int(i) => {
                self.mem[addr] = i.to_word();
            }
            Value::Flt(f) => {
                let (w1, w2) = f.to_words();
                self.mem[addr] = w1;
                self.mem[addr + 1] = w2;
            }
        }
    }

    fn get_cell(&self, addr: usize, int: bool) -> Value {
        if int {
            Value::Int(Int24::from_word(self.mem[addr]))
        } else {
            Value::Flt(Flt48::from_words(self.mem[addr], self.mem[addr + 1]))
        }
    }

    /// Budowa ramki podprogramu z bieżących podstawień [13 §5.1–5.2]; zwraca miejsca zmiennych
    /// prostych do odpisania po wstawce.
    fn build_frame(&mut self, f: usize, line: u32) -> Result<Vec<FrameCell>, RunError> {
        let unit = &self.chapters[self.cur_ch].units[self.cur_unit];
        let formals: Vec<Formal> = unit.args.iter().chain(&unit.results).cloned().collect();
        let word = |name: &str, x: usize| opcodes::by_name(name).expect("rozkaz").word | x as u32;
        // `F'`: ULR: bit 2 = 1, bit 5 = 0, bity 9–23 = SAS_RETURN − 1 [ARCH §2].
        self.mem[f] = (1 << 21) | (SAS_RETURN as u32 - 1);
        self.mem[f + 1] = word("SKO", f + 2 + 2 * formals.len());
        let mut cells = Vec::new();
        for (i, fm) in formals.iter().enumerate() {
            let a = f + 2 + 2 * i;
            let key = key4(&fm.name);
            self.mem[a] = 0;
            self.mem[a + 1] = 0;
            match fm.kind {
                FormalKind::Var => {
                    let int = self.ctx.declared.contains(&key);
                    let v = self.ctx.get_var(key).unwrap_or(if int {
                        Value::Int(Int24::ZERO)
                    } else {
                        Value::Flt(Flt48::ZERO)
                    });
                    self.put_cell(a, int, v);
                    cells.push(FrameCell {
                        key,
                        addr: a,
                        int,
                        entry: [self.mem[a], self.mem[a + 1]],
                    });
                }
                FormalKind::Block => {
                    let base = self.ctx.block(key).map_or(0, |b| b.base);
                    if base >= ADDR_LIMIT {
                        return Err(program_error(
                            line,
                            None,
                            format!(
                                "blok {} (adres {base}) poza zasięgiem adresu rozkazu wstawki SAS",
                                fm.name
                            ),
                        ));
                    }
                    // `SKO baza +`: bit modyfikacji B [13 §5.2].
                    self.mem[a] = (1 << 22) | base as u32;
                }
                FormalKind::Func => {
                    let Some(fr) = self.ctx.funcs.get(&fm.name.key3()) else {
                        continue;
                    };
                    let k = match fr {
                        FuncRef::Unit(u) => SurrKey::Unit(self.cur_ch, *u),
                        FuncRef::Std(k) => SurrKey::Std(k.clone()),
                    };
                    let e = self.sas_surr.get(&k).ok_or_else(|| {
                        unsupported(line, format!("wstawka SAS: funkcja {} bez adresu", fm.name))
                    })?;
                    // `SKO E' +`, `SKO E" +` [13 §5.2].
                    self.mem[a] = (1 << 22) | e as u32;
                    self.mem[a + 1] = (1 << 22) | (e + 1) as u32;
                }
            }
        }
        Ok(cells)
    }

    fn sas_loop(
        &mut self,
        base: usize,
        end: usize,
        ret: Option<usize>,
        line: u32,
    ) -> Result<LoopEnd, RunError> {
        loop {
            self.count_step(line)?;
            let lr = (self.cpu.lr & 0x7FFF) as usize;
            // Wstawka kończąca się na 32768: LR jest 15-bitowy, więc „za końcem” to 0.
            if lr == end % ADDR_LIMIT {
                return Ok(LoopEnd::End);
            }
            if ret == Some(lr) {
                return Ok(LoopEnd::Trap);
            }
            match lr {
                // Pułapki 32/33 są osiągalne tylko przez wektory 4/5 (błąd FP zapisany w CPU);
                // skok wprost to wejście do SO jak każde inne.
                32 if self.cpu.flt_error.is_some() => {
                    let e = self.cpu.flt_error.expect("błąd FP");
                    return Err(flt_error(e, line));
                }
                33 if self.cpu.flt_error.is_some() => {
                    return Err(flt_error(FltError::DivideByZero, line))
                }
                // Słowa 0–3 to dane SO (ULR, ślad SLR, SUB, wskaźniki), 12–15 nie mają określonej
                // zawartości [rozkazy §7.1]: ich wykonanie to błąd, nie `SKO 0`.
                0..=3 | 12..=15 | 32 | 33 => {
                    return Err(unsupported(
                        line,
                        format!("wejście do systemu operacyjnego (adres {lr})"),
                    ))
                }
                34..=855 => {
                    return Err(unsupported(
                        line,
                        format!("wejście do systemu operacyjnego (adres {lr})"),
                    ))
                }
                n if self.sas_surr.contains(n) => {
                    return Err(unsupported(
                        line,
                        "wywołanie funkcji SAKO z wstawki nieobsługiwane",
                    ))
                }
                // Skok poza pole bieżącej wstawki [PO 10.7].
                n if n >= SYS_WORDS && !(base..end).contains(&n) => {
                    return Err(program_error(
                        line,
                        None,
                        format!("skok poza wstawkę SAS (adres {n})"),
                    ))
                }
                _ => {}
            }
            match self.cpu.step(&mut self.mem) {
                Ok(()) => {}
                Err(Stop::Sto(x)) if x <= 399 => return Ok(LoopEnd::Term(Termination::Sto(x))),
                Err(Stop::Sto(x)) => {
                    let mut e = program_error(
                        line,
                        None,
                        format!("STO {x} we wstawce SAS (przyczyna {x})"),
                    );
                    e.cause = Some(x as u16);
                    return Err(e);
                }
                // Znacznik makrorozkazu wykonuje gospodarz; słowo zmienione (kod samomodyfikujący)
                // to zwykły rozkaz nielegalny [§3.7, PO 10.9].
                Err(Stop::Illegal { addr, word })
                    if self
                        .sas_macros
                        .get(&(addr as usize))
                        .is_some_and(|m| m.marker() == word) =>
                {
                    let m = self.sas_macros[&(addr as usize)];
                    self.exec_macro(m, addr, line)?;
                }
                Err(st @ Stop::Illegal { .. }) => return Err(stop_error(st, line)),
                Err(Stop::Sdy { param }) => {
                    return Err(unsupported(line, format!("SDY z parametrem {param}")))
                }
                Err(st @ Stop::Memory { .. }) => return Err(stop_error(st, line)),
            }
        }
    }
}
