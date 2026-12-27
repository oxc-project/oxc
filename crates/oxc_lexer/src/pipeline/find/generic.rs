use oxc_simd::cpu_version;

use crate::pipeline::{chunk::eqm, source::Source};

use super::ByteSet;

/// First byte at or after i that is in set or one of more, or src.len().
#[cpu_version(Generic)]
#[inline(always)]
pub fn find_generic<const N: usize, const K: usize>(
    src: Source,
    mut i: usize,
    set: &ByteSet<N>,
    more: [u8; K],
) -> usize {
    let n = src.len();
    if let Some(last) = n.checked_sub(8) {
        while i <= last {
            let m = hits8(u64::from_le_bytes(*src.window(i)), set, more);
            if m != 0 {
                return i + (m.trailing_zeros() >> 3) as usize;
            }
            i += 8;
        }
    }
    if i < n {
        // The last window reaches into the padding, so its bytes past n are dropped.
        let m = hits8(u64::from_le_bytes(*src.window(i)), set, more);
        let m = m & (u64::MAX >> (8 * (8 - (n - i))));
        if m != 0 {
            return i + (m.trailing_zeros() >> 3) as usize;
        }
    }
    n
}

/// The high bit of each byte of x that is in set or one of more.
#[cpu_version(Generic)]
#[inline(always)]
fn hits8<const N: usize, const K: usize>(x: u64, set: &ByteSet<N>, more: [u8; K]) -> u64 {
    let mut m = 0u64;
    for c in set.needles {
        m |= eqm(x, c);
    }
    for c in more {
        m |= eqm(x, c);
    }
    m
}

/// Number of bytes of `window` before the first that is in `set` or one of `more`.
#[cpu_version(Generic)]
#[inline(always)]
pub fn len_before_generic<const W: usize, const N: usize, const K: usize>(
    window: &[u8; W],
    set: &ByteSet<N>,
    more: [u8; K],
) -> usize {
    let (words, _) = window.as_chunks::<8>();
    for (i, word) in words.iter().enumerate() {
        let m = hits8(u64::from_le_bytes(*word), set, more);
        if m != 0 {
            return i * 8 + (m.trailing_zeros() >> 3) as usize;
        }
    }
    W
}

/// Bits of the bytes of `window` that are in `set` or one of `more`: bit `i` for `window[i]`.
#[cpu_version(Generic)]
#[inline(always)]
pub fn hits32_generic<const N: usize, const K: usize>(
    window: &[u8; 32],
    set: &ByteSet<N>,
    more: [u8; K],
) -> u32 {
    let mut out = 0u32;
    for (i, c) in window.iter().enumerate() {
        out |= u32::from(set.contains(*c) || more.contains(c)) << i;
    }
    out
}

/// Bits of the bytes of `window` that are in `set` or one of `more`: bit `i` for `window[i]`.
#[cpu_version(Generic)]
#[inline(always)]
pub fn hits64_generic<const N: usize, const K: usize>(
    window: &[u8; 64],
    set: &ByteSet<N>,
    more: [u8; K],
) -> u64 {
    let mut out = 0u64;
    let (words, _) = window.as_chunks::<8>();
    for (i, word) in words.iter().enumerate() {
        let hits = hits8(u64::from_le_bytes(*word), set, more);
        // The multiplication moves the bits, one in each byte, next to each other in the top byte.
        out |= ((hits >> 7).wrapping_mul(0x0102_0408_1020_4080) >> 56) << (i * 8);
    }
    out
}

/// Bits of the 64 bytes at `base` that are brackets (`(){}[]`): bit `i` for byte `base + i`.
#[cpu_version(Generic)]
#[inline]
pub fn bracket_bits_generic(src: &[u8], base: usize) -> u64 {
    let mut out = 0u64;
    for (i, &c) in src[base..base + 64].iter().enumerate() {
        if matches!(c, b'(' | b')' | b'[' | b']' | b'{' | b'}') {
            out |= 1u64 << i;
        }
    }
    out
}
