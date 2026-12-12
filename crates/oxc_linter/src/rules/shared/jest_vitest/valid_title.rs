use itertools::Itertools;
use lazy_regex::{Regex, regex};
use rustc_hash::FxHashMap;
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{Argument, BinaryExpression, Expression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_semantic::AstNode;
use oxc_span::{GetSpan, Span};
use oxc_str::{CompactStr, JSChar, JSStr};

use crate::{
    context::LintContext,
    utils::{
        JestFnKind, JestGeneralFnKind, PossibleJestNode, is_string_raw_member_expression,
        parse_general_jest_fn_call,
    },
};

fn title_must_be_string_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Title must be a string")
        .with_help("Replace your title with a string")
        .with_label(span)
}

fn empty_title_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Should not have an empty title")
        .with_help("Write a meaningful title for your test")
        .with_label(span)
}

fn duplicate_prefix_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Should not have duplicate prefix")
        .with_help("The function name already has the prefix, try to remove the duplicate prefix")
        .with_label(span)
}

fn accidental_space_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Should not have leading or trailing spaces")
        .with_help("Remove the leading or trailing spaces")
        .with_label(span)
}

fn disallowed_word_diagnostic(word: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("{word} is not allowed in test title"))
        .with_help("It is included in the `disallowedWords` of your config file, try to remove it from your title")
        .with_label(span)
}

pub fn must_match_diagnostic(message: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message.to_string())
        .with_help("Make sure the title matches the `mustMatch` of your config file")
        .with_label(span)
}

pub fn must_not_match_diagnostic(message: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(message.to_string())
        .with_help("Make sure the title does not match the `mustNotMatch` of your config file")
        .with_label(span)
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TitleFlags {
    pub ignore_type_of_test_name: bool,
    pub ignore_type_of_describe_name: bool,
    pub allow_arguments: bool,
    pub ignore_spaces: bool,
}

#[derive(Debug, Default, Clone)]
pub struct ValidTitleConfig {
    /// Whether to ignore the type of the name passed to `test`.
    ignore_type_of_test_name: bool,
    /// Whether to ignore the type of the name passed to `describe`.
    ignore_type_of_describe_name: bool,
    /// Whether to allow arguments as titles.
    allow_arguments: bool,
    /// Matcher for disallowed words, which will not be allowed in titles.
    /// `None` when no disallowed words are configured.
    disallowed_words_reg: Option<Regex>,
    /// Whether to ignore leading and trailing spaces in titles.
    ignore_spaces: bool,
    /// Patterns for titles that must not match.
    must_not_match_patterns: FxHashMap<MatchKind, CompiledMatcherAndMessage>,
    /// Patterns for titles that must be matched for the title to be valid.
    must_match_patterns: FxHashMap<MatchKind, CompiledMatcherAndMessage>,
}

impl ValidTitleConfig {
    pub fn new(
        flags: TitleFlags,
        disallowed_words: &[CompactStr],
        must_match: Option<TitleMatcher>,
        must_not_match: Option<TitleMatcher>,
    ) -> Self {
        let disallowed_words_reg = (!disallowed_words.is_empty()).then(|| {
            let disallowed_words_pattern =
                disallowed_words.iter().map(|word| regex::escape(word)).join("|");
            Regex::new(&format!(r"(?iu)\b(?:{disallowed_words_pattern})\b"))
                .expect("escaped disallowed words should form a valid regex")
        });
        Self {
            ignore_type_of_test_name: flags.ignore_type_of_test_name,
            ignore_type_of_describe_name: flags.ignore_type_of_describe_name,
            allow_arguments: flags.allow_arguments,
            ignore_spaces: flags.ignore_spaces,
            disallowed_words_reg,
            must_not_match_patterns: must_not_match.map_or_default(TitleMatcher::compile),
            must_match_patterns: must_match.map_or_default(TitleMatcher::compile),
        }
    }

    pub fn run_rule<'a>(config: &ValidTitleConfig, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call_expr) = node.kind() else {
            return;
        };
        let Some(possible_jest_fn_node) =
            PossibleJestNode::from_call_expression(node, call_expr, ctx)
        else {
            return;
        };
        let Some(jest_fn_call) = parse_general_jest_fn_call(call_expr, &possible_jest_fn_node, ctx)
        else {
            return;
        };

        let need_report_name = match jest_fn_call.kind {
            JestFnKind::General(JestGeneralFnKind::Test) => !config.ignore_type_of_test_name,
            JestFnKind::General(JestGeneralFnKind::Describe) => {
                !config.ignore_type_of_describe_name
            }
            _ => return,
        };

        // Check if extend keyword has been used (vitest feature)
        if let Some(member) = jest_fn_call.members.first()
            && member.is_name_equal("extend")
        {
            return;
        }

        let Some(arg) = call_expr.arguments.first() else {
            return;
        };

        // Handle typecheck settings - skip for describe when enabled (vitest feature)
        if ctx.settings().vitest.typecheck
            && matches!(jest_fn_call.kind, JestFnKind::General(JestGeneralFnKind::Describe))
        {
            return;
        }

        // Handle allowArguments option (vitest feature)
        if config.allow_arguments && matches!(arg, Argument::Identifier(_)) {
            return;
        }

        match arg {
            Argument::StringLiteral(string_literal) => {
                validate_title(
                    string_literal.value,
                    string_literal.span,
                    config,
                    &jest_fn_call.name,
                    ctx,
                );
            }
            // Handle String.raw`foo`
            Argument::TaggedTemplateExpression(tagged_template) => {
                if !is_string_raw_member_expression(&tagged_template.tag, ctx.scoping()) {
                    if need_report_name {
                        ctx.diagnostic(title_must_be_string_diagnostic(arg.span()));
                    }
                    return;
                }

                if tagged_template.quasi.is_no_substitution_template() {
                    validate_title(
                        tagged_template.quasi.quasis[0].value.raw.into(),
                        tagged_template.quasi.span,
                        config,
                        &jest_fn_call.name,
                        ctx,
                    );
                }
            }
            Argument::TemplateLiteral(template_literal) => {
                if let Some(quasi) = template_literal.single_quasi() {
                    validate_title(quasi, template_literal.span, config, &jest_fn_call.name, ctx);
                }
            }
            Argument::BinaryExpression(binary_expr) => {
                if does_binary_expression_contain_string_node(binary_expr) {
                    return;
                }
                if need_report_name {
                    ctx.diagnostic(title_must_be_string_diagnostic(arg.span()));
                }
            }
            _ => {
                if need_report_name {
                    ctx.diagnostic(title_must_be_string_diagnostic(arg.span()));
                }
            }
        }
    }
}

type CompiledMatcherAndMessage = (Regex, Option<CompactStr>);

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
enum MatchKind {
    Describe,
    It,
    Test,
}

/// Allows enforcing that titles must match or must not match a given Regular Expression, with an optional message.
/// An object can be provided to apply different Regular Expressions (with optional messages) to specific test function groups (`describe`, `test`, and `it`).
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum TitleMatcher {
    ByKind { describe: Option<TitlePattern>, it: Option<TitlePattern>, test: Option<TitlePattern> },
    Pattern(TitlePattern),
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum TitlePattern {
    String(CompactStr),
    Pattern([CompactStr; 1]),
    PatternAndMessage([CompactStr; 2]),
}

impl MatchKind {
    fn from(name: &str) -> Option<Self> {
        match name {
            "describe" => Some(Self::Describe),
            "it" => Some(Self::It),
            "test" => Some(Self::Test),
            _ => None,
        }
    }
}

impl TitleMatcher {
    fn compile(self) -> FxHashMap<MatchKind, CompiledMatcherAndMessage> {
        match self {
            Self::ByKind { describe, it, test } => {
                [(MatchKind::Describe, describe), (MatchKind::It, it), (MatchKind::Test, test)]
                    .into_iter()
                    .filter_map(|(kind, pattern)| Some((kind, pattern?.compile()?)))
                    .collect()
            }
            Self::Pattern(pattern) => {
                let Some(compiled) = pattern.compile() else {
                    return FxHashMap::default();
                };
                [
                    (MatchKind::Describe, compiled.clone()),
                    (MatchKind::It, compiled.clone()),
                    (MatchKind::Test, compiled),
                ]
                .into_iter()
                .collect()
            }
        }
    }
}

impl TitlePattern {
    fn compile(self) -> Option<CompiledMatcherAndMessage> {
        let (pattern, message) = match self {
            Self::String(pattern) | Self::Pattern([pattern]) => (pattern, None),
            Self::PatternAndMessage([pattern, message]) => {
                (pattern, (!message.is_empty()).then_some(message))
            }
        };
        let regex = if let Some(stripped) = pattern.strip_prefix('/')
            && let Some((pattern, _flags)) = stripped.rsplit_once('/')
        {
            // Preserve the existing handling of slash-delimited patterns.
            Regex::new(pattern).ok()?
        } else {
            Regex::new(&format!("(?u){pattern}")).ok()?
        };
        Some((regex, message))
    }
}

fn can_trim_raw_title(cooked: impl Iterator<Item = JSChar>, raw: &str) -> bool {
    whitespace_lens(cooked) == whitespace_lens(raw.chars().map(JSChar::from))
}

/// Return the byte lengths of the leading and trailing whitespace.
/// A lone surrogate is not whitespace.
fn whitespace_lens(chars: impl Iterator<Item = JSChar>) -> (usize, usize) {
    let (mut leading, mut trailing, mut seen_other) = (0, 0, false);
    for c in chars {
        if c.to_char().is_some_and(char::is_whitespace) {
            trailing += c.len_bytes();
            if !seen_other {
                leading += c.len_bytes();
            }
        } else {
            seen_other = true;
            trailing = 0;
        }
    }
    (leading, trailing)
}

fn validate_title(
    title: JSStr<'_>,
    span: Span,
    config: &ValidTitleConfig,
    name: &str,
    ctx: &LintContext,
) {
    if title.is_empty() {
        ctx.diagnostic(empty_title_diagnostic(span));
        return;
    }

    // A title with a lone surrogate matches no disallowed word.
    if let Some(disallowed_words_reg) = &config.disallowed_words_reg
        && let Some(utf8_title) = title.as_str()
        && let Some(matched) = disallowed_words_reg.find(utf8_title)
    {
        ctx.diagnostic(disallowed_word_diagnostic(matched.as_str(), span));
        return;
    }

    if !config.ignore_spaces
        && (title.starts_with(char::is_whitespace) || title.ends_with(char::is_whitespace))
    {
        let inner_span = span.shrink(1);
        let raw_text = ctx.source_range(inner_span);
        if can_trim_raw_title(title.chars(), raw_text) {
            ctx.diagnostic_with_fix(accidental_space_diagnostic(span), |fixer| {
                fixer.replace(inner_span, raw_text.trim().to_string())
            });
        } else {
            // Escaped whitespace cannot be removed by trimming the raw source text.
            ctx.diagnostic(accidental_space_diagnostic(span));
        }
    }

    let un_prefixed_name = name.trim_start_matches(['f', 'x']);
    // The first word is the text before the first space, or the whole title.
    let first_word_len = title.find(' ').unwrap_or(title.len());

    if first_word_len == un_prefixed_name.len() && title.starts_with(un_prefixed_name) {
        let inner_span = span.shrink(1);
        let raw_text = ctx.source_range(inner_span);
        if let Some(unprefixed_raw) =
            raw_text.strip_prefix(un_prefixed_name).and_then(|rest| rest.strip_prefix(' '))
            && first_word_len < title.len()
            && can_trim_raw_title(
                title.chars().skip(un_prefixed_name.chars().count() + 1),
                unprefixed_raw,
            )
        {
            ctx.diagnostic_with_fix(duplicate_prefix_diagnostic(span), |fixer| {
                fixer.replace(inner_span, unprefixed_raw.trim().to_string())
            });
        } else {
            // Escapes in the prefix or whitespace can make trimming the raw source unsafe.
            ctx.diagnostic(duplicate_prefix_diagnostic(span));
        }
        return;
    }

    let Some(jest_fn_name) = MatchKind::from(un_prefixed_name) else {
        return;
    };

    // A title with a lone surrogate matches no configured pattern.
    let title = title.as_str();

    if let Some((regex, message)) = config.must_match_patterns.get(&jest_fn_name)
        && !title.is_some_and(|title| regex.is_match(title))
    {
        let raw_pattern = regex.as_str();
        let message = match message.as_ref() {
            Some(message) => message.as_str(),
            None => &format!("{un_prefixed_name} should match {raw_pattern}"),
        };
        ctx.diagnostic(must_match_diagnostic(message, span));
    }

    if let Some((regex, message)) = config.must_not_match_patterns.get(&jest_fn_name)
        && title.is_some_and(|title| regex.is_match(title))
    {
        let raw_pattern = regex.as_str();
        let message = match message.as_ref() {
            Some(message) => message.as_str(),
            None => &format!("{un_prefixed_name} should not match {raw_pattern}"),
        };

        ctx.diagnostic(must_not_match_diagnostic(message, span));
    }
}

fn does_binary_expression_contain_string_node(expr: &BinaryExpression) -> bool {
    if expr.left.is_string_literal() || expr.right.is_string_literal() {
        return true;
    }

    match &expr.left {
        Expression::BinaryExpression(left) => does_binary_expression_contain_string_node(left),
        _ => false,
    }
}
