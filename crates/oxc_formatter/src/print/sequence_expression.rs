use oxc_ast::ast::*;
use oxc_formatter_core::Format;

use crate::{
    ast_nodes::{AstNode, AstNodes},
    format_args,
    formatter::{JsFormatter, prelude::*, separated::FormatSeparatedIter},
    options::TrailingSeparator,
    parentheses::NeedsParentheses,
    print::semicolon::{
        write_comments_inside_source_parens, write_trailing_comments_inside_parens,
    },
    write,
};

use super::FormatWrite;

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, SequenceExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let parent = self.parent();
        // A statement indents the rest only, a block of the parentheses has indented it already
        let is_statement = matches!(parent, AstNodes::ExpressionStatement(_));
        let is_in_own_parens = !is_statement
            && self.needs_parentheses(f)
            && !f.comments().is_in_paren_block(self.span);

        let format_inner = format_with(|f| {
            let mut expressions = FormatSeparatedIter::new(self.expressions().iter(), ",")
                .with_trailing_separator(TrailingSeparator::Disallowed);

            write!(f, [expressions.next(), line_suffix_boundary()]);

            let rest = format_once(|f| {
                write!(f, soft_line_break_or_space());
                f.join_with(format_args!(line_suffix_boundary(), soft_line_break_or_space()))
                    .entries(expressions);
            });

            if is_statement || matches!(parent, AstNodes::ForStatement(_)) {
                write!(f, [indent(&rest)]);
            } else {
                rest.fmt(f);
            }

            // Print the comments before the closing paren inside the group,
            // so they stay on the last expression's line.
            write_trailing_comments_inside_parens(f, parent, self.span.end);
            if is_in_own_parens {
                write_comments_inside_source_parens(self.span, parent, f);
            }
        });

        // Own the `soft_block_indent` inside the parentheses, an arrow's around its body too,
        // so the break decision is made at the opening `(`, not at the already-indented column inside it:
        // ```js
        // !(
        //   a,
        //   b
        // );
        // ```
        if is_in_own_parens || matches!(parent, AstNodes::ArrowFunctionExpression(_)) {
            write!(f, group(&soft_block_indent(&format_inner)));
        } else {
            write!(f, group(&format_inner));
        }
    }
}
