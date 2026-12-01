//! Count the UTF-16 code units of UTF-8 text, with SIMD if the CPU supports it.
//!
//! A character takes 1 UTF-16 code unit, or 2 if it takes 4 UTF-8 bytes. So the count is the
//! number of bytes that start a character (all bytes except `0b10xx_xxxx`), plus the number of
//! bytes that start a character of 4 bytes (`0b1111_0xxx`). Each function checks for bytes
//! `0xF0` and greater, which is the same for valid UTF-8.

/// Returns the number of UTF-16 code units of the UTF-8 text in `bytes`.
///
/// If `bytes` is not valid UTF-8, the result has no meaning, but the function does not panic.
pub fn utf16_len(bytes: &[u8]) -> usize {
    cfg_select! {
        // `oxc_simd` supports only little-endian targets.
        target_endian = "little" => simd::count(bytes, oxc_simd::DynCpu::detect()),
        _ => count_scalar(bytes),
    }
}

/// The number of UTF-16 code units that `byte` adds: 0, 1, or 2.
#[inline]
fn units(byte: u8) -> u8 {
    u8::from(byte & 0xC0 != 0x80) + u8::from(byte >= 0xF0)
}

/// Count without SIMD vectors.
///
/// Each chunk of 64 bytes adds at most 128 to a `u8`. Small counters let the compiler use
/// a lane for each byte if it vectorizes the loop.
#[inline]
fn count_generic(bytes: &[u8]) -> usize {
    bytes
        .chunks(64)
        .map(|chunk| usize::from(chunk.iter().fold(0, |n, &byte| n + units(byte))))
        .sum()
}

/// Count for CPUs that have no SIMD version.
///
/// Most lines are ASCII, and [`slice::is_ascii`] checks a long ASCII line faster than
/// [`count_generic`] counts it.
#[inline]
fn count_scalar(bytes: &[u8]) -> usize {
    if bytes.is_ascii() { bytes.len() } else { count_generic(bytes) }
}

#[cfg(target_endian = "little")]
mod simd {
    use oxc_simd::{Avx2, Cpu, DynCpu, Neon, Simd128, Vec256, cpu_multiversion, cpu_version};

    use super::{count_generic, count_scalar};

    #[cpu_multiversion]
    #[inline(never)]
    pub fn count(bytes: &[u8], cpu: impl Cpu) -> usize {
        match DynCpu::from(cpu) {
            DynCpu::Avx2(cpu) => count_avx2(bytes, cpu),
            DynCpu::Neon(cpu) => count_neon(bytes, cpu),
            DynCpu::Simd128(cpu) => count_simd128(bytes, cpu),
            DynCpu::Generic(_) => count_scalar(bytes),
        }
    }

    /// Defines the SIMD version of [`count`] for a CPU feature set.
    ///
    /// Each step reads 64 bytes as 2 vectors of 32 bytes. For each vector, 2 counters have a `u8`
    /// lane for each byte position: one counts the bytes that start a character, and one counts
    /// the bytes that start a character of 4 bytes. A step adds at most 1 to a lane, so 255 steps
    /// fit in a lane. After each group of 255 steps, the lanes are added together.
    ///
    /// The function is `#[inline(always)]`, so it is compiled into the entry point of [`count`]
    /// for the CPU feature set, which enables the target features that the vector methods need.
    macro_rules! count_simd {
        ($name:ident, $cpu:ident) => {
            #[cpu_version($cpu)]
            #[inline(always)]
            fn $name(bytes: &[u8], cpu: $cpu) -> usize {
                let lane_sum = |v: Vec256<$cpu>| {
                    let mut lanes = [0; 32];
                    v.write_unaligned(&mut lanes);
                    lanes.iter().map(|&n| usize::from(n)).sum::<usize>()
                };
                let (blocks, rest) = bytes.as_chunks::<64>();
                let mut total = 0;
                for group in blocks.chunks(usize::from(u8::MAX)) {
                    let zero = Vec256::zero(cpu);
                    let (mut starts_a, mut starts_b, mut fours_a, mut fours_b) =
                        (zero, zero, zero, zero);
                    for block in group {
                        let (halves, _) = block.as_chunks::<32>();
                        let a = Vec256::read_unaligned(&halves[0], cpu);
                        let b = Vec256::read_unaligned(&halves[1], cpu);
                        // A comparison gives `0xFF` (-1) in the lanes where it is true,
                        // so subtracting it adds 1 to those lanes.
                        // As `i8`, the bytes `0b10xx_xxxx` are -128 to -65.
                        starts_a = starts_a.sub_u8(a.gt_i8(-65));
                        starts_b = starts_b.sub_u8(b.gt_i8(-65));
                        fours_a = fours_a.sub_u8(a.and(0xF0).eq_u8(0xF0));
                        fours_b = fours_b.sub_u8(b.and(0xF0).eq_u8(0xF0));
                    }
                    total += lane_sum(starts_a)
                        + lane_sum(starts_b)
                        + lane_sum(fours_a)
                        + lane_sum(fours_b);
                }
                total + count_generic(rest)
            }
        };
    }

    count_simd!(count_avx2, Avx2);
    count_simd!(count_neon, Neon);
    count_simd!(count_simd128, Simd128);
}

#[cfg(test)]
mod tests {
    use super::{count_generic, count_scalar, units};

    /// Random bytes of every kind, including `0b10xx_xxxx` and `0xF0..=0xFF`.
    fn random_bytes(len: usize) -> Vec<u8> {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        std::iter::repeat_with(|| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state.to_le_bytes()[0]
        })
        .take(len)
        .collect()
    }

    /// Random bytes, and 2 inputs that fill every `u8` lane of the SIMD versions to 255 in a group
    /// of 255 steps: `b'a'` fills the counters of character starts, and `0xF4` also fills the
    /// counters of 4-byte character starts.
    fn inputs(len: usize) -> [Vec<u8>; 3] {
        [random_bytes(len), vec![b'a'; len], vec![0xF4; len]]
    }

    fn one_by_one(bytes: &[u8]) -> usize {
        bytes.iter().map(|&byte| usize::from(units(byte))).sum()
    }

    /// Lengths around the steps of 64 bytes and the groups of 255 steps.
    fn lengths() -> impl Iterator<Item = usize> {
        (0..=200).chain([64 * 255 - 1, 64 * 255, 64 * 255 + 1, 2 * 64 * 255 + 63])
    }

    /// The SIMD versions call `count_generic` only for fewer than 64 bytes, and never call
    /// `count_scalar`. So this test checks both functions with long inputs on every target.
    #[test]
    fn count_scalar_matches_one_by_one() {
        for (i, bytes) in inputs(2 * 64 * 255 + 64).iter().enumerate() {
            for len in lengths() {
                let slice = &bytes[..len];
                assert_eq!(count_generic(slice), one_by_one(slice), "input {i}, len {len}");
                assert_eq!(count_scalar(slice), one_by_one(slice), "input {i}, len {len}");
            }
        }
    }

    #[cfg(target_endian = "little")]
    mod simd {
        use oxc_simd::{Cpu, test_cpus};

        use super::{inputs, lengths, one_by_one};
        use crate::utf16::simd::count;

        #[test_cpus]
        fn count_matches_one_by_one(cpu: impl Cpu) {
            for (i, bytes) in inputs(2 * 64 * 255 + 64 + 31).iter().enumerate() {
                for len in lengths() {
                    for start in [0, 1, 31] {
                        let slice = &bytes[start..start + len];
                        let message = format!("input {i}, len {len}, start {start}");
                        assert_eq!(count(slice, cpu), one_by_one(slice), "{message}");
                    }
                }
            }
        }

        #[test_cpus]
        fn count_gives_utf16_len(cpu: impl Cpu) {
            let text = "a é あ 😀 \u{10FFFD}".repeat(4000);
            let ends = (0..=text.len()).step_by(97).chain([text.len()]);
            for end in ends.filter(|&end| text.is_char_boundary(end)) {
                let prefix = &text[..end];
                let len = prefix.encode_utf16().count();
                assert_eq!(count(prefix.as_bytes(), cpu), len, "end {end}");
            }
        }
    }
}
