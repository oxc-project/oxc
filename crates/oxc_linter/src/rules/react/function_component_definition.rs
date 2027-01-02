use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oxc_ast::{
    AstKind, FunctionKind,
    ast::{AssignmentTarget, FunctionType, VariableDeclaration, VariableDeclarator},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    ast_util::iter_outer_expressions,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{
        FunctionReturns, arrow_function_returns, function_returns, is_hoc_call,
        is_react_component_name,
    },
};

fn function_component_definition_diagnostic(span: Span, expected: FunctionStyle) -> OxcDiagnostic {
    let article = if expected == FunctionStyle::Arrow { "an" } else { "a" };
    OxcDiagnostic::warn(format!("Function component is not {article} {}", expected.description()))
        .with_label(span)
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct FunctionComponentDefinitionConfig {
    named_components: NamedComponents,
    unnamed_components: UnnamedComponents,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
enum NamedComponents {
    Single(NamedComponentStyle),
    Multiple(Vec<NamedComponentStyle>),
}

impl Default for NamedComponents {
    fn default() -> Self {
        Self::Single(NamedComponentStyle::FunctionDeclaration)
    }
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum NamedComponentStyle {
    #[default]
    FunctionDeclaration,
    ArrowFunction,
    FunctionExpression,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
enum UnnamedComponents {
    Single(UnnamedComponentStyle),
    Multiple(Vec<UnnamedComponentStyle>),
}

impl Default for UnnamedComponents {
    fn default() -> Self {
        Self::Single(UnnamedComponentStyle::FunctionExpression)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum UnnamedComponentStyle {
    ArrowFunction,
    #[default]
    FunctionExpression,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize, JsonSchema)]
pub struct FunctionComponentDefinition(Box<FunctionComponentDefinitionConfig>);

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforces a consistent function form for React function components.
    ///
    /// ### Why is this bad?
    ///
    /// Mixing declarations, function expressions, and arrow functions makes component definitions
    /// less predictable and harder to scan.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```jsx
    /// const Component = () => <div />;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```jsx
    /// function Component() { return <div />; }
    /// ```
    FunctionComponentDefinition,
    react,
    style,
    conditional_suggestion,
    config = FunctionComponentDefinition,
    version = "1.75.0",
    short_description = "Enforce a specific function type for function components.",
);

impl Rule for FunctionComponentDefinition {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let (actual, function) = match node.kind() {
            AstKind::Function(function) => {
                let style = match function.r#type {
                    FunctionType::FunctionDeclaration => FunctionStyle::Declaration,
                    FunctionType::FunctionExpression => FunctionStyle::Expression,
                    _ => return,
                };
                (style, FunctionKind::Function(function))
            }
            AstKind::ArrowFunctionExpression(arrow) => {
                (FunctionStyle::Arrow, FunctionKind::Arrow(arrow))
            }
            _ => return,
        };

        if !is_function_component(node, ctx) {
            return;
        }

        let (allowed, expected) = if is_named(node, ctx) {
            (
                self.0.named_components.allows(actual),
                ComponentStyle::Named(self.0.named_components.preferred()),
            )
        } else {
            (
                self.0.unnamed_components.allows(actual),
                ComponentStyle::Unnamed(self.0.unnamed_components.preferred()),
            )
        };
        if allowed {
            return;
        }

        let diagnostic = function_component_definition_diagnostic(node.span(), expected.style());
        if fix::can_fix(node, function, ctx, expected.style()) {
            ctx.diagnostic_with_suggestion(diagnostic, |fixer| {
                let (span, replacement) = fix::replacement(node, function, ctx, expected);
                fixer.replace(span, replacement)
            });
        } else {
            ctx.diagnostic(diagnostic);
        }
    }
}

fn is_function_component<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) -> bool {
    if matches!(
        component_parent_kind(node, ctx),
        Some(AstKind::ObjectProperty(_) | AstKind::ObjectMethodProperty(_))
    ) {
        return false;
    }

    match node.kind() {
        AstKind::Function(function) if function.r#type == FunctionType::FunctionDeclaration => {
            function.id.as_ref().is_none_or(|id| is_react_component_name(&id.name))
                && function_returns(function, ctx).has_jsx_or_null()
        }
        AstKind::Function(function) => {
            if !is_component_expression_position(node, ctx) {
                return false;
            }
            let returns = function_returns(function, ctx);
            is_component_return(node, ctx, returns)
        }
        AstKind::ArrowFunctionExpression(arrow) => {
            if !is_component_expression_position(node, ctx) {
                return false;
            }
            let returns = arrow_function_returns(arrow, ctx);
            is_component_return(node, ctx, returns)
        }
        _ => false,
    }
}

/// A function expression or arrow function returned from a function (`return`
/// statement) or curried from an expression-bodied arrow function must return
/// JSX to be a component. Returning `null` is not enough in these positions.
/// <https://github.com/jsx-eslint/eslint-plugin-react/blob/v7.37.5/lib/util/Components.js>
fn is_component_return<'a>(
    node: &AstNode<'a>,
    ctx: &LintContext<'a>,
    returns: FunctionReturns,
) -> bool {
    let requires_jsx = match component_parent_kind(node, ctx) {
        Some(AstKind::ReturnStatement(_)) => true,
        Some(AstKind::ArrowFunctionExpression(outer)) => outer.is_expression(),
        _ => false,
    };
    if requires_jsx { returns.has_jsx() } else { returns.has_jsx_or_null() }
}

fn is_component_expression_position<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) -> bool {
    let Some(parent) = component_parent_kind(node, ctx) else {
        return false;
    };
    match parent {
        AstKind::VariableDeclarator(declaration) => {
            declaration.id.get_identifier_name().is_some_and(|name| is_react_component_name(&name))
        }
        AstKind::ExportDefaultDeclaration(_)
        | AstKind::ReturnStatement(_)
        | AstKind::ArrowFunctionExpression(_) => true,
        AstKind::AssignmentExpression(assignment) => match &assignment.left {
            AssignmentTarget::AssignmentTargetIdentifier(id)
                if is_react_component_name(&id.name) =>
            {
                true
            }
            AssignmentTarget::StaticMemberExpression(member) => {
                is_react_component_name(&member.property.name)
                    || member.object.is_specific_id("module") && member.property.name == "exports"
            }
            _ => false,
        },
        AstKind::CallExpression(call) => {
            let is_first_argument = call.arguments.first().is_some_and(|argument| {
                argument.as_expression().is_some_and(|expression| {
                    expression.get_inner_expression().span() == node.span()
                })
            });
            is_first_argument && call.callee_name().is_some_and(|name| is_hoc_call(name, ctx))
        }
        _ => false,
    }
}

fn component_parent_kind<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) -> Option<AstKind<'a>> {
    let mut parents = iter_outer_expressions(ctx.nodes(), node.id());
    let mut inner_span = node.span();
    loop {
        let parent = parents.next()?;
        if let AstKind::SequenceExpression(sequence) = parent {
            let is_last = sequence
                .expressions
                .last()
                .is_some_and(|expression| expression.get_inner_expression().span() == inner_span);
            if !is_last {
                return None;
            }
            inner_span = sequence.span;
        } else {
            return Some(parent);
        }
    }
}

fn component_variable<'a>(
    node: &AstNode<'a>,
    ctx: &LintContext<'a>,
) -> Option<(&'a VariableDeclarator<'a>, &'a VariableDeclaration<'a>)> {
    let AstKind::VariableDeclarator(declarator) = component_parent_kind(node, ctx)? else {
        return None;
    };
    let declaration = ctx.nodes().parent_kind(declarator.node_id()).as_variable_declaration()?;
    Some((declarator, declaration))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FunctionStyle {
    Declaration,
    Expression,
    Arrow,
}

#[derive(Clone, Copy)]
enum ComponentStyle {
    Named(NamedComponentStyle),
    Unnamed(UnnamedComponentStyle),
}

impl ComponentStyle {
    fn style(self) -> FunctionStyle {
        match self {
            Self::Named(style) => style.style(),
            Self::Unnamed(style) => style.style(),
        }
    }
}

impl FunctionStyle {
    fn description(self) -> &'static str {
        match self {
            Self::Declaration => "function declaration",
            Self::Expression => "function expression",
            Self::Arrow => "arrow function",
        }
    }
}

impl NamedComponents {
    fn preferred(&self) -> NamedComponentStyle {
        match self {
            Self::Single(style) => *style,
            Self::Multiple(styles) => styles.first().copied().unwrap_or_default(),
        }
    }

    fn allows(&self, style: FunctionStyle) -> bool {
        match self {
            Self::Single(item) => item.style() == style,
            Self::Multiple(styles) => styles.iter().any(|item| item.style() == style),
        }
    }
}

impl NamedComponentStyle {
    fn style(self) -> FunctionStyle {
        match self {
            Self::FunctionDeclaration => FunctionStyle::Declaration,
            Self::FunctionExpression => FunctionStyle::Expression,
            Self::ArrowFunction => FunctionStyle::Arrow,
        }
    }
}

impl UnnamedComponents {
    fn preferred(&self) -> UnnamedComponentStyle {
        match self {
            Self::Single(style) => *style,
            Self::Multiple(styles) => styles.first().copied().unwrap_or_default(),
        }
    }

    fn allows(&self, style: FunctionStyle) -> bool {
        match self {
            Self::Single(item) => item.style() == style,
            Self::Multiple(styles) => styles.iter().any(|item| item.style() == style),
        }
    }
}

impl UnnamedComponentStyle {
    fn style(self) -> FunctionStyle {
        match self {
            Self::FunctionExpression => FunctionStyle::Expression,
            Self::ArrowFunction => FunctionStyle::Arrow,
        }
    }
}

fn is_named<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) -> bool {
    matches!(node.kind(), AstKind::Function(function) if function.r#type == FunctionType::FunctionDeclaration)
        || component_variable(node, ctx).is_some()
}

mod fix {
    use oxc_ast::{
        AstKind, FunctionKind,
        ast::{
            ArrowFunctionExpression, FormalParameters, Function, FunctionType,
            TSTypeParameterDeclaration, VariableDeclaration, VariableDeclarator,
        },
    };
    use oxc_span::{GetSpan, Span};

    use super::{
        ComponentStyle, FunctionStyle, NamedComponentStyle, UnnamedComponentStyle,
        component_variable,
    };
    use crate::{AstNode, context::LintContext};

    pub(super) fn can_fix<'a>(
        node: &AstNode<'a>,
        function: FunctionKind<'a, '_>,
        ctx: &LintContext<'a>,
        expected: FunctionStyle,
    ) -> bool {
        if has_unsafe_outer_expression(node, ctx) {
            return false;
        }

        let variable = component_variable(node, ctx);
        if variable.is_some_and(|(_, declaration)| declaration.declarations.len() > 1) {
            return false;
        }
        let declaration = variable.map(|(declarator, _)| declarator);

        match function {
            FunctionKind::Function(function) => {
                if function.r#type == FunctionType::FunctionDeclaration
                    && matches!(
                        ctx.nodes().parent_kind(node.id()),
                        AstKind::ExportDefaultDeclaration(_)
                    )
                {
                    return false;
                }
                if function.r#type == FunctionType::FunctionExpression && function.id.is_some() {
                    return false;
                }
                if expected == FunctionStyle::Declaration
                    && declaration.is_some_and(|declaration| declaration.type_annotation.is_some())
                {
                    return false;
                }
                if expected == FunctionStyle::Arrow
                    && (function.this_param.is_some()
                        || function.generator
                        || has_one_unconstrained_type_parameter(
                            function.type_parameters.as_deref(),
                        ))
                {
                    return false;
                }
            }
            FunctionKind::Arrow(arrow) => {
                if expected == FunctionStyle::Declaration
                    && declaration.is_some_and(|declaration| declaration.type_annotation.is_some())
                {
                    return false;
                }
                if expected == FunctionStyle::Arrow
                    && has_one_unconstrained_type_parameter(arrow.type_parameters.as_deref())
                {
                    return false;
                }
            }
        }
        true
    }

    fn has_unsafe_outer_expression(node: &AstNode<'_>, ctx: &LintContext<'_>) -> bool {
        for parent in ctx.nodes().ancestor_kinds(node.id()) {
            match parent {
                AstKind::ParenthesizedExpression(_) => {}
                AstKind::SequenceExpression(_)
                | AstKind::TSAsExpression(_)
                | AstKind::TSSatisfiesExpression(_)
                | AstKind::TSInstantiationExpression(_)
                | AstKind::TSNonNullExpression(_)
                | AstKind::TSTypeAssertion(_) => return true,
                _ => return false,
            }
        }
        false
    }

    fn has_one_unconstrained_type_parameter(
        parameters: Option<&TSTypeParameterDeclaration<'_>>,
    ) -> bool {
        parameters.is_some_and(|parameters| {
            parameters.params.len() == 1 && parameters.params[0].constraint.is_none()
        })
    }

    pub(super) fn replacement<'a>(
        node: &AstNode<'a>,
        function: FunctionKind<'a, '_>,
        ctx: &LintContext<'a>,
        expected: ComponentStyle,
    ) -> (Span, String) {
        let parts = FunctionParts::new(node, function, ctx);
        let body = if parts.expression_body {
            format!("{{\n return {}\n}}", parts.body)
        } else {
            parts.body.clone()
        };
        let function = match expected {
            ComponentStyle::Named(NamedComponentStyle::FunctionDeclaration) => format!(
                "{}function{} {}{}{}{} {}",
                parts.async_prefix,
                parts.generator_marker,
                parts.name,
                parts.type_parameters,
                parts.params,
                parts.return_type,
                body
            ),
            ComponentStyle::Named(NamedComponentStyle::FunctionExpression) => format!(
                "{} {}{} = {}function{}{}{}{} {}",
                parts.variable_kind,
                parts.name,
                parts.type_annotation,
                parts.async_prefix,
                parts.generator_marker,
                parts.type_parameters,
                parts.params,
                parts.return_type,
                body
            ),
            ComponentStyle::Named(NamedComponentStyle::ArrowFunction) => format!(
                "{} {}{} = {}{}{}{} => {}",
                parts.variable_kind,
                parts.name,
                parts.type_annotation,
                parts.async_prefix,
                parts.type_parameters,
                parts.params,
                parts.return_type,
                body
            ),
            ComponentStyle::Unnamed(UnnamedComponentStyle::FunctionExpression) => format!(
                "{}function{}{}{}{} {}",
                parts.async_prefix,
                parts.generator_marker,
                parts.type_parameters,
                parts.params,
                parts.return_type,
                body
            ),
            ComponentStyle::Unnamed(UnnamedComponentStyle::ArrowFunction) => format!(
                "{}{}{}{} => {}",
                parts.async_prefix, parts.type_parameters, parts.params, parts.return_type, body
            ),
        };
        (parts.replace_span, function)
    }

    struct FunctionParts<'a> {
        replace_span: Span,
        name: String,
        variable_kind: &'static str,
        type_annotation: &'a str,
        async_prefix: &'static str,
        generator_marker: &'static str,
        type_parameters: String,
        params: String,
        return_type: String,
        body: String,
        expression_body: bool,
    }

    impl<'a> FunctionParts<'a> {
        fn new(node: &AstNode<'a>, function: FunctionKind<'a, '_>, ctx: &LintContext<'a>) -> Self {
            match function {
                FunctionKind::Function(function) => Self::from_function(function, node, ctx),
                FunctionKind::Arrow(arrow) => Self::from_arrow(arrow, node, ctx),
            }
        }

        fn from_function(
            function: &Function<'a>,
            node: &AstNode<'a>,
            ctx: &LintContext<'a>,
        ) -> Self {
            let variable = component_variable(node, ctx);
            let declaration = variable.map(|(declarator, _)| declarator);
            let (replace_span, variable_kind) =
                variable_context(node, variable.map(|(_, declaration)| declaration));
            Self {
                replace_span,
                name: function.id.as_ref().map_or_else(
                    || variable_name(declaration),
                    |identifier| identifier.name.to_string(),
                ),
                variable_kind,
                type_annotation: type_annotation(declaration, ctx),
                async_prefix: if function.r#async { "async " } else { "" },
                generator_marker: if function.generator { "*" } else { "" },
                type_parameters: function
                    .type_parameters
                    .as_ref()
                    .map_or_else(String::new, |item| ctx.source_range(item.span).to_string()),
                // Function parameter spans always include their parentheses.
                params: ctx.source_range(function.params.span).to_string(),
                return_type: function
                    .return_type
                    .as_ref()
                    .map_or_else(String::new, |item| ctx.source_range(item.span).to_string()),
                body: function
                    .body
                    .as_ref()
                    .map_or_else(String::new, |body| ctx.source_range(body.span).to_string()),
                expression_body: false,
            }
        }

        fn from_arrow(
            arrow: &ArrowFunctionExpression<'a>,
            node: &AstNode<'a>,
            ctx: &LintContext<'a>,
        ) -> Self {
            let variable = component_variable(node, ctx);
            let declaration = variable.map(|(declarator, _)| declarator);
            let (replace_span, variable_kind) =
                variable_context(node, variable.map(|(_, declaration)| declaration));
            Self {
                replace_span,
                name: variable_name(declaration),
                variable_kind,
                type_annotation: type_annotation(declaration, ctx),
                async_prefix: if arrow.r#async { "async " } else { "" },
                generator_marker: "",
                type_parameters: arrow
                    .type_parameters
                    .as_ref()
                    .map_or_else(String::new, |item| ctx.source_range(item.span).to_string()),
                params: parenthesized_arrow_params(&arrow.params, ctx),
                return_type: arrow
                    .return_type
                    .as_ref()
                    .map_or_else(String::new, |item| ctx.source_range(item.span).to_string()),
                body: ctx.source_range(arrow.body.span()).to_string(),
                expression_body: arrow.is_expression(),
            }
        }
    }

    fn variable_context<'a>(
        node: &AstNode<'a>,
        declaration: Option<&VariableDeclaration<'a>>,
    ) -> (Span, &'static str) {
        let Some(declaration) = declaration else {
            return (node.span(), "const");
        };
        (declaration.span, declaration.kind.as_str())
    }

    fn variable_name(declaration: Option<&VariableDeclarator<'_>>) -> String {
        declaration
            .and_then(|declaration| declaration.id.get_identifier_name())
            .map_or_else(String::new, |name| name.to_string())
    }

    fn type_annotation<'a>(
        declaration: Option<&VariableDeclarator<'_>>,
        ctx: &LintContext<'a>,
    ) -> &'a str {
        declaration
            .and_then(|declaration| declaration.type_annotation.as_ref())
            .map_or("", |annotation| ctx.source_range(annotation.span))
    }

    fn parenthesized_arrow_params(params: &FormalParameters<'_>, ctx: &LintContext<'_>) -> String {
        let source = ctx.source_range(params.span);
        // Simple arrow parameter spans omit parentheses; parenthesized arrow spans include them.
        if source.starts_with('(') { source.to_string() } else { format!("({source})") }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            "
                    class Hello extends React.Component {
                      render() { return <div>Hello {this.props.name}</div> }
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    class Hello extends React.Component {
                      render() { return <div>Hello {this.props.name}</div> }
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    class Hello extends React.Component {
                      render() { return <div>Hello {this.props.name}</div> }
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "var Hello = (props) => { return <div/> }",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "const Hello = (props) => { return <div/> }",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "function Hello(props) { return <div/> }",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "var Hello = function(props) { return <div/> }",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "const Hello = function(props) { return <div/> }",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "function Hello() { return function() { return <div/> } }",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "function Hello() { return () => { return <div/> }}",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "var Foo = React.memo(function Foo() { return <p/> })",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "const Foo = React.memo(function Foo() { return <p/> })",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    const selectAvatarByUserId = (state, id) => {
                      const user = selectUserById(state, id)
                      return null
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    function ensureValidSourceType(sourceType: string) {
                      switch (sourceType) {
                        case 'ALBUM':
                        case 'PLAYLIST':
                          return sourceType;
                        default:
                          return null;
                      }
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "function Hello(props: Test) { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "var Hello = function(props: Test) { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "var Hello = (props: Test) => { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "var Hello: React.FC<Test> = function(props) { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "var Hello: React.FC<Test> = (props) => { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "function Hello<Test>(props: Props<Test>) { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "function Hello<Test extends {}>(props: Props<Test>) { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "var Hello = function<Test>(props: Props<Test>) { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "var Hello = function<Test extends {}>(props: Props<Test>) { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "var Hello = <Test extends {}>(props: Props<Test>) => { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "function wrapper() { return function<Test>(props: Props<Test>) { return <p/> } } ",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "function wrapper() { return function<Test extends {}>(props: Props<Test>) { return <p/> } } ",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "function wrapper() { return<Test extends {}>(props: Props<Test>) => { return <p/> } } ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "var Hello = function(props): ReactNode { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "var Hello = (props): ReactNode => { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "function wrapper() { return function(props): ReactNode { return <p/> } }",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "function wrapper() { return (props): ReactNode => { return <p/> } }",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "function Hello(props): ReactNode { return <p/> }",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    const obj = {
                      serialize: (el) => {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    const obj = {
                      serialize: (el) => {
                        return <p/>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    const obj = {
                      serialize: (el) => {
                        return <p/>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    const obj = {
                      serialize: function (el) {
                        return <p/>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    const obj = {
                      serialize: function (el) {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    const obj = {
                      serialize: function (el) {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    const obj = {
                      serialize(el) {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    const obj = {
                      serialize(el) {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    const obj = {
                      serialize(el) {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    const obj = {
                      serialize(el) {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "
                    const obj = {
                      serialize(el) {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "
                    const obj = {
                      serialize: (el) => {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "
                    const obj = {
                      serialize: (el) => {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "
                    const obj = {
                      serialize: function (el) {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "
                    const obj = {
                      serialize: function (el) {
                        return <p/>
                      }
                    };
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "function Hello(props) { return <div/> }",
            Some(
                serde_json::json!([{ "namedComponents": ["function-declaration", "function-expression"] }]),
            ),
        ),
        (
            "var Hello = function(props) { return <div/> }",
            Some(
                serde_json::json!([{ "namedComponents": ["function-declaration", "function-expression"] }]),
            ),
        ),
        (
            "var Foo = React.memo(function Foo() { return <p/> })",
            Some(
                serde_json::json!([{ "namedComponents": ["function-declaration", "function-expression"] }]),
            ),
        ),
        (
            "function Hello(props: Test) { return <p/> }",
            Some(
                serde_json::json!([{ "namedComponents": ["function-declaration", "function-expression"] }]),
            ),
        ),
        (
            "var Hello = function(props: Test) { return <p/> }",
            Some(
                serde_json::json!([{ "namedComponents": ["function-expression", "function-expression"] }]),
            ),
        ),
        (
            "var Hello = (props: Test) => { return <p/> }",
            Some(
                serde_json::json!([{ "namedComponents": ["arrow-function", "function-expression"] }]),
            ),
        ),
        (
            "
                    function wrap(Component) {
                      return function(props) {
                        return <div><Component {...props}/></div>;
                      };
                    }
                  ",
            Some(
                serde_json::json!([{ "unnamedComponents": ["arrow-function", "function-expression"] }]),
            ),
        ),
        (
            "
                    function wrap(Component) {
                      return (props) => {
                        return <div><Component {...props}/></div>;
                      };
                    }
                  ",
            Some(
                serde_json::json!([{ "unnamedComponents": ["arrow-function", "function-expression"] }]),
            ),
        ),
        (
            "
                    export default (key, subTree = {}) => {
                      return (state) => {
                        const dataInStore = getFromDataModel(key)(state);
                        const fullPaths = dataInStore.map((item, index) => {
                          return [key, index];
                        });
            
                        return {
                          key,
                          paths: fullPaths.map((p) => [p[1]]),
                          fullPaths,
                          subTree: Object.keys(subTree).length ? subTree : null,
                        }
                      };
                    }
                  ",
            None,
        ),
        (
            "
                    function mapStateToProps() {
                      const internItems = makeInternArray();
                      const internClassList = makeInternArray();
            
                      return (state, props) => {
                        const { store, bucket, singleCharacter } = props;
            
                        return {
                          store: null,
                          destinyVersion: store.destinyVersion,
                          storeId: store.id,
                        }
                      }
                    }
                  ",
            None,
        ),
        ("items.map(item => <div>{item}</div>);", None),
        ("const renderItem = item => <div>{item}</div>;", None),
        (
            "class Hello extends React.Component { render() { return <div/>; } }",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "function Helper() { const element = <div/>; consume(element); }",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        // Curried and returned functions that can return `null` are not
        // components; `null` only counts as a component return in other
        // positions. eslint-plugin-react v7.37.5 behaves the same.
        // <https://github.com/oxc-project/oxc/issues/31892>
        (
            "
                    export const curried = (x: number) => (y: number) => {
                      if (x > y) {
                        return x;
                      }
                      return null;
                    };
                  ",
            None,
        ),
        (
            "function make() { return () => null; }",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        ("const any = () => { return (props) => null; };", None),
        ("var Foo = () => () => null;", None),
        (
            "var Foo = function() { return function() { return null; }; };",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
    ];

    let fail = vec![
        (
            "
                    function Hello(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    var Hello = function(props) {
                      return <div/>;
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    var Hello = (props) => {
                      return <div/>;
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    var Hello = function(props) {
                      return <div/>;
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    var Hello = (props) => {
                      return <div/>;
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    let Hello = (props) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    let Hello;
                    Hello = (props) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    let Hello = (props) => {
                      return <div/>;
                    }
                    Hello = function(props) {
                      return <span/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    function Hello(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return function(props) {
                        return <div><Component {...props}/></div>;
                      };
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return (props) => {
                        return <div><Component {...props}/></div>;
                      };
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello = (props: Test) => {
                      return <div/>;
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    var Hello = function(props: Test) {
                      return <div/>;
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    function Hello(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    var Hello = function(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    function Hello(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    function Hello(props: Test) {
                      return React.createElement('div');
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    import * as React from 'react';
                    function Hello(props: Test) {
                      return React.createElement('div');
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    export function Hello(props: Test) {
                      return React.createElement('div');
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    function Hello(props) {
                      return React.createElement('div');
                    }
                    export default Hello;
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello = (props: Test) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello: React.FC<Test> = (props) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello: React.FC<Test> = function(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    var Hello: React.FC<Test> = function(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    var Hello: React.FC<Test> = (props) => {
                      return <div/>;
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    function Hello<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    function Hello<Test>(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    function Hello<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello = function<Test extends {}>(props: Test) {
                      return <div/>;
                    };
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    var Hello = <Test extends {}>(props: Test) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello = function<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    var Hello = function<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return function<Test extends {}>(props) {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return function<Test>(props) {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return <Test extends {}>(props) => {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return function(props): ReactNode {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return (props): ReactNode => {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "
                    export function Hello(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    export var Hello = function(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    export var Hello = (props) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    export default function Hello(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    module.exports = function Hello(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "
                    function Hello(props) {
                      return <div/>;
                    }
                  ",
            Some(
                serde_json::json!([{ "namedComponents": ["arrow-function", "function-expression"] }]),
            ),
        ),
        (
            "
                    var Hello = (props) => {
                      return <div/>;
                    };
                  ",
            Some(
                serde_json::json!([{ "namedComponents": ["function-declaration", "function-expression"] }]),
            ),
        ),
        (
            "
                    var Hello = (props) => {
                      return <div/>;
                    };
                  ",
            Some(
                serde_json::json!([{ "namedComponents": ["function-expression", "function-declaration"] }]),
            ),
        ),
        (
            "
                    const genX = (symbol) => `the symbol is ${symbol}`;
            
                    const IndexPage = () => {
                      return (
                        <div>
                          Hello World.{genX('$')}
                        </div>
                      )
                    }
            
                    export default IndexPage;
                  ",
            Some(serde_json::json!([{ "namedComponents": ["function-declaration"] }])),
        ),
        (
            "function* Hello(props) { return <div/>; }",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "function Hello(this: Context, props: Props) { return <div/>; }",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "const Hello = () => <div/>, keep = sideEffect();",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "const Component = (() => <div/>) as React.FC;",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "const Component = (sideEffect(), () => <div/>);",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "const Component = (sideEffect(), (otherEffect(), () => <div/>));",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
    ];

    let fix = vec![
        (
            "
                    function Hello(props) {
                      return <div/>;
                    }
                  ",
            "
                    const Hello = (props) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    var Hello = function(props) {
                      return <div/>;
                    };
                  ",
            "
                    var Hello = (props) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    var Hello = (props) => {
                      return <div/>;
                    };
                  ",
            "
                    function Hello(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    var Hello = function(props) {
                      return <div/>;
                    };
                  ",
            "
                    function Hello(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    var Hello = (props) => {
                      return <div/>;
                    };
                  ",
            "
                    var Hello = function(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    let Hello = (props) => {
                      return <div/>;
                    }
                  ",
            "
                    let Hello = function(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    let Hello;
                    Hello = (props) => {
                      return <div/>;
                    }
                  ",
            "
                    let Hello;
                    Hello = function(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    let Hello = (props) => {
                      return <div/>;
                    }
                    Hello = function(props) {
                      return <span/>;
                    }
                  ",
            "
                    let Hello = function(props) {
                      return <div/>;
                    }
                    Hello = function(props) {
                      return <span/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    function Hello(props) {
                      return <div/>;
                    }
                  ",
            "
                    const Hello = function(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return function(props) {
                        return <div><Component {...props}/></div>;
                      };
                    }
                  ",
            "
                    function wrap(Component) {
                      return (props) => {
                        return <div><Component {...props}/></div>;
                      };
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return (props) => {
                        return <div><Component {...props}/></div>;
                      };
                    }
                  ",
            "
                    function wrap(Component) {
                      return function(props) {
                        return <div><Component {...props}/></div>;
                      };
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello = (props: Test) => {
                      return <div/>;
                    };
                  ",
            "
                    function Hello(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    var Hello = function(props: Test) {
                      return <div/>;
                    };
                  ",
            "
                    function Hello(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    function Hello(props: Test) {
                      return <div/>;
                    }
                  ",
            "
                    const Hello = (props: Test) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    var Hello = function(props: Test) {
                      return <div/>;
                    }
                  ",
            "
                    var Hello = (props: Test) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    function Hello(props: Test) {
                      return <div/>;
                    }
                  ",
            "
                    const Hello = function(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    function Hello(props: Test) {
                      return React.createElement('div');
                    }
                  ",
            "
                    const Hello = function(props: Test) {
                      return React.createElement('div');
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    import * as React from 'react';
                    function Hello(props: Test) {
                      return React.createElement('div');
                    }
                  ",
            "
                    import * as React from 'react';
                    const Hello = function(props: Test) {
                      return React.createElement('div');
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    export function Hello(props: Test) {
                      return React.createElement('div');
                    }
                  ",
            "
                    export const Hello = function(props: Test) {
                      return React.createElement('div');
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    function Hello(props) {
                      return React.createElement('div');
                    }
                    export default Hello;
                  ",
            "
                    const Hello = function(props) {
                      return React.createElement('div');
                    }
                    export default Hello;
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello = (props: Test) => {
                      return <div/>;
                    }
                  ",
            "
                    var Hello = function(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello: React.FC<Test> = (props) => {
                      return <div/>;
                    }
                  ",
            "
                    var Hello: React.FC<Test> = function(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello: React.FC<Test> = function(props) {
                      return <div/>;
                    }
                  ",
            "
                    var Hello: React.FC<Test> = (props) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    function Hello<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            "
                    const Hello = <Test extends {}>(props: Test) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    function Hello<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            "
                    const Hello = function<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello = function<Test extends {}>(props: Test) {
                      return <div/>;
                    };
                  ",
            "
                    function Hello<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    var Hello = <Test extends {}>(props: Test) => {
                      return <div/>;
                    }
                  ",
            "
                    var Hello = function<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "
                    var Hello = function<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            "
                    var Hello = <Test extends {}>(props: Test) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    var Hello = function<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            "
                    function Hello<Test extends {}>(props: Test) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return function<Test extends {}>(props) {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            "
                    function wrap(Component) {
                      return <Test extends {}>(props) => {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return <Test extends {}>(props) => {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            "
                    function wrap(Component) {
                      return function<Test extends {}>(props) {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return function(props): ReactNode {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            "
                    function wrap(Component) {
                      return (props): ReactNode => {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "arrow-function" }])),
        ),
        (
            "
                    function wrap(Component) {
                      return (props): ReactNode => {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            "
                    function wrap(Component) {
                      return function(props): ReactNode {
                        return <div><Component {...props}/></div>
                      }
                    }
                  ",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
        (
            "
                    export function Hello(props) {
                      return <div/>;
                    }
                  ",
            "
                    export const Hello = (props) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    export var Hello = function(props) {
                      return <div/>;
                    }
                  ",
            "
                    export var Hello = (props) => {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "
                    export var Hello = (props) => {
                      return <div/>;
                    }
                  ",
            "
                    export function Hello(props) {
                      return <div/>;
                    }
                  ",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "
                    function Hello(props) {
                      return <div/>;
                    }
                  ",
            "
                    const Hello = (props) => {
                      return <div/>;
                    }
                  ",
            Some(
                serde_json::json!([{ "namedComponents": ["arrow-function", "function-expression"] }]),
            ),
        ),
        (
            "
                    var Hello = (props) => {
                      return <div/>;
                    };
                  ",
            "
                    function Hello(props) {
                      return <div/>;
                    }
                  ",
            Some(
                serde_json::json!([{ "namedComponents": ["function-declaration", "function-expression"] }]),
            ),
        ),
        (
            "
                    var Hello = (props) => {
                      return <div/>;
                    };
                  ",
            "
                    var Hello = function(props) {
                      return <div/>;
                    }
                  ",
            Some(
                serde_json::json!([{ "namedComponents": ["function-expression", "function-declaration"] }]),
            ),
        ),
        (
            "
                    const genX = (symbol) => `the symbol is ${symbol}`;
            
                    const IndexPage = () => {
                      return (
                        <div>
                          Hello World.{genX('$')}
                        </div>
                      )
                    }
            
                    export default IndexPage;
                  ",
            "
                    const genX = (symbol) => `the symbol is ${symbol}`;
            
                    function IndexPage() {
                      return (
                        <div>
                          Hello World.{genX('$')}
                        </div>
                      )
                    }
            
                    export default IndexPage;
                  ",
            Some(serde_json::json!([{ "namedComponents": ["function-declaration"] }])),
        ),
        (
            "async function Hello(props) { await load(); return <div/>; }",
            "const Hello = async (props) => { await load(); return <div/>; }",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "const Hello = async (props) => { await load(); return <div/>; }",
            "async function Hello(props) { await load(); return <div/>; }",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "async function* Hello(props) { yield await load(); return <div/>; }",
            "const Hello = async function*(props) { yield await load(); return <div/>; }",
            Some(serde_json::json!([{ "namedComponents": "function-expression" }])),
        ),
        (
            "const Hello = props => <div/>;",
            "function Hello(props) {\n return <div/>\n}",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "function NullComponent() { return null; }",
            "const NullComponent = () => { return null; }",
            Some(serde_json::json!([{ "namedComponents": "arrow-function" }])),
        ),
        (
            "const Component = () => { const view = <div/>; return view; };",
            "function Component() { const view = <div/>; return view; }",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "const Component = (() => <div/>);",
            "function Component() {\n return <div/>\n}",
            Some(serde_json::json!([{ "namedComponents": "function-declaration" }])),
        ),
        (
            "export default () => null;",
            "export default function() {\n return null\n};",
            Some(serde_json::json!([{ "unnamedComponents": "function-expression" }])),
        ),
    ];

    Tester::new(FunctionComponentDefinition::NAME, FunctionComponentDefinition::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
