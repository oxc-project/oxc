use oxc_ast::ast::*;
use oxc_formatter_core::Format;

use crate::{
    ast_nodes::{AstNode, AstNodes},
    format_args,
    formatter::{JsFormatter, prelude::*, separated::FormatSeparatedIter},
    options::TrailingSeparator,
    print::semicolon::write_trailing_comments_inside_parens,
    write,
};

use super::FormatWrite;

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, SequenceExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let format_inner = format_with(|f| {
            let mut expressions = FormatSeparatedIter::new(self.expressions().iter(), ",")
                .with_trailing_separator(TrailingSeparator::Disallowed);

            write!(f, [expressions.next(), line_suffix_boundary()]);

            let rest = format_once(|f| {
                write!(f, soft_line_break_or_space());
                f.join_with(format_args!(line_suffix_boundary(), soft_line_break_or_space()))
                    .entries(expressions);
            });

            if matches!(self.parent(), AstNodes::ForStatement(_))
                || matches!(self.parent(), AstNodes::ExpressionStatement(_))
            {
                write!(f, [indent(&rest)]);
            } else {
                rest.fmt(f);
            }

            // Print the comments before the closing paren inside the group,
            // so they stay on the last expression's line.
            write_trailing_comments_inside_parens(f, self.parent(), self.span.end);
        });

        // For arrow bodies, own the `soft_block_indent` so the break decision is made
        // at the opening `(`, not at the already-indented column inside it. The arrow
        // body handler skips its own indent to defer to this group.
        // A unary's argument indents inside its parentheses too:
        // ```js
        // !(
        //   a,
        //   b
        // );
        // ```
        if matches!(
            self.parent(),
            AstNodes::ArrowFunctionExpression(_) | AstNodes::UnaryExpression(_)
        ) {
            write!(f, group(&soft_block_indent(&format_inner)));
        } else {
            write!(f, group(&format_inner));
        }
    }
}
