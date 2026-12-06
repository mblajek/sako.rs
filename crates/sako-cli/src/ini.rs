//! Prosty parser INI dla `sako.ini` / `-m PLIK` (docs/interpreter.md §4.5), bez zależności.
//! Składnia: `klucz = wartość`, komentarze od `;` lub `#` na początku wiersza albo po spacji, BOM na początku pliku ignorowany, nagłówki `[sekcja]` są ignorowane.

/// Komentarz zaczyna się od `;` lub `#` na początku wiersza albo po białym znaku, więc ścieżka
/// typu `out#1.bin` zostaje w całości.
fn strip_comment(line: &str) -> &str {
    let mut prev_space = true;
    for (i, c) in line.char_indices() {
        if (c == ';' || c == '#') && prev_space {
            return &line[..i];
        }
        prev_space = c.is_whitespace();
    }
    line
}

/// Wczytana konfiguracja maszyny: pary klucz–wartość (klucze małymi literami).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Config {
    pub values: Vec<(String, String)>,
}

impl Config {
    pub fn parse(text: &str) -> Config {
        let mut values = Vec::new();
        // BOM UTF-8 (Notatnik) nie może wejść w nazwę pierwszego klucza.
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        for raw in text.lines() {
            let line = strip_comment(raw).trim();
            if line.is_empty() || line.starts_with('[') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                values.push((k.trim().to_lowercase(), v.trim().to_string()));
            }
        }
        Config { values }
    }

    /// Wartość klucza (ostatnie wystąpienie).
    pub fn get(&self, key: &str) -> Option<&str> {
        self.values
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_keys_and_ignores_comments() {
        let c =
            Config::parse("beben = 40k ; komentarz\n# x\n[sekcja]\nKlucze=1,5,7\nbez_rownosci\n");
        assert_eq!(c.get("beben"), Some("40k"));
        assert_eq!(c.get("klucze"), Some("1,5,7"));
        assert_eq!(c.values.len(), 2);
    }

    #[test]
    fn bom_and_hash_in_value() {
        let c = Config::parse("\u{feff}beben = 100:out#1.bin\nczekaj=3 # tyle\n");
        assert_eq!(c.get("beben"), Some("100:out#1.bin"));
        assert_eq!(c.get("czekaj"), Some("3"));
    }
}
