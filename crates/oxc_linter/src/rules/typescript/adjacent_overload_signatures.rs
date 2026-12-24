use oxc_ast::{
    AstKind, StaticPropertyName,
    ast::{
        ClassElement, Declaration, ExportDefaultDeclarationKind, FunctionType, ModuleDeclaration,
        PropertyKey, Statement, TSSignature, match_expression,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    context::{ContextHost, LintContext},
    rule::Rule,
};

fn adjacent_overload_signatures_diagnostic(
    fn_name: &str,
    first: Option<Span>,
    second: Span,
) -> OxcDiagnostic {
    let mut d = OxcDiagnostic::warn(format!("All {fn_name} signatures should be adjacent."))
        .with_help(format!("Move all {fn_name} overload signatures together, placing them consecutively before any other members."))
        .with_note("Function overload signatures represent multiple ways a function can be called. Keeping them adjacent makes it easier for developers to understand all available call signatures at a glance.");
    if let Some(span) = first {
        d = d.and_label(span);
    }
    d.and_label(second)
}

#[derive(Debug, Default, Clone)]
pub struct AdjacentOverloadSignatures;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Require that function overload signatures be consecutive.
    ///
    /// ### Why is this bad?
    ///
    /// Function overload signatures represent multiple ways
    /// a function can be called, potentially with different return types.
    /// It's typical for an interface or type alias describing a function to place all overload signatures next to each other.
    /// If Signatures placed elsewhere in the type are easier to be missed by future developers reading the code.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```typescript
    /// declare namespace Foo {
    ///   export function foo(s: string): void;
    ///   export function foo(n: number): void;
    ///   export function bar(): void;
    ///   export function foo(sn: string | number): void;
    /// }
    ///
    /// type Foo = {
    ///   foo(s: string): void;
    ///   foo(n: number): void;
    ///   bar(): void;
    ///   foo(sn: string | number): void;
    /// };
    ///
    /// interface Foo {
    ///   foo(s: string): void;
    ///   foo(n: number): void;
    ///   bar(): void;
    ///   foo(sn: string | number): void;
    /// }
    ///
    /// class Foo {
    ///   foo(s: string): void;
    ///   foo(n: number): void;
    ///   bar(): void {}
    ///   foo(sn: string | number): void {}
    /// }
    ///
    /// export function foo(s: string): void;
    /// export function foo(n: number): void;
    /// export function bar(): void;
    /// export function foo(sn: string | number): void;
    /// ```
    AdjacentOverloadSignatures,
    typescript,
    style,
    version = "0.0.7",
    short_description = "Require that function overload signatures be consecutive.",
);

#[derive(PartialEq, Debug)]
enum MethodKind {
    Private,
    Quoted,
    Normal,
    Expression,
}

fn get_kind_from_key(key: &PropertyKey) -> MethodKind {
    #[expect(clippy::match_same_arms)]
    match key {
        PropertyKey::StaticIdentifier(_) => MethodKind::Normal,
        PropertyKey::PrivateIdentifier(_) => MethodKind::Private,
        PropertyKey::StaticStringLiteral(_) | PropertyKey::StringLiteral(_) => MethodKind::Normal,
        PropertyKey::StaticNumericLiteral(_)
        | PropertyKey::StaticBigIntLiteral(_)
        | PropertyKey::NumericLiteral(_)
        | PropertyKey::BigIntLiteral(_)
        | PropertyKey::TemplateLiteral(_)
        | PropertyKey::RegExpLiteral(_)
        | PropertyKey::NullLiteral(_) => MethodKind::Quoted,
        match_expression!(PropertyKey) => MethodKind::Expression,
    }
}

#[derive(Debug)]
struct Method<'a> {
    name: StaticPropertyName<'a>,
    r#static: bool,
    call_signature: bool,
    kind: MethodKind,
    span: Span,
}

impl Method<'_> {
    fn is_same_method(&self, other: Option<&Self>) -> bool {
        other.is_some_and(|other| {
            self.name == other.name
                && self.r#static == other.r#static
                && self.call_signature == other.call_signature
                && self.kind == other.kind
        })
    }
}

trait GetMethod<'a> {
    fn get_method(&self) -> Option<Method<'a>>;
}

impl<'a> GetMethod<'a> for ClassElement<'a> {
    fn get_method(&self) -> Option<Method<'a>> {
        match self {
            ClassElement::MethodDefinition(def) => def.key.static_name().map(|name| Method {
                name,
                r#static: def.r#static,
                call_signature: false,
                kind: get_kind_from_key(&def.key),
                span: Span::new(def.span.start, def.key.span().end),
            }),
            _ => None,
        }
    }
}

impl<'a> GetMethod<'a> for TSSignature<'a> {
    fn get_method(&self) -> Option<Method<'a>> {
        match self {
            TSSignature::TSMethodSignature(sig) => sig.key.static_name().map(|name| Method {
                name,
                r#static: false,
                call_signature: false,
                kind: get_kind_from_key(&sig.key),
                span: sig.key.span(),
            }),
            TSSignature::TSCallSignatureDeclaration(sig) => Some(Method {
                name: StaticPropertyName::from("call"),
                r#static: false,
                call_signature: true,
                kind: MethodKind::Normal,
                span: sig.span,
            }),
            TSSignature::TSConstructSignatureDeclaration(decl) => Some(Method {
                name: StaticPropertyName::from("new"),
                r#static: false,
                call_signature: false,
                kind: MethodKind::Normal,
                span: Span::sized(decl.span.start, 3),
            }),
            _ => None,
        }
    }
}

impl<'a> GetMethod<'a> for ModuleDeclaration<'a> {
    fn get_method(&self) -> Option<Method<'a>> {
        match self {
            ModuleDeclaration::ExportDefaultDeclaration(default_decl) => {
                let decl_kind = &default_decl.declaration;

                match decl_kind {
                    ExportDefaultDeclarationKind::FunctionDeclaration(func_decl) => {
                        if matches!(
                            func_decl.r#type,
                            FunctionType::FunctionDeclaration | FunctionType::TSDeclareFunction
                        ) {
                            func_decl.id.as_ref().map(|id| Method {
                                name: StaticPropertyName::from(id.name),
                                r#static: false,
                                call_signature: false,
                                kind: MethodKind::Normal,
                                span: id.span,
                            })
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            }
            ModuleDeclaration::ExportDeclaration(export_decl) => {
                if let Declaration::FunctionDeclaration(func_decl) = &export_decl.declaration {
                    return func_decl.id.as_ref().map(|id| Method {
                        name: StaticPropertyName::from(id.name),
                        r#static: false,
                        call_signature: false,
                        kind: MethodKind::Normal,
                        span: id.span,
                    });
                }
                None
            }
            _ => None,
        }
    }
}

impl<'a> GetMethod<'a> for Declaration<'a> {
    fn get_method(&self) -> Option<Method<'a>> {
        match self {
            Declaration::FunctionDeclaration(func_decl) => {
                if matches!(
                    func_decl.r#type,
                    FunctionType::FunctionDeclaration | FunctionType::TSDeclareFunction
                ) {
                    func_decl.id.as_ref().map(|id| Method {
                        name: StaticPropertyName::from(id.name),
                        r#static: false,
                        call_signature: false,
                        kind: MethodKind::Normal,
                        span: id.span,
                    })
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

impl<'a> GetMethod<'a> for Statement<'a> {
    fn get_method(&self) -> Option<Method<'a>> {
        if let Some(decl) = self.as_module_declaration() {
            decl.get_method()
        } else if let Some(decl) = self.as_declaration() {
            decl.get_method()
        } else {
            None
        }
    }
}

fn check_and_report<'a, T: GetMethod<'a>>(members: &[T], ctx: &LintContext<'_>) {
    // A violation needs at least two members, so bail out before doing any work.
    if members.len() < 2 {
        return;
    }

    // Methods seen so far, in source order.
    let mut methods: Vec<(Method, bool)> = Vec::new();
    // Whether the preceding member produced a method; overloads must be adjacent.
    let mut prev_was_method = false;

    for member in members {
        let Some(method) = member.get_method() else {
            prev_was_method = false;
            continue;
        };

        let last_method = if prev_was_method { methods.last().map(|(m, _)| m) } else { None };
        prev_was_method = true;

        let last_same_method = if method.is_same_method(last_method) {
            None
        } else {
            methods
                .iter()
                .rev()
                .find(|(seen, is_seen)| *is_seen && method.is_same_method(Some(seen)))
                .map(|(seen, _)| seen.span)
        };

        if let Some(last_same_span) = last_same_method {
            // The name's Debug form escapes lone surrogates once and adds the surrounding quotes.
            // The static prefix goes inside them.
            let mut name = format!("{:?}", method.name);
            if method.r#static {
                name.insert_str(1, "static ");
            }

            ctx.diagnostic(adjacent_overload_signatures_diagnostic(
                &name,
                Some(last_same_span),
                method.span,
            ));
            methods.push((method, false));
        } else {
            methods.push((method, true));
        }
    }
}

impl Rule for AdjacentOverloadSignatures {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::Class(class) => {
                check_and_report(&ctx.row_context().read(&class.body).body, ctx);
            }
            AstKind::TSTypeLiteral(literal) => check_and_report(&literal.members, ctx),
            AstKind::Program(program) => check_and_report(&program.body, ctx),
            AstKind::TSModuleBlock(block) => check_and_report(&block.body, ctx),
            AstKind::TSInterfaceDeclaration(decl) => {
                check_and_report(&ctx.row_context().read(&decl.body).body, ctx);
            }
            AstKind::BlockStatement(stmt) => check_and_report(&stmt.body, ctx),
            AstKind::FunctionBody(body) => check_and_report(&body.statements, ctx),
            _ => {}
        }
    }

    fn should_run(&self, ctx: &ContextHost) -> bool {
        ctx.source_type().is_typescript()
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        r"function error(a: string);
      function error(b: number);
      function error(ab: string | number) {}
      export { error };",
        r"import { connect } from 'react-redux';
      export interface ErrorMessageModel {
        message: string;
      }
      function mapStateToProps() {}
      function mapDispatchToProps() {}
      export default connect(mapStateToProps, mapDispatchToProps)(ErrorMessage);",
        r"export const foo = 'a',
      bar = 'b';
      export interface Foo {}
      export class Foo {}",
        r"export interface Foo {}
      export const foo = 'a',
        bar = 'b';
      export class Foo {}",
        r"const foo = 'a',
      bar = 'b';
      interface Foo {}
      class Foo {}",
        r"interface Foo {}
      const foo = 'a',
        bar = 'b';
      class Foo {}",
        r"export class Foo {}
      export class Bar {}
      export type FooBar = Foo | Bar;",
        r"export interface Foo {}
      export class Foo {}
      export class Bar {}
      export type FooBar = Foo | Bar;",
        r"export function foo(s: string);
      export function foo(n: number);
      export function foo(sn: string | number) {}
      export function bar(): void {}
      export function baz(): void {}",
        r"function foo(s: string);
      function foo(n: number);
      function foo(sn: string | number) {}
      function bar(): void {}
      function baz(): void {}",
        r"declare function foo(s: string);
      declare function foo(n: number);
      declare function foo(sn: string | number);
      declare function bar(): void;
      declare function baz(): void;",
        r"declare module 'Foo' {
        export function foo(s: string): void;
        export function foo(n: number): void;
        export function foo(sn: string | number): void;
        export function bar(): void;
        export function baz(): void;
      }",
        r"declare namespace Foo {
        export function foo(s: string): void;
        export function foo(n: number): void;
        export function foo(sn: string | number): void;
        export function bar(): void;
        export function baz(): void;
      }",
        r"type Foo = {
        foo(s: string): void;
        foo(n: number): void;
        foo(sn: string | number): void;
        bar(): void;
        baz(): void;
      };",
        r"type Foo = {
        foo(s: string): void;
        ['foo'](n: number): void;
        foo(sn: string | number): void;
        bar(): void;
        baz(): void;
      };",
        r"interface Foo {
        (s: string): void;
        (n: number): void;
        (sn: string | number): void;
        foo(n: number): void;
        bar(): void;
        baz(): void;
      }",
        r"interface Foo {
        (s: string): void;
        (n: number): void;
        (sn: string | number): void;
        foo(n: number): void;
        bar(): void;
        baz(): void;
        call(): void;
      }",
        r"interface Foo {
        foo(s: string): void;
        foo(n: number): void;
        foo(sn: string | number): void;
        bar(): void;
        baz(): void;
      }",
        r"interface Foo {
        foo(s: string): void;
        ['foo'](n: number): void;
        foo(sn: string | number): void;
        bar(): void;
        baz(): void;
      }",
        r"interface Foo {
        foo(): void;
        bar: {
          baz(s: string): void;
          baz(n: number): void;
          baz(sn: string | number): void;
        };
      }",
        r"interface Foo {
        new (s: string);
        new (n: number);
        new (sn: string | number);
        foo(): void;
      }",
        r"class Foo {
        constructor(s: string);
        constructor(n: number);
        constructor(sn: string | number) {}
        bar(): void {}
        baz(): void {}
      }",
        r"class Foo {
        foo(s: string): void;
        foo(n: number): void;
        foo(sn: string | number): void {}
        bar(): void {}
        baz(): void {}
      }",
        r"class Foo {
        foo(s: string): void;
        ['foo'](n: number): void;
        foo(sn: string | number): void {}
        bar(): void {}
        baz(): void {}
      }",
        r"class Foo {
        name: string;
        foo(s: string): void;
        foo(n: number): void;
        foo(sn: string | number): void {}
        bar(): void {}
        baz(): void {}
      }",
        r"class Foo {
        name: string;
        static foo(s: string): void;
        static foo(n: number): void;
        static foo(sn: string | number): void {}
        bar(): void {}
        baz(): void {}
      }",
        r"class Test {
        static test() {}
        untest() {}
        test() {}
      }",
        "export default function <T>(foo: T) {}",
        "export default function named<T>(foo: T) {}",
        r"interface Foo {
        [Symbol.toStringTag](): void;
        [Symbol.iterator](): void;
      }",
        r"class Test {
        #private(): void;
        #private(arg: number): void {}

        bar() {}

        '#private'(): void;
        '#private'(arg: number): void {}
      }",
        r"function wrap() {
        function foo(s: string);
        function foo(n: number);
        function foo(sn: string | number) {}
      }",
        r"if (true) {
        function foo(s: string);
        function foo(n: number);
        function foo(sn: string | number) {}
      }",
        // Lone surrogates are distinct method names.
        r#"class Foo {
        "\uD800"(): void;
        bar(): void;
        "\uDC00"(a: number): void;
      }"#,
        r#"class Foo {
        "\uD800"(): void;
        bar(): void;
        "\uD800\uDC00"(a: number): void;
      }"#,
    ];

    let fail = vec![
        r"function wrap() {
        function foo(s: string);
        function foo(n: number);
        type bar = number;
        function foo(sn: string | number) {}
      }",
        r"if (true) {
        function foo(s: string);
        function foo(n: number);
        let a = 1;
        function foo(sn: string | number) {}
        foo(a);
      }",
        r"export function foo(s: string);
      export function foo(n: number);
      export function bar(): void {}
      export function baz(): void {}
      export function foo(sn: string | number) {}",
        r"export function foo(s: string);
      export function foo(n: number);
      export type bar = number;
      export type baz = number | string;
      export function foo(sn: string | number) {}",
        r"function foo(s: string);
      function foo(n: number);
      function bar(): void {}
      function baz(): void {}
      function foo(sn: string | number) {}",
        r"function foo(s: string);
      function foo(n: number);
      type bar = number;
      type baz = number | string;
      function foo(sn: string | number) {}",
        // commented because it would raise a syntax error,
        // which is beyond the scope of linter's responsibilities.
        // r#"function foo(s: string) {}
        // function foo(n: number) {}
        // const a = '';
        // const b = '';
        // function foo(sn: string | number) {}"#,
        // r#"function foo(s: string) {}
        // function foo(n: number) {}
        // class Bar {}
        // function foo(sn: string | number) {}"#,
        // r#"function foo(s: string) {}
        // function foo(n: number) {}
        // function foo(sn: string | number) {}
        // class Bar {
        //   foo(s: string);
        //   foo(n: number);
        //   name: string;
        //   foo(sn: string | number) {}
        // }"#
        r"declare function foo(s: string);
      declare function foo(n: number);
      declare function bar(): void;
      declare function baz(): void;
      declare function foo(sn: string | number);",
        r"declare function foo(s: string);
      declare function foo(n: number);
      const a = '';
      const b = '';
      declare function foo(sn: string | number);",
        r"declare module 'Foo' {
        export function foo(s: string): void;
        export function foo(n: number): void;
        export function bar(): void;
        export function baz(): void;
        export function foo(sn: string | number): void;
      }",
        r"declare module 'Foo' {
        export function foo(s: string): void;
        export function foo(n: number): void;
        export function foo(sn: string | number): void;
        function baz(s: string): void;
        export function bar(): void;
        function baz(n: number): void;
        function baz(sn: string | number): void;
      }",
        r"declare namespace Foo {
        export function foo(s: string): void;
        export function foo(n: number): void;
        export function bar(): void;
        export function baz(): void;
        export function foo(sn: string | number): void;
      }",
        r"declare namespace Foo {
        export function foo(s: string): void;
        export function foo(n: number): void;
        export function foo(sn: string | number): void;
        function baz(s: string): void;
        export function bar(): void;
        function baz(n: number): void;
        function baz(sn: string | number): void;
      }",
        r"type Foo = {
        foo(s: string): void;
        foo(n: number): void;
        bar(): void;
        baz(): void;
        foo(sn: string | number): void;
      };",
        r"type Foo = {
        foo(s: string): void;
        ['foo'](n: number): void;
        bar(): void;
        baz(): void;
        foo(sn: string | number): void;
      };",
        r"type Foo = {
        foo(s: string): void;
        name: string;
        foo(n: number): void;
        foo(sn: string | number): void;
        bar(): void;
        baz(): void;
      };",
        r"interface Foo {
        (s: string): void;
        foo(n: number): void;
        (n: number): void;
        (sn: string | number): void;
        bar(): void;
        baz(): void;
        call(): void;
      }",
        r"interface Foo {
        foo(s: string): void;
        foo(n: number): void;
        bar(): void;
        baz(): void;
        foo(sn: string | number): void;
      }",
        r"interface Foo {
        foo(s: string): void;
        ['foo'](n: number): void;
        bar(): void;
        baz(): void;
        foo(sn: string | number): void;
      }",
        r"interface Foo {
        foo(s: string): void;
        'foo'(n: number): void;
        bar(): void;
        baz(): void;
        foo(sn: string | number): void;
      }",
        r"interface Foo {
        foo(s: string): void;
        name: string;
        foo(n: number): void;
        foo(sn: string | number): void;
        bar(): void;
        baz(): void;
      }",
        r"interface Foo {
        foo(): void;
        bar: {
          baz(s: string): void;
          baz(n: number): void;
          foo(): void;
          baz(sn: string | number): void;
        };
      }",
        r"interface Foo {
        new (s: string);
        new (n: number);
        foo(): void;
        bar(): void;
        new (sn: string | number);
      }",
        r"interface Foo {
        new (s: string);
        foo(): void;
        new (n: number);
        bar(): void;
        new (sn: string | number);
      }",
        r"class Foo {
        constructor(s: string);
        constructor(n: number);
        bar(): void {}
        baz(): void {}
        constructor(sn: string | number) {}
      }",
        r"class Foo {
        foo(s: string): void;
        foo(n: number): void;
        bar(): void {}
        baz(): void {}
        foo(sn: string | number): void {}
      }",
        r"class Foo {
        foo(s: string): void;
        ['foo'](n: number): void;
        bar(): void {}
        baz(): void {}
        foo(sn: string | number): void {}
      }",
        r#"class Foo {
        // prettier-ignore
        "foo"(s: string): void;
        foo(n: number): void;
        bar(): void {}
        baz(): void {}
        foo(sn: string | number): void {}
      }"#,
        r"class Foo {
        constructor(s: string);
        name: string;
        constructor(n: number);
        constructor(sn: string | number) {}
        bar(): void {}
        baz(): void {}
      }",
        r"class Foo {
        foo(s: string): void;
        name: string;
        foo(n: number): void;
        foo(sn: string | number): void {}
        bar(): void {}
        baz(): void {}
      }",
        r"class Foo {
        static foo(s: string): void;
        name: string;
        static foo(n: number): void;
        static foo(sn: string | number): void {}
        bar(): void {}
        baz(): void {}
      }",
        r"class Test {
        #private(): void;
        '#private'(): void;
        #private(arg: number): void {}
        '#private'(arg: number): void {}
      }",
        // Lone surrogates keep their identity across key syntaxes.
        r#"class Foo {
        "\uD800"(): void;
        bar(): void;
        "\uD800"(a: number): void;
      }"#,
        r#"class Foo {
        "\uDC00"(): void;
        bar(): void;
        ["\uDC00"](a: number): void;
      }"#,
        r#"interface Foo {
        "a\uD800b"(): void;
        bar(): void;
        "a\uD800b"(a: number): void;
      }"#,
    ];

    Tester::new(AdjacentOverloadSignatures::NAME, AdjacentOverloadSignatures::PLUGIN, pass, fail)
        .test_and_snapshot();
}
