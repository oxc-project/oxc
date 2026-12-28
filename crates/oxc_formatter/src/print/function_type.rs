use oxc_ast::ast::*;

use crate::{
    ast_nodes::AstNode,
    format_args,
    formatter::prelude::*,
    print::function::{ParametersLayout, write_parameters_broken_unless_object_breaks},
    utils::{
        format_node_without_trailing_comments::FormatNodeWithoutTrailingComments,
        object::format_property_key,
    },
    write,
};

use super::FormatWrite;

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSFunctionType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        format_grouped_parameters_with_return_type(
            self.type_parameters(),
            self.this_param.as_deref(),
            &self.params(),
            Some(self.return_type()),
            /* is_function_or_constructor_type */ true,
            f,
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSConstructorType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let r#abstract = self.r#abstract();

        write!(
            f,
            group(&format_args!(
                r#abstract.then_some("abstract "),
                "new",
                space(),
                &format_with(|f| {
                    format_grouped_parameters_with_return_type(
                        self.type_parameters(),
                        None,
                        &self.params(),
                        Some(self.return_type()),
                        /* is_function_or_constructor_type */ true,
                        f,
                    );
                })
            ))
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSCallSignatureDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        format_grouped_parameters_with_return_type(
            self.type_parameters(),
            self.this_param.as_deref(),
            &self.params(),
            self.return_type(),
            /* is_function_or_constructor_type */ false,
            f,
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSMethodSignature<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // Outside the group: a comment before the `(` ends the line, not the parameters
        match self.kind() {
            TSMethodSignatureKind::Method => {}
            TSMethodSignatureKind::Get => {
                write!(f, ["get", space()]);
            }
            TSMethodSignatureKind::Set => {
                write!(f, ["set", space()]);
            }
        }
        format_property_key(&self.key(), f);

        let format_inner = format_with(|f| {
            let type_parameters = self.type_parameters();
            let format_type_parameters =
                type_parameters.as_ref().map(FormatNodeWithoutTrailingComments).memoized();
            let format_parameters = self.params().memoized();
            format_type_parameters.inspect(f);
            format_parameters.inspect(f);

            let format_return_type = self.return_type().memoized();

            let layout = ParametersLayout::new(
                self.type_parameters.as_deref(),
                self.params.parameters_count() + usize::from(self.this_param.is_some()),
                self.return_type.as_deref(),
                &format_return_type,
                f,
            );

            match layout {
                ParametersLayout::Plain => write!(f, [format_type_parameters, format_parameters]),
                ParametersLayout::Grouped => {
                    write!(f, [group(&format_args!(format_type_parameters, format_parameters))]);
                }
                ParametersLayout::BrokenUnlessObjectBreaks => {
                    return write_parameters_broken_unless_object_breaks(
                        &format_args!(format_type_parameters, format_parameters),
                        &group(&format_return_type),
                        f,
                    );
                }
            }

            write!(f, group(&format_return_type));
        });

        write!(f, group(&format_inner));
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSConstructSignatureDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(
            f,
            group(&format_args!(
                "new",
                space(),
                &format_with(|f| {
                    format_grouped_parameters_with_return_type(
                        self.type_parameters(),
                        None,
                        &self.params(),
                        self.return_type(),
                        /* is_function_or_constructor_type */ false,
                        f,
                    );
                })
            ))
        );
    }
}

/// Based on <https://github.com/prettier/prettier/blob/7584432401a47a26943dd7a9ca9a8e032ead7285/src/language-js/print/type-annotation.js#L274-L331>
pub fn format_grouped_parameters_with_return_type<'a>(
    type_parameters: Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>>,
    this_param: Option<&TSThisParameter<'a>>,
    params: &AstNode<'_, 'a, FormalParameters<'a>>,
    return_type: Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>>,
    is_function_or_constructor_type: bool,
    f: &mut JsFormatter<'_, 'a>,
) {
    group(&format_with(|f| {
        let format_type_parameters =
            type_parameters.as_ref().map(FormatNodeWithoutTrailingComments).memoized();
        let format_parameters = params.memoized();
        let format_return_type =
            return_type.as_ref().map(FormatNodeWithoutTrailingComments).memoized();

        // Inspect early, in case the `return_type` is formatted before `parameters`
        // in `ParametersLayout::new`.
        format_type_parameters.inspect(f);
        format_parameters.inspect(f);

        let layout = ParametersLayout::new(
            type_parameters.as_ref().map(AsRef::as_ref),
            params.parameters_count() + usize::from(this_param.is_some()),
            return_type.as_ref().map(AsRef::as_ref),
            &format_return_type,
            f,
        );

        let separator = is_function_or_constructor_type.then_some(space());
        match layout {
            ParametersLayout::Plain => write!(f, [format_type_parameters, format_parameters]),
            ParametersLayout::Grouped => {
                write!(f, [group(&format_args!(format_type_parameters, format_parameters))]);
            }
            ParametersLayout::BrokenUnlessObjectBreaks => {
                return write_parameters_broken_unless_object_breaks(
                    &format_args!(format_type_parameters, format_parameters),
                    &format_args!(separator, format_return_type),
                    f,
                );
            }
        }

        write!(f, [separator, format_return_type]);
    }))
    .fmt(f);
}
