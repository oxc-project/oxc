use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    context::LintContext,
    rule::Rule,
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

fn require_throws_type_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Missing JSDoc `@throws` type.")
        .with_help("Add {type} to `@throws` tag.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct RequireThrowsType;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires a type on the `@throws` tag.
    ///
    /// ### Why is this bad?
    ///
    /// A `@throws` tag should document the type of error that may be thrown.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /** @throws */
    /// function quux () {
    ///   throw new Error('error');
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /** @throws {Error} */
    /// function quux () {
    ///   throw new Error('error');
    /// }
    /// ```
    RequireThrowsType,
    jsdoc,
    pedantic,
    recommended,
    version = "1.65.0",
    short_description = "Requires a type on the `@throws` tag.",
);

impl Rule for RequireThrowsType {
    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;

        for jsdoc in ctx
            .jsdoc()
            .iter_all()
            .filter(|jsdoc| !should_ignore_as_internal(jsdoc, settings))
            .filter(|jsdoc| !should_ignore_as_private(jsdoc, settings))
        {
            if jsdoc.tags().iter().any(|tag| {
                matches!(tag.kind.parsed(), "throws" | "exception")
                    && tag.type_comment().0.is_none()
            }) {
                // Report the whole JSDoc block, including `/**` and `*/`.
                ctx.diagnostic(require_throws_type_diagnostic(
                    jsdoc.span.expand_left(3).expand_right(2),
                ));
            }
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "
                    /**
                     * @throws {SomeType}
                     */
                  ",
        "
                    /**
                     * @exception {SomeType}
                     */
                  ",
        "
                    // oxlint-disable-next-line jsdoc/require-throws-type
                    /**
                     * @throws
                     */
                    function quux () {}
                  ",
    ];

    let fail = vec![
        "
                    /**
                     * @throws
                     */
                  ",
        "
                    /**
                     * @exception
                     */
                  ",
        "
                     /**
                      * @throws Foo.
                      */
                   ",
        "
                     /**
                      * @exception Foo.
                      */
                   ",
        "
                    /**
                     * @throws
                     * @exception
                     */
                  ",
    ];

    Tester::new(RequireThrowsType::NAME, RequireThrowsType::PLUGIN, pass, fail).test_and_snapshot();
}
