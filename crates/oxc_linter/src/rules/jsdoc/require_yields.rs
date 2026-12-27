use std::ops::Deref;

use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        ArrowFunctionExpression, Expression, Function, Statement, StaticBlock, VariableDeclarator,
        YieldExpression,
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
    utils::{
        get_function_nearest_jsdoc_node, is_duplicated_special_tag, is_missing_special_tag,
        should_ignore_as_avoid, should_ignore_as_custom_skip, should_ignore_as_internal,
        should_ignore_as_private,
    },
};

fn missing_yields(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Missing JSDoc `@yields` declaration for generator function.")
        .with_help("Add `@yields` tag to the JSDoc comment.")
        .with_label(span)
}

fn duplicate_yields(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Duplicate `@yields` tags.")
        .with_help("Remove redundant `@yields` tag.")
        .with_label(span)
}

fn missing_yields_with_generator(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("`@yields` tag is required when using `@generator` tag.")
        .with_help("Add `@yields` tag to the JSDoc comment.")
        .with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct RequireYields(Box<RequireYieldsConfig>);

impl Deref for RequireYields {
    type Target = RequireYieldsConfig;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct RequireYieldsConfig {
    /// Functions with these tags will be exempted from the lint rule.
    exempted_by: Vec<String>,
    /// When `true`, all generator functions must have a `@yields` tag, even if they don't yield a value or have an empty body.
    force_require_yields: bool,
    /// When `true`, require `@yields` when a `@generator` tag is present.
    with_generator_tag: bool,
}

impl Default for RequireYieldsConfig {
    fn default() -> Self {
        Self {
            exempted_by: vec!["inheritdoc".to_string()],
            force_require_yields: false,
            with_generator_tag: false,
        }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires that yields are documented.
    /// Will also report if multiple `@yields` tags are present.
    ///
    /// ### Why is this bad?
    ///
    /// The rule is intended to prevent the omission of `@yields` tags when they are necessary.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// function * quux (foo) { yield foo; }
    ///
    /// /**
    ///  * @yields {undefined}
    ///  * @yields {void}
    ///  */
    /// function * quux (foo) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /** * @yields Foo */
    /// function * quux (foo) { yield foo; }
    /// ```
    RequireYields,
    jsdoc,
    correctness,
    recommended,
    config = RequireYieldsConfig,
    version = "0.3.2",
    short_description = "Requires that yields are documented with `@yields`.",
);

impl Rule for RequireYields {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::Function(func) = node.kind() else {
            return;
        };
        if !func.generator || !(func.is_expression() || func.is_declaration()) {
            return;
        }

        let Some(jsdocs) = get_function_nearest_jsdoc_node(node, ctx)
            .and_then(|node| ctx.jsdoc().get_all_by_node(ctx.nodes(), node))
        else {
            return;
        };

        let settings = &ctx.settings().jsdoc;
        if !jsdocs
            .iter()
            .filter(|jsdoc| !should_ignore_as_custom_skip(jsdoc))
            .filter(|jsdoc| !should_ignore_as_avoid(jsdoc, settings, &self.exempted_by))
            .filter(|jsdoc| !should_ignore_as_private(jsdoc, settings))
            .any(|jsdoc| !should_ignore_as_internal(jsdoc, settings))
        {
            return;
        }

        let resolved_yields_tag_name = settings.resolve_tag_name("yields");

        if let Some(span) =
            is_duplicated_special_tag(jsdocs.iter().flat_map(JSDoc::tags), resolved_yields_tag_name)
        {
            ctx.diagnostic(duplicate_yields(span));
            return;
        }

        if !is_missing_special_tag(jsdocs.iter().flat_map(JSDoc::tags), resolved_yields_tag_name) {
            return;
        }

        if self.force_require_yields || function_body_has_yield(func, ctx, YieldKind::Value) {
            ctx.diagnostic(missing_yields(func.span));
            return;
        }

        if self.with_generator_tag {
            let resolved_generator_tag_name = settings.resolve_tag_name("generator");

            if let Some(tag) = jsdocs
                .iter()
                .flat_map(JSDoc::tags)
                .rfind(|tag| tag.kind.parsed() == resolved_generator_tag_name)
            {
                ctx.diagnostic(missing_yields_with_generator(tag.kind.span));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum YieldKind {
    Value,
    Next,
}

struct YieldFinder {
    kind: YieldKind,
    found: bool,
}

impl<'a> VisitJs<'a> for YieldFinder {
    fn visit_yield_expression(&mut self, expr: &YieldExpression<'a>) {
        if self.kind == YieldKind::Value {
            self.found |= expr.argument.is_some();
        } else {
            walk_js::walk_yield_expression(self, expr);
        }
    }

    fn visit_variable_declarator(&mut self, decl: &VariableDeclarator<'a>) {
        // For @next, eslint-plugin-jsdoc looks for a binding initialized by yield.
        if self.kind == YieldKind::Next
            && matches!(
                decl.init.as_ref().map(Expression::get_inner_expression),
                Some(Expression::YieldExpression(_))
            )
        {
            self.found = true;
        } else {
            walk_js::walk_variable_declarator(self, decl);
        }
    }

    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        if !self.found {
            walk_js::walk_statement(self, stmt);
        }
    }

    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if !self.found {
            walk_js::walk_expression(self, expr);
        }
    }

    fn visit_function(&mut self, _func: &Function<'a>, _flags: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _expr: &ArrowFunctionExpression<'a>) {}

    fn visit_static_block(&mut self, _block: &StaticBlock<'a>) {}
}

pub(super) fn function_body_has_yield(
    func: &Function<'_>,
    ctx: &LintContext<'_>,
    kind: YieldKind,
) -> bool {
    let Some(body) = &func.body else {
        return false;
    };
    if body.statements.is_empty() || !ctx.source_range(body.span).contains("yield") {
        return false;
    }
    let mut finder = YieldFinder { kind, found: false };
    finder.visit_function_body(body);
    finder.found
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            "
                              /**
                               * @yields Foo.
                               */
                              function * quux () {

                                yield foo;
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * pass(without yield, no config)
                               */
                              function * quux () {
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
                              function * quux () {
                                yield;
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
                              function quux (bar) {
                                bar.doSomething(function * (baz) {
                                  yield baz.corge();
                                })
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @yields {Array}
                               */
                              function * quux (bar) {
                                yield bar.doSomething(function * (baz) {
                                  yield baz.corge();
                                })
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @inheritdoc
                               */
                              function * quux (foo) {
                                yield 'inherit!';
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @override
                               */
                              function * quux (foo) {
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @constructor
                               */
                              function * quux (foo) {
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @implements
                               */
                              function * quux (foo) {
                                yield;
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * pass(`@override` found, settings should be default true)
                               * @override
                               */
                              function * quux (foo) {

                                yield foo;
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @class
                               */
                              function * quux (foo) {
                                yield foo;
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @yields {object}
                               */
                              function * quux () {

                                yield {a: foo};
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @yields {void}
                               */
                              function * quux () {
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @yields {undefined}
                               */
                              function * quux () {
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @yields {void}
                               */
                              function quux () {
                              }
                          ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                              /**
                               * @yields {void}
                               */
                              function * quux () {
                                yield undefined;
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @yields {void}
                               */
                              function * quux () {
                                yield undefined;
                              }
                          ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                              /**
                               * @yields {void}
                               */
                              function * quux () {
                                yield;
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @yields {void}
                               */
                              function * quux () {
                              }
                          ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                              /**
                               * @yields {void}
                               */
                              function * quux () {
                                yield;
                              }
                          ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                              /** @type {SpecialIterator} */
                              function * quux () {
                                yield 5;
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @yields {Something}
                               */
                              async function * quux () {
                              }
                          ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                              /**
                               *
                               */
                              async function * quux () {}
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               *
                               */
                              const quux = async function * () {}
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @mytype {MyCallback}
                               */
                              function * quux () {
                                yield 2;
                              }
                          ",
            Some(serde_json::json!([
              {
                "exemptedBy": ["mytype"],
              },
            ])),
            None,
        ),
        (
            "
                          /**
                           * @param {array} a
                           */
                          async function * foo (a) {
                            yield;
                          }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * @function
                               */
                          ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                              /**
                               * @callback
                               */
                          ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                              /**
                               * @generator
                               */
                          ",
            Some(serde_json::json!([
              {
                "withGeneratorTag": true,
              },
            ])),
            None,
        ),
        (
            "
                              /**
                               * pass(`@generator`+`@yields`, with config)
                               * @generator
                               * @yields
                               */
                        function*d() {yield 1;}
                          ",
            Some(serde_json::json!([
              {
                "withGeneratorTag": true,
              },
            ])),
            None,
        ),
        (
            "
                              /**
                               * @yields
                               */
                              function * quux (foo) {

                                const a = yield foo;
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
                              function * quux (foo) {
                                const a = function * bar () {
                                  yield foo;
                                }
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
                              function * quux (foo) {
                                const a = () => function * () {
                                  yield foo;
                                };
                                class Bar {
                                  *baz() {
                                    yield foo;
                                  }
                                  static {
                                    function * gen() {
                                      yield foo;
                                    }
                                  }
                                }
                              }
                          ",
            None,
            None,
        ),
    ];

    let fail = vec![
        (
            "
                            /**
                             * fail(`yield` with value but no `@yields`)
                             */
                            function * quux (foo) { yield foo; }
                        ",
            None,
            None,
        ),
        (
            "
                            /**
                             *
                             */
                            function * quux (foo) {
                              someLabel: {
                                yield foo;
                              }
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
                            function * quux (foo) {

                              const a = yield foo;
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
                            function * quux (foo) {
                              yield foo;
                            }
                        ",
            None,
            Some(serde_json::json!({ "settings": {
        "jsdoc": {
          "tagNamePreference": {
            "yields": "yield",
          },
        },
      } })),
        ),
        (
            "
                            /**
                             *
                             */
                            function * quux() {
                              yield 5;
                            }
                        ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                            /**
                             *
                             */
                            function * quux() {
                              yield;
                            }
                        ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                            /**
                             *
                             */
                            const quux = async function * () {
                              yield;
                            }
                        ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                             /**
                              *
                              */
                             async function * quux () {
                               yield;
                             }
                        ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                            /**
                             *
                             */
                            function * quux () {
                              yield;
                            }
                        ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                            /**
                             * @function
                             * @generator
                             */
                        function*d() {}
                        ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                            /**
                             * @yields {undefined}
                             * @yields {void}
                             */
                            function * quux (foo) {

                              return foo;
                            }
                        ",
            None,
            None,
        ),
        (
            "
                            /**
                             * @param foo
                             */
                            function * quux (foo) {
                              yield 'bar';
                            }
                        ",
            Some(serde_json::json!([
              {
                "exemptedBy": [
                  "notPresent",
                ],
              },
            ])),
            None,
        ),
        (
            "
                        /**
                         * @param {array} a
                         */
                        async function * foo(a) {
                          return;
                        }
                        ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                        /**
                         * @param {array} a
                         */
                        async function * foo(a) {
                          yield Promise.all(a);
                        }
                        ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                        class quux {
                          /**
                           *
                           */
                          * quux () {
                            yield;
                          }
                        }
                        ",
            Some(serde_json::json!([
              {
                "forceRequireYields": true,
              },
            ])),
            None,
        ),
        (
            "
                        /**
                         * @param {array} a
                         */
                        async function * foo(a) {
                          yield Promise.all(a);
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
                            function * quux () {
                              if (true) {
                                yield;
                              }
                              yield true;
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
                            function * quux () {
                              if (yield false) {

                              }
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
                            function * quux () {
                              b ? yield false : true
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
                            function * quux () {
                              try {
                                yield true;
                              } catch (err) {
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
                             *
                             */
                            function * quux () {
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
                             *
                             */
                            function * quux () {
                              try {
                                yield;
                              } catch (err) {
                              }
                              yield true;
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
                            function * quux () {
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
                             *
                             */
                            function * quux () {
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
                             *
                             */
                            function * quux () {
                              switch (true) {
                              case 'abc':
                                yield;
                              }
                              yield true;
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
                            function * quux () {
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
                             *
                             */
                            function * quux () {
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
                             *
                             */
                            function * quux () {
                              for (let i=0; i<n; i+=1) {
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
                             *
                             */
                            function * quux () {
                              while(true) {
                                yield true
                              }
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
                            function * quux () {
                              do {
                                yield true
                              }
                              while(true)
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
                            function * quux () {
                              if (true) {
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
                             *
                             */
                            function * quux () {
                              var a = {};
                              with (a) {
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
                             *
                             */
                            function * quux () {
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
                             *
                             */
                            function * quux () {
                              if (false) {
                                return;
                              }
                              return yield true;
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
                            function * quux () {
                              [yield true];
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
                            function * quux () {
                              const [a = yield true] = [];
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
                            function * quux () {
                              a || (yield true);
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
                            function * quux () {
                              (r = yield true);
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
                            function * quux () {
                              a + (yield true);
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
                            function * quux () {
                              a, yield true;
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
                            function * quux () {
                              +(yield);
                              [...yield];
                              [...+(yield true)];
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
                            function * quux () {
                              someLabel: {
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
                             *
                             */
                            function * quux () {
                              var obj = {
                                [someKey]: 'val',
                                anotherKey: yield true
                              }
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
                            function * quux () {
                              var obj = {
                                [yield true]: 'val',
                              }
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
                            function * quux () {
                              `abc${yield true}`;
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
                            function * quux () {
                              tagTemp`abc${yield true}`;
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
                            function * quux () {
                              a.b[yield true].c;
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
                            function * quux () {
                              abc?.[yield true].d?.e(yield true);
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
                            function * quux () {
                              const [a = yield true] = arr;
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
                            function * quux () {
                              const {a = yield true} = obj;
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
                            function * quux () {
                              import(yield true);
                            }
                        ",
            None,
            None,
        ),
        (
            "
                              /**
                               * fail(`@generator`+missing `@yields`, with config)
                               * @generator
                               */
                        function*d() {}
                          ",
            Some(serde_json::json!([{ "withGeneratorTag": true, }])),
            None,
        ),
        // https://github.com/oxc-project/oxc/issues/30841
        (
            "
                              /**
                               * Counts to three.
                               */
                              function * count () {
                                yield 1;
                                yield 2;
                                yield 3;
                              }
                          ",
            None,
            None,
        ),
        (
            "
                              /**
                               * fail(two value-carrying `yield`s and a `@generator`
                               * tag, one diagnostic)
                               * @generator
                               */
                              function * quux () {
                                abc?.[yield true].d?.e(yield true);
                              }
                          ",
            Some(serde_json::json!([{ "withGeneratorTag": true, }])),
            None,
        ),
    ];

    Tester::new(RequireYields::NAME, RequireYields::PLUGIN, pass, fail).test_and_snapshot();
}
