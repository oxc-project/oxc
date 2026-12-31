use oxc_allocator::ReplaceWith;
use oxc_ast::ast::*;
use oxc_syntax::identifier::is_identifier_name_patched;

use crate::{
    TraverseCtx,
    state::{FullMode, MinifierState, Mode},
};

use super::PeepholeOptimizations;

impl<'a, M: Mode> PeepholeOptimizations<M> {
    /// Converts property accesses from quoted string or bracket access syntax to dot or unquoted string
    /// syntax, where possible. Dot syntax is more compact.
    ///
    /// <https://github.com/google/closure-compiler/blob/v20240609/src/com/google/javascript/jscomp/ConvertToDottedProperties.java>
    ///
    /// `foo['bar']` -> `foo.bar`
    /// `foo?.['bar']` -> `foo?.bar`
    pub fn convert_to_dotted_properties(
        expr: &mut MemberExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let MemberExpression::ComputedMemberExpression(e) = expr else { return };
        let Expression::StringLiteral(s) = &e.expression else { return };
        let Some(value) = s.value.as_str() else { return };
        if is_identifier_name_patched(value) {
            let property = IdentifierName::new(s.span, value, ctx);
            expr.replace_with(|expr| {
                let MemberExpression::ComputedMemberExpression(e) = expr else { unreachable!() };
                let ComputedMemberExpression { span, object, optional, .. } = e.unbox();
                MemberExpression::new_static_member_expression(
                    span, object, property, optional, ctx,
                )
            });
            ctx.notice_change();
            return;
        }
        let v = value;
        if e.optional {
            return;
        }
        if let Some(n) =
            TraverseCtx::<MinifierState<'_, FullMode>>::string_to_equivalent_number_value(v)
        {
            let new_expr = Expression::new_numeric_literal(s.span, n, None, ctx);
            ctx.replace_expression(&mut e.expression, new_expr);
        }
    }
}
