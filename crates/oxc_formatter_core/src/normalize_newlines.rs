//! Normalizing line breaks to `\n`, the only line break the IR supports.
//! The printer turns them into the configured line ending when it prints.
//!
//! - [`CarriageReturn`] replaces `\r` and `\r\n`.
//! - [`LineTerminators`] also replaces U+2028 LINE SEPARATOR and U+2029 PARAGRAPH SEPARATOR,
//!   which are line terminators in JS.
//!
//! [`normalize_newlines`] builds the result in a [`String`].
//! [`normalize_newlines_in`] builds it in the arena.

use std::borrow::Cow;

use oxc_allocator::{Allocator, ArenaStringBuilder};
use oxc_data_structures::assert_unchecked;

/// U+2028 LINE SEPARATOR (LS). A line terminator in JS.
const LS: char = '\u{2028}';
/// U+2029 PARAGRAPH SEPARATOR (PS). A line terminator in JS.
const PS: char = '\u{2029}';

/// UTF-8 encoding of `c`, which must be 3 bytes long.
const fn char_bytes(c: char) -> [u8; 3] {
    assert!(c.len_utf8() == 3);
    let mut bytes = [0; 3];
    c.encode_utf8(&mut bytes);
    bytes
}

/// UTF-8 encoding of [`LS`].
const LS_BYTES: [u8; 3] = char_bytes(LS);
/// UTF-8 encoding of [`PS`].
const PS_BYTES: [u8; 3] = char_bytes(PS);
// LS and PS start with the same byte, so `LineTerminators` searches for one byte for both
const _: () = assert!(LS_BYTES[0] == PS_BYTES[0]);
/// First byte of the UTF-8 encodings of both [`LS`] and [`PS`].
const UNICODE_LINE_BREAK_FIRST_BYTE: u8 = LS_BYTES[0];
/// Last 2 bytes of the UTF-8 encoding of [`LS`].
const LS_LAST_2_BYTES: &[u8] = &[LS_BYTES[1], LS_BYTES[2]];
/// Last 2 bytes of the UTF-8 encoding of [`PS`].
const PS_LAST_2_BYTES: &[u8] = &[PS_BYTES[1], PS_BYTES[2]];

/// A set of line terminators for [`normalize_newlines`] and [`normalize_newlines_in`]
/// to replace with `\n`.
///
/// # SAFETY
///
/// [`normalize_newlines_impl`] skips bounds checks on the strength of these,
/// so implementors must ensure:
///
/// - `find` returns the index of a byte in `bytes`, and that byte starts a char
///   whenever `bytes` is the end of a `&str`, starting at a char boundary.
/// - `check` returns the length of the char `bytes` starts with.
pub unsafe trait Terminators: Copy {
    /// Find the first byte in `bytes` which can start one of the line terminators.
    fn find(&self, bytes: &[u8]) -> Option<usize>;

    /// Check if `bytes` starts with one of the line terminators.
    ///
    /// Returns whether it does, and the length of the char `bytes` starts with.
    ///
    /// `\r` must be the only 1-byte line terminator.
    /// The caller treats a 1-byte line terminator followed by `\n` as one line break, as `\r\n` is.
    ///
    /// # SAFETY
    ///
    /// `bytes` must be the end of a `&str`, starting at a byte `find` found.
    unsafe fn check(&self, bytes: &[u8]) -> (bool, usize);
}

/// Makes [`normalize_newlines`] and [`normalize_newlines_in`] replace `\r` and `\r\n` with `\n`.
#[derive(Clone, Copy)]
pub struct CarriageReturn;

// SAFETY: `find` only finds `\r`, which is a 1-byte char, and `check` returns 1
unsafe impl Terminators for CarriageReturn {
    /// Find the first `\r`.
    #[inline]
    fn find(&self, bytes: &[u8]) -> Option<usize> {
        memchr::memchr(b'\r', bytes)
    }

    /// `find` only finds `\r`, so `bytes` always starts with one.
    #[inline]
    unsafe fn check(&self, _bytes: &[u8]) -> (bool, usize) {
        (true, 1)
    }
}

/// Makes [`normalize_newlines`] and [`normalize_newlines_in`] replace `\r`, `\r\n`,
/// U+2028 LINE SEPARATOR and U+2029 PARAGRAPH SEPARATOR with `\n`.
#[derive(Clone, Copy)]
pub struct LineTerminators;

// SAFETY: `find` only finds `\r`, which is a 1-byte char, and `UNICODE_LINE_BREAK_FIRST_BYTE`,
// which starts a 3-byte char. `check` returns 1 for `\r`, and 3 otherwise.
unsafe impl Terminators for LineTerminators {
    /// Find the first `\r`, or the first [`UNICODE_LINE_BREAK_FIRST_BYTE`].
    #[inline]
    fn find(&self, bytes: &[u8]) -> Option<usize> {
        memchr::memchr2(b'\r', UNICODE_LINE_BREAK_FIRST_BYTE, bytes)
    }

    /// `\r` is a match. Any other char `find` finds starts with [`UNICODE_LINE_BREAK_FIRST_BYTE`],
    /// so it's 3 bytes long, and it's LS or PS if its last 2 bytes are theirs.
    #[inline]
    unsafe fn check(&self, bytes: &[u8]) -> (bool, usize) {
        // SAFETY: Caller guarantees `bytes` starts with a byte `find` found
        let next_byte = unsafe { *bytes.get_unchecked(0) };
        if next_byte == b'\r' {
            (true, 1)
        } else {
            // SAFETY: Caller guarantees `bytes` is the end of a `&str`.
            // It starts with `UNICODE_LINE_BREAK_FIRST_BYTE`, which starts a 3-byte char.
            let following_bytes = unsafe { bytes.get_unchecked(1..3) };
            let is_match = matches!(following_bytes, LS_LAST_2_BYTES | PS_LAST_2_BYTES);
            (is_match, 3)
        }
    }
}

/// A string builder for [`normalize_newlines_impl`] to build the normalized text in.
trait BuildString {
    /// What [`create`] allocates the string builder in.
    ///
    /// [`create`]: BuildString::create
    type Alloc: Copy;

    /// Create a string builder with at least `capacity` bytes of capacity.
    fn create(capacity: usize, allocator: Self::Alloc) -> Self;

    /// Push `s` onto the end of the string, without checking there's capacity for it.
    ///
    /// # SAFETY
    ///
    /// Spare capacity must be at least `s.len()` bytes.
    unsafe fn push_str_unchecked(&mut self, s: &str);
}

impl BuildString for String {
    type Alloc = ();

    /// Create a [`String`] with at least `capacity` bytes of capacity.
    #[inline]
    fn create(capacity: usize, _alloc: ()) -> Self {
        Self::with_capacity(capacity)
    }

    /// Push `s` onto the end of the string. With the spare capacity asserted,
    /// the compiler removes `push_str`'s check for it.
    #[inline]
    unsafe fn push_str_unchecked(&mut self, s: &str) {
        // SAFETY: Caller guarantees spare capacity is at least `s.len()` bytes
        unsafe { assert_unchecked!(self.capacity() - self.len() >= s.len()) };
        self.push_str(s);
    }
}

impl<'a> BuildString for ArenaStringBuilder<'a> {
    type Alloc = &'a Allocator;

    /// Create an [`ArenaStringBuilder`] in `allocator`'s arena,
    /// with at least `capacity` bytes of capacity.
    #[inline]
    fn create(capacity: usize, allocator: &'a Allocator) -> Self {
        Self::with_capacity_in(capacity, allocator)
    }

    /// Push `s` onto the end of the string. With the spare capacity asserted,
    /// the compiler removes `push_str`'s check for it.
    #[inline]
    unsafe fn push_str_unchecked(&mut self, s: &str) {
        // SAFETY: Caller guarantees spare capacity is at least `s.len()` bytes
        unsafe { assert_unchecked!(self.capacity() - self.len() >= s.len()) };
        self.push_str(s);
    }
}

/// Replace the line terminators matching `terminators` with "\n"
/// since its the only line break type supported by the printer
pub fn normalize_newlines<T: Terminators>(text: &str, terminators: T) -> Cow<'_, str> {
    match normalize_newlines_impl::<T, String>(text, terminators, ()) {
        Some(normalized) => Cow::Owned(normalized),
        None => Cow::Borrowed(text),
    }
}

/// Same as [`normalize_newlines`], but the normalized text is built in `allocator`'s arena.
///
/// Returns `text` itself if it contains none of the line terminators, without copying it.
pub fn normalize_newlines_in<'a, T: Terminators>(
    text: &'a str,
    terminators: T,
    allocator: &'a Allocator,
) -> &'a str {
    match normalize_newlines_impl::<T, ArenaStringBuilder>(text, terminators, allocator) {
        Some(normalized) => normalized.into_str(),
        None => text,
    }
}

/// Replace the line terminators in `terminators` with "\n", writing the result into a string builder.
///
/// The string builder is created with [`BuildString::create`], in `allocator`.
///
/// Returns `None` if `text` contains none of the line terminators. No string builder is created.
fn normalize_newlines_impl<T: Terminators, B: BuildString>(
    text: &str,
    terminators: T,
    allocator: B::Alloc,
) -> Option<B> {
    // SAFETY: A `&str` is never longer than `isize::MAX` bytes.
    // This removes the string builder's check that its capacity isn't more than that.
    unsafe { assert_unchecked!(text.len() <= isize::MAX.cast_unsigned()) };

    let bytes = text.as_bytes();

    // Invariants, which the `unsafe` blocks below rely on:
    // - `last_end <= from <= bytes.len()`.
    // - `last_end` and `from` are on char boundaries.
    // - Bytes pushed to `result` so far is no more than `last_end`.
    let mut result = None;
    let mut last_end = 0;
    let mut from = 0;

    // SAFETY: `from <= bytes.len()` (invariants above)
    while let Some(offset) = terminators.find(unsafe { bytes.get_unchecked(from..) }) {
        let start = offset + from;

        // SAFETY: `find` returns an index in the slice it's passed (`Terminators`'s contract).
        // This removes the bounds check on `bytes[start..]` below. It also tells the compiler
        // `text` isn't empty when it creates the string builder, so it doesn't add a path
        // for a 0-byte allocation.
        unsafe { assert_unchecked!(start < bytes.len()) };

        // SAFETY: `from` is on a UTF-8 char boundary, so the byte `find` found starts a char
        // (`Terminators`'s contract)
        let (is_match, len) = unsafe { terminators.check(&bytes[start..]) };

        // `len` is the length of the char at `start` (`Terminators`'s contract),
        // so this is the next char boundary
        from = start + len;
        if !is_match {
            // Another char with the same first byte
            continue;
        }

        // Create the string builder at the first match. Capacity is `text.len()`.
        let result = result.get_or_insert_with(|| B::create(text.len(), allocator));

        // SAFETY: `last_end <= start`, and both are on char boundaries.
        // The pushes are `start - last_end + 1` bytes. The line terminator they replace is
        // at least 1 byte, so bytes pushed so far stays no more than `from`, which is
        // no more than `text.len()`, the capacity.
        unsafe {
            result.push_str_unchecked(text.get_unchecked(last_end..start));
            result.push_str_unchecked("\n");
        }

        // `\r\n` is one line break. Any other line terminator is longer,
        // and its 2nd byte is a UTF-8 continuation byte, never `\n`.
        // So a `\n` here follows a `\r`, and skipping it leaves `from` on the next char boundary.
        // Checked after the pushes, not in `check`. For `CarriageReturn`, that leaves fewer values
        // to keep across the calls the pushes make.
        if bytes.get(start + 1) == Some(&b'\n') {
            from += 1;
        }

        last_end = from;
    }

    // `None` if nothing matched
    let mut result = result?;

    // SAFETY: `last_end <= text.len()`, and on a char boundary.
    // Bytes pushed so far is no more than `last_end`, so there's capacity for the rest.
    unsafe { result.push_str_unchecked(text.get_unchecked(last_end..)) };

    Some(result)
}

#[cfg(test)]
mod tests {
    use std::ptr;

    use cow_utils::CowUtils;

    use super::*;

    const LINE_TERMINATORS: [char; 3] = ['\r', LS, PS];

    #[test]
    fn normalize_newlines_edge_cases() {
        let texts = [
            "",
            "a",
            "a\nb",
            "\r",
            "\r\n",
            "\n\r",
            "\r\r",
            "\r\r\n",
            "\r\n\r\n",
            "a\rb\r\nc\nd",
            "a\r",
            "\ra",
            "あ\r\nい\rう",
            "\u{2028}\r\u{2029}",
            "\u{2028}\n",
            "a\u{2028}\nb",
            "a\u{2029}\r\nb",
            "a\u{2029}\n",
            "…€\u{2028}…",
        ];
        for text in texts {
            let crlf = text.cow_replace("\r\n", "\n");
            let cr = crlf.cow_replace('\r', "\n");
            assert_eq!(normalize_newlines(text, CarriageReturn), cr, "{text:?}");
            let all = cr.cow_replace(&LINE_TERMINATORS[..], "\n");
            assert_eq!(normalize_newlines(text, LineTerminators), all, "{text:?}");

            let allocator = Allocator::default();
            assert_eq!(normalize_newlines_in(text, CarriageReturn, &allocator), cr, "{text:?}");
            assert_eq!(normalize_newlines_in(text, LineTerminators, &allocator), all, "{text:?}");
        }
        // Chars sharing a terminator's first byte (`0xE2`) are not terminators
        let text = "a…€b";
        assert!(matches!(normalize_newlines(text, LineTerminators), Cow::Borrowed(_)));
        // The text itself is returned, not a copy
        let allocator = Allocator::default();
        assert!(ptr::eq(normalize_newlines_in(text, LineTerminators, &allocator), text));
    }
}
