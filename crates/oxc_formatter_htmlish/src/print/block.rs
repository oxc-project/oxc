//! Angular control flow blocks: transparent, their markers print no box (`@if (a) {` … `}`).

use oxc_formatter_core::{
    FormatOptions,
    builders::{group, hard_line_break, indent, soft_line_break, space, text},
    format_args, text_width, write,
};
use oxc_htmlish_parser::ast::{AngularBlock, AngularBlockKind, NodeId};

use super::{
    HtmlishFormatter,
    children::{Between, write_children},
    format_with,
};

use crate::tree::Tree;

/// Next to a block marker: glued where the run is significant and empty (DIVERGENCES.md#angular-glued-block-markers),
/// a space before a block that continues the previous one (`} @else {`), a line break otherwise.
pub fn between_block(t: &Tree<'_>, prev: NodeId, next: NodeId) -> Between {
    let (p, n) = (&t[prev], &t[next]);
    // The run continues into a block's content past its marker, in a text next to it only:
    // a whitespace-only text at the edge of the body Angular drops too, as one outside the block,
    // so it is not in the run (DIVERGENCES.md#angular-glued-block-markers)
    let spaces = p.has_trailing_spaces
        || n.has_leading_spaces
        || (t.is_block(prev)
            && p.last_child
                .is_some_and(|last| t[last].has_trailing_spaces && t.is_text_content(last)))
        || (t.is_block(next)
            && n.first_child
                .is_some_and(|first| t[first].has_leading_spaces && t.is_text_content(first)));
    if n.leading_sensitive && !spaces {
        Between::Nothing
    } else if t.continues_block(prev, next) {
        Between::Space
    } else {
        Between::Hard
    }
}

pub fn write_block<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    block: &'a AngularBlock<'a>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let item = &t[id];
    let name = t.block_name(block);
    let default_never = block.kind == AngularBlockKind::DefaultNever;
    write!(f, ["@", text(name)]);
    if let Some(parameters) = super::angular::format_block_parameters(block, f) {
        write!(f, [space(), parameters]);
    } else if !block.parameters.is_empty() {
        // Each as written: a block whose parameters are no expressions (`@defer`'s), or one that does not format
        // (`@for`'s Angular does not read: apps/oxfmt/DIVERGENCES.md#js-in-angular-unread-code-as-written).
        // They break as formatted ones do; a line break in one does not break them, as in Prettier
        let source = t.source();
        let parameters = format_with(|f| {
            f.join_with(super::angular::SEPARATOR).entries(
                block.parameters.iter().map(|p| text(p.span.slice(source)).without_expand_parent()),
            );
        });
        // `@default never(state)`: Prettier glues the parameters to `never`
        if !default_never {
            write!(f, space());
        }
        // `soft_block_indent`, but `@placeholder`'s and `@loading`'s `)`, whose last parameter Angular reads up to it:
        // a time there rejects the whitespace before it (DIVERGENCES.md#angular-time-parameter-before-paren)
        let close =
            (!matches!(block.kind, AngularBlockKind::Placeholder | AngularBlockKind::Loading))
                .then_some(soft_line_break());
        // NOTE: Prettier sums a multi-line parameter's line widths, the core measures up to its first line break:
        // matched from column 0, the block's column being unknown here (DIVERGENCES.md#angular-multiline-as-written-width).
        // `@defer`'s `when` and `viewport({…})` options are expressions to Angular, as written to Prettier: they may format as `@if`'s do;
        // the parameters left as written next to them (`timer(500ms)`, any under `embeddedLanguageFormatting: off`) still measure this way
        let expand = block.parameters.iter().any(|p| p.span.slice(source).contains('\n')) && {
            let indent_width = f.options().indent_width();
            let width = |s: &str| {
                s.split('\n').map(|l| text_width(l, indent_width) as usize).sum::<usize>()
            };
            // As one line: `@name (a; b) {`, `@default never(a);`, `; ` being `angular::SEPARATOR` flat
            let gap = if default_never { "" } else { " " };
            let tail = if block.close.is_some() {
                " {"
            } else if default_never {
                ";"
            } else {
                ""
            };
            let flat = ["@", name, gap, "(", ")", tail]
                .into_iter()
                .chain(block.parameters.iter().map(|p| p.span.slice(source)))
                .map(width)
                .sum::<usize>()
                + "; ".len() * (block.parameters.len() - 1);
            flat > usize::from(f.options().line_width().value())
        };
        write!(
            f,
            group(&format_args!(
                "(",
                indent(&format_args!(soft_line_break(), &parameters)),
                close,
                ")"
            ))
            .should_expand(expand)
        );
    }
    if block.close.is_none() {
        // `@default never;`; a fall-through `@case (a)` has nothing more
        if default_never {
            write!(f, ";");
        }
        return;
    }
    write!(f, " {");
    if let (Some(first), Some(last)) = (item.first_child, item.last_child) {
        // The whitespace outside a marker is in the run only in a text next to it (DIVERGENCES.md#angular-glued-block-markers)
        let outside = |spaces: bool, sibling: Option<NodeId>| {
            spaces && sibling.is_some_and(|sibling| t.is_text_content(sibling))
        };
        let glued_before = t[first].glued_before() && !outside(item.has_leading_spaces, item.prev);
        let glued_after = t[last].glued_after() && !outside(item.has_trailing_spaces, item.next);
        write!(
            f,
            indent(&format_with(|f| {
                if !glued_before {
                    write!(f, hard_line_break());
                }
                write_children(t, id, false, f);
            }))
        );
        if !glued_after {
            write!(f, hard_line_break());
        }
    } else if item.leading_sensitive && !item.has_leading_spaces && !item.has_trailing_spaces {
        // The run passes the empty block: `a@if (x) { }b` renders the space with the block only
        if item.has_dangling_spaces {
            write!(f, space());
        }
    } else if item.next.is_some_and(|next| t.continues_block(id, next)) {
        // `@if (a) {⏎} @else {`, as Prettier prints a closing `}` before the next block
        write!(f, hard_line_break());
    }
    write!(f, "}");
}
