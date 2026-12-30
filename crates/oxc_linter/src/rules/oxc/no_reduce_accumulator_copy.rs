use oxc_ast::{
    AstKind,
    ast::{
        Argument, CallExpression, ChainElement, Expression, TSType, TSTypeName,
        TSTypeOperatorOperator,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{Reference, SymbolId};
use oxc_span::GetSpan;
use oxc_str::JSStr;
use rustc_hash::FxHashSet;

use crate::{
    AstNode,
    ast_util::{get_enclosing_function, is_method_call, iter_outer_expressions},
    context::LintContext,
    rule::Rule,
};

#[derive(Debug, Default, Clone)]
pub struct NoReduceAccumulatorCopy;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports copies of the accumulator in inline `reduce()` and `reduceRight()`
    /// callbacks made with `Object.assign({}, acc, ...)` or `Array.from(acc)`.
    /// When the initial value is known to be an array, it also checks `concat()`,
    /// `slice()`, `toSpliced()`, `toSorted()`, `toReversed()` and `with()`.
    /// Use `oxc/no-accumulating-spread` to check spread syntax.
    ///
    /// ### Why is this bad?
    ///
    /// Copying a growing accumulator on each iteration can turn a linear operation
    /// into a quadratic one. If the accumulator is shared, mutating it can change
    /// what other code sees. Use a fresh accumulator or a method such as `map()`.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// items.reduce((acc, item) => acc.concat(item), []);
    /// items.reduce((acc, item) => Object.assign({}, acc, { [item.id]: item }), {});
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// items.reduce((acc, item) => {
    ///   acc.push(item);
    ///   return acc;
    /// }, []);
    /// items.reduce((acc, item) => Object.assign(acc, { [item.id]: item }), {});
    /// ```
    NoReduceAccumulatorCopy,
    oxc,
    perf,
    version = "next",
    short_description =
        "Disallow copying the accumulator with object or array methods in reducers.",
);

impl Rule for NoReduceAccumulatorCopy {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call) = node.kind() else { return };
        let Some(member) = call.callee.get_member_expr() else { return };
        let Some(method) = member.static_property_name().and_then(JSStr::as_str) else {
            return;
        };
        let object = member.object();
        let args = &call.arguments;
        let sources = match method {
            "assign" if args.len() >= 2 && is_global(object, "Object", ctx) => {
                if !matches!(
                    args[0].as_expression().map(Expression::get_inner_expression),
                    Some(Expression::ObjectExpression(_))
                ) {
                    return;
                }
                Some(&args[1..])
            }
            "from" if !args.is_empty() && is_global(object, "Array", ctx) => Some(&args[..1]),
            "concat" | "slice" | "toSpliced" | "toSorted" | "toReversed" | "with"
                if object.get_identifier_reference().is_some() =>
            {
                None
            }
            _ => return,
        };
        let Some((acc, reducer)) = enclosing_reducer(node, ctx) else { return };
        let copied = if let Some(sources) = sources {
            sources
                .iter()
                .filter_map(Argument::as_expression)
                .any(|expr| references_accumulator(expr, acc, ctx))
        } else {
            // Strings and user-defined objects can have methods with the same names.
            references_accumulator(object, acc, ctx)
                && reducer
                    .arguments
                    .get(1)
                    .and_then(Argument::as_expression)
                    .is_some_and(|init| is_array(init, ctx))
        };
        if copied {
            ctx.diagnostic(
                OxcDiagnostic::warn("Avoid copying the accumulator on each reduction step.")
                    .with_label(call.span)
                    .with_note("Repeatedly copying a growing accumulator can take quadratic time.")
                    .with_help("Use a fresh accumulator, update it in place and return it."),
            );
        }
    }
}

fn is_global(expr: &Expression, name: &str, ctx: &LintContext) -> bool {
    expr.get_identifier_reference()
        .is_some_and(|id| id.name == name && ctx.semantic().is_reference_to_global_variable(id))
}

fn enclosing_reducer<'a>(
    node: &AstNode<'a>,
    ctx: &LintContext<'a>,
) -> Option<(SymbolId, &'a CallExpression<'a>)> {
    let callback = get_enclosing_function(node, ctx.semantic())?;
    let AstKind::CallExpression(call) =
        iter_outer_expressions(ctx.nodes(), callback.id()).next()?
    else {
        return None;
    };
    if !is_method_call(call, None, Some(&["reduce", "reduceRight"]), Some(1), Some(2))
        || call.arguments[0].as_expression()?.get_inner_expression().span() != callback.span()
    {
        return None;
    }
    let params = match callback.kind() {
        AstKind::ArrowFunctionExpression(arrow) => &arrow.params,
        AstKind::Function(func) => &func.params,
        _ => return None,
    };
    Some((params.items.first()?.pattern.get_binding_identifier()?.symbol_id(), call))
}

fn references_accumulator<'a>(
    mut expr: &'a Expression<'a>,
    acc: SymbolId,
    ctx: &LintContext<'a>,
) -> bool {
    let mut seen = FxHashSet::default();
    while let Some(id) = expr.get_identifier_reference() {
        let Some(symbol) = ctx.scoping().get_reference(id.reference_id()).symbol_id() else {
            return false;
        };
        if symbol == acc {
            return true;
        }
        let Some(init) = const_initializer(symbol, &mut seen, ctx) else { return false };
        expr = init;
    }
    false
}

fn const_initializer<'a>(
    symbol: SymbolId,
    seen: &mut FxHashSet<SymbolId>,
    ctx: &LintContext<'a>,
) -> Option<&'a Expression<'a>> {
    let AstKind::VariableDeclarator(decl) = ctx.semantic().symbol_declaration(symbol).kind() else {
        return None;
    };
    if !ctx.scoping().symbol_flags(symbol).is_const_variable()
        || decl.id.get_binding_identifier().is_none()
        || !seen.insert(symbol)
        || ctx.semantic().symbol_references(symbol).any(Reference::is_write)
    {
        return None;
    }
    decl.init.as_ref()
}

fn is_array<'a>(mut expr: &'a Expression<'a>, ctx: &LintContext<'a>) -> bool {
    let mut seen = FxHashSet::default();
    loop {
        let call = match expr.get_inner_expression() {
            Expression::ArrayExpression(_) => return true,
            Expression::Identifier(id) => {
                let Some(symbol) = ctx.scoping().get_reference(id.reference_id()).symbol_id()
                else {
                    return false;
                };
                let annotation = match ctx.semantic().symbol_declaration(symbol).kind() {
                    AstKind::VariableDeclarator(decl) => &decl.type_annotation,
                    AstKind::FormalParameter(param) => &param.type_annotation,
                    _ => return false,
                };
                if let Some(annotation) = annotation {
                    return !ctx.semantic().symbol_references(symbol).any(Reference::is_write)
                        && is_array_type(&annotation.type_annotation);
                }
                let Some(init) = const_initializer(symbol, &mut seen, ctx) else { return false };
                expr = init;
                continue;
            }
            Expression::CallExpression(call) => call,
            Expression::ChainExpression(chain) => {
                let ChainElement::CallExpression(call) = &chain.expression else { return false };
                call
            }
            _ => return false,
        };
        let Some(member) = call.callee.get_member_expr() else { return false };
        if !matches!(
            member.static_property_name().and_then(JSStr::as_str),
            Some(
                "map"
                    | "filter"
                    | "flatMap"
                    | "slice"
                    | "concat"
                    | "toSorted"
                    | "toReversed"
                    | "toSpliced"
            )
        ) {
            return false;
        }
        expr = member.object();
    }
}

fn is_array_type(mut ty: &TSType) -> bool {
    loop {
        match ty.without_parenthesized() {
            TSType::TSArrayType(_) | TSType::TSTupleType(_) => return true,
            TSType::TSTypeOperatorType(op) if op.operator == TSTypeOperatorOperator::Readonly => {
                ty = &op.type_annotation;
            }
            TSType::TSTypeReference(reference) => {
                return matches!(&reference.type_name, TSTypeName::IdentifierReference(id) if matches!(id.name.as_str(), "Array" | "ReadonlyArray"));
            }
            _ => return false,
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "xs.reduce((acc, x) => Object.assign(acc, x), {})",
        "xs.reduce((acc, x) => Object.assign({}, x), {})",
        "xs.reduce((acc, x) => Object.assign(target, acc, x), {})",
        "xs.reduce((acc, x) => Array.from(x), [])",
        "xs.reduce((acc, x) => x.concat(acc), [])",
        "xs.reduce((acc, x) => acc.concat(x), '')",
        "xs.reduce((acc, x) => acc.slice())",
        "xs.reduce((acc, x) => acc.with(x), custom.map(f))",
        "xs.reduce((acc, x) => [...acc, x], [])",
        "xs.map((acc, x) => acc.concat(x), [])",
        "xs.reduce(fn, (acc, x) => Array.from(acc))",
        "xs.reduce((acc, x) => Array.from(acc), [], extra)",
        "xs.reduce(({ acc }, x) => Array.from(acc), {})",
        "xs.reduce((acc, x) => x.map(() => acc.slice()), [])",
        "xs.reduce((acc, x) => { const acc2 = x; return acc2.slice() }, [])",
        "xs.reduce((acc, x) => { let a = acc; a = x; return a.slice() }, [])",
        "xs.reduce((acc, x) => { const a = b, b = a; return a.slice() }, [])",
        "const a = b, b = a; xs.reduce(acc => acc.slice(), a)",
        "function f(Object) { return xs.reduce(acc => Object.assign({}, acc), {}) }",
        "function f(Array) { return xs.reduce(acc => Array.from(acc), []) }",
        "let seed: number[] = []; seed = other; xs.reduce(acc => acc.slice(), seed)",
        "xs.reduce((acc, x) => { if (x) { const acc = x; return Array.from(acc) } return acc }, [])",
    ];
    let fail = vec![
        "xs.reduce((acc, x) => Object.assign({}, acc, x), {})",
        "xs.reduceRight(function (acc, x) { return Object.assign({ x }, other, acc) }, {})",
        "xs.reduce((acc = []) => Array.from(acc))",
        "xs.reduce((acc, x) => acc.concat(x), [])",
        "xs.reduceRight(acc => acc.slice(), [])",
        "xs.reduce((acc, x) => acc.toSpliced(0, 0, x), [])",
        "xs.reduce(acc => acc.toSorted(), [])",
        "xs.reduce(acc => acc.toReversed(), [])",
        "xs.reduce((acc, x) => acc.with(0, x), [])",
        "xs.reduce((acc, x) => { const a = acc, b = a!; return b.concat(x) }, [])",
        "xs['reduceRight'](((acc) => (Array as any)['from'](acc!)) as any, [])",
        "const seed = []; xs.reduce(acc => acc?.['slice'](), seed.map(f).filter(g))",
        "function f(seed: readonly number[]) { return xs.reduce(acc => acc.slice(), seed) }",
        "const seed: ReadonlyArray<number> = data; xs.reduce(acc => acc.slice(), seed)",
        "function f(seed: [number]) { return xs.reduce(acc => acc.slice(), seed) }",
        "function f(seed: Array<number>) { return xs.reduce(acc => acc.slice(), seed) }",
    ];
    Tester::new(NoReduceAccumulatorCopy::NAME, NoReduceAccumulatorCopy::PLUGIN, pass, fail)
        .test_and_snapshot();
}
