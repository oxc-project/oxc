use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{context::LintContext, rule::Rule, utils::should_ignore_as_internal};

fn invalid_access_level(tag_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Missing valid JSDoc @{tag_name} level."))
        .with_help("Valid access levels are `package`, `private`, `protected`, and `public`.")
        .with_label(span)
}

fn mixed_access_tags(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(
        "The @access tag may not be used with specific access-control tags (@package, @private, @protected, or @public).",
    )
    .with_label(span)
}

fn multiple_access_tags(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("At most one access-control tag may be present on a JSDoc block.")
        .with_label(span)
}

fn blocked_access_tag(message: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message.to_string()).with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct CheckAccess;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Checks that `@access` tags use one of the following values:
    /// - "package", "private", "protected", "public"
    ///
    /// Also reports:
    /// - Mixing of `@access` with `@public`, `@private`, `@protected`, or `@package` on the same doc block.
    /// - Use of multiple instances of `@access` (or the `@public`, etc) on the same doc block.
    ///
    /// ### Why is this bad?
    ///
    /// It is important to have a consistent way of specifying access levels in JSDoc
    /// comments. Using invalid or multiple access level tags creates confusion about
    /// the intended visibility of documented elements and can lead to inconsistencies
    /// in API documentation generation. Mixing different access tags or using invalid
    /// values makes the documentation unclear and potentially misleading.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /** @access private @public */
    ///
    /// /** @access invalidlevel */
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /** @access private */
    ///
    /// /** @private */
    /// ```
    CheckAccess,
    jsdoc,
    restriction,
    recommended,
    version = "0.2.16",
    short_description = "Checks that `@access` tags use one of the allowed values.",
);

const ACCESS_LEVELS: [&str; 4] = ["package", "private", "protected", "public"];

impl Rule for CheckAccess {
    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        let resolved_access_tag_name = settings.resolve_tag_name("access");

        for jsdoc in
            ctx.jsdoc().iter_all().filter(|jsdoc| !should_ignore_as_internal(jsdoc, settings))
        {
            let mut access_tags_count = 0;
            let mut access_level_tags_count = 0;
            for tag in jsdoc.tags() {
                let tag_name = tag.kind.parsed();
                if tag_name == "access" {
                    access_tags_count += 1;
                } else if ACCESS_LEVELS.contains(&tag_name) {
                    access_level_tags_count += 1;
                }
            }

            // A blocked `access` tag is reported as-is and skips the level check,
            // mirroring `eslint-plugin-jsdoc`'s `forEachPreferredTag`.
            if let Some(message) = settings.blocked_tag_message("access") {
                if let Some(tag) = jsdoc.tags().iter().find(|tag| tag.kind.parsed() == "access") {
                    ctx.diagnostic(blocked_access_tag(&message, tag.kind.span));
                }
            } else {
                // Has valid access level?
                for tag in jsdoc.tags() {
                    if tag.kind.parsed() != resolved_access_tag_name {
                        continue;
                    }
                    let comment = tag.comment();
                    if !ACCESS_LEVELS.contains(&comment.parsed().as_str()) {
                        ctx.diagnostic(invalid_access_level(
                            resolved_access_tag_name,
                            tag.kind.span,
                        ));
                    }
                }
            }

            // The `@access` tag may not be used with specific access-control tags
            if 0 < access_tags_count && 0 < access_level_tags_count {
                ctx.diagnostic(mixed_access_tags(jsdoc.comment_span()));
            }

            // At most one access-control tag may be present on a JSDoc block
            if 1 < access_tags_count || 1 < access_level_tags_count {
                ctx.diagnostic(multiple_access_tags(jsdoc.comment_span()));
            }
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            r"
                      /**
                       *
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @access public
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @accessLevel package
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "access": "accessLevel",
                },
              } },
            })),
        ),
        (
            r"
                  class MyClass {
                    /**
                     * @access private
                     */
                    myClassField = 1
                  }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @public
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @private
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "ignorePrivate": true,
              } },
            })),
        ),
        (
            r"
                  (function(exports, require, module, __filename, __dirname) {
                  // Module code actually lives in here
                  });
                  ",
            None,
            None,
        ),
        (
            r"
                      // oxlint-disable-next-line jsdoc/check-access
                      /**
                       * @access public
                       * @public
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            None,
        ),
    ];

    let fail = vec![
        (
            r"
                      /**
                       * @access foo
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @access foo
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "ignorePrivate": true,
              } },
            })),
        ),
        (
            r"
                              /**
                               * @accessLevel foo
                               */
                              function quux (foo) {

                              }
                          ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "access": "accessLevel",
                },
              } },
            })),
        ),
        (
            r"
                      /**
                       * @access
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "access": false,
                },
              } },
            })),
        ),
        (
            r"
                  class MyClass {
                    /**
                     * @access
                     */
                    myClassField = 1
                  }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @access public
                       * @public
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @access public
                       * @access private
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @access public
                       * @access private
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "ignorePrivate": true,
              } },
            })),
        ),
        (
            r"
                      /**
                       * @public
                       * @private
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @public
                       * @private
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "ignorePrivate": true,
              } },
            })),
        ),
        (
            r"
                      /**
                       * @public
                       * @public
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @access public
                       * @public
                       * @param {string} foo
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @access public
                       * @public
                       * @private
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            None,
        ),
        (
            r"
                      /**
                       * @access public
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "access": false,
                },
              } },
            })),
        ),
        (
            r"
                      /**
                       * @access public
                       * @access private
                       */
                      function quux (foo) {

                      }
                  ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "access": { "message": "do not use @access" },
                },
              } },
            })),
        ),
    ];

    Tester::new(CheckAccess::NAME, CheckAccess::PLUGIN, pass, fail).test_and_snapshot();
}
