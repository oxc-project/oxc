use oxc_simd::{BASELINE, cpu_version};

use crate::pipeline::{bytes::is_ls_ps_tail, chunk::eqm, source::Source};

#[cpu_version(Generic)]
pub fn scan_block_comment_generic(src: Source, mut i: usize) -> (usize, bool) {
    let n = src.len();
    let mut marks = 0;
    while i + 8 <= n {
        let x = src.u64_at(i);
        let at = eqm(x, b'@');
        if at != 0 {
            let mark = src.u64_at(i + 3);
            // The bytes of LICENSE_MARKS
            marks |= at & (eqm(mark, b'c') | eqm(mark, b'e'));
        }
        let ends = eqm(x, b'*') & eqm(src.u64_at(i + 1), b'/');
        if ends != 0 {
            return (i + (ends.trailing_zeros() >> 3) as usize + 1, marks != 0);
        }
        i += 8;
    }
    // Neither tag fits into what is left.
    while i < n {
        // The byte after the last one is in the padding.
        if src[i] == b'*' && src[i + 1] == b'/' {
            return (i + 1, marks != 0);
        }
        i += 1;
    }
    (n, marks != 0)
}

/// A 0xE2 that isn't LS/PS (typographic punctuation in prose) is cleared from the mask and the
/// scan continues; the LS/PS confirm can read the pad, which never matches 0x80.
#[cpu_version(Generic)]
pub fn scan_line_comment_generic(src: Source, mut i: usize) -> (usize, bool) {
    let cpu = BASELINE;

    let n = src.len();
    let mut has_at = false;
    while i + 8 <= n {
        let x = src.u64_at(i);
        let mut term = eqm(x, b'\n') | eqm(x, b'\r') | eqm(x, 0xE2);
        let at = eqm(x, b'@');
        while term != 0 {
            let t = (term.trailing_zeros() >> 3) as usize;
            let c = src[i + t];
            if c == 0xE2 && !is_ls_ps_tail(src[i + t + 1], src[i + t + 2], cpu) {
                term &= term - 1;
                continue;
            }
            return (i + t, has_at || at & ((1 << (t * 8)) - 1) != 0);
        }
        has_at |= at != 0;
        i += 8;
    }
    while i < n {
        let c = src[i];
        if c == b'\n' || c == b'\r' {
            return (i, has_at);
        }
        if c == 0xE2 && is_ls_ps_tail(src[i + 1], src[i + 2], cpu) {
            return (i, has_at);
        }
        has_at |= c == b'@';
        i += 1;
    }
    (n, has_at)
}
