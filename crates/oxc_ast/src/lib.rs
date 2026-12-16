//! # Oxc AST (Abstract Syntax Tree) Nodes
//!
//! Supports JavaScript, TypeScript and JSX.
//!
//! ## Types
//!
//! AST types are similar to [estree] and [typescript-eslint]'s definition, with a few notable exceptions:
//!
//! * `Identifier` is replaced with explicit [`BindingIdentifier`], [`IdentifierReference`],
//!   [`IdentifierName`], per ECMAScript Specification.
//! * `AssignmentExpression`.`left` `Pattern` is replaced with [`AssignmentTarget`].
//! * `Literal` is replaced with [`BooleanLiteral`], [`NumericLiteral`], [`StringLiteral`] etc.
//!
//! Field order of types follows "Evaluation order" defined by [ECMAScript spec].
//! For TypeScript types, we follow how field order is defined in [tsc].
//!
//! Oxc's visitors ([`Visit`], [`VisitMut`], [`Traverse`]) visit AST node fields in same order
//! as they are defined in the types here.
//!
//! ## Parsing
//!
//! You can obtain an AST by parsing source code with a [`Source`] from [`oxc_parser`].
//!
//! ## Cargo Features
//! * `"serialize"` enables support for serialization to ESTree JSON
//!
//! [`BindingIdentifier`]: ast::BindingIdentifier
//! [`IdentifierReference`]: ast::IdentifierReference
//! [`IdentifierName`]: ast::IdentifierName
//! [`AssignmentTarget`]: ast::AssignmentTarget
//! [`BooleanLiteral`]: ast::BooleanLiteral
//! [`NumericLiteral`]: ast::NumericLiteral
//! [`StringLiteral`]: ast::StringLiteral
//! [`oxc_parser`]: <https://docs.rs/oxc_parser>
//! [`Source`]: <https://docs.rs/oxc_parser/latest/oxc_parser/struct.Source.html>
//! [estree]: <https://github.com/estree/estree>
//! [typescript-eslint]: <https://github.com/typescript-eslint/typescript-eslint/tree/v8.9.0/packages/ast-spec>
//! [ECMAScript spec]: <https://tc39.es/ecma262/>
//! [tsc]: <https://github.com/microsoft/TypeScript>
//! [`Traverse`]: <https://github.com/oxc-project/oxc/tree/main/crates/oxc_traverse>
//! [`Visit`]: <http://docs.rs/oxc_ast_visit>
//! [`VisitMut`]: <http://docs.rs/oxc_ast_visit>

pub mod ast;
mod ast_impl;
mod ast_kind_impl;
pub mod builder;
pub mod precedence;
mod static_property_name;
mod trivia;
pub use static_property_name::StaticPropertyName;

#[cfg(feature = "serialize")]
mod serialize;

mod generated {
    pub mod ast_kind;

    #[cfg(debug_assertions)]
    mod assert_layouts;
    mod ast_builder;
    mod derive_clone_in;
    mod derive_content_eq;
    mod derive_dummy;
    #[cfg(feature = "serialize")]
    mod derive_estree;
    mod derive_get_address;
    mod derive_get_node_id;
    mod derive_get_span;
    mod derive_get_span_mut;
    mod derive_replace_with;
    mod derive_take_in;
    mod derive_unstable_address;
    mod get_id;
    pub mod inherit_variants;
}
pub use generated::ast_kind;

pub use ast::comment::{Comment, CommentContent, CommentKind, CommentPlacement, CommentPosition};
pub use ast_kind::{AstKind, AstType};
pub use ast_kind_impl::{FunctionKind, MemberExpressionKind, ModuleDeclarationKind};
pub use trivia::{
    CommentsRange, comments_range, get_comment_at, has_comments_between, is_inside_comment,
};

// After experimenting with two types of boxed enum variants:
//   1.
//   ```
//      enum Expression {
//          Variant(Box<Struct>)
//      }
//      struct Struct {
//          expression: Expression
//      }
//   ```
//   2.
//   ```
//      enum Expression {
//          Variant(Struct)
//      }
//      struct Struct {
//          expression: Box<Expression>
//      }
//   ```
//  I have concluded that the first options is more performant and more ergonomic to use.
//  The following test make sure all enum variants are boxed, resulting 16 bytes for each enum.
//  Read `https://nnethercote.github.io/perf-book/type-sizes.html` for more details.
#[cfg(target_pointer_width = "64")]
#[test]
fn size_asserts() {
    use crate::ast;

    assert_eq!(size_of::<ast::Statement>(), 16);
    assert_eq!(size_of::<ast::Expression>(), 16);
    assert_eq!(size_of::<ast::Declaration>(), 16);
    assert_eq!(size_of::<ast::BindingPattern>(), 16);
    assert_eq!(size_of::<ast::ModuleDeclaration>(), 16);
    assert_eq!(size_of::<ast::ClassElement>(), 16);
    assert_eq!(size_of::<ast::ExportDefaultDeclarationKind>(), 16);
    assert_eq!(size_of::<ast::AssignmentTargetPattern>(), 16);
    assert_eq!(size_of::<ast::AssignmentTargetMaybeDefault>(), 16);
    assert_eq!(size_of::<ast::AssignmentTargetProperty>(), 16);
    assert_eq!(size_of::<ast::TSLiteral>(), 16);
    assert_eq!(size_of::<ast::TSType>(), 16);
}

#[test]
fn lifetime_variance() {
    use crate::ast;

    fn _assert_program_variant_lifetime<'a: 'b, 'b>(program: ast::Program<'a>) -> ast::Program<'b> {
        program
    }
}

#[test]
fn program_next_node_id() {
    use oxc_allocator::{Allocator, CloneIn};
    use oxc_span::{SPAN, SourceType};
    use oxc_syntax::node::NodeId;

    use crate::{
        ast::{IdentifierName, Program},
        builder::DummyAstBuilder,
    };

    let alloc1 = Allocator::default();
    let alloc2 = Allocator::default();
    let builder = DummyAstBuilder::new(&alloc1);
    let ident = IdentifierName::new(SPAN, "x", &builder);
    assert_eq!(ident.node_id.get(), NodeId::DUMMY);
    let program = Program::new(SPAN, SourceType::mjs(), "", [], None, [], [], &builder);

    assert_eq!(program.node_id.get(), NodeId::ROOT);
    assert_eq!(program.next_node_id.get(), 1);
    assert_eq!(program.next_node_id.next_id(), NodeId::new(1));
    assert_eq!(program.next_node_id.get(), 2);

    let cloned = program.clone_in(&alloc2);
    assert_eq!(cloned.next_node_id.get(), 1);

    let cloned_with_ids = program.clone_in_with_semantic_ids(&alloc2);
    assert_eq!(cloned_with_ids.next_node_id.get(), 2);
    assert_eq!(cloned_with_ids.next_node_id.next_id(), NodeId::new(2));
    assert_eq!(program.next_node_id.get(), 2);
}

#[test]
fn program_continues_builder_node_ids() {
    use oxc_allocator::Allocator;
    use oxc_span::{SPAN, SourceType};
    use oxc_syntax::{node::NodeId, scope::ScopeId};

    use crate::{
        ast::{Expression, Program, Statement},
        builder::AstBuilder,
    };

    fn statement<'a>(ast: &AstBuilder<'a>) -> Statement<'a> {
        Statement::new_expression_statement(SPAN, Expression::new_null_literal(SPAN, ast), ast)
    }

    let allocator = Allocator::default();
    for with_scope in [false, true] {
        let builder = AstBuilder::new_fresh(&allocator);
        let body = [statement(&builder)];
        let mut program = if with_scope {
            Program::new_with_scope_id(
                SPAN,
                SourceType::mjs(),
                "",
                [],
                None,
                [],
                body,
                ScopeId::new(0),
                &builder,
            )
        } else {
            Program::new(SPAN, SourceType::mjs(), "", [], None, [], body, &builder)
        };
        assert_eq!(program.next_node_id.get(), 3);
        let ast = AstBuilder::from_program(&allocator, &program);
        program.body.push(statement(&ast));
        let Statement::ExpressionStatement(stmt) = &program.body[1] else { unreachable!() };
        assert_eq!(stmt.expression.node_id(), NodeId::new(3));
        assert_eq!(stmt.node_id.get(), NodeId::new(4));
        assert_eq!(program.next_node_id.get(), 5);
        assert_eq!(builder.counter().get(), 3);
    }
}

#[test]
fn ast_builder_allocates_node_ids() {
    use oxc_allocator::Allocator;
    use oxc_span::{SPAN, SourceType};
    use oxc_syntax::node::NodeId;

    use crate::{
        ast::{Expression, IdentifierName, Program, Statement},
        builder::{AstBuilder, DummyAstBuilder},
    };

    let allocator = Allocator::default();
    let mut program = Program::new(
        SPAN,
        SourceType::mjs(),
        "",
        [],
        None,
        [],
        [],
        &DummyAstBuilder::new(&allocator),
    );
    program.next_node_id.set(5);

    // `from_program` copies the arena-backed counter and does not keep `program` borrowed.
    let ast = AstBuilder::from_program(&allocator, &program);
    let expr = Expression::new_identifier(SPAN, "a", &ast);
    let stmt = Statement::new_expression_statement(SPAN, expr, &ast);
    program.body.push(stmt);

    assert_eq!(program.next_node_id.get(), 7);
    let Statement::ExpressionStatement(stmt) = &program.body[0] else { unreachable!() };
    assert_eq!(stmt.node_id.get(), NodeId::new(6));
    assert_eq!(stmt.expression.node_id(), NodeId::new(5));

    // `from_counter` shares the same counter across builders.
    let alias = AstBuilder::from_counter(&allocator, ast.counter());
    let ident = IdentifierName::new(SPAN, "b", &alias);
    assert_eq!(ident.node_id.get(), NodeId::new(7));
    assert_eq!(program.next_node_id.get(), 8);

    // `new_fresh` starts at 1, and `set_counter` retargets it.
    let mut fresh = AstBuilder::new_fresh(&allocator);
    assert_eq!(IdentifierName::new(SPAN, "c", &fresh).node_id.get(), NodeId::new(1));
    fresh.set_counter(program.next_node_id);
    assert_eq!(IdentifierName::new(SPAN, "d", &fresh).node_id.get(), NodeId::new(8));
    assert_eq!(program.next_node_id.get(), 9);
}
