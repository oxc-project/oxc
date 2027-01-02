use std::{borrow::Cow, cell::RefCell, hash::BuildHasher};

use itertools::Itertools;
use oxc_ast::Comment;
use oxc_diagnostics::OxcDiagnostic;
use oxc_span::Span;
use oxc_syntax::line_terminator::is_line_terminator;
use rust_lapper::{Interval, Lapper};
use rustc_hash::{FxBuildHasher, FxHashMap};

use crate::{
    FixKind,
    fixer::{Fix, Message, PossibleFixes},
};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum DirectivePrefix {
    Eslint,
    Oxlint,
}

impl DirectivePrefix {
    #[must_use]
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Eslint => "eslint-",
            Self::Oxlint => "oxlint-",
        }
    }

    #[must_use]
    pub const fn disable_directive_name(self) -> &'static str {
        match self {
            Self::Eslint => "eslint-disable",
            Self::Oxlint => "oxlint-disable",
        }
    }

    #[must_use]
    pub const fn enable_directive_name(self) -> &'static str {
        match self {
            Self::Eslint => "eslint-enable",
            Self::Oxlint => "oxlint-enable",
        }
    }

    /// Kind of fix used to remove an unused directive with this prefix.
    ///
    /// `oxlint-` directives are only read by oxlint, so removing them is safe.
    /// `eslint-` directives may still be needed by ESLint (e.g. for rules oxlint
    /// does not support), so removing them is only a suggestion.
    #[must_use]
    pub const fn unused_directive_fix_kind(self) -> FixKind {
        match self {
            Self::Eslint => FixKind::Suggestion,
            Self::Oxlint => FixKind::Fix,
        }
    }

    #[must_use]
    pub fn unused_disable_message(self) -> String {
        format!("Unused {} directive (no problems were reported).", self.disable_directive_name())
    }

    #[must_use]
    pub fn unused_disable_rule_message(self, rule_name: &str) -> String {
        format!(
            "Unused {} directive (no problems were reported from {rule_name}).",
            self.disable_directive_name()
        )
    }

    #[must_use]
    pub fn unused_enable_message(self) -> String {
        format!(
            "Unused {} directive (no matching {} directives were found).",
            self.enable_directive_name(),
            self.disable_directive_name()
        )
    }

    #[must_use]
    pub fn unused_enable_rule_message(self, rule_name: &str) -> String {
        format!(
            "Unused {} directive (no matching {} directives were found for {rule_name}).",
            self.enable_directive_name(),
            self.disable_directive_name()
        )
    }

    fn from_directive_text(s: &str) -> Option<Self> {
        if s.starts_with("eslint-") {
            Some(Self::Eslint)
        } else if s.starts_with("oxlint-") {
            Some(Self::Oxlint)
        } else {
            None
        }
    }
}

enum DirectiveKind {
    Disable,
    DisableNextLine,
    DisableLine,
    Enable,
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum DisabledRule {
    /// Disables all linting rules for a span of code.
    /// Used by directives like `eslint-disable`, `eslint-disable-next-line`, or `eslint-disable-line` without specific rule names.
    ///
    /// # Example
    /// ```text
    /// /* eslint-disable */
    ///    ^^^^^^^^^^^^^^^ comment_span
    /// ```
    All {
        /// Prefix used by the directive comment (`eslint` or `oxlint`).
        directive_prefix: DirectivePrefix,
        /// Full outer span of the comment (including `//` or `/* */` delimiters).
        /// Used for diagnostic labels.
        comment_span: Span,
        /// Span used for the fix. Extends to cover the whole line (including leading
        /// whitespace and the trailing newline) when the comment is the only content
        /// on that line; otherwise equals `comment_span`.
        fix_span: Span,
        /// Whether this is a line-specific directive (`-next-line` or `-line`).
        is_next_line: bool,
    },
    /// Disables a single specific linting rule for a span of code.
    /// Used by directives like `eslint-disable rule-name`, `eslint-disable-next-line rule-name`, or `eslint-disable-line rule-name`.
    ///
    /// # Example
    /// ```text
    /// /* eslint-disable no-debugger */
    ///   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ comment_span
    ///                   ^^^^^^^^^^^  name_span (for "no-debugger")
    /// ```
    Single {
        /// Prefix used by the directive comment (`eslint` or `oxlint`).
        directive_prefix: DirectivePrefix,
        /// Name of the disabled rule (e.g., "no-debugger", "no-console")
        rule_name: String,
        /// Span of the rule name within the comment.
        ///
        /// For `/* eslint-disable no-debugger */`, this points to "no-debugger".
        name_span: Span,
        /// Full outer span of the comment (including `//` or `/* */` delimiters).
        /// Used for diagnostic labels.
        comment_span: Span,
        /// Span used for the fix. Extends to cover the whole line (including leading
        /// whitespace and the trailing newline) when the comment is the only content
        /// on that line; otherwise equals `comment_span`.
        fix_span: Span,
        /// Whether this is a line-specific directive (`-next-line` or `-line`).
        /// When true, only diagnostics starting within the interval are suppressed.
        /// When false, any diagnostic overlapping the interval is suppressed.
        is_next_line: bool,
    },
}

impl DisabledRule {
    pub fn comment_span(&self) -> &Span {
        match self {
            DisabledRule::All { comment_span, .. } | DisabledRule::Single { comment_span, .. } => {
                comment_span
            }
        }
    }

    pub fn fix_span(&self) -> &Span {
        match self {
            DisabledRule::All { fix_span, .. } | DisabledRule::Single { fix_span, .. } => fix_span,
        }
    }

    pub fn is_next_line(&self) -> bool {
        match self {
            DisabledRule::All { is_next_line, .. } | DisabledRule::Single { is_next_line, .. } => {
                *is_next_line
            }
        }
    }

    pub fn directive_prefix(&self) -> DirectivePrefix {
        match self {
            DisabledRule::All { directive_prefix, .. }
            | DisabledRule::Single { directive_prefix, .. } => *directive_prefix,
        }
    }
}

/// Represents a single rule within a disable/enable comment directive.
///
/// Used when reporting unused disable directives or creating fixes to remove
/// specific rules from a comment.
///
/// # Example
/// ```text
/// /* eslint-disable no-debugger, no-console */
///                   ^^^^^^^^^^^              name_span (for this RuleCommentRule)
///                   no-debugger              rule_name
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct RuleCommentRule {
    /// Prefix used by the directive comment (`eslint` or `oxlint`).
    pub directive_prefix: DirectivePrefix,
    /// Name of the rule (e.g., "no-debugger", "no-console")
    pub rule_name: String,
    /// Span of the rule name within the comment.
    ///
    /// For `/* eslint-disable no-debugger, no-console */`, the first
    /// `RuleCommentRule` would have a `name_span` pointing to "no-debugger".
    pub name_span: Span,
}

// A newline inside a block comment can trigger automatic semicolon insertion.
fn preserve_line_terminators(text: &str, fallback: &'static str) -> Cow<'static, str> {
    let newlines: String = text.chars().filter(|&ch| is_line_terminator(ch)).collect();
    if newlines.is_empty() { Cow::Borrowed(fallback) } else { Cow::Owned(newlines) }
}

impl RuleCommentRule {
    #[expect(clippy::cast_possible_truncation)] // for `as u32`
    pub fn create_fix(&self, source_text: &str, comment_span: Span) -> Fix {
        let remove = |span: Span| {
            Fix::new(preserve_line_terminators(span.source_text(source_text), ""), span)
                .with_kind(self.directive_prefix.unused_directive_fix_kind())
        };
        let before_source =
            &source_text[comment_span.start as usize..self.name_span.start as usize];
        let before_trimmed = before_source.trim_end();
        if before_trimmed.ends_with(',') {
            return remove(Span::new(
                comment_span.start + before_trimmed.len() as u32 - 1,
                self.name_span.end,
            ));
        }

        let after_source = &source_text[self.name_span.end as usize..comment_span.end as usize];
        let after_trimmed = after_source.trim_start();
        let whitespace_after = after_source.len() - after_trimmed.len();
        if let Some(after_comma) = after_trimmed.strip_prefix(',') {
            let whitespace_after_comma = after_comma.len() - after_comma.trim_start().len();
            return remove(Span::new(
                self.name_span.start,
                self.name_span.end + whitespace_after as u32 + 1 + whitespace_after_comma as u32,
            ));
        }

        // A leading hyphen can be part of the next rule. Match the same
        // description separators as `collect_rule_names`.
        let description = after_trimmed
            .strip_prefix('-')
            .is_some_and(|rest| rest.starts_with('-') || rest.starts_with(char::is_whitespace));
        if whitespace_after > 0
            && !after_trimmed.is_empty()
            && !description
            && after_trimmed != "*/"
        {
            return remove(Span::new(
                self.name_span.start,
                self.name_span.end + whitespace_after as u32,
            ));
        }

        let whitespace_before = before_source.len() - before_trimmed.len();
        if whitespace_before > 0 && Self::has_previous_rule(before_trimmed) {
            return remove(Span::new(
                self.name_span.start - whitespace_before as u32,
                self.name_span.end,
            ));
        }

        unreachable!(
            "A `RuleCommentRule` should have another rule in the same directive, because only one rule should be RuleCommentType::All"
        );
    }

    fn has_previous_rule(text: &str) -> bool {
        let content = text.strip_prefix("//").or_else(|| text.strip_prefix("/*")).unwrap_or(text);
        content.trim_start().contains(char::is_whitespace)
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum RuleCommentType {
    // disable/enable all the rules
    All,
    // disable/enable only a handful of rules
    Single(Vec<RuleCommentRule>),
}

/// A comment which disables one or more specific rules
#[derive(Debug, Eq, PartialEq, Clone)]
pub struct DisableRuleComment {
    /// Prefix used by the directive comment (`eslint` or `oxlint`).
    pub directive_prefix: DirectivePrefix,
    /// Full outer span of the comment (including `//` or `/* */` delimiters).
    /// Used for diagnostic labels.
    pub span: Span,
    /// Span used for the fix.  Extends to cover the whole line (including leading
    /// whitespace and the trailing newline) when the comment is the only content
    /// on that line; otherwise equals `span`.
    pub fix_span: Span,
    /// Rules disabled by the comment
    pub r#type: RuleCommentType,
}

impl DisableRuleComment {
    /// Remove the comment, preserving separators when it shares a line with code.
    pub fn create_fix(&self, source_text: &str) -> Fix {
        let has_code_before = source_text[..self.span.start as usize]
            .rsplit(is_line_terminator)
            .next()
            .is_some_and(|text| !text.trim().is_empty());
        let has_code_after = source_text[self.span.end as usize..]
            .split(is_line_terminator)
            .next()
            .is_some_and(|text| !text.trim().is_empty());
        let replacement = if has_code_before || has_code_after {
            preserve_line_terminators(self.span.source_text(source_text), " ")
        } else {
            Cow::Borrowed("")
        };
        Fix::new(replacement, self.fix_span)
            .with_kind(self.directive_prefix.unused_directive_fix_kind())
    }
}

#[derive(Debug, Clone)]
pub struct DisableDirectives {
    /// All the disabled rules with their corresponding covering spans
    intervals: Lapper<u32, DisabledRule>,
    /// All comments that disable one or more specific rules
    disable_rule_comments: Box<[DisableRuleComment]>,
    /// Spans of unused enable directives
    unused_enable_comments: Box<[(DirectivePrefix, Option<String>, Span)]>,
    /// Spans of used enable directives, to filter out unused
    used_disable_comments: RefCell<Vec<DisabledRule>>,
    /// Hash of the source text these directives were built from, if recorded
    source_hash: Option<u64>,
}

impl DisableDirectives {
    /// Record the source text these directives were built from, so that fixes for
    /// unused directives can later be skipped if the file has changed since.
    pub fn record_source(&mut self, source_text: &str) {
        self.source_hash = Some(FxBuildHasher.hash_one(source_text));
    }

    /// Whether `source_text` is the recorded source these directives were built from.
    pub fn matches_source(&self, source_text: &str) -> bool {
        self.source_hash == Some(FxBuildHasher.hash_one(source_text))
    }

    fn mark_disable_directive_used(&self, disable_directive: DisabledRule) {
        self.used_disable_comments.borrow_mut().push(disable_directive);
    }

    /// Mark every disable directive as used, so that none are reported or removed as unused.
    pub fn mark_all_disable_directives_used(&self) {
        self.used_disable_comments
            .borrow_mut()
            .extend(self.intervals.iter().map(|interval| interval.val.clone()));
    }

    pub fn contains(&self, rule_name: &str, span: Span) -> bool {
        self.matches_rule(rule_name, span, true)
    }

    pub(crate) fn matches_rule(&self, rule_name: &str, span: Span, mark_used: bool) -> bool {
        // For `eslint-disable-next-line` and `eslint-disable-line` directives, we only check
        // if the diagnostic's starting position falls within the disabled interval.
        // This prevents suppressing diagnostics for larger constructs (like functions) that
        // contain disabled lines.
        //
        // For regular `eslint-disable` directives (which disable rules for the rest of the file),
        // we check if any part of the diagnostic span overlaps with the disabled interval.
        // This ensures that diagnostics starting before the disable comment (like no-empty-file)
        // are still suppressed.
        // Plugins can report a position without a range. A half-open interval
        // lookup would miss such a point at column zero or the end of the line.
        let (start, end) = if span.is_empty() {
            (span.start.saturating_sub(1), span.end.saturating_add(1))
        } else {
            (span.start, span.end)
        };
        let mut has_match = false;
        for interval in self.intervals.find(start, end) {
            // Check if this rule should be disabled
            let rule_matches = match &interval.val {
                DisabledRule::All { .. } => true,
                // `rule_name` does not contain the plugin prefix.
                // - `vitest/foobar` will be just `foobar`.
                // - `@typescript-eslint/no-var-requires` will be just `no-var-requires`
                //
                // This enables matching rules across different plugins that share the same
                // rule name, such as jest<->vitest rules and eslint<->typescript rules.
                //
                // We strip the plugin prefix from the directive name and compare equality
                // rather than doing a substring match. Otherwise unrelated rules like
                // `canonical/no-re-export` would accidentally match oxlint's `export`
                // rule because `"no-re-export".contains("export")` is true.
                DisabledRule::Single { rule_name: name, .. } => {
                    if rule_name.contains('/') {
                        name == rule_name
                    } else {
                        name.rsplit_once('/').map_or(name.as_str(), |(_, rule)| rule) == rule_name
                    }
                }
            };

            if !rule_matches {
                continue;
            }

            // Check if the diagnostic span is covered by this interval
            let span_covered = if span.is_empty() {
                interval.start < interval.stop
                    && (interval.start..=interval.stop).contains(&span.start)
            } else if interval.val.is_next_line() {
                // For next-line directives, only check if the diagnostic starts within the interval
                // We intentionally only check span.start (not span.end) to avoid suppressing
                // diagnostics for large constructs that merely contain the disabled line
                #[expect(clippy::suspicious_operation_groupings)]
                {
                    span.start >= interval.start && span.start < interval.stop
                }
            } else {
                // For regular disable directives, check if there's any overlap
                span.start < interval.stop && span.end > interval.start
            };

            if span_covered {
                if !mark_used {
                    return true;
                }
                self.mark_disable_directive_used(interval.val.clone());
                has_match = true;
            }
        }
        has_match
    }

    pub fn disable_rule_comments(&self) -> &[DisableRuleComment] {
        &self.disable_rule_comments
    }

    pub fn unused_enable_comments(&self) -> &[(DirectivePrefix, Option<String>, Span)] {
        &self.unused_enable_comments
    }

    pub fn collect_unused_disable_comments(&self) -> Vec<DisableRuleComment> {
        let used = self.used_disable_comments.borrow();

        self.intervals
            .iter()
            // 1. group intervals with the same interval.val.comment_span() together
            .chunk_by(|interval| interval.val.comment_span())
            .into_iter()
            // 2. iterate over all groups
            // 3. check if the group has only one , ore all entries with the comment span are used with `used.contains(&interval.val))`
            // 4. if all entries are used, map to RuleCommentType::All comment, otherwise map to RuleCommentType::Single comment.
            .filter_map(|(comment_span, group)| {
                let group_vec: Vec<_> = group.collect();

                if group_vec.is_empty() {
                    return None;
                }

                // All intervals in the group share the same comment, so they have the same fix_span.
                let fix_span = *group_vec[0].val.fix_span();

                let rules: Vec<RuleCommentRule> = group_vec
                    .iter()
                    .filter_map(|interval| {
                        if used.contains(&interval.val) {
                            return None;
                        }
                        match &interval.val {
                            DisabledRule::Single { rule_name, name_span, .. } => {
                                Some(RuleCommentRule {
                                    directive_prefix: interval.val.directive_prefix(),
                                    rule_name: rule_name.clone(),
                                    name_span: *name_span,
                                })
                            }
                            DisabledRule::All { .. } => Some(RuleCommentRule {
                                directive_prefix: interval.val.directive_prefix(),
                                rule_name: "all".to_string(),
                                name_span: *comment_span,
                            }),
                        }
                    })
                    .collect::<Vec<_>>();

                if rules.is_empty() {
                    return None;
                }

                if rules.len() == group_vec.len() {
                    return Some(DisableRuleComment {
                        directive_prefix: group_vec[0].val.directive_prefix(),
                        span: *comment_span,
                        fix_span,
                        r#type: RuleCommentType::All,
                    });
                }

                Some(DisableRuleComment {
                    directive_prefix: group_vec[0].val.directive_prefix(),
                    span: *comment_span,
                    fix_span,
                    r#type: RuleCommentType::Single(rules),
                })
            })
            .collect()
    }
}

pub struct DisableDirectivesBuilder {
    /// Which directive prefixes should be recognized.
    respect_eslint_disable_directives: bool,
    /// All the disabled rules with their corresponding covering spans
    intervals: Vec<Interval<u32, DisabledRule>>,
    /// Start of `eslint-disable` or `oxlint-disable`
    disable_all_start: Option<(u32, DirectivePrefix, Span, Span)>,
    /// Start of `eslint-disable` or `oxlint-disable` rule_name`
    disable_start_map: FxHashMap<String, (u32, DirectivePrefix, Span, Span, Span)>,
    /// All comments that disable one or more specific rules
    disable_rule_comments: Vec<DisableRuleComment>,
    /// Spans of unused enable directives
    unused_enable_comments: Vec<(DirectivePrefix, Option<String>, Span)>,
}

impl DisableDirectivesBuilder {
    pub fn new() -> Self {
        Self {
            respect_eslint_disable_directives: true,
            intervals: Vec::new(),
            disable_all_start: None,
            disable_start_map: FxHashMap::default(),
            disable_rule_comments: vec![],
            unused_enable_comments: vec![],
        }
    }

    #[must_use]
    pub fn with_respect_eslint_disable_directives(
        mut self,
        respect_eslint_disable_directives: bool,
    ) -> Self {
        self.respect_eslint_disable_directives = respect_eslint_disable_directives;
        self
    }

    pub fn build(mut self, source_text: &str, comments: &[Comment]) -> DisableDirectives {
        self.build_impl(source_text, comments);

        // Lapper::insert rebuilds the index on every insertion and puts equal ranges
        // before existing ones. Reverse before the stable sort to preserve that order.
        self.intervals.reverse();
        DisableDirectives {
            intervals: Lapper::new(self.intervals),
            disable_rule_comments: self.disable_rule_comments.into_boxed_slice(),
            unused_enable_comments: self.unused_enable_comments.into_boxed_slice(),
            used_disable_comments: RefCell::new(Vec::new()),
            source_hash: None,
        }
    }

    fn add_interval(&mut self, start: u32, stop: u32, val: DisabledRule) {
        self.intervals.push(Interval { start, stop, val });
    }

    fn line_start(source: &str, offset: usize) -> usize {
        let before = &source[..offset];
        before.len() - before.rsplit(is_line_terminator).next().unwrap_or_default().len()
    }

    fn next_line_start(source: &str, offset: usize) -> usize {
        let Some((pos, newline)) = source[offset..].match_indices(is_line_terminator).next() else {
            return source.len();
        };
        let end = offset + pos + newline.len();
        end + usize::from(newline == "\r" && source.as_bytes().get(end) == Some(&b'\n'))
    }

    /// Computes the fix span for a disable-directive comment.
    ///
    /// If the comment is the only non-whitespace content on its line, returns a
    /// span that covers the entire line (including leading whitespace and the
    /// trailing newline). Otherwise returns the comment's full outer span
    /// (including `//` or `/* */` delimiters).
    #[expect(clippy::cast_possible_truncation)]
    pub(crate) fn compute_comment_fix_span(comment: &Comment, source_text: &str) -> Span {
        let outer_start = comment.span.start as usize;
        let outer_end = comment.span.end as usize;

        let line_start = Self::line_start(source_text, outer_start);
        let line_end = Self::next_line_start(source_text, outer_end);

        let before_on_line = &source_text[line_start..outer_start];
        let after_on_line = &source_text[outer_end..line_end];

        if before_on_line.trim().is_empty() && after_on_line.trim().is_empty() {
            // The comment is the only meaningful content on the line – the fix
            // should delete the whole line.
            Span::new(line_start as u32, line_end as u32)
        } else {
            // There is other content on the same line – only delete the comment
            // itself (including its delimiters).
            comment.span
        }
    }

    #[expect(clippy::cast_possible_truncation)] // for `as u32`
    fn build_impl(&mut self, source_text: &str, comments: &[Comment]) {
        let source_len = source_text.len() as u32;
        // This algorithm iterates through the comments and builds all intervals
        // for matching disable and enable pairs.
        // Wrongly ordered matching pairs are not taken into consideration.

        // NOTE: oxlint apply directive's logic not exactly same to eslint
        // only `disable-all` & `enable-all`, or `disable-rule` & `enable-rule` will add to intervals for disable directives
        // `disable-all` & `enable-rule` -> lone `disable-all` (enable-rule find not disable-rule before itself)
        // https://github.com/eslint/eslint/blob/f67d5e875324a9d899598b11807a9c7624021432/lib/linter/apply-disable-directives.js#L308

        // enable directive keep the same logic for checking unused
        let mut unused_enable_directives: Vec<(DirectivePrefix, Option<String>, Span)> = vec![];

        for comment in comments {
            let comment_span = comment.content_span();
            // `comment.span` is the full outer span (including `//` or `/* */` delimiters).
            // It is used as the diagnostic span.
            let outer_span = comment.span;
            let text_source = comment_span.source_text(source_text);
            let text = text_source.trim_start();
            let Some((directive_prefix, directive_kind, rule_list_text)) =
                self.match_directive(text)
            else {
                continue;
            };

            // Pre-compute the fix span for this directive comment:
            // - whole line (incl. leading whitespace + newline) if the comment is alone on the line
            // - outer comment span (incl. `//` / `/* */` delimiters) otherwise
            let comment_fix_span = Self::compute_comment_fix_span(comment, source_text);

            let rule_names = Self::collect_rule_names(rule_list_text);
            let rule_list_start = comment_span.end - rule_list_text.len() as u32;

            match directive_kind {
                DirectiveKind::Disable => {
                    // Like ESLint, a block disable with a rule list applies from the
                    // start of its own comment (delimiters included), so rules
                    // reporting inside the comment (e.g.
                    // `eslint-comments/no-restricted-disable` at the disabled rule
                    // name) are suppressed and mark the directive as used. ESLint
                    // anchors `disable` directives at
                    // `sourceCode.getLoc(comment).start` in
                    // `createDisableDirectives` (`lib/linter/linter.js`).
                    //
                    // A bare `eslint-disable` (no rule list) deliberately keeps the
                    // anchor at the end of the comment instead: rules that report
                    // bare disable comments (unicorn's `no-abusive-eslint-disable`,
                    // `eslint-comments/no-restricted-disable`) report them at
                    // `column: -1` precisely because ESLint would otherwise ignore
                    // the report ("Can't set it at the given location as the
                    // warning will be ignored due to the disable comment"), so
                    // keeping the anchor after the comment preserves those
                    // reports for rules ported to oxlint.
                    if rule_names.is_empty() {
                        if self.disable_all_start.is_none() {
                            self.disable_all_start = Some((
                                comment_span.end,
                                directive_prefix,
                                outer_span,
                                comment_fix_span,
                            ));
                        }
                        self.disable_rule_comments.push(DisableRuleComment {
                            directive_prefix,
                            span: comment_span,
                            fix_span: comment_fix_span,
                            r#type: RuleCommentType::All,
                        });
                    } else {
                        // `eslint-disable rule-name1, rule-name2`
                        let mut rules = vec![];
                        for (rule_name, name_span) in rule_names {
                            let name_span = name_span.move_right(rule_list_start);
                            self.disable_start_map.entry(rule_name.to_string()).or_insert((
                                outer_span.start,
                                directive_prefix,
                                name_span,
                                outer_span,
                                comment_fix_span,
                            ));
                            rules.push(RuleCommentRule {
                                directive_prefix,
                                rule_name: rule_name.to_string(),
                                name_span,
                            });
                        }
                        self.disable_rule_comments.push(DisableRuleComment {
                            directive_prefix,
                            span: comment_span,
                            fix_span: comment_fix_span,
                            r#type: RuleCommentType::Single(rules),
                        });
                    }
                }
                DirectiveKind::DisableNextLine => {
                    let next = Self::next_line_start(source_text, outer_span.end as usize);
                    let stop = source_text[next..]
                        .find(is_line_terminator)
                        .map_or(source_len, |pos| (next + pos) as u32);

                    if rule_names.is_empty() {
                        self.add_interval(
                            comment_span.end,
                            stop,
                            DisabledRule::All {
                                directive_prefix,
                                comment_span: outer_span,
                                fix_span: comment_fix_span,
                                is_next_line: true,
                            },
                        );
                        self.disable_rule_comments.push(DisableRuleComment {
                            directive_prefix,
                            span: comment_span,
                            fix_span: comment_fix_span,
                            r#type: RuleCommentType::All,
                        });
                    } else {
                        // `eslint-disable-next-line rule_name1, rule_name2`
                        let mut rules = vec![];
                        for (rule_name, name_span) in rule_names {
                            let name_span = name_span.move_right(rule_list_start);
                            self.add_interval(
                                comment_span.end,
                                stop,
                                DisabledRule::Single {
                                    directive_prefix,
                                    rule_name: rule_name.to_string(),
                                    name_span,
                                    comment_span: outer_span,
                                    fix_span: comment_fix_span,
                                    is_next_line: true,
                                },
                            );
                            rules.push(RuleCommentRule {
                                directive_prefix,
                                rule_name: rule_name.to_string(),
                                name_span,
                            });
                        }
                        self.disable_rule_comments.push(DisableRuleComment {
                            directive_prefix,
                            span: comment_span,
                            fix_span: comment_fix_span,
                            r#type: RuleCommentType::Single(rules),
                        });
                    }
                }
                DirectiveKind::DisableLine => {
                    let start = Self::line_start(source_text, outer_span.start as usize) as u32;
                    let stop = comment_span.start;

                    if rule_names.is_empty() {
                        self.add_interval(
                            start,
                            stop,
                            DisabledRule::All {
                                directive_prefix,
                                comment_span: outer_span,
                                fix_span: comment_fix_span,
                                is_next_line: true,
                            },
                        );
                        self.disable_rule_comments.push(DisableRuleComment {
                            directive_prefix,
                            span: comment_span,
                            fix_span: comment_fix_span,
                            r#type: RuleCommentType::All,
                        });
                    } else {
                        // `eslint-disable-line rule-name1, rule-name2`
                        let mut rules = vec![];
                        for (rule_name, name_span) in rule_names {
                            let name_span = name_span.move_right(rule_list_start);
                            self.add_interval(
                                start,
                                stop,
                                DisabledRule::Single {
                                    directive_prefix,
                                    rule_name: rule_name.to_string(),
                                    name_span,
                                    comment_span: outer_span,
                                    fix_span: comment_fix_span,
                                    is_next_line: true,
                                },
                            );
                            rules.push(RuleCommentRule {
                                directive_prefix,
                                rule_name: rule_name.to_string(),
                                name_span,
                            });
                        }
                        self.disable_rule_comments.push(DisableRuleComment {
                            directive_prefix,
                            span: comment_span,
                            fix_span: comment_fix_span,
                            r#type: RuleCommentType::Single(rules),
                        });
                    }
                }
                DirectiveKind::Enable => {
                    // Stop the disabled interval at the start of the enable
                    // comment (delimiters included), matching ESLint's anchor
                    // for `enable` directives, so a rule reporting on the
                    // enable comment itself is not suppressed.
                    if rule_names.is_empty() {
                        if let Some((
                            start,
                            disable_prefix,
                            disable_comment_span,
                            disable_fix_span,
                        )) = self.disable_all_start.take()
                        {
                            self.add_interval(
                                start,
                                outer_span.start,
                                DisabledRule::All {
                                    directive_prefix: disable_prefix,
                                    comment_span: disable_comment_span,
                                    fix_span: disable_fix_span,
                                    is_next_line: false,
                                },
                            );
                        } else {
                            // collect as unused enable (see more at note comments in beginning of this method)
                            unused_enable_directives.push((directive_prefix, None, comment_span));
                        }
                    } else {
                        // `eslint-enable rule-name1, rule-name2`
                        for (rule_name, name_span) in rule_names {
                            let name_span = name_span.move_right(rule_list_start);
                            if let Some((
                                start,
                                disable_prefix,
                                disable_name_span,
                                disable_comment_span,
                                disable_fix_span,
                            )) = self.disable_start_map.remove(rule_name)
                            {
                                self.add_interval(
                                    start,
                                    outer_span.start,
                                    DisabledRule::Single {
                                        directive_prefix: disable_prefix,
                                        rule_name: rule_name.to_string(),
                                        name_span: disable_name_span,
                                        comment_span: disable_comment_span,
                                        fix_span: disable_fix_span,
                                        is_next_line: false,
                                    },
                                );
                            } else {
                                // collect as unused enable (see more at note comments in beginning of this method)
                                unused_enable_directives.push((
                                    directive_prefix,
                                    Some(rule_name.to_string()),
                                    name_span,
                                ));
                            }
                        }
                    }
                }
            }
        }

        // Lone `eslint-disable`
        if let Some((start, directive_prefix, comment_span, fix_span)) = self.disable_all_start {
            self.add_interval(
                start,
                source_len,
                DisabledRule::All { directive_prefix, comment_span, fix_span, is_next_line: false },
            );
        }

        // Lone `eslint-disable rule_name`
        let disable_start_map = self.disable_start_map.drain().collect::<Vec<_>>();
        for (rule_name, (start, directive_prefix, name_span, comment_span, fix_span)) in
            disable_start_map
        {
            self.add_interval(
                start,
                source_len,
                DisabledRule::Single {
                    directive_prefix,
                    rule_name,
                    name_span,
                    comment_span,
                    fix_span,
                    is_next_line: false,
                },
            );
        }

        // Collect unused `enable` directives
        self.unused_enable_comments = unused_enable_directives;
    }

    /// Matches an `eslint-*` or `oxlint-*` directive (`*-disable*` / `*-enable`) at the start of a comment.
    ///
    /// Returns the directive prefix, directive kind, and the remaining text after the directive
    /// name. The remaining text is later parsed as the rule list, so its span can be recovered by
    /// subtracting its length from the comment content span end.
    ///
    /// Directive names must either end the comment text or be followed by whitespace. This keeps
    /// typos like `eslint-disablefoo` and `eslint-disable-lext-nine` from being treated as valid
    /// directives.
    fn match_directive<'a>(
        &self,
        text: &'a str,
    ) -> Option<(DirectivePrefix, DirectiveKind, &'a str)> {
        fn is_directive_end(text: &str) -> bool {
            text.is_empty() || text.starts_with(char::is_whitespace)
        }

        let directive_prefix = DirectivePrefix::from_directive_text(text)?;

        if directive_prefix == DirectivePrefix::Eslint && !self.respect_eslint_disable_directives {
            return None;
        }

        let rest = &text[directive_prefix.prefix().len()..];

        if let Some(rest) = rest.strip_prefix("disable") {
            if let Some(rest) = rest.strip_prefix("-next-line")
                && is_directive_end(rest)
            {
                return Some((directive_prefix, DirectiveKind::DisableNextLine, rest));
            } else if let Some(rest) = rest.strip_prefix("-line")
                && is_directive_end(rest)
            {
                return Some((directive_prefix, DirectiveKind::DisableLine, rest));
            } else if is_directive_end(rest) {
                return Some((directive_prefix, DirectiveKind::Disable, rest));
            }
        } else if let Some(rest) = rest.strip_prefix("enable")
            && is_directive_end(rest)
        {
            return Some((directive_prefix, DirectiveKind::Enable, rest));
        }

        None
    }

    /// Iterates over rule names in the text that follows a disable/enable directive.
    ///
    /// Given the following disable directive:
    ///
    /// ```txt
    /// // oxlint-disable-next-line no-debugger, no-console -- this is a description
    ///                            ────┬────────────────────────────────────────────
    ///                                ╰── rule_list_text (passed to this function)
    /// ```
    ///
    /// The returned span is relative to the start of `rule_list_text`. Callers that need an
    /// absolute source span can move it right by the absolute start of `rule_list_text`.
    #[expect(clippy::cast_possible_truncation)] // for `as u32`
    fn collect_rule_names(text: &str) -> Vec<(&str, Span)> {
        let mut rules = vec![];

        let mut rule_start = None;
        let mut rule_end = text.len();
        let mut emit_rule = |start: usize, end: usize| {
            let rule_name = &text[start..end];
            rules.push((rule_name, Span::sized(start as u32, rule_name.len() as u32)));
        };

        let mut chars = text.char_indices().peekable();
        let mut previous = None;
        while let Some((index, ch)) = chars.next() {
            // descriptions can be represented either as:
            // `// oxlint-disable-next-line no-debugger -- this is a description` // must be two sequential `--`
            // `// oxlint-disable-next-line no-debugger - this is a description` // must be a single `-` surrounded by whitespace
            let is_description_start = ch == '-'
                && (chars.peek().map(|(_, ch)| *ch).is_some_and(|c| {
                    c == '-'
                        || (previous.is_some_and(char::is_whitespace) && char::is_whitespace(c))
                }));

            if is_description_start {
                rule_end = index;
                break;
            }

            if ch == ',' || ch.is_whitespace() {
                if let Some(start) = rule_start.take() {
                    emit_rule(start, index);
                }
            } else if rule_start.is_none() {
                rule_start = Some(index);
            }

            previous = Some(ch);
        }

        if let Some(start) = rule_start {
            emit_rule(start, rule_end);
        }

        rules
    }
}

#[test]
fn test() {
    use crate::{rule::RuleMeta, rules::EslintNoDebugger, tester::Tester};

    for prefix in ["eslint", "oxlint"] {
        // [Disabling Rules](https://eslint.org/docs/latest/use/configure/rules#disabling-rules)
        // Using configuration comments
        let pass = vec![
            // To disable rule warnings in a part of a file, use block comments in the following format:
            format!(
                "
        /* {prefix}-disable */
            debugger;
        /* {prefix}-enable */
        "
            ),
            // You can also disable or enable warnings for specific rules:
            format!(
                "
        /* {prefix}-disable no-debugger, no-console */
            debugger;
        /* {prefix}-enable no-debugger, no-console */
        "
            ),
            // To disable rule warnings in an entire file, put a /* eslint-disable */ block comment at the top of the file:
            format!(
                "
        /* {prefix}-disable */
            debugger;
        "
            ),
            // You can also disable or enable specific rules for an entire file:
            format!(
                "
        /* {prefix}-disable no-debugger */
            debugger;
        "
            ),
            // To ensure that a rule is never applied (regardless of any future enable/disable lines):
            // This is not supported.
            // "
            // /* eslint no-debugger: \"off\" */
            //     debugger;
            // "),
            // To disable all rules on a specific line, use a line or block comment in one of the following formats:
            format!(
                "debugger; // {prefix}-disable-line
            debugger; // {prefix}-disable-line

            // {prefix}-disable-next-line
            debugger;

            /* {prefix}-disable-next-line */
            debugger;

            debugger; /* {prefix}-disable-line */
        "
            ),
            // To disable a specific rule on a specific line:
            format!(
                "
            debugger; // {prefix}-disable-line no-debugger

            // {prefix}-disable-next-line no-debugger
            debugger;

            debugger; /* {prefix}-disable-line no-debugger */

            /* {prefix}-disable-next-line no-debugger */
            debugger;
        "
            ),
            // To disable multiple rules on a specific line:
            format!(
                "
            debugger; // {prefix}-disable-line no-debugger, quotes, semi

            // {prefix}-disable-next-line no-debugger, quotes, semi
            debugger;

            debugger; /* {prefix}-disable-line no-debugger, quotes, semi */

            /* {prefix}-disable-next-line no-debugger, quotes, semi */
            debugger;

            /* {prefix}-disable-next-line
              no-debugger,
              quotes,
              semi
            */
            debugger;
        "
            ),
            // To disable all rules twice:
            format!(
                "
        /* {prefix}-disable */
            debugger;
        /* {prefix}-disable */
            debugger;
        "
            ),
            // To disable a rule twice:
            format!(
                "
        /* {prefix}-disable no-debugger */
            debugger;
        /* {prefix}-disable no-debugger */
            debugger;
        "
            ),
            // Comment descriptions
            format!(
                "
            // {prefix}-disable-next-line no-debugger -- Here's a description about why this configuration is necessary.
            debugger;

            /* {prefix}-disable-next-line no-debugger --
             * Here's a very long description about why this configuration is necessary
             * along with some additional information
            **/
            debugger;
        "
            ),
            // Single-hyphen descriptions and whitespace-separated rule lists.
            format!(
                "
            // {prefix}-disable-next-line no-debugger - Here's a description about why this configuration is necessary.
            debugger;

            // {prefix}-disable-next-line no-alert no-debugger - Here's a description about why this configuration is necessary.
            debugger;
        "
            ),
            // Should only match `eslint-enable` comments, not `eslint-enablefoo`
            format!("
            /* {prefix}-disable */
                debugger;
            /* {prefix}-enablefoo */
                debugger;
            "
            ),
            format!("
            /* {prefix}-disable no-debugger, no-console */
                debugger;
            /* {prefix}-enablefoo no-debugger, no-console */
                debugger;
            "
            ),
            // Handles no spaces in comment
            format!(
                "debugger; //{prefix}-disable-line
            debugger; //{prefix}-disable-line

            //{prefix}-disable-next-line
            debugger;

            /*{prefix}-disable-next-line*/
            debugger;

            debugger; /*{prefix}-disable-line*/

            debugger; //{prefix}-disable-line no-debugger

            //{prefix}-disable-next-line no-debugger
            debugger;

            debugger; /*{prefix}-disable-line no-debugger*/

            /*{prefix}-disable-next-line no-debugger*/
            debugger;
        "
            ),
            // Handles extra spaces in comment
            format!(
                "debugger; //       {prefix}-disable-line
            debugger; // \t\t {prefix}-disable-line

            //         {prefix}-disable-next-line
            debugger;

            /*      {prefix}-disable-next-line        */
            debugger;

            debugger; /*    {prefix}-disable-line       */

            debugger; //            {prefix}-disable-line no-debugger

            //          {prefix}-disable-next-line no-debugger
            debugger;

            debugger; /*     \t   {prefix}-disable-line no-debugger*/

            /*    \t   {prefix}-disable-next-line no-debugger       */
            debugger;
        "
            ),
            // Handles whitespace character before rule name in comment
            format!(
                "/*{prefix}-disable
no-debugger
*/
            debugger;
        "
            ),
            // Extra commas
            format!(
                "
            debugger // {prefix}-disable-line no-debugger,
            debugger // {prefix}-disable-line ,no-debugger
            debugger // {prefix}-disable-line no-debugger,,
            debugger // {prefix}-disable-line ,,no-debugger,,
            debugger // {prefix}-disable-line ,,no-debugger,,semi,,
            debugger // {prefix}-disable-line ,,no-debugger,,no-debugger,,
            debugger // {prefix}-disable-line ,  , ,,no-debugger, , ,

            // {prefix}-disable-next-line no-debugger,
            debugger
            // {prefix}-disable-next-line ,no-debugger,
            debugger
            // {prefix}-disable-next-line no-debugger,,
            debugger
            // {prefix}-disable-next-line ,,no-debugger,,
            debugger
            // {prefix}-disable-next-line ,,no-debugger,,semi,,
            debugger
            // {prefix}-disable-next-line ,,no-debugger,,no-debugger,,
            debugger
            // {prefix}-disable-next-line ,  , ,,no-debugger, , ,
        "
            ),
            format!("
                /* {prefix}-disable , ,no-debugger, , */
                debugger;
            "),
            format!("debugger;//{prefix}-disable-line"),
            format!("
            /* {prefix}-disable no-debugger, no-console */
                debugger;
            /* {prefix}-enablefoo, no-debugger, no-console */
                debugger;
            "
            )
        ];

        let fail = vec![
            "debugger".to_string(),
            format!(
                "
            debugger; // {prefix}-disable-line no-alert

            // {prefix}-disable-next-line no-alert
            debugger;

            debugger; /* {prefix}-disable-line no-alert */

            /* {prefix}-disable-next-line no-alert */
            debugger;
        "
            ),
            format!(
                "
            debugger; // {prefix}-disable-line no-alert, quotes, semi

            // {prefix}-disable-next-line no-alert, quotes, semi
            debugger;

            debugger; /* {prefix}-disable-line no-alert, quotes, semi */

            /* {prefix}-disable-next-line no-alert, quotes, semi */
            debugger;

            /* {prefix}-disable-next-line
              no-alert,
              quotes,
              semi
            */
            debugger;
        "
            ),
            format!(
                "
            /* {prefix}-disable-next-line no-debugger --
             * Here's a very long description about why this configuration is necessary
             * along with some additional information
            **/
            debugger;
            debugger;
        "
            ),
            format!(
                "
            // {prefix}-disable-next-line no-debugger
            debugger;
            debugger;
        "
            ),
            // Should not match invalid directives
            // https://github.com/oxc-project/oxc/issues/6041
            format!(
                "// {prefix}-disable-lext-nine no-debugger
                debugger;
                "
            ),
            format!(
                "// {prefix}-disabled no-debugger
                debugger;
                "
            ),
            format!(
                "// {prefix}-disabled
                debugger;
                "
            ),
            format!("debugger; // {prefix}-disable-linefoo no-debugger"),
            format!("debugger; /* {prefix}-disable-linefoo no-debugger */"),
            format!(
                "
            debugger; // {prefix}-disable-lext-nine no-debugger

            // {prefix}-disable-lext-nine no-debugger
            debugger;

            debugger; /* {prefix}-disable-lin no-debugger */

            /* {prefix}-disable-next-lin no-debugger */
            debugger;
        "
            ),
            format!(
                "debugger; // {prefix}-disable-linefoo
            debugger; // {prefix}-disable-linefoo
            debugger; // {prefix}-disable-linefoo no-debugger

            // {prefix}-disable-next-linefoo
            debugger;

            /* {prefix}-disable-next-linefoo */
            debugger;

            debugger; /* {prefix}-disable-linefoo */
            debugger; /* {prefix}-disable-linefoo no-debugger */
        "
            ),
            format!(
                "
            /* {prefix}-disable */
                debugger;
            /* {prefix}-enable */
                debugger;
            "
            ),
            format!(
                "
            /* {prefix}-disable no-debugger, no-console */
                debugger;
            /* {prefix}-enable no-debugger, no-console */
                debugger;
            "
            ),
            // Handles no spaces in comment
            format!(
                "
            /*{prefix}-disable*/
                debugger;
            /*{prefix}-enable*/
                debugger;
            "
            ),
            format!(
                "
            /*{prefix}-disable no-debugger,no-console*/
                debugger;
            /*{prefix}-enable no-debugger,no-console*/
                debugger;
            "
            ),
            format!(
                "debugger; //{prefix}-disable-line no-alert,quotes,semi
            //{prefix}-disable-next-line no-alert,quotes,semi
            debugger;
            debugger; /*{prefix}-disable-line no-alert,quotes,semi */
            /*{prefix}-disable-next-line no-alert,quotes,semi */
            debugger;
            /*{prefix}-disable-next-line
no-alert,
quotes,
semi*/
            debugger;
        "
            ),
            // Handles extra spaces in comment
            format!(
                "
            /*   \t\t {prefix}-disable   \t\t*/
                debugger;
            /*   \t\t {prefix}-enable   \t\t*/
                debugger;
            "
            ),
            format!(
                "
            /*   \t\t {prefix}-disable    \t\t no-debugger,   \t\t no-console   \t\t */
                debugger;
            /*   \t\t {prefix}-enable    \t\t no-debugger,   \t\t no-console   \t\t */
                debugger;
            "
            ),
            format!(
                "debugger; //   \t\t {prefix}-disable-line   \t\t  no-alert,   \t\t quotes,   \t\t semi   \t\t
            //   \t\t {prefix}-disable-next-line   \t\t  no-alert,   \t\t quotes,   \t\t semi
            debugger;
            debugger; /*   \t\t {prefix}-disable-line    \t\t no-alert,   \t\t quotes,   \t\t semi   \t\t  */
            /*   \t\t {prefix}-disable-next-line   \t\t  no-alert,   \t\t quotes,   \t\t semi */
            debugger;
            /*  \t\t {prefix}-disable-next-line
  \t\t no-alert,  \t\t
  \t\t quotes,  \t\t
  \t\t semi  \t\t */
            debugger;
        "
            ),
        ];

        Tester::new(EslintNoDebugger::NAME, EslintNoDebugger::PLUGIN, pass, fail)
            .intentionally_allow_no_fix_tests()
            .test();
    }
}

/// Create messages for unused disable and enable directives.
///
/// With `fix`, unused disable directives get a fix that removes them when the given
/// [`FixKind`] allows it. Fixes are computed against the given source text, which must
/// be the source the directives were built from.
pub fn create_unused_directives_messages(
    directives: &DisableDirectives,
    severity: crate::AllowWarnDeny,
    fix: Option<(FixKind, &str)>,
) -> Vec<Message> {
    let fix_message = "remove unused disable directive";
    let severity = if severity == crate::AllowWarnDeny::Deny {
        oxc_diagnostics::Severity::Error
    } else {
        oxc_diagnostics::Severity::Warning
    };
    let diagnostic = |message: String, span: Span| {
        OxcDiagnostic::warn(message).with_label(span).with_severity(severity)
    };

    let mut messages = Vec::new();

    // Report unused disable comments
    let unused_disable = directives.collect_unused_disable_comments();
    for unused_comment in unused_disable {
        let span = unused_comment.span;
        let prefix = unused_comment.directive_prefix;
        let fix_source_text = fix
            .filter(|(kind, _)| kind.can_apply(prefix.unused_directive_fix_kind()))
            .map(|(_, source_text)| source_text);
        match unused_comment.r#type {
            RuleCommentType::All => {
                let fixes = if let Some(source_text) = fix_source_text {
                    PossibleFixes::Single(
                        unused_comment.create_fix(source_text).with_message(fix_message),
                    )
                } else {
                    PossibleFixes::None
                };
                messages
                    .push(Message::new(diagnostic(prefix.unused_disable_message(), span), fixes));
            }
            RuleCommentType::Single(rules) => {
                for rule in rules {
                    let fixes = if let Some(source_text) = fix_source_text {
                        PossibleFixes::Single(
                            rule.create_fix(source_text, span).with_message(fix_message),
                        )
                    } else {
                        PossibleFixes::None
                    };
                    messages.push(Message::new(
                        diagnostic(
                            rule.directive_prefix.unused_disable_rule_message(&rule.rule_name),
                            rule.name_span,
                        ),
                        fixes,
                    ));
                }
            }
        }
    }

    // Report unused enable comments
    let unused_enable = directives.unused_enable_comments();
    for (directive_prefix, rule_name, span) in unused_enable {
        let message = if let Some(rule_name) = rule_name {
            directive_prefix.unused_enable_rule_message(rule_name)
        } else {
            directive_prefix.unused_enable_message()
        };
        messages.push(Message::new(diagnostic(message, *span), PossibleFixes::None));
    }

    messages
}

#[cfg(test)]
mod tests {
    use oxc_allocator::Allocator;
    use oxc_ast::Comment;
    use oxc_diagnostics::OxcDiagnostic;
    use oxc_parser::Source;
    use oxc_semantic::{Semantic, SemanticBuilder};
    use oxc_span::{SourceType, Span};

    use crate::disable_directives::{
        DirectivePrefix, DisabledRule, RuleCommentRule, RuleCommentType,
    };
    use crate::fixer::{Fixer, Message, PossibleFixes};

    use super::{DisableDirectives, DisableDirectivesBuilder};

    fn process_source<'a>(allocator: &'a Allocator, source_text: &str) -> Semantic<'a> {
        let source_type = SourceType::default();
        let parser_ret = Source::from_str(source_text, source_type, allocator).parse();
        assert!(parser_ret.diagnostics.is_empty());
        let semantic_ret = SemanticBuilder::new_linter().build(allocator.alloc(parser_ret.program));
        semantic_ret.semantic
    }

    #[test]
    fn test_fix_unused_disable_directives_inline() {
        for prefix in ["eslint", "oxlint"] {
            for line_terminator in ["", "\n", "\r\n", "\r", "\u{2028}", "\u{2029}"] {
                let source_text = format!(
                    "function f() {{ return/* {prefix}-disable no-debugger{line_terminator}*/42; }}"
                );
                let allocator = Allocator::default();
                let semantic = process_source(&allocator, &source_text);
                let directives =
                    DisableDirectivesBuilder::new().build(&source_text, semantic.comments());
                let unused_comments = directives.collect_unused_disable_comments();
                let fix = unused_comments[0].create_fix(&source_text);
                let messages = vec![Message::new(
                    OxcDiagnostic::warn("Unused directive"),
                    PossibleFixes::Single(fix),
                )];
                let result = Fixer::new(&source_text, messages, Some(SourceType::default())).fix();
                let separator = if line_terminator.is_empty() { " " } else { line_terminator };
                assert_eq!(result.fixed_code, format!("function f() {{ return{separator}42; }}"));
                assert_eq!(result.messages, []);
            }
        }
    }

    /// Replicates the `compute_comment_fix_span` logic for use in tests.
    fn comment_fix_span(comment: &Comment, source_text: &str) -> Span {
        DisableDirectivesBuilder::compute_comment_fix_span(comment, source_text)
    }

    fn directive_prefix_for_comment(comment: &Comment, source_text: &str) -> DirectivePrefix {
        let text = comment.content_span().source_text(source_text).trim_start();
        if text.starts_with("oxlint-") { DirectivePrefix::Oxlint } else { DirectivePrefix::Eslint }
    }

    fn test_directives(
        create_source_text: impl Fn(&str) -> String,
        test: impl Fn(&str, &[Comment], DisableDirectives),
    ) {
        let allocator = Allocator::default();
        for prefix in ["eslint", "oxlint"] {
            let source_text = create_source_text(prefix);
            let semantic = process_source(&allocator, &source_text);
            let comments = semantic.comments();
            let directives =
                DisableDirectivesBuilder::new().build(semantic.source_text(), comments);
            test(semantic.source_text(), comments, directives);
        }
    }

    fn test_directive_span(source_text: &str, expected_start: u32, expected_stop: u32) {
        let allocator = Allocator::default();
        let semantic = process_source(&allocator, source_text);
        let directives =
            DisableDirectivesBuilder::new().build(semantic.source_text(), semantic.comments());
        let interval = &directives.intervals.intervals[0];

        assert_eq!(interval.start, expected_start);
        assert_eq!(interval.stop, expected_stop);
    }

    #[expect(clippy::cast_possible_truncation)] // for `as u32`
    fn test_directive(directive: &str, expected_rules: &[&str]) {
        let source_text =
            if directive.contains("-disable-line") && !directive.contains("-disable-next-line") {
                format!("debugger; {directive}")
            } else {
                format!("{directive}\ndebugger;")
            };

        let allocator = Allocator::default();
        let semantic = process_source(&allocator, &source_text);
        let comments = semantic.comments();
        let directives = DisableDirectivesBuilder::new().build(semantic.source_text(), comments);

        let rule_names = match &directives.disable_rule_comments()[0].r#type {
            RuleCommentType::All => Vec::new(),
            RuleCommentType::Single(rules) => {
                rules.iter().map(|rule| rule.rule_name.as_str()).collect()
            }
        };
        assert_eq!(rule_names, expected_rules);

        let debugger_span = Span::sized(source_text.rfind("debugger").unwrap() as u32, 8);
        for rule in expected_rules {
            assert!(directives.contains(rule, debugger_span), "{directive} should disable {rule}");
            if let Some((_, rule_without_plugin)) = rule.rsplit_once('/') {
                assert!(
                    directives.contains(rule_without_plugin, debugger_span),
                    "{directive} should disable {rule_without_plugin}"
                );
            }
        }
    }

    #[test]
    fn unused_enable_all() {
        test_directives(
            |prefix| {
                format!(
                    r"
                    console.log();
                    /* {prefix}-enable */
                    console.log();
                    "
                )
            },
            |_source_text, comments, directives| {
                let unused = directives.unused_enable_comments();

                assert_eq!(unused.len(), 1);

                let (_unused_prefix, unused_rule_name, unused_span) = unused.first().unwrap();
                let comment_span = comments.first().unwrap().content_span();
                assert_eq!(unused_rule_name.as_deref(), None);
                assert_eq!(*unused_span, comment_span);
            },
        );
    }

    #[test]
    fn unused_enable_rules() {
        test_directives(
            |prefix| {
                format!(
                    r"
                    console.log();
                    /* {prefix}-enable no-debugger, no-console */
                    console.log();
                    "
                )
            },
            |_source_text, comments, directives| {
                let unused = directives.unused_enable_comments();

                assert_eq!(unused.len(), 2);

                let (
                    _unused_prefix_no_debugger,
                    unused_rule_name_no_debugger,
                    unused_span_no_debugger,
                ) = unused.first().unwrap();
                assert_eq!(unused_rule_name_no_debugger.as_deref(), Some("no-debugger"));
                assert_eq!(
                    *unused_span_no_debugger,
                    Span::sized(comments[0].content_span().start + 15, 11)
                );

                let (
                    _unused_prefix_no_console,
                    unused_rule_name_no_console,
                    unused_span_no_console,
                ) = unused.last().unwrap();
                assert_eq!(unused_rule_name_no_console.as_deref(), Some("no-console"));
                assert_eq!(
                    *unused_span_no_console,
                    Span::sized(comments[0].content_span().start + 28, 10)
                );
            },
        );
    }

    #[test]
    fn no_unused_enable() {
        test_directives(
            |prefix| {
                format!(
                    r"
                    /* {prefix}-disable no-console */
                    console.log();
                    /* {prefix}-enable no-console */
                    console.log();
                    "
                )
            },
            |_source_text, _, directives| {
                // no mark unused

                let unused = directives.unused_enable_comments();

                assert_eq!(unused, []);
            },
        );
    }

    #[test]
    #[expect(clippy::cast_possible_truncation)]
    fn only_configured_prefixes_are_recognized() {
        let allocator = Allocator::default();
        let source_text = r"
            /* eslint-disable no-console */
            console.log('eslint');
            /* oxlint-disable no-debugger */
            debugger;
            /* eslint-enable no-console */
            /* oxlint-enable no-debugger */
        ";
        let semantic = process_source(&allocator, source_text);
        let directives = DisableDirectivesBuilder::new()
            .with_respect_eslint_disable_directives(false)
            .build(semantic.source_text(), semantic.comments());

        let console_start = source_text.find("console.log").unwrap() as u32;
        let debugger_start = source_text.find("debugger;").unwrap() as u32;

        assert!(!directives.contains("no-console", Span::sized(console_start, 11)));
        assert!(directives.contains("no-debugger", Span::sized(debugger_start, 8)));
        assert_eq!(directives.unused_enable_comments(), []);
    }

    #[test]
    fn unused_disable_all() {
        test_directives(
            |prefix| {
                format!(
                    r"
                    /* {prefix}-disable */
                    console.log();
                    "
                )
            },
            |source_text, comments, directives| {
                let unused = directives.collect_unused_disable_comments();

                assert_eq!(unused.len(), 1);

                let comment = unused.first().unwrap();
                let outer_span = comments.first().unwrap().span;

                // Diagnostic span must be the original comment outer span (no line extension).
                assert_eq!(
                    comment.span, outer_span,
                    "diagnostic span must be the original comment span"
                );

                // Fix span must extend to cover the whole line when the comment is alone on it.
                let line_has_only_comment = source_text[..outer_span.start as usize]
                    .rsplit_once('\n')
                    .is_none_or(|(_, before)| before.trim().is_empty());
                if line_has_only_comment {
                    assert!(
                        comment.fix_span.start < outer_span.start
                            || comment.fix_span.end > outer_span.end,
                        "fix span should extend beyond the comment when alone on a line"
                    );
                }

                assert_eq!(comment.r#type, RuleCommentType::All);
            },
        );
    }

    #[test]
    fn unused_disable_rules() {
        test_directives(
            |prefix| {
                format!(
                    r"
                    /* {prefix}-disable no-debugger, no-console */
                    for (let i = 0; i < 10; i++) {{ const x = 0; }}
                    "
                )
            },
            |source_text, comments, directives| {
                let unused = directives.collect_unused_disable_comments();

                assert_eq!(unused.len(), 1);

                let comment = unused.first().unwrap();
                let outer_span = comments.first().unwrap().span;

                // Diagnostic span must be the original comment outer span (no line extension).
                assert_eq!(
                    comment.span, outer_span,
                    "diagnostic span must be the original comment span"
                );

                // Fix span must extend to cover the whole line when the comment is alone on it.
                let line_has_only_comment = source_text[..outer_span.start as usize]
                    .rsplit_once('\n')
                    .is_none_or(|(_, before)| before.trim().is_empty());
                if line_has_only_comment {
                    assert!(
                        comment.fix_span.start < outer_span.start
                            || comment.fix_span.end > outer_span.end,
                        "fix span should extend beyond the comment when alone on a line"
                    );
                }

                assert_eq!(comment.r#type, RuleCommentType::All);
            },
        );

        test_directives(
            |prefix| {
                format!(
                    "// {prefix}-disable-next-line no-debugger, no-alert, no-console\ndebugger;"
                )
            },
            |source, _, directives| {
                let start = u32::try_from(source.find("debugger;").unwrap()).unwrap();
                assert!(directives.contains("no-debugger", Span::sized(start, 8)));
                let unused = directives.collect_unused_disable_comments();
                assert_eq!(unused.len(), 1);
                let RuleCommentType::Single(rules) = &unused[0].r#type else { panic!() };
                assert_eq!(
                    rules.iter().map(|rule| rule.rule_name.as_str()).collect::<Vec<_>>(),
                    ["no-console", "no-alert"]
                );
            },
        );
    }

    #[test]
    fn no_unused_disable() {
        test_directives(
            |prefix| {
                format!(
                    r"
                    /* {prefix}-disable no-console */
                    console.log();
                    /* {prefix}-disable no-debugger */
                    debugger;
                    "
                )
            },
            |source_text, comments, directives| {
                // Mark each directive as used by constructing the matching `DisabledRule` with the
                // correct spans (same as what `build_impl` stores).
                let fix_span_0 = comment_fix_span(&comments[0], source_text);
                let fix_span_1 = comment_fix_span(&comments[1], source_text);

                directives.mark_disable_directive_used(DisabledRule::Single {
                    directive_prefix: directive_prefix_for_comment(&comments[0], source_text),
                    rule_name: "no-console".to_string(),
                    name_span: Span::sized(comments[0].content_span().start + 16, 10),
                    comment_span: comments[0].span,
                    fix_span: fix_span_0,
                    is_next_line: false,
                });
                directives.mark_disable_directive_used(DisabledRule::Single {
                    directive_prefix: directive_prefix_for_comment(&comments[1], source_text),
                    rule_name: "no-debugger".to_string(),
                    name_span: Span::sized(comments[1].content_span().start + 16, 11),
                    comment_span: comments[1].span,
                    fix_span: fix_span_1,
                    is_next_line: false,
                });

                assert_eq!(directives.collect_unused_disable_comments(), []);
            },
        );
    }

    #[test]
    fn line_directives_respect_javascript_line_terminators() {
        for newline in ["\n", "\r\n", "\r", "\u{2028}", "\u{2029}"] {
            test_directives(
                |prefix| {
                    format!(
                        "// {prefix}-disable-next-line no-debugger{newline}debugger;{newline}debugger;{newline}debugger; // {prefix}-disable-line no-debugger"
                    )
                },
                |source, _, directives| {
                    let mut statements = source
                        .match_indices("debugger;")
                        .map(|(start, _)| Span::sized(u32::try_from(start).unwrap(), 9));
                    for expected in [true, false, true] {
                        assert_eq!(
                            directives.contains("no-debugger", statements.next().unwrap()),
                            expected,
                            "{source:?}"
                        );
                    }
                    assert_eq!(directives.collect_unused_disable_comments(), []);
                },
            );
            test_directives(
                |prefix| {
                    format!(
                        "foo();{newline}// {prefix}-disable-next-line no-debugger{newline}{newline}debugger;"
                    )
                },
                |source, _, directives| {
                    let debugger =
                        Span::sized(u32::try_from(source.rfind("debugger;").unwrap()).unwrap(), 9);
                    assert!(!directives.contains("no-debugger", debugger));
                    let unused = directives.collect_unused_disable_comments();
                    assert_eq!(unused.len(), 1);
                    assert_eq!(
                        apply_delete(source, unused[0].fix_span),
                        format!("foo();{newline}{newline}debugger;")
                    );
                },
            );
        }
    }

    #[test]
    fn next_line_span_of_line_comment() {
        test_directive_span("// eslint-disable-next-line max-params", 38, 38);
        test_directive_span("// eslint-disable-next-line max-params\n", 38, 39);
        test_directive_span("// eslint-disable-next-line max-params\r\n", 38, 40);
        test_directive_span("// eslint-disable-next-line max-params    \n", 42, 43);
        test_directive_span("// eslint-disable-next-line max-params    \r\n", 42, 44);
        test_directive_span("// eslint-disable-next-line max-params    \n ABC", 42, 47);
        test_directive_span("// eslint-disable-next-line max-params    \r\n ABC", 42, 48);
        test_directive_span("// eslint-disable-next-line max-params    \n ABC \n", 42, 48);
        test_directive_span("// eslint-disable-next-line max-params    \r\n ABC \r\n", 42, 49);
    }

    /// A block disable applies from the start of its own comment (delimiters
    /// included), like ESLint, so a rule reporting inside the comment
    /// (e.g. `eslint-comments/no-restricted-disable` at the rule name) is
    /// suppressed and the directive is not reported as unused.
    /// <https://github.com/oxc-project/oxc/issues/31572>
    #[expect(clippy::cast_possible_truncation)] // for `as u32`
    #[test]
    fn disable_applies_from_the_start_of_its_own_comment() {
        test_directives(
            |prefix| {
                format!(
                    "{prefix}(); /* {prefix}-disable no-console, no-debugger -- justification */\nconsole.log();"
                )
            },
            |source_text, comments, directives| {
                let interval = &directives.intervals.intervals[0];
                assert_eq!(interval.start, comments[0].span.start);
                assert_eq!(interval.stop, source_text.len() as u32);

                for rule_name in ["no-console", "no-debugger"] {
                    // The rule name span inside the comment is covered.
                    let name_span = Span::sized(
                        source_text.find(rule_name).unwrap() as u32,
                        rule_name.len() as u32,
                    );
                    assert!(directives.contains(rule_name, name_span));

                    // The whole comment span is covered.
                    assert!(directives.contains(rule_name, comments[0].span));
                }

                // Code after the comment is still covered, code before it is not.
                let before = Span::sized(0, comments[0].span.start);
                assert!(!directives.contains("no-console", before));
                let after = Span::sized(source_text.find("console.log").unwrap() as u32, 11);
                assert!(directives.contains("no-console", after));

                // Suppressing the report inside the comment marks the directive as used.
                assert_eq!(directives.collect_unused_disable_comments(), []);
            },
        );
    }

    /// A bare `eslint-disable` keeps its anchor at the end of the comment:
    /// rules that report bare disable comments (upstream
    /// `unicorn/no-abusive-eslint-disable` and `eslint-comments` rules report
    /// them at `column: -1` because ESLint would otherwise ignore the report)
    /// must keep being reported when ported to oxlint.
    #[expect(clippy::cast_possible_truncation)] // for `as u32`
    #[test]
    fn bare_disable_keeps_anchor_after_the_comment() {
        test_directives(
            |prefix| format!("{prefix}(); /* {prefix}-disable */\nconsole.log();"),
            |source_text, comments, directives| {
                let interval = &directives.intervals.intervals[0];
                assert_eq!(interval.start, comments[0].content_span().end);
                assert_eq!(interval.stop, source_text.len() as u32);

                // A diagnostic inside the bare disable comment is not suppressed,
                // so rules like `unicorn/no-abusive-eslint-disable` keep working.
                assert!(!directives.contains("no-console", comments[0].content_span()));

                // Code after the comment is covered, code before it is not.
                let before = Span::sized(0, comments[0].span.start);
                assert!(!directives.contains("no-console", before));
                let after = Span::sized(source_text.find("console.log").unwrap() as u32, 11);
                assert!(directives.contains("no-console", after));

                assert_eq!(directives.collect_unused_disable_comments(), []);
            },
        );
    }

    #[expect(clippy::cast_possible_truncation)] // for `as u32`
    #[test]
    fn disable_with_enable_covers_the_disable_comment() {
        test_directives(
            |prefix| {
                format!(
                    "/* {prefix}-disable no-console */\nconsole.log();\n/* {prefix}-enable no-console */\nconsole.log();"
                )
            },
            |source_text, comments, directives| {
                // Interval spans from the start of the disable comment to the
                // start of the enable comment.
                let interval = &directives.intervals.intervals[0];
                assert_eq!(interval.start, comments[0].span.start);
                assert_eq!(interval.stop, comments[1].span.start);

                assert!(directives.contains("no-console", comments[0].span));
                assert!(directives.contains(
                    "no-console",
                    Span::sized(source_text.find("console.log").unwrap() as u32, 11)
                ));
                // Neither the enable comment nor code after it is covered.
                assert!(!directives.contains("no-console", comments[1].span));
                let after_enable = source_text.rfind("console.log").unwrap() as u32;
                assert!(!directives.contains("no-console", Span::sized(after_enable, 11)));
            },
        );
    }

    #[test]
    fn directive_rule_lists_parse_rules_and_descriptions() {
        let cases: &[(&str, &[&str])] = &[
            ("// oxlint-disable-next-line no-debugger", &["no-debugger"]),
            ("// eslint-disable-next-line no-debugger", &["no-debugger"]),
            (
                "// oxlint-disable-next-line no-debugger,no-unused-vars",
                &["no-debugger", "no-unused-vars"],
            ),
            (
                "// oxlint-disable-next-line no-debugger, no-unused-vars",
                &["no-debugger", "no-unused-vars"],
            ),
            (
                "// oxlint-disable-next-line no-debugger no-unused-vars",
                &["no-debugger", "no-unused-vars"],
            ),
            (
                "// oxlint-disable-next-line no-debugger  no-unused-vars -- description",
                &["no-debugger", "no-unused-vars"],
            ),
            (
                "// oxlint-disable-next-line no-debugger no-unused-vars -- description",
                &["no-debugger", "no-unused-vars"],
            ),
            ("// oxlint-disable-next-line no-debugger-- description", &["no-debugger"]),
            (
                "// oxlint-disable-next-line typescript/unbound-method - bound later",
                &["typescript/unbound-method"],
            ),
            (
                "// eslint-disable-next-line no-bitwise no-implicit-coercion -- intentional",
                &["no-bitwise", "no-implicit-coercion"],
            ),
            (
                "// oxlint-disable-next-line @typescript-eslint/no-unused-vars",
                &["@typescript-eslint/no-unused-vars"],
            ),
            (
                "// oxlint-disable-next-line typescript-eslint/no-unused-vars",
                &["typescript-eslint/no-unused-vars"],
            ),
            (
                "// oxlint-disable-next-line @scope/plugin/rule-name no-debugger -- description",
                &["@scope/plugin/rule-name", "no-debugger"],
            ),
        ];

        for (directive, expected_rules) in cases {
            test_directive(directive, expected_rules);
        }
    }

    #[test]
    #[expect(clippy::cast_possible_truncation)] // for `as u32`
    fn unused_disable_fix_handles_whitespace_separated_rule_names() {
        let source_text = concat!(
            "// eslint-disable-next-line no-bitwise no-implicit-coercion - intentional\n",
            "const x = 1;\n",
        );
        let allocator = Allocator::default();
        let semantic = process_source(&allocator, source_text);
        let directives =
            DisableDirectivesBuilder::new().build(semantic.source_text(), semantic.comments());

        let x_span = Span::sized(source_text.find("const x").unwrap() as u32, 5);
        assert!(directives.contains("no-bitwise", x_span));

        let unused = directives.collect_unused_disable_comments();
        assert_eq!(unused.len(), 1);

        let RuleCommentType::Single(rules) = &unused[0].r#type else {
            panic!("expected only the unused rule to be reported");
        };
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].rule_name, "no-implicit-coercion");

        let fix = rules[0].create_fix(source_text, unused[0].span);
        assert_eq!(
            apply_delete(source_text, fix.span),
            concat!("// eslint-disable-next-line no-bitwise - intentional\n", "const x = 1;\n",)
        );
    }

    #[test]
    #[expect(clippy::cast_possible_truncation)] // for `as u32`
    fn test_rule_comment_rule_create_fix() {
        let source_text = "// eslint-disable-next-line max-params, no-console, no-debugger";
        // comment_span now represents the fix span (outer span including `//`, whole line if alone).
        // Since this string has no newline, the fix span = outer span = Span::new(0, len).
        let comment_span = Span::new(0, source_text.len() as u32);

        let max_params_fix = RuleCommentRule {
            directive_prefix: DirectivePrefix::Eslint,
            rule_name: "max-params".to_string(),
            name_span: Span::sized(28, 10),
        }
        .create_fix(source_text, comment_span);

        assert_eq!(&source_text[28..38], "max-params");
        assert_eq!(max_params_fix.span, Span::sized(28, 12)); // max-params is 10 + 1 for the comma + 1 for the space
        assert_eq!(
            apply_delete(source_text, max_params_fix.span),
            "// eslint-disable-next-line no-console, no-debugger"
        );

        let no_console_fix = RuleCommentRule {
            directive_prefix: DirectivePrefix::Eslint,
            rule_name: "no-console".to_string(),
            name_span: Span::sized(40, 10),
        }
        .create_fix(source_text, comment_span);

        assert_eq!(&source_text[40..50], "no-console");
        assert_eq!(no_console_fix.span, Span::sized(38, 12)); // no-console is 10 + 2 for the comma before and the space

        let no_debugger_fix = RuleCommentRule {
            directive_prefix: DirectivePrefix::Eslint,
            rule_name: "no-debugger".to_string(),
            name_span: Span::sized(52, 11),
        }
        .create_fix(source_text, comment_span);

        assert_eq!(&source_text[52..63], "no-debugger");
        assert_eq!(no_debugger_fix.span, Span::sized(50, 13)); // no-debugger is 11 + 2 for the comma before and the space

        let source_text = "// eslint-disable-next-line no-bitwise no-implicit-coercion";
        let comment_span = Span::new(0, source_text.len() as u32);
        let no_bitwise_start = source_text.find("no-bitwise").unwrap() as u32;
        let no_bitwise_end = no_bitwise_start + "no-bitwise".len() as u32;
        let no_implicit_start = source_text.find("no-implicit-coercion").unwrap() as u32;
        let no_implicit_end = no_implicit_start + "no-implicit-coercion".len() as u32;

        let no_bitwise_fix = RuleCommentRule {
            directive_prefix: DirectivePrefix::Eslint,
            rule_name: "no-bitwise".to_string(),
            name_span: Span::new(no_bitwise_start, no_bitwise_end),
        }
        .create_fix(source_text, comment_span);

        assert_eq!(no_bitwise_fix.span, Span::new(no_bitwise_start, no_implicit_start));
        assert_eq!(
            apply_delete(source_text, no_bitwise_fix.span),
            "// eslint-disable-next-line no-implicit-coercion"
        );

        let no_implicit_fix = RuleCommentRule {
            directive_prefix: DirectivePrefix::Eslint,
            rule_name: "no-implicit-coercion".to_string(),
            name_span: Span::new(no_implicit_start, no_implicit_end),
        }
        .create_fix(source_text, comment_span);

        assert_eq!(no_implicit_fix.span, Span::new(no_bitwise_end, no_implicit_end));
        assert_eq!(
            apply_delete(source_text, no_implicit_fix.span),
            "// eslint-disable-next-line no-bitwise"
        );
    }

    #[test]
    fn partial_unused_fix_preserves_line_terminators() {
        for newline in ["\n", "\r\n", "\r", "\u{2028}", "\u{2029}"] {
            for comma in ["", ","] {
                for (first, second) in [("no-alert", "no-debugger"), ("no-debugger", "no-alert")] {
                    test_directives(
                        |prefix| {
                            format!(
                                "function f() {{ return/* {prefix}-disable {first}{comma}{newline} {second} */42; }} debugger;"
                            )
                        },
                        |source, _, directives| {
                            let start = u32::try_from(source.rfind("debugger;").unwrap()).unwrap();
                            assert!(directives.contains("no-debugger", Span::sized(start, 9)));
                            let unused = directives.collect_unused_disable_comments();
                            let RuleCommentType::Single(rules) = &unused[0].r#type else {
                                panic!()
                            };
                            let fix = rules[0].create_fix(source, unused[0].span);
                            assert_eq!(fix.content, newline);
                            let messages = vec![Message::new(
                                OxcDiagnostic::warn("Unused directive"),
                                PossibleFixes::Single(fix),
                            )];
                            let result =
                                Fixer::new(source, messages, Some(SourceType::default())).fix();
                            assert!(!result.fixed_code.contains("no-alert"));
                            assert!(result.fixed_code.contains("no-debugger"));
                            assert!(result.fixed_code.contains(newline));
                        },
                    );
                }
            }
        }
    }

    #[test]
    fn partial_unused_fix_preserves_other_rules_and_descriptions() {
        use cow_utils::CowUtils;

        for (list, expected) in [
            ("no-alert -typo no-debugger", "-typo no-debugger"),
            ("no-alert */ no-debugger", "*/ no-debugger"),
            ("no-debugger oxlint-disable no-alert", "no-debugger oxlint-disable"),
            ("no-debugger no-alert - reason", "no-debugger - reason"),
            ("no-debugger no-alert -- reason", "no-debugger -- reason"),
        ] {
            test_directives(
                |prefix| format!("// {prefix}-disable-next-line {list}\ndebugger;"),
                |source, _, directives| {
                    let start = u32::try_from(source.rfind("debugger;").unwrap()).unwrap();
                    assert!(directives.contains("no-debugger", Span::sized(start, 9)));
                    let unused = directives.collect_unused_disable_comments();
                    let RuleCommentType::Single(rules) = &unused[0].r#type else { panic!() };
                    let rule = rules.iter().find(|rule| rule.rule_name == "no-alert").unwrap();
                    let fix = rule.create_fix(source, unused[0].span);
                    assert_eq!(apply_delete(source, fix.span), source.cow_replace(list, expected));
                },
            );
        }
    }

    #[test]
    #[should_panic(
        expected = "A `RuleCommentRule` should have another rule in the same directive, because only one rule should be RuleCommentType::All"
    )]
    #[expect(clippy::cast_possible_truncation)] // for `as u32`
    fn test_rule_comment_rule_create_fix_panic() {
        // This test is expected to panic because it is a standalone rule.
        // Standalone rules should be `RuleCommentType::All`.
        let source_text = "// eslint-disable-next-line max-params";
        let comment_span = Span::new(0, source_text.len() as u32);

        RuleCommentRule {
            directive_prefix: DirectivePrefix::Eslint,
            rule_name: "max-params".to_string(),
            name_span: Span::sized(28, 10),
        }
        .create_fix(source_text, comment_span);
    }

    #[test]
    fn plugin_point_diagnostics_at_directive_boundaries() {
        for source in [
            "debugger; // oxlint-disable-line local/rule",
            "// oxlint-disable-next-line local/rule\ndebugger;\n",
            "/* oxlint-disable local/rule */\ndebugger;",
        ] {
            let allocator = Allocator::default();
            let semantic = process_source(&allocator, source);
            let directives = DisableDirectivesBuilder::new().build(source, semantic.comments());
            let start = u32::try_from(source.find("debugger;").unwrap()).unwrap();
            for point in [start, start + 9] {
                assert!(!directives.contains("other/rule", Span::empty(point)));
                assert!(directives.contains("local/rule", Span::empty(point)), "{source}");
            }
            assert_eq!(directives.collect_unused_disable_comments(), []);
        }
    }

    #[test]
    fn test_disable_next_line_should_not_disable_large_span_diagnostics() {
        // This test demonstrates that eslint-disable-next-line should NOT suppress
        // diagnostics for larger constructs (like functions) that contain the disabled line.
        // It should only suppress diagnostics that START on the disabled line.
        let source_text = r"
function test() {
    // eslint-disable-next-line
    console.log('this line is disabled');
    console.warn('this line is not disabled');
}
";
        let allocator = Allocator::default();
        let semantic = process_source(&allocator, source_text);
        let directives =
            DisableDirectivesBuilder::new().build(semantic.source_text(), semantic.comments());

        // The function spans from line 2 to line 6 (positions 1 to 138)
        let function_span = Span::new(1, 138);

        // The diagnostic for the entire function should NOT be suppressed
        // even though it contains a disable-next-line directive
        assert!(
            !directives.contains("max-lines-per-function", function_span),
            "eslint-disable-next-line should not suppress diagnostics for the entire function"
        );

        // A diagnostic that starts on the disabled line (line 4) SHOULD be suppressed
        // The first console.log on line 4 starts at position 59
        let first_console_log_span = Span::new(55, 66);
        assert_eq!(first_console_log_span.source_text(source_text), "console.log");
        assert!(
            directives.contains("no-console", first_console_log_span),
            "eslint-disable-next-line should suppress diagnostics on the next line"
        );

        // A diagnostic that starts on a non-disabled line (line 5) should NOT be suppressed
        // The second console.log on line 5 starts at position 102
        let second_console_log_span = Span::new(97, 109);
        assert_eq!(second_console_log_span.source_text(source_text), "console.warn");
        assert!(
            !directives.contains("no-console", second_console_log_span),
            "eslint-disable-next-line should NOT suppress diagnostics on lines after the next line"
        );
    }

    /// Helper: apply a `Fix::delete` on `span` to `source_text` and return the resulting string.
    fn apply_delete(source_text: &str, span: Span) -> String {
        let start = span.start as usize;
        let end = span.end as usize;
        format!("{}{}", &source_text[..start], &source_text[end..])
    }

    #[test]
    fn fix_span_line_comment_alone_on_line() {
        // A `// eslint-disable` on its own line.
        // - diagnostic `span` = outer comment span (no line extension)
        // - `fix_span` = the whole line (including the newline)
        let source_text = "const x = 1;\n// eslint-disable no-console\nconsole.log(x);\n";
        let allocator = Allocator::default();
        let semantic = process_source(&allocator, source_text);
        let directives =
            DisableDirectivesBuilder::new().build(semantic.source_text(), semantic.comments());

        let unused = directives.collect_unused_disable_comments();
        assert_eq!(unused.len(), 1);

        // span must be the outer comment span only (no line extension).
        let comment_outer_span = semantic.comments()[0].span;
        assert_eq!(
            unused[0].span, comment_outer_span,
            "diagnostic span must be the outer comment span"
        );

        // fix_span must delete the whole line.
        let result = apply_delete(source_text, unused[0].fix_span);
        assert_eq!(result, "const x = 1;\nconsole.log(x);\n");
    }

    #[test]
    fn fix_span_block_comment_alone_on_line() {
        // A `/* eslint-disable */` on its own line.
        // - diagnostic `span` = outer comment span (no line extension)
        // - `fix_span` = the whole line (including the newline)
        let source_text = "const x = 1;\n/* eslint-disable no-console */\nconsole.log(x);\n";
        let allocator = Allocator::default();
        let semantic = process_source(&allocator, source_text);
        let directives =
            DisableDirectivesBuilder::new().build(semantic.source_text(), semantic.comments());

        let unused = directives.collect_unused_disable_comments();
        assert_eq!(unused.len(), 1);

        // span must be the outer comment span only.
        let comment_outer_span = semantic.comments()[0].span;
        assert_eq!(
            unused[0].span, comment_outer_span,
            "diagnostic span must be the outer comment span"
        );

        // fix_span must delete the whole line.
        let result = apply_delete(source_text, unused[0].fix_span);
        assert_eq!(result, "const x = 1;\nconsole.log(x);\n");
    }

    #[test]
    fn fix_span_comment_on_line_with_code() {
        // An `eslint-disable-line` style comment after code.
        // Both `span` and `fix_span` should cover just the comment (no line extension since
        // there is code before it on the same line).
        let source_text = "const x = 1; // eslint-disable-line no-unused-vars\n";
        let allocator = Allocator::default();
        let semantic = process_source(&allocator, source_text);
        let directives =
            DisableDirectivesBuilder::new().build(semantic.source_text(), semantic.comments());

        let unused = directives.collect_unused_disable_comments();
        assert_eq!(unused.len(), 1);

        // fix_span deletes only the comment; code on the same line is preserved.
        let result = apply_delete(source_text, unused[0].fix_span);
        assert!(result.contains("const x = 1;"), "code on the line must not be removed");
        assert!(!result.contains("eslint-disable"), "directive must be removed");
        // Must not leave `//` behind.
        assert!(!result.contains("//"), "must not leave an empty `//` behind");
    }

    #[test]
    fn fix_span_indented_line_comment() {
        // An indented directive on its own line.
        // - `span` = outer comment span (no indentation)
        // - `fix_span` = whole line including indentation and newline
        let source_text =
            "function f() {\n    // eslint-disable-next-line no-console\n    console.log();\n}\n";
        let allocator = Allocator::default();
        let semantic = process_source(&allocator, source_text);
        let directives =
            DisableDirectivesBuilder::new().build(semantic.source_text(), semantic.comments());

        let unused = directives.collect_unused_disable_comments();
        assert_eq!(unused.len(), 1);

        // span must be the outer comment span (starts at `//`, not at the indentation).
        let comment_outer_span = semantic.comments()[0].span;
        assert_eq!(
            unused[0].span, comment_outer_span,
            "diagnostic span must be the outer comment span"
        );

        // fix_span must delete the whole line (including the 4-space indentation).
        let result = apply_delete(source_text, unused[0].fix_span);
        assert_eq!(result, "function f() {\n    console.log();\n}\n");
    }

    #[test]
    fn directive_rule_name_is_matched_on_full_rule_name_not_substring() {
        // Regression test: a directive for an unrelated plugin rule whose name happens
        // to contain an oxlint rule name as a substring (e.g. `canonical/no-re-export`
        // vs the oxlint `export` rule) must NOT suppress the oxlint rule.
        let source_text = r"
            // eslint-disable-next-line canonical/no-re-export
            export * from './foo';
        ";
        let allocator = Allocator::default();
        let semantic = process_source(&allocator, source_text);
        let directives =
            DisableDirectivesBuilder::new().build(semantic.source_text(), semantic.comments());

        #[expect(clippy::cast_possible_truncation)]
        let export_start = source_text.find("export *").unwrap() as u32;
        let export_span = Span::sized(export_start, 21);
        assert!(
            !directives.contains("export", export_span),
            "`canonical/no-re-export` directive must not suppress the `export` rule"
        );

        // But a directive that names the rule exactly (with or without a plugin prefix)
        // still matches.
        let source_text_exact = r"
            // eslint-disable-next-line import/export
            export * from './foo';
        ";
        let semantic = process_source(&allocator, source_text_exact);
        let directives =
            DisableDirectivesBuilder::new().build(semantic.source_text(), semantic.comments());
        #[expect(clippy::cast_possible_truncation)]
        let export_start = source_text_exact.find("export *").unwrap() as u32;
        let export_span = Span::sized(export_start, 21);
        assert!(
            directives.contains("export", export_span),
            "`import/export` directive must suppress the `export` rule"
        );
    }
}
