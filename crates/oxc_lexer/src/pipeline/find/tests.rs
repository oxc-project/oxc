use std::iter;

use oxc_simd::{DynCpu, test_cpus};

use crate::{PAD, pipeline::source::Source};

use super::{
    ByteSet, bracket_bits, find_set,
    generic::{bracket_bits_generic, find_generic, hits32_generic},
    hits32, hits64, len_before32, len_before64,
};

/// Needles, brackets, and bytes with the low nibble of a needle, some of them not ASCII.
const ALPHABET: &[u8] = b"\"'`/<>{}()[]\n\r\xE2\xE3\xA2\xBC=a \0\x01\x02";

#[test_cpus]
fn find_and_bracket_bits_match_generic(cpu: DynCpu) {
    let mut s = 0x2545_f491_4f6c_dd1du64;
    for case in 0..4000u32 {
        let n = 1 + (xorshift(&mut s) % 200) as usize;
        // The bytes past n are source bytes too, as they are after `Source::until`
        let mut src: Vec<u8> =
            iter::repeat_with(|| ALPHABET[(xorshift(&mut s) % ALPHABET.len() as u64) as usize])
                .take(n + PAD)
                .collect();
        // Sparse inputs, so most finds cross several 16 and 32 byte windows
        if case.is_multiple_of(2) {
            for b in &mut src {
                if !xorshift(&mut s).is_multiple_of(8) {
                    *b = b'a';
                }
            }
        }
        let i = (xorshift(&mut s) % n as u64) as usize;
        let source = Source::new(&src, n);

        let none = ByteSet::new([]);
        let openers = ByteSet::new([b'"', b'`', b'\'', b'/', b'<', b'>']);
        let nl = ByteSet::new([b'\n', b'\r']);
        assert_eq!(
            find_set(source, i, &openers, [], cpu),
            find_generic(source, i, &openers, []),
            "case {case}"
        );
        assert_eq!(
            find_set(source, i, &nl, [0xE2], cpu),
            find_generic(source, i, &nl, [0xE2]),
            "case {case}"
        );
        assert_eq!(
            find_set(source, i, &none, [b'}'], cpu),
            find_generic(source, i, &none, [b'}']),
            "case {case}"
        );

        let bits = hits32_generic(source.window(i), &nl, [b'}']);
        assert_eq!(hits32(source.window(i), &nl, [b'}'], cpu), bits, "case {case}");
        let next: &[u8; 32] = src[i + 32..].first_chunk().unwrap();
        let bits64 = u64::from(bits) | (u64::from(hits32_generic(next, &nl, [b'}'])) << 32);
        assert_eq!(hits64(source.window(i), &nl, [b'}'], cpu), bits64, "case {case}");
        let len = bits.trailing_zeros() as usize;
        assert_eq!(len_before32(source.window(i), &nl, [b'}'], cpu), len, "case {case}");
        let len = bits64.trailing_zeros() as usize;
        assert_eq!(len_before64(source.window(i), &nl, [b'}'], cpu), len, "case {case}");

        for base in (0..n).step_by(64) {
            let bits = bracket_bits(&src, base, cpu);
            assert_eq!(bits, bracket_bits_generic(&src, base), "case {case}");
        }
    }
}

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}
