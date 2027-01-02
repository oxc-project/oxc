use oxc_ast::{
    AstKind,
    ast::{
        AssignmentExpression, AssignmentOperator, ClassElement, Expression, MemberExpression,
        Statement,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{AstNode, context::LintContext, rule::Rule};

fn prefer_class_fields_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(
        "Prefer class field declaration over `this` assignment in constructor for static values.",
    )
    .with_help("Declare static values as class fields instead of assigning them to `this` in the constructor.")
    .with_label(span)
}

fn prefer_class_fields_suggestion(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(
        "Encountered same-named class field declaration and `this` assignment in constructor.",
    )
    .with_help("Replace the class field declaration with the value from `this` assignment.")
    .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferClassFields;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Prefers class field declarations over `this` assignments in constructors for static values.
    ///
    /// ### Why is this bad?
    ///
    /// Class field declarations are more readable and less error-prone than assigning static
    /// values to `this` in the constructor. Using class fields keeps the constructor cleaner
    /// and makes the intent clearer.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// class Foo {
    ///   constructor() {
    ///     this.bar = 1;
    ///   }
    /// }
    ///
    /// class MyError extends Error {
    ///   constructor(message: string) {
    ///     super(message);
    ///     this.name = 'MyError';
    ///   }
    /// }
    ///
    /// class Foo {
    ///   foo = "foo";
    ///   constructor() {
    ///     this.foo = "bar";
    ///   }
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// class Foo {
    ///   bar = 1;
    /// }
    ///
    /// class MyError extends Error {
    ///   name = "MyError";
    /// }
    ///
    /// class Foo {
    ///   foo = "bar";
    /// }
    /// ```
    PreferClassFields,
    unicorn,
    style,
    recommended,
    conditional_fix_suggestion,
    version = "1.20.0",
    short_description = "Prefers class field declarations over `this` assignments in constructors for static values.",
);

impl Rule for PreferClassFields {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::Class(class) = node.kind() else {
            return;
        };

        // Find constructor
        let Some(constructor) = class.body.body.iter().find_map(|element| {
            if let ClassElement::MethodDefinition(method) = element
                && method.kind.is_constructor()
                && !method.r#static
                && !method.key.is_computed()
            {
                Some(method)
            } else {
                None
            }
        }) else {
            return;
        };

        let Some(body) = &constructor.value.body else {
            return;
        };

        // Find first non-empty statement in constructor
        let first_statement =
            body.statements.iter().find(|stmt| !matches!(stmt, Statement::EmptyStatement(_)));

        let Some(Statement::ExpressionStatement(expr_stmt)) = first_statement else {
            return;
        };

        // Check if it's a simple assignment to this.property = literal
        let Expression::AssignmentExpression(assign) = &expr_stmt.expression else {
            return;
        };

        if !is_simple_this_assignment_with_literal(assign) {
            return;
        }

        let Some(member) = assign.left.as_member_expression() else {
            return;
        };

        let Some(property_name) = get_property_name(member) else {
            return;
        };

        let is_private = matches!(member, MemberExpression::PrivateFieldExpression(_));

        // A getter, setter or method with the same name defines the property on the
        // prototype, and a class field would shadow it without invoking the setter.
        // A static member is the declaration of a private name shared by the static and
        // instance sides of the class, so a field would duplicate it. Report only.
        if class
            .body
            .body
            .iter()
            .any(|element| is_conflicting_member(element, property_name, is_private))
        {
            ctx.diagnostic(prefer_class_fields_diagnostic(assign.span));
            return;
        }

        // Check if there's an existing property definition with the same name
        let existing_property = class.body.body.iter().find(|element| {
            if let ClassElement::PropertyDefinition(prop) = element {
                if prop.r#static || prop.key.is_computed() {
                    return false;
                }

                if !prop.r#type.is_abstract() {
                    return prop.key.name().is_some_and(|name| name == property_name)
                        && prop.key.is_private_identifier() == is_private;
                }
            }
            false
        });

        // Moving the assignment out of the constructor detaches comments attached to
        // it, and replacing an initializer drops the comments inside it. Report only.
        let replaced_value = existing_property.and_then(|element| match element {
            ClassElement::PropertyDefinition(prop) => {
                prop.value.as_ref().map(oxc_span::GetSpan::span)
            }
            _ => None,
        });
        if has_comments_affected_by_edit(ctx, expr_stmt.span, body.span, replaced_value) {
            ctx.diagnostic(prefer_class_fields_diagnostic(assign.span));
            return;
        }

        // If there's an existing property with a value, show suggestion instead of fix
        if let Some(ClassElement::PropertyDefinition(prop)) = existing_property
            && prop.value.is_some()
        {
            ctx.diagnostic_with_suggestion(prefer_class_fields_suggestion(assign.span), |fixer| {
                let fixer = fixer.for_multifix();
                let mut fix = fixer.new_fix_with_capacity(2);

                // Remove the assignment from constructor
                fix.push(fixer.delete(&**expr_stmt));

                // Replace existing property value
                if let Some(value) = &prop.value {
                    let mut codegen = fixer.codegen();
                    codegen.print_expression(&assign.right);
                    fix.push(fixer.replace(value.span(), codegen.into_source_text()));
                }

                fix.with_message("Replace `this` assignment with class field declaration")
            });
            return;
        }

        // Otherwise, provide a fix
        ctx.diagnostic_with_fix(prefer_class_fields_diagnostic(assign.span), |fixer| {
            let fixer = fixer.for_multifix();
            let mut fix = fixer.new_fix_with_capacity(2);

            fix.push(fixer.delete(&**expr_stmt));

            if let Some(ClassElement::PropertyDefinition(prop)) = existing_property {
                let mut codegen = fixer.codegen();
                codegen.print_str(" = ");
                codegen.print_expression(&assign.right);
                let insert_span =
                    prop.type_annotation.as_ref().map_or(prop.key.span(), |ty| ty.span);
                fix.push(fixer.insert_text_after_range(insert_span, codegen.into_source_text()));
            } else {
                let source = ctx.source_text();

                // Whitespace directly before the constructor on its line.
                let constructor_line_start = line_start_offset(source, constructor.span.start);
                let constructor_offset = constructor.span.start as usize;
                let before_constructor =
                    &source[constructor_line_start as usize..constructor_offset];
                let indent = &before_constructor[before_constructor.trim_end().len()..];

                let mut codegen = fixer.codegen();
                codegen.print_str(indent);
                if is_private {
                    codegen.print_str("#");
                }
                codegen.print_str(property_name);
                codegen.print_str(" = ");
                codegen.print_expression(&assign.right);
                codegen.print_str(";\n");
                let field_text = codegen.into_source_text();

                // Insert the field at the end of the class body, so it can never come
                // between the constructor and its comment.
                let closing_brace = class.body.span.end - 1;
                let brace_line_start = line_start_offset(source, closing_brace);
                if source[brace_line_start as usize..closing_brace as usize].trim().is_empty() {
                    fix.push(
                        fixer.insert_text_before_range(Span::empty(brace_line_start), field_text),
                    );
                } else {
                    let class_line_start = line_start_offset(source, class.span.start);
                    let class_line = &source[class_line_start as usize..];
                    let class_indent =
                        &class_line[..class_line.len() - class_line.trim_start().len()];

                    let mut text = String::with_capacity(field_text.len() + class_indent.len() + 1);
                    text.push('\n');
                    text.push_str(&field_text);
                    text.push_str(class_indent);
                    fix.push(fixer.insert_text_before_range(Span::empty(closing_brace), text));
                }
            }

            fix.with_message("Replace `this` assignment with class field declaration")
        });
    }
}

/// Returns `true` when the class element conflicts with a field the fix would
/// declare for the assignment, mirroring eslint-plugin-unicorn's
/// `matchingMembers` check.
fn is_conflicting_member(
    element: &ClassElement<'_>,
    property_name: &str,
    is_private: bool,
) -> bool {
    let (is_static, key, is_method) = match element {
        ClassElement::MethodDefinition(method) => (method.r#static, &method.key, true),
        ClassElement::PropertyDefinition(prop) => (prop.r#static, &prop.key, false),
        ClassElement::AccessorProperty(prop) => (prop.r#static, &prop.key, false),
        _ => return false,
    };

    if key.is_computed() || key.is_private_identifier() != is_private {
        return false;
    }

    if key.name().is_none_or(|name| name != property_name) {
        return false;
    }

    if is_static {
        is_private
    } else {
        // A non-static getter, setter or method would be shadowed by the field.
        is_method
    }
}

/// Returns `true` when a comment is attached to the edited statement, sits on
/// the statement's line or the line above it, or lies inside an initializer that
/// a fix would replace, mirroring eslint-plugin-unicorn's
/// `hasCommentsAffectedByEdit`.
fn has_comments_affected_by_edit(
    ctx: &LintContext<'_>,
    statement: Span,
    constructor_body: Span,
    replaced_value: Option<Span>,
) -> bool {
    let source = ctx.source_text();
    let start = statement.start as usize;
    let end = statement.end as usize;

    // The line above the statement's first line through its last line.
    let window_start = source[..start]
        .rfind('\n')
        .and_then(|newline| source[..newline].rfind('\n'))
        .map_or(0, |newline| newline + 1);
    let window_end = source[end..].find('\n').map_or(source.len(), |offset| end + offset);

    ctx.semantic().comments().iter().any(|comment| {
        let span = comment.span;
        if let Some(value) = replaced_value
            && span.start >= value.start
            && span.end <= value.end
        {
            return true;
        }
        let span_start = span.start as usize;
        let span_end = span.end as usize;
        if span_end >= window_start && span_start < window_end {
            return true;
        }
        // Comment attached directly before the statement inside the constructor.
        // An empty statement is the only token that can sit in between.
        span_start >= constructor_body.start as usize
            && span_end <= start
            && !source[span_end..start].contains(';')
    })
}

/// Returns the offset of the first character on the line containing `offset`.
#[expect(clippy::cast_possible_truncation)]
fn line_start_offset(source: &str, offset: u32) -> u32 {
    source[..offset as usize].rfind('\n').map_or(0, |newline| (newline + 1) as u32)
}

fn is_simple_this_assignment_with_literal(assign: &AssignmentExpression) -> bool {
    if assign.operator != AssignmentOperator::Assign {
        return false;
    }

    let Some(member) = assign.left.as_member_expression() else {
        return false;
    };

    // Check if it's this.property
    if !matches!(member.object(), Expression::ThisExpression(_)) {
        return false;
    }

    if member.is_computed() {
        return false;
    }

    // Check if the value is a literal
    matches!(
        &assign.right,
        Expression::StringLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::RegExpLiteral(_)
    )
}

fn get_property_name<'a>(member: &MemberExpression<'a>) -> Option<&'a str> {
    match member {
        MemberExpression::StaticMemberExpression(expr) => Some(expr.property.name.as_str()),
        MemberExpression::PrivateFieldExpression(expr) => Some(expr.field.name.as_str()),
        MemberExpression::ComputedMemberExpression(_) => None,
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "class Foo {bar = 1}",
        "class Foo {static bar = 1}",
        "class Foo {#bar = 1}",
        "class Foo {static #bar = 1}",
        "class Foo {constructor() {this.bar += 1}}",
        "class Foo {constructor() {this[bar] = 1}}",
        "class Foo {constructor() {notThis.bar = 1}}",
        "class Foo {constructor() {notThis.bar = 1 + 2}}",
        "class Foo {
                constructor() {
                    if (something) { return; }
                    this.bar = 1;
                }
            }",
        "class Foo {
                foo: string = 'foo';
            }",
        "declare class Foo {
                constructor(foo?: string);
            }",
    ];

    let fail = vec![
        "class Foo {
                constructor() {
                    this.bar = 1;
                }
            }",
        "class Foo {
                constructor() {
                    ;
                    this.bar = 1;
                }
            }",
        "class Foo {
                constructor() {
                    this.bar = 1;
                    this.baz = 2;
                }
            }",
        "class Foo {
                constructor() {
                    this.bar = 1;
                    this.bar = 2;
                }
            }",
        "class Foo {
                bar;
                constructor() {
                    this.bar = 1;
                }
            }",
        "class Foo {
                #bar;
                constructor() {
                    this.#bar = 1;
                }
            }",
        "class Foo {
                bar = 0;
                constructor() {
                    this.bar = 1;
                }
            }",
        "class Foo {
                #bar = 0;
                constructor() {
                    this.#bar = 1;
                }
            }",
        "class Foo {
                [bar];
                constructor() {
                    this.bar = 1;
                }
            }",
        "class Foo {
                [bar] = 0;
                constructor() {
                    this.bar = 1;
                }
            }",
        "class Foo {
                static bar;
                constructor() {
                    this.bar = 1;
                }
            }",
        "class Foo {
                static bar = 0;
                constructor() {
                    this.bar = 1;
                }
            }",
        "class Foo {
                static [bar];
                constructor() {
                    this.bar = 1;
                }
            }",
        "class Foo {
                static [bar] = 1;
                constructor() {
                    this.bar = 1;
                }
            }",
        "class Foo {
            constructor() {
                this.bar = 1;
            }}",
        "class Foo {
            constructor() {
                this.bar = 1;
            }
            static}",
        "class Foo {
            constructor() {
                this.bar = 1;
            }
            static// comment;
            }",
        r#"class MyError extends Error {
                constructor(message: string) {
                    this.name = "MyError";
                }
            }"#,
        r#"class MyError extends Error {
                name: string;
                constructor(message: string) {
                    this.name = "MyError";
                }
            }"#,
        "class Slider {
  constructor() {
    this.value = 5;
  }
  set value(next) {
    this.width = `${next}%`;
  }
}",
        "class Foo {
  get bar() { return 1; }
  constructor() {
    this.bar = 1;
  }
}",
        "class Foo {
  bar() {}
  constructor() {
    this.bar = 1;
  }
}",
        "class Foo {
  static #bar = 0;
  constructor() {
    this.#bar = 1;
  }
}",
        "class Foo {
  /**
   * Creates a plane.
   * @param {Vector3} normal
   */
  constructor(normal) {
    this.isPlane = true;
    this.normal = normal;
  }
}",
        "class Foo {
  constructor(normal) {
    /** Used for type testing. */
    this.isPlane = true;
    this.normal = normal;
  }
}",
    ];

    let fix = vec![
        (
            "class Foo { constructor() { this.bar = 1; } }",
            "class Foo { constructor() {  } \n bar = 1;\n}",
            None,
        ),
        (
            "class Foo {\n  /**\n   * Creates a plane.\n   */\n  constructor(normal) {\n    this.isPlane = true;\n    this.normal = normal;\n  }\n}",
            "class Foo {\n  /**\n   * Creates a plane.\n   */\n  constructor(normal) {\n    \n    this.normal = normal;\n  }\n  isPlane = true;\n}",
            None,
        ),
        (
            "class Foo { bar; constructor() { this.bar = 1; } }",
            "class Foo { bar = 1; constructor() {  } }",
            None,
        ),
        (
            "class Foo { closed: boolean; constructor() { this.closed = false; } }",
            "class Foo { closed: boolean = false; constructor() {  } }",
            None,
        ),
    ];

    Tester::new(PreferClassFields::NAME, PreferClassFields::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
