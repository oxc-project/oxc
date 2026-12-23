//! Multi-use helper inlining. Normalize previews calls before any replacements.
//! Each peephole pass validates declarations and revisits calls in source order.
//! A site can shrink on its own, or share the saving from removing a declaration
//! if every read was priced. Statement lifting and temporary promotion need
//! separate checks because they also change the caller's statement list.

mod analysis;
mod arguments;
mod cost;
mod statements;
mod substitute;
mod temporaries;

use oxc_allocator::{ArenaHashMap, ArenaHashSet, ArenaVec, CloneIn, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_ecmascript::side_effects::MayHaveSideEffectsContext;
use oxc_span::Span;
use oxc_str::Ident;
use oxc_syntax::{precedence::Precedence, symbol::SymbolId};

use self::{
    analysis::Analysis,
    arguments::Captures,
    cost::{Adjacent, call_syntax, declaration_cost, stable_argument_cost, void_cost},
};
use super::PeepholeOptimizations;
use crate::{CompressOptionsUnused, TraverseCtx, generated::ancestor::Ancestor};

// NOINLINE protects the call itself. Replacing a PURE call can lose the
// annotation before dead-code elimination gets a chance to use it.
fn preserve_annotated_call(span: Span, pure: bool, ctx: &TraverseCtx<'_>) -> bool {
    ctx.state.is_no_inline(span) || (pure && ctx.annotations())
}

// Bound the walk even on rejected bodies. Each parameter also needs one bit
// in the masks used to schedule argument evaluation.
const MAX_NODES: usize = 16;
const _: () = assert!(MAX_NODES <= u16::BITS as usize);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source<'a> {
    Global(Ident<'a>),
    Argument(usize),
    ArgumentTarget(usize, Access),
    Capture(SymbolId, Access),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Access {
    Read,
    Write,
    ReadWrite,
    MemberWrite,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Operand<'a> {
    source: Source<'a>,
    parent: Precedence,
    adjacent: Adjacent,
    copy: bool,
}

#[derive(Clone, Copy)]
struct Parameters<'a> {
    reads: &'a [Operand<'a>],
    arity: usize,
    rest: bool,
    ordered: bool,
    used: u16,
    eager: u8,
    captures: bool,
}

/// Everything needed to expand an accepted direct call after releasing the
/// symbol table borrow. The body and read list belong to the same snapshot.
struct CallPlan<'a> {
    body: &'a Expression<'a>,
    params: Parameters<'a>,
    effects: usize,
}

/// A private snapshot. The operands identify reads in AST order.
pub struct InlineFunction<'a> {
    body: &'a Expression<'a>,
    params: Parameters<'a>,
    syntax: usize,
    declaration_cost: usize,
    cost: InlineCost,
    availability: Availability,
    identity: Identity,
}

// Identity helpers discovered after normalization (e.g. by folding x || x)
// also need a full walk before any call can be removed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Identity {
    Unchecked,
    Safe,
    Preserve,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Availability {
    // Normalize prices calls before liveness, exports and Annex B are settled.
    Preview,
    AfterInitializer,
    Ready,
}

#[derive(Clone, Copy)]
enum Body<'b, 'a> {
    Value(&'b Expression<'a>),
    Effect(&'b Expression<'a>),
}

fn statement_body<'b, 'a>(body: &'b FunctionBody<'a>) -> Option<Body<'b, 'a>> {
    match body.statements.as_slice() {
        [Statement::ReturnStatement(ret)] => ret.argument.as_ref().map(Body::Value),
        [Statement::ExpressionStatement(stmt)] => Some(Body::Effect(&stmt.expression)),
        _ => None,
    }
}

/// Sites that shrink independently can be rewritten immediately. For the
/// remaining sites, compare their combined growth with one saved declaration.
/// See Closure Compiler's FunctionInjector.inliningLowersCost.
#[derive(Default)]
struct InlineCost {
    calls: usize,
    method_calls: usize,
    only_method_calls: bool,
    growth: usize,
    inline_all: bool,
    needs_temps: bool,
    shadowed: Option<SymbolId>,
}

type Callers<'a> = ArenaHashMap<'a, SymbolId, ArenaVec<'a, (SymbolId, usize)>>;

impl<'a> InlineFunction<'a> {
    pub(super) fn preview(stmts: &mut ArenaVec<'a, Statement<'a>>, ctx: &mut TraverseCtx<'a>) {
        if ctx.options().unused != CompressOptionsUnused::Keep {
            Self::collect::<false>(stmts, ctx);
        }
    }

    pub(super) fn collect<const VALIDATE: bool>(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if stmts.is_empty()
            || ctx.is_tree_shake_only()
            || !(ctx.parent().is_function_body() || ctx.parent().is_program())
            || PeepholeOptimizations::is_script_root_scope(ctx)
            || ctx.current_scope_flags().contains_direct_eval()
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
        {
            return;
        }

        let mut blocks = ArenaHashMap::new_in(ctx.allocator());
        let mut callers = Callers::new_in(ctx.allocator());
        let mut conflicts = ArenaHashSet::new_in(ctx.allocator());
        for stmt in &*stmts {
            match stmt {
                Statement::FunctionDeclaration(f) if !f.r#async && !f.generator => {
                    let (Some(id), Some(body)) = (&f.id, f.body.as_deref()) else { continue };
                    if let Some(value) = statement_body(body) {
                        Self::register::<VALIDATE>(id, &f.params, value, false, &mut callers, ctx);
                        if VALIDATE
                            && ctx.parent().is_function_body()
                            && let Some(plan) =
                                ctx.state.symbols.inline_functions.get_mut(&id.symbol_id())
                            && plan.availability == Availability::Ready
                            && plan.cost.inline_all
                            && let Some(symbol) = plan.cost.shadowed.take()
                        {
                            conflicts.insert(symbol);
                        }
                    }
                    if VALIDATE
                        && ctx.parent().is_function_body()
                        && ctx.current_scope_flags().is_strict_mode()
                        && ctx.options().unused != CompressOptionsUnused::Keep
                        && let Some(block) =
                            statements::Block::analyze(id.symbol_id(), &f.params, body, ctx)
                    {
                        blocks.insert(id.symbol_id(), block);
                    }
                }
                Statement::VariableDeclaration(decl) if !decl.kind.is_using() => {
                    for d in &decl.declarations {
                        let BindingPattern::BindingIdentifier(id) = &d.id else { continue };
                        let (params, value) = match &d.init {
                            Some(Expression::ArrowFunctionExpression(f)) if !f.r#async => (
                                &f.params,
                                f.get_expression()
                                    .map(Body::Value)
                                    .or_else(|| f.get_function_body().and_then(statement_body)),
                            ),
                            Some(Expression::FunctionExpression(f))
                                if !f.r#async && !f.generator && f.id.is_none() =>
                            {
                                (&f.params, f.body.as_deref().and_then(statement_body))
                            }
                            _ => continue,
                        };
                        if let Some(value) = value {
                            Self::register::<VALIDATE>(id, params, value, true, &mut callers, ctx);
                        }
                    }
                }
                _ => {}
            }
        }
        if !blocks.is_empty() {
            statements::inline(stmts, blocks, ctx);
        }
        if !conflicts.is_empty() {
            Self::resolve_shadowing(stmts, &conflicts, ctx);
        }
        if !callers.is_empty() {
            Self::resolve_forwarders(&mut callers, ctx);
        }
    }

    // A nested caller can hide a captured local. Rename its declaration and
    // references together, only after pricing all calls. At substitution we
    // still require every binding to resolve, including conflicts skipped here.
    fn resolve_shadowing(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        conflicts: &ArenaHashSet<'a, SymbolId>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if ctx.options().keep_names.function || ctx.options().keep_names.class {
            return;
        }
        let mut renames = ArenaHashMap::new_in(ctx.allocator());
        for stmt in &mut *stmts {
            let Statement::VariableDeclaration(decl) = stmt else { continue };
            for d in &mut decl.declarations {
                let BindingPattern::BindingIdentifier(id) = &mut d.id else { continue };
                let symbol = id.symbol_id();
                if conflicts.contains(&symbol)
                    && !ctx.state.symbols.is_implicitly_observable(symbol)
                    && !d.init.as_ref().is_some_and(Expression::is_anonymous_function_definition)
                    && !ctx
                        .scoping()
                        .get_resolved_references(symbol)
                        .any(|r| r.flags().is_write_only())
                {
                    id.name = ctx.rename_local_binding(symbol);
                    renames.insert(symbol, id.name);
                }
            }
        }
        if !renames.is_empty() {
            PeepholeOptimizations::rename_local_references(&renames, stmts, ctx);
            ctx.notice_change();
        }
    }

    fn eligible(symbol: SymbolId, params: &FormalParameters<'a>, ctx: &TraverseCtx<'a>) -> bool {
        let usage = ctx.state.symbols.usage(symbol);
        (usage.has_multiple_reads() || ctx.state.symbols.inline_functions.contains_key(&symbol))
            && !usage.has_writes()
            && !ctx.state.symbols.is_implicitly_observable(symbol)
            && !ctx.state.symbols.function_is_dead(symbol)
            && ctx.scoping().symbol_scope_id(symbol) == ctx.current_scope_id()
            && ctx.scoping().symbol_redeclarations(symbol).is_empty()
            && (ctx.current_scope_flags().is_strict_mode()
                || !PeepholeOptimizations::has_sloppy_alias_hazard(symbol, ctx))
            && params.items.len() + usize::from(params.rest.is_some()) <= MAX_NODES
            && params.rest.as_ref().is_none_or(|rest| rest.rest.argument.is_binding_identifier())
            && params
                .items
                .iter()
                .all(|p| p.pattern.is_binding_identifier() && p.initializer.is_none())
    }

    fn register<const VALIDATE: bool>(
        id: &BindingIdentifier<'a>,
        params: &FormalParameters<'a>,
        body: Body<'_, 'a>,
        initializer: bool,
        callers: &mut Callers<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let symbol = id.symbol_id();
        if !Self::eligible(symbol, params, ctx) {
            return;
        }
        let (value, discard) = match body {
            Body::Value(expr) => (expr, false),
            Body::Effect(expr) => (expr, true),
        };
        if VALIDATE
            && params.rest.is_none()
            && !discard
            && !initializer
            && let Expression::CallExpression(call) = value
            && !call.optional
            && let Expression::Identifier(callee) = &call.callee
            && let Some(target) = ctx.scoping().get_reference(callee.reference_id()).symbol_id()
            && ctx.scoping().symbol_scope_id(target) == ctx.current_scope_id()
            && ctx.state.symbols.usage(target).has_multiple_reads()
            && !preserve_annotated_call(call.span, call.pure, ctx)
            && forwards_arguments(call, params, ctx)
        {
            callers
                .entry(target)
                .or_insert_with(|| ArenaVec::new_in(ctx))
                .push((symbol, params.items.len()));
            return;
        }
        let mut analysis =
            Analysis::new(symbol, params, ctx.current_scope_flags().is_strict_mode());
        if analysis.record(value, Precedence::Lowest, ctx).is_none() {
            return;
        }
        let rest = params.rest.is_some();
        let arity = analysis.arity();
        let reads = &analysis.reads[..analysis.next];
        let eager = analysis.eager.min(reads.len());
        let ordered = analysis.arguments == arity
            && eager >= arity
            && reads[..arity]
                .iter()
                .enumerate()
                .all(|(i, read)| read.source == Source::Argument(i));
        // A rest array has identity. Materialize it exactly once, after the
        // fixed arguments, with no reordering or duplication.
        if rest && !ordered {
            return;
        }
        let mut removal = declaration_cost(arity, reads.len(), analysis.syntax, initializer);
        if discard {
            // A statement has no return keyword. The replacement still needs
            // to produce undefined if the surrounding expression uses its value.
            if !initializer {
                removal -= "return".len();
            }
            analysis.syntax += void_cost(value);
        }
        // A closed snapshot stays valid after folding. For a capturing body,
        // revalidate its dependencies before reusing a snapshot across passes.
        let availability = if !VALIDATE {
            Availability::Preview
        } else if initializer {
            Availability::AfterInitializer
        } else {
            Availability::Ready
        };
        let mut inline_all = false;
        if let Some(plan) = ctx.state.symbols.inline_functions.get_mut(&symbol) {
            plan.availability = availability;
            if plan.params.captures {
                if plan.params.reads == reads
                    && plan.syntax == analysis.syntax
                    && plan.params.arity == arity
                    && usize::from(plan.params.eager) == eager
                {
                    return;
                }
            } else {
                if plan.syntax <= analysis.syntax {
                    return;
                }
                inline_all = plan.cost.inline_all;
            }
        }
        // TODO: Share strings between same-arena clones to avoid copying names and raw literals.
        let mut body = value.clone_in(ctx.allocator());
        if discard {
            body = Expression::new_unary_expression(id.span, UnaryOperator::Void, body, ctx);
        }
        let plan = Self {
            body: ctx.allocator().alloc(body),
            params: Parameters {
                reads: ctx.allocator().alloc_slice_copy(reads),
                arity,
                rest,
                ordered,
                eager: u8::try_from(eager).unwrap(),
                used: reads.iter().fold(0, |used, read| match read.source {
                    Source::Argument(i) => used | (1 << i),
                    _ => used,
                }),
                captures: analysis.arguments != reads.len(),
            },
            syntax: analysis.syntax,
            declaration_cost: removal,
            availability,
            identity: Identity::Unchecked,
            cost: InlineCost { inline_all, ..InlineCost::default() },
        };
        ctx.state.symbols.inline_functions.insert(symbol, plan);
    }

    // A direct body initializer dominates later reads in this activation.
    // Nested functions may be invoked earlier through hoisted declarations.
    pub(super) fn initialize(id: &BindingIdentifier<'a>, ctx: &mut TraverseCtx<'a>) {
        let symbol = id.symbol_id();
        let symbols = &ctx.state.symbols;
        let Some(plan) = symbols.inline_functions.get(&symbol) else { return };
        if plan.availability != Availability::AfterInitializer
            || symbols.seen_references.has_bit(symbol.index())
            || (ctx.state.body_frames.last().hoisted_var_inlining_unsafe
                && !PeepholeOptimizations::only_reachable_after_init(symbol, ctx))
        {
            return;
        }
        ctx.state.symbols.inline_functions.get_mut(&symbol).unwrap().availability =
            Availability::Ready;
    }

    // Resolve unchanged argument forwarding in one pass. Consuming each
    // caller list once also stops cycles without revisiting any edges.
    fn resolve_forwarders(callers: &mut Callers<'a>, ctx: &mut TraverseCtx<'a>) {
        let allocator = ctx.allocator();
        let plans = &mut ctx.state.symbols.inline_functions;
        let roots = ArenaVec::from_iter_in(
            callers.keys().copied().filter(|id| plans.contains_key(id)),
            &allocator,
        );
        let mut queue = ArenaVec::new_in(&allocator);
        for root in roots {
            let plan = &plans[&root];
            if plan.availability != Availability::Ready
                || plan.identity == Identity::Preserve
                || plan.params.captures
                || plan.params.rest
            {
                continue;
            }
            let (body, syntax, params) = (plan.body, plan.syntax, plan.params);
            let arity = params.arity;
            queue.push(root);
            while let Some(id) = queue.pop() {
                let Some(edges) = callers.remove(&id) else { continue };
                for (id, count) in edges {
                    if count != arity {
                        continue;
                    }
                    queue.push(id);
                    plans
                        .entry(id)
                        .and_modify(|plan| plan.availability = Availability::Ready)
                        .or_insert(Self {
                            body,
                            syntax,
                            params,
                            declaration_cost: declaration_cost(
                                arity,
                                arity,
                                syntax.min(call_syntax(arity)),
                                false,
                            ),
                            availability: Availability::Ready,
                            identity: Identity::Unchecked,
                            cost: InlineCost::default(),
                        });
                }
            }
        }
    }

    pub(super) fn finish_pass(ctx: &mut TraverseCtx<'a>) {
        let scoping = ctx.scoping.scoping();
        let mut revisit = false;
        for (&symbol, plan) in &mut ctx.state.symbols.inline_functions {
            let validated = plan.availability == Availability::Ready;
            plan.availability = Availability::Preview;
            if plan.identity == Identity::Unchecked {
                plan.identity = Identity::Safe;
            }
            let cost = &mut plan.cost;
            cost.needs_temps = false;
            if cost.method_calls != 0 {
                cost.only_method_calls =
                    cost.method_calls == scoping.get_resolved_reference_ids(symbol).len();
                cost.method_calls = 0;
            }
            if cost.calls == 0 {
                continue;
            }
            // Scoping still includes every reference dropped during this walk.
            // An escape, blocked call or other unaccounted use keeps the helper.
            if cost.calls == scoping.get_resolved_reference_ids(symbol).len()
                && cost.growth < plan.declaration_cost
            {
                cost.inline_all = true;
                revisit |= validated;
            }
            cost.calls = 0;
            cost.growth = 0;
        }
        if revisit {
            ctx.notice_change();
        }
    }

    pub(super) fn preview_call(call: &CallExpression<'a>, ctx: &mut TraverseCtx<'a>) {
        if let Some(symbol) = Self::method_target(call, ctx) {
            if let Some(plan) = ctx.state.symbols.inline_functions.get_mut(&symbol) {
                plan.cost.method_calls += 1;
            }
        } else {
            Self::plan_call(call, ctx);
        }
    }

    // The accepted bodies cannot read `this`. Only remove Function.prototype.call
    // after a whole-program scan rules out an escape or an own `call` property.
    fn method_target(call: &CallExpression<'a>, ctx: &TraverseCtx<'a>) -> Option<SymbolId> {
        let Expression::StaticMemberExpression(member) = &call.callee else { return None };
        if member.optional
            || member.property.name != "call"
            || call.optional
            || !ctx.current_scope_flags().is_strict_mode()
            || preserve_annotated_call(call.span, call.pure, ctx)
        {
            return None;
        }
        let Expression::Identifier(id) = &member.object else { return None };
        match call.arguments.first() {
            None
            | Some(
                Argument::NullLiteral(_)
                | Argument::BooleanLiteral(_)
                | Argument::NumericLiteral(_)
                | Argument::StringLiteral(_),
            ) => {}
            Some(Argument::ThisExpression(_))
                if PeepholeOptimizations::derived_constructor_this_scope(ctx).is_none() => {}
            _ => return None,
        }
        let scoping = ctx.scoping();
        let symbol = scoping.get_reference(id.reference_id()).symbol_id()?;
        scoping.scope_flags(scoping.symbol_scope_id(symbol)).is_strict_mode().then_some(symbol)
    }

    fn plan_call(call: &CallExpression<'a>, ctx: &mut TraverseCtx<'a>) -> Option<CallPlan<'a>> {
        if ctx.state.symbols.inline_functions.is_empty() {
            return None;
        }
        let Expression::Identifier(id) = &call.callee else { return None };
        let symbol = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
        let plan = ctx.state.symbols.inline_functions.get(&symbol)?;
        if plan.identity == Identity::Preserve
            || plan.availability == Availability::AfterInitializer
            || call.arguments.iter().any(Argument::is_spread)
            || preserve_annotated_call(call.span, call.pure, ctx)
            || (!ctx.source_type().is_module()
                && ctx.ancestors().any(|p| matches!(p, Ancestor::WithStatementBody(_))))
        {
            return None;
        }
        let params = plan.params;
        let shadowed = match params.resolve_captures(ctx)? {
            Captures::Resolved => None,
            Captures::Shadowed(_) if plan.cost.inline_all => return None,
            Captures::Shadowed(symbol) => Some(symbol),
        };
        let arguments = params.plan_arguments(call, ctx, stable_argument_cost)?;
        if arguments.stored != 0 {
            if plan.availability == Availability::Ready
                && shadowed.is_none()
                && ctx.current_scope_flags().is_function()
                && ctx.scoping().symbol_scope_id(symbol) == ctx.current_scope_id()
                && ctx.options().unused != CompressOptionsUnused::Keep
            {
                ctx.state.body_frames.last_mut().needs_inline_temps = true;
                let plan = ctx.state.symbols.inline_functions.get_mut(&symbol).unwrap();
                plan.cost.needs_temps = true;
            }
            return None;
        }
        let identity =
            matches!(plan.body, Expression::Identifier(_)) && !params.captures && !params.rest;
        if params.reads.iter().any(|read| {
            let Source::Argument(index) = read.source else { return false };
            let Some(arg) = call.arguments.get(index) else { return false };
            let arg = arg.to_expression();
            (identity && PeepholeOptimizations::would_infer_argument_name(arg, ctx))
                || (read.adjacent == Adjacent::NamedEvaluation
                    && arg.is_anonymous_function_definition())
        }) {
            // Reject the whole helper during preview. Otherwise rewriting the
            // other calls can turn this one into a single-use IIFE and expose
            // the anonymous argument to NamedEvaluation on the next pass.
            ctx.state.symbols.inline_functions.get_mut(&symbol).unwrap().identity =
                Identity::Preserve;
            return None;
        }
        let validated = plan.availability == Availability::Ready
            && (plan.identity == Identity::Safe
                || !identity
                || ctx.options().unused == CompressOptionsUnused::Keep);
        let body = plan.body;
        if !plan.cost.inline_all {
            let estimate = plan.direct_cost(call, &arguments, ctx);
            if ctx.options().unused != CompressOptionsUnused::Keep {
                let cost = &mut ctx.state.symbols.inline_functions.get_mut(&symbol).unwrap().cost;
                cost.shadowed = shadowed.or(cost.shadowed);
                cost.calls += 1;
                cost.growth = cost.growth.saturating_add(estimate.growth());
            }
            if !estimate.shrinks() {
                return None;
            }
        }
        (validated && shadowed.is_none()).then_some(CallPlan {
            body,
            params,
            effects: arguments.effects,
        })
    }

    pub(super) fn inline(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let call = match expr {
            Expression::CallExpression(call) => call,
            Expression::ChainExpression(chain) => {
                let ChainElement::CallExpression(call) = &mut chain.expression else { return };
                call
            }
            _ => return,
        };
        if let Some(symbol) = Self::method_target(call, ctx)
            && let Some(plan) = ctx.state.symbols.inline_functions.get(&symbol)
            && plan.availability == Availability::Ready
            && plan.cost.only_method_calls
            && let Expression::StaticMemberExpression(member) = &mut call.callee
        {
            call.callee = member.object.take_in(ctx);
            if !call.arguments.is_empty() {
                ctx.drop_expression(&call.arguments.remove(0).into_expression());
            }
            ctx.notice_change();
        }
        let Some(CallPlan { body, params, effects }) = Self::plan_call(call, ctx) else { return };
        let span = call.span;
        let result = Self::expand(call, body, params, ctx);
        let result = if effects != 0 {
            let mut sequence = ArenaVec::with_capacity_in(effects + 1, ctx);
            for (index, arg) in call.arguments.iter_mut().enumerate() {
                if !params.uses(index) {
                    sequence.push(arg.to_expression_mut().take_in(ctx));
                }
            }
            sequence.push(result);
            Expression::new_sequence_expression(span, sequence, ctx)
        } else {
            PeepholeOptimizations::preserve_indirect_access_if_needed(span, result, ctx)
        };
        ctx.replace_expression(expr, result);
    }
}

fn forwards_arguments(
    call: &CallExpression<'_>,
    params: &FormalParameters<'_>,
    ctx: &TraverseCtx<'_>,
) -> bool {
    if call.arguments.len() != params.items.len() {
        return false;
    }
    for (argument, param) in call.arguments.iter().zip(&params.items) {
        let Argument::Identifier(id) = argument else { return false };
        let BindingPattern::BindingIdentifier(binding) = &param.pattern else { return false };
        if ctx.scoping().get_reference(id.reference_id()).symbol_id() != Some(binding.symbol_id())
            || !ctx.scoping().symbol_redeclarations(binding.symbol_id()).is_empty()
        {
            return false;
        }
    }
    true
}
