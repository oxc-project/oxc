//! Inlines small functions that are called from several places.
//!
//! ```js
//! // before
//! function mergeLanes(a, b) { return a | b }
//! function update(fiber, root, lane) {
//!   fiber.lanes = mergeLanes(fiber.lanes, lane);
//!   root.pendingLanes = mergeLanes(root.pendingLanes, lane);
//! }
//! // after
//! function update(fiber, root, lane) {
//!   fiber.lanes |= lane;
//!   root.pendingLanes |= lane;
//! }
//! ```
//!
//! A function is inlined only if it can be removed afterwards, so every reference to it must be a
//! call that can be replaced, and the replaced calls together must be no longer than the function
//! and the original calls.
//!
//! This runs between the peephole traversal and the pass flush, not inside the traversal, because
//! the body and every call must hold still while the decision is made. `Scoping` still lists the
//! references that the traversal dropped, so the usage table decides whether all were found.

use std::ops::Range;

use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, VisitJsMut, walk_js, walk_js_mut};
use oxc_ecmascript::IsSimpleParameterList;
use oxc_span::{GetSpan, SPAN};
use oxc_str::Ident;
use oxc_syntax::{
    reference::{Reference, ReferenceId},
    scope::{ScopeFlags, ScopeId},
    symbol::SymbolId,
};

use crate::{TraverseCtx, function_filter::FunctionFilter};

use super::{
    PeepholeOptimizations,
    inline_call::{CallArgument, CallArgumentCheck},
    rename_bindings::BindingRenamer,
};

/// The single expression that a function evaluates.
#[derive(Clone, Copy)]
struct InlineBody<'a, 'b> {
    params: &'b FormalParameters<'a>,
    expression: &'b Expression<'a>,
    returns_value: bool,
    is_arrow: bool,
}

impl<'a, 'b> InlineBody<'a, 'b> {
    fn of_statement(
        params: &'b FormalParameters<'a>,
        body: &'b FunctionBody<'a>,
    ) -> Option<InlineBody<'a, 'b>> {
        if !body.directives.is_empty() || !params.is_simple_parameter_list() {
            return None;
        }
        let (expression, returns_value) = match body.statements.as_slice() {
            [Statement::ReturnStatement(ret)] => (ret.argument.as_ref()?, true),
            [Statement::ExpressionStatement(stmt)] => (&stmt.expression, false),
            _ => return None,
        };
        Some(Self { params, expression, returns_value, is_arrow: false })
    }

    fn of_function(function: &'b Function<'a>) -> Option<Self> {
        if function.r#async || function.generator {
            return None;
        }
        Self::of_statement(&function.params, function.body.as_ref()?)
    }

    fn of_declarator(declarator: &'b VariableDeclarator<'a>) -> Option<Self> {
        match declarator.init.as_ref()? {
            Expression::FunctionExpression(function) if function.id.is_none() => {
                Self::of_function(function)
            }
            Expression::ArrowFunctionExpression(arrow) if !arrow.r#async => match &arrow.body {
                ArrowFunctionBody::FunctionBody(body) => Self::of_statement(&arrow.params, body)
                    .map(|body| Self { is_arrow: true, ..body }),
                body => arrow.params.is_simple_parameter_list().then(|| Self {
                    params: &arrow.params,
                    expression: body.to_expression(),
                    returns_value: true,
                    is_arrow: true,
                }),
            },
            _ => None,
        }
    }

    /// The size of the declaration without the expression.
    fn declaration_overhead(self) -> usize {
        let commas = self.params.items.len().saturating_sub(1);
        let (function, ret) =
            if self.is_arrow { (",n=()=>", "") } else { ("function n(){}", "return ") };
        function.len()
            + self.params.items.len()
            + commas
            + if self.returns_value { ret.len() } else { 0 }
    }

    /// Whether replacing `calls` calls could make the output smaller, if each argument is read
    /// once. An argument has the same size before and after, so the calls don't need to be known.
    /// Stops measuring when the expression is too long, so that a long body with many callers
    /// doesn't make this slow.
    fn may_shrink(self, calls: usize, ctx: &TraverseCtx<'a>) -> bool {
        let params = self.params.items.len();
        // `n(,)` and one byte for each parameter that is read.
        let removed = "n()".len() + params.saturating_sub(1) + params;
        let limit = (self.declaration_overhead() + calls * removed) / (calls - 1);
        ExpressionSize::measure(self.expression, limit, ctx) <= limit
    }

    /// Visit the functions declared directly by `stmt` that have such a body.
    fn for_each(stmt: &'b Statement<'a>, mut visit: impl FnMut(SymbolId, Self)) {
        match stmt {
            Statement::FunctionDeclaration(function) => {
                if let Some(id) = &function.id
                    && let Some(body) = Self::of_function(function)
                {
                    visit(id.symbol_id(), body);
                }
            }
            // Calling a function in a `var` before it is initialized throws a `TypeError`.
            // For `let` and `const` that is a TDZ violation, which is assumed not to happen.
            Statement::VariableDeclaration(declaration)
                if matches!(
                    declaration.kind,
                    VariableDeclarationKind::Let | VariableDeclarationKind::Const
                ) =>
            {
                for declarator in &declaration.declarations {
                    if let BindingPattern::BindingIdentifier(id) = &declarator.id
                        && let Some(body) = Self::of_declarator(declarator)
                    {
                        visit(id.symbol_id(), body);
                    }
                }
            }
            _ => {}
        }
    }
}

impl<'a> PeepholeOptimizations {
    /// Record the functions in `stmts` for [`inline_multi_use_functions`] to look at.
    pub(super) fn record_multi_use_functions(stmts: &[Statement<'a>], ctx: &mut TraverseCtx<'a>) {
        // Sloppy functions can be reached through `arguments`, `caller`, Annex B bindings and
        // `with`, and behave differently in a strict caller.
        if !ctx.current_scope_flags().is_strict_mode()
            || !Self::can_remove_unused_declarators(ctx)
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
        {
            return;
        }
        for stmt in stmts {
            if let Statement::FunctionDeclaration(function) = stmt
                && ctx.state.is_no_inline(function.span)
            {
                continue;
            }
            InlineBody::for_each(stmt, |symbol_id, body| {
                let usage = ctx.state.symbols.usage(symbol_id);
                if usage.has_multiple_reads()
                    && !usage.has_writes()
                    && !ctx.state.symbols.is_implicitly_observable(symbol_id)
                    && !ctx.state.symbols.function_is_dead(symbol_id)
                    && ctx.scoping().symbol_redeclarations(symbol_id).is_empty()
                    && body.may_shrink(usage.live_references(), ctx)
                {
                    ctx.state.multi_use_functions.push(symbol_id);
                }
            });
        }
    }
}

/// Inline the functions recorded by the last peephole traversal where that makes the output
/// smaller. The emptied declarations are removed by the next pass.
/// Returns whether it inlined any.
pub fn inline_multi_use_functions<'a>(
    program: &mut Program<'a>,
    ctx: &mut TraverseCtx<'a>,
) -> bool {
    if ctx.state.multi_use_functions.is_empty() {
        return false;
    }
    let empty = ArenaVec::new_in(ctx);
    let mut symbols = std::mem::replace(&mut ctx.state.multi_use_functions, empty);
    // A function is recorded again each time that the traversal visits it.
    symbols.sort_unstable();
    symbols.dedup();
    // Each round inlines functions into the ones that call them, which can then be inlined too.
    let mut inlined = false;
    let mut deferred = symbols.to_vec();
    while !deferred.is_empty() {
        let round = inline_round(&deferred, program, ctx);
        if !round.inlined {
            break;
        }
        inlined = true;
        deferred = round.deferred;
    }
    symbols.clear();
    ctx.state.multi_use_functions = symbols;
    inlined
}

struct InlineRound {
    inlined: bool,
    /// The functions that another round could inline, in order.
    deferred: Vec<SymbolId>,
}

fn inline_round<'a>(
    symbols: &[SymbolId],
    program: &mut Program<'a>,
    ctx: &mut TraverseCtx<'a>,
) -> InlineRound {
    let scoping = ctx.scoping();
    let calls = symbols.iter().flat_map(|&symbol_id| {
        let calls = scoping.get_resolved_references(symbol_id).map(Reference::scope_id);
        calls.chain([scoping.symbol_scope_id(symbol_id)])
    });
    let filter = FunctionFilter::new(calls, scoping, ctx.allocator());
    let mut finder = CallFinder {
        filter: &filter,
        functions: symbols.iter().map(|_| None).collect(),
        symbols,
        calls: FunctionCalls::default(),
        scopes: vec![],
        position: Position::Value,
        in_field_initializer: false,
        ctx,
    };
    finder.visit_program(program);
    let CallFinder { functions, calls, .. } = finder;
    let InlinePlan { calls, shadowing, deferred } = plan_calls(symbols, &functions, calls, ctx);
    if calls.is_empty() {
        return InlineRound { inlined: false, deferred };
    }
    let mut names = FxHashMap::default();
    for symbol_id in shadowing {
        names.entry(symbol_id).or_insert_with(|| ctx.rename_local_binding(symbol_id));
    }
    if !names.is_empty() {
        let scoping = ctx.scoping();
        let scopes = names.keys().flat_map(|&symbol_id| {
            let references = scoping.get_resolved_references(symbol_id).map(Reference::scope_id);
            references.chain([scoping.symbol_scope_id(symbol_id)])
        });
        let filter = FunctionFilter::new(scopes, scoping, ctx.allocator());
        BindingRenamer { names: &names, filter: Some(&filter), ctx }.visit_program(program);
    }
    let scope_id = ctx.current_scope_id();
    let scopes = calls.values().map(|call| call.scope_id);
    let filter = FunctionFilter::new(scopes, ctx.scoping(), ctx.allocator());
    CallInliner { functions: &functions, calls, filter: &filter, ctx }.visit_program(program);
    ctx.set_current_scope_id(scope_id);
    InlineRound { inlined: true, deferred }
}

/// A function whose body may replace its calls.
struct MultiUseFunction<'a> {
    params: ArenaVec<'a, SymbolId>,
    /// Copied from the declaration together with its reference IDs. Never part of the program:
    /// each inlined call gets a clone with references of its own.
    expression: Expression<'a>,
    returns_value: bool,
    /// The identifiers in `expression` that are not parameters, in visiting order.
    names: ArenaVec<'a, (Ident<'a>, Option<SymbolId>)>,
    /// The references in `expression`, in visiting order.
    references: ArenaVec<'a, ReferenceId>,
    expression_size: usize,
    declaration_overhead: usize,
}

impl<'a> MultiUseFunction<'a> {
    fn new(symbol_id: SymbolId, body: InlineBody<'a, '_>, ctx: &TraverseCtx<'a>) -> Option<Self> {
        let params = ArenaVec::from_iter_in(
            body.params
                .items
                .iter()
                .filter_map(|param| param.pattern.get_binding_identifier())
                .map(BindingIdentifier::symbol_id),
            ctx,
        );
        let mut check = InlineBodyCheck {
            symbol_id,
            params: &params,
            names: ArenaVec::new_in(ctx),
            references: ArenaVec::new_in(ctx),
            rejected: false,
            ctx,
        };
        check.visit_expression(body.expression);
        if check.rejected {
            return None;
        }
        let InlineBodyCheck { names, references, .. } = check;
        Some(Self {
            expression: body.expression.clone_in_with_semantic_ids(ctx.allocator()),
            returns_value: body.returns_value,
            expression_size: expression_size(body.expression, ctx),
            declaration_overhead: body.declaration_overhead(),
            params,
            names,
            references,
        })
    }

    fn symbols(&self) -> impl Iterator<Item = SymbolId> + '_ {
        self.names.iter().filter_map(|&(_, symbol_id)| symbol_id)
    }

    /// Add the bindings between the function and a call in `scope_id` that would capture a name in
    /// the body to `shadowing`. Returns `false` if one of them can't be renamed.
    fn collect_shadowing(
        &self,
        scope_id: ScopeId,
        shadowing: &mut Vec<SymbolId>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let scoping = ctx.scoping();
        self.names.iter().all(|&(name, symbol_id)| {
            let binding_scope = symbol_id.map(|symbol_id| scoping.symbol_scope_id(symbol_id));
            scoping
                .scope_ancestors(scope_id)
                .take_while(|&scope_id| Some(scope_id) != binding_scope)
                .filter_map(|scope_id| scoping.get_binding(scope_id, name))
                .all(|captured_by| {
                    shadowing.push(captured_by);
                    can_rename_binding(captured_by, ctx)
                })
        })
    }
}

fn can_rename_binding(symbol_id: SymbolId, ctx: &TraverseCtx<'_>) -> bool {
    let scoping = ctx.scoping();
    !ctx.options().keep_names.any()
        && !scoping.scope_flags(scoping.symbol_scope_id(symbol_id)).contains_direct_eval()
        && scoping.symbol_redeclarations(symbol_id).is_empty()
        && !ctx.state.symbols.is_implicitly_observable(symbol_id)
}

/// Collects the references of a body, and rejects one that can't be copied to another function.
struct InlineBodyCheck<'a, 'b> {
    symbol_id: SymbolId,
    params: &'b [SymbolId],
    names: ArenaVec<'a, (Ident<'a>, Option<SymbolId>)>,
    references: ArenaVec<'a, ReferenceId>,
    rejected: bool,
    ctx: &'b TraverseCtx<'a>,
}

impl<'a> VisitJs<'a> for InlineBodyCheck<'a, '_> {
    fn visit_expression(&mut self, expr: &Expression<'a>) {
        self.rejected |= match expr {
            // Belong to the function being removed.
            Expression::ThisExpression(_)
            | Expression::Super(_)
            | Expression::NewTarget(_)
            | Expression::AwaitExpression(_)
            | Expression::YieldExpression(_)
            // Copying these needs new symbols and scopes. A closure would also keep the variables
            // of its new parent alive.
            | Expression::FunctionExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::ClassExpression(_)
            // Each copy would have its own template object.
            | Expression::TaggedTemplateExpression(_)
            | Expression::PrivateInExpression(_)
            // Bundlers read comments in `import()`, and codegen prints each comment once.
            | Expression::ImportExpression(_) => true,
            Expression::NumericLiteral(literal) => {
                if literal.value.is_nan() {
                    self.names.push(("NaN".into(), None));
                }
                false
            }
            _ => false,
        };
        if !self.rejected {
            walk_js::walk_expression(self, expr);
        }
    }

    fn visit_assignment_target(&mut self, target: &AssignmentTarget<'a>) {
        self.rejected |= target.is_assignment_target_pattern();
        walk_js::walk_assignment_target(self, target);
    }

    /// A class around the call can shadow the private name.
    fn visit_private_field_expression(&mut self, _: &PrivateFieldExpression<'a>) {
        self.rejected = true;
    }

    fn visit_object_method_property(&mut self, _: &ObjectMethodProperty<'a>) {
        self.rejected = true;
    }

    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        let reference_id = ident.reference_id();
        self.references.push(reference_id);
        let symbol_id = self.ctx.scoping().get_reference(reference_id).symbol_id();
        if symbol_id.is_some_and(|symbol_id| self.params.contains(&symbol_id)) {
            return;
        }
        self.rejected |= symbol_id == Some(self.symbol_id)
            || matches!(ident.name.as_str(), "arguments" | "eval" | "await" | "yield");
        self.names.push((ident.name, symbol_id));
    }
}

/// What happens to the value of the expression being visited.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Position {
    Value,
    Discarded,
    /// The callee of a call or the operand of `delete` or `typeof`, where a member expression or
    /// an identifier means something else than its value.
    Reference,
}

struct FunctionCall {
    /// The reference of the callee, which identifies the call.
    reference_id: ReferenceId,
    function: usize,
    scope_id: ScopeId,
    is_discarded: bool,
    is_pure: bool,
    /// Where its arguments are in [`FunctionCalls::arguments`].
    arguments: Range<usize>,
}

#[derive(Default)]
struct FunctionCalls {
    calls: Vec<FunctionCall>,
    arguments: Vec<CallArgument>,
    /// For each argument that can be copied, its size. The others are only moved, so they count as
    /// one byte before and after.
    argument_sizes: Vec<usize>,
}

/// Finds the recorded functions and the calls to them.
struct CallFinder<'a, 'b> {
    filter: &'b FunctionFilter<'a>,
    symbols: &'b [SymbolId],
    functions: Vec<Option<MultiUseFunction<'a>>>,
    calls: FunctionCalls,
    scopes: Vec<ScopeId>,
    position: Position,
    in_field_initializer: bool,
    ctx: &'b TraverseCtx<'a>,
}

impl<'a> CallFinder<'a, '_> {
    fn visit_at(&mut self, expr: &Expression<'a>, position: Position) {
        self.position = position;
        self.visit_expression(expr);
    }

    fn record_call(&mut self, call: &CallExpression<'a>, position: Position) {
        let Expression::Identifier(callee) = &call.callee else { return };
        let reference_id = callee.reference_id();
        if position != Position::Reference
            && !call.optional
            && !self.ctx.state.is_no_inline(call.span)
            && !call.arguments.iter().any(Argument::is_spread)
            && let Some(symbol_id) = self.ctx.scoping().get_reference(reference_id).symbol_id()
            && let Ok(function) = self.symbols.binary_search(&symbol_id)
            && let Some(&scope_id) = self.scopes.last()
        {
            let start = self.calls.arguments.len();
            for argument in &call.arguments {
                let argument = argument.to_expression();
                let facts =
                    CallArgument::new(argument, scope_id, self.in_field_initializer, self.ctx);
                let size =
                    if facts.can_be_copied() { expression_size(argument, self.ctx) } else { 1 };
                self.calls.arguments.push(facts);
                self.calls.argument_sizes.push(size);
            }
            self.calls.calls.push(FunctionCall {
                reference_id,
                function,
                scope_id,
                is_discarded: position == Position::Discarded,
                is_pure: call.pure,
                arguments: start..self.calls.arguments.len(),
            });
        }
    }
}

impl<'a> VisitJs<'a> for CallFinder<'a, '_> {
    fn enter_scope(&mut self, _: ScopeFlags, scope_id: &std::cell::Cell<Option<ScopeId>>) {
        let parent = self.scopes.last().copied();
        self.scopes.extend(scope_id.get().or(parent));
    }

    fn leave_scope(&mut self) {
        self.scopes.pop();
    }

    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        InlineBody::for_each(stmt, |symbol_id, body| {
            if let Ok(index) = self.symbols.binary_search(&symbol_id) {
                self.functions[index] = MultiUseFunction::new(symbol_id, body, self.ctx);
            }
        });
        walk_js::walk_statement(self, stmt);
    }

    fn visit_expression_statement(&mut self, stmt: &ExpressionStatement<'a>) {
        self.visit_at(&stmt.expression, Position::Discarded);
    }

    fn visit_property_definition(&mut self, property: &PropertyDefinition<'a>) {
        let was_in_field_initializer = std::mem::replace(&mut self.in_field_initializer, true);
        walk_js::walk_property_definition(self, property);
        self.in_field_initializer = was_in_field_initializer;
    }

    fn visit_accessor_property(&mut self, property: &AccessorProperty<'a>) {
        let was_in_field_initializer = std::mem::replace(&mut self.in_field_initializer, true);
        walk_js::walk_accessor_property(self, property);
        self.in_field_initializer = was_in_field_initializer;
    }

    fn visit_function(&mut self, function: &Function<'a>, flags: ScopeFlags) {
        if !self.filter.contains(function.scope_id()) {
            return;
        }
        let was_in_field_initializer = std::mem::take(&mut self.in_field_initializer);
        walk_js::walk_function(self, function, flags);
        self.in_field_initializer = was_in_field_initializer;
    }

    fn visit_arrow_function_expression(&mut self, arrow: &ArrowFunctionExpression<'a>) {
        if !self.filter.contains(arrow.scope_id()) {
            return;
        }
        let was_in_field_initializer = std::mem::take(&mut self.in_field_initializer);
        walk_js::walk_arrow_function_expression(self, arrow);
        self.in_field_initializer = was_in_field_initializer;
    }

    fn visit_decorator(&mut self, decorator: &Decorator<'a>) {
        self.visit_at(&decorator.expression, Position::Reference);
    }

    /// Also reached from a `ChainExpression`, for which the call can't be inlined.
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        self.visit_at(&call.callee, Position::Reference);
        self.visit_arguments(&call.arguments);
    }

    fn visit_expression(&mut self, expr: &Expression<'a>) {
        let position = std::mem::replace(&mut self.position, Position::Value);
        let result = if position == Position::Discarded { position } else { Position::Value };
        match expr {
            Expression::CallExpression(call) => {
                self.record_call(call, position);
                self.visit_call_expression(call);
            }
            Expression::TaggedTemplateExpression(tagged) => {
                self.visit_at(&tagged.tag, Position::Reference);
                self.visit_template_literal(&tagged.quasi);
            }
            Expression::UnaryExpression(unary) => {
                let position = match unary.operator {
                    UnaryOperator::Void => Position::Discarded,
                    UnaryOperator::Delete | UnaryOperator::Typeof => Position::Reference,
                    _ => Position::Value,
                };
                self.visit_at(&unary.argument, position);
            }
            Expression::SequenceExpression(sequence) => {
                if let Some((last, rest)) = sequence.expressions.split_last() {
                    for expr in rest {
                        self.visit_at(expr, Position::Discarded);
                    }
                    self.visit_at(last, result);
                }
            }
            Expression::LogicalExpression(logical) => {
                self.visit_expression(&logical.left);
                self.visit_at(&logical.right, result);
            }
            Expression::ConditionalExpression(conditional) => {
                self.visit_expression(&conditional.test);
                self.visit_at(&conditional.consequent, result);
                self.visit_at(&conditional.alternate, result);
            }
            _ => walk_js::walk_expression(self, expr),
        }
        self.position = Position::Value;
    }
}

/// A call that will be replaced.
struct PlannedCall<'a> {
    function: usize,
    scope_id: ScopeId,
    is_discarded: bool,
    reads: ArenaVec<'a, u32>,
}

struct InlinePlan<'a> {
    /// By the reference of the callee.
    calls: FxHashMap<ReferenceId, PlannedCall<'a>>,
    /// Bindings to rename because they would capture a name in a body.
    shadowing: Vec<SymbolId>,
    /// Functions that were only skipped because they call, or are called by, one that is inlined.
    deferred: Vec<SymbolId>,
}

/// Choose the functions to inline.
fn plan_calls<'a>(
    symbols: &[SymbolId],
    functions: &[Option<MultiUseFunction<'a>>],
    calls: FunctionCalls,
    ctx: &TraverseCtx<'a>,
) -> InlinePlan<'a> {
    let FunctionCalls { mut calls, arguments, argument_sizes } = calls;
    // Stable, so the calls of a function stay in source order.
    calls.sort_by_key(|call| call.function);
    let mut planned = FxHashMap::default();
    let mut shadowing = vec![];
    // The functions to inline, and everything their bodies refer to.
    let mut inlined = FxHashSet::default();
    let mut used_by_inlined = FxHashSet::default();
    let mut deferred = vec![];
    for calls in calls.chunk_by(|a, b| a.function == b.function) {
        let index = calls[0].function;
        let symbol_id = symbols[index];
        let Some(function) = &functions[index] else { continue };
        // Any other reference would keep the declaration.
        if ctx.state.symbols.usage(symbol_id).live_references() != calls.len() {
            continue;
        }
        // Bundlers rely on the annotation of a pure call to drop it.
        if calls.iter().any(|call| {
            call.is_pure
                && (arguments[call.arguments.clone()]
                    .iter()
                    .any(|argument| argument.has_side_effects())
                    || !PeepholeOptimizations::can_stay_pure(&function.expression, ctx))
        }) {
            continue;
        }
        // The copied body must not contain a call that this round removes.
        if used_by_inlined.contains(&symbol_id)
            || function.symbols().any(|symbol_id| inlined.contains(&symbol_id))
        {
            deferred.push(symbol_id);
            continue;
        }

        let renamed_before = shadowing.len();
        let mut before = function.declaration_overhead + function.expression_size;
        let mut after = 0;
        let reads = calls
            .iter()
            .map_while(|call| {
                let arguments = &arguments[call.arguments.clone()];
                let argument_sizes = &argument_sizes[call.arguments.clone()];
                if !function.collect_shadowing(call.scope_id, &mut shadowing, ctx) {
                    return None;
                }
                let reads = CallArgumentCheck::reads(
                    &function.params,
                    arguments,
                    &function.expression,
                    // The body is a function of its own, even for a call in an initializer.
                    false,
                    ctx,
                )?;
                // Dropping a side effect would be wrong, and keeping it in front isn't smaller.
                if arguments.iter().enumerate().any(|(index, argument)| {
                    argument.has_side_effects() && reads.get(index).is_none_or(|&reads| reads == 0)
                }) {
                    return None;
                }
                before += call_size(argument_sizes);
                after += inlined_size(function, call.is_discarded, argument_sizes, &reads);
                Some(reads)
            })
            .collect::<Vec<_>>();
        if reads.len() != calls.len() || after > before {
            shadowing.truncate(renamed_before);
            continue;
        }
        inlined.insert(symbol_id);
        used_by_inlined.extend(function.symbols());
        planned.extend(calls.iter().zip(reads).map(|(call, reads)| {
            let &FunctionCall { reference_id, function, scope_id, is_discarded, .. } = call;
            let planned = PlannedCall { function, scope_id, is_discarded, reads };
            (reference_id, planned)
        }));
    }
    InlinePlan { calls: planned, shadowing, deferred }
}

/// The size of `name(a,b)`.
fn call_size(argument_sizes: &[usize]) -> usize {
    let commas = argument_sizes.len().saturating_sub(1);
    "n()".len() + argument_sizes.iter().sum::<usize>() + commas
}

/// The size of the expression that replaces a call.
fn inlined_size(
    function: &MultiUseFunction<'_>,
    is_discarded: bool,
    argument_sizes: &[usize],
    reads: &[u32],
) -> usize {
    let mut size = function.expression_size;
    for (index, &reads) in reads.iter().enumerate() {
        // `expression_size` already has one byte for each read.
        let argument = argument_sizes.get(index).copied().unwrap_or("void 0".len());
        size += reads as usize * argument.saturating_sub(1);
    }
    if !is_discarded {
        if !function.returns_value {
            size += ",void 0".len();
        }
        // Only some positions need parentheses, so count half of them.
        size += usize::from(matches!(
            function.expression,
            Expression::AssignmentExpression(_)
                | Expression::BinaryExpression(_)
                | Expression::ConditionalExpression(_)
                | Expression::LogicalExpression(_)
                | Expression::SequenceExpression(_)
        ));
    }
    size
}

struct CallInliner<'a, 'b> {
    functions: &'b [Option<MultiUseFunction<'a>>],
    calls: FxHashMap<ReferenceId, PlannedCall<'a>>,
    filter: &'b FunctionFilter<'a>,
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VisitJsMut<'a> for CallInliner<'a, '_> {
    fn visit_function(&mut self, function: &mut Function<'a>, flags: ScopeFlags) {
        if !self.filter.contains(function.scope_id()) {
            return;
        }
        walk_js_mut::walk_function(self, function, flags);
    }

    fn visit_arrow_function_expression(&mut self, arrow: &mut ArrowFunctionExpression<'a>) {
        if !self.filter.contains(arrow.scope_id()) {
            return;
        }
        walk_js_mut::walk_arrow_function_expression(self, arrow);
    }

    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        // Inline calls in the arguments first, so that they move as part of the argument.
        walk_js_mut::walk_expression(self, expr);
        let Expression::CallExpression(call) = expr else { return };
        let Expression::Identifier(callee) = &call.callee else { return };
        let Some(planned) = self.calls.remove(&callee.reference_id()) else { return };
        let Some(function) = &self.functions[planned.function] else { return };

        let ctx = &mut *self.ctx;
        ctx.set_current_scope_id(planned.scope_id);
        ctx.revisit_function_around(planned.scope_id);
        let mut body = function.expression.clone_in(ctx.allocator());
        let mut binder = ClonedReferenceBinder { references: function.references.iter(), ctx };
        binder.visit_expression(&mut body);
        debug_assert!(binder.references.next().is_none());
        PeepholeOptimizations::inline_call_arguments(
            &function.params,
            &planned.reads,
            &mut call.arguments,
            &mut body,
            ctx,
        );
        if call.pure {
            PeepholeOptimizations::mark_pure(&mut body, call.node_id());
        }
        if !function.returns_value && !planned.is_discarded {
            let void_0 = Expression::new_void_0(SPAN, ctx);
            body = PeepholeOptimizations::join_sequence(call.span, body, void_0, ctx);
        }
        ctx.replace_expression(expr, body);
    }
}

struct ClonedReferenceBinder<'a, 'b> {
    references: std::slice::Iter<'b, ReferenceId>,
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VisitJsMut<'a> for ClonedReferenceBinder<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        if let Some(&original) = self.references.next() {
            self.ctx.bind_cloned_identifier(ident, original);
        }
    }
}

/// Estimate the minified size of an expression. Counts every local name as one byte, so that the
/// result doesn't depend on whether the input was mangled.
fn expression_size<'a>(expr: &Expression<'a>, ctx: &TraverseCtx<'a>) -> usize {
    ExpressionSize::measure(expr, usize::MAX, ctx)
}

struct ExpressionSize<'a, 'b> {
    size: usize,
    limit: usize,
    ctx: &'b TraverseCtx<'a>,
}

impl<'a> ExpressionSize<'a, '_> {
    /// Stops soon after the size exceeds `limit`.
    fn measure(expr: &Expression<'a>, limit: usize, ctx: &TraverseCtx<'a>) -> usize {
        let mut estimate = ExpressionSize { size: 0, limit, ctx };
        estimate.visit_expression(expr);
        estimate.size
    }

    fn add_list(&mut self, len: usize) {
        self.size += "()".len() + len.saturating_sub(1);
    }
}

impl<'a> VisitJs<'a> for ExpressionSize<'a, '_> {
    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if self.size > self.limit {
            return;
        }
        self.size += match expr {
            Expression::BooleanLiteral(_) => "!0".len(),
            Expression::NullLiteral(_) => "null".len(),
            Expression::NumericLiteral(literal) => {
                PeepholeOptimizations::number_literal_source_len(literal.value).unwrap_or(3)
            }
            Expression::BigIntLiteral(literal) => literal.value.len() + 1,
            Expression::StringLiteral(literal) => literal.value.len() + 2,
            Expression::RegExpLiteral(literal) => literal.span.size() as usize,
            Expression::ThisExpression(_) => "this".len(),
            Expression::BinaryExpression(binary) => {
                binary.operator.as_str().len() + if binary.operator.is_keyword() { 2 } else { 0 }
            }
            Expression::LogicalExpression(logical) => logical.operator.as_str().len(),
            Expression::UnaryExpression(unary) => {
                unary.operator.as_str().len() + usize::from(unary.operator.is_keyword())
            }
            Expression::UpdateExpression(_) => "++".len(),
            Expression::AssignmentExpression(assignment) => assignment.operator.as_str().len(),
            Expression::ConditionalExpression(_) => "?:".len(),
            Expression::SequenceExpression(sequence) => {
                sequence.expressions.len().saturating_sub(1)
            }
            Expression::NewExpression(_) => "new ".len(),
            Expression::ImportMeta(_) => "import.meta".len(),
            Expression::FunctionExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::ClassExpression(_) => {
                // The same before and after moving it.
                self.size += expr.span().size() as usize;
                return;
            }
            _ => 0,
        };
        walk_js::walk_expression(self, expr);
    }

    fn visit_arguments(&mut self, arguments: &ArenaVec<'a, Argument<'a>>) {
        self.add_list(arguments.len());
        walk_js::walk_arguments(self, arguments);
    }

    fn visit_array_expression(&mut self, array: &ArrayExpression<'a>) {
        self.add_list(array.elements.len());
        walk_js::walk_array_expression(self, array);
    }

    fn visit_object_expression(&mut self, object: &ObjectExpression<'a>) {
        self.add_list(object.properties.len());
        walk_js::walk_object_expression(self, object);
    }

    fn visit_object_property(&mut self, property: &ObjectProperty<'a>) {
        self.size += ":".len();
        walk_js::walk_object_property(self, property);
    }

    fn visit_spread_element(&mut self, spread: &SpreadElement<'a>) {
        self.size += "...".len();
        walk_js::walk_spread_element(self, spread);
    }

    fn visit_static_member_expression(&mut self, member: &StaticMemberExpression<'a>) {
        self.size += ".".len() + usize::from(member.optional);
        walk_js::walk_static_member_expression(self, member);
    }

    fn visit_computed_member_expression(&mut self, member: &ComputedMemberExpression<'a>) {
        self.size += "[]".len() + usize::from(member.optional) * 2;
        walk_js::walk_computed_member_expression(self, member);
    }

    fn visit_template_literal(&mut self, template: &TemplateLiteral<'a>) {
        self.size += "``".len() + template.expressions.len() * "${}".len();
        walk_js::walk_template_literal(self, template);
    }

    fn visit_template_element(&mut self, element: &TemplateElement<'a>) {
        self.size += element.value.raw.len();
    }

    fn visit_identifier_name(&mut self, name: &IdentifierName<'a>) {
        self.size += name.name.len();
    }

    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        let is_local = self.ctx.scoping().get_reference(ident.reference_id()).symbol_id().is_some();
        self.size += if is_local { 1 } else { ident.name.len() };
    }
}
