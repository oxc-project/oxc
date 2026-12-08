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
            self.report_block(text, comment.span, ctx);
        }
    }
}

/// The tokens of a line, split like `comment-parser` does. The tag, type, name and
/// description of a tag line are kept together in `body`.
#[derive(Debug, Clone, Default)]
struct Tokens {
    start: String,
    delimiter: String,
    post_delimiter: String,
    /// The tag with `@`, if the line starts a tag.
    tag: Option<String>,
    body: String,
    end: String,
    line_end: String,
}

impl Tokens {
    /// The `description` token: the text after the tag on a tag line, or the body.
    fn description(&self) -> &str {
        match &self.tag {
            Some(tag) => self.body[tag.len()..].trim_start_matches(js_whitespace),
            None => &self.body,
        }
    }

    fn is_empty(&self) -> bool {
        self.tag.is_none() && self.description().is_empty()
    }

    fn has_end(&self) -> bool {
        !self.end.is_empty()
    }

    fn stringify(&self) -> String {
        format!(
            "{}{}{}{}{}{}",
            self.start, self.delimiter, self.post_delimiter, self.body, self.end, self.line_end
        )
    }
}

/// A line of the block and its number. `None` stands for a number that became `NaN`.
#[derive(Debug, Clone)]
struct SourceLine {
    number: Option<i64>,
    tokens: Tokens,
}

/// A JSDoc block, modeled like the `comment-parser` block that `eslint-plugin-jsdoc`
/// edits in place. Lines are shared between the block and its tags by id.
struct Block {
    lines: Vec<SourceLine>,
    /// The ids of the lines of the block, in order.
    source: Vec<usize>,
    /// The ids of the lines of each tag.
    tags: Vec<Vec<usize>>,
    /// The indentation of new lines.
    indent: String,
}

/// A diagnostic for a block, with the line it is reported on relative to the first line
/// of the block, and the text of the block after the change that fixes it.
struct Report {
    line: Option<i64>,
    message: String,
    fix: Option<BlockFix>,
}

struct BlockFix {
    text: String,
    /// Whether the change keeps every non-empty line of the description.
    keeps_text: bool,
}

/// `\n{min,}`: the offset and length of the first run of at least `min` line breaks.
fn find_line_break_run(text: &str, min: usize) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut index = 0;
    loop {
        let run = bytes[index..].iter().take_while(|&&byte| byte == b'\n').count();
        if run >= min {
            return Some((index, run));
        }
        index += run;
        if index >= bytes.len() {
            return None;
        }
        index += text[index..].chars().next().map_or(1, char::len_utf8);
    }
}

fn split_space(text: &str) -> (&str, &str) {
    let rest = text.trim_start_matches(js_whitespace);
    (&text[..text.len() - rest.len()], rest)
}

/// Whether `body` starts a tag: `^@[^\s/]+(?=\s|$)`.
fn tag_of(body: &str) -> Option<String> {
    let name = body.strip_prefix('@')?;
    let end = name.find(|ch: char| js_whitespace(ch) || ch == '/').unwrap_or(name.len());
    if end == 0 || name[end..].starts_with('/') {
        return None;
    }
    Some(format!("@{}", &name[..end]))
}

impl Block {
    fn parse(text: &str, indent: String) -> Self {
        let raw_lines: Vec<&str> = text.split('\n').collect();
        let mut lines = Vec::with_capacity(raw_lines.len());
        for (index, raw) in raw_lines.iter().enumerate() {
            let mut tokens = Tokens::default();
            let without_cr = raw.trim_end_matches('\r');
            tokens.line_end = raw[without_cr.len()..].to_string();
            let (start, mut rest) = split_space(without_cr);
            tokens.start = start.to_string();
            if index == 0 {
                tokens.delimiter = rest[..3].to_string();
                let (post, after) = split_space(&rest[3..]);
                tokens.post_delimiter = post.to_string();
                rest = after;
            }
            let is_closed = index + 1 == raw_lines.len();
            if tokens.delimiter.is_empty() && rest.starts_with('*') && !rest.starts_with("*/") {
                tokens.delimiter = "*".to_string();
                let (post, after) = split_space(&rest[1..]);
                tokens.post_delimiter = post.to_string();
                rest = after;
            }
            if is_closed {
                let trimmed = rest.trim_end_matches(js_whitespace);
                tokens.end = rest[trimmed.len() - 2..].to_string();
                rest = &trimmed[..trimmed.len() - 2];
            }
            tokens.body = rest.to_string();
            lines.push(SourceLine { number: Some(i64::try_from(index).unwrap()), tokens });
        }

        let mut tags: Vec<Vec<usize>> = Vec::new();
        let mut fenced = false;
        for (id, line) in lines.iter_mut().enumerate() {
            let tag = if fenced { None } else { tag_of(&line.tokens.body) };
            if tag.is_some() {
                tags.push(vec![id]);
            } else if let Some(tag) = tags.last_mut() {
                tag.push(id);
            }
            line.tokens.tag = tag;
            if line.tokens.body.split("```").count() % 2 == 0 {
                fenced = !fenced;
            }
        }

        Self { source: (0..lines.len()).collect(), lines, tags, indent }
    }

    fn tokens(&self, id: usize) -> &Tokens {
        &self.lines[id].tokens
    }

    fn number(&self, id: usize) -> Option<i64> {
        self.lines[id].number
    }

    fn stringify(&self) -> String {
        self.source.iter().map(|&id| self.tokens(id).stringify()).collect::<Vec<_>>().join("\n")
    }

    fn add_line(&mut self, number: Option<i64>, tokens: Tokens) -> usize {
        self.lines.push(SourceLine { number, tokens });
        self.lines.len() - 1
    }

    /// Numbers the lines from `last_index` on, like `utils.removeTag` and `utils.addLines`.
    fn renumber(&mut self, first_number: Option<i64>, last_index: Option<usize>) {
        let from = last_index.unwrap_or(0);
        for (index, id) in self.source.clone().into_iter().enumerate().skip(from) {
            self.lines[id].number = match (first_number, last_index) {
                (Some(first), Some(_)) => Some(first + i64::try_from(index).unwrap()),
                _ => None,
            };
        }
    }

    /// `utils.removeTag(tagIndex, { tagSourceOffset })`.
    fn remove_tag(&mut self, tag_index: usize, offset: i64) {
        let first_number = self.number(self.source[0]);
        let mut last_index = None;
        let tag_source = self.tags[tag_index].clone();
        for (tag_idx, &id) in tag_source.iter().enumerate() {
            let number = self.number(id);
            let Some(source_index) = self
                .source
                .iter()
                .position(|&source_id| number.is_some() && self.number(source_id) == number)
            else {
                continue;
            };
            let splice_count = 1 + tag_source[tag_idx + 1..]
                .iter()
                .take_while(|&&id| {
                    let tokens = self.tokens(id);
                    tokens.tag.is_none() && !tokens.has_end()
                })
                .count();
            let splice_count = i64::try_from(splice_count).unwrap();
            let splice_idx = i64::try_from(source_index).unwrap() + offset;
            let Some(&target) = usize::try_from(splice_idx).ok().and_then(|i| self.source.get(i))
            else {
                return;
            };
            let target_tokens = self.tokens(target);
            if splice_idx == 0 && self.tags.len() >= 2
                || target_tokens.has_end()
                || target_tokens.delimiter == "/**"
            {
                let tokens = &mut self.lines[target].tokens;
                tokens.post_delimiter.clear();
                tokens.tag = None;
                tokens.body.clear();
            } else {
                let delete_count = splice_count - offset
                    + if splice_idx == 0 { i64::try_from(self.source.len()).unwrap() } else { 0 };
                let delete_count = usize::try_from(delete_count).unwrap_or(0);
                let splice_idx = usize::try_from(splice_idx).unwrap();
                let end = (splice_idx + delete_count).min(self.source.len());
                self.source.drain(splice_idx..end);
                let tag_source = &mut self.tags[tag_index];
                let start = (tag_idx + usize::try_from(offset).unwrap_or(0)).min(tag_source.len());
                let end = (start + delete_count).min(tag_source.len());
                tag_source.drain(start..end);
            }
            last_index = Some(source_index);
            break;
        }
        self.renumber(first_number, last_index);
    }

    /// `utils.addLines(tagIndex, tagSourceOffset, numLines)`.
    fn add_lines(&mut self, tag_index: usize, offset: usize, count: i64) {
        let first_number = self.number(self.source[0]);
        let mut last_index = None;
        for id in self.tags[tag_index].clone() {
            let number = self.number(id);
            let Some(source_index) = self.source.iter().position(|&source_id| {
                number.is_some()
                    && self.number(source_id) == number
                    && !self.tokens(source_id).has_end()
            }) else {
                continue;
            };
            let tokens = Tokens {
                start: format!("{} ", self.indent),
                delimiter: "*".to_string(),
                ..Tokens::default()
            };
            let new_ids: Vec<usize> =
                std::iter::repeat_with(|| self.add_line(number, tokens.clone()))
                    .take(usize::try_from(count).unwrap_or(0))
                    .collect();
            let at = (source_index + offset).min(self.source.len());
            self.source.splice(at..at, new_ids);
            last_index = Some(source_index);
            break;
        }
        self.renumber(first_number, last_index);
    }

    /// `utils.getDescription()`: the joined description and the index of its last line.
    fn description(&self) -> (String, i64) {
        let mut descriptions: Vec<&str> = Vec::new();
        let mut last_description_line = 0;
        let mut tags_begun = false;
        for (index, &id) in self.source.iter().enumerate() {
            let tokens = self.tokens(id);
            if tokens.tag.is_some() {
                tags_begun = true;
            }
            let description = tokens.description();
            if index > 0 && (tokens.tag.is_some() || tokens.has_end()) {
                last_description_line = i64::try_from(index).unwrap() - 1;
                if !tags_begun && !description.is_empty() {
                    descriptions.push(description);
                }
                break;
            }
            if !tags_begun && (index > 0 || !description.is_empty()) {
                descriptions.push(if !description.is_empty() {
                    description
                } else if descriptions.is_empty() {
                    "\n"
                } else {
                    ""
                });
            }
        }
        (descriptions.join("\n"), last_description_line)
    }

    /// `utils.setBlockDescription(setter)`. `setter` gets the description lines and their
    /// `postDelimiter`s, and returns the new ones. Returns whether every non-empty line
    /// is kept.
    fn set_description(
        &mut self,
        setter: impl FnOnce(&[String], &[String]) -> Vec<(String, String)>,
    ) -> bool {
        let mut desc_lines = Vec::new();
        let mut post_delims = Vec::new();
        let mut start_idx = None;
        let mut end_idx = None;
        let mut info = None;
        for (index, &id) in self.source.iter().enumerate() {
            let tokens = self.tokens(id);
            if tokens.delimiter == "/**" {
                continue;
            }
            if start_idx.is_none() {
                start_idx = Some(index);
                info = Some((tokens.start.clone(), tokens.delimiter.clone()));
            }
            if tokens.tag.is_some() || tokens.has_end() {
                end_idx = Some(index);
                break;
            }
            post_delims.push(tokens.post_delimiter.clone());
            desc_lines.push(tokens.description().to_string());
        }
        let (Some(start_idx), Some((start, delimiter))) = (start_idx, info) else {
            return true;
        };
        if desc_lines.is_empty() {
            return true;
        }
        let new_lines = setter(&desc_lines, &post_delims);
        let mut remaining = new_lines.iter().map(|(description, _)| description.as_str());
        let keeps_text = desc_lines
            .iter()
            .filter(|line| !line.is_empty())
            .all(|line| remaining.any(|description| description == line));
        let new_ids: Vec<usize> = new_lines
            .into_iter()
            .map(|(description, post_delimiter)| {
                let tokens = Tokens {
                    start: start.clone(),
                    delimiter: delimiter.clone(),
                    post_delimiter,
                    body: description,
                    ..Tokens::default()
                };
                self.add_line(Some(0), tokens)
            })
            .collect();
        let end = end_idx.map_or(start_idx, |end| end.max(start_idx));
        self.source.splice(start_idx..end, new_ids);
        keeps_text
    }
}

fn plural(count: i64) -> &'static str {
    if count == 1 { "" } else { "s" }
}

impl TagLines {
    fn tag_override(&self, tag: Option<&str>) -> Option<&TagOverride> {
        tag.and_then(|tag| self.0.1.tags.get(tag.strip_prefix('@').unwrap_or(tag)))
    }

    fn tag_lines(&self, tag: Option<&str>) -> Option<LinesMode> {
        self.tag_override(tag).and_then(|tag| tag.lines)
    }

    /// Runs the checks like `eslint-plugin-jsdoc`, where the fixer of each report changes
    /// the block before the next check runs.
    fn check_block(&self, block: &mut Block) -> Vec<Report> {
        let mut reports = Vec::new();
        self.check_lines_after_tags(block, &mut reports);
        self.check_lines_between_tags(block, &mut reports);
        if !self.check_max_block_lines(block, &mut reports) {
            self.check_start_lines(block, &mut reports);
        }
        reports
    }

    fn report(block: &Block, reports: &mut Vec<Report>, line: Option<i64>, message: String) {
        let fix = Some(BlockFix { text: block.stringify(), keeps_text: true });
        reports.push(Report { line, message, fix });
    }

    /// Reports empty lines after a tag with `"never"`, and checks `endLines` on the last tag.
    fn check_lines_after_tags(&self, block: &mut Block, reports: &mut Vec<Report>) {
        let TagLinesConfig(mode, options) = &*self.0;
        for tag_index in 0..block.tags.len() {
            let mut last_tag: Option<String> = None;
            let mut last_empty = None;
            let mut report_index = None;
            let mut empty_lines_count = 0;
            for (idx, &id) in block.tags[tag_index].iter().enumerate() {
                let tokens = block.tokens(id);
                if !tokens.description().is_empty() {
                    report_index = None;
                }
                let last_tag_lines = self.tag_lines(last_tag.as_deref());
                if matches!(last_tag_lines, Some(LinesMode::Always | LinesMode::Any)) {
                    continue;
                }
                let empty = tokens.is_empty();
                if empty
                    && !tokens.has_end()
                    && (*mode == LinesMode::Never || last_tag_lines == Some(LinesMode::Never))
                {
                    report_index = Some(idx);
                    continue;
                }
                if !tokens.has_end() {
                    if empty {
                        empty_lines_count += 1;
                    } else {
                        empty_lines_count = 0;
                    }
                    last_empty = empty.then_some(idx);
                }
                last_tag.clone_from(&tokens.tag);
            }

            if let (Some(end_lines), Some(last_empty)) = (options.end_lines, last_empty)
                && tag_index == block.tags.len() - 1
            {
                let line_diff = end_lines - empty_lines_count;
                let number = block.number(block.tags[tag_index][last_empty]);
                let last_empty = i64::try_from(last_empty).unwrap();
                if line_diff < 0 {
                    let line = number.map(|number| number + line_diff + 1);
                    block.remove_tag(tag_index, last_empty + line_diff + 1);
                    Self::report(
                        block,
                        reports,
                        line,
                        format!("Expected {end_lines} trailing lines"),
                    );
                } else if line_diff > 0 {
                    block.add_lines(
                        tag_index,
                        usize::try_from(last_empty).unwrap(),
                        end_lines - empty_lines_count,
                    );
                    Self::report(
                        block,
                        reports,
                        number,
                        format!("Expected {end_lines} trailing lines"),
                    );
                }
                return;
            }

            if let Some(report_index) = report_index {
                let line = block.number(block.tags[tag_index][0]).map(|number| number + 1);
                block.remove_tag(tag_index, i64::try_from(report_index).unwrap());
                Self::report(block, reports, line, "Expected no lines between tags".to_string());
                return;
            }
        }
    }

    /// Reports tags followed by fewer than `count` empty lines with `"always"`.
    fn check_lines_between_tags(&self, block: &mut Block, reports: &mut Vec<Report>) {
        let TagLinesConfig(mode, options) = &*self.0;
        let tag_count = if options.apply_to_end_tag {
            block.tags.len()
        } else {
            block.tags.len().saturating_sub(1)
        };
        for tag_index in 0..tag_count {
            let mut lines: Vec<(usize, Option<i64>)> = Vec::new();
            let mut current_tag: Option<&str> = None;
            let mut tag_source_idx = 0;
            for (idx, &id) in block.tags[tag_index].iter().enumerate() {
                let tokens = block.tokens(id);
                if !tokens.description().is_empty() {
                    lines.clear();
                    tag_source_idx = idx;
                }
                if tokens.tag.is_some() {
                    current_tag = tokens.tag.as_deref();
                }
                if tokens.is_empty() && !tokens.has_end() {
                    lines.push((idx, block.number(id)));
                }
            }

            let current = self.tag_override(current_tag);
            let current_lines = current.and_then(|tag| tag.lines);
            let found = i64::try_from(lines.len()).unwrap();
            let default_always = *mode == LinesMode::Always
                && !matches!(current_lines, Some(LinesMode::Never | LinesMode::Any))
                && found < options.count;
            let mut fix_count = options.count;
            let mut override_always = false;
            if !default_always {
                fix_count = current.and_then(|tag| tag.count).unwrap_or(options.count);
                override_always = current_lines == Some(LinesMode::Always) && found < fix_count;
            }
            if default_always || override_always {
                let line = lines
                    .last()
                    .and_then(|&(_, number)| number)
                    .filter(|&number| number != 0)
                    .or_else(|| block.number(block.tags[tag_index][tag_source_idx]));
                let offset = lines.last().map_or(tag_source_idx + 1, |&(idx, _)| idx);
                block.add_lines(tag_index, offset, fix_count - found);
                let message = format!(
                    "Expected {fix_count} line{} between tags but found {found}",
                    plural(fix_count)
                );
                Self::report(block, reports, line, message);
                return;
            }
        }
    }

    fn check_max_block_lines(&self, block: &mut Block, reports: &mut Vec<Report>) -> bool {
        let options = &self.0.1;
        let Some(max_block_lines) = options.max_block_lines else {
            return false;
        };
        if options.start_lines.is_some_and(|start_lines| max_block_lines < start_lines) {
            reports.push(Report {
                line: None,
                message: "If set to a number, `maxBlockLines` must be greater than or equal to `startLines`.".to_string(),
                fix: None,
            });
            return true;
        }

        let (description, _) = block.description();
        let min = usize::try_from(max_block_lines + 2).unwrap_or(0);
        let Some((index, excess_block_lines)) = find_line_break_run(&description, min) else {
            return false;
        };
        let excess_index_line = description[..index].matches('\n').count();
        let keep_from = usize::try_from(
            i64::try_from(excess_index_line + excess_block_lines).unwrap() - 1 - max_block_lines,
        )
        .unwrap_or(0);
        let keeps_text = block.set_description(|desc_lines, post_delims| {
            let new_lines = desc_lines.iter().zip(post_delims).enumerate();
            new_lines
                .filter(|&(index, _)| index < excess_index_line || index >= keep_from)
                .map(|(_, (description, post))| (description.clone(), post.clone()))
                .collect()
        });
        let message = format!(
            "Expected a maximum of {max_block_lines} line{} within block description",
            plural(max_block_lines)
        );
        let text = block.stringify();
        reports.push(Report {
            line: Some(i64::try_from(excess_index_line).unwrap()),
            message,
            fix: Some(BlockFix { text, keeps_text }),
        });
        true
    }

    fn check_start_lines(&self, block: &mut Block, reports: &mut Vec<Report>) {
        let options = &self.0.1;
        if options.start_lines.is_none() && options.start_lines_with_no_tags.is_none() {
            return;
        }
        let no_tags = block.tags.is_empty();
        if no_tags && options.start_lines_with_no_tags.is_none() {
            return;
        }
        let (description, last_description_line) = block.description();
        if !description.chars().any(|ch| !js_whitespace(ch)) {
            return;
        }
        let starting_lines =
            if no_tags { options.start_lines_with_no_tags } else { options.start_lines };
        let starting_text = starting_lines.map_or_else(|| "null".to_string(), |n| n.to_string());
        let starting = starting_lines.unwrap_or(0);
        let trailing_lines =
            i64::try_from(description.len() - description.trim_end_matches('\n').len()).unwrap();
        let trailing_diff = trailing_lines - starting;
        if trailing_diff > 0 {
            let remove = usize::try_from(trailing_diff).unwrap();
            let keeps_text = block.set_description(|desc_lines, post_delims| {
                let keep = desc_lines.len().saturating_sub(remove);
                desc_lines[..keep].iter().cloned().zip(post_delims.iter().cloned()).collect()
            });
            let message = format!(
                "Expected only {starting_text} line{} after block description",
                if starting_lines == Some(1) { "" } else { "s" }
            );
            let text = block.stringify();
            reports.push(Report {
                line: Some(last_description_line - trailing_diff),
                message,
                fix: Some(BlockFix { text, keeps_text }),
            });
        } else if trailing_diff < 0 {
            let add = usize::try_from(-trailing_diff).unwrap();
            block.set_description(|desc_lines, post_delims| {
                desc_lines
                    .iter()
                    .cloned()
                    .chain(std::iter::repeat_n(String::new(), add))
                    .enumerate()
                    .map(|(index, description)| {
                        let post = if description.trim_matches(js_whitespace).is_empty() {
                            String::new()
                        } else {
                            post_delims.get(index).cloned().unwrap_or_default()
                        };
                        (description, post)
                    })
                    .collect()
            });
            let message = format!("Expected {starting_text} lines after block description");
            Self::report(block, reports, Some(last_description_line), message);
        }
    }

    fn report_block(&self, text: &str, comment_span: Span, ctx: &LintContext) {
        let source = ctx.source_text();
        let comment_start = comment_span.start as usize;
        let line_start = source[..comment_start].rfind(['\n', '\r']).map_or(0, |index| index + 1);
        let column = source[line_start..comment_start].encode_utf16().count();
        let indent_char = source[line_start..]
            .chars()
            .next()
            .filter(|ch| matches!(ch, ' ' | '\t'))
            .unwrap_or(' ');
        let mut block = Block::parse(text, std::iter::repeat_n(indent_char, column).collect());
        let mut reports = self.check_block(&mut block);
        reports.sort_by_key(|report| report.line.unwrap_or(0));

        // Like ESLint, only the first fix of the block is applied, and it includes the
        // changes of the reports before it.
        let mut fix_index = reports.iter().position(|report| report.fix.is_some());
        if let Some(index) = fix_index {
            let fix = reports[index].fix.as_ref().unwrap();
            // Don't remove description text, which `eslint-plugin-jsdoc` does when the
            // description starts on the first line, or add lines after `*/`, which it does
            // when the last tag continues on the `*/` line.
            if fix.text == text || !fix.keeps_text || !fix.text.ends_with("*/") {
                fix_index = None;
            }
        }
        for (index, report) in reports.into_iter().enumerate() {
            let span = report.line.map_or(comment_span, |line| line_span(source, line_start, line));
            let diagnostic = tag_lines_diagnostic(report.message, span);
            match report.fix {
                Some(fix) if fix_index == Some(index) => {
                    ctx.diagnostic_with_fix(diagnostic, |fixer| {
                        fixer.replace(comment_span, fix.text)
                    });
                }
                _ => ctx.diagnostic(diagnostic),
            }
        }
    }
}

/// The span of the line `offset` lines after the line that starts at `line_start`, from
/// its first non-whitespace character.
fn line_span(source: &str, line_start: usize, offset: i64) -> Span {
    let mut start = line_start;
    if offset >= 0 {
        for _ in 0..offset {
            match source[start..].find('\n') {
                Some(index) => start += index + 1,
                None => break,
            }
        }
    } else {
        for _ in 0..offset.unsigned_abs() {
            if start == 0 {
                break;
            }
            start = source[..start - 1].rfind('\n').map_or(0, |index| index + 1);
        }
    }
    let end = source[start..].find('\n').map_or(source.len(), |index| start + index);
    let line = source[start..end].trim_end_matches(js_whitespace);
    let content = line.trim_start_matches(js_whitespace);
    let content_start = start + line.len() - content.len();
    Span::new(
        u32::try_from(content_start).unwrap(),
        u32::try_from(content_start + content.len()).unwrap(),
    )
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
        // A description that starts on the first line is reported on the `/**` line.
        (
            "/**\n * Divides two numbers.\n *\n *\n * Throws when `b` is zero.\n *\n * @param {number} a\n */",
            Some(serde_json::json!(["any", { "maxBlockLines": 1 }])),
            None,
        ),
        // The second check sees the block after the fix of the first one.
        ("/**\n *\n * @example\n *\n *\n */", Some(serde_json::json!(["always"])), None),
        ("/**\n * @example\n */", Some(serde_json::json!(["always"])), None),
        ("/**\n * @example\n * continued */", Some(serde_json::json!(["always"])), None),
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
            "/**\n * @param {string} a\n *\n * @param {number} b\n */",
            None,
        ),
        (
            "/**\r\n * @param {string} a\r\n *\r\n * @param {number} b\r\n */",
            "/**\r\n * @param {string} a\r\n * @param {number} b\r\n */",
            None,
        ),
        (
            "/**\r\n * @param {string} a\r\n * @param {number} b\r\n */",
            "/**\r\n * @param {string} a\r\n *\n * @param {number} b\r\n */",
            Some(serde_json::json!(["always", { "applyToEndTag": false }])),
        ),
        // Not fixed: `eslint-plugin-jsdoc` would remove the first line of the description.
        (
            "/**\n * Divides two numbers.\n *\n *\n * Throws when `b` is zero.\n *\n * @param {number} a\n */",
            "/**\n * Divides two numbers.\n *\n *\n * Throws when `b` is zero.\n *\n * @param {number} a\n */",
            Some(serde_json::json!(["any", { "maxBlockLines": 1 }])),
        ),
        (
            "/**\n *\n * @example\n *\n *\n */",
            "/**\n *\n * @example\n *\n */",
            Some(serde_json::json!(["always"])),
        ),
        ("/**\n * @example\n */", "/**\n * @example\n *\n */", Some(serde_json::json!(["always"]))),
        // Not fixed: `eslint-plugin-jsdoc` would add the line after `*/`.
        (
            "/**\n * @example\n * continued */",
            "/**\n * @example\n * continued */",
            Some(serde_json::json!(["always"])),
        ),
    ];

    Tester::new(TagLines::NAME, TagLines::PLUGIN, pass, fail).expect_fix(fix).test_and_snapshot();
}
