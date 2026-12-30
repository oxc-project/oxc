use rustc_hash::FxHashMap;

use oxc_allocator::Allocator;
use oxc_ast::{
    AstKind, AstType,
    ast::{CommentPlacement, Program, Statement},
};
use oxc_ast_visit::Visit;
use oxc_minifier::{
    CompressOptions, MangleOptions, ManglePropertiesOptions, Minifier, MinifierOptions,
};
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_span::{GetSpan, SourceType, Span};
use oxc_syntax::node::NodeId;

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
fn dce_preserves_only_file_comments_on_removed_statements() {
    let allocator = Allocator::default();
    let source = r#"
//!#endregion
// test.json
var require_test = /* @__PURE__ */ __commonJSMin((exports, module) => { module.exports = { "a": 1 }; });
// main.js
const a = require_test();
console.log(a);
/*! @license Example Library v1.0 | MIT */
const unused = 1;
/* istanbul ignore file */
/** not a license */
const gone = 2;
run();
"#;
    let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
    let owners: Vec<_> = program.comments.iter().map(|comment| comment.node_id.get()).collect();
    Minifier::new(MinifierOptions {
        compress: Some(CompressOptions::dce()),
        mangle: None,
        mangle_properties: None,
    })
    .dce(&allocator, &mut program);
    let comments = &program.comments;
    assert_eq!(program.body.len(), 3);
    assert_eq!(comments[0].node_id.get(), Some(program.body[0].node_id()));
    assert_eq!(comments[1].node_id.get(), owners[1]);
    assert_eq!(comments[2].node_id.get(), owners[2]);
    assert_eq!(comments[3].node_id.get(), Some(program.body[0].node_id()));
    assert_eq!(comments[4].node_id.get(), Some(program.body[2].node_id()));
    assert_eq!(comments[5].node_id.get(), Some(program.body[2].node_id()));
    assert_eq!(comments[6].node_id.get(), owners[6]);
}

#[test]
fn dce_keeps_legal_comments_before_extracted_effects() {
    let allocator = Allocator::default();
    let source = "
//!#endregion
// leaflet.js
var require_leaflet = /* @__PURE__ */ __commonJSMin(init);
/*! @license MIT */
/** removed import */
var import_leaflet = require_leaflet(), unused = other();
run();
";
    let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
    let owners: Vec<_> = program.comments.iter().map(|comment| comment.node_id.get()).collect();
    Minifier::new(MinifierOptions {
        compress: Some(CompressOptions::dce()),
        mangle: None,
        mangle_properties: None,
    })
    .dce(&allocator, &mut program);
    let comments = &program.comments;
    assert_eq!(program.body.len(), 3);
    assert_eq!(comments[0].node_id.get(), Some(program.body[0].node_id()));
    assert_eq!(comments[1].node_id.get(), owners[1]);
    assert_eq!(comments[2].node_id.get(), owners[2]);
    assert_eq!(comments[3].node_id.get(), Some(program.body[0].node_id()));
    assert_eq!(comments[4].node_id.get(), owners[4]);
    assert_ne!(comments[4].node_id.get(), Some(program.body[0].node_id()));
}

#[test]
fn dce_reexports_keep_both_declarations_comments() {
    for import in ["import { t as a } from './dep.js';", "import * as a from './dep.js';"] {
        let allocator = Allocator::default();
        let source = format!("/*! license */\n{import}\n/*! export */\nexport {{ a }};");
        let mut program = Source::from_str(&source, SourceType::mjs(), &allocator).parse().program;
        let import_id = program.body[0].node_id();
        Minifier::new(MinifierOptions {
            compress: Some(CompressOptions::dce()),
            mangle: None,
            mangle_properties: None,
        })
        .dce(&allocator, &mut program);
        assert_eq!(program.body.len(), 1);
        assert_eq!(program.body[0].node_id(), import_id);
        assert_eq!(program.comments.len(), 2);
        for comment in &program.comments {
            assert_eq!(comment.node_id.get(), Some(import_id));
            assert_eq!(comment.placement, CommentPlacement::Leading);
        }
    }
}

#[test]
fn dce_keeps_last_license_inside_its_statement_list() {
    let allocator = Allocator::default();
    let source = "function f() { run();\n/*! @license MIT */\nconst unused = 0; }\nf();";
    let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
    Minifier::new(MinifierOptions {
        compress: Some(CompressOptions::dce()),
        mangle: None,
        mangle_properties: None,
    })
    .dce(&allocator, &mut program);
    let Statement::FunctionDeclaration(function) = &program.body[0] else { unreachable!() };
    assert_eq!(program.comments[0].node_id.get(), Some(function.body.as_ref().unwrap().node_id()));
    assert_eq!(program.comments[0].placement, CommentPlacement::Dangling);
}

#[test]
fn compressor_preserves_and_allocates_node_ids_and_remaps_on_full_semantic() {
    let allocator = Allocator::default();
    let source = r#"
/* unused decl */
const deadValue = 1 + 2;
/* keep fn */
export function compute(input) {
    if (false) {
        /* dead branch */
        unreachableCall(deadValue);
    }
    const isObj = typeof input === "object" && input !== null;
    /* keep return */
    return isObj ? true : input + 1;
}
"#;

    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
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
            (text, (owner_id, initial_nodes[&owner_id]))
        })
        .collect();
    assert_eq!(initial_comment_owners.len(), 4);

    let ret = Minifier::new(MinifierOptions {
        compress: Some(CompressOptions::smallest()),
        mangle: None,
        mangle_properties: None,
    })
    .minify(&allocator, &mut program);
    assert!(ret.scoping.is_none());
    assert!(program.next_node_id.get() > next_before);

    let (ordered_before_fill, non_dummy_before_fill) = collect_nodes(&program);
    let next_before_fill = program.next_node_id.get();
    let dummy_count = ordered_before_fill[1..].iter().filter(|&&id| id == NodeId::DUMMY).count();
    assert!(dummy_count > 0, "expected typeof-and-null rewrite to exercise clone_in DUMMY nodes");
    for &id in non_dummy_before_fill.keys() {
        assert!(id.index() < next_before_fill as usize);
    }

    let ancestry = SemanticBuilder::new().build(&program);
    assert!(ancestry.diagnostics.is_empty());
    let nodes_after_ancestry = assert_all_non_dummy_unique_in_bounds(&program);
    assert_eq!(program.next_node_id.get(), next_before_fill + u32::try_from(dummy_count).unwrap());
    for (id, identity) in non_dummy_before_fill {
        assert_eq!(nodes_after_ancestry.get(&id), Some(&identity));
    }
    for surviving_label in ["keep fn", "keep return"] {
        let (orig_id, orig_identity) = initial_comment_owners[surviving_label];
        assert_eq!(nodes_after_ancestry.get(&orig_id), Some(&orig_identity));
    }

    let full = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(full.diagnostics.is_empty());
    let dense_nodes = assert_dense_sequential(&program);

    let comments_by_text: FxHashMap<&str, Option<NodeId>> = program
        .comments
        .iter()
        .map(|comment| (comment_text(source, comment), comment.node_id.get()))
        .collect();

    for removed_label in ["unused decl", "dead branch"] {
        assert_eq!(
            comments_by_text[removed_label], None,
            "comment '{removed_label}' on eliminated node should be orphaned"
        );
    }
    for surviving_label in ["keep fn", "keep return"] {
        let new_id = comments_by_text[surviving_label]
            .unwrap_or_else(|| panic!("comment '{surviving_label}' should survive"));
        assert_eq!(dense_nodes[&new_id], initial_comment_owners[surviving_label].1);
    }
}

#[test]
fn compressor_allocates_unique_non_dummy_node_ids() {
    let allocator = Allocator::default();
    let source = "
/* unused */
const folded = 1 + 2;
export function properties(o, a, b) {
    function set(x) { return o.p = x?.value; }
    return [set(a), set(b)];
}
export function totals(a, b) {
    let n = 0;
    function add(x) { return n += x, n++; }
    return [add(a), add(b), n];
}
export function distances(a, b, origin) {
  function distance(x) { return Math.abs(x - origin) }
  return [distance(a), distance(b)]
}
export function guardedCalls(a, b, record) {
    function check(x) { if (x < 0) throw x; record(x); }
    check(a);
    check(b);
}
export function guards(a, b) {
    function check(x) { if (!x) throw x; }
    check(a);
    check(b);
    return (function () { if (a) return b; })();
}
export function squaresOfCalls(a, b) {
    function square(x) { return x * x; }
    return [square(a()), square(b())];
}
export function squares(a, b) {
    function square(x) { return x * x; }
    return [square(a), square(b)];
}
function read(x) { return x.value & 1; }
use(read(a()), read(b()));
function pick(x,y) { return x[y] ? 1 : 2; }
use(pick(a(b), c.d), pick(e, g(h)));
/* keep */
export function select(flag) {
    if (false) {
        dead();
    }
    return flag ? true : folded;
}
";

    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;
    let next_before = program.next_node_id.get();

    let _ret = Minifier::new(MinifierOptions {
        compress: Some(CompressOptions::smallest()),
        mangle: None,
        mangle_properties: None,
    })
    .minify(&allocator, &mut program);

    assert!(program.next_node_id.get() > next_before);
    assert_all_non_dummy_unique_in_bounds(&program);
}

#[test]
fn full_minifier_with_mangler_compacts_ids_and_remaps_comments() {
    let allocator = Allocator::default();
    let source = r#"
/* removed unused */
function unusedHelper(alpha) {
    return alpha * 2;
}
/* keep export */
export function calculate(firstArg, secondArg) {
    if (false) {
        /* removed dead */
        return unusedHelper(firstArg);
    }
    const isObj = typeof firstArg === "object" && firstArg !== null;
    /* keep return */
    return isObj ? firstArg : secondArg + 1 + 2;
}
"#;

    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;

    let initial_nodes = assert_all_non_dummy_unique_in_bounds(&program);
    let initial_comment_owners: FxHashMap<&str, (AstType, Span)> = program
        .comments
        .iter()
        .map(|comment| {
            let text = comment_text(source, comment);
            let owner_id = comment.node_id.get().unwrap();
            (text, initial_nodes[&owner_id])
        })
        .collect();

    let ret = Minifier::new(MinifierOptions {
        compress: Some(CompressOptions::smallest()),
        mangle: Some(MangleOptions::default()),
        mangle_properties: None,
    })
    .minify(&allocator, &mut program);

    let dense_nodes = assert_dense_sequential(&program);
    let scoping = ret.scoping.expect("mangler should return scoping");
    for scope_id in scoping.scope_descendants_from_root() {
        let node_id = scoping.get_node_id(scope_id);
        assert!(
            dense_nodes.contains_key(&node_id),
            "scope {scope_id:?} points to invalid {node_id:?}"
        );
    }
    for symbol_id in scoping.symbol_ids() {
        let decl_id = scoping.symbol_declaration(symbol_id);
        assert!(
            dense_nodes.contains_key(&decl_id),
            "symbol {symbol_id:?} points to invalid {decl_id:?}"
        );
    }

    let comments_by_text: FxHashMap<&str, Option<NodeId>> = program
        .comments
        .iter()
        .map(|comment| (comment_text(source, comment), comment.node_id.get()))
        .collect();

    for removed_label in ["removed unused", "removed dead"] {
        assert_eq!(comments_by_text[removed_label], None);
    }
    for surviving_label in ["keep export", "keep return"] {
        let new_id = comments_by_text[surviving_label].unwrap();
        assert_eq!(dense_nodes[&new_id], initial_comment_owners[surviving_label]);
    }

    let ids_before = collect_nodes(&program).0;
    let owners_before: Vec<Option<NodeId>> =
        program.comments.iter().map(|comment| comment.node_id.get()).collect();
    let next_before = program.next_node_id.get();

    let ancestry = SemanticBuilder::new().build(&program);
    assert!(ancestry.diagnostics.is_empty());
    assert_eq!(collect_nodes(&program).0, ids_before);
    assert_eq!(
        program.comments.iter().map(|comment| comment.node_id.get()).collect::<Vec<_>>(),
        owners_before
    );
    assert_eq!(program.next_node_id.get(), next_before);
}

#[test]
fn dce_and_property_mangler_maintain_valid_node_ids_and_comments() {
    let allocator = Allocator::default();
    let source = "
/* removed pure */
const unusedObj = { _secretProp: 1 };
/* keep export */
export function readSecret(target) {
    if (false) {
        /* removed dead */
        return target._deadProp;
    }
    /* keep return */
    return target._secretProp;
}
";

    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;

    let initial_nodes = assert_all_non_dummy_unique_in_bounds(&program);
    let initial_comment_owners: FxHashMap<&str, (AstType, Span)> = program
        .comments
        .iter()
        .map(|comment| {
            let text = comment_text(source, comment);
            let owner_id = comment.node_id.get().unwrap();
            (text, initial_nodes[&owner_id])
        })
        .collect();

    let mangle_properties = ManglePropertiesOptions::from_pattern("^_").unwrap();
    let prop_only_ret = Minifier::new(MinifierOptions {
        compress: None,
        mangle: None,
        mangle_properties: Some(mangle_properties.clone()),
    })
    .minify(&allocator, &mut program);
    assert!(prop_only_ret.property_mangle_cache.is_some());
    assert_all_non_dummy_unique_in_bounds(&program);

    let _ret = Minifier::new(MinifierOptions {
        compress: Some(CompressOptions::dce()),
        mangle: Some(MangleOptions::default()),
        mangle_properties: Some(mangle_properties),
    })
    .dce(&allocator, &mut program);

    let dense_nodes = assert_dense_sequential(&program);
    let comments_by_text: FxHashMap<&str, Option<NodeId>> = program
        .comments
        .iter()
        .map(|comment| (comment_text(source, comment), comment.node_id.get()))
        .collect();

    for removed_label in ["removed pure", "removed dead"] {
        assert_eq!(comments_by_text[removed_label], None);
    }
    for surviving_label in ["keep export", "keep return"] {
        let new_id = comments_by_text[surviving_label].unwrap();
        assert_eq!(dense_nodes[&new_id], initial_comment_owners[surviving_label]);
    }

    for comment in &program.comments {
        if let Some(id) = comment.node_id.get() {
            assert!(dense_nodes.contains_key(&id), "dangling comment owner {id:?}");
        }
    }
}

#[test]
fn no_inline_follows_removed_parentheses() {
    let allocator = Allocator::default();
    let source = "use(/* #__NOINLINE__ */ /* @__NOINLINE__ */ ((f())));";
    let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
    Minifier::new(MinifierOptions {
        compress: Some(CompressOptions::smallest()),
        mangle: None,
        mangle_properties: None,
    })
    .minify(&allocator, &mut program);

    let (_, nodes) = collect_nodes(&program);
    assert_eq!(program.comments.len(), 2);
    for comment in &program.comments {
        let owner = comment.node_id.get().expect("missing NOINLINE owner");
        let &(kind, span) = nodes.get(&owner).expect("NOINLINE owner was removed");
        assert_eq!(kind, AstType::CallExpression);
        assert_eq!(span.source_text(source), "f()");
    }
}
