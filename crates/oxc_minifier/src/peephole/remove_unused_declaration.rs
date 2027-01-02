use super::{PeepholeOptimizations, remove_unused_expression::ClassRemovability};
use crate::{CompressOptionsUnused, TraverseCtx, traverse_context::redeclared_symbols};
use oxc_ast::ast::*;
use oxc_ast_visit::VisitJs;
use oxc_ecmascript::{
    BoundNames,
    constant_evaluation::{DetermineValueType, ValueType},
};
use oxc_syntax::{scope::ScopeFlags, symbol::SymbolId};

struct ArgumentsFinder {
    found: bool,
}

impl<'a> VisitJs<'a> for ArgumentsFinder {
    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        self.found |= ident.name == "arguments";
    }

    // Arrows inherit arguments, but ordinary functions have their own binding.
    fn visit_function(&mut self, _: &Function<'a>, _: ScopeFlags) {}
}

impl<'a> PeepholeOptimizations {
    pub(super) fn can_remove_unused_declarators(ctx: &TraverseCtx<'a>) -> bool {
        ctx.options().unused != CompressOptionsUnused::Keep
            && !Self::is_script_root_scope(ctx)
            && !ctx.scoping().root_scope_flags().contains_direct_eval()
    }

    pub(super) fn remove_unused_rest_parameter(
        params: &mut FormalParameters<'a>,
        function_body: Option<&FunctionBody<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Some(rest) = &params.rest else { return };
        let BindingPattern::BindingIdentifier(id) = &rest.rest.argument else { return };
        let frame = ctx.state.body_frames.last();
        let flags = ctx.scoping().scope_flags(frame.scope_id);
        if ctx.options().unused == CompressOptionsUnused::Keep
            || flags.contains_direct_eval()
            || !Self::symbol_is_unused_by_count(id.symbol_id(), ctx)
        {
            return;
        }

        // A simple parameter list in a sloppy function enables mapped arguments
        // and changes arguments.callee, even when no positional parameters remain.
        if let Some(body) = function_body
            && !flags.is_strict_mode()
            && params
                .items
                .iter()
                .all(|p| p.pattern.is_binding_identifier() && p.initializer.is_none())
        {
            // Other code can inspect the active function via fn.arguments.
            // Only allow bodies that cannot call out, even through a getter.
            match body.statements.as_slice() {
                [] => {}
                [Statement::ReturnStatement(ret)] => match ret.argument.as_ref() {
                    None
                    | Some(Expression::ThisExpression(_) | Expression::FunctionExpression(_)) => {}
                    Some(Expression::Identifier(id))
                        if id.name != "arguments" && !ctx.is_global_reference(id) => {}
                    Some(Expression::ArrowFunctionExpression(arrow)) => {
                        let mut finder = ArgumentsFinder { found: false };
                        finder.visit_arrow_function_expression(arrow);
                        if finder.found {
                            return;
                        }
                    }
                    Some(expr) if expr.is_literal() => {}
                    _ => return,
                },
                _ => return,
            }
        }

        ctx.drop_rest_parameter(rest);
        params.rest = None;
    }

    /// Count-based unusedness for declaration removal and IIFE folding. The
    /// assignment, member-write, and single-use-substitution consumers instead
    /// pair `is_implicitly_observable` with their own count thresholds,
    /// because some runtime semantics can observe a binding independently of
    /// resolved references.
    pub(super) fn symbol_is_unused_by_count(symbol_id: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        !ctx.state.symbols.is_implicitly_observable(symbol_id)
            && ctx.symbol_has_no_live_references(symbol_id)
    }

    /// Function declarations additionally consume graph deadness, allowing
    /// self- and mutually-recursive cycles to be removed.
    fn function_has_no_live_references(symbol_id: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        Self::symbol_is_unused_by_count(symbol_id, ctx)
            || ctx.state.symbols.function_is_dead(symbol_id)
    }

    /// Return `true` when an exact function-valued initializer contains every
    /// reference to its own binding. Creating a function or arrow has no side
    /// effects, and without a reference from outside that function it can
    /// never be called.
    ///
    /// This check deliberately runs at the declarator removal site instead of
    /// registering declarators in the recursive-function graph. That keeps
    /// mutual declarator cycles unsupported, but also means statement
    /// relocation cannot leave a dead candidate in a non-removable AST slot.
    /// For example, `const f = () => f()` is removable, while adding `use(f)`
    /// supplies an outside reference and keeps it.
    fn self_recursive_function_declarator_is_unused(
        decl: &VariableDeclarator<'a>,
        symbol_id: SymbolId,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let Some(function_scope_id) = decl.init.as_ref().and_then(|init| match init {
            Expression::FunctionExpression(function) => function.scope_id.get(),
            Expression::ArrowFunctionExpression(arrow) => arrow.scope_id.get(),
            _ => None,
        }) else {
            return false;
        };

        // Covers exports, Script-root bindings, mapped arguments, Annex B
        // aliases, and `using`.
        if ctx.state.symbols.is_implicitly_observable(symbol_id) {
            return false;
        }

        ctx.scoping().get_resolved_references(symbol_id).all(|reference| {
            ctx.scoping()
                .scope_ancestors(reference.scope_id())
                .any(|scope_id| scope_id == function_scope_id)
        })
    }

    /// Keep an unused declarator when dropping its class initializer would
    /// leave an executing anonymous class expression without its inferred
    /// name. The name can be observed by static blocks and decorators before
    /// any later use of the binding, so `keep_names` cannot be applied after
    /// the declarator has been reduced to a bare class expression.
    fn class_initializer_name_needs_to_be_kept(
        decl: &VariableDeclarator<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let Some(init) = &decl.init else { return false };
        if !ctx.is_expression_whose_name_needs_to_be_kept(init) {
            return false;
        }
        let Expression::ClassExpression(class) = init else {
            return false;
        };
        matches!(Self::classify_class_removability(class, ctx), ClassRemovability::Keep)
    }

    fn is_sync_iterator_expr(expr: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        match expr {
            Expression::ArrayExpression(_)
            | Expression::StringLiteral(_)
            | Expression::TemplateLiteral(_) => true,
            Expression::Identifier(ident) => {
                ident.name == "arguments"
                    && ctx.is_global_reference(ident)
                    // arguments can be reassigned in non-strict mode
                    && ctx.current_scope_flags().is_strict_mode()
                    // check if any scope in a chain is a non-arrow function
                    && ctx.ancestor_scopes().any(|scope| {
                        let scope_flags = ctx.scoping().scope_flags(scope);
                        scope_flags.is_function() && !scope_flags.is_arrow()
                    })
            }
            _ => false,
        }
    }

    pub fn should_remove_unused_declarator(
        decl: &VariableDeclarator<'a>,
        kind: VariableDeclarationKind,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        if !Self::can_remove_unused_declarators(ctx) {
            return false;
        }
        // Unsafe to remove `using`, unable to statically determine usage of [Symbol.dispose].
        if kind.is_using() {
            return false;
        }
        match &decl.id {
            BindingPattern::BindingIdentifier(ident) => {
                let symbol_id = ident.symbol_id();
                // A catch-local `var` also declares the enclosing binding (its identifier
                // carries the catch parameter). Keep it while that binding is used.
                if kind.is_var()
                    && let Some(outer) = ctx.scoping().catch_var_binding(symbol_id)
                    && !Self::symbol_is_unused_by_count(outer, ctx)
                {
                    return false;
                }
                let is_unused = Self::symbol_is_unused_by_count(symbol_id, ctx)
                    || Self::self_recursive_function_declarator_is_unused(decl, symbol_id, ctx);
                is_unused && !Self::class_initializer_name_needs_to_be_kept(decl, ctx)
            }
            BindingPattern::ArrayPattern(ident) => {
                ident.is_empty()
                    && decl.init.as_ref().is_some_and(|expr| Self::is_sync_iterator_expr(expr, ctx))
            }
            BindingPattern::ObjectPattern(ident) => {
                ident.is_empty()
                    && decl.init.as_ref().is_some_and(|expr| {
                        !matches!(
                            expr.value_type(ctx),
                            ValueType::Null | ValueType::Undefined | ValueType::Undetermined
                        )
                    })
            }
            BindingPattern::AssignmentPattern(_) => false,
        }
    }

    /// Filter unused declarators out of a `KeepVar`-synthesized `var`
    /// statement. Both callers pass `KeepVar` output: a TRANSIENT statement
    /// that is not (yet) part of the live tree, whose declarators never
    /// carry initializers (`KeepVar` hoists names only).
    ///
    /// Because the statement is transient and init-less, removing a
    /// declarator discards no references and must NOT record a mutation or
    /// route through the `drop_*` helpers: if the caller then skips
    /// installation (e.g. `try_fold_if`'s already-canonical slot), nothing
    /// in the live AST changed this pass, and a spurious mutation spins the
    /// fixed-point loop past its iteration guard (bluebird.js, monitor-oxc).
    /// Installing — or declining to install — the filtered statement is the
    /// caller's mutation event. Removed declarations still need journaling:
    /// identity drops may have skipped the original subtree's drop walk.
    pub fn remove_unused_variable_declaration(
        mut stmt: Statement<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        let Statement::VariableDeclaration(var_decl) = &mut stmt else { return Some(stmt) };
        if !Self::can_remove_unused_declarators(ctx) {
            return Some(stmt);
        }
        let kind = var_decl.kind;
        var_decl.declarations.retain(|decl| {
            debug_assert!(
                decl.init.is_none(),
                "callers must pass KeepVar output (init-less declarators); a declarator \
                 with an init would need a `drop_*` walk for its references"
            );
            if !Self::should_remove_unused_declarator(decl, kind, ctx) {
                return true;
            }
            let scoping = ctx.scoping.scoping();
            let removed = &mut ctx.state.pass_changes.removed_declarations;
            decl.id.bound_names(&mut |ident| {
                for symbol_id in redeclared_symbols(ident.symbol_id(), scoping, false) {
                    removed.insert((symbol_id, ident.span));
                }
            });
            false
        });
        if var_decl.declarations.is_empty() {
            return None;
        }
        Some(stmt)
    }

    pub fn remove_unused_function_declaration(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let Statement::FunctionDeclaration(f) = stmt else { return };
        let Some(id) = &f.id else { return };
        if Self::can_remove_unused_function(id.symbol_id(), ctx) {
            let new_stmt = Statement::new_empty_statement(f.span, ctx);
            ctx.replace_statement(stmt, new_stmt);
        }
    }

    pub(super) fn can_remove_unused_function(symbol_id: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        if ctx.options().unused == CompressOptionsUnused::Keep {
            return false;
        }
        if Self::is_script_root_scope(ctx)
            || (ctx.current_scope_flags().contains_direct_eval()
                && ctx.state.symbols.liveness().is_none_or(|l| {
                    l.has_live_direct_eval(ctx.current_scope_id())
                        || l.has_live_direct_eval(ctx.scoping().symbol_scope_id(symbol_id))
                }))
        {
            return false;
        }
        Self::function_has_no_live_references(symbol_id, ctx)
    }

    pub fn remove_unused_class_declaration(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let Statement::ClassDeclaration(c) = stmt else { return };
        if ctx.options().unused == CompressOptionsUnused::Keep {
            return;
        }
        let Some(id) = &c.id else { return };
        let symbol_id = id.symbol_id();
        if Self::is_script_root_scope(ctx) || ctx.current_scope_flags().contains_direct_eval() {
            return;
        }
        if !Self::symbol_is_unused_by_count(symbol_id, ctx) {
            return;
        }
        if let Some(changed) = Self::remove_unused_class(c, ctx).map(|exprs| {
            if exprs.is_empty() {
                Statement::new_empty_statement(c.span, ctx)
            } else {
                let expr = Expression::new_sequence_expression(c.span, exprs, ctx);
                Statement::new_expression_statement(c.span, expr, ctx)
            }
        }) {
            ctx.replace_statement(stmt, changed);
        }
    }

    /// Whether bindings in the current scope are visible to later scripts.
    pub fn is_script_root_scope(ctx: &TraverseCtx<'a>) -> bool {
        ctx.scoping.current_scope_id() == ctx.scoping().root_scope_id()
            && ctx.source_type().is_script()
    }

    /// Remove unused specifiers from import declarations.
    ///
    /// Since we don't know if an import has side effects, we convert imports
    /// with all unused specifiers to side-effect-only imports (`import 'x'`)
    /// rather than removing them entirely.
    ///
    /// ## Example
    ///
    /// Input:
    /// ```js
    /// import a from 'a'
    /// import { b } from 'b'
    ///
    /// if (false) {
    ///   console.log(b)
    /// }
    /// ```
    ///
    /// Output:
    /// ```js
    /// import 'a'
    /// import 'b'
    /// ```
    pub fn remove_unused_import_specifiers(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let Statement::ImportDeclaration(import_decl) = stmt else { return };

        if import_decl.phase == Some(ImportPhase::Defer) {
            return;
        }

        // `import {} from 'x'` -> `import 'x'`
        if import_decl.phase.is_none()
            && import_decl.import_kind.is_value()
            && import_decl.specifiers.as_ref().is_some_and(|specifiers| specifiers.is_empty())
        {
            import_decl.specifiers = None;
            ctx.notice_change();
            return;
        }

        if ctx.options().treeshake.invalid_import_side_effects
            || ctx.options().unused == CompressOptionsUnused::Keep
        {
            return;
        }

        if ctx.scoping().root_scope_flags().contains_direct_eval() {
            return;
        }

        debug_assert!(!ctx.source_type().is_script(), "imports are not allowed in script mode");

        if import_decl.phase == Some(ImportPhase::Source) {
            if ctx.scoping().symbol_is_unused(
                import_decl.specifiers.as_ref().unwrap().first().unwrap().symbol_id(),
            ) {
                let new_stmt = Statement::new_empty_statement(import_decl.span, ctx);
                ctx.replace_statement(stmt, new_stmt);
            }

            return;
        }

        let Some(specifiers) = &mut import_decl.specifiers else {
            return;
        };

        let original_len = specifiers.len();

        specifiers.retain(|specifier| !ctx.scoping().symbol_is_unused(specifier.symbol_id()));

        if specifiers.len() != original_len {
            ctx.notice_change();
        }

        if specifiers.is_empty() {
            import_decl.specifiers = None;
            ctx.notice_change();
        }
    }
}
