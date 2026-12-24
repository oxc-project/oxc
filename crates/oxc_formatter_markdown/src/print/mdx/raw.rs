//! Tags and expressions over several lines, as written.
//!
//! They move with their first line, but for the lines that start inside a string or a template literal:
//! whitespace is part of a value there (`literal_lines` in the parser).

use oxc_allocator::StringBuilder;
use oxc_formatter_core::{
    builders::{exact_line_breaks, literal_line_break, text},
    write,
};
use oxc_markdown_parser::{
    Segment, Span,
    ast::{MdxExpression, MdxJsxTag},
};

use super::super::{MarkdownFormatter, spaces};
use super::source::{indent_width, line_content_start, line_start};

/// A line after the first one.
pub struct RawLine<'a> {
    /// At the current indention; else at the container's column.
    pub moves: bool,
    /// This whitespace further in. At the container's column, the 2 columns MDX takes off again, if any.
    pub indent: &'a str,
    pub line: &'a str,
}

/// The first line, and the others.
pub type RawLines<'a> = (&'a str, Vec<RawLine<'a>>);

/// `anchor`: what the line it starts on starts with, so how far in it is.
pub fn expression_lines<'a>(
    expression: &MdxExpression<'_>,
    anchor: u32,
    f: &MarkdownFormatter<'_, 'a>,
) -> RawLines<'a> {
    let literals = expression.literal_lines(f.context().source_text().as_str());
    lines(&expression.pieces, &literals, expression.span, anchor, f)
}

pub fn tag_lines<'a>(
    tag: &MdxJsxTag<'_>,
    anchor: u32,
    f: &MarkdownFormatter<'_, 'a>,
) -> RawLines<'a> {
    let literals = tag.literal_lines(f.context().source_text().as_str());
    lines(&tag.pieces, &literals, tag.span, anchor, f)
}

fn lines<'a>(
    pieces: &[Segment],
    literals: &[Option<Span>],
    span: Span,
    anchor: u32,
    f: &MarkdownFormatter<'_, 'a>,
) -> RawLines<'a> {
    let context = f.context();
    let source = context.source_text().as_str();
    let frame = context.mdx().frame.get();
    let indent = moved(span, anchor, f);
    let first = pieces.first().map_or("", |piece| context.slice(piece.span));
    let rest = pieces.iter().zip(literals).skip(1).map(|(piece, literal)| {
        if let Some(literal) = literal {
            let (indent, line) = if frame.has_whole_lines() {
                // Without a container, the line as it is has its value anywhere
                ("", context.slice(Span::new(line_start(source, literal.start), literal.end)))
            } else {
                literal_line(*literal, f)
            };
            return RawLine { moves: false, indent, line };
        }
        let content = context.slice(piece.span).trim_start_matches([' ', '\t']);
        let start = piece.span.end - u32::try_from(content.len()).unwrap_or(0);
        let column = indent_width(start, f).saturating_sub(indent);
        let indent = if frame.is_root() && f.options().indent_style.is_tab() {
            let tab = usize::from(f.options().indent_width.value()).max(1);
            let mut out = StringBuilder::new_in(f.allocator());
            out.push_ascii_byte_repeat(b'\t', column / tab);
            out.push_ascii_byte_repeat(b' ', column % tab);
            out.into_str()
        } else {
            spaces(column, f)
        };
        RawLine { moves: true, indent, line: content }
    });
    (first, rest.collect())
}

/// How many columns the lines of what is at `span` lose, the first of which starts with `anchor`.
/// It can start on the last line of another one: they move together.
fn moved(span: Span, anchor: u32, f: &MarkdownFormatter<'_, '_>) -> usize {
    let source = f.context().source_text().as_str();
    let state = f.context().mdx();
    let line = line_start(source, span.start);
    let indent = match state.moved.get() {
        Some((last_line, moved)) if last_line == line => moved,
        _ => {
            // Printed one column in, not at the left edge: so are the lines that move with it
            let space = usize::from(state.space_before.get() == Some(line));
            indent_width(anchor, f).saturating_sub(space)
        }
    };
    state.moved.set(Some((line_start(source, span.end), indent)));
    indent
}

/// `span` prints with its lines as they are: an expression that starts on the last one moves with the first.
pub fn keep_line(span: Span, f: &MarkdownFormatter<'_, '_>) {
    if f.context().is_mdx() && f.context().slice(span).contains('\n') {
        moved(span, line_content_start(span.start, f), f);
    }
}

pub fn write_raw_lines<'a>((first, rest): RawLines<'a>, f: &mut MarkdownFormatter<'_, 'a>) {
    write!(f, text(first));
    for RawLine { moves, indent, line } in rest {
        // Nothing on a blank line, not even its indention
        if line.is_empty() {
            write!(f, exact_line_breaks(1));
            continue;
        }
        write!(f, if moves { exact_line_breaks(1) } else { literal_line_break() });
        write!(f, [text(indent), text(line)]);
    }
}

/// A line of a value in a container, from the container's column: the 2 columns MDX takes off again, and the line.
/// A blank line gets none. In a footnote definition its own whitespace goes too:
/// MDX does not take the container's columns off a blank line there, so it would grow on every pass.
pub fn literal_line<'a>(line: Span, f: &MarkdownFormatter<'_, 'a>) -> (&'static str, &'a str) {
    let text = f.context().slice(line);
    let in_footnote = f.context().mdx().frame.get().footnote;
    if text.is_empty() || in_footnote && text.trim_ascii().is_empty() {
        ("", "")
    } else {
        ("  ", text)
    }
}
