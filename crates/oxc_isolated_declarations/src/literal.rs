use oxc_allocator::ArenaRow;
use oxc_ast::ast::{StringLiteral, TemplateLiteral};

use crate::IsolatedDeclarations;

impl<'a> IsolatedDeclarations<'a> {
    pub(crate) fn transform_template_to_string(
        &self,
        lit: &TemplateLiteral<'a>,
    ) -> Option<ArenaRow<'a, StringLiteral<'a>>> {
        if lit.expressions.is_empty() {
            lit.quasis.first().map(|item| {
                StringLiteral::boxed(
                    *lit.span,
                    item.value.cooked.unwrap_or_else(|| item.value.raw.into()),
                    None,
                    self,
                )
            })
        } else {
            None
        }
    }
}
