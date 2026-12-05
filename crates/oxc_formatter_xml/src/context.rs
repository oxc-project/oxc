use oxc_formatter_core::FormatContext;
use oxc_xml_parser::ast::Root;

use crate::options::XmlFormatOptions;

/// Formatting context for XML.
pub struct XmlFormatContext<'a> {
    options: XmlFormatOptions,
    root: &'a Root<'a>,
    source: &'a str,
}

impl<'a> XmlFormatContext<'a> {
    pub fn new(options: XmlFormatOptions, root: &'a Root<'a>, source: &'a str) -> Self {
        Self { options, root, source }
    }

    /// The AST, with the arena lifetime so it outlives borrows of the formatter.
    pub fn root(&self) -> &'a Root<'a> {
        self.root
    }

    /// The source the AST's spans index into, with the arena lifetime.
    pub fn source(&self) -> &'a str {
        self.source
    }
}

impl FormatContext for XmlFormatContext<'_> {
    type Options = XmlFormatOptions;

    fn options(&self) -> &Self::Options {
        &self.options
    }

    fn source_code(&self) -> &str {
        self.source
    }
}
