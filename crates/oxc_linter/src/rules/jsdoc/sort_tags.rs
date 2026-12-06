use rustc_hash::FxHashMap;
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::ast::CommentContent;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::Span;

use crate::{
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

fn order_diagnostic(span: Span, tag_list: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Tags are not in the prescribed order: {tag_list}"))
        .with_label(span)
}

fn group_spacing_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Tag groups do not have the expected whitespace").with_label(span)
}

fn intra_group_spacing_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Intra-group tags have unexpected whitespace").with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct SortTags(Box<SortTagsConfig>);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct SortTagsConfig {
    /// Alphabetizes any tags not within `tagSequence` after the tags within
    /// `tagSequence` (or in place of the special `-other` pseudo-tag) are sorted.
    ///
    /// To alphabetize all tags, set `tagSequence` to an empty array and this option to `true`.
    alphabetize_extras: bool,
    /// The number of lines expected between tag groups.
    lines_between: i64,
    /// Whether to report and fix line breaks within the tags of a group.
    report_intra_tag_group_spacing: bool,
    /// Whether to report and fix line breaks between tag groups, as set by `linesBetween`.
    /// The very last tag is never checked.
    report_tag_group_spacing: bool,
    /// The maximum number of lines allowed after specific tags within a group.
    /// Keys are tag names and values are the maximum number of lines.
    tag_exceptions: FxHashMap<String, f64>,
    /// Groups of tag names in their preferred order. Tags not in the list are
    /// placed at the end, or where the `-other` pseudo-tag appears.
    tag_sequence: Vec<TagGroup>,
}

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct TagGroup {
    /// Tag names in this group, in their preferred order.
    tags: Vec<String>,
}

impl Default for SortTagsConfig {
    fn default() -> Self {
        Self {
            alphabetize_extras: false,
            lines_between: 1,
            report_intra_tag_group_spacing: true,
            report_tag_group_spacing: true,
            tag_exceptions: FxHashMap::default(),
            tag_sequence: vec![TagGroup {
                tags: DEFAULT_TAG_ORDER.iter().map(|tag| (*tag).to_string()).collect(),
            }],
        }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Sorts JSDoc tags by a specified sequence of tag names, and optionally
    /// enforces line breaks between tag groups.
    ///
    /// ### Why is this bad?
    ///
    /// A consistent tag order makes documentation blocks easier to scan and compare.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /**
    ///  * @returns {string}
    ///  * @param b
    ///  * @param a
    ///  */
    /// function quux () {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /**
    ///  * @param b
    ///  * @param a
    ///  * @returns {string}
    ///  */
    /// function quux () {}
    /// ```
    SortTags,
    jsdoc,
    style,
    fix,
    config = SortTagsConfig,
    version = "next",
    short_description = "Sort JSDoc tags by a specified sequence of tag names.",
);

impl Rule for SortTags {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        for comment in ctx.semantic().comments() {
            if !matches!(comment.content, CommentContent::Jsdoc | CommentContent::JsdocLegal) {
                continue;
            }
            let text = ctx.source_range(comment.span);
            // Same as `eslint-plugin-jsdoc`, which only checks blocks matching `/^\/\*\*\s/`.
            if !text.starts_with("/**") || !text[3..].chars().next().is_some_and(is_js_whitespace) {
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
            self.check_block(&Block::parse(text, comment.span.start), comment.span, ctx);
        }
    }
}

impl SortTags {
    fn check_block<'a>(&self, block: &Block<'a>, comment_span: Span, ctx: &LintContext<'a>) {
        if block.tags.is_empty() {
            return;
        }
        let config = &self.0;
        let tag_list: Vec<&str> = config
            .tag_sequence
            .iter()
            .flat_map(|group| group.tags.iter().map(String::as_str))
            .collect();
        let end_pos = tag_list.iter().position(|tag| *tag == "-other").unwrap_or(tag_list.len());

        let (sorted, first_changed) =
            sort_like_v8(block, &tag_list, end_pos, config.alphabetize_extras);

        if let Some(first_changed) = first_changed {
            let message = if tag_list.is_empty() {
                "(alphabetical)".to_string()
            } else {
                tag_list.join(", ")
            };
            let span = block.tag_span(first_changed);
            ctx.diagnostic_with_fix(order_diagnostic(span, &message), |fixer| {
                fixer.replace(comment_span, block.fix_order(&sorted, first_changed))
            });
            return;
        }

        let mut last_tags_of_group: Vec<usize> = vec![];
        let mut bad_last_tags_of_group: Vec<usize> = vec![];
        let mut idx = 0;
        for group in &config.tag_sequence {
            let has_other = group.tags.iter().any(|tag| tag == "-other");
            let mut last_tag = None;
            loop {
                let Some(current) = block.tags.get(idx) else {
                    idx += 1;
                    break;
                };
                let name = current.name;
                if !group.tags.iter().any(|tag| tag == name)
                    && (!has_other || tag_list.contains(&name))
                {
                    idx += 1;
                    break;
                }
                last_tag = Some(idx);
                idx += 1;
            }
            idx -= 1;

            if let Some(last_tag) = last_tag {
                last_tags_of_group.push(last_tag);
                let count = block.count_tag_empty_lines(last_tag);
                if i64::try_from(count).ok() != Some(config.lines_between)
                    && block.tags.get(idx).is_some()
                {
                    bad_last_tags_of_group.push(last_tag);
                }
            }
        }

        if config.report_tag_group_spacing && !bad_last_tags_of_group.is_empty() {
            for tag_idx in bad_last_tags_of_group {
                let span = block.tag_span(tag_idx);
                ctx.diagnostic_with_fix(group_spacing_diagnostic(span), |fixer| {
                    fixer.replace(
                        comment_span,
                        block.fix_group_spacing(tag_idx, config.lines_between),
                    )
                });
            }
            return;
        }

        if !config.report_intra_tag_group_spacing {
            return;
        }

        for tag_idx in 0..block.tags.len() {
            if tag_idx + 1 == block.tags.len() || last_tags_of_group.contains(&tag_idx) {
                continue;
            }
            let count = block.count_tag_empty_lines(tag_idx);
            if count == 0 {
                continue;
            }
            #[expect(clippy::cast_precision_loss)]
            let exceeds = match config.tag_exceptions.get(block.tags[tag_idx].name) {
                // A missing, `0` or `NaN` exception is falsy in eslint-plugin-jsdoc.
                Some(&max) if max != 0.0 && !max.is_nan() => max < count as f64,
                _ => true,
            };
            if exceeds {
                let span = block.tag_span(tag_idx);
                ctx.diagnostic_with_fix(intra_group_spacing_diagnostic(span), |fixer| {
                    fixer.replace(comment_span, block.fix_intra_group_spacing(&last_tags_of_group))
                });
            }
        }
    }
}

/// One source line of a JSDoc block, split like `comment-parser` splits it.
///
/// `content` holds everything between the delimiter's trailing whitespace and the closing `*/`
/// (`comment-parser`'s `tag`, `type`, `name` and `description` tokens together).
#[derive(Debug, Clone, Copy)]
struct Line<'a> {
    start: &'a str,
    delimiter: &'a str,
    post_delimiter: &'a str,
    content: &'a str,
    end: &'a str,
    carriage_return: &'a str,
    /// The tag name, when this line begins a tag.
    tag: Option<&'a str>,
    /// Source offset of the line's first byte.
    offset: u32,
}

impl Line<'_> {
    fn is_empty(&self) -> bool {
        self.content.is_empty()
    }

    fn write(&self, out: &mut String) {
        for part in [
            self.start,
            self.delimiter,
            self.post_delimiter,
            self.content,
            self.end,
            self.carriage_return,
        ] {
            out.push_str(part);
        }
    }
}

#[derive(Debug)]
struct Tag<'a> {
    name: &'a str,
    /// Index of the tag's first line in `Block::lines`.
    first_line: usize,
    /// Number of lines in the tag, including any closing `*/` line.
    line_count: usize,
}

#[derive(Debug)]
struct Block<'a> {
    lines: Vec<Line<'a>>,
    tags: Vec<Tag<'a>>,
}

impl<'a> Block<'a> {
    /// Parses a whole `/** ... */` comment.
    fn parse(text: &'a str, offset: u32) -> Self {
        let mut lines = vec![];
        let mut line_offset = offset;
        for (index, raw) in text.split('\n').enumerate() {
            let offset = line_offset;
            line_offset += u32::try_from(raw.len()).unwrap() + 1;

            let without_cr = raw.trim_end_matches('\r');
            let carriage_return = &raw[without_cr.len()..];
            let (start, mut rest) = split_space(without_cr);
            let mut delimiter = "";
            let mut post_delimiter = "";
            if index == 0 {
                delimiter = &rest[..3];
                (post_delimiter, rest) = split_space(&rest[3..]);
            }
            let is_closed = trim_end_js(rest).ends_with("*/");
            if delimiter.is_empty() && rest.starts_with('*') && !rest.starts_with("*/") {
                delimiter = &rest[..1];
                (post_delimiter, rest) = split_space(&rest[1..]);
            }
            let mut end = "";
            if is_closed {
                let trimmed = trim_end_js(rest);
                end = &rest[trimmed.len() - 2..];
                rest = &trimmed[..trimmed.len() - 2];
            }
            lines.push(Line {
                start,
                delimiter,
                post_delimiter,
                content: rest,
                end,
                carriage_return,
                tag: None,
                offset,
            });
        }

        // Split into tags like `comment-parser`: a tag starts at a line matching `/^@\S+/`
        // outside of a ``` fence.
        let mut tags: Vec<Tag<'a>> = vec![];
        let mut fenced = false;
        for (index, line) in lines.iter_mut().enumerate() {
            let content = line.content;
            let starts_tag = !fenced
                && content.starts_with('@')
                && content[1..].chars().next().is_some_and(|c| !is_js_whitespace(c));
            if starts_tag {
                let name = content[1..].split(is_js_whitespace).next().unwrap_or_default();
                line.tag = Some(name);
                tags.push(Tag { name, first_line: index, line_count: 1 });
            } else if let Some(tag) = tags.last_mut() {
                tag.line_count += 1;
            }
            if content.matches("```").count() % 2 == 1 {
                fenced = !fenced;
            }
        }

        Self { lines, tags }
    }

    fn tag_span(&self, tag_idx: usize) -> Span {
        let tag = &self.tags[tag_idx];
        let line = &self.lines[tag.first_line];
        let start = line.offset
            + u32::try_from(line.start.len() + line.delimiter.len() + line.post_delimiter.len())
                .unwrap();
        Span::sized(start, u32::try_from(tag.name.len()).unwrap() + 1)
    }

    fn tag_lines(&self, tag_idx: usize) -> &[Line<'a>] {
        let tag = &self.tags[tag_idx];
        &self.lines[tag.first_line..tag.first_line + tag.line_count]
    }

    /// Port of `countTagEmptyLines`: the number of trailing empty lines of a tag.
    fn count_tag_empty_lines(&self, tag_idx: usize) -> usize {
        self.tag_lines(tag_idx).iter().fold(0, |count, line| {
            if line.is_empty() { count + usize::from(line.end.is_empty()) } else { 0 }
        })
    }

    /// Port of the eslint-plugin-jsdoc sort fixer, built on `utils.removeTag`, `utils.addTag`
    /// and `utils.addLine`.
    fn fix_order(&self, sorted: &[usize], first_changed: usize) -> String {
        let mut source = self.lines.clone();
        let tag_count = self.tags.len();
        let first_line = self.tags[0].first_line;
        let unchanged_prior_lines: usize =
            self.tags[..first_changed].iter().map(|tag| tag.line_count - 1).sum();
        let initial_offset = first_line + first_changed + unchanged_prior_lines;

        // `utils.removeTag` for each moved tag. Lines keep their identity through `offset`.
        for tag_idx in first_changed..tag_count {
            let first = &self.lines[self.tags[tag_idx].first_line];
            let Some(source_index) = source.iter().position(|line| line.offset == first.offset)
            else {
                continue;
            };
            let splice_count = 1 + self
                .tag_lines(tag_idx)
                .iter()
                .skip(1)
                .take_while(|line| line.tag.is_none() && line.end.is_empty())
                .count();
            let line = &mut source[source_index];
            if (source_index == 0 && tag_count >= 2)
                || !line.end.is_empty()
                || line.delimiter == "/**"
            {
                line.post_delimiter = "";
                line.content = "";
                line.tag = None;
            } else {
                source.drain(source_index..source_index + splice_count);
            }
        }

        // `utils.addTag` and `utils.addLine` for each tag in its sorted position.
        let mut extra_lines = 0;
        for (idx, &tag_idx) in sorted[first_changed..].iter().enumerate() {
            let lines = self.tag_lines(tag_idx);
            // `Array.prototype.splice` appends when the index is past the end.
            let at = (extra_lines + initial_offset + idx).min(source.len());
            source.insert(at, Line { end: "", ..lines[0] });
            for line in &lines[1..] {
                if line.end.is_empty() {
                    let at = (extra_lines + initial_offset + idx + 1).min(source.len());
                    source.insert(at, *line);
                    extra_lines += 1;
                }
            }
        }

        stringify(&source)
    }

    /// Port of the eslint-plugin-jsdoc fixer for spacing between tag groups.
    fn fix_group_spacing(&self, tag_idx: usize, lines_between: i64) -> String {
        let mut source = self.lines.clone();
        let name = self.tags[tag_idx].name;
        // eslint-plugin-jsdoc finds the first line with this tag name, not this specific tag.
        if let Some(current) = source.iter().position(|line| line.tag == Some(name)) {
            let mut new_idx = current;
            let mut existing_empty_lines: i64 = 0;
            loop {
                new_idx += 1;
                let Some(next) = source.get(new_idx) else {
                    break;
                };
                if let Some(next_tag) = next.tag {
                    if next_tag == name {
                        existing_empty_lines = 0;
                        continue;
                    }
                    let line_diff = lines_between - existing_empty_lines;
                    if line_diff > 0 {
                        let empty_line = Line {
                            start: source[new_idx - 1].start,
                            delimiter: "*",
                            post_delimiter: "",
                            content: "",
                            end: "",
                            carriage_return: "",
                            tag: None,
                            offset: u32::MAX,
                        };
                        let count = usize::try_from(line_diff).unwrap();
                        source.splice(new_idx..new_idx, std::iter::repeat_n(empty_line, count));
                    } else {
                        let count = usize::try_from(-line_diff).unwrap();
                        source.drain(new_idx - count..new_idx);
                    }
                    break;
                }
                if next.is_empty() {
                    existing_empty_lines += 1;
                } else {
                    existing_empty_lines = 0;
                }
            }
        }
        stringify(&source)
    }

    /// Port of the eslint-plugin-jsdoc fixer for spacing within tag groups.
    fn fix_intra_group_spacing(&self, last_tags_of_group: &[usize]) -> String {
        let mut source = self.lines.clone();
        let mut current_tag: Option<&str> = None;
        // eslint-plugin-jsdoc removes lines while iterating `source.entries()`, so the line
        // after each removed line is skipped. Keep that behavior to produce the same output.
        let mut idx = 0;
        while idx < source.len() {
            let line = source[idx];
            if line.tag.is_some() {
                current_tag = line.tag;
            }
            if let Some(tag) = current_tag
                && line.tag.is_none()
                && line.is_empty()
                && line.end.is_empty()
            {
                let mut ignore = true;
                if last_tags_of_group.iter().any(|&last| self.tags[last].name == tag) {
                    if source[idx + 1..].iter().any(|next| next.tag == Some(tag)) {
                        ignore = false;
                    }
                } else {
                    for next in &source[idx + 1..] {
                        if !next.end.is_empty() {
                            break;
                        }
                        if next.tag.is_some() {
                            ignore = false;
                            break;
                        }
                    }
                }
                if !ignore {
                    source.remove(idx);
                }
            }
            idx += 1;
        }
        stringify(&source)
    }
}

/// Sorts tag indices the way V8's `Array.prototype.sort` does for arrays shorter than 64
/// elements (run detection followed by binary insertion), and returns the index of the first
/// changed tag as recorded by the eslint-plugin-jsdoc comparator.
///
/// eslint-plugin-jsdoc picks the reported tag through side effects of its comparator, so the
/// comparison order has to match V8's to report the same tag.
fn sort_like_v8(
    block: &Block,
    tag_list: &[&str],
    end_pos: usize,
    alphabetize_extras: bool,
) -> (Vec<usize>, Option<usize>) {
    let mut arr: Vec<usize> = (0..block.tags.len()).collect();
    let mut first_changed: Option<usize> = None;
    let position = |name: &str| tag_list.iter().position(|tag| *tag == name);

    let mut compare = |new: usize, old: usize| -> i8 {
        let tag_new = block.tags[new].name;
        let tag_old = block.tags[old].name;
        if tag_new == tag_old {
            return 0;
        }
        let new_pos = position(tag_new);
        let preferred_new = new_pos.unwrap_or(end_pos);
        let preferred_old = position(tag_old).unwrap_or(end_pos);
        let less = if preferred_new == preferred_old {
            if !alphabetize_extras || new_pos.is_some() {
                return 0;
            }
            tag_new < tag_old
        } else {
            preferred_new < preferred_old
        };
        if less {
            if first_changed.is_none_or(|first| old < first) {
                first_changed = Some(old);
            }
            -1
        } else {
            1
        }
    };

    let high = arr.len();
    if high < 2 {
        return (arr, None);
    }

    // `CountAndMakeRun`
    let mut run_length = 2;
    let descending = compare(arr[1], arr[0]) < 0;
    let mut previous = arr[1];
    for &current in &arr[2..] {
        let order = compare(current, previous);
        if (descending && order >= 0) || (!descending && order < 0) {
            break;
        }
        previous = current;
        run_length += 1;
    }
    if descending {
        arr[..run_length].reverse();
    }

    // `BinaryInsertionSort`
    for start in run_length..high {
        let pivot = arr[start];
        let mut left = 0;
        let mut right = start;
        while left < right {
            let mid = left + ((right - left) >> 1);
            if compare(pivot, arr[mid]) < 0 {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        arr.copy_within(left..start, left + 1);
        arr[left] = pivot;
    }

    (arr, first_changed)
}

fn stringify(lines: &[Line]) -> String {
    let mut out = String::new();
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        line.write(&mut out);
    }
    out
}

/// Whitespace as matched by `\s` in JavaScript regular expressions.
fn is_js_whitespace(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

fn split_space(s: &str) -> (&str, &str) {
    let rest = s.trim_start_matches(is_js_whitespace);
    (&s[..s.len() - rest.len()], rest)
}

fn trim_end_js(s: &str) -> &str {
    s.trim_end_matches(is_js_whitespace)
}

/// `defaultTagOrder` from `eslint-plugin-jsdoc` v65.
const DEFAULT_TAG_ORDER: &[&str] = &[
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
    // TypeScript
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
    // TypeScript
    "satisfies",
    // Access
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

#[test]
fn test() {
    use crate::tester::Tester;
    let pass = vec![
        ("
        /**
         * @param b
         * @param a
         * @returns {string}
         */
        function quux () {}
      ", None),
        ("
        /**
         * @abc
         * @def
         * @xyz
         */
        function quux () {}
      ", Some(serde_json::json!([{"alphabetizeExtras":true}]))),
        ("
        /**
         * @def
         * @xyz
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"alphabetizeExtras":false}]))),
        ("
        /**
         * @def
         * @xyz
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["def","xyz","abc"]}]}]))),
        ("
        /** @def */
        function quux () {}
      ", None),
        ("
        /**
         * @def
         * @xyz
         *
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":1,"tagSequence":[{"tags":["qrs"]},{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
        /**
         * @def
         * @xyz A multiline
         * description
         *
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":1,"tagSequence":[{"tags":["qrs"]},{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
        /**
         * Constructor.
         *
         * @public
         *
         * @param {string} [message] - Error message.
         */
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["public","protected","private","override"]},{"tags":["override","async"]},{"tags":["see","link","global"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]},{"tags":["fires","-other","listens"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["internal"]},{"tags":["template","param"]},{"tags":["returns"]},{"tags":["throws"]},{"tags":["see"]},{"tags":["example"]},{"tags":["since"]},{"tags":["deprecated"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["internal"]},{"tags":["template","param"]},{"tags":["returns"]},{"tags":["throws"]},{"tags":["see"]},{"tags":["example"]},{"tags":["since"]},{"tags":["deprecated"]}]}]))),
        ("
        /**
         * @def
         * @xyz
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":2,"reportTagGroupSpacing":false,"tagSequence":[{"tags":["qrs"]},{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"reportIntraTagGroupSpacing":false,"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
        /**
         * @param b
         * @param a
         * @returns {string}
         * @example abc
         *
         * @example def
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":0,"tagExceptions":{"example":1}}]))),
        // Not in the eslint-plugin-jsdoc tests: `@` lines inside a fence are not tags.
        (
            "
        /**
         * @returns {string}
         * @example
         * ```js
         * @param a
         * ```
         */
        function quux (a) {}
      ",
            None,
        ),
        // Not in the eslint-plugin-jsdoc tests: only `/**` followed by whitespace is checked.
        (
            "
        /***
         * @returns {string}
         * @param a
         */
        function quux (a) {}
      ",
            None,
        ),
    ];

    let fail = vec![
        ("
        /**
         * @returns {string}
         * @param b
         * @param a
         */
        function quux () {}
      ", None),
        ("
        /**
         * Some description
         * @returns {string}
         * @param b
         * @param a
         */
        function quux () {}
      ", None),
        ("
        /**
         * @returns {string}
         * @param b A long
         *   description
         * @param a
         */
        function quux () {}
      ", None),
        ("
        /**
         * Some description
         * @returns {string}
         * @param b A long
         *   description
         * @param a
         */
        function quux () {}
      ", None),
        ("
        /**
         * @param b A long
         *   description
         * @returns {string}
         * @param a
         */
        function quux () {}
      ", None),
        ("
        /**
         * @typedef Foo<T>
         * @template {Object} T
         * @prop {T} bar
         */
      ", None),
        ("
        /**
         * @def
         * @xyz
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"alphabetizeExtras":true}]))),
        ("
        /**
         * @xyz
         * @def
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["def","xyz","abc"]}]}]))),
        ("
        /**
         * @xyz
         * @def
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
        /**
         * @returns {string}
         * @ignore
         * @param b A long
         *   description
         * @param a
         * @module
         */
        function quux () {}
      ", None),
        ("
        /**
         * @xyz
         * @abc
         * @abc
         * @def
         * @xyz
         */
        function quux () {}
      ", Some(serde_json::json!([{"alphabetizeExtras":true}]))),
        ("
        /**
         * @param b A long
         *   description
         * @module
         */
        function quux () {}
      ", None),
        ("
        /**
         * @def
         * @xyz
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":2,"tagSequence":[{"tags":["qrs"]},{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
        /**
         * @def
         * @xyz
         *
         *
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":1,"tagSequence":[{"tags":["qrs"]},{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
        /**
         * @def
         * @xyz A multiline
         * description
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":2,"tagSequence":[{"tags":["qrs"]},{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
        /**
         * @def
         * @xyz
         * @xyz
         *
         *
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":1,"tagSequence":[{"tags":["qrs"]},{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","-other","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
        /**
         * @def
         * @zzz
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":1,"tagSequence":[{"tags":["qrs"]},{"tags":["def","-other","xyz"]},{"tags":["abc"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","-other","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
        /**
         * @xyz
         * @def
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"alphabetizeExtras":true,"tagSequence":[]}]))),
        ("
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["internal"]},{"tags":["template","param"]},{"tags":["returns"]},{"tags":["throws"]},{"tags":["see"]},{"tags":["example"]},{"tags":["since"]},{"tags":["deprecated"]}]}]))),
        ("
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
      ", Some(serde_json::json!([{"linesBetween":0,"tagExceptions":{"example":1}}]))),
        // Not in the eslint-plugin-jsdoc tests: CRLF line endings are preserved by the fixer.
        ("/**\r\n * @returns {string}\r\n * @param a\r\n */\r\nfunction quux (a) {}\r\n", None),
    ];

    let fix = vec![
        ("
        /**
         * @returns {string}
         * @param b
         * @param a
         */
        function quux () {}
      ", "
        /**
         * @param b
         * @param a
         * @returns {string}
         */
        function quux () {}
      ", None),
        ("
        /**
         * Some description
         * @returns {string}
         * @param b
         * @param a
         */
        function quux () {}
      ", "
        /**
         * Some description
         * @param b
         * @param a
         * @returns {string}
         */
        function quux () {}
      ", None),
        ("
        /**
         * @returns {string}
         * @param b A long
         *   description
         * @param a
         */
        function quux () {}
      ", "
        /**
         * @param b A long
         *   description
         * @param a
         * @returns {string}
         */
        function quux () {}
      ", None),
        ("
        /**
         * Some description
         * @returns {string}
         * @param b A long
         *   description
         * @param a
         */
        function quux () {}
      ", "
        /**
         * Some description
         * @param b A long
         *   description
         * @param a
         * @returns {string}
         */
        function quux () {}
      ", None),
        ("
        /**
         * @param b A long
         *   description
         * @returns {string}
         * @param a
         */
        function quux () {}
      ", "
        /**
         * @param b A long
         *   description
         * @param a
         * @returns {string}
         */
        function quux () {}
      ", None),
        ("
        /**
         * @typedef Foo<T>
         * @template {Object} T
         * @prop {T} bar
         */
      ", "
        /**
         * @template {Object} T
         * @typedef Foo<T>
         * @prop {T} bar
         */
      ", None),
        ("
        /**
         * @def
         * @xyz
         * @abc
         */
        function quux () {}
      ", "
        /**
         * @abc
         * @def
         * @xyz
         */
        function quux () {}
      ", Some(serde_json::json!([{"alphabetizeExtras":true}]))),
        ("
        /**
         * @xyz
         * @def
         * @abc
         */
        function quux () {}
      ", "
        /**
         * @def
         * @xyz
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["def","xyz","abc"]}]}]))),
        ("
        /**
         * @xyz
         * @def
         * @abc
         */
        function quux () {}
      ", "
        /**
         * @def
         * @xyz
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
        /**
         * @returns {string}
         * @ignore
         * @param b A long
         *   description
         * @param a
         * @module
         */
        function quux () {}
      ", "
        /**
         * @module
         * @param b A long
         *   description
         * @param a
         * @returns {string}
         * @ignore
         */
        function quux () {}
      ", None),
        ("
        /**
         * @xyz
         * @abc
         * @abc
         * @def
         * @xyz
         */
        function quux () {}
      ", "
        /**
         * @abc
         * @abc
         * @def
         * @xyz
         * @xyz
         */
        function quux () {}
      ", Some(serde_json::json!([{"alphabetizeExtras":true}]))),
        ("
        /**
         * @param b A long
         *   description
         * @module
         */
        function quux () {}
      ", "
        /**
         * @module
         * @param b A long
         *   description
         */
        function quux () {}
      ", None),
        ("
        /**
         * @def
         * @xyz
         * @abc
         */
        function quux () {}
      ", "
        /**
         * @def
         * @xyz
         *
         *
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":2,"tagSequence":[{"tags":["qrs"]},{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
        /**
         * @def
         * @xyz
         *
         *
         * @abc
         */
        function quux () {}
      ", "
        /**
         * @def
         * @xyz
         *
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":1,"tagSequence":[{"tags":["qrs"]},{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
        /**
         * @def
         * @xyz A multiline
         * description
         * @abc
         */
        function quux () {}
      ", "
        /**
         * @def
         * @xyz A multiline
         * description
         *
         *
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":2,"tagSequence":[{"tags":["qrs"]},{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
        /**
         * @def
         * @xyz
         * @xyz
         *
         *
         * @abc
         */
        function quux () {}
      ", "
        /**
         * @def
         * @xyz
         * @xyz
         *
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":1,"tagSequence":[{"tags":["qrs"]},{"tags":["def","xyz"]},{"tags":["abc"]}]}]))),
        ("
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
      ", "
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", "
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", "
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", "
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", "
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", "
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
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
      ", "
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","-other","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
        /**
         * @def
         * @zzz
         * @abc
         */
        function quux () {}
      ", "
        /**
         * @def
         * @zzz
         *
         * @abc
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":1,"tagSequence":[{"tags":["qrs"]},{"tags":["def","-other","xyz"]},{"tags":["abc"]}]}]))),
        ("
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
      ", "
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["since","access"]},{"tags":["class","augments","mixes"]},{"tags":["alias","memberof"]},{"tags":["see","link","global"]},{"tags":["fires","-other","listens"]},{"tags":["param"]},{"tags":["yields"]},{"tags":["returns"]}]}]))),
        ("
        /**
         * @xyz
         * @def
         * @abc
         */
        function quux () {}
      ", "
        /**
         * @abc
         * @def
         * @xyz
         */
        function quux () {}
      ", Some(serde_json::json!([{"alphabetizeExtras":true,"tagSequence":[]}]))),
        ("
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
      ", "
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
      ", Some(serde_json::json!([{"tagSequence":[{"tags":["internal"]},{"tags":["template","param"]},{"tags":["returns"]},{"tags":["throws"]},{"tags":["see"]},{"tags":["example"]},{"tags":["since"]},{"tags":["deprecated"]}]}]))),
        ("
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
      ", "
        /**
         * @param b
         * @param a
         * @returns {string}
         * @example abc
         *
         * @example def
         */
        function quux () {}
      ", Some(serde_json::json!([{"linesBetween":0,"tagExceptions":{"example":1}}]))),
        // Not in the eslint-plugin-jsdoc tests: CRLF line endings are preserved by the fixer.
        (
            "/**\r\n * @returns {string}\r\n * @param a\r\n */\r\nfunction quux (a) {}\r\n",
            "/**\r\n * @param a\r\n * @returns {string}\r\n */\r\nfunction quux (a) {}\r\n",
            None,
        ),
    ];

    Tester::new(SortTags::NAME, SortTags::PLUGIN, pass, fail).expect_fix(fix).test_and_snapshot();
}
