use std::{fs, path::Path};

use oxc_allocator::Allocator;
use oxc_parser::Source;
use oxc_semantic::{ScopeId, Semantic, SemanticBuilder};
use oxc_span::SourceType;
use serde_json::{Value, json};

mod conformance;
use conformance::SemanticConformance;

/// A test case representing an input source file.
struct TestContext<'a> {
    pub path: &'a Path,
    pub semantic: Semantic<'a>,
}

fn scope_snapshot(semantic: &Semantic, scope: ScopeId, children: &[Vec<ScopeId>]) -> Value {
    let scoping = semantic.scoping();
    let mut bindings = scoping.get_bindings(scope).iter().collect::<Vec<_>>();
    bindings.sort_unstable_by_key(|&(_, id)| id);

    let mut symbols = Vec::with_capacity(bindings.len());
    for (name, &id) in bindings {
        let references = scoping
            .get_resolved_reference_ids(id)
            .iter()
            .map(|&reference_id| {
                let reference = scoping.get_reference(reference_id);
                json!({
                    "flags": format!("{:?}", reference.flags()),
                    "id": reference_id.index(),
                    "name": semantic.reference_name(reference),
                    "node_id": reference.node_id().index(),
                    "scope_id": reference.scope_id().index(),
                })
            })
            .collect::<Vec<_>>();
        let mut symbol = json!({
            "flags": format!("{:?}", scoping.symbol_flags(id)),
            "id": id.index(),
            "name": name.as_str(),
            "node": semantic.nodes().kind(scoping.symbol_declaration(id)).debug_name(),
        });
        symbol["references"] = Value::Array(references);
        if let Some(binding) = scoping.catch_var_binding(id) {
            symbol["var_binding"] = binding.index().into();
        }
        symbols.push(symbol);
    }

    let mut snapshot = json!({
        "flags": format!("{:?}", scoping.scope_flags(scope)),
        "id": scope.index(),
        "node": semantic.nodes().kind(scoping.get_node_id(scope)).debug_name(),
    });
    snapshot["symbols"] = Value::Array(symbols);
    snapshot["children"] = children[scope.index()]
        .iter()
        .map(|&child| scope_snapshot(semantic, child, children))
        .collect();
    snapshot
}

fn run_scope_snapshot_test(semantic: &Semantic) -> String {
    let scoping = semantic.scoping();
    let mut children = vec![Vec::new(); scoping.scopes_len()];
    for scope in scoping.scope_descendants_from_root() {
        if let Some(parent) = scoping.scope_parent_id(scope) {
            children[parent.index()].push(scope);
        }
    }
    let mut value =
        Value::Array(vec![scope_snapshot(semantic, scoping.root_scope_id(), &children)]);
    // Dependency feature unification can enable `serde_json/preserve_order`.
    // Keep snapshots identical whether JSON objects preserve insertion order or sort keys.
    value.sort_all_objects();
    serde_json::to_string_pretty(&value).unwrap()
}

fn analyze(path: &Path, source_text: &str, conformance_suite: &SemanticConformance) -> String {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap();
    let ret = Source::from_str(source_text, source_type, &allocator).parse();
    assert!(!ret.fatal_error, "{}: {:?}", path.display(), ret.diagnostics);
    // The conformance checks read `Semantic::nodes()`, so use the linter preset.
    let semantic =
        SemanticBuilder::new_compiler().with_build_nodes(true).build(&ret.program).semantic;
    let ctx = TestContext { path, semantic };
    let failures = conformance_suite.run_on_source(&ctx);
    assert!(failures.is_empty(), "{failures}");
    run_scope_snapshot_test(&ctx.semantic)
}

#[test]
fn main() {
    let suite = conformance::conformance_suite();
    insta::glob!("fixtures/**/*.{js,jsx,ts,tsx}", |path| {
        let source_text = fs::read_to_string(path).unwrap();
        let snapshot = analyze(path, &source_text, &suite);
        let name = path.file_stem().unwrap().to_str().unwrap();

        insta::with_settings!({ snapshot_path => path.parent().unwrap(), prepend_module_to_snapshot => false, snapshot_suffix => "", omit_expression => true }, {
            insta::assert_snapshot!(name, snapshot);
        });
    });
}
