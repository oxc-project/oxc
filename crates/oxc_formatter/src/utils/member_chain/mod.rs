pub mod chain_member;
pub mod groups;
pub mod simple_argument;

use std::iter;

use unicode_width::UnicodeWidthStr;

use oxc_ast::ast::*;
use oxc_formatter_core::{Format, FormatElement};
use oxc_span::GetSpan;

use crate::{
    JsLabels, ObjectWrap,
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    best_fitting,
    formatter::{JsFormatter, prelude::*},
    parentheses::NeedsParentheses,
    print::{
        call_like_expression::arguments::with_broken_arguments, semicolon::kept_parens_content_end,
    },
    utils::{
        is_long_curried_call,
        member_chain::{
            chain_member::{CallExpressionPosition, ChainMember},
            groups::{ChainMembers, MemberChainGroup, MemberChainGroupsBuilder, TailChainGroups},
            simple_argument::SimpleArgument,
        },
        typecast::breaks_line,
    },
    write,
};

use super::typecast::is_cast_target;

#[derive(Debug)]
pub struct MemberChain<'a, 'b> {
    root: &'b AstNode<'b, 'a, CallExpression<'a>>,
    head: MemberChainGroup<'a, 'b>,
    tail: TailChainGroups<'a, 'b>,
}

impl<'a, 'b> MemberChain<'a, 'b> {
    pub(crate) fn from_call_expression(
        call_expression: &'b AstNode<'b, 'a, CallExpression<'a>>,
        f: &JsFormatter<'_, 'a>,
    ) -> Self {
        let mut chain_members = chain_members_iter(call_expression, f).collect::<ChainMembers>();
        chain_members.reverse();

        // as explained before, the first group is particular, so we calculate it
        let remaining_members_start_index =
            get_split_index_of_head_and_tail_groups(&chain_members, f);

        // `flattened_items` now contains only the nodes that should have a sequence of
        // `[ StaticMemberExpression -> AnyNode + CallExpression ]`
        let tail_groups =
            compute_remaining_groups(chain_members.drain(remaining_members_start_index..), f);
        let head_group = MemberChainGroup::from(chain_members);

        let mut member_chain = Self { head: head_group, tail: tail_groups, root: call_expression };

        // Here we check if the first element of Groups::groups can be moved inside the head.
        // If so, then we extract it and concatenate it together with the head.
        member_chain.maybe_merge_with_first_group(call_expression.parent(), f);

        member_chain
    }

    /// Here we check if the first group can be merged to the head. If so, then
    /// we move out the first group out of the groups
    fn maybe_merge_with_first_group(&mut self, parent: &AstNodes<'_, 'a>, f: &JsFormatter<'_, 'a>) {
        if self.should_merge_tail_with_head(parent, f) {
            let group = self.tail.pop_first().unwrap();
            self.head.extend_members(group.into_members());
        }
    }

    /// This function checks if the current grouping should be merged with the first group.
    fn should_merge_tail_with_head(
        &self,
        parent: &AstNodes<'_, 'a>,
        f: &JsFormatter<'_, 'a>,
    ) -> bool {
        let Some(first_group) = self.tail.first() else {
            return false;
        };

        let has_comment = first_group
            .members()
            .first()
            .is_some_and(|member| Self::has_comment_in_member(member, f));

        if has_comment {
            return false;
        }

        let has_computed_property =
            first_group.members().first().is_some_and(ChainMember::is_computed_expression);

        if self.head.members().len() == 1
            && let ChainMember::Node(node) = self.head.members()[0]
        {
            match node.as_ref() {
                Expression::Identifier(identifier) => {
                    has_computed_property ||
                    is_factory(&identifier.name) ||
                    // If an identifier has a name that is shorter than the tab width, then we join it with the "head"
                    (matches!(parent.without_chain_expression(), AstNodes::ExpressionStatement(_))
                        && has_short_name(&identifier.name, f.options().indent_width.value()))
                }
                Expression::ThisExpression(_) => true,
                _ => false,
            }
        } else if let Some((_, _, name)) =
            self.head.members().last().and_then(ChainMember::as_non_computed_member)
        {
            has_computed_property || is_factory(name)
        } else {
            false
        }
    }

    /// To keep the formatting order consistent, we need to inspect all member chain groups in order.
    ///
    /// Returns the last group as it prints with no object broken in the source, if one is.
    fn inspect_member_chain_groups(
        &self,
        f: &mut JsFormatter<'_, 'a>,
    ) -> Option<FormatElement<'a>> {
        self.head.inspect(false, f);

        let (mut comments, mut preserved_objects) = (None, 0);
        for (index, member) in self.tail.iter().enumerate() {
            if index + 1 == self.tail.len() {
                comments = Some(f.comments().snapshot());
                preserved_objects = f.context().preserved_objects();
            }
            member.inspect(true, f);
        }

        // A single group is not split
        if self.tail.len() < 2
            || self.ends_with_object(f)
            || f.context().preserved_objects() == preserved_objects
        {
            return None;
        }
        self.last_group().format_collapsed(true, comments?, f)
    }

    /// It tells if the groups should break on multiple lines
    fn groups_should_break(&self, last_group_will_break: bool, f: &JsFormatter<'_, 'a>) -> bool {
        let mut call_expressions = self
            .members()
            .filter_map(|member| match member {
                ChainMember::CallExpression { expression, .. } => Some(expression),
                _ => None,
            })
            .peekable();

        let mut calls_count = 0;
        let mut has_function_like_argument = false;
        let mut has_complex_args = false;

        while let Some(call) = call_expressions.next() {
            calls_count += 1;

            if call_expressions.peek().is_some() {
                has_function_like_argument =
                    has_function_like_argument || has_arrow_or_function_expression_arg(call);
            }

            has_complex_args = has_complex_args || !has_simple_arguments(call);

            if calls_count > 2 && has_complex_args {
                return true;
            }
        }

        if !self.tail.is_empty() && self.head.will_break(f) {
            return true;
        }

        // The last group ends with a call, the root
        if last_group_will_break && has_function_like_argument {
            return true;
        }

        self.tail.any_except_last_will_break(f)
    }

    /// Whether the last call ends with an object, or an arrow function returning one: it hugs it.
    fn ends_with_object(&self, f: &JsFormatter<'_, 'a>) -> bool {
        let Some((last, rest)) = self.root.arguments.split_last() else { return false };
        let is_object = |expression: &Expression<'_>| matches!(expression, Expression::ObjectExpression(object) if !object.properties.is_empty());
        f.options().object_wrap == ObjectWrap::Preserve
            && self.root.type_arguments.is_none()
            && !rest.iter().any(|argument| argument.as_expression().is_some_and(is_object))
            && last.as_expression().is_some_and(|last| match last {
                Expression::ArrowFunctionExpression(arrow) => {
                    arrow.get_expression().is_some_and(is_object)
                }
                last => is_object(last),
            })
            // With one, a last call that breaks splits the chain
            && !self.members().any(|member| match member {
                ChainMember::CallExpression { expression, .. } => {
                    expression.span != self.root.span
                        && has_arrow_or_function_expression_arg(expression)
                }
                _ => false,
            })
    }

    fn last_group(&self) -> &MemberChainGroup<'a, 'b> {
        self.tail.last().unwrap_or(&self.head)
    }

    /// Returns an iterator over all members in the member chain
    fn members(&self) -> impl Iterator<Item = &ChainMember<'a, 'b>> {
        self.head.members().iter().chain(self.tail.members())
    }

    /// Check if a member has comments between object and property or end-of-line comments after it
    fn has_comment_in_member(member: &ChainMember<'a, '_>, f: &JsFormatter<'_, 'a>) -> bool {
        let comments = f.comments();
        member.as_non_computed_member().is_some_and(|(object, property_span, _)| {
            comments.has_comment_in_range(object.span().end, property_span.start)
                // One inside the parens the object keeps is not between them
                && comments
                    .has_comment_in_range(kept_parens_content_end(&object, f), property_span.start)
                // The next member asks for the ones before its opener (`starts_line_behind_comment`)
                || (!matches!(member.parent(),
                    AstNodes::CallExpression(_) | AstNodes::ComputedMemberExpression(_))
                    && comments.has_end_of_line_comment_after(member.span().end))
        })
    }

    fn has_comment(&self, f: &JsFormatter<'_, 'a>) -> bool {
        // The common case, no comment in the whole chain
        f.comments().has_comment_before(self.root.span.end)
            && (self.members().any(|member| Self::has_comment_in_member(member, f))
                // What follows one ending its line is indented, as the tail is
                || self.tail.members().any(|member| member.starts_line_behind_comment(f)))
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for MemberChain<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let has_comment = self.has_comment(f);
        let format_one_line = format_with(|f| {
            f.join().entries(iter::once(&self.head).chain(self.tail.iter()));
        });

        let collapsed_last_group = self.inspect_member_chain_groups(f);

        let has_new_line_or_comment_between =
            self.tail.iter().any(MemberChainGroup::needs_empty_line);

        // If `tail` is empty (merged into `head`), early-return; any comment lives in `head`
        if self.tail.is_empty()
            || (self.tail.len() == 1 && !has_comment && !has_new_line_or_comment_between)
        {
            return if is_long_curried_call(self.root) {
                write!(f, [format_one_line]);
            } else {
                write!(f, [group(&format_one_line)]);
            };
        }

        let format_tail = format_with(|f| {
            for group in self.tail.iter() {
                if group.needs_empty_line() {
                    write!(f, [empty_line()]);
                } else {
                    write!(f, [hard_line_break()]);
                }
                write!(f, [group]);
            }
        });
        let format_expanded = format_with(|f| write!(f, [self.head, indent(&format_tail)]));

        let format_content = format_with(|f| {
            let will_break = self.last_group().will_break(f);
            let decides_break =
                collapsed_last_group.as_ref().map_or(will_break, FormatElements::will_break);

            if has_comment
                || has_new_line_or_comment_between
                || self.groups_should_break(decides_break, f)
            {
                write!(f, [group(&format_expanded)]);
                return;
            }

            if will_break {
                write!(f, [expand_parent()]);
            }

            if !will_break
                && self.ends_with_object(f)
                && let Some(FormatElement::Interned(last_group)) = self.last_group().formatted()
                && let Some(last_group) = with_broken_arguments(&last_group, f)
            {
                // The object breaks before the chain does, as it does when the source breaks it
                let format_up_to_object = format_with(|f| {
                    let rest = self.tail.iter().take(self.tail.len() - 1);
                    f.join().entries(iter::once(&self.head).chain(rest));
                    f.write_elements(last_group.iter().cloned());
                });
                write!(f, [best_fitting!(format_one_line, format_up_to_object, format_expanded)]);
            } else if let Some(last_group) = &collapsed_last_group {
                let format_collapsed = format_with(|f| {
                    let rest = self.tail.iter().take(self.tail.len() - 1);
                    f.join().entries(iter::once(&self.head).chain(rest));
                    f.write_element(last_group.clone());
                });
                let probe = group(&format_collapsed).probe();
                write!(f, [best_fitting!(format_one_line, probe, format_expanded)]);
            } else {
                write!(f, [best_fitting!(format_one_line, format_expanded)]);
            }
        });

        write!(f, [labelled(LabelId::of(JsLabels::MemberChain), &format_content)]);
    }
}

/// Returns the index where the head group ends and the tail groups begin.
fn get_split_index_of_head_and_tail_groups(
    members: &[ChainMember<'_, '_>],
    f: &JsFormatter<'_, '_>,
) -> usize {
    // This where we apply the first two points explained in the description of the main public function.
    // We want to keep iterating over the items until we have call expressions
    // - `something()()()()`
    // - `something[1][2][4]`
    // - `something[1]()[3]()`
    // - `something()[2].something.else[0]`
    let non_call_or_array_member_access_start = members
        .iter()
        // The first member is always part of the first group
        .skip(1)
        .position(|member| match member {
            ChainMember::CallExpression { .. } | ChainMember::TSNonNullExpression(_) => false,
            ChainMember::ComputedMember(expression) => {
                !matches!(&expression.expression, Expression::NumericLiteral(_))
            }
            _ => true,
        })
        .map_or(members.len(), |index| {
            // `skip(1)` causes the first member to be skipped, so we need to add 1 to the index
            index + 1
        });

    if members.first().is_some_and(ChainMember::is_call_expression) {
        non_call_or_array_member_access_start
    } else {
        // Take as many member access chains as possible
        let rest = &members[non_call_or_array_member_access_start..];

        let member_end = rest
            .iter()
            .position(|member| {
                !matches!(
                    member,
                    ChainMember::StaticMember { .. }
                        | ChainMember::PrivateField { .. }
                        | ChainMember::ComputedMember { .. }
                )
            })
            .map_or(rest.len(), |index| {
                // `index - 1` is the last member of the group
                index - 1
            });
        // A member with an own-line or a line comment before its `.` starts the tail, so it keeps its own line
        // like outside a chain (DIVERGENCES.md#member-property-own-line-comment):
        // the head prints on one line, which would glue the comment to the object (`a/* c */` + break + `.b`)
        let member_end = rest[..member_end]
            .iter()
            .position(|member| {
                member.as_non_computed_member().is_some_and(|(object, property_span, _)| {
                    f.comments()
                        .all_comments_in_range(object.span().end, property_span.start)
                        .any(breaks_line)
                })
            })
            .unwrap_or(member_end);

        non_call_or_array_member_access_start + member_end
    }
}

/// computes groups coming after the first group
fn compute_remaining_groups<'a, 'b>(
    members: impl IntoIterator<Item = ChainMember<'a, 'b>>,
    f: &JsFormatter<'_, 'a>,
) -> TailChainGroups<'a, 'b> {
    let mut has_seen_call_expression = false;
    let mut groups_builder = MemberChainGroupsBuilder::default();

    for member in members {
        let span = member.span();
        let has_trailing_comment =
            f.comments().comments_after(span.end).first().is_some_and(|comment| {
                // One behind the next `.` too, unless something follows it on its line: it prints before that `.`
                let gap = f.source_text().bytes_range(span.end, comment.span.start).trim_ascii();
                gap.is_empty() || (matches!(gap, b"." | b"?.") && breaks_line(comment))
            });

        let is_callee =
            has_trailing_comment && matches!(member.parent(), AstNodes::CallExpression(_));

        match member {
            // [0] should be appended at the end of the group instead of the
            // beginning of the next one
            ChainMember::ComputedMember(_) if is_computed_array_member_access(&member) => {
                groups_builder.start_or_continue_group(member);
            }
            ChainMember::StaticMember(_)
            | ChainMember::PrivateField(_)
            | ChainMember::ComputedMember(_) => {
                // if we have seen a CallExpression, we want to close the group.
                // The resultant group will be something like: [ . , then, () ];
                // `.` and `then` belong to the previous StaticMemberExpression,
                // and `()` belong to the call expression we just encountered
                if has_seen_call_expression {
                    groups_builder.close_group();
                    groups_builder.start_group(member);
                    has_seen_call_expression = false;
                } else {
                    groups_builder.start_or_continue_group(member);
                }
            }
            ChainMember::CallExpression { .. } => {
                groups_builder.start_or_continue_group(member);
                has_seen_call_expression = true;
            }
            ChainMember::TSNonNullExpression(_) => {
                groups_builder.start_or_continue_group(member);
            }
            ChainMember::Node(_) => unreachable!("Remaining members never have a `Node` variant"),
        }

        // Close the group immediately if the node had any trailing comments to
        // ensure those are printed in a trailing position for the token they
        // were originally commenting.
        // Not between a member and its call, whose `(` continues it
        if has_trailing_comment && !is_callee {
            groups_builder.close_group();
            has_seen_call_expression = false;
        }
    }

    groups_builder.finish()
}

fn is_computed_array_member_access(member: &ChainMember<'_, '_>) -> bool {
    matches!(member, ChainMember::ComputedMember(expression)
        if matches!(&expression.expression, Expression::NumericLiteral(_))
    )
}

fn has_arrow_or_function_expression_arg(call: &AstNode<'_, '_, CallExpression<'_>>) -> bool {
    call.as_ref().arguments.iter().any(|argument| {
        matches!(&argument, Argument::ArrowFunctionExpression(_) | Argument::FunctionExpression(_))
    })
}

fn has_simple_arguments<'a>(call: &AstNode<'_, 'a, CallExpression<'a>>) -> bool {
    call.arguments().iter().all(|argument| SimpleArgument::new(&argument).is_simple())
}

/// In order to detect those cases, we use an heuristic: if the first
/// node is an identifier with the name starting with a capital
/// letter or just a sequence of _$. The rationale is that they are
/// likely to be factories.
fn is_factory(token: &str) -> bool {
    let mut bytes = token.bytes();

    match bytes.next() {
        // Any sequence of '$' or '_' characters
        Some(b'_' | b'$') => bytes.all(|b| matches!(b, b'_' | b'$')),
        Some(c) => c.is_ascii_uppercase(),
        _ => false,
    }
}

/// Here we check if the length of the groups exceeds the cutoff or there are comments
/// This function is the inverse of the prettier function
/// [Prettier applies]: <https://github.com/prettier/prettier/blob/a043ac0d733c4d53f980aa73807a63fc914f23bd/src/language-js/print/member-chain.js#L342>
pub fn is_member_call_chain<'a>(
    expression: &AstNode<'_, 'a, CallExpression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    MemberChain::from_call_expression(expression, f).tail.is_member_call_chain()
}

fn has_short_name(name: &str, tab_width: u8) -> bool {
    name.width() <= tab_width as usize
}

fn chain_members_iter<'a, 'b>(
    root: &'b AstNode<'b, 'a, CallExpression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> impl Iterator<Item = ChainMember<'a, 'b>> {
    // The members are in the arena, as each one is the parent of the next one
    let allocator = f.allocator();
    let mut is_root = true;
    let mut next: Option<AstNode<'b, 'a, Expression<'a>>> = None;

    iter::from_fn(move || {
        let handle_call_expression =
            |position: CallExpressionPosition,
             expr: &'b AstNode<'b, 'a, CallExpression<'a>>,
             next: &mut Option<AstNode<'b, 'a, Expression<'a>>>| {
                let callee = expr.callee();

                let is_chain = callee.is_member_expression() || callee.is_call_expression();

                if is_chain {
                    *next = Some(callee);
                }

                ChainMember::CallExpression { expression: expr, position }
            };

        if is_root {
            is_root = false;
            return Some(handle_call_expression(CallExpressionPosition::End, root, &mut next));
        }

        let expression = next.take()?;

        // The parens of a pure annotation too (`is_limited_pure_annotation_target`)
        if is_cast_target(expression.span(), f)
            || (f.comments().is_preceded_by_pure_comment(expression.span().start)
                && expression.needs_parentheses(f))
        {
            return ChainMember::Node(expression.in_arena(allocator)).into();
        }

        // A nested `ChainExpression` whose parentheses do not survive
        // (e.g. the head of `(a?.b!)?.c`) is transparent:
        // flatten through it so the whole chain is laid out as one, matching Prettier's `printMemberChain`.
        // The type-cast case is already handled above:
        // on the first iteration `chain` is `expression` itself,
        // and a `ChainElement` can never be another `ChainExpression`, so no re-check is needed here.
        let mut node = expression.as_kind();
        while let AstNodeKind::ChainExpression(chain) = node {
            if chain.needs_parentheses(f) {
                break;
            }
            node = chain.in_arena(allocator).expression().as_kind();
        }

        let member = match node {
            AstNodeKind::CallExpression(expr) => {
                let callee = expr.callee();
                let is_chain = callee.is_member_expression() || callee.is_call_expression();
                let position = if is_chain {
                    CallExpressionPosition::Middle
                } else {
                    CallExpressionPosition::Start
                };
                handle_call_expression(position, expr.in_arena(allocator), &mut next)
            }
            AstNodeKind::StaticMemberExpression(expr) => {
                let expr = expr.in_arena(allocator);
                next = Some(expr.object());
                ChainMember::StaticMember(expr)
            }
            AstNodeKind::PrivateFieldExpression(expr) => {
                let expr = expr.in_arena(allocator);
                next = Some(expr.object());
                ChainMember::PrivateField(expr)
            }
            AstNodeKind::ComputedMemberExpression(expr) => {
                let expr = expr.in_arena(allocator);
                next = Some(expr.object());
                ChainMember::ComputedMember(expr)
            }
            AstNodeKind::TSNonNullExpression(expr) => {
                let expr = expr.in_arena(allocator);
                next = Some(expr.expression());
                ChainMember::TSNonNullExpression(expr)
            }
            _ => ChainMember::Node(expression.in_arena(allocator)),
        };

        Some(member)
    })
}
