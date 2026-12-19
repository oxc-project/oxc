use std::{collections::BTreeMap, sync::LazyLock};

use lazy_regex::{Regex, RegexBuilder};
use rustc_hash::{FxHashMap, FxHashSet};
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{ClassType, Comment, FunctionType, MethodDefinitionType, PropertyDefinitionType},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

const DEFAULT_MESSAGE: &str = "JSDoc description does not satisfy the regex pattern.";

fn match_description_diagnostic(message: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message.to_string()).with_label(span)
}

fn empty_description_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("JSDoc description must not be empty.").with_label(span)
}

fn blocked_tag_diagnostic(message: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message.to_string()).with_label(span)
}

#[derive(Debug, Clone)]
pub struct MatchDescription(Box<MatchDescriptionRules>);

impl Default for MatchDescription {
    fn default() -> Self {
        Self(Box::new(MatchDescriptionRules::compile(MatchDescriptionConfig::default()).unwrap()))
    }
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct MatchDescriptionConfig {
    /// The AST contexts whose JSDoc blocks are checked: ESTree node type names such as
    /// `ClassDeclaration`, or `"any"` for every JSDoc block in the file. An entry can
    /// also be an object with optional `context` and `comment` properties.
    ///
    /// Defaults to `ArrowFunctionExpression`, `FunctionDeclaration`, `FunctionExpression`
    /// and `TSDeclareFunction`.
    ///
    /// Only node type names are supported. Entries with other selectors, or with a
    /// `comment` selector, never match.
    contexts: Option<Vec<JSDocContext>>,
    /// Overrides the pattern for the main block description, without changing
    /// `matchDescription`. Set it to `false` to skip the main description. An object
    /// form takes `match` (a pattern or a boolean) and `message`.
    main_description: Option<MainDescriptionOption>,
    /// The pattern descriptions must match, replacing the default. It is compiled with
    /// the `v` flag. To set flags, write it like a literal, e.g. `/[A-Z].*\\./vi`.
    match_description: Option<String>,
    /// A custom message for failed matches. `mainDescription` and `tags` objects can
    /// override it.
    message: Option<String>,
    /// Whether `@copyright`, `@example`, `@see` and `@todo` must have some content.
    /// A tag configured in `tags` uses that configuration instead.
    nonempty_tags: bool,
    /// Patterns for tag descriptions, keyed by tag name. A value of `true` uses
    /// `matchDescription` (or the default). An object form takes `match` and
    /// `message`.
    ///
    /// For `@param`, `@arg`, `@argument`, `@property` and `@prop`, the description is
    /// the text after the name. For other tags, it is the text after the tag and an
    /// optional type.
    tags: BTreeMap<String, TagOption>,
}

impl Default for MatchDescriptionConfig {
    fn default() -> Self {
        Self {
            contexts: None,
            main_description: None,
            match_description: None,
            message: None,
            nonempty_tags: true,
            tags: BTreeMap::new(),
        }
    }
}

/// A `contexts` entry: an AST node type name, or an object with an optional
/// `context` and `comment` selector.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged)]
enum JSDocContext {
    Selector(String),
    Object {
        /// The AST node type. Defaults to `any`.
        #[serde(default)]
        context: Option<String>,
        /// A selector on the JSDoc comment. Not supported: entries with it never match.
        #[serde(default)]
        comment: Option<String>,
    },
}

impl JSDocContext {
    fn context(&self) -> Option<&str> {
        match self {
            Self::Selector(selector) => Some(selector),
            Self::Object { comment: Some(_), .. } => None,
            Self::Object { context, comment: None } => Some(context.as_deref().unwrap_or("any")),
        }
    }
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged)]
enum MatchOption {
    Enabled(bool),
    Pattern(String),
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct MatchObject {
    #[serde(rename = "match", default)]
    pattern: Option<MatchOption>,
    #[serde(default)]
    message: Option<String>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged)]
enum MainDescriptionOption {
    Match(MatchOption),
    Object(MatchObject),
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged)]
enum TagOption {
    Match(MatchOption),
    Object(MatchObject),
}

#[derive(Debug, Clone)]
struct MatchDescriptionRules {
    /// `None` means the default contexts.
    contexts: Option<Vec<String>>,
    /// `None` when `mainDescription` is `false`.
    main: Option<Regex>,
    default_regex: Regex,
    /// The message for the main description, and for tags without their own message.
    message: Option<String>,
    nonempty_tags: bool,
    /// Tags with a truthy option value.
    tags: FxHashMap<String, TagRule>,
}

#[derive(Debug, Clone)]
struct TagRule {
    regex: Regex,
    message: Option<String>,
}

impl MatchDescriptionRules {
    fn compile(config: MatchDescriptionConfig) -> Result<Self, String> {
        let default_regex = match &config.match_description {
            Some(pattern) => compile_js_regex(pattern)?,
            None => DEFAULT_REGEX.clone(),
        };
        let pattern_or_default = |pattern: Option<&MatchOption>| match pattern {
            Some(MatchOption::Pattern(pattern)) => compile_js_regex(pattern),
            _ => Ok(default_regex.clone()),
        };

        let (main_match, message) = match &config.main_description {
            Some(MainDescriptionOption::Object(object)) => {
                (object.pattern.as_ref(), object.message.clone())
            }
            Some(MainDescriptionOption::Match(pattern)) => (Some(pattern), config.message.clone()),
            None => (None, config.message.clone()),
        };
        let main = match main_match {
            Some(MatchOption::Enabled(false)) => None,
            pattern => Some(pattern_or_default(pattern)?),
        };

        let mut tags = FxHashMap::default();
        for (name, option) in &config.tags {
            let rule = match option {
                TagOption::Match(MatchOption::Enabled(false)) => continue,
                TagOption::Match(MatchOption::Pattern(pattern)) if pattern.is_empty() => continue,
                TagOption::Match(pattern) => {
                    TagRule { regex: pattern_or_default(Some(pattern))?, message: message.clone() }
                }
                TagOption::Object(object) => TagRule {
                    regex: pattern_or_default(object.pattern.as_ref())?,
                    message: object.message.clone(),
                },
            };
            tags.insert(name.clone(), rule);
        }

        let contexts = config.contexts.map(|contexts| {
            contexts.iter().filter_map(JSDocContext::context).map(str::to_string).collect()
        });

        Ok(Self {
            contexts,
            main,
            default_regex,
            message,
            nonempty_tags: config.nonempty_tags,
            tags,
        })
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforces a regular expression pattern on JSDoc descriptions.
    ///
    /// By default, the main description must start with an uppercase letter, a digit,
    /// `_` or a backtick, and end with `.`, `?`, `!`, a backtick or an emoji. The
    /// `@description`, `@summary`, `@file` and `@classdesc` tags are checked the same way.
    /// The `tags` option adds checks for other tags, and `@copyright`, `@example`, `@see`
    /// and `@todo` must not be empty.
    ///
    /// ### Why is this bad?
    ///
    /// Consistently formatted descriptions are easier to read, and they render better
    /// in generated documentation.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /**
    ///  * foo.
    ///  */
    /// function quux () {}
    ///
    /// /**
    ///  * Foo)
    ///  */
    /// function quux () {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /**
    ///  * Foo.
    ///  */
    /// function quux () {}
    ///
    /// /**
    ///  * Foo?
    ///  *
    ///  * Bar!
    ///  */
    /// function quux () {}
    /// ```
    MatchDescription,
    jsdoc,
    style,
    config = MatchDescriptionConfig,
    version = "next",
    short_description = "Enforces a regular expression pattern on JSDoc descriptions.",
);

const DEFAULT_CONTEXTS: [&str; 4] =
    ["ArrowFunctionExpression", "FunctionDeclaration", "FunctionExpression", "TSDeclareFunction"];

impl Rule for MatchDescription {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        let config = DefaultRuleConfig::<MatchDescriptionConfig>::from_value(value)?.into_inner();
        MatchDescriptionRules::compile(config)
            .map(|rules| Self(Box::new(rules)))
            .map_err(serde::de::Error::custom)
    }

    fn run_once(&self, ctx: &LintContext) {
        if !ctx.semantic().comments().iter().any(|comment| is_jsdoc_block(comment, ctx)) {
            return;
        }

        let contexts: FxHashSet<&str> = match &self.0.contexts {
            Some(contexts) => contexts.iter().map(String::as_str).collect(),
            None => DEFAULT_CONTEXTS.into_iter().collect(),
        };
        if contexts.is_empty() {
            return;
        }

        if contexts.contains("any") {
            for comment in ctx.semantic().comments() {
                if is_jsdoc_block(comment, ctx) {
                    self.check(comment, ctx);
                }
            }
            return;
        }

        let mut checked = FxHashSet::default();
        for node in ctx.nodes().iter() {
            if estree_type(node).is_none_or(|ty| !contexts.contains(ty)) {
                continue;
            }
            let Some(comment) = find_jsdoc_comment(node, ctx) else { continue };
            if checked.insert(comment.span.start) {
                self.check(comment, ctx);
            }
        }
    }
}

impl MatchDescription {
    fn check(&self, comment: &Comment, ctx: &LintContext) {
        let rules = &self.0;
        let settings = &ctx.settings().jsdoc;
        if settings.ignore_private || settings.ignore_internal {
            let span = Span::new(comment.span.start + 3, comment.span.end - 2);
            let jsdoc = JSDoc::new(ctx.source_range(span), span);
            if should_ignore_as_internal(&jsdoc, settings)
                || should_ignore_as_private(&jsdoc, settings)
            {
                return;
            }
        }

        let block = Block::parse(ctx.source_range(comment.span), comment.span.start);
        let message = rules.message.as_deref().unwrap_or(DEFAULT_MESSAGE);

        let description = block.description();
        if !description.is_empty()
            && let Some(regex) = &rules.main
            && !regex.is_match(&description)
        {
            ctx.diagnostic(match_description_diagnostic(message, block.main_description_span()));
        }

        // Description-like tags use `matchDescription` (or the default) unless `tags` configures them.
        if rules.main.is_some() {
            for tag_name in ["description", "summary", "file", "classdesc"] {
                if settings.check_blocked_tag_name(tag_name).is_some() {
                    continue;
                }
                let target = settings.resolve_tag_name(tag_name);
                if rules.tags.contains_key(target) {
                    continue;
                }
                for tag in block.tags.iter().filter(|tag| tag.name == target) {
                    let description = block.tag_name_and_description(tag);
                    if !rules.default_regex.is_match(&description) {
                        ctx.diagnostic(match_description_diagnostic(message, tag.span));
                    }
                }
            }
        }

        if rules.nonempty_tags {
            for tag_name in ["copyright", "example", "see", "todo"] {
                if let Some(reason) = settings.check_blocked_tag_name(tag_name) {
                    if let Some(tag) = block.tags.iter().find(|tag| tag.name == tag_name) {
                        ctx.diagnostic(blocked_tag_diagnostic(&reason, tag.span));
                    }
                    continue;
                }
                let target = settings.resolve_tag_name(tag_name);
                if rules.tags.contains_key(target) {
                    continue;
                }
                for tag in block.tags.iter().filter(|tag| tag.name == target) {
                    if block.tag_name_and_description(tag).is_empty() {
                        ctx.diagnostic(empty_description_diagnostic(tag.span));
                    }
                }
            }
        }

        if rules.tags.is_empty() {
            return;
        }

        // Check tags that take a name before the others, as `eslint-plugin-jsdoc` does.
        let configured =
            || block.tags.iter().filter_map(|tag| Some((tag, rules.tags.get(tag.name)?)));
        for (tag, rule) in configured().filter(|(tag, _)| tag.has_name_and_description()) {
            let description = block.tag_description(tag);
            let description = description.trim_start_matches(['-', ' ']).trim();
            Self::check_tag(tag, rule, description, ctx);
        }
        for (tag, rule) in configured().filter(|(tag, _)| !tag.has_name_and_description()) {
            let description = block.tag_name_and_description(tag);
            Self::check_tag(tag, rule, &description, ctx);
        }
    }

    fn check_tag(tag: &Tag, rule: &TagRule, description: &str, ctx: &LintContext) {
        if !rule.regex.is_match(description) {
            let message = rule.message.as_deref().unwrap_or(DEFAULT_MESSAGE);
            ctx.diagnostic(match_description_diagnostic(message, tag.span));
        }
    }
}

// ---------------------------------------------------------------------------
// Regular expressions
// ---------------------------------------------------------------------------

/// The `eslint-plugin-jsdoc` default, with the `v` flag:
/// `^\n?([A-Z`\d_][\s\S]*[.?!`\p{RGI_Emoji}]\s*)?$`.
static DEFAULT_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    compile_js_regex("^\n?([A-Z`\\d_][\\s\\S]*[.?!`\\p{RGI_Emoji}]\\s*)?$").unwrap()
});

/// The characters JavaScript's `\s` matches.
const JS_WHITESPACE: &str =
    r"\t\n\x0B\x0C\r \xA0\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}";

/// An approximation of `\p{RGI_Emoji}`, which matches whole emoji sequences and is not
/// supported by the `regex` crate. Every RGI emoji ends with one of these characters.
const RGI_EMOJI_LAST_CHAR: &str = r"\p{Emoji_Presentation}\x{FE0F}\x{20E3}\x{E007F}";

/// Compile a pattern the way `getRegexFromString` in `eslint-plugin-jsdoc` does: either a
/// bare pattern with the `v` flag, or a `/pattern/flags` literal.
fn compile_js_regex(source: &str) -> Result<Regex, String> {
    let (pattern, flags) = source
        .strip_prefix('/')
        .and_then(|rest| {
            let (pattern, flags) = rest.rsplit_once('/')?;
            flags.chars().all(|flag| "gimyvus".contains(flag)).then_some((pattern, flags))
        })
        .unwrap_or((source, "v"));

    let translated = translate_js_pattern(pattern, flags.contains('s'));
    RegexBuilder::new(&translated)
        .case_insensitive(flags.contains('i'))
        .multi_line(flags.contains('m'))
        .build()
        .map_err(|error| format!("Invalid regular expression `{source}`: {error}"))
}

/// Rewrite the JavaScript-specific parts of a pattern for the `regex` crate: ASCII-only
/// `\d` and `\w`, JavaScript's `\s` and `.`, and `\p{RGI_Emoji}`.
fn translate_js_pattern(pattern: &str, dot_all: bool) -> String {
    let mut out = String::with_capacity(pattern.len() + 32);
    let mut class_depth = 0u32;
    let mut chars = pattern.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                let Some(next) = chars.next() else {
                    out.push('\\');
                    break;
                };
                match next {
                    'd' => out.push_str("[0-9]"),
                    'D' => out.push_str("[^0-9]"),
                    'w' => out.push_str("[0-9A-Za-z_]"),
                    'W' => out.push_str("[^0-9A-Za-z_]"),
                    's' => {
                        out.push('[');
                        out.push_str(JS_WHITESPACE);
                        out.push(']');
                    }
                    'S' => {
                        out.push_str("[^");
                        out.push_str(JS_WHITESPACE);
                        out.push(']');
                    }
                    'p' if chars.clone().take(11).eq("{RGI_Emoji}".chars()) => {
                        for _ in 0..11 {
                            chars.next();
                        }
                        if class_depth > 0 {
                            out.push_str(RGI_EMOJI_LAST_CHAR);
                        } else {
                            out.push('[');
                            out.push_str(RGI_EMOJI_LAST_CHAR);
                            out.push(']');
                        }
                    }
                    _ => {
                        out.push('\\');
                        out.push(next);
                    }
                }
            }
            '[' => {
                class_depth += 1;
                out.push('[');
                if chars.peek() == Some(&'^') {
                    chars.next();
                    out.push('^');
                }
            }
            ']' if class_depth > 0 => {
                class_depth -= 1;
                out.push(']');
            }
            '.' if class_depth == 0 => {
                out.push_str(if dot_all { "(?s:.)" } else { r"[^\n\r\x{2028}\x{2029}]" });
            }
            _ => out.push(ch),
        }
    }
    out
}

// ---------------------------------------------------------------------------
// JSDoc block parsing, following `comment-parser` as `@es-joy/jsdoccomment` configures it
// ---------------------------------------------------------------------------

/// Tags without a type (`defaultNoTypes` in `@es-joy/jsdoccomment`).
const NO_TYPE_TAGS: [&str; 10] = [
    "default",
    "defaultvalue",
    "description",
    "example",
    "file",
    "fileoverview",
    "license",
    "overview",
    "see",
    "summary",
];

/// Tags without a name (`defaultNoNames` in `@es-joy/jsdoccomment`).
const NO_NAME_TAGS: [&str; 19] = [
    "access",
    "author",
    "default",
    "defaultvalue",
    "description",
    "example",
    "exception",
    "file",
    "fileoverview",
    "kind",
    "license",
    "overview",
    "return",
    "returns",
    "since",
    "summary",
    "throws",
    "version",
    "variation",
];

/// One source line of a JSDoc block.
struct Line<'a> {
    /// Whitespace after the `*` delimiter (or after `/**` on the first line).
    post_delimiter: &'a str,
    /// The rest of the line, without the closing `*/`.
    description: &'a str,
    /// Absolute offset of `description`.
    description_start: u32,
    /// Absolute span of the trimmed line, including the `*` and the closing `*/`.
    span: Span,
}

struct Tag<'a> {
    name: &'a str,
    /// Span of `@name`.
    span: Span,
    /// Index of the first line of the tag.
    first_line: usize,
    /// Index after the last line of the tag.
    end_line: usize,
    /// Whitespace between the tag and the rest of its first line.
    leading_space: &'a str,
    /// The first line after the tag and its type, and its name when the tag has one.
    first_description: &'a str,
    /// The name the tag documents (e.g. a parameter name), or `""`.
    value_name: &'a str,
}

impl Tag<'_> {
    /// Whether the tag has a name before its description
    /// (`tagsWithNamesAndDescriptions` in `eslint-plugin-jsdoc`).
    fn has_name_and_description(&self) -> bool {
        matches!(
            self.name,
            "arg" | "argument" | "param" | "prop" | "property" | "return" | "returns" | "template"
        )
    }
}

struct Block<'a> {
    lines: Vec<Line<'a>>,
    tags: Vec<Tag<'a>>,
    span: Span,
}

impl<'a> Block<'a> {
    /// `source` is the whole comment, from `/**` to `*/`.
    fn parse(source: &'a str, start: u32) -> Self {
        let inner = &source[3..source.len() - 2];
        let mut lines = Vec::new();
        let mut offset = 3usize;
        let raw_lines: Vec<&str> = inner.split('\n').collect();
        let last = raw_lines.len() - 1;
        for (index, raw) in raw_lines.iter().enumerate() {
            let line_start = offset;
            offset += raw.len() + 1;
            let raw = raw.strip_suffix('\r').unwrap_or(raw);
            let mut rest = raw.trim_start_matches([' ', '\t']);
            let mut consumed = raw.len() - rest.len();
            if index > 0 && rest.starts_with('*') {
                rest = &rest[1..];
                consumed += 1;
            }
            let description = rest.trim_start_matches([' ', '\t']);
            let post_delimiter = &rest[..rest.len() - description.len()];
            consumed += post_delimiter.len();

            let line_text_start = if index == 0 { 0 } else { line_start };
            let line_text_end = if index == last { source.len() } else { line_start + raw.len() };
            let line_text = &source[line_text_start..line_text_end];
            let trimmed_start = line_text_start + (line_text.len() - line_text.trim_start().len());
            let trimmed_end = line_text_start + line_text.trim_end().len();
            lines.push(Line {
                post_delimiter,
                description,
                description_start: start + to_u32(line_start + consumed),
                span: Span::new(start + to_u32(trimmed_start), start + to_u32(trimmed_end)),
            });
        }

        // Split into tags like `comment-parser`: a line starting with a tag starts a new
        // tag, unless it is inside a ``` fence.
        let mut tag_starts = Vec::new();
        let mut fenced = false;
        for (index, line) in lines.iter().enumerate() {
            if !fenced && tag_token(line.description).is_some() {
                tag_starts.push(index);
            }
            if line.description.split("```").count() % 2 == 0 {
                fenced = !fenced;
            }
        }

        let mut tags = Vec::with_capacity(tag_starts.len());
        for (i, &first_line) in tag_starts.iter().enumerate() {
            let end_line = tag_starts.get(i + 1).copied().unwrap_or(lines.len());
            let line = &lines[first_line];
            let name = tag_token(line.description).unwrap();
            let after_tag = &line.description[name.len() + 1..];
            let rest = after_tag.trim_start_matches([' ', '\t']);
            let leading_space = &after_tag[..after_tag.len() - rest.len()];
            let (value_name, first_description) = split_type_and_name(name, rest);
            tags.push(Tag {
                name,
                span: Span::sized(line.description_start, to_u32(name.len() + 1)),
                first_line,
                end_line,
                leading_space,
                first_description,
                value_name,
            });
        }

        Self { lines, tags, span: Span::new(start, start + to_u32(source.len())) }
    }

    /// `utils.getDescription()`: the lines before the first tag.
    fn description(&self) -> String {
        let mut descriptions: Vec<&str> = Vec::new();
        let first_tag = self.tags.first().map(|tag| tag.first_line);
        let last = self.lines.len() - 1;
        for (index, line) in self.lines.iter().enumerate() {
            let is_tag = Some(index) == first_tag;
            let tags_begun = first_tag.is_some_and(|first| index >= first);
            if index > 0 && (is_tag || index == last) {
                if !tags_begun && !line.description.is_empty() {
                    descriptions.push(line.description);
                }
                break;
            }
            if !tags_begun && (index > 0 || !line.description.is_empty()) {
                descriptions.push(if !line.description.is_empty() {
                    line.description
                } else if descriptions.is_empty() {
                    "\n"
                } else {
                    ""
                });
            }
        }
        descriptions.join("\n")
    }

    /// `eslint-plugin-jsdoc` reports the main description on the line after `/**`.
    fn main_description_span(&self) -> Span {
        self.lines.get(1).map_or(self.span, |line| line.span)
    }

    /// `utils.getTagDescription(tag)`.
    fn tag_description(&self, tag: &Tag) -> String {
        let last = self.lines.len() - 1;
        let mut descriptions: Vec<String> = Vec::new();
        let lines = self.lines.iter().enumerate().take(tag.end_line).skip(tag.first_line);
        for (index, line) in lines {
            let description = if index == tag.first_line {
                format!(
                    "{}{}",
                    tag.leading_space.get(1..).unwrap_or_default(),
                    tag.first_description
                )
            } else {
                format!("{}{}", line.post_delimiter.get(1..).unwrap_or_default(), line.description)
            };
            if index == last {
                if !description.is_empty() {
                    descriptions.push(description);
                }
                break;
            }
            descriptions.push(description);
        }
        descriptions.join("\n")
    }

    /// The tag's name and description, joined with a space and trimmed.
    fn tag_name_and_description(&self, tag: &Tag) -> String {
        format!("{} {}", tag.value_name, self.tag_description(tag)).trim().to_string()
    }
}

/// The tag name of a line that starts a tag (`/^@[^\s/]+(?=\s|$)/`), without `@`.
fn tag_token(description: &str) -> Option<&str> {
    let rest = description.strip_prefix('@')?;
    let end = rest.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(rest.len());
    if end == 0 || rest[end..].starts_with('/') {
        return None;
    }
    Some(&rest[..end])
}

/// Split the first line of a tag after the tag name into its name and description,
/// skipping a leading `{type}`.
fn split_type_and_name<'a>(tag: &str, mut rest: &'a str) -> (&'a str, &'a str) {
    if !NO_TYPE_TAGS.contains(&tag)
        && rest.starts_with('{')
        && let Some(end) = closing_brace(rest)
    {
        rest = rest[end..].trim_start_matches([' ', '\t']);
    }

    if tag == "template" {
        return split_template_names(rest);
    }
    if NO_NAME_TAGS.contains(&tag) || (tag == "see" && rest.contains("{@link")) {
        return ("", rest);
    }
    split_name(rest)
}

/// The end of a balanced `{...}` at the start of `text`.
fn closing_brace(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (index, ch) in text.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(index + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// `comment-parser`'s name tokenizer.
fn split_name(rest: &str) -> (&str, &str) {
    if rest.is_empty() {
        return ("", "");
    }
    let quoted: Vec<&str> = rest.split('"').collect();
    let name_end = if quoted.len() > 1 && quoted[0].is_empty() && quoted.len() % 2 == 1 {
        quoted[1].len() + 2
    } else {
        let mut brackets = 0i32;
        let mut end = rest.len();
        for (index, ch) in rest.char_indices() {
            if brackets == 0 && ch.is_whitespace() {
                end = index;
                break;
            }
            match ch {
                '[' => brackets += 1,
                ']' => brackets -= 1,
                _ => {}
            }
        }
        if brackets != 0 {
            return ("", rest);
        }
        end
    };
    let (name, description) = rest.split_at(name_end);
    (name, description.trim_start_matches([' ', '\t']))
}

/// `@template` names, which can be a comma-separated list: the name ends at the first
/// whitespace not preceded by whitespace or a comma.
fn split_template_names(rest: &str) -> (&str, &str) {
    let search_from = if rest.starts_with('[') { rest.rfind(']').unwrap_or(0) } else { 0 };
    let mut previous = None;
    let mut position = None;
    for (index, ch) in rest.char_indices() {
        if index >= search_from
            && ch.is_whitespace()
            && !previous.is_some_and(|p: char| p.is_whitespace() || p == ',')
        {
            position = Some(index);
            break;
        }
        previous = Some(ch);
    }
    match position {
        Some(position) => (&rest[..position], rest[position..].trim_start()),
        None => (rest, ""),
    }
}

fn to_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

// ---------------------------------------------------------------------------
// Finding the JSDoc block of a node, following `@es-joy/jsdoccomment`
// ---------------------------------------------------------------------------

/// A block comment that starts with `/**` followed by whitespace.
fn is_jsdoc_block(comment: &Comment, ctx: &LintContext) -> bool {
    comment.is_block()
        && ctx
            .source_range(comment.span)
            .strip_prefix("/**")
            .is_some_and(|rest| rest.starts_with(char::is_whitespace))
}

/// The ESTree node type used to match `contexts` entries.
fn estree_type(node: &AstNode) -> Option<&'static str> {
    Some(match node.kind() {
        AstKind::Function(func) => match func.r#type {
            FunctionType::FunctionDeclaration => "FunctionDeclaration",
            FunctionType::FunctionExpression => "FunctionExpression",
            FunctionType::TSDeclareFunction => "TSDeclareFunction",
            FunctionType::TSEmptyBodyFunctionExpression => "TSEmptyBodyFunctionExpression",
        },
        AstKind::ArrowFunctionExpression(_) => "ArrowFunctionExpression",
        AstKind::Class(class) => match class.r#type {
            ClassType::ClassDeclaration => "ClassDeclaration",
            ClassType::ClassExpression => "ClassExpression",
        },
        AstKind::MethodDefinition(method) => match method.r#type {
            MethodDefinitionType::MethodDefinition => "MethodDefinition",
            MethodDefinitionType::TSAbstractMethodDefinition => "TSAbstractMethodDefinition",
        },
        AstKind::PropertyDefinition(property) => match property.r#type {
            PropertyDefinitionType::PropertyDefinition => "PropertyDefinition",
            PropertyDefinitionType::TSAbstractPropertyDefinition => "TSAbstractPropertyDefinition",
        },
        AstKind::AccessorProperty(_) => "AccessorProperty",
        AstKind::ObjectProperty(_) | AstKind::ObjectMethodProperty(_) => "Property",
        AstKind::ObjectExpression(_) => "ObjectExpression",
        AstKind::VariableDeclaration(_) => "VariableDeclaration",
        AstKind::VariableDeclarator(_) => "VariableDeclarator",
        AstKind::ExpressionStatement(_) => "ExpressionStatement",
        AstKind::AssignmentExpression(_) => "AssignmentExpression",
        AstKind::CallExpression(_) => "CallExpression",
        AstKind::NewExpression(_) => "NewExpression",
        AstKind::ReturnStatement(_) => "ReturnStatement",
        AstKind::ExportDeclaration(_)
        | AstKind::ExportNamedDeclaration(_)
        | AstKind::ExportFromDeclaration(_) => "ExportNamedDeclaration",
        AstKind::ExportDefaultDeclaration(_) => "ExportDefaultDeclaration",
        AstKind::ExportAllDeclaration(_) => "ExportAllDeclaration",
        AstKind::TSInterfaceDeclaration(_) => "TSInterfaceDeclaration",
        AstKind::TSTypeAliasDeclaration(_) => "TSTypeAliasDeclaration",
        AstKind::TSEnumDeclaration(_) => "TSEnumDeclaration",
        AstKind::TSEnumMember(_) => "TSEnumMember",
        AstKind::TSNamespaceDeclaration(_) | AstKind::TSGlobalDeclaration(_) => {
            "TSModuleDeclaration"
        }
        AstKind::TSPropertySignature(_) => "TSPropertySignature",
        AstKind::TSMethodSignature(_) => "TSMethodSignature",
        AstKind::TSFunctionType(_) => "TSFunctionType",
        _ => return None,
    })
}

/// Port of `getJSDocComment` from `@es-joy/jsdoccomment`.
fn find_jsdoc_comment<'a, 'c>(
    node: &'c AstNode<'a>,
    ctx: &'c LintContext<'a>,
) -> Option<&'c Comment> {
    let node = reduced_node(node, ctx);
    let source = ctx.source_text();

    let mut start = decorated_start(node);
    let (comment, paren_end, start) = loop {
        let token_end = skip_whitespace_backward(source, start);
        let (mut token_end, mut paren_end) = (token_end, None);
        if source[..token_end as usize].ends_with('(') {
            paren_end = Some(token_end);
            token_end = skip_whitespace_backward(source, token_end - 1);
        }
        let comment = ctx.semantic().comments_range(..token_end).next_back()?;
        if comment.span.end != token_end {
            return None;
        }
        if comment.is_line() {
            start = comment.span.start;
            continue;
        }
        break (comment, paren_end, start);
    };
    if !is_jsdoc_block(comment, ctx) {
        return None;
    }
    let token_end = paren_end.unwrap_or(comment.span.end);
    let lines = source[token_end as usize..start as usize].matches('\n').count();
    (lines <= 1).then_some(comment)
}

fn decorated_start(node: &AstNode) -> u32 {
    let decorators = match node.kind() {
        AstKind::Class(class) => class.decorators.first(),
        AstKind::MethodDefinition(method) => method.decorators.first(),
        AstKind::PropertyDefinition(property) => property.decorators.first(),
        AstKind::AccessorProperty(property) => property.decorators.first(),
        _ => None,
    };
    decorators.map_or(node.span().start, |decorator| decorator.span.start.min(node.span().start))
}

fn skip_whitespace_backward(source: &str, end: u32) -> u32 {
    let trimmed = source[..end as usize].trim_end();
    u32::try_from(trimmed.len()).unwrap_or(end)
}

/// Port of `getReducedASTNode` from `@es-joy/jsdoccomment`: the node whose leading
/// comment is the JSDoc block of `node`.
fn reduced_node<'a, 'b>(node: &'b AstNode<'a>, ctx: &'b LintContext<'a>) -> &'b AstNode<'a> {
    let nodes = ctx.nodes();
    let parent_of = |node: &AstNode| {
        nodes
            .ancestors(node.id())
            .find(|node| !matches!(node.kind(), AstKind::ParenthesizedExpression(_)))
    };
    match estree_type(node) {
        Some(
            "TSInterfaceDeclaration"
            | "TSTypeAliasDeclaration"
            | "TSEnumDeclaration"
            | "TSModuleDeclaration"
            | "ClassDeclaration"
            | "FunctionDeclaration"
            | "VariableDeclaration",
        ) => match parent_of(node) {
            Some(parent) if is_export(parent) => parent,
            _ => node,
        },
        Some(
            "TSDeclareFunction"
            | "ClassExpression"
            | "ObjectExpression"
            | "ArrowFunctionExpression"
            | "TSEmptyBodyFunctionExpression"
            | "FunctionExpression",
        ) => {
            let Some(mut parent) = parent_of(node) else { return node };
            if matches!(parent.kind(), AstKind::CallExpression(_) | AstKind::NewExpression(_)) {
                return node;
            }
            if has_comment_before(node, ctx, true) || has_comment_before(node, ctx, false) {
                return node;
            }
            loop {
                if has_comment_before(parent, ctx, false)
                    || estree_type(parent).is_some_and(|ty| ty.contains("Function"))
                    || is_allowable_comment_node(parent)
                {
                    break;
                }
                if is_item_container(parent) {
                    return node;
                }
                match parent_of(parent) {
                    Some(next) => parent = next,
                    None => return node,
                }
            }
            if matches!(parent.kind(), AstKind::Program(_))
                || estree_type(parent) == Some("FunctionDeclaration")
            {
                return node;
            }
            match parent_of(parent) {
                Some(grandparent) if estree_type(grandparent) == Some("ExportNamedDeclaration") => {
                    grandparent
                }
                _ => parent,
            }
        }
        _ => node,
    }
}

fn is_export(node: &AstNode) -> bool {
    matches!(
        estree_type(node),
        Some("ExportNamedDeclaration" | "ExportDefaultDeclaration" | "ExportAllDeclaration")
    )
}

fn is_allowable_comment_node(node: &AstNode) -> bool {
    matches!(
        node.kind(),
        AstKind::AssignmentPattern(_)
            | AstKind::VariableDeclaration(_)
            | AstKind::ExpressionStatement(_)
            | AstKind::MethodDefinition(_)
            | AstKind::ObjectProperty(_)
            | AstKind::ObjectMethodProperty(_)
            | AstKind::PropertyDefinition(_)
            | AstKind::AccessorProperty(_)
            | AstKind::ExportDefaultDeclaration(_)
            | AstKind::ReturnStatement(_)
    )
}

/// Containers whose comment does not document the functions inside them.
fn is_item_container(node: &AstNode) -> bool {
    matches!(
        node.kind(),
        AstKind::ArrayExpression(_)
            | AstKind::BlockStatement(_)
            | AstKind::ClassBody(_)
            | AstKind::JSXExpressionContainer(_)
            | AstKind::StaticBlock(_)
            | AstKind::TemplateLiteral(_)
            | AstKind::TSModuleBlock(_)
    )
}

/// Whether a comment directly precedes the node. With `skip_parens`, only a block
/// comment before any opening parentheses counts.
fn has_comment_before(node: &AstNode, ctx: &LintContext, skip_parens: bool) -> bool {
    let source = ctx.source_text();
    let mut end = skip_whitespace_backward(source, node.span().start);
    if skip_parens {
        while source[..end as usize].ends_with('(') {
            end = skip_whitespace_backward(source, end - 1);
        }
    }
    ctx.semantic()
        .comments_range(..end)
        .next_back()
        .is_some_and(|comment| comment.span.end == end && (!skip_parens || comment.is_block()))
}

#[test]
fn test() {
    use std::path::PathBuf;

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
            None,
        ),
        (
            "
          /**
           *
           */
           function quux () {

           }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * @param foo - Foo.
           */
          function quux () {

          }
      ",
            Some(serde_json::json!([{"tags": {"param": true}}])),
            None,
            None,
        ),
        (
            "
          /**
           * Foo.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * Foo.
           * Bar.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * Foo.
           *
           * Bar.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * Foo.
           *
           * Bar.
           */
          function quux () {

          }
      ",
            Some(serde_json::json!([{"message": "This won't be shown"}])),
            None,
            None,
        ),
        (
            "
          /**
           * Тест.
           */
          function quux () {

          }
      ",
            Some(serde_json::json!([{"matchDescription": "[А-Я][А-я]+\\."}])),
            None,
            None,
        ),
        (
            "
          /**
           * @param notRet
           * @returns Тест.
           */
          function quux () {

          }
      ",
            Some(serde_json::json!([{"tags": {"returns": "[А-Я][А-я]+\\."}}])),
            None,
            None,
        ),
        (
            "
          /**
           * @param notRet
           * @description Тест.
           */
          function quux () {

          }
      ",
            Some(serde_json::json!([{"tags": {"description": "[А-Я][А-я]+\\."}}])),
            None,
            None,
        ),
        (
            "
          /**
           * Foo
           * bar.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * @returns Foo bar.
           */
          function quux () {

          }
      ",
            Some(serde_json::json!([{"tags": {"returns": true}}])),
            None,
            None,
        ),
        (
            "
          /**
           * @returns {type1} Foo bar.
           */
          function quux () {

          }
      ",
            Some(serde_json::json!([{"tags": {"returns": true}}])),
            None,
            None,
        ),
        (
            "
          /**
           * @description Foo bar.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * @description Foo
           * bar.
           * @param
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /** @description Foo bar. */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * @description Foo
           * bar.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * Foo. {@see Math.sin}.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * Foo {@see Math.sin} bar.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * Foo?
           *
           * Bar!
           *
           * Baz:
           *   1. Foo.
           *   2. Bar.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * Hello:
           * World.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * Hello: world.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * Foo
           * Bar.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * Foo.
           *
           * foo.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * foo.
           */
          function quux () {

          }
      ",
            Some(serde_json::json!([{"mainDescription": false}])),
            None,
            None,
        ),
        (
            "
          /**
           * foo.
           */
          class quux {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * foo.
           */
          class quux {

          }
      ",
            Some(serde_json::json!([{"mainDescription": true}])),
            None,
            None,
        ),
        (
            "
      class MyClass {
        /**
         * Abc.
         */
        myClassField = 1
      }
      ",
            Some(serde_json::json!([{"contexts": ["PropertyDefinition"]}])),
            None,
            Some(PathBuf::from("test.ts")),
        ),
        (
            "
          /**
           * Foo.
           */
          interface quux {

          }
      ",
            Some(serde_json::json!([{"contexts": ["TSInterfaceDeclaration"]}])),
            None,
            Some(PathBuf::from("test.ts")),
        ),
        (
            "
          const myObject = {
            /**
             * Bad description
             */
            myProp: true
          };
      ",
            Some(serde_json::json!([{"contexts": []}])),
            None,
            None,
        ),
        (
            "
          /**
           * foo.
           */
          const q = class {

          }
      ",
            Some(serde_json::json!([{"contexts": []}])),
            None,
            None,
        ),
        (
            "
          /**
           * foo.
           */
          const q = {

          };
      ",
            Some(serde_json::json!([{"contexts": []}])),
            None,
            None,
        ),
        (
            "
          /**
           * @deprecated foo.
           */
          function quux () {

          }
      ",
            Some(serde_json::json!([{"tags": {"param": true}}])),
            None,
            None,
        ),
        (
            "
          /**
           * Foo.
           *
           * @summary Foo.
           */
          function quux () {

          }
      ",
            None,
            None,
            None,
        ),
        (
            "
          /**
           * Foo.
           *
           * @author Somebody
           */
          function quux () {

          }
      ",
            Some(serde_json::json!([{"tags": {"author": ".+"}}])),
            None,
            None,
        ),
        (
            "
          /**
           * Foo.
           *
           * @x-tag something
           */
          function quux () {

          }
      ",
            Some(serde_json::json!([{"tags": {"x-tag": ".+"}}])),
            None,
            None,
        ),
        (
            "
          /**
           * Foo.
           *
           * @prop foo Foo.
           */
          function quux (foo) {

          }
      ",
            Some(serde_json::json!([{"tags": {"prop": true}}])),
            None,
            None,
        ),
        (
            "
        /**
         * @param foo Foo bar.
         */
        function quux (foo) {

        }
      ",
            None,
            Some(
                serde_json::json!({"settings": {"jsdoc": {"tagNamePreference": {"description": false}}}}),
            ),
            None,
        ),
        (
            "
        /**
         *
         */
        function quux () {

        }
      ",
            None,
            Some(
                serde_json::json!({"settings": {"jsdoc": {"tagNamePreference": {"description": false}}}}),
            ),
            None,
        ),
        (
            "
          /**
           * Foo.
           *
           * @template Abc, Def Foo.
           */
          function quux (foo) {

          }
      ",
            Some(serde_json::json!([{"tags": {"template": true}}])),
            None,
            None,
        ),
        (
            "
      /**
       * Enable or disable plugin.
       *
       * When enabling with this function, the script will be attached to the `document` if:.
       * - the script runs in browser context.
       * - the `document` doesn't have the script already attached.
       * - the `loadScript` option is set to `true`.
       * @param enabled `true` to enable, `false` to disable. Default: `true`.
       */
      ",
            Some(
                serde_json::json!([{"contexts": ["any"], "mainDescription": "/^[A-Z`\\-].*\\.$/vs", "matchDescription": "^([A-Z`\\-].*(\\.|:)|-\\s.*)$", "tags": {"param": true, "returns": true}}]),
            ),
            None,
            None,
        ),
        (
            "
      /** Wrap attributes threshold. */
      const quux = {};
      ",
            Some(serde_json::json!([{"contexts": ["any"]}])),
            None,
            None,
        ),
        (
            "
        /**
         * @constructor
         * @todo Ok.
         */
        function quux () {
        }
      ",
            Some(serde_json::json!([{"mainDescription": false, "tags": {"todo": true}}])),
            None,
            None,
        ),
        (
            "
        /** Does something very important. */
        function foo(): string;
      ",
            Some(
                serde_json::json!([{"contexts": [{"comment": "JsdocBlock[endLine!=0]"}], "matchDescription": "^\\S[\\s\\S]*\\S$"}]),
            ),
            None,
            Some(PathBuf::from("test.ts")),
        ),
        (
            "
        /**
         * This is my favorite function, foo.
         *
         * @returns Nothing.
         */
        function foo(): void;
      ",
            Some(
                serde_json::json!([{"contexts": [{"comment": "JsdocBlock[endLine!=0]:not(:has(JsdocTag))"}], "matchDescription": "^\\S[\\s\\S]*\\S$"}]),
            ),
            None,
            Some(PathBuf::from("test.ts")),
        ),
        (
            "
          /**
           * @copyright
           */
          function quux () {
          }
      ",
            Some(serde_json::json!([{"nonemptyTags": false}])),
            None,
            None,
        ),
        (
            "
        /**
         * Example text. 🙂
         */
        export const example = () => { };
      ",
            None,
            None,
            None,
        ),
    ];

    let fail = vec![
        ("
          /**
           * foo.
           */
          const q = class {

          }
      ", Some(serde_json::json!([{"contexts": ["ClassExpression"]}])), None, None),
        ("
          /**
           * foo.
           */
          const q = class {

          }
      ", Some(serde_json::json!([{"contexts": ["ClassExpression"], "message": "Needs to begin with a capital letter and end with an end mark."}])), None, None),
        ("
          /**
           * foo.
           */
      ", Some(serde_json::json!([{"contexts": ["any"]}])), None, None),
        ("
          /**
           * foo.
           */
          const q = {

          };
      ", Some(serde_json::json!([{"contexts": ["ObjectExpression"]}])), None, None),
        ("
          /**
           * foo.
           */
          function quux () {

          }
      ", None, None, None),
        ("
          /**
           * Foo)
           */
          function quux () {

          }
      ", None, None, None),
        ("
          /**
           * тест.
           */
          function quux () {

          }
      ", Some(serde_json::json!([{"matchDescription": "[А-Я][А-я]+\\."}])), None, None),
        ("
          /**
           * тест.
           */
          function quux () {

          }
      ", Some(serde_json::json!([{"matchDescription": "[А-Я][А-я]+\\.", "message": "Needs to begin with a capital letter and end with an end mark."}])), None, None),
        ("
          /**
           * Abc.
           */
          function quux () {

          }
      ", Some(serde_json::json!([{"mainDescription": "[А-Я][А-я]+\\.", "tags": {"param": true}}])), None, None),
        ("
          /**
           * Abc.
           */
          function quux () {

          }
      ", Some(serde_json::json!([{"mainDescription": {"match": "[А-Я][А-я]+\\.", "message": "Needs to begin with a Cyrillic capital letter and end with a period."}, "tags": {"param": true}}])), None, None),
        ("
          /**
           * Foo
           */
          function quux () {

          }
      ", None, None, None),
        ("
          /**
           * Foo.
           *
           * @param foo foo.
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"tags": {"param": true}}])), None, None),
        ("
          /**
           * Foo.
           *
           * @template Abc, Def foo.
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"tags": {"template": true}}])), None, None),
        ("
          /**
           * Foo.
           *
           * @prop foo foo.
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"tags": {"prop": true}}])), None, None),
        ("
          /**
           * Foo.
           *
           * @summary foo.
           */
          function quux () {

          }
      ", None, None, None),
        ("
          /**
           * Foo.
           *
           * @author
           */
          function quux () {

          }
      ", Some(serde_json::json!([{"tags": {"author": ".+"}}])), None, None),
        ("
          /**
           * Foo.
           *
           * @x-tag
           */
          function quux () {

          }
      ", Some(serde_json::json!([{"tags": {"x-tag": ".+"}}])), None, None),
        ("
          /**
           * Foo.
           *
           * @description foo foo.
           */
          function quux (foo) {

          }
      ", None, None, None),
        ("
          /**
           * Foo
           *
           * @param foo foo.
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"mainDescription": "^[a-zA-Z]*\\s*$", "tags": {"param": true}}])), None, None),
        ("
          /**
           * Foo
           *
           * @param foo foo.
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"mainDescription": {"match": "^[a-zA-Z]*\\s*$", "message": "Letters only"}, "tags": {"param": {"match": true, "message": "Needs to begin with a capital letter and end with a period."}}}])), None, None),
        ("
          /**
           * Foo
           *
           * @param foo foo.
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"mainDescription": false, "tags": {"param": true}}])), None, None),
        ("
          /**
           * Foo.
           *
           * @param foo bar
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"tags": {"param": true}}])), None, None),
        ("
          /**
           * {@see Foo.bar} buz
           */
          function quux (foo) {

          }
      ", None, None, None),
        ("
          /**
           * Foo.
           *
           * @returns {number} foo
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"tags": {"returns": true}}])), None, None),
        ("
          /**
           * Foo.
           *
           * @returns foo.
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"tags": {"returns": true}}])), None, None),
        ("
          /**
           * lorem ipsum dolor sit amet, consectetur adipiscing elit. pellentesque elit diam,
           * iaculis eu dignissim sed, ultrices sed nisi. nulla at ligula auctor, consectetur neque sed,
           * tincidunt nibh. vivamus sit amet vulputate ligula. vivamus interdum elementum nisl,
           * vitae rutrum tortor semper ut. morbi porta ante vitae dictum fermentum.
           * proin ut nulla at quam convallis gravida in id elit. sed dolor mauris, blandit quis ante at,
           * consequat auctor magna. duis pharetra purus in porttitor mollis.
           */
          function longDescription (foo) {

          }
      ", None, None, None),
        ("
          /**
           * @arg {number} foo - Foo
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"tags": {"arg": true}}])), None, None),
        ("
          /**
           * @argument {number} foo - Foo
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"tags": {"argument": true}}])), None, None),
        ("
          /**
           * @return {number} foo
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"tags": {"return": true}}])), None, None),
        ("
          /**
           * Returns bar.
           *
           * @return {number} bar
           */
          function quux (foo) {

          }
      ", Some(serde_json::json!([{"tags": {"return": true}}])), None, None),
        ("
          /**
           * @param notRet
           * @returns Тест.
           */
          function quux () {

          }
      ", Some(serde_json::json!([{"tags": {"param": "[А-Я][А-я]+\\."}}])), None, None),
        ("
          /**
           * @description notRet
           * @returns Тест.
           */
          function quux () {

          }
      ", Some(serde_json::json!([{"tags": {"description": "[А-Я][А-я]+\\."}}])), None, None),
        ("
          /**
           * foo.
           */
          class quux {

          }
      ", Some(serde_json::json!([{"contexts": ["ClassDeclaration"]}])), None, None),
        ("
      class MyClass {
        /**
         * Abc
         */
        myClassField = 1
      }
      ", Some(serde_json::json!([{"contexts": ["PropertyDefinition"]}])), None, Some(PathBuf::from("test.ts"))),
        ("
          /**
           * foo.
           */
          interface quux {

          }
      ", Some(serde_json::json!([{"contexts": ["TSInterfaceDeclaration"]}])), None, Some(PathBuf::from("test.ts"))),
        ("
          const myObject = {
            /**
             * Bad description
             */
            myProp: true
          };
      ", Some(serde_json::json!([{"contexts": ["Property"]}])), None, None),
        ("
        /**
         * @param foo Foo bar
         */
        function quux (foo) {

        }
      ", Some(serde_json::json!([{"tags": {"param": true}}])), Some(serde_json::json!({"settings": {"jsdoc": {"tagNamePreference": {"description": false}}}})), None),
        ("
        /**
         * Foo bar
         */
        function quux (foo) {

        }
      ", None, Some(serde_json::json!({"settings": {"jsdoc": {"tagNamePreference": {"description": false}}}})), None),
        ("
          /**
           * Description with extra new line
           *
           */
          function quux () {

          }
      ", Some(serde_json::json!([{"matchDescription": "[\\s\\S]*\\S$"}])), None, None),
        ("
         /**
          *
          * This function does lots of things.
          */
          function quux () {

          }
      ", Some(serde_json::json!([{"matchDescription": "^\\S[\\s\\S]*\\S$"}])), None, None),
        ("
        /**
         *
         * @param
         */
      ", Some(serde_json::json!([{"contexts": ["any"], "matchDescription": "^\\S[\\s\\S]*\\S$"}])), None, None),
        // Disabled: this case uses a `comment` selector in `contexts`, which this rule does not support.
        // (
        //     "
        //     /** Does something very important. */
        //     function foo(): string;
        //     ",
        //     Some(serde_json::json!([{"contexts": [{"comment": "JsdocBlock[endLine=0]"}], "matchDescription": "^\\S[\\s\\S]*\\S$"}])),
        //     None,
        //     Some(PathBuf::from("test.ts")),
        // ),
        ("
          /**
           * @copyright
           */
          function quux () {
          }
      ", None, None, None),
    ];

    Tester::new(MatchDescription::NAME, MatchDescription::PLUGIN, pass, fail).test_and_snapshot();
}
