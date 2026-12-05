//! The content of an element: its children as fragments, in source order.

use memchr::memchr_iter;
use oxc_formatter_core::{
    builders::{empty_line, group, hard_line_break, indent, space, text},
    write,
};
use oxc_xml_parser::ast::{NodeId, NodeKind, Root, Text};

use super::{
    XmlFormatter,
    element::write_element,
    format_with,
    text::{is_blank, write_as_written, write_filled},
};
use crate::options::WhitespaceSensitivity;

const IGNORE_START: &str = "<!-- prettier-ignore-start -->";
const IGNORE_END: &str = "<!-- prettier-ignore-end -->";

/// What one fragment prints.
#[derive(Clone, Copy)]
enum Piece {
    /// A comment, a processing instruction or a reference, as written.
    Raw(NodeId),
    /// Character data as written, from a start to an end offset (`preserve`).
    Range(u32, u32),
    /// Character data trimmed and filled with its words (`ignore`).
    Filled(u32, u32),
    Element(NodeId),
}

/// A piece with the offsets of its first and last character, from which the plugin's line numbers follow.
#[derive(Clone, Copy)]
struct Fragment {
    piece: Piece,
    first: u32,
    last: u32,
}

/// The ranges `<!-- prettier-ignore-start -->` to `<!-- prettier-ignore-end -->` among `comments`:
/// the offsets of the start comment and of the last character of the end comment.
fn ignore_ranges(root: &Root<'_>, source: &str, parent: NodeId) -> Vec<(u32, u32)> {
    let mut ranges = Vec::new();
    let mut start = None;
    for (_, node) in root.children(parent) {
        if !matches!(node.kind, NodeKind::Comment(_)) {
            continue;
        }
        match node.span.slice(source) {
            IGNORE_START => start = Some(node.span.start),
            IGNORE_END => {
                if let Some(start) = start.take() {
                    ranges.push((start, node.span.end - 1));
                }
            }
            _ => {}
        }
    }
    ranges
}

pub fn has_ignore_ranges(root: &Root<'_>, source: &str, parent: NodeId) -> bool {
    !ignore_ranges(root, source, parent).is_empty()
}

/// The leading whitespace of a text (the plugin's SEA_WS token) as a length; the rest is its TEXT token.
fn lead_len(text: &Text, span_start: u32, span_end: u32) -> u32 {
    if text.is_whitespace_only() { span_end - span_start } else { text.content.start - span_start }
}

/// Content that keeps its whitespace (`strict`, `xsl:text`, `xml:space="preserve"`, CDATA, ignore ranges):
/// the children as written, in a group.
pub fn write_verbatim(parent: NodeId, f: &mut XmlFormatter<'_, '_>) {
    let root = f.context().root();
    let source = f.context().source();
    let ranges = ignore_ranges(root, source, parent);
    write!(
        f,
        group(&format_with(|f| {
            for (id, node) in root.children(parent) {
                // A child inside a range is dropped; the range prints, at its start, as written.
                if let Some(&(start, end)) = ranges
                    .iter()
                    .find(|&&(start, end)| node.span.start >= start && node.span.start <= end)
                {
                    if node.span.start == start {
                        write_as_written(&source[start as usize..=end as usize], f);
                    }
                    continue;
                }
                match &node.kind {
                    NodeKind::Element(_) => write_element(id, f),
                    NodeKind::Text(_) => write_as_written(node.span.slice(source), f),
                    _ => write!(f, text(node.span.slice(source)).without_expand_parent()),
                }
            }
        }))
    );
}

/// The fragments of content whose whitespace is not significant (`preserve` or `ignore`):
/// what the plugin's tokens make of the children, with the offsets its line numbers come from.
pub fn collect_fragments(
    parent: NodeId,
    sensitivity: WhitespaceSensitivity,
    f: &XmlFormatter<'_, '_>,
) -> Fragments {
    let root = f.context().root();
    let source = f.context().source();
    let has_text = children_have_text(root, parent);
    let preserve = sensitivity == WhitespaceSensitivity::Preserve && has_text;
    let mut fragments = Vec::new();
    let mut text_count = 0;
    let mut reference_count = 0;
    for (id, node) in root.children(parent) {
        let (first, last) = (node.span.start, node.span.end - 1);
        match &node.kind {
            NodeKind::Text(text) => {
                let lead = lead_len(text, node.span.start, node.span.end);
                let whitespace_only = text.is_whitespace_only();
                if !whitespace_only {
                    text_count += 1;
                }
                if preserve {
                    let source_text = node.span.slice(source);
                    let lead_ends_in_newline =
                        lead > 0 && source_text.as_bytes()[lead as usize - 1] == b'\n';
                    if lead > 0 && !whitespace_only && lead_ends_in_newline {
                        // Two tokens that are not on one line: two fragments.
                        let split = node.span.start + lead;
                        fragments.push(Fragment {
                            piece: Piece::Range(first, split),
                            first,
                            last: split - 1,
                        });
                        fragments.push(Fragment {
                            piece: Piece::Range(split, node.span.end),
                            first: split,
                            last,
                        });
                    } else {
                        fragments.push(Fragment {
                            piece: Piece::Range(first, node.span.end),
                            first,
                            last,
                        });
                    }
                } else if !whitespace_only {
                    let start = node.span.start + lead;
                    fragments.push(Fragment {
                        piece: Piece::Filled(start, node.span.end),
                        first: start,
                        last,
                    });
                }
            }
            NodeKind::Element(_) => {
                fragments.push(Fragment { piece: Piece::Element(id), first, last });
            }
            NodeKind::Reference(_) => {
                reference_count += 1;
                fragments.push(Fragment { piece: Piece::Raw(id), first, last });
            }
            _ => fragments.push(Fragment { piece: Piece::Raw(id), first, last }),
        }
    }
    Fragments { items: fragments, text_count, reference_count, preserve }
}

pub struct Fragments {
    items: Vec<Fragment>,
    text_count: usize,
    reference_count: usize,
    preserve: bool,
}

impl Fragments {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// `preserve` with character data: the fragments follow one another, with no indentation or line breaks of ours.
    pub fn is_preserved(&self) -> bool {
        self.preserve
    }

    /// The only content is a single text.
    pub fn is_single_text(&self) -> bool {
        self.items.len() == 1 && self.text_count == 1
    }

    pub fn write_all(&self, f: &mut XmlFormatter<'_, '_>) {
        for fragment in &self.items {
            write_piece(fragment.piece, f);
        }
    }

    pub fn write_first(&self, f: &mut XmlFormatter<'_, '_>) {
        write_piece(self.items[0].piece, f);
    }

    /// Each fragment on its own line (or, when there are only text and references, separated by a space),
    /// a blank line where the source has one.
    pub fn write_lines(&self, f: &mut XmlFormatter<'_, '_>) {
        let source = f.context().source();
        let only_text = self.items.len() == self.text_count + self.reference_count;
        write!(
            f,
            indent(&format_with(|f| {
                write!(f, hard_line_break());
                let mut previous_last = self.items[0].last;
                for (index, fragment) in self.items.iter().enumerate() {
                    if index > 0 {
                        // `startLine - lastLine >= 2`: two line feeds from the last character of the previous
                        // fragment (itself included) up to the first of this one.
                        let breaks = memchr_iter(
                            b'\n',
                            &source.as_bytes()[previous_last as usize..fragment.first as usize],
                        )
                        .count();
                        if breaks >= 2 {
                            write!(f, empty_line());
                        } else if only_text {
                            write!(f, space());
                        } else {
                            write!(f, hard_line_break());
                        }
                    }
                    // A text that trims to nothing still takes its line: the plugin prints it empty between line breaks.
                    match fragment.piece {
                        Piece::Filled(start, end)
                            if !only_text && is_blank(&source[start as usize..end as usize]) =>
                        {
                            write!(f, empty_line());
                        }
                        piece => write_piece(piece, f),
                    }
                    previous_last = fragment.last;
                }
            }))
        );
    }
}

fn children_have_text(root: &Root<'_>, parent: NodeId) -> bool {
    root.children(parent)
        .any(|(_, node)| matches!(&node.kind, NodeKind::Text(text) if !text.is_whitespace_only()))
}

fn write_piece(piece: Piece, f: &mut XmlFormatter<'_, '_>) {
    let root = f.context().root();
    let source = f.context().source();
    match piece {
        Piece::Raw(id) => {
            write!(f, text(root[id].span.slice(source)).without_expand_parent());
        }
        Piece::Range(start, end) => write_as_written(&source[start as usize..end as usize], f),
        Piece::Filled(start, end) => write_filled(&source[start as usize..end as usize], f),
        Piece::Element(id) => write_element(id, f),
    }
}
