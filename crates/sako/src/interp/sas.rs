//! Wstawki SAS: układ pamięci maszyny, przekazywanie zmiennych, pętla wykonania na emulowanym
//! ZAM-41 i mapowanie zatrzymań procesora na błędy SAKO (docs/interpreter.md §3.7, [13]).

use super::*;
use crate::sas as asm;
use crate::zam41::cpu::Stop;
use crate::zam41::opcodes;
use analysis::UnitStatic;
use memory::ChapterPlan;
use units::ChapterSpan;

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

/// Największy adres rozkazu (15 bitów) [ARCH §3.1].
const ADDR_LIMIT: usize = 1 << 15;

/// Miejsce zmiennej prostej wstawki w pamięci maszyny.
#[derive(Clone)]
pub(super) struct Slot {
    key: String,
    addr: usize,
    int: bool,
}

/// Wstawka po ułożeniu w pamięci.
pub(super) struct PlacedInsert {
    base: usize,
    len: usize,
    slots: Vec<Slot>,
}

/// Znaczenie nazwy z listy w jednostce wstawki.
enum VarRes {
    Block,
    Slot(usize),
}

struct Pending {
    stmt: usize,
    line: u32,
    ch: usize,
    unit: usize,
    insert: asm::Insert,
    base: usize,
    vars: Vec<(String, VarRes, bool)>,
}

/// Wynik pierwszej fazy: długości, adresy kodu i zmiennych, bez adresów bloków.
pub(super) struct SasPlan {
    /// Liczba słów przed polem bloków.
    pub shift: usize,
    items: Vec<Pending>,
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
    let mut cumulative: HashSet<String> = HashSet::new();
    let mut items = Vec::new();
    let mut code_end = SYS_WORDS;
    for (i, s) in prog.sentences.iter().enumerate() {
        let Stmt::Sas { names, raw } = &s.node else {
            continue;
        };
        let own: HashSet<String> = names.iter().map(key4).collect();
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
        });
    }
    // Miejsca zmiennych prostych: klucz (rozdział, jednostka, nazwa) [§3.7].
    let mut slots: HashMap<(usize, usize, String), usize> = HashMap::new();
    let mut next = code_end;
    for p in &mut items {
        let u = &spans[p.ch].units[p.unit];
        let formal: HashSet<String> = u
            .args
            .iter()
            .chain(&u.results)
            .map(|f| key4(&f.name))
            .collect();
        let blocks = plans[p.ch].block_keys(p.unit);
        let st = &statics[p.ch][p.unit];
        for n in p.insert.var_names() {
            if formal.contains(&n) {
                return Err(unsupported(
                    p.line,
                    format!("wstawka SAS: nazwa formalna {n} (etap 2: ramka podprogramu)"),
                ));
            }
            if blocks.contains(n.as_str()) {
                p.vars.push((n, VarRes::Block, true));
                continue;
            }
            let int = st.declared.contains(&n);
            let addr = *slots.entry((p.ch, p.unit, n.clone())).or_insert_with(|| {
                let a = next;
                next += if int { 1 } else { 2 };
                a
            });
            p.vars.push((n, VarRes::Slot(addr), int));
        }
    }
    Ok(SasPlan { shift: next, items })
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
}

/// Faza 2 (po przydziale bloków): asemblacja z adresami bloków i zmiennych [§3.7].
pub(super) fn assemble(
    plan: SasPlan,
    layouts: &[memory::ChapterLayout],
) -> Result<Assembled, RunError> {
    let mut inserts = HashMap::new();
    let mut images = vec![Vec::new(); layouts.len()];
    for p in plan.items {
        let mut addrs: HashMap<&str, u32> = HashMap::new();
        let mut slots = Vec::new();
        for (n, res, int) in &p.vars {
            match res {
                VarRes::Block => {
                    // Blok lub tablica jednostki: adres elementu 0.
                    let b = &layouts[p.ch].units[p.unit].blocks[n.as_str()];
                    addrs.insert(n, b.base as u32);
                }
                VarRes::Slot(a) => {
                    addrs.insert(n, *a as u32);
                    slots.push(Slot {
                        key: n.clone(),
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
        images[p.ch].push((p.base, words));
        inserts.insert(
            p.stmt,
            PlacedInsert {
                base: p.base,
                len,
                slots,
            },
        );
    }
    Ok(Assembled { inserts, images })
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

    /// Wykonanie zdania `JEZYK SAS` na procesorze [§3.7]. `Some` = program kończy się `STO x`.
    pub(super) fn exec_sas(
        &mut self,
        stmt: usize,
        line: u32,
    ) -> Result<Option<Termination>, RunError> {
        let Some(ins) = self.sas_inserts.get(&stmt) else {
            return Err(unsupported(line, "wstawka SAS bez układu pamięci"));
        };
        let (base, end, slots) = (ins.base, ins.base + ins.len, ins.slots.clone());
        for s in &slots {
            let v = self.ctx.vars.get(&s.key).copied().unwrap_or(if s.int {
                Value::Int(Int24::ZERO)
            } else {
                Value::Flt(Flt48::ZERO)
            });
            match self.convert(s.int, v) {
                Value::Int(i) => self.mem[s.addr] = i.to_word(),
                Value::Flt(f) => {
                    let (w1, w2) = f.to_words();
                    self.mem[s.addr] = w1;
                    self.mem[s.addr + 1] = w2;
                }
            }
        }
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
        let res = self.sas_loop(base, end, line);
        for s in &slots {
            let v = if s.int {
                Value::Int(Int24::from_word(self.mem[s.addr]))
            } else {
                Value::Flt(Flt48::from_words(self.mem[s.addr], self.mem[s.addr + 1]))
            };
            self.ctx.vars.insert(s.key.clone(), v);
        }
        if SAS_SHARES_OVERFLOW {
            if self.cpu.n {
                self.overflow.set();
            } else {
                self.overflow = OverflowFlag::new();
            }
        }
        res
    }

    fn sas_loop(
        &mut self,
        base: usize,
        end: usize,
        line: u32,
    ) -> Result<Option<Termination>, RunError> {
        loop {
            self.count_step(line)?;
            let lr = (self.cpu.lr & 0x7FFF) as usize;
            if lr == end {
                return Ok(None);
            }
            match lr {
                32 => {
                    let e = self
                        .cpu
                        .flt_error
                        .unwrap_or(FltError::Overflow { negative: false });
                    return Err(flt_error(e, line));
                }
                33 => return Err(flt_error(FltError::DivideByZero, line)),
                34..=855 => {
                    return Err(unsupported(
                        line,
                        format!("wejście do systemu operacyjnego (adres {lr})"),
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
                Err(Stop::Sto(x)) if x <= 399 => return Ok(Some(Termination::Sto(x))),
                Err(Stop::Sto(x)) => {
                    let mut e = program_error(
                        line,
                        None,
                        format!("STO {x} we wstawce SAS (przyczyna {x})"),
                    );
                    e.cause = Some(x as u16);
                    return Err(e);
                }
                Err(Stop::Illegal { addr, word }) => {
                    let mut e = program_error(
                        line,
                        None,
                        format!(
                            "nielegalny rozkaz we wstawce SAS (adres {addr}, słowo {word:08o}; przyczyna 512)"
                        ),
                    );
                    e.cause = Some(512);
                    return Err(e);
                }
                Err(Stop::Sdy { param }) => {
                    return Err(unsupported(line, format!("SDY z parametrem {param}")))
                }
                Err(Stop::Memory { addr }) => {
                    let mut e = program_error(
                        line,
                        None,
                        format!(
                            "dostęp poza pamięć programu (adres {addr}; nielegalny rozkaz, przyczyna 511)"
                        ),
                    );
                    e.cause = Some(DEFAULT_ERROR_CAUSE);
                    return Err(e);
                }
            }
        }
    }
}
