use std::ops::Deref;

use rustc_hash::FxHashSet;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oxc_ast::{
    AstKind, StaticPropertyName,
    ast::{
        ArrowFunctionExpression, AssignmentExpression, AssignmentTarget, Class, ClassBody,
        ClassElement, Expression, Function, MethodDefinition, PropertyDefinition, PropertyKey,
        Statement, TSAccessibility,
    },
};
use oxc_ast_visit::VisitJs;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::ScopeFlags;
use oxc_span::{GetSpan, Span};
use oxc_str::JSStr;

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn prefer_field_style_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Literals should be exposed using readonly fields.")
        .with_help("Replace this getter with a readonly field initialized to the returned literal.")
        .with_label(span)
}

fn prefer_getter_style_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Literals should be exposed using getters.")
        .with_help("Replace this readonly literal field with a getter.")
        .with_label(span)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ClassLiteralPropertyStyleOption {
    /// Enforce using readonly fields for literal values.
    ///
    /// Examples of **incorrect** code with this option:
    /// ```ts
    /// class C {
    ///   get name() {
    ///     return "oxc";
    ///   }
    /// }
    /// ```
    ///
    /// Examples of **correct** code with this option:
    /// ```ts
    /// class C {
    ///   readonly name = "oxc";
    /// }
    /// ```
    #[default]
    Fields,
    /// Enforce using getters for literal values.
    ///
    /// Examples of **incorrect** code with this option:
    /// ```ts
    /// class C {
    ///   readonly name = "oxc";
    /// }
    /// ```
    ///
    /// Examples of **correct** code with this option:
    /// ```ts
    /// class C {
    ///   get name() {
    ///     return "oxc";
    ///   }
    /// }
    /// ```
    Getters,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ClassLiteralPropertyStyle(Box<ClassLiteralPropertyStyleOption>);

impl Default for ClassLiteralPropertyStyle {
    fn default() -> Self {
        Self(Box::new(ClassLiteralPropertyStyleOption::Fields))
    }
}

impl Deref for ClassLiteralPropertyStyle {
    type Target = ClassLiteralPropertyStyleOption;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforces a consistent style for exposing literal values on classes.
    ///
    /// ### Why is this bad?
    ///
    /// Mixing readonly fields and trivial literal getters for the same kind of value
    /// makes class APIs inconsistent and harder to scan.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule (default `"fields"`):
    /// ```ts
    /// class C {
    ///   get name() {
    ///     return "oxc";
    ///   }
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// class C {
    ///   readonly name = "oxc";
    /// }
    /// ```
    ClassLiteralPropertyStyle,
    typescript,
    style,
    conditional_suggestion,
    config = ClassLiteralPropertyStyleOption,
    version = "1.47.0",
    short_description = "Enforces a consistent style for exposing literal values on classes.",
);

impl Rule for ClassLiteralPropertyStyle {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn to_configuration(&self) -> Option<Result<serde_json::Value, serde_json::Error>> {
        Some(serde_json::to_value(*self.0))
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::ClassBody(class_body) = node.kind() else {
            return;
        };

        match **self {
            ClassLiteralPropertyStyleOption::Fields => check_fields_mode(class_body, ctx),
            ClassLiteralPropertyStyleOption::Getters => check_getters_mode(class_body, ctx),
        }
    }
}

fn check_fields_mode<'a>(class_body: &ClassBody<'a>, ctx: &LintContext<'a>) {
    for element in &class_body.body {
        if let ClassElement::MethodDefinition(method) = element
            && ctx.row_context().read(method).kind.is_get()
            && !ctx.row_context().read(method).r#override
            && let Some(body) = &ctx.row_context().read(&method.value).body
            && let Some(Statement::ReturnStatement(return_statement)) = body.statements.first()
            && let Some(argument) = &return_statement.argument
            && is_supported_literal(argument)
            && !has_duplicate_setter(class_body, method)
        {
            if !method.decorators.is_empty() || !ctx.source_type().is_typescript() {
                ctx.diagnostic(prefer_field_style_diagnostic(method.key.span()));
                continue;
            }

            ctx.diagnostic_with_suggestion(
                prefer_field_style_diagnostic(method.key.span()),
                |fixer| {
                    let mut replacement =
                        print_member_modifiers(method.accessibility, method.r#static, "readonly");
                    push_member_key(
                        &mut replacement,
                        fixer.source_range(method.key.span()),
                        method.key.is_computed(),
                    );
                    if let Some(return_type) = &method.value.return_type {
                        replacement.push_str(fixer.source_range(return_type.span));
                    }
                    replacement.push_str(" = ");
                    replacement.push_str(fixer.source_range(argument.span()));
                    replacement.push(';');

                    fixer
                        .replace(method.span, replacement)
                        .with_message("Replace the literals with readonly fields.")
                },
            );
        }
    }
}

fn check_getters_mode<'a>(class_body: &ClassBody<'a>, ctx: &LintContext<'a>) {
    let mut excluded_properties: FxHashSet<StaticPropertyName<'a>> = FxHashSet::default();
    for element in &class_body.body {
        if let ClassElement::MethodDefinition(method) = element
            && method.kind.is_constructor()
            && let Some(body) = &method.value.body
        {
            let mut collector =
                ConstructorAssignmentCollector { excluded_properties: &mut excluded_properties };
            collector.visit_function_body(body);
        }
    }

    for element in &class_body.body {
        if let ClassElement::PropertyDefinition(property) = element
            && let Some(value) = literal_readonly_property_value(property)
        {
            if let Some(name) = property.key.name()
                && excluded_properties.contains(&name)
            {
                continue;
            }

            if !property.decorators.is_empty() {
                ctx.diagnostic(prefer_getter_style_diagnostic(property.key.span()));
                continue;
            }

            ctx.diagnostic_with_suggestion(
                prefer_getter_style_diagnostic(property.key.span()),
                |fixer| {
                    let mut replacement =
                        print_member_modifiers(property.accessibility, property.r#static, "get");
                    push_member_key(
                        &mut replacement,
                        fixer.source_range(property.key.span()),
                        property.key.is_computed(),
                    );
                    replacement.push_str("()");
                    if let Some(type_annotation) = &property.type_annotation {
                        replacement.push_str(fixer.source_range(type_annotation.span));
                    }
                    replacement.push_str(" { return ");
                    replacement.push_str(fixer.source_range(value.span()));
                    replacement.push_str("; }");

                    fixer
                        .replace(property.span, replacement)
                        .with_message("Replace the literals with getters.")
                },
            );
        }
    }
}

fn print_member_modifiers(
    accessibility: Option<TSAccessibility>,
    is_static: bool,
    final_modifier: &str,
) -> String {
    let mut text = String::new();
    if let Some(accessibility) = accessibility {
        text.push_str(accessibility.as_str());
        text.push(' ');
    }
    if is_static {
        text.push_str("static ");
    }
    text.push_str(final_modifier);
    text.push(' ');
    text
}

fn push_member_key(text: &mut String, key: &str, computed: bool) {
    if computed {
        text.push('[');
    }
    text.push_str(key);
    if computed {
        text.push(']');
    }
}

fn has_duplicate_setter<'a>(class_body: &ClassBody<'a>, getter: &MethodDefinition<'a>) -> bool {
    class_body.body.iter().any(|element| {
        let ClassElement::MethodDefinition(method) = element else {
            return false;
        };
        if !method.kind.is_set() || method.r#static != getter.r#static {
            return false;
        }
        property_keys_match(&method.key, &getter.key)
    })
}

fn literal_readonly_property_value<'a, 'b>(
    property: &'a PropertyDefinition<'b>,
) -> Option<&'a Expression<'b>> {
    if !property.readonly || property.declare || property.r#override {
        return None;
    }

    property.value.as_ref().filter(|value| is_supported_literal(value))
}

fn is_supported_literal(expression: &Expression<'_>) -> bool {
    if expression.is_literal() {
        return true;
    }

    match expression {
        Expression::TaggedTemplateExpression(tagged_template) => {
            tagged_template.quasi.is_no_substitution_template()
        }
        Expression::TemplateLiteral(template_literal) => {
            template_literal.is_no_substitution_template()
        }
        _ => false,
    }
}

fn property_keys_match(a: &PropertyKey<'_>, b: &PropertyKey<'_>) -> bool {
    match (a.name(), b.name()) {
        (Some(a_name), Some(b_name)) => a_name == b_name,
        _ => match (a.as_expression(), b.as_expression()) {
            (Some(Expression::Identifier(a_ident)), Some(Expression::Identifier(b_ident))) => {
                a_ident.name == b_ident.name
            }
            _ => false,
        },
    }
}

fn assigned_this_property_name<'a>(left: &AssignmentTarget<'a>) -> Option<JSStr<'a>> {
    let is_this_object =
        |expr: &Expression<'_>| matches!(expr.without_parentheses(), Expression::ThisExpression(_));

    match left {
        AssignmentTarget::StaticMemberExpression(expr) if is_this_object(&expr.object) => {
            Some(expr.property.name.as_js_str())
        }
        AssignmentTarget::ComputedMemberExpression(expr) if is_this_object(&expr.object) => {
            expr.static_property_name()
        }
        AssignmentTarget::PrivateFieldExpression(expr) if is_this_object(&expr.object) => {
            Some(expr.field.name.as_js_str())
        }
        _ => None,
    }
}

struct ConstructorAssignmentCollector<'set, 'a> {
    excluded_properties: &'set mut FxHashSet<StaticPropertyName<'a>>,
}

impl<'a> VisitJs<'a> for ConstructorAssignmentCollector<'_, 'a> {
    fn visit_assignment_expression(&mut self, assignment: &AssignmentExpression<'a>) {
        if let Some(name) = assigned_this_property_name(&assignment.left) {
            self.excluded_properties.insert(StaticPropertyName::from(name));
        }
    }

    fn visit_function(&mut self, _it: &Function<'a>, _flags: ScopeFlags) {
        // Ignore nested functions to stay in constructor "this" context.
    }

    fn visit_arrow_function_expression(&mut self, _it: &ArrowFunctionExpression<'a>) {}

    fn visit_class(&mut self, _it: &Class<'a>) {}
}

#[test]
fn test() {
    use std::path::PathBuf;

    use crate::tester::{ExpectFixTestCase, Tester};

    let pass = vec![
        (
            "
            class Mx {
              declare readonly p1 = 1;
            }
                ",
            None,
        ),
        (
            "
            class Mx {
              readonly p1 = 'hello world';
            }
                ",
            None,
        ),
        (
            "
            class Mx {
              p1 = 'hello world';
            }
                ",
            None,
        ),
        (
            "
            class Mx {
              static p1 = 'hello world';
            }
                ",
            None,
        ),
        (
            "
            class Mx {
              p1: string;
            }
                ",
            None,
        ),
        (
            "
            class Mx {
              get p1();
            }
                ",
            None,
        ),
        (
            "
            class Mx {
              get p1() {}
            }
                ",
            None,
        ),
        (
            "
            abstract class Mx {
              abstract get p1(): string;
            }
                ",
            None,
        ),
        (
            "
                  class Mx {
                    get mySetting() {
                      if (this._aValue) {
                        return 'on';
                      }

                      return 'off';
                    }
                  }
                ",
            None,
        ),
        (
            "
                  class Mx {
                    get mySetting() {
                      return `build-${process.env.build}`;
                    }
                  }
                ",
            None,
        ),
        (
            "
                  class Mx {
                    getMySetting() {
                      if (this._aValue) {
                        return 'on';
                      }

                      return 'off';
                    }
                  }
                ",
            None,
        ),
        (
            "
                  class Mx {
                    public readonly myButton = styled.button`
                      color: ${props => (props.primary ? 'hotpink' : 'turquoise')};
                    `;
                  }
                ",
            None,
        ),
        (
            "
                  class Mx {
                    set p1(val) {}
                    get p1() {
                      return '';
                    }
                  }
                ",
            None,
        ),
        (
            "
                  let p1 = 'p1';
                  class Mx {
                    set [p1](val) {}
                    get [p1]() {
                      return '';
                    }
                  }
                ",
            None,
        ),
        (
            "
                  let p1 = 'p1';
                  class Mx {
                    set [/* before set */ p1 /* after set */](val) {}
                    get [/* before get */ p1 /* after get */]() {
                      return '';
                    }
                  }
                ",
            None,
        ),
        (
            "
                  class Mx {
                    set ['foo'](val) {}
                    get foo() {
                      return '';
                    }
                    set bar(val) {}
                    get ['bar']() {
                      return '';
                    }
                    set ['baz'](val) {}
                    get baz() {
                      return '';
                    }
                  }
                ",
            None,
        ),
        (
            "
                    class Mx {
                      public get myButton() {
                        return styled.button`
                          color: ${props => (props.primary ? 'hotpink' : 'turquoise')};
                        `;
                      }
                    }
                  ",
            Some(serde_json::json!(["fields"])),
        ),
        // The constructor writes the field, so a getter would throw.
        (
            r#"class C { readonly "\uD800": number = 1; constructor() { this["\uD800"] = 2; } }"#,
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              declare public readonly foo = 1;
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              get p1() {
                return 'hello world';
              }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              p1 = 'hello world';
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              p1: string;
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              readonly p1 = [1, 2, 3];
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              static p1: string;
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              static get p1() {
                return 'hello world';
              }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
                    class Mx {
                      public readonly myButton = styled.button`
                        color: ${props => (props.primary ? 'hotpink' : 'turquoise')};
                      `;
                    }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
                    class Mx {
                      public get myButton() {
                        return styled.button`
                          color: ${props => (props.primary ? 'hotpink' : 'turquoise')};
                        `;
                      }
                    }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
                    class A {
                      private readonly foo: string = 'bar';
                      constructor(foo: string) {
                        this.foo = foo;
                      }
                    }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
                    class A {
                      private readonly foo: string = 'bar';
                      constructor(foo: string) {
                        this['foo'] = foo;
                      }
                    }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
                    class A {
                      private readonly foo: string = 'bar';
                      constructor(foo: string) {
                        const bar = new (class {
                          private readonly foo: string = 'baz';
                          constructor() {
                            this.foo = 'qux';
                          }
                        })();
                        this['foo'] = foo;
                      }
                    }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            declare abstract class BaseClass {
              get cursor(): string;
            }

            class ChildClass extends BaseClass {
              override get cursor() {
                return 'overridden value';
              }
            }
                  ",
            None,
        ),
        (
            "
            declare abstract class BaseClass {
              protected readonly foo: string;
            }

            class ChildClass extends BaseClass {
              protected override readonly foo = 'bar';
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
    ];

    let fail = vec![
        (
            "
            class Mx {
              get p1() {
                return 'hello world';
              }
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              get p1() {
                return `hello world`;
              }
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              static get p1() {
                return 'hello world';
              }
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public static get foo() {
                return 1;
              }
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              get foo(): string {
                return 'x';
              }
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public get [myValue]() {
                return 'a literal value';
              }
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public get [myValue]() {
                return 12345n;
              }
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public readonly [myValue] = 'a literal value';
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              readonly p1 = 'hello world';
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              readonly n: 1 | 2 = 1;
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              readonly p1 = `hello world`;
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              static readonly p1 = 'hello world';
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              protected get p1() {
                return 'hello world';
              }
            }
                  ",
            Some(serde_json::json!(["fields"])),
        ),
        (
            "
            class Mx {
              protected readonly p1 = 'hello world';
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              public static get p1() {
                return 'hello world';
              }
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public static readonly p1 = 'hello world';
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              public get myValue() {
                return gql`
                  {
                    user(id: 5) {
                      firstName
                      lastName
                    }
                  }
                `;
              }
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public readonly myValue = gql`
                {
                  user(id: 5) {
                    firstName
                    lastName
                  }
                }
              `;
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class A {
              private readonly foo: string = 'bar';
              constructor(foo: string) {
                const bar = new (class {
                  private readonly foo: string = 'baz';
                  constructor() {
                    this.foo = 'qux';
                  }
                })();
              }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class A {
              private readonly ['foo']: string = 'bar';
              constructor(foo: string) {
                const bar = new (class {
                  private readonly foo: string = 'baz';
                  constructor() {}
                })();

                if (bar) {
                  this.foo = 'baz';
                }
              }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class A {
              private readonly foo: string = 'bar';
              constructor(foo: string) {
                function func() {
                  this.foo = 'aa';
                }
              }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
    ];

    let fix = vec![
        (
            "
            class Mx {
              get p1() {
                return 'hello world';
              }
            }
                  ",
            "
            class Mx {
              readonly p1 = 'hello world';
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              get p1() {
                return `hello world`;
              }
            }
                  ",
            "
            class Mx {
              readonly p1 = `hello world`;
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              static get p1() {
                return 'hello world';
              }
            }
                  ",
            "
            class Mx {
              static readonly p1 = 'hello world';
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public static get foo() {
                return 1;
              }
            }
                  ",
            "
            class Mx {
              public static readonly foo = 1;
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              get foo(): string {
                return 'x';
              }
            }
                  ",
            "
            class Mx {
              readonly foo: string = 'x';
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public get [myValue]() {
                return 'a literal value';
              }
            }
                  ",
            "
            class Mx {
              public readonly [myValue] = 'a literal value';
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public get [myValue]() {
                return 12345n;
              }
            }
                  ",
            "
            class Mx {
              public readonly [myValue] = 12345n;
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public readonly [myValue] = 'a literal value';
            }
                  ",
            "
            class Mx {
              public get [myValue]() { return 'a literal value'; }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              readonly p1 = 'hello world';
            }
                  ",
            "
            class Mx {
              get p1() { return 'hello world'; }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              readonly n: 1 | 2 = 1;
            }
                  ",
            "
            class Mx {
              get n(): 1 | 2 { return 1; }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              readonly p1 = `hello world`;
            }
                  ",
            "
            class Mx {
              get p1() { return `hello world`; }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              static readonly p1 = 'hello world';
            }
                  ",
            "
            class Mx {
              static get p1() { return 'hello world'; }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              protected get p1() {
                return 'hello world';
              }
            }
                  ",
            "
            class Mx {
              protected readonly p1 = 'hello world';
            }
                  ",
            Some(serde_json::json!(["fields"])),
        ),
        (
            "
            class Mx {
              protected readonly p1 = 'hello world';
            }
                  ",
            "
            class Mx {
              protected get p1() { return 'hello world'; }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              public static get p1() {
                return 'hello world';
              }
            }
                  ",
            "
            class Mx {
              public static readonly p1 = 'hello world';
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public static readonly p1 = 'hello world';
            }
                  ",
            "
            class Mx {
              public static get p1() { return 'hello world'; }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class Mx {
              public get myValue() {
                return gql`
                  {
                    user(id: 5) {
                      firstName
                      lastName
                    }
                  }
                `;
              }
            }
                  ",
            "
            class Mx {
              public readonly myValue = gql`
                  {
                    user(id: 5) {
                      firstName
                      lastName
                    }
                  }
                `;
            }
                  ",
            None,
        ),
        (
            "
            class Mx {
              public readonly myValue = gql`
                {
                  user(id: 5) {
                    firstName
                    lastName
                  }
                }
              `;
            }
                  ",
            "
            class Mx {
              public get myValue() { return gql`
                {
                  user(id: 5) {
                    firstName
                    lastName
                  }
                }
              `; }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class A {
              private readonly foo: string = 'bar';
              constructor(foo: string) {
                const bar = new (class {
                  private readonly foo: string = 'baz';
                  constructor() {
                    this.foo = 'qux';
                  }
                })();
              }
            }
                  ",
            "
            class A {
              private get foo(): string { return 'bar'; }
              constructor(foo: string) {
                const bar = new (class {
                  private readonly foo: string = 'baz';
                  constructor() {
                    this.foo = 'qux';
                  }
                })();
              }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class A {
              private readonly ['foo']: string = 'bar';
              constructor(foo: string) {
                const bar = new (class {
                  private readonly foo: string = 'baz';
                  constructor() {}
                })();

                if (bar) {
                  this.foo = 'baz';
                }
              }
            }
                  ",
            "
            class A {
              private readonly ['foo']: string = 'bar';
              constructor(foo: string) {
                const bar = new (class {
                  private get foo(): string { return 'baz'; }
                  constructor() {}
                })();

                if (bar) {
                  this.foo = 'baz';
                }
              }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
        (
            "
            class A {
              private readonly foo: string = 'bar';
              constructor(foo: string) {
                function func() {
                  this.foo = 'aa';
                }
              }
            }
                  ",
            "
            class A {
              private get foo(): string { return 'bar'; }
              constructor(foo: string) {
                function func() {
                  this.foo = 'aa';
                }
              }
            }
                  ",
            Some(serde_json::json!(["getters"])),
        ),
    ];

    let js = "class Mx { get p1() { return 'hello world'; } }";
    let mut fix: Vec<ExpectFixTestCase> = fix.into_iter().map(Into::into).collect();
    fix.push((js, js, None, Some(PathBuf::from("class_literal_property_style.js"))).into());

    Tester::new(ClassLiteralPropertyStyle::NAME, ClassLiteralPropertyStyle::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
