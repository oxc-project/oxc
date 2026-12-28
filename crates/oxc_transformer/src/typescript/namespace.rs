use oxc_allocator::{ArenaBox, ArenaVec, ReplaceWith, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::VisitJs;
use oxc_ecmascript::BoundNames;
use oxc_span::{SPAN, Span};
use oxc_syntax::{
    operator::{AssignmentOperator, LogicalOperator},
    reference::ReferenceId,
    scope::{ScopeFlags, ScopeId},
    symbol::{SymbolFlags, SymbolId},
};
use oxc_traverse::{BoundIdentifier, Traverse};
use rustc_hash::FxHashMap;

use crate::{context::TraverseCtx, state::TransformState};

use super::{
    EraseReferences, TypeScriptOptions,
    diagnostics::{ambient_module_nested, namespace_exporting_non_const, namespace_not_supported},
};

pub struct TypeScriptNamespace<'a> {
    pub(super) exported_enum_namespaces: FxHashMap<SymbolId, BoundIdentifier<'a>>,
    // Options
    allow_namespaces: bool,
}

impl TypeScriptNamespace<'_> {
    pub fn new(options: &TypeScriptOptions) -> Self {
        Self {
            allow_namespaces: options.allow_namespaces,
            exported_enum_namespaces: FxHashMap::default(),
        }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for TypeScriptNamespace<'a> {
    // `namespace Foo { }` -> `let Foo; (function (_Foo) { })(Foo || (Foo = {}));`
    fn enter_program(&mut self, program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        // namespace declaration is only allowed at the top level
        if !has_namespace(program.body.as_slice()) {
            return;
        }

        // Recreate the statements vec for memory efficiency.
        // Inserting the `let` declaration multiple times will reallocate the whole statements vec
        // every time a namespace declaration is encountered. Pre-size to the current body length
        // (a lower bound — namespaces expand) to avoid the growth reallocations for the common
        // pass-through statements.
        let mut new_stmts = ArenaVec::with_capacity_in(program.body.len(), ctx);

        Self::mark_type_only_aliases(&mut program.body, ctx);
        for stmt in program.body.take_in(ctx) {
            match stmt {
                Statement::TSExternalModuleDeclaration(decl) => {
                    if !self.allow_namespaces {
                        ctx.state.error(namespace_not_supported(decl.span));
                    }

                    Self::handle_external(&decl, ctx);
                    continue;
                }
                Statement::TSNamespaceDeclaration(decl) => {
                    if !self.allow_namespaces {
                        ctx.state.error(namespace_not_supported(decl.span));
                    }

                    self.handle_nested(decl, /* is_export */ false, &mut new_stmts, None, ctx);
                    continue;
                }
                Statement::TSGlobalDeclaration(decl) => {
                    EraseReferences(ctx.scoping_mut()).visit_ts_global_declaration(&decl);
                    if !self.allow_namespaces {
                        ctx.state.error(namespace_not_supported(decl.span));
                    }
                    continue;
                }
                Statement::ExportDeclaration(export_decl)
                    if {
                        let declaration = &export_decl.declaration;
                        // Note: No need to check for `TSGlobalDeclaration` here, as it can't be exported
                        debug_assert!(!matches!(declaration, Declaration::TSGlobalDeclaration(_)));
                        matches!(declaration, Declaration::TSExternalModuleDeclaration(module_decl) if !module_decl.declare)
                            || matches!(declaration, Declaration::TSNamespaceDeclaration(namespace_decl) if !namespace_decl.declare)
                    } =>
                {
                    match export_decl.unbox().declaration {
                        Declaration::TSExternalModuleDeclaration(decl) => {
                            if !self.allow_namespaces {
                                ctx.state.error(namespace_not_supported(decl.span));
                            }
                            Self::handle_external(&decl, ctx);
                        }
                        Declaration::TSNamespaceDeclaration(decl) => {
                            if !self.allow_namespaces {
                                ctx.state.error(namespace_not_supported(decl.span));
                            }
                            self.handle_nested(
                                decl,
                                /* is_export */ true,
                                &mut new_stmts,
                                None,
                                ctx,
                            );
                        }
                        _ => unreachable!(),
                    }
                    continue;
                }
                _ => {}
            }

            new_stmts.push(stmt);
        }

        program.body = new_stmts;
    }
}

impl<'a> TypeScriptNamespace<'a> {
    fn namespace_alias<'s>(
        stmt: &'s mut Statement<'a>,
    ) -> Option<(&'s mut TSImportEqualsDeclaration<'a>, ReferenceId)> {
        let import = match stmt {
            Statement::ExportDeclaration(export) => {
                let Declaration::TSImportEqualsDeclaration(import) = &mut export.declaration else {
                    return None;
                };
                import
            }
            Statement::TSImportEqualsDeclaration(import) => import,
            _ => return None,
        };
        let root = match &import.module_reference {
            TSModuleReference::IdentifierReference(ident) => ident,
            TSModuleReference::QualifiedName(name) => name.left.get_identifier_reference()?,
            TSModuleReference::ExternalModuleReference(_) => return None,
        };
        let id = root.reference_id();
        Some((import, id))
    }

    // Resolve aliases before lowering nested namespaces. An exported alias can refer to
    // a later import, and lowering it would introduce both a read and a property assignment.
    fn mark_type_only_aliases(stmts: &mut [Statement<'a>], ctx: &mut TraverseCtx<'a>) {
        let scoping = ctx.scoping_mut();
        let root_flags =
            |id| scoping.get_reference(id).symbol_id().map(|id| scoping.symbol_flags(id));
        // A namespace can merge with a class or another namespace that emits a value.
        let is_type_only = |flags: SymbolFlags| {
            !flags.is_value() && (flags.is_namespace_module() || flags.is_type_import())
        };

        // Only build the dependency map if an alias can start an erasure chain.
        if !stmts
            .iter_mut()
            .filter_map(Self::namespace_alias)
            .any(|(_, id)| root_flags(id).is_some_and(is_type_only))
        {
            return;
        }

        let mut erased = Vec::new();
        let mut pending = FxHashMap::default();
        for (import, id) in stmts.iter_mut().filter_map(Self::namespace_alias) {
            let Some(flags) = root_flags(id) else { continue };
            if is_type_only(flags) {
                erased.push(import);
            } else if flags.is_import() {
                pending.insert(id, import);
            }
        }

        while let Some(import) = erased.pop() {
            import.import_kind = ImportOrExportKind::Type;
            EraseReferences(scoping).visit_ts_module_reference(&import.module_reference);
            let alias = import.id.symbol_id();
            if scoping.symbol_redeclarations(alias).is_empty() {
                *scoping.symbol_flags_mut(alias) = SymbolFlags::TypeImport;
            } else {
                scoping.remove_symbol_declaration(alias, import.id.span);
            }
            if !pending.is_empty() && !scoping.symbol_flags(alias).is_value() {
                for id in scoping.get_resolved_reference_ids(alias) {
                    if let Some(dependent) = pending.remove(id) {
                        erased.push(dependent);
                    }
                }
            }
        }
    }

    fn handle_external(decl: &TSExternalModuleDeclaration<'a>, ctx: &mut TraverseCtx<'a>) {
        EraseReferences(ctx.scoping_mut()).visit_ts_external_module_declaration(decl);
        if !decl.declare {
            ctx.state.error(ambient_module_nested(decl.span));
        }
    }

    fn handle_nested(
        &mut self,
        decl: ArenaBox<'a, TSNamespaceDeclaration<'a>>,
        is_export: bool,
        parent_stmts: &mut ArenaVec<'a, Statement<'a>>,
        parent_binding: Option<&BoundIdentifier<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if decl.declare {
            EraseReferences(ctx.scoping_mut()).visit_ts_namespace_declaration(&decl);
            return;
        }

        let TSNamespaceDeclaration { span, id: ident, body, scope_id, .. } = decl.unbox();

        // Return early if this declaration is empty or only contains type declarations —
        // it emits no JS.
        //
        // Lowering a declaration updates the symbol flags right away, so for a symbol
        // with several declarations the live flags may already describe the emitted
        // `let` binding by the time a later declaration gets here. Use the immutable
        // per-declaration flags from the redeclaration list instead. A symbol without
        // redeclarations has a single declaration, which is visited only once, so its
        // live flags are still what the semantic builder produced.
        let symbol_id = ident.symbol_id();
        let redeclarations = ctx.scoping().symbol_redeclarations(symbol_id);
        let declaration_flags = if redeclarations.is_empty() {
            ctx.scoping().symbol_flags(symbol_id)
        } else {
            redeclarations.iter().find(|rd| rd.span == ident.span).unwrap().flags
        };
        if declaration_flags.is_namespace_module() {
            EraseReferences(ctx.scoping_mut()).visit_ts_namespace_declaration_body(&body);
            return;
        }

        let binding = BoundIdentifier::from_binding_ident(&ident);

        // Reuse `TSNamespaceDeclaration`'s scope in transformed function
        let scope_id = scope_id.get().unwrap();
        let uid_binding =
            ctx.generate_uid(&binding.name, scope_id, SymbolFlags::FunctionScopedVariable);

        let (directives, mut namespace_top_level) = match body {
            TSNamespaceDeclarationBody::TSModuleBlock(block) => {
                let block = block.unbox();
                (block.directives, block.body)
            }
            // We handle `namespace X.Y {}` as if it was
            //   namespace X {
            //     export namespace Y {}
            //   }
            TSNamespaceDeclarationBody::TSNamespaceDeclaration(declaration) => {
                let declaration = Declaration::TSNamespaceDeclaration(declaration);
                let export_decl = ExportDeclaration::boxed(SPAN, declaration, ctx);
                let stmt = Statement::ExportDeclaration(export_decl);
                (ArenaVec::new_in(ctx), ArenaVec::from_value_in(stmt, ctx))
            }
        };

        let mut new_stmts = ArenaVec::new_in(ctx);

        Self::mark_type_only_aliases(&mut namespace_top_level, ctx);
        for stmt in namespace_top_level {
            match stmt {
                Statement::TSExternalModuleDeclaration(decl) => {
                    Self::handle_external(&decl, ctx);
                }
                Statement::TSNamespaceDeclaration(decl) => {
                    self.handle_nested(decl, /* is_export */ false, &mut new_stmts, None, ctx);
                }
                Statement::TSGlobalDeclaration(decl) => {
                    EraseReferences(ctx.scoping_mut()).visit_ts_global_declaration(&decl);
                    // Remove it.
                    // Note: It is legal to have a `TSGlobalDeclaration` nested within an external
                    // module: `declare module 'foo' { global {} }`.
                }
                Statement::ExportDeclaration(export_decl) => {
                    let decl = export_decl.unbox().declaration;
                    if decl.declare() {
                        EraseReferences(ctx.scoping_mut()).visit_declaration(&decl);
                        continue;
                    }
                    match decl {
                        Declaration::TSImportEqualsDeclaration(ref import_equals) => {
                            if import_equals.import_kind.is_type() {
                                continue;
                            }
                            let binding = BoundIdentifier::from_binding_ident(&import_equals.id);
                            new_stmts.push(Statement::from(decl));
                            Self::add_declaration(&uid_binding, &binding, &mut new_stmts, ctx);
                        }
                        Declaration::TSEnumDeclaration(ref enum_decl) => {
                            let binding = BoundIdentifier::from_binding_ident(&enum_decl.id);
                            self.exported_enum_namespaces
                                .insert(binding.symbol_id, uid_binding.clone());
                            new_stmts.push(Statement::from(decl));
                            Self::add_declaration(&uid_binding, &binding, &mut new_stmts, ctx);
                        }
                        Declaration::ClassDeclaration(ref class_decl) => {
                            // Class declaration always has a binding
                            let binding = BoundIdentifier::from_binding_ident(
                                class_decl.id.as_ref().unwrap(),
                            );
                            new_stmts.push(Statement::from(decl));
                            Self::add_declaration(&uid_binding, &binding, &mut new_stmts, ctx);
                        }
                        Declaration::FunctionDeclaration(ref func_decl) => {
                            if !func_decl.is_typescript_syntax() {
                                // Function declaration always has a binding
                                let binding = BoundIdentifier::from_binding_ident(
                                    func_decl.id.as_ref().unwrap(),
                                );
                                new_stmts.push(Statement::from(decl));
                                Self::add_declaration(&uid_binding, &binding, &mut new_stmts, ctx);
                            }
                        }
                        Declaration::VariableDeclaration(var_decl) => {
                            if !var_decl.kind.is_const() {
                                var_decl.declarations.iter().for_each(|decl| {
                                    ctx.state.error(namespace_exporting_non_const(decl.span));
                                });
                            }
                            Self::handle_variable_declaration(
                                var_decl,
                                &uid_binding,
                                &mut new_stmts,
                                ctx,
                            );
                        }
                        Declaration::TSExternalModuleDeclaration(module_decl) => {
                            Self::handle_external(&module_decl, ctx);
                        }
                        Declaration::TSNamespaceDeclaration(module_decl) => {
                            self.handle_nested(
                                module_decl,
                                /* is_export */
                                false,
                                &mut new_stmts,
                                Some(&uid_binding),
                                ctx,
                            );
                        }
                        Declaration::TSTypeAliasDeclaration(_)
                        | Declaration::TSInterfaceDeclaration(_)
                        | Declaration::TSGlobalDeclaration(_) => {}
                    }
                }
                _ => new_stmts.push(stmt),
            }
        }

        // The symbol flags now describe the emitted JS. Updating them right away is
        // fine — the type-only check above reads per-declaration flags, so later
        // declarations of a merged namespace don't depend on the old flags.
        if Self::is_redeclaration_namespace(&ident, ctx) {
            // Lowered to an assignment to the existing runtime binding — drop only the
            // module bits and keep the flags describing that binding.
            *ctx.scoping_mut().symbol_flags_mut(symbol_id) -=
                SymbolFlags::ValueModule | SymbolFlags::NamespaceModule;
        } else {
            // Lowered to a fresh `let` declaration.
            *ctx.scoping_mut().symbol_flags_mut(binding.symbol_id) =
                SymbolFlags::BlockScopedVariable;
            ctx.scoping_mut().set_symbol_span(binding.symbol_id, ident.span);
            let declaration = Self::create_variable_declaration(&binding, span, ident.span, ctx);
            if is_export {
                let export_decl = ExportDeclaration::boxed(span, declaration, ctx);
                let stmt = Statement::ExportDeclaration(export_decl);
                parent_stmts.push(stmt);
            } else {
                parent_stmts.push(Statement::from(declaration));
            }
        }
        // Assignments to the namespace object were created while traversing its parent.
        ctx.move_references_of_statements(&new_stmts, scope_id);
        let func_body = FunctionBody::boxed(SPAN, directives, new_stmts, ctx);

        parent_stmts.push(Self::transform_namespace(
            span,
            &uid_binding,
            &binding,
            parent_binding,
            func_body,
            scope_id,
            ctx,
        ));

        // Enum lowering and `delete_typescript_bindings` still need the original declarations
        // to find the runtime binding. An augmentation of an ambient global only emits an
        // assignment, so the namespace itself doesn't count as a separate binding.
        let redeclarations = ctx.scoping().symbol_redeclarations(symbol_id);
        if redeclarations.last().is_some_and(|rd| rd.span == ident.span)
            && !redeclarations.iter().any(|rd| {
                rd.flags.is_enum()
                    || (rd.flags.is_runtime_declaration() && !rd.flags.is_value_module())
            })
        {
            ctx.scoping_mut().clear_symbol_redeclarations(symbol_id);
        }
    }

    // `namespace Foo { }` -> `let Foo; (function (_Foo) { })(Foo || (Foo = {}));`
    //                         ^^^^^^^
    fn create_variable_declaration(
        binding: &BoundIdentifier<'a>,
        span: Span,
        binding_span: Span,
        ctx: &TraverseCtx<'a>,
    ) -> Declaration<'a> {
        let kind = VariableDeclarationKind::Let;
        let decl = {
            let pattern = binding.create_spanned_binding_pattern(binding_span, ctx);
            VariableDeclarator::new(span, pattern, None, None, false, ctx)
        };
        Declaration::new_variable_declaration(span, kind, [decl], false, ctx)
    }

    // `namespace Foo { }` -> `let Foo; (function (_Foo) { })(Foo || (Foo = {}));`
    fn transform_namespace(
        span: Span,
        param_binding: &BoundIdentifier<'a>,
        binding: &BoundIdentifier<'a>,
        parent_binding: Option<&BoundIdentifier<'a>>,
        func_body: ArenaBox<'a, FunctionBody<'a>>,
        scope_id: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Statement<'a> {
        // `(function (_N) { var x; })(N || (N = {}))`;
        //  ^^^^^^^^^^^^^^^^^^^^^^^^^^
        let callee = {
            let params = {
                let pattern = param_binding.create_binding_pattern(ctx);
                let item = FormalParameter::new_plain(SPAN, pattern, ctx);
                FormalParameters::boxed(
                    SPAN,
                    FormalParameterKind::FormalParameter,
                    [item],
                    None,
                    ctx,
                )
            };
            let function_expr =
                Expression::FunctionExpression(Function::boxed_plain_with_scope_id(
                    FunctionType::FunctionExpression,
                    span,
                    None,
                    params,
                    func_body,
                    scope_id,
                    ctx,
                ));

            let strict_mode = (ctx.scoping().scope_flags(scope_id) | ctx.current_scope_flags())
                & ScopeFlags::StrictMode;
            *ctx.scoping_mut().scope_flags_mut(scope_id) = ScopeFlags::Function | strict_mode;
            Expression::new_parenthesized_expression(span, function_expr, ctx)
        };

        // (function (_N) { var M; (function (_M) { var x; })(M || (M = _N.M || (_N.M = {})));})(N || (N = {}));
        //                                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^    ^^^^^^^^^^^^^^
        //                                                   Nested namespace arguments         Normal namespace arguments
        let argument = {
            // M
            let logical_left = binding.create_read_expression(ctx);

            // (_N.M = {}) or (N = {})
            let mut logical_right = {
                // _N.M
                let assign_left = if let Some(parent_binding) = parent_binding {
                    AssignmentTarget::new_static_member_expression(
                        SPAN,
                        parent_binding.create_read_expression(ctx),
                        IdentifierName::new(SPAN, binding.name, ctx),
                        false,
                        ctx,
                    )
                } else {
                    // _N
                    binding.create_write_target(ctx)
                };

                let assign_right = Expression::new_object_expression(SPAN, [], ctx);
                let op = AssignmentOperator::Assign;
                let assign_expr =
                    Expression::new_assignment_expression(SPAN, op, assign_left, assign_right, ctx);
                Expression::new_parenthesized_expression(SPAN, assign_expr, ctx)
            };

            // (M = _N.M || (_N.M = {}))
            if let Some(parent_binding) = parent_binding {
                let assign_left = binding.create_write_target(ctx);
                let assign_right = {
                    let property = IdentifierName::new(SPAN, binding.name, ctx);
                    let logical_left = MemberExpression::new_static_member_expression(
                        SPAN,
                        parent_binding.create_read_expression(ctx),
                        property,
                        false,
                        ctx,
                    );
                    let op = LogicalOperator::Or;
                    Expression::new_logical_expression(
                        SPAN,
                        logical_left.into(),
                        op,
                        logical_right,
                        ctx,
                    )
                };
                let op = AssignmentOperator::Assign;
                logical_right =
                    Expression::new_assignment_expression(SPAN, op, assign_left, assign_right, ctx);
                logical_right = Expression::new_parenthesized_expression(SPAN, logical_right, ctx);
            }

            Argument::new_logical_expression(
                SPAN,
                logical_left,
                LogicalOperator::Or,
                logical_right,
                ctx,
            )
        };

        let expr = Expression::new_call_expression(span, callee, None, [argument], false, ctx);
        Statement::new_expression_statement(span, expr, ctx)
    }

    /// Add assignment statement for decl id
    /// function id() {} -> function id() {}; Name.id = id;
    fn add_declaration(
        namespace_binding: &BoundIdentifier<'a>,
        value_binding: &BoundIdentifier<'a>,
        new_stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let assignment_statement =
            Self::create_assignment_statement(namespace_binding, value_binding, ctx);
        let assignment_statement =
            Statement::new_expression_statement(SPAN, assignment_statement, ctx);
        new_stmts.push(assignment_statement);
    }

    // parent_binding.binding = binding
    fn create_assignment_statement(
        object_binding: &BoundIdentifier<'a>,
        value_binding: &BoundIdentifier<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let object = object_binding.create_read_expression(ctx);
        let property = IdentifierName::new(SPAN, value_binding.name, ctx);
        let left =
            MemberExpression::new_static_member_expression(SPAN, object, property, false, ctx);
        let left = AssignmentTarget::from(left);
        let right = value_binding.create_read_expression(ctx);
        let op = AssignmentOperator::Assign;
        Expression::new_assignment_expression(SPAN, op, left, right, ctx)
    }

    /// Convert `export const foo = 1` to `Namespace.foo = 1`;
    fn handle_variable_declaration(
        mut var_decl: ArenaBox<'a, VariableDeclaration<'a>>,
        binding: &BoundIdentifier<'a>,
        statements: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let is_all_binding_identifier =
            var_decl.declarations.iter().all(|declaration| declaration.id.is_binding_identifier());

        // `export const a = 1` transforms to `const a = N.a = 1`, the output
        // is smaller than `const a = 1; N.a = a`;
        if is_all_binding_identifier {
            var_decl.declarations.iter_mut().for_each(|declarator| {
                let Some(property_name) = declarator.id.get_identifier_name() else {
                    return;
                };
                if let Some(init) = &mut declarator.init {
                    init.replace_with(|init| {
                        Expression::new_assignment_expression(
                            SPAN,
                            AssignmentOperator::Assign,
                            SimpleAssignmentTarget::new_static_member_expression(
                                SPAN,
                                binding.create_read_expression(ctx),
                                IdentifierName::new(SPAN, property_name, ctx),
                                false,
                                ctx,
                            )
                            .into(),
                            init,
                            ctx,
                        )
                    });
                }
            });
            statements.push(Statement::VariableDeclaration(var_decl));
            return;
        }

        // A later initializer can read an earlier binding through the namespace.
        // Publish each destructuring declaration before evaluating the next one.
        statements.reserve(var_decl.declarations.len() * 2);
        for declarator in var_decl.declarations.take_in(ctx) {
            let mut assignments = ArenaVec::new_in(ctx);
            declarator.id.bound_names(&mut |id| {
                assignments.push(Self::create_assignment_statement(
                    binding,
                    &BoundIdentifier::from_binding_ident(id),
                    ctx,
                ));
            });
            statements.push(Statement::new_variable_declaration(
                declarator.span,
                var_decl.kind,
                [declarator],
                false,
                ctx,
            ));
            if !assignments.is_empty() {
                statements.push(Statement::new_expression_statement(
                    SPAN,
                    Expression::new_sequence_expression(SPAN, assignments, ctx),
                    ctx,
                ));
            }
        }
    }

    /// Check the namespace binding identifier if it is a redeclaration
    fn is_redeclaration_namespace(id: &BindingIdentifier<'a>, ctx: &TraverseCtx<'a>) -> bool {
        let symbol_id = id.symbol_id();
        let redeclarations = ctx.scoping().symbol_redeclarations(symbol_id);
        // Find first value declaration because only value declaration will emit JS code.
        redeclarations.iter().find(|rd| rd.flags.is_value()).is_some_and(|rd| rd.span != id.span)
    }
}

/// Check if the statements contain a namespace declaration
fn has_namespace(stmts: &[Statement]) -> bool {
    stmts.iter().any(|stmt| match stmt {
        Statement::TSExternalModuleDeclaration(_)
        | Statement::TSNamespaceDeclaration(_)
        | Statement::TSGlobalDeclaration(_) => true,
        Statement::ExportDeclaration(decl) => {
            matches!(
                decl.declaration,
                Declaration::TSExternalModuleDeclaration(_)
                    | Declaration::TSNamespaceDeclaration(_)
            )
        }
        _ => false,
    })
}
