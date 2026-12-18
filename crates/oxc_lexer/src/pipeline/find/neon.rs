use oxc_simd::{Neon, Vec128, cpu_version};

use crate::pipeline::{chunk::mm64, source::Source};

use super::BRACKET_BYTES;

/// First byte at or after i that is one of needles, or src.len().
///
/// 16 bytes at a time, as a nibble mask is the cheapest way to find the first hit on Neon.
#[cpu_version(Neon)]
#[inline]
pub fn find_neon<const K: usize>(src: Source, i: usize, needles: [u8; K], cpu: Neon) -> usize {
    if K <= 4 {
        return scan(src, i, |w| any_of(Vec128::read_unaligned(src.window(w), cpu), needles), cpu);
    }
    // Past four needles, two nibble lookups beat a compare per needle.
    let [lo, hi] = nibble_luts(needles).map(|lut| Vec128::read_unaligned(&lut, cpu));
    scan(
        src,
        i,
        |w| {
            let v = Vec128::read_unaligned(src.window(w), cpu);
            let hits = lo.shuffle_u8s(v.and(0x0F)) & hi.shuffle_u8s(v.shr_u16::<4>().and(0x0F));
            hits.eq_u8(0).not()
        },
        cpu,
    )
}

/// Nibble tables that AND to nonzero exactly at the needles, a bit per distinct high nibble.
const fn nibble_luts<const K: usize>(needles: [u8; K]) -> [[u8; 16]; 2] {
    let (mut lo, mut hi, mut bits) = ([0u8; 16], [0u8; 16], 0);
    let mut k = 0;
    while k < K {
        let (l, h) = ((needles[k] & 0x0F) as usize, (needles[k] >> 4) as usize);
        if hi[h] == 0 {
            assert!(bits < 8, "more than 8 high nibbles");
            hi[h] = 1 << bits;
            bits += 1;
        }
        lo[l] |= hi[h];
        k += 1;
    }
    [lo, hi]
}

/// First byte at or after i that hits marks in the 16-byte window starting there, or src.len().
#[cpu_version(Neon)]
#[inline(always)]
fn scan(src: Source, mut i: usize, hits: impl Fn(usize) -> Vec128<Neon>, _cpu: Neon) -> usize {
    let n = src.len();
    if let Some(last) = n.checked_sub(16) {
        while i <= last {
            let m = hits(i).nibble_mask();
            if m != 0 {
                return i + (m.trailing_zeros() / 4) as usize;
            }
            i += 16;
        }
    }
    if i < n {
        // The last window reaches into the padding, so its nibbles past n are dropped.
        let m = hits(i).nibble_mask();
        let m = m & (u64::MAX >> (4 * (16 - (n - i))));
        if m != 0 {
            return i + (m.trailing_zeros() / 4) as usize;
        }
    }
    n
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
