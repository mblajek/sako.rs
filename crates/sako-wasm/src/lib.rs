//! Interpreter SAKO w przeglądarce (docs/interpreter.md §4.4, M5).
//!
//! Interfejs `extern "C"` bez `wasm-bindgen`: JS alokuje bufory w pamięci modułu
//! (`sako_alloc`), kopiuje do nich teksty UTF-8, wywołuje `sako_run` i odczytuje wynik
//! (JSON UTF-8) spod zwróconego wskaźnika i długości z `sako_result_len`. Wynik zwalnia
//! `sako_free`. Moduł jest jednowątkowy; przerwanie długiego programu to zadanie
//! Web Workera (`worker.terminate()`) oraz limit kroków.

use sako::interp::{
    ErrorKind, Interp, Output, RunError, StringInput, Termination, DEFAULT_MAX_STEPS,
    MAX_DRUM_WORDS,
};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Długość ostatnio zwróconego wyniku `sako_run`.
static RESULT_LEN: AtomicUsize = AtomicUsize::new(0);

/// Domyślny limit wydruku w bajtach (1 MB): pętla z `TEKST` nie może rozdąć pamięci modułu,
/// a `out.textContent` strony nie ma się zawiesić na setkach MB [docs/interpreter.md §4.4].
pub const DEFAULT_MAX_OUTPUT: usize = 1 << 20;

/// Wyjście z limitem: po przekroczeniu reszta jest odrzucana (program liczy dalej do limitu kroków,
/// ale pamięć nie rośnie), a `exceeded` zamienia wynik na błąd `limit-wyjscia`.
struct LimitedOutput {
    buf: String,
    limit: usize,
    exceeded: bool,
}

impl Output for LimitedOutput {
    fn put_str(&mut self, s: &str) {
        if self.exceeded {
            return;
        }
        let room = self.limit - self.buf.len();
        if s.len() <= room {
            self.buf.push_str(s);
        } else {
            let mut cut = room;
            while !s.is_char_boundary(cut) {
                cut -= 1;
            }
            self.buf.push_str(&s[..cut]);
            self.exceeded = true;
        }
    }
}

/// Bit 0 flag `sako_run`: tryb POST MORTEM [10 §3.4].
pub const FLAG_POSTMORTEM: u32 = 1;

/// Alokuje `len` bajtów w pamięci modułu; zwalnia `sako_free(ptr, len)`.
#[no_mangle]
pub extern "C" fn sako_alloc(len: usize) -> *mut u8 {
    let mut v = vec![0u8; len.max(1)];
    v.truncate(len);
    v.shrink_to_fit();
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Zwalnia bufor z `sako_alloc` lub wynik `sako_run` (ta sama długość).
///
/// # Safety
/// `ptr` i `len` muszą pochodzić z jednego wywołania `sako_alloc`/`sako_run`.
#[no_mangle]
pub unsafe extern "C" fn sako_free(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        drop(Vec::from_raw_parts(ptr, len, len));
    }
}

/// Długość wyniku ostatniego `sako_run` w bajtach.
#[no_mangle]
pub extern "C" fn sako_result_len() -> usize {
    RESULT_LEN.load(Ordering::Relaxed)
}

/// Wersja interpretera (tekst UTF-8; długość z `sako_result_len`).
#[no_mangle]
pub extern "C" fn sako_version() -> *mut u8 {
    leak(sako::VERSION.as_bytes().to_vec())
}

/// Uruchamia program. Wskaźniki+długości to teksty UTF-8: źródło, dane dla `CZYTAJ`,
/// lista kluczy (np. `1,5,7`, jak `parse_key_list`). `max_steps` 0 = domyślny limit,
/// `drum_words` 0 = domyślny bęben, `max_output` 0 = [`DEFAULT_MAX_OUTPUT`] (limit wydruku w bajtach). Zwraca wskaźnik do JSON-a (długość: `sako_result_len`).
///
/// # Safety
/// Każda para wskaźnik+długość musi opisywać poprawny, odczytywalny bufor
/// (długość 0 dopuszcza dowolny wskaźnik).
#[no_mangle]
pub unsafe extern "C" fn sako_run(
    src: *const u8,
    src_len: usize,
    data: *const u8,
    data_len: usize,
    keys: *const u8,
    keys_len: usize,
    max_steps: u32,
    drum_words: u32,
    flags: u32,
    max_output: u32,
) -> *mut u8 {
    let text = |p: *const u8, n: usize| -> String {
        if n == 0 {
            String::new()
        } else {
            String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned()
        }
    };
    let json = run_to_json(
        &text(src, src_len),
        &text(data, data_len),
        &text(keys, keys_len),
        max_steps,
        drum_words,
        flags,
        max_output,
    );
    leak(json.into_bytes())
}

fn leak(mut v: Vec<u8>) -> *mut u8 {
    v.shrink_to_fit();
    RESULT_LEN.store(v.len(), Ordering::Relaxed);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Część bezpieczna: wynik jako JSON
/// `{"ok":bool,"output":"…","console":"…" (komunikaty konsoli operatora),"termination":"…"|null,"error":null|{"phase","kind","code","line","message"},"soft":[{"code","line"}],"version":"…"}`.
pub fn run_to_json(
    source: &str,
    data: &str,
    keys: &str,
    max_steps: u32,
    drum_words: u32,
    flags: u32,
    max_output: u32,
) -> String {
    let mut out = LimitedOutput {
        buf: String::new(),
        limit: if max_output == 0 {
            DEFAULT_MAX_OUTPUT
        } else {
            max_output as usize
        },
        exceeded: false,
    };
    let mut soft: Vec<(&'static str, u32)> = Vec::new();
    let mut console = String::new();
    let result = execute(
        source,
        data,
        keys,
        max_steps,
        drum_words,
        flags,
        &mut out,
        &mut soft,
        &mut console,
    );
    let result = if out.exceeded {
        Err((
            "wykonanie",
            RunError {
                kind: ErrorKind::Program,
                code: None,
                line: 0,
                message: format!(
                    "wydruk przekracza limit {} bajtów (wynik skrócony)",
                    out.limit
                ),
            },
        ))
    } else {
        result
    };
    let mut j = String::from("{");
    match &result {
        Ok(t) => j.push_str(&format!(
            "\"ok\":true,\"termination\":{},\"error\":null",
            jstr(&describe(t))
        )),
        Err((phase, e)) => {
            let kind = match e.kind {
                _ if out.exceeded => "limit-wyjscia",
                ErrorKind::Unsupported => "nieobslugiwane",
                ErrorKind::Program => "program",
                ErrorKind::StepLimit => "limit-krokow",
            };
            let code = e.code.map_or("null".to_string(), jstr);
            j.push_str(&format!(
                "\"ok\":false,\"termination\":null,\"error\":{{\"phase\":{},\"kind\":\"{}\",\"code\":{},\"line\":{},\"message\":{}}}",
                jstr(phase), kind, code, e.line, jstr(&e.message)
            ));
        }
    }
    j.push_str(&format!(
        ",\"output\":{},\"console\":{},\"soft\":[",
        jstr(&out.buf),
        jstr(&console)
    ));
    for (i, (c, l)) in soft.iter().enumerate() {
        if i > 0 {
            j.push(',');
        }
        j.push_str(&format!("{{\"code\":{},\"line\":{}}}", jstr(c), l));
    }
    j.push_str(&format!("],\"version\":{}}}", jstr(sako::VERSION)));
    j
}

fn describe(t: &Termination) -> String {
    match t {
        Termination::Stop(Some(l)) => format!("STOP {l}"),
        Termination::Stop(None) => "STOP".into(),
        Termination::Koniec => "KONIEC".into(),
        Termination::EndOfText => "koniec tekstu programu".into(),
    }
}

/// To samo, co robi CLI: parsowanie, `Interp::new`, bęben, POST MORTEM, klucze, dane
/// (dane po `DANE` w programie mają pierwszeństwo przed polem danych) [§4.5].
#[allow(clippy::too_many_arguments)]
fn execute(
    source: &str,
    data: &str,
    keys: &str,
    max_steps: u32,
    drum_words: u32,
    flags: u32,
    out: &mut LimitedOutput,
    soft: &mut Vec<(&'static str, u32)>,
    console: &mut String,
) -> Result<Termination, (&'static str, RunError)> {
    let call_err = |m: String| {
        (
            "wywolanie",
            RunError {
                kind: ErrorKind::Program,
                code: None,
                line: 0,
                message: m,
            },
        )
    };
    let key_list =
        sako::interp::parse_key_list(keys).map_err(|m| call_err(format!("klucze: {m}")))?;
    let program = sako::parser::parse_program(source).map_err(|e| {
        (
            "translacja",
            RunError {
                kind: ErrorKind::Program,
                code: None,
                line: e.position().0,
                message: e.to_string(),
            },
        )
    })?;
    let mut interp = Interp::new(&program).map_err(|e| ("translacja", e))?;
    interp.set_max_steps(if max_steps == 0 {
        DEFAULT_MAX_STEPS
    } else {
        u64::from(max_steps)
    });
    if drum_words as usize > MAX_DRUM_WORDS {
        return Err(call_err(format!(
            "zła pojemność bębna {drum_words} (największa: {MAX_DRUM_WORDS} słów)"
        )));
    }
    if drum_words > 0 {
        interp.set_drum_size(drum_words as usize);
    }
    interp.set_postmortem(flags & FLAG_POSTMORTEM != 0);
    interp.set_default_keys(&key_list);
    let mut input = StringInput::new(program.data.as_deref().unwrap_or(data));
    let res = interp.run(&mut input, out);
    console.push_str(interp.console_text());
    soft.extend(interp.soft_errors().iter().map(|s| (s.code, s.line)));
    res.map_err(|e| ("wykonanie", e))
}

/// Łańcuch JSON w cudzysłowie.
fn jstr(s: &str) -> String {
    let mut r = String::with_capacity(s.len() + 2);
    r.push('"');
    for c in s.chars() {
        match c {
            '"' => r.push_str("\\\""),
            '\\' => r.push_str("\\\\"),
            '\n' => r.push_str("\\n"),
            '\r' => r.push_str("\\r"),
            '\t' => r.push_str("\\t"),
            c if (c as u32) < 0x20 => r.push_str(&format!("\\u{:04x}", c as u32)),
            c => r.push(c),
        }
    }
    r.push('"');
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: &str = "p:sako,program,zako;\nt:x.\ntranslacja\nrozdzial:0\nblok(0):a\n1)czytaj:a\ntekst:\na=\ndrukuj(4.5):a\nstop 1\nkoniec:0\n";

    #[test]
    fn runs_program() {
        let j = run_to_json(P, "2\n", "", 0, 0, 0, 0);
        assert!(
            j.starts_with("{\"ok\":true,\"termination\":\"STOP 1\""),
            "{j}"
        );
        assert!(j.contains("a=   +2.0"), "{j}");
    }

    #[test]
    fn translation_error_has_line() {
        let j = run_to_json(
            "p:sako,program,zako;\nrozdzial:0\n@@@\n",
            "",
            "",
            0,
            0,
            0,
            0,
        );
        assert!(
            j.contains("\"ok\":false") && j.contains("\"phase\":\"translacja\""),
            "{j}"
        );
    }

    #[test]
    fn runtime_error_bk() {
        let j = run_to_json(P, "", "", 0, 0, 0, 0);
        assert!(
            j.contains("\"phase\":\"wykonanie\"") && j.contains("\"code\":\"BK\""),
            "{j}"
        );
    }

    // docs/interpreter.md §4.4: limit wydruku; wynik skrócony, osobny rodzaj błędu.
    #[test]
    fn output_limit() {
        let src = "p:sako,program,zako;\nt:x.\ntranslacja\nrozdzial:0\n1)tekst:\nżżżżżżżżżż\nskocz do 1\nkoniec:0\n";
        let j = run_to_json(src, "", "", 100_000, 0, 0, 1001);
        assert!(
            j.contains("\"kind\":\"limit-wyjscia\""),
            "{}",
            &j[..200.min(j.len())]
        );
        assert!(j.len() < 4000, "{}", j.len());
        // Bez limitu przekroczonego: zwykły wynik.
        let j = run_to_json(P, "2\n", "", 0, 0, 0, 1001);
        assert!(j.starts_with("{\"ok\":true"), "{j}");
    }

    #[test]
    fn zmien_message_goes_to_console_field() {
        let src = "p:sako,program,zako;\nt:x.\ntranslacja\nrozdzial:0\nOTWORZ 0 : AAAA\nZAMKNIJ (S) 0\nZMIEN 0\nkoniec:0\n";
        let j = run_to_json(src, "", "", 0, 0, 0, 0);
        assert!(
            j.contains("\"console\":\"ZMIEN SZPULE NA 1 - 00\\n\""),
            "{j}"
        );
        assert!(j.contains("\"output\":\"\""), "{j}");
    }

    #[test]
    fn drum_too_big() {
        let j = run_to_json(P, "2\n", "", 0, u32::MAX, 0, 0);
        assert!(j.contains("\"phase\":\"wywolanie\""), "{j}");
    }

    #[test]
    fn json_escape() {
        assert_eq!(jstr("a\"\\\n\x0c"), "\"a\\\"\\\\\\n\\u000c\"");
    }

    #[test]
    fn alloc_roundtrip() {
        let p = sako_alloc(5);
        unsafe { sako_free(p, 5) };
    }
}
