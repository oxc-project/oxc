mod embed;

pub use embed::embed_hug;

use unicode_width::UnicodeWidthStr;

use std::cmp;

use oxc_allocator::{ArenaStringBuilder, ArenaVec};
use oxc_ast::ast::*;
use oxc_formatter_core::{Format, FormatElement, IndentWidth, LineEnding};
use oxc_span::{GetSpan, Span};

use crate::{
    ast_nodes::{AstNode, AstNodeIterator},
    format_args,
    formatter::{
        ClassContext,
        prelude::{document::Document, *},
        trivia::{FormatLeadingComments, FormatTrailingComments},
    },
    utils::{
        call_expression::is_test_each_pattern,
        expression::{expression_comments_start, is_member_expression_without_chain_wrappers},
        format_node_without_trailing_comments::{
            FormatExpressionWithoutTrailingComments, FormatNodeWithoutTrailingComments,
        },
        statement_body::write_indented_if,
        tailwindcss::{
            class_context_for_class_list, class_function_context, narrow_class_context,
            write_class_template_element,
        },
        typecast::breaks_line,
    },
    write,
};

use super::FormatWrite;

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TemplateLiteral<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if embed::try_format_template_literal(self, f) {
            return;
        }
        let template = TemplateLike::TemplateLiteral(self);
        write!(f, template);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TaggedTemplateExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // Format the tag and type arguments.
        // Comments between the tag (or type arguments) and the quasi always belong to the quasi
        // as leading comments; suppress the trailing-comment capture on the last node before the quasi
        // so they reach `comments_before` below.
        // ```js
        // foo /* c */
        // `x`;
        // ```
        // Without this, the newline after the comment would make it the tag's trailing comment (end-of-line rule),
        // printing ``foo /* c */`x`;``.
        // Unlike the no-newline form which attaches to the quasi, so formatting is not idempotent.
        if let Some(type_arguments) = self.type_arguments() {
            write!(f, [self.tag(), FormatNodeWithoutTrailingComments(&type_arguments)]);
        } else {
            write!(f, FormatExpressionWithoutTrailingComments(&self.tag()));
        }

        let quasi = self.quasi();

        let comments = f.context().comments().comments_before(quasi.span.start);
        let breaks = comments.iter().any(breaks_line);
        let content = format_with(|f| {
            if !comments.is_empty() {
                // The separator before the first comment is a plain space when the comment starts on the same line,
                // and a soft line break otherwise.
                // ```js
                // foo /* a */ `x`; // same line -> space
                //
                // foo
                // /* b */
                // `x`;             // own line  -> soft line break
                // ```
                // No `group` here:
                // the line elements inside the comments must inherit the enclosing mode,
                // so a comment followed by a newline in the source keeps its line break.
                if comments[0].preceded_by_newline() {
                    write!(f, [soft_line_break()]);
                } else {
                    write!(f, [space()]);
                }
                write!(f, [FormatLeadingComments::Comments(comments)]);
            }

            write!(f, [line_suffix_boundary()]);

            // Check if this is a class-context tag (e.g., tw`flex p-4`) for
            // sorting and/or wrapping.
            let class_ctx_to_push = if f.context().has_class_features() {
                class_function_context(&self.tag, f.options())
            } else {
                None
            };

            if let Some(ctx) = class_ctx_to_push {
                f.context_mut().push_class_context(ctx);
            }

            if embed::try_format_embedded_template(self, f) {
            } else if is_test_each_pattern(&self.tag) && EachTemplateTable::is_table_like(&quasi) {
                let template = &EachTemplateTable::from_template(&quasi, f);
                // Use table formatting
                write!(f, template);
            } else {
                let template = TemplateLike::TemplateLiteral(&quasi);
                write!(f, template);
            }

            if class_ctx_to_push.is_some() {
                f.context_mut().pop_class_context();
            }
        });
        // As a call's arguments (`write_tail_behind_opener_comments`)
        write_indented_if(breaks, &content, f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TemplateElement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // Check if we're in a class context via the stack
        // (handles JSXAttribute, CallExpression, TaggedTemplateExpression, and nested contexts)
        if let Some(ctx) = class_context_for_class_list(self, f) {
            write_class_template_element(self, ctx, f);
        } else {
            write!(f, text(self.value.raw.as_str()));
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSTemplateLiteralType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let template = TemplateLike::TSTemplateLiteralType(self);
        write!(f, template);
    }
}

/// Layout strategy for template element expressions
#[derive(Debug, Clone, Copy)]
enum TemplateElementLayout {
    /// Tries to format the expression on a single line regardless of the print width.
    SingleLine,

    /// Tries to format the expression on a single line but may break the expression if the line otherwise exceeds the print width.
    Fit,
}

/// The indentation derived from a position in the source document. Consists of indentation level and spaces
#[derive(Debug, Copy, Clone, Default)]
pub struct TemplateElementIndention(u32);

impl TemplateElementIndention {
    /// Returns the indentation level
    pub(crate) fn level(self, indent_width: IndentWidth) -> u32 {
        self.0 / u32::from(indent_width.value())
    }

    /// Returns the number of space indents on top of the indent level
    pub(crate) fn align(self, indent_width: IndentWidth) -> u8 {
        let remainder = self.0 % u32::from(indent_width.value());
        remainder.try_into().unwrap_or(u8::MAX)
    }

    /// Computes the indentation after the last new line character.
    pub(crate) fn after_last_new_line(
        text: &str,
        tab_width: u32,
        previous_indention: Self,
    ) -> Self {
        let by_new_line = text.rsplit_once('\n');

        let size = match by_new_line {
            None => previous_indention.0,
            Some((_, after_new_line)) => {
                let mut size: u32 = 0;

                for byte in after_new_line.bytes() {
                    match byte {
                        b'\t' => {
                            // Tabs behave in a way that they are aligned to the nearest
                            // multiple of tab_width:
                            // number of spaces -> added size
                            // 0 -> 4, 1 -> 4, 2 -> 4, 3 -> 4
                            // 4 -> 8, 5 -> 8, 6 -> 8, 7 -> 8 ..
                            // Or in other words, it clips the size to the next multiple of tab width.
                            size = size + tab_width - (size % tab_width);
                        }
                        b' ' => {
                            size += 1;
                        }
                        _ => break,
                    }
                }

                size
            }
        };

        Self(size)
    }
}

/// Unified enum for handling both JS template literals and TS template literal types
pub enum TemplateLike<'a, 'b> {
    TemplateLiteral(&'b AstNode<'b, 'a, TemplateLiteral<'a>>),
    TSTemplateLiteralType(&'b AstNode<'b, 'a, TSTemplateLiteralType<'a>>),
}

impl<'a, 'b> TemplateLike<'a, 'b> {
    #[inline]
    pub fn quasis(&self) -> AstNode<'b, 'a, ArenaVec<'a, TemplateElement<'a>>> {
        match self {
            Self::TemplateLiteral(t) => t.quasis(),
            Self::TSTemplateLiteralType(t) => t.quasis(),
        }
    }
}

/// Iterator that yields template expressions without allocation
enum TemplateExpressionIterator<'a, 'b> {
    Expression(AstNodeIterator<'b, 'a, Expression<'a>>),
    TSType(AstNodeIterator<'b, 'a, TSType<'a>>),
}

impl<'a, 'b> Iterator for TemplateExpressionIterator<'a, 'b> {
    type Item = TemplateExpression<'a, 'b>;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Expression(iter) => iter.next().map(TemplateExpression::Expression),
            Self::TSType(iter) => iter.next().map(TemplateExpression::TSType),
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for TemplateLike<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "`");

        let quasis = self.quasis();
        let mut indention = TemplateElementIndention::default();

        let mut expression_iterator = match self {
            Self::TemplateLiteral(t) => {
                TemplateExpressionIterator::Expression(t.expressions().iter())
            }
            Self::TSTemplateLiteralType(t) => TemplateExpressionIterator::TSType(t.types().iter()),
        };

        // Check if we're in a class context - if so, we need to push expression context.
        // A template outside a class position still pushes its (inactive) context,
        // so its quasis don't pick up the enclosing one.
        let class_ctx = f.context().class_context().copied().map(|ctx| match self {
            Self::TemplateLiteral(t) => narrow_class_context(ctx, t.span, t.ancestors(), f),
            Self::TSTemplateLiteralType(t) => narrow_class_context(ctx, t.span, t.ancestors(), f),
        });

        // When in a class context with preserve_whitespace false, newlines are collapsed
        let class_ctx_collapses_newlines =
            class_ctx.is_some_and(|ctx| ctx.is_active() && !ctx.preserve_whitespace);

        let quasis_len = quasis.len();

        for (i, quasi) in quasis.iter().enumerate() {
            // If in a class context, push context with quasi position for boundary detection
            if let Some(ctx) = class_ctx {
                let is_first = i == 0;
                let is_last = i == quasis_len - 1;
                f.context_mut().push_class_context(ctx.with_quasi_position(is_first, is_last));
            }

            write!(f, quasi);

            // Pop quasi position context
            if class_ctx.is_some() {
                f.context_mut().pop_class_context();
            }

            let quasi_text = quasi.value.raw.as_str();

            if let Some(expr) = expression_iterator.next() {
                // Only calculate indention if newlines are NOT being collapsed
                if !class_ctx_collapses_newlines {
                    let tab_width = u32::from(f.options().indent_width.value());
                    indention = TemplateElementIndention::after_last_new_line(
                        quasi_text, tab_width, indention,
                    );
                }
                // When the class context collapses newlines, treat as if there's no newline
                let after_new_line = !class_ctx_collapses_newlines && quasi_text.ends_with('\n');
                let options = FormatTemplateExpressionOptions { indention, after_new_line };

                // If in a class context, push template expression context with quasi whitespace info
                if let Some(ctx) = class_ctx {
                    let quasi_before_has_trailing_ws =
                        quasi_text.ends_with(|c: char| c.is_ascii_whitespace());
                    let quasi_after_has_leading_ws = quasis.get(i + 1).is_some_and(|q| {
                        q.value.raw.as_str().starts_with(|c: char| c.is_ascii_whitespace())
                    });

                    f.context_mut().push_class_context(ClassContext::template_expression(
                        ctx,
                        quasi_before_has_trailing_ws,
                        quasi_after_has_leading_ws,
                    ));
                }

                FormatTemplateExpression::new(&expr, options).fmt(f);

                // Pop the template expression context
                if class_ctx.is_some() {
                    f.context_mut().pop_class_context();
                }
            }
        }

        write!(f, "`");
    }
}

#[derive(Debug, Copy, Clone, Default)]
pub struct FormatTemplateExpressionOptions {
    /// The indentation to use for this element
    pub(crate) indention: TemplateElementIndention,

    /// Does the last template chunk (text element) end with a new line?
    pub(crate) after_new_line: bool,
}

pub enum TemplateExpression<'a, 'b> {
    Expression(AstNode<'b, 'a, Expression<'a>>),
    TSType(AstNode<'b, 'a, TSType<'a>>),
}

impl TemplateExpression<'_, '_> {
    pub fn as_expression(&self) -> Option<&AstNode<'_, '_, Expression<'_>>> {
        match self {
            Self::Expression(e) => Some(e),
            Self::TSType(_) => None,
        }
    }
}

impl GetSpan for TemplateExpression<'_, '_> {
    fn span(&self) -> Span {
        match self {
            Self::Expression(e) => e.span(),
            Self::TSType(t) => t.span(),
        }
    }
}

pub struct FormatTemplateExpression<'a, 'b> {
    expression: &'b TemplateExpression<'a, 'b>,
    options: FormatTemplateExpressionOptions,
}

impl<'a, 'b> FormatTemplateExpression<'a, 'b> {
    pub fn new(
        expression: &'b TemplateExpression<'a, 'b>,
        options: FormatTemplateExpressionOptions,
    ) -> Self {
        Self { expression, options }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatTemplateExpression<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let options = self.options;

        let mut has_comment_in_expression = false;

        // First, format the expression to check if it will break
        // Special handling for array expressions - force flat mode
        let format_expression = format_once(|f| match self.expression {
            TemplateExpression::Expression(e) => {
                let has_leading_comments = !f
                    .context()
                    .comments()
                    .comments_before(expression_comments_start(e, f))
                    .is_empty();
                // Detect trailing-comment existence BEFORE formatting.
                // JSX may consume its trailing comments during `e.fmt(f)` (inside its `WrapOnBreak` parens),
                // so checking afterward would miss them and skip the indent at the template level.
                // Scanning from `e.span().end` until the next `}` keeps the check scoped to this interpolation.
                // (`comments_after` would over-detect by including later `${...}` comments)
                let has_trailing_comment = !f
                    .context()
                    .comments()
                    .comments_before_character(e.span().end, b'}')
                    .is_empty();
                has_comment_in_expression = has_leading_comments || has_trailing_comment;
                if e.as_ref().is_jsx() {
                    // JSX wraps itself in `WrapOnBreak` parens;
                    // Let it own its leading and trailing comments so line-sensitive directives
                    // (e.g. `eslint-disable-next-line`) stay inside those parens.
                    // `AnyJsxTagWithChildren::format_trailing_comments` handles
                    // the closing `}` boundary when the parent is a template literal.
                    e.fmt(f);
                } else {
                    // The template owns the trailing comments;
                    // the generic trailing comments printing is not `}`-aware and could claim a later `${...}`'s comments,
                    // or defer own-line ones to a leading pass that never runs inside a template, leaking them outside.
                    FormatExpressionWithoutTrailingComments(e).fmt(f);
                }
                // Print the skipped (non-JSX) or unclaimed (JSX) comments before the closing `}`.
                // Scan from the expression's END, its own source may contain `}`.
                let trailing_comments =
                    f.context().comments().comments_before_character(e.span().end, b'}');
                FormatTrailingComments::Comments(trailing_comments).fmt(f);
            }
            TemplateExpression::TSType(t) => write!(f, t),
        });

        // Intern the expression to check if it will break
        let interned_expression = f.intern(&format_expression);

        let layout = if self.expression.has_new_line_in_range(f) {
            TemplateElementLayout::Fit
        } else {
            let will_break = interned_expression.as_ref().is_some_and(FormatElement::will_break);

            // Make sure the expression won't break to prevent reformat issue
            if will_break { TemplateElementLayout::Fit } else { TemplateElementLayout::SingleLine }
        };

        // We don't need to calculate indentation here as it's already tracked in options

        // Format based on layout
        let format_inner = format_with(|f: &mut JsFormatter<'_, 'a>| match layout {
            TemplateElementLayout::SingleLine => {
                // Remove soft line breaks for single-line layout
                if let Some(element) = &interned_expression {
                    f.remove_soft_lines(|f| f.write_element(element.clone()));
                }
            }
            TemplateElementLayout::Fit => {
                // Determine if we should add indentation based on expression complexity
                let indent = self.expression.as_expression().is_some_and(|e| {
                    has_comment_in_expression
                        || match e.as_ref() {
                            Expression::ConditionalExpression(_)
                            | Expression::SequenceExpression(_)
                            | Expression::TSAsExpression(_)
                            | Expression::TSSatisfiesExpression(_)
                            | Expression::BinaryExpression(_)
                            | Expression::LogicalExpression(_)
                            | Expression::Identifier(_) => true,
                            e => is_member_expression_without_chain_wrappers(e),
                        }
                });

                match &interned_expression {
                    Some(element) if indent => {
                        write!(
                            f,
                            [soft_block_indent(&format_with(|f| f.write_element(element.clone())))]
                        );
                    }
                    Some(element) => f.write_element(element.clone()),
                    None => (),
                }
            }
        });

        let format_indented = format_with(|f: &mut JsFormatter<'_, 'a>| {
            if options.after_new_line {
                // Apply dedent_to_root for expressions after newlines
                write!(f, [dedent_to_root(&format_inner)]);
            } else {
                write_with_indention(&format_inner, options.indention, f.options().indent_width, f);
            }
        });

        // Wrap in ${...} with group
        write!(f, [group(&format_args!("${", format_indented, line_suffix_boundary(), "}"))]);
    }
}

impl<'a> TemplateExpression<'a, '_> {
    fn has_new_line_in_range(&self, f: &JsFormatter<'_, 'a>) -> bool {
        let span = self.span();
        f.source_text().has_line_terminator_before(span.start)
            || f.source_text().has_line_terminator_after(span.end)
            || f.source_text().contains_newline(span)
    }
}

/// Writes `content` with the specified `indention`.
fn write_with_indention<'a, Content>(
    content: &Content,
    indention: TemplateElementIndention,
    indent_width: IndentWidth,
    f: &mut JsFormatter<'_, 'a>,
) where
    Content: Format<'a, JsFormatContext<'a>>,
{
    let level = indention.level(indent_width);
    let spaces = indention.align(indent_width);

    if level == 0 && spaces == 0 {
        return write!(f, [content]);
    }

    // Adds as many nested `indent` elements until it reaches the desired indention level.
    let format_indented = format_with(|f| {
        for _ in 0..level {
            f.write_element(FormatElement::Tag(Tag::StartIndent));
        }

        write!(f, [content]);

        for _ in 0..level {
            f.write_element(FormatElement::Tag(Tag::EndIndent));
        }
    });

    // Adds any necessary `align` for spaces not covered by indent level.
    let format_aligned = format_with(|f| {
        if spaces == 0 {
            write!(f, [format_indented]);
        } else {
            write!(f, [align(spaces, &format_indented)]);
        }
    });

    write!(f, [dedent_to_root(&format_aligned)]);
}

#[derive(Debug)]
enum EachTemplateElement<'a> {
    /// A significant value in the test each table. It's a row element.
    Column(EachTemplateColumn<'a>),
    /// Indicates the end of the current row.
    LineBreak,
}

/// Row element containing the column information.
#[derive(Debug)]
struct EachTemplateColumn<'a> {
    /// Formatted text of the column.
    text: &'a str,
    /// Formatted text width.
    width: usize,
    /// Indicates the line break in the text.
    will_break: bool,
}

impl<'a> EachTemplateColumn<'a> {
    fn new(text: &'a str, will_break: bool) -> Self {
        let width = text.width();

        Self { text, width, will_break }
    }
}

struct EachTemplateTableBuilder<'a> {
    /// Holds information about the current row.
    current_row: EachTemplateCurrentRow,
    /// Information about all rows.
    rows: Vec<EachTemplateRow>,
    /// Contains the maximum length of each column of all rows.
    columns_width: Vec<usize>,
    /// Elements for formatting.
    elements: Vec<EachTemplateElement<'a>>,
}

impl<'a> EachTemplateTableBuilder<'a> {
    fn new() -> Self {
        Self {
            current_row: EachTemplateCurrentRow::new(),
            rows: Vec::new(),
            columns_width: Vec::new(),
            elements: Vec::new(),
        }
    }

    fn entry(&mut self, element: EachTemplateElement<'a>) {
        match &element {
            EachTemplateElement::Column(column) => {
                if column.will_break {
                    self.current_row.has_line_break_column = true;
                }

                if !self.current_row.has_line_break_column {
                    self.current_row.column_widths.push(column.width);
                }
            }
            EachTemplateElement::LineBreak => {
                self.next_row();
            }
        }
        self.elements.push(element);
    }

    /// Advance the table state to a new row.
    /// Merge the current row columns width with the table ones if row doesn't contain a line break column.
    fn next_row(&mut self) {
        if !self.current_row.has_line_break_column {
            let table_column_width_iter = self.columns_width.iter_mut();
            let mut row_column_width_iter = self.current_row.column_widths.iter();

            for table_column_width in table_column_width_iter {
                let Some(row_column_width) = row_column_width_iter.next() else { break };
                *table_column_width = cmp::max(*table_column_width, *row_column_width);
            }

            self.columns_width.extend(row_column_width_iter);
        }

        self.rows.push(EachTemplateRow {
            has_line_break_column: self.current_row.has_line_break_column,
        });

        self.current_row.reset();
    }

    fn finish(mut self) -> EachTemplateTable<'a> {
        self.next_row();

        EachTemplateTable {
            rows: self.rows,
            columns_width: self.columns_width,
            elements: self.elements,
        }
    }
}

#[derive(Debug)]
pub struct EachTemplateTable<'a> {
    /// Information about all rows.
    rows: Vec<EachTemplateRow>,
    /// Contains the maximum length of each column of all rows.
    columns_width: Vec<usize>,
    /// Elements for formatting.
    elements: Vec<EachTemplateElement<'a>>,
}

#[derive(Debug)]
struct EachTemplateCurrentRow {
    /// Contains the maximum length of the current column.
    column_widths: Vec<usize>,
    /// Whether the current row contains a column with a line break.
    has_line_break_column: bool,
}

impl EachTemplateCurrentRow {
    fn new() -> Self {
        Self { column_widths: Vec::new(), has_line_break_column: false }
    }

    fn reset(&mut self) {
        self.column_widths.clear();
        self.has_line_break_column = false;
    }
}

#[derive(Debug)]
struct EachTemplateRow {
    /// Whether the current row contains a column with a line break.
    has_line_break_column: bool,
}

/// Separator between columns in a row.
struct EachTemplateSeparator;

impl<'a> Format<'a, JsFormatContext<'a>> for EachTemplateSeparator {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, [token("|")]);
    }
}

impl<'a> EachTemplateTable<'a> {
    /// Whether the template qualifies for table formatting:
    /// Prettier's header check (multiple columns, or one non-empty column name)
    /// reduces to a non-empty trimmed first quasi.
    fn is_table_like(quasi: &TemplateLiteral) -> bool {
        !quasi.quasis[0].value.raw.trim().is_empty()
    }

    pub(crate) fn from_template(
        quasi: &AstNode<'_, 'a, TemplateLiteral<'a>>,
        f: &mut JsFormatter<'_, 'a>,
    ) -> Self {
        let mut builder = EachTemplateTableBuilder::new();

        let mut quasi_iter = quasi.quasis.iter();
        // `unwrap()` is okay, because the template literal is guaranteed to have at least one quasi
        let header = quasi_iter.next().unwrap();
        let header_text = header.value.raw.as_str();

        for column in header_text.split_terminator('|') {
            let trimmed = column.trim();
            let text = f.allocator().alloc_str(trimmed);
            let column = EachTemplateColumn::new(text, false);
            builder.entry(EachTemplateElement::Column(column));
        }

        builder.entry(EachTemplateElement::LineBreak);

        for expr in &quasi.expressions() {
            let options = FormatTemplateExpressionOptions {
                after_new_line: false,
                indention: TemplateElementIndention::default(),
            };

            // Removing the soft line breaks (replaced with a space or removed entirely)
            // "mimics" an infinite print width
            let elements = f.format_to_vec(|f| {
                f.remove_soft_lines(|f| {
                    write!(
                        f,
                        [FormatTemplateExpression::new(
                            &TemplateExpression::Expression(expr),
                            options
                        )]
                    );
                });
            });

            // TODO: The printed text IS the output, not just a width measurement,
            // so a `TailwindClass` inside `expr` (e.g. JSX `className` under `sortTailwindcss`) prints UNSORTED.
            let root = Document::new(elements, f.session().unsorted_tailwind_classes());

            // The text goes back into the document, whose line breaks are always `\n`
            let print_options = f.options().as_print_options().with_line_ending(LineEnding::Lf);
            // TODO: if `unwrap()` panics here, it's a internal error
            let printed = root.print(expr.span().size() as usize, print_options).unwrap();
            let text = f.allocator().alloc_str(&printed.into_code());
            let will_break = text.contains('\n');

            let column = EachTemplateColumn::new(text, will_break);
            builder.entry(EachTemplateElement::Column(column));

            if let Some(quasi) = quasi_iter.next() {
                let quasi_text = quasi.value.raw.as_str();

                // go to the next line if the current element contains a line break
                if quasi_text.contains('\n') {
                    builder.entry(EachTemplateElement::LineBreak);
                }
            }
        }

        builder.finish()
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for EachTemplateTable<'a> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let table_content = format_with(|f| {
            let mut current_column: usize = 0;
            let mut current_row: usize = 0;

            let mut iter = self.elements.iter().peekable();

            write!(f, [hard_line_break()]);

            while let Some(element) = iter.next() {
                let next_item = iter.peek();
                let is_last = next_item.is_none();
                let is_last_in_row =
                    matches!(next_item, Some(EachTemplateElement::LineBreak)) || is_last;

                match element {
                    EachTemplateElement::Column(column) => {
                        let mut content = if current_column != 0
                            && (!is_last_in_row || !column.text.is_empty())
                        {
                            ArenaStringBuilder::from_strs_array_in(
                                [" ", column.text],
                                f.allocator(),
                            )
                        } else {
                            ArenaStringBuilder::from_str_in(column.text, f.allocator())
                        };

                        // align the column based on the maximum column width in the table
                        if !is_last_in_row {
                            if !self.rows[current_row].has_line_break_column {
                                let column_width = self
                                    .columns_width
                                    .get(current_column)
                                    .copied()
                                    .unwrap_or_default();

                                let padding = " ".repeat(column_width.saturating_sub(column.width));

                                content.push_str(&padding);
                            }

                            content.push(' ');
                        }

                        write!(f, [text(content.into_str())]);

                        if !is_last_in_row {
                            write!(f, [EachTemplateSeparator]);
                        }

                        current_column += 1;
                    }
                    EachTemplateElement::LineBreak => {
                        current_column = 0;
                        current_row += 1;

                        if !is_last {
                            write!(f, [hard_line_break()]);
                        }
                    }
                }
            }
        });

        write!(f, ["`", indent(&format_args!(table_content)), hard_line_break(), "`"]);
    }
}
