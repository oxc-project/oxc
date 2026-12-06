use lazy_regex::Regex;
use rustc_hash::FxHashSet;
use schemars::JsonSchema;
use serde::de::Error;

use oxc_ast::{
    AstKind,
    ast::{
        Argument, BindingPattern, BlockStatement, CallExpression, Expression, ExpressionStatement,
        FormalParameter, FormalParameters, Function, IdentifierReference, IfStatement, Statement,
    },
    match_member_expression,
};
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_diagnostics::OxcDiagnostic;
use oxc_semantic::AstNode;
use oxc_span::{GetSpan, Span};
use oxc_str::CompactStr;
use oxc_syntax::{scope::ScopeFlags, symbol::SymbolId};

use crate::{
    ast_util::get_declaration_of_variable,
    context::LintContext,
    utils::{
        JestFnKind, JestGeneralFnKind, PossibleJestNode, convert_pattern, get_node_name,
        parse_general_jest_fn_call,
    },
};

fn expect_expect_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Test has no assertions")
        .with_help("Add assertion(s) in this Test")
        .with_label(span)
}

pub const SHORT_DESCRIPTION: &str = "Enforce that each test has at least one `expect()` call.";

pub const DOCUMENTATION: &str = r"### What it does

This rule triggers when there is no call made to `expect` in a test, ensure that there is at least one `expect` call made in a test.

### Why is this bad?

People may forget to add assertions.

### Examples

Examples of **incorrect** code for this rule:
```javascript
it('should be a test', () => {
    console.log('no assertion');
});
test('should assert something', () => {});
```
";
#[derive(Debug, Clone, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct ExpectExpectConfig {
    /// A list of function names that should be treated as assertion functions.
    ///
    /// NOTE: The default value is `["expect"]` for Jest and
    /// `["expect", "expectTypeOf", "assert", "assertType"]` for Vitest.
    #[serde(rename = "assertFunctionNames")]
    assert_function_names_jest: Vec<CompactStr>,
    #[serde(skip)]
    #[schemars(skip)]
    assert_function_matchers_jest: Vec<AssertFunctionMatcher>,
    #[serde(skip)]
    #[schemars(skip)]
    assert_function_matchers_vitest: Vec<AssertFunctionMatcher>,
    /// Precomputed: any matcher needs a full dotted callee name (patterns / `Foo.expect`).
    #[serde(skip)]
    #[schemars(skip)]
    need_full_name_jest: bool,
    #[serde(skip)]
    #[schemars(skip)]
    need_full_name_vitest: bool,
    /// An array of function names that should also be treated as test blocks.
    additional_test_block_functions: Vec<CompactStr>,
}

impl Default for ExpectExpectConfig {
    fn default() -> Self {
        let assert_function_names_jest = default_assert_function_names_jest();
        let assert_function_names_vitest = default_assert_function_names_vitest();
        let assert_function_matchers_jest =
            compile_assert_function_matchers(&assert_function_names_jest)
                .expect("default Jest assertion patterns should be valid");
        let assert_function_matchers_vitest =
            compile_assert_function_matchers(&assert_function_names_vitest)
                .expect("default Vitest assertion patterns should be valid");
        let need_full_name_jest = matchers_need_full_name(&assert_function_matchers_jest);
        let need_full_name_vitest = matchers_need_full_name(&assert_function_matchers_vitest);
        Self {
            assert_function_names_jest,
            assert_function_matchers_jest,
            assert_function_matchers_vitest,
            need_full_name_jest,
            need_full_name_vitest,
            additional_test_block_functions: vec![],
        }
    }
}

fn default_assert_function_names_jest() -> Vec<CompactStr> {
    vec!["expect".into()]
}

fn default_assert_function_names_vitest() -> Vec<CompactStr> {
    vec!["expect".into(), "expectTypeOf".into(), "assert".into(), "assertType".into()]
}

#[derive(Debug, Clone)]
enum AssertFunctionMatcher {
    Exact(CompactStr),
    Pattern(Regex),
}

impl AssertFunctionMatcher {
    fn new(name: &CompactStr) -> Result<Self, String> {
        if is_exact_assert_function_name(name) {
            Ok(Self::Exact(name.clone()))
        } else {
            Regex::new(&convert_pattern(name))
                .map(Self::Pattern)
                .map_err(|error| format!("invalid assert function pattern `{name}`: {error}"))
        }
    }

    fn is_match(&self, name: &str) -> bool {
        match self {
            Self::Exact(expected) => is_exact_assert_function_match(name, expected),
            Self::Pattern(pattern) => pattern.is_match(name),
        }
    }

    /// Match a simple identifier (or member-expression root) without allocating.
    fn is_match_ident(&self, ident: &str) -> bool {
        match self {
            Self::Exact(expected) => {
                // Dotted exact names (`Foo.expect`) never match a single ident alone.
                !expected.contains('.') && ident.eq_ignore_ascii_case(expected)
            }
            Self::Pattern(_) => false,
        }
    }
}

fn is_exact_assert_function_name(name: &str) -> bool {
    name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.'))
}

fn is_exact_assert_function_match(name: &str, expected: &str) -> bool {
    if name.len() == expected.len() {
        return name.eq_ignore_ascii_case(expected);
    }

    name.as_bytes().get(expected.len()).is_some_and(|byte| *byte == b'.')
        && name.get(..expected.len()).is_some_and(|prefix| prefix.eq_ignore_ascii_case(expected))
}

fn compile_assert_function_matchers(
    assert_function_names: &[CompactStr],
) -> Result<Vec<AssertFunctionMatcher>, String> {
    assert_function_names.iter().map(AssertFunctionMatcher::new).collect()
}

/// True if any matcher needs `get_node_name` (patterns or dotted exact names like `assert.ok`).
fn matchers_need_full_name(matchers: &[AssertFunctionMatcher]) -> bool {
    matchers.iter().any(|m| match m {
        AssertFunctionMatcher::Exact(name) => name.contains('.'),
        AssertFunctionMatcher::Pattern(_) => true,
    })
}

/// Leftmost identifier in a member/call chain (`foo.bar().baz` → `foo`).
fn leftmost_identifier_name<'a>(expr: &'a Expression<'a>) -> Option<&'a str> {
    let mut current = expr.get_inner_expression();
    loop {
        match current {
            Expression::Identifier(ident) => return Some(ident.name.as_str()),
            Expression::CallExpression(call) => {
                current = call.callee.get_inner_expression();
            }
            Expression::ChainExpression(chain) => {
                let member = chain.expression.as_member_expression()?;
                current = member.object().get_inner_expression();
            }
            expr if matches!(expr, match_member_expression!(Expression)) => {
                current = expr.to_member_expression().object().get_inner_expression();
            }
            _ => return None,
        }
    }
}

/// Check whether a call is an assertion without allocating for the common cases:
/// `expect(...)`, `assert(...)`, `expect.soft(...)`, etc.
fn is_assertion_call(
    call_expr: &CallExpression<'_>,
    matchers: &[AssertFunctionMatcher],
    need_full_name: bool,
) -> bool {
    let callee = call_expr.callee.get_inner_expression();

    // Fast path: root identifier matches an exact non-dotted assertion name.
    // Covers `expect()`, `expect.soft()`, `assert.ok()` for default vitest/jest names.
    if let Some(root) = leftmost_identifier_name(callee)
        && matchers.iter().any(|m| m.is_match_ident(root))
    {
        return true;
    }

    // Patterns / dotted exact names (`Foo.expect`, `expect*`) need the full chain string.
    if need_full_name
        || matches!(callee, match_member_expression!(Expression))
        || matches!(callee, Expression::CallExpression(_) | Expression::ChainExpression(_))
    {
        // Member with non-matching root and only simple exact names: cannot be an assertion.
        if !need_full_name {
            return false;
        }
        let name = get_node_name(&call_expr.callee);
        return matchers.iter().any(|m| m.is_match(&name));
    }

    false
}

impl ExpectExpectConfig {
    pub fn from_configuration(value: &serde_json::Value) -> Result<Self, serde_json::error::Error> {
        let default_assert_function_names_jest = default_assert_function_names_jest();
        let default_assert_function_names_vitest = default_assert_function_names_vitest();
        let config = value.get(0);

        let assert_function_names = config
            .and_then(|config| config.get("assertFunctionNames"))
            .and_then(serde_json::Value::as_array)
            .map(|v| {
                v.iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(CompactStr::from)
                    .collect::<Vec<_>>()
            });

        let assert_function_names_jest =
            assert_function_names.clone().unwrap_or(default_assert_function_names_jest);
        let assert_function_names_vitest =
            assert_function_names.unwrap_or(default_assert_function_names_vitest);

        let assert_function_matchers_jest =
            compile_assert_function_matchers(&assert_function_names_jest)
                .map_err(serde_json::Error::custom)?;
        let assert_function_matchers_vitest =
            compile_assert_function_matchers(&assert_function_names_vitest)
                .map_err(serde_json::Error::custom)?;

        let additional_test_block_functions = config
            .and_then(|config| config.get("additionalTestBlockFunctions"))
            .and_then(serde_json::Value::as_array)
            .map_or_default(|v| {
                v.iter().filter_map(serde_json::Value::as_str).map(CompactStr::from).collect()
            });

        Ok(ExpectExpectConfig {
            need_full_name_jest: matchers_need_full_name(&assert_function_matchers_jest),
            need_full_name_vitest: matchers_need_full_name(&assert_function_matchers_vitest),
            assert_function_names_jest,
            assert_function_matchers_jest,
            assert_function_matchers_vitest,
            additional_test_block_functions,
        })
    }

    pub fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        run(self, node, ctx, ctx.frameworks().is_vitest());
    }

    pub fn run_vitest<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        run(self, node, ctx, true);
    }
}

fn run<'a>(
    rule: &ExpectExpectConfig,
    node: &AstNode<'a>,
    ctx: &LintContext<'a>,
    use_vitest_assertions: bool,
) {
    let AstKind::CallExpression(call_expr) = node.kind() else {
        return;
    };

    // Cheap bail-outs before jest-fn classification when possible.
    if let Some(member_expr) = call_expr.callee.as_member_expression() {
        let Some(property_name) = member_expr.static_property_name() else {
            return;
        };
        // `test.todo` / `it.todo` never need assertions; `test.skip` under Vitest is ignored.
        if property_name == "todo" {
            return;
        }
        if property_name == "skip" && use_vitest_assertions {
            return;
        }
    }

    let Some(possible_jest_node) = PossibleJestNode::from_call_expression(node, call_expr, ctx)
    else {
        return;
    };

    let parsed = parse_general_jest_fn_call(call_expr, &possible_jest_node, ctx);
    let is_test_call = parsed
        .as_ref()
        .is_some_and(|parsed| parsed.kind == JestFnKind::General(JestGeneralFnKind::Test));

    if !is_test_call {
        if rule.additional_test_block_functions.is_empty() {
            return;
        }
        let name = get_node_name(&call_expr.callee);
        if !rule.additional_test_block_functions.contains(&name) {
            return;
        }
    }

    let (assert_function_matchers, need_full_name) = if use_vitest_assertions {
        (&rule.assert_function_matchers_vitest, rule.need_full_name_vitest)
    } else {
        (&rule.assert_function_matchers_jest, rule.need_full_name_jest)
    };

    let mut visitor = AssertionVisitor::new(ctx, assert_function_matchers, need_full_name);

    let can_have_bench_fixture = use_vitest_assertions
        && parsed.as_ref().is_some_and(|parsed| {
            !parsed
                .members
                .iter()
                .any(|member| member.is_name_equal("each") || member.is_name_equal("for"))
        });

    // Visit each argument of the test call (title + callback, etc.)
    for argument in &call_expr.arguments {
        if let Some(expr) = argument.as_expression() {
            if can_have_bench_fixture {
                visitor.bench_fixture = match expr.get_inner_expression() {
                    Expression::ArrowFunctionExpression(function) => {
                        BenchFixture::from_params(&function.params)
                    }
                    Expression::FunctionExpression(function) => {
                        BenchFixture::from_params(&function.params)
                    }
                    Expression::Identifier(identifier) => {
                        get_declaration_of_variable(identifier, ctx).and_then(|node| {
                            if let AstKind::Function(function) = node.kind() {
                                BenchFixture::from_params(&function.params)
                            } else {
                                None
                            }
                        })
                    }
                    _ => None,
                };
            }
            // Test callback passed by name: `it('x', myTest)` — resolve only here, not for
            // every identifier in the test body (that was a major perf cost).
            visitor.check_expression(expr);
            if visitor.found_assertion {
                return;
            }
        }
    }

    if !visitor.found_assertion {
        ctx.diagnostic(expect_expect_diagnostic(call_expr.callee.span()));
    }
}

#[derive(Clone, Copy)]
enum BenchFixture {
    Direct(SymbolId),
    Context(SymbolId),
}

impl BenchFixture {
    fn from_params(params: &FormalParameters<'_>) -> Option<Self> {
        match &params.items.first()?.pattern {
            BindingPattern::BindingIdentifier(identifier) => {
                identifier.symbol_id.get().map(Self::Context)
            }
            BindingPattern::ObjectPattern(pattern) => pattern
                .properties
                .iter()
                .find(|property| property.key.is_specific_static_name("bench"))?
                .value
                .get_binding_identifier()?
                .symbol_id
                .get()
                .map(Self::Direct),
            _ => None,
        }
    }

    fn matches(self, callee: &Expression<'_>, ctx: &LintContext<'_>) -> bool {
        let callee = callee.get_inner_expression();
        if let Some(member) = callee.as_member_expression()
            && member.static_property_name() == Some("compare".into())
        {
            return self.matches(member.object(), ctx);
        }
        let (identifier, symbol) = match self {
            Self::Direct(symbol) => {
                let Expression::Identifier(identifier) = callee else { return false };
                (identifier, symbol)
            }
            Self::Context(symbol) => {
                let Some(member) = callee.as_member_expression() else { return false };
                if member.static_property_name() != Some("bench".into()) {
                    return false;
                }
                let Expression::Identifier(identifier) = member.object().get_inner_expression()
                else {
                    return false;
                };
                (identifier, symbol)
            }
        };
        identifier.reference_id.get().is_some_and(|reference| {
            ctx.scoping().get_reference(reference).symbol_id() == Some(symbol)
        })
    }
}

struct AssertionVisitor<'a, 'b> {
    ctx: &'b LintContext<'a>,
    assert_function_matchers: &'b [AssertFunctionMatcher],
    need_full_name: bool,
    bench_fixture: Option<BenchFixture>,
    /// Only allocated when resolving identifiers to function declarations (cycle guard).
    visited_decls: Option<FxHashSet<Span>>,
    found_assertion: bool,
}

impl<'a, 'b> AssertionVisitor<'a, 'b> {
    fn new(
        ctx: &'b LintContext<'a>,
        assert_function_matchers: &'b [AssertFunctionMatcher],
        need_full_name: bool,
    ) -> Self {
        Self {
            ctx,
            assert_function_matchers,
            need_full_name,
            bench_fixture: None,
            visited_decls: None,
            found_assertion: false,
        }
    }

    fn check_expression(&mut self, expr: &Expression<'a>) {
        match expr.get_inner_expression() {
            Expression::FunctionExpression(fn_expr) => {
                if let Some(body) = &fn_expr.body {
                    self.visit_function_body(body);
                }
            }
            Expression::ArrowFunctionExpression(arrow_expr) => {
                self.visit_arrow_function_body(&arrow_expr.body);
            }
            Expression::CallExpression(call_expr) => {
                self.visit_call_expression(call_expr);
            }
            Expression::Identifier(ident) => {
                // Only used for test args like `it('x', myTest)` and helper callees.
                self.check_function_identifier(ident);
            }
            Expression::AwaitExpression(await_expr) => {
                self.check_expression(&await_expr.argument);
            }
            Expression::ArrayExpression(array_expr) => {
                for element in &array_expr.elements {
                    if let Some(element_expr) = element.as_expression() {
                        self.check_expression(element_expr);
                        if self.found_assertion {
                            return;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Resolve `ident` only when it names a function declaration (helpers / named callbacks).
    fn check_function_identifier(&mut self, ident: &IdentifierReference<'a>) {
        let Some(node) = get_declaration_of_variable(ident, self.ctx) else {
            return;
        };
        let AstKind::Function(function) = node.kind() else {
            return;
        };
        let span = function.span;
        let visited = self.visited_decls.get_or_insert_with(FxHashSet::default);
        if !visited.insert(span) {
            return;
        }
        if let Some(body) = &function.body {
            self.visit_function_body(body);
        }
    }

    fn visit_call_arguments(&mut self, arguments: &[Argument<'a>]) {
        for argument in arguments {
            if let Some(expr) = argument.as_expression() {
                // Prefer specialized entry points for functions/calls; walk other kinds.
                match expr.get_inner_expression() {
                    Expression::FunctionExpression(_)
                    | Expression::ArrowFunctionExpression(_)
                    | Expression::CallExpression(_)
                    | Expression::AwaitExpression(_)
                    | Expression::ArrayExpression(_) => {
                        self.check_expression(expr);
                    }
                    Expression::Identifier(_) => {
                        // Do not resolve random identifiers in call args (e.g. `expect(x)`'s `x`).
                        // Nested assertions are the call itself; values are irrelevant.
                    }
                    other => {
                        self.visit_expression(other);
                    }
                }
                if self.found_assertion {
                    return;
                }
            }
        }
    }

    /// Walk call/function receivers in a callee expression without resolving arbitrary idents.
    /// Handles `(async () => { expect() })().finally(...)` and `fn().then(() => expect())`.
    fn visit_callee_nested_calls(&mut self, expr: &Expression<'a>) {
        let mut current = expr.get_inner_expression();
        loop {
            if self.found_assertion {
                return;
            }
            match current {
                Expression::CallExpression(call) => {
                    self.visit_call_expression(call);
                    return;
                }
                Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_) => {
                    self.check_expression(current);
                    return;
                }
                Expression::AwaitExpression(await_expr) => {
                    current = await_expr.argument.get_inner_expression();
                }
                Expression::ChainExpression(chain) => {
                    let Some(member) = chain.expression.as_member_expression() else {
                        return;
                    };
                    current = member.object().get_inner_expression();
                }
                expr if matches!(expr, match_member_expression!(Expression)) => {
                    current = expr.to_member_expression().object().get_inner_expression();
                }
                _ => return,
            }
        }
    }
}

impl<'a> VisitJs<'a> for AssertionVisitor<'a, '_> {
    fn visit_call_expression(&mut self, call_expr: &CallExpression<'a>) {
        if is_assertion_call(call_expr, self.assert_function_matchers, self.need_full_name)
            || self
                .bench_fixture
                .is_some_and(|fixture| fixture.matches(&call_expr.callee, self.ctx))
        {
            self.found_assertion = true;
            return;
        }

        // Follow `helper()` only when the callee is a bare identifier naming a function.
        // Avoid walking huge member/callee trees and avoid semantic lookup on every ident.
        let callee = call_expr.callee.get_inner_expression();
        if let Expression::Identifier(ident) = callee {
            self.check_function_identifier(ident);
            if self.found_assertion {
                return;
            }
        } else {
            // Chained calls must still see asserts in the receiver, e.g.
            // `(async () => { expect(1) })().finally(...)` — walk nested calls/arrows only,
            // not every identifier along a member path.
            self.visit_callee_nested_calls(callee);
            if self.found_assertion {
                return;
            }
            if self.need_full_name {
                // Custom patterns may assert on dotted callee chains.
                self.visit_expression(callee);
                if self.found_assertion {
                    return;
                }
            }
        }

        // Arguments — nested callbacks and further calls.
        self.visit_call_arguments(&call_expr.arguments);
    }

    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if self.found_assertion {
            return;
        }
        match expr.get_inner_expression() {
            Expression::FunctionExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::CallExpression(_)
            | Expression::AwaitExpression(_)
            | Expression::ArrayExpression(_) => {
                self.check_expression(expr);
            }
            // Do not resolve arbitrary identifiers in the body (semantic lookup × N idents).
            Expression::Identifier(_) => {}
            _ => {
                walk_js::walk_expression(self, expr);
            }
        }
    }

    fn visit_expression_statement(&mut self, stmt: &ExpressionStatement<'a>) {
        self.check_expression(&stmt.expression);
        if self.found_assertion {
            return;
        }
        // `check_expression` already covers functions/calls; walk other expression kinds.
        if !matches!(
            stmt.expression.get_inner_expression(),
            Expression::FunctionExpression(_)
                | Expression::ArrowFunctionExpression(_)
                | Expression::CallExpression(_)
                | Expression::Identifier(_)
                | Expression::AwaitExpression(_)
                | Expression::ArrayExpression(_)
        ) {
            walk_js::walk_expression_statement(self, stmt);
        }
    }

    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        if self.found_assertion {
            return;
        }
        walk_js::walk_statement(self, stmt);
    }

    fn visit_block_statement(&mut self, block: &BlockStatement<'a>) {
        for stmt in &block.body {
            self.visit_statement(stmt);
            if self.found_assertion {
                return;
            }
        }
    }

    fn visit_if_statement(&mut self, if_stmt: &IfStatement<'a>) {
        self.visit_statement(&if_stmt.consequent);
        if self.found_assertion {
            return;
        }
        if let Some(alternate) = &if_stmt.alternate {
            self.visit_statement(alternate);
        }
    }

    fn visit_function(&mut self, func: &Function<'a>, _flags: ScopeFlags) {
        if !self.found_assertion
            && func.is_declaration()
            && let Some(body) = &func.body
        {
            self.visit_function_body(body);
        }
    }

    fn visit_formal_parameter(&mut self, _param: &FormalParameter<'a>) {}
}
