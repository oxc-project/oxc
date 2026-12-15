//! Proposal: Explicit Resource Management
//!
//! This plugin transforms explicit resource management syntax into a series of try-catch-finally blocks.
//!
//! ## Example
//!
//! Input:
//! ```js
//! for await (using x of y) {
//!     doSomethingWith(x);
//! }
//! ```
//!
//! Output:
//! ```js
//! for await (const _x of y)
//! try {
//!     var _usingCtx = babelHelpers.usingCtx();
//!     const x = _usingCtx.u(_x);
//!     doSomethingWith(x);
//! } catch (_) {
//!     _usingCtx.e = _;
//! } finally {
//!     _usingCtx.d();
//! }
//! ```
//!
//! ## Implementation
//!
//! Implementation based on [@babel/plugin-transform-explicit-resource-management](https://babeljs.io/docs/babel-plugin-transform-explicit-resource-management).
//!
//! ## References:
//! * Babel plugin implementation: <https://github.com/babel/babel/blob/v7.26.9/packages/babel-plugin-transform-explicit-resource-management>
//! * Explicit Resource Management TC39 proposal: <https://github.com/tc39/proposal-explicit-resource-management>

use std::mem;

use rustc_hash::FxHashMap;

use oxc_allocator::{Address, ArenaBox, ArenaVec, GetAddress, ReplaceWith, TakeIn};
use oxc_ast::ast::*;
use oxc_ecmascript::BoundNames;
use oxc_semantic::{NodeId, ScopeFlags, ScopeId, SymbolFlags, SymbolId};
use oxc_span::{GetSpan, SPAN, Span};
use oxc_str::static_ident;
use oxc_traverse::{BoundIdentifier, Traverse};

use crate::{
    Helper, common::helper_loader::helper_load, context::TraverseCtx, state::TransformState,
};

pub struct ExplicitResourceManagement<'a> {
    top_level_using: FxHashMap<Address, /* is await-using */ bool>,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl ExplicitResourceManagement<'_> {
    pub fn new() -> Self {
        Self { top_level_using: FxHashMap::default(), _marker: std::marker::PhantomData }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for ExplicitResourceManagement<'a> {
    /// Transform `for (using ... of ...)`, ready for `enter_statement` to do the rest.
    ///
    /// * `for (using x of y) {}` -> `for (const _x of y) { using x = _x; }`
    /// * `for await (using x of y) {}` -> `for (const _x of y) { await using x = _x; }`
    fn enter_for_of_statement(
        &mut self,
        for_of_stmt: &mut ForOfStatement<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let for_of_stmt_scope_id = for_of_stmt.scope_id();
        let ForStatementLeft::VariableDeclaration(decl) = &mut for_of_stmt.left else { return };
        if !matches!(
            decl.kind,
            VariableDeclarationKind::Using | VariableDeclarationKind::AwaitUsing
        ) {
            return;
        }
        let variable_decl_kind = decl.kind;

        let variable_declarator = decl.declarations.first_mut().unwrap();

        let Some(variable_declarator_binding_ident) =
            variable_declarator.id.get_binding_identifier()
        else {
            // The parser already reported the invalid binding pattern.
            return;
        };

        let variable_declarator_binding_name = variable_declarator_binding_ident.name;

        let for_of_init_symbol_id = variable_declarator_binding_ident.symbol_id();

        let temp_id = ctx.generate_uid_based_on_node(
            variable_declarator_binding_ident,
            for_of_stmt_scope_id,
            SymbolFlags::ConstVariable | SymbolFlags::BlockScopedVariable,
        );

        let binding_pattern =
            mem::replace(&mut variable_declarator.id, temp_id.create_binding_pattern(ctx));

        // `for (using x of y)` -> `for (const _x of y)`
        decl.kind = VariableDeclarationKind::Const;

        // `using x = _x;`
        let using_stmt = Statement::new_variable_declaration(
            SPAN,
            variable_decl_kind,
            [VariableDeclarator::new(
                SPAN,
                binding_pattern,
                None,
                Some(temp_id.create_read_expression(ctx)),
                false,
                ctx,
            )],
            false,
            ctx,
        );

        if let Statement::BlockStatement(body) = &mut for_of_stmt.body {
            let body_scope_id = body.scope_id();
            // If the `for` loop body declares a binding with the same name as the `using` declaration,
            // the `for` loop body must be wrapped in a new block to avoid having two bindings with
            // the same name in the same scope, which would cause redeclaration errors.
            // `for (using x of y) { const x = z; }` -> `for (const _x of y) { using x = _x; { const x = z; } }`
            if ctx.scoping().get_binding(body_scope_id, variable_declarator_binding_name).is_some()
            {
                let scope_id = ctx.insert_scope_between(
                    for_of_stmt_scope_id,
                    body_scope_id,
                    ScopeFlags::empty(),
                );
                ctx.scoping_mut().move_binding_by_symbol_id(
                    for_of_stmt_scope_id,
                    scope_id,
                    for_of_init_symbol_id,
                );

                for_of_stmt.body.replace_with(|old_body| {
                    let new_body = ArenaVec::from_array_in([using_stmt, old_body], ctx);
                    Statement::new_block_statement_with_scope_id(SPAN, new_body, scope_id, ctx)
                });
                return;
            }

            ctx.scoping_mut().move_binding_by_symbol_id(
                for_of_stmt_scope_id,
                body_scope_id,
                for_of_init_symbol_id,
            );

            // `for (const _x of y) { x(); }` -> `for (const _x of y) { using x = _x; x(); }`
            body.body.insert(0, using_stmt);
        } else {
            // `for (const _x of y) x();` -> `for (const _x of y) { using x = _x; x(); }`
            let scope_id = ctx.insert_scope_below_statement_from_scope_id(
                &for_of_stmt.body,
                for_of_stmt.scope_id(),
                ScopeFlags::empty(),
            );
            ctx.scoping_mut().move_binding_by_symbol_id(
                for_of_stmt_scope_id,
                scope_id,
                for_of_init_symbol_id,
            );

            for_of_stmt.body.replace_with(|old_body| {
                let new_body = ArenaVec::from_array_in([using_stmt, old_body], ctx);
                Statement::new_block_statement_with_scope_id(SPAN, new_body, scope_id, ctx)
            });
        }
    }

    /// Transform class static block.
    ///
    /// ```js
    /// class C { static { using x = y(); } }
    /// ```
    /// ->
    /// ```js
    /// class C {
    ///   static {
    ///     try {
    ///       var _usingCtx = babelHelpers.usingCtx();
    ///       const x = _usingCtx.u(y());
    ///     } catch (_) {
    ///       _usingCtx.e = _;
    ///     } finally {
    ///       _usingCtx.d();
    ///     }
    ///   }
    /// }
    /// ```
    fn exit_static_block(&mut self, block: &mut StaticBlock<'a>, ctx: &mut TraverseCtx<'a>) {
        let scope_id = block.scope_id();
        if let Some((new_stmts, needs_await, using_ctx)) =
            self.transform_statements(&mut block.body, scope_id, ctx)
        {
            let static_block_new_scope_id = ctx.insert_scope_between(
                ctx.scoping().scope_parent_id(scope_id).unwrap(),
                scope_id,
                ScopeFlags::ClassStaticBlock,
            );

            ctx.scoping_mut().move_binding_by_symbol_id(
                scope_id,
                static_block_new_scope_id,
                using_ctx.symbol_id,
            );
            *ctx.scoping_mut().scope_flags_mut(scope_id) = ScopeFlags::StrictMode;

            block.set_scope_id(static_block_new_scope_id);
            block.body = ArenaVec::from_value_in(
                Self::create_try_stmt(
                    BlockStatement::boxed_with_scope_id(SPAN, new_stmts, scope_id, ctx),
                    &using_ctx,
                    static_block_new_scope_id,
                    needs_await,
                    SPAN,
                    ctx,
                ),
                ctx,
            );
        }
    }

    /// Transform function body.
    ///
    /// ```js
    /// function f() {
    ///   using x = y();
    /// }
    /// ```
    /// ->
    /// ```js
    /// function f() {
    ///   try {
    ///     var _usingCtx = babelHelpers.usingCtx();
    ///     const x = _usingCtx.u(y());
    ///   } catch (_) {
    ///     _usingCtx.e = _;
    ///   } finally {
    ///     _usingCtx.d();
    ///   }
    /// }
    /// ```
    fn enter_function_body(&mut self, body: &mut FunctionBody<'a>, ctx: &mut TraverseCtx<'a>) {
        if let Some((new_stmts, needs_await, using_ctx)) =
            self.transform_statements(&mut body.statements, ctx.current_hoist_scope_id(), ctx)
        {
            let current_scope_id = ctx.current_scope_id();
            let block_stmt_scope_id =
                ctx.insert_scope_below_statements(&new_stmts, ScopeFlags::empty());

            // `insert_scope_below_statements` moves child scopes from `current_scope_id` (the
            // function body) onto `block_stmt_scope_id` (the generated `try` body), but direct
            // bindings stay on `current_scope_id`. Move block-scoped variable and class bindings
            // into the new scope so the binding map matches the AST shape. Function parameters and
            // `var` bindings such as `_usingCtx` are not block-scoped and remain in the function
            // body scope.
            let to_move: Vec<SymbolId> = ctx
                .scoping()
                .iter_bindings_in(current_scope_id)
                .filter(|&id| {
                    ctx.scoping()
                        .symbol_flags(id)
                        .intersects(SymbolFlags::BlockScopedVariable | SymbolFlags::Class)
                })
                .collect();
            for symbol_id in to_move {
                ctx.scoping_mut().move_binding_by_symbol_id(
                    current_scope_id,
                    block_stmt_scope_id,
                    symbol_id,
                );
            }

            for stmt in &new_stmts {
                if let Statement::FunctionDeclaration(function) = stmt
                    && let Some(id) = &function.id
                    && ctx.scoping().symbol_scope_id(id.symbol_id()) == current_scope_id
                    && ctx.scoping().symbol_redeclarations(id.symbol_id()).is_empty()
                {
                    ctx.scoping_mut().move_binding_by_symbol_id(
                        current_scope_id,
                        block_stmt_scope_id,
                        id.symbol_id(),
                    );
                    if !function.r#async
                        && !function.generator
                        && !ctx.state.source_type.is_typescript()
                    {
                        ctx.scoping_mut().bind_annex_b_function(
                            id.name,
                            id.symbol_id(),
                            current_scope_id,
                            |_| false,
                        );
                    }
                }
            }

            body.statements = ArenaVec::from_value_in(
                Self::create_try_stmt(
                    BlockStatement::boxed_with_scope_id(SPAN, new_stmts, block_stmt_scope_id, ctx),
                    &using_ctx,
                    current_scope_id,
                    needs_await,
                    SPAN,
                    ctx,
                ),
                ctx,
            );
        }
    }

    /// Transform block statement or switch statement.
    ///
    /// See [`Self::transform_block_statement`] and [`Self::transform_switch_statement`]
    /// for transformed output.
    //
    // `#[inline]` because this is a hot path, and most `Statement`s are not `BlockStatement`s
    // or `SwitchStatement`s. We want the common path for "nothing to do here" not to incur the cost of
    // a function call.
    #[inline]
    fn enter_statement(&mut self, stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        match stmt {
            Statement::BlockStatement(_) => self.transform_block_statement(stmt, ctx),
            Statement::SwitchStatement(_) => self.transform_switch_statement(stmt, ctx),
            Statement::ForStatement(_) | Statement::LabeledStatement(_) => {
                Self::transform_for_statement(stmt, ctx);
            }
            _ => {}
        }
    }

    /// Transform `using` declarations in each of the try, catch, and finally blocks.
    ///
    /// ```js
    /// try {
    ///   using x = y();
    /// } catch (err) { }
    /// ```
    /// ->
    /// ```js
    /// try {
    ///   try {
    ///     var _usingCtx = babelHelpers.usingCtx();
    ///     const x = _usingCtx.u(y());
    ///   } catch (_) {
    ///     _usingCtx.e = _;
    ///   } finally {
    ///     _usingCtx.d();
    ///   }
    /// } catch (err) { }
    /// ```
    fn enter_try_statement(&mut self, node: &mut TryStatement<'a>, ctx: &mut TraverseCtx<'a>) {
        self.transform_try_block(&mut node.block, ctx);
        if let Some(handler) = &mut node.handler {
            // Catch parameters are bound in the catch clause scope, which is unchanged.
            self.transform_try_block(&mut handler.body, ctx);
        }
        if let Some(finalizer) = &mut node.finalizer {
            self.transform_try_block(finalizer, ctx);
        }
    }

    /// Move any top level `using` declarations within a block statement,
    /// allowing `enter_statement` to transform them.
    fn enter_program(&mut self, program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        self.top_level_using.clear();
        if !program.body.iter().any(|stmt| match stmt {
            Statement::VariableDeclaration(var_decl) => matches!(
                var_decl.kind,
                VariableDeclarationKind::Using | VariableDeclarationKind::AwaitUsing
            ),
            _ => false,
        }) {
            return;
        }

        program.body.replace_with(|program_body| {
            let (mut program_body, inner_block): (
                ArenaVec<'a, Statement<'a>>,
                ArenaVec<'a, Statement<'a>>,
            ) = program_body.into_iter().fold(
                (ArenaVec::new_in(ctx), ArenaVec::new_in(ctx)),
                |(mut program_body, mut inner_block), mut stmt| {
                    let address = stmt.address();
                    match stmt {
                        Statement::FunctionDeclaration(_)
                        | Statement::ImportDeclaration(_)
                        | Statement::ExportAllDeclaration(_) => {
                            program_body.push(stmt);
                        }
                        Statement::ExportDefaultDeclaration(ref mut export_default_decl) => {
                            let (var_id, span) = match &mut export_default_decl.declaration {
                                ExportDefaultDeclarationKind::ClassDeclaration(class_decl)
                                    if class_decl.id.is_some() =>
                                {
                                    Self::preserve_class_expression_name(class_decl, ctx)
                                }
                                ExportDefaultDeclarationKind::FunctionDeclaration(_) => {
                                    program_body.push(stmt);
                                    return (program_body, inner_block);
                                }
                                _ => (
                                    ctx.generate_binding_in_current_scope(
                                        static_ident!("_default"),
                                        SymbolFlags::FunctionScopedVariable,
                                    ),
                                    SPAN,
                                ),
                            };

                            let decl = mem::replace(
                                &mut export_default_decl.declaration,
                                ExportDefaultDeclarationKind::new_null_literal(SPAN, ctx),
                            );

                            let expr = match decl {
                                ExportDefaultDeclarationKind::FunctionDeclaration(decl) => {
                                    Expression::FunctionExpression(decl)
                                }
                                ExportDefaultDeclarationKind::ClassDeclaration(mut decl) => {
                                    decl.r#type = ClassType::ClassExpression;
                                    Expression::ClassExpression(decl)
                                }
                                _ => decl.into_expression(),
                            };

                            inner_block.push(Statement::new_variable_declaration(
                                span,
                                VariableDeclarationKind::Var,
                                [VariableDeclarator::new(
                                    span,
                                    var_id.create_spanned_binding_pattern(span, ctx),
                                    None,
                                    Some(expr),
                                    false,
                                    ctx,
                                )],
                                false,
                                ctx,
                            ));

                            program_body.push(Statement::new_export_named_declaration(
                                SPAN,
                                [ExportSpecifier::new(
                                    SPAN,
                                    ModuleExportName::IdentifierReference(
                                        var_id.create_read_reference(ctx),
                                    ),
                                    ModuleExportName::new_identifier_name(SPAN, "default", ctx),
                                    ImportOrExportKind::Value,
                                    ctx,
                                )],
                                ImportOrExportKind::Value,
                                ctx,
                            ));
                        }
                        Statement::ExportNamedDeclaration(export_named_declaration) => {
                            program_body
                                .push(Statement::ExportNamedDeclaration(export_named_declaration));
                            return (program_body, inner_block);
                        }
                        Statement::ExportFromDeclaration(export_from_declaration) => {
                            program_body
                                .push(Statement::ExportFromDeclaration(export_from_declaration));
                            return (program_body, inner_block);
                        }
                        Statement::ExportDeclaration(export_declaration) => {
                            let decl = &export_declaration.declaration;

                            if matches!(
                                decl,
                                Declaration::FunctionDeclaration(_)
                                | Declaration::TSTypeAliasDeclaration(_)
                                | Declaration::TSInterfaceDeclaration(_)
                                | Declaration::TSEnumDeclaration(_)
                                | Declaration::TSExternalModuleDeclaration(_)
                                | Declaration::TSNamespaceDeclaration(_)
                                // Note: `TSGlobalDeclaration` cannot be exported
                                | Declaration::TSImportEqualsDeclaration(_)
                            ) {
                                program_body.push(Statement::ExportDeclaration(export_declaration));

                                return (program_body, inner_block);
                            }

                            let export_kind = export_declaration.export_kind();

                            let decl = export_declaration.unbox().declaration;
                            let export_specifiers = match decl {
                                Declaration::ClassDeclaration(class_decl) => {
                                    let class_binding = class_decl.id.as_ref().unwrap();
                                    let class_binding_name = class_binding.name;

                                    let class_binding_reference =
                                        BoundIdentifier::from_binding_ident(class_binding)
                                            .create_read_reference(ctx);

                                    inner_block.push(Self::transform_class_decl(class_decl, ctx));

                                    let local = ModuleExportName::IdentifierReference(
                                        class_binding_reference,
                                    );
                                    let exported = ModuleExportName::new_identifier_name(
                                        SPAN,
                                        class_binding_name,
                                        ctx,
                                    );
                                    ArenaVec::from_value_in(
                                        ExportSpecifier::new(
                                            SPAN,
                                            local,
                                            exported,
                                            ImportOrExportKind::Value,
                                            ctx,
                                        ),
                                        ctx,
                                    )
                                }
                                Declaration::VariableDeclaration(mut var_decl) => {
                                    var_decl.kind = VariableDeclarationKind::Var;
                                    let mut export_specifiers = ArenaVec::new_in(ctx);

                                    var_decl.bound_names(&mut |ident| {
                                        *ctx.scoping_mut().symbol_flags_mut(ident.symbol_id()) =
                                            SymbolFlags::FunctionScopedVariable;

                                        export_specifiers.push(ExportSpecifier::new(
                                            SPAN,
                                            ModuleExportName::IdentifierReference(
                                                BoundIdentifier::from_binding_ident(ident)
                                                    .create_read_reference(ctx),
                                            ),
                                            ModuleExportName::new_identifier_name(
                                                SPAN, ident.name, ctx,
                                            ),
                                            ImportOrExportKind::Value,
                                            ctx,
                                        ));
                                    });
                                    inner_block.push(Statement::VariableDeclaration(var_decl));
                                    export_specifiers
                                }
                                _ => unreachable!(),
                            };

                            program_body.push(Statement::new_export_named_declaration(
                                SPAN,
                                export_specifiers,
                                export_kind,
                                ctx,
                            ));
                        }
                        Statement::ClassDeclaration(class_decl) => {
                            inner_block.push(Self::transform_class_decl(class_decl, ctx));
                        }
                        Statement::VariableDeclaration(ref mut var_declaration) => {
                            if var_declaration.kind == VariableDeclarationKind::Using {
                                self.top_level_using.insert(address, false);
                            } else if var_declaration.kind == VariableDeclarationKind::AwaitUsing {
                                self.top_level_using.insert(address, true);
                            }
                            var_declaration.kind = VariableDeclarationKind::Var;

                            for decl in &mut var_declaration.declarations {
                                decl.id.bound_names(&mut |c| {
                                    *ctx.scoping_mut().symbol_flags_mut(c.symbol_id()) =
                                        SymbolFlags::FunctionScopedVariable;
                                });
                            }

                            inner_block.push(stmt);
                        }
                        _ => inner_block.push(stmt),
                    }

                    (program_body, inner_block)
                },
            );

            let block_scope_id =
                ctx.insert_scope_below_statements(&inner_block, ScopeFlags::empty());
            program_body.push(Statement::new_block_statement_with_scope_id(
                SPAN,
                inner_block,
                block_scope_id,
                ctx,
            ));

            program_body
        });
    }
}

impl<'a> ExplicitResourceManagement<'a> {
    /// Wrap a try, catch, or finally block containing `using` declarations in a disposal try.
    fn transform_try_block(
        &mut self,
        block: &mut ArenaBox<'a, BlockStatement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let scope_id = block.scope_id();

        if let Some((new_stmts, needs_await, using_ctx)) =
            self.transform_statements(&mut block.body, scope_id, ctx)
        {
            let block_stmt_scope_id = ctx.insert_scope_between(
                ctx.scoping().scope_parent_id(scope_id).unwrap(),
                scope_id,
                ScopeFlags::empty(),
            );

            block.body = ArenaVec::from_value_in(
                Self::create_try_stmt(
                    BlockStatement::boxed_with_scope_id(SPAN, new_stmts, scope_id, ctx),
                    &using_ctx,
                    block_stmt_scope_id,
                    needs_await,
                    SPAN,
                    ctx,
                ),
                ctx,
            );

            let current_hoist_scope_id = ctx.current_hoist_scope_id();
            block.set_scope_id(block_stmt_scope_id);
            ctx.scoping_mut().move_binding_by_symbol_id(
                scope_id,
                current_hoist_scope_id,
                using_ctx.symbol_id,
            );

            ctx.scoping_mut().change_scope_parent_id(scope_id, Some(block_stmt_scope_id));
        }
    }

    /// Dispose a classic `for` loop's initializers after the entire loop completes.
    /// Keep any labels inside the `try` so labeled `continue` statements still target the loop.
    fn transform_for_statement(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let mut loop_stmt = &mut *stmt;
        while let Statement::LabeledStatement(labeled) = loop_stmt {
            loop_stmt = &mut labeled.body;
        }
        let Statement::ForStatement(for_stmt) = loop_stmt else { return };
        let Some(ForStatementInit::VariableDeclaration(decl)) = &mut for_stmt.init else {
            return;
        };
        let is_await_using = match decl.kind {
            VariableDeclarationKind::Using => false,
            VariableDeclarationKind::AwaitUsing => true,
            _ => return,
        };

        let using_ctx = ctx.generate_uid(
            "usingCtx",
            ctx.current_hoist_scope_id(),
            SymbolFlags::FunctionScopedVariable,
        );
        decl.kind = VariableDeclarationKind::Const;
        for declarator in &mut decl.declarations {
            if let Some(init) = declarator.init.take() {
                declarator.init = Some(Expression::new_call_expression(
                    SPAN,
                    Expression::new_static_member_expression(
                        SPAN,
                        using_ctx.create_read_expression(ctx),
                        IdentifierName::new(
                            SPAN,
                            if is_await_using { static_ident!("a") } else { static_ident!("u") },
                            ctx,
                        ),
                        false,
                        ctx,
                    ),
                    None,
                    [Argument::from(init)],
                    false,
                    ctx,
                ));
            }
        }

        let span = stmt.span();
        let parent_scope_id = ctx.current_scope_id();
        let body_scope_id = ctx.insert_scope_below_statement(stmt, ScopeFlags::empty());
        let callee = helper_load(Helper::UsingCtx, ctx);
        let context_stmt = Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Var,
            [VariableDeclarator::new(
                SPAN,
                using_ctx.create_binding_pattern(ctx),
                None,
                Some(Expression::new_call_expression(SPAN, callee, None, [], false, ctx)),
                false,
                ctx,
            )],
            false,
            ctx,
        );
        stmt.replace_with(|loop_stmt| {
            Self::create_try_stmt(
                BlockStatement::boxed_with_scope_id(
                    SPAN,
                    [context_stmt, loop_stmt],
                    body_scope_id,
                    ctx,
                ),
                &using_ctx,
                parent_scope_id,
                is_await_using,
                span,
                ctx,
            )
        });
    }

    /// Transform block statement.
    ///
    /// Input:
    /// ```js
    /// {
    ///   using x = y();
    /// }
    /// ```
    /// Output:
    /// ```js
    /// try {
    ///   var _usingCtx = babelHelpers.usingCtx();
    ///   const x = _usingCtx.u(y());
    /// } catch (_) {
    ///   _usingCtx.e = _;
    /// } finally {
    ///   _usingCtx.d();
    /// }
    /// ```
    fn transform_block_statement(&mut self, stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let Statement::BlockStatement(block_stmt) = stmt else { unreachable!() };
        let span = block_stmt.span;

        if let Some((new_stmts, needs_await, using_ctx)) =
            self.transform_statements(&mut block_stmt.body, ctx.current_hoist_scope_id(), ctx)
        {
            let current_scope_id = ctx.current_scope_id();

            *stmt = Self::create_try_stmt(
                BlockStatement::boxed_with_scope_id(SPAN, new_stmts, block_stmt.scope_id(), ctx),
                &using_ctx,
                current_scope_id,
                needs_await,
                span,
                ctx,
            );
        }
    }

    /// Transform switch statement.
    ///
    /// Input:
    /// ```js
    /// switch (0) {
    ///   case 1:
    ///     using foo = bar;
    ///     doSomethingWithFoo(foo)
    ///   case 2:
    ///     throw new Error('oops')
    /// }
    /// ```
    /// Output:
    /// ```js
    /// try {
    ///   var _usingCtx = babelHelpers.usingCtx();
    ///   switch (0) {
    ///     case 1:
    ///       const foo = _usingCtx.u(bar);
    ///       doSomethingWithFoo(foo);
    ///     case 2:
    ///       throw new Error('oops');
    ///   }
    /// } catch (_) {
    ///   _usingCtx.e = _;
    /// } finally {
    ///   _usingCtx.d();
    /// }
    /// ```
    #[expect(clippy::unused_self)]
    fn transform_switch_statement(&self, stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let mut using_ctx = None;
        let mut needs_await = false;
        let current_scope_id = ctx.current_scope_id();

        let Statement::SwitchStatement(switch_stmt) = stmt else { unreachable!() };
        let span = switch_stmt.span;
        let switch_stmt_scope_id = switch_stmt.scope_id();

        for case in &mut switch_stmt.cases {
            for case_stmt in &mut case.consequent {
                let Statement::VariableDeclaration(var_decl) = case_stmt else { continue };
                if !matches!(
                    var_decl.kind,
                    VariableDeclarationKind::Using | VariableDeclarationKind::AwaitUsing
                ) {
                    continue;
                }
                needs_await = needs_await || var_decl.kind == VariableDeclarationKind::AwaitUsing;

                var_decl.kind = VariableDeclarationKind::Const;

                using_ctx = using_ctx.or_else(|| {
                    Some(ctx.generate_uid(
                        "usingCtx",
                        current_scope_id,
                        SymbolFlags::FunctionScopedVariable,
                    ))
                });

                for decl in &mut var_decl.declarations {
                    if let Some(old_init) = decl.init.take() {
                        decl.init = Some(Expression::new_call_expression(
                            SPAN,
                            Expression::new_static_member_expression(
                                SPAN,
                                using_ctx
                                    .as_ref()
                                    .expect("`using_ctx` should have been set")
                                    .create_read_expression(ctx),
                                IdentifierName::new(
                                    SPAN,
                                    if needs_await {
                                        static_ident!("a")
                                    } else {
                                        static_ident!("u")
                                    },
                                    ctx,
                                ),
                                false,
                                ctx,
                            ),
                            None,
                            [Argument::from(old_init)],
                            false,
                            ctx,
                        ));
                    }
                }
            }
        }

        let Some(using_ctx) = using_ctx else { return };

        let block_stmt_sid = ctx.create_child_scope_of_current(ScopeFlags::empty());

        ctx.scoping_mut().change_scope_parent_id(switch_stmt_scope_id, Some(block_stmt_sid));

        let callee = helper_load(Helper::UsingCtx, ctx);

        stmt.replace_with(|stmt| {
            let block = {
                let vec = ArenaVec::from_array_in(
                    [
                        Statement::new_variable_declaration(
                            SPAN,
                            VariableDeclarationKind::Var,
                            [VariableDeclarator::new(
                                SPAN,
                                using_ctx.create_binding_pattern(ctx),
                                None,
                                Some(Expression::new_call_expression(
                                    SPAN,
                                    callee,
                                    None,
                                    [],
                                    false,
                                    ctx,
                                )),
                                false,
                                ctx,
                            )],
                            false,
                            ctx,
                        ),
                        stmt,
                    ],
                    ctx,
                );

                BlockStatement::boxed_with_scope_id(SPAN, vec, block_stmt_sid, ctx)
            };

            let catch = Self::create_catch_clause(&using_ctx, current_scope_id, ctx);
            let finally =
                Self::create_finally_block(&using_ctx, current_scope_id, needs_await, ctx);
            Statement::new_try_statement(span, block, Some(catch), Some(finally), ctx)
        });
    }

    /// Transforms:
    ///  - `node` - the statements to transform
    ///  - `hoist_scope_id` - the hoist scope, used for generating new var bindings
    ///  - `ctx` - the traverse context
    ///
    /// Input:
    /// ```js
    /// {
    ///     using foo = bar;
    /// }
    /// ```
    ///
    /// Output:
    /// ```js
    /// try {
    ///   var _usingCtx = babelHelpers.usingCtx();
    ///   const foo = _usingCtx.u(bar);
    /// } catch (_) {
    ///   _usingCtx.e = _;
    /// } finally {
    ///   _usingCtx.d();
    /// }
    /// ```
    ///
    /// Returns `Some` if the statements were transformed, `None` otherwise.
    fn transform_statements(
        &mut self,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        hoist_scope_id: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<(ArenaVec<'a, Statement<'a>>, bool, BoundIdentifier<'a>)> {
        let mut needs_await = false;

        let mut using_ctx = None;

        for stmt in stmts.iter_mut() {
            let address = stmt.address();
            let Statement::VariableDeclaration(variable_declaration) = stmt else { continue };
            if !matches!(
                variable_declaration.kind,
                VariableDeclarationKind::Using | VariableDeclarationKind::AwaitUsing
            ) && !self.top_level_using.contains_key(&address)
            {
                continue;
            }
            let is_await_using = variable_declaration.kind == VariableDeclarationKind::AwaitUsing
                || self.top_level_using.get(&address).copied().unwrap_or(false);
            needs_await = needs_await || is_await_using;

            if self.top_level_using.remove(&address).is_none() {
                variable_declaration.kind = VariableDeclarationKind::Const;
            }

            using_ctx = using_ctx.or_else(|| {
                let binding = ctx.generate_uid(
                    "usingCtx",
                    hoist_scope_id,
                    SymbolFlags::FunctionScopedVariable,
                );
                Some(binding)
            });

            // `using foo = bar;` -> `const foo = _usingCtx.u(bar);`
            // `await using foo = bar;` -> `const foo = _usingCtx.a(bar);`
            for decl in &mut variable_declaration.declarations {
                if let Some(old_init) = decl.init.take() {
                    decl.init = Some(Expression::new_call_expression(
                        SPAN,
                        Expression::new_static_member_expression(
                            SPAN,
                            using_ctx.as_ref().unwrap().create_read_expression(ctx),
                            IdentifierName::new(
                                SPAN,
                                if is_await_using {
                                    static_ident!("a")
                                } else {
                                    static_ident!("u")
                                },
                                ctx,
                            ),
                            false,
                            ctx,
                        ),
                        None,
                        [Argument::from(old_init)],
                        false,
                        ctx,
                    ));
                }
            }
        }

        let using_ctx = using_ctx?;

        let mut stmts = stmts.take_in(ctx);

        // `var _usingCtx = babelHelpers.usingCtx();`
        let callee = helper_load(Helper::UsingCtx, ctx);
        let helper = Declaration::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Var,
            [VariableDeclarator::new(
                SPAN,
                using_ctx.create_binding_pattern(ctx),
                None,
                Some(Expression::new_call_expression(SPAN, callee, None, [], false, ctx)),
                false,
                ctx,
            )],
            false,
            ctx,
        );
        stmts.insert(0, Statement::from(helper));

        Some((stmts, needs_await, using_ctx))
    }

    fn create_try_stmt(
        body: ArenaBox<'a, BlockStatement<'a>>,
        using_ctx: &BoundIdentifier<'a>,
        parent_scope_id: ScopeId,
        needs_await: bool,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Statement<'a> {
        let catch = Self::create_catch_clause(using_ctx, parent_scope_id, ctx);
        let finally = Self::create_finally_block(using_ctx, parent_scope_id, needs_await, ctx);
        Statement::new_try_statement(span, body, Some(catch), Some(finally), ctx)
    }

    /// `catch (_) { _usingCtx.e = _; }`
    fn create_catch_clause(
        using_ctx: &BoundIdentifier<'a>,
        parent_scope_id: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> ArenaBox<'a, CatchClause<'a>> {
        // catch (_) { _usingCtx.e = _; }
        //        ^                       catch_parameter
        //       ^^^^^^^^^^^^^^^^^^^^^^^^ catch_scope_id
        //           ^^^^^^^^^^^^^^^^^^^^ block_scope_id
        let catch_scope_id = ctx.create_child_scope(parent_scope_id, ScopeFlags::CatchClause);
        let block_scope_id = ctx.create_child_scope(catch_scope_id, ScopeFlags::empty());
        // We can skip using `generate_uid` here as no code within the `catch` block which can use a
        // binding called `_`. `using_ctx` is a UID with prefix `_usingCtx`.
        let ident = ctx.generate_binding(
            static_ident!("_"),
            catch_scope_id,
            SymbolFlags::CatchVariable | SymbolFlags::FunctionScopedVariable,
        );

        let catch_parameter =
            CatchParameter::new(SPAN, ident.create_binding_pattern(ctx), None, ctx);

        // `_usingCtx.e = _;`
        let stmt = Statement::new_expression_statement(
            SPAN,
            Expression::new_assignment_expression(
                SPAN,
                AssignmentOperator::Assign,
                AssignmentTarget::new_static_member_expression(
                    SPAN,
                    using_ctx.create_read_expression(ctx),
                    IdentifierName::new(SPAN, "e", ctx),
                    false,
                    ctx,
                ),
                ident.create_read_expression(ctx),
                ctx,
            ),
            ctx,
        );

        // `catch (_) { _usingCtx.e = _; }`
        CatchClause::boxed_with_scope_id(
            SPAN,
            Some(catch_parameter),
            BlockStatement::boxed_with_scope_id(SPAN, [stmt], block_scope_id, ctx),
            catch_scope_id,
            ctx,
        )
    }

    /// `{ _usingCtx.d(); }`
    fn create_finally_block(
        using_ctx: &BoundIdentifier<'a>,
        parent_scope_id: ScopeId,
        needs_await: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> ArenaBox<'a, BlockStatement<'a>> {
        let finally_scope_id = ctx.create_child_scope(parent_scope_id, ScopeFlags::empty());

        // `_usingCtx.d()`
        let expr = Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                using_ctx.create_read_expression(ctx),
                IdentifierName::new(SPAN, "d", ctx),
                false,
                ctx,
            ),
            None,
            [],
            false,
            ctx,
        );

        let stmt =
            if needs_await { Expression::new_await_expression(SPAN, expr, ctx) } else { expr };

        BlockStatement::boxed_with_scope_id(
            SPAN,
            [Statement::new_expression_statement(SPAN, stmt, ctx)],
            finally_scope_id,
            ctx,
        )
    }

    /// `class C {}` -> `var C = class C {};`
    fn transform_class_decl(
        mut class_decl: ArenaBox<'a, Class<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Statement<'a> {
        let (binding, original_span) = Self::preserve_class_expression_name(&class_decl, ctx);

        class_decl.r#type = ClassType::ClassExpression;
        let class_expr = Expression::ClassExpression(class_decl);

        Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Var,
            [VariableDeclarator::new(
                SPAN,
                binding.create_spanned_binding_pattern(original_span, ctx),
                None,
                Some(class_expr),
                false,
                ctx,
            )],
            false,
            ctx,
        )
    }

    /// Move the original class id symbol to a new `var`-style outer binding, and create a fresh
    /// `Class`-flagged symbol in the class scope for the named class expression's inner binding.
    ///
    /// Returns the outer `BoundIdentifier` (reusing the original symbol id) for the surrounding
    /// `var` declarator, along with the original `id.span` so the caller can emit the outer
    /// `BindingIdentifier` with the correct span. Mirrors the swap in
    /// `decorator::legacy::transform_class_declaration_with_class_decorators`.
    fn preserve_class_expression_name(
        class_decl: &Class<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> (BoundIdentifier<'a>, Span) {
        let id = class_decl.id.as_ref().expect("ClassDeclaration should have an id");
        let original_span = id.span;
        let class_scope_id = class_decl.scope_id();
        let scoping = ctx.scoping_mut();
        let inner_symbol_id = scoping.create_symbol(
            original_span,
            id.name,
            SymbolFlags::Class,
            class_scope_id,
            NodeId::DUMMY,
        );
        scoping.add_binding(class_scope_id, id.name, inner_symbol_id);
        let outer_symbol_id =
            id.symbol_id.replace(Some(inner_symbol_id)).expect("class always has a symbol id");
        *scoping.symbol_flags_mut(outer_symbol_id) = SymbolFlags::FunctionScopedVariable;
        (BoundIdentifier::new(id.name, outer_symbol_id), original_span)
    }
}
