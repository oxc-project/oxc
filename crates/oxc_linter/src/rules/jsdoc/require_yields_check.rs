use std::{borrow::Cow, ops::Deref};

use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        ArrowFunctionExpression, Class, Expression, Function, FunctionBody, MethodDefinitionKind,
        Statement, StaticBlock, VariableDeclarator, YieldExpression,
    },
};
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{JSDoc, ScopeFlags};
use oxc_span::Span;

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{get_function_nearest_jsdoc_node, should_ignore_as_internal, should_ignore_as_private},
};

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

fn blocked_tag_diagnostic(message: Cow<'_, str>, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message.into_owned()).with_label(span)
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
    version = "next",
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
                if func.is_typescript_syntax() {
                    return;
                }
                (func.body.as_deref(), func.generator)
            }
            AstKind::ArrowFunctionExpression(_) => (None, false),
            _ => return,
        };

        if is_constructor(node, ctx) {
            return;
        }

        let Some(jsdoc_node) = get_function_nearest_jsdoc_node(node, ctx) else {
            return;
        };
        let Some(jsdoc) = ctx.jsdoc().get_one_by_node(ctx.nodes(), jsdoc_node) else {
            return;
        };

        let settings = &ctx.settings().jsdoc;
        if should_ignore_as_private(jsdoc, settings)
            || should_ignore_as_internal(jsdoc, settings)
            || jsdoc.tags().iter().any(|tag| VOIDING_TAG_NAMES.contains(&tag.kind.parsed()))
            || class_has_tag(node, ctx, "interface")
        {
            return;
        }

        let mut yield_usage = None;
        let mut get_yield_usage = |check_next: bool| {
            let usage = *yield_usage.get_or_insert_with(|| {
                if generator {
                    body.map_or((false, false), |body| find_yield_usage(body, self.next, ctx))
                } else {
                    (false, false)
                }
            });
            if check_next { usage.1 } else { usage.0 }
        };

        self.check_tag(jsdoc, "yields", false, generator, &mut get_yield_usage, ctx);
        if self.next {
            self.check_tag(jsdoc, "next", true, generator, &mut get_yield_usage, ctx);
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
        has_yield: &mut impl FnMut(bool) -> bool,
        ctx: &LintContext<'a>,
    ) {
        let settings = &ctx.settings().jsdoc;
        let span = jsdoc.comment_span();

        if let Some(reason) = settings.check_blocked_tag_name(tag_name) {
            if let Some(tag) = jsdoc.tags().iter().find(|tag| tag.kind.parsed() == tag_name) {
                ctx.diagnostic(blocked_tag_diagnostic(reason, tag.kind.span));
            }
            return;
        }

        let preferred_tag_name = settings.resolve_tag_name(tag_name);
        let mut tags = jsdoc.tags().iter().filter(|tag| tag.kind.parsed() == preferred_tag_name);
        let Some(tag) = tags.next() else {
            return;
        };
        if tags.next().is_some() {
            ctx.diagnostic(yields_duplicate_diagnostic(preferred_tag_name, span));
            return;
        }

        let tag_type = tag.r#type().map(|tag_type| tag_type.parsed());

        if tag_type == Some("never") {
            if has_yield(check_next) {
                let diagnostic = if check_next {
                    yields_never_with_return_value_diagnostic(preferred_tag_name, span)
                } else {
                    yields_never_diagnostic(preferred_tag_name, span)
                };
                ctx.diagnostic(diagnostic);
            }
            return;
        }

        if self.check_generators_only && !generator {
            let diagnostic = if check_next {
                yields_present_with_return_value_diagnostic(preferred_tag_name, span)
            } else {
                yields_present_diagnostic(preferred_tag_name, span)
            };
            ctx.diagnostic(diagnostic);
            return;
        }

        if !may_be_undefined_type(tag_type) && !has_yield(check_next) {
            let diagnostic = if check_next {
                yields_present_with_return_value_diagnostic(preferred_tag_name, span)
            } else {
                yields_present_diagnostic(preferred_tag_name, span)
            };
            ctx.diagnostic(diagnostic);
        }
    }
}

/// <https://github.com/gajus/eslint-plugin-jsdoc/blob/v65.0.1/src/rules/requireYieldsCheck.js>
const VOIDING_TAG_NAMES: [&str; 5] = ["abstract", "virtual", "class", "constructor", "interface"];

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

    split_top_level_union(tag_type).any(|part| matches!(part, "undefined" | "void"))
}

/// Split a JSDoc type expression on top-level `|`, respecting braces, angle
/// brackets, parentheses, brackets, and string literals.
fn split_top_level_union(tag_type: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0usize;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut in_top_level_arrow = false;
    let mut prev = '\0';

    tag_type
        .split(move |ch| {
            let prev_ch = prev;
            prev = ch;

            if let Some(open_quote) = quote {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == open_quote {
                    quote = None;
                }
                return false;
            }
            match ch {
                '"' | '\'' | '`' => {
                    quote = Some(ch);
                    false
                }
                '{' | '<' | '(' | '[' => {
                    depth += 1;
                    false
                }
                '>' if prev_ch == '=' => {
                    if depth == 0 {
                        in_top_level_arrow = true;
                    }
                    false
                }
                '}' | '>' | ')' | ']' => {
                    depth = depth.saturating_sub(1);
                    false
                }
                '|' => depth == 0 && !in_top_level_arrow,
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
        match current_node.kind() {
            AstKind::Class(_) => {
                return get_class_nearest_jsdoc(current_node, ctx).is_some_and(|jsdoc| {
                    jsdoc.tags().iter().any(|tag| tag.kind.parsed() == tag_name)
                });
            }
            AstKind::Program(_) => return false,
            _ => current_node = ctx.nodes().parent_node(current_node.id()),
        }
    }
}

fn get_class_nearest_jsdoc<'a, 'b>(
    class_node: &'b AstNode<'a>,
    ctx: &'b LintContext<'a>,
) -> Option<&'b JSDoc<'a>> {
    let mut current_node = class_node;
    loop {
        if let Some(jsdoc) = ctx.jsdoc().get_one_by_node(ctx.nodes(), current_node) {
            return Some(jsdoc);
        }
        let parent = ctx.nodes().parent_node(current_node.id());
        match parent.kind() {
            AstKind::ExportDeclaration(_)
            | AstKind::ExportDefaultDeclaration(_)
            | AstKind::VariableDeclarator(_)
            | AstKind::VariableDeclaration(_)
            | AstKind::AssignmentExpression(_)
            | AstKind::ExpressionStatement(_) => {
                current_node = parent;
            }
            _ => return None,
        }
    }
}

/// The function body is scanned in one pass for:
/// - a `yield` expression with a value, e.g. `yield 'a';`
/// - a `yield` expression whose result initializes a variable, e.g. `const value = yield;`
///
/// `yield` expressions inside nested functions, static blocks, or classes do not count.
struct YieldUsageFinder {
    check_next: bool,
    has_yield_value: bool,
    has_yield_return_value: bool,
}

impl YieldUsageFinder {
    fn done(&self) -> bool {
        self.has_yield_value && (!self.check_next || self.has_yield_return_value)
    }
}

impl<'a> VisitJs<'a> for YieldUsageFinder {
    fn visit_yield_expression(&mut self, expr: &YieldExpression<'a>) {
        self.has_yield_value |= expr.argument.is_some();
    }

    fn visit_variable_declarator(&mut self, decl: &VariableDeclarator<'a>) {
        if self.check_next
            && matches!(
                decl.init.as_ref().map(Expression::without_parentheses),
                Some(Expression::YieldExpression(_))
            )
        {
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

fn find_yield_usage(
    body: &FunctionBody<'_>,
    check_next: bool,
    ctx: &LintContext<'_>,
) -> (bool, bool) {
    if body.statements.is_empty() || !ctx.source_range(body.span).contains("yield") {
        return (false, false);
    }

    let mut finder =
        YieldUsageFinder { check_next, has_yield_value: false, has_yield_return_value: false };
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
            None,
        ),
        (
            "
            /**
             *
             */
            function* quux() {}
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {undefined}
             */
            function* quux() {}
        ",
            None,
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
            None,
        ),
        (
            "
            /**
             * @yields { void } Foo.
             */
            function quux() {}
        ",
            None,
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
            None,
        ),
        (
            "
            /**
             * @yields {(() => void) | undefined}
             */
            function* quux() {}
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {never}
             */
            function* quux() {}
        ",
            None,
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
            None,
        ),
        (
            "
            /**
             * @yields {string}
             * @abstract
             */
            function* quux() {}
        ",
            None,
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
            None,
        ),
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
            None,
        ),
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
            None,
        ),
        (
            "
            /**
             * @interface
             */
            export class Foo {
                /**
                 * @yields {string}
                 */
                *method() {}
            }
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @interface
             */
            const Foo = class {
                /**
                 * @yields {string}
                 */
                *method() {}
            };
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {true}
             */
            function* quux() {
                try {
                    yield true;
                } catch (err) {}
                yield;
            }
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {true}
             */
            function* quux() {
                try {
                } finally {
                    yield true;
                }
                yield;
            }
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {true}
             */
            function* quux() {
                try {
                    something();
                } catch (err) {
                    yield true;
                }
                yield;
            }
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {true}
             */
            function* quux() {
                switch (true) {
                    case 'abc':
                        yield true;
                }
                yield;
            }
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {true}
             */
            function* quux() {
                for (const i of abc) {
                    yield true;
                }
                yield;
            }
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {true}
             */
            function* quux() {
                for (const a in b) {
                    yield true;
                }
            }
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {true}
             */
            function* quux() {
                for (let i = 0; i < n; i += 1) {
                    yield true;
                }
            }
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {true}
             */
            function* quux() {
                while (true) {
                    yield true;
                }
            }
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {true}
             */
            function* quux() {
                do {
                    yield true;
                } while (true);
            }
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {true}
             */
            function* quux() {
                if (true) {
                    yield;
                } else {
                    yield true;
                }
                yield;
            }
        ",
            None,
            None,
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
            None,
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
            None,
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
            None,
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
            None,
        ),
        (
            "
                /**
                 * @next {string}
                 */
                function* quux() {
                    const value = (yield);
                }
            ",
            Some(json!([{ "next": true }])),
            None,
        ),
        (
            "
                /**
                 * @yields {string}
                 * @next {string}
                 */
                function* quux() {
                    const value = (yield 'a');
                }
            ",
            Some(json!([{ "next": true }])),
            None,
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
            None,
        ),
        (
            "
                /**
                 * @next {never}
                 */
                function* quux() {}
            ",
            Some(json!([{ "next": true }])),
            None,
        ),
        (
            "
                /**
                 * @next {undefined}
                 */
                function* quux() {}
            ",
            Some(json!([{ "next": true }])),
            None,
        ),
        (
            "
                /**
                 * @next {void}
                 */
                function* quux() {}
            ",
            Some(json!([{ "next": true }])),
            None,
        ),
        ("function* quux() {}", None, None),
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
            None,
        ),
        (
            "
            /**
             * @yields {string}
             */
            /**
             * Nearest doc block has no yields tag.
             */
            function* quux() {}
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {string}
             */
            declare function quux(): Generator<string>;
        ",
            None,
            None,
        ),
        (
            "
            abstract class Foo {
                /**
                 * @yields {string}
                 */
                abstract bar(): Generator<string>;
            }
        ",
            None,
            None,
        ),
        (
            "
            class Foo {
                /**
                 * @yields {string}
                 */
                bar(x: number): Generator<string>;
                *bar(x: number) {
                    yield String(x);
                }
            }
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @private
             * @yields {string}
             */
            function* quux() {}
        ",
            None,
            Some(json!({ "settings": { "jsdoc": { "ignorePrivate": true } } })),
        ),
        (
            "
            /**
             * @internal
             * @yields {string}
             */
            function* quux() {}
        ",
            None,
            Some(json!({ "settings": { "jsdoc": { "ignoreInternal": true } } })),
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
            None,
        ),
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
            None,
        ),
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
            None,
        ),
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
            None,
        ),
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
            None,
        ),
        (
            "
            /**
             * @yields {string}
             */
            function* quux() {
                const inner = () => function* () {
                    yield 'a';
                };
            }
        ",
            None,
            None,
        ),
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
            None,
        ),
        (
            "
            /**
             * @yields {Promise<void>}
             */
            function* quux() {}
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {Promise<void>}
             */
            async function* quux() {}
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {Promise<void>}
             */
            const quux = async function* () {};
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {Array<() => string | undefined | number>}
             */
            function* quux() {}
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {() => string | undefined}
             */
            function* quux() {}
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields {'a|undefined|b'}
             */
            function* quux() {}
        ",
            None,
            None,
        ),
        (
            r#"
            /**
             * @yields {"a\"|undefined|\"b"}
             */
            function* quux() {}
        "#,
            None,
            None,
        ),
        (
            "
            /**
             * @yields {string|number}
             */
            function* quux() {}
        ",
            None,
            None,
        ),
        (
            "
            /**
             * @yields
             */
            function* quux() {}
        ",
            None,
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
            None,
        ),
        (
            "
            /**
             * @yields {string}
             */
            function quux() {}
        ",
            None,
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
            None,
        ),
        (
            "
            class Foo {
                /**
                 * @yields {string}
                 */
                *bar() {}
            }
        ",
            None,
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
            None,
        ),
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
            None,
        ),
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
            None,
        ),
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
            None,
        ),
        (
            "
                /**
                 * @next {never}
                 */
                function* quux() {
                    const value = (yield);
                }
            ",
            Some(json!([{ "next": true }])),
            None,
        ),
        (
            "
                /**
                 * @yields {string}
                 */
                const quux = () => {};
            ",
            Some(json!([{ "checkGeneratorsOnly": true }])),
            None,
        ),
        (
            "
                /**
                 * @yields {undefined}
                 */
                const quux = () => {};
            ",
            Some(json!([{ "checkGeneratorsOnly": true }])),
            None,
        ),
        (
            "
                /**
                 * @next
                 */
                function quux() {}
            ",
            Some(json!([{ "checkGeneratorsOnly": true, "next": true }])),
            None,
        ),
        (
            "
                /**
                 * @next {SomeType}
                 */
                function* quux() {}
            ",
            Some(json!([{ "next": true }])),
            None,
        ),
        (
            "
                /**
                 * @next {SomeType}
                 */
                function* quux() {
                    yield;
                }
            ",
            Some(json!([{ "next": true }])),
            None,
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
            None,
        ),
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
            None,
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
            None,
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
            None,
        ),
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
            None,
        ),
        (
            "
                /**
                 * @yield
                 */
                function* quux() {}
            ",
            None,
            Some(
                json!({ "settings": { "jsdoc": { "tagNamePreference": { "yields": "yield" } } } }),
            ),
        ),
        (
            "
                /**
                 * @yield-returns {Something}
                 */
                function* quux() {
                    yield;
                }
            ",
            Some(json!([{ "next": true }])),
            Some(
                json!({ "settings": { "jsdoc": { "tagNamePreference": { "next": "yield-returns" } } } }),
            ),
        ),
        (
            "
                /**
                 * @yields
                 */
                function* quux() {}
            ",
            None,
            Some(json!({ "settings": { "jsdoc": { "tagNamePreference": { "yields": false } } } })),
        ),
        (
            "
                /**
                 * @next
                 */
                function* quux() {}
            ",
            Some(json!([{ "next": true }])),
            Some(json!({ "settings": { "jsdoc": { "tagNamePreference": { "next": false } } } })),
        ),
        (
            "
                /**
                 * @yields
                 */
                function* quux() {}
            ",
            None,
            Some(json!({
                "settings": {
                    "jsdoc": {
                        "tagNamePreference": {
                            "yields": { "message": "Do not use @yields." }
                        }
                    }
                }
            })),
        ),
    ];

    Tester::new(RequireYieldsCheck::NAME, RequireYieldsCheck::PLUGIN, pass, fail)
        .test_and_snapshot();
}
