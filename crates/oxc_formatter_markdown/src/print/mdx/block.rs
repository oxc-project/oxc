//! Between blocks: elements, expressions, the gaps around them and ignored blocks.

use oxc_formatter_core::{
    builders::{dedent_to_root, group, indent, literal_line_break, soft_line_break, text, token},
    write,
};
use oxc_markdown_parser::ast::{
    Block, ContainerDirective, HardBreakKind, HeadingKind, Inline, MdxExpression, MdxJsxElement,
};

use super::{
    super::{
        HTML_WHITESPACE, MarkdownFormatter,
        block::{self, Parent},
        format_with, join_pieces, spaces, write_gap, write_lines,
    },
    inline::needs_space_after,
    js::{self, JsInMdx},
    raw::write_raw_lines,
    source::{container_lines, in_directive, indent_at, keep_space},
    tag::{name, prints_as_written, write_opening},
};

/// Whether there is a blank line between the two, where Markdown's rule is not the one:
/// elements, expressions and the paragraphs next to them can stay on adjacent lines.
/// `adjacent`: there is none in the source.
pub fn double_gap(
    previous: &Block<'_>,
    node: &Block<'_>,
    adjacent: bool,
    parent: Parent,
) -> Option<bool> {
    // ESM ends at a blank line
    if matches!(previous, Block::MdxEsm(_)) || matches!(node, Block::MdxEsm(_)) {
        return Some(true);
    }
    let is_jsx = |block| matches!(block, &Block::MdxJsx(_) | &Block::MdxExpression(_));
    if is_jsx(node) && ends_lazily(previous) && starts_multi_line(node) {
        return Some(true);
    }
    // A loose item needs a blank line between its children to stay loose
    let is_loose_item = matches!(parent, Parent::ListItem { loose: true, .. });
    let is_paragraph = |block| matches!(block, &Block::Paragraph(_));
    let stays = is_jsx(previous) && (is_jsx(node) || is_paragraph(node))
        || is_paragraph(previous) && is_jsx(node);
    (adjacent && stays && !is_loose_item).then_some(false)
}

/// A container whose last paragraph takes the next line, unless that is a block start on its own.
/// A tag or an expression is only one when it is closed on the line.
fn ends_lazily(block: &Block<'_>) -> bool {
    matches!(block, Block::List(_) | Block::Blockquote(_) | Block::FootnoteDefinition(_))
}

/// Whether the block's first line can go on to the next one.
fn starts_multi_line(block: &Block<'_>) -> bool {
    match block {
        Block::MdxExpression(expression) => expression.pieces.len() > 1,
        Block::MdxJsx(element) => prints_as_written(&element.opening),
        _ => false,
    }
}

/// The code of an expression that is only comments: `/* c */`.
pub fn comment<'a>(
    expression: &MdxExpression<'_>,
    f: &MarkdownFormatter<'_, 'a>,
) -> Option<&'a str> {
    // Asked several times per block (`block::ignore_kind`): what is no comment is not joined
    let first = f.context().slice(expression.pieces.first()?.span).strip_prefix('{')?.trim_start();
    if !first.is_empty() && !first.starts_with("/*") {
        return None;
    }
    // Without a container's prefix
    let code = join_pieces(&expression.pieces, f);
    let code = code.strip_circumfix('{', '}')?.trim();
    code.strip_circumfix("/*", "*/").map(str::trim)
}

pub fn is_ignored(siblings: &[Block<'_>], index: usize, f: &MarkdownFormatter<'_, '_>) -> bool {
    f.context().is_mdx() && block::is_ignored(siblings, index, f)
}

/// The gap before the ignored `siblings[index]`, and its indent:
/// it stays at its column in the container, its other lines are where they are for that one.
pub fn write_ignored_gap(
    siblings: &[Block<'_>],
    index: usize,
    parent: Parent,
    f: &mut MarkdownFormatter<'_, '_>,
) {
    let gap = format_with(|f| write_gap(block::double_gap(siblings, index, parent, f), f));
    write!(f, dedent_to_root(&gap));
    write!(f, text(spaces(indent_at(siblings[index].span().start, f), f)));
}

pub fn write_ignored(block: &Block<'_>, parent: Parent, f: &mut MarkdownFormatter<'_, '_>) {
    let raw = f.context().slice(block.span());
    if parent.is_top_level()
        && let Block::Paragraph(paragraph) = block
        && reads_as_esm(raw, &paragraph.children)
        && indent_at(block.span().start, f) == 0
    {
        write!(f, token(" "));
    }
    let lines = container_lines(block.span(), f).trim_end_matches('\n').split('\n');
    write_lines(lines, literal_line_break(), f);
    if !matches!(block, Block::MdxEsm(_)) && needs_space_after(raw) {
        write!(f, token(" "));
    }
}

/// What follows a directive's opening line.
/// Its lines lose that one's indent, so they return there: an element around the directive can give it one.
pub fn write_directive_body<'a>(
    directive: &ContainerDirective<'_>,
    parent: Parent,
    f: &mut MarkdownFormatter<'_, 'a>,
    body: impl FnOnce(&mut MarkdownFormatter<'_, 'a>),
) {
    if f.context().is_mdx() {
        in_directive(directive, parent.is_top_level(), f, body);
    } else {
        body(f);
    }
}

/// At the left edge, `import ` and `export ` start an ESM block: a paragraph keeps a space before them.
pub fn write_space_before_esm(
    block: &Block<'_>,
    parent: Parent,
    f: &mut MarkdownFormatter<'_, '_>,
) {
    if !f.context().is_mdx() || !parent.is_top_level() {
        return;
    }
    let children = match block {
        Block::Paragraph(paragraph) => &paragraph.children,
        Block::Heading(heading) if !matches!(heading.kind, HeadingKind::Atx) => &heading.children,
        _ => return,
    };
    let Some(Inline::Text(first)) = children.first() else { return };
    let raw = f.context().slice(first.span).trim_start_matches(HTML_WHITESPACE);
    if reads_as_esm(raw, children) {
        write!(f, token(" "));
        keep_space(first.span.start, f);
    }
}

/// Whether the text that starts a paragraph would make an ESM block of it.
/// A tab or a line break after the word can print as a space.
fn reads_as_esm(raw: &str, children: &[Inline<'_>]) -> bool {
    let Some(rest) = raw.strip_prefix("import").or_else(|| raw.strip_prefix("export")) else {
        return false;
    };
    rest.starts_with([' ', '\t'])
        || rest.is_empty()
            && match children.get(1) {
                Some(Inline::HardBreak(b)) => b.kind == HardBreakKind::Spaces,
                next => matches!(next, Some(Inline::SoftBreak(_))),
            }
}

/// Children that have to stay in the container's column, through any element or directive around them:
/// - ESM is only read there
/// - A footnote definition takes every line that is 4 columns in, wherever it starts
/// - An ignored list keeps its column, and would take what is indented after it
fn needs_container_column(children: &[Block<'_>], f: &MarkdownFormatter<'_, '_>) -> bool {
    children.iter().enumerate().any(|(index, child)| match child {
        Block::MdxEsm(_) | Block::FootnoteDefinition(_) => true,
        Block::List(_) => block::is_ignored(children, index, f),
        Block::MdxJsx(element) => needs_container_column(&element.children, f),
        Block::ContainerDirective(directive) => needs_container_column(&directive.children, f),
        _ => false,
    })
}

/// Whether the tag or the expression `siblings[index]` can go over several lines:
/// right after some blocks, it would be read as their text.
fn can_break(
    siblings: &[Block<'_>],
    index: usize,
    parent: Parent,
    f: &MarkdownFormatter<'_, '_>,
) -> bool {
    index == 0
        || !ends_lazily(&siblings[index - 1])
        || block::double_gap(siblings, index, parent, f)
}

/// `siblings[index]` is `element`.
pub fn write_element<'a>(
    element: &'a MdxJsxElement<'a, Block<'a>>,
    siblings: &[Block<'_>],
    index: usize,
    parent: Parent,
    f: &mut MarkdownFormatter<'_, 'a>,
) {
    let opening = format_with(|f| {
        let can_break = can_break(siblings, index, parent, f);
        write_opening(&element.opening, element.span.start, can_break, f);
    });
    if element.opening.self_closing {
        write!(f, opening);
        return;
    }
    let closing = format_with(|f| {
        write!(f, [token("</"), text(name(&element.opening.name, f)), token(">")]);
    });
    let (Some(first), Some(last)) = (element.children.first(), element.children.last()) else {
        write!(f, [opening, closing]);
        return;
    };

    let is_indented = !needs_container_column(&element.children, f)
        && (f.options().indent_style.is_tab() || f.options().indent_width.value() > 0);
    let loose = match parent {
        Parent::ListItem { loose, .. } => Some(loose),
        Parent::Element { loose, .. } => loose,
        _ => None,
    }
    .filter(|loose| !loose || siblings.len() == 1);
    let keeps_blanks = loose == Some(true);
    // Else the blank line that makes the item loose could be gone
    let blank_after_opening =
        keeps_blanks && f.context().has_blank_between(element.opening.span.end, first.span().start);
    // ESM goes on to a blank line
    let blank_before_closing = matches!(last, Block::MdxEsm(_))
        || keeps_blanks && f.context().has_blank_between(last.span().end, element.span.end);
    let parent = Parent::Element { top_level: parent.is_top_level() && !is_indented, loose };
    // On one line in the source: only tags and expressions, which no whitespace is between
    let one_line =
        !f.context().source_text().bytes_contain(element.span.start, element.span.end, b'\n');
    let children = format_with(|f| {
        if one_line {
            for index in 0..element.children.len() {
                write!(f, soft_line_break());
                block::write_block(&element.children[index], &element.children, index, parent, f);
            }
        } else {
            write_gap(blank_after_opening, f);
            block::write_blocks(&element.children, parent, f);
        }
    });
    let content = format_with(|f| {
        write!(f, opening);
        if is_indented {
            write!(f, indent(&children));
        } else {
            write!(f, children);
        }
        if one_line {
            write!(f, soft_line_break());
        } else {
            write_gap(blank_before_closing, f);
        }
        write!(f, closing);
    });
    if one_line {
        write!(f, group(&content));
    } else {
        write!(f, content);
    }
}

/// `siblings[index]` is `expression`.
pub fn write_expression(
    expression: &MdxExpression<'_>,
    siblings: &[Block<'_>],
    index: usize,
    parent: Parent,
    f: &mut MarkdownFormatter<'_, '_>,
) {
    if !can_break(siblings, index, parent, f) {
        // One over lines has a blank line before it (`double_gap`)
        write!(f, text(js::one_line(expression, JsInMdx::Child, f)));
    } else if let Some(ir) = js::format_lines(expression, JsInMdx::Child, f) {
        f.write_elements(ir);
    } else {
        write_raw_lines(js::raw_lines(expression, expression.span.start, f), f);
    }
}
