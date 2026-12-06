use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use oxc_ast::ast::CommentContent;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::Span;
use oxc_syntax::{identifier::is_white_space, line_terminator::is_line_terminator};

use crate::{
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

fn check_alignment_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Expected JSDoc block to be aligned.").with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
pub struct CheckAlignment(CheckAlignmentConfig);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct CheckAlignmentConfig {
    /// The number of spaces between the indentation of `/**` and the asterisks of the
    /// following lines. Set to `0` to align the asterisks with the `/` of `/**`.
    inner_indent: i64,
}

impl Default for CheckAlignmentConfig {
    fn default() -> Self {
        Self { inner_indent: 1 }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports JSDoc blocks whose lines after `/**` don't start their asterisk in the
    /// column of the first asterisk of `/**`.
    ///
    /// ### Why is this bad?
    ///
    /// Misaligned asterisks make documentation comments harder to read.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /**
    ///   * @param {number} foo
    ///  */
    /// function quux(foo) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /**
    ///  * @param {number} foo
    ///  */
    /// function quux(foo) {}
    /// ```
    CheckAlignment,
    jsdoc,
    style,
    fix,
    config = CheckAlignmentConfig,
    version = "next",
    short_description = "Report misaligned asterisks in JSDoc blocks.",
);

impl Rule for CheckAlignment {
    fn from_configuration(value: Value) -> Result<Self, serde_json::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        for comment in ctx.semantic().comments() {
            if !matches!(comment.content, CommentContent::Jsdoc | CommentContent::JsdocLegal) {
                continue;
            }
            let text = ctx.source_range(comment.span);
            // Like `eslint-plugin-jsdoc`, only check blocks that start with `/**` and whitespace.
            if !text[3..].starts_with(js_whitespace) {
                continue;
            }
            if settings.ignore_internal || settings.ignore_private {
                let span = comment.content_span().shrink_left(1);
                let jsdoc = JSDoc::new(ctx.source_range(span), span);
                if should_ignore_as_internal(&jsdoc, settings)
                    || should_ignore_as_private(&jsdoc, settings)
                {
                    continue;
                }
            }
            self.check_block(text, comment.span.start, ctx);
        }
    }
}

impl CheckAlignment {
    fn check_block(&self, text: &str, start: u32, ctx: &LintContext) {
        let before = &ctx.source_text()[..start as usize];
        let line_prefix = before.rsplit(is_line_terminator).next().unwrap_or_default();
        let column = line_prefix.encode_utf16().count();
        let indent_char = match line_prefix.chars().next() {
            Some('\t') => '\t',
            _ => ' ',
        };
        let inner_indent = self.0.inner_indent;
        let expected = i64::try_from(column).unwrap() + inner_indent;

        let mut line_start = start;
        let mut misaligned = None;
        for (index, line) in text.split('\n').enumerate() {
            let offset = line_start;
            line_start += u32::try_from(line.len()).unwrap() + 1;
            if index == 0 {
                continue;
            }
            let prefix = line.split('*').next().unwrap_or_default();
            if !prefix.trim_start_matches(js_whitespace).is_empty() {
                continue;
            }
            if i64::try_from(prefix.encode_utf16().count()).unwrap() != expected {
                misaligned = Some(Span::sized(offset, u32::try_from(prefix.len()).unwrap()));
                break;
            }
        }
        let Some(span) = misaligned else {
            return;
        };

        ctx.diagnostic_with_fix(check_alignment_diagnostic(span), |fixer| {
            let mut indent = String::new();
            indent.extend(std::iter::repeat_n(indent_char, column));
            indent.extend(std::iter::repeat_n(' ', usize::try_from(inner_indent).unwrap_or(0)));

            let mut replacement = String::with_capacity(text.len());
            for (index, line) in text.split('\n').enumerate() {
                if index > 0 {
                    replacement.push('\n');
                }
                let trimmed = line.trim_start_matches(js_whitespace);
                let prefix = line.split('*').next().unwrap_or_default();
                if index == 0 || !prefix.trim_start_matches(js_whitespace).is_empty() {
                    replacement.push_str(line);
                } else {
                    replacement.push_str(&indent);
                    // Keep the `\r` of a CRLF line that has nothing but whitespace.
                    if trimmed.is_empty() && line.ends_with('\r') {
                        replacement.push('\r');
                    } else {
                        replacement.push_str(trimmed);
                    }
                }
            }
            fixer.replace(Span::sized(start, u32::try_from(text.len()).unwrap()), replacement)
        });
    }
}

fn js_whitespace(ch: char) -> bool {
    is_white_space(ch) || is_line_terminator(ch)
}

#[test]
fn test() {
    use crate::tester::Tester;
    use serde_json::json;

    let pass = vec![
        (
            "
        /**
         * Desc
         *
         * @param {Number} foo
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
         * Desc
         *
         * @param {{
          foo: Bar,
          bar: Baz
         * }} foo
         *
         */
        function quux (foo) {

        }
      ",
            None,
            None,
        ),
        (
            "
        /*  <- JSDoc must start with 2 stars.
          *    So this is unchecked.
         */
        function quux (foo) {}
      ",
            None,
            None,
        ),
        (
            "
        /**
          * @param {Number} foo
          * @private
         */
        function quux (foo) {
          // with spaces
        }
      ",
            None,
            Some(json!({ "settings": { "jsdoc": { "ignorePrivate": true } } })),
        ),
        (
            "
        /**
          * @param {Number} foo
          * @access private
         */
        function quux (foo) {
          // with spaces
        }
      ",
            None,
            Some(json!({ "settings": { "jsdoc": { "ignorePrivate": true } } })),
        ),
        (
            "
        /**
        * @param {Number} foo
        * @access private
        */
        function quux (foo) {
          // with spaces
        }
      ",
            Some(json!([{ "innerIndent": 0 }])),
            None,
        ),
        (
            "
        /**
        Some desc.
        @param {Number} foo
        @access private
        */
        function quux (foo) {
          // with spaces
        }
      ",
            Some(json!([{ "innerIndent": 0 }])),
            None,
        ),
        // Not from eslint-plugin-jsdoc
        ("/** Single line. */", None, None),
        ("/***\n  * Three asterisks are not JSDoc.\n */", None, None),
        (
            "
        /**
          * @internal
         */
        function quux () {}
      ",
            None,
            Some(json!({ "settings": { "jsdoc": { "ignoreInternal": true } } })),
        ),
        ("/**\r\n * CRLF\r\n */", None, None),
    ];

    let fix = vec![
        (
            "
        /**
          * @param {Number} foo
         */
        function quux (foo) {
          // with spaces
        }
      ",
            "
        /**
         * @param {Number} foo
         */
        function quux (foo) {
          // with spaces
        }
      ",
            None,
        ),
        (
            "
\t\t\t\t/**
\t\t\t\t  * @param {Number} foo
\t\t\t\t */
\t\t\t\tfunction quux (foo) {
\t\t\t\t\t// with tabs
\t\t\t\t}
      ",
            "
\t\t\t\t/**
\t\t\t\t * @param {Number} foo
\t\t\t\t */
\t\t\t\tfunction quux (foo) {
\t\t\t\t\t// with tabs
\t\t\t\t}
      ",
            None,
        ),
        (
            "
/**
  * @param {Number} foo
 */
function quux (foo) {
  // with spaces
}
      ",
            "
/**
 * @param {Number} foo
 */
function quux (foo) {
  // with spaces
}
      ",
            None,
        ),
        (
            "
/**
* @param {Number} foo
*/
function quux (foo) {
  // with spaces
}
      ",
            "
/**
 * @param {Number} foo
 */
function quux (foo) {
  // with spaces
}
      ",
            None,
        ),
        (
            "
        /**
         * @param {Number} foo
          */
        function quux (foo) {

        }
      ",
            "
        /**
         * @param {Number} foo
         */
        function quux (foo) {

        }
      ",
            None,
        ),
        (
            "
         /**
         * @param {Number} foo
         */
        function quux (foo) {

        }
      ",
            "
         /**
          * @param {Number} foo
          */
        function quux (foo) {

        }
      ",
            None,
        ),
        (
            "
         /**
          * @param {Number} foo
         */
        function quux (foo) {

        }
      ",
            "
         /**
          * @param {Number} foo
          */
        function quux (foo) {

        }
      ",
            None,
        ),
        (
            "
       /**
         * @param {Number} foo
         */
        function quux (foo) {

        }
      ",
            "
       /**
        * @param {Number} foo
        */
        function quux (foo) {

        }
      ",
            None,
        ),
        (
            "
        /**
           * A JSDoc not attached to any node.
         */
      ",
            "
        /**
         * A JSDoc not attached to any node.
         */
      ",
            None,
        ),
        (
            "
        class Foo {
          /**
           *  Some method
            * @param a
           */
          quux(a) {}
        }
      ",
            "
        class Foo {
          /**
           *  Some method
           * @param a
           */
          quux(a) {}
        }
      ",
            None,
        ),
        (
            "
export const myVar = {/**
  * This is JSDoc
  */
  myProperty: 'hello'
}",
            "
export const myVar = {/**
                       * This is JSDoc
                       */
  myProperty: 'hello'
}",
            None,
        ),
        (
            "
        /**
         * @param {Number} foo
        * @access private
        */
        function quux (foo) {
          // with spaces
        }
      ",
            "
        /**
        * @param {Number} foo
        * @access private
        */
        function quux (foo) {
          // with spaces
        }
      ",
            Some(json!([{ "innerIndent": 0 }])),
        ),
        (
            "
        /**
        Some desc.
        @param {Number} foo
        @access private
         */
        function quux (foo) {
          // with spaces
        }
      ",
            "
        /**
        Some desc.
        @param {Number} foo
        @access private
        */
        function quux (foo) {
          // with spaces
        }
      ",
            Some(json!([{ "innerIndent": 0 }])),
        ),
        // Not from eslint-plugin-jsdoc
        ("/**\r\n   * CRLF\r\n\r\n */", "/**\r\n * CRLF\r\n \r\n */", None),
        (
            "const a = 1; /** @private\n * Not ignored without the setting.\n */",
            "const a = 1; /** @private\n              * Not ignored without the setting.\n              */",
            None,
        ),
    ];

    let fail = fix.iter().map(|(source, _, options)| (*source, options.clone(), None)).collect();
    Tester::new(CheckAlignment::NAME, CheckAlignment::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
