//! Svelte's attributes and directives: shorthands, `{}` values, a root `<script generics>`.

use oxc_formatter_core::{builders::text, write};
use oxc_htmlish_parser::{
    Span,
    ast::{
        Attribute, AttributeKind, NodeId, Quote, SvelteAttribute, SvelteBracedKind,
        SvelteDirectiveKind,
    },
    js,
};

use super::{JsInSvelte, write_code};
use crate::{
    print::{
        HtmlishFormatter,
        quote::{quoted_piece, unescaped, write_quoted_value},
    },
    tree::Tree,
};

/// A root `<script generics>`'s value, type parameters formatted as Vue's `<script generic>` (`JsInSvelte::ScriptGenerics`),
/// written formatted (`Some(true)`) or for the caller to print as written (`Some(false)`); `None` for any other value.
pub fn write_value<'a>(
    t: &'a Tree<'a>,
    element: NodeId,
    name: &str,
    raw: &'a str,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> Option<bool> {
    (name == "generics" && t.is_svelte_root_block(element) && t.tag(element) == "script").then(
        || {
            crate::print::embed::write_attribute_value(
                t.code_language(),
                &JsInSvelte::ScriptGenerics,
                raw,
                f,
            )
        },
    )
}

/// Writes a Svelte attribute: one in braces (`{a}`, `{...a}`, `{@attach a}`), a directive, or a value with `{}`;
/// `false` for another, which prints as HTML's (a component's prop too).
pub fn write_attribute<'a>(
    t: &'a Tree<'a>,
    element: NodeId,
    attribute: &'a Attribute<'a>,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> bool {
    let source = t.source();
    let allow_shorthand = f.options().svelte_allow_shorthand != Some(false);
    let name = attribute.name.slice(source);
    match &attribute.kind {
        // `{a}` written as `a={a}` where shorthands are not allowed
        AttributeKind::SvelteBraced(braced)
            if braced.kind == SvelteBracedKind::Shorthand && !allow_shorthand =>
        {
            let code = braced.code.slice(source);
            write!(f, [text(code), "={", text(code), "}"]);
        }
        AttributeKind::SvelteBraced(braced) => {
            let head = match braced.kind {
                SvelteBracedKind::Shorthand => "{",
                SvelteBracedKind::Spread => "{...",
                SvelteBracedKind::Attach => "{@attach ",
            };
            write!(f, head);
            // A shorthand's identifier is the attribute's name
            if braced.kind == SvelteBracedKind::Shorthand {
                write!(f, text(braced.code.slice(source)));
            } else {
                write_code(t, braced.code, JsInSvelte::Attribute { tailwind_classes: false }, f);
            }
            write!(f, "}");
        }
        AttributeKind::Svelte(svelte) => match (attribute.value, &svelte.expressions[..]) {
            // `bind:a` / `class:a` / `style:a` written as `bind:a={a}` where shorthands are not allowed
            (None, _)
                if !allow_shorthand
                    && let Some(directive) = &svelte.directive
                    && matches!(
                        directive.kind,
                        SvelteDirectiveKind::Bind
                            | SvelteDirectiveKind::Class
                            | SvelteDirectiveKind::Style
                    )
                    && is_identifier(directive.name.slice(source)) =>
            {
                write!(f, [text(name), "={", text(directive.name.slice(source)), "}"]);
            }
            (None, _) => write!(f, text(name)),
            // The shorthand, its code the identifier its name is (`a={a}`, `a="{a}"`, `bind:a={a}`, `let:a={a}` always)
            (Some(value), [expression])
                if (value.quote == Quote::Brace || expression.span == value.span)
                    && shorthand(svelte, name, expression.code.slice(source), source)
                    && (allow_shorthand
                        || svelte
                            .directive
                            .as_ref()
                            .is_some_and(|d| d.kind == SvelteDirectiveKind::Let)) =>
            {
                if svelte.directive.is_some() {
                    write!(f, text(name));
                } else {
                    write!(f, ["{", text(name), "}"]);
                }
            }
            // `a={b}`
            // `a={b}`, and `a="{b}"`, which Svelte 5 reads alike (and 6 will read as a string): but an element's `class`,
            // which only unquoted goes through `clsx` (its `needs_clsx`)
            (Some(value), [expression])
                if value.quote == Quote::Brace
                    || (expression.span == value.span
                        && (t.element_kind(element).renders_component() || name != "class")) =>
            {
                write!(f, [text(name), "={"]);
                let binding =
                    svelte.directive.as_ref().is_some_and(|d| d.kind == SvelteDirectiveKind::Bind);
                let part = if binding {
                    JsInSvelte::Binding
                } else {
                    let tailwind_classes =
                        t.tailwind().is_some_and(|tailwind| tailwind.binds(name));
                    JsInSvelte::Attribute { tailwind_classes }
                };
                write_code(t, expression.code, part, f);
                write!(f, "}");
            }
            // A directive's text only (`style:color="red"`), quoted as an HTML value
            (Some(value), []) => {
                write!(f, [text(name), "="]);
                write_quoted_value(unescaped(value.span.slice(source), f), None, f);
            }
            // Text and `{}` together, in `"` (DIVERGENCES.md#svelte-attribute-quotes):
            // the text as written but a `"` in it as `&quot;`, which Svelte reads back,
            // each `{}`'s code formatted, which Svelte reads unescaped, its strings taking `'` (`"a&quot;b {c ? 'x' : 'y'}"`)
            (Some(value), expressions) => {
                write!(f, [text(attribute.name.slice(source)), "=\""]);
                let mut at = value.span.start;
                for expression in expressions {
                    let piece = Span::new(at, expression.span.start).slice(source);
                    write!(f, [text(quoted_piece(piece, f)), "{"]);
                    write_code(t, expression.code, JsInSvelte::ValueInterpolation, f);
                    write!(f, "}");
                    at = expression.span.end;
                }
                let piece = Span::new(at, value.span.end).slice(source);
                write!(f, [text(quoted_piece(piece, f)), "\""]);
            }
        },
        _ => return false,
    }
    true
}

/// `a={a}` has a shorthand (`{a}`, `bind:a`, `class:a`, `let:a`): its code is the identifier its name is,
/// in parens too (`a={(a)}`), which JS drops, so that a second format finds nothing new to shorten;
/// not for another directive, a name no identifier can be (`class:a-b`, `class:if`), and code holding a comment.
fn shorthand(svelte: &SvelteAttribute<'_>, name: &str, mut code: &str, source: &str) -> bool {
    while let Some(inner) = code.strip_prefix('(').and_then(|c| c.strip_suffix(')')) {
        code = inner.trim();
    }
    match &svelte.directive {
        // `{a}`'s name Svelte reads as a binding, which it rejects `arguments` and `eval` as too (its `is_reserved`); a directive's it does not
        None => is_identifier(name) && !matches!(name, "arguments" | "eval") && code == name,
        Some(directive)
            if matches!(
                directive.kind,
                SvelteDirectiveKind::Bind
                    | SvelteDirectiveKind::Class
                    | SvelteDirectiveKind::Let
                    | SvelteDirectiveKind::Style
            ) && directive.modifiers.is_empty() =>
        {
            let target = directive.name.slice(source);
            is_identifier(target) && code == target
        }
        _ => false,
    }
}

/// `name` is an ASCII JS identifier that is no reserved word, which a variable can be named:
/// ASCII only, as an attribute's name is, where Svelte reads others too (`{é}`).
fn is_identifier(name: &str) -> bool {
    js::is_ascii_identifier(name) && !js::is_reserved_word(name)
}
