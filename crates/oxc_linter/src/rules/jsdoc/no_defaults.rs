use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::AstKind;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{get_function_nearest_jsdoc_node, should_ignore_as_internal, should_ignore_as_private},
};

fn defaults_diagnostic(span: Span, tag_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Defaults are not permitted on @{tag_name}.")).with_label(span)
}

fn optional_param_names_diagnostic(span: Span, tag_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Optional param names are not permitted on @{tag_name}."))
        .with_label(span)
}

fn default_values_diagnostic(span: Span, tag_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Default values are not permitted on @{tag_name}."))
        .with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct NoDefaults(Box<NoDefaultsConfig>);

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule reports defaults being used on the relevant portion of
    /// `@param`/`@arg`/`@argument`, or values on `@default`/`@defaultvalue`.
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
    ///
    /// /** @default 1000 */
    /// function quux () {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /** @param {number} foo */
    /// function quux (foo) {}
    ///
    /// /** @param foo */
    /// function quux (foo) {}
    ///
    /// /** @default */
    /// function quux () {}
    /// ```
    NoDefaults,
    jsdoc,
    correctness,
    recommended,
    fix,
    config = NoDefaultsConfig,
    version = "0.3.2",
    short_description = "Reports defaults being used on `@param`/`@arg`/`@argument` or `@default`/`@defaultvalue` tags.",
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

                // `eslint-plugin-jsdoc` matches `param`, `arg` and `argument`
                // by literal name, regardless of `settings.jsdoc.tagNamePreference`.
                if matches!(tag_name, "param" | "arg" | "argument") {
                    let (_, Some(name_part), _) = tag.type_name_comment() else {
                        continue;
                    };

                    if !name_part.optional {
                        continue;
                    }

                    match (config.no_optional_param_names, name_part.default) {
                        // `[foo=7]` -> `foo`
                        (true, _) => ctx.diagnostic_with_fix(
                            optional_param_names_diagnostic(name_part.span, tag_name),
                            |fixer| fixer.replace(name_part.span, name_part.parsed().to_string()),
                        ),
                        // `[foo=7]` -> `[foo]`
                        (false, true) => ctx.diagnostic_with_fix(
                            defaults_diagnostic(name_part.span, tag_name),
                            |fixer| {
                                name_part.raw().find('=').map_or_else(
                                    || fixer.noop(),
                                    |offset| {
                                        // +1 to keep the closing `]`
                                        fixer.delete_range(Span::new(
                                            name_part.span.start
                                                + u32::try_from(offset).unwrap_or_default(),
                                            name_part.span.end - 1,
                                        ))
                                    },
                                )
                            },
                        ),
                        (false, false) => {}
                    }
                } else if matches!(tag_name, "default" | "defaultvalue") {
                    let comment = tag.comment();
                    let value = comment.parsed();
                    if value.is_empty() {
                        continue;
                    }

                    let span = comment.span_trimmed_first_line();
                    // `@default 1000` -> `@default`
                    ctx.diagnostic_with_fix(default_values_diagnostic(span, tag_name), |fixer| {
                        // Deleting a multiline value wholesale would eat
                        // the `*` line leaders, so leave those unfixed.
                        if value.contains('\n') {
                            return fixer.noop();
                        }
                        // Delete from right after the tag name (incl. the
                        // separating whitespace) to the end of the value.
                        fixer.delete_range(Span::new(comment.span.start, span.end))
                    });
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
        (
            "
			          /**
			           * @default
			           */
			          function quux () {

			          }
			      ",
            None,
            None,
        ),
        (
            // eslint-plugin-jsdoc matches `default` and `defaultvalue` exactly,
            // so the mixed-case `@defaultValue` is not checked.
            "
			          /**
			           * @defaultValue 1000
			           */
			          function quux () {

			          }
			      ",
            None,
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
            None,
            None,
        ),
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
			           * @default 1000
			           */
			          function quux () {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @defaultvalue {}
			           */
			          function quux () {

			          }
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

    let fix: Vec<(&str, &str, Option<serde_json::Value>, Option<serde_json::Value>)> = vec![
        (
            r#"
			          /**
			           * @param {number} [foo="7"]
			           */
			          function quux (foo) {

			          }
			      "#,
            "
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
			          /**
			           * @param {number} [foo="7"]
			           */
			          function quux (foo) {

			          }
			      "#,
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
        (
            "
			          /**
			           * @param {number} [foo]
			           */
			          function quux (foo) {

			          }
			      ",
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
        (
            "
			          /**
			           * @default 1000
			           */
			          function quux () {

			          }
			      ",
            "
			          /**
			           * @default
			           */
			          function quux () {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @defaultvalue {}
			           */
			          function quux () {

			          }
			      ",
            "
			          /**
			           * @defaultvalue
			           */
			          function quux () {

			          }
			      ",
            None,
            None,
        ),
    ];

    Tester::new(NoDefaults::NAME, NoDefaults::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
