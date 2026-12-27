use oxc_ast::{
    AstKind,
    ast::{
        Expression, IdentifierReference, MemberExpression, TSType, TSTypeName,
        TSTypeOperatorOperator, VariableDeclarationKind,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::SymbolId;
use oxc_span::GetSpan;

use crate::{
    AstNode,
    ast_util::{get_symbol_id_of_variable, variable_declaration_kind},
    context::LintContext,
    rule::Rule,
};

#[derive(Debug, Default, Clone)]
pub struct NoUnusedBuiltinMethodReturn;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports discarded results from selected Array, Set, and Temporal methods
    /// when the receiver can be identified from the source.
    ///
    /// ### Why is this bad?
    ///
    /// A method such as `toSorted()` or `union()` returns a new collection.
    /// Discarding it leaves the original collection unchanged. If the call is
    /// intentional, use `void` to make the discard explicit.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// const items = [2, 1];
    /// items.toSorted();
    /// new Set(items).union(other);
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// const items = [2, 1];
    /// const sorted = items.toSorted();
    /// const combined = new Set(items).union(other);
    /// ```
    NoUnusedBuiltinMethodReturn,
    unicorn,
    suspicious,
    recommended,
    version = "next",
    short_description = "Disallow ignoring the return value of selected built-in methods.",
);

impl Rule for NoUnusedBuiltinMethodReturn {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call) = node.kind() else { return };
        let Some(member) = call.callee.get_inner_expression().as_member_expression() else {
            return;
        };
        let Some(method) = method_name(member, ctx) else { return };
        if !is_discarded(node, ctx) {
            return;
        }
        let tracked = match method {
            "has"
            | "union"
            | "intersection"
            | "difference"
            | "symmetricDifference"
            | "isSubsetOf"
            | "isSupersetOf"
            | "isDisjointFrom" => stable_builtin_kind(member.object(), ctx) == Some(Builtin::Set),
            "with" | "add" | "subtract" | "round" => {
                match stable_builtin_kind(member.object(), ctx) {
                    Some(Builtin::Array) => method == "with",
                    Some(Builtin::Temporal(methods)) => methods.contains(match method {
                        "with" => TemporalMethods::WITH,
                        "round" => TemporalMethods::ROUND,
                        _ => TemporalMethods::ADD_SUBTRACT,
                    }),
                    _ => false,
                }
            }
            "at" | "concat" | "entries" | "every" | "filter" | "find" | "findIndex"
            | "findLast" | "findLastIndex" | "flat" | "flatMap" | "includes" | "indexOf"
            | "join" | "keys" | "lastIndexOf" | "map" | "some" | "slice" | "toReversed"
            | "toSorted" | "toSpliced" | "values" => {
                stable_builtin_kind(member.object(), ctx) == Some(Builtin::Array)
            }
            _ => false,
        };
        if !tracked {
            return;
        }
        let span = match member {
            MemberExpression::StaticMemberExpression(m) => m.property.span,
            MemberExpression::ComputedMemberExpression(m) => m.expression.span(),
            MemberExpression::PrivateFieldExpression(_) => return,
        };
        ctx.diagnostic(
            OxcDiagnostic::warn(format!("The return value of `{method}()` is ignored."))
                .with_label(span)
                .with_help("Use the result or explicitly discard it with `void`."),
        );
    }
}

fn method_name<'a>(member: &'a MemberExpression<'a>, ctx: &LintContext<'a>) -> Option<&'a str> {
    if let Some(name) = member.static_property_name() {
        return name.as_str();
    }
    let MemberExpression::ComputedMemberExpression(computed) = member else { return None };
    let Expression::Identifier(id) = computed.expression.get_inner_expression() else {
        return None;
    };
    let symbol = get_symbol_id_of_variable(id, ctx)?;
    if ctx.scoping().symbol_is_mutated(symbol)
        || !ctx.scoping().symbol_redeclarations(symbol).is_empty()
    {
        return None;
    }
    let AstKind::VariableDeclarator(var) = ctx.symbol_declaration(symbol).kind() else {
        return None;
    };
    if !var.id.is_binding_identifier() || !variable_declaration_kind(var, ctx.nodes())?.is_const() {
        return None;
    }
    let Expression::StringLiteral(literal) = var.init.as_ref()?.get_inner_expression() else {
        return None;
    };
    literal.value.as_str()
}

fn is_discarded(node: &AstNode<'_>, ctx: &LintContext<'_>) -> bool {
    let mut span = node.span();
    for parent in ctx.nodes().ancestors(node.id()) {
        match parent.kind() {
            AstKind::ParenthesizedExpression(_)
            | AstKind::ChainExpression(_)
            | AstKind::AwaitExpression(_)
            | AstKind::TSAsExpression(_)
            | AstKind::TSTypeAssertion(_)
            | AstKind::TSNonNullExpression(_)
            | AstKind::TSSatisfiesExpression(_)
            | AstKind::TSInstantiationExpression(_) => {}
            AstKind::ExpressionStatement(_) => return true,
            AstKind::SequenceExpression(s)
                if s.expressions.last().is_some_and(|last| last.span() != span) =>
            {
                return true;
            }
            AstKind::ForStatement(stmt) => {
                return stmt.init.as_ref().is_some_and(|init| init.span() == span)
                    || stmt.update.as_ref().is_some_and(|update| update.span() == span);
            }
            _ => return false,
        }
        span = parent.span();
    }
    false
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Builtin {
    Set,
    Array,
    Temporal(TemporalMethods),
}

bitflags::bitflags! {
    #[derive(Clone, Copy, PartialEq, Eq)]
    struct TemporalMethods: u8 {
        const ADD_SUBTRACT = 1;
        const WITH = 2;
        const ROUND = 4;
    }
}

fn temporal(name: &str) -> Option<Builtin> {
    let methods = match name {
        "Instant" => TemporalMethods::ADD_SUBTRACT | TemporalMethods::ROUND,
        "PlainMonthDay" => TemporalMethods::WITH,
        "PlainDate" | "PlainYearMonth" => TemporalMethods::ADD_SUBTRACT | TemporalMethods::WITH,
        "ZonedDateTime" | "PlainTime" | "PlainDateTime" | "Duration" => TemporalMethods::all(),
        _ => return None,
    };
    Some(Builtin::Temporal(methods))
}

fn temporal_constructor(expr: &Expression<'_>, ctx: &LintContext<'_>) -> Option<Builtin> {
    let Expression::StaticMemberExpression(m) = expr.without_parentheses() else { return None };
    let id = m.object.get_identifier_reference()?;
    if m.optional || id.name != "Temporal" || !ctx.is_reference_to_global_variable(id) {
        return None;
    }
    temporal(m.property.name.as_str())
}

fn annotated<'a>(ty: &'a TSType<'a>, ctx: &LintContext<'a>, budget: &mut usize) -> Option<Builtin> {
    *budget = budget.checked_sub(1)?;
    let reference = match ty.without_parenthesized() {
        TSType::TSArrayType(_) | TSType::TSTupleType(_) => return Some(Builtin::Array),
        TSType::TSTypeOperatorType(op)
            if op.operator == TSTypeOperatorOperator::Readonly
                && matches!(
                    op.type_annotation.without_parenthesized(),
                    TSType::TSArrayType(_) | TSType::TSTupleType(_)
                ) =>
        {
            return Some(Builtin::Array);
        }
        TSType::TSUnionType(union) => {
            let mut types = union.types.iter();
            let mut common = annotated(types.next()?, ctx, budget)?;
            for ty in types {
                let next = annotated(ty, ctx, budget)?;
                // A method must be supported by every member of the union.
                match (common, next) {
                    (Builtin::Temporal(lhs), Builtin::Temporal(rhs)) => {
                        common = Builtin::Temporal(lhs & rhs);
                    }
                    _ if common == next => {}
                    _ => return None,
                }
            }
            return Some(common);
        }
        TSType::TSTypeReference(reference) => reference,
        _ => return None,
    };
    if let TSTypeName::QualifiedName(name) = &reference.type_name {
        let TSTypeName::IdentifierReference(id) = &name.left else { return None };
        if id.name == "Temporal" && ctx.is_reference_to_global_variable(id) {
            return temporal(name.right.name.as_str());
        }
        return None;
    }
    let TSTypeName::IdentifierReference(id) = &reference.type_name else { return None };
    if !ctx.is_reference_to_global_variable(id) {
        if reference.type_arguments.is_some() {
            return None;
        }
        let symbol = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
        let AstKind::TSTypeAliasDeclaration(alias) = ctx.symbol_declaration(symbol).kind() else {
            return None;
        };
        if alias.type_parameters.is_some()
            || !ctx.scoping().symbol_redeclarations(symbol).is_empty()
        {
            return None;
        }
        return annotated(&alias.type_annotation, ctx, budget);
    }
    match id.name.as_str() {
        "Array" | "ReadonlyArray" => Some(Builtin::Array),
        "Set" | "ReadonlySet" => Some(Builtin::Set),
        _ => None,
    }
}

fn stable_builtin_kind<'a>(expr: &'a Expression<'a>, ctx: &LintContext<'a>) -> Option<Builtin> {
    resolve(expr, ctx, &mut 64)
}

// A later assignment cannot affect a direct read in an earlier sibling statement.
// Require the declaration, read and every write in the same statement list so
// closures, branches and loops cannot change their execution order.
fn read_before_writes(
    id: &IdentifierReference<'_>,
    symbol: SymbolId,
    ctx: &LintContext<'_>,
) -> bool {
    let nodes = ctx.nodes();
    let declaration = ctx.symbol_declaration(symbol);
    if !matches!(declaration.kind(), AstKind::VariableDeclarator(_)) {
        return false;
    }
    let block = nodes.parent_id(nodes.parent_id(declaration.id()));
    if !matches!(
        nodes.kind(block),
        AstKind::Program(_) | AstKind::FunctionBody(_) | AstKind::BlockStatement(_)
    ) {
        return false;
    }
    let mut ancestors = nodes.ancestors(id.node_id());
    let Some(read) = ancestors.find(|node| {
        !matches!(
            node.kind(),
            AstKind::StaticMemberExpression(_)
                | AstKind::CallExpression(_)
                | AstKind::VariableDeclarator(_)
                | AstKind::ParenthesizedExpression(_)
        )
    }) else {
        return false;
    };
    if !matches!(read.kind(), AstKind::VariableDeclaration(_) | AstKind::ExpressionStatement(_))
        || nodes.parent_id(read.id()) != block
    {
        return false;
    }
    // Bound repeated scans of a frequently used variable.
    if ctx.scoping().get_resolved_reference_ids(symbol).len() > 64 {
        return false;
    }
    ctx.symbol_references(symbol).filter(|r| r.is_write()).all(|reference| {
        let AstKind::AssignmentExpression(write) = nodes.parent_kind(reference.node_id()) else {
            return false;
        };
        let statement = nodes.parent_node(write.node_id());
        matches!(statement.kind(), AstKind::ExpressionStatement(_))
            && nodes.parent_id(statement.id()) == block
            && write.span.start >= read.span().end
    })
}

// Bound the work for conditional expressions with shared or cyclic aliases.
fn resolve<'a>(
    expr: &'a Expression<'a>,
    ctx: &LintContext<'a>,
    budget: &mut usize,
) -> Option<Builtin> {
    *budget = budget.checked_sub(1)?;
    match expr.without_parentheses() {
        Expression::ArrayExpression(_) => Some(Builtin::Array),
        Expression::CallExpression(call) if !call.optional => {
            let callee = call.callee.without_parentheses();
            let id = if let Expression::StaticMemberExpression(m) = callee {
                if m.optional || !matches!(m.property.name.as_str(), "from" | "of") {
                    return None;
                }
                if m.property.name == "from" && m.object.get_identifier_reference().is_none() {
                    return temporal_constructor(&m.object, ctx);
                }
                m.object.get_identifier_reference()?
            } else {
                callee.get_identifier_reference()?
            };
            (id.name == "Array" && ctx.is_reference_to_global_variable(id))
                .then_some(Builtin::Array)
        }
        Expression::NewExpression(new) => {
            let Some(id) = new.callee.get_identifier_reference() else {
                return temporal_constructor(&new.callee, ctx);
            };
            if !ctx.is_reference_to_global_variable(id) {
                return None;
            }
            match id.name.as_str() {
                "Array" => Some(Builtin::Array),
                "Set" => Some(Builtin::Set),
                _ => None,
            }
        }
        Expression::Identifier(id) => {
            let symbol = get_symbol_id_of_variable(id, ctx)?;
            if !ctx.scoping().symbol_redeclarations(symbol).is_empty()
                || (ctx.scoping().symbol_is_mutated(symbol) && !read_before_writes(id, symbol, ctx))
            {
                return None;
            }
            match ctx.symbol_declaration(symbol).kind() {
                AstKind::VariableDeclarator(d)
                    if d.id.is_binding_identifier()
                        && d.span.end <= id.span.start
                        && variable_declaration_kind(d, ctx.nodes()).is_some_and(|kind| {
                            kind.is_const() || kind == VariableDeclarationKind::Let
                        }) =>
                {
                    if let Some(annotation) = &d.type_annotation {
                        return annotated(&annotation.type_annotation, ctx, budget);
                    }
                    resolve(d.init.as_ref()?, ctx, budget)
                }
                AstKind::FormalParameter(p)
                    if p.pattern.is_binding_identifier()
                        && !p.optional
                        && p.initializer.is_none() =>
                {
                    annotated(&p.type_annotation.as_ref()?.type_annotation, ctx, budget)
                }
                _ => None,
            }
        }
        Expression::ConditionalExpression(c) => {
            let yes = resolve(&c.consequent, ctx, budget)?;
            (yes == resolve(&c.alternate, ctx, budget)?).then_some(yes)
        }
        Expression::TSAsExpression(cast)
            if cast.type_annotation.is_const_type_reference()
                || matches!(cast.type_annotation, TSType::TSUnknownKeyword(_)) =>
        {
            resolve(&cast.expression, ctx, budget)
        }
        Expression::TSAsExpression(cast) => annotated(&cast.type_annotation, ctx, budget),
        Expression::TSTypeAssertion(cast)
            if matches!(cast.type_annotation, TSType::TSUnknownKeyword(_)) =>
        {
            resolve(&cast.expression, ctx, budget)
        }
        Expression::TSTypeAssertion(cast) => annotated(&cast.type_annotation, ctx, budget),
        Expression::TSNonNullExpression(e) => resolve(&e.expression, ctx, budget),
        Expression::TSSatisfiesExpression(e) => resolve(&e.expression, ctx, budget),
        _ => None,
    }
}

#[test]
fn test() {
    use crate::tester::Tester;
    let mut pass = vec![
        "function f(a?: number[]) { a?.with(0, 1); }",
        "const items: Custom = []; items.values();",
        "const date: Custom = Temporal.PlainDate.from(input); date.add(argument);",
        "function f(a: Set<number> = custom){ a.has(1); }",
        "unknown.map(fn);",
        "function f(items) { items.map(log); }",
        "const items = []; items.values().map(fn);",
        "Iterator.from(xs).filter(fn);",
        "let items = []; items = custom; items.map(fn);",
        "const [items] = [custom]; items.map(fn);",
        "const items = custom(); items.map(fn);",
        "function f(Array, Set, Temporal){ Array.of(1).map(fn); new Array().slice(); new Set().has(x); Temporal.Instant.from(now).add(d); }",
        "const x = new Map(); x.has(key);",
        "new WeakSet().has(x);",
        "'foo'.slice(0);",
        "new Set().add(x);",
        "new Set().values();",
        "function f(a: number[] | undefined) { a?.includes(x); }",
        "type Array<T> = Thing; function f(a: Array<string>) { a.map(fn); }",
        "const arr = [1]; void arr.map(log);",
        "const arr = []; flag && arr.map(fn);",
        "const arr=[]; flag ? arr.map(fn) : other();",
        "const a = []; const b = (run(),a.map(fn));",
        "const a=[]; for(;a.includes(x);) {}",
        "const x = new Set().has(y);",
        "const arr = []; arr[foo](fn);",
        "const arr = []; let k='map'; k='forEach'; arr[k](fn);",
        "const arr=[]; foo(arr.map(fn));",
        "Temporal.Instant.from(v).with(x);",
        "new Temporal.PlainMonthDay(1,2).add(x);",
        "new Temporal.PlainDate(2000,1,1).round(x);",
        "function f(Temporal) { Temporal.Instant.from(x).round(y) }",
        "const a = new Set(); a.union(b).union(c);",
        "function run(value: Temporal.PlainDate | Temporal.PlainMonthDay) { value.add({days: 1}); }",
        "function run(value: Temporal.PlainDate | Temporal.Instant) { value.with({day: 1}); }",
        "function run(value: Temporal.PlainDate | Custom) { value.subtract({days: 1}); }",
        "function run(value: Temporal.PlainDateTime | Temporal.PlainDate) { value.round(unit); }",
        "type Receiver = {has(value: number): void}; type Alias = Receiver; function run(value: Alias) { type Receiver = Set<number>; value.has(1); }",
        "type A = B; type B = A; declare const v: A; v.map(fn);",
        "type Items<T> = T[]; declare const v: Items<string>; v.map(fn);",
        "type A = number[] | undefined; declare const v: A; v?.map(fn);",
        "const a = []; (a as Custom).map(fn);",
        "(custom as unknown).with(0, 1);",
        "let s = new Set(); const call = () => s.has(1); s = custom; call();",
        "let s = new Set(); mutate(); s.has(1); function mutate() { s = custom; }",
        "let s = new Set(); while (ok) { s.has(1); s = custom; }",
        "let s = new Set(); s = custom; s.has(1); s = new Set();",
        "let s = new Set(); if (condition) s = custom; s.has(1);",
        "let s = new Set(); s.has(1); if (condition) s = custom;",
        "let s = new Set(); s.has(1); ({s} = custom);",
        "let s = new Set(); const read = () => { const alias = s; alias.has(1); }; s = custom; read();",
    ]
    .into_iter().map(String::from).collect::<Vec<_>>();
    let mut fail = vec![
        "Array.of(1).map(fn);",
        "Array.from(source).join(',');",
        "Array().keys();",
        "new Array().entries();",
        "const a = []; const b = a; b?.map?.(fn);",
        "const a=[]; const k='map'; a[k](fn);",
        "const a=[]; a['map'](fn);",
        "const a=[]; const x = (a.slice(), work());",
        "async function f(a: number[]) { await a.filter(fn); }",
        "function f(a: Array<string>) { (a.map(fn) as unknown); }",
        "declare const a: ReadonlyArray<number>; a.includes(1);",
        "function f(a:[string]) { for(a.at(0); ; a.join()) {} }",
        "function f(s: ReadonlySet<string>) {s.has(k)}",
        "const date = Temporal.PlainDate.from(d); date.add(days);",
        "new Temporal.Instant(0n).round('second');",
        "function f(t:Temporal.Duration) { t.subtract(d) }",
        "const a = flag ? [] : Array.of(1); a.toSorted()",
        "let a = []; a.map(fn);",
        "let a = new Set(); a.union(b);",
        "([1] as const).map(fn);",
        "(bar as readonly Foo[]).filter(fn);",
        "(bar as readonly [number, string]).filter(fn);",
        "type Items = string[]; (bar as Items).filter();",
        "function run(value: Temporal.PlainDate | Temporal.PlainDateTime) { value.add({days: 1}); }",
        "function run(value: Temporal.PlainDate | Temporal.Duration) { value.subtract({days: 1}); }",
        "function run(value: Temporal.PlainDate | Temporal.PlainMonthDay) { value.with({day: 1}); }",
        "function run(value: Temporal.PlainDateTime | Temporal.PlainTime) { value.round(unit); }",
        "type DateValue = Temporal.PlainDate | Temporal.PlainDateTime; (value as DateValue).add({days: 1});",
        "(Temporal.PlainDate.from(input) as unknown).add({days: 1});",
        "([] as unknown).with(0, 1);",
        "type Receiver = Temporal.PlainDate; type Alias = Receiver; function run(value: Alias) { type Receiver = Custom; value.add({days: 1}); }",
        "type Receiver = Temporal.PlainDate; type Alias = Receiver; function run() { type Receiver = Alias; const value: Receiver = input; value.add({days: 1}); }",
        "type Keys = Set<string> | ReadonlySet<string>; declare const keys: Keys; keys.has(key);",
        "type Rows = number[] | readonly string[]; declare const rows: Rows; rows.map(fn);",
        "(<unknown>new Set()).has(key);",
        "let set = new Set(); set.union(other); set = custom;",
        "let date = Temporal.PlainDate.from(input); date.add({days: 1}); date = custom;",
        "let set = new Set(); const alias = set; set = custom; alias.union(other);",
        "let date = Temporal.PlainDate.from(input); const alias = date; date = custom; alias.add({days: 1});",
        "function f(){let xs = []; xs.map(fn); xs = custom;}",
    ]
    .into_iter()
    .map(String::from)
    .collect::<Vec<_>>();
    for m in [
        "toString",
        "toLocaleString",
        "reduce",
        "forEach",
        "sort",
        "splice",
        "fill",
        "reverse",
        "pop",
        "push",
        "shift",
        "unshift",
        "copyWithin",
    ] {
        pass.push(format!("[1].{m}(fn);"));
    }
    for m in [
        "at",
        "concat",
        "entries",
        "every",
        "filter",
        "find",
        "findIndex",
        "findLast",
        "findLastIndex",
        "flat",
        "flatMap",
        "includes",
        "indexOf",
        "join",
        "keys",
        "lastIndexOf",
        "map",
        "some",
        "slice",
        "toReversed",
        "toSorted",
        "toSpliced",
        "values",
        "with",
    ] {
        fail.push(format!("[1].{m}(fn);"));
    }
    for m in [
        "has",
        "union",
        "intersection",
        "difference",
        "symmetricDifference",
        "isSubsetOf",
        "isSupersetOf",
        "isDisjointFrom",
    ] {
        fail.push(format!("new Set().{m}(other);"));
    }
    Tester::new(NoUnusedBuiltinMethodReturn::NAME, NoUnusedBuiltinMethodReturn::PLUGIN, pass, fail)
        .change_rule_path_extension("ts")
        .test_and_snapshot();
}
