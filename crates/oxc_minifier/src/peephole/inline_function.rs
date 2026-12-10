use oxc_allocator::{ArenaBox, ArenaVec};
use oxc_ast::ast::*;
use oxc_ast_visit::{Visit, VisitJsMut, walk, walk_js_mut};
use oxc_semantic::{ScopeFlags, Scoping};
use oxc_span::SPAN;
use oxc_str::IdentHashSet;
use oxc_syntax::{operator::UnaryOperator, scope::ScopeId, symbol::SymbolId};

use super::PeepholeOptimizations;
use crate::TraverseCtx;

struct Candidate {
    stmt_idx: usize,
    symbol_id: SymbolId,
    scope_id: ScopeId,
    placed: bool,
}

impl<'a> PeepholeOptimizations {
    /// Inline single-use `FunctionDeclaration`s into their sole expression
    /// reference within the same scope.
    pub(super) fn inline_single_use_function_declarations(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if stmts.len() < 2
            || ctx.is_tree_shake_only()
            || Self::is_script_root_scope(ctx)
            || ctx.current_scope_flags().contains_direct_eval()
        {
            return;
        }

        let decl_scope_id = ctx.current_scope_id();
        let mut candidates = ArenaVec::new_in(ctx);
        let scoping = ctx.scoping();
        let keep_function_names = ctx.options().keep_names.function;
        let manual_pure_functions = &ctx.options().treeshake.manual_pure_functions;
        let is_script = ctx.source_type().is_script();
        let root_scope_id = scoping.root_scope_id();

        let mut any_sloppy = false;

        for (stmt_idx, stmt) in stmts.iter().enumerate() {
            let Statement::FunctionDeclaration(f) = stmt else { continue };
            if f.r#type != FunctionType::FunctionDeclaration || f.body.is_none() {
                continue;
            }
            let Some(id) = &f.id else { continue };
            let Some(symbol_id) = id.symbol_id.get() else { continue };
            let Some(f_scope_id) = f.scope_id.get() else { continue };

            let refs = scoping.get_resolved_reference_ids(symbol_id);
            if refs.len() != 1 {
                continue;
            }
            let sole_ref = scoping.get_reference(refs[0]);
            if sole_ref.is_write()
                || !is_same_or_unwrapped_block_scope(sole_ref.scope_id(), decl_scope_id, scoping)
            {
                continue;
            }
            if ctx.state.symbols.is_implicitly_observable(symbol_id)
                || ctx.state.symbols.function_is_dead(symbol_id)
                || !scoping.symbol_redeclarations(symbol_id).is_empty()
            {
                continue;
            }

            // A hoisted sloppy block declaration is bound in the enclosing var scope,
            // so check direct eval, script-root visibility, and Annex B status against
            // its binding scope.
            let binding_scope_id = scoping.symbol_scope_id(symbol_id);
            if is_script && binding_scope_id == root_scope_id {
                continue;
            }
            let binding_scope_flags = scoping.scope_flags(binding_scope_id);
            if binding_scope_flags.contains_direct_eval() {
                continue;
            }

            // Valid as a sloppy declaration, but a SyntaxError as a named FunctionExpression.
            if keep_function_names
                && ((f.r#async && id.name == "await") || (f.generator && id.name == "yield"))
            {
                continue;
            }

            // Preserve calls matching `manual_pure_functions` (including dotted paths like `f.api`).
            if !manual_pure_functions.is_empty()
                && manual_pure_functions
                    .iter()
                    .any(|entry| entry.split('.').next() == Some(id.name.as_str()))
            {
                continue;
            }

            // A sloppy block declaration can also initialize an enclosing var binding.
            // Converting it to an expression loses that Annex B write.
            let is_sloppy = !binding_scope_flags.is_strict_mode();
            if is_sloppy && !f.r#async && !f.generator && !binding_scope_flags.is_var() {
                continue;
            }

            any_sloppy |= is_sloppy;
            candidates.push(Candidate { stmt_idx, symbol_id, scope_id: f_scope_id, placed: false });
        }

        if candidates.is_empty() {
            return;
        }

        if any_sloppy {
            let mut nested_annex_b = IdentHashSet::default();
            for stmt in stmts.iter() {
                collect_nested_annex_b_functions(stmt, false, &mut nested_annex_b);
            }
            if !nested_annex_b.is_empty() {
                candidates.retain(|candidate| {
                    let binding_scope_id = scoping.symbol_scope_id(candidate.symbol_id);
                    if scoping.scope_flags(binding_scope_id).is_strict_mode() {
                        return true;
                    }
                    let Statement::FunctionDeclaration(func) = &stmts[candidate.stmt_idx] else {
                        unreachable!();
                    };
                    let Some(id) = &func.id else { unreachable!() };
                    !nested_annex_b.contains(&id.name)
                });
                if candidates.is_empty() {
                    return;
                }
            }
        }

        // Sorted for `lookup_candidate`; placement uses `stmt_idx`, not this order.
        candidates.sort_unstable_by_key(|c| c.symbol_id);

        // Walk each statement while holding the others, so a candidate's declaration
        // is moved out of its slot (and the placeholder allocated) only once its sole
        // reference is placed. Unplaced declarations stay where they are; the walker
        // does not enter function bodies, so visiting them is a no-op. Placed slots
        // become EmptyStatement and are dropped by minimize_statements without
        // drop_statement.
        let mut remaining = candidates.len();
        let mut scopes = ArenaVec::new_in(ctx);
        for stmt_idx in 0..stmts.len() {
            let (before, rest) = stmts.split_at_mut(stmt_idx);
            let Some((current, after)) = rest.split_first_mut() else { unreachable!() };
            let mut inliner = FunctionInliner {
                ctx,
                candidates: &mut candidates,
                remaining,
                scopes: &mut scopes,
                stmt_idx,
                before,
                after,
            };
            inliner.visit_statement(current);
            remaining = inliner.remaining;
            if remaining == 0 {
                break;
            }
        }
    }
}

/// Pre-filter: whether `ref_scope_id` is `decl_scope_id` or a descendant
/// non-function/non-class-static-block scope that could have been unwrapped into
/// `decl_scope_id` without rewriting `Reference::scope_id`. Soundness is enforced
/// by `FunctionInliner`, which does not enter remaining nested scope nodes, so
/// only references now syntactically in `decl_scope_id` can match.
fn is_same_or_unwrapped_block_scope(
    ref_scope_id: ScopeId,
    decl_scope_id: ScopeId,
    scoping: &Scoping,
) -> bool {
    for scope_id in scoping.scope_ancestors(ref_scope_id) {
        if scope_id == decl_scope_id {
            return true;
        }
        let flags = scoping.scope_flags(scope_id);
        if flags.is_function() || flags.is_class_static_block() {
            return false;
        }
    }
    false
}

/// Collect names of plain function declarations nested inside a block, `if`,
/// `switch`, loop, `try`, or `with` without crossing into expressions or
/// nested function/class bodies (which start a new var scope).
fn collect_nested_annex_b_functions<'a>(
    stmt: &Statement<'a>,
    nested: bool,
    names: &mut IdentHashSet<'a>,
) {
    let mut collect_list = |stmts: &[Statement<'a>]| {
        for stmt in stmts {
            collect_nested_annex_b_functions(stmt, true, names);
        }
    };
    match stmt {
        Statement::FunctionDeclaration(function) => {
            if nested
                && !function.r#async
                && !function.generator
                && let Some(id) = &function.id
            {
                names.insert(id.name);
            }
        }
        Statement::LabeledStatement(s) => collect_nested_annex_b_functions(&s.body, nested, names),
        Statement::BlockStatement(s) => collect_list(&s.body),
        Statement::IfStatement(s) => {
            collect_nested_annex_b_functions(&s.consequent, true, names);
            if let Some(alt) = &s.alternate {
                collect_nested_annex_b_functions(alt, true, names);
            }
        }
        Statement::SwitchStatement(s) => {
            for case in &s.cases {
                collect_list(&case.consequent);
            }
        }
        Statement::TryStatement(s) => {
            collect_list(&s.block.body);
            if let Some(handler) = &s.handler {
                collect_list(&handler.body.body);
            }
            if let Some(finalizer) = &s.finalizer {
                collect_list(&finalizer.body);
            }
        }
        Statement::WithStatement(s) => collect_nested_annex_b_functions(&s.body, true, names),
        Statement::ForStatement(s) => collect_nested_annex_b_functions(&s.body, true, names),
        Statement::ForInStatement(s) => collect_nested_annex_b_functions(&s.body, true, names),
        Statement::ForOfStatement(s) => collect_nested_annex_b_functions(&s.body, true, names),
        Statement::WhileStatement(s) => collect_nested_annex_b_functions(&s.body, true, names),
        Statement::DoWhileStatement(s) => collect_nested_annex_b_functions(&s.body, true, names),
        _ => {}
    }
}

struct FunctionInliner<'a, 's> {
    ctx: &'s mut TraverseCtx<'a>,
    candidates: &'s mut ArenaVec<'a, Candidate>,
    remaining: usize,
    /// Scopes entered between the declaring statement list and the current node,
    /// outermost first. Each is evaluated at most once per evaluation of that list.
    scopes: &'s mut ArenaVec<'a, ScopeId>,
    /// Index of the statement being walked.
    stmt_idx: usize,
    /// Statements before and after `stmt_idx`, where candidate declarations live.
    before: &'s mut [Statement<'a>],
    after: &'s mut [Statement<'a>],
}

impl<'a> FunctionInliner<'a, '_> {
    /// Move the candidate's declaration out of its statement slot, leaving an
    /// `EmptyStatement`.
    fn take_function(&mut self, candidate_stmt_idx: usize) -> ArenaBox<'a, Function<'a>> {
        let slot = if candidate_stmt_idx < self.stmt_idx {
            &mut self.before[candidate_stmt_idx]
        } else {
            debug_assert!(candidate_stmt_idx > self.stmt_idx);
            &mut self.after[candidate_stmt_idx - self.stmt_idx - 1]
        };
        let empty = Statement::new_empty_statement(SPAN, self.ctx);
        let Statement::FunctionDeclaration(func) = std::mem::replace(slot, empty) else {
            unreachable!();
        };
        func
    }

    fn candidate_function(&self, candidate_stmt_idx: usize) -> &Function<'a> {
        let stmt = if candidate_stmt_idx < self.stmt_idx {
            &self.before[candidate_stmt_idx]
        } else {
            &self.after[candidate_stmt_idx - self.stmt_idx - 1]
        };
        let Statement::FunctionDeclaration(func) = stmt else { unreachable!() };
        func
    }

    /// Whether creating the candidate function inside the entered scopes gives it the
    /// same view of outer bindings as creating it in the declaring scope: no entered
    /// scope binds a name the function body mentions, and none contains direct eval.
    fn closure_env_unchanged(&self, candidate_stmt_idx: usize, func_scope_id: ScopeId) -> bool {
        let scoping = self.ctx.scoping();
        let mut has_bindings = false;
        for &scope_id in self.scopes.iter() {
            if scoping.scope_flags(scope_id).contains_direct_eval() {
                return false;
            }
            has_bindings |= !scoping.get_bindings(scope_id).is_empty();
        }
        if !has_bindings {
            return true;
        }
        let mut finder = NameFinder { scoping, scopes: self.scopes, func_scope_id, found: false };
        finder.visit_function(self.candidate_function(candidate_stmt_idx), ScopeFlags::Function);
        !finder.found
    }

    fn enter_scope(&mut self, scope_id: Option<ScopeId>) -> bool {
        let Some(scope_id) = scope_id else { return false };
        self.scopes.push(scope_id);
        true
    }

    fn leave_scope(&mut self, entered: bool) {
        if entered {
            self.scopes.pop();
        }
    }

    fn lookup_candidate(&self, symbol_id: SymbolId) -> Option<usize> {
        self.candidates.binary_search_by_key(&symbol_id, |c| c.symbol_id).ok()
    }

    /// Try to replace `expr` (an `IdentifierReference` to a single-use candidate)
    /// with a `FunctionExpression`. Returns `Some(func.pure)` on success.
    fn try_place_expression(&mut self, expr: &mut Expression<'a>) -> Option<bool> {
        let Expression::Identifier(ident) = expr else { return None };
        let reference_id = ident.reference_id.get()?;
        let symbol_id = self.ctx.scoping().get_reference(reference_id).symbol_id()?;
        let candidate_idx = self.lookup_candidate(symbol_id)?;
        let candidate = &mut self.candidates[candidate_idx];
        if candidate.placed {
            return None;
        }
        let scope_id = candidate.scope_id;
        let candidate_stmt_idx = candidate.stmt_idx;
        if !self.scopes.is_empty() && !self.closure_env_unchanged(candidate_stmt_idx, scope_id) {
            return None;
        }
        self.candidates[candidate_idx].placed = true;
        let mut func = self.take_function(candidate_stmt_idx);
        let pure = func.pure;

        // The function now closes over the innermost entered scope.
        if let Some(&parent_scope_id) = self.scopes.last() {
            self.ctx.scoping_mut().change_scope_parent_id(scope_id, Some(parent_scope_id));
        }

        if let Some(liveness) = self.ctx.state.symbols.liveness_mut() {
            liveness.unregister_function_declaration(scope_id, symbol_id);
        }

        func.r#type = FunctionType::FunctionExpression;
        if !self.ctx.options().keep_names.function {
            func.id = None;
        }
        // When `keep_names.function` is enabled, the retained name keeps its original
        // outer `SymbolId` with no live uses; mangling rebuilds the function-expression
        // binding from the transformed AST.
        self.ctx.replace_expression(expr, Expression::FunctionExpression(func));
        self.remaining -= 1;

        Some(pure)
    }

    fn visit_call_or_new(
        &mut self,
        callee: &mut Expression<'a>,
        arguments: &mut ArenaVec<'a, Argument<'a>>,
        pure: &mut bool,
    ) {
        if self.remaining == 0 {
            return;
        }
        if matches!(callee, Expression::Identifier(_)) {
            if let Some(is_pure) = self.try_place_expression(callee)
                && is_pure
            {
                *pure = true;
                if let Expression::FunctionExpression(func) = callee {
                    func.pure = false;
                }
            }
        } else {
            self.visit_expression(callee);
        }
        self.visit_arguments(arguments);
    }
}

impl<'a> VisitJsMut<'a> for FunctionInliner<'a, '_> {
    fn visit_statement(&mut self, it: &mut Statement<'a>) {
        if self.remaining == 0 {
            return;
        }
        walk_js_mut::walk_statement(self, it);
    }

    fn visit_expression(&mut self, it: &mut Expression<'a>) {
        if self.remaining == 0 {
            return;
        }
        if self.try_place_expression(it).is_some() {
            return;
        }
        walk_js_mut::walk_expression(self, it);
    }

    fn visit_export_default_declaration(&mut self, it: &mut ExportDefaultDeclaration<'a>) {
        if self.remaining == 0 {
            return;
        }
        if matches!(it.declaration, ExportDefaultDeclarationKind::Identifier(_)) {
            return;
        }
        walk_js_mut::walk_export_default_declaration(self, it);
    }

    fn visit_unary_expression(&mut self, it: &mut UnaryExpression<'a>) {
        if self.remaining == 0 {
            return;
        }
        if it.operator == UnaryOperator::Delete && matches!(it.argument, Expression::Identifier(_))
        {
            return;
        }
        walk_js_mut::walk_unary_expression(self, it);
    }

    fn visit_object_property(&mut self, it: &mut ObjectProperty<'a>) {
        if self.remaining == 0 {
            return;
        }
        if it.shorthand {
            if it.key.is_specific_id("__proto__") {
                return;
            }
            if self.try_place_expression(&mut it.value).is_some() {
                it.shorthand = false;
            }
            return;
        }
        walk_js_mut::walk_object_property(self, it);
    }

    fn visit_call_expression(&mut self, it: &mut CallExpression<'a>) {
        self.visit_call_or_new(&mut it.callee, &mut it.arguments, &mut it.pure);
    }

    fn visit_new_expression(&mut self, it: &mut NewExpression<'a>) {
        self.visit_call_or_new(&mut it.callee, &mut it.arguments, &mut it.pure);
    }

    // Blocks run at most once per evaluation of the enclosing statement list
    // (loop bodies are never entered).
    fn visit_block_statement(&mut self, it: &mut BlockStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        // A sloppy plain block function's binding is moved to the var scope, so
        // the block scope does not list the block-local name it shadows.
        if !self.ctx.current_scope_flags().is_strict_mode()
            && it.body.iter().any(is_annex_b_function_declaration)
        {
            return;
        }
        let entered = self.enter_scope(it.scope_id.get());
        self.visit_statements(&mut it.body);
        self.leave_scope(entered);
    }

    fn visit_function(&mut self, _it: &mut Function<'a>, _flags: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _it: &mut ArrowFunctionExpression<'a>) {}

    fn visit_class(&mut self, it: &mut Class<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.visit_decorators(&mut it.decorators);
    }

    fn visit_switch_statement(&mut self, it: &mut SwitchStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.visit_expression(&mut it.discriminant);
    }

    fn visit_catch_clause(&mut self, it: &mut CatchClause<'a>) {
        if self.remaining == 0 {
            return;
        }
        let entered = self.enter_scope(it.scope_id.get());
        if let Some(param) = &mut it.param {
            self.visit_catch_parameter(param);
        }
        self.visit_block_statement(&mut it.body);
        self.leave_scope(entered);
    }

    fn visit_with_statement(&mut self, it: &mut WithStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.visit_expression(&mut it.object);
    }

    // Loop heads that run once: `for` init and the `for-in`/`for-of` right-hand side.
    // They run in the head scope, which has the `let`/`const` bindings of the head.
    fn visit_for_statement(&mut self, it: &mut ForStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        if let Some(init) = &mut it.init {
            let entered = self.enter_scope(it.scope_id.get());
            self.visit_for_statement_init(init);
            self.leave_scope(entered);
        }
    }

    fn visit_for_in_statement(&mut self, it: &mut ForInStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        let entered = self.enter_scope(it.scope_id.get());
        self.visit_expression(&mut it.right);
        self.leave_scope(entered);
    }

    fn visit_for_of_statement(&mut self, it: &mut ForOfStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        let entered = self.enter_scope(it.scope_id.get());
        self.visit_expression(&mut it.right);
        self.leave_scope(entered);
    }

    fn visit_while_statement(&mut self, _it: &mut WhileStatement<'a>) {}

    fn visit_do_while_statement(&mut self, _it: &mut DoWhileStatement<'a>) {}
}

/// A plain function declaration directly in a block (through labels).
fn is_annex_b_function_declaration(stmt: &Statement<'_>) -> bool {
    match stmt {
        Statement::FunctionDeclaration(f) => !f.r#async && !f.generator,
        Statement::LabeledStatement(s) => is_annex_b_function_declaration(&s.body),
        _ => false,
    }
}

/// Finds whether a function has an identifier reference that does not resolve
/// inside the function and is named like a binding in any of `scopes`.
struct NameFinder<'s> {
    scoping: &'s Scoping,
    scopes: &'s [ScopeId],
    func_scope_id: ScopeId,
    found: bool,
}

impl NameFinder<'_> {
    /// Whether the reference resolves to a symbol declared in the function or a scope
    /// nested in it. This uses the symbol's scope rather than `Reference::scope_id`,
    /// which other passes may leave stale.
    fn resolves_inside(&self, it: &IdentifierReference<'_>) -> bool {
        let Some(reference_id) = it.reference_id.get() else { return false };
        let Some(symbol_id) = self.scoping.get_reference(reference_id).symbol_id() else {
            return false;
        };
        let symbol_scope_id = self.scoping.symbol_scope_id(symbol_id);
        self.scoping.scope_ancestors(symbol_scope_id).any(|scope_id| scope_id == self.func_scope_id)
    }
}

impl<'a> Visit<'a> for NameFinder<'_> {
    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        if !self.found
            && self
                .scopes
                .iter()
                .any(|&scope_id| self.scoping.get_bindings(scope_id).contains_key(&it.name))
            && !self.resolves_inside(it)
        {
            self.found = true;
        }
    }

    fn visit_expression(&mut self, it: &Expression<'a>) {
        if !self.found {
            walk::walk_expression(self, it);
        }
    }

    fn visit_statement(&mut self, it: &Statement<'a>) {
        if !self.found {
            walk::walk_statement(self, it);
        }
    }
}
