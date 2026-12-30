//! Svelte's own syntax: tags (`{a}`, `{@html a}`, `{@const a = b}`) and blocks (`{#if a}` … `{/if}`).
//!
//! A block and its branches are transparent, as Angular's blocks are: their tags print no box,
//! each branch's content indented under its opening tag, the block's closing tag after the last.
//! The code goes to JS ([`JsInSvelte`]), the component's own language: it formats under `embeddedLanguageFormatting: off` too,
//! and code JS cannot parse fails the format (htmlish's AGENTS.md "Embedded languages", rule 2), as Svelte's compiler fails.

use oxc_formatter_core::{
    Format,
    builders::{
        empty_line, group, hard_line_break, line_suffix_boundary, soft_block_indent,
        soft_line_break, soft_line_indent_or_space, space, text,
    },
    format_args, write,
};
use oxc_htmlish_parser::{
    Span,
    ast::{NodeId, SvelteTag, SvelteTagKind},
};

use super::{
    HtmlishFormatter,
    children::{Between, force_next_empty_line, write_between, write_children},
    embed::{dispatch_js, source_run},
    format_ir, format_with, opening_tag_prefix, write_child, write_closing_tag_end,
    write_opening_tag_start,
};
use crate::{context::HtmlishFormatContext, options::SvelteSection, tree::Tree};

mod attribute;
mod block;

pub use attribute::{write_attribute, write_value};
pub use block::{write_block, write_branch};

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
    /// `tailwind_classes`: its strings are Tailwind classes (`TailwindAttributes::binds`).
    Attribute { tailwind_classes: bool },
    /// A `{}`'s in a `"`-quoted value (`a="x {b}"`), its strings no Tailwind classes (apps/oxfmt/DIVERGENCES.md#tailwind-interpolated-value-as-written).
    ValueInterpolation,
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

/// The opening marker of a tag, which text glued before it may print (`tag.rs`).
pub fn tag_opening(kind: SvelteTagKind) -> &'static str {
    match kind {
        SvelteTagKind::Html => "{@html ",
        SvelteTagKind::Render => "{@render ",
        SvelteTagKind::Const { .. } => "{@",
        SvelteTagKind::Debug => "{@debug",
        SvelteTagKind::Expression | SvelteTagKind::Declaration => "{",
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
        // Rendering nothing, each prints whole but its markers, which a node glued to it may print as any tag's:
        // a declaration without its `;`, `{@const}`'s `const pattern = value` after the `@`, the declaration Svelte reads, laid out as one
        SvelteTagKind::Const { .. } | SvelteTagKind::Declaration => {
            write_opening_tag_start(t, id, f);
            write_code(t, tag.code, JsInSvelte::Declaration, f);
            write_closing_tag_end(t, id, f);
        }
        SvelteTagKind::Debug => {
            write_opening_tag_start(t, id, f);
            if !code.is_empty() {
                write!(f, space());
                write_code(t, tag.code, JsInSvelte::Debug, f);
            }
            write_closing_tag_end(t, id, f);
        }
    }
}

/// Writes code after a marker whose space it breaks first (`{#if⏎  a⏎}`, `{@html⏎  a⏎}`), the line break before the `}` too.
fn write_past_marker<'a>(
    content: &dyn Format<'a, HtmlishFormatContext<'a>>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    write!(f, group(&format_args!(soft_line_indent_or_space(&content), soft_line_break())));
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
