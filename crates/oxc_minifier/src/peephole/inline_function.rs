use oxc_allocator::{ArenaBox, ArenaHashMap, ArenaVec, GetAllocator};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, VisitJsMut, walk_js, walk_js_mut};
use oxc_ecmascript::{BoundNames, IsSimpleParameterList};
use oxc_semantic::{NodeId, ScopeFlags, Scoping};
use oxc_span::SPAN;
use oxc_str::{ArenaIdentHashSet, Ident, IdentHashSet};
use oxc_syntax::{operator::UnaryOperator, scope::ScopeId, symbol::SymbolId};

use super::{PeepholeOptimizations, rename_bindings::BindingRenamer, splice_iife::ResultUse};
use crate::{TraverseCtx, symbol_value::SymbolValue};

const MAX_FUNCTION_DEPTH: usize = 4;

#[derive(Clone, Copy)]
enum CandidateKind {
    FunctionDeclaration,
    FunctionInitializer(u32),
    ArrowInitializer(u32),
    PrimitiveInitializer(u32),
}

struct Candidate {
    stmt_idx: usize,
    kind: CandidateKind,
    symbol_id: SymbolId,
    placed: bool,
}

struct PlacementScopes<'a> {
    blocks: bool,
    functions: ArenaVec<'a, ScopeId>,
}

impl<'a> PeepholeOptimizations {
    /// Inline single-use functions and stable primitive initializers at their sole read.
    pub(super) fn inline_single_use_declarations(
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
        Self::record_multi_use_functions(stmts, ctx);

        let empty = ArenaVec::new_in(ctx);
        let mut functions = std::mem::replace(&mut ctx.state.placement_function_scopes, empty);
        functions.clear();
        let (mut candidates, scopes) = Candidate::collect(stmts, functions, ctx);
        if candidates.is_empty() {
            ctx.state.placement_function_scopes = scopes.functions;
            return;
        }

        // Walk each statement while holding the others, so a candidate's declaration
        // is moved out of its slot (and the placeholder allocated) only once its sole
        // reference is placed. Unplaced declarations stay where they are. Placed slots
        // become EmptyStatement and are dropped by minimize_statements without
        // drop_statement.
        let mut remaining = candidates.len();
        let mut bindings =
            ctx.state.placement_bindings.take().unwrap_or_else(|| PlacementBindings {
                names: ArenaIdentHashSet::new_in(ctx.allocator()),
                stack: ArenaVec::new_in(ctx),
            });
        for stmt_idx in 0..stmts.len() {
            let (before, rest) = stmts.split_at_mut(stmt_idx);
            let Some((current, after)) = rest.split_first_mut() else { unreachable!() };
            let mut inliner = DeclarationInliner {
                scopes: &scopes,
                function_depth: 0,
                splice_only: false,
                can_place_initializer: match current {
                    Statement::ExpressionStatement(_)
                    | Statement::ReturnStatement(_)
                    | Statement::VariableDeclaration(_)
                    | Statement::ClassDeclaration(_) => true,
                    Statement::ExportDeclaration(export) => {
                        matches!(export.declaration, Declaration::ClassDeclaration(_))
                    }
                    Statement::ExportDefaultDeclaration(export) => {
                        matches!(
                            export.declaration,
                            ExportDefaultDeclarationKind::ClassDeclaration(_)
                        )
                    }
                    _ => false,
                },
                destination: ctx.current_scope_id(),
                bindings: &mut bindings,
                ctx,
                candidates: &mut candidates,
                remaining,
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
        ctx.state.placement_bindings = Some(bindings);
        ctx.state.placement_function_scopes = scopes.functions;
    }
}

impl Candidate {
    fn collect<'a>(
        stmts: &[Statement<'a>],
        functions: ArenaVec<'a, ScopeId>,
        ctx: &TraverseCtx<'a>,
    ) -> (ArenaVec<'a, Self>, PlacementScopes<'a>) {
        let decl_scope_id = ctx.current_scope_id();
        let mut candidates = ArenaVec::new_in(ctx);
        let scoping = ctx.scoping();
        let keep_function_names = ctx.options().keep_names.function;
        let manual_pure_functions = &ctx.options().treeshake.manual_pure_functions;
        let is_script = ctx.source_type().is_script();
        let root_scope_id = scoping.root_scope_id();

        let sole_use_scope = |symbol_id| {
            if let &[reference_id] = scoping.get_resolved_reference_ids(symbol_id)
                && let reference = scoping.get_reference(reference_id)
                && !reference.is_write()
                && !ctx.state.symbols.is_implicitly_observable(symbol_id)
                && scoping.symbol_redeclarations(symbol_id).is_empty()
            {
                Some(reference.scope_id())
            } else {
                None
            }
        };

        let mut any_sloppy = false;
        let mut scopes = PlacementScopes { blocks: false, functions };
        let allow_initializers = manual_pure_functions.is_empty()
            && (ctx.parent().is_function_body()
                || ctx.parent().is_program()
                || ctx.parent().is_static_block())
            && PeepholeOptimizations::can_remove_unused_declarators(ctx);

        for (stmt_idx, stmt) in stmts.iter().enumerate() {
            if allow_initializers
                && let Statement::VariableDeclaration(decl) = stmt
                && !decl.kind.is_using()
            {
                for (declarator_idx, declarator) in decl.declarations.iter().enumerate() {
                    if let Some(init) = &declarator.init
                        && (decl.kind.is_var()
                            || matches!(init, Expression::ArrowFunctionExpression(_)))
                        && let BindingPattern::BindingIdentifier(id) = &declarator.id
                        && let Ok(declarator_idx) = u32::try_from(declarator_idx)
                        && let Some(scope) = sole_use_scope(id.symbol_id())
                        && scoping.symbol_scope_id(id.symbol_id()) == decl_scope_id
                    {
                        let symbol_id = id.symbol_id();
                        let (kind, func) = if let Expression::ArrowFunctionExpression(arrow) = init
                            && !keep_function_names
                            && ctx.current_scope_flags().is_strict_mode()
                            && !arrow.r#async
                            && arrow.params.is_simple_parameter_list()
                            && !scoping.scope_flags(arrow.scope_id()).contains_direct_eval()
                            && arrow.body.as_function_body().is_none_or(|body| {
                                matches!(
                                    body.statements.as_slice(),
                                    [Statement::ReturnStatement(_)]
                                )
                            }) {
                            (CandidateKind::ArrowInitializer(declarator_idx), None)
                        } else if let Expression::FunctionExpression(func) = init
                            && scope != decl_scope_id
                            && !keep_function_names
                            && ctx.current_scope_flags().is_strict_mode()
                            && func.id.is_none()
                            && let Some(body) = &func.body
                            && matches!(body.statements.as_slice(), [Statement::ReturnStatement(_)])
                        {
                            (CandidateKind::FunctionInitializer(declarator_idx), Some(&**func))
                        } else if ctx
                            .state
                            .symbols
                            .value(symbol_id)
                            .and_then(SymbolValue::stable_primitive_type)
                            .is_some()
                        {
                            (CandidateKind::PrimitiveInitializer(declarator_idx), None)
                        } else {
                            continue;
                        };
                        if scopes.record_path(scope, decl_scope_id, func, scoping) {
                            candidates.push(Self { stmt_idx, kind, symbol_id, placed: false });
                        }
                    }
                }
                continue;
            }
            let Statement::FunctionDeclaration(f) = stmt else { continue };
            if !f.is_function_declaration() || f.body.is_none() {
                continue;
            }
            let Some(id) = &f.id else { continue };
            let symbol_id = id.symbol_id();

            let Some(scope) = sole_use_scope(symbol_id) else { continue };
            if ctx.state.symbols.function_is_dead(symbol_id) || ctx.state.is_no_inline(f.span) {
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

            if scope != decl_scope_id && !scopes.record_path(scope, decl_scope_id, Some(f), scoping)
            {
                continue;
            }
            any_sloppy |= is_sloppy;
            candidates.push(Candidate {
                stmt_idx,
                kind: CandidateKind::FunctionDeclaration,
                symbol_id,
                placed: false,
            });
        }

        if any_sloppy {
            let nested = collect_nested_annex_b_functions(stmts);
            if !nested.is_empty() {
                candidates.retain(|candidate| {
                    let scope = scoping.symbol_scope_id(candidate.symbol_id);
                    scoping.scope_flags(scope).is_strict_mode()
                        || !nested.contains(scoping.symbol_name(candidate.symbol_id))
                });
            }
        }

        if !candidates.is_empty() {
            // Sorted for `lookup_candidate`; placement uses `stmt_idx`, not this order.
            candidates.sort_unstable_by_key(|c| c.symbol_id);
            if scopes.functions.len() > 1 {
                scopes.functions.sort_unstable();
                scopes.functions.dedup();
            }
        }
        (candidates, scopes)
    }
}

/// A removed block can leave `Reference::scope_id` behind. Use it only to
/// pre-filter candidates; the placement walk checks the actual path.
impl PlacementScopes<'_> {
    fn contains_function(&self, scope: ScopeId) -> bool {
        if self.functions.len() <= 16 {
            self.functions.contains(&scope)
        } else {
            self.functions.binary_search(&scope).is_ok()
        }
    }

    fn record_path(
        &mut self,
        from: ScopeId,
        to: ScopeId,
        func: Option<&Function<'_>>,
        scoping: &Scoping,
    ) -> bool {
        let mut path = [from; MAX_FUNCTION_DEPTH];
        let mut depth = 0;
        let mut blocks = false;
        for scope_id in scoping.scope_ancestors(from) {
            if scope_id == to {
                if depth > 0 {
                    self.functions.extend_from_slice(&path[..depth]);
                }
                self.blocks |= blocks;
                return true;
            }
            let flags = scoping.scope_flags(scope_id);
            if func.is_some_and(|func| scope_id == func.scope_id())
                || flags.is_catch_clause()
                || flags.is_with()
            {
                return false;
            }
            if flags.is_function() {
                if depth == MAX_FUNCTION_DEPTH {
                    return false;
                }
                if depth == 0
                    && let Some(func) = func
                    && (!scoping.scope_flags(to).is_strict_mode() || !can_repeat_creation(func))
                {
                    return false;
                }
                path[depth] = scope_id;
                depth += 1;
            } else {
                blocks = true;
            }
        }
        false
    }
}

fn can_repeat_creation(func: &Function<'_>) -> bool {
    !func.r#async && !func.generator && func.params.is_simple_parameter_list()
}

fn without_labels<'a, 's>(mut stmt: &'s Statement<'a>) -> &'s Statement<'a> {
    while let Statement::LabeledStatement(label) = stmt {
        stmt = &label.body;
    }
    stmt
}

pub(super) fn collect_nested_annex_b_functions<'a>(stmts: &[Statement<'a>]) -> IdentHashSet<'a> {
    let mut nested = NestedAnnexB::default();
    for stmt in stmts {
        let stmt = without_labels(stmt);
        if !stmt.is_declaration() {
            nested.visit_statement(stmt);
        }
    }
    nested.names
}

#[derive(Default)]
struct NestedAnnexB<'a> {
    names: IdentHashSet<'a>,
}

impl<'a> VisitJs<'a> for NestedAnnexB<'a> {
    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        if let Statement::FunctionDeclaration(function) = stmt
            && !function.r#async
            && !function.generator
            && let Some(id) = &function.id
        {
            self.names.insert(id.name);
        } else if !stmt.is_declaration() {
            walk_js::walk_statement(self, stmt);
        }
    }

    fn visit_expression(&mut self, _: &Expression<'a>) {}
}

pub struct PlacementBindings<'a> {
    names: ArenaIdentHashSet<'a>,
    stack: ArenaVec<'a, Ident<'a>>,
}

impl<'a> PlacementBindings<'a> {
    fn add(&mut self, id: &BindingIdentifier<'a>) {
        if self.names.insert(id.name) {
            self.stack.push(id.name);
        }
    }

    fn enter(&mut self, stmts: &[Statement<'a>]) -> usize {
        let start = self.stack.len();
        for stmt in stmts {
            let Some(decl) = without_labels(stmt).as_declaration() else { continue };
            if matches!(decl, Declaration::VariableDeclaration(var) if var.kind.is_var()) {
                continue;
            }
            decl.bound_names(&mut |id| self.add(id));
        }
        start
    }

    fn leave(&mut self, start: usize) {
        if start == 0 {
            self.names.clear();
        } else {
            for name in &self.stack[start..] {
                self.names.remove(name);
            }
        }
        self.stack.truncate(start);
    }
}

struct HoistedVars<'s, 'a>(&'s mut PlacementBindings<'a>);

impl<'a> VisitJs<'a> for HoistedVars<'_, 'a> {
    fn visit_variable_declaration(&mut self, decl: &VariableDeclaration<'a>) {
        if decl.kind.is_var() {
            decl.bound_names(&mut |id| self.0.add(id));
        }
    }

    fn visit_expression(&mut self, _it: &Expression<'a>) {}

    fn visit_function(&mut self, _it: &Function<'a>, _flags: ScopeFlags) {}

    fn visit_class(&mut self, _it: &Class<'a>) {}
}

struct PlacementCheck<'a, 's> {
    names: &'s ArenaIdentHashSet<'a>,
    scoping: &'s Scoping,
    function_scope: Option<ScopeId>,
    conflict: Option<Ident<'a>>,
    nested: bool,
    check_lexical_bindings: bool,
    rejected: bool,
}

impl<'a, 's> PlacementCheck<'a, 's> {
    fn check(
        func: &Function<'a>,
        names: &'s ArenaIdentHashSet<'a>,
        scoping: &'s Scoping,
        nested: bool,
    ) -> Option<Self> {
        if nested && !can_repeat_creation(func) {
            return None;
        }
        let mut check = Self {
            names,
            scoping,
            function_scope: Some(func.scope_id()),
            conflict: None,
            nested,
            check_lexical_bindings: false,
            rejected: false,
        };
        if !names.is_empty() {
            check.visit_function(func, ScopeFlags::Function);
        }
        (!check.rejected).then_some(check)
    }
}

impl<'a> VisitJs<'a> for PlacementCheck<'a, '_> {
    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        if !self.rejected {
            walk_js::walk_statement(self, stmt);
        }
    }

    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if self.check_lexical_bindings
            && matches!(
                expr,
                Expression::ThisExpression(_) | Expression::Super(_) | Expression::NewTarget(_)
            )
        {
            self.rejected = true;
        } else if !self.rejected {
            walk_js::walk_expression(self, expr);
        }
    }

    fn visit_numeric_literal(&mut self, literal: &NumericLiteral<'a>) {
        if literal.value.is_nan() && self.names.contains("NaN") {
            self.rejected = true;
        }
    }

    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        if self.check_lexical_bindings && ident.name == "arguments" {
            self.rejected = true;
            return;
        }
        if self.rejected || !self.names.contains(&ident.name) {
            return;
        }
        if let Some(function_scope) = self.function_scope
            && let Some(symbol_id) = self.scoping.get_reference(ident.reference_id()).symbol_id()
        {
            let scope = self.scoping.symbol_scope_id(symbol_id);
            if scope == function_scope || self.scoping.scope_is_descendant_of(scope, function_scope)
            {
                return;
            }
            if self.nested && self.conflict.is_none_or(|name| name == ident.name) {
                self.conflict = Some(ident.name);
                return;
            }
        }
        self.rejected = true;
    }
}

struct RecreatePrimitiveReads<'a, 's>(&'s mut TraverseCtx<'a>);

impl<'a> VisitJsMut<'a> for RecreatePrimitiveReads<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        let symbol_id = self.0.scoping().get_reference(ident.reference_id()).symbol_id().unwrap();
        self.0.replace_identifier(ident, ident.name, symbol_id);
    }
}

struct DeclarationInliner<'a, 's> {
    scopes: &'s PlacementScopes<'a>,
    function_depth: usize,
    can_place_initializer: bool,
    /// Only place functions where `splice_iife.rs` can replace the call with their statements.
    /// Creating a function in a loop would be slow.
    splice_only: bool,
    destination: ScopeId,
    bindings: &'s mut PlacementBindings<'a>,
    ctx: &'s mut TraverseCtx<'a>,
    candidates: &'s mut [Candidate],
    remaining: usize,
    /// Index of the statement being walked.
    stmt_idx: usize,
    /// Statements before and after `stmt_idx`, where candidate declarations live.
    before: &'s mut [Statement<'a>],
    after: &'s mut [Statement<'a>],
}

struct CallResultBinding<'a, 's> {
    id: &'s mut BindingIdentifier<'a>,
    body_start: usize,
    renames: &'s mut ArenaHashMap<'a, SymbolId, Ident<'a>>,
}

impl<'a> CallResultBinding<'a, '_> {
    fn resolve_conflict(
        self,
        name: Ident<'a>,
        destination: ScopeId,
        bindings: &mut PlacementBindings<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<()> {
        let symbol_id = self.id.symbol_id();
        let scoping = ctx.scoping();
        if self.id.name != name
            || !bindings.stack[self.body_start..].contains(&name)
            || ctx.options().keep_names.any()
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
            || scoping.get_binding(destination, name) != Some(symbol_id)
            || !scoping.symbol_redeclarations(symbol_id).is_empty()
            || scoping
                .get_resolved_references(symbol_id)
                .any(|reference| reference.flags().is_write_only())
        {
            return None;
        }
        self.id.name = ctx.rename_local_binding(symbol_id);
        self.renames.insert(symbol_id, self.id.name);
        bindings.names.remove(&name);
        Some(())
    }
}

impl<'a> DeclarationInliner<'a, '_> {
    /// Take a `var` initializer or replace a function declaration with an `EmptyStatement`.
    fn try_take_function(
        &mut self,
        index: usize,
        result: Option<CallResultBinding<'a, '_>>,
    ) -> Option<ArenaBox<'a, Function<'a>>> {
        let candidate = &self.candidates[index];
        let candidate_stmt_idx = candidate.stmt_idx;
        if let CandidateKind::FunctionInitializer(declarator_idx) = candidate.kind {
            if self.function_depth == 0 || !self.can_place_initializer {
                return None;
            }
            let Statement::VariableDeclaration(decl) = self.before.get_mut(candidate_stmt_idx)?
            else {
                return None;
            };
            let init = &mut decl.declarations[declarator_idx as usize].init;
            let Some(Expression::FunctionExpression(func)) = init else { return None };
            if PlacementCheck::check(func, &self.bindings.names, self.ctx.scoping(), true)?
                .conflict
                .is_some()
            {
                return None;
            }
            self.ctx.reparent_scope(func.scope_id(), self.destination);
            let Some(Expression::FunctionExpression(func)) = init.take() else { unreachable!() };
            return Some(func);
        }
        if candidate_stmt_idx == self.stmt_idx {
            return None;
        }
        let slot = if candidate_stmt_idx < self.stmt_idx {
            &mut self.before[candidate_stmt_idx]
        } else {
            &mut self.after[candidate_stmt_idx - self.stmt_idx - 1]
        };
        if self.destination != self.ctx.current_scope_id() {
            let Statement::FunctionDeclaration(func) = slot else { unreachable!() };
            if let Some(name) = PlacementCheck::check(
                func,
                &self.bindings.names,
                self.ctx.scoping(),
                self.function_depth != 0,
            )?
            .conflict
            {
                result?.resolve_conflict(name, self.destination, self.bindings, self.ctx)?;
            }
            self.ctx.reparent_scope(func.scope_id(), self.destination);
        }
        let empty = Statement::new_empty_statement(SPAN, self.ctx);
        let Statement::FunctionDeclaration(func) = std::mem::replace(slot, empty) else {
            unreachable!();
        };
        Some(func)
    }

    /// Place functions at the calls in `expr` that `splice_iifes` replaces.
    fn place_spliceable_calls(&mut self, expr: &mut Expression<'a>, result: ResultUse<'a>) {
        let is_discarded = matches!(result, ResultUse::Discarded);
        match expr {
            Expression::CallExpression(call) if !call.optional => {
                let call = &mut **call;
                if let Some(index) = self.lookup_candidate(&call.callee)
                    && self.declared_function(index).is_some_and(|func| {
                        can_repeat_creation(func)
                            && func.body.as_ref().is_some_and(|body| {
                                PeepholeOptimizations::can_splice_call(
                                    func.scope_id(),
                                    &func.params,
                                    body,
                                    &call.arguments,
                                    result,
                                    self.ctx,
                                )
                            })
                    })
                {
                    self.try_place_expression(&mut call.callee, index, Some(&mut call.pure), None);
                }
            }
            Expression::SequenceExpression(sequence) => {
                if let Some((last, rest)) = sequence.expressions.split_last_mut() {
                    for expr in rest {
                        self.place_spliceable_calls(expr, ResultUse::Discarded);
                    }
                    self.place_spliceable_calls(last, result);
                }
            }
            Expression::LogicalExpression(logical)
                if is_discarded && !logical.operator.is_coalesce() =>
            {
                self.place_spliceable_calls(&mut logical.right, result);
            }
            Expression::ConditionalExpression(conditional) => {
                self.place_spliceable_calls(&mut conditional.consequent, result);
                self.place_spliceable_calls(&mut conditional.alternate, result);
            }
            Expression::AssignmentExpression(assignment) if is_discarded => {
                if let Some(result) = PeepholeOptimizations::assigned_result(assignment, self.ctx) {
                    self.place_spliceable_calls(&mut assignment.right, result);
                }
            }
            _ => {}
        }
    }

    fn declared_function(&self, index: usize) -> Option<&Function<'a>> {
        let candidate = &self.candidates[index];
        let stmt = match candidate.stmt_idx.checked_sub(self.stmt_idx) {
            None => self.before.get(candidate.stmt_idx)?,
            Some(0) => return None,
            Some(offset) => self.after.get(offset - 1)?,
        };
        match stmt {
            Statement::FunctionDeclaration(function) => Some(function),
            _ => None,
        }
    }

    fn visit_for_each(
        &mut self,
        scope_id: Option<ScopeId>,
        left: &ForStatementLeft<'a>,
        body: &mut Statement<'a>,
    ) {
        let head = match left {
            ForStatementLeft::VariableDeclaration(head) => Some(&**head),
            _ => None,
        };
        self.visit_loop(scope_id, head, body);
    }

    fn visit_loop(
        &mut self,
        scope_id: Option<ScopeId>,
        head: Option<&VariableDeclaration<'a>>,
        body: &mut Statement<'a>,
    ) {
        self.visit_splice_only(|visitor| {
            let destination = scope_id.unwrap_or(visitor.destination);
            let previous = std::mem::replace(&mut visitor.destination, destination);
            let start = visitor.bindings.stack.len();
            if let Some(head) = head {
                head.bound_names(&mut |id| visitor.bindings.add(id));
            }
            visitor.visit_statement(body);
            visitor.bindings.leave(start);
            visitor.destination = previous;
        });
    }

    fn visit_splice_only(&mut self, visit: impl FnOnce(&mut Self)) {
        if self.remaining == 0 || !self.scopes.blocks {
            return;
        }
        let was_splice_only = std::mem::replace(&mut self.splice_only, true);
        visit(self);
        self.splice_only = was_splice_only;
    }

    fn lookup_candidate(&self, expr: &Expression<'a>) -> Option<usize> {
        let Expression::Identifier(ident) = expr else { return None };
        let reference_id = ident.reference_id.get()?;
        let symbol_id = self.ctx.scoping().get_reference(reference_id).symbol_id()?;
        let index = self.candidates.binary_search_by_key(&symbol_id, |c| c.symbol_id).ok()?;
        (!self.candidates[index].placed).then_some(index)
    }

    fn try_place_expression(
        &mut self,
        expr: &mut Expression<'a>,
        index: usize,
        pure: Option<&mut bool>,
        result: Option<CallResultBinding<'a, '_>>,
    ) -> bool {
        let candidate = &mut self.candidates[index];
        if let CandidateKind::PrimitiveInitializer(declarator_idx)
        | CandidateKind::ArrowInitializer(declarator_idx) = candidate.kind
        {
            let Some(Statement::VariableDeclaration(decl)) =
                self.before.get_mut(candidate.stmt_idx)
            else {
                return false;
            };
            let is_var = decl.kind.is_var();
            let slot = &mut decl.declarations[declarator_idx as usize].init;
            let Some(init) = slot else { return false };
            let original_scope = self.ctx.current_scope_id();
            let mut check = PlacementCheck {
                names: &self.bindings.names,
                scoping: self.ctx.scoping(),
                function_scope: None,
                conflict: None,
                nested: false,
                check_lexical_bindings: false,
                rejected: false,
            };
            if let Expression::ArrowFunctionExpression(arrow) = init {
                let Some(pure) = pure else { return false };
                if is_var && !self.can_place_initializer {
                    return false;
                }
                if self.destination != original_scope {
                    check.function_scope = Some(arrow.scope_id());
                    check.check_lexical_bindings = self.function_depth != 0;
                    check.visit_arrow_function_expression(arrow);
                    if check.rejected {
                        return false;
                    }
                    self.ctx.reparent_scope(arrow.scope_id(), self.destination);
                }
                *pure |= std::mem::take(&mut arrow.pure);
            } else if self.destination != original_scope {
                if !self.bindings.names.is_empty() {
                    check.visit_expression(init);
                    if check.rejected {
                        return false;
                    }
                }
                self.ctx.set_current_scope_id(self.destination);
                RecreatePrimitiveReads(self.ctx).visit_expression(init);
                self.ctx.set_current_scope_id(original_scope);
            }
            self.ctx.replace_expression(expr, slot.take().unwrap());
            self.ctx.revisit_function_around(self.destination);
            candidate.placed = true;
            self.remaining -= 1;
            return true;
        }
        let Some(mut func) = self.try_take_function(index, result) else { return false };
        let candidate = &mut self.candidates[index];
        candidate.placed = true;
        if let Some(pure) = pure {
            *pure |= std::mem::take(&mut func.pure);
        }

        if func.is_function_declaration() {
            if let Some(liveness) = self.ctx.state.symbols.liveness_mut() {
                liveness.unregister_function_declaration(func.scope_id(), candidate.symbol_id);
            }
            func.r#type = FunctionType::FunctionExpression;
            if !self.ctx.options().keep_names.function {
                func.id = None;
            }
        }
        // When `keep_names.function` is enabled, the retained name keeps its original
        // outer `SymbolId` with no live uses; mangling rebuilds the function-expression
        // binding from the transformed AST.
        self.remaining -= 1;
        if candidate.stmt_idx > self.stmt_idx {
            self.visit_function(&mut func, ScopeFlags::Function);
        }
        // The next pass inlines the call, or propagates the arguments into the function.
        self.ctx.state.revisit.postpone_reuse(func.scope_id());
        self.ctx.revisit_function_around(self.destination);
        if !func.params.items.is_empty() {
            self.ctx.state.revisit.revisit(func.scope_id());
        }
        self.ctx.replace_callee(expr, Expression::FunctionExpression(func));
        true
    }

    fn visit_nested_scope(
        &mut self,
        scope: Option<ScopeId>,
        id: Option<&BindingIdentifier<'a>>,
        params: Option<&FormalParameters<'a>>,
        visit_body: impl FnOnce(&mut Self),
    ) {
        let Some(scope) = scope else { return };
        if self.remaining == 0
            || self.function_depth == MAX_FUNCTION_DEPTH
            || (params.is_some() && !self.scopes.contains_function(scope))
        {
            return;
        }
        let previous = std::mem::replace(&mut self.destination, scope);
        self.function_depth += 1;
        let start = self.bindings.stack.len();
        if let Some(id) = id {
            self.bindings.add(id);
        }
        if let Some(params) = params {
            params.bound_names(&mut |id| self.bindings.add(id));
        }
        visit_body(self);
        self.bindings.leave(start);
        self.function_depth -= 1;
        self.destination = previous;
    }

    fn visit_callee(
        &mut self,
        callee: &mut Expression<'a>,
        pure: Option<&mut bool>,
        direct_call: bool,
    ) {
        if self.remaining == 0 {
            return;
        }
        match callee {
            Expression::Identifier(_) => {
                if (self.function_depth == 0 || direct_call)
                    && let Some(index) = self.lookup_candidate(callee)
                {
                    self.try_place_expression(callee, index, pure, None);
                }
            }
            Expression::ConditionalExpression(cond) if direct_call => {
                self.visit_expression(&mut cond.test);
                self.visit_callee(&mut cond.consequent, None, true);
                self.visit_callee(&mut cond.alternate, None, true);
            }
            _ => self.visit_expression(callee),
        }
    }
}

impl<'a> VisitJsMut<'a> for DeclarationInliner<'a, '_> {
    fn visit_statement(&mut self, it: &mut Statement<'a>) {
        if self.remaining == 0 {
            return;
        }
        if self.splice_only {
            match it {
                Statement::ExpressionStatement(stmt) => {
                    self.place_spliceable_calls(&mut stmt.expression, ResultUse::Discarded);
                    return;
                }
                Statement::ReturnStatement(stmt) => {
                    if let Some(argument) = &mut stmt.argument {
                        self.place_spliceable_calls(argument, ResultUse::Returned);
                    }
                    return;
                }
                _ => {}
            }
        }
        if self.function_depth != 0
            && let Statement::ExpressionStatement(stmt) = it
            && let Expression::CallExpression(call) = &mut stmt.expression
            && matches!(call.callee, Expression::Identifier(_))
        {
            self.visit_call_expression(call);
            if let Expression::FunctionExpression(func) = &call.callee
                && func.params.items.len() > 1
                && func.params.items.iter().any(|param| {
                    matches!(&param.pattern, BindingPattern::BindingIdentifier(id)
                        if self.ctx.scoping().get_resolved_reference_ids(id.symbol_id()).len() > 1)
                })
                && let Some(block) = PeepholeOptimizations::take_iife_block(
                    call,
                    ResultUse::Discarded,
                    self.destination,
                    self.ctx,
                )
            {
                self.ctx.replace_statement(it, block);
                self.ctx.revisit_function_around(self.destination);
            }
            return;
        }
        walk_js_mut::walk_statement(self, it);
    }

    fn visit_expression(&mut self, it: &mut Expression<'a>) {
        if self.remaining == 0 || self.splice_only {
            return;
        }
        if let Some(index) = self.lookup_candidate(it)
            && (self.function_depth == 0
                || matches!(self.candidates[index].kind, CandidateKind::PrimitiveInitializer(_)))
        {
            self.try_place_expression(it, index, None, None);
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
            if self.function_depth != 0 || it.key.is_specific_id("__proto__") {
                return;
            }
            if let Some(index) = self.lookup_candidate(&it.value)
                && self.try_place_expression(&mut it.value, index, None, None)
            {
                it.shorthand = false;
            }
            return;
        }
        walk_js_mut::walk_object_property(self, it);
    }

    fn visit_call_expression(&mut self, it: &mut CallExpression<'a>) {
        if self.remaining == 0 {
            return;
        }
        // Only protect the direct callee. Nested expressions and arguments can still inline.
        if !self.ctx.state.is_no_inline(it.span) || !matches!(it.callee, Expression::Identifier(_))
        {
            self.visit_callee(&mut it.callee, Some(&mut it.pure), !it.optional);
        }
        self.visit_arguments(&mut it.arguments);
    }

    fn visit_new_expression(&mut self, it: &mut NewExpression<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.visit_callee(&mut it.callee, Some(&mut it.pure), false);
        self.visit_arguments(&mut it.arguments);
    }

    fn visit_block_statement(&mut self, it: &mut BlockStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        let Some(scope_id) = it.scope_id.get() else { return };
        if !self.scopes.blocks
            && self.function_depth == 0
            && self.ctx.scoping().get_node_id(scope_id) != NodeId::DUMMY
        {
            return;
        }
        let previous = std::mem::replace(&mut self.destination, scope_id);
        let start = self.bindings.enter(&it.body);
        self.visit_statements(&mut it.body);
        self.bindings.leave(start);
        self.destination = previous;
    }

    fn visit_function(&mut self, it: &mut Function<'a>, _flags: ScopeFlags) {
        let id = if it.is_expression() { it.id.as_ref() } else { None };
        let Some(body) = &mut it.body else { return };
        self.visit_nested_scope(it.scope_id.get(), id, Some(&it.params), |visitor| {
            visitor.visit_function_body(body);
        });
    }

    fn visit_arrow_function_expression(&mut self, it: &mut ArrowFunctionExpression<'a>) {
        self.visit_nested_scope(it.scope_id.get(), None, Some(&it.params), |visitor| {
            visitor.visit_arrow_function_body(&mut it.body);
        });
    }

    fn visit_function_body(&mut self, it: &mut FunctionBody<'a>) {
        let body_start = self.bindings.enter(&it.statements);
        HoistedVars(self.bindings).visit_statements(&it.statements);
        let mut renames = ArenaHashMap::new_in(self.ctx.allocator());
        for stmt in &mut it.statements {
            if self.remaining == 0 {
                break;
            }
            let Statement::VariableDeclaration(decl) = stmt else {
                self.visit_statement(stmt);
                continue;
            };
            for declarator in &mut decl.declarations {
                if let BindingPattern::BindingIdentifier(id) = &mut declarator.id
                    && let Some(Expression::CallExpression(call)) = &mut declarator.init
                    && !call.optional
                    && let Some(index) = self.lookup_candidate(&call.callee)
                {
                    let name = id.name;
                    let result = CallResultBinding { id, body_start, renames: &mut renames };
                    let call = &mut **call;
                    self.try_place_expression(
                        &mut call.callee,
                        index,
                        Some(&mut call.pure),
                        Some(result),
                    );
                    self.visit_arguments(&mut call.arguments);
                    if id.name != name
                        && !call.pure
                        && call.arguments.is_empty()
                        && let Some(init) = &mut declarator.init
                    {
                        PeepholeOptimizations::substitute_iife_call(init, self.ctx);
                    }
                } else {
                    self.visit_variable_declarator(declarator);
                }
            }
        }
        if !renames.is_empty() {
            BindingRenamer { names: &renames, ctx: self.ctx }.visit_function_body(it);
        }
    }

    fn visit_class(&mut self, it: &mut Class<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.visit_decorators(&mut it.decorators);
        if self.remaining == 0
            || !self.scopes.blocks
            || !self.ctx.current_scope_flags().is_strict_mode()
            || (!self.ctx.state.private_member_usage.is_at_root()
                && PeepholeOptimizations::declared_private_member_names(&it.body).next().is_some())
        {
            return;
        }
        self.visit_nested_scope(it.scope_id.get(), it.id.as_ref(), None, |visitor| {
            visitor.visit_class_body(&mut it.body);
        });
    }

    fn visit_static_block(&mut self, it: &mut StaticBlock<'a>) {
        self.visit_nested_scope(it.scope_id.get(), None, None, |visitor| {
            visitor.bindings.enter(&it.body);
            HoistedVars(visitor.bindings).visit_statements(&it.body);
            visitor.visit_statements(&mut it.body);
        });
    }

    fn visit_switch_statement(&mut self, it: &mut SwitchStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.visit_expression(&mut it.discriminant);
        self.visit_splice_only(|visitor| {
            let previous = std::mem::replace(&mut visitor.destination, it.scope_id());
            let start = visitor.bindings.stack.len();
            for case in &it.cases {
                visitor.bindings.enter(&case.consequent);
            }
            for case in &mut it.cases {
                visitor.visit_statements(&mut case.consequent);
            }
            visitor.bindings.leave(start);
            visitor.destination = previous;
        });
    }

    fn visit_try_statement(&mut self, it: &mut TryStatement<'a>) {
        self.visit_splice_only(|visitor| {
            visitor.visit_block_statement(&mut it.block);
            if let Some(finalizer) = &mut it.finalizer {
                visitor.visit_block_statement(finalizer);
            }
        });
    }

    fn visit_with_statement(&mut self, it: &mut WithStatement<'a>) {
        if self.remaining == 0 {
            return;
        }
        self.visit_expression(&mut it.object);
    }

    fn visit_for_statement(&mut self, it: &mut ForStatement<'a>) {
        let head = it.init.as_ref().and_then(|init| match init {
            ForStatementInit::VariableDeclaration(head) => Some(&**head),
            _ => None,
        });
        self.visit_loop(it.scope_id.get(), head, &mut it.body);
    }

    fn visit_for_in_statement(&mut self, it: &mut ForInStatement<'a>) {
        self.visit_for_each(it.scope_id.get(), &it.left, &mut it.body);
    }

    fn visit_for_of_statement(&mut self, it: &mut ForOfStatement<'a>) {
        self.visit_for_each(it.scope_id.get(), &it.left, &mut it.body);
    }

    fn visit_while_statement(&mut self, it: &mut WhileStatement<'a>) {
        self.visit_loop(None, None, &mut it.body);
    }

    fn visit_do_while_statement(&mut self, it: &mut DoWhileStatement<'a>) {
        self.visit_loop(None, None, &mut it.body);
    }
}
