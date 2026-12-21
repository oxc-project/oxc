use oxc_allocator::{Allocator, ArenaHashMap, ArenaVec};
use oxc_ast::ast::*;
use oxc_data_structures::buffered_vec::BufferedVec;
use oxc_diagnostics::OxcDiagnostic;
use oxc_ecmascript::BoundNames;
use oxc_span::{GetSpan, Span};
use oxc_str::Str;
use oxc_syntax::module_record::*;

use crate::diagnostics;

struct DuplicateExport<'a> {
    name: Str<'a>,
    old_span: Span,
    new_span: Span,
}

pub struct ModuleRecordBuilder<'a> {
    allocator: &'a Allocator,
    source_type: SourceType,
    build_module_record: bool,
    has_module_syntax: bool,
    module_record: Option<ModuleRecord<'a>>,
    import_entries: Option<BufferedVec<ArenaVec<'a, ImportEntry<'a>>, 4>>,
    dynamic_imports: Option<BufferedVec<ArenaVec<'a, DynamicImport>, 4>>,
    import_metas: Option<BufferedVec<ArenaVec<'a, Span>, 4>>,
    export_entries: Option<BufferedVec<ArenaVec<'a, ExportEntry<'a>>, 4>>,
    /// Exported bindings are retained in disabled mode only for duplicate-export diagnostics.
    exported_bindings: Option<ArenaHashMap<'a, Str<'a>, Span>>,
    exported_bindings_duplicated: ArenaVec<'a, DuplicateExport<'a>>,
    default_export_spans: Option<ArenaVec<'a, Span>>,
}

impl<'a> ModuleRecordBuilder<'a> {
    pub fn new(
        allocator: &'a Allocator,
        source_type: SourceType,
        build_module_record: bool,
    ) -> Self {
        let module_record = build_module_record.then(|| ModuleRecord::new(allocator));
        Self {
            allocator,
            source_type,
            build_module_record,
            has_module_syntax: false,
            module_record,
            import_entries: build_module_record
                .then(|| BufferedVec::new(ArenaVec::new_in(&allocator))),
            dynamic_imports: build_module_record
                .then(|| BufferedVec::new(ArenaVec::new_in(&allocator))),
            import_metas: build_module_record
                .then(|| BufferedVec::new(ArenaVec::new_in(&allocator))),
            export_entries: build_module_record
                .then(|| BufferedVec::new(ArenaVec::new_in(&allocator))),
            exported_bindings: (!build_module_record).then(|| ArenaHashMap::new_in(allocator)),
            exported_bindings_duplicated: ArenaVec::new_in(&allocator),
            default_export_spans: None,
        }
    }

    pub fn build(self) -> (ModuleRecord<'a>, Vec<OxcDiagnostic>) {
        let Self {
            allocator,
            source_type,
            build_module_record,
            module_record,
            has_module_syntax,
            import_entries,
            dynamic_imports,
            import_metas,
            export_entries,
            exported_bindings,
            exported_bindings_duplicated,
            default_export_spans,
        } = self;

        if !build_module_record {
            let mut empty_record = ModuleRecord::new(allocator);
            empty_record.has_module_syntax = has_module_syntax;
            let errors = Self::errors(
                source_type,
                exported_bindings.as_ref().unwrap(),
                &exported_bindings_duplicated,
                &empty_record,
                default_export_spans.as_deref().map_or(&[][..], |v| v),
                false,
            );
            return (empty_record, errors);
        }

        let mut module_record = module_record.unwrap();
        module_record.has_module_syntax |= has_module_syntax;
        // The `ParseModule` algorithm requires `importedBoundNames` (import entries) to be
        // resolved before resolving export entries.
        module_record.import_entries = import_entries.unwrap().into_vec();
        Self::resolve_export_entries(
            allocator,
            &mut module_record,
            export_entries.unwrap().into_vec(),
        );
        module_record.dynamic_imports = dynamic_imports.unwrap().into_vec();
        module_record.import_metas = import_metas.unwrap().into_vec();
        let errors = Self::errors(
            source_type,
            &module_record.exported_bindings,
            &exported_bindings_duplicated,
            &module_record,
            default_export_spans.as_deref().map_or(&[][..], |v| v),
            true,
        );
        (module_record, errors)
    }

    /// Returns true if the file contains module syntax (import/export declarations or import.meta).
    pub fn has_module_syntax(&self) -> bool {
        self.has_module_syntax
    }

    fn module_record_mut(&mut self) -> &mut ModuleRecord<'a> {
        self.module_record.as_mut().unwrap()
    }

    /// Number of dynamic imports recorded.
    pub fn dynamic_imports_len(&self) -> usize {
        self.dynamic_imports.as_ref().map_or(0, BufferedVec::len)
    }

    /// Number of `import.meta`s recorded.
    pub fn import_metas_len(&self) -> usize {
        self.import_metas.as_ref().map_or(0, BufferedVec::len)
    }

    /// Keep the first `dynamic_imports_len` dynamic imports and `import_metas_len` `import.meta`s.
    #[inline]
    pub fn truncate_expression_records(
        &mut self,
        dynamic_imports_len: usize,
        import_metas_len: usize,
    ) {
        if let Some(dynamic_imports) = &mut self.dynamic_imports {
            dynamic_imports.truncate(dynamic_imports_len);
        }
        if let Some(import_metas) = &mut self.import_metas {
            import_metas.truncate(import_metas_len);
        }
    }

    pub fn take_expression_records(&mut self) -> (ArenaVec<'a, DynamicImport>, ArenaVec<'a, Span>) {
        let dynamic_imports = self
            .dynamic_imports
            .take()
            .map_or_else(|| ArenaVec::new_in(&self.allocator), BufferedVec::into_vec);
        let import_metas = self
            .import_metas
            .take()
            .map_or_else(|| ArenaVec::new_in(&self.allocator), BufferedVec::into_vec);
        (dynamic_imports, import_metas)
    }

    pub fn add_dynamic_import(&mut self, dynamic_import: DynamicImport) {
        if let Some(dynamic_imports) = &mut self.dynamic_imports {
            dynamic_imports.push(dynamic_import);
        }
    }

    pub fn add_import_meta(&mut self, span: Span) {
        if let Some(import_metas) = &mut self.import_metas {
            import_metas.push(span);
        }
    }

    /// Add the records of `other`, which are of source after the source recorded in `self`.
    pub fn append(&mut self, other: Self) {
        let Self {
            module_record,
            has_module_syntax,
            import_entries,
            dynamic_imports,
            import_metas,
            export_entries,
            exported_bindings,
            exported_bindings_duplicated,
            default_export_spans,
            ..
        } = other;
        self.has_module_syntax |= has_module_syntax;
        let mut bindings = exported_bindings
            .map_or_else(Vec::new, |bindings| bindings.into_iter().collect::<Vec<_>>());
        if self.build_module_record && bindings.is_empty() {
            bindings = module_record
                .as_ref()
                .unwrap()
                .exported_bindings
                .iter()
                .map(|(&name, &span)| (name, span))
                .collect();
        }
        if let Some(module_record) = module_record {
            self.has_module_syntax |= module_record.has_module_syntax;
            for (name, requested_modules) in module_record.requested_modules {
                let allocator = self.allocator;
                self.module_record_mut()
                    .requested_modules
                    .entry(name)
                    .or_insert_with(|| ArenaVec::new_in(&allocator))
                    .extend(requested_modules);
            }
        }
        bindings.extend(
            exported_bindings_duplicated.iter().map(|binding| (binding.name, binding.old_span)),
        );
        if let Some(import_entries) = import_entries {
            for entry in import_entries {
                self.import_entries.as_mut().unwrap().push(entry);
            }
        }
        if let Some(dynamic_imports) = dynamic_imports {
            for dynamic_import in dynamic_imports {
                self.add_dynamic_import(dynamic_import);
            }
        }
        if let Some(import_metas) = import_metas {
            for import_meta in import_metas {
                self.add_import_meta(import_meta);
            }
        }
        if let Some(export_entries) = export_entries {
            for entry in export_entries {
                self.export_entries.as_mut().unwrap().push(entry);
            }
        }
        // Add the bindings again in source order, the order they were first added in.
        bindings.sort_unstable_by_key(|(_, span)| span.start);
        for (name, span) in bindings {
            self.add_export_binding_without_default(name, span);
        }
        if let Some(default_export_spans) = default_export_spans {
            self.default_export_spans
                .get_or_insert_with(|| ArenaVec::new_in(&self.allocator))
                .extend(default_export_spans);
        }
    }

    fn errors(
        source_type: SourceType,
        _exported_bindings: &ArenaHashMap<'a, Str<'a>, Span>,
        exported_bindings_duplicated: &[DuplicateExport<'a>],
        module_record: &ModuleRecord<'a>,
        default_export_spans: &[Span],
        build_module_record: bool,
    ) -> Vec<OxcDiagnostic> {
        let mut errors = vec![];

        // Skip checking for exports in TypeScript
        if !source_type.is_typescript() {
            // It is a Syntax Error if the ExportedNames of ModuleItemList contains any duplicate entries.
            for duplicate in exported_bindings_duplicated {
                if duplicate.name == "default" {
                    continue;
                }
                errors.push(diagnostics::duplicate_export(
                    &duplicate.name,
                    duplicate.old_span,
                    duplicate.new_span,
                ));
            }

            // Multiple default exports
            // `export default foo`
            // `export { default }`
            let default_exports = if build_module_record {
                module_record
                    .local_export_entries
                    .iter()
                    .filter_map(|entry| entry.export_name.default_export_span())
                    .chain(
                        module_record
                            .indirect_export_entries
                            .iter()
                            .filter_map(|entry| entry.export_name.default_export_span()),
                    )
                    .collect::<Vec<_>>()
            } else {
                default_export_spans.to_vec()
            };
            if default_exports.len() > 1 {
                errors.push(diagnostics::duplicate_default_export(default_exports));
            }
        }

        errors
    }

    fn add_module_request(&mut self, name: Str<'a>, requested_module: RequestedModule) {
        let allocator = self.allocator;
        self.module_record_mut()
            .requested_modules
            .entry(name)
            .or_insert_with(|| ArenaVec::new_in(&allocator))
            .push(requested_module);
    }

    fn add_import_entry(&mut self, entry: ImportEntry<'a>) {
        self.import_entries.as_mut().unwrap().push(entry);
    }

    fn add_export_entry(&mut self, entry: ExportEntry<'a>) {
        self.export_entries.as_mut().unwrap().push(entry);
    }

    fn add_export_binding(&mut self, name: Str<'a>, span: Span) {
        self.add_export_binding_inner(name, span, true);
    }

    fn add_export_binding_without_default(&mut self, name: Str<'a>, span: Span) {
        self.add_export_binding_inner(name, span, false);
    }

    fn add_export_binding_inner(&mut self, name: Str<'a>, span: Span, is_default: bool) {
        if !self.build_module_record && is_default && name == "default" {
            self.default_export_spans
                .get_or_insert_with(|| ArenaVec::new_in(&self.allocator))
                .push(span);
        }
        if let Some(exported_bindings) = &mut self.exported_bindings
            && let Some(old_span) = exported_bindings.insert(name, span)
        {
            self.exported_bindings_duplicated.push(DuplicateExport {
                name,
                old_span,
                new_span: span,
            });
        }
        if self.build_module_record
            && let Some(old_span) = self.module_record_mut().exported_bindings.insert(name, span)
        {
            self.exported_bindings_duplicated.push(DuplicateExport {
                name,
                old_span,
                new_span: span,
            });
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
        if self.build_module_record {
            self.dynamic_imports
                .as_mut()
                .unwrap()
                .push(DynamicImport { span: e.span, module_request: e.source.span() });
        }
    }

    pub fn visit_import_meta(&mut self, span: Span) {
        self.has_module_syntax = true;
        if self.build_module_record {
            self.import_metas.as_mut().unwrap().push(span);
        }
    }

    pub fn visit_import_declaration(&mut self, decl: &ImportDeclaration<'a>) {
        self.has_module_syntax = true;
        if !self.build_module_record {
            return;
        }
        // Module records still require UTF-8 module specifiers. Keep other values in the AST only.
        let Some(source) = decl.source.value.as_str() else { return };
        let module_request = NameSpan::new(source.into(), decl.source.span);

        if let Some(specifiers) = &decl.specifiers {
            self.import_entries.as_mut().unwrap().reserve(specifiers.len());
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
        self.has_module_syntax = true;
        let exported = decl.exported.as_ref().map(|name| NameSpan::new(name.name(), name.span()));
        // The duplicate-export check does not depend on the module request,
        // so the exported name is registered before the request is examined.
        if let Some(exported) = &exported {
            self.add_export_binding(exported.name, exported.span);
        }
        // Module records still require UTF-8 module specifiers. Keep other values in the AST only.
        if !self.build_module_record {
            return;
        }
        let Some(source) = decl.source.value.as_str() else {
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
        self.has_module_syntax = true;
        if !self.source_type.is_typescript() && !self.build_module_record {
            self.default_export_spans
                .get_or_insert_with(|| ArenaVec::new_in(&self.allocator))
                .push(default_keyword_span);
        }
        if !self.build_module_record {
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
                ExportDefaultDeclarationKind::FunctionDeclaration(func) => func.declare,
                ExportDefaultDeclarationKind::ClassDeclaration(class) => class.declare,
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => true,
                _ => false,
            },
        };
        self.add_export_entry(export_entry);
        self.has_module_syntax = true;
    }

    pub fn visit_export_declaration(&mut self, decl: &ExportDeclaration<'a>) {
        let export_kind = decl.export_kind();
        let declaration = &decl.declaration;
        iter_binding_identifiers_of_declaration(declaration, &mut |ident| {
            if !self.build_module_record {
                self.add_export_binding(ident.name.into(), ident.span);
                return;
            }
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
        self.has_module_syntax = true;
    }

    pub fn visit_export_named_declaration(&mut self, decl: &ExportNamedDeclaration<'a>) {
        self.has_module_syntax = true;
        if !self.build_module_record {
            for specifier in &decl.specifiers {
                self.add_export_binding(specifier.exported.name(), specifier.exported.span());
            }
            return;
        }
        self.export_entries.as_mut().unwrap().reserve(decl.specifiers.len());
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
        self.has_module_syntax = true;
    }

    pub fn visit_export_from_declaration(&mut self, decl: &ExportFromDeclaration<'a>) {
        self.has_module_syntax = true;
        // The duplicate-export check does not depend on the module request,
        // so exported names are registered before the request is examined.
        for specifier in &decl.specifiers {
            self.add_export_binding(specifier.exported.name(), specifier.exported.span());
        }
        if !self.build_module_record {
            return;
        }
        // Module records still require UTF-8 module specifiers. Keep other values in the AST only.
        let Some(source) = decl.source.value.as_str() else {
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

        self.export_entries.as_mut().unwrap().reserve(decl.specifiers.len());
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
        self.has_module_syntax = true;
    }

    /// Forget module syntax that only a discarded parse has seen.
    pub fn unset_module_syntax(&mut self) {
        self.has_module_syntax = false;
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
        let ret = Source::from_str(source_text, source_type, allocator).parse_with_options(
            ParseOptions { build_module_record: true, ..ParseOptions::default() },
        );
        assert!(ret.diagnostics.is_empty());
        ret.module_record
    }

    #[test]
    fn disabled_module_record_keeps_module_syntax_only() {
        let allocator = Allocator::default();
        let source = Source::from_str(
            "import value from 'dep'; export { value };",
            SourceType::mjs(),
            &allocator,
        );
        let ret = source.parse_with_options(ParseOptions {
            build_module_record: false,
            ..ParseOptions::default()
        });

        assert!(ret.diagnostics.is_empty());
        assert!(ret.module_record.has_module_syntax);
        assert!(ret.module_record.import_entries.is_empty());
        assert!(ret.module_record.requested_modules.is_empty());
        assert!(ret.module_record.local_export_entries.is_empty());
        assert!(ret.module_record.indirect_export_entries.is_empty());
        assert!(ret.module_record.star_export_entries.is_empty());
        assert!(ret.module_record.exported_bindings.is_empty());
        assert!(ret.module_record.dynamic_imports.is_empty());
        assert!(ret.module_record.import_metas.is_empty());
    }

    #[test]
    fn disabled_module_record_preserves_unambiguous_source_type() {
        for source in ["const value = 1;", "export const value = 1;"] {
            let allocator = Allocator::default();
            let source_type = SourceType::unambiguous();
            let full = Source::from_str(source, source_type, &allocator).parse();
            let disabled = Source::from_str(source, source_type, &allocator).parse_with_options(
                ParseOptions { build_module_record: false, ..ParseOptions::default() },
            );

            assert_eq!(disabled.program.source_type, full.program.source_type, "{source}");
            assert_eq!(
                disabled.module_record.has_module_syntax,
                full.module_record.has_module_syntax
            );
        }
    }

    fn disabled_diagnostic_message(source_text: &str) -> String {
        let allocator = Allocator::default();
        let ret = Source::from_str(source_text, SourceType::mjs(), &allocator).parse_with_options(
            ParseOptions { build_module_record: false, ..ParseOptions::default() },
        );
        assert!(ret.module_record.has_module_syntax);
        assert!(ret.module_record.import_entries.is_empty());
        assert!(ret.module_record.requested_modules.is_empty());
        assert!(ret.module_record.local_export_entries.is_empty());
        assert!(ret.module_record.indirect_export_entries.is_empty());
        assert!(ret.module_record.star_export_entries.is_empty());
        assert!(ret.module_record.exported_bindings.is_empty());
        assert!(ret.module_record.dynamic_imports.is_empty());
        assert!(ret.module_record.import_metas.is_empty());
        assert_eq!(ret.diagnostics.len(), 1);
        ret.diagnostics[0].message.to_string()
    }

    #[test]
    fn full_module_record_keeps_duplicate_default_diagnostic() {
        for source in [
            "export default 1; export default 2;",
            "export { default } from \"x\"; export { default } from \"y\";",
        ] {
            let allocator = Allocator::default();
            let ret = Source::from_str(source, SourceType::mjs(), &allocator).parse_with_options(
                ParseOptions { build_module_record: true, ..ParseOptions::default() },
            );
            assert_eq!(ret.diagnostics.len(), 1, "{source}");
            assert_eq!(
                ret.diagnostics[0].message.to_string(),
                "A module cannot have multiple default exports.",
                "{source}"
            );
        }
    }

    #[test]
    fn disabled_module_record_keeps_duplicate_export_diagnostic() {
        assert_eq!(
            disabled_diagnostic_message("export const value = 1; export { value };"),
            "Duplicated export 'value'"
        );
    }

    #[test]
    fn disabled_module_record_keeps_duplicate_default_declaration_diagnostic() {
        assert_eq!(
            disabled_diagnostic_message("export default 1; export default 2;"),
            "A module cannot have multiple default exports."
        );
    }

    #[test]
    fn disabled_module_record_keeps_default_declaration_reexport_diagnostic() {
        assert_eq!(
            disabled_diagnostic_message("export default 1; export { default } from \"x\";"),
            "A module cannot have multiple default exports."
        );
    }

    #[test]
    fn disabled_module_record_keeps_duplicate_default_reexport_diagnostic() {
        assert_eq!(
            disabled_diagnostic_message(
                "export { default } from \"x\"; export { default } from \"y\";"
            ),
            "A module cannot have multiple default exports."
        );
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
            let ret = Source::from_str(source, SourceType::mjs(), &allocator).parse_with_options(
                ParseOptions { build_module_record: true, ..ParseOptions::default() },
            );
            assert!(ret.diagnostics.is_empty());
            assert!(ret.module_record.local_export_entries.is_empty());
            assert_eq!(ret.module_record.indirect_export_entries.len(), 1);
            let entry = &ret.module_record.indirect_export_entries[0];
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
        let ret = Source::from_str(source, SourceType::mjs(), &allocator).parse_with_options(
            ParseOptions { build_module_record: true, ..ParseOptions::default() },
        );
        assert!(ret.diagnostics.is_empty());
        let module_record = ret.module_record;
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
        let ret =
            Source::from_str(source_text, SourceType::script(), &allocator).parse_with_options(
                ParseOptions { build_module_record: true, ..ParseOptions::default() },
            );
        assert!(ret.diagnostics.is_empty());
        assert_eq!(ret.module_record.dynamic_imports.len(), 1);
        assert_eq!(ret.module_record.dynamic_imports[0].span, Span::new(28, 39));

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
}
