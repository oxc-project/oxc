use oxc_ast::{
    AstKind,
    ast::{Expression, JSXAttributeValue},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    context::LintContext,
    rule::Rule,
    utils::{get_element_type, get_prop_value, has_jsx_prop_ignore_case},
};

fn iframe_has_title_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Missing `title` attribute for the `iframe` element.")
        .with_help("Provide `title` property for `iframe` element.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct IframeHasTitle;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforce iframe elements have a title attribute.
    ///
    /// ### Why is this bad?
    ///
    /// Screen reader users rely on a iframe title to describe the contents of
    /// the iframe. Navigating through iframe and iframe elements quickly
    /// becomes difficult and confusing for users of this technology if the
    /// markup does not contain a title attribute.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```jsx
    /// <iframe />
    /// <iframe {...props} />
    /// <iframe title="" />
    /// <iframe title={''} />
    /// <iframe title={``} />
    /// <iframe title={undefined} />
    /// <iframe title={false} />
    /// <iframe title={true} />
    /// <iframe title={42} />
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```jsx
    /// <iframe title="This is a unique title" />
    /// <iframe title={uniqueTitle} />
    /// ```
    IframeHasTitle,
    jsx_a11y,
    correctness,
    recommended,
    version = "0.0.19",
    short_description = "Enforce iframe elements have a title attribute.",
);

impl Rule for IframeHasTitle {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::JSXOpeningElement(jsx_el) = node.kind() else {
            return;
        };

        let name = get_element_type(ctx, jsx_el);

        if name != "iframe" {
            return;
        }
        let Some(alt_prop) = has_jsx_prop_ignore_case(jsx_el, "title") else {
            ctx.diagnostic(iframe_has_title_diagnostic(jsx_el.name.span()));
            return;
        };

        match get_prop_value(alt_prop) {
            Some(JSXAttributeValue::StringLiteral(str)) if !str.value.is_empty() => {
                return;
            }
            Some(JSXAttributeValue::ExpressionContainer(container)) => {
                if let Some(expression) = container.expression.as_expression() {
                    match expression.get_inner_expression() {
                        Expression::StringLiteral(str) if !str.value.is_empty() => {
                            return;
                        }
                        Expression::TemplateLiteral(tmpl)
                            if (!tmpl.quasis.is_empty()
                                && tmpl
                                    .quasis
                                    .iter()
                                    .any(|q| !q.value.raw.as_str().is_empty()))
                                || !tmpl.expressions.is_empty() =>
                        {
                            return;
                        }
                        expr @ Expression::Identifier(_) if !expr.is_undefined() => {
                            return;
                        }
                        // These expressions are considered valid
                        // (e.g., titleGenerator('hello'), file.name, obj.prop, obj['key'],
                        //  a ? b : c, i18n`title`, new Title())
                        Expression::ChainExpression(_)
                        | Expression::CallExpression(_)
                        | Expression::StaticMemberExpression(_)
                        | Expression::ComputedMemberExpression(_)
                        | Expression::PrivateFieldExpression(_)
                        | Expression::LogicalExpression(_)
                        | Expression::ConditionalExpression(_)
                        | Expression::TaggedTemplateExpression(_)
                        | Expression::NewExpression(_) => return,
                        _ => {}
                    }
                }
            }
            _ => {}
        }

        ctx.diagnostic(iframe_has_title_diagnostic(jsx_el.name.span()));
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        // DEFAULT ELEMENT TESTS
        (r"<div />;", None, None),
        (r"<iframe title='Unique title' />", None, None),
        (r"<iframe title={foo} />", None, None),
        (r"<iframe title={`Title`} />", None, None),
        (r"<iframe title={`${title}`} />", None, None),
        (r"<FooComponent />", None, None),
        (r"<iframe title={titleGenerator('hello')} />", None, None),
        // Member expression tests
        (r"<iframe title={file.name} />", None, None),
        (r"<iframe title={obj.prop.name} />", None, None),
        (r"<iframe title={obj['prop']} />", None, None),
        // Other expression tests
        (r"<iframe title={a ?? b} />", None, None),
        (r"<iframe title={a && b} />", None, None),
        (r"<iframe title={a ? b : c} />", None, None),
        (r"<iframe title={i18n`title`} />", None, None),
        (r"<iframe title={new Title()} />", None, None),
        // CUSTOM ELEMENT TESTS FOR COMPONENTS SETTINGS
        (
            r"<FooComponent title='Unique title' />",
            None,
            Some(serde_json::json!({
              "settings": { "jsx-a11y": {
                "components": {
                  "FooComponent": "iframe",
                },
              }, }
            })),
        ),
        ("<iframe title={page?.title} />", None, None),
        ("<iframe title={getTitle?.()} />", None, None),
        ("<iframe title={(page?.title ?? fallback)} />", None, None),
        ("<iframe title={title!} />", None, None),
        ("<iframe title={'Preview' as const} />", None, None),
    ];

    let fail = vec![
        // DEFAULT ELEMENT TESTS
        (r"<iframe />", None, None),
        (r"<iframe {...props} />", None, None),
        (r"<iframe title={undefined} />", None, None),
        (r"<iframe title='' />", None, None),
        (r"<iframe title={false} />", None, None),
        (r"<iframe title={true} />", None, None),
        (r"<iframe title={''} />", None, None),
        (r"<iframe title={``} />", None, None),
        (r"<iframe title={42} />", None, None),
        // CUSTOM ELEMENT TESTS FOR COMPONENTS SETTINGS
        (
            r"<FooComponent />",
            None,
            Some(serde_json::json!({
              "settings": { "jsx-a11y": {
                "components": {
                  "FooComponent": "iframe",
                },
              }, }
            })),
        ),
        ("<iframe title={'' as const} />", None, None),
        ("<iframe title={(undefined)} />", None, None),
    ];

    Tester::new(IframeHasTitle::NAME, IframeHasTitle::PLUGIN, pass, fail).test_and_snapshot();
}
