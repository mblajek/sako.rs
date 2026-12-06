//! Analiza statyczna programu: czołówka (`NIWELUJ NADMIARY`, `KLUCZE`) i analiza jednostki (deklaracje, etykiety, `POWTORZ`).

use super::*;

/// Czołówka: `NIWELUJ NADMIARY [: TAK|NIE]`; bez parametru `TAK`, bez zdania `NIE` [G 253].
pub(super) fn overflow_mode(prog: &Program) -> Result<OverflowMode, RunError> {
    let mut mode = OverflowMode::Error;
    for h in &prog.header {
        let t: String = h
            .text
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_uppercase();
        // Zwrot rozpoznają pierwsze cztery litery [10 §3.1].
        if !t.starts_with("NIWE") {
            continue;
        }
        mode = match t.split_once(':').map(|(_, p)| p) {
            None | Some("") | Some("TAK") => OverflowMode::Saturate,
            Some("NIE") => OverflowMode::Error,
            Some(p) => {
                return Err(program_error(
                    h.line,
                    None,
                    format!("NIWELUJ NADMIARY: parametr „{p}” (oczekiwano TAK lub NIE)"),
                ))
            }
        };
    }
    Ok(mode)
}

/// Czołówka `KLUCZE [: n1,…]`: `None`, gdy zdania nie ma [G 249]. Rozpoznają 4 pierwsze litery.
pub(super) fn header_keys(prog: &Program) -> Result<Option<u32>, RunError> {
    let mut found = None;
    for h in &prog.header {
        let t: String = h.text.chars().filter(|c| !c.is_whitespace()).collect();
        if !t.to_uppercase().starts_with("KLUC") {
            continue;
        }
        let list = t.split_once(':').map_or("", |(_, l)| l);
        let ks = parse_key_list(list).map_err(|m| program_error(h.line, None, m))?;
        found = Some(ks.iter().fold(0u32, |r, k| r | (1 << k)));
    }
    Ok(found)
}

/// Deklaracje i etykiety jednostki (wynik analizy statycznej).
pub(super) struct UnitStatic {
    pub(super) declared: HashSet<String>,
    pub(super) labels: HashMap<String, usize>,
}

/// Analiza jednostki: `CALKOWITE`, kolejność deklaracji i użyć, etykiety, parowanie `POWTORZ`
/// ze wskaźnikami zasięgu [G 65, 68, 80; 05 §1.3, §6.2; 06 §2.3]. Zakres to ciało jednostki.
pub(super) fn analyze_unit(
    prog: &Program,
    u: &UnitSpan,
    inits: &mut HashMap<usize, Vec<(usize, bool)>>,
    loop_start: &mut HashMap<usize, usize>,
) -> Result<UnitStatic, RunError> {
    let range = u.start..u.end;
    let mut declared = HashSet::new();
    for s in &prog.sentences[range.clone()] {
        if let Stmt::Calkowite(items) = &s.node {
            for it in items {
                match it {
                    DeclItem::Var(n) | DeclItem::Block(n) => {
                        declared.insert(key4(n));
                    }
                    // Funkcja: typ wartości dla wywołań w tej jednostce [G 39–40, 08 §3.1].
                    DeclItem::Func(n) => {
                        declared.insert(key4(n));
                        declared.insert(fkey(n));
                    }
                }
            }
        }
    }
    // Deklaracja musi poprzedzać użycie [G 65, 06 §2.3]. Przy `DECLARE_AFTER_USE_IS_ERROR = false`
    // użycia zmiennych prostych sprzed pierwszej deklaracji są już osobnymi nazwami (`versions`),
    // więc w `used` zostają tylko użycia niewersjonowane (bloki, funkcje, nazwy formalne).
    let mut used: HashSet<String> = HashSet::new();
    let mut declared_so_far: HashSet<String> = HashSet::new();
    let mut blocks_seen: HashSet<String> = HashSet::new();
    for s in &prog.sentences[range.clone()] {
        match &s.node {
            Stmt::Calkowite(items) => {
                for it in items {
                    let (DeclItem::Var(n) | DeclItem::Block(n) | DeclItem::Func(n)) = it;
                    // Powtórna deklaracja tej samej nazwy nic nie zmienia (typ już całkowity).
                    let first_time = declared_so_far.insert(key4(n));
                    if first_time && used.contains(&key4(n)) {
                        return Err(program_error(
                            s.line,
                            None,
                            format!("CALKOWITE : {n} po użyciu tej nazwy (deklaracja musi poprzedzać użycie)"),
                        ));
                    }
                }
            }
            // Blok deklarowany raz (78), nie po użyciu zmiennej o tej nazwie [G 68, 80].
            Stmt::Blok { names, .. } => {
                for n in names {
                    let k = key4(n);
                    if !blocks_seen.insert(k.clone()) {
                        return Err(program_error(
                            s.line,
                            None,
                            format!("błąd translacji 78: blok {n} zadeklarowany powtórnie"),
                        ));
                    }
                    let was_used =
                        used.contains(&crate::versions::before_declaration(&k).unwrap_or_default());
                    if !used.insert(k) || was_used {
                        return Err(program_error(
                            s.line,
                            None,
                            format!("BLOK {n} po użyciu zmiennej o tej nazwie (G 68)"),
                        ));
                    }
                }
            }
            Stmt::Tablica { name, .. } | Stmt::TablicaOktalna { name, .. } => {
                if !blocks_seen.insert(key4(name)) || !used.insert(key4(name)) {
                    return Err(program_error(
                        s.line,
                        None,
                        format!("błąd translacji 77: nazwa tablicy {name} już użyta"),
                    ));
                }
            }
            other => stmt_names(other, &mut used),
        }
    }
    // Etykiety: klucz 4 znaki [G 42], unikalne w jednostce [05 §1.3, PO 3.4: etykiety
    // w podprogramach i programie głównym mogą się powtarzać, G 193].
    let mut labels = HashMap::new();
    for i in range.clone() {
        for l in &prog.sentences[i].labels {
            if labels.insert(l.key().to_uppercase(), i).is_some() {
                return Err(program_error(
                    prog.sentences[i].line,
                    None,
                    format!("etykieta „{}” zdefiniowana więcej niż raz", l.key()),
                ));
            }
        }
    }
    // Parowanie `POWTORZ` ze wskaźnikami zasięgu: stos, najbliższy niesparowany [05 §6.2 p. 3].
    let mut stack: Vec<(usize, bool)> = Vec::new();
    for i in range {
        let s = &prog.sentences[i];
        for k in 0..s.stars {
            stack.push((i, k >= s.stars - s.stars_after));
        }
        if matches!(s.node, Stmt::Powtorz { .. }) {
            let Some((start, post)) = stack.pop() else {
                // Błąd translacji 10 [G 378].
                return Err(program_error(
                    s.line,
                    None,
                    "błąd translacji 10: POWTORZ bez wskaźnika zasięgu (gwiazdki)",
                ));
            };
            loop_start.insert(i, start);
            inits.entry(start).or_default().push((i, post));
        }
    }
    if let Some(&(i, _)) = stack.last() {
        // Błąd translacji 26 [G 379].
        return Err(program_error(
            prog.sentences[i].line,
            None,
            "błąd translacji 26: więcej gwiazdek niż zdań POWTORZ",
        ));
    }
    Ok(UnitStatic { declared, labels })
}
