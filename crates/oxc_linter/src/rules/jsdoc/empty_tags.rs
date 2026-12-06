use schemars::JsonSchema;
use serde::Deserialize;

use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn empty_tags_diagnostic(span: Span, tag_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn("Expects the void tags to be empty of any content.")
        .with_help(format!("`@{tag_name}` tag should not have body."))
        .with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct EmptyTags(Box<EmptyTagsConfig>);

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Expects the following tags to be empty of any content:
    /// - `@abstract`
    /// - `@async`
    /// - `@generator`
    /// - `@global`
    /// - `@hideconstructor`
    /// - `@ignore`
    /// - `@inner`
    /// - `@instance`
    /// - `@override`
    /// - `@readonly`
    /// - `@inheritDoc`
    /// - `@internal`
    /// - `@overload`
    /// - `@package`
    /// - `@private`
    /// - `@protected`
    /// - `@public`
    /// - `@static`
    ///
    /// ### Why is this bad?
    ///
    /// The void tags should be empty.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /** @async foo */
    ///
    /// /** @private bar */
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /** @async */
    ///
    /// /** @private */
    /// ```
    EmptyTags,
    jsdoc,
    restriction,
    recommended,
    pending,
    config = EmptyTagsConfig,
    version = "0.2.16",
    short_description = "Expects various JSDoc tags to be empty of content.",
);

const EMPTY_TAGS: [&str; 18] = [
    "abstract",
    "async",
    "generator",
    "global",
    "hideconstructor",
    "ignore",
    "inheritDoc",
    "inner",
    "instance",
    "internal",
    "override",
    "overload",
    "package",
    "private",
    "protected",
    "public",
    "readonly",
    "static",
];

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct EmptyTagsConfig {
    /// Additional tags to check for their descriptions.
    tags: Vec<String>,
}

impl Rule for EmptyTags {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        // NOTE: `ignorePrivate` setting does not apply to this rule.

        let is_empty_tag_kind = |tag_name: &str| {
            if EMPTY_TAGS.contains(&tag_name) {
                return true;
            }
            if !self.0.tags.is_empty() && self.0.tags.contains(&tag_name.to_string()) {
                return true;
            }
            false
        };

        // `ignorePrivate` setting does not apply to `empty-tags` rule,
        // so iterate over all JSDoc comments unfiltered.
        for jsdoc in ctx.jsdoc().iter_all() {
            // Collect the block's empty tags first so that the last one can be
            // exempted from reporting when its content is only the asterisks
            // of the closing `**/` delimiter (e.g. `@private **/`).
            let empty_tags: Vec<_> =
                jsdoc.tags().iter().filter(|tag| is_empty_tag_kind(tag.kind.parsed())).collect();

            let last_index = empty_tags.len().saturating_sub(1);
            for (index, tag) in empty_tags.iter().enumerate() {
                let tag_name = tag.kind.parsed();

                let comment = tag.comment();
                let content = comment.parsed();
                if content.is_empty() {
                    continue;
                }

                // Allow for JSDoc-block final asterisks
                // (only the last empty tag can abut the closing delimiter).
                if index == last_index && content.chars().all(|c| c == '*') {
                    continue;
                }

                ctx.diagnostic(empty_tags_diagnostic(comment.span_trimmed_first_line(), tag_name));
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
			           * @abstract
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
			           *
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
			           * @param aName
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
			           * @abstract
			           * @inheritdoc
			           * @async
			           */
			          function quux () {

			          }
			      ",
            None,
            None,
        ),
        // (
        //     "
        // 			      /**
        // 			       * @private {someType}
        // 			       */
        // 			      function quux () {

        // 			      }
        // 			      ",
        //     None,
        //     Some(serde_json::json!({
        //       "jsdoc": {
        //         "mode": "closure",
        //       },
        //     })),
        // ),
        (
            "
			      /**
			       * @private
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
			       * @internal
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
			       * Create an array.
			       *
			       * @private
			       *
			       * @param {string[]} [elem] - Elements to make an array of.
			       * @param {boolean} [clone] - Optionally clone nodes.
			       * @returns {string[]} The array of nodes.
			       */
			      function quux () {}
			      ",
            None,
            None,
        ),
        // https://github.com/oxc-project/oxc/issues/30842
        // The extra `*` in a `**/` terminator is delimiter decoration,
        // not content of the void tag (upstream valid 8).
        (
            "
			          /** Boot function.
			          @async
			          @private **/
			          export function boot() {}
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @private
			           * */
			          function quux () {}
			      ",
            None,
            None,
        ),
        // The last empty tag is exempt even when a non-empty tag follows.
        (
            "
			          /**
			           * @private **
			           * @param x
			           */
			          function quux (x) {}
			      ",
            None,
            None,
        ),
    ];

    let fail = vec![
        (
            "
			          /**
			           * @abstract extra text
			           */
			          function quux () {

			          }
			      ",
            None,
            None,
        ),
        // (
        //     "
        // 			          /**
        // 			           * @interface extra text
        // 			           */
        // 			      ",
        //     None,
        //     Some(serde_json::json!({
        //       "jsdoc": {
        //         "mode": "closure",
        //       },
        //     })),
        // ),
        (
            "
			      class Test {
			          /**
			           * @abstract extra text
			           */
			          quux () {

			          }
			      }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @abstract extra text
			           * @inheritdoc
			           * @async out of place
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
			           * @event anEvent
			           */
			          function quux () {

			          }
			      ",
            Some(serde_json::json!([
              {
                "tags": [
                  "event",
                ],
              },
            ])),
            None,
        ),
        (
            "
			      /**
			       * @private foo
			       * bar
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
			       * @internal
                   * foo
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
			       * @private {someType}
			       */
			      function quux () {

			      }
			      ",
            None,
            Some(serde_json::json!({
                "settings": {
                    "jsdoc": {
                        "ignorePrivate": true,
                    },
                }
            })),
        ),
        // Not the last empty tag: no final-asterisk exemption.
        (
            "
			          /**
			           * @private **
			           * @async
			           */
			          function quux () {}
			      ",
            None,
            None,
        ),
        // Content is not only asterisks: no final-asterisk exemption.
        (
            "
			          /**
			           * @private x*
			           * @async
			           */
			          function quux () {}
			      ",
            None,
            None,
        ),
    ];

    Tester::new(EmptyTags::NAME, EmptyTags::PLUGIN, pass, fail).test_and_snapshot();
}
