use rustc_hash::FxHashSet;
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::ast::CommentContent;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::Span;
use oxc_syntax::{identifier::is_white_space, line_terminator::is_line_terminator};

use crate::{
    config::JSDocMode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{jsdoc_tag_description, should_ignore_as_internal, should_ignore_as_private},
};

#[derive(Debug, Default, Clone, Deserialize)]
pub struct EscapeInlineTags(Box<EscapeInlineTagsConfig>);

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct EscapeInlineTagsConfig {
    /// Tag names that may appear unescaped in descriptions, without the `@` prefix.
    allowed_inline_tags: Vec<String>,
    /// Offer an automatic fix for unescaped tags.
    enable_fixer: bool,
    /// Escape the `@` with a backslash or enclose the whole tag in backticks.
    fix_type: EscapeStyle,
}

#[derive(Debug, Default, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum EscapeStyle {
    #[default]
    Backslash,
    Backticks,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports unescaped `@tag` references in JSDoc descriptions in TypeScript mode.
    /// Code spans, examples and scoped package references inside declaration links are allowed.
    ///
    /// ### Why is this bad?
    ///
    /// TypeScript documentation tools can interpret a bare `@name` in prose as a tag.
    /// Use an inline tag for a reference, or escape the `@` when it is literal text.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /** The scheduler runs the @monthly job. */
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /** The scheduler runs the `@monthly` job. */
    /// /** See {@link @scope/pkg#Scheduler} for details. */
    /// ```
    EscapeInlineTags,
    jsdoc,
    suspicious,
    recommended,
    conditional_fix,
    config = EscapeInlineTagsConfig,
    version = "next",
    short_description = "Require inline JSDoc tag references in prose to be escaped.",
);

impl Rule for EscapeInlineTags {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        if settings.mode != JSDocMode::TypeScript {
            return;
        }
        for comment in ctx.semantic().comments() {
            if !matches!(comment.content, CommentContent::Jsdoc | CommentContent::JsdocLegal) {
                continue;
            }
            let span = comment.content_span().shrink_left(1);
            let raw = ctx.source_range(span);
            if !raw.starts_with(js_whitespace) || !raw.contains('@') {
                continue;
            }
            let jsdoc = JSDoc::new(raw, span);
            if should_ignore_as_internal(&jsdoc, settings)
                || should_ignore_as_private(&jsdoc, settings)
            {
                continue;
            }
            let block = jsdoc.comment().span;
            let mut can_fix = self.0.enable_fixer;
            self.check_description(ctx.source_range(block), block.start, false, &mut can_fix, ctx);
            for tag in jsdoc.tags() {
                if tag.kind.parsed() == "example"
                    || !ctx.source_range(tag.comment().span).contains('@')
                {
                    continue;
                }
                if let Some((description, _)) = jsdoc_tag_description(tag, ctx) {
                    let mut start = tag.span.end - u32::try_from(description.len()).unwrap();
                    // Each line of a block tag has its own description token in comment-parser.
                    for line in description.split_inclusive('\n') {
                        self.check_description(line, start, true, &mut can_fix, ctx);
                        start += u32::try_from(line.len()).unwrap();
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Mention<'a> {
    name: &'a str,
    span: Span,
}

impl EscapeInlineTags {
    fn check_description(
        &self,
        text: &str,
        start: u32,
        tag_line: bool,
        can_fix: &mut bool,
        ctx: &LintContext,
    ) {
        if !text.contains('@') {
            return;
        }
        let mut mentions = Vec::new();
        let mut rest = text;
        let mut declaration_link = false;
        let last_brace = text.rfind('}');
        while let Some(index) = memchr::memchr3(b'@', b'`', b'}', rest.as_bytes()) {
            let offset = text.len() - rest.len() + index;
            let prefix = &text[..offset];
            rest = &text[offset + 1..];
            match text.as_bytes()[offset] {
                b'}' => declaration_link = false,
                b'`' => {
                    let run = rest.len() - rest.trim_start_matches('`').len() + 1;
                    rest = &rest[run - 1..];
                    if !prefix.ends_with('\\')
                        && let Some(after) = after_code_span(rest, run)
                    {
                        rest = after;
                    }
                }
                _ => {
                    let len = rest
                        .bytes()
                        .take_while(|&b| b.is_ascii_alphanumeric() || b == b'_')
                        .count();
                    let name = &rest[..len];
                    if prefix.ends_with('{') {
                        declaration_link =
                            matches!(name, "inheritDoc" | "link" | "linkcode" | "linkplain");
                    } else if !name.is_empty()
                        && (prefix.is_empty() || prefix.ends_with(js_whitespace))
                        && !self.0.allowed_inline_tags.iter().any(|allowed| allowed == name)
                        && !(declaration_link
                            && last_brace.is_some_and(|end| offset < end)
                            && is_scoped_package(rest))
                    {
                        let span = Span::sized(
                            start + u32::try_from(offset).unwrap(),
                            u32::try_from(len + 1).unwrap(),
                        );
                        mentions.push(Mention { name, span });
                    }
                    rest = &rest[len..];
                }
            }
        }
        let mut reported = FxHashSet::default();
        for mention in &mentions {
            // In a block tag the upstream rule escapes all occurrences of the name
            // on this line before it looks for the next name.
            if tag_line && !reported.insert(mention.name) {
                continue;
            }
            let name = mention.name;
            let diagnostic = unexpected_inline_tag(mention.span, name);
            // Upstream offers overlapping replacements of the entire block. A single
            // pass therefore fixes one name per block, including repeated occurrences.
            if std::mem::take(can_fix) {
                ctx.diagnostic_with_fix(diagnostic, |fixer| {
                    let fixer = fixer.for_multifix();
                    let mut fix = fixer.new_fix_with_capacity(1);
                    for m in mentions.iter().filter(|m| m.name == name) {
                        match self.0.fix_type {
                            EscapeStyle::Backslash => {
                                fix.push(fixer.insert_text_before_range(m.span, "\\"));
                            }
                            EscapeStyle::Backticks => {
                                fix.push(fixer.replace(m.span, format!("`@{name}`")));
                            }
                        }
                    }
                    fix.with_message(format!("Escape the inline reference to @{name}."))
                });
            } else {
                ctx.diagnostic(diagnostic);
            }
        }
    }
}

fn unexpected_inline_tag(span: Span, name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "Unexpected inline JSDoc tag. Did you mean to use {{@{name}}}, \\@{name}, or `@{name}`?"
    ))
    .with_label(span)
}

fn js_whitespace(ch: char) -> bool {
    is_white_space(ch) || is_line_terminator(ch)
}

fn after_code_span(mut rest: &str, delimiter_len: usize) -> Option<&str> {
    while let Some(index) = rest.find('`') {
        let ticks = &rest[index..];
        rest = ticks.trim_start_matches('`');
        if ticks.len() - rest.len() == delimiter_len {
            return Some(rest);
        }
    }
    None
}

fn is_scoped_package(text: &str) -> bool {
    fn package_char(b: u8) -> bool {
        b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-')
    }
    let scope = text.bytes().take_while(|&b| package_char(b)).count();
    scope > 0
        && text[scope..]
            .strip_prefix('/')
            .and_then(|pkg| pkg.bytes().next())
            .is_some_and(package_char)
}

#[test]
fn test() {
    use crate::tester::Tester;
    use serde_json::json;

    // https://github.com/gajus/eslint-plugin-jsdoc/blob/cf577f770cb20c54647f53d28db50088c1aae934/test/rules/assertions/escapeInlineTags.js
    let pass = vec![
        (
            "/**\n * @file Main CLI that is run via the `npm init @eslint/config` command.\n */",
            None,
            None,
        ),
        ("/**\n * @param value Run ``npm `init` @eslint/config``.\n */", None, None),
        ("/**\n * A description with an escaped \\@tag.\n */", None, None),
        ("/**\n * A description with a markdown `@tag`.\n */", None, None),
        ("/**\n * A description with a non@tag.\n */", None, None),
        ("/**\n * @param {SomeType} aName A description with an escaped \\@tag.\n */", None, None),
        ("/**\n * @param {SomeType} aName A description with a markdown `@tag`.\n */", None, None),
        ("/**\n * @param {SomeType} aName A description with a non@tag.\n */", None, None),
        ("/**\n * {@link https://example.com}\n */", None, None),
        ("/**\n * A description with a {@link https://example.com}\n */", None, None),
        (
            "/**\n * Use this CodeMirror {@link @codemirror/state#StateField} reference.\n */",
            None,
            None,
        ),
        ("/**\n * @someTag {@link https://example.com}\n */", None, None),
        ("/**\n * @param {SomeType} aName {@link https://example.com}\n */", None, None),
        (
            "/**\n * @param {SomeType} aName {@inheritDoc @scope-name/pkg-name#Member}\n */",
            None,
            None,
        ),
        (
            "/**\n * @param {SomeType} aName A description with a {@link https://example.com}.\n */",
            None,
            None,
        ),
        (
            "/**\n * A description with a multi-line inline tag {@link\n * @scope/pkg#Member} reference.\n */",
            None,
            None,
        ),
        ("/**\n * @example\n * Here are some unescaped tags: @yearly, @monthly\n */", None, None),
        (
            "/**\n * Whether to include a @yearly, @monthly etc text labels in the generated expression.\n */",
            None,
            Some(json!({"settings": {"jsdoc": {"mode": "jsdoc"}}})),
        ),
    ];
    let fix = vec![
        (
            "const v = 1; /** Use @tag, then @tagPrefix. */",
            "const v = 1; /** Use `@tag`, then @tagPrefix. */",
            Some(json!([{ "enableFixer": true, "fixType": "backticks" }])),
        ),
        (
            "/**\r\n * Use @tag.\r\n */",
            "/**\r\n * Use \\@tag.\r\n */",
            Some(json!([{ "enableFixer": true }])),
        ),
        (
            "/**\n *\n * Whether to include a @yearly, @monthly etc text labels in the generated expression.\n */",
            "/**\n *\n * Whether to include a \\@yearly, @monthly etc text labels in the generated expression.\n */",
            Some(json!([{"enableFixer": true}])),
        ),
        (
            "/**\n * Some text\n * Whether to include a @yearly, @monthly etc text labels in the generated expression.\n */",
            "/**\n * Some text\n * Whether to include a \\@yearly, @monthly etc text labels in the generated expression.\n */",
            Some(json!([{"enableFixer": true}])),
        ),
        (
            "/**\n * Whether to include a @yearly, @yearly etc text labels in the generated expression.\n */",
            "/**\n * Whether to include a \\@yearly, \\@yearly etc text labels in the generated expression.\n */",
            Some(json!([{"enableFixer": true}])),
        ),
        (
            "/**\n * Whether to include a @yearly,\n * or @yearly etc text labels in the generated expression.\n */",
            "/**\n * Whether to include a \\@yearly,\n * or \\@yearly etc text labels in the generated expression.\n */",
            Some(json!([{"enableFixer": true}])),
        ),
        (
            "/**\n * Whether to include a @yearly, @monthly etc text labels in the generated expression.\n */",
            "/**\n * Whether to include a `@yearly`, @monthly etc text labels in the generated expression.\n */",
            Some(
                json!([{"allowedInlineTags": ["monthly"], "enableFixer": true, "fixType": "backticks"}]),
            ),
        ),
        (
            "/**\n * Some description @sth\n */",
            "/**\n * Some description \\@sth\n */",
            Some(json!([{"enableFixer": true}])),
        ),
        (
            "/**\n * @param includeNonStandard Whether to include a @yearly, @monthly etc text labels in the generated expression.\n */",
            "/**\n * @param includeNonStandard Whether to include a \\@yearly, @monthly etc text labels in the generated expression.\n */",
            Some(json!([{"enableFixer": true}])),
        ),
        (
            "/**\n * Some description @scope and {@link @scope/pkg#Member}\n */",
            "/**\n * Some description \\@scope and {@link @scope/pkg#Member}\n */",
            Some(json!([{"enableFixer": true}])),
        ),
        (
            "/**\n * Some description {@example @scope/pkg}\n */",
            "/**\n * Some description {@example \\@scope/pkg}\n */",
            Some(json!([{"enableFixer": true}])),
        ),
        (
            "/**\n * Some description {@link @scope/pkg#Member\n */",
            "/**\n * Some description {@link \\@scope/pkg#Member\n */",
            Some(json!([{"enableFixer": true}])),
        ),
        (
            "/**\n * Some description {@ @scope/pkg}\n */",
            "/**\n * Some description {@ \\@scope/pkg}\n */",
            Some(json!([{"enableFixer": true}])),
        ),
        (
            "/**\n * @param includeNonStandard Whether to include a @yearly, @monthly etc text labels in the generated expression.\n */",
            "/**\n * @param includeNonStandard Whether to include a `@yearly`, @monthly etc text labels in the generated expression.\n */",
            Some(
                json!([{"allowedInlineTags": ["monthly"], "enableFixer": true, "fixType": "backticks"}]),
            ),
        ),
        (
            "/**\n * @param aName @sth\n */",
            "/**\n * @param aName \\@sth\n */",
            Some(json!([{"enableFixer": true}])),
        ),
        (
            "/**\n * @param aName @sth\n *   and @another\n * @param anotherName @yetAnother\n */",
            "/**\n * @param aName \\@sth\n *   and @another\n * @param anotherName @yetAnother\n */",
            Some(json!([{"enableFixer": true}])),
        ),
    ];
    let mut fail = vec![
        ("/**\n * @file Use @outside before `npm init @eslint/config`.\n */", None, None),
        ("/**\n * @file Run `npm init @eslint/config` with @outside.\n */", None, None),
        ("/**\n * @file Run `npm init @eslint/config without a closing backtick.\n */", None, None),
        ("/**\n * @file Literal \\`npm init @eslint/config` text.\n */", None, None),
        ("/**\n * Some description @sth\n */", Some(json!([{"enableFixer": false}])), None),
        ("/**\n * @param aName @sth\n */", Some(json!([{"enableFixer": false}])), None),
    ];
    fail.extend(fix.iter().map(|(source, _, config)| (*source, config.clone(), None)));
    Tester::new(EscapeInlineTags::NAME, EscapeInlineTags::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
