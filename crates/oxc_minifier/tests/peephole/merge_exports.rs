use crate::{test, test_same};

#[test]
fn merge_adjacent_local_exports() {
    test("export { foo }; export { bar as baz };", "export { foo, bar as baz };");
}

#[test]
fn preserve_comments_when_merging_local_exports() {
    test(
        "/*! first */ export { foo }; /*! second */ export { bar }; sideEffect();",
        "/*! first */ export { foo, bar };\n/*! second */\nsideEffect();",
    );
}

#[test]
fn do_not_merge_re_exports() {
    test_same("export { foo } from 'one'; export { bar } from 'one';");
}

#[test]
fn do_not_merge_non_adjacent_exports() {
    test_same("export { foo }; sideEffect(); export { bar };");
}
