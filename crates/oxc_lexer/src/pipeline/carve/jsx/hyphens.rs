use oxc_simd::{Cpu, cpu_multiversion};

use crate::pipeline::{bitmap::Bitmaps, source::Source};

/// JSXIdentifier admits `-`, so `data-x` and `aria-label` are one name token
/// where JS would read three. Fuse every hyphen among the operator characters in the mask,
/// which starts at i, into the run before it: drop its token start and its op_char bit (so
/// coalesce cannot read it as an operator), plus the token start of the run that follows.
///
/// The mask only ever has bytes of names: no strings and no `{}` containers, so a hyphen
/// reached here is never a minus.
#[cpu_multiversion]
#[inline(never)]
pub(super) fn jsx_glue_hyphens(
    src: Source,
    bitmaps: &Bitmaps,
    i: usize,
    mut mask: u64,
    cpu: impl Cpu,
) {
    let Bitmaps { token_start, word, op_char, .. } = *bitmaps;
    while mask != 0 {
        let h = i + mask.trailing_zeros() as usize;
        mask &= mask - 1;
        if src[h] != b'-' {
            continue;
        }
        // A glued hyphen is no operator character any more.
        let is_glued = src[h - 1] == b'-' && !op_char.get(h - 1, cpu);
        if !word.get(h - 1, cpu) && !is_glued {
            continue;
        }
        token_start.clear(h, cpu);
        op_char.clear(h, cpu);
        if word.get(h + 1, cpu) {
            token_start.clear(h + 1, cpu);
        }
    }
}
