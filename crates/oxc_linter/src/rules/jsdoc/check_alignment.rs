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

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CheckAlignment(Box<CheckAlignmentConfig>);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct CheckAlignmentConfig {
    /// Whether to ignore empty and whitespace-only lines (e.g., to allow a
    /// formatter to handle).
    ignore_empty_lines: bool,
    /// Number of spaces between the column of the opening `/**` and the
    /// asterisks of the remaining lines. `0` aligns the asterisks with the
    /// `/` of `/**`.
    inner_indent: usize,
}

impl Default for CheckAlignmentConfig {
    fn default() -> Self {
        Self { ignore_empty_lines: false, inner_indent: 1 }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports JSDoc blocks whose lines are not aligned with the opening `/**`.
    ///
    /// Every JSDoc block in the file is checked, including blocks not attached
    /// to any node. A comment counts as a JSDoc block only if it starts with
    /// `/**` followed by whitespace; `/*` and `/***` blocks are skipped.
    ///
    /// For each line after the opening line, the text before the first `*` is
    /// taken (the whole line if there is no `*`). Lines where that text
    /// contains anything other than whitespace are skipped, e.g. lines inside
    /// a multiline type that have no asterisk. Empty and whitespace-only lines
    /// can also be skipped with `ignoreEmptyLines`. Every other line, including
    /// the closing `*/` line, must be indented by exactly the column of `/**`
    /// plus `innerIndent` spaces.
    ///
    /// ### Why is this bad?
    ///
    /// Misaligned asterisks make documentation harder to scan.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /**
    ///  * @param {number} foo
    ///   */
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
    ///
    /// ### Settings
    ///
    /// Blocks with a `@private` or `@access private` tag are skipped when
    /// `settings.jsdoc.ignorePrivate` is set, and blocks with an `@internal`
    /// tag are skipped when `settings.jsdoc.ignoreInternal` is set.
    CheckAlignment,
    jsdoc,
    style,
    fix,
    config = CheckAlignmentConfig,
    version = "next",
    short_description = "Reports invalid alignment of JSDoc block asterisks.",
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
            let body_span = comment.content_span().shrink_left(1);
            let body = ctx.source_range(body_span);
            if !body.contains('\n') || !body.starts_with(js_whitespace) {
                continue;
            }
            if settings.ignore_internal || settings.ignore_private {
                let jsdoc = JSDoc::new(body, body_span);
                if should_ignore_as_internal(&jsdoc, settings)
                    || should_ignore_as_private(&jsdoc, settings)
                {
                    continue;
                }
            }
            self.check_block(comment.span, ctx);
        }
    }
}

impl CheckAlignment {
    fn check_block(&self, span: Span, ctx: &LintContext<'_>) {
        let text = ctx.source_range(span);
        let ignore_empty_lines = self.0.ignore_empty_lines;
        let inner_indent = self.0.inner_indent;

        let mut opener: Option<(usize, char)> = None;
        let mut line_start = span.start;
        let mut first_bad: Option<Span> = None;

        for (index, raw_line) in text.split('\n').enumerate() {
            let start = line_start;
            line_start += u32::try_from(raw_line.len()).unwrap() + 1;

            if index == 0 {
                continue;
            }
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            let Some(pre_star) = checked_prefix(line, ignore_empty_lines) else {
                continue;
            };

            let (column, _) = *opener.get_or_insert_with(|| opener_indent(ctx, span.start));
            if pre_star.encode_utf16().count() != column.saturating_add(inner_indent) {
                first_bad = Some(Span::empty(start));
                break;
            }
        }

        let Some(label) = first_bad else { return };
        let (column, indent_char) = opener.unwrap();
        let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };

        ctx.diagnostic_with_fix(check_alignment_diagnostic(label), |fixer| {
            let mut replacement = String::with_capacity(text.len());
            for (index, raw_line) in text.split('\n').enumerate() {
                if index > 0 {
                    replacement.push_str(newline);
                }
                let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
                let Some(pre_star) =
                    (index > 0).then(|| checked_prefix(line, ignore_empty_lines)).flatten()
                else {
                    replacement.push_str(line);
                    continue;
                };
                for _ in 0..column {
                    replacement.push(indent_char);
                }
                for _ in 0..inner_indent {
                    replacement.push(' ');
                }
                replacement.push_str(&line[pre_star.len()..]);
            }
            fixer.replace(span, replacement)
        });
    }
}

fn checked_prefix(line: &str, ignore_empty_lines: bool) -> Option<&str> {
    let prefix = match line.find('*') {
        Some(idx) => &line[..idx],
        None if ignore_empty_lines => return None,
        None => line,
    };
    prefix.chars().all(js_whitespace).then_some(prefix)
}

/// Returns the UTF-16 column of the comment start on its line and the line's
/// indentation character (`' '` or `'\t'`, defaulting to a space).
fn opener_indent(ctx: &LintContext, comment_start: u32) -> (usize, char) {
    let prefix = &ctx.source_text()[..comment_start as usize];
    let before_opener = prefix.rsplit(is_line_terminator).next().unwrap_or_default();
    let indent_char = match before_opener.as_bytes().first() {
        Some(b'\t') => '\t',
        _ => ' ',
    };
    (before_opener.encode_utf16().count(), indent_char)
}

fn js_whitespace(ch: char) -> bool {
    is_white_space(ch) || is_line_terminator(ch)
}

#[test]
fn test() {
    use crate::tester::Tester;
    use serde_json::json;

    let aligned = "
        /**
         * Desc
         *
         * @param {Number} foo
         */
        function quux (foo) {

        }
      ";
    let multiline_type = "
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
      ";
    let misaligned_spaces = "
        /**
          * @param {Number} foo
         */
        function quux (foo) {
          // with spaces
        }
      ";
    let misaligned_spaces_fixed = "
        /**
         * @param {Number} foo
         */
        function quux (foo) {
          // with spaces
        }
      ";
    let tabs = "\t\t\t\t/**\n\t\t\t\t  * @param {Number} foo\n\t\t\t\t */\n\t\t\t\tfunction quux (foo) {\n\t\t\t\t\t// with tabs\n\t\t\t\t}\n      ";
    let tabs_fixed = "\t\t\t\t/**\n\t\t\t\t * @param {Number} foo\n\t\t\t\t */\n\t\t\t\tfunction quux (foo) {\n\t\t\t\t\t// with tabs\n\t\t\t\t}\n      ";
    let no_asterisks_inner_indent_zero = "
        /**
        Some desc.
        @param {Number} foo
        @access private
         */
        function quux (foo) {
          // with spaces
        }
      ";
    let no_asterisks_inner_indent_zero_fixed = "
        /**
        Some desc.
        @param {Number} foo
        @access private
        */
        function quux (foo) {
          // with spaces
        }
      ";

    let pass: Vec<(&str, Option<Value>, Option<Value>)> = vec![
        (aligned, None, None),
        (multiline_type, None, None),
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
            Some(json!({
              "settings": { "jsdoc": { "ignorePrivate": true } },
            })),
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
            Some(json!({
              "settings": { "jsdoc": { "ignorePrivate": true } },
            })),
        ),
        (
            "
        /**
          * @param {Number} foo
          * @internal
         */
        function quux (foo) {
          // with spaces
        }
      ",
            None,
            Some(json!({
              "settings": { "jsdoc": { "ignoreInternal": true } },
            })),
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
        ("/** @param {Number} foo */", None, None),
        ("/***\n * Not a JSDoc block, unchecked\n */", None, None),
        (
            "\n        /**\n         * @typedef {object} MyType\n         * @property {string} [property]\n\n         */\n      ",
            Some(json!([{ "ignoreEmptyLines": true }])),
            None,
        ),
        (
            "\n        /**\n         * @typedef {object} MyType\n         * @property {string} [property]\n    \n         */\n      ",
            Some(json!([{ "ignoreEmptyLines": true }])),
            None,
        ),
        (
            "/**\r\n * Desc.\r\n *\r\n * @param {Number} foo\r\n */\r\nfunction quux (foo) {}\r\n",
            None,
            None,
        ),
    ];

    let fail: Vec<(&str, Option<Value>, Option<Value>)> = vec![
        (misaligned_spaces, None, None),
        (misaligned_spaces_fixed, Some(json!([{ "innerIndent": 0 }])), None),
        (tabs, None, None),
        (
            "
/**
  * @param {Number} foo
 */
function quux (foo) {
  // with spaces
}
      ",
            None,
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
            None,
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
            None,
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
            None,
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
            None,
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
            None,
            None,
        ),
        (
            "
        /**
           * A JSDoc not attached to any node.
         */
      ",
            None,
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
            None,
            None,
        ),
        (
            "
export const myVar = {/**
  * This is JSDoc
  */
  myProperty: 'hello'
}",
            None,
            None,
        ),
        (no_asterisks_inner_indent_zero, Some(json!([{ "innerIndent": 0 }])), None),
        ("/**\n*/", None, None),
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
            Some(json!({
              "settings": { "jsdoc": { "ignoreInternal": true } },
            })),
        ),
        (
            "\n        /**\n         * @typedef {object} MyType\n         * @property {string} [property]\n\n         */\n      ",
            Some(json!([{ "ignoreEmptyLines": false }])),
            None,
        ),
        (
            "\n        /**\n         * @typedef {object} MyType\n         * @property {string} [property]\n          *\n         */\n      ",
            Some(json!([{ "ignoreEmptyLines": true }])),
            None,
        ),
        (
            "class A {\r\n  /**\r\n   * Desc.\r\n\r\n   * More.\r\n   */\r\n  quux () {}\r\n}\r\n",
            None,
            None,
        ),
        ("/**\r\n * Desc.\r\n\r\n * More.\r\n */\r\nfunction quux () {}\r\n", None, None),
        (
            "/**\n * Desc.\n\n * More.\n  * @param a The a.\n */\nfunction quux (a) {}\n",
            Some(json!([{ "ignoreEmptyLines": true }])),
            None,
        ),
        (
            "/**\n * Desc.\n\n\n * More.\n * Other.\n  * @param a The a.\n */\nfunction quux (a) {}\n",
            Some(json!([{ "ignoreEmptyLines": true }])),
            None,
        ),
    ];

    let fix = vec![
        (misaligned_spaces, misaligned_spaces_fixed, None),
        (tabs, tabs_fixed, None),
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
            no_asterisks_inner_indent_zero,
            no_asterisks_inner_indent_zero_fixed,
            Some(json!([{ "innerIndent": 0 }])),
        ),
        (
            "\n        /**\n         * @typedef {object} MyType\n         * @property {string} [property]\n\n         */\n      ",
            "\n        /**\n         * @typedef {object} MyType\n         * @property {string} [property]\n         \n         */\n      ",
            Some(json!([{ "ignoreEmptyLines": false }])),
        ),
        (
            "\n        /**\n         * @typedef {object} MyType\n         * @property {string} [property]\n          *\n         */\n      ",
            "\n        /**\n         * @typedef {object} MyType\n         * @property {string} [property]\n         *\n         */\n      ",
            Some(json!([{ "ignoreEmptyLines": true }])),
        ),
        (
            "class A {\r\n  /**\r\n   * Desc.\r\n\r\n   * More.\r\n   */\r\n  quux () {}\r\n}\r\n",
            "class A {\r\n  /**\r\n   * Desc.\r\n   \r\n   * More.\r\n   */\r\n  quux () {}\r\n}\r\n",
            None,
        ),
        (
            "/**\r\n * Desc.\r\n\r\n * More.\r\n */\r\nfunction quux () {}\r\n",
            "/**\r\n * Desc.\r\n \r\n * More.\r\n */\r\nfunction quux () {}\r\n",
            None,
        ),
        (
            "/**\n * Desc.\n\n * More.\n  * @param a The a.\n */\nfunction quux (a) {}\n",
            "/**\n * Desc.\n\n * More.\n * @param a The a.\n */\nfunction quux (a) {}\n",
            Some(json!([{ "ignoreEmptyLines": true }])),
        ),
        (
            "/**\n * Desc.\n\n\n * More.\n * Other.\n  * @param a The a.\n */\nfunction quux (a) {}\n",
            "/**\n * Desc.\n\n\n * More.\n * Other.\n * @param a The a.\n */\nfunction quux (a) {}\n",
            Some(json!([{ "ignoreEmptyLines": true }])),
        ),
    ];

    Tester::new(CheckAlignment::NAME, CheckAlignment::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
