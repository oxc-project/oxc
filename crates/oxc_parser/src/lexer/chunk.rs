//! Byte searches shared by the comment, string literal and JSX scanners.
//! [`BASELINE`] uses the widest implementation available at compile time.

/// Find the first matching byte and its index. Read only complete chunks,
/// then check any remaining bytes individually.
#[expect(clippy::inline_always, reason = "specialize each search for its constant needles")]
#[inline(always)]
pub(super) fn find_first<const N: usize>(bytes: &[u8], needles: [u8; N]) -> Option<(usize, u8)> {
    let (chunks, tail) = bytes.as_chunks();
    let mut offset = 0;
    for chunk in chunks {
        if let Some(index) = BASELINE.find(chunk, needles).next() {
            return Some((offset + index, chunk[index]));
        }
        offset += chunk.len();
    }
    for (index, &byte) in tail.iter().enumerate() {
        if needles.contains(&byte) {
            return Some((offset + index, byte));
        }
    }
    None
}

/// Finds which bytes of a chunk of `LEN` bytes of source are any of a few byte values.
///
/// All bytes of the chunk are checked at once. A scanner can inspect every match
/// without restarting the search, or stop at the first one.
///
/// Each matcher is only compiled on the platforms which use it.
///
/// | Matcher   | Chunk    | Used on                                                 |
/// |-----------|----------|---------------------------------------------------------|
/// | `Neon`    | 16 bytes | 64-bit ARM                                              |
/// | `Avx2`    | 32 bytes | x86-64 with AVX2 (also detected for long comments)      |
/// | `Sse2`    | 16 bytes | x86-64, otherwise                                       |
/// | `Simd128` | 16 bytes | 32-bit WebAssembly built with `simd128`                 |
/// | `Swar`    | 8 bytes  | Everything else                                         |
pub(super) trait ChunkMatcher<const LEN: usize>: Copy {
    /// Indexes of the bytes of a chunk which matched, in ascending order.
    type Matches: Iterator<Item = usize>;

    /// Find the bytes of `chunk` which are any of `needles`.
    fn find<const N: usize>(self, chunk: &[u8; LEN], needles: [u8; N]) -> Self::Matches;
}

/// Indexes of the bytes of a chunk which matched, in ascending order.
///
/// Each byte has `1 << SHIFT` bits in `mask`. A match sets one bit per byte,
/// except on NEON where it sets a whole nibble. `KEEP` selects one bit per
/// matching byte when advancing the iterator.
pub(super) struct ByteMatches<const SHIFT: u32, const KEEP: u64 = { u64::MAX }> {
    mask: u64,
}

impl<const SHIFT: u32, const KEEP: u64> ByteMatches<SHIFT, KEEP> {
    /// Index of the first match if it comes before every match in `other`.
    /// The two searches must use disjoint needles on the same chunk.
    #[inline]
    pub(super) fn first_before(self, other: &Self) -> Option<usize> {
        debug_assert_eq!(self.mask & other.mask, 0);
        // Subtracting one sets all bits below the first match. Any remaining
        // set bits above it cannot be in the disjoint mask.
        if self.mask != 0 && other.mask & (self.mask - 1) == 0 {
            Some((self.mask.trailing_zeros() >> SHIFT) as usize)
        } else {
            None
        }
    }
}

impl<const SHIFT: u32, const KEEP: u64> Iterator for ByteMatches<SHIFT, KEEP> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        if self.mask == 0 {
            return None;
        }
        let index = (self.mask.trailing_zeros() >> SHIFT) as usize;
        // Clear the lowest bit and any redundant bits. Scanners looking
        // only for the first match need neither operation.
        self.mask = (self.mask & (self.mask - 1)) & KEEP;
        Some(index)
    }
}

/// The matcher which this build can use without checking what the CPU supports.
#[cfg(all(target_arch = "aarch64", target_feature = "neon", target_endian = "little"))]
pub(super) const BASELINE: Neon = Neon(());
#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
pub(super) const BASELINE: Avx2 = Avx2(());
#[cfg(all(target_arch = "x86_64", target_feature = "sse2", not(target_feature = "avx2")))]
pub(super) const BASELINE: Sse2 = Sse2(());
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) const BASELINE: Simd128 = Simd128(());
#[cfg(not(any(
    all(target_arch = "aarch64", target_feature = "neon", target_endian = "little"),
    all(target_arch = "x86_64", target_feature = "sse2"),
    all(target_arch = "wasm32", target_feature = "simd128"),
)))]
pub(super) const BASELINE: Swar = Swar;

/// Checks 16 bytes at once with NEON instructions.
#[cfg(all(target_arch = "aarch64", target_feature = "neon", target_endian = "little"))]
#[derive(Clone, Copy)]
pub(super) struct Neon(());

#[cfg(all(target_arch = "aarch64", target_feature = "neon", target_endian = "little"))]
impl ChunkMatcher<16> for Neon {
    type Matches = ByteMatches<2, 0x1111_1111_1111_1111>;

    #[inline(always)]
    fn find<const N: usize>(self, chunk: &[u8; 16], needles: [u8; N]) -> Self::Matches {
        use std::arch::aarch64::{
            vandq_u8, vceqq_u8, vdupq_n_u8, vget_lane_u64, vld1q_u8, vorrq_u8, vqtbl1q_u8,
            vreinterpret_u64_u8, vreinterpretq_u16_u8, vshrn_n_u16,
        };

        // When the low nibbles are distinct, each byte has at most one candidate
        // to compare with. The compiler folds this table for the constant needles
        // used by the string, comment and JSX scanners.
        #[inline]
        fn lookup_table<const N: usize>(needles: [u8; N]) -> Option<[u8; 16]> {
            // Fill unused slots with a needle. Its low nibble differs from
            // those slots, so a byte selecting one of them can never match.
            let mut table = [*needles.first()?; 16];
            let mut used = 0u16;
            for byte in needles {
                let index = byte & 15;
                if used & (1 << index) != 0 {
                    return None;
                }
                used |= 1 << index;
                table[index as usize] = byte;
            }
            Some(table)
        }

        // SAFETY: NEON is enabled. Both `chunk` and `table` have 16 bytes,
        // the size of each unaligned load.
        let mask = unsafe {
            let bytes = vld1q_u8(chunk.as_ptr());
            let matches = if N > 2
                && let Some(table) = lookup_table(needles)
            {
                let indices = vandq_u8(bytes, vdupq_n_u8(15));
                vceqq_u8(bytes, vqtbl1q_u8(vld1q_u8(table.as_ptr()), indices))
            } else {
                let mut matches = vdupq_n_u8(0);
                for needle in needles {
                    matches = vorrq_u8(matches, vceqq_u8(bytes, vdupq_n_u8(needle)));
                }
                matches
            };
            // Narrow the 16 comparison results to one nibble each in a `u64`.
            let nibbles = vshrn_n_u16::<4>(vreinterpretq_u16_u8(matches));
            vget_lane_u64::<0>(vreinterpret_u64_u8(nibbles))
        };
        ByteMatches { mask }
    }
}

/// Checks 16 bytes at once with SSE2 instructions.
#[cfg(all(target_arch = "x86_64", target_feature = "sse2", not(target_feature = "avx2")))]
#[derive(Clone, Copy)]
pub(super) struct Sse2(());

#[cfg(all(target_arch = "x86_64", target_feature = "sse2", not(target_feature = "avx2")))]
impl ChunkMatcher<16> for Sse2 {
    type Matches = ByteMatches<0>;

    #[inline(always)]
    fn find<const N: usize>(self, chunk: &[u8; 16], needles: [u8; N]) -> Self::Matches {
        use std::arch::x86_64::{
            __m128i, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_movemask_epi8, _mm_or_si128,
            _mm_set1_epi8, _mm_setzero_si128,
        };

        // SAFETY: `Sse2` is only compiled if SSE2 is enabled, so the intrinsics are available.
        // `chunk` is 16 bytes, which is what `_mm_loadu_si128` reads. It does not require
        // the pointer to be aligned.
        let mask = unsafe {
            #[expect(clippy::cast_ptr_alignment)]
            let bytes = _mm_loadu_si128(chunk.as_ptr().cast::<__m128i>());
            let mut matches = _mm_setzero_si128();
            for needle in needles {
                #[expect(clippy::cast_possible_wrap)]
                let needle = _mm_set1_epi8(needle as i8);
                matches = _mm_or_si128(matches, _mm_cmpeq_epi8(bytes, needle));
            }
            // Top bit of each byte of `matches`. The mask is 16 bits, so is not negative.
            #[expect(clippy::cast_sign_loss)]
            let mask = _mm_movemask_epi8(matches) as u32;
            mask
        };
        ByteMatches { mask: u64::from(mask) }
    }
}

/// Checks 32 bytes at once with AVX2 instructions.
///
/// An `Avx2` only exists if the CPU supports AVX2. Code which uses it must be compiled
/// with AVX2 enabled, or it is very slow, as the intrinsics are not inlined.
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
pub(super) struct Avx2(());

#[cfg(target_arch = "x86_64")]
impl Avx2 {
    /// Returns an `Avx2` if the CPU supports AVX2.
    /// What the CPU supports is only looked up once. After that, this is a load and a test.
    #[cfg(not(target_feature = "avx2"))]
    #[inline]
    pub(super) fn detect() -> Option<Self> {
        if std::arch::is_x86_feature_detected!("avx2") { Some(Self(())) } else { None }
    }
}

#[cfg(target_arch = "x86_64")]
impl ChunkMatcher<32> for Avx2 {
    type Matches = ByteMatches<0>;

    #[inline(always)]
    fn find<const N: usize>(self, chunk: &[u8; 32], needles: [u8; N]) -> Self::Matches {
        use std::arch::x86_64::{
            __m256i, _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_movemask_epi8, _mm256_or_si256,
            _mm256_set1_epi8, _mm256_setzero_si256,
        };

        // SAFETY: `Avx2` only exists if the CPU supports AVX2, so the intrinsics are available.
        // `chunk` is 32 bytes, which is what `_mm256_loadu_si256` reads. It does not require
        // the pointer to be aligned.
        let mask = unsafe {
            #[expect(clippy::cast_ptr_alignment)]
            let bytes = _mm256_loadu_si256(chunk.as_ptr().cast::<__m256i>());
            let mut matches = _mm256_setzero_si256();
            for needle in needles {
                #[expect(clippy::cast_possible_wrap)]
                let needle = _mm256_set1_epi8(needle as i8);
                matches = _mm256_or_si256(matches, _mm256_cmpeq_epi8(bytes, needle));
            }
            // Top bit of each byte of `matches`. Cast to `u32` keeps all 32 bits.
            #[expect(clippy::cast_sign_loss)]
            let mask = _mm256_movemask_epi8(matches) as u32;
            mask
        };
        ByteMatches { mask: u64::from(mask) }
    }
}

/// Checks 16 bytes at once with WebAssembly SIMD instructions.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[derive(Clone, Copy)]
pub(super) struct Simd128(());

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
impl ChunkMatcher<16> for Simd128 {
    type Matches = ByteMatches<0>;

    #[inline(always)]
    fn find<const N: usize>(self, chunk: &[u8; 16], needles: [u8; N]) -> Self::Matches {
        use std::arch::wasm32::{u8x16_bitmask, u8x16_eq, u8x16_splat, v128, v128_load, v128_or};

        // SAFETY: `Simd128` is only compiled if `simd128` is enabled, so the intrinsics
        // are available. `chunk` is 16 bytes, which is what `v128_load` reads. It does not
        // require the pointer to be aligned.
        let mask = unsafe {
            #[expect(clippy::cast_ptr_alignment)]
            let bytes = v128_load(chunk.as_ptr().cast::<v128>());
            let mut matches = u8x16_splat(0);
            for needle in needles {
                matches = v128_or(matches, u8x16_eq(bytes, u8x16_splat(needle)));
            }
            // Top bit of each byte of `matches`
            u8x16_bitmask(matches)
        };
        ByteMatches { mask: u64::from(mask) }
    }
}

/// Checks 8 bytes at once with integer arithmetic.
#[cfg(not(any(
    all(target_arch = "aarch64", target_feature = "neon", target_endian = "little"),
    all(target_arch = "x86_64", target_feature = "sse2"),
    all(target_arch = "wasm32", target_feature = "simd128"),
)))]
#[derive(Clone, Copy)]
pub(super) struct Swar;

#[cfg(not(any(
    all(target_arch = "aarch64", target_feature = "neon", target_endian = "little"),
    all(target_arch = "x86_64", target_feature = "sse2"),
    all(target_arch = "wasm32", target_feature = "simd128"),
)))]
impl ChunkMatcher<8> for Swar {
    type Matches = ByteMatches<3>;

    #[inline]
    fn find<const N: usize>(self, chunk: &[u8; 8], needles: [u8; N]) -> Self::Matches {
        /// The lower 7 bits of each byte of a chunk.
        const LOW_7_BITS: u64 = u64::from_ne_bytes([0x7F; 8]);
        /// The top bit of each byte of a chunk.
        const TOP_BITS: u64 = u64::from_ne_bytes([0x80; 8]);

        // Little-endian, so that lower bits are for earlier bytes
        let bytes = u64::from_le_bytes(*chunk);
        // Top bit of each byte is set if that byte of `chunk` is none of `needles`
        let mut differs = TOP_BITS;
        for needle in needles {
            let diff = bytes ^ u64::from_ne_bytes([needle; 8]);
            // Adding `0x7F` to the lower 7 bits of a byte sets its top bit if any of them is set,
            // and does not carry into the next byte
            differs &= ((diff & LOW_7_BITS) + LOW_7_BITS) | diff;
        }
        ByteMatches { mask: !differs & TOP_BITS }
    }
}
