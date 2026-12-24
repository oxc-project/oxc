use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{ClassElement, FormalParameter},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    AstNode,
    ast_util::next_token,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

#[derive(Debug, Clone, Default, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoExtraneousClass {
    /// Allow classes that only have a constructor.
    allow_constructor_only: bool,
    /// Allow empty classes.
    allow_empty: bool,
    /// Allow classes with only static members.
    allow_static_only: bool,
    /// Allow classes with decorators.
    allow_with_decorator: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule reports when a class has no non-static members, such as for a
    /// class used exclusively as a static namespace.  This rule also reports
    /// classes that have only a constructor and no fields.  Those classes can
    /// generally be replaced with a standalone function.
    ///
    /// ### Why is this bad?
    ///
    /// Users who come from a OOP paradigm may wrap their utility functions in
    /// an extra class, instead of putting them at the top level of an
    /// ECMAScript module.  Doing so is generally unnecessary in JavaScript and
    /// TypeScript projects.
    ///
    /// * Wrapper classes add extra cognitive complexity to code without adding
    ///   any structural improvements
    ///   * Whatever would be put on them, such as utility functions, are already
    ///     organized by virtue of being in a module.
    ///   * As an alternative, you can `import * as ...` the module to get all of them
    ///     in a single object.
    /// * IDEs can't provide as good suggestions for static class or namespace
    ///   imported properties when you start typing property names
    /// * It's more difficult to statically analyze code for unused variables,
    ///   etc.  when they're all on the class (see: [Finding dead code (and dead
    ///   types) in TypeScript](https://effectivetypescript.com/2020/10/20/tsprune/)).
    ///
    /// This rule also reports classes that have only a constructor and no
    /// fields. Those classes can generally be replaced with a standalone
    /// function.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// class StaticConstants {
    /// 	static readonly version = 42;
    ///
    /// 	static isProduction() {
    /// 	  return process.env.NODE_ENV === 'production';
    /// 	}
    ///   }
    ///
    ///   class HelloWorldLogger {
    /// 	constructor() {
    /// 	  console.log('Hello, world!');
    /// 	}
    ///   }
    ///
    ///   abstract class Foo {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// const version = 42;
    /// const isProduction = () => process.env.NODE_ENV === 'production';
    /// ```
    NoExtraneousClass,
    typescript,
    suspicious,
    dangerous_suggestion,
    config = NoExtraneousClass,
    version = "0.7.0",
    short_description = "Disallow classes used as namespaces.",
);

fn empty_class_diagnostic(span: Span, has_decorators: bool) -> OxcDiagnostic {
    let help = if has_decorators {
        r#"Set "allowWithDecorator": true in your config to allow empty decorated classes"#
    } else {
        "Delete this class"
    };
    OxcDiagnostic::warn("Unexpected empty class.").with_label(span).with_help(help)
}

fn only_static_no_extraneous_class_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unexpected class with only static properties.")
        .with_label(span)
        .with_help("Try using standalone functions instead of static methods")
}

fn only_constructor_no_extraneous_class_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unexpected class with only a constructor.")
        .with_label(span)
        .with_help("Try replacing this class with a standalone function or deleting it entirely")
}

impl Rule for NoExtraneousClass {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::Class(class) = node.kind() else {
            return;
        };
        if class.heritage.is_some() || (self.allow_with_decorator && !class.decorators.is_empty()) {
            return;
        }
        let span = class.id.as_ref().map_or(class.span, |id| id.span);
        let body = &ctx.row_context().read(&class.body).body;
        match body.as_slice() {
            [] => {
                if !self.allow_empty {
                    let mut span = class.span;
                    if let Some(decorator) = class.decorators.last() {
                        span = Span::new(decorator.span.end, span.end);
                        // NOTE: the `class` keyword always follows the decorators.
                        if let Some(start) =
                            ctx.find_next_token_within(span.start, span.end, "class")
                        {
                            span = span.shrink_left(start);
                        }
                    }
                    let has_decorators = !class.decorators.is_empty();
                    ctx.diagnostic_with_dangerous_suggestion(
                        empty_class_diagnostic(span, has_decorators),
                        |fixer| {
                            if has_decorators || class.is_expression() {
                                return fixer.noop();
                            }
                            let span = match ctx.nodes().parent_kind(node.id()) {
                                AstKind::ExportDeclaration(decl) => decl.span,
                                AstKind::ExportDefaultDeclaration(decl) => decl.span,
                                _ => class.span,
                            };
                            if next_token(span.end, ctx).is_some_and(|(_, c)| {
                                matches!(c, '(' | '[' | '/' | '+' | '-' | '`' | '<')
                            }) {
                                fixer.replace(span, ";")
                            } else {
                                fixer.delete_range(span)
                            }
                        },
                    );
                }
            }
            [ClassElement::MethodDefinition(constructor)] if constructor.kind.is_constructor() => {
                let only_constructor =
                    !constructor.value.params.items.iter().any(FormalParameter::has_modifier);
                if only_constructor && !self.allow_constructor_only {
                    ctx.diagnostic(only_constructor_no_extraneous_class_diagnostic(span));
                }
            }
            _ => {
                let only_static = body.iter().all(|prop| prop.r#static() && !prop.is_abstract());
                if only_static && !self.allow_static_only {
                    ctx.diagnostic(only_static_no_extraneous_class_diagnostic(span));
                }
            }
        }
    }
}

#[test]
fn test() {
    use serde_json::json;

    use crate::tester::Tester;

    let pass = vec![
        (
            "
            class Foo {
              public prop = 1;
              constructor() {}
            }
            ",
            None,
        ),
        (
            "
            export class CClass extends BaseClass {
              public static helper(): void {}
              private static privateHelper(): boolean {
                return true;
              }
              constructor() {}
            }
            ",
            None,
        ),
        ("class Foo { constructor(public bar: string) {} }", None),
        ("class Foo {}", Some(json!([{ "allowEmpty": true }]))),
        ("class Foo { constructor() {} }", Some(json!([{ "allowConstructorOnly": true }]))),
        (
            "
            export class Bar {
              public static helper(): void {}
              private static privateHelper(): boolean {
                return true;
              }
            }
                  ",
            Some(json!([{ "allowStaticOnly": true }])),
        ),
        (
            "
            export default class {
              hello() {
                return 'I am foo!';
              }
            }
            ",
            None,
        ),
        ("@FooDecorator class Foo {} ", Some(json!([{ "allowWithDecorator": true }]))),
        (
            "
            @FooDecorator
            class Foo {
              constructor(foo: Foo) {
                foo.subscribe(a => {
                  console.log(a);
                });
              }
            }
            ",
            Some(json!([{ "allowWithDecorator": true }])),
        ),
        ("abstract class Foo { abstract property: string; }", None),
        ("abstract class Foo { abstract method(): string; }", None),
        (
            "
            class Foo {
              accessor prop: string;
            }
                ",
            None,
        ),
        (
            "
            class Foo {
              accessor prop = 'bar';
              static bar() {
                return false;
              }
            }
                ",
            None,
        ),
        (
            "
            abstract class Foo {
              accessor prop: string;
            }
                ",
            None,
        ),
        (
            "
            abstract class Foo {
              abstract accessor prop: string;
            }
                ",
            None,
        ),
    ];

    let fail = vec![
        // the `c` inside the comment is not the `class` keyword
        ("@dec /* c */ class Foo {}", None),
        ("class Foo {}", None),
        (
            "
            class Foo {
              public prop = 1;
              constructor() {
                class Bar {
                  static PROP = 2;
                }
              }
            }
            export class Bar {
              public static helper(): void {}
              private static privateHelper(): boolean {
                return true;
              }
            }
                  ",
            None,
        ),
        ("class Foo { constructor() {} }", None),
        (
            "
            export class AClass {
              public static helper(): void {}
              private static privateHelper(): boolean {
                return true;
              }
              constructor() {
                class nestedClass {}
              }
            }
                  ",
            None,
        ),
        ("export default class { static hello() {} }", None),
        (
            "
            @FooDecorator
            class Foo {}
            ",
            Some(json!([{ "allowWithDecorator": false }])),
        ),
        (
            "
            @FooDecorator({
              wowThisDecoratorIsQuiteLarge: true,
              itShouldNotBeIncludedIn: 'the diagnostic span',
            })
            class Foo {}
            ",
            Some(json!([{ "allowWithDecorator": false }])),
        ),
        (
            "
            @FooDecorator
            class Foo {
              constructor(foo: Foo) {
                foo.subscribe(a => {
                  console.log(a);
                });
              }
            }
            ",
            Some(json!([{ "allowWithDecorator": false }])),
        ),
        ("abstract class Foo {}", None),
        ("abstract class Foo { static property: string; }", None),
        ("abstract class Foo { constructor() {} }", None),
    ];

    let fix = vec![
        ("class Foo {}", "", None, FixKind::DangerousSuggestion),
        ("export class Foo {}", "", None, FixKind::DangerousSuggestion),
        ("export default class {}", "", None, FixKind::DangerousSuggestion),
        ("export default class Foo {}", "", None, FixKind::DangerousSuggestion),
        ("export class Foo {}", "export class Foo {}", None, FixKind::Suggestion),
        (
            "const n = 1\nclass Empty {}\n/abc/.test('abc');",
            "const n = 1\n;\n/abc/.test('abc');",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "foo()\nexport class Empty {}\n[1].map(bar);",
            "foo()\n;\n[1].map(bar);",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "@foo class Foo {}",
            "@foo class Foo {}",
            Some(json!([{ "allowWithDecorator": false }])),
            FixKind::DangerousSuggestion,
        ),
        (
            "const classes = { Foo: class Foo {} };",
            "const classes = { Foo: class Foo {} };",
            None,
            FixKind::DangerousSuggestion,
        ),
    ];

    Tester::new(NoExtraneousClass::NAME, NoExtraneousClass::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
