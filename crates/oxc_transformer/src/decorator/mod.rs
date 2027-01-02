mod accessor;
mod legacy;
mod options;
pub mod standard;

use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_diagnostics::OxcDiagnostic;
use oxc_span::GetSpan;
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
            Self::report_invalid_expression(node, ctx);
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

    /// Report a decorator expression that the standard decorator grammar does not allow, such as
    /// `@a.b().c` (TS1497), in every non-legacy mode.
    ///
    /// The parser reports this for JavaScript files. It cannot for TypeScript files, because
    /// `experimentalDecorators` (legacy mode) code relies on any `LeftHandSideExpression` being
    /// accepted, e.g. `@http.controller('hooks').middleware(M)`.
    fn report_invalid_expression(
        decorator: &oxc_ast::ast::Decorator<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if !ctx.state.source_type.is_typescript() || decorator.span.is_unspanned() {
            return;
        }
        // The parser knows whether the first token after `@` is `(`. Recover that from the source.
        let source_text = ctx.state.source_text;
        let Some(start) = skip_trivia(source_text, decorator.span.start + 1) else { return };
        let is_parenthesized = source_text.as_bytes().get(start as usize) == Some(&b'(');
        let expression = &decorator.expression;
        if let Some(message) = check_decorator_expression(expression, start, is_parenthesized) {
            ctx.state.error(
                OxcDiagnostic::error(message)
                    .with_help("This decorator expression is only valid with `experimentalDecorators` (legacy decorators).")
                    .with_label(expression.span()),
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

/// Checks the TypeScript decorator expression grammar used by standard decorators.
///
/// The parser performs this check for JavaScript. TypeScript needs the transformer to repeat it
/// because the parser must accept the wider expression grammar used by legacy decorators.
fn check_decorator_expression(
    expression: &Expression<'_>,
    start: u32,
    is_parenthesized: bool,
) -> Option<&'static str> {
    const NOT_PARENTHESIZED: &str =
        "Expression must be enclosed in parentheses to be used as a decorator.";
    const ARGUMENTS_OUTSIDE: &str = "Decorator arguments must be moved inside parentheses: use '@(decorator(args))' instead of '@(decorator)(args)'";

    if matches!(expression, Expression::ChainExpression(_)) {
        return None;
    }
    if is_parenthesized {
        // `@(expr)` is valid only when nothing follows the closing `)`.
        let is_parenthesized_head = |expr: &Expression<'_>| {
            matches!(expr, Expression::ParenthesizedExpression(_)) || expr.span().start != start
        };
        return match expression {
            expr if is_parenthesized_head(expr) => None,
            Expression::CallExpression(call) if is_parenthesized_head(&call.callee) => {
                Some(ARGUMENTS_OUTSIDE)
            }
            _ => Some(NOT_PARENTHESIZED),
        };
    }
    let mut expression = without_decorator_ts_wrappers(expression);
    if let Expression::CallExpression(call) = expression {
        expression = &call.callee;
    }
    if is_decorator_member_chain(expression) { None } else { Some(NOT_PARENTHESIZED) }
}

fn is_decorator_member_chain(expression: &Expression<'_>) -> bool {
    match without_decorator_ts_wrappers(expression) {
        Expression::Identifier(_) => true,
        Expression::StaticMemberExpression(member) => is_decorator_member_chain(&member.object),
        Expression::PrivateFieldExpression(field) => is_decorator_member_chain(&field.object),
        _ => false,
    }
}

fn without_decorator_ts_wrappers<'a>(expression: &'a Expression<'a>) -> &'a Expression<'a> {
    let mut expression = expression;
    loop {
        expression = match expression {
            Expression::TSNonNullExpression(expression) => &expression.expression,
            Expression::TSInstantiationExpression(expression) => &expression.expression,
            _ => return expression,
        };
    }
}

/// Returns the position of the first character at or after `pos` that is not whitespace or a
/// comment, or `None` if `pos` is out of bounds.
fn skip_trivia(source_text: &str, pos: u32) -> Option<u32> {
    let mut rest = source_text.get(pos as usize..)?;
    loop {
        let trimmed = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
        rest = if let Some(comment) = trimmed.strip_prefix("//") {
            comment.find(['\n', '\r', '\u{2028}', '\u{2029}']).map_or("", |end| &comment[end..])
        } else if let Some(comment) = trimmed.strip_prefix("/*") {
            comment.find("*/").map_or("", |end| &comment[end + 2..])
        } else {
            #[expect(clippy::cast_possible_truncation)]
            return Some((source_text.len() - trimmed.len()) as u32);
        };
    }
}
