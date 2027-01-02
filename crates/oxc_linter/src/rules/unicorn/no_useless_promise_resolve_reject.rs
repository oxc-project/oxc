use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        Argument, BinaryExpression, CallExpression, FunctionBody, MemberExpression,
        ParenthesizedExpression,
    },
};
use oxc_ast_visit::{Visit, walk};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_str::JSStr;
use oxc_syntax::operator::BinaryOperator;

use crate::{
    AstNode,
    ast_util::{outermost_paren, outermost_paren_parent},
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::{DefaultRuleConfig, Rule},
};

fn resolve(span: Span, preferred: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Prefer `{preferred} value` over `{preferred} Promise.resolve(value)`."))
        .with_help("Wrapping the return value in `Promise.resolve` is needlessly verbose. All return values in async functions are already wrapped in a `Promise`.")
        .with_label(span)
}

fn reject(span: Span, preferred: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Prefer `throw error` over `{preferred} Promise.reject(error)`."))
        .with_help("Wrapping the error in `Promise.reject` is needlessly verbose. All errors thrown in async functions are already wrapped in a `Promise`.")
        .with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct NoUselessPromiseResolveReject(Box<NoUselessPromiseResolveRejectOptions>);

#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoUselessPromiseResolveRejectOptions {
    /// If set to `true`, allows the use of `Promise.reject` in async functions and promise callbacks.
    pub allow_reject: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallows returning values wrapped in `Promise.resolve` or `Promise.reject`
    /// in an async function or a `Promise#then`/`catch`/`finally` callback.
    ///
    /// ### Why is this bad?
    ///
    /// Wrapping a return value in `Promise.resolve` in an async function
    /// or a `Promise#then`/`catch`/`finally` callback is unnecessary as all
    /// return values in async functions and promise callback functions are
    /// already wrapped in a `Promise`.
    ///
    /// Similarly, returning an error wrapped in `Promise.reject` is equivalent
    /// to simply `throw`ing the error. This is the same for `yield`ing in
    /// async generators as well.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// async () => Promise.resolve(bar);
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// async () => bar;
    /// ```
    NoUselessPromiseResolveReject,
    unicorn,
    pedantic,
    recommended,
    fix,
    config = NoUselessPromiseResolveRejectOptions,
    version = "0.0.18",
    short_description = "Disallows returning values wrapped in `Promise.resolve` or `Promise.reject` in an async function or a `Promise#then`/`catch`/`finally` callback.",
);

impl Rule for NoUselessPromiseResolveReject {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call_expr) = node.kind() else {
            return;
        };
        let Some(member_expr) = call_expr.callee.get_member_expr() else {
            return;
        };

        if !member_expr.object().is_specific_id("Promise") {
            return;
        }

        let MemberExpression::StaticMemberExpression(static_member_expr) = member_expr else {
            return;
        };

        let is_reject = match static_member_expr.property.name.as_str() {
            "resolve" => false,
            "reject" => true,
            _ => return,
        };

        let Some(parent) = outermost_paren_parent(node, ctx) else {
            return;
        };

        let mut is_yield = false;

        match parent.kind() {
            AstKind::ArrowFunctionExpression(_) | AstKind::ReturnStatement(_) => {}
            AstKind::ExpressionStatement(_) => {
                let Some(grand_parent) = outermost_paren_parent(parent, ctx) else {
                    return;
                };
                let AstKind::FunctionBody(function_body) = grand_parent.kind() else { return };

                if function_body.statements.len() != 1 {
                    return;
                }
            }
            AstKind::YieldExpression(yield_expr) => {
                is_yield = true;
                if yield_expr.delegate {
                    return;
                }
            }
            _ => return,
        }

        let Some((is_async, function_node, is_in_try_statement)) =
            get_function_like_node(node, ctx)
        else {
            return;
        };

        if !(is_async || is_promise_callback(function_node, ctx)) {
            return;
        }

        if is_reject && self.0.allow_reject {
            return;
        }

        let preferred = if is_yield { "yield" } else { "return" };
        let diagnostic = if is_reject {
            reject(node.kind().span(), preferred)
        } else {
            resolve(node.kind().span(), preferred)
        };
        ctx.diagnostic_with_fix(diagnostic, |fixer| {
            generate_fix(call_expr, is_reject, is_yield, is_in_try_statement, fixer, ctx, node)
        });
    }
}

fn get_function_like_node<'a, 'b>(
    node: &'a AstNode<'b>,
    ctx: &'a LintContext<'b>,
) -> Option<(bool, &'a AstNode<'b>, bool)> {
    let mut parent = node;
    let mut is_in_try_statement = false;

    let fnx = loop {
        parent = ctx.nodes().parent_node(parent.id());
        if parent.kind().is_function_like() {
            break parent;
        }
        if matches!(parent.kind(), AstKind::TryStatement(_)) {
            is_in_try_statement = true;
        }
        if matches!(parent.kind(), AstKind::Program(_)) {
            return None;
        }
    };

    match fnx.kind() {
        AstKind::ArrowFunctionExpression(arrow_expr) => {
            Some((arrow_expr.r#async, parent, is_in_try_statement))
        }
        AstKind::Function(func) => Some((func.r#async, parent, is_in_try_statement)),
        _ => None,
    }
}

fn is_promise_callback<'a, 'b>(node: &'a AstNode<'b>, ctx: &'a LintContext<'b>) -> bool {
    let function_node = traverse_bind_calls(node, ctx);
    let Some(parent) = outermost_paren_parent(function_node, ctx) else {
        return false;
    };

    let AstKind::CallExpression(call_expr) = parent.kind() else {
        return false;
    };

    let Some(member_expr) = call_expr.callee.get_member_expr() else {
        return false;
    };

    if member_expr.is_computed() {
        return false;
    }
    let Some(static_prop_name) = member_expr.static_property_name().and_then(JSStr::as_str) else {
        return false;
    };

    if call_expr.arguments.len() == 1 && matches!(static_prop_name, "then" | "catch" | "finally") {
        return true;
    }

    if call_expr.arguments.len() == 2 && matches!(static_prop_name, "then") {
        if call_expr.arguments[0].is_spread() {
            return false;
        }
        return true;
    }

    false
}

// Traverse bind functions and return outer call expression
fn traverse_bind_calls<'a, 'b>(node: &'a AstNode<'b>, ctx: &'a LintContext<'b>) -> &'a AstNode<'b> {
    let mut current_node = node;
    loop {
        let Some(parent) = outermost_paren_parent(current_node, ctx) else {
            return current_node;
        };
        if !is_bind_member_expression(parent) {
            return current_node;
        }

        let Some(grand_parent) = outermost_paren_parent(parent, ctx) else {
            return current_node;
        };
        let AstKind::CallExpression(_) = grand_parent.kind() else {
            return current_node;
        };

        current_node = grand_parent;
    }
}

fn is_bind_member_expression(node: &AstNode) -> bool {
    let Some(member_expr) = node.kind().as_member_expression_kind() else {
        return false;
    };
    member_expr.static_property_name().is_some_and(|name| name == "bind")
}

fn generate_fix<'a>(
    call_expr: &CallExpression<'a>,
    is_reject: bool,
    is_yield: bool,
    is_in_try_statement: bool,
    fixer: RuleFixer<'_, 'a>,
    ctx: &LintContext<'a>,
    node: &AstNode<'a>,
) -> RuleFix {
    if call_expr.arguments.len() > 1 {
        return fixer.noop();
    }

    let arg = call_expr.arguments.first();
    let arg_text = if let Some(arg) = arg {
        if arg.is_spread() {
            return fixer.noop();
        }
        fixer.source_range(arg.span())
    } else {
        ""
    };

    if is_reject {
        if is_in_try_statement {
            return fixer.noop();
        }
        if is_yield {
            let parent = ctx.nodes().parent_node(node.id());
            if !outermost_paren_parent(parent, ctx).is_some_and(|grand_parent| {
                matches!(grand_parent.kind(), AstKind::ExpressionStatement(_))
            }) {
                return fixer.noop();
            }
        }
    }

    let node = outermost_paren(node, ctx);
    let Some(parent) = outermost_paren_parent(node, ctx) else {
        return fixer.noop();
    };

    let is_arrow_function_body =
        matches!(parent.kind(), AstKind::ArrowFunctionExpression(arrow) if arrow.is_expression());

    let mut replace_range = if is_reject { parent.kind().span() } else { call_expr.span() };
    let replacement_text = if is_reject {
        let text = if arg_text.is_empty() { "undefined" } else { arg_text };
        let mut text = format!("throw {text}");

        if is_yield {
            replace_range = outermost_paren(parent, ctx).kind().span();
            text
        } else {
            text = format!("{text};");
            // `=> Promise.reject(error)` -> `=> { throw error; }`
            if is_arrow_function_body {
                replace_range = node.kind().span();
                text = format!("{{ {text} }}");
            }
            text
        }
    } else {
        let mut text = arg_text.to_string();
        if text.is_empty() {
            // `=> Promise.resolve()` -> `=> {}`
            if is_arrow_function_body {
                text = "{}".to_string();
                text
            } else {
                if matches!(parent.kind(), AstKind::ReturnStatement(_)) {
                    replace_range.start = parent.kind().span().start + 6;
                }
                if is_yield {
                    replace_range.start = parent.kind().span().start + 5;
                }
                text
            }
        } else {
            if is_arrow_function_body
                && let Some(arg) = arg
                && needs_concise_arrow_parens(arg, &text, parent, ctx)
            {
                text = format!("({text})");
            }
            text
        }
    };

    fixer.replace(replace_range, replacement_text)
}

fn needs_concise_arrow_parens<'a>(
    arg: &Argument<'a>,
    arg_text: &str,
    arrow_node: &AstNode<'a>,
    ctx: &LintContext<'a>,
) -> bool {
    arg_text.starts_with('{')
        || matches!(arg, Argument::AssignmentExpression(_))
        || (is_inside_for_statement_init(arrow_node, ctx) && contains_in_operator(arg))
}

fn is_inside_for_statement_init(node: &AstNode, ctx: &LintContext) -> bool {
    let mut current = node;
    loop {
        let parent = ctx.nodes().parent_node(current.id());
        match parent.kind() {
            AstKind::Program(_)
            | AstKind::BlockStatement(_)
            | AstKind::FunctionBody(_)
            | AstKind::ParenthesizedExpression(_) => return false,
            AstKind::ForStatement(for_stmt) => {
                return for_stmt
                    .init
                    .as_ref()
                    .is_some_and(|init| init.span() == current.kind().span());
            }
            _ => current = parent,
        }
    }
}

fn contains_in_operator(arg: &Argument<'_>) -> bool {
    struct InOperatorFinder {
        found: bool,
    }

    impl<'a> Visit<'a> for InOperatorFinder {
        fn visit_binary_expression(&mut self, expr: &BinaryExpression<'a>) {
            if expr.operator == BinaryOperator::In {
                self.found = true;
                return;
            }
            walk::walk_binary_expression(self, expr);
        }

        fn visit_parenthesized_expression(&mut self, _: &ParenthesizedExpression<'a>) {}

        fn visit_function_body(&mut self, _: &FunctionBody<'a>) {}
    }

    let mut finder = InOperatorFinder { found: false };
    finder.visit_argument(arg);
    finder.found
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        // Async functions returning normal values/throwing values
        (r"async () => bar;", None),
        (
            r"
            async () => {
                return bar;
            };
        ",
            None,
        ),
        (
            r"
            async function foo() {
                return bar;
            }
        ",
            None,
        ),
        (
            r"
            (async function() {
                return bar;
            });
        ",
            None,
        ),
        (
            r"
            async () => {
                throw bar;
            };
        ",
            None,
        ),
        (
            r"
            async function foo() {
                throw bar;
            }
        ",
            None,
        ),
        (
            r"
            (async function() {
                throw bar;
            });
        ",
            None,
        ),
        (
            // Async functions returning normal values/throwing values
            // Sync function returning Promise.resolve/reject
            r"() => Promise.resolve(bar);",
            None,
        ),
        (
            r"
            () => {
                return Promise.resolve(bar);
            };
        ",
            None,
        ),
        (
            r"
            function foo() {
                return Promise.resolve(bar);
            };
        ",
            None,
        ),
        (
            r"
            (function() {
                return Promise.resolve(bar);
            });
            ",
            None,
        ),
        (r"() => Promise.reject(bar);", None),
        (
            r"
            () => {
                return Promise.reject(bar);
            };
        ",
            None,
        ),
        (
            r"
            function foo() {
                return Promise.reject(bar);
            };
        ",
            None,
        ),
        (
            r"
            (function() {
                return Promise.reject(bar);
            });
        ",
            None,
        ),
        (
            // Sync generator yielding Promise.resolve/reject
            r"
            function * foo() {
                yield Promise.$resolve(bar);
            }
        ",
            None,
        ),
        (
            r"
            (function * () {
                yield Promise.$resolve(bar);
            })
        ",
            None,
        ),
        (
            r"
            function * foo() {
                yield Promise.reject(bar);
            }
        ",
            None,
        ),
        (
            r"
            (function * () {
                yield Promise.reject(bar);
            })
        ",
            None,
        ),
        (
            // Sync function nested in async function
            r"
            async function foo() {
                function bar() {
                    return Promise.resolve(baz);
                }
            }
        ",
            None,
        ),
        // Delegate yield expressions
        (
            r"
            async function * foo() {
                yield* Promise.resolve(bar);
            }
        ",
            None,
        ),
        (
            r"
            async function * foo() {
                yield* Promise.reject(bar);
            }
        ",
            None,
        ),
        // Promise#then/catch/finally
        (r"promise.then(() => foo).catch(() => bar).finally(() => baz)", None),
        (r"promise.then(() => foo, () => bar).finally(() => baz)", None),
        (r"promise.then(x, y, () => Promise.resolve(foo))", None),
        (r"promise.catch(x, () => Promise.resolve(foo))", None),
        (r"promise.finally(x, () => Promise.resolve(foo))", None),
        (r"promise[then](() => Promise.resolve(foo))", None),
        // additional cases:
        (r"(async () => { Promise.resolve().then(() => console.log('foo')); })();", None),
        // TODO: enhance to report this case?
        (
            r#"fs.promises.readFile("foo", 'utf8').then(undefined, err => err.code === 'ENOENT' ? Promise.resolve('{}') : Promise.reject(err))"#,
            None,
        ),
        (r"Promise.resolve(4).then(function(x) { return x })", None),
        (r"Promise.reject(4).then(function(x) { return x })", None),
        (r"Promise.resolve(4).then(function() {})", None),
        (r"Promise.reject(4).then(function() {})", None),
        (r"doThing().then(function() { return 4 })", None),
        (r"doThing().then(function() { throw 4 })", None),
        (r"doThing().then(null, function() { return 4 })", None),
        (r"doThing().then(null, function() { throw 4 })", None),
        (r"doThing().catch(null, function() { return 4 })", None),
        (r"doThing().catch(null, function() { throw 4 })", None),
        (r"doThing().then(function() { return Promise.all([a,b,c]) })", None),
        (r"doThing().then(() => 4)", None),
        (r"doThing().then(() => { throw 4 })", None),
        (r"doThing().then(()=>{}, () => 4)", None),
        (r"doThing().then(()=>{}, () => { throw 4 })", None),
        (r"doThing().catch(() => 4)", None),
        (r"doThing().catch(() => { throw 4 })", None),
        (r"var x = function() { return Promise.resolve(4) }", None),
        (r"function y() { return Promise.resolve(4) }", None),
        (r"function then() { return Promise.reject() }", None),
        (r"doThing(function(x) { return Promise.reject(x) })", None),
        (r"doThing().then(function() { return })", None),
        (
            "doThing().then(function() { return Promise.reject(4) })",
            Some(serde_json::json!([{ "allowReject": true }])),
        ),
        (r"doThing().then((function() { return Promise.resolve(4) }).toString())", None),
        (
            "doThing().then(() => Promise.reject(4))",
            Some(serde_json::json!([{ "allowReject": true }])),
        ),
        (r"doThing().then(function() { return a() })", None),
        (r"doThing().then(function() { return Promise.a() })", None),
        (r"doThing().then(() => { return a() })", None),
        (r"doThing().then(() => { return Promise.a() })", None),
        (r"doThing().then(() => a())", None),
        (r"doThing().then(() => Promise.a())", None),
    ];

    let fail = vec![
        (
            r"
            const main = async foo => {
                if (foo > 4) {
                    return Promise.reject(new Error('🤪'));
                }
                return Promise.resolve(result);
            };
        ",
            None,
        ),
        // Async function returning Promise.resolve
        (r"async () => Promise.resolve(bar);", None),
        (
            r"
            async () => {
                return Promise.resolve(bar);
            };
        ",
            None,
        ),
        (
            r"
            async function foo() {
                return Promise.resolve(bar);
            }
        ",
            None,
        ),
        (
            r"
            (async function() {
                return Promise.resolve(bar);
            });
        ",
            None,
        ),
        (
            r"
            async function * foo() {
                return Promise.resolve(bar);
            }
        ",
            None,
        ),
        (
            r"
            (async function*() {
                return Promise.resolve(bar);
            });
        ",
            None,
        ),
        // Async function returning Promise.reject
        (r"async () => Promise.reject(bar);", None),
        (
            r"
            async () => {
                return Promise.reject(bar);
            };
        ",
            None,
        ),
        (
            r"
            async function foo() {
                return Promise.reject(bar);
            }
        ",
            None,
        ),
        (
            r"
            (async function() {
                return Promise.reject(bar);
            });
        ",
            None,
        ),
        (
            r"
            async function * foo() {
                return Promise.reject(bar);
            }
        ",
            None,
        ),
        (
            r"
            (async function*() {
                return Promise.reject(bar);
            });
        ",
            None,
        ),
        // Async generator yielding Promise.resolve
        (
            r"
                async function * foo() {
                    yield Promise.resolve(bar);
                }
            ",
            None,
        ),
        (
            r"
                (async function * () {
                    yield Promise.resolve(bar);
                });
                ",
            None,
        ),
        (
            // Async generator yielding Promise.reject
            r"
                async function * foo() {
                    yield Promise.reject(bar);
                }
                ",
            None,
        ),
        (
            r"
                (async function * () {
                    yield Promise.reject(bar);
                });
                ",
            None,
        ),
        (r"async () => Promise.resolve();", None),
        (
            r"
                async function foo() {
                    return Promise.resolve();
                }
                ",
            None,
        ),
        (r"async () => Promise.reject();", None),
        (
            r"
                async function foo() {
                    return Promise.reject();
                }
                ",
            None,
        ),
        (
            r"
                async function * foo() {
                    yield Promise.resolve();
                }
                ",
            None,
        ),
        // Multiple arguments
        (r"async () => Promise.resolve(bar, baz);", None),
        (r"async () => Promise.reject(bar, baz);", None),
        // Sequence expressions
        (
            r"async
                async function * foo() {
                    yield Promise.resolve((bar, baz));
                }
        ",
            None,
        ),
        (r"async () => Promise.resolve((bar, baz))", None),
        // Arrow function returning an object
        (r"async () => Promise.resolve({})", None),
        // Try statements
        (
            r"
                async function foo() {
                    try {
                        return Promise.resolve(1);
                    } catch {}
                }
        ",
            None,
        ),
        (
            r"
                async function foo() {
                    try {
                        return Promise.reject(1);
                    } catch {}
                }
                ",
            None,
        ),
        // Spread arguments
        (r"async () => Promise.resolve(...bar);", None),
        (r"async () => Promise.reject(...bar);", None),
        // Yield not in an ExpressionStatement
        (
            r"
        async function * foo() {
            const baz = yield Promise.resolve(bar);
        }
        ",
            None,
        ),
        (
            r"
        async function * foo() {
            const baz = yield Promise.reject(bar);
        }
        ",
            None,
        ),
        // Parenthesized Promise.resolve/reject
        (r"async () => (Promise.resolve(bar));", None),
        (r"async () => (Promise.reject(bar));", None),
        (r"async () => ((Promise.reject(bar)));", None),
        (
            r"
            async function * foo() {
                 (yield Promise.reject(bar));
             }
        ",
            None,
        ),
        (
            r"
            async function * foo() {
                 ((yield Promise.reject(bar)));
             }
        ",
            None,
        ),
        (r"promise.then(() => Promise.resolve(bar))", None),
        (r"promise.then(() => { return Promise.resolve(bar); })", None),
        (r"promise.then(async () => Promise.reject(bar))", None),
        (r"promise.then(async () => { return Promise.reject(bar); })", None),
        (r"promise.catch(() => Promise.resolve(bar))", None),
        (r"promise.catch(() => { return Promise.resolve(bar); })", None),
        (r"promise.catch(async () => Promise.reject(bar))", None),
        (r"promise.catch(async () => { return Promise.reject(bar); })", None),
        (r"promise.finally(() => Promise.resolve(bar))", None),
        (r"promise.finally(() => { return Promise.resolve(bar); })", None),
        (r"promise.finally(async () => Promise.reject(bar))", None),
        (r"promise.finally(async () => { return Promise.reject(bar); })", None),
        (r"promise.then(() => {}, () => Promise.resolve(bar))", None),
        (r"promise.then(() => Promise.resolve(bar), () => Promise.resolve(baz))", None),
        (r"promise.then(() => {}, () => { return Promise.resolve(bar); })", None),
        (r"promise.then(() => {}, async () => Promise.reject(bar))", None),
        (r"promise.then(() => {}, async () => { return Promise.reject(bar); })", None),
        (r"doThing().then(function() { return Promise.resolve(4) })", None),
        (r"doThing().then(null, function() { return Promise.resolve(4) })", None),
        (r"doThing().catch(function() { return Promise.resolve(4) })", None),
        (r"doThing().then(function() { return Promise.reject(4) })", None),
        (r"doThing().then(null, function() { return Promise.reject(4) })", None),
        (r"doThing().catch(function() { return Promise.reject(4) })", None),
        (
            r#"doThing().then(function(x) { if (x>1) { return Promise.resolve(4) } else { throw "bad" } })"#,
            None,
        ),
        (r"doThing().then(function(x) { if (x>1) { return Promise.reject(4) } })", None),
        (
            r"doThing().then(null, function() { if (true && false) { return Promise.resolve() } })",
            None,
        ),
        (
            r"doThing().catch(function(x) {if (x) { return Promise.resolve(4) } else { return Promise.reject() } })",
            None,
        ),
        (
            "
                          fn(function() {
                            doThing().then(function() {
                              return Promise.resolve(4)
                            })
                            return
                          })",
            None,
        ),
        (
            "
                          fn(function() {
                            doThing().then(function nm() {
                              return Promise.resolve(4)
                            })
                            return
                          })",
            None,
        ),
        (
            "
                          fn(function() {
                            fn2(function() {
                              doThing().then(function() {
                                return Promise.resolve(4)
                              })
                            })
                          })",
            None,
        ),
        (
            "
                          fn(function() {
                            fn2(function() {
                              doThing().then(function() {
                                fn3(function() {
                                  return Promise.resolve(4)
                                })
                                return Promise.resolve(4)
                              })
                            })
                          })",
            None,
        ),
        (
            "
                          const o = {
                            fn: function() {
                              return doThing().then(function() {
                                return Promise.resolve(5);
                              });
                            },
                          }
                          ",
            None,
        ),
        (
            "
                          fn(
                            doThing().then(function() {
                              return Promise.resolve(5);
                            })
                          );
                          ",
            None,
        ),
        (r"doThing().then((function() { return Promise.resolve(4) }).bind(this))", None),
        (r"doThing().then((function() { return Promise.resolve(4) }).bind(this).bind(this))", None),
        (r"doThing().then(() => { return Promise.resolve(4) })", None),
        (
            "
                          function a () {
                            return p.then(function(val) {
                              return Promise.resolve(val * 4)
                            })
                          }
                          ",
            None,
        ),
        (r"doThing().then(() => Promise.resolve(4))", None),
        (r"doThing().then(() => Promise.reject(4))", None),
    ];

    let fix = vec![
        (
            r"
                const main = async foo => {
                    if (foo > 4) {
                        return Promise.reject(new Error('🤪'));
                    }

                    return Promise.resolve(result);
                };
        ",
            r"
                const main = async foo => {
                    if (foo > 4) {
                        throw new Error('🤪');
                    }

                    return result;
                };
        ",
            None,
        ),
        // Async function returning Promise.resolve
        ("async () => Promise.resolve(bar);", "async () => bar;", None),
        (
            r"
                async () => {
                    return Promise.resolve(bar);
                };
        ",
            r"
                async () => {
                    return bar;
                };
        ",
            None,
        ),
        (
            r"
                async function foo() {
                    return Promise.resolve(bar);
                }
        ",
            r"
                async function foo() {
                    return bar;
                }
        ",
            None,
        ),
        (
            r"
                (async function() {
                    return Promise.resolve(bar);
                });
        ",
            r"
                (async function() {
                    return bar;
                });
        ",
            None,
        ),
        (
            r"
                async function * foo() {
                    return Promise.resolve(bar);
                }
        ",
            r"
                async function * foo() {
                    return bar;
                }
        ",
            None,
        ),
        (
            r"
                (async function*() {
                    return Promise.resolve(bar);
                });
        ",
            r"
                (async function*() {
                    return bar;
                });
        ",
            None,
        ),
        // Async function returning Promise.reject
        ("async () => Promise.reject(bar);", "async () => { throw bar; };", None),
        (
            r"
                async () => {
                    return Promise.reject(bar);
                };
        ",
            r"
                async () => {
                    throw bar;
                };
        ",
            None,
        ),
        (
            r"
                async function foo() {
                    return Promise.reject(bar);
                }
        ",
            r"
                async function foo() {
                    throw bar;
                }
        ",
            None,
        ),
        (
            r"
                (async function() {
                    return Promise.reject(bar);
                });
        ",
            r"
                (async function() {
                    throw bar;
                });
        ",
            None,
        ),
        (
            r"
                async function * foo() {
                    return Promise.reject(bar);
                }
        ",
            r"
                async function * foo() {
                    throw bar;
                }
        ",
            None,
        ),
        (
            r"
                (async function*() {
                    return Promise.reject(bar);
                });
        ",
            r"
                (async function*() {
                    throw bar;
                });
        ",
            None,
        ),
        // Async generator yielding Promise.resolve
        (
            r"
                async function * foo() {
                    yield Promise.resolve(bar);
                }
        ",
            r"
                async function * foo() {
                    yield bar;
                }
        ",
            None,
        ),
        (
            r"
                (async function * () {
                    yield Promise.resolve(bar);
                });
        ",
            r"
                (async function * () {
                    yield bar;
                });
        ",
            None,
        ),
        // Async generator yielding Promise.reject
        (
            r"
                async function * foo() {
                    yield Promise.reject(bar);
                }
        ",
            r"
                async function * foo() {
                    throw bar;
                }
        ",
            None,
        ),
        (
            r"
                (async function * () {
                    yield Promise.reject(bar);
                });
        ",
            r"
                (async function * () {
                    throw bar;
                });
        ",
            None,
        ),
        // No arguments
        (r"async () => Promise.resolve();", r"async () => {};", None),
        (
            r"
            async function foo() {
                return Promise.resolve();
            }
            ",
            r"
            async function foo() {
                return;
            }
            ",
            None,
        ),
        (r"async () => Promise.reject();", r"async () => { throw undefined; };", None),
        (
            r"
            async function foo() {
                return Promise.reject();
            }
            ",
            r"
            async function foo() {
                throw undefined;
            }
            ",
            None,
        ),
        (
            r"
            async function * foo() {
                yield Promise.resolve();
            }
            ",
            r"
            async function * foo() {
                yield;
            }
            ",
            None,
        ),
        // Sequence expressions
        (
            r"
            async function * foo() {
                yield Promise.resolve((bar, baz));
            }
            ",
            r"
            async function * foo() {
                yield (bar, baz);
            }
            ",
            None,
        ),
        (r"async () => Promise.resolve((bar, baz))", r"async () => (bar, baz)", None),
        // Arrow function returning an object
        (r"async () => Promise.resolve({})", r"async () => ({})", None),
        (
            r"async () => Promise.resolve({ ok: true } as object)",
            r"async () => ({ ok: true } as object)",
            None,
        ),
        (
            r"async () => Promise.resolve({ ok: true } satisfies object)",
            r"async () => ({ ok: true } satisfies object)",
            None,
        ),
        (r"async () => Promise.resolve({value: 1}.value)", r"async () => ({value: 1}.value)", None),
        (r"async () => Promise.resolve({} || fallback)", r"async () => ({} || fallback)", None),
        (
            r"async () => Promise.resolve(({value: 1}.value))",
            r"async () => ({value: 1}.value)",
            None,
        ),
        (r"async () => Promise.resolve(foo = bar)", r"async () => (foo = bar)", None),
        (
            r#"for (const getValue = async () => Promise.resolve("key" in object);;) {}"#,
            r#"for (const getValue = async () => ("key" in object);;) {}"#,
            None,
        ),
        (
            r"async function foo() { return Promise.resolve({}); }",
            r"async function foo() { return {}; }",
            None,
        ),
        (
            r"async function foo() { return Promise.resolve({ ok: true } as object); }",
            r"async function foo() { return { ok: true } as object; }",
            None,
        ),
        (
            r"async function * foo() { yield Promise.resolve({}); }",
            r"async function * foo() { yield {}; }",
            None,
        ),
        // Try statements
        (
            r"
            async function foo() {
                try {
                    return Promise.resolve(1);
                } catch {}
            }
            ",
            r"
            async function foo() {
                try {
                    return 1;
                } catch {}
            }
            ",
            None,
        ),
        // Try statements reject case: don't change
        (
            r"
            async function foo() {
                try {
                    return Promise.reject(1);
                } catch {}
            }
            ",
            r"
            async function foo() {
                try {
                    return Promise.reject(1);
                } catch {}
            }
            ",
            None,
        ),
        // Spread arguments can not modify the original array
        (r"async () => Promise.resolve(...bar);", r"async () => Promise.resolve(...bar);", None),
        (r"async () => Promise.reject(...bar);", r"async () => Promise.reject(...bar);", None),
        // Yield not in an ExpressionStatement
        (
            r"
            async function * foo() {
                const baz = yield Promise.resolve(bar);
            }
            ",
            r"
            async function * foo() {
                const baz = yield bar;
            }
            ",
            None,
        ),
        // Yield reject not in an ExpressionStatement not modify
        (
            r"
            async function * foo() {
                const baz = yield Promise.reject(bar);
            }
            ",
            r"
            async function * foo() {
                const baz = yield Promise.reject(bar);
            }
            ",
            None,
        ),
        // Parenthesized Promise.resolve/reject
        (r"async () => (Promise.resolve(bar));", r"async () => (bar);", None),
        (r"async () => (Promise.reject(bar));", r"async () => { throw bar; };", None),
        (r"async () => ((Promise.reject(bar)));", r"async () => { throw bar; };", None),
        (
            r"
            async function * foo() {
                (yield Promise.reject(bar));
            }
            ",
            r"
            async function * foo() {
                throw bar;
            }
            ",
            None,
        ),
        (
            r"
            async function * foo() {
                ((yield Promise.reject(bar)));
            }
            ",
            r"
            async function * foo() {
                throw bar;
            }
            ",
            None,
        ),
        // Promise#then/catch/finally callbacks returning Promise.resolve/reject
        (
            r"promise.then(() => {}, () => Promise.resolve(bar))",
            r"promise.then(() => {}, () => bar)",
            None,
        ),
        (
            r"promise.then(() => Promise.resolve(bar), () => Promise.resolve(baz))",
            r"promise.then(() => bar, () => baz)",
            None,
        ),
        (
            r"promise.then(() => {}, () => { return Promise.resolve(bar); })",
            r"promise.then(() => {}, () => { return bar; })",
            None,
        ),
        (
            r"promise.then(() => {}, async () => Promise.reject(bar))",
            r"promise.then(() => {}, async () => { throw bar; })",
            None,
        ),
        (
            r"promise.then(() => {}, async () => { return Promise.reject(bar); })",
            r"promise.then(() => {}, async () => { throw bar; })",
            None,
        ),
        (
            r"promise.then(() => {}, async () => { return Promise.reject(bar); })",
            r"promise.then(() => {}, async () => { throw bar; })",
            None,
        ),
        (
            r"async function* foo() { (yield Promise.reject(bar)); }",
            r"async function* foo() { throw bar; }",
            None,
        ),
        (
            r"async function* foo() { const x = (yield Promise.reject(bar)); }",
            r"async function* foo() { const x = (yield Promise.reject(bar)); }",
            None,
        ),
        (
            r"async function* foo() { foo((yield Promise.reject(bar))); }",
            r"async function* foo() { foo((yield Promise.reject(bar))); }",
            None,
        ),
        (
            r"async function* foo() { void (yield Promise.reject(bar)); }",
            r"async function* foo() { void (yield Promise.reject(bar)); }",
            None,
        ),
    ];

    Tester::new(
        NoUselessPromiseResolveReject::NAME,
        NoUselessPromiseResolveReject::PLUGIN,
        pass,
        fail,
    )
    .expect_fix(fix)
    .test_and_snapshot();
}
