//! Blokady plików bębna i szpul (docs/interpreter.md §4.5): kilka procesów używa tych samych plików.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

const SAKO: &str = env!("CARGO_BIN_EXE_sako");

fn dir(name: &str) -> PathBuf {
    let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/lock-test")
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Plik blokady `PLIK.lock` obok pliku danych.
fn open(p: &std::path::Path) -> File {
    let p = PathBuf::from(format!("{}.lock", p.display()));
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(p)
        .unwrap()
}

fn is_free(p: &std::path::Path) -> bool {
    let f = open(p);
    match f.try_lock() {
        Ok(()) => {
            f.unlock().unwrap();
            true
        }
        Err(TryLockError::WouldBlock) => false,
        Err(TryLockError::Error(e)) => panic!("{e}"),
    }
}

#[test]
fn drum_busy_with_zero_wait_fails_then_succeeds() {
    let d = dir("drum_busy");
    let (drum, prog) = (d.join("beben.bin"), d.join("p.sako"));
    std::fs::write(&prog, "KONIEC\n").unwrap();
    let spec = format!("8:{}", drum.display());
    let held = open(&drum);
    held.lock().unwrap();
    let o = Command::new(SAKO)
        .args(["--limit", "C:0", "-b", &spec])
        .arg(&prog)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2), "{o:?}");
    assert!(String::from_utf8_lossy(&o.stderr).contains("plik zajęty"));
    held.unlock().unwrap();
    let o = Command::new(SAKO)
        .args(["--limit", "C:0", "-b", &spec])
        .arg(&prog)
        .output()
        .unwrap();
    assert!(o.status.success(), "{o:?}");
    // Bęben niezmieniony: plik danych nie powstaje, plik blokady zostaje.
    assert!(!drum.exists() && d.join("beben.bin.lock").exists());
}

#[test]
fn default_wait_blocks_until_released() {
    let d = dir("drum_wait");
    let (drum, prog) = (d.join("beben.bin"), d.join("p.sako"));
    std::fs::write(&prog, "KONIEC\n").unwrap();
    let held = open(&drum);
    held.lock().unwrap();
    let child = Command::new(SAKO)
        .args(["-b", &format!("4:{}", drum.display())])
        .arg(&prog)
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(300));
    held.unlock().unwrap();
    let o = child.wait_with_output().unwrap();
    assert!(o.status.success(), "{o:?}");
}

#[test]
fn timeout_wait_gives_up_and_ini_key_works() {
    let d = dir("timeout");
    let (drum, prog, ini) = (d.join("b.bin"), d.join("p.sako"), d.join("m.ini"));
    std::fs::write(&prog, "KONIEC\n").unwrap();
    std::fs::write(&ini, "limit = C:200m\n").unwrap();
    let held = open(&drum);
    held.lock().unwrap();
    let t = std::time::Instant::now();
    let o = Command::new(SAKO)
        .arg("-m")
        .arg(&ini)
        .args(["-b", &format!("4:{}", drum.display())])
        .arg(&prog)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2), "{o:?}");
    assert!(t.elapsed() >= Duration::from_millis(200));
}

#[test]
fn tape_reels_are_locked_dynamically() {
    let d = dir("tape_dyn");
    let base = d.join("t.bin");
    let reel = |i: usize| d.join(format!("t.{i}.bin"));
    let prog = d.join("p.sako");
    std::fs::write(
        &prog,
        "CALKOWITE : N\nBLOK (0) : A\nOTWORZ 0 : AAAA\nZAMKNIJ (S) 0\nZMIEN 0\nCZYTAJ N\n\
         OTWORZ 0 : BBBB\nZAMKNIJ (S) 0\nKONIEC\n",
    )
    .unwrap();
    let mut child = Command::new(SAKO)
        .args(["-t", &format!("A:1:{}", base.display())])
        .arg(&prog)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Komunikat ZMIEN idzie na stderr (konsola operatora) przed CZYTAJ; potem program czeka na dane.
    let mut stdout = BufReader::new(child.stderr.take().unwrap());
    let mut line = String::new();
    stdout.read_line(&mut line).unwrap();
    assert!(line.contains("ZMIEN SZPULE NA 1"), "{line}");
    assert!(is_free(&reel(0)), "szpula 0 powinna być zwolniona");
    assert!(!is_free(&reel(1)), "szpula 1 powinna być zajęta");
    let before = std::fs::read(reel(0)).unwrap();
    assert!(before.len() > 4, "szpula 0 zapisana przy zdjęciu");
    child.stdin.take().unwrap().write_all(b"7\n").unwrap();
    let st = child.wait().unwrap();
    assert!(st.success());
    assert!(is_free(&reel(0)) && is_free(&reel(1)));
    assert!(!d.join("t.0.bin.tmp").exists());
    assert!(std::fs::read(reel(1)).unwrap().len() > 4);
    assert_eq!(std::fs::read(reel(0)).unwrap(), before);
}

#[test]
fn zmien_into_busy_reel_is_runtime_error() {
    let d = dir("zmien_busy");
    let base = d.join("t.bin");
    let prog = d.join("p.sako");
    std::fs::write(&prog, "ZMIEN 0\nKONIEC\n").unwrap();
    let held = open(&d.join("t.1.bin"));
    held.lock().unwrap();
    let o = Command::new(SAKO)
        .args(["--limit", "C:0", "-t", &format!("A:1:{}", base.display())])
        .arg(&prog)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    assert!(String::from_utf8_lossy(&o.stderr).contains("plik zajęty"));
    // szpula 0 została zwolniona przy zdjęciu, nic nie trzyma blokad po zakończeniu
    assert!(is_free(&d.join("t.0.bin")));
}

#[test]
fn bundle_embeds_wait_default() {
    let d = dir("bundle_wait");
    let (drum, prog, exe) = (d.join("b.bin"), d.join("p.sako"), d.join("prog"));
    std::fs::write(&prog, "KONIEC\n").unwrap();
    let spec = format!("4:{}", drum.display());
    assert!(Command::new(SAKO)
        .arg("-z")
        .arg(&exe)
        .args(["--limit", "C:0", "-b", &spec])
        .arg(&prog)
        .status()
        .unwrap()
        .success());
    let held = open(&drum);
    held.lock().unwrap();
    let o = Command::new(&exe).output().unwrap();
    assert_eq!(o.status.code(), Some(2), "{o:?}");
    assert!(String::from_utf8_lossy(&o.stderr).contains("plik zajęty"));
}

#[test]
fn unchanged_reel_is_not_written() {
    let d = dir("readonly");
    let (base, prog) = (d.join("t.bin"), d.join("p.sako"));
    std::fs::write(&prog, "KONIEC\n").unwrap();
    let o = Command::new(SAKO)
        .args(["-t", &format!("A:{}", base.display())])
        .arg(&prog)
        .output()
        .unwrap();
    assert!(o.status.success(), "{o:?}");
    assert!(!base.exists(), "szpula nie zmieniona, więc bez zapisu");
}
