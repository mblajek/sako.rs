//! Liczba całkowita ZAM-41: 24 bity, znak-moduł (03 §1.1, §2.2, [G 27]).
//!
//! Numeracja bitów jest „od lewej” (bit 0 = najstarszy): bit 0 = znak
//! (0 = plus, 1 = minus), bity 1–23 = moduł, jedność na bicie 23 [G 27; KO 61].
//! W `u32` słowo zajmuje 24 najmłodsze bity: znak = `0x80_0000`, moduł = `0x7F_FFFF`.

use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

/// Maska znaku (bit 0 „od lewej”).
const SIGN: u32 = 0x80_0000;
/// Maska modułu (bity 1–23).
const MAG: u32 = 0x7F_FFFF;
/// Maska całego słowa (24 bity).
const WORD: u32 = 0xFF_FFFF;

/// Największa liczba całkowita: 2^23 − 1 = 8 388 607 [G 22].
pub const MAX: i32 = 8_388_607;
/// Najmniejsza liczba całkowita: −8 388 607 [G 23].
pub const MIN: i32 = -8_388_607;

/// Wartość po nadmiarze całkowitym: źródła mówią tylko „błędna” [G 58, 62].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverflowPolicy {
    /// Obcięcie modułu od strony najstarszych bitów, znak bez zmian: |wynik| mod 2^23. Tak działa
    /// sumator maszyny (`DOA`, `ODA`, `MNM` + część młodsza) [zam-41/rozkazy.md §1.1, §2; KO 72].
    TruncateMagnitude,
    /// Zawinięcie do 24 bitów: młodsze 24 bity wyniku w zapisie dopełnieniowym
    /// traktowane jako słowo znak-moduł.
    Wrap24,
    /// Nasycenie do ±8 388 607.
    Saturate,
    /// Zero.
    Zero,
}

/// Przyjęta polityka. // PO 1.2 — obcięcie modułu jak w rozkazach stałoprzecinkowych KO
/// (zachowanie rozkazu pewne; że translator SAKO tłumaczył działania na gołe `DOA`/`MNM` —
/// `[wniosek]`). Wcześniej `Wrap24`; 03 §2.3, §7.1.
pub const OVERFLOW_POLICY: OverflowPolicy = OverflowPolicy::TruncateMagnitude;

/// Liczba całkowita ZAM-41 (słowo 24-bitowe, znak-moduł).
///
/// Zero ujemne (`400.000.00` oktalnie) jest dozwolone jako wzorzec słowa
/// [G 23, 27] i `from_word` je zachowuje. Wartościowo `-0 == +0` (porównania,
/// `to_i32`, `Hash`), a wyniki działań są normalizowane do +0.
// Ujemne zero: 03 §2.2, pytania-otwarte 1.7 (dotyczy ułamkowych; dla całkowitych
// brak sprzecznych źródeł — decyzja: normalizacja wyników do +0).
#[derive(Clone, Copy, Debug, Default)]
pub struct Int24(u32);

/// Wynik działania i informacja o nadmiarze (`true` = nadmiar).
pub type Checked = (Int24, bool);

/// Błąd potęgowania całkowitego.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowError {
    /// Wykładnik całkowity ujemny jest błędny [G 51], 03 §6.1.
    NegativeExponent,
}

// Nazwy add/sub/mul/neg celowo zwracają (wynik, nadmiar), nie implementują std::ops.
#[allow(clippy::should_implement_trait)]
impl Int24 {
    /// +0.
    pub const ZERO: Int24 = Int24(0);
    /// +1.
    pub const ONE: Int24 = Int24(1);
    /// Największa wartość (8 388 607).
    pub const MAX: Int24 = Int24(MAG);
    /// Najmniejsza wartość (−8 388 607).
    pub const MIN: Int24 = Int24(SIGN | MAG);

    /// Surowe słowo 24-bitowe (jak w pamięci; w `u32` młodsze 24 bity).
    pub fn to_word(self) -> u32 {
        self.0
    }

    /// Z surowego słowa; bity powyżej 24. są odrzucane. Zachowuje −0.
    pub fn from_word(w: u32) -> Int24 {
        Int24(w & WORD)
    }

    /// Z `i32`; `true` gdy wartość poza ±8 388 607 (nadmiar, 03 §7.1 pkt 1).
    pub fn from_i32(v: i32) -> Checked {
        Self::from_i64(i64::from(v))
    }

    /// Z `i64` z wykrywaniem nadmiaru i zastosowaniem `OVERFLOW_POLICY`.
    pub fn from_i64(v: i64) -> Checked {
        if (i64::from(MIN)..=i64::from(MAX)).contains(&v) {
            let m = v.unsigned_abs() as u32;
            let s = if v < 0 { SIGN } else { 0 };
            return (Int24(s | m), false);
        }
        let w = match OVERFLOW_POLICY {
            // PO 1.2. Zero wyniku jak inne wyniki działań: +0.
            OverflowPolicy::TruncateMagnitude => {
                let m = (v.unsigned_abs() & u64::from(MAG)) as u32;
                if v < 0 && m != 0 {
                    SIGN | m
                } else {
                    m
                }
            }
            OverflowPolicy::Wrap24 => (v & i64::from(WORD)) as u32,
            OverflowPolicy::Saturate => {
                if v < 0 {
                    SIGN | MAG
                } else {
                    MAG
                }
            }
            OverflowPolicy::Zero => 0,
        };
        (Int24(w), true)
    }

    /// Z `i32` tylko gdy mieści się w zakresie.
    pub fn try_from_i32(v: i32) -> Option<Int24> {
        match Self::from_i32(v) {
            (x, false) => Some(x),
            _ => None,
        }
    }

    /// Wartość jako `i32` (−0 daje 0).
    pub fn to_i32(self) -> i32 {
        let m = (self.0 & MAG) as i32;
        if self.0 & SIGN != 0 {
            -m
        } else {
            m
        }
    }

    /// Czy zero (+0 lub −0).
    pub fn is_zero(self) -> bool {
        self.0 & MAG == 0
    }

    /// Czy ujemna (−0 nie jest ujemna wartościowo).
    pub fn is_negative(self) -> bool {
        self.0 & SIGN != 0 && !self.is_zero()
    }

    /// Dodawanie.
    pub fn add(self, o: Int24) -> Checked {
        Self::from_i64(i64::from(self.to_i32()) + i64::from(o.to_i32()))
    }

    /// Odejmowanie.
    pub fn sub(self, o: Int24) -> Checked {
        Self::from_i64(i64::from(self.to_i32()) - i64::from(o.to_i32()))
    }

    /// Mnożenie (znak `◊`).
    pub fn mul(self, o: Int24) -> Checked {
        Self::from_i64(i64::from(self.to_i32()) * i64::from(o.to_i32()))
    }

    /// Negacja (nigdy nie przekracza zakresu; wynik −0 normalizowany do +0).
    pub fn neg(self) -> Checked {
        Self::from_i64(-i64::from(self.to_i32()))
    }

    /// Wartość bezwzględna (`ABS`).
    pub fn abs(self) -> Checked {
        Self::from_i64(i64::from(self.to_i32()).abs())
    }

    /// `DIV(X,Y)`: część całkowita ilorazu (obcięcie ku zeru). Dla Y=0:
    /// nadmiar i wartość 0 [G 303], 03 §6.4.
    // Obcięcie ku zeru — przyjęte [wniosek]; G 303 mówi „część całkowita ilorazu”.
    pub fn div_int(self, y: Int24) -> Checked {
        if y.is_zero() {
            return (Int24::ZERO, true);
        }
        Self::from_i64(i64::from(self.to_i32()) / i64::from(y.to_i32()))
    }

    /// `MOD(X,Y)`: reszta, `X − Y·DIV(X,Y)` (znak jak dzielnej). Dla Y=0:
    /// nadmiar i wartość 0 [G 303], 03 §6.4.
    pub fn mod_int(self, y: Int24) -> Checked {
        if y.is_zero() {
            return (Int24::ZERO, true);
        }
        Self::from_i64(i64::from(self.to_i32()) % i64::from(y.to_i32()))
    }

    /// Potęga całkowita (`*`): wykładnik ujemny = błąd [G 51]; `0*0 = 1` w ZAM-41
    /// [G 49–50], 03 §6.1. Nadmiar zgłaszany w drugim polu.
    pub fn pow(self, exp: Int24) -> Result<Checked, PowError> {
        let e = exp.to_i32();
        if e < 0 {
            return Err(PowError::NegativeExponent);
        }
        let mut acc = Int24::ONE;
        let mut ovf = false;
        for _ in 0..e {
            let (v, o) = acc.mul(self);
            acc = v;
            if o {
                // Po nadmiarze wartość i tak jest „błędna” — nie liczymy dalej.
                ovf = true;
                break;
            }
            // Skróty dla podstaw 0, ±1: kolejne mnożenia nic nie zmienią
            // poza znakiem, więc wynik wyznacza parzystość wykładnika.
            if matches!(self.to_i32(), 0 | 1) {
                break;
            }
        }
        if !ovf && self.to_i32() == -1 {
            acc = if e % 2 == 0 { Int24::ONE } else { self };
        }
        Ok((acc, ovf))
    }
}

impl PartialEq for Int24 {
    fn eq(&self, o: &Self) -> bool {
        self.to_i32() == o.to_i32()
    }
}
impl Eq for Int24 {}
impl PartialOrd for Int24 {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Int24 {
    fn cmp(&self, o: &Self) -> Ordering {
        self.to_i32().cmp(&o.to_i32())
    }
}
impl Hash for Int24 {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.to_i32().hash(h);
    }
}
impl std::fmt::Display for Int24 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.to_i32().fmt(f)
    }
}

/// Wskaźnik nadmiaru stałoprzecinkowego (03 §7.1, [G 103]): przed startem NIE,
/// ustawiany na TAK przez nadmiar, kasowany wyłącznie przez `GDY BYL NADMIAR`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverflowFlag(bool);

impl OverflowFlag {
    /// Stan NIE.
    pub fn new() -> Self {
        OverflowFlag(false)
    }

    /// Czy stan TAK (bez zmiany).
    pub fn is_set(self) -> bool {
        self.0
    }

    /// Ustawia TAK; ponowny nadmiar niczego nie zmienia [G 103].
    pub fn set(&mut self) {
        self.0 = true;
    }

    /// Zapisuje nadmiar z wyniku działania i zwraca samą wartość.
    pub fn absorb(&mut self, (v, ovf): Checked) -> Int24 {
        if ovf {
            self.set();
        }
        v
    }

    /// `GDY BYL NADMIAR`: zwraca stan, a przy TAK kasuje go na NIE [G 103].
    /// Jedyny sposób na przejście TAK → NIE.
    pub fn test_and_clear(&mut self) -> bool {
        std::mem::take(&mut self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn i(v: i32) -> Int24 {
        Int24::try_from_i32(v).unwrap()
    }

    #[test]
    fn word_patterns() {
        // rys. 2, 03 §3.1.3: +11 → bity 20–23 = 1011, oktalnie 00000013
        assert_eq!(i(11).to_word(), 0o13);
        assert_eq!(format!("{:08o}", i(11).to_word()), "00000013");
        // T13 [JL 24]: −21 → bit 0 = 1, bity 19–23 = 10101
        assert_eq!(i(-21).to_word(), SIGN | 0b10101);
        // T14 [JL 26]: 33 → 00000041
        assert_eq!(format!("{:08o}", i(33).to_word()), "00000041");
        // T12 [G 27]: 0 = +0, 400.000.00 = −0
        assert_eq!(Int24::from_word(0o40000000).to_word(), 0o40000000);
        assert_eq!(Int24::from_word(0o7).to_i32(), 7);
        assert_eq!(Int24::MAX.to_word(), 0o37777777);
        assert_eq!(Int24::MIN.to_word(), 0o77777777);
        assert_eq!(Int24::from_word(0xFF00_0001).to_word(), 1);
    }

    #[test]
    fn negative_zero() {
        // T2 [G 23]: −0 poprawne; wartościowo równe +0
        let nz = Int24::from_word(0o40000000);
        assert_eq!(nz.to_i32(), 0);
        assert_eq!(nz, Int24::ZERO);
        assert!(nz.is_zero() && !nz.is_negative());
        assert_eq!(nz.neg().0.to_word(), 0);
        assert_eq!(i(-5).add(i(5)).0.to_word(), 0);
        assert_eq!(i(0).mul(i(-5)).0.to_word(), 0);
    }

    #[test]
    fn range_edges() {
        // T1–T3 [G 22–23]
        assert_eq!(Int24::from_i32(8_388_607), (Int24::MAX, false));
        assert_eq!(Int24::from_i32(-8_388_607), (Int24::MIN, false));
        assert!(Int24::from_i32(8_388_608).1);
        assert!(Int24::from_i32(-8_388_608).1);
        assert_eq!(Int24::try_from_i32(8_388_608), None);
        assert_eq!(Int24::MAX.to_i32(), MAX);
        assert_eq!(Int24::MIN.to_i32(), MIN);
        assert!(Int24::from_i32(i32::MAX).1);
    }

    #[test]
    fn arithmetic() {
        // T21 [G 52]: 2◊3 = 6; T24 [G 57]
        assert_eq!(i(2).mul(i(3)), (i(6), false));
        assert_eq!(i(7).sub(i(3)).0.add(i(8).sub(i(4)).0), (i(8), false));
        assert_eq!(i(-7).abs(), (i(7), false));
        assert_eq!(Int24::MIN.neg(), (Int24::MAX, false));
        assert!(Int24::MAX.add(Int24::ONE).1);
        assert!(Int24::MIN.sub(Int24::ONE).1);
    }

    #[test]
    fn overflow_t36_t37() {
        // T37 [G 113]: 8000 000 + 7000 000 > 8 388 607
        let (v, o) = i(8_000_000).add(i(7_000_000));
        assert!(o);
        // PO 1.2: obcięcie modułu (KO), znak bez zmian: 15 000 000 mod 2^23 = 6 611 392
        assert_eq!(v.to_i32(), 15_000_000 - (1 << 23));
        // ujemne: znak zostaje, moduł obcięty
        let (w, o) = i(-8_000_000).sub(i(7_000_000));
        assert!(o);
        assert_eq!(w.to_i32(), -(15_000_000 - (1 << 23)));
        // 2^23 → +0 (moduł 0)
        assert_eq!(Int24::MAX.add(Int24::ONE), (Int24::ZERO, true));
        // T29 [G 63]: 10^8 przekracza zakres
        assert!(i(10).pow(i(8)).unwrap().1);
    }

    #[test]
    fn div_mod_t41() {
        // T41 [G 303]: MOD(5,0), DIV(5,0) → nadmiar, wartość 0
        assert_eq!(i(5).div_int(i(0)), (Int24::ZERO, true));
        assert_eq!(i(5).mod_int(i(0)), (Int24::ZERO, true));
        assert_eq!(i(7).div_int(i(2)), (i(3), false));
        assert_eq!(i(7).mod_int(i(2)), (i(1), false));
        assert_eq!(i(-7).div_int(i(2)), (i(-3), false));
        assert_eq!(i(-7).mod_int(i(2)), (i(-1), false));
    }

    #[test]
    fn pow_rules() {
        // T30 [G 50]: 0*0 = 1, 3*0 = 1
        assert_eq!(i(0).pow(i(0)), Ok((i(1), false)));
        assert_eq!(i(3).pow(i(0)), Ok((i(1), false)));
        assert_eq!(i(2).pow(i(10)), Ok((i(1024), false)));
        assert_eq!(i(-2).pow(i(3)), Ok((i(-8), false)));
        assert_eq!(i(0).pow(i(5)), Ok((i(0), false)));
        assert_eq!(i(-1).pow(i(8_000_001)), Ok((i(-1), false)));
        assert_eq!(i(-1).pow(i(8_000_000)), Ok((i(1), false)));
        assert_eq!(i(1).pow(Int24::MAX), Ok((i(1), false)));
        // T31 [G 51]: wykładnik ujemny = błąd
        assert_eq!(i(2).pow(i(-3)), Err(PowError::NegativeExponent));
        assert!(i(2).pow(i(23)).unwrap().1);
        assert_eq!(i(2).pow(i(22)), Ok((i(4_194_304), false)));
    }

    #[test]
    fn comparisons() {
        assert!(i(-3) < i(2));
        assert!(Int24::MIN < Int24::MAX);
        assert_eq!(i(4).cmp(&i(4)), Ordering::Equal);
    }

    #[test]
    fn flag_t35() {
        // T35 [G 104] i 03 §7.1: kasowany tylko przez GDY BYL NADMIAR
        let mut f = OverflowFlag::new();
        assert!(!f.is_set());
        assert!(!f.test_and_clear());
        let v = f.absorb(Int24::MAX.add(Int24::ONE));
        assert!(f.is_set());
        let _ = v;
        f.absorb(i(1).add(i(1))); // brak nadmiaru nie kasuje
        assert!(f.is_set());
        f.absorb(Int24::MAX.add(Int24::ONE)); // ponowny nadmiar bez zmiany
        assert!(f.is_set());
        assert!(f.test_and_clear());
        assert!(!f.is_set());
        // MOD(5,0) ustawia wskaźnik
        f.absorb(i(5).mod_int(i(0)));
        assert!(f.is_set());
    }
}
