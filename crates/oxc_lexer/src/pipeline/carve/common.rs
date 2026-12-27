use oxc_simd::{Cpu, cpu_multiversion};

use crate::{error::DiagCode, token::TokenKind};

use crate::pipeline::{
    bitmap::{Bitmap, Bitmaps},
    bytes::{hex_digit, is_ls_ps_tail},
    disambiguate::DisambiguateState,
    find::{ByteSet, NEWLINES, find, find_set, len_before32, len_before64},
    kinds::Kinds,
    lanes::Lanes,
    lex::Lex,
    scan::{STRING_BYTES, TemplateEnd, scan_quoted, scan_regex, scan_tmpl_text},
    source::Source,
};

use super::comments::{lex_block_comment, lex_line_comment};

/// What carving stops at outside template substitutions.
pub(super) const OPENER_BYTES: ByteSet<6> = ByteSet::new([b'"', b'`', b'\'', b'/', b'<', b'>']);

/// [`OPENER_BYTES`] with the braces, which are counted inside a template substitution.
pub(super) const OPENER8_BYTES: ByteSet<8> =
    ByteSet::new([b'"', b'`', b'\'', b'/', b'{', b'}', b'<', b'>']);

/// [`OPENER_BYTES`] without the closing angle bracket, which only scripts need.
pub(super) const OPENER_MODULE_BYTES: ByteSet<5> = ByteSet::new([b'"', b'`', b'\'', b'/', b'<']);

/// [`OPENER8_BYTES`] without the closing angle bracket, which only scripts need.
pub(super) const OPENER8_MODULE_BYTES: ByteSet<7> =
    ByteSet::new([b'"', b'`', b'\'', b'/', b'{', b'}', b'<']);

/// What carving stops at in a template substitution, in a source without HTML-like comments.
pub(super) const BRACE_OPENER_BYTES: ByteSet<6> =
    ByteSet::new([b'"', b'`', b'\'', b'/', b'{', b'}']);

/// Kind the token at s and fold s + 1..end into it.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn mark_token(
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    end: usize,
    kind: TokenKind,
    cpu: impl Cpu,
) {
    kinds.set(s, kind);
    if end > s + 1 {
        token_start.clear_range(s + 1, end - 1, cpu);
    }
}

/// Lex the string literal opening at `s`. Returns the resume index. Shared
/// by `carve` and `carve_jsx` JS mode.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn lex_string(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    c: u8,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> usize {
    // Nearly every string has a body of at most 32 bytes, without an escape or a line terminator.
    let window = src.window::<32>(s + 1);
    let len = len_before32(window, &STRING_BYTES, [c], cpu);
    let e = s + 1 + len;
    // The padding is zero, so there is no quote past the end of the source.
    if src[e] == c {
        kinds.set(s, TokenKind::String);
        token_start.clear_short(s + 1, e, cpu);
        lanes.push_short_string(window, len, cpu);
        return e + 1;
    }
    lex_any_string(src, token_start, kinds, s, c, lanes, cpu)
}

/// [`lex_string`] for a string of any length, with escapes, line terminators or no closing quote.
#[cpu_multiversion]
#[inline(never)]
fn lex_any_string(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    c: u8,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> usize {
    let mut saw_nl = false;
    let e = scan_quoted(src, s + 1, c, &mut saw_nl, cpu);
    if saw_nl {
        // The terminator wins over unterminated-at-EOF, same as oxc_parser.
        let end = if e < src.len() { e + 1 } else { src.len() };
        lanes.push_line_terminator_in_string(src.padded(), s, end);
    } else if e >= src.len() {
        lanes.push_diag(s as u32, (src.len() - s) as u32, DiagCode::UnterminatedString);
    }
    let (end, be) = mark_string(src, token_start, kinds, s, c, e, cpu);
    lanes.push_string(src.padded(), s + 1, be, cpu);
    end
}

/// Lex the JSX attribute string at s, which has no escapes and ends at the next matching quote.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn lex_jsx_attribute_string(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    c: u8,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> usize {
    // Most have a body of less than 64 bytes, but lists of class names are often over 32.
    let window = src.window::<64>(s + 1);
    let len = len_before64(window, &const { ByteSet::new([]) }, [c], cpu);
    // The padding is zero, so there is no quote past the end of the source.
    if len < window.len() {
        let e = s + 1 + len;
        kinds.set(s, TokenKind::String);
        token_start.clear_short(s + 1, e, cpu);
        lanes.push_short_string(window, len, cpu);
        return e + 1;
    }
    lex_any_jsx_attribute_string(src, token_start, kinds, s, c, lanes, cpu)
}

/// [`lex_jsx_attribute_string`] for a string of any length or without a closing quote.
#[cpu_multiversion]
#[inline(never)]
fn lex_any_jsx_attribute_string(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    c: u8,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> usize {
    let e = find(src, s + 1, [c], cpu);
    if e >= src.len() {
        lanes.push_diag(s as u32, (src.len() - s) as u32, DiagCode::UnterminatedString);
    }
    let (end, be) = mark_string(src, token_start, kinds, s, c, e, cpu);
    lanes.push_string_raw(src.padded(), s + 1, be, cpu);
    end
}

/// Mark the string at s, closed by the quote at e unless e is the end; returns end and body end.
#[cpu_multiversion]
#[inline(always)]
fn mark_string(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    c: u8,
    e: usize,
    cpu: impl Cpu,
) -> (usize, usize) {
    let end = if e < src.len() { e + 1 } else { src.len() };
    mark_token(token_start, kinds, s, end, TokenKind::String, cpu);
    let be = if e < src.len() {
        e
    } else if src.len() > s + 1 && src[src.len() - 1] == c {
        src.len() - 1
    } else {
        src.len()
    };
    (end, be)
}

/// [`lex_template_segment`], and then the short substitutions after it, each with its segment.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn lex_template_segments(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    head_kind: TokenKind,
    flat_kind: TokenKind,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> (usize, bool) {
    let (mut end, mut opened) =
        lex_template_segment(src, token_start, kinds, s, head_kind, flat_kind, lanes, cpu);
    while opened {
        let brace = end + len_before32(src.window(end), &OPENER8_BYTES, [], cpu);
        if src[brace] != b'}' {
            break;
        }
        let (middle, tail) = (TokenKind::TemplateMiddle, TokenKind::TemplateTail);
        (end, opened) =
            lex_template_segment(src, token_start, kinds, brace, middle, tail, lanes, cpu);
    }
    (end, opened)
}

/// Lex the template text segment starting at `s` (a backtick or a
/// substitution-closing `}`): `head_kind` if it ends in `${`, `flat_kind` if
/// it closes or runs to EOF. Returns `(resume index, substitution opened)`;
/// the caller pushes its own nesting frame.
#[cpu_multiversion]
#[inline(always)]
fn lex_template_segment(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    head_kind: TokenKind,
    flat_kind: TokenKind,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> (usize, bool) {
    // Most segments have less than 64 bytes, without an escape or a carriage return.
    let window = src.window::<64>(s + 1);
    let len = len_before64(window, &TEMPLATE_STOP_BYTES, [], cpu);
    // A dollar sign at the end of the window needs the byte after it.
    let (stop, after) = if len < 63 { (window[len], window[len + 1]) } else { (0, 0) };
    // The padding is zero, so neither is past the end of the source.
    let opens_substitution = stop == b'$' && after == b'{';
    if opens_substitution || stop == b'`' {
        kinds.set(s, if opens_substitution { head_kind } else { flat_kind });
        let end = s + 2 + len + usize::from(opens_substitution);
        token_start.clear_short(s + 1, end - 1, cpu);
        lanes.push_short_template(window, len, cpu);
        return (end, opens_substitution);
    }
    lex_any_template_segment(src, token_start, kinds, s, head_kind, flat_kind, lanes, cpu)
}

/// [`lex_template_segment`] for a segment of any length, with escapes, carriage returns or no end.
#[cpu_multiversion]
#[inline(never)]
fn lex_any_template_segment(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    s: usize,
    head_kind: TokenKind,
    flat_kind: TokenKind,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> (usize, bool) {
    let (end, ended_by) = scan_tmpl_text(src, s + 1, cpu);
    if ended_by == TemplateEnd::Unterminated {
        lanes.push_diag(s as u32, (end - s) as u32, DiagCode::UnterminatedTemplate);
    }
    let opens_substitution = ended_by == TemplateEnd::Substitution;
    let kind = if opens_substitution { head_kind } else { flat_kind };
    mark_token(token_start, kinds, s, end, kind, cpu);
    lanes.push_template(src.padded(), s + 1, end - ended_by.delimiter_len(), cpu);
    (end, opens_substitution)
}

/// What ends a template segment, or needs a closer look.
const TEMPLATE_STOP_BYTES: ByteSet<4> = ByteSet::new([b'`', b'\\', b'$', b'\r']);

/// The template substitutions open at the carve position, innermost last, with their open braces.
#[derive(Default)]
pub(in crate::pipeline) struct Substitutions(Vec<u32>);

impl Substitutions {
    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Lex the template at the backtick at s, opening a substitution if it ends in a dollar brace.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn lex_template(
        &mut self,
        src: Source,
        token_start: Bitmap,
        kinds: Kinds,
        s: usize,
        lanes: &mut Lanes,
        cpu: impl Cpu,
    ) -> usize {
        let (head, flat) = (TokenKind::TemplateHead, TokenKind::TemplateNoSub);
        let (end, opened) =
            lex_template_segments(src, token_start, kinds, s, head, flat, lanes, cpu);
        if opened {
            self.0.push(0);
        }
        end
    }

    pub(super) fn open_brace(&mut self) {
        let top = self.0.len() - 1;
        self.0[top] += 1;
    }

    /// Close a nested brace, or else the substitution and lex the template text after it.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn close_brace(
        &mut self,
        src: Source,
        token_start: Bitmap,
        kinds: Kinds,
        s: usize,
        lanes: &mut Lanes,
        cpu: impl Cpu,
    ) -> usize {
        let top = self.0.len() - 1;
        if self.0[top] > 0 {
            self.0[top] -= 1;
            return s + 1;
        }
        self.0.pop();
        let (middle, tail) = (TokenKind::TemplateMiddle, TokenKind::TemplateTail);
        let (end, opened) =
            lex_template_segments(src, token_start, kinds, s, middle, tail, lanes, cpu);
        if opened {
            self.0.push(0);
        }
        end
    }
}

/// Lex a hashbang line at the start of the source; returns where carving resumes, 0 without one.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn lex_hashbang(src: Source, token_start: Bitmap, kinds: Kinds, cpu: impl Cpu) -> usize {
    if !(src.len() >= 2 && src[0] == b'#' && src[1] == b'!') {
        return 0;
    }
    let end = find_line_terminator(src, 2, cpu);
    kinds.set(0, TokenKind::Hashbang);
    token_start.clear_range(1, end - 1, cpu);
    if end < src.len() {
        token_start.set(end, cpu);
    }
    end
}

/// Whether the brace at s opens the code point of a backslash-u escape.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn is_unicode_escape_brace(src: Source, s: usize, _cpu: impl Cpu) -> bool {
    s >= 2 && src[s - 1] == b'u' && src[s - 2] == b'\\'
}

/// The `/` dispatch shared by `carve` and `carve_jsx` JS mode: line comment,
/// block comment, regex, `/=`, or a bare slash left for `coalesce`.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn lex_slash(
    lex: Lex,
    s: usize,
    lanes: &mut Lanes,
    disambiguate: &mut DisambiguateState,
    cpu: impl Cpu,
) -> usize {
    let Lex { src, bitmaps, kinds, .. } = lex;
    let Bitmaps { token_start, word, op_char, .. } = *bitmaps;
    let d = if s + 1 < src.len() { src[s + 1] } else { 0 };
    if d == b'/' {
        lex_line_comment(src, token_start, kinds, s, lanes, cpu)
    } else if d == b'*' {
        lex_block_comment(src, token_start, kinds, s, lanes, cpu)
    } else if disambiguate.not_operator_position(lex, s, cpu) {
        lex_regex(src, token_start, kinds, word, s, lanes, cpu)
    } else if s + 1 < src.len() && src[s + 1] == b'=' {
        // `/=`: absorb the `=`.
        kinds.set(s, TokenKind::SlashEq);
        token_start.clear(s + 1, cpu);
        op_char.clear(s + 1, cpu);
        s + 2
    } else {
        s + 1
    }
}

/// Lex the regex literal at `s` (the regex-vs-division decision is already
/// made): body, flag run, diagnostics. Returns the resume index.
#[cpu_multiversion]
#[inline(always)]
fn lex_regex(
    src: Source,
    token_start: Bitmap,
    kinds: Kinds,
    word: Bitmap,
    s: usize,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) -> usize {
    let (e, nl_at) = scan_regex(src, s + 1, cpu);
    let fs = if e < src.len() { e + 1 } else { src.len() };
    if let Some(nl_at) = nl_at {
        // oxc_parser reports a line terminator in the body as "unterminated"
        // with a span ending just past the first one, even when a later `/`
        // closes our token.
        lanes.push_diag(s as u32, (nl_at + 1 - s) as u32, DiagCode::LineTerminatorInRegexp);
    } else if e >= src.len() {
        lanes.push_diag(s as u32, (src.len() - s) as u32, DiagCode::UnterminatedRegexp);
    }
    let mut end = fs;
    if end < src.len() && word.get(end, cpu) {
        end = word.next0(end, src.len(), cpu);
    }
    mark_token(token_start, kinds, s, end, TokenKind::RegExp, cpu);
    lanes.push_regex_flags(src.padded(), fs, end, cpu);
    end
}

/// Skip the payload of a brace-form unicode escape whose `{` is at `s`: the
/// escape was already joined into its identifier by `misc_pre`, and its
/// braces must not count toward substitution nesting.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn skip_unicode_brace_escape(src: Source, s: usize, cpu: impl Cpu) -> usize {
    let mut j = s + 1;
    while j < src.len() && hex_digit(src[j], cpu).is_some() {
        j += 1;
    }
    if j < src.len() && src[j] == b'}' {
        j += 1;
    }
    j
}

/// First ECMAScript LineTerminator at/after `i`: LF, CR, or the 3-byte LS/PS
/// (U+2028/U+2029). Stops at LS/PS too, so the hashbang scan cannot run
/// through one. A 0xE2 that isn't LS/PS keeps scanning; the 2-byte confirm
/// past a trailing 0xE2 reads the pad, which can never match 0x80.
#[cpu_multiversion]
#[inline]
pub(super) fn find_line_terminator(src: Source, mut i: usize, cpu: impl Cpu) -> usize {
    loop {
        let p = find_set(src, i, &NEWLINES, [0xE2], cpu);
        if p >= src.len() {
            return src.len();
        }
        if src[p] != 0xE2 || is_ls_ps_tail(src[p + 1], src[p + 2], cpu) {
            return p;
        }
        i = p + 1;
    }
}
