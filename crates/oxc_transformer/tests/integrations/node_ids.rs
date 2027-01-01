use std::path::Path;

use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::Allocator;
use oxc_ast::{AstKind, AstType, ast::Program};
use oxc_ast_visit::Visit;
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_span::{GetSpan, SourceType, Span};
use oxc_syntax::node::NodeId;
use oxc_transformer::{TransformOptions, Transformer};

struct NodeIdentityCollector {
    nodes: FxHashMap<NodeId, (AstType, Span)>,
    ordered: Vec<NodeId>,
}

impl<'a> Visit<'a> for NodeIdentityCollector {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        let id = kind.node_id();
        self.ordered.push(id);
        if id != NodeId::DUMMY || self.ordered.len() == 1 {
            let prev = self.nodes.insert(id, (kind.ty(), kind.span()));
            assert!(prev.is_none(), "duplicate live NodeId {id:?} for {:?}", kind.ty());
        }
    }
}

fn collect_nodes(program: &Program<'_>) -> (Vec<NodeId>, FxHashMap<NodeId, (AstType, Span)>) {
    let mut collector = NodeIdentityCollector { nodes: FxHashMap::default(), ordered: Vec::new() };
    collector.visit_program(program);
    (collector.ordered, collector.nodes)
}

fn assert_all_non_dummy_unique_in_bounds(
    program: &Program<'_>,
) -> FxHashMap<NodeId, (AstType, Span)> {
    let (ordered, nodes) = collect_nodes(program);
    let next = program.next_node_id.get();
    assert_eq!(ordered.first(), Some(&NodeId::ROOT));
    for &id in &ordered[1..] {
        assert_ne!(id, NodeId::DUMMY, "unexpected DUMMY NodeId in program");
        assert!(id.index() < next as usize, "NodeId {id:?} exceeds next_node_id {next}");
    }
    assert_eq!(nodes.len(), ordered.len());
    nodes
}

fn assert_dense_sequential(program: &Program<'_>) -> FxHashMap<NodeId, (AstType, Span)> {
    let (ordered, nodes) = collect_nodes(program);
    assert_eq!(program.next_node_id.get() as usize, ordered.len());
    for (expected, &id) in ordered.iter().enumerate() {
        assert_eq!(id.index(), expected, "expected dense sequential NodeId at index {expected}");
    }
    nodes
}

fn comment_text<'a>(source: &'a str, comment: &oxc_ast::Comment) -> &'a str {
    comment.content_span().source_text(source).trim()
}

#[test]
fn transformer_allocates_unique_node_ids_and_remaps_comments() {
    let allocator = Allocator::default();
    let source = r#"
/* removed type */
type User = { name: string };
/* removed interface */
interface Config { enabled: boolean }
/* keep enum */
enum Mode { Fast = 1, Slow = 2 }
/* keep fn */
export function render(user?: User, cfg?: Config) {
    /* keep jsx */
    const label = user?.name ?? "anon";
    return <div data-enabled={cfg?.enabled}>{label}{Mode.Fast}</div>;
}
"#;

    let parsed = Source::from_str(source, SourceType::tsx(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;

    let initial_nodes = assert_all_non_dummy_unique_in_bounds(&program);
    let next_before = program.next_node_id.get();

    let initial_comment_owners: FxHashMap<&str, (NodeId, (AstType, Span))> = program
        .comments
        .iter()
        .map(|comment| {
            let text = comment_text(source, comment);
            let owner_id = comment.node_id.get().expect("parser should attach comment owner");
            let identity = initial_nodes[&owner_id];
            (text, (owner_id, identity))
        })
        .collect();
    assert_eq!(initial_comment_owners.len(), 5);

    let scoping =
        SemanticBuilder::new().with_enum_eval(true).build(&program).semantic.into_scoping();
    let options = TransformOptions::from_target("es2015").unwrap();
    let ret = Transformer::new(&allocator, Path::new("component.tsx"), &options)
        .build_with_scoping(scoping, &mut program);
    assert!(ret.diagnostics.is_empty(), "{:?}", ret.diagnostics);

    assert!(
        program.next_node_id.get() > next_before,
        "expected transformer to allocate fresh NodeIds"
    );
    let nodes_after_transform = assert_all_non_dummy_unique_in_bounds(&program);
    for surviving_label in ["keep fn", "keep jsx"] {
        let (orig_id, orig_identity) = initial_comment_owners[surviving_label];
        assert_eq!(
            nodes_after_transform.get(&orig_id),
            Some(&orig_identity),
            "surviving owner for '{surviving_label}' should preserve original NodeId after transform"
        );
    }

    let ancestry = SemanticBuilder::new().build(&program);
    assert!(ancestry.diagnostics.is_empty());
    let nodes_after_ancestry = assert_all_non_dummy_unique_in_bounds(&program);
    assert_eq!(nodes_after_ancestry, nodes_after_transform);

    for surviving_label in ["keep fn", "keep jsx"] {
        let (orig_id, orig_identity) = initial_comment_owners[surviving_label];
        assert_eq!(
            nodes_after_ancestry.get(&orig_id),
            Some(&orig_identity),
            "surviving owner for '{surviving_label}' should preserve original NodeId in Ancestry mode"
        );
    }

    let full = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(full.diagnostics.is_empty());
    let dense_nodes = assert_dense_sequential(&program);

    let comments_by_text: FxHashMap<&str, Option<NodeId>> = program
        .comments
        .iter()
        .map(|comment| (comment_text(source, comment), comment.node_id.get()))
        .collect();

    for removed_label in ["removed type", "removed interface"] {
        assert_eq!(
            comments_by_text[removed_label], None,
            "comment '{removed_label}' on erased TypeScript declaration should be orphaned"
        );
    }
    for surviving_label in ["keep fn", "keep jsx"] {
        let new_id = comments_by_text[surviving_label]
            .unwrap_or_else(|| panic!("comment '{surviving_label}' should keep an owner"));
        assert_eq!(
            dense_nodes[&new_id], initial_comment_owners[surviving_label].1,
            "remapped owner for '{surviving_label}' should point to the same AST node"
        );
    }

    for comment in &program.comments {
        if let Some(id) = comment.node_id.get() {
            assert!(dense_nodes.contains_key(&id), "dangling comment owner {id:?}");
        }
    }
}

#[test]
fn transformer_clone_in_dummy_nodes_filled_by_ancestry_semantic() {
    let allocator = Allocator::default();
    let source = "/* keep */ export function pow(obj) { obj['prop'] **= 2; return obj; }";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;

    let keep_owner_before = program.comments[0].node_id.get().unwrap();
    let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    let options = TransformOptions::from_target("es2015").unwrap();
    let ret = Transformer::new(&allocator, Path::new("pow.mjs"), &options)
        .build_with_scoping(scoping, &mut program);
    assert!(ret.diagnostics.is_empty(), "{:?}", ret.diagnostics);

    let (ordered_before_fill, non_dummy_before_fill) = collect_nodes(&program);
    let next_before_fill = program.next_node_id.get();
    let dummy_count = ordered_before_fill[1..].iter().filter(|&&id| id == NodeId::DUMMY).count();
    assert!(dummy_count > 0, "expected exponentiation lowering to exercise clone_in DUMMY nodes");
    for &id in non_dummy_before_fill.keys() {
        assert!(id.index() < next_before_fill as usize);
    }

    let ancestry = SemanticBuilder::new().build(&program);
    assert!(ancestry.diagnostics.is_empty());
    let nodes_after_fill = assert_all_non_dummy_unique_in_bounds(&program);
    assert_eq!(program.next_node_id.get(), next_before_fill + u32::try_from(dummy_count).unwrap());
    assert_eq!(program.comments[0].node_id.get(), Some(keep_owner_before));
    assert!(nodes_after_fill.contains_key(&keep_owner_before));

    for (id, identity) in non_dummy_before_fill {
        assert_eq!(nodes_after_fill.get(&id), Some(&identity));
    }

    let full = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(full.diagnostics.is_empty());
    let dense_nodes = assert_dense_sequential(&program);
    let remapped_owner = program.comments[0].node_id.get().unwrap();
    assert_eq!(dense_nodes[&remapped_owner], nodes_after_fill[&keep_owner_before]);
}

#[test]
fn transformer_removed_ts_import_leaves_no_dangling_comment_owners() {
    let allocator = Allocator::default();
    let source = "/* v8 ignore file */\nimport type { Foo } from './types';\n/* keep */ export const value: Foo = 1;";
    let parsed = Source::from_str(source, SourceType::ts(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;

    let initial_nodes = assert_all_non_dummy_unique_in_bounds(&program);
    let keep_comment_initial =
        program.comments.iter().find(|comment| comment_text(source, comment) == "keep").unwrap();
    let keep_identity = initial_nodes[&keep_comment_initial.node_id.get().unwrap()];

    let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    let ret = Transformer::new(&allocator, Path::new("types.ts"), &TransformOptions::default())
        .build_with_scoping(scoping, &mut program);
    assert!(ret.diagnostics.is_empty(), "{:?}", ret.diagnostics);

    let full = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(full.diagnostics.is_empty());
    let dense_nodes = assert_dense_sequential(&program);

    let live_ids: FxHashSet<NodeId> = dense_nodes.keys().copied().collect();
    for comment in &program.comments {
        if let Some(id) = comment.node_id.get() {
            assert!(live_ids.contains(&id), "comment has dangling NodeId {id:?}");
        }
    }

    let keep_comment_after =
        program.comments.iter().find(|comment| comment_text(source, comment) == "keep").unwrap();
    let keep_owner_after = keep_comment_after.node_id.get().expect("keep comment should survive");
    assert_eq!(dense_nodes[&keep_owner_after], keep_identity);
}

#[test]
fn exponentiation_assignment_uses_distinct_private_name_ids() {
    let allocator = Allocator::default();
    let source = "class C { #x; square() { this.#x **= 2; } }";
    let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
    let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    let mut options = TransformOptions::default();
    options.env.es2016.exponentiation_operator = true;
    let ret = Transformer::new(&allocator, Path::new("input.mjs"), &options)
        .build_with_scoping(scoping, &mut program);
    assert!(ret.diagnostics.is_empty(), "{:?}", ret.diagnostics);

    let nodes = assert_all_non_dummy_unique_in_bounds(&program);
    assert_eq!(nodes.values().filter(|(ty, _)| *ty == AstType::PrivateIdentifier).count(), 3);
}

#[test]
fn logical_assignment_uses_distinct_property_node_ids() {
    let allocator = Allocator::default();
    let source = "function f(obj) { obj.x ||= 1; }";
    let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
    let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    let options = TransformOptions::from_target("es2020").unwrap();
    let ret = Transformer::new(&allocator, Path::new("input.mjs"), &options)
        .build_with_scoping(scoping, &mut program);
    assert!(ret.diagnostics.is_empty(), "{:?}", ret.diagnostics);

    let nodes = assert_all_non_dummy_unique_in_bounds(&program);
    assert_eq!(nodes.values().filter(|(ty, _)| *ty == AstType::IdentifierName).count(), 2);
}

#[test]
fn duplicated_template_keys_have_unique_node_ids() {
    let options = TransformOptions::from_target("es2017").unwrap();
    for source in [
        "function f(obj) { obj[`key`] ||= 1; }",
        "function f(obj) { const { [`key`]: value, ...rest } = obj; }",
    ] {
        let allocator = Allocator::default();
        let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
        let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
        let ret = Transformer::new(&allocator, Path::new("input.mjs"), &options)
            .build_with_scoping(scoping, &mut program);
        assert!(ret.diagnostics.is_empty(), "{:?}", ret.diagnostics);

        let nodes = assert_all_non_dummy_unique_in_bounds(&program);
        assert_eq!(nodes.values().filter(|(ty, _)| *ty == AstType::TemplateElement).count(), 2);
    }
}
