#![cfg_attr(not(all(target_pointer_width = "64", target_endian = "little")), expect(dead_code))]

use rustc_hash::FxHashMap;

use oxc::{
    allocator::{Allocator, ArenaVec, Box, FromIn},
    ast::ast::{Comment, Program},
    diagnostics::{LabeledSpan, NamedSource, OxcDiagnostic, Severity},
    span::Span,
    syntax::module_record::{DynamicImport, ExportEntry, ImportEntry, ModuleRecord, NameSpan},
};
use oxc_ast_macros::ast;
use oxc_estree::ESTree;
use oxc_str::Str;

/// The main struct containing all deserializable data in raw transfer.
#[ast]
#[generate_derive(ESTree)]
#[estree(no_type, no_ts_def)]
pub struct RawTransferData<'a> {
    pub program: Program<'a>,
    pub comments: ArenaVec<'a, Comment>,
    pub module: EcmaScriptModule<'a>,
    pub errors: ArenaVec<'a, Error<'a>>,
}

/// Metadata written to end of buffer.
///
/// Duplicated as `RawTransferMetadata2` in `crates/oxc_linter/src/lib.rs`.
/// Any changes made here also need to be made there.
/// `oxc_ast_tools` checks that the 2 copies are identical.
#[ast]
pub struct RawTransferMetadata {
    /// Offset of `RawTransferData` within buffer.
    pub data_offset: u32,
    /// `true` if AST is TypeScript.
    pub is_ts: bool,
    /// This field always contains `false` in parser. It's only used in linter.
    pub is_jsx: bool,
    /// This field always contains `false` in parser. It's only used in linter.
    pub has_bom: bool,
    /// Offset of lexer `Token`s within buffer.
    pub tokens_offset: u32,
    /// Number of lexer `Token`s.
    pub tokens_len: u32,
}

impl RawTransferMetadata {
    pub fn new(data_offset: u32, is_ts: bool, tokens_offset: u32, tokens_len: u32) -> Self {
        Self { data_offset, is_ts, is_jsx: false, has_bom: false, tokens_offset, tokens_len }
    }
}

// Errors.
//
// These types and the `From` / `FromIn` impls mirror the implementation in `types.rs`
// and `crates/oxc_napi/src/lib.rs`.
// Only difference is that these versions of the types are arena-allocated.

#[ast]
#[generate_derive(ESTree)]
#[estree(no_type, no_ts_def)]
pub struct Error<'a> {
    pub severity: ErrorSeverity,
    pub message: Str<'a>,
    pub labels: ArenaVec<'a, ErrorLabel<'a>>,
    pub help_message: Option<Str<'a>>,
    pub codeframe: Str<'a>,
    pub code: Option<Box<'a, ErrorCode<'a>>>,
}

impl<'a> Error<'a> {
    pub(crate) fn from_diagnostics_in(
        diagnostics: impl IntoIterator<Item = OxcDiagnostic>,
        source_text: &str,
        filename: &str,
        allocator: &'a Allocator,
    ) -> ArenaVec<'a, Self> {
        let named_source = NamedSource::new(filename, source_text);

        ArenaVec::from_iter_in(
            diagnostics
                .into_iter()
                .map(|diagnostic| Self::from_diagnostic_in(diagnostic, &named_source, allocator)),
            &allocator,
        )
    }

    fn from_diagnostic_in(
        diagnostic: OxcDiagnostic,
        named_source: &NamedSource<&str, &str>,
        allocator: &'a Allocator,
    ) -> Self {
        let labels = ArenaVec::from_iter_in(
            diagnostic.labels.iter().map(|label| ErrorLabel::from_in(label, allocator)),
            &allocator,
        );

        let severity = ErrorSeverity::from(diagnostic.severity);
        let message = Str::from_in(diagnostic.message.as_ref(), allocator);
        let help_message =
            diagnostic.help.as_ref().map(|help| Str::from_in(help.as_ref(), allocator));
        let code = diagnostic.code.is_some().then(|| {
            let scope = diagnostic.code.scope.as_deref().map(|s| Str::from_in(s, allocator));
            let name = diagnostic.code.number.as_deref().map(|s| Str::from_in(s, allocator));
            Box::new_in(ErrorCode { scope, name }, &allocator)
        });
        let rendered = diagnostic.render_with_source_code(named_source);
        let codeframe = Str::from_in(rendered.as_str(), allocator);

        #[expect(clippy::inconsistent_struct_constructor)] // `#[ast]` macro re-orders struct fields
        Self { severity, message, labels, help_message, codeframe, code }
    }
}

#[ast]
#[generate_derive(ESTree)]
#[estree(no_type, no_ts_def)]
pub struct ErrorCode<'a> {
    pub scope: Option<Str<'a>>,
    pub name: Option<Str<'a>>,
}

#[ast]
#[derive(Clone, Copy)]
#[generate_derive(ESTree)]
#[estree(no_rename_variants, no_ts_def)]
pub enum ErrorSeverity {
    Error = 0,
    Warning = 1,
    Advice = 2,
}

impl From<Severity> for ErrorSeverity {
    fn from(value: Severity) -> Self {
        match value {
            Severity::Error => Self::Error,
            Severity::Warning => Self::Warning,
            Severity::Advice => Self::Advice,
        }
    }
}

#[ast]
#[generate_derive(ESTree)]
#[estree(no_type, no_ts_def)]
pub struct ErrorLabel<'a> {
    pub message: Option<Str<'a>>,
    pub span: Span,
}

impl<'a> FromIn<'a, &LabeledSpan> for ErrorLabel<'a> {
    fn from_in(label: &LabeledSpan, allocator: &'a Allocator) -> Self {
        Self {
            message: label.label().map(|message| Str::from_in(message, allocator)),
            span: Span::sized(label.offset(), label.len()),
        }
    }
}

// Module record.
//
// These types and the `From` impl mirror the implementation in `types.rs` and `convert.rs`.
// However, a lot of the data can be left as is, because it's already in the arena,
// and that's what raw transfer needs - unlike the other implementation which requires owned types.
// In particular, there's no need to copy or convert the many `Str`s in `ModuleRecord`.

#[ast]
#[generate_derive(ESTree)]
#[estree(no_type, no_ts_def)]
pub struct EcmaScriptModule<'a> {
    /// Has ESM syntax.
    ///
    /// i.e. `import` and `export` statements, and `import.meta`.
    ///
    /// Dynamic imports `import('foo')` are ignored since they can be used in non-ESM files.
    pub has_module_syntax: bool,
    /// Import statements.
    pub static_imports: ArenaVec<'a, StaticImport<'a>>,
    /// Export statements.
    pub static_exports: ArenaVec<'a, StaticExport<'a>>,
    /// Dynamic import expressions.
    pub dynamic_imports: ArenaVec<'a, DynamicImport>,
    /// Span positions` of `import.meta`
    pub import_metas: ArenaVec<'a, Span>,
}

#[ast]
#[generate_derive(ESTree)]
#[estree(no_type, no_ts_def)]
pub struct StaticImport<'a> {
    /// Span of import statement.
    pub span: Span,
    /// Import source.
    ///
    /// ```js
    /// import { foo } from "mod";
    /// //                   ^^^
    /// ```
    pub module_request: NameSpan<'a>,
    /// Import specifiers.
    ///
    /// Empty for `import "mod"`.
    pub entries: ArenaVec<'a, ImportEntry<'a>>,
}

#[ast]
#[generate_derive(ESTree)]
#[estree(no_type, no_ts_def)]
pub struct StaticExport<'a> {
    pub span: Span,
    pub entries: ArenaVec<'a, ExportEntry<'a>>,
}

impl<'a> FromIn<'a, ModuleRecord<'a>> for EcmaScriptModule<'a> {
    fn from_in(record: ModuleRecord<'a>, allocator: &'a Allocator) -> Self {
        let static_imports =
            record.requested_modules.iter().flat_map(|(name, requested_modules)| {
                requested_modules.iter().filter(|m| m.is_import).map(|m| {
                    let entries = record
                        .import_entries
                        .iter()
                        .filter(|e| e.statement_span == m.statement_span)
                        .cloned();
                    let entries = ArenaVec::from_iter_in(entries, &allocator);

                    StaticImport {
                        span: m.statement_span,
                        module_request: NameSpan { name: *name, span: m.span },
                        entries,
                    }
                })
            });
        let mut static_imports = ArenaVec::from_iter_in(static_imports, &allocator);
        static_imports.sort_unstable_by_key(|e| e.span.start);

        let static_exports = record
            .local_export_entries
            .iter()
            .chain(&record.indirect_export_entries)
            .chain(&record.star_export_entries)
            .fold(FxHashMap::<Span, ArenaVec<'a, ExportEntry>>::default(), |mut acc, e| {
                acc.entry(e.statement_span)
                    .or_insert_with(|| ArenaVec::new_in(&allocator))
                    .push(e.clone());
                acc
            })
            .into_iter()
            .map(|(span, entries)| StaticExport { span, entries });
        let mut static_exports = ArenaVec::from_iter_in(static_exports, &allocator);
        static_exports.sort_unstable_by_key(|e| e.span.start);

        Self {
            has_module_syntax: record.has_module_syntax,
            static_imports,
            static_exports,
            dynamic_imports: record.dynamic_imports,
            import_metas: record.import_metas,
        }
    }
}
