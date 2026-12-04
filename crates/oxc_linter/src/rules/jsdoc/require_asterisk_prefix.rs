use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::ast::CommentContent;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::Span;
use oxc_syntax::{identifier::is_white_space, line_terminator::is_line_terminator};

use crate::{
    context::LintContext,
    rule::{Rule, TupleRuleConfig},
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

fn expected_prefix_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Expected JSDoc line to have the prefix.").with_label(span)
}

fn unexpected_prefix_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Expected JSDoc line to have no prefix.").with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct RequireAsteriskPrefix(Box<RequireAsteriskPrefixConfig>);

/// The default prefix style and optional overrides for individual tags.
#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(default)]
struct RequireAsteriskPrefixConfig(AsteriskPrefixStyle, AsteriskPrefixOptions);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum AsteriskPrefixStyle {
    #[default]
    Always,
    Never,
    Any,
}

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct AsteriskPrefixOptions {
    /// Override the default for a tag (without `@`) or the block's `*description`.
    tags: AsteriskPrefixTags,
}

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct AsteriskPrefixTags {
    /// Require an asterisk on the lines of these tags.
    always: Vec<String>,
    /// Forbid an asterisk on the lines of these tags.
    never: Vec<String>,
    /// Allow either style on the lines of these tags.
    any: Vec<String>,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires each line inside a JSDoc block to start with an asterisk by default.
    /// Set the first option to `"never"` to forbid prefixes or `"any"` to allow either style.
    /// The `tags` option can override the style for individual tags and the block description.
    ///
    /// ### Why is this bad?
    ///
    /// A consistent prefix makes documentation comments easier to read.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /**
    ///  @param name The user's name.
    ///  */
    /// function greet(name) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /**
    ///  * @param name The user's name.
    ///  */
    /// function greet(name) {}
    /// ```
    RequireAsteriskPrefix,
    jsdoc,
    style,
    fix,
    config = RequireAsteriskPrefixConfig,
    version = "next",
    short_description = "Require a consistent asterisk prefix on JSDoc lines.",
);

impl Rule for RequireAsteriskPrefix {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        serde_json::from_value::<TupleRuleConfig<Self>>(value).map(TupleRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        for comment in ctx.semantic().comments() {
            if !matches!(comment.content, CommentContent::Jsdoc | CommentContent::JsdocLegal) {
                continue;
            }
            let span = comment.content_span().shrink_left(1);
            let body = ctx.source_range(span);
            if !body.contains('\n') || !body.starts_with(js_whitespace) {
                continue;
            }
            if settings.ignore_internal || settings.ignore_private {
                let jsdoc = JSDoc::new(body, span);
                if should_ignore_as_internal(&jsdoc, settings)
                    || should_ignore_as_private(&jsdoc, settings)
                {
                    continue;
                }
            }
            self.check_block(body, span, ctx);
        }
    }
}

enum LineEdit<'a> {
    Remove(Span),
    Add { span: Span, has_content: bool, extra_indent: &'a str },
}

impl RequireAsteriskPrefix {
    fn check_block<'a>(&self, body: &'a str, span: Span, ctx: &LintContext<'a>) {
        let mut line_start = span.start;
        let mut tag_name = "*description";
        let mut fenced = false;
        let mut lines = body.split('\n').peekable();

        let mut opener_indent: Option<(usize, u8)> = None;
        let mut first_problem: Option<(Span, bool)> = None;
        let mut edits: Vec<LineEdit<'a>> = Vec::new();

        while let Some(line) = lines.next() {
            let start = line_start;
            line_start += u32::try_from(line.len()).unwrap() + 1;
            let opening = start == span.start;
            let line = line.trim_end_matches('\r');
            let trimmed = line.trim_start_matches(js_whitespace);
            let content = if opening {
                trimmed
            } else {
                trimmed.strip_prefix('*').unwrap_or(trimmed).trim_start_matches(js_whitespace)
            };
            let tag = (!fenced)
                .then(|| content.strip_prefix('@'))
                .flatten()
                .and_then(|value| value.split(js_whitespace).next())
                .filter(|name| !name.is_empty() && !name.contains('/'));
            if let Some(name) = tag {
                tag_name = name;
            }
            if content.matches("```").count() % 2 == 1 {
                fenced = !fenced;
            }

            if opening || (lines.peek().is_none() && tag.is_none()) {
                continue;
            }
            let has_prefix = trimmed.starts_with('*');
            if !self.0.needs_fix(tag_name, has_prefix) {
                continue;
            }

            let (column, indent_byte) = *opener_indent.get_or_insert_with(|| {
                let prefix = &ctx.source_text()[..(span.start - 3) as usize];
                let before_opener = prefix.rsplit(is_line_terminator).next().unwrap_or_default();
                let indent_byte = if before_opener.starts_with('\t') { b'\t' } else { b' ' };
                (before_opener.encode_utf16().count(), indent_byte)
            });

            if first_problem.is_none() {
                let label = Span::empty(start + byte_offset_at_column(line, column));
                first_problem = Some((label, has_prefix));
            }

            let indentation = line.len() - trimmed.len();
            if has_prefix {
                let edit_start = start + u32::try_from(indentation).unwrap();
                let delete_len = match trimmed[1..].chars().next() {
                    Some(ch) if js_whitespace(ch) => 1 + ch.len_utf8(),
                    _ => 1,
                };
                edits.push(LineEdit::Remove(Span::sized(
                    edit_start,
                    u32::try_from(delete_len).unwrap(),
                )));
            } else {
                let line_indent = &line[..indentation];
                let extra_indent = line_indent
                    .as_bytes()
                    .get(..column)
                    .filter(|prefix| prefix.iter().all(|&byte| byte == indent_byte))
                    .and_then(|_| {
                        let rest = &line_indent[column..];
                        let offset = byte_offset_at_column(rest, 3) as usize;
                        (offset < rest.len()).then_some(&rest[offset..])
                    })
                    .unwrap_or_default();
                edits.push(LineEdit::Add {
                    span: Span::sized(start, u32::try_from(indentation).unwrap()),
                    has_content: !content.is_empty(),
                    extra_indent,
                });
            }
        }

        let Some((label, first_has_prefix)) = first_problem else {
            return;
        };
        let (column, indent_byte) = opener_indent.unwrap();
        let diagnostic = if first_has_prefix {
            unexpected_prefix_diagnostic(label)
        } else {
            expected_prefix_diagnostic(label)
        };

        ctx.diagnostic_with_fix(diagnostic, |fixer| {
            let fixer = fixer.for_multifix();
            let mut composite = fixer.new_fix_with_capacity(edits.len());
            let mut indent_prefix: Option<String> = None;
            let mut has_add = false;
            let mut has_remove = false;

            for edit in edits {
                match edit {
                    LineEdit::Remove(delete_span) => {
                        has_remove = true;
                        composite.push(fixer.delete_range(delete_span));
                    }
                    LineEdit::Add { span: replace_span, has_content, extra_indent } => {
                        has_add = true;
                        let base = indent_prefix.get_or_insert_with(|| {
                            let mut buf = String::with_capacity(column + 2);
                            for _ in 0..column {
                                buf.push(char::from(indent_byte));
                            }
                            buf.push_str(" *");
                            buf
                        });
                        let replacement = if has_content {
                            let mut buf =
                                String::with_capacity(base.len() + 1 + extra_indent.len());
                            buf.push_str(base);
                            buf.push(' ');
                            buf.push_str(extra_indent);
                            buf
                        } else {
                            base.clone()
                        };
                        composite.push(fixer.replace(replace_span, replacement));
                    }
                }
            }

            let message = match (has_add, has_remove) {
                (true, false) => "Add asterisk prefix",
                (false, true) => "Remove asterisk prefix",
                _ => "Update JSDoc asterisk prefixes",
            };
            composite.with_message(message)
        });
    }
}

impl RequireAsteriskPrefixConfig {
    fn needs_fix(&self, tag: &str, has_prefix: bool) -> bool {
        let tags = &self.1.tags;
        if tags.any.iter().any(|name| name == tag) {
            return false;
        }
        let always = tags.always.iter().any(|name| name == tag);
        let never = tags.never.iter().any(|name| name == tag);
        if has_prefix {
            never || (self.0 == AsteriskPrefixStyle::Never && !always)
        } else {
            always || (self.0 == AsteriskPrefixStyle::Always && !never)
        }
    }
}

fn js_whitespace(ch: char) -> bool {
    is_white_space(ch) || is_line_terminator(ch)
}

/// Upstream anchors the diagnostic at the opening delimiter's column on the offending line.
fn byte_offset_at_column(line: &str, column: usize) -> u32 {
    let mut at = 0;
    for (index, ch) in line.char_indices() {
        at += ch.len_utf16();
        if at > column {
            return u32::try_from(index).unwrap();
        }
    }
    u32::try_from(line.len()).unwrap()
}

#[test]
fn test() {
    use crate::tester::Tester;
    use serde_json::json;

    let param_no_prefix = "

        /**
         @param {Number} foo
         */
        function quux (foo) {
          // with spaces
        }
      ";
    let param_with_prefix = "

        /**
         * @param {Number} foo
         */
        function quux (foo) {
          // with spaces
        }
      ";
    let description_with_prefix = "

        /**
         * Desc
         *
         */
        function quux (foo) {
          // with spaces
        }
      ";
    let description_no_prefix = "

        /**
         * Desc

         */
        function quux (foo) {
          // with spaces
        }
      ";
    let inline_closing_no_prefix = "
        /**
          @param {Number} foo
         */function quux (foo) {
          // with spaces
        }
      ";

    let pass = vec![
        (
            "
        /**
         * Desc
         *
         * @param {Number} foo
         *   This is more comment.
         */
        function quux (foo) {

        }
      ",
            None,
        ),
        (
            "
        /**
         * Desc
         *
         * @param {{
         * foo: Bar,
         * bar: Baz
         * }} foo
         *
         */
        function quux (foo) {

        }
      ",
            None,
        ),
        (
            "
        /*  <- JSDoc must start with 2 stars.
         So this is unchecked.
         */
        function quux (foo) {}
      ",
            None,
        ),
        (
            "
        /** @param {Number} foo */
        function quux (foo) {
          // with spaces
        }
      ",
            None,
        ),
        (param_no_prefix, Some(json!(["always", { "tags": { "any": ["param"] } }]))),
        (param_with_prefix, Some(json!(["never", { "tags": { "always": ["param"] } }]))),
        (param_with_prefix, Some(json!(["always", { "tags": { "never": ["someOtherTag"] } }]))),
        (param_no_prefix, Some(json!(["always", { "tags": { "never": ["param"] } }]))),
        (param_no_prefix, Some(json!(["never", { "tags": { "always": ["someOtherTag"] } }]))),
        (description_with_prefix, Some(json!(["never", { "tags": { "any": ["*description"] } }]))),
        (description_no_prefix, Some(json!(["always", { "tags": { "any": ["*description"] } }]))),
        (param_no_prefix, Some(json!(["any", { "tags": { "always": ["someOtherTag"] } }]))),
        ("/**@tag\nmissing\n */", None),
        (
            "/**\n * ```js\n @param fake\n * ```\n tail\n */",
            Some(json!(["any", {"tags": {"always": ["param"]}}])),
        ),
    ];

    let fix = vec![
        (param_no_prefix, param_with_prefix, None),
        (
            param_no_prefix,
            param_with_prefix,
            Some(json!(["any", { "tags": { "always": ["param"] } }])),
        ),
        (description_no_prefix, description_with_prefix, None),
        (
            "

        /**
         *
         Desc
         */
        function quux (foo) {
          // with spaces
        }
      ",
            "

        /**
         *
         * Desc
         */
        function quux (foo) {
          // with spaces
        }
      ",
            None,
        ),
        (
            description_with_prefix,
            "\n\n        /**\n         Desc\n         \n         */\n        function quux (foo) {\n          // with spaces\n        }\n      ",
            Some(json!(["never"])),
        ),
        (
            param_no_prefix,
            param_with_prefix,
            Some(json!(["always", { "tags": { "any": ["someOtherTag"] } }])),
        ),
        (
            param_with_prefix,
            param_no_prefix,
            Some(json!(["never", { "tags": { "always": ["someOtherTag"] } }])),
        ),
        (
            param_with_prefix,
            param_no_prefix,
            Some(json!(["always", { "tags": { "never": ["param"] } }])),
        ),
        (
            param_no_prefix,
            param_with_prefix,
            Some(json!(["never", { "tags": { "always": ["param"] } }])),
        ),
        (
            inline_closing_no_prefix,
            "
        /**
         * @param {Number} foo
         */function quux (foo) {
          // with spaces
        }
      ",
            None,
        ),
        (param_with_prefix, param_no_prefix, Some(json!(["never"]))),
        (
            "
        /**
          *@param {Number} foo
         */function quux (foo) {
          // with spaces
        }
      ",
            inline_closing_no_prefix,
            Some(json!(["never"])),
        ),
        (
            "
        /**
         * Adds.
         * @example
           if (a) {
             add(1, 2);
           }
         */
        function add (a, b) {}
      ",
            "
        /**
         * Adds.
         * @example
         * if (a) {
         *   add(1, 2);
         * }
         */
        function add (a, b) {}
      ",
            None,
        ),
        (
            "
        /**
         * Options:
           - first
             - nested
         * @returns {void}
         */
        function quux () {}
      ",
            "
        /**
         * Options:
         * - first
         *   - nested
         * @returns {void}
         */
        function quux () {}
      ",
            None,
        ),
        (
            "
        /**
         * @param {{
             a: string
           }} foo The foo.
         */
        function quux (foo) {}
      ",
            "
        /**
         * @param {{
         *   a: string
         * }} foo The foo.
         */
        function quux (foo) {}
      ",
            None,
        ),
        (
            "
        /**
         * Adds.
         * @example
         * if (a) {
         *   add(1, 2);
         * }
         */
        function add (a, b) {}
      ",
            "
        /**
         Adds.
         @example
         if (a) {
           add(1, 2);
         }
         */
        function add (a, b) {}
      ",
            Some(json!(["never"])),
        ),
        ("/**\r\n\ttext\r\n */", "/**\r\n * text\r\n */", None),
        (
            "const x = 1; /**\n @param name Description.\n */",
            "const x = 1; /**\n              * @param name Description.\n */",
            None,
        ),
        ("/**\n@param */", "/**\n * @param */", None),
        ("/**\nfirst\nsecond\n */", "/**\n * first\n * second\n */", None),
        (
            "/**\n * @param {{\n}} name Description\n */",
            "/**\n * @param {{\n * }} name Description\n */",
            None,
        ),
        (
            "/**\n * @param {{\n     x: string,\n * }} foo\n */",
            "/**\n * @param {{\n *   x: string,\n * }} foo\n */",
            None,
        ),
        (
            "/**\n * @param {{\n *    x: number,\n * }} foo\n */",
            "/**\n @param {{\n    x: number,\n }} foo\n */",
            Some(json!(["never"])),
        ),
        (
            "/**\n * @param\n * {{\nbar: Baz\n * }} foo\n */",
            "/**\n * @param\n * {{\n * bar: Baz\n * }} foo\n */",
            None,
        ),
        (
            "/** @param {{\n *\u{3000}x: number,\n }} options\n */",
            "/** @param {{\n x: number,\n }} options\n */",
            Some(json!(["never"])),
        ),
        (
            "/**\n Desc\n * @param {number} a\n */",
            "/**\n * Desc\n @param {number} a\n */",
            Some(json!(["always", { "tags": { "never": ["param"] } }])),
        ),
    ];
    let fail = fix.iter().map(|(source, _, options)| (*source, options.clone())).collect();
    Tester::new(RequireAsteriskPrefix::NAME, RequireAsteriskPrefix::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
