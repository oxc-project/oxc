use oxc_ast::{
    AstKind,
    ast::{
        ArrowFunctionExpression, BindingPattern, Expression, Function, FunctionBody,
        IdentifierReference, PropertyDefinition, StaticBlock, Super, ThisExpression,
        VariableDeclarationKind,
    },
};
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_semantic::ScopeFlags;
use oxc_span::Span;

use crate::{
    ast_util::{get_declaration_from_reference_id, variable_declaration_kind},
    context::LintContext,
};

/// Checks whether a function body contains a `this` expression without traversing into nested
/// functions.
pub fn function_body_contains_this(body: &FunctionBody) -> bool {
    let mut finder = ThisExpressionFinder::new();
    finder.visit_function_body(body);
    !finder.spans.is_empty()
}

/// Finds `this` expressions without traversing into nested functions.
///
/// With [`Self::include_super`], `super` is reported as well.
pub struct ThisExpressionFinder {
    spans: Vec<Span>,
    include_super: bool,
    skip_static_blocks: bool,
    skip_property_definition_values: bool,
    skip_arrow_functions: bool,
}

impl ThisExpressionFinder {
    pub fn new() -> Self {
        Self {
            spans: Vec::new(),
            include_super: false,
            skip_static_blocks: false,
            skip_property_definition_values: false,
            skip_arrow_functions: false,
        }
    }

    /// Also report `super` expressions.
    pub fn include_super(mut self) -> Self {
        self.include_super = true;
        self
    }

    pub fn skip_static_blocks(mut self) -> Self {
        self.skip_static_blocks = true;
        self
    }

    pub fn skip_property_definition_values(mut self) -> Self {
        self.skip_property_definition_values = true;
        self
    }

    /// Don't traverse into nested arrow functions.
    pub fn skip_arrow_functions(mut self) -> Self {
        self.skip_arrow_functions = true;
        self
    }

    pub fn into_spans(self) -> Vec<Span> {
        self.spans
    }
}

impl<'a> VisitJs<'a> for ThisExpressionFinder {
    // Record every `this` reached; the overrides below decide which subtrees are reached.
    fn visit_this_expression(&mut self, expr: &ThisExpression) {
        self.spans.push(expr.span);
    }

    // `super` is only reported when the caller opts in with `include_super()`.
    fn visit_super(&mut self, it: &Super) {
        if self.include_super {
            self.spans.push(it.span);
        }
    }

    // Nested non-arrow functions bind their own `this` and `super`, so they are not searched.
    fn visit_function(&mut self, _func: &Function<'a>, _flags: ScopeFlags) {}

    // Arrows inherit the enclosing `this`, so they are searched by default.
    // `skip_arrow_functions()` is for rules that attribute `this` to the innermost arrow only
    // (e.g. `func-style`).
    fn visit_arrow_function_expression(&mut self, arrow: &ArrowFunctionExpression<'a>) {
        if !self.skip_arrow_functions {
            walk_js::walk_arrow_function_expression(self, arrow);
        }
    }

    // `this` in a static block refers to the class, not the enclosing function;
    // `skip_static_blocks()` is for callers that only care about the enclosing function's `this`.
    fn visit_static_block(&mut self, block: &StaticBlock<'a>) {
        if !self.skip_static_blocks {
            walk_js::walk_static_block(self, block);
        }
    }

    // `this` in a class field value refers to the instance, not the enclosing function;
    // `skip_property_definition_values()` visits only the key, which is evaluated in the
    // enclosing scope.
    fn visit_property_definition(&mut self, prop: &PropertyDefinition<'a>) {
        if self.skip_property_definition_values {
            self.visit_property_key(&prop.key);
        } else {
            walk_js::walk_property_definition(self, prop);
        }
    }
}

/// Detects `this` aliases like `vm` in `const vm = this`.
/// Strips `Parenthesized`/`TSAs`/`TSNonNull`/`TSSatisfies` wrappers; only `const` bindings with a plain `BindingIdentifier` qualify.
pub fn is_this_alias(ident: &IdentifierReference, ctx: &LintContext<'_>) -> bool {
    get_declaration_from_reference_id(ident.reference_id(), ctx.semantic())
        .and_then(|node| match node.kind() {
            AstKind::VariableDeclarator(var) => Some(var),
            _ => None,
        })
        .filter(|var| {
            variable_declaration_kind(var, ctx.nodes())
                .is_some_and(VariableDeclarationKind::is_const)
                && matches!(&var.id, BindingPattern::BindingIdentifier(_))
        })
        .and_then(|var| var.init.as_ref())
        .is_some_and(|init| matches!(init.get_inner_expression(), Expression::ThisExpression(_)))
}

pub fn is_this_object(expr: &Expression<'_>, ctx: &LintContext<'_>) -> bool {
    match expr.get_inner_expression() {
        Expression::ThisExpression(_) => true,
        Expression::Identifier(ident) => is_this_alias(ident, ctx),
        _ => false,
    }
}
