use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_semantic::{ScopeId, Scoping};
use oxc_span::GetSpan;

use crate::{
    TraverseCtx,
    state::{MinifierState, Mode},
    traverse_context::as_direct_eval_call,
};

use super::PeepholeOptimizations;

impl<'a, M: Mode> PeepholeOptimizations<M> {
    /// `mangleFor`: <https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_ast/js_parser.go#L9801>
    pub fn minimize_for_statement(
        for_stmt: &mut ForStatement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let mut first = &for_stmt.body;
        if let Statement::BlockStatement(block_stmt) = first {
            if let Some(b) = block_stmt.body.first() {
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

        let keep_branch = kept_branch.is_some();
        let mut fold = |first: Statement<'a>, ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>| {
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

            replacement
        };

        if let Statement::BlockStatement(block) = &mut for_stmt.body {
            if keep_branch {
                ctx.replace_statement_with(&mut block.body[0], |first, ctx| {
                    fold(first, ctx).unwrap()
                });
            } else {
                let first = block.body.remove(0);
                fold(first, ctx);
                if block.body.len() == 1 && !Self::statement_cares_about_scope(&block.body[0]) {
                    let only = block.body.pop().unwrap();
                    ctx.replace_statement(&mut for_stmt.body, only);
                } else {
                    ctx.notice_change();
                }
            }
        } else {
            ctx.replace_statement_with(&mut for_stmt.body, |first, ctx| {
                let span = first.span();
                fold(first, ctx).unwrap_or_else(|| Statement::new_empty_statement(span, ctx))
            });
        }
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
