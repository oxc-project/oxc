use crate::util::SemanticTester;

#[test]
fn test_class_simple() {
    SemanticTester::js(
        "
      class Foo {
        #privateProperty = 1;
        publicProperty = 2;

        constructor() {} // this method is skip
        a() {}
        set b(v) {}
        get b() {}
      }

    ",
    )
    .has_class("Foo")
    .has_number_of_elements(5)
    .has_method("a")
    .has_property("privateProperty");
}

#[test]
fn test_class_with_ts() {
    SemanticTester::ts(
        "
      class Foo {
        accessor ap = 1;
        accessor #pap = 1;
        constructor() {} // this method is skip
      }

    ",
    )
    .has_class("Foo")
    .has_number_of_elements(2)
    .has_accessor("ap")
    .has_accessor("pap");
}

#[test]
fn test_has_decorators_or_auto_accessors() {
    for (source, expected) in [
        ("class A { x = '@dec'; /* @dec */ accessor() {} } let accessor;", false),
        ("@dec class A {}", true),
        ("class A { @dec m() {} }", true),
        ("class A { m(@dec x) {} }", true),
        ("class A { accessor x = 1; }", true),
        ("const C = class { static accessor #x; };", true),
    ] {
        let tester = SemanticTester::ts(source);
        let semantic = tester.build();
        assert_eq!(semantic.scoping().has_decorators_or_auto_accessors(), expected, "{source}");
    }
}

#[test]
fn test_private_identifier_references() {
    // `expected` lists, for each class in declaration order, the elements each reference resolves to.
    let test_cases: [(&str, &[&[&[usize]]]); 7] = [
        ("class A { get #x() {} y; set #x(v) {} m() { this.#x; } }", &[&[&[0, 2]]]),
        ("class A { x; #x; m() { this.#x; } }", &[&[&[1]]]),
        ("class A { y; #x; m(o) { return #x in o; } }", &[&[&[1]]]),
        ("class A { #x; m() { class B { x; n(a) { a.#x; } } } }", &[&[&[0]], &[]]),
        ("class A { #x; m() { class B { y; #x; n() { this.#x; } } } }", &[&[], &[&[1]]]),
        ("class A { x; m() { this.#x; } }", &[&[&[]]]),
        ("class A { x; m() { class B { n() { this.#x; } } } }", &[&[], &[&[]]]),
    ];
    for (source, expected) in test_cases {
        let tester = SemanticTester::js(source);
        let semantic = tester.build_with_errors().semantic;
        let actual = semantic
            .classes()
            .private_identifier_references
            .iter()
            .map(|references| {
                references
                    .iter()
                    .map(|reference| {
                        reference.element_ids.iter().map(|id| id.index()).collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "{source}");
    }
}
