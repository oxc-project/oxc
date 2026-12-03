use std::rc::Rc;

use oxc_ast::{
    AstKind,
    ast::{
        Argument, AssignmentOperator, AssignmentTarget, AssignmentTargetMaybeDefault,
        AssignmentTargetProperty, BindingPattern, CallExpression, Expression, FormalParameters,
        IdentifierReference, ImportDeclarationSpecifier, MemberExpression, NewExpression,
        ObjectAssignmentTarget, ObjectExpression, ObjectPattern, ObjectPropertyKind, PropertyKey,
        Statement, VariableDeclarationKind,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{NodeId, Reference, SymbolId};
use oxc_span::{GetSpan, Span};
use rustc_hash::{FxHashMap, FxHashSet};

use crate::{AstNode, context::LintContext, frameworks::FrameworkOptions, rule::Rule};

fn require_dot_value(span: Span, method: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "Must use `.value` to read or write the value wrapped by `{method}()`."
    ))
    .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoRefAsOperand;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow use of a value wrapped by `ref()` (Composition API) as an operand.
    ///
    /// ### Why is this bad?
    ///
    /// A ref object is a box around the actual value. Using the box directly in an
    /// expression (arithmetic, comparison, `if`, etc.) operates on the wrapper rather
    /// than the inner value, which is almost always a mistake. Read or write via
    /// `.value`.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```vue
    /// <script>
    /// import { ref } from 'vue'
    /// const count = ref(0)
    /// count++          // operates on the ref object
    /// if (count) {}    // truthy check on the ref object
    /// </script>
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```vue
    /// <script>
    /// import { ref } from 'vue'
    /// const count = ref(0)
    /// count.value++
    /// if (count.value) {}
    /// </script>
    /// ```
    NoRefAsOperand,
    vue,
    correctness,
    fix,
    version = "next",
    short_description =
        "Disallow use of a value wrapped by `ref()` (Composition API) as an operand.",
);

const REF_FACTORIES: [&str; 7] =
    ["ref", "computed", "toRef", "customRef", "shallowRef", "useTemplateRef", "toRefs"];

const COMPOSITION_API_MODULES: [&str; 4] =
    ["vue", "@vue/composition-api", "@nuxtjs/composition-api", "#imports"];

const GLOBAL_OBJECT_NAMES: [&str; 4] = ["global", "globalThis", "self", "window"];

impl Rule for NoRefAsOperand {
    fn run_once(&self, ctx: &LintContext) {
        let define_calls = ReferenceTracker::collect(ctx);
        if define_calls.is_empty()
            && !ctx.scoping().root_unresolved_references().contains_key("defineModel")
        {
            return;
        }

        let mut extractor = RefObjectExtractor::new(ctx, &define_calls);
        for &(call_id, method) in &define_calls {
            extractor.process_define_ref(call_id, method);
        }
        for call_id in define_model_calls(ctx) {
            extractor.process_define_model(call_id);
        }

        let mut reports: Vec<(Span, &'static str)> = extractor
            .references
            .iter()
            .filter(|(_, data)| is_ref_init(data, ctx))
            .filter_map(|(&node_id, data)| {
                let AstKind::IdentifierReference(ident) = ctx.nodes().kind(node_id) else {
                    return None;
                };
                is_reported_position(ident, node_id, data, ctx).then_some((ident.span, data.method))
            })
            .collect();
        reports.sort_unstable_by_key(|(span, _)| span.start);

        for (span, method) in reports {
            ctx.diagnostic_with_fix(require_dot_value(span, method), |fixer| {
                fixer.insert_text_after(&span, ".value")
            });
        }
    }
}

/// Port of `ReferenceTracker` from `@eslint-community/eslint-utils`, specialised to the
/// trace map upstream `iterateDefineRefs` passes: it yields every call of a ref factory,
/// following namespace imports, aliases and destructuring of the factory itself.
struct ReferenceTracker<'a, 'c> {
    ctx: &'c LintContext<'a>,
    variable_stack: Vec<SymbolId>,
    found: Vec<(NodeId, &'static str)>,
}

#[derive(Clone, Copy)]
enum TraceLevel {
    /// A module namespace or a global object: property names are factory names.
    Module,
    /// The factory function itself: calling it defines a ref.
    Factory(&'static str),
}

impl<'a, 'c> ReferenceTracker<'a, 'c> {
    fn collect(ctx: &'c LintContext<'a>) -> Vec<(NodeId, &'static str)> {
        let mut tracker = Self { ctx, variable_stack: vec![], found: vec![] };

        for statement in &ctx.nodes().program().body {
            let Statement::ImportDeclaration(decl) = statement else { continue };
            if !decl
                .source
                .value
                .as_str()
                .is_some_and(|source| COMPOSITION_API_MODULES.contains(&source))
            {
                continue;
            }
            let Some(specifiers) = &decl.specifiers else { continue };
            for specifier in specifiers {
                match specifier {
                    ImportDeclarationSpecifier::ImportSpecifier(spec) => {
                        if let Some(name) = factory_name(&spec.imported.name()) {
                            tracker.iterate_variable_references(
                                spec.local.symbol_id(),
                                TraceLevel::Factory(name),
                            );
                        }
                    }
                    ImportDeclarationSpecifier::ImportNamespaceSpecifier(spec) => {
                        tracker.iterate_variable_references(
                            spec.local.symbol_id(),
                            TraceLevel::Module,
                        );
                    }
                    ImportDeclarationSpecifier::ImportDefaultSpecifier(_) => {}
                }
            }
        }

        // Like upstream, an unimported factory is only tracked when it is a configured global.
        for name in REF_FACTORIES {
            if ctx.is_global_defined(name) {
                tracker.iterate_global_references(name, TraceLevel::Factory(name));
            }
        }
        for name in GLOBAL_OBJECT_NAMES {
            if ctx.is_global_defined(name) {
                tracker.iterate_global_references(name, TraceLevel::Module);
            }
        }

        tracker.found
    }

    fn iterate_global_references(&mut self, name: &str, level: TraceLevel) {
        let scoping = self.ctx.scoping();
        let Some(reference_ids) = scoping.root_unresolved_references().get(name) else {
            return;
        };
        // Upstream skips globals that are written to (`isModifiedGlobal`).
        if reference_ids.iter().any(|&id| scoping.get_reference(id).is_write()) {
            return;
        }
        for &reference_id in reference_ids {
            let reference = scoping.get_reference(reference_id);
            if reference.is_read() {
                self.iterate_property_references(reference.node_id(), level);
            }
        }
    }

    fn iterate_variable_references(&mut self, symbol_id: SymbolId, level: TraceLevel) {
        if self.variable_stack.contains(&symbol_id) {
            return;
        }
        self.variable_stack.push(symbol_id);
        let ctx = self.ctx;
        for node_id in ctx
            .scoping()
            .get_resolved_references(symbol_id)
            .filter(|reference| reference.is_read())
            .map(Reference::node_id)
        {
            self.iterate_property_references(node_id, level);
        }
        self.variable_stack.pop();
    }

    fn iterate_property_references(&mut self, node_id: NodeId, level: TraceLevel) {
        let nodes = self.ctx.nodes();
        let mut current = node_id;
        let parent = loop {
            let parent = nodes.parent_node(current);
            if is_pass_through(parent, nodes.get_node(current).span()) {
                current = parent.id();
            } else {
                break parent;
            }
        };
        let span = nodes.get_node(current).span();

        match parent.kind() {
            AstKind::StaticMemberExpression(member) if member.object.span() == span => {
                if matches!(level, TraceLevel::Module)
                    && let Some(name) = factory_name(&member.property.name)
                {
                    self.iterate_property_references(parent.id(), TraceLevel::Factory(name));
                }
            }
            AstKind::ComputedMemberExpression(member) if member.object.span() == span => {
                if matches!(level, TraceLevel::Module)
                    && let Some(key) = constant_property_name(&member.expression)
                    && let Some(name) = factory_name(&key)
                {
                    self.iterate_property_references(parent.id(), TraceLevel::Factory(name));
                }
            }
            AstKind::CallExpression(call) if call.callee.span() == span => {
                if let TraceLevel::Factory(name) = level {
                    self.found.push((parent.id(), name));
                }
            }
            AstKind::AssignmentExpression(assign) if assign.right.span() == span => {
                self.iterate_target_references(&assign.left, level);
                self.iterate_property_references(parent.id(), level);
            }
            AstKind::AssignmentPattern(pattern) if pattern.right.span() == span => {
                self.iterate_binding_references(&pattern.left, level);
            }
            AstKind::FormalParameter(param)
                if param.initializer.as_ref().is_some_and(|init| init.span() == span) =>
            {
                self.iterate_binding_references(&param.pattern, level);
            }
            AstKind::AssignmentTargetWithDefault(target) if target.init.span() == span => {
                self.iterate_target_references(&target.binding, level);
            }
            AstKind::AssignmentTargetPropertyIdentifier(prop)
                if prop.init.as_ref().is_some_and(|init| init.span() == span) =>
            {
                self.iterate_identifier_target(&prop.binding, level);
            }
            AstKind::VariableDeclarator(decl)
                if decl.init.as_ref().is_some_and(|init| init.span() == span) =>
            {
                self.iterate_binding_references(&decl.id, level);
            }
            _ => {}
        }
    }

    fn iterate_binding_references(&mut self, pattern: &BindingPattern<'a>, level: TraceLevel) {
        match pattern {
            BindingPattern::BindingIdentifier(ident) => {
                self.iterate_variable_references(ident.symbol_id(), level);
            }
            BindingPattern::ObjectPattern(object) => {
                let TraceLevel::Module = level else { return };
                for prop in &object.properties {
                    if let Some(key) = prop.key.static_name()
                        && let Some(name) = key.as_str().and_then(factory_name)
                    {
                        self.iterate_binding_references(&prop.value, TraceLevel::Factory(name));
                    }
                }
            }
            BindingPattern::AssignmentPattern(pattern) => {
                self.iterate_binding_references(&pattern.left, level);
            }
            BindingPattern::ArrayPattern(_) => {}
        }
    }

    fn iterate_target_references(&mut self, target: &AssignmentTarget<'a>, level: TraceLevel) {
        match target {
            AssignmentTarget::AssignmentTargetIdentifier(ident) => {
                self.iterate_identifier_target(ident, level);
            }
            AssignmentTarget::ObjectAssignmentTarget(object) => {
                let TraceLevel::Module = level else { return };
                for prop in &object.properties {
                    match prop {
                        AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(prop) => {
                            if let Some(name) = factory_name(&prop.binding.name) {
                                self.iterate_identifier_target(
                                    &prop.binding,
                                    TraceLevel::Factory(name),
                                );
                            }
                        }
                        AssignmentTargetProperty::AssignmentTargetPropertyProperty(prop) => {
                            if let Some(key) = prop.name.static_name()
                                && let Some(name) = key.as_str().and_then(factory_name)
                            {
                                self.iterate_maybe_default_references(
                                    &prop.binding,
                                    TraceLevel::Factory(name),
                                );
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn iterate_maybe_default_references(
        &mut self,
        target: &AssignmentTargetMaybeDefault<'a>,
        level: TraceLevel,
    ) {
        if let AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(target) = target {
            self.iterate_target_references(&target.binding, level);
        } else if let Some(target) = target.as_assignment_target() {
            self.iterate_target_references(target, level);
        }
    }

    fn iterate_identifier_target(&mut self, ident: &IdentifierReference<'a>, level: TraceLevel) {
        if let Some(symbol_id) = self.ctx.scoping().get_reference(ident.reference_id()).symbol_id()
        {
            self.iterate_variable_references(symbol_id, level);
        }
    }
}

/// Mirrors `isPassThrough` of `ReferenceTracker`: the value of `child` flows unchanged
/// into `parent`. Parentheses are transparent because ESTree does not represent them.
fn is_pass_through(parent: &AstNode<'_>, child: Span) -> bool {
    match parent.kind() {
        AstKind::ParenthesizedExpression(_)
        | AstKind::LogicalExpression(_)
        | AstKind::ChainExpression(_)
        | AstKind::TSAsExpression(_)
        | AstKind::TSSatisfiesExpression(_)
        | AstKind::TSTypeAssertion(_)
        | AstKind::TSNonNullExpression(_)
        | AstKind::TSInstantiationExpression(_) => true,
        AstKind::ConditionalExpression(cond) => {
            cond.consequent.span() == child || cond.alternate.span() == child
        }
        AstKind::SequenceExpression(seq) => {
            seq.expressions.last().is_some_and(|expr| expr.span() == child)
        }
        _ => false,
    }
}

fn factory_name(name: &str) -> Option<&'static str> {
    REF_FACTORIES.iter().copied().find(|factory| *factory == name)
}

fn define_model_calls(ctx: &LintContext<'_>) -> Vec<NodeId> {
    let scoping = ctx.scoping();
    let Some(reference_ids) = scoping.root_unresolved_references().get("defineModel") else {
        return vec![];
    };
    reference_ids
        .iter()
        .filter_map(|&reference_id| {
            let node_id = scoping.get_reference(reference_id).node_id();
            let span = ctx.nodes().get_node(node_id).span();
            let parent = parent_skip_parens(ctx, node_id);
            let AstKind::CallExpression(call) = parent.kind() else { return None };
            (call.callee.without_parentheses().span() == span).then_some(parent.id())
        })
        .collect()
}

/// Where a ref object ends up being bound: the left side of a declaration or assignment.
#[derive(Clone, Copy)]
enum Pattern<'a> {
    Binding(&'a BindingPattern<'a>),
    Target(&'a AssignmentTarget<'a>),
    TargetMaybeDefault(&'a AssignmentTargetMaybeDefault<'a>),
    TargetIdentifier(&'a IdentifierReference<'a>),
}

impl<'a> Pattern<'a> {
    /// Strip default values (`x = 1`), like upstream's handling of `AssignmentPattern`.
    fn without_default(self) -> Self {
        match self {
            Self::Binding(BindingPattern::AssignmentPattern(pattern)) => {
                Self::Binding(&pattern.left).without_default()
            }
            Self::TargetMaybeDefault(
                AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(target),
            ) => Self::Target(&target.binding),
            Self::TargetMaybeDefault(target) => {
                target.as_assignment_target().map_or(self, Self::Target)
            }
            _ => self,
        }
    }

    fn span(self) -> Span {
        match self {
            Self::Binding(pattern) => pattern.span(),
            Self::Target(target) => target.span(),
            Self::TargetMaybeDefault(target) => target.span(),
            Self::TargetIdentifier(ident) => ident.span,
        }
    }

    /// The bound identifier and its symbol, if this pattern is a plain identifier.
    fn identifier(self, ctx: &LintContext<'a>) -> Option<(Span, Option<SymbolId>)> {
        match self.without_default() {
            Self::Binding(BindingPattern::BindingIdentifier(ident)) => {
                Some((ident.span, Some(ident.symbol_id())))
            }
            Self::Target(AssignmentTarget::AssignmentTargetIdentifier(ident)) => {
                Some((ident.span, resolve_symbol(ident, ctx)))
            }
            Self::TargetIdentifier(ident) => Some((ident.span, resolve_symbol(ident, ctx))),
            _ => None,
        }
    }
}

#[derive(Clone)]
struct DefineContext {
    method: &'static str,
    /// The nodes the ref object flowed through, newest first, ending with the factory call.
    chain: Vec<Span>,
}

impl DefineContext {
    fn with_step(&self, span: Span) -> Self {
        let mut chain = Vec::with_capacity(self.chain.len() + 1);
        chain.push(span);
        chain.extend_from_slice(&self.chain);
        Self { method: self.method, chain }
    }
}

struct RefData {
    method: &'static str,
    chain: Vec<Span>,
    /// The `VariableDeclarator` of the referenced variable, when it has exactly one.
    declarator: Option<NodeId>,
}

/// What property-reference analysis knows about how a value is used. Port of upstream
/// `lib/utils/property-references.js`, limited to the parts `toRefs()` handling needs.
enum PropertyReferences<'a> {
    Any,
    Never,
    Member { node: NodeId, name: String },
    Object(Vec<(String, Vec<Pattern<'a>>)>),
    Name { name: String, to_ref_call: NodeId },
    ToRefs(Rc<PropertyReferences<'a>>),
    Merge(Vec<Rc<PropertyReferences<'a>>>),
}

enum Nest<'a> {
    Expression(NodeId),
    Pattern(Pattern<'a>),
}

fn merge_property_references(
    mut references: Vec<Rc<PropertyReferences<'_>>>,
) -> Rc<PropertyReferences<'_>> {
    match references.len() {
        0 => Rc::new(PropertyReferences::Never),
        1 => references.pop().unwrap(),
        _ => Rc::new(PropertyReferences::Merge(references)),
    }
}

/// Port of upstream `RefObjectReferenceExtractor`: maps every identifier reference that
/// holds a ref object to the factory call it came from.
struct RefObjectExtractor<'a, 'c> {
    ctx: &'c LintContext<'a>,
    references: FxHashMap<NodeId, RefData>,
    processed_ids: FxHashSet<Span>,
    to_ref_calls: FxHashSet<NodeId>,
    to_refs_calls: FxHashSet<NodeId>,
    expression_cache: FxHashMap<NodeId, Rc<PropertyReferences<'a>>>,
    pattern_cache: FxHashMap<Span, Rc<PropertyReferences<'a>>>,
    function_cache: FxHashMap<(Span, usize), Rc<PropertyReferences<'a>>>,
}

impl<'a, 'c> RefObjectExtractor<'a, 'c> {
    fn new(ctx: &'c LintContext<'a>, define_calls: &[(NodeId, &'static str)]) -> Self {
        let calls_of = |method: &str| {
            define_calls.iter().filter(|(_, name)| *name == method).map(|(id, _)| *id).collect()
        };
        Self {
            ctx,
            references: FxHashMap::default(),
            processed_ids: FxHashSet::default(),
            to_ref_calls: calls_of("toRef"),
            to_refs_calls: calls_of("toRefs"),
            expression_cache: FxHashMap::default(),
            pattern_cache: FxHashMap::default(),
            function_cache: FxHashMap::default(),
        }
    }

    /// The pattern a value is bound to when `node_id` is a declaration initializer or the
    /// right side of a plain assignment.
    fn binding_target(&self, node_id: NodeId) -> Option<Pattern<'a>> {
        let span = self.ctx.nodes().get_node(node_id).span();
        match parent_skip_parens(self.ctx, node_id).kind() {
            AstKind::VariableDeclarator(decl)
                if decl
                    .init
                    .as_ref()
                    .is_some_and(|init| init.without_parentheses().span() == span) =>
            {
                Some(Pattern::Binding(&decl.id))
            }
            AstKind::AssignmentExpression(assign)
                if assign.operator == AssignmentOperator::Assign
                    && assign.right.without_parentheses().span() == span =>
            {
                Some(Pattern::Target(&assign.left))
            }
            _ => None,
        }
    }

    fn process_define_ref(&mut self, call_id: NodeId, method: &'static str) {
        let Some(pattern) = self.binding_target(call_id) else { return };
        let span = self.ctx.nodes().get_node(call_id).span();
        let define = DefineContext { method, chain: vec![span] };

        if method != "toRefs" {
            self.process_pattern(pattern, &define);
            return;
        }
        let property_references = self.extract_from_pattern(pattern);
        for name in all_properties(&property_references) {
            for nest in self.nest_nodes(&property_references, &name) {
                match nest {
                    Nest::Expression(node_id) => {
                        self.process_expression(node_id, &define);
                    }
                    Nest::Pattern(pattern) => self.process_pattern(pattern, &define),
                }
            }
        }
    }

    fn process_define_model(&mut self, call_id: NodeId) {
        let Some(mut pattern) = self.binding_target(call_id) else { return };
        let span = self.ctx.nodes().get_node(call_id).span();
        match pattern {
            Pattern::Binding(BindingPattern::ArrayPattern(array)) => {
                if let Some(first) = array.elements.first().and_then(|el| el.as_binding_pattern()) {
                    pattern = Pattern::Binding(first);
                }
            }
            Pattern::Target(AssignmentTarget::ArrayAssignmentTarget(array)) => {
                if let Some(first) =
                    array.elements.first().and_then(|el| el.as_assignment_target_maybe_default())
                {
                    pattern = Pattern::TargetMaybeDefault(first);
                }
            }
            _ => {}
        }
        self.process_pattern(pattern, &DefineContext { method: "defineModel", chain: vec![span] });
    }

    /// Follows `const foo = <node>` / `foo = <node>`. Returns whether it did.
    fn process_expression(&mut self, node_id: NodeId, define: &DefineContext) -> bool {
        let Some(pattern) = self.binding_target(node_id) else { return false };
        let span = self.ctx.nodes().get_node(node_id).span();
        self.process_pattern(pattern, &define.with_step(span));
        true
    }

    fn process_pattern(&mut self, pattern: Pattern<'a>, define: &DefineContext) {
        let Some((span, symbol_id)) = pattern.identifier(self.ctx) else { return };
        if !self.processed_ids.insert(span) {
            return;
        }
        let Some(symbol_id) = symbol_id else { return };

        let declarator = single_variable_declarator(symbol_id, self.ctx);
        let references: Vec<(NodeId, bool)> = self
            .ctx
            .scoping()
            .get_resolved_references(symbol_id)
            .map(|reference| (reference.node_id(), reference.is_read()))
            .collect();
        for (node_id, is_read) in references {
            if is_read && self.process_expression(node_id, define) {
                continue;
            }
            self.references.insert(
                node_id,
                RefData { method: define.method, chain: define.chain.clone(), declarator },
            );
        }
    }

    fn extract_from_expression(&mut self, node_id: NodeId) -> Rc<PropertyReferences<'a>> {
        if let Some(cached) = self.expression_cache.get(&node_id) {
            return Rc::clone(cached);
        }
        self.expression_cache.insert(node_id, Rc::new(PropertyReferences::Any));
        let result = self.extract_from_expression_without_cache(node_id);
        self.expression_cache.insert(node_id, Rc::clone(&result));
        result
    }

    fn extract_from_expression_without_cache(
        &mut self,
        node_id: NodeId,
    ) -> Rc<PropertyReferences<'a>> {
        let ctx = self.ctx;
        let span = ctx.nodes().get_node(node_id).span();
        let parent = parent_skip_parens(ctx, node_id);
        match parent.kind() {
            AstKind::AssignmentExpression(assign) => {
                if assign.operator == AssignmentOperator::Assign
                    && assign.right.without_parentheses().span() == span
                {
                    return self.extract_from_pattern(Pattern::Target(&assign.left));
                }
            }
            AstKind::VariableDeclarator(decl) => {
                if decl.init.as_ref().is_some_and(|init| init.without_parentheses().span() == span)
                {
                    return self.extract_from_pattern(Pattern::Binding(&decl.id));
                }
            }
            AstKind::StaticMemberExpression(member) => {
                if member.object.without_parentheses().span() == span {
                    return self
                        .member_property_references(parent, Some(member.property.name.as_str()));
                }
            }
            AstKind::ComputedMemberExpression(member) => {
                if member.object.without_parentheses().span() == span {
                    let name = literal_property_name(&member.expression);
                    return self.member_property_references(parent, name.as_deref());
                }
            }
            AstKind::PrivateFieldExpression(member) => {
                if member.object.without_parentheses().span() == span {
                    return Rc::new(PropertyReferences::Any);
                }
            }
            AstKind::CallExpression(call) => {
                let index = call.arguments.iter().position(|arg| {
                    arg.as_expression()
                        .is_some_and(|expr| expr.without_parentheses().span() == span)
                });
                if let Some(index) = index {
                    return self.extract_from_call(call, parent.id(), index);
                }
            }
            AstKind::ChainExpression(_) => return self.extract_from_expression(parent.id()),
            AstKind::ObjectProperty(_) | AstKind::ArrayExpression(_) => {
                if is_maybe_externally_used(parent, ctx) {
                    return Rc::new(PropertyReferences::Any);
                }
            }
            AstKind::ArrowFunctionExpression(arrow) => {
                if arrow
                    .get_expression()
                    .is_some_and(|body| body.without_parentheses().span() == span)
                {
                    return Rc::new(PropertyReferences::Any);
                }
            }
            AstKind::ReturnStatement(_) => return Rc::new(PropertyReferences::Any),
            _ => {}
        }
        Rc::new(PropertyReferences::Never)
    }

    fn member_property_references(
        &self,
        member: &AstNode<'a>,
        name: Option<&str>,
    ) -> Rc<PropertyReferences<'a>> {
        let Some(name) = name else { return Rc::new(PropertyReferences::Any) };
        if name == "$props" {
            let grand = parent_skip_parens(self.ctx, member.id());
            let property = match grand.kind() {
                AstKind::StaticMemberExpression(outer)
                    if outer.object.without_parentheses().span() == member.span() =>
                {
                    Some(Some(outer.property.name.to_string()))
                }
                AstKind::ComputedMemberExpression(outer)
                    if outer.object.without_parentheses().span() == member.span() =>
                {
                    Some(literal_property_name(&outer.expression))
                }
                _ => None,
            };
            if let Some(property) = property {
                return match property {
                    Some(name) => Rc::new(PropertyReferences::Member { node: grand.id(), name }),
                    None => Rc::new(PropertyReferences::Any),
                };
            }
        }
        Rc::new(PropertyReferences::Member { node: member.id(), name: name.to_string() })
    }

    fn extract_from_pattern(&mut self, pattern: Pattern<'a>) -> Rc<PropertyReferences<'a>> {
        let key = pattern.span();
        if let Some(cached) = self.pattern_cache.get(&key) {
            return Rc::clone(cached);
        }
        self.pattern_cache.insert(key, Rc::new(PropertyReferences::Any));
        let result = match pattern.without_default() {
            Pattern::Binding(BindingPattern::ObjectPattern(object)) => {
                Rc::new(object_pattern_references(object))
            }
            Pattern::Target(AssignmentTarget::ObjectAssignmentTarget(object)) => {
                Rc::new(object_target_references(object))
            }
            pattern => match pattern.identifier(self.ctx) {
                Some((_, Some(symbol_id))) => self.extract_from_identifier(symbol_id),
                _ => Rc::new(PropertyReferences::Never),
            },
        };
        self.pattern_cache.insert(key, Rc::clone(&result));
        result
    }

    fn extract_from_identifier(&mut self, symbol_id: SymbolId) -> Rc<PropertyReferences<'a>> {
        let ctx = self.ctx;
        let references = ctx
            .scoping()
            .get_resolved_references(symbol_id)
            .map(|reference| self.extract_from_expression(reference.node_id()))
            .collect();
        merge_property_references(references)
    }

    fn extract_from_call(
        &mut self,
        call: &CallExpression<'a>,
        call_id: NodeId,
        index: usize,
    ) -> Rc<PropertyReferences<'a>> {
        let Expression::Identifier(callee) = call.callee.without_parentheses() else {
            return Rc::new(PropertyReferences::Never);
        };
        if let Some((function_span, params)) = find_function(callee, self.ctx) {
            return self.extract_from_function_param(function_span, params, index);
        }
        if index == 0 {
            if self.to_ref_calls.contains(&call_id) {
                return Rc::new(to_ref_property_references(call, call_id));
            }
            if self.to_refs_calls.contains(&call_id) {
                return Rc::new(PropertyReferences::ToRefs(self.extract_from_expression(call_id)));
            }
        }
        Rc::new(PropertyReferences::Never)
    }

    fn extract_from_function_param(
        &mut self,
        function_span: Span,
        params: &'a FormalParameters<'a>,
        index: usize,
    ) -> Rc<PropertyReferences<'a>> {
        let key = (function_span, index);
        if let Some(cached) = self.function_cache.get(&key) {
            return Rc::clone(cached);
        }
        self.function_cache.insert(key, Rc::new(PropertyReferences::Never));
        let result = match params.items.get(index) {
            Some(param) => self.extract_from_pattern(Pattern::Binding(&param.pattern)),
            None => Rc::new(PropertyReferences::Never),
        };
        self.function_cache.insert(key, Rc::clone(&result));
        result
    }

    fn get_nest(
        &mut self,
        references: &PropertyReferences<'a>,
        name: &str,
    ) -> Rc<PropertyReferences<'a>> {
        match references {
            PropertyReferences::Any => Rc::new(PropertyReferences::Any),
            PropertyReferences::Never => Rc::new(PropertyReferences::Never),
            PropertyReferences::Member { node, name: member_name } => {
                if member_name == name {
                    self.extract_from_expression(*node)
                } else {
                    Rc::new(PropertyReferences::Never)
                }
            }
            PropertyReferences::Object(properties) => {
                let Some((_, values)) = properties.iter().find(|(key, _)| key == name) else {
                    return Rc::new(PropertyReferences::Never);
                };
                let nests = values.iter().map(|value| self.get_nest_from_pattern(*value)).collect();
                merge_property_references(nests)
            }
            PropertyReferences::Name { name: ref_name, to_ref_call } => {
                if ref_name == name {
                    let value = self.extract_from_expression(*to_ref_call);
                    self.get_nest(&value, "value")
                } else {
                    Rc::new(PropertyReferences::Never)
                }
            }
            PropertyReferences::ToRefs(base) => {
                let nest = self.get_nest(base, name);
                self.get_nest(&nest, "value")
            }
            PropertyReferences::Merge(references) => {
                let nests = references
                    .iter()
                    .filter(|reference| has_property(reference, name))
                    .map(|reference| self.get_nest(reference, name))
                    .collect();
                merge_property_references(nests)
            }
        }
    }

    fn get_nest_from_pattern(&mut self, pattern: Pattern<'a>) -> Rc<PropertyReferences<'a>> {
        match pattern.without_default() {
            Pattern::Binding(BindingPattern::ObjectPattern(object)) => {
                Rc::new(object_pattern_references(object))
            }
            Pattern::Target(AssignmentTarget::ObjectAssignmentTarget(object)) => {
                Rc::new(object_target_references(object))
            }
            pattern => match pattern.identifier(self.ctx) {
                Some((_, Some(symbol_id))) => self.extract_from_identifier(symbol_id),
                Some((_, None)) => Rc::new(PropertyReferences::Never),
                None => Rc::new(PropertyReferences::Any),
            },
        }
    }

    fn nest_nodes(&mut self, references: &PropertyReferences<'a>, name: &str) -> Vec<Nest<'a>> {
        match references {
            PropertyReferences::Member { node, name: member_name } if member_name == name => {
                vec![Nest::Expression(*node)]
            }
            PropertyReferences::Object(properties) => properties
                .iter()
                .filter(|(key, _)| key == name)
                .flat_map(|(_, values)| values.iter())
                .map(|value| Nest::Pattern(value.without_default()))
                .collect(),
            PropertyReferences::ToRefs(base) => {
                let nest = self.get_nest(base, name);
                self.nest_nodes(&nest, "value")
            }
            PropertyReferences::Merge(references) => {
                let mut nests = vec![];
                for reference in references {
                    if has_property(reference, name) {
                        nests.extend(self.nest_nodes(reference, name));
                    }
                }
                nests
            }
            _ => vec![],
        }
    }
}

fn has_property(references: &PropertyReferences<'_>, name: &str) -> bool {
    match references {
        PropertyReferences::Any => true,
        PropertyReferences::Never => false,
        PropertyReferences::Member { name: member_name, .. }
        | PropertyReferences::Name { name: member_name, .. } => member_name == name,
        PropertyReferences::Object(properties) => properties.iter().any(|(key, _)| key == name),
        PropertyReferences::ToRefs(base) => has_property(base, name),
        PropertyReferences::Merge(references) => {
            references.iter().any(|reference| has_property(reference, name))
        }
    }
}

fn all_properties(references: &PropertyReferences<'_>) -> Vec<String> {
    match references {
        PropertyReferences::Any | PropertyReferences::Never => vec![],
        PropertyReferences::Member { name, .. } | PropertyReferences::Name { name, .. } => {
            vec![name.clone()]
        }
        PropertyReferences::Object(properties) => {
            properties.iter().map(|(key, _)| key.clone()).collect()
        }
        PropertyReferences::ToRefs(base) => all_properties(base),
        PropertyReferences::Merge(references) => {
            let mut names: Vec<String> = vec![];
            for name in references.iter().flat_map(|reference| all_properties(reference)) {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            names
        }
    }
}

fn object_pattern_references<'a>(object: &'a ObjectPattern<'a>) -> PropertyReferences<'a> {
    let mut properties: Vec<(String, Vec<Pattern<'a>>)> = vec![];
    for prop in &object.properties {
        let Some(name) = property_key_name(&prop.key) else {
            return PropertyReferences::Any;
        };
        push_property(&mut properties, name, Pattern::Binding(&prop.value));
    }
    if object.rest.is_some() {
        return PropertyReferences::Any;
    }
    PropertyReferences::Object(properties)
}

fn object_target_references<'a>(object: &'a ObjectAssignmentTarget<'a>) -> PropertyReferences<'a> {
    let mut properties: Vec<(String, Vec<Pattern<'a>>)> = vec![];
    for prop in &object.properties {
        match prop {
            AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(prop) => {
                push_property(
                    &mut properties,
                    prop.binding.name.to_string(),
                    Pattern::TargetIdentifier(&prop.binding),
                );
            }
            AssignmentTargetProperty::AssignmentTargetPropertyProperty(prop) => {
                let Some(name) = property_key_name(&prop.name) else {
                    return PropertyReferences::Any;
                };
                push_property(&mut properties, name, Pattern::TargetMaybeDefault(&prop.binding));
            }
        }
    }
    if object.rest.is_some() {
        return PropertyReferences::Any;
    }
    PropertyReferences::Object(properties)
}

fn push_property<'a>(
    properties: &mut Vec<(String, Vec<Pattern<'a>>)>,
    name: String,
    value: Pattern<'a>,
) {
    if let Some((_, values)) = properties.iter_mut().find(|(key, _)| *key == name) {
        values.push(value);
    } else {
        properties.push((name, vec![value]));
    }
}

fn to_ref_property_references<'a>(
    call: &CallExpression<'a>,
    call_id: NodeId,
) -> PropertyReferences<'a> {
    let name = call.arguments.get(1).and_then(Argument::as_expression).and_then(|expr| match expr
        .without_parentheses()
    {
        expr @ (Expression::StringLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::TemplateLiteral(_)) => literal_property_name(expr),
        _ => None,
    });
    match name {
        Some(name) => PropertyReferences::Name { name, to_ref_call: call_id },
        None => PropertyReferences::Any,
    }
}

/// Mirrors upstream `isMaybeExternallyUsed` for an object property or array element.
fn is_maybe_externally_used(target: &AstNode<'_>, ctx: &LintContext<'_>) -> bool {
    match target.kind() {
        AstKind::ReturnStatement(_) => true,
        AstKind::ArrayExpression(_) => {
            is_maybe_externally_used(parent_skip_parens(ctx, target.id()), ctx)
        }
        AstKind::ObjectProperty(_) => {
            let object = ctx.nodes().parent_node(target.id());
            is_maybe_externally_used(parent_skip_parens(ctx, object.id()), ctx)
        }
        _ => false,
    }
}

fn find_function<'a>(
    callee: &IdentifierReference<'a>,
    ctx: &LintContext<'a>,
) -> Option<(Span, &'a FormalParameters<'a>)> {
    let symbol_id = ctx.scoping().get_reference(callee.reference_id()).symbol_id()?;
    if !ctx.scoping().symbol_redeclarations(symbol_id).is_empty() {
        return None;
    }
    let decl = ctx.nodes().get_node(ctx.scoping().symbol_declaration(symbol_id));
    match decl.kind() {
        AstKind::Function(function) if function.is_declaration() => {
            Some((function.span, &function.params))
        }
        AstKind::VariableDeclarator(declarator) => {
            let AstKind::VariableDeclaration(declaration) = ctx.nodes().parent_kind(decl.id())
            else {
                return None;
            };
            if declaration.kind != VariableDeclarationKind::Const
                || !matches!(declarator.id, BindingPattern::BindingIdentifier(_))
            {
                return None;
            }
            match declarator.init.as_ref()?.without_parentheses() {
                Expression::FunctionExpression(function) => Some((function.span, &function.params)),
                Expression::ArrowFunctionExpression(arrow) => Some((arrow.span, &arrow.params)),
                Expression::Identifier(ident) => find_function(ident, ctx),
                _ => None,
            }
        }
        _ => None,
    }
}

fn single_variable_declarator(symbol_id: SymbolId, ctx: &LintContext<'_>) -> Option<NodeId> {
    if !ctx.scoping().symbol_redeclarations(symbol_id).is_empty() {
        return None;
    }
    let decl = ctx.nodes().get_node(ctx.scoping().symbol_declaration(symbol_id));
    matches!(decl.kind(), AstKind::VariableDeclarator(_)).then_some(decl.id())
}

/// Upstream `isRefInit`: only report a variable whose own initializer is a step of the
/// chain from the factory call, so a later `foo = ref()` does not make `foo` reportable.
fn is_ref_init(data: &RefData, ctx: &LintContext<'_>) -> bool {
    let Some(declarator) = data.declarator else { return false };
    let AstKind::VariableDeclarator(decl) = ctx.nodes().kind(declarator) else { return false };
    decl.init.as_ref().is_some_and(|init| data.chain.contains(&init.without_parentheses().span()))
}

fn is_declared_const(data: &RefData, ctx: &LintContext<'_>) -> bool {
    data.declarator.is_some_and(|declarator| {
        matches!(
            ctx.nodes().parent_kind(declarator),
            AstKind::VariableDeclaration(decl) if decl.kind == VariableDeclarationKind::Const
        )
    })
}

fn is_reported_position(
    ident: &IdentifierReference<'_>,
    node_id: NodeId,
    data: &RefData,
    ctx: &LintContext<'_>,
) -> bool {
    let span = ident.span;
    let is_ident = |expr: &Expression<'_>| expr.without_parentheses().span() == span;
    let parent = parent_skip_parens(ctx, node_id);
    match parent.kind() {
        AstKind::IfStatement(stmt) => is_ident(&stmt.test),
        AstKind::SwitchStatement(stmt) => is_ident(&stmt.discriminant),
        AstKind::UnaryExpression(_)
        | AstKind::UpdateExpression(_)
        | AstKind::BinaryExpression(_) => true,
        AstKind::AssignmentExpression(assign) => {
            assign.operator != AssignmentOperator::Assign || assign.left.span() == span
        }
        AstKind::LogicalExpression(logical) => {
            is_ident(&logical.left) && is_declared_const(data, ctx)
        }
        AstKind::ConditionalExpression(cond) => is_ident(&cond.test),
        AstKind::TemplateLiteral(_) => {
            !matches!(ctx.nodes().parent_kind(parent.id()), AstKind::TaggedTemplateExpression(_))
        }
        AstKind::StaticMemberExpression(member) => {
            is_ident(&member.object) && !matches!(member.property.name.as_str(), "value" | "effect")
        }
        AstKind::ComputedMemberExpression(member) => {
            is_ident(&member.object)
                && literal_property_name(&member.expression)
                    .is_some_and(|name| name != "value" && name != "effect")
        }
        AstKind::CallExpression(call) => is_emit_payload(span, call, parent.id(), ctx),
        _ => false,
    }
}

/// Whether `span` is an identifier argument of an `emit('event', ...)` call made through
/// `defineEmits()` or the context argument of a Vue component's `setup()`.
fn is_emit_payload(
    span: Span,
    call: &CallExpression<'_>,
    call_id: NodeId,
    ctx: &LintContext<'_>,
) -> bool {
    let is_argument = call.arguments.iter().any(|arg| {
        matches!(arg.as_expression().map(Expression::without_parentheses), Some(Expression::Identifier(ident)) if ident.span == span)
    });
    if !is_argument {
        return false;
    }
    let first = call.arguments.first().and_then(Argument::as_expression);
    if !first.is_some_and(|first| is_string_literal(first.without_parentheses())) {
        return false;
    }

    let callee = call.callee.without_parentheses();
    if let Expression::Identifier(callee) = callee
        && resolve_symbol(callee, ctx)
            .is_some_and(|symbol_id| is_define_emits_binding(symbol_id, ctx))
    {
        return true;
    }

    let Some(vue_object) = innermost_vue_object(call_id, ctx) else { return false };
    setup_contexts(vue_object).any(|context| match context {
        SetupContext::Emit(emit) => {
            matches!(callee, Expression::Identifier(ident) if resolve_symbol(ident, ctx) == Some(emit))
        }
        SetupContext::Context(context) => callee.as_member_expression().is_some_and(|member| {
            member_static_name(member).as_deref() == Some("emit")
                && matches!(member.object().without_parentheses(), Expression::Identifier(ident) if resolve_symbol(ident, ctx) == Some(context))
        }),
    })
}

/// Upstream `getStaticPropertyName` for a member expression.
fn member_static_name(member: &MemberExpression<'_>) -> Option<String> {
    match member {
        MemberExpression::StaticMemberExpression(member) => Some(member.property.name.to_string()),
        MemberExpression::ComputedMemberExpression(member) => {
            literal_property_name(&member.expression)
        }
        MemberExpression::PrivateFieldExpression(_) => None,
    }
}

enum SetupContext {
    /// `setup(props, { emit })`: the binding of `emit`.
    Emit(SymbolId),
    /// `setup(props, ctx)`: the binding of `ctx`.
    Context(SymbolId),
}

fn setup_contexts<'a>(object: &'a ObjectExpression<'a>) -> impl Iterator<Item = SetupContext> + 'a {
    object.properties.iter().filter_map(|prop| {
        let params = match prop {
            ObjectPropertyKind::ObjectProperty(prop)
                if property_key_name(&prop.key).as_deref() == Some("setup") =>
            {
                match prop.value.without_parentheses() {
                    Expression::FunctionExpression(function) => &function.params,
                    Expression::ArrowFunctionExpression(arrow) => &arrow.params,
                    _ => return None,
                }
            }
            ObjectPropertyKind::MethodProperty(method)
                if property_key_name(&method.key).as_deref() == Some("setup") =>
            {
                &method.value.params
            }
            _ => return None,
        };
        match &params.items.get(1)?.pattern {
            BindingPattern::BindingIdentifier(ident) => {
                Some(SetupContext::Context(ident.symbol_id()))
            }
            BindingPattern::ObjectPattern(object) => {
                let emit = object
                    .properties
                    .iter()
                    .find(|prop| property_key_name(&prop.key).as_deref() == Some("emit"))?;
                let BindingPattern::BindingIdentifier(ident) = &emit.value else { return None };
                Some(SetupContext::Emit(ident.symbol_id()))
            }
            _ => None,
        }
    })
}

fn is_define_emits_binding(symbol_id: SymbolId, ctx: &LintContext<'_>) -> bool {
    let decl = ctx.nodes().get_node(ctx.scoping().symbol_declaration(symbol_id));
    let AstKind::VariableDeclarator(decl) = decl.kind() else { return false };
    matches!(decl.id, BindingPattern::BindingIdentifier(_))
        && decl.init.as_ref().is_some_and(|init| {
            matches!(init.without_parentheses(), Expression::CallExpression(call)
                if matches!(call.callee.without_parentheses(), Expression::Identifier(callee) if callee.name == "defineEmits"))
        })
}

/// The Vue options object whose traversal upstream `defineVueVisitor` would be inside
/// when visiting `node_id`.
fn innermost_vue_object<'a>(
    node_id: NodeId,
    ctx: &LintContext<'a>,
) -> Option<&'a ObjectExpression<'a>> {
    ctx.nodes().ancestors(node_id).find_map(|ancestor| match ancestor.kind() {
        AstKind::ObjectExpression(object) if is_vue_object(ancestor, object, ctx) => Some(object),
        _ => None,
    })
}

/// Port of upstream `getVueObjectType` (any non-null result).
fn is_vue_object(node: &AstNode<'_>, object: &ObjectExpression<'_>, ctx: &LintContext<'_>) -> bool {
    let mut parent = ctx.nodes().parent_node(node.id());
    while matches!(parent.kind(), AstKind::ParenthesizedExpression(_) | AstKind::TSAsExpression(_))
    {
        parent = ctx.nodes().parent_node(parent.id());
    }
    let is_object = |expr: Option<&Expression<'_>>| {
        expr.is_some_and(|expr| skip_ts_as(expr).span() == object.span)
    };
    let matched = match parent.kind() {
        AstKind::ExportDefaultDeclaration(export) => {
            is_vue_file(ctx)
                && is_object(export.declaration.as_expression())
                && ctx.frameworks_options() != FrameworkOptions::VueSetup
        }
        AstKind::CallExpression(call) => {
            is_vue_component_definition(call, ctx)
                && is_object(call.arguments.last().and_then(Argument::as_expression))
        }
        AstKind::NewExpression(new_expr) => {
            is_vue_instance(new_expr)
                && is_object(new_expr.arguments.first().and_then(Argument::as_expression))
        }
        _ => false,
    };
    matched || has_component_comment(object.span, ctx)
}

fn is_vue_file(ctx: &LintContext<'_>) -> bool {
    ctx.file_extension().is_some_and(|ext| ext == "vue" || ext == "jsx" || ext == "tsx")
}

fn skip_ts_as<'b, 'a>(expr: &'b Expression<'a>) -> &'b Expression<'a> {
    let mut expr = expr.without_parentheses();
    while let Expression::TSAsExpression(as_expr) = expr {
        expr = as_expr.expression.without_parentheses();
    }
    expr
}

fn is_object_argument(arguments: &[Argument<'_>]) -> bool {
    arguments
        .last()
        .and_then(Argument::as_expression)
        .is_some_and(|expr| matches!(skip_ts_as(expr), Expression::ObjectExpression(_)))
}

/// Port of upstream `getVueComponentDefinitionType` (any non-null result).
fn is_vue_component_definition(call: &CallExpression<'_>, ctx: &LintContext<'_>) -> bool {
    let callee = call.callee.without_parentheses();
    if let Some(member) = callee.as_member_expression() {
        let Expression::Identifier(object) = skip_ts_as(member.object()) else { return false };
        let Some(name) = member_static_name(member) else { return false };
        let allowed = if object.name == "Vue" {
            matches!(name.as_str(), "component" | "mixin" | "extend")
        } else {
            matches!(name.as_str(), "component" | "mixin")
        };
        return allowed && is_object_argument(&call.arguments);
    }
    let Expression::Identifier(callee) = callee else { return false };
    match callee.name.as_str() {
        "defineNuxtComponent" => is_object_argument(&call.arguments),
        "component" | "createApp" | "defineComponent" => {
            is_global_or_imported_from_vue(callee, ctx) && is_object_argument(&call.arguments)
        }
        _ => false,
    }
}

fn is_vue_instance(new_expr: &NewExpression<'_>) -> bool {
    matches!(new_expr.callee.without_parentheses(), Expression::Identifier(callee) if callee.name == "Vue")
        && new_expr
            .arguments
            .first()
            .and_then(Argument::as_expression)
            .is_some_and(|expr| matches!(skip_ts_as(expr), Expression::ObjectExpression(_)))
}

/// Port of upstream `isGlobalOrImportedFromVue`.
fn is_global_or_imported_from_vue(callee: &IdentifierReference<'_>, ctx: &LintContext<'_>) -> bool {
    const VUE_LIKE_PACKAGES: [&str; 3] = ["vue", "@vue/composition-api", "@nuxtjs/composition-api"];
    let Some(symbol_id) = resolve_symbol(callee, ctx) else { return true };
    let scoping = ctx.scoping();
    if !scoping.symbol_redeclarations(symbol_id).is_empty() {
        return true;
    }
    let decl = ctx.nodes().get_node(scoping.symbol_declaration(symbol_id));
    match decl.kind() {
        AstKind::ImportSpecifier(spec) => {
            let AstKind::ImportDeclaration(import) = ctx.nodes().parent_kind(decl.id()) else {
                return true;
            };
            let Some(source) = import.source.value.as_str() else { return false };
            VUE_LIKE_PACKAGES.contains(&source)
                || (source == "#imports" && spec.imported.name() == callee.name)
        }
        AstKind::VariableDeclarator(declarator) => {
            if let BindingPattern::ObjectPattern(_) = declarator.id
                && let Some(Expression::CallExpression(init)) =
                    declarator.init.as_ref().map(Expression::without_parentheses)
                && let Expression::Identifier(require) = &init.callee
                && require.name == "require"
            {
                let source = init
                    .arguments
                    .first()
                    .and_then(Argument::as_expression)
                    .filter(|expr| is_string_literal(expr))
                    .and_then(literal_property_name);
                return source.is_some_and(|source| {
                    VUE_LIKE_PACKAGES.contains(&source.as_str()) || source == "#imports"
                });
            }
            true
        }
        AstKind::Function(function) => !function.is_declaration(),
        AstKind::Class(_) | AstKind::CatchParameter(_) => false,
        _ => true,
    }
}

/// Upstream marks an object as a component with a `@vue/component` comment on the line
/// right above it.
fn has_component_comment(object_span: Span, ctx: &LintContext<'_>) -> bool {
    let source = ctx.source_text();
    let object_line = line_number(source, object_span.start);
    ctx.comments().iter().any(|comment| {
        comment.content_span().source_text(source).contains("@vue/component")
            && line_number(source, comment.span.end) + 1 == object_line
    })
}

fn line_number(source: &str, offset: u32) -> usize {
    let text = &source[..(offset as usize).min(source.len())];
    let bytes = text.as_bytes();
    bytes
        .iter()
        .enumerate()
        .filter(|&(i, &b)| b == b'\n' || (b == b'\r' && bytes.get(i + 1) != Some(&b'\n')))
        .count()
        + text.matches(['\u{2028}', '\u{2029}']).count()
}

fn resolve_symbol(ident: &IdentifierReference<'_>, ctx: &LintContext<'_>) -> Option<SymbolId> {
    ctx.scoping().get_reference(ident.reference_id()).symbol_id()
}

fn parent_skip_parens<'a, 'c>(ctx: &'c LintContext<'a>, node_id: NodeId) -> &'c AstNode<'a> {
    let mut parent = ctx.nodes().parent_node(node_id);
    while matches!(parent.kind(), AstKind::ParenthesizedExpression(_)) {
        parent = ctx.nodes().parent_node(parent.id());
    }
    parent
}

/// Upstream `isStringLiteral`: a string literal or a template literal without expressions.
fn is_string_literal(expr: &Expression<'_>) -> bool {
    match expr {
        Expression::StringLiteral(_) => true,
        Expression::TemplateLiteral(lit) => lit.expressions.is_empty(),
        _ => false,
    }
}

/// Upstream `getStringLiteralValue` for a computed key (`obj[key]`).
fn literal_property_name(expr: &Expression<'_>) -> Option<String> {
    match expr.without_parentheses() {
        Expression::StringLiteral(lit) => lit.value.as_str().map(ToString::to_string),
        Expression::NumericLiteral(lit) => Some(lit.value.to_string()),
        Expression::BooleanLiteral(lit) => Some(lit.value.to_string()),
        Expression::BigIntLiteral(lit) => Some(lit.value.to_string()),
        Expression::RegExpLiteral(lit) => Some(lit.regex.to_string()),
        Expression::TemplateLiteral(lit) => {
            lit.single_quasi().and_then(|quasi| quasi.as_str().map(ToString::to_string))
        }
        _ => None,
    }
}

/// `ReferenceTracker`'s `getStringIfConstant` for the literal keys it can resolve.
fn constant_property_name(expr: &Expression<'_>) -> Option<String> {
    match expr.without_parentheses() {
        Expression::NullLiteral(_) => Some("null".to_string()),
        expr => literal_property_name(expr),
    }
}

/// Upstream `getStaticPropertyName` for an object property key.
fn property_key_name(key: &PropertyKey<'_>) -> Option<String> {
    if let Some(expr) = key.as_expression() {
        return literal_property_name(expr);
    }
    key.literal_name().and_then(|name| name.as_str().map(ToString::to_string))
}

#[test]
fn test() {
    use std::path::PathBuf;

    use crate::tester::{ExpectFixTestCase, Tester};

    let pass = vec![
        (
            "
<script>                import { ref } from 'vue'
                const count = ref(0)
                console.log(count.value) // 0

                count.value++
                console.log(count.value) // 1
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                <script>
                  import { ref } from 'vue'
                  export default {
                    setup() {
                      const count = ref(0)
                      console.log(count.value) // 0

                      count.value++
                      console.log(count.value) // 1
                      return {
                        count
                      }
                    }
                  }
                </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                <script>
                  import { ref } from '@vue/composition-api'
                  export default {
                    setup() {
                      const count = ref(0)
                      console.log(count.value) // 0

                      count.value++
                      console.log(count.value) // 1
                      return {
                        count
                      }
                    }
                  }
                </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                import { ref } from 'vue'
                const count = ref(0)
                if (count.value) {}
                switch (count.value) {}
                var foo = -count.value
                var foo = +count.value
                count.value++
                count.value--
                count.value + 1
                1 - count.value
                count.value || other
                count.value && other
                var foo = count.value ? x : y
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                import { ref } from 'vue'
                const foo = ref(true)
                if (bar) foo
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                import { ref } from 'vue'
                const foo = ref(true)
                var a = other || foo // ignore
                var b = other && foo // ignore

                let bar = ref(true)
                var a = bar || other
                var b = bar || other
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                import { ref } from 'vue'
                let count = not_ref(0)

                count++
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                import { ref } from 'vue'
                const foo = ref(0)
                const bar = ref(0)
                var baz = x ? foo : bar
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                import { ref } from 'vue'
                // Probably wrong, but not checked by this rule.
                const {value} = ref(0)
                value++
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                import { ref } from 'vue'
                const count = ref(0)
                function foo() {
                  let count = 0
                  count++
                }
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                import { ref } from 'unknown'
                const count = ref(0)
                count++
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                import { ref } from 'vue'
                const count = ref
                count++
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                import { ref } from 'vue'
                const count = ref(0)
                foo = count
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                import { ref } from 'vue'
                const count = ref(0)
                const foo = count
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                    import { ref, computed, toRef, customRef, shallowRef } from 'vue'
                    const foo = shallowRef({})
                    foo[bar] = 123
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                    import { ref, computed, toRef, customRef, shallowRef } from 'vue'
                    const foo = shallowRef({})
                    const isComp = foo.effect
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                  import { ref } from 'vue'
                  let foo;

                  if (!foo) {
                    foo = ref(5);
                  }
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                  import { ref } from 'vue'
                  let foo = undefined;

                  if (!foo) {
                    foo = ref(5);
                  }
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                  import { ref } from 'vue'
                  const foo = ref(0)
                  func(foo)
                  function func(foo) {}
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                  import { ref } from 'vue'
                  const foo = ref(0)
                  tag`${foo}`
                  function tag(arr, ...args) {}
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                <script setup>
                const model = defineModel();
                console.log(model.value);
                function process() {
                  if (model.value) console.log('foo')
                }
                function update(value) {
                  model.value = value;
                }
                </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                <script setup>
                const [model, mod] = defineModel();
                console.log(model.value);
                function process() {
                  if (model.value) console.log('foo')
                }
                function update(value) {
                  model.value = value;
                }
                </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                <script setup>
                const emit = defineEmits(['test'])
                const [model, mod] = defineModel();

                function update() {
                  emit('test', model.value)
                }
                </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                <script>
                import { ref, defineComponent } from 'vue'

                export default defineComponent({
                  emits: ['incremented'],
                  setup(_, ctx) {
                    const counter = ref(0)

                    ctx.emit('incremented', counter.value)

                    return {
                      counter
                    }
                  }
                })
                </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                <script>
                import { ref, defineComponent } from 'vue'

                export default defineComponent({
                  emits: ['incremented'],
                  setup(_, { emit }) {
                    const counter = ref(0)

                    emit('incremented', counter.value)

                    return {
                      counter
                    }
                  }
                })
                </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                <script>
                import { ref, defineComponent } from 'vue'

                export default defineComponent({
                  emits: ['incremented'],
                  setup(_, { emit }) {
                    const counter = ref(0)

                    emit('incremented', counter.value, 'xxx')

                    return {
                      counter
                    }
                  }
                })
                </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                <script>
                import { ref, defineComponent } from 'vue'

                export default defineComponent({
                  emits: ['incremented'],
                  setup(_, { emit }) {
                    const counter = ref(0)

                    emit('incremented', 'xxx')

                    return {
                      counter
                    }
                  }
                })
                </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                <script>
                import { ref, defineComponent } from 'vue'

                export default defineComponent({
                  emits: ['incremented'],
                  setup(_, { emit }) {
                    const counter = ref(0)

                    emit('incremented')

                    return {
                      counter
                    }
                  }
                })
                </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        // === user-reported regressions (TDD failing tests, to be made pass by fixing the rule) ===
        // #1: triggerRef is a side-effectful function, NOT a factory. Return value is not a ref.
        (
            "
<script>
                import { ref, triggerRef } from 'vue'
                const foo = triggerRef
                foo()
                const bar = triggerRef(ref(0))
                bar++
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        // #2: setup(_, { foo }) — destructured prop is NOT `emit`, so passing a ref to `foo` is
        // NOT an emit-payload usage. Pass the ref directly (without `.value`) so the rule's
        // emit-arg detection would report it if `foo` were mistakenly treated as `emit`.
        (
            "
<script>
                import { ref, defineComponent } from 'vue'
                export default defineComponent({
                  setup(_, { foo }) {
                    const counter = ref(0)
                    foo('e', counter)
                    return { counter }
                  }
                })
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        // #4: `let foo = undefined; foo = ref(5); foo++` — upstream isRefInit requires init in defineChain;
        // `undefined` init is NOT a chain entry, so no usage of foo should be reported.
        (
            "
<script>
                import { ref } from 'vue'
                let foo = undefined
                foo = ref(5)
                foo++
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        // #6: local defineModel override is NOT the compiler macro.
        (
            "
<script>
                function defineModel() { return 0 }
                const x = defineModel()
                x++
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
const source = ref(1)
const other = ref(2)
let current = source
current + 1
current = other
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r#"<script lang="ts">
import { ref } from 'vue'
const count = ref(1)
const alias = count as typeof count
const direct = ref(1)!
alias + direct
</script>
"#,
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
let count = ref(1)
count + 1
count = ref(2)
count + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
const source = ref(1)
let current = source
current = source
current + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
import { defineComponent } from 'other'
defineComponent({
  setup(_, { emit }) {
    const count = ref(1)
    emit('ready', count)
  },
})
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { toRefs } from 'vue'
const [first] = toRefs(list)
first + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { toRefs } from 'vue'
const { count, ...rest } = toRefs(obj)
count + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"import { ref } from 'vue'
export function useCounter() {
  const count = ref<number>(0)
  count.value++
  return count
}
",
            None,
            None,
            Some(PathBuf::from("useCounter.ts")),
        ),
        (
            r"import { ref } from 'vue'
export default {
  setup(props, ctx) {
    const count = ref(1)
    ctx.emit('change', count)
  },
}
",
            None,
            None,
            Some(PathBuf::from("component.js")),
        ),
        (
            r"import { ref } from 'vue'
import { createApp } from 'other'
createApp({
  setup(_, { emit }) {
    const count = ref(1)
    emit('ready', count)
  },
})
",
            None,
            None,
            Some(PathBuf::from("createAppOther.js")),
        ),
        (
            r"import { ref, defineComponent } from 'vue'
defineComponent({
  setup(_, { emit }) {
    const count = ref(1)
    const inner = defineComponent({ setup() { emit('ready', count) } })
    return inner
  },
})
",
            None,
            None,
            Some(PathBuf::from("nestedVueObject.js")),
        ),
        (
            r"const { ref } = require('vue')
const count = ref(1)
count + 1
",
            None,
            None,
            Some(PathBuf::from("requireFactory.js")),
        ),
        (
            r"<script>
let count = ref(0)
count++
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
    ];

    let fail = vec![
        (
            "
<script>                  import { ref } from 'vue'
                  let count = ref(0)

                  count++ // error
                  console.log(count + 1) // error
                  console.log(1 + count) // error
                  </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                    import { ref } from 'vue'
                    export default {
                      setup() {
                        let count = ref(0)

                        count++ // error
                        console.log(count + 1) // error
                        console.log(1 + count) // error
                        return {
                          count
                        }
                      }
                    }
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                    import { ref } from '@vue/composition-api'
                    export default {
                      setup() {
                        let count = ref(0)

                        count++ // error
                        console.log(count + 1) // error
                        console.log(1 + count) // error
                        return {
                          count
                        }
                      }
                    }
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                  import { ref } from 'vue'
                  const foo = ref(true)
                  if (foo) {
                    //
                  }
                  </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                  import { ref } from 'vue'
                  const foo = ref(true)
                  switch (foo) {
                    //
                  }
                  </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                  import { ref } from 'vue'
                  const foo = ref(0)
                  var a = -foo
                  var b = +foo
                  var c = !foo
                  var d = ~foo
                  </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                  import { ref } from 'vue'
                  let foo = ref(0)
                  foo += 1
                  foo -= 1
                  baz += foo
                  baz -= foo
                  </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                  import { ref } from 'vue'
                  const foo = ref(true)
                  var a = foo || other
                  var b = foo && other
                  </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>                  import { ref } from 'vue'
                  let foo = ref(true)
                  var a = foo ? x : y
                  </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                    import { ref } from 'vue'
                    let count = ref(0)
                    export default {
                      setup() {
                        count++ // error
                        console.log(count + 1) // error
                        console.log(1 + count) // error
                        return {
                          count
                        }
                      }
                    }
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                    import { ref, computed, toRef, customRef, shallowRef } from 'vue'
                    let count = ref(0)
                    let cntcnt = computed(()=>count.value+count.value)

                    const state = reactive({
                      foo: 1,
                      bar: 2
                    })

                    const fooRef = toRef(state, 'foo')

                    let value = 'hello'
                    const cref = customRef((track, trigger) => {
                      return {
                        get() {
                          track()
                          return value
                        },
                        set(newValue) {
                          clearTimeout(timeout)
                          timeout = setTimeout(() => {
                            value = newValue
                            trigger()
                          }, delay)
                        }
                      }
                    })

                    const foo = shallowRef({})

                    count++ // error
                    cntcnt++ // error

                    const s = `${fooRef} : ${cref}` // error x 2

                    const n = foo + 1 // error
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                    import { ref, computed, toRef, customRef, shallowRef } from 'vue'
                    const foo = shallowRef({})
                    foo.bar = 123
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                    import { ref } from 'vue'
                    const foo = ref(123)
                    const bar = foo?.bar
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                  import { ref } from 'vue'
                  let foo = undefined;

                  if (!foo) {
                    foo = ref(5);
                  }
                  let bar = foo;
                  bar = 4;
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                  let model = defineModel();
                  console.log(model);
                  function process() {
                    if (model) console.log('foo')
                  }
                  function update(value) {
                    model = value;
                  }
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script setup>
                  let [model, mod] = defineModel();
                  console.log(model);
                  function process() {
                    if (model) console.log('foo')
                  }
                  function update(value) {
                    model = value;
                  }
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script setup>
                  import { ref } from 'vue'
                  const emits = defineEmits(['test'])
                  const count = ref(0)

                  function update() {
                    emits('test', count)
                  }
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                  import { ref, defineComponent } from 'vue'

                  export default defineComponent({
                    emits: ['incremented'],
                    setup(_, ctx) {
                      const counter = ref(0)

                      ctx.emit('incremented', counter)

                      return {
                        counter
                      }
                    }
                  })
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                  import { ref, defineComponent } from 'vue'

                  export default defineComponent({
                    emits: ['incremented'],
                    setup(_, { emit }) {
                      const counter = ref(0)

                      emit('incremented', counter)

                      return {
                        counter
                      }
                    }
                  })
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                  <script>
                  import { ref, defineComponent } from 'vue'

                  export default defineComponent({
                    emits: ['incremented'],
                    setup(_, { emit }) {
                      const counter = ref(0)

                      emit('incremented', 'xxx', counter)

                      return {
                        counter
                      }
                    }
                  })
                  </script>

",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"
<script>
                  let count = ref(0)

                  count++ // error
                  console.log(count + 1) // error
                  console.log(1 + count) // error
                  </script>
",
            None,
            Some(serde_json::json!({ "globals": { "ref": "readonly" } })),
            Some(PathBuf::from("test.vue")),
        ),
        // === user-reported regressions (TDD failing tests, to be made pass by fixing the rule) ===
        // #3: toRefs object destructure — each destructured property is a ref.
        (
            "
<script>
                import { toRefs } from 'vue'
                const state = { count: 0 }
                const { count } = toRefs(state)
                count++
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        // #5: foo['bar'] computed member with a string literal key — upstream uses
        // getStaticPropertyName, so foo['bar'] is reported the same as foo.bar.
        (
            "
<script>
                import { ref } from 'vue'
                const foo = ref(0)
                foo['bar']
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        // #7: emit('e', (count)) — parenthesised identifier argument; upstream sees through parens.
        (
            "
<script>
                import { ref, defineComponent } from 'vue'
                export default defineComponent({
                  emits: ['e'],
                  setup(_, { emit }) {
                    const count = ref(0)
                    emit('e', (count))
                    return { count }
                  }
                })
                </script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r#"<script lang="ts">
import { ref } from 'vue'
const make = ref as typeof ref
const count = make(1)
count + 1
</script>
"#,
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
let current = ref(1)
const original = current
current = ref(2)
current + 1
original + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
const count = ref(1)
count[0]
count[`fixed`]
count[true]
count[null]
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
let make
make = ref
const count = make(1)
count + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
const make = (other, ref)
const count = make(1)
count + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref as make, useTemplateRef } from 'vue'
const count = make(1)
const node = useTemplateRef('node')
count + node
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import * as Vue from 'vue'
const make = Vue['ref']
const { shallowRef: shallow } = Vue
const a = Vue.ref(1)
const b = make(1)
const c = shallow(1)
a + b + c
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { computed } from '@nuxtjs/composition-api'
const count = computed(fn)
count + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
const make = condition ? ref : fallback
const count = make(1)
count + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
const count = (ref(1))
if (((count))) {}
(count) + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
let make = ref
make = unrelated
const count = make(1)
count + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
export default defineNuxtComponent({
  setup: (props, { emit: signal }) => {
    const count = ref(1)
    signal('ready', count)
  },
})
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
export default defineComponent({
  setup(props, ctx) {
    const count = ref(1)
    ctx['emit'](`update`, count)
    ctx.emit(name, count)
  },
})
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { toRefs } from 'vue'
const record = toRefs(obj)
const x = record.x
x + 1
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"import { ref } from 'vue'
export function useCounter() {
  const count = ref(0)
  if (count) {}
  return count + 1
}
",
            None,
            None,
            Some(PathBuf::from("useCounter.js")),
        ),
        (
            r"import { ref, type Ref } from 'vue'
export function useCounter(): Ref<number> {
  const count = ref<number>(0)
  count++
  return count
}
",
            None,
            None,
            Some(PathBuf::from("useCounter.ts")),
        ),
        (
            r"import * as Vue from 'vue'
let make
;({ ref: make } = Vue)
const count = make(1)
count + 1
",
            None,
            None,
            Some(PathBuf::from("assignmentTargetFactory.js")),
        ),
        (
            r"import { ref } from 'vue'
export default {
  setup(_, ctx) {
    const count = ref(1)
    ctx.emit('ready', count)
  },
}
",
            None,
            None,
            Some(PathBuf::from("componentJsx.jsx")),
        ),
        (
            r"import { ref } from 'vue'
export default {
  setup(_, ctx) {
    const count = ref(1)
    ctx.emit('ready', count)
  },
}
",
            None,
            None,
            Some(PathBuf::from("componentTsx.tsx")),
        ),
        (
            r"import { ref, createApp } from 'vue'
createApp({
  setup(_, { emit }) {
    const count = ref(1)
    emit('ready', count)
  },
})
",
            None,
            None,
            Some(PathBuf::from("createAppVue.js")),
        ),
        (
            r"import { ref } from 'vue'
function f(make = ref) {
  const count = make(1)
  return count + 1
}
",
            None,
            None,
            Some(PathBuf::from("defaultParamFactory.js")),
        ),
        (
            r"let model
;[model] = defineModel()
model + 1
const [direct] = defineModel()
direct + 1
",
            None,
            None,
            Some(PathBuf::from("defineModelAssign.js")),
        ),
        (
            r"import { ref, defineComponent } from 'vue'
defineComponent({
  setup(_, { emit }) {
    const count = ref(1)
    emit(`ready-${1}`, count)
    emit('ready', (count))
  },
})
",
            None,
            None,
            Some(PathBuf::from("emitNonLiteral.js")),
        ),
        (
            r"import { ref, defineComponent } from 'vue'
defineComponent({
  setup: function (props, ctx = {}) {
    const count = ref(1)
    ctx.emit('ready', count)
  },
})
",
            None,
            None,
            Some(PathBuf::from("setupDefaultContext.js")),
        ),
        (
            r"<script setup>
import { ref } from 'vue'
const emit = defineEmits(['ready'])
const count = ref(1)
emit('ready', count)
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script setup>
import { useTemplateRef } from 'vue'
const input = useTemplateRef('input')
if (input) {}
</script>
",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"import { toRefs } from 'vue'
const useX = (r) => {
  const x = r.x
  return x + 1
}
const state = toRefs(obj)
useX(state)
",
            None,
            None,
            Some(PathBuf::from("toRefsArrowParam.js")),
        ),
        (
            r"import { toRefs } from 'vue'
function useX(r) {
  const x = r.x
  return x + 1
}
const state = toRefs(obj)
useX(state)
",
            None,
            None,
            Some(PathBuf::from("toRefsFunctionParam.js")),
        ),
        (
            r"import { toRefs } from 'vue'
const state = toRefs(obj)
const nested = toRefs(state)
const y = nested.a
const z = y.value
z + 1
y + 1
",
            None,
            None,
            Some(PathBuf::from("toRefsNested.js")),
        ),
        (
            r"import { ref } from 'vue'
Vue.extend({
  setup(_, ctx) {
    const count = ref(1)
    ctx.emit('ready', count)
  },
})
",
            None,
            None,
            Some(PathBuf::from("vueExtend.js")),
        ),
    ];

    let fix = vec![
        (
            "
<script>
                  import { ref } from 'vue'
                  let count = ref(0)

                  count++ // error
                  console.log(count + 1) // error
                  console.log(1 + count) // error
                  </script>
",
            "
<script>
                  import { ref } from 'vue'
                  let count = ref(0)

                  count.value++ // error
                  console.log(count.value + 1) // error
                  console.log(1 + count.value) // error
                  </script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script>
                    import { ref } from 'vue'
                    export default {
                      setup() {
                        let count = ref(0)

                        count++ // error
                        console.log(count + 1) // error
                        console.log(1 + count) // error
                        return {
                          count
                        }
                      }
                    }
                  </script>

",
            "

                  <script>
                    import { ref } from 'vue'
                    export default {
                      setup() {
                        let count = ref(0)

                        count.value++ // error
                        console.log(count.value + 1) // error
                        console.log(1 + count.value) // error
                        return {
                          count
                        }
                      }
                    }
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script>
                    import { ref } from '@vue/composition-api'
                    export default {
                      setup() {
                        let count = ref(0)

                        count++ // error
                        console.log(count + 1) // error
                        console.log(1 + count) // error
                        return {
                          count
                        }
                      }
                    }
                  </script>

",
            "

                  <script>
                    import { ref } from '@vue/composition-api'
                    export default {
                      setup() {
                        let count = ref(0)

                        count.value++ // error
                        console.log(count.value + 1) // error
                        console.log(1 + count.value) // error
                        return {
                          count
                        }
                      }
                    }
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>
                  import { ref } from 'vue'
                  const foo = ref(true)
                  if (foo) {
                    //
                  }
                  </script>
",
            "
<script>
                  import { ref } from 'vue'
                  const foo = ref(true)
                  if (foo.value) {
                    //
                  }
                  </script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>
                  import { ref } from 'vue'
                  const foo = ref(true)
                  switch (foo) {
                    //
                  }
                  </script>
",
            "
<script>
                  import { ref } from 'vue'
                  const foo = ref(true)
                  switch (foo.value) {
                    //
                  }
                  </script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>
                  import { ref } from 'vue'
                  const foo = ref(0)
                  var a = -foo
                  var b = +foo
                  var c = !foo
                  var d = ~foo
                  </script>
",
            "
<script>
                  import { ref } from 'vue'
                  const foo = ref(0)
                  var a = -foo.value
                  var b = +foo.value
                  var c = !foo.value
                  var d = ~foo.value
                  </script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>
                  import { ref } from 'vue'
                  let foo = ref(0)
                  foo += 1
                  foo -= 1
                  baz += foo
                  baz -= foo
                  </script>
",
            "
<script>
                  import { ref } from 'vue'
                  let foo = ref(0)
                  foo.value += 1
                  foo.value -= 1
                  baz += foo.value
                  baz -= foo.value
                  </script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>
                  import { ref } from 'vue'
                  const foo = ref(true)
                  var a = foo || other
                  var b = foo && other
                  </script>
",
            "
<script>
                  import { ref } from 'vue'
                  const foo = ref(true)
                  var a = foo.value || other
                  var b = foo.value && other
                  </script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
<script>
                  import { ref } from 'vue'
                  let foo = ref(true)
                  var a = foo ? x : y
                  </script>
",
            "
<script>
                  import { ref } from 'vue'
                  let foo = ref(true)
                  var a = foo.value ? x : y
                  </script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script>
                    import { ref } from 'vue'
                    let count = ref(0)
                    export default {
                      setup() {
                        count++ // error
                        console.log(count + 1) // error
                        console.log(1 + count) // error
                        return {
                          count
                        }
                      }
                    }
                  </script>

",
            "

                  <script>
                    import { ref } from 'vue'
                    let count = ref(0)
                    export default {
                      setup() {
                        count.value++ // error
                        console.log(count.value + 1) // error
                        console.log(1 + count.value) // error
                        return {
                          count
                        }
                      }
                    }
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script>
                    import { ref, computed, toRef, customRef, shallowRef } from 'vue'
                    let count = ref(0)
                    let cntcnt = computed(()=>count.value+count.value)

                    const state = reactive({
                      foo: 1,
                      bar: 2
                    })

                    const fooRef = toRef(state, 'foo')

                    let value = 'hello'
                    const cref = customRef((track, trigger) => {
                      return {
                        get() {
                          track()
                          return value
                        },
                        set(newValue) {
                          clearTimeout(timeout)
                          timeout = setTimeout(() => {
                            value = newValue
                            trigger()
                          }, delay)
                        }
                      }
                    })

                    const foo = shallowRef({})

                    count++ // error
                    cntcnt++ // error

                    const s = `${fooRef} : ${cref}` // error x 2

                    const n = foo + 1 // error
                  </script>

",
            "

                  <script>
                    import { ref, computed, toRef, customRef, shallowRef } from 'vue'
                    let count = ref(0)
                    let cntcnt = computed(()=>count.value+count.value)

                    const state = reactive({
                      foo: 1,
                      bar: 2
                    })

                    const fooRef = toRef(state, 'foo')

                    let value = 'hello'
                    const cref = customRef((track, trigger) => {
                      return {
                        get() {
                          track()
                          return value
                        },
                        set(newValue) {
                          clearTimeout(timeout)
                          timeout = setTimeout(() => {
                            value = newValue
                            trigger()
                          }, delay)
                        }
                      }
                    })

                    const foo = shallowRef({})

                    count.value++ // error
                    cntcnt.value++ // error

                    const s = `${fooRef.value} : ${cref.value}` // error x 2

                    const n = foo.value + 1 // error
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script>
                    import { ref, computed, toRef, customRef, shallowRef } from 'vue'
                    const foo = shallowRef({})
                    foo.bar = 123
                  </script>

",
            "

                  <script>
                    import { ref, computed, toRef, customRef, shallowRef } from 'vue'
                    const foo = shallowRef({})
                    foo.value.bar = 123
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script>
                    import { ref } from 'vue'
                    const foo = ref(123)
                    const bar = foo?.bar
                  </script>

",
            "

                  <script>
                    import { ref } from 'vue'
                    const foo = ref(123)
                    const bar = foo.value?.bar
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script>
                  import { ref } from 'vue'
                  let foo = undefined;

                  if (!foo) {
                    foo = ref(5);
                  }
                  let bar = foo;
                  bar = 4;
                  </script>

",
            "

                  <script>
                  import { ref } from 'vue'
                  let foo = undefined;

                  if (!foo) {
                    foo = ref(5);
                  }
                  let bar = foo;
                  bar.value = 4;
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script>
                  let model = defineModel();
                  console.log(model);
                  function process() {
                    if (model) console.log('foo')
                  }
                  function update(value) {
                    model = value;
                  }
                  </script>

",
            "

                  <script>
                  let model = defineModel();
                  console.log(model);
                  function process() {
                    if (model.value) console.log('foo')
                  }
                  function update(value) {
                    model.value = value;
                  }
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script setup>
                  let [model, mod] = defineModel();
                  console.log(model);
                  function process() {
                    if (model) console.log('foo')
                  }
                  function update(value) {
                    model = value;
                  }
                  </script>

",
            "

                  <script setup>
                  let [model, mod] = defineModel();
                  console.log(model);
                  function process() {
                    if (model.value) console.log('foo')
                  }
                  function update(value) {
                    model.value = value;
                  }
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script setup>
                  import { ref } from 'vue'
                  const emits = defineEmits(['test'])
                  const count = ref(0)

                  function update() {
                    emits('test', count)
                  }
                  </script>

",
            "

                  <script setup>
                  import { ref } from 'vue'
                  const emits = defineEmits(['test'])
                  const count = ref(0)

                  function update() {
                    emits('test', count.value)
                  }
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script>
                  import { ref, defineComponent } from 'vue'

                  export default defineComponent({
                    emits: ['incremented'],
                    setup(_, ctx) {
                      const counter = ref(0)

                      ctx.emit('incremented', counter)

                      return {
                        counter
                      }
                    }
                  })
                  </script>

",
            "

                  <script>
                  import { ref, defineComponent } from 'vue'

                  export default defineComponent({
                    emits: ['incremented'],
                    setup(_, ctx) {
                      const counter = ref(0)

                      ctx.emit('incremented', counter.value)

                      return {
                        counter
                      }
                    }
                  })
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script>
                  import { ref, defineComponent } from 'vue'

                  export default defineComponent({
                    emits: ['incremented'],
                    setup(_, { emit }) {
                      const counter = ref(0)

                      emit('incremented', counter)

                      return {
                        counter
                      }
                    }
                  })
                  </script>

",
            "

                  <script>
                  import { ref, defineComponent } from 'vue'

                  export default defineComponent({
                    emits: ['incremented'],
                    setup(_, { emit }) {
                      const counter = ref(0)

                      emit('incremented', counter.value)

                      return {
                        counter
                      }
                    }
                  })
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "

                  <script>
                  import { ref, defineComponent } from 'vue'

                  export default defineComponent({
                    emits: ['incremented'],
                    setup(_, { emit }) {
                      const counter = ref(0)

                      emit('incremented', 'xxx', counter)

                      return {
                        counter
                      }
                    }
                  })
                  </script>

",
            "

                  <script>
                  import { ref, defineComponent } from 'vue'

                  export default defineComponent({
                    emits: ['incremented'],
                    setup(_, { emit }) {
                      const counter = ref(0)

                      emit('incremented', 'xxx', counter.value)

                      return {
                        counter
                      }
                    }
                  })
                  </script>

",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r#"<script lang="ts">
import { ref } from 'vue'
const make = ref as typeof ref
const count = make(1)
count + 1
</script>
"#,
            r#"<script lang="ts">
import { ref } from 'vue'
const make = ref as typeof ref
const count = make(1)
count.value + 1
</script>
"#,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
let current = ref(1)
const original = current
current = ref(2)
current + 1
original + 1
</script>
",
            r"<script>
import { ref } from 'vue'
let current = ref(1)
const original = current
current = ref(2)
current + 1
original.value + 1
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
const count = ref(1)
count[0]
count[`fixed`]
count[true]
count[null]
</script>
",
            r"<script>
import { ref } from 'vue'
const count = ref(1)
count.value[0]
count.value[`fixed`]
count.value[true]
count[null]
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
let make
make = ref
const count = make(1)
count + 1
</script>
",
            r"<script>
import { ref } from 'vue'
let make
make = ref
const count = make(1)
count.value + 1
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
const make = (other, ref)
const count = make(1)
count + 1
</script>
",
            r"<script>
import { ref } from 'vue'
const make = (other, ref)
const count = make(1)
count.value + 1
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref as make, useTemplateRef } from 'vue'
const count = make(1)
const node = useTemplateRef('node')
count + node
</script>
",
            r"<script>
import { ref as make, useTemplateRef } from 'vue'
const count = make(1)
const node = useTemplateRef('node')
count.value + node.value
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import * as Vue from 'vue'
const make = Vue['ref']
const { shallowRef: shallow } = Vue
const a = Vue.ref(1)
const b = make(1)
const c = shallow(1)
a + b + c
</script>
",
            r"<script>
import * as Vue from 'vue'
const make = Vue['ref']
const { shallowRef: shallow } = Vue
const a = Vue.ref(1)
const b = make(1)
const c = shallow(1)
a.value + b.value + c.value
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { computed } from '@nuxtjs/composition-api'
const count = computed(fn)
count + 1
</script>
",
            r"<script>
import { computed } from '@nuxtjs/composition-api'
const count = computed(fn)
count.value + 1
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
const make = condition ? ref : fallback
const count = make(1)
count + 1
</script>
",
            r"<script>
import { ref } from 'vue'
const make = condition ? ref : fallback
const count = make(1)
count.value + 1
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
const count = (ref(1))
if (((count))) {}
(count) + 1
</script>
",
            r"<script>
import { ref } from 'vue'
const count = (ref(1))
if (((count.value))) {}
(count.value) + 1
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
let make = ref
make = unrelated
const count = make(1)
count + 1
</script>
",
            r"<script>
import { ref } from 'vue'
let make = ref
make = unrelated
const count = make(1)
count.value + 1
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
export default defineNuxtComponent({
  setup: (props, { emit: signal }) => {
    const count = ref(1)
    signal('ready', count)
  },
})
</script>
",
            r"<script>
import { ref } from 'vue'
export default defineNuxtComponent({
  setup: (props, { emit: signal }) => {
    const count = ref(1)
    signal('ready', count.value)
  },
})
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { ref } from 'vue'
export default defineComponent({
  setup(props, ctx) {
    const count = ref(1)
    ctx['emit'](`update`, count)
    ctx.emit(name, count)
  },
})
</script>
",
            r"<script>
import { ref } from 'vue'
export default defineComponent({
  setup(props, ctx) {
    const count = ref(1)
    ctx['emit'](`update`, count.value)
    ctx.emit(name, count)
  },
})
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script>
import { toRefs } from 'vue'
const record = toRefs(obj)
const x = record.x
x + 1
</script>
",
            r"<script>
import { toRefs } from 'vue'
const record = toRefs(obj)
const x = record.x
x.value + 1
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"import { ref } from 'vue'
export function useCounter() {
  const count = ref(0)
  if (count) {}
  return count + 1
}
",
            r"import { ref } from 'vue'
export function useCounter() {
  const count = ref(0)
  if (count.value) {}
  return count.value + 1
}
",
            None,
            Some(PathBuf::from("useCounter.js")),
        ),
        (
            r"import { ref, type Ref } from 'vue'
export function useCounter(): Ref<number> {
  const count = ref<number>(0)
  count++
  return count
}
",
            r"import { ref, type Ref } from 'vue'
export function useCounter(): Ref<number> {
  const count = ref<number>(0)
  count.value++
  return count
}
",
            None,
            Some(PathBuf::from("useCounter.ts")),
        ),
        (
            r"import * as Vue from 'vue'
let make
;({ ref: make } = Vue)
const count = make(1)
count + 1
",
            r"import * as Vue from 'vue'
let make
;({ ref: make } = Vue)
const count = make(1)
count.value + 1
",
            None,
            Some(PathBuf::from("assignmentTargetFactory.js")),
        ),
        (
            r"import { ref } from 'vue'
export default {
  setup(_, ctx) {
    const count = ref(1)
    ctx.emit('ready', count)
  },
}
",
            r"import { ref } from 'vue'
export default {
  setup(_, ctx) {
    const count = ref(1)
    ctx.emit('ready', count.value)
  },
}
",
            None,
            Some(PathBuf::from("componentJsx.jsx")),
        ),
        (
            r"import { ref } from 'vue'
export default {
  setup(_, ctx) {
    const count = ref(1)
    ctx.emit('ready', count)
  },
}
",
            r"import { ref } from 'vue'
export default {
  setup(_, ctx) {
    const count = ref(1)
    ctx.emit('ready', count.value)
  },
}
",
            None,
            Some(PathBuf::from("componentTsx.tsx")),
        ),
        (
            r"import { ref, createApp } from 'vue'
createApp({
  setup(_, { emit }) {
    const count = ref(1)
    emit('ready', count)
  },
})
",
            r"import { ref, createApp } from 'vue'
createApp({
  setup(_, { emit }) {
    const count = ref(1)
    emit('ready', count.value)
  },
})
",
            None,
            Some(PathBuf::from("createAppVue.js")),
        ),
        (
            r"import { ref } from 'vue'
function f(make = ref) {
  const count = make(1)
  return count + 1
}
",
            r"import { ref } from 'vue'
function f(make = ref) {
  const count = make(1)
  return count.value + 1
}
",
            None,
            Some(PathBuf::from("defaultParamFactory.js")),
        ),
        (
            r"let model
;[model] = defineModel()
model + 1
const [direct] = defineModel()
direct + 1
",
            r"let model
;[model] = defineModel()
model + 1
const [direct] = defineModel()
direct.value + 1
",
            None,
            Some(PathBuf::from("defineModelAssign.js")),
        ),
        (
            r"import { ref, defineComponent } from 'vue'
defineComponent({
  setup(_, { emit }) {
    const count = ref(1)
    emit(`ready-${1}`, count)
    emit('ready', (count))
  },
})
",
            r"import { ref, defineComponent } from 'vue'
defineComponent({
  setup(_, { emit }) {
    const count = ref(1)
    emit(`ready-${1}`, count)
    emit('ready', (count.value))
  },
})
",
            None,
            Some(PathBuf::from("emitNonLiteral.js")),
        ),
        (
            r"import { ref, defineComponent } from 'vue'
defineComponent({
  setup: function (props, ctx = {}) {
    const count = ref(1)
    ctx.emit('ready', count)
  },
})
",
            r"import { ref, defineComponent } from 'vue'
defineComponent({
  setup: function (props, ctx = {}) {
    const count = ref(1)
    ctx.emit('ready', count.value)
  },
})
",
            None,
            Some(PathBuf::from("setupDefaultContext.js")),
        ),
        (
            r"<script setup>
import { ref } from 'vue'
const emit = defineEmits(['ready'])
const count = ref(1)
emit('ready', count)
</script>
",
            r"<script setup>
import { ref } from 'vue'
const emit = defineEmits(['ready'])
const count = ref(1)
emit('ready', count.value)
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"<script setup>
import { useTemplateRef } from 'vue'
const input = useTemplateRef('input')
if (input) {}
</script>
",
            r"<script setup>
import { useTemplateRef } from 'vue'
const input = useTemplateRef('input')
if (input.value) {}
</script>
",
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            r"import { toRefs } from 'vue'
const useX = (r) => {
  const x = r.x
  return x + 1
}
const state = toRefs(obj)
useX(state)
",
            r"import { toRefs } from 'vue'
const useX = (r) => {
  const x = r.x
  return x.value + 1
}
const state = toRefs(obj)
useX(state)
",
            None,
            Some(PathBuf::from("toRefsArrowParam.js")),
        ),
        (
            r"import { toRefs } from 'vue'
function useX(r) {
  const x = r.x
  return x + 1
}
const state = toRefs(obj)
useX(state)
",
            r"import { toRefs } from 'vue'
function useX(r) {
  const x = r.x
  return x.value + 1
}
const state = toRefs(obj)
useX(state)
",
            None,
            Some(PathBuf::from("toRefsFunctionParam.js")),
        ),
        (
            r"import { toRefs } from 'vue'
const state = toRefs(obj)
const nested = toRefs(state)
const y = nested.a
const z = y.value
z + 1
y + 1
",
            r"import { toRefs } from 'vue'
const state = toRefs(obj)
const nested = toRefs(state)
const y = nested.a
const z = y.value
z.value + 1
y.value + 1
",
            None,
            Some(PathBuf::from("toRefsNested.js")),
        ),
        (
            r"import { ref } from 'vue'
Vue.extend({
  setup(_, ctx) {
    const count = ref(1)
    ctx.emit('ready', count)
  },
})
",
            r"import { ref } from 'vue'
Vue.extend({
  setup(_, ctx) {
    const count = ref(1)
    ctx.emit('ready', count.value)
  },
})
",
            None,
            Some(PathBuf::from("vueExtend.js")),
        ),
    ];

    let mut fix: Vec<ExpectFixTestCase> = fix.into_iter().map(Into::into).collect();
    fix.push(
        (
            "
<script>
                  let count = ref(0)

                  count++ // error
                  console.log(count + 1) // error
                  console.log(1 + count) // error
                  </script>
",
            "
<script>
                  let count = ref(0)

                  count.value++ // error
                  console.log(count.value + 1) // error
                  console.log(1 + count.value) // error
                  </script>
",
            None,
            Some(PathBuf::from("test.vue")),
            Some(serde_json::json!({ "globals": { "ref": "readonly" } })),
        )
            .into(),
    );

    Tester::new(NoRefAsOperand::NAME, NoRefAsOperand::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
