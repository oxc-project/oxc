use oxc_ast::ast::{
    ArrowFunctionExpression, Comment, Declaration, ExportDefaultDeclarationKind, Expression,
    Statement,
};
use oxc_formatter_core::{Format, GroupId};
use oxc_span::{GetSpan, Span};

use crate::{
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    formatter::{
        JsFormatContext, JsFormatter, JsFormatterExt as _,
        prelude::{format_with, if_group_breaks, if_group_fits_on_line},
        trivia::{FormatTrailingComments, format_leading_comments},
    },
    options::Semicolons,
    parentheses::{NeedsParentheses, is_parenthesized_in_source},
    utils::{
        conditional::is_jsx_chain,
        format_node_without_trailing_comments::format_content_without_comments_after,
        statement_span,
        suppressed::write_suppressed_content,
        typecast::{cast_target_end, is_cast_target},
    },
    write,
};

use super::{
    function::function_content_end, import_declaration::module_source_end,
    jsx::element::AnyJsxTagWithChildren, write_leading_comments_with_asi_guard,
};

pub struct OptionalSemicolon;

impl<'a> Format<'a, JsFormatContext<'a>> for OptionalSemicolon {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        match f.options().semicolons {
            Semicolons::Always => write!(f, ";"),
            Semicolons::AsNeeded => (),
        }
    }
}

/// The Prettier >= 3.9 rule shared by every semicolon-terminated context:
/// same-line trailing comments between the content end and the source `;`
/// are printed behind the semicolon (`foo = 1 /* c */;` -> `foo = 1; /* c */`).
///
/// Returns the comments to print after the semicolon,
/// or `None` when the rule does not apply and the content prints as-is:
/// - no comment between the content and the end of the node (the common case),
/// - no actual `;` and no dropped `)` in the source (ASI):
///   there is nothing to move the comments across;
///   a closing paren in the range counts because those parens are dropped
///   (or re-printed on the statement's own terms),
///   so the comment would trail the whole statement on the next format anyway (prettier#19930),
/// - a trailing suppression comment (`content /* oxfmt-ignore */;`)
///   must stay visible to the content so it preserves its original text.
///
/// `Some` may hold an empty slice (e.g. own-line comments only); the caller
/// still hides the comments from the content and a later pass prints them.
pub fn trailing_comments_to_move_behind_semicolon<'a>(
    f: &JsFormatter<'_, 'a>,
    content_end: u32,
    node_end: u32,
) -> Option<&'a [Comment]> {
    let comments = f.context().comments();
    if !comments.has_comment_in_range(content_end, node_end)
        || !comments.has_semicolon_or_closing_paren_in_range(content_end, node_end)
    {
        return None;
    }
    end_of_line_comments_behind_semicolon(f, content_end)
}

/// The same-line comments after `content_end` that move behind a semicolon,
/// `None` for a trailing suppression comment, which stays visible to the content so it keeps its text.
fn end_of_line_comments_behind_semicolon<'a>(
    f: &JsFormatter<'_, 'a>,
    content_end: u32,
) -> Option<&'a [Comment]> {
    let comments = f.context().comments();
    let trailing_comments = comments.end_of_line_comments_after(content_end);
    if trailing_comments.iter().any(|comment| comments.is_suppression_comment(comment)) {
        return None;
    }
    Some(trailing_comments)
}

/// The content end of a semicolon-terminated site: where parentheses at the right edge are dropped,
/// the semicolon directly follows the content, so trailing comments move behind it even from inside them.
/// Those parentheses are excluded from the rightmost leaf's span but included in its ancestors',
/// so the leaf's end bounds the content (prettier#19893):
///
/// ```js
/// assigned = (a = c /* c */);
/// sum = a + (b // c
/// );
/// // ->
/// assigned = a = c; /* c */
/// sum = a + b; // c
/// ```
///
/// Bounds the content at every semicolon-terminated content site
/// (expression statements, export defaults, variable declarations, class property values, return arguments),
/// and a JSX container's inline decision (`container_inlines`).
/// The walk goes down the right edge, where nothing is printed after the leaf:
/// assignment right-hand sides, arrow expression bodies (prettier#19930 family),
/// conditional alternates and binary/logical right operands.
/// Their printers leave the comments there to the outermost node's trailing pass
/// (`write_right_edge`), so a line comment does not break their groups on the first pass only.
/// It stops where the comment stays inside re-added parens:
/// bodies matching [`arrow_body_keeps_trailing_comment_inside_parens`],
/// a JSX right operand, a conditional printed as a JSX chain, and a JSDoc cast target,
/// which ends past its cast parens (`cast_target_end`);
/// not via `end_including_source_parens`: the walk has no `node_end` bound,
/// and the cast's matching `)` is counted, not the last one in a window.
/// It also stops at a suppressed node, which prints its comments as written,
/// and at a node re-printing its source pair with only same-line block comments inside it,
/// which stay there ([`kept_source_parens_end`]): `x = a & (b | c /* c */);` keeps `c` inside `(b | c)`.
pub fn right_edge_leaf_end<'a>(
    expr: &AstNode<'_, 'a, Expression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> u32 {
    let comments = f.comments();
    let span = expr.span();
    // Fast path: the end only bounds comments in the expression's trailing run of `)`s (the leaf ends in it) or past it,
    // so with none from that run's start to past the `)`s after the expression there is nothing to bound
    let bytes = f.source_text().as_str().as_bytes();
    let is_paren_run = |byte: &u8| byte.is_ascii_whitespace() || *byte == b')';
    let tail_start = bytes[span.start as usize..span.end as usize]
        .iter()
        .rposition(|byte| !is_paren_run(byte))
        .map_or(span.start, |offset| span.start + u32::try_from(offset).unwrap() + 1);
    let parens_end = bytes[span.end as usize..]
        .iter()
        .position(|byte| !is_paren_run(byte))
        .map_or(span.end, |offset| span.end + u32::try_from(offset).unwrap());
    if comments
        .comments_after(tail_start)
        .first()
        .is_none_or(|comment| comment.span.start > parens_end)
    {
        return span.end;
    }

    // The right edge chain, top-down; only a node followed by `)` can re-print a source pair of its own
    let allocator = f.allocator();
    let mut candidates = Vec::new();
    if comments.is_followed_by_closing_paren(span.end) {
        candidates.push(*expr);
    }
    let mut leaf = *expr;
    // The chain's root decided it is no JSX chain, which holds for its nested conditionals
    let mut in_conditional_chain = false;
    loop {
        let kind = leaf.as_kind().in_arena(allocator);
        let next = match kind {
            AstNodeKind::AssignmentExpression(assignment) => assignment.right(),
            AstNodeKind::ArrowFunctionExpression(arrow) => {
                match arrow_right_edge_body(arrow).and_then(|_| arrow.body().as_expression()) {
                    Some(body) => body,
                    None => break,
                }
            }
            AstNodeKind::ConditionalExpression(conditional)
                if in_conditional_chain
                    || !(f.context().source_type().is_jsx() && is_jsx_chain(conditional)) =>
            {
                conditional.alternate()
            }
            AstNodeKind::BinaryExpression(binary) if !binary.right.is_jsx() => binary.right(),
            AstNodeKind::LogicalExpression(logical) if !logical.right.is_jsx() => logical.right(),
            _ => break,
        };
        // Asked only of a node stepped through, the AST check above being the cheaper one
        if is_cast_target(leaf.span(), f) || comments.is_suppressed(leaf.span().start) {
            break;
        }
        in_conditional_chain = matches!(kind, AstNodeKind::ConditionalExpression(_))
            && matches!(next.inner(), Expression::ConditionalExpression(_));
        if comments.is_followed_by_closing_paren(next.span().end) {
            candidates.push(next);
        }
        leaf = next;
    }

    // Bottom-up, so each node sees the end bounded below it: the topmost kept pair wins
    let mut end = cast_target_end(leaf.span(), f)
        .or_else(|| jsx_group_fit_end(&leaf, f))
        .unwrap_or(leaf.span().end);
    for node in candidates.iter().rev() {
        if let Some(close_end) = kept_source_parens_end(node, end, f) {
            end = close_end;
        }
    }
    end
}

/// The position past the closing source paren of `node` when the node re-prints that pair (it needs parentheses)
/// and only same-line block comments sit between `inner_end` (the end bounded below it) and that paren, so they stay inside;
/// `None` otherwise (a line comment rides past the `)`, see [`block_comments_inside_source_parens`]; a suppressed node prints its own).
/// `node` is followed by a `)` (a candidate of the walk).
fn kept_source_parens_end<'a>(
    node: &AstNode<'_, 'a, Expression<'a>>,
    inner_end: u32,
    f: &JsFormatter<'_, 'a>,
) -> Option<u32> {
    let span = node.span();
    let comments = f.comments();
    if comments.is_suppressed(span.start)
        || !node.needs_parentheses(f)
        || !is_parenthesized_in_source(span, node.parent(), f)
    {
        return None;
    }
    let close_end = comments.position_after_character(span.end, b')');
    is_same_line_block_run(comments.comments_in_range(inner_end, close_end)).then_some(close_end)
}

/// Past the source pair of a JSX leaf printing it as a group-fit pair (`AnyJsxTagWithChildren::group_fit_statement_end`):
/// the element prints the comments inside and hands them to the terminator, so they stay visible to it
/// (`const a = (<div /> /* c */);`).
fn jsx_group_fit_end<'a>(
    leaf: &AstNode<'_, 'a, Expression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> Option<u32> {
    let has_group_fit = match leaf.as_kind() {
        AstNodeKind::JSXElement(element) => {
            AnyJsxTagWithChildren::Element(&element).group_fit_statement_end(f).is_some()
        }
        AstNodeKind::JSXFragment(fragment) => {
            AnyJsxTagWithChildren::Fragment(&fragment).group_fit_statement_end(f).is_some()
        }
        _ => false,
    };
    has_group_fit.then(|| f.comments().position_after_character(leaf.span().end, b')'))
}

/// Whether a comment run is non-empty and holds only same-line block comments, the ones a kept pair keeps inside
/// (a line or own-line one rides past the `)`).
pub fn is_same_line_block_run(comments: &[Comment]) -> bool {
    !comments.is_empty()
        && comments.iter().all(|comment| comment.is_block() && !comment.preceded_by_newline())
}

/// An arrow's expression body the [`right_edge_leaf_end`] walk goes down to.
pub fn arrow_right_edge_body<'b, 'a>(
    arrow: &'b ArrowFunctionExpression<'a>,
) -> Option<&'b Expression<'a>> {
    arrow.get_expression().filter(|body| !arrow_body_keeps_trailing_comment_inside_parens(body))
}

/// Whether an arrow expression body's printer re-adds the parentheses
/// AND keeps a trailing comment inside them, stopping the [`right_edge_leaf_end`] walk:
///
/// - sequence/assignment: [`write_trailing_comments_inside_parens`] prints the comment inside
/// - JSX: the parens are a group-fit pair, re-added with the `)` on its own line when multiline;
///   the element prints the comment inside them then, and hands it to the terminator when flat (`group_fit_statement_end`)
///
/// NOT conditional: its parens are formatter-owned (`should_add_parens`) and
/// often absent (object leftmost, broken groups), and its `;` stays on the content's line,
/// so its comments move uniformly.
fn arrow_body_keeps_trailing_comment_inside_parens(body: &Expression<'_>) -> bool {
    matches!(
        body,
        Expression::AssignmentExpression(_)
            | Expression::SequenceExpression(_)
            | Expression::JSXElement(_)
            | Expression::JSXFragment(_)
    )
}

/// Sequence/assignment call this at the end of their `write` to print the comments
/// sitting right before their closing source paren inside the parentheses their parent prints
/// (an arrow body, a return argument; [`write_comments_inside_source_parens`] covers the ones they print themselves).
pub fn write_trailing_comments_inside_parens<'a>(
    f: &mut JsFormatter<'_, 'a>,
    parent: &AstNodes<'_, 'a>,
    node_end: u32,
) {
    if matches!(parent, AstNodes::ArrowFunctionExpression(_) | AstNodes::ReturnStatement(_)) {
        write_comments_before_closing_paren(f, node_end);
    }
}

/// Prints the comments sitting right before the closing source paren after `end`,
/// inside the parentheses, for a node that re-prints them; returns the printed run.
pub fn write_comments_before_closing_paren<'a>(
    f: &mut JsFormatter<'_, 'a>,
    end: u32,
) -> Option<&'a [Comment]> {
    let comments = f.context().comments().comments_before_closing_paren(end)?;
    write!(f, FormatTrailingComments::Comments(comments));
    Some(comments)
}

/// The same-line block comments right before the closing paren of the source pair wrapping the node at `span`,
/// the pair the node re-prints when it needs parentheses (`(a & (b | c /* c */)) !== 1` keeps `c` inside `(b | c)`).
///
/// `None` when the source does not wrap the node (formatter-added parens never take a comment in: `a || b && c /* c */`),
/// and for a run holding a line or own-line comment, which rides past the `)` (the trailing pass prints it).
pub fn block_comments_inside_source_parens<'a>(
    span: Span,
    parent: &AstNodes<'_, 'a>,
    f: &JsFormatter<'_, 'a>,
) -> Option<&'a [Comment]> {
    let comments = f.context().comments().comments_before_closing_paren(span.end)?;
    (is_same_line_block_run(comments) && is_parenthesized_in_source(span, parent, f))
        .then_some(comments)
}

/// The end of `node` past its source pair when it re-prints that pair with block comments inside ([`block_comments_inside_source_parens`]),
/// its span's end otherwise: a site hiding the comments after a node hides from here, or the node cannot print them inside
/// (a callee before its opener, `(a ? b : c /* c */)()`).
pub fn kept_parens_content_end<'a>(
    node: &AstNode<'_, 'a, Expression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> u32 {
    let span = node.span();
    if block_comments_inside_source_parens(span, node.parent(), f).is_some()
        && node.needs_parentheses(f)
    {
        f.comments().position_after_character(span.end, b')')
    } else {
        span.end
    }
}

/// The printing half of [`block_comments_inside_source_parens`], called by a node's generated `fmt` before its `)`.
pub fn write_comments_inside_source_parens<'a>(
    span: Span,
    parent: &AstNodes<'_, 'a>,
    f: &mut JsFormatter<'_, 'a>,
) {
    if let Some(comments) = block_comments_inside_source_parens(span, parent, f) {
        write!(f, FormatTrailingComments::Comments(comments));
    }
}

/// Claims a group-fit pair's `comments` once: prints them inside the pair when the group `group_id` breaks,
/// and hands them to the terminator of the statement ending at `statement_end`, which prints them when it fits
/// ([`write_group_fit_trailing`]).
pub fn write_group_fit_comments<'a>(
    f: &mut JsFormatter<'_, 'a>,
    statement_end: u32,
    group_id: GroupId,
    comments: &dyn Format<'a, JsFormatContext<'a>>,
) {
    if let Some(element) = f.intern(comments) {
        let inside = format_with(|f| f.write_element(element.clone()));
        write!(f, if_group_breaks(&inside).with_group_id(Some(group_id)));
        f.context_mut().set_group_fit_trailing(statement_end, element, group_id);
    }
}

/// Runs `body`, the formatting of the statement ending at `statement_end` (its content end included),
/// with the statement registered as the receiver of a group-fit handoff: it calls [`write_group_fit_trailing`] behind its terminator.
pub fn with_group_fit_receiver<'a, R>(
    f: &mut JsFormatter<'_, 'a>,
    statement_end: u32,
    body: impl FnOnce(&mut JsFormatter<'_, 'a>) -> R,
) -> R {
    f.context_mut().push_group_fit_receiver(statement_end);
    let result = body(f);
    f.context_mut().pop_group_fit_receiver();
    result
}

/// Prints, behind a statement's terminator, the comments a group-fit pair at its end handed off
/// (`JsFormatContext::set_group_fit_trailing`), only when that pair's group fits (it prints them inside when it breaks).
pub fn write_group_fit_trailing(f: &mut JsFormatter<'_, '_>, statement_end: u32) {
    if let Some((comments, group_id)) = f.context_mut().take_group_fit_trailing(statement_end) {
        let comments = format_with(|f| f.write_element(comments.clone()));
        write!(f, if_group_fits_on_line(&comments).with_group_id(Some(group_id)));
    }
}

/// A statement's `;`: the separator an embedded program writes (`TopLevelSemicolons::Separated`)
/// when the statement ends where it goes, with or without a source one; otherwise per `semi`
struct StatementTerminator(bool);

impl<'a> Format<'a, JsFormatContext<'a>> for StatementTerminator {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.0 {
            write!(f, ";");
        } else {
            write!(f, OptionalSemicolon);
        }
    }
}

/// Formats `content` followed by an `OptionalSemicolon`,
/// printing the content's trailing comments after the semicolon like Prettier:
/// `foo = 1 /* c */;` -> `foo = 1; /* c */`
///
/// In these statement-terminator contexts the semicolon directly follows the content in the output
/// where source parentheses at the end are dropped (`(a = c /* c */);`), so the comments move even from inside them;
/// a pair the output keeps holds its block comments (the right edge walk stops there, [`right_edge_leaf_end`]).
/// Return/throw arguments: see `ReturnAndThrowStatement`.
///
/// Own-line comments before the semicolon are left for the next node's leading-comments pass,
/// also like Prettier.
pub struct FormatContentWithSemicolon<'b, T> {
    content: &'b T,
    /// End position of the content; comments between it and the semicolon
    /// move behind the semicolon.
    content_end: u32,
    /// End position of the whole node, after the semicolon if it exists.
    node_end: u32,
}

impl<'b, T> FormatContentWithSemicolon<'b, T> {
    pub fn new(content: &'b T, content_end: u32, node_end: u32) -> Self {
        Self { content, content_end, node_end }
    }
}

impl<'a, T> Format<'a, JsFormatContext<'a>> for FormatContentWithSemicolon<'_, T>
where
    T: Format<'a, JsFormatContext<'a>>,
{
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let separator = f.context_mut().take_separator_at(self.node_end);
        let semicolon = StatementTerminator(separator);
        let trailing_comments = if separator {
            end_of_line_comments_behind_semicolon(f, self.content_end)
        } else {
            trailing_comments_to_move_behind_semicolon(f, self.content_end, self.node_end)
        };
        let Some(trailing_comments) = trailing_comments else {
            write!(f, [self.content, semicolon]);
            write_group_fit_trailing(f, self.node_end);
            return;
        };

        // Hide the trailing comments while formatting the content.
        // So they are not printed before the semicolon.
        format_content_without_comments_after(self.content, self.content_end, f);

        write!(f, semicolon);
        write_group_fit_trailing(f, self.node_end);
        write!(f, FormatTrailingComments::Comments(trailing_comments));
    }
}

/// Prints a statement when it is suppressed (`oxfmt-ignore` / `prettier-ignore`, leading or trailing comment)
/// and returns whether it was: its leading comments, then the source text up to its content end,
/// then the formatter's terminator like every other statement (`StatementTerminator`, the token-class table in AGENTS.md).
/// A statement without a terminator of its own prints its whole span.
/// Any site printing a statement outside the generated `Statement` fmt (an `if` consequent before `else`)
/// must call this first, or the generic verbatim path prints the source `;` regardless of `semi`.
/// Same-line comments after the content print behind the terminator (`write_suppressed_content`),
/// own-line ones are left for the next node's leading pass;
/// the caller (the generated `Statement` fmt) prints the trailing comments.
pub fn write_suppressed_statement<'a>(
    stmt: &AstNode<'_, 'a, Statement<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) -> bool {
    let span = statement_span(stmt.as_ref());
    if !f.comments().is_node_suppressed(span, || suppressed_statement_content_end(stmt.as_ref(), f))
    {
        return false;
    }
    match &stmt.as_kind() {
        // The `semi: false` ASI guard goes before a leading type cast comment, verbatim or not:
        // Prettier's `printIgnored` puts it after and breaks the cast (DIVERGENCES.md#suppressed-cast-comment-asi-guard)
        AstNodeKind::ExpressionStatement(stmt) => {
            write_leading_comments_with_asi_guard(stmt, true, f);
        }
        _ => format_leading_comments(span).fmt(f),
    }
    let content_end = suppressed_statement_content_end(stmt.as_ref(), f);
    // A statement without a terminator of its own leaves the separator to the program
    let separator = content_end.is_some() && f.context_mut().take_separator_at(stmt.span().end);
    write_suppressed_content(span, content_end, StatementTerminator(separator), f);
    true
}

#[expect(clippy::cast_possible_truncation)]
const RETURN_KEYWORD_LEN: u32 = "return".len() as u32;
#[expect(clippy::cast_possible_truncation)]
const DEBUGGER_KEYWORD_LEN: u32 = "debugger".len() as u32;
#[expect(clippy::cast_possible_truncation)]
const BREAK_KEYWORD_LEN: u32 = "break".len() as u32;
#[expect(clippy::cast_possible_truncation)]
const CONTINUE_KEYWORD_LEN: u32 = "continue".len() as u32;

/// Where a suppressed statement's content ends and the formatter's terminator takes over:
/// the last content token (extended over dropped source parens), the keyword for a bare `return`/`break`/`continue`/`debugger`.
/// `None` for a statement without a terminator of its own (a block, a declaration with a body, ...);
/// a statement ending in a body answers for its rightmost body.
/// Mirrors the `;`-printing sites of the reprint (`FormatContentWithSemicolon` / `OptionalSemicolon`): keep them in step.
/// Same terminator, NOT the same content end, and not to be unified:
/// the reprint's is the comment-move boundary (chain leaf, cast target),
/// this one is the token end past the source parens the reprint drops (`p = (q = 1)`).
pub fn suppressed_statement_content_end(
    stmt: &Statement<'_>,
    f: &JsFormatter<'_, '_>,
) -> Option<u32> {
    let span = stmt.span();
    let content_end = match stmt {
        Statement::ExpressionStatement(s) => Some(s.expression.span().end),
        Statement::ReturnStatement(s) => Some(
            s.argument
                .as_ref()
                .map_or(span.start + RETURN_KEYWORD_LEN, |argument| argument.span().end),
        ),
        Statement::ThrowStatement(s) => Some(s.argument.span().end),
        Statement::DoWhileStatement(s) => Some(s.test.span().end),
        Statement::DebuggerStatement(_) => Some(span.start + DEBUGGER_KEYWORD_LEN),
        Statement::BreakStatement(s) => {
            Some(s.label.as_ref().map_or(span.start + BREAK_KEYWORD_LEN, |label| label.span.end))
        }
        Statement::ContinueStatement(s) => {
            Some(s.label.as_ref().map_or(span.start + CONTINUE_KEYWORD_LEN, |label| label.span.end))
        }
        Statement::ImportDeclaration(s) => {
            Some(module_source_end(&s.source, s.with_clause.as_deref()))
        }
        Statement::ExportAllDeclaration(s) => {
            Some(module_source_end(&s.source, s.with_clause.as_deref()))
        }
        Statement::ExportFromDeclaration(s) => {
            Some(module_source_end(&s.source, s.with_clause.as_deref()))
        }
        Statement::ExportNamedDeclaration(s) => {
            // `export { a }`: the `}` after the last specifier (or the `{`)
            let from = s.specifiers.last().map_or(span.start, |specifier| specifier.span.end);
            Some(f.comments().position_after_character(from, b'}'))
        }
        Statement::ExportDefaultDeclaration(s) => match &s.declaration {
            ExportDefaultDeclarationKind::FunctionDeclaration(function) => {
                function_content_end(function, f)
            }
            ExportDefaultDeclarationKind::ClassDeclaration(_)
            | ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => None,
            expression => Some(expression.span().end),
        },
        Statement::ExportDeclaration(s) => declaration_content_end(&s.declaration, f),
        Statement::TSExportAssignment(s) => Some(s.expression.span().end),
        Statement::TSNamespaceExportDeclaration(s) => Some(s.id.span.end),
        Statement::IfStatement(s) => {
            suppressed_statement_content_end(s.alternate.as_ref().unwrap_or(&s.consequent), f)
        }
        Statement::WhileStatement(s) => suppressed_statement_content_end(&s.body, f),
        Statement::WithStatement(s) => suppressed_statement_content_end(&s.body, f),
        Statement::ForStatement(s) => suppressed_statement_content_end(&s.body, f),
        Statement::ForInStatement(s) => suppressed_statement_content_end(&s.body, f),
        Statement::ForOfStatement(s) => suppressed_statement_content_end(&s.body, f),
        Statement::LabeledStatement(s) => suppressed_statement_content_end(&s.body, f),
        _ => stmt.as_declaration().and_then(|declaration| declaration_content_end(declaration, f)),
    };
    // Extended once here for every kind (a no-op where no `)` can follow the content),
    // so no arm has to remember it.
    content_end.map(|end| f.comments().end_including_source_parens(end, span.end))
}

/// [`suppressed_statement_content_end`] for a declaration (also behind `export`):
/// the last declarator, a type alias's type, a bodyless (`declare`) function's signature,
/// a bodyless `declare module "m"` (through its `with { ... }` attributes, if any).
fn declaration_content_end(declaration: &Declaration<'_>, f: &JsFormatter<'_, '_>) -> Option<u32> {
    match declaration {
        // `VariableDeclaration` always has at least one declarator
        Declaration::VariableDeclaration(s) => Some(s.declarations.last().unwrap().span.end),
        Declaration::FunctionDeclaration(function) => function_content_end(function, f),
        Declaration::TSTypeAliasDeclaration(s) => Some(s.type_annotation.span().end),
        Declaration::TSImportEqualsDeclaration(s) => Some(s.module_reference.span().end),
        Declaration::TSExternalModuleDeclaration(s) if s.body.is_none() => {
            Some(module_source_end(&s.id, s.attributes.as_deref()))
        }
        _ => None,
    }
}
