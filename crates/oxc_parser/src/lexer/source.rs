use std::{cmp::Ordering, slice, str};

use oxc_data_structures::{
    assert_unchecked,
    brands::{Brand, BrandOrigin},
};

use crate::source::{Source, ValidSource};

use super::{keyword::KEYWORD_LOAD_LEN, search::SEARCH_BATCH_SIZE};

/// Number of bytes which can be read from any position in source text, including its end.
///
/// Source text is followed by this many zero bytes (see [`ValidSource`]), so any read of up to
/// this many bytes, which starts at or before the end of the source text, is in bounds.
pub(super) const PADDING: usize = Source::PADDING;

// `byte_search!` reads a batch of `SEARCH_BATCH_SIZE` bytes from any position up to the end
// of source text, without checking how many bytes of source text remain
const _: () = assert!(SEARCH_BATCH_SIZE <= PADDING);

// `keyword::match_keyword_in_source` is given `KEYWORD_LOAD_LEN` bytes from the start of
// an identifier, however long the identifier is
const _: () = assert!(KEYWORD_LOAD_LEN <= PADDING);

/// `LexerSource` holds the source text for the lexer, and provides APIs to read it.
///
/// It provides a cursor which allows consuming source text either as `char`s, or as bytes.
/// It replaces `std::str::Chars` iterator which performed the same function previously,
/// but was less flexible as only allowed consuming source char by char.
///
/// Consuming source text byte-by-byte is often more performant than char-by-char.
///
/// `LexerSource` provides:
///
/// * Safe API for consuming source char-by-char
///   (`LexerSource::next_char`, `LexerSource::peek_char`).
/// * Safe API for peeking next source byte (`LexerSource::peek_byte`).
/// * Unsafe API for consuming source byte-by-byte (`LexerSource::next_byte`).
/// * Mostly-safe API for rewinding to a previous position in source
///   (`LexerSource::position`, `LexerSource::set_position`).
///
/// # Composition of `LexerSource`
///
/// * `start` is pointer to start of source text.
/// * `end` is pointer to end of source text.
/// * `ptr` is cursor for current position in source text.
///
/// # Padding
///
/// Source text is followed by [`PADDING`] zero bytes (see [`ValidSource`]).
///
/// So it is always valid to read the byte at `ptr`, even when `ptr == end`. At the end of
/// the source text, that byte is 0. `LexerSource` uses that zero byte as a sentinel for
/// end of file: methods which peek at the next byte read it first, and only compare `ptr`
/// to `end` if the byte is 0. Code which is looking for a specific non-zero byte
/// (e.g. `peek_byte() == Some(b'=')`) therefore needs no bounds check at all.
///
/// A zero byte is not always the end of file. Source text can contain NUL characters
/// (they are legal in strings, comments, and regular expressions), so a zero byte only means
/// end of file if `ptr == end` too.
///
/// # Invariants of `LexerSource`
///
/// 1. `start` <= `end`
/// 2. The region of memory bounded between `start` and `end` must be initialized,
///    a single allocation, and contain the bytes of a valid UTF-8 string.
///    It must be followed by [`PADDING`] zero bytes, within the same allocation.
/// 3. `ptr` must always be >= `start` and <= `end`.
///    i.e. cursor always within bounds of source text `&str`, or 1 byte after last byte
///    of source text (positioned on EOF).
/// 4. `ptr` must always point to a UTF-8 character boundary, or EOF.
///    i.e. pointing to *1st* byte of a UTF-8 character.
///
/// These invariants are the same as `std::str::Chars`, except `LexerSource` allows temporarily
/// breaking invariant (4) to step through source text byte-by-byte.
///
/// Invariants (1), (2) and (3) must be upheld at all times.
/// Invariant (4) can be temporarily broken, as long as caller ensures it's satisfied again.
///
/// Invariants (1) and (2) are enforced by initializing `start` and `end` from a `ValidSource`,
/// and they are never modified after initialization.
///
/// Safe methods of `LexerSource` enforce invariant (3) i.e. they do not allow moving past EOF.
/// Unsafe methods e.g. `LexerSource::next_byte_unchecked` and `LexerSource::peek_byte_unchecked`
/// require caller to uphold this invariant.
///
/// Invariant (4) is the most difficult to satisfy.
/// `LexerSource::next_char` relies on source text being valid UTF-8 to provide a safe API which
/// upholds this invariant.
/// `LexerSource::next_byte` requires very careful use as it may violate invariant (4).
/// That is fine temporarily, but caller *must* ensure the safety conditions of
/// `LexerSource::next_byte` are satisfied, to restore this invariant before passing control
/// back to other code.
/// It will often be preferable to instead use `LexerSource::peek_byte`, followed by
/// `LexerSource::next_char`, which are safe methods, and compiler will often reduce to
/// equally efficient code.
///
/// # Brand
///
/// `'a` is the lifetime of the source text. It's also this `LexerSource`'s brand (see [`brands`]).
///
/// - No other `LexerSource` has the same `'a`.
/// - Every `SourcePosition` which this `LexerSource` creates carries its brand,
///   so has the same `'a`.
///
/// So a `SourcePosition<'a>` can only have been created by this `LexerSource<'a>`,
/// or derived from one which it created (`SourcePosition::add`, `SourcePosition::sub`).
/// That's why methods which take a `SourcePosition<'a>` (e.g. `LexerSource::set_position`)
/// can rely on it being within this `LexerSource`'s source text, without checking.
///
/// `LexerSource::new` takes the [`BrandOrigin<'a>`] by value.
/// There's only one `BrandOrigin` for each `'a`, so there's only one `LexerSource` for each `'a`.
///
/// [`brands`]: oxc_data_structures::brands
pub(super) struct LexerSource<'a> {
    /// Pointer to start of source string. Never altered after initialization.
    start: *const u8,
    /// Pointer to end of source string. Never altered after initialization.
    end: *const u8,
    /// Pointer to current position in source string
    ptr: *const u8,
    /// Origin of this `LexerSource`'s brand `'a` (see above).
    /// Also acts as the marker for the immutable borrow of source string.
    brand_origin: BrandOrigin<'a>,
}

impl<'a> LexerSource<'a> {
    /// Create [`LexerSource`] from a [`ValidSource`].
    ///
    /// `brand_origin` is the origin of this `LexerSource`'s brand `'a` (see [`LexerSource`] docs).
    pub(super) fn new(source: &ValidSource<'a>, brand_origin: BrandOrigin<'a>) -> Self {
        let start = source.as_ptr();
        // SAFETY: Adding length of the source text to the starting pointer gives a pointer
        // at the end of the source text. Source text is followed by `PADDING` zero bytes
        // (see `ValidSource`), so `end` is in bounds of the allocation, and `PADDING` bytes
        // can be read from it.
        let end = unsafe { start.add(source.len()) };

        Self { start, end, ptr: start, brand_origin }
    }

    /// Get entire source text as `&str`.
    #[inline]
    pub(super) fn whole(&self) -> &'a str {
        // SAFETY:
        // `start` and `end` are created from a `&str` in `LexerSource::new`,
        // so `start` cannot be after `end`.
        // `start` and `end` are by definition on UTF-8 char boundaries.
        unsafe { self.str_between_positions_unchecked(self.start(), self.end()) }
    }

    /// Get remaining source text as `&str`.
    #[inline]
    pub(super) fn remaining(&self) -> &'a str {
        // SAFETY:
        // Invariant of `LexerSource` is that `ptr` is always <= `end`,
        // and is on a UTF-8 char boundary.
        // `end` is pointer to end of original `&str`, so by definition on a UTF-8 char boundary.
        unsafe { self.str_between_positions_unchecked(self.position(), self.end()) }
    }

    /// Get remaining source text as bytes, along with the [`PADDING`] zero bytes which follow it.
    ///
    /// A search of this slice in chunks of up to [`PADDING`] bytes covers all the remaining
    /// source text in whole chunks, with only padding left over.
    #[inline]
    pub(super) fn remaining_padded_bytes(&self) -> &'a [u8] {
        // SAFETY:
        // Invariant of `LexerSource` is that `ptr` is always <= `end`.
        // `LexerSource` is created from a `ValidSource`, so the source text is followed by
        // `PADDING` initialized zero bytes, in the same allocation, which nothing writes to
        // while the `Lexer` exists.
        unsafe { slice::from_raw_parts(self.ptr, self.remaining_bytes() + PADDING) }
    }

    /// Get number of bytes of source text remaining.
    #[inline]
    fn remaining_bytes(&self) -> usize {
        // SAFETY: Invariant of `LexerSource` is that `ptr` is always <= `end`
        unsafe { self.end().offset_from(self.position()) }
    }

    /// Get [`SourcePosition`] for start of source.
    #[inline]
    fn start(&self) -> SourcePosition<'a> {
        // SAFETY: `start` is the start of source, so in bounds and on a UTF-8 char boundary
        unsafe { SourcePosition::new(self.start, self.brand_origin.brand()) }
    }

    /// Get [`SourcePosition`] for end of source.
    #[inline]
    pub(super) fn end(&self) -> SourcePosition<'a> {
        // SAFETY: `end` is the end of source, so in bounds and on a UTF-8 char boundary
        unsafe { SourcePosition::new(self.end, self.brand_origin.brand()) }
    }

    /// Return whether at end of source.
    #[inline]
    pub(super) fn is_eof(&self) -> bool {
        // TODO: Use `self.remaining_bytes() == 0` instead?
        self.ptr == self.end
    }

    /// Get current position.
    ///
    /// The `SourcePosition` returned is guaranteed to be within bounds of `&str` that `LexerSource`
    /// was created from, and on a UTF-8 character boundary, so can be used by caller to later
    /// move current position of this `LexerSource` using `LexerSource::set_position`.
    ///
    /// `SourcePosition` lives as long as the source text `&str` that `LexerSource`
    /// was created from.
    #[inline]
    pub(super) fn position(&self) -> SourcePosition<'a> {
        // SAFETY: Creating a `SourcePosition` from current position of `LexerSource`
        // is always valid, if caller has upheld safety conditions of other unsafe methods
        // of this type.
        unsafe { SourcePosition::new(self.ptr, self.brand_origin.brand()) }
    }

    /// Move current position.
    #[inline]
    pub(super) fn set_position(&mut self, pos: SourcePosition<'a>) {
        // A `SourcePosition` upholds the invariants of the `LexerSource` which created it.
        // `pos` has the same brand `'a` as this `LexerSource`, so this `LexerSource` created it.
        // That's what allows this function to be safe.

        // SAFETY: `SourcePosition::read`'s contract is upheld by:
        // * The preceding checks that `pos.ptr` >= `self.start` and <= `self.end`.
        // * `LexerSource`'s invariants guarantee that `self.start` - `self.end`
        //   contains allocated memory, and is followed by padding.
        // * `LexerSource::new` takes an immutable ref `&str`, guaranteeing that the memory
        //   `pos.ptr` addresses cannot be aliased by a `&mut` ref as long as `LexerSource` exists.
        // * `SourcePosition` can only live as long as the `&str` underlying `LexerSource`.
        debug_assert!(
            pos.ptr >= self.start
                && pos.ptr <= self.end
                // SAFETY: See above
                && (pos.ptr == self.end || !is_utf8_cont_byte(unsafe { pos.read() }))
        );
        self.ptr = pos.ptr;
    }

    /// Advance `LexerSource`'s cursor to end.
    #[inline]
    pub(super) fn advance_to_end(&mut self) {
        self.ptr = self.end;
    }

    /// Advance `LexerSource`'s cursor by one byte if it is equal to the given ASCII value.
    ///
    /// # SAFETY
    ///
    /// Caller must ensure that `ascii_byte` is a valid ASCII character.
    #[inline]
    pub(super) unsafe fn advance_if_ascii_eq(&mut self, ascii_byte: u8) -> bool {
        debug_assert!(ascii_byte.is_ascii());
        let matched = self.peek_byte() == Some(ascii_byte);
        if matched {
            // SAFETY: next byte exists and is a valid ASCII char (and thus UTF-8 char boundary).
            self.ptr = unsafe { self.ptr.add(1) };
        }
        matched
    }

    /// Get string slice from a `SourcePosition` up to the current position of `LexerSource`.
    #[inline]
    pub(super) fn str_from_pos_to_current(&self, pos: SourcePosition<'a>) -> &'a str {
        assert!(pos <= self.position());
        // SAFETY: The above assertion satisfies `str_from_pos_to_current_unchecked`'s requirements
        unsafe { self.str_from_pos_to_current_unchecked(pos) }
    }

    /// Get string slice from a `SourcePosition` up to current position of `LexerSource`,
    /// without checks.
    ///
    /// # SAFETY
    /// `pos` must not be after current position of `LexerSource`.
    /// This is always the case if both:
    /// 1. `LexerSource::set_position` has not been called since `pos` was created.
    /// 2. `pos` has not been advanced with `SourcePosition::add`.
    #[inline]
    pub(super) unsafe fn str_from_pos_to_current_unchecked(
        &self,
        pos: SourcePosition<'a>,
    ) -> &'a str {
        // SAFETY: Caller guarantees `pos` is not after current position of `LexerSource`
        unsafe { self.str_between_positions_unchecked(pos, self.position()) }
    }

    /// Get string slice from current position of `LexerSource` up to a `SourcePosition`,
    /// without checks.
    ///
    /// # SAFETY
    /// `pos` must not be before current position of `LexerSource`.
    /// This is always the case if both:
    /// 1. `LexerSource::set_position` has not been called since `pos` was created.
    /// 2. `pos` has not been moved backwards with `SourcePosition::sub`.
    #[inline]
    pub(super) unsafe fn str_from_current_to_pos_unchecked(
        &self,
        pos: SourcePosition<'a>,
    ) -> &'a str {
        // SAFETY: Caller guarantees `pos` is not before current position of `LexerSource`
        unsafe { self.str_between_positions_unchecked(self.position(), pos) }
    }

    /// Get string slice from a `SourcePosition` up to the end of `LexerSource`.
    #[inline]
    pub(super) fn str_from_pos_to_end(&self, pos: SourcePosition<'a>) -> &'a str {
        // SAFETY: Invariants of `SourcePosition` is that it cannot be after end of `LexerSource`,
        // and always on a UTF-8 character boundary
        unsafe { self.str_between_positions_unchecked(pos, self.end()) }
    }

    /// Get string slice of source between 2 `SourcePosition`s, without checks.
    ///
    /// # SAFETY
    /// `start` must not be after `end`.
    #[inline]
    pub(super) unsafe fn str_between_positions_unchecked(
        &self,
        start: SourcePosition<'a>,
        end: SourcePosition<'a>,
    ) -> &'a str {
        // Check `start` is not after `end`
        debug_assert!(start.ptr <= end.ptr);
        // Check `start` and `end` are within bounds of `LexerSource`
        debug_assert!(start.ptr >= self.start);
        debug_assert!(end.ptr <= self.end);
        // Check `start` and `end` are on UTF-8 character boundaries.
        // SAFETY: Above assertions ensure `start` and `end` are valid to read from if not at EOF.
        unsafe {
            debug_assert!(start.ptr == self.end || !is_utf8_cont_byte(start.read()));
            debug_assert!(end.ptr == self.end || !is_utf8_cont_byte(end.read()));
        }

        // SAFETY: Caller guarantees `start` is not after `end`.
        // `start` and `end` have the same brand `'a` as this `LexerSource`,
        // so this `LexerSource` created both.
        // So `start.ptr` and `end.ptr` are both within this `LexerSource`'s allocation,
        // and derived from the same pointer.
        // Invariants of `LexerSource` and `SourcePosition` types guarantee that both are positioned
        // on UTF-8 character boundaries. So slicing source text between these 2 points will always
        // yield a valid UTF-8 string.
        unsafe {
            let len = end.offset_from(start);
            let slice = slice::from_raw_parts(start.ptr, len);
            std::str::from_utf8_unchecked(slice)
        }
    }

    /// Get current position in source, relative to start of source, as `u32`.
    #[inline]
    pub(super) fn offset(&self) -> u32 {
        self.offset_of(self.position())
    }

    /// Get current position in source, relative to start of source, as `usize`.
    #[inline]
    pub(super) fn offset_usize(&self) -> usize {
        self.offset_of_usize(self.position())
    }

    /// Get offset of `pos` as `u32`.
    #[inline]
    pub(super) fn offset_of(&self, pos: SourcePosition<'a>) -> u32 {
        // SAFETY: `pos` has the same brand `'a` as this `LexerSource`,
        // so this `LexerSource` created it.
        // So it's within this `LexerSource`'s source text, which starts at `start`.
        unsafe { pos.offset_from_u32(self.start()) }
    }

    /// Get offset of `pos` as `usize`.
    #[inline]
    pub(super) fn offset_of_usize(&self, pos: SourcePosition<'a>) -> usize {
        // SAFETY: `pos` has the same brand `'a` as this `LexerSource`,
        // so this `LexerSource` created it.
        // So it's within this `LexerSource`'s source text, which starts at `start`.
        unsafe { pos.offset_from(self.start()) }
    }

    /// Move current position back by `n` bytes.
    ///
    /// # Panic
    /// Panics if:
    /// * `n` is 0.
    /// * `n` is greater than current offset in source.
    /// * Moving back `n` bytes would not place current position on a UTF-8 character boundary.
    #[inline]
    pub(super) fn back(&mut self, n: usize) {
        // This assertion is essential to ensure safety of `new_pos.read()` call below.
        // Without this check, calling `back(0)` on an empty `LexerSource` would cause
        // reading out of bounds.
        // Compiler should remove this assertion when inlining this function,
        // as long as it can deduce from calling code that `n` is non-zero.
        assert!(n > 0, "Cannot call `LexerSource::back` with 0");

        // Ensure not attempting to go back to before start of source
        let offset = self.offset_usize();
        assert!(n <= offset, "Cannot go back {n} bytes - only {offset} bytes consumed");

        // SAFETY: We have checked that `n` is less than distance between `start` and `ptr`,
        // so `new_ptr` cannot be outside of allocation of original `&str`
        let new_pos = unsafe { self.position().sub(n) };

        // Enforce invariant that `ptr` must be positioned on a UTF-8 character boundary.
        // SAFETY: `new_ptr` is in bounds of original `&str`, and `n > 0` assertion ensures
        // not at the end, so valid to read a byte.
        // `LexerSource`'s invariants guarantee that `self.start` - `self.end` contains
        // allocated memory.
        // `LexerSource::new` takes an immutable ref `&str`, guaranteeing that the memory
        // `new_ptr` addresses cannot be aliased by a `&mut` ref as long as `LexerSource` exists.
        let byte = unsafe { new_pos.read() };
        assert!(!is_utf8_cont_byte(byte), "Offset is not on a UTF-8 character boundary");

        // Move current position. The checks above satisfy `LexerSource`'s invariants.
        self.ptr = new_pos.ptr;
    }

    /// Get next char of source, and advance position to after it.
    #[inline]
    pub(super) fn next_char(&mut self) -> Option<char> {
        // Check not at EOF and handle ASCII bytes
        let byte = self.peek_byte()?;
        if byte.is_ascii() {
            // SAFETY: We already exited if at EOF, so `ptr < end`.
            // So incrementing `ptr` cannot result in `ptr > end`.
            // Current byte is ASCII, so incremented `ptr` must be on a UTF-8 character boundary.
            unsafe { self.ptr = self.ptr.add(1) };
            Some(byte as char)
        } else {
            // Multi-byte Unicode character.
            // Check invariant that `ptr` is on a UTF-8 character boundary.
            debug_assert!(!is_utf8_cont_byte(byte));

            // SAFETY: `LexerSource` is not empty, and we just checked next byte is not ASCII
            unsafe { self.next_unicode_char() }
        }
    }

    /// Get next char of source, and advance position to after it, when next char is a unicode character.
    ///
    /// # SAFETY
    /// * `LexerSource` must not be empty.
    /// * Next character in source must not be ASCII.
    #[expect(clippy::unnecessary_wraps)]
    #[cold] // Unicode is rare
    unsafe fn next_unicode_char(&mut self) -> Option<char> {
        // Create a `Chars` iterator, get next char from it, and then advance `self.ptr`
        // past that char afterwards.
        // `self.ptr` is not set to `Chars` iterator's pointer, because that pointer is derived
        // from a `&str` which ends at the end of the source text, so it's not valid for reading
        // the padding which follows the source text.
        let remaining = self.remaining();
        // Inform compiler that next char in `LexerSource` is non-ASCII,
        // so it can remove some branches from `chars.next().unwrap()`.
        // Compiler will not be aware of these invariants if this function is not inlined.
        // SAFETY: Caller guarantees these invariants.
        unsafe {
            assert_unchecked!(!remaining.is_empty());
            assert_unchecked!(!remaining.as_bytes()[0].is_ascii());
        }
        let mut chars = remaining.chars();
        let c = chars.next().unwrap();
        // SAFETY: `c` is the next char in source, so `c.len_utf8()` bytes after `ptr`
        // is in bounds or at the end of source text, and on a UTF-8 character boundary
        self.ptr = unsafe { self.ptr.add(c.len_utf8()) };
        Some(c)
    }

    /// Get next 2 chars of source, and advance position to after them.
    #[inline]
    pub(super) fn next_2_chars(&mut self) -> Option<[char; 2]> {
        // Check not at EOF and handle if 2 x ASCII bytes
        let [byte1, byte2] = self.peek_2_bytes()?;
        if byte1.is_ascii() && byte2.is_ascii() {
            // SAFETY: We just checked that there are at least 2 bytes remaining,
            // and next 2 bytes are ASCII, so advancing by 2 bytes must put `ptr`
            // in bounds and on a UTF-8 character boundary
            unsafe { self.ptr = self.ptr.add(2) };
            Some([byte1 as char, byte2 as char])
        } else {
            // Multi-byte Unicode character.
            // Check invariant that `ptr` is on a UTF-8 character boundary.
            debug_assert!(!is_utf8_cont_byte(byte1));

            // SAFETY: `LexerSource` is not empty
            unsafe { self.next_2_unicode_chars() }
        }
    }

    /// Get next 2 chars of source, and advance position to after them, when one of next 2 chars is non-ASCII.
    ///
    /// # SAFETY
    /// `LexerSource` must not be empty.
    #[cold] // Unicode is rare
    unsafe fn next_2_unicode_chars(&mut self) -> Option<[char; 2]> {
        // Create a `Chars` iterator, get next 2 chars from it, and then advance `self.ptr`
        // past those chars afterwards.
        // `self.ptr` is not set to `Chars` iterator's pointer, because that pointer is derived
        // from a `&str` which ends at the end of the source text, so it's not valid for reading
        // the padding which follows the source text.
        let remaining = self.remaining();
        // Inform compiler that `LexerSource` is not empty,
        // to remove check from `chars.next().unwrap()`.
        // Compiler will not be aware of this invariant if this function is not inlined.
        // SAFETY: Caller guarantees `LexerSource` is not empty.
        unsafe { assert_unchecked!(!remaining.is_empty()) };
        let mut chars = remaining.chars();
        let c1 = chars.next().unwrap();
        let c2 = chars.next()?;
        // SAFETY: `c1` and `c2` are the next 2 chars in source, so their total length in bytes
        // after `ptr` is in bounds or at the end of source text, and on a UTF-8 character boundary
        self.ptr = unsafe { self.ptr.add(c1.len_utf8() + c2.len_utf8()) };
        Some([c1, c2])
    }

    /// Get next byte of source, and advance position to after it.
    ///
    /// # SAFETY
    /// This function may leave `LexerSource` positioned in middle of a UTF-8 character sequence,
    /// which would violate one of `LexerSource`'s invariants.
    ///
    /// This is OK temporarily, but caller *must* ensure the invariant is restored again.
    ///
    /// Caller must ensure one of:
    ///
    /// 1. No byte is returned (end of file).
    /// 2. The byte returned is ASCII.
    /// 3. Further calls to `LexerSource::next_byte` or `LexerSource::next_byte_unchecked` are made
    ///    to consume the rest of the multi-byte UTF-8 character, before calling any other methods
    ///    of `LexerSource` (even safe methods) which rely on `LexerSource` being positioned
    ///    on a UTF-8 character boundary, or before passing control back to other safe code
    ///    which may call them.
    ///
    /// In particular, safe methods `LexerSource::next_char`, `LexerSource::peek_char`,
    /// and `LexerSource::remaining` are *not* safe to call until one of above conditions
    /// is satisfied.
    ///
    /// It will often be preferable to instead use `LexerSource::peek_byte`,
    /// followed by `LexerSource::next_char`, which are safe methods, and compiler will often
    /// reduce to equally efficient code, if calling code tests the byte returned. e.g.:
    ///
    /// ```rust,ignore
    /// // Consume a space
    /// let byte = source.peek_byte();
    /// if byte == Some(b' ') {
    ///   source.next_char().unwrap();
    /// }
    /// ```
    #[expect(dead_code)]
    #[inline]
    unsafe fn next_byte(&mut self) -> Option<u8> {
        let byte = self.peek_byte()?;
        // SAFETY: Not at EOF, so `ptr < end`, and incrementing `ptr` cannot result in `ptr > end`
        unsafe { self.ptr = self.ptr.add(1) };
        Some(byte)
    }

    /// Get next bytes of source, and advance position to after it, without EOF bounds-check.
    ///
    /// # SAFETY
    /// Caller must ensure `LexerSource` is not at end of file.
    ///
    /// This function may leave `LexerSource` positioned in middle of a UTF-8 character sequence,
    /// which would violate one of `LexerSource`'s invariants.
    ///
    /// This is OK temporarily, but caller *must* ensure the invariant is restored again.
    ///
    /// Caller must ensure one of:
    ///
    /// 1. The byte returned is ASCII.
    /// 2. Further calls to `LexerSource::next_byte` or `LexerSource::next_byte_unchecked` are made
    ///    to consume the rest of the multi-byte UTF-8 character, before calling any other methods
    ///    of `LexerSource` (even safe methods) which rely on `LexerSource` being positioned
    ///    on a UTF-8 character boundary, or before passing control back to other safe code
    ///    which may call them.
    ///
    /// In particular, safe methods `LexerSource::next_char`, `LexerSource::peek_char`,
    /// and `LexerSource::remaining` are *not* safe to call until one of above conditions
    /// is satisfied.
    #[inline]
    pub(super) unsafe fn next_byte_unchecked(&mut self) -> u8 {
        // SAFETY: Caller guarantees not at end of file i.e. `ptr != end`.
        // Methods of this type provide no way for `ptr` to be before `start` or after `end`.
        // Therefore always valid to read a byte from `ptr`, and incrementing `ptr` cannot result
        // in `ptr > end`.
        unsafe {
            let byte = self.peek_byte_unchecked();
            self.ptr = self.ptr.add(1);
            byte
        }
    }

    /// Peek next char of source, without consuming it.
    #[inline]
    pub(super) fn peek_char(&self) -> Option<char> {
        // Check not at EOF and handle ASCII bytes
        let byte = self.peek_byte()?;
        if byte.is_ascii() {
            Some(byte as char)
        } else {
            // Multi-byte Unicode character.
            // Check invariant that `ptr` is on a UTF-8 character boundary.
            debug_assert!(!is_utf8_cont_byte(byte));

            // SAFETY: `LexerSource` is not empty, and we just checked next byte is not ASCII
            unsafe { self.peek_unicode_char() }
        }
    }

    /// Peek next char of source, without consuming it, when next char is a unicode character.
    ///
    /// # SAFETY
    /// * `LexerSource` must not be empty.
    /// * Next character in source must not be ASCII.
    #[expect(clippy::unnecessary_wraps)]
    #[cold] // Unicode is rare
    unsafe fn peek_unicode_char(&self) -> Option<char> {
        // Create a `Chars` iterator, and get next char from it.
        let remaining = self.remaining();
        // Inform compiler that next char in `LexerSource` is non-ASCII,
        // so it can remove some branches from `chars.next().unwrap()`.
        // Compiler will not be aware of these invariants if this function is not inlined.
        // SAFETY: Caller guarantees these invariants.
        unsafe {
            assert_unchecked!(!remaining.is_empty());
            assert_unchecked!(!remaining.as_bytes()[0].is_ascii());
        }
        let mut chars = remaining.chars();
        // We know that there's a byte to be consumed, so `chars.next()` must return `Some(_)`.
        // Could just return `chars.next()` here, but making it clear to compiler that this branch
        // always returns `Some(_)` may help it optimize the caller.
        let c = chars.next().unwrap();
        Some(c)
    }

    /// Peek next byte of source without consuming it.
    ///
    /// Returns `None` if at end of file.
    ///
    /// The byte is read before checking for end of file, and end of file is only checked for
    /// if the byte is 0 (see "Padding" in [`LexerSource`] docs). So where the caller compares
    /// the result to a non-zero byte, the compiler removes the check for end of file altogether.
    #[inline]
    pub(super) fn peek_byte(&self) -> Option<u8> {
        let byte = self.peek_byte_or_nul();
        if byte == 0 && self.is_eof() { None } else { Some(byte) }
    }

    /// Peek next byte of source without consuming it. Returns 0 if at end of file.
    ///
    /// 0 does not always mean end of file. Source text can contain NUL characters.
    /// So only use this where a NUL character and end of file are to be treated the same.
    #[inline]
    pub(super) fn peek_byte_or_nul(&self) -> u8 {
        // SAFETY: `ptr <= end`, and source text is followed by padding,
        // so a byte can be read from `ptr` even when it is at the end of the source text
        unsafe { self.position().read() }
    }

    /// Peek next two bytes of source without consuming them.
    ///
    /// Returns `None` if less than 2 bytes of source remain.
    ///
    /// As with [`peek_byte`], the bytes are read before checking how many bytes remain.
    ///
    /// [`peek_byte`]: Self::peek_byte
    #[inline]
    pub(super) fn peek_2_bytes(&self) -> Option<[u8; 2]> {
        // SAFETY: `ptr <= end`, and source text is followed by padding,
        // so 2 bytes can be read from `ptr` even when it is at the end of the source text
        let bytes = unsafe { self.position().read2() };
        // If less than 2 bytes of source remain, one of the bytes read is the first byte of padding
        if (bytes[0] == 0 || bytes[1] == 0) && self.remaining_bytes() < 2 {
            None
        } else {
            Some(bytes)
        }
    }

    /// Peek next byte of source without consuming it, without EOF bounds-check.
    ///
    /// # SAFETY
    /// Caller must ensure `LexerSource` is not at end of file.
    #[inline]
    pub(super) unsafe fn peek_byte_unchecked(&self) -> u8 {
        debug_assert!(self.ptr >= self.start && self.ptr < self.end);

        // SAFETY: Caller guarantees `ptr` is before `end` (i.e. not at end of file).
        // Methods of this type provide no way to allow `ptr` to be before `start`.
        // `LexerSource`'s invariants guarantee that `self.start` - `self.end` contains
        // allocated memory.
        // `LexerSource::new` takes an immutable ref `&str`, guaranteeing that the memory `self.ptr`
        // addresses cannot be aliased by a `&mut` ref as long as `LexerSource` exists.
        unsafe { self.position().read() }
    }
}

/// Wrapper around a pointer to a position in `LexerSource`.
///
/// `'a` is the brand of the `LexerSource` which created it (see [`LexerSource`] docs).
/// So a `SourcePosition<'a>` can only be used with that `LexerSource<'a>`,
/// and with other `SourcePosition<'a>`s which it created.
///
/// # SAFETY
/// `SourcePosition` must always be on a UTF-8 character boundary,
/// and within bounds of the `LexerSource` that created it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourcePosition<'a> {
    ptr: *const u8,
    /// Brand of the `LexerSource<'a>` which created this position.
    brand: Brand<'a>,
}

impl<'a> SourcePosition<'a> {
    /// Create a new `SourcePosition` from a pointer.
    ///
    /// `brand` is the brand of the `LexerSource` which the position belongs to.
    ///
    /// # SAFETY
    /// * Pointer must obey all the same invariants as `LexerSource::ptr`.
    /// * It must be created from the `LexerSource` which `brand` is the brand of.
    /// * It must be in bounds of the source text that `LexerSource` is created from,
    ///   or 1 byte after the end of the source text (i.e. positioned at EOF).
    /// * It must be positioned on a UTF-8 character boundary (or EOF).
    #[inline]
    pub(super) unsafe fn new(ptr: *const u8, brand: Brand<'a>) -> Self {
        Self { ptr, brand }
    }

    /// Create new `SourcePosition` which is `n` bytes after this one.
    /// The provenance of the pointer `SourcePosition` contains is maintained.
    ///
    /// # SAFETY
    /// Caller must ensure that advancing `SourcePosition` by `n` bytes does not make it
    /// past the end of `LexerSource` this `SourcePosition` was created from.
    /// NB: It is legal to use `add` to create a `SourcePosition`
    /// which is *on* the end of `LexerSource`, just not past it.
    #[inline]
    pub(super) unsafe fn add(self, n: usize) -> Self {
        // SAFETY: Caller guarantees that `add` will not go out of bounds
        unsafe { Self::new(self.ptr.add(n), self.brand) }
    }

    /// Create new `SourcePosition` which is `n` bytes before this one.
    /// The provenance of the pointer `SourcePosition` contains is maintained.
    ///
    /// # SAFETY
    /// Caller must ensure that reversing `SourcePosition` by `n` bytes does not make it
    /// before the start of `LexerSource` this `SourcePosition` was created from.
    #[inline]
    pub(super) unsafe fn sub(self, n: usize) -> Self {
        // SAFETY: Caller guarantees that `sub` will not go out of bounds
        unsafe { Self::new(self.ptr.sub(n), self.brand) }
    }

    /// Get the distance between this [`SourcePosition`] and another [`SourcePosition`] as `usize`.
    ///
    /// # SAFETY
    /// `self` must be equal to or after `origin`.
    #[inline]
    pub(super) unsafe fn offset_from(self, origin: Self) -> usize {
        // SAFETY: Caller guarantees `self` is not before `origin`.
        // Both have the same brand `'a`, so the same `LexerSource` created both,
        // and they're within the same allocation.
        unsafe { self.ptr.offset_from_unsigned(origin.ptr) }
    }

    /// Get the distance between this [`SourcePosition`] and another [`SourcePosition`] as `u32`.
    ///
    /// # SAFETY
    /// `self` must be equal to or after `origin`.
    #[inline]
    pub(super) unsafe fn offset_from_u32(self, origin: Self) -> u32 {
        // SAFETY: Caller guarantees `self` is not before `origin`.
        let offset = unsafe { self.offset_from(origin) };
        // Cannot overflow `u32` because of `MAX_LEN` check in `ValidSource::new`
        #[expect(clippy::cast_possible_truncation)]
        let offset = offset as u32;
        offset
    }

    /// Get the distance between this [`SourcePosition`] and another [`SourcePosition`] as `isize`.
    ///
    /// Return value will be positive if `self` is after `other`,
    /// negative if `self` is before `other`, or 0 if they're the same.
    #[inline]
    fn offset_from_signed(self, other: Self) -> isize {
        // SAFETY: Both have the same brand `'a`, so the same `LexerSource` created both,
        // and they're within the same allocation
        unsafe { self.ptr.offset_from(other.ptr) }
    }

    /// Returns `true` if this [`SourcePosition`] is at end of `source`.
    #[inline]
    pub(super) fn is_end_of(self, source: &LexerSource<'a>) -> bool {
        // TODO: Use `source.end().offset_from(self) == 0` instead?
        self.ptr == source.end
    }

    /// Read byte from this `SourcePosition`.
    ///
    /// If `SourcePosition` is at end of source text, the byte read is the first byte of padding,
    /// which is 0.
    ///
    /// # SAFETY
    /// `SourcePosition` must be in bounds of the source text, or at its end (it always is,
    /// unless it has been advanced past the end with `SourcePosition::add`).
    ///
    /// # Implementation details
    ///
    /// Using a reference for reading is copied from `core::slice::iter::next`.
    ///
    /// Using `ptr.as_ref_unchecked()` instead of `*ptr` or `ptr.read()` produces
    /// a 7% speed-up on Lexer benchmarks.
    ///
    /// The likely explanation is that going through `as_ref_unchecked()` produces a `&u8`,
    /// which carries `nonnull` and `dereferenceable` metadata in LLVM IR that a raw `*const u8` dereference does not.
    /// This may allow LLVM to better optimize the surrounding control flow in the lexer's hot loops
    /// (e.g. eliminating dead paths, speculative loads).
    /// Rust's stdlib uses the same technique in its slice iterator for similar reasons.
    #[inline]
    pub(super) unsafe fn read(self) -> u8 {
        debug_assert!(!self.ptr.is_null());

        // SAFETY:
        // Caller guarantees `self` is not after end of source text.
        // `LexerSource` is created from a `ValidSource`, so points to allocated, initialized memory,
        // which is followed by `PADDING` zero bytes. So the byte read is either a byte of source
        // text, or the first byte of padding.
        // `ValidSource` guarantees nothing writes to the source text, or to the padding, while
        // a `Lexer` created from it (and so this `SourcePosition`) exists.
        // Pointer is "dereferenceable" by definition as a `u8` is 1 byte and cannot span multiple objects.
        // Alignment is not relevant as `u8` is aligned on 1 (i.e. no alignment requirements).
        unsafe { *self.ptr.as_ref_unchecked() }
    }

    /// Read 2 bytes from this `SourcePosition`.
    ///
    /// Any bytes read from after the end of source text are padding, which is 0.
    ///
    /// # SAFETY
    /// `SourcePosition` must be in bounds of the source text, or at its end (it always is,
    /// unless it has been advanced past the end with `SourcePosition::add`).
    #[inline]
    pub(super) unsafe fn read2(self) -> [u8; 2] {
        debug_assert!(!self.ptr.is_null());

        // SAFETY:
        // Caller guarantees `self` is not after end of source text.
        // `LexerSource` is created from a `ValidSource`, so points to allocated, initialized memory,
        // which is followed by `PADDING` zero bytes, and `PADDING >= 2`.
        // `ValidSource` guarantees nothing writes to the source text, or to the padding, while
        // a `Lexer` created from it (and so this `SourcePosition`) exists.
        // Alignment is not relevant as `u8` is aligned on 1 (i.e. no alignment requirements).
        unsafe {
            let p = self.ptr.cast::<[u8; 2]>();
            *p.as_ref_unchecked()
        }
    }

    /// Read `N` bytes from this `SourcePosition`.
    ///
    /// Any bytes read from after the end of source text are padding, which is 0.
    ///
    /// `N` must be no more than [`PADDING`]. This is checked at compile time.
    ///
    /// # SAFETY
    /// `SourcePosition` must be in bounds of the source text, or at its end (it always is,
    /// unless it has been advanced past the end with `SourcePosition::add`).
    #[inline]
    pub(super) unsafe fn read_array<const N: usize>(self) -> [u8; N] {
        const { assert!(N <= PADDING) };

        // SAFETY:
        // Caller guarantees `self` is not after end of source text.
        // `LexerSource` is created from a `ValidSource`, so points to allocated, initialized memory,
        // which is followed by `PADDING` zero bytes, and `N <= PADDING`.
        // `ValidSource` guarantees nothing writes to the source text, or to the padding, while
        // a `Lexer` created from it (and so this `SourcePosition`) exists.
        // Alignment is not relevant as `u8` is aligned on 1 (i.e. no alignment requirements).
        unsafe { self.ptr.cast::<[u8; N]>().read() }
    }

    /// Get slice of bytes starting from this [`SourcePosition`], with length `len`.
    ///
    /// The slice may extend past the end of source text, into the padding which follows it.
    /// Bytes of padding are 0.
    ///
    /// # SAFETY
    /// * `SourcePosition` must be in bounds of the source text, or at its end.
    /// * The slice must not extend past the end of the padding. i.e. `len` must be no more than
    ///   the number of bytes of source text remaining after this position, plus [`PADDING`].
    ///   This is always the case if `len <= PADDING`.
    /// * The slice must not be used after the `Lexer` which this `SourcePosition` belongs to
    ///   is dropped, if it includes any bytes of padding. `'a` may outlive the padding
    ///   (see [`ValidSource`]).
    pub(super) unsafe fn slice(self, len: usize) -> &'a [u8] {
        // SAFETY: Caller guarantees `len` bytes can be read from this position,
        // and that the slice is not used after the padding ceases to be valid for reads
        unsafe { slice::from_raw_parts(self.ptr, len) }
    }
}

// Implement `Ord` and `PartialOrd` using `(*const u8)::offset_from` to utilize the invariant
// that `SourcePosition`s with the same `'a` are always within the same allocation.
impl Ord for SourcePosition<'_> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        let offset = self.offset_from_signed(*other);
        #[expect(clippy::comparison_chain)]
        if offset < 0 {
            Ordering::Less
        } else if offset == 0 {
            Ordering::Equal
        } else {
            Ordering::Greater
        }
    }
}

impl PartialOrd for SourcePosition<'_> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    #[inline]
    fn lt(&self, other: &Self) -> bool {
        self.offset_from_signed(*other) < 0
    }

    #[inline]
    fn le(&self, other: &Self) -> bool {
        self.offset_from_signed(*other) <= 0
    }

    #[inline]
    fn gt(&self, other: &Self) -> bool {
        self.offset_from_signed(*other) > 0
    }

    #[inline]
    fn ge(&self, other: &Self) -> bool {
        self.offset_from_signed(*other) >= 0
    }
}

/// Return if byte is a UTF-8 continuation byte.
#[inline]
const fn is_utf8_cont_byte(byte: u8) -> bool {
    // 0x80 - 0xBF are continuation bytes i.e. not 1st byte of a UTF-8 character sequence
    byte >= 0x80 && byte < 0xC0
}
