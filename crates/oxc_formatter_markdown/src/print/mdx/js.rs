//! JavaScript, formatted by the session's dispatcher; as written with none.
//!
//! - Between blocks: over as many lines as it needs.
//!   Not right after a list, a blockquote or a footnote definition with no blank line between: its second line would be their text
//! - In text: on one line, if it is on one in the source and still is when formatted.
//!   Another one prints as written (`raw.rs`), and is only parsed
//!
//! The later lines of a template literal or a comment print from the container's column (`source.rs`), not the current indention.
//! So the dispatched code has them as they print: with the 2 columns MDX takes off (`raw::literal_line`), at the root as in the source.
//!
//! Where an expression ends depends on it being JavaScript, so a syntax error is the document's.

use oxc_allocator::{ArenaVec, StringBuilder};
use oxc_diagnostics::OxcDiagnostic;
use oxc_formatter_core::{
    DispatchRequest, DispatchResponse, Document, FormatElement, FormatOptions, FormatSession,
    Group, InputKind, PrintWidth, SourceRun, Tag, map_labels,
};
use oxc_markdown_parser::{Span, ast::MdxExpression};

use super::{
    super::{MarkdownFormatter, write_verbatim},
    raw::{RawLines, expression_lines, literal_line},
};

/// Parent→child context for JavaScript dispatched from MDX: what the code is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsInMdx {
    /// `{a}` in text or between blocks.
    Child,
    /// An attribute's value (`a={b}`).
    Attribute,
    /// A spread attribute's argument, after its `...`.
    Spread,
    /// No code, only whitespace and comments (`{/* a */}`).
    Empty,
    /// A block of `import` and `export` statements.
    /// The dispatcher must not sort its imports: a comment moved to its start would make a paragraph of it.
    Esm,
}

struct Code<'a> {
    part: JsInMdx,
    text: &'a str,
    /// Where `text` starts in what `runs` covers: after a spread's dots.
    start: u32,
    /// Where what is between the braces is in the source.
    runs: Vec<SourceRun>,
}

fn source_run(at: usize, span: Span) -> SourceRun {
    let at = u32::try_from(at).unwrap_or(u32::MAX);
    SourceRun { at, src: span.start, len: span.end - span.start }
}

impl<'a> Code<'a> {
    /// `None`: it is not one to format, or an error.
    fn new(
        expression: &MdxExpression<'_>,
        part: JsInMdx,
        f: &MarkdownFormatter<'_, 'a>,
    ) -> Option<Self> {
        let context = f.context();
        let mut runs = Vec::new();
        let text = if expression.pieces.len() == 1 || context.mdx().frame.get().has_whole_lines() {
            let span = Span::new(expression.span.start + 1, expression.span.end - 1);
            runs.push(source_run(0, span));
            // As it is in the source: the lines of a template literal print at the left edge, and have to be the same there
            context.slice(span)
        } else {
            let mut out = StringBuilder::new_in(f.allocator());
            let source = context.source_text().as_str();
            for (i, piece) in expression.code_pieces(source).enumerate() {
                let (indent, line) = if i == 0 {
                    ("", context.slice(piece.span))
                } else {
                    out.push('\n');
                    literal_line(piece.span, f)
                };
                out.push_str(indent);
                runs.push(source_run(out.len(), piece.span));
                out.push_str(line);
            }
            out.into_str()
        };

        let code = skip_trivia(text);
        if part != JsInMdx::Spread {
            let is_empty = part == JsInMdx::Child && code.is_empty();
            let part = if is_empty { JsInMdx::Empty } else { part };
            return Some(Self { part, text, start: 0, runs });
        }
        let Some(argument) = code.strip_prefix("...") else {
            let span = oxc_span::Span::new(expression.span.start, expression.span.end);
            context.mdx().set_error(
                OxcDiagnostic::error("Expected a spread (`{...a}`) as an attribute")
                    .with_label(span),
            );
            return None;
        };
        // A comment before the dots or a comma after the argument is no part of it: rare, as written
        let ends_in_comma =
            argument.rmatch_indices(',').any(|(at, _)| skip_trivia(&argument[at + 1..]).is_empty());
        if ends_in_comma || code.len() != text.trim_start().len() {
            return None;
        }
        let start = u32::try_from(text.len() - argument.len()).unwrap_or(u32::MAX);
        Some(Self { part, text: argument, start, runs })
    }

    fn dispatch(
        &self,
        session: &FormatSession<'a>,
        f: &MarkdownFormatter<'_, 'a>,
    ) -> Option<ArenaVec<'a, FormatElement<'a>>> {
        // MDX takes 2 columns off the lines of a template literal in braces, which a formatter of what it holds does not know of
        let session = if self.part == JsInMdx::Esm {
            session.clone()
        } else {
            session.without_embedded_languages()
        };
        let response = session.dispatch(DispatchRequest {
            language: "jsx",
            text: self.text,
            input_kind: InputKind::Fragment,
            parent_context: Some(&self.part),
            preformatted: None,
            host_language: true,
        });
        match response {
            Ok(DispatchResponse::Formatted(embedded)) => Some(embedded.ir),
            Ok(DispatchResponse::SyntaxError(mut error)) => {
                map_labels(&mut error.labels, |offset| {
                    SourceRun::nearest_source(&self.runs, self.start + offset)
                });
                f.context().mdx().set_error(error);
                None
            }
            Ok(DispatchResponse::PreserveOriginal) | Err(_) => None,
        }
    }

    /// The whole expression.
    fn dispatch_in_braces(
        &self,
        session: &FormatSession<'a>,
        f: &MarkdownFormatter<'_, 'a>,
    ) -> Option<ArenaVec<'a, FormatElement<'a>>> {
        let ir = self.dispatch(session, f)?;
        let open = if self.part == JsInMdx::Spread { "{..." } else { "{" };
        let mut elements = ArenaVec::with_capacity_in(ir.len() + 5, &f.allocator());
        elements.push(FormatElement::Tag(Tag::StartGroup(Group::new())));
        elements.push(FormatElement::token(open));
        elements.extend(ir);
        // A line comment JavaScript defers to the end of its line ends before the `}`
        elements.push(FormatElement::LineSuffixBoundary { ends_line: false });
        elements.push(FormatElement::token("}"));
        elements.push(FormatElement::Tag(Tag::EndGroup));
        Some(elements)
    }
}

/// `code` past the whitespace and comments it starts with.
fn skip_trivia(mut code: &str) -> &str {
    loop {
        code = code.trim_start();
        code = if let Some(comment) = code.strip_prefix("/*") {
            comment.split_once("*/").map_or("", |(_, rest)| rest)
        } else if let Some(comment) = code.strip_prefix("//") {
            comment.split_once('\n').map_or("", |(_, rest)| rest)
        } else {
            return code;
        };
    }
}

/// An expression that can go over lines. `None`: it prints as written.
pub fn format_lines<'a>(
    expression: &MdxExpression<'_>,
    part: JsInMdx,
    f: &MarkdownFormatter<'_, 'a>,
) -> Option<ArenaVec<'a, FormatElement<'a>>> {
    Code::new(expression, part, f)?.dispatch_in_braces(f.session(), f)
}

/// An expression on one line, formatted if it stays on it.
pub fn one_line<'a>(
    expression: &MdxExpression<'_>,
    part: JsInMdx,
    f: &MarkdownFormatter<'_, 'a>,
) -> &'a str {
    let start = expression.span.start;
    let cache = &f.context().mdx().one_line;
    if let Some(printed) = cache.borrow().get(&start) {
        return printed;
    }
    let printed =
        print_one_line(expression, part, f).unwrap_or_else(|| f.context().slice(expression.span));
    cache.borrow_mut().insert(start, printed);
    printed
}

fn print_one_line<'a>(
    expression: &MdxExpression<'_>,
    part: JsInMdx,
    f: &MarkdownFormatter<'_, 'a>,
) -> Option<&'a str> {
    let code = Code::new(expression, part, f)?;
    // Printed here, so its Tailwind classes are sorted here too
    let session = f.session().with_new_tailwind_scope();
    let ir = code.dispatch_in_braces(&session, f)?;
    let options = f.options().as_print_options().with_print_width(PrintWidth::new(u32::MAX));
    let printed = Document::new(ir, session.take_sorted_tailwind_classes())
        .print(code.text.len(), options)
        .ok()?;
    let printed = printed.as_code();
    (!printed.contains(['\n', '\r'])).then(|| f.allocator().alloc_str(printed))
}

/// `expression` prints as written: it still has to be one.
pub fn check(expression: &MdxExpression<'_>, part: JsInMdx, f: &MarkdownFormatter<'_, '_>) {
    if let Some(code) = Code::new(expression, part, f) {
        // Its classes do not print
        code.dispatch(&f.session().with_new_tailwind_scope(), f);
    }
}

/// An expression outside of a tag that is over several lines, as written.
pub fn raw_lines<'a>(
    expression: &MdxExpression<'_>,
    anchor: u32,
    f: &MarkdownFormatter<'_, 'a>,
) -> RawLines<'a> {
    check(expression, JsInMdx::Child, f);
    expression_lines(expression, anchor, f)
}

pub fn write_esm(span: Span, f: &mut MarkdownFormatter<'_, '_>) {
    let text = f.context().slice(span);
    let runs = vec![source_run(0, span)];
    let code = Code { part: JsInMdx::Esm, text, start: 0, runs };
    match code.dispatch(f.session(), f) {
        Some(ir) => f.write_elements(ir),
        None => write_verbatim(span, f),
    }
}
