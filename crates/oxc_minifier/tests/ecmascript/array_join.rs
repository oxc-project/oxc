use oxc_allocator::Allocator;
use oxc_ast::ast::Expression;
use oxc_ecmascript::{ArrayJoin, WithoutGlobalReferenceInformation};

#[test]
fn nested_array_uses_commas_with_either_separator() {
    let allocator = Allocator::default();
    let source = "[, null, 42, 'foo', true, 42n, [, null, 42, 'foo', true, 42n], {}]";
    let Expression::ArrayExpression(array) = super::parse_expression(&allocator, source) else {
        panic!("expected an array expression");
    };
    for (separator, expected) in [
        (Some("_"), "__42_foo_true_42_,,42,foo,true,42_[object Object]"),
        (None, ",,42,foo,true,42,,,42,foo,true,42,[object Object]"),
    ] {
        let joined = array.array_join(&WithoutGlobalReferenceInformation, separator);
        assert_eq!(joined.as_deref(), Some(expected), "separator {separator:?}");
    }
}
