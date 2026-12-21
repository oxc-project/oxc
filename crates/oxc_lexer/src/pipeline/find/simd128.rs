use oxc_simd::{Simd128, Vec128, Vec256, cpu_version};

use crate::pipeline::{chunk::movemask64, source::Source};

use super::BRACKET_BYTES;

/// First byte at or after i that is one of needles, or src.len(), 32 bytes at a time like AVX2.
#[cpu_version(Simd128)]
#[inline]
pub fn find_simd128<const K: usize>(
    src: Source,
    mut i: usize,
    needles: [u8; K],
    cpu: Simd128,
) -> usize {
    let n = src.len();
    if let Some(last) = n.checked_sub(32) {
        while i <= last {
            let m = any_of256(Vec256::read_unaligned(src.window(i), cpu), needles).movemask();
            if m != 0 {
                return i + m.trailing_zeros() as usize;
            }
            i += 32;
        }
    }
    if i < n {
        // The last window reaches into the padding, so its bits past n are dropped.
        let m = any_of256(Vec256::read_unaligned(src.window(i), cpu), needles).movemask();
        let m = m & (u32::MAX >> (32 - (n - i)));
        if m != 0 {
            return i + m.trailing_zeros() as usize;
        }
    }
    n
}

/// Bits of the 64 bytes at `base` that are brackets (`(){}[]`): bit `i` for byte `base + i`.
#[cpu_version(Simd128)]
#[inline]
pub fn bracket_bits_simd128(src: &[u8], base: usize, cpu: Simd128) -> u64 {
    let (chunks, _) = src[base..base + 64].as_chunks::<16>();
    movemask64(
        any_of(Vec128::read_unaligned(&chunks[0], cpu), BRACKET_BYTES),
        any_of(Vec128::read_unaligned(&chunks[1], cpu), BRACKET_BYTES),
        any_of(Vec128::read_unaligned(&chunks[2], cpu), BRACKET_BYTES),
        any_of(Vec128::read_unaligned(&chunks[3], cpu), BRACKET_BYTES),
    )
}

/// [`any_of`] for both halves of `v`.
#[cpu_version(Simd128)]
#[inline(always)]
fn any_of256<const N: usize>(v: Vec256<Simd128>, needles: [u8; N]) -> Vec256<Simd128> {
    let (lo, hi) = v.into_halves();
    Vec256::from_halves(any_of(lo, needles), any_of(hi, needles))
}

/// Lanes of `v` which equal any of `needles`, OR-folded pairwise as `any_of` in `avx2.rs`.
#[cpu_version(Simd128)]
#[inline(always)]
fn any_of<const N: usize>(v: Vec128<Simd128>, needles: [u8; N]) -> Vec128<Simd128> {
    let mut m = [Vec128::zero(v.cpu()); N];
    for (slot, c) in m.iter_mut().zip(needles) {
        *slot = v.eq_u8(c);
    }
    let mut len = N;
    while len > 1 {
        let half = len / 2;
        for j in 0..half {
            m[j] = m[2 * j] | m[2 * j + 1];
        }
        if len % 2 == 1 {
            m[half] = m[len - 1];
        }
        len = half + len % 2;
    }
    m[0]
}
