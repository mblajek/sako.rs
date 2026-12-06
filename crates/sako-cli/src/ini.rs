//! Prosty parser INI dla `sako.ini` / `-m PLIK` (docs/interpreter.md §4.5), bez zależności.
//! Składnia: `klucz = wartość`, komentarze od `;` lub `#`, nagłówki `[sekcja]` są ignorowane.

/// Wczytana konfiguracja maszyny: pary klucz–wartość (klucze małymi literami).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Config {
    pub values: Vec<(String, String)>,
}

impl Config {
    pub fn parse(text: &str) -> Config {
        let mut values = Vec::new();
        for raw in text.lines() {
            let line = raw.split([';', '#']).next().unwrap_or("").trim();
            if line.is_empty() || line.starts_with('[') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                values.push((k.trim().to_lowercase(), v.trim().to_string()));
            }
        }
        Config { values }
    }

    /// Wartość klucza (ostatnie wystąpienie). Na razie używana tylko w testach.
    #[allow(dead_code)]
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
}
