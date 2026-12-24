use oxc_simd::{Simd128, Vec256, cpu_version};

use crate::pipeline::{bytes::is_ls_ps_tail, find::in_set_simd128, source::Source};

use super::common::LICENSE_MARKS;

#[cpu_version(Simd128)]
pub fn scan_block_comment_simd128(src: Source, mut i: usize, cpu: Simd128) -> (usize, bool) {
    let mut marks = Vec256::zero(cpu);
    while i < src.len() {
        // One window for all reads, as each would have a bounds check of its own.
        let window = src.window::<35>(i);
        let read = |at: usize| Vec256::read_unaligned(window[at..].first_chunk().unwrap(), cpu);
        let v = read(0);
        marks |= v.eq_u8(b'@') & in_set_simd128(read(3), &LICENSE_MARKS);
        let ends = (v.eq_u8(b'*') & read(1).eq_u8(b'/')).movemask();
        if ends != 0 {
            let star = i + ends.trailing_zeros() as usize;
            // A star past the end of the source is in the padding, so no comment ends here.
            if star < src.len() {
                return (star + 1, !marks.is_zero());
            }
        }
        i += 32;
    }
    (src.len(), !marks.is_zero())
}

/// The AVX2 line comment scan: a 0xE2 which doesn't start LS or PS is skipped, not a terminator.
#[cpu_version(Simd128)]
pub fn scan_line_comment_simd128(src: Source, mut i: usize, cpu: Simd128) -> (usize, bool) {
    let n = src.len();
    let mut has_at = false;
    while i < n {
        let v = Vec256::read_unaligned(src.window(i), cpu);
        let mut term = (v.eq_u8(b'\n') | v.eq_u8(b'\r') | v.eq_u8(0xE2)).movemask();
        let at = v.eq_u8(b'@').movemask();
        while term != 0 {
            let t = term.trailing_zeros() as usize;
            // A terminator at or past n is in the padding, so the comment runs to n.
            if i + t >= n {
                break;
            }
            let c = src[i + t];
            if c == 0xE2 && !is_ls_ps_tail(src[i + t + 1], src[i + t + 2], cpu) {
                term &= term - 1; // not LS/PS: clear and keep scanning
                continue;
            }
            return (i + t, has_at || at & ((1 << t) - 1) != 0);
        }
        has_at |= at != 0;
        i += 32;
    }
    (n, has_at)
}
