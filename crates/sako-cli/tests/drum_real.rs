//! Opcja `-b R:M[:PLIK]`: rzeczywista pojemność bębna (obszar danych = M − system − kod).

use std::path::{Path, PathBuf};
use std::process::Command;

const SAKO: &str = env!("CARGO_BIN_EXE_sako");
const SYSTEM: usize = 23_152;

fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/cli-test")
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn sako(args: &[&str]) -> (String, String, i32) {
    let o = Command::new(SAKO).args(args).output().unwrap();
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.code().unwrap(),
    )
}

fn prog(addr: usize) -> String {
    format!("CALKOWITE : I\nI = 7\nPISZ NA BEBEN OD {addr} : I\nDRUKUJ (3) : I\nLINIA\nKONIEC\n")
}

/// Słowa kodu programu `src` z bilansu błędu przy za małej pojemności.
fn code_words(d: &Path, src: &str) -> usize {
    let p = d.join("probe.sako");
    std::fs::write(&p, src).unwrap();
    let (_, err, code) = sako(&["-b", "R:1", p.to_str().unwrap()]);
    assert_eq!(code, 2, "{err}");
    let tail = err.split("kod ").nth(1).expect(&err);
    let n: String = tail
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == ' ')
        .collect();
    n.trim().replace(' ', "").parse().unwrap()
}

#[test]
fn syntax_variants_run() {
    let d = dir("dr_syntax");
    let p = d.join("p.sako");
    std::fs::write(&p, prog(0)).unwrap();
    for spec in ["R:64k", "R:2x32k", "R:3x64k", "R:196608"] {
        let (out, err, code) = sako(&["-b", spec, p.to_str().unwrap()]);
        assert_eq!((code, out.trim()), (0, "7"), "{spec}: {err}");
        let f = d.join("b.bin");
        let with_file = format!("{spec}:{}", f.display());
        let (_, err, code) = sako(&["-b", &with_file, p.to_str().unwrap()]);
        assert_eq!(code, 0, "{with_file}: {err}");
        assert_eq!(&std::fs::read(&f).unwrap()[..3], &[0, 0, 7]);
        std::fs::remove_file(&f).unwrap();
    }
}

#[test]
fn syntax_errors() {
    let d = dir("dr_bad");
    let p = d.join("p.sako");
    std::fs::write(&p, prog(0)).unwrap();
    for spec in ["R", "R:", "R:0", "R:x", "R:3x", "R:x64k", "R:3x64q"] {
        let (_, err, code) = sako(&["-b", spec, p.to_str().unwrap()]);
        assert_eq!(code, 2, "{spec}");
        assert!(err.contains("zła pojemność bębna"), "{spec}: {err}");
    }
}

#[test]
fn balance_boundary() {
    let d = dir("dr_edge");
    let m = 65_536;
    let code = code_words(&d, &prog(0));
    let data = m - SYSTEM - code;
    for (addr, ok) in [(data - 1, true), (data, false)] {
        let p = d.join("p.sako");
        std::fs::write(&p, prog(addr)).unwrap();
        assert_eq!(code_words(&d, &prog(addr)), code);
        let (_, err, c) = sako(&["-b", "R:64k", p.to_str().unwrap()]);
        assert_eq!(c == 0, ok, "addr {addr}: {err}");
        if !ok {
            assert_eq!(c, 1);
            assert!(
                err.contains(
                    "poza pojemnością 0..{data}"
                        .replace("{data}", &data.to_string())
                        .as_str()
                ),
                "{err}"
            );
        }
    }
    // Ten sam obszar co `-b N` z liczbą z bilansu.
    let p = d.join("p.sako");
    std::fs::write(&p, prog(data - 1)).unwrap();
    assert_eq!(sako(&["-b", &data.to_string(), p.to_str().unwrap()]).2, 0);
    std::fs::write(&p, prog(data)).unwrap();
    assert_eq!(sako(&["-b", &data.to_string(), p.to_str().unwrap()]).2, 1);
}

#[test]
fn too_small_reports_balance() {
    let d = dir("dr_small");
    let p = d.join("p.sako");
    std::fs::write(&p, prog(0)).unwrap();
    let code = code_words(&d, &prog(0));
    let (_, err, c) = sako(&["-b", "R:23152", p.to_str().unwrap()]);
    assert_eq!(c, 2);
    let n = |v: usize| {
        let s = v.to_string();
        if s.len() > 3 {
            format!("{} {}", &s[..s.len() - 3], &s[s.len() - 3..])
        } else {
            s
        }
    };
    assert!(
        err.contains(&format!(
            "bębny 23 152, system 23 152, kod {}, dane -{}",
            n(code),
            n(code)
        )),
        "{err}"
    );
}

#[test]
fn file_larger_than_data_is_error() {
    let d = dir("dr_file");
    let p = d.join("p.sako");
    std::fs::write(&p, prog(0)).unwrap();
    let code = code_words(&d, &prog(0));
    let m = SYSTEM + code + 10;
    let f = d.join("b.bin");
    std::fs::write(&f, vec![0u8; 33]).unwrap(); // 11 słów > 10
    let spec = format!("R:{m}:{}", f.display());
    let (_, err, c) = sako(&["-b", &spec, p.to_str().unwrap()]);
    assert_eq!(c, 2);
    assert!(
        err.contains("plik bębna ma 11 słów") && err.contains("dane 10"),
        "{err}"
    );
    std::fs::write(&f, vec![0u8; 30]).unwrap();
    assert_eq!(sako(&["-b", &spec, p.to_str().unwrap()]).2, 0);
}

#[test]
fn ini_and_cli_precedence() {
    let d = dir("dr_ini");
    let (p, ini, f) = (d.join("p.sako"), d.join("m.ini"), d.join("b.bin"));
    std::fs::write(&p, prog(0)).unwrap();
    std::fs::write(&ini, format!("beben = R:3x64k:{}\n", f.display())).unwrap();
    let (out, err, c) = sako(&["-m", ini.to_str().unwrap(), p.to_str().unwrap()]);
    assert_eq!((c, out.trim()), (0, "7"), "{err}");
    assert!(f.exists());
    // `-b` z wiersza poleceń zastępuje ini: R:1 daje błąd bilansu.
    let (_, err, c) = sako(&[
        "-m",
        ini.to_str().unwrap(),
        "-b",
        "R:1",
        p.to_str().unwrap(),
    ]);
    assert_eq!(c, 2, "{err}");
}

#[test]
fn bundle_and_interpret() {
    let d = dir("dr_bundle");
    let p = d.join("p.sako");
    let code = code_words(&d, &prog(0));
    let data = 65_536 - SYSTEM - code;
    for (flags, name) in [(&[][..], "k"), (&["--interpretuj"][..], "i")] {
        // Bez `-z`: `--interpretuj` liczy kod przez kompilator, bilans ten sam.
        for (addr, ok) in [(data - 1, true), (data, false)] {
            std::fs::write(&p, prog(addr)).unwrap();
            let mut a = flags.to_vec();
            a.extend(["-b", "R:64k", p.to_str().unwrap()]);
            assert_eq!(sako(&a).2 == 0, ok, "{name} {addr}");
            // Plik wykonywalny działa tak samo.
            let exe = d.join(format!("exe_{name}"));
            let mut z = flags.to_vec();
            z.extend([
                "-b",
                "R:64k",
                "-z",
                exe.to_str().unwrap(),
                p.to_str().unwrap(),
            ]);
            let (_, err, c) = sako(&z);
            assert_eq!(c, 0, "{err}");
            let o = Command::new(&exe).output().unwrap();
            assert_eq!(o.status.success(), ok, "{name} exe {addr}");
        }
    }
    // Za mała pojemność wychodzi już przy budowaniu.
    let exe = d.join("exe_small");
    let (_, err, c) = sako(&[
        "-b",
        "R:1",
        "-z",
        exe.to_str().unwrap(),
        p.to_str().unwrap(),
    ]);
    assert_eq!(c, 2);
    assert!(err.contains("bębny 1, system 23 152"), "{err}");
}
