use oxc_ast::{
    AstKind,
    ast::{Argument, MemberExpression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode, ast_util::is_method_call_in, context::LintContext, rule::Rule,
    utils::is_prototype_property,
};

fn require_array_join_separator_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Enforce using the separator argument with Array#join()")
        .with_help("Missing the separator argument.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct RequireArrayJoinSeparator;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforce using the separator argument with `Array#join()`.
    ///
    /// ### Why is this bad?
    ///
    /// It's better to make it clear what the separator is when calling `Array#join()`,
    /// instead of relying on the default comma (`','`) separator.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// foo.join()
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// foo.join(",")
    /// ```
    RequireArrayJoinSeparator,
    unicorn,
    style,
    recommended,
    conditional_fix,
    version = "0.0.19",
    short_description = "Enforce using the separator argument with `Array#join()`.",
);

fn is_array_prototype_property(member_expr: &MemberExpression, property: &str) -> bool {
    is_prototype_property(member_expr, property, Some("Array"))
}

impl Rule for RequireArrayJoinSeparator {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call_expr) = node.kind() else {
            return;
        };

        let Some(member_expr) = call_expr.callee.get_member_expr_in(ctx.row_context()) else {
            return;
        };

        // foo.join()
        if is_method_call_in(ctx.row_context(), call_expr, None, Some(&["join"]), Some(0), Some(0))
            && !call_expr.optional
            && !matches!(member_expr, MemberExpression::ComputedMemberExpression(_))
        {
            ctx.diagnostic_with_fix(
                require_array_join_separator_diagnostic(Span::new(
                    member_expr.span().end,
                    call_expr.span.end,
                )),
                |fixer| {
                    // after end of `join`, find the `(` and insert `","`
                    let callee_end = member_expr.span().end;
                    let Some(offset) =
                        ctx.find_next_token_within(callee_end, call_expr.span.end, "(")
                    else {
                        return fixer.noop();
                    };

                    fixer.insert_text_after_range(Span::empty(callee_end + offset + 1), r#"",""#)
                },
            );
        }

        // `[].join.call(foo)` and `Array.prototype.join.call(foo)`
        if let Some(member_expr_obj) =
            member_expr.object_in(ctx.row_context()).as_member_expression()
            && is_method_call_in(
                ctx.row_context(),
                call_expr,
                None,
                Some(&["call"]),
                Some(1),
                Some(1),
            )
            && !member_expr.optional_in(ctx.row_context())
            && !call_expr.optional
            && !call_expr.arguments.iter().any(Argument::is_spread)
            && is_array_prototype_property(member_expr_obj, "join")
        {
            ctx.diagnostic_with_fix(
                require_array_join_separator_diagnostic(Span::new(
                    member_expr.span().end,
                    call_expr.span.end,
                )),
                |fixer| {
                    // after the end of the first argument, insert `","`
                    let first_arg = call_expr.arguments.first().unwrap();
                    fixer.insert_text_after_range(Span::empty(first_arg.span().end), r#", ",""#)
                },
            );
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        r#"foo.join(",")"#,
        "join()",
        "foo.join(...[])",
        "foo.join?.()",
        "foo?.join?.()",
        "foo[join]()",
        r#"foo["join"]()"#,
        r#"[].join.call(foo, ",")"#,
        "[].join.call()",
        "[].join.call(...[foo])",
        "[].join?.call(foo)",
        "[]?.join.call(foo)",
        "[].join[call](foo)",
        "[][join].call(foo)",
        "[,].join.call(foo)",
        "[].join.notCall(foo)",
        "[].notJoin.call(foo)",
        r#"Array.prototype.join.call(foo, "")"#,
        "Array.prototype.join.call()",
        "Array.prototype.join.call(...[foo])",
        "Array.prototype.join?.call(foo)",
        "Array.prototype?.join.call(foo)",
        "Array?.prototype.join.call(foo)",
        r#"Array.prototype.join[call](foo, "")"#,
        "Array.prototype[join].call(foo)",
        "Array[prototype].join.call(foo)",
        "Array.prototype.join.notCall(foo)",
        "Array.prototype.notJoin.call(foo)",
        "Array.notPrototype.join.call(foo)",
        "NotArray.prototype.join.call(foo)",
        r#"path.join(__dirname, "./foo.js")"#,
    ];

    let fail = vec![
        "foo.join()",
        "[].join.call(foo)",
        "[].join.call(foo,)",
        "[].join.call(foo , );",
        "Array.prototype.join.call(foo)",
        "Array.prototype.join.call(foo, )",
        "(
                /**/
                [
                    /**/
                ]
                    /**/
                    .
                    /**/
                    join
                    /**/
                    .
                    /**/
                    call
                    /**/
                    (
                        /**/
                        (
                            /**/
                            foo
                            /**/
                        )
                        /**/
                        ,
                        /**/
                    )/**/
            )",
        "foo?.join()",
    ];

    let fix = vec![
        (r"foo.join()", r#"foo.join(",")"#),
        (r"foo.join                 ()", r#"foo.join                 (",")"#),
        (r"[].join.call(foo)", r#"[].join.call(foo, ",")"#),
        (r"[].join.call(foo,)", r#"[].join.call(foo, ",",)"#),
        (r"[].join.call(foo , );", r#"[].join.call(foo, "," , );"#),
        (r"Array.prototype.join.call(foo)", r#"Array.prototype.join.call(foo, ",")"#),
        (r"Array.prototype.join.call(foo, )", r#"Array.prototype.join.call(foo, ",", )"#),
        (r"foo?.join()", r#"foo?.join(",")"#),
        // a multi-byte callee must not shift the search for `(`
        ("аrr.join()", r#"аrr.join(",")"#),
        ("foo.ä.join()", r#"foo.ä.join(",")"#),
        // a `(` inside a comment is not the start of the arguments
        ("foo.join/* ( */()", r#"foo.join/* ( */(",")"#),
    ];

    Tester::new(RequireArrayJoinSeparator::NAME, RequireArrayJoinSeparator::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
