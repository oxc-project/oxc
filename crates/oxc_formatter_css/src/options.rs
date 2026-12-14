use oxc_formatter_core::{
    CoreFormatOptions, FormatOptions, IndentStyle, IndentWidth, LineEnding, LineWidth,
};

/// CSS dialect variant.
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub enum CssVariant {
    /// Prettier's `parser: css` equivalent.
    #[default]
    Css,
    /// Prettier's `parser: scss` equivalent.
    Scss,
    /// Prettier's `parser: less` equivalent.
    Less,
}

impl CssVariant {
    pub(crate) fn to_css_syntax(self) -> oxc_css_parser::Syntax {
        match self {
            Self::Css => oxc_css_parser::Syntax::Css,
            Self::Scss => oxc_css_parser::Syntax::Scss,
            Self::Less => oxc_css_parser::Syntax::Less,
        }
    }
}

/// Format options for CSS/SCSS/Less.
///
/// Prettier's CSS languages consume the shared layout options plus
/// `singleQuote` and `trailingComma` (SCSS maps only).
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub struct CssFormatOptions {
    pub indent_style: IndentStyle,
    pub indent_width: IndentWidth,
    pub line_width: LineWidth,
    pub line_ending: LineEnding,
    pub variant: CssVariant,
    // Used by: CSS, SCSS, Less
    pub quote_style: QuoteStyle,
    // Used by: SCSS
    pub trailing_commas: TrailingCommas,
    // Used by: CSS, SCSS, Less
    //
    // NOTE: Only the activation bit lives here.
    // The detailed Tailwind settings (config|stylesheet path, preserve-whitespace|duplicates, etc) are consumed by
    // the host-supplied sorter (`prettier-plugin-tailwindcss/sorter` on the JS side)
    // and travel separately via the host(Oxfmt)'s options payload, not through this struct.
    // `oxc_formatter_css` only needs to know whether to collect `@apply` classes.
    pub sort_tailwindcss: bool,
}

impl CssFormatOptions {
    /// Whether a trailing comma may follow the last item of a multi-line
    /// SCSS map, per [`Self::trailing_commas`].
    pub fn allow_trailing_comma(self) -> bool {
        matches!(self.trailing_commas, TrailingCommas::Always)
    }

    /// The quote byte (`b'"'` / `b'\''`) to enclose a string literal whose body is `inner`
    /// (the content between the quotes), per Prettier's `getPreferredQuote`:
    /// see [`oxc_formatter_core::spec::preferred_quote`].
    pub fn preferred_quote(&self, inner: &str) -> u8 {
        oxc_formatter_core::spec::preferred_quote(inner, self.quote_style.as_byte())
    }
}

/// The preferred quote for string literals.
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

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Double => "\"",
            Self::Single => "'",
        }
    }
}

/// Whether to print a trailing comma after the last item of a multi-line
/// SCSS map (the only CSS construct Prettier's `trailingComma` reaches).
///
/// Mirrors Prettier's `trailingComma`, but the `all`/`es5` distinction is
/// dead for CSS (`shouldPrintTrailingComma` only checks "not none"),
/// so both collapse into `Always`.
#[derive(Clone, Copy, Default, Debug, Eq, Hash, PartialEq)]
pub enum TrailingCommas {
    /// Trailing comma where valid. Maps from Prettier `all`/`es5`.
    #[default]
    Always,
    /// No trailing comma. Maps from Prettier `none`.
    Never,
}

impl FormatOptions for CssFormatOptions {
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
