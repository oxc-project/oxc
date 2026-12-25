//! Fused single-pass AST pre-index for lowering (`IdentifierLocIndex`,
//! `FindContextIdentifiers`, nested function ranges, TS `this`-parameter
//! detection, and per-closure captured context).
//!
//! Combines the previous two separate full-function AST walks
//! (`build_identifier_loc_index` + `find_context_identifiers`) and eliminates
//! the O(file_symbols) `gather_captured_context` scan, the O(file_fns)
//! `validate_ts_this_parameters_within` scan, and all four `AstNodes`
//! reference-walk methods (`reference_node_id`, `capture_root_node`,
//! `node_within`, `containing_function_scopes`).

use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use oxc_ast::{
    ast::{AssignmentTargetMaybeDefault, *},
    match_assignment_target,
};
use oxc_ast_visit::Visit;
use oxc_diagnostics::OxcDiagnostic;
use oxc_syntax::scope::ScopeFlags;

use crate::{
    react_compiler_lowering::{
        FunctionNode,
        identifier_loc_index::{IdentifierLocEntry, IdentifierLocIndex},
    },
    scope::{BindingKind, DeclKind, ScopeId, ScopeResolver, SymbolId},
};

/// Combined output of the single-pass lowering pre-index.
pub struct LoweringIndices {
    pub identifier_spans: IdentifierLocIndex,
    pub context_identifiers: FxHashSet<SymbolId>,
    /// Context identifiers that are written from inside a nested function that
    /// captures them (rather than only inside the binding's own function).
    pub inner_fn_reassigned_identifiers: FxHashSet<SymbolId>,
    /// First non-class-descendant function scope inside the compiled function
    /// (including the root function itself) that declares a TS `this` parameter.
    pub first_ts_this_param_scope: Option<ScopeId>,
}

#[derive(Default)]
struct BindingInfo {
    reassigned: bool,
    reassigned_by_inner_fn: bool,
    referenced_by_inner_fn: bool,
}

struct LoweringIndexVisitor<'s> {
    scope: &'s ScopeResolver<'s>,
    program_scope: ScopeId,
    component_scope: ScopeId,
    index: IdentifierLocIndex,
    /// Active lexical scope stack, initialized with `component_scope`.
    scope_stack: SmallVec<[ScopeId; 16]>,
    /// Stack of nested function scopes currently entered via `visit_function` /
    /// `visit_arrow_function_expression` (does not include an `ObjectMethodProperty`
    /// while walking its computed key, matching `ContextIdentifierVisitor`).
    function_stack: SmallVec<[ScopeId; 8]>,
    /// Stack of nested function scopes for capture attribution and type-reference
    /// supplement matching (widened to include `ObjectMethodProperty` computed keys,
    /// matching Babel's `ObjectMethod` extent).
    capture_fn_stack: SmallVec<[ScopeId; 8]>,
    binding_info: FxHashMap<SymbolId, BindingInfo>,
    /// Active `JSXOpeningElement` span while recording the tag identifier.
    current_opening_element_span: Option<Span>,
    /// Nesting depth of TS type subtrees.
    type_depth: u32,
    first_ts_this_param_scope: Option<ScopeId>,
}

impl<'s> LoweringIndexVisitor<'s> {
    #[inline]
    fn current_scope(&self) -> ScopeId {
        self.scope_stack.last().copied().unwrap_or(self.program_scope)
    }

    #[inline]
    fn enter_scope(&mut self, scope: Option<ScopeId>) -> bool {
        if let Some(scope) = scope {
            self.scope_stack.push(scope);
            true
        } else {
            false
        }
    }

    #[inline]
    fn exit_scope(&mut self, pushed: bool) {
        if pushed {
            self.scope_stack.pop();
        }
    }

    #[inline]
    fn push_fn_scope(stack: &mut SmallVec<[ScopeId; 8]>, scope: Option<ScopeId>) -> bool {
        if let Some(scope) = scope {
            stack.push(scope);
            true
        } else {
            false
        }
    }

    #[inline]
    fn pop_fn_scope(stack: &mut SmallVec<[ScopeId; 8]>, pushed: bool) {
        if pushed {
            stack.pop();
        }
    }

    #[inline]
    fn record_declaration(&mut self, ident: &BindingIdentifier<'_>) {
        if let Some(symbol_id) = ident.symbol_id.get() {
            self.index.decl_spans.entry(symbol_id).or_insert(ident.span);
        }
    }

    fn note_ts_this_param(&mut self, func: &Function<'_>) {
        if func.this_param.is_some() && self.first_ts_this_param_scope.is_none() {
            self.first_ts_this_param_scope = func.scope_id.get();
        }
    }

    fn record_function_range(&mut self, start: u32, end: u32) {
        if end > start {
            self.index.function_ranges.push((start, end));
        }
    }

    fn visit_function_inner<'a>(&mut self, it: &Function<'a>, already_on_capture_stack: bool) {
        self.index.has_nested_functions = true;
        self.note_ts_this_param(it);
        // Record `it.id` as a declaration without firing `check_captured_symbol`
        // under `it`'s own function scope (matching both `IdentifierLocVisitor`
        // and `ContextIdentifierVisitor`).
        if let Some(id) = &it.id {
            self.record_declaration(id);
        }
        self.record_function_range(it.span.start, it.span.end);

        let fn_scope = it.scope_id.get();
        let scope_pushed = self.enter_scope(fn_scope);
        let fn_pushed = Self::push_fn_scope(&mut self.function_stack, fn_scope);
        let cap_pushed =
            !already_on_capture_stack && Self::push_fn_scope(&mut self.capture_fn_stack, fn_scope);

        if let Some(type_parameters) = &it.type_parameters {
            self.visit_ts_type_parameter_declaration(type_parameters);
        }
        if let Some(this_param) = &it.this_param {
            self.visit_ts_this_parameter(this_param);
        }
        self.visit_formal_parameters(&it.params);
        if let Some(return_type) = &it.return_type {
            self.visit_ts_type_annotation(return_type);
        }
        if let Some(body) = &it.body {
            self.visit_function_body(body);
        }

        Self::pop_fn_scope(&mut self.capture_fn_stack, cap_pushed);
        Self::pop_fn_scope(&mut self.function_stack, fn_pushed);
        self.exit_scope(scope_pushed);
    }

    fn record_capture_for_symbol(&mut self, symbol_id: SymbolId, ref_span: Span) {
        let Some(&innermost) = self.capture_fn_stack.last() else {
            return;
        };
        if self.scope.is_ambient_binding(symbol_id) {
            return;
        }
        let binding_scope = self.scope.symbol_scope(symbol_id);

        // Any strict ancestor of an outer function in `capture_fn_stack` is also a
        // strict ancestor of `innermost`, so one check covers both `function_stack`
        // and the type-reference / ObjectMethod-key supplement.
        if binding_scope != innermost
            && is_captured_by_function(self.scope, binding_scope, innermost)
        {
            self.binding_info.entry(symbol_id).or_default().referenced_by_inner_fn = true;
        }

        // `gather_captured_context` skips TS type-annotation subtrees.
        if self.type_depth > 0 {
            return;
        }
        if binding_scope == self.program_scope && self.component_scope != self.program_scope {
            return;
        }
        if binding_scope == innermost {
            return;
        }
        if matches!(
            self.scope.decl_kind(symbol_id),
            DeclKind::TSTypeAliasDeclaration | DeclKind::TSEnumDeclaration
        ) {
            return;
        }
        let ref_start = ref_span.start;
        if self.scope.declaration_ident(symbol_id).is_some_and(|id| id.span.start == ref_start) {
            return;
        }

        let span = Some(self.current_opening_element_span.unwrap_or(ref_span));
        for &fn_scope in self.capture_fn_stack.iter().rev() {
            if binding_scope == fn_scope {
                break;
            }
            if !is_in_pure_scopes(self.scope, binding_scope, fn_scope, self.component_scope) {
                break;
            }
            let list = self.index.captures_by_fn.entry(fn_scope).or_default();
            if let Some(existing) = list.iter_mut().find(|(sid, _, _)| *sid == symbol_id) {
                if ref_start < existing.1 {
                    existing.1 = ref_start;
                    existing.2 = span;
                }
            } else {
                list.push((symbol_id, ref_start, span));
            }
        }
    }

    fn handle_reassignment_ref(&mut self, ident: &IdentifierReference<'_>, current_scope: ScopeId) {
        let symbol_id = self
            .scope
            .resolve_reference(ident)
            .or_else(|| self.scope.find_binding(current_scope, &ident.name));
        let Some(symbol_id) = symbol_id else {
            return;
        };
        if self.scope.is_ambient_binding(symbol_id) {
            return;
        }
        let info = self.binding_info.entry(symbol_id).or_default();
        info.reassigned = true;
        if let Some(&fn_scope) = self.function_stack.last()
            && is_captured_by_function(self.scope, self.scope.symbol_scope(symbol_id), fn_scope)
        {
            info.reassigned_by_inner_fn = true;
        }
    }

    fn walk_assignment_target_for_reassignment(
        &mut self,
        target: &AssignmentTarget<'_>,
        current_scope: ScopeId,
    ) {
        match target {
            AssignmentTarget::AssignmentTargetIdentifier(ident) => {
                self.handle_reassignment_ref(ident, current_scope);
            }
            AssignmentTarget::ArrayAssignmentTarget(pat) => {
                for element in pat
                    .elements
                    .iter()
                    .filter_map(ArrayAssignmentTargetElement::as_assignment_target_maybe_default)
                {
                    self.walk_maybe_default_for_reassignment(element, current_scope);
                }
                if let Some(rest) = &pat.rest {
                    self.walk_assignment_target_for_reassignment(&rest.target, current_scope);
                }
            }
            AssignmentTarget::ObjectAssignmentTarget(pat) => {
                for prop in &pat.properties {
                    match prop {
                        AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                            self.handle_reassignment_ref(&p.binding, current_scope);
                        }
                        AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                            self.walk_maybe_default_for_reassignment(&p.binding, current_scope);
                        }
                    }
                }
                if let Some(rest) = &pat.rest {
                    self.walk_assignment_target_for_reassignment(&rest.target, current_scope);
                }
            }
            AssignmentTarget::StaticMemberExpression(_)
            | AssignmentTarget::ComputedMemberExpression(_)
            | AssignmentTarget::PrivateFieldExpression(_) => {}
            AssignmentTarget::TSAsExpression(node) => {
                self.walk_assignment_target_expression_for_reassignment(
                    &node.expression,
                    current_scope,
                );
            }
            AssignmentTarget::TSSatisfiesExpression(node) => {
                self.walk_assignment_target_expression_for_reassignment(
                    &node.expression,
                    current_scope,
                );
            }
            AssignmentTarget::TSNonNullExpression(node) => {
                self.walk_assignment_target_expression_for_reassignment(
                    &node.expression,
                    current_scope,
                );
            }
            AssignmentTarget::TSTypeAssertion(node) => {
                self.walk_assignment_target_expression_for_reassignment(
                    &node.expression,
                    current_scope,
                );
            }
        }
    }

    fn walk_assignment_target_expression_for_reassignment(
        &mut self,
        expression: &Expression<'_>,
        current_scope: ScopeId,
    ) {
        match expression.get_inner_expression() {
            Expression::Identifier(ident) => {
                self.handle_reassignment_ref(ident, current_scope);
            }
            Expression::StaticMemberExpression(_)
            | Expression::ComputedMemberExpression(_)
            | Expression::PrivateFieldExpression(_) => {}
            _ => unreachable!("TypeScript wrapper contains a non-assignable expression"),
        }
    }

    fn walk_simple_assignment_target_for_reassignment(
        &mut self,
        target: &SimpleAssignmentTarget<'_>,
        current_scope: ScopeId,
    ) {
        match target {
            SimpleAssignmentTarget::AssignmentTargetIdentifier(ident) => {
                self.handle_reassignment_ref(ident, current_scope);
            }
            SimpleAssignmentTarget::StaticMemberExpression(_)
            | SimpleAssignmentTarget::ComputedMemberExpression(_)
            | SimpleAssignmentTarget::PrivateFieldExpression(_) => {}
            _ => {
                if let Some(expression) = target.get_expression() {
                    self.walk_assignment_target_expression_for_reassignment(
                        expression,
                        current_scope,
                    );
                }
            }
        }
    }

    fn walk_maybe_default_for_reassignment(
        &mut self,
        target: &AssignmentTargetMaybeDefault<'_>,
        current_scope: ScopeId,
    ) {
        match target {
            AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(node) => {
                self.walk_assignment_target_for_reassignment(&node.binding, current_scope);
            }
            inner @ match_assignment_target!(AssignmentTargetMaybeDefault) => {
                self.walk_assignment_target_for_reassignment(
                    inner.to_assignment_target(),
                    current_scope,
                );
            }
        }
    }
}

impl<'a> Visit<'a> for LoweringIndexVisitor<'_> {
    fn visit_function(&mut self, it: &Function<'a>, _flags: ScopeFlags) {
        self.visit_function_inner(it, false);
    }

    fn visit_arrow_function_expression(&mut self, it: &ArrowFunctionExpression<'a>) {
        self.index.has_nested_functions = true;
        self.record_function_range(it.span.start, it.span.end);
        let fn_scope = it.scope_id.get();
        let scope_pushed = self.enter_scope(fn_scope);
        let fn_pushed = Self::push_fn_scope(&mut self.function_stack, fn_scope);
        let cap_pushed = Self::push_fn_scope(&mut self.capture_fn_stack, fn_scope);
        oxc_ast_visit::walk::walk_arrow_function_expression(self, it);
        Self::pop_fn_scope(&mut self.capture_fn_stack, cap_pushed);
        Self::pop_fn_scope(&mut self.function_stack, fn_pushed);
        self.exit_scope(scope_pushed);
    }

    fn visit_block_statement(&mut self, it: &BlockStatement<'a>) {
        let pushed = self.enter_scope(it.scope_id.get());
        oxc_ast_visit::walk::walk_block_statement(self, it);
        self.exit_scope(pushed);
    }

    fn visit_for_statement(&mut self, it: &ForStatement<'a>) {
        let pushed = self.enter_scope(it.scope_id.get());
        oxc_ast_visit::walk::walk_for_statement(self, it);
        self.exit_scope(pushed);
    }

    fn visit_for_in_statement(&mut self, it: &ForInStatement<'a>) {
        let pushed = self.enter_scope(it.scope_id.get());
        oxc_ast_visit::walk::walk_for_in_statement(self, it);
        self.exit_scope(pushed);
    }

    fn visit_for_of_statement(&mut self, it: &ForOfStatement<'a>) {
        let pushed = self.enter_scope(it.scope_id.get());
        oxc_ast_visit::walk::walk_for_of_statement(self, it);
        self.exit_scope(pushed);
    }

    fn visit_switch_statement(&mut self, it: &SwitchStatement<'a>) {
        let pushed = self.enter_scope(it.scope_id.get());
        oxc_ast_visit::walk::walk_switch_statement(self, it);
        self.exit_scope(pushed);
    }

    fn visit_catch_clause(&mut self, it: &CatchClause<'a>) {
        let pushed = self.enter_scope(it.scope_id.get());
        oxc_ast_visit::walk::walk_catch_clause(self, it);
        self.exit_scope(pushed);
    }

    fn visit_static_block(&mut self, it: &StaticBlock<'a>) {
        let pushed = self.enter_scope(it.scope_id.get());
        oxc_ast_visit::walk::walk_static_block(self, it);
        self.exit_scope(pushed);
    }

    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        let Some(reference_id) = it.reference_id.get() else {
            return;
        };
        self.index.refs.entry(reference_id).or_insert(IdentifierLocEntry {
            span: it.span,
            opening_element_span: self.current_opening_element_span,
        });

        if !self.capture_fn_stack.is_empty()
            && let Some(symbol_id) = self.scope.resolve_reference(it)
        {
            self.record_capture_for_symbol(symbol_id, it.span);
        }
    }

    fn visit_binding_identifier(&mut self, it: &BindingIdentifier<'a>) {
        if self.type_depth > 0 {
            return;
        }
        self.record_declaration(it);
        if let Some(&fn_scope) = self.function_stack.last()
            && let Some(symbol_id) = self.scope.resolve_binding_identifier(it)
            && !self.scope.is_ambient_binding(symbol_id)
            && is_captured_by_function(self.scope, self.scope.symbol_scope(symbol_id), fn_scope)
        {
            self.binding_info.entry(symbol_id).or_default().referenced_by_inner_fn = true;
        }
    }

    fn visit_assignment_expression(&mut self, it: &AssignmentExpression<'a>) {
        if self.type_depth == 0 {
            let current_scope = self.current_scope();
            if !(it.operator.to_logical_operator().is_some()
                && logical_assignment_target_is_const(self.scope, current_scope, &it.left))
            {
                self.walk_assignment_target_for_reassignment(&it.left, current_scope);
            }
        }
        oxc_ast_visit::walk::walk_assignment_expression(self, it);
    }

    fn visit_update_expression(&mut self, it: &UpdateExpression<'a>) {
        if self.type_depth == 0 {
            let current_scope = self.current_scope();
            self.walk_simple_assignment_target_for_reassignment(&it.argument, current_scope);
        }
        oxc_ast_visit::walk::walk_update_expression(self, it);
    }

    fn visit_class(&mut self, it: &Class<'a>) {
        if let Some(id) = &it.id {
            self.record_declaration(id);
        }
        if let Some(type_parameters) = &it.type_parameters {
            self.visit_ts_type_parameter_declaration(type_parameters);
        }
        if let Some(super_type_arguments) = it.heritage_type_arguments() {
            self.visit_ts_type_parameter_instantiation(super_type_arguments);
        }
        self.type_depth += 1;
        self.visit_ts_class_implements_list(&it.implements);
        self.type_depth -= 1;
    }

    fn visit_static_member_expression(&mut self, it: &StaticMemberExpression<'a>) {
        self.visit_expression(&it.object);
    }

    fn visit_object_property(&mut self, it: &ObjectProperty<'a>) {
        if it.key.is_computed() {
            self.visit_property_key(&it.key);
        }
        self.visit_expression(&it.value);
    }

    fn visit_object_method_property(&mut self, it: &ObjectMethodProperty<'a>) {
        if it.span.start != it.value.span.start {
            self.record_function_range(it.span.start, it.value.span.end);
        }
        let cap_pushed = Self::push_fn_scope(&mut self.capture_fn_stack, it.value.scope_id.get());
        if it.key.is_computed() {
            self.visit_property_key(&it.key);
        }
        self.visit_function_inner(&it.value, cap_pushed);
        Self::pop_fn_scope(&mut self.capture_fn_stack, cap_pushed);
    }

    fn visit_jsx_element(&mut self, it: &JSXElement<'a>) {
        self.current_opening_element_span = Some(it.opening_element.span);
        if let Some(id) = it.opening_element.name.get_identifier() {
            self.visit_identifier_reference(id);
        }
        self.current_opening_element_span = None;
        if let Some(type_args) = &it.opening_element.type_arguments {
            self.visit_ts_type_parameter_instantiation(type_args);
        }

        for attr in &it.opening_element.attributes {
            match attr {
                JSXAttributeItem::Attribute(a) => {
                    if let Some(value) = &a.value {
                        match value {
                            JSXAttributeValue::ExpressionContainer(c) => {
                                self.visit_jsx_expression_container(c);
                            }
                            JSXAttributeValue::Element(el) => self.visit_jsx_element(el),
                            JSXAttributeValue::Fragment(f) => self.visit_jsx_fragment(f),
                            JSXAttributeValue::StringLiteral(_) => {}
                        }
                    }
                }
                JSXAttributeItem::SpreadAttribute(a) => {
                    self.visit_expression(&a.argument);
                }
            }
        }
        for child in &it.children {
            self.visit_jsx_child(child);
        }
    }

    fn visit_jsx_identifier(&mut self, _it: &JSXIdentifier<'a>) {}

    fn visit_jsx_namespaced_name(&mut self, _it: &JSXNamespacedName<'a>) {}

    fn visit_ts_type(&mut self, it: &TSType<'a>) {
        self.type_depth += 1;
        oxc_ast_visit::walk::walk_ts_type(self, it);
        self.type_depth -= 1;
    }

    fn visit_ts_type_annotation(&mut self, it: &TSTypeAnnotation<'a>) {
        self.type_depth += 1;
        oxc_ast_visit::walk::walk_ts_type_annotation(self, it);
        self.type_depth -= 1;
    }

    fn visit_ts_type_parameter_instantiation(&mut self, it: &TSTypeParameterInstantiation<'a>) {
        self.type_depth += 1;
        oxc_ast_visit::walk::walk_ts_type_parameter_instantiation(self, it);
        self.type_depth -= 1;
    }

    fn visit_ts_type_parameter_declaration(&mut self, it: &TSTypeParameterDeclaration<'a>) {
        self.type_depth += 1;
        oxc_ast_visit::walk::walk_ts_type_parameter_declaration(self, it);
        self.type_depth -= 1;
    }

    fn visit_ts_type_alias_declaration(&mut self, _it: &TSTypeAliasDeclaration<'a>) {}

    fn visit_ts_interface_declaration(&mut self, _it: &TSInterfaceDeclaration<'a>) {}

    fn visit_ts_enum_declaration(&mut self, _it: &TSEnumDeclaration<'a>) {}

    fn visit_ts_external_module_declaration(&mut self, _it: &TSExternalModuleDeclaration<'a>) {}

    fn visit_ts_namespace_declaration(&mut self, _it: &TSNamespaceDeclaration<'a>) {}
}

/// Whether `target` is a simple assignment to a `const` binding.
fn logical_assignment_target_is_const(
    scope: &ScopeResolver<'_>,
    current_scope: ScopeId,
    target: &AssignmentTarget<'_>,
) -> bool {
    let ident = match target {
        AssignmentTarget::AssignmentTargetIdentifier(ident) => ident.as_ref(),
        _ => {
            let Some(expression) =
                target.as_simple_assignment_target().and_then(|t| t.get_expression())
            else {
                return false;
            };
            let Expression::Identifier(ident) = expression.get_inner_expression() else {
                return false;
            };
            ident.as_ref()
        }
    };
    scope
        .resolve_reference(ident)
        .or_else(|| scope.find_binding(current_scope, ident.name.as_str()))
        .is_some_and(|symbol_id| scope.binding_kind(symbol_id) == BindingKind::Const)
}

/// Check if a binding declared at `binding_scope` is captured by `function_scope`
/// (i.e. declared in a strict ancestor scope of `function_scope`).
#[inline]
fn is_captured_by_function(
    scope: &ScopeResolver<'_>,
    binding_scope: ScopeId,
    function_scope: ScopeId,
) -> bool {
    scope.ancestors(function_scope).skip(1).any(|s| s == binding_scope)
}

/// Whether `binding_scope` lies in the chain from `parent(function_scope)` up
/// through `component_scope` inclusive (matching `capture_scopes` in `build_hir.rs`).
#[inline]
fn is_in_pure_scopes(
    scope: &ScopeResolver<'_>,
    binding_scope: ScopeId,
    function_scope: ScopeId,
    component_scope: ScopeId,
) -> bool {
    let mut current = scope.scope_parent(function_scope);
    while let Some(scope_id) = current {
        if scope_id == binding_scope {
            return true;
        }
        if scope_id == component_scope {
            break;
        }
        current = scope.scope_parent(scope_id);
    }
    false
}

/// Build all lowering pre-indices (`IdentifierLocIndex`, `context_identifiers`,
/// nested function windows, per-closure captured context, and TS `this`-parameter
/// check) in one AST walk of `func`.
pub fn build_lowering_indices(
    func: &FunctionNode<'_, '_>,
    scope: &ScopeResolver<'_>,
) -> Result<LoweringIndices, OxcDiagnostic> {
    let program_scope = scope.program_scope();
    let func_scope = func.scope_id().unwrap_or(program_scope);

    let mut scope_stack = SmallVec::new();
    scope_stack.push(func_scope);

    let mut visitor = LoweringIndexVisitor {
        scope,
        program_scope,
        component_scope: func_scope,
        index: IdentifierLocIndex::default(),
        scope_stack,
        function_stack: SmallVec::new(),
        capture_fn_stack: SmallVec::new(),
        binding_info: FxHashMap::default(),
        current_opening_element_span: None,
        type_depth: 0,
        first_ts_this_param_scope: None,
    };

    match func {
        FunctionNode::Function(f) => {
            visitor.note_ts_this_param(f);
            if let Some(id) = &f.id {
                visitor.record_declaration(id);
            }
            if let Some(type_parameters) = &f.type_parameters {
                visitor.visit_ts_type_parameter_declaration(type_parameters);
            }
            if let Some(this_param) = &f.this_param {
                visitor.visit_ts_this_parameter(this_param);
            }
            visitor.visit_formal_parameters(&f.params);
            if let Some(return_type) = &f.return_type {
                visitor.visit_ts_type_annotation(return_type);
            }
            if let Some(body) = &f.body {
                visitor.visit_function_body(body);
            }
        }
        FunctionNode::Arrow(arrow) => {
            if let Some(type_parameters) = &arrow.type_parameters {
                visitor.visit_ts_type_parameter_declaration(type_parameters);
            }
            visitor.visit_formal_parameters(&arrow.params);
            if let Some(return_type) = &arrow.return_type {
                visitor.visit_ts_type_annotation(return_type);
            }
            visitor.visit_arrow_function_body(&arrow.body);
        }
    }

    visitor.index.function_ranges.sort_unstable_by_key(|&(start, _)| start);

    let inner_fn_reassigned_identifiers = visitor
        .binding_info
        .iter()
        .filter(|(_, info)| info.reassigned_by_inner_fn)
        .map(|(&id, _)| id)
        .collect();
    let context_identifiers = visitor
        .binding_info
        .into_iter()
        .filter(|(_, info)| {
            info.reassigned_by_inner_fn || (info.reassigned && info.referenced_by_inner_fn)
        })
        .map(|(id, _)| id)
        .collect();

    Ok(LoweringIndices {
        identifier_spans: visitor.index,
        context_identifiers,
        inner_fn_reassigned_identifiers,
        first_ts_this_param_scope: visitor.first_ts_this_param_scope,
    })
}
