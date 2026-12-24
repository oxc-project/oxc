//! DTS Transformer / Transpiler
//!
//! References:
//! * <https://devblogs.microsoft.com/typescript/announcing-typescript-5-5-rc/#isolated-declarations>
//! * <https://www.typescriptlang.org/tsconfig#isolatedDeclarations>
//! * <https://github.com/microsoft/TypeScript/blob/v5.6.3/src/compiler/transformers/declarations.ts>

use std::{cell::RefCell, iter::repeat_with, mem};

use memchr::memchr;
use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::{
    Allocator, ArenaVec, CloneIn, CloneInOptions, CloneInSemanticIds, GetAllocator,
};
use oxc_ast::{
    ast::*,
    builder::{AstBuilder, GetAstBuilder},
};
use oxc_ast_visit::Visit;
use oxc_diagnostics::{Diagnostics, OxcDiagnostic};
use oxc_span::{GetSpan, SPAN, SourceType, Span};
use oxc_str::{Ident, IdentHashMap, Str};
use oxc_syntax::node::NodeId;

use crate::{diagnostics::function_with_assigning_properties, scope::ScopeTree};

mod class;
mod declaration;
mod diagnostics;
mod r#enum;
mod formal_parameter_binding_pattern;
mod function;
mod inferrer;
mod literal;
mod module;
mod return_type;
mod scope;
mod signatures;
mod types;

#[derive(Debug, Default, Clone, Copy)]
/// Options for isolated declarations generation.
pub struct IsolatedDeclarationsOptions {
    /// Do not emit declarations for code that has an `@internal` annotation in its JSDoc comment.
    /// This is an internal compiler option; use at your own risk, because the compiler does not
    /// check that the result is valid.
    ///
    /// Default: `false`
    ///
    /// ## References
    /// [TSConfig - `stripInternal`](https://www.typescriptlang.org/tsconfig/#stripInternal)
    pub strip_internal: bool,
}

#[non_exhaustive]
/// Result of an isolated declarations transform.
pub struct IsolatedDeclarationsReturn<'a> {
    /// Generated declaration program (`.d.ts` AST).
    pub program: Program<'a>,
    /// Diagnostics collected while generating declarations.
    pub diagnostics: Diagnostics,
}

/// Transformer that emits declaration-only AST from TypeScript source AST.
pub struct IsolatedDeclarations<'a> {
    ast: AstBuilder<'a>,

    /// Options for [`Self::clone_node`].
    clone_options: CloneInOptions<'a, 'a>,

    // state
    scope: ScopeTree<'a>,
    errors: RefCell<Diagnostics>,
    extra_jsdoc_owners: RefCell<FxHashMap<NodeId, NodeId>>,

    // options
    strip_internal: bool,

    /// Start position of `@internal` jsdoc annotations.
    internal_annotations: FxHashSet<u32>,
}

impl<'a> IsolatedDeclarations<'a> {
    /// Create a new isolated declarations transformer.
    pub fn new(allocator: &'a Allocator, options: IsolatedDeclarationsOptions) -> Self {
        let strip_internal = options.strip_internal;
        Self {
            ast: AstBuilder::new_fresh(allocator),
            clone_options: CloneInOptions::new(CloneInSemanticIds::With),
            strip_internal,
            internal_annotations: FxHashSet::default(),
            scope: ScopeTree::new(),
            errors: RefCell::new(Diagnostics::new()),
            extra_jsdoc_owners: RefCell::default(),
        }
    }

    /// # Errors
    ///
    /// Returns `Vec<Error>` if any errors were collected during the transformation.
    pub fn build(mut self, program: &Program<'a>) -> IsolatedDeclarationsReturn<'a> {
        self.internal_annotations = if self.strip_internal {
            Self::build_internal_annotations(program)
        } else {
            FxHashSet::default()
        };
        self.clone_options = self.clone_options.share_source_uncloned(program.source_text);
        let source_type = SourceType::d_ts();
        self.ast.counter().set(program.next_node_id.get());
        let stmts = self.transform_program(program);
        let comments = self.transform_jsdoc(&program.comments);
        let program =
            Program::new(SPAN, source_type, program.source_text, comments, None, [], stmts, &self);
        IsolatedDeclarationsReturn { program, diagnostics: self.take_errors() }
    }

    fn transform_jsdoc(&self, comments: &[Comment]) -> ArenaVec<'a, Comment> {
        let jsdoc = comments.iter().filter(|comment| comment.is_jsdoc());
        let extra = self.extra_jsdoc_owners.borrow();
        let mut result = ArenaVec::with_capacity_in(jsdoc.clone().count(), self);
        for comment in jsdoc {
            if let Some(id) = comment.node_id.get().and_then(|id| extra.get(&id)) {
                let copy = comment.clone();
                copy.node_id.set(Some(*id));
                result.push(copy);
            }
            result.push(comment.clone());
        }
        result
    }

    /// Clone `node` and its semantic IDs, sharing strings which are slices of the source text
    /// instead of copying them. The output `Program` borrows the source text anyway.
    fn clone_node<T: CloneIn<'a>>(&self, node: &T) -> T::Cloned {
        node.clone_in_with_options(&self.clone_options, self.allocator())
    }

    fn take_errors(&self) -> Diagnostics {
        mem::take(&mut self.errors.borrow_mut())
    }

    /// Add an Error
    fn error(&self, error: OxcDiagnostic) {
        self.errors.borrow_mut().push(error);
    }

    /// Build the lookup table for jsdoc `@internal`.
    fn build_internal_annotations(program: &Program<'a>) -> FxHashSet<u32> {
        let source = program.source_text.as_bytes();
        let mut set = FxHashSet::default();
        for comment in &program.comments {
            let content = comment.content_span();
            if contains_internal_tag(&source[content.start as usize..content.end as usize]) {
                set.insert(comment.attached_to);
            }
        }
        set
    }

    /// Check if the node has an `@internal` annotation.
    fn has_internal_annotation(&self, span: Span) -> bool {
        if !self.strip_internal {
            return false;
        }
        self.internal_annotations.contains(&span.start)
    }
}

impl<'a> IsolatedDeclarations<'a> {
    fn transform_program(&mut self, program: &Program<'a>) -> ArenaVec<'a, Statement<'a>> {
        let has_import_or_export = program.body.iter().any(Statement::is_module_declaration);

        if has_import_or_export {
            self.transform_statements_on_demand(&program.body)
        } else {
            self.transform_program_without_module_declaration(&program.body)
        }
    }

    fn transform_program_without_module_declaration(
        &mut self,
        stmts: &ArenaVec<'a, Statement<'a>>,
    ) -> ArenaVec<'a, Statement<'a>> {
        self.report_error_for_expando_function(stmts, true);

        let mut stmts = stmts
            .iter()
            .filter(|stmt| stmt.is_declaration() && !self.has_internal_annotation(stmt.span()))
            .collect::<Vec<_>>();

        Self::remove_function_overloads_implementation(&mut stmts);

        // `from_iter_in`'s closure needs `&mut self` (`self.transform_declaration`),
        // so the allocator can't be borrowed from `self` simultaneously — extract it first
        let allocator = self.allocator();
        ArenaVec::from_iter_in(
            stmts.iter().map(|stmt| {
                if let Some(new_decl) = self.transform_declaration(stmt.to_declaration(), false) {
                    Statement::from(new_decl)
                } else {
                    self.clone_node(*stmt)
                }
            }),
            &allocator,
        )
    }

    fn transform_statements_on_demand(
        &mut self,
        stmts: &ArenaVec<'a, Statement<'a>>,
    ) -> ArenaVec<'a, Statement<'a>> {
        self.report_error_for_expando_function(stmts, false);

        let mut stmts = stmts
            .iter()
            .filter(|stmt| {
                (stmt.is_declaration() || stmt.is_module_declaration())
                    && !self.has_internal_annotation(stmt.span())
            })
            .collect::<Vec<_>>();
        Self::remove_function_overloads_implementation(&mut stmts);

        // https://github.com/microsoft/TypeScript/pull/58912
        let mut need_empty_export_marker = true;

        let mut transformed_stmts: Vec<Option<Statement<'a>>> =
            repeat_with(|| None).take(stmts.len()).collect();
        let mut transformed_count: usize = 0;
        let mut transformed_variable_declarator: FxHashMap<Span, VariableDeclarator<'a>> =
            FxHashMap::default();
        // When transforming `export default` with expression or `export = expression`,
        // we will emit an extra variable declaration to store the inferred type of expression
        let mut extra_export_var_statement = None;

        // 1. Collect all declarations, module declarations
        // 2. Transform export declarations
        // 3. Collect all bindings / reference from module declarations
        // 4. Collect transformed indexes
        for (idx, &stmt) in stmts.iter().enumerate() {
            match stmt {
                match_declaration!(Statement) => {
                    if let Statement::TSExternalModuleDeclaration(decl) = stmt {
                        // `declare module "foo" { ... }`
                        // We need to emit it anyway
                        let mut decl = self.clone_node(decl);
                        // Remove export keyword from all statements in `declare module "xxx" { ... }`
                        if let Some(body) = &mut decl.body {
                            self.strip_export_keyword(&mut body.body);
                        }

                        // We need to visit the module declaration to collect all references
                        self.scope.visit_ts_external_module_declaration(decl.as_ref());

                        transformed_stmts[idx] = Some(Statement::TSExternalModuleDeclaration(decl));
                        transformed_count += 1;
                    } else if let Statement::TSGlobalDeclaration(decl) = stmt {
                        // `declare global { ... }`
                        // We need to emit it anyway
                        let decl = self.clone_node(decl);
                        // We need to visit the module declaration to collect all references
                        self.scope.visit_ts_global_declaration(decl.as_ref());

                        transformed_stmts[idx] = Some(Statement::TSGlobalDeclaration(decl));
                        transformed_count += 1;
                    }
                }
                match_module_declaration!(Statement) => {
                    match stmt.to_module_declaration() {
                        ModuleDeclaration::TSExportAssignment(decl) => {
                            if let Some((var_decl, new_decl)) =
                                self.transform_ts_export_assignment(decl)
                            {
                                if let Some(var_decl) = var_decl {
                                    self.scope.visit_statement(&var_decl);
                                    extra_export_var_statement = Some(var_decl);
                                }

                                self.scope.visit_statement(&new_decl);
                                transformed_stmts[idx] = Some(new_decl);
                            } else {
                                self.scope.visit_ts_export_assignment(decl);
                                transformed_stmts[idx] = Some(self.clone_node(stmt));
                            }
                            transformed_count += 1;
                            need_empty_export_marker = false;
                        }
                        ModuleDeclaration::ExportDefaultDeclaration(decl) => {
                            if let Some((var_decl, new_decl)) =
                                self.transform_export_default_declaration(decl)
                            {
                                if let Some(var_decl) = var_decl {
                                    self.scope.visit_statement(&var_decl);
                                    extra_export_var_statement = Some(var_decl);
                                }

                                self.scope.visit_statement(&new_decl);
                                transformed_stmts[idx] = Some(new_decl);
                            } else {
                                self.scope.visit_export_default_declaration(decl);
                                transformed_stmts[idx] = Some(self.clone_node(stmt));
                            }
                            transformed_count += 1;
                            need_empty_export_marker = false;
                        }
                        ModuleDeclaration::ExportAllDeclaration(decl) => {
                            let new_decl = self.transform_export_all_declaration(decl);
                            self.scope.visit_export_all_declaration(&new_decl);
                            transformed_stmts[idx] =
                                Some(Statement::ExportAllDeclaration(new_decl));
                            transformed_count += 1;
                            need_empty_export_marker = false;
                        }

                        ModuleDeclaration::ExportDeclaration(decl) => {
                            if let Some(new_decl) = self.transform_export_declaration(decl) {
                                self.scope.visit_export_declaration(&new_decl);
                                transformed_stmts[idx] =
                                    Some(Statement::ExportDeclaration(new_decl));
                            } else {
                                self.scope.visit_export_declaration(decl);
                                transformed_stmts[idx] = Some(self.clone_node(stmt));
                            }
                            transformed_count += 1;
                        }
                        ModuleDeclaration::ExportNamedDeclaration(decl) => {
                            need_empty_export_marker = false;
                            self.scope.visit_export_named_declaration(decl);
                            transformed_stmts[idx] = Some(self.clone_node(stmt));
                            transformed_count += 1;
                        }
                        ModuleDeclaration::ExportFromDeclaration(decl) => {
                            let new_decl = self.transform_export_from_declaration(decl);
                            need_empty_export_marker = false;
                            self.scope.visit_export_from_declaration(&new_decl);
                            transformed_stmts[idx] =
                                Some(Statement::ExportFromDeclaration(new_decl));
                            transformed_count += 1;
                        }
                        ModuleDeclaration::ImportDeclaration(_) => {
                            // We must transform this in the end, because we need to know all references
                        }
                        module_declaration @ ModuleDeclaration::TSNamespaceExportDeclaration(_) => {
                            self.scope.visit_module_declaration(module_declaration);
                            transformed_stmts[idx] = Some(self.clone_node(stmt));
                            transformed_count += 1;
                        }
                    }
                }
                _ => {}
            }
        }

        let last_transformed_len = transformed_count + transformed_variable_declarator.len();
        // 5. Transform statements until no more transformation can be done
        let mut changed = true;
        while changed {
            changed = false;
            for (idx, stmt) in stmts.iter().enumerate() {
                if transformed_stmts[idx].is_some() {
                    continue;
                }
                let Some(decl) = stmt.as_declaration() else { continue };

                if let Declaration::VariableDeclaration(declaration) = decl {
                    let mut all_declarator_has_transformed = true;
                    for declarator in &declaration.declarations {
                        if transformed_variable_declarator.contains_key(&declarator.span) {
                            continue;
                        }

                        if let Some(new_declarator) =
                            self.transform_variable_declarator(declarator, declaration.kind, true)
                        {
                            self.scope.visit_variable_declarator(&new_declarator);
                            transformed_variable_declarator.insert(declarator.span, new_declarator);
                            changed = true;
                        } else {
                            all_declarator_has_transformed = false;
                        }
                    }
                    if all_declarator_has_transformed {
                        let declarations = ArenaVec::from_iter_in(
                            declaration.declarations.iter().map(|declarator| {
                                transformed_variable_declarator.remove(&declarator.span).unwrap()
                            }),
                            self,
                        );
                        let decl = self.transform_variable_declaration_with_new_declarations(
                            declaration,
                            declarations,
                        );
                        transformed_stmts[idx] = Some(Statement::VariableDeclaration(decl));
                        transformed_count += 1;
                    }
                } else if let Some(new_decl) = self.transform_declaration(decl, true) {
                    self.scope.visit_declaration(&new_decl);
                    transformed_stmts[idx] = Some(Statement::from(new_decl));
                    transformed_count += 1;
                    changed = true;
                }
            }
        }

        // If any declaration is transformed in previous step, we don't need to add empty export marker
        if last_transformed_len != 0 && last_transformed_len == transformed_count {
            need_empty_export_marker = false;
        }

        // 6. Transform variable/using declarations, import statements, remove unused imports
        let mut new_stmts = ArenaVec::with_capacity_in(
            stmts.len()
                + usize::from(extra_export_var_statement.is_some())
                + usize::from(need_empty_export_marker),
            self,
        );
        for (idx, stmt) in stmts.into_iter().enumerate() {
            if let Some(new_stmt) = transformed_stmts[idx].take() {
                if matches!(
                    new_stmt,
                    Statement::ExportDefaultDeclaration(_) | Statement::TSExportAssignment(_)
                ) && let Some(export_external_var_statement) = extra_export_var_statement.take()
                {
                    new_stmts.push(export_external_var_statement);
                }
                new_stmts.push(new_stmt);
                continue;
            }
            match stmt {
                Statement::ImportDeclaration(decl) => {
                    // We must transform this in the end, because we need to know all references
                    if decl.specifiers.is_none() {
                        new_stmts.push(self.clone_node(stmt));
                    } else if let Some(new_decl) = self.transform_import_declaration(decl) {
                        new_stmts.push(Statement::ImportDeclaration(new_decl));
                    }
                }
                Statement::VariableDeclaration(decl) if decl.declarations.len() > 1 => {
                    // Remove unreferenced declarations
                    let declarations = ArenaVec::from_iter_in(
                        decl.declarations.iter().filter_map(|declarator| {
                            transformed_variable_declarator.remove(&declarator.span)
                        }),
                        self,
                    );
                    if declarations.is_empty() {
                        continue;
                    }
                    let decl = self
                        .transform_variable_declaration_with_new_declarations(decl, declarations);
                    new_stmts.push(Statement::VariableDeclaration(decl));
                }
                _ => {}
            }
        }

        if need_empty_export_marker {
            let kind = ImportOrExportKind::Value;
            new_stmts.push(Statement::new_export_named_declaration(SPAN, [], kind, self));
        } else if self.scope.is_ts_module_block() {
            // If we are in a module block and we don't need to add `export {}`, in that case we need to remove `export` keyword from all ExportNamedDeclaration
            // <https://github.com/microsoft/TypeScript/blob/a709f9899c2a544b6de65a0f2623ecbbe1394eab/src/compiler/transformers/declarations.ts#L1556-L1563>
            self.strip_export_keyword(&mut new_stmts);
        }

        new_stmts
    }

    fn remove_function_overloads_implementation(stmts: &mut Vec<&Statement<'a>>) {
        let mut last_function_name: Option<Str<'a>> = None;
        let mut is_export_default_function_overloads = false;

        stmts.retain(move |&stmt| match stmt {
            Statement::FunctionDeclaration(func) => {
                let name: Str<'a> = func
                    .id
                    .as_ref()
                    .unwrap_or_else(|| {
                        unreachable!(
                            "Only export default function declaration is allowed to have no name"
                        )
                    })
                    .name
                    .into();

                if func.body.is_some() {
                    if last_function_name.as_ref().is_some_and(|last_name| *last_name == name) {
                        return false;
                    }
                } else {
                    last_function_name = Some(name);
                }
                true
            }
            Statement::ExportDeclaration(decl) => {
                if let Declaration::FunctionDeclaration(func) = &decl.declaration {
                    let name: Str<'a> = func
                        .id
                        .as_ref()
                        .unwrap_or_else(|| {
                            unreachable!(
                            "Only export default function declaration is allowed to have no name"
                        )
                        })
                        .name
                        .into();
                    if func.body.is_some() {
                        if last_function_name.as_ref().is_some_and(|last_name| *last_name == name) {
                            return false;
                        }
                    } else {
                        last_function_name = Some(name);
                    }
                    true
                } else {
                    true
                }
            }
            Statement::ExportDefaultDeclaration(decl) => {
                if let ExportDefaultDeclarationKind::FunctionDeclaration(func) = &decl.declaration {
                    if is_export_default_function_overloads && func.body.is_some() {
                        is_export_default_function_overloads = false;
                        return false;
                    }
                    is_export_default_function_overloads = true;
                    true
                } else {
                    is_export_default_function_overloads = false;
                    true
                }
            }
            _ => true,
        });
    }

    /// Collect value declarations exported from a namespace into `assignable_properties`.
    /// Ambient namespace members are implicitly exported, but the namespace's own export status
    /// still determines which function declaration it can merge with.
    fn collect_namespace_properties(
        decl: &TSNamespaceDeclaration<'a>,
        is_exported: bool,
        assignable_properties: &mut FxHashMap<(&'a str, bool), FxHashSet<Str<'a>>>,
    ) {
        if decl.kind != TSNamespaceDeclarationKind::Namespace {
            return;
        }
        let ident = &decl.id;
        let TSNamespaceDeclarationBody::TSModuleBlock(block) = &decl.body else { return };
        for stmt in &block.body {
            let declaration = match stmt {
                Statement::ExportDeclaration(decl) => Some(&decl.declaration),
                _ if decl.declare => stmt.as_declaration(),
                _ => None,
            };
            match declaration {
                Some(Declaration::VariableDeclaration(var)) => {
                    for declarator in &var.declarations {
                        if let Some(name) = declarator.id.get_identifier_name() {
                            assignable_properties
                                .entry((ident.name.as_str(), is_exported))
                                .or_default()
                                .insert(name.into());
                        }
                    }
                }
                Some(Declaration::FunctionDeclaration(func)) => {
                    if let Some(name) = func.name() {
                        assignable_properties
                            .entry((ident.name.as_str(), is_exported))
                            .or_default()
                            .insert(name.into());
                    }
                }
                Some(Declaration::ClassDeclaration(cls)) => {
                    if let Some(id) = cls.id.as_ref() {
                        assignable_properties
                            .entry((ident.name.as_str(), is_exported))
                            .or_default()
                            .insert(id.name.into());
                    }
                }
                Some(Declaration::TSEnumDeclaration(decl)) => {
                    assignable_properties
                        .entry((ident.name.as_str(), is_exported))
                        .or_default()
                        .insert(decl.id.name.into());
                }
                _ => {}
            }
        }
    }

    fn expando_assignment<'b>(
        stmt: &'b ExpressionStatement<'a>,
    ) -> Option<(Ident<'a>, &'b StaticMemberExpression<'a>)> {
        if let Expression::AssignmentExpression(assignment) = &stmt.expression
            && let AssignmentTarget::StaticMemberExpression(member) = &assignment.left
            && let Expression::Identifier(ident) = &member.object
        {
            Some((ident.name, member))
        } else {
            None
        }
    }

    fn report_error_for_expando_function(
        &self,
        stmts: &ArenaVec<'a, Statement<'a>>,
        include_unexported: bool,
    ) {
        #[derive(Default)]
        struct Candidate {
            has_overload: bool,
            can_expando: bool,
            exported: bool,
            namespace_mergeable: bool,
        }

        let mut candidates = IdentHashMap::<Candidate>::default();
        let mut end = 0;
        for (index, stmt) in stmts.iter().enumerate() {
            if let Statement::ExpressionStatement(stmt) = stmt
                && let Some((name, _)) = Self::expando_assignment(stmt)
            {
                candidates.entry(name).or_default();
                end = index + 1;
            }
        }

        let mut assignable_properties_for_namespace =
            FxHashMap::<(&str, bool), FxHashSet<Str>>::default();
        for stmt in &stmts[..end] {
            let mut record_function = |func: &Function<'a>, exported: bool| {
                let Some(name) = func.name() else { return };
                let Some(candidate) = candidates.get_mut(&name) else { return };
                let is_internal = self.has_internal_annotation(stmt.span());
                if func.body.is_none() {
                    candidate.has_overload |= !is_internal;
                } else if (!is_internal || candidate.has_overload)
                    && (exported || include_unexported || self.scope.has_value_reference(name))
                {
                    candidate.can_expando = true;
                    candidate.exported |= exported;
                    candidate.namespace_mergeable = true;
                }
            };

            let (decl, exported) = match stmt {
                Statement::ExportDeclaration(decl) => (&decl.declaration, true),
                Statement::ExportDefaultDeclaration(decl) => {
                    if let ExportDefaultDeclarationKind::FunctionDeclaration(func) =
                        &decl.declaration
                    {
                        record_function(func, true);
                    }
                    continue;
                }
                Statement::ExpressionStatement(stmt) => {
                    if let Some((name, member)) = Self::expando_assignment(stmt)
                        && let Some(candidate) = candidates.get(&name)
                        && candidate.can_expando
                        && ![true, false].into_iter().any(|namespace_is_exported| {
                            (namespace_is_exported
                                || (!candidate.exported && candidate.namespace_mergeable))
                                && assignable_properties_for_namespace
                                    .get(&(name.as_str(), namespace_is_exported))
                                    .is_some_and(|properties| {
                                        properties.contains(member.property.name.as_str())
                                    })
                        })
                    {
                        self.error(function_with_assigning_properties(member.span));
                    }
                    continue;
                }
                _ => {
                    let Some(decl) = stmt.as_declaration() else { continue };
                    (decl, false)
                }
            };
            match decl {
                Declaration::FunctionDeclaration(func) => record_function(func, exported),
                Declaration::VariableDeclaration(decl) => {
                    for declarator in &decl.declarations {
                        if declarator.type_annotation.is_none()
                            && declarator.init.as_ref().is_some_and(Expression::is_function)
                            && let Some(name) = declarator.id.get_identifier_name()
                            && let Some(candidate) = candidates.get_mut(&name)
                            && (exported
                                || include_unexported
                                || self.scope.has_value_reference(name))
                            && !self.has_internal_annotation(stmt.span())
                        {
                            candidate.can_expando = true;
                            candidate.exported |= exported;
                        }
                    }
                }
                Declaration::TSNamespaceDeclaration(decl)
                    if candidates.contains_key(&decl.id.name) =>
                {
                    Self::collect_namespace_properties(
                        decl,
                        exported,
                        &mut assignable_properties_for_namespace,
                    );
                }
                _ => {}
            }
        }
    }

    fn is_declare(&self) -> bool {
        // If we are in a module block, we don't need to add declare
        !self.scope.is_ts_module_block()
    }
}

/// Whether the text of a comment contains `@internal`.
///
/// Most comments contain no `@`, so search for that single byte first.
fn contains_internal_tag(mut text: &[u8]) -> bool {
    while let Some(at_sign_index) = memchr(b'@', text) {
        text = &text[at_sign_index + 1..];
        if text.starts_with(b"internal") {
            return true;
        }
    }
    false
}

impl<'a> GetAllocator<'a> for IsolatedDeclarations<'a> {
    #[inline]
    fn allocator(&self) -> &'a Allocator {
        self.ast.allocator()
    }
}

impl<'a> GetAstBuilder<'a> for IsolatedDeclarations<'a> {
    type Builder = AstBuilder<'a>;

    #[inline]
    fn builder(&self) -> &AstBuilder<'a> {
        &self.ast
    }
}
