//! Parser plików testów `*.sako.md` (format: `tests/from-books/README.md`)
//! oraz porównanie wydruków.

use std::fmt;

/// Błąd formatu pliku testu (nie test, który nie przechodzi).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError {
    /// Numer wiersza (od 1); 0 gdy błąd dotyczy pliku jako całości.
    pub line: usize,
    pub message: String,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "wiersz {}: {}", self.line, self.message)
    }
}

impl std::error::Error for FormatError {}

fn err<T>(line: usize, message: impl Into<String>) -> Result<T, FormatError> {
    Err(FormatError {
        line,
        message: message.into(),
    })
}

/// Pochodzenie wydruku (`wynik:`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WynikKind {
    /// Wydruk prawdziwej maszyny.
    Maszynowy,
    /// Podany w podręczniku.
    WTekscie,
    /// Policzony przez nas z reguł.
    Obliczony,
    #[default]
    Brak,
}

/// Tryb porównania wydruków (`porównanie:`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Compare {
    #[default]
    Strict,
    /// Ciągi spacji jak jedna, spacje na początku i końcu wiersza pomijane.
    LooseSpaces,
}

/// Dialekt (`dialekt:`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dialect {
    #[default]
    Zam41,
    Zam2,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Meta {
    pub zrodlo: Option<String>,
    pub wynik: WynikKind,
    pub porownanie: Compare,
    pub dialekt: Dialect,
    /// Powód pominięcia testu.
    pub pomin: Option<String>,
}

/// Zawartość sekcji `## Błąd`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorSpec {
    /// `G:nn` – błąd translacji (Dodatek G).
    Translation(u32),
    /// `H:XX` – błąd wykonania (Dodatek H).
    Runtime(String),
    /// Opis słowny; test sprawdza tylko, że błąd wystąpił.
    Described(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expect {
    /// Oczekiwany wydruk (bloki bez końcowego `\n`; puste wiersze z `|` zostają).
    Output(String),
    Error(ErrorSpec),
    /// Brak sekcji Wynik i Błąd.
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub n: u32,
    pub kod: String,
    pub dane: Option<String>,
    pub expect: Expect,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestFile {
    pub title: String,
    pub meta: Meta,
    pub cases: Vec<Case>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Kod,
    Dane,
    Wynik,
    Blad,
}

struct Section {
    kind: Kind,
    /// `None` = wszystkie przypadki.
    set: Option<Vec<u32>>,
    line: usize,
    text: String,
}

/// Parsuje zbiór numerów: `1`, `1-3`, `1,4`, `1-3,5`.
fn parse_set(s: &str, line: usize) -> Result<Vec<u32>, FormatError> {
    let mut out = Vec::new();
    for part in s.split(',') {
        let part = part.trim();
        let num = |t: &str| -> Result<u32, FormatError> {
            match t.trim().parse::<u32>() {
                Ok(v) if v >= 1 => Ok(v),
                _ => err(line, format!("zły numer przypadku „{t}” w „{s}”")),
            }
        };
        if let Some((a, b)) = part.split_once('-') {
            let (a, b) = (num(a)?, num(b)?);
            if a > b {
                return err(line, format!("odwrócony zakres „{part}”"));
            }
            out.extend(a..=b);
        } else {
            out.push(num(part)?);
        }
    }
    Ok(out)
}

/// Reguła `|`: zjada jeden końcowy `|`; puste wiersze na końcu bloku
/// bez `|` są pomijane.
fn block_text(mut lines: Vec<&str>) -> String {
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    let v: Vec<&str> = lines
        .into_iter()
        .map(|l| l.strip_suffix('|').unwrap_or(l))
        .collect();
    v.join("\n")
}

/// Otwarcie bloku: ≥3 backticki na początku wiersza; zwraca ich liczbę.
fn fence_len(line: &str) -> Option<usize> {
    let n = line.chars().take_while(|&c| c == '`').count();
    (n >= 3).then_some(n)
}

fn parse_meta(lines: &[&str], start: usize) -> Result<(Meta, usize), FormatError> {
    // Zwraca metadane i indeks pierwszego wiersza po akapicie metadanych.
    let mut i = start;
    while i < lines.len() && lines[i].trim().is_empty() {
        i += 1;
    }
    let mut meta = Meta::default();
    let known = ["źródło", "wynik", "porównanie", "dialekt", "pomiń"];
    let is_meta_line = |l: &str| {
        l.split_once(':')
            .is_some_and(|(k, _)| known.contains(&k.trim()))
    };
    if i >= lines.len() || !is_meta_line(lines[i]) {
        return Ok((meta, start));
    }
    while i < lines.len() && !lines[i].trim().is_empty() {
        let ln = i + 1;
        let Some((k, v)) = lines[i].split_once(':') else {
            return err(ln, "metadane: oczekiwano „klucz: wartość”");
        };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "źródło" => meta.zrodlo = Some(v.to_string()),
            "wynik" => {
                meta.wynik = match v {
                    "maszynowy" => WynikKind::Maszynowy,
                    "w tekście" => WynikKind::WTekscie,
                    "obliczony" => WynikKind::Obliczony,
                    "brak" => WynikKind::Brak,
                    _ => return err(ln, format!("nieznana wartość wynik: „{v}”")),
                }
            }
            "porównanie" => {
                meta.porownanie = match v {
                    "ścisłe" => Compare::Strict,
                    "spacje-luźne" => Compare::LooseSpaces,
                    _ => return err(ln, format!("nieznana wartość porównanie: „{v}”")),
                }
            }
            "dialekt" => {
                meta.dialekt = match v {
                    "ZAM-41" => Dialect::Zam41,
                    "ZAM-2" => Dialect::Zam2,
                    _ => return err(ln, format!("nieznany dialekt: „{v}”")),
                }
            }
            "pomiń" => meta.pomin = Some(v.to_string()),
            _ => return err(ln, format!("nieznany klucz metadanych „{k}”")),
        }
        i += 1;
    }
    Ok((meta, i))
}

fn parse_error_spec(text: &str) -> ErrorSpec {
    let t = text.trim();
    if let Some(rest) = t.strip_prefix("G:") {
        if let Ok(n) = rest.trim().parse::<u32>() {
            return ErrorSpec::Translation(n);
        }
    }
    if let Some(rest) = t.strip_prefix("H:") {
        let r = rest.trim();
        if !r.is_empty() && r.chars().all(|c| c.is_ascii_alphanumeric()) {
            return ErrorSpec::Runtime(r.to_string());
        }
    }
    ErrorSpec::Described(t.to_string())
}

/// Parsuje plik `*.sako.md`.
pub fn parse(text: &str) -> Result<TestFile, FormatError> {
    let lines: Vec<&str> = text.lines().map(|l| l.trim_end_matches('\r')).collect();
    let Some(first) = lines.iter().position(|l| !l.trim().is_empty()) else {
        return err(0, "pusty plik");
    };
    let Some(title) = lines[first].strip_prefix("# ") else {
        return err(first + 1, "oczekiwano tytułu „# …”");
    };
    let title = title.trim().to_string();
    let (meta, mut i) = parse_meta(&lines, first + 1)?;

    let mut sections: Vec<Section> = Vec::new();
    // Sekcja czekająca na blok: indeks w `sections`.
    let mut pending: Option<usize> = None;
    // Czy jesteśmy wewnątrz sekcji Kod/Dane/Wynik/Błąd (a nie np. Uwagi).
    let mut in_known_section = false;
    while i < lines.len() {
        let line = lines[i];
        if let Some(n) = fence_len(line) {
            let open = i + 1;
            let fence = &line[..n];
            let mut body = Vec::new();
            i += 1;
            let mut closed = false;
            while i < lines.len() {
                if lines[i].trim_end() == fence {
                    closed = true;
                    break;
                }
                body.push(lines[i]);
                i += 1;
            }
            if !closed {
                return err(open, "niezamknięty blok kodu");
            }
            i += 1;
            if let Some(idx) = pending.take() {
                sections[idx].text = block_text(body);
            } else if in_known_section {
                // Specyfikacja: każda sekcja Kod/Dane/Wynik/Błąd ma dokładnie jeden blok.
                return err(open, "drugi blok kodu w tej samej sekcji");
            }
            continue;
        }
        if let Some(h) = line.strip_prefix("## ") {
            if let Some(idx) = pending.take() {
                return err(sections[idx].line, "sekcja bez bloku kodu");
            }
            in_known_section = false;
            let h = h.trim();
            let (name, rest) = h.split_once(char::is_whitespace).unwrap_or((h, ""));
            let kind = match name.to_lowercase().as_str() {
                "kod" => Some(Kind::Kod),
                "dane" => Some(Kind::Dane),
                "wynik" => Some(Kind::Wynik),
                "błąd" => Some(Kind::Blad),
                _ => None,
            };
            if let Some(kind) = kind {
                let rest = rest.trim();
                let set = if rest.is_empty() {
                    None
                } else {
                    Some(parse_set(rest, i + 1)?)
                };
                sections.push(Section {
                    kind,
                    set,
                    line: i + 1,
                    text: String::new(),
                });
                pending = Some(sections.len() - 1);
                in_known_section = true;
            }
        }
        i += 1;
    }
    if let Some(idx) = pending {
        return err(sections[idx].line, "sekcja bez bloku kodu");
    }

    let n_max = sections
        .iter()
        .filter_map(|s| s.set.as_ref())
        .flatten()
        .copied()
        .max()
        .unwrap_or(1);

    let mut cases = Vec::new();
    for n in 1..=n_max {
        let pick = |pred: &dyn Fn(Kind) -> bool| -> Vec<&Section> {
            sections
                .iter()
                .filter(|s| pred(s.kind) && s.set.as_ref().is_none_or(|v| v.contains(&n)))
                .collect()
        };
        let kod = pick(&|k| k == Kind::Kod);
        match kod.len() {
            0 => return err(0, format!("przypadek {n}: brak sekcji Kod")),
            1 => {}
            _ => {
                return err(
                    kod[1].line,
                    format!("przypadek {n}: więcej niż jedna sekcja Kod"),
                )
            }
        }
        let dane = pick(&|k| k == Kind::Dane);
        if dane.len() > 1 {
            return err(
                dane[1].line,
                format!("przypadek {n}: więcej niż jedna sekcja Dane"),
            );
        }
        let res = pick(&|k| matches!(k, Kind::Wynik | Kind::Blad));
        if res.len() > 1 {
            return err(
                res[1].line,
                format!("przypadek {n}: więcej niż jedna sekcja Wynik/Błąd"),
            );
        }
        let expect = match res.first() {
            None => Expect::None,
            Some(s) if s.kind == Kind::Wynik => Expect::Output(s.text.clone()),
            Some(s) => Expect::Error(parse_error_spec(&s.text)),
        };
        cases.push(Case {
            n,
            kod: kod[0].text.clone(),
            dane: dane.first().map(|s| s.text.clone()),
            expect,
        });
    }
    Ok(TestFile { title, meta, cases })
}

/// Pierwsza różniąca się linia wydruku.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    /// Numer wiersza od 1.
    pub line: usize,
    /// Brakujący wiersz to pusty napis.
    pub expected: String,
    pub actual: String,
}

impl fmt::Display for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "wiersz {}: oczekiwano {:?}, jest {:?}",
            self.line, self.expected, self.actual
        )
    }
}

impl std::error::Error for Mismatch {}

fn normalize(line: &str, mode: Compare) -> String {
    match mode {
        Compare::Strict => line.to_string(),
        Compare::LooseSpaces => line
            .split(' ')
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// Porównuje wydruki wiersz po wierszu (podział po `\n`).
pub fn outputs_match(expected: &str, actual: &str, mode: Compare) -> Result<(), Mismatch> {
    let e: Vec<&str> = expected.split('\n').collect();
    let a: Vec<&str> = actual.split('\n').collect();
    for i in 0..e.len().max(a.len()) {
        let (le, la) = (e.get(i).copied(), a.get(i).copied());
        let same = match (le, la) {
            (Some(x), Some(y)) => normalize(x, mode) == normalize(y, mode),
            _ => false,
        };
        if !same {
            return Err(Mismatch {
                line: i + 1,
                expected: le.unwrap_or("").to_string(),
                actual: la.unwrap_or("").to_string(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Result<TestFile, FormatError> {
        parse(s)
    }

    #[test]
    fn meta_and_single_case() {
        let t = p("# T\n\nźródło: G 1\nwynik: maszynowy\nporównanie: spacje-luźne\ndialekt: ZAM-2\npomiń: x\n\nopis\n\n## Kod\n```sako\nA\n```\n").unwrap();
        assert_eq!(t.title, "T");
        assert_eq!(t.meta.zrodlo.as_deref(), Some("G 1"));
        assert_eq!(t.meta.wynik, WynikKind::Maszynowy);
        assert_eq!(t.meta.porownanie, Compare::LooseSpaces);
        assert_eq!(t.meta.dialekt, Dialect::Zam2);
        assert_eq!(t.meta.pomin.as_deref(), Some("x"));
        assert_eq!(t.cases.len(), 1);
        assert_eq!(t.cases[0].kod, "A");
        assert_eq!(t.cases[0].expect, Expect::None);
    }

    #[test]
    fn pipe_rule() {
        let t =
            p("# T\n\n## Kod\n```\nK\n```\n\n## Wynik\n```\n +2.50  |\n|\nABC||\n\n```\n").unwrap();
        assert_eq!(
            t.cases[0].expect,
            Expect::Output(" +2.50  \n\nABC|".to_string())
        );
        // puste wiersze bez | na końcu pomijane, z | zostają
        let t = p("# T\n\n## Kod\n```\nK\n```\n## Wynik\n```\nA\n|\n|\n```\n").unwrap();
        assert_eq!(t.cases[0].expect, Expect::Output("A\n\n".to_string()));
    }

    #[test]
    fn sets() {
        assert_eq!(parse_set("1-3,5", 1).unwrap(), vec![1, 2, 3, 5]);
        assert_eq!(parse_set("1,4", 1).unwrap(), vec![1, 4]);
        assert!(parse_set("3-1", 1).is_err());
        assert!(parse_set("0", 1).is_err());
        assert!(parse_set("x", 1).is_err());
    }

    #[test]
    fn shared_and_numbered_sections() {
        let t = p("# T\n\n## Kod\n```\nK\n```\n## Dane 1\n```\nd1\n```\n## Dane 2-3\n```\nd2\n```\n## Wynik 1,3\n```\nw\n```\n## Błąd 2\n```\nG:61\n```\n").unwrap();
        assert_eq!(t.cases.len(), 3);
        assert_eq!(t.cases[0].dane.as_deref(), Some("d1"));
        assert_eq!(t.cases[2].dane.as_deref(), Some("d2"));
        assert_eq!(t.cases[1].expect, Expect::Error(ErrorSpec::Translation(61)));
        assert_eq!(t.cases[2].expect, Expect::Output("w".into()));
    }

    #[test]
    fn error_specs() {
        assert_eq!(parse_error_spec("H:ZZ"), ErrorSpec::Runtime("ZZ".into()));
        assert_eq!(parse_error_spec("G:7"), ErrorSpec::Translation(7));
        assert_eq!(
            parse_error_spec("zakres"),
            ErrorSpec::Described("zakres".into())
        );
    }

    #[test]
    fn validation_errors() {
        // brak Kod
        assert!(p("# T\n\n## Dane\n```\nx\n```\n").is_err());
        // dwa Kod dla tego samego n
        let e = p("# T\n\n## Kod\n```\na\n```\n## Kod 1\n```\nb\n```\n").unwrap_err();
        assert_eq!(e.line, 7);
        // dwie Dane
        assert!(
            p("# T\n\n## Kod\n```\na\n```\n## Dane\n```\nb\n```\n## Dane 1\n```\nc\n```\n")
                .is_err()
        );
        // Wynik i Błąd
        assert!(
            p("# T\n\n## Kod\n```\na\n```\n## Wynik\n```\nb\n```\n## Błąd\n```\nG:1\n```\n")
                .is_err()
        );
        // luka w numeracji: Kod 1 i Wynik 2 -> n=2 bez Kodu
        assert!(p("# T\n\n## Kod 1\n```\na\n```\n## Wynik 2\n```\nb\n```\n").is_err());
        // niezamknięty blok, sekcja bez bloku
        assert!(p("# T\n\n## Kod\n```\na\n").is_err());
        assert!(p("# T\n\n## Kod\n\n## Uwagi\n").is_err());
        // brak tytułu
        assert!(p("tekst\n").is_err());
    }

    #[test]
    fn four_backticks_and_ignored_sections() {
        let t = p("# T\n\n## Kod\n````\nA\n```\nB\n````\n\n## Uwagi\n```\nignorowane\n```\n## Dane\n```tekst\nd\n```\n").unwrap();
        assert_eq!(t.cases[0].kod, "A\n```\nB");
        assert_eq!(t.cases[0].dane.as_deref(), Some("d"));
    }

    #[test]
    fn compare_modes() {
        assert!(outputs_match("A  B \n C", "A B\nC", Compare::LooseSpaces).is_ok());
        let m = outputs_match("A  B", "A B", Compare::Strict).unwrap_err();
        assert_eq!(m.line, 1);
        let m = outputs_match("A\nB", "A\nC", Compare::Strict).unwrap_err();
        assert_eq!((m.line, m.expected.as_str()), (2, "B"));
        assert_eq!(
            outputs_match("A\n", "A", Compare::Strict).unwrap_err().line,
            2
        );
    }
}
