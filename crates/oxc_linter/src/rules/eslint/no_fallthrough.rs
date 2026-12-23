use std::ops::Range;

use cow_utils::CowUtils;
use itertools::Itertools;
use lazy_regex::Regex;
use rustc_hash::{FxHashMap, FxHashSet};
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{Expression, Statement, SwitchCase, SwitchStatement},
};
use oxc_cfg::{
    BlockNodeId, EdgeType, ErrorEdgeKind, EvalConstConditionResult, Instruction, InstructionKind,
    graph::{
        Direction,
        visit::{Control, DfsEvent, EdgeRef, set_depth_first_search},
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::line_terminator::is_line_terminator;

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn no_fallthrough_case_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Expected a `break` statement before `case`.")
        .with_help("Use a `break` statement to prevent fallthrough, or add a comment to indicate intentional fallthrough.")
        .with_label(span)
}

fn no_fallthrough_default_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Expected a `break` statement before `default`.")
        .with_help("Use a `break` statement to prevent fallthrough, or add a comment to indicate intentional fallthrough.")
        .with_label(span)
}

fn no_unused_fallthrough_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(
        "Found a comment that would permit fallthrough, but case cannot fall through.",
    )
    .with_help(
        "Remove the fallthrough comment or add code that allows fallthrough (e.g. remove `break`).",
    )
    .with_label(span)
}

#[derive(Default, Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct NoFallthroughConfig {
    /// Custom regex pattern to match fallthrough comments.
    #[serde(default, deserialize_with = "deserialize_comment_pattern")]
    comment_pattern: Option<Regex>,
    /// Whether to allow empty case clauses to fall through.
    allow_empty_case: bool,
    /// Whether to report unused fallthrough comments.
    report_unused_fallthrough_comment: bool,
}

#[derive(Default, Debug, Clone, Deserialize)]
pub struct NoFallthrough(Box<NoFallthroughConfig>);

fn deserialize_comment_pattern<'de, D>(deserializer: D) -> Result<Option<Regex>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error;

    Option::<String>::deserialize(deserializer)?
        .map(|pattern| Regex::new(&format!("(?iu){pattern}")).map_err(D::Error::custom))
        .transpose()
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow fallthrough of `case` statements
    ///
    /// This rule is aimed at eliminating unintentional fallthrough of one case
    /// to the other. As such, it flags any fallthrough scenarios that are not
    /// marked by a comment.
    ///
    /// ### Why is this bad?
    ///
    /// The switch statement in JavaScript is one of the more error-prone
    /// constructs of the language thanks in part to the ability to “fall
    /// through” from one case to the next. For example:
    ///
    /// ```js
    /// switch(foo) {
    ///   case 1:
    ///   doSomething();
    ///
    /// case 2:
    ///   doSomethingElse();
    /// }
    /// ```
    ///
    /// In this example, if `foo` is `1`, then execution will flow through both
    /// cases, as the first falls through to the second. You can prevent this by
    /// using `break`, as in this example:
    ///
    /// ```js
    /// switch(foo) {
    ///   case 1:
    ///     doSomething();
    ///     break;
    ///
    ///   case 2:
    ///     doSomethingElse();
    /// }
    /// ```
    ///
    /// That works fine when you don’t want a fallthrough, but what if the
    /// fallthrough is intentional, there is no way to indicate that in the
    /// language. It’s considered a best practice to always indicate when a
    /// fallthrough is intentional using a comment which matches the
    /// `/falls?\s?through/i`` regular expression but isn’t a directive:
    ///
    /// ```js
    /// switch(foo) {
    ///   case 1:
    ///     doSomething();
    ///     // falls through
    ///
    ///   case 2:
    ///     doSomethingElse();
    /// }
    ///
    /// switch(foo) {
    ///   case 1:
    ///     doSomething();
    ///     // fall through
    ///
    ///   case 2:
    ///     doSomethingElse();
    /// }
    ///
    /// switch(foo) {
    ///   case 1:
    ///     doSomething();
    ///     // fallsthrough
    ///
    ///   case 2:
    ///     doSomethingElse();
    /// }
    ///
    /// switch(foo) {
    ///   case 1: {
    ///     doSomething();
    ///     // falls through
    ///   }
    ///
    ///   case 2: {
    ///     doSomethingElse();
    ///   }
    /// }
    /// ```
    ///
    /// In this example, there is no confusion as to the expected behavior. It
    /// is clear that the first case is meant to fall through to the second
    /// case.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// switch(foo) {
    ///   case 1:
    ///     doSomething();
    ///
    ///   case 2:
    ///     doSomething();
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// switch(foo) {
    ///   case 1:
    ///     doSomething();
    ///     break;
    ///
    ///   case 2:
    ///     doSomething();
    /// }
    ///
    /// function bar(foo) {
    ///   switch(foo) {
    ///     case 1:
    ///       doSomething();
    ///       return;
    ///
    ///     case 2:
    ///       doSomething();
    ///   }
    /// }
    ///
    /// switch(foo) {
    ///   case 1:
    ///     doSomething();
    ///     throw new Error("Boo!");
    ///
    ///   case 2:
    ///     doSomething();
    /// }
    ///
    /// switch(foo) {
    ///   case 1:
    ///   case 2:
    ///     doSomething();
    /// }
    ///
    /// switch(foo) {
    ///   case 1: case 2:
    ///     doSomething();
    /// }
    ///
    /// switch(foo) {
    ///   case 1:
    ///     doSomething();
    ///     // falls through
    ///
    ///   case 2:
    ///     doSomething();
    /// }
    ///
    /// switch(foo) {
    ///   case 1: {
    ///     doSomething();
    ///     // falls through
    ///   }
    ///
    ///   case 2: {
    ///     doSomethingElse();
    ///   }
    /// }
    /// ```
    ///
    /// Note that the last case statement in these examples does not cause a
    /// warning because there is nothing to fall through into.
    NoFallthrough,
    eslint,
    pedantic, // Fall through code are still incorrect.
    recommended,
    pending, // TODO: add a dangerous suggestion for this rule.
    config = NoFallthroughConfig,
    version = "0.0.14",
    short_description = "Disallow fallthrough of `case` statements.",
);

impl Rule for NoFallthrough {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::SwitchStatement(switch) = node.kind() else { return };

        let cfg = ctx.cfg();
        let graph = cfg.graph();

        // `None` when the switch has no case condition blocks (empty or `default`-only switch);
        // nothing can fall through into a case then.
        let Some(SwitchSemanticCases { discriminant_block, cfg_ids, tests, default, exit }) =
            get_switch_semantic_cases(ctx, node, switch)
        else {
            return;
        };

        if default.or(exit).is_none() {
            // Unexpected control flow graph shape, bail out instead of risking false positives.
            return;
        }

        let mut fallthroughs = FxHashSet::default();
        let _: Control<()> =
            set_depth_first_search(graph, Some(discriminant_block), |event| match event {
                DfsEvent::TreeEdge(source, target) => {
                    if graph.edges_connecting(source, target).any(|edge| match edge.weight() {
                        EdgeType::Normal => !is_always_true_loop_condition(source, ctx),
                        EdgeType::Jump | EdgeType::Error(ErrorEdgeKind::Explicit) => true,
                        _ => false,
                    }) {
                        Control::Continue
                    } else {
                        Control::Prune
                    }
                }
                DfsEvent::Discover(node, _) => {
                    if node == discriminant_block
                        || Some(node) == default
                        || tests.contains_key(&node)
                    {
                        Control::Continue
                    } else if Some(node) == exit || cfg.basic_block(node).is_unreachable() {
                        Control::Prune
                    } else if let Some(fallthrough) = graph
                        .edges_directed(node, Direction::Outgoing)
                        .map(|edge| edge.target())
                        .find(|target| Some(*target) == default || tests.contains_key(target))
                    {
                        fallthroughs.insert(fallthrough);
                        Control::Prune
                    } else {
                        Control::Continue
                    }
                }
                _ => Control::Continue,
            });

        let mut iter = switch.cases.iter().zip(cfg_ids).peekable();
        while let Some((case, _)) = iter.next() {
            let Some((next_case, next_cfg_id)) = iter.peek() else { continue };
            if !fallthroughs.contains(next_cfg_id) {
                if self.0.report_unused_fallthrough_comment
                    && let Some(span) = self.maybe_allow_fallthrough_trivia(ctx, case, next_case)
                {
                    ctx.diagnostic(no_unused_fallthrough_diagnostic(span));
                }
                continue;
            }
            let is_illegal_fallthrough = {
                let is_fallthrough = !case.consequent.is_empty()
                    || (!self.0.allow_empty_case
                        && Self::has_blanks_between(ctx, case.span.end..next_case.span.start));
                is_fallthrough
                    && self.maybe_allow_fallthrough_trivia(ctx, case, next_case).is_none()
            };

            if is_illegal_fallthrough {
                let span = next_case.span;
                if next_case.is_default_case() {
                    ctx.diagnostic(no_fallthrough_default_diagnostic(span));
                } else {
                    ctx.diagnostic(no_fallthrough_case_diagnostic(span));
                }
            }
        }
    }
}

fn is_always_true_loop_condition(node: BlockNodeId, ctx: &LintContext) -> bool {
    let cfg = ctx.cfg();
    let instructions = cfg.basic_block(node).instructions();
    if instructions.is_empty() {
        return cfg
            .is_infinite_loop_start(node, |_| EvalConstConditionResult::NotFound)
            .is_some_and(|(_, loop_end)| loop_end == node);
    }

    let [Instruction { kind: InstructionKind::Condition, node_id: Some(id) }] =
        instructions.as_slice()
    else {
        return false;
    };
    let test = match ctx.nodes().parent_kind(*id) {
        AstKind::WhileStatement(statement) => Some(&statement.test),
        AstKind::DoWhileStatement(statement) => Some(&statement.test),
        AstKind::ForStatement(statement) => statement.test.as_ref(),
        _ => None,
    };
    test.is_some_and(
        |test| matches!(test.without_parentheses(), Expression::BooleanLiteral(lit) if lit.value),
    )
}

fn possible_fallthrough_comment_span(case: &SwitchCase) -> (u32, Option<u32>) {
    if let Ok(Statement::BlockStatement(block)) = case.consequent.iter().exactly_one() {
        let span = block.span;
        if let Some(last) = block.body.last() {
            (last.span().end, Some(span.end))
        } else {
            (span.start, Some(span.end))
        }
    } else if let Some(last) = case.consequent.last() {
        (last.span().end, None)
    } else {
        (case.span.end, None)
    }
}

impl NoFallthrough {
    fn has_blanks_between(ctx: &LintContext, range: Range<u32>) -> bool {
        let in_between = &ctx.source_text()[range.start as usize..range.end as usize];
        // check for at least 2 new lines, we allow the first new line for formatting.
        let mut chars = in_between.chars().peekable();
        let mut line_breaks = 0;
        while let Some(ch) = chars.next() {
            if !is_line_terminator(ch) {
                continue;
            }
            if ch == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            line_breaks += 1;
            if line_breaks == 2 {
                return true;
            }
        }
        false
    }

    fn maybe_allow_fallthrough_trivia(
        &self,
        ctx: &LintContext,
        case: &SwitchCase,
        fall: &SwitchCase,
    ) -> Option<Span> {
        let semantic = ctx.semantic();
        let is_fallthrough_comment_in_range = |range: Range<u32>| {
            let comment = semantic
                .comments_range(range)
                .map(|comment| ctx.source_range(comment.content_span()))
                .next_back()
                .map(str::trim);

            comment.is_some_and(|comment| self.is_comment_fall_through(comment))
        };

        let (start, end) = possible_fallthrough_comment_span(case);

        if let Some(end) = end {
            let range = start..end;
            if is_fallthrough_comment_in_range(range) {
                return Some(Span::new(start, end));
            }
        }

        let range = start..fall.span.start;
        if is_fallthrough_comment_in_range(range) {
            Some(Span::new(start, fall.span.start))
        } else {
            None
        }
    }

    fn is_comment_fall_through(&self, comment: &str) -> bool {
        if comment.starts_with("oxlint-") || comment.starts_with("eslint-") {
            return false;
        }
        if let Some(custom_pattern) = &self.0.comment_pattern {
            custom_pattern.is_match(comment)
        } else {
            // We are doing a quick check here to see if it starts with the expected "falls" comment,
            // so that we don't need to initialize the pattern matcher if we don't need it.
            let comment = comment.trim().cow_to_ascii_lowercase();
            comment == "falls through"
                || comment == "fall through"
                || comment == "fallsthrough"
                || comment == "fallthrough"
        }
    }
}

/// Get semantic information about a switch cases and its exit point.
// ----------------------------------------!README!-----------------------------------------------
// >> PLEASE DON'T MAKE IT A REPEATING PATTERN IN THE PROJECT, ONE TIME HACK TO GET IT DONE
//  >>  TODO: it is a hack to get our cases `cfg_id`s. please replace me with semantic API when
//          one became available. This code is highly volatile and has a lot of assumptions about
//          the current shape of the CFG, It is just a slow and dirty workaround!
// ----------------------------------------------------------------------------------------------
// TREAT LIKE BLACK MAGIC, IT BREAKS WITH SMALLEST CHANGES TO THE SWITCH CASE CFG!
// NOTE: DO NOT COPY -- DO NOT REUSE -- DO NOT EXTEND
// NOTE: DO NOT COPY -- DO NOT REUSE -- DO NOT EXTEND
// NOTE: DO NOT COPY -- DO NOT REUSE -- DO NOT EXTEND
// NOTE: DO NOT COPY -- DO NOT REUSE -- DO NOT EXTEND
// NOTE: DO NOT COPY -- DO NOT REUSE -- DO NOT EXTEND
// IF U NEED THIS AS AN API COMMENT ON THE ISSUE OR CREATE A DUP IF IT IS CLOSED!
// TAKE IT AS A MAGICAL BLACK BOX, NO DOCUMENTATION TO PREVENT REUSE!
// Issue: <https://github.com/oxc-project/oxc/issues/3662>
struct SwitchSemanticCases {
    /// Block that the case condition blocks hang off, see [`get_switch_discriminant_block`].
    discriminant_block: BlockNodeId,
    /// One CFG block per case, in case order.
    cfg_ids: Vec<BlockNodeId>,
    /// Case condition blocks to whether the case is empty.
    tests: FxHashMap<BlockNodeId, bool>,
    /// The `default` case's CFG block.
    default: Option<BlockNodeId>,
    /// The CFG block after the switch, `None` when there is a `default` case.
    exit: Option<BlockNodeId>,
}

fn get_switch_semantic_cases(
    ctx: &LintContext,
    node: &AstNode,
    switch: &SwitchStatement,
) -> Option<SwitchSemanticCases> {
    let cfg = ctx.cfg();
    let graph = cfg.graph();
    let has_default = switch.cases.iter().any(SwitchCase::is_default_case);
    let discriminant_block =
        get_switch_discriminant_block(ctx, ctx.nodes().cfg_id(node.id()), switch)?;
    let (mut cfg_ids, tests, exit) = graph
        .edges_directed(discriminant_block, Direction::Outgoing)
        .fold((Vec::new(), Vec::new(), None), |(mut cfg_ids, mut conds, exit), it| {
            let target = it.target();
            if !matches!(it.weight(), EdgeType::Normal) {
                (cfg_ids, conds, exit)
            } else if cfg
                .basic_block(target)
                .instructions()
                .iter()
                .any(|it| matches!(it.kind, InstructionKind::Condition))
            {
                let is_empty = graph
                    .edges_directed(target, Direction::Outgoing)
                    .filter(|it| matches!(it.weight(), EdgeType::Jump))
                    .exactly_one()
                    .ok()
                    .and_then(|it| {
                        cfg.basic_block(it.target())
                            .instructions()
                            .first()
                            .and_then(|it| it.node_id)
                            .map(|id| ctx.nodes().parent_kind(id))
                            .and_then(|it| match it {
                                AstKind::SwitchCase(case) => Some(case),
                                _ => None,
                            })
                    })
                    .is_some_and(|it| it.consequent.is_empty() || it.consequent.iter().exactly_one().is_ok_and(|it| matches!(it, Statement::BlockStatement(b) if b.body.is_empty())));
                cfg_ids.push(target);
                conds.push((target, is_empty));
                (cfg_ids, conds, exit)
            } else {
                if has_default {
                    cfg_ids.push(target);
                }
                (cfg_ids, conds, Some(target))
            }
        });

    let (default, exit) = if has_default { (exit, None) } else { (None, exit) };
    cfg_ids.reverse();
    Some(SwitchSemanticCases {
        discriminant_block,
        cfg_ids,
        tests: FxHashMap::from_iter(tests),
        default,
        exit,
    })
}

/// Find the basic block that this switch's case condition blocks hang off.
///
/// The semantic builder attaches the case condition edges to the block that is current *after*
/// the discriminant expression is visited (`discriminant_graph_ix` in `visit_switch_statement`).
/// Discriminants that create basic blocks of their own (conditional and logical expressions)
/// advance the current block, so for `switch (a ? b : c)` the case edges originate from the
/// discriminant's merge block instead of the switch statement's own block. Walk forward through
/// the discriminant's sub-CFG and return the first block with a normal edge to one of this
/// switch's case condition blocks. For discriminants that don't create blocks this is the
/// switch statement's block itself.
// NOTE: part of the `get_switch_semantic_cases` hack, treat like black magic, see its comments!
fn get_switch_discriminant_block(
    ctx: &LintContext,
    switch_id: BlockNodeId,
    switch: &SwitchStatement,
) -> Option<BlockNodeId> {
    let cfg = ctx.cfg();
    let graph = cfg.graph();

    let is_case_condition_block = |block: BlockNodeId| {
        cfg.basic_block(block).instructions().iter().any(|instruction| {
            matches!(instruction.kind, InstructionKind::Condition)
                && instruction.node_id.is_some_and(|test_id| {
                    matches!(
                        ctx.nodes().parent_kind(test_id),
                        AstKind::SwitchCase(case)
                            if switch.cases.iter().any(|it| it.span == case.span)
                    )
                })
        })
    };

    if !switch.cases.iter().any(|case| case.test.is_some()) {
        // Without tested cases there are no condition blocks to search for. Bail out instead of
        // walking the whole control flow graph for nothing.
        return None;
    }

    // Walk forward from the switch statement's block. The discriminant's sub-CFG is the only
    // thing between it and the block we are looking for, so this stops within the discriminant.
    let mut visited = FxHashSet::default();
    let mut stack = vec![switch_id];
    while let Some(block) = stack.pop() {
        if !visited.insert(block) {
            continue;
        }
        for edge in graph.edges_directed(block, Direction::Outgoing) {
            if !matches!(edge.weight(), EdgeType::Normal) {
                continue;
            }
            let target = edge.target();
            if is_case_condition_block(target) {
                return Some(block);
            }
            stack.push(target);
        }
    }
    None
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("switch(foo) { case 0: a(); /* falls through */ case 1: b(); }", None),
        ("switch(foo) { case 0: a()\n /* falls through */ case 1: b(); }", None),
        ("switch(foo) { case 0: a(); /* fall through */ case 1: b(); }", None),
        ("switch(foo) { case 0: a(); /* fallthrough */ case 1: b(); }", None),
        ("switch(foo) { case 0: a(); /* FALLS THROUGH */ case 1: b(); }", None),
        ("switch(foo) { case 0: { a(); /* falls through */ } case 1: b(); }", None),
        ("switch(foo) { case 0: { a()\n /* falls through */ } case 1: b(); }", None),
        ("switch(foo) { case 0: { a(); /* fall through */ } case 1: b(); }", None),
        ("switch(foo) { case 0: { a(); /* fallthrough */ } case 1: b(); }", None),
        ("switch(foo) { case 0: { a(); /* FALLS THROUGH */ } case 1: b(); }", None),
        ("switch(foo) { case 0: { a(); } /* falls through */ case 1: b(); }", None),
        ("switch(foo) { case 0: { a(); /* falls through */ } /* comment */ case 1: b(); }", None),
        ("switch(foo) { case 0: { /* falls through */ } case 1: b(); }", None),
        ("function foo() { switch(foo) { case 0: a(); return; case 1: b(); }; }", None),
        ("switch(foo) { case 0: a(); throw 'foo'; case 1: b(); }", None),
        ("while (a) { switch(foo) { case 0: a(); continue; case 1: b(); } }", None),
        ("switch(foo) { case 0: a(); break; case 1: b(); }", None),
        ("switch(foo) { case 0: case 1: a(); break; case 2: b(); }", None),
        ("switch(foo) { case 0: case 1: break; case 2: b(); }", None),
        ("switch(foo) { case 0: case 1: break; default: b(); }", None),
        ("switch(foo) { case 0: case 1: a(); }", None),
        ("switch(foo) { case 0: case 1: a(); break; }", None),
        ("switch(foo) { case 0: case 1: break; }", None),
        ("switch(foo) { case 0:\n case 1: break; }", None),
        ("switch(foo) { case 0: // comment\n case 1: break; }", None),
        ("function foo() { switch(foo) { case 0: case 1: return; } }", None),
        ("function foo() { switch(foo) { case 0: {return;}\n case 1: {return;} } }", None),
        ("switch(foo) { case 0: case 1: {break;} }", None),
        ("switch(foo) { }", None),
        (
            "switch(foo) { case 0: switch(bar) { case 2: break; } /* falls through */ case 1: break; }",
            None,
        ),
        ("function foo() { switch(foo) { case 1: return a; a++; }}", None),
        ("switch (foo) { case 0: a(); /* falls through */ default:  b(); /* comment */ }", None),
        ("switch (foo) { case 0: a(); /* falls through */ default: /* comment */ b(); }", None),
        ("switch (foo) { case 0: if (a) { break; } else { throw 0; } default: b(); }", None),
        ("switch (foo) { case 0: try { break; } finally {} default: b(); }", None),
        ("switch (foo) { case 0: try {} finally { break; } default: b(); }", None),
        ("switch (foo) { case 0: try { throw 0; } catch (err) { break; } default: b(); }", None),
        ("switch (foo) { case 0: do { throw 0; } while(a); default: b(); }", None),
        (
            "switch (foo) { case 0: a(); \n// eslint-disable-next-line no-fallthrough\n case 1: }",
            None,
        ),
        ("switch(foo) { case 0: default: a(); break; case 1: b(); }", None),
        (
            "switch(foo) { case 0: a(); /* no break */ case 1: b(); }",
            Some(serde_json::json!([{
                "commentPattern": "no break"
            }])),
        ),
        (
            "switch(foo) { case 0: a(); /* no break: need to execute b() */ case 1: b(); }",
            Some(serde_json::json!([{
                "commentPattern": "no break:\\s?\\w+"
            }])),
        ),
        (
            "switch(foo) { case 0: a();\n// need to execute b(), so\n// falling through\n case 1: b(); }",
            Some(serde_json::json!([{
                "commentPattern": "falling through"
            }])),
        ),
        (
            "switch(foo) { case 0: a(); /* break omitted */ default:  b(); /* comment */ }",
            Some(serde_json::json!([{
                "commentPattern": "break omitted"
            }])),
        ),
        (
            "switch(foo) { case 0: a(); /* caution: break is omitted intentionally */ case 1: b(); /* break omitted */ default: c(); }",
            Some(serde_json::json!([{
                "commentPattern": "break[\\s\\w]+omitted"
            }])),
        ),
        (
            "switch(foo) { case 0: \n\n\n case 1: b(); }",
            Some(serde_json::json!([{ "allowEmptyCase": true }])),
        ),
        (
            "switch(foo) { case 0: \n /* with comments */  \n case 1: b(); }",
            Some(serde_json::json!([{ "allowEmptyCase": true }])),
        ),
        (
            "switch (a) {\n case 1: ; break; \n case 3: }",
            Some(serde_json::json!([{ "allowEmptyCase": true }])),
        ),
        (
            "switch (a) {\n case 1: ; break; \n case 3: }",
            Some(serde_json::json!([{ "allowEmptyCase": false }])),
        ),
        (
            "switch(foo) { case 0: a(); break; /* falls through */ case 1: b(); }",
            Some(serde_json::json!([{
                "reportUnusedFallthroughComment": false
            }])),
        ),
        // Issue #11340: default in middle with return
        (
            "function f(name) { switch(name) { case 'a': case 'b': default: return 'x'; case 'c': return 'y'; } }",
            None,
        ),
        // Default in middle with break
        ("switch(foo) { default: a(); break; case 1: b(); }", None),
        // Issue #6417: switch with logical operators should work correctly with break
        ("switch(true) { case x === 1 || x === 2: a(); break; case x === 3: b(); }", None),
        ("switch(true) { case x === 1 && y: a(); break; case x === 3: b(); }", None),
        (
            r#"c.map(c => { switch (true) {
        case c.f === 'qux' && xCount > 1: { return <td key="foo">Foo</td>; }
        case c.f === 'barbaz' && isFoo: { return <td key="bar">Foobar</td>; }
        case c.f === 'baz': { return arrayOfRecords.map(r => <td key={r.id}>{r.id}</td>); }
        default: { return <td>Bar</td>; }
      } });"#,
            None,
        ),
        // Issue #21320: breaks on multi-line case statements
        ("switch(foo) {\n  case A\n    .B:\n  case B.A:\n    break;\n}", None),
        (
            "export async function run(cmd: string, poll: () => Promise<boolean>) {
                switch (cmd) {
                    case 'wait': {
                        while (true) {
                            if (await poll()) return 0;
                        }
                    }
                    case 'other':
                        return 1;
                }
                return 2;
            }",
            None,
        ),
        ("switch(foo) { case 0: while (true) {} case 1: bar(); }", None),
        ("switch(foo) { case 0: for (;;) {} case 1: bar(); }", None),
        ("switch(foo) { case 0: do {} while (true); case 1: bar(); }", None),
        (
            "switch(foo) { case 0: while (true) { switch (bar) { case 0: break; } } case 1: baz(); }",
            None,
        ),
        ("switch(foo) { case 0: while (true) { while (bar()) { break; } } case 1: baz(); }", None),
        ("switch(foo) { case 0: while (true) { continue; } case 1: baz(); }", None),
        ("switch(foo) { case 0: while (true) {} bar(); default: baz(); }", None),
        ("switch(foo) { case 0: do { bar(); } while (true); case 1: baz(); }", None),
        ("switch(foo) { case 0: while ((true)) { bar(); } case 1: baz(); }", None),
        ("switch(foo) { case 0: do { bar(); } while ((true)); case 1: baz(); }", None),
        ("switch(foo) { case 0: for (; (true); bar()) {} case 1: baz(); }", None),
        ("switch(foo) { case 0: while (true) { throw x; break; } case 1: baz(); }", None),
        // Issue #32144: block-creating discriminants (conditional, logical expressions)
        (
            "switch (x === 1 ? x : 2) { case 0: g(); break; case 1: g(); break; default: break; }",
            None,
        ),
        ("switch (x || 2) { case 0: g(); break; case 1: g(); break; default: break; }", None),
        ("switch (c ? a : b) { case 0: g(); break; case 1: g(); break; }", None),
        ("switch (x === 1 ? x : 2) { default: g(); }", None),
    ];

    let fail = vec![
        ("switch(foo) { case 0: a();\ncase 1: b() }", None),
        ("switch(foo) { case 0: a();\ndefault: b() }", None),
        ("switch(foo) { case 0: a(); default: b() }", None),
        ("switch(foo) { case 0: if (a) { break; } default: b() }", None),
        ("switch(foo) { case 0: try { throw 0; } catch (err) {} default: b() }", None),
        ("switch(foo) { case 0: while (a) { break; } default: b() }", None),
        ("switch(foo) { case 0: do { break; } while (a); default: b() }", None),
        ("switch(foo) { case 0:\n\n default: b() }", None),
        ("switch(foo) { case 0: {} default: b() }", None),
        ("switch(foo) { case 0: a(); { /* falls through */ } default: b() }", None),
        ("switch(foo) { case 0: { /* falls through */ } a(); default: b() }", None),
        ("switch(foo) { case 0: if (a) { /* falls through */ } default: b() }", None),
        ("switch(foo) { case 0: { { /* falls through */ } } default: b() }", None),
        ("switch(foo) { case 0: { /* comment */ } default: b() }", None),
        ("switch(foo) { case 0:\n // comment\n default: b() }", None),
        ("switch(foo) { case 0: a(); /* falling through */ default: b() }", None),
        (
            "switch(foo) { case 0: a();\n/* no break */\ncase 1: b(); }",
            Some(serde_json::json!([{
                "commentPattern": "break omitted"
            }])),
        ),
        (
            "switch(foo) { case 0: a();\n/* no break */\n/* todo: fix readability */\ndefault: b() }",
            Some(serde_json::json!([{
                "commentPattern": "no break"
            }])),
        ),
        (
            "switch(foo) { case 0: { a();\n/* no break */\n/* todo: fix readability */ }\ndefault: b() }",
            Some(serde_json::json!([{
                "commentPattern": "no break"
            }])),
        ),
        ("switch(foo) { case 0: \n /* with comments */  \ncase 1: b(); }", None),
        (
            "switch(foo) { case 0:\n\ncase 1: b(); }",
            Some(serde_json::json!([{
                "allowEmptyCase": false
            }])),
        ),
        ("switch(foo) { case 0:\n\ncase 1: b(); }", Some(serde_json::json!([{}]))),
        (
            "switch (a) { case 1: \n ; case 2:  }",
            Some(serde_json::json!([{ "allowEmptyCase": false }])),
        ),
        (
            "switch (a) { case 1: ; case 2: ; case 3: }",
            Some(serde_json::json!([{ "allowEmptyCase": true }])),
        ),
        (
            "switch (foo) { case 0: a(); \n// eslint-enable no-fallthrough\n case 1: }",
            Some(serde_json::json!([{}])),
        ),
        (
            "switch(foo) { case 0: a(); break; /* falls through */ case 1: b(); }",
            Some(serde_json::json!([{
                "reportUnusedFallthroughComment": true
            }])),
        ),
        // Issue #11340: default falls through to next case
        ("switch(foo) { default: a(); case 1: b(); }", None),
        // Issue #11340: default in middle, falls through both directions
        ("switch(foo) { case 0: a(); default: b(); case 1: c(); }", None),
        // Issue #6417: switch with logical operators should detect fallthrough
        ("switch(true) { case x === 1 || x === 2: a(); case x === 3: b(); }", None),
        ("switch(true) { case x === 1 && y: a(); case x === 3: b(); }", None),
        ("switch(foo) { case 0: while (true) { if (bar()) break; } case 1: baz(); }", None),
        ("switch(foo) { case 0: do { if (bar()) break; } while (true); case 1: baz(); }", None),
        ("switch(foo) { case 0: for (;;) { if (bar()) break; } case 1: baz(); }", None),
        ("switch(foo) { case 0: while (bar()) {} case 1: baz(); }", None),
        ("switch(foo) { case 0: if (bar()) { while (true) {} } case 1: baz(); }", None),
        ("switch(foo) { case 0: label: while (true) { break label; } case 1: baz(); }", None),
        (
            "switch(foo) { case 0: while (true) {} /* falls through */ case 1: baz(); }",
            Some(serde_json::json!([{ "reportUnusedFallthroughComment": true }])),
        ),
        // Issue #32144: fallthrough inside block-creating discriminants
        ("switch (x === 1 ? x : 2) { case 0: g(); case 1: g(); break; default: break; }", None),
        ("switch (x || 2) { case 0: g(); case 1: g(); break; default: break; }", None),
        ("switch (a === b ? c : d) { case 1: ; case 2: ; case 3: ; }", None),
    ];

    Tester::new(NoFallthrough::NAME, NoFallthrough::PLUGIN, pass, fail).test_and_snapshot();
}

#[test]
fn empty_case_line_terminators() {
    use crate::tester::Tester;

    let mut pass = Vec::new();
    let mut fail: Vec<(String, Option<serde_json::Value>)> = Vec::new();
    for separator in ["\n", "\r", "\r\n", "\u{2028}", "\u{2029}"] {
        pass.push((format!("switch (x) {{ case 1:{separator}case 2: break; }}"), None));
        fail.push((format!("switch (x) {{ case 1:{separator}{separator}case 2: break; }}"), None));
        pass.push((
            format!("switch (x) {{ case 1:{separator}{separator}case 2: break; }}"),
            Some(serde_json::json!([{ "allowEmptyCase": true }])),
        ));
    }
    let pass = pass.iter().map(|(code, config)| (code.as_str(), config.clone())).collect();
    let fail = fail.iter().map(|(code, config)| (code.as_str(), config.clone())).collect();
    Tester::new(NoFallthrough::NAME, NoFallthrough::PLUGIN, pass, fail).test();
}
