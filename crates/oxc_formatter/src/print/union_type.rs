//! NOTE: This printer deliberately stays on Prettier 3.8-style expansion (one member per line with leading `|`)
//! and will probably NOT follow Prettier 3.9's fit-to-width rewrite
//! (prettier#18827: collapse when it fits).
//!
//! Not final yet, but that is the working assumption:
//! the per-member layout is the diff-friendly output, and the rewrite is still contested upstream (prettier#19733, open).
//! The hold is DIVERGENCES.md#union-annotation-flat-retry (annotation and alias positions).
//! The remaining `typescript/union/**` conformance failures are that cluster plus the documented comment-placement divergences.
//! Current plan: intersection types unify INTO this printer's layout (see the NOTE in `intersection_type.rs`).

use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_formatter_core::SourceText;
use oxc_span::GetSpan;

use crate::{
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    format_args,
    formatter::{
        Comments, JsFormatter,
        prelude::*,
        trivia::{
            FormatLeadingComments, FormatTrailingComments, is_alignable_block_comment,
            is_jsdoc_comment,
        },
    },
    parentheses::NeedsParentheses,
    print::FormatWrite,
    utils::{
        suppressed::write_suppressed_expression,
        typecast::{BindingComment, outer_leading_comments_len},
    },
    write,
};

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSUnionType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // A suppression comment before the union covers the whole union,
        // decided by the generated `fmt` like any other node (AGENTS.md "Suppression", DIVERGENCES.md#union-suppression-whole);
        // one inside, after a `|`, covers that member (`format_union_types`).
        let types = self.types();
        let is_alias_level = matches!(self.parent(), AstNodes::TSTypeAliasDeclaration(_));
        // The tree-derived comment (layout decisions ask before printing) is the one left to print:
        // a parent that prints a comment before the union by other means than its generated `fmt` breaks this
        debug_assert_eq!(
            first_member_comment(self, f).map(|comment| comment.span),
            f.comments()
                .comments_before(self.span.start)
                .last()
                .filter(|comment| {
                    comment.kind == CommentKind::SingleLineBlock
                        && !comment.followed_by_newline()
                        && f.source_text().all_bytes_match(comment.span.end, self.span.start, |b| {
                            b.is_ascii_whitespace() || b == b'('
                        })
                })
                .map(|comment| comment.span),
            "the union's first member comment from the tree disagrees with the comments left to print"
        );
        // ```ts
        // {
        //   a: string
        // } | null | void
        // ```
        // should be inlined and not be printed in the multi-line variant
        let hugs =
            if is_alias_level { alias_union_hugs(self, f) } else { should_hug_type(self, f) };
        if hugs {
            return format_union_types(&self.types(), Span::default(), true, f);
        }

        // Find the head of the nested union type chain.
        // ```js
        // type Foo = | (| (A | B))
        //                  ^^^^^
        // ```
        // If the current union type is `A | B`
        // - `A | B` is the inner union type of `| (A | B)`
        // - `| (A | B)` is the inner union type of `| (| (A | B))`
        //
        // So the head of the current nested union type chain is `| (| (A | B))`.
        // If we encounter a leading comment when navigating up the chain,
        // we consider the current union type as having leading comments.
        // For a single plain member at the alias level,
        // also collect comments between `|` and the member (see `alias_union_hugs`).
        // A suppression comment there covers the member (`= | /* c */ A`);
        // one before the union never reaches here (the generated `fmt` printed the union verbatim).
        let (leading_comments, suppressed_node_span) =
            if is_alias_level && let Some(member) = single_plain_member(self) {
                let comments = f.context().comments().comments_before(member.span().start);
                let is_suppressed =
                    comments.iter().any(|comment| f.comments().is_suppression_comment(comment));
                (comments, if is_suppressed { member.span() } else { Span::default() })
            } else {
                (f.context().comments().comments_before(self.span().start), Span::default())
            };
        let mut union_type_at_top = self;
        while let AstNodes::TSUnionType(parent) = union_type_at_top.parent()
            && parent.types().len() == 1
        {
            union_type_at_top = parent;
        }

        // Where leading comments print relative to the synthesized leading `|`:
        // comments go behind it, one canonical form regardless of the source shape.
        // ```ts
        // type X = /* c */ A | B_Long;
        // // also
        // type X = | /* c */ A | B_Long;
        // // also
        // type X =
        //   /* c */ A
        //   | B_Long;
        //
        // // will be
        // type X =
        //   | /* c */ A
        //   | B_Long;
        // ```
        // NOTE: Prettier keeps the comment before the `|` for nested single-member paren sources (`| (/* c */ | A ...`),
        // yet reformats that own output into the canonical form above;
        // we normalize directly to the fixed point.
        //
        // Only comments that END their source line stay before the `|`:
        // moving one would force a break between the `|` and its member.
        // ```ts
        // type X = /* c */
        //   A | B_Long;
        //
        // // will be
        // type X =
        //   /* c */
        //   A | B_Long;
        // ```
        // This also keeps own-line comments own-line, and line comments harmless (`| // c` would swallow the member).
        //
        // All-or-nothing: a partial move would reorder comments or split a same-line group,
        // so one line-ending comment keeps the whole list before the `|`.
        //
        // The guard is about the printed `|`.
        // A single plain member prints no operator, so a line-ending BLOCK comment there inlines with the member instead
        // (`= | /* c */\n'A'` gives `= /* c */ 'A'`, matching Prettier).
        // The sibling rule for the formatter-added `(` is `format_outer_leading_comments_and_open_paren`,
        // keyed on the source `(` instead.
        let comment_info = LeadingCommentsInfo::from_comments(leading_comments, f.source_text());
        // The inline ones stay unprinted for the first member's own leading pass,
        // inside its `align(2)` like every other member's (a multi-line comment re-aligns under its `/*`).
        let before_pipe_comments = if comment_info.has_end_of_line_comment {
            leading_comments
        } else {
            &leading_comments[..0]
        };

        // A `?`/`:` branch hugs the operator, like conditional expressions do:
        // its first `|`, or its leading comments, print right behind it,
        // with no break before and no union indent on top of the conditional's alignment
        // (the content must sit one level under `?`)
        // ```ts
        // type T = X extends Y
        //   ? | A
        //     | B
        //   : Z;
        // type T = X extends Y
        //   ? /** c */
        //     A | B
        //   : Z;
        // ```
        let is_conditional_branch = match union_type_at_top.parent() {
            AstNodes::TSConditionalType(conditional) => {
                let span = union_type_at_top.span();
                conditional.true_type.span() == span || conditional.false_type.span() == span
            }
            _ => false,
        };

        let should_indent = {
            let parent = union_type_at_top.parent();

            // These parents have indent for their content, so we don't need to indent here
            match parent {
                AstNodes::TSTypeAliasDeclaration(alias) => {
                    should_indent_alias_union(alias, comment_info, f)
                }
                // The cast site leaves the after-operator comments to this printer
                // and breaks + indents itself only for a riding line comment before the operator
                // (`as_or_satisfies_expression.rs`), printed by now.
                AstNodes::TSAsExpression(cast) => {
                    f.comments().printed_line_comment_after(cast.expression.span().end).is_none()
                }
                AstNodes::TSSatisfiesExpression(cast) => {
                    f.comments().printed_line_comment_after(cast.expression.span().end).is_none()
                }
                AstNodes::TSTypeAssertion(_)
                | AstNodes::TSTupleType(_)
                | AstNodes::TSTypeParameterInstantiation(_) => false,
                AstNodes::TSConditionalType(_) => !is_conditional_branch,
                _ => true,
            }
        };

        let types = format_with(|f| {
            let leading_soft_line_break_or_space = should_indent && before_pipe_comments.is_empty();

            let separator = format_with(|f| {
                if leading_soft_line_break_or_space {
                    write!(f, [soft_line_break_or_space()]);
                }
                write!(f, [token("|"), space()]);
            });

            write!(f, [if_group_breaks(&separator)]);

            format_union_types(&types, suppressed_node_span, false, f);
        });

        let content = format_with(|f| {
            // it is necessary to add parentheses for unions in intersections
            // ```ts
            // type Some = B & (C | A) & D
            // ```
            if self.needs_parentheses(f) {
                return write!(f, [indent(&types), soft_line_break()]);
            }

            let is_inside_complex_tuple_type = match self.parent() {
                AstNodes::TSTupleType(tuple) => tuple.element_types().len() > 1,
                _ => false,
            };

            if is_inside_complex_tuple_type {
                write!(
                    f,
                    [
                        indent(&format_args!(
                            if_group_breaks(&format_args!(token("("), soft_line_break())),
                            types
                        )),
                        soft_line_break(),
                        if_group_breaks(&token(")"))
                    ]
                );
            } else {
                write!(f, [types]);
            }
        });

        let format_inner_content = format_with(|f| {
            let only_type = union_type_at_top.types.len() == 1;
            let has_own_line_comment = comment_info.has_own_line_comment
                || (matches!(union_type_at_top.parent(), AstNodes::TSTypeAliasDeclaration(_))
                    && comment_info.has_line_ending_trailing_non_jsdoc_block_comment);
            // An own-line leading comment breaks BEFORE itself and stays above the first member
            // ```ts
            // type A =
            //   /* c */
            //   | A
            //   | B;
            // ```
            // breaking after instead would hoist the comment onto the `=` line
            // (`type A = /* c */`), which is not own-line anymore and not idempotent.
            // Conditional branches hug instead (no break, see `is_conditional_branch`).
            let breaks_before_comments = (has_own_line_comment
                || (comment_info.has_end_of_line_comment && only_type))
                && !is_conditional_branch;
            write!(
                f,
                [
                    breaks_before_comments.then(soft_line_break),
                    FormatLeadingComments::Comments(before_pipe_comments),
                    group(&content)
                ]
            );
        });

        if should_indent && !self.needs_parentheses(f) {
            write!(f, [group(&indent(&format_inner_content))]);
        } else {
            write!(f, [group(&format_inner_content)]);
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct LeadingCommentsInfo {
    has_own_line_comment: bool,
    has_end_of_line_comment: bool,
    has_line_ending_trailing_non_jsdoc_block_comment: bool,
    has_line_ending_trailing_jsdoc_comment: bool,
    has_alignable_block_comment: bool,
}

impl LeadingCommentsInfo {
    fn from_comments(comments: &[Comment], source_text: SourceText) -> Self {
        let mut info = Self::default();
        for comment in comments {
            info.has_alignable_block_comment |= is_alignable_block_comment(comment, source_text);
            info.has_own_line_comment |= comment.preceded_by_newline();
            info.has_end_of_line_comment |= comment.followed_by_newline();
            info.has_line_ending_trailing_non_jsdoc_block_comment |= comment.is_block()
                && !comment.preceded_by_newline()
                && comment.followed_by_newline()
                && !is_jsdoc_comment(comment);
            info.has_line_ending_trailing_jsdoc_comment |=
                is_line_ending_trailing_jsdoc_comment(comment);
        }
        info
    }
}

/// A trailing (same-line start) jsdoc comment that ends its source line;
/// NOT own-line (that vocabulary means preceded by a newline, see `formatter/trivia.rs`)
pub fn is_line_ending_trailing_jsdoc_comment(comment: &Comment) -> bool {
    is_jsdoc_comment(comment) && !comment.preceded_by_newline() && comment.followed_by_newline()
}

pub fn should_hug_type(node: &AstNode<'_, '_, TSUnionType<'_>>, f: &JsFormatter<'_, '_>) -> bool {
    let types = &node.types;

    if types.len() == 1 {
        return true;
    }

    let has_object_type =
        types.iter().any(|t| matches!(t, TSType::TSTypeLiteral(_) | TSType::TSTypeReference(_)));

    if !has_object_type {
        return false;
    }

    let void_count = types
        .iter()
        .filter(|t| matches!(t, TSType::TSVoidKeyword(_) | TSType::TSNullKeyword(_)))
        .count();

    if types.len() - 1 != void_count {
        return false;
    }

    // `/* comment */ { a: string } | null`
    //  ^^^^^^^^^^^^^
    // A single-line block comment on the union's line goes behind the leading `|` like any other member comment,
    // so we should not hug (`first_member_comment`).
    // A suppressed union prints verbatim, and keeps its layout.
    if first_member_comment(node, f).is_some() && !is_suppressed(node, f) {
        return false;
    }

    // `{ a: string } /* comment */ | null | /* comment */ */ undefined`
    //                ^^^^^^^^^^^^           ^^^^^^^^^^^^
    // Check whether there are comments between the types, if so, we should not hug
    let mut start = node.span.start;
    for t in types {
        if f.comments().has_any_comment_in_range(start, t.span().start) {
            return false;
        }
        start = t.span().end;
    }

    true
}

/// The union's leading comments, derived from the tree (no cursor), so a layout decision gets the same answer before and after printing:
/// the run of comments right before it, only trivia and `(` between each and the next,
/// that end after its parent's start (the parent prints the ones before, as its leading comments:
/// a type predicate's annotation, a conditional type with the union as its check type).
/// A union parent starts after a comment only at the child's kept `(`, which prints it outside.
/// Comments outside kept parentheses are included, the generated `fmt` prints them (`outer_leading_comments_len`).
fn leading_comments<'a>(
    node: &AstNode<'_, '_, TSUnionType<'_>>,
    f: &JsFormatter<'_, 'a>,
) -> &'a [Comment] {
    let start = node.span.start;
    let parent_start = node.parent().span().start;
    let before = f.context().comments().all_comments_before(start);
    let mut first = before.len();
    let mut gap_end = start;
    while let Some(comment) = first.checked_sub(1).map(|index| &before[index])
        && comment.span.end > parent_start
        && f.source_text()
            .all_bytes_match(comment.span.end, gap_end, |b| b.is_ascii_whitespace() || b == b'(')
    {
        first -= 1;
        gap_end = comment.span.start;
    }
    &before[first..]
}

/// The comment the union prints behind its leading `|`, as its first member's:
/// its last leading comment, a single-line block on its line, inside kept parentheses.
/// A `(` in between is one the union drops (DIVERGENCES.md#union-hug-comment-before-dropped-paren).
/// `TSUnionType::write` asserts in debug builds that it is the comment left for it to print.
pub fn first_member_comment<'a>(
    node: &AstNode<'_, '_, TSUnionType<'_>>,
    f: &JsFormatter<'_, 'a>,
) -> Option<&'a Comment> {
    let mut leading = leading_comments(node, f);
    if node.needs_parentheses(f) {
        leading = &leading[outer_leading_comments_len(leading, node.span.start, f)..];
    }
    leading.last().filter(|comment| {
        comment.kind == CommentKind::SingleLineBlock && !comment.followed_by_newline()
    })
}

/// Position-based variant of the generated `fmt`'s `is_span_suppressed`
/// (`AssignmentLike`'s operator line run is among the leading comments, its mark is not needed).
fn is_suppressed(node: &AstNode<'_, '_, TSUnionType<'_>>, f: &JsFormatter<'_, '_>) -> bool {
    let comments = f.comments();
    leading_comments(node, f).iter().any(|comment| comments.is_suppression_comment(comment))
        || comments.has_any_trailing_suppression_comment(node.span.end)
}

/// Whether `ty` is a union that runs this printer.
/// A suppressed one prints verbatim through the generic path,
/// and its parent lays it out like any other type (`AssignmentLike`, the cast site).
pub fn union_prints_itself(ty: &TSType<'_>, comments: &Comments) -> bool {
    matches!(ty, TSType::TSUnionType(union) if !comments.is_span_suppressed(union.span))
}

/// Whether an alias-level union owns the break and indentation under the `=`,
/// Prettier's `isUnionType(rightNode) && !shouldHugUnionType(rightNode)`.
/// A suppressed one prints verbatim, a hugged one (`X | null`) inline,
/// and `AssignmentLike` lays both out like any other type.
pub fn alias_union_owns_break(ty: &AstNode<'_, '_, TSType<'_>>, f: &JsFormatter<'_, '_>) -> bool {
    matches!(ty.as_kind(), AstNodeKind::TSUnionType(union)
        if union_prints_itself(ty, f.comments()) && !alias_union_hugs(&union, f))
}

/// The member of `type A = | "VALUE"`, a single-member union that is not parenthesized or nested.
fn single_plain_member<'a, 'b>(union: &'b TSUnionType<'a>) -> Option<&'b TSType<'a>> {
    match union.types.as_slice() {
        [ty] if !matches!(ty, TSType::TSParenthesizedType(_) | TSType::TSUnionType(_)) => Some(ty),
        _ => None,
    }
}

/// Whether an alias-level union prints inline through the hug shortcut (`X | null`),
/// with no break or indentation of its own.
///
/// This and [`alias_union_breaks_after_operator`] are asked by `AssignmentLike::layout` and again by `TSUnionType::write`,
/// and must answer the same: no comment before the union may print in between.
fn alias_union_hugs(union: &AstNode<'_, '_, TSUnionType<'_>>, f: &JsFormatter<'_, '_>) -> bool {
    if !should_hug_type(union, f) {
        return false;
    }
    // Several members keep the hug: a line-ending leading comment never changes how they are laid out.
    if union.types.len() != 1 {
        return true;
    }
    // A single member's line-ending leading comments go through the normal union path,
    // so they are printed with correct indentation.
    // ```ts
    // type A =
    //   /** JSDoc */
    //   | 'VALUE';
    // ```
    let has_comment_before_pipe = f.comments().has_leading_own_line_comment(union.span.start);
    // ```ts
    // type A = |
    //   // Comment
    //   'VALUE';
    // ```
    let has_comment_after_pipe = single_plain_member(union)
        .is_some_and(|ty| f.comments().has_leading_own_line_comment(ty.span().start));
    !has_comment_before_pipe && !has_comment_after_pipe
}

/// End of a type alias's left-hand side:
/// after the type parameters when present, after the name otherwise.
pub fn type_alias_left_end(decl: &TSTypeAliasDeclaration) -> u32 {
    decl.type_parameters
        .as_ref()
        .map_or(decl.id.span.end, |type_parameters| type_parameters.span.end)
}

/// Whether an alias-level union relies on the assignment's operator-side break + indent
/// instead of owning them itself (`should_indent_alias_union` is the negation).
/// True when a comment ends the `=` line, or a multi-line `*`-aligned block comment leads the union
/// (`AssignmentLike::right_has_leading_alignable_block_comment` chose the break):
/// - a trailing own-line JSDoc comment, still pending for the union's leading-comments pass
///   the caller decides the comment range to scan, which differs per site
///   ```ts
///   type A = (/** ... */
///   | A
///   | B);
///   ```
/// - an end-of-line comment already consumed by the assignment's left side
///   (hence a printed-comments check, usable after write_left has run);
///   any comment ending the `=` line counts, eol block comments included
///   (`type A = // c` and `type A = /* c */ // c`)
pub fn alias_union_breaks_after_operator(
    decl: &TSTypeAliasDeclaration,
    has_line_ending_trailing_jsdoc_comment: bool,
    comments: &Comments,
) -> bool {
    has_line_ending_trailing_jsdoc_comment
        || comments.printed_comments().last().is_some_and(|comment| {
            comment.span.start > type_alias_left_end(decl) && comment.followed_by_newline()
        })
}

fn should_indent_alias_union<'a>(
    alias: &AstNode<'_, 'a, TSTypeAliasDeclaration<'a>>,
    comment_info: LeadingCommentsInfo,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    !alias_union_breaks_after_operator(
        alias,
        comment_info.has_line_ending_trailing_jsdoc_comment
            || comment_info.has_alignable_block_comment,
        f.comments(),
    )
}

fn format_union_types<'a>(
    node: &AstNode<'_, 'a, ArenaVec<'a, TSType<'a>>>,
    mut suppressed_node_span: Span,
    should_hug: bool,
    f: &mut JsFormatter<'_, 'a>,
) {
    let mut node_iter = node.iter().peekable();
    while let Some(element) = node_iter.next() {
        let element_span = element.span();
        if suppressed_node_span == element_span
            || f.comments().has_trailing_suppression_comment(element_span.end)
        {
            write_suppressed_expression(
                element_span,
                element.needs_parentheses(f),
                BindingComment::Outside,
                f,
            );
        } else if should_hug {
            write!(f, [element]);
        } else {
            write!(f, [align(2, &element)]);
        }

        if let Some(next_node_span) = node_iter.peek().map(GetSpan::span) {
            let comments_before_separator =
                f.context().comments().comments_before_character(element_span.end, b'|');

            // The next member's suppression comment: own-line before its `|` (hoisted below) or after it.
            // Not this member's same-line trailing run (`| A // prettier-ignore`), which is A's;
            // both views start at the same cursor, so the run is the leading slice of the next member's comments.
            let same_line_trailing_count =
                comments_before_separator.iter().take_while(|c| !c.preceded_by_newline()).count();
            let comments = f.context().comments();
            if comments
                .comments_before_iter(next_node_span.start)
                .skip(same_line_trailing_count)
                .any(|comment| comments.is_suppression_comment(comment))
            {
                suppressed_node_span = next_node_span;
            }

            FormatTrailingComments::Comments(comments_before_separator).fmt(f);

            // ```ts
            // type Some = A |
            // // comment
            // B
            // ```
            // to
            // ```ts
            // type Some =
            // | A
            // // comment
            // | B
            // ```
            // If there is a leading own line comment between `|` and the next node, we need to put printing comments
            // before `|` instead of after it.
            //
            // NOTE: this is the same hoist rule as `format_hoisted_leading_comments`, but it must stay trailing-style:
            // Prettier preserves a blank line before the comment in union chains (`lines_before`-driven),
            // while collapsing it in binary-like chains (leading-style).
            // One shared rendering would diverge on one of the two.
            //
            // The asymmetry is an attachment artifact on Prettier's side:
            // only its trailing-comment printer preserves the empty line (`printTrailingComment`),
            // and this comment attaches as trailing there, leading in binary-like chains.
            //
            // A block comment on the line of the `|` stays behind it, with the next member.
            if f.comments().has_line_or_own_line_comment(next_node_span.start) {
                let comments = f.context().comments().comments_before(next_node_span.start);
                FormatTrailingComments::Comments(comments).fmt(f);
            }

            if should_hug {
                write!(f, [space()]);
            } else {
                write!(f, [soft_line_break_or_space()]);
            }
            write!(f, ["|"]);
        } else if let AstNodes::TSUnionType(parent) = element.parent()
            && parent.needs_parentheses(f)
        {
            // ```ts
            // type Foo = (
            // | "thing1" // comment1
            // | "thing2" // comment2
            //            ^^^^^^^^^^^ the following logic is to print comment2,
            // )[]; // comment 3
            //```
            // TODO: We may need to tweak `AstNode<'_, 'a, ArenaVec<'a, T>>` iterator as some of Vec's last elements should have the following span.
            let comments = f.context().comments().end_of_line_comments_after(element_span.end);
            write!(f, FormatTrailingComments::Comments(comments));
        }

        if node_iter.peek().is_some() {
            write!(f, space());
        }
    }
}
