use oxc_simd::{BASELINE, Cpu, cpu_multiversion, cpu_version};
use oxc_syntax::identifier::{is_identifier_part, is_identifier_start};

use crate::{
    error::{DiagCode, DiagSeverity, Diagnostic},
    token::StringSpan,
};

use crate::pipeline::{
    bytes::{hex_digit, is_ls_ps_tail},
    find::{ByteSet, hits32},
};

use super::Lanes;

impl Lanes {
    /// Line terminator in a string, with oxc_parser's exact span: opener
    /// through the first unescaped CR/LF (for CRLF only the CR). Escaped
    /// terminators are legal LineContinuations and are skipped the way the
    /// parser's escape reader skips them. LS/PS are legal string content.
    ///
    /// As it's cold code, it's compiled only once, not separately for each CPU feature set.
    /// `#[inline(never)]` stops it being inlined into the separate copies of its callers.
    #[cpu_version(Generic)]
    #[cold]
    #[inline(never)]
    pub(crate) fn push_line_terminator_in_string(&mut self, src: &[u8], s: usize, end: usize) {
        let mut i = s + 1; // past the opening quote
        let mut term_end = end; // fallback (unreachable: the scanner saw a terminator)
        while i < end {
            match src[i] {
                b'\\' => {
                    i += 1;
                    if i < end && src[i] == b'\r' {
                        i += 1;
                        if i < end && src[i] == b'\n' {
                            i += 1;
                        }
                    } else {
                        i += 1;
                    }
                }
                b'\r' | b'\n' => {
                    term_end = i + 1;
                    break;
                }
                _ => i += 1,
            }
        }
        self.push_diag(s as u32, (term_end - s) as u32, DiagCode::LineTerminatorInString);
    }

    /// `EMIT`: report malformed escapes while cooking - strings only, since
    /// template escapes are legal when tagged (the parser owns that error).
    /// `CRLF`: normalize raw CRLF/CR to LF per the template TV rule
    /// (ECMA-262 12.9.6.1). Monomorphized out of copies that don't need them.
    #[cpu_multiversion]
    #[inline]
    fn cook<const EMIT: bool, const CRLF: bool>(
        &mut self,
        src: &[u8],
        bs: u32,
        be: u32,
        cpu: impl Cpu,
    ) -> (StringSpan, bool) {
        let ss = self.cooked.len();
        let (mut lone, mut nes) = (false, false);
        let mut i = bs;
        // Copy whole windows, which takes one move each, up to one with something to decode.
        while i < be {
            let window = src[i as usize..].first_chunk::<32>().unwrap();
            if escapes::<CRLF>(window, cpu).trailing_zeros() < (be - i).min(32) {
                break;
            }
            self.cooked.extend_from_slice(window);
            i += 32;
        }
        if i < be {
            let Self { cooked, diags, .. } = self;
            (lone, nes) = cook_decode::<EMIT, CRLF>(src, i, be, ss, cooked, diags, cpu);
        } else {
            // The last window goes past the end of the string.
            self.cooked.truncate(ss + be.saturating_sub(bs) as usize);
        }
        let ss = ss as u32;
        let we = self.cooked.len() as u32;
        (StringSpan::new(ss, we & StringSpan::END_MASK, lone, cpu), nes)
    }

    #[cpu_multiversion]
    #[inline(always)]
    pub(crate) fn push_string(&mut self, src: &[u8], bs: usize, be: usize, cpu: impl Cpu) {
        let (sp, _) = self.cook::<true, false>(src, bs as u32, be as u32, cpu);
        self.strings.push(sp);
    }

    /// Push the string whose body is the first len bytes of window, none of which is a backslash.
    #[cpu_multiversion]
    #[inline(always)]
    pub(crate) fn push_short_string<const W: usize>(
        &mut self,
        window: &[u8; W],
        len: usize,
        cpu: impl Cpu,
    ) {
        let span = self.cook_short(window, len, cpu);
        self.strings.push(span);
    }

    /// Push the template segment whose text is the first len bytes of window, with nothing to decode.
    #[cpu_multiversion]
    #[inline(always)]
    pub(crate) fn push_short_template<const W: usize>(
        &mut self,
        window: &[u8; W],
        len: usize,
        cpu: impl Cpu,
    ) {
        let span = self.cook_short(window, len, cpu);
        self.templates.push(span);
    }

    #[cpu_multiversion]
    #[inline(always)]
    fn cook_short<const W: usize>(
        &mut self,
        window: &[u8; W],
        len: usize,
        cpu: impl Cpu,
    ) -> StringSpan {
        let start = self.cooked.len();
        // Copying the whole window takes a move or two, where a copy of len bytes needs a call.
        self.cooked.extend_from_slice(window);
        self.cooked.truncate(start + len);
        let end = (start + len) as u32 & StringSpan::END_MASK;
        StringSpan::new(start as u32, end, false, cpu)
    }

    #[cpu_multiversion]
    #[inline(always)]
    pub(crate) fn push_template(&mut self, src: &[u8], bs: usize, be: usize, cpu: impl Cpu) {
        let (sp, nes) = self.cook::<false, true>(src, bs as u32, be as u32, cpu);
        // A NotEscapeSequence means cooked = None per the grammar; legality
        // depends on tagged-ness (parser context), so the span carries a
        // marker instead of a diagnostic.
        self.templates.push(if nes { sp.with_cooked_invalid(cpu) } else { sp });
    }

    /// Push a string value verbatim. JSX attribute strings have no backslash
    /// escapes; the value is the raw slice between the quotes.
    #[cpu_multiversion]
    #[inline]
    pub(crate) fn push_string_raw(&mut self, src: &[u8], bs: usize, be: usize, cpu: impl Cpu) {
        let ss = self.cooked.len() as u32;
        if be <= bs {
            self.strings.push(StringSpan::new(ss, ss & StringSpan::END_MASK, false, cpu));
            return;
        }
        let body = &src[bs..be];
        self.cooked.extend_from_slice(body);
        let we = ss + body.len() as u32;
        self.strings.push(StringSpan::new(ss, we & StringSpan::END_MASK, false, cpu));
    }

    /// Cook an escaped identifier and report its invalid escapes. An invalid escape adds nothing
    /// to the value (`x\uD800y` cooks to `xy`), so the value is UTF-8 whenever the source is.
    ///
    /// As it's cold code, it's compiled only once, not separately for each CPU feature set.
    /// `#[inline(never)]` stops it being inlined into the separate copies of its callers.
    #[cpu_version(Generic)]
    #[cold]
    #[inline(never)]
    pub(crate) fn push_atom(&mut self, src: &[u8], bs: usize, be: usize) {
        let ss = self.cooked.len() as u32;
        let mut i = bs;
        while let Some(p) = memchr::memchr(b'\\', &src[i..be]) {
            self.cooked.extend_from_slice(&src[i..i + p]);
            // For private names `bs` is already past the `#`.
            let (ch, next) = self.ident_escape(src, i + p + 1, be, i + p == bs);
            if let Some(ch) = ch {
                self.cooked.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
            }
            i = next;
        }
        self.cooked.extend_from_slice(&src[i..be]);
        let we = self.cooked.len() as u32;
        self.atoms.push(StringSpan::new(ss, we & StringSpan::END_MASK, false, BASELINE));
    }

    /// The char a well-formed escape decodes to, if an identifier can have it there.
    /// A non-identifier char (`var \u0020 = 1`): oxc_parser reports the decoded char
    /// with an empty span after the escape. We emit `(end, 0)`; the bridge recognizes
    /// the len-0 shape and decodes the escape text backward to recover the char.
    #[cpu_version(Generic)]
    fn ident_char(&mut self, value: u32, at_start: bool, start: usize, end: usize) -> Option<char> {
        let Some(ch) = char::from_u32(value) else {
            self.push_bad_ident_escape(start, end); // a lone surrogate
            return None;
        };
        let ok = if at_start { is_identifier_start(ch) } else { is_identifier_part(ch) };
        if !ok {
            self.push_diag(end as u32, 0, DiagCode::UnexpectedCharacter);
            return None;
        }
        Some(ch)
    }

    /// The char of the escape whose `u` is at `start`, if it's valid there, and where the
    /// escape ends. Diagnostics mirror oxc_parser's consumption exactly: spans start after
    /// the backslash and end where the parser's scanner stopped.
    #[cpu_version(Generic)]
    fn ident_escape(
        &mut self,
        src: &[u8],
        start: usize,
        be: usize,
        at_start: bool,
    ) -> (Option<char>, usize) {
        #[cpu_version(Generic)]
        fn hex4(src: &[u8], mut k: usize, be: usize) -> (Option<u32>, usize) {
            let cpu = BASELINE;

            let mut v = 0u32;
            for _ in 0..4 {
                if k >= be {
                    return (None, k);
                }
                let Some(h) = hex_digit(src[k], cpu) else { return (None, k) };
                v = (v << 4) | u32::from(h);
                k += 1;
            }
            (Some(v), k)
        }

        let cpu = BASELINE;

        if start >= be || src[start] != b'u' {
            // Unreachable via scan_ident_esc, but mirror the parser
            // defensively: consume one char, span = it.
            self.push_diag(start as u32, u32::from(start < be), DiagCode::InvalidIdentifierEscape);
            return (None, (start + 1).min(be));
        }
        let mut k = start + 1; // after `u`
        if k < be && src[k] == b'{' {
            k += 1;
            let mut value: u32 = 0;
            let mut any = false;
            let mut over = false;
            while k < be {
                let Some(h) = hex_digit(src[k], cpu) else { break };
                value = (value << 4) | u32::from(h);
                any = true;
                k += 1;
                if value > 0x0010_FFFF {
                    over = true; // parser bails right after this digit
                    break;
                }
            }
            if !over && any && k < be && src[k] == b'}' {
                k += 1; // `}` consumed only on the well-formed path
                return (self.ident_char(value, at_start, start, k), k);
            }
            // overflow / no digits / missing `}`: end = parser stop
            self.push_bad_ident_escape(start, k);
            // The token runs on to the end of the escape (`\u{110000}`), and none of it is kept.
            while k < be && hex_digit(src[k], cpu).is_some() {
                k += 1;
            }
            return (None, k + usize::from(k < be && src[k] == b'}'));
        }
        let (h1, e1) = hex4(src, k, be);
        let Some(high) = h1 else {
            self.push_bad_ident_escape(start, e1);
            return (None, e1);
        };
        if (0xD800..=0xDBFF).contains(&high)
            && e1 + 1 < be
            && src[e1] == b'\\'
            && src[e1 + 1] == b'u'
        {
            let (low, low_end) = hex4(src, e1 + 2, be);
            if low.is_some_and(|low| (0xDC00..=0xDFFF).contains(&low)) {
                // A well-formed pair is still invalid in identifiers: one diag over both escapes.
                self.push_bad_ident_escape(start, low_end);
                return (None, low_end);
            }
            // Not a valid low: the parser rewinds and reports the first escape alone.
        }
        (self.ident_char(high, at_start, start, e1), e1)
    }

    /// An invalid escape in an identifier, spanning from after its backslash to end.
    #[cpu_version(Generic)]
    fn push_bad_ident_escape(&mut self, start: usize, end: usize) {
        self.push_diag(start as u32, (end - start) as u32, DiagCode::InvalidIdentifierEscape);
    }
}

/// Bits of the backslashes in window, and of the raw CRs when CR is set.
#[cpu_multiversion]
#[inline(always)]
fn escapes<const CR: bool>(window: &[u8; 32], cpu: impl Cpu) -> u32 {
    let none = const { ByteSet::new([]) };
    if CR {
        // Templates also decode when a raw CR needs LF-normalizing.
        hits32(window, &none, [b'\\', b'\r'], cpu)
    } else {
        hits32(window, &none, [b'\\'], cpu)
    }
}

#[cpu_multiversion]
#[inline]
fn push_cp(out: &mut [u8], mut wi: u32, cp: u32, surrogate: &mut bool, _cpu: impl Cpu) -> u32 {
    if cp <= 0x7F {
        out[wi as usize] = cp as u8;
        wi += 1;
    } else if cp <= 0x7FF {
        out[wi as usize] = 0xC0 | ((cp >> 6) as u8);
        out[(wi + 1) as usize] = 0x80 | ((cp & 0x3F) as u8);
        wi += 2;
    } else if (0xD800..=0xDFFF).contains(&cp) {
        *surrogate = true;
        wi = push_surrogate(out, wi, cp);
    } else if cp <= 0xFFFF {
        out[wi as usize] = 0xE0 | ((cp >> 12) as u8);
        out[(wi + 1) as usize] = 0x80 | (((cp >> 6) & 0x3F) as u8);
        out[(wi + 2) as usize] = 0x80 | ((cp & 0x3F) as u8);
        wi += 3;
    } else if cp <= 0x10FFFF {
        out[wi as usize] = 0xF0 | ((cp >> 18) as u8);
        out[(wi + 1) as usize] = 0x80 | (((cp >> 12) & 0x3F) as u8);
        out[(wi + 2) as usize] = 0x80 | (((cp >> 6) & 0x3F) as u8);
        out[(wi + 3) as usize] = 0x80 | ((cp & 0x3F) as u8);
        wi += 4;
    } else {
        out[wi as usize] = 0xEF;
        out[(wi + 1) as usize] = 0xBF;
        out[(wi + 2) as usize] = 0xBD;
        wi += 3;
    }
    wi
}

// A trail surrogate written right after a lead combines with it into one char.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
fn push_surrogate(out: &mut [u8], wi: u32, cp: u32) -> u32 {
    let w = wi as usize;
    if cp >= 0xDC00 && w >= 3 && out[w - 3] == 0xED && out[w - 2] & 0xF0 == 0xA0 {
        let lead = 0xD000 | (u32::from(out[w - 2] & 0x3F) << 6) | u32::from(out[w - 1] & 0x3F);
        if let Some(ch) = char::from_u32(0x10000 + ((lead - 0xD800) << 10) + (cp - 0xDC00)) {
            ch.encode_utf8(&mut out[w - 3..]);
            return wi + 1;
        }
    }
    out[w] = 0xE0 | ((cp >> 12) as u8);
    out[w + 1] = 0x80 | (((cp >> 6) & 0x3F) as u8);
    out[w + 2] = 0x80 | ((cp & 0x3F) as u8);
    wi + 3
}

#[cpu_version(Generic)]
#[cold]
#[inline(never)]
fn has_lone_surrogate(cooked: &[u8]) -> bool {
    cooked.windows(2).any(|w| w[0] == 0xED && w[1] >= 0xA0)
}

#[cpu_multiversion]
#[inline]
fn emit_oct(
    src: &[u8],
    out: &mut [u8],
    mut wi: u32,
    mut i: u32,
    be: u32,
    mut val: u32,
    _cpu: impl Cpu,
) -> (u32, u32) {
    let mut cnt = 1;
    while cnt < 3 && i < be {
        let dd = src[i as usize];
        if !(b'0'..=b'7').contains(&dd) {
            break;
        }
        let nx = val * 8 + (dd - b'0') as u32;
        if nx > 0xFF {
            break;
        }
        val = nx;
        i += 1;
        cnt += 1;
    }
    if val < 0x80 {
        out[wi as usize] = val as u8;
        wi += 1;
    } else {
        out[wi as usize] = 0xC0 | ((val >> 6) as u8);
        out[(wi + 1) as usize] = 0x80 | ((val & 0x3F) as u8);
        wi += 2;
    }
    (wi, i)
}

/// Bad string escape, with oxc_parser's span: the backslash to just past the
/// last byte its escape scanner consumed.
///
/// As it's cold code, it's compiled only once, not separately for each CPU feature set.
/// `#[inline(never)]` stops it being inlined into the separate copies of its callers.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
fn push_escape_diag(diags: &mut Vec<Diagnostic>, off: u32, end: u32) {
    diags.push(Diagnostic {
        off,
        len: end - off,
        code: DiagCode::InvalidUnicodeEscape,
        severity: DiagSeverity::Error,
    });
}

/// Decode padded[bs..be], the rest of a literal whose start is in cooked from ss on.
#[cpu_multiversion]
#[inline(never)]
fn cook_decode<const EMIT: bool, const CRLF: bool>(
    padded: &[u8],
    bs: u32,
    be: u32,
    ss: usize,
    cooked: &mut Vec<u8>,
    diags: &mut Vec<Diagnostic>,
    cpu: impl Cpu,
) -> (bool, bool) {
    let src = &padded[..be as usize];
    let mut wi = (cooked.len() - ss) as u32;
    // Decoding never lengthens, so there's room for the body, and for the rest of a window.
    cooked.resize(cooked.len() + (be - bs) as usize + 32, 0);
    let out = &mut cooked[ss..];
    let mut i = bs;
    let mut surrogate = false;
    // NotEscapeSequence per the template grammar (bad \u or \x, octal, \8,
    // \9): push_template marks the span cooked-invalid from it, the stand-in
    // for oxc_parser's cooked = None.
    let mut nes = false;
    while i < be {
        // Copy a whole window, of which the bytes before its first backslash or raw CR count.
        let window = padded[i as usize..].first_chunk::<32>().unwrap();
        *out[wi as usize..].first_chunk_mut::<32>().unwrap() = *window;
        let copied = escapes::<CRLF>(window, cpu).trailing_zeros().min(be - i);
        wi += copied;
        i += copied;
        if copied == 32 || i == be {
            continue;
        }
        let b = src[i as usize];
        // template TV: raw CRLF / CR normalize to LF
        if CRLF && b == b'\r' {
            out[wi as usize] = b'\n';
            wi += 1;
            i += 1;
            if i < be && src[i as usize] == b'\n' {
                i += 1;
            }
            continue;
        }
        if i + 1 >= be {
            out[wi as usize] = b;
            wi += 1;
            i += 1;
            continue;
        }
        let nb = src[(i + 1) as usize];
        i += 2;
        match nb {
            b'b' => {
                out[wi as usize] = 0x08;
                wi += 1;
            }
            b'f' => {
                out[wi as usize] = 0x0C;
                wi += 1;
            }
            b'n' => {
                out[wi as usize] = b'\n';
                wi += 1;
            }
            b'r' => {
                out[wi as usize] = b'\r';
                wi += 1;
            }
            b't' => {
                out[wi as usize] = b'\t';
                wi += 1;
            }
            b'v' => {
                out[wi as usize] = 0x0B;
                wi += 1;
            }
            b'0' => {
                let nd = i < be && src[i as usize].is_ascii_digit();
                if !nd {
                    out[wi as usize] = 0;
                    wi += 1;
                } else {
                    nes = true; // octal after backslash-0: NotEscapeSequence in templates
                    let (nwi, ni) = emit_oct(src, out, wi, i, be, 0, cpu);
                    wi = nwi;
                    i = ni;
                }
            }
            b'\\' | b'\'' | b'"' | b'`' => {
                out[wi as usize] = nb;
                wi += 1;
            }
            b'\n' => {}
            b'\r' => {
                if i < be && src[i as usize] == b'\n' {
                    i += 1;
                }
            }
            b'x' => {
                // The parser's span runs to just past the leading valid hex.
                if i + 2 <= be {
                    let a = hex_digit(src[i as usize], cpu);
                    let c = hex_digit(src[(i + 1) as usize], cpu);
                    if let (Some(a), Some(c)) = (a, c) {
                        let v = (u32::from(a) << 4) | u32::from(c);
                        if v < 0x80 {
                            out[wi as usize] = v as u8;
                            wi += 1;
                        } else {
                            out[wi as usize] = 0xC0 | ((v >> 6) as u8);
                            out[(wi + 1) as usize] = 0x80 | ((v & 0x3F) as u8);
                            wi += 2;
                        }
                        i += 2;
                    } else {
                        out[wi as usize] = b'x';
                        wi += 1;
                        nes = true;
                        if EMIT {
                            push_escape_diag(diags, i - 2, i + u32::from(a.is_some()));
                        }
                    }
                } else {
                    out[wi as usize] = b'x';
                    wi += 1;
                    nes = true;
                    if EMIT {
                        let k = i < be && hex_digit(src[i as usize], cpu).is_some();
                        push_escape_diag(diags, i - 2, i + u32::from(k));
                    }
                }
            }
            b'u' => {
                let esc = i - 2; // backslash offset, for code-7 spans
                if i < be && src[i as usize] == b'{' {
                    let mut k = i + 1;
                    let mut cp: u32 = 0;
                    let mut any = false;
                    // The parser bails on the digit that pushes the value
                    // past 0x10FFFF. Latch that point in-loop: `cp` wraps, so
                    // a post-loop range check would miss inputs like
                    // `\u{100000041}`.
                    let mut over_end: u32 = 0;
                    while k < be && src[k as usize] != b'}' {
                        if let Some(h) = hex_digit(src[k as usize], cpu) {
                            cp = (cp << 4) | (h as u32);
                            any = true;
                            k += 1;
                            if cp > 0x0010_FFFF && over_end == 0 {
                                over_end = k;
                            }
                        } else {
                            break;
                        }
                    }
                    if k < be && src[k as usize] == b'}' && any {
                        wi = push_cp(out, wi, cp, &mut surrogate, cpu);
                        i = k + 1;
                        if over_end != 0 {
                            nes = true;
                        }
                        if EMIT && over_end != 0 {
                            // out of range but well-formed (`\u{110000}`):
                            // cooked value (U+FFFD) unchanged, diagnostic only
                            push_escape_diag(diags, esc, over_end);
                        }
                    } else {
                        out[wi as usize] = b'u';
                        wi += 1;
                        i = k;
                        nes = true;
                        if EMIT {
                            push_escape_diag(diags, esc, if over_end != 0 { over_end } else { k });
                        }
                    }
                } else if i + 4 <= be {
                    let a = hex_digit(src[i as usize], cpu);
                    let b2 = hex_digit(src[(i + 1) as usize], cpu);
                    let c = hex_digit(src[(i + 2) as usize], cpu);
                    let d = hex_digit(src[(i + 3) as usize], cpu);
                    if let (Some(a), Some(b2), Some(c), Some(d)) = (a, b2, c, d) {
                        let cp = ((a as u32) << 12)
                            | ((b2 as u32) << 8)
                            | ((c as u32) << 4)
                            | (d as u32);
                        i += 4;
                        wi = push_cp(out, wi, cp, &mut surrogate, cpu);
                    } else {
                        out[wi as usize] = b'u';
                        wi += 1;
                        nes = true;
                        if EMIT {
                            // span covers the leading valid hex run
                            let j = u32::from(a.is_some())
                                + u32::from(a.is_some() && b2.is_some())
                                + u32::from(a.is_some() && b2.is_some() && c.is_some());
                            push_escape_diag(diags, esc, i + j);
                        }
                    }
                } else {
                    out[wi as usize] = b'u';
                    wi += 1;
                    nes = true;
                    if EMIT {
                        let mut k = i;
                        while k < be && hex_digit(src[k as usize], cpu).is_some() {
                            k += 1;
                        }
                        push_escape_diag(diags, esc, k);
                    }
                }
            }
            b'1'..=b'7' => {
                nes = true; // octal escape: NotEscapeSequence in templates
                let (nwi, ni) = emit_oct(src, out, wi, i, be, (nb - b'0') as u32, cpu);
                wi = nwi;
                i = ni;
            }
            b'8' | b'9' => {
                // NonOctalDecimalEscape: cooks to the digit, valid in sloppy
                // strings, NotEscapeSequence in templates.
                nes = true;
                out[wi as usize] = nb;
                wi += 1;
            }
            _ => {
                // Escaped LS/PS is a LineContinuation and cooks to nothing.
                // Every other char is an identity escape: its bytes flow
                // through (the lead here, continuations via the plain copy).
                if nb == 0xE2
                    && i + 2 <= be
                    && is_ls_ps_tail(src[i as usize], src[(i + 1) as usize], cpu)
                {
                    i += 2;
                } else {
                    out[wi as usize] = nb;
                    wi += 1;
                }
            }
        }
    }
    cooked.truncate(ss + wi as usize);
    (surrogate && has_lone_surrogate(&cooked[ss..]), nes)
}

#[cfg(test)]
mod tests {
    use oxc_simd::test_cpus;

    use super::*;

    /// Push template `body` to a new [`Lanes`] with CPU feature set `cpu`,
    /// and return its cooked bytes.
    #[cpu_multiversion]
    fn push_tpl(body: &[u8], cpu: impl Cpu) -> Vec<u8> {
        let mut padded = body.to_vec();
        padded.extend_from_slice(&[0u8; 64]);
        let mut l = Lanes::default();
        l.push_template(&padded, 0, body.len(), cpu);
        let sp = l.templates[0];
        let s = (sp.start & StringSpan::START_MASK) as usize;
        let e = (sp.end_and_flags & StringSpan::END_MASK) as usize;
        l.cooked[s..e].to_vec()
    }

    #[test_cpus]
    fn push_template_normalizes_raw_cr(cpu: impl Cpu) {
        assert_eq!(push_tpl(b"a\r\nb", cpu), b"a\nb");
        assert_eq!(push_tpl(b"a\rb", cpu), b"a\nb");
        assert_eq!(push_tpl(br"a\r\nb\`c", cpu), b"a\r\nb`c");
        assert_eq!(push_tpl(b"a\r\nb\\`c", cpu), b"a\nb`c");
    }

    #[test_cpus]
    fn push_template_keeps_escaped_cr_lf(cpu: impl Cpu) {
        assert_eq!(push_tpl(br"\r\n", cpu), b"\r\n");
        assert_eq!(push_tpl(br"\r", cpu), b"\r");
        assert_eq!(push_tpl(b"\r\n", cpu), b"\n");
    }

    /// Whole windows are copied up to the first with something to decode.
    #[test_cpus]
    fn push_template_decodes_in_any_window(cpu: impl Cpu) {
        for len in 0..70 {
            let text = "a".repeat(len);
            assert_eq!(push_tpl(text.as_bytes(), cpu), text.as_bytes());
            let body = format!("{text}\\t{text}\r\n{text}");
            assert_eq!(
                push_tpl(body.as_bytes(), cpu),
                format!("{text}\t{text}\n{text}").as_bytes()
            );
        }
    }

    /// Invalid UTF-8, but its lead surrogate still joins the escape in the next window.
    #[test_cpus]
    fn push_template_joins_a_raw_lead_surrogate(cpu: impl Cpu) {
        let mut body = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaa\xED\xA0\xBD".to_vec();
        body.extend_from_slice(br"\uDE00");
        assert_eq!(push_tpl(&body, cpu)[29..], *"\u{1F600}".as_bytes());
    }

    /// Cook string `body` with [`cook_decode`] and CPU feature set `cpu`.
    /// Returns the cooked bytes, and whether they contain a lone surrogate.
    #[cpu_multiversion]
    fn cook(body: &[u8], cpu: impl Cpu) -> (Vec<u8>, bool) {
        let mut padded = body.to_vec();
        padded.extend_from_slice(&[0u8; 32]);
        let mut out = Vec::new();
        let mut diags = Vec::new();
        let (lone, _) =
            cook_decode::<true, false>(&padded, 0, body.len() as u32, 0, &mut out, &mut diags, cpu);
        (out, lone)
    }

    /// The "detection only" guarantee: EMIT=true must cook byte-identically
    /// to EMIT=false on every malformed escape (fallback chars preserved).
    #[test_cpus]
    fn emit_does_not_change_cooked_bytes(cpu: impl Cpu) {
        for body in [
            br"\u{110000}".as_slice(),
            br"\uZZZZ",
            br"\xGG",
            br"\u{}",
            br"\u{12",
            br"\u{xyz",
            br"\x4G",
            br"\u004",
        ] {
            let mut padded = body.to_vec();
            padded.extend_from_slice(&[0u8; 32]);
            let (mut out_t, mut out_f) = (Vec::new(), Vec::new());
            let mut diags = Vec::new();
            let n = body.len() as u32;
            cook_decode::<true, false>(&padded, 0, n, 0, &mut out_t, &mut diags, cpu);
            cook_decode::<false, false>(&padded, 0, n, 0, &mut out_f, &mut Vec::new(), cpu);
            assert_eq!(out_t, out_f);
            assert!(
                !diags.is_empty(),
                "expected a diagnostic for {:?}",
                String::from_utf8_lossy(body)
            );
        }
    }

    #[test_cpus]
    fn cook_decode_escapes(cpu: impl Cpu) {
        assert_eq!(cook(br"\n", cpu).0, b"\n");
        assert_eq!(cook(br"\b\f\t\r\v", cpu).0, &[0x08, 0x0C, b'\t', b'\r', 0x0B]);
        assert_eq!(cook(br"\x41", cpu).0, b"A");
        assert_eq!(cook(br"\u0041", cpu).0, b"A");
        assert_eq!(cook(br"\u{41}", cpu).0, b"A");
        assert_eq!(cook(br"\u{1F600}", cpu).0, "\u{1F600}".as_bytes());
        assert_eq!(cook(br"\101", cpu).0, b"A");
        assert_eq!(cook(br"\0", cpu).0, b"\0");
        assert_eq!(cook(br#"\\\"\'"#, cpu).0, br#"\"'"#);
        assert_eq!(cook(br"\u{xyz", cpu).0, b"uxyz");
        assert_eq!(cook(br"\u{}", cpu).0, b"u}");
        assert_eq!(cook(br"\u{12", cpu).0, b"u");
    }

    #[test_cpus]
    fn cook_hex_escape_is_a_code_point(cpu: impl Cpu) {
        assert_eq!(
            cook(br"\x41\x7f\x80\xa0\xe9\xff", cpu).0,
            "A\u{7f}\u{80}\u{a0}\u{e9}\u{ff}".as_bytes()
        );
        assert_eq!(
            cook(br"\x41\x7f\x80\xa0\xe9\xff", cpu).0,
            &[0x41, 0x7F, 0xC2, 0x80, 0xC2, 0xA0, 0xC3, 0xA9, 0xC3, 0xBF]
        );
        assert_eq!(cook(br"\x00\x01\x1f", cpu).0, &[0x00, 0x01, 0x1F]);
        for cp in 0u32..=0xFF {
            let src = format!("\\x{cp:02x}");
            let want = char::from_u32(cp).unwrap().to_string();
            assert_eq!(cook(src.as_bytes(), cpu).0, want.as_bytes(), "\\x{cp:02x}");
        }
        assert!(std::str::from_utf8(&cook(br"\xff", cpu).0).is_ok());
    }

    #[test_cpus]
    fn cook_escape_forms_agree(cpu: impl Cpu) {
        for cp in 0u32..=0xFF {
            let hex = cook(format!("\\x{cp:02x}").as_bytes(), cpu).0;
            let uni = cook(format!("\\u{cp:04x}").as_bytes(), cpu).0;
            assert_eq!(hex, uni, "\\x vs \\u for U+{cp:04X}");
            if cp <= 0o377 {
                let oct = cook(format!("\\{cp:o}").as_bytes(), cpu).0;
                assert_eq!(hex, oct, "\\x vs octal for U+{cp:04X}");
            }
        }
    }

    #[test_cpus]
    fn cook_decode_lone_surrogate(cpu: impl Cpu) {
        let (out, lone) = cook(br"\uD83D", cpu);
        assert!(lone, "lone-surrogate flag must be set");
        assert_eq!(out, [0xED, 0xA0, 0xBD]);
    }

    /// A lead surrogate directly followed by a trail combines into one code point.
    #[test_cpus]
    fn cook_decode_surrogate_pairs(cpu: impl Cpu) {
        let pair = "\u{1D306}".as_bytes().to_vec();
        for body in [
            br"\uD834\uDF06".as_slice(),
            br"\u{D834}\u{DF06}",
            br"\uD834\u{DF06}",
            br"\u{D834}\uDF06",
            b"\\uD834\\\n\\uDF06",
            b"\\uD834\\\r\n\\uDF06",
            b"\\uD834\\\n\\\n\\\n\\u{DF06}",
            "\\uD834\\\u{2028}\\uDF06".as_bytes(),
        ] {
            assert_eq!(cook(body, cpu), (pair.clone(), false), "{}", String::from_utf8_lossy(body));
        }

        // A high escape followed by a non-low stays lone; the next escape
        // decodes independently.
        let (out, lone) = cook(br"\uD834\u0041", cpu);
        assert!(lone);
        assert_eq!(out, [0xED, 0xA0, 0xB4, b'A']);

        let (out, lone) = cook(br"\uD834a\u{DF06}", cpu);
        assert!(lone);
        assert_eq!(out, [0xED, 0xA0, 0xB4, b'a', 0xED, 0xBC, 0x86]);

        // Only the second lead pairs, and a trail never pairs with a lead after it.
        let (out, lone) = cook(br"\u{D834}\uD834\uDF06\uDF06\uD834", cpu);
        assert!(lone);
        assert_eq!(
            out,
            [0xED, 0xA0, 0xB4, 0xF0, 0x9D, 0x8C, 0x86, 0xED, 0xBC, 0x86, 0xED, 0xA0, 0xB4]
        );
    }

    #[test_cpus]
    fn push_template_combines_surrogate_pairs(cpu: impl Cpu) {
        assert_eq!(push_tpl(br"\u{D834}\u{DF06}", cpu), "\u{1D306}".as_bytes());
        assert_eq!(push_tpl(b"\\uD834\\\r\n\\uDF06", cpu), "\u{1D306}".as_bytes());
    }

    /// `\` + LS/PS is a LineContinuation: cooks to nothing (like `\<LF>`).
    #[test_cpus]
    fn cook_decode_ls_ps_line_continuation(cpu: impl Cpu) {
        let mut body = Vec::new();
        body.extend_from_slice(b"a\\");
        body.extend_from_slice("\u{2028}".as_bytes());
        body.extend_from_slice(b"b\\");
        body.extend_from_slice("\u{2029}".as_bytes());
        body.extend_from_slice(b"c");
        assert_eq!(cook(&body, cpu).0, b"abc");
        // a raw LS/PS is content, not a continuation - it must survive
        let mut raw = Vec::new();
        raw.extend_from_slice(b"a");
        raw.extend_from_slice("\u{2028}".as_bytes());
        raw.extend_from_slice(b"b");
        assert_eq!(cook(&raw, cpu).0, raw);
    }

    /// Template TV: raw <CR><LF> and <CR> normalize to <LF>; escape-produced
    /// `\r` survives; the string monomorph (CRLF=false) never normalizes.
    #[test_cpus]
    fn cook_decode_template_cr_normalization(cpu: impl Cpu) {
        assert_eq!(push_tpl(b"a\r\nb", cpu), b"a\nb");
        assert_eq!(push_tpl(b"a\rb", cpu), b"a\nb");
        assert_eq!(push_tpl(b"a\r\r\nb", cpu), b"a\n\nb");
        // Escape-produced CR is content, not a line ending.
        assert_eq!(push_tpl(br"a\rb", cpu), b"a\rb");
        // `\<CR><LF>` line continuation still cooks to nothing.
        assert_eq!(push_tpl(b"a\\\r\nb", cpu), b"ab");
        // The string monomorph is untouched by design.
        assert_eq!(cook(b"a\r\nb", cpu).0, b"a\r\nb");
    }
}
