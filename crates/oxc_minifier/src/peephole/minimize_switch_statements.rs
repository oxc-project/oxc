use super::{FindVarOrTaggedTemplate, PeepholeOptimizations, minimize_statements::FindNestedJump};
use crate::keep_var::KeepVar;
use crate::{TraverseCtx, is_terminated::IsTerminated};
use oxc_allocator::{ArenaVec, TakeIn};
use oxc_ast::ast::{BinaryOperator, Expression, Statement, SwitchCase, SwitchStatement};
use oxc_ast_visit::VisitJs;
use oxc_ecmascript::{constant_evaluation::ConstantEvaluation, side_effects::MayHaveSideEffects};
use oxc_span::{ContentEq, SPAN};

impl<'a> PeepholeOptimizations {
    /// Empties a terminated case body that matches the next non-empty body, so the
    /// case falls through to it instead. Bodies that declare `var`s or top-level
    /// bindings, or contain tagged templates, are left in place.
    ///
    /// `case 1: f(); break; case 2: f(); break;` => `case 1: case 2: f(); break;`
    pub fn merge_identical_switch_cases(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let Statement::SwitchStatement(switch_stmt) = stmt else { return };
        let cases = &mut switch_stmt.cases;
        let Some(last_body_index) = cases.iter().rposition(|case| !case.consequent.is_empty())
        else {
            return;
        };

        let mut next_body_index = last_body_index;
        for index in (0..last_body_index).rev() {
            let body = &cases[index].consequent;
            if body.is_empty() {
                continue;
            }
            let next = &cases[next_body_index].consequent;
            // Falling off the end of the last body exits the switch like a trailing `break`.
            let (body_stmts, next_stmts) = if next_body_index == last_body_index {
                (Self::without_trailing_break(body), Self::without_trailing_break(next))
            } else {
                (&body[..], &next[..])
            };

            if body.is_terminated()
                && !body.iter().any(Self::statement_cares_about_scope)
                && Self::statements_content_eq(body_stmts, next_stmts)
                && !FindVarOrTaggedTemplate::in_statements(body)
            {
                for dropped in cases[index].consequent.drain(..) {
                    ctx.drop_statement(&dropped);
                }
            } else {
                next_body_index = index;
            }
        }
    }

    fn without_trailing_break<'s>(stmts: &'s [Statement<'a>]) -> &'s [Statement<'a>] {
        match stmts.split_last() {
            Some((Statement::BreakStatement(break_stmt), rest)) if break_stmt.label.is_none() => {
                rest
            }
            _ => stmts,
        }
    }

    /// Lower a small exhaustive switch to one return so expression inlining
    /// can substitute its discriminant. Literal comparisons cannot change the
    /// binding between reads, even if a selected return has side effects.
    pub fn fold_switch_returns(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let Statement::SwitchStatement(switch) = stmt else { return };
        let Some((default, cases)) = switch.cases.split_last() else { return };
        if !(2..=4).contains(&cases.len())
            || !default.is_default_case()
            || !ctx.current_scope_flags().is_strict_mode()
            || !cases.iter().all(|case| case.test.as_ref().is_some_and(Expression::is_literal))
            || !switch.cases.iter().all(|case| {
                matches!(case.consequent.as_slice(),
                [Statement::ReturnStatement(ret)] if ret.argument.is_some())
            })
        {
            return;
        }
        let Expression::Identifier(id) = &switch.discriminant else { return };
        let Some(symbol) = ctx.scoping().get_reference(id.reference_id()).symbol_id() else {
            return;
        };
        if !Self::is_initialized_local(symbol, ctx) {
            return;
        }
        let (span, name) = (id.span, id.name);
        ctx.replace_statement_with(stmt, |stmt, ctx| {
            let Statement::SwitchStatement(switch) = stmt else { unreachable!() };
            let scope = switch.scope_id();
            let SwitchStatement { span: body_span, discriminant, mut cases, .. } = switch.unbox();
            let mut default = cases.pop().unwrap();
            let Statement::ReturnStatement(ret) = &mut default.consequent[0] else {
                unreachable!()
            };
            let mut result = ret.argument.take().unwrap();
            let mut first = Some(discriminant);
            while let Some(mut case) = cases.pop() {
                let Statement::ReturnStatement(value) = case.consequent.pop().unwrap() else {
                    unreachable!()
                };
                let left = if cases.is_empty() {
                    first.take().unwrap()
                } else {
                    ctx.new_read_identifier(span, name, Some(symbol))
                };
                let test = Expression::new_binary_expression(
                    case.span,
                    left,
                    BinaryOperator::StrictEquality,
                    case.test.unwrap(),
                    ctx,
                );
                result = Expression::new_conditional_expression(
                    case.span,
                    test,
                    value.unbox().argument.unwrap(),
                    result,
                    ctx,
                );
            }
            ret.argument = Some(result);
            Statement::new_block_statement_with_scope_id(body_span, default.consequent, scope, ctx)
        });
    }

    /// Lowers a switch with one case and a default to an `if` statement when
    /// the first clause cannot fall through and neither clause declares a
    /// switch-scoped binding.
    ///
    /// `switch (a) { case 1: b(); break; default: c() }` => `if (a === 1) { b(); } else { c(); }`
    pub fn fold_switch_with_default_to_if(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let Statement::SwitchStatement(switch_stmt) = stmt else { return };
        if ctx.parent().is_labeled_statement() {
            return;
        }
        let [first, second] = switch_stmt.cases.as_slice() else { return };
        let default_is_first = match (first.is_default_case(), second.is_default_case()) {
            (true, false) => true,
            (false, true) => false,
            _ => return,
        };
        if !first.consequent.is_terminated()
            || [first, second].into_iter().any(|case| {
                let consequent = Self::without_trailing_break(&case.consequent);
                consequent.iter().any(Self::statement_cares_about_scope)
                    || FindNestedJump::has_unlabelled_break(consequent)
            })
        {
            return;
        }

        ctx.replace_statement_with(stmt, |stmt, ctx| {
            let Statement::SwitchStatement(switch_stmt) = stmt else { unreachable!() };
            let scope_id = switch_stmt.scope_id();
            let SwitchStatement { span, discriminant, mut cases, .. } = switch_stmt.unbox();
            let mut second = cases.pop().unwrap();
            let mut first = cases.pop().unwrap();
            for case in [&mut first, &mut second] {
                if matches!(
                    case.consequent.last(),
                    Some(Statement::BreakStatement(break_stmt)) if break_stmt.label.is_none()
                ) {
                    ctx.drop_statement(&case.consequent.pop().unwrap());
                }
            }
            let (case, default) = if default_is_first { (second, first) } else { (first, second) };

            let test = Expression::new_binary_expression(
                SPAN,
                discriminant,
                BinaryOperator::StrictEquality,
                case.test.unwrap(),
                ctx,
            );
            let consequent = Statement::new_block_statement_with_scope_id(
                case.span,
                case.consequent,
                scope_id,
                ctx,
            );
            let alternate = if default.consequent.is_empty() {
                None
            } else {
                let flags = ctx.scoping().scope_flags(scope_id);
                let alternate_scope_id =
                    ctx.insert_scope_below_statements(&default.consequent, flags);
                Some(Statement::new_block_statement_with_scope_id(
                    default.span,
                    default.consequent,
                    alternate_scope_id,
                    ctx,
                ))
            };
            Statement::new_if_statement(span, test, consequent, alternate, ctx)
        });
    }

    fn statements_content_eq(left: &[Statement<'a>], right: &[Statement<'a>]) -> bool {
        left.len() == right.len()
            && left.iter().zip(right).all(|(left, right)| left.content_eq(right))
    }

    /// A group of labels ending in just `break` behaves like a miss if nothing falls
    /// into it and no later test can match the same value or have side effects.
    fn drop_break_only_switch_cases(
        cases: &mut ArenaVec<'a, SwitchCase<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if cases.iter().any(SwitchCase::is_default_case) {
            return;
        }

        let is_break_only = |case: &SwitchCase<'_>| {
            matches!(
                case.consequent.as_slice(),
                [Statement::BreakStatement(b)] if b.label.is_none()
            )
        };
        let mut start = cases.len() - 1;
        while let Some(end) = cases[..start].iter().rposition(is_break_only) {
            let previous = cases[..end].iter().rposition(|case| !case.consequent.is_empty());
            start = previous.map_or(0, |i| i + 1);
            if previous.is_some_and(|i| !cases[i].consequent.is_terminated()) {
                continue;
            }

            if !cases[start..]
                .iter()
                .all(|case| case.test.as_ref().is_some_and(Self::is_pure_primitive_literal))
            {
                break;
            }
            let later = &cases[end + 1..];
            if cases[start..=end].iter().any(|case| {
                let Some(value) = case.test.evaluate_value(ctx) else { return true };
                later
                    .iter()
                    .any(|case| case.test.evaluate_value(ctx).is_none_or(|other| other == value))
            }) {
                continue;
            }
            for case in cases.drain(start..=end) {
                ctx.drop_switch_case(&case);
            }
        }
    }

    /// Drops cases that cannot run for the chosen discriminant while preserving any
    /// observable case tests and hoisted `var` bindings.
    pub fn drop_unreachable_switch_cases(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let Statement::SwitchStatement(switch_stmt) = stmt else { return };
        if switch_stmt.cases.len() <= 1 {
            return;
        }

        if switch_stmt
            .cases
            .iter()
            .any(|case| case.consequent.iter().any(Self::statement_cares_about_scope))
        {
            // preserve any potential TDZ issues
            return;
        }

        let Some(discriminant) = switch_stmt.discriminant.evaluate_value(ctx) else {
            Self::drop_break_only_switch_cases(&mut switch_stmt.cases, ctx);
            return;
        };

        let mut default_index = None;
        let mut matched_index = None;
        for (index, case) in switch_stmt.cases.iter().enumerate() {
            let Some(test) = &case.test else {
                default_index = Some(index);
                continue;
            };
            let Some(test_value) = test.evaluate_value(ctx) else {
                return;
            };

            // ECMAScript comparison semantics for switch matching (NaN/-0 aware).
            if discriminant == test_value {
                matched_index = Some(index);
                break;
            }
        }

        let mut kept_tests = ArenaVec::new_in(ctx);
        let mut keep_var = KeepVar::new();
        let mut selected_case = None;

        let Some(entry_index) = matched_index.or(default_index) else {
            // no body runs; retain observable tests.
            for (index, mut case) in switch_stmt.cases.drain(..).enumerate() {
                if let Some(test) = case.test.take()
                    && (index == 0 || test.may_have_side_effects(ctx))
                {
                    kept_tests.push(test);
                }
                keep_var.visit_switch_case(&case);
                ctx.drop_switch_case(&case);
                case.consequent.truncate(0);
                if index == 0 {
                    // retained test case.
                    selected_case = Some(case);
                }
            }

            let mut selected_case = selected_case.unwrap();
            selected_case.test = Some(Self::make_sequence_expression(kept_tests, ctx));
            if let Some(var_decl) = keep_var.get_variable_declaration_statement(ctx) {
                selected_case.consequent.push(var_decl);
            }
            switch_stmt.cases.push(selected_case);
            return;
        };

        let is_default_entry = matched_index.is_none();
        // fallthrough ends at termination.
        let fallthrough_end = switch_stmt.cases[entry_index..]
            .iter()
            .position(|case| case.consequent.is_terminated())
            .map_or(switch_stmt.cases.len(), |index| entry_index + index + 1);

        for (index, mut case) in switch_stmt.cases.take_in(ctx).into_iter().enumerate() {
            // tests evaluated before entering the body.
            let keep_test = index == entry_index
                || (is_default_entry || index < entry_index)
                    && case.test.may_have_side_effects(ctx);

            if keep_test && let Some(test) = case.test.take() {
                kept_tests.push(test);
            }

            if index == entry_index {
                // retained case
                selected_case = Some(case);
            } else if index >= entry_index && index < fallthrough_end {
                // same live fallthrough path
                selected_case.as_mut().unwrap().consequent.extend(case.consequent.drain(..));
                ctx.drop_switch_case(&case);
            } else {
                // keep only hoisted `var`s.
                keep_var.visit_switch_case(&case);
                ctx.drop_switch_case(&case);
            }
        }

        let mut selected_case = selected_case.unwrap();

        if !kept_tests.is_empty() {
            let test_expr = Self::make_sequence_expression(kept_tests, ctx);
            if is_default_entry {
                // old tests run before the default body.
                selected_case
                    .consequent
                    .insert(0, Statement::new_expression_statement(SPAN, test_expr, ctx));
            } else {
                selected_case.test = Some(test_expr);
            }
        }
        if let Some(var_decl) = keep_var.get_variable_declaration_statement(ctx) {
            selected_case.consequent.push(var_decl);
        }
        switch_stmt.cases = ArenaVec::from_value_in(selected_case, ctx);
    }

    fn make_sequence_expression(
        mut expressions: ArenaVec<'a, Expression<'a>>,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        if expressions.len() == 1 {
            expressions.pop().unwrap()
        } else {
            Expression::new_sequence_expression(SPAN, expressions, ctx)
        }
    }
}
