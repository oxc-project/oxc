use std::fmt::Write;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oxc_ast::{
    AstKind, Comment,
    ast::{ExportDefaultDeclarationKind, TSType},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::NodeId;
use oxc_span::{GetSpan, Span};
use oxc_syntax::{identifier::is_white_space, line_terminator::is_line_terminator};

use crate::{
    AstNode,
    context::{ContextHost, LintContext},
    fixer::RuleFixer,
    rule::{DefaultRuleConfig, Rule},
};

fn consistent_type_definitions_diagnostic(
    config: ConsistentTypeDefinitionsConfig,
    span: Span,
) -> OxcDiagnostic {
    let message = match config {
        ConsistentTypeDefinitionsConfig::Interface => "Use `interface` instead of `type`.",
        ConsistentTypeDefinitionsConfig::Type => "Use `type` instead of `interface`.",
    };

    OxcDiagnostic::warn(message).with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct ConsistentTypeDefinitions(ConsistentTypeDefinitionsConfig);

#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, JsonSchema, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
enum ConsistentTypeDefinitionsConfig {
    /// Prefer `interface` over `type` for object type definitions:
    ///
    /// ```typescript
    /// interface T {
    ///   x: number;
    /// }
    /// ```
    #[default]
    Interface,
    /// Prefer `type` over `interface` for object type definitions:
    ///
    /// ```typescript
    /// type T = { x: number };
    /// ```
    Type,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforce type definitions to consistently use either `interface` or `type`.
    ///
    /// ### Why is this bad?
    ///
    /// TypeScript provides two common ways to define an object type: `interface` and `type`.
    /// The two are generally very similar, and can often be used interchangeably.
    /// Using the same type declaration style consistently helps with code readability.
    ///
    /// ### Examples
    ///
    /// By default this rule enforces the use of `interface` for defining object types.
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```typescript
    /// type T = { x: number };
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```typescript
    /// type T = string;
    /// type Foo = string | {};
    ///
    /// interface T {
    ///   x: number;
    /// }
    /// ```
    ConsistentTypeDefinitions,
    typescript,
    style,
    conditional_fix_dangerous,
    config = ConsistentTypeDefinitionsConfig,
    version = "0.2.17",
    short_description =
        "Enforce type definitions to consistently use either `interface` or `type`.",
);

impl Rule for ConsistentTypeDefinitions {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::TSTypeAliasDeclaration(decl) => {
                let type_annotation = decl.type_annotation.without_parenthesized();
                match type_annotation {
                    TSType::TSTypeLiteral(_)
                        if self.0 == ConsistentTypeDefinitionsConfig::Interface =>
                    {
                        let start = if decl.declare {
                            let base_start = decl.span.start + 7;

                            ctx.find_next_token_within(base_start, decl.span.end, "type").expect(
                                "declared type aliases must contain the `type` keyword token",
                            ) + base_start
                        } else {
                            decl.span.start
                        };

                        let header_end = decl
                            .type_parameters
                            .as_ref()
                            .map_or(decl.id.span.end, |params| params.span.end);
                        let body_span = type_annotation.span();

                        ctx.diagnostic_with_fix(
                            consistent_type_definitions_diagnostic(
                                ConsistentTypeDefinitionsConfig::Interface,
                                Span::sized(start, 4),
                            ),
                            |fixer| {
                                let Some(equals_offset) =
                                    ctx.find_next_token_within(header_end, body_span.start, "=")
                                else {
                                    return fixer.noop();
                                };
                                let equals_start = header_end + equals_offset;
                                #[expect(clippy::cast_possible_truncation)]
                                let before_equals_end = header_end
                                    + ctx
                                        .source_range(Span::new(header_end, equals_start))
                                        .trim_end_matches(|c| {
                                            is_white_space(c) || is_line_terminator(c)
                                        })
                                        .len() as u32;
                                let follows_line_comment = ctx
                                    .semantic()
                                    .get_comment_at(before_equals_end - 1)
                                    .is_some_and(Comment::is_line);

                                let fixer = fixer.for_multifix();
                                let mut fix = fixer.new_fix_with_capacity(3);
                                fix.push(fixer.replace(Span::sized(start, 4), "interface"));
                                if follows_line_comment {
                                    fix.push(
                                        fixer
                                            .delete_range(Span::new(equals_start, body_span.start)),
                                    );
                                } else {
                                    fix.push(fixer.replace(
                                        Span::new(before_equals_end, body_span.start),
                                        " ",
                                    ));
                                }
                                fix.push(
                                    fixer.delete_range(Span::new(body_span.end, decl.span.end)),
                                );
                                fix.with_message("Convert this type alias to an interface.")
                            },
                        );
                    }
                    _ => {}
                }
            }

            AstKind::ExportDefaultDeclaration(exp) => match &exp.declaration {
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(decl)
                    if self.0 == ConsistentTypeDefinitionsConfig::Type =>
                {
                    let name_span_start = &decl.id.span.start;
                    let mut name_span_end = &decl.id.span.end;

                    if let Some(params) = &decl.type_parameters {
                        name_span_end = &params.span.end;
                    }

                    let name =
                        &ctx.source_text()[*name_span_start as usize..*name_span_end as usize];

                    let body_span = &decl.body.span;
                    let body = &ctx.source_text()[body_span.start as usize..body_span.end as usize];

                    let mut extends = String::new();
                    for exp in &decl.extends {
                        write!(extends, " & {}", exp.span.source_text(ctx.source_text())).unwrap();
                    }

                    let diagnostic = consistent_type_definitions_diagnostic(
                        ConsistentTypeDefinitionsConfig::Type,
                        Span::sized(decl.span.start, 9),
                    );

                    let semicolon = if needs_semicolon_after(exp.span.end, ctx) { ";" } else { "" };
                    let fix = |fixer: RuleFixer<'_, 'a>| {
                        fixer.replace(
                            exp.span,
                            format!(
                                "type {name} = {body}{extends}\nexport default {}{semicolon}",
                                decl.id.name
                            ),
                        )
                    };
                    if is_within_declare_global_block(ctx, node.id()) {
                        ctx.diagnostic_with_dangerous_fix(diagnostic, fix);
                    } else {
                        ctx.diagnostic_with_fix(diagnostic, fix);
                    }
                }
                _ => {}
            },

            AstKind::TSInterfaceDeclaration(decl)
                if self.0 == ConsistentTypeDefinitionsConfig::Type =>
            {
                let start = if decl.declare {
                    let base_start = decl.span.start + 7;

                    ctx.find_next_token_within(base_start, decl.span.end, "interface")
                        .expect("declared interfaces must contain the `interface` keyword token")
                        + base_start
                } else {
                    decl.span.start
                };

                let name_span_start = &decl.id.span.start;
                let mut name_span_end = &decl.id.span.end;

                if let Some(params) = &decl.type_parameters {
                    name_span_end = &params.span.end;
                }

                let name = &ctx.source_text()[*name_span_start as usize..*name_span_end as usize];

                let body_span = &decl.body.span;
                let body = &ctx.source_text()[body_span.start as usize..body_span.end as usize];

                let mut extends = String::new();
                for exp in &decl.extends {
                    write!(extends, " & {}", exp.span.source_text(ctx.source_text())).unwrap();
                }

                let diagnostic = consistent_type_definitions_diagnostic(
                    ConsistentTypeDefinitionsConfig::Type,
                    Span::sized(start, 9),
                );

                let semicolon = if needs_semicolon_after(decl.span.end, ctx) { ";" } else { "" };
                let fix = |fixer: RuleFixer<'_, 'a>| {
                    fixer.replace(
                        Span::new(start, decl.span.end),
                        format!("type {name} = {body}{extends}{semicolon}"),
                    )
                };
                if is_within_declare_global_block(ctx, node.id()) {
                    ctx.diagnostic_with_dangerous_fix(diagnostic, fix);
                } else {
                    ctx.diagnostic_with_fix(diagnostic, fix);
                }
            }
            _ => {}
        }
    }

    fn should_run(&self, ctx: &ContextHost) -> bool {
        ctx.source_type().is_typescript()
    }
}

fn is_within_declare_global_block(ctx: &LintContext, node_id: NodeId) -> bool {
    ctx.nodes()
        .ancestors(node_id)
        .any(|node| matches!(node.kind(), AstKind::TSGlobalDeclaration(_)))
}

/// Whether the code after `end` is on the same line, so a type alias that ends at `end`
/// needs a `;`: `interface A {} foo()` becomes `type A = {}; foo()`.
fn needs_semicolon_after(end: u32, ctx: &LintContext) -> bool {
    let mut pos = end;
    loop {
        let rest = &ctx.source_text()[pos as usize..];
        let Some((offset, c)) = rest.char_indices().find(|&(_, c)| !is_white_space(c)) else {
            return false;
        };
        #[expect(clippy::cast_possible_truncation)]
        let start = pos + offset as u32;
        match ctx.semantic().get_comment_at(start) {
            Some(comment)
                if comment.is_block()
                    && !ctx.source_range(comment.span).contains(is_line_terminator) =>
            {
                pos = comment.span.end;
            }
            Some(_) => return false,
            None => return !is_line_terminator(c) && !matches!(c, ';' | '}'),
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("var foo = {};", Some(serde_json::json!(["interface"]))),
        ("interface A {}", Some(serde_json::json!(["interface"]))),
        (
            "
            interface A extends B {
              x: number;
            }
                  ",
            Some(serde_json::json!(["interface"])),
        ),
        ("type U = string;", Some(serde_json::json!(["interface"]))),
        ("type V = { x: number } | { y: string };", Some(serde_json::json!(["interface"]))),
        ("interface T { x: \"interface\" | \"type\"; }", Some(serde_json::json!(["interface"]))),
        (
            "
            type Record<T, U> = {
              [K in T]: U;
            };
                  ",
            Some(serde_json::json!(["interface"])),
        ),
        ("type T = { x: number };", Some(serde_json::json!(["type"]))),
        ("type A = { x: number } & B & C;", Some(serde_json::json!(["type"]))),
        ("type A = { x: number } & B<T1> & C<T2>;", Some(serde_json::json!(["type"]))),
        (
            "
            export type W<T> = {
              x: T;
            };
                  ",
            Some(serde_json::json!(["type"])),
        ),
    ];

    let fail = vec![
        ("type T = { x: number; };", Some(serde_json::json!(["interface"]))),
        ("type T={ x: number; };", Some(serde_json::json!(["interface"]))),
        ("type T=                         { x: number; };", Some(serde_json::json!(["interface"]))),
        (
            "
            export type W<T> = {
              x: T;
            };
                  ",
            Some(serde_json::json!(["interface"])),
        ),
        ("interface T { x: number; }", Some(serde_json::json!(["type"]))),
        ("interface T{ x: number; }", Some(serde_json::json!(["type"]))),
        ("interface T                          { x: number; }", Some(serde_json::json!(["type"]))),
        ("type T = { x: \"interface\" | \"type\"; };", Some(serde_json::json!(["interface"]))),
        ("interface A extends B, C { x: number; };", Some(serde_json::json!(["type"]))),
        ("interface A extends B<T1>, C<T2> { x: number; };", Some(serde_json::json!(["type"]))),
        (
            "
            export interface W<T> {
              x: T;
            }
                  ",
            Some(serde_json::json!(["type"])),
        ),
        (
            "
            namespace JSX {
              interface Array<T> {
                foo(x: (x: number) => T): T[];
              }
            }
                  ",
            Some(serde_json::json!(["type"])),
        ),
        (
            "
            global {
              interface Array<T> {
                foo(x: (x: number) => T): T[];
              }
            }
                  ",
            Some(serde_json::json!(["type"])),
        ),
        (
            "
            declare global {
              interface Array<T> {
                foo(x: (x: number) => T): T[];
              }
            }
                  ",
            Some(serde_json::json!(["type"])),
        ),
        (
            "
            declare global {
              namespace Foo {
                interface Bar {}
              }
            }
                  ",
            Some(serde_json::json!(["type"])),
        ),
        (
            "
            export default interface Test {
              bar(): string;
              foo(): number;
            }
                  ",
            Some(serde_json::json!(["type"])),
        ),
        (
            "
            export declare type Test = {
              foo: string;
              bar: string;
            };
                  ",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "
            export declare interface Test {
              foo: string;
              bar: string;
            }
                  ",
            Some(serde_json::json!(["type"])),
        ),
        // Issue: <https://github.com/oxc-project/oxc/issues/7552>
        ("declare\u{00A0}type S={}", Some(serde_json::json!(["interface"]))),
        ("declare\u{00A0}interface S {}", Some(serde_json::json!(["type"]))),
        ("export declare\u{00A0}type S={}", Some(serde_json::json!(["interface"]))),
        ("export declare\u{00A0}interface S {}", Some(serde_json::json!(["type"]))),
        ("declare /* interface */ interface T { x: number; };", Some(serde_json::json!(["type"]))),
        ("declare /* type */ type T =  { x: number; };", Some(serde_json::json!(["interface"]))),
        ("type foo = ({});", Some(serde_json::json!(["interface"]))),
        ("type foo = (({}));", Some(serde_json::json!(["interface"]))),
        ("type foo = ({ x: number });", Some(serde_json::json!(["interface"]))),
    ];

    let fix = vec![
        (
            "type T = { x: number; };",
            "interface T { x: number; }",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "type T={ x: number; };",
            "interface T { x: number; }",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "type T=                         { x: number; };",
            "interface T { x: number; }",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "export type W<T> = {
            x: T;
          };",
            "export interface W<T> {
            x: T;
          }",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "type T = { x: \"interface\" | \"type\"; };",
            "interface T { x: \"interface\" | \"type\"; }",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "interface T { x: number; }",
            "type T = { x: number; }",
            Some(serde_json::json!(["type"])),
        ),
        ("interface T{ x: number; }", "type T = { x: number; }", Some(serde_json::json!(["type"]))),
        (
            "interface A extends B, C { x: number; };",
            "type A = { x: number; } & B & C;",
            Some(serde_json::json!(["type"])),
        ),
        (
            "interface A extends B<T1>, C<T2> { x: number; };",
            "type A = { x: number; } & B<T1> & C<T2>;",
            Some(serde_json::json!(["type"])),
        ),
        (
            "export interface W<T> {
                x: T;
              }",
            "export type W<T> = {
                x: T;
              }",
            Some(serde_json::json!(["type"])),
        ),
        (
            "namespace JSX {
                interface Array<T> {
                  foo(x: (x: number) => T): T[];
                }
              }",
            "namespace JSX {
                type Array<T> = {
                  foo(x: (x: number) => T): T[];
                }
              }",
            Some(serde_json::json!(["type"])),
        ),
        (
            "global {
                interface Array<T> {
                  foo(x: (x: number) => T): T[];
                }
              }",
            "global {
                type Array<T> = {
                  foo(x: (x: number) => T): T[];
                }
              }",
            Some(serde_json::json!(["type"])),
        ),
        (
            "
export default interface Test {
    baz(): string;
    foo(): number;
}
            ",
            "
type Test = {
    baz(): string;
    foo(): number;
}
export default Test
            ",
            Some(serde_json::json!(["type"])),
        ),
        (
            "
export default interface Custom extends T {
    baz(): string;
    foo(): number;
}
            ",
            "
type Custom = {
    baz(): string;
    foo(): number;
} & T
export default Custom
            ",
            Some(serde_json::json!(["type"])),
        ),
        (
            "
export declare type Test = {
    foo: string;
    bar: string;
};
            ",
            "
export declare interface Test {
    foo: string;
    bar: string;
}
            ",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "
export declare interface Test {
    foo: string;
    bar: string;
}
            ",
            "
export declare type Test = {
    foo: string;
    bar: string;
}
            ",
            Some(serde_json::json!(["type"])),
        ),
        // Issue: <https://github.com/oxc-project/oxc/issues/7552>
        (
            "declare\u{00A0}type S={}",
            "declare\u{00A0}interface S {}",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "declare\u{00A0}interface S {}",
            "declare\u{00A0}type S = {}",
            Some(serde_json::json!(["type"])),
        ),
        (
            "export declare\u{00A0}type S={}",
            "export declare\u{00A0}interface S {}",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "export declare\u{00A0}interface S {}",
            "export declare\u{00A0}type S = {}",
            Some(serde_json::json!(["type"])),
        ),
        ("type foo = ({});", "interface foo {}", Some(serde_json::json!(["interface"]))),
        (
            "type /* public API */ Box /* shape */ = { x: number };",
            "interface /* public API */ Box /* shape */ { x: number }",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "type Box<T> /* c */ = { x: T };",
            "interface Box<T> /* c */ { x: T }",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "type Box // shape\n= { x: number };",
            "interface Box // shape\n{ x: number }",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "declare type /* c */ A = { x: number };",
            "declare interface /* c */ A { x: number }",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "export default interface Box<T> { value: T }",
            "type Box<T> = { value: T }\nexport default Box",
            Some(serde_json::json!(["type"])),
        ),
        ("type foo = (({}));", "interface foo {}", Some(serde_json::json!(["interface"]))),
        (
            "type foo = ({ x: number });",
            "interface foo { x: number }",
            Some(serde_json::json!(["interface"])),
        ),
        (
            "interface A { x: number } export const y = 1",
            "type A = { x: number }; export const y = 1",
            Some(serde_json::json!(["type"])),
        ),
        (
            "interface A extends B { x: number } let y = 1",
            "type A = { x: number } & B; let y = 1",
            Some(serde_json::json!(["type"])),
        ),
        (
            "export interface A {} /* c */ export const y = 1",
            "export type A = {}; /* c */ export const y = 1",
            Some(serde_json::json!(["type"])),
        ),
        (
            "export default interface A { x: number } foo()",
            "type A = { x: number }\nexport default A; foo()",
            Some(serde_json::json!(["type"])),
        ),
        ("interface A {}\nfoo()", "type A = {}\nfoo()", Some(serde_json::json!(["type"]))),
        (
            "interface A {} // c\nfoo()",
            "type A = {} // c\nfoo()",
            Some(serde_json::json!(["type"])),
        ),
        (
            "interface A {} /* a\n */ foo()",
            "type A = {} /* a\n */ foo()",
            Some(serde_json::json!(["type"])),
        ),
        ("interface A {}; foo()", "type A = {}; foo()", Some(serde_json::json!(["type"]))),
        (
            "namespace N { interface A {} }",
            "namespace N { type A = {} }",
            Some(serde_json::json!(["type"])),
        ),
    ];

    let fix_dangerous = vec![
        (
            "declare global {
                interface ProcessEnv {
                    LOG_LEVEL: 'debug' | 'info';
                }
            }",
            "declare global {
                type ProcessEnv = {
                    LOG_LEVEL: 'debug' | 'info';
                }
            }",
            Some(serde_json::json!(["type"])),
            crate::fixer::FixKind::DangerousFix,
        ),
        (
            "declare global {
                namespace NodeJS {
                    interface ProcessEnv {
                        LOG_LEVEL: 'debug' | 'info';
                    }
                }
            }",
            "declare global {
                namespace NodeJS {
                    type ProcessEnv = {
                        LOG_LEVEL: 'debug' | 'info';
                    }
                }
            }",
            Some(serde_json::json!(["type"])),
            crate::fixer::FixKind::DangerousFix,
        ),
    ];

    Tester::new(ConsistentTypeDefinitions::NAME, ConsistentTypeDefinitions::PLUGIN, pass, fail)
        .expect_fix(fix)
        .expect_fix(fix_dangerous)
        .test_and_snapshot();
}
