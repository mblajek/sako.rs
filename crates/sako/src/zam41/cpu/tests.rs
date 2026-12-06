//! Testy procesora; słowa liczone ręcznie z opisów w docs/zam-41/rozkazy.md.

use super::*;
use crate::zam41::opcodes::by_name;

fn ins(name: &str, b: u32, p: u32, ad: u32) -> u32 {
    by_name(name).unwrap().word | (b << 22) | (p << 21) | ad
}

struct T {
    cpu: Cpu,
    mem: Vec<u32>,
}

impl T {
    fn new() -> T {
        T {
            cpu: Cpu::default(),
            mem: vec![0; 2048],
        }
    }
    /// Wykonuje `w` pod adresem 100.
    fn run(&mut self, w: u32) -> Result<(), Stop> {
        self.mem[100] = w;
        self.cpu.lr = 100;
        self.cpu.step(&mut self.mem)
    }
    fn ok(&mut self, w: u32) {
        self.run(w).unwrap();
    }
}

#[test]
fn sko_and_jump_masks() {
    let mut t = T::new();
    t.ok(ins("SKO", 0, 0, 200));
    assert_eq!(t.cpu.lr, 200);
}

#[test]
fn fetch_outside_memory() {
    let mut t = T::new();
    t.cpu.lr = 5000;
    assert_eq!(t.cpu.step(&mut t.mem), Err(Stop::Memory { addr: 5000 }));
    assert_eq!(
        t.run(ins("UMA", 0, 0, 3000)),
        Err(Stop::Memory { addr: 3000 })
    );
}

#[test]
fn sdy_stops_without_side_effects() {
    let mut t = T::new();
    assert_eq!(t.run(ins("SDY", 0, 0, 5)), Err(Stop::Sdy { param: 5 }));
    assert_eq!(t.cpu.lr, 100);
    assert_eq!(t.mem[0], 0);
}

#[test]
fn ssl_wro_roundtrip_restores_n() {
    let mut t = T::new();
    t.cpu.n = true;
    t.ok(ins("SSL", 0, 0, 300));
    assert_eq!(t.mem[300], (1 << 21) | (1 << 18) | 100);
    assert_eq!(t.cpu.lr, 301);
    t.cpu.n = false;
    t.mem[301] = ins("WRO", 0, 0, 300);
    t.cpu.step(&mut t.mem).unwrap();
    assert!(t.cpu.n);
    assert_eq!(t.cpu.lr, 101);
}

#[test]
fn slr_and_sub() {
    let mut t = T::new();
    t.ok(ins("SLR", 0, 0, 400));
    assert_eq!(t.mem[1], (1 << 21) | 100);
    assert_eq!(t.cpu.lr, 400);
    t.mem[2] = 0x123;
    t.ok(ins("SUB", 0, 0, 450));
    assert_eq!((t.cpu.b, t.cpu.lr), (0x123, 450));
}

#[test]
fn dop_odp() {
    let mut t = T::new();
    t.mem[300] = SIGN | 5;
    t.ok(ins("DOP", 0, 0, 300));
    assert_eq!(t.mem[300], SIGN | 6);
    t.mem[300] = MAG;
    t.ok(ins("DOP", 0, 0, 300));
    assert_eq!((t.mem[300], t.cpu.n), (0, true));
    t.mem[300] = 3;
    t.ok(ins("ODP", 0, 0, 300));
    assert_eq!((t.mem[300], t.cpu.lr), (2, 102));
    t.mem[300] = SIGN;
    t.ok(ins("ODP", 0, 0, 300));
    assert_eq!((t.mem[300], t.cpu.lr), (SIGN, 101));
}

#[test]
fn stores_and_loads() {
    let mut t = T::new();
    t.cpu.a = 11;
    t.cpu.m = 22;
    t.cpu.b = 33;
    t.ok(ins("PZA", 0, 0, 300));
    assert_eq!((t.mem[300], t.cpu.a), (11, 0));
    t.cpu.a = 11;
    t.ok(ins("PAM", 0, 0, 310));
    assert_eq!((t.mem[310], t.mem[311]), (11, 22));
    t.ok(ins("PMM", 0, 0, 320));
    t.ok(ins("PMB", 0, 0, 321));
    assert_eq!((t.mem[320], t.mem[321]), (22, 33));
    t.mem[330] = 7;
    t.mem[331] = 8;
    t.ok(ins("UAM", 0, 0, 330));
    assert_eq!((t.cpu.a, t.cpu.m), (7, 8));
    t.ok(ins("UMA", 0, 0, 331));
    assert_eq!(t.cpu.a, 8);
    t.ok(ins("UMM", 0, 0, 330));
    t.ok(ins("UMB", 0, 0, 331));
    assert_eq!((t.cpu.m, t.cpu.b), (7, 8));
    assert_eq!(
        t.run(ins("PAM", 0, 0, 2047)),
        Err(Stop::Memory { addr: 2048 })
    );
}

/// Tabela znaku zera [rozkazy §1.3], dla DOA/ODA i DOB/ODB.
#[test]
fn zero_sign_table() {
    // (x, y, DO*, OD*) znaki: true = minus
    let p0 = 0;
    let m0 = SIGN;
    let px = 5;
    let mx = SIGN | 5;
    let cases = [
        (px, mx, Some(true), None),
        (mx, px, Some(false), None),
        (px, px, None, Some(true)),
        (mx, mx, None, Some(false)),
        (p0, p0, Some(false), Some(true)),
        (p0, m0, Some(true), Some(false)),
        (m0, p0, Some(false), Some(true)),
        (m0, m0, Some(true), Some(false)),
    ];
    for (x, y, add, sub) in cases {
        for reg_b in [false, true] {
            for (name, exp) in [
                (if reg_b { "DOB" } else { "DOA" }, add),
                (if reg_b { "ODB" } else { "ODA" }, sub),
            ] {
                let Some(neg) = exp else { continue };
                let mut t = T::new();
                t.mem[300] = y;
                if reg_b {
                    t.cpu.b = x;
                } else {
                    t.cpu.a = x;
                }
                t.ok(ins(name, 0, 0, 300));
                let r = if reg_b { t.cpu.b } else { t.cpu.a };
                assert_eq!(r, if neg { SIGN } else { 0 }, "{name} {x:x} {y:x}");
            }
        }
    }
}

#[test]
fn doa_overflow_and_sums() {
    let mut t = T::new();
    t.cpu.a = MAG;
    t.mem[300] = 1;
    t.ok(ins("DOA", 0, 0, 300));
    assert_eq!((t.cpu.a, t.cpu.n), (0, true));
    let mut t = T::new();
    t.cpu.a = 10;
    t.mem[300] = SIGN | 25;
    t.ok(ins("DOA", 0, 0, 300));
    assert_eq!((t.cpu.a, t.cpu.n), (SIGN | 15, false));
    t.ok(ins("ODA", 0, 0, 300));
    assert_eq!(t.cpu.a, 10); // -15 - (-25) = +10
}

#[test]
fn dom_odm_carry() {
    let mut t = T::new();
    t.cpu.m = MAG;
    t.cpu.a = 5;
    t.mem[300] = 2;
    t.ok(ins("DOM", 0, 0, 300));
    assert_eq!((t.cpu.m, t.cpu.a, t.cpu.n), (1, 6, false));
    // bez przeniesienia
    t.mem[300] = 4;
    t.ok(ins("DOM", 0, 0, 300));
    assert_eq!((t.cpu.m, t.cpu.a), (5, 6));
    // przeniesienie ujemne
    let mut t = T::new();
    t.cpu.m = SIGN | MAG;
    t.cpu.a = 5;
    t.mem[300] = 2;
    t.ok(ins("ODM", 0, 0, 300));
    assert_eq!((t.cpu.m, t.cpu.a), (SIGN | 1, 4));
    // przeniesienie do A z nadmiarem
    let mut t = T::new();
    t.cpu.m = MAG;
    t.cpu.a = MAG;
    t.mem[300] = 1;
    t.ok(ins("DOM", 0, 0, 300));
    assert_eq!((t.cpu.m, t.cpu.a, t.cpu.n), (0, 0, true));
}

#[test]
fn mnm_signs_and_size() {
    let mut t = T::new();
    t.cpu.m = 3;
    t.mem[300] = SIGN | 4;
    t.ok(ins("MNM", 0, 0, 300));
    assert_eq!((t.cpu.a, t.cpu.m), (SIGN, SIGN | 12));
    t.cpu.m = 1 << 22;
    t.mem[300] = 1 << 22;
    t.ok(ins("MNM", 0, 0, 300));
    assert_eq!((t.cpu.a, t.cpu.m), (1 << 21, 0));
}

#[test]
fn dzd_quotient_remainder_signs() {
    let mut t = T::new();
    t.cpu.a = 0;
    t.cpu.m = 100;
    t.mem[300] = 7;
    t.ok(ins("DZD", 0, 0, 300));
    assert_eq!((t.cpu.m, t.cpu.a, t.cpu.lr), (14, 2, 102));
    let mut t = T::new();
    t.cpu.a = SIGN;
    t.cpu.m = SIGN | 100;
    t.mem[300] = 7;
    t.ok(ins("DZD", 0, 0, 300));
    assert_eq!((t.cpu.m, t.cpu.a), (SIGN | 14, SIGN | 2));
    // dzielnik dodatni, dzielna ujemna, dzielnik ujemny: iloraz dodatni
    let mut t = T::new();
    t.cpu.a = SIGN;
    t.cpu.m = SIGN | 100;
    t.mem[300] = SIGN | 7;
    t.ok(ins("DZD", 0, 0, 300));
    assert_eq!(t.cpu.m, 14);
    // wielkie am: (3·2^23 + 5) / (2^22) = 6, reszta 5
    let mut t = T::new();
    t.cpu.a = 3;
    t.cpu.m = 5;
    t.mem[300] = 1 << 22;
    t.ok(ins("DZD", 0, 0, 300));
    assert_eq!((t.cpu.m, t.cpu.a), (6, 5));
    // |pao| <= |a|: bez zmian
    let mut t = T::new();
    t.cpu.a = 7;
    t.cpu.m = 1;
    t.mem[300] = 7;
    t.ok(ins("DZD", 0, 0, 300));
    assert_eq!((t.cpu.a, t.cpu.m, t.cpu.lr), (7, 1, 101));
}

#[test]
fn logic_ops_and_pol() {
    let mut t = T::new();
    t.cpu.a = 0b1100;
    t.mem[300] = 0b1010;
    t.ok(ins("DOL", 0, 0, 300));
    assert_eq!(t.cpu.a, 0b1110);
    t.cpu.a = 0b1100;
    t.ok(ins("OSL", 0, 0, 300));
    assert_eq!(t.cpu.a, 0b0110);
    t.cpu.a = 0b1100;
    t.ok(ins("MNL", 0, 0, 300));
    assert_eq!(t.cpu.a, 0b1000);
    // POL jako ciągi bitów: 0x800000 > 5
    t.cpu.a = SIGN;
    t.mem[300] = 5;
    t.ok(ins("POL", 0, 0, 300));
    assert_eq!(t.cpu.lr, 102);
    t.cpu.a = 4;
    t.ok(ins("POL", 0, 0, 300));
    assert_eq!(t.cpu.lr, 101);
    t.cpu.a = 5;
    t.ok(ins("POL", 0, 0, 300));
    assert_eq!(t.cpu.lr, 103);
}

#[test]
fn pob_with_signed_zeros() {
    let cases = [
        (SIGN, 0, 101),
        (0, SIGN, 102),
        (0, 0, 103),
        (SIGN, SIGN, 103),
        (3, 5, 101),
        (SIGN | 3, SIGN | 5, 102),
        (5, 5, 103),
        (SIGN | 5, 3, 101),
    ];
    for (b, p, lr) in cases {
        let mut t = T::new();
        t.cpu.b = b;
        t.mem[300] = p;
        t.ok(ins("POB", 0, 0, 300));
        assert_eq!(t.cpu.lr, lr, "b={b:x} p={p:x}");
    }
}

#[test]
fn sma_sza_ueb_sse_sob() {
    let mut t = T::new();
    t.cpu.a = SIGN;
    t.ok(ins("SMA", 0, 0, 200));
    assert_eq!(t.cpu.lr, 200);
    t.cpu.a = 1;
    t.ok(ins("SMA", 0, 0, 200));
    assert_eq!(t.cpu.lr, 101);
    t.cpu.a = SIGN;
    t.ok(ins("SZA", 0, 0, 200));
    assert_eq!(t.cpu.lr, 200);
    t.cpu.a = 2;
    t.ok(ins("SZA", 0, 0, 200));
    assert_eq!(t.cpu.lr, 101);
    t.ok(ins("UEB", 0, 0, 1234));
    assert_eq!(t.cpu.b, 1234);
    t.cpu.b = (5 << 8) | 3;
    t.ok(ins("SSE", 0, 0, 200));
    assert_eq!((t.cpu.lr, t.cpu.b), (205, 3));
    t.cpu.b = SIGN;
    t.ok(ins("SOB", 0, 0, 200));
    assert_eq!(t.cpu.lr, 101);
    t.cpu.b = 2;
    t.ok(ins("SOB", 0, 0, 200));
    assert_eq!((t.cpu.lr, t.cpu.b), (200, 1));
}

#[test]
fn loop_sum_with_sob_index() {
    let mut t = T::new();
    for (i, v) in [1, 2, 3, 4, 5].iter().enumerate() {
        t.mem[500 + i] = *v;
    }
    t.mem[100] = ins("UEB", 0, 0, 4);
    t.mem[101] = ins("DOA", 1, 0, 500);
    t.mem[102] = ins("SOB", 0, 0, 101);
    t.mem[103] = by_name("STO").unwrap().word | 7;
    t.cpu.lr = 100;
    let r = loop {
        if let Err(e) = t.cpu.step(&mut t.mem) {
            break e;
        }
    };
    assert_eq!(r, Stop::Sto(7));
    assert_eq!(t.cpu.a, 15);
}

#[test]
fn b_modification_single_and_double() {
    let mut t = T::new();
    t.mem[310] = 77;
    t.mem[320] = 5;
    t.mem[321] = 6;
    t.cpu.b = 10;
    t.ok(ins("UMA", 1, 0, 300));
    assert_eq!(t.cpu.a, 77);
    // podwójna: UAD 300 + 2·10 = 320
    t.ok(ins("UAD", 1, 0, 300));
    assert_eq!((t.cpu.a, t.cpu.m), (5, 6));
    // ujemne B
    t.cpu.b = SIGN | 10;
    t.mem[290] = 9;
    t.ok(ins("UMA", 1, 0, 300));
    assert_eq!(t.cpu.a, 9);
    // B użyte bez bitów 1–5: bity 6–23 + znak
    t.cpu.b = (1 << 18) | 4;
    t.mem[304] = 8;
    t.ok(ins("UMA", 1, 0, 300));
    assert_eq!(t.cpu.a, 8);
    // ujemny wynik → +2^18
    t.cpu.b = SIGN | 5;
    assert_eq!(
        t.run(ins("UMA", 1, 0, 2)),
        Err(Stop::Memory {
            addr: (1 << 18) - 3
        })
    );
}

#[test]
fn indirect_two_levels_and_18bit() {
    let mut t = T::new();
    t.mem[200] = (1 << 21) | 300; // p=1, ad=300
    t.mem[300] = 400; // koniec
    t.mem[400] = 99;
    t.ok(ins("UMA", 0, 1, 200));
    assert_eq!(t.cpu.a, 99);
    // bit 3 słowa pośredniego = 1 → adres 18-bitowy
    t.mem[200] = (1 << 20) | 0x20000;
    assert_eq!(
        t.run(ins("UMA", 0, 1, 200)),
        Err(Stop::Memory { addr: 0x20000 })
    );
    // modyfikacja B na poziomie pośrednim
    t.cpu.b = 3;
    t.mem[200] = (1 << 22) | 300; // m=1, p=0
    t.mem[303] = 55;
    t.ok(ins("UMA", 0, 1, 200));
    assert_eq!(t.cpu.a, 55);
}

#[test]
fn indirect_chain_limit() {
    let mut t = T::new();
    // 6 słów pośrednich (200..=205), ostatnie z p=0: legalne
    for i in 0..5 {
        t.mem[200 + i] = (1 << 21) | (201 + i as u32);
    }
    t.mem[205] = 300;
    t.mem[300] = 42;
    t.ok(ins("UMA", 0, 1, 200));
    assert_eq!(t.cpu.a, 42);
    // siódme pośrednie: nielegalne
    t.mem[205] = (1 << 21) | 206;
    t.mem[206] = 300;
    let w = ins("UMA", 0, 1, 200);
    assert_eq!(t.run(w), Err(Stop::Illegal { addr: 100, word: w }));
}

#[test]
fn programmed_instructions() {
    let mut t = T::new();
    t.mem[16] = by_name("STO").unwrap().word | 511;
    assert_eq!(t.run(ins("P16", 0, 0, 0)), Err(Stop::Sto(511)));
    t.mem[16] = ins("UMA", 0, 0, 50);
    t.mem[50] = 9;
    t.ok(ins("P16", 0, 0, 0));
    assert_eq!((t.cpu.a, t.cpu.lr), (9, 101));
    t.mem[16] = ins("P17", 0, 0, 0);
    t.ok(ins("P16", 0, 0, 0));
    assert_eq!(t.cpu.lr, 101);
    // skok w wejściu: LR := x
    t.mem[16] = ins("SKO", 0, 0, 700);
    t.ok(ins("P16", 0, 0, 0));
    assert_eq!(t.cpu.lr, 700);
    // błąd zmiennoprzecinkowy w P_kl: bez skoku do 5
    t.mem[16] = ins("DZZ", 0, 0, 300);
    t.cpu.a = Flt48::ONE.to_words().0;
    t.cpu.m = Flt48::ONE.to_words().1;
    t.ok(ins("P16", 0, 0, 0));
    assert_eq!((t.cpu.lr, t.cpu.flt_error), (101, None));
}

fn put_flt(t: &mut T, addr: usize, f: Flt48) {
    let (a, b) = f.to_words();
    t.mem[addr] = a;
    t.mem[addr + 1] = b;
}

fn set_am(t: &mut T, f: Flt48) {
    let (a, b) = f.to_words();
    t.cpu.a = a;
    t.cpu.m = b;
}

#[test]
fn float_ops() {
    let mut t = T::new();
    set_am(&mut t, Flt48::ONE);
    put_flt(&mut t, 300, Flt48::ONE);
    t.ok(ins("DOZ", 0, 0, 300));
    let two = Flt48::ONE.add(Flt48::ONE, OverflowMode::Error).unwrap();
    assert_eq!((t.cpu.a, t.cpu.m), two.to_words());
    assert_eq!(t.cpu.lr, 101);
    t.ok(ins("ODZ", 0, 0, 300));
    assert_eq!((t.cpu.a, t.cpu.m), Flt48::ONE.to_words());
    t.ok(ins("MNZ", 0, 0, 300));
    assert_eq!((t.cpu.a, t.cpu.m), Flt48::ONE.to_words());
    t.ok(ins("DZZ", 0, 0, 300));
    assert_eq!((t.cpu.a, t.cpu.m), Flt48::ONE.to_words());
    // podwójne b: DOZ 296 + 2·2 = 300
    t.cpu.b = 2;
    t.ok(ins("DOZ", 1, 0, 296));
    assert_eq!((t.cpu.a, t.cpu.m), two.to_words());
}

#[test]
fn float_overflow_and_saturate() {
    let mut t = T::new();
    set_am(&mut t, Flt48::MAX);
    put_flt(&mut t, 300, Flt48::MAX);
    t.ok(ins("DOZ", 0, 0, 300));
    assert_eq!(t.cpu.lr, 4);
    assert!(matches!(
        t.cpu.flt_error,
        Some(FltError::Overflow { negative: false })
    ));
    assert_eq!((t.cpu.a, t.cpu.m), Flt48::MAX.to_words());
    t.cpu.mode = OverflowMode::Saturate;
    t.cpu.flt_error = None;
    t.ok(ins("DOZ", 0, 0, 300));
    assert_eq!((t.cpu.lr, t.cpu.flt_error), (101, None));
    assert_eq!((t.cpu.a, t.cpu.m), Flt48::MAX.to_words());
}

#[test]
fn float_div_zero_and_unnormalized() {
    let mut t = T::new();
    set_am(&mut t, Flt48::ONE);
    put_flt(&mut t, 300, Flt48::ZERO);
    t.ok(ins("DZZ", 0, 0, 300));
    assert_eq!(
        (t.cpu.lr, t.cpu.flt_error),
        (5, Some(FltError::DivideByZero))
    );
    // dzielnik nieznormalizowany → też 5
    put_flt(&mut t, 300, Flt48::from_words(1, 1));
    t.cpu.lr = 0;
    t.ok(ins("DZZ", 0, 0, 300));
    assert_eq!(t.cpu.lr, 5);
    // dzielna nieznormalizowana → zero
    put_flt(&mut t, 300, Flt48::ONE);
    t.cpu.a = 1;
    t.cpu.m = 1;
    t.ok(ins("DZZ", 0, 0, 300));
    assert_eq!(
        ((t.cpu.a, t.cpu.m), t.cpu.lr),
        (Flt48::ZERO.to_words(), 101)
    );
    // MNZ z nieznormalizowanym → zero
    t.cpu.a = 1;
    t.cpu.m = 1;
    t.ok(ins("MNZ", 0, 0, 300));
    assert_eq!((t.cpu.a, t.cpu.m), Flt48::ZERO.to_words());
}

#[test]
fn shifts_lar_par() {
    let mut t = T::new();
    t.cpu.m = 3;
    t.ok(ins("LAR", 0, 0, 23));
    assert_eq!((t.cpu.a, t.cpu.m, t.cpu.n), (3, 0, false));
    // nadmiar: am = 2^45, x=1
    let mut t = T::new();
    t.cpu.a = 1 << 22;
    t.ok(ins("LAR", 0, 0, 1));
    assert_eq!((t.cpu.a, t.cpu.m, t.cpu.n), (0, 0, true));
    // znak z M_0 do A_0
    let mut t = T::new();
    t.cpu.m = SIGN | 1;
    t.ok(ins("LAR", 0, 0, 2));
    assert_eq!((t.cpu.a, t.cpu.m), (SIGN, SIGN | 4));
    // PAR
    let mut t = T::new();
    t.cpu.a = 16;
    t.cpu.m = 7;
    t.ok(ins("PAR", 0, 0, 3));
    assert_eq!((t.cpu.a, t.cpu.m), (2, 0));
    let mut t = T::new();
    t.cpu.a = SIGN | 1;
    t.ok(ins("PAR", 0, 0, 1));
    assert_eq!((t.cpu.a, t.cpu.m), (SIGN, SIGN | (1 << 22)));
    for x in [46, 63] {
        let mut t = T::new();
        t.cpu.a = SIGN | 5;
        t.cpu.m = SIGN | 7;
        t.ok(ins("PAR", 0, 0, x));
        assert_eq!((t.cpu.a, t.cpu.m), (0, 0));
    }
}

#[test]
fn cyclic_shifts() {
    let mut t = T::new();
    t.cpu.a = SIGN;
    t.ok(ins("LCD", 0, 0, 1));
    assert_eq!((t.cpu.a, t.cpu.m), (0, 1));
    t.ok(ins("PCD", 0, 0, 1));
    assert_eq!((t.cpu.a, t.cpu.m), (SIGN, 0));
    t.ok(ins("LCD", 0, 0, 48)); // pełny obrót
    assert_eq!((t.cpu.a, t.cpu.m), (SIGN, 0));
    t.cpu.a = SIGN | 1;
    t.ok(ins("LCA", 0, 0, 1));
    assert_eq!(t.cpu.a, 3);
    t.ok(ins("PCA", 0, 0, 1));
    assert_eq!(t.cpu.a, SIGN | 1);
    t.cpu.m = SIGN | 1;
    t.ok(ins("LCM", 0, 0, 4));
    assert_eq!(t.cpu.m, 0x18);
    t.ok(ins("PCM", 0, 0, 4));
    assert_eq!(t.cpu.m, SIGN | 1);
}

#[test]
fn zzr_branches_and_misc() {
    let mut t = T::new();
    t.cpu.b = 10;
    t.ok(ins("PEB", 0, 0, 9));
    assert_eq!(t.cpu.lr, 101);
    t.ok(ins("PEB", 0, 0, 10));
    assert_eq!(t.cpu.lr, 102);
    t.ok(ins("PPB", 0, 0, 0));
    assert_eq!(t.cpu.lr, 102);
    t.cpu.b = SIGN | 1;
    t.ok(ins("PPB", 0, 0, 0));
    assert_eq!(t.cpu.lr, 101);
    t.cpu.n = true;
    t.ok(ins("PZN", 0, 0, 0));
    assert_eq!((t.cpu.lr, t.cpu.n), (101, false));
    t.ok(ins("PZN", 0, 0, 0));
    assert_eq!(t.cpu.lr, 102);
    t.cpu.m = 0xABCD;
    t.ok(ins("LMB", 0, 0, 0x0F));
    assert_eq!(t.cpu.b, 0x0D);
    t.ok(ins("NZB", 0, 0, 0));
    assert_eq!(t.cpu.b, SIGN | 0x0D);
    t.cpu.keys = 1 << 23;
    t.ok(ins("CKA", 0, 0, 0));
    assert_eq!(t.cpu.a, SIGN);
    t.cpu.m = 0;
    t.ok(ins("PPM", 0, 0, 0));
    assert_eq!(t.cpu.lr, 102);
    t.cpu.m = SIGN;
    t.ok(ins("PPM", 0, 0, 0));
    assert_eq!(t.cpu.lr, 101);
    t.ok(ins("PRM", 0, 0, 0)); // m = -0
    assert_eq!(t.cpu.lr, 101);
    t.cpu.m = 1;
    t.ok(ins("PRM", 0, 0, 0));
    assert_eq!(t.cpu.lr, 102);
    t.cpu.b = 77;
    t.ok(ins("PRB", 0, 0, 77));
    assert_eq!(t.cpu.lr, 101);
    t.ok(ins("PRB", 0, 0, 78));
    assert_eq!(t.cpu.lr, 102);
}

#[test]
fn zzr_swaps_and_exponent_moves() {
    let mut t = T::new();
    t.cpu.a = 1;
    t.cpu.m = 2;
    t.cpu.b = 3;
    t.ok(ins("ZAM", 0, 0, 0));
    assert_eq!((t.cpu.a, t.cpu.m), (2, 1));
    t.ok(ins("ZBA", 0, 0, 0));
    assert_eq!((t.cpu.a, t.cpu.b), (3, 2));
    t.ok(ins("ZMB", 0, 0, 0));
    assert_eq!((t.cpu.m, t.cpu.b), (2, 1));
    // WBM
    t.cpu.m = 0x123456;
    t.cpu.b = SIGN | 0xFF00AB;
    t.ok(ins("WBM", 0, 0, 0));
    assert_eq!(t.cpu.m, SIGN | 0x1234AB);
    // WMB
    t.cpu.a = 0;
    t.cpu.m = SIGN | 0x1234CD;
    t.ok(ins("WMB", 0, 0, 0));
    assert_eq!((t.cpu.b, t.cpu.m), (SIGN | 0xCD, 0x123400));
}

#[test]
fn nor_normalizes_and_corrects_b() {
    let mut t = T::new();
    t.cpu.m = 1;
    t.ok(ins("NOR", 0, 0, 0));
    assert_eq!((t.cpu.a, t.cpu.m, t.cpu.b, t.cpu.lr), (1 << 22, 0, 45, 102));
    // już znormalizowane, b = 0 → −0
    let mut t = T::new();
    t.cpu.a = 1 << 22;
    t.ok(ins("NOR", 0, 0, 0));
    assert_eq!((t.cpu.b, t.cpu.lr), (SIGN, 102));
    // zero: A_0 := M_0, LR+1
    let mut t = T::new();
    t.cpu.m = SIGN;
    t.ok(ins("NOR", 0, 0, 0));
    assert_eq!((t.cpu.a, t.cpu.lr), (SIGN, 101));
    // znak z M_0
    let mut t = T::new();
    t.cpu.a = 1;
    t.cpu.m = SIGN;
    t.cpu.b = 100;
    t.ok(ins("NOR", 0, 0, 0));
    assert_eq!(
        (t.cpu.a, t.cpu.m, t.cpu.b),
        (SIGN | (1 << 22), SIGN, 100 + 22)
    );
}

#[test]
fn okz_oam_zzn() {
    let mut t = T::new();
    t.cpu.m = 0x80;
    t.ok(ins("OKZ", 0, 0, 0));
    assert_eq!((t.cpu.m, t.cpu.a, t.cpu.lr), (0x100, 0, 101));
    let mut t = T::new();
    t.cpu.m = 0x7FFF80;
    t.cpu.a = 5;
    t.ok(ins("OKZ", 0, 0, 0));
    assert_eq!((t.cpu.m, t.cpu.a), (0, 6));
    // A' = 1
    let mut t = T::new();
    t.cpu.m = 0x7FFF80;
    t.cpu.a = MAG;
    t.ok(ins("OKZ", 0, 0, 0));
    assert_eq!((t.cpu.a, t.cpu.m, t.cpu.b), (1 << 22, 0, 1));
    // OAM
    let mut t = T::new();
    t.cpu.m = 1 << 22;
    t.cpu.a = 7;
    t.ok(ins("OAM", 0, 0, 0));
    assert_eq!((t.cpu.a, t.cpu.m), (8, (1 << 22) | 1));
    t.cpu.m = 0;
    t.ok(ins("OAM", 0, 0, 0));
    assert_eq!((t.cpu.a, t.cpu.m), (8, 1));
    // ZZN: a=+1, m=−5 → 2^23−5 obie dodatnie
    let mut t = T::new();
    t.cpu.a = 1;
    t.cpu.m = SIGN | 5;
    t.ok(ins("ZZN", 0, 0, 0));
    assert_eq!((t.cpu.a, t.cpu.m), (0, MAG - 4));
    t.cpu.a = SIGN;
    t.cpu.m = 0;
    t.ok(ins("ZZN", 0, 0, 0));
    assert_eq!((t.cpu.a, t.cpu.m), (0, 0));
}

#[test]
fn illegal_sto_nnr() {
    let mut t = T::new();
    for name in ["OWW", "PLA", "PDG"] {
        let w = if name == "PDG" {
            ins("ZZR", 0, 0, 0) | (crate::zam41::opcodes::EXT_PDG << 9)
        } else {
            ins(name, 0, 0, 0)
        };
        assert_eq!(t.run(w), Err(Stop::Illegal { addr: 100, word: w }));
    }
    assert_eq!(t.run(ins("STO", 0, 0, 0x1FF)), Err(Stop::Sto(511)));
    t.ok(ins("NNR", 0, 0, 0));
    assert_eq!(t.cpu.lr, 101);
    t.ok(ins("ZZR", 0, 0, 0));
    t.ok(ins("ZZR", 0, 0, 0) | (47 << 9));
    assert_eq!(t.cpu.lr, 101);
}

#[test]
fn random_words_never_panic() {
    let mut s: u64 = 0x1234_5678_9ABC_DEF1;
    let mut next = move || {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 40) as u32 & WORD
    };
    let mut mem: Vec<u32> = (0..4096).map(|_| next()).collect();
    let mut cpu = Cpu {
        a: next(),
        m: next(),
        b: next(),
        keys: next(),
        ..Cpu::default()
    };
    cpu.lr = 0;
    for i in 0..100_000 {
        if cpu.step(&mut mem).is_err() || i % 1000 == 0 {
            cpu.lr = next() % 4096;
            cpu.a = next();
            cpu.m = next();
            cpu.b = next();
            cpu.mode = if next() & 1 == 0 {
                OverflowMode::Error
            } else {
                OverflowMode::Saturate
            };
        }
        let k = (next() % 4096) as usize;
        mem[k] = next();
    }
}

#[test]
fn effective_address_public_matches_instruction() {
    // Publiczna funkcja dla parametrów makrorozkazów: B, pośrednie i ich złożenie [13 §2.10].
    let mut t = T::new();
    t.cpu.b = 10;
    t.mem[400] = 500; // słowo pośrednie: adres 500
    t.mem[401] = (1 << 22) | 600; // pośrednie z modyfikacją B → 610
    assert_eq!(t.cpu.effective_address(&t.mem, 300), Ok(300));
    assert_eq!(t.cpu.effective_address(&t.mem, (1 << 22) | 300), Ok(310));
    assert_eq!(t.cpu.effective_address(&t.mem, (1 << 21) | 400), Ok(500));
    assert_eq!(t.cpu.effective_address(&t.mem, (1 << 21) | 401), Ok(610));
    // ten sam adres daje rozkaz UMA
    t.mem[500] = 42;
    t.ok(ins("UMA", 0, 1, 400));
    assert_eq!(t.cpu.a, 42);
}
