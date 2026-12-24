use oxc_allocator::TakeIn;
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_semantic::{ScopeId, Scoping};
use oxc_span::GetSpan;

use crate::{TraverseCtx, traverse_context::as_direct_eval_call};

use super::PeepholeOptimizations;

impl<'a> PeepholeOptimizations {
    /// `mangleFor`: <https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_ast/js_parser.go#L9801>
    pub fn minimize_for_statement(for_stmt: &mut ForStatement<'a>, ctx: &mut TraverseCtx<'a>) {
        let mut first = &for_stmt.body;
        if let Statement::BlockStatement(block_stmt) = first {
            if let Some(b) = ctx.rows.read(block_stmt).body.first() {
                first = b;
            } else {
                return;
            }
        }

        let Statement::IfStatement(if_stmt) = first else {
            return;
        };

        // "for (;;) if (x) break;" => "for (; !x;) ;"
        // "for (; a;) if (x) break;" => "for (; a && !x;) ;"
        // "for (;;) if (x) break; else y();" => "for (; !x;) y();"
        // "for (; a;) if (x) break; else y();" => "for (; a && !x;) y();"
        // "for (;;) if (x) y(); else break;" => "for (; x;) y();"
        // "for (; a;) if (x) y(); else break;" => "for (; a && x;) y();"
        let (negate, kept_branch) = if let Some(Statement::BreakStatement(break_stmt)) =
            if_stmt.consequent.get_one_child()
        {
            if break_stmt.label.is_some() {
                return;
            }
            (true, if_stmt.alternate.as_ref())
        } else if let Some(Statement::BreakStatement(break_stmt)) =
            if_stmt.alternate.as_ref().and_then(Statement::get_one_child)
        {
            if break_stmt.label.is_some() {
                return;
            }
            (false, Some(&if_stmt.consequent))
        } else {
            return;
        };

        // In `if (save(() => x)) break; let x = i`, the closure can read `x` after
        // initialization. Moving the condition to the header loses that binding.
        if let Statement::BlockStatement(block) = &for_stmt.body
            && !ctx.scoping().get_bindings(block.scope_id()).is_empty()
        {
            let mut finder = FindBodyBinding {
                scoping: ctx.scoping(),
                scope_id: block.scope_id(),
                found: false,
            };
            finder.visit_expression(&if_stmt.test);
            if finder.found {
                return;
            }
        }

        // Annex B gives a direct function declaration in an `if` branch an implicit scope.
        if !ctx.current_scope_flags().is_strict_mode()
            && kept_branch.is_some_and(Self::statement_has_function_declaration)
        {
            return;
        }

        let span = for_stmt.body.span();
        let (first, body) = match for_stmt.body.take_in(ctx) {
            Statement::BlockStatement(mut block_stmt) => (
                block_stmt.body.get_mut(0).unwrap().take_in(ctx),
                Some(Statement::BlockStatement(block_stmt)),
            ),
            stmt => (stmt, None),
        };

        let Statement::IfStatement(if_stmt) = first else { unreachable!() };
        let IfStatement { test, consequent, alternate, .. } = if_stmt.unbox();
        let (expr, replacement) = if negate {
            (Self::minimize_not(test.span(), test, ctx, true), alternate)
        } else {
            (test, Some(consequent))
        };

        if let Some(left) = for_stmt.test.take() {
            for_stmt.test = Some(Self::join_with_left_associative_op(
                left.span(),
                LogicalOperator::And,
                left,
                expr,
                ctx,
            ));
        } else {
            for_stmt.test = Some(expr);
        }

        let new_body = Self::drop_first_statement(span, body, replacement, ctx);
        ctx.replace_statement(&mut for_stmt.body, new_body);
    }

    fn statement_has_function_declaration(stmt: &Statement<'a>) -> bool {
        match stmt {
            Statement::FunctionDeclaration(_) => true,
            Statement::LabeledStatement(label) => {
                Self::statement_has_function_declaration(&label.body)
            }
            _ => false,
        }
    }

    fn drop_first_statement(
        span: Span,
        body: Option<Statement<'a>>,
        replace: Option<Statement<'a>>,
        ctx: &TraverseCtx<'a>,
    ) -> Statement<'a> {
        match body {
            Some(Statement::BlockStatement(mut block_stmt)) if !block_stmt.body.is_empty() => {
                if let Some(replace) = replace {
                    block_stmt.body[0] = replace;
                } else if block_stmt.body.len() == 2
                    && !Self::statement_cares_about_scope(&block_stmt.body[1])
                {
                    return block_stmt.body.pop().unwrap();
                } else {
                    block_stmt.body.remove(0);
                }
                Statement::BlockStatement(block_stmt)
            }
            _ => replace.unwrap_or_else(|| Statement::new_empty_statement(span, ctx)),
        }
    }
}

struct FindBodyBinding<'s> {
    scoping: &'s Scoping,
    scope_id: ScopeId,
    found: bool,
}

impl<'a> VisitJs<'a> for FindBodyBinding<'_> {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if as_direct_eval_call(call).is_some() {
            self.found = true;
        } else if !self.found {
            walk_js::walk_call_expression(self, call);
        }
    }

    fn visit_identifier_reference(&mut self, id: &IdentifierReference<'a>) {
        if !self.found
            && let Some(symbol_id) = self.scoping.get_reference(id.reference_id()).symbol_id()
        {
            self.found = self.scoping.symbol_scope_id(symbol_id) == self.scope_id;
        }
    }
}
