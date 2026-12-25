//! The transformer may also run after semantic errors, because not all callers stop at them.
//! Its output does not matter then, but it must not panic.

use oxc_transformer::TransformOptions;

use crate::test;

#[test]
fn duplicate_parameter_names() {
    let source = "({ async *a(x, x) {}, async *b(...[x, x]) {}, async c(x, x) {} });";
    assert!(test(source, &TransformOptions::enable_all()).is_ok());
}

#[test]
fn super_outside_of_method() {
    let source = "async (a = super.b) => super.c;";
    assert!(test(source, &TransformOptions::enable_all()).is_ok());
}

#[test]
fn yield_star_in_parameter() {
    let source = "function* a(x = yield* y) {} async function* b(x = yield* y) {}";
    assert!(test(source, &TransformOptions::enable_all()).is_ok());
}
