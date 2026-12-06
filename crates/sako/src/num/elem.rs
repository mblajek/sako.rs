//! Funkcje elementarne SAKO (tryb `funcs = correct`, docs/interpreter.md §3.3).
//!
//! Wynik każdej funkcji jest poprawnie zaokrąglony (do najbliższej) do 38 bitów mantysy.
//! Liczy się go w pomocniczym „rozszerzonym” typie zmiennoprzecinkowym `Ext`
//! (mantysa 128 bitów, wykładnik `i32`, tylko arytmetyka całkowita `u128`), a potem
//! jedno zaokrąglenie do `Flt48`. `f64` służy wyłącznie jako przybliżenie startowe
//! iteracji Newtona (pierwiastki) i wyboru liczby całkowitej `k` w redukcji `exp`.
//!
//! Redukcja argumentu `SIN`/`COS`/`TG`: iloczyn `|x| · 2/π` z 512 bitami `2/π`
//! (okno 256 bitów ułamka), więc także dla `|x|` bliskich 2^255 błąd jest znikomy.
//! Stałe `π` i `ln 2` mają 128 bitów (wygenerowane arytmetyką `BigInt`, 1024 bity).
//!
//! Źródła: 04 §4.2 (dziedziny, błędy `AC LN EX AR TG`), 04 §4.6 (potęga ułamkowa
//! przez `LN`/`EXP`), 10 §3.2 [G 386–390].
//!
//! Argumenty nienormalizowane są liczone wg wartości (PO 1.15). Błędy `AS`, `CA`, `AP`…
//! („argument nie jest liczbą ułamkową”) wykrywa interpreter, nie ta warstwa.

use super::flt48::Flt48;
use crate::hcode::HCode;
use std::cmp::Ordering;

/// Błąd funkcji elementarnej (kody wg Dodatku H, [G 386–390]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElemError {
    /// `LN`: argument `LN` (lub podstawa potęgi ułamkowej) ≤ 0; wartość = argument.
    Ln { value: Flt48 },
    /// `EX`: wynik `EXP` (lub potęgi ułamkowej) poza zakresem; wartość = argument.
    Ex { value: Flt48 },
    /// `TG`: cosinus równy zeru; wartość 0.
    Tg,
    /// `AR`: oba argumenty `ARC` równe zero; wartość 0.
    Ar,
    /// `AC`: argument `ASN`/`ACS` poza `[-1, 1]`. // PO 2.10: wartość nieokreślona;
    /// przyjęto wartość = argument (jak `LN`, `EX`).
    Ac { value: Flt48 },
    /// `ZP`: wynik mniejszy co do modułu niż 2^-256 (np. `EXP` bardzo ujemnego).
    /// // PO 2.10: Dodatek H nie opisuje; interpreter stosuje politykę `NIWELUJ`.
    Underflow,
    /// `ZN`: wynik większy co do modułu niż największa liczba ułamkowa (poza `EXP`).
    Overflow { negative: bool },
}

impl ElemError {
    /// Dwuliterowy kod błędu wykonania [G 386–390].
    pub fn code(self) -> HCode {
        match self {
            ElemError::Ln { .. } => HCode::Ln,
            ElemError::Ex { .. } => HCode::Ex,
            ElemError::Tg => HCode::Tg,
            ElemError::Ar => HCode::Ar,
            ElemError::Ac { .. } => HCode::Ac,
            ElemError::Underflow => HCode::Zp,
            ElemError::Overflow { .. } => HCode::Zn,
        }
    }

    /// Wartość, którą program ma dalej, gdy błąd nie zatrzymuje (04 §4.2).
    /// `None` dla `ZP`/`ZN` (decyduje polityka `NIWELUJ NADMIARY`, 03 §7.2).
    pub fn value(self) -> Option<Flt48> {
        match self {
            ElemError::Ln { value } | ElemError::Ex { value } | ElemError::Ac { value } => {
                Some(value)
            }
            ElemError::Tg | ElemError::Ar => Some(Flt48::ZERO),
            ElemError::Underflow | ElemError::Overflow { .. } => None,
        }
    }
}

/// Wynik funkcji elementarnej.
pub type ElemResult = Result<Flt48, ElemError>;

// ───────────────────────────── stałe ─────────────────────────────

/// π = PI_M · 2^-126 (128 bitów mantysy).
const PI_M: u128 = 0xc90f_daa2_2168_c234_c4c6_628b_80dc_1cd1;
/// ln 2 = LN2_M · 2^-128.
const LN2_M: u128 = 0xb172_17f7_d1cf_79ab_c9e3_b398_03f2_f6af;
/// 2/π jako ułamek binarny 0,t1 t2 … (512 bitów, słowa od najstarszego).
const TWO_OVER_PI: [u64; 8] = [
    0xa2f9_836e_4e44_1529,
    0xfc27_57d1_f534_ddc0,
    0xdb62_9599_3c43_9041,
    0xfe51_63ab_debb_c561,
    0xb724_6e3a_424d_d2e0,
    0x0649_2eea_09d1_921c,
    0xfe1d_eb1c_b129_a73e,
    0xe882_35f5_2ebb_4484,
];

const PI: Ext = Ext {
    neg: false,
    m: PI_M,
    e: -126,
};
const PI_HALF: Ext = Ext {
    neg: false,
    m: PI_M,
    e: -127,
};
const TWO_PI: Ext = Ext {
    neg: false,
    m: PI_M,
    e: -125,
};
const LN2: Ext = Ext {
    neg: false,
    m: LN2_M,
    e: -128,
};
const ONE: Ext = Ext {
    neg: false,
    m: 1 << 127,
    e: -127,
};
const ZERO: Ext = Ext {
    neg: false,
    m: 0,
    e: 0,
};

// ───────────────────────────── Ext ─────────────────────────────

/// Liczba `(-1)^neg · m · 2^e`; `m` znormalizowane (bit 127 ustawiony) albo `m = 0`
/// (zero, zawsze `neg = false`).
#[derive(Clone, Copy, Debug)]
struct Ext {
    neg: bool,
    m: u128,
    e: i32,
}

/// Wyjście poza zakres `Flt48` przy zaokrąglaniu.
enum Range {
    Over(bool),
    Under,
}

/// Iloczyn 128×128 → (górne, dolne) 128 bitów.
fn mul_wide(a: u128, b: u128) -> (u128, u128) {
    let (a0, a1) = (a & u128::from(u64::MAX), a >> 64);
    let (b0, b1) = (b & u128::from(u64::MAX), b >> 64);
    let p00 = a0 * b0;
    let p01 = a0 * b1;
    let p10 = a1 * b0;
    let p11 = a1 * b1;
    let mid = (p00 >> 64) + (p01 & u128::from(u64::MAX)) + (p10 & u128::from(u64::MAX));
    let lo = (p00 & u128::from(u64::MAX)) | ((mid & u128::from(u64::MAX)) << 64);
    let hi = p11 + (p01 >> 64) + (p10 >> 64) + (mid >> 64);
    (hi, lo)
}

impl Ext {
    fn is_zero(self) -> bool {
        self.m == 0
    }

    fn from_flt(x: Flt48) -> Ext {
        let (neg, mant, c) = x.to_parts();
        if mant == 0 {
            ZERO
        } else {
            Ext {
                neg,
                m: u128::from(mant) << 90,
                e: c - 128,
            }
        }
    }

    fn from_u64(v: u64) -> Ext {
        if v == 0 {
            return ZERO;
        }
        let lz = v.leading_zeros();
        Ext {
            neg: false,
            m: u128::from(v << lz) << 64,
            e: -64 - lz as i32,
        }
    }

    fn from_i32(v: i32) -> Ext {
        let mut r = Ext::from_u64(u64::from(v.unsigned_abs()));
        r.neg = v < 0 && !r.is_zero();
        r
    }

    /// Z `f64` dodatniego, skończonego (tylko przybliżenie startowe).
    fn from_f64(v: f64) -> Ext {
        let bits = v.to_bits();
        let ex = ((bits >> 52) & 0x7FF) as i32;
        let frac = bits & ((1u64 << 52) - 1);
        Ext {
            neg: false,
            m: u128::from(frac | (1 << 52)) << 75,
            e: ex - 1075 - 75,
        }
    }

    fn to_f64(self) -> f64 {
        if self.is_zero() {
            return 0.0;
        }
        let v = (self.m >> 64) as f64 * 2f64.powi(self.e + 64);
        if self.neg {
            -v
        } else {
            v
        }
    }

    fn neg(self) -> Ext {
        Ext {
            neg: !self.neg && !self.is_zero(),
            ..self
        }
    }

    fn abs(self) -> Ext {
        Ext { neg: false, ..self }
    }

    /// Mnożenie przez 2^k.
    fn scale2(self, k: i32) -> Ext {
        if self.is_zero() {
            self
        } else {
            Ext {
                e: self.e + k,
                ..self
            }
        }
    }

    fn cmp_abs(self, o: Ext) -> Ordering {
        match (self.is_zero(), o.is_zero()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            _ => (self.e, self.m).cmp(&(o.e, o.m)),
        }
    }

    fn mul(self, o: Ext) -> Ext {
        if self.is_zero() || o.is_zero() {
            return ZERO;
        }
        let (hi, lo) = mul_wide(self.m, o.m);
        let neg = self.neg != o.neg;
        let e = self.e + o.e;
        if hi >> 127 == 1 {
            Ext {
                neg,
                m: hi,
                e: e + 128,
            }
        } else {
            Ext {
                neg,
                m: (hi << 1) | (lo >> 127),
                e: e + 127,
            }
        }
    }

    fn add(self, o: Ext) -> Ext {
        if self.is_zero() {
            return o;
        }
        if o.is_zero() {
            return self;
        }
        let (a, b) = if self.cmp_abs(o) != Ordering::Less {
            (self, o)
        } else {
            (o, self)
        };
        let d = (a.e - b.e) as u32;
        let bm = if d >= 128 { 0 } else { b.m >> d };
        if a.neg == b.neg {
            let (s, carry) = a.m.overflowing_add(bm);
            if carry {
                Ext {
                    neg: a.neg,
                    m: (s >> 1) | (1 << 127),
                    e: a.e + 1,
                }
            } else {
                Ext {
                    neg: a.neg,
                    m: s,
                    e: a.e,
                }
            }
        } else {
            let s = a.m - bm;
            if s == 0 {
                return ZERO;
            }
            let lz = s.leading_zeros();
            Ext {
                neg: a.neg,
                m: s << lz,
                e: a.e - lz as i32,
            }
        }
    }

    fn sub(self, o: Ext) -> Ext {
        self.add(o.neg())
    }

    /// Dzielenie (dzielnik różny od zera).
    fn div(self, o: Ext) -> Ext {
        debug_assert!(!o.is_zero());
        if self.is_zero() {
            return ZERO;
        }
        let neg = self.neg != o.neg;
        let b = o.m;
        let mut r = self.m;
        let q0 = r >= b;
        if q0 {
            r -= b;
        }
        let mut frac: u128 = 0;
        for _ in 0..128 {
            let carry = r >> 127 == 1;
            r <<= 1;
            frac <<= 1;
            if carry || r >= b {
                r = r.wrapping_sub(b);
                frac |= 1;
            }
        }
        let e = self.e - o.e;
        if q0 {
            Ext {
                neg,
                m: (1 << 127) | (frac >> 1),
                e: e - 127,
            }
        } else {
            Ext {
                neg,
                m: frac,
                e: e - 128,
            }
        }
    }

    /// Pierwiastek kwadratowy (Newton z przybliżeniem `f64`).
    fn sqrt(self) -> Ext {
        if self.is_zero() {
            return ZERO;
        }
        let mut y = Ext::from_f64(self.to_f64().sqrt());
        for _ in 0..4 {
            y = y.add(self.div(y)).scale2(-1);
        }
        y
    }

    /// Pierwiastek sześcienny z liczby dodatniej.
    fn cbrt(self) -> Ext {
        if self.is_zero() {
            return ZERO;
        }
        let three = Ext::from_u64(3);
        let mut y = Ext::from_f64(self.to_f64().cbrt());
        for _ in 0..4 {
            y = y.scale2(1).add(self.div(y.mul(y))).div(three);
        }
        y
    }

    /// Jedno zaokrąglenie (do najbliższej) do 38 bitów mantysy.
    fn to_flt(self) -> Result<Flt48, Range> {
        if self.is_zero() {
            return Ok(Flt48::ZERO);
        }
        let mut mant = (self.m >> 90) as u64;
        if self.m & ((1u128 << 90) - 1) >= 1 << 89 {
            mant += 1;
        }
        let mut c = self.e + 128;
        if mant == 1 << 38 {
            mant = 1 << 37;
            c += 1;
        }
        if c > 255 {
            return Err(Range::Over(self.neg));
        }
        if c < -255 {
            return Err(Range::Under);
        }
        Ok(Flt48::from_parts(self.neg, mant, c).expect("zakres sprawdzony"))
    }
}

/// Czy składnik szeregu jest poniżej precyzji sumy.
fn negligible(term: Ext, sum: Ext) -> bool {
    term.is_zero() || (!sum.is_zero() && term.e < sum.e - 134)
}

fn finish(v: Ext) -> ElemResult {
    v.to_flt().map_err(|r| match r {
        Range::Over(negative) => ElemError::Overflow { negative },
        Range::Under => ElemError::Underflow,
    })
}

// ───────────────────────────── szeregi ─────────────────────────────

/// `(sin y, cos y)` dla `0 ≤ y ≲ 0,8` (szeregi Taylora).
fn sin_cos_small(y: Ext) -> (Ext, Ext) {
    if y.is_zero() {
        return (ZERO, ONE);
    }
    let y2 = y.mul(y);
    let (mut term, mut sin) = (y, y);
    for k in 1u64..200 {
        term = term.mul(y2).div(Ext::from_u64(2 * k * (2 * k + 1))).neg();
        sin = sin.add(term);
        if negligible(term, sin) {
            break;
        }
    }
    let (mut term, mut cos) = (ONE, ONE);
    for k in 1u64..200 {
        term = term.mul(y2).div(Ext::from_u64((2 * k - 1) * 2 * k)).neg();
        cos = cos.add(term);
        if negligible(term, cos) {
            break;
        }
    }
    (sin, cos)
}

/// `e^r` dla `|r| ≲ 0,4` (szereg Taylora).
fn exp_small(r: Ext) -> Ext {
    let (mut term, mut sum) = (ONE, ONE);
    for n in 1u64..200 {
        term = term.mul(r).div(Ext::from_u64(n));
        sum = sum.add(term);
        if negligible(term, sum) {
            break;
        }
    }
    sum
}

/// `e^x`; `Err` gdy `|x| ≥ 512` (z pewnością poza zakresem `Flt48`).
fn exp_ext(x: Ext) -> Result<Ext, Range> {
    if x.is_zero() {
        return Ok(ONE);
    }
    if x.e + 128 > 9 {
        return Err(if x.neg {
            Range::Under
        } else {
            Range::Over(false)
        });
    }
    let k = (x.to_f64() / std::f64::consts::LN_2).round() as i32;
    let r = x.sub(Ext::from_i32(k).mul(LN2));
    Ok(exp_small(r).scale2(k))
}

/// `ln x` dla `x > 0`: `k·ln 2 + 2·atanh((M-1)/(M+1))`, `M ∈ [1/√2, √2)`.
fn ln_ext(x: Ext) -> Ext {
    let mut k = x.e + 128; // x = M · 2^k, M ∈ [1/2, 1)
    let mut mm = Ext { e: -128, ..x };
    if (x.m >> 64) < 0xB504_F333_F9DE_6484 {
        mm = mm.scale2(1);
        k -= 1;
    }
    let z = mm.sub(ONE).div(mm.add(ONE));
    let mut atanh = z;
    if !z.is_zero() {
        let z2 = z.mul(z);
        let mut p = z;
        for n in 1u64..200 {
            p = p.mul(z2);
            let term = p.div(Ext::from_u64(2 * n + 1));
            atanh = atanh.add(term);
            if negligible(term, atanh) {
                break;
            }
        }
    }
    Ext::from_i32(k).mul(LN2).add(atanh.scale2(1))
}

/// `arctg t` dla `t ≥ 0`.
fn atan_pos(t: Ext) -> Ext {
    if t.is_zero() {
        return ZERO;
    }
    if t.cmp_abs(ONE) == Ordering::Greater {
        return PI_HALF.sub(atan_pos(ONE.div(t)));
    }
    // dwa półkątowe przekształcenia: u = t / (1 + √(1 + t²)), potem u ≤ tg(π/16)
    let mut u = t;
    for _ in 0..2 {
        let s = ONE.add(u.mul(u)).sqrt();
        u = u.div(ONE.add(s));
    }
    let u2 = u.mul(u);
    let (mut p, mut sum) = (u, u);
    for n in 1u64..300 {
        p = p.mul(u2);
        let term = p.div(Ext::from_u64(2 * n + 1));
        sum = if n % 2 == 1 {
            sum.sub(term)
        } else {
            sum.add(term)
        };
        if negligible(term, sum) {
            break;
        }
    }
    sum.scale2(2)
}

/// Kąt `(-π, π]` półprostej przez `(x, y)`.
fn atan2(y: Ext, x: Ext) -> Ext {
    if x.is_zero() {
        return match (y.is_zero(), y.neg) {
            (true, _) => ZERO,
            (false, true) => PI_HALF.neg(),
            (false, false) => PI_HALF,
        };
    }
    if y.is_zero() {
        return if x.neg { PI } else { ZERO };
    }
    let a = atan_pos(y.abs().div(x.abs()));
    let r = if x.neg { PI.sub(a) } else { a };
    if y.neg {
        r.neg()
    } else {
        r
    }
}

// ───────────────────────────── redukcja argumentu ─────────────────────────────

fn two_over_pi_bit(k: i32) -> u64 {
    if !(1..=512).contains(&k) {
        return 0;
    }
    let k = (k - 1) as usize;
    (TWO_OVER_PI[k / 64] >> (63 - k % 64)) & 1
}

/// 256-bitowy ułamek (słowa od najstarszego) → `Ext` (wartość `V · 2^-256`).
fn ext_from_fraction(g: [u64; 4]) -> Ext {
    let hi = (u128::from(g[0]) << 64) | u128::from(g[1]);
    let lo = (u128::from(g[2]) << 64) | u128::from(g[3]);
    if hi != 0 {
        let lz = hi.leading_zeros();
        let m = if lz == 0 {
            hi
        } else {
            (hi << lz) | (lo >> (128 - lz))
        };
        Ext {
            neg: false,
            m,
            e: -128 - lz as i32,
        }
    } else if lo != 0 {
        let lz = lo.leading_zeros();
        Ext {
            neg: false,
            m: lo << lz,
            e: -256 - lz as i32,
        }
    } else {
        ZERO
    }
}

/// `|x| = mant · 2^(c-38)` (c ≥ 0) = `q · π/2 + r`, `|r| ≤ π/4`.
/// Zwraca (`q` mod 4, znak `r`, `|r|`).
fn reduce(mant: u64, c: i32) -> (u8, bool, Ext) {
    let s = c - 38;
    let int_bits = (two_over_pi_bit(s - 1) * 2 + two_over_pi_bit(s)) as u128;
    let mut f = [0u64; 4];
    for (i, w) in f.iter_mut().enumerate() {
        for j in 0..64 {
            let bit = two_over_pi_bit(s + 1 + (i as i32) * 64 + j);
            *w |= bit << (63 - j);
        }
    }
    let mut res = [0u64; 4];
    let mut carry: u128 = 0;
    for i in (0..4).rev() {
        let p = u128::from(f[i]) * u128::from(mant) + carry;
        res[i] = p as u64;
        carry = p >> 64;
    }
    let q0 = ((carry + u128::from(mant) * int_bits) & 3) as u8;
    if res[0] >> 63 == 1 {
        // ułamek ≥ 1/2: r = F − 1 < 0
        let mut g = [0u64; 4];
        let mut add = 1u64;
        for i in (0..4).rev() {
            let (v, c1) = (!res[i]).overflowing_add(add);
            g[i] = v;
            add = u64::from(c1);
        }
        ((q0 + 1) & 3, true, ext_from_fraction(g).mul(PI_HALF))
    } else {
        (q0, false, ext_from_fraction(res).mul(PI_HALF))
    }
}

/// `(sin x, cos x)` jako `Ext`.
fn sin_cos(x: Flt48) -> (Ext, Ext) {
    let (neg, mant, c) = x.to_parts();
    if mant == 0 {
        return (ZERO, ONE);
    }
    let ax = Ext::from_flt(x).abs();
    let (q, rneg, y) = if c < 0 {
        (0, false, ax)
    } else {
        reduce(mant, c)
    };
    let (s, co) = sin_cos_small(y);
    let s = if rneg { s.neg() } else { s };
    let (sn, cs) = match q {
        0 => (s, co),
        1 => (co, s.neg()),
        2 => (s.neg(), co.neg()),
        _ => (co.neg(), s),
    };
    (if neg { sn.neg() } else { sn }, cs)
}

// ───────────────────────────── API ─────────────────────────────

/// `SIN(X)`, radiany [G 298]. Brak błędów dziedziny.
pub fn sin(x: Flt48) -> ElemResult {
    finish(sin_cos(x).0)
}

/// `COS(X)` [G 298].
pub fn cos(x: Flt48) -> ElemResult {
    finish(sin_cos(x).1)
}

/// `TG(X)` = `SIN/COS`; `COS = 0` daje błąd `TG` z wartością 0 [G 299, 389].
pub fn tg(x: Flt48) -> ElemResult {
    let (s, c) = sin_cos(x);
    if c.is_zero() {
        return Err(ElemError::Tg);
    }
    finish(s.div(c))
}

fn asin_acos_parts(x: Flt48) -> Result<(Ext, Ext), ElemError> {
    let ax = Ext::from_flt(x);
    if ax.cmp_abs(ONE) == Ordering::Greater {
        return Err(ElemError::Ac { value: x });
    }
    let a = ax.abs();
    let c = ONE.sub(a).mul(ONE.add(a)).sqrt();
    Ok((ax, c))
}

/// `ASN(X)`, `|X| ≤ 1`, wynik w `[-π/2, π/2]` [G 299]; poza przedziałem błąd `AC`.
pub fn asn(x: Flt48) -> ElemResult {
    let (ax, c) = asin_acos_parts(x)?;
    finish(atan2(ax, c))
}

/// `ACS(X)`, `|X| ≤ 1`, wynik w `[0, π]` [G 299]; poza przedziałem błąd `AC`.
pub fn acs(x: Flt48) -> ElemResult {
    let (ax, c) = asin_acos_parts(x)?;
    finish(atan2(c, ax))
}

/// `ATG(X)`, wynik w `(-π/2, π/2)` [G 299].
pub fn atg(x: Flt48) -> ElemResult {
    finish(atan2(Ext::from_flt(x), ONE))
}

/// `ARC(X,Y)`: kąt półprostej przez `(X,Y)` od osi `x`, `0 ≤ ARC < 2π` [G 301–302];
/// `ARC(0,0)` daje błąd `AR` z wartością 0. // PO 2.4 (ćwiartki). Dla `Y` ujemnego,
/// ale znikomo małego wynik po zaokrągleniu może wyjść równy najbliższej liczbie do 2π.
pub fn arc(x: Flt48, y: Flt48) -> ElemResult {
    if x.is_zero() && y.is_zero() {
        return Err(ElemError::Ar);
    }
    let a = atan2(Ext::from_flt(y), Ext::from_flt(x));
    finish(if a.neg { a.add(TWO_PI) } else { a })
}

/// `PWK(X) = sgn X · √|X|` dla każdego `X` [G 300].
pub fn pwk(x: Flt48) -> ElemResult {
    let a = Ext::from_flt(x);
    let r = a.abs().sqrt();
    finish(if a.neg { r.neg() } else { r })
}

/// `PWS(X) = sgn X · ∛|X|` [G 300–301]. // PO 2.4 (analogia do `PWK`).
pub fn pws(x: Flt48) -> ElemResult {
    let a = Ext::from_flt(x);
    let r = a.abs().cbrt();
    finish(if a.neg { r.neg() } else { r })
}

/// `LN(X)`, `X > 0`; inaczej błąd `LN` z wartością = argument [G 301, 388].
pub fn ln(x: Flt48) -> ElemResult {
    if x.is_zero() || x.is_negative() {
        return Err(ElemError::Ln { value: x });
    }
    finish(ln_ext(Ext::from_flt(x)))
}

fn map_exp(r: Result<Ext, Range>, arg: Flt48) -> ElemResult {
    match r.and_then(Ext::to_flt) {
        Ok(v) => Ok(v),
        Err(Range::Over(_)) => Err(ElemError::Ex { value: arg }),
        Err(Range::Under) => Err(ElemError::Underflow),
    }
}

/// `EXP(X) = e^X`; wynik poza zakresem (X ≳ 176,75) daje błąd `EX` z wartością = argument
/// [G 301, 388]. Wynik < 2^-256 (X ≲ −177,4; dokładniej e^X < 2^-256): `Underflow` (`ZP`), PO 2.10.
pub fn exp(x: Flt48) -> ElemResult {
    map_exp(exp_ext(Ext::from_flt(x)), x)
}

/// Potęga ułamkowa `X * Y` = `exp(Y · ln X)`, `X > 0` [G 51, 387–389], 04 §4.6.
/// Podstawa ≤ 0 daje błąd `LN` (wartość = podstawa), nadmiar `EX` (wartość = podstawa),
/// `Y = 0` daje 1. // PO 2.10: wartości błędów i kody (`LN`/`EX` vs `AL`/`AX`) wg
/// zdania „liczona przez LN i EXP”. Dla `Y` całkowitego użyj `Flt48::pow_int`.
pub fn pow(x: Flt48, y: Flt48) -> ElemResult {
    if x.is_zero() || x.is_negative() {
        return Err(ElemError::Ln { value: x });
    }
    if y.is_zero() {
        return Ok(Flt48::ONE);
    }
    let p = ln_ext(Ext::from_flt(x)).mul(Ext::from_flt(y));
    map_exp(exp_ext(p), x)
}

/// `CTG(X)` = `COS/SIN`; `SIN = 0` daje błąd `TG` z wartością 0 (jak `TG` przy `COS = 0`).
/// Tylko dla makrorozkazu `SCT` z `K = 16` [13 §4, G 357]; język SAKO nie ma `CTG`. // PO 10.9
pub fn ctg(x: Flt48) -> ElemResult {
    let (s, c) = sin_cos(x);
    if s.is_zero() {
        return Err(ElemError::Tg);
    }
    finish(c.div(s))
}

/// `2^X`; błędy jak `EXP` (nadmiar `EX` z wartością = argument, niedomiar `ZP`).
/// Tylko dla makrorozkazu `EXP` z `K = 4` [13 §4, G 358]. // PO 10.9
pub fn exp2(x: Flt48) -> ElemResult {
    map_exp(exp_ext(Ext::from_flt(x).mul(LN2)), x)
}

/// Pierwiastek `n`-tego stopnia z `X` (`n ≥ 1`) dla makrorozkazów `PKS`, `PWN` [13 §4, G 358].
/// `n = 2` i `n = 3` to dokładnie `|X|` przez te same iteracje co `PWK` i `PWS`; dla `n ≥ 4`
/// `exp(ln|X| / n)` w arytmetyce `Ext` i jedno zaokrąglenie. Nieparzyste `n` zachowuje znak
/// `X`; parzyste `n` z ujemnej liczby daje błąd `LN` z wartością = argument (dziedzina, w
/// makrorozkazie skok pod `Q`). `X = 0` daje 0. // PO 10.9
pub fn root(x: Flt48, n: u32) -> ElemResult {
    if x.is_zero() || n == 1 {
        return Ok(x);
    }
    let a = Ext::from_flt(x);
    if a.neg && n.is_multiple_of(2) {
        return Err(ElemError::Ln { value: x });
    }
    let r = match n {
        2 => a.abs().sqrt(),
        3 => a.abs().cbrt(),
        _ => match exp_ext(ln_ext(a.abs()).div(Ext::from_u64(u64::from(n)))) {
            Ok(v) => v,
            Err(_) => return Err(ElemError::Underflow),
        },
    };
    finish(if a.neg { r.neg() } else { r })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flt(neg: bool, mant: u64, c: i32) -> Flt48 {
        Flt48::from_parts(neg, mant, c).unwrap()
    }

    /// Liczba całkowita (dodatnia lub ujemna) jako `Flt48`.
    fn int(v: i64) -> Flt48 {
        if v == 0 {
            return Flt48::ZERO;
        }
        let a = v.unsigned_abs();
        let bits = 64 - a.leading_zeros() as i32;
        assert!(bits <= 38);
        flt(v < 0, a << (38 - bits), bits)
    }

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 11
        }
        /// Losowa liczba: znak, mantysa, wykładnik z `[lo, hi]`.
        fn flt(&mut self, lo: i32, hi: i32, signed: bool) -> Flt48 {
            let mant = (1 << 37) | (self.next() & ((1 << 37) - 1));
            let c = lo + (self.next() % (hi - lo + 1) as u64) as i32;
            let neg = signed && self.next() & 1 == 1;
            flt(neg, mant, c)
        }
    }

    fn ulp(x: Flt48) -> f64 {
        let (_, _, c) = x.to_parts();
        2f64.powi(c - 38)
    }

    /// Wynik ma się różnić od oracle `f64` o najwyżej 1 ulp (38 bitów).
    fn close(got: Flt48, want: f64, what: &str) {
        let g = got.to_f64();
        assert!(
            (g - want).abs() <= ulp(got) * 1.0 + want.abs() * 1e-15,
            "{what}: got {g:e}, want {want:e}"
        );
    }

    #[test]
    fn special_values() {
        // 04 §4.2: wartości szczególne
        assert_eq!(sin(Flt48::ZERO), Ok(Flt48::ZERO));
        assert_eq!(cos(Flt48::ZERO), Ok(Flt48::ONE));
        assert_eq!(tg(Flt48::ZERO), Ok(Flt48::ZERO));
        assert_eq!(ln(Flt48::ONE), Ok(Flt48::ZERO));
        assert_eq!(exp(Flt48::ZERO), Ok(Flt48::ONE));
        assert_eq!(pwk(int(4)), Ok(int(2)));
        assert_eq!(pwk(int(-9)), Ok(int(-3)));
        assert_eq!(pwk(Flt48::ZERO), Ok(Flt48::ZERO));
        assert_eq!(pws(int(27)), Ok(int(3)));
        assert_eq!(pws(int(-8)), Ok(int(-2)));
        assert_eq!(asn(Flt48::ZERO), Ok(Flt48::ZERO));
        assert_eq!(atg(Flt48::ZERO), Ok(Flt48::ZERO));
        assert_eq!(acs(Flt48::ONE), Ok(Flt48::ZERO));
        assert_eq!(arc(int(1), Flt48::ZERO), Ok(Flt48::ZERO));
        assert_eq!(pow(int(7), Flt48::ZERO), Ok(Flt48::ONE));
        assert_eq!(pow(Flt48::ONE, flt(false, 3 << 36, 2)), Ok(Flt48::ONE));
        assert_eq!(pow(int(4), flt(false, 1 << 37, 0)), Ok(int(2)));
        assert_eq!(pow(int(2), flt(false, 1 << 37, 0)), pwk(int(2)));
        // ASN(1) = π/2, ACS(-1) = π, ARC(-1,0) = π
        let pi = pi_flt();
        assert_eq!(acs(int(-1)), Ok(pi));
        assert_eq!(arc(int(-1), Flt48::ZERO), Ok(pi));
        assert_eq!(asn(int(1)).unwrap().to_f64(), pi.to_f64() / 2.0);
        assert_eq!(
            arc(Flt48::ZERO, int(1)).unwrap().to_f64(),
            pi.to_f64() / 2.0
        );
        assert_eq!(
            arc(Flt48::ZERO, int(-1)).unwrap().to_f64(),
            3.0 * pi.to_f64() / 2.0
        );
    }

    fn pi_flt() -> Flt48 {
        PI.to_flt().ok().unwrap()
    }

    #[test]
    fn domain_errors() {
        // 04 §4.2, 10 §3.2 [G 386–390]
        let m3 = int(-3);
        assert_eq!(ln(Flt48::ZERO), Err(ElemError::Ln { value: Flt48::ZERO }));
        assert_eq!(ln(m3), Err(ElemError::Ln { value: m3 }));
        assert_eq!(ln(m3).unwrap_err().code(), HCode::Ln);
        assert_eq!(ln(m3).unwrap_err().value(), Some(m3));
        assert_eq!(asn(int(2)).unwrap_err().code(), HCode::Ac);
        assert_eq!(acs(int(-2)).unwrap_err().code(), HCode::Ac);
        assert_eq!(arc(Flt48::ZERO, Flt48::ZERO), Err(ElemError::Ar));
        assert_eq!(ElemError::Ar.code(), HCode::Ar);
        assert_eq!(ElemError::Ar.value(), Some(Flt48::ZERO));
        assert_eq!(ElemError::Tg.code(), HCode::Tg);
        // potęga ułamkowa o ujemnej podstawie: 04 §4.6 [G 51]
        let half = flt(false, 1 << 37, 0);
        assert_eq!(pow(q(-9, 2), half).unwrap_err().code(), HCode::Ln);
        assert_eq!(pow(Flt48::ZERO, half).unwrap_err().code(), HCode::Ln);
    }

    #[test]
    fn exp_range() {
        // ln(MAX) = 255·ln 2 ≈ 176,75: 176 mieści się, 177 nie
        let big = exp(int(176)).unwrap();
        assert!((big.to_f64() / 176f64.exp() - 1.0).abs() < 1e-11);
        let e = exp(int(177)).unwrap_err();
        assert_eq!(e, ElemError::Ex { value: int(177) });
        assert_eq!(e.code(), HCode::Ex);
        assert_eq!(e.value(), Some(int(177)));
        assert_eq!(exp(int(100000)).unwrap_err().code(), HCode::Ex);
        // dolna granica: e^-177 ≈ 2^-255.4 mieści się, e^-178 < 2^-256 nie
        assert!(exp(int(-177)).is_ok());
        assert_eq!(exp(int(-178)), Err(ElemError::Underflow));
        assert_eq!(exp(int(-100000)), Err(ElemError::Underflow));
        assert_eq!(ElemError::Underflow.code(), HCode::Zp);
        // najmniejszy argument: wynik prawie 1
        assert_eq!(exp(Flt48::MIN_POSITIVE), Ok(Flt48::ONE));
        // nadmiar potęgi: 10 * 200.5
        assert_eq!(pow(int(10), q(401, 1)).unwrap_err().code(), HCode::Ex);
        assert_eq!(pow(int(10), int(-300)).unwrap_err().code(), HCode::Zp);
    }

    #[test]
    fn tiny_and_huge_arguments() {
        // sin x = x dla bardzo małego x, bez utraty precyzji
        let t = flt(false, 1 << 37, -200);
        assert_eq!(sin(t), Ok(t));
        assert_eq!(atg(t), Ok(t));
        assert_eq!(asn(t), Ok(t));
        assert_eq!(pwk(flt(false, 1 << 37, -199)), Ok(flt(false, 1 << 37, -99)));
        assert_eq!(tg(t), Ok(t));
        assert_eq!(cos(t), Ok(Flt48::ONE));
        // duże argumenty: redukcja do π/2 z 512 bitami 2/π
        let mut rng = Lcg(7);
        for _ in 0..200 {
            let x = rng.flt(30, 255, true);
            close(sin(x).unwrap(), x.to_f64().sin(), "sin duże");
            close(cos(x).unwrap(), x.to_f64().cos(), "cos duże");
        }
        // największy argument
        assert!(sin(Flt48::MAX).is_ok());
        assert!(cos(Flt48::MIN).is_ok());
    }

    #[test]
    fn f64_oracle_trig() {
        let mut rng = Lcg(12345);
        for _ in 0..400 {
            let x = rng.flt(-6, 12, true);
            let xf = x.to_f64();
            close(sin(x).unwrap(), xf.sin(), "sin");
            close(cos(x).unwrap(), xf.cos(), "cos");
            close(atg(x).unwrap(), xf.atan(), "atg");
            if let Ok(t) = tg(x) {
                close(t, xf.tan(), "tg");
            }
        }
    }

    #[test]
    fn f64_oracle_inverse() {
        let mut rng = Lcg(999);
        for _ in 0..400 {
            let x = rng.flt(-30, 0, true); // |x| < 1
            let xf = x.to_f64();
            close(asn(x).unwrap(), xf.asin(), "asn");
            close(acs(x).unwrap(), xf.acos(), "acs");
            let (a, b) = (rng.flt(-10, 10, true), rng.flt(-10, 10, true));
            let mut want = b.to_f64().atan2(a.to_f64());
            if want < 0.0 {
                want += std::f64::consts::TAU;
            }
            close(arc(a, b).unwrap(), want, "arc");
        }
    }

    #[test]
    fn f64_oracle_roots_log_exp() {
        let mut rng = Lcg(31337);
        for _ in 0..400 {
            let x = rng.flt(-200, 200, true);
            let xf = x.to_f64();
            close(pwk(x).unwrap(), xf.signum() * xf.abs().sqrt(), "pwk");
            close(pws(x).unwrap(), xf.cbrt(), "pws");
            let p = rng.flt(-200, 200, false);
            close(ln(p).unwrap(), p.to_f64().ln(), "ln");
            let y = rng.flt(-30, 8, true); // |y| < 256
            if let Ok(v) = exp(y) {
                close(v, y.to_f64().exp(), "exp");
            }
            let base = rng.flt(-20, 20, false);
            let ex = rng.flt(-8, 4, true);
            if let Ok(v) = pow(base, ex) {
                close(v, base.to_f64().powf(ex.to_f64()), "pow");
            }
        }
    }

    /// Liczba `p / 2^k`.
    fn q(p: i64, k: i32) -> Flt48 {
        let a = p.unsigned_abs();
        let bits = 64 - a.leading_zeros() as i32;
        flt(p < 0, a << (38 - bits), bits - k)
    }

    fn pow2(n: i32, neg: bool) -> Flt48 {
        flt(neg, 1 << 37, n + 1)
    }

    fn eval(name: &str) -> ElemResult {
        let h = q(1, 1);
        match name {
            "sin 1" => sin(q(1, 0)),
            "cos 1" => cos(q(1, 0)),
            "tg 1" => tg(q(1, 0)),
            "sin 100" => sin(q(100, 0)),
            "cos 100" => cos(q(100, 0)),
            "sin 3" => sin(q(3, 0)),
            "sin 355" => sin(q(355, 0)),
            "sin 1e6" => sin(q(1_000_000, 0)),
            "sin 2^100" => sin(pow2(100, false)),
            "cos 2^100" => cos(pow2(100, false)),
            "sin -2^200" => sin(pow2(200, true)),
            "cos 2^200" => cos(pow2(200, false)),
            "sin 2^250" => sin(pow2(250, false)),
            "exp 1" => exp(q(1, 0)),
            "exp 10" => exp(q(10, 0)),
            "exp -10" => exp(q(-10, 0)),
            "exp 100" => exp(q(100, 0)),
            "exp 0.5" => exp(h),
            "ln 2" => ln(q(2, 0)),
            "ln 10" => ln(q(10, 0)),
            "ln 3" => ln(q(3, 0)),
            "ln 0.75" => ln(q(3, 2)),
            "ln 1e9" => ln(q(1_000_000_000, 0)),
            "ln 2^-200" => ln(pow2(-200, false)),
            "pwk 2" => pwk(q(2, 0)),
            "pwk 10" => pwk(q(10, 0)),
            "pwk 3/8" => pwk(q(3, 3)),
            "pws 2" => pws(q(2, 0)),
            "pws 10" => pws(q(10, 0)),
            "atg 1" => atg(q(1, 0)),
            "atg 2" => atg(q(2, 0)),
            "atg 1000" => atg(q(1000, 0)),
            "asn 0.5" => asn(h),
            "acs 0.5" => acs(h),
            "asn 0.75" => asn(q(3, 2)),
            "acs -0.75" => acs(q(-3, 2)),
            "arc -3,4" => arc(q(-3, 0), q(4, 0)),
            "arc 2,-5" => arc(q(2, 0), q(-5, 0)),
            "arc 1,1" => arc(q(1, 0), q(1, 0)),
            "pow 2,0.75" => pow(q(2, 0), q(3, 2)),
            "pow 10,0.5" => pow(q(10, 0), h),
            "pow 3,2.5" => pow(q(3, 0), q(5, 1)),
            "pow 7,-1.5" => pow(q(7, 0), q(-3, 1)),
            _ => panic!("brak przypadku {name}"),
        }
    }

    #[test]
    fn correct_rounding_independent() {
        // Oczekiwane (znak, mantysa 38-bitowa, wykładnik c) policzone niezależnie:
        // BigInt (Node), punkt stały 1400 bitów, jedno zaokrąglenie do najbliższej.
        const REFS: &[(&str, bool, u64, i32)] = &[
            ("sin 1", false, 231301783058, 0),
            ("cos 1", false, 148517166954, 0),
            ("tg 1", false, 214048487806, 1),
            ("sin 100", true, 139188727577, 0),
            ("cos 100", false, 237032406733, 0),
            ("sin 3", false, 155163089774, -2),
            ("sin 355", true, 271516197114, -15),
            ("sin 1e6", true, 192410962642, -1),
            ("sin 2^100", true, 239744003928, 0),
            ("cos 2^100", false, 268928810702, -1),
            ("sin -2^200", false, 263276849647, -1),
            ("cos 2^200", true, 241307249862, 0),
            ("sin 2^250", false, 186014876794, 0),
            ("exp 1", false, 186798904873, 2),
            ("exp 10", false, 184771387178, 15),
            ("exp -10", false, 204463106761, -14),
            ("exp 100", false, 165668009518, 145),
            ("exp 0.5", false, 226598526012, 1),
            ("ln 2", false, 190530846196, 0),
            ("ln 10", false, 158232442731, 2),
            ("ln 3", false, 150992123226, 1),
            ("ln 0.75", true, 158154891882, -1),
            ("ln 1e9", false, 178011498072, 5),
            ("ln 2^-200", true, 148852223591, 8),
            ("pwk 2", false, 194368031998, 1),
            ("pwk 10", false, 217310066101, 2),
            ("pwk 3/8", false, 168327653394, 0),
            ("pws 2", false, 173162230555, 1),
            ("pws 10", false, 148051624561, 2),
            ("atg 1", false, 215888603272, 0),
            ("atg 2", false, 152165361111, 1),
            ("atg 1000", false, 215751164365, 1),
            ("asn 0.5", false, 143925735515, 0),
            ("acs 0.5", false, 143925735515, 1),
            ("asn 0.75", false, 233113529229, 0),
            ("acs -0.75", false, 166222683943, 2),
            ("arc -3,4", false, 152165361111, 2),
            ("arc 2,-5", false, 174990552019, 3),
            ("arc 1,1", false, 215888603272, 0),
            ("pow 2,0.75", false, 231143846582, 1),
            ("pow 10,0.5", false, 217310066101, 2),
            ("pow 3,2.5", false, 267807656647, 4),
            ("pow 7,-1.5", false, 237472190263, -4),
        ];
        for &(name, neg, mant, c) in REFS {
            let got = eval(name).unwrap();
            assert_eq!(got.to_parts(), (neg, mant, c), "{name}");
        }
    }

    #[test]
    fn exact_results_round_trip() {
        // wyniki dokładnie reprezentowalne nie mogą się przesunąć o ulp
        for n in [1, 4, 9, 16, 25, 49, 100, 144, 1_000_000] {
            let r = (n as f64).sqrt() as i64;
            assert_eq!(pwk(q(n, 0)), Ok(q(r, 0)), "pwk {n}");
        }
        for n in [1i64, 8, 27, 64, 125, 1000] {
            let r = (n as f64).cbrt().round() as i64;
            assert_eq!(pws(q(n, 0)), Ok(q(r, 0)), "pws {n}");
            assert_eq!(pws(q(-n, 0)), Ok(q(-r, 0)), "pws -{n}");
        }
    }
}
