use memchr::{memchr, memchr_iter};
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{AstKind, ast::RegExpFlags};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_regular_expression::{
    ast::{Character, CharacterClass},
    visit::{RegExpAstKind, Visit},
};
use oxc_semantic::NodeId;
use oxc_span::Span;

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn no_useless_escape_diagnostic(escape_char: char, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Unnecessary escape character {escape_char:?}")).with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct NoUselessEscape(Box<NoUselessEscapeConfig>);

impl std::ops::Deref for NoUselessEscape {
    type Target = NoUselessEscapeConfig;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoUselessEscapeConfig {
    /// An array of characters that are allowed to be escaped unnecessarily in regexes.
    /// For example, setting this to `["#"]` allows `\#` in regexes.
    ///
    /// Each string in this array must be a single character.
    allow_regex_characters: Vec<char>,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow unnecessary escape characters.
    ///
    /// ### Why is this bad?
    ///
    /// Escaping characters unnecessarily has no effect on the behavior of strings or regexes,
    /// and can make code harder to read and understand by adding unnecessary complexity.
    /// This applies to string literals, template literals, and regular expressions.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// "\'";
    /// '\"';
    /// "\#";
    /// "\e";
    /// `\"`;
    /// `\"${foo}\"`;
    /// `\#{foo}`;
    /// /\!/;
    /// /\@/;
    /// /[\[]/;
    /// /[a-z\-]/;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// "\"";
    /// '\'';
    /// "\x12";
    /// "\u00a9";
    /// "\371";
    /// "xs\u2111";
    /// `\``;
    /// `\${${foo}}`;
    /// `$\{${foo}}`;
    /// /\\/g;
    /// /\t/g;
    /// /\w\$\*\^\./;
    /// /[[]/;
    /// /[\]]/;
    /// /[a-z-]/;
    /// ```
    NoUselessEscape,
    eslint,
    correctness,
    recommended,
    dangerous_suggestion,
    config = NoUselessEscapeConfig,
    version = "0.0.5",
    short_description = "Disallow unnecessary escape characters.",
);

impl Rule for NoUselessEscape {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::RegExpLiteral(literal)
                if literal.regex.pattern.text.len() + literal.regex.flags.iter().count()
                    != literal.span.size() as usize =>
            {
                if let Some(pattern) = &literal.regex.pattern.pattern
                    && memchr(b'\\', literal.regex.pattern.text.as_bytes()).is_some()
                {
                    let mut finder = UselessEscapeFinder {
                        useless_escape_spans: vec![],
                        character_classes: vec![],
                        unicode_sets: literal.regex.flags.contains(RegExpFlags::V),
                        source_text: ctx.source_text(),
                    };
                    finder.visit_pattern(pattern);
                    for span in finder.useless_escape_spans {
                        let c = span.source_text(ctx.source_text()).chars().last().unwrap();

                        if self.allow_regex_characters.contains(&c)
                            || escapes_script_end_tag(ctx, span.start as usize)
                        {
                            continue;
                        }

                        ctx.diagnostic_with_suggestion(
                            no_useless_escape_diagnostic(c, span),
                            |fixer| fixer.replace(span, c.to_string()),
                        );
                    }
                }
            }
            AstKind::StringLiteral(literal) => check(
                ctx,
                node.id(),
                literal.span.start,
                &check_string(literal.span.source_text(ctx.source_text())),
            ),
            AstKind::TemplateLiteral(literal) if !matches!(ctx.nodes().parent_kind(node.id()), AstKind::TaggedTemplateExpression(expr) if expr.quasi.span == literal.span) => {
                for template_element in &literal.quasis {
                    check(
                        ctx,
                        node.id(),
                        template_element.span.start - 1,
                        &check_template(template_element.span.source_text(ctx.source_text())),
                    );
                }
            }
            _ => {}
        }
    }

    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }
}

fn is_within_jsx_attribute(id: NodeId, ctx: &LintContext) -> bool {
    matches!(ctx.nodes().parent_kind(id), AstKind::JSXAttribute(_))
}

#[expect(clippy::cast_possible_truncation)]
fn check(ctx: &LintContext<'_>, node_id: NodeId, start: u32, offsets: &[usize]) {
    let source_text = ctx.source_text();
    for offset in offsets {
        let offset = start as usize + offset;
        if escapes_script_end_tag(ctx, offset - 1) {
            continue;
        }
        let c = source_text[offset..].chars().next().unwrap();
        let offset = offset as u32;
        let len = c.len_utf8() as u32;

        if !is_within_jsx_attribute(node_id, ctx) {
            let span = Span::new(offset - 1, offset + len);
            let fix_kind = match ctx.nodes().parent_kind(node_id) {
                AstKind::Directive(directive) if directive.expression.value == "use strict" => {
                    FixKind::DangerousSuggestion
                }
                _ => FixKind::Suggestion,
            };
            ctx.diagnostic_with_fix_of_kind(
                no_useless_escape_diagnostic(c, span),
                fix_kind,
                |fixer| fixer.replace(span, c.to_string()),
            );
        }
    }
}

// HTML recognizes the end tag even in JS strings, templates and regexes.
// Consider escapes together, since a single fix pass can remove several.
fn escapes_script_end_tag(ctx: &LintContext<'_>, backslash: usize) -> bool {
    const END_TAG: &[u8] = b"</script";

    if !ctx.is_html_script() {
        return false;
    }

    let bytes = ctx.source_text().as_bytes();
    let start = backslash.saturating_sub(END_TAG.len() * 2);
    let Some(offset) = bytes[start..backslash].iter().rposition(|&b| b == b'<') else {
        return false;
    };
    let mut i = start + offset;
    for expected in END_TAG {
        if bytes.get(i) == Some(&b'\\') {
            i += 1;
        }
        if !bytes.get(i).is_some_and(|b| b.eq_ignore_ascii_case(expected)) {
            return false;
        }
        i += 1;
    }
    if bytes.get(i) == Some(&b'\\') {
        i += 1;
    }
    i >= backslash
        && bytes.get(i).is_some_and(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'>'))
}

const REGEX_GENERAL_ESCAPES: &str = "\\bcdDfnpPrsStvwWxu0123456789]";
const REGEX_NON_CHARCLASS_ESCAPES: &str = "\\bcdDfnpPrsStvwWxu0123456789]^/.$*+?[{}|()Bk";
const REGEX_CLASSSET_CHARACTER_ESCAPES: &str = "\\bcdDfnpPrsStvwWxu0123456789]q/[{}|()-";
const REGEX_CLASS_SET_RESERVED_DOUBLE_PUNCTUATOR: &str = "!#$%&*+,.:;<=>?@^`~";

fn check_character(
    source_text: &str,
    character: &Character,
    character_class: Option<&CharacterClass>,
    unicode_sets: bool,
) -> Option<Span> {
    let char_text = character.span.source_text(source_text);
    // The character is escaped if it has at least two characters and the first character is a backslash
    let is_escaped = char_text.starts_with('\\') && char_text.len() >= 2;
    if !is_escaped {
        return None;
    }
    let span = character.span;
    let escape_char = char_text.chars().nth(1).unwrap();
    let escapes = if character_class.is_some() {
        if unicode_sets { REGEX_CLASSSET_CHARACTER_ESCAPES } else { REGEX_GENERAL_ESCAPES }
    } else {
        REGEX_NON_CHARCLASS_ESCAPES
    };
    if escapes.contains(escape_char) {
        return None;
    }

    if let Some(class) = character_class {
        if escape_char == '^' {
            /* The '^' character is also a special case; it must always be escaped outside of character classes, but
             * it only needs to be escaped in character classes if it's at the beginning of the character class. To
             * account for this, consider it to be a valid escape character outside of character classes, and filter
             * out '^' characters that appear at the start of a character class.
             * (From ESLint source: https://github.com/eslint/eslint/blob/v9.9.1/lib/rules/no-useless-escape.js)
             */
            if class.span.start + 1 == span.start {
                return None;
            }
        }
        if unicode_sets {
            if REGEX_CLASS_SET_RESERVED_DOUBLE_PUNCTUATOR.contains(escape_char) {
                if let Some(prev_char) = source_text[span.end as usize..].chars().next() {
                    // Escaping is valid when it is a reserved double punctuator
                    if prev_char == escape_char {
                        return None;
                    }
                }
                if let Some(prev_prev_char) = source_text[..span.start as usize].chars().next_back()
                    && prev_prev_char == escape_char
                {
                    if escape_char != '^' {
                        return None;
                    }

                    // Escaping caret is unnecessary if the previous character is a `negate` caret(`^`).
                    if !class.negative {
                        return None;
                    }

                    let caret_index = class.span.start + 1;
                    if caret_index < span.start - 1 {
                        return None;
                    }
                }
            }
        } else if escape_char == '-' {
            /* The '-' character is a special case, because it's only valid to escape it if it's in a character
             * class, and is not at either edge of the character class. To account for this, don't consider '-'
             * characters to be valid in general, and filter out '-' characters that appear in the middle of a
             * character class.
             * (From ESLint source: https://github.com/eslint/eslint/blob/v9.9.1/lib/rules/no-useless-escape.js)
             */
            if class.span.start + 1 != span.start && span.end != class.span.end - 1 {
                return None;
            }
        }
    }

    Some(span)
}

const VALID_STRING_ESCAPES: &str = "\\nrvtbfux\n\r\u{2028}\u{2029}";

fn check_string(string: &str) -> Vec<usize> {
    if string.len() <= 1 {
        return vec![];
    }

    let quote_char = string.chars().next().unwrap();
    let bytes = &string.as_bytes()[1..string.len() - 1];

    let mut offsets = vec![];
    let mut escaped_backslash_offset = None;
    for offset in memchr_iter(b'\\', bytes) {
        if escaped_backslash_offset == Some(offset) {
            continue;
        }
        escaped_backslash_offset = Some(offset + 1);

        // Safety:
        // The offset comes from a utf8 checked string

        let s = unsafe { std::str::from_utf8_unchecked(&bytes[offset..]) };
        if let Some(c) = s.chars().nth(1)
            && !(c == quote_char || c.is_ascii_digit() || VALID_STRING_ESCAPES.contains(c))
        {
            // +1 for skipping the first string quote `"`
            // +1 for skipping the escape char `\\`
            offsets.push(offset + 2);
        }
    }

    offsets
}

fn check_template(string: &str) -> Vec<usize> {
    if string.len() <= 1 || memchr(b'\\', string.as_bytes()).is_none() {
        return vec![];
    }

    let mut offsets = vec![];
    let mut in_escape = false;
    let mut prev_non_escape_char = '`';
    let mut byte_offset = 1;

    let mut chars = string.chars().peekable();

    while let Some(c) = chars.next() {
        byte_offset += c.len_utf8();

        if in_escape {
            in_escape = false;
            match c {
                c if c.is_ascii_digit() || c == '`' => { /* noop */ }
                '{' => {
                    if prev_non_escape_char != '$' {
                        offsets.push(byte_offset - c.len_utf8());
                    }
                }
                '$' => {
                    if chars.peek().is_some_and(|c| *c != '{') {
                        offsets.push(byte_offset - c.len_utf8());
                    }
                }
                c if !VALID_STRING_ESCAPES.contains(c) => {
                    offsets.push(byte_offset - c.len_utf8());
                }
                _ => {}
            }
            prev_non_escape_char = c;
        } else if c == '\\' {
            in_escape = true;
        } else {
            prev_non_escape_char = c;
        }
    }

    offsets
}

struct UselessEscapeFinder<'a> {
    useless_escape_spans: Vec<Span>,
    character_classes: Vec<&'a CharacterClass<'a>>,
    unicode_sets: bool,
    source_text: &'a str,
}

impl<'a> Visit<'a> for UselessEscapeFinder<'a> {
    fn enter_node(&mut self, kind: RegExpAstKind<'a>) {
        if let RegExpAstKind::CharacterClass(class) = kind {
            self.character_classes.push(class);
        }
    }

    fn leave_node(&mut self, kind: RegExpAstKind<'a>) {
        if let RegExpAstKind::CharacterClass(_) = kind {
            self.character_classes.pop();
        }
    }

    fn visit_character(&mut self, ch: &Character) {
        let character_class = self.character_classes.last().copied();
        if let Some(span) =
            check_character(self.source_text, ch, character_class, self.unicode_sets)
        {
            self.useless_escape_spans.push(span);
        }
    }
}

#[test]
fn test() {
    use crate::{
        FixKind,
        tester::{ExpectFixTestCase, Tester},
    };

    let pass = vec![
        ("var foo = /\\./", None),
        (r"const s = '\\\\a';", None),
        ("var foo = /\\//g", None),
        (r#"var foo = /""/"#, None),
        ("var foo = /''/", None),
        ("var foo = /([A-Z])\\t+/g", None),
        ("var foo = /([A-Z])\\n+/g", None),
        ("var foo = /([A-Z])\\v+/g", None),
        ("var foo = /\\D/", None),
        ("var foo = /\\W/", None),
        ("var foo = /\\w/", None),
        ("var foo = /\\\\/g", None),
        ("var foo = /\\w\\$\\*\\./", None),
        ("var foo = /\\^\\+\\./", None),
        ("var foo = /\\|\\}\\{\\./", None),
        ("var foo = /]\\[\\(\\)\\//", None),
        (r#"var foo = "\x123""#, None),
        (r#"var foo = "\u00a9""#, None),
        (r#"var foo = "\377""#, None),
        (r#"var foo = "\"""#, None),
        (r#"var foo = "xs\u2111""#, None),
        (r#"var foo = "foo \\ bar";"#, None),
        (r#"var foo = "\t";"#, None),
        (r#"var foo = "foo \b bar";"#, None),
        ("var foo = '\\n';", None),
        ("var foo = 'foo \\r bar';", None),
        ("var foo = '\\v';", None),
        ("var foo = '\\f';", None),
        ("var foo = '\\\n';", None),
        ("var foo = '\\\r\n';", None),
        (r#"<foo attr="\d"/>"#, None), // { "parserOptions": { "ecmaFeatures": { "jsx": true } } },
        ("<div> Testing: \\ </div>", None), // { "parserOptions": { "ecmaFeatures": { "jsx": true } } },
        ("<div> Testing: &#x5C </div>", None), // { "parserOptions": { "ecmaFeatures": { "jsx": true } } },
        ("<foo attr='\\d'></foo>", None), // { "parserOptions": { "ecmaFeatures": { "jsx": true } } },
        ("<> Testing: \\ </>", None), // { "parserOptions": { "ecmaFeatures": { "jsx": true } } },
        ("<> Testing: &#x5C </>", None), // { "parserOptions": { "ecmaFeatures": { "jsx": true } } },
        ("var foo = `\\x123`", None),    // { "ecmaVersion": 6 },
        ("var foo = `\\u00a9`", None),   // { "ecmaVersion": 6 },
        ("var foo = `xs\\u2111`", None), // { "ecmaVersion": 6 },
        ("var foo = `foo \\\\ bar`;", None), // { "ecmaVersion": 6 },
        ("var foo = `\\t`;", None),      // { "ecmaVersion": 6 },
        ("var foo = `foo \\b bar`;", None), // { "ecmaVersion": 6 },
        ("var foo = `\\n`;", None),      // { "ecmaVersion": 6 },
        ("var foo = `foo \\r bar`;", None), // { "ecmaVersion": 6 },
        ("var foo = `\\v`;", None),      // { "ecmaVersion": 6 },
        ("var foo = `\\f`;", None),      // { "ecmaVersion": 6 },
        ("var foo = `\\\n`;", None),     // { "ecmaVersion": 6 },
        ("var foo = `\\\r\n`;", None),   // { "ecmaVersion": 6 },
        ("var foo = `${foo} \\x123`", None), // { "ecmaVersion": 6 },
        ("var foo = `${foo} \\u00a9`", None), // { "ecmaVersion": 6 },
        ("var foo = `${foo} xs\\u2111`", None), // { "ecmaVersion": 6 },
        ("var foo = `${foo} \\\\ ${bar}`;", None), // { "ecmaVersion": 6 },
        ("var foo = `${foo} \\b ${bar}`;", None), // { "ecmaVersion": 6 },
        ("var foo = `${foo}\\t`;", None), // { "ecmaVersion": 6 },
        ("var foo = `${foo}\\n`;", None), // { "ecmaVersion": 6 },
        ("var foo = `${foo}\\r`;", None), // { "ecmaVersion": 6 },
        ("var foo = `${foo}\\v`;", None), // { "ecmaVersion": 6 },
        ("var foo = `${foo}\\f`;", None), // { "ecmaVersion": 6 },
        ("var foo = `${foo}\\\n`;", None), // { "ecmaVersion": 6 },
        ("var foo = `${foo}\\\r\n`;", None), // { "ecmaVersion": 6 },
        ("var foo = `\\``", None),       // { "ecmaVersion": 6 },
        ("var foo = `\\`${foo}\\``", None), // { "ecmaVersion": 6 },
        ("var foo = `\\${{${foo}`;", None), // { "ecmaVersion": 6 },
        ("var foo = `$\\{{${foo}`;", None), // { "ecmaVersion": 6 },
        ("var foo = String.raw`\\.`", None), // { "ecmaVersion": 6 },
        ("var foo = myFunc`\\.`", None), // { "ecmaVersion": 6 },
        (r"var foo = /[\d]/", None),
        (r"var foo = /[a\-b]/", None),
        (r"var foo = /foo\?/", None),
        (r"var foo = /example\.com/", None),
        (r"var foo = /foo\|bar/", None),
        (r"var foo = /\^bar/", None),
        (r"var foo = /[\^bar]/", None),
        (r"var foo = /\(bar\)/", None),
        (r"var foo = /[[\]]/", None),
        (r"var foo = /[[]\./", None),
        (r"var foo = /[\]\]]/", None),
        (r"var foo = /\[abc]/", None),
        (r"var foo = /\[foo\.bar]/", None),
        (r"var foo = /vi/m", None),
        (r"var foo = /\B/", None),
        (r"var foo = /\0/", None),
        ("var foo = /\\1/", None),
        ("var foo = /(a)\\1/", None),
        ("var foo = /(a)\\12/", None),
        ("var foo = /[\\0]/", None),
        ("var foo = 'foo \\  bar'", None),
        ("var foo = 'foo \\  bar'", None),
        (r"/]/", None),
        (r"/\]/", None),
        (r"/\]/u", None), // { "ecmaVersion": 6 },
        (r"var foo = /foo\]/", None),
        (r"var foo = /[[]\]/", None),
        (r"var foo = /\[foo\.bar\]/", None),
        // ES2018
        (r"var foo = /(?<a>)\k<a>/", None), // { "ecmaVersion": 2018 },
        (r"var foo = /(\\?<a>)/", None),    // { "ecmaVersion": 2018 },
        (r"var foo = /\p{ASCII}/u", None),  // { "ecmaVersion": 2018 },
        (r"var foo = /\P{ASCII}/u", None),  // { "ecmaVersion": 2018 },
        (r"var foo = /[\p{ASCII}]/u", None), // { "ecmaVersion": 2018 },
        (r"var foo = /[\P{ASCII}]/u", None), // { "ecmaVersion": 2018 },
        // Carets
        (r"/[^^]/", None),
        (r"/[^^]/u", None), // { "ecmaVersion": 2015 },
        // ES2024
        (r"/[\q{abc}]/v", None), // { "ecmaVersion": 2024 },
        (r"/[\(]/v", None),      // { "ecmaVersion": 2024 },
        (r"/[\)]/v", None),      // { "ecmaVersion": 2024 },
        (r"/[\{]/v", None),      // { "ecmaVersion": 2024 },
        (r"/[\]]/v", None),      // { "ecmaVersion": 2024 },
        (r"/[\}]/v", None),      // { "ecmaVersion": 2024 },
        (r"/[\/]/v", None),      // { "ecmaVersion": 2024 },
        (r"/[\-]/v", None),      // { "ecmaVersion": 2024 },
        (r"/[\|]/v", None),      // { "ecmaVersion": 2024 },
        (r"/[\$$]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\&&]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\!!]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\##]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\%%]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\**]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\++]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\,,]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\..]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\::]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\;;]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\<<]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\==]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\>>]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\??]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\@@]/v", None),     // { "ecmaVersion": 2024 },
        ("/[\\``]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[\~~]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[^\^^]/v", None),    // { "ecmaVersion": 2024 },
        (r"/[_\^^]/v", None),    // { "ecmaVersion": 2024 },
        (r"/[$\$]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[&\&]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[!\!]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[#\#]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[%\%]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[*\*]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[+\+]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[,\,]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[.\.]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[:\:]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[;\;]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[<\<]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[=\=]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[>\>]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[?\?]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[@\@]/v", None),     // { "ecmaVersion": 2024 },
        ("/[`\\`]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[~\~]/v", None),     // { "ecmaVersion": 2024 },
        (r"/[^^\^]/v", None),    // { "ecmaVersion": 2024 },
        (r"/[_^\^]/v", None),    // { "ecmaVersion": 2024 },
        (r"/[\&&&\&]/v", None),  // { "ecmaVersion": 2024 },
        (r"/[[\-]\-]/v", None),  // { "ecmaVersion": 2024 },
        (r"/[\^]/v", None),      // { "ecmaVersion": 2024 },
        // multi-byte characters earlier in the source must not shift the lookaround
        ("const s = \"⚓💥⚓\";\n/[\\&&]/v", None),
        ("const s = \"⚓💥⚓\";\n/[&\\&]/v", None),
        ("var foo = /\\#/;", Some(serde_json::json!([{ "allowRegexCharacters": ["#"] }]))),
        ("var foo = /\\;/;", Some(serde_json::json!([{ "allowRegexCharacters": [";"] }]))),
        ("var foo = /\\#\\;/;", Some(serde_json::json!([{ "allowRegexCharacters": ["#", ";"] }]))),
        (r"var foo = /[ab\-]/", Some(serde_json::json!([{ "allowRegexCharacters": ["-"] }]))),
        (r"var foo = /[\-ab]/", Some(serde_json::json!([{ "allowRegexCharacters": ["-"] }]))),
        (r"var foo = /[ab\?]/", Some(serde_json::json!([{ "allowRegexCharacters": ["?"] }]))),
        (r"var foo = /[ab\.]/", Some(serde_json::json!([{ "allowRegexCharacters": ["."] }]))),
        (r"var foo = /[a\|b]/", Some(serde_json::json!([{ "allowRegexCharacters": ["|"] }]))),
        (r"var foo = /\-/", Some(serde_json::json!([{ "allowRegexCharacters": ["-"] }]))),
        (r"var foo = /[\-]/", Some(serde_json::json!([{ "allowRegexCharacters": ["-"] }]))),
        (r"var foo = /[ab\$]/", Some(serde_json::json!([{ "allowRegexCharacters": ["$"] }]))),
        (r"var foo = /[\(paren]/", Some(serde_json::json!([{ "allowRegexCharacters": ["("] }]))),
        (r"var foo = /[\[]/", Some(serde_json::json!([{ "allowRegexCharacters": ["["] }]))),
        (r"var foo = /[\/]/", Some(serde_json::json!([{ "allowRegexCharacters": ["/"] }]))),
        (r"var foo = /[\B]/", Some(serde_json::json!([{ "allowRegexCharacters": ["B"] }]))),
        (r"var foo = /[a][\-b]/", Some(serde_json::json!([{ "allowRegexCharacters": ["-"] }]))),
        (r"var foo = /\-[]/", Some(serde_json::json!([{ "allowRegexCharacters": ["-"] }]))),
        (r"var foo = /[a\^]/", Some(serde_json::json!([{ "allowRegexCharacters": ["^"] }]))),
        (r"/[^\^]/", Some(serde_json::json!([{ "allowRegexCharacters": ["^"] }]))),
        (r"/[^\^]/u", Some(serde_json::json!([{ "allowRegexCharacters": ["^"] }]))), // { "ecmaVersion": 2015 },
        (r"/[\$]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["$"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\&\&]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["&"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\!!]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["!"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\##]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["#"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\%%]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["%"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\*\*]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["*"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\+\+]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["+"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\,,]/v", Some(serde_json::json!([{ "allowRegexCharacters": [","] }]))), // { "ecmaVersion": 2024 },
        (r"/[\..]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["."] }]))), // { "ecmaVersion": 2024 },
        (r"/[\:\:]/v", Some(serde_json::json!([{ "allowRegexCharacters": [":"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\;\;]/v", Some(serde_json::json!([{ "allowRegexCharacters": [";"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\<\<]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["<"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\=\=]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["="] }]))), // { "ecmaVersion": 2024 },
        (r"/[\>\>]/v", Some(serde_json::json!([{ "allowRegexCharacters": [">"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\?\?]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["?"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\@\@]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["@"] }]))), // { "ecmaVersion": 2024 },
        ("/[\\``]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["`"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\~\~]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["~"] }]))), // { "ecmaVersion": 2024 },
        (r"/[^\^\^]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["^"] }]))), // { "ecmaVersion": 2024 },
        (r"/[_\^\^]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["^"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\&\&&\&]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["&"] }]))), // { "ecmaVersion": 2024 },
        (r"/[\p{ASCII}--\.]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["."] }]))), // { "ecmaVersion": 2024 },
        (r"/[\p{ASCII}&&\.]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["."] }]))), // { "ecmaVersion": 2024 },
        (r"/[\.--[.&]]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["."] }]))), // { "ecmaVersion": 2024 },
        (r"/[\.&&[.&]]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["."] }]))), // { "ecmaVersion": 2024 },
        (r"/[\.--\.--\.]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["."] }]))), // { "ecmaVersion": 2024 },
        (r"/[\.&&\.&&\.]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["."] }]))), // { "ecmaVersion": 2024 },
        (r"/[[\.&]--[\.&]]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["."] }]))), // { "ecmaVersion": 2024 },
        (r"/[[\.&]&&[\.&]]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["."] }]))), // { "ecmaVersion": 2024 }
        (r"const template = `plain ${value} text`; const re = /[a-z]+/;", None),
    ];

    let fail = vec![
        ("var foo = /\\#/;", None),
        ("var foo = /\\;/;", None),
        (r#"var foo = "\'";"#, None),
        (r#"var foo = "\#/";"#, None),
        (r#"var foo = "\a""#, None),
        (r#"var foo = "\B";"#, None),
        (r"const s = '\\\a';", None),
        (r"const s = '\\\\\a';", None),
        (r#"var foo = "\@";"#, None),
        (r#"var foo = "foo \a bar";"#, None),
        (r#"var foo = '\"';"#, None),
        ("var foo = '\\#';", None),
        ("var foo = '\\$';", None),
        ("var foo = '\\p';", None),
        ("var foo = '\\p\\a\\@';", None),
        (r#"<foo attr={"\d"}/>"#, None), // { "parserOptions": { "ecmaFeatures": { "jsx": true } } },
        ("var foo = '\\`';", None),
        (r#"var foo = `\"`;"#, None), // { "ecmaVersion": 6 },
        ("var foo = `\\'`;", None),   // { "ecmaVersion": 6 },
        ("var foo = `\\#`;", None),   // { "ecmaVersion": 6 },
        ("var foo = '\\`foo\\`';", None),
        (r#"var foo = `\"${foo}\"`;"#, None), // { "ecmaVersion": 6 },
        ("var foo = `\\'${foo}\\'`;", None),  // { "ecmaVersion": 6 },
        ("var foo = `\\#${foo}`;", None),     // { "ecmaVersion": 6 },
        ("let foo = '\\ ';", None),           // { "ecmaVersion": 6 },
        ("let foo = /\\ /;", None),           // { "ecmaVersion": 6 },
        ("var foo = `\\$\\{{${foo}`;", None), // { "ecmaVersion": 6 },
        ("var foo = `\\$a${foo}`;", None),    // { "ecmaVersion": 6 },
        ("var foo = `a\\{{${foo}`;", None),   // { "ecmaVersion": 6 },
        (r"var foo = /[ab\-]/", None),
        (r"var foo = /[\-ab]/", None),
        (r"var foo = /[ab\?]/", None),
        (r"var foo = /[ab\.]/", None),
        (r"var foo = /[a\|b]/", None),
        (r"var foo = /\-/", None),
        (r"var foo = /[\-]/", None),
        (r"var foo = /[ab\$]/", None),
        (r"var foo = /[\(paren]/", None),
        (r"var foo = /[\[]/", None),
        (r"var foo = /[\/]/", None),
        (r"var foo = /[\B]/", None),
        (r"var foo = /[a][\-b]/", None),
        (r"var foo = /\-[]/", None),
        (r"var foo = /[a\^]/", None),
        (
            "`multiline template
			literal with useless \\escape`",
            None,
        ), // { "ecmaVersion": 6 },
        (
            "`multiline template
			literal with useless \\escape`",
            None,
        ), // { "ecmaVersion": 6 },
        (
            "`template literal with line continuation \\
			and useless \\escape`",
            None,
        ), // { "ecmaVersion": 6 },
        (
            "`template literal with line continuation \\
			and useless \\escape`",
            None,
        ), // { "ecmaVersion": 6 },
        ("`template literal with mixed linebreaks \r\r\n\n\\and useless escape`", None), // { "ecmaVersion": 6 },
        (
            "`template literal with mixed linebreaks in line continuations \\\n\\\r\\\r\n\\and useless escape`",
            None,
        ), // { "ecmaVersion": 6 },
        ("`\\a```", None), // { "ecmaVersion": 6 },
        (r#""use\ strict";"#, None),
        (r"var foo = /\（([^\）\（]+)\）$|\(([^\)\)]+)\)$/;", None),
        (r#"var stringLiteralWithNextLine = "line 1\line 2";"#, None),
        (r"var stringLiteralWithNextLine = `line 1\line 2`;", None),
        (r#"({ foo() { "foo"; "bar"; "ba\z" } })"#, None), // { "ecmaVersion": 6 },
        // Carets
        (r"/[^\^]/", None),
        (r"/[^\^]/u", None), // { "ecmaVersion": 2015 },
        // ES2024
        (r"/[\$]/v", None),            // { "ecmaVersion": 2024 },
        (r"/[\&\&]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\!\!]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\#\#]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\%\%]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\*\*]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\+\+]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\,\,]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\.\.]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\:\:]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\;\;]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\<\<]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\=\=]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\>\>]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\?\?]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[\@\@]/v", None),          // { "ecmaVersion": 2024 },
        ("/[\\`\\`]/v", None),         // { "ecmaVersion": 2024 },
        (r"/[\~\~]/v", None),          // { "ecmaVersion": 2024 },
        (r"/[^\^\^]/v", None),         // { "ecmaVersion": 2024 },
        (r"/[_\^\^]/v", None),         // { "ecmaVersion": 2024 },
        (r"/[\&\&&\&]/v", None),       // { "ecmaVersion": 2024 },
        (r"/[\p{ASCII}--\.]/v", None), // { "ecmaVersion": 2024 },
        (r"/[\p{ASCII}&&\.]/v", None), // { "ecmaVersion": 2024 },
        (r"/[\.--[.&]]/v", None),      // { "ecmaVersion": 2024 },
        (r"/[\.&&[.&]]/v", None),      // { "ecmaVersion": 2024 },
        (r"/[\.--\.--\.]/v", None),    // { "ecmaVersion": 2024 },
        (r"/[\.&&\.&&\.]/v", None),    // { "ecmaVersion": 2024 },
        (r"/[[\.&]--[\.&]]/v", None),  // { "ecmaVersion": 2024 },
        (r"/[[\.&]&&[\.&]]/v", None),  // { "ecmaVersion": 2024 },
        (r#"var foo = "\#/";"#, Some(serde_json::json!([{ "allowRegexCharacters": ["#"] }]))),
        ("var foo = /\\#\\@/;", Some(serde_json::json!([{ "allowRegexCharacters": ["#"] }]))),
        (r"var foo = /[a\@b]/", Some(serde_json::json!([{ "allowRegexCharacters": ["#"] }]))),
        (r"/[\@\@]/v", Some(serde_json::json!([{ "allowRegexCharacters": ["#"] }]))), // { "ecmaVersion": 2024 }
    ];

    let mut fix: Vec<ExpectFixTestCase> = vec![
        ("var foo = /\\#/;", "var foo = /#/;", None),
        ("var foo = /\\;/;", "var foo = /;/;", None),
        ("var foo = \"\\'\";", "var foo = \"'\";", None),
        ("var foo = \"\\#/\";", "var foo = \"#/\";", None),
        ("var foo = \"\\a\"", "var foo = \"a\"", None),
        ("var foo = \"\\B\";", "var foo = \"B\";", None),
        ("var foo = \"\\@\";", "var foo = \"@\";", None),
        ("var foo = \"foo \\a bar\";", "var foo = \"foo a bar\";", None),
        ("var foo = '\\\"';", "var foo = '\"';", None),
        ("var foo = '\\#';", "var foo = '#';", None),
        ("var foo = '\\$';", "var foo = '$';", None),
        ("var foo = '\\p';", "var foo = 'p';", None),
        ("var foo = '\\p\\a\\@';", "var foo = 'p\\a@';", None),
        ("<foo attr={\"\\d\"}/>", "<foo attr={\"d\"}/>", None),
        ("var foo = '\\`';", "var foo = '`';", None),
        ("var foo = `\\\"`;", "var foo = `\"`;", None),
        ("var foo = `\\'`;", "var foo = `'`;", None),
        ("var foo = `\\#`;", "var foo = `#`;", None),
        ("var foo = '\\`foo\\`';", "var foo = '`foo`';", None),
        ("var foo = `\\\"${foo}\\\"`;", "var foo = `\"${foo}\"`;", None),
        ("var foo = `\\'${foo}\\'`;", "var foo = `'${foo}'`;", None),
        ("var foo = `\\#${foo}`;", "var foo = `#${foo}`;", None),
        ("let foo = '\\ ';", "let foo = ' ';", None),
        ("let foo = /\\ /;", "let foo = / /;", None),
        ("var foo = `\\$\\{{${foo}`;", "var foo = `$\\{{${foo}`;", None),
        (r#""use\ strict";"#, r#""use strict";"#, None),
        (r#"({ foo() { "foo"; "bar"; "ba\z" } })"#, r#"({ foo() { "foo"; "bar"; "baz" } })"#, None), // { "ecmaVersion": 6 }
        // Carets
        (r"/[^\^]/", r"/[^^]/", None),
        (r"/[^\^]/u", r"/[^^]/u", None), // { "ecmaVersion": 2015 },
        // ES2024
        (r"/[\$]/v", r"/[$]/v", None),       // { "ecmaVersion": 2024 },
        (r"/[\&\&]/v", r"/[&\&]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\!\!]/v", r"/[!\!]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\#\#]/v", r"/[#\#]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\%\%]/v", r"/[%\%]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\*\*]/v", r"/[*\*]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\+\+]/v", r"/[+\+]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\,\,]/v", r"/[,\,]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\.\.]/v", r"/[.\.]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\:\:]/v", r"/[:\:]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\;\;]/v", r"/[;\;]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\<\<]/v", r"/[<\<]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\=\=]/v", r"/[=\=]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\>\>]/v", r"/[>\>]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\?\?]/v", r"/[?\?]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\@\@]/v", r"/[@\@]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\`\`]/v", r"/[`\`]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[\~\~]/v", r"/[~\~]/v", None),   // { "ecmaVersion": 2024 },
        (r"/[^\^\^]/v", r"/[^^\^]/v", None), // { "ecmaVersion": 2024 },
        (r"/[_\^\^]/v", r"/[_^\^]/v", None), // { "ecmaVersion": 2024 },
        (r"/[\&\&&\&]/v", r"/[&\&&\&]/v", None), // { "ecmaVersion": 2024 },
        (r"/[\p{ASCII}--\.]/v", r"/[\p{ASCII}--.]/v", None), // { "ecmaVersion": 2024 },
        (r"/[\p{ASCII}&&\.]/v", r"/[\p{ASCII}&&.]/v", None), // { "ecmaVersion": 2024 },
        (r"/[\.--[.&]]/v", r"/[.--[.&]]/v", None), // { "ecmaVersion": 2024 },
        (r"/[\.&&[.&]]/v", r"/[.&&[.&]]/v", None), // { "ecmaVersion": 2024 },
        (r"/[\.--\.--\.]/v", r"/[.--.--.]/v", None), // { "ecmaVersion": 2024 },
        (r"/[\.&&\.&&\.]/v", r"/[.&&.&&.]/v", None), // { "ecmaVersion": 2024 },
        (r"/[[\.&]--[\.&]]/v", r"/[[.&]--[.&]]/v", None), // { "ecmaVersion": 2024 },
        (r"/[[\.&]&&[\.&]]/v", r"/[[.&]&&[.&]]/v", None), // { "ecmaVersion": 2024 }
        (
            // https://github.com/oxc-project/oxc/issues/5227
            r"const regex = /(https?:\/\/github\.com\/(([^\s]+)\/([^\s]+))\/([^\s]+\/)?(issues|pull)\/([0-9]+))|(([^\s]+)\/([^\s]+))?#([1-9][0-9]*)($|[\s\:\;\-\(\=])/;",
            r"const regex = /(https?:\/\/github\.com\/(([^\s]+)\/([^\s]+))\/([^\s]+\/)?(issues|pull)\/([0-9]+))|(([^\s]+)\/([^\s]+))?#([1-9][0-9]*)($|[\s:\;\-(\=])/;",
            None,
        ),
    ]
    .into_iter()
    .map(Into::into)
    .collect();

    // Removing a useless escape can create a Use Strict Directive or change
    // `RegExp.prototype.source`, so it must not be applied as a safe fix.
    // Regression for https://github.com/oxc-project/oxc/issues/29467
    fix.extend(
        [
            (r#""use\ strict";"#, r#""use\ strict";"#, None, FixKind::SafeFix),
            (r"const re = /\!/;", r"const re = /\!/;", None, FixKind::SafeFix),
            (r#""use\ strict";"#, r#""use strict";"#, None, FixKind::DangerousSuggestion),
            (
                r#"function f(a = 0) { "use\ strict"; }"#,
                r#"function f(a = 0) { "use\ strict"; }"#,
                None,
                FixKind::Suggestion,
            ),
            (
                r#"function f() { "use\ strict"; }"#,
                r#"function f() { "use strict"; }"#,
                None,
                FixKind::DangerousSuggestion,
            ),
            (
                r#"const s = "use\ strict";"#,
                r#"const s = "use strict";"#,
                None,
                FixKind::Suggestion,
            ),
            (r#""some\ directive";"#, r#""some directive";"#, None, FixKind::Suggestion),
            (r"const re = /\!/;", r"const re = /!/;", None, FixKind::Suggestion),
        ]
        .into_iter()
        .map(Into::into),
    );

    Tester::new(NoUselessEscape::NAME, NoUselessEscape::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}

#[test]
fn test_html() {
    use crate::{FixKind, tester::Tester};

    let pass = vec![
        r#"<script>log("<\/script>");</script>"#,
        r"<script type=module>log(`π<\/sCrIpT >`);</script>",
        r"<script>log('</scr\ipt>');</script>",
        r"<script>log('<\/scr\ipt/>');</script>",
        r"<script>log('</script\>');</script>",
        r"<script>log(/[<\/script>]/);</script>",
    ];
    let fail = vec![r"<script>log('<\/scripture>');</script>", r"<script>log('<\/div>');</script>"];
    Tester::new(NoUselessEscape::NAME, NoUselessEscape::PLUGIN, pass, fail)
        .change_rule_path("test.html")
        .expect_fix(vec![(
            r"<script>log('<\/script><\/div>');</script>",
            r"<script>log('<\/script></div>');</script>",
            None,
            FixKind::Suggestion,
        )])
        .test();
}
