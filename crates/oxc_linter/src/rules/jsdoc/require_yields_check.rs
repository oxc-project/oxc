use std::ops::Deref;

use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        ArrowFunctionExpression, Class, Expression, Function, FunctionBody, FunctionType,
        MethodDefinitionKind, Statement, StaticBlock, VariableDeclarator, YieldExpression,
    },
};
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{JSDoc, JSDocTag, ScopeFlags};
use oxc_span::Span;

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{get_function_nearest_jsdoc_node, should_ignore_as_internal, should_ignore_as_private},
};

/// <https://github.com/gajus/eslint-plugin-jsdoc/blob/v65.0.1/src/rules/requireYieldsCheck.js>
const VOIDING_TAG_NAMES: [&str; 5] = ["abstract", "virtual", "class", "constructor", "interface"];

fn yields_present_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration present but yield expression not available in function."
    ))
    .with_label(span)
}

fn yields_present_with_return_value_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration present but yield expression with return value not available in function."
    ))
    .with_label(span)
}

fn yields_never_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration set with \"never\" but yield expression is present in function."
    ))
    .with_label(span)
}

fn yields_never_with_return_value_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration set with \"never\" but yield expression with return value is present in function."
    ))
    .with_label(span)
}

fn yields_duplicate_diagnostic(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Found more than one @{tag_name} declaration.")).with_label(span)
}

fn blocked_tag_diagnostic(message: String, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message).with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct RequireYieldsCheck(Box<RequireYieldsCheckConfig>);

impl Deref for RequireYieldsCheck {
    type Target = RequireYieldsCheckConfig;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct RequireYieldsCheckConfig {
    /// Report `@yields`/`@next` on any non-generator function, without checking the body.
    check_generators_only: bool,
    /// Also check `@next` tags against `yield` expressions whose result is used.
    next: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Ensures that if a `@yields` is present that a `yield` (or `yield` with a value)
    /// is present in the function body (or that if a `@next` is present that there is
    /// a yield with a return value present).
    ///
    /// Will also report if multiple `@yields` or `@next` tags are present.
    ///
    /// ### Why is this bad?
    ///
    /// Documented yields that the function body does not back up are misleading.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /**
    ///  * @yields {string}
    ///  */
    /// function* noYield() {}
    ///
    /// /**
    ///  * @yields {never}
    ///  */
    /// function* neverYields() {
    ///   yield 'a';
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /**
    ///  * @yields {string}
    ///  */
    /// function* ok() {
    ///   yield 'a';
    /// }
    /// ```
    RequireYieldsCheck,
    jsdoc,
    correctness,
    recommended,
    config = RequireYieldsCheckConfig,
    version = "1.97.0",
    short_description =
        "Requires that documented `@yields`/`@next` tags are backed by the function body.",
);

impl Rule for RequireYieldsCheck {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let (body, generator) = match node.kind() {
            AstKind::Function(func) => {
                if func.r#type == FunctionType::TSDeclareFunction {
                    return;
                }
                (func.body.as_deref(), func.generator)
            }
            // Arrow functions cannot be generators, so there is no body to check.
            AstKind::ArrowFunctionExpression(_) => (None, false),
            _ => return,
        };

        // Class constructors never yield.
        if is_constructor(node, ctx) {
            return;
        }

        let settings = &ctx.settings().jsdoc;

        // Methods of a class whose JSDoc has `@interface` are exempt.
        if class_has_tag(node, ctx, "interface") {
            return;
        }

        let Some(jsdoc_node) = get_function_nearest_jsdoc_node(node, ctx) else {
            return;
        };
        let Some(jsdocs) = ctx.jsdoc().get_all_by_node(ctx.nodes(), jsdoc_node) else {
            return;
        };

        let (has_yield_value, has_yield_return_value) = if generator {
            body.map_or((false, false), |body| find_yield_usage(body, ctx))
        } else {
            (false, false)
        };

        for jsdoc in jsdocs {
            if should_ignore_as_private(jsdoc, settings)
                || should_ignore_as_internal(jsdoc, settings)
                // An abstract function is by definition incomplete, so it is perfectly fine
                // if a yield is documented but not present within the function.
                || jsdoc.tags().iter().any(|tag| {
                    VOIDING_TAG_NAMES.contains(&tag.kind.parsed())
                })
            {
                continue;
            }

            self.check_tag(jsdoc, "yields", false, generator, has_yield_value, ctx);
            if self.next {
                self.check_tag(jsdoc, "next", true, generator, has_yield_return_value, ctx);
            }
        }
    }
}

impl RequireYieldsCheck {
    /// Compare a documented tag against the function body.
    ///
    /// `check_next` selects the `@next` semantics: the check is against a `yield`
    /// expression whose result initializes a variable rather than against a plain
    /// `yield` with a value.
    fn check_tag<'a>(
        &self,
        jsdoc: &JSDoc<'a>,
        tag_name: &str,
        check_next: bool,
        generator: bool,
        has_yield: bool,
        ctx: &LintContext<'a>,
    ) {
        let settings = &ctx.settings().jsdoc;
        let span = jsdoc.comment_span();

        // A tag blocked by `tagNamePreference` is reported as unexpected,
        // and no further checks are made for it.
        if settings.check_blocked_tag_name(tag_name).is_some() {
            if let Some(tag) = jsdoc.tags().iter().find(|tag| tag.kind.parsed() == tag_name) {
                let message = settings
                    .blocked_tag_custom_message(tag_name)
                    .map_or_else(|| format!("Unexpected tag `@{tag_name}`"), ToString::to_string);
                ctx.diagnostic(blocked_tag_diagnostic(message, tag.kind.span));
            }
            return;
        }

        let preferred_tag_name = settings.resolve_tag_name(tag_name);
        let tags: Vec<&JSDocTag<'a>> =
            jsdoc.tags().iter().filter(|tag| tag.kind.parsed() == preferred_tag_name).collect();
        let Some(tag) = tags.first().copied() else {
            return;
        };
        if tags.len() > 1 {
            ctx.diagnostic(yields_duplicate_diagnostic(preferred_tag_name, span));
            return;
        }

        let tag_type = tag.r#type().map(|tag_type| tag_type.parsed());

        if tag_type == Some("never") {
            if has_yield {
                let diagnostic = if check_next {
                    yields_never_with_return_value_diagnostic(preferred_tag_name, span)
                } else {
                    yields_never_diagnostic(preferred_tag_name, span)
                };
                ctx.diagnostic(diagnostic);
            }
            return;
        }

        // Any non-generator function is reported without checking the body.
        if self.check_generators_only && !generator {
            let diagnostic = if check_next {
                yields_present_with_return_value_diagnostic(preferred_tag_name, span)
            } else {
                yields_present_diagnostic(preferred_tag_name, span)
            };
            ctx.diagnostic(diagnostic);
            return;
        }

        // A tag type that may be `undefined` does not need to be backed by the body.
        if !may_be_undefined_type(tag_type) && !has_yield {
            let diagnostic = if check_next {
                yields_present_with_return_value_diagnostic(preferred_tag_name, span)
            } else {
                yields_present_diagnostic(preferred_tag_name, span)
            };
            ctx.diagnostic(diagnostic);
        }
    }
}

/// Check if the tag type may be `undefined`: `undefined`, `void`, `*`, `any`,
/// or a top-level union containing `undefined` or `void`.
///
/// A missing type is treated as a defined type.
fn may_be_undefined_type(tag_type: Option<&str>) -> bool {
    let Some(tag_type) = tag_type else {
        return false;
    };
    if matches!(tag_type, "undefined" | "void" | "*" | "any") {
        return true;
    }

    // We do not traverse deeply as it could be, e.g., `Promise<void>`
    split_top_level_union(tag_type).any(|part| matches!(part, "undefined" | "void"))
}

/// Split a JSDoc type expression on top-level `|`, respecting braces, angle
/// brackets, parentheses, brackets, and string literals.
fn split_top_level_union(tag_type: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0usize;
    let mut in_string = false;

    tag_type
        .split(move |ch| {
            if in_string {
                if ch == '"' {
                    in_string = false;
                }
                return false;
            }
            match ch {
                '"' => {
                    in_string = true;
                    false
                }
                '{' | '<' | '(' | '[' => {
                    depth += 1;
                    false
                }
                '}' | '>' | ')' | ']' => {
                    depth = depth.saturating_sub(1);
                    false
                }
                '|' => depth == 0,
                _ => false,
            }
        })
        .map(str::trim)
}

/// Whether `node` is the value of a class constructor method.
fn is_constructor(node: &AstNode<'_>, ctx: &LintContext<'_>) -> bool {
    matches!(
        ctx.nodes().parent_node(node.id()).kind(),
        AstKind::MethodDefinition(method_definition)
            if method_definition.kind == MethodDefinitionKind::Constructor
    )
}

/// Whether the nearest enclosing class documents the given tag.
fn class_has_tag(node: &AstNode<'_>, ctx: &LintContext<'_>, tag_name: &str) -> bool {
    let mut current_node = ctx.nodes().parent_node(node.id());
    loop {
        let AstKind::Class(_) = current_node.kind() else {
            if matches!(current_node.kind(), AstKind::Program(_)) {
                return false;
            }
            current_node = ctx.nodes().parent_node(current_node.id());
            continue;
        };

        let Some(jsdocs) = ctx.jsdoc().get_all_by_node(ctx.nodes(), current_node) else {
            return false;
        };
        return jsdocs
            .iter()
            .any(|jsdoc| jsdoc.tags().iter().any(|tag| tag.kind.parsed() == tag_name));
    }
}

/// The function body is scanned in one pass for:
/// - a `yield` expression with a value, e.g. `yield 'a';`
/// - a `yield` expression whose result initializes a variable, e.g. `const value = yield;`
///
/// `yield` expressions inside nested functions, static blocks, or classes do not count.
#[derive(Default)]
struct YieldUsageFinder {
    has_yield_value: bool,
    has_yield_return_value: bool,
}

impl YieldUsageFinder {
    fn done(&self) -> bool {
        self.has_yield_value && self.has_yield_return_value
    }
}

impl<'a> VisitJs<'a> for YieldUsageFinder {
    fn visit_yield_expression(&mut self, expr: &YieldExpression<'a>) {
        // A bare `yield;` does not count.
        self.has_yield_value |= expr.argument.is_some();
    }

    fn visit_variable_declarator(&mut self, decl: &VariableDeclarator<'a>) {
        // Only a `yield` whose result initializes a variable counts,
        // as in `const value = yield;`
        if matches!(&decl.init, Some(Expression::YieldExpression(_))) {
            self.has_yield_return_value = true;
        }
        walk_js::walk_variable_declarator(self, decl);
    }

    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        if !self.done() {
            walk_js::walk_statement(self, stmt);
        }
    }

    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if !self.done() {
            walk_js::walk_expression(self, expr);
        }
    }

    fn visit_function(&mut self, _func: &Function<'a>, _flags: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _expr: &ArrowFunctionExpression<'a>) {}

    fn visit_static_block(&mut self, _block: &StaticBlock<'a>) {}

    fn visit_class(&mut self, _class: &Class<'a>) {}
}

fn find_yield_usage(body: &FunctionBody<'_>, ctx: &LintContext<'_>) -> (bool, bool) {
    if body.statements.is_empty() || !ctx.source_range(body.span).contains("yield") {
        return (false, false);
    }

    let mut finder = YieldUsageFinder::default();
    finder.visit_function_body(body);
    (finder.has_yield_value, finder.has_yield_return_value)
}
#[test]
fn test() {
    use crate::tester::Tester;
    use serde_json::json;

    let pass = vec![
        (
            "
            /**
             * @yields {string}
             */
            function* quux() {
                yield 'a';
            }
        ",
            None,
        ),
        (
            "
            /**
             * @yields {string}
             */
            function* quux() {
                const [value] = yield 'a';
            }
        ",
            None,
        ),
        // A tag type that may be `undefined` does not need to be backed by the body
        (
            "
            /**
             * @yields {undefined}
             */
            function* quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields {void}
             */
            function* quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields {*}
             */
            function* quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields {any}
             */
            function* quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields {string|undefined}
             */
            function* quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields {string|void}
             */
            function* quux() {}
        ",
            None,
        ),
        // `@yields {never}` with no yielded value
        (
            "
            /**
             * @yields {never}
             */
            function* quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields {never}
             */
            function* quux() {
                yield;
            }
        ",
            None,
        ),
        (
            "
            /**
             * @yields {never}
             */
            function* quux() {
                function* inner() {
                    yield 'a';
                }
            }
        ",
            None,
        ),
        // Functions with voiding tags are exempt
        (
            "
            /**
             * @yields {string}
             * @abstract
             */
            function* quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields {string}
             * @virtual
             */
            function* quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields {string}
             * @class
             */
            function* quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields {string}
             * @constructor
             */
            function* quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields {string}
             * @interface
             */
            function* quux() {}
        ",
            None,
        ),
        // Class constructors are exempt
        (
            "
            class Foo {
                /**
                 * @yields {string}
                 */
                constructor() {}
            }
        ",
            None,
        ),
        // Methods of a class whose JSDoc has `@interface` are exempt
        (
            "
            /**
             * @interface
             */
            class Foo {
                /**
                 * @yields {string}
                 */
                *method() {}
            }
        ",
            None,
        ),
        // `@next` is only checked with the `next` option
        (
            "
            /**
             * @next {string}
             */
            function* quux() {
                yield 'a';
            }
        ",
            None,
        ),
        (
            "
                /**
                 * @yields {string}
                 * @next {string}
                 */
                function* quux() {
                    const value = yield 'a';
                }
            ",
            Some(json!([{ "next": true }])),
        ),
        (
            "
                /**
                 * @next {string}
                 */
                function* quux() {
                    const value = yield 'a';
                }
            ",
            Some(json!([{ "next": true }])),
        ),
        (
            "
                /**
                 * @next {string}
                 */
                function* quux() {
                    const value = yield;
                }
            ",
            Some(json!([{ "next": true }])),
        ),
        (
            "
                /**
                 * @next {never}
                 */
                function* quux() {
                    yield 'a';
                }
            ",
            Some(json!([{ "next": true }])),
        ),
        (
            "
                /**
                 * @next {undefined}
                 */
                function* quux() {}
            ",
            Some(json!([{ "next": true }])),
        ),
        // No JSDoc, no report
        ("function* quux() {}", None),
        // Function expressions
        (
            "
            /**
             * @yields {string}
             */
            const quux = function* () {
                yield 'a';
            };
        ",
            None,
        ),
    ];

    let fail = vec![
        (
            "
            /**
             * @yields {string}
             */
            function* quux() {}
        ",
            None,
        ),
        // A bare `yield;` does not count
        (
            "
            /**
             * @yields {string}
             */
            function* quux() {
                yield;
            }
        ",
            None,
        ),
        // A missing type is treated as a defined type, and a bare `yield;` does not count
        (
            "
                /**
                 * @yields
                 */
                function* quux() {
                    yield;
                }
            ",
            None,
        ),
        // A `yield` with no value does not count, even if its result is used
        (
            "
            /**
             * @yields {string}
             */
            function* quux() {
                const value = yield;
            }
        ",
            None,
        ),
        // A `yield` inside a nested generator does not count
        (
            "
            /**
             * @yields {string}
             */
            function* quux() {
                function* inner() {
                    yield 'a';
                }
            }
        ",
            None,
        ),
        (
            "
            /**
             * @yields {string}
             */
            function* quux() {
                const inner = function* () {
                    yield 'a';
                };
            }
        ",
            None,
        ),
        (
            "
            /**
             * @yields {string}
             */
            function* quux() {
                const inner = () => [yield 'a'];
            }
        ",
            None,
        ),
        // A `yield` inside a nested class does not count
        (
            "
            /**
             * @yields {string}
             */
            function* quux() {
                class Foo {
                    *method() {
                        yield 'a';
                    }
                }
            }
        ",
            None,
        ),
        // A nested type is not `undefined`
        (
            "
            /**
             * @yields {Promise<void>}
             */
            function* quux() {}
        ",
            None,
        ),
        // A union without `undefined` or `void` is not `undefined`
        (
            "
            /**
             * @yields {string|number}
             */
            function* quux() {}
        ",
            None,
        ),
        // A missing type is treated as a defined type
        (
            "
            /**
             * @yields
             */
            function* quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields Foo.
             */
            function* quux() {}
        ",
            None,
        ),
        // Non-generator functions are also checked
        (
            "
            /**
             * @yields {string}
             */
            function quux() {}
        ",
            None,
        ),
        (
            "
            /**
             * @yields {string}
             */
            const quux = () => {};
        ",
            None,
        ),
        (
            "
            /**
             * @yields {never}
             */
            function* quux() {
                yield 'a';
            }
        ",
            None,
        ),
        // More than one `@yields` declaration
        (
            "
            /**
             * @yields {string}
             * @yields {number}
             */
            function* quux() {
                yield 'a';
            }
        ",
            None,
        ),
        // A destructured `yield` still yields a value
        (
            "
            /**
             * @yields {never}
             */
            function* quux() {
                const [value] = yield 'a';
            }
        ",
            None,
        ),
        // A `yield` whose result is destructured counts as having a return value
        (
            "
                /**
                 * @next {never}
                 */
                function* quux() {
                    const [value] = yield 'a';
                }
            ",
            Some(json!([{ "next": true }])),
        ),
        // `checkGeneratorsOnly` reports any non-generator function with the tag
        (
            "
                /**
                 * @yields {string}
                 */
                const quux = () => {};
            ",
            Some(json!([{ "checkGeneratorsOnly": true }])),
        ),
        (
            "
                /**
                 * @yields {undefined}
                 */
                const quux = () => {};
            ",
            Some(json!([{ "checkGeneratorsOnly": true }])),
        ),
        (
            "
                /**
                 * @next {string}
                 */
                function* quux() {
                    yield 'a';
                }
            ",
            Some(json!([{ "next": true }])),
        ),
        // A `yield` whose result is only used in a sequence expression does not count
        (
            "
                /**
                 * @next {string}
                 */
                function* quux() {
                    const value = (0, yield);
                }
            ",
            Some(json!([{ "next": true }])),
        ),
        (
            "
                /**
                 * @next {never}
                 */
                function* quux() {
                    const value = yield 'a';
                }
            ",
            Some(json!([{ "next": true }])),
        ),
        (
            "
                /**
                 * @next {string}
                 * @next {number}
                 */
                function* quux() {
                    const value = yield 'a';
                }
            ",
            Some(json!([{ "next": true }])),
        ),
        // A `yield` whose result initializes a variable in a nested function does not count
        (
            "
                /**
                 * @next {string}
                 */
                function* quux() {
                    function* inner() {
                        const value = yield;
                    }
                }
            ",
            Some(json!([{ "next": true }])),
        ),
    ];

    Tester::new(RequireYieldsCheck::NAME, RequireYieldsCheck::PLUGIN, pass, fail)
        .test_and_snapshot();
}
