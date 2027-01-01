use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_span::SPAN;
use oxc_str::Ident;
use oxc_traverse::BoundIdentifier;

use crate::{
    common::helper_loader::{Helper, helper_call},
    context::TraverseCtx,
    state::LoweredConstructorInitsLocation,
};

use super::TypeScript;

impl<'a> TypeScript<'a> {
    /// Transform parameter properties in a constructor whose class's fields are lowered by
    /// `class-properties`.
    ///
    /// Matches `tsc` 7.x ordering and semantics relative to the initializers `class-properties`
    /// already inserted into the constructor:
    /// - Assignment semantics (`set_public_class_fields` or `class-properties` `loose`):
    ///   insert `this.x = x` after private methods / `addInitializer` callbacks, before other fields.
    /// - Define semantics, target below ES2022 (`ClassTransform::ClassProperties`):
    ///   insert `_defineProperty(this, "x", x)` after private methods / `addInitializer` callbacks,
    ///   before other fields.
    /// - Define semantics, target ES2022+ (`ClassTransform::StandardDecorators`):
    ///   the uninitialized field declaration was added on class entry and lowered before other
    ///   fields; insert `this.x = x` after all lowered field initializers.
    pub(super) fn transform_lowered_class_constructor(
        &self,
        constructor: &mut MethodDefinition<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if !constructor.kind.is_constructor() || constructor.value.body.is_none() {
            return;
        }

        let inits = ctx.state.take_lowered_constructor_inits(constructor.value.scope_id());
        let params = &constructor.value.params.items;
        if !params.iter().any(FormalParameter::has_modifier) {
            return;
        }

        let class_transform = ctx.state.class_transform;
        let use_set = self.uses_set_for_lowered_fields(class_transform);
        let declare_then_assign = self.declares_lowered_parameter_properties(class_transform);
        let use_define_property = !use_set && !declare_then_assign;

        let exprs = if use_define_property {
            Self::convert_constructor_params_define_exprs(params, ctx).collect::<Vec<_>>()
        } else {
            Self::convert_constructor_params_exprs(params, ctx).collect::<Vec<_>>()
        };

        let constructor_body_statements = &mut constructor.value.body.as_mut().unwrap().statements;
        if let Some(inits) = inits {
            let insert_position =
                if declare_then_assign { inits.after_all_inits } else { inits.after_method_inits };
            match inits.location {
                LoweredConstructorInitsLocation::ConstructorBody => {
                    let ast = &ctx.ast;
                    let statements = exprs
                        .into_iter()
                        .map(|expr| Statement::new_expression_statement(SPAN, expr, ast));
                    constructor_body_statements
                        .splice(insert_position..insert_position, statements);
                }
                LoweredConstructorInitsLocation::SuperFnInsideConstructor => {
                    let Statement::VariableDeclaration(var_decl) =
                        &mut constructor_body_statements[0]
                    else {
                        unreachable!(
                            "SuperFnInsideConstructor inserts `var _super = ...` at index 0"
                        );
                    };
                    let Some(Expression::ArrowFunctionExpression(arrow)) =
                        &mut var_decl.declarations[0].init
                    else {
                        unreachable!("SuperFnInsideConstructor initializes `_super` as arrow fn");
                    };
                    let ArrowFunctionBody::SequenceExpression(seq) = &mut arrow.body else {
                        unreachable!(
                            "SuperFnInsideConstructor arrow body is a sequence expression"
                        );
                    };
                    seq.expressions.splice(insert_position..insert_position, exprs);
                }
            }
        } else {
            // No initializers were inserted into the constructor body or an in-constructor `_super`
            // helper (either the class had no lowered instance initializers, or `super()` appeared
            // in constructor params and `_super` was emitted outside the constructor's scope).
            let insert_position = Self::get_super_call_position(constructor_body_statements);
            let ast = &ctx.ast;
            let statements =
                exprs.into_iter().map(|expr| Statement::new_expression_statement(SPAN, expr, ast));
            constructor_body_statements.splice(insert_position..insert_position, statements);
        }
    }

    /// Convert constructor parameter properties to `_defineProperty(this, "x", x)` expressions.
    fn convert_constructor_params_define_exprs(
        params: &ArenaVec<'a, FormalParameter<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> impl Iterator<Item = Expression<'a>> {
        let source_text = ctx.state.source_text;
        params
            .iter()
            .filter(|param| param.has_modifier())
            .filter_map(|param| param.pattern.get_binding_identifier())
            .map(|id| {
                // `id.name` may have been renamed during scope/clash renaming, whereas the
                // emitted property key must preserve the original source identifier name.
                let prop_name = Ident::from(id.span.source_text(source_text));
                let this = Expression::new_this_expression(SPAN, ctx);
                let key = Expression::new_string_literal(id.span, prop_name, None, ctx);
                let value = BoundIdentifier::from_binding_ident(id).create_read_expression(ctx);
                let arguments = ArenaVec::from_array_in(
                    [Argument::from(this), Argument::from(key), Argument::from(value)],
                    ctx,
                );
                let mut call = helper_call(Helper::DefineProperty, arguments, ctx);
                call.span = id.span;
                Expression::CallExpression(call)
            })
    }
}
