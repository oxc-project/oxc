use std::cmp::max;

use oxc_allocator::ArenaStringBuilder;
use oxc_data_structures::branch_hints::cold_path;
use oxc_span::Span;
use oxc_syntax::identifier::{
    is_identifier_part, is_identifier_part_unicode, is_identifier_start_unicode,
};

use crate::{config::LexerConfig as Config, diagnostics};

use super::{
    FinishTokenMode, Kind, Lexer, PendingToken, SourcePosition, Token, keyword,
    search::{SafeByteMatchTable, byte_search, safe_byte_match_table},
    source::PADDING,
};

const MIN_ESCAPED_STR_LEN: usize = 16;

// Not a `SafeByteMatchTable`, as it's not searched with, and a plain table is cheaper to test
// a byte against
static ASCII_ID_START_TABLE: [bool; 256] = {
    let mut table = [false; 256];
    let mut b = 0u8;
    while b < 128 {
        table[b as usize] = b.is_ascii_alphabetic() || b == b'_' || b == b'$';
        b += 1;
    }
    table
};

static NOT_ASCII_ID_CONTINUE_TABLE: SafeByteMatchTable =
    safe_byte_match_table!(|b| !(b.is_ascii_alphanumeric() || b == b'_' || b == b'$'));

/// Number of letters which [`ascii_identifier_end`] tests at a time.
const LETTERS_BATCH_SIZE: usize = 16;

// `ascii_identifier_end` reads the byte after a batch too, from any position up to the end
// of source text, without checking how many bytes of source text remain
const _: () = assert!(LETTERS_BATCH_SIZE < PADDING);

/// Return the position of the end of the ASCII identifier continuation at `pos`,
/// and the byte that ends it.
///
/// Does not check for the end of the source. At EOF, the byte is 0 (the first byte of padding
/// after the source text), which ends an identifier, as a NUL character does.
///
/// # SAFETY
/// `pos` must be in bounds of the source text, or at its end, and on a UTF-8 character boundary.
#[expect(clippy::inline_always)]
#[inline(always)]
unsafe fn ascii_identifier_end(mut pos: SourcePosition<'_>) -> (SourcePosition<'_>, u8) {
    // All bytes which are skipped below are ASCII and not 0. The first byte of padding is 0,
    // so `pos` never advances past the end of source text, or off a UTF-8 character boundary.
    if cfg!(any(target_feature = "sse2", target_feature = "neon", target_feature = "simd128")) {
        loop {
            // SAFETY: `pos` is in bounds of source text, or at its end, and source text is followed
            // by more than `LETTERS_BATCH_SIZE` bytes of padding.
            // `bytes` is not used after this turn of the loop.
            let bytes = unsafe { pos.slice(LETTERS_BATCH_SIZE + 1) };
            let mut mask = 0u16;
            for (i, &byte) in bytes[..LETTERS_BATCH_SIZE].iter().enumerate() {
                mask |= u16::from((byte | 0x20).is_ascii_lowercase()) << i;
            }
            let i = mask.trailing_ones() as usize;
            let byte = bytes[i];
            // SAFETY: The `i` bytes before this one are ASCII letters
            pos = unsafe { pos.add(i) };
            if NOT_ASCII_ID_CONTINUE_TABLE.matches_or_is_nul(byte) {
                return (pos, byte);
            }
            // A digit, `_` or `$`, or a letter after a whole batch of letters.
            // SAFETY: `byte` is part of the identifier, so it is ASCII and not 0
            pos = unsafe { pos.add(1) };
        }
    }

    loop {
        // SAFETY: `pos` is in bounds of source text, or at its end
        let byte = unsafe { pos.read() };
        if NOT_ASCII_ID_CONTINUE_TABLE.matches_or_is_nul(byte) {
            return (pos, byte);
        }
        // SAFETY: `byte` is part of the identifier, so it is ASCII and not 0
        pos = unsafe { pos.add(1) };
    }
}

#[inline]
pub(super) fn is_identifier_start_ascii_byte(byte: u8) -> bool {
    ASCII_ID_START_TABLE[byte as usize]
}

impl<'a, C: Config> Lexer<'a, C> {
    /// Consume an identifier starting with an ASCII byte and return its kind and end position.
    /// `CHECK_KEYWORD` may be false only for starting bytes that cannot begin a keyword.
    ///
    /// Leave the first byte unconsumed. ASCII scanning stays inline; Unicode characters
    /// and escapes use the decoding routines below.
    ///
    /// # SAFETY
    /// * `self.source` must not be exhausted (at least 1 char remaining).
    /// * Next char must be ASCII.
    /// * `start_pos` must be the current position of `self.source`.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(super) unsafe fn identifier_name_handler<const CHECK_KEYWORD: bool>(
        &mut self,
        start_pos: SourcePosition<'a>,
    ) -> (Kind, SourcePosition<'a>) {
        debug_assert_eq!(start_pos, self.source.position());
        // Advance past 1st byte.
        // SAFETY: Caller guarantees not at EOF, and next byte is ASCII.
        let after_first = unsafe { start_pos.add(1) };

        // Consume bytes which are part of identifier.
        // At EOF, `next_byte` is 0, which ends an identifier, as a NUL character does.
        let next_byte = byte_search! {
            lexer: self,
            table: NOT_ASCII_ID_CONTINUE_TABLE,
            start: after_first,
        };

        // Keep decoding and keyword lookup in one cold call so IDT and KWD can both tail-call it.
        // For IDT the keyword lookup always gives `Kind::Ident`, but skipping it would make the
        // returned `Kind` a constant, which stops the call being a tail call.
        if !next_byte.is_ascii() {
            cold_path();
            return self.identifier_name_uncommon::<false>(start_pos);
        }
        if next_byte == b'\\' {
            cold_path();
            return self.identifier_name_uncommon::<true>(start_pos);
        }

        let kind = if CHECK_KEYWORD {
            // SAFETY: The scanner only moves forwards from the saved identifier start.
            unsafe { self.match_keyword_from(start_pos) }
        } else {
            Kind::Ident
        };
        (kind, self.source.position())
    }

    /// Token handler for an identifier starting with an ASCII byte.
    /// `CHECK_KEYWORD` may be false only for starting bytes that cannot begin a keyword.
    ///
    /// Does the same as `identifier_name_handler`, then finishes the token.
    /// An identifier has no flags unless it contains an escape, so the common case skips
    /// the work which `finish_next_inner` does for flags and trivia.
    ///
    /// # SAFETY
    /// * `start_pos` must be the position of a byte which is not at the end of the source.
    /// * That byte must be ASCII.
    /// * If `ON_NEW_LINE` is `false`, no trivia must have been seen since the previous token,
    ///   other than one space.
    /// * If `ON_NEW_LINE` is `true`, line breaks and regular whitespace must be the only trivia
    ///   seen since the previous token, and `pending` must not have been altered.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(super) unsafe fn identifier_token<const CHECK_KEYWORD: bool, const ON_NEW_LINE: bool>(
        &mut self,
        start_pos: SourcePosition<'a>,
    ) -> Token {
        // Advance past 1st byte.
        // SAFETY: Caller guarantees not at EOF, and next byte is ASCII.
        let after_first = unsafe { start_pos.add(1) };

        // At EOF, `next_byte` is 0, which ends an identifier, as a NUL character does.
        // SAFETY: `after_first` is in bounds of source text, or at its end. The byte before it
        // is ASCII, so it is on a UTF-8 character boundary.
        let (end, next_byte) = unsafe { ascii_identifier_end(after_first) };
        self.source.set_position(end);

        // Unicode characters and escapes are uncommon. Handle both in one cold call.
        if !next_byte.is_ascii() || next_byte == b'\\' {
            cold_path();
            return self.identifier_token_uncommon(start_pos, next_byte == b'\\', ON_NEW_LINE);
        }

        let end = self.source.position();
        let kind = if CHECK_KEYWORD {
            // SAFETY: The scanner only moves forwards from the saved identifier start.
            unsafe { self.match_keyword_from(start_pos) }
        } else {
            Kind::Ident
        };
        if ON_NEW_LINE {
            self.finish_fresh_token_on_new_line(kind, start_pos, end)
        } else {
            self.finish_fresh_token(kind, start_pos, end)
        }
    }

    /// Classify the identifier which starts at `start_pos`, and ends at current position
    /// of source, as a keyword or [`Kind::Ident`].
    ///
    /// # SAFETY
    /// `start_pos` must not be after current position of source.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    unsafe fn match_keyword_from(&self, start_pos: SourcePosition<'a>) -> Kind {
        // SAFETY: Caller guarantees `start_pos` is not after current position of source
        let len = unsafe { self.source.position().offset_from(start_pos) };
        // SAFETY: `start_pos` is in bounds of source text, or at its end
        let bytes = unsafe { start_pos.read_array() };
        keyword::match_keyword_in_source(bytes, len)
    }

    /// Finish an identifier which contains a Unicode character or an escape.
    /// Position of source must be on that character or escape.
    #[cold]
    #[inline(never)]
    fn identifier_token_uncommon(
        &mut self,
        start_pos: SourcePosition<'a>,
        is_escape: bool,
        is_on_new_line: bool,
    ) -> Token {
        if is_on_new_line {
            // No trivia was seen before the line break, so this is all that needs to be recorded
            debug_assert_eq!(self.pending, PendingToken::NONE);
            self.pending = PendingToken::AFTER_LINE_BREAK;
        }
        // `identifier_backslash` records the unescaped identifier against `token_start`
        self.token_start = self.source.offset_of(start_pos);
        let (kind, end) = if is_escape {
            self.identifier_name_uncommon::<true>(start_pos)
        } else {
            self.identifier_name_uncommon::<false>(start_pos)
        };
        self.finish_next_inner(kind, end, FinishTokenMode::Push)
    }

    #[cold]
    #[inline(never)]
    fn identifier_name_uncommon<const IS_ESCAPE: bool>(
        &mut self,
        start_pos: SourcePosition<'a>,
    ) -> (Kind, SourcePosition<'a>) {
        let id = if IS_ESCAPE {
            self.identifier_backslash(start_pos, false)
        } else {
            self.identifier_tail_unicode(start_pos)
        };
        (keyword::match_keyword(id.as_bytes()), self.source.position())
    }

    /// Handle rest of identifier after first byte of a multi-byte Unicode char found.
    /// Any number of characters can have already been consumed from `self.source` prior to it.
    /// `self.source` should be positioned at start of Unicode character.
    fn identifier_tail_unicode(&mut self, start_pos: SourcePosition<'a>) -> &'a str {
        let c = self.peek_char().unwrap();
        if is_identifier_part_unicode(c) {
            self.identifier_tail_after_unicode(start_pos, c)
        } else {
            // Reached end of identifier. Return identifier.
            self.source.str_from_pos_to_current(start_pos)
        }
    }

    /// Handle identifier after a Unicode character has been validated.
    ///
    /// `first_char` must be the next character in `self.source` and a valid identifier character.
    /// `start_pos` must be the position of the start of the identifier.
    pub(super) fn identifier_tail_after_unicode(
        &mut self,
        start_pos: SourcePosition<'a>,
        first_char: char,
    ) -> &'a str {
        let start = self.source.position();
        let first_char_len = first_char.len_utf8();
        for (offset, c) in self.source.remaining()[first_char_len..].char_indices() {
            if is_identifier_part(c) {
                continue;
            }

            // SAFETY: `first_char` was the next character in `source`, and `char_indices` yields
            // in-bounds UTF-8 character boundaries relative to the end of that character.
            self.source.set_position(unsafe { start.add(first_char_len + offset) });
            if c == '\\' {
                cold_path();
                return self.identifier_backslash(start_pos, false);
            }
            return self.source.str_from_pos_to_current(start_pos);
        }
        self.source.advance_to_end();

        // Return identifier
        self.source.str_from_pos_to_current(start_pos)
    }

    /// Handle identifier starting with `\` escape.
    pub fn identifier_backslash_handler(&mut self) -> Kind {
        // Create arena string to hold unescaped identifier.
        // We don't know how long identifier will end up being, so guess.
        let str = ArenaStringBuilder::with_capacity_in(MIN_ESCAPED_STR_LEN, self.allocator);

        // Process escape and get rest of identifier
        let id = self.identifier_on_backslash(str, true);
        Kind::match_keyword(id)
    }

    /// Consume rest of identifier after a `\` escape is found.
    ///
    /// The `\` must not have be consumed from `lexer.source`.
    /// `start_pos` must be position of start of identifier.
    fn identifier_backslash(&mut self, start_pos: SourcePosition<'a>, is_start: bool) -> &'a str {
        // Create arena string to hold unescaped identifier.
        // We don't know how long identifier will end up being. Take a guess that total length
        // will be double what we've seen so far, or `MIN_ESCAPED_STR_LEN` minimum.
        let so_far = self.source.str_from_pos_to_current(start_pos);
        let capacity = max(so_far.len() * 2, MIN_ESCAPED_STR_LEN);
        let mut str = ArenaStringBuilder::with_capacity_in(capacity, self.allocator);

        // Push identifier up this point into `str`
        str.push_str(so_far);

        // Process escape and get rest of identifier
        self.identifier_on_backslash(str, is_start)
    }

    /// Process rest of identifier after a `\` found.
    ///
    /// `self.source` should be positioned *on* the `\` (i.e. `\` has not been consumed yet).
    /// `str` should contain the identifier up to before the escape.
    /// `is_start` should be `true` if this is first char in the identifier, `false` otherwise.
    fn identifier_on_backslash(
        &mut self,
        mut str: ArenaStringBuilder<'a>,
        mut is_start: bool,
    ) -> &'a str {
        'outer: loop {
            // Consume `\`
            self.consume_char();

            // Consume escape sequence and add char to `str`
            self.identifier_unicode_escape_sequence(&mut str, is_start);
            is_start = false;

            // Consume chars until reach end of identifier or another escape
            let chunk_start = self.source.position();
            loop {
                let maybe_char = self.peek_char();
                if maybe_char.is_some_and(is_identifier_part) {
                    self.consume_char();
                    continue;
                }

                // End of identifier, EOF, or another `\` escape.
                // Push chunk since last escape to `str`.
                let chunk = self.source.str_from_pos_to_current(chunk_start);
                str.push_str(chunk);

                if maybe_char != Some('\\') {
                    // End of identifier or EOF
                    break 'outer;
                }

                // Found another escape. Go back to start of outer loop.
                break;
            }
        }

        // Convert `str` to arena slice and save to `escaped_strings`
        let id = str.into_str();
        self.save_string(true, id);
        id
    }

    /// Entry point for a private identifier. i.e. after `#`.
    /// `#` must be consumed before calling this.
    ///
    /// Like `identifier_name_handler`, this contains a fast path for identifiers which are pure ASCII.
    /// Unicode characters and escapes are handled on paths marked `#[cold]` to keep the common ASCII
    /// fast path as fast as possible.
    pub fn private_identifier(&mut self) -> Kind {
        // Handle if not an ASCII identifier byte, or EOF directly after `#`.
        // At EOF, the byte read is 0 (the first byte of padding after the source text).
        let start_pos = self.source.position();
        // SAFETY: `start_pos` is in bounds of source text, or at its end
        let b = unsafe { start_pos.read() };
        if !is_identifier_start_ascii_byte(b) {
            return self.private_identifier_not_ascii_id();
        }

        // SAFETY: Byte at `start_pos` is an ASCII identifier start byte, so `start_pos` is
        // not the end of source text, and can advance 1 byte without going out of bounds
        let after_first = unsafe { start_pos.add(1) };

        // Consume bytes which are part of identifier.
        // At EOF, `next_byte` is 0, which ends an identifier, as a NUL character does.
        let next_byte = byte_search! {
            lexer: self,
            table: NOT_ASCII_ID_CONTINUE_TABLE,
            start: after_first,
        };

        // Found a matching byte.
        // Either end of identifier found, or a Unicode char, or `\` escape.
        // Handle uncommon cases in cold branches to keep the common ASCII path
        // as fast as possible.
        if !next_byte.is_ascii() {
            cold_path();
            self.identifier_tail_unicode(start_pos);
            return Kind::PrivateIdentifier;
        }
        if next_byte == b'\\' {
            cold_path();
            self.identifier_backslash(start_pos, false);
            return Kind::PrivateIdentifier;
        }

        Kind::PrivateIdentifier
    }

    /// Handle private identifier whose first byte is not an ASCII identifier start byte,
    /// or EOF directly after `#`.
    #[cold]
    fn private_identifier_not_ascii_id(&mut self) -> Kind {
        let Some(b) = self.peek_byte() else {
            // EOF directly after `#`
            let start = self.offset();
            self.error(diagnostics::unexpected_end(Span::empty(start)));
            return Kind::Undetermined;
        };
        if !b.is_ascii() {
            let c = self.peek_char().unwrap();
            if is_identifier_start_unicode(c) {
                let start_pos = self.source.position();
                self.identifier_tail_after_unicode(start_pos, c);
                return Kind::PrivateIdentifier;
            }
        } else if b == b'\\' {
            // Assume Unicode characters are more common than `\` escapes, so this branch as cold
            cold_path();
            self.identifier_backslash_handler();
            return Kind::PrivateIdentifier;
        }

        // No identifier found
        let start = self.offset();
        let c = self.consume_char();
        self.error(diagnostics::invalid_character(c, Span::new(start, self.offset())));
        self.advance_to_end();
        Kind::Eof
    }
}
