//! Wejście i wyjście rdzenia interpretera: tylko traity, bez `std::io`
//! (docs/interpreter.md §4.4).

/// Bieżące symboliczne wyjście programu. NL to `\n`, `LINIA 0` to `\r`,
/// `STRONA` to `\x0c` [07 §8.1].
pub trait Output {
    fn put_str(&mut self, s: &str);

    /// Konsola operatora (monitor): komunikaty systemu, np. `ZMIEN SZPULE NA c - dd`, które nie
    /// należą do wydruku programu [09 §2.5, G 172–173]. Domyślnie ignorowane; interpreter i tak
    /// zapisuje je w [`Interp::console_text`].
    fn console(&mut self, _s: &str) {}
}

/// Bieżące symboliczne wejście programu (dane dla `CZYTAJ`).
pub trait Input {
    /// Następny wiersz danych bez NL; `None` = koniec danych (błąd `BK`, przyczyna 62).
    fn next_line(&mut self) -> Option<String>;
}

/// Wyjście w pamięci (testy, harness).
impl Output for String {
    fn put_str(&mut self, s: &str) {
        self.push_str(s);
    }
}

/// Wejście w pamięci: wiersze podanego tekstu.
#[derive(Clone, Debug, Default)]
pub struct StringInput {
    lines: std::collections::VecDeque<String>,
}

impl StringInput {
    pub fn new(text: &str) -> Self {
        StringInput {
            lines: text
                .lines()
                .map(|l| l.trim_end_matches('\r').to_string())
                .collect(),
        }
    }
}

impl Input for StringInput {
    fn next_line(&mut self) -> Option<String> {
        self.lines.pop_front()
    }
}
