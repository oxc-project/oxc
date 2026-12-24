//! Block dispatch and the blank-line policy between siblings.

use oxc_formatter_core::{
    FormatElements, MemoizeFormat,
    builders::{
        exact_line_breaks, group, hard_line_break, literal_line_break, mark_as_root,
        soft_line_break_or_space, space, space_align, text, token,
    },
    format_args,
    spec::{is_suppression_marker, parse_front_matter},
    write,
};
use oxc_markdown_parser::ast::{
    Block, FootnoteDefinition, Heading, HeadingKind, HtmlBlock, Liquid, MathBlock,
};

use crate::{context::MarkdownFormatContext, options::ProseWrap};

use super::{
    MarkdownFormatter, blockquote, code, format_with, inline, join_pieces, line_shape, link, list,
    mdx, table, with_depth, write_indented_lines, write_lines, write_verbatim,
};

/// What contains the blocks being written; the gap policy depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parent {
    Root,
    /// `loose`: spread, or a blank line before the next item.
    /// `after_checkbox`: the block follows a task checkbox on its line.
    ListItem {
        loose: bool,
        after_checkbox: bool,
    },
    /// Blockquote, footnote definition or container directive.
    /// `top_level`: no prefix / indent above (a directive at the root, or in such a directive).
    Container {
        top_level: bool,
    },
    /// An MDX element.
    /// `loose`: the list item's it is in, whose own the children's blank lines are (the parser reads tags one by one):
    /// one more would make a tight item loose, and a loose one could be tight without them.
    /// `None` also where the item has other children: the blank line before one keeps it loose.
    Element {
        top_level: bool,
        loose: Option<bool>,
    },
}

impl Parent {
    /// No prefix / indent above: the root, or a `top_level` container.
    pub const fn is_top_level(self) -> bool {
        matches!(
            self,
            Self::Root
                | Self::Container { top_level: true }
                | Self::Element { top_level: true, .. }
        )
    }
}

/// Emits sibling blocks with a blank line between them, except where one line break is the rule
/// (tight list items, adjacent HTML, consecutive definitions, ...).
///
/// `<!-- prettier-ignore -->` (or `oxfmt-ignore`) freezes the next block;
/// `-start` / `-end` pairs freeze the range between them.
pub fn write_blocks<'a>(
    blocks: &'a [Block<'a>],
    parent: Parent,
    f: &mut MarkdownFormatter<'_, 'a>,
) {
    let mut index = 0;
    while index < blocks.len() {
        let block = &blocks[index];
        if index > 0 {
            write_gap(blocks, index, parent, f);
        }

        // `<!-- prettier-ignore-start -->` ... `<!-- prettier-ignore-end -->`: the range is source text.
        // Only at the document root and in directives with no prefix / indent above them
        // (top-level for Prettier, which has no directives); nested elsewhere, the comments are plain HTML.
        if parent.is_top_level()
            && let Some(end) = ignore_range_end(blocks, index, f)
        {
            let source = f.context().source_text();
            let start_comment = block.span();
            let end_comment = blocks[end].span();
            write_verbatim(start_comment, f);
            write!(f, text(source.slice_range(start_comment.end, end_comment.start)));
            write_verbatim(end_comment, f);
            index = end + 1;
            continue;
        }

        write_block(block, blocks, index, parent, f);
        index += 1;
    }
}

fn write_gap(
    siblings: &[Block<'_>],
    index: usize,
    parent: Parent,
    f: &mut MarkdownFormatter<'_, '_>,
) {
    if mdx::is_ignored(siblings, index, f) {
        mdx::write_ignored_gap(siblings, index, parent, f);
    } else {
        super::write_gap(double_gap(siblings, index, parent, f), f);
    }
}

/// Whether `siblings[index]` gets a blank line before it.
pub fn double_gap(
    siblings: &[Block<'_>],
    index: usize,
    parent: Parent,
    f: &MarkdownFormatter<'_, '_>,
) -> bool {
    let (previous, node) = (&siblings[index - 1], &siblings[index]);
    let ctx = f.context();
    let adjacent = !ctx.has_blank_between(previous.span().end, node.span().start);

    // ```
    // [a]: b
    // [c]: d
    // Text
    // ===
    // ```
    // mdast starts the heading at the first definition (they were the heading paragraph's first lines),
    // and Prettier keeps them together only when that start lies on an earlier line than the last definition's end:
    // the run has two definitions, or its one definition spans lines.
    if adjacent
        && matches!(previous, Block::Definition(_))
        && matches!(node, Block::Heading(h) if matches!(h.kind, HeadingKind::Setext { .. }))
    {
        let after_definition = index >= 2
            && matches!(siblings[index - 2], Block::Definition(_))
            && !ctx.has_blank_between(siblings[index - 2].span().end, previous.span().start);
        let multi_line =
            ctx.source_text().bytes_contain(previous.span().start, previous.span().end, b'\n');
        return !after_definition && !multi_line;
    }

    if let Some(blank) = mdx::double_gap(previous, node, adjacent, parent) {
        return blank;
    }

    // A nested list after a paragraph / code / HTML block keeps its blank line
    if matches!(node, Block::List(_))
        && matches!(parent, Parent::ListItem { .. })
        && matches!(previous, Block::CodeBlock(_) | Block::Paragraph(_) | Block::HtmlBlock(_))
        && !adjacent
    {
        return true;
    }

    let is_sibling_node = matches!((previous, node), (Block::Definition(_), Block::Definition(_)));
    let in_tight_list_item = match parent {
        Parent::ListItem { loose, .. } => matches!(node, Block::List(_)) || !loose,
        Parent::Element { loose, .. } => loose == Some(false),
        _ => false,
    };
    let prev_is_ignore = ignore_kind(previous, f) == Some(IgnoreKind::Next);
    let html_after_html = matches!((previous, node), (Block::HtmlBlock(_), Block::HtmlBlock(_)));
    // A type 7 HTML block can only follow a paragraph without a blank line as a lazy line of a container
    // (a micromark quirk, oxc-markdown-parser DIVERGENCES.md);
    // printed with the container's prefix it needs the blank line to stay a block.
    // Prettier prints it adjacent, where it becomes paragraph text (DIVERGENCES.md#lazy-html-block).
    let html_after_paragraph =
        matches!((previous, node), (Block::Paragraph(_), Block::HtmlBlock(h)) if h.kind != 7);
    let liquid = matches!(previous, Block::Liquid(_)) || matches!(node, Block::Liquid(_));
    // The rest of a paragraph a definition was split from,
    // whose first line would open a block at a block start (`<Badge />`):
    // kept on the definition's next line, a continuation as in the source
    let remainder_after_definition = || {
        matches!((previous, node),
            (Block::Definition(_), Block::Paragraph(p)) if line_shape::first_line_opens_block(&p.children, f))
    };

    !(is_sibling_node
        || in_tight_list_item
        || prev_is_ignore
        || (adjacent
            && (html_after_html || html_after_paragraph || liquid || remainder_after_definition())))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum IgnoreKind {
    Next,
    Start,
    End,
}

/// The text of an HTML block that is one comment.
fn html_comment<'a>(html: &HtmlBlock<'_>, f: &MarkdownFormatter<'_, 'a>) -> Option<&'a str> {
    let source = f.context().source_text().as_str();
    let (first, last) = (html.lines.first()?, html.lines.last()?);
    if !first.span.slice(source).starts_with("<!--") || !last.span.slice(source).ends_with("-->") {
        return None;
    }
    let value = join_pieces(&html.lines, f);
    Some(value.strip_circumfix("<!--", "-->")?.trim())
}

/// `<!-- prettier-ignore -->` / `<!-- oxfmt-ignore -->` and their `-start` / `-end` forms as a whole HTML block, or an MDX `{/* … */}`.
/// Asked several times per block, so it bails on the first byte before joining anything.
fn ignore_kind(block: &Block<'_>, f: &MarkdownFormatter<'_, '_>) -> Option<IgnoreKind> {
    let inner = match block {
        Block::HtmlBlock(html) => html_comment(html, f)?,
        Block::MdxExpression(expression) => mdx::comment(expression, f)?,
        _ => return None,
    };
    if is_suppression_marker(inner) {
        return Some(IgnoreKind::Next);
    }
    if let Some(marker) = inner.strip_suffix("-start")
        && is_suppression_marker(marker)
    {
        return Some(IgnoreKind::Start);
    }
    if let Some(marker) = inner.strip_suffix("-end")
        && is_suppression_marker(marker)
    {
        return Some(IgnoreKind::End);
    }
    None
}

/// The index of the `-end` comment closing an ignore range opened at `index`, if any.
fn ignore_range_end(
    blocks: &[Block<'_>],
    index: usize,
    f: &MarkdownFormatter<'_, '_>,
) -> Option<usize> {
    if ignore_kind(&blocks[index], f) != Some(IgnoreKind::Start) {
        return None;
    }
    (index + 1..blocks.len()).find(|&i| ignore_kind(&blocks[i], f) == Some(IgnoreKind::End))
}

/// `<!-- prettier-ignore -->` right before `siblings[index]`: the block is printed as source text.
pub fn is_ignored(siblings: &[Block<'_>], index: usize, f: &MarkdownFormatter<'_, '_>) -> bool {
    index > 0 && ignore_kind(&siblings[index - 1], f) == Some(IgnoreKind::Next)
}

/// `siblings[index]` is `block`; some blocks look at their neighbors.
pub fn write_block<'a>(
    block: &'a Block<'a>,
    siblings: &'a [Block<'a>],
    index: usize,
    parent: Parent,
    f: &mut MarkdownFormatter<'_, 'a>,
) {
    if is_ignored(siblings, index, f) {
        if f.context().is_mdx() {
            mdx::write_ignored(block, parent, f);
        } else {
            write_verbatim(block.span(), f);
        }
        return;
    }
    mdx::write_space_before_esm(block, parent, f);
    match block {
        Block::Paragraph(p) => {
            let parent = inline::InlineParent {
                paragraph: true,
                first_in_container: matches!(parent, Parent::Container { .. }) && index == 0,
                first_in_document: front_matter_risk(parent, siblings, index, f),
                after_checkbox: matches!(parent, Parent::ListItem { after_checkbox: true, .. }),
                ..inline::InlineParent::default()
            };
            inline::write_inlines(&p.children, parent, f);
        }
        Block::Heading(h) => write_heading(h, front_matter_risk(parent, siblings, index, f), f),
        Block::ThematicBreak(_) => write_thematic_break(index, parent, f),
        Block::CodeBlock(c) => code::write_code_block(c, f),
        Block::HtmlBlock(h) => {
            let is_last_in_root = parent == Parent::Root && index + 1 == siblings.len();
            write_html_block(h, is_last_in_root, f);
        }
        Block::Blockquote(q) => blockquote::write_blockquote(q, f),
        Block::List(l) => list::write_list(l, siblings, index, f),
        Block::Definition(d) => link::write_definition(d, f),
        Block::MathBlock(m) => write_math_block(m, f),
        Block::Liquid(l) => write_liquid_block(l, f),
        Block::ContainerDirective(d) => {
            // Fence lines are verbatim (dialects disagree on their grammar); children are markdown.
            // A blank line after the opener / before the closer stays (Docusaurus style).
            let blank_between = |a: u32, b: u32| f.context().has_blank_between(a, b);
            let after_opening = d
                .children
                .first()
                .is_some_and(|first| blank_between(d.opening.end, first.span().start));
            let before_closing = d.closing.is_some_and(|closing| {
                let before = d.children.last().map_or(d.opening.end, |last| last.span().end);
                blank_between(before, closing.start)
            });
            write_verbatim(d.opening, f);
            mdx::write_directive_body(d, parent, f, |f| {
                if !d.children.is_empty() {
                    super::write_gap(after_opening, f);
                    let inner = Parent::Container { top_level: parent.is_top_level() };
                    write_blocks(&d.children, inner, f);
                }
                if let Some(closing) = d.closing {
                    super::write_gap(before_closing, f);
                    write_verbatim(closing, f);
                }
            });
        }
        Block::Table(t) => table::write_table(t, f),
        Block::FootnoteDefinition(d) => {
            write_footnote_definition(d, f);
        }
        Block::MdxEsm(esm) => mdx::write_esm(esm.span, f),
        Block::MdxExpression(expression) => {
            mdx::write_expression(expression, siblings, index, parent, f);
        }
        Block::MdxJsx(element) => mdx::write_element(element, siblings, index, parent, f),
    }
}

/// `siblings[index]` is the document's first block,
/// and printed from its first line on it would be read as front matter on the next parse:
/// `spec::parse_front_matter` closes it on the source's later lines,
/// or a `---` thematic break sibling closes it once printed.
fn front_matter_risk(
    parent: Parent,
    siblings: &[Block<'_>],
    index: usize,
    f: &MarkdownFormatter<'_, '_>,
) -> bool {
    if parent != Parent::Root || index != 0 {
        return false;
    }
    let source = f.context().source_text().as_str();
    let head = &source[siblings[0].span().start as usize..];
    parse_front_matter(head).is_some()
        || (head.starts_with("---")
            && siblings.iter().skip(1).any(|b| matches!(b, Block::ThematicBreak(_))))
}

/// ATX headings normalize to `#`s + one space;
/// setext headings keep their underline verbatim (length included).
fn write_heading<'a>(
    heading: &'a Heading<'a>,
    first_in_document: bool,
    f: &mut MarkdownFormatter<'_, 'a>,
) {
    match &heading.kind {
        HeadingKind::Atx => {
            const HASHES: &str = "######";
            // `space` dies at the line break, so an empty heading is just its `#`s
            write!(f, [text(&HASHES[..usize::from(heading.level)]), space()]);
            // An ATX heading never wraps
            with_depth(f, MarkdownFormatContext::no_wrap_depth, |f| {
                inline::write_inlines(&heading.children, inline::InlineParent::default(), f);
            });
        }
        HeadingKind::Setext { underline, .. } => {
            // Multi-line like a paragraph: its source lines get the paragraph's line rules
            let parent = inline::InlineParent {
                paragraph: true,
                first_in_document,
                ..inline::InlineParent::default()
            };
            inline::write_inlines(&heading.children, parent, f);
            let raw = f.context().slice(*underline);
            write!(f, [hard_line_break(), text(raw.trim_end())]);
        }
    }
}

/// `[^label]: ` + content, aligned by 4.
/// A lone paragraph that prints as one line stays on the label's line (under `always` the group decides),
/// anything else starts on the next line (DIVERGENCES.md#footnote-kept-line-break).
fn write_footnote_definition<'a>(
    def: &'a FootnoteDefinition<'a>,
    f: &mut MarkdownFormatter<'_, 'a>,
) {
    write!(f, [token("[^"), text(f.context().slice(def.label)), token("]:")]);
    let children = &def.children;
    // `[^1]:` alone is a definition without content
    let [first_child, ..] = children.as_slice() else { return };
    let parent = Parent::Container { top_level: false };
    let body = |f: &mut MarkdownFormatter<'_, 'a>| {
        let first = format_with(|f| write_block(first_child, children, 0, parent, f)).memoized();
        let on_label_line = matches!(children.as_slice(), [Block::Paragraph(_)])
            && f.options().prose_wrap != ProseWrap::Always
            && !first.inspect(f).will_break();
        if on_label_line {
            write!(f, [space(), first]);
        } else {
            write!(f, group(&format_args!(soft_line_break_or_space(), first)));
        }
        for index in 1..children.len() {
            write_gap(children, index, parent, f);
            write_block(&children[index], children, index, parent, f);
        }
    };
    // Also on the label's line: the 4-space guard of a block-start-looking line counts from the content column
    write!(f, space_align(4, &format_with(|f| mdx::in_footnote(def, f, body))));
}

/// `---`, except inside a list
/// (alternating with `***` by the list's sibling parity so the marker never collides with a bullet)
/// and as the first block of the document (`***`, so it never reads as front matter).
fn write_thematic_break(index: usize, parent: Parent, f: &mut MarkdownFormatter<'_, '_>) {
    let frame = f.context().lists().borrow().last().copied();
    let star = match frame {
        None => index == 0 && parent == Parent::Root,
        Some(frame) => !frame.alternate_marker,
    };
    write!(f, token(if star { "***" } else { "---" }));
}

/// HTML blocks are verbatim, line by line.
///
/// Comments re-indent at the current indention;
/// anything else goes through literal lines anchored at the current indention, which keep a line's trailing whitespace
/// (a blank line takes no indention, DIVERGENCES.md#blank-line-in-html-block-in-container).
fn write_html_block<'a>(
    html: &'a HtmlBlock<'a>,
    is_last_in_root: bool,
    f: &mut MarkdownFormatter<'_, 'a>,
) {
    let mut value = join_pieces(&html.lines, f);
    if is_last_in_root {
        value = value.trim_end_matches(['\n', ' ', '\t']);
    }
    if is_html_comment(value) {
        write_indented_lines(value, f);
        return;
    }
    // micromark keeps the closing line ending as content in a few shapes (`HtmlBlock::trailing_newline`);
    // Prettier prints it, and the block gains a line on every pass. It is not printed.
    write!(
        f,
        mark_as_root(&format_with(|f| write_lines(value.split('\n'), literal_line_break(), f)))
    );
}

/// `$$` fences are normalized; the content is verbatim.
fn write_math_block<'a>(math: &'a MathBlock<'a>, f: &mut MarkdownFormatter<'_, 'a>) {
    // Longer only where a line of the content would close it
    let content = join_pieces(&math.lines, f);
    let code_indented = f.context().constructs().code_indented;
    let closing_run = content
        .split('\n')
        .filter(|line| !(code_indented && line.starts_with("    ")))
        .map(|line| line.trim_matches([' ', '\t']))
        .filter(|line| line.len() > 1 && line.bytes().all(|b| b == b'$'))
        .map(str::len)
        .max();
    let fence: &'a str = match closing_run {
        None => "$$",
        Some(len) => f.allocator().alloc_str(&"$".repeat(len + 1)),
    };
    write!(f, text(fence));
    if let Some(meta) = math.meta {
        let raw = f.context().slice(meta);
        write!(f, [token(" "), text(raw)]);
    }
    write!(f, hard_line_break());
    if !math.lines.is_empty() {
        write_indented_lines(content, f);
        // As for code: a trailing blank line must survive
        // (`hard_line_break` would print nothing after it)
        write!(f, exact_line_breaks(1));
    }
    write!(f, text(fence));
}

/// A `{% %}` / `{{ }}` tag standing alone is verbatim, line by line.
fn write_liquid_block<'a>(liquid: &'a Liquid<'a>, f: &mut MarkdownFormatter<'_, 'a>) {
    write_indented_lines(join_pieces(&liquid.pieces, f), f);
}

/// Prettier's comment test for HTML values: `<!--` ... `-->` as the whole value.
pub fn is_html_comment(value: &str) -> bool {
    value.starts_with("<!--") && value.ends_with("-->")
}
