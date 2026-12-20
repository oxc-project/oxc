use oxc_allocator::TakeIn;
use oxc_ast::ast::*;

use oxc_semantic::ScopeFlags;
use oxc_span::GetSpan;

use crate::TraverseCtx;

use super::PeepholeOptimizations;

impl<'a> PeepholeOptimizations {
    /// `MangleIf`: <https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_parser/js_parser.go#L9860>
    pub fn try_minimize_if(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let Statement::IfStatement(_) = stmt else { return };
        if Self::try_fold_conditional_var_declaration(stmt, ctx) {
            return;
        }
        let Statement::IfStatement(if_stmt) = stmt else { unreachable!() };
        let id = if_stmt.node_id();
        let expression_statement = |span, expr, ctx: &TraverseCtx<'a>| {
            let replacement = Statement::new_expression_statement(span, expr, ctx);
            replacement.set_node_id(id);
            replacement
        };

        // Flip empty consequent so the rest of the function can assume consequent is non-empty.
        if Self::is_statement_empty(&if_stmt.consequent) {
            if if_stmt.alternate.is_none() {
                // `if (a) {}` => `a;`
                Self::fold_empty_if(stmt, ctx);
                return;
            }
            let new_consequent = if_stmt.alternate.take().unwrap();

            if let Statement::ExpressionStatement(expr_stmt) = new_consequent {
                ctx.replace_statement_with(stmt, |stmt, ctx| {
                    let Statement::IfStatement(if_stmt) = stmt else { unreachable!() };
                    let IfStatement { test, span, .. } = if_stmt.unbox();
                    let (op, a) = if Self::has_negated_result(&test) {
                        // `if (!a); else b();` => `a && b();`
                        (LogicalOperator::And, Self::minimize_not(span, test, ctx, true))
                    } else {
                        // `if (a); else b();` => `a || b();`
                        (LogicalOperator::Or, test)
                    };
                    let b = expr_stmt.unbox().expression;
                    let expr = Self::join_with_left_associative_op(span, op, a, b, ctx);
                    expression_statement(span, expr, ctx)
                });
                return;
            }

            // `if (!a) {} else x;` => `if (a) x;`
            // `if (a)  {} else x;` => `if (!a) x;`
            ctx.replace_expression_with(&mut if_stmt.test, |old, ctx| {
                Self::minimize_not(old.span(), old, ctx, true)
            });
            ctx.replace_statement(&mut if_stmt.consequent, new_consequent);
        }

        // Consequent is non-empty from here on.

        if let Some(alternate) = &if_stmt.alternate {
            if matches!(&if_stmt.consequent, Statement::ExpressionStatement(_)) {
                if matches!(alternate, Statement::ExpressionStatement(_)) {
                    // `if (a) b(); else c();` => `a ? b() : c();`
                    ctx.replace_statement_with(stmt, |stmt, ctx| {
                        let Statement::IfStatement(if_stmt) = stmt else { unreachable!() };
                        let IfStatement { test, consequent, alternate, span, .. } = if_stmt.unbox();
                        let Statement::ExpressionStatement(a) = consequent else { unreachable!() };
                        let Statement::ExpressionStatement(b) = alternate.unwrap() else {
                            unreachable!()
                        };
                        let a = a.unbox().expression;
                        let b = b.unbox().expression;
                        let expr = Self::minimize_conditional(span, test, a, b, ctx);
                        expression_statement(span, expr, ctx)
                    });
                    return;
                }
            } else {
                // Normalize: move the `!` out of the test by swapping branches.
                // Avoid swapping when alternate is an `if` — that risks a worse chain.
                // `if (!a) return b; else return c;` => `if (a) return c; else return b;`
                if !matches!(alternate, Statement::IfStatement(_))
                    && let Expression::UnaryExpression(unary_expr) = &if_stmt.test
                    && unary_expr.operator.is_not()
                {
                    ctx.replace_expression_with(&mut if_stmt.test, Self::unwrap_unary);
                    let if_mut = if_stmt.as_mut();
                    let Some(alternate) = &mut if_mut.alternate else { unreachable!() };
                    std::mem::swap(&mut if_mut.consequent, alternate);
                }
            }
        } else if matches!(&if_stmt.consequent, Statement::ExpressionStatement(_)) {
            ctx.replace_statement_with(stmt, |stmt, ctx| {
                let Statement::IfStatement(if_stmt) = stmt else { unreachable!() };
                let IfStatement { test, consequent, span, .. } = if_stmt.unbox();
                let Statement::ExpressionStatement(b) = consequent else { unreachable!() };
                let (op, a) = if Self::has_negated_result(&test) {
                    // `if (!a) b();` => `a || b();`
                    (LogicalOperator::Or, Self::minimize_not(span, test, ctx, true))
                } else {
                    // `if (a)  b();` => `a && b();`
                    (LogicalOperator::And, test)
                };
                let b = b.unbox().expression;
                let expr = Self::join_with_left_associative_op(span, op, a, b, ctx);
                expression_statement(span, expr, ctx)
            });
            return;
        } else if let Statement::IfStatement(if2_stmt) = &mut if_stmt.consequent
            && if2_stmt.alternate.is_none()
        {
            // `if (a) if (b) x;` => `if (a && b) x;`
            let IfStatement { test, consequent, .. } = if2_stmt.take_in(ctx);
            ctx.replace_expression_with(&mut if_stmt.test, |a, ctx| {
                Self::join_with_left_associative_op(test.span(), LogicalOperator::And, a, test, ctx)
            });
            ctx.replace_statement(&mut if_stmt.consequent, consequent);
        }

        Self::wrap_to_avoid_ambiguous_else(if_stmt, ctx);
    }

    fn try_fold_conditional_var_declaration(
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        let Statement::IfStatement(if_stmt) = stmt else { return false };
        let Some(alternate) = &if_stmt.alternate else { return false };

        let ((
            Statement::VariableDeclaration(declaration),
            Statement::ExpressionStatement(assignment),
        )
        | (
            Statement::ExpressionStatement(assignment),
            Statement::VariableDeclaration(declaration),
        )) = (&if_stmt.consequent, alternate)
        else {
            return false;
        };
        if declaration.kind != VariableDeclarationKind::Var
            || declaration.declare
            || declaration.declarations.len() != 1
        {
            return false;
        }
        let declarator = &declaration.declarations[0];
        let BindingPattern::BindingIdentifier(binding) = &declarator.id else { return false };
        let Some(declaration_init) = &declarator.init else { return false };
        if declaration_init.is_anonymous_function_definition() {
            return false;
        }
        let Expression::AssignmentExpression(assignment) = &assignment.expression else {
            return false;
        };
        if assignment.operator != AssignmentOperator::Assign {
            return false;
        }
        let AssignmentTarget::AssignmentTargetIdentifier(target) = &assignment.left else {
            return false;
        };
        let binding_symbol = binding.symbol_id();
        let target_symbol = ctx.scoping().get_reference(target.reference_id()).symbol_id();
        if target_symbol != Some(binding_symbol) {
            return false;
        }
        if assignment.right.is_anonymous_function_definition() {
            return false;
        }

        ctx.replace_statement_with(stmt, |old, ctx| {
            let Statement::IfStatement(if_stmt) = old else { unreachable!() };
            let IfStatement { test, consequent, alternate, span, .. } = if_stmt.unbox();
            let declaration_is_consequent =
                matches!(&consequent, Statement::VariableDeclaration(_));
            let ((
                Statement::VariableDeclaration(declaration),
                Statement::ExpressionStatement(assignment),
            )
            | (
                Statement::ExpressionStatement(assignment),
                Statement::VariableDeclaration(declaration),
            )) = (consequent, alternate.unwrap())
            else {
                unreachable!();
            };
            let declaration = declaration.unbox();
            let mut declarator = declaration.declarations.into_iter().next().unwrap();
            let assignment = assignment.unbox();
            let Expression::AssignmentExpression(assignment) = assignment.expression else {
                unreachable!()
            };
            let assignment = assignment.unbox();
            let AssignmentExpression { left, right, span: assignment_span, .. } = assignment;
            let dropped_assignment = Expression::new_assignment_expression(
                assignment_span,
                AssignmentOperator::Assign,
                left,
                Expression::new_void_0(assignment_span, ctx),
                ctx,
            );
            ctx.drop_expression(&dropped_assignment);
            let assignment_value = right;
            let declaration_value = declarator.init.take().unwrap();
            let (consequent, alternate) = if declaration_is_consequent {
                (declaration_value, assignment_value)
            } else {
                (assignment_value, declaration_value)
            };
            declarator.init =
                Some(Self::minimize_conditional(span, test, consequent, alternate, ctx));
            Statement::new_variable_declaration(
                span,
                VariableDeclarationKind::Var,
                [declarator],
                false,
                ctx,
            )
        });
        true
    }

    /// Wrap to avoid ambiguous else.
    /// `if (foo) if (bar) baz else quaz` ->  `if (foo) { if (bar) baz else quaz }`
    fn wrap_to_avoid_ambiguous_else(if_stmt: &mut IfStatement<'a>, ctx: &mut TraverseCtx<'a>) {
        if let Statement::IfStatement(if2) = &if_stmt.consequent
            && if2.alternate.is_some()
        {
            let scope_id = ctx.create_child_scope_of_current(ScopeFlags::empty());
            ctx.replace_statement_with(&mut if_stmt.consequent, |e, ctx| {
                Statement::new_block_statement_with_scope_id(e.span(), [e], scope_id, ctx)
            });
        }
    }
}
