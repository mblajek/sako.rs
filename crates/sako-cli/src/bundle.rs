//! Samodzielny plik wykonywalny z osadzonym programem (docs/interpreter.md §8.3, M6).
//!
//! Układ pliku: `[binarka sako][ładunek][stopka]`. Bez zależności zewnętrznych.
//!
//! Stopka (24 bajty, liczby little-endian):
//! `długość ładunku: u64 | CRC32 ładunku: u32 | wersja formatu: u32 | "SAKOEXE1"` (wersja 1,
//! program jako tekst) albo `… | 2 | "SAKOEXE2"` (wersja 2, kod maszynowy ZAM-41: obraz pamięci
//! zamiast tekstu programu, uruchamiany bez parsowania i analizy; zob. docs/kompilator.md §13).
//!
//! Ładunek (wersja 1; wersja 2 ma bit 4 i obraz zamiast programu):
//! `flagi: u8` (bit 0 = są dane, bit 1 = POST MORTEM, bit 2 = nieużywany (dawny czas czekania; ładunek z tym bitem jest odrzucany), bit 3 = jest limit,
//! bit 4 = obraz zamiast tekstu programu, bit 5 = jest tryb konsoli), potem pola, każde jako
//! `u32 długość + bajty UTF-8` (obraz: bajty): program (albo obraz, [`Image::to_bytes`]), dane (tylko gdy bit 0), klucze (tekst jak `klucze=`
//! w `sako.ini`, może być pusty), bęben (tekst jak `-b`, pusty = brak), potem taśmy
//! (pole tekstowe: wiersze `S:N:PLIK` albo `S:PLIK` jak w `-t`, czyli z numerem ostatniej szpuli kompletu;
//! pusty = brak), potem limit (tylko gdy bit 3; tekst jak `--limit`, np. `S:2,K:20k,C:5`), na końcu
//! tryb konsoli (tylko gdy bit 5; tekst jak `--konsola`, np. `kW6`). Pliki z 1.0.0 nie mają bitu 5
//! i działają w trybie domyślnym. Bęben i taśmy to więc ustawienia
//! domyślne (rozmiar i ścieżki plików), nie zawartość plików.

use std::io::{Read, Seek, SeekFrom};

pub const MAGIC: &[u8; 8] = b"SAKOEXE1";
pub const VERSION: u32 = 1;
/// Wersja 2: ładunek z obrazem kodu maszynowego (`sako -z -k`).
pub const MAGIC2: &[u8; 8] = b"SAKOEXE2";
pub const VERSION2: u32 = 2;
pub const FOOTER_LEN: usize = 24;

/// Zawartość osadzona w pliku.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Payload {
    /// Tekst programu (wersja 1); pusty, gdy jest `image`.
    pub program: String,
    /// Obraz ZAM-41 jako bajty (wersja 2), zob. [`sako::compile::Image::to_bytes`].
    pub image: Option<Vec<u8>>,
    pub data: Option<String>,
    pub keys: String,
    pub drum: String,
    /// Taśmy jako teksty `S:N:PLIK` / `S:PLIK` (jak `-t`; `N` = największy numer szpuli, szpule 0..=N).
    pub tapes: Vec<String>,
    pub postmortem: bool,
    /// Limit (tekst jak `--limit`; bez gołej liczby); `None` = domyślny.
    pub limit: Option<String>,
    /// Tryb konsoli (tekst jak `--konsola`); `None` = domyślny. Argumenty pliku są ignorowane,
    /// więc tryb musi siedzieć w ładunku.
    pub console: Option<String>,
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

impl Payload {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = vec![
            u8::from(self.data.is_some())
                | u8::from(self.postmortem) << 1
                | u8::from(self.limit.is_some()) << 3
                | u8::from(self.image.is_some()) << 4
                | u8::from(self.console.is_some()) << 5,
        ];
        match &self.image {
            Some(img) => {
                out.extend_from_slice(&(img.len() as u32).to_le_bytes());
                out.extend_from_slice(img);
            }
            None => put_str(&mut out, &self.program),
        }
        if let Some(d) = &self.data {
            put_str(&mut out, d);
        }
        put_str(&mut out, &self.keys);
        put_str(&mut out, &self.drum);
        put_str(&mut out, &self.tapes.join("\n"));
        if let Some(n) = &self.limit {
            put_str(&mut out, n);
        }
        if let Some(c) = &self.console {
            put_str(&mut out, c);
        }
        out
    }

    pub fn decode(b: &[u8]) -> Result<Payload, String> {
        let bad = || "uszkodzony ładunek".to_string();
        let flags = *b.first().ok_or_else(bad)?;
        let mut pos = 1usize;
        let mut bytes = || -> Result<Vec<u8>, String> {
            let len_end = pos
                .checked_add(4)
                .filter(|&e| e <= b.len())
                .ok_or_else(bad)?;
            let n = u32::from_le_bytes(b[pos..len_end].try_into().unwrap()) as usize;
            let end = len_end
                .checked_add(n)
                .filter(|&e| e <= b.len())
                .ok_or_else(bad)?;
            pos = end;
            Ok(b[len_end..end].to_vec())
        };
        let text = |v: Vec<u8>| String::from_utf8(v).map_err(|_| bad());
        let (program, image) = if flags & 16 != 0 {
            (String::new(), Some(bytes()?))
        } else {
            (text(bytes()?)?, None)
        };
        let data = if flags & 1 != 0 {
            Some(text(bytes()?)?)
        } else {
            None
        };
        let keys = text(bytes()?)?;
        let drum = text(bytes()?)?;
        let tapes: Vec<String> = text(bytes()?)?.lines().map(str::to_string).collect();
        if flags & 4 != 0 {
            return Err(bad());
        }
        let limit = if flags & 8 != 0 {
            Some(text(bytes()?)?)
        } else {
            None
        };
        let console = if flags & 32 != 0 {
            Some(text(bytes()?)?)
        } else {
            None
        };
        if pos != b.len() {
            return Err(bad());
        }
        Ok(Payload {
            program,
            image,
            data,
            keys,
            drum,
            tapes,
            postmortem: flags & 2 != 0,
            limit,
            console,
        })
    }
}

/// Ładunek ze stopką, do dopisania na końcu czystej binarki.
pub fn encode_trailer(p: &Payload) -> Vec<u8> {
    let body = p.encode();
    let (version, magic) = if p.image.is_some() {
        (VERSION2, MAGIC2)
    } else {
        (VERSION, MAGIC)
    };
    let mut out = body.clone();
    out.extend_from_slice(&(body.len() as u64).to_le_bytes());
    out.extend_from_slice(&crc32(&body).to_le_bytes());
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(magic);
    out
}

/// Szuka ładunku na końcu strumienia. `Ok(None)` = brak znacznika (zwykłe `sako`);
/// `Ok(Some((n, p)))` = ładunek, a czysta binarka to pierwsze `n` bajtów;
/// `Err` = znacznik jest, ale stopka lub ładunek są uszkodzone.
pub fn locate<R: Read + Seek>(r: &mut R) -> Result<Option<(u64, Payload)>, String> {
    let io = |e: std::io::Error| e.to_string();
    let total = r.seek(SeekFrom::End(0)).map_err(io)?;
    if total < FOOTER_LEN as u64 {
        return Ok(None);
    }
    r.seek(SeekFrom::Start(total - FOOTER_LEN as u64))
        .map_err(io)?;
    let mut f = [0u8; FOOTER_LEN];
    r.read_exact(&mut f).map_err(io)?;
    if &f[16..] != MAGIC && &f[16..] != MAGIC2 {
        // Znacznik w ostatnich bajtach, ale nie na samym końcu: plik ucięty lub z dopisanymi
        // bajtami, czyli uszkodzony plik wykonywalny, a nie zwykłe `sako`.
        let tail = total.min(FOOTER_LEN as u64 + 64);
        r.seek(SeekFrom::Start(total - tail)).map_err(io)?;
        let mut t = vec![0u8; tail as usize];
        r.read_exact(&mut t).map_err(io)?;
        if t.windows(6).any(|w| w == &MAGIC[..6]) {
            return Err(
                "uszkodzony plik wykonywalny: stopka ładunku nie jest na końcu pliku".into(),
            );
        }
        return Ok(None);
    }
    let len = u64::from_le_bytes(f[..8].try_into().unwrap());
    let crc = u32::from_le_bytes(f[8..12].try_into().unwrap());
    let ver = u32::from_le_bytes(f[12..16].try_into().unwrap());
    let version_ok =
        (ver == VERSION && &f[16..] == MAGIC) || (ver == VERSION2 && &f[16..] == MAGIC2);
    if !version_ok {
        return Err(format!("nieobsługiwana wersja formatu ładunku: {ver}"));
    }
    let clean = (total - FOOTER_LEN as u64)
        .checked_sub(len)
        .ok_or("uszkodzona stopka: długość ładunku większa od pliku")?;
    r.seek(SeekFrom::Start(clean)).map_err(io)?;
    let mut body = vec![0u8; len as usize];
    r.read_exact(&mut body).map_err(io)?;
    if crc32(&body) != crc {
        return Err("uszkodzony ładunek: zła suma kontrolna".into());
    }
    let p = Payload::decode(&body)?;
    // Znacznik i rodzaj ładunku muszą być zgodne (`SAKOEXE2` niesie obraz, `SAKOEXE1` tekst).
    if p.image.is_some() != (ver == VERSION2) {
        return Err("uszkodzony ładunek: rodzaj niezgodny ze znacznikiem wersji".into());
    }
    Ok(Some((clean, p)))
}

/// Ładunek osadzony we własnym pliku wykonywalnym (`None` = zwykłe `sako`).
pub fn own_payload() -> Result<Option<Payload>, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut f = std::fs::File::open(&exe).map_err(|e| format!("{}: {e}", exe.display()))?;
    Ok(locate(&mut f)?.map(|(_, p)| p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn sample() -> Payload {
        Payload {
            program: "PROBLEM : T\nSTOP\n".into(),
            image: None,
            data: Some("1 2 3\n".into()),
            keys: "1,5".into(),
            drum: "2k:b.bin".into(),
            tapes: vec!["A:3:a.bin".into(), "3:t.bin".into()],
            postmortem: true,
            limit: Some("S:2,K:20k,C:3".into()),
            console: Some("kW6".into()),
        }
    }

    /// Ładunek z 1.0.0 (bez bitu 5 i pola trybu konsoli) wczytuje się w trybie domyślnym.
    #[test]
    fn payload_without_console_field_is_default() {
        // flagi 0, program „AB”, klucze, bęben i taśmy puste (układ z 1.0.0).
        let old = [
            0u8, 2, 0, 0, 0, b'A', b'B', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let p = Payload::decode(&old).unwrap();
        assert_eq!((p.program.as_str(), p.console), ("AB", None));
        // Z polem trybu: bit 5 i dopisany tekst.
        let with = Payload {
            console: Some("KW6".into()),
            ..Payload::default()
        };
        let b = with.encode();
        assert_eq!(b[0], 32);
        assert_eq!(Payload::decode(&b).unwrap(), with);
        // Obcięte pole trybu to uszkodzenie.
        assert!(Payload::decode(&b[..b.len() - 1]).is_err());
    }

    #[test]
    fn crc32_known_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn payload_roundtrip() {
        let p = sample();
        assert_eq!(Payload::decode(&p.encode()).unwrap(), p);
        let q = Payload {
            program: "ż".into(),
            ..Payload::default()
        };
        assert_eq!(Payload::decode(&q.encode()).unwrap(), q);
    }

    #[test]
    fn locate_finds_trailer() {
        let mut file = b"BINARKA".to_vec();
        file.extend(encode_trailer(&sample()));
        let (clean, p) = locate(&mut Cursor::new(&file)).unwrap().unwrap();
        assert_eq!((clean, p), (7, sample()));
    }

    /// `SAKOEXE2`: obraz zamiast tekstu programu; znacznik i rodzaj ładunku muszą być zgodne.
    #[test]
    fn image_payload_has_its_own_marker() {
        let p = Payload {
            image: Some(vec![0, 1, 2, 255]),
            ..sample()
        };
        let p = Payload {
            program: String::new(),
            ..p
        };
        assert_eq!(Payload::decode(&p.encode()).unwrap(), p);
        let mut file = b"BIN".to_vec();
        file.extend(encode_trailer(&p));
        assert_eq!(&file[file.len() - 8..], b"SAKOEXE2");
        let (clean, q) = locate(&mut Cursor::new(&file)).unwrap().unwrap();
        assert_eq!(clean, 3);
        assert_eq!(q, p);
        // Znacznik wersji 1 przy ładunku z obrazem (i odwrotnie) to uszkodzenie.
        let n = file.len();
        let mut f = file.clone();
        f[n - 8..].copy_from_slice(MAGIC);
        f[n - 12..n - 8].copy_from_slice(&VERSION.to_le_bytes());
        assert!(locate(&mut Cursor::new(f)).is_err());
        let mut f = b"BIN".to_vec();
        f.extend(encode_trailer(&sample()));
        let n = f.len();
        f[n - 8..].copy_from_slice(MAGIC2);
        f[n - 12..n - 8].copy_from_slice(&VERSION2.to_le_bytes());
        assert!(locate(&mut Cursor::new(f)).is_err());
    }

    #[test]
    fn locate_without_trailer_or_too_short() {
        assert_eq!(locate(&mut Cursor::new(b"abc".to_vec())).unwrap(), None);
        assert_eq!(locate(&mut Cursor::new(vec![0u8; 100])).unwrap(), None);
    }

    #[test]
    fn locate_rejects_damage() {
        let mut ok = b"BIN".to_vec();
        ok.extend(encode_trailer(&sample()));
        // zła suma kontrolna (zmieniony bajt ładunku)
        let mut f = ok.clone();
        f[5] ^= 0xFF;
        assert!(locate(&mut Cursor::new(f)).is_err());
        // długość większa od pliku
        let mut f = ok.clone();
        let n = f.len();
        f[n - 24..n - 16].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(locate(&mut Cursor::new(f)).is_err());
        // obcięty plik: sama stopka bez ładunku
        let f = ok[ok.len() - FOOTER_LEN..].to_vec();
        assert!(locate(&mut Cursor::new(f)).is_err());
        // dopisany bajt albo ucięty koniec: znacznik nie na końcu = uszkodzony plik, nie zwykłe `sako`
        let mut f = ok.clone();
        f.push(b'\n');
        assert!(locate(&mut Cursor::new(f)).is_err());
        let mut f = ok.clone();
        f.pop();
        assert!(locate(&mut Cursor::new(f)).is_err());
        // inna wersja
        let mut f = ok.clone();
        let n = f.len();
        f[n - 12..n - 8].copy_from_slice(&9u32.to_le_bytes());
        assert!(locate(&mut Cursor::new(f)).is_err());
        // ładunek z poprawnym CRC, ale zepsutą strukturą
        assert!(Payload::decode(&[1, 5, 0, 0, 0, b'a']).is_err());
        // liczba taśm większa niż pola
        assert!(
            Payload::decode(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0])
                .is_err()
        );
        assert!(Payload::decode(&[]).is_err());
    }
}
