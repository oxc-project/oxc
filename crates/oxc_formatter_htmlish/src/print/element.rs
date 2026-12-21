//! Elements (and conditional comments): the tags around the children, or the content as written.

use oxc_formatter_core::{
    Format,
    builders::{
        dedent_to_root, expand_parent, group, hard_line_break, if_group_breaks, indent,
        indent_if_group_breaks, soft_line_break, soft_line_break_or_space, space, text,
    },
    dispatch_fragment_ir, format_args, write,
};
use oxc_htmlish_parser::ast::{NodeId, NodeKind};

use super::{
    HtmlishFormatter,
    children::{has_leading_line_break, has_trailing_line_break, write_children},
    embed::{content_language, embedded_content},
    format_ir, format_with,
    tag::{
        closing_end_borrowed, closing_end_marker, closing_start_borrowed, closing_start_marker,
        closing_tag_suffix, opening_end_borrowed, opening_end_marker, opening_tag_prefix,
        write_closing_tag, write_opening_tag,
    },
    text::trim_preserving_indentation,
};
use crate::{
    HtmlishFormatOptions,
    context::HtmlishFormatContext,
    tree::{Display, Tree},
};

pub fn write_element<'a>(t: &'a Tree<'a>, id: NodeId, f: &mut HtmlishFormatter<'_, 'a>) {
    let item = &t[id];

    // A `<script>` / `<style>` body formatted in its language, tried before the layout around it:
    // one that does not format prints as written with the element (DIVERGENCES.md#verbatim-embedded-body)
    let body = item.only_child().filter(|&child| item.script_like && t.is_text(child));
    let body_content = body.and_then(|child| embedded_content(t, id, t.text(child), f));
    if (body.is_some() && body_content.is_none()) || should_preserve_content(t, id) {
        let content = node_content(t, id);
        // A Vue block that is no markup (`<i18n lang="json">`): its content formatted in its language,
        // on lines of its own and not indented, as Prettier does
        let formatted = (t.is_non_html_sfc_block(id) && !item.self_closing)
            .then(|| content_language(t, id))
            .flatten()
            .and_then(|language| {
                dispatch_fragment_ir(f, language, trim_preserving_indentation(content), None)
            });
        // The opening tag prints the borrowed prefix, once
        write!(f, group(&format_with(|f| write_opening_tag(t, id, f))));
        match formatted {
            Some(ir) if ir.is_empty() => {}
            Some(ir) => write!(f, [hard_line_break(), format_ir(ir), hard_line_break()]),
            None => write!(f, text(content)),
        }
        write_closing_tag(t, id, f);
        return;
    }

    let hug = t.hugged_child(id).is_some();
    // No attributes: the opening tag cannot break, so it needs a group only for `hug` to read its id
    let attr_group = hug || t.element(id).is_some_and(|el| !el.attributes.is_empty());
    let attr_group_id = f.state().group_id("htmlAttributes");
    let print_tag = |f: &mut HtmlishFormatter<'_, 'a>,
                     body: &dyn Format<'a, HtmlishFormatContext<'a>>| {
        write!(
            f,
            group(&format_with(|f| {
                if attr_group {
                    write!(
                        f,
                        group(&format_with(|f| write_opening_tag(t, id, f)))
                            .with_group_id(Some(attr_group_id))
                    );
                } else {
                    write_opening_tag(t, id, f);
                }
                write!(f, body);
                write_closing_tag(t, id, f);
            }))
        );
    };

    let (Some(first), Some(last)) = (item.first_child, item.last_child) else {
        let dangling = item.has_dangling_spaces && item.dangling_sensitive;
        print_tag(
            f,
            &format_with(|f| {
                if dangling {
                    write!(f, soft_line_break_or_space());
                }
            }),
        );
        return;
    };

    // Angular's `i18n`: the content as written in place of the children (DIVERGENCES.md#angular-i18n-content-as-written);
    // a line break only before a borrowed marker, which is outside the content (`⏎>text`, `text</span⏎>`).
    // The message ID hashes its text (whitespace included) and `{{ }}`, but a tag by its name only (`{$START_LINK}`),
    // so the whitespace inside its tags (`<a⏎>`, `<x⏎/>`) could be formatted without changing the ID.
    // It prints as written too: formatting it would split the content into its text, as written,
    // and its tags, printed as children are, with each part checked against `parseTemplate`'s message ID
    // (`{{ }}`, an ICU expression and an `i18n-x` value are placeholders or messages of their own)
    if t.keeps_angular_content(id) {
        let content = node_content(t, id);
        let opening = opening_end_borrowed(t, id).then_some(soft_line_break());
        // `<pre>` keeps `</pre>` whole, as its children do
        // A suppressed last child keeps its end tag whole, as the children print it (`</b  ></span>`)
        let closing = (!item.pre_like
            && (closing_start_borrowed(t, id)
                || (item.borrows.last_child_closing_end && !t[last].suppressed)))
            .then_some(
                // `<x />` as the children print it
                if item.borrows.last_child_closing_end && t[last].self_closing {
                    soft_line_break_or_space()
                } else {
                    soft_line_break()
                },
            );
        print_tag(
            f,
            &format_args!(
                indent(&format_args!(opening, text(content).without_expand_parent())),
                closing
            ),
        );
        // Its line breaks are content: they break the ancestors, as a `<pre>`'s do,
        // but not its own tag, which breaks by its first line only
        if content.contains('\n') {
            write!(f, expand_parent());
        }
        return;
    }

    let line_before = format_with(|f| {
        if t[first].has_leading_spaces && item.pre_like {
            // Astro's `<pre>⏎{x}`, the one whitespace a `pre`'s first child has (the tree's `children`): as written
            write!(f, dedent_to_root(&hard_line_break()));
        } else if hug {
            write!(f, if_group_breaks(&soft_line_break()).with_group_id(Some(attr_group_id)));
        } else if t[first].has_leading_spaces && t[first].leading_sensitive {
            write!(f, soft_line_break_or_space());
        } else if t.is_text(first) && item.pre_like {
            if starts_with_lf_reference(t, id) {
                // HTML drops the first line feed, a `&#10;` too: one written before it stays, and none goes in before it
                if t.element(id).is_some_and(|el| el.leading_lf) {
                    write!(f, dedent_to_root(&hard_line_break()));
                }
            } else if !(t[first].leading_sensitive
                && t.element(id).is_some_and(|el| el.ignores_first_lf))
            {
                // Not where the line break HTML drops after `<pre>` is content (the tree's `keeps_first_lf`)
                write!(f, dedent_to_root(&soft_line_break()));
            }
        } else if (t.lends_no_marker(id) || borrows_no_marker(t, first)) && t[first].glued_before()
        {
            // `<>x`, `<span>{#if a}`: no marker for a line break to go in
        } else {
            write!(f, soft_line_break());
        }
    });

    let line_after = format_with(|f| {
        if closing_end_borrowed(t, id) {
            if item.script_like {
                // The body renders nothing, so its end tag takes its own line (DIVERGENCES.md#script-display-none)
                write!(f, soft_line_break());
            } else if t[last].has_trailing_spaces && t[last].trailing_sensitive {
                write!(f, space());
            }
        } else if item.borrows.last_child_closing_end && t[last].suppressed {
            // A suppressed last child prints as written, its end tag whole (`</mark></time>`)
        } else if item.pre_like && t[last].borrows.parent_closing_start {
            // `<pre>` whose last text prints `</pre`: a line break would be content
        } else if hug {
            write!(f, if_group_breaks(&soft_line_break()).with_group_id(Some(attr_group_id)));
        } else if t[last].has_trailing_spaces && t[last].trailing_sensitive {
            write!(f, soft_line_break_or_space());
        } else if (t.lends_no_marker(id)
            || borrows_no_marker(t, last)
            || t.keeps_end_tag_whole(last))
            && t[last].glued_after()
            && !item.borrows.last_child_closing_end
        {
            // `x</>`, `{/if}</span>`, `</script></span>` in Svelte, a suppressed `<br></span>`: no marker for a line break to go in
        } else if t[last].ends_in_pre {
            // `<div><pre />⏎<b>x</b></div>`: the unclosed `pre` ends here, so a line break would be its content
            // (DIVERGENCES.md#pre-content-without-end-tag).
        } else if !ends_at_indentation(t, id, last, f.options()) {
            write!(f, soft_line_break());
        }
    });

    // Its comments glued to its edges, it has no items to break onto lines of their own (`<ul><!-- c --></ul>`)
    let glued_comments = item.glued_comments && t[first].leading_sensitive;
    let force_break = !glued_comments && force_break_children(t, id);
    let children = format_with(|f| {
        write!(f, line_before);
        if let (Some(child), Some(content)) = (body, &body_content) {
            write!(f, [opening_tag_prefix(t, child), content, closing_tag_suffix(t, child)]);
        } else {
            write_children(t, id, force_break, f);
        }
    });
    print_tag(
        f,
        &format_with(|f| {
            if force_break || (!glued_comments && force_break_content(t, id)) {
                write!(f, expand_parent());
            }
            if hug {
                write!(f, indent_if_group_breaks(&children, attr_group_id));
            } else if t[first].has_leading_spaces && item.pre_like {
                // Its leading line break kept as written (`line_before`), its content lays out from the root, as that line starts there
                write!(f, dedent_to_root(&children));
            } else if item.script_like
                && ((t.is_sfc_block(id) && !f.options().vue_indent_script_and_style)
                    || (t.is_svelte_root_block(id)
                        && f.options().svelte_indent_script_and_style == Some(false)))
            {
                write!(f, children);
            } else {
                write!(f, indent(&children));
            }
            write!(f, line_after);
        }),
    );
}

/// Pre-like element `id`'s content starts with a character reference to a line feed (`&#10;`, `&#xA;`, `&NewLine;`),
/// past the line feed written before it, if any: HTML drops the first line feed of the two, the reference's when it is first.
pub(super) fn starts_with_lf_reference(t: &Tree<'_>, id: NodeId) -> bool {
    let Some(el) = t.element(id) else { return false };
    let content = &t.source()[t.content_start(id) as usize..];
    let content = if el.leading_lf {
        content.strip_prefix("\r\n").or_else(|| content.strip_prefix('\n')).unwrap_or(content)
    } else {
        content
    };
    let Some(reference) = content.strip_prefix("&#") else {
        return content.starts_with("&NewLine;");
    };
    let (digits, radix) =
        reference.strip_prefix(['x', 'X']).map_or((reference, 10), |hex| (hex, 16));
    let end = digits.find(|c: char| !c.is_digit(radix)).unwrap_or(digits.len());
    u32::from_str_radix(&digits[..end], radix) == Ok(10)
}

/// A Svelte block at the content's edge borrows no tag marker for a line break to go in (`<b⏎  >x`), so glued where whitespace renders it stays glued.
/// Not Angular's, whose whitespace-only text there its compiler drops (DIVERGENCES.md#angular-glued-block-markers).
fn borrows_no_marker(t: &Tree<'_>, edge: NodeId) -> bool {
    t.rules().block_edges_are_fragment_edges && t.is_block(edge)
}

/// The last child is a comment or `pre` text ending in a line break plus exactly the element's indentation,
/// counted in the indent unit (DIVERGENCES.md#end-tag-indentation-as-printed):
/// the end tag already sits where it would be printed.
fn ends_at_indentation(
    t: &Tree<'_>,
    id: NodeId,
    last: NodeId,
    options: &HtmlishFormatOptions,
) -> bool {
    let value = match t.kind(last) {
        NodeKind::Comment(comment) => comment.content.slice(t.source()),
        NodeKind::Text(_) if t[id].pre_like => t[last].span.slice(t.source()),
        _ => return false,
    };
    let Some((_, tail)) = value.rsplit_once('\n') else { return false };
    let (unit, per_level) = if options.indent_style.is_tab() {
        (b'\t', 1)
    } else {
        (b' ', usize::from(options.indent_width.value()))
    };
    if !tail.bytes().all(|b| b == unit) {
        return false;
    }
    // The element's own indentation: one level per ancestor below the document (an Astro chunk's, at its code's)
    let mut depth = 0;
    let mut ancestor = t.parent(id);
    while !t.is_flow_root(ancestor) {
        depth += 1;
        ancestor = t.parent(ancestor);
    }
    tail.len() == per_level * depth
}

/// Children Prettier prints as written between the tags.
/// Only for Prettier's own cases, glued to the tags: no line break at the content's edges.
/// Content kept as written in an element otherwise formatted (Angular's `i18n`) prints in `write_element`'s own branch.
fn should_preserve_content(t: &Tree<'_>, id: NodeId) -> bool {
    let item = &t[id];
    match t.kind(id) {
        NodeKind::ConditionalComment(comment) => {
            !comment.parsed
                // `<!--[if lt IE 9]><html><![endif]-->`: an unclosed element inside
                || item.last_child.is_some_and(|last| t.is_unclosed(last))
        }
        // `<pre>` with markup inside (an Astro `{}`'s too, its content as well), a Vue block that is no markup, Astro's `is:raw`,
        // a `<template lang="pug">`
        _ => {
            (item.pre_like
                && t.children(id)
                    .any(|child| !t.is_text_content(child) || t.chunks(child).next().is_some()))
                || item.raw
                || t.is_non_html_sfc_block(id)
                || t.is_pug_template(id)
        }
    }
}

/// The source between the tags, adjusted for markers the edges borrow.
fn node_content<'a>(t: &'a Tree<'a>, id: NodeId) -> &'a str {
    let item = &t[id];
    let mut start = t.content_start(id) as usize;
    // An unclosed element's content runs to where the parser closed it
    let mut end = t.end_tag_start(id).unwrap_or(item.span.end) as usize;
    if opening_end_borrowed(t, id) {
        start -= opening_end_marker(t, id).len();
    }
    if closing_start_borrowed(t, id) {
        end += closing_start_marker(t, id).len();
    } else if t[id].borrows.last_child_closing_end {
        let last = item.last_child.expect("borrowed by the last child");
        // A void element's `/>` is written `>` where its source has it (`<br>`)
        end -= if t[last].self_closing && t.element(last).is_some_and(|el| !el.self_closing) {
            1
        } else {
            closing_end_marker(t, last).len()
        };
        if !t.is_unclosed(last) && !t[last].suppressed {
            // The whitespace before the marker is inside the last child's tag (`</a⏎>`, `<x />`), not content:
            // the line before the marker prints it, and kept as written, that line would add to it every pass
            return t.source()[start..end].trim_ascii_end();
        }
    }
    &t.source()[start..end]
}

/// Called only for a node with children, as is `force_break_content`.
fn force_break_children(t: &Tree<'_>, id: NodeId) -> bool {
    let item = &t[id];
    t.element(id).is_some()
        && (matches!(t.ua_tag(id), "html" | "head" | "ul" | "ol" | "select")
            || item.display == Display::Table)
}

/// A child of `id` is no text content: a Svelte block's branch is no child of its own, its content is.
fn holds_markup(t: &Tree<'_>, id: NodeId) -> bool {
    t.children(id).any(|child| {
        if matches!(t.kind(child), NodeKind::SvelteBranch(_)) {
            holds_markup(t, child)
        } else {
            !t.is_text_content(child)
        }
    })
}

/// One of `id`'s children holds markup (`holds_markup`), which breaks the content onto lines of its own,
/// an element's (`force_break_content`) or a Svelte block branch's.
pub(super) fn content_holds_markup(t: &Tree<'_>, id: NodeId) -> bool {
    t.children(id).filter(|&child| !t.is_icu(child)).any(|child| holds_markup(t, child))
}

/// Besides `force_break_children`:
/// the content of `body`, `script`, `style`, nested markup, or a lone child on its own lines.
/// A lone child but a text keeps the line breaks written around it, as Prettier keeps them:
/// a trade-off for list-like content and conditionals (`v-if` / `v-else`) no rule tells apart (prettier/prettier#5596);
/// a lone text collapses, where keeping them only made like content print unlike (prettier/prettier#8614).
/// `{{ }}` is no markup there, as text (DIVERGENCES.md#interpolation-element-as-text),
/// nor an ICU expression's cases, printed as written with it.
fn force_break_content(t: &Tree<'_>, id: NodeId) -> bool {
    let item = &t[id];
    if t.element(id).is_some()
        && (item.script_like || t.tag(id) == "body" || content_holds_markup(t, id))
    {
        return true;
    }
    item.only_child().is_some_and(|only| {
        !t.is_text(only)
            && has_leading_line_break(t, only)
            && (!t[only].trailing_sensitive || has_trailing_line_break(t, only))
    })
}
