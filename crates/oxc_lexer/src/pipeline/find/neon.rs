use oxc_simd::{Neon, Vec128, cpu_version};

use crate::pipeline::{
    chunk::{mm32, mm64},
    source::Source,
};

use super::{BRACKET_BYTES, ByteSet};

/// First byte at or after i that is in set or one of more, or src.len(), 16 bytes at a time.
#[cpu_version(Neon)]
#[inline]
pub fn find_neon<const N: usize, const K: usize>(
    src: Source,
    mut i: usize,
    set: &ByteSet<N>,
    more: [u8; K],
    cpu: Neon,
) -> usize {
    let n = src.len();
    if let Some(last) = n.checked_sub(16) {
        while i <= last {
            let m = hits(Vec128::read_unaligned(src.window(i), cpu), set, more).nibble_mask();
            if m != 0 {
                return i + (m.trailing_zeros() / 4) as usize;
            }
            i += 16;
        }
    }
    if i < n {
        // The last window reaches into the padding, so its nibbles past n are dropped.
        let m = hits(Vec128::read_unaligned(src.window(i), cpu), set, more).nibble_mask();
        let m = m & (u64::MAX >> (4 * (16 - (n - i))));
        if m != 0 {
            return i + (m.trailing_zeros() / 4) as usize;
        }
    }
    n
}

/// Bits of the bytes of `window` that are in `set` or one of `more`: bit `i` for `window[i]`.
#[cpu_version(Neon)]
#[inline(always)]
pub fn hits32_neon<const N: usize, const K: usize>(
    window: &[u8; 32],
    set: &ByteSet<N>,
    more: [u8; K],
    cpu: Neon,
) -> u32 {
    let (halves, _) = window.as_chunks::<16>();
    mm32(
        hits(Vec128::read_unaligned(&halves[0], cpu), set, more),
        hits(Vec128::read_unaligned(&halves[1], cpu), set, more),
    )
}

/// Bits of the bytes of `window` that are in `set` or one of `more`: bit `i` for `window[i]`.
#[cpu_version(Neon)]
#[inline(always)]
pub fn hits64_neon<const N: usize, const K: usize>(
    window: &[u8; 64],
    set: &ByteSet<N>,
    more: [u8; K],
    cpu: Neon,
) -> u64 {
    let (quarters, _) = window.as_chunks::<16>();
    mm64(
        hits(Vec128::read_unaligned(&quarters[0], cpu), set, more),
        hits(Vec128::read_unaligned(&quarters[1], cpu), set, more),
        hits(Vec128::read_unaligned(&quarters[2], cpu), set, more),
        hits(Vec128::read_unaligned(&quarters[3], cpu), set, more),
    )
}

/// Lanes of `v` which are in `set`.
#[cpu_version(Neon)]
#[inline(always)]
pub fn in_set_neon<const N: usize>(v: Vec128<Neon>, set: &ByteSet<N>) -> Vec128<Neon> {
    set.lut.read(v.cpu()).shuffle_u8s(v & 0x0f).eq_u8(v)
}

/// Lanes of `v` which are in `set` or one of `more`.
#[cpu_version(Neon)]
#[inline(always)]
fn hits<const N: usize, const K: usize>(
    v: Vec128<Neon>,
    set: &ByteSet<N>,
    more: [u8; K],
) -> Vec128<Neon> {
    let mut m = if N == 0 { Vec128::zero(v.cpu()) } else { in_set_neon(v, set) };
    for c in more {
        m |= v.eq_u8(c);
    }
    m
}

/// Bits of the 64 bytes at `base` that are brackets (`(){}[]`): bit `i` for byte `base + i`.
#[cpu_version(Neon)]
#[inline]
pub fn bracket_bits_neon(src: &[u8], base: usize, cpu: Neon) -> u64 {
    let (chunks, _) = src[base..base + 64].as_chunks::<16>();
    mm64(
        any_of(Vec128::read_unaligned(&chunks[0], cpu), BRACKET_BYTES),
        any_of(Vec128::read_unaligned(&chunks[1], cpu), BRACKET_BYTES),
        any_of(Vec128::read_unaligned(&chunks[2], cpu), BRACKET_BYTES),
        any_of(Vec128::read_unaligned(&chunks[3], cpu), BRACKET_BYTES),
    )
}

/// Lanes of `v` which equal any of `needles`.
///
/// The compares are OR-folded pairwise, level by level, so the tree stays shallow.
/// Needle order matters for speed, as it does for `any_of` in `avx2.rs`.
#[cpu_version(Neon)]
#[inline(always)]
fn any_of<const N: usize>(v: Vec128<Neon>, needles: [u8; N]) -> Vec128<Neon> {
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
