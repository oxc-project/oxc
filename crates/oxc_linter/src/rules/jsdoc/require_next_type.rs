use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;

use crate::{context::LintContext, rule::Rule, utils::check_jsdoc_tags};

#[derive(Debug, Default, Clone)]
pub struct RequireNextType;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires a type on JSDoc `@next` tags.
    ///
    /// ### Why is this bad?
    ///
    /// Callers need to know what type of value they can pass to the generator's
    /// `next()` method when resuming execution.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /** @next The next command. */
    /// function* commands() {
    ///   const command = yield;
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /** @next {string} The next command. */
    /// function* commands() {
    ///   const command = yield;
    /// }
    /// ```
    RequireNextType,
    jsdoc,
    pedantic,
    recommended,
    version = "next",
    short_description = "Requires a type on JSDoc `@next` tags.",
);

impl Rule for RequireNextType {
    fn run_once(&self, ctx: &LintContext) {
        check_jsdoc_tags(
            ctx,
            |tag| {
                tag.kind.parsed() == "next" && tag.r#type().is_none_or(|ty| ty.parsed().is_empty())
            },
            |span| {
                OxcDiagnostic::warn("Missing JSDoc `@next` type.")
                    .with_help("Add the type of the value passed to next() in braces.")
                    .with_label(span)
            },
        );
    }
}

#[test]
fn test() {
    use serde_json::json;

    use crate::tester::Tester;

    let pass = vec![
        (
            "/** A block without the tag.\n * @param {string} a The a.\n */ function quux(a) {}",
            None,
            None,
        ),
        ("/** @next {SomeType} */", None, None),
        ("/** @yields */", None, None),
        (
            "/** @next {{ command: string }} The next command. */ function* f() { const data = yield; }",
            None,
            None,
        ),
        (
            "/** @private\n * @next */",
            None,
            Some(json!({"settings":{"jsdoc":{"ignorePrivate":true}}})),
        ),
        (
            "/** @internal\n * @next */",
            None,
            Some(json!({"settings":{"jsdoc":{"ignoreInternal":true}}})),
        ),
        ("// oxlint-disable-next-line jsdoc/require-next-type\n/** @next */", None, None),
        ("/** @next {*} */", None, None),
    ];
    let fail = vec![
        ("/** @next */", None, None),
        ("/** @next The command. */ function* commands() { const command = yield; }", None, None),
        ("/** @next {number} Amount.\n * @next\n * @next */", None, None),
        ("/** @next { } The command. */", None, None),
    ];
    Tester::new(RequireNextType::NAME, RequireNextType::PLUGIN, pass, fail).test_and_snapshot();
}
