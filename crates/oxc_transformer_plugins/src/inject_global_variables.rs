use std::{borrow::Cow, sync::Arc};

use cow_utils::CowUtils;

use oxc_allocator::{Allocator, ArenaBox, ArenaVec, GetAllocator};
use oxc_ast::{
    ast::*,
    builder::{AstBuilder, GetAstBuilder},
};
use oxc_ast_visit::Visit;
use oxc_semantic::{ReferenceFlags, Scoping, SymbolFlags};
use oxc_span::SPAN;
use oxc_str::{CompactStr, format_compact_str};
use oxc_syntax::identifier;
use oxc_traverse::{Traverse, traverse_mut};

use super::{
    DotDefineMemberExpression, TraverseCtx,
    reference_deleter::ReferenceDeleter,
    replace_global_defines::{DotDefine, ReplaceGlobalDefines},
};

#[derive(Debug, Clone)]
pub struct InjectGlobalVariablesConfig {
    injects: Arc<[InjectImport]>,
}

impl InjectGlobalVariablesConfig {
    pub fn new(injects: Vec<InjectImport>) -> Self {
        Self { injects: Arc::from(injects) }
    }
}

#[derive(Debug, Clone)]
pub struct InjectImport {
    /// `import _ from `source`
    source: CompactStr,
    specifier: InjectImportSpecifier,
    /// value to be replaced for `specifier.local` if it's a `StaticMemberExpression` in the form of `foo.bar.baz`.
    replace_value: Option<CompactStr>,
}

impl InjectImport {
    pub fn named_specifier(source: &str, imported: Option<&str>, local: &str) -> InjectImport {
        InjectImport {
            source: CompactStr::from(source),
            specifier: InjectImportSpecifier::Specifier {
                imported: imported.map(CompactStr::from),
                local: CompactStr::from(local),
            },
            replace_value: Self::replace_name(local),
        }
    }

    pub fn namespace_specifier(source: &str, local: &str) -> InjectImport {
        InjectImport {
            source: CompactStr::from(source),
            specifier: InjectImportSpecifier::NamespaceSpecifier { local: CompactStr::from(local) },
            replace_value: Self::replace_name(local),
        }
    }

    pub fn default_specifier(source: &str, local: &str) -> InjectImport {
        InjectImport {
            source: CompactStr::from(source),
            specifier: InjectImportSpecifier::DefaultSpecifier { local: CompactStr::from(local) },
            replace_value: Self::replace_name(local),
        }
    }

    fn replace_name(local: &str) -> Option<CompactStr> {
        match local.cow_replace('.', "_") {
            Cow::Owned(local) => Some(format_compact_str!("$inject_{local}")),
            Cow::Borrowed(_) => None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum InjectImportSpecifier {
    /// `import { local } from "source"`
    /// `import { default as local } from "source"` when `imported` is `None`
    Specifier { imported: Option<CompactStr>, local: CompactStr },
    /// import * as local from "source"
    NamespaceSpecifier { local: CompactStr },
    /// import local from "source"
    DefaultSpecifier { local: CompactStr },
}

impl InjectImportSpecifier {
    fn local(&self) -> &CompactStr {
        match self {
            Self::Specifier { local, .. }
            | Self::NamespaceSpecifier { local, .. }
            | Self::DefaultSpecifier { local, .. } => local,
        }
    }
}

/// Wrapper around `DotDefine` which caches the `Str` to replace with.
/// `value_str` is populated lazily when first replacement happens.
/// If no replacement is made, `value_str` remains `None`.
struct DotDefineState<'a> {
    dot_define: DotDefine,
    value_str: Option<Str<'a>>,
}

impl From<&InjectImport> for DotDefineState<'_> {
    fn from(inject: &InjectImport) -> Self {
        let parts = inject.specifier.local().split('.').map(CompactStr::from).collect::<Vec<_>>();
        let value = inject.replace_value.clone().unwrap();
        let dot_define = DotDefine { parts, value };
        Self { dot_define, value_str: None }
    }
}

#[must_use]
pub struct InjectGlobalVariablesReturn {
    pub scoping: Scoping,
    pub changed: bool,
}

/// Injects import statements for global variables.
///
/// References:
///
/// * <https://www.npmjs.com/package/@rollup/plugin-inject>
pub struct InjectGlobalVariables<'a> {
    ast: AstBuilder<'a>,
    config: InjectGlobalVariablesConfig,

    // states
    /// Dot defines derived from the config.
    dot_defines: Vec<DotDefineState<'a>>,

    /// Locals of the dot defines which replaced a member expression.
    replaced_dot_defines: Vec</* local */ CompactStr>,

    changed: bool,
}

impl<'a> Traverse<'a, ()> for InjectGlobalVariables<'a> {
    fn enter_expression(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        self.replace_dot_defines(expr, ctx);
    }
}

impl<'a> InjectGlobalVariables<'a> {
    pub fn new(allocator: &'a Allocator, config: InjectGlobalVariablesConfig) -> Self {
        Self {
            ast: AstBuilder::new_fresh(allocator),
            config,
            dot_defines: vec![],
            replaced_dot_defines: vec![],
            changed: false,
        }
    }

    fn mark_as_changed(&mut self) {
        self.changed = true;
    }

    pub fn build(
        &mut self,
        scoping: Scoping,
        program: &mut Program<'a>,
    ) -> InjectGlobalVariablesReturn {
        let mut scoping = scoping;
        self.ast.set_counter(program.next_node_id);
        self.replaced_dot_defines.clear();
        self.changed = false;

        // Step 1: slow path where visiting the AST is required to replace dot defines.
        let dot_defines = self
            .config
            .injects
            .iter()
            .filter(|i| i.replace_value.is_some())
            .map(DotDefineState::from)
            .collect::<Vec<_>>();

        if !dot_defines.is_empty() {
            self.dot_defines = dot_defines;
            scoping = traverse_mut(self, self.allocator(), program, scoping, ());
        }

        // Step 2: find all the injects that are referenced.
        let injects = self
            .config
            .injects
            .iter()
            .filter(|i| {
                match &i.replace_value {
                    Some(replace_value) => {
                        self.replaced_dot_defines.iter().any(|local| local == replace_value)
                    }
                    // References in replaced member expressions have been deleted, so `Buffer` is
                    // dropped for the `Buffer` + `Buffer.isBuffer` combo when the member
                    // expressions were the module's sole references to it.
                    _ => scoping
                        .root_unresolved_references()
                        .contains_key(i.specifier.local().as_str()),
                }
            })
            .cloned()
            .collect::<Vec<_>>();

        if injects.is_empty() {
            return InjectGlobalVariablesReturn { scoping, changed: self.changed };
        }

        self.inject_imports(&injects, program, &mut scoping);

        InjectGlobalVariablesReturn { scoping, changed: self.changed }
    }

    fn inject_imports(
        &mut self,
        injects: &[InjectImport],
        program: &mut Program<'a>,
        scoping: &mut Scoping,
    ) {
        let imports = injects.iter().map(|inject| {
            let specifier = self.inject_import_to_specifier(inject);
            Self::bind_import_specifier(&specifier, scoping);
            let specifiers = Some(ArenaVec::from_value_in(specifier, self));
            let source =
                StringLiteral::new(SPAN, Str::from_str_in(&inject.source, self), None, self);
            let kind = ImportOrExportKind::Value;
            let import_decl = ModuleDeclaration::new_import_declaration(
                SPAN, specifiers, source, None, None, kind, self,
            );
            Statement::from(import_decl)
        });
        program.body.splice(0..0, imports);
        self.mark_as_changed();
    }

    /// Create a symbol for an injected import, and resolve the unresolved references to it.
    fn bind_import_specifier(specifier: &ImportDeclarationSpecifier<'a>, scoping: &mut Scoping) {
        let local = specifier.local();
        let root_scope_id = scoping.root_scope_id();
        let symbol_id = scoping.create_symbol(
            SPAN,
            local.name,
            SymbolFlags::Import,
            root_scope_id,
            specifier.node_id(),
        );
        scoping.add_binding(root_scope_id, local.name, symbol_id);
        local.symbol_id.set(Some(symbol_id));

        let reference_ids = scoping
            .root_unresolved_references()
            .get(local.name.as_str())
            .map(|reference_ids| reference_ids.iter().copied().collect::<Vec<_>>());
        for reference_id in reference_ids.into_iter().flatten() {
            scoping.get_reference_mut(reference_id).set_symbol_id(symbol_id);
            scoping.add_resolved_reference(symbol_id, reference_id);
            scoping.delete_root_unresolved_reference(local.name, reference_id);
        }
    }

    fn inject_import_to_specifier(&self, inject: &InjectImport) -> ImportDeclarationSpecifier<'a> {
        match &inject.specifier {
            InjectImportSpecifier::Specifier { imported, local } => {
                let imported = match imported {
                    Some(imported_name) => {
                        let imported_name = Str::from_str_in(imported_name, self);
                        if identifier::is_identifier_name(&imported_name) {
                            ModuleExportName::new_identifier_name(SPAN, imported_name, self)
                        } else {
                            ModuleExportName::new_string_literal(SPAN, imported_name, None, self)
                        }
                    }
                    None => ModuleExportName::new_identifier_name(SPAN, "default", self),
                };

                let local = inject.replace_value.as_ref().unwrap_or(local).as_str();

                ImportDeclarationSpecifier::new_import_specifier(
                    SPAN,
                    imported,
                    BindingIdentifier::new(SPAN, Str::from_str_in(local, self), self),
                    ImportOrExportKind::Value,
                    self,
                )
            }
            InjectImportSpecifier::DefaultSpecifier { local } => {
                let local = inject.replace_value.as_ref().unwrap_or(local).as_str();
                let local = BindingIdentifier::new(SPAN, Str::from_str_in(local, self), self);
                ImportDeclarationSpecifier::new_import_default_specifier(SPAN, local, self)
            }
            InjectImportSpecifier::NamespaceSpecifier { local } => {
                let local = inject.replace_value.as_ref().unwrap_or(local).as_str();
                let local = BindingIdentifier::new(SPAN, Str::from_str_in(local, self), self);
                ImportDeclarationSpecifier::new_import_namespace_specifier(SPAN, local, self)
            }
        }
    }

    fn replace_dot_defines(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        match expr {
            Expression::StaticMemberExpression(member) => {
                for DotDefineState { dot_define, value_str } in &mut self.dot_defines {
                    if ReplaceGlobalDefines::is_dot_define(
                        ctx.scoping(),
                        ctx.current_scope_flags(),
                        dot_define,
                        DotDefineMemberExpression::StaticMemberExpression(member),
                    ) {
                        // If this is first replacement made for this dot define,
                        // create `Str` for replacement, and record in `replaced_dot_defines`
                        let value_str = *value_str.get_or_insert_with(|| {
                            self.replaced_dot_defines.push(dot_define.value.clone());
                            Str::from_str_in(dot_define.value.as_str(), &self.ast)
                        });

                        let reference_id =
                            ctx.create_unbound_reference(value_str.into(), ReferenceFlags::Read);
                        let value = IdentifierReference::new_with_reference_id(
                            SPAN,
                            value_str,
                            reference_id,
                            self,
                        );
                        let old_expr = std::mem::replace(
                            expr,
                            Expression::Identifier(ArenaBox::new_in(value, self)),
                        );
                        ReferenceDeleter::new(ctx.scoping_mut()).visit_expression(&old_expr);
                        self.mark_as_changed();
                        break;
                    }
                }
            }
            Expression::ImportMeta(_) => {
                for DotDefineState { dot_define, value_str } in &mut self.dot_defines {
                    // Check if dot_define is exactly ["import", "meta"]
                    if dot_define.parts.len() == 2
                        && dot_define.parts[0].as_str() == "import"
                        && dot_define.parts[1].as_str() == "meta"
                    {
                        // If this is first replacement made for this dot define,
                        // create `Str` for replacement, and record in `replaced_dot_defines`
                        let value_str = *value_str.get_or_insert_with(|| {
                            self.replaced_dot_defines.push(dot_define.value.clone());
                            Str::from_str_in(dot_define.value.as_str(), &self.ast)
                        });

                        let reference_id =
                            ctx.create_unbound_reference(value_str.into(), ReferenceFlags::Read);
                        let value = IdentifierReference::new_with_reference_id(
                            SPAN,
                            value_str,
                            reference_id,
                            self,
                        );
                        let old_expr = std::mem::replace(
                            expr,
                            Expression::Identifier(ArenaBox::new_in(value, self)),
                        );
                        ReferenceDeleter::new(ctx.scoping_mut()).visit_expression(&old_expr);
                        self.mark_as_changed();
                        break;
                    }
                }
            }
            _ => {}
        }
    }
}

impl<'a> GetAllocator<'a> for InjectGlobalVariables<'a> {
    #[inline]
    fn allocator(&self) -> &'a Allocator {
        self.ast.allocator()
    }
}

impl<'a> GetAstBuilder<'a> for InjectGlobalVariables<'a> {
    type Builder = AstBuilder<'a>;

    #[inline]
    fn builder(&self) -> &AstBuilder<'a> {
        &self.ast
    }
}
