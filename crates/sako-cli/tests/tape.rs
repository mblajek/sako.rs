//! Test end-to-end opcji `-t S:PLIK` (docs/interpreter.md §4.5, docs/sako/09 §2).

use std::process::Command;

const SAKO: &str = env!("CARGO_BIN_EXE_sako");

#[test]
fn tape_file_persists_between_runs() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tape-test");
    std::fs::create_dir_all(&dir).unwrap();
    let tape = dir.join("tasma.bin");
    let _ = std::fs::remove_file(&tape);
    let write = dir.join("zapis.sako");
    std::fs::write(
        &write,
        "CALKOWITE : I\nBLOK (2) : A\nA(0)=11\nA(1)=22\nA(2)=33\n\
         OTWORZ 0 : DANE\nZAPISZ 0, I : A\nZAMKNIJ (Z) 0\nKONIEC\n",
    )
    .unwrap();
    let read = dir.join("odczyt.sako");
    std::fs::write(
        &read,
        "CALKOWITE : S\nBLOK (2) : A\nZNAJDZ A : DANE\nPOBIERZ A : A\nS = A(1)\nDRUKUJ (3) S\nLINIA\nKONIEC\n"
            .replace("ZNAJDZ A", "ZNAJDZ 0")
            .replace("POBIERZ A", "POBIERZ 0"),
    )
    .unwrap();
    let spec = format!("A:{}", tape.display());
    let st = Command::new(SAKO)
        .args(["-t", &spec])
        .arg(&write)
        .status()
        .unwrap();
    assert!(st.success());
    assert!(tape.exists());
    let o = Command::new(SAKO)
        .args(["-t", &spec])
        .arg(&read)
        .output()
        .unwrap();
    assert!(o.status.success(), "{o:?}");
    assert_eq!(String::from_utf8(o.stdout).unwrap().trim(), "22");
}

#[test]
fn tape_set_of_reels_zmien_cycle() {
    // `-t A:2:PLIK`: szpule 0, 1, 2 w plik.0.xxx … plik.2.xxx (analogia do BLOK(N)).
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tape-set-test");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let base = dir.join("kat.d").join("plik_a.xxx");
    std::fs::create_dir_all(base.parent().unwrap()).unwrap();
    let reel = |i: usize| base.with_file_name(format!("plik_a.{i}.xxx"));
    let write = dir.join("zapis.sako");
    std::fs::write(
        &write,
        "CALKOWITE : I\nBLOK (0) : A\nA(0)=11\nOTWORZ 0 : S0\nZAPISZ 0 : A\nZAMKNIJ (Z) 0\n\
         ZMIEN 0\nA(0)=22\nOTWORZ 0 : S1\nZAPISZ 0 : A\nZAMKNIJ (Z) 0\nKONIEC\n",
    )
    .unwrap();
    let spec = format!("A:2:{}", base.display());
    let o = Command::new(SAKO)
        .args(["-t", &spec])
        .arg(&write)
        .output()
        .unwrap();
    assert!(o.status.success(), "{o:?}");
    assert!(String::from_utf8_lossy(&o.stderr).contains("ZMIEN SZPULE NA 1 - 00"));
    // Szpule zakładane dynamicznie: szpula 2 nie była założona, więc nie powstała.
    for i in 0..2 {
        assert!(reel(i).exists(), "brak szpuli {i}");
    }
    assert!(!reel(2).exists());
    assert!(!base.exists());
    assert!(std::fs::metadata(reel(0)).unwrap().len() > 4);
    assert!(std::fs::metadata(reel(1)).unwrap().len() > 4);
    // Drugi przebieg: szpula 0 po starcie, ZMIEN -> 1; czyta z obu.
    let read = dir.join("odczyt.sako");
    std::fs::write(
        &read,
        "CALKOWITE : S,T\nBLOK (0) : A\nZNAJDZ 0 : S0\nPOBIERZ 0 : A\nS = A(0)\n\
         ZMIEN 0\nZNAJDZ 0 : S1\nPOBIERZ 0 : A\nT = A(0)\nDRUKUJ (3) S,T\nLINIA\nKONIEC\n",
    )
    .unwrap();
    let o = Command::new(SAKO)
        .args(["-t", &spec])
        .arg(&read)
        .output()
        .unwrap();
    assert!(o.status.success(), "{o:?}");
    let out = String::from_utf8(o.stdout).unwrap();
    assert!(out.contains("11") && out.contains("22"), "{out}");
}

#[test]
fn bad_reel_count_is_usage_error() {
    for spec in ["A:100:x", "A:abc:x", "A:-1:x"] {
        let o = Command::new(SAKO)
            .args(["-t", spec, "p.sako"])
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(2), "{spec}");
        assert!(!o.stderr.is_empty());
    }
}

/// Kilka taśm po przecinku w jednej opcji `-t`.
#[test]
fn tapes_comma_separated_in_one_option() {
    let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tape-comma");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("p.sako");
    std::fs::write(&p, "KONIEC\n").unwrap();
    let bad = Command::new(SAKO)
        .args(["-t", "A:x.bin,Z:y.bin"])
        .arg(&p)
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));
    let ok = Command::new(SAKO)
        .current_dir(&d)
        .args(["-t", "A:a.bin,B:1:b.bin", "p.sako"])
        .output()
        .unwrap();
    assert!(ok.status.success(), "{ok:?}");
}
