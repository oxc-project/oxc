use oxc_allocator::Allocator;
use oxc_ecmascript::ToNumber;

use super::{Globals, parse_expression};

#[test]
fn number_conversion() {
    let allocator = Allocator::default();
    let globals = Globals(&["undefined"]);
    for source in ["undefined", "{}", "[false]", "[true]"] {
        let expression = parse_expression(&allocator, source);
        assert!(expression.to_number(&globals).is_some_and(f64::is_nan), "{source}");
    }
    for source in ["undefined", "{ toString: 'foo' }"] {
        let expression = parse_expression(&allocator, source);
        assert_eq!(expression.to_number(&Globals(&[])), None, "{source}");
    }
}
