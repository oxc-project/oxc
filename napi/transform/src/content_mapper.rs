use std::{mem, path::Path};

use napi_derive::napi;

use oxc::{
    CompilerInterface,
    allocator::Allocator,
    ast_visit::utf8_to_utf16::Utf8ToUtf16,
    codegen::{Codegen, CodegenOptions, CommentOptions},
    diagnostics::{Diagnostics, OxcDiagnostic},
    isolated_declarations::{
        IsolatedDeclarations, IsolatedDeclarationsOptions as OxcIsolatedDeclarationsOptions,
    },
    parser::Source,
    span::Span,
};
use oxc_content_mapper::{
    MappedFile, MappedOutput, MapperDiagnostic, MapperDirectives, PositionEncoding, SpanFeatures,
    SpanKind, SpanMapping, TransformResult,
};
use oxc_napi::OxcError;

use crate::{
    TransformOptions, TransformResult as OxcTransformResult, remapper::SourceMapRemapper,
    transformer::Compiler,
};

/// What a TypeScript content mapper returns for one file, with UTF-16 offsets.
///
/// This is the `TransformResult` of the content mapper protocol, so a mapper's result can be
/// passed as it is. Fields that are not listed here are ignored.
///
/// See <https://github.com/microsoft/TypeScript/blob/main/docs/content_mappers/impl_content_mappers.md>
#[napi(object)]
pub struct ContentMapperResult {
    /// TypeScript or JavaScript generated from the original file.
    pub text: String,
    /// Syntax of `text`, such as `.ts`.
    pub extension: String,
    /// `[virtualStart, virtualLength, originalStart, originalLength, kind, features?]` tuples.
    #[napi(ts_type = "ReadonlyArray<ReadonlyArray<number>> | null")]
    pub mappings: Option<Vec<Vec<u32>>>,
    /// Errors the mapper found in the original file.
    pub diagnostics: Option<Vec<ContentMapperDiagnostic>>,
    /// Further generated files. Declarations of them are not supported yet.
    #[napi(ts_type = "ReadonlyArray<ContentMapperSupplemental> | null")]
    pub supplemental: Option<Vec<ContentMapperSupplemental>>,
}

#[napi(object)]
pub struct ContentMapperDiagnostic {
    pub message_text: String,
    pub start: u32,
    pub length: u32,
    pub code: u32,
}

#[napi(object)]
pub struct ContentMapperSupplemental {
    pub text: String,
    pub extension: String,
}

#[napi(object)]
#[derive(Default)]
pub struct MappedIsolatedDeclarationsOptions {
    /// See {@link IsolatedDeclarationsOptions.stripInternal}.
    ///
    /// Default: `false`
    pub strip_internal: Option<bool>,
}

#[napi(object)]
pub struct MappedIsolatedDeclarationsResult {
    pub code: String,
    /// Errors with UTF-16 positions in the original file. An error in code that only the mapper wrote has
    /// no labels.
    pub errors: Vec<OxcError>,
}

/// Generate a declaration file for a file of another language, such as Svelte or Astro, from the
/// result of its TypeScript content mapper.
///
/// The mapper must write explicit types for everything it exports. Some do so only when their
/// `isolatedDeclarations` compiler option is on.
///
/// @param filename - Name of the original file.
/// @param sourceText - Source code of the original file.
/// @param mapped - What the content mapper returned for `sourceText`.
/// @param options - See {@link MappedIsolatedDeclarationsOptions}.
/// @returns The declaration code, and any errors with positions in the original file.
/// @throws If `mapped` violates the content mapper protocol.
/// @experimental
#[napi]
#[allow(clippy::needless_pass_by_value, clippy::missing_errors_doc, clippy::allow_attributes)]
pub fn mapped_isolated_declaration_sync(
    filename: String,
    source_text: String,
    mapped: ContentMapperResult,
    options: Option<MappedIsolatedDeclarationsOptions>,
) -> napi::Result<MappedIsolatedDeclarationsResult> {
    let has_supplemental = mapped.supplemental.as_ref().is_some_and(|files| !files.is_empty());
    let file = MappedFile::new(to_transform_result(mapped)?, &source_text, PositionEncoding::Utf16)
        .map_err(|error| napi::Error::from_reason(error.to_string()))?;
    let source_type = file
        .source
        .source_type()
        .map_err(|error| napi::Error::from_reason(error.to_string()))?
        .with_typescript(true);

    let mut diagnostics = file.diagnostics;
    if has_supplemental {
        diagnostics.push(OxcDiagnostic::error(
            "Supplemental files of a content mapper are not supported, so types from them are missing.",
        ));
    }

    let allocator = Allocator::default();
    let parsed = Source::from_str(&file.source.text, source_type, &allocator).parse();
    let declarations = IsolatedDeclarations::new(
        &allocator,
        OxcIsolatedDeclarationsOptions {
            strip_internal: options.unwrap_or_default().strip_internal.unwrap_or_default(),
        },
    )
    .build(&parsed.program);
    let code = Codegen::new()
        .with_options(CodegenOptions {
            comments: CommentOptions { jsdoc: true, ..CommentOptions::disabled() },
            ..CodegenOptions::default()
        })
        .build(&declarations.program)
        .code;

    let mut generated = Diagnostics::default();
    generated.extend(parsed.diagnostics);
    generated.extend(declarations.diagnostics);
    diagnostics.extend(file.source.map_diagnostics(generated));

    let errors = to_errors(&filename, &source_text, diagnostics);
    Ok(MappedIsolatedDeclarationsResult { code, errors })
}

/// Transform a file of another language, such as Vue or Svelte, from the runtime code that its
/// compiler generated.
///
/// `mapped` has the format of a TypeScript content mapper's result, but its text must be code to
/// run. What a content mapper returns for type checking is not: it leaves out templates.
///
/// @param filename - Name of the original file.
/// @param sourceText - Source code of the original file.
/// @param mapped - Runtime code generated from `sourceText`. `supplemental` files, such as styles,
///   are left to the caller.
/// @param options - Transformation options. `mapped.extension` replaces `lang` and `sourceType`.
/// @returns The transformed code, with source maps and errors for the original file.
/// @throws If `mapped` violates the content mapper protocol.
/// @experimental
#[napi]
#[allow(clippy::needless_pass_by_value, clippy::missing_errors_doc, clippy::allow_attributes)]
pub fn mapped_transform_sync(
    filename: String,
    source_text: String,
    mapped: ContentMapperResult,
    options: Option<TransformOptions>,
) -> napi::Result<OxcTransformResult> {
    let file = MappedFile::new(to_transform_result(mapped)?, &source_text, PositionEncoding::Utf16)
        .map_err(|error| napi::Error::from_reason(error.to_string()))?;
    let source_type =
        file.source.source_type().map_err(|error| napi::Error::from_reason(error.to_string()))?;

    let mut compiler = match Compiler::new(options) {
        Ok(compiler) => compiler,
        Err(errors) => return Ok(OxcTransformResult::from_options_errors(&errors)),
    };
    compiler.remapper = Some(SourceMapRemapper::new(
        &filename,
        &source_text,
        &file.source.text,
        file.source.span_map.clone(),
    ));

    let allocator = Allocator::default();
    let source = Source::from_str(&file.source.text, source_type, &allocator);
    compiler.compile_source(source, Path::new(&filename));

    let mut diagnostics = file.diagnostics;
    diagnostics.extend(file.source.map_diagnostics(mem::take(&mut compiler.errors)));
    let errors = to_errors(&filename, &source_text, diagnostics);
    Ok(compiler.into_result(errors))
}

/// Report `diagnostics` of the original file with UTF-16 positions.
fn to_errors(filename: &str, source_text: &str, diagnostics: Diagnostics) -> Vec<OxcError> {
    let mut errors = OxcError::from_diagnostics(filename, source_text, diagnostics);
    if let Some(mut converter) = Utf8ToUtf16::new(source_text).converter() {
        for label in errors.iter_mut().flat_map(|error| &mut error.labels) {
            converter.convert_offset(&mut label.start);
            converter.convert_offset(&mut label.end);
        }
    }
    errors
}

fn to_transform_result(mapped: ContentMapperResult) -> napi::Result<TransformResult> {
    let mappings = mapped
        .mappings
        .unwrap_or_default()
        .iter()
        .map(|tuple| to_span_mapping(tuple))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| napi::Error::from_reason("Content mapper returned a malformed mapping"))?;
    let diagnostics = mapped
        .diagnostics
        .unwrap_or_default()
        .into_iter()
        .map(|d| MapperDiagnostic {
            message_text: d.message_text,
            start: d.start,
            length: d.length,
            code: d.code,
        })
        .collect();
    Ok(TransformResult {
        output: MappedOutput {
            text: mapped.text,
            extension: mapped.extension,
            mappings,
            diagnostic_directives: MapperDirectives::default(),
        },
        diagnostics,
        supplemental: vec![],
    })
}

fn to_span_mapping(tuple: &[u32]) -> Option<SpanMapping> {
    let &[virtual_start, virtual_length, original_start, original_length, kind, ..] = tuple else {
        return None;
    };
    Some(SpanMapping {
        virtual_span: Span::new(virtual_start, virtual_start.checked_add(virtual_length)?),
        original_span: Span::new(original_start, original_start.checked_add(original_length)?),
        kind: match kind {
            0 => SpanKind::Verbatim,
            1 => SpanKind::Atom,
            2 => SpanKind::Alias,
            _ => return None,
        },
        // Only language services read features.
        features: SpanFeatures::all(),
    })
}
