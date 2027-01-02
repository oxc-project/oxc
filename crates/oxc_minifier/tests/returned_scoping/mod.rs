use std::cell::Cell;

use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::Allocator;
use oxc_ast::{
    AstKind,
    ast::{BindingIdentifier, IdentifierReference, Program},
};
use oxc_ast_visit::{
    Visit,
    walk::{walk_binding_identifier, walk_identifier_reference},
};
use oxc_codegen::Codegen;
use oxc_minifier::{CompressOptions, Compressor};
use oxc_parser::Source;
use oxc_semantic::{NodeId, ReferenceId, ScopeId, Scoping, SemanticBuilder, SymbolId};
use oxc_span::SourceType;
use oxc_syntax::scope::ScopeFlags;

/// The semantic ids in `program`, in traversal order.
#[derive(Default)]
struct SemanticIds {
    bindings: Vec<(String, SymbolId)>,
    references: Vec<(String, ReferenceId)>,
    scopes: Vec<ScopeId>,
    nodes: Vec<NodeId>,
}

impl SemanticIds {
    fn collect(program: &Program<'_>) -> Self {
        let mut ids = Self::default();
        ids.visit_program(program);
        ids
    }
}

impl<'a> Visit<'a> for SemanticIds {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        self.nodes.push(kind.node_id());
    }

    fn enter_scope(&mut self, _flags: ScopeFlags, scope_id: &Cell<Option<ScopeId>>) {
        self.scopes.push(scope_id.get().unwrap());
    }

    fn visit_binding_identifier(&mut self, it: &BindingIdentifier<'a>) {
        walk_binding_identifier(self, it);
        self.bindings.push((it.name.to_string(), it.symbol_id()));
    }

    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        walk_identifier_reference(self, it);
        self.references.push((it.name.to_string(), it.reference_id()));
    }
}

/// Assert that `scoping` agrees with a `Scoping` newly built from `program`.
#[track_caller]
fn assert_matches_new_scoping(program: &Program<'_>, scoping: &Scoping) {
    let old = SemanticIds::collect(program);
    let unique = old.nodes.iter().collect::<FxHashSet<_>>();
    assert_eq!(unique.len(), old.nodes.len(), "duplicate or missing node ids");

    let new_scoping = SemanticBuilder::new().build(program).semantic.into_scoping();
    let new = SemanticIds::collect(program);

    let mut symbols = FxHashMap::default();
    for ((name, old_id), (_, new_id)) in old.bindings.iter().zip(&new.bindings) {
        assert_eq!(symbols.entry(*old_id).or_insert(*new_id), new_id, "symbol of `{name}`");
        assert_eq!(
            scoping.symbol_flags(*old_id),
            new_scoping.symbol_flags(*new_id),
            "symbol flags of `{name}`"
        );
    }
    // The `var` of `catch (e) { var e }` also declares a binding that no identifier is linked to.
    for (old_id, new_id) in symbols.clone() {
        if let Some(old_var) = scoping.catch_var_binding(old_id) {
            symbols.insert(old_var, new_scoping.catch_var_binding(new_id).unwrap());
        }
    }
    for (old_id, new_id) in &symbols {
        assert_eq!(
            scoping.get_resolved_reference_ids(*old_id).len(),
            new_scoping.get_resolved_reference_ids(*new_id).len(),
            "reference count of `{}`",
            scoping.symbol_name(*old_id)
        );
    }

    let scopes =
        old.scopes.iter().copied().zip(new.scopes.iter().copied()).collect::<FxHashMap<_, _>>();
    for ((name, old_id), (_, new_id)) in old.references.iter().zip(&new.references) {
        let old_reference = scoping.get_reference(*old_id);
        let new_reference = new_scoping.get_reference(*new_id);
        assert_eq!(
            old_reference.symbol_id().map(|id| symbols[&id]),
            new_reference.symbol_id(),
            "symbol of the reference to `{name}`"
        );
        assert_eq!(
            old_reference.flags(),
            new_reference.flags(),
            "flags of a reference to `{name}`"
        );
        assert_eq!(
            scopes.get(&old_reference.scope_id()),
            Some(&new_reference.scope_id()),
            "scope of a reference to `{name}`"
        );
    }

    let mut bindings_in_live_scopes = 0;
    for (old_id, new_id) in old.scopes.iter().zip(&new.scopes) {
        let old_bindings = scoping.get_bindings(*old_id);
        bindings_in_live_scopes += old_bindings.len();
        let old_bindings = old_bindings
            .iter()
            .map(|(name, id)| (name.to_string(), symbols.get(id).copied()))
            .collect::<FxHashMap<_, _>>();
        let new_bindings = new_scoping
            .get_bindings(*new_id)
            .iter()
            .map(|(name, id)| (name.to_string(), Some(*id)))
            .collect::<FxHashMap<_, _>>();
        assert_eq!(old_bindings, new_bindings, "bindings of a scope");
        assert_eq!(
            scoping.scope_flags(*old_id),
            new_scoping.scope_flags(*new_id),
            "flags of a scope"
        );
        assert_eq!(
            scoping.scope_parent_id(*old_id).map(|id| scopes.get(&id).copied()),
            new_scoping.scope_parent_id(*new_id).map(Some),
            "parent of a scope"
        );
    }
    assert_eq!(
        bindings_in_live_scopes,
        scoping.iter_bindings().map(|(_, bindings)| bindings.len()).sum::<usize>(),
        "bindings in removed scopes"
    );

    let unresolved = |scoping: &Scoping| {
        scoping
            .root_unresolved_references()
            .iter()
            .map(|(name, ids)| (name.to_string(), ids.len()))
            .collect::<FxHashMap<_, _>>()
    };
    assert_eq!(unresolved(scoping), unresolved(&new_scoping), "unresolved references");
}

#[track_caller]
fn parse_and_eliminate<'a>(
    allocator: &'a Allocator,
    source_text: &'a str,
    source_type: SourceType,
    options: &CompressOptions,
) -> (Program<'a>, Scoping) {
    let ret = Source::from_str(source_text, source_type, allocator).parse();
    assert!(ret.diagnostics.is_empty(), "Parser errors: {:?}", ret.diagnostics);
    let mut program = ret.program;
    let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    let scoping = Compressor::new(allocator).dead_code_elimination_returning_scoping(
        &mut program,
        scoping,
        options.clone(),
    );
    (program, scoping)
}

/// Check the `Scoping` that `dead_code_elimination_returning_scoping` returns for `source_text`,
/// and return the output.
#[track_caller]
pub fn assert_returned_scoping(
    source_text: &str,
    source_type: SourceType,
    options: &CompressOptions,
) -> String {
    let allocator = Allocator::default();
    let (program, scoping) = parse_and_eliminate(&allocator, source_text, source_type, options);
    let code = Codegen::new().build(&program).code;
    assert_matches_new_scoping(&program, &scoping);
    assert_second_run_matches(source_text, source_type, options);
    code
}

/// Assert that a second run gives the same result with the returned `Scoping` as with a new one.
#[track_caller]
fn assert_second_run_matches(
    source_text: &str,
    source_type: SourceType,
    options: &CompressOptions,
) {
    let run_twice = |rebuild: bool, compress: bool| {
        let allocator = Allocator::default();
        let (mut program, mut scoping) =
            parse_and_eliminate(&allocator, source_text, source_type, options);
        if rebuild {
            scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
        }
        if compress {
            Compressor::new(&allocator).build_with_scoping(
                &mut program,
                scoping,
                CompressOptions::smallest(),
            );
            return Codegen::new().build(&program).code;
        }
        let scoping = Compressor::new(&allocator).dead_code_elimination_returning_scoping(
            &mut program,
            scoping,
            options.clone(),
        );
        let code = Codegen::new().build(&program).code;
        assert_matches_new_scoping(&program, &scoping);
        code
    };
    assert_eq!(run_twice(false, false), run_twice(true, false), "second dead-code elimination");
    assert_eq!(run_twice(false, true), run_twice(true, true), "compression of the result");
}

#[track_caller]
fn dce(source_text: &str) {
    dce_source_type(source_text, SourceType::mjs());
}

#[track_caller]
fn dce_source_type(source_text: &str, source_type: SourceType) {
    assert_returned_scoping(source_text, source_type, &CompressOptions::dce());
}

#[test]
fn removed_bindings() {
    dce("import { a } from 'a'; function f() {} class C {} var v = 1; const c = 1;");
    dce("export function f() { var unused = 1; let l = 1; function g() {} return 1 }");
    dce("if (false) { var kept; let dropped; } console.log(kept)");
    dce("if (false) { const f = (a, b) => { let c } }");
    dce("export function f() { return 1; var a = 1; function g(b) {} }");
}

#[test]
fn redeclarations() {
    dce("var a = 1; var a = 2; export {}");
    dce("var a = foo(); if (false) { var a = 2 } export { a }");
    dce("try { foo() } catch (e) { var e = 1 }");
}

#[test]
fn catch_parameter_and_var() {
    dce("try { foo() } catch (e) { for (var e = 1; e !== 2; e = 2) bar(e) } if (false) baz(e)");
}

/// Removing one declaration of a name can bind another one in the same scope.
#[test]
fn shadowed_functions() {
    dce("foo(function f() { let f = true; bar() })");
    dce("foo(function f(f) { return f })");
    let script = SourceType::cjs();
    dce_source_type("var f = 1; foo(f); switch (1) { default: function f() {} }", script);
    dce_source_type("if (false) { function f() {} } { function f() {} foo(f) }", script);
    dce_source_type("var f = 1; { let f; { function f() {} foo(f) } }", script);
}

/// Rolldown walks the ancestors of `Reference::scope_id`.
#[test]
fn moved_code() {
    // A removed block or class.
    dce("export function f() { { g(() => a) } }");
    dce("export function f() { if (true) { g(() => a); g(a) } }");
    dce("class A { [g(() => a)] = 1 }");
    dce("class A extends g(() => a) {}");
    dce("class A { static { g(() => a) } }");
    // Unwrapping this block does not request another pass.
    dce("export function f() { for (;;) { g(() => a) } }");
    // A variable inlined into a loop head, which is in the scope of the loop.
    dce(
        "export async function f() { var iter = { get a() {} }; for await (var x of iter) return 1 }",
    );
    dce("export function f() { var iter = g(() => a); for (let x of iter) h(x) }");
    // An inlined function call.
    dce("export function f() { (() => { g(() => a) })() }");
}

/// The scope of a parameter decorator is the class, not the constructor.
#[test]
fn parameter_decorators() {
    dce_source_type(
        "export class A { constructor(@d(x, () => y) x, @d(x) ...z) { { g(() => a) } } }",
        SourceType::ts(),
    );
}

/// Class code is strict, but what is left of a removed class is not.
#[test]
fn strict_mode_of_removed_class() {
    let script = SourceType::cjs();
    dce_source_type("class A { [(() => { let q = 1; g(q); })()] = 1; }", script);
    dce_source_type("class A extends (() => { let q = 1; return g(q); })() {}", script);
    dce_source_type("class A { [g(() => { 'use strict'; { h(() => a) } })] = 1 }", script);
    dce_source_type("'use strict'; class A { [g(() => { { h(() => a) } })] = 1 }", script);
    // A script keeps its top-level classes.
    let nested = "function f() { class A { [(() => { let q = 1; g(q); })()] = 1; } } f()";
    dce_source_type(nested, SourceType::script());
    let nested = "function f() { class A extends (() => { let q = 1; return g(q); })() {} } f()";
    dce_source_type(nested, SourceType::script());
    // The name of a function in a block is hoisted once the block is sloppy mode code.
    dce_source_type("class A { [g(() => { { function f() {} h(f); i(f) } })] = 1 }", script);
    // The name of an async or generator function is not.
    for function in ["async function f() {}", "function* f() {}"] {
        let source = format!("class A {{ [g(() => {{ {{ {function} h(f) }} h(f) }})] = 1 }}");
        dce_source_type(&source, script);
    }
    // Neither is any in TypeScript.
    dce_source_type("{ function f() {} g(f) } if (false) x();", SourceType::ts().with_script(true));
}

/// A reference can outlive the declaration it resolved to.
#[test]
fn references_to_removed_declarations() {
    dce("export function f() { h(() => v); return 1; let v = 1 }");
    dce("export function f() { h(() => v); return 1; class v {} }");
    dce("(class C { [g(() => C)] = 1 })");
    // Now they mean an outer binding.
    dce("let v = foo(); g(v); export function f() { h(() => v); return 1; let v = 1 }");
    // An outer `arguments` is not visible in a function.
    let script = SourceType::cjs();
    dce_source_type(
        "function o(arguments) { g(arguments); return function () { h(() => arguments); return 1; let arguments = 1 } } o(1)",
        script,
    );
    dce_source_type("function o() { return g(f); { function f() {} } } o()", script);
}

/// Rolldown reads `ReferenceFlags::MemberWriteTarget` to find writes to imports.
#[test]
fn member_write_targets() {
    dce("import { a, b } from 'a'; (false ? a : b).c = 1");
    dce("import { a, b } from 'a'; (false ? a : b)[c] += 1");
    dce("import { a, b } from 'a'; (false ? a : b).c.d++");
    dce("import { a, b } from 'a'; delete (false ? a : b).c");
    dce("import { a, b } from 'a'; [(false ? a : b).c] = [1]");
    dce("import { a, b } from 'a'; for ((false ? a : b).c of d) {}");
    dce("import { a, b } from 'a'; (false ? c : d ? a : b).e = 1");
    dce("import { a, b } from 'a'; (false ? c : a || b).e = 1");
    dce("import { a } from 'a'; (false ? c : a.get()).e = 1");
    dce("import { a, b } from 'a'; (false ? c : (a(), b)).e = 1");
    dce("import { a, b } from 'a'; (false ? c : { d }[a] || b).e = 1");
    dce("import { a, b } from 'a'; (false ? c : a = b).e = 1");
    // The flag can also move away from the operand that had it.
    dce("import { a, b } from 'a'; (true ? b : a).c = 1; (0, a).c = 1");
}

#[test]
fn unresolved_references() {
    dce("export const a = undefined, b = [undefined, foo];");
    dce("export const a = [NaN, Infinity, Number.NaN];");
    dce("if (false) { foo(bar) } foo()");
    dce("console.log(void foo)");
}

#[test]
fn direct_eval() {
    dce("export function f() { if (false) { eval('x') } let a = 1; return () => 1 }");
}

#[test]
fn merged_re_exports() {
    dce("import { a } from 'a'; export { a as b };");
    dce("import { a } from 'a'; export { a as b, a as c };");
    dce("import { 'a-b' as a } from 'a'; export { a as b };");
    dce("import a from 'a'; export { a as b };");
    dce("import * as a from 'a'; export { a };");
}

#[test]
fn unchanged() {
    dce("import { a } from 'a'; export function f(b) { return a(b, foo) }");
}
