//! Multi-use helper inlining. Normalize previews calls before any replacements.
//! Each peephole pass validates declarations and revisits calls in source order.
//! A site can shrink on its own, or share the saving from removing a declaration
//! if every read was priced.

mod analysis;
mod cost;
mod guards;
mod substitute;
mod temporaries;

use oxc_allocator::{ArenaHashMap, ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::*;
use oxc_ecmascript::{IsSimpleParameterList, side_effects::MayHaveSideEffectsContext};
use oxc_span::Span;
use oxc_str::Ident;
use oxc_syntax::{precedence::Precedence, reference::ReferenceFlags, symbol::SymbolId};

use self::{
    analysis::Analysis,
    cost::{Adjacent, call_syntax, declaration_cost},
};
use super::PeepholeOptimizations;
use crate::{CompressOptionsUnused, TraverseCtx, generated::ancestor::Ancestor};

// NOINLINE protects the call itself. Replacing a PURE call can lose the
// annotation before dead-code elimination gets a chance to use it.
fn preserve_annotated_call(span: Span, pure: bool, ctx: &TraverseCtx<'_>) -> bool {
    ctx.state.is_no_inline(span) || (pure && ctx.annotations())
}

// Bound both the analysis of a rejected body and the depth of the recursive expansion.
const MAX_NODES: usize = 16;
const _: () = assert!(MAX_NODES <= u16::BITS as usize);

#[derive(Clone, Copy)]
enum ArgumentOrder {
    Direct,
    Check { used: u16, eager: u8 },
}

struct CallPlan<'a> {
    body: &'a Expression<'a>,
    operands: &'a [Operand<'a>],
    effects: u16,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source<'a> {
    Argument(u8),
    Capture(SymbolId, ReferenceFlags),
    Global(Ident<'a>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Operand<'a> {
    source: Source<'a>,
    copy: bool,
    parent: Precedence,
    adjacent: Adjacent,
}

/// A detached expression with one operand per identifier in evaluation order.
pub struct InlineFunction<'a> {
    body: &'a Expression<'a>,
    operands: &'a [Operand<'a>],
    arity: u8,
    order: ArgumentOrder,
    captures: bool,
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

fn returned<'b, 'a>(body: &'b FunctionBody<'a>) -> Option<&'b Expression<'a>> {
    let [Statement::ReturnStatement(ret)] = body.statements.as_slice() else { return None };
    ret.argument.as_ref()
}

/// Sites that shrink independently can be rewritten immediately. For the
/// remaining sites, compare their combined growth with one saved declaration.
/// See Closure Compiler's FunctionInjector.inliningLowersCost.
#[derive(Default)]
struct InlineCost {
    calls: usize,
    growth: usize,
    inline_all: bool,
}

type Callers<'a> = ArenaHashMap<'a, SymbolId, ArenaVec<'a, (SymbolId, usize)>>;

impl<'a> InlineFunction<'a> {
    pub(super) fn preview(stmts: &[Statement<'a>], ctx: &mut TraverseCtx<'a>) {
        if ctx.options().unused != CompressOptionsUnused::Keep {
            Self::collect::<false>(stmts, ctx);
        }
    }

    pub(super) fn collect<const VALIDATE: bool>(
        stmts: &[Statement<'a>],
        ctx: &mut TraverseCtx<'a>,
    ) -> guards::Guards<'a> {
        let mut guards = guards::Guards::new_in(ctx.allocator());
        if stmts.is_empty()
            || ctx.is_tree_shake_only()
            || !(ctx.parent().is_function_body() || ctx.parent().is_program())
            || PeepholeOptimizations::is_script_root_scope(ctx)
            || ctx.current_scope_flags().contains_direct_eval()
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
        {
            return guards;
        }

        let mut callers = Callers::new_in(ctx.allocator());
        for stmt in stmts {
            match stmt {
                Statement::FunctionDeclaration(f) if !f.r#async && !f.generator => {
                    if let Some(id) = &f.id
                        && let Some(value) = f.body.as_deref().and_then(returned)
                    {
                        Self::register::<VALIDATE>(id, &f.params, value, false, &mut callers, ctx);
                    } else if VALIDATE && let Some((symbol, guard)) = guards::candidate(f, ctx) {
                        guards.insert(symbol, guard);
                    }
                }
                Statement::VariableDeclaration(decl) if !decl.kind.is_using() => {
                    for d in &decl.declarations {
                        let BindingPattern::BindingIdentifier(id) = &d.id else { continue };
                        let (params, value) = match &d.init {
                            Some(Expression::ArrowFunctionExpression(f)) if !f.r#async => (
                                &f.params,
                                f.get_expression()
                                    .or_else(|| f.get_function_body().and_then(returned)),
                            ),
                            Some(Expression::FunctionExpression(f))
                                if !f.r#async && !f.generator && f.id.is_none() =>
                            {
                                (&f.params, f.body.as_deref().and_then(returned))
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
        if !callers.is_empty() {
            Self::resolve_forwarders(&mut callers, ctx);
        }
        guards
    }

    fn register<const VALIDATE: bool>(
        id: &BindingIdentifier<'a>,
        params: &FormalParameters<'a>,
        value: &Expression<'a>,
        initializer: bool,
        callers: &mut Callers<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let symbol = id.symbol_id();
        let usage = ctx.state.symbols.usage(symbol);
        if (!usage.has_multiple_reads()
            && !ctx.state.symbols.inline_functions.contains_key(&symbol))
            || usage.has_writes()
            || ctx.state.symbols.is_implicitly_observable(symbol)
            || ctx.state.symbols.function_is_dead(symbol)
            || ctx.scoping().symbol_scope_id(symbol) != ctx.current_scope_id()
            || !ctx.scoping().symbol_redeclarations(symbol).is_empty()
            || (!ctx.current_scope_flags().is_strict_mode()
                && PeepholeOptimizations::has_sloppy_alias_hazard(symbol, ctx))
            || !params.is_simple_parameter_list()
            || params.items.len() > MAX_NODES
        {
            return;
        }
        if VALIDATE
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
        let mut analysis = Analysis {
            operands: [Operand {
                source: Source::Argument(0),
                copy: false,
                parent: Precedence::Lowest,
                adjacent: Adjacent::None,
            }; MAX_NODES],
            reads: 0,
            arguments: 0,
            function: symbol,
            nodes: 0,
            syntax: 0,
            eager: MAX_NODES,
            params,
            strict: ctx.current_scope_flags().is_strict_mode(),
        };
        if analysis.record(value, Precedence::Lowest, ctx).is_none() {
            return;
        }
        let operands = &analysis.operands[..analysis.reads];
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
            // Closed bodies survive folding. Captured bindings may have been
            // propagated or dropped since the previous pass.
            if plan.captures {
                if plan.operands == operands && plan.syntax == analysis.syntax {
                    return;
                }
            } else {
                if plan.syntax <= analysis.syntax {
                    return;
                }
                inline_all = plan.cost.inline_all;
            }
        }
        let plan = Self {
            // TODO: Share strings between same-arena clones to avoid copying names and raw literals.
            body: ctx.allocator().alloc(value.clone_in(ctx.allocator())),
            operands: ctx.allocator().alloc_slice_copy(operands),
            captures: analysis.arguments != analysis.reads,
            arity: u8::try_from(params.items.len()).unwrap(),
            order: analysis.argument_order(),
            syntax: analysis.syntax,
            declaration_cost: declaration_cost(
                params.items.len(),
                analysis.arguments,
                analysis.syntax,
                initializer,
            ),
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
                || plan.captures
            {
                continue;
            }
            let (body, syntax, operands) = (plan.body, plan.syntax, plan.operands);
            let (arity, order) = (plan.arity, plan.order);
            queue.push(root);
            while let Some(id) = queue.pop() {
                let Some(edges) = callers.remove(&id) else { continue };
                for (id, params) in edges {
                    if params != usize::from(arity) {
                        continue;
                    }
                    queue.push(id);
                    plans
                        .entry(id)
                        .and_modify(|plan| {
                            if !plan.captures {
                                plan.availability = Availability::Ready;
                            }
                        })
                        .or_insert(Self {
                            body,
                            syntax,
                            operands,
                            arity,
                            order,
                            captures: false,
                            declaration_cost: declaration_cost(
                                params,
                                params,
                                syntax.min(call_syntax(params)),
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
        Self::plan_call(call, ctx);
    }

    fn plan_arguments(
        &self,
        call: &CallExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(u16, usize)> {
        let ArgumentOrder::Check { used, eager } = self.order else { return Some((0, 0)) };
        let mut effects = 0u16;
        let mut next_effect = 0;
        // Unused arguments run before the body. A later unused effect cannot
        // overtake an earlier argument that still needs evaluation.
        for (index, arg) in call.arguments.iter().enumerate() {
            if used & (1 << index) == 0 && cost::stable_argument_cost(arg, ctx).is_none() {
                effects |= 1 << index;
                next_effect = index + 1;
            }
        }
        // Prefixing unused arguments can keep a captured object alive through
        // calls in its own methods. Leave those calls to property folding.
        if self.captures && effects != 0 {
            return None;
        }
        let mut copies = 0;
        for (read, operand) in self.operands.iter().enumerate() {
            let Source::Argument(index) = operand.source else { continue };
            let index = usize::from(index);
            if let Some(size) = cost::stable_argument_cost(&call.arguments[index], ctx) {
                if operand.copy {
                    copies += size;
                }
            } else {
                if operand.copy || read >= usize::from(eager) || index < next_effect {
                    return None;
                }
                next_effect = index + 1;
            }
        }
        Some((effects, copies))
    }

    fn captures_resolve(&self, ctx: &TraverseCtx<'a>) -> bool {
        let scoping = ctx.scoping();
        let scope = ctx.current_scope_id();
        self.operands.iter().all(|op| match op.source {
            Source::Argument(_) => true,
            Source::Global(name) => scoping.find_binding(scope, name).is_none(),
            Source::Capture(symbol, flags) => {
                // Keep writes in the declaring scope. Mangling can otherwise
                // remove a shadowing name and enable writes on a second run.
                if (flags.is_write() || flags.is_member_write_target())
                    && scope != scoping.symbol_scope_id(symbol)
                {
                    return false;
                }
                !ctx.state.symbols.usage(symbol).is_unused()
                    && !ctx.state.symbols.inline_functions.contains_key(&symbol)
                    && scoping.find_binding(scope, scoping.symbol_ident(symbol)) == Some(symbol)
            }
        })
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
            || call.optional
            || call.arguments.len() != usize::from(plan.arity)
            || call.arguments.iter().any(Argument::is_spread)
            || preserve_annotated_call(call.span, call.pure, ctx)
            || (!ctx.source_type().is_module()
                && ctx.ancestors().any(|p| matches!(p, Ancestor::WithStatementBody(_))))
        {
            return None;
        }
        if plan.captures && !plan.captures_resolve(ctx) {
            return None;
        }
        let identity = !plan.captures && matches!(plan.body, Expression::Identifier(_));
        if identity
            && let Source::Argument(index) = plan.operands[0].source
            && PeepholeOptimizations::would_infer_argument_name(
                call.arguments[usize::from(index)].to_expression(),
                ctx,
            )
        {
            // Reject the whole helper during preview. Otherwise rewriting the
            // other calls can turn this one into a single-use IIFE and expose
            // the anonymous argument to NamedEvaluation on the next pass.
            ctx.state.symbols.inline_functions.get_mut(&symbol).unwrap().identity =
                Identity::Preserve;
            return None;
        }
        let Some((effects, copies)) = plan.plan_arguments(call, ctx) else {
            if plan.availability == Availability::Ready
                && !plan.captures
                && ctx.options().unused != CompressOptionsUnused::Keep
            {
                ctx.state.body_frames.last_mut().needs_inline_temps = true;
            }
            return None;
        };
        let validated = plan.availability == Availability::Ready
            && (plan.identity == Identity::Safe
                || !identity
                || ctx.options().unused == CompressOptionsUnused::Keep);
        let result = CallPlan { body: plan.body, operands: plan.operands, effects };
        if !plan.cost.inline_all {
            let call_cost = call_syntax(call.arguments.len());
            let replacement = plan.replacement_cost(call, effects, ctx) + copies;
            if ctx.options().unused != CompressOptionsUnused::Keep {
                let cost = &mut ctx.state.symbols.inline_functions.get_mut(&symbol).unwrap().cost;
                cost.calls += 1;
                cost.growth = cost.growth.saturating_add(replacement.saturating_sub(call_cost));
            }
            if replacement >= call_cost {
                return None;
            }
        }
        validated.then_some(result)
    }

    pub(super) fn inline(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::CallExpression(call) = expr else { return };
        let Some(plan) = Self::plan_call(call, ctx) else { return };
        let span = call.span;
        let result = plan.expand(call, ctx);
        let result = PeepholeOptimizations::preserve_indirect_access_if_needed(span, result, ctx);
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
