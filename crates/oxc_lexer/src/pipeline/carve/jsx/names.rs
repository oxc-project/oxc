use oxc_simd::{Cpu, cpu_multiversion};

use crate::pipeline::{
    bitmap::Bitmap,
    bytes::{is_word, is_ws},
    carve::common::find_line_terminator,
    scan::scan_block_comment,
    source::Source,
};

/// Is the closing tag's name, from b to its > at gt, surely the opening tag's at a?
#[cpu_multiversion]
#[inline(always)]
pub(super) fn jsx_name_repeats(
    src: Source,
    token_start: Bitmap,
    a: usize,
    b: usize,
    gt: usize,
    cpu: impl Cpu,
) -> bool {
    let len = gt - b;
    if len > 32 || !starts_alike(src.window(a), src.window(b), len) {
        return false;
    }
    // After a separator or trivia, the name may go on in the opening tag.
    let last = src[gt - 1];
    if len != 0 && !(last < 0x80 && is_word(last, cpu)) {
        return false;
    }
    let end = a + len;
    if !is_ws(src[end], cpu) {
        return src[end] == b'>';
    }
    // The name also goes on if a separator follows, maybe behind a comment.
    let next = src[token_start.next1(end + 1, src.len(), cpu)];
    next < 0x80 && !matches!(next, b'.' | b':' | b'/')
}

/// Are the first len bytes of a and b the same? Takes a len of at most 32.
#[inline(always)]
fn starts_alike(a: &[u8; 32], b: &[u8; 32], len: usize) -> bool {
    /// 32 bytes to compare, then 32 to ignore.
    static MASKS: [u8; 64] = {
        let mut masks = [0; 64];
        let mut i = 0;
        while i < 32 {
            masks[i] = 0xFF;
            i += 1;
        }
        masks
    };
    let mask = MASKS[32 - len..].first_chunk::<32>().unwrap();
    let mut differ = 0;
    for i in 0..32 {
        differ |= (a[i] ^ b[i]) & mask[i];
    }
    differ == 0
}

/// Are the names of the opening tag at a and of the closing tag from b to its > at gt the same?
#[cpu_multiversion]
#[inline(never)]
pub(super) fn jsx_tag_names_equal(
    src: Source,
    word: Bitmap,
    a: usize,
    b: usize,
    gt: usize,
    cpu: impl Cpu,
) -> bool {
    let c = src[b];
    let name_start = if (c < 0x80 && is_word(c, cpu)) || c == b'>' {
        b
    } else {
        jsx_skip_trivia(src.until(gt), b, cpu)
    };
    jsx_names_equal_fast(src, word, a, name_start, gt, cpu)
}

#[cpu_multiversion]
#[inline]
fn jsx_names_equal_fast(
    src: Source,
    word: Bitmap,
    a: usize,
    b: usize,
    lim_b: usize,
    cpu: impl Cpu,
) -> bool {
    let e = word.next0(a, src.len(), cpu);
    let len = e - a;
    let ce = src[e];
    // The fast path compares one plain word; a comment or Unicode whitespace after it
    // (`<A/*c*/.B>`, `<A\u{a0}.B>`) may hide a member name, so those take the trivia-aware
    // path (a non-ASCII byte here is whitespace: `misc_pre` cleared it from `word`).
    if len <= 8
        && !matches!(ce, b'.' | b':' | b'-' | b'/')
        && ce < 0x80
        && !(is_ws(ce, cpu) && !is_word(src[e + 1], cpu) && jsx_name_continues_after(src, e, cpu))
    {
        let (x, y) = (src.u64_at(a), src.u64_at(b));
        let mask = if len == 8 { !0u64 } else { (1u64 << (len * 8)) - 1 };
        if (x ^ y) & mask != 0 {
            return false;
        }
        return b + len >= lim_b || !is_jsx_name_byte_at(src, b + len, cpu);
    }
    jsx_names_equal(src, a, b, lim_b, cpu)
}

/// Is the byte at `i` part of a JSX name? A non-ASCII lead byte is, unless it starts Unicode
/// whitespace (`</a\u{a0}>` closes `a`).
#[cpu_multiversion]
#[inline]
fn is_jsx_name_byte_at(src: Source, i: usize, cpu: impl Cpu) -> bool {
    let c = src[i];
    is_jsx_name_byte(c, cpu) && (c < 0x80 || src.unicode_ws_len_at(i, cpu) == 0)
}

#[cpu_multiversion]
fn jsx_name_continues_after(src: Source, i: usize, cpu: impl Cpu) -> bool {
    let t = jsx_skip_trivia(src, i, cpu);
    t < src.len() && matches!(src[t], b'.' | b':')
}

/// [`jsx_skip_trivia`] with the hot shapes inline: nothing to skip (`<div`), or plain spaces
/// before a name byte (`<T extends`). Anything else (a comment, other whitespace, a
/// non-ASCII lead) takes the full skip. Kept inline: this runs once per JSX element.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn jsx_skip_trivia_fast(src: Source, mut i: usize, cpu: impl Cpu) -> usize {
    while i < src.len() && src[i] == b' ' {
        i += 1;
    }
    if i < src.len() {
        let c = src[i];
        let is_comment = c == b'/' && matches!(src[i + 1], b'*' | b'/');
        if is_ws(c, cpu) || is_comment || c >= 0x80 {
            return jsx_skip_trivia(src, i, cpu);
        }
    }
    i
}

#[cpu_multiversion]
pub(super) fn jsx_skip_trivia(src: Source, mut i: usize, cpu: impl Cpu) -> usize {
    loop {
        if i >= src.len() {
            return src.len();
        }
        let c = src[i];
        if is_ws(c, cpu) {
            i += 1;
            continue;
        }
        if c == b'/' && i + 1 < src.len() {
            match src[i + 1] {
                b'*' => {
                    let e = scan_block_comment(src, i + 2, cpu).0;
                    if e >= src.len() {
                        return src.len();
                    }
                    i = e + 1;
                    continue;
                }
                b'/' => {
                    i = find_line_terminator(src, i + 2, cpu);
                    continue;
                }
                _ => {}
            }
        }
        if c >= 0x80 {
            let w = src.unicode_ws_len_at(i, cpu);
            if w != 0 {
                i += w;
                continue;
            }
        }
        return i;
    }
}

#[cpu_multiversion]
fn jsx_names_equal(src: Source, a: usize, b: usize, lim_b: usize, cpu: impl Cpu) -> bool {
    let lim_b = lim_b.min(src.len());
    let mut i = a;
    let mut j = b;
    let mut after_sep = false;
    loop {
        i = jsx_name_next(src, i, src.len(), after_sep, cpu);
        j = jsx_name_next(src, j, lim_b, after_sep, cpu);
        let x = if i < src.len() { src[i] } else { 0 };
        let y = if j < lim_b { src[j] } else { 0 };
        let xn = i < src.len() && is_jsx_name_byte_at(src, i, cpu);
        let yn = j < lim_b && is_jsx_name_byte_at(src, j, cpu);
        if !xn && !yn {
            return true;
        }
        if x != y {
            return false;
        }
        after_sep = x == b'.' || x == b':';
        i += 1;
        j += 1;
    }
}

#[cpu_multiversion]
fn jsx_name_next(src: Source, i: usize, lim: usize, after_sep: bool, cpu: impl Cpu) -> usize {
    let lim = lim.min(src.len());
    if i >= lim {
        return lim;
    }
    let c = src[i];
    let trivia = is_ws(c, cpu) || c == b'/' || (c >= 0x80 && src.unicode_ws_len_at(i, cpu) != 0);
    if !trivia {
        return i;
    }
    let t = jsx_skip_trivia(src.until(lim), i, cpu);
    if after_sep || (t < lim && matches!(src[t], b'.' | b':')) { t } else { i }
}

#[cpu_multiversion]
pub(super) fn jsx_name_end(src: Source, mut i: usize, cpu: impl Cpu) -> usize {
    while i < src.len() && is_jsx_name_byte(src[i], cpu) {
        i += 1;
    }
    i
}

#[cpu_multiversion]
#[inline(always)]
fn is_jsx_name_byte(c: u8, cpu: impl Cpu) -> bool {
    is_word(c, cpu) || matches!(c, b'.' | b':' | b'-')
}
