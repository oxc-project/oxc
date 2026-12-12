use oxc_ast::ast::CommentContent;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::Span;

use crate::{
    context::LintContext,
    rule::Rule,
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

fn require_next_type_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("@next should have a type")
        .with_help(
            "Add a `{type}` for the value the caller can pass to the generator's `next()` method.",
        )
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct RequireNextType;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires a type for `@next` tags.
    ///
    /// ### Why is this bad?
    ///
    /// A `@next` tag should document the type of the value a generator expects the caller to pass to `next()`.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /** @next The new counter value. */
    /// function* counter() { let count = 0; while (true) count = yield count; }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /** @next {number} The new counter value. */
    /// function* counter() { let count = 0; while (true) count = yield count; }
    /// ```
    RequireNextType,
    jsdoc,
    pedantic,
    recommended,
    version = "next",
    short_description = "Requires a type for `@next` tags.",
);

impl Rule for RequireNextType {
    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        for comment in ctx.semantic().comments() {
            if !matches!(comment.content, CommentContent::Jsdoc | CommentContent::JsdocLegal) {
                continue;
            }

            let span = comment.content_span().shrink_left(1);
            let content = ctx.source_range(span);
            if !content.starts_with(char::is_whitespace) || !content.contains("@next") {
                continue;
            }

            let jsdoc = JSDoc::new(content, span);
            if should_ignore_as_internal(&jsdoc, settings)
                || should_ignore_as_private(&jsdoc, settings)
            {
                continue;
            }

            if jsdoc.tags().iter().any(|tag| {
                if tag.kind.parsed() != "next"
                    // oxc_jsdoc splits `@next{type}`, whereas comment-parser requires whitespace after `@next`.
                    || ctx.source_range(tag.comment().span).starts_with('{')
                {
                    return false;
                }
                !has_type(&tag.comment().parsed())
            }) {
                ctx.diagnostic(require_next_type_diagnostic(comment.span));
            }
        }
    }
}

/// Whether the tag body starts with a non-empty `{type}`.
/// Like comment-parser, the type may start on a later line when nothing precedes it.
fn has_type(body: &str) -> bool {
    let Some(rest) = body.strip_prefix('{') else {
        return false;
    };
    let mut depth = 1;
    for (idx, ch) in rest.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return !rest[..idx].trim().is_empty();
                }
            }
            _ => {}
        }
    }
    false
}

#[test]
fn test() {
    use serde_json::json;

    use crate::tester::Tester;

    let pass = vec![
        ("\n        /**\n         * @next {SomeType}\n         */\n      ", None, None),
        ("/** @next {number} Value sent to the generator. */", None, None),
        ("/**\n * @next {{\n *   value: number\n * }}\n */", None, None),
        ("/** Example uses @next in a sentence. */", None, None),
        ("/** @nextValue */", None, None),
        ("function* gen() {} /* @next */", None, None),
        ("/**@next */", None, None),
        ("/*** @next */", None, None),
        ("/** @next{number} */", None, None),
        ("/**\n * @next\n * {number}\n */", None, None),
        ("/**\n * @next\n *\n * {number}\n */", None, None),
        // eslint-plugin-jsdoc reports types its type parser rejects; without a JSDoc type parser, any non-empty `{...}` counts.
        ("/** @next {%} */", None, None),
        (
            "/**\n * @private\n * @next\n */",
            None,
            Some(json!({ "settings": { "jsdoc": { "ignorePrivate": true } } })),
        ),
        (
            "/**\n * @internal\n * @next\n */",
            None,
            Some(json!({ "settings": { "jsdoc": { "ignoreInternal": true } } })),
        ),
    ];

    let fail = vec![
        ("\n        /**\n         * @next\n         */\n      ", None, None),
        ("/** @next */", None, None),
        ("/** @next Value sent to the generator. */", None, None),
        ("/** @next {} */", None, None),
        ("/** @next { } */", None, None),
        ("/** @next {number */", None, None),
        ("/**\n * @next Value sent to the generator.\n * {number}\n */", None, None),
        ("/**\r\n * @next\r\n */", None, None),
        ("function* gen() {} /** @next */", None, None),
        ("/**\n * @next {number}\n * @next\n */", None, None),
        ("/** @next */ /** @next */", None, None),
        (
            "/**\n * @private\n * @next\n */",
            None,
            Some(json!({ "settings": { "jsdoc": { "ignorePrivate": false } } })),
        ),
    ];

    Tester::new(RequireNextType::NAME, RequireNextType::PLUGIN, pass, fail).test_and_snapshot();
}
