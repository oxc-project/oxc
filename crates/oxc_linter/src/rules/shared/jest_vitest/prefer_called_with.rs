use oxc_ast::AstKind;
use oxc_diagnostics::OxcDiagnostic;
use oxc_semantic::AstNode;
use oxc_span::Span;

use crate::{
    context::LintContext,
    utils::{PossibleJestNode, parse_expect_jest_fn_call},
};

fn use_to_be_called_with(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Suggest using `toBeCalledWith()` or `toHaveBeenCalledWith()`.")
        .with_help("Prefer toBeCalledWith(/* expected args */)")
        .with_label(span)
}

fn use_have_been_called_with(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Suggest using `toBeCalledWith()` or `toHaveBeenCalledWith()`.")
        .with_help("Prefer toHaveBeenCalledWith(/* expected args */)")
        .with_label(span)
}

fn use_have_been_called_exactly_once_with(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Suggest using `toHaveBeenCalledExactlyOnceWith()`.")
        .with_help("Prefer toHaveBeenCalledExactlyOnceWith(/* expected args */)")
        .with_label(span)
}

pub const DOCUMENTATION: &str = r"### What it does

Suggest using `toBeCalledWith()` or `toHaveBeenCalledWith()`.

With `--fix-suggestions`, this rule will rewrite `toBeCalled()` and
`toHaveBeenCalled()` to their `...With()` counterparts.

### Why is this bad?

When testing function calls, it's often more valuable to assert both
that a function was called AND what arguments it was called with.
Using `toBeCalled()` or `toHaveBeenCalled()` only verifies the function
was invoked, but doesn't validate the arguments, potentially missing
bugs where functions are called with incorrect parameters.

### Examples

Examples of **incorrect** code for this rule:
```javascript
expect(someFunction).toBeCalled();
expect(someFunction).toHaveBeenCalled();
expect(someFunction).toHaveBeenCalledOnce();
```

Examples of **correct** code for this rule:
```javascript
expect(noArgsFunction).toBeCalledWith();
expect(roughArgsFunction).toBeCalledWith(expect.anything(), expect.any(Date));
expect(anyArgsFunction).toBeCalledTimes(1);
expect(uncalledFunction).not.toBeCalled();
expect(calledOnceFunction).toHaveBeenCalledExactlyOnceWith('expected');
```
";

pub fn run<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) {
    let AstKind::CallExpression(call_expr) = node.kind() else {
        return;
    };

    let Some(possible_jest_node) = PossibleJestNode::from_call_expression(node, call_expr, ctx)
    else {
        return;
    };
    let Some(jest_fn_call) = parse_expect_jest_fn_call(call_expr, &possible_jest_node, ctx) else {
        return;
    };

    let has_not_modifier = jest_fn_call.modifiers().any(|modifier| modifier.is_name_equal("not"));

    if has_not_modifier {
        return;
    }

    if let Some(matcher_property) = jest_fn_call.matcher()
        && let Some(matcher_name) = matcher_property.name()
    {
        if matcher_name == "toBeCalled" {
            ctx.diagnostic_with_suggestion(use_to_be_called_with(matcher_property.span), |fixer| {
                fixer.replace(matcher_property.span, "toBeCalledWith")
            });
        } else if matcher_name == "toHaveBeenCalled" {
            ctx.diagnostic_with_suggestion(
                use_have_been_called_with(matcher_property.span),
                |fixer| fixer.replace(matcher_property.span, "toHaveBeenCalledWith"),
            );
        } else if matcher_name == "toHaveBeenCalledOnce" {
            ctx.diagnostic_with_suggestion(
                use_have_been_called_exactly_once_with(matcher_property.span),
                |fixer| fixer.replace(matcher_property.span, "toHaveBeenCalledExactlyOnceWith"),
            );
        }
    }
}
