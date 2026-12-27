use oxc_simd::{Neon, Vec128, cpu_version};

use crate::pipeline::{bytes::is_ls_ps_tail, chunk::mm32, find::in_set_neon, source::Source};

use super::common::LICENSE_MARKS;

#[cpu_version(Neon)]
pub fn scan_block_comment_neon(src: Source, mut i: usize, cpu: Neon) -> (usize, bool) {
    let mut marks = Vec128::zero(cpu);
    while i < src.len() {
        // One window for all reads, as each would have a bounds check of its own.
        let window = src.window::<35>(i);
        let read = |at: usize| Vec128::read_unaligned(window[at..].first_chunk().unwrap(), cpu);
        let (v0, v1) = (read(0), read(16));
        marks |= v0.eq_u8(b'@') & in_set_neon(read(3), &LICENSE_MARKS);
        marks |= v1.eq_u8(b'@') & in_set_neon(read(19), &LICENSE_MARKS);
        let ends =
            mm32(v0.eq_u8(b'*') & read(1).eq_u8(b'/'), v1.eq_u8(b'*') & read(17).eq_u8(b'/'));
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

/// A 0xE2 that isn't LS/PS (typographic punctuation in prose) is cleared from the mask and the
/// scan continues; the LS/PS confirm can read the pad, which never matches 0x80.
#[cpu_version(Neon)]
pub fn scan_line_comment_neon(src: Source, mut i: usize, cpu: Neon) -> (usize, bool) {
    let n = src.len();
    let mut has_at = false;
    while i < n {
        let (halves, _) = src.window::<32>(i).as_chunks();
        let v0 = Vec128::read_unaligned(&halves[0], cpu);
        let v1 = Vec128::read_unaligned(&halves[1], cpu);
        let term0 = v0.eq_u8(b'\n') | v0.eq_u8(b'\r') | v0.eq_u8(0xE2);
        let term1 = v1.eq_u8(b'\n') | v1.eq_u8(b'\r') | v1.eq_u8(0xE2);
        let mut term = mm32(term0, term1);
        let at = mm32(v0.eq_u8(b'@'), v1.eq_u8(b'@'));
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
