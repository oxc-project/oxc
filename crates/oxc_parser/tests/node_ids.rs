use rustc_hash::FxHashSet;

use oxc_allocator::Allocator;
use oxc_ast::{AstKind, AstType, ast::Program};
use oxc_ast_visit::Visit;
use oxc_parser::{
    ParseOptions, Source,
    config::{NoTokensParserConfig, ParserConfig, RuntimeParserConfig, TokensParserConfig},
};
use oxc_span::{GetSpan, SourceType, Span};
use oxc_syntax::node::NodeId;

#[derive(Default)]
struct NodeIds {
    seen: FxHashSet<NodeId>,
    nodes: Vec<(AstType, Span, NodeId)>,
}

impl<'a> Visit<'a> for NodeIds {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        let id = kind.node_id();
        if matches!(kind, AstKind::Program(_)) {
            assert_eq!(id, NodeId::ROOT);
        } else {
            assert_ne!(id, NodeId::DUMMY, "Unassigned ID for {kind:?}");
        }
        assert!(self.seen.insert(id), "Duplicate ID for {kind:?}");
        self.nodes.push((kind.ty(), kind.span(), id));
    }
}

fn collect(program: &Program<'_>) -> Vec<(AstType, Span, NodeId)> {
    let mut ids = NodeIds::default();
    ids.visit_program(program);
    let next_node_id = program.next_node_id.get();
    assert!(next_node_id >= 1);
    for &(ty, span, id) in &ids.nodes {
        assert!(
            id.index() < next_node_id as usize,
            "NodeId {id:?} for ({ty:?}, {span:?}) is not below Program::next_node_id ({next_node_id})",
        );
    }
    ids.nodes
}

fn check<C: ParserConfig>(
    source_text: &str,
    source_type: SourceType,
    config: C,
    preserve_parens: bool,
) {
    let allocator = Allocator::default();
    let source = Source::from_str(source_text, source_type, &allocator);
    let options = ParseOptions { preserve_parens, ..ParseOptions::default() };
    let parsed = source.parse_with_config(options, config);
    assert!(parsed.diagnostics.is_empty(), "{source_text}: {:?}", parsed.diagnostics);
    assert!(!parsed.fatal_error, "{source_text}");
    let nodes = collect(&parsed.program);
    assert_eq!(nodes[0].0, AstType::Program);
}

#[test]
fn assigns_ids_in_all_parser_configs() {
    let cases = [
        ("", SourceType::mjs()),
        ("/* comments only */", SourceType::mjs()),
        ("#!/usr/bin/env node\n'use strict';\nvalue;", SourceType::mjs()),
        ("function f([first, ...rest]) { return [first, , `${rest.length}`]; }", SourceType::mjs()),
        (
            "type Pair<T> = [left: T, right: T]; const pair: Pair<number> = [1, 2];",
            SourceType::ts(),
        ),
        (
            "const element = <Component prop={value}><>{/* comment */}{value}</></Component>;",
            SourceType::jsx(),
        ),
        ("const element: JSX.Element = <Component<string> prop={value} />;", SourceType::tsx()),
    ];
    for (source_text, source_type) in cases {
        for preserve_parens in [false, true] {
            check(source_text, source_type, NoTokensParserConfig, preserve_parens);
            check(source_text, source_type, TokensParserConfig, preserve_parens);
            for tokens in [false, true] {
                check(source_text, source_type, RuntimeParserConfig::new(tokens), preserve_parens);
            }
        }
    }
}

#[test]
fn ids_survive_speculation_and_cover_grammar() {
    for source_text in [
        "const f = (a = call()) => a; const value = (a + b);",
        "const f = async (a = call()) => a; const value = async(a + b);",
        "const f = <T>(a: T): T => a; const value = (a as number);",
        "({ a: [b = c, ...rest], d = e } = value); [first, , ...rest] = value;",
        "const value = ((a ? (b): string => b : c));",
    ] {
        for preserve_parens in [false, true] {
            check(source_text, SourceType::ts(), NoTokensParserConfig, preserve_parens);
        }
    }
}

#[test]
fn ids_survive_unambiguous_await_reparsing() {
    for source_text in [
        "before(); await /x/u; between(); await /y/g; export {}; tail();",
        "before(); await /a/ /b/g; between(); await /x/u; export {}; tail();",
        "await\nawait /x/u; export {};",
        "const x = await /x/u; between(); const y = await /y/g; export {};",
        "#!/usr/bin/env node\n'use strict';\nawait /* regexp */ /x/u; export {};",
    ] {
        check(source_text, SourceType::unambiguous(), NoTokensParserConfig, true);
        check(source_text, SourceType::unambiguous(), TokensParserConfig, true);
    }
}

#[test]
fn assigns_ids_to_recovered_nodes() {
    for (source_text, source_type) in [
        ("interface I { [key: boolean]: string; }", SourceType::ts()),
        ("interface I extends (value) {}", SourceType::ts()),
        ("const value = <><div /></div>;", SourceType::jsx()),
    ] {
        let allocator = Allocator::default();
        let parsed = Source::from_str(source_text, source_type, &allocator).parse();
        assert!(!parsed.fatal_error, "{source_text}: {:?}", parsed.diagnostics);
        assert!(!parsed.diagnostics.is_empty(), "{source_text}");
        assert!(collect(&parsed.program).len() > 1);
    }
}

#[test]
fn fatal_errors_return_only_the_root_node() {
    let allocator = Allocator::default();
    let source = Source::from_str("before(); const value = ;", SourceType::mjs(), &allocator);
    let parsed = source.parse();
    assert!(parsed.fatal_error);
    assert_eq!(collect(&parsed.program), [(AstType::Program, Span::default(), NodeId::ROOT)]);
    assert_eq!(parsed.program.next_node_id.get(), 1);
}

#[test]
fn populates_next_node_id() {
    let allocator = Allocator::default();

    let empty = Source::from_str("", SourceType::mjs(), &allocator).parse();
    assert_eq!(collect(&empty.program).len(), 1);
    assert_eq!(empty.program.next_node_id.get(), 1);

    let comments_only = Source::from_str("/* comment */", SourceType::mjs(), &allocator).parse();
    assert_eq!(collect(&comments_only.program).len(), 1);
    assert_eq!(comments_only.program.next_node_id.get(), 1);

    let parsed = Source::from_str(
        "const f = (a = call()) => a; const value = (a + b);",
        SourceType::mjs(),
        &allocator,
    )
    .parse();
    let nodes = collect(&parsed.program);
    let next_before = parsed.program.next_node_id.get();
    assert!(next_before as usize >= nodes.len());
    let fresh = parsed.program.next_node_id.next_id();
    assert_eq!(fresh.index(), next_before as usize);
    assert_eq!(parsed.program.next_node_id.get(), next_before + 1);
    assert!(nodes.iter().all(|(_, _, id)| *id < fresh));
}

#[test]
fn expression_parser_assigns_nonzero_ids() {
    for source_text in ["left + right", "(a + b)", "({ a: [b = c, ...rest] } = value)"] {
        let allocator = Allocator::default();
        let source = Source::from_str(source_text, SourceType::mjs(), &allocator);
        let expression = source.parse_expression().unwrap();
        let mut ids = NodeIds::default();
        ids.visit_expression(&expression);
        assert_ne!(ids.nodes, []);
    }
}

#[test]
fn each_parse_starts_a_new_id_sequence() {
    let allocator = Allocator::default();
    let source_text = "'use strict'; function f(a) { return a + 1; }";
    let parse = || Source::from_str(source_text, SourceType::mjs(), &allocator).parse().program;
    let first = parse();
    Source::from_str("unrelated();", SourceType::mjs(), &allocator).parse();
    let second = parse();
    assert_eq!(collect(&first), collect(&second));
    assert_eq!(first.next_node_id.get(), second.next_node_id.get());
}

#[test]
fn compact_children_keep_identity_when_reordered_and_cloned() {
    use oxc_allocator::{ArenaRow, CloneIn, GetAddress};
    use oxc_ast::ast::{Expression, Statement};
    use oxc_span::GetSpanMut;

    let arena = Allocator::default();
    let source = Source::from_str("[a, b], [c, d];", SourceType::mjs(), &arena);
    let mut parsed = source.parse();
    assert!(parsed.diagnostics.is_empty());
    let Statement::ExpressionStatement(stmt) = &mut parsed.program.body[0] else { panic!() };
    let Expression::SequenceExpression(seq) = &mut stmt.expression else { panic!() };
    let Expression::ArrayExpression(first) = &seq.expressions[0] else { panic!() };
    let address = first.address();
    let id = first.node_id.get();
    let original_range = *first.span;
    assert_ne!(ArenaRow::row_id(first).page(), ArenaRow::row_id(&first.span).page());

    seq.expressions.reserve(512);
    seq.expressions.swap(0, 1);
    let Expression::ArrayExpression(moved) = &mut seq.expressions[1] else { panic!() };
    assert_eq!(moved.address(), address);
    assert_eq!(moved.node_id.get(), id);
    assert_eq!(moved.span(), original_range);

    let other = Allocator::default();
    let mut cloned = moved.clone_in(&other);
    *cloned.span_mut() = Span::new(1, 2);
    assert_eq!(cloned.span(), Span::new(1, 2));
    assert_eq!(moved.span(), original_range);
    assert_ne!(cloned.address(), address);
    collect(&parsed.program);
}

#[test]
fn homogeneous_child_lists_move_only_ids() {
    use oxc_allocator::GetAddress;
    use oxc_ast::ast::Statement;

    let arena = Allocator::default();
    let mut parsed = Source::from_str(
        "enum E { A, B = 2 } switch (x) { case E.A: break; default: x++; }",
        SourceType::ts(),
        &arena,
    )
    .parse();
    assert!(parsed.diagnostics.is_empty());
    let Statement::TSEnumDeclaration(decl) = &mut parsed.program.body[0] else { panic!() };
    let members = &mut decl.body.members;
    assert_eq!(size_of_val(&members[0]), 4);
    let address = members[0].address();
    members.reserve(512);
    members.swap(0, 1);
    assert_eq!(members[1].address(), address);

    let Statement::SwitchStatement(stmt) = &mut parsed.program.body[1] else { panic!() };
    assert_eq!(size_of_val(&stmt.cases[0]), 4);
    let default = stmt.cases.pop().unwrap();
    let address = default.address();
    stmt.cases.insert(0, default);
    assert!(stmt.cases[0].is_default_case());
    assert_eq!(stmt.cases[0].address(), address);
    collect(&parsed.program);
}

#[test]
fn generated_walkers_resolve_moved_children_with_their_original_owner() {
    use oxc_allocator::{CloneIn, RowContext};
    use oxc_ast::ast::{IdentifierReference, Statement};
    use oxc_ast_visit::VisitMut;

    struct Rename<'a>(RowContext<'a>);
    impl<'a> VisitMut<'a> for Rename<'a> {
        fn row_context(&self) -> RowContext<'a> {
            self.0
        }

        fn visit_identifier_reference(&mut self, it: &mut IdentifierReference<'a>) {
            it.name = "updated".into();
        }
    }

    let first = Allocator::default();
    let second = Allocator::default();
    let destination = Allocator::default();
    let mut program = Source::from_str("one;", SourceType::mjs(), &first).parse().program;
    let mut foreign = Source::from_str("two;", SourceType::mjs(), &second).parse().program;
    program.body.push(foreign.body.pop().unwrap());
    let cloned = program.clone_in(&destination);
    Rename(program.row_context()).visit_program(&mut program);
    let name = |stmt: &Statement<'_>| {
        let Statement::ExpressionStatement(expr) = stmt else { panic!() };
        let oxc_ast::ast::Expression::Identifier(id) = &expr.expression else { panic!() };
        id.name.to_string()
    };
    assert_eq!(name(&program.body[0]), "updated");
    assert_eq!(name(&program.body[1]), "updated");
    assert_eq!(name(&cloned.body[1]), "two");
}

#[test]
fn contextual_spans_follow_moved_and_cloned_nodes() {
    use oxc_allocator::CloneIn;
    use oxc_ast::ast::Statement;
    use oxc_span::{GetSpan, GetSpanMut, Span};

    let origin = Allocator::default();
    let destination = Allocator::default();
    let mut program = Source::from_str("[x];", SourceType::mjs(), &origin).parse().program;
    let cloned = program.clone_in(&destination);
    let rows = cloned.row_context();
    let Statement::ExpressionStatement(stmt) = &mut program.body[0] else { panic!() };
    let expression = &mut rows.write(stmt).expression;
    assert_eq!(expression.span_in(rows), Span::new(0, 3));
    *expression.span_mut_in(rows) = Span::new(1, 2);
    assert_eq!(expression.span(), Span::new(1, 2));
    let Statement::ExpressionStatement(stmt) = &cloned.body[0] else { panic!() };
    assert_eq!(rows.read(stmt).expression.span_in(rows), Span::new(0, 3));
}

#[test]
fn heritage_lists_keep_row_identity_during_reorder_and_clone_independently() {
    use oxc_allocator::{CloneIn, GetAddress};
    use oxc_ast::ast::Statement;

    let arena = Allocator::default();
    let destination = Allocator::default();
    let source = "interface I extends A<B>, C {} class D implements I, E<F> {}";
    let mut parsed = Source::from_str(source, SourceType::ts(), &arena).parse();
    assert!(parsed.diagnostics.is_empty());
    let cloned = parsed.program.clone_in(&destination);
    let [Statement::TSInterfaceDeclaration(interface), Statement::ClassDeclaration(class)] =
        &mut parsed.program.body[..]
    else {
        panic!()
    };
    assert_eq!(size_of_val(&interface.extends[0]), 4);
    assert_eq!(size_of_val(&class.implements[0]), 4);
    let original = interface.extends[0].address();
    interface.extends.swap(0, 1);
    class.implements.swap(0, 1);
    assert_eq!(interface.extends[1].address(), original);
    assert_eq!(class.implements[0].span.source_text(source), "E<F>");
    let Statement::TSInterfaceDeclaration(copy) = &cloned.body[0] else { panic!() };
    assert_ne!(copy.extends[0].address(), original);
    assert_eq!(copy.extends[0].span.source_text(source), "A<B>");
    collect(&parsed.program);
}
