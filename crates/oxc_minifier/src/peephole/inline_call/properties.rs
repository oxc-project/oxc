use rustc_hash::FxHashMap;

use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::*;
use oxc_ecmascript::IsSimpleParameterList;
use oxc_str::Ident;
use oxc_syntax::{operator::AssignmentOperator, precedence::Precedence, symbol::SymbolId};

use super::{
    Analysis, ArgumentOrder, ArgumentPlan, CallPlan, MAX_NODES, Operand, Source,
    function_initializer, preserve_annotated_call,
};
use crate::{CompressOptionsUnused, TraverseCtx, symbol_value::FreshValueKind};

pub struct PropertyHelpers<'a>(FxHashMap<Ident<'a>, Option<Helper<'a>>>);

struct Helper<'a> {
    body: &'a Expression<'a>,
    operands: &'a [Operand<'a>],
    order: ArgumentOrder,
    arity: usize,
}

pub(super) fn collect<'a>(symbol: SymbolId, rest: &[Statement<'a>], ctx: &mut TraverseCtx<'a>) {
    let usage = ctx.state.symbols.usage(symbol);
    if !usage.has_multiple_reads()
        || usage.has_writes()
        || !usage.has_single_read_outside_member_writes()
        || !ctx.current_scope_flags().is_strict_mode()
        || ctx.options().unused == CompressOptionsUnused::Keep
        || ctx.state.symbols.is_implicitly_observable(symbol)
    {
        return;
    }
    // Account for every reference except one. If that reference is a direct call,
    // the object cannot escape. Contiguous function assignments leave no opportunity
    // for user code to observe a partially initialized object.
    let Some(writes) = rest.get(..usage.live_count() - 1) else { return };
    let mut helpers = FxHashMap::default();
    for stmt in writes {
        let Statement::ExpressionStatement(stmt) = stmt else { return };
        let Expression::AssignmentExpression(assign) = &stmt.expression else { return };
        let AssignmentTarget::StaticMemberExpression(member) = &assign.left else { return };
        let Expression::Identifier(id) = &member.object else { return };
        let name = member.property.name;
        if assign.operator != AssignmentOperator::Assign
            || ctx.scoping().get_reference(id.reference_id()).symbol_id() != Some(symbol)
            || name == "__proto__"
            || helpers.contains_key(&name)
        {
            return;
        }
        let Some((params, value)) = function_initializer(&assign.right) else { return };
        helpers.insert(name, value.and_then(|body| Helper::new(params, body, ctx)));
    }
    if helpers.values().any(Option::is_some) {
        ctx.state.symbols.property_helpers.insert(symbol, PropertyHelpers(helpers));
    }
}

impl<'a> Helper<'a> {
    fn new(
        params: &FormalParameters<'a>,
        body: &Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Self> {
        if !params.is_simple_parameter_list() || params.items.len() > MAX_NODES {
            return None;
        }
        let mut analysis = Analysis::new(None, params, true);
        analysis.record(body, Precedence::Lowest, ctx)?;
        // Captures require scope checks at the call site. Returning a parameter
        // directly can give an anonymous argument a new inferred name.
        if analysis.arguments != analysis.reads || body.is_identifier_reference() {
            return None;
        }
        Some(Self {
            body: ctx.allocator().alloc(body.clone_in(ctx.allocator())),
            operands: ctx.allocator().alloc_slice_copy(&analysis.operands[..analysis.reads]),
            order: analysis.argument_order(),
            arity: params.items.len(),
        })
    }
}

pub(super) fn plan_call<'a>(
    member: &StaticMemberExpression<'a>,
    call: &CallExpression<'a>,
    ctx: &TraverseCtx<'a>,
) -> Option<CallPlan<'a>> {
    if ctx.state.symbols.property_helpers.is_empty() || member.optional || call.optional {
        return None;
    }
    let Expression::Identifier(id) = &member.object else { return None };
    let symbol = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
    let helpers = ctx.state.symbols.property_helpers.get(&symbol)?;
    let helper = helpers.0.get(&member.property.name)?.as_ref()?;
    if ctx.state.symbols.value(symbol)?.kind != FreshValueKind::Object
        || call.arguments.len() != helper.arity
        || call.arguments.iter().any(Argument::is_spread)
        || preserve_annotated_call(call.span, call.pure, ctx)
    {
        return None;
    }
    let arguments = ArgumentPlan::direct(helper.order, helper.operands, &call.arguments, ctx)?;
    // Duplicating a large literal can cost more than removing the whole object.
    for operand in helper.operands {
        if operand.copy
            && let Source::Argument(index) = operand.source
            && !matches!(call.arguments[usize::from(index)], Argument::Identifier(_))
        {
            return None;
        }
    }
    Some(CallPlan { body: helper.body, operands: helper.operands, arguments })
}
