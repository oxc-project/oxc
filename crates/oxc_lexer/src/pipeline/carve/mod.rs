use std::cell::RefCell;

use oxc_simd::{Cpu, cpu_multiversion};

use crate::pipeline::lex::{Lex, LexState};

mod comments;
mod common;
mod js;
mod jsx;

pub(super) use common::{OPENER_BYTES, OPENER_MODULE_BYTES, Substitutions};
pub(super) use js::carve_js;
pub(super) use jsx::{JsxFrame, carve_jsx};

#[cpu_multiversion]
#[inline(never)]
pub fn carve(lex: Lex, state: &mut LexState, cpu: impl Cpu) {
    // Cut the handles to the source's blocks and a spare, so a marker past them panics.
    let blocks = lex.src.block_count() + 1;
    let bitmaps = lex.bitmaps.first(blocks);
    let lex = Lex { bitmaps: &bitmaps, kinds: lex.kinds.first(blocks * 64), ..lex };
    if lex.options.jsx {
        carve_jsx(lex, state, &mut Eager, cpu);
    } else {
        carve_js(lex, state, &mut Eager, cpu);
    }
}

/// How carve reaches planes which the Neon lex classifies only as carve gets to them.
pub(in crate::pipeline) trait Front {
    /// Whether planes past carve's position may be unclassified.
    const LAZY: bool;

    /// The next byte at or after i where carve stops outside substitutions, or None to search.
    fn next_stop(&mut self, i: usize) -> Option<usize>;

    /// Make the planes final through byte x, returning how far they are final, which is past x.
    fn ready(&mut self, x: usize) -> usize;

    /// Like ready through end, for the token s..end, whose inner blocks may be left unclassified.
    fn cover(&mut self, s: usize, end: usize);
}

/// Run f with the front's ready as the hook the TS forward scans call, if the front is lazy.
#[inline(always)]
pub(in crate::pipeline) fn with_ready<F: Front, R>(
    front: &mut F,
    f: impl FnOnce(Option<&dyn Fn(usize) -> usize>) -> R,
) -> R {
    let cell = RefCell::new(front);
    let ready = |x: usize| cell.borrow_mut().ready(x);
    f(F::LAZY.then_some(&ready as &dyn Fn(usize) -> usize))
}

/// Every plane classified before carve starts.
pub(in crate::pipeline) struct Eager;

impl Front for Eager {
    const LAZY: bool = false;

    #[inline(always)]
    fn next_stop(&mut self, _i: usize) -> Option<usize> {
        None
    }

    #[inline(always)]
    fn ready(&mut self, _x: usize) -> usize {
        usize::MAX
    }

    #[inline(always)]
    fn cover(&mut self, _s: usize, _end: usize) {}
}
