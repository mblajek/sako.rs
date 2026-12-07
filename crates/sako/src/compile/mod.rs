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
    let mut img = gen::generate(prog, &views, start, interp.k1_start_number())?.link()?;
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

#[cfg(test)]
mod tests;
