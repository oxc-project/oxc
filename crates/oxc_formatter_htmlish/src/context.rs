use oxc_diagnostics::OxcDiagnostic;
use oxc_formatter_core::FormatContext;

use crate::{format::HtmlishEmbeddedIn, options::HtmlishFormatOptions, tree::Tree};

/// Formatting context for htmlish.
pub struct HtmlishFormatContext<'a> {
    options: HtmlishFormatOptions,
    tree: &'a Tree<'a>,
    embedded_in: Option<HtmlishEmbeddedIn>,
    /// The first syntax error in a part of the host's own language, which JS could not parse (Astro's frontmatter, `{}`):
    /// the format fails with it.
    syntax_error: Option<OxcDiagnostic>,
}

impl<'a> HtmlishFormatContext<'a> {
    pub fn new(
        options: HtmlishFormatOptions,
        tree: &'a Tree<'a>,
        embedded_in: Option<HtmlishEmbeddedIn>,
    ) -> Self {
        Self { options, tree, embedded_in, syntax_error: None }
    }

    /// Records `error`, unless one is already.
    pub fn set_syntax_error(&mut self, error: OxcDiagnostic) {
        self.syntax_error.get_or_insert(error);
    }

    pub fn take_syntax_error(&mut self) -> Option<OxcDiagnostic> {
        self.syntax_error.take()
    }

    pub fn embedded_in(&self) -> Option<HtmlishEmbeddedIn> {
        self.embedded_in
    }

    /// The preprocess table, with the arena lifetime so it outlives borrows of the formatter.
    pub fn tree(&self) -> &'a Tree<'a> {
        self.tree
    }
}

impl FormatContext for HtmlishFormatContext<'_> {
    type Options = HtmlishFormatOptions;

    fn options(&self) -> &Self::Options {
        &self.options
    }

    fn source_code(&self) -> &str {
        self.tree.source()
    }
}
