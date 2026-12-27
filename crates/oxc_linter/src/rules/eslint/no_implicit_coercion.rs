use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{ChainElement, Expression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_str::{CompactStr, Ident, static_ident};
use oxc_syntax::{
    identifier::is_identifier_part,
    operator::{AssignmentOperator, BinaryOperator, UnaryOperator},
    scope::ScopeId,
};

use crate::{
    AstNode,
    ast_util::has_comments_outside,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn boolean_coercion_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unexpected implicit coercion to boolean")
        .with_help("Use `Boolean(value)` instead")
        .with_label(span)
}

fn number_coercion_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unexpected implicit coercion to number")
        .with_help("Use `Number(value)` instead")
        .with_label(span)
}

fn string_coercion_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unexpected implicit coercion to string")
        .with_help("Use `String(value)` instead")
        .with_label(span)
}

/// Type of implicit coercion being detected
#[derive(Clone, Copy)]
enum CoercionKind {
    Boolean,
    Number,
    String,
}

/// Reports an implicit coercion and offers a call to the global `Boolean`, `Number`,
/// or `String` constructor.
///
/// Boolean replacements are safe fixes. Number and string replacements are suggestions
/// because the shorthand throws for inputs that the constructor accepts, such as a
/// `BigInt` for unary `+` or a `Symbol` for string concatenation. If the constructor
/// name is shadowed, the replacement would resolve to the shadowing binding, so only the
/// diagnostic is reported.
fn report_coercion<'a>(
    ctx: &LintContext<'a>,
    scope_id: ScopeId,
    span: Span,
    kind: CoercionKind,
    operand: &Expression<'a>,
) {
    let diagnostic = match kind {
        CoercionKind::Boolean => boolean_coercion_diagnostic(span),
        CoercionKind::Number => number_coercion_diagnostic(span),
        CoercionKind::String => string_coercion_diagnostic(span),
    };
    let wrapper: Ident<'static> = match kind {
        CoercionKind::Boolean => static_ident!("Boolean"),
        CoercionKind::Number => static_ident!("Number"),
        CoercionKind::String => static_ident!("String"),
    };
    let operand = operand.without_parentheses();
    if ctx.scoping().find_binding(scope_id, wrapper).is_some()
        || has_comments_outside(span, operand.span(), ctx)
    {
        ctx.diagnostic(diagnostic);
        return;
    }
    let operand_text = ctx.source_range(operand.span());
    let prefix = if ctx
        .source_range(Span::new(0, span.start))
        .chars()
        .next_back()
        .is_some_and(is_identifier_part)
    {
        " "
    } else {
        ""
    };
    let replacement = if matches!(operand, Expression::SequenceExpression(_)) {
        format!("{prefix}{}(({operand_text}))", wrapper.as_str())
    } else {
        format!("{prefix}{}({operand_text})", wrapper.as_str())
    };
    if matches!(kind, CoercionKind::Boolean) {
        ctx.diagnostic_with_fix(diagnostic, |fixer| fixer.replace(span, replacement));
    } else {
        ctx.diagnostic_with_suggestion(diagnostic, |fixer| fixer.replace(span, replacement));
    }
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoImplicitCoercionConfig {
    /// When `true`, warns on implicit boolean coercion (e.g., `!!foo`).
    boolean: bool,
    /// When `true`, warns on implicit number coercion (e.g., `+foo`).
    number: bool,
    /// When `true`, warns on implicit string coercion (e.g., `"" + foo`).
    string: bool,
    /// When `true`, disallows using template literals for string coercion (e.g., `` `${foo}` ``).
    disallow_template_shorthand: bool,
    /// List of operators to allow. Valid values: `"!!"`, `"~"`, `"+"`, `"-"`, `"- -"`, `"*"`
    #[schemars(with = "Vec<String>")]
    allow: AllowedOperators,
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct AllowedOperators: u8 {
        const DOUBLE_NOT = 1 << 0;    // !!
        const TILDE = 1 << 1;         // ~
        const PLUS = 1 << 2;          // +
        const DOUBLE_MINUS = 1 << 3;  // - -
        const MINUS = 1 << 4;         // -
        const ASTERISK = 1 << 5;      // *
    }
}

impl<'de> Deserialize<'de> for AllowedOperators {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::{Error, SeqAccess, Visitor};

        struct AllowedOperatorsVisitor;

        impl<'de> Visitor<'de> for AllowedOperatorsVisitor {
            type Value = AllowedOperators;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a sequence of operator strings")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let mut flags = AllowedOperators::empty();
                while let Some(s) = seq.next_element::<CompactStr>()? {
                    match s.as_str() {
                        "!!" => flags |= AllowedOperators::DOUBLE_NOT,
                        "~" => flags |= AllowedOperators::TILDE,
                        "+" => flags |= AllowedOperators::PLUS,
                        "- -" => flags |= AllowedOperators::DOUBLE_MINUS,
                        "-" => flags |= AllowedOperators::MINUS,
                        "*" => flags |= AllowedOperators::ASTERISK,
                        other => {
                            return Err(A::Error::custom(format!(
                                "Invalid operator '{other}' in allow list. Valid values are: \"!!\", \"~\", \"+\", \"- -\", \"-\", \"*\""
                            )));
                        }
                    }
                }
                Ok(flags)
            }
        }

        deserializer.deserialize_seq(AllowedOperatorsVisitor)
    }
}

impl Default for NoImplicitCoercionConfig {
    fn default() -> Self {
        Self {
            boolean: true,
            number: true,
            string: true,
            disallow_template_shorthand: false,
            allow: AllowedOperators::empty(),
        }
    }
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct NoImplicitCoercion(Box<NoImplicitCoercionConfig>);

impl std::ops::Deref for NoImplicitCoercion {
    type Target = NoImplicitCoercionConfig;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow shorthand type conversions using operators like `!!`, unary `+`, and `"" +`.
    ///
    /// ### Why is this bad?
    ///
    /// Implicit type coercions using operators can be less clear than using explicit
    /// type conversion functions like `Boolean()`, `Number()`, and `String()`.
    /// Using explicit conversions makes the intent clearer and the code more readable.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// var b = !!foo;
    /// var n = +foo;
    /// var s = "" + foo;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// var b = Boolean(foo);
    /// var n = Number(foo);
    /// var s = String(foo);
    /// ```
    NoImplicitCoercion,
    eslint,
    style,
    conditional_fix_suggestion,
    config = NoImplicitCoercionConfig,
    version = "1.33.0",
    short_description =
        "Disallow shorthand type conversions using operators like `!!`, unary `+`, and `\"\" +`.",
);

impl Rule for NoImplicitCoercion {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::UnaryExpression(unary_expr) => {
                // Check for !!foo (boolean coercion)
                if self.boolean
                    && unary_expr.operator == UnaryOperator::LogicalNot
                    && !self.is_allowed(AllowedOperators::DOUBLE_NOT)
                    && let Expression::UnaryExpression(inner) =
                        unary_expr.argument.without_parentheses()
                    && inner.operator == UnaryOperator::LogicalNot
                {
                    report_coercion(ctx, node.scope_id(), unary_expr.span, CoercionKind::Boolean, &inner.argument);
                    return;
                }

                // Check for +foo (number coercion) - but not for numeric literals
                if self.number
                    && unary_expr.operator == UnaryOperator::UnaryPlus
                    && !self.is_allowed(AllowedOperators::PLUS)
                    && !is_numeric_literal(&unary_expr.argument)
                    && !is_already_numeric(&unary_expr.argument)
                {
                    report_coercion(ctx, node.scope_id(), unary_expr.span, CoercionKind::Number, &unary_expr.argument);
                    return;
                }

                // Check for - -foo (number coercion via double negation)
                if self.number
                    && unary_expr.operator == UnaryOperator::UnaryNegation
                    && !self.is_allowed(AllowedOperators::DOUBLE_MINUS)
                    && let Expression::UnaryExpression(inner) =
                        unary_expr.argument.without_parentheses()
                    && inner.operator == UnaryOperator::UnaryNegation
                    && !is_numeric_literal(&inner.argument)
                    && !is_already_numeric(&inner.argument)
                {
                    report_coercion(ctx, node.scope_id(), unary_expr.span, CoercionKind::Number, &inner.argument);
                    return;
                }

                // Check for ~foo.indexOf() (boolean coercion)
                if self.boolean
                    && unary_expr.operator == UnaryOperator::BitwiseNot
                    && !self.is_allowed(AllowedOperators::TILDE)
                    && is_indexof_call(&unary_expr.argument)
                {
                    ctx.diagnostic(boolean_coercion_diagnostic(unary_expr.span));
                }
            }
            AstKind::BinaryExpression(bin_expr) => {
                // Check for foo * 1 or 1 * foo (number coercion)
                if self.number
                    && bin_expr.operator == BinaryOperator::Multiplication
                    && !self.is_allowed(AllowedOperators::ASTERISK)
                {
                    let left_is_one = bin_expr.left.without_parentheses().is_number_value(1.0);
                    let right_is_one = bin_expr.right.without_parentheses().is_number_value(1.0);

                    if left_is_one && !is_already_numeric(&bin_expr.right) {
                        // Check if this is part of a larger expression like `1 * a / 2`
                        // We should still report `1 * a` in such cases
                        report_coercion(ctx, node.scope_id(), bin_expr.span, CoercionKind::Number, &bin_expr.right);
                        return;
                    }
                    if right_is_one
                        && !is_already_numeric(&bin_expr.left)
                        && !is_part_of_larger_binary_expression(ctx, node)
                    {
                        report_coercion(ctx, node.scope_id(), bin_expr.span, CoercionKind::Number, &bin_expr.left);
                        return;
                    }
                }

                // Check for foo - 0 (number coercion)
                if self.number
                    && bin_expr.operator == BinaryOperator::Subtraction
                    && !self.is_allowed(AllowedOperators::MINUS)
                    && bin_expr.right.is_number_0()
                    && !is_already_numeric(&bin_expr.left)
                {
                    report_coercion(ctx, node.scope_id(), bin_expr.span, CoercionKind::Number, &bin_expr.left);
                    return;
                }

                // Check for "" + foo or foo + "" (string coercion)
                if self.string
                    && bin_expr.operator == BinaryOperator::Addition
                    && !self.is_allowed(AllowedOperators::PLUS)
                {
                    let left_is_empty_string = is_empty_string(&bin_expr.left);
                    let right_is_empty_string = is_empty_string(&bin_expr.right);

                    if left_is_empty_string && !is_string_literal_or_string_call(&bin_expr.right) {
                        report_coercion(ctx, node.scope_id(), bin_expr.span, CoercionKind::String, &bin_expr.right);
                        return;
                    }
                    if right_is_empty_string && !is_string_literal_or_string_call(&bin_expr.left) {
                        report_coercion(ctx, node.scope_id(), bin_expr.span, CoercionKind::String, &bin_expr.left);
                    }
                }
            }
            AstKind::AssignmentExpression(assign_expr)
                // Check for foo += "" (string coercion)
                if self.string
                    && assign_expr.operator == AssignmentOperator::Addition
                    && !self.is_allowed(AllowedOperators::PLUS)
                    && is_empty_string(&assign_expr.right)
                => {
                    ctx.diagnostic(string_coercion_diagnostic(assign_expr.span));
                }
            AstKind::TemplateLiteral(template)
                // Check for `${foo}` (string coercion via template literal)
                // Skip if this is a tagged template literal (e.g., tag`${foo}`)
                if self.string
                    && self.disallow_template_shorthand
                    && template.quasis.len() == 2
                    && template.expressions.len() == 1
                    && !is_tagged_template(ctx, node)
                => {
                    let first_quasi = &template.quasis[0];
                    let last_quasi = &template.quasis[1];

                    // Only an empty cooked value is shorthand coercion. Whitespace is part of the
                    // resulting string and must not be discarded by the fixer.
                    let first_is_empty = first_quasi
                        .value
                        .cooked
                        .as_ref()
                        .is_some_and(|s| s.is_empty());
                    let last_is_empty = last_quasi
                        .value
                        .cooked
                        .as_ref()
                        .is_some_and(|s| s.is_empty());

                    if first_is_empty && last_is_empty {
                        let expr = &template.expressions[0];
                        // Don't warn if the expression is already a string literal or String() call
                        if !is_string_literal_or_string_call(expr) {
                            report_coercion(ctx, node.scope_id(), template.span(), CoercionKind::String, expr);
                        }
                    }
                }
            _ => {}
        }
    }
}

impl NoImplicitCoercion {
    fn is_allowed(&self, flag: AllowedOperators) -> bool {
        self.allow.contains(flag)
    }
}

fn is_numeric_literal(expr: &Expression) -> bool {
    expr.without_parentheses().is_number_literal()
}

fn is_empty_string(expr: &Expression) -> bool {
    match expr.without_parentheses() {
        Expression::StringLiteral(lit) => lit.value.is_empty(),
        Expression::TemplateLiteral(template) => {
            template.is_no_substitution_template() && template.quasis[0].value.raw.is_empty()
        }
        _ => false,
    }
}

/// Checks if an expression already evaluates to a number, meaning
/// implicit coercion patterns like `* 1` or `- 0` would be redundant.
fn is_already_numeric(expr: &Expression) -> bool {
    match expr.without_parentheses() {
        Expression::CallExpression(call) => {
            call.callee.is_specific_id("Number")
                || call.callee.is_specific_id("parseInt")
                || call.callee.is_specific_id("parseFloat")
        }
        Expression::NumericLiteral(_) | Expression::BigIntLiteral(_) => true,
        // Binary arithmetic operations always return numbers
        Expression::BinaryExpression(bin) => {
            matches!(
                bin.operator,
                BinaryOperator::Multiplication
                    | BinaryOperator::Division
                    | BinaryOperator::Remainder
                    | BinaryOperator::Subtraction
                    | BinaryOperator::Exponential
            )
        }
        // Unary +/- already return numbers
        Expression::UnaryExpression(unary) => {
            matches!(unary.operator, UnaryOperator::UnaryPlus | UnaryOperator::UnaryNegation)
        }
        _ => false,
    }
}

fn is_string_literal_or_string_call(expr: &Expression) -> bool {
    match expr.without_parentheses() {
        Expression::StringLiteral(_) | Expression::TemplateLiteral(_) => true,
        Expression::CallExpression(call) => call.callee.is_specific_id("String"),
        _ => false,
    }
}

fn is_indexof_call(expr: &Expression) -> bool {
    match expr.without_parentheses() {
        Expression::CallExpression(call) => {
            let callee = call.callee.without_parentheses();
            if let Expression::StaticMemberExpression(member) = callee {
                return matches!(member.property.name.as_str(), "indexOf" | "lastIndexOf");
            }
            if let Expression::ChainExpression(chain) = callee
                && let ChainElement::StaticMemberExpression(member) = &chain.expression
            {
                return matches!(member.property.name.as_str(), "indexOf" | "lastIndexOf");
            }
            false
        }
        Expression::ChainExpression(chain) => {
            if let ChainElement::CallExpression(call) = &chain.expression
                && let Expression::StaticMemberExpression(member) =
                    call.callee.without_parentheses()
            {
                return matches!(member.property.name.as_str(), "indexOf" | "lastIndexOf");
            }
            false
        }
        _ => false,
    }
}

/// Checks if a TemplateLiteral node is part of a TaggedTemplateExpression
fn is_tagged_template(ctx: &LintContext, node: &AstNode) -> bool {
    matches!(ctx.nodes().parent_kind(node.id()), AstKind::TaggedTemplateExpression(_))
}

/// Checks if a BinaryExpression is nested inside another arithmetic BinaryExpression
/// that uses the numeric result (division, multiplication, etc.).
/// Used to distinguish `foo * 1` (standalone coercion) from `foo * 1 / 2` (part of math expression).
/// Note: Addition is NOT included because `foo * 1 + bar` might be using `* 1` to ensure
/// numeric addition instead of string concatenation.
fn is_part_of_larger_binary_expression(ctx: &LintContext, node: &AstNode) -> bool {
    if let AstKind::BinaryExpression(parent_bin) = ctx.nodes().parent_kind(node.id()) {
        matches!(
            parent_bin.operator,
            BinaryOperator::Multiplication
                | BinaryOperator::Division
                | BinaryOperator::Remainder
                | BinaryOperator::Subtraction
                | BinaryOperator::Exponential
        )
    } else {
        false
    }
}

#[test]
fn test() {
    use crate::{fixer::FixKind, tester::Tester};

    let pass = vec![
        ("Boolean(foo)", None),
        ("foo.indexOf(1) !== -1", None),
        ("foo.lastIndexOf(1) !== -1", None),
        ("Number(foo)", None),
        ("parseInt(foo)", None),
        ("parseFloat(foo)", None),
        ("String(foo)", None),
        ("!foo", None),
        ("~foo", None),
        ("-foo", None),
        ("+1234", None),
        ("-1234", None),
        ("- -1234", None),
        ("+Number(lol)", None),
        ("-parseFloat(lol)", None),
        ("2 * foo", None),
        ("1 * 1234", None),
        ("123 - 0", None),
        ("1 * Number(foo)", None),
        ("1 * parseInt(foo)", None),
        ("1 * parseFloat(foo)", None),
        ("Number(foo) * 1", None),
        ("Number(foo) - 0", None),
        ("parseInt(foo) * 1", None),
        ("parseFloat(foo) * 1", None),
        ("- -Number(foo)", None),
        ("1 * 1234 * 678 * Number(foo)", None),
        ("1 * 1234 * 678 * parseInt(foo)", None),
        ("(1 - 0) * parseInt(foo)", None),
        ("1234 * 1 * 678 * Number(foo)", None),
        ("1234 * 1 * Number(foo) * Number(bar)", None),
        ("1234 * 1 * Number(foo) * parseInt(bar)", None),
        ("1234 * 1 * Number(foo) * parseFloat(bar)", None),
        ("1234 * 1 * parseInt(foo) * parseFloat(bar)", None),
        ("1234 * 1 * parseInt(foo) * Number(bar)", None),
        ("1234 * 1 * parseFloat(foo) * Number(bar)", None),
        ("1234 * Number(foo) * 1 * Number(bar)", None),
        ("1234 * parseInt(foo) * 1 * Number(bar)", None),
        ("1234 * parseFloat(foo) * 1 * parseInt(bar)", None),
        ("1234 * parseFloat(foo) * 1 * Number(bar)", None),
        ("(- -1234) * (parseFloat(foo) - 0) * (Number(bar) - 0)", None),
        ("1234*foo*1", None),
        ("1234*1*foo", None),
        ("1234*bar*1*foo", None),
        ("1234*1*foo*bar", None),
        ("1234*1*foo*Number(bar)", None),
        ("1234*1*Number(foo)*bar", None),
        ("1234*1*parseInt(foo)*bar", None),
        ("0 + foo", None),
        ("~foo.bar()", None),
        ("foo + 'bar'", None),
        ("foo + `${bar}`", None),
        ("!!foo", Some(serde_json::json!([{ "boolean": false }]))),
        ("~foo.indexOf(1)", Some(serde_json::json!([{ "boolean": false }]))),
        ("~foo.lastIndexOf(1)", Some(serde_json::json!([{ "boolean": false }]))),
        ("+foo", Some(serde_json::json!([{ "number": false }]))),
        ("-(-foo)", Some(serde_json::json!([{ "number": false }]))),
        ("foo - 0", Some(serde_json::json!([{ "number": false }]))),
        ("1*foo", Some(serde_json::json!([{ "number": false }]))),
        (r#"""+foo"#, Some(serde_json::json!([{ "string": false }]))),
        (r#"foo += """#, Some(serde_json::json!([{ "string": false }]))),
        ("var a = !!foo", Some(serde_json::json!([{ "boolean": true, "allow": ["!!"] }]))),
        ("var a = ~foo.indexOf(1)", Some(serde_json::json!([{ "boolean": true, "allow": ["~"] }]))),
        (
            "var a = ~foo.lastIndexOf(1)",
            Some(serde_json::json!([{ "boolean": true, "allow": ["~"] }])),
        ),
        ("var a = ~foo", Some(serde_json::json!([{ "boolean": true }]))),
        ("var a = 1 * foo", Some(serde_json::json!([{ "boolean": true, "allow": ["*"] }]))),
        ("- -foo", Some(serde_json::json!([{ "number": true, "allow": ["- -"] }]))),
        ("foo - 0", Some(serde_json::json!([{ "number": true, "allow": ["-"] }]))),
        ("var a = +foo", Some(serde_json::json!([{ "boolean": true, "allow": ["+"] }]))),
        (
            r#"var a = "" + foo"#,
            Some(serde_json::json!([{ "boolean": true, "string": true, "allow": ["+"] }])),
        ),
        ("'' + 'foo'", None),
        ("`` + 'foo'", None),
        ("'' + `${foo}`", None),
        ("'foo' + ''", None),
        ("'foo' + ``", None),
        ("`${foo}` + ''", None),
        ("foo += 'bar'", None),
        ("foo += `${bar}`", None),
        ("`a${foo}`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        ("`${foo}b`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        ("` ${foo}`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        ("`${foo} `", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        (r"`\n${foo}`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        (r"`${foo}\t`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        (
            r"`\\
			${foo}`",
            Some(serde_json::json!([{ "disallowTemplateShorthand": true }])),
        ),
        (
            r"`${foo}\\
			`",
            Some(serde_json::json!([{ "disallowTemplateShorthand": true }])),
        ),
        ("`${foo}${bar}`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        ("tag`${foo}`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        ("`${foo}`", None),
        ("`${foo}`", Some(serde_json::json!([{}]))),
        ("`${foo}`", Some(serde_json::json!([{ "disallowTemplateShorthand": false }]))),
        ("+42", None),
        ("'' + String(foo)", None),
        ("String(foo) + ''", None),
        ("`` + String(foo)", None),
        ("String(foo) + ``", None),
        ("`${'foo'}`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        ("`${`foo`}`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        ("`${String(foo)}`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        ("console.log(Math.PI * 1/4)", None),
        ("a * 1 / 2", None),
        ("a * 1 / b", None),
    ];

    let fail = vec![
        ("!!foo", None),
        ("!!(foo + bar)", None),
        ("!!(foo + bar); var Boolean = null", None),
        ("~foo.indexOf(1)", None),
        ("~foo.bar.indexOf(2)", None),
        ("~foo.lastIndexOf(1)", None),
        ("~foo.bar.lastIndexOf(2)", None),
        ("~foo?.lastIndexOf(1)", None),
        ("+foo", None),
        ("-(-foo)", None),
        ("+foo.bar", None),
        ("1*foo", None),
        ("foo*1", None),
        ("1*foo.bar", None),
        ("foo.bar-0", None),
        (r#"""+foo"#, None),
        ("``+foo", None),
        (r#"foo+"""#, None),
        ("foo+``", None),
        (r#"""+foo.bar"#, None),
        ("``+foo.bar", None),
        (r#"foo.bar+"""#, None),
        ("foo.bar+``", None),
        ("`${foo}`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        ("`\\\n${foo}`", Some(serde_json::json!([{ "disallowTemplateShorthand": true }]))),
        (r#"foo += """#, None),
        ("foo += ``", None),
        ("var a = !!foo", Some(serde_json::json!([{ "boolean": true, "allow": ["~"] }]))),
        (
            "var a = ~foo.indexOf(1)",
            Some(serde_json::json!([{ "boolean": true, "allow": ["!!"] }])),
        ),
        ("var a = 1 * foo", Some(serde_json::json!([{ "boolean": true, "allow": ["+"] }]))),
        ("var a = +foo", Some(serde_json::json!([{ "boolean": true, "allow": ["*"] }]))),
        (r#"var a = "" + foo"#, Some(serde_json::json!([{ "boolean": true, "allow": ["*"] }]))),
        ("var a = `` + foo", Some(serde_json::json!([{ "boolean": true, "allow": ["*"] }]))),
        ("typeof+foo", None),
        ("typeof +foo", None),
        ("let x ='' + 1n;", None),
        ("~foo?.indexOf(1)", None),
        ("~(foo?.indexOf)(1)", None),
        ("1 * a / 2", None),
        ("(a * 1) / 2", None),
        ("a * 1 / (b * 1)", None),
        ("a * 1 + 2", None),
        ("function f(Boolean) { return !!(foo + bar); }", None),
        ("const enabled = !!(0, 1);", None),
        ("const present = !(!value);", None),
        ("typeof!!foo", None),
    ];

    let fix = vec![
        ("!!foo", "Boolean(foo)", None, FixKind::SafeFix),
        ("!!(foo + bar)", "Boolean(foo + bar)", None, FixKind::SafeFix),
        (
            "var a = !!foo",
            "var a = Boolean(foo)",
            Some(serde_json::json!([{ "boolean": true, "allow": ["~"] }])),
            FixKind::SafeFix,
        ),
        (
            "`${foo}`",
            "String(foo)",
            Some(serde_json::json!([{ "disallowTemplateShorthand": true }])),
            FixKind::Suggestion,
        ),
        (
            "function f(Boolean) { return !!(foo + bar); }",
            "function f(Boolean) { return !!(foo + bar); }",
            None,
            FixKind::All,
        ),
        (
            "function f(Number) { return +(foo); }",
            "function f(Number) { return +(foo); }",
            None,
            FixKind::All,
        ),
        (
            "function f(String) { return `` + foo; }",
            "function f(String) { return `` + foo; }",
            None,
            FixKind::All,
        ),
        ("{ let Boolean; !!foo; }", "{ let Boolean; !!foo; }", None, FixKind::All),
        ("const enabled = !!(0, 1);", "const enabled = Boolean((0, 1));", None, FixKind::SafeFix),
        ("const present = !(!value);", "const present = Boolean(value);", None, FixKind::SafeFix),
        ("typeof!!foo", "typeof Boolean(foo)", None, FixKind::SafeFix),
        (
            "const text = '' + Symbol('id');",
            "const text = '' + Symbol('id');",
            None,
            FixKind::SafeFix,
        ),
        (
            "const text = '' + Symbol('id');",
            "const text = String(Symbol('id'));",
            None,
            FixKind::Suggestion,
        ),
        ("const value = +input;", "const value = +input;", None, FixKind::SafeFix),
        ("const value = +input;", "const value = Number(input);", None, FixKind::Suggestion),
        ("const value = - -input;", "const value = Number(input);", None, FixKind::Suggestion),
        ("const value = input * 1;", "const value = Number(input);", None, FixKind::Suggestion),
        ("const value = input - 0;", "const value = Number(input);", None, FixKind::Suggestion),
        (
            "const value = +(0, input);",
            "const value = Number((0, input));",
            None,
            FixKind::Suggestion,
        ),
        ("typeof+foo", "typeof Number(foo)", None, FixKind::Suggestion),
        ("!!(/* keep */ value)", "!!(/* keep */ value)", None, FixKind::All),
        ("!/* keep */!value", "!/* keep */!value", None, FixKind::All),
        ("value /* keep */ * 1", "value /* keep */ * 1", None, FixKind::All),
        ("!!(a /* keep */ && b)", "Boolean(a /* keep */ && b)", None, FixKind::SafeFix),
    ];
    Tester::new(NoImplicitCoercion::NAME, NoImplicitCoercion::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
