use std::cell::{Cell, RefCell};

use oxc_formatter_core::{FormatContext, SourceText};
use oxc_markdown_parser::{Constructs, Span};

use crate::{
    options::{MarkdownFormatOptions, MarkdownVariant},
    print::MdxState,
};

/// Formatting context for Markdown.
pub struct MarkdownFormatContext<'a> {
    options: MarkdownFormatOptions,
    /// The variant's grammar, for the questions about printed lines.
    constructs: Constructs,
    source_text: SourceText<'a>,
    /// Every logical blank line, in source order (`ParserReturn::blanks`).
    /// Blank runs between siblings carry meaning (loose lists, HTML verbatim boundaries),
    /// so the printer consults this table instead of rescanning the source.
    blanks: &'a [Span],
    /// Enclosing lists, outermost first.
    /// Prettier reads these off `path.ancestors`; this printer has no path, so containers push as they descend.
    lists: RefCell<Vec<ListFrame>>,
    /// Enclosing nodes whose content never wraps (ATX heading, link text).
    no_wrap_depth: Cell<u32>,
    /// Enclosing `Emphasis` nodes (marker choice for nested emphasis).
    emphasis_depth: Cell<u32>,
    /// Enclosing `Emphasis` or `Strong` nodes (delimiter-run escaping applies inside).
    delimiter_depth: Cell<u32>,
    /// How the current source line's text is printed (see `Raw`).
    /// Switched by `collect_inlines` at every line break it meets, in every recursion (nested content sees its own breaks):
    /// a line's mode is decided where the walk reaches it, so a new inline construct or recursion site must switch it too,
    /// or lines inside it keep the mode of the line they started on.
    raw_text: Cell<Raw>,
    /// Per code span of the current phrasing content (by span start, sorted):
    /// the backtick run lengths (bit `n - 1` for a run of `n`) that are literal text before it;
    /// its fence must avoid them.
    code_span_literal_runs: RefCell<Vec<(u32, u64)>>,
    /// The current phrasing content's opaque source spans
    /// (code spans, HTML, autolinks, math, liquid, wiki links, link labels and titles, MDX tags and expressions),
    /// in source order; `true` marks code spans. Wrapping never cuts inside one.
    /// Both tables are refilled by every `inline::collect_phrasing`.
    opaque_spans: RefCell<Vec<(Span, bool)>>,
    /// Emphasis markers are printed as written: normalizing them would change what pairs.
    literal_markers: Cell<bool>,
    /// Embedded in a JS template literal: code fences use `~`.
    in_js_template: bool,
    mdx: MdxState<'a>,
}

/// Whether text is printed as written, newlines included.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Raw {
    #[default]
    No,
    /// In a paragraph whose lines have to stay: wrapping could form a wiki link (`[[` ... `]]` across texts),
    /// or it has an MDX tag or expression over several lines.
    Text,
    /// On a dialect shape line, where emphasis markers stay as written too.
    Line,
}

/// What a list's descendants need to know about it.
#[derive(Clone, Copy, Debug)]
pub struct ListFrame {
    /// The list prints the alternate marker (`*` / `)`), and its thematic breaks `---` instead of `***`.
    pub alternate_marker: bool,
    /// Prettier's `isAligned`; an unaligned ancestor makes every descendant list unaligned.
    pub aligned: bool,
}

impl<'a> MarkdownFormatContext<'a> {
    pub fn new(
        options: MarkdownFormatOptions,
        source_code: &'a str,
        blanks: &'a [Span],
        in_js_template: bool,
    ) -> Self {
        Self {
            options,
            constructs: options.variant.constructs(),
            source_text: SourceText::new(source_code),
            blanks,
            lists: RefCell::new(Vec::new()),
            no_wrap_depth: Cell::new(0),
            emphasis_depth: Cell::new(0),
            delimiter_depth: Cell::new(0),
            raw_text: Cell::new(Raw::No),
            code_span_literal_runs: RefCell::new(Vec::new()),
            opaque_spans: RefCell::new(Vec::new()),
            literal_markers: Cell::new(false),
            in_js_template,
            mdx: MdxState::default(),
        }
    }

    /// Returns the source text with the arena lifetime (vs the trait's borrow-elided `&str`).
    /// Slices taken via this method carry the `'a` lifetime,
    /// so they don't have to be re-allocated for `text(...)`.
    pub fn source_text(&self) -> SourceText<'a> {
        self.source_text
    }

    pub fn constructs(&self) -> &Constructs {
        &self.constructs
    }

    pub fn slice(&self, span: Span) -> &'a str {
        self.source_text.slice_range(span.start, span.end)
    }

    /// Whether a logical blank line lies between two sibling spans.
    ///
    /// Prettier compares `previous.position.end.line + 1 < node.position.start.line`;
    /// the parser's blank table answers the same question without line numbers,
    /// and already ignores lines inside fenced blocks.
    pub fn has_blank_between(&self, prev_end: u32, next_start: u32) -> bool {
        // A blank that starts where the previous node ends is on that node's last line
        // (a blockquote's bare `>` line), not a line between the two.
        let i = self.blanks.partition_point(|blank| blank.start <= prev_end);
        self.blanks.get(i).is_some_and(|blank| blank.start < next_start)
    }

    pub fn lists(&self) -> &RefCell<Vec<ListFrame>> {
        &self.lists
    }

    pub fn no_wrap_depth(&self) -> &Cell<u32> {
        &self.no_wrap_depth
    }

    pub fn emphasis_depth(&self) -> &Cell<u32> {
        &self.emphasis_depth
    }

    pub fn delimiter_depth(&self) -> &Cell<u32> {
        &self.delimiter_depth
    }

    pub fn raw_text(&self) -> &Cell<Raw> {
        &self.raw_text
    }

    pub fn code_span_literal_runs(&self) -> &RefCell<Vec<(u32, u64)>> {
        &self.code_span_literal_runs
    }

    pub fn opaque_spans(&self) -> &RefCell<Vec<(Span, bool)>> {
        &self.opaque_spans
    }

    pub fn literal_markers(&self) -> &Cell<bool> {
        &self.literal_markers
    }

    pub fn mdx(&self) -> &MdxState<'a> {
        &self.mdx
    }

    /// Whether the source is MDX.
    pub fn is_mdx(&self) -> bool {
        self.options.variant == MarkdownVariant::Mdx
    }

    pub fn in_js_template(&self) -> bool {
        self.in_js_template
    }
}

impl FormatContext for MarkdownFormatContext<'_> {
    type Options = MarkdownFormatOptions;

    fn options(&self) -> &Self::Options {
        &self.options
    }

    fn source_code(&self) -> &str {
        &self.source_text
    }
}
