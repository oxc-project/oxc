use oxc_formatter_core::{
    CoreFormatOptions, FormatOptions, IndentStyle, IndentWidth, LineEnding, LineWidth,
};
use oxc_markdown_parser::Constructs;

/// Which grammar the source is read by.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum MarkdownVariant {
    #[default]
    Markdown,
    /// MDX v3 (`@mdx-js/mdx`), not the v1 Prettier has.
    Mdx,
}

impl MarkdownVariant {
    pub(crate) fn constructs(self) -> Constructs {
        match self {
            Self::Markdown => Constructs::markdown(),
            Self::Mdx => Constructs::mdx(),
        }
    }
}

/// Format options for Markdown.
///
/// Prettier's `markdown` language consumes the shared layout options plus
/// `proseWrap` and `singleQuote` (link / image / definition titles).
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub struct MarkdownFormatOptions {
    pub variant: MarkdownVariant,
    pub indent_style: IndentStyle,
    pub indent_width: IndentWidth,
    pub line_width: LineWidth,
    pub line_ending: LineEnding,
    /// How paragraph text is re-flowed. Mirrors Prettier's `proseWrap`.
    pub prose_wrap: ProseWrap,
    /// Preferred quote for re-quotable titles. Mirrors Prettier's `singleQuote`.
    pub quote_style: QuoteStyle,
    /// The three of a JSX tag (MDX): `jsxSingleQuote`, `bracketSameLine` and `singleAttributePerLine`.
    pub jsx_quote_style: QuoteStyle,
    pub bracket_same_line: bool,
    pub single_attribute_per_line: bool,
}

/// How paragraph text is re-flowed.
/// Mirrors Prettier's `proseWrap`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ProseWrap {
    /// Keep the source's line structure (default).
    #[default]
    Preserve,
    /// Fold lines to fit the print width.
    Always,
    /// Collapse each paragraph onto a single line.
    Never,
}

/// The preferred quote for titles that can be re-quoted freely.
/// Mirrors Prettier's `singleQuote` (default: double).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum QuoteStyle {
    #[default]
    Double,
    Single,
}

impl QuoteStyle {
    pub const fn as_byte(self) -> u8 {
        match self {
            Self::Double => b'"',
            Self::Single => b'\'',
        }
    }
}

impl MarkdownFormatOptions {
    /// The quote byte (`b'"'` / `b'\''`) to enclose a title whose body is `inner`,
    /// per [`oxc_formatter_core::spec::preferred_quote`].
    pub fn preferred_quote(self, inner: &str) -> u8 {
        oxc_formatter_core::spec::preferred_quote(inner, self.quote_style.as_byte())
    }
}

impl FormatOptions for MarkdownFormatOptions {
    fn indent_style(&self) -> IndentStyle {
        self.indent_style
    }

    fn indent_width(&self) -> IndentWidth {
        self.indent_width
    }

    fn line_width(&self) -> LineWidth {
        self.line_width
    }

    fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    fn apply_core(&mut self, core: CoreFormatOptions) {
        self.indent_style = core.indent_style;
        self.indent_width = core.indent_width;
        self.line_width = core.line_width;
        self.line_ending = core.line_ending;
    }
}
