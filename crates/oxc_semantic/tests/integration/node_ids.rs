use oxc_allocator::{Allocator, CloneIn};
use oxc_ast::{ast::Expression, builder::AstBuilder};
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_span::{SPAN, SourceType};
use oxc_syntax::node::NodeId;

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
