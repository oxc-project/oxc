//! Multi-use helper inlining.
//! Each peephole pass validates declarations and revisits calls in source order.
//! A site can shrink on its own, or share the saving from removing a declaration
//! if every read was priced.

mod analysis;
mod arguments;
mod cost;
mod statements;
mod substitute;
mod temporaries;

use oxc_allocator::{ArenaHashMap, ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::*;
use oxc_ecmascript::{IsSimpleParameterList, side_effects::MayHaveSideEffectsContext};
use oxc_span::Span;
use oxc_str::Ident;
use oxc_syntax::{precedence::Precedence, reference::ReferenceFlags, symbol::SymbolId};

pub(super) use self::cost::InlineCost;
use self::{
    analysis::Analysis,
    arguments::{ArgumentMask, ArgumentPlan},
    cost::{Adjacent, CallSites, call_syntax, declaration_cost},
};
use super::PeepholeOptimizations;
use crate::{CompressOptionsUnused, TraverseCtx, generated::ancestor::Ancestor};

// NOINLINE protects the call itself. Replacing a PURE call can lose the
// annotation before dead-code elimination gets a chance to use it.
fn preserve_annotated_call(span: Span, pure: bool, ctx: &TraverseCtx<'_>) -> bool {
    ctx.state.is_no_inline(span) || (pure && ctx.annotations())
}

// Bound both the analysis of a rejected body and the depth of the recursive expansion.
const MAX_NODES: usize = 24;
const MAX_OPERANDS: usize = 16;

#[derive(Clone, Copy)]
enum ArgumentOrder {
    Direct,
    NeedsStorage { used: ArgumentMask },
    Check { used: ArgumentMask, eager: u8 },
}

struct CallPlan<'a> {
    body: &'a Expression<'a>,
    operands: &'a [Operand<'a>],
    arguments: ArgumentPlan,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source<'a> {
    Argument(u8),
    ParameterWrite(u8, ReferenceFlags),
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
    explicit_receiver: bool,
    method: Option<Ident<'a>>,
    syntax: usize,
    declaration_cost: usize,
    sites: CallSites,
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
    Unvalidated,
    AfterInitializer,
    Ready,
}

fn returned<'b, 'a>(body: &'b FunctionBody<'a>) -> Option<&'b Expression<'a>> {
    let [Statement::ReturnStatement(ret)] = body.statements.as_slice() else { return None };
    ret.argument.as_ref()
}

type Callers<'a> = ArenaHashMap<'a, SymbolId, ArenaVec<'a, (SymbolId, usize)>>;

impl<'a> InlineFunction<'a> {
    pub(super) fn inline_all_calls(&self) -> bool {
        self.sites.inline_all
    }

    pub(super) fn explicit_call_target<'b>(
        call: &'b CallExpression<'a>,
    ) -> Option<&'b IdentifierReference<'a>> {
        let Expression::StaticMemberExpression(member) = &call.callee else { return None };
        let Expression::Identifier(id) = &member.object else { return None };
        (!call.optional && !member.optional && member.property.name == "call").then_some(id)
    }

    pub(super) fn collect(
        stmts: &[Statement<'a>],
        ctx: &mut TraverseCtx<'a>,
    ) -> statements::StatementHelpers<'a> {
        let mut helpers = statements::StatementHelpers::new_in(ctx.allocator());
        if stmts.is_empty()
            || ctx.is_tree_shake_only()
            || !(ctx.parent().is_function_body() || ctx.parent().is_program())
            || PeepholeOptimizations::is_script_root_scope(ctx)
            || ctx.current_scope_flags().contains_direct_eval()
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
        {
            return helpers;
        }

        let mut callers = Callers::new_in(ctx.allocator());
        for (index, stmt) in stmts.iter().enumerate() {
            match stmt {
                Statement::FunctionDeclaration(f) if !f.r#async && !f.generator => {
                    if let Some(id) = &f.id
                        && let Some(value) = f.body.as_deref().and_then(returned)
                    {
                        Self::register(id, &f.params, value, false, None, &mut callers, ctx);
                    } else if let Some((symbol, helper)) = statements::candidate(index, f, ctx) {
                        helpers.insert(symbol, helper);
                    }
                }
                Statement::VariableDeclaration(decl) if !decl.kind.is_using() => {
                    for d in &decl.declarations {
                        let BindingPattern::BindingIdentifier(id) = &d.id else { continue };
                        if let Some(Expression::ObjectExpression(object)) = &d.init {
                            if let [ObjectPropertyKind::MethodProperty(method)] =
                                object.properties.as_slice()
                                && method.kind == ObjectMethodKind::Method
                                && let PropertyKey::StaticIdentifier(key) = &method.key
                                && !method.value.r#async
                                && !method.value.generator
                                && let Some(value) = method.value.body.as_deref().and_then(returned)
                                && PeepholeOptimizations::is_stable_binding(id.symbol_id(), ctx)
                            {
                                Self::register(
                                    id,
                                    &method.value.params,
                                    value,
                                    true,
                                    Some(key.name),
                                    &mut callers,
                                    ctx,
                                );
                            }
                            continue;
                        }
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
                            Self::register(id, params, value, true, None, &mut callers, ctx);
                        }
                    }
                }
                _ => {}
            }
        }
        if !callers.is_empty() {
            Self::resolve_forwarders(&mut callers, ctx);
        }
        helpers
    }

    fn eligible_binding(
        symbol: SymbolId,
        params: &FormalParameters<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        !ctx.state.symbols.usage(symbol).has_writes()
            && !ctx.state.symbols.is_implicitly_observable(symbol)
            && ctx.scoping().symbol_scope_id(symbol) == ctx.current_scope_id()
            && ctx.scoping().symbol_redeclarations(symbol).is_empty()
            && params.is_simple_parameter_list()
            && params.items.len() <= MAX_OPERANDS
    }

    fn register(
        id: &BindingIdentifier<'a>,
        params: &FormalParameters<'a>,
        value: &Expression<'a>,
        initializer: bool,
        method: Option<Ident<'a>>,
        callers: &mut Callers<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let symbol = id.symbol_id();
        let usage = ctx.state.symbols.usage(symbol);
        if (!usage.has_multiple_reads()
            && !ctx.state.symbols.inline_functions.contains_key(&symbol))
            || !Self::eligible_binding(symbol, params, ctx)
            || ctx.state.symbols.function_is_dead(symbol)
            || (!ctx.current_scope_flags().is_strict_mode()
                && PeepholeOptimizations::has_sloppy_alias_hazard(symbol, ctx))
        {
            return;
        }
        let explicit_receiver =
            !initializer && ctx.state.symbols.explicit_receivers.contains_key(&symbol);
        if explicit_receiver
            && (params.items.len() == MAX_OPERANDS
                || !PeepholeOptimizations::is_stable_binding(symbol, ctx))
        {
            return;
        }
        if !initializer
            && !explicit_receiver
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
            Analysis::new(Some(symbol), params, ctx.current_scope_flags().is_strict_mode());
        analysis.explicit_receiver = explicit_receiver;
        if analysis.record(value, Precedence::Lowest, ctx).is_none() {
            return;
        }
        let operands = &analysis.operands[..analysis.reads];
        // A later pass can drop a final parameter assignment (e.g. x += 1
        // becomes x + 1) and avoid the temporary entirely.
        if matches!(value, Expression::AssignmentExpression(_))
            && matches!(operands.first().map(|op| op.source), Some(Source::ParameterWrite(..)))
        {
            return;
        }
        let availability =
            if initializer { Availability::AfterInitializer } else { Availability::Ready };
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
                inline_all = plan.sites.inline_all;
            }
        }
        let plan = Self {
            // TODO: Share strings between same-arena clones to avoid copying names and raw literals.
            body: ctx.allocator().alloc(value.clone_in(ctx.allocator())),
            operands: ctx.allocator().alloc_slice_copy(operands),
            explicit_receiver,
            method,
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
            sites: CallSites::new(inline_all),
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
                            explicit_receiver: false,
                            method: None,
                            declaration_cost: declaration_cost(
                                params,
                                params,
                                syntax.min(call_syntax(params)),
                                false,
                            ),
                            availability: Availability::Ready,
                            identity: Identity::Unchecked,
                            sites: CallSites::default(),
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
            plan.availability = Availability::Unvalidated;
            if plan.identity == Identity::Unchecked {
                plan.identity = Identity::Safe;
            }
            if plan
                .sites
                .finish(|| scoping.get_resolved_reference_ids(symbol).len(), plan.declaration_cost)
            {
                revisit |= validated;
            }
        }
        if revisit {
            ctx.notice_change();
        }
    }

    fn captures_resolve(&self, ctx: &TraverseCtx<'a>) -> bool {
        let scoping = ctx.scoping();
        let scope = ctx.current_scope_id();
        self.operands.iter().all(|op| match op.source {
            Source::Argument(_) | Source::ParameterWrite(..) => true,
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
        let (id, property) = match &call.callee {
            Expression::Identifier(id) => (&**id, None),
            Expression::StaticMemberExpression(member) if !member.optional => {
                let Expression::Identifier(id) = &member.object else { return None };
                (&**id, Some(member.property.name))
            }
            _ => return None,
        };
        let symbol = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
        let plan = ctx.state.symbols.inline_functions.get(&symbol)?;
        let matches_target = if plan.explicit_receiver {
            property.is_some_and(|name| name == "call")
        } else {
            plan.method == property
        };
        if !matches_target
            || plan.identity == Identity::Preserve
            || plan.availability != Availability::Ready
            || call.optional
            || call.arguments.len() > MAX_OPERANDS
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
        let identity = !plan.captures
            && matches!(plan.body, Expression::Identifier(_) | Expression::ThisExpression(_));
        if identity
            && let Source::Argument(index) = plan.operands[0].source
            && let Some(arg) = call.arguments.get(usize::from(index))
            && PeepholeOptimizations::would_infer_argument_name(arg.to_expression(), ctx)
        {
            // Rewriting other calls can expose this anonymous argument to
            // NamedEvaluation through single-use inlining on the next pass.
            ctx.state.symbols.inline_functions.get_mut(&symbol).unwrap().identity =
                Identity::Preserve;
            return None;
        }
        let Some(arguments) = ArgumentPlan::direct(plan.order, plan.operands, &call.arguments, ctx)
        else {
            if ctx.options().unused != CompressOptionsUnused::Keep && plan.can_use_temporaries() {
                ctx.state.body_frames.last_mut().needs_inline_temps = true;
            }
            return None;
        };
        let defer_identity = identity
            && plan.identity == Identity::Unchecked
            && ctx.options().unused != CompressOptionsUnused::Keep;
        let result = CallPlan { body: plan.body, operands: plan.operands, arguments };
        let copies = plan.copy_cost(call)?;
        if !plan.sites.inline_all {
            let method = plan.method.is_some();
            let site = plan.site_cost(call, arguments, copies, ctx);
            if ctx.options().unused != CompressOptionsUnused::Keep {
                ctx.state.symbols.inline_functions.get_mut(&symbol).unwrap().sites.record(site);
            }
            // An escape could replace the method. Wait for a pass in which
            // every use was priced as a direct call to this exact property.
            if method || !site.shrinks() {
                return None;
            }
        }
        // A blocked sibling can keep the declaration alive even when this
        // identity call shrinks independently after the first full walk.
        if defer_identity {
            ctx.notice_change();
            return None;
        }
        Some(result)
    }

    pub(super) fn inline(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::CallExpression(call) = expr else { return };
        let Some(plan) = Self::plan_call(call, ctx) else { return };
        let span = call.span;
        let mut result = plan.expand(call, &[], ctx);
        PeepholeOptimizations::minimize_binary(&mut result, ctx);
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
