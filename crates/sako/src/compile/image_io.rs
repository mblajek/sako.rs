//! Zapis obrazu ZAM-41 do bajtów i odczyt (ładunek pliku wykonywalnego `SAKOEXE2`,
//! docs/interpreter.md §8.3, docs/kompilator.md §13). Format własny, bez zależności: liczby
//! little-endian, napisy jako `u32 długość + bajty UTF-8`, słowa pamięci po 3 bajty.
//! Listing SAS nie jest zapisywany.

use super::asm::{ChapterInfo, Image, Layout, RtError, StructDesc};
use crate::hcode::HCode;
use crate::num::flt48::OverflowMode;
use crate::sas::Macro;
use std::collections::HashMap;

const MAGIC: &[u8; 4] = b"SKIM";
const VERSION: u32 = 1;
const NONE: u32 = u32::MAX;

struct W(Vec<u8>);

impl W {
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }

    fn str(&mut self, s: &str) {
        self.u32(s.len() as u32);
        self.0.extend_from_slice(s.as_bytes());
    }

    fn words(&mut self, w: &[u32]) {
        self.u32(w.len() as u32);
        for &x in w {
            self.0.extend_from_slice(&x.to_le_bytes()[..3]);
        }
    }
}

struct R<'a> {
    b: &'a [u8],
    pos: usize,
}

type Res<T> = Result<T, String>;

impl R<'_> {
    fn take(&mut self, n: usize) -> Res<&[u8]> {
        let end = self
            .pos
            .checked_add(n)
            .filter(|&e| e <= self.b.len())
            .ok_or("obraz ucięty albo uszkodzony")?;
        let s = &self.b[self.pos..end];
        self.pos = end;
        Ok(s)
    }

    fn u32(&mut self) -> Res<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn u8(&mut self) -> Res<u8> {
        Ok(self.take(1)?[0])
    }

    /// Liczba elementów: nie większa niż pozostałe bajty (obrona przed gigantycznym `Vec`).
    fn count(&mut self) -> Res<usize> {
        let n = self.u32()? as usize;
        if n > self.b.len() - self.pos {
            return Err("obraz uszkodzony: zła liczba elementów".into());
        }
        Ok(n)
    }

    fn str(&mut self) -> Res<String> {
        let n = self.count()?;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| "obraz: zły napis UTF-8".to_string())
    }

    fn words(&mut self) -> Res<Vec<u32>> {
        let n = self.u32()? as usize;
        let raw = self.take(n.checked_mul(3).ok_or("obraz uszkodzony")?)?;
        Ok(raw
            .chunks(3)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], 0]))
            .collect())
    }

    fn opt(&mut self) -> Res<Option<u32>> {
        let v = self.u32()?;
        Ok((v != NONE).then_some(v))
    }
}

fn opt(v: Option<u32>) -> u32 {
    v.unwrap_or(NONE)
}

impl Image {
    /// Obraz jako bajty (bez listingu).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = W(MAGIC.to_vec());
        w.u32(VERSION);
        w.u32(self.entry);
        let l = &self.layout;
        for v in [
            l.code_base,
            l.const_base,
            l.work_base,
            l.var_base,
            l.pool_base,
            l.end,
        ] {
            w.u32(v);
        }
        w.u32(self.programs as u32);
        w.u8(match self.mode {
            OverflowMode::Error => 0,
            OverflowMode::Saturate => 1,
        });
        w.u32(opt(self.header_keys));
        w.u32(opt(self.start_chapter.map(|c| c as u32)));
        w.words(&self.mem);
        w.u32(self.texts.len() as u32);
        for t in &self.texts {
            w.str(t);
        }
        w.u32(self.stop_labels.len() as u32);
        for t in &self.stop_labels {
            w.str(t);
        }
        w.u32(self.errors.len() as u32);
        for e in &self.errors {
            w.str(&e.message);
            w.str(e.code.map_or("", HCode::as_str));
            w.u32(opt(e.translator));
            w.u32(e.line);
        }
        w.u32(self.structs.len() as u32);
        for s in &self.structs {
            w.str(&s.name);
            w.u8(u8::from(s.int) | u8::from(s.formal) << 1);
            w.u32(s.base);
            w.u32(s.limit);
        }
        w.u32(self.chapters.len() as u32);
        for c in &self.chapters {
            w.u32(c.number);
            w.u32(c.entry);
            for v in [c.code.0, c.code.1, c.vars.0, c.vars.1] {
                w.u32(v);
            }
            w.u32(c.tables.len() as u32);
            for (a, words) in &c.tables {
                w.u32(*a);
                w.words(words);
            }
            w.u32(c.zero_flt.len() as u32);
            for &(a, n) in &c.zero_flt {
                w.u32(a);
                w.u32(n);
            }
            w.u32(c.pm_vars.len() as u32);
            for (name, addr, int, assigned) in &c.pm_vars {
                w.str(name);
                w.u32(*addr);
                w.u8(u8::from(*int) | u8::from(*assigned) << 1);
            }
            w.u32(c.pm_blocks.len() as u32);
            for (name, addr, int, elems) in &c.pm_blocks {
                w.str(name);
                w.u32(*addr);
                w.u8(u8::from(*int));
                w.u32(*elems);
            }
        }
        w.u32(self.lines.len() as u32);
        for &(a, n) in &self.lines {
            w.u32(a);
            w.u32(n);
        }
        w.u32(self.vars.len() as u32);
        for (n, a) in &self.vars {
            w.str(n);
            w.u32(*a);
        }
        let mut macros: Vec<_> = self.macros.iter().collect();
        macros.sort_by_key(|(a, _)| **a);
        w.u32(macros.len() as u32);
        for (a, m) in macros {
            w.u32(*a);
            w.u8(Macro::ALL.iter().position(|x| x == m).expect("makro") as u8);
        }
        match &self.data {
            Some(d) => {
                w.u8(1);
                w.str(d);
            }
            None => w.u8(0),
        }
        w.0
    }

    /// Odczyt obrazu zapisanego przez [`Image::to_bytes`]; zły format to błąd.
    pub fn from_bytes(b: &[u8]) -> Result<Image, String> {
        let mut r = R { b, pos: 0 };
        if r.take(4)? != MAGIC {
            return Err("to nie jest obraz ZAM-41 (brak znacznika SKIM)".into());
        }
        let ver = r.u32()?;
        if ver != VERSION {
            return Err(format!("nieobsługiwana wersja obrazu: {ver}"));
        }
        let entry = r.u32()?;
        let layout = Layout {
            code_base: r.u32()?,
            const_base: r.u32()?,
            work_base: r.u32()?,
            var_base: r.u32()?,
            pool_base: r.u32()?,
            end: r.u32()?,
        };
        let programs = r.u32()? as usize;
        let mode = match r.u8()? {
            0 => OverflowMode::Error,
            1 => OverflowMode::Saturate,
            x => return Err(format!("obraz: zły tryb nadmiaru {x}")),
        };
        let header_keys = r.opt()?;
        let start_chapter = r.opt()?.map(|c| c as usize);
        let mem = r.words()?;
        if mem.len() != layout.end as usize || mem.len() > crate::zam41::ADDR_LIMIT {
            return Err("obraz: długość pamięci niezgodna z układem".into());
        }
        let mut texts = Vec::new();
        for _ in 0..r.count()? {
            texts.push(r.str()?);
        }
        let mut stop_labels = Vec::new();
        for _ in 0..r.count()? {
            stop_labels.push(r.str()?);
        }
        let mut errors = Vec::new();
        for _ in 0..r.count()? {
            let message = r.str()?;
            let code = r.str()?;
            let code = if code.is_empty() {
                None
            } else {
                Some(HCode::parse(&code).ok_or("obraz: zły kod H")?)
            };
            errors.push(RtError {
                message,
                code,
                translator: r.opt()?,
                line: r.u32()?,
            });
        }
        let mut structs = Vec::new();
        for _ in 0..r.count()? {
            let name = r.str()?;
            let f = r.u8()?;
            structs.push(StructDesc {
                name,
                int: f & 1 != 0,
                formal: f & 2 != 0,
                base: r.u32()?,
                limit: r.u32()?,
            });
        }
        let mut chapters = Vec::new();
        for _ in 0..r.count()? {
            let number = r.u32()?;
            let entry = r.u32()?;
            let code = (r.u32()?, r.u32()?);
            let vars = (r.u32()?, r.u32()?);
            let mut tables = Vec::new();
            for _ in 0..r.count()? {
                tables.push((r.u32()?, r.words()?));
            }
            let mut zero_flt = Vec::new();
            for _ in 0..r.count()? {
                zero_flt.push((r.u32()?, r.u32()?));
            }
            let mut pm_vars = Vec::new();
            for _ in 0..r.count()? {
                let name = r.str()?;
                let addr = r.u32()?;
                let f = r.u8()?;
                pm_vars.push((name, addr, f & 1 != 0, f & 2 != 0));
            }
            let mut pm_blocks = Vec::new();
            for _ in 0..r.count()? {
                let name = r.str()?;
                pm_blocks.push((name, r.u32()?, r.u8()? != 0, r.u32()?));
            }
            // Zakresy muszą mieścić się w obrazie (wykonanie kopiuje je z `mem`).
            let end = layout.end;
            let ok = code.0 <= code.1
                && code.1 <= end
                && vars.0 <= vars.1
                && vars.1 <= end
                && entry < end
                && tables
                    .iter()
                    .all(|(a, w)| (*a as usize) + w.len() <= end as usize)
                && zero_flt
                    .iter()
                    .all(|&(a, n)| (a as usize) + n as usize <= end as usize);
            if !ok {
                return Err("obraz: rozdział poza pamięcią".into());
            }
            chapters.push(ChapterInfo {
                number,
                entry,
                code,
                vars,
                tables,
                zero_flt,
                pm_vars,
                pm_blocks,
            });
        }
        let mut lines = Vec::new();
        for _ in 0..r.count()? {
            lines.push((r.u32()?, r.u32()?));
        }
        let mut vars = Vec::new();
        for _ in 0..r.count()? {
            vars.push((r.str()?, r.u32()?));
        }
        let mut macros = HashMap::new();
        for _ in 0..r.count()? {
            let a = r.u32()?;
            let m = *Macro::ALL
                .get(r.u8()? as usize)
                .ok_or("obraz: zły makrorozkaz")?;
            macros.insert(a, m);
        }
        let data = match r.u8()? {
            0 => None,
            _ => Some(r.str()?),
        };
        if r.pos != b.len() {
            return Err("obraz: nadmiarowe bajty".into());
        }
        if start_chapter.is_some_and(|c| c >= chapters.len()) || entry as usize >= mem.len() {
            return Err("obraz: zły rozdział startowy albo wejście".into());
        }
        Ok(Image {
            mem,
            entry,
            layout,
            texts,
            stop_labels,
            errors,
            structs,
            mode,
            header_keys,
            chapters,
            data,
            start_chapter,
            programs,
            lines,
            vars,
            listing: String::new(),
            macros,
        })
    }
}
