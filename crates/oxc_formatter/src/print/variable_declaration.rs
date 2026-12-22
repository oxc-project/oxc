use oxc_allocator::ArenaVec;
use oxc_ast::{Comment, ast::*};
use oxc_formatter_core::Format;
use oxc_span::GetSpan;

use crate::formatter::TopLevelSemicolons;
use crate::print::semicolon::{FormatContentWithSemicolon, right_edge_leaf_end};
use crate::utils::assignment_like::AssignmentLike;
use crate::{
    ast_nodes::{AstNode, AstNodes},
    format_args,
    formatter::{JsFormatContext, JsFormatter, prelude::*, separated::FormatSeparatedIter},
    options::TrailingSeparator,
    write,
};

use super::FormatWrite;

/// Whether the declaration is a `for`/`for-in`/`for-of` head,
/// terminated by the head itself (the head-vs-body test is by span: a declaration can also be the body).
/// Everywhere else the declaration terminates itself, including `export const ...`,
/// whose `ExportDeclaration` prints no semicolon of its own (see its `FormatWrite` implementation).
fn is_for_head_declaration(decl: &AstNode<'_, '_, VariableDeclaration<'_>>) -> bool {
    match decl.parent() {
        AstNodes::ForStatement(stmt) => {
            stmt.init.as_ref().is_some_and(|init| init.span() == decl.span())
        }
        AstNodes::ForInStatement(stmt) => stmt.left.span() == decl.span(),
        AstNodes::ForOfStatement(stmt) => stmt.left.span() == decl.span(),
        _ => false,
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, VariableDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // An embedded program may omit it (`TopLevelSemicolons::Omitted`)
        let semicolon = !is_for_head_declaration(self)
            && f.context().top_level_semicolons() != TopLevelSemicolons::Omitted(self.span);

        if self.declare() {
            write!(f, ["declare", space()]);
        }

        let declarations = self.declarations();
        let format_declarations = format_with(|f| {
            if semicolon {
                let last_declarator = declarations.iter().last();
                let declarations_end = last_declarator.map_or(self.span().end, |d| d.span().end);
                let content_end = last_declarator
                    .as_ref()
                    .and_then(|declarator| {
                        declarator.init().map(|init| right_edge_leaf_end(&init, f))
                    })
                    .unwrap_or(declarations_end);
                write!(
                    f,
                    FormatContentWithSemicolon::new(&declarations, content_end, self.span().end)
                );
            } else {
                write!(f, declarations);
            }
        });
        let own_line = has_own_line_comment_after_keyword(&declarations, f);
        write!(
            f,
            group(&format_args!(
                self.kind().as_str(),
                (!own_line).then_some(space()),
                format_declarations
            ))
        );
    }
}

/// Whether an own-line comment follows the keyword of a declaration outside a `for` head.
/// It keeps the break before it, so the declarators start on the next line (`var` + break + `/* c */` + break + `a = 1`):
/// on the keyword's line, the next pass joins `a` to it.
fn has_own_line_comment_after_keyword<'a>(
    declarations: &AstNode<'_, 'a, ArenaVec<'a, VariableDeclarator<'a>>>,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    let is_for_head = matches!(declarations.parent(), AstNodes::VariableDeclaration(decl) if is_for_head_declaration(decl));
    !is_for_head
        && declarations.iter().next().is_some_and(|first| {
            f.context()
                .comments()
                .comments_before(first.span().start)
                .first()
                .is_some_and(Comment::preceded_by_newline)
        })
}

impl<'a> Format<'a, JsFormatContext<'a>> for AstNode<'_, 'a, ArenaVec<'a, VariableDeclarator<'a>>> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let length = self.len();

        let is_parent_for_loop = matches!(
            self.grand_parent(),
            AstNodes::ForStatement(_) | AstNodes::ForInStatement(_) | AstNodes::ForOfStatement(_)
        );

        let has_any_initializer = self.iter().any(|declarator| declarator.init().is_some());

        let format_separator = format_with(|f| {
            if !is_parent_for_loop && has_any_initializer {
                write!(f, hard_line_break());
            } else {
                write!(f, soft_line_break_or_space());
            }
        });

        let mut declarators = FormatSeparatedIter::new(self.iter(), ",")
            .with_trailing_separator(TrailingSeparator::Disallowed);

        // `VariableDeclaration` always has at least one declarator.
        let first_declarator = declarators.next().unwrap();

        if length == 1 && !f.comments().has_comment_before(first_declarator.span().start) {
            return if first_declarator.init.is_none()
                && f.comments()
                    .has_comment_in_range(first_declarator.span.end, self.parent().span().end)
            {
                write!(f, indent(&first_declarator));
            } else {
                write!(f, &first_declarator);
            };
        }

        let own_line = has_own_line_comment_after_keyword(self, f);
        write!(
            f,
            indent(&format_once(|f| {
                if own_line {
                    write!(f, hard_line_break());
                }
                write!(f, first_declarator);

                if length > 1 {
                    write!(f, format_separator);
                }

                f.join_with(format_separator).entries(declarators);
            }))
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, VariableDeclarator<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        AssignmentLike::VariableDeclarator(self).fmt(f);
    }
}
