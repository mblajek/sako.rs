//! Kompilator SAKO → kod maszynowy ZAM-41, etap K3 (docs/kompilator.md).
//!
//! Program przechodzi tę samą analizę co w interpreterze ([`Interp::new`]: te same błędy
//! translacji), a generator ([`gen`]) tłumaczy zdania z postaci pośredniej na symboliczne
//! rozkazy ([`asm`]). Konsolidacja daje obraz pamięci ([`Image`]) i listing SAS. Wykonanie to
//! emulator procesora z dyspozytorem usług gospodarza ([`rt`]).
//!
//! Interpreter jest wzorcem: program obsługiwany przez kompilator musi dać ten sam wydruk
//! (harness `tests/compile_diff.rs`). Co K1 pomija, kończy się błędem
//! [`ErrorKind::Unsupported`](crate::interp::ErrorKind::Unsupported).

pub mod asm;
mod gen;
mod image_io;
pub mod rt;

pub use asm::{Image, Item, LabelId, Layout, Operand, Param, Program, RtError, Sym, CODE_BASE};
pub use rt::{run, run_host, run_machine, Host, Machine, RunConfig, Service, RT_BASE};

use crate::ast::Program as Ast;
use crate::interp::{Interp, RunError};

/// Tłumaczy program na obraz pamięci ZAM-41. Błędy analizy statycznej są takie same jak
/// w interpreterze, a zdanie lub działanie spoza K1 daje `ErrorKind::Unsupported`.
pub fn compile(prog: &Ast) -> Result<Image, RunError> {
    let interp = Interp::new(prog)?;
    let views = interp.k1_views();
    let start = interp.k1_start_chapter();
    let mut sym = gen::generate(prog, &views, start, interp.k1_start_number())?;
    sym.top = header_pao(prog);
    let mut img = sym.link()?;
    img.data = prog.data.clone();
    Ok(img)
}

/// Listing SAS programu bez konsolidacji (też dla programu, którego obraz nie mieści się w pamięci
/// adresowalnej): do diagnostyki rozmiaru kodu.
pub fn listing(prog: &Ast) -> Result<String, RunError> {
    let interp = Interp::new(prog)?;
    let views = interp.k1_views();
    let start = interp.k1_start_chapter();
    Ok(gen::generate(prog, &views, start, interp.k1_start_number())?.listing())
}

/// Pierwsze niedostępne słowo pamięci programu: `PAO : n` z czołówki [G 243, 10 §2.4, JL 47],
/// inaczej 0 (= granica adresu 15-bitowego, 32 768). Interpreter nie ogranicza pamięci, więc
/// czołówka `PAO` działa tylko w kompilatorze.
fn header_pao(prog: &Ast) -> u32 {
    for h in &prog.header {
        let t: String = h
            .text
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_uppercase();
        if let Some(n) = t.strip_prefix("PAO:") {
            if let Ok(n) = n.trim_end_matches('.').parse::<u32>() {
                return n;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests;
