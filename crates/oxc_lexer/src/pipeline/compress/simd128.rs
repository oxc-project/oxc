use oxc_simd::{Simd128, Vec128, Vec256, cpu_version};
use oxc_span::Span;

use crate::token::tk;

use crate::pipeline::{chunk::movemask64, lanes::Lanes};

use super::common::{emit_value, invalid_diags};

#[cpu_version(Simd128)]
pub(super) fn lanes_post_simd128(
    src: &[u8],
    kinds: &[u8],
    spans: &[Span],
    src_len: u32,
    lanes: &mut Lanes,
    cpu: Simd128,
) {
    // Invalid kinds are tracked alongside the value sweep, and only diagnosed if any are seen.
    let m = kinds.len();
    let spans = &spans[..m];
    let mut inv = Vec128::zero(cpu);
    let mut i = 0usize;
    while i + 64 <= m {
        let v0 = Vec128::read_unaligned(kinds[i..].first_chunk::<16>().unwrap(), cpu);
        let v1 = Vec128::read_unaligned(kinds[i + 16..].first_chunk::<16>().unwrap(), cpu);
        let v2 = Vec128::read_unaligned(kinds[i + 32..].first_chunk::<16>().unwrap(), cpu);
        let v3 = Vec128::read_unaligned(kinds[i + 48..].first_chunk::<16>().unwrap(), cpu);
        inv |= (v0.eq_u8(tk!(Invalid)) | v1.eq_u8(tk!(Invalid)))
            | (v2.eq_u8(tk!(Invalid)) | v3.eq_u8(tk!(Invalid)));
        let mut mask = movemask64(hits(v0), hits(v1), hits(v2), hits(v3));
        while mask != 0 {
            emit_value(src, kinds, spans, i + mask.trailing_zeros() as usize, lanes, cpu);
            mask &= mask - 1;
        }
        i += 64;
    }
    let mut inv_dirty = !inv.is_zero();
    while i < m {
        // The last kinds, padded with Eof, which is neither a value nor invalid.
        let mut tail = [tk!(Eof); 32];
        let rem = (m - i).min(32);
        tail[..rem].copy_from_slice(&kinds[i..i + rem]);
        let v = Vec256::read_unaligned(&tail, cpu);
        let (v0, v1) = v.into_halves();
        let mut mask = Vec256::from_halves(hits(v0), hits(v1)).movemask();
        inv_dirty |= v.eq_u8(tk!(Invalid)).movemask() != 0;
        while mask != 0 {
            emit_value(src, kinds, spans, i + mask.trailing_zeros() as usize, lanes, cpu);
            mask &= mask - 1;
        }
        i += 32;
    }
    if inv_dirty {
        invalid_diags(src, kinds, spans, src_len, lanes);
    }
}

/// Get a mask of the bytes of `v` which are token kinds that [`emit_value`] handles.
#[cpu_version(Simd128)]
#[inline(always)]
fn hits(v: Vec128<Simd128>) -> Vec128<Simd128> {
    (v.eq_u8(tk!(Number)) | v.eq_u8(tk!(BigInt)))
        | (v.eq_u8(tk!(IdentEscaped)) | v.eq_u8(tk!(PrivateIdentEscaped)))
}
