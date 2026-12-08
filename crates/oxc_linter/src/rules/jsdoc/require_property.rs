use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::Span;

use crate::{
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::Rule,
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

fn require_property_diagnostic(span: Span, tag_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Missing JSDoc `@{tag_name}`."))
        .with_help(format!(
            "Consider adding a `@{tag_name}` tag or replacing it with a more specific type."
        ))
        .and_label(span)
}

fn prohibited_property_diagnostic() -> OxcDiagnostic {
    OxcDiagnostic::warn(
        "Cannot prohibit `@property` in the `tagNamePreference` setting while using the `require-property` rule.",
    )
    .and_label(Span::new(0, 0))
}

#[derive(Debug, Default, Clone)]
pub struct RequireProperty;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires that all `@typedef` and `@namespace` tags have `@property` tags
    /// when their type is a plain `object`, `Object`, or `PlainObject`.
    ///
    /// Note: this rule can be configured via [jsdoc settings](https://oxc.rs/docs/guide/usage/linter/config-file-reference.html#settings) option.
    ///
    /// ### Why is this bad?
    ///
    /// Object type should have properties defined.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /**
    ///  * @typedef {Object} SomeTypedef
    ///  */
    ///
    /// /**
    ///  * @namespace {Object} SomeNamespace
    ///  */
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /**
    ///  * @typedef {Object} SomeTypedef
    ///  * @property {SomeType} propName Prop description
    ///  */
    ///
    /// /**
    ///  * @typedef {object} Foo
    ///  * @property someProp
    ///  */
    /// ```
    RequireProperty,
    jsdoc,
    correctness,
    recommended,
    fix,
    version = "0.2.18",
    short_description = "Requires that all `@typedef` and `@namespace` tags have `@property` tags when their type is a plain object.",
);

impl Rule for RequireProperty {
    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        let resolved_property_tag_name = settings.resolve_tag_name("property");
        let resolved_typedef_tag_name = settings.resolve_tag_name("typedef");
        let resolved_namespace_tag_name = settings.resolve_tag_name("namespace");

        for jsdoc in ctx
            .jsdoc()
            .iter_all()
            .filter(|jsdoc| !should_ignore_as_internal(jsdoc, settings))
            .filter(|jsdoc| !should_ignore_as_private(jsdoc, settings))
        {
            let tags = jsdoc.tags();

            let has_associated_tag = tags.iter().any(|tag| {
                let tag_name = tag.kind.parsed();
                tag_name == resolved_typedef_tag_name || tag_name == resolved_namespace_tag_name
            });
            if !has_associated_tag {
                continue;
            }

            if settings.is_tag_name_prohibited("property") {
                ctx.diagnostic(prohibited_property_diagnostic());
                continue;
            }

            let mut should_report = None;
            for tag in tags {
                let tag_name = tag.kind.parsed();

                if tag_name == resolved_typedef_tag_name || tag_name == resolved_namespace_tag_name
                {
                    if let Some(span) = should_report {
                        ctx.diagnostic(require_property_diagnostic(
                            span,
                            resolved_property_tag_name,
                        ));
                    }

                    let (Some(type_part), _, _) = tag.type_name_comment() else {
                        continue;
                    };

                    let r#type = type_part.parsed();
                    if r#type == "Object" || r#type == "object" || r#type == "PlainObject" {
                        should_report = Some(jsdoc.comment_span());
                    }
                }

                if tag_name == resolved_property_tag_name
                    || settings.resolve_tag_name(settings.preferred_tag_name(tag_name))
                        == resolved_property_tag_name
                {
                    should_report = None;
                }
            }

            if let Some(span) = should_report {
                ctx.diagnostic_with_fix(
                    require_property_diagnostic(span, resolved_property_tag_name),
                    |fixer| {
                        add_property_tag_fix(
                            fixer,
                            jsdoc,
                            ctx.source_text(),
                            resolved_property_tag_name,
                        )
                    },
                );
            }
        }
    }
}

fn add_property_tag_fix<'a>(
    fixer: RuleFixer<'_, 'a>,
    jsdoc: &JSDoc<'a>,
    source: &str,
    tag_name: &str,
) -> RuleFix {
    let inner_start = jsdoc.span.start as usize;
    let inner_end = jsdoc.span.end as usize;
    let comment_start = jsdoc.comment_span().start as usize;

    let line_start = source[..comment_start].rfind('\n').map_or(0, |pos| pos + 1);
    let comment_indent = &source[line_start..comment_start];
    let base_indent =
        if comment_indent.bytes().all(|b| b == b' ' || b == b'\t') { comment_indent } else { "" };

    let Some(rel_nl) = source[inner_start..inner_end].rfind('\n') else {
        let line_break = if (line_start >= 2 && source.as_bytes()[line_start - 2] == b'\r')
            || source.contains("\r\n")
        {
            "\r\n"
        } else {
            "\n"
        };
        let trimmed = source[inner_start..inner_end].trim();
        let replacement = format!(
            "{line_break}{base_indent} * {trimmed}{line_break}{base_indent} * @{tag_name}{line_break}{base_indent} "
        );
        return fixer.replace(jsdoc.span, replacement);
    };

    let last_nl = inner_start + rel_nl;
    let line_break =
        if last_nl > 0 && source.as_bytes()[last_nl - 1] == b'\r' { "\r\n" } else { "\n" };
    let last_line = &source[last_nl + 1..inner_end];
    if last_line.bytes().all(|b| b == b' ' || b == b'\t') {
        return fixer.insert_text_before_range(
            Span::empty(jsdoc.span.end),
            format!("* @{tag_name}{line_break}{last_line}"),
        );
    }

    let replace_start =
        u32::try_from(last_nl + 1 + last_line.trim_end().len()).unwrap_or(jsdoc.span.end);
    fixer.replace(
        Span::new(replace_start, jsdoc.span.end),
        format!("{line_break}{base_indent} * @{tag_name}{line_break}{base_indent} "),
    )
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            "
			        /**
			         *
			         */
			      ",
            None,
            None,
        ),
        (
            "
			        /**
			         * @property
			         */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {Object} SomeTypedef
			           * @property {SomeType} propName Prop description
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {object} SomeTypedef
			           * @prop {SomeType} propName Prop description
			           */
			      ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "property": "prop",
                },
              } },
            })),
        ),
        (
            "
			          /**
			           * @typedef {object} SomeTypedef
			           * @property
			           * // arbitrary property content
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {object<string, string>} SomeTypedef
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {string} SomeTypedef
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @namespace {object} SomeName
			           * @property {SomeType} propName Prop description
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @namespace {object} SomeName
			           * @property
			           * // arbitrary property content
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {object} SomeTypedef
			           * @property someProp
			           * @property anotherProp This with a description
			           * @property {anotherType} yetAnotherProp This with a type and desc.
			           */
			          function quux () {

			          }
			      ",
            None,
            None,
        ),
        (
            "
                      // oxlint-disable-next-line jsdoc/require-property
                      /**
                       * @typedef {object} SomeTypedef
                       */
                  ",
            None,
            None,
        ),
        (
            "
        /**
         * @typedef {object} Pt
         * @prop {number} x The x.
         */
      ",
            None,
            None,
        ),
        (
            "
        /**
         * @typedef {object} Pt
         * @prop {number} x The x.
         */
      ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "prop": {
                    "message": "Use `@property` for properties.",
                    "replacement": "property",
                  },
                },
              } },
            })),
        ),
        (
            "
        /**
         * @typedef {object} Pt
         * @prop {number} x The x.
         */
      ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "property": "myProp",
                },
              } },
            })),
        ),
    ];

    let fail = vec![
        (
            "
			          /**
			           * @typedef {object} SomeTypedef
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {object} SomeTypedefA
			           * @property someProp A should pass but B should not
			           * @typedef {object} SomeTypedefB
			           */
			      ",
            None,
            None,
        ),
        (
            "
			      class Test {
			          /**
			           * @typedef {object} SomeTypedef
			           */
			          quux () {}
			      }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {PlainObject} SomeTypedef
			           */
			      ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "property": "prop",
                },
              } },
            })),
        ),
        (
            "
			          /**
			           * @namespace {Object} SomeName
			           */
			      ",
            None,
            None,
        ),
        (
            "
			        /**
			         * @typedef {{id: string}} Something
			         *
			         * @return {{xyz: Something[]}}
			         */
			        function foo( abc ) {
			        }
			      ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "property": false,
                },
              } },
            })),
        ),
    ];

    let fix = vec![
        (
            "/**\n * @typedef {object} SomeTypedef\n */",
            "/**\n * @typedef {object} SomeTypedef\n * @property\n */",
            None,
            None,
        ),
        (
            "class Test {\n/**\n * @typedef {object} SomeTypedef\n */\nquux () {}\n}",
            "class Test {\n/**\n * @typedef {object} SomeTypedef\n * @property\n */\nquux () {}\n}",
            None,
            None,
        ),
        (
            "/**\n * @typedef {PlainObject} SomeTypedef\n */",
            "/**\n * @typedef {PlainObject} SomeTypedef\n * @prop\n */",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "property": "prop",
                },
              } },
            })),
        ),
        (
            "/**\n * @namespace {Object} SomeName\n */",
            "/**\n * @namespace {Object} SomeName\n * @property\n */",
            None,
            None,
        ),
        (
            "/** @typedef {object} Options */",
            "/**\n * @typedef {object} Options\n * @property\n */",
            None,
            None,
        ),
        (
            "\n        /** @typedef {object} SomeName */\n      ",
            "\n        /**\n         * @typedef {object} SomeName\n         * @property\n         */\n      ",
            None,
            None,
        ),
        (
            "\n        /**\n         * @typedef {object} SomeName\n         * Some description\n         *   continued\n         */\n      ",
            "\n        /**\n         * @typedef {object} SomeName\n         * Some description\n         *   continued\n         * @property\n         */\n      ",
            None,
            None,
        ),
        (
            "\n        /**\n         * @typedef {object} SomeName */\n      ",
            "\n        /**\n         * @typedef {object} SomeName\n         * @property\n         */\n      ",
            None,
            None,
        ),
        (
            "\n        /**\n         * @typedef {object} SomeName\n         * @example\n         * foo();\n         */\n      ",
            "\n        /**\n         * @typedef {object} SomeName\n         * @example\n         * foo();\n         * @property\n         */\n      ",
            None,
            None,
        ),
        (
            "/**\r\n * @typedef {object} Options\r\n */",
            "/**\r\n * @typedef {object} Options\r\n * @property\r\n */",
            None,
            None,
        ),
    ];

    Tester::new(RequireProperty::NAME, RequireProperty::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
