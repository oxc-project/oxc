use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use oxc_ast::{
    AstKind,
    ast::{
        ArrowFunctionExpression, Expression, ParenthesizedExpression, ReturnStatement, Statement,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::BinaryOperator;

use crate::{
    AstNode,
    ast_util::next_token,
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::{Rule, TupleRuleConfig},
};

fn expected_block_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Expected block statement surrounding arrow body.")
        .with_help("Surround the arrow body with braces and use a return statement.")
        .with_label(span)
}

fn unexpected_block_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unexpected block statement surrounding arrow body.")
        .with_help("Move the returned value to be immediately after the `=>`.")
        .with_label(span)
}

fn unexpected_empty_block_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unexpected empty block statement surrounding arrow body.")
        .with_help("Put a value of `undefined` immediately after the `=>`.")
        .with_label(span)
}

/// Diagnostic that is emitted when we don't have a specific help message to provide
fn unexpected_block_with_unknown_help_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unexpected block statement surrounding arrow body.").with_label(span)
}

#[derive(Debug, Default, PartialEq, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum Mode {
    /// Enforces no braces where they can be omitted (default).
    #[default]
    AsNeeded,
    /// Enforces braces around the function body.
    Always,
    /// Enforces no braces around the function body (constrains arrow functions to the role of returning an expression).
    Never,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct ArrowBodyStyle(
    /// Controls when braces are required around arrow function bodies.
    Mode,
    /// Additional options for the `as-needed` mode.
    ArrowBodyStyleConfig,
);

#[derive(Debug, Default, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct ArrowBodyStyleConfig {
    /// Requires braces and an explicit return for object literals. This option only applies when
    /// the first option is `"as-needed"`.
    require_return_for_object_literal: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule can enforce or disallow the use of braces around arrow function body.
    /// Arrow functions can use either:
    /// - a block body `() => { ... }`
    /// - or a concise body `() => expression` with an implicit return.
    ///
    /// ### Why is this bad?
    ///
    /// Inconsistent use of block vs. concise bodies makes code harder to read.
    /// Concise bodies are limited to a single expression, whose value is implicitly returned.
    ///
    /// ### Examples
    ///
    /// #### `"never"`
    ///
    /// Examples of **incorrect** code for this rule with the `never` option:
    /// ```js
    /// /* arrow-body-style: ["error", "never"] */
    ///
    /// /* ✘ Bad: */
    /// const foo = () => {
    ///     return 0;
    /// };
    /// ```
    ///
    /// Examples of **correct** code for this rule with the `never` option:
    /// ```js
    /// /* arrow-body-style: ["error", "never"] */
    ///
    /// /* ✔ Good: */
    /// const foo = () => 0;
    /// const bar = () => ({ foo: 0 });
    /// ```
    ///
    /// #### `"always"`
    ///
    /// Examples of **incorrect** code for this rule with the `always` option:
    /// ```js
    /// /* arrow-body-style: ["error", "always"] */
    ///
    /// /* ✘ Bad: */
    /// const foo = () => 0;
    /// ```
    ///
    /// Examples of **correct** code for this rule with the `always` option:
    /// ```js
    /// /* arrow-body-style: ["error", "always"] */
    ///
    /// /* ✔ Good: */
    /// const foo = () => {
    ///     return 0;
    /// };
    /// ```
    ///
    /// #### `"as-needed"` (default)
    ///
    /// Examples of **incorrect** code for this rule with the `as-needed` option:
    /// ```js
    /// /* arrow-body-style: ["error", "as-needed"] */
    ///
    /// /* ✘ Bad: */
    /// const foo = () => {
    ///     return 0;
    /// };
    /// ```
    ///
    /// Examples of **correct** code for this rule with the `as-needed` option:
    /// ```js
    /// /* arrow-body-style: ["error", "as-needed"] */
    ///
    /// /* ✔ Good: */
    /// const foo1 = () => 0;
    ///
    /// const foo2 = (retv, name) => {
    ///     retv[name] = true;
    ///     return retv;
    /// };
    ///
    /// const foo3 = () => {
    ///     bar();
    /// };
    /// ```
    ///
    /// #### `"as-needed"` with `requireReturnForObjectLiteral`
    ///
    /// Examples of **incorrect** code for this rule with the `{ "requireReturnForObjectLiteral": true }` option:
    /// ```js
    /// /* arrow-body-style: ["error", "as-needed", { "requireReturnForObjectLiteral": true }] */
    ///
    /// /* ✘ Bad: */
    /// const foo = () => ({});
    /// const bar = () => ({ bar: 0 });
    /// ```
    ///
    /// Examples of **correct** code for this rule with the `{ "requireReturnForObjectLiteral": true }` option:
    /// ```js
    /// /* arrow-body-style: ["error", "as-needed", { "requireReturnForObjectLiteral": true }] */
    ///
    /// /* ✔ Good: */
    /// const foo = () => {};
    /// const bar = () => { return { bar: 0 }; };
    /// ```
    ArrowBodyStyle,
    eslint,
    style,
    fix,
    config = ArrowBodyStyle,
    version = "1.4.0",
    short_description = "Enforce consistent use of braces in arrow functions.",
);

impl Rule for ArrowBodyStyle {
    fn from_configuration(value: Value) -> Result<Self, serde_json::error::Error> {
        serde_json::from_value::<TupleRuleConfig<Self>>(value).map(TupleRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::ArrowFunctionExpression(arrow_func_expr) = node.kind() else {
            return;
        };

        if arrow_func_expr.is_expression() {
            self.run_for_arrow_expression(arrow_func_expr, ctx);
        } else {
            self.run_for_arrow_block(arrow_func_expr, node, ctx);
        }
    }
}

impl ArrowBodyStyle {
    /// Handle concise arrow body: `() => expr`
    /// Reports when `mode` is "always" or when `mode` is "as-needed" with
    /// `requireReturnForObjectLiteral` and the expression is an object literal.
    fn run_for_arrow_expression<'a>(
        &self,
        arrow_func_expr: &ArrowFunctionExpression<'a>,
        ctx: &LintContext<'a>,
    ) {
        let ArrowBodyStyle(mode, config) = self;
        let inner_expr = arrow_func_expr.get_expression().map(Expression::without_parentheses);

        let should_report = *mode == Mode::Always
            || (*mode == Mode::AsNeeded
                && config.require_return_for_object_literal
                && matches!(inner_expr, Some(Expression::ObjectExpression(_))));

        if !should_report {
            return;
        }

        ctx.diagnostic_with_fix(expected_block_diagnostic(arrow_func_expr.body.span()), |fixer| {
            Self::fix_concise_to_block(arrow_func_expr, fixer, ctx)
        });
    }

    /// Handle block arrow body: `() => { ... }`
    /// Reports when `mode` is "never" or when `mode` is "as-needed" and the body
    /// contains a single return statement (unless `requireReturnForObjectLiteral`
    /// is true and the returned value is an object literal).
    fn run_for_arrow_block<'a>(
        &self,
        arrow_func_expr: &ArrowFunctionExpression<'a>,
        node: &AstNode<'a>,
        ctx: &LintContext<'a>,
    ) {
        let ArrowBodyStyle(mode, _config) = &self;
        let body = arrow_func_expr.get_function_body().unwrap();

        match mode {
            Mode::Never => {
                // Mode::Never: report any block body
                if body.is_empty() {
                    // TODO: implement a fix for empty block bodies
                    ctx.diagnostic(unexpected_empty_block_diagnostic(body.span));
                    return;
                }

                // Check if we can fix (single return with argument)
                if body.directives.is_empty()
                    && body.statements.len() == 1
                    && let Statement::ReturnStatement(return_statement) = &body.statements[0]
                    && let Some(return_arg) = &return_statement.argument
                {
                    // Removing the braces can change ASI: `() => { return bar }\n(1)` becomes a call.
                    if Self::next_line_is_asi_hazard(arrow_func_expr, ctx) {
                        ctx.diagnostic(unexpected_block_diagnostic(body.span));
                        return;
                    }
                    ctx.diagnostic_with_fix(unexpected_block_diagnostic(body.span), |fixer| {
                        Self::fix_block_to_concise(
                            arrow_func_expr,
                            return_statement,
                            return_arg,
                            node,
                            fixer,
                            ctx,
                        )
                    });
                    return;
                }

                // Cannot auto-fix other cases
                ctx.diagnostic(unexpected_block_with_unknown_help_diagnostic(body.span));
            }
            Mode::AsNeeded if body.directives.is_empty() && body.statements.len() == 1 => {
                if let Statement::ReturnStatement(return_statement) = &body.statements[0] {
                    if self.1.require_return_for_object_literal
                        && matches!(
                            return_statement.argument.as_ref().map(Expression::without_parentheses),
                            Some(Expression::ObjectExpression(_))
                        )
                    {
                        return;
                    }

                    // Cannot fix if return has no argument (undefined return)
                    let Some(return_arg) = &return_statement.argument else {
                        // TODO: implement a fix for undefined return
                        ctx.diagnostic(unexpected_block_diagnostic(body.span));
                        return;
                    };

                    // Removing the braces can change ASI: `() => { return bar }\n(1)` becomes a call.
                    if Self::next_line_is_asi_hazard(arrow_func_expr, ctx) {
                        ctx.diagnostic(unexpected_block_diagnostic(body.span));
                        return;
                    }
                    ctx.diagnostic_with_fix(unexpected_block_diagnostic(body.span), |fixer| {
                        Self::fix_block_to_concise(
                            arrow_func_expr,
                            return_statement,
                            return_arg,
                            node,
                            fixer,
                            ctx,
                        )
                    });
                }
            }
            _ => {}
        }
    }

    /// True when the first non-whitespace byte after the arrow body starts a token that
    /// would continue the concise expression across a newline (ASI hazard).
    /// Mirrors ESLint's `hasASIProblem`: `( [ ` + - /`.
    fn next_line_is_asi_hazard<'a>(
        arrow_func_expr: &ArrowFunctionExpression<'a>,
        ctx: &LintContext<'a>,
    ) -> bool {
        let source = ctx.source_text().as_bytes();
        let mut i = arrow_func_expr.body.span().end as usize;
        let mut saw_newline = false;
        while i < source.len() {
            match source[i] {
                b' ' | b'\t' | b'\r' | 0x0c | 0x0b => i += 1,
                b'\n' => {
                    saw_newline = true;
                    i += 1;
                }
                b'/' if source.get(i + 1) == Some(&b'/') => {
                    i += 2;
                    while i < source.len() && source[i] != b'\n' {
                        i += 1;
                    }
                }
                b'/' if source.get(i + 1) == Some(&b'*') => {
                    i += 2;
                    while i + 1 < source.len() && !(source[i] == b'*' && source[i + 1] == b'/') {
                        if source[i] == b'\n' {
                            saw_newline = true;
                        }
                        i += 1;
                    }
                    i = (i + 2).min(source.len());
                }
                _ => break,
            }
        }
        if !saw_newline {
            return false;
        }
        matches!(source.get(i), Some(b'(' | b'[' | b'`' | b'+' | b'-' | b'/'))
    }

    /// Fix: Convert concise body to block body
    /// `() => expr` → `() => { return expr }`
    fn fix_concise_to_block<'a>(
        arrow_func_expr: &ArrowFunctionExpression<'a>,
        fixer: RuleFixer<'_, 'a>,
        ctx: &LintContext<'a>,
    ) -> RuleFix {
        let body = &arrow_func_expr.body;

        let Some(expr) = arrow_func_expr.get_expression() else {
            return fixer.noop();
        };

        // Only the parens around the object literal can be dropped; a type assertion wrapping it
        // must be kept: `() => ({ ... }) as T` → `() => { return { ... } as T }`
        if let Some(paren) = Self::leading_parenthesized_object(expr)
            && let object_span = paren.expression.without_parentheses().span()
            && !ctx.has_comments_between(Span::new(paren.span.start, object_span.start))
            && !ctx.has_comments_between(Span::new(object_span.end, paren.span.end))
        {
            let object_text = ctx.source_range(object_span);
            let rest_text = ctx.source_range(Span::new(paren.span.end, expr.span().end));
            return fixer.replace(body.span(), format!("{{return {object_text}{rest_text}}}"));
        }

        let expr_text = ctx.source_range(expr.span());
        fixer.replace(body.span(), format!("{{return {expr_text}}}"))
    }

    /// Find the parenthesized object literal a concise body starts with, looking through
    /// postfix TS wrappers: `({ ... })`, `({ ... }) as T`, `({ ... }) satisfies T`, `({ ... })!`
    fn leading_parenthesized_object<'b, 'a>(
        expr: &'b Expression<'a>,
    ) -> Option<&'b ParenthesizedExpression<'a>> {
        match expr {
            Expression::ParenthesizedExpression(paren) => {
                matches!(paren.expression.without_parentheses(), Expression::ObjectExpression(_))
                    .then_some(&**paren)
            }
            Expression::TSAsExpression(e) => Self::leading_parenthesized_object(&e.expression),
            Expression::TSSatisfiesExpression(e) => {
                Self::leading_parenthesized_object(&e.expression)
            }
            Expression::TSNonNullExpression(e) => Self::leading_parenthesized_object(&e.expression),
            _ => None,
        }
    }

    /// Fix: Convert block body to concise body
    /// `() => { return expr }` → `() => expr`
    fn fix_block_to_concise<'a>(
        arrow_func_expr: &ArrowFunctionExpression<'a>,
        return_statement: &ReturnStatement<'a>,
        return_arg: &Expression<'a>,
        node: &AstNode<'a>,
        fixer: RuleFixer<'_, 'a>,
        ctx: &LintContext<'a>,
    ) -> RuleFix {
        if next_token(arrow_func_expr.body.span().end, ctx)
            .is_some_and(|(_, c)| matches!(c, '(' | '[' | '/' | '`' | '+' | '-'))
        {
            return fixer.noop();
        }

        let inner_expr = return_arg.get_inner_expression();
        let is_already_parenthesized = matches!(return_arg, Expression::ParenthesizedExpression(_));

        // Bare object literal or expression starting with object needs parentheses
        // Sequence expressions need parentheses: `{ return a, b }` → `(a, b)`
        // Check if we need to wrap in parentheses for `in` operator in for-loop init
        let needs_parens = !is_already_parenthesized
            && (ctx.source_text().as_bytes()[inner_expr.span().start as usize] == b'{'
                || matches!(inner_expr, Expression::SequenceExpression(_))
                || Self::needs_parens_for_concise_body(return_arg, node, ctx));

        let has_return_semicolon =
            ctx.source_text().as_bytes()[(return_statement.span.end - 1) as usize] == b';';

        let mut fix = fixer
            .new_fix_with_capacity(if has_return_semicolon { 4 } else { 3 })
            .with_message("Convert block body to concise body");

        // Remove `return` and at most one following whitespace to preserve
        // existing spacing, while keeping comments like `return/* comment */1` intact.
        let source_text = ctx.source_text().as_bytes();
        let return_end = (return_statement.span.start + 6) as usize;
        let delete_len =
            if source_text.get(return_end).is_some_and(u8::is_ascii_whitespace) { 7 } else { 6 };
        fix.push(fixer.delete_range(Span::sized(return_statement.span.start, delete_len)));
        if has_return_semicolon {
            fix.push(fixer.delete_range(Span::sized(return_statement.span.end - 1, 1)));
        }
        fix.push(fixer.replace(
            Span::sized(arrow_func_expr.body.span().start, 1),
            if needs_parens { "(" } else { "" },
        ));
        fix.push(fixer.replace(
            Span::sized(arrow_func_expr.body.span().end - 1, 1),
            if needs_parens { ")" } else { "" },
        ));

        fix
    }

    /// Check if the expression needs parentheses when converting to concise body.
    /// This is needed when the expression contains the `in` operator and the
    /// arrow function is inside a for-loop initializer.
    fn needs_parens_for_concise_body<'a>(
        return_arg: &Expression<'a>,
        node: &AstNode<'a>,
        ctx: &LintContext<'a>,
    ) -> bool {
        if !Self::contains_in_operator(return_arg) {
            return false;
        }

        Self::is_inside_for_loop_init(node, ctx)
    }

    /// Recursively check if an expression contains the `in` binary operator
    fn contains_in_operator(expr: &Expression) -> bool {
        match expr.get_inner_expression() {
            Expression::BinaryExpression(bin) => {
                if bin.operator == BinaryOperator::In {
                    return true;
                }
                Self::contains_in_operator(&bin.left) || Self::contains_in_operator(&bin.right)
            }
            Expression::ConditionalExpression(cond) => {
                Self::contains_in_operator(&cond.test)
                    || Self::contains_in_operator(&cond.consequent)
                    || Self::contains_in_operator(&cond.alternate)
            }
            Expression::LogicalExpression(log) => {
                Self::contains_in_operator(&log.left) || Self::contains_in_operator(&log.right)
            }
            Expression::AssignmentExpression(assign) => Self::contains_in_operator(&assign.right),
            Expression::SequenceExpression(seq) => {
                seq.expressions.iter().any(Self::contains_in_operator)
            }
            _ => false,
        }
    }

    /// Check if the node is inside a for-loop initializer
    fn is_inside_for_loop_init<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) -> bool {
        for ancestor in ctx.nodes().ancestors(node.id()).skip(1) {
            match ancestor.kind() {
                AstKind::ForStatement(for_stmt) => {
                    if let Some(init) = &for_stmt.init
                        && let AstKind::ArrowFunctionExpression(arrow) = node.kind()
                        && init.span().contains_inclusive(arrow.span)
                    {
                        return true;
                    }
                    return false;
                }
                // Stop at function boundaries
                AstKind::Function(_)
                | AstKind::ArrowFunctionExpression(_)
                | AstKind::Program(_) => {
                    return false;
                }
                _ => {}
            }
        }
        false
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("var foo = () => {};", None),
        ("var foo = () => 0;", None),
        ("var addToB = (a) => { b =  b + a };", None),
        ("var foo = () => { /* do nothing */ };", None),
        (
            "var foo = () => {
              /* do nothing */
            };",
            None,
        ),
        (
            "var foo = (retv, name) => {
              retv[name] = true;
              return retv;
            };",
            None,
        ),
        ("var foo = () => ({});", None),
        ("var foo = () => bar();", None),
        ("var foo = () => { bar(); };", None),
        ("var foo = () => { b = a };", None),
        ("var foo = () => { bar: 1 };", None),
        ("var foo = () => { return 0; };", Some(serde_json::json!(["always"]))),
        ("var foo = () => { return bar(); };", Some(serde_json::json!(["always"]))),
        ("var foo = () => 0;", Some(serde_json::json!(["never"]))),
        ("var foo = () => ({ foo: 0 });", Some(serde_json::json!(["never"]))),
        (
            "var foo = () => {};",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => 0;",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var addToB = (a) => { b =  b + a };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { /* do nothing */ };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => {
             /* do nothing */
            };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = (retv, name) => {
            retv[name] = true;
            return retv;
            };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => bar();",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { bar(); };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return { bar: 0 }; };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return (({ bar: 0 })); };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (r#"var foo = () => { "use strict"; return 0; };"#, None),
    ];

    let fail = vec![
        (
            "const f = () => { return 0; }\n[1].forEach(log);",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "for (var foo = () => { return a in b ? bar : () => {} } ;;);",
            Some(serde_json::json!(["as-needed"])),
        ),
        ("a in b; for (var f = () => { return c };;);", Some(serde_json::json!(["as-needed"]))),
        ("for (a = b => { return c in d ? e : f } ;;);", Some(serde_json::json!(["as-needed"]))),
        ("for (var f = () => { return a };;);", Some(serde_json::json!(["as-needed"]))),
        ("for (var f;f = () => { return a };);", Some(serde_json::json!(["as-needed"]))),
        ("for (var f = () => { return a in c };;);", Some(serde_json::json!(["as-needed"]))),
        ("for (var f;f = () => { return a in c };);", Some(serde_json::json!(["as-needed"]))),
        ("for (;;){var f = () => { return a in c }}", Some(serde_json::json!(["as-needed"]))),
        ("for (a = b => { return c = d in e } ;;);", Some(serde_json::json!(["as-needed"]))),
        ("for (var a;;a = b => { return c = d in e } );", Some(serde_json::json!(["as-needed"]))),
        ("for (let a = (b, c, d) => { return vb && c in d; }; ;);", None),
        ("for (let a = (b, c, d) => { return v in b && c in d; }; ;);", None),
        ("function foo(){ for (let a = (b, c, d) => { return v in b && c in d; }; ;); }", None),
        ("for ( a = (b, c, d) => { return v in b && c in d; }; ;);", None),
        ("for ( a = (b) => { return (c in d) }; ;);", None),
        ("for (let a = (b, c, d) => { return vb in dd ; }; ;);", None),
        ("for (let a = (b, c, d) => { return vb in c in dd ; }; ;);", None),
        ("do{let a = () => {return f in ff}}while(true){}", None),
        ("do{for (let a = (b, c, d) => { return vb in c in dd ; }; ;);}while(true){}", None),
        ("scores.map(score => { return x in +(score / maxScore).toFixed(2)});", None),
        ("const fn = (a, b) => { return a + x in Number(b) };", None),
        ("var foo = () => 0", Some(serde_json::json!(["always"]))),
        ("var foo = () => 0;", Some(serde_json::json!(["always"]))),
        ("var foo = () => ({});", Some(serde_json::json!(["always"]))),
        ("var foo = () => (  {});", Some(serde_json::json!(["always"]))),
        ("(() => ({}))", Some(serde_json::json!(["always"]))),
        ("(() => ( {}))", Some(serde_json::json!(["always"]))),
        ("var foo = () => { return 0; };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => { return 0 };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => { return bar(); };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => {};", Some(serde_json::json!(["never"]))),
        (
            "var foo = () => {
            return 0;
            };",
            Some(serde_json::json!(["never"])),
        ),
        ("var foo = () => { return { bar: 0 }; };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => { return ({ bar: 0 }); };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => { return a, b }", None),
        (
            "var foo = () => { return };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return; };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return ( /* a */ {ok: true} /* b */ ) };",
            Some(serde_json::json!(["as-needed"])),
        ),
        ("var foo = () => { return '{' };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => { return { bar: 0 }.bar; };", Some(serde_json::json!(["as-needed"]))),
        (
            "var foo = (retv, name) => {
            retv[name] = true;
            return retv;
            };",
            Some(serde_json::json!(["never"])),
        ),
        ("var foo = () => { bar };", Some(serde_json::json!(["never"]))),
        (
            "var foo = () => { return 0; };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return bar(); };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => ({});",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => ({ bar: 0 });",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        ("var foo = () => (((((((5)))))));", Some(serde_json::json!(["always"]))),
        (
            "var foo = /* a */ ( /* b */ ) /* c */ => /* d */ { /* e */ return /* f */ 5 /* g */ ; /* h */ } /* i */ ;",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = /* a */ ( /* b */ ) /* c */ => /* d */ ( /* e */ 5 /* f */ ) /* g */ ;",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => {
            return bar;
            };",
            None,
        ),
        (
            "var foo = () => {
            return bar;};",
            None,
        ),
        (
            "var foo = () => {return bar;
            };",
            None,
        ),
        (
            "
                          var foo = () => {
                            return foo
                              .bar;
                          };
                        ",
            None,
        ),
        (
            "
                          var foo = () => {
                            return {
                              bar: 1,
                              baz: 2
                            };
                          };
                        ",
            None,
        ),
        ("var foo = () => ({foo: 1}).foo();", Some(serde_json::json!(["always"]))),
        ("var foo = () => ({foo: 1}.foo());", Some(serde_json::json!(["always"]))),
        ("var foo = () => ( {foo: 1} ).foo();", Some(serde_json::json!(["always"]))),
        (
            "
                          var foo = () => ({
                              bar: 1,
                              baz: 2
                            });
                        ",
            Some(serde_json::json!(["always"])),
        ),
        (
            "
                          parsedYears = _map(years, (year) => (
                              {
                                  index : year,
                                  title : splitYear(year)
                              }
                          ));
                        ",
            Some(serde_json::json!(["always"])),
        ),
        (
            "const createMarker = (color) => ({ latitude, longitude }, index) => {};",
            Some(serde_json::json!(["always"])),
        ),
        ("var foo = () => { return {a: 1}.b + c };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => { return {a: 1}.b && c };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => { return {a: 1}.b || c };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => { return {a: 1}.b ? c : d };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => { return {a: 1}.b + c && d };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => { return {a: 1}.b.c + d };", Some(serde_json::json!(["as-needed"]))),
        ("var foo = () => { return {a: 1}.b() + c };", Some(serde_json::json!(["as-needed"]))),
        (r#"var foo = () => { "use strict"; return 0; };"#, Some(serde_json::json!(["never"]))),
        (r#"var foo = () => { "use strict"; };"#, Some(serde_json::json!(["never"]))),
    ];

    let fix = vec![
        (
            "const f = () => { return 0; }\n[1].forEach(log);",
            "const f = () => { return 0; }\n[1].forEach(log);",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "const f = () => { return 0 }\n/* gap */ (x)",
            "const f = () => { return 0 }\n/* gap */ (x)",
            Some(serde_json::json!(["never"])),
        ),
        (
            "const f = () => { return {x: 1}?.x; };",
            "const f = () => ( {x: 1}?.x );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "const f = () => { return {a} = b; };",
            "const f = () => ( {a} = b );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "const f = () => (/* keep */ {});",
            "const f = () => {return (/* keep */ {})};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "const f = () => ({} /* keep */);",
            "const f = () => {return ({} /* keep */)};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "const f = () => ({ /* inner */ });",
            "const f = () => {return { /* inner */ }};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "for (var foo = () => { return a in b ? bar : () => {} } ;;);",
            "for (var foo = () => ( a in b ? bar : () => {} ) ;;);",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "a in b; for (var f = () => { return c };;);",
            "a in b; for (var f = () =>  c ;;);",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "for (a = b => { return c in d ? e : f } ;;);",
            "for (a = b => ( c in d ? e : f ) ;;);",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "for (var f = () => { return a };;);",
            "for (var f = () =>  a ;;);",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "for (var f;f = () => { return a };);",
            "for (var f;f = () =>  a ;);",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "for (var f = () => { return a in c };;);",
            "for (var f = () => ( a in c );;);",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "for (var f;f = () => { return a in c };);",
            "for (var f;f = () =>  a in c ;);",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "for (;;){var f = () => { return a in c }}",
            "for (;;){var f = () =>  a in c }",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "for (a = b => { return c = d in e } ;;);",
            "for (a = b => ( c = d in e ) ;;);",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "for (var a;;a = b => { return c = d in e } );",
            "for (var a;;a = b =>  c = d in e  );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "for (let a = (b, c, d) => { return vb && c in d; }; ;);",
            "for (let a = (b, c, d) => ( vb && c in d ); ;);",
            None,
        ),
        (
            "for (let a = (b, c, d) => { return v in b && c in d; }; ;);",
            "for (let a = (b, c, d) => ( v in b && c in d ); ;);",
            None,
        ),
        (
            "function foo(){ for (let a = (b, c, d) => { return v in b && c in d; }; ;); }",
            "function foo(){ for (let a = (b, c, d) => ( v in b && c in d ); ;); }",
            None,
        ),
        (
            "for ( a = (b, c, d) => { return v in b && c in d; }; ;);",
            "for ( a = (b, c, d) => ( v in b && c in d ); ;);",
            None,
        ),
        ("for ( a = (b) => { return (c in d) }; ;);", "for ( a = (b) =>  (c in d) ; ;);", None),
        (
            "for (let a = (b, c, d) => { return vb in dd ; }; ;);",
            "for (let a = (b, c, d) => ( vb in dd  ); ;);",
            None,
        ),
        (
            "for (let a = (b, c, d) => { return vb in c in dd ; }; ;);",
            "for (let a = (b, c, d) => ( vb in c in dd  ); ;);",
            None,
        ),
        (
            "do{let a = () => {return f in ff}}while(true){}",
            "do{let a = () => f in ff}while(true){}",
            None,
        ),
        (
            "do{for (let a = (b, c, d) => { return vb in c in dd ; }; ;);}while(true){}",
            "do{for (let a = (b, c, d) => ( vb in c in dd  ); ;);}while(true){}",
            None,
        ),
        (
            "scores.map(score => { return x in +(score / maxScore).toFixed(2)});",
            "scores.map(score =>  x in +(score / maxScore).toFixed(2));",
            None,
        ),
        (
            "const fn = (a, b) => { return a + x in Number(b) };",
            "const fn = (a, b) =>  a + x in Number(b) ;",
            None,
        ),
        ("var foo = () => 0", "var foo = () => {return 0}", Some(serde_json::json!(["always"]))),
        ("var foo = () => 0;", "var foo = () => {return 0};", Some(serde_json::json!(["always"]))),
        (
            "var foo = () => ({});",
            "var foo = () => {return {}};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => (  {});",
            "var foo = () => {return {}};",
            Some(serde_json::json!(["always"])),
        ),
        ("(() => ({}))", "(() => {return {}})", Some(serde_json::json!(["always"]))),
        ("(() => ( {}))", "(() => {return {}})", Some(serde_json::json!(["always"]))),
        (
            "var foo = () => { return 0; };",
            "var foo = () =>  0 ;",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return 0 };",
            "var foo = () =>  0 ;",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return bar(); };",
            "var foo = () =>  bar() ;",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => {
        return 0;
        };",
            "var foo = () => 
        0
        ;",
            Some(serde_json::json!(["never"])),
        ),
        (
            "var foo = () => { return { bar: 0 }; };",
            "var foo = () => ( { bar: 0 } );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return ({ bar: 0 }); };",
            "var foo = () =>  ({ bar: 0 }) ;",
            Some(serde_json::json!(["as-needed"])),
        ),
        ("var foo = () => { return a, b }", "var foo = () => ( a, b )", None),
        (
            "var foo = () => { return ( /* a */ {ok: true} /* b */ ) };",
            "var foo = () =>  ( /* a */ {ok: true} /* b */ ) ;",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return '{' };",
            "var foo = () =>  '{' ;",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return { bar: 0 }.bar; };",
            "var foo = () => ( { bar: 0 }.bar );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return 0; };",
            "var foo = () =>  0 ;",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return bar(); };",
            "var foo = () =>  bar() ;",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => ({});",
            "var foo = () => {return {}};",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => ({ bar: 0 });",
            "var foo = () => {return { bar: 0 }};",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => (((((((5)))))));",
            "var foo = () => {return (((((((5)))))))};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = /* a */ ( /* b */ ) /* c */ => /* d */ { /* e */ return /* f */ 5 /* g */ ; /* h */ } /* i */ ;",
            "var foo = /* a */ ( /* b */ ) /* c */ => /* d */  /* e */ /* f */ 5 /* g */  /* h */  /* i */ ;",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = /* a */ ( /* b */ ) /* c */ => /* d */ ( /* e */ 5 /* f */ ) /* g */ ;",
            "var foo = /* a */ ( /* b */ ) /* c */ => /* d */ {return ( /* e */ 5 /* f */ )} /* g */ ;",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => {
        return bar;
        };",
            "var foo = () => 
        bar
        ;",
            None,
        ),
        (
            "var foo = () => {
        return bar;};",
            "var foo = () => 
        bar;",
            None,
        ),
        (
            "var foo = () => {return bar;
        };",
            "var foo = () => bar
        ;",
            None,
        ),
        (
            "
var foo = () => {
  return foo
    .bar;
};
                    ",
            "
var foo = () => 
  foo
    .bar
;
                    ",
            None,
        ),
        (
            "
                      var foo = () => {
                        return {
                          bar: 1,
                          baz: 2
                        };
                      };
                    ",
            "
                      var foo = () => (
                        {
                          bar: 1,
                          baz: 2
                        }
                      );
                    ",
            None,
        ),
        (
            "var foo = () => ({foo: 1}).foo();",
            "var foo = () => {return ({foo: 1}).foo()};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => ({foo: 1}.foo());",
            "var foo = () => {return ({foo: 1}.foo())};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => ( {foo: 1} ).foo();",
            "var foo = () => {return ( {foo: 1} ).foo()};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "
                      var foo = () => ({
                          bar: 1,
                          baz: 2
                        });
                    ",
            "
                      var foo = () => {return {
                          bar: 1,
                          baz: 2
                        }};
                    ",
            Some(serde_json::json!(["always"])),
        ),
        (
            "
                      parsedYears = _map(years, (year) => (
                          {
                              index : year,
                              title : splitYear(year)
                          }
                      ));
                    ",
            "
                      parsedYears = _map(years, (year) => {return {
                              index : year,
                              title : splitYear(year)
                          }});
                    ",
            Some(serde_json::json!(["always"])),
        ),
        (
            "const createMarker = (color) => ({ latitude, longitude }, index) => {};",
            "const createMarker = (color) => {return ({ latitude, longitude }, index) => {}};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => { return {a: 1}.b + c };",
            "var foo = () => ( {a: 1}.b + c );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return {a: 1}.b && c };",
            "var foo = () => ( {a: 1}.b && c );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return {a: 1}.b || c };",
            "var foo = () => ( {a: 1}.b || c );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return {a: 1}.b ? c : d };",
            "var foo = () => ( {a: 1}.b ? c : d );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return {a: 1}.b + c && d };",
            "var foo = () => ( {a: 1}.b + c && d );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return {a: 1}.b.c + d };",
            "var foo = () => ( {a: 1}.b.c + d );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            "var foo = () => { return {a: 1}.b() + c };",
            "var foo = () => ( {a: 1}.b() + c );",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            r#"const something = () => {
  // comment
  return "something";
};"#,
            r#"const something = () => 
  // comment
  "something"
;"#,
            None,
        ),
        (
            r#"const something = () => {
  return "something";
  // comment
};"#,
            r#"const something = () => 
  "something"
  // comment
;"#,
            None,
        ),
        (
            "const a = () => { return/* comment */1; };",
            "const a = () =>  /* comment */1 ;",
            Some(serde_json::json!(["as-needed"])),
        ),
        (
            r#"var foo = () => { "use strict"; return 0; };"#,
            r#"var foo = () => { "use strict"; return 0; };"#,
            Some(serde_json::json!(["never"])),
        ),
        (
            r#"var foo = () => { "use strict"; };"#,
            r#"var foo = () => { "use strict"; };"#,
            Some(serde_json::json!(["never"])),
        ),
        // ASI hazards: report, but do not fold the next statement into the arrow (#27227).
        (
            "var foo = () => { return bar }\n(1).toString()",
            "var foo = () => { return bar }\n(1).toString()",
            None,
        ),
        (
            "var foo = () => { return bar }\n[1, 2, 3].map(foo)",
            "var foo = () => { return bar }\n[1, 2, 3].map(foo)",
            None,
        ),
        (
            "var foo = () => { return bar }\n/re/.test(x)",
            "var foo = () => { return bar }\n/re/.test(x)",
            None,
        ),
        (
            "var foo = () => { return bar }\n`template`",
            "var foo = () => { return bar }\n`template`",
            None,
        ),
        ("var foo = () => { return bar }\n+1", "var foo = () => { return bar }\n+1", None),
        ("var foo = () => { return bar }\n-1", "var foo = () => { return bar }\n-1", None),
        // A comment between the arrow and the next statement still counts.
        (
            "var foo = () => { return bar }\n/* c */\n(1).toString()",
            "var foo = () => { return bar }\n/* c */\n(1).toString()",
            None,
        ),
        // Same line is not an ASI boundary; the existing fix still applies.
        (
            "var foo = () => { return bar }; (1).toString()",
            "var foo = () =>  bar ; (1).toString()",
            None,
        ),
    ];

    Tester::new(ArrowBodyStyle::NAME, ArrowBodyStyle::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}

#[test]
fn test_typescript() {
    use crate::tester::Tester;

    let pass = vec![
        ("var foo = () => { return <Foo>{ id }; };", Some(serde_json::json!(["always"]))),
        ("var foo = () => { return { id } as Foo; };", Some(serde_json::json!(["always"]))),
        (
            "var foo = () => ({ id } satisfies Foo);",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => ({ id }) satisfies Foo;",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => ({ id }) as Foo;",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => <Foo>{ id };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => ({ id })!;",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => (({ id }) as Foo) satisfies Foo;",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => (value satisfies Foo);",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => ( { id } satisfies Foo );",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => ( { id } as Foo );",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => ( { id }! );",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
    ];

    let fail = vec![
        ("var foo = () => <Foo>{ id };", Some(serde_json::json!(["always"]))),
        ("var foo = () => <Foo>({ id });", Some(serde_json::json!(["always"]))),
        ("var foo = () => ({ id }) as Foo;", Some(serde_json::json!(["always"]))),
        ("var foo = () => ({ id }) satisfies Foo;", Some(serde_json::json!(["always"]))),
        ("var foo = () => ({ id })!;", Some(serde_json::json!(["always"]))),
        ("var foo = () => (({ id }) as Foo);", Some(serde_json::json!(["always"]))),
        ("var foo = () => <Foo>JSON.parse(id);", Some(serde_json::json!(["always"]))),
        (
            "var foo = () => { return ({ id } satisfies Foo); };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return ({ id }) satisfies Foo; };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return ({ id }) as Foo; };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return <Foo>{ id }; };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return ({ id })!; };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return (({ id }) as Foo) satisfies Foo; };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return (value satisfies Foo); };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return { id } satisfies Foo; };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return { id } as Foo; };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return { id }!; };",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
    ];

    let fix = vec![
        (
            "var foo = () => <Foo>{ id };",
            "var foo = () => {return <Foo>{ id }};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => <Foo>({ id });",
            "var foo = () => {return <Foo>({ id })};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => ({ id }) as Foo;",
            "var foo = () => {return { id } as Foo};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => ({ id }) satisfies Foo;",
            "var foo = () => {return { id } satisfies Foo};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => ({ id })!;",
            "var foo = () => {return { id }!};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => (({ id }) as Foo);",
            "var foo = () => {return (({ id }) as Foo)};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => <Foo>JSON.parse(id);",
            "var foo = () => {return <Foo>JSON.parse(id)};",
            Some(serde_json::json!(["always"])),
        ),
        (
            "var foo = () => { return ({ id } satisfies Foo); };",
            "var foo = () =>  ({ id } satisfies Foo) ;",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return ({ id }) satisfies Foo; };",
            "var foo = () => ( ({ id }) satisfies Foo );",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return ({ id }) as Foo; };",
            "var foo = () => ( ({ id }) as Foo );",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return <Foo>{ id }; };",
            "var foo = () => ( <Foo>{ id } );",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return ({ id })!; };",
            "var foo = () => ( ({ id })! );",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return (({ id }) as Foo) satisfies Foo; };",
            "var foo = () => ( (({ id }) as Foo) satisfies Foo );",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return (value satisfies Foo); };",
            "var foo = () =>  (value satisfies Foo) ;",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return { id } satisfies Foo; };",
            "var foo = () => ( { id } satisfies Foo );",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return { id } as Foo; };",
            "var foo = () => ( { id } as Foo );",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
        (
            "var foo = () => { return { id }!; };",
            "var foo = () => ( { id }! );",
            Some(serde_json::json!(["as-needed", { "requireReturnForObjectLiteral": true }])),
        ),
    ];

    Tester::new(ArrowBodyStyle::NAME, ArrowBodyStyle::PLUGIN, pass, fail)
        .change_rule_path_extension("ts")
        .with_snapshot_suffix("ts")
        .expect_fix(fix)
        .test_and_snapshot();
}
