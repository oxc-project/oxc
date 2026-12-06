use std::iter;

use oxc_simd::{DynCpu, test_cpus};

use crate::{PAD, pipeline::source::Source};

use super::{
    bracket_bits, find,
    generic::{bracket_bits_generic, find_generic},
};

/// Needles, brackets, and bytes one bit away from them, like `<` and `>`, and 0xE2 and 0xE3.
const ALPHABET: &[u8] = b"\"'`/<>{}()[]\n\r\xE2\xE3=a ";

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

        let opener = [b'"', b'`', b'\'', b'/', b'<', b'>'];
        assert_eq!(find(source, i, opener, cpu), find_generic(source, i, opener), "case {case}");
        let nl = [b'\n', b'\r', 0xE2];
        assert_eq!(find(source, i, nl, cpu), find_generic(source, i, nl), "case {case}");
        assert_eq!(find(source, i, [b'}'], cpu), find_generic(source, i, [b'}']), "case {case}");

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
