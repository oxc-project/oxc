use oxc_ast::{
    AstKind,
    ast::{Expression, MemberExpression, RegExpFlags},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::{
    identifier::is_identifier_part,
    operator::{BinaryOperator, UnaryOperator},
};

use crate::{
    AstNode,
    ast_util::{could_be_asi_hazard, get_symbol_id_of_variable, outermost_paren_parent},
    context::LintContext,
    rule::Rule,
    utils::{is_logical_expression, is_regexp_callee},
};

fn prefer_regexp_test_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer `RegExp#test()` over `String#match()` and `RegExp#exec()`.")
        .with_help("`RegExp#test()` exclusively returns a boolean and therefore is more efficient.")
        .with_label(span)
}

fn prefer_regexp_test_search_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(
        "Prefer `RegExp#test()` over `String#search()` when checking for existence.",
    )
    .with_help("`RegExp#test()` exclusively returns a boolean and therefore is more efficient.")
    .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferRegexpTest;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Prefers `RegExp#test()` over `String#match()`, `String#search()`, and `RegExp#exec()`.
    ///
    /// ### Why is this bad?
    ///
    /// When you want to know whether a pattern is found in a string, use
    /// [`RegExp#test()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/RegExp/test)
    /// instead of [`String#match()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/match),
    /// [`String#search()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/search),
    /// or [`RegExp#exec()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/RegExp/exec),
    /// as it exclusively returns a boolean and therefore is more efficient.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// if (string.match(/unicorn/)) {}
    /// if (/unicorn/.exec(string)) {}
    /// if (string.match(/unicorn/).length > 0) {}
    /// if (string.search(/unicorn/) !== -1) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// if (/unicorn/.test(string)) {}
    /// ```
    PreferRegexpTest,
    unicorn,
    pedantic,
    recommended,
    conditional_fix_suggestion,
    version = "0.0.16",
    short_description =
        "Prefers `RegExp#test()` over `String#match()`, `String#search()`, and `RegExp#exec()`.",
);

#[derive(Clone, Copy, PartialEq, Eq)]
enum MethodKind {
    Exec,
    Match,
    Search,
}

struct SearchCheck<'a, 'b> {
    bin_node: &'b AstNode<'a>,
    bin_span: Span,
    left_end: u32,
    negate: bool,
}

struct LengthCheck {
    member_removal: Span,
    comparison_removal: Option<Span>,
}

impl Rule for PreferRegexpTest {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call_expr) = node.kind() else {
            return;
        };

        let Some(MemberExpression::StaticMemberExpression(member_expr)) =
            call_expr.callee.get_member_expr()
        else {
            return;
        };

        if member_expr.optional
            || call_expr.optional
            || call_expr.arguments.len() != 1
            || call_expr.arguments[0].is_spread()
        {
            return;
        }

        let method = match member_expr.property.name.as_str() {
            "match" => MethodKind::Match,
            "exec" => MethodKind::Exec,
            "search" => MethodKind::Search,
            _ => return,
        };
        let span = member_expr.property.span;

        let search_check = if method == MethodKind::Search {
            get_search_check(node, call_expr.span, ctx)
        } else {
            None
        };
        let length_check = if method == MethodKind::Search {
            None
        } else {
            get_length_check(node, call_expr.span, ctx)
        };

        if method == MethodKind::Search {
            if search_check.is_none() {
                return;
            }
        } else if length_check.is_none() && !is_in_boolean_context(node, ctx) {
            return;
        }

        // Moving the string receiver into the argument would lose its optional-chain short circuit.
        if method != MethodKind::Exec && has_unparenthesized_optional_chain(&member_expr.object) {
            return;
        }

        // Type-based false-positive guards on receiver and argument.
        match method {
            MethodKind::Exec => {
                if is_known_non_regexp(&member_expr.object, ctx) {
                    return;
                }
            }
            MethodKind::Match | MethodKind::Search => {
                if is_known_non_string(&member_expr.object, ctx) {
                    return;
                }
                if let Some(arg_expr) = call_expr.arguments[0].as_expression()
                    && is_known_non_regexp(arg_expr, ctx)
                {
                    return;
                }
            }
        }

        let diagnostic = if method == MethodKind::Search {
            prefer_regexp_test_search_diagnostic(span)
        } else {
            prefer_regexp_test_diagnostic(span)
        };

        // Preserve comments inside removed comparison / `.length` ranges by reporting without a fix.
        if let Some(ref sc) = search_check
            && ctx.has_comments_between(Span::new(sc.left_end, sc.bin_span.end))
        {
            ctx.diagnostic(diagnostic);
            return;
        }
        if let Some(ref lc) = length_check
            && (ctx.has_comments_between(lc.member_removal)
                || lc.comparison_removal.is_some_and(|r| ctx.has_comments_between(r)))
        {
            ctx.diagnostic(diagnostic);
            return;
        }

        let fix_kind = if length_check.is_some() {
            FixKind::Suggestion
        } else if method == MethodKind::Exec
            || is_known_stateless_regexp(&call_expr.arguments[0], ctx)
        {
            FixKind::Fix
        } else {
            FixKind::Suggestion
        };

        ctx.diagnostic_with_fix_of_kind(diagnostic, fix_kind, |fixer| {
            if method == MethodKind::Exec {
                let Some(ref lc) = length_check else {
                    return fixer.replace(span, "test");
                };
                let fixer = fixer.for_multifix();
                let mut fix = fixer.new_fix_with_capacity(3);
                fix.push(fixer.replace(span, "test"));
                push_length_removals(&fixer, &mut fix, lc);
                return fix.with_message("Replace with `RegExp.test()`");
            }

            let fixer = fixer.for_multifix();
            let mut fix = fixer.new_fix_with_capacity(6);

            let obj_span = member_expr.object.span();
            let arg_span = call_expr.arguments[0].span();
            let regexp_text = ctx.source_range(arg_span);

            // Build any prefix needed before the swapped receiver (ASI `;`, keyword space, or `!`).
            let mut prefix = String::new();
            let negate = search_check.as_ref().is_some_and(|sc| sc.negate);
            let target_node = search_check.as_ref().map_or(node, |sc| sc.bin_node);
            let target_start = target_node.span().start;

            let needs_space_before_target = target_start > 0
                && ctx
                    .source_range(Span::new(0, target_start))
                    .chars()
                    .next_back()
                    .is_some_and(is_identifier_part);

            if !negate
                && target_start == obj_span.start
                && regexp_text.starts_with(['/', '(', '[', '`', '+', '-'])
                && could_be_asi_hazard(target_node, ctx)
            {
                prefix.push(';');
            }

            if let Some(ref sc) = search_check
                && sc.negate
            {
                if sc.bin_span.start < obj_span.start {
                    let bang = if needs_space_before_target { " !" } else { "!" };
                    fix.push(fixer.insert_text_before_range(sc.bin_span, bang));
                } else {
                    if needs_space_before_target {
                        prefix.push(' ');
                    }
                    prefix.push('!');
                }
            } else if needs_space_before_target
                && target_start == obj_span.start
                && prefix.is_empty()
                && regexp_text.chars().next().is_some_and(is_identifier_part)
            {
                prefix.push(' ');
            }

            if prefix.is_empty() {
                fix.push(fixer.replace_with(&member_expr.object, &call_expr.arguments[0]));
            } else {
                fix.push(fixer.replace(obj_span, format!("{prefix}{regexp_text}")));
            }

            fix.push(fixer.replace(span, "test"));
            fix.push(fixer.replace_with(&call_expr.arguments[0], &member_expr.object));

            if let Some(ref sc) = search_check {
                fix.push(fixer.delete_range(Span::new(sc.left_end, sc.bin_span.end)));
            } else if let Some(ref lc) = length_check {
                push_length_removals(&fixer, &mut fix, lc);
            }

            fix.with_message("Replace with `RegExp.test()`")
        });
    }
}

fn push_length_removals(
    fixer: &crate::fixer::RuleFixer<'_, '_>,
    fix: &mut crate::fixer::RuleFix,
    lc: &LengthCheck,
) {
    if let Some(comp_rem) = lc.comparison_removal {
        if lc.member_removal.end == comp_rem.start {
            fix.push(fixer.delete_range(Span::new(lc.member_removal.start, comp_rem.end)));
        } else {
            fix.push(fixer.delete_range(lc.member_removal));
            fix.push(fixer.delete_range(comp_rem));
        }
    } else {
        fix.push(fixer.delete_range(lc.member_removal));
    }
}

fn is_zero(expr: &Expression) -> bool {
    matches!(expr.without_parentheses(), Expression::NumericLiteral(lit) if lit.value == 0.0)
}

fn is_negative_one(expr: &Expression) -> bool {
    matches!(
        expr.without_parentheses(),
        Expression::UnaryExpression(unary)
            if unary.operator == UnaryOperator::UnaryNegation
                && matches!(
                    unary.argument.without_parentheses(),
                    Expression::NumericLiteral(lit) if lit.value.to_bits() == 1.0_f64.to_bits()
                )
    )
}

fn get_search_check<'a, 'b>(
    node: &'b AstNode<'a>,
    call_span: Span,
    ctx: &'b LintContext<'a>,
) -> Option<SearchCheck<'a, 'b>> {
    let parent = outermost_paren_parent(node, ctx)?;
    let AstKind::BinaryExpression(bin) = parent.kind() else {
        return None;
    };
    if bin.left.without_parentheses().span() != call_span {
        return None;
    }

    let negate = match bin.operator {
        BinaryOperator::StrictInequality
        | BinaryOperator::Inequality
        | BinaryOperator::GreaterThan
            if is_negative_one(&bin.right) =>
        {
            false
        }
        BinaryOperator::GreaterEqualThan if is_zero(&bin.right) => false,
        BinaryOperator::StrictEquality | BinaryOperator::Equality
            if is_negative_one(&bin.right) =>
        {
            true
        }
        BinaryOperator::LessThan if is_zero(&bin.right) => true,
        _ => return None,
    };

    Some(SearchCheck {
        bin_node: parent,
        bin_span: bin.span,
        left_end: bin.left.span().end,
        negate,
    })
}

fn get_length_check<'a>(
    node: &AstNode<'a>,
    call_span: Span,
    ctx: &LintContext<'a>,
) -> Option<LengthCheck> {
    let member_node = outermost_paren_parent(node, ctx)?;
    let AstKind::StaticMemberExpression(member) = member_node.kind() else {
        return None;
    };
    if member.property.name != "length" || member.object.without_parentheses().span() != call_span {
        return None;
    }

    let length_check_node = {
        let maybe_chain = ctx.nodes().parent_node(member_node.id());
        if matches!(maybe_chain.kind(), AstKind::ChainExpression(_)) {
            maybe_chain
        } else {
            member_node
        }
    };

    if is_negated_boolean_value(length_check_node, ctx) {
        return None;
    }

    let member_removal = Span::new(member.object.span().end, member.span.end);

    if is_in_boolean_context(length_check_node, ctx) {
        return Some(LengthCheck { member_removal, comparison_removal: None });
    }

    let parent = outermost_paren_parent(length_check_node, ctx)?;
    let AstKind::BinaryExpression(bin) = parent.kind() else {
        return None;
    };
    if bin.operator == BinaryOperator::GreaterThan
        && bin.left.without_parentheses().span() == length_check_node.span()
        && is_zero(&bin.right)
        && !is_negated_boolean_value(parent, ctx)
        && is_in_boolean_context(parent, ctx)
    {
        return Some(LengthCheck {
            member_removal,
            comparison_removal: Some(Span::new(bin.left.span().end, bin.span.end)),
        });
    }

    None
}

fn is_global_boolean_call_node<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) -> bool {
    let AstKind::CallExpression(call_expr) = node.kind() else {
        return false;
    };
    if call_expr.optional || call_expr.arguments.len() != 1 || call_expr.arguments[0].is_spread() {
        return false;
    }
    matches!(
        &call_expr.callee,
        Expression::Identifier(ident)
            if ident.name == "Boolean" && ctx.is_reference_to_global_variable(ident)
    )
}

fn is_negated_boolean_value<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) -> bool {
    let mut current = node;
    loop {
        let Some(parent) = outermost_paren_parent(current, ctx) else {
            return false;
        };
        if is_logical_expression(parent) || is_global_boolean_call_node(parent, ctx) {
            current = parent;
            continue;
        }
        return matches!(
            parent.kind(),
            AstKind::UnaryExpression(unary) if unary.operator == UnaryOperator::LogicalNot
        );
    }
}

fn is_in_boolean_context<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) -> bool {
    let mut boolean_node = node;
    let parent = loop {
        let Some(parent) = outermost_paren_parent(boolean_node, ctx) else {
            return false;
        };
        if !is_logical_expression(parent) {
            break parent;
        }
        boolean_node = parent;
    };

    match parent.kind() {
        AstKind::ForStatement(for_stmt) => for_stmt
            .test
            .as_ref()
            .is_some_and(|test| test.get_inner_expression().span() == boolean_node.kind().span()),
        AstKind::ConditionalExpression(conditional_expr) => {
            conditional_expr.test.get_inner_expression().span() == boolean_node.kind().span()
        }
        AstKind::CallExpression(_) => is_global_boolean_call_node(parent, ctx),
        AstKind::UnaryExpression(unary_expr) => unary_expr.operator == UnaryOperator::LogicalNot,
        AstKind::WhileStatement(_) | AstKind::DoWhileStatement(_) | AstKind::IfStatement(_) => true,
        _ => false,
    }
}

fn has_unparenthesized_optional_chain(expr: &Expression) -> bool {
    match expr {
        Expression::StaticMemberExpression(member) => {
            member.optional || has_unparenthesized_optional_chain(&member.object)
        }
        Expression::ComputedMemberExpression(member) => {
            member.optional || has_unparenthesized_optional_chain(&member.object)
        }
        Expression::PrivateFieldExpression(member) => {
            member.optional || has_unparenthesized_optional_chain(&member.object)
        }
        Expression::CallExpression(call) => {
            call.optional || has_unparenthesized_optional_chain(&call.callee)
        }
        Expression::TSNonNullExpression(e) => has_unparenthesized_optional_chain(&e.expression),
        Expression::TSAsExpression(e) => has_unparenthesized_optional_chain(&e.expression),
        Expression::TSSatisfiesExpression(e) => has_unparenthesized_optional_chain(&e.expression),
        Expression::TSTypeAssertion(e) => has_unparenthesized_optional_chain(&e.expression),
        _ => false,
    }
}

fn is_known_non_regexp(expr: &Expression, ctx: &LintContext) -> bool {
    match expr.get_inner_expression() {
        Expression::RegExpLiteral(_) => false,
        e if e.is_literal() => true,
        Expression::TemplateLiteral(_)
        | Expression::ObjectExpression(_)
        | Expression::ArrayExpression(_)
        | Expression::FunctionExpression(_)
        | Expression::ArrowFunctionExpression(_)
        | Expression::ClassExpression(_) => true,
        Expression::UnaryExpression(unary) => unary.operator == UnaryOperator::Void,
        Expression::Identifier(ident) => {
            ident.name == "undefined" && ctx.is_reference_to_global_variable(ident)
        }
        _ => false,
    }
}

fn is_known_non_string(expr: &Expression, ctx: &LintContext) -> bool {
    match expr.get_inner_expression() {
        Expression::RegExpLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::ObjectExpression(_)
        | Expression::ArrayExpression(_)
        | Expression::FunctionExpression(_)
        | Expression::ArrowFunctionExpression(_)
        | Expression::ClassExpression(_) => true,
        Expression::NewExpression(new_expr) => is_regexp_callee(&new_expr.callee, ctx),
        Expression::UnaryExpression(unary) => unary.operator == UnaryOperator::Void,
        Expression::Identifier(ident) => {
            ident.name == "undefined" && ctx.is_reference_to_global_variable(ident)
        }
        _ => false,
    }
}

/// Returns `true` if `argument` is statically known to evaluate to a `RegExp`
/// without the stateful `g` or `y` flags, so `str.match(re)` / `str.search(re)` -> `re.test(str)` is safe.
fn is_known_stateless_regexp<'a>(
    argument: &oxc_ast::ast::Argument<'a>,
    ctx: &LintContext<'a>,
) -> bool {
    let Some(mut expr) = argument.as_expression().map(Expression::get_inner_expression) else {
        return false;
    };
    if let Expression::Identifier(ident) = expr {
        let Some(symbol) = get_symbol_id_of_variable(ident, ctx) else { return false };
        if ctx.scoping().symbol_is_mutated(symbol)
            || !ctx.scoping().symbol_redeclarations(symbol).is_empty()
        {
            return false;
        }
        let AstKind::VariableDeclarator(declaration) =
            ctx.nodes().kind(ctx.scoping().symbol_declaration(symbol))
        else {
            return false;
        };
        if !declaration.id.is_binding_identifier()
            || matches!(ctx.nodes().parent_kind(ctx.scoping().symbol_declaration(symbol)), AstKind::VariableDeclaration(declaration) if declaration.kind.is_var())
        {
            return false;
        }
        let Some(init) = &declaration.init else { return false };
        expr = init.get_inner_expression();
    }
    match expr {
        Expression::RegExpLiteral(literal) => {
            !literal.regex.flags.intersects(RegExpFlags::G | RegExpFlags::Y)
        }
        Expression::NewExpression(constructor) => {
            is_regexp_callee(&constructor.callee, ctx)
                && is_known_stateless_regexp_args(&constructor.arguments)
        }
        Expression::CallExpression(call) => {
            !call.optional
                && is_regexp_callee(&call.callee, ctx)
                && is_known_stateless_regexp_args(&call.arguments)
        }
        _ => false,
    }
}

/// Checks the arguments of a `RegExp` constructor call, requiring the resulting
/// `RegExp` to be statically free of the stateful `g` and `y` flags.
fn is_known_stateless_regexp_args<'a>(
    arguments: &oxc_allocator::Vec<'a, oxc_ast::ast::Argument<'a>>,
) -> bool {
    let Some(first) = arguments.first() else {
        return true;
    };
    let Some(pattern) = first.as_expression().map(Expression::get_inner_expression) else {
        return false;
    };
    match arguments
        .get(1)
        .map(|argument| argument.as_expression().map(Expression::get_inner_expression))
    {
        None => match pattern {
            Expression::StringLiteral(_) | Expression::TemplateLiteral(_) => true,
            Expression::RegExpLiteral(literal) => {
                !literal.regex.flags.intersects(RegExpFlags::G | RegExpFlags::Y)
            }
            _ => false,
        },
        Some(Some(Expression::StringLiteral(flags))) => {
            !flags.value.contains('g') && !flags.value.contains('y')
        }
        Some(Some(Expression::TemplateLiteral(flags))) => {
            flags.single_quasi().is_some_and(|value| !value.contains('g') && !value.contains('y'))
        }
        _ => false,
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "const bar = !re.test(foo)",
        "const matches = foo.match(re) || []",
        "const matches = foo.match(re)",
        "const matches = re.exec(foo)",
        "string.search(regex)",
        "const index = string.search(regex)",
        "if (string.search(regex)) {}",
        "while (foo = re.exec(bar)) {}",
        "while ((foo = re.exec(bar))) {}",
        "if (foo.notMatch(re)) {}",
        "if (re.notExec(foo)) {}",
        "if (foo.match) {}",
        "if (re.exec) {}",
        "if (foo[match](re)) {}",
        "if (re[exec](foo)) {}",
        r#"if (foo["match"](re)) {}"#,
        r#"if (re["exec"](foo)) {}"#,
        "if (match(re)) {}",
        "if (exec(foo)) {}",
        "if (foo.match()) {}",
        "if (re.exec()) {}",
        "if (foo.search() !== -1) {}",
        "if (foo.match(re, another)) {}",
        "if (re.exec(foo, another)) {}",
        "if (foo.search(re, another) !== -1) {}",
        "if (foo.match(...[regexp])) {}",
        "if (re.exec(...[string])) {}",
        "if (foo.search(...[regexp]) !== -1) {}",
        "if (foo.match(1)) {}",
        r#"if (foo.match("1")) {}"#,
        "if (foo.match(null)) {}",
        "if (foo.match(1n)) {}",
        "if (foo.match(true)) {}",
        "if (foo.search(undefined) !== -1) {}",
        "if (foo.search(void 0) !== -1) {}",
        r#"if (foo.search("1") !== -1) {}"#,
        "if (foo.search(`1`) !== -1) {}",
        "if (foo.search(`${pattern}`) !== -1) {}",
        // Unsupported String#search() comparisons
        "if (foo.search(/re/) <= -1) {}",
        "if (-1 !== foo.search(/re/)) {}",
        "if (-1 === foo.search(/re/)) {}",
        "if (0 <= foo.search(/re/)) {}",
        "if (0 > foo.search(/re/)) {}",
        // Known non-string receivers
        "if (({}).match(action)) {}",
        "if ((() => {}).match(action)) {}",
        "if (/string/.match(/regexp/)) {}",
        "if (/string/.search(/regexp/) !== -1) {}",
        // Optional chains on receiver of match()
        "if (object?.value.match(/./).length) {}",
        "if (object?.value.match(/./).length > 0) {}",
        "if (getObject()?.value.match(getPattern())?.length) {}",
        "if (object?.getValue().match(/./).length) {}",
        "if (object?.value.match(/./)?.length > 0) {}",
        "if (object?.value!.match(/./).length) {}",
        // Unsupported or negated length checks
        "if (uri.match(/unicorn/).length >= 1) {}",
        "if (uri.match(/unicorn/).length === 0) {}",
        "if (0 < uri.match(/unicorn/).length) {}",
        "if (uri.match?.(/unicorn/)?.length) {}",
        "if (!uri.match(/unicorn/).length) {}",
        "if (!uri.match(/unicorn/)?.length) {}",
        "if (!uri.match(/unicorn/).length > 0) {}",
        "if (!(uri.match(/unicorn/).length > 0)) {}",
        "if (!(foo || uri.match(/unicorn/).length)) {}",
        "if (!(foo || uri.match(/unicorn/).length > 0)) {}",
        "if (!Boolean(uri.match(/unicorn/).length)) {}",
        "if (!Boolean(uri.match(/unicorn/).length > 0)) {}",
        "if (!Boolean(foo || uri.match(/unicorn/).length)) {}",
        "const Boolean = value => value; const isNotEmpty = Boolean(uri.match(/unicorn/).length)",
        "const value = a && s.match(/x/);",
        "const value = s.match(/x/) || a;",
        "if (s.match(/x/) ?? a) {}",
        "if (a ?? s.match(/x/)) {}",
        "for (a && s.match(/x/); ; ) {}",
        "for (; ; a || /x/.exec(s)) {}",
        "const value = a ? s.match(/x/) || b : b && /x/.exec(s);",
        "if (consume(a && s.match(/x/))) {}",
        "const value = typeof (a && s.match(/x/));",
        "const value = +(a || /x/.exec(s));",
        "Boolean(a && s.match(/x/), b);",
        "Boolean(...(a && s.match(/x/)));",
        "Boolean?.(a && s.match(/x/));",
        "function f(Boolean) { return Boolean(a && s.match(/x/)); }",
        "if ((a && s.match(/x/)) ?? b) {}",
        "if (a ?? (b || /x/.exec(s))) {}",
        "if (a && (b ?? s.match(/x/))) {}",
    ];

    let fail = vec![
        "const re = /a/; const bar = !foo.match(re)",
        "const re = /a/; const bar = Boolean(foo.match(re))",
        "const re = /a/; if (foo.match(re)) {}",
        "const re = /a/; const bar = foo.match(re) ? 1 : 2",
        "const re = /a/; while (foo.match(re)) foo = foo.slice(1);",
        "const re = /a/; do {foo = foo.slice(1)} while (foo.match(re));",
        "const re = /a/; for (; foo.match(re); ) foo = foo.slice(1);",
        "const re = /a/; const bar = !re.exec(foo)",
        "const re = /a/; const bar = Boolean(re.exec(foo))",
        "const re = /a/; if (re.exec(foo)) {}",
        "const re = /a/; const bar = re.exec(foo) ? 1 : 2",
        "const re = /a/; while (re.exec(foo)) foo = foo.slice(1);",
        "const re = /a/; do {foo = foo.slice(1)} while (re.exec(foo));",
        "const re = /a/; for (; re.exec(foo); ) foo = foo.slice(1);",
        "const re = /a/; if ((0, foo).match(re)) {}",
        "const re = /a/; if ((0, foo).match((re))) {}",
        "const re = /a/; if ((foo).match(re)) {}",
        "const re = /a/; if ((foo).match((re))) {}",
        "if (foo.match(/re/)) {}",
        "const re = /a/; if (foo.match(re)) {}",
        "const bar = {bar: /a/}; if (foo.match(bar.baz)) {}",
        "if (foo.match(bar.baz())) {}",
        r#"if (foo.match(new RegExp("re", "g"))) {}"#,
        "if (foo.match(new SomeRegExp())) {}",
        "if (foo.match(new SomeRegExp)) {}",
        "if (foo.match(bar?.baz)) {}",
        "if (foo.match(bar?.baz())) {}",
        "if (foo.match(bar || baz)) {}",
        "async function a() {
                if (foo.match(await bar())) {}
            }",
        "if ((foo).match(/re/)) {}",
        "if ((foo).match(new SomeRegExp)) {}",
        "if ((foo).match(bar?.baz)) {}",
        "if ((foo).match(bar?.baz())) {}",
        "const bar = false; const baz = /a/; if ((foo).match(bar || baz)) {}",
        "async function a() {
                if ((foo).match(await bar())) {}
            }",
        "const re = [/a/]; if (foo.match([re][0])) {}",
        "async function a() {
                if (
                    /* 1 */ foo() /* 2 */
                        ./* 3 */ match /* 4 */ (
                            /* 5 */ await /* 6 */ bar() /* 7 */
                            ,
                            /* 8 */
                        )
                ) {}
            }",
        r"const string = '[.!?]\\\\s*$';
            if (foo.match(string)) {
            }",
        r"const regex = new RegExp('[.!?]\\\\s*$');
            if (foo.match(regex)) {}",
        "if (foo.match(unknown)) {}",
        "if (foo.match(/a/g));",
        "if (foo.match(/a/y));",
        "if (foo.match(/a/gy));",
        "if (foo.match(/a/ig));",
        r#"if (foo.match(new RegExp("a", "g")));"#,
        "if (/a/g.exec(foo));",
        "if (/a/y.exec(foo));",
        "if (/a/gy.exec(foo));",
        "if (/a/yi.exec(foo));",
        r#"if (new RegExp("a", "g").exec(foo));"#,
        r#"if (new RegExp("a", "y").exec(foo));"#,
        "const regex = /weird/g;
            if (foo.match(regex));",
        "const regex = /weird/g;
            if (regex.exec(foo));",
        "const regex = /weird/y;
            if (regex.exec(foo));",
        "const regex = /weird/gyi;
            if (regex.exec(foo));",
        "let re = new RegExp('foo', 'g');
            if(str.match(re));",
        "!/a/u.exec(foo)",
        "!/a/v.exec(foo)",
        "export function f(a, s) {\n  if (a && s.match(/x/)) {}\n  if (s.match(/x/) || a) {}\n  if (s.match(/x/)) {}\n}",
        "if (s.match(/x/) && a) {}",
        "if (a || s.match(/x/)) {}",
        "if ((a && (b || (s.match(/x/))))) {}",
        "while (a && /x/.exec(s)) {}",
        "do {} while (/x/.exec(s) || a);",
        "for (; (a && s.match(/x/)); ) {}",
        "const value = (s.match(/x/) || a) ? 1 : 2;",
        "const value = Boolean(a && s.match(/x/));",
        "const value = !(a || /x/.exec(s));",
        // String#search()
        "const re = /a/; const bar = foo.search(re) !== -1",
        "const re = /a/; const bar = foo.search(re) != -1",
        "const re = /a/; const bar = foo.search(re) > -1",
        "const re = /a/; const bar = foo.search(re) >= 0",
        "const re = /a/; const bar = foo.search(re) === -1",
        "const re = /a/; const bar = foo.search(re) == -1",
        "const re = /a/; const bar = foo.search(re) < 0",
        "if (foo.search(/re/) !== -1) {}",
        "if ((foo).search(/re/) !== -1) {}",
        "if ((foo.search(/re/)) === -1) {}",
        "if (foo.search(/re/) /* keep */ !== -1) {}",
        r#"const pattern = /a/; function run() { return"a".search(pattern) !== -1; }"#,
        r#"const pattern = /a/; function run() { return"a".search(pattern) === -1; }"#,
        "a\nfoo.search(/b/) >= 0;",
        // .length checks
        "if (uri.match(/unicorn/).length) {}",
        "if (uri.match(/unicorn/).length > 0) {}",
        "if (Boolean(uri.match(/unicorn/).length)) {}",
        "if (uri.match(/unicorn/)?.length) {}",
        "if (uri.match(/unicorn/)?.length > 0) {}",
        "if (uri.match(/unicorn/).length /* keep */ > 0) {}",
        "if ((object?.value).match(/./).length) {}",
        "if (/unicorn/.exec(uri).length) {}",
        "if (/unicorn/.exec(uri)?.length > 0) {}",
        "if (object?.regexp.exec(value).length) {}",
    ];

    let fix = vec![
        ("const re = /a/; const bar = !foo.match(re)", "const re = /a/; const bar = !re.test(foo)"),
        (
            "const re = /a/; const bar = Boolean(foo.match(re))",
            "const re = /a/; const bar = Boolean(re.test(foo))",
        ),
        ("const re = /a/; if (foo.match(re)) {}", "const re = /a/; if (re.test(foo)) {}"),
        (
            "const re = /a/; const bar = foo.match(re) ? 1 : 2",
            "const re = /a/; const bar = re.test(foo) ? 1 : 2",
        ),
        (
            "const re = /a/; while (foo.match(re)) foo = foo.slice(1);",
            "const re = /a/; while (re.test(foo)) foo = foo.slice(1);",
        ),
        (
            "const re = /a/; do {foo = foo.slice(1)} while (foo.match(re));",
            "const re = /a/; do {foo = foo.slice(1)} while (re.test(foo));",
        ),
        (
            "const re = /a/; for (; foo.match(re); ) foo = foo.slice(1);",
            "const re = /a/; for (; re.test(foo); ) foo = foo.slice(1);",
        ),
        ("const re = /a/; const bar = !re.exec(foo)", "const re = /a/; const bar = !re.test(foo)"),
        (
            "const re = /a/; const bar = Boolean(re.exec(foo))",
            "const re = /a/; const bar = Boolean(re.test(foo))",
        ),
        ("const re = /a/; if (re.exec(foo)) {}", "const re = /a/; if (re.test(foo)) {}"),
        ("const re = /a/; if (someStr.match(re)) {}", "const re = /a/; if (re.test(someStr)) {}"),
        (
            "export function f(a, s) {\n  if (a && s.match(/x/)) {}\n  if (s.match(/x/) || a) {}\n  if (s.match(/x/)) {}\n}",
            "export function f(a, s) {\n  if (a && /x/.test(s)) {}\n  if (/x/.test(s) || a) {}\n  if (/x/.test(s)) {}\n}",
        ),
        ("if (s.match(/x/) && a) {}", "if (/x/.test(s) && a) {}"),
        ("if (a || s.match(/x/)) {}", "if (a || /x/.test(s)) {}"),
        ("if ((a && (b || (s.match(/x/))))) {}", "if ((a && (b || (/x/.test(s))))) {}"),
        ("while (a && /x/.exec(s)) {}", "while (a && /x/.test(s)) {}"),
        ("do {} while (/x/.exec(s) || a);", "do {} while (/x/.test(s) || a);"),
        ("for (; (a && s.match(/x/)); ) {}", "for (; (a && /x/.test(s)); ) {}"),
        ("const value = (s.match(/x/) || a) ? 1 : 2;", "const value = (/x/.test(s) || a) ? 1 : 2;"),
        ("const value = Boolean(a && s.match(/x/));", "const value = Boolean(a && /x/.test(s));"),
        ("const value = !(a || /x/.exec(s));", "const value = !(a || /x/.test(s));"),
        // String#search() fixes
        (
            "const re = /a/; const bar = foo.search(re) !== -1",
            "const re = /a/; const bar = re.test(foo)",
        ),
        (
            "const re = /a/; const bar = foo.search(re) != -1",
            "const re = /a/; const bar = re.test(foo)",
        ),
        (
            "const re = /a/; const bar = foo.search(re) > -1",
            "const re = /a/; const bar = re.test(foo)",
        ),
        (
            "const re = /a/; const bar = foo.search(re) >= 0",
            "const re = /a/; const bar = re.test(foo)",
        ),
        (
            "const re = /a/; const bar = foo.search(re) === -1",
            "const re = /a/; const bar = !re.test(foo)",
        ),
        (
            "const re = /a/; const bar = foo.search(re) == -1",
            "const re = /a/; const bar = !re.test(foo)",
        ),
        (
            "const re = /a/; const bar = foo.search(re) < 0",
            "const re = /a/; const bar = !re.test(foo)",
        ),
        ("if (foo.search(/re/) !== -1) {}", "if (/re/.test(foo)) {}"),
        ("if ((foo).search(/re/) !== -1) {}", "if (/re/.test((foo))) {}"),
        ("if ((foo.search(/re/)) === -1) {}", "if (!(/re/.test(foo))) {}"),
        (
            "if (foo.search(/re/) /* keep */ !== -1) {}",
            "if (foo.search(/re/) /* keep */ !== -1) {}",
        ),
        (
            r#"const pattern = /a/; function run() { return"a".search(pattern) !== -1; }"#,
            r#"const pattern = /a/; function run() { return pattern.test("a"); }"#,
        ),
        (
            r#"const pattern = /a/; function run() { return"a".search(pattern) === -1; }"#,
            r#"const pattern = /a/; function run() { return !pattern.test("a"); }"#,
        ),
        ("a\nfoo.search(/b/) >= 0;", "a\n;/b/.test(foo);"),
        // .length checks (suggestions, applied by expect_fix with FixKind::All)
        ("if (uri.match(/unicorn/).length) {}", "if (/unicorn/.test(uri)) {}"),
        ("if (uri.match(/unicorn/).length > 0) {}", "if (/unicorn/.test(uri)) {}"),
        ("if (Boolean(uri.match(/unicorn/).length)) {}", "if (Boolean(/unicorn/.test(uri))) {}"),
        ("if (uri.match(/unicorn/)?.length) {}", "if (/unicorn/.test(uri)) {}"),
        ("if (uri.match(/unicorn/)?.length > 0) {}", "if (/unicorn/.test(uri)) {}"),
        (
            "if (uri.match(/unicorn/).length /* keep */ > 0) {}",
            "if (uri.match(/unicorn/).length /* keep */ > 0) {}",
        ),
        ("if ((object?.value).match(/./).length) {}", "if (/./.test((object?.value))) {}"),
        ("if (/unicorn/.exec(uri).length) {}", "if (/unicorn/.test(uri)) {}"),
        ("if (/unicorn/.exec(uri)?.length > 0) {}", "if (/unicorn/.test(uri)) {}"),
        ("if (object?.regexp.exec(value).length) {}", "if (object?.regexp.test(value)) {}"),
    ];

    Tester::new(PreferRegexpTest::NAME, PreferRegexpTest::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}

#[test]
fn test_fix_requires_regexp() {
    use crate::{fixer::FixKind, tester::Tester};

    let unchanged = [
        r#"const query = "a"; if (title.match(query)) {}"#,
        "if (glob.match(file)) {}",
        r#"let pattern = /a/; pattern = "a"; if (title.match(pattern)) {}"#,
        "function f(RegExp) { if (title.match(new RegExp('a'))) {} }",
        "if (title.match(getPattern())) {}",
        "if (title.match(RegExp?.('a'))) {}",
        "const title = 'a'; if (title.match(re)) {} var re = /a/;",
        "if (false) { var re = /a/; } if (title.match(re)) {}",
        "var re = /a/; var re = 'a'; if (title.match(re)) {}",
        // .length checks are always suggestions (not autofixed under FixKind::Fix)
        "if (uri.match(/unicorn/).length) {}",
        "if (uri.match(/unicorn/).length > 0) {}",
        "if (/unicorn/.exec(uri).length) {}",
        // Stateful RegExp in search() is a suggestion only
        "const re = /a/g; if (foo.search(re) !== -1) {}",
        "const re = /a/y; if (foo.search(re) !== -1) {}",
        "if (foo.search(unknown) !== -1) {}",
    ];
    let mut fixes: Vec<_> =
        unchanged.into_iter().map(|source| (source, source, None, FixKind::Fix)).collect();
    fixes.extend([
        ("if (glob.match(file)) {}", "if (file.test(glob)) {}", None, FixKind::Suggestion),
        ("if (title.match((/a/))) {}", "if ((/a/).test(title)) {}", None, FixKind::Fix),
        ("if (title.match(RegExp('a'))) {}", "if (RegExp('a').test(title)) {}", None, FixKind::Fix),
        (
            "const re = new RegExp('a'); if (title.match(re)) {}",
            "const re = new RegExp('a'); if (re.test(title)) {}",
            None,
            FixKind::Fix,
        ),
        (
            "const re = /a/; if (title.match((re))) {}",
            "const re = /a/; if ((re).test(title)) {}",
            None,
            FixKind::Fix,
        ),
        ("if (/a/.exec(title)) {}", "if (/a/.test(title)) {}", None, FixKind::Fix),
        (
            "const COMMA = /,/g; const hasComma = (text) => (text.match(COMMA) ? 'yes' : 'no');",
            "const COMMA = /,/g; const hasComma = (text) => (COMMA.test(text) ? 'yes' : 'no');",
            None,
            FixKind::Suggestion,
        ),
        (
            "const re = /a/g; if (title.match(re)) {}",
            "const re = /a/g; if (re.test(title)) {}",
            None,
            FixKind::Suggestion,
        ),
        ("if (title.match(/a/g)) {}", "if (/a/g.test(title)) {}", None, FixKind::Suggestion),
        ("if (title.match(/a/y)) {}", "if (/a/y.test(title)) {}", None, FixKind::Suggestion),
        (
            r"if (title.match(new RegExp('a', 'g'))) {}",
            r"if (new RegExp('a', 'g').test(title)) {}",
            None,
            FixKind::Suggestion,
        ),
        (
            "const re = new RegExp('a', flags); if (title.match(re)) {}",
            "const re = new RegExp('a', flags); if (re.test(title)) {}",
            None,
            FixKind::Suggestion,
        ),
        (
            r"const re = new RegExp('a', 'i'); if (title.match(re)) {}",
            r"const re = new RegExp('a', 'i'); if (re.test(title)) {}",
            None,
            FixKind::Fix,
        ),
        (
            "if (title.match(new RegExp(/a/g))) {}",
            "if (new RegExp(/a/g).test(title)) {}",
            None,
            FixKind::Suggestion,
        ),
        (
            "if (title.match(RegExp(/a/g))) {}",
            "if (RegExp(/a/g).test(title)) {}",
            None,
            FixKind::Suggestion,
        ),
        (
            "const re = /a/g; if (title.match(new RegExp(re))) {}",
            "const re = /a/g; if (new RegExp(re).test(title)) {}",
            None,
            FixKind::Suggestion,
        ),
        (
            "if (title.match(new RegExp(pattern))) {}",
            "if (new RegExp(pattern).test(title)) {}",
            None,
            FixKind::Suggestion,
        ),
        (
            "if (title.match(new RegExp(...args))) {}",
            "if (new RegExp(...args).test(title)) {}",
            None,
            FixKind::Suggestion,
        ),
        (
            "if (title.match(new RegExp(...args, 'i'))) {}",
            "if (new RegExp(...args, 'i').test(title)) {}",
            None,
            FixKind::Suggestion,
        ),
        (
            "if (title.match(new RegExp(/a/i))) {}",
            "if (new RegExp(/a/i).test(title)) {}",
            None,
            FixKind::Fix,
        ),
        (
            "if (title.match(new RegExp(/a/g, 'i'))) {}",
            "if (new RegExp(/a/g, 'i').test(title)) {}",
            None,
            FixKind::Fix,
        ),
        (
            "if (title.match(new RegExp('a', `i`))) {}",
            "if (new RegExp('a', `i`).test(title)) {}",
            None,
            FixKind::Fix,
        ),
        (
            "if (title.match(new RegExp('a', `g`))) {}",
            "if (new RegExp('a', `g`).test(title)) {}",
            None,
            FixKind::Suggestion,
        ),
        // .length checks as Suggestion
        (
            "if (uri.match(/unicorn/).length) {}",
            "if (/unicorn/.test(uri)) {}",
            None,
            FixKind::Suggestion,
        ),
        (
            "if (uri.match(/unicorn/).length > 0) {}",
            "if (/unicorn/.test(uri)) {}",
            None,
            FixKind::Suggestion,
        ),
        (
            "if (/unicorn/.exec(uri).length) {}",
            "if (/unicorn/.test(uri)) {}",
            None,
            FixKind::Suggestion,
        ),
        // search() Fix vs Suggestion
        ("if (foo.search(/a/) !== -1) {}", "if (/a/.test(foo)) {}", None, FixKind::Fix),
        (
            "const re = /a/g; if (foo.search(re) !== -1) {}",
            "const re = /a/g; if (re.test(foo)) {}",
            None,
            FixKind::Suggestion,
        ),
        (
            "const re = /a/y; if (foo.search(re) !== -1) {}",
            "const re = /a/y; if (re.test(foo)) {}",
            None,
            FixKind::Suggestion,
        ),
        // ASI hazard: insert ';' only when the rewritten expression starts the statement
        ("a\nfoo.search(/b/) !== -1;", "a\n;/b/.test(foo);", None, FixKind::Fix),
        ("a\n(foo.search(/b/) !== -1);", "a\n(/b/.test(foo));", None, FixKind::Fix),
        ("a\n((foo).search(/b/) !== -1);", "a\n(/b/.test((foo)));", None, FixKind::Fix),
        ("a\n((foo.search(/b/)) !== -1);", "a\n((/b/.test(foo)));", None, FixKind::Fix),
        // Parenthesized .length > 0 check
        (
            "if ((uri.match(/unicorn/).length) > 0) {}",
            "if ((/unicorn/.test(uri))) {}",
            None,
            FixKind::Suggestion,
        ),
        // Comment inside .length removal preserves comment (no fix applied)
        (
            "if (uri.match(/unicorn/) /* keep */ .length) {}",
            "if (uri.match(/unicorn/) /* keep */ .length) {}",
            None,
            FixKind::Suggestion,
        ),
    ]);
    Tester::new(
        PreferRegexpTest::NAME,
        PreferRegexpTest::PLUGIN,
        Vec::<&str>::new(),
        unchanged.to_vec(),
    )
    .expect_fix(fixes)
    .test();
}
