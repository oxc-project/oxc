use std::path::Path;

use rustc_hash::FxHashMap;

use oxc_allocator::Allocator;
use oxc_ast::{AstKind, AstType, ast::Program};
use oxc_ast_visit::Visit;
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_span::{GetSpan, SourceType, Span};
use oxc_syntax::node::NodeId;
use oxc_transformer::{ReactRefreshOptions, TransformOptions, Transformer};

fn parse<'a>(allocator: &'a Allocator, source: &'a str, source_type: SourceType) -> Program<'a> {
    let parsed = Source::from_str(source, source_type, allocator).parse();
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    parsed.program
}

fn transform<'a>(allocator: &'a Allocator, program: &mut Program<'a>, options: &TransformOptions) {
    let semantic = SemanticBuilder::new().with_enum_eval(true).build(program);
    assert!(semantic.diagnostics.is_empty(), "{:?}", semantic.diagnostics);
    let scoping = semantic.semantic.into_scoping();
    let result =
        Transformer::new(allocator, Path::new(""), options).build_with_scoping(scoping, program);
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
}

#[derive(Default)]
struct Nodes {
    assigned: FxHashMap<NodeId, (AstType, Span)>,
    missing: usize,
}

impl<'a> Visit<'a> for Nodes {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        let id = kind.node_id();
        if matches!(kind, AstKind::Program(_)) {
            assert_eq!(id, NodeId::ROOT);
        } else if id == NodeId::DUMMY {
            self.missing += 1;
            return;
        }
        let previous = self.assigned.insert(id, (kind.ty(), kind.span()));
        assert!(previous.is_none(), "duplicate {id:?} on {:?}", kind.ty());
    }
}

fn nodes(program: &Program<'_>) -> Nodes {
    let mut nodes = Nodes::default();
    nodes.visit_program(program);
    let next = program.next_node_id.get() as usize;
    assert!(nodes.assigned.keys().all(|id| id.index() < next));
    nodes
}

#[test]
fn tsx_lowering_preserves_ids_and_remaps_comments() {
    let allocator = Allocator::default();
    let source = r#"
/* v8 ignore file */
import type { User } from './types';
/* type */
type Props = { user?: User };
/* interface */
interface Options { props: Props }
/* enum */
enum Mode { Fast = 1 }
/* keep */
export const render = ({ props }: Options) => <div>{props.user?.name ?? "anon"}{Mode.Fast}</div>;
"#;
    let mut program = parse(&allocator, source, SourceType::tsx());
    let next = program.next_node_id.get();
    assert!(program.comments.iter().all(|comment| comment.node_id.get().is_some()));
    let owner = program.comments.last().unwrap().node_id.get().unwrap();
    let identity = nodes(&program).assigned[&owner];

    transform(&allocator, &mut program, &TransformOptions::from_target("es2015").unwrap());
    let transformed = nodes(&program);
    assert!(program.next_node_id.get() > next);
    assert_eq!(transformed.missing, 0);
    assert_eq!(program.comments.last().unwrap().node_id.get(), Some(owner));
    assert_eq!(transformed.assigned[&owner], identity);

    let result = SemanticBuilder::new().with_build_nodes(true).build(&program);
    assert!(result.diagnostics.is_empty());
    let (kept, orphaned) = program.comments.split_last().unwrap();
    let labels = ["v8 ignore file", "type", "interface", "enum"];
    assert_eq!(orphaned.len(), labels.len());
    for (comment, label) in orphaned.iter().zip(labels) {
        assert_eq!(comment.content_span().source_text(source).trim(), label);
        assert_eq!(comment.node_id.get(), None, "{label}");
    }
    assert_eq!(kept.content_span().source_text(source).trim(), "keep");
    let remapped = result.semantic.nodes().kind(kept.node_id.get().unwrap());
    assert_eq!((remapped.ty(), remapped.span()), identity);
}

#[test]
fn ancestry_fills_missing_ids_after_exponentiation_lowering() {
    let allocator = Allocator::default();
    let mut program =
        parse(&allocator, "function pow(obj) { obj['prop'] **= 2; }", SourceType::mjs());
    transform(&allocator, &mut program, &TransformOptions::from_target("es2015").unwrap());
    let before = nodes(&program);
    let next = program.next_node_id.get() as usize;
    assert!(before.missing > 0);

    let result = SemanticBuilder::new().build(&program);
    assert!(result.diagnostics.is_empty());
    let after = nodes(&program);
    assert_eq!(after.missing, 0);
    assert_eq!(program.next_node_id.get() as usize, next + before.missing);
    for (id, identity) in before.assigned {
        assert_eq!(after.assigned[&id], identity);
    }
}

fn assert_distinct_ids(source: &str, options: &TransformOptions, kind: AstType, expected: usize) {
    let allocator = Allocator::default();
    let mut program = parse(&allocator, source, SourceType::mjs());
    transform(&allocator, &mut program, options);

    let nodes = nodes(&program);
    assert_eq!(nodes.missing, 0, "{source}");
    assert_eq!(nodes.assigned.values().filter(|(ty, _)| *ty == kind).count(), expected, "{source}");
}

#[test]
fn react_refresh_cloned_signatures_have_unique_node_ids() {
    let allocator = Allocator::default();
    let source =
        "import * as hooks from './hooks'; const App = memo(() => hooks./* keep */useCustom());";
    let mut program = parse(&allocator, source, SourceType::jsx());
    let mut options = TransformOptions::default();
    options.jsx.refresh = Some(ReactRefreshOptions::default());
    transform(&allocator, &mut program, &options);

    let nodes = nodes(&program);
    assert_eq!(nodes.missing, 0);
    assert_eq!(nodes.assigned.values().filter(|(ty, _)| *ty == AstType::Function).count(), 2);

    let output = oxc_codegen::Codegen::new().build(&program).code;
    assert!(output.contains("hooks./* keep */ useCustom()"), "{output}");
    assert_eq!(output.matches("/* keep */").count(), 1);
}

#[test]
fn exponentiation_assignment_uses_distinct_private_name_ids() {
    let mut options = TransformOptions::default();
    options.env.es2016.exponentiation_operator = true;
    let source = "class C { #x; square() { this.#x **= 2; } }";
    assert_distinct_ids(source, &options, AstType::PrivateIdentifier, 3);
}

#[test]
fn logical_assignment_uses_distinct_property_node_ids() {
    let options = TransformOptions::from_target("es2020").unwrap();
    assert_distinct_ids("function f(obj) { obj.x ||= 1; }", &options, AstType::IdentifierName, 2);
}

#[test]
fn duplicated_template_keys_have_unique_node_ids() {
    let options = TransformOptions::from_target("es2017").unwrap();
    for source in [
        "function f(obj) { obj[`key`] ||= 1; }",
        "function f(obj) { const { [`key`]: value, ...rest } = obj; }",
    ] {
        assert_distinct_ids(source, &options, AstType::TemplateElement, 2);
    }
}

#[test]
fn react_refresh_helper_calls_have_unique_node_ids() {
    let source = "function Foo() {} function Bar() {}";
    for helper in ["reg", "window.reg", "import.meta.reg"] {
        let allocator = Allocator::default();
        let mut program = parse(&allocator, source, SourceType::jsx());
        let mut options = TransformOptions::default();
        options.jsx.refresh = Some(oxc_transformer::ReactRefreshOptions {
            refresh_reg: helper.into(),
            ..Default::default()
        });
        transform(&allocator, &mut program, &options);

        assert_eq!(nodes(&program).missing, 0, "{helper}");
        let output = oxc_codegen::Codegen::new().build(&program).code;
        assert_eq!(output.matches(&format!("{helper}(")).count(), 2, "{output}");
    }
}
