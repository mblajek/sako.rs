//! Taśmy magnetyczne (stacja = komplet szpul, `ZMIEN` przełącza cyklicznie): `OTWORZ`, `ZAPISZ`, `ZAMKNIJ`, `ZNAJDZ`, `POSUN`, `POBIERZ`, `ZMIEN`
//! oraz funkcje `CHR` i `BTM` (docs/sako/09 §2, G 157–173, 307, 389–390).
//!
//! Model [09 hints pkt 5–9]: każda ze stacji 0–7 to lista logicznych bloków TM ([`TapeBlock`])
//! i położenie głowicy. Numer bloku TM = indeks na liście (MEP pierwszego zbioru ma numer 0,
//! pierwsze dane 1 [G 158, 164]). Sum kontrolnych i bitów technicznych nie odwzorowujemy
//! [G 157]; czasu przewijania nie symulujemy.

use super::*;

/// Maksymalna liczba słów danych w jednym bloku TM [G 157, PO 7.3].
pub const TAPE_BLOCK_WORDS: usize = 1024;

/// Pojemność pustej szpuli w słowach: ok. 10 mln znaków, 3 znaki na słowo [KO 32].
// PO 7.6: źródła nie podają pojemności w słowach; koniec taśmy daje `CHR = 1` po `ZAPISZ`.
pub const DEFAULT_TAPE_WORDS: usize = 3_300_000;

/// Czy błędy `XZ`, `XP`, `XC` (kody `CHR` z G 390) kończą program. `false`: błąd miękki,
/// program liczy dalej i może zbadać `CHR` [G 167].
// PO 7.2: G tylko mapuje `CHR` na litery błędu, skutek nieopisany.
pub const TAPE_ERROR_IS_FATAL: bool = false;

/// Numer stacji `n` w zdaniu spoza 0..=7 to błąd `XT` (przyczyna 62) [G 389].
const STATIONS: usize = 8;

/// Blok TM [G 157–159].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TapeBlock {
    /// Metryka początku zbioru/sekcji: nazwa (4 znaczące znaki), numer sekcji, ważność w dniach.
    Mep {
        name: String,
        section: u32,
        validity: u32,
    },
    /// Blok danych, do 1024 słów 24-bitowych.
    Data(Vec<u32>),
    /// Metryka końca zbioru.
    Mek,
    /// Metryka końca szpuli.
    Mks,
    /// Metryka końca zapisu.
    Mkz,
}

/// Taśma jednej stacji.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tape {
    pub blocks: Vec<TapeBlock>,
    /// Numer bloku TM bezpośrednio przed głowicą (wartość `BTM`) [G 159].
    pub head: usize,
    /// Wynik ostatniego zdania taśmowego (wartość `CHR`) [G 159].
    pub chr: i32,
    /// Pojemność w słowach danych.
    pub capacity_words: usize,
}

impl Default for Tape {
    fn default() -> Self {
        Tape {
            blocks: Vec::new(),
            head: 0,
            chr: 0,
            capacity_words: DEFAULT_TAPE_WORDS,
        }
    }
}

/// Nazwa zbioru: 4 pierwsze znaki, wielkie litery [G 159].
fn name4(n: &str) -> String {
    n.chars().take(4).collect::<String>().to_uppercase()
}

const MAGIC: &[u8; 4] = b"SKTP";

impl Tape {
    /// Zapis binarny (docs/interpreter.md §4.5): `SKTP`, potem rekordy: tag `u8`
    /// (1 MEP, 2 dane, 3 MEK, 4 MKS, 5 MKZ); MEP: 4 bajty nazwy (spacje), `u32` sekcja,
    /// `u32` ważność; dane: `u32` liczba słów i słowa po 3 bajty; wszystko big-endian.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        for b in &self.blocks {
            match b {
                TapeBlock::Mep {
                    name,
                    section,
                    validity,
                } => {
                    out.push(1);
                    let mut n = name.clone().into_bytes();
                    n.resize(4, b' ');
                    out.extend_from_slice(&n[..4]);
                    out.extend_from_slice(&section.to_be_bytes());
                    out.extend_from_slice(&validity.to_be_bytes());
                }
                TapeBlock::Data(w) => {
                    out.push(2);
                    out.extend_from_slice(&(w.len() as u32).to_be_bytes());
                    for x in w {
                        out.extend_from_slice(&x.to_be_bytes()[1..]);
                    }
                }
                TapeBlock::Mek => out.push(3),
                TapeBlock::Mks => out.push(4),
                TapeBlock::Mkz => out.push(5),
            }
        }
        out
    }

    /// Odczyt formatu z [`Tape::to_bytes`]; pusty plik to pusta taśma. Głowica na początku.
    pub fn from_bytes(b: &[u8]) -> Result<Tape, String> {
        let mut t = Tape::default();
        if b.is_empty() {
            return Ok(t);
        }
        if b.len() < 4 || &b[..4] != MAGIC {
            return Err("to nie jest plik taśmy (brak nagłówka SKTP)".into());
        }
        let (mut i, short) = (4, "plik taśmy ucięty");
        let u32_at = |i: usize| -> Result<u32, String> {
            b.get(i..i + 4)
                .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
                .ok_or_else(|| short.to_string())
        };
        while i < b.len() {
            let tag = b[i];
            i += 1;
            match tag {
                1 => {
                    let n = b.get(i..i + 4).ok_or(short)?;
                    let name = String::from_utf8_lossy(n).trim_end().to_string();
                    t.blocks.push(TapeBlock::Mep {
                        name,
                        section: u32_at(i + 4)?,
                        validity: u32_at(i + 8)?,
                    });
                    i += 12;
                }
                2 => {
                    let n = u32_at(i)? as usize;
                    i += 4;
                    if n > TAPE_BLOCK_WORDS {
                        return Err("blok danych dłuższy niż 1024 słowa".into());
                    }
                    let raw = b.get(i..i + 3 * n).ok_or(short)?;
                    t.blocks.push(TapeBlock::Data(
                        raw.chunks(3)
                            .map(|c| u32::from_be_bytes([0, c[0], c[1], c[2]]))
                            .collect(),
                    ));
                    i += 3 * n;
                }
                3 => t.blocks.push(TapeBlock::Mek),
                4 => t.blocks.push(TapeBlock::Mks),
                5 => t.blocks.push(TapeBlock::Mkz),
                x => return Err(format!("zły znacznik bloku {x} w pliku taśmy")),
            }
        }
        Ok(t)
    }

    /// Czy przed głowicą (licząc wstecz po blokach danych) stoi MEP: zbiór jest otwarty.
    fn set_is_open(&self) -> bool {
        self.blocks[..self.head.min(self.blocks.len())]
            .iter()
            .rev()
            .find(|b| !matches!(b, TapeBlock::Data(_)))
            .is_some_and(|b| matches!(b, TapeBlock::Mep { .. }))
    }

    /// Zapisuje metrykę w miejscu `at`: ucina resztę taśmy, głowica za nią [09 §2.6].
    fn write_mep(&mut self, at: usize, name: &str, section: u32, validity: u32) {
        self.blocks.truncate(at);
        self.blocks.push(TapeBlock::Mep {
            name: name4(name),
            section,
            validity,
        });
        self.head = self.blocks.len();
        self.chr = 0;
    }

    /// `OTWORZ a : y [, s [, w]]` [G 160–161].
    pub fn open_start(&mut self, y: &str, s: u32, w: u32) {
        self.write_mep(0, y, s, w);
    }

    /// `OTWORZ a, x : y…`: nowa metryka w miejscu MEP zbioru `x`; `CHR = 1`, gdy brak `x`.
    pub fn open_replace(&mut self, x: &str, y: &str, s: u32, w: u32) {
        let x = name4(x);
        let at = self
            .blocks
            .iter()
            .position(|b| matches!(b, TapeBlock::Mep { name, .. } if *name == x));
        match at {
            Some(i) => self.write_mep(i, y, s, w),
            None => self.chr = 1,
        }
    }

    /// `OTWORZ a, * : y…`: nowa metryka na miejscu MKZ; bez MKZ `CHR = 3` (błąd poszukiwania).
    // PO 7.8: zachowanie na pustej taśmie i taśmie bez MKZ (G 162: „poprawność zależy od MKZ”).
    pub fn open_after_last(&mut self, y: &str, s: u32, w: u32) {
        match self.blocks.iter().position(|b| *b == TapeBlock::Mkz) {
            Some(i) => self.write_mep(i, y, s, w),
            None => self.chr = 3,
        }
    }

    /// `ZAPISZ`: dopisuje bloki danych w miejscu głowicy; zwraca numer pierwszego bloku TM albo
    /// `None` przy końcu taśmy (`CHR = 1`, taśma bez zmian) [G 163–165].
    pub fn write_data(&mut self, blocks: &[Vec<u32>]) -> Option<usize> {
        // Bez otwartego zbioru (brak MEP) zapis psułby strukturę taśmy: `CHR = 1`, taśma bez zmian [G 165].
        if !self.set_is_open() {
            self.chr = 1;
            return None;
        }
        let first = self.head.min(self.blocks.len());
        let kept: usize = self.blocks[..first]
            .iter()
            .map(|b| match b {
                TapeBlock::Data(w) => w.len(),
                _ => 0,
            })
            .sum();
        let new: usize = blocks.iter().map(Vec::len).sum();
        if kept + new > self.capacity_words {
            self.chr = 1;
            return None;
        }
        self.blocks.truncate(first);
        for b in blocks {
            for chunk in b.chunks(TAPE_BLOCK_WORDS) {
                self.blocks.push(TapeBlock::Data(chunk.to_vec()));
            }
        }
        self.head = self.blocks.len();
        self.chr = 0;
        Some(first)
    }

    /// `ZAMKNIJ (Z)`: MEK i MKZ, głowica przed MKZ; `(S)`: MKS, głowica za nim [G 166].
    /// `CHR = 1`, gdy nie ma otwartego zbioru (nie da się zapisać metryk).
    pub fn close(&mut self, end_of_reel: bool) {
        if !self.set_is_open() {
            self.chr = 1;
            return;
        }
        self.blocks.truncate(self.head);
        if end_of_reel {
            self.blocks.push(TapeBlock::Mks);
            self.head = self.blocks.len();
        } else {
            self.blocks.push(TapeBlock::Mek);
            self.blocks.push(TapeBlock::Mkz);
            self.head = self.blocks.len() - 1;
        }
        self.chr = 0;
    }

    /// `ZNAJDZ a : y [, s]` od początku taśmy: 0 znaleziono (głowica za MEP), 1 brak zbioru,
    /// 2 inny numer sekcji [G 167–168].
    pub fn find(&mut self, y: &str, s: u32) -> i32 {
        let y = name4(y);
        let mut name_seen = false;
        for (i, b) in self.blocks.iter().enumerate() {
            if let TapeBlock::Mep { name, section, .. } = b {
                if *name == y {
                    name_seen = true;
                    if *section == s {
                        self.head = i + 1;
                        self.chr = 0;
                        return 0;
                    }
                }
            }
        }
        self.chr = if name_seen { 2 } else { 1 };
        self.chr
    }
}

/// Magazyn szpul stacji: skąd `ZMIEN` bierze następną szpulę i dokąd odkłada zdjętą.
/// Rdzeń nie robi operacji na plikach; CLI dostarcza implementację plikową z blokadami
/// (docs/interpreter.md §4.5), a [`MemoryReelStore`] jest domyślny (WASM, testy).
pub trait ReelStore {
    /// Liczba szpul kompletu stacji (0 = stacja nieobsługiwana przez ten magazyn).
    fn reel_count(&self, station: usize) -> usize;
    /// Zakłada szpulę `index` (0-based) na stacji: wczytuje jej aktualną zawartość.
    fn mount(&mut self, station: usize, index: usize) -> Result<Tape, String>;
    /// Zdejmuje szpulę `index` ze stacji: zapisuje ją i zwalnia.
    fn unmount(&mut self, station: usize, index: usize, tape: &Tape) -> Result<(), String>;
}

/// Magazyn w pamięci: komplety szpul wszystkich stacji; zdjęta szpula wraca na swoje miejsce.
#[derive(Default)]
pub struct MemoryReelStore {
    sets: Vec<Vec<Tape>>,
}

impl MemoryReelStore {
    /// Ustawia komplet stacji (pusty = stacja bez kompletu).
    pub fn set(&mut self, station: usize, reels: Vec<Tape>) {
        if self.sets.len() <= station {
            self.sets.resize_with(station + 1, Vec::new);
        }
        self.sets[station] = reels;
    }

    /// Szpula `index` kompletu (bez szpuli założonej: pusta).
    pub fn reel(&self, station: usize, index: usize) -> Option<&Tape> {
        self.sets.get(station)?.get(index)
    }
}

impl ReelStore for MemoryReelStore {
    fn reel_count(&self, station: usize) -> usize {
        self.sets.get(station).map_or(0, Vec::len)
    }

    fn mount(&mut self, station: usize, index: usize) -> Result<Tape, String> {
        let slot = self
            .sets
            .get_mut(station)
            .and_then(|s| s.get_mut(index))
            .ok_or_else(|| format!("brak szpuli {index} na stacji {station}"))?;
        Ok(std::mem::take(slot))
    }

    fn unmount(&mut self, station: usize, index: usize, tape: &Tape) -> Result<(), String> {
        let slot = self
            .sets
            .get_mut(station)
            .and_then(|s| s.get_mut(index))
            .ok_or_else(|| format!("brak szpuli {index} na stacji {station}"))?;
        *slot = tape.clone();
        Ok(())
    }
}

/// Stacje taśmowe 0–7 wraz z magazynami szpul: stan wspólny interpretera i kompilatora
/// (docs/kompilator.md §12). Szpula założona na stacji leży w `tapes`.
pub struct ReelSet {
    pub(crate) tapes: Vec<Tape>,
    /// Magazyn w pamięci: komplety szpul stacji bez magazynu zewnętrznego; miejsce szpuli
    /// założonej na stacji jest w nim puste, bo szpula leży w `tapes[s]`.
    mem_reels: MemoryReelStore,
    /// Magazyn zewnętrzny (np. pliki w CLI) i liczba szpul kompletu każdej stacji, którą obsługuje
    /// (0 = stacja w magazynie pamięciowym).
    ext_reels: Option<Box<dyn ReelStore>>,
    ext_kit: Vec<usize>,
    /// Czy szpula `tapes[s]` jest założona z magazynu zewnętrznego (do zwolnienia na końcu).
    ext_mounted: Vec<bool>,
    reel_cur: Vec<usize>,
}

impl Default for ReelSet {
    fn default() -> Self {
        ReelSet {
            tapes: vec![Tape::default(); STATIONS],
            mem_reels: MemoryReelStore::default(),
            ext_reels: None,
            ext_kit: vec![0; STATIONS],
            ext_mounted: vec![false; STATIONS],
            reel_cur: vec![0; STATIONS],
        }
    }
}

/// Wynik zbierania bloków TM dla `POBIERZ`: słowa każdego bloku, głowica i `CHR`.
pub(crate) struct Gathered {
    pub blocks: Vec<Vec<u32>>,
    pub head: usize,
    pub chr: i32,
}

impl Tape {
    /// Zbiera słowa dla bloków o podanych rozmiarach (w słowach) od głowicy `head` [G 170–171].
    /// `Err((k, got))`: długości bloków TM nie dają rozmiaru `k`-tego bloku (PO 7.7).
    pub(crate) fn gather(
        &self,
        mut head: usize,
        wants: &[usize],
    ) -> Result<Gathered, (usize, usize)> {
        let mut blocks = Vec::new();
        let mut chr = 0;
        'list: for (k, &want) in wants.iter().enumerate() {
            let mut got: Vec<u32> = Vec::new();
            while got.len() < want {
                match self.blocks.get(head) {
                    Some(TapeBlock::Data(w)) => {
                        got.extend_from_slice(w);
                        head += 1;
                    }
                    Some(TapeBlock::Mek | TapeBlock::Mkz) => {
                        chr = 1;
                        break 'list;
                    }
                    Some(TapeBlock::Mks) => {
                        chr = 2;
                        break 'list;
                    }
                    Some(TapeBlock::Mep { .. }) => {
                        chr = 3;
                        break 'list;
                    }
                    None => {
                        chr = 4;
                        break 'list;
                    }
                }
            }
            if got.len() != want {
                return Err((k, got.len()));
            }
            blocks.push(got);
        }
        Ok(Gathered { blocks, head, chr })
    }
}

impl ReelSet {
    /// Ustawia komplet szpul stacji `station` (0..=7) w pamięci; zakłada szpulę 1 (indeks 0),
    /// głowice na początku. Pusty komplet = stacja bez kompletu (praca w pamięci).
    pub fn set_reels(&mut self, station: usize, reels: Vec<Tape>) {
        if station >= STATIONS {
            return;
        }
        self.ext_kit[station] = 0;
        self.ext_mounted[station] = false;
        self.reel_cur[station] = 0;
        let empty = reels.is_empty();
        self.mem_reels.set(station, reels);
        self.tapes[station] = if empty {
            Tape::default()
        } else {
            let mut t = self.mem_reels.mount(station, 0).unwrap_or_default();
            t.head = 0;
            t
        };
    }

    /// Podłącza magazyn zewnętrzny (zob. [`Interp::set_reel_store`]).
    pub fn set_reel_store(&mut self, mut store: Box<dyn ReelStore>) -> Result<(), String> {
        for st in 0..STATIONS {
            let n = store.reel_count(st);
            if n == 0 {
                continue;
            }
            let mut t = store.mount(st, 0)?;
            t.head = 0;
            self.tapes[st] = t;
            self.reel_cur[st] = 0;
            self.ext_kit[st] = n;
            self.ext_mounted[st] = true;
            self.mem_reels.set(st, Vec::new());
        }
        self.ext_reels = Some(store);
        Ok(())
    }

    /// Zdejmuje szpule założone z magazynu zewnętrznego (zapis i zwolnienie). Próbuje wszystkich
    /// stacji; zwraca wszystkie błędy.
    pub fn release_reels(&mut self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        if let Some(store) = self.ext_reels.as_mut() {
            for st in 0..STATIONS {
                if self.ext_mounted[st] {
                    self.ext_mounted[st] = false;
                    if let Err(m) = store.unmount(st, self.reel_cur[st], &self.tapes[st]) {
                        errors.push(m);
                    }
                }
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    pub fn set_tape(&mut self, station: usize, tape: Tape) {
        self.set_reels(station, vec![tape]);
    }

    pub fn tape(&self, station: usize) -> &Tape {
        &self.tapes[station]
    }

    /// Wszystkie szpule kompletu stacji w kolejności 1…N (bez kompletu: sama bieżąca).
    /// Dla stacji z magazynem zewnętrznym tylko założona (reszta leży w jego plikach).
    pub fn reels(&self, station: usize) -> Vec<&Tape> {
        let n = self.mem_reels.reel_count(station);
        if n == 0 || self.ext_kit[station] > 0 {
            return vec![&self.tapes[station]];
        }
        (0..n)
            .map(|i| {
                if i == self.reel_cur[station] {
                    &self.tapes[station]
                } else {
                    self.mem_reels
                        .reel(station, i)
                        .unwrap_or(&self.tapes[station])
                }
            })
            .collect()
    }

    /// Indeks (od 0) szpuli założonej na stacji.
    pub fn current_reel(&self, station: usize) -> usize {
        self.reel_cur[station]
    }

    /// Numer stacji 0..=7 albo błąd `XT` [G 389].
    pub(crate) fn check_station(n: i32, line: u32) -> Result<usize, RunError> {
        if (0..STATIONS as i32).contains(&n) {
            Ok(n as usize)
        } else {
            Err(program_error(
                line,
                Some(HCode::Xt),
                format!("błędny numer taśmy magnetycznej {n} (0..7)"),
            ))
        }
    }

    /// `ZMIEN a` [G 172–173]: zakłada następną szpulę kompletu cyklicznie 0 → 1 → … → N → 0;
    /// stacja bez kompletu dostaje pustą szpulę. Zwraca komunikat dla konsoli operatora.
    // PO 7.3: wiązanie stacji z kanałem i modułem; przyjmujemy kanał 1, moduł = numer stacji.
    pub(crate) fn change_reel(&mut self, a: usize, line: u32) -> Result<String, RunError> {
        let ext = self.ext_kit[a] > 0;
        let n = if ext {
            self.ext_kit[a]
        } else {
            self.mem_reels.reel_count(a)
        };
        if n == 0 {
            self.tapes[a] = Tape::default();
        } else {
            let cur = self.reel_cur[a];
            let next = (cur + 1) % n;
            let fail = |m: String| program_error(line, None, format!("ZMIEN {a}: {m}"));
            let store: &mut dyn ReelStore = match (ext, self.ext_reels.as_mut()) {
                (true, Some(s)) => s.as_mut(),
                _ => &mut self.mem_reels,
            };
            if ext && !self.ext_mounted[a] {
                // poprzednie założenie się nie udało; nie ma czego zdejmować
            } else {
                store.unmount(a, cur, &self.tapes[a]).map_err(fail)?;
            }
            if ext {
                self.ext_mounted[a] = false;
                self.tapes[a] = Tape::default();
            }
            self.tapes[a] = store.mount(a, next).map_err(fail)?;
            self.ext_mounted[a] = ext;
            self.reel_cur[a] = next;
        }
        self.tapes[a].head = 0;
        self.tapes[a].chr = 0;
        Ok(format!("ZMIEN SZPULE NA 1 - {a:02}\n"))
    }

    /// `POSUN`: głowica na blok TM `n` albo błąd (PO 7.9).
    pub(crate) fn seek(&mut self, a: usize, n: i32, line: u32, op: &str) -> Result<(), RunError> {
        let t = &mut self.tapes[a];
        if n < 0 || n as usize > t.blocks.len() {
            // PO 7.9: oryginał przewinąłby do końca; źródła nie opisują skutku.
            return Err(program_error(
                line,
                None,
                format!("{op}: blok TM {n} poza taśmą (0..{})", t.blocks.len()),
            ));
        }
        t.head = n as usize;
        Ok(())
    }
}

/// Kod błędu miękkiego po zdaniu taśmowym (`CHR` ≠ 0 z tabeli G 390).
pub(crate) fn open_signal(chr: i32) -> Option<HCode> {
    match chr {
        1 => Some(HCode::Xz),
        2 => Some(HCode::Xp),
        3 => Some(HCode::Xc),
        _ => None,
    }
}

impl Interp<'_> {
    pub fn set_reels(&mut self, station: usize, reels: Vec<Tape>) {
        self.rs.set_reels(station, reels);
    }

    /// Podłącza magazyn zewnętrzny: każda stacja, dla której `reel_count > 0`, dostaje komplet
    /// z magazynu, a szpula 0 jest zakładana od razu, stacjami rosnąco (A–H); kolejność jest
    /// stała (unikanie zakleszczeń blokad). Błąd zakładania przerywa i jest zwracany.
    /// Na końcu programu trzeba wywołać [`Interp::release_reels`].
    pub fn set_reel_store(&mut self, store: Box<dyn ReelStore>) -> Result<(), String> {
        self.rs.set_reel_store(store)
    }

    pub fn release_reels(&mut self) -> Result<(), Vec<String>> {
        self.rs.release_reels()
    }

    pub fn set_tape(&mut self, station: usize, tape: Tape) {
        self.rs.set_tape(station, tape);
    }

    /// Szpula założona na stacji (bieżąca), np. do zapisu w pliku.
    pub fn tape(&self, station: usize) -> &Tape {
        self.rs.tape(station)
    }

    pub fn reels(&self, station: usize) -> Vec<&Tape> {
        self.rs.reels(station)
    }

    pub fn current_reel(&self, station: usize) -> usize {
        self.rs.current_reel(station)
    }

    fn station(&mut self, io: &mut Io<'_>, e: &Expr, line: u32) -> Result<usize, RunError> {
        let n = self.eval_int(io, e, line, "numer stacji taśmy")?.to_i32();
        self.check_station(n, line)
    }

    pub(super) fn check_station(&self, n: i32, line: u32) -> Result<usize, RunError> {
        ReelSet::check_station(n, line)
    }

    /// `CHR(n)` albo `BTM(n)` [G 159, 307].
    pub(super) fn tape_function(&self, key: &str, n: i32, line: u32) -> Result<Value, RunError> {
        let t = &self.rs.tapes[self.check_station(n, line)?];
        let v = if key == "CHR" { t.chr } else { t.head as i32 };
        Ok(Value::Int(Int24::try_from_i32(v).unwrap_or(Int24::ZERO)))
    }

    /// Po zdaniu: `CHR` ≠ 0 z tabeli G 390 daje błąd `XZ`/`XP`/`XC`.
    fn tape_signal(&mut self, st: usize, code: Option<HCode>, line: u32) -> Result<(), RunError> {
        let Some(code) = code else { return Ok(()) };
        if TAPE_ERROR_IS_FATAL {
            return Err(program_error(
                line,
                Some(code),
                format!("taśma {st}: CHR = {}", self.rs.tapes[st].chr),
            ));
        }
        self.soft(code, line);
        Ok(())
    }

    fn opt_u32(
        &mut self,
        io: &mut Io<'_>,
        e: Option<&Expr>,
        default: u32,
        line: u32,
        what: &str,
    ) -> Result<u32, RunError> {
        Ok(match e {
            None => default,
            Some(e) => self.eval_int(io, e, line, what)?.to_i32().max(0) as u32,
        })
    }

    pub(super) fn exec_otworz(
        &mut self,
        io: &mut Io<'_>,
        st: &Stmt,
        line: u32,
    ) -> Result<(), RunError> {
        let Stmt::Otworz {
            station,
            from,
            name,
            section,
            validity,
        } = st
        else {
            unreachable!()
        };
        let a = self.station(io, station, line)?;
        let s = self.opt_u32(io, section.as_ref(), 1, line, "numer sekcji")?;
        let w = self.opt_u32(io, validity.as_ref(), 0, line, "okres ważności")?;
        let t = &mut self.rs.tapes[a];
        match from {
            TapeFrom::Start => t.open_start(&name.text, s, w),
            TapeFrom::Star => t.open_after_last(&name.text, s, w),
            TapeFrom::Name(x) => t.open_replace(&x.text, &name.text, s, w),
        }
        let code = open_signal(self.rs.tapes[a].chr);
        self.tape_signal(a, code, line)
    }

    pub(super) fn exec_zapisz_tasma(
        &mut self,
        io: &mut Io<'_>,
        station: &Expr,
        first: Option<&LValue>,
        blocks: &[Name],
        line: u32,
    ) -> Result<(), RunError> {
        let a = self.station(io, station, line)?;
        let mut data = Vec::new();
        for b in blocks {
            data.push(self.drum_item_words(io, &ReadItem::Block(b.clone()), line)?);
        }
        if let Some(n) = self.rs.tapes[a].write_data(&data) {
            if let Some(z) = first {
                self.assign_int(io, z, n as i32, line)?;
            }
        }
        Ok(())
    }

    /// Zapis liczby całkowitej do zmiennej (numer bloku TM w `ZAPISZ a, z`).
    fn assign_int(
        &mut self,
        io: &mut Io<'_>,
        z: &LValue,
        v: i32,
        line: u32,
    ) -> Result<(), RunError> {
        let v = Value::Int(Int24::try_from_i32(v).unwrap_or(Int24::ZERO));
        match z {
            LValue::Var(name) if self.ctx.has_block(key4(name)) => {
                self.write_elem(name, &[], v, line)
            }
            LValue::Var(name) => {
                let v = self.convert(self.is_int_name(name), v);
                self.ctx.set_var(key4(name), v);
                Ok(())
            }
            LValue::Elem { name, indices } => {
                let idx = self.eval_indices(io, indices, line)?;
                self.write_elem(name, &idx, v, line)
            }
        }
    }

    pub(super) fn exec_zamknij(
        &mut self,
        io: &mut Io<'_>,
        end_of_reel: bool,
        station: &Expr,
        line: u32,
    ) -> Result<(), RunError> {
        let a = self.station(io, station, line)?;
        self.rs.tapes[a].close(end_of_reel);
        let code = (self.rs.tapes[a].chr == 1).then_some(HCode::Xp);
        self.tape_signal(a, code, line)
    }

    pub(super) fn exec_znajdz(
        &mut self,
        io: &mut Io<'_>,
        st: (&Expr, &Name, Option<&Expr>),
        line: u32,
    ) -> Result<(), RunError> {
        let a = self.station(io, st.0, line)?;
        let s = self.opt_u32(io, st.2, 1, line, "numer sekcji")?;
        let r = self.rs.tapes[a].find(&st.1.text, s);
        let code = match r {
            1 => Some(HCode::Xz),
            3 => Some(HCode::Xc),
            _ => None,
        };
        self.tape_signal(a, code, line)
    }

    pub(super) fn exec_posun(
        &mut self,
        io: &mut Io<'_>,
        station: &Expr,
        block: &Expr,
        line: u32,
    ) -> Result<(), RunError> {
        let a = self.station(io, station, line)?;
        let n = self.eval_int(io, block, line, "numer bloku TM")?.to_i32();
        self.rs.seek(a, n, line, "POSUN")
    }

    pub(super) fn exec_pobierz(
        &mut self,
        io: &mut Io<'_>,
        st: (&Expr, Option<&Expr>, &[Name]),
        line: u32,
    ) -> Result<(), RunError> {
        let a = self.station(io, st.0, line)?;
        if let Some(e) = st.1 {
            let n = self.eval_int(io, e, line, "numer bloku TM")?.to_i32();
            self.rs.seek(a, n, line, "POBIERZ")?;
        }
        let head = self.rs.tapes[a].head;
        let mut meta: Vec<(usize, usize)> = Vec::new();
        for b in st.2 {
            let key = key4(b);
            let bl = &self.ctx.blk(key);
            let size: usize = self.dims_of(&key).iter().product();
            meta.push((bl.base, size * if bl.int { 1 } else { 2 }));
        }
        let wants: Vec<usize> = meta.iter().map(|m| m.1).collect();
        let g = match self.rs.tapes[a].gather(head, &wants) {
            Ok(g) => g,
            // Pojemność bloku = suma długości bloków TM [G 170]; błąd bez opisanego skutku.
            // PO 7.7: błąd wykonania własny.
            Err((k, got)) => {
                return Err(program_error(
                    line,
                    None,
                    format!(
                        "POBIERZ: blok {} ma {} słów, a bloki TM dały {got} (G 171; PO 7.7)",
                        st.2[k], wants[k]
                    ),
                ))
            }
        };
        let (head, chr) = (g.head, g.chr);
        let loaded: Vec<(usize, usize, Vec<u32>)> = meta
            .iter()
            .zip(g.blocks)
            .map(|(&(base, n), w)| (base, n, w))
            .collect();
        for (base, n, w) in loaded {
            if base + n > self.mem.len() {
                self.out_of_pool_error(line)?;
            } else {
                self.mem[base..base + n].copy_from_slice(&w);
            }
        }
        let t = &mut self.rs.tapes[a];
        t.head = head;
        t.chr = chr;
        let code = match chr {
            4 => Some(HCode::Xc),
            _ => None,
        };
        self.tape_signal(a, code, line)
    }

    /// `ZMIEN a`: komunikat `ZMIEN SZPULE NA c - dd` (na konsolę operatora); zakłada następną szpulę kompletu
    /// cyklicznie 0 → 1 → … → N → 0 (komplet szpul 0..N; przy jednej szpuli ponownie tę samą); stacja bez kompletu dostaje
    /// pustą szpulę [G 172–173].
    // PO 7.3: wiązanie stacji z kanałem i modułem; przyjmujemy kanał 1, moduł = numer stacji.
    pub(super) fn exec_zmien(
        &mut self,
        io: &mut Io<'_>,
        station: &Expr,
        line: u32,
    ) -> Result<(), RunError> {
        let a = self.station(io, station, line)?;
        let msg = self.rs.change_reel(a, line)?;
        // Komunikat po wymianie szpul (zdjęta już zapisana i zwolniona, nowa założona).
        // Na konsolę operatora, nie na wydruk programu [09 §2.5, G 172–173].
        io.out.console(&msg);
        self.console_log.push_str(&msg);
        Ok(())
    }
}
