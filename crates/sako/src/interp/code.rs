//! Postać skompilowana wyrażeń (docs/interpreter.md §2.5): lista RPN [`Item`] z nazwami
//! rozwiązanymi raz, przy tworzeniu interpretera, na operacje [`Op`] ze slotami zmiennych,
//! numerami bloków, funkcjami standardowymi jako enum i literałami jako gotowymi wartościami.
//!
//! Każde [`Expr`] ma numer ([`Expr::id`]); [`CodeTable::exprs`] ma pod nim jego operacje.
//! Wyrażenie należy do jednej jednostki, więc sloty i numery z kompilacji są ważne w kontekście
//! tej jednostki, w którym wyrażenie jest wykonywane. Kolejność obliczeń i błędy są takie same
//! jak w kolejności RPN [`Item`] (jedna semantyka; wykonuje je `Interp::eval`).

use super::units::{FuncRef, Syms};
use super::*;

/// Funkcja standardowa rozpoznana przy kompilacji (zamiast porównań napisów) [04 §4.2].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StdFn {
    Abs,
    Ent,
    Sin,
    Cos,
    Tg,
    Asn,
    Acs,
    Atg,
    Pwk,
    Pws,
    Ln,
    Exp,
    Div,
    Mod,
    Sgn,
    Arc,
    Max,
    Min,
    Chr,
    Btm,
    /// Funkcja języka bez obliczenia wartości w interpreterze (3 znaki nazwy).
    Unsupported([u8; 3]),
}

impl StdFn {
    /// Funkcja z klucza 3 znaków (`"SIN"`).
    pub(crate) fn from_key(key: &str) -> StdFn {
        match key {
            "ABS" => StdFn::Abs,
            "ENT" => StdFn::Ent,
            "SIN" => StdFn::Sin,
            "COS" => StdFn::Cos,
            "TG" => StdFn::Tg,
            "ASN" => StdFn::Asn,
            "ACS" => StdFn::Acs,
            "ATG" => StdFn::Atg,
            "PWK" => StdFn::Pwk,
            "PWS" => StdFn::Pws,
            "LN" => StdFn::Ln,
            "EXP" => StdFn::Exp,
            "DIV" => StdFn::Div,
            "MOD" => StdFn::Mod,
            "SGN" => StdFn::Sgn,
            "ARC" => StdFn::Arc,
            "MAX" => StdFn::Max,
            "MIN" => StdFn::Min,
            "CHR" => StdFn::Chr,
            "BTM" => StdFn::Btm,
            other => {
                let mut k = [b' '; 3];
                for (d, s) in k.iter_mut().zip(other.bytes()) {
                    *d = s;
                }
                StdFn::Unsupported(k)
            }
        }
    }

    /// Nazwa (3 znaki) do komunikatów.
    pub(crate) fn name(self) -> String {
        match self {
            StdFn::Abs => "ABS".into(),
            StdFn::Ent => "ENT".into(),
            StdFn::Sin => "SIN".into(),
            StdFn::Cos => "COS".into(),
            StdFn::Tg => "TG".into(),
            StdFn::Asn => "ASN".into(),
            StdFn::Acs => "ACS".into(),
            StdFn::Atg => "ATG".into(),
            StdFn::Pwk => "PWK".into(),
            StdFn::Pws => "PWS".into(),
            StdFn::Ln => "LN".into(),
            StdFn::Exp => "EXP".into(),
            StdFn::Div => "DIV".into(),
            StdFn::Mod => "MOD".into(),
            StdFn::Sgn => "SGN".into(),
            StdFn::Arc => "ARC".into(),
            StdFn::Max => "MAX".into(),
            StdFn::Min => "MIN".into(),
            StdFn::Chr => "CHR".into(),
            StdFn::Btm => "BTM".into(),
            StdFn::Unsupported(k) => String::from_utf8_lossy(&k).trim_end().to_string(),
        }
    }
}

/// Głębokość stosu wyrażenia logicznego liczonego bez alokacji.
pub(super) const LOG_STACK: usize = 16;

/// Zmienna kontrolująca `SUM`/`ILN`: slot zmiennej prostej albo blok (jego element zerowy).
#[derive(Clone, Copy, Debug)]
pub(super) enum VarRef {
    Slot(u32),
    Block(BlockId),
}

/// `SUM(I,N,W)` / `ILN(I,N,W)` z planem policzonym raz: `N` i `W` jako osobne ciągi operacji
/// (`W` liczy się przy każdej wartości `I`) [04 §4, G 305–306].
pub(super) struct SumOp {
    pub name: Name,
    pub var: VarRef,
    /// Czy zmienna kontrolująca jest całkowita (inaczej błąd wykonania).
    pub int: bool,
    pub product: bool,
    pub n_code: Vec<Op>,
    pub w_code: Vec<Op>,
}

/// Cel wywołania funkcji definiowanej.
pub(super) enum CallTarget {
    /// Funkcja formalna albo nierozwiązana nazwa: rozstrzyga `resolve_func` w czasie wykonania
    /// (podstawienie formalnej, błąd 98).
    Dynamic,
    Fixed(FuncRef),
}

/// Wywołanie funkcji definiowanej w wyrażeniu (`Item::Index` nie będący blokiem, `Item::UserCall`).
pub(super) struct CallOp {
    pub name: Name,
    pub specs: Vec<ArgSpec>,
    pub target: CallTarget,
    /// Plan szybkiego wywołania, budowany przy pierwszym wykonaniu ([`super::callplan`]);
    /// `Some(None)` = to wywołanie idzie wolną ścieżką.
    pub plan: std::cell::OnceCell<Option<super::callplan::CallPlan>>,
}

/// Operacja skompilowanego wyrażenia logicznego (RPN) [G 140–151].
pub(super) enum LOp {
    Const(octal::OctWord),
    /// Zmienna prosta (bez wartości: 0 właściwego typu).
    Var {
        slot: u32,
        int: bool,
    },
    /// Nazwa bloku: element zerowy; `name` to indeks w [`CodeTable::names`].
    Block {
        id: BlockId,
        name: u32,
    },
    Not,
    And,
    Or,
    ShiftConst(i64),
    /// Przesunięcie o zmienną prostą.
    ShiftVar {
        slot: u32,
        int: bool,
        neg: bool,
    },
    /// Przesunięcie o nazwę bloku: element zerowy [G 38].
    ShiftBlock {
        id: BlockId,
        name: u32,
        neg: bool,
    },
}

/// Cel zdania logicznego `a [ …` [G 150–151].
pub(super) enum LTgt {
    Slot { slot: u32, int: bool },
    Block { id: BlockId, name: u32 },
}

/// Zdanie logiczne po kompilacji: operacje, cel (pusty dla `n ( ) = …`) i największa głębokość stosu.
pub(super) struct LogCode {
    pub ops: Vec<LOp>,
    pub target: Option<LTgt>,
    pub depth: usize,
}

/// Operacja skompilowanego wyrażenia (RPN).
pub(super) enum Op {
    Const(Value),
    /// Literał całkowity za duży na słowo: wartość z nadmiarem, wskaźnik ustawiany przy każdym użyciu.
    ConstOvf(Value),
    /// Zmienna prosta; bez wartości daje 0 właściwego typu [G 58].
    Var {
        slot: u32,
        int: bool,
    },
    /// Nazwa bloku bez indeksów: element zerowy [G 38, 06 §3.7].
    Block0(BlockId),
    /// Element bloku `A(i1,…)`: zdejmuje `argc` indeksów; `name` to indeks w [`CodeTable::names`].
    Elem {
        id: BlockId,
        argc: u32,
        name: u32,
    },
    /// `ELM(A)` / `ADR(A)` dla bloku `A`: zastępują wartość argumentu [G 308–309].
    ElmBlock(BlockId),
    AdrBlock(BlockId),
    /// `ELM(x)` dla nazwy, która nie jest blokiem: 1.
    ElmOne,
    Neg,
    Bin(BinOp),
    Std {
        f: StdFn,
        argc: u32,
    },
    Sum(Box<SumOp>),
    Call(Box<CallOp>),
}

/// Cel przypisania (lewa strona `Assign`, zmienna sterująca `POWTORZ`), rozwiązany raz.
/// Leży w [`CodeTable::targets`] pod numerem wyrażenia po prawej stronie (dla `POWTORZ`:
/// wyrażenia `start`).
#[derive(Clone, Copy, Debug, Default)]
pub(super) enum Tgt {
    /// Brak celu (zdanie bez takiej lewej strony albo nieznany blok: błąd wykonania).
    #[default]
    None,
    /// Zmienna prosta: slot i czy całkowita.
    Slot { slot: u32, int: bool },
    /// Nazwa bloku bez indeksów: element zerowy; `int` = nazwa w `CALKOWITE` (jak `is_int_name`).
    Block { id: BlockId, int: bool },
    /// Element bloku z indeksami; `name` to indeks w [`CodeTable::names`].
    Elem { id: BlockId, name: u32 },
}

/// Skompilowane wyrażenia programu: `exprs[Expr::id]`; `names` to nazwy użyte w komunikatach błędów.
#[derive(Default)]
pub(super) struct CodeTable {
    pub exprs: Vec<Vec<Op>>,
    pub names: Vec<Name>,
    pub targets: Vec<Tgt>,
    /// Zdania logiczne po numerze zdania w programie (`None` = inne zdanie albo wolna ścieżka).
    pub logic: Vec<Option<LogCode>>,
    /// Plany szybkich formuł operacyjnych po numerze wyrażenia-wywołania.
    pub formulas: Vec<std::cell::OnceCell<Option<super::callplan::CallPlan>>>,
}

/// Rozkład `SUM`/`ILN` w liście RPN: `N` w `[n, w)`, `W` w `[w, call)`, `call` = indeks wywołania.
struct SumPlan {
    n: usize,
    w: usize,
    call: usize,
    product: bool,
}

/// Początek wyrażenia kończącego się tuż przed `end` w RPN: cofanie ze zliczaniem operandów
/// (każdy element zdejmuje `pops` i kładzie jeden).
pub(super) fn expr_start(items: &[Item], end: usize) -> usize {
    let mut need = 1usize;
    let mut i = end;
    while need > 0 && i > 0 {
        i -= 1;
        let pops = match &items[i] {
            Item::Num(_) | Item::Var(_) => 0,
            Item::Index { argc, .. } | Item::Call { argc, .. } => *argc,
            Item::UserCall { args, .. } => {
                args.iter().filter(|a| matches!(a, ArgSpec::Expr)).count()
            }
            Item::Neg { .. } | Item::Pos { .. } => 1,
            Item::Bin { .. } => 2,
        };
        need = need + pops - 1;
    }
    i
}

/// Dane jednostki potrzebne do rozwiązania nazw.
pub(super) struct Compiler<'a> {
    pub declared: &'a HashSet<NameKey>,
    pub formal_funcs: &'a HashSet<NameKey>,
    pub by_name: &'a HashMap<NameKey, usize>,
    pub literals: &'a HashMap<String, Flt48>,
    pub syms: &'a mut Syms,
    pub names: &'a mut Vec<Name>,
}

impl Compiler<'_> {
    /// Cel dla nazwy użytej jako zmienna prosta (blok: jego element zerowy).
    pub(super) fn target_var(&mut self, n: &Name) -> Tgt {
        let int = self.declared.contains(&key4(n));
        match self.syms.block(key4(n)) {
            Some(id) => Tgt::Block { id, int },
            None => Tgt::Slot {
                slot: self.syms.intern_var(key4(n)),
                int,
            },
        }
    }

    /// Cel dla elementu `name(…)`; `None`, gdy nie ma takiego bloku.
    pub(super) fn target_elem(&mut self, n: &Name) -> Tgt {
        match self.syms.block(key4(n)) {
            Some(id) => Tgt::Elem {
                id,
                name: self.name_ref(n),
            },
            None => Tgt::None,
        }
    }

    fn name_ref(&mut self, n: &Name) -> u32 {
        self.names.push(n.clone());
        (self.names.len() - 1) as u32
    }

    /// Miejsca `SUM(I,N,W)` / `ILN(I,N,W)`: klucz to indeks zmiennej `I` [G 305–306].
    fn find_sums(&self, items: &[Item]) -> HashMap<usize, SumPlan> {
        let mut m = HashMap::default();
        for (ci, it) in items.iter().enumerate() {
            let Item::Call { func, argc: 3 } = it else {
                continue;
            };
            let k3 = func.fname();
            if (k3 != "SUM" && k3 != "ILN") || self.syms.block(key4(func)).is_some() {
                continue;
            }
            let w = expr_start(items, ci);
            let n = expr_start(items, w);
            if n == 0 || !matches!(items[n - 1], Item::Var(_)) {
                continue;
            }
            m.insert(
                n - 1,
                SumPlan {
                    n,
                    w,
                    call: ci,
                    product: k3 == "ILN",
                },
            );
        }
        m
    }

    /// Kompiluje wyrażenie logiczne zdania; `None`, gdy stos byłby głębszy niż [`LOG_STACK`].
    pub(super) fn compile_logic(&mut self, e: &LogExpr, target: Option<&Name>) -> Option<LogCode> {
        let mut ops = Vec::with_capacity(e.items.len());
        let (mut d, mut depth) = (0usize, 0usize);
        for it in &e.items {
            match it {
                LogItem::Const(w) => {
                    ops.push(LOp::Const(*w));
                    d += 1;
                }
                LogItem::Var(n) => {
                    ops.push(match self.syms.block(key4(n)) {
                        Some(id) => LOp::Block {
                            id,
                            name: self.name_ref(n),
                        },
                        None => LOp::Var {
                            slot: self.syms.intern_var(key4(n)),
                            int: self.declared.contains(&key4(n)),
                        },
                    });
                    d += 1;
                }
                LogItem::ShiftConst(n) => ops.push(LOp::ShiftConst(*n)),
                LogItem::ShiftVar { name, neg } => ops.push(match self.syms.block(key4(name)) {
                    Some(id) => LOp::ShiftBlock {
                        id,
                        name: self.name_ref(name),
                        neg: *neg,
                    },
                    None => LOp::ShiftVar {
                        slot: self.syms.intern_var(key4(name)),
                        int: self.declared.contains(&key4(name)),
                        neg: *neg,
                    },
                }),
                LogItem::Not => ops.push(LOp::Not),
                LogItem::And => {
                    ops.push(LOp::And);
                    d = d.saturating_sub(1);
                }
                LogItem::Or => {
                    ops.push(LOp::Or);
                    d = d.saturating_sub(1);
                }
            }
            depth = depth.max(d);
        }
        if depth > LOG_STACK {
            return None;
        }
        let target = target.map(|n| match self.syms.block(key4(n)) {
            Some(id) => LTgt::Block {
                id,
                name: self.name_ref(n),
            },
            None => LTgt::Slot {
                slot: self.syms.intern_var(key4(n)),
                int: self.declared.contains(&key4(n)),
            },
        });
        Some(LogCode { ops, target, depth })
    }

    fn call_target(&self, name: &Name) -> CallTarget {
        let k3 = name.key3();
        if self.formal_funcs.contains(&k3) {
            return CallTarget::Dynamic;
        }
        if let Some(&u) = self.by_name.get(&k3) {
            return CallTarget::Fixed(FuncRef::Unit(u));
        }
        if is_standard_function(&name.text) {
            return CallTarget::Fixed(FuncRef::Std(name.fname().to_string()));
        }
        CallTarget::Dynamic
    }

    /// Kompiluje listę RPN (całe wyrażenie albo jego fragment).
    pub(super) fn compile_items(&mut self, items: &[Item]) -> Vec<Op> {
        let sums = self.find_sums(items);
        let mut out = Vec::with_capacity(items.len());
        let mut skip_to = 0;
        for (pi, it) in items.iter().enumerate() {
            if pi < skip_to {
                continue;
            }
            if let Some(sp) = sums.get(&pi) {
                let Item::Var(var) = &items[sp.n - 1] else {
                    unreachable!("find_sums sprawdza zmienną kontrolującą")
                };
                let vref = match self.syms.block(key4(var)) {
                    Some(b) => VarRef::Block(b),
                    None => VarRef::Slot(self.syms.intern_var(key4(var))),
                };
                let n_code = self.compile_items(&items[sp.n..sp.w]);
                let w_code = self.compile_items(&items[sp.w..sp.call]);
                out.push(Op::Sum(Box::new(SumOp {
                    name: var.clone(),
                    var: vref,
                    int: self.declared.contains(&key4(var)),
                    product: sp.product,
                    n_code,
                    w_code,
                })));
                skip_to = sp.call + 1;
                continue;
            }
            match it {
                Item::Num(n) => {
                    if n.kind == NumKind::Int {
                        // Wartość policzona przy parsowaniu (za długi zapis: i64::MAX, nadmiar).
                        let (v, ovf) = Int24::from_i64(n.int);
                        let v = Value::Int(v);
                        out.push(if ovf { Op::ConstOvf(v) } else { Op::Const(v) });
                    } else {
                        // Literały sprawdziła analiza statyczna.
                        out.push(Op::Const(Value::Flt(self.literals[&n.text])));
                    }
                }
                Item::Var(n) => match self.syms.block(key4(n)) {
                    Some(b) => out.push(Op::Block0(b)),
                    None => out.push(Op::Var {
                        slot: self.syms.intern_var(key4(n)),
                        int: self.declared.contains(&key4(n)),
                    }),
                },
                Item::Index { name, argc } | Item::Call { func: name, argc }
                    if self.syms.block(key4(name)).is_some() =>
                {
                    let id = self.syms.block(key4(name)).expect("sprawdzone");
                    out.push(Op::Elem {
                        id,
                        argc: *argc as u32,
                        name: self.name_ref(name),
                    });
                }
                Item::Index { name, argc } => out.push(Op::Call(Box::new(CallOp {
                    name: name.clone(),
                    specs: vec![ArgSpec::Expr; *argc],
                    target: self.call_target(name),
                    plan: Default::default(),
                }))),
                Item::UserCall { name, args } => out.push(Op::Call(Box::new(CallOp {
                    name: name.clone(),
                    specs: args.clone(),
                    target: self.call_target(name),
                    plan: Default::default(),
                }))),
                Item::Neg { .. } => out.push(Op::Neg),
                Item::Pos { .. } => {}
                Item::Call { func, argc } => {
                    // `ELM(A)`, `ADR(A)`: argumentem jest nazwa bloku, nie wartość [G 308–309].
                    let k3 = func.fname();
                    if *argc == 1 && pi > 0 && (k3 == "ELM" || k3 == "ADR") {
                        if let Item::Var(n) = &items[pi - 1] {
                            let special = match (self.syms.block(key4(n)), k3) {
                                (Some(b), "ELM") => Some(Op::ElmBlock(b)),
                                (Some(b), "ADR") => Some(Op::AdrBlock(b)),
                                (None, "ELM") => Some(Op::ElmOne),
                                _ => None,
                            };
                            if let Some(op) = special {
                                out.push(op);
                                continue;
                            }
                        }
                    }
                    out.push(Op::Std {
                        f: StdFn::from_key(k3),
                        argc: *argc as u32,
                    });
                }
                Item::Bin { op, .. } => out.push(Op::Bin(*op)),
            }
        }
        out
    }
}
