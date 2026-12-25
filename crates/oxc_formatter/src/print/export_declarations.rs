use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_span::GetSpan;

use crate::{
    FormatTrailingCommas,
    ast_nodes::{AstNode, AstNodeKind},
    format_args,
    formatter::{
        JsFormatter,
        prelude::*,
        separated::FormatSeparatedIter,
        trivia::{FormatLeadingComments, FormatTrailingComments},
    },
    print::{
        import_declaration::format_source_with_clause_and_semicolon,
        semicolon::{FormatContentWithSemicolon, OptionalSemicolon, right_edge_leaf_end},
    },
    utils::{decorators_before_export_start, statement_body::FormatBeforeOpener},
    write,
};

use super::FormatWrite;

fn format_export_keyword_with_class_decorators<'a>(
    span: Span,
    keyword: &'static str,
    declaration: &AstNodeKind<'_, 'a>,
    f: &mut JsFormatter<'_, 'a>,
) {
    // `@decorator export class Cls {}`
    //            ^ print leading comments here
    let format_leading_comments = format_with(|f| {
        // This IS the statement's leading pass (the generated one is skipped for the decorator interleaving),
        // so deferred comments need the node bound.
        let comments = f.context().comments().comments_before(span.start);
        FormatLeadingComments::CommentsOfNode(comments, span.start).fmt(f);
    });

    if let AstNodeKind::Class(class) = declaration
        && !class.decorators.is_empty()
        && !class.is_expression()
    {
        // `@decorator export class Cls {}`
        // decorators are placed before the export keyword
        if decorators_before_export_start(&class.decorators, span).is_some() {
            write!(
                f,
                [class.decorators(), hard_line_break(), format_leading_comments, keyword, space()]
            );
        } else {
            // `export @decorator class Cls {}`
            // decorators are placed after the export keyword
            write!(
                f,
                [
                    format_leading_comments,
                    keyword,
                    hard_line_break(),
                    class.decorators(),
                    hard_line_break()
                ]
            );
        }
    } else {
        write!(f, [format_leading_comments, keyword, space()]);
    }
}

/// Formats the `kind { specifiers }` part of
/// - `export { ... }`
/// - and `export { ... } from "..."`
///
/// including the comments around the braces.
fn format_export_specifiers_block<'a>(
    span: Span,
    export_kind: ImportOrExportKind,
    specifiers: &AstNode<'_, 'a, ArenaVec<'a, ExportSpecifier<'a>>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    let needs_space = f.options().bracket_spacing.value();
    if specifiers.is_empty() {
        let comments = f.context().comments().comments_before_character(span.start, b'{');
        let has_line_comment = comments.iter().any(Comment::is_line);
        // Block comment example:
        // Input:  `export /* comment */ {}`
        // Output: `export /* comment */ {}`
        //
        // Line comment example:
        // Input:  `export // comment
        //         {}`
        // Output: `export // comment
        //          {}`
        if !comments.is_empty() {
            write!(
                f,
                [
                    FormatTrailingComments::Comments(comments),
                    has_line_comment.then_some(soft_line_break()),
                    " "
                ]
            );
        }
        write!(f, [export_kind, "{", format_dangling_comments(span).with_block_indent()]);
    } else if specifiers.len() == 1
        && f.comments().comments_before_character(span.start, b'}').is_empty()
    {
        let space = maybe_space(needs_space).memoized();
        write!(f, [export_kind, "{", space, specifiers.first(), space]);
    } else {
        write!(
            f,
            [export_kind, "{", group(&soft_block_indent_with_maybe_space(specifiers, needs_space))]
        );
    }
    write!(f, "}");
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ExportDefaultDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let declaration = self.declaration();
        format_export_keyword_with_class_decorators(
            self.span,
            "export default",
            &declaration.as_kind(),
            f,
        );

        if let Some(expression) = declaration.as_expression() {
            let content_end = right_edge_leaf_end(&expression, f);
            write!(f, FormatContentWithSemicolon::new(&declaration, content_end, self.span.end));
        } else {
            write!(f, declaration);
        }

        self.format_trailing_comments(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ExportAllDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let prefix = format_with(|f| {
            write!(f, ["export", space(), self.export_kind()]);
            if self.exported.is_some() {
                // Before the `*`, not the name
                let comments =
                    f.context().comments().comments_before_character(self.span.start, b'*');
                write!(f, FormatLeadingComments::Comments(comments));
            }
            write!(f, ["*", space()]);
            if let Some(name) = &self.exported() {
                write!(f, ["as", space(), FormatBeforeOpener(name, b'f'), space()]);
            }
            write!(f, ["from", space()]);
        });
        format_source_with_clause_and_semicolon(
            &prefix,
            &self.source(),
            self.with_clause(),
            self.span.end,
            f,
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ExportDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let declaration = self.declaration();
        format_export_keyword_with_class_decorators(self.span, "export", &declaration.as_kind(), f);
        write!(f, declaration);
        // No semicolon here: the declaration prints its own,
        // together with its trailing comments
        self.format_trailing_comments(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ExportNamedDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        self.format_leading_comments(f);
        write!(f, ["export", space()]);
        format_export_specifiers_block(self.span, self.export_kind(), &self.specifiers(), f);
        write!(f, OptionalSemicolon);
        self.format_trailing_comments(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ExportFromDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        self.format_leading_comments(f);
        write!(f, ["export", space()]);
        format_export_specifiers_block(self.span, self.export_kind(), &self.specifiers(), f);

        format_source_with_clause_and_semicolon(
            &format_args!(space(), "from", space()),
            &self.source(),
            self.with_clause(),
            self.span.end,
            f,
        );
        self.format_trailing_comments(f);
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for AstNode<'_, 'a, ArenaVec<'a, ExportSpecifier<'a>>> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let trailing_separator = FormatTrailingCommas::ES5.trailing_separator(f.options());
        f.join_with(soft_line_break_or_space()).entries(
            FormatSeparatedIter::new(self.iter(), ",")
                .with_trailing_separator(trailing_separator)
                .enumerate()
                .map(|(index, specifier)| {
                    format_with(move |f| {
                        // Keep the empty line before the comments of a specifier, except the first one's.
                        let specifier_span = specifier.span();
                        if index > 0
                            && f.context().comments().has_comment_before(specifier_span.start)
                            && f.lines_before(specifier_span) > 1
                        {
                            write!(f, [empty_line()]);
                        }

                        write!(f, specifier);
                    })
                }),
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ExportSpecifier<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let comments = f.context().comments().line_comments_before(self.exported.span().end);
        write!(f, [FormatLeadingComments::Comments(comments)]);

        write!(f, [self.export_kind()]);
        if self.local.span() == self.exported.span() {
            write!(f, self.exported());
        } else {
            write!(f, [self.local(), space(), "as", space(), self.exported()]);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSExportAssignment<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["export =", space(), self.expression(), OptionalSemicolon]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSNamespaceExportDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["export as namespace ", self.id(), OptionalSemicolon]);
    }
}
