use oxc_allocator::Allocator;
use oxc_diagnostics::OxcDiagnostic;
use oxc_formatter_core::{
    Document, EmbeddedIr, Format, FormatSession, FormatState, Formatted, Formatter, InputKind,
    builders::{hard_line_break, text},
    spec::split_bom,
    write,
};
use oxc_xml_parser::{Parser, ast::Root};

use crate::{
    context::XmlFormatContext,
    options::XmlFormatOptions,
    print::{self, XmlFormatter},
};

/// Parse `source_text` and build its formatter IR.
///
/// # Errors
/// Returns an [`OxcDiagnostic`] when the parser reports broken structure.
pub fn format<'a>(
    allocator: &'a Allocator,
    source_text: &str,
    options: XmlFormatOptions,
) -> Result<Formatted<'a, XmlFormatContext<'a>>, OxcDiagnostic> {
    format_with_session(
        &FormatSession::new(allocator, InputKind::PhysicalFile),
        source_text,
        options,
    )
}

/// Like [`format()`], but on a caller-supplied [`FormatSession`] (the host's services).
///
/// # Errors
/// Same as [`format()`].
pub fn format_with_session<'a>(
    session: &FormatSession<'a>,
    source_text: &str,
    options: XmlFormatOptions,
) -> Result<Formatted<'a, XmlFormatContext<'a>>, OxcDiagnostic> {
    debug_assert!(
        session.input_kind() == InputKind::PhysicalFile,
        "format_with_session is the physical-root entry; embedded inputs go through format_to_ir"
    );
    let parsed = parse_for_format(session.allocator(), source_text, &options)?;

    let context = XmlFormatContext::new(options, parsed.root, parsed.source);
    let session = session.with_new_tailwind_scope();
    let mut state = FormatState::new_with_session(context, session.clone());
    // About one element per two source bytes in the printed IR is plenty; the floor avoids early regrowth.
    let capacity = (parsed.source.len() * 3 / 4).max(1024);
    let mut buffer = Formatter::with_capacity(capacity, &mut state);

    write!(&mut buffer, FormatXmlRoot { parsed: &parsed });

    let elements = buffer.into_vec();
    let context = state.into_context();

    let ir = Document::new(elements, session.take_sorted_tailwind_classes());

    Ok(Formatted::new(ir, context))
}

/// [`parse_for_format`] output: the AST, plus the envelope [`format()`] prints around it.
pub struct ParsedXml<'a> {
    pub root: &'a Root<'a>,
    /// The arena source every span indexes into, with every line break a `\n`.
    pub source: &'a str,
    has_bom: bool,
}

/// Parse `source_text` the way the formatter does, for callers that inspect the AST.
///
/// [`format()`] goes through this too. Owns the BOM split and the line-break normalization
/// (Prettier turns every `\r\n` and `\r` into `\n` before it parses).
///
/// # Errors
/// Same as [`format()`].
pub fn parse_for_format<'a>(
    allocator: &'a Allocator,
    source_text: &str,
    _options: &XmlFormatOptions,
) -> Result<ParsedXml<'a>, OxcDiagnostic> {
    let (has_bom, stripped) = split_bom(source_text);
    parse_root(allocator, stripped, has_bom).map_err(|mut err| {
        oxc_formatter_core::rebase_labels(&mut err.labels, source_text, stripped);
        err
    })
}

/// Parse `source_text` and build the formatter IR for embedding into another formatter's document:
/// it allocates from the session's arena and emits neither a BOM nor the final newline.
///
/// # Errors
/// Same as [`format()`].
pub fn format_to_ir<'a>(
    session: &FormatSession<'a>,
    source_text: &str,
    options: XmlFormatOptions,
) -> Result<EmbeddedIr<'a>, OxcDiagnostic> {
    let allocator = session.allocator();
    let parsed = parse_root(allocator, source_text, false)?;

    let context = XmlFormatContext::new(options, parsed.root, parsed.source);
    let mut state = FormatState::new_with_session(context, session.clone());
    let mut buffer = Formatter::new(&mut state);

    write!(&mut buffer, FormatXmlEmbedded);

    Ok(EmbeddedIr { ir: buffer.into_vec() })
}

fn parse_root<'a>(
    allocator: &'a Allocator,
    source_text: &str,
    has_bom: bool,
) -> Result<ParsedXml<'a>, OxcDiagnostic> {
    // The printer slices verbatim text from the source, and the IR forbids `\r`.
    let source: &'a str =
        allocator.alloc_str(&oxc_formatter_core::normalize_newlines(source_text, ['\r']));
    let root = Parser::new(allocator, source).parse().map_err(|diagnostic| {
        let mut err = OxcDiagnostic::error(format!("Syntax error: {diagnostic}"))
            .with_label(oxc_span::Span::new(diagnostic.span.start, diagnostic.span.end));
        oxc_formatter_core::restore_crlf_labels(&mut err.labels, source_text);
        err
    })?;
    Ok(ParsedXml { root: allocator.alloc(root), source, has_bom })
}

/// Emits the BOM, the document and the final newline.
struct FormatXmlRoot<'b, 'a> {
    parsed: &'b ParsedXml<'a>,
}

impl<'a> Format<'a, XmlFormatContext<'a>> for FormatXmlRoot<'_, 'a> {
    fn fmt(&self, f: &mut XmlFormatter<'_, 'a>) {
        if self.parsed.has_bom {
            write!(f, text("\u{feff}"));
        }
        print::write_document(f);
        write!(f, hard_line_break());
    }
}

/// Emits the document only.
struct FormatXmlEmbedded;

impl<'a> Format<'a, XmlFormatContext<'a>> for FormatXmlEmbedded {
    fn fmt(&self, f: &mut XmlFormatter<'_, 'a>) {
        print::write_document(f);
    }
}
