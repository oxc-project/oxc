use std::{cell::Cell, fmt::Write};

use rustc_hash::FxHashMap;

use oxc_allocator::{ArenaBox, ArenaVec, TakeIn};
use oxc_ast::{ast::*, builder::AstBuilder};
use oxc_ast_visit::{VisitJs, VisitJsMut, walk_js, walk_js_mut};
use oxc_semantic::{ScopeFlags, Scoping};
use oxc_span::SPAN;
use oxc_str::{Ident, IdentHashSet};
use oxc_syntax::{
    operator::UnaryOperator,
    scope::ScopeId,
    symbol::{SymbolFlags, SymbolId},
};

use super::PeepholeOptimizations;
use crate::TraverseCtx;

const MAX_CHAIN_DEPTH: u32 = 32;

enum Placement {
    SameScope,
    CrossScope { target_scope_id: ScopeId, conflicts: Vec<(ScopeId, SymbolId)> },
}

struct Candidate {
    stmt_idx: usize,
    symbol_id: SymbolId,
    scope_id: ScopeId,
    sole_ref_scope_id: ScopeId,
    placed: bool,
}

impl<'a> PeepholeOptimizations {
    /// Inline single-use `FunctionDeclaration`s into their sole expression
    /// reference within the same statement list or an eligible descendant scope.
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
        let decl_is_strict = scoping.scope_flags(decl_scope_id).is_strict_mode();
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
            let sole_ref_scope_id = sole_ref.scope_id();
            if sole_ref.is_write()
                || !is_eligible_descendant_scope(
                    sole_ref_scope_id,
                    decl_scope_id,
                    f_scope_id,
                    scoping,
                )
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
            candidates.push(Candidate {
                stmt_idx,
                symbol_id,
                scope_id: f_scope_id,
                sole_ref_scope_id,
                placed: false,
            });
        }

        if candidates.is_empty() {
            return;
        }

        let mut nested_annex_b = IdentHashSet::default();
        if any_sloppy || !decl_is_strict {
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

        let mut active_fn_scopes = ArenaVec::new_in(ctx);
        for candidate in &candidates {
            for scope_id in scoping.scope_ancestors(candidate.sole_ref_scope_id) {
                if scope_id == decl_scope_id {
                    break;
                }
                if scoping.scope_flags(scope_id).is_function() {
                    active_fn_scopes.push(scope_id);
                }
            }
        }
        active_fn_scopes.sort_unstable();
        active_fn_scopes.dedup();

        // Walk each statement while holding the others, so a candidate's declaration
        // is moved out of its slot (and the placeholder allocated) only once its sole
        // reference is placed. Placed slots become EmptyStatement and are dropped by
        // minimize_statements without drop_statement.
        let mut remaining = candidates.len();
        let mut scope_stack = ArenaVec::new_in(ctx);
        let mut renames = FxHashMap::default();

        // Phase 1: walk non-candidate statements in `stmts`.
        for stmt_idx in 0..stmts.len() {
            if let Statement::FunctionDeclaration(f) = &stmts[stmt_idx]
                && let Some(id) = &f.id
                && let Some(sym) = id.symbol_id.get()
                && candidates.binary_search_by_key(&sym, |c| c.symbol_id).is_ok()
            {
                continue;
            }
            let (before, rest) = stmts.split_at_mut(stmt_idx);
            let Some((current, after)) = rest.split_first_mut() else { unreachable!() };
            let mut inliner = FunctionInliner {
                ctx,
                decl_is_strict,
                candidates: &mut candidates,
                active_fn_scopes: &active_fn_scopes,
                remaining,
                nested_annex_b: &nested_annex_b,
                scope_stack: &mut scope_stack,
                in_repeatable_scope: false,
                nested_class_depth: 0,
                chain_depth: 0,
                renames: &mut renames,
                stmt_idx,
                before,
                after,
            };
            inliner.visit_statement(current);
            debug_assert!(inliner.scope_stack.is_empty());
            debug_assert_eq!(inliner.nested_class_depth, 0);
            debug_assert!(!inliner.in_repeatable_scope);
            remaining = inliner.remaining;
            if remaining == 0 {
                break;
            }
        }

        // Phase 2: walk remaining unplaced candidate bodies so single-use helpers
        // referenced only inside an unplaced candidate can still inline in the same pass.
        if remaining > 0 {
            for candidate_idx in 0..candidates.len() {
                if remaining == 0 {
                    break;
                }
                if candidates[candidate_idx].placed {
                    continue;
                }
                let scope_id = candidates[candidate_idx].scope_id;
                let stmt_idx = candidates[candidate_idx].stmt_idx;
                if active_fn_scopes.binary_search(&scope_id).is_err() {
                    #[cfg(debug_assertions)]
                    assert_pruned_function_has_no_candidate_ref(
                        ctx.scoping(),
                        &candidates,
                        stmt_idx,
                        scope_id,
                    );
                    continue;
                }
                let (before, rest) = stmts.split_at_mut(stmt_idx);
                let Some((current, after)) = rest.split_first_mut() else { unreachable!() };
                let Statement::FunctionDeclaration(func) = current else { unreachable!() };
                let mut inliner = FunctionInliner {
                    ctx,
                    decl_is_strict,
                    candidates: &mut candidates,
                    active_fn_scopes: &active_fn_scopes,
                    remaining,
                    nested_annex_b: &nested_annex_b,
                    scope_stack: &mut scope_stack,
                    in_repeatable_scope: true,
                    nested_class_depth: 0,
                    chain_depth: 0,
                    renames: &mut renames,
                    stmt_idx,
                    before,
                    after,
                };
                walk_js_mut::walk_function(&mut inliner, func, ScopeFlags::Function);
                debug_assert!(inliner.scope_stack.is_empty());
                debug_assert_eq!(inliner.nested_class_depth, 0);
                remaining = inliner.remaining;
            }
        }

        if !renames.is_empty() {
            let mut renamer =
                SymbolRenamer { ast: &ctx.ast, scoping: ctx.scoping(), renames: &renames };
            for stmt in stmts.iter_mut() {
                renamer.visit_statement(stmt);
            }
        }
    }
}

/// Whether `ref_scope_id` is `decl_scope_id` or a descendant scope outside `f_scope_id`
/// and not enclosed in a `with` statement.
fn is_eligible_descendant_scope(
    ref_scope_id: ScopeId,
    decl_scope_id: ScopeId,
    f_scope_id: ScopeId,
    scoping: &Scoping,
) -> bool {
    for scope_id in scoping.scope_ancestors(ref_scope_id) {
        if scope_id == decl_scope_id {
            return true;
        }
        if scope_id == f_scope_id || scoping.scope_flags(scope_id).is_with() {
            return false;
        }
    }
    false
}

#[cfg(debug_assertions)]
fn assert_pruned_function_has_no_candidate_ref(
    scoping: &Scoping,
    candidates: &[Candidate],
    current_stmt_idx: usize,
    fn_scope_id: ScopeId,
) {
    for candidate in candidates {
        if !candidate.placed && candidate.stmt_idx != current_stmt_idx {
            debug_assert!(
                !scoping.scope_ancestors(candidate.sole_ref_scope_id).any(|s| s == fn_scope_id),
                "pruned function scope {fn_scope_id:?} contains candidate's sole reference"
            );
        }
    }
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
    decl_is_strict: bool,
    candidates: &'s mut ArenaVec<'a, Candidate>,
    active_fn_scopes: &'s [ScopeId],
    remaining: usize,
    nested_annex_b: &'s IdentHashSet<'a>,
    /// Live intervening scopes strictly below `decl_scope_id`.
    scope_stack: &'s mut ArenaVec<'a, Option<ScopeId>>,
    in_repeatable_scope: bool,
    nested_class_depth: u32,
    chain_depth: u32,
    renames: &'s mut FxHashMap<SymbolId, Ident<'a>>,
    /// Index of the statement being walked.
    stmt_idx: usize,
    /// Statements before and after `stmt_idx`, where candidate declarations live.
    before: &'s mut [Statement<'a>],
    after: &'s mut [Statement<'a>],
}

impl<'a> FunctionInliner<'a, '_> {
    fn get_function(&self, candidate_stmt_idx: usize) -> &Function<'a> {
        let slot = if candidate_stmt_idx < self.stmt_idx {
            &self.before[candidate_stmt_idx]
        } else {
            debug_assert!(candidate_stmt_idx > self.stmt_idx);
            &self.after[candidate_stmt_idx - self.stmt_idx - 1]
        };
        let Statement::FunctionDeclaration(func) = slot else {
            unreachable!();
        };
        func
    }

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

    fn lookup_candidate(&self, symbol_id: SymbolId) -> Option<usize> {
        self.candidates.binary_search_by_key(&symbol_id, |c| c.symbol_id).ok()
    }

    fn has_active_fn_scope(&self, scope_id: ScopeId) -> bool {
        self.active_fn_scopes.binary_search(&scope_id).is_ok()
    }

    #[cfg(debug_assertions)]
    fn assert_pruned_function_has_no_candidate_ref(&self, fn_scope_id: ScopeId) {
        assert_pruned_function_has_no_candidate_ref(
            self.ctx.scoping(),
            self.candidates,
            self.stmt_idx,
            fn_scope_id,
        );
    }

    /// Validate moving `func` (with `f_scope_id`) into the current live
    /// `scope_stack` position.
    fn validate_placement(
        &self,
        func: &Function<'a>,
        f_scope_id: ScopeId,
        is_call_callee: bool,
    ) -> Option<Placement> {
        if self.scope_stack.is_empty() {
            return Some(Placement::SameScope);
        }

        // Inside a repeatable execution context (function/arrow body or instance field
        // initializer), only inline direct calls to strict non-generator functions:
        // non-call uses would allocate a new closure identity per invocation, generators
        // carry per-instance prototype/state expectations, and sloppy functions expose
        // `.caller`, `arguments.callee`, and nested Annex B shadowing.
        if self.in_repeatable_scope && (!is_call_callee || func.generator || !self.decl_is_strict) {
            return None;
        }

        let scoping = self.ctx.scoping();
        let mut target_scope_id = None;
        for &maybe_scope_id in self.scope_stack.iter() {
            let scope_id = maybe_scope_id?;
            let flags = scoping.scope_flags(scope_id);
            if flags.contains(ScopeFlags::With) {
                return None;
            }
            if !self.decl_is_strict && flags.is_strict_mode() {
                return None;
            }
            target_scope_id = Some(scope_id);
        }

        let options = self.ctx.options();
        let allow_alpha_rename = !options.keep_names.function && !options.keep_names.class;
        let conflicts = collect_capture_or_private_conflicts(
            func,
            f_scope_id,
            self.scope_stack,
            self.nested_class_depth > 0,
            allow_alpha_rename,
            &options.treeshake.manual_pure_functions,
            self.nested_annex_b,
            scoping,
        )?;

        target_scope_id.map(|target_scope_id| Placement::CrossScope { target_scope_id, conflicts })
    }

    /// Try to replace `expr` (an `IdentifierReference` to a single-use candidate)
    /// with a `FunctionExpression`. Returns `Some(func.pure)` on success.
    fn try_place_expression(
        &mut self,
        expr: &mut Expression<'a>,
        is_call_callee: bool,
    ) -> Option<bool> {
        let Expression::Identifier(ident) = expr else { return None };
        let reference_id = ident.reference_id.get()?;
        let symbol_id = self.ctx.scoping().get_reference(reference_id).symbol_id()?;
        let candidate_idx = self.lookup_candidate(symbol_id)?;
        let candidate = &self.candidates[candidate_idx];
        if candidate.placed || candidate.stmt_idx == self.stmt_idx {
            return None;
        }
        let scope_id = candidate.scope_id;
        let candidate_stmt_idx = candidate.stmt_idx;
        let placement = self.validate_placement(
            self.get_function(candidate_stmt_idx),
            scope_id,
            is_call_callee,
        )?;

        let reparent_target = match placement {
            Placement::SameScope => None,
            Placement::CrossScope { target_scope_id, conflicts } => {
                for (conflict_scope_id, conflict_symbol_id) in conflicts {
                    let new_name = generate_unique_name(
                        self.ctx.scoping().symbol_name(conflict_symbol_id),
                        self.ctx.scoping(),
                        &self.ctx.ast,
                    );
                    self.ctx.rename_symbol(conflict_symbol_id, conflict_scope_id, new_name);
                    self.renames.insert(conflict_symbol_id, new_name);
                }
                Some(target_scope_id)
            }
        };

        self.candidates[candidate_idx].placed = true;
        let mut func = self.take_function(candidate_stmt_idx);
        let pure = func.pure;

        if let Some(liveness) = self.ctx.state.symbols.liveness_mut() {
            liveness.unregister_function_declaration(scope_id, symbol_id);
        }

        if let Some(target_scope_id) = reparent_target {
            self.ctx.set_scope_parent_id(scope_id, Some(target_scope_id));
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

        // Immediately walk the placed function body to resolve single-pass chains
        // against the live `scope_stack`.
        if self.remaining > 0 && self.chain_depth < MAX_CHAIN_DEPTH {
            if self.has_active_fn_scope(scope_id) {
                if let Expression::FunctionExpression(placed_fn) = expr {
                    self.chain_depth += 1;
                    let prev_repeatable = self.in_repeatable_scope;
                    self.in_repeatable_scope = true;
                    walk_js_mut::walk_function(self, placed_fn, ScopeFlags::Function);
                    self.in_repeatable_scope = prev_repeatable;
                    self.chain_depth -= 1;
                }
            } else {
                #[cfg(debug_assertions)]
                self.assert_pruned_function_has_no_candidate_ref(scope_id);
            }
        }

        Some(pure)
    }

    fn visit_call_or_new(
        &mut self,
        callee: &mut Expression<'a>,
        arguments: &mut ArenaVec<'a, Argument<'a>>,
        pure: &mut bool,
        is_direct_callee: bool,
    ) {
        if self.remaining == 0 {
            return;
        }
        if matches!(callee, Expression::Identifier(_)) {
            if let Some(is_pure) = self.try_place_expression(callee, is_direct_callee)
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
    fn enter_scope(&mut self, _flags: ScopeFlags, scope_id: &Cell<Option<ScopeId>>) {
        self.scope_stack.push(scope_id.get());
    }

    fn leave_scope(&mut self) {
        self.scope_stack.pop();
    }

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
        if self.try_place_expression(it, false).is_some() {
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
            if self.try_place_expression(&mut it.value, false).is_some() {
                it.shorthand = false;
            }
            return;
        }
        walk_js_mut::walk_object_property(self, it);
    }

    fn visit_call_expression(&mut self, it: &mut CallExpression<'a>) {
        self.visit_call_or_new(&mut it.callee, &mut it.arguments, &mut it.pure, !it.optional);
    }

    fn visit_new_expression(&mut self, it: &mut NewExpression<'a>) {
        self.visit_call_or_new(&mut it.callee, &mut it.arguments, &mut it.pure, false);
    }

    fn visit_function(&mut self, it: &mut Function<'a>, flags: ScopeFlags) {
        if self.remaining == 0 {
            return;
        }
        let Some(fn_scope_id) = it.scope_id.get() else {
            return;
        };
        if !self.has_active_fn_scope(fn_scope_id) {
            #[cfg(debug_assertions)]
            self.assert_pruned_function_has_no_candidate_ref(fn_scope_id);
            return;
        }
        let prev_repeatable = self.in_repeatable_scope;
        self.in_repeatable_scope = true;
        walk_js_mut::walk_function(self, it, flags);
        self.in_repeatable_scope = prev_repeatable;
    }

    fn visit_arrow_function_expression(&mut self, it: &mut ArrowFunctionExpression<'a>) {
        if self.remaining == 0 {
            return;
        }
        let Some(fn_scope_id) = it.scope_id.get() else {
            return;
        };
        if !self.has_active_fn_scope(fn_scope_id) {
            #[cfg(debug_assertions)]
            self.assert_pruned_function_has_no_candidate_ref(fn_scope_id);
            return;
        }
        let prev_repeatable = self.in_repeatable_scope;
        self.in_repeatable_scope = true;
        walk_js_mut::walk_arrow_function_expression(self, it);
        self.in_repeatable_scope = prev_repeatable;
    }

    fn visit_class(&mut self, it: &mut Class<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.visit_decorators(&mut it.decorators);
        self.enter_scope(ScopeFlags::StrictMode, &it.scope_id);
        self.nested_class_depth += 1;
        if let Some(heritage) = &mut it.heritage {
            self.visit_class_heritage(heritage);
        }
        self.visit_class_body(&mut it.body);
        self.nested_class_depth -= 1;
        self.leave_scope();
    }

    fn visit_property_definition(&mut self, it: &mut PropertyDefinition<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.visit_decorators(&mut it.decorators);
        self.visit_property_key(&mut it.key);
        if let Some(value) = &mut it.value {
            if it.r#static {
                self.visit_expression(value);
            } else {
                let prev_repeatable = self.in_repeatable_scope;
                self.in_repeatable_scope = true;
                self.visit_expression(value);
                self.in_repeatable_scope = prev_repeatable;
            }
        }
    }

    fn visit_accessor_property(&mut self, it: &mut AccessorProperty<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.visit_decorators(&mut it.decorators);
        self.visit_property_key(&mut it.key);
        if let Some(value) = &mut it.value {
            if it.r#static {
                self.visit_expression(value);
            } else {
                let prev_repeatable = self.in_repeatable_scope;
                self.in_repeatable_scope = true;
                self.visit_expression(value);
                self.in_repeatable_scope = prev_repeatable;
            }
        }
    }

    // `with` bodies always reject placement because `ScopeFlags::With` is on the
    // intervening scope stack, so only `object` needs visiting.
    fn visit_with_statement(&mut self, it: &mut WithStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.visit_expression(&mut it.object);
    }

    // Only once-executed loop headers (`for` init and `for-in`/`for-of` right) are visited.
    fn visit_for_statement(&mut self, it: &mut ForStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        if let Some(init) = &mut it.init {
            self.enter_scope(ScopeFlags::empty(), &it.scope_id);
            self.visit_for_statement_init(init);
            self.leave_scope();
        }
    }

    fn visit_for_in_statement(&mut self, it: &mut ForInStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.enter_scope(ScopeFlags::empty(), &it.scope_id);
        self.visit_expression(&mut it.right);
        self.leave_scope();
    }

    fn visit_for_of_statement(&mut self, it: &mut ForOfStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.enter_scope(ScopeFlags::empty(), &it.scope_id);
        self.visit_expression(&mut it.right);
        self.leave_scope();
    }

    fn visit_while_statement(&mut self, _it: &mut WhileStatement<'a>) {}

    fn visit_do_while_statement(&mut self, _it: &mut DoWhileStatement<'a>) {}
}

/// Scan `func` once to check whether moving it across `intervening` scopes would
/// shadow any free `IdentifierReference` or rebind a `PrivateIdentifier` inside
/// a nested class. Returns `Some(conflicts)` with safely alpha-renameable
/// shadowing bindings in `intervening`, or `None` if an unresolvable conflict exists.
fn collect_capture_or_private_conflicts(
    func: &Function<'_>,
    f_scope_id: ScopeId,
    intervening: &[Option<ScopeId>],
    check_private_ident: bool,
    allow_alpha_rename: bool,
    manual_pure_functions: &[String],
    nested_annex_b: &IdentHashSet<'_>,
    scoping: &Scoping,
) -> Option<Vec<(ScopeId, SymbolId)>> {
    struct ConflictChecker<'a, 's> {
        f_scope_id: ScopeId,
        intervening: &'s [Option<ScopeId>],
        check_private_ident: bool,
        allow_alpha_rename: bool,
        manual_pure_functions: &'s [String],
        nested_annex_b: &'s IdentHashSet<'a>,
        scoping: &'s Scoping,
        conflict: bool,
        renameable_conflicts: Vec<(ScopeId, SymbolId)>,
    }

    impl<'a> VisitJs<'a> for ConflictChecker<'_, '_> {
        fn visit_statement(&mut self, it: &Statement<'a>) {
            if self.conflict {
                return;
            }
            walk_js::walk_statement(self, it);
        }

        fn visit_expression(&mut self, it: &Expression<'a>) {
            if self.conflict {
                return;
            }
            walk_js::walk_expression(self, it);
        }

        fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
            if self.conflict || it.name == "arguments" {
                return;
            }
            let is_local = it
                .reference_id
                .get()
                .and_then(|ref_id| self.scoping.get_reference(ref_id).symbol_id())
                .is_some_and(|sym_id| {
                    let sym_scope = self.scoping.symbol_scope_id(sym_id);
                    self.scoping.scope_ancestors(sym_scope).any(|s| s == self.f_scope_id)
                });
            if is_local {
                return;
            }
            // In sloppy mode, `oxc_semantic` hoists block `function` declarations to the
            // enclosing var scope, so `get_binding(block_scope, name)` does not see the
            // Annex B block-local binding that shadows the outer var at block entry.
            if !self.nested_annex_b.is_empty() && self.nested_annex_b.contains(&it.name) {
                self.conflict = true;
                return;
            }
            for &scope_id in self.intervening.iter().flatten() {
                let Some(conflict_sym) = self.scoping.get_binding(scope_id, it.name) else {
                    continue;
                };
                if !self.allow_alpha_rename
                    || !can_alpha_rename_binding(
                        scope_id,
                        conflict_sym,
                        it.name,
                        self.manual_pure_functions,
                        self.scoping,
                    )
                {
                    self.conflict = true;
                    return;
                }
                if !self.renameable_conflicts.contains(&(scope_id, conflict_sym)) {
                    self.renameable_conflicts.push((scope_id, conflict_sym));
                }
            }
        }

        fn visit_private_identifier(&mut self, _it: &PrivateIdentifier<'a>) {
            if self.check_private_ident {
                self.conflict = true;
            }
        }
    }

    let mut checker = ConflictChecker {
        f_scope_id,
        intervening,
        check_private_ident,
        allow_alpha_rename,
        manual_pure_functions,
        nested_annex_b,
        scoping,
        conflict: false,
        renameable_conflicts: Vec::new(),
    };
    walk_js::walk_function(&mut checker, func, ScopeFlags::Function);
    (!checker.conflict).then_some(checker.renameable_conflicts)
}

/// Whether a shadowing local binding in an intervening scope can be safely
/// alpha-renamed so cross-scope inlining stays sound and idempotent with mangling.
fn can_alpha_rename_binding(
    scope_id: ScopeId,
    symbol_id: SymbolId,
    name: Ident<'_>,
    manual_pure_functions: &[String],
    scoping: &Scoping,
) -> bool {
    if name == "arguments" {
        return false;
    }
    let scope_flags = scoping.scope_flags(scope_id);
    if scope_flags.contains_direct_eval() {
        return false;
    }
    if !manual_pure_functions.is_empty()
        && manual_pure_functions.iter().any(|entry| entry.split('.').next() == Some(name.as_str()))
    {
        return false;
    }
    // A `var` redeclaring a `catch` parameter prints one identifier for two bindings.
    if scoping
        .catch_var_bindings()
        .any(|(catch_sym, var_sym)| catch_sym == symbol_id || var_sym == symbol_id)
    {
        return false;
    }
    if !scope_flags.is_strict_mode() {
        if scoping.symbol_flags(symbol_id).intersects(SymbolFlags::Function) {
            return false;
        }
        if scoping.get_resolved_references(symbol_id).any(|reference| {
            scoping
                .scope_ancestors(reference.scope_id())
                .any(|anc| scoping.scope_flags(anc).contains(ScopeFlags::With))
        }) {
            return false;
        }
    }
    true
}

fn generate_unique_name<'a>(base: &str, scoping: &Scoping, ast: &AstBuilder<'a>) -> Ident<'a> {
    let base = base.trim_start_matches('_');
    let mut candidate = String::with_capacity(base.len() + 2);
    candidate.push('_');
    candidate.push_str(base);
    let prefix_len = candidate.len();
    let mut suffix = 2u32;
    loop {
        if !scoping.root_unresolved_references().contains_key(candidate.as_str())
            && !scoping.symbol_names().any(|name| name == candidate.as_str())
        {
            return Ident::from_str_in(&candidate, ast);
        }
        candidate.truncate(prefix_len);
        let _ = write!(candidate, "{suffix}");
        suffix += 1;
    }
}

struct SymbolRenamer<'a, 's> {
    ast: &'s AstBuilder<'a>,
    scoping: &'s Scoping,
    renames: &'s FxHashMap<SymbolId, Ident<'a>>,
}

impl<'a> VisitJsMut<'a> for SymbolRenamer<'a, '_> {
    fn visit_binding_identifier(&mut self, it: &mut BindingIdentifier<'a>) {
        if let Some(symbol_id) = it.symbol_id.get()
            && let Some(&new_name) = self.renames.get(&symbol_id)
        {
            it.name = new_name;
        }
    }

    fn visit_binding_property(&mut self, it: &mut BindingProperty<'a>) {
        if it.shorthand
            && it
                .value
                .get_binding_identifier()
                .and_then(|id| id.symbol_id.get())
                .is_some_and(|sym_id| self.renames.contains_key(&sym_id))
        {
            it.shorthand = false;
        }
        walk_js_mut::walk_binding_property(self, it);
    }

    fn visit_object_property(&mut self, it: &mut ObjectProperty<'a>) {
        if it.shorthand
            && let Expression::Identifier(ident) = &it.value
            && let Some(ref_id) = ident.reference_id.get()
            && let Some(sym_id) = self.scoping.get_reference(ref_id).symbol_id()
            && self.renames.contains_key(&sym_id)
        {
            it.shorthand = false;
        }
        walk_js_mut::walk_object_property(self, it);
    }

    fn visit_assignment_target_property(&mut self, it: &mut AssignmentTargetProperty<'a>) {
        if let AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(prop) = it
            && let Some(ref_id) = prop.binding.reference_id.get()
            && let Some(sym_id) = self.scoping.get_reference(ref_id).symbol_id()
            && let Some(&new_name) = self.renames.get(&sym_id)
        {
            let old_name = prop.binding.name;
            let key_span = prop.binding.span;
            let span = prop.span;
            prop.binding.name = new_name;
            let binding_ident = prop.binding.take_in(self.ast);
            let target = AssignmentTarget::AssignmentTargetIdentifier(ArenaBox::new_in(
                binding_ident,
                self.ast,
            ));
            let binding = if let Some(mut init) = prop.init.take() {
                self.visit_expression(&mut init);
                AssignmentTargetMaybeDefault::new_assignment_target_with_default(
                    span, target, init, self.ast,
                )
            } else {
                AssignmentTargetMaybeDefault::from(target)
            };
            let key = PropertyKey::new_static_identifier(key_span, old_name, self.ast);
            *it = AssignmentTargetProperty::new_assignment_target_property_property(
                span, key, binding, self.ast,
            );
            return;
        }
        walk_js_mut::walk_assignment_target_property(self, it);
    }

    fn visit_identifier_reference(&mut self, it: &mut IdentifierReference<'a>) {
        if let Some(ref_id) = it.reference_id.get()
            && let Some(sym_id) = self.scoping.get_reference(ref_id).symbol_id()
            && let Some(&new_name) = self.renames.get(&sym_id)
        {
            it.name = new_name;
        }
    }
}
