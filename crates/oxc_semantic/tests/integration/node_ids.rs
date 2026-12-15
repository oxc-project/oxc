use rustc_hash::FxHashSet;

use oxc_allocator::{Allocator, CloneIn};
use oxc_ast::{
    AstKind,
    ast::*,
    builder::{AstBuilder, DummyAstBuilder},
};
use oxc_ast_visit::Visit;
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_span::{SPAN, SourceType};
use oxc_syntax::node::NodeId;

struct NodeIdCollector {
    ids: Vec<NodeId>,
}

impl<'a> Visit<'a> for NodeIdCollector {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        self.ids.push(kind.node_id());
    }
}

fn collect_node_ids(program: &Program<'_>) -> Vec<NodeId> {
    let mut collector = NodeIdCollector { ids: Vec::new() };
    collector.visit_program(program);
    collector.ids
}

#[test]
fn ancestry_preserves_parser_node_ids_and_comment_owners() {
    let allocator = Allocator::default();
    let source = "/* leading */ const foo = 1;\nfunction bar(x) { /* inner */ return foo + x; }";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let program = parsed.program;

    let ids_before = collect_node_ids(&program);
    let comment_owners_before: Vec<Option<NodeId>> =
        program.comments.iter().map(|comment| comment.node_id.get()).collect();
    let next_before = program.next_node_id.get();

    assert_eq!(comment_owners_before.len(), 2);
    assert!(comment_owners_before.iter().all(Option::is_some));

    let ret = SemanticBuilder::new_compiler().build(&program);
    assert!(ret.diagnostics.is_empty());

    let ids_after = collect_node_ids(&program);
    let comment_owners_after: Vec<Option<NodeId>> =
        program.comments.iter().map(|comment| comment.node_id.get()).collect();

    assert_eq!(ids_after, ids_before);
    assert_eq!(comment_owners_after, comment_owners_before);
    assert_eq!(program.next_node_id.get(), next_before);
    assert_eq!(ret.semantic.stats().nodes as usize, ids_after.len());

    let scoping = ret.semantic.scoping();
    let foo_symbol = scoping.get_binding(scoping.root_scope_id(), "foo".into()).unwrap();
    let Statement::VariableDeclaration(var_decl) = &program.body[0] else {
        panic!("expected variable declaration");
    };
    assert_eq!(scoping.symbol_declaration(foo_symbol), var_decl.declarations[0].node_id());

    let Statement::FunctionDeclaration(func_decl) = &program.body[1] else {
        panic!("expected function declaration");
    };
    let func_scope_id = func_decl.scope_id.get().unwrap();
    assert_eq!(scoping.get_node_id(func_scope_id), func_decl.node_id());
}

#[test]
fn ancestry_fills_dummy_nodes_from_next_node_id() {
    let allocator = Allocator::default();
    let source = "const a = 1; a + 1; const b = 2;";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;

    let original_ids = collect_node_ids(&program);
    let next_before = program.next_node_id.get();

    let cloned_stmt = program.body[1].clone_in(&allocator);
    let dummy_ast = DummyAstBuilder::new(&allocator);
    let dummy_stmt = Statement::new_expression_statement(
        SPAN,
        Expression::new_identifier(SPAN, "b", &dummy_ast),
        &dummy_ast,
    );
    program.body.push(cloned_stmt);
    program.body.push(dummy_stmt);

    let ids_before = collect_node_ids(&program);
    let dummy_count = ids_before.iter().skip(1).filter(|&&id| id == NodeId::DUMMY).count();
    assert!(dummy_count > 0);

    let ret = SemanticBuilder::new_compiler().build(&program);
    assert!(ret.diagnostics.is_empty());

    let ids_after = collect_node_ids(&program);
    assert_eq!(ids_after[0], NodeId::ROOT);
    assert_eq!(&ids_after[..original_ids.len()], original_ids.as_slice());

    let mut expected_next = next_before;
    for (&before, &after) in ids_before.iter().zip(&ids_after).skip(1) {
        if before == NodeId::DUMMY {
            assert_eq!(after, NodeId::new(expected_next as usize));
            expected_next += 1;
        } else {
            assert_eq!(after, before);
        }
    }
    assert_eq!(program.next_node_id.get(), next_before + u32::try_from(dummy_count).unwrap());

    let unique_ids: FxHashSet<NodeId> = ids_after.iter().copied().collect();
    assert_eq!(unique_ids.len(), ids_after.len());
}

#[test]
fn ancestry_assigns_ids_to_fully_dummy_program() {
    let allocator = Allocator::default();
    let ast = DummyAstBuilder::new(&allocator);

    let stmt = Statement::new_expression_statement(
        SPAN,
        Expression::new_numeric_literal(SPAN, 42.0, None, &ast),
        &ast,
    );
    let program = Program::new(SPAN, SourceType::mjs(), "", [], None, [], [stmt], &ast);

    let ret = SemanticBuilder::new_compiler().build(&program);
    assert!(ret.diagnostics.is_empty());

    let ids = collect_node_ids(&program);
    let expected: Vec<NodeId> = (0..ids.len()).map(NodeId::new).collect();
    assert_eq!(ids, expected);
    assert_eq!(program.next_node_id.get() as usize, ids.len());
    assert_eq!(ret.semantic.stats().nodes as usize, ids.len());
}

#[test]
fn ancestry_after_full_build_checks_inserted_directive() {
    let allocator = Allocator::default();
    let source = "function f(a = 1) { 'use strict'; }";
    let parsed = Source::from_str(source, SourceType::script(), &allocator).parse();
    let mut program = parsed.program.clone_in(&allocator);
    let Statement::FunctionDeclaration(function) = &mut program.body[0] else { unreachable!() };
    let directive = function.body.as_mut().unwrap().directives.pop().unwrap();
    let full = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(full.diagnostics.is_empty());
    let Statement::FunctionDeclaration(function) = &mut program.body[0] else { unreachable!() };
    function.body.as_mut().unwrap().directives.push(directive);

    let ret = SemanticBuilder::new_compiler().build(&program);
    assert_eq!(ret.diagnostics.len(), 1);
    assert!(ret.diagnostics[0].to_string().contains("Illegal 'use strict' directive"));
    let ids = collect_node_ids(&program);
    assert_eq!(ids.iter().collect::<FxHashSet<_>>().len(), ids.len());
}

#[test]
fn builders_continue_after_semantic_rebuild_of_clone() {
    let allocator = Allocator::default();
    let parsed = Source::from_str("x;", SourceType::mjs(), &allocator).parse();
    for build_nodes in [false, true] {
        let program = parsed.program.clone_in(&allocator);
        assert_eq!(program.next_node_id.get(), 1);
        let ret = SemanticBuilder::new().with_build_nodes(build_nodes).build(&program);
        assert!(ret.diagnostics.is_empty());
        let ast = AstBuilder::from_program(&allocator, &program);
        let fresh = Expression::new_identifier(SPAN, "y", &ast);
        assert_eq!(fresh.node_id(), NodeId::new(ret.semantic.stats().nodes as usize));
    }
}
