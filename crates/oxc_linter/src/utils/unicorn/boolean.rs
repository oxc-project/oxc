use oxc_ast::{
    AstKind,
    ast::{Argument, CallExpression, ConditionalExpression, Expression},
};
use oxc_semantic::AstNode;
use oxc_span::GetSpan;
use oxc_syntax::operator::UnaryOperator;

use super::is_logical_expression;
use crate::{LintContext, ast_util::outermost_paren_parent};
pub fn is_logic_not(node: &AstKind) -> bool {
    matches!(node, AstKind::UnaryExpression(unary_expr) if unary_expr.operator == UnaryOperator::LogicalNot)
}
fn is_logic_not_argument<'a, 'b>(node: &'b AstNode<'a>, ctx: &'b LintContext<'a>) -> bool {
    let Some(parent) = outermost_paren_parent(node, ctx) else {
        return false;
    };
    is_logic_not(&parent.kind())
}
pub fn is_boolean_call(kind: &AstKind, ctx: &LintContext) -> bool {
    matches!(
        kind,
        AstKind::CallExpression(CallExpression {
            callee: Expression::Identifier(ident),
            arguments,
            optional: false,
            ..
        }) if ident.name == "Boolean"
            && arguments.len() == 1
            && !arguments[0].is_spread()
            && ctx.is_reference_to_global_variable(ident)
    )
}
pub fn is_boolean_call_argument<'a, 'b>(node: &'b AstNode<'a>, ctx: &'b LintContext<'a>) -> bool {
    let Some(parent) = outermost_paren_parent(node, ctx) else {
        return false;
    };
    let AstKind::CallExpression(call) = parent.kind() else {
        return false;
    };
    is_boolean_call(&parent.kind(), ctx)
        && call
            .arguments
            .first()
            .and_then(Argument::as_expression)
            .is_some_and(|arg| arg.without_parentheses().span() == node.kind().span())
}

pub fn is_boolean_node<'a, 'b>(node: &'b AstNode<'a>, ctx: &'b LintContext<'a>) -> bool {
    let kind = node.kind();

    if is_logic_not(&kind)
        || is_logic_not_argument(node, ctx)
        || is_boolean_call(&kind, ctx)
        || is_boolean_call_argument(node, ctx)
    {
        return true;
    }

    let Some(parent) = outermost_paren_parent(node, ctx) else {
        return false;
    };

    match parent.kind() {
        AstKind::IfStatement(stmt) => {
            return stmt.test.without_parentheses().span() == kind.span();
        }
        AstKind::WhileStatement(stmt) => {
            return stmt.test.without_parentheses().span() == kind.span();
        }
        AstKind::DoWhileStatement(stmt) => {
            return stmt.test.without_parentheses().span() == kind.span();
        }
        AstKind::ForStatement(stmt) => {
            return stmt
                .test
                .as_ref()
                .is_some_and(|test| test.without_parentheses().span() == kind.span());
        }
        AstKind::ConditionalExpression(ConditionalExpression {
            test: conditional_test, ..
        }) => {
            let expr_span = conditional_test.get_inner_expression().without_parentheses().span();
            return expr_span == kind.span();
        }
        _ => {}
    }

    if is_logical_expression(parent) {
        return is_boolean_node(parent, ctx);
    }

    false
}

pub fn get_boolean_ancestor<'a, 'b>(
    node: &'b AstNode<'a>,
    ctx: &'b LintContext<'a>,
    // (node, is_negative)
) -> (&'b AstNode<'a>, bool) {
    let mut is_negative = false;
    let mut cur = node;
    loop {
        if let Some(parent) = outermost_paren_parent(cur, ctx) {
            let kind = parent.kind();
            if is_logic_not(&kind) {
                is_negative = !is_negative;
                cur = parent;
                continue;
            }
            if is_boolean_call_argument(cur, ctx) {
                cur = parent;
                continue;
            }
            break;
        }
        break;
    }
    (cur, is_negative)
}
