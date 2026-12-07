use oxc_allocator::Allocator;
use oxc_ast::ast::{BindingIdentifier, IdentifierReference, NumericLiteral};
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;
use oxc_syntax::scope::ScopeId;
use oxc_traverse::{
    Ancestor, ReusableTraverseCtx, Traverse, TraverseCtx, TraverseJs, traverse_js_mut,
    traverse_js_mut_with_ctx, traverse_mut,
};

#[derive(Default, Debug, PartialEq, Eq)]
struct RecordedEvents {
    refs: Vec<(String, ScopeId, usize)>,
    bindings: Vec<(String, ScopeId, usize)>,
    numbers: Vec<String>,
}

impl<'a> Traverse<'a, ()> for RecordedEvents {
    fn enter_identifier_reference(
        &mut self,
        node: &mut IdentifierReference<'a>,
        ctx: &mut TraverseCtx<'a, ()>,
    ) {
        self.refs.push((node.name.to_string(), ctx.current_scope_id(), ctx.ancestors_depth()));
    }

    fn enter_binding_identifier(
        &mut self,
        node: &mut BindingIdentifier<'a>,
        ctx: &mut TraverseCtx<'a, ()>,
    ) {
        self.bindings.push((node.name.to_string(), ctx.current_scope_id(), ctx.ancestors_depth()));
    }

    fn enter_numeric_literal(
        &mut self,
        node: &mut NumericLiteral<'a>,
        _ctx: &mut TraverseCtx<'a, ()>,
    ) {
        self.numbers.push(node.value.to_string());
    }
}

impl<'a> TraverseJs<'a, ()> for RecordedEvents {
    fn enter_identifier_reference(
        &mut self,
        node: &mut IdentifierReference<'a>,
        ctx: &mut TraverseCtx<'a, ()>,
    ) {
        self.refs.push((node.name.to_string(), ctx.current_scope_id(), ctx.ancestors_depth()));
    }

    fn enter_binding_identifier(
        &mut self,
        node: &mut BindingIdentifier<'a>,
        ctx: &mut TraverseCtx<'a, ()>,
    ) {
        self.bindings.push((node.name.to_string(), ctx.current_scope_id(), ctx.ancestors_depth()));
    }

    fn enter_numeric_literal(
        &mut self,
        node: &mut NumericLiteral<'a>,
        _ctx: &mut TraverseCtx<'a, ()>,
    ) {
        self.numbers.push(node.value.to_string());
    }
}

fn run_both(source: &str, source_type: SourceType) -> (RecordedEvents, RecordedEvents) {
    let allocator_full = Allocator::default();
    let parsed_full = Source::from_str(source, source_type, &allocator_full).parse();
    assert!(parsed_full.diagnostics.is_empty(), "parse errors: {:?}", parsed_full.diagnostics);
    let mut program_full = parsed_full.program;
    let scoping_full = SemanticBuilder::new().build(&program_full).semantic.into_scoping();
    let mut full = RecordedEvents::default();
    traverse_mut(&mut full, &allocator_full, &mut program_full, scoping_full, ());

    let allocator_js = Allocator::default();
    let parsed_js = Source::from_str(source, source_type, &allocator_js).parse();
    assert!(parsed_js.diagnostics.is_empty(), "parse errors: {:?}", parsed_js.diagnostics);
    let mut program_js = parsed_js.program;
    let scoping_js = SemanticBuilder::new().build(&program_js).semantic.into_scoping();
    let mut js = RecordedEvents::default();
    traverse_js_mut(&mut js, &allocator_js, &mut program_js, scoping_js, ());

    (full, js)
}

#[test]
fn traverse_js_matches_traverse_on_pure_js() {
    let source = r#"
        import { dep } from "mod";
        const a = 1 + dep;
        function foo(x = 2) {
            for (let i = 0; i < x; i++) {
                const fn2 = (y) => y + i + a;
                fn2(3);
            }
        }
        class C {
            static { const s = 4; foo(s); }
            m(z) { return z + 5; }
        }
        export default C;
    "#;
    let (full, js) = run_both(source, SourceType::mjs());
    assert_eq!(js, full);
}

#[test]
fn traverse_js_walks_runtime_ts_wrappers_and_skips_pure_type_space() {
    let source = r#"
        interface PureIface { prop: typeof typeOnlyRef; num: 999; }
        type PureAlias<T extends typeof aliasOnlyRef = 888> = [T, 777];

        const castVal: PureIface = (exprA as PureAlias<111>);
        const satVal = exprB satisfies PureIface;
        const nonNullVal = exprC!;
        const instVal = genericFn<PureAlias<222>>;
        const angledVal = (<PureIface>exprD);

        @decExpr
        class Decorated<T = 666> {
            prop: PureIface = propInit;
            [computedKey]: PureIface = 42;
            method<U>(this: PureIface, p: PureIface = paramInit): PureIface {
                return p;
            }
        }

        enum Color {
            Red = enumInit,
            "Green" = 7,
        }

        namespace Ns {
            export const inner: PureIface = nsInit;
        }

        import aliasMod = Outer.Inner;
        import reqMod = require("pkg");
        export = exportTarget;
    "#;

    let (full, js) = run_both(source, SourceType::ts());

    let js_ref_names: Vec<&str> = js.refs.iter().map(|(n, _, _)| n.as_str()).collect();
    let full_ref_names: Vec<&str> = full.refs.iter().map(|(n, _, _)| n.as_str()).collect();

    assert!(full_ref_names.contains(&"typeOnlyRef"));
    assert!(full_ref_names.contains(&"aliasOnlyRef"));
    assert!(!js_ref_names.contains(&"typeOnlyRef"));
    assert!(!js_ref_names.contains(&"aliasOnlyRef"));

    for expected_runtime in [
        "exprA",
        "exprB",
        "exprC",
        "genericFn",
        "exprD",
        "decExpr",
        "propInit",
        "paramInit",
        "p",
        "enumInit",
        "computedKey",
        "nsInit",
        "Outer",
        "exportTarget",
    ] {
        assert!(
            js_ref_names.contains(&expected_runtime),
            "missing runtime ref `{expected_runtime}` in {js_ref_names:?}"
        );
    }

    assert!(full.numbers.contains(&"999".to_string()));
    assert!(full.numbers.contains(&"888".to_string()));
    assert!(full.numbers.contains(&"777".to_string()));
    assert!(full.numbers.contains(&"666".to_string()));
    assert!(full.numbers.contains(&"111".to_string()));
    assert!(full.numbers.contains(&"222".to_string()));
    assert_eq!(js.numbers, vec!["42".to_string(), "7".to_string()]);

    let js_binding_names: Vec<&str> = js.bindings.iter().map(|(n, _, _)| n.as_str()).collect();
    for expected_binding in [
        "castVal",
        "satVal",
        "nonNullVal",
        "instVal",
        "angledVal",
        "Decorated",
        "p",
        "Color",
        "Ns",
        "inner",
        "aliasMod",
        "reqMod",
    ] {
        assert!(
            js_binding_names.contains(&expected_binding),
            "missing runtime binding `{expected_binding}` in {js_binding_names:?}"
        );
    }

    for (name, scope_id, depth) in &js.refs {
        assert!(
            full.refs.contains(&(name.clone(), *scope_id, *depth)),
            "scope/depth mismatch for `{name}`: ({scope_id:?}, {depth}) not in {:?}",
            full.refs
        );
    }
}

#[test]
fn traverse_js_with_reusable_ctx_preserves_ancestry_balance() {
    struct ParentRecorder(Vec<bool>);
    impl<'a> TraverseJs<'a, ()> for ParentRecorder {
        fn enter_identifier_reference(
            &mut self,
            _node: &mut IdentifierReference<'a>,
            ctx: &mut TraverseCtx<'a, ()>,
        ) {
            self.0.push(matches!(ctx.parent(), Ancestor::TSAsExpressionExpression(_)));
        }
    }

    let source = "function f<T>(x: T): T { return (x as T); }";
    let allocator = Allocator::default();
    let mut program = Source::from_str(source, SourceType::ts(), &allocator).parse().program;
    let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    let mut ctx = ReusableTraverseCtx::new((), scoping, &allocator);

    let mut recorder = ParentRecorder(Vec::new());
    traverse_js_mut_with_ctx(&mut recorder, &mut program, &mut ctx);
    assert_eq!(recorder.0, vec![true]);

    traverse_js_mut_with_ctx(&mut recorder, &mut program, &mut ctx);
    assert_eq!(recorder.0, vec![true, true]);
}

#[test]
fn traverse_js_preserves_class_scope_and_pruned_first_field_ancestry() {
    let source = "
        class Derived<T> extends BaseExpr {
            field: T = fieldInit;
        }
        const arrow = <T>(param: T): T => param;
    ";
    let (full, js) = run_both(source, SourceType::ts());

    let derived_scope = js.bindings.iter().find(|(n, _, _)| n == "Derived").unwrap().1;
    let base_ref = js.refs.iter().find(|(n, _, _)| n == "BaseExpr").unwrap();
    let field_ref = js.refs.iter().find(|(n, _, _)| n == "fieldInit").unwrap();
    assert_ne!(base_ref.1, derived_scope);
    assert_eq!(base_ref.1, field_ref.1);

    for event in &js.refs {
        assert!(full.refs.contains(event), "ref mismatch: {event:?} not in {:?}", full.refs);
    }
    for event in &js.bindings {
        assert!(
            full.bindings.contains(event),
            "binding mismatch: {event:?} not in {:?}",
            full.bindings
        );
    }
}
