use oxc_ast::{
    AstKind,
    ast::{
        Argument, BinaryExpression, BindingPattern, CallExpression, Expression,
        IdentifierReference, TSType, TSTypeName, TSTypeOperatorOperator, UnaryOperator,
        VariableDeclarationKind,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{IsGlobalReference, SymbolId};
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{AssignmentOperator, BinaryOperator};

use crate::{
    AstNode,
    ast_util::{
        call_expr_method_callee_info, is_method_call, outermost_paren_parent,
        variable_declaration_kind,
    },
    context::LintContext,
    rule::Rule,
    utils::{is_boolean_call_argument, is_boolean_node},
};

fn over_method(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer `.some(…)` over `.find(…)` or `.findLast(…)`.").with_label(span)
}

fn non_zero_filter(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer `.some(…)` over non-zero length check from `.filter(…)`.")
        .with_label(span)
}

fn negative_one_or_zero_filter(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer `.some(…)` over `.findIndex(…)` or `.findLastIndex(…)`.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferArraySome;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Prefers using [`Array#some()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/some) over [`Array#find()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/find), [`Array#findLast()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/findLast) with comparing to `undefined`,
    /// or [`Array#findIndex()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/findIndex), [`Array#findLastIndex()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/findLastIndex)
    /// and a non-zero length check on the result of [`Array#filter()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/filter)
    ///
    /// ### Why is this bad?
    ///
    /// Using `.some()` is more idiomatic and easier to read.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// const foo = array.find(fn) ? bar : baz;
    /// const foo = array.findLast(elem => hasRole(elem)) !== null;
    /// foo.findIndex(bar) < 0;
    /// foo.findIndex(element => element.bar === 1) !== -1;
    /// foo.findLastIndex(element => element.bar === 1) !== -1;
    /// array.filter(fn).length === 0;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// const foo = array.some(fn) ? bar : baz;
    /// foo.some(element => element.bar === 1);
    /// !array.some(fn);
    /// ```
    PreferArraySome,
    unicorn,
    pedantic,
    recommended,
    suggestion,
    version = "0.0.18",
    short_description = "Prefer using `Array#some()` over various alternatives.",
);

/// <https://github.com/sindresorhus/eslint-plugin-unicorn/blob/v56.0.1/docs/rules/prefer-array-some.md>
impl Rule for PreferArraySome {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            // `.find(…)`
            // `.findLast(…)`
            AstKind::CallExpression(call_expr) => {
                if call_expr.optional
                    || call_expr.type_arguments.is_some()
                    || call_expr.arguments.is_empty()
                    || call_expr.arguments.len() > 2
                    || call_expr.arguments.iter().any(Argument::is_spread)
                {
                    return;
                }

                let Expression::StaticMemberExpression(member_expr) =
                    call_expr.callee.without_parentheses()
                else {
                    return;
                };

                if member_expr.optional
                    || !matches!(member_expr.property.name.as_str(), "find" | "findLast")
                {
                    return;
                }

                if is_known_non_indexed_collection(&member_expr.object, ctx) {
                    return;
                }

                let nullish_comparison = find_nullish_comparison_parent(node, ctx);

                if nullish_comparison.is_none()
                    && !is_boolean_node(node, ctx)
                    && !is_find_result_variable_used_only_as_boolean(
                        node,
                        call_expr,
                        &member_expr.object,
                        ctx,
                    )
                {
                    return;
                }

                let target_span = member_expr.property.span;

                ctx.diagnostic_with_suggestion(over_method(target_span), |fixer| {
                    if let Some((bin_expr, should_negate)) = nullish_comparison {
                        let mut replacement =
                            bin_expr.left.span().source_text(ctx.source_text()).to_string();
                        let replacement_start =
                            (target_span.start - bin_expr.left.span().start) as usize;
                        let replacement_end =
                            (target_span.end - bin_expr.left.span().start) as usize;
                        replacement.replace_range(replacement_start..replacement_end, "some");

                        if should_negate {
                            replacement.insert(0, '!');
                        }

                        fixer.replace(bin_expr.span, replacement)
                    } else {
                        fixer.replace(target_span, "some")
                    }
                });
            }
            AstKind::BinaryExpression(bin_expr) => {
                // `.{findIndex,findLastIndex}(…) !== -1`
                // `.{findIndex,findLastIndex}(…) != -1`
                // `.{findIndex,findLastIndex}(…) > -1`
                // `.{findIndex,findLastIndex}(…) === -1`
                // `.{findIndex,findLastIndex}(…) == -1`
                // `.{findIndex,findLastIndex}(…) >= 0`
                // `.{findIndex,findLastIndex}(…) < 0`
                let with_negative_one = matches!(
                    bin_expr.operator,
                    BinaryOperator::StrictInequality
                        | BinaryOperator::Inequality
                        | BinaryOperator::GreaterThan
                        | BinaryOperator::StrictEquality
                        | BinaryOperator::Equality
                ) && matches!(
                    bin_expr.right.without_parentheses(),
                    Expression::UnaryExpression(_)
                );

                let matches_against_zero = matches!(
                    bin_expr.operator,
                    BinaryOperator::GreaterEqualThan | BinaryOperator::LessThan
                );

                if with_negative_one
                    && let Expression::UnaryExpression(right_unary_expr) =
                        &bin_expr.right.without_parentheses()
                    && matches!(right_unary_expr.operator, UnaryOperator::UnaryNegation)
                    && right_unary_expr.argument.is_number_literal()
                    && right_unary_expr.argument.is_number_value(1_f64)
                {
                    let Expression::CallExpression(left_call_expr) =
                        &bin_expr.left.without_parentheses()
                    else {
                        return;
                    };

                    let Some(argument) = left_call_expr.arguments.first() else {
                        return;
                    };

                    if matches!(argument, Argument::SpreadElement(_)) {
                        return;
                    }

                    if is_method_call(
                        left_call_expr,
                        None,
                        Some(&["findIndex", "findLastIndex"]),
                        None,
                        Some(1),
                    ) {
                        // TODO: fixer
                        ctx.diagnostic(negative_one_or_zero_filter(
                            call_expr_method_callee_info(left_call_expr).unwrap().0,
                        ));
                    }
                }

                if matches_against_zero {
                    if !bin_expr.right.is_specific_raw_number_literal("0") {
                        return;
                    }

                    let Expression::CallExpression(left_call_expr) =
                        &bin_expr.left.without_parentheses()
                    else {
                        return;
                    };

                    if is_method_call(
                        left_call_expr,
                        None,
                        Some(&["findIndex", "findLastIndex"]),
                        None,
                        Some(1),
                    ) {
                        // TODO: fixer
                        ctx.diagnostic(negative_one_or_zero_filter(
                            call_expr_method_callee_info(left_call_expr).unwrap().0,
                        ));
                    }
                }

                // `.filter(…).length > 0`
                // `.filter(…).length !== 0`
                if !matches!(
                    bin_expr.operator,
                    BinaryOperator::GreaterThan | BinaryOperator::StrictInequality
                ) {
                    return;
                }

                if !bin_expr.right.is_specific_raw_number_literal("0") {
                    return;
                }

                let Some(left_member_expr) =
                    bin_expr.left.without_parentheses().as_member_expression()
                else {
                    return;
                };

                let Some(static_property_name) = left_member_expr.static_property_name() else {
                    return;
                };

                if static_property_name != "length" {
                    return;
                }

                let Expression::CallExpression(left_call_expr) =
                    &left_member_expr.object().without_parentheses()
                else {
                    return;
                };

                if !is_method_call(left_call_expr, None, Some(&["filter"]), None, None) {
                    return;
                }

                let Some(first_filter_call_arg) =
                    left_call_expr.arguments.first().and_then(Argument::as_expression)
                else {
                    return;
                };

                if is_node_value_not_function(first_filter_call_arg) {
                    return;
                }

                ctx.diagnostic_with_suggestion(
                    non_zero_filter(
                        // SAFETY: `call_expr_method_callee_info` returns `Some` if `is_method_call` returns `true`.
                        call_expr_method_callee_info(left_call_expr).unwrap().0,
                    ),
                    |fixer| {
                        let target_span = left_call_expr
                            .callee
                            .as_member_expression()
                            .and_then(|v| v.static_property_info().map(|(span, _)| span));

                        debug_assert!(target_span.is_some());

                        let Some(target_span) = target_span else {
                            return fixer.noop();
                        };

                        // Replace `filter` with `some` and delete `.length > 0` or `.length !== 0`
                        let multi_fixer = fixer.for_multifix();
                        let mut multi_fix = multi_fixer.new_fix_with_capacity(2);
                        multi_fix.push(multi_fixer.replace(target_span, "some"));
                        multi_fix.push(
                            multi_fixer.delete_range(Span::new(
                                left_call_expr.span.end,
                                bin_expr.span.end,
                            )),
                        );
                        multi_fix.with_message("Replace `.filter(…).length` with `.some(…)`")
                    },
                );
            }
            _ => {}
        }
    }
}

fn is_node_value_not_function(expr: &Expression) -> bool {
    if matches!(
        expr,
        Expression::ArrayExpression(_)
            | Expression::BinaryExpression(_)
            | Expression::ClassExpression(_)
            | Expression::ObjectExpression(_)
            | Expression::TemplateLiteral(_)
            | Expression::UnaryExpression(_)
            | Expression::UpdateExpression(_)
    ) {
        return true;
    }
    if expr.is_literal() {
        return true;
    }
    if matches!(
        expr,
        Expression::AssignmentExpression(_)
            | Expression::AwaitExpression(_)
            | Expression::LogicalExpression(_)
            | Expression::NewExpression(_)
            | Expression::TaggedTemplateExpression(_)
            | Expression::ThisExpression(_)
    ) {
        return true;
    }
    if expr.is_undefined() {
        return true;
    }

    false
}

const TYPED_ARRAY_NAMES: &[&str] = &[
    "Int8Array",
    "Uint8Array",
    "Uint8ClampedArray",
    "Int16Array",
    "Uint16Array",
    "Int32Array",
    "Uint32Array",
    "Float16Array",
    "Float32Array",
    "Float64Array",
    "BigInt64Array",
    "BigUint64Array",
];

const KNOWN_NON_INDEXED_COLLECTION_TYPES: &[&str] = &[
    "Map",
    "ReadonlyMap",
    "WeakMap",
    "Set",
    "ReadonlySet",
    "WeakSet",
    "URLSearchParams",
    "Headers",
    "FormData",
    "CanvasRenderingContext2D",
    "OffscreenCanvasRenderingContext2D",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum CollectionKind {
    Indexed,
    NonIndexed,
    Unknown,
}

fn classify_ts_type(
    ty: &TSType,
    ctx: &LintContext<'_>,
    visited: &mut Vec<SymbolId>,
) -> CollectionKind {
    match ty {
        TSType::TSParenthesizedType(paren) => {
            classify_ts_type(&paren.type_annotation, ctx, visited)
        }
        TSType::TSTypeOperatorType(op) if op.operator == TSTypeOperatorOperator::Readonly => {
            classify_ts_type(&op.type_annotation, ctx, visited)
        }
        TSType::TSArrayType(_) | TSType::TSTupleType(_) => CollectionKind::Indexed,
        TSType::TSTypeReference(type_ref) => {
            if let TSTypeName::IdentifierReference(ident) = &type_ref.type_name {
                // Only treat unshadowed global type names as built-in collections; for a local
                // type alias, recurse on its underlying type with cycle protection.
                if let Some(symbol_id) =
                    ctx.scoping().get_reference(ident.reference_id()).symbol_id()
                {
                    if visited.contains(&symbol_id) {
                        return CollectionKind::Unknown;
                    }
                    if let AstKind::TSTypeAliasDeclaration(alias) =
                        ctx.nodes().kind(ctx.scoping().symbol_declaration(symbol_id))
                    {
                        visited.push(symbol_id);
                        let kind = classify_ts_type(&alias.type_annotation, ctx, visited);
                        visited.pop();
                        return kind;
                    }
                    return CollectionKind::Unknown;
                }
                let name = ident.name.as_str();
                if name == "Array" || name == "ReadonlyArray" || TYPED_ARRAY_NAMES.contains(&name) {
                    CollectionKind::Indexed
                } else if KNOWN_NON_INDEXED_COLLECTION_TYPES.contains(&name) {
                    CollectionKind::NonIndexed
                } else {
                    CollectionKind::Unknown
                }
            } else {
                CollectionKind::Unknown
            }
        }
        TSType::TSUnionType(union) => {
            if union.types.is_empty() {
                return CollectionKind::Unknown;
            }
            let mut all_indexed = true;
            let mut all_non_indexed = true;
            for member in &union.types {
                match classify_ts_type(member, ctx, visited) {
                    CollectionKind::Indexed => all_non_indexed = false,
                    CollectionKind::NonIndexed => all_indexed = false,
                    CollectionKind::Unknown => return CollectionKind::Unknown,
                }
            }
            if all_indexed {
                CollectionKind::Indexed
            } else if all_non_indexed {
                CollectionKind::NonIndexed
            } else {
                CollectionKind::Unknown
            }
        }
        TSType::TSTypeLiteral(_)
        | TSType::TSFunctionType(_)
        | TSType::TSConstructorType(_)
        | TSType::TSBigIntKeyword(_)
        | TSType::TSBooleanKeyword(_)
        | TSType::TSNeverKeyword(_)
        | TSType::TSNumberKeyword(_)
        | TSType::TSStringKeyword(_)
        | TSType::TSSymbolKeyword(_)
        | TSType::TSNullKeyword(_)
        | TSType::TSUndefinedKeyword(_)
        | TSType::TSVoidKeyword(_)
        | TSType::TSLiteralType(_) => CollectionKind::NonIndexed,
        _ => CollectionKind::Unknown,
    }
}

fn classify_identifier_collection(
    ident: &IdentifierReference<'_>,
    ctx: &LintContext<'_>,
    visited: &mut Vec<SymbolId>,
) -> CollectionKind {
    let Some(symbol_id) = ctx.scoping().get_reference(ident.reference_id()).symbol_id() else {
        return CollectionKind::Unknown;
    };
    if visited.contains(&symbol_id) {
        return CollectionKind::Unknown;
    }
    visited.push(symbol_id);

    let decl_node = ctx.nodes().get_node(ctx.scoping().symbol_declaration(symbol_id));
    let result = match decl_node.kind() {
        AstKind::VariableDeclarator(decl) => {
            if let Some(type_ann) = &decl.type_annotation {
                classify_ts_type(&type_ann.type_annotation, ctx, visited)
            } else if decl.id.is_binding_identifier()
                && variable_declaration_kind(decl, ctx.nodes())
                    == Some(VariableDeclarationKind::Const)
            {
                decl.init
                    .as_ref()
                    .map_or(CollectionKind::Unknown, |init| classify_collection(init, ctx, visited))
            } else {
                CollectionKind::Unknown
            }
        }
        AstKind::FormalParameter(param) => {
            if let Some(type_ann) = &param.type_annotation {
                if param.optional {
                    CollectionKind::Unknown
                } else {
                    classify_ts_type(&type_ann.type_annotation, ctx, visited)
                }
            } else {
                CollectionKind::Unknown
            }
        }
        AstKind::BindingRestElement(_) => {
            if matches!(ctx.nodes().parent_kind(decl_node.id()), AstKind::FormalParameters(_))
                && ctx
                    .scoping()
                    .get_resolved_references(symbol_id)
                    .all(|reference| !reference.is_write())
            {
                CollectionKind::Indexed
            } else {
                CollectionKind::Unknown
            }
        }
        _ => CollectionKind::Unknown,
    };

    visited.pop();
    result
}

fn classify_collection(
    expr: &Expression<'_>,
    ctx: &LintContext<'_>,
    visited: &mut Vec<SymbolId>,
) -> CollectionKind {
    match expr {
        Expression::ParenthesizedExpression(paren) => {
            classify_collection(&paren.expression, ctx, visited)
        }
        Expression::TSNonNullExpression(non_null) => {
            classify_collection(&non_null.expression, ctx, visited)
        }
        Expression::TSSatisfiesExpression(satisfies) => {
            let kind = classify_ts_type(&satisfies.type_annotation, ctx, visited);
            if kind == CollectionKind::Unknown {
                classify_collection(&satisfies.expression, ctx, visited)
            } else {
                kind
            }
        }
        Expression::TSAsExpression(ts_as) => classify_ts_type(&ts_as.type_annotation, ctx, visited),
        Expression::TSTypeAssertion(ts_assert) => {
            classify_ts_type(&ts_assert.type_annotation, ctx, visited)
        }
        Expression::AssignmentExpression(assign)
            if assign.operator == AssignmentOperator::Assign =>
        {
            classify_collection(&assign.right, ctx, visited)
        }
        Expression::ArrayExpression(_) => CollectionKind::Indexed,
        Expression::ObjectExpression(_)
        | Expression::FunctionExpression(_)
        | Expression::ArrowFunctionExpression(_)
        | Expression::ClassExpression(_)
        | Expression::TemplateLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::StringLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::RegExpLiteral(_) => CollectionKind::NonIndexed,
        Expression::NewExpression(new_expr) => {
            if let Expression::Identifier(ident) = new_expr.callee.without_parentheses()
                && (ident.name == "Array" || TYPED_ARRAY_NAMES.contains(&ident.name.as_str()))
                && ident.is_global_reference(ctx.scoping())
            {
                CollectionKind::Indexed
            } else {
                CollectionKind::NonIndexed
            }
        }
        Expression::CallExpression(call_expr) => {
            if !call_expr.optional
                && let Expression::Identifier(ident) = call_expr.callee.without_parentheses()
                && ident.name == "Array"
                && ident.is_global_reference(ctx.scoping())
            {
                return CollectionKind::Indexed;
            }
            if !call_expr.optional
                && let Expression::StaticMemberExpression(member_expr) =
                    call_expr.callee.without_parentheses()
                && !member_expr.optional
            {
                let method = member_expr.property.name.as_str();
                if let Expression::Identifier(obj) = member_expr.object.without_parentheses()
                    && obj.is_global_reference(ctx.scoping())
                {
                    let obj_name = obj.name.as_str();
                    if ((obj_name == "Array" || TYPED_ARRAY_NAMES.contains(&obj_name))
                        && matches!(method, "from" | "of"))
                        || (obj_name == "Object"
                            && matches!(
                                method,
                                "keys"
                                    | "values"
                                    | "entries"
                                    | "getOwnPropertyNames"
                                    | "getOwnPropertySymbols"
                            ))
                    {
                        return CollectionKind::Indexed;
                    }
                }
                if matches!(
                    method,
                    "copyWithin"
                        | "fill"
                        | "reverse"
                        | "sort"
                        | "toReversed"
                        | "toSorted"
                        | "toSpliced"
                        | "with"
                ) && classify_collection(&member_expr.object, ctx, visited)
                    == CollectionKind::Indexed
                {
                    return CollectionKind::Indexed;
                }
            }
            CollectionKind::Unknown
        }
        Expression::Identifier(ident) => classify_identifier_collection(ident, ctx, visited),
        _ => CollectionKind::Unknown,
    }
}

fn is_indexed_collection(expr: &Expression<'_>, ctx: &LintContext<'_>) -> bool {
    let mut visited = Vec::new();
    classify_collection(expr, ctx, &mut visited) == CollectionKind::Indexed
}

fn is_known_non_indexed_collection(expr: &Expression<'_>, ctx: &LintContext<'_>) -> bool {
    let mut visited = Vec::new();
    classify_collection(expr, ctx, &mut visited) == CollectionKind::NonIndexed
}

fn is_find_result_variable_used_only_as_boolean<'a>(
    node: &AstNode<'a>,
    call_expr: &CallExpression<'a>,
    receiver: &Expression<'a>,
    ctx: &LintContext<'a>,
) -> bool {
    let Some(var_decl_node) = outermost_paren_parent(node, ctx) else {
        return false;
    };
    let AstKind::VariableDeclarator(var_declarator) = var_decl_node.kind() else {
        return false;
    };
    let Some(init) = &var_declarator.init else {
        return false;
    };
    if init.without_parentheses().span() != call_expr.span
        || var_declarator.type_annotation.is_some()
    {
        return false;
    }
    let BindingPattern::BindingIdentifier(binding_ident) = &var_declarator.id else {
        return false;
    };

    let var_declaration_node = ctx.nodes().parent_node(var_decl_node.id());
    let AstKind::VariableDeclaration(var_declaration) = var_declaration_node.kind() else {
        return false;
    };
    if var_declaration.kind != VariableDeclarationKind::Const
        || matches!(
            ctx.nodes().parent_kind(var_declaration_node.id()),
            AstKind::ExportNamedDeclaration(_) | AstKind::ExportDeclaration(_)
        )
    {
        return false;
    }

    let symbol_id = binding_ident.symbol_id();
    if !ctx.scoping().symbol_redeclarations(symbol_id).is_empty()
        || ctx.scoping().symbol_flags(symbol_id).is_type()
    {
        return false;
    }

    let mut has_references = false;
    let is_indexed_collection_receiver = is_indexed_collection(receiver, ctx);

    for reference in ctx.scoping().get_resolved_references(symbol_id) {
        has_references = true;
        if !reference.is_read() || reference.is_write() || reference.is_type() {
            return false;
        }
        let ref_node = ctx.nodes().get_node(reference.node_id());
        let is_valid_use = if is_indexed_collection_receiver {
            is_boolean_node(ref_node, ctx)
        } else {
            is_boolean_call_argument(ref_node, ctx)
        };
        if !is_valid_use {
            return false;
        }
    }

    has_references
}

fn find_nullish_comparison_parent<'a, 'b>(
    node: &'b AstNode<'a>,
    ctx: &'b LintContext<'a>,
) -> Option<(&'b BinaryExpression<'a>, bool)> {
    let parent = outermost_paren_parent(node, ctx)?;

    let AstKind::BinaryExpression(bin_expr) = parent.kind() else {
        return None;
    };

    if bin_expr.left.without_parentheses().span() != node.kind().span() {
        return None;
    }

    let right_without_paren = bin_expr.right.without_parentheses();

    if right_without_paren.without_parentheses().is_undefined() {
        return match bin_expr.operator {
            BinaryOperator::Equality | BinaryOperator::StrictEquality => Some((bin_expr, true)),
            BinaryOperator::Inequality | BinaryOperator::StrictInequality => {
                Some((bin_expr, false))
            }
            _ => None,
        };
    }

    if right_without_paren.is_null() {
        return match bin_expr.operator {
            BinaryOperator::Equality => Some((bin_expr, true)),
            BinaryOperator::Inequality => Some((bin_expr, false)),
            _ => None,
        };
    }

    None
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        // Not `boolean`
        "const bar = foo.find(fn)",
        "const bar = foo.find(fn) || baz",
        "if (foo.find(fn) ?? bar) {}",
        // Not matched `CallExpression` — find
        "if (new foo.find(fn)) {}",
        "if (find(fn)) {}",
        r#"if (foo["find"](fn)) {}"#,
        r#"if (foo["fi" + "nd"](fn) /* find */) {}"#,
        "if (foo[`find`](fn)) {}",
        "if (foo[find](fn)) {}",
        "if (foo.notFind(fn) /* find */) {}",
        "if (foo.find()) {}",
        "if (foo.find(fn, thisArgument, extraArgument)) {}",
        "if (foo.find(...argumentsArray)) {}",
        // Not matched `CallExpression` — findLast
        "if (new foo.findLast(fn)) {}",
        "if (findLast(fn)) {}",
        r#"if (foo["findLast"](fn)) {}"#,
        r#"if (foo["fi" + "nd"](fn) /* findLast */) {}"#,
        "if (foo[`findLast`](fn)) {}",
        "if (foo[findLast](fn)) {}",
        "if (foo.notFind(fn) /* findLast */) {}",
        "if (foo.findLast()) {}",
        "if (foo.findLast(fn, thisArgument, extraArgument)) {}",
        "if (foo.findLast(...argumentsArray)) {}",
        // .filter(…).length > 0
        "array.filter(fn).length > 0.",
        "array.filter(fn).length > .0",
        "array.filter(fn).length > 0.0",
        "array.filter(fn).length > 0x00",
        "array.filter(fn).length < 0",
        "array.filter(fn).length >= 0",
        "0 > array.filter(fn).length",
        // .filter(…).length !== 0
        "array.filter(fn).length !== 0.",
        "array.filter(fn).length !== .0",
        "array.filter(fn).length !== 0.0",
        "array.filter(fn).length !== 0x00",
        "array.filter(fn).length != 0",
        "array.filter(fn).length === 0",
        "array.filter(fn).length == 0",
        "array.filter(fn).length = 0",
        "0 !== array.filter(fn).length",
        // .filter(…).length >= 1
        "array.filter(fn).length >= 1",
        "array.filter(fn).length >= 1.",
        "array.filter(fn).length >= 1.0",
        "array.filter(fn).length >= 0x1",
        "array.filter(fn).length > 1",
        "array.filter(fn).length < 1",
        "array.filter(fn).length = 1",
        "array.filter(fn).length += 1",
        "1 >= array.filter(fn).length",
        // .length
        "array.filter(fn)?.length > 0",
        "array.filter(fn)[length] > 0",
        "array.filter(fn).notLength > 0",
        "array.filter(fn).length() > 0",
        "+array.filter(fn).length >= 1",
        // .filter
        "array.filter?.(fn).length > 0",
        "array?.filter(fn).length > 0",
        "array.notFilter(fn).length > 0",
        "array.filter.length > 0",
        // jQuery#filter
        r#"$element.filter(":visible").length > 0"#,
        // Compare with `undefined`
        "foo.find(fn) == 0",
        r#"foo.find(fn) != """#,
        "foo.find(fn) === null",
        r#"foo.find(fn) !== "null""#,
        "foo.find(fn) >= undefined",
        "foo.find(fn) instanceof undefined",
        r#"typeof foo.find(fn) === "undefined""#,
        // findIndex: negative one
        "foo.notMatchedMethod(bar) !== -1",
        "new foo.findIndex(bar) !== -1",
        "foo.findIndex(bar, extraArgument) !== -1",
        "foo.findIndex(bar) instanceof -1",
        "foo.findIndex(...bar) !== -1",
        // findLastIndex: negative one
        "new foo.findLastIndex(bar) !== -1",
        "foo.findLastIndex(bar, extraArgument) !== -1",
        "foo.findLastIndex(bar) instanceof -1",
        "foo.findLastIndex(...bar) !== -1",
        // lodash/underscore findIndex
        "_.findIndex(bar)",
        "_.findIndex(foo, bar)",
        // Shadowed or non-global Boolean
        "const Boolean = value => value; if (Boolean(foo.find(fn))) {}",
        "function unicorn(Boolean) { if (Boolean(foo.find(fn))) {} }",
        // Known non-indexed receivers
        "if (new Foo().find(fn)) {}",
        "if (new Foo().findLast(fn)) {}",
        "const values = {find() {}}; const found = values.find(predicate); Boolean(found);",
        "const found = new Store().find(predicate); Boolean(found);",
        // `const found = ...` variable cases that should pass
        "const found = values.find(predicate); Boolean(found); use(found);",
        "const found = values.find(predicate); Boolean(found); if (found) {}",
        "const found = values.find(predicate); Boolean(found); !found;",
        "const found = values.find(predicate); Boolean(found && other);",
        "const found = values.find(predicate); Boolean(found, other);",
        "const found = values.find(predicate); new Boolean(found);",
        "const found = values.find(predicate); const Boolean = value => value; Boolean(found);",
        "function hasMatch(values, Boolean) { const found = values.find(predicate); return Boolean(found); }",
        "const found = values.find(predicate); Boolean(found); function hasMatch(Boolean) { return Boolean(found); }",
        "export const found = values.find(predicate); Boolean(found);",
        "const found = values.find(predicate); Boolean(found); export {found};",
        "let found = values.find(predicate); Boolean(found);",
        "const found = values.find(predicate); found = other; Boolean(found);",
        "const found = values.find(predicate); Boolean?.(found);",
        "const found = values?.find(predicate); Boolean(found);",
        "const found = values.find?.(predicate); Boolean(found);",
        "const found = [].find(fn);",
        "let found = [].find(fn); if (found) {}",
        "export const found = [].find(fn); if (found) {}",
        "const found: Item | undefined = values.find(predicate); Boolean(found);",
        "const found = values.find<Item>(predicate); Boolean(found);",
        "const found = values.find(predicate); Boolean(found as Item);",
        "const found = values.find(predicate); Boolean(found); type Found = typeof found;",
        "const found = [].find(fn); type found = string; if (found) {}",
        "function hasMatch(values: Uint8Array | {find(predicate: Function): unknown}) { const found = values.find(predicate); return !!found; }",
        "function hasMatch(values: Uint8Array) { const found: number | undefined = values.find(predicate); return Boolean(found); }",
        "function hasMatch(values: Uint8Array) { const found = values.find(predicate); return found; }",
        "function hasMatch(values: Set<number>) { const found = values.find(predicate); return Boolean(found); }",
    ];

    let fail = vec![
        // find — boolean contexts
        "const bar = !foo.find(fn)",
        "const bar = Boolean(foo.find(fn))",
        "const bar = !!Boolean(foo.find(fn))",
        "if (foo.find(fn)) {}",
        "const bar = foo.find(fn) ? 1 : 2",
        "while (foo.find(fn)) foo.shift();",
        "do {foo.shift();} while (foo.find(fn));",
        "for (; foo.find(fn); ) foo.shift();",
        // findLast — boolean contexts
        "const bar = !foo.findLast(fn)",
        "const bar = Boolean(foo.findLast(fn))",
        "const bar = !!Boolean(foo.findLast(fn))",
        "if (foo.findLast(fn)) {}",
        "const bar = foo.findLast(fn) ? 1 : 2",
        "while (foo.findLast(fn)) foo.shift();",
        "do {foo.shift();} while (foo.findLast(fn));",
        "for (; foo.findLast(fn); ) foo.shift();",
        // Comments
        "console.log(foo /* comment 1 */ . /* comment 2 */ find /* comment 3 */ (fn) ? a : b)",
        // jQuery.find — always truthy, should not be used as boolean
        r#"if (jQuery.find(".outer > div")) {}"#,
        // Actual messages
        "if (bar.find(fn)) {}",
        "if (bar.findLast(fn)) {}",
        // Snapshot cases
        r#"if (array.find(element => element === "🦄")) {}"#,
        r#"const foo = array.find(element => element === "🦄") ? bar : baz;"#,
        // Chained find — only the outer .find should report
        "
        if (
            array
                .find(element => Array.isArray(element))
            // ^^^^ This should NOT report
                .find(x => x === 0)
            // ^^^^ This should report
        ) {
        }
        ",
        // .filter(…).length
        "array.filter(fn).length > 0",
        "array.filter(fn).length !== 0",
        // TODO: Get this working.
        // "
        // if (
        //     ((
        //         ((
        //             ((
        //                 ((
        //                     array
        //                 ))
        //                     .filter(what_ever_here)
        //             ))
        //                 .length
        //         ))
        //         >
        //         (( 0 ))
        //     ))
        // );
        // ",
        // Compare with `undefined`
        "foo.find(fn) == null",
        "foo.find(fn) == undefined",
        "foo.find(fn) === undefined",
        "foo.find(fn) != null",
        "foo.find(fn) != undefined",
        "foo.find(fn) !== undefined",
        "foo.findLast(fn) == null",
        "foo.findLast(fn) == undefined",
        "foo.findLast(fn) === undefined",
        "foo.findLast(fn) != null",
        "foo.findLast(fn) != undefined",
        "foo.findLast(fn) !== undefined",
        r#"a = (( ((foo.find(fn))) == ((null)) )) ? "no" : "yes";"#,
        // findIndex: negative one || ( >= || < ) 0
        "foo.findIndex(bar) !== -1",
        "foo.findIndex(bar) != -1",
        "foo.findIndex(bar) > - 1",
        "foo.findIndex(bar) === -1",
        "foo.findIndex(bar) == - 1",
        "foo.findIndex(bar) >= 0",
        "foo.findIndex(bar) < 0",
        // findLastIndex: negative one || ( >= || < ) 0
        "foo.findLastIndex(bar) !== -1",
        "foo.findLastIndex(bar) != -1",
        "foo.findLastIndex(bar) > - 1",
        "foo.findLastIndex(bar) === -1",
        "foo.findLastIndex(bar) == - 1",
        "foo.findLastIndex(bar) >= 0",
        "foo.findLastIndex(bar) < 0",
        "foo.findIndex(bar) !== (( - 1 ))",
        "foo.findIndex(element => element.bar === 1) !== (( - 1 ))",
        "foo.findLastIndex(bar) !== (( - 1 ))",
        "foo.findLastIndex(element => element.bar === 1) !== (( - 1 ))",
        // `const found = ...` used only as boolean
        "const found = array.find(item => item > 2); Boolean(found);",
        "const found = array.findLast(item => item > 2); Boolean(found);",
        "const found = values.find(predicate); const first = Boolean(found); const second = Boolean(found);",
        "const values = []; const found = values.find(predicate); Boolean(found); if (found) {}",
        "const found = ((values).find(/* keep */ predicate, receiver)); Boolean(/* keep */ (found));",
        "const found = values.find(predicate); doSomething(); !Boolean(found);",
        "const found = values.find(predicate); function hasMatch() { return Boolean(found); }",
        "const found = new Uint8Array([0, 1]).find(predicate); Boolean(found);",
        "const found = new Uint8Array(values).find(predicate); if (found) {}",
        "const found = Uint8Array.from(values).find(predicate); !found;",
        "const found = new BigInt64Array(values).find(predicate); if (found) {}",
        "function hasMatch(values: Uint8Array) { const found = values.find(predicate); return !!found; }",
        "function hasMatch(values: readonly number[]) { const found = values.find(predicate); return !!found; }",
        "function hasMatch(values: number[] | Uint8Array) { const found = values.findLast(predicate); return !!found; }",
    ];

    let fix = vec![
        // find — boolean contexts
        ("const bar = !foo.find(fn)", "const bar = !foo.some(fn)"),
        ("const bar = Boolean(foo.find(fn))", "const bar = Boolean(foo.some(fn))"),
        ("const bar = !!Boolean(foo.find(fn))", "const bar = !!Boolean(foo.some(fn))"),
        ("if (foo.find(fn)) {}", "if (foo.some(fn)) {}"),
        ("const bar = foo.find(fn) ? 1 : 2", "const bar = foo.some(fn) ? 1 : 2"),
        ("while (foo.find(fn)) foo.shift();", "while (foo.some(fn)) foo.shift();"),
        ("do {foo.shift();} while (foo.find(fn));", "do {foo.shift();} while (foo.some(fn));"),
        ("for (; foo.find(fn); ) foo.shift();", "for (; foo.some(fn); ) foo.shift();"),
        // findLast — boolean contexts
        ("const bar = !foo.findLast(fn)", "const bar = !foo.some(fn)"),
        ("const bar = Boolean(foo.findLast(fn))", "const bar = Boolean(foo.some(fn))"),
        ("const bar = !!Boolean(foo.findLast(fn))", "const bar = !!Boolean(foo.some(fn))"),
        ("if (foo.findLast(fn)) {}", "if (foo.some(fn)) {}"),
        ("const bar = foo.findLast(fn) ? 1 : 2", "const bar = foo.some(fn) ? 1 : 2"),
        ("while (foo.findLast(fn)) foo.shift();", "while (foo.some(fn)) foo.shift();"),
        ("do {foo.shift();} while (foo.findLast(fn));", "do {foo.shift();} while (foo.some(fn));"),
        ("for (; foo.findLast(fn); ) foo.shift();", "for (; foo.some(fn); ) foo.shift();"),
        // Comments
        (
            "console.log(foo /* comment 1 */ . /* comment 2 */ find /* comment 3 */ (fn) ? a : b)",
            "console.log(foo /* comment 1 */ . /* comment 2 */ some /* comment 3 */ (fn) ? a : b)",
        ),
        // jQuery
        (r#"if (jQuery.find(".outer > div")) {}"#, r#"if (jQuery.some(".outer > div")) {}"#),
        // Actual messages
        ("if (bar.find(fn)) {}", "if (bar.some(fn)) {}"),
        ("if (bar.findLast(fn)) {}", "if (bar.some(fn)) {}"),
        // Snapshot cases
        (
            r#"if (array.find(element => element === "🦄")) {}"#,
            r#"if (array.some(element => element === "🦄")) {}"#,
        ),
        (
            r#"const foo = array.find(element => element === "🦄") ? bar : baz;"#,
            r#"const foo = array.some(element => element === "🦄") ? bar : baz;"#,
        ),
        // .filter(…).length
        ("array.filter(fn).length > 0", "array.some(fn)"),
        ("array.filter(fn).length !== 0", "array.some(fn)"),
        // Compare with `undefined`
        ("foo.find(fn) == null", "!foo.some(fn)"),
        ("foo.find(fn) == undefined", "!foo.some(fn)"),
        ("foo.find(fn) === undefined", "!foo.some(fn)"),
        ("foo.find(fn) != null", "foo.some(fn)"),
        ("foo.find(fn) != undefined", "foo.some(fn)"),
        ("foo.find(fn) !== undefined", "foo.some(fn)"),
        ("foo.findLast(fn) == null", "!foo.some(fn)"),
        ("foo.findLast(fn) == undefined", "!foo.some(fn)"),
        ("foo.findLast(fn) === undefined", "!foo.some(fn)"),
        ("foo.findLast(fn) != null", "foo.some(fn)"),
        ("foo.findLast(fn) != undefined", "foo.some(fn)"),
        ("foo.findLast(fn) !== undefined", "foo.some(fn)"),
        (
            r#"a = (( ((foo.find(fn))) == ((null)) )) ? "no" : "yes";"#,
            r#"a = (( !((foo.some(fn))) )) ? "no" : "yes";"#,
        ),
        // `const found = ...` used only as boolean
        (
            "const found = array.find(item => item > 2); Boolean(found);",
            "const found = array.some(item => item > 2); Boolean(found);",
        ),
        (
            "const found = array.findLast(item => item > 2); Boolean(found);",
            "const found = array.some(item => item > 2); Boolean(found);",
        ),
        (
            "const found = values.find(predicate); const first = Boolean(found); const second = Boolean(found);",
            "const found = values.some(predicate); const first = Boolean(found); const second = Boolean(found);",
        ),
        (
            "const values = []; const found = values.find(predicate); Boolean(found); if (found) {}",
            "const values = []; const found = values.some(predicate); Boolean(found); if (found) {}",
        ),
        (
            "const found = ((values).find(/* keep */ predicate, receiver)); Boolean(/* keep */ (found));",
            "const found = ((values).some(/* keep */ predicate, receiver)); Boolean(/* keep */ (found));",
        ),
        (
            "const found = values.find(predicate); doSomething(); !Boolean(found);",
            "const found = values.some(predicate); doSomething(); !Boolean(found);",
        ),
        (
            "const found = values.find(predicate); function hasMatch() { return Boolean(found); }",
            "const found = values.some(predicate); function hasMatch() { return Boolean(found); }",
        ),
        (
            "const found = new Uint8Array([0, 1]).find(predicate); Boolean(found);",
            "const found = new Uint8Array([0, 1]).some(predicate); Boolean(found);",
        ),
        (
            "const found = new Uint8Array(values).find(predicate); if (found) {}",
            "const found = new Uint8Array(values).some(predicate); if (found) {}",
        ),
        (
            "const found = Uint8Array.from(values).find(predicate); !found;",
            "const found = Uint8Array.from(values).some(predicate); !found;",
        ),
        (
            "const found = new BigInt64Array(values).find(predicate); if (found) {}",
            "const found = new BigInt64Array(values).some(predicate); if (found) {}",
        ),
        (
            "function hasMatch(values: Uint8Array) { const found = values.find(predicate); return !!found; }",
            "function hasMatch(values: Uint8Array) { const found = values.some(predicate); return !!found; }",
        ),
        (
            "function hasMatch(values: readonly number[]) { const found = values.find(predicate); return !!found; }",
            "function hasMatch(values: readonly number[]) { const found = values.some(predicate); return !!found; }",
        ),
        (
            "function hasMatch(values: number[] | Uint8Array) { const found = values.findLast(predicate); return !!found; }",
            "function hasMatch(values: number[] | Uint8Array) { const found = values.some(predicate); return !!found; }",
        ),
    ];

    Tester::new(PreferArraySome::NAME, PreferArraySome::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();

    // Edge cases: non-test ForStatement slots, reversed nullish comparisons,
    // and shadowed TS type names.
    let extra_pass = vec![
        "for (foo.find(fn); ; ) {}",
        "for (; ; foo.find(fn)) {}",
        "undefined === foo.find(fn)",
        "null !== foo.find(fn)",
        "type Uint8Array = { find(fn: Function): string }; function f(values: Uint8Array) { const found = values.find(predicate); return Boolean(found); }",
        "type A = B; type B = { find(fn: Function): string }; function f(values: A) { const found = values.find(predicate); return Boolean(found); }",
    ];
    let extra_fail = vec![
        "type Set = number[]; function f(values: Set) { const found = values.find(predicate); return Boolean(found); }",
        "type Set = readonly number[]; function f(values: Set) { const found = values.find(predicate); return !!found; }",
    ];
    let extra_fix = vec![
        (
            "type Set = number[]; function f(values: Set) { const found = values.find(predicate); return Boolean(found); }",
            "type Set = number[]; function f(values: Set) { const found = values.some(predicate); return Boolean(found); }",
        ),
        (
            "type Set = readonly number[]; function f(values: Set) { const found = values.find(predicate); return !!found; }",
            "type Set = readonly number[]; function f(values: Set) { const found = values.some(predicate); return !!found; }",
        ),
    ];
    Tester::new(PreferArraySome::NAME, PreferArraySome::PLUGIN, extra_pass, extra_fail)
        .change_rule_path_extension("ts")
        .expect_fix(extra_fix)
        .test();
}
