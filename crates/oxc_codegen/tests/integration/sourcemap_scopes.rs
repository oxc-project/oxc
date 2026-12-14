//! `scopes` and `ranges` of the ECMA-426 Scopes proposal, from
//! [`CodegenOptions::scopes`].

use std::{fmt::Write, path::PathBuf};

use oxc_allocator::Allocator;
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_mangler::{MangleOptions, Mangler};
use oxc_parser::Source;
use oxc_sourcemap::{
    GeneratedRange, OriginalScope, Position, ScopeDecodeMode, ScopeInfo, SourceMap, StackFrameType,
};
use oxc_span::SourceType;

fn options(minify: bool) -> CodegenOptions {
    CodegenOptions {
        source_map_path: Some(PathBuf::from("input.js")),
        scopes: true,
        ..if minify { CodegenOptions::minify() } else { CodegenOptions::default() }
    }
}

/// Print `source_text`, mangled if `mangle`, and render the decoded scope information.
fn render(source_text: &str, source_type: SourceType, mangle: bool) -> String {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, source_type, &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "parse errors: {:?}", ret.diagnostics);
    let program = ret.program;

    let codegen = Codegen::new().with_options(options(mangle));
    let codegen = if mangle {
        let mangler = Mangler::new()
            .with_options(MangleOptions { top_level: Some(true), ..MangleOptions::default() })
            .build(&program);
        codegen
            .with_scoping(Some(mangler.scoping))
            .with_private_member_mappings(Some(mangler.class_private_mappings))
    } else {
        codegen
    };
    let ret = codegen.build(&program);
    let map = ret.map.expect("sourcemap should be generated");

    // Strict decoding rejects malformed or inconsistent scope information.
    let info = map
        .decode_scope_info(ScopeDecodeMode::Strict)
        .expect("scope information should decode")
        .expect("scope information should be generated");

    // The encoded fields survive a JSON round trip.
    let json = map.to_json_string();
    let decoded = SourceMap::from_json_string(&json).unwrap();
    assert_eq!(decoded.decode_scope_info(ScopeDecodeMode::Strict).unwrap().as_ref(), Some(&info));

    let mut out = String::new();
    writeln!(out, "========== {} ==========", if mangle { "mangled" } else { "printed" }).unwrap();
    out.push_str(&ret.code);
    out.push_str("---------- scopes ----------\n");
    for scopes in info.scopes.iter().flatten() {
        for scope in scopes {
            render_scope(&map, scope, 0, &mut out);
        }
    }
    out.push_str("---------- ranges ----------\n");
    for range in &info.ranges {
        render_range(&map, &info, range, 0, &mut out);
    }
    out
}

fn position(position: Position) -> String {
    format!("{}:{}", position.line, position.column)
}

fn name<'m>(map: &'m SourceMap<'_>, index: u32) -> &'m str {
    map.get_name(index).expect("name should exist")
}

fn render_scope(map: &SourceMap, scope: &OriginalScope, depth: usize, out: &mut String) {
    write!(
        out,
        "{:indent$}{} {}-{}",
        "",
        scope.kind.map_or("?", |kind| name(map, kind)),
        position(scope.start),
        position(scope.end),
        indent = depth * 2,
    )
    .unwrap();
    if let Some(scope_name) = scope.name {
        write!(out, " `{}`", name(map, scope_name)).unwrap();
    }
    if scope.is_stack_frame {
        out.push_str(" frame");
    }
    if !scope.variables.is_empty() {
        let variables: Vec<_> = scope.variables.iter().map(|&v| name(map, v)).collect();
        write!(out, " [{}]", variables.join(", ")).unwrap();
    }
    out.push('\n');
    for child in &scope.children {
        render_scope(map, child, depth + 1, out);
    }
}

fn render_range(
    map: &SourceMap,
    info: &ScopeInfo,
    range: &GeneratedRange,
    depth: usize,
    out: &mut String,
) {
    write!(
        out,
        "{:indent$}{}-{}",
        "",
        position(range.start),
        position(range.end),
        indent = depth * 2,
    )
    .unwrap();
    match range.stack_frame_type {
        StackFrameType::None => {}
        StackFrameType::Original => out.push_str(" frame"),
        StackFrameType::Hidden => out.push_str(" hidden"),
    }
    if let Some(definition) = range.definition {
        let scope = info.original_scope(definition).expect("definition should exist");
        write!(out, " -> {}", scope.kind.map_or("?", |kind| name(map, kind))).unwrap();
        if let Some(scope_name) = scope.name {
            write!(out, " `{}`", name(map, scope_name)).unwrap();
        }
        write!(out, " {}", position(scope.start)).unwrap();
        let bindings: Vec<_> = scope
            .variables
            .iter()
            .zip(&range.bindings)
            .map(|(&variable, bindings)| {
                let expressions: Vec<_> = bindings
                    .iter()
                    .map(|binding| binding.expression.map_or("<unavailable>", |e| name(map, e)))
                    .collect();
                format!("{}={}", name(map, variable), expressions.join("|"))
            })
            .collect();
        if !bindings.is_empty() {
            write!(out, " [{}]", bindings.join(", ")).unwrap();
        }
    }
    out.push('\n');
    for child in &range.children {
        render_range(map, info, child, depth + 1, out);
    }
}

fn snapshot(name: &str, cases: &[(&str, SourceType)]) {
    let mut out = String::new();
    for (source_text, source_type) in cases {
        out.push_str("########## input ##########\n");
        out.push_str(source_text);
        if !source_text.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&render(source_text, *source_type, false));
        out.push_str(&render(source_text, *source_type, true));
        out.push('\n');
    }
    insta::with_settings!({ prepend_module_to_snapshot => false, omit_expression => true }, {
        insta::assert_snapshot!(name, out);
    });
}

#[test]
fn disabled_by_default() {
    let allocator = Allocator::default();
    let ret = Source::from_str("function f(a) { let b; }", SourceType::mjs(), &allocator).parse();
    let map = Codegen::new()
        .with_options(CodegenOptions {
            source_map_path: Some(PathBuf::from("input.js")),
            ..CodegenOptions::default()
        })
        .build(&ret.program)
        .map
        .unwrap();
    assert!(map.get_encoded_scopes().is_none());
    assert!(map.get_encoded_ranges().is_none());
    assert!(!map.to_json_string().contains("\"scopes\""));
}

#[test]
fn scopes() {
    let mjs = SourceType::mjs();
    let cjs = SourceType::cjs();
    snapshot(
        "sourcemap_scopes",
        &[
            (
                "import def, { named as alias } from 'mod';\nimport * as ns from 'mod';\nexport const value = def + alias + ns;\n",
                mjs,
            ),
            (
                "var top = 1;\nfunction outer(first, { second, third: [fourth] }, ...rest) {\n  var hoisted = first;\n  if (second) {\n    let inner = fourth;\n    var alsoHoisted = inner;\n  }\n  return function named(x) { return x + hoisted + alsoHoisted + rest; };\n}\nouter(top);\n",
                cjs,
            ),
            (
                "const arrow = (a, b = 1) => a + b;\nconst expr = function () { return arrow(1); };\nlet asyncArrow = async (value) => { await value; };\n",
                mjs,
            ),
            (
                "class Counter {\n  #count = 0;\n  static instances = 0;\n  static { let created = 0; Counter.instances = created; }\n  increment(step) { this.#count += step; return this.#count; }\n  get count() { return this.#count; }\n  #reset(to) { this.#count = to; }\n}\nexport { Counter };\n",
                mjs,
            ),
            (
                "const object = {\n  method(arg) { return arg; },\n  get getter() { return 1; },\n  property: (x) => x,\n};\nexport default object;\n",
                mjs,
            ),
            (
                "for (let i = 0; i < 1; i++) { const j = i; }\nfor (const key in {}) {}\nfor (var item of []) { let copy = item; }\nswitch (1) { case 1: { let z; } let y; }\ntry { let t; } catch ({ message }) { let u = message; } finally { let f; }\ntry {} catch {}\n{}\n{ let unused; }\n",
                mjs,
            ),
            // https://github.com/oxc-project/oxc/issues/25537
            (
                "function sum(arr) {\n  return arr.reduce((acc, x) => acc + x, 0);\n}\nexport { sum };\n",
                mjs,
            ),
            (
                "// Columns are counted in UTF-16 code units.\nconst \u{1d465} = '\u{1f600}'; function f(\u{3b1}) { let \u{3b2} = \u{3b1}; return \u{3b2}; }\nexport { f };\n",
                mjs,
            ),
            (
                "function f<T>(a: T, cb: (b: T) => void): void { let c: T = a; cb(c); }\ndeclare function g(x: number): void;\nfunction h(x: number): void;\nfunction h(x: any) {}\nabstract class A { abstract m(x: number): void; n(y: number) {} }\nexport { f, h, A };\n",
                SourceType::ts(),
            ),
            (
                "import { a, b as c, type T } from 'mod';\nimport type { U } from 'mod';\nimport { 'd' as d } from 'mod';\nexport { a, c, d };\n",
                SourceType::ts(),
            ),
            (
                "function f(x = null as unknown as (y: number) => void, z = <(w: string) => void>g) { let v: (u: number) => void = x; }\nexport { f };\n",
                SourceType::ts(),
            ),
            (
                "namespace N { export const inner = 1; var hoisted = 2; function fn(p: number) { return p; } }\ndeclare module 'm' { const ambient: number; }\nenum E { A }\nconst enum CE { B }\ndeclare enum DE { C }\nimport Alias = N.inner;\nexport const outer = 1;\n",
                SourceType::ts(),
            ),
            (
                "const \\u0061b = 1;\nfunction f\\u0063(\\u{64}) { let e = \\u{64}; return e; }\nexport { ab, fc };\n",
                mjs,
            ),
            (
                "const obj = { prop: () => 1, other: function () {} };\nclass C { field = () => 2; #priv = function () {}; static s = () => 3; ['computed'] = () => 4; }\nlet assigned;\nassigned = () => 5;\nconst { destructured = () => 6 } = obj;\nfunction params(param = () => 7) {}\nexport { C, assigned, destructured, params };\n",
                mjs,
            ),
            (
                "const key = 'k';\nconst object = { [key + (() => 1)()]: 1, [(() => 'm')()](arg) { return arg; } };\nclass K { [(() => 'n')()](arg) { return arg; } }\nswitch ((() => 1)()) { case 1: let y; }\nexport { object, K };\n",
                mjs,
            ),
        ],
    );
}
