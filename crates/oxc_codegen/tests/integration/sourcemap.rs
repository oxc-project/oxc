use std::path::PathBuf;

use oxc_allocator::Allocator;
use oxc_ast::ast::{ArrowFunctionBody, BinaryOperator, Expression, Statement, UnaryOperator};
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_index::IndexVec;
use oxc_parser::Source;
use oxc_span::{SPAN, SourceType, Span};
use oxc_str::CompactStr;
use rustc_hash::FxHashMap;

use crate::tester::default_options;

#[derive(Clone, Copy)]
struct Position {
    line: u32,
    col: u32,
}

#[derive(Clone, Copy)]
struct Mapping {
    dst: Position,
    src: Position,
}

fn pos(line: u32, col: u32) -> Position {
    Position { line, col }
}

fn sourcemap_tokens(source_text: &str, source_type: SourceType) -> Vec<Mapping> {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, source_type, &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "parse errors: {:?}", ret.diagnostics);

    Codegen::new()
        .with_options(default_options())
        .build(&ret.program)
        .map
        .expect("sourcemap should be generated")
        .get_tokens()
        .map(|token| Mapping {
            dst: pos(token.get_dst_line(), token.get_dst_col()),
            src: pos(token.get_src_line(), token.get_src_col()),
        })
        .collect()
}

fn has_mapping(tokens: &[Mapping], src: Position, dst: Position) -> bool {
    tokens.iter().any(|token| {
        token.src.line == src.line
            && token.src.col == src.col
            && token.dst.line == dst.line
            && token.dst.col == dst.col
    })
}

fn first_generated_position_for_source(tokens: &[Mapping], src: Position) -> Option<Position> {
    tokens
        .iter()
        .filter(|token| token.src.line == src.line && token.src.col == src.col)
        .map(|token| token.dst)
        .min_by_key(|position| (position.line, position.col))
}

fn assert_source_maps_after_indent(
    tokens: &[Mapping],
    src: Position,
    wrong_dst: Position,
    correct_dst: Position,
) {
    assert!(!has_mapping(tokens, src, wrong_dst));
    assert!(has_mapping(tokens, src, correct_dst));
}

fn assert_member_start_maps_before_key(
    tokens: &[Mapping],
    member_start: Position,
    key_start: Position,
) {
    let member_start = first_generated_position_for_source(tokens, member_start)
        .expect("member start should be mapped");
    let key_start = first_generated_position_for_source(tokens, key_start)
        .expect("member key should be mapped");

    assert_eq!(member_start.line, key_start.line);
    assert!(member_start.col < key_start.col);
}

/// Upstream may have modified the AST to include incorrect spans.
/// e.g. <https://github.com/rolldown/rolldown/blob/v1.0.0-beta.19/crates/rolldown/src/utils/ecma_visitors/mod.rs>
#[test]
fn incorrect_ast() {
    let allocator = Allocator::default();
    let source_type = SourceType::ts();
    let source_text = "foo\nvar bar = '测试'";
    let ret = Source::from_str(source_text, source_type, &allocator).parse();
    assert!(ret.diagnostics.is_empty());

    let mut program = ret.program;
    program.span = Span::new(0, 0);
    if let Statement::ExpressionStatement(s) = &mut program.body[0] {
        s.span = Span::new(17, 17);
        if let Expression::Identifier(ident) = &mut s.expression {
            ident.span = Span::new(17, 17);
        }
    }

    let ret = Codegen::new().with_options(default_options()).build(&program);
    assert!(ret.map.is_some(), "sourcemap exists");
}

#[test]
fn generated_if_conditions_are_unmapped() {
    let source = "before(); if (first || second) { body(); } else { other(); } after();";
    for minify in [false, true] {
        for synthetic in [false, true] {
            let allocator = Allocator::default();
            let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
            assert!(parsed.diagnostics.is_empty());
            let mut program = parsed.program;
            if synthetic {
                let Statement::IfStatement(statement) = &mut program.body[1] else {
                    unreachable!();
                };
                // Generated cache checks retain source spans on their operands.
                statement.span = Span::default();
            }
            let output = Codegen::new()
                .with_options(CodegenOptions { minify, ..default_options() })
                .build(&program);
            let map = output.map.unwrap();
            let table = map.generate_lookup_table();
            for name in ["before", "first", "second", "body", "other", "after"] {
                let offset = output.code.find(name).unwrap();
                let prefix = &output.code[..offset];
                let line =
                    u32::try_from(prefix.bytes().filter(|&byte| byte == b'\n').count()).unwrap();
                let column = u32::try_from(prefix.rsplit('\n').next().unwrap().len()).unwrap();
                let source_id =
                    map.lookup_token(&table, line, column).and_then(|token| token.get_source_id());
                let expected =
                    if synthetic && matches!(name, "first" | "second") { None } else { Some(0) };
                assert_eq!(source_id, expected, "{name}, minify={minify}, synthetic={synthetic}");
            }
        }
    }
}

// A fully synthesized conditional, such as the `typeof X === "undefined" ? Object : X` guard the
// legacy decorator metadata transform emits, is not authored code. Its generated line must not
// inherit the mapping of the last mapped token, which coverage remappers would read as a branch
// of the user's code with an unreachable arm.
// <https://github.com/oxc-project/oxc/issues/32471>
#[test]
fn generated_conditions_are_unmapped() {
    let allocator = Allocator::default();
    let ast = oxc_ast::builder::DummyAstBuilder::new(&allocator);
    let source = "before();\nuser ? ok : no;\nafter();";
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;

    // `typeof A === "undefined" ? Object : A`, every node generated with an empty span.
    let identifier = |name| Expression::new_identifier(SPAN, name, &ast);
    let typeof_a =
        Expression::new_unary_expression(SPAN, UnaryOperator::Typeof, identifier("A"), &ast);
    let undefined = Expression::new_string_literal(SPAN, "undefined", None, &ast);
    let test = Expression::new_binary_expression(
        SPAN,
        typeof_a,
        BinaryOperator::StrictEquality,
        undefined,
        &ast,
    );
    let guard = Expression::new_conditional_expression(
        SPAN,
        test,
        identifier("Object"),
        identifier("A"),
        &ast,
    );
    let statement = Statement::new_expression_statement(SPAN, guard, &ast);
    program.body.insert(1, statement);

    for minify in [false, true] {
        let output = Codegen::new()
            .with_options(CodegenOptions { minify, ..default_options() })
            .build(&program);
        let code = &output.code;
        let map = output.map.unwrap();
        for token in ["typeof", "undefined", "Object", if minify { ":A" } else { ": A" }] {
            assert!(
                !is_mapped_at(code, &map, code.find(token).unwrap()),
                "generated guard token `{token}` should not map to the source, minify={minify}"
            );
        }
        for name in ["before", "user", "ok", "no", "after"] {
            assert!(
                is_mapped_at(code, &map, code.find(name).unwrap()),
                "user token `{name}` should still map to the source, minify={minify}"
            );
        }
    }
}

/// Whether the generated byte at `offset` in `code` resolves to a source position.
fn is_mapped_at(code: &str, map: &oxc_sourcemap::SourceMap, offset: usize) -> bool {
    let prefix = &code[..offset];
    let line = u32::try_from(prefix.bytes().filter(|&byte| byte == b'\n').count()).unwrap();
    let column = u32::try_from(prefix.rsplit('\n').next().unwrap().len()).unwrap();
    let table = map.generate_lookup_table();
    map.lookup_token(&table, line, column).and_then(|token| token.get_source_id()).is_some()
}

// A generated block, such as a bundler's CommonJS module wrapper, keeps source spans on the code
// it wraps. Its closing `}` must not inherit the mapping of the last statement inside it, which a
// lookup on the same generated line, as in minified output, would otherwise resolve to.
#[test]
fn generated_block_closing_braces_are_unmapped() {
    // `print_curly_braces`: a generated function body.
    let source = "wrap(() => { a(); });\nafter();";
    let allocator = Allocator::default();
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;
    let Statement::ExpressionStatement(statement) = &mut program.body[0] else {
        unreachable!();
    };
    let Expression::CallExpression(call) = &mut statement.expression else {
        unreachable!();
    };
    call.span = Span::default();
    let Some(Expression::ArrowFunctionExpression(arrow)) = call.arguments[0].as_expression_mut()
    else {
        unreachable!();
    };
    arrow.span = Span::default();
    let ArrowFunctionBody::FunctionBody(body) = &mut arrow.body else {
        unreachable!();
    };
    body.span = Span::default();
    let output = Codegen::new()
        .with_options(CodegenOptions { minify: true, ..default_options() })
        .build(&program);
    let code = &output.code;
    assert_eq!(code, "wrap(()=>{a()});after();");
    let map = output.map.unwrap();
    assert!(is_mapped_at(code, &map, code.find("a(").unwrap()));
    assert!(!is_mapped_at(code, &map, code.find('}').unwrap()), "function body `}}`");
    assert!(is_mapped_at(code, &map, code.find("after").unwrap()));

    // `print_block_end`: the block that keeps a generated `if` from capturing the outer `else`.
    let source = "if (foo) {\n  if (bar)\n    baz();\n} else\n  qux();";
    let allocator = Allocator::default();
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;
    let Statement::IfStatement(outer_if) = &mut program.body[0] else {
        unreachable!();
    };
    let Statement::BlockStatement(block) = &mut outer_if.consequent else {
        unreachable!();
    };
    let mut inner_if = block.body.remove(0);
    let Statement::IfStatement(statement) = &mut inner_if else {
        unreachable!();
    };
    statement.span = Span::default();
    outer_if.consequent = inner_if;
    let output = Codegen::new()
        .with_options(CodegenOptions { minify: true, ..default_options() })
        .build(&program);
    let code = &output.code;
    assert_eq!(code, "if(foo){if(bar)baz()}else qux();");
    let map = output.map.unwrap();
    assert!(is_mapped_at(code, &map, code.find("baz").unwrap()));
    assert!(!is_mapped_at(code, &map, code.find('}').unwrap()), "block `}}`");
    assert!(is_mapped_at(code, &map, code.find("qux").unwrap()));
}

/// Test that sourcemaps don't contain invalid tokens for positions beyond source content.
/// This addresses the issue where oxc_codegen adds semicolons/newlines and creates tokens
/// for positions that don't exist in the original source.
/// See: https://github.com/rolldown/rolldown/pull/6750
#[test]
fn no_invalid_tokens_beyond_source() {
    let test_cases = vec![
        // Export statement without trailing semicolon
        "export default { foo }",
        // Variable declaration without trailing semicolon
        "const a = 1",
        // Function without trailing semicolon
        "function foo() { return 42 }",
        // Object with shorthand property
        "const obj = { foo }",
    ];

    for source_text in test_cases {
        let allocator = Allocator::default();
        let source_type = SourceType::mjs();
        let ret = Source::from_str(source_text, source_type, &allocator).parse();
        assert!(ret.diagnostics.is_empty());

        let result = Codegen::new()
            .with_options(CodegenOptions {
                source_map_path: Some(PathBuf::from("test.js")),
                ..Default::default()
            })
            .build(&ret.program);

        let map = result.map.unwrap();
        // Verify all tokens have source positions within bounds
        for token in map.get_tokens() {
            if let Some(source_id) = token.get_source_id()
                && let Some(content) = map.get_source_content(source_id)
            {
                let src_line = token.get_src_line() as usize;
                let src_col = token.get_src_col() as usize;

                let lines: Vec<&str> = content.split('\n').collect();
                assert!(
                    src_line < lines.len(),
                    "Invalid token: line {src_line} is beyond source line count {} for source '{source_text}'",
                    lines.len(),
                );

                let line_content = lines[src_line];
                let line_len_utf16: usize = line_content.chars().map(char::len_utf16).sum();
                assert!(
                    src_col < line_len_utf16,
                    "Invalid token: column {src_col} is beyond line length {line_len_utf16} for line '{line_content}' in source '{source_text}'",
                );
            }
        }
    }
}

#[test]
fn empty_body_semicolon_mappings() {
    let tokens = sourcemap_tokens("for (;;);\ndo; while (x);", SourceType::mjs());
    assert!(first_generated_position_for_source(&tokens, pos(0, 8)).is_none());
    assert!(has_mapping(&tokens, pos(1, 2), pos(1, 2)));
}

#[test]
fn decorated_rest_parameter_maps_ellipsis_to_parameter_start() {
    let tokens = sourcemap_tokens(
        "class C {\n\tconstructor(@dec ...args: string[]) {}\n}",
        SourceType::ts(),
    );
    assert!(has_mapping(&tokens, pos(1, 13), pos(1, 18)));
}

#[test]
fn indented_statement_mappings_start_after_generated_indent() {
    let tokens = sourcemap_tokens(
        r"if (foo) {
  bar();
}",
        SourceType::mjs(),
    );

    assert_source_maps_after_indent(&tokens, pos(1, 2), pos(1, 0), pos(1, 1));
}

// `Directive`, `ImportDeclaration`, `ExportNamedDeclaration`,
// `ExportAllDeclaration`, and `ExportDefaultDeclaration` previously called
// `add_source_mapping` *before* `print_indent`, anchoring the mapping at
// gen col 0 (whitespace) instead of the start of the keyword.
#[test]
fn top_level_decl_mappings_start_after_generated_indent() {
    // Wrap the imports/exports in an ambient module so the body is
    // indented, exposing the order of `add_source_mapping` vs `print_indent`.
    let tokens = sourcemap_tokens(
        r#"declare module "m" {
"use strict";
import { x } from "x";
export { x } from "x";
export * from "x";
export default 1;
}"#,
        SourceType::ts(),
    );

    // Directive `"use strict"` source col 0 of line 1 → gen col 1 (after tab),
    // not gen col 0.
    assert_source_maps_after_indent(&tokens, pos(1, 0), pos(1, 0), pos(1, 1));
    // ImportDeclaration
    assert_source_maps_after_indent(&tokens, pos(2, 0), pos(2, 0), pos(2, 1));
    // ExportNamedDeclaration
    assert_source_maps_after_indent(&tokens, pos(3, 0), pos(3, 0), pos(3, 1));
    // ExportAllDeclaration
    assert_source_maps_after_indent(&tokens, pos(4, 0), pos(4, 0), pos(4, 1));
    // ExportDefaultDeclaration
    assert_source_maps_after_indent(&tokens, pos(5, 0), pos(5, 0), pos(5, 1));
}

#[test]
fn class_member_mappings_start_before_member_keys() {
    let tokens = sourcemap_tokens(
        r"class Foo {
  get value() {
    return 1;
  }

  static load() {
    return 1;
  }
}",
        SourceType::ts(),
    );

    assert_member_start_maps_before_key(&tokens, pos(1, 2), pos(1, 6));
    assert_member_start_maps_before_key(&tokens, pos(5, 2), pos(5, 9));
}

// `print_block_end` wraps a non-block consequent when codegen must preserve
// `else` binding. For parser-produced source this shape is not naturally
// reachable - an outer `else` either binds to the nearest inner `if`, or the
// source uses an explicit block and goes through `print_block_statement`.
// Consumers can still hit this path when printing transformed or hand-built ASTs.
#[test]
fn synthesized_block_closing_braces_are_mapped() {
    let source_text = "if (foo) {\n  if (bar)\n    baz();\n} else\n  qux();";
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, SourceType::mjs(), &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "parse errors: {:?}", ret.diagnostics);

    let mut program = ret.program;
    let Statement::IfStatement(outer_if) = &mut program.body[0] else {
        panic!("expected outer if statement");
    };
    let consequent = {
        let Statement::BlockStatement(block) = &mut outer_if.consequent else {
            panic!("expected block statement");
        };
        assert_eq!(block.body.len(), 1);
        block.body.remove(0)
    };
    outer_if.consequent = consequent;

    let ret = Codegen::new().with_options(default_options()).build(&program);
    assert_eq!(ret.code, "if (foo) {\n\tif (bar) baz();\n} else qux();\n");

    let tokens: Vec<Mapping> = ret
        .map
        .expect("sourcemap should be generated")
        .get_tokens()
        .map(|token| Mapping {
            dst: pos(token.get_dst_line(), token.get_dst_col()),
            src: pos(token.get_src_line(), token.get_src_col()),
        })
        .collect();

    // The emitted `}` after `if (bar) baz();` maps back to the end of `baz();`.
    assert!(
        has_mapping(&tokens, pos(2, 9), pos(2, 0)),
        "expected the synthesized block closing brace to map back to the wrapped if statement",
    );
}

/// Print `source_text`, whose second statement is `x = <call>`, after `generate` clears the spans
/// of the call's callee, as a transform does for the callee it generates.
fn tokens_with_generated_callee(
    source_text: &str,
    generate: impl FnOnce(&mut Expression<'_>),
) -> Vec<Mapping> {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, SourceType::mjs(), &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "parse errors: {:?}", ret.diagnostics);

    let mut program = ret.program;
    let Statement::ExpressionStatement(stmt) = &mut program.body[1] else {
        panic!("expected expression statement");
    };
    let Expression::AssignmentExpression(assign) = &mut stmt.expression else {
        panic!("expected assignment expression");
    };
    let Expression::CallExpression(call) = &mut assign.right else {
        panic!("expected call expression");
    };
    generate(&mut call.callee);

    let ret = Codegen::new().with_options(default_options()).build(&program);
    assert_eq!(ret.code, format!("{source_text}\n"));
    ret.map
        .expect("sourcemap should be generated")
        .get_tokens()
        .map(|token| Mapping {
            dst: pos(token.get_dst_line(), token.get_dst_col()),
            src: pos(token.get_src_line(), token.get_src_col()),
        })
        .collect()
}

// A call to a generated callee, such as a transformer's helper, maps at the callee to the
// call's own span, so a stack trace through the call points at the source of the call.
#[test]
fn call_with_generated_callee_maps_to_call_span() {
    let tokens = tokens_with_generated_callee("foo();\nx = bar(1);", |callee| {
        let Expression::Identifier(callee) = callee else {
            panic!("expected identifier callee");
        };
        callee.span = Span::default();
    });
    assert!(has_mapping(&tokens, pos(1, 4), pos(1, 4)), "generated callee maps to the call");
}

// A member callee can keep a span while the object it prints first is generated, as in
// `Math.pow(a, b)` lowered from `a ** b`. The call maps at its start all the same.
#[test]
fn call_with_generated_member_callee_object_maps_to_call_span() {
    let tokens = tokens_with_generated_callee("foo();\nx = Math.pow(a, b);", |callee| {
        let Expression::StaticMemberExpression(member) = callee else {
            panic!("expected static member callee");
        };
        let Expression::Identifier(object) = &mut member.object else {
            panic!("expected identifier object");
        };
        object.span = Span::default();
        member.property.span = Span::default();
    });
    assert!(has_mapping(&tokens, pos(1, 4), pos(1, 4)), "generated object maps to the call");
}

// Both `)` of `factory()()` should map to their own source position
// at the gen position of the `)`, not one past it.
#[test]
fn call_end_mapping_lands_at_close_paren() {
    let tokens = sourcemap_tokens("factory()()", SourceType::mjs());
    assert!(has_mapping(&tokens, pos(0, 8), pos(0, 8)), "inner `)`");
    assert!(has_mapping(&tokens, pos(0, 10), pos(0, 10)), "outer `)`");
}

// `print_block_end`: source `}` → gen `}`, not the `;` that follows.
#[test]
fn block_end_mapping_lands_at_close_brace() {
    let source = "const fn = () => { return 1 }";
    let src_brace = u32::try_from(source.rfind('}').unwrap()).unwrap();
    let tokens = sourcemap_tokens(source, SourceType::mjs());
    assert!(has_mapping(&tokens, pos(0, src_brace), pos(2, 0)));
}

// `print_curly_braces` (shared by class body, switch, TS enum/interface/
// typeliteral/module): pin one to cover the shared helper.
#[test]
fn class_body_close_brace_lands_at_close_brace() {
    let source = "class C { a; }";
    let src_brace = u32::try_from(source.rfind('}').unwrap()).unwrap();
    let tokens = sourcemap_tokens(source, SourceType::mjs());
    assert!(has_mapping(&tokens, pos(0, src_brace), pos(2, 0)));
}

#[test]
fn array_close_bracket_lands_at_close_bracket() {
    let source = "const a = [1, 2]";
    let src_bracket = u32::try_from(source.rfind(']').unwrap()).unwrap();
    let tokens = sourcemap_tokens(source, SourceType::mjs());
    assert!(has_mapping(&tokens, pos(0, src_bracket), pos(0, src_bracket)));
}

#[test]
fn object_close_brace_lands_at_close_brace() {
    let source = "const o = { a: 1 }";
    let src_brace = u32::try_from(source.rfind('}').unwrap()).unwrap();
    let tokens = sourcemap_tokens(source, SourceType::mjs());
    assert!(has_mapping(&tokens, pos(0, src_brace), pos(0, src_brace)));
}

// When a callee/object ends in `)` or `]` it has no trailing identifier for V8
// to anchor a stack frame on, so the chain punctuation (`(`/`.`) right after it
// must be mapped — otherwise the column resolves one too far left (off-by-one
// stack traces reported by vitest via vite-ecosystem-ci).

// Curried call: V8 reports the outer call at the `(` after the inner `)`.
#[test]
fn nested_call_outer_open_paren_resolves_to_source() {
    let tokens = sourcemap_tokens("factory()()", SourceType::mjs());
    assert!(has_mapping(&tokens, pos(0, 9), pos(0, 9)), "outer `(` of `factory()()`");
}

// Member/getter access on a call result: reported at the `.` after the `)`.
#[test]
fn member_access_after_call_resolves_to_source() {
    let tokens = sourcemap_tokens("expect(x).resolves", SourceType::mjs());
    assert!(has_mapping(&tokens, pos(0, 9), pos(0, 9)), "`.` after `expect(x)`");
}

// Same gap for a computed-member result: reported at the `(` after the `]`.
#[test]
fn call_after_computed_member_resolves_to_source() {
    let tokens = sourcemap_tokens("arr[i]()", SourceType::mjs());
    assert!(has_mapping(&tokens, pos(0, 6), pos(0, 6)), "`(` after `arr[i]`");
}

// A tagged template whose tag is a call result (`` f()`x` ``) is the same shape
// — the tag is a postfix operand, so the backtick after the `)` is mapped too.
#[test]
fn tagged_template_after_call_resolves_to_source() {
    let tokens = sourcemap_tokens("f()`x`", SourceType::mjs());
    assert!(has_mapping(&tokens, pos(0, 3), pos(0, 3)), "backtick after `f()`");
}

// Codegen prints `(c).pos;` in a block as `c.pos;`. The statement starts at the `(`, but the
// printed `c` must map to the source `c`. Source map consumers use the first mapping at a
// generated position, so there must be only one mapping at the start of `c.pos;`.
#[test]
fn removed_paren_maps_to_inner_token() {
    let tokens = sourcemap_tokens("function g(c) { (c).pos; }", SourceType::mjs());
    let at_start: Vec<_> =
        tokens.iter().filter(|token| token.dst.line == 1 && token.dst.col == 1).collect();
    assert_eq!(at_start.len(), 1, "only one mapping at the start of `c.pos;`");
    assert_eq!((at_start[0].src.line, at_start[0].src.col), (0, 17), "`c` maps to the source `c`");
}

#[test]
#[cfg(all(not(target_endian = "big"), target_pointer_width = "64"))] // we run big endian tests on docker that does not have node installed; skip 32-bit as well
fn stacktrace_is_correct() {
    let cases = &[
        "\
const fn = () => {
    Error.stackTraceLimit = 2;
    throw new Error()
};
fn()",
        "\
const obj = {
    fn() {
        Error.stackTraceLimit = 2;
        throw new Error()
    }
}
obj.fn()",
        "\
const obj = {
    obj2: {
        fn() {
            Error.stackTraceLimit = 2;
            throw new Error()
        }
    }
}
obj.obj2.fn()",
        "\
const obj = {
    fn() {
        return function fn2() {
            Error.stackTraceLimit = 2;
            throw new Error()
        }
    }
}
obj.fn()()",
        "\
const obj = {
    fn() {
        return () => {
            Error.stackTraceLimit = 2;
            throw new Error()
        }
    }
}
obj.fn([1])()",
        "\
const factory = () => {
    return () => {
        Error.stackTraceLimit = 2;
        throw new Error()
    }
}
factory()()",
        "\
var a
const obj = {
    fn() {
        return () => {
            Error.stackTraceLimit = 2;
            throw new Error()
        }
    }
}
obj.fn({a})()",
        "\
const fn = (name, cb) => {
    cb()
}
fn('name', () => {
    Error.stackTraceLimit = 2;
    throw new Error()
})",
        // Getter accessed on a call result (`expect(x).resolves` shape): V8
        // reports the access at the `.` right after the call's `)`.
        "\
const make = () => ({
    get prop() {
        Error.stackTraceLimit = 2;
        throw new Error()
    }
})
make().prop",
    ];

    // The identifier is first mapped by its enclosing AssignmentExpression. The map must retain
    // the later identifier mapping's original name so Node can restore the inferred function name.
    // `export {}` makes this a module, allowing the enclosing function to be mangled as well.
    let mangled_case = r"
export {};
function longFunctionName(longName) {
    (longName = () => {
        Error.stackTraceLimit = 2;
        throw new Error();
    })();
}
longFunctionName(0);
";
    let (mangled_output, mangled_sourcemap_url, mangled_names) = codegen_mangled(mangled_case);
    assert_eq!(mangled_names, ["longFunctionName", "longName"]);

    let node_version = std::process::Command::new("node").arg("--version").output().map_or_else(
        |_| "unknown".to_string(),
        |output| String::from_utf8_lossy(&output.stdout).trim().to_string(),
    );

    insta::with_settings!({ prepend_module_to_snapshot => false, snapshot_suffix => "", omit_expression => true }, {
        insta::assert_snapshot!(
            "stacktrace_is_correct",
            format!(
                "Node.js version: {}\n\n{}",
                node_version,
                cases.iter().map(|s| {
                    let (output, sourcemap_url) = codegen(s);
                    format!("## Input\n{}\n\n## Output\n{}\n\n## Stderr\n{}", s, output, execute_with_node(&output, &sourcemap_url))
                }).chain(std::iter::once(format!(
                    "## Mangled identifier source-map names\n{:?}\n\n## Input\n{}\n\n## Output\n{}\n\n## Stderr\n{}",
                    mangled_names,
                    mangled_case.trim(),
                    mangled_output,
                    execute_with_node(&mangled_output, &mangled_sourcemap_url),
                ))).collect::<Vec<_>>().join("\n------------------------------------------------------\n")
            )
        );
    });
}

#[cfg(all(not(target_endian = "big"), target_pointer_width = "64"))]
fn codegen(code: &str) -> (String, String) {
    let allocator = Allocator::default();
    let ret = Source::from_str(code, SourceType::mjs(), &allocator).parse();
    assert!(ret.diagnostics.is_empty());
    let ret = Codegen::new()
        .with_options(CodegenOptions {
            source_map_path: Some(PathBuf::from("input.js")),
            ..Default::default()
        })
        .build(&ret.program);
    (ret.code, ret.map.unwrap().to_data_url())
}

/// Print `source_text` with every private member of the first class renamed as `mappings` says,
/// and return the names its source map records.
fn mangled_private_names(source_text: &str, mappings: &[(&str, &str)]) -> Vec<String> {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, SourceType::mjs(), &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "parse errors: {:?}", ret.diagnostics);

    let mut class_mappings = IndexVec::new();
    class_mappings.push(
        mappings
            .iter()
            .map(|(from, to)| ((*from).to_string(), CompactStr::from(*to)))
            .collect::<FxHashMap<_, _>>(),
    );

    Codegen::new()
        .with_options(default_options())
        .with_private_member_mappings(Some(class_mappings))
        .build(&ret.program)
        .map
        .expect("sourcemap should be generated")
        .get_names()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn private_identifier_is_named_only_when_mangled() {
    let source_text = "class C { #ab; m() { return this.#ab; } }";

    // Printed as spelled, so nothing to name
    assert_eq!(mangled_private_names(source_text, &[]), Vec::<String>::new());

    // The token is `#ab`, so that is the name recorded - not `ab`, which would describe a region
    // of the output which includes the `#`
    assert_eq!(mangled_private_names(source_text, &[("ab", "a")]), vec!["#ab".to_string()]);
}

#[cfg(all(not(target_endian = "big"), target_pointer_width = "64"))]
fn codegen_mangled(code: &str) -> (String, String, Vec<String>) {
    use oxc_mangler::{MangleOptions, Mangler};

    let allocator = Allocator::default();
    let ret = Source::from_str(code, SourceType::mjs(), &allocator).parse();
    assert!(ret.diagnostics.is_empty());
    let program = ret.program;
    let mangler = Mangler::new()
        .with_options(MangleOptions { top_level: Some(true), ..MangleOptions::default() })
        .build(&program);
    let ret = Codegen::new()
        .with_options(CodegenOptions {
            source_map_path: Some(PathBuf::from("input.js")),
            ..Default::default()
        })
        .with_scoping(Some(mangler.scoping))
        .with_private_member_mappings(Some(mangler.class_private_mappings))
        .build(&program);
    let map = ret.map.unwrap();
    let names = map.get_names().map(str::to_owned).collect();
    (ret.code, map.to_data_url(), names)
}

#[cfg(all(not(target_endian = "big"), target_pointer_width = "64"))]
fn execute_with_node(code: &str, sourcemap_url: &str) -> String {
    use cow_utils::CowUtils;

    let cwd = std::env::current_dir().unwrap().join("input.js");
    let cwd = cwd.to_str().unwrap();

    let code = format!("{code}\n//# sourceMappingURL={sourcemap_url}\n");

    let output = std::process::Command::new("node")
        .arg("--enable-source-maps")
        .args(["--input-type", "module"])
        .args(["--eval", &code])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stderr)
        .cow_replace(cwd, "/project/input.js")
        .lines()
        .filter(|line| !line.starts_with("Node.js v"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn minified_template_dollar_escapes() {
    let source = r"`\$${first}\$${second}\$`;after();";
    let allocator = Allocator::default();
    let ret = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(ret.diagnostics.is_empty());
    let result = Codegen::new()
        .with_options(CodegenOptions { minify: true, ..default_options() })
        .build(&ret.program);
    assert_eq!(result.code, r"`$${first}$${second}$`;after();");
    let map = result.map.unwrap();
    for name in ["first", "second", "after"] {
        assert!(
            map.get_tokens().any(|token| {
                token.get_src_line() == 0
                    && token.get_dst_line() == 0
                    && token.get_src_col() == u32::try_from(source.find(name).unwrap()).unwrap()
                    && token.get_dst_col()
                        == u32::try_from(result.code.find(name).unwrap()).unwrap()
            }),
            "missing mapping for {name}"
        );
    }
}

#[test]
fn renamed_label_records_original_name() {
    use oxc_semantic::{LabelId, SemanticBuilder};

    let allocator = Allocator::default();
    let ret = Source::from_str("outer: { break outer; }", SourceType::mjs(), &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "parse errors: {:?}", ret.diagnostics);
    let program = ret.program;
    let mut scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    scoping.set_label_name(LabelId::from_usize(0), "e".into());

    let ret = Codegen::new()
        .with_options(CodegenOptions { minify: true, ..default_options() })
        .with_scoping(Some(scoping))
        .build(&program);
    assert_eq!(ret.code, "e:{break e}");
    let map = ret.map.expect("sourcemap should be generated");
    let names = map
        .get_tokens()
        .filter_map(|token| {
            let name = map.get_name(token.get_name_id()?)?;
            Some((token.get_dst_col(), token.get_src_col(), name))
        })
        .collect::<Vec<_>>();
    assert_eq!(names, [(0, 0, "outer"), (9, 15, "outer")]);
}

/// Resolve the last column of every generated line, like a source map consumer: the last
/// mapping at or before that column on the same line. `None` means the position has no
/// original position, either because no mapping reaches it or because it is deliberately unmapped.
fn resolve_line_ends(code: &str, map: &oxc_sourcemap::SourceMap) -> Vec<Option<(u32, u32)>> {
    let table = map.generate_lookup_table();
    code.lines()
        .enumerate()
        .map(|(line, text)| {
            let line = u32::try_from(line).unwrap();
            let column = u32::try_from(text.len().saturating_sub(1)).unwrap();
            map.lookup_token(&table, line, column)
                .filter(|token| token.get_source_id().is_some())
                .map(|token| (token.get_src_line(), token.get_src_col()))
        })
        .collect()
}

/// Print `source_text`, and resolve the end of every generated line with [`resolve_line_ends`].
fn print_and_resolve_line_ends(
    source_text: &str,
    minify: bool,
) -> (String, Vec<Option<(u32, u32)>>) {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, SourceType::mjs(), &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "parse errors: {:?}", ret.diagnostics);
    let ret = Codegen::new()
        .with_options(CodegenOptions { minify, ..default_options() })
        .build(&ret.program);
    let lines = resolve_line_ends(&ret.code, &ret.map.unwrap());
    (ret.code, lines)
}

// Generated lines which no mapping reaches are covered by a mapping at column 0, which repeats
// the previous mapping, as esbuild does. Without it, coverage tools such as Istanbul drop the
// statements which end on such a line. https://github.com/oxc-project/oxc/issues/31191
#[test]
fn template_literal_lines_are_covered() {
    let source = "import gql from \"g\";\nexport const fragment = gql`\n  fragment Example on Thing {\n    id\n  }\n`;\nfoo();\n";
    let (code, lines) = print_and_resolve_line_ends(source, false);
    assert_eq!(code, source);
    // The continuation lines of the template, up to the closing backtick, map to the template.
    let template = Some((1, 27));
    assert_eq!(
        lines,
        [Some((0, 16)), template, template, template, template, template, Some((6, 4))]
    );

    // Minified output too.
    let (code, lines) = print_and_resolve_line_ends("let t = `a\nb\nc`;\nfoo(t);", true);
    assert_eq!(code, "let t=`a\nb\nc`;foo(t);");
    let template = Some((0, 8));
    assert_eq!(lines, [template, template, Some((3, 5))]);
}

#[test]
fn comment_lines_are_covered() {
    let source = "/* leading\n   comment */\nfunction f() {\n  /* multi\n     line */\n  return `a\nb`;\n}\n";
    let (code, lines) = print_and_resolve_line_ends(source, false);
    assert_eq!(
        code,
        "/* leading\n   comment */\nfunction f() {\n\t/* multi\n     line */\n\treturn `a\nb`;\n}\n"
    );
    let body = Some((2, 13));
    let template = Some((5, 9));
    assert_eq!(
        lines,
        [
            // Nothing is mapped before the first mapping.
            None,
            None,
            body,
            // The comment lines repeat the mapping of the `{` before them.
            body,
            body,
            template,
            template,
            Some((7, 0)),
        ]
    );
}

// Output which the printer deliberately leaves unmapped is not covered: a line left after an
// unmapped segment stays unmapped.
#[test]
fn unmapped_output_lines_are_not_covered() {
    let source = "wrap(() => { a(); });\nafter();";
    let allocator = Allocator::default();
    let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty());
    let mut program = parsed.program;
    let Statement::ExpressionStatement(statement) = &mut program.body[0] else {
        unreachable!();
    };
    let Expression::CallExpression(call) = &mut statement.expression else {
        unreachable!();
    };
    call.span = Span::default();
    let Some(Expression::ArrowFunctionExpression(arrow)) = call.arguments[0].as_expression_mut()
    else {
        unreachable!();
    };
    arrow.span = Span::default();
    let ArrowFunctionBody::FunctionBody(body) = &mut arrow.body else {
        unreachable!();
    };
    body.span = Span::default();
    let output = Codegen::new().with_options(default_options()).build(&program);
    assert_eq!(output.code, "wrap(() => {\n\ta();\n});\nafter();\n");
    let map = output.map.unwrap();
    assert_eq!(
        resolve_line_ends(&output.code, &map),
        [Some((0, 0)), Some((0, 15)), None, Some((1, 6))]
    );
}
