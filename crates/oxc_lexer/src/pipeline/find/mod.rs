use oxc_simd::{Cpu, DynCpu, VecData128, cpu_multiversion};

mod avx2;
mod generic;
mod neon;
mod simd128;

#[cfg(test)]
mod tests;

pub(super) use {avx2::in_set_avx2, neon::in_set_neon, simd128::in_set_simd128};

use avx2::{bracket_bits_avx2, find_avx2, hits32_avx2};
use generic::{
    bracket_bits_generic, find_generic, hits32_generic, hits64_generic, len_before_generic,
};
use neon::{bracket_bits_neon, find_neon, hits32_neon, hits64_neon};
use simd128::{bracket_bits_simd128, find_simd128, hits32_simd128};

use crate::pipeline::source::Source;

/// Ordered for speed, pairing `(` with `)`, `[` with `{` and `]` with `}`.
/// See the comment on `any_of` in `avx2.rs`.
const BRACKET_BYTES: [u8; 6] = [b'(', b')', b'[', b'{', b']', b'}'];

/// ASCII bytes to look for, no two of which share a low nibble, so one table lookup finds them.
#[derive(Clone, Copy)]
pub(super) struct ByteSet<const N: usize> {
    needles: [u8; N],
    /// At each low nibble, the byte of the set which has it, or a byte with another low nibble.
    pub lut: VecData128,
}

impl<const N: usize> ByteSet<N> {
    pub(super) const fn new(needles: [u8; N]) -> Self {
        let mut lut = [0u8; 16];
        let mut slot = 0;
        while slot < 16 {
            lut[slot] = slot as u8 ^ 1;
            slot += 1;
        }
        let mut i = 0;
        while i < N {
            let slot = (needles[i] & 0x0f) as usize;
            assert!(needles[i].is_ascii(), "the bytes of a set must be ASCII");
            assert!(lut[slot] == slot as u8 ^ 1, "two bytes of a set share a low nibble");
            lut[slot] = needles[i];
            i += 1;
        }
        Self { needles, lut: VecData128::from_bytes(lut) }
    }

    pub(super) const fn contains(&self, byte: u8) -> bool {
        self.lut.as_bytes()[(byte & 0x0f) as usize] == byte
    }
}

/// Bytes which may open a literal or a comment in a source without JSX or HTML-like comments.
pub(super) const OPENERS: ByteSet<4> = ByteSet::new([b'"', b'\'', b'`', b'/']);

/// Bytes which may open a literal, a comment or an element in a source with JSX.
pub(super) const JSX_OPENERS: ByteSet<5> = ByteSet::new([b'"', b'\'', b'`', b'/', b'<']);

/// LF and CR.
pub(super) const NEWLINES: ByteSet<2> = ByteSet::new([b'\n', b'\r']);

/// First byte at or after `i` that is one of `needles`, or `src.len()`.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn find<const K: usize>(
    src: Source,
    i: usize,
    needles: [u8; K],
    cpu: impl Cpu,
) -> usize {
    find_set(src, i, &const { ByteSet::new([]) }, needles, cpu)
}

/// First byte at or after `i` that is in `set` or one of `more`, or `src.len()`.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn find_set<const N: usize, const K: usize>(
    src: Source,
    i: usize,
    set: &ByteSet<N>,
    more: [u8; K],
    cpu: impl Cpu,
) -> usize {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => find_avx2(src, i, set, more, cpu),
        DynCpu::Neon(cpu) => find_neon(src, i, set, more, cpu),
        DynCpu::Simd128(cpu) => find_simd128(src, i, set, more, cpu),
        DynCpu::Generic(_) => find_generic(src, i, set, more),
    }
}

/// Number of bytes of `window` before the first that is in `set` or one of `more`.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn len_before32<const N: usize, const K: usize>(
    window: &[u8; 32],
    set: &ByteSet<N>,
    more: [u8; K],
    cpu: impl Cpu,
) -> usize {
    match DynCpu::from(cpu) {
        DynCpu::Generic(_) => len_before_generic(window, set, more),
        _ => hits32(window, set, more, cpu).trailing_zeros() as usize,
    }
}

/// Number of bytes of `window` before the first that is in `set` or one of `more`.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn len_before64<const N: usize, const K: usize>(
    window: &[u8; 64],
    set: &ByteSet<N>,
    more: [u8; K],
    cpu: impl Cpu,
) -> usize {
    match DynCpu::from(cpu) {
        DynCpu::Generic(_) => len_before_generic(window, set, more),
        _ => hits64(window, set, more, cpu).trailing_zeros() as usize,
    }
}

/// Bits of the bytes of `window` that are in `set` or one of `more`. Bit `i` is for `window[i]`.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn hits32<const N: usize, const K: usize>(
    window: &[u8; 32],
    set: &ByteSet<N>,
    more: [u8; K],
    cpu: impl Cpu,
) -> u32 {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => hits32_avx2(window, set, more, cpu),
        DynCpu::Neon(cpu) => hits32_neon(window, set, more, cpu),
        DynCpu::Simd128(cpu) => hits32_simd128(window, set, more, cpu),
        DynCpu::Generic(_) => hits32_generic(window, set, more),
    }
}

/// Bits of the bytes of `window` that are in `set` or one of `more`. Bit `i` is for `window[i]`.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn hits64<const N: usize, const K: usize>(
    window: &[u8; 64],
    set: &ByteSet<N>,
    more: [u8; K],
    cpu: impl Cpu,
) -> u64 {
    match DynCpu::from(cpu) {
        DynCpu::Neon(cpu) => hits64_neon(window, set, more, cpu),
        DynCpu::Generic(_) => hits64_generic(window, set, more),
        _ => {
            let (halves, _) = window.as_chunks::<32>();
            let low = hits32(&halves[0], set, more, cpu);
            let high = hits32(&halves[1], set, more, cpu);
            u64::from(low) | (u64::from(high) << 32)
        }
    }
}

/// Bits of the 64 bytes at `base` that are brackets (`(){}[]`). Bit `i` is for byte `base + i`.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn bracket_bits(src: &[u8], base: usize, cpu: impl Cpu) -> u64 {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => bracket_bits_avx2(src, base, cpu),
        DynCpu::Neon(cpu) => bracket_bits_neon(src, base, cpu),
        DynCpu::Simd128(cpu) => bracket_bits_simd128(src, base, cpu),
        DynCpu::Generic(_) => bracket_bits_generic(src, base),
    }
}
