use rustc_hash::FxHashSet;
use smallvec::SmallVec;

use oxc_ast::{
    AstKind,
    ast::{
        Argument, BindingPattern, Expression, JSXAttributeItem, JSXChild, JSXExpression,
        ObjectPropertyKind, PropertyKey,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    AstNode,
    context::LintContext,
    rule::Rule,
    utils::{is_jsx_multiline_whitespace, is_react_function_call_resolved},
};

fn no_danger_with_children_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Only set one of `children` or `props.dangerouslySetInnerHTML`")
            .with_help("`dangerouslySetInnerHTML` is not compatible with also passing children and React will throw a warning at runtime.")
            .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoDangerWithChildren;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallows DOM elements from using both `children` and `dangerouslySetInnerHTML` properties.
    ///
    /// ### Why is this bad?
    ///
    /// React will throw a warning if this rule is ignored and both `children` and `dangerouslySetInnerHTML` are used.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```jsx
    /// <div dangerouslySetInnerHTML={{ __html: "HTML" }}>Children</div>
    /// React.createElement(
    ///     "div",
    ///     { dangerouslySetInnerHTML: { __html: "HTML" } },
    ///     "Children"
    /// );
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```jsx
    /// <div>Children</div>
    /// <div dangerouslySetInnerHTML={{ __html: "HTML" }} />
    /// ```
    NoDangerWithChildren,
    react,
    correctness,
    recommended,
    version = "0.9.6",
    short_description = "Disallows DOM elements from using both `children` and `dangerouslySetInnerHTML` properties.",
);

impl Rule for NoDangerWithChildren {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::JSXElement(jsx) => {
                let mut pending = SmallVec::new();
                let mut has_danger = false;
                let mut has_children = jsx.children.iter().any(|child| {
                    !is_jsx_multiline_whitespace(child)
                        && !matches!(child, JSXChild::ExpressionContainer(container)
                            if matches!(container.expression, JSXExpression::EmptyExpression(_)))
                });
                for attr in &jsx.opening_element.attributes {
                    match attr {
                        JSXAttributeItem::Attribute(attr) => {
                            has_children |= attr.is_identifier("children");
                            has_danger |= attr.is_identifier("dangerouslySetInnerHTML");
                        }
                        JSXAttributeItem::SpreadAttribute(attr) => pending.push(&attr.argument),
                    }
                }
                check_props(ctx, jsx.span, has_children, has_danger, pending);
            }
            AstKind::CallExpression(call) => {
                let Some(props) = call.arguments.get(1).and_then(Argument::as_expression) else {
                    return;
                };
                if !matches!(
                    props.get_inner_expression(),
                    Expression::ObjectExpression(_) | Expression::Identifier(_)
                ) || !is_react_function_call_resolved(call, "createElement", ctx)
                {
                    return;
                }
                check_props(
                    ctx,
                    call.span,
                    call.arguments.len() > 2,
                    false,
                    SmallVec::from([props]),
                );
            }
            _ => {}
        }
    }
}

fn check_props<'a>(
    ctx: &LintContext<'a>,
    span: Span,
    mut has_children: bool,
    mut has_danger: bool,
    mut pending: SmallVec<&'a Expression<'a>, 4>,
) {
    // Follow each binding once, even when aliases and spreads form a cycle.
    let mut seen = FxHashSet::default();
    while let Some(expr) = pending.pop() {
        if has_children && has_danger {
            break;
        }
        match expr.get_inner_expression() {
            Expression::Identifier(id) => {
                if let Some(symbol) = ctx.scoping().get_reference(id.reference_id()).symbol_id()
                    && let AstKind::VariableDeclarator(decl) =
                        ctx.semantic().symbol_declaration(symbol).kind()
                    && matches!(decl.id, BindingPattern::BindingIdentifier(_))
                    && let Some(init) = &decl.init
                    && !ctx.scoping().symbol_is_mutated(symbol)
                    && seen.insert(symbol)
                {
                    pending.push(init);
                }
            }
            Expression::ObjectExpression(obj) => {
                for prop in &obj.properties {
                    if let ObjectPropertyKind::SpreadProperty(spread) = prop {
                        pending.push(&spread.argument);
                    } else if let Some(key) = prop.key().and_then(PropertyKey::static_name) {
                        has_children |= key == "children";
                        has_danger |= key == "dangerouslySetInnerHTML";
                    }
                }
            }
            _ => {}
        }
    }

    if has_children && has_danger {
        ctx.diagnostic(no_danger_with_children_diagnostic(span));
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "<div>Children</div>",
        "<div {...props} />",
        r#"<div dangerouslySetInnerHTML={{ __html: "HTML" }} />"#,
        r#"<div children="Children" />"#,
        r#"
        const props = { dangerouslySetInnerHTML: { __html: "HTML" } };
        <div {...props} />
        "#,
        r#"
        const moreProps = { className: "eslint" };
        const props = { children: "Children", ...moreProps };
        <div {...props} />
        "#,
        r#"
        const otherProps = { children: "Children" };
        const { a, b, ...props } = otherProps;
        <div {...props} />
        "#,
        "<Hello>Children</Hello>",
        r#"<Hello dangerouslySetInnerHTML={{ __html: "HTML" }} />"#,
        r#"
        <Hello dangerouslySetInnerHTML={{ __html: "HTML" }}>
        </Hello>
        "#,
        r#"React.createElement("div", { dangerouslySetInnerHTML: { __html: "HTML" } });"#,
        r#"React.createElement("div", {}, "Children");"#,
        r#"React.createElement("Hello", { dangerouslySetInnerHTML: { __html: "HTML" } });"#,
        r#"React.createElement("Hello", {}, "Children");"#,
        "<Hello {...undefined}>Children</Hello>",
        r#"React.createElement("Hello", undefined, "Children")"#,
        "
        const props = {...props, scratch: {mode: 'edit'}};
        const component = shallow(<TaskEditableTitle {...props} />);
        ",
        "<div dangerouslySetInnerHTML={html}>{/* comment */}</div>",
        "const { title } = { dangerouslySetInnerHTML: html }; <div {...title}>child</div>",
        "let props = { dangerouslySetInnerHTML: html }; props = {}; <div {...props}>child</div>",
        "const a = { ...b }; const b = { ...a }; <div {...a}>child</div>",
        "const props = { dangerouslySetInnerHTML: html }; function render(props) { return <div {...props}>child</div> }",
        "document.createElement('div', { dangerouslySetInnerHTML: html, children: text });",
        "function f(createElement) { createElement('div', { dangerouslySetInnerHTML: html }, text); }",
    ];

    let fail = vec![
        r#"
        <div dangerouslySetInnerHTML={{ __html: "HTML" }}>
            Children
        </div>
        "#,
        r#"<div dangerouslySetInnerHTML={{ __html: "HTML" }} children="Children" />"#,
        r#"
        const props = { dangerouslySetInnerHTML: { __html: "HTML" } };
        <div {...props}>Children</div>
        "#,
        r#"
        const props = { children: "Children", dangerouslySetInnerHTML: { __html: "HTML" } };
        <div {...props} />
        "#,
        r#"
        <Hello dangerouslySetInnerHTML={{ __html: "HTML" }}>
            Children
        </Hello>
        "#,
        r#"<Hello dangerouslySetInnerHTML={{ __html: "HTML" }} children="Children" />"#,
        r#"<Hello dangerouslySetInnerHTML={{ __html: "HTML" }}> </Hello>"#,
        r#"
        React.createElement(
            "div",
            { dangerouslySetInnerHTML: { __html: "HTML" } },
            "Children"
        );
        "#,
        r#"
        React.createElement(
            "div",
            {
                dangerouslySetInnerHTML: { __html: "HTML" },
                children: "Children",
            }
        );
        "#,
        r#"
        React.createElement(
            "Hello",
            { dangerouslySetInnerHTML: { __html: "HTML" } },
            "Children"
        );
        "#,
        r#"
        React.createElement(
            "Hello",
            {
                dangerouslySetInnerHTML: { __html: "HTML" },
                children: "Children",
            }
        );
        "#,
        r#"
        const props = { dangerouslySetInnerHTML: { __html: "HTML" } };
        React.createElement("div", props, "Children");
        "#,
        r#"
        const props = { children: "Children", dangerouslySetInnerHTML: { __html: "HTML" } };
        React.createElement("div", props);
        "#,
        r#"
        const moreProps = { children: "Children" };
        const otherProps = { ...moreProps };
        const props = { ...otherProps, dangerouslySetInnerHTML: { __html: "HTML" } };
        React.createElement("div", props);
        "#,
        "<div dangerouslySetInnerHTML={html}>\n  {/* comment */}\n  <span />\n</div>",
        "<div {...{ dangerouslySetInnerHTML: html }} children={text} />",
        "const base = { dangerouslySetInnerHTML: html } as const; const props = base; <div {...props}>child</div>",
        "const props = { children: text }; React.createElement('div', { ...props, dangerouslySetInnerHTML: html });",
        "import { createElement as h } from 'react'; h('div', { dangerouslySetInnerHTML: html } satisfies Props, text);",
        "const a = { ...b, children: text }; const b = { ...a, dangerouslySetInnerHTML: html }; <div {...a} />",
    ];

    Tester::new(NoDangerWithChildren::NAME, NoDangerWithChildren::PLUGIN, pass, fail)
        .test_and_snapshot();
}
