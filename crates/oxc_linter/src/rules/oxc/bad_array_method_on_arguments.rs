use oxc_ast::{AstKind, MemberExpressionKind};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{NodeId, Reference};
use oxc_span::{GetSpan, Span};
use oxc_str::{JSStr, static_ident};

use crate::{ast_util::iter_outer_expressions, context::LintContext, rule::Rule};

fn bad_array_method_on_arguments_diagnostic(method_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Bad array method on `arguments`.")
        .with_help(format!(
            "The `arguments` object does not have a `{method_name}()` method. If you intended to use an array method, consider using rest parameters instead or converting the `arguments` object to an array."
        ))
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct BadArrayMethodOnArguments;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule applies when an array method is called on the arguments object itself.
    ///
    /// ### Why is this bad?
    ///
    /// The [arguments object](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions/arguments)
    /// is not an array, but an array-like object. It should be converted to a real array before calling an array method.
    /// Otherwise, a TypeError exception will be thrown because of the non-existent method.
    ///
    /// Note that you probably don't need this rule if you are using exclusively
    /// TypeScript, as it will catch these errors when typechecking.
    ///
    /// `arguments` usage is usually discouraged in modern JavaScript, and you should prefer using
    /// rest parameters instead, e.g. `function sum(...args)`.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// function add(x, y) {
    ///   return x + y;
    /// }
    /// function sum() {
    ///   return arguments.reduce(add, 0);
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// function add(x, y) {
    ///   return x + y;
    /// }
    ///
    /// function sum(...args) {
    ///   return args.reduce(add, 0);
    /// }
    /// ```
    BadArrayMethodOnArguments,
    oxc,
    correctness,
    recommended,
    version = "0.0.3",
    short_description =
        "This rule applies when an array method is called on the arguments object itself.",
);

impl Rule for BadArrayMethodOnArguments {
    fn run_once(&self, ctx: &LintContext<'_>) {
        let scoping = ctx.scoping();
        if let Some(references) = scoping.root_unresolved_references().get("arguments") {
            for &reference_id in references {
                check_reference(scoping.get_reference(reference_id), ctx);
            }
        }

        for scope_id in scoping.scope_descendants_from_root() {
            let flags = scoping.scope_flags(scope_id);
            if !flags.is_function() || flags.is_arrow() {
                continue;
            }
            let Some(symbol_id) = scoping.get_binding(scope_id, static_ident!("arguments")) else {
                continue;
            };
            // Bare `var arguments` declarations retain the function's implicit arguments object.
            if !scoping.symbol_declarations(symbol_id).all(|id| is_bare_var_declaration(id, ctx)) {
                continue;
            }
            for reference in scoping.get_resolved_references(symbol_id) {
                check_reference(reference, ctx);
            }
        }
    }
}

fn is_bare_var_declaration(node_id: NodeId, ctx: &LintContext<'_>) -> bool {
    let AstKind::VariableDeclarator(declarator) = ctx.nodes().kind(node_id) else {
        return false;
    };
    if declarator.init.is_some() || !declarator.id.is_binding_identifier() {
        return false;
    }
    let declaration_node = ctx.nodes().parent_node(node_id);
    let AstKind::VariableDeclaration(declaration) = declaration_node.kind() else {
        return false;
    };
    declaration.kind.is_var()
        && !matches!(
            ctx.nodes().parent_kind(declaration_node.id()),
            AstKind::ForInStatement(_) | AstKind::ForOfStatement(_)
        )
}

fn check_reference(reference: &Reference, ctx: &LintContext<'_>) {
    if !reference.is_value() {
        return;
    }
    // Skip parentheses and TypeScript wrappers, as `is_specific_id` does below.
    let Some(parent) = iter_outer_expressions(ctx.nodes(), reference.node_id()).next() else {
        return;
    };
    let member_expr = match parent {
        AstKind::ComputedMemberExpression(member_expr) => {
            MemberExpressionKind::Computed(member_expr)
        }
        AstKind::StaticMemberExpression(member_expr) => MemberExpressionKind::Static(member_expr),
        _ => return,
    };
    if !member_expr.object().is_specific_id_in("arguments", ctx.row_context()) {
        return;
    }

    let AstKind::CallExpression(_) = ctx.nodes().parent_kind(parent.node_id()) else {
        return;
    };
    let Some(name) = member_expr.static_property_name().and_then(JSStr::as_str) else {
        return;
    };
    if ARRAY_METHODS.binary_search(&name).is_ok() {
        ctx.diagnostic(bad_array_method_on_arguments_diagnostic(name, member_expr.span()));
    }
}

/// <https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array#instance_methods>
#[rustfmt::skip]
const ARRAY_METHODS: [&str; 38] = [
    "@@iterator",
    "at",
    "concat", "copyWithin",
    "entries", "every",
    "fill", "filter", "find", "findIndex", "findLast", "findLastIndex", "flat", "flatMap", "forEach",
    "groupBy",
    "includes", "indexOf",
    "join",
    "keys",
    "lastIndexOf",
    "map",
    "pop", "push",
    "reduce", "reduceRight", "reverse",
    "shift", "slice", "some", "sort", "splice",
    "toReversed", "toSorted", "toSpliced",
    "unshift",
    "values",
    "with",
];

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "function fn() {}",
        "function fn(...args) {return args.reduce((prev, cur) => prev + cur, 0)}",
        "function fn() {arguments.foo}",
        "function fn() {arguments.map}",
        "function fn() {arguments[method] }",
        "function fn() {let method='map'; arguments[method](() => {}) }",
        "function fn() {arguments['map']}",
        "function fn() {arguments[`map`]}",
        "function fn() {arg['map'](() => {})}",
        "function fn() {foo.arguments.map}",
        "function fn() {arguments[`map${''}`]((prev, cur) => prev + cur, 0)}",
        "function fn() {arguments[`${''}map`]((prev, cur) => prev + cur, 0)}",
        "function fn() {arguments[`${'map'}`]((prev, cur) => prev + cur, 0)}",
        "function fn() {arguments.toLocaleString(() => {})}",
        "function fn() {arguments.toString(() => {})}",
        "function fn() { Array.prototype.slice.call(arguments) }",
        "const arguments = []; arguments.map(() => {})",
        "function fn(arguments) { arguments.map(() => {}) }",
        "function fn() { const arguments = []; arguments.map(() => {}) }",
        "const arguments = []; const fn = () => arguments.map(() => {})",
        "function fn() { object[arguments]() }",
        "function fn() { object[(arguments)]() }",
        "function fn() { var arguments = []; arguments.map(() => {}) }",
        "function fn(arguments) { var arguments; arguments.map(() => {}) }",
        "function fn() { var arguments; var arguments = []; arguments.map(() => {}) }",
        "function fn() { var arguments = []; var arguments; arguments.map(() => {}) }",
        "const fn = () => { var arguments; arguments.map(() => {}) }",
        "var arguments; arguments.map(() => {})",
        "function fn() { for (var arguments of [[]]) arguments.map(() => {}) }",
        "function fn() { for (var arguments in {}) arguments.map(() => {}) }",
    ];

    let fail = vec![
        "function fn() {arguments['map'](() => {})}",
        "function fn() {arguments[`map`](() => {})}",
        "function fn() {arguments.at(0)}",
        "function fn() {arguments.concat([])}",
        "function fn() {arguments.copyWithin(0)}",
        "function fn() {arguments.entries()}",
        "function fn() {arguments.every(() => {})}",
        "function fn() {arguments.fill(() => {})}",
        "function fn() {arguments.filter(() => {})}",
        "function fn() {arguments.find(() => {})}",
        "function fn() {arguments.findIndex(() => {})}",
        "function fn() {arguments.findLast(() => {})}",
        "function fn() {arguments.findLastIndex(() => {})}",
        "function fn() {arguments.flat(() => {})}",
        "function fn() {arguments.flatMap(() => {})}",
        "function fn() {arguments.forEach(() => {})}",
        "function fn() {arguments.groupBy(() => {})}",
        "function fn() {arguments.includes(() => {})}",
        "function fn() {arguments.indexOf(() => {})}",
        "function fn() {arguments.join()}",
        "function fn() {arguments.keys()}",
        "function fn() {arguments.lastIndexOf('')}",
        "function fn() {arguments.map(() => {})}",
        "function fn() {arguments.pop()}",
        "function fn() {arguments.push('')}",
        "function fn() {arguments.reduce(() => {})}",
        "function fn() {arguments.reduceRight(() => {})}",
        "function fn() {arguments.reverse()}",
        "function fn() {arguments.shift()}",
        "function fn() {arguments.slice()}",
        "function fn() {arguments.some(() => {})}",
        "function fn() {arguments.sort(() => {})}",
        "function fn() {arguments.splice(() => {})}",
        "function fn() {arguments.toReversed(() => {})}",
        "function fn() {arguments.toSorted(() => {})}",
        "function fn() {arguments.toSpliced(0)}",
        "function fn() {arguments.unshift()}",
        "function fn() {arguments.values()}",
        "function fn() {arguments['@@iterator'](() => {})}",
        "const arr = [1, 2, 3, 4, 5];
         function fn() { arguments.with(2, 6) }
         fn(arr)",
        "const arguments = []; function fn() { arguments.map(() => {}) }",
        "const arguments = []; function fn(value = arguments.map(() => {})) {}",
        "const arguments = []; function fn() { return () => arguments.map(() => {}) }",
        "function fn() { arguments.map(() => {}); arguments.filter(() => {}) }",
        "function fn() { var arguments; arguments.map(() => {}) }",
        "function fn() { var arguments; arguments['map'](() => {}) }",
        "function fn() { var arguments; return () => arguments.map(() => {}) }",
        "function fn() { { var arguments; } arguments.map(() => {}) }",
        "function fn() { var arguments; var arguments; arguments.map(() => {}) }",
        "function fn() { var arguments; arguments.map(() => {}); arguments = []; }",
        "function fn() { (arguments).map(() => {}) }",
        "function fn() { (arguments as any).map(() => {}) }",
        "function fn() { arguments!.map(() => {}) }",
    ];

    Tester::new(BadArrayMethodOnArguments::NAME, BadArrayMethodOnArguments::PLUGIN, pass, fail)
        .test_and_snapshot();

    // Angle-bracket assertions are not valid in `.tsx` files.
    let fail = vec!["function fn() { (<any>arguments).map(() => {}) }"];
    Tester::new(
        BadArrayMethodOnArguments::NAME,
        BadArrayMethodOnArguments::PLUGIN,
        Vec::<&str>::new(),
        fail,
    )
    .change_rule_path_extension("ts")
    .test();
}

#[test]
// This needs to be sorted or else binary_search will not work correctly.
fn test_array_is_sorted() {
    assert!(ARRAY_METHODS.is_sorted());
}
