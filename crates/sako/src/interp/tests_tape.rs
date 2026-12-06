//! Testy taśm magnetycznych i wstawek SAS (docs/sako/09 §2 i „Przypadki testowe” T7–T12;
//! docs/sako/13 §1, §7, §8).

use super::*;

fn prog(src: &str) -> &'static Program {
    Box::leak(Box::new(crate::parser::parse_program(src).unwrap()))
}

fn run_it(src: &str) -> (Interp<'static>, String) {
    let mut it = Interp::new(prog(src)).unwrap();
    let mut o = String::new();
    it.run(&mut StringInput::new(""), &mut o)
        .unwrap_or_else(|e| panic!("błąd: {e}\nwydruk: {o:?}"));
    (it, o)
}

fn err(src: &str) -> RunError {
    run_source(src, "").1.unwrap_err()
}

#[test]
fn t7_tape_cycle() {
    // 09 T7 [G 164, 170–171]: `ZAPISZ` daje bloki TM 1, 2, 3; `POBIERZ 0 : D,C` jest poprawne.
    let src = "CALKOWITE : I,K,L\nBLOK (100) : A,B\nBLOK (200+1) : C,D\n\
        B(0)=1.5\nA(100)=2.5\nD(201)=3.5\n\
        OTWORZ 0 : ROBO\nZAPISZ 0,I : B,A,D\nZAMKNIJ (Z) 0\nZNAJDZ 0 : ROBO\n\
        GDY CHR (0) = 0 : 1, INACZEJ NASTEPNY\nSTOP NASTEPNY\n\
        1) POBIERZ 0 : D,C\nK = BTM(0)\nL = CHR(0)\nKONIEC";
    let (it, _) = run_it(src);
    assert_eq!(it.int_var("I"), Some(1), "pierwsze dane = blok TM 1");
    // blok 1 (B, 202 słowa) i 2 (A, 202 słowa) trafiły do D (404), blok 3 (D) do C
    assert_eq!(it.int_var("K"), Some(4));
    assert_eq!(it.int_var("L"), Some(0));
    let t = it.tape(0);
    // MEP, 3 bloki danych, MEK, MKZ
    assert_eq!(t.blocks.len(), 6);
    assert!(matches!(&t.blocks[3], TapeBlock::Data(w) if w.len() == 404));
}

#[test]
fn t7_wrong_size_is_error() {
    // Po `POSUN 0 : 2` `POBIERZ 0 : D` jest błędne: 202 + 404 słów dla 404 [G 171].
    let src = "CALKOWITE : I\nBLOK (100) : A,B\nBLOK (200+1) : C,D\n\
        OTWORZ 0 : ROBO\nZAPISZ 0,I : B,A,D\nZAMKNIJ (Z) 0\nZNAJDZ 0 : ROBO\n\
        POSUN 0 : 2\nPOBIERZ 0 : D\nKONIEC";
    let e = err(src);
    assert_eq!(e.kind, ErrorKind::Program);
    assert!(e.message.contains("POBIERZ"), "{e}");
}

#[test]
fn t8_zapisz_splits_blocks() {
    // 09 T8 [G 164–165]: 3200 słów dzielone po 1024: 1024, 1024, 1024, 128.
    let src = "CALKOWITE : I,J\nBLOK (400-1,3) : A\nBLOK (199) : J,B\n\
        OTWORZ 0 : XXXX\nZAPISZ 0 : B,J\nZAPISZ 0,I : A\nKONIEC";
    let (it, _) = run_it(src);
    assert_eq!(it.int_var("I"), Some(3));
    let sizes: Vec<usize> = it
        .tape(0)
        .blocks
        .iter()
        .filter_map(|b| match b {
            TapeBlock::Data(w) => Some(w.len()),
            _ => None,
        })
        .collect();
    assert_eq!(sizes, [400, 200, 1024, 1024, 1024, 128]);
}

#[test]
fn t9_otworz_variants_and_chr() {
    // 09 T9 [G 162]: `OTWORZ TMA,ALA : NOWY` bez zbioru ALA: CHR = 1 (XZ), program liczy dalej.
    let src = "CALKOWITE : TMA,TMB,K,L\nTMA = 0\nTMB = 1\nOTWORZ TMA : WYNIKI\n\
        OTWORZ TMA,ALA : NOWY\nK = CHR(TMA)\nOTWORZ TMB, * : DAL1\nL = CHR(TMB)\n\
        OTWORZ TMA, WYNIKI : INNY, 2, 10\nKONIEC";
    let (it, _) = run_it(src);
    assert_eq!(it.int_var("K"), Some(1));
    assert_eq!(it.int_var("L"), Some(3), "brak MKZ");
    let codes: Vec<_> = it.soft_errors().iter().map(|e| e.code).collect();
    assert_eq!(codes, [HCode::Xz, HCode::Xc]);
    // `WYNI` zastąpione metryką `INNY` (sekcja 2, ważność 10); nazwa ma 4 znaczące znaki
    assert_eq!(
        it.tape(0).blocks[0],
        TapeBlock::Mep {
            name: "INNY".into(),
            section: 2,
            validity: 10
        }
    );
}

#[test]
fn t9_otworz_star_after_mkz() {
    let src = "OTWORZ 1 : DAL\nZAMKNIJ (Z) 1\nOTWORZ 1, * : DAL1, 1, 10\nKONIEC";
    let (it, _) = run_it(src);
    let b = &it.tape(1).blocks;
    assert_eq!(b.len(), 3, "MEP DAL, MEK, MEP DAL1 (zamiast MKZ)");
    assert!(matches!(&b[2], TapeBlock::Mep { name, .. } if name == "DAL1"));
}

#[test]
fn t10_znajdz_chr() {
    // 09 T10 [G 167–168]: brak zbioru → 1, inna sekcja → 2.
    let src = "CALKOWITE : A,B,C\nOTWORZ 0 : DANE\nZAMKNIJ (Z) 0\nZNAJDZ 0 : DANE\nA = CHR(0)\n\
        ZNAJDZ 0 : DANE, 2\nB = CHR(0)\nZNAJDZ 0 : INNE\nC = CHR(0)\nKONIEC";
    let (it, _) = run_it(src);
    assert_eq!(
        (it.int_var("A"), it.int_var("B"), it.int_var("C")),
        (Some(0), Some(2), Some(1))
    );
}

#[test]
fn t11_zmien_message_and_reel_swap() {
    // 09 T11 [G 173]: komunikat `ZMIEN SZPULE NA c - dd`, CHR = 0, nowa szpula pusta.
    let src = "CALKOWITE : A\nOTWORZ 0 : AAAA\nZAMKNIJ (S) 0\nZMIEN 0\nA = CHR(0)\nKONIEC";
    let (it, out) = run_it(src);
    assert_eq!(out, "", "komunikat nie trafia do wydruku programu");
    assert_eq!(it.console_text(), "ZMIEN SZPULE NA 1 - 00\n");
    assert!(it.tape(0).blocks.is_empty());
    assert_eq!(it.reels(0).len(), 1);
}

#[test]
fn zmien_cycles_reels() {
    // ZMIEN: 1 → 2 → 3 → 1; każda szpula zachowuje zawartość, głowica na początku.
    let src = "CALKOWITE : A,B\nOTWORZ 0 : AAAA\nZAMKNIJ (S) 0\nZMIEN 0\nOTWORZ 0 : BBBB\n\
        ZAMKNIJ (S) 0\nZMIEN 0\nZMIEN 0\nA = BTM(0)\nZNAJDZ 0 : AAAA\nB = CHR(0)\nKONIEC";
    let p = prog(src);
    let mut it = Interp::new(p).unwrap();
    it.set_reels(0, vec![Tape::default(), Tape::default(), Tape::default()]);
    it.run(&mut StringInput::new(""), &mut String::new())
        .unwrap();
    // 3 × ZMIEN z kompletu 3: znów szpula 1 (z AAAA)
    assert_eq!(
        (it.current_reel(0), it.int_var("A"), it.int_var("B")),
        (0, Some(0), Some(0))
    );
    let r = it.reels(0);
    assert_eq!(r.len(), 3);
    assert_eq!(r[1].blocks.len(), 2);
    assert!(r[2].blocks.is_empty());
}

#[test]
fn zmien_single_reel_remounts_same() {
    let p = prog("OTWORZ 0 : AAAA\nZAMKNIJ (S) 0\nZMIEN 0\nKONIEC");
    let mut it = Interp::new(p).unwrap();
    it.set_tape(0, Tape::default());
    it.run(&mut StringInput::new(""), &mut String::new())
        .unwrap();
    assert_eq!((it.current_reel(0), it.tape(0).blocks.len()), (0, 2));
}

#[test]
fn t12_zamknij_positions() {
    // 09 T12 [G 166], §2.6: `ZAMKNIJ (Z)` zostawia głowicę przed MKZ; `(S)` za MKS.
    let (it, _) = run_it("CALKOWITE : A\nOTWORZ 2 : QQQQ\nZAMKNIJ (Z) 2\nA = BTM(2)\nKONIEC");
    assert_eq!(it.int_var("A"), Some(2));
    let (it, _) = run_it("CALKOWITE : A\nOTWORZ 2 : QQQQ\nZAMKNIJ (S) 2\nA = BTM(2)\nKONIEC");
    assert_eq!(it.int_var("A"), Some(2));
    assert_eq!(it.tape(2).blocks[1], TapeBlock::Mks);
}

#[test]
fn pobierz_metrics_chr() {
    // POBIERZ na MEK: CHR = 1, głowica przed metryką; na MEP: CHR = 3 [G 170–171].
    let src = "CALKOWITE : I,X,Y,Z\nBLOK (3) : A\nA(0)=1\nOTWORZ 0 : AAAA\nZAPISZ 0 : A\nZAMKNIJ (Z) 0\n\
        POSUN 0 : 2\nPOBIERZ 0 : A\nX = CHR(0)\nY = BTM(0)\nPOSUN 0 : 0\nPOBIERZ 0 : A\nZ = CHR(0)\nKONIEC";
    let (it, _) = run_it(src);
    assert_eq!(
        (it.int_var("X"), it.int_var("Y"), it.int_var("Z")),
        (Some(1), Some(2), Some(3))
    );
}

#[test]
fn zapisz_end_of_tape() {
    // Koniec taśmy: CHR = 1, taśma bez zmian [G 163–165].
    let src = "CALKOWITE : B\nBLOK (99) : A\nOTWORZ 0 : AAAA\nZAPISZ 0 : A\nB = CHR(0)\nKONIEC";
    let prog = prog(src);
    let mut it = Interp::new(prog).unwrap();
    let t = Tape {
        capacity_words: 100,
        ..Tape::default()
    };
    it.set_tape(0, t);
    it.run(&mut StringInput::new(""), &mut String::new())
        .unwrap();
    assert_eq!(it.int_var("B"), Some(1));
    assert_eq!(it.tape(0).blocks.len(), 1);
}

#[test]
fn bad_station_is_xt() {
    // XT: błędny numer taśmy, przyczyna 62 [G 389].
    for src in ["OTWORZ 8 : AAAA", "A = CHR(-1)", "ZMIEN 9"] {
        let e = err(src);
        assert_eq!(e.code, Some(HCode::Xt), "{src}");
        assert_eq!(cause_number(e.code), 62);
    }
}

#[test]
fn zapisz_needs_block() {
    // `ZAPISZ TMA : B` dla zmiennej prostej jest błędem [G 165].
    assert!(err("OTWORZ 0 : AAAA\nZAPISZ 0 : B").translator_code == Some(33));
}

#[test]
fn tape_file_roundtrip() {
    let mut t = Tape::default();
    t.open_start("ROBOTA", 1, 5);
    t.write_data(&[vec![1, 0xFF_FFFF], vec![7]]);
    t.close(false);
    assert_eq!(Tape::from_bytes(&t.to_bytes()).unwrap().blocks, t.blocks);
    assert!(Tape::from_bytes(b"xx").is_err() && Tape::from_bytes(b"SKTP\x09").is_err());
    assert_eq!(Tape::from_bytes(&[]).unwrap().blocks.len(), 0);
}

#[test]
fn preloaded_tape_read() {
    // Taśma wczytana z zewnątrz: ZNAJDZ + POBIERZ do bloku całkowitego [09 §2.6].
    let mut t = Tape::default();
    t.open_start("DANE", 1, 0);
    t.write_data(&[vec![5, 6, 7]]);
    t.close(false);
    let p = prog("CALKOWITE : S,A\nBLOK (2) : A\nZNAJDZ 0 : DANE\nPOBIERZ 0 : A\nS = A(2)\nKONIEC");
    let mut it = Interp::new(p).unwrap();
    it.set_tape(0, t);
    it.run(&mut StringInput::new(""), &mut String::new())
        .unwrap();
    assert_eq!(it.int_var("S"), Some(7));
}

// ---------------------------------------------------------------- wstawki SAS (13)

#[test]
fn sas_insert_is_translation_error() {
    // 13 §1.2 [G 179]: wstawka między zdaniami SAKO; kolejne zdania SAKO działają po
    // `JEZYK SAKO`, ale wykonanie wstawki wymaga emulatora [13 §8 pkt 1].
    let src = "CALKOWITE : I\nBLOK (4) : A,B\nI = 1\nA (I) = 7.1\nJEZYK SAS : A,I\n  ----------\n\
        JEZYK SAKO\nA(I + 1) = PWK (9.9)\nJEZYK SAS\n  ----------\nJEZYK SAKO\nSTOP NASTEPNY\nKONIEC";
    let (out, res) = run_source(src, "");
    let e = res.unwrap_err();
    assert_eq!(e.kind, ErrorKind::Unsupported);
    assert!(e
        .message
        .contains("wstawka SAS nieobsługiwana (wymaga emulatora ZAM-41)"));
    assert_eq!(e.line, 5);
    assert!(out.is_empty(), "błąd translacji: nic nie wykonano");
}

#[test]
fn sas_list_forms() {
    // `JEZYK SAS [:] [*b1, b2…]`, lista przenoszona [G 178]; kod wstawki to wiersze surowe.
    let p =
        crate::parser::parse_program("JEZYK SAS : A,*B,-\nC\n  UMM A\nJEZYK SAKO\nKONIEC").unwrap();
    let Stmt::Sas { names, raw } = &p.sentences[0].node else {
        panic!()
    };
    assert_eq!(names.len(), 3);
    assert_eq!(raw.len(), 2);
}

#[test]
fn memory_reel_store_mount_unmount() {
    // Magazyn w pamięci: zdjęta szpula wraca na miejsce, założona jest brana z kompletu.
    let mut m = MemoryReelStore::default();
    assert_eq!(m.reel_count(0), 0);
    let mut t = Tape::default();
    t.open_start("AAAA", 1, 0);
    m.set(0, vec![Tape::default(), Tape::default()]);
    assert_eq!(m.reel_count(0), 2);
    m.unmount(0, 1, &t).unwrap();
    assert_eq!(m.mount(0, 1).unwrap().blocks.len(), 1);
    assert!(m.mount(0, 2).is_err() && m.mount(5, 0).is_err());
}

/// Magazyn z dziennikiem wywołań i opcjonalną awarią zakładania.
struct LogStore {
    log: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    fail_mount: Option<usize>,
}

impl ReelStore for LogStore {
    fn reel_count(&self, station: usize) -> usize {
        if station == 2 {
            3
        } else {
            0
        }
    }
    fn mount(&mut self, s: usize, i: usize) -> Result<Tape, String> {
        self.log.borrow_mut().push(format!("mount {s}.{i}"));
        if self.fail_mount == Some(i) {
            return Err("zajęte".into());
        }
        Ok(Tape::default())
    }
    fn unmount(&mut self, s: usize, i: usize, _: &Tape) -> Result<(), String> {
        self.log.borrow_mut().push(format!("unmount {s}.{i}"));
        Ok(())
    }
}

#[test]
fn external_store_zmien_and_release() {
    let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let p = prog("ZMIEN 2\nZMIEN 2\nKONIEC");
    let mut it = Interp::new(p).unwrap();
    let store = LogStore {
        log: log.clone(),
        fail_mount: None,
    };
    it.set_reel_store(Box::new(store)).unwrap();
    it.run(&mut StringInput::new(""), &mut String::new())
        .unwrap();
    it.release_reels().unwrap();
    it.release_reels().unwrap(); // drugi raz nic nie robi
    assert_eq!(
        *log.borrow(),
        [
            "mount 2.0",
            "unmount 2.0",
            "mount 2.1",
            "unmount 2.1",
            "mount 2.2",
            "unmount 2.2"
        ]
    );
}

#[test]
fn external_store_mount_failure_is_runtime_error() {
    let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let p = prog("ZMIEN 2\nKONIEC");
    let mut it = Interp::new(p).unwrap();
    let store = LogStore {
        log: log.clone(),
        fail_mount: Some(1),
    };
    it.set_reel_store(Box::new(store)).unwrap();
    let e = it
        .run(&mut StringInput::new(""), &mut String::new())
        .unwrap_err();
    assert!(e.message.contains("zajęte"), "{e}");
    it.release_reels().unwrap(); // nic nie założone: bez zdejmowania
    assert_eq!(*log.borrow(), ["mount 2.0", "unmount 2.0", "mount 2.1"]);
    // błąd przy starcie
    let mut it = Interp::new(prog("KONIEC")).unwrap();
    let store = LogStore {
        log,
        fail_mount: Some(0),
    };
    assert!(it.set_reel_store(Box::new(store)).is_err());
}

#[test]
fn zapisz_without_open_set_sets_chr_and_keeps_tape() {
    // 09 §2.5, G 165: ZAPISZ bez otwartego zbioru: CHR = 1, taśma bez zmian.
    let src = "CALKOWITE : K\nBLOK (3) : A\nOTWORZ 0 : AAAA\nZAMKNIJ (Z) 0\nZAPISZ 0 : A\nK = CHR(0)\nKONIEC";
    let (it, _) = run_it(src);
    assert_eq!(it.int_var("K"), Some(1));
    assert!(it
        .tape(0)
        .blocks
        .iter()
        .all(|b| !matches!(b, TapeBlock::Data(_))));
}
