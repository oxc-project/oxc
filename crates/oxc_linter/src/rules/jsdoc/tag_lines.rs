use rustc_hash::FxHashMap;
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

fn tag_lines_diagnostic(message: String, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message).with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct TagLines(Box<TagLinesConfig>);

/// Whether lines are required, forbidden or allowed between tags, followed by the options.
#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(default)]
struct TagLinesConfig(LinesMode, TagLinesOptions);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum LinesMode {
    /// Require `count` empty lines after each tag.
    Always,
    /// Don't enforce lines between tags. Useful with `tags`, `startLines`,
    /// `startLinesWithNoTags`, `endLines` or `maxBlockLines`, or with the line options
    /// of `jsdoc/sort-tags`.
    Any,
    /// Forbid empty lines between tags.
    #[default]
    Never,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct TagLinesOptions {
    /// Set to `false` with `"always"` to not require lines after the last tag.
    apply_to_end_tag: bool,
    /// The number of lines to require with `"always"`.
    count: i64,
    /// The number of empty lines to require after the last tag. Set to `null` to not
    /// enforce it.
    end_lines: Option<i64>,
    /// The maximum number of consecutive empty lines in the block description. Set to
    /// `null` to not enforce it. If set, it must be greater than or equal to `startLines`.
    max_block_lines: Option<i64>,
    /// The number of empty lines to require between the block description and the first
    /// tag. Set to `null` to not enforce it. Blocks whose description is only whitespace
    /// are skipped.
    start_lines: Option<i64>,
    /// The number of empty lines to require after the block description when the block
    /// has no tags.
    start_lines_with_no_tags: Option<i64>,
    /// Override the behavior for tags, keyed by tag name without `@`.
    tags: FxHashMap<String, TagOverride>,
}

impl Default for TagLinesOptions {
    fn default() -> Self {
        Self {
            apply_to_end_tag: true,
            count: 1,
            end_lines: Some(0),
            max_block_lines: None,
            start_lines: Some(0),
            start_lines_with_no_tags: None,
            tags: FxHashMap::default(),
        }
    }
}

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct TagOverride {
    /// Overrides `count` for this tag with `"always"`.
    count: Option<i64>,
    /// Overrides the first option for this tag.
    lines: Option<LinesMode>,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforces lines (or no lines) between tags, after the last tag, and between the
    /// block description and the first tag of a JSDoc block.
    ///
    /// The first option is `"never"` (default), `"always"` or `"any"`. The second option
    /// can set `count`, `applyToEndTag`, `endLines`, `startLines`, `startLinesWithNoTags`,
    /// `maxBlockLines` and per-tag overrides in `tags`.
    ///
    /// ### Why is this bad?
    ///
    /// Consistent spacing makes documentation comments easier to read.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /**
    ///  * Some description
    ///  * @param {string} a
    ///  *
    ///  * @param {number} b
    ///  */
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /**
    ///  * Some description
    ///  * @param {string} a
    ///  * @param {number} b
    ///  */
    /// ```
    TagLines,
    jsdoc,
    style,
    fix,
    config = TagLinesConfig,
    version = "next",
    short_description = "Enforce lines (or no lines) before, after, or between JSDoc tags.",
);

impl Rule for TagLines {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        serde_json::from_value::<TupleRuleConfig<Self>>(value).map(TupleRuleConfig::into_inner)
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
            let block = Block::parse(text, comment.span.start);
            self.check_block(&block, comment.span, ctx);
        }
    }
}

/// A line of a JSDoc block, split like `comment-parser` does.
struct Line<'a> {
    /// The offset of the start of the line.
    start: u32,
    /// The line without its line terminator.
    text: &'a str,
    /// The text after `/**` or the `*` delimiter, without `*/`.
    content: &'a str,
    /// Whether the line closes the block with `*/`.
    is_end: bool,
    /// The tag name without `@`, if the line starts a tag.
    tag: Option<&'a str>,
}

impl Line<'_> {
    fn is_blank(&self) -> bool {
        self.content.trim_matches(js_whitespace).is_empty()
    }

    fn content_is_blank_or_tag(&self) -> bool {
        self.tag.is_some() || self.is_blank()
    }

    fn leading_whitespace(&self) -> &str {
        let trimmed = self.text.trim_start_matches(js_whitespace);
        &self.text[..self.text.len() - trimmed.len()]
    }

    fn span(&self) -> Span {
        let leading = u32::try_from(self.leading_whitespace().len()).unwrap();
        let len = u32::try_from(self.text.trim_end_matches(js_whitespace).len()).unwrap();
        Span::new(self.start + leading.min(len), self.start + len)
    }
}

struct Block<'a> {
    lines: Vec<Line<'a>>,
    /// The index of the first line of each tag. A tag runs until the next tag starts, and
    /// the last tag runs until the end of the block.
    tag_starts: Vec<usize>,
    line_ending: &'static str,
    /// The offset just past the block.
    end: u32,
}

impl<'a> Block<'a> {
    fn parse(text: &'a str, start: u32) -> Self {
        let mut lines = Vec::new();
        let mut tag_starts = Vec::new();
        let mut fenced = false;
        let mut offset = start;
        let line_count = text.split('\n').count();
        for (index, raw) in text.split('\n').enumerate() {
            let line_start = offset;
            offset += u32::try_from(raw.len()).unwrap() + 1;
            let line = raw.strip_suffix('\r').unwrap_or(raw);
            let mut rest = line.trim_start_matches(js_whitespace);
            if index == 0 {
                rest = rest[3..].trim_start_matches(js_whitespace);
            } else if rest.starts_with('*') && !rest.starts_with("*/") {
                rest = rest[1..].trim_start_matches(js_whitespace);
            }
            let is_end = index + 1 == line_count;
            if is_end {
                let trimmed = rest.trim_end_matches(js_whitespace);
                rest = &trimmed[..trimmed.len() - 2];
            }
            let tag = (!fenced && rest.starts_with('@'))
                .then(|| rest[1..].split(js_whitespace).next().unwrap_or_default())
                .filter(|name| !name.is_empty());
            if tag.is_some() {
                tag_starts.push(index);
            }
            if rest.matches("```").count() % 2 == 1 {
                fenced = !fenced;
            }
            lines.push(Line { start: line_start, text: line, content: rest, is_end, tag });
        }
        let line_ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
        Self { lines, tag_starts, line_ending, end: offset - 1 }
    }

    /// The range of line indexes of the tag at `tag_index`.
    fn tag_range(&self, tag_index: usize) -> std::ops::Range<usize> {
        let start = self.tag_starts[tag_index];
        let end = self.tag_starts.get(tag_index + 1).copied().unwrap_or(self.lines.len());
        start..end
    }

    /// The offset of the start of the line at `index`, or the end of the block.
    fn line_start(&self, index: usize) -> u32 {
        self.lines.get(index).map_or(self.end, |line| line.start)
    }

    /// The span that covers the lines `from..=to`, including their line terminators.
    fn lines_span(&self, from: usize, to: usize) -> Span {
        Span::new(self.line_start(from), self.line_start(to + 1))
    }

    /// `count` empty lines with the given leading whitespace.
    fn blank_lines(&self, leading_whitespace: &str, count: i64) -> String {
        let line = format!("{leading_whitespace}*{}", self.line_ending);
        line.repeat(usize::try_from(count).unwrap_or(0))
    }
}

impl TagLines {
    fn tag_override(&self, tag: Option<&str>) -> Option<&TagOverride> {
        tag.and_then(|tag| self.0.1.tags.get(tag))
    }

    fn tag_lines(&self, tag: Option<&str>) -> Option<LinesMode> {
        self.tag_override(tag).and_then(|tag| tag.lines)
    }

    fn check_block(&self, block: &Block, comment_span: Span, ctx: &LintContext) {
        let TagLinesConfig(mode, options) = &*self.0;

        self.check_lines_after_tags(block, *mode, options, ctx);
        self.check_lines_between_tags(block, *mode, options, ctx);

        if Self::check_max_block_lines(block, options, comment_span, ctx) {
            return;
        }
        Self::check_start_lines(block, options, ctx);
    }

    /// Reports empty lines after a tag with `"never"`, and checks `endLines` on the last tag.
    fn check_lines_after_tags(
        &self,
        block: &Block,
        mode: LinesMode,
        options: &TagLinesOptions,
        ctx: &LintContext,
    ) {
        let tag_count = block.tag_starts.len();
        for tag_index in 0..tag_count {
            let range = block.tag_range(tag_index);
            let tag_start = range.start;
            let mut last_tag: Option<&str> = None;
            let mut last_empty = None;
            let mut report_index = None;
            let mut empty_count = 0;
            for (idx, line) in block.lines[range.clone()].iter().enumerate() {
                let empty = idx > 0 && line.is_blank();
                // Text after a line break in a tag description.
                if idx > 0 && !empty {
                    report_index = None;
                }
                if matches!(self.tag_lines(last_tag), Some(LinesMode::Always | LinesMode::Any)) {
                    continue;
                }
                if empty
                    && !line.is_end
                    && (mode == LinesMode::Never
                        || self.tag_lines(last_tag) == Some(LinesMode::Never))
                {
                    report_index = Some(idx);
                    continue;
                }
                if !line.is_end {
                    if empty {
                        empty_count += 1;
                    } else {
                        empty_count = 0;
                    }
                    last_empty = empty.then_some(idx);
                }
                last_tag = if idx == 0 { line.tag } else { None };
            }

            if let (Some(end_lines), Some(last_empty)) = (options.end_lines, last_empty)
                && tag_index + 1 == tag_count
            {
                let line_diff = end_lines - empty_count;
                let message = format!("Expected {end_lines} trailing lines");
                let last_empty = tag_start + last_empty;
                if line_diff < 0 {
                    let first = usize::try_from(i64::try_from(last_empty).unwrap() + line_diff + 1)
                        .unwrap();
                    let span = block.lines[first].span();
                    ctx.diagnostic_with_fix(tag_lines_diagnostic(message, span), |fixer| {
                        fixer.delete_range(block.lines_span(first, last_empty))
                    });
                } else if line_diff > 0 {
                    let line = &block.lines[last_empty];
                    ctx.diagnostic_with_fix(tag_lines_diagnostic(message, line.span()), |fixer| {
                        fixer.insert_text_before_range(
                            Span::empty(line.start),
                            block.blank_lines(line.leading_whitespace(), line_diff),
                        )
                    });
                }
                return;
            }

            if let Some(report_index) = report_index {
                // Remove the run of empty lines that ends at `report_index`.
                let tag_lines = &block.lines[range];
                let first = (1..=report_index)
                    .rev()
                    .take_while(|&idx| tag_lines[idx].is_blank())
                    .last()
                    .unwrap_or(report_index);
                let span = block.lines[tag_start + 1].span();
                ctx.diagnostic_with_fix(
                    tag_lines_diagnostic("Expected no lines between tags".to_string(), span),
                    |fixer| {
                        fixer.delete_range(
                            block.lines_span(tag_start + first, tag_start + report_index),
                        )
                    },
                );
                return;
            }
        }
    }

    /// Checks the number of empty lines after each tag with `"always"` or a tag override.
    fn check_lines_between_tags(
        &self,
        block: &Block,
        mode: LinesMode,
        options: &TagLinesOptions,
        ctx: &LintContext,
    ) {
        let tag_count = block.tag_starts.len();
        let checked =
            if options.apply_to_end_tag { tag_count } else { tag_count.saturating_sub(1) };
        for tag_index in 0..checked {
            let range = block.tag_range(tag_index);
            let tag_start = range.start;
            let tag_lines = &block.lines[range];
            let mut empty_lines = Vec::new();
            let mut tag_source_idx = 0;
            for (idx, line) in tag_lines.iter().enumerate() {
                let empty = idx > 0 && line.is_blank();
                if !empty {
                    empty_lines.clear();
                    tag_source_idx = idx;
                }
                if empty && !line.is_end {
                    empty_lines.push(idx);
                }
            }

            let tag_override = self.tag_override(tag_lines[0].tag);
            let tag_lines_mode = tag_override.and_then(|tag| tag.lines);
            let found = i64::try_from(empty_lines.len()).unwrap();
            let default_always = mode == LinesMode::Always
                && !matches!(tag_lines_mode, Some(LinesMode::Never | LinesMode::Any))
                && found < options.count;
            let mut fix_count = options.count;
            let mut override_always = false;
            if !default_always {
                fix_count = tag_override.and_then(|tag| tag.count).unwrap_or(options.count);
                override_always = tag_lines_mode == Some(LinesMode::Always) && found < fix_count;
            }
            if !default_always && !override_always {
                continue;
            }

            let report_line = tag_start + empty_lines.last().copied().unwrap_or(tag_source_idx);
            let insert_before =
                tag_start + empty_lines.last().copied().unwrap_or(tag_source_idx + 1);
            let message = format!(
                "Expected {fix_count} line{} between tags but found {found}",
                if fix_count == 1 { "" } else { "s" }
            );
            let diagnostic = tag_lines_diagnostic(message, block.lines[report_line].span());
            // Lines can't be added after a line that closes the block.
            if let Some(line) = block.lines.get(insert_before)
                && insert_before > tag_start
            {
                ctx.diagnostic_with_fix(diagnostic, |fixer| {
                    fixer.insert_text_before_range(
                        Span::empty(line.start),
                        block.blank_lines(line.leading_whitespace(), fix_count - found),
                    )
                });
            } else {
                ctx.diagnostic(diagnostic);
            }
            return;
        }
    }

    /// The index of the first line after the first one that starts a tag or ends the block.
    fn description_end(block: &Block) -> Option<usize> {
        block.lines.iter().skip(1).position(|line| line.tag.is_some() || line.is_end).map(|i| i + 1)
    }

    /// The lines of the block description, as `(line index, is blank)`. A description on
    /// the first line or on the `*/` line is included.
    fn description_lines(block: &Block) -> Vec<(usize, bool)> {
        if block.lines[0].tag.is_some() {
            return Vec::new();
        }
        let end = Self::description_end(block);
        let mut lines: Vec<(usize, bool)> = (0..end.unwrap_or(block.lines.len()))
            .map(|index| (index, block.lines[index].is_blank()))
            .collect();
        if let Some(end) = end
            && block.lines[end].tag.is_none()
            && !block.lines[end].is_blank()
        {
            lines.push((end, false));
        }
        lines
    }

    fn check_max_block_lines(
        block: &Block,
        options: &TagLinesOptions,
        comment_span: Span,
        ctx: &LintContext,
    ) -> bool {
        let Some(max_block_lines) = options.max_block_lines else {
            return false;
        };
        if options.start_lines.is_some_and(|start_lines| max_block_lines < start_lines) {
            ctx.diagnostic(tag_lines_diagnostic(
                "If set to a number, `maxBlockLines` must be greater than or equal to `startLines`."
                    .to_string(),
                comment_span,
            ));
            return true;
        }

        // Find the first run of more than `maxBlockLines` empty lines. In the joined
        // description, a run of `n` empty lines between two lines is `n + 1` line breaks,
        // and a run at the end is `n` line breaks.
        let lines = Self::description_lines(block);
        let mut index = 1;
        while index < lines.len() {
            if !lines[index].1 {
                index += 1;
                continue;
            }
            let run_start = index;
            while index < lines.len() && lines[index].1 {
                index += 1;
            }
            let empty = i64::try_from(index - run_start).unwrap();
            let breaks = if index < lines.len() { empty + 1 } else { empty };
            if breaks < max_block_lines + 2 {
                continue;
            }
            let anchor = lines[run_start - 1].0;
            let remove =
                usize::try_from(breaks - 1 - max_block_lines).unwrap().min(index - run_start);
            let first = lines[run_start].0;
            let message = format!(
                "Expected a maximum of {max_block_lines} line{} within block description",
                if max_block_lines == 1 { "" } else { "s" }
            );
            ctx.diagnostic_with_fix(
                tag_lines_diagnostic(message, block.lines[anchor].span()),
                |fixer| fixer.delete_range(block.lines_span(first, first + remove - 1)),
            );
            return true;
        }
        false
    }

    fn check_start_lines(block: &Block, options: &TagLinesOptions, ctx: &LintContext) {
        let no_tags = block.tag_starts.is_empty();
        let starting_lines =
            if no_tags { options.start_lines_with_no_tags } else { options.start_lines };
        let Some(starting_lines) = starting_lines else {
            return;
        };

        let lines = Self::description_lines(block);
        let Some(last_content) = lines.iter().rposition(|(_, blank)| !blank) else {
            return;
        };
        let trailing_lines = i64::try_from(lines.len() - 1 - last_content).unwrap();
        let trailing_diff = trailing_lines - starting_lines;
        let description_end = Self::description_end(block);
        let last_description_line = description_end.map_or(0, |end| end - 1);

        if trailing_diff > 0 {
            let report_line =
                usize::try_from(i64::try_from(last_description_line).unwrap() - trailing_diff)
                    .unwrap();
            let message = format!(
                "Expected only {starting_lines} line{} after block description",
                if starting_lines == 1 { "" } else { "s" }
            );
            let remove = usize::try_from(trailing_diff).unwrap();
            ctx.diagnostic_with_fix(
                tag_lines_diagnostic(message, block.lines[report_line].span()),
                |fixer| {
                    fixer.delete_range(
                        block.lines_span(last_description_line + 1 - remove, last_description_line),
                    )
                },
            );
        } else if trailing_diff < 0 {
            let message = format!("Expected {starting_lines} lines after block description");
            let diagnostic =
                tag_lines_diagnostic(message, block.lines[last_description_line].span());
            // Like `eslint-plugin-jsdoc`, only fix a description that has lines between `/**`
            // and the first tag or `*/`, and doesn't continue on the `*/` line.
            match description_end
                .filter(|&end| end > 1 && block.lines[end].content_is_blank_or_tag())
            {
                Some(end) => ctx.diagnostic_with_fix(diagnostic, |fixer| {
                    let leading_whitespace = block.lines[1].leading_whitespace();
                    fixer.insert_text_before_range(
                        Span::empty(block.lines[end].start),
                        block.blank_lines(leading_whitespace, -trailing_diff),
                    )
                }),
                None => ctx.diagnostic(diagnostic),
            }
        }
    }
}

fn js_whitespace(ch: char) -> bool {
    is_white_space(ch) || is_line_terminator(ch)
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            None,
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["never"])),
            None,
        ),
        (
            r"
      /**
       * @param {string} a
       *
       * @param {string} a
       */
      ",
            Some(serde_json::json!(["always",{"applyToEndTag":false}])),
            None,
        ),
        (
            r"
      /**
       * @param {string} a
       */
      ",
            Some(serde_json::json!(["never",{"applyToEndTag":false}])),
            None,
        ),
        (
            r"
      /** @param {number} b */
      ",
            Some(serde_json::json!(["never",{"applyToEndTag":false}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       *
       */
      ",
            Some(serde_json::json!(["always",{"endLines":null}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       *
       * @param {number} b
       *
       *
       */
      ",
            Some(serde_json::json!(["always",{"count":2,"endLines":null}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["never",{"tags":{"param":{"lines":"any"}}}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always",{"tags":{"param":{"lines":"any"}}}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always",{"tags":{"param":{"lines":"never"}}}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {number} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["never",{"tags":{"param":{"lines":"any"}}}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {number} a
       *
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["never",{"tags":{"param":{"lines":"any"}}}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {number} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["never",{"tags":{"param":{"lines":"never"}}}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       *
       * @param {number} b
       *
       *
       */
      ",
            Some(
                serde_json::json!(["never",{"count":5,"tags":{"param":{"count":2,"lines":"always"}}}]),
            ),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["never",{"tags":{"anotherTag":{"lines":"always"}}}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * This is still part of `@param`.
       * @returns {SomeType} An extended
       * description.
       */
      ",
            Some(serde_json::json!(["never"])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       */
      ",
            Some(serde_json::json!(["never"])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * This is still part of `@param`.
       *
       * @returns {SomeType} An extended
       * description.
       *
       */
      ",
            Some(serde_json::json!(["always",{"endLines":null}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       *
       */
      ",
            Some(serde_json::json!(["always",{"endLines":null}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {string} b
       *
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       */
      ",
            Some(serde_json::json!(["any",{"endLines":0}])),
            None,
        ),
        (
            r"
        /**
         * Some description
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"startLines":1}])),
            None,
        ),
        (
            r"
        /**
         * Some description
         * @param {string} a
         *
         */
      ",
            Some(serde_json::json!(["any",{"endLines":1}])),
            None,
        ),
        (
            r"
        /**
         * Some description
         *
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["never",{"startLines":null}])),
            None,
        ),
        (
            r"
        /**
         * Some description
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["never",{"startLines":null}])),
            None,
        ),
        (
            r"
      /**
       * @param {string} input
       */
      function processSass (input) {
      }
      ",
            Some(serde_json::json!(["never",{"startLines":1}])),
            None,
        ),
        (
            r"
      /**
       *
       * @param {string} input
       */
      function processSass (input) {
      }
      ",
            Some(serde_json::json!(["never",{"startLines":1}])),
            None,
        ),
        (
            r"
      /**
       * Toggles the deselect all icon button action
       */
      function updateIconButton () {
      }
      ",
            Some(serde_json::json!(["never",{"startLines":1}])),
            None,
        ),
        (
            r"
      /** A class. */
      class _Foo {
        /** @param arg Argument. */
        conststructor(arg: string) {
          console.log(arg);
        }
      }
      ",
            Some(serde_json::json!(["any",{"startLines":1}])),
            None,
        ),
        (
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         *
         * Def
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"maxBlockLines":2}])),
            None,
        ),
        (
            r"
        export interface SubOptionTypeMap {
          /**
           * Checkboxes have two states - true (checked) and false (unchecked)
           *
           */
          checkbox: boolean
        }
      ",
            Some(serde_json::json!(["any",{"endLines":0,"startLines":0}])),
            None,
        ),
        // A tag-like line inside a fenced code block isn't a tag.
        ("/**\n * ```js\n * @example\n *\n * ```\n * @param {string} a\n */", None, None),
        // Decorative `/***` blocks aren't JSDoc blocks.
        ("/***\n * @param {string} a\n *\n * @param {number} b\n */", None, None),
        (
            "/**\n * @private\n * @param {string} a\n *\n * @param {number} b\n */",
            None,
            Some(serde_json::json!({ "settings": { "jsdoc": { "ignorePrivate": true } } })),
        ),
        (
            "/**\n * @internal\n * @param {string} a\n *\n * @param {number} b\n */",
            None,
            Some(serde_json::json!({ "settings": { "jsdoc": { "ignoreInternal": true } } })),
        ),
    ];

    let fail = vec![
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always"])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always",{"count":2}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always",{"count":2}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always",{"applyToEndTag":false}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       *
       */
      ",
            Some(serde_json::json!(["never"])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       *
       */
      ",
            None,
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       * @param {number} c
       */
      ",
            Some(serde_json::json!(["always"])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["never",{"tags":{"param":{"lines":"always"}}}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       *
       */
      ",
            Some(serde_json::json!(["always",{"tags":{"param":{"lines":"never"}}}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["never",{"count":2,"tags":{"param":{"lines":"always"}}}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       */
      ",
            Some(
                serde_json::json!(["never",{"count":5,"tags":{"param":{"count":2,"lines":"always"}}}]),
            ),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always",{"tags":{"anotherTag":{"lines":"never"}}}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} A broken up
       *
       * tag description.
       * @param {number} b
       *
       */
      ",
            Some(serde_json::json!(["always",{"endLines":null}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {number} b
       *
       * @returns {string} A broken up
       *
       * tag description.
       */
      ",
            Some(serde_json::json!(["always"])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {string} b
       *
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       *
       */
      ",
            Some(serde_json::json!(["any",{"endLines":0}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {string} b
       *
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       *
       *
       *
       */
      ",
            Some(serde_json::json!(["any",{"endLines":1}])),
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {string} b
       *
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       *
       */
      ",
            Some(serde_json::json!(["any",{"endLines":2}])),
            None,
        ),
        (
            r"
        /**
         * Some description
         *
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"startLines":1}])),
            None,
        ),
        (
            r"
        /**
         * Some description
         *
         *
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"startLines":2}])),
            None,
        ),
        (
            r"
        /**
         * Some description
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"startLines":0}])),
            None,
        ),
        (
            r"
        /**
         * Some description
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"startLines":2}])),
            None,
        ),
        (
            r"
        /**
         * Some description
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"startLines":1}])),
            None,
        ),
        (
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         *
         *
         * Def
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"maxBlockLines":2}])),
            None,
        ),
        (
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         *
         *
         * Def
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"maxBlockLines":1}])),
            None,
        ),
        (
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         *
         *
         * Def
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"maxBlockLines":0}])),
            None,
        ),
        (
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         *
         * Def
         *
         *
         *
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"maxBlockLines":2,"startLines":5}])),
            None,
        ),
        (
            r"
        /**
         * My Test Function, with some example code.
         *
         * ```js
         *   new Foo();
         * ```
         *
         *
         * @param {string} bar
         */
        function myTestFunction(bar) {

        }
      ",
            Some(serde_json::json!(["any",{"startLines":1}])),
            None,
        ),
        (
            r"
        /**
         *
         * Second Test Case
         * @param {number} baz
         *
         */
      ",
            Some(serde_json::json!(["any",{"startLines":1}])),
            None,
        ),
        (
            r"
        /**
         * Some text
         */
        function quux () {
        }
      ",
            Some(serde_json::json!(["any",{"startLinesWithNoTags":1}])),
            None,
        ),
        (
            r"
        export interface SubOptionTypeMap {
          /**
           * Checkboxes have two states - true (checked) and false (unchecked)
           *
           */
          checkbox: boolean
        }
      ",
            Some(serde_json::json!(["any",{"startLinesWithNoTags":0}])),
            None,
        ),
        ("/**\n * @param {string} a\n *\n *\n * @param {number} b\n */", None, None),
        ("/**\r\n * @param {string} a\r\n *\r\n * @param {number} b\r\n */", None, None),
        // No fix when lines would have to be added after `*/`.
        ("/** @param {number} b */", Some(serde_json::json!(["always"])), None),
        (
            "/**\n * Some text */",
            Some(serde_json::json!(["any", { "startLinesWithNoTags": 1 }])),
            None,
        ),
    ];

    let fix = vec![
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always"])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       *
       *
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always",{"count":2}])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       *
       *
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always",{"count":2}])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always",{"applyToEndTag":false}])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       *
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       *
       */
      ",
            Some(serde_json::json!(["never"])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       *
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       *
       */
      ",
            None,
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       * @param {number} c
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       *
       * @param {number} c
       */
      ",
            Some(serde_json::json!(["always"])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["never",{"tags":{"param":{"lines":"always"}}}])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       *
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always",{"tags":{"param":{"lines":"never"}}}])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       *
       *
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["never",{"count":2,"tags":{"param":{"lines":"always"}}}])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       *
       *
       * @param {number} b
       */
      ",
            Some(
                serde_json::json!(["never",{"count":5,"tags":{"param":{"count":2,"lines":"always"}}}]),
            ),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {number} b
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       *
       * @param {number} b
       */
      ",
            Some(serde_json::json!(["always",{"tags":{"anotherTag":{"lines":"never"}}}])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} A broken up
       *
       * tag description.
       * @param {number} b
       *
       */
      ",
            r"
      /**
       * Some description
       * @param {string} A broken up
       *
       * tag description.
       *
       * @param {number} b
       *
       */
      ",
            Some(serde_json::json!(["always",{"endLines":null}])),
        ),
        (
            r"
      /**
       * Some description
       * @param {number} b
       *
       * @returns {string} A broken up
       *
       * tag description.
       */
      ",
            r"
      /**
       * Some description
       * @param {number} b
       *
       * @returns {string} A broken up
       *
       * tag description.
       *
       */
      ",
            Some(serde_json::json!(["always"])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {string} b
       *
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       *
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       * @param {string} b
       *
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       */
      ",
            Some(serde_json::json!(["any",{"endLines":0}])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {string} b
       *
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       *
       *
       *
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       * @param {string} b
       *
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       *
       */
      ",
            Some(serde_json::json!(["any",{"endLines":1}])),
        ),
        (
            r"
      /**
       * Some description
       * @param {string} a
       * @param {string} b
       *
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       *
       */
      ",
            r"
      /**
       * Some description
       * @param {string} a
       * @param {string} b
       *
       * @returns {SomeType} An extended
       * description.
       *
       * This is still part of `@returns`.
       *
       *
       */
      ",
            Some(serde_json::json!(["any",{"endLines":2}])),
        ),
        (
            r"
        /**
         * Some description
         *
         *
         * @param {string} a
         */
      ",
            r"
        /**
         * Some description
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"startLines":1}])),
        ),
        (
            r"
        /**
         * Some description
         *
         *
         *
         * @param {string} a
         */
      ",
            r"
        /**
         * Some description
         *
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"startLines":2}])),
        ),
        (
            r"
        /**
         * Some description
         *
         * @param {string} a
         */
      ",
            r"
        /**
         * Some description
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"startLines":0}])),
        ),
        (
            r"
        /**
         * Some description
         *
         * @param {string} a
         */
      ",
            r"
        /**
         * Some description
         *
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"startLines":2}])),
        ),
        (
            r"
        /**
         * Some description
         * @param {string} a
         */
      ",
            r"
        /**
         * Some description
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"startLines":1}])),
        ),
        (
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         *
         *
         * Def
         *
         * @param {string} a
         */
      ",
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         *
         * Def
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"maxBlockLines":2}])),
        ),
        (
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         *
         *
         * Def
         *
         * @param {string} a
         */
      ",
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         * Def
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"maxBlockLines":1}])),
        ),
        (
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         *
         *
         * Def
         *
         * @param {string} a
         */
      ",
            r"
        /**
         * Some description
         *
         * Abc
         *
         *
         *
         * Def
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"maxBlockLines":0}])),
        ),
        (
            r"
        /**
         * My Test Function, with some example code.
         *
         * ```js
         *   new Foo();
         * ```
         *
         *
         * @param {string} bar
         */
        function myTestFunction(bar) {

        }
      ",
            r"
        /**
         * My Test Function, with some example code.
         *
         * ```js
         *   new Foo();
         * ```
         *
         * @param {string} bar
         */
        function myTestFunction(bar) {

        }
      ",
            Some(serde_json::json!(["any",{"startLines":1}])),
        ),
        (
            r"
        /**
         *
         * Second Test Case
         * @param {number} baz
         *
         */
      ",
            r"
        /**
         *
         * Second Test Case
         *
         * @param {number} baz
         */
      ",
            Some(serde_json::json!(["any",{"startLines":1}])),
        ),
        (
            r"
        /**
         * Some text
         */
        function quux () {
        }
      ",
            r"
        /**
         * Some text
         *
         */
        function quux () {
        }
      ",
            Some(serde_json::json!(["any",{"startLinesWithNoTags":1}])),
        ),
        (
            r"
        export interface SubOptionTypeMap {
          /**
           * Checkboxes have two states - true (checked) and false (unchecked)
           *
           */
          checkbox: boolean
        }
      ",
            r"
        export interface SubOptionTypeMap {
          /**
           * Checkboxes have two states - true (checked) and false (unchecked)
           */
          checkbox: boolean
        }
      ",
            Some(serde_json::json!(["any",{"startLinesWithNoTags":0}])),
        ),
        // Reported, but must be left unchanged by the fixer.
        (
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         *
         * Def
         *
         *
         *
         *
         * @param {string} a
         */
      ",
            r"
        /**
         *
         * Some description
         *
         * Abc
         *
         *
         * Def
         *
         *
         *
         *
         * @param {string} a
         */
      ",
            Some(serde_json::json!(["any",{"maxBlockLines":2,"startLines":5}])),
        ),
        (
            "/**\n * @param {string} a\n *\n *\n * @param {number} b\n */",
            "/**\n * @param {string} a\n * @param {number} b\n */",
            None,
        ),
        (
            "/**\r\n * @param {string} a\r\n *\r\n * @param {number} b\r\n */",
            "/**\r\n * @param {string} a\r\n * @param {number} b\r\n */",
            None,
        ),
        (
            "/**\r\n * @param {string} a\r\n * @param {number} b\r\n */",
            "/**\r\n * @param {string} a\r\n *\r\n * @param {number} b\r\n */",
            Some(serde_json::json!(["always", { "applyToEndTag": false }])),
        ),
    ];

    Tester::new(TagLines::NAME, TagLines::PLUGIN, pass, fail).expect_fix(fix).test_and_snapshot();
}
