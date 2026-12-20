use crate::{Document, FormatContext, FormatOptions, PrintResult, Printed};

#[derive(Debug)]
pub struct Formatted<'a, C> {
    document: Document<'a>,
    context: C,
}

impl<'a, C> Formatted<'a, C> {
    pub fn new(document: Document<'a>, context: C) -> Self {
        Self { document, context }
    }

    /// Returns the formatted document.
    pub fn document(&self) -> &Document<'a> {
        &self.document
    }

    /// Consumes `self` and returns the document, for consumers that use the IR directly, such as Prettier Doc conversion.
    ///
    /// Group expansion is left to the consumer, as [`Self::print`] leaves it to the printer, which decides it per group.
    /// A Prettier Doc gets a `break-parent` for each element that expands its group, which Prettier propagates itself.
    pub fn into_final_document(self) -> Document<'a> {
        self.document
    }
}

impl<C: FormatContext> Formatted<'_, C> {
    /// Prints the formatted document to a string.
    ///
    /// # Errors
    /// Returns `PrintError` if the document contains invalid structure.
    pub fn print(self) -> PrintResult<Printed> {
        let print_options = self.context.options().as_print_options();
        let source_size_hint = self.context.source_code().len();
        self.document.print(source_size_hint, print_options)
    }
}
