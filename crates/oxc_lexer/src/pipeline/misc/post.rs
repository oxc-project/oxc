use oxc_simd::{Cpu, cpu_multiversion};

use crate::token::{KW_KIND_BASE, TokenKind, tk};

use crate::pipeline::lex::Lex;

/// Join each of the escapes that continues an identifier to it. The others are in a literal.
#[cpu_multiversion]
#[inline]
pub fn misc_post(lex: Lex, joined_escapes: &[u32], cpu: impl Cpu) {
    let Lex { bitmaps, kinds, .. } = lex;
    let token_start = bitmaps.token_start;
    for p in joined_escapes.iter().map(|p| *p as usize) {
        if !token_start.get(p, cpu) {
            continue;
        }
        let Some(tt) = token_start.prev1(p, cpu) else { continue };
        let k = kinds.get(tt);
        if k == tk!(Ident) || k >= KW_KIND_BASE {
            kinds.set(tt, TokenKind::IdentEscaped);
            token_start.clear(p, cpu);
        }
    }
}
