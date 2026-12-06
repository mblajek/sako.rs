//! Liczba ułamkowa ZAM-41: zmiennoprzecinkowa, dwa słowa 24-bitowe (03 §3.1, [G 24–31; KO 60–63, 76–78]).
//!
//! Układ (numeracja bitów „od lewej”, bit 0 = najstarszy):
//! - słowo 1: bit 0 = znak mantysy, bity 1–23 = starsze 23 bity mantysy;
//! - słowo 2: bit 0 = znak wykładnika (1 = minus), bity 1–15 = młodsze 15 bitów
//!   mantysy, bity 16–23 = moduł wykładnika `|c|` (0–255).
//!
//! Wartość `±x · 2^-38 · 2^c`, gdzie `x` to 38-bitowa mantysa znormalizowana
//! (`2^37 ≤ x < 2^38`, czyli `1/2 ≤ |m| < 1`) [G 28; KO 62–63, 72].
//! W `u32` słowo zajmuje 24 najmłodsze bity: znak = `0x80_0000`.
//!
//! Zero kanoniczne: słowo 1 = 0, słowo 2 = `4000.0377` oktalnie (bit 0 = 1,
//! `|c|` = 255, czyli `c = −255`) [G 29, rys. 5; KO 72].
//!
//! Arytmetyka jest całkowitoliczbowa (`u128`), bez `f64`.

use crate::hcode::HCode;
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

use super::int24::{Checked, Int24, PowError};

/// Maska znaku (bit 0 „od lewej”).
const SIGN: u32 = 0x80_0000;
/// Maska 23 bitów.
const MAG: u32 = 0x7F_FFFF;
/// Maska słowa (24 bity).
const WORD: u32 = 0xFF_FFFF;
/// Mantysa: 38 bity [G 28].
const MANT_BITS: u32 = 38;
/// Najmniejsza znormalizowana mantysa (2^37).
const MANT_MIN: u64 = 1 << 37;
/// Największa mantysa (2^38 − 1).
const MANT_MAX: u64 = (1 << 38) - 1;
/// Największy moduł wykładnika [G 24].
const EXP_MAX: i32 = 255;
/// Bity ochronne przy dodawaniu i dzieleniu (zapas ponad 38 bitów wyniku).
const GUARD: u32 = 64;

/// Zaokrąglanie mantysy do 38 bitów (stałe i wyniki działań).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    /// Obcięcie.
    Truncate,
    /// Do najbliższej, połówka w górę co do modułu (jak `OKZ`: `M_1-16 := M_1-16 + 1`
    /// na bicie rozszerzenia, [KO 80]).
    HalfUp,
}

/// Przyjęta polityka zaokrąglania wyniku działań. // PO 1.1 — KO podaje tylko
/// `am_z := am_z + pao_z(x)` bez trybu; hipoteza z pytań otwarte: do najbliższej,
/// połówka w górę. Do zmiany jedną stałą.
pub const ROUNDING: Rounding = Rounding::HalfUp;

/// Zaokrąglenie ujemnej połówki przy przypisaniu ułamkowa → całkowita.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NegHalf {
    /// −7.5 → −8 (symetrycznie względem zera).
    AwayFromZero,
    /// −7.5 → −7 (`floor(x + 0.5)`).
    TowardPlusInf,
}

/// Ujemne połówki przy `I = A`. // PO 1.3 — G 62 ilustruje tylko `7.5 → 8`;
/// domyślnie od zera.
pub const NEG_HALF: NegHalf = NegHalf::AwayFromZero;

/// Zachowanie przy nadmiarze/niedomiarze: zdanie `NIWELUJ NADMIARY` [G 253], 03 §7.2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OverflowMode {
    /// `NIE` (także brak zdania): błąd wykonania `ZN`/`ZP`.
    #[default]
    Error,
    /// `TAK`: nadmiar → ±największa liczba, niedomiar → zero ułamkowe.
    Saturate,
}

/// Błąd wykonania działania ułamkowego (kody wg [G 390]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FltError {
    /// `ZN`: nadmiar zmiennoprzecinkowy, wynik ≠ 0 i |wynik| > (1−2^-38)·2^255.
    /// `negative` = znak wyniku.
    Overflow { negative: bool },
    /// `ZP`: niedomiar, wynik ≠ 0 i |wynik| < 2^-256.
    Underflow,
    /// `ZZ`: dzielenie przez zero. `NIWELUJ NADMIARY: TAK` go nie łagodzi.
    // PO 1.5: tak jak w decyzji — `ZZ` zawsze.
    DivideByZero,
}

impl FltError {
    /// Dwuliterowy kod błędu z Dodatku H [G 390].
    pub fn code(self) -> HCode {
        match self {
            FltError::Overflow { .. } => HCode::Zn,
            FltError::Underflow => HCode::Zp,
            FltError::DivideByZero => HCode::Zz,
        }
    }
}

/// Wynik działania ułamkowego.
pub type FltResult = Result<Flt48, FltError>;

/// Liczba ułamkowa ZAM-41 (dwa słowa 24-bitowe).
///
/// `from_words` zachowuje słowa bez zmian, także nienormalizowane i −0.
/// Wartościowo (porównania, `Hash`, działania) liczy się wartość: mantysa 0 to zero
/// niezależnie od znaku i wykładnika. Wyniki działań są znormalizowane,
/// zero zawsze kanoniczne.
// PO 1.15: nienormalizowane argumenty liczymy wg wartości, nie wg reguł KO 76–78.
#[derive(Clone, Copy, Debug)]
pub struct Flt48 {
    w1: u32,
    w2: u32,
}

/// Rozłożona wartość: znak, mantysa 38-bitowa (znormalizowana; 0 = zero), wykładnik.
#[derive(Clone, Copy)]
struct Parts {
    neg: bool,
    mant: u64,
    exp: i32,
}

#[allow(clippy::should_implement_trait)]
impl Flt48 {
    /// Zero kanoniczne `+0.` (`0000.0000.4000.0377`) [G 29, 31].
    pub const ZERO: Flt48 = Flt48 {
        w1: 0,
        w2: SIGN | 0xFF,
    };
    /// 1. (= 0.5 · 2^1).
    pub const ONE: Flt48 = Flt48 { w1: 1 << 22, w2: 1 };
    /// Największa wartość (1−2^-38)·2^255 [G 24].
    pub const MAX: Flt48 = Flt48 {
        w1: MAG,
        w2: 0x7F_FF00 | 0xFF,
    };
    /// Najmniejsza wartość −(1−2^-38)·2^255.
    pub const MIN: Flt48 = Flt48 {
        w1: SIGN | MAG,
        w2: 0x7F_FF00 | 0xFF,
    };
    /// Najmniejsza dodatnia znormalizowana 2^-256 [G 24].
    pub const MIN_POSITIVE: Flt48 = Flt48 {
        w1: 1 << 22,
        w2: SIGN | 0xFF,
    };

    /// Surowe dwa słowa (jak w pamięci; w `u32` młodsze 24 bity).
    pub fn to_words(self) -> (u32, u32) {
        (self.w1, self.w2)
    }

    /// Z surowych słów; bity powyżej 24. są odrzucane, reszta bez zmian.
    pub fn from_words(w1: u32, w2: u32) -> Flt48 {
        Flt48 {
            w1: w1 & WORD,
            w2: w2 & WORD,
        }
    }

    /// Czy znormalizowana: `1/2 ≤ |m| < 1` albo kanoniczne zero [KO 72].
    pub fn is_normalized(self) -> bool {
        let mant = self.raw_mant();
        if mant == 0 {
            self.w1 == Self::ZERO.w1 && self.w2 == Self::ZERO.w2
        } else {
            mant & MANT_MIN != 0
        }
    }

    /// Czy zero (mantysa 0, niezależnie od znaku i wykładnika).
    pub fn is_zero(self) -> bool {
        self.raw_mant() == 0
    }

    /// Czy ujemna (−0 nie jest ujemna wartościowo).
    pub fn is_negative(self) -> bool {
        !self.is_zero() && self.w1 & SIGN != 0
    }

    fn raw_mant(self) -> u64 {
        (u64::from(self.w1 & MAG) << 15) | u64::from((self.w2 >> 8) & 0x7FFF)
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
        let mut exp = (self.w2 & 0xFF) as i32;
        if self.w2 & SIGN != 0 {
            exp = -exp;
        }
        let shift = mant.leading_zeros() - (64 - MANT_BITS);
        mant <<= shift;
        exp -= shift as i32;
        Parts {
            neg: self.w1 & SIGN != 0,
            mant,
            exp,
        }
    }

    /// Składa słowa ze znormalizowanej mantysy i wykładnika w zakresie ±255.
    fn build(neg: bool, mant: u64, exp: i32) -> Flt48 {
        debug_assert!((MANT_MIN..=MANT_MAX).contains(&mant) && exp.abs() <= EXP_MAX);
        let w1 = (if neg { SIGN } else { 0 }) | (mant >> 15) as u32;
        let w2 =
            (if exp < 0 { SIGN } else { 0 }) | (((mant & 0x7FFF) as u32) << 8) | exp.unsigned_abs();
        Flt48 { w1, w2 }
    }

    /// Rozkład na (ujemna, mantysa 38-bitowa znormalizowana, wykładnik `c`):
    /// wartość `±mant · 2^-38 · 2^c`. Zero daje `(false, 0, 0)`.
    pub fn to_parts(self) -> (bool, u64, i32) {
        let p = self.parts();
        (p.neg, p.mant, p.exp)
    }

    /// Składa liczbę z (znak, mantysa `2^37 ≤ m < 2^38`, wykładnik `|c| ≤ 255`);
    /// `None` poza tymi zakresami. Mantysa 0 daje kanoniczne zero.
    pub fn from_parts(neg: bool, mant: u64, exp: i32) -> Option<Flt48> {
        if mant == 0 {
            return Some(Flt48::ZERO);
        }
        if !(MANT_MIN..=MANT_MAX).contains(&mant) || exp.abs() > EXP_MAX {
            return None;
        }
        Some(Self::build(neg, mant, exp))
    }

    /// Z liczby całkowitej: bez zmiany wartości [G 62], 03 §6.3.
    pub fn from_int24(i: Int24) -> Flt48 {
        let v = i.to_i32();
        if v == 0 {
            return Flt48::ZERO;
        }
        let m = u64::from(v.unsigned_abs());
        let p = 63 - m.leading_zeros() as i32;
        Self::build(v < 0, m << (37 - p), p + 1)
    }

    /// Składa wynik `±r · 2^scale` z zaokrągleniem do 38 bitów (`ROUNDING`)
    /// i kontrolą zakresu według `mode` (03 §7.2).
    fn pack(neg: bool, r: u128, scale: i32, mode: OverflowMode) -> FltResult {
        if r == 0 {
            return Ok(Flt48::ZERO);
        }
        let p = 127 - r.leading_zeros() as i32;
        let shift = p + 1 - MANT_BITS as i32;
        let mut q;
        if shift > 0 {
            q = r >> shift;
            // PO 1.1
            if ROUNDING == Rounding::HalfUp && (r >> (shift - 1)) & 1 == 1 {
                q += 1;
            }
        } else {
            q = r << (-shift);
        }
        let mut exp = scale + shift + MANT_BITS as i32;
        if q == 1 << MANT_BITS {
            q >>= 1;
            exp += 1;
        }
        if exp > EXP_MAX {
            return match mode {
                OverflowMode::Error => Err(FltError::Overflow { negative: neg }),
                OverflowMode::Saturate => Ok(if neg { Flt48::MIN } else { Flt48::MAX }),
            };
        }
        if exp < -EXP_MAX {
            return match mode {
                OverflowMode::Error => Err(FltError::Underflow),
                OverflowMode::Saturate => Ok(Flt48::ZERO),
            };
        }
        Ok(Self::build(neg, q as u64, exp))
    }

    /// Negacja (zero zostaje kanonicznym +0).
    pub fn neg(self) -> Flt48 {
        if self.is_zero() {
            Flt48::ZERO
        } else {
            Flt48 {
                w1: self.w1 ^ SIGN,
                w2: self.w2,
            }
        }
    }

    /// Wartość bezwzględna (`ABS`).
    pub fn abs(self) -> Flt48 {
        if self.is_zero() {
            Flt48::ZERO
        } else {
            Flt48 {
                w1: self.w1 & !SIGN,
                w2: self.w2,
            }
        }
    }

    /// Dodawanie (`DOZ`) [KO 76].
    pub fn add(self, o: Flt48, mode: OverflowMode) -> FltResult {
        let (a, b) = (self.parts(), o.parts());
        if a.mant == 0 || b.mant == 0 {
            let x = if a.mant == 0 { b } else { a };
            return Self::pack(x.neg, u128::from(x.mant), x.exp - 38, mode);
        }
        let (big, small) = if a.exp >= b.exp { (a, b) } else { (b, a) };
        let d = (big.exp - small.exp) as u32;
        let big_v = u128::from(big.mant) << GUARD;
        let full = u128::from(small.mant) << GUARD;
        let small_v = if d >= 127 {
            1 // tylko „lepki” bit: wartość > 0, ale pomijalnie mała
        } else {
            let lost = full & ((1u128 << d) - 1) != 0;
            (full >> d) | u128::from(lost)
        };
        let scale = big.exp - 38 - GUARD as i32;
        if big.neg == small.neg {
            Self::pack(big.neg, big_v + small_v, scale, mode)
        } else if big_v >= small_v {
            Self::pack(big.neg, big_v - small_v, scale, mode)
        } else {
            Self::pack(small.neg, small_v - big_v, scale, mode)
        }
    }

    /// Odejmowanie (`ODZ`) [KO 76].
    pub fn sub(self, o: Flt48, mode: OverflowMode) -> FltResult {
        self.add(o.neg(), mode)
    }

    /// Mnożenie (`MNZ`) [KO 77].
    pub fn mul(self, o: Flt48, mode: OverflowMode) -> FltResult {
        let (a, b) = (self.parts(), o.parts());
        if a.mant == 0 || b.mant == 0 {
            return Ok(Flt48::ZERO);
        }
        let r = u128::from(a.mant) * u128::from(b.mant);
        Self::pack(a.neg != b.neg, r, a.exp + b.exp - 76, mode)
    }

    /// Dzielenie (`DZZ`) [KO 77]: dzielnik 0 → `ZZ` (także przy `NIWELUJ: TAK`).
    pub fn div(self, o: Flt48, mode: OverflowMode) -> FltResult {
        let (a, b) = (self.parts(), o.parts());
        if b.mant == 0 {
            return Err(FltError::DivideByZero);
        }
        if a.mant == 0 {
            return Ok(Flt48::ZERO);
        }
        let r = (u128::from(a.mant) << GUARD) / u128::from(b.mant);
        Self::pack(a.neg != b.neg, r, a.exp - b.exp - GUARD as i32, mode)
    }

    /// Potęga o wykładniku całkowitym (`*`), 03 §6.1 [G 49–51]: iloczyn `p2` razy
    /// (kolejne mnożenia, zaokrąglane po każdym), `p2 = 0` → `1.` (także `0*0`),
    /// `p2 < 0` → błąd. Potęga o wykładniku ułamkowym należy do funkcji, nie do tego typu.
    // PO 1.16: kolejność mnożeń wpływa na zaokrąglenie; przyjęto sekwencyjną.
    pub fn pow_int(self, exp: Int24, mode: OverflowMode) -> Result<FltResult, PowError> {
        let e = exp.to_i32();
        if e < 0 {
            return Err(PowError::NegativeExponent);
        }
        let mut acc = Flt48::ONE;
        for _ in 0..e {
            match acc.mul(self, mode) {
                Ok(v) => acc = v,
                err => return Ok(err),
            }
            if acc.is_zero() {
                break;
            }
        }
        Ok(Ok(acc))
    }

    /// Przypisanie ułamkowa → całkowita [G 61–62]: zaokrąglenie do całości (połówka
    /// w górę co do modułu; ujemne wg `NEG_HALF`), potem odcięcie części ułamkowej.
    /// Poza ±8 388 607: nadmiar stałoprzecinkowy (drugie pole), wartość wg polityki `Int24`.
    pub fn to_int24_round(self) -> Checked {
        let p = self.parts();
        let tie_down = p.neg && NEG_HALF == NegHalf::TowardPlusInf; // PO 1.3
        self.to_int(true, tie_down)
    }

    /// `ENT(X)` [G 304]: część całkowita bez zaokrąglenia, obcięcie ku zeru
    /// (PO 1.4). Nadmiar jak w `to_int24_round`.
    pub fn ent(self) -> Checked {
        self.to_int(false, false)
    }

    fn to_int(self, round: bool, tie_down: bool) -> Checked {
        let p = self.parts();
        if p.mant == 0 {
            return (Int24::ZERO, false);
        }
        // |wartość| = mant · 2^(exp−38).
        let s = MANT_BITS as i32 - p.exp;
        let mag: u128 = if s <= 0 {
            if -s >= 64 {
                // Daleko poza zakresem; młodsze 24 bity to zera (s ≥ 24 przesunięcia).
                1 << 24
            } else {
                u128::from(p.mant) << (-s)
            }
        } else if s > 64 {
            0
        } else {
            let m = u128::from(p.mant);
            let q = m >> s;
            if round && (m >> (s - 1)) & 1 == 1 {
                let tie = m & ((1u128 << (s - 1)) - 1) == 0;
                if tie && tie_down {
                    q
                } else {
                    q + 1
                }
            } else {
                q
            }
        };
        let signed = if mag > Int24::MAX.to_i32() as u128 {
            // Poza zakresem: zostaw młodsze 24 bity i znacznik „za dużo”.
            let v = ((mag & u128::from(WORD)) | (1 << 24)) as i64;
            if p.neg {
                -v
            } else {
                v
            }
        } else if p.neg {
            -(mag as i64)
        } else {
            mag as i64
        };
        Int24::from_i64(signed)
    }

    /// Porównanie wartości (±0 równe) — dla `GDY a > b` i `a = b` [G 85, 87].
    pub fn compare(self, o: Flt48) -> Ordering {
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

    /// `GDY self > o`.
    pub fn gt(self, o: Flt48) -> bool {
        self.compare(o) == Ordering::Greater
    }

    /// `GDY self = o` (dwa zera równe niezależnie od znaków).
    pub fn eq_value(self, o: Flt48) -> bool {
        self.compare(o) == Ordering::Equal
    }

    /// Przybliżenie `f64` — **tylko do testów i diagnostyki**; arytmetyka typu go nie używa.
    pub fn to_f64(self) -> f64 {
        let p = self.parts();
        if p.mant == 0 {
            return 0.0;
        }
        let v = p.mant as f64 * 2f64.powi(p.exp - MANT_BITS as i32);
        if p.neg {
            -v
        } else {
            v
        }
    }
}

impl PartialEq for Flt48 {
    fn eq(&self, o: &Self) -> bool {
        self.compare(*o) == Ordering::Equal
    }
}
impl Eq for Flt48 {}
impl PartialOrd for Flt48 {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Flt48 {
    fn cmp(&self, o: &Self) -> Ordering {
        self.compare(*o)
    }
}
impl Hash for Flt48 {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let p = self.parts();
        (p.neg, p.mant, p.exp).hash(h);
    }
}
impl Default for Flt48 {
    fn default() -> Self {
        Flt48::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const E: OverflowMode = OverflowMode::Error;
    const S: OverflowMode = OverflowMode::Saturate;

    fn i(v: i32) -> Int24 {
        Int24::from_i32(v).0
    }
    fn f(v: i32) -> Flt48 {
        Flt48::from_int24(i(v))
    }
    fn oct(w1: u32, w2: u32) -> Flt48 {
        Flt48::from_words(w1, w2)
    }
    /// Pełne słowa jako dwie ósemki 8-cyfrowe.
    fn words(x: Flt48) -> (u32, u32) {
        x.to_words()
    }

    #[test]
    fn t15_word_patterns() {
        // 03 T15 [G 29]: 0.5 = 2000.0000.0000.0000
        let half = f(1).div(f(2), E).unwrap();
        assert_eq!(words(half), (0o2000_0000, 0));
        assert_eq!(words(half.neg()), (0o6000_0000, 0));
        assert_eq!(words(f(2)), (0o2000_0000, 2));
        assert_eq!(
            words(f(1).div(f(8), E).unwrap()),
            (0o2000_0000, 0o4000_0002)
        );
        assert_eq!(words(f(-2)), (0o6000_0000, 2));
        // 0.1 = 3146.3146.5463.1403 (G 29, rys. 4)
        assert_eq!(
            words(f(1).div(f(10), E).unwrap()),
            (0o3146_3146, 0o5463_1403)
        );
    }

    #[test]
    fn t16_canonical_zero() {
        // 03 T16 [G 29, 31]: 0000.0000.4000.0377
        assert_eq!(words(Flt48::ZERO), (0, 0o4000_0377));
        assert_eq!(words(f(0)), (0, 0o4000_0377));
        assert!(Flt48::ZERO.is_normalized());
        assert_eq!(words(f(5).sub(f(5), E).unwrap()), (0, 0o4000_0377));
        assert_eq!(words(f(0).mul(f(7), E).unwrap()), (0, 0o4000_0377));
        assert_eq!(words(Flt48::ZERO.neg()), (0, 0o4000_0377));
    }

    #[test]
    fn words_roundtrip_and_limits() {
        for &(a, b) in &[(0o3146_3146, 0o5463_1403), (0o2000_0000, 0o4000_0002)] {
            assert_eq!(oct(a, b).to_words(), (a, b));
        }
        // Granice zakresu [G 24]
        assert_eq!(words(Flt48::MAX), (0o3777_7777, 0o3777_7777));
        assert_eq!(words(Flt48::MIN_POSITIVE), (0o2000_0000, 0o4000_0377));
        assert_eq!(Flt48::MAX.neg(), Flt48::MIN);
        // bity powyżej 24 odrzucane
        assert_eq!(
            Flt48::from_words(0xFF00_0000, 0xAB00_0000).to_words(),
            (0, 0)
        );
    }

    #[test]
    fn denormalized_and_negative_zero_words() {
        // −0.: bit znaku w słowie 1, mantysa 0: wartościowo zero, słowa zachowane.
        let nz = oct(0o4000_0000, 0o4000_0377);
        assert!(nz.is_zero() && !nz.is_negative() && !nz.is_normalized());
        assert_eq!(nz.to_words(), (0o4000_0000, 0o4000_0377));
        assert_eq!(nz, Flt48::ZERO);
        // GDY: dwa zera równe, > niespełnione [G 85, 87]
        assert!(nz.eq_value(Flt48::ZERO) && !nz.gt(Flt48::ZERO) && !Flt48::ZERO.gt(nz));
        // Nienormalizowane 1.0 jako 0.25·2^2: liczone wg wartości.
        let dn = oct(0o1000_0000, 2);
        assert!(!dn.is_normalized());
        assert_eq!(dn, f(1));
        assert_eq!(dn.add(f(1), E).unwrap(), f(2));
    }

    #[test]
    fn from_int24_exact() {
        for v in [1, -1, 2, 3, 11, -21, 33, 1000, 8_388_607, -8_388_607] {
            assert_eq!(f(v).to_f64(), f64::from(v));
            assert!(f(v).is_normalized());
        }
        assert_eq!(f(8_388_607).ent(), (i(8_388_607), false));
    }

    #[test]
    fn t25_t27_assign_rounding() {
        // 03 T25–T27 [G 62]
        let a = f(76).div(f(10), E).unwrap(); // 7.6
        assert_eq!(a.to_int24_round(), (i(8), false));
        let h = f(15).div(f(2), E).unwrap(); // 7.5
        assert_eq!(h.to_int24_round(), (i(8), false));
        assert_eq!(h.ent(), (i(7), false));
        let a2 = Flt48::from_int24(i(8)).add(Flt48::ONE, E).unwrap();
        assert_eq!(a2, f(9));
        // PO 1.3: ujemne połówki od zera
        assert_eq!(h.neg().to_int24_round(), (i(-8), false));
        assert_eq!(h.neg().ent(), (i(-7), false)); // PO 1.4
        let small = f(1).div(f(4), E).unwrap();
        assert_eq!(small.to_int24_round(), (i(0), false));
        let half = f(1).div(f(2), E).unwrap();
        assert_eq!(half.to_int24_round(), (i(1), false));
        assert_eq!(f(-3).to_int24_round(), (i(-3), false));
    }

    #[test]
    fn to_int_overflow() {
        // 03 §6.3, §6.4: poza zakresem Int24 ustawiony nadmiar stałoprzecinkowy.
        let big = f(8_388_607).add(f(1), E).unwrap(); // 2^23
        assert!(big.to_int24_round().1);
        assert!(big.ent().1);
        let huge = Flt48::MAX;
        assert!(huge.to_int24_round().1 && huge.ent().1);
        assert!(Flt48::MIN.ent().1);
        // 8388607.5 zaokrągla się do 2^23: nadmiar; 8388606.5 do 8388607: bez.
        let half = f(1).div(f(2), E).unwrap();
        let x = f(8_388_607).add(half, E).unwrap();
        assert!(x.to_int24_round().1);
        assert_eq!(x.ent(), (i(8_388_607), false));
        let y = f(8_388_606).add(half, E).unwrap();
        assert_eq!(y.to_int24_round(), (i(8_388_607), false));
        // zawinięcie 24-bitowe (PO 1.2): 2^23 + 5 → młodsze 24 bity
        let z = f(8_388_607).add(f(6), E).unwrap();
        let (v, o) = z.ent();
        assert!(o);
        assert_eq!(v.to_word(), (1 << 23) + 5);
    }

    #[test]
    fn t28_t29_style_expression() {
        // T28 [G 62]: 10^8 / 10^6 = 100. (potęgi ułamkowe)
        let ten = f(10);
        let p8 = Flt48::from_int24(i(10)).pow_int(i(8), E).unwrap().unwrap();
        let p6 = ten.pow_int(i(6), E).unwrap().unwrap();
        assert_eq!(p8.div(p6, E).unwrap().to_int24_round(), (i(100), false));
    }

    #[test]
    fn t23_division_always_fractional() {
        // T23 [G 54]: 4/2 = 2.
        assert_eq!(f(4).div(f(2), E).unwrap(), f(2));
        assert!((f(1).div(f(3), E).unwrap().to_f64() - 1.0 / 3.0).abs() < 1e-11);
    }

    #[test]
    fn t30_pow() {
        // T30 [G 50]: 0*0 = 1.; wykładnik 0 → 1.
        assert_eq!(Flt48::ZERO.pow_int(i(0), E), Ok(Ok(Flt48::ONE)));
        assert_eq!(f(7).pow_int(i(0), E), Ok(Ok(Flt48::ONE)));
        assert_eq!(f(3).pow_int(i(3), E), Ok(Ok(f(27))));
        assert_eq!(f(-3).pow_int(i(3), E), Ok(Ok(f(-27)))); // T32 [G 50–51]
        assert_eq!(f(0).pow_int(i(5), E), Ok(Ok(Flt48::ZERO)));
        // T31: wykładnik całkowity ujemny błędny
        assert_eq!(f(2).pow_int(i(-3), E), Err(PowError::NegativeExponent));
        // nadmiar w potędze
        assert_eq!(
            f(10).pow_int(i(100), E),
            Ok(Err(FltError::Overflow { negative: false }))
        );
        assert_eq!(f(10).pow_int(i(100), S), Ok(Ok(Flt48::MAX)));
    }

    #[test]
    fn t38_overflow_saturate() {
        // T38 [G 253]
        let big = Flt48::MAX;
        assert_eq!(big.add(big, S), Ok(Flt48::MAX));
        assert_eq!(big.neg().add(big.neg(), S), Ok(Flt48::MIN));
        assert_eq!(big.mul(f(2), S), Ok(Flt48::MAX));
        assert_eq!(big.mul(f(-2), S), Ok(Flt48::MIN));
        // T40: bez NIWELUJ → ZN
        let e = big.mul(f(2), E).unwrap_err();
        assert_eq!(e, FltError::Overflow { negative: false });
        assert_eq!(e.code(), HCode::Zn);
        assert_eq!(big.neg().mul(f(2), E).unwrap_err().code(), HCode::Zn);
        // wynik dokładnie MAX: bez nadmiaru
        assert_eq!(big.mul(Flt48::ONE, E), Ok(big));
        // 2^255 (poza zakresem: MAX + najmłodszy bit) → nadmiar
        let pow255 = Flt48::from_words(0o2000_0000, 0o377); // 0.5·2^255
        assert!(pow255.mul(f(2), E).is_err());
    }

    #[test]
    fn t39_underflow() {
        // T39 [G 253]: niedomiar → zero; T40 → ZP
        let tiny = Flt48::MIN_POSITIVE;
        assert_eq!(tiny.mul(Flt48::ONE, E), Ok(tiny));
        let half = f(1).div(f(2), E).unwrap();
        assert_eq!(tiny.mul(half, S), Ok(Flt48::ZERO));
        assert_eq!(words(tiny.mul(half, S).unwrap()), (0, 0o4000_0377));
        let e = tiny.mul(half, E).unwrap_err();
        assert_eq!(e, FltError::Underflow);
        assert_eq!(e.code(), HCode::Zp);
        assert_eq!(tiny.div(f(2), E), Err(FltError::Underflow));
        // Kasowanie do wartości < 2^-256 też jest niedomiarem: 0.75·2^-255 − 2^-256 = 2^-257
        let t3 = Flt48::from_words(0o3000_0000, 0o4000_0377);
        assert_eq!(t3.sub(tiny, E), Err(FltError::Underflow));
        assert_eq!(t3.sub(tiny, S), Ok(Flt48::ZERO));
    }

    #[test]
    fn t42_divide_by_zero() {
        // T42 [G 390]: ZZ, także przy NIWELUJ: TAK (PO 1.5)
        assert_eq!(f(1).div(Flt48::ZERO, E), Err(FltError::DivideByZero));
        assert_eq!(f(1).div(Flt48::ZERO, S), Err(FltError::DivideByZero));
        assert_eq!(
            Flt48::ZERO.div(Flt48::ZERO, E).unwrap_err().code(),
            HCode::Zz
        );
        assert_eq!(Flt48::ZERO.div(f(3), E), Ok(Flt48::ZERO));
    }

    #[test]
    fn rounding_half_up() {
        // PO 1.1: 2^38+1 mantysa z (2^38+1)·2^-38: dodanie 2^-39 do 1 zaokrągla w górę.
        let one = Flt48::ONE;
        let tiny = one
            .div(f(2), E)
            .unwrap()
            .div(Flt48::from_words(0o2000_0000, 40), E)
            .unwrap();
        // tiny = 0.5 / 2^39 = 2^-40; 1 + 2^-40 → 1 (poniżej połówki 2^-39)
        assert_eq!(one.add(tiny, E).unwrap(), one);
        // 1 + 2^-38: najmłodszy bit mantysy przy wykładniku 1 ma wagę 2^-37 → połówka = 2^-38 → w górę
        let half_ulp = Flt48::from_words(0o2000_0000, 0o4000_0000 | 37); // 0.5·2^-37 = 2^-38
        let up = one.add(half_ulp, E).unwrap();
        assert_eq!(up.to_f64(), 1.0 + 2f64.powi(-37));
        // poniżej połówki
        let below = Flt48::from_words(0o2000_0000, 0o4000_0000 | 38); // 2^-39
        assert_eq!(one.add(below, E).unwrap(), one);
        // odejmowanie tuż poniżej: 1 − 2^-39 = 0.5·2^1 − ..., mantysa 0.1111..1|1 → zaokrąglone do 1.
        assert_eq!(one.sub(below, E).unwrap(), one);
    }

    #[test]
    fn props_commutative_identity() {
        let vals: Vec<Flt48> = [0, 1, -1, 2, 3, 7, -10, 99, 1000, 8_388_607, -8_388_607]
            .iter()
            .flat_map(|&n| {
                let a = f(n);
                [a, a.div(f(3), E).unwrap(), a.div(f(1000), E).unwrap()]
            })
            .collect();
        for &a in &vals {
            assert_eq!(a.mul(Flt48::ONE, E).unwrap(), a); // x·1 = x
            assert_eq!(a.add(Flt48::ZERO, E).unwrap(), a);
            assert_eq!(a.sub(a, E).unwrap(), Flt48::ZERO);
            assert_eq!(a.neg().neg(), a);
            assert!(a.abs() >= Flt48::ZERO);
            assert!(a.add(Flt48::ZERO, E).unwrap().is_normalized());
            for &b in &vals {
                assert_eq!(a.add(b, E).unwrap(), b.add(a, E).unwrap());
                assert_eq!(a.mul(b, E).unwrap(), b.mul(a, E).unwrap());
                assert_eq!(a.sub(b, E).unwrap(), b.sub(a, E).unwrap().neg());
                for r in [a.add(b, E).unwrap(), a.mul(b, E).unwrap()] {
                    assert!(r.is_normalized());
                }
                assert_eq!(a.compare(b), b.compare(a).reverse());
            }
        }
    }

    #[test]
    fn props_against_f64() {
        // Wartości o 24-bitowych mantysach: f64 liczy dokładnie, więc wynik ma
        // się zgadzać z zaokrągleniem do 38 bitów (tolerancja 2^-38 względna).
        let ns = [1, 3, 7, 12345, -99, 8_388_607, -777_777, 65_537];
        for &x in &ns {
            for &y in &ns {
                let (a, b) = (f(x), f(y));
                let chk = |got: Flt48, want: f64| {
                    let rel = ((got.to_f64() - want) / want).abs();
                    assert!(rel <= 2f64.powi(-37), "{x} {y}: {} vs {want}", got.to_f64());
                };
                chk(a.mul(b, E).unwrap(), f64::from(x) * f64::from(y));
                chk(a.div(b, E).unwrap(), f64::from(x) / f64::from(y));
                if x + y != 0 {
                    chk(a.add(b, E).unwrap(), f64::from(x) + f64::from(y));
                }
            }
        }
    }

    #[test]
    fn ordering_gdy() {
        let (a, b) = (f(3), f(-5));
        assert!(a.gt(b) && !b.gt(a) && !a.gt(a) && a.eq_value(a));
        assert!(f(-3).gt(f(-5)));
        assert!(Flt48::ONE.gt(f(1).div(f(2), E).unwrap()));
        assert!(Flt48::ZERO.gt(f(-1)) && f(1).gt(Flt48::ZERO));
        assert!(Flt48::MAX.gt(f(8_388_607)) && Flt48::MIN < f(-8_388_607));
    }

    #[test]
    fn add_far_exponents() {
        // Bardzo różne wykładniki: mniejszy znika (nie przy odejmowaniu bez „lepkiego” bitu).
        let big = Flt48::MAX;
        let tiny = Flt48::MIN_POSITIVE;
        assert_eq!(big.add(tiny, E), Ok(big));
        assert_eq!(big.sub(tiny, E), Ok(big));
        assert_eq!(tiny.sub(big, E), Ok(big.neg()));
        // 1 − 2^-256·… < 1: z połówką w górę daje 1; z obcinaniem byłoby 1−ulp.
        assert_eq!(f(1).sub(tiny, E), Ok(f(1)));
    }
}
