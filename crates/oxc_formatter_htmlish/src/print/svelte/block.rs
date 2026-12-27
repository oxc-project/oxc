//! Svelte's blocks: transparent, a branch's head and content (`{#if a}` … `{:else}` … `{/if}`).

use oxc_formatter_core::{
    Format,
    builders::{
        group, hard_line_break, indent, line_suffix_boundary, soft_line_break, space, text,
    },
    format_args, write,
};
use oxc_htmlish_parser::{
    Span,
    ast::{NodeId, SvelteBlock, SvelteBranch, SvelteBranchKind},
};

use super::{JsInSvelte, write_code, write_past_marker};
use crate::{
    context::HtmlishFormatContext,
    print::{
        HtmlishFormatter,
        children::{has_leading_line_break, has_trailing_line_break, write_children},
        element::content_holds_markup,
        format_with, write_child,
    },
    tree::Tree,
};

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
