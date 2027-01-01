pub mod accessor;
mod legacy;
mod options;
pub mod standard;

use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_diagnostics::OxcDiagnostic;
use oxc_traverse::{Ancestor, Traverse};

use crate::{context::TraverseCtx, state::TransformState};

use legacy::LegacyDecorator;
pub use options::{DecoratorMode, DecoratorOptions};

pub struct Decorator<'a> {
    mode: DecoratorMode,

    // Plugins
    legacy_decorator: LegacyDecorator<'a>,
}

impl Decorator<'_> {
    pub fn new(options: DecoratorOptions, mode: DecoratorMode) -> Self {
        Self { legacy_decorator: LegacyDecorator::new(options), mode }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for Decorator<'a> {
    #[inline]
    fn exit_program(
        &mut self,
        node: &mut Program<'a>,
        ctx: &mut oxc_traverse::TraverseCtx<'a, TransformState<'a>>,
    ) {
        if self.mode.is_legacy() {
            self.legacy_decorator.exit_program(node, ctx);
        }
    }

    #[inline]
    fn enter_statements(
        &mut self,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.mode.is_legacy() {
            self.legacy_decorator.enter_statements(stmts, ctx);
        }
    }

    #[inline]
    fn exit_statement(&mut self, stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.mode.is_legacy() {
            self.legacy_decorator.exit_statement(stmt, ctx);
        }
    }

    #[inline]
    fn enter_class(&mut self, node: &mut Class<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.mode.is_legacy() {
            self.legacy_decorator.enter_class(node, ctx);
        }
    }

    #[inline]
    fn exit_class(&mut self, node: &mut Class<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.mode.is_legacy() {
            self.legacy_decorator.exit_class(node, ctx);
        }
    }

    #[inline]
    fn enter_method_definition(
        &mut self,
        node: &mut MethodDefinition<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.mode.is_legacy() {
            self.legacy_decorator.enter_method_definition(node, ctx);
        }
    }

    #[inline]
    fn exit_method_definition(
        &mut self,
        node: &mut MethodDefinition<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.mode.is_legacy() {
            self.legacy_decorator.exit_method_definition(node, ctx);
        }
    }

    #[inline]
    fn enter_accessor_property(
        &mut self,
        node: &mut AccessorProperty<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.mode.is_legacy() {
            self.legacy_decorator.enter_accessor_property(node, ctx);
        }
    }

    #[inline]
    fn exit_accessor_property(
        &mut self,
        node: &mut AccessorProperty<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.mode.is_legacy() {
            self.legacy_decorator.exit_accessor_property(node, ctx);
        }
    }

    #[inline]
    fn enter_property_definition(
        &mut self,
        node: &mut PropertyDefinition<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.mode.is_legacy() {
            self.legacy_decorator.enter_property_definition(node, ctx);
        }
    }

    #[inline]
    fn exit_property_definition(
        &mut self,
        node: &mut PropertyDefinition<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.mode.is_legacy() {
            self.legacy_decorator.exit_property_definition(node, ctx);
        }
    }

    #[inline]
    fn enter_decorator(
        &mut self,
        node: &mut oxc_ast::ast::Decorator<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.mode.is_legacy() {
            self.legacy_decorator.enter_decorator(node, ctx);
        } else {
            Self::report_parameter_decorator(node, ctx);
        }
    }
}

/// Whether the decorator being visited decorates a function parameter.
fn is_parameter_decorator(ctx: &TraverseCtx<'_>) -> bool {
    matches!(
        ctx.parent(),
        Ancestor::FormalParameterDecorators(_) | Ancestor::FormalParameterRestDecorators(_)
    )
}

impl<'a> Decorator<'a> {
    /// Standard decorators cannot decorate parameters, so report the error that TypeScript
    /// reports as TS1206 in every non-legacy mode, whether or not decorators are lowered.
    ///
    /// The parser reports this for JavaScript files, and for parameters of other functions in
    /// TypeScript files. It cannot for class methods and constructors in TypeScript files,
    /// because parameter decorators are valid there with `experimentalDecorators` (legacy mode).
    fn report_parameter_decorator(
        decorator: &oxc_ast::ast::Decorator<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if !ctx.state.source_type.is_typescript() {
            return;
        }
        // Decorator -> `FormalParameter(Rest)` -> `FormalParameters` -> `Function` -> `MethodDefinition`
        if is_parameter_decorator(ctx)
            && matches!(ctx.ancestor(3), Ancestor::MethodDefinitionValue(_))
        {
            ctx.state.error(
                OxcDiagnostic::error("Decorators are not valid here.")
                    .with_help("Parameter decorators require `experimentalDecorators` (legacy decorators).")
                    .with_label(decorator.span),
            );
        }
    }

    #[inline]
    pub fn exit_class_at_end(&mut self, class: &mut Class<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.mode.is_legacy() {
            self.legacy_decorator.exit_class_at_end(class, ctx);
        }
    }
}
