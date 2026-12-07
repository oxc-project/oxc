//! Normalizing `\r` and `\r\n` to `\n`, the only line break the IR supports.
//! The printer turns them into the configured line ending when it prints.
//!
//! A language's other line terminators (JS's U+2028 / U+2029) stay as written:
//! the IR allows them in a text, and Prettier keeps them.
//!
//! [`normalize_newlines`] builds the result in a [`String`].
//! [`normalize_newlines_in`] builds it in the arena.

use std::borrow::Cow;

use oxc_allocator::{Allocator, ArenaStringBuilder};

/// Replace `\r\n` and `\r` with `\n`, since it's the only line break type supported by the printer.
pub fn normalize_newlines(text: &str) -> Cow<'_, str> {
    match normalize_newlines_impl(text, String::with_capacity, String::push_str) {
        Some(normalized) => Cow::Owned(normalized),
        None => Cow::Borrowed(text),
    }
}

/// Same as [`normalize_newlines`], but the normalized text is built in `allocator`'s arena.
///
/// Returns `text` itself if it contains no `\r`, without copying it.
pub fn normalize_newlines_in<'a>(text: &'a str, allocator: &'a Allocator) -> &'a str {
    let create = |capacity| ArenaStringBuilder::with_capacity_in(capacity, allocator);
    match normalize_newlines_impl(text, create, ArenaStringBuilder::push_str) {
        Some(normalized) => normalized.into_str(),
        None => text,
    }
}

/// Replace `\r\n` and `\r` with `\n`, writing the result into a string builder.
///
/// The string builder is created with `create`, which is passed the capacity it needs.
/// `push_str` pushes a string to it.
///
/// Returns `None` if `text` contains no `\r`. No string builder is created.
fn normalize_newlines_impl<B>(
    text: &str,
    create: impl Fn(usize) -> B,
    push_str: impl Fn(&mut B, &str),
) -> Option<B> {
    let bytes = text.as_bytes();
    let mut result = None;
    let mut last_end = 0;
    while let Some(offset) = memchr::memchr(b'\r', &bytes[last_end..]) {
        let start = last_end + offset;
        // Create the string builder at the first match. Result is never longer than `text`.
        let result = result.get_or_insert_with(|| create(text.len()));
        push_str(result, &text[last_end..start]);
        push_str(result, "\n");
        // `\r\n` is one line break
        last_end = if bytes.get(start + 1) == Some(&b'\n') { start + 2 } else { start + 1 };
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
            "a\u{2029}\r\nb",
        ];
        for text in texts {
            let crlf = text.cow_replace("\r\n", "\n");
            let expected = crlf.cow_replace('\r', "\n");
            assert_eq!(normalize_newlines(text), expected, "{text:?}");

            let allocator = Allocator::default();
            assert_eq!(normalize_newlines_in(text, &allocator), expected, "{text:?}");
        }
        // LS / PS are not line breaks for the IR
        let text = "a\u{2028}b\u{2029}c";
        assert!(matches!(normalize_newlines(text), Cow::Borrowed(_)));
        // The text itself is returned, not a copy
        let allocator = Allocator::default();
        assert!(ptr::eq(normalize_newlines_in(text, &allocator), text));
    }
}
