use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;

use crate::{context::LintContext, rule::Rule, utils::check_jsdoc_tags};

#[derive(Debug, Default, Clone)]
pub struct RequireNextDescription;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires a description on JSDoc `@next` tags.
    ///
    /// ### Why is this bad?
    ///
    /// A type alone may not explain how the generator uses the value passed to its
    /// `next()` method when resuming execution.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /** @next {string} */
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
    RequireNextDescription,
    jsdoc,
    style,
    version = "next",
    short_description = "Requires a description on JSDoc `@next` tags.",
);

impl Rule for RequireNextDescription {
    fn run_once(&self, ctx: &LintContext) {
        check_jsdoc_tags(
            ctx,
            |tag| tag.kind.parsed() == "next" && tag.type_comment().1.parsed().is_empty(),
            |span| {
                OxcDiagnostic::warn("Missing JSDoc `@next` description.")
                    .with_help("Describe the value passed to next().")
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
        ("/** @next {SomeType} Has a description */", None, None),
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
        ("// oxlint-disable-next-line jsdoc/require-next-description\n/** @next */", None, None),
        ("/** @next The command. */", None, None),
        ("/** @next {string}\n * The command. */", None, None),
    ];
    let fail = vec![
        ("/** @next {SomeType} */", None, None),
        ("/** @next */ function* commands() { const command = yield; }", None, None),
        ("/** @next {number} Amount.\n * @next {string}\n * @next */", None, None),
        ("/** @next {string}\n *\n */", None, None),
    ];
    Tester::new(RequireNextDescription::NAME, RequireNextDescription::PLUGIN, pass, fail)
        .test_and_snapshot();
}
