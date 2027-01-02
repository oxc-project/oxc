use std::path::Path;

use oxc_allocator::Allocator;
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;
use oxc_transformer::{TransformOptions, Transformer};

use crate::{test, test_with_source_type};

#[test]
fn hoisted_block_function_keeps_no_side_effects_annotation() {
    let allocator = Allocator::default();
    let source = "if (ok) { /* @__NO_SIDE_EFFECTS__ */ function f() {} } var f; f();";
    let mut program =
        Source::from_str(source, SourceType::ts().with_script(true), &allocator).parse().program;
    let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    let result = Transformer::new(&allocator, Path::new("case.ts"), &TransformOptions::default())
        .build_with_scoping(scoping, &mut program);
    assert!(result.diagnostics.is_empty());
    let scoping = result.scoping;
    let f = scoping.get_binding(scoping.root_scope_id(), "f".into()).unwrap();
    assert_eq!(scoping.no_side_effects().len(), 1);
    assert!(scoping.no_side_effects().contains(&f));
}

#[test]
fn preserve_file_coverage_comment_when_typescript_import_is_removed() {
    // https://github.com/oxc-project/oxc/issues/23667
    // Transform conformance clears comments before codegen, so this cross-cutting
    // parser + transformer + codegen behavior needs the integration harness.
    let cases = [
        (
            "/* v8 ignore file */\nimport unusedDefault, { unusedNamed } from './side-effects';\nexport default {};",
            "/* v8 ignore file */\nexport default {};\n",
        ),
        (
            "/* v8 ignore file */\nimport type { Foo } from './types';\nexport default { typed: 'stuff' } satisfies Foo;",
            "/* v8 ignore file */\nexport default { typed: 'stuff' };\n",
        ),
    ];

    for (source_text, expected) in cases {
        let output =
            test_with_source_type(source_text, SourceType::ts(), &TransformOptions::default())
                .expect("transform should succeed");
        assert_eq!(output, expected);
    }
}

#[test]
fn decorated_field_assignments_keep_property_key_annotations() {
    let mut options = TransformOptions::default();
    options.decorator.legacy = true;
    options.assumptions.set_public_class_fields = true;
    options.typescript.remove_class_fields_without_initializer = true;
    let source = "class Foo {
        @dec [/* @__KEY__ */ 'field'] = null;
        @dec static [/* @__KEY__ */ 'shared'] = null;
        @dec /* @__KEY__ */ 'literal' = null;
    }";
    let output = test_with_source_type(source, SourceType::ts(), &options).unwrap();
    assert!(output.contains("this[/* @__KEY__ */ 'field'] = null;"), "{output}");
    assert!(output.contains("this[/* @__KEY__ */ 'shared'] = null;"), "{output}");
    assert!(output.contains("this[/* @__KEY__ */ 'literal'] = null;"), "{output}");
    assert_eq!(output.matches("@__KEY__").count(), 3);
}

#[test]
fn lowered_class_field_keeps_trailing_function_comment_inside_call() {
    // The lowered `_defineProperty(...)` call reuses the field's span. Without a `;` after the
    // field, the comment before the function's closing `}` sits at the call's `span.end - 1`.
    // It must not split the call's arguments over lines, or a second transform prints
    // differently.
    let source_text = "class C {\n  method = function() {\n    x();\n    // trailing\n  }\n}\n";
    let expected = "import _defineProperty from '@oxc-project/runtime/helpers/defineProperty';\nclass C {\n\tconstructor() {\n\t\t_defineProperty(this, 'method', function() {\n\t\t\tx();\n\t\t\t// trailing\n\t\t});\n\t}\n}\n";
    let options = TransformOptions::from_target("es2021").unwrap();

    let output = test(source_text, &options).expect("transform should succeed");
    assert_eq!(output, expected);
    let output2 = test(&output, &options).expect("transform should succeed");
    assert_eq!(output2, expected);
}

#[test]
fn lowered_jsx_keeps_comments_on_elements_and_fragments() {
    let source =
        "<Panel icon={/* istanbul ignore next */ <Icon />}>{/* v8 ignore next */ <></>}</Panel>;";
    let output =
        test_with_source_type(source, SourceType::jsx(), &TransformOptions::default()).unwrap();
    let expected = "import { jsx as _jsx, Fragment as _Fragment } from 'react/jsx-runtime';
/* @__PURE__ */ _jsx(Panel, {
\ticon: /* istanbul ignore next */ /* @__PURE__ */ _jsx(Icon, {}),
\tchildren: /* v8 ignore next */ /* @__PURE__ */ _jsx(_Fragment, {})
});
";
    assert_eq!(output, expected);
}

#[test]
fn logical_assignment_keeps_property_comment_on_read() {
    let options = TransformOptions::from_target("es2020").unwrap();
    let output = test("function f(obj) { obj./* key */x ||= 1; }", &options).unwrap();
    assert_eq!(output, "function f(obj) {\n\tobj./* key */ x || (obj.x = 1);\n}\n");
}
