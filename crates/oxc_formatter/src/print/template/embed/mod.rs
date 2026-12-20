mod css;
mod graphql;
mod html;
mod markdown;

use oxc_allocator::{Allocator, ArenaStringBuilder, ArenaVec};
use oxc_ast::ast::*;
use oxc_formatter_core::{FormatElement, NextText, for_each_class_index_in_ir, map_text_in_ir};
use oxc_span::GetSpan;

use crate::{
    ast_nodes::{AstNode, AstNodes},
    formatter::prelude::*,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum EmbedLanguage {
    Css,
    Graphql,
    Html,
    Markdown,
}

fn tagged_template_language(tagged: &TaggedTemplateExpression<'_>) -> Option<EmbedLanguage> {
    match get_tag_name(&tagged.tag)? {
        "css" | "styled" => Some(EmbedLanguage::Css),
        "gql" | "graphql" => Some(EmbedLanguage::Graphql),
        "html" => Some(EmbedLanguage::Html),
        // Markdown never supports `${}` (Prettier doesn't either)
        "md" | "markdown" if tagged.quasi.is_no_substitution_template() => {
            Some(EmbedLanguage::Markdown)
        }
        _ => None,
    }
}

fn is_graphql_callee(callee: &Expression<'_>) -> bool {
    matches!(callee, Expression::Identifier(id) if id.name == "graphql")
}

/// The language of a `/* HTML */` or `/* GraphQL */` comment right before the template.
fn template_comment_language(
    template: &TemplateLiteral<'_>,
    f: &JsFormatter<'_, '_>,
) -> Option<EmbedLanguage> {
    let start = template.span.start;
    let comment = f.comments().all_comments_before(start).last()?;
    let source_text = f.source_text();
    // Nothing but whitespace in between, unlike `const html /* HTML */ = \`...\``
    if !comment.is_block()
        || !source_text.all_bytes_match(comment.span.end, start, |b| b.is_ascii_whitespace())
    {
        return None;
    }
    match source_text.text_for(&comment.content_span()) {
        " HTML " => Some(EmbedLanguage::Html),
        " GraphQL " => Some(EmbedLanguage::Graphql),
        _ => None,
    }
}

/// Try to format a template literal with the embedded formatter if supported.
/// Returns `true` if formatting was performed, `false` if not applicable.
pub(super) fn try_format_template_literal<'a>(
    template: &AstNode<'_, 'a, TemplateLiteral<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) -> bool {
    // Where embedded languages are not formatted (`embeddedLanguageFormatting: off`), embeds print verbatim
    f.session().formats_embedded_languages()
        && (
            // Angular `@Component({ template, styles })`
            try_format_angular_component(template, f)
            // styled-jsx: <style jsx>{`...`}</style> or <div css={`...`} />
            || try_format_css_template(template, f)
            // graphql(`...`) function call
            || try_format_graphql_call(template, f)
            // Language comment: /* HTML */ `...` or /* GraphQL */ `...`
            || try_format_comment_embedded(template, f)
        )
}

/// Try to format a tagged template with the embedded formatter if supported.
/// Returns `true` if formatting was performed, `false` if not applicable.
pub(super) fn try_format_embedded_template<'a>(
    tagged: &AstNode<'_, 'a, TaggedTemplateExpression<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) -> bool {
    if !f.session().formats_embedded_languages() {
        return false;
    }
    match tagged_template_language(tagged) {
        Some(EmbedLanguage::Css) => css::format_css_doc(&tagged.quasi(), f),
        Some(EmbedLanguage::Graphql) => graphql::format_graphql_doc(&tagged.quasi(), f),
        Some(EmbedLanguage::Html) => html::format_html_doc(&tagged.quasi(), f, false),
        Some(EmbedLanguage::Markdown) => markdown::try_embed_markdown(tagged, f),
        None => false,
    }
}

fn get_tag_name<'a>(expr: &'a Expression<'a>) -> Option<&'a str> {
    let expr = expr.get_inner_expression();
    match expr {
        Expression::Identifier(ident) => Some(ident.name.as_str()),
        Expression::StaticMemberExpression(member) => get_tag_name(&member.object),
        Expression::ComputedMemberExpression(exp) => get_tag_name(&exp.object),
        Expression::CallExpression(call) => get_tag_name(&call.callee),
        _ => None,
    }
}

/// Whether `expr` is a template targeted by embedded formatting, and if so, whether it hugs its parent
/// (a sole call argument ``foo(css`...`)``, an arrow body ``() => css`...` ``).
///
/// Decided from the AST alone (the same tag, callee and comment classifiers as the `try_format_*` sites),
/// not from whether formatting succeeds,
/// so the surrounding layout does not depend on the content being valid.
///
/// - `None`: not a target, or embedded languages are not formatted (`embeddedLanguageFormatting: off`),
///   the caller keeps the rule for verbatim templates
/// - `Some(false)`: a line break between the tag and the quasi,
///   or HTML without both leading and trailing whitespace (whitespace-sensitive)
/// - `Some(true)`: otherwise
pub fn embed_hug(
    expr: &Expression<'_>,
    call: Option<&CallExpression<'_>>,
    f: &JsFormatter<'_, '_>,
) -> Option<bool> {
    if !f.session().formats_embedded_languages() {
        return None;
    }

    let (language, template) = match expr {
        Expression::TaggedTemplateExpression(tagged) => {
            let language = tagged_template_language(tagged)?;
            // A line comment between the tag and the quasi already breaks the line: ``html // c\n`...` ``
            if f.source_text()
                .contains_newline_between(tagged.tag.span().end, tagged.quasi.span.start)
            {
                return Some(false);
            }
            (language, &tagged.quasi)
        }
        Expression::TemplateLiteral(template) => {
            let language = if call.is_some_and(|call| is_graphql_callee(&call.callee)) {
                EmbedLanguage::Graphql
            } else {
                template_comment_language(template, f)?
            };
            (language, template.as_ref())
        }
        _ => return None,
    };

    if language != EmbedLanguage::Html || f.options().html_whitespace_sensitivity_ignore {
        return Some(true);
    }
    let has_leading_ws = template
        .quasis
        .first()
        .and_then(|q| q.value.cooked?.as_str())
        .is_some_and(|s| s.starts_with(|c: char| c.is_ascii_whitespace()));
    let has_trailing_ws = template
        .quasis
        .last()
        .and_then(|q| q.value.cooked?.as_str())
        .is_some_and(|s| s.ends_with(|c: char| c.is_ascii_whitespace()));
    Some(has_leading_ws && has_trailing_ws)
}

/// Try to format a template literal inside a `graphql()` function call.
/// Returns `true` if formatting was performed, `false` if not applicable.
fn try_format_graphql_call<'a>(
    template: &AstNode<'_, 'a, TemplateLiteral<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) -> bool {
    let AstNodes::CallExpression(call) = template.parent() else { return false };
    if !is_graphql_callee(&call.callee) {
        return false;
    }
    graphql::format_graphql_doc(template, f)
}

/// Try to format a template literal with a language comment (e.g., `/* HTML */`).
/// Returns `true` if formatting was performed, `false` if not applicable.
///
/// Supported languages:
/// - HTML
/// - GraphQL
fn try_format_comment_embedded<'a>(
    template: &AstNode<'_, 'a, TemplateLiteral<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) -> bool {
    match template_comment_language(template, f) {
        Some(EmbedLanguage::Html) => html::format_html_doc(template, f, false),
        Some(EmbedLanguage::Graphql) => graphql::format_graphql_doc(template, f),
        _ => false,
    }
}

/// Try to format a template literal inside css prop or styled-jsx with the embedded formatter.
/// Returns `true` if formatting was attempted, `false` if not applicable.
fn try_format_css_template<'a>(
    template_literal: &AstNode<'_, 'a, TemplateLiteral<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) -> bool {
    if !is_in_css_jsx(template_literal) {
        return false;
    }
    css::format_css_doc(template_literal, f)
}

/// Check if the template literal is inside a `css` prop or `<style jsx>` element.
fn is_in_css_jsx<'a>(node: &AstNode<'_, 'a, TemplateLiteral<'a>>) -> bool {
    let AstNodes::JSXExpressionContainer(container) = node.parent() else {
        return false;
    };

    match container.parent() {
        AstNodes::JSXAttribute(attribute) => {
            if let JSXAttributeName::Identifier(ident) = &attribute.name
                && ident.name == "css"
            {
                return true;
            }
        }
        AstNodes::JSXElement(element) => {
            if let JSXElementName::Identifier(ident) = &element.opening_element.name
                && ident.name == "style"
                && element.opening_element.attributes.iter().any(|attr| {
                    matches!(attr.as_attribute().and_then(|a| a.name.as_identifier()), Some(name) if name.name == "jsx")
                })
            {
                return true;
            }
        }
        _ => {}
    }
    false
}

/// Try to format a template literal inside Angular @Component's template/styles property.
/// Returns `true` if formatting was performed, `false` if not applicable.
fn try_format_angular_component<'a>(
    template_literal: &AstNode<'_, 'a, TemplateLiteral<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) -> bool {
    match get_angular_component_property(template_literal) {
        Some("template") => html::format_html_doc(template_literal, f, true),
        Some("styles") => css::format_css_doc(template_literal, f),
        _ => false,
    }
}

/// Detect Angular `@Component({ template: \`...\`, styles: \`...\` })`.
fn get_angular_component_property<'a>(
    node: &AstNode<'_, 'a, TemplateLiteral<'a>>,
) -> Option<&'a str> {
    let prop = match node.parent() {
        AstNodes::ObjectProperty(prop) => prop,
        AstNodes::ArrayExpression(arr) => {
            let AstNodes::ObjectProperty(prop) = arr.parent() else {
                return None;
            };
            prop
        }
        _ => return None,
    };

    if prop.key.is_computed() {
        return None;
    }
    let PropertyKey::StaticIdentifier(key) = &prop.key else {
        return None;
    };

    let AstNodes::ObjectExpression(obj) = prop.parent() else {
        return None;
    };
    let AstNodes::CallExpression(call) = obj.parent() else {
        return None;
    };
    let Expression::Identifier(ident) = &call.callee else {
        return None;
    };
    if ident.name.as_str() != "Component" {
        return None;
    }
    if !matches!(call.parent(), AstNodes::Decorator(_)) {
        return None;
    }

    match key.name.as_str() {
        "template" | "styles" => Some(key.name.as_str()),
        _ => None,
    }
}

// ---

/// Re-escape every `Text` and `Token` of an embedded IR with `escape` ([escape_template_chars], [escape_backticks_raw]).
fn escape_text_in_ir<'a>(
    ir: ArenaVec<'a, FormatElement<'a>>,
    f: &JsFormatter<'_, 'a>,
    escape: impl Fn(&'a str, NextText<'_, 'a>, &'a Allocator) -> Option<&'a str>,
) -> ArenaVec<'a, FormatElement<'a>> {
    let allocator = f.allocator();
    let indent_width = f.options().indent_width;
    escape_class_strings_in_ir(&ir, f, &escape);
    map_text_in_ir(ir, allocator, &mut |text, next, out| {
        let Some(text) = escape(text, next, allocator) else { return false };
        out.push(FormatElement::text(text, indent_width));
        true
    })
}

/// Escapes the class strings an embedded IR refers to by index (Tailwind sorting, `wrapClassNames`),
/// which are the session's, not the IR's: `map_text_in_ir` never sees them.
/// Each once, though both forms of a convertible class string refer to the same one;
/// nothing prints right after one as far as its escape can tell ([`NextText::end`]).
pub(super) fn escape_class_strings_in_ir<'a>(
    ir: &[FormatElement<'a>],
    f: &JsFormatter<'_, 'a>,
    escape: &impl Fn(&'a str, NextText<'_, 'a>, &'a Allocator) -> Option<&'a str>,
) {
    // With no class string registered (both class features off, or no class in the run), skip the walk
    if !f.session().has_tailwind_classes() {
        return;
    }
    let mut indices = Vec::new();
    for_each_class_index_in_ir(ir, &mut |index| indices.push(index));
    if indices.is_empty() {
        return;
    }
    indices.sort_unstable();
    indices.dedup();
    let allocator = f.allocator();
    for index in indices {
        f.session().map_tailwind_class(index, |class| {
            escape(allocator.alloc_str(class), NextText::end(), allocator).map(str::to_string)
        });
    }
}

/// Escape characters that would break template literal syntax,
/// in an embedded IR re-inserted into a JS template literal built from `.cooked` values (html-in-js, gql-in-js).
///
/// Equivalent to Prettier's `uncookTemplateElementValue`:
/// `cookedValue.replaceAll(/([\\`]|\$\{)/gu, String.raw`\$1`);`
///
/// A `$` ending `s` makes a `${` with a `{` the `next` text starts with: the child may print `$` and `{{` from two texts.
///
/// Returns `None` when no escape is needed.
///
/// NOTE: This round-trip is lossy for any other JS escape in `.raw`, same as Prettier.
/// e.g. `\uD83D\uDE00` is printed as `😀`, `\u200B` as an invisible character.
/// The cooked value stays the same, but `.raw` and the author's intent do not.
/// Embedding only quasis whose `.raw` equals the re-escaped `.cooked` would keep them as-is.
fn escape_template_chars<'a>(
    s: &'a str,
    next: NextText<'_, 'a>,
    allocator: &'a Allocator,
) -> Option<&'a str> {
    // All escape targets (`\`, `` ` ``, `${`) are single-byte ASCII;
    // UTF-8 continuation bytes never match, so byte scans/copies are safe.
    let bytes = s.as_bytes();
    let brace_follows = s.ends_with('$') && next.first().is_some_and(|next| next.starts_with('{'));
    let opens_expression = |i: usize| bytes.get(i + 1).map_or(brace_follows, |&b| b == b'{');
    let first = bytes
        .iter()
        .enumerate()
        .position(|(i, &b)| b == b'\\' || b == b'`' || (b == b'$' && opens_expression(i)))?;

    let mut result = ArenaStringBuilder::with_capacity_in(bytes.len(), allocator);
    result.push_str(&s[..first]);

    let mut run_start = first;
    let mut i = first;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' || b == b'`' {
            result.push_str(&s[run_start..i]);
            result.push('\\');
            result.push(b as char);
            i += 1;
            run_start = i;
        } else if b == b'$' && opens_expression(i) {
            result.push_str(&s[run_start..i]);
            result.push_str("\\$");
            i += 1;
            run_start = i;
        } else {
            i += 1;
        }
    }
    result.push_str(&s[run_start..]);

    Some(result.into_str())
}

/// Escape backticks in raw mode for markdown-in-JS template literals.
///
/// Equivalent to Prettier's `escapeTemplateCharacters(doc, /* raw */ true)`:
/// <https://github.com/prettier/prettier/blob/90983f40dce5e20beea4e5618b5e0426a6a7f4f0/src/language-js/print/template-literal.js#L277-L287>
/// `str.replaceAll(/(\\*)`/g, "$1$1\\`")`
///
/// For each backtick, doubles the preceding backslashes and adds `\` before the backtick:
/// - `` ` `` → `` \` ``
/// - `` \` `` → `` \\\` ``
/// - `` \\` `` → `` \\\\\` ``
///
/// Returns `None` when no escape is needed.
fn escape_backticks_raw<'a>(s: &'a str, allocator: &'a Allocator) -> Option<&'a str> {
    // `` ` `` and `\` are ASCII; UTF-8 continuation bytes never match,
    // so the byte walk is safe and avoids per-char decode.
    let bytes = s.as_bytes();
    if !bytes.contains(&b'`') {
        return None;
    }
    let mut result = ArenaStringBuilder::with_capacity_in(bytes.len() + 1, allocator);
    let mut run_start = 0;
    let mut bs_count: usize = 0;
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'\\' {
            bs_count += 1;
        } else if b == b'`' {
            // Emit the run up to (but not including) the backtick;
            // this already contains the original `bs_count` backslashes.
            // Then emit `bs_count` MORE backslashes to double them,
            // plus the `\` that escapes the backtick itself.
            result.push_str(&s[run_start..i]);
            for _ in 0..bs_count {
                result.push('\\');
            }
            result.push_str("\\`");
            bs_count = 0;
            run_start = i + 1;
        } else {
            bs_count = 0;
        }
    }
    result.push_str(&s[run_start..]);
    Some(result.into_str())
}
