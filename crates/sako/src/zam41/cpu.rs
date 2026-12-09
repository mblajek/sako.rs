//! Procesor ZAM-41: jeden krok rozkazu programu użytkowego (F = 0, D = 0)
//! [docs/zam-41/architektura.md §2–§4, rozkazy.md §1–§6; docs/interpreter.md §3.7].
//!
//! Słowa to 24 bity w `u32` (górne bity zawsze 0), bit 0 specyfikacji = bit 23 w `u32`.
//! Liczby są znak-moduł z ±0. Moduł nie zna interpretera: zatrzymuje się z powodem [`Stop`].

use crate::num::flt48::{Flt48, FltError, OverflowMode};

/// Maks. liczba słów pośrednich w łańcuchu adresowania.
// PO 11.2: rys. 11 startuje z w = 6 (6 skoków pośrednich); tekst „nie więcej niż 7 razy”
// liczy modyfikację na poziomie rozkazu + 6 pośrednich [ARCH §4, KO 69].
pub const INDIRECT_LEVELS: u32 = 6;

const SIGN: u32 = 1 << 23;
const MAG: u32 = SIGN - 1;
const WORD: u32 = 0xFF_FFFF;
const LR_MASK: u32 = (crate::zam41::ADDR_LIMIT - 1) as u32;
const AD_MASK: u32 = 0x3_FFFF;

/// Powód zatrzymania (decyzję podejmuje gospodarz).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// `STO x` (parametr 9-bitowy); LR wskazuje na `STO`.
    Sto(u32),
    /// Rozkaz nielegalny przy F = 0: OWW, PLA, PDG, za długi łańcuch pośredni.
    Illegal { addr: u32, word: u32 },
    /// `SDY param`; LR wskazuje na rozkaz `SDY` (nie zapisujemy PAO(0)) [ARCH §10 pkt 6].
    Sdy { param: u32 },
    /// Dostęp do słowa spoza pamięci (także pobranie rozkazu).
    Memory { addr: u32 },
}

/// Rejestry procesora.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cpu {
    pub a: u32,
    pub m: u32,
    pub b: u32,
    /// Licznik rozkazów (15 bitów) [ARCH §2].
    // [wniosek] skok na adres ≥ 2^15 jest obcinany do 15 bitów.
    pub lr: u32,
    /// Wskaźnik nadmiaru (kumulowany; zeruje go tylko PZN).
    pub n: bool,
    /// Klucze dla CKA: klucz n na bicie 23−n (klucz 0 to bit 0 od lewej).
    pub keys: u32,
    /// `NIWELUJ NADMIARY`: `Saturate` = bez skoku do słowa 4.
    pub mode: OverflowMode,
    /// Ostatni błąd zmiennoprzecinkowy przed skokiem LR := 4/5.
    pub flt_error: Option<FltError>,
}

#[inline]
fn rd(mem: &[u32], a: u32) -> Result<u32, Stop> {
    mem.get(a as usize)
        .map(|v| v & WORD)
        .ok_or(Stop::Memory { addr: a })
}

#[inline]
fn wr(mem: &mut [u32], a: u32, v: u32) -> Result<(), Stop> {
    match mem.get_mut(a as usize) {
        Some(s) => {
            *s = v & WORD;
            Ok(())
        }
        None => Err(Stop::Memory { addr: a }),
    }
}

/// Czy kod to rozkaz programowany P06–P11, P16–P31 [rozkazy §6].
fn is_programmed(code: u32) -> bool {
    matches!(code, 6..=11 | 16..=31)
}

/// Dodawanie znak-moduł `x + y`; zwraca (wynik, przeniesienie). Zero z różnicy
/// przeciwnych znaków dostaje znak `y` — daje to całą tabelę znaku zera [rozkazy §1.3]:
/// DO* dodaje `y` z pamięci, OD* dodaje `y` z odwróconym znakiem.
fn add_sm(x: u32, y: u32) -> (u32, bool) {
    let (sx, sy) = (x & SIGN, y & SIGN);
    let (mx, my) = (x & MAG, y & MAG);
    if sx == sy {
        let s = mx + my;
        (sx | (s & MAG), s > MAG)
    } else if mx > my {
        (sx | (mx - my), false)
    } else if my > mx {
        (sy | (my - mx), false)
    } else {
        (sy, false)
    }
}

/// Wartość ze znakiem (±0 → 0).
fn val(w: u32) -> i64 {
    let m = i64::from(w & MAG);
    if w & SIGN != 0 {
        -m
    } else {
        m
    }
}

/// Liczba 46-bitowa modułu z (A, M).
fn am_mag(a: u32, m: u32) -> u64 {
    (u64::from(a & MAG) << 23) | u64::from(m & MAG)
}

impl Cpu {
    /// Wykonuje jeden rozkaz spod LR.
    #[inline]
    pub fn step(&mut self, mem: &mut [u32]) -> Result<(), Stop> {
        self.lr &= LR_MASK;
        let w = rd(mem, self.lr)?;
        self.exec(mem, w, false)
    }

    #[inline]
    fn skip(&mut self, k: u32) {
        self.lr = (self.lr + k) & LR_MASK;
    }

    #[inline]
    fn jump(&mut self, x: u32) {
        self.lr = x & LR_MASK;
    }

    /// ULR: bit 2 = 1, bit 5 = N, bity 9–23 = LR [ARCH §2].
    fn ulr(&self) -> u32 {
        (1 << 21) | (u32::from(self.n) << 18) | (self.lr & LR_MASK)
    }

    fn illegal(&self, w: u32) -> Stop {
        Stop::Illegal {
            addr: self.lr,
            word: w,
        }
    }

    /// Adres efektywny słowa `w` (bity B i P, 15-bitowy adres; kod pomijany jako pojedynczy)
    /// wg rys. 11 [ARCH §4], dla bieżącego B. Służy gospodarzowi do odczytu parametrów
    /// makrorozkazów („adres lub adres adresu”, 13 §2.10, §4) tak samo jak rozkaz.
    pub fn effective_address(&self, mem: &[u32], w: u32) -> Result<u32, Stop> {
        self.eff_addr(mem, w, 0)
    }

    /// Adres efektywny wg rys. 11 [ARCH §4, KO 68–70]. D = 0.
    #[inline]
    fn eff_addr(&self, mem: &[u32], w: u32, code: u32) -> Result<u32, Stop> {
        // Szybka ścieżka: bity B i P = 0 → adres to bity 9–23 słowa.
        if w & (3 << 21) == 0 {
            return Ok(w & LR_MASK);
        }
        self.eff_addr_slow(mem, w, code)
    }

    fn eff_addr_slow(&self, mem: &[u32], w: u32, code: u32) -> Result<u32, Stop> {
        // Podwójne b dla rozkazów dwuwyrazowych i zmiennoprzecinkowych.
        let double = matches!(code, 12..=15 | 34 | 35);
        let bmag = i64::from(self.b & AD_MASK);
        let b = if self.b & SIGN != 0 { -bmag } else { bmag };
        let mut ad = i64::from(w & LR_MASK);
        let mut m = (w >> 22) & 1 != 0;
        let mut p = (w >> 21) & 1 != 0;
        let mut lvl = INDIRECT_LEVELS;
        loop {
            if m {
                // [wniosek] ujemny ad → +2^18; wynik zawsze mod 2^18 (PO 11.2).
                ad = (ad + if double { 2 * b } else { b }).rem_euclid(1 << 18);
            }
            if !p {
                break;
            }
            if lvl == 0 {
                return Err(self.illegal(w));
            }
            let s = rd(mem, ad as u32)?;
            m = (s >> 22) & 1 != 0;
            p = (s >> 21) & 1 != 0;
            // Bit 3 słowa pośredniego: 0 → bity 9–23, 1 → bity 6–23 (PO 11.2).
            ad = i64::from(if (s >> 20) & 1 == 0 {
                s & LR_MASK
            } else {
                s & AD_MASK
            });
            lvl -= 1;
        }
        Ok(ad as u32)
    }

    /// Wykonuje słowo rozkazu `w`. `via_p` = słowo pochodzi z wejścia P_kl [rozkazy §6].
    fn exec(&mut self, mem: &mut [u32], w: u32, via_p: bool) -> Result<(), Stop> {
        let code = (w >> 15) & 63;
        if is_programmed(code) {
            // KO 83: x = numer słowa wejścia; rozkaz programowany w wejściu → LR+1,
            // inaczej wykonaj rozkaz z PAO(kl) bez zmiany LR [wniosek, rozkazy §6].
            if via_p {
                self.skip(1);
                return Ok(());
            }
            let s = rd(mem, code)?;
            return self.exec(mem, s, true);
        }
        let x = self.eff_addr(mem, w, code)?;
        match code {
            0 => self.jump(x), // SKO
            1 => return Err(Stop::Sdy { param: x & LR_MASK }),
            2 => {
                // SSL: PAO(x) := ULR, LR := x+1
                let u = self.ulr();
                wr(mem, x, u)?;
                self.jump(x + 1);
            }
            3 => {
                // WRO: N := N ∨ PAO_5(x), LR := PAO_9-23(x)+1
                let s = rd(mem, x)?;
                self.n |= (s >> 18) & 1 != 0;
                self.jump((s & LR_MASK) + 1);
            }
            4 => {
                // DOP: |pao| += 1, znak bez zmian
                let s = rd(mem, x)?;
                let t = (s & MAG) + 1;
                self.n |= t > MAG;
                wr(mem, x, (s & SIGN) | (t & MAG))?;
                self.skip(1);
            }
            5 => {
                // ODP
                let s = rd(mem, x)?;
                if s & MAG == 0 {
                    self.skip(1);
                } else {
                    wr(mem, x, (s & SIGN) | ((s & MAG) - 1))?;
                    self.skip(2);
                }
            }
            12..=15 => self.float(mem, code, x, via_p)?,
            32 => {
                let a = self.a;
                wr(mem, x, a)?;
                self.a = 0;
                self.skip(1);
            }
            33 | 34 => {
                rd(mem, x + 1)?;
                let (a, m) = (self.a, self.m);
                wr(mem, x, a)?;
                wr(mem, x + 1, m)?;
                self.skip(1);
            }
            35 | 36 => {
                let (p0, p1) = (rd(mem, x)?, rd(mem, x + 1)?);
                self.a = p0;
                self.m = p1;
                self.skip(1);
            }
            37 => {
                self.a = rd(mem, x)?;
                self.skip(1);
            }
            38 | 39 => {
                // DOA/ODA
                let y = rd(mem, x)? ^ if code == 39 { SIGN } else { 0 };
                let (r, c) = add_sm(self.a, y);
                self.a = r;
                self.n |= c;
                self.skip(1);
            }
            40 | 41 => {
                // DOM/ODM: m := m ± pao, a := a + m' (m' = przeniesienie ze znakiem).
                // [wniosek] dla ODM używamy sensu arytmetycznego (am − (x:y)), więc
                // m' jest dodawane także w ODM; opis KO „a−m'” to przeniesienie liczone jako pożyczka.
                let y = rd(mem, x)? ^ if code == 41 { SIGN } else { 0 };
                let (r, c) = add_sm(self.m, y);
                self.m = r;
                if c {
                    let (ra, ca) = add_sm(self.a, (r & SIGN) | 1);
                    self.a = ra;
                    self.n |= ca;
                }
                self.skip(1);
            }
            42 => {
                // MNM: am := m·pao; znak M_0 ⊕ PAO_0 do A_0 i M_0
                let y = rd(mem, x)?;
                let s = (self.m ^ y) & SIGN;
                let p = u64::from(self.m & MAG) * u64::from(y & MAG);
                self.a = s | (p >> 23) as u32;
                self.m = s | (p & u64::from(MAG)) as u32;
                self.skip(1);
            }
            43 => {
                // DZD
                let y = rd(mem, x)?;
                if y & MAG > self.a & MAG {
                    let am = am_mag(self.a, self.m);
                    let d = u64::from(y & MAG);
                    let (q, r) = (am / d, am % d);
                    let sq = (self.a ^ y) & SIGN;
                    self.m = sq | (q as u32 & MAG);
                    self.a = (self.a & SIGN) | r as u32;
                    self.skip(2);
                } else {
                    self.skip(1);
                }
            }
            44 => self.logic(mem, x, |a, p| a | p)?,
            45 => self.logic(mem, x, |a, p| a ^ p)?,
            46 => self.logic(mem, x, |a, p| a & p)?,
            47 => {
                // POL: ciągi bitów
                let p = rd(mem, x)?;
                self.skip(match self.a.cmp(&p) {
                    std::cmp::Ordering::Less => 1,
                    std::cmp::Ordering::Greater => 2,
                    std::cmp::Ordering::Equal => 3,
                });
            }
            48 => return self.zzr(w, x),
            49 => {
                let m = self.m;
                wr(mem, x, m)?;
                self.skip(1);
            }
            50 => {
                self.m = rd(mem, x)?;
                self.skip(1);
            }
            51 => {
                let b = self.b;
                wr(mem, x, b)?;
                self.skip(1);
            }
            52 => {
                self.b = rd(mem, x)?;
                self.skip(1);
            }
            53 => {
                // POB: ±0 rozróżnione
                let p = rd(mem, x)?;
                let b = self.b;
                let k = if b & MAG == 0 && p & MAG == 0 {
                    match (b & SIGN != 0, p & SIGN != 0) {
                        (true, false) => 1,
                        (false, true) => 2,
                        _ => 3,
                    }
                } else {
                    match val(b).cmp(&val(p)) {
                        std::cmp::Ordering::Less => 1,
                        std::cmp::Ordering::Greater => 2,
                        std::cmp::Ordering::Equal => 3,
                    }
                };
                self.skip(k);
            }
            54 | 55 => {
                let y = rd(mem, x)? ^ if code == 55 { SIGN } else { 0 };
                let (r, c) = add_sm(self.b, y);
                self.b = r;
                self.n |= c;
                self.skip(1);
            }
            56 => {
                // SUB: B := PAO(2), LR := x
                self.b = rd(mem, 2)?;
                self.jump(x);
            }
            57 => {
                // SOB: [wniosek, PO 11.5] b = ±0 liczy się jako zero.
                if self.b & MAG == 0 {
                    self.skip(1);
                } else {
                    self.b = (self.b - 1) & WORD;
                    self.jump(x);
                }
            }
            58 => {
                // SLR: PAO(1) := ULR, LR := x
                let u = self.ulr();
                wr(mem, 1, u)?;
                self.jump(x);
            }
            59 => {
                // SSE: LR := x + B_6-15, B_6-15 := 0
                let f = (self.b >> 8) & 0x3FF;
                self.b &= !(0x3FF << 8);
                self.jump(x + f);
            }
            60 => {
                if self.a & SIGN != 0 {
                    self.jump(x);
                } else {
                    self.skip(1);
                }
            }
            61 => {
                if self.a & MAG == 0 {
                    self.jump(x);
                } else {
                    self.skip(1);
                }
            }
            62 => {
                self.b = x & WORD;
                self.skip(1);
            }
            // 63 = OWW (nielegalny przy F=0) [rozkazy §3.3]; 7. kod 6-bitowy nie ma innych.
            _ => return Err(self.illegal(w)),
        }
        Ok(())
    }

    fn logic(&mut self, mem: &[u32], x: u32, f: fn(u32, u32) -> u32) -> Result<(), Stop> {
        let p = rd(mem, x)?;
        self.a = f(self.a, p) & WORD;
        self.skip(1);
        Ok(())
    }

    /// DOZ, ODZ, MNZ, DZZ [rozkazy §5].
    fn float(&mut self, mem: &[u32], code: u32, x: u32, via_p: bool) -> Result<(), Stop> {
        let (p0, p1) = (rd(mem, x)?, rd(mem, x + 1)?);
        let am = Flt48::from_words(self.a, self.m);
        let arg = Flt48::from_words(p0, p1);
        let mode = self.mode;
        // Nieokreślone przypadki DOZ/ODZ liczymy wg wartości (PO 1.15, Flt48).
        let res = match code {
            12 => am.add(arg, mode),
            13 => am.sub(arg, mode),
            14 => {
                if !am.is_normalized() || !arg.is_normalized() {
                    Ok(Flt48::ZERO)
                } else {
                    am.mul(arg, mode)
                }
            }
            _ => {
                if !arg.is_normalized() || arg.is_zero() {
                    Err(FltError::DivideByZero)
                } else if !am.is_normalized() {
                    Ok(Flt48::ZERO)
                } else {
                    am.div(arg, mode)
                }
            }
        };
        match res {
            Ok(r) => {
                let (a, m) = r.to_words();
                self.a = a;
                self.m = m;
                self.skip(1);
            }
            // Wykonane przez P_kl: skoków LR:=4/5 nie ma [rozkazy §5.2, KO 83].
            Err(_) if via_p => self.skip(1),
            Err(e) => {
                self.flt_error = Some(e);
                self.lr = if e == FltError::DivideByZero { 5 } else { 4 };
            }
        }
        Ok(())
    }

    /// Dodaje liczbę dodatnią do B (znak-moduł); zwraca przeniesienie.
    fn b_plus(&mut self, k: u32) -> bool {
        let (r, c) = add_sm(self.b, k & MAG);
        self.b = r;
        c
    }

    /// Grupa ZZR (kod 48) [rozkazy §3.1]. `ad` to wynik obliczenia adresu (pseudoadres).
    fn zzr(&mut self, w: u32, ad: u32) -> Result<(), Stop> {
        let ext = (ad >> 9) & 63;
        let par = ad & 255;
        let sh = par & 63; // [wniosek] licznik przesunięć 6-bitowy (x ≤ 63)
        match ext {
            1 => {
                // PEB: |b| > x → +1, inaczej +2
                self.skip(if self.b & MAG > par { 1 } else { 2 });
            }
            3 => self.skip(if self.b & SIGN == 0 { 2 } else { 1 }), // PPB
            5 => {
                // PZN
                if self.n {
                    self.n = false;
                    self.skip(1);
                } else {
                    self.skip(2);
                }
            }
            7 => {
                self.b = self.m & par; // LMB
                self.skip(1);
            }
            9 | 13 => return Err(self.illegal(w)), // PDG, PLA
            11 => {
                self.b ^= SIGN; // NZB
                self.skip(1);
            }
            15 => {
                self.a = self.keys & WORD; // CKA
                self.skip(1);
            }
            17 | 19 => {
                // LCD/PCD: AM jako 48 bitów
                let v = (u64::from(self.a) << 24) | u64::from(self.m);
                let k = sh % 48;
                let k = if ext == 17 { k } else { (48 - k) % 48 };
                let r = if k == 0 {
                    v
                } else {
                    ((v << k) | (v >> (48 - k))) & 0xFFFF_FFFF_FFFF
                };
                self.a = (r >> 24) as u32;
                self.m = (r & u64::from(WORD)) as u32;
                self.skip(1);
            }
            21 => {
                // LAR: am := am·2^x, N ∨= A', A_0 := M_0
                let v = u128::from(am_mag(self.a, self.m)) << sh;
                self.n |= v >> 46 != 0;
                let v = (v & ((1u128 << 46) - 1)) as u64;
                let s = self.m & SIGN;
                self.a = s | (v >> 23) as u32;
                self.m = s | (v & u64::from(MAG)) as u32;
                self.skip(1);
            }
            23 => {
                // PAR: x ≥ 46 → +0, +0; inaczej am := am:2^x, M_0 := A_0
                if sh >= 46 {
                    self.a = 0;
                    self.m = 0;
                } else {
                    let v = am_mag(self.a, self.m) >> sh;
                    let s = self.a & SIGN;
                    self.a = s | (v >> 23) as u32;
                    self.m = s | (v & u64::from(MAG)) as u32;
                }
                self.skip(1);
            }
            25 | 27 => {
                let k = sh % 24;
                let k = if ext == 25 { k } else { (24 - k) % 24 };
                self.a = rot24(self.a, k);
                self.skip(1);
            }
            29 | 31 => {
                let k = sh % 24;
                let k = if ext == 29 { k } else { (24 - k) % 24 };
                self.m = rot24(self.m, k);
                self.skip(1);
            }
            33 => return Err(Stop::Sto(ad & 511)),
            35 => self.skip(if self.m & SIGN == 0 { 2 } else { 1 }), // PPM
            37 => self.skip(if self.m & MAG == 0 { 1 } else { 2 }),  // PRM
            39 => {
                // WBM: M_0 := B_0, M_16-23 := B_16-23
                self.m = (self.m & 0x7FFF00) | (self.b & SIGN) | (self.b & 0xFF);
                self.skip(1);
            }
            41 => {
                // WMB: B := M_0 · M_16-23; M_0 := A_0; M_16-23 := 0
                self.b = (self.m & SIGN) | (self.m & 0xFF);
                self.m = (self.a & SIGN) | (self.m & 0x7FFF00);
                self.skip(1);
            }
            43 | 57 | 59 => {
                // ZMB / ZBA / ZAM
                match ext {
                    43 => std::mem::swap(&mut self.m, &mut self.b),
                    57 => std::mem::swap(&mut self.a, &mut self.b),
                    _ => std::mem::swap(&mut self.a, &mut self.m),
                }
                self.skip(1);
            }
            45 => self.skip(if self.b == par { 1 } else { 2 }), // PRB: cały rejestr
            49 => self.nor(),
            51 => self.okz(),
            53 => {
                // OAM
                self.m |= 1;
                if self.m & (1 << 22) != 0 {
                    let t = (self.a & MAG) + 1;
                    self.n |= t > MAG;
                    self.a = (self.a & SIGN) | (t & MAG);
                }
                self.skip(1);
            }
            55 => {
                // ZZN: am := a·2^23 + m (ze znakami); 0 → +0, +0
                let v = val(self.a) * (1 << 23) + val(self.m);
                let s = if v < 0 { SIGN } else { 0 };
                let u = v.unsigned_abs();
                self.a = s | (u >> 23) as u32;
                self.m = s | (u & u64::from(MAG)) as u32;
                self.skip(1);
            }
            // Parzyste i niewymienione rozszerzenia (także 63) = NNR [KO 227].
            _ => self.skip(1),
        }
        Ok(())
    }

    /// NOR [rozkazy §5.4]: normalizacja am (46 bitów modułu), korekta B.
    fn nor(&mut self) {
        let v = am_mag(self.a, self.m);
        if v == 0 {
            self.a = (self.a & MAG) | (self.m & SIGN);
            self.skip(1);
            return;
        }
        let rob = 63 - v.leading_zeros();
        let s = 45 - rob;
        let v = v << s;
        let sg = self.m & SIGN;
        self.a = sg | (v >> 23) as u32;
        self.m = sg | (v & u64::from(MAG)) as u32;
        if s > 0 {
            let c = self.b_plus(s);
            self.n |= c;
        }
        if self.b & MAG == 0 {
            self.b |= SIGN;
        }
        self.skip(2);
    }

    /// OKZ [rozkazy §5.4]: dodaje 1 na bicie 16 M (bit ochronny), przeniesienie do A.
    fn okz(&mut self) {
        let f = ((self.m >> 7) & 0xFFFF) + 1;
        let carry = f >> 16;
        self.m = (self.m & !(0xFFFF << 7)) | ((f & 0xFFFF) << 7);
        let t = (self.a & MAG) + carry;
        let over = t > MAG;
        self.a = (self.a & SIGN) | (t & MAG);
        if self.a & MAG == 0 && !over {
            self.a = self.m & SIGN;
        }
        if over {
            self.a = (self.a & SIGN) | (1 << 22);
            self.m &= !(0x7FFF << 8);
            self.b_plus(1);
            if self.b & MAG == 0 {
                self.b &= MAG;
            }
        }
        self.skip(1);
    }
}

fn rot24(v: u32, k: u32) -> u32 {
    if k == 0 {
        v & WORD
    } else {
        ((v << k) | (v >> (24 - k))) & WORD
    }
}

#[cfg(test)]
mod tests;
