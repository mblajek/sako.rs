//! Tabela rozkazów ZAM-41 wspólna dla asemblera wstawek (`sas`) i emulatora (`zam41::cpu`).
//!
//! Lista nazw dopuszczonych we wstawkach to G Dodatek E [G 335–337]: 93 pozycje, czyli 71 nazw
//! rozkazów i 22 rozkazy programowane (docs/zam-41/rozkazy.md §8). Wartości to kody z tablic
//! KO 7.10.1–7.10.2 [KO 226–227]; G zapisuje je jako `k/8` albo `48/8+n/14`, czyli
//! `k·2^15` i `48·2^15 + n·2^9` (docs/zam-41/architektura.md §3.4).
//!
//! Jedyna różnica G i KO to `PMM`: G drukuje `50/8` (tak jak `UMM`), KO daje 49. Przyjmujemy KO,
//! bo dwa różne rozkazy nie mogą mieć jednego kodu (błąd druku G, rozkazy.md §8).

/// Rodzaj rozkazu według długości części adresowej [ARCH §3.3].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Kod 6-bitowy, argument 15-bitowy (adres albo parametr) [ARCH §3.1].
    Addr,
    /// Kod 48 (ZZR) albo 63 (OWW) z 6-bitowym rozszerzeniem; parametr 8-bitowy,
    /// a dla `STO` 9-bitowy [ARCH §3.2].
    Ext,
    /// Rozkaz programowany P06–P11, P16–P31 (wejście przez słowo PAO o tym numerze) [rozkazy §6].
    Programmed,
}

/// Pozycja tabeli: skrót, wartość słowa (kod i rozszerzenie na swoich bitach) i rodzaj.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Op {
    pub name: &'static str,
    pub word: u32,
    pub kind: Kind,
}

/// Kod 6-bitowy na bitach 3–8 słowa (`k/8`).
pub const fn code(k: u32) -> u32 {
    k << 15
}

/// Kod z rozszerzeniem (`k/8 + n/14`): rozszerzenie na bitach 9–14.
pub const fn ext(k: u32, n: u32) -> u32 {
    (k << 15) | (n << 9)
}

/// Kod grupy ZZR [KO 61].
pub const ZZR: u32 = 48;
/// Kod grupy OWW [KO 87].
pub const OWW: u32 = 63;
/// Rozszerzenie `PDG` (pisz D i G): rozkaz nielegalny, nieobecny w G Dodatek E [rozkazy §3.3, §8].
pub const EXT_PDG: u32 = 9;

const fn a(name: &'static str, k: u32) -> Op {
    Op {
        name,
        word: code(k),
        kind: Kind::Addr,
    }
}

const fn z(name: &'static str, n: u32) -> Op {
    Op {
        name,
        word: ext(ZZR, n),
        kind: Kind::Ext,
    }
}

const fn p(name: &'static str, k: u32) -> Op {
    Op {
        name,
        word: code(k),
        kind: Kind::Programmed,
    }
}

/// Rozkazy dopuszczone we wstawkach SAS (G Dodatek E), w kolejności kodów.
pub const OPS: &[Op] = &[
    // Typ „a”: kod 6-bitowy, argument 15-bitowy [KO 226; rozkazy §2].
    a("SKO", 0),
    a("SDY", 1),
    a("SSL", 2),
    a("WRO", 3),
    a("DOP", 4),
    a("ODP", 5),
    p("P06", 6),
    p("P07", 7),
    p("P08", 8),
    p("P09", 9),
    p("P10", 10),
    p("P11", 11),
    a("DOZ", 12),
    a("ODZ", 13),
    a("MNZ", 14),
    a("DZZ", 15),
    p("P16", 16),
    p("P17", 17),
    p("P18", 18),
    p("P19", 19),
    p("P20", 20),
    p("P21", 21),
    p("P22", 22),
    p("P23", 23),
    p("P24", 24),
    p("P25", 25),
    p("P26", 26),
    p("P27", 27),
    p("P28", 28),
    p("P29", 29),
    p("P30", 30),
    p("P31", 31),
    a("PZA", 32),
    a("PAM", 33),
    a("PAD", 34),
    a("UAD", 35),
    a("UAM", 36),
    a("UMA", 37),
    a("DOA", 38),
    a("ODA", 39),
    a("DOM", 40),
    a("ODM", 41),
    a("MNM", 42),
    a("DZD", 43),
    a("DOL", 44),
    a("OSL", 45),
    a("MNL", 46),
    a("POL", 47),
    // `ZZR` sam w sobie to rozszerzenie 0 (parzyste, czyli NNR) [G 336; KO 227].
    z("ZZR", 0),
    a("PMM", 49),
    a("UMM", 50),
    a("PMB", 51),
    a("UMB", 52),
    a("POB", 53),
    a("DOB", 54),
    a("ODB", 55),
    a("SUB", 56),
    a("SOB", 57),
    a("SLR", 58),
    a("SSE", 59),
    a("SMA", 60),
    a("SZA", 61),
    a("UEB", 62),
    // G: jeden rozkaz `63/8+0/14` („operacja wejścia-wyjścia”), nielegalny przy F=0.
    Op {
        name: "OWW",
        word: ext(OWW, 0),
        kind: Kind::Ext,
    },
    // Grupa ZZR (kod 48), rozszerzenia nieparzyste wg tablicy 7.10.2 [KO 227; rozkazy §3.1].
    z("PEB", 1),
    z("PPB", 3),
    z("PZN", 5),
    z("LMB", 7),
    z("NZB", 11),
    z("PLA", 13),
    z("CKA", 15),
    z("LCD", 17),
    z("PCD", 19),
    z("LAR", 21),
    z("PAR", 23),
    z("LCA", 25),
    z("PCA", 27),
    z("LCM", 29),
    z("PCM", 31),
    z("STO", 33),
    z("PPM", 35),
    z("PRM", 37),
    z("WBM", 39),
    z("WMB", 41),
    z("ZMB", 43),
    z("PRB", 45),
    z("NOR", 49),
    z("OKZ", 51),
    z("OAM", 53),
    z("ZZN", 55),
    z("ZBA", 57),
    z("ZAM", 59),
    z("NNR", 63),
];

/// Rozkaz o danym trójznakowym skrócie (wielkie litery).
pub fn by_name(name: &str) -> Option<&'static Op> {
    OPS.iter().find(|o| o.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn appendix_e_has_93_entries() {
        // rozkazy §8: 71 nazw rozkazów + 22 rozkazy programowane.
        assert_eq!(OPS.len(), 93);
        let progr = OPS.iter().filter(|o| o.kind == Kind::Programmed).count();
        assert_eq!(progr, 22);
    }

    #[test]
    fn names_and_words_are_unique() {
        let names: HashSet<_> = OPS.iter().map(|o| o.name).collect();
        assert_eq!(names.len(), OPS.len());
        let words: HashSet<_> = OPS.iter().map(|o| o.word).collect();
        assert_eq!(words.len(), OPS.len());
        assert!(OPS.iter().all(|o| o.name.len() == 3));
    }

    #[test]
    fn values_follow_g_notation() {
        // G 335–337: `SKO 0/8`, `UMA 37/8`, `LAR 48/8+21/14`; k/8 = k·2^15, n/14 = n·2^9.
        assert_eq!(by_name("SKO").unwrap().word, 0);
        assert_eq!(by_name("UMA").unwrap().word, 37 << 15);
        assert_eq!(by_name("LAR").unwrap().word, (48 << 15) + (21 << 9));
        assert_eq!(by_name("PMM").unwrap().word, 49 << 15);
        assert_eq!(by_name("NNR").unwrap().word, (48 << 15) + (63 << 9));
        assert!(by_name("PDG").is_none());
    }
}
