//! How an attribute value this crate writes is quoted, and its quote and character references escaped.

use std::borrow::Cow;

use cow_utils::CowUtils;
use oxc_allocator::ArenaVec;
use oxc_formatter_core::{
    Format, FormatElement, FormatOptions, arena_cow_str,
    builders::{group, text},
    map_text_in_ir, spec, write,
};

use super::HtmlishFormatter;
use crate::context::HtmlishFormatContext;

/// Writes a value its child laid out, quoted, in a group.
pub(super) fn write_quoted<'a>(
    content: &impl Format<'a, HtmlishFormatContext<'a>>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    write_quoted_in("\"", content, f);
}

/// Writes a value laid out, in `quote`, in a group.
pub(super) fn write_quoted_in<'a>(
    quote: &'static str,
    content: &impl Format<'a, HtmlishFormatContext<'a>>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    write!(f, [text(quote), group(content), text(quote)]);
}

/// The quote a plain value prints in, the one in it escaped (`attribute::escape_quote`):
/// the preferred one ([`prefers_single_quote`], else `"`) unless it holds more of it than of the other, as Prettier picks.
pub(super) fn plain_quote(value: &str, f: &HtmlishFormatter<'_, '_>) -> u8 {
    spec::preferred_quote(value, if prefers_single_quote(f) { b'\'' } else { b'"' })
}

/// The quote a value this crate lays out prints in (a class list, `srcset`, a formatted `style` / `on*`):
/// a plain value's ([`plain_quote`]) under [`prefers_single_quote`], one rule for every value;
/// `"` elsewhere, as Prettier prints a value it formats (`style="font-family: &quot;Foo&quot;"`).
pub(super) fn laid_out_quote(value: &str, f: &HtmlishFormatter<'_, '_>) -> u8 {
    if prefers_single_quote(f) { plain_quote(value, f) } else { b'"' }
}

/// An attribute value this crate writes prefers `'` in an Astro template JS lays out under `jsxSingleQuote` (`compressHTML: jsx`),
/// as JS writes the rest of the template's; `"`, HTML's, elsewhere (apps/oxfmt/DIVERGENCES.md#astro-html-mode-jsx-single-quote).
pub(super) fn prefers_single_quote(f: &HtmlishFormatter<'_, '_>) -> bool {
    f.options().jsx_single_quote && f.context().tree().rules().jsx_template
}

/// `ir` with every `quote` in its texts escaped, for a value printed in it.
pub(super) fn escape_quote_in_ir<'a>(
    ir: ArenaVec<'a, FormatElement<'a>>,
    quote: u8,
    f: &HtmlishFormatter<'_, 'a>,
) -> ArenaVec<'a, FormatElement<'a>> {
    let indent_width = f.options().indent_width();
    map_text_in_ir(ir, f.allocator(), &mut |text, _, out| {
        if !text.contains(char::from(quote)) {
            return false;
        }
        out.push(FormatElement::text(escape_quote(text, quote, f), indent_width));
        true
    })
}

/// `value` holds a character reference (`&amp;`, `&#38;`), which HTML decodes before the code is read:
/// formatted as code, `&amp;` would print `& amp;`.
/// A legacy name without its `;` (`a&&copy`) is missed: only HTML's table of names tells one apart.
pub(super) fn holds_character_reference(value: &str) -> bool {
    value.split('&').skip(1).any(|rest| {
        let name = rest.bytes().take_while(u8::is_ascii_alphanumeric).count();
        rest.starts_with('#') || (name > 0 && rest.as_bytes().get(name) == Some(&b';'))
    })
}

/// A quoted attribute value, its quote entities read back (`raw`), so the choice does not depend on how the source quoted:
/// the preferred quote (`"`, or `'` where `prefers_single_quote`) unless the value holds more of it than of the other, the chosen quote escaped;
/// `written`, the value with its `"` quotes as written, when it prints so.
pub(super) fn write_quoted_value<'a>(
    raw: &'a str,
    written: Option<&'a str>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let prefers_single = prefers_single_quote(f);
    // `written` holds no `"`: it prints as is unless `'` is preferred and it holds none either
    if let Some(written) = written.filter(|_| !prefers_single || raw.contains('\'')) {
        write!(f, text(written));
        return;
    }
    let quote = plain_quote(raw, f);
    let quoted = quote_str(quote);
    write!(f, [text(quoted), text(escape_quote(raw, quote, f)), text(quoted)]);
}

/// `&apos;` and `&quot;` read back.
pub(super) fn unescaped<'a>(value: &'a str, f: &HtmlishFormatter<'_, 'a>) -> &'a str {
    if !value.contains('&') {
        return value;
    }
    let apos = value.cow_replace("&apos;", "'");
    match apos.cow_replace("&quot;", "\"") {
        Cow::Borrowed(_) => arena_cow_str(&apos, f),
        Cow::Owned(both) => f.allocator().alloc_str(&both),
    }
}

/// `"` re-escaped for a value printed in `"`.
pub(super) fn quoted_piece<'a>(piece: &'a str, f: &HtmlishFormatter<'_, 'a>) -> &'a str {
    escape_quote(piece, b'"', f)
}

/// The quote `quote` (a byte) as a text.
pub(super) fn quote_str(quote: u8) -> &'static str {
    if quote == b'\'' { "'" } else { "\"" }
}

/// `quote` (`"` or `'`) re-escaped for a value printed in it (a `char` pattern: a 1-char `&str` would build a substring searcher per call).
pub(super) fn escape_quote<'a>(piece: &'a str, quote: u8, f: &HtmlishFormatter<'_, 'a>) -> &'a str {
    if quote == b'\'' {
        arena_cow_str(&piece.cow_replace('\'', "&apos;"), f)
    } else {
        arena_cow_str(&piece.cow_replace('"', "&quot;"), f)
    }
}
