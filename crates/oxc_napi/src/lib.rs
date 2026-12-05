mod comment;
mod error;
mod js_reg_exp;
mod source;

pub use comment::*;
pub use error::*;
pub use js_reg_exp::*;
pub use source::NapiSource;

use oxc_ast::{CommentKind, ast::Program};
use oxc_ast_visit::utf8_to_utf16::Utf8ToUtf16;
use oxc_span::{SourceType, UnknownExtension};
use oxc_syntax::module_record::ModuleRecord;

/// Convert spans to UTF-16
pub fn convert_utf8_to_utf16(
    source_text: &str,
    program: &mut Program,
    module_record: &mut ModuleRecord,
    errors: &mut [OxcError],
) -> Vec<Comment> {
    let span_converter = Utf8ToUtf16::new(source_text);
    span_converter.convert_program(program);

    // Convert comments
    let mut offset_converter = span_converter.converter();
    let comments = program
        .comments
        .iter()
        .map(|comment| {
            let value = comment.content_span().source_text(source_text).to_string();
            let mut span = comment.span;
            if let Some(converter) = offset_converter.as_mut() {
                converter.convert_span(&mut span);
            }
            Comment {
                r#type: match comment.kind {
                    CommentKind::Line | CommentKind::HtmlOpen | CommentKind::HtmlClose => {
                        String::from("Line")
                    }
                    CommentKind::SingleLineBlock | CommentKind::MultiLineBlock => {
                        String::from("Block")
                    }
                },
                value,
                start: span.start,
                end: span.end,
            }
        })
        .collect::<Vec<_>>();

    // Convert spans in module record to UTF-16
    span_converter.convert_module_record(module_record);

    // Convert spans in errors to UTF-16
    if let Some(mut converter) = span_converter.converter() {
        for error in errors {
            for label in &mut error.labels {
                converter.convert_offset(&mut label.start);
                converter.convert_offset(&mut label.end);
            }
        }
    }

    comments
}

/// Get the [`SourceType`] to parse a file as, from the `lang` and `sourceType` options,
/// and the file extension of `filename`.
///
/// Returns the [`SourceType`], and the [`UnknownExtension`] error if the source type could
/// not be determined from `lang` or the file extension of `filename` (in which case the
/// default [`SourceType`] is returned, so behavior is unchanged for callers which
/// ignore the error).
pub fn get_source_type(
    filename: &str,
    lang: Option<&str>,
    source_type: Option<&str>,
) -> (SourceType, Option<UnknownExtension>) {
    // When `lang` is specified, use unambiguous module kind to match the behavior of
    // `SourceType::from_path` for .js/.jsx/.ts/.tsx extensions.
    let (ty, unknown_extension) = match lang {
        Some("js") => (SourceType::unambiguous(), None),
        Some("jsx") => (SourceType::unambiguous().with_jsx(true), None),
        Some("ts") => (SourceType::unambiguous().with_typescript(true), None),
        Some("tsx") => (SourceType::unambiguous().with_typescript(true).with_jsx(true), None),
        Some("dts") => (SourceType::d_ts(), None),
        _ => match SourceType::from_path(filename) {
            Ok(ty) => (ty, None),
            Err(err) => (SourceType::default(), Some(err)),
        },
    };
    let ty = match source_type {
        Some("script") => ty.with_script(true),
        Some("module") => ty.with_module(true),
        Some("commonjs") => ty.with_commonjs(true),
        Some("unambiguous") => ty.with_unambiguous(true),
        _ => ty,
    };
    (ty, unknown_extension)
}
