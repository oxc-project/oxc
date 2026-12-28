use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::{Allocator, CloneIn};
use oxc_ast::{
    AstKind, AstType,
    ast::*,
    builder::{AstBuilder, DummyAstBuilder},
};
use oxc_ast_visit::Visit;
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_span::{GetSpan, SPAN, SourceType, Span};
use oxc_syntax::node::{NodeFlags, NodeId};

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

struct NodeIdentityCollector {
    nodes: FxHashMap<NodeId, (AstType, Span)>,
}

impl<'a> Visit<'a> for NodeIdentityCollector {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        self.nodes.insert(kind.node_id(), (kind.ty(), kind.span()));
    }
}

fn collect_node_identities(program: &Program<'_>) -> FxHashMap<NodeId, (AstType, Span)> {
    let mut collector = NodeIdentityCollector { nodes: FxHashMap::default() };
    collector.visit_program(program);
    collector.nodes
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

#[test]
fn full_mode_preserves_node_identity_when_flags_change() {
    let allocator = Allocator::default();
    let source = "function f() { return 1; }";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    let program = parsed.program;
    let ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(ret.diagnostics.is_empty());
    let (_, mut nodes) = ret.semantic.into_scoping_and_nodes();

    let Statement::FunctionDeclaration(function) = &program.body[0] else { unreachable!() };
    let body = function.body.as_deref().unwrap();
    let id = body.node_id();
    nodes.flags_mut(id).insert(NodeFlags::JSDoc);

    let node = nodes.get_node(id);
    assert!(nodes.flags(id).has_jsdoc());
    assert_eq!(node.id(), id);
    assert_eq!(node.span(), body.span);
    assert_eq!(node.scope_id(), function.scope_id.get().unwrap());
    assert_eq!(nodes.parent_id(id), function.node_id());
    let AstKind::FunctionBody(stored) = node.kind() else { unreachable!() };
    assert!(std::ptr::eq(stored, body));
}

#[test]
fn full_mode_remaps_comments_and_compacts_next_node_id() {
    let allocator = Allocator::default();
    let source = "/* leading */ const foo = 1;\nfunction bar(x) { /* inner */ return foo + x; }\n/* trailing */";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let program = parsed.program;

    let identities_before = collect_node_identities(&program);
    let expected_owners: Vec<(AstType, Span)> = program
        .comments
        .iter()
        .map(|comment| {
            let owner = comment.node_id.get().expect("parser assigned comment owner");
            identities_before[&owner]
        })
        .collect();
    assert_eq!(expected_owners.len(), 3);

    let ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(ret.diagnostics.is_empty());

    let ids = collect_node_ids(&program);
    let expected_dense: Vec<NodeId> = (0..ids.len()).map(NodeId::new).collect();
    assert_eq!(ids, expected_dense);
    assert_eq!(program.next_node_id.get() as usize, ids.len());
    assert_eq!(ret.semantic.stats().nodes as usize, ids.len());

    for (comment, expected_owner) in program.comments.iter().zip(expected_owners) {
        let new_id = comment.node_id.get().expect("surviving comment stays attached");
        let node = ret.semantic.nodes().get_node(new_id);
        assert_eq!((node.kind().ty(), node.kind().span()), expected_owner);
    }

    let ast = AstBuilder::from_program(&allocator, &program);
    let synthetic = Expression::new_identifier(SPAN, "next", &ast);
    assert_eq!(synthetic.node_id().index(), ids.len());
}

#[test]
fn full_mode_orphans_comments_for_removed_nodes_and_preserves_root() {
    let allocator = Allocator::default();
    let source = "/* keep */ const a = 1;\n/* drop */ const b = 2;\n/* root */\n/* already_none */";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;

    assert_eq!(program.comments.len(), 4);
    program.comments[2].node_id.set(Some(NodeId::ROOT));
    program.comments[3].node_id.set(None);

    let keep_span = program.body[0].span();
    let next_before = program.next_node_id.get();
    program.body.pop();

    let ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(ret.diagnostics.is_empty());

    let keep_id = program.comments[0].node_id.get().expect("surviving comment stays attached");
    let keep_node = ret.semantic.nodes().get_node(keep_id);
    assert_eq!(keep_node.kind().ty(), AstType::VariableDeclaration);
    assert_eq!(keep_node.kind().span(), keep_span);

    assert_eq!(program.comments[1].node_id.get(), None);
    assert_eq!(program.comments[2].node_id.get(), Some(NodeId::ROOT));
    assert_eq!(program.comments[3].node_id.get(), None);

    assert_eq!(program.next_node_id.get(), ret.semantic.stats().nodes);
    assert!(program.next_node_id.get() < next_before);
}

#[test]
fn full_mode_sparse_remap_and_dummy_nodes_do_not_clobber_root() {
    let allocator = Allocator::default();
    let source =
        "/* a */ const a = 1;\n/* b */ const b = 2;\n/* dropped */ const c = 3;\n/* root */";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;

    let sparse_id = NodeId::new(100_000);
    let Statement::VariableDeclaration(second_decl) = &program.body[1] else {
        panic!("expected variable declaration");
    };
    let second_span = second_decl.span;
    second_decl.node_id.set(sparse_id);
    program.comments[1].node_id.set(Some(sparse_id));
    program.comments[3].node_id.set(Some(NodeId::ROOT));
    program.next_node_id.set(100_001);

    // Remove `const c = 3;` so the sparse path also exercises an absent owner.
    program.body.pop();

    let dummy_ast = DummyAstBuilder::new(&allocator);
    program.body.push(Statement::new_expression_statement(
        SPAN,
        Expression::new_identifier(SPAN, "a", &dummy_ast),
        &dummy_ast,
    ));
    program.body.push(Statement::new_expression_statement(
        SPAN,
        Expression::new_identifier(SPAN, "b", &dummy_ast),
        &dummy_ast,
    ));

    let ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(ret.diagnostics.is_empty());

    let a_id = program.comments[0].node_id.get().expect("comment on a remapped");
    assert_eq!(ret.semantic.nodes().get_node(a_id).kind().span(), program.body[0].span());

    let b_id = program.comments[1].node_id.get().expect("sparse comment on b remapped");
    let b_node = ret.semantic.nodes().get_node(b_id);
    assert_eq!(b_node.kind().ty(), AstType::VariableDeclaration);
    assert_eq!(b_node.kind().span(), second_span);

    assert_eq!(program.comments[2].node_id.get(), None);
    assert_eq!(program.comments[3].node_id.get(), Some(NodeId::ROOT));
    assert_eq!(program.next_node_id.get(), ret.semantic.stats().nodes);
}

#[test]
fn full_mode_empty_comments_compacts_next_node_id() {
    let allocator = Allocator::default();
    let source = "const a = 1; const b = 2;";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let program = parsed.program;

    assert!(program.comments.is_empty());
    program.next_node_id.set(500);

    let ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(ret.diagnostics.is_empty());
    assert_eq!(program.next_node_id.get(), ret.semantic.stats().nodes);
}

#[test]
fn full_mode_repeated_runs_keep_comments_and_builder_ids_in_sync() {
    let allocator = Allocator::default();
    let source = "/* a */ const a = 1;\n/* b */ const b = 2;";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;

    let b_span = program.body[1].span();

    let first = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(first.diagnostics.is_empty());
    let b_id_first = program.comments[1].node_id.get().expect("b comment remapped");
    assert_eq!(first.semantic.nodes().get_node(b_id_first).kind().span(), b_span);
    assert_eq!(program.next_node_id.get(), first.semantic.stats().nodes);

    program.body.remove(0);
    let ast = AstBuilder::from_program(&allocator, &program);
    program.body.push(Statement::new_expression_statement(
        SPAN,
        Expression::new_identifier(SPAN, "b", &ast),
        &ast,
    ));

    let second = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(second.diagnostics.is_empty());
    assert_eq!(program.comments[0].node_id.get(), None);
    let b_id_second = program.comments[1].node_id.get().expect("b comment remapped on second run");
    assert_eq!(second.semantic.nodes().get_node(b_id_second).kind().span(), b_span);
    assert_eq!(program.next_node_id.get(), second.semantic.stats().nodes);
}

#[test]
fn full_mode_dense_dummy_nodes_and_shared_comment_owners() {
    let allocator = Allocator::default();
    let source = "/* c1 */ /* c2 */ const a = 1;";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;
    assert_eq!(program.comments.len(), 2);
    assert_eq!(program.comments[0].node_id.get(), program.comments[1].node_id.get());

    let dummy_ast = DummyAstBuilder::new(&allocator);
    for _ in 0..2 {
        program.body.push(Statement::new_expression_statement(
            SPAN,
            Expression::new_identifier(SPAN, "a", &dummy_ast),
            &dummy_ast,
        ));
    }

    program.next_node_id.set(100_000);
    let ast = AstBuilder::from_program(&allocator, &program);
    program.body.push(Statement::new_expression_statement(
        SPAN,
        Expression::new_identifier(SPAN, "a", &ast),
        &ast,
    ));

    let ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(ret.diagnostics.is_empty());

    let id0 = program.comments[0].node_id.get().expect("first shared comment remapped");
    let id1 = program.comments[1].node_id.get().expect("second shared comment remapped");
    assert_eq!(id0, id1);
    let owner = ret.semantic.nodes().get_node(id0);
    assert_eq!(owner.kind().ty(), AstType::VariableDeclaration);
    assert_eq!(owner.kind().span(), program.body[0].span());
    let ids = collect_node_ids(&program);
    assert_eq!(ids, (0..ids.len()).map(NodeId::new).collect::<Vec<_>>());
    assert_eq!(program.next_node_id.get(), ret.semantic.stats().nodes);
}

#[test]
fn full_mode_comment_only_program_preserves_root() {
    let allocator = Allocator::default();
    let source = "/* only comment */";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let program = parsed.program;

    assert_eq!(program.comments.len(), 1);
    assert_eq!(program.comments[0].node_id.get(), Some(NodeId::ROOT));

    let ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(ret.diagnostics.is_empty());
    assert_eq!(program.comments[0].node_id.get(), Some(NodeId::ROOT));
    assert_eq!(program.next_node_id.get(), 1);
    assert_eq!(ret.semantic.stats().nodes, 1);
}

#[test]
fn ancestry_then_full_mode_keeps_comments_in_sync() {
    let allocator = Allocator::default();
    let source = "/* a */ const a = 1;\n/* b */ a + 1;";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;
    let a_span = program.body[0].span();
    let b_span = program.body[1].span();

    // Splice a cloned subtree (DUMMY IDs) and run Ancestry mode to fill its IDs.
    let cloned = program.body[1].clone_in(&allocator);
    program.body.push(cloned);
    let ancestry = SemanticBuilder::new_compiler().build(&program);
    assert!(ancestry.diagnostics.is_empty());

    // Now run Full mode; comments must remap cleanly to dense IDs.
    let full = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(full.diagnostics.is_empty());

    let a_id = program.comments[0].node_id.get().expect("a comment remapped");
    let b_id = program.comments[1].node_id.get().expect("b comment remapped");
    assert_eq!(full.semantic.nodes().get_node(a_id).kind().span(), a_span);
    assert_eq!(full.semantic.nodes().get_node(b_id).kind().span(), b_span);
    assert_eq!(program.next_node_id.get(), full.semantic.stats().nodes);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "duplicate non-DUMMY comment owner NodeId")]
fn full_mode_panics_on_duplicate_comment_owner_node_id_in_debug() {
    let allocator = Allocator::default();
    let source = "/* a */ const a = 1;\n/* b */ a + 1;";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;

    // Cloning a comment-owning statement with semantic IDs duplicates its owner ID.
    let duplicate = program.body[1].clone_in_with_semantic_ids(&allocator);
    program.body.push(duplicate);

    let _ = SemanticBuilder::new().with_build_nodes(true).build(&program);
}

#[test]
fn full_mode_allows_duplicate_non_owner_node_id_in_dense_and_sparse() {
    for use_sparse in [false, true] {
        let allocator = Allocator::default();
        let source = "const a = 1;\na + 1;\n/* c */ const c = 2;";
        let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
        assert!(parsed.diagnostics.is_empty());
        let mut program = parsed.program;

        if use_sparse {
            let sparse_id = NodeId::new(100_000);
            let Statement::VariableDeclaration(third_decl) = &program.body[2] else {
                panic!("expected variable declaration");
            };
            third_decl.node_id.set(sparse_id);
            program.comments[0].node_id.set(Some(sparse_id));
            program.next_node_id.set(100_001);
        }

        let c_span = program.body[2].span();
        // Duplicate the uncommented middle statement while preserving its NodeId.
        let duplicate = program.body[1].clone_in_with_semantic_ids(&allocator);
        program.body.push(duplicate);

        let ret = SemanticBuilder::new().with_build_nodes(true).build(&program);
        assert!(ret.diagnostics.is_empty());
        let c_id = program.comments[0].node_id.get().expect("comment on c remapped");
        assert_eq!(ret.semantic.nodes().get_node(c_id).kind().span(), c_span);
        assert_eq!(program.next_node_id.get(), ret.semantic.stats().nodes);
    }
}
