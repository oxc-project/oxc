use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        JSXAttribute, JSXAttributeName, JSXAttributeValue, JSXExpression, JSXExpressionContainer,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    context::{ContextHost, LintContext},
    rule::{DefaultRuleConfig, Rule},
    utils::get_parent_component,
};

fn this_refs_deprecated(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Using this.refs is deprecated.")
        .with_help("Using this.xxx instead of this.refs.xxx")
        .with_label(span)
}

fn string_in_ref_deprecated(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Using string literals in ref attributes is deprecated.")
        .with_help("Using reference callback instead")
        .with_label(span)
}

#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoStringRefs {
    /// Disallow template literals in addition to string literals.
    no_template_literals: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule prevents using the deprecated behavior of string literals in ref attributes.
    ///
    /// ### Why is this bad?
    ///
    /// Using string literals in ref attributes has been deprecated since React 16.3.0.
    ///
    /// String refs are [removed entirely in React 19](https://react.dev/blog/2024/04/25/react-19-upgrade-guide#removed-string-refs),
    /// and so this rule can be disabled if on React 19+.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```jsx
    /// var Hello = createReactClass({
    ///   render: function() {
    ///     return <div ref="hello">Hello, world.</div>;
    ///   }
    /// });
    ///
    /// var Hello = createReactClass({
    ///   componentDidMount: function() {
    ///     var component = this.refs.hello;
    ///     // ...do something with component
    ///   },
    ///   render: function() {
    ///     return <div ref="hello">Hello, world.</div>;
    ///   }
    /// });
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```jsx
    /// var Hello = createReactClass({
    ///   componentDidMount: function() {
    ///     var component = this.hello;
    ///     // ...do something with component
    ///   },
    ///   render() {
    ///     return <div ref={(c) => { this.hello = c; }}>Hello, world.</div>;
    ///   }
    /// });
    /// ```
    NoStringRefs,
    react,
    correctness,
    recommended,
    config = NoStringRefs,
    version = "0.0.15",
    short_description =
        "This rule prevents using the deprecated behavior of string literals in ref attributes.",
);

fn contains_string_literal(
    expr_container: &JSXExpressionContainer,
    no_template_literals: bool,
) -> bool {
    let expr = &expr_container.expression;
    matches!(expr, JSXExpression::StringLiteral(_))
        || (no_template_literals && matches!(expr, JSXExpression::TemplateLiteral(_)))
}

fn is_literal_ref_attribute(attr: &JSXAttribute, no_template_literals: bool) -> bool {
    let JSXAttributeName::Identifier(attr_ident) = &attr.name else {
        return false;
    };
    if attr_ident.name == "ref"
        && let Some(attr_value) = &attr.value
    {
        return match attr_value {
            JSXAttributeValue::ExpressionContainer(expr_container) => {
                contains_string_literal(expr_container, no_template_literals)
            }
            JSXAttributeValue::StringLiteral(_) => true,
            _ => false,
        };
    }

    false
}

impl Rule for NoStringRefs {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::JSXAttribute(attr)
                if is_literal_ref_attribute(attr, self.no_template_literals) =>
            {
                ctx.diagnostic(string_in_ref_deprecated(attr.span));
            }
            AstKind::ThisExpression(this) => {
                let node = ctx.nodes().parent_node(node.id());
                let Some(member_expr) = node.kind().as_member_expression_kind() else {
                    return;
                };
                if member_expr.object().span_in(ctx.row_context()) == this.span
                    && member_expr.static_property_name().is_some_and(|name| name == "refs")
                    && get_parent_component(node, ctx).is_some()
                {
                    ctx.diagnostic(this_refs_deprecated(member_expr.span()));
                }
            }
            _ => {}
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
        ("class C extends React.Component { method() { return other[this]; } }", None),
        ("class C extends React.Component { method() { return (this).refs; } }", None),
        (
            "
                    var Hello = function() {
                      return this.refs;
                    };
                  ",
            None,
        ),
        (
            "
                    var Hello = React.createReactClass({
                      componentDidMount: function() {
                        var component = this.hello;
                      },
                      render: function() {
                        return <div ref={c => this.hello = c}>Hello {this.props.name}</div>;
                      }
                    });
                  ",
            None,
        ),
        (
            "
                    var Hello = createReactClass({
                      render: function() {
                        return <div ref={`hello`}>Hello {this.props.name}</div>;
                      }
                    });
                  ",
            None,
        ),
        (
            "
                    var Hello = createReactClass({
                      render: function() {
                        return <div ref={`hello${index}`}>Hello {this.props.name}</div>;
                      }
                    });
                  ",
            None,
        ),
        (
            "
                    var Hello = function() {
                      return this.refs;
                    };
                    createReactClass({
                      render: function() {
                        let x;
                      }
                    });
                  ",
            None,
        ),
        (
            "
                    var Hello = function() {
                      return this.refs;
                    };
                    class Other extends React.Component {
                      render() {
                        let x;
                      }
                    };
                  ",
            None,
        ),
    ];

    let fail = vec![
        ("class C extends React.Component { method() { return this['refs']; } }", None),
        ("class C extends React.Component { method() { return this?.refs; } }", None),
        (
            "
              var Hello = createReactClass({
                componentDidMount: function() {
                  var component = this.refs.hello;
                },
                render: function() {
                  return <div>Hello {this.props.name}</div>;
                }
              });
            ",
            None,
        ),
        (
            "
              var Hello = createReactClass({
                render: function() {
                  return <div ref=\"hello\">Hello {this.props.name}</div>;
                }
              });
            ",
            None,
        ),
        (
            "
              var Hello = createReactClass({
                render: function() {
                  return <div ref={'hello'}>Hello {this.props.name}</div>;
                }
              });
            ",
            None,
        ),
        (
            "
              var Hello = createReactClass({
                componentDidMount: function() {
                  var component = this.refs.hello;
                },
                render: function() {
                  return <div ref=\"hello\">Hello {this.props.name}</div>;
                }
              });
            ",
            None,
        ),
        (
            "
              var Hello = createReactClass({
                componentDidMount: function() {
                var component = this.refs.hello;
                },
                render: function() {
                  return <div ref={`hello`}>Hello {this.props.name}</div>;
                }
              });
            ",
            Some(serde_json::json!([{ "noTemplateLiterals": true }])),
        ),
        (
            "
              var Hello = createReactClass({
                componentDidMount: function() {
                var component = this.refs.hello;
                },
                render: function() {
                  return <div ref={`hello${index}`}>Hello {this.props.name}</div>;
                }
              });
            ",
            Some(serde_json::json!([{ "noTemplateLiterals": true }])),
        ),
        (
            "
              var Hello = createReactClass({
                render: function() {
                  return <div ref={`hello${index}`}>Hello {this.props.name}</div>;
                }
              });
            ",
            Some(serde_json::json!([{ "noTemplateLiterals": true }])),
        ),
        (
            "
              class Hello extends React.Component {
                componentDidMount() {
                  var component = this.refs.hello;
                }
              }
            ",
            None,
        ),
        (
            "
              class Hello extends React.Component {
                componentDidMount() {
                  var component = this.refs.hello;
                }
              }
            ",
            None,
        ),
        (
            "
              class Hello extends React.PureComponent {
                componentDidMount() {
                  var component = this.refs.hello;
                }
                render() {
                  return <div ref={`hello${index}`}>Hello {this.props.name}</div>;
                }
              }
            ",
            Some(serde_json::json!([{ "noTemplateLiterals": true }])),
        ),
    ];

    Tester::new(NoStringRefs::NAME, NoStringRefs::PLUGIN, pass, fail).test_and_snapshot();
}
