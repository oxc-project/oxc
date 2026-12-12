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
            AstKind::Function(_) | AstKind::ArrowFunctionExpression(_) => {}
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
                        (true, _) => ctx.diagnostic_with_fix(
                            optional_param_names_diagnostic(name_part.span, tag_name),
                            |fixer| fixer.replace(name_part.span, name_part.parsed().to_string()),
                        ),
                        (false, true) => ctx.diagnostic_with_fix(
                            defaults_diagnostic(name_part.span, tag_name),
                            |fixer| {
                                fixer.replace(name_part.span, format!("[{}]", name_part.parsed()))
                            },
                        ),
                        (false, false) => {}
                    }
                } else if matches!(tag_name, "default" | "defaultvalue") {
                    let comment = tag.comment();
                    let Some((diag_span, delete_span)) = find_default_value_spans(
                        ctx.source_range(comment.span),
                        comment.span.start,
                    ) else {
                        continue;
                    };

                    ctx.diagnostic_with_fix(
                        default_values_diagnostic(diag_span, tag_name),
                        |fixer| fixer.delete_range(delete_span),
                    );
                }
            }
        }
    }
}

fn find_default_value_spans(raw: &str, base: u32) -> Option<(Span, Span)> {
    let mut first_content: Option<(usize, usize)> = None;
    let mut last_delete_end: Option<usize> = None;

    let mut pos = 0;
    let mut line_index = 0;
    while pos <= raw.len() {
        let rest = &raw[pos..];
        let (line, next_pos, has_newline) = match rest
            .char_indices()
            .find(|&(_, ch)| is_line_terminator(ch))
        {
            Some((idx, ch)) => {
                let term_len =
                    if ch == '\r' && rest[idx + 1..].starts_with('\n') { 2 } else { ch.len_utf8() };
                (&rest[..idx], pos + idx + term_len, true)
            }
            None => (rest, raw.len() + 1, false),
        };

        let leading_ws = line.len() - line.trim_start().len();
        let trimmed_start = &line[leading_ws..];
        let (content_offset, content) = if line_index > 0
            && let Some(after_star) = trimmed_start.strip_prefix('*')
            && !after_star.starts_with(|c: char| c.is_alphanumeric() || c == '_')
        {
            let after_star_trimmed = after_star.trim_start();
            let star_and_ws = 1 + (after_star.len() - after_star_trimmed.len());
            (leading_ws + star_and_ws, after_star_trimmed.trim_end())
        } else {
            (leading_ws, trimmed_start.trim_end())
        };

        if !content.is_empty() {
            let content_start = pos + content_offset;
            let content_end = content_start + content.len();
            if first_content.is_none() {
                first_content = Some((content_start, content_end));
            }
            last_delete_end = Some(if has_newline { pos + line.len() } else { content_end });
        }

        pos = next_pos;
        line_index += 1;
    }

    let (diag_start, diag_end) = first_content?;
    let delete_end = last_delete_end?;
    Some((
        Span::new(
            base + u32::try_from(diag_start).unwrap_or_default(),
            base + u32::try_from(diag_end).unwrap_or_default(),
        ),
        Span::new(base, base + u32::try_from(delete_end).unwrap_or_default()),
    ))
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
        ("/** @default */ function quux () {}", None, None),
        ("/**\n * @default\n *\n * @param {number} foo\n */\nfunction quux (foo) {}", None, None),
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
        (
            "/** @param {number} [foo=\"7\"] */ declare function quux(foo?: number): void;",
            None,
            None,
        ),
        (
            "/**\n * @default {\n *   a: 1\n * }\n * @param {number} foo\n */\nfunction quux(foo) {}",
            None,
            None,
        ),
        ("/**\n * @default\n *\n * 1000\n */\nfunction quux() {}", None, None),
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
        (
            "/**\n * @param {number} [bar = 1]\n */\nfunction quux(bar) {}",
            "/**\n * @param {number} [bar]\n */\nfunction quux(bar) {}",
            None,
            None,
        ),
        (
            "class Test {\n  /**\n   * @param {number} [foo=\"7\"]\n   */\n  quux(foo) {}\n}",
            "class Test {\n  /**\n   * @param {number} [foo]\n   */\n  quux(foo) {}\n}",
            None,
            None,
        ),
        (
            "/**\n * @arg {number} [foo=\"7\"]\n */\nfunction quux(foo) {}",
            "/**\n * @arg {number} [foo]\n */\nfunction quux(foo) {}",
            None,
            None,
        ),
        (
            "/** @param {number} [foo=\"7\"] */ declare function quux(foo?: number): void;",
            "/** @param {number} [foo] */ declare function quux(foo?: number): void;",
            None,
            None,
        ),
        (
            "/** @default 1000 */ function quux() {}",
            "/** @default */ function quux() {}",
            None,
            None,
        ),
        (
            "/**\n * @default 1000   \n */\nfunction quux() {}",
            "/**\n * @default\n */\nfunction quux() {}",
            None,
            None,
        ),
        (
            "/**\n * @default\n * 1000\n */\nfunction quux() {}",
            "/**\n * @default\n */\nfunction quux() {}",
            None,
            None,
        ),
        (
            "/**\n * @default\n *\n * 1000\n */\nfunction quux() {}",
            "/**\n * @default\n */\nfunction quux() {}",
            None,
            None,
        ),
        (
            "/**\n * @default {\n *   a: 1\n * }\n */\nfunction quux() {}",
            "/**\n * @default\n */\nfunction quux() {}",
            None,
            None,
        ),
        (
            "/**\n * @default {\n *   a: 1\n * }\n * @param {number} foo\n */\nfunction quux(foo) {}",
            "/**\n * @default\n * @param {number} foo\n */\nfunction quux(foo) {}",
            None,
            None,
        ),
    ];

    Tester::new(NoDefaults::NAME, NoDefaults::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
