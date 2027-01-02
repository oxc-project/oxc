mod array_join;
mod is_int32_or_uint32;
mod is_literal_value;
mod is_pure_function;
mod may_have_side_effects;
mod may_have_side_effects_statements;
mod prop_name;
mod to_boolean;
mod to_number;
mod to_string;
mod value_type;

use oxc_allocator::Allocator;
use oxc_ast::ast::{Expression, IdentifierReference};
use oxc_ecmascript::GlobalContext;
use oxc_parser::Source;
use oxc_span::SourceType;

#[track_caller]
fn parse_expression<'a>(allocator: &'a Allocator, source: &'a str) -> Expression<'a> {
    Source::from_str(source, SourceType::mjs(), allocator).parse_expression().expect(source)
}

struct Globals<'a>(&'a [&'a str]);

impl<'a> GlobalContext<'a> for Globals<'_> {
    fn is_global_reference(&self, ident: &IdentifierReference<'a>) -> bool {
        self.0.contains(&ident.name.as_str())
    }
}
