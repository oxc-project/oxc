use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::AstKind;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_syntax::line_terminator::is_line_terminator;

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{get_function_nearest_jsdoc_node, should_ignore_as_internal, should_ignore_as_private},
};

fn no_defaults_diagnostic(span: Span, message: String, help: &'static str) -> OxcDiagnostic {
    OxcDiagnostic::warn(message).with_help(help).with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct NoDefaults(Box<NoDefaultsConfig>);

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule reports defaults being used on the relevant portion of `@param` or `@default`.
    /// It also optionally reports the presence of the square-bracketed optional arguments at all.
    ///
    /// ### Why is this bad?
    ///
    /// The rule is intended to prevent the indication of defaults on tags
    /// where this would be redundant with ES2015 default parameters.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /** @param {number} [foo="7"] */
    /// function quux (foo) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /** @param {number} foo */
    /// function quux (foo) {}
    ///
    /// /** @param foo */
    /// function quux (foo) {}
    /// ```
    NoDefaults,
    jsdoc,
    correctness,
    recommended,
    fix,
    config = NoDefaultsConfig,
    version = "0.3.2",
    short_description = "Reports defaults being used on `@param` or `@default` tags.",
);

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct NoDefaultsConfig {
    /// If true, report the presence of optional param names (square brackets) on `@param` tags.
    no_optional_param_names: bool,
}

impl Rule for NoDefaults {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::Function(f) if f.is_function_declaration() || f.is_expression() => {}
            AstKind::ArrowFunctionExpression(_) => {}
            _ => return,
        }

        let Some(jsdocs) = get_function_nearest_jsdoc_node(node, ctx)
            .and_then(|node| ctx.jsdoc().get_all_by_node(ctx.nodes(), node))
        else {
            return;
        };

        let settings = &ctx.settings().jsdoc;
        let config = &self.0;

        for jsdoc in jsdocs
            .iter()
            .filter(|jsdoc| !should_ignore_as_internal(jsdoc, settings))
            .filter(|jsdoc| !should_ignore_as_private(jsdoc, settings))
        {
            for tag in jsdoc.tags() {
                let tag_name = tag.kind.parsed();

                // Like eslint-plugin-jsdoc, only the exact (case-sensitive) tag names are checked,
                // so `@defaultValue` is not reported.
                if matches!(tag_name, "default" | "defaultvalue") {
                    let comment = tag.comment();
                    if comment.parsed().is_empty() {
                        continue;
                    }
                    let value_span = comment.span_trimmed_first_line();
                    let message = format!("Default values are not permitted on `@{tag_name}`.");
                    let help = "Remove the value from the tag.";
                    // Remove the value on the tag line, as eslint-plugin-jsdoc does.
                    // A value that starts on a later line is reported on the tag without a fix.
                    let fix_span = Span::new(tag.kind.span.end, value_span.end);
                    if ctx.source_range(fix_span).contains(is_line_terminator) {
                        ctx.diagnostic(no_defaults_diagnostic(tag.kind.span, message, help));
                    } else {
                        ctx.diagnostic_with_fix(
                            no_defaults_diagnostic(value_span, message, help),
                            |fixer| fixer.delete_range(fix_span),
                        );
                    }
                    continue;
                }

                // eslint-plugin-jsdoc checks all aliases regardless of `tagNamePreference`.
                if !matches!(tag_name, "param" | "arg" | "argument") {
                    continue;
                }
                let (_, Some(name_part), _) = tag.type_name_comment() else {
                    continue;
                };

                if !name_part.optional {
                    continue;
                }

                let name = name_part.parsed();
                match (config.no_optional_param_names, name_part.default) {
                    (true, _) => ctx.diagnostic_with_fix(
                        no_defaults_diagnostic(
                            name_part.span,
                            format!("Optional param names are not permitted on `@{tag_name}`."),
                            "Remove the square brackets from the param name.",
                        ),
                        |fixer| fixer.replace(name_part.span, name.to_string()),
                    ),
                    (false, true) => ctx.diagnostic_with_fix(
                        no_defaults_diagnostic(
                            name_part.span,
                            format!("Defaults are not permitted on `@{tag_name}`."),
                            "Remove the default value; use an ES2015 default parameter instead.",
                        ),
                        |fixer| fixer.replace(name_part.span, format!("[{name}]")),
                    ),
                    (false, false) => {}
                }
            }
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            "
			          /**
			           * @param foo
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param {number} foo
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param {number} foo
			           * @param {number} [bar]
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            None,
        ),
        // Disabled: this rule does not implement the `contexts` option, and `deny_unknown_fields` rejects it.
        // (
        //     "
        // 			          /**
        // 			           * @param foo
        // 			           */
        // 			      ",
        //     Some(serde_json::json!([
        //       {
        //         "contexts": [
        //           "any",
        //         ],
        //       },
        //     ])),
        //     None,
        // ),
        (
            "
			          /**
			           * @function
			           * @param {number} foo
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @callback
			           * @param {number} foo
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @param {number} foo
			           */
			          function quux (foo) {

			          }
			      ",
            Some(serde_json::json!([
              {
                "noOptionalParamNames": true,
              },
            ])),
            None,
        ),
        // Disabled: this rule does not implement the `contexts` option, and `deny_unknown_fields` rejects it.
        // (
        //     "
        // 			          /**
        // 			           * @default
        // 			           */
        // 			          const a = {};
        // 			      ",
        //     Some(serde_json::json!([
        //       {
        //         "contexts": [
        //           "any",
        //         ],
        //       },
        //     ])),
        //     None,
        // ),
        (
            "
			          /**
			           * @default
			           */
			          function quux () {}
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @defaultValue 1000
			           */
			          const quux = () => {};
			      ",
            None,
            None,
        ),
    ];

    let fail = vec![
        (
            r#"
			          /**
			           * @param {number} [foo="7"]
			           */
			          function quux (foo) {

			          }
			      "#,
            None,
            None,
        ),
        (
            "
			          /**
			           * @param {number} foo
			           * @param {number} [bar = 1]
			           */
			          const quux = (foo, bar = 1) => {

			          }
			      ",
            None,
            None,
        ),
        (
            r#"
			      class Test {
			          /**
			           * @param {number} [foo="7"]
			           */
			          quux (foo) {

			          }
			      }
			      "#,
            None,
            None,
        ),
        (
            r#"
			          /**
			           * @param {number} [foo="7"]
			           */
			          function quux (foo) {

			          }
			      "#,
            Some(serde_json::json!([
              {
                "noOptionalParamNames": true,
              },
            ])),
            None,
        ),
        (
            "
			          /**
			           * @param {number} [foo]
			           */
			          function quux (foo) {

			          }
			      ",
            Some(serde_json::json!([
              {
                "noOptionalParamNames": true,
              },
            ])),
            None,
        ),
        (
            r#"
			          /**
			           * @arg {number} [foo="7"]
			           */
			          function quux (foo) {

			          }
			      "#,
            None,
            Some(serde_json::json!({ "settings": {
        "jsdoc": {
          "tagNamePreference": {
            "param": "arg",
          },
        },
      } })),
        ),
        (
            r#"
			          /**
			           * @argument {number} [foo="7"]
			           */
			          function quux (foo) {

			          }
			      "#,
            None,
            None,
        ),
        (
            "
			          /**
			           * @default {}
			           */
			          function quux () {}
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @defaultvalue {}
			           */
			          const quux = () => {};
			      ",
            None,
            Some(serde_json::json!({ "settings": {
        "jsdoc": {
          "tagNamePreference": {
            "default": "defaultvalue",
          },
        },
      } })),
        ),
        (
            "
			          /**
			           * @param {number} [delay]
			           * @default 1000
			           */
			          function quux (delay = 1000) {}
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @defaultvalue 1000
			           */
			          const quux = () => {};
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @default
			           * 1000
			           */
			          function quux () {}
			      ",
            None,
            None,
        ),
        // Disabled: this rule does not implement the `contexts` option, and `deny_unknown_fields` rejects it.
        //   (
        //       r#"
        // 			          /**
        // 			           * @param {number} [foo="7"]
        // 			           */
        // 			          function quux (foo) {

        // 			          }
        // 			      "#,
        //       Some(serde_json::json!([
        //         {
        //           "contexts": [
        //             "any",
        //           ],
        //         },
        //       ])),
        //       None,
        //   ),
        //   (
        //       r#"
        // 			          /**
        // 			           * @function
        // 			           * @param {number} [foo="7"]
        // 			           */
        // 			      "#,
        //       Some(serde_json::json!([
        //         {
        //           "contexts": [
        //             "any",
        //           ],
        //         },
        //       ])),
        //       None,
        //   ),
        //   (
        //       r#"
        // 			          /**
        // 			           * @callback
        // 			           * @param {number} [foo="7"]
        // 			           */
        // 			      "#,
        //       Some(serde_json::json!([
        //         {
        //           "contexts": [
        //             "any",
        //           ],
        //         },
        //       ])),
        //       None,
        //   ),
        //   (
        //       "
        // 			          /**
        // 			           * @default {}
        // 			           */
        // 			          const a = {};
        // 			      ",
        //       Some(serde_json::json!([
        //         {
        //           "contexts": [
        //             "any",
        //           ],
        //         },
        //       ])),
        //       None,
        //   ),
        //   (
        //       "
        // 			          /**
        // 			           * @defaultvalue {}
        // 			           */
        // 			          const a = {};
        // 			      ",
        //       Some(serde_json::json!([
        //         {
        //           "contexts": [
        //             "any",
        //           ],
        //         },
        //       ])),
        //       Some(serde_json::json!({ "settings": {
        //   "jsdoc": {
        //     "tagNamePreference": {
        //       "default": "defaultvalue",
        //     },
        //   },
        // } })),
        //   ),
    ];

    let fix = vec![
        (
            r#"
			          /**
			           * @param {number} [foo="7"]
			           */
			          function quux (foo) {

			          }
			      "#,
            r"
			          /**
			           * @param {number} [foo]
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            None,
        ),
        (
            r#"
			      class Test {
			          /**
			           * @param {number} [foo="7"]
			           */
			          quux (foo) {

			          }
			      }
			      "#,
            r"
			      class Test {
			          /**
			           * @param {number} [foo]
			           */
			          quux (foo) {

			          }
			      }
			      ",
            None,
            None,
        ),
        (
            r#"
			          /**
			           * @param {number} [foo="7"]
			           */
			          function quux (foo) {

			          }
			      "#,
            r"
			          /**
			           * @param {number} foo
			           */
			          function quux (foo) {

			          }
			      ",
            Some(serde_json::json!([{ "noOptionalParamNames": true }])),
            None,
        ),
        (
            r#"
			          /**
			           * @arg {number} [foo="7"]
			           */
			          function quux (foo) {

			          }
			      "#,
            r"
			          /**
			           * @arg {number} [foo]
			           */
			          function quux (foo) {

			          }
			      ",
            None,
            Some(serde_json::json!({ "settings": {
        "jsdoc": {
          "tagNamePreference": {
            "param": "arg",
          },
        },
      } })),
        ),
        (
            "/**\n * @param {number} [foo=\"7\"]\n */\nfunction quux (foo) {}",
            "/**\n * @param {number} [foo]\n */\nfunction quux (foo) {}",
            None,
            None,
        ),
        (
            "/**\n * @param {number} [foo = 1]\n */\nconst quux = (foo = 1) => {}",
            "/**\n * @param {number} [foo]\n */\nconst quux = (foo = 1) => {}",
            None,
            None,
        ),
        (
            "/**\n * @param {number} [foo=\"7\"]\n */\nfunction quux (foo) {}",
            "/**\n * @param {number} foo\n */\nfunction quux (foo) {}",
            Some(serde_json::json!([{ "noOptionalParamNames": true }])),
            None,
        ),
        (
            "/**\n * @param {number} [foo]\n */\nfunction quux (foo) {}",
            "/**\n * @param {number} foo\n */\nfunction quux (foo) {}",
            Some(serde_json::json!([{ "noOptionalParamNames": true }])),
            None,
        ),
        (
            "/**\n * @default {}\n */\nfunction quux () {}",
            "/**\n * @default\n */\nfunction quux () {}",
            None,
            None,
        ),
        (
            "/**\n * @defaultvalue 1000\n */\nconst quux = () => {};",
            "/**\n * @defaultvalue\n */\nconst quux = () => {};",
            None,
            None,
        ),
        (
            "/**\n * @default\n * 1000\n */\nfunction quux () {}",
            "/**\n * @default\n * 1000\n */\nfunction quux () {}",
            None,
            None,
        ),
        // `eslint-plugin-jsdoc` tests these on `const a = {}` with `contexts: ["any"]`, which this rule
        // does not support, so they are attached to a function here.
        (
            r"
			          /**
			           * @default {}
			           */
			          function quux () {}
			      ",
            r"
			          /**
			           * @default
			           */
			          function quux () {}
			      ",
            None,
            None,
        ),
        (
            r"
			          /**
			           * @defaultvalue {}
			           */
			          function quux () {}
			      ",
            r"
			          /**
			           * @defaultvalue
			           */
			          function quux () {}
			      ",
            None,
            Some(serde_json::json!({ "settings": {
        "jsdoc": {
          "tagNamePreference": {
            "default": "defaultvalue",
          },
        },
      } })),
        ),
    ];

    Tester::new(NoDefaults::NAME, NoDefaults::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
