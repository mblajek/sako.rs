//! Konwersje dziesiętne liczb ułamkowych: literał i dane `CZYTAJ` → `Flt48`,
//! `Flt48` → pole wydruku `DRUKUJ (a1,a2)` i `DRUKUJ (a1,a2,a3)`.
//!
//! Wszystko na liczbach całkowitych (własna mała wielka liczba `Big` na `Vec<u32>`),
//! bez `f64`. Literał jest przeliczany dokładnie i zaokrąglany raz, do 38 bitów
//! mantysy; wydruk rozwija wartość binarną do dokładnego rozwinięcia dziesiętnego
//! (mantysa · 2^e, e od −293 do 217).
//!
//! Źródła: 03 §3.1.1, §3.1.4, §11.1; 07 §2.3–2.6, §4.2–4.3, §5, §8.2–8.3.

use super::dbl::Dbl;
use super::flt48::{Flt48, Rounding, ROUNDING};
use super::int24::Int24;
use crate::hcode::HCode;

// ───────────────────────────── wielka liczba ─────────────────────────────

/// Liczba naturalna, słowa 32-bitowe od najmłodszego, bez zer na końcu wektora.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Big(Vec<u32>);

impl Big {
    fn from_u64(v: u64) -> Big {
        let mut b = Big(vec![v as u32, (v >> 32) as u32]);
        b.trim();
        b
    }

    fn from_u128(v: u128) -> Big {
        let mut b = Big(vec![
            v as u32,
            (v >> 32) as u32,
            (v >> 64) as u32,
            (v >> 96) as u32,
        ]);
        b.trim();
        b
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    fn mul_small(&mut self, m: u32) {
        let mut carry = 0u64;
        for w in &mut self.0 {
            let t = u64::from(*w) * u64::from(m) + carry;
            *w = t as u32;
            carry = t >> 32;
        }
        if carry != 0 {
            self.0.push(carry as u32);
        }
        self.trim();
    }

    fn add_small(&mut self, a: u32) {
        let mut carry = u64::from(a);
        for w in &mut self.0 {
            if carry == 0 {
                return;
            }
            let t = u64::from(*w) + carry;
            *w = t as u32;
            carry = t >> 32;
        }
        if carry != 0 {
            self.0.push(carry as u32);
        }
    }

    /// Dzieli przez `d` w miejscu, zwraca resztę.
    fn divmod_small(&mut self, d: u32) -> u32 {
        let mut rem = 0u64;
        for w in self.0.iter_mut().rev() {
            let cur = (rem << 32) | u64::from(*w);
            *w = (cur / u64::from(d)) as u32;
            rem = cur % u64::from(d);
        }
        self.trim();
        rem as u32
    }

    /// Mnoży przez `base^n`, porcjami mieszczącymi się w `u32`.
    fn mul_pow(&mut self, base: u32, mut n: u32, max_chunk: u32) {
        while n > 0 {
            let c = n.min(max_chunk);
            self.mul_small(base.pow(c));
            n -= c;
        }
    }

    /// Dzieli (część całkowita) przez `base^n`.
    fn div_pow(&mut self, base: u32, mut n: u32, max_chunk: u32) {
        while n > 0 {
            let c = n.min(max_chunk);
            self.divmod_small(base.pow(c));
            n -= c;
        }
    }

    fn bit_len(&self) -> u32 {
        match self.0.last() {
            None => 0,
            Some(&top) => (self.0.len() as u32 - 1) * 32 + (32 - top.leading_zeros()),
        }
    }

    fn bit(&self, i: u32) -> bool {
        self.0
            .get((i / 32) as usize)
            .is_some_and(|w| (w >> (i % 32)) & 1 == 1)
    }

    fn shl(&mut self, n: u32) {
        if self.is_zero() {
            return;
        }
        let words = (n / 32) as usize;
        let bits = n % 32;
        if bits != 0 {
            let mut carry = 0u32;
            for w in &mut self.0 {
                let t = (u64::from(*w) << bits) | u64::from(carry);
                *w = t as u32;
                carry = (t >> 32) as u32;
            }
            if carry != 0 {
                self.0.push(carry);
            }
        }
        if words > 0 {
            self.0.splice(0..0, std::iter::repeat_n(0, words));
        }
    }

    /// `self >> n` jako `u128` (wynik musi się mieścić).
    fn shr_u128(&self, n: u32) -> u128 {
        let mut r = 0u128;
        for i in 0..128 {
            if self.bit(n + i) {
                r |= 1 << i;
            }
        }
        r
    }

    /// Cyfry dziesiętne od najstarszej (puste dla zera).
    fn to_digits(&self) -> Vec<u8> {
        let mut t = self.clone();
        let mut out = Vec::new();
        while !t.is_zero() {
            let mut r = t.divmod_small(1_000_000_000);
            for _ in 0..9 {
                out.push((r % 10) as u8);
                r /= 10;
                if t.is_zero() && r == 0 {
                    break;
                }
            }
        }
        while out.last() == Some(&0) {
            out.pop();
        }
        out.reverse();
        out
    }
}

// ───────────────────────────── skaner zapisu ─────────────────────────────

/// Rozłożony zapis liczby dziesiętnej.
struct Scanned {
    neg: bool,
    /// Cyfry części całkowitej i ułamkowej razem.
    digits: Vec<u8>,
    frac_len: usize,
    has_dot: bool,
    has_exp: bool,
    /// Wykładnik dziesiętny ze znakiem (nasycany przy ±10^9).
    exp: i64,
}

/// Gramatyka: `[+|-] cyfry [. cyfry] [E [+|-] cyfry]`, łącznie co najmniej jedna cyfra
/// przed `E`; po `E` co najmniej jedna cyfra (03 §3.1.1, [G 24–25]). Bez spacji.
fn scan(b: &[u8]) -> Option<Scanned> {
    let mut i = 0;
    let mut neg = false;
    if let Some(&c @ (b'+' | b'-')) = b.get(i) {
        neg = c == b'-';
        i += 1;
    }
    let mut digits = Vec::new();
    while let Some(&c) = b.get(i).filter(|c| c.is_ascii_digit()) {
        digits.push(c - b'0');
        i += 1;
    }
    let mut has_dot = false;
    let mut frac_len = 0;
    if b.get(i) == Some(&b'.') {
        has_dot = true;
        i += 1;
        while let Some(&c) = b.get(i).filter(|c| c.is_ascii_digit()) {
            digits.push(c - b'0');
            frac_len += 1;
            i += 1;
        }
    }
    if digits.is_empty() {
        return None; // `.E2`, `.`, `+`
    }
    let mut has_exp = false;
    let mut exp = 0i64;
    if b.get(i) == Some(&b'E') {
        has_exp = true;
        i += 1;
        let mut eneg = false;
        if let Some(&c @ (b'+' | b'-')) = b.get(i) {
            eneg = c == b'-';
            i += 1;
        }
        let start = i;
        while let Some(&c) = b.get(i).filter(|c| c.is_ascii_digit()) {
            exp = (exp * 10 + i64::from(c - b'0')).min(1_000_000_000);
            i += 1;
        }
        if i == start {
            return None; // `+1.E`
        }
        if eneg {
            exp = -exp;
        }
    }
    if i != b.len() {
        return None;
    }
    Some(Scanned {
        neg,
        digits,
        frac_len,
        has_dot,
        has_exp,
        exp,
    })
}

// ───────────────────────── literał ułamkowy → Flt48 ─────────────────────────

/// Błąd literału ułamkowego (błąd translacji, 03 §3.1.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiteralError {
    /// Zła postać (brak kropki i wykładnika, `3,14`, `.E2`, `+1.E`…).
    Syntax,
    /// Wartość > (1−2^-38)·2^255 (`1.2 E 125`).
    Overflow,
    /// Wartość niezerowa < 2^-256 (`.1 E-100`) — to nie jest zero [G 25].
    Underflow,
}

/// Zaokrąglanie stałej do 38 bitów mantysy. // PO 1.1 — 03 §3.1.4: źródła nie
/// rozstrzygają obcięcia i zaokrąglenia; przyjmujemy tę samą politykę co dla wyników
/// działań (`flt48::ROUNDING`). Inną politykę dla stałych ustawia się w tej stałej.
const LITERAL_ROUNDING: Rounding = ROUNDING;

/// Wartość `±(cyfry) · 10^exp10` → (mantysa `bits`-bitowa znormalizowana, wykładnik `c`),
/// dokładnie, z jednym zaokrągleniem; wartość `mant · 2^(c−bits)`. `None` = zero.
/// `digits`: cyfry 0–9 od najstarszej (mogą być zera wiodące i końcowe).
fn decimal_to_parts(
    digits: &[u8],
    exp10: i64,
    bits: u32,
) -> Result<Option<(u128, i64)>, LiteralError> {
    let first = match digits.iter().position(|&d| d != 0) {
        None => return Ok(None),
        Some(p) => p,
    };
    let mut ds = &digits[first..];
    let mut exp10 = exp10;
    while let [rest @ .., 0] = ds {
        ds = rest;
        exp10 += 1;
    }
    // Rząd wielkości: wartość leży w [10^(order-1), 10^order).
    let order = ds.len() as i64 + exp10;
    if order > 80 {
        return Err(LiteralError::Overflow);
    }
    if order < -80 {
        return Err(LiteralError::Underflow);
    }
    let mut d = Big(Vec::new());
    for &x in ds {
        d.mul_small(10);
        d.add_small(u32::from(x));
    }
    // m · 2^b ≈ wartość, m ma co najmniej bits+2 bity; m = floor(dokładnej wartości / 2^b).
    let (mut m, b): (Big, i64);
    if exp10 >= 0 {
        d.mul_pow(10, exp10 as u32, 9);
        let s = (bits + 2).saturating_sub(d.bit_len());
        d.shl(s);
        m = d;
        b = -i64::from(s);
    } else {
        let k = (-exp10) as u32;
        // 5^k ma najwyżej 2,3219·k + 1 bitów.
        let need = bits + 2 + k * 2322 / 1000 + 1;
        let s = need.saturating_sub(d.bit_len());
        d.shl(s);
        d.div_pow(5, k, 13);
        m = d;
        b = -i64::from(s) - i64::from(k);
    }
    // Zaokrąglenie do `bits` bitów. Połówka w górę: decyduje pierwszy odrzucony bit
    // (floor ilorazu daje go dokładnie).
    let p = m.bit_len();
    let mut drop = p - bits;
    let mut q = m.shr_u128(drop);
    if LITERAL_ROUNDING == Rounding::HalfUp && m.bit(drop - 1) {
        q += 1;
    }
    if q == 1u128 << bits {
        q >>= 1;
        drop += 1;
    }
    m.0.clear();
    Ok(Some((q, b + i64::from(drop) + i64::from(bits))))
}

/// Wartość `±(cyfry) · 10^exp10` → `Flt48`, dokładnie, z jednym zaokrągleniem.
pub fn decimal_to_flt48(neg: bool, digits: &[u8], exp10: i64) -> Result<Flt48, LiteralError> {
    let Some((q, c)) = decimal_to_parts(digits, exp10, 38)? else {
        return Ok(Flt48::ZERO);
    };
    if c > 255 {
        return Err(LiteralError::Overflow);
    }
    if c < -255 {
        return Err(LiteralError::Underflow);
    }
    Ok(Flt48::from_parts(neg, q as u64, c as i32).expect("mantysa i wykładnik w zakresie"))
}

/// Wartość `±(cyfry) · 10^exp10` → `Dbl` (84 bity mantysy), dokładnie, z jednym zaokrągleniem
/// (`LITERAL_ROUNDING`, PO 1.12) [G 314–315].
pub fn decimal_to_dbl(neg: bool, digits: &[u8], exp10: i64) -> Result<Dbl, LiteralError> {
    let Some((q, c)) = decimal_to_parts(digits, exp10, 84)? else {
        return Ok(Dbl::ZERO);
    };
    if c > 255 {
        return Err(LiteralError::Overflow);
    }
    if c < -255 {
        return Err(LiteralError::Underflow);
    }
    Ok(Dbl::from_parts(neg, q, c as i32).expect("mantysa i wykładnik w zakresie"))
}

/// Liczba dwuprecyzyjna z tekstu jak literał ułamkowy, ale zapis bez kropki i bez `E`
/// (`12`) też jest dopuszczony (dane `CZD`, [G 315]).
pub fn parse_dbl_literal(s: &str) -> Result<Dbl, LiteralError> {
    let cleaned: Vec<u8> = s.bytes().filter(|&c| c != b' ').collect();
    let sc = scan(&cleaned).ok_or(LiteralError::Syntax)?;
    decimal_to_dbl(sc.neg, &sc.digits, sc.exp - sc.frac_len as i64)
}

/// Literał ułamkowy z programu: `[+|-] cyfry z jedną kropką [E wykładnik]` albo
/// całkowita z wykładnikiem (`7E+3`). Spacje w zapisie są nieistotne (`-.123 E-2`)
/// [G 22–25], 03 §3.1.1, §11.1 T4–T5. Zapis bez kropki i bez `E` (`1`) jest błędny
/// jako ułamkowy (to literał całkowity) [G 25].
// PO 4.12 — część całkowita przed `E` bez kropki (`99999999E0`) nie jest ograniczona
// do 8 388 607; zakres wyznacza tylko zakres liczby ułamkowej.
pub fn parse_flt_literal(s: &str) -> Result<Flt48, LiteralError> {
    let cleaned: Vec<u8> = s.bytes().filter(|&c| c != b' ').collect();
    let sc = scan(&cleaned).ok_or(LiteralError::Syntax)?;
    if !sc.has_dot && !sc.has_exp {
        return Err(LiteralError::Syntax);
    }
    decimal_to_flt48(sc.neg, &sc.digits, sc.exp - sc.frac_len as i64)
}

// ───────────────────────────── dane CZYTAJ ─────────────────────────────

/// Błąd danych `CZYTAJ`: kod wykonania `BC` (błędna postać liczby) [G 387].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataError {
    Bc,
}

impl DataError {
    /// Dwuliterowy kod błędu z Dodatku H [G 387].
    pub fn code(self) -> HCode {
        HCode::Bc
    }
}

/// Jedna liczba przeczytana z danych.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataNumber {
    Int(Int24),
    Flt(Flt48),
}

impl DataNumber {
    /// Do zmiennej ułamkowej: całkowita jest sprowadzana do ułamkowej [G 129].
    pub fn to_flt(self) -> Flt48 {
        match self {
            DataNumber::Int(i) => Flt48::from_int24(i),
            DataNumber::Flt(f) => f,
        }
    }

    /// Do zmiennej całkowitej: tylko liczba całkowita [G 129]; ułamkowa to `BC`.
    // PO 4.12 — kod błędu dla ułamkowej w zmiennej całkowitej nie jest podany.
    pub fn to_int(self) -> Result<Int24, DataError> {
        match self {
            DataNumber::Int(i) => Ok(i),
            DataNumber::Flt(_) => Err(DataError::Bc),
        }
    }
}

/// Parsuje jeden token danych `CZYTAJ` (bez spacji: spacja jest separatorem, nie może
/// być wewnątrz liczby ani między znakiem a cyframi [G 130], 07 §4.2).
/// Postać liczby jak w programie [G 130]: całkowita (cyfry, bez kropki i `E`,
/// ≤ 8 388 607, `-0` dozwolone) albo ułamkowa. Każdy błąd składni i zakresu to `BC`
/// [G 387], 07 §5. // PO 4.5 — token kończy się na separatorze; reszta zapisów
/// (`1.5E`, `*`) to `BC` (`*` zamiast liczby to w maszynie `NG`: rozpoznaje je wołający).
pub fn parse_data_number(tok: &str) -> Result<DataNumber, DataError> {
    let sc = scan(tok.as_bytes()).ok_or(DataError::Bc)?;
    if sc.has_dot || sc.has_exp {
        return decimal_to_flt48(sc.neg, &sc.digits, sc.exp - sc.frac_len as i64)
            .map(DataNumber::Flt)
            .map_err(|_| DataError::Bc);
    }
    let sig = sc.digits.iter().skip_while(|&&d| d == 0);
    let mut v: u32 = 0;
    for (n, &d) in sig.enumerate() {
        if n >= 7 {
            return Err(DataError::Bc);
        }
        v = v * 10 + u32::from(d);
    }
    if v > 8_388_607 {
        return Err(DataError::Bc);
    }
    let w = if sc.neg { 0x80_0000 | v } else { v };
    Ok(DataNumber::Int(Int24::from_word(w)))
}

/// Liczba z danych dla zmiennej ułamkowej (całkowita lub ułamkowa).
pub fn read_flt(tok: &str) -> Result<Flt48, DataError> {
    parse_data_number(tok).map(DataNumber::to_flt)
}

/// Liczba z danych dla zmiennej całkowitej (ułamkowa to `BC`).
pub fn read_int(tok: &str) -> Result<Int24, DataError> {
    parse_data_number(tok)?.to_int()
}

// ───────────────────────────── wydruk ─────────────────────────────

/// Liczba cyfr znaczących brana pod uwagę przy wydruku [G 114], 07 §8.3 (a).
// PO 4.1, 4.12 — hipoteza 07 §8.3 (a): wartość najpierw do N cyfr znaczących (połówka
// w górę), potem do `a2` miejsc. 07 podaje N = 12, ale błąd 38-bitowej mantysy sięga
// 3,6e-12 względnie: przy 12 cyframi `3.15` daje `3.14999999999`, `(a2=1)` → `3.1`
// wbrew [G 114]. N = 11 spełnia wszystkie przykłady 07 §7.2–7.4.
const SIGNIFICANT_DIGITS: i64 = 11;
/// Maksymalna wartość parametru `a1`, `a2` [G 111, 114].
const MAX_PARAM: u32 = 50;
/// Zabezpieczenie pętli doboru potęgi dziesięciu.
const MAX_SCALE: i32 = 400;

/// Błąd użycia `DRUKUJ` [G 117], 07 §2.5; maszyna nie opisuje reakcji (PO 4.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrintError {
    /// `a3 < 0`, `a3 > a1 + a2` albo `a3 > 12` [G 116–117].
    SignificantOutOfRange,
    /// `a1 = a2 = 0` jest niedozwolone [G 114].
    NoFieldDigits,
    /// `DRD`: `|I| + |J| > 40` [G 319].
    FieldTooWide,
}

/// Dziesiętna wartość nieujemna `0.d1d2… · 10^dp`; puste `digits` = zero.
#[derive(Clone, Debug)]
struct Dec {
    digits: Vec<u8>,
    dp: i64,
}

impl Dec {
    /// Dokładne rozwinięcie dziesiętne `|x|`.
    fn exact(x: Flt48) -> Dec {
        let (_, mant, exp) = x.to_parts();
        if mant == 0 {
            return Dec {
                digits: Vec::new(),
                dp: 0,
            };
        }
        let e = exp - 38;
        let mut b = Big::from_u64(mant);
        let (digits, dp);
        if e >= 0 {
            b.shl(e as u32);
            digits = b.to_digits();
            dp = digits.len() as i64;
        } else {
            let k = (-e) as u32;
            b.mul_pow(5, k, 13); // m·2^-k = m·5^k / 10^k
            digits = b.to_digits();
            dp = digits.len() as i64 - i64::from(k);
        }
        let mut d = Dec { digits, dp };
        d.normalize();
        d
    }

    /// Dokładne rozwinięcie dziesiętne `|x|` liczby dwuprecyzyjnej.
    fn exact_dbl(x: Dbl) -> Dec {
        let (_, mant, exp) = x.to_parts();
        if mant == 0 {
            return Dec {
                digits: Vec::new(),
                dp: 0,
            };
        }
        let e = exp - 84;
        let mut b = Big::from_u128(mant);
        let (digits, dp);
        if e >= 0 {
            b.shl(e as u32);
            digits = b.to_digits();
            dp = digits.len() as i64;
        } else {
            let k = (-e) as u32;
            b.mul_pow(5, k, 13);
            digits = b.to_digits();
            dp = digits.len() as i64 - i64::from(k);
        }
        let mut d = Dec { digits, dp };
        d.normalize();
        d
    }

    fn normalize(&mut self) {
        while self.digits.last() == Some(&0) {
            self.digits.pop();
        }
        if self.digits.is_empty() {
            self.dp = 0;
        }
    }

    fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    /// Zaokrągla (połówka w górę) do `keep` pierwszych cyfr rozwinięcia.
    fn round_keep(&mut self, keep: i64) {
        if keep >= self.digits.len() as i64 {
            return;
        }
        if keep < 0 {
            self.digits.clear();
            self.normalize();
            return;
        }
        let keep = keep as usize;
        let up = self.digits[keep] >= 5;
        self.digits.truncate(keep);
        if up {
            let mut i = keep;
            let mut done = false;
            while i > 0 {
                i -= 1;
                if self.digits[i] == 9 {
                    self.digits[i] = 0;
                } else {
                    self.digits[i] += 1;
                    done = true;
                    break;
                }
            }
            if !done {
                self.digits = vec![1];
                self.dp += 1;
            }
        }
        self.normalize();
    }

    /// Zaokrągla do `a2` miejsc po kropce.
    fn round_places(&mut self, a2: i64) {
        let keep = self.dp + a2;
        self.round_keep(keep);
    }

    fn digit(&self, i: i64) -> u8 {
        if i < 0 {
            0
        } else {
            self.digits.get(i as usize).copied().unwrap_or(0)
        }
    }

    /// Część całkowita bez zer wiodących (pusta dla 0) i `a2` cyfr ułamka.
    fn split(&self, a2: i64) -> (String, String) {
        let ip = (0..self.dp.max(0))
            .map(|i| char::from(b'0' + self.digit(i)))
            .collect();
        let fp = (0..a2)
            .map(|j| char::from(b'0' + self.digit(self.dp + j)))
            .collect();
        (ip, fp)
    }
}

/// Pole liczby: znak, część całkowita, kropka i ułamek, dosunięte do prawej (07 §2.3).
fn field(neg: bool, ip: &str, fp: &str, a1: usize, a2: usize) -> String {
    let ip = if ip.is_empty() && a1 >= 1 { "0" } else { ip };
    let mut s = String::new();
    s.push(if neg { '-' } else { '+' });
    s.push_str(ip);
    if a2 > 0 {
        s.push('.');
        s.push_str(fp);
    }
    let w = if a2 > 0 { a1 + a2 + 2 } else { a1 + 1 };
    format!("{s:>w$}")
}

fn significant(ip: &str, fp: &str) -> usize {
    ip.chars()
        .chain(fp.chars())
        .skip_while(|&c| c == '0')
        .count()
}

/// Pole wykładnika: `E`, znak, 1–2 cyfry, dopełnione spacjami do 4 znaków [G 116].
fn exp_field(sign: char, k: i32) -> String {
    format!("{:<4}", format!("E{sign}{k}"))
}

/// Wykładnik dopisany do pola liczby.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exp {
    /// Brak pola wykładnika (`DRUKUJ (a1,a2)`, liczba się mieści).
    None,
    /// Cztery spacje (a3 podane, wykładnik niepotrzebny).
    Blank,
    /// `E-k` (wartość pomnożona przez 10^k).
    Minus(i32),
    /// `E+k` (wartość podzielona przez 10^k).
    Plus(i32),
}

/// Ułożenie cyfr: część całkowita bez zer wiodących, ułamek `a2` cyfr, wykładnik.
struct Laid {
    ip: String,
    fp: String,
    exp: Exp,
}

/// Wspólny algorytm 07 §8.2 dla `v` już zaokrąglonego do N cyfr znaczących.
fn layout(v: &Dec, a1u: usize, a2u: usize, a3: Option<i32>) -> Laid {
    let places = a2u as i64;
    // Wartość v·10^shift zaokrąglona do a2 miejsc.
    let render = |shift: i64| -> (String, String) {
        let mut d = v.clone();
        if !d.is_zero() {
            d.dp += shift;
        }
        d.round_places(places);
        d.split(places)
    };

    let (ip, fp) = render(0);
    if ip.len() <= a1u {
        // Mieści się. Za mało cyfr znaczących → mnożenie przez 10^k [G 116, p. 2].
        if let Some(a3) = a3.filter(|&a| a > 0) {
            if !v.is_zero() && significant(&ip, &fp) < a3 as usize {
                for k in 1..=MAX_SCALE {
                    let (ip2, fp2) = render(i64::from(k));
                    if ip2.len() <= a1u && significant(&ip2, &fp2) >= a3 as usize {
                        return Laid {
                            ip: ip2,
                            fp: fp2,
                            exp: Exp::Minus(k),
                        };
                    }
                }
            }
        }
        let exp = if a3.is_some() { Exp::Blank } else { Exp::None };
        return Laid { ip, fp, exp };
    }
    // Za duża: dzielenie przez minimalne 10^k [G 114, 116 p. 1]; także przy (a1,a2).
    for k in 1..=MAX_SCALE {
        let (ip2, fp2) = render(-i64::from(k));
        if ip2.len() <= a1u {
            return Laid {
                ip: ip2,
                fp: fp2,
                exp: Exp::Plus(k),
            };
        }
    }
    unreachable!("wartość ułamkowa < 10^78 mieści się po co najwyżej 80 dzieleniach")
}

fn format_real(x: Flt48, a1: i32, a2: i32, a3: Option<i32>) -> Result<String, PrintError> {
    let a1u = a1.unsigned_abs().min(MAX_PARAM) as usize;
    let a2u = a2.unsigned_abs().min(MAX_PARAM) as usize;
    if a1u == 0 && a2u == 0 {
        return Err(PrintError::NoFieldDigits);
    }
    if let Some(a3) = a3 {
        if !(0..=12).contains(&a3) || a3 as usize > a1u + a2u {
            return Err(PrintError::SignificantOutOfRange);
        }
    }
    let neg = x.is_negative();
    let mut v = Dec::exact(x.abs());
    v.round_keep(SIGNIFICANT_DIGITS);
    let l = layout(&v, a1u, a2u, a3);
    let mut out = field(neg, &l.ip, &l.fp, a1u, a2u);
    match l.exp {
        Exp::None => {}
        Exp::Blank => out.push_str("    "),
        Exp::Minus(k) => out.push_str(&exp_field('-', k)),
        Exp::Plus(k) => out.push_str(&exp_field('+', k)),
    }
    Ok(out)
}

/// `DRUKUJ (a1,a2) : x` — pole stałoprzecinkowe (07 §2.3, §8.2).
///
/// Znak `+`/`-` zawsze; pole `a1+a2+2` znaków (`a1+1` przy `a2 = 0`, bez kropki),
/// spacje z lewej przed znakiem. Część całkowita po zaokrągleniu dłuższa niż `a1`
/// → postać wykładnicza z polem `E±k` (4 znaki) [G 114–115]. Liczba za mała
/// nie przechodzi na postać wykładniczą (`+0.00`) [G 114]. `|a1|`, `|a2|` przycięte do 50.
// PO 4.6 — liczba ujemna zaokrąglona do zera zachowuje `-` (`-0.00`); zero ma `+`.
pub fn format_fixed(x: Flt48, a1: i32, a2: i32) -> Result<String, PrintError> {
    format_real(x, a1, a2, None)
}

/// `DRUKUJ (a1,a2,a3) : x` — pole zmiennoprzecinkowe (07 §2.4, §8.2): pole jak w
/// `format_fixed` plus 4 znaki: wykładnik `E±k␣` albo cztery spacje [G 115–117].
/// `a3` (cyfry znaczące) musi spełniać `0 ≤ a3 ≤ min(a1+a2, 12)` [G 116], inaczej błąd
/// użycia (07 §2.5; maszyna nie opisuje reakcji — PO 4.6).
pub fn format_float(x: Flt48, a1: i32, a2: i32, a3: i32) -> Result<String, PrintError> {
    format_real(x, a1, a2, Some(a3))
}

/// Liczba cyfr znaczących brana pod uwagę przy wydruku liczby dwuprecyzyjnej (`DRD`).
// PO 1.12: G 314 podaje dokładność 25 cyfr, G 319 „co najwyżej 27 cyfr znaczących, resztę
// zerami”. 84 bity dają błąd względny do 5,2e-26; przy 24 cyfrach znaczących `3.15` drukuje się
// jako `3.15` (przy 25 mogłoby wyjść `3.1499…`). Analogicznie do `SIGNIFICANT_DIGITS` (PO 4.1).
pub const DBL_SIGNIFICANT_DIGITS: i64 = 24;
/// Największe `|I| + |J|` w `DRD` [G 319].
const DRD_MAX_FIELD: usize = 40;

/// `DRD (*A, I, J, K, S)` [G 316–319], 03 §8.4: wydruk liczby dwuprecyzyjnej wg algorytmu
/// `DRUKUJ` (07 §8.2) z `a1 = |I|`, `a2 = |J|`, `a3 = |K|`.
///
/// Znaki parametrów: `I < 0`: spacja zamiast `+` przed liczbą dodatnią; `J < 0`: brak miejsca
/// na znak, zera wiodące zamiast spacji, minus „w środku” (na pozycji tuż przed pierwszą cyfrą);
/// `K < 0`: spacja zamiast `+` przed dodatnim wykładnikiem. `K = 0`: jak `DRUKUJ (a1,a2)`.
/// `s`: 48 bitów układu spacji, bit `p` (od najstarszego) = spacja wstawiona za `p`-tym znakiem
/// pola liczby (znak liczby ma numer 0, kropka też jest liczona) — rekonstrukcja z przykładu
/// G 319 (`5040.0…` → `+␣12␣3.46␣`), PO 1.12.
pub fn format_dbl(x: Dbl, i: i32, j: i32, k: i32, s: u64) -> Result<String, PrintError> {
    let a1u = i.unsigned_abs() as usize;
    let a2u = j.unsigned_abs() as usize;
    if a1u == 0 && a2u == 0 {
        return Err(PrintError::NoFieldDigits);
    }
    if a1u + a2u > DRD_MAX_FIELD {
        return Err(PrintError::FieldTooWide);
    }
    if k.unsigned_abs() as usize > a1u + a2u {
        return Err(PrintError::SignificantOutOfRange);
    }
    let neg = x.is_negative();
    let mut v = Dec::exact_dbl(x.abs());
    v.round_keep(DBL_SIGNIFICANT_DIGITS);
    let a3 = (k != 0).then_some(k.abs());
    let l = layout(&v, a1u, a2u, a3);
    let mut body = String::new();
    let ip = if l.ip.is_empty() && a1u >= 1 {
        "0"
    } else {
        &l.ip
    };
    let mut head = String::new();
    if j < 0 {
        // Zera wiodące, minus zajmuje pozycję przed pierwszą cyfrą.
        let mut digits = format!("{ip:0>a1u$}");
        if neg {
            if ip.len() < a1u {
                digits.replace_range(a1u - ip.len() - 1..a1u - ip.len(), "-");
            } else {
                head.push('-');
            }
        }
        body.push_str(&head);
        body.push_str(&digits);
    } else {
        body.push(if neg {
            '-'
        } else if i < 0 {
            ' '
        } else {
            '+'
        });
        body.push_str(ip);
    }
    if a2u > 0 {
        body.push('.');
        body.push_str(&l.fp);
    }
    let width = if j < 0 {
        a1u + if a2u > 0 { a2u + 1 } else { 0 }
    } else {
        a1u + 1 + if a2u > 0 { a2u + 1 } else { 0 }
    };
    let body = format!("{body:>width$}");
    let mut out = String::new();
    for (p, c) in body.chars().enumerate() {
        out.push(c);
        if p < 48 && (s >> (47 - p)) & 1 == 1 {
            out.push(' ');
        }
    }
    let ek = |sign_plus: char, n: i32| format!("{:<4}", format!("E{sign_plus}{n}"));
    match l.exp {
        Exp::None => {}
        Exp::Blank => out.push_str("    "),
        Exp::Minus(n) => out.push_str(&ek('-', n)),
        Exp::Plus(n) => out.push_str(&ek(if k < 0 { ' ' } else { '+' }, n)),
    }
    Ok(out)
}

// ───────────────────────────── testy ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn lit(s: &str) -> Flt48 {
        parse_flt_literal(s).unwrap_or_else(|e| panic!("{s}: {e:?}"))
    }

    fn fixed(s: &str, a1: i32, a2: i32) -> String {
        format_fixed(lit(s), a1, a2).unwrap()
    }

    fn float(s: &str, a1: i32, a2: i32, a3: i32) -> String {
        format_float(lit(s), a1, a2, a3).unwrap()
    }

    /// Spacje widoczne jako `␣`, jak w tabelach 07 §7.
    fn vis(s: &str) -> String {
        s.replace(' ', "␣")
    }

    fn octal_words(w1: u32, w2: u32) -> (u32, u32) {
        (w1, w2)
    }

    // ── 03 §11.1 ──

    #[test]
    fn t4_valid_fractional_literals() {
        // 03 §11.1 T4 [G 25]
        for s in [
            "+0.",
            "-0.",
            "19876.01",
            ".1234",
            "-.123 E-2",
            "7.0E+0",
            "+7.0E3",
            "7.0E+003",
            "7E+3",
        ] {
            assert!(parse_flt_literal(s).is_ok(), "{s}");
        }
        assert!(lit("+0.").is_zero() && lit("-0.").is_zero());
        assert_eq!(lit("-0.").to_words(), Flt48::ZERO.to_words());
        // `7E+3` = 7000.; cztery zapisy po G 25 są równe
        let k7000 = Flt48::from_int24(Int24::try_from_i32(7000).unwrap());
        for s in ["7.0E+3", "+7.0E3", "7.0E+003", "7E+3", "7000.", "7 000."] {
            assert_eq!(lit(s).to_words(), k7000.to_words(), "{s}");
        }
        assert_eq!(lit("7.0E+0").to_words(), lit("7.").to_words());
        // `-.123 E-2` = −0.00123, spacje przy E nieistotne
        assert_eq!(lit("-.123 E-2").to_words(), lit("-.00123").to_words());
        assert_eq!(lit("-.123 E-2").to_words(), lit("-.123E-2").to_words());
        assert!(lit("-.123 E-2").is_negative());
        let r = lit("19876.01").to_f64();
        assert!((r - 19876.01).abs() < 1e-8);
        // SB 13: `+2.18E 4`, `-2.18E-2`, `+.218E+2`
        assert_eq!(lit("+2.18E 4").to_words(), lit("21800.").to_words());
        assert_eq!(lit("+.218E+2").to_words(), lit("21.8").to_words());
    }

    #[test]
    fn t5_invalid_fractional_literals() {
        // 03 §11.1 T5 [G 25]
        assert_eq!(parse_flt_literal("1"), Err(LiteralError::Syntax));
        assert_eq!(parse_flt_literal("3,14"), Err(LiteralError::Syntax));
        assert_eq!(parse_flt_literal("1.2 E 125"), Err(LiteralError::Overflow));
        assert_eq!(parse_flt_literal(".1 E-100"), Err(LiteralError::Underflow));
        assert_eq!(parse_flt_literal(".E2"), Err(LiteralError::Syntax));
        assert_eq!(parse_flt_literal("+1.E"), Err(LiteralError::Syntax));
        assert_eq!(parse_flt_literal("1.2.3"), Err(LiteralError::Syntax));
        assert_eq!(parse_flt_literal(""), Err(LiteralError::Syntax));
        assert_eq!(parse_flt_literal("."), Err(LiteralError::Syntax));
    }

    #[test]
    fn t15_encoding_matches_g29() {
        // 03 §11.1/11.2 T15 [G 29]: słowa oktalne
        assert_eq!(lit("0.5").to_words(), octal_words(0o2000_0000, 0));
        assert_eq!(lit("-0.5").to_words(), octal_words(0o6000_0000, 0));
        assert_eq!(lit("2.").to_words(), octal_words(0o2000_0000, 2));
        assert_eq!(
            lit("0.125").to_words(),
            octal_words(0o2000_0000, 0o4000_0002)
        );
        // 0.1 = 3146.3146.5463.1403 (G 29)
        let (w1, w2) = lit("0.1").to_words();
        assert_eq!(w1, 0o3146_3146);
        assert_eq!(w2, 0o5463_1403);
        // T16: zero
        assert_eq!(lit("+0.").to_words(), (0, 0o4000_0377));
    }

    #[test]
    fn literal_range_limits() {
        // 03 §3.1.2: granice zakresu [G 24]
        // (1−2^-38)·2^255 = 2^255 − 2^217
        let max =
            lit("57896044618447473128448378130948117871267651468182491828927693781447942864896.");
        assert_eq!(max.to_words(), Flt48::MAX.to_words());
        // dokładna wartość 2^255 nie mieści się (mantysa 1/2 · 2^256)
        let two255 =
            "57896044618658097711785492504343953926634992332820282019728792003956564819968.";
        assert_eq!(parse_flt_literal(two255), Err(LiteralError::Overflow));
        // 2^-256 ≈ 8.636168555094445E-78 jest najmniejszą dodatnią
        let min = lit("8.6361685550944446253863518628003995711160003644362813850237034701E-78");
        assert_eq!(min.to_words(), Flt48::MIN_POSITIVE.to_words());
        assert_eq!(parse_flt_literal("1E-79"), Err(LiteralError::Underflow));
        // wykładnik absurdalny: bez przepełnienia licznika
        assert_eq!(
            parse_flt_literal("1E99999999999999999999"),
            Err(LiteralError::Overflow)
        );
        assert_eq!(
            parse_flt_literal("1E-99999999999999999999"),
            Err(LiteralError::Underflow)
        );
        assert!(lit("0E99999999999999999999").is_zero());
        // wiele cyfr
        let long = format!("0.{}1", "0".repeat(70));
        assert!(parse_flt_literal(&long).is_ok());
    }

    #[test]
    fn literal_rounding_is_nearest_half_up() {
        // 03 §3.1.4: dokładna wartość 1 + 2^-37 + 2^-39: mantysa 38 bitów (1 = 0.5·2^1,
        // ulp = 2^-37), reszta 2^-39 = ćwierć ulp → w dół; 3/4 ulp → w górę.
        let ulp = 2f64.powi(-37);
        // 1 + 2^-38 (dokładnie pół ulp) → w górę (połówka w górę)
        let h = lit("1.00000000000363797880709171295166015625");
        assert!((h.to_f64() - (1.0 + ulp)).abs() < 1e-30);
        // tuż poniżej połówki → w dół
        let below = lit("1.00000000000363797880709171295166015624");
        assert_eq!(below.to_words(), Flt48::ONE.to_words());
    }

    // ── dane CZYTAJ: 07 §4.2–4.3, §5; 03 §11.1 T1–T3 ──

    fn int(tok: &str) -> i32 {
        read_int(tok).unwrap().to_i32()
    }

    #[test]
    fn data_integers_t1_t2() {
        // T1/T2 [G 22–23], liczby bez spacji
        assert_eq!(int("0"), 0);
        assert_eq!(int("91"), 91);
        assert_eq!(int("8388607"), 8_388_607);
        assert_eq!(int("+025"), 25);
        assert_eq!(int("00000000025"), 25);
        assert_eq!(int("-91"), -91);
        assert_eq!(int("-8388607"), -8_388_607);
        assert_eq!(int("-0015"), -15);
        // `-0` dozwolone [G 23]; wzorzec słowa zachowany
        let m0 = read_int("-0").unwrap();
        assert!(m0.is_zero());
        assert_eq!(m0.to_word(), 0x80_0000);
    }

    #[test]
    fn data_invalid_t3_and_spaces() {
        // T3 [G 23] jako całkowite: `25.`, `.123`, `2,5`, `8 388 608`, `-8 388 608`
        assert_eq!(read_int("25."), Err(DataError::Bc));
        assert_eq!(read_int(".123"), Err(DataError::Bc));
        assert_eq!(read_int("2,5"), Err(DataError::Bc));
        assert_eq!(read_int("8388608"), Err(DataError::Bc));
        assert_eq!(read_int("-8388608"), Err(DataError::Bc));
        assert_eq!(read_int("99999999999"), Err(DataError::Bc));
        // spacja w liczbie / między znakiem a cyframi: w danych to dwa tokeny [G 130]
        assert_eq!(parse_data_number("8 388 607"), Err(DataError::Bc));
        assert_eq!(parse_data_number("+ 025"), Err(DataError::Bc));
        assert_eq!(parse_data_number("- 3.1"), Err(DataError::Bc));
        // niepełne postacie (07 §9 p. 8): `1.5E`, `*`, pusty
        assert_eq!(parse_data_number("1.5E"), Err(DataError::Bc));
        assert_eq!(parse_data_number("*"), Err(DataError::Bc));
        assert_eq!(parse_data_number(""), Err(DataError::Bc));
        assert_eq!(DataError::Bc.code(), HCode::Bc);
        // poza zakresem ułamkowej: też BC
        assert_eq!(parse_data_number("1.2E125"), Err(DataError::Bc));
        assert_eq!(parse_data_number(".1E-100"), Err(DataError::Bc));
    }

    #[test]
    fn data_example1_g130() {
        // 07 §4.3 przykład 1 [G 130]: A = 1.7, B = 14 → 14., C = -7.2E-4
        let a = read_flt("1.7").unwrap();
        assert!((a.to_f64() - 1.7).abs() < 1e-11);
        assert_eq!(a.to_words(), lit("1.7").to_words());
        let b = read_flt("14").unwrap();
        assert_eq!(b.to_words(), lit("14.").to_words());
        let c = read_flt("-7.2E-4").unwrap();
        assert!((c.to_f64() + 7.2e-4).abs() < 1e-14);
        assert_eq!(c.to_words(), lit("-7.2E-4").to_words());
    }

    #[test]
    fn data_example2_g131() {
        // 07 §4.3 przykład 2 [G 131]
        assert!((read_flt("123.4").unwrap().to_f64() - 123.4).abs() < 1e-9);
        assert_eq!(int("1"), 1);
        assert_eq!(int("-2"), -2);
        assert_eq!(int("3"), 3);
        assert_eq!(int("+4"), 4);
        for (t, v) in [("1.1", 1.1), ("1.2", 1.2), ("1.3", 1.3), ("-1.4", -1.4)] {
            assert!((read_flt(t).unwrap().to_f64() - v).abs() < 1e-11, "{t}");
        }
        assert_eq!(int("12"), 12);
        // `B = 12` daje 12.
        assert_eq!(read_flt("12").unwrap().to_words(), lit("12.").to_words());
        // -0 w zmiennej ułamkowej → zero
        assert!(read_flt("-0").unwrap().is_zero());
    }

    #[test]
    fn data_example3_g131_and_conversions() {
        // 07 §4.3 przykład 3/4: `7.3`, `1.2`, `4.4` (kolejność, nie komentarze)
        assert_eq!(read_flt("7.3").unwrap().to_words(), lit("7.3").to_words());
        // ułamkowa do zmiennej całkowitej: błąd BC [G 129]
        assert_eq!(read_int("7.3"), Err(DataError::Bc));
        assert_eq!(read_int("1E3"), Err(DataError::Bc));
        assert!(matches!(parse_data_number("7"), Ok(DataNumber::Int(_))));
        assert!(matches!(parse_data_number("7."), Ok(DataNumber::Flt(_))));
    }

    // ── 07 §7.2 DRUKUJ (a1,a2) ──

    #[test]
    fn f1_f11_fixed() {
        // 07 §7.2 [G 114–115]
        assert_eq!(vis(&fixed("24.789", 3, 2)), "␣+24.79"); // F1
        assert_eq!(vis(&fixed("-1.744", 3, 2)), "␣␣-1.74"); // F2
        assert_eq!(vis(&fixed("0.002", 3, 2)), "␣␣+0.00"); // F3
        assert_eq!(vis(&fixed("24.789", 3, 0)), "␣+25"); // F4
        assert_eq!(vis(&fixed("0.02", 0, 3)), "+.020"); // F5 (druk G ma o spację za dużo, 07 §2.8)
        let f6 = fixed("-3.15", 20, 1); // F6
        assert_eq!(f6, format!("{}-3.2", " ".repeat(19)));
        assert_eq!(f6.len(), 23);
        let seven = Flt48::from_int24(Int24::try_from_i32(7).unwrap());
        assert_eq!(vis(&format_fixed(seven, 3, 2).unwrap()), "␣␣+7.00"); // F7
                                                                         // F8: (5 + PWK(5*5 - 4*1*6))/2 = (5 + 1)/2 = 3 → ułamkowe 3.
        assert_eq!(vis(&fixed("3.", 4, 2)), "␣␣␣+3.00");
        assert_eq!(vis(&fixed("23.7", 1, 2)), "+2.37E+1␣"); // F9
        assert_eq!(fixed("23.7", 1, 2).len(), 9);
        assert_eq!(vis(&fixed("9.995", 1, 2)), "+1.00E+1␣"); // F10
        assert_eq!(vis(&fixed("-7.2E-4", 3, 3)), "␣␣-0.001"); // F11
    }

    #[test]
    fn fixed_rounding_edges() {
        // 07 §2.3 p. 5, §8.3: połówki dziesiętne zapisane literałem
        assert_eq!(fixed("3.15", 3, 1).trim(), "+3.2");
        assert_eq!(fixed("-3.15", 3, 1).trim(), "-3.2");
        assert_eq!(fixed("9.995", 3, 2).trim(), "+10.00");
        assert_eq!(fixed("0.5", 3, 0).trim(), "+1");
        assert_eq!(fixed("0.4999", 3, 0).trim(), "+0");
        assert_eq!(vis(&fixed("99.5", 2, 0)), "+10E+1␣");
    }

    #[test]
    fn fixed_zero_and_negative_zero() {
        // 07 §2.3 p. 3; PO 4.6: ujemna zaokrąglona do zera zachowuje `-`
        assert_eq!(vis(&format_fixed(Flt48::ZERO, 3, 2).unwrap()), "␣␣+0.00");
        assert_eq!(vis(&fixed("-0.002", 3, 2)), "␣␣-0.00");
        assert_eq!(vis(&format_fixed(Flt48::ZERO, 0, 2).unwrap()), "+.00");
    }

    #[test]
    fn fixed_errors() {
        // 07 §2.3: a1 = a2 = 0 niedozwolone [G 114]
        assert_eq!(
            format_fixed(Flt48::ONE, 0, 0),
            Err(PrintError::NoFieldDigits)
        );
        // 07 §2.2: |a1|, |a2| przycinane do 50; znak nieistotny
        let s = format_fixed(Flt48::ONE, 100, -1).unwrap();
        assert_eq!(s.len(), 50 + 1 + 1 + 2 - 1 + 1 - 1);
        assert!(s.ends_with("+1.0"));
    }

    // ── 07 §7.3 DRUKUJ (a1,a2,a3) ──

    #[test]
    fn e1_e5_float() {
        // 07 §7.3 [G 117]
        assert_eq!(vis(&float("12345.67", 3, 2, 4)), "+123.46E+2␣"); // E1
        assert_eq!(vis(&float("0.1234567", 3, 2, 4)), "␣+12.35E-2␣"); // E2
        assert_eq!(vis(&float("123.4567", 4, 2, 4)), "␣+123.46␣␣␣␣"); // E3
                                                                      // E4: +12345, -12, 1 jako ułamkowe
        let e4 = [lit("12345."), lit("-12."), lit("1.")]
            .iter()
            .map(|&x| format_float(x, 3, 2, 4).unwrap())
            .collect::<String>();
        assert_eq!(vis(&e4), "+123.45E+2␣␣-12.00␣␣␣␣␣+10.00E-1␣");
        assert_eq!(vis(&float("0.002", 3, 2, 0)), "␣␣+0.00␣␣␣␣"); // E5
    }

    #[test]
    fn e6_usage_errors() {
        // 07 §2.5 [G 117]: a3 > a1+a2, a3 < 0, a3 > 12
        let x = lit("4321.");
        assert_eq!(
            format_float(x, 4, 2, 7),
            Err(PrintError::SignificantOutOfRange)
        );
        assert_eq!(
            format_float(x, 4, 2, -1),
            Err(PrintError::SignificantOutOfRange)
        );
        assert_eq!(
            format_float(x, 20, 20, 13),
            Err(PrintError::SignificantOutOfRange)
        );
        assert!(format_float(x, 4, 2, 6).is_ok());
    }

    #[test]
    fn float_extremes() {
        // zakres 10^±77 (07 §9 p. 14): wykładnik dwucyfrowy
        let s = format_float(Flt48::MAX, 1, 2, 3).unwrap();
        assert_eq!(s, "+5.79E+76");
        assert_eq!(
            format_float(Flt48::MIN_POSITIVE, 1, 2, 3).unwrap(),
            "+8.64E-78"
        );
        // zero z a3: cztery spacje
        assert_eq!(
            vis(&format_float(Flt48::ZERO, 2, 1, 3).unwrap()),
            "␣+0.0␣␣␣␣"
        );
    }

    // ── 07 §7.4 wydruki JL ──

    #[test]
    fn j1_j4_jl148() {
        // `drukuj(8.3)`: pola po 13 znaków [JL 148]
        assert_eq!(vis(&fixed("1.", 8, 3)), "␣␣␣␣␣␣␣+1.000"); // J1
        assert_eq!(vis(&fixed("2625.", 8, 3)), "␣␣␣␣+2625.000");
        assert_eq!(fixed("11528815.", 8, 3), "+11528815.000"); // J2
        assert_eq!(vis(&fixed("199998397.", 8, 3)), "+19999839.700E+1␣");
        assert_eq!(vis(&fixed("51199993597.", 8, 3)), "+51199993.597E+3␣"); // J4
    }

    #[test]
    fn j5_j6_jl155_157() {
        // przykład 13 [JL 155, 157]: zb = 3.6; 7.5; 21; 40.8; 18
        let zb = ["3.6", "7.5", "21.", "40.8", "18."];
        let rows = [
            "␣␣␣␣+3.600␣␣␣+3.60000␣␣␣␣",
            "␣␣␣␣+7.500␣␣␣+7.50000␣␣␣␣",
            "␣␣␣+21.000␣␣␣+2.10000E+1␣",
            "␣␣␣+40.800␣␣␣+4.08000E+1␣",
            "␣␣␣+18.000␣␣␣+1.80000E+1␣",
        ];
        for (z, row) in zb.iter().zip(rows) {
            // drukuj(5,3), spacja 3, drukuj(1,5,6)
            let got = format!("{}   {}", fixed(z, 5, 3), float(z, 1, 5, 6));
            assert_eq!(vis(&got), row, "{z}");
        }
        // J6: drukuj(4,5,6) + spacja
        assert_eq!(vis(&float("3.6", 4, 5, 6)), "␣␣␣+3.60000␣␣␣␣"); // 3.60000 → pole 11 + 4
        assert_eq!(vis(&float("21.", 4, 5, 6)), "␣␣+21.00000␣␣␣␣");
    }

    #[test]
    fn j7_j8_jl96_97() {
        // J7: (3.4) AZ = 33.82, WH = -168.333
        let s = format!("{}{}", fixed("33.82", 3, 4), fixed("-168.333", 3, 4));
        assert_eq!(vis(&s), "␣+33.8200-168.3330");
        assert_eq!(s.len(), 18);
        // J8: (2,3,5) A = 5.1257 → 51.257 E -01
        assert_eq!(vis(&float("5.1257", 2, 3, 5)), "+51.257E-1␣");
    }

    // ── okrągły obieg: literał → Flt48 → wydruk ──

    #[test]
    fn round_trip_literal_print() {
        for s in [
            "123456.789012",
            "1.00000000001",
            "0.000123456789012",
            "-98765.4321098",
            "4.5E20",
            "-7.2E-30",
            "1.5E70",
            "3.14159265359",
            "0.1",
            "0.7",
        ] {
            let x = lit(s);
            // 12 cyfr znaczących, mantysa 12 cyfr całkowitych i 50 ułamkowych → postać wykładnicza
            let out = format_float(x, 1, 11, 12).unwrap();
            let (m, e) = out.split_at(out.find('E').unwrap_or(out.len()));
            let m = m.trim();
            let reparsed = parse_flt_literal(&format!("{}{}", m, e.trim_end())).unwrap();
            let rel = ((reparsed.to_f64() - x.to_f64()) / x.to_f64()).abs();
            assert!(rel < 1e-10, "{s} -> {out} -> {}", reparsed.to_f64());
        }
    }

    #[test]
    fn round_trip_many_values_one_ulp() {
        // pseudolosowe literały: wydruk 11 cyfr → ponowny odczyt w granicach 2 ulp
        let mut seed = 0x1234_5678_9abc_def1u64;
        for _ in 0..300 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let digits = (seed >> 20) % 1_000_000_000_000 + 100_000_000_000;
            let e = ((seed >> 5) % 120) as i64 - 60;
            let s = format!("{digits}E{e}");
            let x = lit(&s);
            let out = format_float(x, 1, 11, 12).unwrap();
            let (m, ex) = out.split_at(out.find('E').unwrap_or(out.len()));
            let back = parse_flt_literal(&format!("{}{}", m.trim(), ex.trim_end())).unwrap();
            let rel = ((back.to_f64() - x.to_f64()) / x.to_f64()).abs();
            assert!(rel < 1e-10, "{s}: {out}");
        }
    }

    // ── wielka liczba ──

    #[test]
    fn big_basics() {
        let mut b = Big::from_u64(u64::MAX);
        b.mul_small(10);
        assert_eq!(
            b.to_digits(),
            vec![1, 8, 4, 4, 6, 7, 4, 4, 0, 7, 3, 7, 0, 9, 5, 5, 1, 6, 1, 5, 0]
        );
        assert_eq!(b.divmod_small(10), 0);
        assert_eq!(b.bit_len(), 64);
        let mut z = Big::from_u64(1);
        z.shl(100);
        assert_eq!(z.bit_len(), 101);
        assert!(z.bit(100) && !z.bit(99));
        assert_eq!(Big::from_u64(0).to_digits(), Vec::<u8>::new());
    }
}
