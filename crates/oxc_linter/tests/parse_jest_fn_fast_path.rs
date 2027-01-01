//! Regression tests for the `parse_jest_fn_call` fast path.
//!
//! Some Jest/Vitest rules call this helper in ordinary source files, where
//! `is_jest()` and `is_vitest()` are both false. These tests pin the consumers
//! that rely on unknown bare calls still returning `Some`, while test files
//! continue to reject unknown roots such as `setTimeout`.

use std::{path::Path, sync::Arc};

use rustc_hash::FxHashMap;

use oxc_allocator::Allocator;
use oxc_linter::{
    ConfigStore, ConfigStoreBuilder, ContextSubHost, ContextSubHostOptions, ExternalPluginStore,
    FixKind, LintOptions, Linter, ModuleRecord, Oxlintrc,
};
use oxc_parser::{ParseOptions, Source};
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;

fn lint_all_rules(source: &str, path: &str) -> Vec<String> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap();
    let parser_ret = Source::from_str(source, source_type, &allocator)
        .parse_with_options(ParseOptions { build_module_record: true, ..ParseOptions::default() });
    let semantic = SemanticBuilder::new_linter().build(&parser_ret.program).semantic;
    let path = Path::new(path);
    let module_record =
        Arc::new(ModuleRecord::new(path, parser_ret.module_record.as_ref().unwrap(), &semantic));
    let mut external_plugin_store = ExternalPluginStore::default();
    let lint_config = ConfigStoreBuilder::all().build(&mut external_plugin_store).unwrap();
    let linter = Linter::new(
        LintOptions::default(),
        ConfigStore::new(lint_config, FxHashMap::default(), external_plugin_store),
        None,
    )
    .with_fix(FixKind::All);
    linter
        .run(
            path,
            vec![ContextSubHost::new(
                semantic,
                Arc::clone(&module_record),
                0,
                ContextSubHostOptions::default(),
            )],
            &allocator,
        )
        .into_iter()
        .map(|message| format!("{}", message.error))
        .collect()
}

/// `pending` is a Jest global name, but its kind is `Unknown`.
#[test]
fn pending_global_in_non_test_file_is_reported() {
    let diagnostics = lint_all_rules("pending();\n", "src/app.ts");
    assert!(
        diagnostics.iter().any(|m| m.contains("@jest/globals") && m.contains("pending")),
        "expected prefer-importing-jest-globals to report `pending`; got: {diagnostics:#?}",
    );
}

/// Unknown wrappers in non-test files are still traversed by Vitest rules.
#[test]
fn settimeout_wrapper_in_non_test_file_is_reported() {
    let source = "setTimeout(() => {\n  expect(x).toHaveBeenCalledOnce();\n  expect(x).toHaveBeenCalledWith('hoge');\n});\n";
    let diagnostics = lint_all_rules(source, "src/app.ts");
    assert!(
        diagnostics.iter().any(|m| m.contains("toHaveBeenCalledExactlyOnceWith")),
        "expected prefer-called-exactly-once-with to fire; got: {diagnostics:#?}",
    );
}

/// Plain unknown calls must not become Jest global import suggestions.
#[test]
fn plain_non_jest_call_is_not_reported_as_jest_global() {
    let diagnostics = lint_all_rules("foo();\n", "src/app.ts");
    assert!(
        !diagnostics.iter().any(|m| m.contains("@jest/globals")),
        "did not expect a jest-globals import suggestion for `foo()`; got: {diagnostics:#?}",
    );
}

/// In Vitest files, unknown roots are rejected by the slow path.
#[test]
fn settimeout_wrapper_in_vitest_file_is_not_reported() {
    let source = "import { test, expect } from 'vitest';\nsetTimeout(() => {\n  expect(x).toHaveBeenCalledOnce();\n  expect(x).toHaveBeenCalledWith('hoge');\n});\n";
    let diagnostics = lint_all_rules(source, "src/app.ts");
    assert!(
        !diagnostics.iter().any(|m| m.contains("toHaveBeenCalledExactlyOnceWith")),
        "prefer-called-exactly-once-with must NOT fire for a `setTimeout` wrapper on a Vitest file; got: {diagnostics:#?}",
    );
}

fn lint_with_config(source: &str, path: &str, config_json: &str) -> Vec<String> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap();
    let parser_ret = Source::from_str(source, source_type, &allocator)
        .parse_with_options(ParseOptions { build_module_record: true, ..ParseOptions::default() });
    let semantic = SemanticBuilder::new_linter().build(&parser_ret.program).semantic;
    let path = Path::new(path);
    let module_record =
        Arc::new(ModuleRecord::new(path, parser_ret.module_record.as_ref().unwrap(), &semantic));
    let mut external_plugin_store = ExternalPluginStore::default();
    let oxlintrc = Oxlintrc::from_string(config_json).unwrap();
    let lint_config =
        ConfigStoreBuilder::from_oxlintrc(true, oxlintrc, None, &mut external_plugin_store, None)
            .unwrap()
            .build(&mut external_plugin_store)
            .unwrap();
    let linter = Linter::new(
        LintOptions::default(),
        ConfigStore::new(lint_config, FxHashMap::default(), external_plugin_store),
        None,
    );
    linter
        .run(
            path,
            vec![ContextSubHost::new(
                semantic,
                Arc::clone(&module_record),
                0,
                ContextSubHostOptions::default(),
            )],
            &allocator,
        )
        .into_iter()
        .map(|message| format!("{}", message.error))
        .collect()
}

/// `*.test.ts` files also use the slow path for unknown roots.
#[test]
fn settimeout_wrapper_in_dot_test_file_is_not_reported() {
    let source = "setTimeout(() => {\n  expect(x).toHaveBeenCalledOnce();\n  expect(x).toHaveBeenCalledWith('hoge');\n});\n";
    let diagnostics = lint_all_rules(source, "src/app.test.ts");
    assert!(
        !diagnostics.iter().any(|m| m.contains("toHaveBeenCalledExactlyOnceWith")),
        "prefer-called-exactly-once-with must NOT fire for a `setTimeout` wrapper on a *.test.ts file; got: {diagnostics:#?}",
    );
}

/// Vitest globals (`test.runIf`, `test.skipIf`, `test.for`) must be recognized in `*.test.ts`
/// when the `vitest` plugin is enabled without explicit `vitest` imports.
#[test]
fn vitest_globals_in_dot_test_file_allow_vitest_modifiers() {
    let config = r#"{
        "plugins": ["vitest"],
        "rules": {
            "vitest/no-standalone-expect": "error"
        }
    }"#;
    let source = r#"
test.runIf(true)("foobar", () => {
    expect(true).toEqual(false);
});
test.skipIf(false)("foobar", () => {
    expect(true).toEqual(false);
});
test.for([1, 2])("foobar", () => {
    expect(true).toEqual(false);
});
test.for`
    a | b
    ${1} | ${2}
`("foobar", () => {
    expect(true).toEqual(false);
});
"#;
    let diagnostics = lint_with_config(source, "src/app.test.ts", config);
    assert!(
        diagnostics.is_empty(),
        "expected no diagnostics for Vitest global modifiers; got: {diagnostics:#?}",
    );
}

/// Standalone `expect` inside `test.runIf` condition or `describe.runIf` must still be reported.
#[test]
fn vitest_globals_in_dot_test_file_report_invalid_standalone_expect() {
    let config = r#"{
        "plugins": ["vitest"],
        "rules": {
            "vitest/no-standalone-expect": "error"
        }
    }"#;
    let source = r#"
test.runIf(() => { expect(1).toBe(1); })("foobar", () => {});
describe.runIf(true)("suite", () => {
    expect(1).toBe(1);
});
"#;
    let diagnostics = lint_with_config(source, "src/app.test.ts", config);
    assert_eq!(
        diagnostics.len(),
        2,
        "expected 2 standalone-expect diagnostics; got: {diagnostics:#?}",
    );
}

/// Jest-only config must continue rejecting Vitest-only modifiers like `test.runIf`.
#[test]
fn jest_only_plugin_rejects_vitest_modifiers() {
    let config = r#"{
        "plugins": ["jest"],
        "rules": {
            "jest/no-standalone-expect": "error"
        }
    }"#;
    let source = r#"
test.runIf(true)("foobar", () => {
    expect(true).toEqual(false);
});
"#;
    let diagnostics = lint_with_config(source, "src/app.test.ts", config);
    assert_eq!(
        diagnostics.len(),
        1,
        "expected Jest-only config to reject `test.runIf`; got: {diagnostics:#?}",
    );
}
