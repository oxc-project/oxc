use std::ops::Range;

use oxc_ast::CommentKind;
use oxc_data_structures::branch_hints::cold_path;
use oxc_syntax::line_terminator::is_line_terminator;

use crate::{config::LexerConfig as Config, diagnostics};

#[cfg(all(target_arch = "x86_64", not(target_feature = "avx2")))]
use super::chunk::Avx2;
use super::{
    Kind, Lexer,
    chunk::{BASELINE, ChunkMatcher},
};

// Irregular line breaks - '\u{2028}' (LS) and '\u{2029}' (PS)
const LS_OR_PS_FIRST: u8 = 0xE2;
const LS_BYTES_2_AND_3: [u8; 2] = [0x80, 0xA8];
const PS_BYTES_2_AND_3: [u8; 2] = [0x80, 0xA9];

/// Returns `true` if `bytes` starts with the 2nd and 3rd bytes of LS or PS.
#[inline]
fn starts_with_ls_or_ps_tail(bytes: &[u8]) -> bool {
    bytes.starts_with(&LS_BYTES_2_AND_3) || bytes.starts_with(&PS_BYTES_2_AND_3)
}

/// Returns `true` if `bytes`, which follow an `@`, start with `license` or `preserve`.
#[inline]
fn starts_with_legal_tag(bytes: &[u8]) -> bool {
    bytes.starts_with(b"license") || bytes.starts_with(b"preserve")
}

/// Looks for the end of a comment, and notes what the comment contains on the way,
/// so that the comment is only read once.
trait CommentScan {
    /// Find the bytes of `chunk` which [`is_end`] has to look at.
    ///
    /// [`is_end`]: CommentScan::is_end
    fn find<const LEN: usize, M: ChunkMatcher<LEN>>(
        &self,
        chunk: &[u8; LEN],
        matcher: M,
    ) -> M::Matches;

    /// Handle a byte which [`find`] found. `byte` is the byte at `index` of `bytes`.
    /// Returns `true` if the comment ends at this byte.
    ///
    /// [`find`]: CommentScan::find
    fn is_end(&mut self, bytes: &[u8], index: usize, byte: u8) -> bool;

    /// Look for the end of the comment in `bytes[range]`, checking `LEN` bytes at a time
    /// with `matcher`. `bytes` is the source from the start of the comment's content.
    ///
    /// Returns the index of the byte which ends the comment, or `None` if it is not in `range`.
    // `#[inline(always)]` so the code is compiled with the CPU features of the function it is in
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn scan<const LEN: usize>(
        &mut self,
        bytes: &[u8],
        range: Range<usize>,
        matcher: impl ChunkMatcher<LEN>,
    ) -> Option<usize> {
        let (chunks, tail) = bytes[range.clone()].as_chunks::<LEN>();
        let mut chunk_start = range.start;
        for chunk in chunks {
            for index_in_chunk in self.find(chunk, matcher) {
                let index = chunk_start + index_in_chunk;
                if self.is_end(bytes, index, chunk[index_in_chunk]) {
                    return Some(index);
                }
            }
            chunk_start += LEN;
        }

        // Less than a chunk remains. Pad it to a whole chunk with zeros, which are never searched for.
        if !tail.is_empty() {
            let mut chunk = [0; LEN];
            chunk[..tail.len()].copy_from_slice(tail);
            for index_in_chunk in self.find(&chunk, matcher) {
                let index = chunk_start + index_in_chunk;
                if self.is_end(bytes, index, chunk[index_in_chunk]) {
                    return Some(index);
                }
            }
        }

        None
    }
}

/// Looks for the line break which ends a line comment.
struct LineCommentScan {
    /// `true` if the comment contains `@license` or `@preserve`.
    has_legal_tag: bool,
}

impl CommentScan for LineCommentScan {
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn find<const LEN: usize, M: ChunkMatcher<LEN>>(
        &self,
        chunk: &[u8; LEN],
        matcher: M,
    ) -> M::Matches {
        matcher.find(chunk, [b'\r', b'\n', LS_OR_PS_FIRST, b'@'])
    }

    // `#[inline(always)]` because otherwise this is not inlined, and every comment pays for a call
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn is_end(&mut self, bytes: &[u8], index: usize, byte: u8) -> bool {
        match byte {
            b'\r' | b'\n' => true,
            b'@' => {
                self.has_legal_tag =
                    self.has_legal_tag || starts_with_legal_tag(&bytes[index + 1..]);
                false
            }
            LS_OR_PS_FIRST => {
                // Could be first byte of LS/PS, or could be some other Unicode char.
                // Either way, Unicode is uncommon, so make this a cold branch.
                cold_path();
                starts_with_ls_or_ps_tail(&bytes[index + 1..])
            }
            _ => false,
        }
    }
}

/// Looks for the `/` of the `*/` which ends a block comment.
struct BlockCommentScan {
    /// `true` if the comment contains a line break.
    has_line_break: bool,
    /// `true` if the comment contains `@license` or `@preserve`.
    has_legal_tag: bool,
}

impl CommentScan for BlockCommentScan {
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn find<const LEN: usize, M: ChunkMatcher<LEN>>(
        &self,
        chunk: &[u8; LEN],
        matcher: M,
    ) -> M::Matches {
        // `*` starts every line of a JSDoc comment, whereas `/` is uncommon in comments,
        // so look for `/`, then check whether `*` precedes it.
        // Once the comment is known to contain a line break, there is no need to look for more.
        if self.has_line_break {
            matcher.find(chunk, [b'/', b'@'])
        } else {
            matcher.find(chunk, [b'/', b'@', b'\r', b'\n', LS_OR_PS_FIRST])
        }
    }

    // `#[inline(always)]` because otherwise this is not inlined, and every comment pays for a call
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn is_end(&mut self, bytes: &[u8], index: usize, byte: u8) -> bool {
        match byte {
            // The `*` of the opening `/*` is before `bytes`, so `/` at index 0 is not the end
            b'/' => index > 0 && bytes[index - 1] == b'*',
            b'@' => {
                self.has_legal_tag =
                    self.has_legal_tag || starts_with_legal_tag(&bytes[index + 1..]);
                false
            }
            b'\r' | b'\n' => {
                self.has_line_break = true;
                false
            }
            LS_OR_PS_FIRST => {
                // Could be first byte of LS/PS, or could be some other Unicode char.
                // Either way, Unicode is uncommon, so make this a cold branch.
                cold_path();
                self.has_line_break =
                    self.has_line_break || starts_with_ls_or_ps_tail(&bytes[index + 1..]);
                false
            }
            _ => false,
        }
    }
}

/// Look for the end of a comment. `bytes` is the source from the start of the comment's content.
///
/// Returns the index of the byte which ends the comment, or `None` if the comment continues
/// to the end of the source.
#[inline]
fn scan_comment(scan: &mut impl CommentScan, bytes: &[u8]) -> Option<usize> {
    #[cfg(not(all(target_arch = "x86_64", not(target_feature = "avx2"))))]
    {
        scan.scan(bytes, 0..bytes.len(), BASELINE)
    }

    // This build does not know whether the CPU supports AVX2. Finding out, and calling
    // the code which uses it (which cannot be inlined into code which does not), costs more
    // than AVX2 saves on a short comment, and most comments are short.
    // So read the start of the comment without it.
    #[cfg(all(target_arch = "x86_64", not(target_feature = "avx2")))]
    {
        /// Number of bytes at the start of a comment which are read without AVX2.
        const SHORT_COMMENT_LEN: usize = 32;

        let start = if bytes.len() >= SHORT_COMMENT_LEN {
            let end = scan.scan(bytes, 0..SHORT_COMMENT_LEN, BASELINE);
            if end.is_some() {
                return end;
            }
            SHORT_COMMENT_LEN
        } else {
            0
        };

        match Avx2::detect() {
            // SAFETY: `Avx2` only exists if the CPU supports AVX2
            Some(avx2) => unsafe { scan_long_comment_avx2(scan, bytes, start, avx2) },
            None => scan_long_comment_baseline(scan, bytes, start),
        }
    }
}

/// Look for the end of a comment in `bytes[start..]`, with AVX2 instructions.
#[cfg(all(target_arch = "x86_64", not(target_feature = "avx2")))]
#[target_feature(enable = "avx2")]
fn scan_long_comment_avx2(
    scan: &mut impl CommentScan,
    bytes: &[u8],
    start: usize,
    avx2: Avx2,
) -> Option<usize> {
    scan.scan(bytes, start..bytes.len(), avx2)
}

/// Look for the end of a comment in `bytes[start..]`, on a CPU which does not support AVX2.
// Nearly all x86-64 CPUs support AVX2
#[cfg(all(target_arch = "x86_64", not(target_feature = "avx2")))]
#[cold]
#[inline(never)]
fn scan_long_comment_baseline(
    scan: &mut impl CommentScan,
    bytes: &[u8],
    start: usize,
) -> Option<usize> {
    scan.scan(bytes, start..bytes.len(), BASELINE)
}

impl<C: Config> Lexer<'_, C> {
    /// Record that the current token follows a comment, and the number of comments before it.
    #[inline]
    fn set_follows_comment(&mut self) {
        if !self.pending.follows_comment() {
            self.pending.set_follows_comment();
            #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32")]
            let len = self.trivia_builder.comments.len() as u32;
            self.trivia_builder.token_comments_start = len;
        }
    }

    /// Section 12.4 Single Line Comment
    pub(super) fn skip_single_line_comment(&mut self, kind: CommentKind) -> Kind {
        self.set_follows_comment();
        let start = self.source.position();
        let bytes = self.source.remaining().as_bytes();
        let mut scan = LineCommentScan { has_legal_tag: false };
        let Some(index) = scan_comment(&mut scan, bytes) else {
            self.source.advance_to_end();
            self.trivia_builder.add_line_comment(
                self.token_start,
                self.offset(),
                kind,
                scan.has_legal_tag,
                self.source.whole(),
                &mut self.pending,
            );
            return Kind::Skip;
        };

        // SAFETY: `index` is the index of the line break which ends the comment,
        // so it is in bounds, and on a UTF-8 char boundary
        let end = unsafe { start.add(index) };
        self.trivia_builder.add_line_comment(
            self.token_start,
            self.source.offset_of(end),
            kind,
            scan.has_legal_tag,
            self.source.whole(),
            &mut self.pending,
        );
        // Consume the line break. `\r` and `\n` are 1 byte. LS and PS are 3 bytes.
        let line_break_len = if bytes[index] == LS_OR_PS_FIRST { 3 } else { 1 };
        // SAFETY: The whole of the line break is in bounds, and after it is a UTF-8 char boundary
        self.source.set_position(unsafe { end.add(line_break_len) });
        self.pending.set_is_on_new_line();
        Kind::Skip
    }

    /// Section 12.4 Multi Line Comment
    ///
    /// Position of source must be after the opening `/*`.
    pub(super) fn skip_multi_line_comment(&mut self) -> Kind {
        self.set_follows_comment();
        let start = self.source.position();
        let mut scan = BlockCommentScan { has_line_break: false, has_legal_tag: false };
        let end = scan_comment(&mut scan, self.source.remaining().as_bytes());

        // We need to identify if comment contains line breaks or not
        // (`CommentKind::SingleLineBlock` or `CommentKind::MultiLineBlock`),
        // even if `Token`'s `is_on_new_line` flag is already set.
        let kind = if scan.has_line_break {
            self.pending.set_is_on_new_line();
            CommentKind::MultiLineBlock
        } else {
            CommentKind::SingleLineBlock
        };

        let Some(index) = end else {
            cold_path();
            self.source.advance_to_end();
            self.error(diagnostics::unterminated_multi_line_comment(self.unterminated_range()));
            return Kind::Eof;
        };

        // SAFETY: `index` is the index of the `/` of the closing `*/`, so `index + 1` is in bounds,
        // and on a UTF-8 char boundary
        self.source.set_position(unsafe { start.add(index + 1) });
        self.trivia_builder.add_block_comment(
            self.token_start,
            self.offset(),
            kind,
            scan.has_legal_tag,
            self.source.whole(),
            &mut self.pending,
        );
        Kind::Skip
    }

    /// Section 12.5 Hashbang Comments.
    ///
    /// # SAFETY
    /// Next 2 bytes must be `#!`.
    pub(super) unsafe fn read_hashbang_comment(&mut self) -> Kind {
        debug_assert_eq!(self.peek_2_bytes(), Some([b'#', b'!']));

        // SAFETY: Caller guarantees next 2 bytes are `#!`
        unsafe {
            self.source.next_byte_unchecked();
            self.source.next_byte_unchecked();
        }

        while let Some(c) = self.peek_char() {
            if is_line_terminator(c) {
                break;
            }
            self.consume_char();
        }
        Kind::HashbangComment
    }
}
