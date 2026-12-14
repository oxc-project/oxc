use oxc_data_structures::branch_hints::cold_path;
use oxc_span::Span;
use oxc_syntax::identifier::is_identifier_part;

use crate::{config::LexerConfig as Config, diagnostics};

use super::{
    Kind, Lexer, Token, cold_branch,
    search::{SEARCH_BATCH_SIZE, SafeByteMatchTable, byte_search, safe_byte_match_table},
};

static NOT_ASCII_JSX_ID_CONTINUE_TABLE: SafeByteMatchTable =
    safe_byte_match_table!(|b| !(b.is_ascii_alphanumeric() || matches!(b, b'_' | b'$' | b'-')));

static JSX_CHILD_END_TABLE: SafeByteMatchTable =
    safe_byte_match_table!(|b| b == b'{' || b == b'}' || b == b'>' || b == b'<');

/// `JSXDoubleStringCharacters` ::
///   `JSXDoubleStringCharacter` `JSXDoubleStringCharactersopt`
/// `JSXDoubleStringCharacter` ::
///   `JSXStringCharacter` but not "
/// `JSXSingleStringCharacters` ::
///   `JSXSingleStringCharacter` `JSXSingleStringCharactersopt`
/// `JSXSingleStringCharacter` ::
///   `JSXStringCharacter` but not '
/// `JSXStringCharacter` ::
///   `SourceCharacter` but not one of `HTMLCharacterReference`
impl<C: Config> Lexer<'_, C> {
    /// Read JSX string literal.
    /// # SAFETY
    /// * `delimiter` must be an ASCII character.
    /// * Next char in `lexer.source` must be ASCII.
    pub(super) unsafe fn read_jsx_string_literal(&mut self, delimiter: u8) -> Kind {
        debug_assert!(delimiter.is_ascii());

        // Skip opening quote
        // SAFETY: Caller guarantees next byte is ASCII, so `.add(1)` is a UTF-8 char boundary
        let mut pos = unsafe { self.source.position().add(1) };

        // Search for the closing quote, or a zero byte, a batch of bytes at a time.
        // The source is followed by zero bytes, so no check for the end of the source is needed
        // until a zero byte is found.
        // `byte_search!` is not used, as it needs a table for each delimiter, and comparing
        // to the delimiter is cheaper than a table lookup.
        loop {
            // SAFETY: `pos` is in bounds, or at end of source. It is only advanced past bytes
            // which are not 0, and the byte at the end of the source is 0.
            let batch: [u8; SEARCH_BATCH_SIZE] = unsafe { pos.read_array() };
            let Some(index) = batch.iter().position(|&byte| byte == delimiter || byte == 0) else {
                // SAFETY: No byte in the batch is 0, so all of the batch is within the source
                pos = unsafe { pos.add(SEARCH_BATCH_SIZE) };
                continue;
            };

            // SAFETY: Byte at `index` is within the source, or is the first byte after it
            pos = unsafe { pos.add(index) };
            if batch[index] == delimiter {
                // SAFETY: `pos` is position of delimiter.
                // Caller guarantees delimiter is ASCII, so 1 byte after it is a UTF-8 char boundary.
                let after_closing_quote = unsafe { pos.add(1) };
                self.source.set_position(after_closing_quote);
                return Kind::Str;
            }

            if pos.is_end_of(&self.source) {
                return cold_branch(|| {
                    self.source.advance_to_end();
                    self.error(diagnostics::unterminated_string(self.unterminated_range()));
                    Kind::Eof
                });
            }

            // A NUL character, which is legal in a JSX string. Continue searching after it.
            // SAFETY: Byte at `pos` is 0, which is ASCII, and is not the end of the source
            pos = unsafe { pos.add(1) };
        }
    }

    pub(crate) fn next_jsx_child(&mut self) -> Token {
        self.token_start = self.offset();
        let kind = self.read_jsx_child();
        self.finish_next(kind)
    }

    /// [`JSXChild`](https://facebook.github.io/jsx/#prod-JSXChild)
    /// `JSXChild` :
    /// `JSXText`
    /// `JSXElement`
    /// `JSXFragment`
    /// { `JSXChildExpressionopt` }
    fn read_jsx_child(&mut self) -> Kind {
        match self.peek_byte() {
            Some(b'<') => {
                self.consume_char();
                Kind::LAngle
            }
            Some(b'{') => {
                self.consume_char();
                Kind::LCurly
            }
            Some(_) => {
                let next_byte = byte_search! {
                    lexer: self,
                    table: JSX_CHILD_END_TABLE,
                    handle_eof: {
                        return Kind::Eof;
                    },
                };

                if matches!(next_byte, b'<' | b'{') {
                    Kind::JSXText
                } else {
                    cold_branch(|| {
                        let start = self.offset();
                        self.error(diagnostics::unexpected_jsx_end(
                            Span::empty(start),
                            next_byte as char,
                            if next_byte == b'}' { "rbrace" } else { "gt" },
                        ));
                        Kind::Eof
                    })
                }
            }
            None => Kind::Eof,
        }
    }

    /// Expand the current `Ident` token for `JSXIdentifier`
    ///
    /// The current character is at `Ident`, continue reading for `JSXIdentifier` if it has a `-`
    ///
    /// `JSXIdentifier` :
    ///   `IdentifierStart`
    ///   `JSXIdentifier` `IdentifierPart`
    ///   `JSXIdentifier` [no `WhiteSpace` or Comment here] -
    #[inline] // Every `JSXIdentifier` checks for `-`. Few continue past it.
    pub(crate) fn continue_lex_jsx_identifier(&mut self, start: u32) -> Option<Token> {
        if self.peek_byte() != Some(b'-') {
            return None;
        }
        Some(self.continue_lex_jsx_identifier_at_dash(start))
    }

    /// Continue the `JSXIdentifier` which starts at `start`, from the `-` at the current position.
    fn continue_lex_jsx_identifier_at_dash(&mut self, start: u32) -> Token {
        debug_assert_eq!(self.peek_byte(), Some(b'-'));
        self.token_start = start;
        self.consume_char();

        // Consume bytes which are part of identifier tail.
        // At EOF, `next_byte` is 0, which ends an identifier, as a NUL character does.
        let next_byte = byte_search! {
            lexer: self,
            table: NOT_ASCII_JSX_ID_CONTINUE_TABLE,
        };

        // Found a matching byte.
        // Either end of identifier found, or a Unicode char.
        if !next_byte.is_ascii() {
            // Unicode chars are rare in identifiers, so cold branch to keep common path for ASCII
            // as fast as possible
            cold_path();
            while let Some(c) = self.peek_char() {
                if c == '-' || is_identifier_part(c) {
                    self.consume_char();
                } else {
                    break;
                }
            }
        }

        self.finish_next_retokenized(Kind::Ident)
    }
}
