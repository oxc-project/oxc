use lazy_regex::Regex;
use rustc_hash::FxHashSet;
use schemars::JsonSchema;
use serde::de::Error;

use oxc_ast::{
    AstKind,
    ast::{
        ArrowFunctionExpression, BindingPattern, BlockStatement, CallExpression, Expression,
        ExpressionStatement, FormalParameter, FormalParameters, Function, IdentifierReference,
        IfStatement, Statement,
    },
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
    /// An array of function names that should also be treated as test blocks.
    additional_test_block_functions: Vec<CompactStr>,
}

impl Default for ExpectExpectConfig {
    fn default() -> Self {
        let assert_function_names_jest = default_assert_function_names_jest();
        let assert_function_names_vitest = default_assert_function_names_vitest();
        Self {
            assert_function_matchers_jest: compile_assert_function_matchers(
                &assert_function_names_jest,
            )
            .expect("default Jest assertion patterns should be valid"),
            assert_function_matchers_vitest: compile_assert_function_matchers(
                &assert_function_names_vitest,
            )
            .expect("default Vitest assertion patterns should be valid"),
            assert_function_names_jest,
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
    if let AstKind::CallExpression(call_expr) = node.kind() {
        let Some(possible_jest_node) = PossibleJestNode::from_call_expression(node, call_expr, ctx)
        else {
            return;
        };
        let name = get_node_name(&call_expr.callee);
        let parsed = parse_general_jest_fn_call(call_expr, &possible_jest_node, ctx);
        if parsed
            .as_ref()
            .is_some_and(|parsed| parsed.kind == JestFnKind::General(JestGeneralFnKind::Test))
            || rule.additional_test_block_functions.contains(&name)
        {
            if let Some(member_expr) = call_expr.callee.as_member_expression() {
                let Some(property_name) = member_expr.static_property_name_in(ctx.row_context())
                else {
                    return;
                };
                if property_name == "todo" {
                    return;
                }
                if property_name == "skip" && use_vitest_assertions {
                    return;
                }
            }

            let assert_function_matchers = if use_vitest_assertions {
                &rule.assert_function_matchers_vitest
            } else {
                &rule.assert_function_matchers_jest
            };

            let mut visitor = AssertionVisitor::new(ctx, assert_function_matchers);

            // Visit each argument of the test call
            for argument in &call_expr.arguments {
                if let Some(expr) = argument.as_expression() {
                    if use_vitest_assertions
                        && parsed.as_ref().is_some_and(|parsed| {
                            !parsed.members.iter().any(|member| {
                                member.is_name_equal("each") || member.is_name_equal("for")
                            })
                        })
                    {
                        visitor.bench_fixture =
                            match expr.get_inner_expression_in(ctx.row_context()) {
                                Expression::ArrowFunctionExpression(function) => {
                                    BenchFixture::from_params(&function.params)
                                }
                                Expression::FunctionExpression(function) => {
                                    BenchFixture::from_params(&function.params)
                                }
                                Expression::Identifier(identifier) => {
                                    resolve_declared_function(identifier, ctx)
                                        .and_then(|func| BenchFixture::from_params(func.params()))
                                }
                                _ => None,
                            };
                    }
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
    }
}

#[derive(Clone, Copy)]
enum ResolvedFunction<'a, 'b> {
    Function(&'b Function<'a>),
    Arrow(&'b ArrowFunctionExpression<'a>),
}

impl<'a, 'b> ResolvedFunction<'a, 'b> {
    fn params(self) -> &'b FormalParameters<'a> {
        match self {
            Self::Function(function) => &function.params,
            Self::Arrow(arrow_expr) => &arrow_expr.params,
        }
    }
}

fn resolve_declared_function<'a, 'b>(
    ident: &IdentifierReference<'a>,
    ctx: &'b LintContext<'a>,
) -> Option<ResolvedFunction<'a, 'b>> {
    let node = get_declaration_of_variable(ident, ctx)?;
    match node.kind() {
        AstKind::Function(function) => Some(ResolvedFunction::Function(function)),
        AstKind::VariableDeclarator(declarator)
            if matches!(declarator.id, BindingPattern::BindingIdentifier(_)) =>
        {
            match declarator.init.as_ref().map(Expression::get_inner_expression) {
                Some(Expression::ArrowFunctionExpression(arrow_expr)) => {
                    Some(ResolvedFunction::Arrow(arrow_expr))
                }
                Some(Expression::FunctionExpression(fn_expr)) => {
                    Some(ResolvedFunction::Function(fn_expr))
                }
                _ => None,
            }
        }
        _ => None,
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
        let callee = callee.get_inner_expression_in(ctx.row_context());
        if let Some(member) = callee.as_member_expression()
            && member.static_property_name_in(ctx.row_context()) == Some("compare".into())
        {
            return self.matches(member.object_in(ctx.row_context()), ctx);
        }
        let (identifier, symbol) = match self {
            Self::Direct(symbol) => {
                let Expression::Identifier(identifier) = callee else { return false };
                (identifier, symbol)
            }
            Self::Context(symbol) => {
                let Some(member) = callee.as_member_expression() else { return false };
                if member.static_property_name_in(ctx.row_context()) != Some("bench".into()) {
                    return false;
                }
                let Expression::Identifier(identifier) =
                    member.object_in(ctx.row_context()).get_inner_expression_in(ctx.row_context())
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
    bench_fixture: Option<BenchFixture>,
    visited: FxHashSet<Span>,
    found_assertion: bool,
}

impl<'a, 'b> AssertionVisitor<'a, 'b> {
    fn new(
        ctx: &'b LintContext<'a>,
        assert_function_matchers: &'b [AssertFunctionMatcher],
    ) -> Self {
        Self {
            ctx,
            assert_function_matchers,
            bench_fixture: None,
            visited: FxHashSet::default(),
            found_assertion: false,
        }
    }

    fn check_expression(&mut self, expr: &Expression<'a>) {
        let expr = expr.get_inner_expression();
        // Avoid infinite loops by tracking visited expressions
        if !self.visited.insert(expr.span()) {
            return;
        }

        match expr {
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
                self.check_identifier(ident);
            }
            Expression::AwaitExpression(expr) => {
                self.check_expression(&expr.argument);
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

    fn check_identifier(&mut self, ident: &IdentifierReference<'a>) {
        let Some(func) = resolve_declared_function(ident, self.ctx) else {
            return;
        };
        match func {
            ResolvedFunction::Function(function) => {
                if self.visited.insert(function.span)
                    && let Some(body) = &function.body
                {
                    self.visit_function_body(body);
                }
            }
            ResolvedFunction::Arrow(arrow_expr) => {
                if self.visited.insert(arrow_expr.span) {
                    self.visit_arrow_function_body(&arrow_expr.body);
                }
            }
        }
    }
}

impl<'a> VisitJs<'a> for AssertionVisitor<'a, '_> {
    #[inline]
    fn row_context(&self) -> oxc_allocator::RowContext<'a> {
        self.ctx.row_context()
    }

    fn visit_call_expression(&mut self, call_expr: &CallExpression<'a>) {
        let name = get_node_name(&call_expr.callee);
        if self.assert_function_matchers.iter().any(|matcher| matcher.is_match(&name))
            || self
                .bench_fixture
                .is_some_and(|fixture| fixture.matches(&call_expr.callee, self.ctx))
        {
            self.found_assertion = true;
            return;
        }

        for argument in &call_expr.arguments {
            if let Some(expr) = argument.as_expression() {
                self.check_expression(expr);
                if self.found_assertion {
                    return;
                }
            }
        }

        walk_js::walk_call_expression(self, call_expr);
    }

    fn visit_expression_statement(&mut self, stmt: &ExpressionStatement<'a>) {
        self.check_expression(&stmt.expression);
        if !self.found_assertion {
            walk_js::walk_expression_statement(self, stmt);
        }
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
        if let Statement::BlockStatement(block_stmt) = &if_stmt.consequent {
            self.visit_block_statement(block_stmt);
        }
        if self.found_assertion {
            return;
        }
        if let Some(alternate) = &if_stmt.alternate {
            self.visit_statement(alternate);
        }
    }

    fn visit_function(&mut self, func: &Function<'a>, _flags: ScopeFlags) {
        if func.is_declaration()
            && let Some(body) = &func.body
        {
            self.visit_function_body(body);
        }
    }

    fn visit_formal_parameter(&mut self, _param: &FormalParameter<'a>) {}
}
