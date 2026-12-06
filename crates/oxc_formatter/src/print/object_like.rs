use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_formatter_core::Format;
use oxc_span::GetSpan;

use crate::source_text::SourceTextExt as _;
use crate::{
    ast_nodes::{AstNode, AstNodes},
    formatter::{
        JsFormatContext, JsFormatter, JsFormatterExt as _,
        prelude::{
            format_with, group, if_group_breaks, if_group_fits_on_line,
            soft_block_indent_with_maybe_space, token,
        },
        trivia::format_dangling_comments,
    },
    options::{Expand, Semicolons},
    print::parameters::{get_this_param, should_hug_function_parameters},
    write,
};

#[derive(Clone, Copy)]
pub enum ObjectLike<'a, 'b> {
    ObjectExpression(&'b AstNode<'b, 'a, ObjectExpression<'a>>),
    WithClause(&'b AstNode<'b, 'a, WithClause<'a>>),
    TSTypeLiteral(&'b AstNode<'b, 'a, TSTypeLiteral<'a>>),
}

impl<'a> ObjectLike<'a, '_> {
    fn span(&self) -> Span {
        match self {
            ObjectLike::ObjectExpression(o) => o.span,
            ObjectLike::WithClause(o) => o.span,
            ObjectLike::TSTypeLiteral(o) => o.span,
        }
    }

    fn should_hug(&self, f: &JsFormatter<'_, 'a>) -> bool {
        // Check if the object type is the type annotation of the only parameter in a function.
        // This prevents breaking object properties in cases like:
        // const fn = ({ foo }: { foo: string }) => { ... };
        matches!(self, Self::TSTypeLiteral(node) if {
            // Check if parent is TSTypeAnnotation
            matches!(node.parent(), AstNodes::TSTypeAnnotation(type_ann) if {
                match &type_ann.parent() {
                    AstNodes::FormalParameter(param) if param.initializer.is_none() => {
                        let AstNodes::FormalParameters(parameters) = &param.parent() else {
                            unreachable!()
                        };
                        let this_param = get_this_param(parameters.parent());
                        should_hug_function_parameters(parameters, this_param, false, f)

                    }
                    AstNodes::TSThisParameter(param) => {
                        matches!(param.parent(), AstNodes::Function(func) if {
                            should_hug_function_parameters(&func.params(), Some(**param), false, f)
                        })
                    },
                    _ => false,
                }
            })
        })
    }

    fn members_have_leading_newline(&self, f: &JsFormatter<'_, 'a>) -> bool {
        match self {
            Self::ObjectExpression(o) => o.as_ref().properties.first().is_some_and(|p| {
                f.source_text().contains_newline_between(o.span.start, p.span().start)
            }),
            Self::WithClause(o) => o.as_ref().with_entries.first().is_some_and(|attribute| {
                f.source_text().contains_newline_between(o.span.start, attribute.span.start)
            }),
            Self::TSTypeLiteral(o) => o.as_ref().members.first().is_some_and(|p| {
                f.source_text().contains_newline_between(o.span().start, p.span().start)
            }),
        }
    }

    fn members_are_empty(&self) -> bool {
        match self {
            Self::ObjectExpression(o) => o.properties().is_empty(),
            Self::WithClause(o) => o.with_entries().is_empty(),
            Self::TSTypeLiteral(o) => o.members().is_empty(),
        }
    }

    fn write_members(&self, f: &mut JsFormatter<'_, 'a>) {
        match self {
            Self::ObjectExpression(o) => o.properties().fmt(f),
            Self::WithClause(o) => {
                write_ts_module_declaration_attributes(&o.with_entries(), f);
            }
            Self::TSTypeLiteral(o) => o.members().fmt(f),
        }
    }
}

fn write_ts_module_declaration_attributes<'a>(
    attributes: &AstNode<'_, 'a, ArenaVec<'a, ImportAttribute<'a>>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    let mut joiner = f.join_nodes_with_soft_line();
    let mut iter = attributes.iter().peekable();
    while let Some(attribute) = iter.next() {
        let has_next = iter.peek().is_some();
        joiner.entry(
            attribute.span(),
            &format_with(|f| {
                write!(f, attribute);
                match f.options().semicolons {
                    Semicolons::Always if has_next => write!(f, ";"),
                    Semicolons::Always => write!(f, if_group_breaks(&token(";"))),
                    Semicolons::AsNeeded if has_next => {
                        write!(f, if_group_fits_on_line(&token(";")));
                    }
                    Semicolons::AsNeeded => {}
                }
            }),
        );
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for ObjectLike<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let members = format_with(|f| self.write_members(f));

        write!(f, "{");

        if self.members_are_empty() {
            // Soft indent so the object can stay on one line if it fits:
            // a single one-line block comment stays inline without bracket spacing
            // line comments and multiple comments still expand.
            write!(f, format_dangling_comments(self.span()).with_soft_block_indent());
        } else {
            let should_insert_space_around_brackets = f.options().bracket_spacing.value();
            let should_expand =
                f.options().expand == Expand::Auto && self.members_have_leading_newline(f);

            // If the object type is the type annotation of the only parameter in a function,
            // try to hug the parameter; we don't create a group and inline the contents here.
            //
            // For example:
            // ```ts
            // const fn = ({ foo }: { foo: string }) => { ... };
            //                      ^ do not break properties here
            // ```
            let should_hug = self.should_hug(f);

            let inner =
                soft_block_indent_with_maybe_space(&members, should_insert_space_around_brackets);

            if should_hug {
                write!(f, inner);
            } else {
                write!(f, [group(&inner).should_expand(should_expand)]);
            }
        }

        write!(f, "}");
    }
}
