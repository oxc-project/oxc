use oxc_simd::{BASELINE, cpu_version};

use crate::pipeline::{bytes::is_ls_ps_tail, chunk::eqm, source::Source};

use super::common::is_license_at;

#[cpu_version(Generic)]
pub fn scan_block_comment_generic(src: Source, mut i: usize) -> (usize, bool, bool) {
    let cpu = BASELINE;

    let n = src.len();
    let mut saw_nl = false;
    let mut license = false;
    while i + 8 <= n {
        let x = src.u64_at(i);
        let y = src.u64_at(i + 1);
        let term = eqm(x, b'*') & eqm(y, b'/');
        let nl = eqm(x, b'\n') | eqm(x, b'\r');
        let at = eqm(x, b'@');
        if term != 0 {
            let j = (term.trailing_zeros() >> 3) as usize;
            let bodymask: u64 = if j > 0 { (1u64 << (j * 8)) - 1 } else { 0 };
            saw_nl |= (nl & bodymask) != 0;
            license |= any_license8(src, i, at & bodymask);
            return (i + j + 1, saw_nl, license);
        }
        saw_nl |= nl != 0;
        license |= any_license8(src, i, at);
        i += 8;
    }
    // The last byte can still be a newline. Reading the byte after it reads the PAD
    while i < n {
        let c = src[i];
        if c == b'*' && src[i + 1] == b'/' {
            return (i + 1, saw_nl, license);
        }
        if c == b'\n' || c == b'\r' {
            saw_nl = true;
        }
        license |= c == b'@' && is_license_at(src, i, cpu);
        i += 1;
    }
    (n, saw_nl, license)
}

/// A 0xE2 that isn't LS/PS (typographic punctuation in prose) is cleared from the mask and the
/// scan continues; the LS/PS confirm can read the pad, which never matches 0x80.
#[cpu_version(Generic)]
pub fn scan_line_comment_generic(src: Source, mut i: usize) -> (usize, bool) {
    let cpu = BASELINE;

    let n = src.len();
    let mut license = false;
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
            license |= at & ((1 << (t * 8)) - 1) != 0;
            return (i + t, license);
        }
        license |= at != 0;
        i += 8;
    }
    while i < n {
        let c = src[i];
        if c == b'\n' || c == b'\r' {
            return (i, license);
        }
        if c == 0xE2 && is_ls_ps_tail(src[i + 1], src[i + 2], cpu) {
            return (i, license);
        }
        license |= c == b'@';
        i += 1;
    }
    (n, license)
}

/// `any_license` for a mask with the high bit of each byte.
#[cpu_version(Generic)]
#[inline(always)]
fn any_license8(src: Source, base: usize, mut am: u64) -> bool {
    while am != 0 {
        if is_license_at(src, base + (am.trailing_zeros() >> 3) as usize, BASELINE) {
            return true;
        }
        am &= am - 1;
    }
    false
}
