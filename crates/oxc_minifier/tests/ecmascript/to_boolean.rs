use oxc_allocator::Allocator;
use oxc_ecmascript::ToBoolean;

use super::{Globals, parse_expression};

#[test]
fn undefined_depends_on_scope() {
    let allocator = Allocator::default();
    let undefined = parse_expression(&allocator, "undefined");
    assert_eq!(undefined.to_boolean(&Globals(&[])), None);
    assert_eq!(undefined.to_boolean(&Globals(&["undefined"])), Some(false));
}
