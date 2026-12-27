//! Preserve the receiver when lowering a chain used as a callee.

use oxc_allocator::ReplaceWith;
use oxc_ast::ast::*;
use oxc_semantic::{ScopeFlags, ScopeId};
use oxc_span::SPAN;
use oxc_str::static_ident;
use oxc_traverse::Ancestor;

use crate::{
    context::TraverseCtx,
    utils::ast_builder::{create_assignment, create_member_callee},
};

use super::var_declarations::VarDeclarationsStore;

pub fn is_chain_callee(ctx: &TraverseCtx<'_>) -> bool {
    matches!(
        ctx.ancestors().find(|ancestor| !ancestor.is_parenthesized_expression()),
        Some(Ancestor::CallExpressionCallee(_) | Ancestor::TaggedTemplateExpressionTag(_))
    )
}

/// Bind the intrinsic call so non-callable values are checked after their arguments.
pub fn bind_member_receiver<'a>(
    mut member: MemberExpression<'a>,
    ctx: &mut TraverseCtx<'a>,
) -> Expression<'a> {
    let object = member.object_mut().get_inner_expression_mut();
    let receiver = if matches!(object, Expression::Super(_) | Expression::ThisExpression(_)) {
        Expression::new_this_expression(SPAN, ctx)
    } else {
        let binding = VarDeclarationsStore::create_uid_var_based_on_node(object, ctx);
        object.replace_with(|object| create_assignment(&binding, object, SPAN, ctx));
        binding.create_read_expression(ctx)
    };

    bind_call_receiver(Expression::from(member), receiver, ctx.current_scope_id(), ctx)
}

/// Bind the intrinsic call without accessing a possibly missing or overridden
/// `bind` property on the callee.
pub fn bind_call_receiver<'a>(
    callee: Expression<'a>,
    receiver: Expression<'a>,
    parent_scope_id: ScopeId,
    ctx: &mut TraverseCtx<'a>,
) -> Expression<'a> {
    let scope_id =
        ctx.create_child_scope(parent_scope_id, ScopeFlags::Arrow | ScopeFlags::Function);
    let params =
        FormalParameters::boxed(SPAN, FormalParameterKind::ArrowFormalParameters, [], None, ctx);
    let body = FunctionBody::boxed(SPAN, [], [], ctx);
    let function = Expression::new_arrow_function_expression_with_scope_id_and_pure_and_pife(
        SPAN,
        false,
        None,
        params,
        None,
        ArrowFunctionBody::FunctionBody(body),
        scope_id,
        false,
        false,
        ctx,
    );
    let intrinsic_call = create_member_callee(function, static_ident!("call"), SPAN, ctx);
    let bind = create_member_callee(intrinsic_call, static_ident!("bind"), SPAN, ctx);
    let arguments = [Argument::from(callee), Argument::from(receiver)];
    Expression::new_call_expression(SPAN, bind, None, arguments, false, ctx)
}
