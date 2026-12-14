//! Wizjer postaci symbolicznej (docs/kompilator.md §16): przebiegi po pozycjach programu przed
//! konsolidacją, które zmniejszają kod bez zmiany działania.
//!
//! - skok na skok: `SKO L`, gdzie pod `L` stoi `SKO M`, staje się `SKO M`;
//! - skok na następne słowo: `SKO L` tuż przed `L)` znika;
//! - kod martwy: pozycje za skokiem bezwarunkowym (`SKO`, `WRO`, usługa bez powrotu, zaczep
//!   błędu) aż do etykiety, na którą coś wskazuje, znikają.
//!
//! Ograniczenia, które pilnują poprawności:
//! - Rozkazy przeskakujące (`POB`, `POL`, `PZN`, `PEB`, `PPB`, `PPM`, `PRB`, `PRM`, `DZD`, `ODP`
//!   i usługa `Fcmp`) lądują na słowach za sobą. Słowa w ich oknie zostają, a ostatnie
//!   słowo okna może zniknąć tylko jako skok na następne słowo, bo wtedy lądowanie trafia
//!   w ten sam cel.
//! - Słowa między etykietą a adresem `etykieta ± k` użytym w programie (ramka `F' + 2k`,
//!   `SKO F' + 2 + 2n`) nie znikają, bo przesunięcie musi zostać.
//! - Za etykietą użytą z modyfikacją B albo pośrednio (tablica skoków `SKO SW +` zdania
//!   `SKOCZ WEDLUG`, słowa ramki) nic nie znika aż do następnej etykiety, na którą coś
//!   wskazuje, bo adres liczy się dopiero przy wykonaniu.
//! - Wstawka SAS (`Item::Sas`) to nienaruszalny blok słów: nic w środku nie znika ani się nie
//!   przesuwa względem siebie. Jej początek i koniec są barierami jak etykiety (za wstawką kod
//!   jest żywy, bo można tam dojść z jej wnętrza), a nazwy z listy wstawki, które wskazują na
//!   etykiety (ramki podprogramów), są użyte pośrednio. Adres względny `* ± n` wychodzący poza
//!   wstawkę chroni słowa po drodze (interpreter zgłasza tam błąd, kompilat po prostu skacze,
//!   więc zostawiamy tę drogę taką, jaka była); adresy bezwzględne i `* ± n` z B nie są śledzone.

use super::{Item, LabelId, Operand, Program, Sym};
use crate::compile::rt::Service;

/// Okno przeskoku rozkazu: lądowania na słowach `+1 … +k` za nim.
fn skip_window(op: &str) -> u32 {
    match op {
        "POB" | "POL" => 3,
        "PZN" | "PEB" | "PPB" | "PPM" | "PRB" | "PRM" | "DZD" | "ODP" => 2,
        _ => 0,
    }
}

/// Usługi, które nie wracają za parametry.
fn no_return(s: Service) -> bool {
    matches!(
        s,
        Service::Blad
            | Service::BladSlad
            | Service::Stop
            | Service::Koniec
            | Service::KoniecTekstu
            | Service::Rozdzial
    )
}

/// Czy pozycja zajmuje słowo (wstawka SAS zajmuje kilka, ale jest jedną niepodzielną pozycją).
fn is_word(it: &Item) -> bool {
    matches!(
        it,
        Item::Ins { .. }
            | Item::AddrWord(_)
            | Item::AddrWordInd(_)
            | Item::AddrWordTag(..)
            | Item::Word(_)
            | Item::Sas(_)
    )
}

/// Skok bezwarunkowy na etykietę bez przesunięcia i bez modyfikacji.
fn plain_jump(it: &Item) -> Option<LabelId> {
    match it {
        Item::Ins {
            op: "SKO",
            arg:
                Operand {
                    sym: Sym::Label(l),
                    offset: 0,
                },
            b: false,
            p: false,
        } => Some(*l),
        _ => None,
    }
}

/// Stan programu potrzebny przebiegom: odwołania do etykiet i słowa chronione.
struct Facts {
    /// Etykieta, na którą wskazuje jakiś adres (rozkaz, parametr, stała-adres, rozdział).
    referenced: Vec<bool>,
    /// Etykieta użyta z modyfikacją B albo pośrednio: adres liczony przy wykonaniu.
    indexed: Vec<bool>,
    /// Pozycja etykiety w `items`.
    label_item: Vec<Option<usize>>,
    /// Słowo (numer od początku programu) każdej pozycji.
    word: Vec<u32>,
    /// Słowa chronione: zakresy `[etykieta, etykieta ± k]` adresów z przesunięciem.
    protected: Vec<(u32, u32)>,
}

impl Facts {
    fn is_protected(&self, w: u32) -> bool {
        self.protected.iter().any(|&(a, b)| (a..=b).contains(&w))
    }
}

impl Program {
    /// Zaczep błędu: `SSL` na tę etykietę nie wraca.
    pub fn mark_no_return(&mut self, l: LabelId) {
        self.no_return.push(l);
    }

    /// Wizjer (opis w nagłówku modułu). Przebiegi do ustalenia się programu.
    pub fn optimize(&mut self) {
        for _ in 0..8 {
            let threaded = self.thread_jumps();
            let removed = self.drop_words();
            if !threaded && !removed {
                break;
            }
        }
    }

    fn facts(&self) -> Facts {
        let n = self.labels.len();
        let mut referenced = vec![false; n];
        let mut indexed = vec![false; n];
        let mut label_item = vec![None; n];
        let mut word = Vec::with_capacity(self.items.len());
        let mut w = 0u32;
        let mut label_word = vec![0u32; n];
        for (i, it) in self.items.iter().enumerate() {
            word.push(w);
            if let Item::Label(l) = it {
                label_item[*l as usize] = Some(i);
                label_word[*l as usize] = w;
            }
            w += match it {
                Item::Sas(k) => self.inserts[*k].0.len() as u32,
                _ => u32::from(is_word(it)),
            };
        }
        let mut offsets: Vec<Operand> = Vec::new();
        let mut note = |o: Operand, referenced: &mut Vec<bool>| {
            if let Sym::Label(l) = o.sym {
                referenced[l as usize] = true;
                if o.offset != 0 {
                    offsets.push(o);
                }
            }
        };
        for it in &self.items {
            match it {
                Item::Ins { arg, b, p, .. } => {
                    note(*arg, &mut referenced);
                    if let (true, Sym::Label(l)) = (*b || *p, arg.sym) {
                        indexed[l as usize] = true;
                    }
                }
                Item::AddrWord(o) | Item::AddrWordInd(o) | Item::AddrWordTag(o, _) => {
                    note(*o, &mut referenced)
                }
                _ => {}
            }
        }
        // Nazwy z listy wstawek wskazujące na etykiety (ramki): adres liczy wstawka (`A − 2`).
        for (_, names, frame) in &self.inserts {
            for o in names.iter().map(|(_, o)| o).chain(frame) {
                note(*o, &mut referenced);
                if let Sym::Label(l) = o.sym {
                    indexed[l as usize] = true;
                }
            }
        }
        for (o, b) in &self.addr_consts {
            note(*o, &mut referenced);
            if let (true, Sym::Label(l)) = (*b, o.sym) {
                indexed[l as usize] = true;
            }
        }
        for c in &self.chapters {
            for l in [c.start, c.end, c.entry] {
                referenced[l as usize] = true;
            }
        }
        if let Some(l) = self.entry_label {
            referenced[l as usize] = true;
        }
        // Zasięg adresów względnych wstawek poza nimi.
        let mut reach: Vec<(u32, u32)> = Vec::new();
        for (i, it) in self.items.iter().enumerate() {
            let Item::Sas(k) = it else { continue };
            let (ins, ..) = &self.inserts[*k];
            let Some((lo, hi)) = ins.star_reach() else {
                continue;
            };
            let (w0, len) = (i64::from(word[i]), ins.len() as i64);
            if hi >= len {
                reach.push(((w0 + len) as u32, (w0 + hi) as u32));
            }
            if lo < 0 {
                reach.push(((w0 + lo).max(0) as u32, (w0 - 1).max(0) as u32));
            }
        }
        let protected = offsets
            .iter()
            .filter_map(|o| {
                let Sym::Label(l) = o.sym else { return None };
                label_item[l as usize]?;
                let a = i64::from(label_word[l as usize]);
                let b = a + i64::from(o.offset);
                Some((a.min(b).max(0) as u32, a.max(b).max(0) as u32))
            })
            .chain(reach)
            .collect();
        Facts {
            referenced,
            indexed,
            label_item,
            word,
            protected,
        }
    }

    /// Pierwsza pozycja zajmująca słowo od `i` (włącznie).
    fn next_word_item(&self, i: usize) -> Option<usize> {
        (i..self.items.len()).find(|&k| is_word(&self.items[k]))
    }

    /// Skok na skok: cel przestawiony na ostateczny (najwyżej kilka ogniw, bez pętli).
    fn thread_jumps(&mut self) -> bool {
        let f = self.facts();
        let mut changed = false;
        for i in 0..self.items.len() {
            let Some(mut l) = plain_jump(&self.items[i]) else {
                continue;
            };
            let first = l;
            for _ in 0..8 {
                let Some(at) = f.label_item[l as usize] else {
                    break;
                };
                let Some(k) = self.next_word_item(at) else {
                    break;
                };
                match plain_jump(&self.items[k]) {
                    Some(m) if m != l && m != first => l = m,
                    _ => break,
                }
            }
            if l != first {
                if let Item::Ins { arg, .. } = &mut self.items[i] {
                    arg.sym = Sym::Label(l);
                }
                changed = true;
            }
        }
        changed
    }

    /// Skoki na następne słowo i kod martwy.
    fn drop_words(&mut self) -> bool {
        let f = self.facts();
        let mut keep = vec![true; self.items.len()];
        // Najdalsze słowo, na którym ląduje przeskok rozkazu albo usługi stojącej wcześniej.
        let mut window_end = 0u32;
        let mut dead = false;
        // Za etykietą adresowaną przez B albo pośrednio: nic nie znika do następnej etykiety.
        let mut frozen = false;
        let mut params_left = 0usize;
        // A jest na pewno zerem (poprzedni rozkaz to `PZA`, żadna etykieta po drodze).
        let mut zero = false;
        let mut i = 0;
        while i < self.items.len() {
            let it = &self.items[i];
            let w = f.word[i];
            match it {
                Item::Label(l) => {
                    if f.referenced[*l as usize] {
                        dead = false;
                        zero = false;
                        frozen = f.indexed[*l as usize];
                    }
                    i += 1;
                    continue;
                }
                Item::Line(_) => {
                    i += 1;
                    continue;
                }
                // Wstawka: bariera z obu stron, sama nigdy nie znika.
                Item::Sas(_) => {
                    dead = false;
                    zero = false;
                    params_left = 0;
                    i += 1;
                    continue;
                }
                _ => {}
            }
            // Słowa parametrów żywego `SSL RT_n` zostają (usunięte `SSL` nie ustawia `params_left`,
            // więc jego parametry znikają jako kod martwy).
            if params_left > 0 && !matches!(it, Item::Ins { .. }) {
                zero = false;
                params_left -= 1;
                i += 1;
                continue;
            }
            params_left = 0;
            if frozen {
                i += 1;
                continue;
            }
            if dead && w > window_end && !f.is_protected(w) {
                keep[i] = false;
                i += 1;
                continue;
            }
            dead = false;
            let Item::Ins { op, arg, b, p } = it else {
                i += 1;
                continue;
            };
            // `UMA` zera zaraz po `PZA` (zapis zeruje A) jest zbędne, jeśli nie jest miejscem
            // lądowania przeskoku ani słowem ramki.
            if let (true, "UMA", Sym::Const(c)) = (zero, *op, arg.sym) {
                if !*b
                    && !*p
                    && self.consts[c as usize] == 0
                    && w > window_end
                    && !f.is_protected(w)
                {
                    keep[i] = false;
                    i += 1;
                    continue;
                }
            }
            window_end = window_end.max(w + skip_window(op));
            zero = *op == "PZA";
            // Skok na następne słowo (nie wewnątrz okna przeskoku: lądowanie za nim by się przesunęło).
            if let Some(l) = plain_jump(it) {
                let next_is_target = self.items[i + 1..]
                    .iter()
                    .take_while(|x| !is_word(x))
                    .any(|x| *x == Item::Label(l));
                if next_is_target && w >= window_end && !f.is_protected(w) {
                    keep[i] = false;
                    i += 1;
                    continue;
                }
            }
            match (*op, arg.sym) {
                ("SKO" | "WRO", _) => dead = true,
                ("SSL", Sym::Rt(s)) => {
                    params_left = self.items[i + 1..]
                        .iter()
                        .take_while(|x| {
                            matches!(
                                x,
                                Item::Word(_)
                                    | Item::AddrWord(_)
                                    | Item::AddrWordInd(_)
                                    | Item::AddrWordTag(..)
                            )
                        })
                        .count();
                    if s == Service::Fcmp {
                        window_end = window_end.max(w + params_left as u32 + 3);
                    }
                    dead = no_return(s);
                }
                ("SSL", Sym::Label(l)) => dead = self.no_return.contains(&l),
                _ => {}
            }
            i += 1;
        }
        if keep.iter().all(|&k| k) {
            return false;
        }
        let mut k = keep.iter();
        self.items.retain(|_| *k.next().expect("pozycja"));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Item, LabelId, Operand, Program, Sym};

    fn lbl(l: LabelId) -> Operand {
        Operand::new(Sym::Label(l))
    }

    /// Rozkazy programu jako tekst `OPE cel` (etykiety jako `L<n>`).
    fn ops(p: &Program) -> Vec<String> {
        p.items()
            .iter()
            .filter_map(|it| match it {
                Item::Ins { op, arg, b, .. } => Some(format!(
                    "{op} {}{}{}",
                    match arg.sym {
                        Sym::Label(l) => format!("L{l}"),
                        Sym::Abs(a) => a.to_string(),
                        Sym::Const(c) => format!("K{c}"),
                        _ => "?".into(),
                    },
                    if arg.offset != 0 {
                        format!("+{}", arg.offset)
                    } else {
                        String::new()
                    },
                    if *b { " +" } else { "" }
                )),
                Item::Word(w) => Some(format!("={w}")),
                _ => None,
            })
            .collect()
    }

    /// Okno `POB`: skoki na +1 i +2 zostają, nawet gdy celem jest następne słowo; skok na +3
    /// (ostatnie słowo okna) na następne słowo znika.
    #[test]
    fn skip_window_keeps_inner_jumps() {
        let mut p = Program::new();
        let (a, n, m) = (
            p.new_label("A", false),
            p.new_label("N", false),
            p.new_label("M", false),
        );
        p.ins("UMB", Sym::Abs(100));
        p.ins("POB", Sym::Abs(101));
        p.ins("SKO", lbl(a));
        p.ins("SKO", lbl(n));
        p.ins("SKO", lbl(n));
        p.place(n);
        p.ins("UMA", Sym::Abs(1));
        p.ins("POB", Sym::Abs(102));
        p.ins("SKO", lbl(m));
        p.ins("SKO", lbl(a));
        p.ins("SKO", lbl(a));
        p.place(m);
        p.place(a);
        p.ins("UMA", Sym::Abs(2));
        p.optimize();
        assert_eq!(
            ops(&p),
            [
                "UMB 100", "POB 101", "SKO L0", "SKO L1", "UMA 1", "POB 102", "SKO L2", "SKO L0",
                "UMA 2"
            ],
            "+2 na następne słowo zostaje (okno), +3 znika; ostatnie SKO L0 przed L0 znika"
        );
    }

    /// `UMA` zera zaraz po `PZA` znika, ale nie za etykietą, do której coś skacze, ani w oknie
    /// przeskoku (słowo za `PZA` bywa miejscem lądowania `POB`).
    #[test]
    fn zero_load_after_pza_goes() {
        let mut p = Program::new();
        let (z, k) = (p.constant(0), p.constant(5));
        let (r, a) = (p.new_label("R", false), p.new_label("A", false));
        let (z, k) = (Operand::new(z), Operand::new(k));
        p.ins("UMB", lbl(r));
        p.ins("UMA", k);
        p.ins("PZA", Sym::Abs(10));
        p.ins("UMA", z);
        p.ins("PZA", Sym::Abs(11));
        p.ins("UMA", z);
        p.ins("PZA", Sym::Abs(12));
        p.place(r);
        p.ins("UMA", z);
        p.ins("PZA", Sym::Abs(13));
        p.ins("UMB", Sym::Abs(1));
        p.ins("POB", Sym::Abs(2));
        p.ins("SKO", lbl(a));
        p.ins("PZA", Sym::Abs(14));
        p.ins("UMA", z);
        p.ins("PZA", Sym::Abs(15));
        p.place(a);
        p.ins("UMA", z);
        p.optimize();
        assert_eq!(
            ops(&p),
            [
                "UMB L0", "UMA K1", "PZA 10", "PZA 11", "PZA 12", "UMA K0", "PZA 13", "UMB 1",
                "POB 2", "SKO L1", "PZA 14", "UMA K0", "PZA 15", "UMA K0"
            ],
            "zera po PZA znikają, za etykietą R i w oknie POB zostają"
        );
    }

    /// Ramka: słowa parametrów za `SKO F' + 4` nie są kodem martwym (adres z przesunięciem).
    #[test]
    fn frame_words_stay() {
        let mut p = Program::new();
        let f = p.new_label("F'", true);
        p.ins("SSL", lbl(f));
        p.ins("SKO", Sym::Abs(0));
        p.place(f);
        p.push(Item::Word(0));
        p.ins("SKO", lbl(f).plus(4));
        p.push(Item::Word(7));
        p.push(Item::Word(8));
        p.ins("UMA", lbl(f).plus(2));
        p.ins("WRO", lbl(f));
        p.optimize();
        assert_eq!(
            ops(&p),
            ["SSL L0", "SKO 0", "=0", "SKO L0+4", "=7", "=8", "UMA L0+2", "WRO L0"]
        );
    }

    /// Tablica `SKOCZ WEDLUG` (`SKO T +`): pozycje tablicy zostają, także ostatnia na następne
    /// słowo.
    #[test]
    fn indexed_table_stays() {
        let mut p = Program::new();
        let (t, e1, e2) = (
            p.new_label("T", false),
            p.new_label("E1", false),
            p.new_label("E2", false),
        );
        p.ins("UMB", Sym::Abs(100));
        p.ins_mod("SKO", lbl(t), true, false);
        p.place(t);
        p.ins("SKO", lbl(e1));
        p.ins("SKO", lbl(e2));
        p.place(e2);
        p.ins("UMA", Sym::Abs(1));
        p.place(e1);
        p.ins("UMA", Sym::Abs(2));
        p.optimize();
        assert_eq!(
            ops(&p),
            ["UMB 100", "SKO L0 +", "SKO L1", "SKO L2", "UMA 1", "UMA 2"]
        );
    }

    /// Kod martwy za skokiem znika, a skok, który przez to staje się skokiem na następne słowo,
    /// znika w następnym przebiegu.
    #[test]
    fn dead_code_then_jump_to_next() {
        let mut p = Program::new();
        let (l, m, k) = (
            p.new_label("L", false),
            p.new_label("M", false),
            p.new_label("K", false),
        );
        p.ins("SZA", lbl(m));
        p.ins("SKO", lbl(l));
        p.ins("UMA", Sym::Abs(1));
        p.ins("PZA", Sym::Abs(2));
        p.place(l);
        p.ins("UMA", Sym::Abs(3));
        p.ins("SKO", Sym::Abs(0));
        p.place(m);
        p.ins("SKO", lbl(k));
        p.ins("UMA", Sym::Abs(4));
        p.place(k);
        p.ins("UMA", Sym::Abs(5));
        p.optimize();
        assert_eq!(ops(&p), ["SZA L1", "UMA 3", "SKO 0", "UMA 5"]);
    }

    /// Skok na skok dostaje cel ostateczny; skok pod etykietą, na którą już nic nie wskazuje,
    /// stoi za `SKO`, więc znika jako kod martwy.
    #[test]
    fn jump_threading() {
        let mut p = Program::new();
        let (n, m, k) = (
            p.new_label("N", false),
            p.new_label("M", false),
            p.new_label("K", false),
        );
        p.ins("SZA", lbl(n));
        p.ins("SKO", lbl(m));
        p.place(n);
        p.ins("UMA", Sym::Abs(1));
        p.ins("SKO", Sym::Abs(0));
        p.place(m);
        p.ins("SKO", lbl(k));
        p.place(k);
        p.ins("UMA", Sym::Abs(5));
        p.optimize();
        assert_eq!(ops(&p), ["SZA L0", "SKO L2", "UMA 1", "SKO 0", "UMA 5"]);
    }

    fn sas_insert(src: &str) -> crate::sas::Insert {
        let lines: Vec<crate::source::RawLine> = src
            .lines()
            .enumerate()
            .map(|(i, t)| crate::source::RawLine {
                no: i as u32 + 1,
                text: t.to_string(),
            })
            .collect();
        crate::sas::parse(&lines, &Default::default()).unwrap()
    }

    /// Wstawka SAS to niepodzielny blok i bariera: kod martwy przed nią i skok na następne słowo
    /// znikają jak zwykle, kod za nią zostaje (można tam dojść z jej wnętrza), a numeracja słów
    /// uwzględnia jej długość (okno `POB` za wstawką).
    #[test]
    fn insert_is_barrier_and_block() {
        let mut p = Program::new();
        let (l, m) = (p.new_label("L", false), p.new_label("M", false));
        p.ins("SKO", lbl(l));
        p.ins("UMA", Sym::Abs(1)); // martwe
        p.place(l);
        p.ins("SKO", lbl(m)); // na następne słowo: znika
        p.place(m);
        p.add_insert(
            sas_insert("  UMA 7\n  SKO * + 3\n  PZA 8"),
            Vec::new(),
            None,
        );
        p.ins("UMA", Sym::Abs(2)); // za wstawką: żywe mimo SKO we wnętrzu
        p.ins("WRO", Sym::Abs(9));
        p.ins("UMA", Sym::Abs(3)); // martwe
        p.optimize();
        let kinds: Vec<&str> = p
            .items()
            .iter()
            .filter_map(|it| match it {
                Item::Sas(_) => Some("SAS"),
                Item::Ins { op, .. } => Some(*op),
                _ => None,
            })
            .collect();
        assert_eq!(kinds, ["SAS", "UMA", "WRO"]);
    }

    /// Adres względny wstawki poza nią (`SKO * + 5` przy trzech słowach) chroni słowa po drodze:
    /// stoją za skokiem, ale nie znikają. Gdy adres kończy się we wstawce, kod martwy znika.
    #[test]
    fn insert_relative_reach_protects_words() {
        let build = |sas: &str| {
            let mut p = Program::new();
            p.add_insert(sas_insert(sas), Vec::new(), None);
            p.ins("SKO", Sym::Abs(0));
            p.ins("UMA", Sym::Abs(1));
            p.ins("UMA", Sym::Abs(2));
            p.optimize();
            ops(&p)
        };
        assert_eq!(
            build("  SKO * + 5\n  PZA 8\n  PZA 9"),
            ["SKO 0", "UMA 1", "UMA 2"]
        );
        assert_eq!(build("  SKO * + 1\n  PZA 8\n  PZA 9"), ["SKO 0"]);
    }
}
