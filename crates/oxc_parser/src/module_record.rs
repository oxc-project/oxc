use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};

use oxc_allocator::{Allocator, ArenaVec};
use oxc_ast::ast::*;
use oxc_data_structures::buffered_vec::BufferedVec;
use oxc_diagnostics::OxcDiagnostic;
use oxc_ecmascript::BoundNames;
use oxc_span::{GetSpan, Span};
use oxc_syntax::module_record::*;

use crate::diagnostics;

const INLINE_EXPORT_BINDINGS_CAP: usize = 8;

/// Module record builder used during parsing.
///
/// When `build_module_record` is enabled, [`Self::Full`] populates the arena-allocated
/// [`ModuleRecord`] tables. When disabled, [`Self::SyntaxOnly`] tracks only module syntax presence
/// and JavaScript duplicate-export syntax errors without allocating in the AST arena.
// Kept inline in stack-allocated `ParserImpl` so default parses avoid a heap allocation.
#[expect(clippy::large_enum_variant)]
pub enum ModuleRecordBuilder<'a> {
    Full(FullModuleRecordBuilder<'a>),
    SyntaxOnly(SyntaxOnlyModuleRecordBuilder<'a>),
}

impl<'a> ModuleRecordBuilder<'a> {
    pub fn new(allocator: &'a Allocator, source_type: SourceType, enabled: bool) -> Self {
        if enabled {
            Self::Full(FullModuleRecordBuilder::new(allocator, source_type))
        } else {
            Self::SyntaxOnly(SyntaxOnlyModuleRecordBuilder::new(source_type))
        }
    }

    pub fn build(
        self,
        program: &Program<'a>,
    ) -> (Option<ModuleRecord<'a>>, bool, Vec<OxcDiagnostic>) {
        match self {
            Self::Full(builder) => {
                let (module_record, errors) = builder.build();
                let has_module_syntax = module_record.has_module_syntax;
                (Some(module_record), has_module_syntax, errors)
            }
            Self::SyntaxOnly(builder) => {
                let (has_module_syntax, errors) = builder.build(program);
                (None, has_module_syntax, errors)
            }
        }
    }

    /// Returns true if the file contains module syntax (`import`/`export` declarations or `import.meta`).
    #[inline]
    pub fn has_module_syntax(&self) -> bool {
        match self {
            Self::Full(builder) => builder.has_module_syntax(),
            Self::SyntaxOnly(builder) => builder.has_module_syntax,
        }
    }

    /// Number of dynamic imports recorded.
    #[inline]
    pub fn dynamic_imports_len(&self) -> usize {
        match self {
            Self::Full(builder) => builder.dynamic_imports_len(),
            Self::SyntaxOnly(_) => 0,
        }
    }

    /// Number of `import.meta`s recorded.
    #[inline]
    pub fn import_metas_len(&self) -> usize {
        match self {
            Self::Full(builder) => builder.import_metas_len(),
            Self::SyntaxOnly(_) => 0,
        }
    }

    /// Keep the first `dynamic_imports_len` dynamic imports and `import_metas_len` `import.meta`s.
    #[inline]
    pub fn truncate_expression_records(
        &mut self,
        dynamic_imports_len: usize,
        import_metas_len: usize,
    ) {
        if let Self::Full(builder) = self {
            builder.truncate_expression_records(dynamic_imports_len, import_metas_len);
        }
    }

    /// Remove the dynamic imports and `import.meta`s, and return them.
    pub fn take_expression_records(
        &mut self,
    ) -> (Option<ArenaVec<'a, DynamicImport>>, Option<ArenaVec<'a, Span>>) {
        match self {
            Self::Full(builder) => {
                let (dynamic_imports, import_metas) = builder.take_expression_records();
                (Some(dynamic_imports), Some(import_metas))
            }
            Self::SyntaxOnly(_) => (None, None),
        }
    }

    #[inline]
    pub fn add_dynamic_import(&mut self, dynamic_import: DynamicImport) {
        if let Self::Full(builder) = self {
            builder.add_dynamic_import(dynamic_import);
        }
    }

    #[inline]
    pub fn add_import_meta(&mut self, span: Span) {
        if let Self::Full(builder) = self {
            builder.add_import_meta(span);
        }
    }

    /// Add the records of `other`, which are of source after the source recorded in `self`.
    pub fn append(&mut self, other: Self) {
        match (self, other) {
            (Self::Full(this), Self::Full(other)) => this.append(other),
            (Self::SyntaxOnly(this), Self::SyntaxOnly(other)) => this.append(other),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub fn visit_import_expression(&mut self, e: &ImportExpression<'a>) {
        if let Self::Full(builder) = self {
            builder.visit_import_expression(e);
        }
    }

    #[inline]
    pub fn visit_import_meta(&mut self, span: Span) {
        match self {
            Self::Full(builder) => builder.visit_import_meta(span),
            Self::SyntaxOnly(builder) => builder.has_module_syntax = true,
        }
    }

    pub fn visit_import_declaration(&mut self, decl: &ImportDeclaration<'a>) {
        match self {
            Self::Full(builder) => builder.visit_import_declaration(decl),
            Self::SyntaxOnly(builder) => builder.has_module_syntax = true,
        }
    }

    pub fn visit_export_all_declaration(&mut self, decl: &ExportAllDeclaration<'a>) {
        match self {
            Self::Full(builder) => builder.visit_export_all_declaration(decl),
            Self::SyntaxOnly(builder) => builder.visit_export_all_declaration(decl),
        }
    }

    pub fn visit_export_default_declaration(
        &mut self,
        decl: &ExportDefaultDeclaration<'a>,
        default_keyword_span: Span,
    ) {
        match self {
            Self::Full(builder) => {
                builder.visit_export_default_declaration(decl, default_keyword_span);
            }
            Self::SyntaxOnly(builder) => {
                builder.visit_export_default_declaration(default_keyword_span);
            }
        }
    }

    pub fn visit_export_declaration(&mut self, decl: &ExportDeclaration<'a>) {
        match self {
            Self::Full(builder) => builder.visit_export_declaration(decl),
            Self::SyntaxOnly(builder) => builder.visit_export_declaration(decl),
        }
    }

    pub fn visit_export_named_declaration(&mut self, decl: &ExportNamedDeclaration<'a>) {
        match self {
            Self::Full(builder) => builder.visit_export_named_declaration(decl),
            Self::SyntaxOnly(builder) => builder.visit_export_named_declaration(decl),
        }
    }

    pub fn visit_export_from_declaration(&mut self, decl: &ExportFromDeclaration<'a>) {
        match self {
            Self::Full(builder) => builder.visit_export_from_declaration(decl),
            Self::SyntaxOnly(builder) => builder.visit_export_from_declaration(decl),
        }
    }

    #[inline]
    pub fn set_module_syntax(&mut self) {
        match self {
            Self::Full(builder) => builder.set_module_syntax(),
            Self::SyntaxOnly(builder) => builder.has_module_syntax = true,
        }
    }

    /// Forget module syntax that only a discarded parse has seen.
    #[inline]
    pub fn unset_module_syntax(&mut self) {
        match self {
            Self::Full(builder) => builder.unset_module_syntax(),
            Self::SyntaxOnly(builder) => builder.has_module_syntax = false,
        }
    }
}

#[derive(Clone, Copy)]
enum DefaultExportCandidate<'a> {
    Local(Span),
    MaybeReexport { span: Span, local: Str<'a> },
    Indirect(Span),
}

enum ExportBindingsTracker<'a> {
    Inline { entries: [(Str<'a>, Span); INLINE_EXPORT_BINDINGS_CAP], len: usize },
    Heap(FxHashMap<Str<'a>, Span>),
}

impl<'a> ExportBindingsTracker<'a> {
    fn new() -> Self {
        Self::Inline {
            entries: [(Str::from(""), Span::default()); INLINE_EXPORT_BINDINGS_CAP],
            len: 0,
        }
    }

    #[inline]
    fn insert(&mut self, name: Str<'a>, span: Span) -> Option<Span> {
        match self {
            Self::Inline { entries, len } => {
                for (existing_name, existing_span) in &mut entries[..*len] {
                    if *existing_name == name {
                        return Some(std::mem::replace(existing_span, span));
                    }
                }
                if *len < INLINE_EXPORT_BINDINGS_CAP {
                    entries[*len] = (name, span);
                    *len += 1;
                    None
                } else {
                    let mut map = FxHashMap::with_capacity_and_hasher(
                        INLINE_EXPORT_BINDINGS_CAP * 2,
                        FxBuildHasher,
                    );
                    for &(existing_name, existing_span) in &entries[..*len] {
                        map.insert(existing_name, existing_span);
                    }
                    map.insert(name, span);
                    *self = Self::Heap(map);
                    None
                }
            }
            Self::Heap(map) => map.insert(name, span),
        }
    }

    fn get(&self, name: &Str<'a>) -> Span {
        match self {
            Self::Inline { entries, len } => entries[..*len]
                .iter()
                .find_map(|(k, v)| (k == name).then_some(*v))
                .expect("duplicated export binding must exist"),
            Self::Heap(map) => map[name],
        }
    }

    fn into_vec(self) -> Vec<(Str<'a>, Span)> {
        match self {
            Self::Inline { entries, len } => entries[..len].to_vec(),
            Self::Heap(map) => map.into_iter().collect(),
        }
    }
}

pub struct SyntaxOnlyModuleRecordBuilder<'a> {
    is_ts: bool,
    has_module_syntax: bool,
    exported_bindings: ExportBindingsTracker<'a>,
    exported_bindings_duplicated: Vec<NameSpan<'a>>,
    first_default_export: Option<DefaultExportCandidate<'a>>,
    extra_default_exports: Vec<DefaultExportCandidate<'a>>,
    skipped_default_exports: Vec<Span>,
}

impl<'a> SyntaxOnlyModuleRecordBuilder<'a> {
    fn new(source_type: SourceType) -> Self {
        Self {
            is_ts: source_type.is_typescript(),
            has_module_syntax: false,
            exported_bindings: ExportBindingsTracker::new(),
            exported_bindings_duplicated: Vec::new(),
            first_default_export: None,
            extra_default_exports: Vec::new(),
            skipped_default_exports: Vec::new(),
        }
    }

    #[inline]
    fn add_export_binding(&mut self, name: Str<'a>, span: Span) {
        if let Some(old_span) = self.exported_bindings.insert(name, span) {
            self.exported_bindings_duplicated.push(NameSpan::new(name, old_span));
        }
    }

    #[inline]
    fn push_default_export(&mut self, candidate: DefaultExportCandidate<'a>) {
        if self.first_default_export.is_none() {
            self.first_default_export = Some(candidate);
        } else {
            self.extra_default_exports.push(candidate);
        }
    }

    fn visit_export_all_declaration(&mut self, decl: &ExportAllDeclaration<'a>) {
        self.has_module_syntax = true;
        if self.is_ts {
            return;
        }
        if let Some(exported) = &decl.exported {
            let name = exported.name();
            let span = exported.span();
            self.add_export_binding(name, span);
            if name == "default" {
                if decl.source.value.as_str().is_some() {
                    self.push_default_export(DefaultExportCandidate::Indirect(span));
                } else {
                    self.skipped_default_exports.push(span);
                }
            }
        }
    }

    fn visit_export_default_declaration(&mut self, default_keyword_span: Span) {
        self.has_module_syntax = true;
        if !self.is_ts {
            self.push_default_export(DefaultExportCandidate::Local(default_keyword_span));
        }
    }

    fn visit_export_declaration(&mut self, decl: &ExportDeclaration<'a>) {
        self.has_module_syntax = true;
        if self.is_ts {
            return;
        }
        iter_binding_identifiers_of_declaration(&decl.declaration, &mut |ident| {
            self.add_export_binding(ident.name.into(), ident.span);
        });
    }

    fn visit_export_named_declaration(&mut self, decl: &ExportNamedDeclaration<'a>) {
        self.has_module_syntax = true;
        if self.is_ts {
            return;
        }
        for specifier in &decl.specifiers {
            let name = specifier.exported.name();
            let span = specifier.exported.span();
            self.add_export_binding(name, span);
            if name == "default" {
                self.push_default_export(DefaultExportCandidate::MaybeReexport {
                    span,
                    local: specifier.local.name(),
                });
            }
        }
    }

    fn visit_export_from_declaration(&mut self, decl: &ExportFromDeclaration<'a>) {
        self.has_module_syntax = true;
        if self.is_ts {
            return;
        }
        let has_utf8_source = decl.source.value.as_str().is_some();
        for specifier in &decl.specifiers {
            let name = specifier.exported.name();
            let span = specifier.exported.span();
            self.add_export_binding(name, span);
            if name == "default" {
                if has_utf8_source {
                    self.push_default_export(DefaultExportCandidate::Indirect(span));
                } else {
                    self.skipped_default_exports.push(span);
                }
            }
        }
    }

    fn append(&mut self, other: Self) {
        self.has_module_syntax |= other.has_module_syntax;
        if self.is_ts {
            return;
        }
        let mut bindings = other.exported_bindings.into_vec();
        bindings.extend(other.exported_bindings_duplicated.into_iter().map(|b| (b.name, b.span)));
        bindings.sort_unstable_by_key(|(_, span)| span.start);
        for (name, span) in bindings {
            self.add_export_binding(name, span);
        }
        if let Some(first) = other.first_default_export {
            self.push_default_export(first);
            for candidate in other.extra_default_exports {
                self.push_default_export(candidate);
            }
        }
        self.skipped_default_exports.extend(other.skipped_default_exports);
    }

    fn build(self, program: &Program<'a>) -> (bool, Vec<OxcDiagnostic>) {
        if self.is_ts {
            return (self.has_module_syntax, Vec::new());
        }

        let mut errors = Vec::new();
        for name_span in &self.exported_bindings_duplicated {
            let last_span = self.exported_bindings.get(&name_span.name);
            errors.push(diagnostics::duplicate_export(&name_span.name, name_span.span, last_span));
        }

        let default_count = usize::from(self.first_default_export.is_some())
            + self.extra_default_exports.len()
            + self.skipped_default_exports.len();
        if default_count > 1 {
            errors.push(Self::build_duplicate_default_diagnostic(
                program,
                self.first_default_export,
                self.extra_default_exports,
                self.skipped_default_exports,
            ));
        }

        (self.has_module_syntax, errors)
    }

    #[cold]
    fn build_duplicate_default_diagnostic(
        program: &Program<'a>,
        first_default_export: Option<DefaultExportCandidate<'a>>,
        extra_default_exports: Vec<DefaultExportCandidate<'a>>,
        skipped_default_exports: Vec<Span>,
    ) -> OxcDiagnostic {
        let candidates = first_default_export.into_iter().chain(extra_default_exports);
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
        for candidate in candidates {
            match candidate {
                DefaultExportCandidate::Local(span) => local_spans.push(span),
                DefaultExportCandidate::MaybeReexport { span, local } => {
                    if imported_locals.contains(&local) {
                        indirect_spans.push(span);
                    } else {
                        local_spans.push(span);
                    }
                }
                DefaultExportCandidate::Indirect(span) => indirect_spans.push(span),
            }
        }

        local_spans.extend(indirect_spans);
        local_spans.extend(skipped_default_exports);
        diagnostics::duplicate_default_export(local_spans)
    }
}

pub struct FullModuleRecordBuilder<'a> {
    allocator: &'a Allocator,
    source_type: SourceType,
    module_record: ModuleRecord<'a>,
    import_entries: BufferedVec<ArenaVec<'a, ImportEntry<'a>>, 4>,
    dynamic_imports: BufferedVec<ArenaVec<'a, DynamicImport>, 4>,
    import_metas: BufferedVec<ArenaVec<'a, Span>, 4>,
    export_entries: BufferedVec<ArenaVec<'a, ExportEntry<'a>>, 4>,
    exported_bindings_duplicated: ArenaVec<'a, NameSpan<'a>>,
    /// `default` exports of declarations skipped because their module request is not UTF-8.
    /// They still count towards the duplicate default export check.
    skipped_default_exports: ArenaVec<'a, Span>,
}

impl<'a> FullModuleRecordBuilder<'a> {
    pub fn new(allocator: &'a Allocator, source_type: SourceType) -> Self {
        Self {
            allocator,
            source_type,
            module_record: ModuleRecord::new(allocator),
            import_entries: BufferedVec::new(ArenaVec::new_in(&allocator)),
            dynamic_imports: BufferedVec::new(ArenaVec::new_in(&allocator)),
            import_metas: BufferedVec::new(ArenaVec::new_in(&allocator)),
            export_entries: BufferedVec::new(ArenaVec::new_in(&allocator)),
            exported_bindings_duplicated: ArenaVec::new_in(&allocator),
            skipped_default_exports: ArenaVec::new_in(&allocator),
        }
    }

    pub fn build(self) -> (ModuleRecord<'a>, Vec<OxcDiagnostic>) {
        let Self {
            allocator,
            source_type,
            mut module_record,
            import_entries,
            dynamic_imports,
            import_metas,
            export_entries,
            exported_bindings_duplicated,
            skipped_default_exports,
        } = self;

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
        (module_record, errors)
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
        self.dynamic_imports.push(dynamic_import);
    }

    pub fn add_import_meta(&mut self, span: Span) {
        self.import_metas.push(span);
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
            ..
        } = other;
        self.module_record.has_module_syntax |= module_record.has_module_syntax;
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
        self.dynamic_imports.push(DynamicImport { span: e.span, module_request: e.source.span() });
    }

    pub fn visit_import_meta(&mut self, span: Span) {
        self.module_record.has_module_syntax = true;
        self.import_metas.push(span);
    }

    pub fn visit_import_declaration(&mut self, decl: &ImportDeclaration<'a>) {
        self.module_record.has_module_syntax = true;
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
        self.module_record.has_module_syntax = true;
    }

    pub fn visit_export_declaration(&mut self, decl: &ExportDeclaration<'a>) {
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
        self.module_record.has_module_syntax = true;
    }

    pub fn visit_export_named_declaration(&mut self, decl: &ExportNamedDeclaration<'a>) {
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
        self.module_record.has_module_syntax = true;
    }

    pub fn visit_export_from_declaration(&mut self, decl: &ExportFromDeclaration<'a>) {
        self.module_record.has_module_syntax = true;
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
