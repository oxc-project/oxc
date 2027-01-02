use oxc_allocator::Allocator;
use oxc_ast::ast::Expression;
use oxc_ecmascript::PropName;

#[test]
fn test_prop_name() {
    let allocator = Allocator::default();
    let source = "{ a() {}, get b() {}, set c(_) {}, d: 1, [e]() {} }";
    let Expression::ObjectExpression(object) = super::parse_expression(&allocator, source) else {
        panic!("expected an object expression");
    };
    let names = object.properties.iter().map(|property| property.prop_name().map(|(name, _)| name));
    assert_eq!(names.collect::<Vec<_>>(), [Some("a"), Some("b"), Some("c"), Some("d"), None]);
}
