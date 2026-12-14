//! Parser i asembler wstawek SAS (ZAM-41): 13 §2, [G 339–354], projekt: interpreter.md §3.7.
//!
//! Dwa etapy: [`parse`] sprawdza składnię i ustala długość wstawki (potrzebną przed przydziałem
//! pamięci), a [`Insert::assemble`] daje słowa dla znanego adresu początku i adresów zmiennych.
//! Błędy mają numery translatora z G Dodatek G [G 378–380].

mod addr;
pub(crate) mod lex;
mod macros;
mod number;

pub use macros::Macro;

use std::collections::{HashMap, HashSet};

use crate::source::RawLine;
use crate::zam41::opcodes::{self, Kind, Op};
use addr::{Addr, Base};

#[cfg(test)]
mod tests;

/// Błąd wstawki: numer błędu translatora (G Dodatek G), numer wiersza źródła i opis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SasError {
    pub code: u32,
    pub line: u32,
    pub message: String,
}

impl SasError {
    pub(crate) fn new(code: u32, line: u32, message: impl Into<String>) -> SasError {
        SasError {
            code,
            line,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for SasError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "błąd translacji {} (wiersz {}): {}",
            self.code, self.line, self.message
        )
    }
}

impl std::error::Error for SasError {}

/// Bit modyfikacji B-rejestrem (2^22) [ARCH §3.1].
const BIT_B: u32 = 1 << 22;
/// Bit adresowania pośredniego (2^21) [ARCH §3.1].
const BIT_IND: u32 = 1 << 21;
/// Adres rozkazu ma 15 bitów [ARCH §3.1].
const ADDR_LIMIT: i64 = crate::zam41::ADDR_LIMIT as i64;
/// Największa liczba w słowie (2^23 − 1) [G 340, 346].
pub(crate) const MAX_WORD: i64 = (1 << 23) - 1;
/// Górna granica `REZE n`. [wniosek] G nie podaje limitu; więcej niż pamięć adresowalna
/// (2^15 słów) nie ma sensu.
const MAX_REZE: u32 = 1 << 15;

#[derive(Clone, Debug)]
enum Item {
    Op {
        op: &'static Op,
        addr: Addr,
    },
    Words(Vec<u32>),
    Reserve(usize),
    /// Makrorozkaz: znacznik i po jednym słowie na parametr (długość 1 + n).
    Macro {
        mac: Macro,
        args: Vec<Addr>,
    },
}

#[derive(Clone, Debug)]
struct Placed {
    offset: usize,
    line: u32,
    item: Item,
}

/// Statycznie znany cel skoku wstawki (adres rozkazu bez modyfikacji B i pośredniości).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JumpTarget {
    /// Adres bezwzględny (`SKO 1000`).
    Abs(i64),
    /// Adres względem początku wstawki w słowach (`SKO * + 3`); `0..=len` leży we wstawce
    /// albo tuż za nią.
    Rel(i64),
}

/// Skok o statycznie znanym celu: numer pozycji (do [`Insert::redirect_jump`]) i cel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaticJump {
    pub index: usize,
    pub target: JumpTarget,
}

/// Rozkazy, których adres jest celem skoku (`LR := x`, bez śladu w komórce `x`); `SSL` zapisuje
/// ślad w komórce celu, `SSE` dodaje B, więc ich cel nie jest tu statyczny.
const JUMPS: &[&str] = &["SKO", "SUB", "SOB", "SLR", "SMA", "SZA"];

/// Wstawka po analizie składniowej: instrukcje z przesunięciami, etykiety i długość.
#[derive(Clone, Debug)]
pub struct Insert {
    items: Vec<Placed>,
    /// Etykiety (klucz 4 znaki) → przesunięcie w słowach od początku wstawki.
    labels: HashMap<String, usize>,
    len: usize,
    vars: Vec<String>,
}

/// Analiza wiersza wstawki: etykiety `ETYK)` i instrukcja [G 339].
fn parse_instruction(s: &str, line: u32) -> Result<Option<(Item, usize)>, SasError> {
    let c: Vec<char> = s.chars().collect();
    let Some(&first) = c.first() else {
        return Ok(None);
    };
    match first {
        '\'' => match number::parse_text(s) {
            Some(w) => Ok(Some((Item::Words(vec![w]), 1))),
            None => Err(SasError::new(
                15,
                line,
                format!("tekst zbyt długi lub zawiera niedozwolone znaki: {s}"),
            )),
        },
        '=' => {
            let w = number::parse_octal_literal(s, line)?;
            let n = w.len();
            Ok(Some((Item::Words(w), n)))
        }
        '0'..='9' | '+' | '-' => {
            let w = number::parse_decimal(s, line)?;
            let n = w.len();
            Ok(Some((Item::Words(w), n)))
        }
        c0 if c0.is_ascii_alphabetic() => {
            let ident_len = c.iter().take_while(|ch| ch.is_ascii_alphanumeric()).count();
            if c.get(ident_len) == Some(&'(') {
                let item = parse_macro(&c, ident_len, line)?;
                let n = 1 + match &item {
                    Item::Macro { args, .. } => args.len(),
                    _ => 0,
                };
                return Ok(Some((item, n)));
            }
            if let Some(rest) = s.strip_prefix("REZE") {
                return parse_reze(rest, line).map(Some);
            }
            if c.len() < 3 {
                return Err(SasError::new(
                    12,
                    line,
                    format!("{s} nie jest nazwą części operacyjnej rozkazu"),
                ));
            }
            let name: String = c[..3].iter().collect();
            let rest: String = c[3..].iter().collect();
            let Some(op) = opcodes::by_name(&name) else {
                return Err(SasError::new(
                    12,
                    line,
                    format!("{name} nie jest nazwą części operacyjnej rozkazu we wstawce"),
                ));
            };
            let addr = addr::parse(&rest).map_err(|(code, m)| SasError::new(code, line, m))?;
            // Stała bez zmiennych jest sprawdzana od razu; reszta przy asemblacji.
            if let Some(v) = addr.constant() {
                check_range(op, v).map_err(|m| SasError::new(13, line, m))?;
            }
            Ok(Some((Item::Op { op, addr }, 1)))
        }
        _ => Err(SasError::new(
            14,
            line,
            format!("wiersz nie został rozpoznany: {s}"),
        )),
    }
}

/// `REZE n` [G 344].
fn parse_reze(rest: &str, line: u32) -> Result<(Item, usize), SasError> {
    let bad = || SasError::new(13, line, format!("niepoprawna część adresowa REZE: {rest}"));
    if rest.is_empty() || rest.len() > 6 || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    let n: u32 = rest.parse().map_err(|_| bad())?;
    if n > MAX_REZE {
        return Err(bad());
    }
    Ok((Item::Reserve(n as usize), n as usize))
}

/// Makrorozkaz `n(a1,…,an)` [G 353–354]: sprawdza składnię argumentów (adresy), potem nazwę
/// i liczbę argumentów. Nazwy spoza siedmiu makr elementarnych: 48 (biblioteki M-SAS nie ma
/// w korpusie). Za mało argumentów: 50, za dużo: 47 [wniosek, G 379–380]. PO 10.9.
fn parse_macro(c: &[char], ident_len: usize, line: u32) -> Result<Item, SasError> {
    let name: String = c[..ident_len].iter().collect();
    if ident_len > 20 {
        return Err(SasError::new(
            16,
            line,
            format!("niepoprawna makrooperacja: {name}"),
        ));
    }
    let syntax = |m: &str| {
        SasError::new(
            47,
            line,
            format!("błędna składnia makrorozkazu {name}: {m}"),
        )
    };
    let Some(&')') = c.last() else {
        return Err(syntax("brak nawiasu zamykającego"));
    };
    let inner: String = c[ident_len + 1..c.len() - 1].iter().collect();
    if inner.is_empty() {
        return Err(syntax("pusta lista argumentów"));
    }
    let mut args = Vec::new();
    for arg in inner.split(',') {
        if arg.is_empty() || arg.contains(['(', ')']) {
            return Err(syntax("niepoprawna lista argumentów"));
        }
        match addr::parse(arg) {
            Ok(a) => args.push(a),
            Err((54, m)) => return Err(SasError::new(54, line, m)),
            Err((_, m)) => return Err(syntax(&format!("argument nie jest adresem ({m})"))),
        }
    }
    let Some(mac) = Macro::from_name(&name) else {
        return Err(SasError::new(
            48,
            line,
            format!("brak makrooperacji {name} w bibliotece M-SAS"),
        ));
    };
    match args.len().cmp(&mac.arity()) {
        std::cmp::Ordering::Less => {
            return Err(SasError::new(
                50,
                line,
                format!(
                    "makrorozkaz {name}: za mało argumentów ({} z {})",
                    args.len(),
                    mac.arity()
                ),
            ))
        }
        std::cmp::Ordering::Greater => {
            return Err(syntax(&format!(
                "za dużo argumentów ({} z {})",
                args.len(),
                mac.arity()
            )))
        }
        std::cmp::Ordering::Equal => {}
    }
    // `*` liczyłby się względem rozkazu w rozwinięciu, nie makrorozkazu [G 354].
    if args.iter().any(|a| a.base == Base::Star) {
        return Err(syntax("adres względny `*` w argumencie jest niedozwolony"));
    }
    for a in &args {
        if let Some(v) = a.constant() {
            if !(0..ADDR_LIMIT).contains(&v) {
                return Err(SasError::new(
                    13,
                    line,
                    format!(
                        "adres argumentu {name} poza zakresem 0..{}: {v}",
                        ADDR_LIMIT - 1
                    ),
                ));
            }
        }
    }
    Ok(Item::Macro { mac, args })
}

/// Zakres wartości części adresowej rozkazu wg rodzaju [ARCH §3.1–3.2].
fn check_range(op: &Op, v: i64) -> Result<(), String> {
    let max = match op.kind {
        Kind::Addr | Kind::Programmed => ADDR_LIMIT - 1,
        Kind::Ext if op.name == "STO" => 511,
        Kind::Ext => 255,
    };
    if (0..=max).contains(&v) {
        Ok(())
    } else {
        Err(format!(
            "część adresowa {} poza zakresem 0..{max}: {v}",
            op.name
        ))
    }
}

/// Analiza składniowa wstawki. `lines` to wiersze zdania `JEZYK SAS` (bez niego), do wiersza
/// `JEZYK SAKO` włącznie (może go brakować; na nim analiza się kończy). `sako_names` to
/// klucze (4 znaki, wielkie litery) nazw z list `JEZYK SAS` [13 §1.1].
pub fn parse(lines: &[RawLine], sako_names: &HashSet<String>) -> Result<Insert, SasError> {
    let stmts = lex::split(lines)?;
    let mut items = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();
    let mut pending: Vec<(String, u32)> = Vec::new();
    let mut offset = 0usize;
    for st in &stmts {
        let mut rest = st.text.as_str();
        while let Some((key, after)) = lex::take_label(rest) {
            pending.push((key, st.line));
            rest = after;
        }
        let Some((item, size)) = parse_instruction(rest, st.line)? else {
            continue;
        };
        for (key, line) in pending.drain(..) {
            define_label(&mut labels, sako_names, key, offset, line)?;
        }
        items.push(Placed {
            offset,
            line: st.line,
            item,
        });
        offset += size;
    }
    // Etykieta na końcu wstawki wskazuje pierwsze słowo za nią [PO 10.7].
    for (key, line) in pending.drain(..) {
        define_label(&mut labels, sako_names, key, offset, line)?;
    }
    // Każdy identyfikator w adresie to zmienna z listy albo etykieta.
    let mut vars: Vec<String> = Vec::new();
    for p in &items {
        let addrs: &[Addr] = match &p.item {
            Item::Op { addr, .. } => std::slice::from_ref(addr),
            Item::Macro { args, .. } => args,
            _ => &[],
        };
        for addr in addrs {
            if let Base::Name(n) = &addr.base {
                if labels.contains_key(n) {
                    continue;
                }
                if !sako_names.contains(n) {
                    return Err(SasError::new(
                        13,
                        p.line,
                        format!("niepoprawna część adresowa: nieznana nazwa {n}"),
                    ));
                }
                if !vars.contains(n) {
                    vars.push(n.clone());
                }
            }
        }
    }
    Ok(Insert {
        items,
        labels,
        len: offset,
        vars,
    })
}

/// Powtórzona etykieta albo etykieta o nazwie zmiennej z listy: błąd 14 [wniosek: G podaje
/// tylko „wiersz nie został rozpoznany”].
fn define_label(
    labels: &mut HashMap<String, usize>,
    names: &HashSet<String>,
    key: String,
    offset: usize,
    line: u32,
) -> Result<(), SasError> {
    if names.contains(&key) {
        return Err(SasError::new(
            14,
            line,
            format!("etykieta {key} ma nazwę zmiennej z listy JEZYK SAS"),
        ));
    }
    if labels.insert(key.clone(), offset).is_some() {
        return Err(SasError::new(
            14,
            line,
            format!("powtórzona etykieta {key}"),
        ));
    }
    Ok(())
}

/// Słowo rozkazu: część operacyjna | bity B i pośredniego | adres [G 351].
fn addr_word(op: u32, v: i64, addr: &Addr) -> u32 {
    let mut w = op | v as u32;
    if addr.modify_b {
        w |= BIT_B;
    }
    if addr.indirect {
        w |= BIT_IND;
    }
    w
}

impl Insert {
    /// Długość wstawki w słowach (znana przed przydziałem pamięci).
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Klucze użytych zmiennych SAKO, w kolejności pierwszego użycia.
    pub fn var_names(&self) -> Vec<String> {
        self.vars.clone()
    }

    /// Zasięg adresów względnych (`* ± n`, bez modyfikacji B) względem początku wstawki: najmniejszy
    /// i największy adres docelowy w słowach (może leżeć poza wstawką, `< 0` lub `≥ len`).
    /// `None`, gdy wstawka nie ma adresów względnych.
    pub fn star_reach(&self) -> Option<(i64, i64)> {
        let mut reach: Option<(i64, i64)> = None;
        let mut note = |p: &Placed, a: &Addr| {
            if a.base == Base::Star && !a.modify_b {
                let t = p.offset as i64 + a.add;
                reach = Some(reach.map_or((t, t), |(lo, hi)| (lo.min(t), hi.max(t))));
            }
        };
        for p in &self.items {
            match &p.item {
                Item::Op { addr, .. } => note(p, addr),
                Item::Macro { args, .. } => args.iter().for_each(|a| note(p, a)),
                _ => {}
            }
        }
        reach
    }

    /// Skoki o celu znanym przed ułożeniem pamięci: adres bezwzględny albo `* ± n` (bez `+` i `*`
    /// w części adresowej). Cele z nazwą (etykieta, zmienna) i z modyfikacją B nie są statyczne.
    pub fn static_jumps(&self) -> Vec<StaticJump> {
        let mut out = Vec::new();
        for (index, p) in self.items.iter().enumerate() {
            let Item::Op { op, addr } = &p.item else {
                continue;
            };
            if !JUMPS.contains(&op.name) || addr.modify_b || addr.indirect {
                continue;
            }
            let target = match addr.base {
                Base::None => JumpTarget::Abs(addr.add),
                Base::Star => JumpTarget::Rel(p.offset as i64 + addr.add),
                Base::Name(_) => continue,
            };
            out.push(StaticJump { index, target });
        }
        out
    }

    /// Kieruje skok `index` (z [`Insert::static_jumps`]) pod nazwę z listy adresów (`var_addr`
    /// asemblera), zachowując rozkaz i jego warunek.
    pub fn redirect_jump(&mut self, index: usize, name: &str) {
        if let Item::Op { addr, .. } = &mut self.items[index].item {
            addr.base = Base::Name(name.to_string());
            addr.add = 0;
        }
    }

    /// Przesunięcie etykiety (klucz 4 znaki) względem początku wstawki.
    pub fn label_offset(&self, key: &str) -> Option<usize> {
        self.labels.get(key).copied()
    }

    /// Wartość adresu (bez modyfikacji B i pośredniości) dla instrukcji `p`.
    fn resolve(
        &self,
        addr: &Addr,
        p: &Placed,
        base: u32,
        var_addr: &dyn Fn(&str) -> Option<u32>,
    ) -> Result<i64, SasError> {
        let first = match &addr.base {
            Base::None => 0,
            Base::Star => i64::from(base) + p.offset as i64,
            Base::Name(n) => match self.labels.get(n) {
                Some(&o) => i64::from(base) + o as i64,
                None => i64::from(var_addr(n).ok_or_else(|| {
                    SasError::new(13, p.line, format!("brak adresu zmiennej {n}"))
                })?),
            },
        };
        Ok(first + addr.add)
    }

    /// Makrorozkazy wstawki dla adresu początku `base`: (adres znacznika, makro).
    pub fn macro_sites(&self, base: u32) -> Vec<(u32, Macro)> {
        self.items
            .iter()
            .filter_map(|p| match &p.item {
                Item::Macro { mac, .. } => Some((base + p.offset as u32, *mac)),
                _ => None,
            })
            .collect()
    }

    /// Słowa wstawki dla adresu początku `base`; `var_addr` daje adres zmiennej z listy
    /// (`None` = błąd 13). Słowo rozkazu = kod | bity B i pośredniego | adres [G 351].
    pub fn assemble(
        &self,
        base: u32,
        var_addr: &dyn Fn(&str) -> Option<u32>,
    ) -> Result<Vec<u32>, SasError> {
        let mut out = Vec::with_capacity(self.len);
        for p in &self.items {
            match &p.item {
                Item::Words(w) => out.extend_from_slice(w),
                Item::Reserve(n) => out.resize(out.len() + n, 0),
                Item::Op { op, addr } => {
                    let v = self.resolve(addr, p, base, var_addr)?;
                    check_range(op, v).map_err(|m| SasError::new(13, p.line, m))?;
                    out.push(addr_word(op.word, v, addr));
                }
                Item::Macro { mac, args } => {
                    out.push(mac.marker());
                    for a in args {
                        let v = self.resolve(a, p, base, var_addr)?;
                        if !(0..ADDR_LIMIT).contains(&v) {
                            return Err(SasError::new(
                                13,
                                p.line,
                                format!("adres argumentu {} poza zakresem: {v}", mac.name()),
                            ));
                        }
                        out.push(addr_word(0, v, a));
                    }
                }
            }
        }
        debug_assert_eq!(out.len(), self.len);
        Ok(out)
    }
}
