// NOTE: `inline_always`: Intentional on `FormatWith::fmt` / `FormatOnce::fmt` hot-path dispatch
#![allow(clippy::inline_always)]

mod ast_nodes;
#[cfg(feature = "detect_code_removal")]
mod detect_code_removal;
mod embed_context;
mod formatter;
mod ir_transform;
mod options;
mod parentheses;
mod print;
mod source_text;
mod utils;

use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_diagnostics::{LabeledSpan, OxcDiagnostic};
use oxc_formatter_core::{
    EmbeddedError, EmbeddedIr, FormatSession, Formatted, InputKind, Preformatted,
};
use oxc_parser::{ParseOptions, ParserReturn};

// Internal only AST-wrapping IR primitives.
// External call-sites use the `Source`-in `format` and `format_with_session`,
// the text-in `format_to_ir`, or the special-purpose AST-in `format_program`.
pub(crate) use crate::ast_nodes::{AstNode, AstNodes};
pub use crate::embed_context::{
    CssInJsTemplate, ExpressionLayout, ExpressionRoot, HostSequence, HtmlInJsTemplate,
    JsEmbeddedIn, JsRoot, JsxMarkup, MarkdownInJsTemplate, ParamsParens, ProgramLayout,
    ProgramSemicolons,
};
// `JsFormatContext` is public solely as the type parameter of the returned `Formatted`;
// its methods are not part of the public contract.
pub use crate::formatter::JsFormatContext;
pub use crate::ir_transform::options::*;
pub use crate::options::*;
#[cfg(feature = "detect_code_removal")]
pub use detect_code_removal::detect_code_removal;
// Types in the public API, re-exported so that callers do not need to depend on their crates
pub use oxc_parser::Source;
pub use oxc_span::SourceType;
// Re-export the language-agnostic formatting macros from `oxc_formatter_core` so existing
// `crate::write!` / `crate::format_args!` / `crate::best_fitting!`
// call-sites in `oxc_formatter` continue to work without changes.
pub(crate) use oxc_formatter_core::{best_fitting, format_args, write};
// Internal-only re-exports so crate-local `use crate::Format;` continues to work
// without leaking these IR primitives in the public API.
pub(crate) use oxc_formatter_core::Format;

use self::formatter::prelude::tag::Label;

/// Return value of [`format()`] and [`format_with_session()`].
///
/// Not a plain `Result` like the other formatters return,
/// because these consume the [`Source`] instead of borrowing the source text.
pub struct FormatReturn<'a> {
    /// The source text.
    /// Parsing consumes the [`Source`], so this is how the caller gets it back,
    /// e.g. to render the error against, or to compare with the formatted code.
    ///
    /// Empty if the source could not be parsed at all (not valid UTF-8, or too long).
    pub source_text: &'a str,
    /// The formatted program, or the first parse error.
    /// For now, any parse diagnostic is an error, even when the parser could recover.
    pub result: Result<Formatted<'a, JsFormatContext<'a>>, OxcDiagnostic>,
}

/// Format an entire JS/TS program from a [`Source`], `Source`-in entry point.
///
/// `source` is parsed in place, without copying the source text.
/// Its [`SourceType`] is the source type to parse as, with JSX enabled for JavaScript source types
/// (see [`parse_for_format`]).
///
/// The source text is returned along with the formatted program, or the error.
/// See [`FormatReturn`].
pub fn format(source: Source<'_>, options: JsFormatOptions) -> FormatReturn<'_> {
    // Compatibility wrapper: a service-less `PhysicalFile` session,
    // so embedded languages stay as-is.
    // Hosts that install services (oxfmt) use [`format_with_session`].
    let session = FormatSession::new(source.allocator(), InputKind::PhysicalFile);
    format_with_session(&session, source, options)
}

/// Like [`format()`], but on a caller-supplied [`FormatSession`] -
/// the root whose session carries the host's `SessionServices`
/// (embedded dispatch, string embedding, Tailwind sorting).
pub fn format_with_session<'a>(
    session: &FormatSession<'a>,
    source: Source<'a>,
    options: JsFormatOptions,
) -> FormatReturn<'a> {
    let (source_text, program) = parse(source);
    let result = program.map(|program| format_program_with_session(session, program, options));
    FormatReturn { source_text, result }
}

/// Parse `source_text` and build the IR for embedding into another formatter's document
/// (dispatcher path, e.g. a `js` code fence in Markdown, an `onclick` value, Vue's `{{ }}` and directive values).
///
/// Unlike [`format_with_session`], this:
/// - allocates from the session's shared arena and `GroupId` space, so the IR lives as long as the parent's document
/// - leaves the Tailwind classes unsorted (the parent sorts them in its own batch)
/// - emits neither a BOM nor the trailing newline
///
/// `source_text` is the part of the host's document as written; it is wrapped here to parse as `root` says.
/// An expression's may end in the host's own text ([`ExpressionRoot::host_suffix`]), split off first and printed after the root.
/// `embedded_in` is what the host does with the code, for the rules that keep what it reads of it.
/// `preformatted` is the host's syntax the code masks, and the IR of its markup, formatted first, each for the JSX element or attribute starting at its offset
/// (Astro's `{a && <b>…</b>}` as `{a && <x/>}`); `None` for a host with none (see `print/embedded/host_markup.rs`).
///
/// # Errors
/// [`EmbeddedError::Syntax`]: the first parse error.
/// [`EmbeddedError::Unformattable`]: the parse errors are TypeScript grammar errors the parser reads past (`(a?: T = 1)`), the code is not the one `root` names,
/// a comment would not print (`v-slot="/* c */"` has no params to attach it to), the host's text is not one line at its end or a line comment ends the code before it,
/// or, for a host that inlines the code ([`JsEmbeddedIn::inlines_code`]), it ends in a line comment without a line break after it
/// or is a top-level sequence in no parens, or a part of `preformatted` would be lost (neither written nor printed as written), or a node printed as written would print masked.
pub fn format_to_ir<'a>(
    session: &FormatSession<'a>,
    source_text: &str,
    source_type: SourceType,
    mut options: JsFormatOptions,
    root: JsRoot,
    embedded_in: JsEmbeddedIn,
    preformatted: Option<Preformatted<'a>>,
) -> Result<EmbeddedIr<'a>, EmbeddedError> {
    let allocator = session.allocator();

    // The code, and the host's text it ends in, if any
    let (source_text, host_suffix) = print::split_host_suffix(source_text, root)?;
    let host_suffix = allocator.alloc_str(host_suffix);

    // Fast path: a name, about half of a Vue template's values, prints as written with no parse (`FormatName`)
    if let Some(content) = print::FormatName::new(allocator, source_text, root, host_suffix) {
        let js_context = JsFormatContext::new(content.name, source_type, &[], options);
        let (ir, _) = formatter::build_ir(
            js_context,
            session,
            oxc_formatter_core::Arguments::new(&[oxc_formatter_core::Argument::new(&content)]),
        );
        return Ok(EmbeddedIr { ir });
    }

    let (prefix, suffix) = print::root_wrapper(root);
    let wrapped = Source::from_strs([prefix, source_text, suffix], source_type, allocator);
    let ret = parse_for_format(wrapped);
    // A TypeScript grammar error the parser reads past (`(a?: T = 1)`) is one tsc reports from its checker and emits anyway:
    // a host that only strips types (Svelte) compiles the code, so it prints as written, where a syntax error fails
    let typescript_grammar_only = !ret.fatal_error
        && ret.program.source_type.is_typescript()
        && ret.diagnostics.iter().all(|err| err.code.scope.as_deref() == Some("TS"));
    // Its labels moved into `source_text`, clamped to it (`(a +⏎)` fails at the wrapper's `)`)
    if let Some(mut err) = ret.diagnostics.into_iter().next() {
        let prefix_len = u32::try_from(prefix.len()).unwrap_or(0);
        let len = u32::try_from(source_text.len()).unwrap_or(u32::MAX);
        let clamp = |offset: u32| offset.saturating_sub(prefix_len).min(len);
        for label in &mut err.labels {
            let span = label.span();
            let span = Span::new(clamp(span.start), clamp(span.end));
            let text = label.label().map(str::to_string);
            *label = if label.primary() {
                LabeledSpan::new_primary_with_span(text, span)
            } else {
                LabeledSpan::new_with_span(text, span)
            };
        }
        return Err(if typescript_grammar_only {
            EmbeddedError::Unformattable(err)
        } else {
            EmbeddedError::Syntax(err)
        });
    }
    let program = &*allocator.alloc(ret.program);
    let ends_in_line_comment = print::check_root(
        program,
        prefix.len()..prefix.len() + source_text.len(),
        root,
        embedded_in,
    )?;

    // A template language's host rejects a trailing comma in a call's arguments and an arrow's params (Angular's `f(a,)`, see `JsEmbeddedIn::template_expressions_only`):
    // `es5` prints them but there
    if embedded_in.template_expressions_only && options.trailing_commas == TrailingCommas::All {
        options.trailing_commas = TrailingCommas::Es5;
    }
    let mut js_context =
        JsFormatContext::new(program.source_text, program.source_type, &program.comments, options);
    js_context.set_embedded_in(embedded_in);
    if let Some(preformatted) = preformatted {
        // Its offsets are the code's: the program's less the wrapper's start
        let shift = u32::try_from(prefix.len()).unwrap_or(0);
        js_context.set_host_text(formatter::HostText::new(preformatted, shift));
    }

    let node = AstNode::new(program, AstNodes::Dummy());
    let content =
        print::FormatRoot { program: &node, root, ends_in_line_comment, suffix: host_suffix };
    let (ir, js_context) = formatter::build_ir(
        js_context,
        session,
        oxc_formatter_core::Arguments::new(&[oxc_formatter_core::Argument::new(&content)]),
    );

    // Losing a comment is worse than leaving the code as written
    if !js_context.comments().unprinted_comments().is_empty() {
        return Err(OxcDiagnostic::error("Some comments in the code were not printed").into());
    }
    if js_context.host_text().is_some_and(formatter::HostText::lost) {
        return Err(OxcDiagnostic::error("The host's markup would be lost, or print masked").into());
    }
    Ok(EmbeddedIr { ir })
}

/// Format an already-parsed program, special-purpose AST-in entry point.
///
/// Most callers want [`format()`] (`Source`-in).
/// This skips parsing and is meant for cases that already hold a `Program`.
/// e.g. perf/allocation measurement that isolates formatting from parsing, or error-tolerant harnesses.
///
/// The `program` MUST be parsed via [`parse_for_format`] (formatter parse options + JSX enabling),
/// the formatter may panic on the wrong parse options.
/// No parse happens here, so there is no error to return.
pub fn format_program<'a>(
    allocator: &'a Allocator,
    program: &'a Program<'a>,
    options: JsFormatOptions,
) -> Formatted<'a, JsFormatContext<'a>> {
    format_program_with_session(
        &FormatSession::new(allocator, InputKind::PhysicalFile),
        program,
        options,
    )
}

/// Shared AST-in funnel for [`format_with_session`] / [`format_program`].
fn format_program_with_session<'a>(
    session: &FormatSession<'a>,
    program: &'a Program<'a>,
    options: JsFormatOptions,
) -> Formatted<'a, JsFormatContext<'a>> {
    let node = AstNode::new(program, AstNodes::Dummy());
    // The only site that invokes the IR `formatter::format`
    let context =
        JsFormatContext::new(program.source_text, program.source_type, &program.comments, options);
    formatter::format(
        context,
        session,
        oxc_formatter_core::Arguments::new(&[oxc_formatter_core::Argument::new(&node)]),
    )
}

/// Parse `source` the way the formatter requires, for AST-in callers of [`format_program`].
///
/// Applies the formatter's parse options and JSX enabling, exactly as [`format()`] does internally,
/// so a program fed to [`format_program`] matches the [`format()`] path.
/// Use this when you need to control parse-error handling
/// or isolate parsing from formatting (perf/allocation measurement, error-tolerant harnesses).
/// Inspect the returned `ParserReturn` (`errors` / `fatal_error`) and pass `&ret.program` to [`format_program`].
pub fn parse_for_format(mut source: Source<'_>) -> ParserReturn<'_> {
    // Always enable JSX for JavaScript source types (no syntax conflict)
    let source_type = source.source_type();
    if source_type.is_javascript() {
        source.set_source_type(source_type.with_jsx(true));
    }

    let options = ParseOptions {
        parse_regular_expression: false, // the formatter doesn't need regexes parsed
        allow_return_outside_function: true, // accept all syntax the formatter may be handed
        allow_v8_intrinsics: true,
        preserve_parens: false, // MUST be false: the formatter panics otherwise
        // The formatter does not use `Ident` hashes, but `detect_code_removal` runs semantic
        // analysis on this AST, and semantic requires hashed `Ident`s.
        enable_ident_hashes: cfg!(feature = "detect_code_removal"),
    };
    source.parse_with_options(options)
}

/// Parse `source` and promote the `Program` to the arena lifetime.
///
/// Returns the source text, and the `Program` or the first parse error.
/// The source text is returned in both cases, because parsing consumes the `Source`.
///
/// NOTE: Reject ANY parse diagnostic, not only `fatal_error`: we format valid code only, by design.
/// A recovered AST may be an unfaithful "fix" of the source
/// (e.g. invalid modifiers are reported but not all of them are representable),
/// so formatting it can silently rewrite what the user wrote.
/// Prettier instead formats invalid inputs through parser recovery, which also hides the error from the user;
fn parse(source: Source<'_>) -> (&str, Result<&Program<'_>, OxcDiagnostic>) {
    let allocator = source.allocator();
    let ret = parse_for_format(source);
    let source_text = ret.program.source_text;
    let program = match ret.diagnostics.into_iter().next() {
        Some(err) => Err(err),
        None => Ok(&*allocator.alloc(ret.program)),
    };
    (source_text, program)
}

// ---

#[derive(Copy, Clone, Debug)]
pub(crate) enum JsLabels {
    MemberChain,
    /// For `ir_transform/sort_imports`
    ImportDeclaration,
    /// For `ir_transform/sort_imports`
    /// Wraps a single emitted comment so the transform can identify it without
    /// inspecting element shape (which varies by comment kind / `jsdoc` formatting).
    /// Also suppresses internal line breaks for multi-line block comments.
    Comment,
}

impl Label for JsLabels {
    fn id(&self) -> u32 {
        *self as u32
    }

    fn debug_name(&self) -> &'static str {
        match self {
            Self::MemberChain => "MemberChain",
            Self::ImportDeclaration => "ImportDeclaration",
            Self::Comment => "Comment",
        }
    }
}
