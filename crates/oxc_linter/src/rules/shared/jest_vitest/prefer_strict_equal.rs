use oxc_diagnostics::OxcDiagnostic;
use oxc_semantic::AstNode;
use oxc_span::Span;

use crate::{
    context::LintContext,
    utils::{PossibleJestNode, parse_expect_jest_fn_call},
};

fn use_to_strict_equal(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Suggest using `toStrictEqual()`.")
        .with_help("Use `toStrictEqual()` instead")
        .with_label(span)
}

pub const DOCUMENTATION: &str = r"### What it does

This rule triggers a warning if `toEqual()` is used to assert equality.

### Why is this bad?

The `toEqual()` matcher performs a deep equality check but ignores
`undefined` values in objects and arrays. This can lead to false
positives where tests pass when they should fail. `toStrictEqual()`
provides more accurate comparison by checking for `undefined` values.

### Examples

Examples of **incorrect** code for this rule:
```javascript
expect({ a: 'a', b: undefined }).toEqual({ a: 'a' });
```

Examples of **correct** code for this rule:
```javascript
expect({ a: 'a', b: undefined }).toStrictEqual({ a: 'a' });
```
";

pub fn run<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) -> Option<()> {
    let call_expr = node.kind().as_call_expression()?;
    let possible_jest_node = PossibleJestNode::from_call_expression(node, call_expr, ctx)?;
    let parse_jest_expect_fn_call = parse_expect_jest_fn_call(call_expr, &possible_jest_node, ctx)?;
    let mut matcher = parse_jest_expect_fn_call.matcher()?;
    // In `expect.poll(fn).toEqual(x)` / `expect.soft(a).toEqual(b)`, `poll` / `soft` is parsed as the
    // matcher because it is the first called member. The real matcher is the last member of the chain,
    // optionally preceded by modifiers such as `.not`.
    if parse_jest_expect_fn_call.matcher_index == Some(0)
        && (matcher.is_name_equal("poll") || matcher.is_name_equal("soft"))
    {
        let members = &parse_jest_expect_fn_call.members;
        let (last, modifiers) = members.split_last()?;
        if modifiers.is_empty()
            || !modifiers[1..].iter().all(|member| {
                member.is_name_equal("not")
                    || member.is_name_equal("resolves")
                    || member.is_name_equal("rejects")
            })
        {
            return None;
        }
        matcher = last;
    }
    let matcher_name = matcher.name()?;

    if matcher_name.eq("toEqual") {
        ctx.diagnostic_with_suggestion(use_to_strict_equal(matcher.span), |fixer| {
            let replacement = match fixer.source_range(matcher.span).chars().next().unwrap() {
                '\'' => "'toStrictEqual'",
                '"' => "\"toStrictEqual\"",
                '`' => "`toStrictEqual`",
                _ => "toStrictEqual",
            };
            fixer.replace(matcher.span, replacement)
        });
    }
    None
}
