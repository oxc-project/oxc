use std::ops::Deref;

use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};

use crate::{
    Semicolons, TrailingSeparator,
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    formatter::{
        prelude::*,
        separated::FormatSeparatedIter,
        trivia::{
            FormatLeadingComments, FormatTrailingComments, format_leading_comments,
            format_trailing_comments,
        },
    },
    parentheses::NeedsParentheses,
    print::{
        block_statement::is_empty_block,
        function::{
            function_content_end, function_signature_end, should_group_function_parameters,
        },
        semicolon::{
            OptionalSemicolon, right_edge_leaf_end, trailing_comments_to_move_behind_semicolon,
        },
    },
    utils::{
        assignment_like::AssignmentLike,
        expression::{
            expression_comments_start, is_member_expression_without_chain_wrappers,
            outer_comments_end, paren_block_start,
        },
        format_node_without_trailing_comments::{
            FormatExpressionWithoutTrailingComments, FormatNodeWithoutTrailingComments,
            format_content_hiding_comments_after, format_content_without_comments_after,
        },
        is_keyword_property_key,
        object::{format_property_key, property_key_end, should_preserve_quote},
        statement_body::{
            FormatBeforeOpener, write_comments_before_opener, write_head_body_separator,
        },
        suppressed::write_suppressed_content,
        typecast::{BindingComment, breaks_line},
    },
    write,
};

use super::{
    FormatWrite,
    type_parameters::{FormatTSTypeParameters, FormatTSTypeParametersOptions},
};

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ClassBody<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if f.options().quote_properties.is_consistent() {
            let quote_needed = self.body.iter().any(|element| {
                element.property_key().is_some_and(|key| should_preserve_quote(key, f))
            });
            f.context_mut().push_quote_needed(quote_needed);
        }

        write!(f, ["{", block_indent(&self.body()), "}"]);

        if f.options().quote_properties.is_consistent() {
            f.context_mut().pop_quote_needed();
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for AstNode<'_, 'a, ArenaVec<'a, ClassElement<'a>>> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // Join class elements with hard line breaks between them
        let mut join = f.join_nodes_with_hardline();
        // Iterate through pairs of consecutive elements to handle semicolons properly
        // Each element is paired with the next one (or None for the last element)
        let mut iter = self.iter().peekable();
        while let Some(element) = iter.next() {
            join.entry(element.span(), &(element, iter.peek().copied()));
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>>
    for (AstNode<'_, 'a, ClassElement<'a>>, Option<AstNode<'_, 'a, ClassElement<'a>>>)
{
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        FormatClassElementWithSemicolon::new(&self.0, self.1.as_ref()).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, MethodDefinition<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, [self.decorators()]);

        if let Some(accessibility) = &self.accessibility {
            write!(f, [accessibility.as_str(), space()]);
        }
        if self.r#static {
            write!(f, ["static", space()]);
        }
        if self.r#type.is_abstract() {
            write!(f, ["abstract", space()]);
        }
        if self.r#override {
            write!(f, ["override", space()]);
        }
        match &self.kind {
            MethodDefinitionKind::Constructor | MethodDefinitionKind::Method => {}
            MethodDefinitionKind::Get => {
                write!(f, ["get", space()]);
            }
            MethodDefinitionKind::Set => {
                write!(f, ["set", space()]);
            }
        }
        let value = self.value();

        if value.r#async {
            write!(f, ["async", space()]);
        }
        if value.generator {
            write!(f, "*");
        }
        format_property_key(&self.key(), f);

        format_grouped_parameters_with_return_type_for_method(
            value.type_parameters(),
            value.this_param.as_deref(),
            &value.params(),
            value.return_type(),
            f,
        );

        if let Some(body) = &value.body() {
            write!(f, [space(), body]);
            return;
        }

        // A bodyless method is an overload / abstract / ambient signature
        // (`FunctionType::TSEmptyBodyFunctionExpression` or an abstract method)
        // and always takes its semicolon.
        // Same-line comments between the signature and the source `;` move behind it
        // like Prettier (`m(): void /* c */;` -> `m(): void; /* c */`);
        // own-line ones defer to the next element's leading pass, like every other semicolon-terminated site.
        let node_end = self.span.end;
        let comments = f.context().comments().comments_before(node_end);
        if !comments.is_empty() {
            let content_end = function_signature_end(&value, f);
            if let Some(trailing_comments) =
                trailing_comments_to_move_behind_semicolon(f, content_end, node_end)
            {
                write!(f, [OptionalSemicolon, FormatTrailingComments::Comments(trailing_comments)]);
                return;
            }
        }
        write!(f, [FormatTrailingComments::Comments(comments), OptionalSemicolon]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, PropertyDefinition<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        AssignmentLike::PropertyDefinition(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, PrivateIdentifier<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["#", text_without_whitespace(self.name().as_str())]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, StaticBlock<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["static", space(), "{"]);

        if is_empty_block(&self.body) {
            write!(f, [format_dangling_comments(self.span).with_block_indent()]);
        } else {
            write!(f, [block_indent(&self.body())]);
        }

        write!(f, "}");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, AccessorProperty<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        AssignmentLike::AccessorProperty(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSIndexSignature<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.r#static {
            write!(f, ["static", space()]);
        }
        if self.readonly {
            write!(f, ["readonly", space()]);
        }
        let is_class = matches!(self.parent(), AstNodes::ClassBody(_));
        write!(
            f,
            [
                "[",
                group(&soft_block_indent(&self.parameter())),
                "]",
                self.type_annotation(),
                is_class.then_some(OptionalSemicolon)
            ]
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSIndexSignatureName<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, [text_without_whitespace(self.name().as_str()), self.type_annotation()]);
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for AstNode<'_, 'a, ArenaVec<'a, TSClassImplements<'a>>> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let last_index = self.len().saturating_sub(1);
        let mut joiner = f.join_with(soft_line_break_or_space());

        for (i, heritage) in FormatSeparatedIter::new(self.into_iter(), ",")
            .with_trailing_separator(TrailingSeparator::Disallowed)
            .enumerate()
        {
            if i == last_index {
                // The trailing comments of the last heritage should be printed inside the class declaration
                joiner.entry(&FormatNodeWithoutTrailingComments(&heritage));
            } else {
                joiner.entry(&heritage);
            }
        }
    }
}

/// An `implements` class or an `extends` interface: the comments before its `<` stay there, as a call's
/// (DIVERGENCES.md#callee-arguments-gap-comment).
pub fn write_heritage<'a>(
    name: &(impl Format<'a, JsFormatContext<'a>> + GetSpan),
    type_arguments: Option<AstNode<'_, 'a, TSTypeParameterInstantiation<'a>>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    if let Some(type_arguments) = type_arguments {
        write!(f, [FormatBeforeOpener(name, b'<'), type_arguments]);
    } else {
        write!(f, name);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSClassImplements<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_heritage(&self.expression(), self.type_arguments(), f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ClassHeritage<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, [self.expression(), self.type_arguments()]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, Class<'a>> {
    fn binding_comment(&self) -> BindingComment {
        // No call starts inside its own parens
        BindingComment::InsideUnlessPure
    }

    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.r#type == ClassType::ClassExpression
            && (!self.decorators.is_empty() && self.needs_parentheses(f))
            // The block of its parens indents it already (`write_in_kept_parens`)
            && paren_block_start(&AstNodes::Class(self), f).is_none()
        {
            write!(f, soft_block_indent(&FormatClass(self)));
        } else {
            FormatClass(self).fmt(f);
        }
    }
}

struct FormatClass<'a, 'b>(pub &'b AstNode<'b, 'a, Class<'a>>);

impl<'a, 'b> Deref for FormatClass<'a, 'b> {
    type Target = AstNode<'b, 'a, Class<'a>>;

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatClass<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let decorators = self.decorators();
        let type_parameters = self.type_parameters();
        let heritage = self.heritage();
        let super_class = heritage.as_ref().map(AstNode::<ClassHeritage<'a>>::expression);
        let super_type_arguments =
            heritage.as_ref().and_then(AstNode::<ClassHeritage<'a>>::type_arguments);
        let implements = self.implements();
        let body = self.body();

        // Decorators are handled differently depending on the parent context
        // When the class is exported, the export statement handles decorator formatting
        // to ensure proper placement relative to the export keyword
        if self.is_expression()
            || !matches!(
                self.parent(),
                AstNodes::ExportDeclaration(_) | AstNodes::ExportDefaultDeclaration(_)
            )
        {
            write!(f, decorators);
        }

        if self.declare {
            write!(f, ["declare", space()]);
        }
        if self.r#abstract {
            write!(f, ["abstract", space()]);
        }

        write!(f, "class");

        let head = format_with(|f| {
            if let Some(id) = self.id() {
                write!(f, space());
                if type_parameters.is_none() {
                    // The id's trailing pass would claim an end-of-line comment
                    // and flush it past the body's `{`, or past a heritage keyword;
                    // leave it for the head-body separator or the split below.
                    FormatNodeWithoutTrailingComments(&id).fmt(f);
                } else {
                    write!(f, FormatBeforeOpener(&id, b'<'));
                }
            }

            if let Some(type_parameters) = &type_parameters {
                let type_parameters_id = Some(f.group_id("type_parameters"));
                write!(
                    f,
                    FormatTSTypeParameters::new(
                        type_parameters,
                        FormatTSTypeParametersOptions {
                            group_id: type_parameters_id,
                            is_type_or_interface_decl: false
                        }
                    )
                );
            }

            // Handle comments that appear between the class name and the extends keyword.
            // This is specifically for preserving comments in patterns like:
            //   class A // comment 1
            //     // comment 2
            //     extends B {}
            //
            // The logic here ensures these comments are formatted as trailing comments
            // after the class name, maintaining their position before the extends clause.
            // Only those before the first heritage keyword: the ones after it lead the heritage (`extends // c` + break + `B`),
            // so `B` still starts the line after an own-line one (FORMATTER_POLICY "Comment placement")
            let first_heritage = super_class
                .as_ref()
                .map(|super_class| super_class.span().start)
                .or_else(|| implements.first().map(|implements| implements.span().start));
            if let Some(first_heritage) = first_heritage {
                let (comments, _) = f.context().comments().split_at_token_before(first_heritage);
                if comments.iter().any(Comment::preceded_by_newline) {
                    indent(&FormatTrailingComments::Comments(comments)).fmt(f);
                } else {
                    FormatTrailingComments::Comments(comments).fmt(f);
                }
            }
        });

        let group_mode = should_group(self, f);

        let format_heritage_clauses = format_with(|f| {
            if let Some(extends) = super_class {
                // Format the extends clause with its expression and optional type arguments
                let format_super = format_with(|f| {
                    let type_arguments = super_type_arguments;

                    if type_arguments.is_some() {
                        // They stay before the `<`, as a call's (DIVERGENCES.md#callee-arguments-gap-comment)
                        FormatExpressionWithoutTrailingComments(&extends).fmt(f);
                        write_comments_before_opener(extends.span().end, b'<', f);
                    } else if implements.is_empty() {
                        FormatExpressionWithoutTrailingComments(&extends).fmt(f);
                        // A line or an own-line comment prints before the body's `{` (`write_head_body_separator`)
                        let comments = f.context().comments().comments_before(body.span.start);
                        if !comments.iter().any(breaks_line) {
                            f.context_mut()
                                .comments_mut()
                                .carry_suppression(comments, body.span.start);
                            FormatTrailingComments::Comments(comments).fmt(f);
                        }
                    } else {
                        extends.fmt(f);
                    }

                    // After the superclass and its own parens: `extends (B<T>)` would make `B<T>` the superclass
                    if let Some(type_arguments) = type_arguments {
                        if implements.is_empty() {
                            FormatNodeWithoutTrailingComments(&type_arguments).fmt(f);
                        } else {
                            type_arguments.fmt(f);
                        }
                    }
                });

                // The head printed the comments before the keyword
                let own_line_block = has_own_line_block(
                    f.context().comments().comments_before(outer_comments_end(&extends, f)),
                );
                let format_extends = format_with(|f| {
                    write!(f, "extends");
                    if own_line_block {
                        write!(f, hard_line_break());
                    } else {
                        write!(f, space());
                    }
                    write!(f, format_super);
                });

                if group_mode {
                    write!(f, [soft_line_break_or_space(), group(&format_extends)]);
                } else {
                    write!(f, [space(), format_extends]);
                }
            }

            if !implements.is_empty() {
                // After a superclass, those before the keyword lead it; the ones after it lead the first type
                let (leading_comments, after_keyword) =
                    f.context().comments().split_at_token_before(implements[0].span().start);
                let own_line_block = has_own_line_block(after_keyword);

                if usize::from(super_class.is_some()) + implements.len() > 1 {
                    write!(
                        f,
                        [
                            soft_line_break_or_space(),
                            FormatLeadingComments::Comments(leading_comments),
                            (!leading_comments.is_empty()).then_some(hard_line_break()),
                            "implements",
                            group(&soft_line_indent_or_space(&implements))
                        ]
                    );
                } else {
                    let format_inner = format_with(|f| {
                        write!(
                            f,
                            [FormatLeadingComments::Comments(leading_comments), "implements"]
                        );
                        if own_line_block {
                            write!(f, hard_line_break());
                        } else {
                            write!(f, space());
                        }
                        write!(f, implements);
                    });

                    if group_mode {
                        write!(f, [soft_line_break_or_space(), group(&format_inner)]);
                    } else {
                        write!(f, [space(), format_inner]);
                    }
                }
            }
        });

        if group_mode {
            let indented = format_with(|f| write!(f, [head, indent(&format_heritage_clauses)]));

            let heritage_id = f.group_id("heritageGroup");
            write!(f, [group(&indented).with_group_id(Some(heritage_id)), space()]);

            if !body.body.is_empty() {
                write!(f, [if_group_breaks(&hard_line_break()).with_group_id(Some(heritage_id))]);
            }
        } else {
            write!(f, [head, format_heritage_clauses, space()]);
        }

        write_head_body_separator(self.body.span.start, f);

        if body.body.is_empty() {
            write!(f, ["{", format_dangling_comments(self.span).with_block_indent(), "}"]);
        } else {
            body.fmt(f);
        }
    }
}

/// Determines whether class heritage clauses (extends/implements) should be grouped.
///
/// Grouping affects how line breaks are handled - grouped elements try to fit
/// on the same line but break together if they don't fit.
///
/// Heritage clauses are grouped when:
/// 1. Superclass and/or implements are more than one
/// 2. Superclass is a member expression and has no type arguments
///    (an assignment's class too, DIVERGENCES.md#assignment-class-heritage)
/// 3. Implements is a qualified name and has no type arguments
/// 4. There are comments in the heritage clause area
/// 5. There are trailing line comments after type parameters
fn should_group<'a>(class: &AstNode<'_, 'a, Class<'a>>, f: &JsFormatter<'_, 'a>) -> bool {
    let heritage = class.heritage.as_ref();
    if heritage.is_none() && class.implements.is_empty() {
        return false;
    }

    if usize::from(heritage.is_some()) + class.implements.len() > 1 {
        return true;
    }

    if heritage.is_some_and(|heritage| {
        heritage.type_arguments.is_none()
            && is_member_expression_without_chain_wrappers(&heritage.expression)
    }) || class.implements.first().is_some_and(|implements| {
        implements.type_arguments.is_none() && implements.expression.is_qualified_name()
    }) {
        return true;
    }

    let comments = f.comments();

    let super_class_span = class.heritage().map(|heritage| {
        let expression = heritage.expression();
        Span::new(expression_comments_start(&expression, f), expression.span().end)
    });
    // Without an id the span walk below sees nothing before the first heritage
    let first_heritage = super_class_span
        .map(|span| span.start)
        .or_else(|| class.implements.first().map(|implements| implements.span().start));
    if class.id.is_none()
        && class.type_parameters.is_none()
        && first_heritage.is_some_and(|start| comments.has_comment_before(start))
    {
        return true;
    }

    let id_span = class.id.as_ref().map(GetSpan::span);
    let type_parameters_span = class.type_parameters.as_ref().map(|t| t.span);
    let super_type_arguments_span =
        heritage.and_then(|heritage| heritage.type_arguments.as_deref()).map(GetSpan::span);
    let implements_span = class.implements.first().map(GetSpan::span);

    let spans = [
        id_span,
        type_parameters_span,
        super_class_span,
        super_type_arguments_span,
        implements_span,
    ];

    let mut spans_iter = spans.iter().flatten().peekable();

    while let Some(span) = spans_iter.next() {
        if let Some(next_span) = spans_iter.peek() {
            // Check if there are comments between the current span and the next one
            if comments.has_comment_in_range(span.end, next_span.start) {
                // If there are comments, we should group the heritage clauses
                return true;
            }
        } else {
            break;
        }
    }
    false
}

pub struct FormatClassElementWithSemicolon<'a, 'b> {
    element: &'b AstNode<'b, 'a, ClassElement<'a>>,
    next_element: Option<&'b AstNode<'b, 'a, ClassElement<'a>>>,
}

impl<'a, 'b> FormatClassElementWithSemicolon<'a, 'b> {
    pub fn new(
        element: &'b AstNode<'b, 'a, ClassElement<'a>>,
        next_element: Option<&'b AstNode<'b, 'a, ClassElement<'a>>>,
    ) -> Self {
        Self { element, next_element }
    }

    fn needs_semicolon(&self) -> bool {
        let Self { element, next_element, .. } = self;

        if let ClassElement::PropertyDefinition(def) = element.as_ref()
            && def.value.is_none()
            && def.type_annotation.is_none()
            && is_keyword_property_key(&def.key)
        {
            return true;
        }

        let Some(next_element) = next_element else { return false };

        // When the name starts with `[`, `in` or `instanceof`.
        // NOTE: These only continue a previous property with a value (`x = a` + `in`, `x = a` + `[b]`),
        // but kept regardless of it like Prettier, an unneeded `;` is harmless.
        let starts_with_hazard = next_element.computed()
            || next_element.property_key().is_some_and(is_binary_keyword_key);
        match next_element.as_ref() {
            // Or the generator token
            ClassElement::MethodDefinition(def) if !def.value.r#async => {
                (starts_with_hazard
                    && !(def.kind.is_accessor()
                        || def.r#static
                        || def.accessibility.is_some()
                        || def.r#override))
                    || def.value.generator
            }
            ClassElement::PropertyDefinition(def) => {
                starts_with_hazard
                    && !(def.accessibility.is_some()
                        || def.r#static
                        || def.declare
                        || def.r#override
                        || def.readonly)
            }
            ClassElement::AccessorProperty(def) => {
                starts_with_hazard
                    && !(def.accessibility.is_some() || def.r#static || def.r#override)
            }
            ClassElement::TSIndexSignature(_) => true,
            _ => false,
        }
    }
}

/// `in` or `instanceof` would continue the previous property's value as a binary operator.
/// A string key may be printed unquoted, so it is checked by its value.
/// See DIVERGENCES.md#string-binary-keyword-class-key
/// An own-line block comment right after a heritage keyword keeps its line:
/// inlined (`extends /* c */` + break), a second pass would glue the type to it.
/// A `//` inlines (`extends // c` + break), as Prettier prints it, and stays put.
pub fn has_own_line_block(after_keyword: &[Comment]) -> bool {
    after_keyword.iter().any(|c| c.is_block() && c.preceded_by_newline())
}

fn is_binary_keyword_key(key: &PropertyKey<'_>) -> bool {
    match key {
        PropertyKey::StaticIdentifier(ident) => matches!(ident.name.as_str(), "in" | "instanceof"),
        PropertyKey::StaticStringLiteral(literal) => {
            literal.value == "in" || literal.value == "instanceof"
        }
        _ => false,
    }
}

impl<'a> FormatClassElementWithSemicolon<'a, '_> {
    /// Where the element's content ends and its `;` takes over, for the kinds that take one:
    /// a property's value (the chain leaf, like an expression statement), type annotation or key,
    /// a bodyless method's signature, an index signature's type.
    /// A definite/optional marker may sit between it and the `;` (`z? /* e */;`);
    /// a comment there still ends up behind the semicolon like Prettier.
    fn content_end(&self, f: &JsFormatter<'_, 'a>) -> Option<u32> {
        let (value_end, type_annotation, key) = match self.element.as_kind() {
            AstNodeKind::PropertyDefinition(def) => (
                def.value().map(|value| right_edge_leaf_end(&value, f)),
                &def.inner().type_annotation,
                &def.inner().key,
            ),
            AstNodeKind::AccessorProperty(def) => (
                def.value().map(|value| right_edge_leaf_end(&value, f)),
                &def.inner().type_annotation,
                &def.inner().key,
            ),
            AstNodeKind::MethodDefinition(def) => return function_content_end(&def.value, f),
            AstNodeKind::TSIndexSignature(def) => return Some(def.type_annotation.span.end),
            _ => return None,
        };
        Some(
            value_end
                .or_else(|| type_annotation.as_ref().map(|ta| ta.span.end))
                .unwrap_or_else(|| property_key_end(key, f)),
        )
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatClassElementWithSemicolon<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let element = self.element;
        let span = element.span();
        let is_property = matches!(
            element.as_ref(),
            ClassElement::PropertyDefinition(_) | ClassElement::AccessorProperty(_)
        );
        let needs_semi = is_property
            && match f.options().semicolons {
                Semicolons::Always => true,
                Semicolons::AsNeeded => self.needs_semicolon(),
            };

        // A suppressed element prints its content verbatim and its terminator stays the formatter's,
        // like a statement (`write_suppressed_statement`); the element's own `fmt` would print the `;` as content.
        let suppressed = f.comments().is_node_suppressed(span, || self.content_end(f));
        if !suppressed && !needs_semi {
            write!(f, element);
            return;
        }

        if suppressed {
            format_leading_comments(span).fmt(f);
            // The verbatim range keeps the source parens the reprint would drop (`p = (q = 1)`),
            // which the comment-move boundary `content_end` stops short of.
            let verbatim_end = self
                .content_end(f)
                .map(|end| f.comments().end_including_source_parens(end, span.end));
            let terminator = format_with(|f| {
                if needs_semi {
                    write!(f, ";");
                } else if !is_property {
                    // A bodyless method / index signature: the formatter's `;`, per `semi`
                    OptionalSemicolon.fmt(f);
                }
            });
            write_suppressed_content(span, verbatim_end, terminator, f);
        } else {
            // Same-line comments between the content end and the source semicolon
            // move behind it like Prettier: `x = 1 /* c */;` -> `x = 1; /* c */`
            // (the class element owns its own semicolon machinery,
            // so this cannot go through `FormatContentWithSemicolon`)
            let node_end = span.end;
            // A property always has a content end
            let content_end = self.content_end(f).unwrap();
            // `node_end` bound: the element may have no source `;` at all
            // (a dropped-paren terminator, `p = (q = 1 /* c */)`).
            // The gate's same-line run moves behind the `;`,
            // own-line comments defer to the next element's leading pass as like statements.
            if let Some(trailing_comments) =
                trailing_comments_to_move_behind_semicolon(f, content_end, node_end)
            {
                format_content_without_comments_after(element, content_end, f);
                write!(f, ";");
                write!(f, FormatTrailingComments::Comments(trailing_comments));
            } else {
                write!(f, [FormatNodeWithoutTrailingComments(element), ";"]);
            }
        }
        format_trailing_comments(element.parent().span(), span, element.following_span_start())
            .fmt(f);
    }
}

/// Based on <https://github.com/prettier/prettier/blob/7584432401a47a26943dd7a9ca9a8e032ead7285/src/language-js/print/function.js#L160-L176>
pub fn format_grouped_parameters_with_return_type_for_method<'a>(
    type_parameters: Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>>,
    this_param: Option<&TSThisParameter<'a>>,
    params: &AstNode<'_, 'a, FormalParameters<'a>>,
    return_type: Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    // The comments behind them print before the `(` (`FormalParameters`)
    write!(f, type_parameters.as_ref().map(FormatNodeWithoutTrailingComments));

    group(&format_with(|f| {
        let format_parameters = params.memoized();
        let format_return_type = return_type
            .as_ref()
            .map(|return_type| {
                // The ones behind it are for the body
                format_with(|f| {
                    format_content_hiding_comments_after(return_type, return_type.span.end, f);
                })
            })
            .memoized();

        // Inspect early, in case the `return_type` is formatted before `parameters`
        // in `should_group_function_parameters`.
        format_parameters.inspect(f);

        let should_break_parameters = should_break_function_parameters(params);
        let should_group_parameters = should_break_parameters
            || should_group_function_parameters(
                type_parameters.as_ref().map(AsRef::as_ref),
                params.parameters_count() + usize::from(this_param.is_some()),
                return_type.as_ref().map(AsRef::as_ref),
                &format_return_type,
                f,
            );

        if should_group_parameters {
            write!(f, [group(&format_parameters).should_expand(should_break_parameters)]);
        } else {
            write!(f, [format_parameters]);
        }

        write!(f, [format_return_type]);
    }))
    .fmt(f);
}

/// Decide if a constructor parameter list should prefer a
/// multi-line layout.
///
/// If there is more than one parameter, and any parameter has a modifier
///   (e.g. a TypeScript parameter property like `public/private/protected`, or
///   `readonly`, etc.), we break the parameters onto multiple lines.
//
/// Examples
/// --------
/// Multiple params with a modifier → break:
///
/// ```ts
/// // input
/// constructor(public x: number, y: number) {}
///
/// // preferred layout
/// constructor(
///   public x: number,
///   y: number,
/// ) {}
/// ```
///
/// Single param with a modifier → keep inline:
///
/// ```ts
/// constructor(private id: string) {}
/// ```
fn should_break_function_parameters<'a>(params: &AstNode<'_, 'a, FormalParameters<'a>>) -> bool {
    params.parameters_count() > 1 && params.items().iter().any(|param| param.has_modifier())
}
