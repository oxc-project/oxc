mod arguments;

use oxc_ast::ast::*;
use oxc_span::GetSpan;

use crate::{
    ast_nodes::AstNode,
    formatter::prelude::*,
    parentheses::NeedsParentheses,
    print::semicolon::kept_parens_content_end,
    utils::{
        call_expression::{callee_opener, is_test_call_expression},
        format_node_without_trailing_comments::{
            FormatNodeWithoutTrailingComments, format_content_without_comments_after,
        },
        member_chain::MemberChain,
        statement_body::{FormatBeforeOpener, write_comments_before_opener},
        tailwindcss::tailwind_context_for_callee,
    },
    write,
};
use arguments::{is_simple_module_import, is_verbatim_multiline_template_sole_arg};

use super::FormatWrite;

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, CallExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let callee = self.callee();
        let type_arguments = self.type_arguments();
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
                write!(
                    f,
                    [
                        FormatCalleeBeforeOpener(&callee, callee_opener(self)),
                        self.optional.then_some("?."),
                        type_arguments.as_ref().map(|node| FormatBeforeOpener(node, b'('))
                    ]
                );
                write!(f, arguments);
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
        if let Some(type_arguments) = self.type_arguments() {
            write!(f, FormatCalleeBeforeOpener(&self.callee(), b'<'));
            if f.comments().has_character_in_range(type_arguments.span.end, self.span.end, b'(') {
                write!(f, FormatBeforeOpener(&type_arguments, b'('));
            } else {
                // `new A<T>`
                write!(f, type_arguments);
            }
        } else if self.arguments.is_empty()
            && !f.comments().has_character_in_range(self.callee.span().end, self.span.end, b'(')
        {
            // `new A` or `new (A)`
            write!(f, [self.callee()]);
        } else {
            write!(f, [FormatCalleeBeforeOpener(&self.callee(), b'(')]);
        }
        write!(f, self.arguments());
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

/// A callee, then the comments before its `opener` (as `FormatBeforeOpener` does),
/// bounded past a source pair the callee re-prints with block comments inside, which it prints there ([`kept_parens_content_end`]).
pub struct FormatCalleeBeforeOpener<'a, 'b>(pub &'b AstNode<'b, 'a, Expression<'a>>, pub u8);

impl<'a> Format<'a, JsFormatContext<'a>> for FormatCalleeBeforeOpener<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // The common case, no comment in the whole call
        if !f.comments().has_comment_before(self.0.parent().span().end) {
            return write!(f, self.0);
        }
        let end = kept_parens_content_end(self.0, f);
        if f.comments().has_trailing_suppression_comment(end) && self.0.needs_parentheses(f) {
            // The node prints it inside the parens it needs
            write!(f, self.0);
        } else if end == self.0.span().end {
            // No kept pair to print comments in: as everywhere else (a cast target, a suppression comment)
            write!(f, FormatNodeWithoutTrailingComments(self.0));
        } else {
            format_content_without_comments_after(self.0, end, f);
        }
        write_comments_before_opener(end, self.1, f);
    }
}
