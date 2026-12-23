use oxc_simd::{Avx2, Vec256, cpu_version};

use crate::pipeline::{
    bytes::is_ls_ps_tail,
    find::{NEWLINES, in_set_avx2},
    source::Source,
};

use super::common::LICENSE_MARKS;

#[cpu_version(Avx2)]
pub fn scan_block_comment_avx2(src: Source, mut i: usize, cpu: Avx2) -> (usize, bool, bool) {
    let n = src.len();
    let mut newlines = Vec256::zero(cpu);
    let mut licenses = Vec256::zero(cpu);
    // Up to n - 3, the last of these windows ends inside the padding.
    while i + 3 <= n {
        let v0 = Vec256::read_unaligned(src.window(i), cpu);
        let v1 = Vec256::read_unaligned(src.window(i + 32), cpu);
        let next0 = Vec256::read_unaligned(src.window(i + 1), cpu);
        let next1 = Vec256::read_unaligned(src.window(i + 33), cpu);
        let ends = mask64(v0.eq_u8(b'*') & next0.eq_u8(b'/'), v1.eq_u8(b'*') & next1.eq_u8(b'/'));
        let (nl0, nl1) = (in_set_avx2(v0, &NEWLINES), in_set_avx2(v1, &NEWLINES));
        let mark0 = in_set_avx2(Vec256::read_unaligned(src.window(i + 3), cpu), &LICENSE_MARKS);
        let mark1 = in_set_avx2(Vec256::read_unaligned(src.window(i + 35), cpu), &LICENSE_MARKS);
        licenses |= (v0.eq_u8(b'@') & mark0) | (v1.eq_u8(b'@') & mark1);
        if ends != 0 {
            let j = ends.trailing_zeros() as usize;
            // A star at or past n is in the padding, so no comment ends in this window.
            if i + j < n {
                let inside = mask64(nl0, nl1) & ((1 << j) - 1);
                return (i + j + 1, inside != 0 || !newlines.is_zero(), !licenses.is_zero());
            }
        }
        newlines |= nl0 | nl1;
        i += 64;
    }
    let mut saw_nl = !newlines.is_zero();
    while i < n {
        match src[i] {
            b'*' if src[i + 1] == b'/' => return (i + 1, saw_nl, !licenses.is_zero()),
            b'\n' | b'\r' => saw_nl = true,
            _ => {}
        }
        i += 1;
    }
    (n, saw_nl, !licenses.is_zero())
}

/// A 0xE2 that isn't LS/PS (typographic punctuation in prose) is cleared from the mask and the
/// scan continues; the LS/PS confirm can read the pad, which never matches 0x80.
#[cpu_version(Avx2)]
pub fn scan_line_comment_avx2(src: Source, mut i: usize, cpu: Avx2) -> (usize, bool) {
    let n = src.len();
    let mut license = false;
    while i < n {
        let v0 = Vec256::read_unaligned(src.window(i), cpu);
        let v1 = Vec256::read_unaligned(src.window(i + 32), cpu);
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
            return (i + t, license || at & ((1 << t) - 1) != 0);
        }
        license |= at != 0;
        i += 64;
    }
    (n, license)
}

/// One bit per lane of `lo` then `hi`.
#[cpu_version(Avx2)]
#[inline(always)]
fn mask64(lo: Vec256<Avx2>, hi: Vec256<Avx2>) -> u64 {
    u64::from(lo.movemask()) | (u64::from(hi.movemask()) << 32)
}
