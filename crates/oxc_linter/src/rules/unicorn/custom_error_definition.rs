use oxc_ast::{
    AstKind,
    ast::{
        Argument, AssignmentTarget, CallExpression, Class, ClassElement, Expression, FunctionBody,
        MemberExpression, MethodDefinition, ObjectPropertyKind, PropertyDefinition, Statement,
    },
    match_member_expression,
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_str::JSStr;

use crate::{AstNode, ast_util, context::LintContext, rule::Rule, utils::BUILT_IN_ERRORS};

fn invalid_class_name_diagnostic(span: Span, expected: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Invalid class name, use `{expected}`.")).with_label(span)
}

fn missing_super_call_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Missing call to `super()` in constructor.").with_label(span)
}

fn invalid_name_property_diagnostic(span: Span, name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("The `name` property should be set to `{name}`.")).with_label(span)
}

fn pass_message_to_super_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Pass the error message to `super()` instead of setting `this.message`.")
        .with_label(span)
}

fn invalid_export_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Exported error name should match error class").with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct CustomErrorDefinition;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Checks how classes extend `Error` and other error types.
    ///
    /// ### Why is this bad?
    ///
    /// Incorrectly defined custom errors can lead to unexpected behavior when
    /// catching and identifying errors. Missing `super()` calls, wrong `name`
    /// property values, or non-standard class names make error handling unreliable.
    ///
    /// Constructors for native errors that accept `ErrorOptions` should forward
    /// `options` as the second argument to `super()`. Passing a message to
    /// `super()` creates an own property that shadows a custom `message` accessor.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// class CustomError extends Error {
    /// 	constructor(message, options) {
    /// 		super(message, options);
    /// 		// The `this.message` assignment is useless as it's already set via the `super()` call.
    /// 		this.message = message;
    /// 		this.name = 'CustomError';
    /// 	}
    /// }
    ///
    /// class CustomError extends Error {
    /// 	constructor(message, options) {
    /// 		super(undefined, options);
    /// 		// Pass the error message to `super()` instead of setting `this.message`.
    /// 		this.message = message;
    /// 		this.name = 'CustomError';
    /// 	}
    /// }
    ///
    /// class CustomError extends Error {
    /// 	constructor(message, options) {
    /// 		super(message, options);
    /// 		// No `name` property set. The name property is needed so the
    /// 		// error shows up as `[CustomError: foo]` and not `[Error: foo]`.
    /// 	}
    /// }
    ///
    /// class CustomError extends Error {
    /// 	constructor(message, options) {
    /// 		super(message, options);
    /// 		// Use a string literal to set the `name` property as it will not change after minifying.
    /// 		this.name = this.constructor.name;
    /// 	}
    /// }
    ///
    /// class CustomError extends Error {
    /// 	constructor(message, options) {
    /// 		super(message, options);
    /// 		// The `name` property should be set to the class name.
    /// 		this.name = 'MyError';
    /// 	}
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// class CustomError extends Error {
    /// 	constructor(message, options) {
    /// 		super(message, options);
    /// 		this.name = 'CustomError';
    /// 	}
    /// }
    ///
    /// class CustomError extends Error {
    ///	    constructor() {
    ///		    super('My custom error');
    ///		    this.name = 'CustomError';
    ///	    }
    /// }
    ///
    /// class CustomError extends TypeError {
    ///	    constructor() {
    ///		    super();
    ///		    this.name = 'CustomError';
    ///     }
    /// }
    ///
    /// class CustomError extends Error {
    /// 	name = 'CustomError';
    /// }
    /// ```
    CustomErrorDefinition,
    unicorn,
    style,
    pending,
    version = "1.57.0",
    short_description = "Enforce correct `Error` subclassing.",
);

impl Rule for CustomErrorDefinition {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        if let AstKind::Class(class) = node.kind() {
            check_class(class, node, ctx);
        }
    }
}

fn check_export_assignment(
    class: &Class,
    exports_property_span: Span,
    exports_property_name: &str,
    ctx: &LintContext,
) {
    if !has_valid_super_class(class) {
        return;
    }

    let Some(id) = &class.id else {
        return;
    };

    let error_name = id.name.as_str();
    if exports_property_name != error_name {
        ctx.diagnostic(invalid_export_diagnostic(exports_property_span));
    }
}

fn check_class<'a>(class: &Class<'a>, node: &AstNode<'a>, ctx: &LintContext<'a>) {
    if class.r#abstract || !has_valid_super_class(class) {
        return;
    }

    if let Some((exports_property_span, exports_property_name)) =
        get_export_assignment_info(node, ctx)
    {
        check_export_assignment(class, exports_property_span, exports_property_name, ctx);
    }

    let Some(id) = &class.id else {
        return;
    };

    let name = id.name.as_str();
    let expected_class_name = get_class_name(name);

    if name != expected_class_name {
        ctx.diagnostic(invalid_class_name_diagnostic(id.span, &expected_class_name));
    }

    let mut constructor = None;
    let mut name_property = None;
    let mut has_message_getter = false;
    let mut has_message_setter = false;
    for element in &class.body.body {
        match element {
            ClassElement::MethodDefinition(method) if method.kind.is_constructor() => {
                if constructor.is_none() || method.value.body.is_some() {
                    constructor = Some(method.as_ref());
                }
            }
            ClassElement::MethodDefinition(method)
                if !method.r#static && method.key.is_specific_id("message") =>
            {
                has_message_getter |= method.kind.is_get();
                has_message_setter |= method.kind.is_set();
            }
            ClassElement::PropertyDefinition(prop)
                if name_property.is_none() && is_name_property_definition(prop) =>
            {
                name_property = Some(prop.as_ref());
            }
            _ => {}
        }
    }

    let Some(constructor_method) = constructor else {
        if is_valid_name_property(name_property, name) {
            return;
        }

        if let Some(prop) = name_property {
            let span = prop.value.as_ref().map_or(prop.span, oxc_span::GetSpan::span);
            ctx.diagnostic(invalid_name_property_diagnostic(span, name));
        } else {
            ctx.diagnostic(invalid_name_property_diagnostic(class.span, name));
        }
        return;
    };

    let Some(body) = &constructor_method.value.body else {
        return;
    };

    let statements = &body.statements;

    let has_message_accessor = has_message_getter || has_message_setter;
    let super_call = check_super_call(body, has_message_getter, has_message_setter, ctx);

    let name_assignment = statements.iter().find(|s| is_this_assignment(s, "name"));

    let invalid_name_span = if let Some(name_stmt) = name_assignment {
        let Statement::ExpressionStatement(expr_stmt) = name_stmt else {
            return;
        };
        let Expression::AssignmentExpression(assign) = &expr_stmt.expression else {
            return;
        };

        (!is_expected_string_literal(&assign.right, name)).then_some(assign.right.span())
    } else if let Some(prop) = name_property {
        let span = prop.value.as_ref().map_or(prop.span, oxc_span::GetSpan::span);
        match &prop.value {
            Some(value) => (!is_expected_string_literal(value, name)).then_some(span),
            None => Some(span),
        }
    } else {
        Some(body.span)
    };

    if let Some(span) = invalid_name_span {
        ctx.diagnostic(invalid_name_property_diagnostic(span, name));
    } else if let Some(call) = super_call
        && name == expected_class_name
        && has_standard_error_options(class)
    {
        check_error_options(constructor_method, call, has_message_accessor, ctx);
    }
}

fn check_super_call<'a>(
    body: &'a FunctionBody<'a>,
    has_message_getter: bool,
    has_message_setter: bool,
    ctx: &LintContext,
) -> Option<&'a CallExpression<'a>> {
    let Some((call, span)) = body.statements.iter().find_map(get_super_call) else {
        ctx.diagnostic(missing_super_call_diagnostic(body.span));
        return None;
    };
    if (has_message_getter || has_message_setter)
        && let Some(message) = call.arguments.first()
        && !message.as_expression().is_some_and(|expr| expr.is_specific_id("undefined"))
    {
        ctx.diagnostic(OxcDiagnostic::warn(
            "Do not pass the error message to `super()` when the class defines a `message` accessor.",
        ).with_label(span));
        return None;
    }
    if !has_message_setter
        && let Some(assignment) = body.statements.iter().find(|s| is_this_assignment(s, "message"))
    {
        if has_message_getter {
            ctx.diagnostic(OxcDiagnostic::warn(
                "Do not assign to `this.message` when the class defines a `message` getter without a setter.",
            ).with_label(assignment.span()));
        } else {
            ctx.diagnostic(pass_message_to_super_diagnostic(span));
        }
        return None;
    }
    Some(call)
}

fn has_standard_error_options(class: &Class) -> bool {
    let Some(base) = class.heritage_expression() else { return false };
    let name = match base.get_inner_expression() {
        Expression::Identifier(id) => id.name.as_str(),
        Expression::StaticMemberExpression(member)
            if member.object.is_specific_id("globalThis") =>
        {
            member.property.name.as_str()
        }
        _ => return false,
    };
    BUILT_IN_ERRORS.contains(&name)
        && !matches!(name, "AggregateError" | "SuppressedError" | "InternalError")
}

fn check_error_options(
    constructor: &MethodDefinition,
    call: &CallExpression,
    has_message_accessor: bool,
    ctx: &LintContext,
) {
    let params = &constructor.value.params;
    let Some(first) = params.items.first() else { return };
    let Some(first_name) = first.pattern.get_identifier_name() else { return };
    let has_options = params
        .items
        .iter()
        .any(|param| param.pattern.get_identifier_name().is_some_and(|name| name == "options"));
    let inline_options = first_name != "options" && has_inline_options(call, has_options);
    if !has_options {
        if inline_options {
            return;
        }
        let diagnostic = if params.parameters_count() == 1 {
            OxcDiagnostic::warn("Error constructors should accept an `options` parameter.")
                .with_label(first.span)
        } else {
            OxcDiagnostic::warn(
                "Error constructors should use a non-rest parameter named `options`.",
            )
            .with_label(constructor.key.span())
        };
        ctx.diagnostic(diagnostic);
        return;
    }

    let argument_is = |index: usize, name: &str| {
        call.arguments
            .get(index)
            .and_then(Argument::as_expression)
            .is_some_and(|expr| expr.is_specific_id(name))
    };
    if !has_message_accessor && first_name == "message" && !argument_is(0, "message") {
        ctx.diagnostic(
            OxcDiagnostic::warn("Pass the error message to `super()` as the first argument.")
                .with_label(call.span),
        );
    } else if !inline_options && !argument_is(1, "options") {
        ctx.diagnostic(
            OxcDiagnostic::warn("Pass `options` to `super()` as the second argument.")
                .with_label(call.span),
        );
    }
}

fn has_inline_options(call: &CallExpression, has_options: bool) -> bool {
    let [message, options] = call.arguments.as_slice() else { return false };
    let Some(Expression::ObjectExpression(object)) =
        options.as_expression().map(Expression::get_inner_expression)
    else {
        return false;
    };
    let [ObjectPropertyKind::ObjectProperty(prop)] = object.properties.as_slice() else {
        return false;
    };
    if !prop.key.is_specific_static_name("cause") {
        return false;
    }
    if has_options {
        return matches!(prop.value.get_member_expr(), Some(MemberExpression::StaticMemberExpression(member)) if member.object.is_specific_id("options") && member.property.name == "cause");
    }
    message.as_expression().is_some_and(|expr| {
        let expr = expr.get_inner_expression();
        matches!(expr, Expression::StringLiteral(_)) || expr.is_no_substitution_template()
    })
}

fn get_export_assignment_info<'a>(
    node: &AstNode<'a>,
    ctx: &LintContext<'a>,
) -> Option<(Span, &'a str)> {
    let AstKind::AssignmentExpression(assign) =
        ast_util::iter_outer_expressions(ctx.nodes(), node.id()).next()?
    else {
        return None;
    };

    let AssignmentTarget::StaticMemberExpression(member) = &assign.left else {
        return None;
    };

    let Expression::Identifier(obj_ident) = &member.object else {
        return None;
    };

    (obj_ident.name.as_str() == "exports")
        .then_some((member.property.span, member.property.name.as_str()))
}

fn get_class_name(name: &str) -> String {
    let uppered = upper_first(name);

    if let Some(stripped) = strip_suffix_case_insensitive(&uppered, "error") {
        format!("{stripped}Error")
    } else {
        format!("{uppered}Error")
    }
}

fn strip_suffix_case_insensitive<'a>(value: &'a str, suffix: &str) -> Option<&'a str> {
    let start = value.len().checked_sub(suffix.len())?;
    let (prefix, value_suffix) = value.split_at_checked(start)?;
    value_suffix.eq_ignore_ascii_case(suffix).then_some(prefix)
}

fn is_name_property_definition(prop: &PropertyDefinition) -> bool {
    !prop.r#static && prop.key.is_specific_literal_name("name")
}

fn is_valid_super_class_name(name: &str) -> bool {
    let Some(prefix) = name.strip_suffix("Error") else {
        return false;
    };

    let bytes = prefix.as_bytes();
    let mut index = 0;

    while index < bytes.len() {
        if !bytes[index].is_ascii_uppercase() {
            return false;
        }

        index += 1;

        while index < bytes.len()
            && (bytes[index].is_ascii_lowercase() || bytes[index].is_ascii_digit())
        {
            index += 1;
        }
    }

    true
}

fn has_valid_super_class(class: &Class) -> bool {
    let Some(super_class) = class.heritage_expression() else {
        return false;
    };
    let name = match super_class.get_inner_expression() {
        Expression::Identifier(ident) => Some(ident.name.as_str()),
        e @ match_member_expression!(Expression) => {
            e.to_member_expression().static_property_name().and_then(JSStr::as_str)
        }
        _ => None,
    };
    name.is_some_and(is_valid_super_class_name)
}

fn upper_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().chain(chars).collect(),
    }
}

fn get_super_call<'a>(stmt: &'a Statement<'a>) -> Option<(&'a CallExpression<'a>, Span)> {
    let Statement::ExpressionStatement(stmt) = stmt else { return None };
    let Expression::CallExpression(call) = stmt.expression.get_inner_expression() else {
        return None;
    };
    matches!(&call.callee, Expression::Super(_)).then_some((call, stmt.span))
}

fn is_this_assignment(stmt: &Statement, prop_name: &str) -> bool {
    let Statement::ExpressionStatement(expr_stmt) = stmt else { return false };
    let Expression::AssignmentExpression(assign) = &expr_stmt.expression else { return false };

    if let AssignmentTarget::StaticMemberExpression(member) = &assign.left {
        matches!(&member.object, Expression::ThisExpression(_))
            && member.property.name.as_str() == prop_name
    } else {
        false
    }
}

fn is_valid_name_property(name_property: Option<&PropertyDefinition>, class_name: &str) -> bool {
    if let Some(prop) = name_property
        && let Some(Expression::StringLiteral(lit)) = &prop.value
    {
        return lit.value == class_name;
    }

    false
}

fn is_expected_string_literal(expr: &Expression, expected: &str) -> bool {
    matches!(expr, Expression::StringLiteral(lit) if lit.value == expected)
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "class Foo { }",
        "class Foo extends Bar { }",
        "class Foo extends Bar() { }",
        "const Foo = class { }",
        r"const FooError = class extends Error {
            constructor(message) {
                super(message);
                this.name = 'FooError';
            }
        }",
        r"class FooError extends Http.ProtocolError {
            constructor(message) {
                super(message);
                this.name = 'FooError';
            }
        }",
        r"class FooError extends Error {
            constructor(message, options) {
                super(message, options);
                this.name = 'FooError';
            }
        }",
        r"class FooError extends Error {
            constructor() {
                super('My super awesome Foo Error');
                this.name = 'FooError';
            }
        }",
        r"class FooError extends TypeError {
            constructor() {
                super();
                this.name = 'FooError';
            }
        }",
        r"class FooError extends Error {
            name = 'FooError';
        }",
        r"export class FooError extends TypeError {
            constructor() {
                super();
                this.name = 'FooError';
            }
        };",
        r"export default class FooError extends TypeError {
            constructor() {
                super();
                this.name = 'FooError';
            }
        };",
        r"module.exports = class FooError extends TypeError {
            constructor() {
                super();
                this.name = 'FooError';
            }
        };",
        r"exports.FooError = class FooError extends TypeError {
            constructor() {
                super();
                this.name = 'FooError';
            }
        };",
        r"exports.FooError = (class FooError extends TypeError {
            constructor() {
                super();
                this.name = 'FooError';
            }
        });",
        r"exports.FooError = class extends Error {
            constructor(error) {
                super(error);
            }
        };",
        r"exports.fooError = class extends Error {
            constructor(error) {
                super(error);
                this.name = 'fooError';
            }
        };",
        "exports.whatever = class Whatever {};",
        r"class FooError extends Error {
            constructor(error, options) {
                super(error, options);
                this.name = 'FooError';
            }
        };
        exports.fooError = FooError;",
        r"class FooError extends Error {
            constructor() {
                super();
                this.name = 'FooError';
                someThingNotThis.message = 'My custom message';
            }
        }",
        r"export class ValidationError extends Error {
            name = 'ValidationError';
            constructor(message, options) {
                super(message, options);
            }
        }",
        r"class CustomError extends Error {
            constructor(type: string, text: string, reply?: any);
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor(cause) { super('Failed', { cause }); }
        }",
        r"class FooError extends TypeError {
            name = 'FooError';
            constructor(message, details, options = {}) { super(message, { cause: options?.cause }); }
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor(options) { super('Failed', options); }
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor(...args) { super(...args); }
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor({ message }) { super(message); }
        }",
        r"class FooError extends AggregateError {
            name = 'FooError';
            constructor(errors, message) { super(errors, message); }
        }",
        r"class FooError extends SuppressedError {
            name = 'FooError';
            constructor(error, suppressed) { super(error, suppressed); }
        }",
        r"class FooError extends lib.TypeError {
            name = 'FooError';
            constructor(message) { super(message); }
        }",
        r"abstract class BaseError extends Error {
            constructor(message) { super(message); }
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor(message: string, public options?: ErrorOptions) {
                super(message, options as ErrorOptions);
            }
            static get message() { return 'static'; }
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor(message, options) {
                super(undefined, options);
                this.message = message;
            }
            get message() { return this.text; }
            set message(value) { this.text = value; }
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor() { super(); this.message = 'Failed'; }
            set message(value) { this.text = value; }
        }",
    ];

    let fail = vec![
        r"class FooError extends Error {}",
        r"class FooError extends Error {
            name = 'BadError';
        }",
        r"class FooError extends Error {
            static name = 'FooError';
        }",
        r"class fooError extends Error {
            constructor(message) {
                super(message);
                this.name = 'FooError';
            }
        }",
        r"class fooError extends Error {
            constructor(message) {
                super(message);
                this.name = 'fooError';
            }
        }",
        r"class Foo extends Error {
            constructor(message) {
                super(message);
                this.name = 'Foo';
            }
        }",
        r"class FooERROR extends Error {
            constructor(message) {
                super(message);
                this.name = 'FooERROR';
            }
        }",
        r"class fooerror extends Error {
            constructor(message) {
                super(message);
                this.name = 'fooerror';
            }
        }",
        r"class ºrror extends Error {}",
        r"class FooError extends Error {
            constructor() { }
        }",
        r"class FooError extends Error {
            constructor() {
                super();
                this.message = 'My custom message';
            }
        }",
        r"class FooError extends Error {
            constructor() {
                super();
            }
        }",
        r"class FooError extends Error {
            constructor(message: string);
            constructor(message: string) {
                this.name = 'FooError';
            }
        }",
        r"class FooError extends Error {
            constructor() {
                super('My awesome Foo Error');
                this.name = this.constructor.name;
            }
        }",
        r"class FooError extends Error {
            constructor(message) {
                super(message);
                this.message = message;
                this.name = 'FooError';
            }
        }",
        r"class FooError extends Error {
            constructor(message) {
                super();
                this.message = message;
                this.name = 'FooError';
            }
        }",
        r"class FooError extends Error {
            constructor(message) {
                super();
                this.message = message;
            }
        }",
        r"class FooError extends Error {
            constructor(message) {
                super();
                this.name = 'FooError';
                this.message = message;
            }
        }",
        r"class FooError extends Http.ProtocolError {
            constructor() {
                super();
                this.name = 'foo';
            }
        }",
        r"module.exports = class FooError extends TypeError {
            constructor() {
                super();
                this.name = 'foo';
            }
        };",
        r"exports.fooError = class FooError extends Error {
            constructor(error, options) {
                super(error, options);
                this.name = 'FooError';
            }
        };",
        r"exports.fooError = (class FooError extends Error {
            constructor(error, options) {
                super(error, options);
                this.name = 'FooError';
            }
        });",
        r"exports.FooError = class FooError extends TypeError {
            constructor() {
                super();
                this.name = 'foo';
            }
        };",
        r"export class FooError extends TypeError {
            constructor() {
                super();
                this.name = 'foo';
            }
        };",
        r"export default class FooError extends TypeError {
            constructor() {
                super();
                this.name = 'foo';
            }
        };",
        r"class AbortError extends Error {
            constructor(message) {
                if (message instanceof Error) {
                    this.originalError = message;
                    message = message.message;
                }

                super();
                this.name = 'AbortError';
                this.message = message;
            }
        }",
        r"class FooError extends Error {
            constructor() {
                super();
                this.message = foo.error;
                this.name = 'FooError';
            }
        }",
        r"export class ValidationError extends Error {
            name = 'FOO';
            constructor(message) {
                super(message);
            }
        }",
        r"const name = 'computed-name';
        class FooError extends Error {
            [name] = 'FooError';
            constructor(message) {
                super(message);
            }
        }",
        r"export class ValidationError extends Error {
            'name': SomeType;
            constructor(message) {
                super(message);
            }
        }",
        r"class FooError extends Error {
            name: string;
        }",
        r"class CustomError extends Error {
            constructor(message, details) {
                super(message);
                this.details = details;
                this.name = 'CustomError';
            }
        }",
        r"class CustomError extends Error {
            constructor(message, options) {
                super(message, options);
                this.name = 'CustomError';
            }
            get message() { return 'Custom message'; }
        }",
        r"class FooError extends Error {
            constructor(message) {
                super(message);
                this.name = 'FooError';
            }
        }",
        r"class FooError extends globalThis.TypeError {
            name = 'FooError';
            constructor(message, ...options) { super(message, ...options); }
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor(message, options) { super(undefined, options); }
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor(message, options) { super(message, { cause: other }); }
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor(options) { super(options); }
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor() { super(); this.message = 'Failed'; }
            get message() { return 'Custom message'; }
        }",
        r"class FooError extends Error {
            name = 'FooError';
            constructor() { super('Failed'); }
            set message(value) { this.text = value; }
        }",
    ];

    Tester::new(CustomErrorDefinition::NAME, CustomErrorDefinition::PLUGIN, pass, fail)
        .test_and_snapshot();
}
