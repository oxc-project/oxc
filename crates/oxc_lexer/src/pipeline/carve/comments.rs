use oxc_ast::{Comment, CommentContent, CommentKind};
use oxc_simd::{BASELINE, Cpu, DynCpu, cpu_multiversion, cpu_version};

use crate::{error::DiagCode, token::TokenKind};

use crate::pipeline::{
    bitmap::Bitmap,
    bytes::{is_ls_ps_tail, is_ws, unicode_ws_len},
    find::{ByteSet, NEWLINES, find_set, hits32, hits64, len_before64},
    kinds::Kinds,
    lanes::Lanes,
    scan::{LICENSE_MARKS, scan_block_comment, scan_line_comment},
    source::Source,
};

use super::common::{find_line_terminator, mark_token};

/// Lex the `//` line comment at `s`. Returns the resume index.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn lex_line_comment(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> usize {
    let (end, maybe_license) = scan_line_comment(src, s + 2, cpu);
    kinds.set(s, TokenKind::LineComment);
    token_start.clear_between(s, end, end < src.len(), cpu);
    let len = end - (s + 2);
    let content = comment_content_at(src, s, len, false, maybe_license, cpu);
    debug_assert_eq!(content, comment_content_exact(&src[s + 2..s + 2 + len], false, cpu));
    push_comment_record(src, s, end, CommentKind::Line, true, content, lanes, cpu);
    end
}

/// Lex the `/*` block comment at `s` (unterminated at EOF is diagnosed).
/// Returns the resume index.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn lex_block_comment(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> usize {
    let (e, maybe_license) = scan_block_comment(src, s + 2, cpu);
    let end = if e < src.len() { e + 1 } else { src.len() };
    if e >= src.len() {
        lanes.push_diag(s as u32, (src.len() - s) as u32, DiagCode::UnterminatedBlockComment);
    }
    kinds.set(s, TokenKind::BlockComment);
    token_start.clear_between(s, end, false, cpu);

    let len = end.saturating_sub(s + 4);
    let content = comment_content_at(src, s, len, true, maybe_license, cpu);
    debug_assert_eq!(content, comment_content_exact(&src[s + 2..s + 2 + len], true, cpu));
    let kind = if has_newline(src, s + 2, len, cpu) {
        CommentKind::MultiLineBlock
    } else {
        CommentKind::SingleLineBlock
    };
    let followed_by_newline = newline_after(src, end, cpu);
    push_comment_record(src, s, end, kind, followed_by_newline, content, lanes, cpu);
    end
}

/// Lex the comment starting at s and return its end, or s + 1 if no comment starts there.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn lex_comment_at(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> usize {
    match (src[s], src[s + 1]) {
        (b'/', b'*') => lex_block_comment(src, token_start, kinds, s, lanes, cpu),
        (b'/', b'/') => lex_line_comment(src, token_start, kinds, s, lanes, cpu),
        _ => s + 1,
    }
}

/// Annex B B.1.1: does the `<` at `s` open a `<!--` comment? Always in a script; in a module
/// only at line start, where it is diagnosed rather than read as operators. Shared by `carve`
/// and `carve_jsx` JS mode: the goal, not the JSX setting, decides.
#[cpu_multiversion]
#[inline(always)]
pub(in crate::pipeline) fn html_open_comment_at(
    src: Source,
    s: usize,
    module: bool,
    cpu: impl Cpu,
) -> bool {
    s + 3 < src.len()
        && src[s + 1] == b'!'
        && src[s + 2] == b'-'
        && src[s + 3] == b'-'
        && (!module || html_close_at_line_start(src, s, cpu))
}

/// Lex the `<!--` comment opening at `s` (see [`html_open_comment_at`]). Returns the resume
/// index. Cold: a literal `<!--`.
///
/// As it's cold code, it's compiled only once, not separately for each CPU feature set,
/// which keeps the binary smaller. `#[inline(never)]` stops it being inlined into
/// the separate copies of its callers. It uses [`BASELINE`] for functions it calls.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
pub(super) fn lex_html_open_comment(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    op_char: Bitmap,
    s: usize,
    module: bool,
    lanes: &mut Lanes,
) -> usize {
    if module {
        lanes.push_diag(s as u32, 4, DiagCode::HtmlCommentInModule);
    }
    lex_html_comment(src, token_start, kinds, op_char, s, 4, CommentKind::HtmlOpen, lanes)
}

/// Annex B B.1.3: does the `>` at `s` end a `-->` that opens a comment? Only in a script, and
/// only at line start.
#[cpu_multiversion]
#[inline(always)]
pub(in crate::pipeline) fn html_close_comment_at(
    src: Source,
    s: usize,
    module: bool,
    cpu: impl Cpu,
) -> bool {
    !module
        && s >= 2
        && src[s - 1] == b'-'
        && src[s - 2] == b'-'
        && html_close_at_line_start(src, s - 2, cpu)
}

/// Lex the `-->` comment whose `>` is at `s` (see [`html_close_comment_at`]). Returns the
/// resume index. Cold: a literal `-->` at line start.
///
/// As it's cold code, it's compiled only once, not separately for each CPU feature set,
/// which keeps the binary smaller. `#[inline(never)]` stops it being inlined into
/// the separate copies of its callers. It uses [`BASELINE`] for functions it calls.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
pub(super) fn lex_html_close_comment(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    op_char: Bitmap,
    s: usize,
    lanes: &mut Lanes,
) -> usize {
    lex_html_comment(src, token_start, kinds, op_char, s - 2, 3, CommentKind::HtmlClose, lanes)
}

/// Lex the HTML comment at start, which runs to the end of the line after its delimiter.
#[cpu_version(Generic)]
fn lex_html_comment(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    op_char: Bitmap,
    start: usize,
    delimiter_len: usize,
    kind: CommentKind,
    lanes: &mut Lanes,
) -> usize {
    let cpu = BASELINE;

    let body_start = start + delimiter_len;
    let end = find_line_terminator(src, body_start, cpu);
    token_start.set(start, cpu);
    mark_token(token_start, kinds, start, end, TokenKind::LineComment, cpu);
    if end < src.len() {
        token_start.set(end, cpu);
    }
    // Clear the comment from op_char, or coalesce would read it as operators.
    op_char.clear_range(start, end - 1, cpu);
    let m = comment_content_exact(&src[body_start..end], false, cpu);
    push_comment_record(src, start, end, kind, true, m, lanes, cpu);
    end
}

/// Annex B B.1.3: a `-->` close-comment counts only at line start - scanning
/// back must reach a LineTerminator (or start of input) crossing nothing but
/// whitespace and block comments; a newline inside a crossed block comment
/// also qualifies. Cold: called only on a literal `-->`.
#[cpu_multiversion]
fn html_close_at_line_start(src: Source, mut q: usize, cpu: impl Cpu) -> bool {
    loop {
        if q == 0 {
            return true; // start of input
        }
        let c = src[q - 1];
        match c {
            b' ' | b'\t' | 0x0b | 0x0c => q -= 1,
            b'\n' | b'\r' => return true,
            // LS/PS ending at q-1.
            0xA8 | 0xA9 => {
                return q >= 3 && src[q - 3] == 0xE2 && is_ls_ps_tail(src[q - 2], c, cpu);
            }
            // `*/` at (q-2, q-1): skip back to its `/*`; a newline inside the
            // comment body satisfies the rule.
            b'/' if q >= 2 && src[q - 2] == b'*' => {
                let mut m = q - 2;
                let mut saw_nl = false;
                loop {
                    if m < 2 {
                        return saw_nl; // unbalanced `*/`
                    }
                    if src[m - 2] == b'/' && src[m - 1] == b'*' {
                        q = m - 2;
                        break;
                    }
                    let b = src[m - 1];
                    if b == b'\n' || b == b'\r' {
                        saw_nl = true;
                    }
                    m -= 1;
                }
                if saw_nl {
                    return true;
                }
                // single-line block comment skipped; keep scanning
            }
            _ => return false,
        }
    }
}

#[cpu_multiversion]
#[inline]
fn comment_content_exact(body: &[u8], is_block: bool, cpu: impl Cpu) -> CommentContent {
    let legal = contains_license_or_preserve(body, cpu);
    comment_content(body, is_block, legal, cpu)
}

#[cpu_multiversion]
fn contains_license_or_preserve(hay: &[u8], _cpu: impl Cpu) -> bool {
    if hay.len() < 9 {
        return false;
    }
    let lim = hay.len() - 8;
    memchr::memchr_iter(b'@', &hay[..lim]).any(|at| {
        let tag = &hay[at + 1..];
        tag.starts_with(b"license") || tag.starts_with(b"preserve")
    })
}

/// [`contains_license_or_preserve`] for the len bytes of src from start on.
#[cpu_multiversion]
#[inline]
fn has_license_or_preserve(src: Source, start: usize, len: usize, cpu: impl Cpu) -> bool {
    let end = start + len;
    let mut i = start;
    while i + 8 < end {
        let mut marks = hits64(src.window(i), &const { ByteSet::new([]) }, [b'@'], cpu)
            & hits64(src.window(i + 3), &LICENSE_MARKS, [], cpu);
        while marks != 0 {
            let at = i + marks.trailing_zeros() as usize;
            marks &= marks - 1;
            let tag = src.window::<9>(at);
            if at + 8 < end && (tag.starts_with(b"@license") || tag == b"@preserve") {
                return true;
            }
        }
        i += 64;
    }
    false
}

/// Content of the comment at s, whose body has len bytes.
#[cpu_multiversion]
#[inline(always)]
fn comment_content_at(
    src: Source,
    s: usize,
    len: usize,
    is_block: bool,
    maybe_license: bool,
    cpu: impl Cpu,
) -> CommentContent {
    if !maybe_license {
        // This may read past a short comment, which at worst takes the slower path.
        let start = src.u64_at(s + 2);
        let [first, second, ..] = start.to_le_bytes();
        if is_block && len > 1 && first == b'*' && second != b'*' {
            return CommentContent::Jsdoc;
        }
        let text = (start >> if first == b' ' { 8 } else { 0 }) as u32;
        let [first, second, ..] = text.to_le_bytes();
        let is_plain = if PLAIN_FIRST_BYTES[first as usize] {
            ANNOTATIONS[(first & 0x0f) as usize] != text
        } else {
            // Lines in headings like `── Section ──` start like this, but no Unicode whitespace does.
            first == 0xE2 && second > 0x81
        };
        if is_plain {
            return CommentContent::None;
        }
    }
    other_comment_content(src, s, len, is_block, maybe_license, cpu)
}

/// [`comment_content_at`] for a comment that may be more than plain text or JSDoc.
#[cpu_multiversion]
#[cold]
#[inline(never)]
fn other_comment_content(
    src: Source,
    s: usize,
    len: usize,
    is_block: bool,
    maybe_license: bool,
    cpu: impl Cpu,
) -> CommentContent {
    let legal = maybe_license && has_license_or_preserve(src, s + 2, len, cpu);
    comment_content(&src[s + 2..s + 2 + len], is_block, legal, cpu)
}

/// Bytes which start no annotation, except for those in [`ANNOTATIONS`].
const PLAIN_FIRST_BYTES: [bool; 256] = {
    let mut table = [false; 256];
    let mut c = 0;
    while c < 256 {
        let byte = c as u8;
        table[c] = byte.is_ascii_graphic() && !matches!(byte, b'!' | b'*' | b'@' | b'#');
        c += 1;
    }
    table
};

/// The first 4 bytes of each annotation that starts with a letter, at its low nibble, as a u32.
const ANNOTATIONS: [u32; 16] = {
    let mut table = [0; 16];
    let mut slot = 0;
    while slot < 16 {
        table[slot] = slot as u32 ^ 1;
        slot += 1;
    }
    // webpack, turbopack, v8 ignore, c8 ignore, node:coverage and istanbul ignore
    let starts = [*b"webp", *b"turb", *b"v8 i", *b"c8 i", *b"node", *b"ista"];
    let mut i = 0;
    while i < starts.len() {
        let slot = (starts[i][0] & 0x0f) as usize;
        assert!(table[slot] == slot as u32 ^ 1, "two annotations share a slot");
        table[slot] = u32::from_le_bytes(starts[i]);
        i += 1;
    }
    table
};

#[cpu_multiversion]
#[inline]
fn comment_content(bytes: &[u8], is_block: bool, legal: bool, cpu: impl Cpu) -> CommentContent {
    if bytes.is_empty() {
        return CommentContent::None;
    }
    match bytes[0] {
        b'!' => return CommentContent::Legal,
        b'*' if is_block => {
            if !bytes.iter().all(|&c| c == b'*') {
                return if legal { CommentContent::JsdocLegal } else { CommentContent::Jsdoc };
            }
            return CommentContent::None;
        }
        _ => {}
    }

    let mut start = 0;
    while start < bytes.len() && is_ws(bytes[start], cpu) {
        start += 1;
    }
    if start >= bytes.len() {
        return CommentContent::None;
    }

    let rest = &bytes[start..];
    if rest.starts_with(b"@__KEY__")
        || rest.starts_with(b"#__KEY__")
        || rest.starts_with(b"@__NOINLINE__")
        || rest.starts_with(b"#__NOINLINE__")
        || starts_with_unicode_ws(rest, cpu)
    {
        let trimmed = rest.trim_ascii_end();
        // ASCII trimming excludes vertical tabs. Match str::trim for those and Unicode whitespace.
        let trimmed = match trimmed {
            [0x80..=0xff, ..] | [.., 0x80..=0xff | 0x0b] => trim_unicode(trimmed, cpu),
            _ => trimmed,
        };
        match trimmed {
            b"@__KEY__" | b"#__KEY__" => return CommentContent::PropertyKey,
            b"@__NOINLINE__" | b"#__NOINLINE__" => return CommentContent::NoInline,
            _ => {}
        }
    }

    match bytes[start] {
        b'@' => {
            start += 1;
            if start >= bytes.len() {
                return CommentContent::None;
            }
            if bytes[start..].starts_with(b"vite") {
                return CommentContent::Vite;
            }
            if bytes[start..].starts_with(b"license") || bytes[start..].starts_with(b"preserve") {
                return CommentContent::Legal;
            }
        }
        b'#' => start += 1,
        b'w' => {
            if bytes[start..].starts_with(b"webpack")
                && start + 7 < bytes.len()
                && bytes[start + 7].is_ascii_uppercase()
            {
                return CommentContent::Webpack;
            }
            return if legal { CommentContent::Legal } else { CommentContent::None };
        }
        b't' => {
            if bytes[start..].starts_with(b"turbopack")
                && start + 9 < bytes.len()
                && bytes[start + 9].is_ascii_uppercase()
            {
                return CommentContent::Turbopack;
            }
            return if legal { CommentContent::Legal } else { CommentContent::None };
        }
        b'v' | b'c' | b'n' | b'i' => {
            let rest = &bytes[start..];
            if rest.starts_with(b"v8 ignore")
                || rest.starts_with(b"c8 ignore")
                || rest.starts_with(b"node:coverage")
                || rest.starts_with(b"istanbul ignore")
            {
                return if is_coverage_ignore_file(rest, cpu) {
                    CommentContent::CoverageIgnoreFile
                } else {
                    CommentContent::CoverageIgnore
                };
            }
            return if legal { CommentContent::Legal } else { CommentContent::None };
        }
        _ => return if legal { CommentContent::Legal } else { CommentContent::None },
    }

    if start < bytes.len() && bytes[start..].starts_with(b"__") {
        let rest = &bytes[start + 2..];
        if rest.starts_with(b"PURE__") {
            return CommentContent::Pure;
        } else if rest.starts_with(b"NO_SIDE_EFFECTS__") {
            return CommentContent::NoSideEffects;
        }
    }

    if legal { CommentContent::Legal } else { CommentContent::None }
}

#[cpu_multiversion]
#[inline(always)]
fn starts_with_unicode_ws(bytes: &[u8], cpu: impl Cpu) -> bool {
    let byte = |i: usize| bytes.get(i).copied().unwrap_or(0);
    unicode_ws_len(byte(0), byte(1), byte(2), cpu) != 0
}

#[cpu_multiversion]
#[cold]
fn trim_unicode(bytes: &[u8], _cpu: impl Cpu) -> &[u8] {
    std::str::from_utf8(bytes).map_or(&[], |text| text.trim().as_bytes())
}

#[cpu_multiversion]
fn is_coverage_ignore_file(source: &[u8], cpu: impl Cpu) -> bool {
    #[cpu_multiversion]
    fn starts_with_directive(source: &[u8], directive: &[u8], cpu: impl Cpu) -> bool {
        source
            .strip_prefix(directive)
            .is_some_and(|rest| rest.first().is_none_or(|&b| is_ws(b, cpu)))
    }

    starts_with_directive(source, b"v8 ignore file", cpu)
        || starts_with_directive(source, b"istanbul ignore file", cpu)
}

/// Whether there is a LF or CR in the len bytes from i on.
#[cpu_multiversion]
#[inline(always)]
fn has_newline(src: Source, i: usize, len: usize, cpu: impl Cpu) -> bool {
    // Nearly every comment with a newline has one early on.
    let newline = len_before64(src.window(i), &NEWLINES, [], cpu);
    if newline == 64 && len > 64 {
        let end = i + len;
        return find_set(src.until(end), i + 64, &NEWLINES, [], cpu) < end;
    }
    newline < len
}

#[cpu_multiversion]
#[inline(always)]
fn push_comment_record(
    src: Source,
    start: usize,
    end: usize,
    kind: CommentKind,
    followed_by_newline: bool,
    content: CommentContent,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) {
    let mut c = Comment::new(start as u32, end as u32, kind);
    c.content = content;

    c.set_preceded_by_newline(newline_before(src, start, cpu));
    c.set_followed_by_newline(followed_by_newline);

    lanes.comments.push(c);
}

/// Whitespace within a line.
const BLANKS: ByteSet<4> = ByteSet::new([b' ', b'\t', 0x0b, 0x0c]);

/// Whether only whitespace is between the start of a line and i.
#[cpu_multiversion]
#[inline(always)]
fn newline_before(src: Source, i: usize, cpu: impl Cpu) -> bool {
    if !matches!(DynCpu::from(cpu), DynCpu::Generic(_)) && i >= 32 {
        let window = src.window::<32>(i - 32);
        let others = !hits32(window, &BLANKS, [], cpu);
        if others != 0 {
            let b = window[31 - others.leading_zeros() as usize];
            if b < 0x80 {
                return b == b'\n' || b == b'\r';
            }
        }
    }
    any_newline_before(src, i)
}

/// [`newline_before`] near the start of the source, after a long indentation or a non-ASCII char.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
fn any_newline_before(src: Source, mut q: usize) -> bool {
    loop {
        if q == 0 {
            return true;
        }
        let b = src[q - 1];
        if b == b'\n' || b == b'\r' {
            return true;
        }
        if !is_ws(b, BASELINE) {
            return b >= 0x80 && preceded_by_line_terminator(src, q);
        }
        q -= 1;
    }
}

/// Whether only whitespace is between i and the end of a line.
#[cpu_multiversion]
#[inline(always)]
fn newline_after(src: Source, i: usize, cpu: impl Cpu) -> bool {
    if !matches!(DynCpu::from(cpu), DynCpu::Generic(_)) {
        // The padding is zero, so past the end of the source there is no newline.
        let window = src.window::<32>(i);
        let others = !hits32(window, &BLANKS, [], cpu);
        if others != 0 {
            let b = window[others.trailing_zeros() as usize];
            if b < 0x80 {
                return b == b'\n' || b == b'\r';
            }
        }
    }
    followed_by_line_terminator(src, i)
}

/// Cold: scan forward from q over WhiteSpace, including non-ASCII.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
fn followed_by_line_terminator(src: Source, mut q: usize) -> bool {
    let cpu = BASELINE;
    while q < src.len() {
        let b = src[q];
        if b == b'\n' || b == b'\r' {
            return true;
        }
        if is_ws(b, cpu) {
            q += 1;
            continue;
        }
        if b < 0x80 {
            return false;
        }
        let len = src.unicode_ws_len_at(q, cpu);
        if len == 0 {
            return false;
        }
        if src[q] == 0xE2 && is_ls_ps_tail(src[q + 1], src[q + 2], cpu) {
            return true;
        }
        q += len;
    }
    false
}

/// Cold: scan backward from q over WhiteSpace, including non-ASCII. Start of input is a newline.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
fn preceded_by_line_terminator(src: Source, mut q: usize) -> bool {
    let cpu = BASELINE;
    loop {
        if q == 0 {
            return true;
        }
        let b = src[q - 1];
        if b == b'\n' || b == b'\r' {
            return true;
        }
        if is_ws(b, cpu) {
            q -= 1;
            continue;
        }
        if b < 0x80 {
            return false;
        }
        if q >= 3 {
            let (c0, c1, c2) = (src[q - 3], src[q - 2], src[q - 1]);
            if unicode_ws_len(c0, c1, c2, cpu) == 3 {
                if c0 == 0xE2 && is_ls_ps_tail(c1, c2, cpu) {
                    return true;
                }
                q -= 3;
                continue;
            }
        }
        if q >= 2 {
            let (c0, c1) = (src[q - 2], src[q - 1]);
            if unicode_ws_len(c0, c1, 0, cpu) == 2 {
                q -= 2;
                continue;
            }
        }
        return false;
    }
}

#[cfg(test)]
mod tests {
    use oxc_ast::ast::CommentContent;
    use oxc_simd::{Cpu, test_cpus};

    use crate::{PAD, pipeline::source::Source};

    use super::{comment_content, comment_content_at};

    #[test_cpus]
    fn coverage_ignore_file(cpu: impl Cpu) {
        for (source, is_block) in [
            (b"v8 ignore file".as_slice(), true),
            (b"v8 ignore file".as_slice(), false),
            (b"\x0Bv8 ignore file".as_slice(), true),
            (b"v8 ignore file\x0B".as_slice(), true),
            (b"v8 ignore file -- @preserve".as_slice(), true),
            (b"istanbul ignore file".as_slice(), true),
            (b"istanbul ignore file -- generated".as_slice(), false),
        ] {
            assert_eq!(
                comment_content(source, is_block, false, cpu),
                CommentContent::CoverageIgnoreFile
            );
        }

        for source in [
            b"v8 ignore next".as_slice(),
            b"v8 ignore filename",
            b"c8 ignore file",
            b"istanbul ignore next",
        ] {
            assert_eq!(comment_content(source, true, false, cpu), CommentContent::CoverageIgnore);
        }
    }

    #[test_cpus]
    fn unicode_whitespace_before_an_annotation(cpu: impl Cpu) {
        for (body, want) in [
            ("\u{2028}@__KEY__", CommentContent::PropertyKey),
            (" \u{2001}#__NOINLINE__", CommentContent::NoInline),
            ("\u{3000}@__KEY__", CommentContent::PropertyKey),
            ("\u{2500} @__KEY__", CommentContent::None),
        ] {
            let mut bytes = format!("/*{body}*/").into_bytes();
            let n = bytes.len();
            bytes.resize(n + PAD, 0);
            let content =
                comment_content_at(Source::new(&bytes, n), 0, body.len(), true, false, cpu);
            assert_eq!(content, want, "{body:?}");
        }
    }

    #[test_cpus]
    fn compiler_annotations(cpu: impl Cpu) {
        for source in [
            b"@__KEY__".as_slice(),
            b" #__KEY__ ",
            b"\t@__KEY__\n",
            b"\x0B@__KEY__",
            b" \x0B#__KEY__\x0B",
            "\u{a0}@__KEY__\u{a0}".as_bytes(),
            "\u{a0}\x0B@__KEY__\x0B\u{a0}".as_bytes(),
        ] {
            assert_eq!(comment_content(source, true, false, cpu), CommentContent::PropertyKey);
        }

        for source in [
            b"@__NOINLINE__".as_slice(),
            b" #__NOINLINE__ ",
            b"\x0B@__NOINLINE__",
            b"\x0B#__NOINLINE__\x0B",
            b"@__NOINLINE__\x0B ",
            "#__NOINLINE__\u{a0} ".as_bytes(),
            "\u{a0}@__NOINLINE__\u{a0}".as_bytes(),
            "\u{2003} #__NOINLINE__\t\u{3000}".as_bytes(),
        ] {
            assert_eq!(comment_content(source, true, false, cpu), CommentContent::NoInline);
        }

        for source in [
            b"__KEY__".as_slice(),
            b"@ __KEY__",
            b"@__key__",
            b"@__KEY___",
            b"@__KEY__ extra",
            b"__NOINLINE__",
            b"@ __NOINLINE__",
            b"@__noinline__",
            b"#__NOINLINE__ extra",
            b"@__NOINLINE__\xE2\x80",
            "@__KEY__\u{200b}".as_bytes(),
        ] {
            assert_eq!(comment_content(source, true, false, cpu), CommentContent::None);
        }

        assert_eq!(comment_content(b"@__PURE__ extra", true, false, cpu), CommentContent::Pure);
        assert_eq!(comment_content(b"\x0B@__PURE__", true, false, cpu), CommentContent::Pure);
        assert_eq!(
            comment_content(b"#__NO_SIDE_EFFECTS__ extra", true, false, cpu),
            CommentContent::NoSideEffects
        );
        assert_eq!(
            comment_content(b"\x0B#__NO_SIDE_EFFECTS__", true, false, cpu),
            CommentContent::NoSideEffects
        );
        assert_eq!(comment_content(b"\x0B@vite", true, false, cpu), CommentContent::Vite);
        assert_eq!(comment_content(b"\x0B@license", true, false, cpu), CommentContent::Legal);
        assert_eq!(comment_content(b"\x0B@preserve", true, false, cpu), CommentContent::Legal);
        assert_eq!(
            comment_content(b"\x0BwebpackChunkName: \"x\"", true, false, cpu),
            CommentContent::Webpack
        );
        assert_eq!(
            comment_content(b"#__NOINLINE__ @license", true, true, cpu),
            CommentContent::Legal
        );
    }

    #[test_cpus]
    fn turbopack(cpu: impl Cpu) {
        for (source, is_block) in [
            (b" turbopackChunkName: \"x\" ".as_slice(), true),
            (b"turbopackOptional: true".as_slice(), true),
            (b"\tturbopackIgnore: true\n".as_slice(), true),
            (b"\x0BturbopackIgnore: true".as_slice(), true),
            (b" turbopackIgnore: true".as_slice(), false),
        ] {
            assert_eq!(comment_content(source, is_block, false, cpu), CommentContent::Turbopack);
        }

        for source in [b" turbopack ".as_slice(), b" turbopack", b" turbopackignore: true"] {
            assert_eq!(comment_content(source, true, false, cpu), CommentContent::None);
        }

        // Without a magic comment, @license or @preserve still makes it legal
        assert_eq!(
            comment_content(b" turbopack @license ", true, true, cpu),
            CommentContent::Legal
        );
    }
}
