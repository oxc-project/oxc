use oxc_allocator::Allocator;
use oxc_ast::{ast::Expression, builder::DummyAstBuilder};
use oxc_ecmascript::{ToJsString, WithoutGlobalReferenceInformation};
use oxc_span::SPAN;

use super::{Globals, parse_expression};

#[test]
fn string_conversion() {
    let allocator = Allocator::default();
    for (source, expected) in [
        ("undefined", Some("undefined")),
        ("{}", Some("[object Object]")),
        ("{ toString: 'foo' }", None),
        ("1_0n", Some("10")),
    ] {
        let expression = parse_expression(&allocator, source);
        assert_eq!(
            expression.to_js_string(&Globals(&["undefined"])).as_deref(),
            expected,
            "{source}"
        );
    }
    let shadowed = parse_expression(&allocator, "undefined");
    assert_eq!(shadowed.to_js_string(&Globals(&[])), None);
}

#[test]
fn numeric_literal_strings() {
    let allocator = Allocator::default();
    let ast = DummyAstBuilder::new(&allocator);
    let num_cases = [
        (0.0, "0"),
        (-0.0, "0"),
        (1.0, "1"),
        (-1.0, "-1"),
        (f64::NAN, "NaN"),
        (-f64::NAN, "NaN"),
        (f64::INFINITY, "Infinity"),
        (f64::NEG_INFINITY, "-Infinity"),
    ];
    for (num, expected) in num_cases {
        let num_lit = Expression::new_numeric_literal(SPAN, num, None, &ast);
        assert_eq!(
            num_lit.to_js_string(&WithoutGlobalReferenceInformation {}),
            Some(expected.into())
        );
    }
}
