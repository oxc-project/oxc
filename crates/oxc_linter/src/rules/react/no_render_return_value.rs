use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    AstNode,
    context::{ContextHost, LintContext},
    rule::Rule,
};

fn no_render_return_value_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Do not depend on the return value from `ReactDOM.render`.")
        .with_help("Using the return value is a legacy feature.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoRenderReturnValue;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule will warn you if you try to use the `ReactDOM.render()` return value.
    ///
    /// ### Why is this bad?
    ///
    /// Using the return value from `ReactDOM.render()` is a legacy
    /// feature and should not be used.
    ///
    /// Note that `ReactDOM.render`
    /// [has been removed entirely in React 19](https://react.dev/blog/2024/04/25/react-19-upgrade-guide#removed-reactdom-render)
    /// and so should generally not be used.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```jsx
    /// var inst = ReactDOM.render(<App />, document.body);
    /// function render() {
    ///   return ReactDOM.render(<App />, document.body);
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```jsx
    /// ReactDOM.render(<App />, document.body);
    /// ```
    NoRenderReturnValue,
    react,
    correctness,
    recommended,
    version = "0.0.15",
    short_description =
        "This rule will warn you if you try to use the `ReactDOM.render()` return value.",
);

impl Rule for NoRenderReturnValue {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call_expr) = node.kind() else {
            return;
        };
        let Some(member_expr) = call_expr.callee.as_member_expression() else {
            return;
        };
        let Expression::Identifier(ident) = member_expr.object_in(ctx.row_context()) else {
            return;
        };
        if ctx.row_context().read(ident).name == "ReactDOM"
            && let Some((property_span, property_name)) =
                member_expr.static_property_info_in(ctx.row_context())
            && property_name == "render"
        {
            let parent_node = ctx.nodes().parent_node(node.id());
            if matches!(
                parent_node.kind(),
                AstKind::VariableDeclarator(_)
                    | AstKind::ObjectProperty(_)
                    | AstKind::ObjectMethodProperty(_)
                    | AstKind::ReturnStatement(_)
                    | AstKind::AssignmentExpression(_)
                    | AstKind::ArrowFunctionExpression(_)
            ) {
                ctx.diagnostic(no_render_return_value_diagnostic(ident.span.merge(property_span)));
            }

            let scope_id = parent_node.scope_id();
            if ctx.scoping().scope_flags(scope_id).is_arrow()
                && let AstKind::ArrowFunctionExpression(e) =
                    ctx.nodes().kind(ctx.scoping().get_node_id(scope_id))
                && e.is_expression()
            {
                ctx.diagnostic(no_render_return_value_diagnostic(ident.span.merge(property_span)));
            }
        }
    }

    fn should_run(&self, ctx: &ContextHost) -> bool {
        ctx.source_type().is_jsx()
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("ReactDOM.render(<div />, document.body);", None),
        (
            "
                    let node;
                    ReactDOM.render(<div ref={ref => node = ref}/>, document.body);
                  ",
            None,
        ),
        ("ReactDOM.render(<div ref={ref => this.node = ref}/>, document.body);", None),
        ("React.render(<div ref={ref => this.node = ref}/>, document.body);", None),
        ("React.render(<div ref={ref => this.node = ref}/>, document.body);", None),
        ("var foo = React.render(<div />, root);", None),
        ("var foo = render(<div />, root)", None),
        ("var foo = ReactDom.renderder(<div />, root)", None),
        (
            "export const foo = () => ({ destroy: ({ dom }) => { ReactDOM.unmountComponentAtNode(dom); } });",
            None,
        ),
    ];

    let fail = vec![
        ("var Hello = ReactDOM.render(<div />, document.body);", None),
        (
            "
                    var o = {
                      inst: ReactDOM.render(<div />, document.body)
                    };
                  ",
            None,
        ),
        (
            "
                    function render () {
                      return ReactDOM.render(<div />, document.body)
                    }
                  ",
            None,
        ),
        ("var render = (a, b) => ReactDOM.render(a, b)", None),
        ("this.o = ReactDOM.render(<div />, document.body);", None),
        ("var v; v = ReactDOM.render(<div />, document.body);", None),
        ("var inst = ReactDOM.render(<div />, document.body);", None),
        // This rule is only supported for react versions >= 15.0.0, so the following are not supported.
        // See https://github.com/oxc-project/oxc/pull/1042#discussion_r1369762147
        // ("var inst = React.render(<div />, document.body);", None),
        // ("var inst = React.render(<div />, document.body);", None),
        ("const render = () => ReactDOM.render(<div />, document.body)", None),
    ];

    Tester::new(NoRenderReturnValue::NAME, NoRenderReturnValue::PLUGIN, pass, fail)
        .test_and_snapshot();
}
