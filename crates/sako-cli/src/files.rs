//! Pliki bębna i szpul z blokadami wyłącznymi (docs/interpreter.md §4.5): kilka procesów
//! (np. CGI) może używać tych samych plików. Blokada trwa, dopóki plik jest założony;
//! blokada leży na osobnym pliku `PLIK.lock`, a dane zapisuje się atomowo (plik tymczasowy + `rename`).

use sako::interp::{ReelStore, Tape, TapeBlock};
use std::fs::{File, OpenOptions, TryLockError};
use std::io::Write;
use std::time::{Duration, Instant};

/// Jak długo czekać na zwolnienie pliku przez inny proces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wait {
    /// Bez limitu (domyślnie).
    Forever,
    /// Najwyżej tyle; `0` = bez czekania.
    Max(Duration),
}

/// `--czekaj S` / `czekaj=`: nieujemna liczba sekund (może być ułamkowa).
pub fn parse_wait(s: &str) -> Result<Wait, String> {
    s.trim()
        .parse::<f64>()
        .ok()
        .and_then(|v| Duration::try_from_secs_f64(v).ok())
        .map(Wait::Max)
        .ok_or_else(|| format!("zły czas czekania „{s}” (oczekiwano liczby sekund ≥ 0)"))
}

/// Tekst czasu czekania do ładunku pliku wykonywalnego (`None` = bez limitu).
pub fn wait_text(w: Wait) -> Option<String> {
    match w {
        Wait::Forever => None,
        Wait::Max(d) => Some(d.as_secs_f64().to_string()),
    }
}

const POLL: Duration = Duration::from_millis(50);

/// Zakłada blokadę wyłączną; przy przekroczeniu czasu błąd „plik zajęty: …”.
fn acquire(file: &File, path: &str, wait: Wait) -> Result<(), String> {
    let busy = || format!("plik zajęty: {path}");
    let io = |e: std::io::Error| format!("{path}: {e}");
    let Wait::Max(limit) = wait else {
        return file.lock().map_err(io);
    };
    let start = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(()),
            Err(TryLockError::Error(e)) => return Err(io(e)),
            Err(TryLockError::WouldBlock) => {
                let left = limit.saturating_sub(start.elapsed());
                if left.is_zero() {
                    return Err(busy());
                }
                std::thread::sleep(left.min(POLL));
            }
        }
    }
}

/// Blokada pliku danych: wyłączna blokada pliku `PLIK.lock` obok niego (tworzonego, jeśli go nie
/// ma; zostaje po zakończeniu). Plik danych jest podmieniany przez `rename`, więc blokować
/// go samego nie można (blokada zostałaby na starym i-węźle). Trzymana przez cały dostęp.
pub struct Locked {
    lock: File,
    path: String,
}

/// Blokuje `PLIK.lock` i wczytuje `PLIK` (brak pliku = pusty).
pub fn open_locked(path: &str, wait: Wait) -> Result<(Locked, Vec<u8>), String> {
    let lock_path = format!("{path}.lock");
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|e| format!("{lock_path}: {e}"))?;
    acquire(&lock, path, wait)?;
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(format!("{path}: {e}")),
    };
    Ok((
        Locked {
            lock,
            path: path.to_string(),
        },
        bytes,
    ))
}

impl Locked {
    /// Zapis atomowy: plik tymczasowy `PLIK.tmp`, `sync_all`, `rename` na `PLIK`, potem
    /// zwolnienie blokady. Przerwany zapis zostawia poprzednią zawartość.
    pub fn write_unlock(self, bytes: &[u8]) -> Result<(), String> {
        let path = &self.path;
        let tmp = format!("{path}.tmp");
        let io = |e: std::io::Error| format!("{path}: {e}");
        let res = (|| {
            let mut f = File::create(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
            drop(f);
            std::fs::rename(&tmp, path)
        })()
        .map_err(io);
        if res.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        let _ = self.lock.unlock();
        res
    }

    /// Zwolnienie bez zapisu (plik nie był zmieniany).
    pub fn unlock(self) {
        let _ = self.lock.unlock();
    }
}

/// Szpula założona na stacji: blokada i stan wczytany z pliku (do wykrycia zmiany).
struct Mounted {
    lock: Locked,
    orig: Vec<TapeBlock>,
}

/// Komplety szpul w plikach: blokowana jest tylko szpula założona na stacji; zapis tylko
/// szpul zmienionych w trakcie działania.
pub struct FileReelStore {
    kits: Vec<Option<crate::TapeSpec>>,
    held: Vec<Option<Mounted>>,
    wait: Wait,
    pause: crate::Pause,
}

impl FileReelStore {
    pub fn new(specs: &[crate::TapeSpec], wait: Wait, pause: crate::Pause) -> Self {
        let mut kits = vec![None; 8];
        for s in specs {
            kits[s.station] = Some(s.clone());
        }
        FileReelStore {
            kits,
            held: (0..8).map(|_| None).collect(),
            wait,
            pause,
        }
    }
}

impl ReelStore for FileReelStore {
    fn reel_count(&self, station: usize) -> usize {
        self.kits
            .get(station)
            .and_then(Option::as_ref)
            .map_or(0, crate::TapeSpec::reel_count)
    }

    // Nieistniejący lub pusty plik = pusta szpula [§4.5].
    fn mount(&mut self, station: usize, index: usize) -> Result<Tape, String> {
        let path = self.kits[station]
            .as_ref()
            .ok_or("stacja bez kompletu")?
            .reel_path(index);
        // Oczekiwanie na blokadę nie liczy się do limitu czasu programu.
        let started = Instant::now();
        let locked = open_locked(&path, self.wait);
        self.pause.set(self.pause.get() + started.elapsed());
        let (lock, bytes) = locked?;
        let tape = Tape::from_bytes(&bytes).map_err(|m| format!("{path}: {m}"))?;
        self.held[station] = Some(Mounted {
            lock,
            orig: tape.blocks.clone(),
        });
        Ok(tape)
    }

    fn unmount(&mut self, station: usize, index: usize, tape: &Tape) -> Result<(), String> {
        let path = self.kits[station]
            .as_ref()
            .ok_or("stacja bez kompletu")?
            .reel_path(index);
        let m = self.held[station]
            .take()
            .ok_or_else(|| format!("{path}: szpula nie jest założona"))?;
        if m.orig == tape.blocks {
            m.lock.unlock();
            return Ok(());
        }
        m.lock.write_unlock(&tape.to_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wait_parsing() {
        assert_eq!(parse_wait("0"), Ok(Wait::Max(Duration::ZERO)));
        assert_eq!(
            parse_wait("2.5"),
            Ok(Wait::Max(Duration::from_millis(2500)))
        );
        assert!(parse_wait("-1").is_err() && parse_wait("x").is_err() && parse_wait("").is_err());
        assert_eq!(wait_text(Wait::Forever), None);
        assert_eq!(
            parse_wait(&wait_text(parse_wait("3").unwrap()).unwrap()),
            Ok(Wait::Max(Duration::from_secs(3)))
        );
    }
}
