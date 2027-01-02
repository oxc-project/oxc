mod arguments;

pub use arguments::broken_arguments;

use oxc_ast::ast::*;
use oxc_span::GetSpan;

use crate::{
    ast_nodes::AstNode,
    formatter::prelude::*,
    utils::{
        call_expression::{callee_opener, is_test_call_expression},
        format_node_without_trailing_comments::{
            FormatExpressionWithoutTrailingComments, FormatNodeWithoutTrailingComments,
        },
        member_chain::MemberChain,
        statement_body::write_tail_behind_opener_comments,
        tailwindcss::tailwind_context_for_callee,
    },
    write,
};
use arguments::{is_simple_module_import, is_verbatim_multiline_template_sole_arg};

use super::FormatWrite;

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, CallExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let callee = self.callee();
        let arguments = self.arguments();

        // For nested non-Tailwind calls inside a Tailwind context, hide the context
        // to prevent sorting strings and templates inside the nested call's arguments.
        // (e.g., `classNames("a", x.includes("\n") ? "b" : "c")` - don't sort "\n")
        // A Tailwind call pushes its own context, around its arguments only
        let hides_tailwind_ctx = f.context().tailwind_context().is_some()
            && tailwind_context_for_callee(&self.callee, f).is_none();
        if hides_tailwind_ctx {
            f.context_mut().hide_tailwind_context();
        }

        // NOTE: Read before the arguments push the Tailwind context,
        // so a Tailwind call with a multiline template it collapses stays out of `MemberChain`,
        // which would break the chain on the template's line breaks in the source
        if callee.is_member_expression()
            && !is_verbatim_multiline_template_sole_arg(arguments.as_slice(), Some(self), f)
            && !is_simple_module_import(&self.arguments(), f.comments())
            && !is_test_call_expression(self, f.comments())
        {
            MemberChain::from_call_expression(self, f).fmt(f);
        } else {
            let format_inner = format_with(|f| {
                let tail = format_with(|f| write_call_tail(self, f));
                write_callee_and_tail(&callee, callee_opener(self), &tail, f);
            });
            if matches!(callee.as_ref(), Expression::CallExpression(_)) {
                write!(f, [group(&format_inner)]);
            } else {
                write!(f, [format_inner]);
            }
        }

        if hides_tailwind_ctx {
            f.context_mut().pop_tailwind_context();
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, NewExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["new", space()]);
        let type_arguments = self.type_arguments();
        // Not in `new A`, `new (A)` or `new A<T>`. Only asked with a comment to place
        let has_parens = |end: u32, f: &JsFormatter<'_, 'a>| {
            f.comments().has_comment_before(self.span.end)
                && (!self.arguments.is_empty()
                    || f.comments().has_character_in_range(end, self.span.end, b'('))
        };
        let arguments = self.arguments();
        if let Some(type_arguments) = &type_arguments {
            let tail = format_with(|f| {
                if has_parens(type_arguments.span.end, f) {
                    write!(f, FormatNodeWithoutTrailingComments(type_arguments));
                    let end = type_arguments.span.end;
                    write_tail_behind_opener_comments(end, b'(', &arguments, f);
                } else {
                    write!(f, [type_arguments, arguments]);
                }
            });
            write_callee_and_tail(&self.callee(), b'<', &tail, f);
        } else if has_parens(self.callee.span().end, f) {
            write_callee_and_tail(&self.callee(), b'(', &arguments, f);
        } else {
            write!(f, [self.callee(), arguments]);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ImportExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["import"]);
        if let Some(phase) = &self.phase() {
            write!(f, [".", phase.as_str()]);
        }

        // Use the same logic as CallExpression arguments formatting
        let arguments = self.arguments(f.allocator());
        write!(f, arguments);
    }
}

/// Writes a call behind its callee: `?.<T>(...)`.
pub fn write_call_tail<'a>(
    call: &AstNode<'_, 'a, CallExpression<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    write!(f, call.optional().then_some("?."));
    let arguments = call.arguments();
    if let Some(type_arguments) = &call.type_arguments() {
        write!(f, FormatNodeWithoutTrailingComments(type_arguments));
        write_tail_behind_opener_comments(type_arguments.span.end, b'(', &arguments, f);
    } else {
        write!(f, arguments);
    }
}

/// Writes a callee ([`FormatExpressionWithoutTrailingComments`]), then its `tail`, starting with `opener`, and the comments before it.
pub fn write_callee_and_tail<'a>(
    callee: &AstNode<'_, 'a, Expression<'a>>,
    opener: u8,
    tail: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    // The common case, no comment in the whole parent
    if !f.comments().has_comment_before(callee.parent().span().end) {
        return write!(f, [callee, tail]);
    }
    write!(f, FormatExpressionWithoutTrailingComments(callee));
    write_tail_behind_opener_comments(callee.span().end, opener, tail, f);
}
