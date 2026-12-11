use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oxc_ast::{AstKind, ast::BindingPattern};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::is_react_function_call_resolved,
};

fn require_to_destruct(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("useState call is not destructured into value + setter pair")
        .with_help(
            "Destructure useState call into value + setter pair \
            follow the [thing, setThing] naming convention",
        )
        .with_label(span)
}

fn follow_naming_convention(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("useState call does not follow the [thing, setThing] naming convention")
        .with_help("Follow the [thing, setThing] naming convention")
        .with_label(span)
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct HookUseStateConfig {
    /// When true the rule will ignore the name of the destructured value.
    allow_destructured_state: bool,

    /// Ignore the naming convention when either binding starts with an underscore.
    allow_unused: bool,
}

#[derive(Debug, Default, Clone, Deserialize, Serialize, JsonSchema)]
pub struct HookUseState(HookUseStateConfig);

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Ensure destructuring and symmetric naming of useState hook value and setter variables.
    ///
    /// ### Why is this bad?
    ///
    /// This rule checks whether the value and setter variables destructured from a React.useState() call are named symmetrically
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```jsx
    /// import React from 'react';
    /// export default function useColor() {
    ///  // useState call is not destructured into value + setter pair
    ///  const useStateResult = React.useState();
    ///  return useStateResult;
    /// }
    /// ```
    ///```jsx
    /// import React from 'react';
    /// export default function useColor() {
    ///  // useState call is destructured into value + setter pair, but identifier
    ///  // names do not follow the [thing, setThing] naming convention
    ///  const [color, updateColor] = React.useState();
    ///  return [color, updateColor];
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```jsx
    /// import React from 'react';
    ///export default function useColor() {
    ///  // useState call is destructured into value + setter pair whose identifiers
    ///  // follow the [thing, setThing] naming convention
    ///  const [color, setColor] = React.useState();
    ///  return [color, setColor];
    ///}
    /// ```
    ///
    /// ### Options
    ///
    /// `allowUnused` defaults to `false`, preserving the upstream naming convention.
    /// Set it to `true` to allow intentionally unused value or setter bindings named
    /// `_` or prefixed with `_`, such as `[_, setCount]` or `[count, _unusedSetter]`.
    /// Both bindings must still form a valid value + setter pair.
    HookUseState,
    react,
    style,
    pending,
    config = HookUseState,
    version = "1.59.0",
    short_description =
        "Ensure destructuring and symmetric naming of useState hook value and setter variables.",
);

impl Rule for HookUseState {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call) = node.kind() else { return };

        let is_use_state = is_react_function_call_resolved(call, "useState", ctx);
        if !is_use_state {
            return;
        }

        let parent = ctx.nodes().parent_node(call.node_id());

        let var = match parent.kind() {
            AstKind::VariableDeclarator(var) => var,
            AstKind::ReturnStatement(_) => return,
            _ => {
                ctx.diagnostic(require_to_destruct(call.span()));
                return;
            }
        };

        let BindingPattern::ArrayPattern(array_pattern) = &var.id else {
            ctx.diagnostic(require_to_destruct(var.span()));
            return;
        };

        if array_pattern.elements.len() != 2 || array_pattern.rest.is_some() {
            ctx.diagnostic(require_to_destruct(array_pattern.span()));
            return;
        }

        let Some(value_node) = array_pattern.elements[0].as_binding_pattern() else {
            return;
        };

        let Some(setter_node) = array_pattern.elements[1].as_binding_pattern() else {
            return;
        };

        if setter_node.is_destructuring_pattern() {
            ctx.diagnostic(require_to_destruct(array_pattern.span()));
            return;
        }

        if value_node.is_destructuring_pattern() {
            if self.0.allow_destructured_state {
                return;
            }
            ctx.diagnostic(require_to_destruct(array_pattern.span()));
            return;
        }

        let Some(value_variable_name) = value_node.get_identifier_name() else {
            return;
        };

        let Some(setter_variable_name) = setter_node.get_identifier_name() else {
            ctx.diagnostic(require_to_destruct(array_pattern.span()));
            return;
        };

        if self.0.allow_unused
            && (value_variable_name.starts_with('_') || setter_variable_name.starts_with('_'))
        {
            return;
        }

        let Some((lowercase_prefix, suffix)) =
            split_leading_lowercase(value_variable_name.as_str())
        else {
            ctx.diagnostic(follow_naming_convention(array_pattern.span()));
            return;
        };
        let valid_setter_names = get_expected_setter_vars(lowercase_prefix, suffix);

        if valid_setter_names.iter().any(|name| name.as_str() == setter_variable_name) {
            return;
        }

        ctx.diagnostic(follow_naming_convention(array_pattern.span()));
    }
}

fn get_expected_setter_vars(first: &str, second: &str) -> [String; 2] {
    let one = {
        let mut s = String::with_capacity("set".len() + first.len() + second.len());
        s.push_str("set");
        first.chars().take(1).flat_map(char::to_uppercase).for_each(|c| s.push(c));
        first.chars().skip(1).for_each(|c| s.push(c));
        s.push_str(second);
        s
    };
    let two = {
        let mut s = String::with_capacity("set".len() + first.len() + second.len());
        s.push_str("set");
        first.chars().flat_map(char::to_uppercase).for_each(|c| s.push(c));
        s.push_str(second);
        s
    };

    [one, two]
}

fn split_leading_lowercase(s: &str) -> Option<(&str, &str)> {
    let split_at = s.chars().take_while(char::is_ascii_lowercase).map(char::len_utf8).sum();

    if split_at == 0 {
        return None;
    }

    Some((&s[..split_at], &s[split_at..]))
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            r"
            import React from 'react';
            export default function useColor() {
                return React.useState();
            }",
            None,
        ),
        (
            r"
            import React from 'react';
            export default function useColor() {
                const [color, setColor] = React.useState();
                return [color, setColor];
            }",
            None,
        ),
        (
            r"
            import React from 'react';
            export default function useColor() {
                return React.useState('');
            }",
            None,
        ),
        (
            r"
            import React from 'react';
            export default function useReq() {
                const [{ res, error }, setRes] = React.useState({ res: '', error: '' });
                return { res, error, setRes };
            }",
            Some(serde_json::json!([{"allowDestructuredState": true }])),
        ),
        (
            r"
            import React from 'react';
            export default function useReq() {
                const [[ res, error ], setRes] = React.useState(['', '']);
                return { res, error, setRes };
            }",
            Some(serde_json::json!([{"allowDestructuredState": true }])),
        ),
        (
            r#"
            import { useState as useStateAlternativeName } from "react";
            export default function useColor() {
                const [color, setColor] = useStateAlternativeName();
                return [color, setColor];
            }"#,
            None,
        ),
        (
            r#"
            import { useState } from "react";
            export function useColor() {
                function useState() { return null; }
                const result = useState();
                return result;
            }"#,
            None,
        ),
        (
            r#"
            import React from "react";
            export function useColor() {
                const React = { useState: () => null };
                const result = React.useState();
                return result;
            }"#,
            None,
        ),
        (
            r#"
            import React from "react";
            import useState from "someOtherUseState";
            const [color, setFlavor] = useState();
            "#,
            None,
        ),
        (
            r#"
            import { useState as myState } from "react";
            export function useColor() {
                const result = myState();
                return result;
            }"#,
            None,
        ),
    ];

    let fail = vec![
        (
            r"
            import React from 'react';
            export default function useColor() {
                const color = React.useState();
                return color;
            }",
            None,
        ),
        (
            r"
            import React from 'react';
            export default function useColor() {
                const [color, updateColor] = React.useState();
                return [color, updateColor];
            }",
            None,
        ),
        (
            r"
                import React from 'react';
                export default function useColor() {
                  const [RGB , setRGB] = React.useState();
                  return [RGB, setRGB];
                }",
            None,
        ),
        (
            r"
            import React from 'react';
            export default function useReq() {
                const [{ res, error }, setRes] = React.useState({ res: '', error: '' });
                return { res, error, setRes };
            }",
            None,
        ),
        (
            r"
            import React from 'react';
            export default function useReq() {
                const [[ res, error ], setRes] = React.useState(['', '']);
                return { res, error, setRes };
            }",
            None,
        ),
        (
            r"
            import React from 'react';
            export default function useReq() {
                const [res, {}] = React.useState('');
                return [res, {}];
            }",
            None,
        ),
        (
            r#"
            import { useState as useStateAlternativeName } from "react";
            export function useColor() {
                const result = useStateAlternativeName();
                return result;
            }"#,
            None,
        ),
        (
            r#"
            import ReactAlias from "react";
            export function useColor() {
                const result = ReactAlias.useState();
                return result;
            }"#,
            None,
        ),
    ];

    Tester::new(HookUseState::NAME, HookUseState::PLUGIN, pass, fail).test_and_snapshot();
}

#[test]
fn test_allow_unused() {
    use crate::tester::Tester;
    use serde_json::json;

    let pass = vec![
        (
            "import { useState } from 'react'; const [_, setCount] = useState(0);",
            Some(json!([{"allowUnused": true}])),
        ),
        (
            "import { useState } from 'react'; const [count, _unusedSetter] = useState(0);",
            Some(json!([{"allowUnused": true}])),
        ),
        (
            "import React from 'react'; const [{count}, _setter] = React.useState({count: 0});",
            Some(json!([{"allowUnused": true, "allowDestructuredState": true}])),
        ),
    ];

    let fail = vec![
        ("import { useState } from 'react'; const [_, setCount] = useState(0);", None),
        (
            "import { useState } from 'react'; const [count, _] = useState(0);",
            Some(json!([{"allowUnused": false}])),
        ),
        (
            "import { useState } from 'react'; const [count, updateCount] = useState(0);",
            Some(json!([{"allowUnused": true}])),
        ),
        (
            "import { useState } from 'react'; const _state = useState(0);",
            Some(json!([{"allowUnused": true}])),
        ),
        (
            "import { useState } from 'react'; const [count, _setter, extra] = useState(0);",
            Some(json!([{"allowUnused": true}])),
        ),
        (
            "import { useState } from 'react'; const [count, _setter, ...rest] = useState(0);",
            Some(json!([{"allowUnused": true}])),
        ),
        (
            "import { useState } from 'react'; const [_, {}] = useState(0);",
            Some(json!([{"allowUnused": true}])),
        ),
        (
            "import React from 'react'; const [{count}, _setter] = React.useState({count: 0});",
            Some(json!([{"allowUnused": true}])),
        ),
    ];

    Tester::new(HookUseState::NAME, HookUseState::PLUGIN, pass, fail)
        .with_snapshot_suffix("allow_unused")
        .test_and_snapshot();
}
