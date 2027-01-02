use oxc_simd::{Avx2, Vec256, cpu_version};

use crate::pipeline::{
    bytes::is_ls_ps_tail,
    find::{NEWLINES, in_set_avx2},
    source::Source,
};

use super::common::LICENSE_MARKS;

#[cpu_version(Avx2)]
#[inline(never)]
pub fn scan_block_comment_avx2(src: Source, mut i: usize, cpu: Avx2) -> (usize, bool) {
    let mut marks = Vec256::zero(cpu);
    // One window for all reads, as each would have a bounds check of its own.
    while let Some(window) = src.get_window::<67>(i) {
        let read = |at: usize| Vec256::read_unaligned(window[at..].first_chunk().unwrap(), cpu);
        let (v0, v1) = (read(0), read(32));
        marks |= v0.eq_u8(b'@') & in_set_avx2(read(3), &LICENSE_MARKS);
        marks |= v1.eq_u8(b'@') & in_set_avx2(read(35), &LICENSE_MARKS);
        let ends0 = v0.eq_u8(b'*') & read(1).eq_u8(b'/');
        let ends1 = v1.eq_u8(b'*') & read(33).eq_u8(b'/');
        if !(ends0 | ends1).is_zero() {
            let star = i + mask64(ends0, ends1).trailing_zeros() as usize;
            // A star past the end of the source is in the padding, so no comment ends here.
            if star < src.len() {
                return (star + 1, !marks.is_zero());
            }
        }
        i += 64;
    }
    // There is no window for the last two bytes of the source.
    while i < src.len() {
        if src[i] == b'*' && src[i + 1] == b'/' {
            return (i + 1, !marks.is_zero());
        }
        i += 1;
    }
    (src.len(), !marks.is_zero())
}

/// A 0xE2 that isn't LS/PS (typographic punctuation in prose) is cleared from the mask and the
/// scan continues; the LS/PS confirm can read the pad, which never matches 0x80.
#[cpu_version(Avx2)]
pub fn scan_line_comment_avx2(src: Source, mut i: usize, cpu: Avx2) -> (usize, bool) {
    let n = src.len();
    let mut has_at = false;
    while i < n {
        let (halves, _) = src.window::<64>(i).as_chunks();
        let v0 = Vec256::read_unaligned(&halves[0], cpu);
        let v1 = Vec256::read_unaligned(&halves[1], cpu);
        let mut term = mask64(
            in_set_avx2(v0, &NEWLINES) | v0.eq_u8(0xE2),
            in_set_avx2(v1, &NEWLINES) | v1.eq_u8(0xE2),
        );
        let at = mask64(v0.eq_u8(b'@'), v1.eq_u8(b'@'));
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
        i += 64;
    }
    (n, has_at)
}

/// One bit per lane of `lo` then `hi`.
#[cpu_version(Avx2)]
#[inline(always)]
fn mask64(lo: Vec256<Avx2>, hi: Vec256<Avx2>) -> u64 {
    u64::from(lo.movemask()) | (u64::from(hi.movemask()) << 32)
}
