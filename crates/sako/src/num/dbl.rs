//! Liczba dwuprecyzyjna ZAM-41: cztery słowa 24-bitowe, mantysa 84 bity (03 §8, [G 314–322]).
//!
//! Układ (numeracja bitów „od lewej”, bit 0 = najstarszy) [G 314], 03 §8.1 `[wniosek]`:
//! - słowa 1–3: bit 0 = znak liczby (we wszystkich trzech równy), bity 1–23 = kolejne 23 bity
//!   mantysy (od najstarszych);
//! - słowo 4: bit 0 = znak wykładnika (1 = minus), bity 1–15 = najmłodsze 15 bitów mantysy,
//!   bity 16–23 = moduł wykładnika `|c|` (0–255).
//!
//! Wartość `±x · 2^-84 · 2^c`, gdzie `x` to 84-bitowa mantysa znormalizowana
//! (`2^83 ≤ x < 2^84`, czyli `1/2 ≤ |m| < 1`); zakres jak liczby ułamkowej zwykłej [G 314].
//! Zero kanoniczne: mantysa 0, słowo 4 = `4000.0377` (jak `Flt48::ZERO`).
//!
//! Arytmetyka całkowitoliczbowa (`u128` i 256-bitowy iloczyn), bez `f64`. Zaokrąglanie
//! wyniku do 84 bitów wg [`DBL_ROUNDING`]. Nadmiar i niedomiar jak w `Flt48`:
//! [`FltError`], [`OverflowMode`] (03 §7.2, [G 315]).

use std::cmp::Ordering;

use super::flt48::{Flt48, FltError, OverflowMode, Rounding, ROUNDING};

const SIGN: u32 = 0x80_0000;
const MAG: u32 = 0x7F_FFFF;
const WORD: u32 = 0xFF_FFFF;
/// Mantysa: 84 bity [G 314].
pub const DBL_MANT_BITS: u32 = 84;
const MANT_MIN: u128 = 1 << 83;
const MANT_MAX: u128 = (1 << 84) - 1;
const EXP_MAX: i32 = 255;
/// Bity ochronne przy dodawaniu (84 + 42 = 126 bitów mieści się w `u128`).
const GUARD: u32 = 42;
/// Bity ułamkowe ilorazu przy dzieleniu (iloraz < 2^89).
const DIV_BITS: u32 = 88;
/// Liczba bitów mantysy zwykłej liczby ułamkowej (obcięcie `IDK`).
const FLT_MANT_BITS: u32 = 38;

/// Zaokrąglanie wyniku `DOD`/`ODD`/`MND`/`DZD`/`IKD` i stałych do 84 bitów.
// PO 1.12: G 314–322 nie opisuje zaokrąglania dwuprecyzji; przyjmujemy politykę zwykłych
// liczb ułamkowych (PO 1.1: do najbliższej, połówka w górę). Do zmiany jedną stałą.
pub const DBL_ROUNDING: Rounding = ROUNDING;

/// Wynik działania dwuprecyzyjnego.
pub type DblResult = Result<Dbl, FltError>;

/// Liczba dwuprecyzyjna (cztery słowa 24-bitowe).
///
/// `from_words` zachowuje słowa bez zmian (także nienormalizowane); wartościowo liczy się
/// mantysa i wykładnik, znak z pierwszego słowa. Wyniki działań są znormalizowane.
#[derive(Clone, Copy, Debug)]
pub struct Dbl {
    w: [u32; 4],
}

#[derive(Clone, Copy)]
struct Parts {
    neg: bool,
    mant: u128,
    exp: i32,
}

type Wide = [u64; 4];

fn wide_from_u128(v: u128) -> Wide {
    [v as u64, (v >> 64) as u64, 0, 0]
}

fn wide_bit_len(w: &Wide) -> u32 {
    for i in (0..4).rev() {
        if w[i] != 0 {
            return i as u32 * 64 + (64 - w[i].leading_zeros());
        }
    }
    0
}

fn wide_bit(w: &Wide, i: u32) -> bool {
    w[(i / 64) as usize] >> (i % 64) & 1 == 1
}

/// `w >> n`, dolne 128 bitów (wynik ma się mieścić).
fn wide_shr_u128(w: &Wide, n: u32) -> u128 {
    let mut r = 0u128;
    for i in 0..128 {
        if n + i < 256 && wide_bit(w, n + i) {
            r |= 1 << i;
        }
    }
    r
}

/// Iloczyn 128 × 128 bitów w 256 bitach.
fn mul_wide(a: u128, b: u128) -> Wide {
    let a = [a as u64, (a >> 64) as u64];
    let b = [b as u64, (b >> 64) as u64];
    let mut r = [0u64; 4];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0u128;
        for (j, &y) in b.iter().enumerate() {
            let t = u128::from(r[i + j]) + u128::from(x) * u128::from(y) + carry;
            r[i + j] = t as u64;
            carry = t >> 64;
        }
        r[i + 2] = carry as u64;
    }
    r
}

#[allow(clippy::should_implement_trait)]
impl Dbl {
    /// Zero kanoniczne.
    pub const ZERO: Dbl = Dbl {
        w: [0, 0, 0, SIGN | 0xFF],
    };
    /// Największa wartość (1−2^-84)·2^255.
    pub const MAX: Dbl = Dbl {
        w: [MAG, MAG, MAG, 0x7F_FF00 | 0xFF],
    };
    /// Najmniejsza wartość.
    pub const MIN: Dbl = Dbl {
        w: [SIGN | MAG, SIGN | MAG, SIGN | MAG, 0x7F_FF00 | 0xFF],
    };

    /// Surowe cztery słowa (w `u32` młodsze 24 bity).
    pub fn to_words(self) -> [u32; 4] {
        self.w
    }

    /// Z surowych słów; bity powyżej 24. są odrzucane. Znaki słów 2–3 są ignorowane
    /// (w poprawnej liczbie równe znakowi liczby) [G 314].
    pub fn from_words(w: [u32; 4]) -> Dbl {
        Dbl {
            w: w.map(|x| x & WORD),
        }
    }

    fn raw_mant(self) -> u128 {
        (u128::from(self.w[0] & MAG) << 61)
            | (u128::from(self.w[1] & MAG) << 38)
            | (u128::from(self.w[2] & MAG) << 15)
            | u128::from((self.w[3] >> 8) & 0x7FFF)
    }

    fn parts(self) -> Parts {
        let mut mant = self.raw_mant();
        if mant == 0 {
            return Parts {
                neg: false,
                mant: 0,
                exp: 0,
            };
        }
        let mut exp = (self.w[3] & 0xFF) as i32;
        if self.w[3] & SIGN != 0 {
            exp = -exp;
        }
        let shift = mant.leading_zeros() - (128 - DBL_MANT_BITS);
        mant <<= shift;
        exp -= shift as i32;
        // Zero ułamkowe z niezerową „mantysą” słów (np. dwa zera zwykłe w słowach 0–1) po
        // normalizacji schodzi poniżej −255: traktujemy jak zero, nie jak liczbę poza zakresem [03 §8.1].
        if exp < -EXP_MAX {
            return Parts {
                neg: false,
                mant: 0,
                exp: 0,
            };
        }
        Parts {
            neg: self.w[0] & SIGN != 0,
            mant,
            exp,
        }
    }

    fn build(neg: bool, mant: u128, exp: i32) -> Dbl {
        debug_assert!((MANT_MIN..=MANT_MAX).contains(&mant) && exp.abs() <= EXP_MAX);
        let s = if neg { SIGN } else { 0 };
        Dbl {
            w: [
                s | (mant >> 61) as u32,
                s | ((mant >> 38) as u32 & MAG),
                s | ((mant >> 15) as u32 & MAG),
                (if exp < 0 { SIGN } else { 0 })
                    | (((mant & 0x7FFF) as u32) << 8)
                    | exp.unsigned_abs(),
            ],
        }
    }

    /// Rozkład na (ujemna, mantysa 84-bitowa znormalizowana, wykładnik `c`):
    /// wartość `±mant · 2^-84 · 2^c`. Zero daje `(false, 0, 0)`.
    pub fn to_parts(self) -> (bool, u128, i32) {
        let p = self.parts();
        (p.neg, p.mant, p.exp)
    }

    /// Składa liczbę z (znak, mantysa `2^83 ≤ m < 2^84`, wykładnik `|c| ≤ 255`);
    /// `None` poza zakresami. Mantysa 0 daje zero kanoniczne.
    pub fn from_parts(neg: bool, mant: u128, exp: i32) -> Option<Dbl> {
        if mant == 0 {
            return Some(Dbl::ZERO);
        }
        if !(MANT_MIN..=MANT_MAX).contains(&mant) || exp.abs() > EXP_MAX {
            return None;
        }
        Some(Self::build(neg, mant, exp))
    }

    /// Czy zero (mantysa 0, niezależnie od znaku i wykładnika).
    pub fn is_zero(self) -> bool {
        self.raw_mant() == 0
    }

    /// Czy ujemna (−0 nie jest ujemna wartościowo).
    pub fn is_negative(self) -> bool {
        !self.is_zero() && self.w[0] & SIGN != 0
    }

    /// `IKD`: wydłużenie mantysy zerami, wartość bez zmian [G 321–322].
    pub fn from_flt(x: Flt48) -> Dbl {
        let (neg, m, e) = x.to_parts();
        if m == 0 {
            return Dbl::ZERO;
        }
        Self::build(neg, u128::from(m) << (DBL_MANT_BITS - FLT_MANT_BITS), e)
    }

    /// `IDK`: zwykła liczba ułamkowa przez odrzucenie mniej znaczącej części mantysy,
    /// bez zaokrąglenia [G 322]; niedomiar niemożliwy (ten sam zakres wykładnika).
    pub fn to_flt_trunc(self) -> Flt48 {
        let p = self.parts();
        if p.mant == 0 {
            return Flt48::ZERO;
        }
        let m = (p.mant >> (DBL_MANT_BITS - FLT_MANT_BITS)) as u64;
        Flt48::from_parts(p.neg, m, p.exp).expect("mantysa i wykładnik w zakresie")
    }

    /// Składa wynik `±wide · 2^scale` z zaokrągleniem do 84 bitów (`DBL_ROUNDING`)
    /// i kontrolą zakresu według `mode` (03 §7.2).
    fn pack(neg: bool, wide: Wide, scale: i32, mode: OverflowMode) -> DblResult {
        let p = wide_bit_len(&wide) as i32;
        if p == 0 {
            return Ok(Dbl::ZERO);
        }
        let shift = p - DBL_MANT_BITS as i32;
        let mut q;
        if shift > 0 {
            q = wide_shr_u128(&wide, shift as u32);
            // PO 1.12
            if DBL_ROUNDING == Rounding::HalfUp && wide_bit(&wide, shift as u32 - 1) {
                q += 1;
            }
        } else {
            q = wide_shr_u128(&wide, 0) << (-shift);
        }
        let mut exp = scale + shift + DBL_MANT_BITS as i32;
        if q == 1 << DBL_MANT_BITS {
            q >>= 1;
            exp += 1;
        }
        if exp > EXP_MAX {
            return match mode {
                OverflowMode::Error => Err(FltError::Overflow { negative: neg }),
                OverflowMode::Saturate => Ok(if neg { Dbl::MIN } else { Dbl::MAX }),
            };
        }
        if exp < -EXP_MAX {
            return match mode {
                OverflowMode::Error => Err(FltError::Underflow),
                OverflowMode::Saturate => Ok(Dbl::ZERO),
            };
        }
        Ok(Self::build(neg, q, exp))
    }

    /// Negacja (zero zostaje kanonicznym +0).
    pub fn neg(self) -> Dbl {
        let p = self.parts();
        if p.mant == 0 {
            Dbl::ZERO
        } else {
            Self::build(!p.neg, p.mant, p.exp)
        }
    }

    /// Wartość bezwzględna (`ABD`).
    pub fn abs(self) -> Dbl {
        let p = self.parts();
        if p.mant == 0 {
            Dbl::ZERO
        } else {
            Self::build(false, p.mant, p.exp)
        }
    }

    /// `DOD`: dodawanie [G 320].
    pub fn add(self, o: Dbl, mode: OverflowMode) -> DblResult {
        let (a, b) = (self.parts(), o.parts());
        if a.mant == 0 || b.mant == 0 {
            let x = if a.mant == 0 { b } else { a };
            return Self::pack(x.neg, wide_from_u128(x.mant), x.exp - 84, mode);
        }
        let (big, small) = if a.exp >= b.exp { (a, b) } else { (b, a) };
        let d = (big.exp - small.exp) as u32;
        let big_v = big.mant << GUARD;
        let full = small.mant << GUARD;
        let small_v = if d >= 127 {
            1 // tylko „lepki” bit: wartość > 0, ale pomijalnie mała
        } else {
            let lost = full & ((1u128 << d) - 1) != 0;
            (full >> d) | u128::from(lost)
        };
        let scale = big.exp - 84 - GUARD as i32;
        let (neg, r) = if big.neg == small.neg {
            (big.neg, big_v + small_v)
        } else if big_v >= small_v {
            (big.neg, big_v - small_v)
        } else {
            (small.neg, small_v - big_v)
        };
        Self::pack(neg, wide_from_u128(r), scale, mode)
    }

    /// `ODD`: odejmowanie, „realizowane przy pomocy `DOD`” [G 320].
    pub fn sub(self, o: Dbl, mode: OverflowMode) -> DblResult {
        self.add(o.neg(), mode)
    }

    /// `MND`: mnożenie [G 321].
    pub fn mul(self, o: Dbl, mode: OverflowMode) -> DblResult {
        let (a, b) = (self.parts(), o.parts());
        if a.mant == 0 || b.mant == 0 {
            return Ok(Dbl::ZERO);
        }
        let r = mul_wide(a.mant, b.mant);
        Self::pack(a.neg != b.neg, r, a.exp + b.exp - 168, mode)
    }

    /// `DZD`: dzielenie [G 321]; dzielnik 0 → `ZZ` (jak `Flt48`, PO 1.5).
    pub fn div(self, o: Dbl, mode: OverflowMode) -> DblResult {
        let (a, b) = (self.parts(), o.parts());
        if b.mant == 0 {
            return Err(FltError::DivideByZero);
        }
        if a.mant == 0 {
            return Ok(Dbl::ZERO);
        }
        // Iloraz a/b z DIV_BITS bitami ułamkowymi, dzielenie pisemne (reszta < b < 2^84).
        let mut q = a.mant / b.mant;
        let mut rem = a.mant % b.mant;
        for _ in 0..DIV_BITS {
            rem <<= 1;
            q <<= 1;
            if rem >= b.mant {
                rem -= b.mant;
                q |= 1;
            }
        }
        Self::pack(
            a.neg != b.neg,
            wide_from_u128(q),
            a.exp - b.exp - DIV_BITS as i32,
            mode,
        )
    }

    /// Porównanie wartości (±0 równe).
    pub fn compare(self, o: Dbl) -> Ordering {
        let (a, b) = (self.parts(), o.parts());
        match (a.mant == 0, b.mant == 0) {
            (true, true) => return Ordering::Equal,
            (true, false) => {
                return if b.neg {
                    Ordering::Greater
                } else {
                    Ordering::Less
                }
            }
            (false, true) => {
                return if a.neg {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            }
            _ => {}
        }
        if a.neg != b.neg {
            return if a.neg {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        let mag = (a.exp, a.mant).cmp(&(b.exp, b.mant));
        if a.neg {
            mag.reverse()
        } else {
            mag
        }
    }
}

impl PartialEq for Dbl {
    fn eq(&self, o: &Dbl) -> bool {
        self.compare(*o) == Ordering::Equal
    }
}

impl Eq for Dbl {}

impl Default for Dbl {
    fn default() -> Dbl {
        Dbl::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::decimal::parse_dbl_literal;

    fn d(s: &str) -> Dbl {
        parse_dbl_literal(s).unwrap_or_else(|e| panic!("{s}: {e:?}"))
    }

    const E: OverflowMode = OverflowMode::Error;

    #[test]
    fn abs_neg_of_two_fraction_zeros_do_not_panic() {
        // Mantysa tylko w słowie 1 i wykładnik −230: po normalizacji poniżej −255 = niedomiar do zera.
        let z = Dbl::from_words([0, 1, 0, 0x80_00E6]);
        assert_eq!(z.abs(), Dbl::ZERO);
        assert_eq!(z.neg(), Dbl::ZERO);
    }

    #[test]
    fn words_roundtrip_and_layout() {
        // 03 §8.1 [G 314]: znak w trzech pierwszych słowach, wykładnik w słowie 4.
        let x = d("-1.5");
        let w = x.to_words();
        assert!(w[..3].iter().all(|&s| s & SIGN != 0));
        // 1.5 = 0.75 · 2^1: mantysa 0.11b, znak wykładnika plus, |c| = 1
        assert_eq!(w[0], SIGN | 0x60_0000);
        assert_eq!(w[1], SIGN);
        assert_eq!(w[2], SIGN);
        assert_eq!(w[3], 1);
        assert_eq!(Dbl::from_words(w), x);
        assert!(Dbl::ZERO.is_zero() && !Dbl::ZERO.is_negative());
        assert_eq!(Dbl::from_words([0; 4]), Dbl::ZERO);
        assert_eq!(Dbl::ZERO.to_words(), [0, 0, 0, 0x80_0000 | 0xFF]);
    }

    #[test]
    fn flt_conversions_ikd_idk() {
        // 03 §8.2: IKD dopisuje zera; IDK obcina [G 321–322].
        let f = Flt48::from_int24(crate::num::Int24::try_from_i32(123456).unwrap());
        let x = Dbl::from_flt(f);
        let (_, m, _) = x.to_parts();
        assert_eq!(m & ((1 << 46) - 1), 0);
        assert_eq!(x.to_flt_trunc().to_words(), f.to_words());
        // obcięcie bez zaokrąglenia: 1/3 w 84 bitach → 38 bitów
        let third = Dbl::from_flt(Flt48::ONE).div(d("3."), E).unwrap();
        let t = third.to_flt_trunc();
        let (_, m38, _) = t.to_parts();
        let (_, m84, _) = third.to_parts();
        assert_eq!(u128::from(m38), m84 >> 46);
    }

    #[test]
    fn add_sub_exact() {
        assert_eq!(d("1.").add(d("2."), E).unwrap(), d("3."));
        assert_eq!(
            d("1.").sub(d("1."), E).unwrap().to_words(),
            Dbl::ZERO.to_words()
        );
        assert_eq!(d("-5.").add(d("3."), E).unwrap(), d("-2."));
        // wynik dokładniejszy niż 38 bitów: 1 + 2^-60 ≠ 1
        let tiny = d("1.").div(d("1152921504606846976."), E).unwrap(); // 2^-60
        let s = d("1.").add(tiny, E).unwrap();
        assert_ne!(s, d("1."));
        assert_eq!(s.sub(d("1."), E).unwrap(), tiny);
    }

    #[test]
    fn mul_div_precision() {
        assert_eq!(d("3.").mul(d("4."), E).unwrap(), d("12."));
        assert_eq!(d("-3.").mul(d("4."), E).unwrap(), d("-12."));
        assert_eq!(d("12.").div(d("4."), E).unwrap(), d("3."));
        // (1/3)·3 w 84 bitach: różnica od 1 mniejsza niż 2^-82
        let third = d("1.").div(d("3."), E).unwrap();
        let back = third.mul(d("3."), E).unwrap();
        let diff = d("1.").sub(back, E).unwrap().abs();
        assert!(diff.is_zero() || diff.compare(d("2.0E-25")) == Ordering::Less);
        assert_eq!(d("1.").div(Dbl::ZERO, E), Err(FltError::DivideByZero));
        assert_eq!(Dbl::ZERO.div(d("2."), E).unwrap(), Dbl::ZERO);
    }

    #[test]
    fn overflow_underflow() {
        // 03 §7.2, [G 315]: nadmiar i niedomiar jak w zwykłych ułamkowych
        let big = d("1.E70");
        assert_eq!(big.mul(big, E), Err(FltError::Overflow { negative: false }));
        assert_eq!(big.mul(big, OverflowMode::Saturate), Ok(Dbl::MAX));
        assert_eq!(big.neg().mul(big, OverflowMode::Saturate), Ok(Dbl::MIN));
        let small = d("1.E-70");
        assert_eq!(small.mul(small, E), Err(FltError::Underflow));
        assert_eq!(small.mul(small, OverflowMode::Saturate), Ok(Dbl::ZERO));
    }

    #[test]
    fn compare_and_sign() {
        assert_eq!(d("1.").compare(d("2.")), Ordering::Less);
        assert_eq!(d("-1.").compare(d("-2.")), Ordering::Greater);
        assert_eq!(d("-0.").compare(d("0.")), Ordering::Equal);
        assert_eq!(d("-7.").abs(), d("7."));
        assert_eq!(d("7.").neg(), d("-7."));
    }
}
