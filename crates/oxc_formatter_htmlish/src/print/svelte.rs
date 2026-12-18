//! Svelte's own syntax: tags (`{a}`, `{@html a}`, `{@const a = b}`) and blocks (`{#if a}` … `{/if}`).
//!
//! A block and its branches are transparent, as Angular's blocks are: their tags print no box,
//! each branch's content indented under its opening tag, the block's closing tag after the last.
//! The code goes to JS ([`JsInSvelte`]), the component's own language: it formats under `embeddedLanguageFormatting: off` too,
//! and code JS cannot parse fails the format (htmlish's AGENTS.md "Embedded languages", rule 2), as Svelte's compiler fails.

use oxc_formatter_core::{
    Format,
    builders::{
        empty_line, group, hard_line_break, indent, line_suffix_boundary, soft_block_indent,
        soft_line_break, soft_line_indent_or_space, space, text,
    },
    format_args, write,
};
use oxc_htmlish_parser::{
    Span,
    ast::{
        Attribute, AttributeKind, NodeId, Quote, SvelteAttribute, SvelteBlock, SvelteBracedKind,
        SvelteBranch, SvelteBranchKind, SvelteDirectiveKind, SvelteTag, SvelteTagKind,
    },
    js,
};

use super::{
    HtmlishFormatter,
    attribute::{quoted_piece, unescaped, write_quoted_value},
    children::{
        Between, force_next_empty_line, has_leading_line_break, has_trailing_line_break,
        write_between, write_children,
    },
    closing_tag_suffix,
    element::content_holds_markup,
    embed::{dispatch_js, source_run},
    format_ir, format_with, opening_tag_prefix, write_child, write_closing_tag_end,
    write_opening_tag_start,
};
use crate::{context::HtmlishFormatContext, options::SvelteSection, tree::Tree};

/// Parent→child context for a piece of a Svelte component's code, dispatched as TS or JS (`SvelteRoot::typescript`).
///
/// The host translates it into JS's `JsRoot` and `JsEmbeddedIn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsInSvelte {
    /// A tag's expression among the children (`{a}`, `{@html a}`, `{@render a()}`), laid out as a JSX child container's;
    /// `after_brace`: right after the `{` (`{a}`), where Svelte reads a `/` as a block's closing tag's (`{/if}`).
    Child { after_brace: bool },
    /// A [`Self::Child`] its element hugs (`<b>{a}</b>`; `Tree::hugged_child`): laid out bare, the host breaking it at its delimiters first;
    /// `after_brace` as [`Self::Child`]'s.
    HuggedChild { after_brace: bool },
    /// An attribute's (`a={b}`, `{...a}`, `{@attach a}`), laid out as a JSX attribute container's;
    /// `quoted`: in a `"`-quoted value with text (`a="x {b}"`).
    Attribute { quoted: bool },
    /// A `bind:` directive's value, as [`Self::Attribute`]'s, but a sequence: Svelte reads its values, a getter and a setter (`bind:value={get, set}`).
    Binding,
    /// A block's head's (`{#if a}`, `{#each xs …}`'s, a key): bare, in the head's group, which breaks at its delimiters (`write_head`).
    Head,
    /// `{@debug}`'s identifiers: in a group, a sequence in no parens (`{@debug a, b}`), whose identifiers Svelte reads.
    Debug,
    /// A declaration tag's (`{let a = 1}`), without its `;`, and `{@const}`'s (`const a = b`).
    Declaration,
    /// A pattern, its type annotation too: `{#each xs as x}`'s, `{:then v}`'s.
    Pattern,
    /// A snippet's parameters with their parentheses, as a function's.
    Parameters,
    /// A snippet's type parameters, inside the angle brackets the host prints.
    TypeParameters,
    /// A root `<script generics="…">`'s value, type parameters as Vue's `<script generic>` (`vue::Value`), in a `"`-quoted value.
    ScriptGenerics,
}

/// Writes `span`'s code, laid out by JS as `part`, as written with no dispatcher.
/// Code as written keeps a line break written after it, which may end a line comment (`{a // c⏎}`).
fn write_code<'a>(t: &'a Tree<'a>, span: Span, part: JsInSvelte, f: &mut HtmlishFormatter<'_, 'a>) {
    let source = t.source();
    let code = span.slice(source);
    match dispatch_js(t.code_language(), code, Some(&part), None, &[source_run(0, span)], f) {
        // Laid out in the caller's group, which breaks at the delimiters, its line comment ending after it
        // (`write_tag`, `write_head`, a snippet's type parameters, which break with their brackets)
        Ok(Some(ir))
            if matches!(
                part,
                JsInSvelte::HuggedChild { .. } | JsInSvelte::Head | JsInSvelte::TypeParameters
            ) =>
        {
            write!(f, format_ir(ir));
        }
        // A line comment it defers to the end of its line ends before the `}`
        Ok(Some(ir)) => write!(f, [group(&format_ir(ir)), line_suffix_boundary()]),
        // A declaration's `;`, which the tag ends without
        Ok(None) if part == JsInSvelte::Declaration => {
            write!(f, text(code.strip_suffix(';').unwrap_or(code).trim_end()));
        }
        Ok(None) => {
            write!(f, text(code));
            if source[span.end as usize..].trim_start_matches([' ', '\t']).starts_with(['\n', '\r'])
            {
                write!(f, hard_line_break());
            }
        }
        // The format fails; the code as written keeps the IR around it whole (a block head's indent holds something)
        Err(err) => {
            f.context_mut().set_syntax_error(err);
            write!(f, text(code));
        }
    }
}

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
            super::embed::write_attribute_value(
                t.code_language(),
                &JsInSvelte::ScriptGenerics,
                raw,
                f,
            )
        },
    )
}

/// The opening marker of a tag that renders where it is, which text glued before it may print (`tag.rs`).
pub fn tag_opening(kind: SvelteTagKind) -> &'static str {
    match kind {
        SvelteTagKind::Html => "{@html ",
        SvelteTagKind::Render => "{@render ",
        _ => "{",
    }
}

pub fn write_tag<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    tag: &SvelteTag,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let source = t.source();
    let code = tag.code.slice(source);
    match tag.kind {
        SvelteTagKind::Expression | SvelteTagKind::Html | SvelteTagKind::Render => {
            let after_brace = tag.kind == SvelteTagKind::Expression;
            if t.is_hugged(id) {
                // A hug breaks at its delimiters first, as every dialect's (`{⏎  a⏎}`, `{@html⏎  a⏎}`, the marker's space the line break);
                // its marker is its own, as it has no sibling before it to borrow it
                let body = format_with(|f| {
                    write_code(t, tag.code, JsInSvelte::HuggedChild { after_brace }, f);
                });
                write!(f, [opening_tag_prefix(t, id), text(tag_opening(tag.kind).trim_end())]);
                if after_brace {
                    write!(f, group(&soft_block_indent(&body)));
                } else {
                    write_past_marker(&body, f);
                }
                write!(f, line_suffix_boundary());
            } else {
                write_opening_tag_start(t, id, f);
                write_code(t, tag.code, JsInSvelte::Child { after_brace }, f);
            }
            write_closing_tag_end(t, id, f);
        }
        // Rendering nothing, each prints whole: a declaration without its `;`,
        // `{@const}`'s `const pattern = value` after the `@`, the declaration Svelte reads, laid out as one
        SvelteTagKind::Const { .. } | SvelteTagKind::Declaration => {
            let open = if tag.kind == SvelteTagKind::Declaration { "{" } else { "{@" };
            write!(f, [opening_tag_prefix(t, id), open]);
            write_code(t, tag.code, JsInSvelte::Declaration, f);
            write!(f, ["}", closing_tag_suffix(t, id)]);
        }
        SvelteTagKind::Debug => {
            write!(f, [opening_tag_prefix(t, id), "{@debug"]);
            if !code.is_empty() {
                write!(f, space());
                write_code(t, tag.code, JsInSvelte::Debug, f);
            }
            write!(f, ["}", closing_tag_suffix(t, id)]);
        }
    }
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
                write_code(t, braced.code, JsInSvelte::Attribute { quoted: false }, f);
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
                    JsInSvelte::Attribute { quoted: false }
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
                    write_code(t, expression.code, JsInSvelte::Attribute { quoted: true }, f);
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

/// A block: its branches, then its closing tag, its content laid out as an element's children (DIVERGENCES.md#svelte-block-content-as-children):
/// on one line where the block fits, else broken all at once, and always where a content holds markup or a line break is written at an edge.
pub fn write_block<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    block: SvelteBlock,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let content = format_with(|f| {
        for branch in t.children(id) {
            write_child(t, branch, f);
            // The line at the content's end, before the next branch's marker or the closing tag
            if let Some(last) = t[branch].last_child {
                write_edge(t, last, false, f);
            }
        }
        write!(f, ["{/", block.kind.name(), "}"]);
    });
    let force_break = t.children(id).any(|branch| content_holds_markup(t, branch));
    write!(f, group(&content).should_expand(force_break));
}

/// The line at a branch's content edge, before its first node `id` (`leading`) or after its last:
/// none where it is glued, a line break where the whitespace there renders or one is written there,
/// else one that stays flat where the block fits.
fn write_edge(t: &Tree<'_>, id: NodeId, leading: bool, f: &mut HtmlishFormatter<'_, '_>) {
    let item = &t[id];
    let (glued, sensitive, line_break) = if leading {
        (item.glued_before(), item.leading_sensitive, has_leading_line_break(t, id))
    } else {
        (item.glued_after(), item.trailing_sensitive, has_trailing_line_break(t, id))
    };
    if glued {
    } else if sensitive || line_break {
        write!(f, hard_line_break());
    } else {
        write!(f, soft_line_break());
    }
}

/// A branch: its opening tag, and its content indented under it.
pub fn write_branch<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    branch: &'a SvelteBranch,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let source = t.source();
    let e = |span: Span| format_with(move |f| write_code(t, span, JsInSvelte::Head, f));
    let p = |span: Span| format_with(move |f| write_code(t, span, JsInSvelte::Pattern, f));
    match branch.kind {
        SvelteBranchKind::If { test } => write_head(f, "{#if", &e(test)),
        SvelteBranchKind::ElseIf { test } => write_head(f, "{:else if", &e(test)),
        #[expect(clippy::literal_string_with_formatting_args, reason = "Svelte's `{:else}`")]
        SvelteBranchKind::Else => write!(f, "{:else}"),
        SvelteBranchKind::Each(each) => {
            // A line comment in a part ends before what follows it, which it would otherwise comment out (`xs // c⏎ as x`), as in `{#await}`
            let content = format_with(|f| {
                write!(f, [e(each.expression), line_suffix_boundary()]);
                if let Some(pattern) = each.pattern {
                    write!(f, [" as ", p(pattern)]);
                }
                if let Some(index) = each.index {
                    write!(f, [", ", text(index.slice(source))]);
                }
                if let Some(key) = each.key {
                    write!(f, [" (", e(key), line_suffix_boundary(), ")"]);
                }
            });
            write_head(f, "{#each", &content);
        }
        SvelteBranchKind::Await { expression, branch } => {
            let content = format_with(|f| {
                write!(f, [e(expression), line_suffix_boundary()]);
                if let Some(branch) = branch {
                    write!(f, if branch.catch { " catch" } else { " then" });
                    if let Some(pattern) = branch.pattern {
                        write!(f, [space(), p(pattern)]);
                    }
                }
            });
            write_head(f, "{#await", &content);
        }
        SvelteBranchKind::Then { pattern } | SvelteBranchKind::Catch { pattern } => {
            let open = if matches!(branch.kind, SvelteBranchKind::Then { .. }) {
                "{:then"
            } else {
                "{:catch"
            };
            if let Some(pattern) = pattern {
                write_head(f, open, &p(pattern));
            } else {
                write!(f, [text(open), "}"]);
            }
        }
        SvelteBranchKind::Key { expression } => write_head(f, "{#key", &e(expression)),
        SvelteBranchKind::Snippet { name, type_parameters, parameters } => {
            write!(f, ["{#snippet ", text(name.slice(source))]);
            if let Some(type_parameters) = type_parameters {
                // They break inside the brackets with them, JS indenting them (`JsRoot::TypeParameters`)
                let code =
                    format_with(|f| write_code(t, type_parameters, JsInSvelte::TypeParameters, f));
                write!(f, group(&format_args!("<", code, line_suffix_boundary(), ">")));
            }
            // With their parens, which JS prints as a function's; the parser read both, whitespace at most between them and the code
            #[expect(clippy::cast_possible_truncation, reason = "the source's offsets are `u32`")]
            let parens = Span::new(
                source[..parameters.start as usize]
                    .rfind('(')
                    .map_or(parameters.start, |i| i as u32),
                source[parameters.end as usize..]
                    .find(')')
                    .map_or(parameters.end, |i| parameters.end + i as u32 + 1),
            );
            write_code(t, parens, JsInSvelte::Parameters, f);
            write!(f, "}");
        }
    }
    let item = &t[id];
    if let Some(first) = item.first_child {
        write!(
            f,
            indent(&format_with(|f| {
                write_edge(t, first, true, f);
                write_children(t, id, false, f);
            }))
        );
    } else if item.leading_sensitive && item.has_dangling_spaces {
        // `{#if a} {/if}` renders the space with the block only
        write!(f, space());
    }
}

/// Writes a block's head, `open` then `content` then its `}`: it breaks at its delimiters first, as a hug does,
/// the content on lines of its own (`{#if⏎  a &&⏎  b⏎}`), so the `}` parts it from the branch's content
/// (apps/oxfmt/DIVERGENCES.md#svelte-block-head-breaks).
fn write_head<'a>(
    f: &mut HtmlishFormatter<'_, 'a>,
    open: &'static str,
    content: &dyn Format<'a, HtmlishFormatContext<'a>>,
) {
    write!(f, text(open));
    write_past_marker(content, f);
    write!(f, [line_suffix_boundary(), "}"]);
}

/// Writes code after a marker whose space it breaks first (`{#if⏎  a⏎}`, `{@html⏎  a⏎}`), the line break before the `}` too.
fn write_past_marker<'a>(
    content: &dyn Format<'a, HtmlishFormatContext<'a>>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    write!(f, group(&format_args!(soft_line_indent_or_space(&content), soft_line_break())));
}

/// `a={a}` has a shorthand (`{a}`, `bind:a`, `class:a`, `let:a`): its code is the identifier its name is;
/// not for another directive, a name no identifier can be (`class:a-b`, `class:if`), and code holding a comment.
fn shorthand(svelte: &SvelteAttribute<'_>, name: &str, code: &str, source: &str) -> bool {
    match &svelte.directive {
        None => is_identifier(name) && code == name,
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

/// Writes a Svelte component's root sections in `order`, a blank line between them:
/// each part (`Tree::svelte_parts`) with the comments it moves with, each keeping a blank line after it
/// (but before `<svelte:options>`), and one after those the markup ended in;
/// the markup left as one flow, read as such (`tree/build/svelte.rs`).
pub fn write_root_sorted<'a>(
    t: &'a Tree<'a>,
    order: [SvelteSection; 4],
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let mut first = true;
    let mut separate = |f: &mut HtmlishFormatter<'_, 'a>| {
        if !std::mem::take(&mut first) {
            write!(f, empty_line());
        }
    };
    for section in order {
        if section == SvelteSection::Markup {
            if t[NodeId::DOCUMENT].first_child.is_some() {
                separate(f);
                write_children(t, NodeId::DOCUMENT, false, f);
            }
            continue;
        }
        for part in t.svelte_parts().iter().filter(|part| part.section == section) {
            separate(f);
            let (&last, comments) = part.nodes.split_last().expect("a part ends in its element");
            for (k, &comment) in comments.iter().enumerate() {
                write_child(t, comment, f);
                let blank = section != SvelteSection::Options
                    && (k + 1 == part.moved || force_next_empty_line(t, comment));
                write_between(Between::Hard, blank, f);
            }
            write_child(t, last, f);
        }
    }
}
