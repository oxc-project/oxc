/**
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */
use oxc_ast::ast::Comment;
use oxc_diagnostics::Diagnostics;

use crate::diagnostics;

#[derive(Debug, Clone, Copy)]
pub enum SuppressionSource {
    Eslint,
    Flow,
}

/// Captures the start and end range of a pair of eslint-disable ... eslint-enable comments.
/// In the case of a CommentLine or a relevant Flow suppression, both the disable and enable
/// point to the same comment.
///
/// The enable comment can be missing in the case where only a disable block is present,
/// ie the rest of the file has potential React violations.
#[derive(Debug, Clone)]
pub struct SuppressionRange {
    pub disable_comment: Comment,
    pub enable_comment: Option<Comment>,
    pub source: SuppressionSource,
}

/// The comment's text without `//` or `/* */` delimiters, trimmed. Matches how
/// the former Babel front-end populated comment values.
fn comment_value<'s>(comment: &Comment, source_text: &'s str) -> &'s str {
    comment.content_span().source_text(source_text).trim()
}

/// Check if a comment value matches `eslint-disable-next-line <rule>` for any rule in `rule_names`.
fn matches_eslint_disable_next_line<S: AsRef<str>>(value: &str, rule_names: &[S]) -> bool {
    value
        .strip_prefix("eslint-disable-next-line ")
        .or_else(|| value.strip_prefix("oxlint-disable-next-line "))
        .is_some_and(|rest| rule_names.iter().any(|name| rest.starts_with(name.as_ref())))
}

/// Check if a comment value matches `eslint-disable <rule>` for any rule in `rule_names`.
fn matches_eslint_disable<S: AsRef<str>>(value: &str, rule_names: &[S]) -> bool {
    value
        .strip_prefix("eslint-disable ")
        .or_else(|| value.strip_prefix("oxlint-disable "))
        .is_some_and(|rest| rule_names.iter().any(|name| rest.starts_with(name.as_ref())))
}

/// Check if a comment value matches `eslint-enable <rule>` for any rule in `rule_names`.
fn matches_eslint_enable<S: AsRef<str>>(value: &str, rule_names: &[S]) -> bool {
    value
        .strip_prefix("eslint-enable ")
        .or_else(|| value.strip_prefix("oxlint-enable "))
        .is_some_and(|rest| rule_names.iter().any(|name| rest.starts_with(name.as_ref())))
}

/// Check if a comment value matches a Flow suppression pattern.
/// Matches: $FlowFixMe[react-rule, $FlowFixMe_xxx[react-rule,
///          $FlowExpectedError[react-rule, $FlowIssue[react-rule
fn matches_flow_suppression(value: &str) -> bool {
    // Find "$Flow" anywhere in the value
    let Some(idx) = value.find("$Flow") else {
        return false;
    };
    let after_dollar_flow = &value[idx + "$Flow".len()..];

    // Match FlowFixMe (with optional word chars), FlowExpectedError, or FlowIssue
    let after_kind = if let Some(rest) = after_dollar_flow.strip_prefix("FixMe") {
        // Skip "FixMe" + any word characters
        let word_end = rest.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(rest.len());
        &rest[word_end..]
    } else if let Some(rest) = after_dollar_flow.strip_prefix("ExpectedError") {
        rest
    } else if let Some(rest) = after_dollar_flow.strip_prefix("Issue") {
        rest
    } else {
        return false;
    };

    // Must be followed by "[react-rule"
    after_kind.starts_with("[react-rule")
}

/// Parse eslint-disable/enable and Flow suppression comments from program comments.
/// Equivalent to findProgramSuppressions in Suppression.ts
pub fn find_program_suppressions<S: AsRef<str>>(
    comments: &[Comment],
    source_text: &str,
    rule_names: &[S],
    flow_suppressions: bool,
) -> Vec<SuppressionRange> {
    if comments.is_empty() || (rule_names.is_empty() && !flow_suppressions) {
        return Vec::new();
    }

    let mut suppression_ranges: Vec<SuppressionRange> = Vec::new();
    let mut disable_comment: Option<&Comment> = None;
    let mut enable_comment: Option<&Comment> = None;
    let mut source: Option<SuppressionSource> = None;

    let rule_names = (!rule_names.is_empty()).then_some(rule_names);

    for comment in comments {
        let raw = comment.content_span().source_text(source_text);
        let raw_bytes = raw.as_bytes();

        // Fast-path skip comments that cannot match either ESLint/Oxlint or Flow suppressions.
        let may_match_flow = flow_suppressions
            && disable_comment.is_none()
            && memchr::memchr(b'$', raw_bytes).is_some();
        let may_match_eslint = rule_names.is_some()
            && raw_bytes
                .iter()
                .find(|b| !b.is_ascii_whitespace())
                .is_some_and(|&b| b == b'e' || b == b'o' || b >= 0x80);
        if !may_match_flow && !may_match_eslint {
            continue;
        }

        let value = raw.trim();

        // Check for eslint-disable-next-line (only if not already within a block)
        if may_match_eslint
            && disable_comment.is_none()
            && let Some(names) = rule_names
            && matches_eslint_disable_next_line(value, names)
        {
            disable_comment = Some(comment);
            enable_comment = Some(comment);
            source = Some(SuppressionSource::Eslint);
        }

        // Check for Flow suppression (only if not already within a block)
        if may_match_flow && disable_comment.is_none() && matches_flow_suppression(value) {
            disable_comment = Some(comment);
            enable_comment = Some(comment);
            source = Some(SuppressionSource::Flow);
        }

        if may_match_eslint && let Some(names) = rule_names {
            // Check for eslint-disable (block start)
            if matches_eslint_disable(value, names) {
                disable_comment = Some(comment);
                source = Some(SuppressionSource::Eslint);
            }

            // Check for eslint-enable (block end)
            if matches_eslint_enable(value, names)
                && matches!(source, Some(SuppressionSource::Eslint))
            {
                enable_comment = Some(comment);
            }
        }

        // If we have a complete suppression, push it
        if disable_comment.is_some() && source.is_some() {
            suppression_ranges.push(SuppressionRange {
                disable_comment: disable_comment.take().unwrap().clone(),
                enable_comment: enable_comment.take().cloned(),
                source: source.take().unwrap(),
            });
        }
    }

    suppression_ranges
}

/// Check if suppression ranges overlap with a function's source range.
/// A suppression affects a function if:
/// 1. The suppression is within the function's body
/// 2. The suppression wraps the function
pub fn filter_suppressions_that_affect_function(
    suppressions: &[SuppressionRange],
    fn_start: u32,
    fn_end: u32,
) -> Vec<&SuppressionRange> {
    let mut suppressions_in_scope = Vec::new();

    for suppression in suppressions {
        let disable_start = suppression.disable_comment.span.start;
        let enable_end = suppression.enable_comment.as_ref().map(|c| c.span.end);

        // The suppression is within the function
        if disable_start > fn_start && enable_end.is_none_or(|end| end < fn_end) {
            suppressions_in_scope.push(suppression);
        }

        // The suppression wraps the function
        if disable_start < fn_start && enable_end.is_none_or(|end| end > fn_end) {
            suppressions_in_scope.push(suppression);
        }
    }

    suppressions_in_scope
}

/// Convert suppression ranges to diagnostics.
pub fn suppressions_to_diagnostics(
    suppressions: &[&SuppressionRange],
    source_text: &str,
) -> Diagnostics {
    assert!(!suppressions.is_empty(), "Expected at least one suppression comment source range");

    let mut error = Diagnostics::new();

    for suppression in suppressions {
        let reason = match suppression.source {
            SuppressionSource::Eslint => {
                "React Compiler has skipped optimizing this component because one or more React ESLint rules were disabled"
            }
            SuppressionSource::Flow => {
                "React Compiler has skipped optimizing this component because one or more React rule violations were reported by Flow"
            }
        };

        let description = format!(
            "React Compiler only works when your components follow all the rules of React, disabling them may result in unexpected or incorrect behavior. Found suppression `{}`",
            comment_value(&suppression.disable_comment, source_text)
        );

        error.push(diagnostics::suppression(reason, description, suppression.disable_comment.span));
    }

    error
}
