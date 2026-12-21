use oxc_allocator::{ArenaHashMap, ArenaVec, CloneIn, GetAllocator, TakeIn};
use oxc_ast::ast::{
    ImportDeclarationSpecifier::{
        ImportDefaultSpecifier, ImportNamespaceSpecifier, ImportSpecifier,
    },
    *,
};
use oxc_compat::ESFeature;
use oxc_span::ContentEq;
use oxc_str::JSStr;
use oxc_syntax::symbol::SymbolId;

use crate::TraverseCtx;

use crate::peephole::PeepholeOptimizations;

impl<'a> PeepholeOptimizations {
    /// Check whether two import declarations can be merged.
    fn can_merge_imports(first: &ImportDeclaration<'a>, second: &ImportDeclaration<'a>) -> bool {
        if first.phase != second.phase
            || first.phase == Some(ImportPhase::Source)
            || first.import_kind != second.import_kind
            || first.import_kind.is_type()
            || first.with_clause.content_ne(&second.with_clause)
        {
            return false;
        }

        let (Some(first), Some(second)) = (&first.specifiers, &second.specifiers) else {
            return true;
        };
        match (first.as_slice(), second.as_slice()) {
            ([], _)
            | (_, [])
            | ([ImportNamespaceSpecifier(_)], [ImportDefaultSpecifier(_)])
            | ([ImportDefaultSpecifier(_)], [ImportNamespaceSpecifier(_)]) => true,
            ([.., ImportNamespaceSpecifier(_)], _) | (_, [.., ImportNamespaceSpecifier(_)]) => {
                false
            }
            _ => true,
        }
    }

    fn merge_statements(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        mut merge: impl FnMut(&mut [Statement<'a>], &mut Statement<'a>) -> bool,
    ) {
        let mut kept = 0;
        for index in 0..stmts.len() {
            let (before, [stmt, ..]) = stmts.split_at_mut(index) else { unreachable!() };
            if !merge(&mut before[..kept], stmt) {
                if kept != index {
                    stmts.swap(kept, index);
                }
                kept += 1;
            }
        }
        stmts.truncate(kept);
    }

    /// Convert a default import into a named import of the module's `default`
    /// export. This allows multiple default bindings in one import clause.
    fn default_to_named_import(
        default_specifier: ImportDeclarationSpecifier<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> ImportDeclarationSpecifier<'a> {
        let ImportDefaultSpecifier(default_specifier) = default_specifier else {
            unreachable!();
        };
        let oxc_ast::ast::ImportDefaultSpecifier { span, local, .. } = default_specifier.unbox();
        ImportDeclarationSpecifier::new_import_specifier(
            span,
            ModuleExportName::IdentifierName(IdentifierName::new(span, "default", ctx)),
            local,
            ImportOrExportKind::Value,
            ctx,
        )
    }

    fn merge_specifiers(
        target: &mut ImportDeclaration<'a>,
        source: &mut ImportDeclaration<'a>,
        ctx: &TraverseCtx<'a>,
    ) {
        let Some(mut specifiers) = source.specifiers.take() else { return };
        let Some(existing) = &mut target.specifiers else {
            target.specifiers = Some(specifiers);
            return;
        };
        if matches!(specifiers.first(), Some(ImportDefaultSpecifier(_))) {
            let default = specifiers.remove(0);
            if matches!(existing.first(), Some(ImportDefaultSpecifier(_))) {
                existing.push(Self::default_to_named_import(default, ctx));
            } else {
                existing.insert(0, default);
            }
        }
        existing.append(&mut specifiers);
    }

    /// Merge adjacent local named export declarations.
    ///
    /// ```js
    /// export { foo };
    /// export { bar as baz };
    /// // becomes
    /// export { foo, bar as baz };
    /// ```
    ///
    /// Local named exports have no runtime evaluation, so combining adjacent
    /// lists preserves module behavior while retaining the original specifiers.
    pub fn merge_exports(stmts: &mut ArenaVec<'a, Statement<'a>>, ctx: &mut TraverseCtx<'a>) {
        Self::merge_statements(stmts, |before, stmt| {
            let Statement::ExportNamedDeclaration(source) = stmt else { return false };
            let Some(Statement::ExportNamedDeclaration(target)) = before.last_mut() else {
                return false;
            };
            if target.export_kind != source.export_kind {
                return false;
            }

            target.specifiers.append(&mut source.specifiers);
            ctx.state.move_comments(source.node_id(), target.node_id());
            ctx.drop_statement(stmt);
            true
        });
    }

    /// Merge import declarations that load the same module request.
    ///
    /// ```js
    /// import { foo } from "module";
    /// import { bar } from "other";
    /// import { baz } from "module";
    /// // becomes
    /// import { foo, baz } from "module";
    /// import { bar } from "other";
    /// ```
    pub fn merge_imports(stmts: &mut ArenaVec<'a, Statement<'a>>, ctx: &mut TraverseCtx<'a>) {
        let mut import_cache: ArenaHashMap<'a, JSStr<'a>, ArenaVec<'a, usize>> =
            ArenaHashMap::new_in(ctx.allocator());
        Self::merge_statements(stmts, |before, stmt| {
            let Statement::ImportDeclaration(source) = stmt else { return false };
            let candidates =
                import_cache.entry(source.source.value).or_insert_with(|| ArenaVec::new_in(ctx));
            for &index in candidates.iter() {
                let Statement::ImportDeclaration(target) = &mut before[index] else {
                    unreachable!()
                };
                if !Self::can_merge_imports(target, source) {
                    continue;
                }
                Self::merge_specifiers(target, source, ctx);
                ctx.drop_statement(stmt);
                return true;
            }
            candidates.push(before.len());
            false
        });
    }

    fn can_reexport(
        specifiers: &[ImportDeclarationSpecifier<'a>],
        export_count: usize,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        // Every local export must refer to one of the imported bindings, and
        // every imported binding must be used exactly by this export.
        let mut references = 0;
        for specifier in specifiers {
            let supported = match specifier {
                ImportSpecifier(named) => !named.import_kind.is_type(),
                ImportDefaultSpecifier(_) => true,
                ImportNamespaceSpecifier(_) => {
                    export_count == 1 && ctx.supports_feature(ESFeature::ES2020ExportNamespaceFrom)
                }
            };
            let count = ctx.scoping().get_resolved_reference_ids(specifier.symbol_id()).len();
            if !supported || count == 0 {
                return false;
            }
            references += count;
        }
        references == export_count
    }

    /// Merge an import and a local named export into a direct
    /// re-export.
    ///
    /// ```js
    /// import { foo as bar } from "module";
    /// export { bar as baz };
    /// // becomes
    /// export { foo as baz } from "module";
    ///
    /// import * as namespace from "module";
    /// export { namespace };
    /// // becomes
    /// export * as namespace from "module";
    ///
    /// import defaultExport from "module";
    /// export { defaultExport };
    /// // becomes
    /// export { default as defaultExport } from "module";
    /// ```
    ///
    /// The import declaration can only be removed when all of its bindings are
    /// represented by the export and have no other references. This also keeps
    /// direct `eval` from observing a binding that is removed here.
    pub fn merge_import_export(stmts: &mut ArenaVec<'a, Statement<'a>>, ctx: &mut TraverseCtx<'a>) {
        if ctx.scoping().root_scope_flags().contains_direct_eval()
            || !stmts.iter().any(|stmt| matches!(stmt, Statement::ExportNamedDeclaration(_)))
        {
            return;
        }
        let mut imports: ArenaHashMap<'a, SymbolId, (u32, u32)> =
            ArenaHashMap::new_in(ctx.allocator());
        Self::merge_statements(stmts, |before, stmt| {
            if let Statement::ImportDeclaration(import) = stmt {
                if import.phase.is_none()
                    && !import.import_kind.is_type()
                    && let Some(specifiers) = &import.specifiers
                    && let Ok(statement) = u32::try_from(before.len())
                {
                    imports.extend(
                        specifiers
                            .iter()
                            .zip(0u32..)
                            .map(|(specifier, index)| (specifier.symbol_id(), (statement, index))),
                    );
                }
                return false;
            }
            let Statement::ExportNamedDeclaration(export) = stmt else { return false };
            if export.export_kind.is_type() {
                return false;
            }
            let binding = |specifier: &ExportSpecifier<'a>, ctx: &TraverseCtx<'a>| {
                let ModuleExportName::IdentifierReference(id) = &specifier.local else {
                    return None;
                };
                let symbol = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
                let &(statement, index) = imports.get(&symbol)?;
                Some((statement as usize, index as usize))
            };
            let Some((index, _)) = export.specifiers.first().and_then(|spec| binding(spec, ctx))
            else {
                return false;
            };
            let Statement::ImportDeclaration(import) = &mut before[index] else { return false };
            let ImportDeclaration { specifiers: Some(specifiers), source, with_clause, .. } =
                &mut **import
            else {
                return false;
            };
            if specifiers.len() > export.specifiers.len() {
                return false;
            }
            for specifier in &export.specifiers {
                let Some((source, _)) = binding(specifier, ctx) else { return false };
                if specifier.export_kind.is_type() || source != index {
                    return false;
                }
            }

            if !Self::can_reexport(specifiers, export.specifiers.len(), ctx) {
                return false;
            }

            // The old export contains references to the local import binding.
            // Mark those references before replacing them with the imported
            // module name.
            ctx.drop_statement(stmt);
            let Statement::ExportNamedDeclaration(export) = stmt else { unreachable!() };
            let source = source.take_in(ctx);
            let with_clause = with_clause.take();
            let replacement = if matches!(specifiers.as_slice(), [ImportNamespaceSpecifier(_)]) {
                let exported = export.specifiers.pop().unwrap().exported;
                Statement::new_export_all_declaration(
                    export.span,
                    Some(exported),
                    source,
                    with_clause,
                    export.export_kind,
                    ctx,
                )
            } else {
                for specifier in &mut export.specifiers {
                    let (_, position) = binding(specifier, ctx).unwrap();
                    specifier.local = match &specifiers[position] {
                        ImportSpecifier(named) => named.imported.clone_in(ctx.allocator()),
                        ImportDefaultSpecifier(default) => ModuleExportName::IdentifierName(
                            IdentifierName::new(default.span, "default", ctx),
                        ),
                        ImportNamespaceSpecifier(_) => unreachable!(),
                    };
                }
                Statement::new_export_from_declaration(
                    export.span,
                    export.specifiers.take_in(ctx),
                    source,
                    export.export_kind,
                    with_clause,
                    ctx,
                )
            };
            ctx.replace_statement(&mut before[index], replacement);
            true
        });
    }
}
