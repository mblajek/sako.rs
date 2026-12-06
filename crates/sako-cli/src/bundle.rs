//! Samodzielny plik wykonywalny z osadzonym programem (docs/interpreter.md §8.3, M6).
//!
//! Układ pliku: `[binarka sako][ładunek][stopka]`. Bez zależności zewnętrznych.
//!
//! Stopka (24 bajty, liczby little-endian):
//! `długość ładunku: u64 | CRC32 ładunku: u32 | wersja formatu: u32 | "SAKOEXE1"`.
//!
//! Ładunek (wersja 1):
//! `flagi: u8` (bit 0 = są dane, bit 1 = POST MORTEM, bit 2 = jest czas czekania, bit 3 = jest limit), potem pola, każde jako
//! `u32 długość + bajty UTF-8`: program, dane (tylko gdy bit 0), klucze (tekst jak `klucze=`
//! w `sako.ini`, może być pusty), bęben (tekst jak `-b`, pusty = brak), potem taśmy
//! (pole tekstowe: wiersze `S:N:PLIK` albo `S:PLIK` jak w `-t`, czyli z numerem ostatniej szpuli kompletu;
//! pusty = brak), potem czas czekania (tylko gdy bit 2; tekst jak `--czekaj`) i limit (tylko gdy bit 3; tekst jak `--limit`, np. `S:2,K:20k`; stary tekst liczbowy = kroki). Bęben i taśmy to więc ustawienia
//! domyślne (rozmiar i ścieżki plików), nie zawartość plików.

use std::io::{Read, Seek, SeekFrom};

pub const MAGIC: &[u8; 8] = b"SAKOEXE1";
pub const VERSION: u32 = 1;
pub const FOOTER_LEN: usize = 24;

/// Zawartość osadzona w pliku.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Payload {
    pub program: String,
    pub data: Option<String>,
    pub keys: String,
    pub drum: String,
    /// Taśmy jako teksty `S:N:PLIK` / `S:PLIK` (jak `-t`; `N` = największy numer szpuli, szpule 0..=N).
    pub tapes: Vec<String>,
    pub postmortem: bool,
    /// Domyślny czas czekania na zajęte pliki w sekundach (tekst jak `--czekaj`); `None` = bez limitu.
    pub wait: Option<String>,
    /// Limit (tekst jak `--limit`; goła liczba = kroki, `0` = bez limitu); `None` = domyślny.
    pub limit: Option<String>,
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
                | u8::from(self.wait.is_some()) << 2
                | u8::from(self.limit.is_some()) << 3,
        ];
        put_str(&mut out, &self.program);
        if let Some(d) = &self.data {
            put_str(&mut out, d);
        }
        put_str(&mut out, &self.keys);
        put_str(&mut out, &self.drum);
        put_str(&mut out, &self.tapes.join("\n"));
        if let Some(w) = &self.wait {
            put_str(&mut out, w);
        }
        if let Some(n) = &self.limit {
            put_str(&mut out, n);
        }
        out
    }

    pub fn decode(b: &[u8]) -> Result<Payload, String> {
        let bad = || "uszkodzony ładunek".to_string();
        let flags = *b.first().ok_or_else(bad)?;
        let mut pos = 1usize;
        let mut field = || -> Result<String, String> {
            let len_end = pos
                .checked_add(4)
                .filter(|&e| e <= b.len())
                .ok_or_else(bad)?;
            let n = u32::from_le_bytes(b[pos..len_end].try_into().unwrap()) as usize;
            let end = len_end
                .checked_add(n)
                .filter(|&e| e <= b.len())
                .ok_or_else(bad)?;
            let s = std::str::from_utf8(&b[len_end..end]).map_err(|_| bad())?;
            pos = end;
            Ok(s.to_string())
        };
        let program = field()?;
        let data = if flags & 1 != 0 { Some(field()?) } else { None };
        let keys = field()?;
        let drum = field()?;
        let tapes: Vec<String> = field()?.lines().map(str::to_string).collect();
        let wait = if flags & 4 != 0 { Some(field()?) } else { None };
        let limit = if flags & 8 != 0 { Some(field()?) } else { None };
        if pos != b.len() {
            return Err(bad());
        }
        Ok(Payload {
            program,
            data,
            keys,
            drum,
            tapes,
            postmortem: flags & 2 != 0,
            wait,
            limit,
        })
    }
}

/// Ładunek ze stopką, do dopisania na końcu czystej binarki.
pub fn encode_trailer(p: &Payload) -> Vec<u8> {
    let body = p.encode();
    let mut out = body.clone();
    out.extend_from_slice(&(body.len() as u64).to_le_bytes());
    out.extend_from_slice(&crc32(&body).to_le_bytes());
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(MAGIC);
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
    if &f[16..] != MAGIC {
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
    if ver != VERSION {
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
    Ok(Some((clean, Payload::decode(&body)?)))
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
            data: Some("1 2 3\n".into()),
            keys: "1,5".into(),
            drum: "2k:b.bin".into(),
            tapes: vec!["A:3:a.bin".into(), "3:t.bin".into()],
            postmortem: true,
            wait: Some("2.5".into()),
            limit: Some("S:2,K:20k".into()),
        }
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
