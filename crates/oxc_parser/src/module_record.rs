use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::{Allocator, ArenaVec};
use oxc_ast::ast::*;
use oxc_data_structures::buffered_vec::BufferedVec;
use oxc_diagnostics::OxcDiagnostic;
use oxc_ecmascript::BoundNames;
use oxc_span::{GetSpan, Span};
use oxc_syntax::module_record::*;

use crate::diagnostics;

#[derive(Clone, Copy)]
enum DefaultExportKind<'a> {
    Local,
    MaybeReexport(Str<'a>),
    Indirect,
    Skipped,
}

/// Tracks JavaScript duplicate-export syntax errors on the heap when `build_module_record` is
/// disabled, keeping the AST arena untouched (zero arena allocations).
#[derive(Default)]
struct JsExportChecker<'a> {
    bindings: FxHashMap<Str<'a>, Span>,
    duplicated: Vec<NameSpan<'a>>,
    first_default: Option<(Span, DefaultExportKind<'a>)>,
    extra_defaults: Vec<(Span, DefaultExportKind<'a>)>,
}

impl<'a> JsExportChecker<'a> {
    fn add_binding(&mut self, name: Str<'a>, span: Span) {
        if let Some(old_span) = self.bindings.insert(name, span) {
            self.duplicated.push(NameSpan::new(name, old_span));
        }
    }

    fn push_default(&mut self, span: Span, kind: DefaultExportKind<'a>) {
        if self.first_default.is_none() {
            self.first_default = Some((span, kind));
        } else {
            self.extra_defaults.push((span, kind));
        }
    }

    fn record_specifier(&mut self, name: Str<'a>, span: Span, default_kind: DefaultExportKind<'a>) {
        self.add_binding(name, span);
        if name == "default" {
            self.push_default(span, default_kind);
        }
    }

    fn append(&mut self, other: Self) {
        let mut bindings: Vec<_> = other
            .bindings
            .into_iter()
            .chain(other.duplicated.into_iter().map(|b| (b.name, b.span)))
            .collect();
        bindings.sort_unstable_by_key(|(_, span)| span.start);
        for (name, span) in bindings {
            self.add_binding(name, span);
        }
        if let Some((span, kind)) = other.first_default {
            self.push_default(span, kind);
            for (span, kind) in other.extra_defaults {
                self.push_default(span, kind);
            }
        }
    }

    fn into_errors(self, program: &Program<'a>) -> Vec<OxcDiagnostic> {
        let mut errors = Vec::new();
        for name_span in &self.duplicated {
            errors.push(diagnostics::duplicate_export(
                &name_span.name,
                name_span.span,
                self.bindings[&name_span.name],
            ));
        }
        if !self.extra_defaults.is_empty() {
            errors.push(Self::duplicate_default_error(
                program,
                self.first_default,
                self.extra_defaults,
            ));
        }
        errors
    }

    #[cold]
    fn duplicate_default_error(
        program: &Program<'a>,
        first_default: Option<(Span, DefaultExportKind<'a>)>,
        extra_defaults: Vec<(Span, DefaultExportKind<'a>)>,
    ) -> OxcDiagnostic {
        let mut imported_locals = FxHashSet::default();
        for stmt in &program.body {
            if let Statement::ImportDeclaration(decl) = stmt
                && decl.source.value.as_str().is_some()
                && let Some(specifiers) = &decl.specifiers
            {
                for specifier in specifiers {
                    imported_locals.insert(Str::from(specifier.local().name));
                }
            }
        }
        let mut local_spans = Vec::new();
        let mut indirect_spans = Vec::new();
        let mut skipped_spans = Vec::new();
        for (span, kind) in first_default.into_iter().chain(extra_defaults) {
            match kind {
                DefaultExportKind::Local => local_spans.push(span),
                DefaultExportKind::MaybeReexport(local) => {
                    if imported_locals.contains(&local) {
                        indirect_spans.push(span);
                    } else {
                        local_spans.push(span);
                    }
                }
                DefaultExportKind::Indirect => indirect_spans.push(span),
                DefaultExportKind::Skipped => skipped_spans.push(span),
            }
        }
        local_spans.extend(indirect_spans);
        local_spans.extend(skipped_spans);
        diagnostics::duplicate_default_export(local_spans)
    }
}

pub struct ModuleRecordBuilder<'a> {
    allocator: &'a Allocator,
    source_type: SourceType,
    enabled: bool,
    module_record: ModuleRecord<'a>,
    import_entries: BufferedVec<ArenaVec<'a, ImportEntry<'a>>, 4>,
    dynamic_imports: BufferedVec<ArenaVec<'a, DynamicImport>, 4>,
    import_metas: BufferedVec<ArenaVec<'a, Span>, 4>,
    export_entries: BufferedVec<ArenaVec<'a, ExportEntry<'a>>, 4>,
    exported_bindings_duplicated: ArenaVec<'a, NameSpan<'a>>,
    /// `default` exports of declarations skipped because their module request is not UTF-8.
    /// They still count towards the duplicate default export check.
    skipped_default_exports: ArenaVec<'a, Span>,
    js_exports: JsExportChecker<'a>,
}

impl<'a> ModuleRecordBuilder<'a> {
    pub fn new(allocator: &'a Allocator, source_type: SourceType, enabled: bool) -> Self {
        Self {
            allocator,
            source_type,
            enabled,
            module_record: ModuleRecord::new(allocator),
            import_entries: BufferedVec::new(ArenaVec::new_in(&allocator)),
            dynamic_imports: BufferedVec::new(ArenaVec::new_in(&allocator)),
            import_metas: BufferedVec::new(ArenaVec::new_in(&allocator)),
            export_entries: BufferedVec::new(ArenaVec::new_in(&allocator)),
            exported_bindings_duplicated: ArenaVec::new_in(&allocator),
            skipped_default_exports: ArenaVec::new_in(&allocator),
            js_exports: JsExportChecker::default(),
        }
    }

    pub fn build(
        self,
        program: &Program<'a>,
    ) -> (Option<ModuleRecord<'a>>, bool, Vec<OxcDiagnostic>) {
        let Self {
            allocator,
            source_type,
            enabled,
            mut module_record,
            import_entries,
            dynamic_imports,
            import_metas,
            export_entries,
            exported_bindings_duplicated,
            skipped_default_exports,
            js_exports,
        } = self;

        let has_module_syntax = module_record.has_module_syntax;
        if !enabled {
            let errors = if source_type.is_typescript() {
                Vec::new()
            } else {
                js_exports.into_errors(program)
            };
            return (None, has_module_syntax, errors);
        }

        // The `ParseModule` algorithm requires `importedBoundNames` (import entries) to be
        // resolved before resolving export entries.
        module_record.import_entries = import_entries.into_vec();
        Self::resolve_export_entries(allocator, &mut module_record, export_entries.into_vec());
        let errors = Self::errors(
            source_type,
            &module_record,
            &exported_bindings_duplicated,
            &skipped_default_exports,
        );
        module_record.dynamic_imports = dynamic_imports.into_vec();
        module_record.import_metas = import_metas.into_vec();
        (Some(module_record), has_module_syntax, errors)
    }

    /// Returns true if the file contains module syntax (import/export declarations or import.meta).
    pub fn has_module_syntax(&self) -> bool {
        self.module_record.has_module_syntax
    }

    /// Number of dynamic imports recorded.
    pub fn dynamic_imports_len(&self) -> usize {
        self.dynamic_imports.len()
    }

    /// Number of `import.meta`s recorded.
    pub fn import_metas_len(&self) -> usize {
        self.import_metas.len()
    }

    /// Keep the first `dynamic_imports_len` dynamic imports and `import_metas_len` `import.meta`s.
    #[inline]
    pub fn truncate_expression_records(
        &mut self,
        dynamic_imports_len: usize,
        import_metas_len: usize,
    ) {
        self.dynamic_imports.truncate(dynamic_imports_len);
        self.import_metas.truncate(import_metas_len);
    }

    /// Remove the dynamic imports and `import.meta`s, and return them.
    pub fn take_expression_records(&mut self) -> (ArenaVec<'a, DynamicImport>, ArenaVec<'a, Span>) {
        let dynamic_imports = std::mem::replace(
            &mut self.dynamic_imports,
            BufferedVec::new(ArenaVec::new_in(&self.allocator)),
        );
        let import_metas = std::mem::replace(
            &mut self.import_metas,
            BufferedVec::new(ArenaVec::new_in(&self.allocator)),
        );
        (dynamic_imports.into_vec(), import_metas.into_vec())
    }

    pub fn add_dynamic_import(&mut self, dynamic_import: DynamicImport) {
        if self.enabled {
            self.dynamic_imports.push(dynamic_import);
        }
    }

    pub fn add_import_meta(&mut self, span: Span) {
        if self.enabled {
            self.import_metas.push(span);
        }
    }

    /// Add the records of `other`, which are of source after the source recorded in `self`.
    pub fn append(&mut self, other: Self) {
        let Self {
            module_record,
            import_entries,
            dynamic_imports,
            import_metas,
            export_entries,
            exported_bindings_duplicated,
            skipped_default_exports,
            js_exports,
            ..
        } = other;
        self.module_record.has_module_syntax |= module_record.has_module_syntax;
        if !self.enabled {
            if !self.source_type.is_typescript() {
                self.js_exports.append(js_exports);
            }
            return;
        }
        for (name, requested_modules) in module_record.requested_modules {
            self.module_record
                .requested_modules
                .entry(name)
                .or_insert_with(|| ArenaVec::new_in(&self.allocator))
                .extend(requested_modules);
        }
        for entry in import_entries {
            self.import_entries.push(entry);
        }
        for dynamic_import in dynamic_imports {
            self.dynamic_imports.push(dynamic_import);
        }
        for import_meta in import_metas {
            self.import_metas.push(import_meta);
        }
        for entry in export_entries {
            self.export_entries.push(entry);
        }
        // Add the bindings again in source order, the order they were first added in.
        let mut bindings = module_record
            .exported_bindings
            .into_iter()
            .chain(
                exported_bindings_duplicated
                    .into_iter()
                    .map(|binding| (binding.name, binding.span)),
            )
            .collect::<Vec<_>>();
        bindings.sort_unstable_by_key(|(_, span)| span.start);
        for (name, span) in bindings {
            self.add_export_binding(name, span);
        }
        self.skipped_default_exports.extend(skipped_default_exports);
    }

    fn errors(
        source_type: SourceType,
        module_record: &ModuleRecord<'a>,
        exported_bindings_duplicated: &[NameSpan<'a>],
        skipped_default_exports: &[Span],
    ) -> Vec<OxcDiagnostic> {
        let mut errors = vec![];

        // Skip checking for exports in TypeScript
        if !source_type.is_typescript() {
            // It is a Syntax Error if the ExportedNames of ModuleItemList contains any duplicate entries.
            for name_span in exported_bindings_duplicated {
                let old_span = module_record.exported_bindings[&name_span.name];
                errors.push(diagnostics::duplicate_export(
                    &name_span.name,
                    name_span.span,
                    old_span,
                ));
            }

            // Multiple default exports
            // `export default foo`
            // `export { default }`
            let default_exports = module_record
                .local_export_entries
                .iter()
                .filter_map(|export_entry| export_entry.export_name.default_export_span())
                .chain(
                    module_record
                        .indirect_export_entries
                        .iter()
                        .filter_map(|export_entry| export_entry.export_name.default_export_span()),
                )
                .chain(skipped_default_exports.iter().copied());
            if default_exports.clone().count() > 1 {
                errors.push(diagnostics::duplicate_default_export(default_exports.collect()));
            }
        }

        errors
    }

    fn add_module_request(&mut self, name: Str<'a>, requested_module: RequestedModule) {
        self.module_record
            .requested_modules
            .entry(name)
            .or_insert_with(|| ArenaVec::new_in(&self.allocator))
            .push(requested_module);
    }

    fn add_import_entry(&mut self, entry: ImportEntry<'a>) {
        self.import_entries.push(entry);
    }

    fn add_export_entry(&mut self, entry: ExportEntry<'a>) {
        self.export_entries.push(entry);
    }

    fn add_export_binding(&mut self, name: Str<'a>, span: Span) {
        if let Some(old_node) = self.module_record.exported_bindings.insert(name, span) {
            self.exported_bindings_duplicated.push(NameSpan::new(name, old_node));
        }
    }

    /// [ParseModule](https://tc39.es/ecma262/#sec-parsemodule)
    /// Step 10.
    fn resolve_export_entries(
        allocator: &'a Allocator,
        module_record: &mut ModuleRecord<'a>,
        mut export_entries: ArenaVec<'a, ExportEntry<'a>>,
    ) {
        if let Some(first) = export_entries.first() {
            let is_star = first.import_name.is_all_but_default();
            if export_entries.iter().all(|entry| {
                entry.module_request.is_some() && entry.import_name.is_all_but_default() == is_star
            }) {
                // Reuse the original buffer when every export has the same non-local destination.
                if is_star {
                    debug_assert!(export_entries.iter().all(|entry| entry.export_name.is_null()));
                    module_record.star_export_entries = export_entries;
                } else {
                    module_record.indirect_export_entries = export_entries;
                }
                return;
            }
        }

        // Retain local exports in their original buffer, avoiding a second arena allocation.
        // 10. For each ExportEntry Record ee of exportEntries, do
        export_entries.retain_mut(|entry| {
            // a. If ee.[[ModuleRequest]] is null, then
            if entry.module_request.is_none() {
                let ExportLocalName::Name(local_name) = &entry.local_name else {
                    // i. If ee.[[LocalName]] is not an element of importedBoundNames, then
                    // 1. Append ee to localExportEntries.
                    return true;
                };
                let Some(import) = module_record
                    .import_entries
                    .iter()
                    .find(|import| import.local_name.name == local_name.name)
                else {
                    // i. If ee.[[LocalName]] is not an element of importedBoundNames, then
                    // 1. Append ee to localExportEntries.
                    return true;
                };
                // ii. Else,
                // 1. Let ie be the element of importEntries whose [[LocalName]] is the same as ee.[[LocalName]].
                let import_name = match &import.import_name {
                    ImportImportName::Name(name) => ExportImportName::Name(name.clone()),
                    ImportImportName::Default(span) => ExportImportName::Name(NameSpan::new(
                        allocator.alloc_str("default").into(),
                        *span,
                    )),
                    ImportImportName::Source(span) => ExportImportName::Source(*span),
                    // ParseModule 10.a.ii.3: normalize to `export * as name from 'mod'`.
                    ImportImportName::NamespaceObject => ExportImportName::All,
                };
                // Append the ExportEntry Record { [[ModuleRequest]]: ie.[[ModuleRequest]], [[ImportName]]: ie.[[ImportName]], [[LocalName]]: null, [[ExportName]]: ee.[[ExportName]] }
                // to indirectExportEntries.
                entry.statement_span = import.statement_span;
                entry.module_request = Some(import.module_request.clone());
                entry.import_name = import_name;
                entry.local_name = ExportLocalName::default();
                entry.is_type |= import.is_type;
            }

            // b. Else if ee.[[ImportName]] is all-but-default, then
            if entry.import_name.is_all_but_default() {
                // i. Assert: ee.[[ExportName]] is null.
                debug_assert!(entry.export_name.is_null());
                module_record.star_export_entries.push(std::mem::take(entry));
            } else {
                // c. Else,
                // i. Append ee to indirectExportEntries.
                module_record.indirect_export_entries.push(std::mem::take(entry));
            }
            false
        });
        module_record.local_export_entries = export_entries;
    }

    pub fn visit_import_expression(&mut self, e: &ImportExpression<'a>) {
        if self.enabled {
            self.dynamic_imports
                .push(DynamicImport { span: e.span, module_request: e.source.span() });
        }
    }

    pub fn visit_import_meta(&mut self, span: Span) {
        self.module_record.has_module_syntax = true;
        if self.enabled {
            self.import_metas.push(span);
        }
    }

    pub fn visit_import_declaration(&mut self, decl: &ImportDeclaration<'a>) {
        self.module_record.has_module_syntax = true;
        if !self.enabled {
            return;
        }
        // Module records still require UTF-8 module specifiers. Keep other values in the AST only.
        let Some(source) = decl.source.value.as_str() else { return };
        let module_request = NameSpan::new(source.into(), decl.source.span);

        if let Some(specifiers) = &decl.specifiers {
            self.import_entries.reserve(specifiers.len());
            for specifier in specifiers {
                let local = specifier.local();
                let local_name = NameSpan::new(local.name.into(), local.span);
                let (import_name, is_type) = match specifier {
                    ImportDeclarationSpecifier::ImportSpecifier(specifier) => (
                        ImportImportName::Name(NameSpan::new(
                            specifier.imported.name(),
                            specifier.imported.span(),
                        )),
                        decl.import_kind.is_type() || specifier.import_kind.is_type(),
                    ),
                    ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => {
                        (ImportImportName::NamespaceObject, decl.import_kind.is_type())
                    }
                    ImportDeclarationSpecifier::ImportDefaultSpecifier(specifier) => {
                        let import_name = if decl.phase == Some(ImportPhase::Source) {
                            ImportImportName::Source(specifier.span)
                        } else {
                            ImportImportName::Default(specifier.span)
                        };
                        (import_name, decl.import_kind.is_type())
                    }
                };
                self.add_import_entry(ImportEntry {
                    statement_span: decl.span,
                    module_request: module_request.clone(),
                    import_name,
                    local_name,
                    is_type,
                });
            }
        }
        self.add_module_request(
            module_request.name,
            RequestedModule {
                statement_span: decl.span,
                span: module_request.span,
                is_type: decl.import_kind.is_type(),
                is_import: true,
            },
        );
    }

    pub fn visit_export_all_declaration(&mut self, decl: &ExportAllDeclaration<'a>) {
        self.module_record.has_module_syntax = true;
        if !self.enabled {
            if !self.source_type.is_typescript()
                && let Some(exported) = &decl.exported
            {
                let kind = if decl.source.value.as_str().is_some() {
                    DefaultExportKind::Indirect
                } else {
                    DefaultExportKind::Skipped
                };
                self.js_exports.record_specifier(exported.name(), exported.span(), kind);
            }
            return;
        }
        let exported = decl.exported.as_ref().map(|name| NameSpan::new(name.name(), name.span()));
        // The duplicate-export check does not depend on the module request,
        // so the exported name is registered before the request is examined.
        if let Some(exported) = &exported {
            self.add_export_binding(exported.name, exported.span);
        }
        // Module records still require UTF-8 module specifiers. Keep other values in the AST only.
        let Some(source) = decl.source.value.as_str() else {
            if let Some(exported) = exported.filter(|exported| exported.name == "default") {
                self.skipped_default_exports.push(exported.span);
            }
            return;
        };
        let module_request = NameSpan::new(source.into(), decl.source.span);
        self.add_export_entry(ExportEntry {
            statement_span: decl.span,
            span: decl.span,
            module_request: Some(module_request.clone()),
            import_name: if exported.is_some() {
                ExportImportName::All
            } else {
                ExportImportName::AllButDefault
            },
            export_name: exported.map_or(ExportExportName::Null, ExportExportName::Name),
            local_name: ExportLocalName::default(),
            is_type: decl.export_kind.is_type(),
        });
        self.add_module_request(
            module_request.name,
            RequestedModule {
                statement_span: decl.span,
                span: module_request.span,
                is_type: decl.export_kind.is_type(),
                is_import: false,
            },
        );
    }

    pub fn visit_export_default_declaration(
        &mut self,
        decl: &ExportDefaultDeclaration<'a>,
        default_keyword_span: Span,
    ) {
        self.module_record.has_module_syntax = true;
        if !self.enabled {
            if !self.source_type.is_typescript() {
                self.js_exports.push_default(default_keyword_span, DefaultExportKind::Local);
            }
            return;
        }
        let local_name = match &decl.declaration {
            ExportDefaultDeclarationKind::Identifier(ident) => {
                ExportLocalName::Default(NameSpan::new(ident.name.into(), ident.span))
            }
            ExportDefaultDeclarationKind::FunctionDeclaration(func) => {
                func.id.as_ref().map_or_else(
                    || ExportLocalName::Null,
                    |id| ExportLocalName::Name(NameSpan::new(id.name.into(), id.span)),
                )
            }
            ExportDefaultDeclarationKind::ClassDeclaration(class) => class.id.as_ref().map_or_else(
                || ExportLocalName::Null,
                |id| ExportLocalName::Name(NameSpan::new(id.name.into(), id.span)),
            ),
            ExportDefaultDeclarationKind::TSInterfaceDeclaration(t) => {
                ExportLocalName::Name(NameSpan::new(t.id.name.into(), t.id.span))
            }
            _ => ExportLocalName::Null,
        };
        let export_entry = ExportEntry {
            statement_span: decl.span,
            span: decl.declaration.span(),
            module_request: None,
            import_name: ExportImportName::default(),
            export_name: ExportExportName::Default(default_keyword_span),
            local_name,
            is_type: match &decl.declaration {
                ExportDefaultDeclarationKind::ClassDeclaration(class) => class.declare,
                _ => decl.is_typescript_syntax(),
            },
        };
        self.add_export_entry(export_entry);
    }

    pub fn visit_export_declaration(&mut self, decl: &ExportDeclaration<'a>) {
        self.module_record.has_module_syntax = true;
        if !self.enabled {
            if !self.source_type.is_typescript() {
                iter_binding_identifiers_of_declaration(&decl.declaration, &mut |ident| {
                    self.js_exports.add_binding(ident.name.into(), ident.span);
                });
            }
            return;
        }
        let export_kind = decl.export_kind();
        let declaration = &decl.declaration;
        iter_binding_identifiers_of_declaration(declaration, &mut |ident| {
            let export_name = ExportExportName::Name(NameSpan::new(ident.name.into(), ident.span));
            let local_name = ExportLocalName::Name(NameSpan::new(ident.name.into(), ident.span));
            let export_entry = ExportEntry {
                statement_span: decl.span,
                span: declaration.span(),
                module_request: None,
                import_name: ExportImportName::Null,
                export_name,
                local_name,
                is_type: export_kind.is_type(),
            };
            self.add_export_entry(export_entry);
            self.add_export_binding(ident.name.into(), ident.span);
        });
    }

    pub fn visit_export_named_declaration(&mut self, decl: &ExportNamedDeclaration<'a>) {
        self.module_record.has_module_syntax = true;
        if !self.enabled {
            if !self.source_type.is_typescript() {
                for specifier in &decl.specifiers {
                    self.js_exports.record_specifier(
                        specifier.exported.name(),
                        specifier.exported.span(),
                        DefaultExportKind::MaybeReexport(specifier.local.name()),
                    );
                }
            }
            return;
        }
        self.export_entries.reserve(decl.specifiers.len());
        for specifier in &decl.specifiers {
            let export_name = ExportExportName::Name(NameSpan::new(
                specifier.exported.name(),
                specifier.exported.span(),
            ));
            let export_entry = ExportEntry {
                statement_span: decl.span,
                span: specifier.span,
                module_request: None,
                import_name: ExportImportName::Null,
                export_name,
                local_name: ExportLocalName::Name(NameSpan::new(
                    specifier.local.name(),
                    specifier.local.span(),
                )),
                is_type: specifier.export_kind.is_type() || decl.export_kind.is_type(),
            };
            self.add_export_entry(export_entry);
            self.add_export_binding(specifier.exported.name(), specifier.exported.span());
        }
    }

    pub fn visit_export_from_declaration(&mut self, decl: &ExportFromDeclaration<'a>) {
        self.module_record.has_module_syntax = true;
        if !self.enabled {
            if !self.source_type.is_typescript() {
                let kind = if decl.source.value.as_str().is_some() {
                    DefaultExportKind::Indirect
                } else {
                    DefaultExportKind::Skipped
                };
                for specifier in &decl.specifiers {
                    self.js_exports.record_specifier(
                        specifier.exported.name(),
                        specifier.exported.span(),
                        kind,
                    );
                }
            }
            return;
        }
        // The duplicate-export check does not depend on the module request,
        // so exported names are registered before the request is examined.
        for specifier in &decl.specifiers {
            self.add_export_binding(specifier.exported.name(), specifier.exported.span());
        }
        // Module records still require UTF-8 module specifiers. Keep other values in the AST only.
        let Some(source) = decl.source.value.as_str() else {
            self.skipped_default_exports.extend(
                decl.specifiers
                    .iter()
                    .filter(|specifier| specifier.exported.name() == "default")
                    .map(|specifier| specifier.exported.span()),
            );
            return;
        };
        let module_request = NameSpan::new(source.into(), decl.source.span);
        self.add_module_request(
            module_request.name,
            RequestedModule {
                statement_span: decl.span,
                span: module_request.span,
                is_type: decl.export_kind.is_type(),
                is_import: false,
            },
        );

        self.export_entries.reserve(decl.specifiers.len());
        for specifier in &decl.specifiers {
            let export_name = ExportExportName::Name(NameSpan::new(
                specifier.exported.name(),
                specifier.exported.span(),
            ));
            let import_name = ExportImportName::Name(NameSpan::new(
                specifier.local.name(),
                specifier.local.span(),
            ));
            let export_entry = ExportEntry {
                statement_span: decl.span,
                span: specifier.span,
                module_request: Some(module_request.clone()),
                import_name,
                export_name,
                local_name: ExportLocalName::Null,
                is_type: specifier.export_kind.is_type() || decl.export_kind.is_type(),
            };
            self.add_export_entry(export_entry);
        }
    }

    pub fn set_module_syntax(&mut self) {
        self.module_record.has_module_syntax = true;
    }

    /// Forget module syntax that only a discarded parse has seen.
    pub fn unset_module_syntax(&mut self) {
        self.module_record.has_module_syntax = false;
    }
}

fn iter_binding_identifiers_of_declaration<'a, F>(decl: &Declaration<'a>, f: &mut F)
where
    F: FnMut(&BindingIdentifier<'a>),
{
    if let Declaration::VariableDeclaration(decl) = decl {
        decl.bound_names(f);
    } else if let Some(ident) = decl.id() {
        f(ident);
    }
}

#[cfg(test)]
mod module_record_tests {
    use oxc_allocator::Allocator;
    use oxc_span::{SourceType, Span};
    use oxc_syntax::module_record::*;

    use crate::{ParseOptions, Source};

    fn build<'a>(allocator: &'a Allocator, source_text: &str) -> ModuleRecord<'a> {
        let source_type = SourceType::ts();
        let ret = Source::from_str(source_text, source_type, allocator).parse();
        assert!(ret.diagnostics.is_empty());
        ret.module_record.unwrap()
    }

    // Table 55 gives examples of ImportEntry records fields used to represent the syntactic import forms:
    // `https://tc39.es/ecma262/#table-import-forms-mapping-to-importentry-records`

    #[test]
    fn import_default() {
        let allocator = Allocator::default();
        let module_record = build(&allocator, "import v from 'mod'");
        let import_entry = ImportEntry {
            statement_span: Span::new(0, 19),
            module_request: NameSpan::new("mod".into(), Span::new(14, 19)),
            import_name: ImportImportName::Default(Span::new(7, 8)),
            local_name: NameSpan::new("v".into(), Span::new(7, 8)),
            is_type: false,
        };
        assert_eq!(module_record.import_entries.len(), 1);
        assert_eq!(module_record.import_entries[0], import_entry);
    }

    #[test]
    fn import_namespace() {
        let allocator = Allocator::default();
        let module_record = build(&allocator, "import * as ns from 'mod'");
        let import_entry = ImportEntry {
            statement_span: Span::new(0, 25),
            module_request: NameSpan::new("mod".into(), Span::new(20, 25)),
            import_name: ImportImportName::NamespaceObject,
            local_name: NameSpan::new("ns".into(), Span::new(12, 14)),
            is_type: false,
        };
        assert_eq!(module_record.import_entries.len(), 1);
        assert_eq!(module_record.import_entries[0], import_entry);
    }

    #[test]
    fn import_specifier() {
        let allocator = Allocator::default();
        let module_record = build(&allocator, "import { x } from 'mod'");
        let import_entry = ImportEntry {
            statement_span: Span::new(0, 23),
            module_request: NameSpan::new("mod".into(), Span::new(18, 23)),
            import_name: ImportImportName::Name(NameSpan::new("x".into(), Span::new(9, 10))),
            local_name: NameSpan::new("x".into(), Span::new(9, 10)),
            is_type: false,
        };
        assert_eq!(module_record.import_entries.len(), 1);
        assert_eq!(module_record.import_entries[0], import_entry);
    }

    #[test]
    fn import_specifier_alias() {
        let allocator = Allocator::default();
        let module_record = build(&allocator, "import { x as v } from 'mod'");
        let import_entry = ImportEntry {
            statement_span: Span::new(0, 28),
            module_request: NameSpan::new("mod".into(), Span::new(23, 28)),
            import_name: ImportImportName::Name(NameSpan::new("x".into(), Span::new(9, 10))),
            local_name: NameSpan::new("v".into(), Span::new(14, 15)),
            is_type: false,
        };
        assert_eq!(module_record.import_entries.len(), 1);
        assert_eq!(module_record.import_entries[0], import_entry);
    }

    #[test]
    fn import_without_binding() {
        let allocator = Allocator::default();
        let module_record = build(&allocator, "import 'mod'");
        assert!(module_record.import_entries.is_empty());
    }

    // Table 57 gives examples of the ExportEntry record fields used to represent the syntactic export forms
    // `https://tc39.es/ecma262/#table-export-forms-mapping-to-exportentry-records`

    #[test]
    fn export_star() {
        // ExportDeclaration : export ExportFromClause FromClause ;
        // ExportFromClause : *
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export * from 'mod'");
        let export_entry = ExportEntry {
            statement_span: Span::new(0, 19),
            module_request: Some(NameSpan::new("mod".into(), Span::new(14, 19))),
            import_name: ExportImportName::AllButDefault,
            span: Span::new(0, 19),
            ..ExportEntry::default()
        };
        assert_eq!(module_record.star_export_entries.len(), 1);
        assert_eq!(module_record.star_export_entries[0], export_entry);
    }

    #[test]
    fn export_star_as_namespace() {
        // ExportDeclaration : export ExportFromClause FromClause ;
        // ExportFromClause : * as ModuleExportName
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export * as ns from 'mod'");
        let export_entry = ExportEntry {
            statement_span: Span::new(0, 25),
            module_request: Some(NameSpan::new("mod".into(), Span::new(20, 25))),
            import_name: ExportImportName::All,
            export_name: ExportExportName::Name(NameSpan::new("ns".into(), Span::new(12, 14))),
            span: Span::new(0, 25),
            ..ExportEntry::default()
        };
        assert_eq!(module_record.indirect_export_entries.len(), 1);
        assert_eq!(module_record.indirect_export_entries[0], export_entry);
    }

    #[test]
    fn named_exports() {
        // ExportDeclaration : export NamedExports ;
        // ExportSpecifier : ModuleExportName
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export { x }; var x");
        let export_entry = ExportEntry {
            statement_span: Span::new(0, 13),
            span: Span::new(9, 10),
            export_name: ExportExportName::Name(NameSpan::new("x".into(), Span::new(9, 10))),
            local_name: ExportLocalName::Name(NameSpan::new("x".into(), Span::new(9, 10))),
            ..ExportEntry::default()
        };
        assert_eq!(module_record.local_export_entries.len(), 1);
        assert_eq!(module_record.local_export_entries[0], export_entry);
    }

    #[test]
    fn named_exports_alias() {
        // ExportDeclaration : export NamedExports ;
        // ExportSpecifier : ModuleExportName as ModuleExportName
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export { x as v }; var x");
        let export_entry = ExportEntry {
            statement_span: Span::new(0, 18),
            span: Span::new(9, 15),
            export_name: ExportExportName::Name(NameSpan::new("v".into(), Span::new(14, 15))),
            local_name: ExportLocalName::Name(NameSpan::new("x".into(), Span::new(9, 10))),
            ..ExportEntry::default()
        };
        assert_eq!(module_record.local_export_entries.len(), 1);
        assert_eq!(module_record.local_export_entries[0], export_entry);
    }

    #[test]
    fn named_exports_from() {
        // ExportDeclaration : export ExportFromClause FromClause ;
        // ExportSpecifier : ModuleExportName
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export { x } from 'mod'");
        let export_entry = ExportEntry {
            statement_span: Span::new(0, 23),
            module_request: Some(NameSpan::new("mod".into(), Span::new(18, 23))),
            export_name: ExportExportName::Name(NameSpan::new("x".into(), Span::new(9, 10))),
            import_name: ExportImportName::Name(NameSpan::new("x".into(), Span::new(9, 10))),
            span: Span::new(9, 10),
            ..ExportEntry::default()
        };
        assert_eq!(module_record.indirect_export_entries.len(), 1);
        assert_eq!(module_record.indirect_export_entries[0], export_entry);
    }

    #[test]
    fn named_exports_alias_from() {
        // ExportDeclaration : export ExportFromClause FromClause ;
        // ExportSpecifier : ModuleExportName as ModuleExportName
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export { x as v } from 'mod'");
        let export_entry = ExportEntry {
            statement_span: Span::new(0, 28),
            module_request: Some(NameSpan::new("mod".into(), Span::new(23, 28))),
            export_name: ExportExportName::Name(NameSpan::new("v".into(), Span::new(14, 15))),
            import_name: ExportImportName::Name(NameSpan::new("x".into(), Span::new(9, 10))),
            span: Span::new(9, 15),
            ..ExportEntry::default()
        };
        assert_eq!(module_record.indirect_export_entries.len(), 1);
        assert_eq!(module_record.indirect_export_entries[0], export_entry);
    }

    #[test]
    fn export_declaration() {
        // ExportDeclaration : export VariableStatement
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export var v");
        let export_entry = ExportEntry {
            statement_span: Span::new(0, 12),
            export_name: ExportExportName::Name(NameSpan::new("v".into(), Span::new(11, 12))),
            local_name: ExportLocalName::Name(NameSpan::new("v".into(), Span::new(11, 12))),
            span: Span::new(7, 12),
            ..ExportEntry::default()
        };
        assert_eq!(module_record.local_export_entries.len(), 1);
        assert_eq!(module_record.local_export_entries[0], export_entry);
    }

    #[test]
    fn export_default_declaration() {
        // ExportDeclaration : export default HoistableDeclaration
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export default function f() {}");
        let export_entry = ExportEntry {
            statement_span: Span::new(0, 30),
            span: Span::new(15, 30),
            export_name: ExportExportName::Default(Span::new(7, 14)),
            local_name: ExportLocalName::Name(NameSpan::new("f".into(), Span::new(24, 25))),
            ..ExportEntry::default()
        };
        assert_eq!(module_record.local_export_entries.len(), 1);
        assert_eq!(module_record.local_export_entries[0], export_entry);
    }

    #[test]
    fn export_default_function_expression() {
        // ExportDeclaration : export default HoistableDeclaration
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export default function() {}");
        let export_entry = ExportEntry {
            statement_span: Span::new(0, 28),
            span: Span::new(15, 28),
            export_name: ExportExportName::Default(Span::new(7, 14)),
            local_name: ExportLocalName::Null,
            ..ExportEntry::default()
        };
        assert_eq!(module_record.local_export_entries.len(), 1);
        assert_eq!(module_record.local_export_entries[0], export_entry);
    }

    #[test]
    fn export_default_expression() {
        // ExportDeclaration : export default HoistableDeclaration
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export default 42");
        let export_entry = ExportEntry {
            statement_span: Span::new(0, 17),
            span: Span::new(15, 17),
            export_name: ExportExportName::Default(Span::new(7, 14)),
            local_name: ExportLocalName::Null,
            ..ExportEntry::default()
        };
        assert_eq!(module_record.local_export_entries.len(), 1);
        assert_eq!(module_record.local_export_entries[0], export_entry);
    }

    #[test]
    fn export_named_default() {
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export { default } from 'mod'");
        let export_entry = ExportEntry {
            statement_span: Span::new(0, 29),
            module_request: Some(NameSpan::new("mod".into(), Span::new(24, 29))),
            span: Span::new(9, 16),
            export_name: ExportExportName::Name(NameSpan::new("default".into(), Span::new(9, 16))),
            import_name: ExportImportName::Name(NameSpan::new("default".into(), Span::new(9, 16))),
            local_name: ExportLocalName::Null,
            ..ExportEntry::default()
        };
        assert_eq!(module_record.indirect_export_entries.len(), 1);
        assert_eq!(module_record.indirect_export_entries[0], export_entry);
    }

    #[test]
    fn reexport_imported_default() {
        for (source, exported) in [
            ("import d from 'mod'; export { d };", "d"),
            ("export { d as renamed }; import d from 'mod';", "renamed"),
            ("import d from 'mod'; export { d as default };", "default"),
        ] {
            let allocator = Allocator::default();
            let ret = Source::from_str(source, SourceType::mjs(), &allocator).parse();
            assert!(ret.diagnostics.is_empty());
            let module_record = ret.module_record.unwrap();
            assert!(module_record.local_export_entries.is_empty());
            assert_eq!(module_record.indirect_export_entries.len(), 1);
            let entry = &module_record.indirect_export_entries[0];
            let import_start = u32::try_from(source.find("import d").unwrap()).unwrap() + 7;
            assert_eq!(
                entry.import_name,
                ExportImportName::Name(NameSpan::new(
                    "default".into(),
                    Span::sized(import_start, 1),
                ))
            );
            let ExportExportName::Name(name) = &entry.export_name else { panic!() };
            assert_eq!(name.name, exported);
            assert_eq!(entry.module_request.as_ref().unwrap().name, "mod");
            assert!(matches!(entry.local_name, ExportLocalName::Null));
        }
    }

    #[test]
    fn reexported_import_preserves_type_only_flags() {
        let allocator = Allocator::default();
        for (source, is_type) in [
            ("import { T } from 'mod'; export { T };", false),
            ("import { T } from 'mod'; export type { T };", true),
            ("import { T } from 'mod'; export { type T };", true),
            ("import type { T } from 'mod'; export { T };", true),
            ("import { type T } from 'mod'; export { T };", true),
            ("import type { T } from 'mod'; export type { T };", true),
            ("import T from 'mod'; export type { T as default };", true),
        ] {
            let record = build(&allocator, source);
            assert!(record.local_export_entries.is_empty(), "{source}");
            assert_eq!(record.indirect_export_entries.len(), 1, "{source}");
            assert_eq!(record.indirect_export_entries[0].is_type, is_type, "{source}");
        }
    }

    #[test]
    fn reexported_namespace_is_indirect() {
        let allocator = Allocator::default();
        for (source, exported, is_type) in [
            ("import * as ns from 'mod'; export { ns };", "ns", false),
            ("export { ns as renamed }; import * as ns from 'mod';", "renamed", false),
            ("import * as ns from 'mod'; export { ns as default };", "default", false),
            ("import * as ns from 'mod'; export type { ns };", "ns", true),
            ("import * as ns from 'mod'; export { type ns };", "ns", true),
            ("import type * as ns from 'mod'; export { ns };", "ns", true),
        ] {
            let record = build(&allocator, source);
            assert!(record.local_export_entries.is_empty(), "{source}");
            assert_eq!(record.indirect_export_entries.len(), 1, "{source}");
            let import = &record.import_entries[0];
            let entry = &record.indirect_export_entries[0];
            assert_eq!(entry.statement_span, import.statement_span);
            assert_eq!(entry.module_request.as_ref(), Some(&import.module_request));
            assert_eq!(entry.import_name, ExportImportName::All);
            assert_eq!(entry.local_name, ExportLocalName::Null);
            let ExportExportName::Name(name) = &entry.export_name else { panic!() };
            assert_eq!(name.name, exported);
            assert_eq!(entry.is_type, is_type);
        }

        // A default export expression creates a local binding, unlike `export { ns as default }`.
        let record = build(&allocator, "import * as ns from 'mod'; export default ns;");
        assert_eq!(record.local_export_entries.len(), 1);
        assert!(record.indirect_export_entries.is_empty());
    }

    #[test]
    fn indirect_export_entries() {
        let allocator = Allocator::default();
        let module_record =
            build(&allocator, "import { x } from 'mod';export { x };export * as ns from 'mod';");
        assert_eq!(module_record.indirect_export_entries.len(), 2);
        assert_eq!(
            module_record.indirect_export_entries[0],
            ExportEntry {
                statement_span: Span::new(0, 24),
                span: Span::new(33, 34),
                module_request: Some(NameSpan::new("mod".into(), Span::new(18, 23))),
                import_name: ExportImportName::Name(NameSpan::new("x".into(), Span::new(9, 10))),
                export_name: ExportExportName::Name(NameSpan::new("x".into(), Span::new(33, 34))),
                local_name: ExportLocalName::Null,
                is_type: false
            }
        );
        assert_eq!(
            module_record.indirect_export_entries[1],
            ExportEntry {
                statement_span: Span::new(37, 63),
                span: Span::new(37, 63),
                module_request: Some(NameSpan::new("mod".into(), Span::new(57, 62))),
                import_name: ExportImportName::All,
                export_name: ExportExportName::Name(NameSpan::new("ns".into(), Span::new(49, 51))),
                local_name: ExportLocalName::Null,
                is_type: false
            }
        );
    }

    #[test]
    fn mixed_export_entries_preserve_source_order() {
        let allocator = Allocator::default();
        let source = "
            export const first = 1;
            export * from 'star1';
            export { imported as indirect1 };
            export const second = 2;
            export { value as indirect2 } from 'other';
            export * from 'star2';
            export { ns };
            export const third = 3;
            import { imported } from 'mod';
            import * as ns from 'namespace';
        ";
        let ret = Source::from_str(source, SourceType::mjs(), &allocator).parse();
        assert!(ret.diagnostics.is_empty());
        let module_record = ret.module_record.unwrap();
        assert_eq!(
            module_record
                .local_export_entries
                .iter()
                .map(|entry| entry.local_name.name().unwrap())
                .collect::<Vec<_>>(),
            ["first", "second", "third"]
        );
        assert_eq!(
            module_record
                .indirect_export_entries
                .iter()
                .map(|entry| {
                    let ExportExportName::Name(name) = &entry.export_name else { panic!() };
                    name.name
                })
                .collect::<Vec<_>>(),
            ["indirect1", "indirect2", "ns"]
        );
        assert_eq!(
            module_record
                .star_export_entries
                .iter()
                .map(|entry| entry.module_request.as_ref().unwrap().name)
                .collect::<Vec<_>>(),
            ["star1", "star2"]
        );
    }

    #[test]
    fn import_meta() {
        let allocator = Allocator::default();
        let module_record = build(&allocator, "import.meta.foo; import.meta.bar");
        assert_eq!(module_record.import_metas.len(), 2);
        assert_eq!(module_record.import_metas[0], Span::new(0, 11));
        assert_eq!(module_record.import_metas[1], Span::new(17, 28));

        // The arrow function with return type `b` is discarded after its body: no `:` follows
        let module_record = build(&allocator, "c ? (a) : b => import.meta;");
        assert_eq!(module_record.import_metas.len(), 1);
        assert_eq!(module_record.import_metas[0], Span::new(15, 26));
    }

    #[test]
    fn dynamic_imports() {
        let allocator = Allocator::default();
        let module_record = build(&allocator, "import('foo')");
        assert_eq!(module_record.dynamic_imports.len(), 1);
        assert_eq!(module_record.dynamic_imports[0].span, Span::new(0, 13));
        assert_eq!(module_record.dynamic_imports[0].module_request, Span::new(7, 12));

        // The arrow function with return type `b` is discarded after its body: no `:` follows
        let module_record = build(&allocator, "c ? (a) : b => import('m');");
        assert_eq!(module_record.dynamic_imports.len(), 1);
        assert_eq!(module_record.dynamic_imports[0].span, Span::new(15, 26));
        assert_eq!(module_record.dynamic_imports[0].module_request, Span::new(22, 25));

        // The discarded fifth import spills the inline buffer, and is recorded again after it
        let module_record = build(
            &allocator,
            "import('a'); import('b'); import('c'); import('d'); c ? (a) : b => import('m');",
        );
        assert_eq!(
            module_record.dynamic_imports.iter().map(|import| import.span).collect::<Vec<_>>(),
            [
                Span::new(0, 11),
                Span::new(13, 24),
                Span::new(26, 37),
                Span::new(39, 50),
                Span::new(67, 78)
            ]
        );

        // `await` is an identifier in the nested arrow, so the head is parsed again as parameters
        let source_text = "async (x = () => await, y = import('m')) => 0;";
        let ret = Source::from_str(source_text, SourceType::script(), &allocator).parse();
        assert!(ret.diagnostics.is_empty());
        let module_record = ret.module_record.unwrap();
        assert_eq!(module_record.dynamic_imports.len(), 1);
        assert_eq!(module_record.dynamic_imports[0].span, Span::new(28, 39));

        // Type arguments cannot be followed by `b` on the same line, so `<` is a comparison
        let module_record = build(&allocator, "a < {[import('m')]: 1} > b;");
        assert_eq!(module_record.dynamic_imports.len(), 1);
        assert_eq!(module_record.dynamic_imports[0].span, Span::new(6, 17));

        // No `=>` follows, so this is a type assertion rather than a generic arrow function
        let module_record = build(&allocator, "<T>(x = import('m'));");
        assert_eq!(module_record.dynamic_imports.len(), 1);
        assert_eq!(module_record.dynamic_imports[0].span, Span::new(8, 19));
    }

    #[test]
    fn export_default_interface() {
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export default interface Foo {}");
        assert_eq!(module_record.local_export_entries.len(), 1);
        let entry = &module_record.local_export_entries[0];
        assert_eq!(entry.local_name.name().unwrap().as_str(), "Foo");
        assert!(entry.export_name.is_default());
        assert!(entry.is_type);
    }

    #[test]
    fn export_default_abstract_class() {
        let allocator = Allocator::default();
        let module_record = build(&allocator, "export default abstract class Foo {}");
        assert_eq!(module_record.local_export_entries.len(), 1);
        let entry = &module_record.local_export_entries[0];
        assert_eq!(entry.local_name.name().unwrap().as_str(), "Foo");
        assert!(entry.export_name.is_default());
        assert!(!entry.is_type);
    }

    #[test]
    fn disabled_module_record_skips_arena_allocations_and_preserves_semantics() {
        let source_text = "
            import def, { a as b, c } from './dep';
            import * as ns from './ns';
            export { b, c as d };
            export * from './other';
            export const local = 1;
            const dyn = import('./lazy');
            const meta = import.meta.url;
        ";
        let alloc_on = Allocator::default();
        let ret_on = Source::from_str(source_text, SourceType::unambiguous(), &alloc_on).parse();
        assert!(ret_on.module_record.is_some());
        assert!(ret_on.program.source_type.is_module());

        let alloc_off = Allocator::default();
        let ret_off = Source::from_str(source_text, SourceType::unambiguous(), &alloc_off)
            .parse_with_options(ParseOptions {
                build_module_record: false,
                ..ParseOptions::default()
            });
        assert!(ret_off.module_record.is_none());
        assert!(ret_off.diagnostics.is_empty());
        assert_eq!(ret_off.program.source_type, ret_on.program.source_type);
        assert!(alloc_off.used_bytes() < alloc_on.used_bytes());

        for (bad_js, source_type) in [
            ("export const x = 1; export { x };", SourceType::mjs()),
            ("export const x = 1; export { x }; export { x };", SourceType::mjs()),
            (
                "export const e0 = 0, e1 = 1, e2 = 2, e3 = 3, e4 = 4, e5 = 5, e6 = 6, e7 = 7, e8 = 8, e9 = 9; export { e0, e9 };",
                SourceType::mjs(),
            ),
            ("export default 1; export default 2;", SourceType::mjs()),
            ("import x from 'm'; export { x as default }; export default 1;", SourceType::mjs()),
            ("export * as a from 'm1'; export * as a from 'm2';", SourceType::mjs()),
            ("await /x/u; export const x = 1; export { x };", SourceType::unambiguous()),
        ] {
            let a1 = Allocator::default();
            let on = Source::from_str(bad_js, source_type, &a1).parse();
            let a2 = Allocator::default();
            let off = Source::from_str(bad_js, source_type, &a2).parse_with_options(ParseOptions {
                build_module_record: false,
                ..ParseOptions::default()
            });
            assert!(!on.diagnostics.is_empty(), "{bad_js}");
            assert_eq!(off.diagnostics, on.diagnostics, "{bad_js}");
            assert_eq!(off.program.source_type, on.program.source_type, "{bad_js}");
        }
    }
}
