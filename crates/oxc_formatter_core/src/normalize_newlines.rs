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

/// UTF-8 encoding of U+2028 LINE SEPARATOR (LS). A line terminator in JS.
const LS: &[u8] = "\u{2028}".as_bytes();
/// UTF-8 encoding of U+2029 PARAGRAPH SEPARATOR (PS). A line terminator in JS.
const PS: &[u8] = "\u{2029}".as_bytes();
// `LineTerminators` searches for one byte for both, and checks 3 bytes from it
const _: () = assert!(LS.len() == 3 && PS.len() == 3 && LS[0] == PS[0]);

/// A set of line terminators for [`normalize_newlines`] and [`normalize_newlines_in`]
/// to replace with `\n`.
pub trait Terminators: Copy {
    /// Find the first byte in `bytes` which can start one of the line terminators.
    ///
    /// The byte must start a char, so the search must be for bytes which are never
    /// UTF-8 continuation bytes.
    fn find(&self, bytes: &[u8]) -> Option<usize>;

    /// Check if `bytes`, starting at a byte `find` found, starts with one of the line terminators.
    ///
    /// Returns whether it does, and the length of the char `bytes` starts with.
    ///
    /// `\r` must be the only 1-byte line terminator.
    /// The caller treats a 1-byte line terminator followed by `\n` as one line break, as `\r\n` is.
    fn check(&self, bytes: &[u8]) -> (bool, usize);
}

/// Makes [`normalize_newlines`] and [`normalize_newlines_in`] replace `\r` and `\r\n` with `\n`.
#[derive(Clone, Copy)]
pub struct CarriageReturn;

impl Terminators for CarriageReturn {
    /// Find the first `\r`.
    #[inline]
    fn find(&self, bytes: &[u8]) -> Option<usize> {
        memchr::memchr(b'\r', bytes)
    }

    /// `find` only finds `\r`, so `bytes` always starts with one.
    #[inline]
    fn check(&self, _bytes: &[u8]) -> (bool, usize) {
        (true, 1)
    }
}

/// Makes [`normalize_newlines`] and [`normalize_newlines_in`] replace `\r`, `\r\n`,
/// U+2028 LINE SEPARATOR and U+2029 PARAGRAPH SEPARATOR with `\n`.
/// These are the ECMAScript line terminators.
#[derive(Clone, Copy)]
pub struct LineTerminators;

impl Terminators for LineTerminators {
    /// Find the first `\r`, or the first byte of [`LS`] and [`PS`].
    #[inline]
    fn find(&self, bytes: &[u8]) -> Option<usize> {
        memchr::memchr2(b'\r', LS[0], bytes)
    }

    /// `\r` is a match. Any other char `find` finds starts with the first byte of [`LS`] and [`PS`],
    /// so it's 3 bytes long, and it's LS or PS if its bytes are theirs.
    #[inline]
    fn check(&self, bytes: &[u8]) -> (bool, usize) {
        if bytes[0] == b'\r' { (true, 1) } else { (matches!(&bytes[..3], LS | PS), 3) }
    }
}

/// Replace the line terminators matching `terminators` with "\n",
/// since it's the only line break type supported by the printer.
pub fn normalize_newlines<T: Terminators>(text: &str, terminators: T) -> Cow<'_, str> {
    match normalize_newlines_impl(text, terminators, String::with_capacity, String::push_str) {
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
    let create = |capacity| ArenaStringBuilder::with_capacity_in(capacity, allocator);
    match normalize_newlines_impl(text, terminators, create, ArenaStringBuilder::push_str) {
        Some(normalized) => normalized.into_str(),
        None => text,
    }
}

/// Replace the line terminators in `terminators` with "\n", writing the result into a string builder.
///
/// The string builder is created with `create`, which is passed the capacity it needs.
/// `push_str` pushes a string to it.
///
/// Returns `None` if `text` contains none of the line terminators. No string builder is created.
fn normalize_newlines_impl<T: Terminators, B>(
    text: &str,
    terminators: T,
    create: impl Fn(usize) -> B,
    push_str: impl Fn(&mut B, &str),
) -> Option<B> {
    let bytes = text.as_bytes();
    let mut result = None;
    let mut last_end = 0;
    let mut from = 0;
    while let Some(offset) = terminators.find(&bytes[from..]) {
        let start = from + offset;
        let (is_match, len) = terminators.check(&bytes[start..]);
        // `len` is the length of the char at `start`, so this is the next char boundary
        from = start + len;
        if !is_match {
            // Another char with the same first byte
            continue;
        }

        // Create the string builder at the first match. Result is never longer than `text`.
        let result = result.get_or_insert_with(|| create(text.len()));
        push_str(result, &text[last_end..start]);
        push_str(result, "\n");

        // `\r\n` is one line break. Any other line terminator is longer,
        // and its 2nd byte is a UTF-8 continuation byte, never `\n`.
        if bytes.get(start + 1) == Some(&b'\n') {
            from += 1;
        }
        last_end = from;
    }

    // `None` if nothing matched
    let mut result = result?;
    push_str(&mut result, &text[last_end..]);
    Some(result)
}

#[cfg(test)]
mod tests {
    use std::ptr;

    use cow_utils::CowUtils;

    use super::*;

    const LINE_TERMINATORS: [char; 3] = ['\r', '\u{2028}', '\u{2029}'];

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
