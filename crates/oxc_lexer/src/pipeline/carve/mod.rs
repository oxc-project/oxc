use oxc_simd::{Cpu, cpu_multiversion};

use crate::pipeline::{
    bitmap::SPARE_BLOCKS,
    lex::{Lex, LexState},
};

mod comments;
mod common;
mod js;
mod jsx;
mod openers;

pub(super) use comments::{html_close_comment_at, html_open_comment_at};
pub(super) use common::Substitutions;
use js::carve_js;
pub(super) use jsx::JsxFrame;
use jsx::carve_jsx;

#[cpu_multiversion]
#[inline(never)]
pub fn carve(lex: Lex, state: &mut LexState, cpu: impl Cpu) {
    // Cut the handles to the source's blocks and the spare ones, so a marker past them panics.
    let blocks = lex.src.block_count() + SPARE_BLOCKS;
    let bitmaps = lex.bitmaps.first(blocks);
    let lex = Lex { bitmaps: &bitmaps, kinds: lex.kinds.first(blocks * 64), ..lex };
    if lex.options.jsx {
        carve_jsx(lex, state, cpu);
    } else {
        carve_js(lex, state, cpu);
    }
}
