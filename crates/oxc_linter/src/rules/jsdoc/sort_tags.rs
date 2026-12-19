use std::{borrow::Cow, cmp::Ordering};

use rustc_hash::FxHashMap;
use schemars::JsonSchema;
use serde::Deserialize;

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

/// The default `tagSequence` of eslint-plugin-jsdoc, a single group of tags
/// in the preferred order.
///
/// <https://github.com/gajus/eslint-plugin-jsdoc/blob/v65.0.1/src/defaultTagOrder.js>
#[rustfmt::skip]
const DEFAULT_TAG_ORDER: [&str; 126] = [
    // Brief descriptions
    "summary",
    "typeSummary",
    // Module/file-level
    "module",
    "exports",
    "file",
    "fileoverview",
    "overview",
    "import",
    // Identifying (name, type)
    "template",
    "typedef",
    "interface",
    "record",
    "name",
    "kind",
    "type",
    "alias",
    "external",
    "host",
    "callback",
    "func",
    "function",
    "method",
    "class",
    "constructor",
    // Relationships
    "modifies",
    "mixes",
    "mixin",
    "mixinClass",
    "mixinFunction",
    "namespace",
    "borrows",
    "constructs",
    "lends",
    "implements",
    "requires",
    // Long descriptions
    "desc",
    "description",
    "classdesc",
    "tutorial",
    "copyright",
    "license",
    // Simple annotations
    "internal",
    "overload",
    "const",
    "constant",
    "final",
    "global",
    "readonly",
    "abstract",
    "virtual",
    "var",
    "member",
    "memberof",
    "memberof!",
    "inner",
    "instance",
    "inheritdoc",
    "inheritDoc",
    "override",
    "hideconstructor",
    // Core function/object info
    "param",
    "arg",
    "argument",
    "prop",
    "property",
    "return",
    "returns",
    // Important behavior details
    "async",
    "generator",
    "default",
    "defaultvalue",
    "enum",
    "augments",
    "extends",
    "throws",
    "exception",
    "yield",
    "yields",
    "event",
    "fires",
    "emits",
    "listens",
    "this",
    // Access
    "satisfies",
    "static",
    "private",
    "protected",
    "public",
    "access",
    "package",
    "-other",
    // Supplementary descriptions
    "see",
    "example",
    // METADATA
    // Other Closure (undocumented) metadata
    "closurePrimitive",
    "customElement",
    "expose",
    "hidden",
    "idGenerator",
    "meaning",
    "ngInject",
    "owner",
    "wizaction",
    // Other Closure (documented) metadata
    "define",
    "dict",
    "export",
    "externs",
    "implicitCast",
    "noalias",
    "nocollapse",
    "nocompile",
    "noinline",
    "nosideeffects",
    "polymer",
    "polymerBehavior",
    "preserve",
    "struct",
    "suppress",
    "unrestricted",
    // @homer0/prettier-plugin-jsdoc metadata
    "category",
    // Non-Closure metadata
    "ignore",
    "author",
    "version",
    "variation",
    "since",
    "deprecated",
    "todo",
];

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TagSequenceGroup {
    /// Array of tag names. The pseudo-tag `-other` marks where tags not in any group go.
    tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct SortTagsConfig {
    /// Array of tag group objects indicating the preferred sequence for sorting tags.
    ///
    /// Tag names earlier in the list are arranged first. The relative position of
    /// tags of the same name is not changed. Tags not in the list go to the
    /// `-other` position, or last if `-other` is absent.
    tag_sequence: Vec<TagSequenceGroup>,
    /// Sort tags not present in `tagSequence` alphabetically instead of keeping
    /// their original order.
    alphabetize_extras: bool,
    /// Number of blank lines expected between tag groups.
    lines_between: u32,
    /// Whether to report and fix blank lines between tag groups.
    report_tag_group_spacing: bool,
    /// Whether to report and fix blank lines between tags of the same group.
    report_intra_tag_group_spacing: bool,
    /// Maximum number of blank lines allowed after the given tag names,
    /// overriding `linesBetween`.
    tag_exceptions: FxHashMap<String, u32>,
}

impl Default for SortTagsConfig {
    fn default() -> Self {
        Self {
            tag_sequence: vec![TagSequenceGroup {
                tags: DEFAULT_TAG_ORDER.iter().map(|tag| (*tag).to_string()).collect(),
            }],
            alphabetize_extras: false,
            lines_between: 1,
            report_tag_group_spacing: true,
            report_intra_tag_group_spacing: true,
            tag_exceptions: FxHashMap::default(),
        }
    }
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct SortTags(Box<SortTagsConfig>);

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Sorts JSDoc tags by a specified sequence according to tag name, optionally
    /// checking blank lines between tag groups and between tags of the same group.
    ///
    /// Every `/**` block comment is checked, whether or not it is attached to a node.
    /// Only tag names and blank lines between tags are examined, not types or
    /// descriptions.
    ///
    /// At most one kind of problem is reported per block, in this order:
    ///
    /// 1. `Tags are not in the prescribed order: ...` when the tags are not sorted
    ///    by [`tagSequence`](#tagsequence). Reported once per block, on the first tag
    ///    that has to move.
    /// 2. `Tag groups do not have the expected whitespace` when the last tag of a
    ///    group is not followed by exactly [`linesBetween`](#linesbetween) blank lines.
    /// 3. `Intra-group tags have unexpected whitespace` when a tag that is not the
    ///    last of its group is followed by more blank lines than its
    ///    [`tagExceptions`](#tagexceptions) value allows.
    ///
    /// All three diagnostics are fixable.
    ///
    /// ### Why is this bad?
    ///
    /// A consistent tag order makes JSDoc blocks easier to scan and keep in sync,
    /// and unexpected blank lines inside or between groups obscure the grouping.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /**
    ///  * @returns {number}
    ///  * @param {number} a
    ///  */
    /// function add(a) {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /**
    ///  * @param {number} a
    ///  * @returns {number}
    ///  */
    /// function add(a) {}
    /// ```
    ///
    /// ### Options
    ///
    /// ```json [Config (.oxlintrc.json)]
    /// {
    ///   "plugins": ["jsdoc"],
    ///   "rules": {
    ///     "jsdoc/sort-tags": ["error", {
    ///       "tagSequence": [{ "tags": ["param"] }, { "tags": ["returns"] }],
    ///       "linesBetween": 1,
    ///       "alphabetizeExtras": false,
    ///       "reportTagGroupSpacing": true,
    ///       "reportIntraTagGroupSpacing": true,
    ///       "tagExceptions": { "example": 1 }
    ///     }]
    ///   }
    /// }
    /// ```
    ///
    /// #### tagSequence
    ///
    /// An array of `{ "tags": [...] }` groups giving the order. Tags not in any
    /// group go at the `-other` pseudo-tag's position, or last if `-other` is absent.
    /// Defaults to the `defaultTagOrder` of eslint-plugin-jsdoc, a single group with
    /// no lines between tags by default.
    ///
    /// #### alphabetizeExtras
    ///
    /// Sort tags that are not in `tagSequence` alphabetically instead of keeping
    /// their original order. Supplying an empty `tagSequence` with this option
    /// alphabetizes all tags. Defaults to `false`.
    ///
    /// #### linesBetween
    ///
    /// Number of blank lines expected between tag groups. Defaults to `1`.
    ///
    /// #### reportTagGroupSpacing
    ///
    /// Whether to report and fix blank lines between tag groups. Defaults to `true`.
    /// The very last tag of a block is never checked.
    ///
    /// #### reportIntraTagGroupSpacing
    ///
    /// Whether to report and fix blank lines between tags of the same group.
    /// Defaults to `true`.
    ///
    /// #### tagExceptions
    ///
    /// Map of tag name to the maximum number of blank lines allowed after that tag.
    /// Defaults to `{}`.
    ///
    /// ### Settings
    ///
    /// Blocks with `@private` or `@access private` are skipped when
    /// [`settings.jsdoc.ignorePrivate`](/docs/guide/usage/linter/config-file-reference.html#settings-jsdoc)
    /// is enabled, and blocks with `@internal` are skipped when
    /// `settings.jsdoc.ignoreInternal` is enabled.
    SortTags,
    jsdoc,
    style,
    fix,
    config = SortTagsConfig,
    version = "next",
    short_description = "Sorts tags by a specified sequence according to tag name, optionally adding line breaks between tag groups.",
);

impl Rule for SortTags {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        for jsdoc in ctx.jsdoc().iter_all() {
            if should_ignore_as_private(jsdoc, settings)
                || should_ignore_as_internal(jsdoc, settings)
            {
                continue;
            }
            self.check_jsdoc(ctx, jsdoc);
        }
    }
}

impl SortTags {
    fn check_jsdoc(&self, ctx: &LintContext<'_>, jsdoc: &JSDoc<'_>) {
        if !ctx.source_range(jsdoc.span).starts_with(is_js_whitespace) {
            return;
        }

        let tags = jsdoc.tags();
        if tags.len() < 2 {
            return;
        }

        let source = ctx.source_text();
        let comment_span = jsdoc.comment_span();
        let lines = CommentLines::new(source, comment_span);

        let mut tag_lines = Vec::with_capacity(tags.len());
        for tag in tags {
            let Some(line) = lines.line_of(tag.kind.span.start) else { return };
            let valid_prefix = if line == 0 {
                let after_opener = (comment_span.start + 3) as usize;
                let tag_start = tag.kind.span.start as usize;
                tag_start >= after_opener
                    && source[after_opener..tag_start].chars().all(is_js_whitespace)
            } else {
                let prefix = &source[lines.line_start(line) as usize..tag.kind.span.start as usize];
                prefix.bytes().all(|byte| matches!(byte, b' ' | b'\t' | b'*'))
            };
            if !valid_prefix {
                return;
            }
            if tag_lines.last().is_some_and(|&last| last >= line) {
                return;
            }
            tag_lines.push(line);
        }

        let close_line = lines.line_count() - 1;
        let closing_is_own_line = lines.is_closing_delimiter_only(close_line);

        let config = &self.0;
        let tag_names = tags.iter().map(|tag| tag.kind.parsed()).collect::<Vec<&str>>();
        let tag_list = config
            .tag_sequence
            .iter()
            .flat_map(|group| group.tags.iter().map(String::as_str))
            .collect::<Vec<&str>>();
        let end_pos = tag_list.iter().position(|tag| *tag == "-other").unwrap_or(tag_list.len());
        let tag_positions = tag_names
            .iter()
            .map(|name| tag_list.iter().position(|tag| tag == name))
            .collect::<Vec<Option<usize>>>();

        let mut order = (0..tags.len()).collect::<Vec<usize>>();
        order.sort_by(|&a, &b| {
            let (new_name, old_name) = (tag_names[a], tag_names[b]);
            if new_name == old_name {
                return Ordering::Equal;
            }
            let new_pos = tag_positions[a];
            let old_pos = tag_positions[b];
            match new_pos.unwrap_or(end_pos).cmp(&old_pos.unwrap_or(end_pos)) {
                Ordering::Equal if config.alphabetize_extras && new_pos.is_none() => {
                    new_name.cmp(old_name)
                }
                ordering => ordering,
            }
        });

        if let Some(first_diff) = (0..tags.len()).position(|i| order[i] != i) {
            let tag_list_text = if tag_list.is_empty() {
                "(alphabetical)".to_string()
            } else {
                tag_list.join(", ")
            };
            let diagnostic = OxcDiagnostic::warn(format!(
                "Tags are not in the prescribed order: {tag_list_text}"
            ))
            .with_label(lines.line_span(tag_lines[first_diff]));
            let tag_lines = &tag_lines;
            let order = &order;
            ctx.diagnostic_with_fix(diagnostic, |fixer| {
                let line_ending = lines.line_ending(0);
                let move_opening = first_diff == 0 && tag_lines[0] == 0;
                let closing_indent = if closing_is_own_line {
                    let (start, end) = lines.line(close_line);
                    let line = &source[start as usize..end as usize];
                    let whitespace_len = line.len() - line.trim_start().len();
                    Cow::Borrowed(&line[..whitespace_len])
                } else {
                    let line_start = source[..comment_span.start as usize]
                        .rfind(is_line_terminator)
                        .map_or(0, |pos| {
                            pos + source[pos..].chars().next().map_or(0, char::len_utf8)
                        });
                    let before_comment = &source[line_start..comment_span.start as usize];
                    let whitespace_len = before_comment.len() - before_comment.trim_start().len();
                    Cow::Owned(format!("{} ", &before_comment[..whitespace_len]))
                };
                let start = if move_opening {
                    comment_span.start
                } else {
                    lines.line_start(tag_lines[first_diff])
                };
                let end = if closing_is_own_line {
                    lines.line_start(close_line)
                } else {
                    comment_span.end
                };
                let mut text = String::with_capacity((end - start) as usize + 16);
                if move_opening {
                    text.push_str("/**");
                    text.push_str(line_ending);
                }
                for &tag in &order[first_diff..] {
                    if tag == 0 && tag_lines[0] == 0 {
                        text.push_str(&closing_indent);
                        text.push('*');
                        let tag_end = lines.line_start(tag_lines[1]);
                        text.push_str(
                            fixer.source_range(Span::new(comment_span.start + 3, tag_end)),
                        );
                    } else if tag + 1 == tags.len() && !closing_is_own_line {
                        let content_end = lines.closing_content_end(close_line);
                        text.push_str(fixer.source_range(Span::new(
                            lines.line_start(tag_lines[tag]),
                            content_end,
                        )));
                        text.push_str(line_ending);
                    } else {
                        let tag_end = if tag + 1 < tags.len() {
                            lines.line_start(tag_lines[tag + 1])
                        } else {
                            lines.line_start(close_line)
                        };
                        text.push_str(
                            fixer
                                .source_range(Span::new(lines.line_start(tag_lines[tag]), tag_end)),
                        );
                    }
                }
                if !closing_is_own_line {
                    text.push_str(&closing_indent);
                    text.push_str("*/");
                }
                fixer.replace(Span::new(start, end), text)
            });
            return;
        }

        let blank_lines_after = |index: usize| {
            lines.trailing_blank_lines(
                tag_lines[index],
                tag_lines.get(index + 1).copied().unwrap_or(close_line),
            )
        };

        let mut last_tags_of_group = Vec::new();
        let mut bad_last_tags = Vec::new();
        let mut idx = 0;
        for group in &config.tag_sequence {
            let has_other = group.tags.iter().any(|tag| tag == "-other");
            let mut last_tag = None;
            while idx < tags.len() {
                let name = tag_names[idx];
                let in_group = group.tags.iter().any(|tag| tag == name)
                    || (has_other && tag_positions[idx].is_none());
                if !in_group {
                    break;
                }
                last_tag = Some(idx);
                idx += 1;
            }
            if let Some(last_tag) = last_tag {
                last_tags_of_group.push(last_tag);
                if idx < tags.len() && blank_lines_after(last_tag) != config.lines_between as usize
                {
                    bad_last_tags.push(last_tag);
                }
            }
        }

        if config.report_tag_group_spacing && !bad_last_tags.is_empty() {
            let lines_between = config.lines_between as usize;
            for &tag in &bad_last_tags {
                let diagnostic =
                    OxcDiagnostic::warn("Tag groups do not have the expected whitespace")
                        .with_label(lines.line_span(tag_lines[tag]));
                let tag_lines = &tag_lines;
                let blank_lines_after = &blank_lines_after;
                ctx.diagnostic_with_fix(diagnostic, |fixer| {
                    fix_blank_lines(
                        fixer,
                        &lines,
                        source,
                        tag_lines[tag + 1],
                        blank_lines_after(tag),
                        lines_between,
                    )
                });
            }
            return;
        }

        if !config.report_intra_tag_group_spacing {
            return;
        }
        for index in 0..tags.len() - 1 {
            if last_tags_of_group.contains(&index) {
                continue;
            }
            let blank_count = blank_lines_after(index);
            if blank_count == 0 {
                continue;
            }
            let allowed =
                config.tag_exceptions.get(tag_names[index]).copied().unwrap_or(0) as usize;
            if allowed >= blank_count {
                continue;
            }
            let diagnostic = OxcDiagnostic::warn("Intra-group tags have unexpected whitespace")
                .with_label(lines.line_span(tag_lines[index]));
            let tag_lines = &tag_lines;
            ctx.diagnostic_with_fix(diagnostic, |fixer| {
                let next_line = tag_lines[index + 1];
                let remove_count = blank_count - allowed;
                let remove_start = lines.line_start(next_line - remove_count);
                let remove_end = lines.line_start(next_line);
                fixer.delete_range(Span::new(remove_start, remove_end))
            });
        }
    }
}

fn is_js_whitespace(ch: char) -> bool {
    is_white_space(ch) || is_line_terminator(ch)
}

/// Replace the blank lines before the tag on line `next_line` with `target`
/// blank lines, matching the style of the existing blank lines when present.
fn fix_blank_lines(
    fixer: crate::fixer::RuleFixer<'_, '_>,
    lines: &CommentLines<'_>,
    source: &str,
    next_line: usize,
    blank_count: usize,
    target: usize,
) -> crate::fixer::RuleFix {
    let blank_start = lines.line_start(next_line - blank_count);
    let next_start = lines.line_start(next_line);

    let blank_line = if blank_count > 0 {
        Cow::Borrowed(lines.full_line(next_line - blank_count))
    } else {
        let line_ending = lines.line_ending(next_line - 1);
        let (start, end) = lines.line(next_line);
        let line = &source[start as usize..end as usize];
        let whitespace_len = line.len() - line.trim_start().len();
        Cow::Owned(format!("{}*{line_ending}", &line[..whitespace_len]))
    };

    let mut text = String::with_capacity(blank_line.len() * target);
    for _ in 0..target {
        text.push_str(&blank_line);
    }
    fixer.replace(Span::new(blank_start, next_start), text)
}

/// The lines of a JSDoc block comment.
struct CommentLines<'a> {
    text: &'a str,
    /// Byte offset of the start of each line.
    starts: Vec<u32>,
    /// Byte offset of the end of each line, excluding its line ending.
    content_ends: Vec<u32>,
    /// Byte offset of the end of the comment, at the trailing `*/`.
    end: u32,
}

impl<'a> CommentLines<'a> {
    fn new(text: &'a str, span: Span) -> Self {
        let mut starts = Vec::new();
        let mut content_ends = Vec::new();
        let mut line_start = span.start;
        while line_start < span.end {
            starts.push(line_start);
            let Some(newline) = text[line_start as usize..span.end as usize].find('\n') else {
                content_ends.push(span.end);
                break;
            };
            let mut content_end = line_start + u32::try_from(newline).unwrap();
            if content_end > line_start && text.as_bytes()[content_end as usize - 1] == b'\r' {
                content_end -= 1;
            }
            content_ends.push(content_end);
            line_start += u32::try_from(newline).unwrap() + 1;
        }
        Self { text, starts, content_ends, end: span.end }
    }

    fn line_count(&self) -> usize {
        self.starts.len()
    }

    fn line_start(&self, index: usize) -> u32 {
        self.starts[index]
    }

    /// Start and content end of a line, excluding its line ending.
    fn line(&self, index: usize) -> (u32, u32) {
        (self.starts[index], self.content_ends[index])
    }

    fn line_span(&self, index: usize) -> Span {
        let (start, end) = self.line(index);
        Span::new(start, end)
    }

    fn full_line(&self, index: usize) -> &'a str {
        let start = self.starts[index];
        let end = self.starts.get(index + 1).copied().unwrap_or(self.end);
        &self.text[start as usize..end as usize]
    }

    fn line_ending(&self, index: usize) -> &'a str {
        let end = self.content_ends[index];
        let full_end = self.starts.get(index + 1).copied().unwrap_or(self.end);
        if full_end > end && self.text.as_bytes()[end as usize] == b'\r' { "\r\n" } else { "\n" }
    }

    fn line_of(&self, offset: u32) -> Option<usize> {
        if offset < self.starts[0] || offset >= self.end {
            return None;
        }
        Some(self.starts.partition_point(|&start| start <= offset) - 1)
    }

    /// Whether a line contains nothing but whitespace and `*` delimiters,
    /// like comment-parser's delimiter-only lines.
    fn is_blank(&self, index: usize) -> bool {
        let (start, end) = self.line(index);
        let content = self.text[start as usize..end as usize].trim();
        content.is_empty() || content.chars().all(|char| char == '*')
    }

    /// Number of consecutive blank lines immediately before `boundary_line`,
    /// starting after `tag_line`.
    fn trailing_blank_lines(&self, tag_line: usize, boundary_line: usize) -> usize {
        let mut count = 0;
        let mut line = boundary_line;
        while line > tag_line {
            line -= 1;
            if self.is_blank(line) {
                count += 1;
            } else {
                break;
            }
        }
        count
    }

    /// Whether the line contains only the closing `*/` delimiter, possibly
    /// preceded by `*` delimiters.
    fn is_closing_delimiter_only(&self, index: usize) -> bool {
        let (start, end) = self.line(index);
        let content = self.text[start as usize..end as usize].trim();
        let Some(delimiters) = content.strip_suffix("*/") else { return false };
        delimiters.chars().all(|char| char == '*' || char.is_whitespace())
    }

    fn closing_content_end(&self, index: usize) -> u32 {
        let (start, end) = self.line(index);
        let line = &self.text[start as usize..end as usize];
        let before_close = line.strip_suffix("*/").unwrap_or(line);
        let trimmed = before_close.trim_end_matches([' ', '\t']);
        start + u32::try_from(trimmed.len()).unwrap()
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let tag_sequence_user = serde_json::json!([
        { "tags": ["since", "access"] },
        { "tags": ["class", "augments", "mixes"] },
        { "tags": ["alias", "memberof"] },
        { "tags": ["see", "link", "global"] },
        { "tags": ["fires", "listens"] },
        { "tags": ["param"] },
        { "tags": ["yields"] },
        { "tags": ["returns"] },
    ]);

    let tag_sequence_user_2 = serde_json::json!([
        { "tags": ["since", "access"] },
        { "tags": ["class", "augments", "mixes"] },
        { "tags": ["alias", "memberof"] },
        { "tags": ["see", "link", "global"] },
        { "tags": ["fires", "-other", "listens"] },
        { "tags": ["param"] },
        { "tags": ["yields"] },
        { "tags": ["returns"] },
    ]);

    let tag_sequence_faker = serde_json::json!([
        { "tags": ["internal"] },
        { "tags": ["template", "param"] },
        { "tags": ["returns"] },
        { "tags": ["throws"] },
        { "tags": ["see"] },
        { "tags": ["example"] },
        { "tags": ["since"] },
        { "tags": ["deprecated"] },
    ]);

    let pass = vec![
        (
            r"
/**
 * @param b
 * @param a
 * @returns {string}
 */
function quux () {}
",
            None,
            None,
        ),
        (
            r"
/**
 * @abc
 * @def
 * @xyz
 */
function quux () {}
",
            Some(serde_json::json!([{ "alphabetizeExtras": true }])),
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{ "alphabetizeExtras": false }])),
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{ "tagSequence": [{ "tags": ["def", "xyz", "abc"] }] }])),
            None,
        ),
        (
            r"
/** @def */
function quux () {}
",
            None,
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz
 *
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz A multiline
 * description
 *
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
            None,
        ),
        (
            r"
/**
 * Foo
 *
 * @see https://github.com/jaredhanson/passport/blob/v0.4.1/lib/middleware/authenticate.js#L217
 *
 * @param {(
 *  req: express.Request,
 *  done: (error: any, user?: any, info?: any) => void
 * ) => void} verify - callback to excute custom authentication logic
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
            None,
        ),
        (
            r"
/**
 * Constructor.
 *
 * @public
 *
 * @param {string} [message] - Error message.
 */
",
            Some(serde_json::json!([{
                "tagSequence": [
                    { "tags": ["since", "access"] },
                    { "tags": ["class", "augments", "mixes"] },
                    { "tags": ["alias", "memberof"] },
                    { "tags": ["public", "protected", "private", "override"] },
                    { "tags": ["override", "async"] },
                    { "tags": ["see", "link", "global"] },
                    { "tags": ["param"] },
                    { "tags": ["yields"] },
                    { "tags": ["returns"] },
                    { "tags": ["fires", "-other", "listens"] },
                ],
            }])),
            None,
        ),
        (
            r"
/**
 * @param options.mode The mode to generate the birthdate. Supported modes are `'age'` and `'year'` .
 *
 * There are two modes available `'age'` and `'year'`:
 * - `'age'`: The min and max options define the age of the person (e.g. `18` - `42`).
 * - `'year'`: The min and max options define the range the birthdate may be in (e.g. `1900` - `2000`).
 *
 * Defaults to `year`.
 *
 * @example
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_faker }])),
            None,
        ),
        (
            r"
/**
 * @example
 * enum Color { Red, Green, Blue }
 * faker.helpers.enumValue(Color) // 1 (Green)
 *
 * enum Direction { North = 'North', South = 'South'}
 * faker.helpers.enumValue(Direction) // 'South'
 *
 * enum HttpStatus { Ok = 200, Created = 201, BadRequest = 400, Unauthorized = 401 }
 * faker.helpers.enumValue(HttpStatus) // 200 (Ok)
 *
 * @since 8.0.0
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_faker }])),
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 2,
                "reportTagGroupSpacing": false,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
            None,
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 *
 * @tutorial Asd
 * @license MIT
 *
 * @tutorial Asd
 * @license MIT
 *
 */
",
            Some(serde_json::json!([{
                "reportIntraTagGroupSpacing": false,
                "tagSequence": tag_sequence_user,
            }])),
            None,
        ),
        (
            r"
/**
 * @param b
 * @param a
 * @returns {string}
 * @example abc
 *
 * @example def
 */
function quux () {}
",
            Some(serde_json::json!([{ "linesBetween": 0, "tagExceptions": { "example": 1 } }])),
            None,
        ),
        (
            r"
/**
 * @param {number} a
 * @param {number} b
 * @returns {number}
 */
export function add(a, b) {
  return a + b;
}
",
            None,
            None,
        ),
        (
            r"
/**
 * @param {number} a
 * @param {number} b
 *
 * @returns {number}
 */
export function add(a, b) {
  return a + b;
}
",
            Some(serde_json::json!([
              {
                "linesBetween": 1,
                "tagSequence": [{ "tags": ["param"] }, { "tags": ["returns"] }],
              },
            ])),
            None,
        ),
        (
            r"
/**
 * @param {number} a
 * @param {number} b
 * @example add(1, 2)
 *
 * @example add(3, 4)
 */
export function add(a, b) {
  return a + b;
}
",
            Some(serde_json::json!([
              { "linesBetween": 0, "tagExceptions": { "example": 1 } },
            ])),
            None,
        ),
        (
            r"
/**
 * @param {number} a
 *
 * @todo remember something
 */
export function add(a) {
  return a;
}
",
            Some(serde_json::json!([
              { "tagSequence": [{ "tags": ["param"] }, { "tags": ["returns"] }] },
            ])),
            None,
        ),
        (
            r"
/**
 * @alpha
 * @beta
 */
function quux() {}
",
            Some(serde_json::json!([
              { "tagSequence": [], "alphabetizeExtras": true },
            ])),
            None,
        ),
        (
            r"
/** @returns {number} */
function quux() {}
",
            None,
            None,
        ),
        (
            r"
/**
 * @returns {number}
 * @param {number} a
 * @private
 */
function quux(a) {}
",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": { "ignorePrivate": true } },
            })),
        ),
        (
            r"
/**
 * @returns {number}
 * @param {number} a
 * @internal
 */
function quux(a) {}
",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": { "ignoreInternal": true } },
            })),
        ),
        (
            r"
/***
 * @returns {string}
 * @param a
 */
function quux() {}
",
            None,
            None,
        ),
        (
            r"
/**@returns {string}
 * @param a
 */
function quux() {}
",
            None,
            None,
        ),
    ];

    let fail = vec![
        (
            "/**\r\n * @param a A\r\n * @example quux(a);\r\n */\r\nfunction quux (a) {}\r\n",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [{ "tags": ["param"] }, { "tags": ["example"] }],
            }])),
            None,
        ),
        (
            r"
/**
 * @returns {string}
 * @param b
 * @param a
 */
function quux () {}
",
            None,
            None,
        ),
        (
            r"
/**
 * Some description
 * @returns {string}
 * @param b
 * @param a
 */
function quux () {}
",
            None,
            None,
        ),
        (
            r"
/**
 * @returns {string}
 * @param b A long
 *   description
 * @param a
 */
function quux () {}
",
            None,
            None,
        ),
        (
            r"
/**
 * Some description
 * @returns {string}
 * @param b A long
 *   description
 * @param a
 */
function quux () {}
",
            None,
            None,
        ),
        (
            r"
/**
 * @param b A long
 *   description
 * @returns {string}
 * @param a
 */
function quux () {}
",
            None,
            None,
        ),
        (
            r"
/**
 * @typedef Foo<T>
 * @template {Object} T
 * @prop {T} bar
 */
",
            None,
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{ "alphabetizeExtras": true }])),
            None,
        ),
        (
            r"
/**
 * @xyz
 * @def
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{ "tagSequence": [{ "tags": ["def", "xyz", "abc"] }] }])),
            None,
        ),
        (
            r"
/**
 * @xyz
 * @def
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "tagSequence": [{ "tags": ["def", "xyz"] }, { "tags": ["abc"] }],
            }])),
            None,
        ),
        (
            r"
/**
 * @returns {string}
 * @ignore
 * @param b A long
 *   description
 * @param a
 * @module
 */
function quux () {}
",
            None,
            None,
        ),
        (
            r"
/**
 * @xyz
 * @abc
 * @abc
 * @def
 * @xyz
 */
function quux () {}
",
            Some(serde_json::json!([{ "alphabetizeExtras": true }])),
            None,
        ),
        (
            r"
/**
 * @param b A long
 *   description
 * @module
 */
function quux () {}
",
            None,
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 2,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz
 *
 *
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz A multiline
 * description
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 2,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz
 * @xyz
 *
 *
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
            None,
        ),
        (
            r"
/**
 * Foo
 *
 * @param {(
 *  req: express.Request,
 *  done: (error: any, user?: any, info?: any) => void
 * ) => void} verify - callback to excute custom authentication logic
 * @see https://github.com/jaredhanson/passport/blob/v0.4.1/lib/middleware/authenticate.js#L217
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
            None,
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @tutorial Asd
 * @license MIT
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @tutorial Asd
 * @license MIT
 *
 * @yields {string} Yielded value description.
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @returns {string} Return value description.
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
            None,
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 * @tutorial Asd
 * @license MIT
 *
 * @tutorial Asd
 * @license MIT
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
            None,
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 *
 * @tutorial Asd
 * @license MIT
 *
 * @tutorial Asd
 * @license MIT
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
            None,
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 *
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 *
 * @tutorial Asd
 * @license MIT
 * @tutorial Asd
 * @license MIT
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
            None,
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 *
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 *
 * @tutorial Asd
 * @license MIT
 * @tutorial Asd
 * @license MIT
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
            None,
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @tutorial Asd
 * @license MIT
 *
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user_2 }])),
            None,
        ),
        (
            r"
/**
 * @def
 * @zzz
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "-other", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
            None,
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @tutorial Asd
 *
 * @license MIT
 *
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user_2 }])),
            None,
        ),
        (
            r"
/**
 * Makes an A.
 * @constructor A
 *
 * @param a The a.
 */
function A (a) {}
",
            None,
            None,
        ),
        (
            r"
/**
 * @xyz
 * @def
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{ "alphabetizeExtras": true, "tagSequence": [] }])),
            None,
        ),
        (
            r"
/**
 * @example
 * enum Color { Red, Green, Blue }
 * faker.helpers.enumValue(Color) // 1 (Green)
 *
 * enum Direction { North = 'North', South = 'South'}
 * faker.helpers.enumValue(Direction) // 'South'
 *
 * enum HttpStatus { Ok = 200, Created = 201, BadRequest = 400, Unauthorized = 401 }
 * faker.helpers.enumValue(HttpStatus) // 200 (Ok)
 * @since 8.0.0
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_faker }])),
            None,
        ),
        (
            r"
/**
 * @param b
 * @param a
 * @returns {string}
 * @example abc
 *
 *
 * @example def
 */
function quux () {}
",
            Some(serde_json::json!([{ "linesBetween": 0, "tagExceptions": { "example": 1 } }])),
            None,
        ),
        (
            r"
        /** @returns {string}
         * @param b
         * @param a
         */
        function quux () {}
",
            None,
            None,
        ),
        (
            r"
        /** @example abc
         * @param b
         * @param a
         * @returns {string}
         */
        function quux () {}
",
            None,
            None,
        ),
        (
            r"
        /** @returns {number} The sum
         *   of both numbers.
         * @param {number} a The a.
         */
        function quux (a) {}
",
            None,
            None,
        ),
        (
            r"
        /**
         * @returns {string} The result
         * @param a The a
         *   more about a */
        function quux (a) {}
",
            None,
            None,
        ),
        (
            r"
        /**
         * @returns {string} The result
         * @param a The a */
        function quux (a) {}
",
            None,
            None,
        ),
        (
            r"
/**
 * @returns {number}
 * @param {number} a
 * @param {number} b
 */
export function add(a, b) {
  return a + b;
}
",
            None,
            None,
        ),
        (
            r"
/**
 * @param {number} a
 * @param {number} b
 * @returns {number}
 */
export function add(a, b) {
  return a + b;
}
",
            Some(serde_json::json!([
              {
                "linesBetween": 1,
                "tagSequence": [{ "tags": ["param"] }, { "tags": ["returns"] }],
              },
            ])),
            None,
        ),
        (
            r"
/**
 * @param {number} a
 * @param {number} b
 * @example add(1, 2)
 *
 *
 * @example add(3, 4)
 */
export function add(a, b) {
  return a + b;
}
",
            Some(serde_json::json!([
              { "linesBetween": 0, "tagExceptions": { "example": 1 } },
            ])),
            None,
        ),
        (
            r"
/**
 * @zeta
 * @beta
 * @alpha
 */
function quux() {}
",
            Some(serde_json::json!([
              { "tagSequence": [], "alphabetizeExtras": true },
            ])),
            None,
        ),
        (
            r"
/**
  @param a *bold* 日本語
  @returns {number}
 */
function quux(a) {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [{ "tags": ["param"] }, { "tags": ["returns"] }],
            }])),
            None,
        ),
        (
            r"
/** @param a
 * @returns {number}
 */
function quux(a) {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [{ "tags": ["param"] }, { "tags": ["returns"] }],
            }])),
            None,
        ),
        (
            r"
/**
 * @param a First paragraph.
 *
 * Second paragraph.
 *
 * @param b
 */
function quux(a, b) {}
",
            None,
            None,
        ),
    ];

    let fix = vec![
        (
            "/**\r\n * @param a A\r\n * @example quux(a);\r\n */\r\nfunction quux (a) {}\r\n",
            "/**\r\n * @param a A\r\n *\r\n * @example quux(a);\r\n */\r\nfunction quux (a) {}\r\n",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [{ "tags": ["param"] }, { "tags": ["example"] }],
            }])),
        ),
        (
            r"
/**
 * @returns {string}
 * @param b
 * @param a
 */
function quux () {}
",
            r"
/**
 * @param b
 * @param a
 * @returns {string}
 */
function quux () {}
",
            None,
        ),
        (
            r"
/**
 * Some description
 * @returns {string}
 * @param b
 * @param a
 */
function quux () {}
",
            r"
/**
 * Some description
 * @param b
 * @param a
 * @returns {string}
 */
function quux () {}
",
            None,
        ),
        (
            r"
/**
 * @returns {string}
 * @param b A long
 *   description
 * @param a
 */
function quux () {}
",
            r"
/**
 * @param b A long
 *   description
 * @param a
 * @returns {string}
 */
function quux () {}
",
            None,
        ),
        (
            r"
/**
 * Some description
 * @returns {string}
 * @param b A long
 *   description
 * @param a
 */
function quux () {}
",
            r"
/**
 * Some description
 * @param b A long
 *   description
 * @param a
 * @returns {string}
 */
function quux () {}
",
            None,
        ),
        (
            r"
/**
 * @param b A long
 *   description
 * @returns {string}
 * @param a
 */
function quux () {}
",
            r"
/**
 * @param b A long
 *   description
 * @param a
 * @returns {string}
 */
function quux () {}
",
            None,
        ),
        (
            r"
/**
 * @typedef Foo<T>
 * @template {Object} T
 * @prop {T} bar
 */
",
            r"
/**
 * @template {Object} T
 * @typedef Foo<T>
 * @prop {T} bar
 */
",
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz
 * @abc
 */
function quux () {}
",
            r"
/**
 * @abc
 * @def
 * @xyz
 */
function quux () {}
",
            Some(serde_json::json!([{ "alphabetizeExtras": true }])),
        ),
        (
            r"
/**
 * @xyz
 * @def
 * @abc
 */
function quux () {}
",
            r"
/**
 * @def
 * @xyz
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{ "tagSequence": [{ "tags": ["def", "xyz", "abc"] }] }])),
        ),
        (
            r"
/**
 * @xyz
 * @def
 * @abc
 */
function quux () {}
",
            r"
/**
 * @def
 * @xyz
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "tagSequence": [{ "tags": ["def", "xyz"] }, { "tags": ["abc"] }],
            }])),
        ),
        (
            r"
/**
 * @returns {string}
 * @ignore
 * @param b A long
 *   description
 * @param a
 * @module
 */
function quux () {}
",
            r"
/**
 * @module
 * @param b A long
 *   description
 * @param a
 * @returns {string}
 * @ignore
 */
function quux () {}
",
            None,
        ),
        (
            r"
/**
 * @xyz
 * @abc
 * @abc
 * @def
 * @xyz
 */
function quux () {}
",
            r"
/**
 * @abc
 * @abc
 * @def
 * @xyz
 * @xyz
 */
function quux () {}
",
            Some(serde_json::json!([{ "alphabetizeExtras": true }])),
        ),
        (
            r"
/**
 * @param b A long
 *   description
 * @module
 */
function quux () {}
",
            r"
/**
 * @module
 * @param b A long
 *   description
 */
function quux () {}
",
            None,
        ),
        (
            r"
/**
 * @def
 * @xyz
 * @abc
 */
function quux () {}
",
            r"
/**
 * @def
 * @xyz
 *
 *
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 2,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
        ),
        (
            r"
/**
 * @def
 * @xyz
 *
 *
 * @abc
 */
function quux () {}
",
            r"
/**
 * @def
 * @xyz
 *
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
        ),
        (
            r"
/**
 * @def
 * @xyz A multiline
 * description
 * @abc
 */
function quux () {}
",
            r"
/**
 * @def
 * @xyz A multiline
 * description
 *
 *
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 2,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
        ),
        (
            r"
/**
 * @def
 * @xyz
 * @xyz
 *
 *
 * @abc
 */
function quux () {}
",
            r"
/**
 * @def
 * @xyz
 * @xyz
 *
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
        ),
        (
            r"
/**
 * Foo
 *
 * @param {(
 *  req: express.Request,
 *  done: (error: any, user?: any, info?: any) => void
 * ) => void} verify - callback to excute custom authentication logic
 * @see https://github.com/jaredhanson/passport/blob/v0.4.1/lib/middleware/authenticate.js#L217
 *
 */
",
            r"
/**
 * Foo
 *
 * @see https://github.com/jaredhanson/passport/blob/v0.4.1/lib/middleware/authenticate.js#L217
 *
 * @param {(
 *  req: express.Request,
 *  done: (error: any, user?: any, info?: any) => void
 * ) => void} verify - callback to excute custom authentication logic
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @tutorial Asd
 * @license MIT
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @tutorial Asd
 * @license MIT
 *
 * @yields {string} Yielded value description.
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @returns {string} Return value description.
 */
",
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 * @tutorial Asd
 * @license MIT
 *
 * @tutorial Asd
 * @license MIT
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 * @tutorial Asd
 * @license MIT
 *
 * @tutorial Asd
 * @license MIT
 *
 */
",
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 *
 * @tutorial Asd
 * @license MIT
 *
 * @tutorial Asd
 * @license MIT
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 *
 * @tutorial Asd
 * @license MIT
 *
 * @tutorial Asd
 * @license MIT
 *
 */
",
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 *
 * @tutorial Asd
 * @license MIT
 * @tutorial Asd
 * @license MIT
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 *
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 *
 * @tutorial Asd
 * @license MIT
 * @tutorial Asd
 * @license MIT
 *
 */
",
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 *
 * @tutorial Asd
 * @license MIT
 * @tutorial Asd
 * @license MIT
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 *
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 *
 * @tutorial Asd
 * @license MIT
 * @tutorial Asd
 * @license MIT
 *
 */
",
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 *
 * @tutorial Asd
 * @license MIT
 * @tutorial Asd
 * @license MIT
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user }])),
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @tutorial Asd
 * @license MIT
 *
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 */
",
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @tutorial Asd
 * @license MIT
 * @listens event:eventName
 * @listens className~event:eventName
 *
 * @param {string} var1 - Description.
 * @param {string} var2 - Description of optional variable.
 * @param {string} var3 - Description of optional variable with default variable.
 * @param {object} objectVar - Description.
 * @param {string} objectVar.key - Description of a key in the objectVar parameter.
 *
 * @yields {string} Yielded value description.
 *
 * @returns {string} Return value description.
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user_2 }])),
        ),
        (
            r"
/**
 * @def
 * @zzz
 * @abc
 */
function quux () {}
",
            r"
/**
 * @def
 * @zzz
 *
 * @abc
 */
function quux () {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [
                    { "tags": ["qrs"] },
                    { "tags": ["def", "-other", "xyz"] },
                    { "tags": ["abc"] },
                ],
            }])),
        ),
        (
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @tutorial Asd
 *
 * @license MIT
 *
 *
 */
",
            r"
/**
 * Summary. (use period)
 *
 * Description. (use period)
 *
 * @since      1.0.1
 * @access     private
 *
 * @class
 * @mixes    mixin
 *
 * @alias    realName
 * @memberof namespace
 *
 * @see  Function/class relied on
 * @global
 *
 * @fires   eventName
 * @fires   className#eventName
 * @tutorial Asd
 * @license MIT
 *
 *
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_user_2 }])),
        ),
        (
            r"
/**
 * Makes an A.
 * @constructor A
 *
 * @param a The a.
 */
function A (a) {}
",
            r"
/**
 * Makes an A.
 * @constructor A
 * @param a The a.
 */
function A (a) {}
",
            None,
        ),
        (
            r"
/**
 * @xyz
 * @def
 * @abc
 */
function quux () {}
",
            r"
/**
 * @abc
 * @def
 * @xyz
 */
function quux () {}
",
            Some(serde_json::json!([{ "alphabetizeExtras": true, "tagSequence": [] }])),
        ),
        (
            r"
/**
 * @example
 * enum Color { Red, Green, Blue }
 * faker.helpers.enumValue(Color) // 1 (Green)
 *
 * enum Direction { North = 'North', South = 'South'}
 * faker.helpers.enumValue(Direction) // 'South'
 *
 * enum HttpStatus { Ok = 200, Created = 201, BadRequest = 400, Unauthorized = 401 }
 * faker.helpers.enumValue(HttpStatus) // 200 (Ok)
 * @since 8.0.0
 */
",
            r"
/**
 * @example
 * enum Color { Red, Green, Blue }
 * faker.helpers.enumValue(Color) // 1 (Green)
 *
 * enum Direction { North = 'North', South = 'South'}
 * faker.helpers.enumValue(Direction) // 'South'
 *
 * enum HttpStatus { Ok = 200, Created = 201, BadRequest = 400, Unauthorized = 401 }
 * faker.helpers.enumValue(HttpStatus) // 200 (Ok)
 *
 * @since 8.0.0
 */
",
            Some(serde_json::json!([{ "tagSequence": tag_sequence_faker }])),
        ),
        (
            r"
/**
 * @param b
 * @param a
 * @returns {string}
 * @example abc
 *
 *
 * @example def
 */
function quux () {}
",
            r"
/**
 * @param b
 * @param a
 * @returns {string}
 * @example abc
 *
 * @example def
 */
function quux () {}
",
            Some(serde_json::json!([{ "linesBetween": 0, "tagExceptions": { "example": 1 } }])),
        ),
        (
            r"
        /** @returns {string}
         * @param b
         * @param a
         */
        function quux () {}
",
            r"
        /**
         * @param b
         * @param a
         * @returns {string}
         */
        function quux () {}
",
            None,
        ),
        (
            r"
        /** @example abc
         * @param b
         * @param a
         * @returns {string}
         */
        function quux () {}
",
            r"
        /**
         * @param b
         * @param a
         * @returns {string}
         * @example abc
         */
        function quux () {}
",
            None,
        ),
        (
            r"
        /** @returns {number} The sum
         *   of both numbers.
         * @param {number} a The a.
         */
        function quux (a) {}
",
            r"
        /**
         * @param {number} a The a.
         * @returns {number} The sum
         *   of both numbers.
         */
        function quux (a) {}
",
            None,
        ),
        (
            r"
        /**
         * @returns {string} The result
         * @param a The a
         *   more about a */
        function quux (a) {}
",
            r"
        /**
         * @param a The a
         *   more about a
         * @returns {string} The result
         */
        function quux (a) {}
",
            None,
        ),
        (
            r"
        /**
         * @returns {string} The result
         * @param a The a */
        function quux (a) {}
",
            r"
        /**
         * @param a The a
         * @returns {string} The result
         */
        function quux (a) {}
",
            None,
        ),
        (
            r"
        /** @returns {string} The result
         * @param a The a */
        function quux (a) {}
",
            r"
        /**
         * @param a The a
         * @returns {string} The result
         */
        function quux (a) {}
",
            None,
        ),
        (
            r"
/**
 * @returns {number}
 * @param {number} a
 * @param {number} b
 */
export function add(a, b) {
  return a + b;
}
",
            r"
/**
 * @param {number} a
 * @param {number} b
 * @returns {number}
 */
export function add(a, b) {
  return a + b;
}
",
            None,
        ),
        (
            r"
/**
 * @param {number} a
 * @param {number} b
 * @returns {number}
 */
export function add(a, b) {
  return a + b;
}
",
            r"
/**
 * @param {number} a
 * @param {number} b
 *
 * @returns {number}
 */
export function add(a, b) {
  return a + b;
}
",
            Some(serde_json::json!([
              {
                "linesBetween": 1,
                "tagSequence": [{ "tags": ["param"] }, { "tags": ["returns"] }],
              },
            ])),
        ),
        (
            r"
/**
 * @param {number} a
 * @param {number} b
 * @example add(1, 2)
 *
 *
 * @example add(3, 4)
 */
export function add(a, b) {
  return a + b;
}
",
            r"
/**
 * @param {number} a
 * @param {number} b
 * @example add(1, 2)
 *
 * @example add(3, 4)
 */
export function add(a, b) {
  return a + b;
}
",
            Some(serde_json::json!([
              { "linesBetween": 0, "tagExceptions": { "example": 1 } },
            ])),
        ),
        (
            r"
/**
 * @returns {number}
 * The sum.
 * @param {number} a
 * First operand.
 */
export function add(a) {
  return a;
}
",
            r"
/**
 * @param {number} a
 * First operand.
 * @returns {number}
 * The sum.
 */
export function add(a) {
  return a;
}
",
            None,
        ),
        (
            r"
/**
  @param a *bold* 日本語
  @returns {number}
 */
function quux(a) {}
",
            r"
/**
  @param a *bold* 日本語
  *
  @returns {number}
 */
function quux(a) {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [{ "tags": ["param"] }, { "tags": ["returns"] }],
            }])),
        ),
        (
            r"
/** @param a
 * @returns {number}
 */
function quux(a) {}
",
            r"
/** @param a
 *
 * @returns {number}
 */
function quux(a) {}
",
            Some(serde_json::json!([{
                "linesBetween": 1,
                "tagSequence": [{ "tags": ["param"] }, { "tags": ["returns"] }],
            }])),
        ),
        (
            r"
/**
 * @param a First paragraph.
 *
 * Second paragraph.
 *
 * @param b
 */
function quux(a, b) {}
",
            r"
/**
 * @param a First paragraph.
 *
 * Second paragraph.
 * @param b
 */
function quux(a, b) {}
",
            None,
        ),
        (
            r"
/**
 * @example
 * foo();
 *
 * bar();
 *
 *
 * @example
 * baz();
 */
function quux() {}
",
            r"
/**
 * @example
 * foo();
 *
 * bar();
 *
 * @example
 * baz();
 */
function quux() {}
",
            Some(serde_json::json!([{ "linesBetween": 0, "tagExceptions": { "example": 1 } }])),
        ),
    ];

    Tester::new(SortTags::NAME, SortTags::PLUGIN, pass, fail).expect_fix(fix).test_and_snapshot();
}
