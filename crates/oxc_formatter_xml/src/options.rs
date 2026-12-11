use oxc_formatter_core::{
    CoreFormatOptions, FormatOptions, IndentStyle, IndentWidth, LineEnding, LineWidth,
};

/// Which whitespace in content is significant. Mirrors `xmlWhitespaceSensitivity`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum WhitespaceSensitivity {
    /// All whitespace is significant: text and whitespace print as written.
    #[default]
    Strict,
    /// Whitespace inside text nodes is significant; whitespace between elements is not.
    Preserve,
    /// No whitespace is significant: text is re-flowed and children go on their own lines.
    Ignore,
}

/// How attribute values are quoted. Mirrors `xmlQuoteAttributes`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum QuoteAttributes {
    /// As written.
    #[default]
    Preserve,
    /// `'value'`, with `'` inside written as `&apos;`.
    Single,
    /// `"value"`, with `"` inside written as `&quot;`.
    Double,
}

/// Format options for XML.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct XmlFormatOptions {
    pub indent_style: IndentStyle,
    pub indent_width: IndentWidth,
    pub line_width: LineWidth,
    pub line_ending: LineEnding,
    /// Mirrors `xmlWhitespaceSensitivity`.
    pub whitespace_sensitivity: WhitespaceSensitivity,
    /// A space before `/>`. Mirrors `xmlSelfClosingSpace` (default on).
    pub self_closing_space: bool,
    /// Order attributes by key, `xmlns` first. Mirrors `xmlSortAttributesByKey`.
    pub sort_attributes_by_key: bool,
    /// Mirrors `xmlQuoteAttributes`.
    pub quote_attributes: QuoteAttributes,
    /// Put the `>` of a multi-line start tag at the end of the last line. Mirrors `bracketSameLine`.
    pub bracket_same_line: bool,
    /// Mirrors `singleAttributePerLine`.
    pub single_attribute_per_line: bool,
}

impl Default for XmlFormatOptions {
    fn default() -> Self {
        Self {
            indent_style: IndentStyle::default(),
            indent_width: IndentWidth::default(),
            line_width: LineWidth::default(),
            line_ending: LineEnding::default(),
            whitespace_sensitivity: WhitespaceSensitivity::default(),
            self_closing_space: true,
            sort_attributes_by_key: false,
            quote_attributes: QuoteAttributes::default(),
            bracket_same_line: false,
            single_attribute_per_line: false,
        }
    }
}

impl FormatOptions for XmlFormatOptions {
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
