use std::ops::Deref;

use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_span::GetSpan;

use crate::{
    Format,
    ast_nodes::{AstNode, AstNodes},
    formatter::{prelude::*, trivia::FormatTrailingComments},
    ir_transform::sort_imports_chunk,
    print::{
        is_empty_block,
        semicolon::{OptionalSemicolon, suppressed_statement_content_end},
    },
    utils::{
        is_dropped_statement, statement_span,
        string::{FormatLiteralStringToken, StringLiteralParentKind},
        suppressed::write_suppressed_content,
    },
    write,
};

use super::FormatWrite;

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, Program<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // BOM: JS is the exception to the entries-own-the-strip rule.
        // `format_program` is AST-in (the formatter never owns pre-parse text)
        // and oxc_parser lexes U+FEFF as whitespace itself.
        // Detect at print time, re-emit once at byte 0.
        let has_bom = oxc_formatter_core::spec::split_bom(f.source_text().as_str()).0;

        write!(
            f,
            [has_bom.then_some(text("\u{feff}")), FormatProgramBody(self), hard_line_break()]
        );
    }
}

/// A program without its envelope (BOM, trailing newline): the embedded root of [`crate::format_to_ir`],
/// whose host owns the layout around it.
pub struct FormatProgramBody<'a, 'b>(pub &'b AstNode<'b, 'a, Program<'a>>);

impl<'a> Format<'a, JsFormatContext<'a>> for FormatProgramBody<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let program = self.0;
        let format_trailing_comments = format_with(|f| {
            write!(
                f,
                FormatTrailingComments::Comments(f.context().comments().unprinted_comments())
            );
        });

        write!(
            f,
            [
                program.hashbang(),
                program.directives(),
                FormatStatementsWithImports(&program.body()),
                format_trailing_comments
            ]
        );
    }
}

pub(super) struct FormatStatementsWithImports<'a, 'b>(
    pub &'b AstNode<'b, 'a, ArenaVec<'a, Statement<'a>>>,
);

impl<'a, 'b> Deref for FormatStatementsWithImports<'a, 'b> {
    type Target = AstNode<'b, 'a, ArenaVec<'a, Statement<'a>>>;
    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatStatementsWithImports<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let import_sort_enabled = f.options().sort_imports.is_some();

        let mut join = f.join_nodes_with_hardline();

        let mut stmts_iter = self.iter().filter(|stmt| !is_dropped_statement(stmt.as_ref()));
        while let Some(mut stmt) = stmts_iter.next() {
            // Suppressed imports are emitted verbatim and act as partition boundaries,
            // so they are excluded from the sortable run.
            if import_sort_enabled
                && matches!(stmt.as_ref(), Statement::ImportDeclaration(_))
                && !is_import_suppressed(&stmt, join.fmt())
            {
                let next_stmt = format_import_decls_with_sort(&stmt, &mut stmts_iter, &mut join);
                match next_stmt {
                    Some(next_stmt) => stmt = next_stmt,
                    None => break,
                }
            }

            join.entry(statement_span(stmt.as_ref()), &stmt);
        }
    }
}

/// Collect a run of consecutive `ImportDeclaration`s from `stmts_iter`, format them using `join`,
/// then sort them in place.
///
/// Returns the next statement after the run of `ImportDeclaration`s, or `None` if there are no more statements.
///
/// The caller must already have verified that `sort_imports` option is enabled.
///
/// # Panics
/// Panics if `sort_imports` option is not enabled.
//
// `#[cold]` because most statements aren't `ImportDeclaration`s.
// Also, when there *are* lots of `ImportDeclaration`s, they tend to all be grouped together.
// This function consumes the whole run, so is unlikely to be called more than once, even in files with lots of imports.
#[cold]
fn format_import_decls_with_sort<'a, 'iter>(
    stmt: &AstNode<'_, 'a, Statement<'a>>,
    stmts_iter: &mut impl Iterator<Item = AstNode<'iter, 'a, Statement<'a>>>,
    join: &mut JoinNodesBuilder<'_, '_, 'a, Line>,
) -> Option<AstNode<'iter, 'a, Statement<'a>>> {
    // Output inter-statement separator separately, so `chunk_start` points
    // to start of IR for the `ImportDeclaration` itself
    join.separator_no_entry(stmt.span());
    let chunk_start = join.fmt().elements().len();

    // Output first `ImportDeclaration`
    join.entry_no_separator(stmt);

    // The first import was already written above, so start the count at 1.
    // A suppressed `ImportDeclaration` ends the run:
    // its verbatim IR has no `JsLabels::ImportDeclaration` label, so the sort transform can't see it as an import.
    let mut count = 1;
    let mut next_stmt = None;
    for stmt in stmts_iter {
        if let Statement::ImportDeclaration(decl) = stmt.as_ref() {
            if is_import_suppressed(&stmt, join.fmt()) {
                next_stmt = Some(stmt);
                break;
            }
            join.entry(decl.span, &stmt);
            count += 1;
        } else {
            next_stmt = Some(stmt);
            break;
        }
    }

    // A single-import run is already in order, so skip the transform.
    if count >= 2 {
        sort_imports_chunk(join.fmt_mut(), chunk_start);
    }

    next_stmt
}

/// An `ImportDeclaration` is suppressed if it has a leading or trailing suppression comment,
/// which causes it to be emitted verbatim and act as a partition boundary, excluding it from the sortable run.
fn is_import_suppressed(stmt: &AstNode<'_, '_, Statement<'_>>, f: &JsFormatter<'_, '_>) -> bool {
    f.comments()
        .is_node_suppressed(stmt.span(), || suppressed_statement_content_end(stmt.as_ref(), f))
}

impl<'a> Format<'a, JsFormatContext<'a>> for AstNode<'_, 'a, ArenaVec<'a, Directive<'a>>> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let Some(last_directive) = self.last() else {
            // No directives, no extra new line
            return;
        };

        // if next_sibling's first leading_trivia has more than one new_line,
        // we should add an extra empty line at the end of the last directive, for example:
        //```js
        // "use strict"; <- first leading new_line
        //  			 <- second leading new_line
        // function foo() {
        //
        // }
        //```
        // so we should keep an extra empty line after the last directive.

        // If the last directive has a trailing comment, `lines_after` stops at the first
        // non-whitespace character (`/`) and returns 0 before counting any newlines.
        // Only the LAST directive is checked here
        // (between-directive blanks go through `get_lines_before`, which is not subject to this hazard);
        // the per-comment-kind pins live in `tests/fixtures/js/directives/issue-21152*.js`, one file each.
        let check_pos = f
            .context()
            .comments()
            .end_of_line_comments_after(last_directive.span.end)
            .last()
            .map_or(last_directive.span.end, |c| c.span.end);
        // Nothing to separate when no statement follows
        let has_statement = match last_directive.parent() {
            AstNodes::Program(program) => !is_empty_block(&program.body),
            AstNodes::FunctionBody(body) => !is_empty_block(&body.statements),
            _ => true,
        };
        let need_extra_empty_line = has_statement && f.source_text().lines_after(check_pos) > 1;

        let mut join = f.join_nodes_with_hardline();
        for directive in self {
            // Decided here like a statement (`write_suppressed_statement`), so a suppressed directive's `;` follows `semi`
            let content_end = directive.expression.span.end;
            join.entry(
                directive.span,
                &format_with(|f| {
                    if f.comments().is_node_suppressed(directive.span, || Some(content_end)) {
                        directive.format_leading_comments(f);
                        write_suppressed_content(
                            directive.span,
                            Some(content_end),
                            OptionalSemicolon,
                            f,
                        );
                        directive.format_trailing_comments(f);
                    } else {
                        directive.fmt(f);
                    }
                }),
            );
        }

        write!(f, if need_extra_empty_line { empty_line() } else { hard_line_break() });
        f.context_mut().comments_mut().set_comment_may_wait(false);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, Directive<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(
            f,
            [
                FormatLiteralStringToken::new(
                    f.source_text().text_for(&self.expression),
                    /* jsx */
                    false,
                    StringLiteralParentKind::Directive,
                ),
                OptionalSemicolon
            ]
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, Hashbang<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["#!", text(self.value().as_str().trim_end())]);

        // The line break separates it from what follows; alone, it ends with the code (`onclick="#!a"` stays on its line)
        match f.source_text().lines_after(self.span.end) {
            0 => {}
            1 => write!(f, [hard_line_break()]),
            _ => write!(f, [empty_line()]),
        }
    }
}
