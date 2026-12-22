//! Visitor which transforms deserializer code to create AST nodes as instances of `AstNode` class.
//! Used for deserializers which have a `loc` field on AST nodes.

use std::mem;

use oxc_allocator::{Allocator, ArenaBox, ArenaVec, GetAllocator, ReplaceWith};
use oxc_ast::{ast::*, builder::DummyAstBuilder};
use oxc_ast_visit::{VisitMut, walk_mut};
use oxc_span::SPAN;
use oxc_str::{Ident, format_ident, static_ident};
use oxc_syntax::scope::ScopeFlags;

/// Visitor that instantiates AST node objects with `new AstNode(type)`.
/// `AstNode` caches `loc` in a private `#loc` field without post-creation V8 Map transitions
/// or 4-slot `Object.create` overflow.
///
/// AST node objects are object literals with `type` as first property and a `range` field.
/// Other objects (e.g. `NameSpan`) are left as plain object literals.
///
/// Each object literal is replaced with a sequence expression which instantiates `AstNode`
/// and assigns its remaining properties in order, using a temp var:
///
/// ```js
/// // Object literal
/// { type: 'X', foo, ...(RANGE && { range: [start, end] }) }
/// // Replaced with
/// (node$0 = new AstNode('X'), node$0.foo = foo,
///   RANGE && (node$0.range = [start, end]), node$0)
/// ```
///
/// The sequence expression evaluates property values in the same order as the object literal does,
/// and produces an object with the same own properties in the same order with the same attributes.
///
/// Getters are defined with `Object.defineProperty`, with the same attributes as a getter in an object literal
/// (enumerable, configurable).
///
/// Temp vars are declared at the start of each function. Each level of nested object literals uses
/// a separate temp var (`node$0`, `node$1`, ...).
///
/// Works on AST pre-minification.
pub(super) struct LocFieldAdder<'a> {
    ast: DummyAstBuilder<'a>,
    /// Nesting depth of object literals being converted
    depth: usize,
    /// Number of temp vars required in current function. `None` if not in a function.
    temp_count: Option<usize>,
}

impl<'a> LocFieldAdder<'a> {
    pub fn new(allocator: &'a Allocator) -> Self {
        Self { ast: DummyAstBuilder::new(allocator), depth: 0, temp_count: None }
    }
}

impl<'a> VisitMut<'a> for LocFieldAdder<'a> {
    fn visit_function(&mut self, func: &mut Function<'a>, flags: ScopeFlags) {
        let outer = self.enter_function();
        walk_mut::walk_function(self, func, flags);
        if let Some(decl) = self.exit_function(outer) {
            func.body.as_mut().unwrap().statements.insert(0, decl);
        }
    }

    fn visit_arrow_function_expression(&mut self, func: &mut ArrowFunctionExpression<'a>) {
        let outer = self.enter_function();
        walk_mut::walk_arrow_function_expression(self, func);
        if let Some(decl) = self.exit_function(outer) {
            if let ArrowFunctionBody::FunctionBody(body) = &mut func.body {
                body.statements.insert(0, decl);
            } else {
                // Convert expression body to block body, to make room for temp vars declaration.
                // `() => expr` -> `() => { var node$0; return expr; }`.
                func.body.replace_with(|body| {
                    let ret = Statement::new_return_statement(
                        SPAN,
                        Some(body.into_expression()),
                        &self.ast,
                    );
                    ArrowFunctionBody::new_function_body(
                        SPAN,
                        [],
                        ArenaVec::from_array_in([decl, ret], &self.ast),
                        &self.ast,
                    )
                });
            }
        }
    }

    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        let Expression::ObjectExpression(obj_expr) = expr else {
            walk_mut::walk_expression(self, expr);
            return;
        };
        if !Self::is_ast_node(obj_expr) {
            walk_mut::walk_expression(self, expr);
            return;
        }

        // Convert any nested object literals first, using the next temp var
        let temp_count =
            self.temp_count.as_mut().expect("Object literal with `range` field outside function");
        let index = self.depth;
        *temp_count = (*temp_count).max(index + 1);
        self.depth += 1;
        walk_mut::walk_expression(self, expr);
        self.depth -= 1;

        let temp = self.temp_name(index);
        expr.replace_with(|expr| {
            let Expression::ObjectExpression(obj_expr) = expr else { unreachable!() };
            self.create_node(obj_expr.unbox(), temp)
        });
    }

    fn visit_binding_identifier(&mut self, ident: &mut BindingIdentifier<'a>) {
        assert!(!ident.name.starts_with("node$"), "`{}` clashes with temp vars", ident.name);
    }
}

impl<'a> LocFieldAdder<'a> {
    /// Start visiting a function.
    ///
    /// Returns state of the enclosing function, to pass to [`exit_function`].
    ///
    /// [`exit_function`]: Self::exit_function
    fn enter_function(&mut self) -> (usize, Option<usize>) {
        let depth = mem::take(&mut self.depth);
        let temp_count = self.temp_count.replace(0);
        (depth, temp_count)
    }

    /// Finish visiting a function, and restore state of the enclosing function.
    ///
    /// Returns declaration of the temp vars which the function needs (`var node$0, node$1;`),
    /// to insert at start of the function's body, or `None` if it doesn't need any.
    fn exit_function(&mut self, outer: (usize, Option<usize>)) -> Option<Statement<'a>> {
        let count = self.temp_count.unwrap();
        (self.depth, self.temp_count) = outer;
        if count == 0 {
            return None;
        }

        let declarations = ArenaVec::from_iter_in(
            (0..count).map(|index| {
                VariableDeclarator::new(
                    SPAN,
                    BindingPattern::new_binding_identifier(SPAN, self.temp_name(index), &self.ast),
                    None,
                    None,
                    false,
                    &self.ast,
                )
            }),
            &self.ast,
        );
        Some(Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Var,
            declarations,
            false,
            &self.ast,
        ))
    }

    /// Get name of temp var for object literals at nesting depth `index`.
    fn temp_name(&self, index: usize) -> Ident<'a> {
        // In practice, nested object literals don't occur, so `index` is always 0.
        // Use a static `Ident` for that case, with hash calculated at compile time.
        if index == 0 {
            static_ident!("node$0")
        } else {
            format_ident!(self.ast.allocator(), "node${index}")
        }
    }

    /// Check if object literal is an AST node object.
    ///
    /// AST node objects have `type` as first property, and a `range` field
    /// (`...(RANGE && { range: [start, end] })`).
    fn is_ast_node(obj_expr: &ObjectExpression<'a>) -> bool {
        // Check first field is `type`
        if !matches!(
            obj_expr.properties.first(),
            Some(ObjectPropertyKind::ObjectProperty(prop))
                if matches!(&prop.key, PropertyKey::StaticIdentifier(id) if id.name == "type")
        ) {
            return false;
        }

        // Check has range field
        obj_expr.properties[1..].iter().any(|prop| {
            if let ObjectPropertyKind::SpreadProperty(spread) = prop
                && let Expression::ParenthesizedExpression(paren_expr) = &spread.argument
                && let Expression::LogicalExpression(logical_expr) = &paren_expr.expression
                && logical_expr.operator == LogicalOperator::And
                && let Expression::Identifier(ident) = &logical_expr.left
                && ident.name == "RANGE"
            {
                true
            } else {
                false
            }
        })
    }

    /// Create sequence expression which instantiates `new AstNode(type)`
    /// and assigns remaining properties of `obj_expr` to it, using temp var `temp`.
    ///
    /// `obj_expr` must be an AST node object (see [`Self::is_ast_node`]).
    fn create_node(&self, obj_expr: ObjectExpression<'a>, temp: Ident<'a>) -> Expression<'a> {
        let mut exprs = ArenaVec::new_in(&self.ast);

        // `new AstNode(type)`
        let mut props = obj_expr.properties.into_iter();
        let Some(ObjectPropertyKind::ObjectProperty(type_prop)) = props.next() else {
            unreachable!()
        };
        let type_arg = Argument::from(type_prop.unbox().value);
        let init_node = Expression::new_new_expression(
            SPAN,
            Expression::new_identifier(SPAN, "AstNode", &self.ast),
            None,
            ArenaVec::from_iter_in([type_arg], &self.ast),
            &self.ast,
        );

        let target = AssignmentTarget::new_assignment_target_identifier(SPAN, temp, &self.ast);
        exprs.push(Expression::new_assignment_expression(
            SPAN,
            AssignmentOperator::Assign,
            target,
            init_node,
            &self.ast,
        ));

        for prop in props {
            match prop {
                ObjectPropertyKind::SpreadProperty(spread) => {
                    // `...(cond && { a, b })` -> `cond && (node$0.a = a, node$0.b = b)`
                    let Expression::LogicalExpression(logical_expr) =
                        spread.unbox().argument.into_inner_expression()
                    else {
                        panic!("Unsupported spread in object literal");
                    };
                    let LogicalExpression { left, operator, right, .. } = logical_expr.unbox();
                    let Expression::ObjectExpression(obj_expr) = right.into_inner_expression()
                    else {
                        panic!("Unsupported spread in object literal");
                    };
                    assert!(
                        operator == LogicalOperator::And,
                        "Unsupported spread in object literal"
                    );

                    let mut assignments = ArenaVec::new_in(&self.ast);
                    for prop in obj_expr.unbox().properties {
                        assert!(!prop.is_spread(), "Unsupported spread in object literal");
                        assignments.push(self.define(prop, temp));
                    }
                    let right = if assignments.len() == 1 {
                        assignments.pop().unwrap()
                    } else {
                        Expression::new_sequence_expression(SPAN, assignments, &self.ast)
                    };
                    exprs.push(Expression::new_logical_expression(
                        SPAN,
                        left,
                        LogicalOperator::And,
                        right,
                        &self.ast,
                    ));
                }
                prop => exprs.push(self.define(prop, temp)),
            }
        }

        exprs.push(Expression::new_identifier(SPAN, temp, &self.ast));
        Expression::new_sequence_expression(SPAN, exprs, &self.ast)
    }

    /// Create expression which defines property `prop` on temp var `temp`.
    ///
    /// * `foo: value` -> `node$0.foo = value`
    /// * `get foo() {}` ->
    ///   `Object.defineProperty(node$0, 'foo', { get() {}, enumerable: true, configurable: true })`
    fn define(&self, prop: ObjectPropertyKind<'a>, temp: Ident<'a>) -> Expression<'a> {
        match prop {
            ObjectPropertyKind::ObjectProperty(prop) => {
                let ObjectProperty { key, value, .. } = prop.unbox();
                let key = Self::define_key(key);
                let target = AssignmentTarget::new_static_member_expression(
                    SPAN,
                    Expression::new_identifier(SPAN, temp, &self.ast),
                    key.unbox(),
                    false,
                    &self.ast,
                );
                Expression::new_assignment_expression(
                    SPAN,
                    AssignmentOperator::Assign,
                    target,
                    value,
                    &self.ast,
                )
            }
            ObjectPropertyKind::MethodProperty(prop) => {
                let ObjectMethodProperty { kind, key, value, .. } = prop.unbox();
                match kind {
                    ObjectMethodKind::Get => {}
                    ObjectMethodKind::Method => panic!("Unsupported property in object literal"),
                    ObjectMethodKind::Set => panic!("Unsupported setter in object literal"),
                }
                let key_name = Self::define_key(key).name.as_str();

                // Same attributes as a getter in an object literal
                let descriptor_prop = |name, value| {
                    ObjectPropertyKind::new_object_property(
                        SPAN,
                        PropertyKey::new_static_identifier(SPAN, name, &self.ast),
                        value,
                        false,
                        &self.ast,
                    )
                };
                let descriptor = Expression::new_object_expression(
                    SPAN,
                    ArenaVec::from_iter_in(
                        [
                            ObjectPropertyKind::new_method_property(
                                SPAN,
                                ObjectMethodKind::Method,
                                PropertyKey::new_static_identifier(SPAN, "get", &self.ast),
                                value,
                                &self.ast,
                            ),
                            descriptor_prop(
                                "enumerable",
                                Expression::new_boolean_literal(SPAN, true, &self.ast),
                            ),
                            descriptor_prop(
                                "configurable",
                                Expression::new_boolean_literal(SPAN, true, &self.ast),
                            ),
                        ],
                        &self.ast,
                    ),
                    &self.ast,
                );
                let define_property = Expression::new_static_member_expression(
                    SPAN,
                    Expression::new_identifier(SPAN, "Object", &self.ast),
                    IdentifierName::new(SPAN, "defineProperty", &self.ast),
                    false,
                    &self.ast,
                );
                let args = [
                    Argument::from(Expression::new_identifier(SPAN, temp, &self.ast)),
                    Argument::from(Expression::new_string_literal(SPAN, key_name, None, &self.ast)),
                    Argument::from(descriptor),
                ];
                Expression::new_call_expression(
                    SPAN,
                    define_property,
                    None,
                    ArenaVec::from_iter_in(args, &self.ast),
                    false,
                    &self.ast,
                )
            }
            ObjectPropertyKind::SpreadProperty(_) => {
                panic!("Unsupported spread in object literal")
            }
        }
    }

    fn define_key(key: PropertyKey<'a>) -> ArenaBox<'a, IdentifierName<'a>> {
        let PropertyKey::StaticIdentifier(key) = key else {
            panic!("Unsupported property in object literal");
        };
        let key_name = key.name.as_str();
        // Assigning these would hit a getter / setter on prototype chain, instead of defining a property
        assert!(!matches!(key_name, "loc" | "__proto__"), "Unsupported property `{key_name}`");
        key
    }
}
