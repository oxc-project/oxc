use std::ops::Deref;

use oxc_ast::ast::*;

use super::{
    FormatWrite, arrow_function_expression::FunctionCacheMode, block_statement::is_empty_block,
};
use crate::{
    ObjectWrap,
    ast_nodes::AstNode,
    best_fitting, format_args,
    formatter::prelude::*,
    print::semicolon::OptionalSemicolon,
    utils::{
        format_node_without_trailing_comments::{
            FormatNodeWithoutTrailingComments, format_content_hiding_comments_after,
        },
        statement_body::{FormatBeforeOpener, write_head_body_separator},
    },
    write,
};

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, Function<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        FormatFunction::new(self).fmt(f);
    }
}

pub struct FormatFunction<'a, 'b> {
    pub function: &'b AstNode<'b, 'a, Function<'a>>,
    pub cache_mode: FunctionCacheMode,
}

impl<'a, 'b> Deref for FormatFunction<'a, 'b> {
    type Target = AstNode<'b, 'a, Function<'a>>;

    fn deref(&self) -> &Self::Target {
        self.function
    }
}

impl<'a, 'b> FormatFunction<'a, 'b> {
    pub fn new(function: &'b AstNode<'b, 'a, Function<'a>>) -> Self {
        Self { function, cache_mode: FunctionCacheMode::NoCache }
    }

    pub fn new_cached(function: &'b AstNode<'b, 'a, Function<'a>>) -> Self {
        Self { function, cache_mode: FunctionCacheMode::Cache }
    }

    #[inline]
    pub fn format(&self, f: &mut JsFormatter<'_, 'a>) {
        let head = format_with(|f| {
            write!(
                f,
                [
                    self.declare.then_some("declare "),
                    self.r#async.then_some("async "),
                    "function",
                    self.generator().then_some("*"),
                    space(),
                ]
            );
            // The common case, no comment up to the `(`
            if !f.comments().has_comment_before(self.params.span.start) {
                return write!(f, [self.id(), group(&self.type_parameters())]);
            }
            // The comments before the `<` or `(` stay there, as a call's
            if let Some(id) = &self.id() {
                let opener = if self.type_parameters.is_some() { b'<' } else { b'(' };
                write!(f, FormatBeforeOpener(id, opener));
            }
            let type_parameters = self.type_parameters();
            write!(f, group(&type_parameters.as_ref().map(FormatNodeWithoutTrailingComments)));
        });
        FormatContentWithCacheMode::new(self.span, head, self.cache_mode).fmt(f);

        let format_parameters =
            FormatContentWithCacheMode::new(self.params.span, self.params(), self.cache_mode);

        let format_return_type = self.return_type().map(|return_type| {
            let content = format_with(move |f| {
                // The ones behind it are for the body
                format_content_hiding_comments_after(&return_type, return_type.span.end, f);
            });
            FormatContentWithCacheMode::new(return_type.span, content, self.cache_mode)
        });

        write!(
            f,
            [group(&format_with(|f| {
                write_parameters_and_return_type(
                    self.type_parameters.as_deref(),
                    self.params.parameters_count() + usize::from(self.this_param.is_some()),
                    self.return_type.as_deref(),
                    &format_parameters,
                    &format_return_type,
                    f,
                );
            }))]
        );

        if let Some(body) = self.body() {
            write!(f, [space(), FormatContentWithCacheMode::new(body.span, body, self.cache_mode)]);
        }

        if self.is_ts_declare_function() {
            write!(f, [OptionalSemicolon]);
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatFunction<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        self.format(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, FunctionBody<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_head_body_separator(self.span.start, f);

        let statements = self.statements();
        let directives = self.directives();
        if is_empty_block(&statements) && directives.is_empty() {
            write!(f, ["{", format_dangling_comments(self.span).with_block_indent(), "}"]);
        } else {
            let preserved_objects = f.context().preserved_objects();
            write!(f, ["{", block_indent(&format_args!(directives, statements)), "}"]);
            f.context_mut().set_preserved_objects(preserved_objects);
        }
    }
}

/// `type_parameters`, `parameter_count` and `return_type` decide the layout of `parameters` and `formatted_return_type`.
///
/// Grouping the parameters has the effect that the return type will break first.
pub fn write_parameters_and_return_type<'a>(
    type_parameters: Option<&TSTypeParameterDeclaration<'a>>,
    parameter_count: usize,
    return_type: Option<&TSTypeAnnotation<'a>>,
    parameters: &impl Format<'a, JsFormatContext<'a>>,
    formatted_return_type: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    // Both are written more than once, in this order: each claims its comments
    let parameters = &parameters.memoized();
    parameters.inspect(f);

    let may_group = parameter_count == 1
        && type_parameters.is_none_or(|type_parameters| match &type_parameters.params[..] {
            [] => true,
            [only] => only.constraint.is_none() && only.default.is_none(),
            _ => false,
        });
    let Some(return_type) = return_type.filter(|_| may_group) else {
        return write!(f, [parameters, formatted_return_type]);
    };

    let comments = f.comments().snapshot();
    let preserved_objects = f.context().preserved_objects();
    let memoized_return_type = &formatted_return_type.memoized();
    let will_break = memoized_return_type.inspect(f).will_break();

    let is_object =
        matches!(return_type.type_annotation, TSType::TSTypeLiteral(_) | TSType::TSMappedType(_));
    if is_object
        || (f.options().object_wrap == ObjectWrap::Preserve
            && hugs_object_type(&return_type.type_annotation))
    {
        return write!(f, [group(parameters), memoized_return_type]);
    }
    if !will_break {
        return write!(f, [parameters, memoized_return_type]);
    }

    // A function head is printed again from the cache, its comments gone: this goes with it
    let key = Span::empty(return_type.span.start);
    let collapsed = if f.context().preserved_objects() == preserved_objects {
        f.context().get_cached_element(&key)
    } else {
        let collapsed = f.format_collapsed(comments, formatted_return_type);
        if let Some(collapsed) = &collapsed {
            f.context_mut().cache_element(&key, collapsed.clone());
        }
        collapsed
    };

    // Broken by something else too
    let Some(collapsed) = collapsed.filter(|collapsed| !collapsed.will_break()) else {
        return write!(f, [group(parameters), memoized_return_type]);
    };
    if parameters.inspect(f).will_break() {
        return write!(f, [parameters, memoized_return_type]);
    }

    let probe = format_with(|f| {
        write!(f, [parameters]);
        f.write_element(collapsed.clone());
    });
    let content = format_with(|f| write!(f, [parameters, memoized_return_type]));
    write!(f, [expand_parent(), best_fitting!(content, group(&probe).probe(), content)]);
}

/// Whether `ty` prints up to the `{` of an object on its first line: `Promise<{ ... }>`, `{ ... }[]`.
fn hugs_object_type(ty: &TSType<'_>) -> bool {
    match ty {
        TSType::TSTypeLiteral(literal) => !literal.members.is_empty(),
        TSType::TSMappedType(_) => true,
        TSType::TSArrayType(array) => hugs_object_type(&array.element_type),
        TSType::TSTypeReference(reference) => {
            matches!(&reference.type_arguments, Some(arguments) if arguments.params.len() == 1 && hugs_object_type(&arguments.params[0]))
        }
        _ => false,
    }
}

/// A wrapper that formats content and caches the result based on the given cache mode.
///
/// It is useful in cases like in arguments of [`super::call_like_expression`] because it allows printing a node
/// a few times to find a proper layout.
/// However, the current architecture of the formatter isn't able to do things like this,
/// because it will cause the comments printed after the first printing to be lost in the
/// subsequent printing, because comments only can be printed once.
/// This wrapper solves this problem by caching the result of the first printing
/// and reusing it in the subsequent printing.
pub struct FormatContentWithCacheMode<T> {
    key: Span,
    content: T,
    cache_mode: FunctionCacheMode,
}

impl<T> FormatContentWithCacheMode<T> {
    pub fn new(key: Span, content: T, cache_mode: FunctionCacheMode) -> Self {
        Self { key, content, cache_mode }
    }
}

impl<'a, T> Format<'a, JsFormatContext<'a>> for FormatContentWithCacheMode<T>
where
    T: Format<'a, JsFormatContext<'a>>,
{
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        if matches!(self.cache_mode, FunctionCacheMode::NoCache) {
            self.content.fmt(f);
        } else if let Some(grouped) = f.context().get_cached_element(&self.key) {
            f.write_element(grouped);
        } else if let Some(grouped) = f.intern(&self.content) {
            f.context_mut().cache_element(&self.key, grouped.clone());
            f.write_element(grouped);
        }
    }
}

/// A bodyless function (`declare function f(): void;`, an overload, an abstract method) ends at its signature,
/// extended over dropped source parens; one with a body has no terminator.
pub fn function_content_end(function: &Function<'_>, f: &JsFormatter<'_, '_>) -> Option<u32> {
    function.body.is_none().then(|| function_signature_end(function, f))
}

/// The end of a function's signature (its return type, else its parameters), extended over dropped source parens.
pub fn function_signature_end(function: &Function<'_>, f: &JsFormatter<'_, '_>) -> u32 {
    let signature_end =
        function.return_type.as_ref().map_or(function.params.span.end, |rt| rt.span.end);
    f.comments().end_including_source_parens(signature_end, function.span.end)
}
