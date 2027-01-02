use unicode_width::UnicodeWidthStr;

use oxc_ast::ast::*;
use oxc_span::GetSpan;
use oxc_syntax::identifier::is_identifier_name_patched;

use crate::{
    Format,
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    formatter::{ClassContext, JsFormatContext, JsFormatter, JsFormatterExt as _},
    utils::{
        expression::{left_edge_leaf_start, write_computed_key},
        format_node_without_trailing_comments::FormatNodeWithoutTrailingComments,
        statement_body::{FormatBeforeOpener, write_comments_before_opener},
        string::{FormatLiteralStringToken, StringLiteralParentKind},
        tailwindcss::{
            class_context_for_class_list, tailwind_single_class_key, write_class_string_literal,
        },
    },
    write,
};

/// Writes the key of a property or a method, a method's with its `?`.
pub fn format_property_key<'a>(
    key: &AstNode<'_, 'a, PropertyKey<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    let (optional, type_parameters, params) = match key.parent() {
        AstNodes::MethodDefinition(method) => {
            (method.optional, &method.value.type_parameters, &method.value.params)
        }
        AstNodes::ObjectMethodProperty(method) => {
            (false, &method.value.type_parameters, &method.value.params)
        }
        AstNodes::TSMethodSignature(method) => {
            (method.optional, &method.type_parameters, &method.params)
        }
        _ => return write_property_key(key, key, f),
    };
    // The common case, no comment up to the `(`
    if !f.comments().has_comment_before(params.span.start) {
        write_property_key(key, key, f);
        if optional {
            write!(f, "?");
        }
        return;
    }
    if key.is_computed() {
        write_property_key(key, &FormatBeforeOpener(key, b']'), f);
    } else {
        write_property_key(key, &FormatNodeWithoutTrailingComments(key), f);
    }
    let key_end = key.span().end;
    // The comments before the `<` or `(` stay there, as a call's
    let opener = if type_parameters.is_some() { b'<' } else { b'(' };
    if optional {
        let comments = f.context().comments().comments_before_character(key_end, b'?');
        write_comments_before_opener(key_end, b'?', f);
        write!(f, "?");
        // A suppression there is for the list too
        let opener_start = f.comments().position_after_character(key_end, opener) - 1;
        f.context_mut().comments_mut().carry_suppression(comments, opener_start);
    }
    write_comments_before_opener(key_end, opener, f);
}

/// The end of `key`, past the `]` of a computed one, which its span leaves out.
pub fn property_key_end(key: &PropertyKey<'_>, f: &JsFormatter<'_, '_>) -> u32 {
    let end = key.span().end;
    if key.is_computed() { f.comments().position_after_character(end, b']') } else { end }
}

/// `name` is `key` as written when it is no string.
fn write_property_key<'a>(
    key: &AstNode<'_, 'a, PropertyKey<'a>>,
    name: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    if key.is_computed() {
        write_computed_key(
            |f| left_edge_leaf_start(&key.as_kind().as_ast_nodes(), f),
            key.span().end,
            key.parent().span().end,
            name,
            f,
        );
        return;
    }

    if let AstNodeKind::StringLiteral(string) = &key.as_kind() {
        let text = match string_key_text(string, f) {
            Ok(text) => text,
            Err(ctx) => {
                write_class_string_literal(string, ctx, f);
                return;
            }
        };

        let preserve_quotes = match key.parent() {
            // For TypeScript class property declarations, quotes should always be preserved.
            // https://github.com/prettier/prettier/issues/4516
            AstNodes::PropertyDefinition(_) => f.context().source_type().is_typescript(),
            AstNodes::TSMethodSignature(method) => is_quoted_new_method_signature(method),
            _ => false,
        };
        let kind = if preserve_quotes {
            StringLiteralParentKind::Expression
        } else {
            StringLiteralParentKind::Member
        };

        string.format_leading_comments(f);
        FormatLiteralStringToken::new(text, /* jsx */ false, kind).fmt(f);
    } else {
        write!(f, name);
    }
}

pub fn write_member_name<'a>(
    key: &AstNode<'_, 'a, PropertyKey<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) -> usize {
    if let AstNodeKind::StringLiteral(string) = &key.as_kind() {
        string.format_leading_comments(f);
        let width = match string_key_text(string, f) {
            Ok(text) => {
                let format =
                    FormatLiteralStringToken::new(text, false, StringLiteralParentKind::Member)
                        .clean_text(f);
                write!(f, format);
                format.width()
            }
            Err(ctx) => write_class_string_literal(string, ctx, f),
        };
        string.format_trailing_comments(f);
        width
    } else {
        write!(f, key);

        f.source_text().text_for(key).width()
    }
}

/// Returns the text a string key is printed from as a plain key, quotes included,
/// or the class context to sort it in.
/// - A key printed as a single class is a plain key with it (see [`tailwind_single_class_key`])
fn string_key_text<'a>(
    string: &StringLiteral<'_>,
    f: &JsFormatter<'_, 'a>,
) -> Result<&'a str, ClassContext> {
    let text = f.source_text().text_for(string);
    // A key is never a class position for wrapping (see `narrow_class_context`), only sorting applies
    let Some(ctx) = class_context_for_class_list(string, f)
        .map(ClassContext::without_wrap)
        .filter(|ctx| ctx.is_active())
    else {
        return Ok(text);
    };
    let class = tailwind_single_class_key(string, ctx, f).ok_or(ctx)?;
    let quote = &text[..1];
    Ok(f.allocator().alloc_concat_strs_array([quote, class, quote]))
}

/// Determine if this is a method signature named `"new"` via a quoted key, which must keep its quotes.
/// Unquoting `new(...)` in an interface or type literal would turn it into a construct signature.
/// Optional (`new?()`) and getter/setter forms would stay a member named `new` even unquoted,
/// but Prettier keeps the quotes for every method-signature form; only the property form is unquoted.
pub fn is_quoted_new_method_signature(method: &TSMethodSignature<'_>) -> bool {
    // Trimmed, since Tailwind sorting can print `" new "` as `"new"`
    matches!(&method.key, PropertyKey::StaticStringLiteral(string)
        if string.value.as_str().is_some_and(|value| value.trim() == "new"))
}

/// Determine if the string literal key should preserve its quotes,
/// i.e. its content cannot be written as a plain identifier.
pub fn should_preserve_string_quote(string: &StringLiteral<'_>, f: &JsFormatter<'_, '_>) -> bool {
    let quote_less_content = f.source_text().text_for(&string.span.shrink(1));
    !is_identifier_name_patched(quote_less_content)
}

/// Determine if the property key string literal should preserve its quotes,
/// checked on the text it's printed from (see [`string_key_text`]).
/// Computed keys are ignored.
pub fn should_preserve_quote(key: &PropertyKey<'_>, f: &JsFormatter<'_, '_>) -> bool {
    // Sorted as Tailwind classes (`Err`) keeps the quotes
    matches!(&key, PropertyKey::StaticStringLiteral(string)
        if !string_key_text(string, f)
            .is_ok_and(|text| is_identifier_name_patched(&text[1..text.len() - 1])))
}

/// Determine if the enum member name string literal should preserve its quotes.
/// Enum member names behave like object property keys for `quoteProps`.
pub fn should_preserve_quote_for_enum_member(
    id: &TSEnumMemberName<'_>,
    f: &JsFormatter<'_, '_>,
) -> bool {
    matches!(id, TSEnumMemberName::String(string) | TSEnumMemberName::ComputedString(string)
        if should_preserve_string_quote(string, f))
}
