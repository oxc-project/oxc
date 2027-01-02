use oxc_ast::{
    AstKind, StaticPropertyName,
    ast::{
        ArrowFunctionBody, BindingPattern, CallExpression, ChainElement, Expression, FunctionBody,
        ObjectExpression, ObjectPattern, ObjectPropertyKind, PropertyKey, Statement, SwitchCase,
        TSEnumMemberName, TSLiteral, TSSignature, TSType, TSTypeName,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    ast_util::get_declaration_from_reference_id,
    context::LintContext,
    frameworks::FrameworkOptions,
    rule::Rule,
    utils::{
        for_each_define_props_type_signature, is_vue_component_options_object_excluding_instance,
    },
};

const NATIVE_TYPES: [&str; 8] =
    ["String", "Number", "Boolean", "Function", "Object", "Array", "Symbol", "BigInt"];

fn is_native_type(name: &str) -> Option<&'static str> {
    NATIVE_TYPES.iter().copied().find(|&ty| ty == name)
}

fn is_function_value_type(ty: &str) -> bool {
    matches!(ty, "Function" | "Object" | "Array")
}

fn require_valid_default_prop_diagnostic(
    span: Span,
    prop_name: &str,
    expected_types: &str,
) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "Type of the default value for '{prop_name}' prop must be a {expected_types}."
    ))
    .with_help("Change the default value to match the prop's declared type.")
    .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct RequireValidDefaultProp;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforce that prop default values match their declared types.
    ///
    /// ### Why is this bad?
    ///
    /// Providing a default value whose type does not match the prop's declared
    /// type causes runtime warnings or unexpected behavior. In addition,
    /// `Object` and `Array` prop defaults in `props` options, `withDefaults`,
    /// and `defineModel` must be returned from a factory function so that the
    /// same reference is not shared across component instances.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```vue
    /// <script>
    /// export default {
    ///   props: {
    ///     propA: {
    ///       type: String,
    ///       default: 123
    ///     },
    ///     propB: {
    ///       type: Object,
    ///       default: {}
    ///     }
    ///   }
    /// }
    /// </script>
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```vue
    /// <script>
    /// export default {
    ///   props: {
    ///     propA: {
    ///       type: String,
    ///       default: 'hello'
    ///     },
    ///     propB: {
    ///       type: Object,
    ///       default() {
    ///         return {}
    ///       }
    ///     }
    ///   }
    /// }
    /// </script>
    /// ```
    RequireValidDefaultProp,
    vue,
    correctness,
    recommended,
    version = "next",
    short_description = "Enforce props default values to be valid.",
);

#[derive(Clone, Copy, PartialEq, Eq)]
enum DefaultSource {
    Assignment,
    WithDefaults,
    DefaultProperty,
}

enum DefaultExpr<'a> {
    Expr(&'a Expression<'a>),
    MethodBody(Span, Option<&'a FunctionBody<'a>>),
}

struct DefaultDefine<'a> {
    src: DefaultSource,
    expr: DefaultExpr<'a>,
}

enum ValueType<'a> {
    Standard(&'static str),
    ArrowExpr { body: &'a Expression<'a>, return_type: Option<&'static str> },
    BlockFunction(Option<&'a FunctionBody<'a>>),
}

impl ValueType<'_> {
    fn type_name(&self) -> &'static str {
        match self {
            Self::Standard(ty) => ty,
            Self::ArrowExpr { .. } | Self::BlockFunction(_) => "Function",
        }
    }
}

#[derive(Default)]
struct SetupDefaults<'a> {
    destructure: Option<&'a ObjectPattern<'a>>,
    with_defaults: Option<&'a ObjectExpression<'a>>,
}

impl Rule for RequireValidDefaultProp {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::ObjectExpression(obj) => {
                if !is_vue_component_options_object_excluding_instance(node, ctx) {
                    return;
                }
                let Some(ObjectPropertyKind::ObjectProperty(props_prop)) =
                    obj.find_property("props")
                else {
                    return;
                };
                if let Expression::ObjectExpression(props_obj) =
                    props_prop.value.get_inner_expression()
                {
                    check_object_props(props_obj, ctx, &SetupDefaults::default(), true);
                }
            }
            AstKind::CallExpression(call) => {
                if ctx.frameworks_options() != FrameworkOptions::VueSetup {
                    return;
                }
                let Some(ident) = call.callee.get_identifier_reference() else { return };
                match ident.name.as_str() {
                    "defineProps" if !is_wrapped_by_with_defaults(node, ctx) => {
                        let defaults = setup_defaults(node, ctx, None);
                        handle_define_props(call, ctx, &defaults);
                    }
                    "withDefaults" if call.arguments.len() >= 2 => {
                        handle_with_defaults(node, call, ctx);
                    }
                    "defineModel" => {
                        handle_define_model(call, ctx);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

fn is_wrapped_by_with_defaults(node: &AstNode<'_>, ctx: &LintContext<'_>) -> bool {
    matches!(
        ctx.nodes().parent_node(node.id()).kind(),
        AstKind::CallExpression(call)
            if call.callee.get_identifier_reference().is_some_and(|i| i.name == "withDefaults")
    )
}

fn setup_defaults<'a>(
    node: &AstNode<'a>,
    ctx: &LintContext<'a>,
    with_defaults: Option<&'a ObjectExpression<'a>>,
) -> SetupDefaults<'a> {
    let destructure = ctx.nodes().ancestors(node.id()).find_map(|ancestor| {
        if let AstKind::VariableDeclarator(decl) = ancestor.kind()
            && let BindingPattern::ObjectPattern(pattern) = &decl.id
        {
            Some(pattern.as_ref())
        } else {
            None
        }
    });
    SetupDefaults { destructure, with_defaults }
}

fn handle_with_defaults<'a>(
    node: &AstNode<'a>,
    call: &'a CallExpression<'a>,
    ctx: &LintContext<'a>,
) {
    let Some(first) = call.arguments.first().and_then(|a| a.as_expression()) else { return };
    let Some(second) = call.arguments.get(1).and_then(|a| a.as_expression()) else { return };
    let Expression::CallExpression(define_props) = first.get_inner_expression() else { return };
    if !define_props.callee.get_identifier_reference().is_some_and(|i| i.name == "defineProps") {
        return;
    }
    let with_defaults = match second.get_inner_expression() {
        Expression::ObjectExpression(obj) => Some(obj.as_ref()),
        _ => None,
    };
    let defaults = setup_defaults(node, ctx, with_defaults);
    handle_define_props(define_props, ctx, &defaults);
}

fn handle_define_props<'a>(
    call: &'a CallExpression<'a>,
    ctx: &LintContext<'a>,
    defaults: &SetupDefaults<'a>,
) {
    if let Some(arg) = call.arguments.first().and_then(|a| a.as_expression()) {
        if let Expression::ObjectExpression(obj) = arg.get_inner_expression() {
            check_object_props(obj, ctx, defaults, false);
        }
        return;
    }
    if let Some(type_args) = call.type_arguments.as_ref()
        && let Some(first) = type_args.params.first()
    {
        for_each_define_props_type_signature(first, ctx, &mut |sig| {
            check_type_signature(sig, ctx, defaults);
        });
    }
}

fn handle_define_model<'a>(call: &'a CallExpression<'a>, ctx: &LintContext<'a>) {
    let (model_name, options_expr) = match call.arguments.first().and_then(|a| a.as_expression()) {
        Some(first) => match first.get_inner_expression() {
            Expression::StringLiteral(lit) => {
                let name = lit.value.as_str().unwrap_or("modelValue");
                let opts = call.arguments.get(1).and_then(|a| a.as_expression());
                (name, opts)
            }
            _ => ("modelValue", Some(first)),
        },
        None => return,
    };

    let Some(options_obj) = options_expr.and_then(|expr| match expr.get_inner_expression() {
        Expression::ObjectExpression(obj) => Some(obj.as_ref()),
        _ => None,
    }) else {
        return;
    };

    let Some(default_def) = get_default_property(options_obj, DefaultSource::DefaultProperty)
    else {
        return;
    };

    let mut type_names: Vec<&'static str> = Vec::new();
    if let Some(type_args) = call.type_arguments.as_ref()
        && let Some(first_type) = type_args.params.first()
    {
        let mut visited = Vec::new();
        infer_runtime_types(first_type, ctx, &mut type_names, &mut visited);
    } else if let Some(type_expr) = get_static_identifier_property_value(options_obj, "type") {
        collect_runtime_types_from_expr(type_expr, &mut type_names);
    }

    if type_names.is_empty() {
        return;
    }

    check_default_define(&default_def, model_name, &type_names, ctx);
}

fn check_object_props<'a>(
    obj: &'a ObjectExpression<'a>,
    ctx: &LintContext<'a>,
    defaults: &SetupDefaults<'a>,
    options_api_only_objects: bool,
) {
    for prop in &obj.properties {
        let ObjectPropertyKind::ObjectProperty(prop) = prop else { continue };
        if prop.shorthand {
            continue;
        }

        let prop_val = prop.value.get_inner_expression();
        let mut type_names: Vec<&'static str> = Vec::new();
        let mut default_defs: Vec<DefaultDefine<'a>> = Vec::new();

        if let Expression::ObjectExpression(prop_obj) = prop_val {
            let Some(type_expr) = get_static_identifier_property_value(prop_obj, "type") else {
                continue;
            };
            collect_runtime_types_from_expr(type_expr, &mut type_names);
            if let Some(def) = get_default_property(prop_obj, DefaultSource::DefaultProperty) {
                default_defs.push(def);
            }
        } else {
            if options_api_only_objects {
                continue;
            }
            collect_runtime_types_from_expr(prop_val, &mut type_names);
        }

        let static_name = prop.key.static_name();
        if let Some(name) = &static_name {
            collect_setup_defaults(name, defaults, &mut default_defs);
        }

        if default_defs.is_empty() || type_names.is_empty() {
            continue;
        }

        let display_name = match &static_name {
            Some(name) => name.display().to_string(),
            None => format!("[{}]", prop.key.span().source_text(ctx.source_text())),
        };

        for default_def in &default_defs {
            check_default_define(default_def, &display_name, &type_names, ctx);
        }
    }
}

fn check_type_signature<'a>(
    signature: &TSSignature<'a>,
    ctx: &LintContext<'a>,
    defaults: &SetupDefaults<'a>,
) {
    let (key, type_names) = match signature {
        TSSignature::TSPropertySignature(sig) => {
            let mut types = Vec::new();
            if let Some(ann) = &sig.type_annotation {
                let mut visited = Vec::new();
                infer_runtime_types(&ann.type_annotation, ctx, &mut types, &mut visited);
            }
            (&sig.key, types)
        }
        TSSignature::TSMethodSignature(sig) => (&sig.key, vec!["Function"]),
        _ => return,
    };

    if type_names.is_empty() {
        return;
    }

    let Some(static_name) = key.static_name() else { return };
    let mut default_defs = Vec::new();
    collect_setup_defaults(&static_name, defaults, &mut default_defs);
    if default_defs.is_empty() {
        return;
    }

    let display_name = static_name.display().to_string();
    for default_def in &default_defs {
        check_default_define(default_def, &display_name, &type_names, ctx);
    }
}

fn collect_setup_defaults<'a>(
    name: &StaticPropertyName<'_>,
    defaults: &SetupDefaults<'a>,
    out: &mut Vec<DefaultDefine<'a>>,
) {
    if let Some(with_defaults) = defaults.with_defaults
        && let Some(def) =
            get_object_property_default(with_defaults, name, DefaultSource::WithDefaults)
    {
        out.push(def);
    }
    if let Some(destructure) = defaults.destructure {
        for prop in &destructure.properties {
            if prop.key.static_name().is_some_and(|key| key == *name)
                && let BindingPattern::AssignmentPattern(assign) = &prop.value
            {
                out.push(DefaultDefine {
                    src: DefaultSource::Assignment,
                    expr: DefaultExpr::Expr(&assign.right),
                });
            }
        }
    }
}

fn get_object_property_default<'a>(
    obj: &'a ObjectExpression<'a>,
    name: &StaticPropertyName<'_>,
    src: DefaultSource,
) -> Option<DefaultDefine<'a>> {
    for prop in &obj.properties {
        match prop {
            ObjectPropertyKind::ObjectProperty(prop)
                if prop.key.static_name().is_some_and(|key| key == *name) =>
            {
                return Some(DefaultDefine { src, expr: DefaultExpr::Expr(&prop.value) });
            }
            ObjectPropertyKind::MethodProperty(prop)
                if prop.key.static_name().is_some_and(|key| key == *name) =>
            {
                return Some(DefaultDefine {
                    src,
                    expr: DefaultExpr::MethodBody(prop.value.span, prop.value.body.as_deref()),
                });
            }
            _ => {}
        }
    }
    None
}

fn get_static_identifier_property_value<'a>(
    obj: &'a ObjectExpression<'a>,
    name: &str,
) -> Option<&'a Expression<'a>> {
    obj.properties.iter().find_map(|prop| match prop {
        ObjectPropertyKind::ObjectProperty(prop)
            if matches!(&prop.key, PropertyKey::StaticIdentifier(id) if id.name == name) =>
        {
            Some(&prop.value)
        }
        _ => None,
    })
}

fn get_default_property<'a>(
    obj: &'a ObjectExpression<'a>,
    src: DefaultSource,
) -> Option<DefaultDefine<'a>> {
    obj.properties.iter().find_map(|prop| match prop {
        ObjectPropertyKind::ObjectProperty(prop)
            if matches!(&prop.key, PropertyKey::StaticIdentifier(id) if id.name == "default") =>
        {
            Some(DefaultDefine { src, expr: DefaultExpr::Expr(&prop.value) })
        }
        ObjectPropertyKind::MethodProperty(prop)
            if matches!(&prop.key, PropertyKey::StaticIdentifier(id) if id.name == "default") =>
        {
            Some(DefaultDefine {
                src,
                expr: DefaultExpr::MethodBody(prop.value.span, prop.value.body.as_deref()),
            })
        }
        _ => None,
    })
}

fn push_unique(out: &mut Vec<&'static str>, ty: &'static str) {
    if !out.contains(&ty) {
        out.push(ty);
    }
}

fn collect_runtime_types_from_expr(expr: &Expression<'_>, out: &mut Vec<&'static str>) {
    match expr.get_inner_expression() {
        Expression::Identifier(ident) => {
            if let Some(ty) = is_native_type(ident.name.as_str()) {
                push_unique(out, ty);
            }
        }
        Expression::ArrayExpression(arr) => {
            for elem in &arr.elements {
                if let Some(Expression::Identifier(ident)) =
                    elem.as_expression().map(Expression::get_inner_expression)
                    && let Some(ty) = is_native_type(ident.name.as_str())
                {
                    push_unique(out, ty);
                }
            }
        }
        _ => {}
    }
}

fn get_value_type<'a>(expr: &'a Expression<'a>) -> Option<ValueType<'a>> {
    let inner = expr.get_inner_expression();
    match inner {
        Expression::ChainExpression(chain) => match &chain.expression {
            ChainElement::CallExpression(call) => {
                if let Expression::Identifier(ident) = call.callee.get_inner_expression()
                    && let Some(ty) = is_native_type(ident.name.as_str())
                {
                    return Some(ValueType::Standard(ty));
                }
                None
            }
            _ => None,
        },
        Expression::CallExpression(call) => {
            if let Expression::Identifier(ident) = call.callee.get_inner_expression()
                && let Some(ty) = is_native_type(ident.name.as_str())
            {
                return Some(ValueType::Standard(ty));
            }
            None
        }
        Expression::TemplateLiteral(_) | Expression::StringLiteral(_) => {
            Some(ValueType::Standard("String"))
        }
        Expression::BooleanLiteral(_) => Some(ValueType::Standard("Boolean")),
        Expression::NumericLiteral(_) => Some(ValueType::Standard("Number")),
        Expression::BigIntLiteral(_) => Some(ValueType::Standard("BigInt")),
        Expression::RegExpLiteral(_) | Expression::ObjectExpression(_) => {
            Some(ValueType::Standard("Object"))
        }
        Expression::ArrayExpression(_) => Some(ValueType::Standard("Array")),
        Expression::FunctionExpression(func) => {
            Some(ValueType::BlockFunction(func.body.as_deref()))
        }
        Expression::ArrowFunctionExpression(arrow) => {
            if let ArrowFunctionBody::FunctionBody(block) = &arrow.body {
                Some(ValueType::BlockFunction(Some(block.as_ref())))
            } else {
                let body = arrow.get_expression()?;
                let return_type = get_value_type(body).map(|v| v.type_name());
                Some(ValueType::ArrowExpr { body, return_type })
            }
        }
        _ => None,
    }
}

fn format_expected_types(types: &[&str]) -> String {
    let mut result = String::new();
    for (i, &ty) in types.iter().enumerate() {
        if i > 0 {
            result.push_str(" or ");
        }
        let lower = match ty {
            "String" => "string",
            "Number" => "number",
            "Boolean" => "boolean",
            "Function" => "function",
            "Object" => "object",
            "Array" => "array",
            "Symbol" => "symbol",
            "BigInt" => "bigint",
            other => other,
        };
        result.push_str(lower);
    }
    result
}

fn check_default_define<'a>(
    default_def: &DefaultDefine<'a>,
    prop_name: &str,
    type_names: &[&'static str],
    ctx: &LintContext<'a>,
) {
    let (expr_span, value_type) = match default_def.expr {
        DefaultExpr::Expr(expr) => {
            let Some(vt) = get_value_type(expr) else { return };
            (expr.span(), vt)
        }
        DefaultExpr::MethodBody(span, body) => (span, ValueType::BlockFunction(body)),
    };

    match value_type {
        ValueType::ArrowExpr { body, return_type } => {
            if type_names.contains(&"Function") {
                return;
            }
            if default_def.src == DefaultSource::Assignment {
                let expected = format_expected_types(type_names);
                ctx.diagnostic(require_valid_default_prop_diagnostic(
                    expr_span, prop_name, &expected,
                ));
                return;
            }
            if let Some(ret_ty) = return_type
                && !type_names.contains(&ret_ty)
            {
                let expected = format_expected_types(type_names);
                ctx.diagnostic(require_valid_default_prop_diagnostic(
                    body.span(),
                    prop_name,
                    &expected,
                ));
            }
        }
        ValueType::BlockFunction(body) => {
            if type_names.contains(&"Function") {
                return;
            }
            if default_def.src == DefaultSource::Assignment {
                let expected = format_expected_types(type_names);
                ctx.diagnostic(require_valid_default_prop_diagnostic(
                    expr_span, prop_name, &expected,
                ));
                return;
            }
            let Some(body) = body else { return };
            let mut return_exprs = Vec::new();
            collect_return_expressions(&body.statements, &mut return_exprs);
            for ret_expr in return_exprs {
                if let Some(ret_vt) = get_value_type(ret_expr)
                    && !type_names.contains(&ret_vt.type_name())
                {
                    let expected = format_expected_types(type_names);
                    ctx.diagnostic(require_valid_default_prop_diagnostic(
                        ret_expr.span(),
                        prop_name,
                        &expected,
                    ));
                }
            }
        }
        ValueType::Standard(ty) => {
            if type_names.contains(&ty)
                && (default_def.src == DefaultSource::Assignment || !is_function_value_type(ty))
            {
                return;
            }
            let expected = if default_def.src == DefaultSource::Assignment {
                format_expected_types(type_names)
            } else {
                let mapped: Vec<&str> = type_names
                    .iter()
                    .map(|&t| if is_function_value_type(t) { "Function" } else { t })
                    .collect();
                format_expected_types(&mapped)
            };
            ctx.diagnostic(require_valid_default_prop_diagnostic(expr_span, prop_name, &expected));
        }
    }
}

fn collect_return_expressions<'a>(stmts: &'a [Statement<'a>], out: &mut Vec<&'a Expression<'a>>) {
    for stmt in stmts {
        collect_return_from_statement(stmt, out);
    }
}

fn collect_return_from_statement<'a>(stmt: &'a Statement<'a>, out: &mut Vec<&'a Expression<'a>>) {
    match stmt {
        Statement::ReturnStatement(ret) => {
            if let Some(arg) = &ret.argument {
                out.push(arg);
            }
        }
        Statement::BlockStatement(block) => collect_return_expressions(&block.body, out),
        Statement::IfStatement(if_stmt) => {
            collect_return_from_statement(&if_stmt.consequent, out);
            if let Some(alt) = &if_stmt.alternate {
                collect_return_from_statement(alt, out);
            }
        }
        Statement::SwitchStatement(switch) => {
            for SwitchCase { consequent, .. } in &switch.cases {
                collect_return_expressions(consequent, out);
            }
        }
        Statement::TryStatement(try_stmt) => {
            collect_return_expressions(&try_stmt.block.body, out);
            if let Some(handler) = &try_stmt.handler {
                collect_return_expressions(&handler.body.body, out);
            }
            if let Some(finalizer) = &try_stmt.finalizer {
                collect_return_expressions(&finalizer.body, out);
            }
        }
        Statement::ForStatement(s) => collect_return_from_statement(&s.body, out),
        Statement::ForInStatement(s) => collect_return_from_statement(&s.body, out),
        Statement::ForOfStatement(s) => collect_return_from_statement(&s.body, out),
        Statement::WhileStatement(s) => collect_return_from_statement(&s.body, out),
        Statement::DoWhileStatement(s) => collect_return_from_statement(&s.body, out),
        Statement::LabeledStatement(s) => collect_return_from_statement(&s.body, out),
        Statement::WithStatement(s) => collect_return_from_statement(&s.body, out),
        _ => {}
    }
}

fn infer_runtime_types<'a>(
    ts_type: &TSType<'a>,
    ctx: &LintContext<'a>,
    out: &mut Vec<&'static str>,
    visited: &mut Vec<Span>,
) {
    match ts_type {
        TSType::TSParenthesizedType(paren) => {
            infer_runtime_types(&paren.type_annotation, ctx, out, visited);
        }
        TSType::TSStringKeyword(_) | TSType::TSTemplateLiteralType(_) => {
            push_unique(out, "String");
        }
        TSType::TSNumberKeyword(_) => push_unique(out, "Number"),
        TSType::TSBooleanKeyword(_) => push_unique(out, "Boolean"),
        TSType::TSBigIntKeyword(_) => push_unique(out, "BigInt"),
        TSType::TSSymbolKeyword(_) => push_unique(out, "Symbol"),
        TSType::TSObjectKeyword(_) => push_unique(out, "Object"),
        TSType::TSFunctionType(_) => push_unique(out, "Function"),
        TSType::TSArrayType(_) | TSType::TSTupleType(_) => push_unique(out, "Array"),
        TSType::TSTypeLiteral(lit) => {
            if lit.members.is_empty() {
                push_unique(out, "Object");
            } else {
                for member in &lit.members {
                    match member {
                        TSSignature::TSCallSignatureDeclaration(_)
                        | TSSignature::TSConstructSignatureDeclaration(_) => {
                            push_unique(out, "Function");
                        }
                        _ => push_unique(out, "Object"),
                    }
                }
            }
        }
        TSType::TSLiteralType(lit) => match &lit.literal {
            TSLiteral::StringLiteral(_) | TSLiteral::TemplateLiteral(_) => {
                push_unique(out, "String");
            }
            TSLiteral::BooleanLiteral(_) => push_unique(out, "Boolean"),
            TSLiteral::NumericLiteral(_) | TSLiteral::BigIntLiteral(_) => {
                push_unique(out, "Number");
            }
            TSLiteral::UnaryExpression(_) => push_unique(out, "Number"),
        },
        TSType::TSUnionType(union) => {
            for member in &union.types {
                infer_runtime_types(member, ctx, out, visited);
            }
        }
        TSType::TSIntersectionType(inter) => {
            for member in &inter.types {
                infer_runtime_types(member, ctx, out, visited);
            }
        }
        TSType::TSTypeReference(type_ref) => {
            let TSTypeName::IdentifierReference(ident) = &type_ref.type_name else { return };

            if ctx.scoping().get_reference(ident.reference_id()).is_type()
                && let Some(decl) =
                    get_declaration_from_reference_id(ident.reference_id(), ctx.semantic())
            {
                match decl.kind() {
                    AstKind::TSInterfaceDeclaration(_) => {
                        push_unique(out, "Object");
                        return;
                    }
                    AstKind::TSTypeAliasDeclaration(alias) => {
                        let span = alias.type_annotation.span();
                        if !visited.contains(&span) {
                            visited.push(span);
                            infer_runtime_types(&alias.type_annotation, ctx, out, visited);
                        }
                        return;
                    }
                    AstKind::TSTypeParameter(param) => {
                        if let Some(constraint) = &param.constraint {
                            let span = constraint.span();
                            if !visited.contains(&span) {
                                visited.push(span);
                                infer_runtime_types(constraint, ctx, out, visited);
                            }
                        }
                        return;
                    }
                    AstKind::TSEnumDeclaration(enum_decl) => {
                        let mut has_string = false;
                        let mut has_number = false;
                        for member in &enum_decl.body.members {
                            match member.initializer.as_ref().map(Expression::get_inner_expression)
                            {
                                Some(
                                    Expression::StringLiteral(_) | Expression::TemplateLiteral(_),
                                ) => {
                                    has_string = true;
                                }
                                Some(Expression::NumericLiteral(_)) | None => {
                                    has_number = true;
                                }
                                _ => {
                                    if matches!(member.id, TSEnumMemberName::String(_)) {
                                        has_string = true;
                                    } else {
                                        has_number = true;
                                    }
                                }
                            }
                        }
                        if has_string {
                            push_unique(out, "String");
                        }
                        if has_number {
                            push_unique(out, "Number");
                        }
                        return;
                    }
                    _ => {}
                }
            }

            let name = ident.name.as_str();
            let stripped = name.strip_prefix("Readonly").unwrap_or(name);
            match stripped {
                "Array" => push_unique(out, "Array"),
                "Function" => push_unique(out, "Function"),
                "Object" => push_unique(out, "Object"),
                _ => match name {
                    "Record" | "Partial" | "Readonly" | "Pick" | "Omit" | "Required"
                    | "InstanceType" => push_unique(out, "Object"),
                    "Uppercase" | "Lowercase" | "Capitalize" | "Uncapitalize" => {
                        push_unique(out, "String");
                    }
                    "Parameters" | "ConstructorParameters" => push_unique(out, "Array"),
                    "NonNullable" | "Exclude" | "OmitThisParameter" => {
                        if let Some(args) = &type_ref.type_arguments
                            && let Some(first) = args.params.first()
                        {
                            infer_runtime_types(first, ctx, out, visited);
                        }
                    }
                    "Extract" => {
                        if let Some(args) = &type_ref.type_arguments
                            && let Some(second) = args.params.get(1)
                        {
                            infer_runtime_types(second, ctx, out, visited);
                        }
                    }
                    _ => {}
                },
            }
        }
        _ => {}
    }
}

#[test]
#[expect(clippy::literal_string_with_formatting_args)]
fn test() {
    use std::path::PathBuf;

    use crate::tester::Tester;

    let pass = vec![
        (
            "<script>
export default {
                    ...foo,
                    props: { ...foo }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: { foo: null }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: ['foo']
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: [Object, Number],
                        default: 10
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
Vue.component('example', {
                    props: {
                      foo: null,
                      foo: Number,
                      foo: [String, Number],
                      foo: { },
                      foo: { type: String },
                      foo: { type: Number, default: VAR_BAR },
                      foo: { type: Number, default: 100 },
                      foo: { type: Number, default: Number.MAX_VALUE },
                      foo: { type: Number, default: Foo.BAR },
                      foo: { type: {}, default: '' },
                      foo: { type: [String, Number], default: '' },
                      foo: { type: [String, Number], default: 0 },
                      foo: { type: String, default: '' },
                      foo: { type: String, default: `` },
                      foo: { type: Boolean, default: false },
                      foo: { type: Object, default: () => { } },
                      foo: { type: Array, default () { } },
                      foo: { type: String, default () { } },
                      foo: { type: Number, default () { } },
                      foo: { type: Boolean, default () { } },
                      foo: { type: Symbol, default () { } },
                      foo: { type: Array, default () { } },
                      foo: { type: Symbol, default: Symbol('a') },
                      foo: { type: String, default: `Foo` },
                      foo: { type: Foo, default: Foo('a') },
                      foo: { type: String, default: `Foo` },
                      foo: { type: BigInt, default: 1n },
                      foo: { type: String, default: null },
                      foo: { type: String, default () { return Foo } },
                      foo: { type: Number, default () { return Foo } },
                      foo: { type: Object, default () { return Foo } },
                      foo: { type: Object, default: null },
                    }
                  })
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script lang=\"ts\">

                    export default (Vue as VueConstructor<Vue>).extend({
                      props: {
                        foo: {
                          type: [Object, Number],
                          default: 10
                        } as PropOptions<object>
                      }
                    });
                  
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": tsParser, "ecmaVersion": 6, "sourceType": "module" },
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: [Number],
                        default() {
                          return 10
                        }
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: [Function, Number],
                        default() {
                          return 's'
                        }
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: [Number],
                        default: () => 10
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: [Function, Number],
                        default: () => 's'
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: [,Object, Number],
                        default: 10
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Number,
                        default: Number?.()
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script lang=\"ts\">
export default Vue.extend({
                      props: {
                        foo: {
                          type: Array as PropType<string[]>,
                          default: () => []
                        }
                      }
                    });
                  
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": tsParser, ...languageOptions },
        (
            "<script lang=\"ts\">
export default Vue.extend({
                      props: {
                        foo: {
                          type: Object as PropType<{ [key: number]: number }>,
                          default: () => {}
                        }
                      }
                    });
                  
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": tsParser, "ecmaVersion": 6, "sourceType": "module" },
        (
            "<script lang=\"ts\">
export default Vue.extend({
                      props: {
                        foo: {
                          type: Function as PropType<() => number>,
                          default: () => 10
                        }
                      }
                    });
                  
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": tsParser, "ecmaVersion": 6, "sourceType": "module" },
        (
            r#"<script setup lang="ts">
                  export interface SomePropInterface {
                    someProp?: false | string;
                    str?: 'foo' | 'bar';
                    num?: 1 | 2;
                  }
            
                  withDefaults(defineProps<SomePropInterface>(), {
                    someProp: false,
                    str: 'foo',
                    num: 1
                  });
                  </script>"#,
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser, "ecmaVersion": 6, "sourceType": "module", "parserOptions": { "parser": require.resolve("@typescript-eslint/parser") } },
        (
            r#"
                  <script setup lang="ts">
                  import {Props2 as Props} from './test01'
                  withDefaults(defineProps<Props>(), {
                    a: 's',
                    b: 42,
                    c: true,
                    d: false,
                    e: 's',
                    f: () => 42,
                    g: ()=>({ foo: 'foo' }),
                    h: ()=>(['foo', 'bar']),
                    i: ()=>(['foo', 'bar']),
                  })
                  </script>"#,
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script setup>
                    const { foo = 'abc' } = defineProps({
                      foo: {
                        type: String,
                      }
                    })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            r#"
                  <script setup lang="ts">
                    const { foo = [] } = defineProps({
                      foo: {
                        type: Array,
                      }
                    })
                  </script>
                  "#,
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            r#"
                  <script setup lang="ts">
                  type MaybeString<T extends number> = T | `${T}`
                  const { foo = 1 } = defineProps<{ foo: MaybeString<1, 2>}>()
                  </script>
                  "#,
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script setup>
                    defineModel({ type: Boolean })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    defineModel({ type: String, required: true })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    defineModel({ type: Boolean, default: false })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    defineModel('count', { type: Number, default: 0 })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    defineModel({ type: String, default: 'hello' })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    defineModel({ type: Array, default: () => [] })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    defineModel({ type: Object, default: () => ({}) })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            r#"
                  <script setup lang="ts">
                    defineModel<string>({ default: 'hello' })
                  </script>
                  "#,
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r#"
                  <script setup lang="ts">
                    defineModel<boolean>({ default: false })
                  </script>
                  "#,
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r#"
                  <script setup lang="ts">
                    defineModel<string>({ required: true })
                  </script>
                  "#,
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
    ];

    let fail = vec![
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: [Number, String],
                        default: {}
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: [Number, Object],
                        default: {}
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Number,
                        default: ''
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Number,
                        default: false
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Number,
                        default: {}
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Number,
                        default: []
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: String,
                        default: 2
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: String,
                        default: {}
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: String,
                        default: []
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Boolean,
                        default: ''
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Boolean,
                        default: 5
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Boolean,
                        default: {}
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Boolean,
                        default: []
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Object,
                        default: ''
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Object,
                        default: 55
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Object,
                        default: false
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Object,
                        default: {}
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Object,
                        default: []
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Array,
                        default: ''
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Array,
                        default: 55
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Array,
                        default: false
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Array,
                        default: {}
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Array,
                        default: []
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: [Object, Number],
                        default: {}
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script lang=\"ts\">
export default (Vue as VueConstructor<Vue>).extend({
                    props: {
                      foo: {
                        type: [Object, Number],
                        default: {}
                      } as PropOptions<object>
                    }
                  });
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": tsParser, "ecmaVersion": 6, "sourceType": "module" },
        (
            "<script>
export default {
                    props: {
                      'foo': {
                        type: Object,
                        default: ''
                      },
                      ['bar']: {
                        type: Object,
                        default: ''
                      },
                      [baz]: {
                        type: Object,
                        default: ''
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: String,
                        default: 1n
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Number,
                        default() {
                          return ''
                        }
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Object,
                        default() {
                          return ''
                        }
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: String,
                        default() {
                          return 123
                        }
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Number,
                        default: () => {
                          return ''
                        }
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Object,
                        default: () => {
                          return ''
                        }
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: String,
                        default: () => {
                          return 123
                        }
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Number,
                        default: () => ''
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Object,
                        default: () => ''
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: String,
                        default: () => 123
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: Function,
                        default: 1
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: [String, Boolean],
                        default() {
                          switch (kind) {
                            case 1: return 1
                            case 2: return '' // OK
                            case 3: return {}
                            case 4: return Foo // ignore?
                            case 5: return () => {}
                            case 6: return false // OK
                          }
            
                          function foo () {
                            return 1 // ignore?
                          }
                        }
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script>
export default {
                    props: {
                      foo: {
                        type: String,
                        default: Number?.()
                      }
                    }
                  }
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // languageOptions,
        (
            "<script lang=\"ts\">
export default Vue.extend({
                      props: {
                        foo: {
                          type: Array as PropType<string[]>,
                          default: []
                        }
                      }
                    });
                  
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": tsParser, "ecmaVersion": 6, "sourceType": "module" },
        (
            "<script lang=\"ts\">
export default Vue.extend({
                      props: {
                        foo: {
                          type: Object as PropType<{ [key: number]: number }>,
                          default: {}
                        }
                      }
                    });
                  
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": tsParser, "ecmaVersion": 6, "sourceType": "module" },
        (
            "<script lang=\"ts\">
export default Vue.extend({
                      props: {
                        foo: {
                          type: Function as PropType<() => number>,
                          default: 10
                        }
                      }
                    });
                  
</script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": tsParser, "ecmaVersion": 6, "sourceType": "module" },
        (
            "
                  <script setup>
                    defineProps({
                      foo: {
                        type: String,
                        default: () => 123
                      }
                    })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser, "ecmaVersion": 6, "sourceType": "module" },
        (
            "
                  <script setup>
                    withDefaults(defineProps<{foo:string}>(),{
                      foo: () => 123
                    })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "ecmaVersion": 6, "sourceType": "module", "parser": vueEslintParser, "parserOptions": { "parser": require.resolve("@typescript-eslint/parser") } },
        (
            "
                  <script setup>
                    const defaults = { foo: () => 123 }
                    withDefaults(defineProps<{foo:string}>(), defaults)
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "ecmaVersion": 6, "sourceType": "module", "parser": vueEslintParser, "parserOptions": { "parser": require.resolve("@typescript-eslint/parser") } },
        (
            "
                  <script setup>
                    const { foo = 123 } = defineProps({
                      foo: String
                    })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    const { foo = 123 } = defineProps({
                      foo: {
                        type: String,
                        default: 123
                      }
                    })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    const { foo = [] } = defineProps({
                      foo: {
                        type: Number,
                      }
                    })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    const { foo = 42 } = defineProps({
                      foo: {
                        type: Array,
                      }
                    })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    const { foo = [] } = defineProps({
                      foo: {
                        type: Array,
                        default: () => {
                          return 42
                        }
                      }
                    })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    const { foo = (()=>[]) } = defineProps({
                      foo: {
                        type: Array,
                      }
                    })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            r#"
                  <script setup lang="ts">
                  type MaybeString<T extends string | number> = `${T}`
                  const { foo = 1 } = defineProps<{ foo: MaybeString<1, 2>}>()
                  </script>
                  "#,
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script setup>
                    defineModel({ type: Boolean, default: 'hello' })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    defineModel('count', { type: Number, default: false })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    defineModel({ type: Array, default: [] })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    defineModel({ type: Object, default: {} })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            "
                  <script setup>
                    defineModel({ type: String, default: () => 123 })
                  </script>
                  ",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ), // { "parser": vueEslintParser },
        (
            r#"
                  <script setup lang="ts">
                    defineModel<string>({ default: 123 })
                  </script>
                  "#,
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
    ];

    Tester::new(RequireValidDefaultProp::NAME, RequireValidDefaultProp::PLUGIN, pass, fail)
        .test_and_snapshot();
}
