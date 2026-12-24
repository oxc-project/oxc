//! Columns in the source: how far in a line is, past what its containers take. And the column a container's lines return to.
//! The AST has no container prefix, so the printer keeps track of what is open around it.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
};

use oxc_allocator::StringBuilder;
use oxc_diagnostics::OxcDiagnostic;
use oxc_formatter_core::{
    builders::{FormatOnce, embedded_root, mark_as_root},
    write,
};
use oxc_markdown_parser::{
    Span,
    ast::{Block, Blockquote, ContainerDirective, FootnoteDefinition, Inline, ListItem},
};

use super::super::MarkdownFormatter;

/// Where the printer is in the source, and what it knows of the JavaScript there. Only MDX reads it.
#[derive(Debug, Default)]
pub struct State<'a> {
    /// The columns the enclosing containers take.
    pub frame: Cell<SourceFrame>,
    /// The last source line of the last tag or expression over several lines, by its start,
    /// and how many columns the lines of that one lost.
    pub moved: Cell<Option<(u32, usize)>>,
    /// Where the current phrasing content starts.
    phrasing_start: Cell<u32>,
    /// The source line, by its start, that prints with a space before it (`write_space_before_esm`).
    pub space_before: Cell<Option<u32>>,
    /// The expressions `js::one_line` printed, by where they start: it is asked for them more than once.
    pub one_line: RefCell<BTreeMap<u32, &'a str>>,
    /// The first error in the JavaScript, or in where it is.
    error: RefCell<Option<OxcDiagnostic>>,
}

impl State<'_> {
    pub fn set_error(&self, error: OxcDiagnostic) {
        self.error.borrow_mut().get_or_insert(error);
    }

    pub fn take_error(&self) -> Option<OxcDiagnostic> {
        self.error.take()
    }
}

pub fn start_phrasing(children: &[Inline<'_>], f: &MarkdownFormatter<'_, '_>) {
    let start = children.first().map_or(0, |first| first.span().start);
    f.context().mdx().phrasing_start.set(start);
}

/// The line at `offset` prints with a space before it.
pub fn keep_space(offset: u32, f: &MarkdownFormatter<'_, '_>) {
    let start = line_start(f.context().source_text().as_str(), offset);
    f.context().mdx().space_before.set(Some(start));
}

/// The innermost container's content.
#[derive(Clone, Copy, Debug, Default)]
pub struct SourceFrame {
    /// Blockquotes around it.
    quotes: u32,
    /// The columns its lines are in, past the prefix of the innermost blockquote.
    column: usize,
    /// Where its first line's content starts, which markers can be before.
    start: u32,
    /// Whether a quote, a list item or a footnote definition is around it.
    nested: bool,
    /// Whether a container takes a part of its lines, here or in the output.
    partial: bool,
    /// Whether a footnote definition is around it, with no quote in between.
    pub footnote: bool,
}

impl SourceFrame {
    /// No container's columns count. A directive only takes off as much whitespace as is before its fence.
    pub fn is_root(self) -> bool {
        !self.nested
    }

    /// The source's lines and the printed ones are the content's, whole.
    pub fn has_whole_lines(self) -> bool {
        !self.partial
    }
}

/// The columns before `offset` past the containers' prefix.
pub fn indent_at(offset: u32, f: &MarkdownFormatter<'_, '_>) -> usize {
    let frame = f.context().mdx().frame.get();
    let source = f.context().source_text().as_str();
    let line_start = line_start(source, offset);
    if frame.start >= line_start && frame.start <= offset && frame.start > 0 {
        let start = columns(source, line_start, frame.start, 0, 4);
        return columns(source, line_start, offset, 0, 4) - start;
    }
    columns(source, line_start, offset, frame.quotes, 4).saturating_sub(frame.column)
}

/// `indent_at` where only the width matters: outside of a container no column counts, so a tab is an indention.
pub fn indent_width(offset: u32, f: &MarkdownFormatter<'_, '_>) -> usize {
    if !f.context().mdx().frame.get().is_root() {
        return indent_at(offset, f);
    }
    let source = f.context().source_text().as_str();
    let tab = usize::from(f.options().indent_width.value()).max(1);
    columns(source, line_start(source, offset), offset, 0, tab)
}

/// The column of `offset`, in the list at `list_start`.
/// MDX lets a list start at any column, and the output does not keep it: only the container's columns count.
/// A tab is an indention, as an element's children can have one in the output.
pub fn list_column(offset: u32, list_start: u32, f: &MarkdownFormatter<'_, '_>) -> Option<usize> {
    if !f.context().is_mdx() {
        return None;
    }
    let source = f.context().source_text().as_str();
    let mut start = list_start;
    while start > 0
        && matches!(source.as_bytes()[start as usize - 1], b' ' | b'\t')
        && indent_at(start, f) > 0
    {
        start -= 1;
    }
    let tab = usize::from(f.options().indent_width.value()).max(1);
    let column = |offset| columns(source, line_start(source, offset), offset, 0, tab);
    Some((column(offset) + column(start)).saturating_sub(column(list_start)))
}

pub fn line_start(source: &str, offset: u32) -> u32 {
    let at = source[..offset as usize].rfind('\n').map_or(0, |newline| newline + 1);
    u32::try_from(at).unwrap_or(0)
}

/// What the line `offset` is on starts with, past the containers' prefix; `offset` is in phrasing content.
pub fn line_content_start(offset: u32, f: &MarkdownFormatter<'_, '_>) -> u32 {
    let source = f.context().source_text().as_str();
    let line_start = line_start(source, offset);
    let phrasing_start = f.context().mdx().phrasing_start.get();
    if phrasing_start >= line_start {
        return phrasing_start;
    }
    let line = &source[line_start as usize..offset as usize];
    let prefix = quote_prefix(line, f.context().mdx().frame.get().quotes);
    let content = line[prefix.end..].trim_start_matches([' ', '\t']);
    offset - u32::try_from(content.len()).unwrap_or(0)
}

/// The source at `span`, without what the containers take of the lines after the first one.
pub fn container_lines<'a>(span: Span, f: &MarkdownFormatter<'_, 'a>) -> &'a str {
    let raw = f.context().slice(span);
    let frame = f.context().mdx().frame.get();
    if frame.has_whole_lines() {
        return raw;
    }
    let Some((first, rest)) = raw.split_once('\n') else { return raw };
    let mut out = StringBuilder::with_capacity_in(raw.len(), f.allocator());
    out.push_str(first);
    for line in rest.split('\n') {
        let (padding, content) = strip_containers(line, frame);
        out.push('\n');
        out.push_ascii_byte_repeat(b' ', padding);
        out.push_str(content);
    }
    out.into_str()
}

/// What is left of a whole line; the first field: the columns left of a tab.
fn strip_containers(line: &str, frame: SourceFrame) -> (usize, &str) {
    let prefix = quote_prefix(line, frame.quotes);
    let line = &line[prefix.end..];
    let (mut column, content) = (prefix.column, prefix.base + frame.column);
    // A lazy line has less before it
    for (at, c) in line.char_indices() {
        if column >= content || !matches!(c, ' ' | '\t') {
            return (column.saturating_sub(content), &line[at..]);
        }
        column = next_column(column, c, 4);
    }
    (0, "")
}

/// The column of `offset` in the line at `line_start`, past the prefix of up to `quotes` blockquotes.
fn columns(source: &str, line_start: u32, offset: u32, quotes: u32, tab: usize) -> usize {
    let line = &source[line_start as usize..offset as usize];
    let prefix = quote_prefix(line, quotes);
    line[prefix.end..]
        .chars()
        .fold(prefix.column, |column, c| next_column(column, c, tab))
        .saturating_sub(prefix.base)
}

fn next_column(column: usize, c: char, tab: usize) -> usize {
    column + if c == '\t' { tab - column % tab } else { 1 }
}

/// The blockquote markers a line starts with.
#[derive(Default)]
struct QuotePrefix {
    /// The byte and the column after the last marker.
    end: usize,
    column: usize,
    /// The column its content starts at: the space after a `>` is its own.
    base: usize,
}

fn quote_prefix(line: &str, quotes: u32) -> QuotePrefix {
    let mut prefix = QuotePrefix::default();
    for _ in 0..quotes {
        let rest = &line[prefix.end..];
        let marker = rest.trim_start_matches([' ', '\t']);
        let Some(after) = marker.strip_prefix('>') else { break };
        let space = &rest[..rest.len() - marker.len()];
        let column = space.chars().fold(prefix.column, |column, c| next_column(column, c, 4)) + 1;
        prefix = QuotePrefix {
            end: line.len() - after.len(),
            column,
            base: column + usize::from(after.starts_with([' ', '\t'])),
        };
    }
    prefix
}

/// Writes a container's content, whose column is the root its lines return to.
/// In MDX, a newline inside a `Text` (a template literal's in an expression) returns there too: at column 0, it would be outside of the container.
fn with_frame<'a>(
    f: &mut MarkdownFormatter<'_, 'a>,
    frame: impl FnOnce(SourceFrame, &MarkdownFormatter<'_, 'a>) -> SourceFrame,
    body: impl FnOnce(&mut MarkdownFormatter<'_, 'a>),
) {
    // One use for both: the body is compiled once
    let body = FormatOnce::new(body);
    if !f.context().is_mdx() {
        write!(f, mark_as_root(&body));
        return;
    }
    let outer = f.context().mdx().frame.get();
    let inner = frame(outer, f);
    f.context().mdx().frame.set(inner);
    write!(f, embedded_root(&body));
    f.context().mdx().frame.set(outer);
}

fn start_of(children: &[Block<'_>]) -> u32 {
    children.first().map_or(0, |child| child.span().start)
}

pub fn in_quote<'a>(
    quote: &Blockquote<'_>,
    f: &mut MarkdownFormatter<'_, 'a>,
    body: impl FnOnce(&mut MarkdownFormatter<'_, 'a>),
) {
    with_frame(
        f,
        |outer, _| SourceFrame {
            quotes: outer.quotes + 1,
            column: 0,
            start: start_of(&quote.children),
            nested: true,
            partial: true,
            footnote: false,
        },
        body,
    );
}

pub fn in_list_item<'a>(
    item: &ListItem<'_>,
    f: &mut MarkdownFormatter<'_, 'a>,
    body: impl FnOnce(&mut MarkdownFormatter<'_, 'a>),
) {
    let frame = |outer: SourceFrame, f: &MarkdownFormatter<'_, 'a>| {
        let marker = (item.marker.end - item.marker.start) as usize;
        // An item that starts with a blank line has one column after its marker
        let padding = usize::from(item.padding.max(1));
        SourceFrame {
            column: outer.column + indent_at(item.marker.start, f) + marker + padding,
            start: item.checkbox.map_or_else(|| start_of(&item.children), |it| it.span.start),
            nested: true,
            partial: true,
            ..outer
        }
    };
    with_frame(f, frame, body);
}

pub fn in_footnote<'a>(
    definition: &FootnoteDefinition<'_>,
    f: &mut MarkdownFormatter<'_, 'a>,
    body: impl FnOnce(&mut MarkdownFormatter<'_, 'a>),
) {
    with_frame(
        f,
        |outer, _| SourceFrame {
            column: outer.column + 4,
            start: start_of(&definition.children),
            nested: true,
            partial: true,
            footnote: true,
            ..outer
        },
        body,
    );
}

pub fn in_directive<'a>(
    directive: &ContainerDirective<'_>,
    at_left_edge: bool,
    f: &mut MarkdownFormatter<'_, 'a>,
    body: impl FnOnce(&mut MarkdownFormatter<'_, 'a>),
) {
    let frame = |outer: SourceFrame, f: &MarkdownFormatter<'_, 'a>| {
        let indent = indent_at(directive.opening.start, f);
        SourceFrame {
            column: outer.column + indent,
            start: 0,
            partial: outer.partial || indent > 0 || !at_left_edge,
            ..outer
        }
    };
    with_frame(f, frame, body);
}
