use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{Function, MethodDefinitionKind},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;

use super::require_yields::{YieldKind, function_body_has_yield};
use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{get_function_nearest_jsdoc_node, should_ignore_as_internal, should_ignore_as_private},
};

#[derive(Debug, Default, Clone, Deserialize)]
pub struct RequireYieldsCheck(RequireYieldsCheckConfig);

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct RequireYieldsCheckConfig {
    /// Also report tags on non-generators even when the documented type allows `undefined`.
    check_generators_only: bool,
    /// Check that `@next` documents a value received by a variable initialized with `yield`.
    next: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Checks whether a function with a JSDoc `@yields` or `@yield` tag yields a value.
    /// A `never` type instead forbids yielding a value.
    ///
    /// ### Why is this bad?
    ///
    /// Callers may rely on a generator producing the values promised by its documentation.
    /// A bare `yield` suspends execution without providing such a value.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /** @yields {number} */
    /// function* numbers() {
    ///   yield;
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /** @yields {number} */
    /// function* numbers() {
    ///   yield 1;
    /// }
    /// ```
    RequireYieldsCheck,
    jsdoc,
    correctness,
    recommended,
    config = RequireYieldsCheckConfig,
    version = "next",
    short_description = "Checks that JSDoc `@yields` tags agree with the function body.",
);

impl Rule for RequireYieldsCheck {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let generator = match node.kind() {
            AstKind::Function(func) if func.body.is_some() => func.generator.then_some(func),
            AstKind::ArrowFunctionExpression(_) => None,
            _ => return,
        };
        let Some(jsdoc) = get_function_nearest_jsdoc_node(node, ctx)
            .and_then(|owner| ctx.jsdoc().get_one_by_node(ctx.nodes(), owner))
        else {
            return;
        };
        let settings = &ctx.settings().jsdoc;
        if should_ignore_as_private(jsdoc, settings)
            || should_ignore_as_internal(jsdoc, settings)
            || jsdoc.tags().iter().any(|tag| {
                matches!(
                    tag.kind.parsed(),
                    "abstract" | "virtual" | "class" | "constructor" | "interface" | "record"
                )
            })
        {
            return;
        }

        let parent = ctx.nodes().parent_kind(node.id());
        if matches!(parent, AstKind::MethodDefinition(method) if method.kind == MethodDefinitionKind::Constructor)
        {
            return;
        }
        if matches!(parent, AstKind::MethodDefinition(_) | AstKind::PropertyDefinition(_))
            && let Some(class) = ctx
                .nodes()
                .ancestors(node.id())
                .find(|node| matches!(node.kind(), AstKind::Class(_)))
            && let Some(doc) = ctx.jsdoc().get_one_by_node(ctx.nodes(), class)
            && doc.tags().iter().any(|tag| matches!(tag.kind.parsed(), "interface" | "record"))
        {
            return;
        }

        self.check_tag(jsdoc, generator, YieldKind::Value, ctx);
        if self.0.next {
            self.check_tag(jsdoc, generator, YieldKind::Next, ctx);
        }
    }
}

impl RequireYieldsCheck {
    fn check_tag(
        &self,
        jsdoc: &JSDoc<'_>,
        generator: Option<&Function<'_>>,
        kind: YieldKind,
        ctx: &LintContext<'_>,
    ) {
        let settings = &ctx.settings().jsdoc;
        let name = match kind {
            YieldKind::Value => "yields",
            YieldKind::Next => "next",
        };
        let preferred = settings.resolve_tag_name(name);
        let mut tags = jsdoc.tags().iter().filter(|tag| {
            let actual = tag.kind.parsed();
            actual == preferred || actual == name || (kind == YieldKind::Value && actual == "yield")
        });
        let Some(tag) = tags.next() else { return };
        if let Some(reason) = settings.check_blocked_tag_name(name) {
            ctx.diagnostic(OxcDiagnostic::warn(reason.into_owned()).with_label(tag.kind.span));
            return;
        }
        if let Some(duplicate) = tags.next() {
            ctx.diagnostic(
                OxcDiagnostic::warn(format!("Duplicate `@{preferred}` tags."))
                    .with_help("Remove the redundant tag.")
                    .with_label(duplicate.kind.span),
            );
            return;
        }

        let ty = tag.type_comment().0.map_or("", |part| part.parsed());
        let never = ty == "never";
        if (!self.0.check_generators_only || generator.is_some()) && may_be_undefined(ty) {
            return;
        }
        let found = generator.is_some_and(|func| function_body_has_yield(func, ctx, kind));
        if found != never {
            return;
        }
        let message = match (kind, never) {
            (YieldKind::Value, false) => "The function does not yield a value.",
            (YieldKind::Value, true) => "The function yields a value despite the `never` type.",
            (YieldKind::Next, false) => "No variable receives the result of a `yield` expression.",
            (YieldKind::Next, true) => {
                "A variable receives the result of `yield` despite the `never` type."
            }
        };
        ctx.diagnostic(
            OxcDiagnostic::warn(format!("Unexpected `@{preferred}` tag. {message}"))
                .with_help("Update the documentation to match the function body.")
                .with_label(tag.kind.span),
        );
    }
}

fn may_be_undefined(ty: &str) -> bool {
    if matches!(ty, "void" | "undefined" | "*" | "any") {
        return true;
    }
    // Only a top-level union can make the yielded value optional, not e.g. Promise<void>.
    let mut depth = 0_u32;
    ty.split(|ch| match ch {
        '(' | '[' | '{' | '<' => {
            depth += 1;
            false
        }
        ')' | ']' | '}' | '>' => {
            depth = depth.saturating_sub(1);
            false
        }
        _ => ch == '|' && depth == 0,
    })
    .any(|part| matches!(part.trim(), "undefined" | "void"))
}

#[test]
fn test() {
    use serde_json::json;

    use crate::tester::Tester;

    let pass = vec![
        ("/** @yields Foo. */\nfunction* quux() {\n  yield foo;\n}", None, None),
        ("/** @yields {string} Foo. */\nfunction* quux() {\n  yield foo;\n}", None, None),
        ("/**\n *\n */\nfunction* quux() {}", None, None),
        ("/** @yields {undefined} Foo. */\nfunction* quux() {}", None, None),
        ("/** @yields { void } Foo. */\nfunction quux () {}", None, None),
        (
            "/**\n * @yields Foo.\n * @abstract\n */\nfunction* quux() {\n  throw new Error('must be implemented by subclass!');\n}",
            None,
            None,
        ),
        (
            "/**\n * @yields Foo.\n * @virtual\n */\nfunction* quux() {\n  throw new Error('must be implemented by subclass!');\n}",
            None,
            None,
        ),
        ("/**\n * @yields Foo.\n * @constructor\n */\nfunction* quux() {}", None, None),
        ("/** @interface */\nclass Foo {\n  /** @yields {string} */\n  * bar () {}\n}", None, None),
        ("/** @record */\nclass Foo {\n  /** @yields {string} */\n  * bar () {}\n}", None, None),
        ("/** @yields {undefined} Foo. */\nfunction* quux() {}", None, None),
        ("/** @yields {void} Foo. */\nfunction* quux() {}", None, None),
        ("/** @yields {never} Foo. */\nfunction* quux() {}", None, None),
        ("/** @yields {void} Foo. */\nfunction* quux() {\n  yield undefined;\n}", None, None),
        ("/** @yields {void} Foo. */\nfunction* quux() {\n  yield;\n}", None, None),
        ("/**\n *\n */\nfunction* quux() {\n  yield undefined;\n}", None, None),
        ("/**\n *\n */\nfunction* quux() {\n  yield;\n}", None, None),
        (
            "/** @yields {true} */\nfunction* quux() {\n  try {\n    yield true;\n  } catch (err) {}\n  yield;\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  try {} finally {\n    yield true;\n  }\n  yield;\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  try {\n    yield;\n  } catch (err) {}\n  yield true;\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  try {\n    something();\n  } catch (err) {\n    yield true;\n  }\n  yield;\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  switch (true) {\n  case 'abc':\n    yield true;\n  }\n  yield;\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  switch (true) {\n  case 'abc':\n    yield;\n  }\n  yield true;\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  for (const i of abc) {\n    yield true;\n  }\n  yield;\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  for (const a in b) {\n    yield true;\n  }\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  for (let i=0; i<n; i+=1) {\n    yield true;\n  }\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  while(true) {\n    yield true\n  }\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  do {\n    yield true\n  }\n  while(true)\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  if (true) {\n    yield;\n  }\n  yield true;\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  if (true) {\n    yield true;\n  }\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  var a = {};\n  with (a) {\n    yield true;\n  }\n}",
            None,
            None,
        ),
        (
            "/** @yields {true} */\nfunction* quux() {\n  if (true) {\n    yield;\n  } else {\n    yield true;\n  }\n  yield;\n}",
            None,
            None,
        ),
        ("/** @next {void} */\nfunction* quux(foo) {}", Some(json!([{"next":true}])), None),
        (
            "/** @next {SomeType} */\nfunction* quux(foo) {\n  const a = yield;\n}",
            Some(json!([{"next":true}])),
            None,
        ),
        (
            "/** @next {SomeType} */\nfunction* quux(foo) {\n  const a = yield 5;\n}",
            Some(json!([{"next":true}])),
            None,
        ),
        ("/** @next {never} */\nfunction* quux(foo) {}", Some(json!([{"next":true}])), None),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id: string) {\n  const user = (yield call(fetchUser, id)) as User;\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id: string) {\n  const user = (yield call(fetchUser, id))!;\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id: string) {\n  const user = (yield call(fetchUser, id)) satisfies User;\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id: string) {\n  const user = <User>(yield call(fetchUser, id));\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id) {\n  const user = new (yield getUserClass())();\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id) {\n  (yield getHandler())(id);\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id) {\n  throw yield getError(id);\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id) {\n  for (const user of yield getUsers()) {\n    use(user);\n  }\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id) {\n  while (yield hasMore()) {\n    next();\n  }\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id) {\n  do {\n    next();\n  } while (yield hasMore());\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id) {\n  for (let more = yield hasMore(); more;) {\n    more = next();\n  }\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id) {\n  switch (yield getKind(id)) {\n  case 1:\n    use(id);\n  }\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nasync function* load(id) {\n  await (yield getUser(id));\n}",
            None,
            None,
        ),
        (
            "/** @yields {unknown} The effects. */\nfunction* load(id) {\n  use(yield getUser(id));\n}",
            None,
            None,
        ),
        ("/** @yields {number | undefined} */ function* maybe() {}", None, None),
        ("/** @yields {*} */ function* maybe() {}", None, None),
        ("/** @yield {any} */ const f = () => {};", None, None),
        ("/** @yields {string} */ function* values() { yield* other(); }", None, None),
        ("class A { /** @yields {string} */ constructor() {} }", None, None),
        ("/** @yields {number} */ declare function f(): Generator<number>;", None, None),
        (
            "/** @private\n * @yields {number} */ function* f() {}",
            None,
            Some(json!({"settings":{"jsdoc":{"ignorePrivate":true}}})),
        ),
        ("/** @next {string} */ function* f() {}", None, None),
        ("/** @yields {never} */ function* f() { yield; }", None, None),
        (
            "/** @yields {number} */ function* f() { yield 1; }",
            Some(json!([{"checkGeneratorsOnly":true}])),
            None,
        ),
    ];

    let fail = vec![
        ("/** @yields */\nfunction* quux(foo) {}", None, None),
        (
            "/** @yields */\nfunction quux (foo) {}",
            Some(json!([{"checkGeneratorsOnly":true}])),
            None,
        ),
        (
            "/** @next */\nfunction quux (foo) {}",
            Some(json!([{"checkGeneratorsOnly":true,"next":true}])),
            None,
        ),
        ("/** @next {SomeType} */\nfunction* quux(foo) {}", Some(json!([{"next":true}])), None),
        (
            "/** @next {SomeType} */\nfunction* quux(foo) {\n  yield;\n}",
            Some(json!([{"next":true}])),
            None,
        ),
        (
            "/** @next {SomeType} */\nfunction* quux(foo) {\n  yield 5;\n}",
            Some(json!([{"next":true}])),
            None,
        ),
        (
            "/** @yield */\nfunction* quux(foo) {}",
            None,
            Some(json!({"settings":{"jsdoc":{"tagNamePreference":{"yields":"yield"}}}})),
        ),
        (
            "/** @yield-returns {Something} */\nfunction* quux(foo) {\n  yield;\n}",
            Some(json!([{"next":true}])),
            Some(json!({"settings":{"jsdoc":{"tagNamePreference":{"next":"yield-returns"}}}})),
        ),
        (
            "/**\n * @yields {undefined} Foo.\n * @yields {String} Foo.\n */\nfunction* quux() {\n  yield foo;\n}",
            None,
            None,
        ),
        ("class Foo {\n  /** @yields {string} */\n  * bar () {}\n}", None, None),
        (
            "/** @yields */\nfunction* quux() {}",
            None,
            Some(json!({"settings":{"jsdoc":{"tagNamePreference":{"yields":false}}}})),
        ),
        (
            "/** @next */\nfunction* quux() {}",
            Some(json!([{"next":true}])),
            Some(json!({"settings":{"jsdoc":{"tagNamePreference":{"next":false}}}})),
        ),
        (
            "/** @yields {string} */\n        function* f() {\nfunction * g() {\n  yield 'foo'\n}\n        }",
            None,
            None,
        ),
        ("/** @yields {Promise<void>} */\nasync function * quux() {}", None, None),
        ("/** @yields {Promise<void>} */\nconst quux = async function * () {}", None, None),
        ("/** @yields {never} Foo. */\nfunction* quux() {\n  yield 5;\n}", None, None),
        (
            "/** @next {never} */\nfunction* quux(foo) {\n  const a = yield;\n}",
            Some(json!([{"next":true}])),
            None,
        ),
        (
            "/**\n         * Counts.\n         * @yield {number} A number.\n         */\n        function* count() {}",
            None,
            None,
        ),
        ("/** @yields {number} */ const f = () => 1;", None, None),
        ("/** @yields {number} */ function* f() { yield; }", None, None),
        (
            "/** @yields {void} */ function f() {}",
            Some(json!([{"checkGeneratorsOnly":true}])),
            None,
        ),
        (
            "/** @next {string} */ function* f() { function* inner() { const input = yield; } }",
            Some(json!([{"next":true}])),
            None,
        ),
        ("/** @yields {Promise<string | undefined>} */ function* f() {}", None, None),
    ];

    Tester::new(RequireYieldsCheck::NAME, RequireYieldsCheck::PLUGIN, pass, fail)
        .change_rule_path_extension("ts")
        .test_and_snapshot();
}
