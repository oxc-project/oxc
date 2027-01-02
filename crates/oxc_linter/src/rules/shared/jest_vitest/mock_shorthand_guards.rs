use rustc_hash::FxHashSet;

use oxc_ast::{
    AstKind,
    ast::{
        AccessorProperty, AssignmentExpression, CallExpression, Expression, FormalParameter,
        FormalParameterRest, Function, IdentifierReference, ImportExpression, NewExpression,
        PropertyDefinition, StaticBlock, TaggedTemplateExpression, ThisExpression,
        UpdateExpression,
    },
};
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_semantic::{ReferenceId, ScopeFlags, SymbolId};

use crate::context::LintContext;

pub fn is_mutable(symbol_id: SymbolId, ctx: &LintContext<'_>) -> bool {
    let scoping = ctx.scoping();

    if scoping.symbol_is_mutated(symbol_id) {
        return true;
    }

    let decl_node_id = scoping.symbol_declaration(symbol_id);
    if let AstKind::VariableDeclarator(_) = ctx.nodes().kind(decl_node_id)
        && let AstKind::VariableDeclaration(parent) = ctx.nodes().parent_kind(decl_node_id)
    {
        return !parent.kind.is_const();
    }

    false
}

pub fn contains_call_like_expression(expr: &Expression<'_>) -> bool {
    let mut visitor = CallLikeExpressionVisitor::default();
    visitor.visit_expression(expr);
    visitor.contains_call_like_expression
}

#[derive(Default)]
struct CallLikeExpressionVisitor {
    contains_call_like_expression: bool,
}

impl<'a> VisitJs<'a> for CallLikeExpressionVisitor {
    fn visit_call_expression(&mut self, _it: &CallExpression<'a>) {
        self.contains_call_like_expression = true;
    }

    fn visit_new_expression(&mut self, _it: &NewExpression<'a>) {
        self.contains_call_like_expression = true;
    }

    fn visit_tagged_template_expression(&mut self, _it: &TaggedTemplateExpression<'a>) {
        self.contains_call_like_expression = true;
    }

    fn visit_import_expression(&mut self, _it: &ImportExpression<'a>) {
        self.contains_call_like_expression = true;
    }
}

pub struct IdentifierCollectorVisitor {
    pub references: FxHashSet<ReferenceId>,
    pub has_this_expression: bool,
    pub has_mutation: bool,
    this_binding_depth: u32,
}

impl IdentifierCollectorVisitor {
    pub fn new() -> Self {
        Self {
            references: FxHashSet::default(),
            has_this_expression: false,
            has_mutation: false,
            this_binding_depth: 0,
        }
    }
}

impl<'a> VisitJs<'a> for IdentifierCollectorVisitor {
    fn visit_assignment_expression(&mut self, _expr: &AssignmentExpression<'a>) {
        self.has_mutation = true;
    }

    fn visit_update_expression(&mut self, _expr: &UpdateExpression<'a>) {
        self.has_mutation = true;
    }

    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        self.references.insert(ident.reference_id());
    }

    fn visit_this_expression(&mut self, _this_expr: &ThisExpression) {
        if self.this_binding_depth == 0 {
            self.has_this_expression = true;
        }
    }

    fn visit_function(&mut self, function: &Function<'a>, flags: ScopeFlags) {
        self.this_binding_depth += 1;
        walk_js::walk_function(self, function, flags);
        self.this_binding_depth -= 1;
    }

    fn visit_formal_parameter(&mut self, parameter: &FormalParameter<'a>) {
        if parameter.decorators.is_empty() || self.this_binding_depth == 0 {
            walk_js::walk_formal_parameter(self, parameter);
            return;
        }

        self.this_binding_depth -= 1;
        self.visit_decorators(&parameter.decorators);
        self.this_binding_depth += 1;
        self.visit_binding_pattern(&parameter.pattern);
        if let Some(initializer) = &parameter.initializer {
            self.visit_expression(initializer);
        }
    }

    fn visit_formal_parameter_rest(&mut self, parameter: &FormalParameterRest<'a>) {
        if parameter.decorators.is_empty() || self.this_binding_depth == 0 {
            walk_js::walk_formal_parameter_rest(self, parameter);
            return;
        }

        self.this_binding_depth -= 1;
        self.visit_decorators(&parameter.decorators);
        self.this_binding_depth += 1;
        self.visit_binding_rest_element(&parameter.rest);
    }

    fn visit_property_definition(&mut self, property: &PropertyDefinition<'a>) {
        self.visit_decorators(&property.decorators);
        self.visit_property_key(&property.key);
        if let Some(value) = &property.value {
            self.this_binding_depth += 1;
            self.visit_expression(value);
            self.this_binding_depth -= 1;
        }
    }

    fn visit_accessor_property(&mut self, property: &AccessorProperty<'a>) {
        self.visit_decorators(&property.decorators);
        self.visit_property_key(&property.key);
        if let Some(value) = &property.value {
            self.this_binding_depth += 1;
            self.visit_expression(value);
            self.this_binding_depth -= 1;
        }
    }

    fn visit_static_block(&mut self, block: &StaticBlock<'a>) {
        self.this_binding_depth += 1;
        walk_js::walk_static_block(self, block);
        self.this_binding_depth -= 1;
    }
}
