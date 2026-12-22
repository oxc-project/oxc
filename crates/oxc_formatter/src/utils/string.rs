use std::{borrow::Cow, ops::Deref};

use unicode_width::UnicodeWidthStr;

use oxc_allocator::Allocator;
use oxc_ast::ast::StringLiteral;
use oxc_formatter_core::{Format, arena_cow_str, normalize_newlines, spec::normalize_string};
use oxc_span::SourceType;
use oxc_syntax::identifier::is_identifier_name_patched;

use crate::{
    QuoteProperties, QuoteStyle,
    ast_nodes::{AstNode, AstNodes},
    formatter::{JsFormatter, prelude::*},
    print::host_js_string,
};

#[derive(Eq, PartialEq, Debug, Clone, Copy)]
pub enum StringLiteralParentKind {
    /// Variant to track tokens that are inside an expression
    Expression,
    /// Variant to track tokens that are inside a member
    Member,
    /// Variant to track tokens that are inside an import attribute
    ImportAttribute,
    /// Variant used when the string literal is inside a directive. This will apply
    /// a simplified logic of normalisation
    Directive,
}

/// Data structure of convenience to format string literals
#[derive(Clone, Copy, Debug)]
pub struct FormatLiteralStringToken<'a> {
    /// The current string
    string: &'a str,

    jsx: bool,

    /// A JSX attribute's value the host reads as a JS string ([`crate::JsxMarkup::js_string_attributes`]).
    js_string: bool,

    /// The parent that holds the token
    parent_kind: StringLiteralParentKind,
}

impl<'a> FormatLiteralStringToken<'a> {
    pub fn new(string: &'a str, jsx: bool, parent_kind: StringLiteralParentKind) -> Self {
        Self { string, jsx, js_string: false, parent_kind }
    }

    /// String literal `literal` as written: a JSX attribute's value, which a host may read as a JS string
    /// ([`crate::JsxMarkup::js_string_attributes`]), or an expression's.
    pub fn of_literal(
        literal: &AstNode<'_, 'a, StringLiteral<'a>>,
        f: &JsFormatter<'_, 'a>,
    ) -> Self {
        let mut token = Self::new(
            f.source_text().text_for(literal),
            false,
            StringLiteralParentKind::Expression,
        );
        if let AstNodes::JSXAttribute(attribute) = literal.parent() {
            token.jsx = true;
            token.js_string = matches!(
                attribute.parent(),
                AstNodes::JSXOpeningElement(element) if f.context().reads_js_string_attributes(&element.name)
            );
        }
        token
    }

    pub fn clean_text(&self, f: &JsFormatter<'_, 'a>) -> CleanedStringLiteralText<'a> {
        let options = f.options();
        let source_type = f.context().source_type();

        // In an HTML attribute, `'` whatever the string holds, but a directive as usual
        let (chosen_quote_style, force_chosen_quote) = if self.jsx {
            (options.jsx_quote_style, false)
        } else if self.parent_kind == StringLiteralParentKind::Directive {
            (options.quote_style, false)
        } else {
            (f.context().string_quote_style(), f.context().html_attribute_quote().is_some())
        };

        let is_quote_needed = match options.quote_properties {
            QuoteProperties::AsNeeded => false,
            QuoteProperties::Preserve => true,
            QuoteProperties::Consistent => f.context().is_quote_needed(),
        };

        let string_cleaner = LiteralStringNormalizer {
            token: *self,
            chosen_quote_style,
            force_chosen_quote,
            is_quote_needed,
            allocator: f.allocator(),
        };

        let content = string_cleaner.normalize_text(source_type);

        CleanedStringLiteralText { text: content }
    }
}

pub struct CleanedStringLiteralText<'a> {
    text: Cow<'a, str>,
}

impl Deref for CleanedStringLiteralText<'_> {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.text
    }
}

impl CleanedStringLiteralText<'_> {
    pub fn width(&self) -> usize {
        self.text.width()
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for CleanedStringLiteralText<'a> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // `text` borrows the source or the arena (quotes swapped) in all but the rare cases left owned,
        // which are copied into the arena here.
        text(arena_cow_str(&self.text, f)).fmt(f);
    }
}

/// Data structure of convenience to store some information about the
/// string that has been processed
#[derive(Clone, Copy)]
struct StringInformation {
    /// Currently used quote
    current_quote: QuoteStyle,
    /// This is the quote that is calculated and eventually used inside the string.
    /// It could be different from the one inside the formatter options
    preferred_quote: QuoteStyle,
    /// It flags if the raw content has quotes (single or double). The raw content is the
    /// content of a string literal without the quotes
    raw_content_has_quotes: bool,
}

impl FormatLiteralStringToken<'_> {
    /// This function determines which quotes should be used inside to enclose the string.
    /// The function take as a input the string **without quotes**.
    ///
    /// # How it works
    ///
    /// The function determines the preferred quote and alternate quote.
    /// The preferred quote is the one that comes from the formatter options. The alternate quote is the other one.
    ///
    /// We check how many preferred quotes we have inside the content. If this number is greater than the
    /// number alternate quotes that we have inside the content,
    /// then we swap them, so we can reduce the number of escaped quotes.
    ///
    /// For example, let's suppose that the preferred quote is double, and we have a string like this:
    /// ```js
    /// (" content \"\"\" don't ")
    /// ```
    /// Excluding the quotes at the start and beginning, we have three double quote and one single quote.
    /// If we decided to keep them like this, we would have three escaped quotes.
    ///
    /// But then, we choose the single quote as preferred quote and we would have only one quote that is escaped,
    /// resulting into a string like this:
    /// ```js
    /// (' content """ dont\'t ')
    /// ```
    /// Like this, we reduced the number of escaped quotes.
    fn compute_string_information(&self, chosen_quote: QuoteStyle) -> StringInformation {
        let literal = self.string;
        let alternate_quote = chosen_quote.other();
        let chosen_quote_byte = chosen_quote.as_byte();
        let alternate_quote_byte = alternate_quote.as_byte();

        debug_assert!(
            literal
                .bytes()
                .next()
                .is_some_and(|c| c == chosen_quote_byte || c == alternate_quote_byte),
            "string must start with a quote"
        );
        debug_assert!(
            literal
                .bytes()
                .last()
                .is_some_and(|c| c == chosen_quote_byte || c == alternate_quote_byte),
            "string must end with a quote"
        );

        let quoteless = &literal[1..literal.len() - 1];
        // Not `oxc_formatter_core::spec::preferred_quote`:
        // this one pass also derives `raw_content_has_quotes`, on a path every string literal takes.
        let (chosen_quote_count, alternate_quote_count) = quoteless.bytes().fold(
            (0u32, 0u32),
            |(chosen_quote_count, alternate_quote_count), current_character| {
                if current_character == chosen_quote_byte {
                    (chosen_quote_count + 1, alternate_quote_count)
                } else if current_character == alternate_quote_byte {
                    (chosen_quote_count, alternate_quote_count + 1)
                } else {
                    (chosen_quote_count, alternate_quote_count)
                }
            },
        );

        let current_quote =
            literal.bytes().next().and_then(QuoteStyle::from_byte).unwrap_or_default();

        StringInformation {
            current_quote,
            preferred_quote: if chosen_quote_count > alternate_quote_count {
                alternate_quote
            } else {
                chosen_quote
            },
            raw_content_has_quotes: chosen_quote_count > 0 || alternate_quote_count > 0,
        }
    }
}

/// Struct of convenience used to manipulate the string. It saves some state in order to apply
/// the normalize process.
struct LiteralStringNormalizer<'a> {
    /// The current token
    token: FormatLiteralStringToken<'a>,
    /// The quote that was set inside the configuration
    chosen_quote_style: QuoteStyle,
    /// Use `chosen_quote_style` even where the other one would need fewer escapes.
    force_chosen_quote: bool,
    /// State whether we need to print the quotes or not.
    is_quote_needed: bool,
    /// Arena for the strings with other quotes, so that `fmt` does not copy them again.
    allocator: &'a Allocator,
}

impl<'a> LiteralStringNormalizer<'a> {
    fn normalize_text(&self, source_type: SourceType) -> Cow<'a, str> {
        // Handle JSX attribute strings specially - they use HTML entity escaping
        if self.token.jsx && self.token.parent_kind == StringLiteralParentKind::Expression {
            return self.normalize_jsx_attribute();
        }

        let mut str_info = self.token.compute_string_information(self.chosen_quote_style);
        if self.force_chosen_quote {
            str_info.preferred_quote = self.chosen_quote_style;
        }
        match self.token.parent_kind {
            StringLiteralParentKind::Expression => self.normalize_string_literal(str_info),
            StringLiteralParentKind::Directive => self.normalize_directive(str_info),
            StringLiteralParentKind::ImportAttribute => self.normalize_import_attribute(str_info),
            StringLiteralParentKind::Member => self.normalize_type_member(str_info, source_type),
        }
    }

    /// Normalizes a JSX attribute string value using HTML entity escaping;
    /// one the host reads as a JS string as written, in the preferred quote unless it holds it.
    fn normalize_jsx_attribute(&self) -> Cow<'a, str> {
        let raw_content = self.raw_content();
        let current_quote =
            self.token.string.bytes().next().and_then(QuoteStyle::from_byte).unwrap_or_default();

        if self.token.js_string {
            let quote = host_js_string::quote(raw_content, self.chosen_quote_style)
                .unwrap_or(current_quote);
            return if quote == current_quote {
                normalize_newlines(self.token.string)
            } else {
                self.quoted(quote, &normalize_newlines(raw_content))
            };
        }

        let (normalized, chosen_quote) = normalize_jsx_string(raw_content, self.chosen_quote_style);

        match normalized {
            Cow::Borrowed(s) if s == raw_content && current_quote == chosen_quote => {
                // No changes needed, return original
                normalize_newlines(self.token.string)
            }
            // Content changed or quotes need swapping
            _ => self.quoted(chosen_quote, &normalize_newlines(&normalized)),
        }
    }

    fn normalize_import_attribute(&self, string_information: StringInformation) -> Cow<'a, str> {
        let quoteless = self.raw_content();
        let can_remove_quotes = !self.is_quote_needed && is_identifier_name_patched(quoteless);
        if can_remove_quotes {
            Cow::Borrowed(quoteless)
        } else {
            self.normalize_string_literal(string_information)
        }
    }

    fn normalize_directive(&self, string_information: StringInformation) -> Cow<'a, str> {
        // In directives, unnecessary escapes should be preserved.
        // See https://github.com/prettier/prettier/issues/1555
        // Thus we don't normalize the string.
        //
        // Since the string is not normalized, we should not change the quotes,
        // if the directive contains some quotes.
        //
        // Note that we could change the quotes if the preferred quote is escaped.
        // However, Prettier doesn't go that far.
        let normalized = normalize_newlines(self.raw_content());
        match normalized {
            Cow::Borrowed(string) => {
                if string_information.raw_content_has_quotes {
                    Cow::Borrowed(self.token.string)
                } else {
                    self.swap_quotes(string, string_information)
                }
            }
            Cow::Owned(string) => {
                let quote = if string_information.raw_content_has_quotes {
                    string_information.current_quote
                } else {
                    string_information.preferred_quote
                };
                self.quoted(quote, &string)
            }
        }
    }

    fn can_remove_number_quotes_by_file_type(&self, source_type: SourceType) -> bool {
        let text_to_check = self.raw_content();

        if text_to_check.bytes().next().is_some_and(|b| b.is_ascii_digit()) {
            if let Ok(parsed) = text_to_check.parse::<f64>() {
                // In TypeScript, numbers like members have different meaning from numbers.
                // Hence, if we see a number, we bail straightaway
                if source_type.is_typescript() {
                    return false;
                }

                // Rule out inexact floats and octal literals
                return parsed.to_string() == text_to_check;
            }

            return false;
        }
        false
    }

    fn normalize_type_member(
        &self,
        string_information: StringInformation,
        source_type: SourceType,
    ) -> Cow<'a, str> {
        let quoteless = self.raw_content();
        let can_remove_quotes = !self.is_quote_needed
            && (self.can_remove_number_quotes_by_file_type(source_type)
                || is_identifier_name_patched(quoteless));
        if can_remove_quotes {
            Cow::Borrowed(quoteless)
        } else {
            self.normalize_string_literal(string_information)
        }
    }

    fn normalize_string_literal(&self, string_information: StringInformation) -> Cow<'a, str> {
        let preferred_quote = string_information.preferred_quote;
        let polished_raw_content = normalize_string(
            self.raw_content(),
            string_information.preferred_quote.as_byte(),
            string_information.current_quote != string_information.preferred_quote,
        );

        match polished_raw_content {
            Cow::Borrowed(raw_content) => self.swap_quotes(raw_content, string_information),
            // content is owned, meaning we allocated a new string,
            // so we force replacing quotes, regardless
            Cow::Owned(s) => self.quoted(preferred_quote, &s),
        }
    }

    /// Returns the string without its quotes.
    fn raw_content(&self) -> &'a str {
        let content = self.token.string;
        &content[1..content.len() - 1]
    }

    fn swap_quotes(&self, content_to_use: &'a str, str_info: StringInformation) -> Cow<'a, str> {
        let original = self.token.string;

        if original.starts_with(str_info.preferred_quote.as_char()) {
            Cow::Borrowed(original)
        } else {
            self.quoted(str_info.preferred_quote, content_to_use)
        }
    }

    /// `content` in `quote`s, in the arena.
    fn quoted(&self, quote: QuoteStyle, content: &str) -> Cow<'a, str> {
        let quote = quote.as_str();
        Cow::Borrowed(self.allocator.alloc_concat_strs_array([quote, content, quote]))
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatLiteralStringToken<'a> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        self.clean_text(f).fmt(f);
    }
}

/// Counts actual single and double quotes in JSX attribute content,
/// accounting for HTML entities `&apos;` and `&quot;`.
fn count_jsx_quotes(raw_content: &str) -> (u32, u32) {
    let mut single_count = 0u32;
    let mut double_count = 0u32;
    let mut i = 0;
    let bytes = raw_content.as_bytes();

    while i < bytes.len() {
        if bytes[i] == b'\'' {
            single_count += 1;
            i += 1;
        } else if bytes[i] == b'"' {
            double_count += 1;
            i += 1;
        } else if bytes[i] == b'&' {
            // Check for HTML entities
            if raw_content[i..].starts_with("&apos;") {
                single_count += 1;
                i += 6; // len of "&apos;"
            } else if raw_content[i..].starts_with("&quot;") {
                double_count += 1;
                i += 6; // len of "&quot;"
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }

    (single_count, double_count)
}

/// Normalizes a JSX attribute string value using HTML entity escaping.
///
/// Algorithm (matching Prettier):
/// 1. Unescape `&apos;` → `'` and `&quot;` → `"`
/// 2. Count quotes to pick the style that minimizes escaping
/// 3. Escape only the chosen quote type using HTML entities
///
/// Returns the normalized content (without quotes) and the chosen quote style.
fn normalize_jsx_string(
    raw_content: &str,
    preferred_quote: QuoteStyle,
) -> (Cow<'_, str>, QuoteStyle) {
    // Count quotes (accounting for HTML entities)
    let (single_count, double_count) = count_jsx_quotes(raw_content);

    // Choose quote that minimizes escaping, preferring the configured quote when counts are equal
    let chosen_quote = if preferred_quote == QuoteStyle::Double {
        if double_count > single_count { QuoteStyle::Single } else { QuoteStyle::Double }
    } else if single_count > double_count {
        QuoteStyle::Double
    } else {
        QuoteStyle::Single
    };

    // Fast path: check if any HTML entities or quotes that need escaping exist
    let has_apos_entity = raw_content.contains("&apos;");
    let has_quot_entity = raw_content.contains("&quot;");
    let has_raw_single = raw_content.as_bytes().contains(&b'\'');
    let has_raw_double = raw_content.as_bytes().contains(&b'"');

    let needs_unescape = has_apos_entity || has_quot_entity;
    let needs_escape = match chosen_quote {
        QuoteStyle::Double => has_raw_double,
        QuoteStyle::Single => has_raw_single,
    };

    // Fast path: no changes needed
    if !needs_unescape && !needs_escape {
        return (Cow::Borrowed(raw_content), chosen_quote);
    }

    // Slow path: allocate and transform
    // First unescape HTML entities, then escape the chosen quote type
    let mut result = String::with_capacity(raw_content.len());
    let mut chars = raw_content.char_indices();

    while let Some((i, ch)) = chars.next() {
        if ch == '&' {
            if raw_content[i..].starts_with("&apos;") {
                // Unescape &apos; to '
                if chosen_quote == QuoteStyle::Single {
                    // Need to keep it escaped
                    result.push_str("&apos;");
                } else {
                    result.push('\'');
                }
                // Skip the remaining 5 chars of "&apos;" (we already consumed '&')
                for _ in 0..5 {
                    chars.next();
                }
            } else if raw_content[i..].starts_with("&quot;") {
                // Unescape &quot; to "
                if chosen_quote == QuoteStyle::Double {
                    // Need to keep it escaped
                    result.push_str("&quot;");
                } else {
                    result.push('"');
                }
                // Skip the remaining 5 chars of "&quot;" (we already consumed '&')
                for _ in 0..5 {
                    chars.next();
                }
            } else {
                result.push('&');
            }
        } else if ch == '\'' && chosen_quote == QuoteStyle::Single {
            // Escape raw single quote
            result.push_str("&apos;");
        } else if ch == '"' && chosen_quote == QuoteStyle::Double {
            // Escape raw double quote
            result.push_str("&quot;");
        } else {
            result.push(ch);
        }
    }

    (Cow::Owned(result), chosen_quote)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_newline() {
        // \n unchanged
        assert_eq!(normalize_string("a\nb", b'"', true), "a\nb");
        // \r\n -> \n
        assert_eq!(normalize_string("a\r\nb", b'"', true), "a\nb");
        // \r -> \n (single CR)
        assert_eq!(normalize_string("a\rb", b'"', true), "a\nb");
        assert_eq!(normalize_string("a\r", b'"', true), "a\n");
        assert_eq!(normalize_string("\rb", b'"', true), "\nb");
        // escaped \r\n -> escaped \n
        assert_eq!(normalize_string("a\\\r\nb", b'"', true), "a\\\nb");
        // escaped \r -> escaped \n (single CR)
        assert_eq!(normalize_string("a\\\rb", b'"', true), "a\\\nb");
    }

    #[test]
    fn normalize_escapes() {
        assert_eq!(normalize_string("\\", b'"', true), "\\");
        assert_eq!(normalize_string("\\t", b'"', true), "\\t");
        assert_eq!(normalize_string("\\\u{2028}", b'"', true), "\\\u{2028}");
        assert_eq!(normalize_string("\\\u{2029}", b'"', true), "\\\u{2029}");

        assert_eq!(normalize_string(r"a\a", b'"', true), r"a\a");
        assert_eq!(normalize_string(r"👍\👍", b'\'', true), r"👍\👍");
        assert_eq!(normalize_string("\\\u{2027}", b'"', true), "\\\u{2027}");
        assert_eq!(normalize_string("\\\u{2030}", b'"', true), "\\\u{2030}");
    }

    #[test]
    fn normalize_quotes() {
        assert_eq!(normalize_string("\"", b'"', true), "\\\"");
        assert_eq!(normalize_string(r"\'", b'"', true), r"'");

        assert_eq!(normalize_string(r"\'", b'"', false), r"\'");
        assert_eq!(normalize_string("\"", b'\'', false), "\"");
        assert_eq!(normalize_string("\\'", b'\'', false), "\\'");
        assert_eq!(normalize_string("\\\"", b'\'', false), "\\\"");
    }

    #[test]
    fn jsx_count_quotes() {
        // Raw quotes
        assert_eq!(count_jsx_quotes("'"), (1, 0));
        assert_eq!(count_jsx_quotes("\""), (0, 1));
        assert_eq!(count_jsx_quotes("' \""), (1, 1));

        // HTML entities
        assert_eq!(count_jsx_quotes("&apos;"), (1, 0));
        assert_eq!(count_jsx_quotes("&quot;"), (0, 1));
        assert_eq!(count_jsx_quotes("&apos; &quot;"), (1, 1));

        // Mixed
        assert_eq!(count_jsx_quotes("' &apos;"), (2, 0));
        assert_eq!(count_jsx_quotes("\" &quot;"), (0, 2));

        // No quotes
        assert_eq!(count_jsx_quotes("foo"), (0, 0));
        assert_eq!(count_jsx_quotes("&amp;"), (0, 0));
    }

    #[test]
    fn jsx_normalize_no_changes() {
        // No quotes, no entities - should return borrowed
        let (result, quote) = normalize_jsx_string("foo", QuoteStyle::Double);
        assert!(matches!(result, Cow::Borrowed(_)));
        assert_eq!(result, "foo");
        assert_eq!(quote, QuoteStyle::Double);
    }

    #[test]
    fn jsx_normalize_unescape_entities() {
        // &apos; should be unescaped when using double quotes
        let (result, quote) = normalize_jsx_string("&apos;", QuoteStyle::Double);
        assert_eq!(result, "'");
        assert_eq!(quote, QuoteStyle::Double);

        // &quot; should be unescaped when using single quotes
        let (result, quote) = normalize_jsx_string("&quot;", QuoteStyle::Single);
        assert_eq!(result, "\"");
        assert_eq!(quote, QuoteStyle::Single);
    }

    #[test]
    fn jsx_normalize_escape_raw_quotes() {
        // Raw ' with single quote preference -> switches to double quotes to avoid escaping
        let (result, quote) = normalize_jsx_string("'", QuoteStyle::Single);
        assert_eq!(result, "'");
        assert_eq!(quote, QuoteStyle::Double);

        // Raw " with double quote preference -> switches to single quotes to avoid escaping
        let (result, quote) = normalize_jsx_string("\"", QuoteStyle::Double);
        assert_eq!(result, "\"");
        assert_eq!(quote, QuoteStyle::Single);

        // When both quotes are present and counts are equal, use preferred and escape
        // ' " with single preferred -> use single, escape the '
        let (result, quote) = normalize_jsx_string("' \"", QuoteStyle::Single);
        assert_eq!(result, "&apos; \"");
        assert_eq!(quote, QuoteStyle::Single);

        // ' " with double preferred -> use double, escape the "
        let (result, quote) = normalize_jsx_string("' \"", QuoteStyle::Double);
        assert_eq!(result, "' &quot;");
        assert_eq!(quote, QuoteStyle::Double);
    }

    #[test]
    fn jsx_normalize_prefer_less_escaping() {
        // When preferred is double but double quotes are more common, switch to single
        // Input: ' " " -> 1 single, 2 double
        let (result, quote) = normalize_jsx_string("' \" \"", QuoteStyle::Double);
        assert_eq!(quote, QuoteStyle::Single);
        assert_eq!(result, "&apos; \" \"");

        // When preferred is single but single quotes are more common, switch to double
        // Input: ' ' " -> 2 single, 1 double
        let (result, quote) = normalize_jsx_string("' ' \"", QuoteStyle::Single);
        assert_eq!(quote, QuoteStyle::Double);
        assert_eq!(result, "' ' &quot;");
    }

    #[test]
    fn jsx_normalize_with_entities_and_raw() {
        // &apos; " -> 1 single, 1 double - prefer double quotes
        let (result, quote) = normalize_jsx_string("&apos; \"", QuoteStyle::Double);
        assert_eq!(quote, QuoteStyle::Double);
        assert_eq!(result, "' &quot;");

        // ' &quot; -> 1 single, 1 double - prefer single quotes
        let (result, quote) = normalize_jsx_string("' &quot;", QuoteStyle::Single);
        assert_eq!(quote, QuoteStyle::Single);
        assert_eq!(result, "&apos; \"");
    }

    #[test]
    fn jsx_normalize_other_entities_preserved() {
        // &amp; and other entities should be preserved
        let (result, quote) = normalize_jsx_string("&amp;", QuoteStyle::Double);
        assert_eq!(result, "&amp;");
        assert_eq!(quote, QuoteStyle::Double);

        // Mixed entities
        let (result, quote) = normalize_jsx_string("&apos;&amp;&quot;", QuoteStyle::Double);
        assert_eq!(quote, QuoteStyle::Double);
        assert_eq!(result, "'&amp;&quot;");
    }
}
