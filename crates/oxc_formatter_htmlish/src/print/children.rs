//! What separates siblings, and the line break facts it reads from the source.

use oxc_formatter_core::{
    Format, GroupId,
    builders::{
        empty_line, group, hard_line_break, if_group_breaks, if_group_fits_on_line,
        soft_line_break, soft_line_break_or_space, space,
    },
    format_args, write,
};
use oxc_htmlish_parser::ast::{NodeId, NodeKind};

use super::{
    HtmlishFormatter, format_with, tag::closing_end_borrowed, tag::closing_start_borrowed,
    write_child,
};
use crate::{context::HtmlishFormatContext, tree::Tree};

/// What separates two siblings.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Between {
    Nothing,
    Soft,
    Line,
    /// A space that never breaks (the compiler layer keeps a same-line gap).
    Space,
    Hard,
}

impl<'a> Format<'a, HtmlishFormatContext<'a>> for Between {
    fn fmt(&self, f: &mut HtmlishFormatter<'_, 'a>) {
        match self {
            Self::Nothing => {}
            Self::Soft => write!(f, soft_line_break()),
            Self::Line => write!(f, soft_line_break_or_space()),
            Self::Space => write!(f, space()),
            Self::Hard => write!(f, hard_line_break()),
        }
    }
}

fn between(t: &Tree<'_>, prev: NodeId, next: NodeId) -> Between {
    if t.is_block(prev) || t.is_block(next) {
        return between_block(t, prev, next);
    }
    let (p, n) = (&t[prev], &t[next]);
    if p.text_like && n.text_like {
        return if p.glued_after() {
            Between::Nothing
        } else if prefer_hard_line_as_leading(t, next) {
            Between::Hard
        } else if p.trailing_sensitive {
            Between::Line
        } else {
            // Where whitespace is insignificant, a CDATA section glues to the texts around it
            // (`a <![CDATA[x]]> b` -> `a<![CDATA[x]]>b`), where an inline element breaks apart, as Prettier prints it.
            // Laying it out as an element would take it out of `text_like`, which every mode relies on.
            Between::Soft
        };
    }

    if (p.borrows.next_opening_start
        && (
            // 123<a
            //      ~
            //   ><b>
            n.first_child.is_some()
            // `{{ }}`, which holds its expression as an element holds its children
            || t.is_interpolation(next)
            // 123{n, plural, …}: printed as written, nothing breaks in it, even with no case (`{a, select,}`)
            || t.is_icu(next)
            // 123<!--
            //        ~
            // -->
            || n.self_closing
            // 123<span
            //         ~
            //   attr
            || t.element(next).is_some_and(|el| !el.attributes.is_empty())))
        // <img
        //   src="long"
        //             ~
        // />123
        || (t.element(prev).is_some() && p.self_closing && n.borrows.prev_closing_end)
        // A suppressed node prints as written: its end tag whole (`</a>.`),
        // and its start tag, which lends no `<tag` to text glued before it (`x<!-- prettier-ignore --><A>`)
        || (p.suppressed && n.borrows.prev_closing_end)
        || (p.text_like && n.suppressed && n.glued_before())
    {
        return Between::Nothing;
    }

    // A line break between glued siblings goes in a borrowed marker (`</b\n>x`), and an ICU or Astro expression lends no `}`
    // (an ICU's `{`, lent to text glued before it, is kept glued above), nor a node lending no marker (`</>`, `@let`) any:
    // it stays glued to them. After a doctype, which lends none either, a line break is free
    if n.glued_before()
        && !n.borrows.prev_closing_end
        && (t.lends_no_closing_end(prev)
            || t.lends_no_marker(prev)
            || t.is_icu(next)
            || t.lends_no_marker(next))
    {
        return Between::Nothing;
    }

    // <div>{{ x }}<!-- comment --></div>
    //             ~
    if matches!(t.kind(next), NodeKind::Comment(_)) && n.glued_before() {
        return Between::Soft;
    }

    // Past a hidden element, insensitive whitespace between two non-blocks is free to stay on the line,
    // as written (DIVERGENCES.md#script-display-none): `<p>x<meta /></p>`, `<link /> <link />`
    if !n.leading_sensitive
        && (t.is_transparent(prev) || t.is_transparent(next))
        && p.display.sides_sensitive()
        && n.display.sides_sensitive()
        && !prefer_hard_line_as_leading(t, next)
    {
        return if n.has_leading_spaces { Between::Line } else { Between::Soft };
    }

    if !n.leading_sensitive
        || prefer_hard_line_as_leading(t, next)
        // Want to write us a letter? Use our<a
        //   ><b><a>mailing address</a></b></a
        //                                    ~
        // >.
        || (n.borrows.prev_closing_end
            && p.last_child.is_some_and(|last| {
                t[last].borrows.parent_closing_start && closing_start_borrowed(t, last)
            }))
    {
        return Between::Hard;
    }

    if !n.has_leading_spaces {
        return Between::Soft;
    }
    // The compiler layer: between two elements, whitespace that renders keeps its kind
    // (DIVERGENCES.md#vue-element-gap-kind).
    if t.rules().keeps_element_gap_kind && t.element(prev).is_some() && t.element(next).is_some() {
        return if has_trailing_line_break(t, prev) { Between::Hard } else { Between::Space };
    }
    Between::Line
}

pub fn write_children<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    force_break: bool,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    write_siblings(t, t.children(id), force_break, f);
}

/// Writes `children`, siblings in order, as [`write_children`] writes them all
/// (the document's past Astro's frontmatter).
pub fn write_siblings<'a>(
    t: &'a Tree<'a>,
    children: impl Iterator<Item = NodeId>,
    force_break: bool,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    if force_break {
        // The group of a hug lending its `>` to the next child (`write_hug_body`)
        let mut prev_hug: Option<GroupId> = None;
        let mut prev = None;
        for child in children {
            let after_hug = prev_hug.take();
            if let Some(prev) = prev.replace(child)
                && after_hug.is_none()
            {
                write_between(between(t, prev, child), force_next_empty_line(t, prev), f);
            }
            let hug = lent_hug(t, child, f);
            let node = format_with(|f| {
                if let Some(hug) = hug {
                    write_hug_body(t, child, hug, f);
                } else if t.is_interpolation(child) {
                    // Its own group, or the parent's breaks put `{{ }}`'s expression on its own line
                    // (`apps/oxfmt/DIVERGENCES.md#interpolation-in-broken-parent`)
                    write!(f, group(&format_with(|f| write_child(t, child, f))));
                } else {
                    write_child(t, child, f);
                }
            });
            write_after_hug(t, child, after_hug, &node, f);
            // A flat hug's separator is the parent's line break
            if let Some(hug) = hug {
                write_hug_separator(hug, f);
            }
            prev_hug = hug;
        }
        return;
    }

    // Each pair's separator and blank-line fact, computed once and carried to the next child
    let mut carried = (Between::Nothing, false);
    let mut prev_group_id: Option<GroupId> = None;
    let mut prev_hug: Option<GroupId> = None;
    let mut children = children.peekable();
    let mut last = None;
    while let Some(child) = children.next() {
        let node = &t[child];
        let next = children.peek().copied();
        let prev = last.replace(child);
        let (next_between, next_blank) = match next {
            Some(next) => (between(t, child, next), force_next_empty_line(t, child)),
            None => (Between::Nothing, false),
        };
        let (prev_between, prev_blank) =
            std::mem::replace(&mut carried, (next_between, next_blank));
        let after_hug = prev_hug.take();

        if node.text_like {
            if prev.is_some_and(|prev| t[prev].text_like) {
                write_between(prev_between, prev_blank, f);
            }
            write_after_hug(t, child, after_hug, &format_with(|f| write_child(t, child, f)), f);
            continue;
        }

        // A line break on a side is printed outside the child's group; a softer separator inside it
        let breaks =
            |between, blank| between != Between::Nothing && (blank || between == Between::Hard);
        let prev_breaks = breaks(prev_between, prev_blank);
        let leading = match prev {
            // After a `Space` (the previous group's trailing), no break before the next child
            Some(prev)
                if !matches!(prev_between, Between::Nothing | Between::Space) && !prev_breaks =>
            {
                if t[prev].text_like {
                    Some(Leading::Between(prev_between))
                } else {
                    prev_group_id.map(Leading::IfPrevFlat)
                }
            }
            _ => None,
        };
        let next_breaks = breaks(next_between, next_blank);
        let trailing = if next_breaks { Between::Nothing } else { next_between };

        if prev_breaks {
            write_between(prev_between, prev_blank, f);
        }
        let group_id = f.state().group_id("htmlChild");
        let hug = lent_hug(t, child, f);
        let content = format_with(|f| {
            // The node alone, which a hug before it weighs, its separator after it
            let node = format_with(|f| match hug {
                Some(hug) => write_hug_body(t, child, hug, f),
                None => write_child(t, child, f),
            });
            let separator = format_with(|f| {
                if let Some(hug) = hug {
                    write_hug_separator(hug, f);
                } else {
                    write!(f, trailing);
                }
            });
            if after_hug.is_none() {
                write!(f, [node, separator]);
                return;
            }
            // After a hug, this group breaks when the hug's `>` does (`write_after_hug`), which says nothing of the separator:
            // it breaks with the node, as it would in this group, else on its own
            let node_id = f.state().group_id("htmlAfterHug");
            let node = group(&node).with_group_id(Some(node_id));
            write_after_hug(t, child, after_hug, &node, f);
            write!(
                f,
                [
                    if_group_breaks(&separator).with_group_id(Some(node_id)),
                    if_group_fits_on_line(&group(&separator)).with_group_id(Some(node_id))
                ]
            );
        });
        let child_group = group(&content).with_group_id(Some(group_id));
        match leading {
            // Nothing leads: an outer group would only wrap the child's
            None => write!(f, child_group),
            Some(leading) => write!(
                f,
                group(&format_with(|f| {
                    match leading {
                        Leading::Between(between) => write!(f, between),
                        Leading::IfPrevFlat(prev_id) => write!(
                            f,
                            if_group_fits_on_line(&soft_line_break()).with_group_id(Some(prev_id))
                        ),
                    }
                    write!(f, child_group);
                }))
            ),
        }
        prev_group_id = Some(group_id);
        prev_hug = hug;
        if next_breaks && next.is_some_and(|next| t[next].text_like) {
            write_between(next_between, next_blank, f);
        }
    }
}

/// The group for element `id` when it hugs its interpolation (`Tree::hugged_child`) and the node glued after it borrows its `>`
/// (`<b>{{ x }}</b>, and`); not for a suppressed one, printed as written.
fn lent_hug(t: &Tree<'_>, id: NodeId, f: &HtmlishFormatter<'_, '_>) -> Option<GroupId> {
    let item = &t[id];
    (!item.suppressed
        && closing_end_borrowed(t, id)
        && t.hugged_child(id).is_some()
        && item.next.is_some_and(|next| between(t, id, next) == Between::Soft))
    .then(|| f.state().group_id("htmlHug"))
}

/// Writes element `id`, which [`lent_hug`], in group `hug`, which [`write_hug_separator`] and [`write_after_hug`] read.
fn write_hug_body<'a>(t: &'a Tree<'a>, id: NodeId, hug: GroupId, f: &mut HtmlishFormatter<'_, 'a>) {
    write!(f, group(&format_with(|f| write_child(t, id, f))).with_group_id(Some(hug)));
}

/// The line break before the `>` the hug in group `hug` lends, while it is flat: the separator after any element.
fn write_hug_separator(hug: GroupId, f: &mut HtmlishFormatter<'_, '_>) {
    write!(f, if_group_fits_on_line(&soft_line_break()).with_group_id(Some(hug)));
}

/// Writes `node`, node `id` alone (its separator after it, outside), after a hug lending it its `>` ([`write_hug_body`]) if any,
/// with the line break before that `>` once the hug breaks: the hug's breaking says nothing of it (`}}</b>, and`),
/// so it breaks only where what follows cannot start on the line, with what is glued after it.
/// An element or a `{{ }}` as a whole, else it would break inside first (`}}</b><i⏎  class`, `}}</b>{{⏎`);
/// a text by its first word, its fill breaking after it; a comment by its first line, as it never breaks.
fn write_after_hug<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    hug: Option<GroupId>,
    node: &dyn Format<'a, HtmlishFormatContext<'a>>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let Some(hug) = hug else {
        write!(f, node);
        return;
    };
    let soft = soft_line_break();
    let line = if_group_breaks(&soft).with_group_id(Some(hug));
    if t.element(id).is_some() || t.is_interpolation(id) {
        write!(f, group(&format_args!(line, node)));
    } else {
        write!(f, [group(&line), node]);
    }
}

/// A separator between siblings; a kept blank line is `empty_line`
/// (two hard line breaks would collapse into one).
pub(super) fn write_between(between: Between, blank: bool, f: &mut HtmlishFormatter<'_, '_>) {
    match between {
        Between::Nothing => {}
        _ if blank => write!(f, empty_line()),
        _ => write!(f, between),
    }
}

#[derive(Clone, Copy)]
enum Leading {
    Between(Between),
    /// A soft line break printed only while the previous sibling's group stays flat.
    IfPrevFlat(GroupId),
}

/// A blank line before the next sibling, from where the node's content ends (`<p>⏎  a⏎<div>` has none).
/// Astro's frontmatter has one after it, always (as `prettier-plugin-astro` prints it).
pub(super) fn force_next_empty_line(t: &Tree<'_>, id: NodeId) -> bool {
    t[id].next.is_some_and(|next| {
        matches!(t.kind(id), NodeKind::AstroFrontmatter(_))
            || t.gap_line_breaks(super::end_with_content(t, id), t[next].span.start) >= 2
    })
}

pub(super) fn prefer_hard_line_as_leading(t: &Tree<'_>, id: NodeId) -> bool {
    prefer_hard_line_as_surrounding(t, id)
        || t[id].prev.is_some_and(|prev| prefer_hard_line_as_trailing(t, prev))
        || has_surrounding_line_break(t, id)
}

fn prefer_hard_line_as_trailing(t: &Tree<'_>, id: NodeId) -> bool {
    prefer_hard_line_as_surrounding(t, id) || t.tag(id) == "br" || has_surrounding_line_break(t, id)
}

fn prefer_hard_line_as_surrounding(t: &Tree<'_>, id: NodeId) -> bool {
    match t.kind(id) {
        NodeKind::ConditionalComment(_) | NodeKind::Comment(_) | NodeKind::AstroFrontmatter(_) => {
            true
        }
        NodeKind::Element(_) => matches!(t.tag(id), "script" | "select"),
        _ => false,
    }
}

fn has_surrounding_line_break(t: &Tree<'_>, id: NodeId) -> bool {
    has_leading_line_break(t, id) && has_trailing_line_break(t, id)
}

pub fn has_leading_line_break(t: &Tree<'_>, id: NodeId) -> bool {
    let item = &t[id];
    if !item.has_leading_spaces {
        return false;
    }
    if let Some(prev) = item.prev {
        return t.gap_line_breaks(t.source_end(prev), item.span.start) > 0;
    }
    let parent = t.parent(id);
    t.is_flow_root(parent) || t.line_breaks(t.content_start(parent), item.span.start) > 0
}

pub fn has_trailing_line_break(t: &Tree<'_>, id: NodeId) -> bool {
    let item = &t[id];
    if !item.has_trailing_spaces {
        return false;
    }
    if let Some(next) = item.next {
        return t.gap_line_breaks(t.source_end(id), t[next].span.start) > 0;
    }
    let parent = t.parent(id);
    t.is_flow_root(parent)
        // A line break before a borrowed `>` cannot be printed (`b </p\n>`, `b</p\n>`),
        // so it is not read either: the next pass sees what this one did
        // (DIVERGENCES.md#line-break-before-borrowed-end).
        || (!closing_end_borrowed(t, parent)
            && t.end_tag_start(parent).is_some_and(|end| t.line_breaks(t.source_end(id), end) > 0))
}

/// Next to a block marker: glued where the run is significant and empty (DIVERGENCES.md#angular-glued-block-markers),
/// a space before a block that continues the previous one (`} @else {`), a line break otherwise.
pub fn between_block(t: &Tree<'_>, prev: NodeId, next: NodeId) -> Between {
    let (p, n) = (&t[prev], &t[next]);
    // The run continues into a block's content past its marker, in a text next to it only (DIVERGENCES.md#angular-glued-block-markers)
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
    } else if t.rules().inline_blocks
        && n.leading_sensitive
        // On lines of their own, as an inline element is (`children.rs`)
        && !prefer_hard_line_as_leading(t, next)
    {
        Between::Line
    } else {
        Between::Hard
    }
}
