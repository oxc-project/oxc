use rustc_hash::{FxHashMap, FxHashSet};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oxc_ast::{AstKind, ast::*};
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{Reference, ScopeFlags, ScopeId, SymbolId};
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct RequireAtomicUpdates {
    /// Ignore writes to object properties.
    allow_properties: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports writes to shared variables that may depend on a value read
    /// before an async function or generator suspended.
    ///
    /// ### Why is this bad?
    ///
    /// Another invocation can change the value during the suspension.
    /// Writing a result based on the old value can lose that change.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// let total = 0;
    /// async function add() {
    ///   total += await getAmount();
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// let total = 0;
    /// async function add() {
    ///   const amount = await getAmount();
    ///   total += amount;
    /// }
    /// ```
    RequireAtomicUpdates,
    eslint,
    nursery,
    config = RequireAtomicUpdates,
    version = "next",
    short_description =
        "Disallow assignments based on potentially outdated values after suspension.",
);

impl Rule for RequireAtomicUpdates {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        serde_json::from_value::<DefaultRuleConfig<Self>>(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::Function(f) if f.r#async || f.generator => {
                if let Some(body) = &f.body {
                    let mut candidates = Candidates::new(ctx);
                    candidates.visit_function_body(body);
                    if candidates.suspends && !candidates.targets.is_empty() {
                        Analysis::new(ctx, f.scope_id(), candidates.targets, self.allow_properties)
                            .analyze(|a| a.visit_function_body(body));
                    }
                }
            }
            AstKind::ArrowFunctionExpression(f) if f.r#async => {
                let mut candidates = Candidates::new(ctx);
                candidates.visit_arrow_function_body(&f.body);
                if candidates.suspends && !candidates.targets.is_empty() {
                    Analysis::new(ctx, f.scope_id(), candidates.targets, self.allow_properties)
                        .analyze(|a| a.visit_arrow_function_body(&f.body));
                }
            }
            _ => {}
        }
    }
}

// Limit loop and branch state to potential assignment targets in this function.
struct Candidates<'c, 'a> {
    ctx: &'c LintContext<'a>,
    targets: FxHashSet<SymbolId>,
    in_target: bool,
    suspends: bool,
}

impl<'c, 'a> Candidates<'c, 'a> {
    fn new(ctx: &'c LintContext<'a>) -> Self {
        Self { ctx, targets: FxHashSet::default(), in_target: false, suspends: false }
    }
}

impl<'a> VisitJs<'a> for Candidates<'_, 'a> {
    fn visit_function(&mut self, _: &Function<'a>, _: ScopeFlags) {}
    fn visit_arrow_function_expression(&mut self, _: &ArrowFunctionExpression<'a>) {}
    fn enter_node(&mut self, kind: AstKind<'a>) {
        self.suspends |= match kind {
            AstKind::AwaitExpression(_) | AstKind::YieldExpression(_) => true,
            AstKind::ForOfStatement(stmt) => stmt.r#await,
            AstKind::VariableDeclaration(decl) => decl.kind.is_await_using(),
            _ => false,
        };
    }
    fn visit_assignment_target(&mut self, target: &AssignmentTarget<'a>) {
        let previous = std::mem::replace(&mut self.in_target, true);
        walk_js::walk_assignment_target(self, target);
        self.in_target = previous;
    }
    fn visit_identifier_reference(&mut self, id: &IdentifierReference<'a>) {
        if self.in_target
            && let Some(symbol) = self.ctx.scoping().get_reference(id.reference_id()).symbol_id()
        {
            self.targets.insert(symbol);
        }
    }
}

// A missing entry means the binding has not been read on this path.
// A fresh read supersedes every earlier read, even after a suspension.
#[derive(Default, Clone)]
struct State {
    reads: FxHashMap<SymbolId, bool>,
    reachable: bool,
}

impl State {
    fn merge(&mut self, other: &Self) {
        self.reachable |= other.reachable;
        for (&symbol, &stale) in &other.reads {
            *self.reads.entry(symbol).or_default() |= stale;
        }
    }

    fn suspend(&mut self) {
        for stale in self.reads.values_mut() {
            *stale = true;
        }
    }
}

#[derive(Default)]
struct Flow {
    current: State,
    returns: State,
    throws: State,
    breaks: State,
    continues: State,
}

impl Flow {
    fn dispose(&mut self) {
        self.current.suspend();
        self.returns.suspend();
        self.throws.suspend();
        self.breaks.suspend();
        self.continues.suspend();
        self.throws.merge(&self.current);
        self.throws.merge(&self.returns);
        self.throws.merge(&self.breaks);
        self.throws.merge(&self.continues);
    }
}

#[derive(Clone, Copy)]
enum LoopKind {
    Conditional,
    DoWhile,
    Unconditional,
    ForOf { async_next: bool, dispose: bool },
}

struct Analysis<'c, 'a> {
    ctx: &'c LintContext<'a>,
    scope: ScopeId,
    allow_properties: bool,
    flow: Flow,
    targets: FxHashSet<SymbolId>,
    shared: FxHashMap<SymbolId, bool>,
    reported: FxHashSet<Span>,
    back_edges: FxHashMap<(u32, bool), State>,
    changed: bool,
    in_abrupt_finalizer: bool,
}

impl<'c, 'a> Analysis<'c, 'a> {
    fn new(
        ctx: &'c LintContext<'a>,
        scope: ScopeId,
        targets: FxHashSet<SymbolId>,
        allow_properties: bool,
    ) -> Self {
        Self {
            targets,
            ctx,
            scope,
            allow_properties,
            flow: Flow::default(),
            shared: FxHashMap::default(),
            reported: FxHashSet::default(),
            back_edges: FxHashMap::default(),
            changed: false,
            in_abrupt_finalizer: false,
        }
    }

    // Iterate the function as a whole so nested loops do not cause exponential visits.
    fn analyze(mut self, visit: impl Fn(&mut Self)) {
        loop {
            self.changed = false;
            self.flow = Flow::default();
            self.flow.current.reachable = true;
            visit(&mut self);
            if !self.changed {
                break;
            }
        }
    }

    fn binding(&mut self, id: &IdentifierReference<'a>, property: bool) -> Option<SymbolId> {
        let ctx = self.ctx;
        let scoping = ctx.scoping();
        let symbol = scoping.get_reference(id.reference_id()).symbol_id()?;
        if !self.targets.contains(&symbol) {
            return None;
        }
        if property
            && matches!(
                ctx.symbol_declaration(symbol).kind(),
                AstKind::FormalParameter(_) | AstKind::FormalParameterRest(_)
            )
        {
            return Some(symbol);
        }
        let shared = *self.shared.entry(symbol).or_insert_with(|| {
            let local = |scope| {
                scoping.scope_ancestors(scope).find(|&s| scoping.scope_flags(s).is_var())
                    == Some(self.scope)
            };
            !local(scoping.symbol_scope_id(symbol))
                || scoping.get_resolved_references(symbol).any(|reference| {
                    reference.is_value()
                        && (!local(reference.scope_id())
                            || Self::in_instance_initializer(ctx, reference))
                })
        });
        shared.then_some(symbol)
    }

    // Finally executes for every completion, but only the normal path can
    // continue to the next statement. Keep that path separate from early exits.
    fn finalize(&mut self, finalizer: &BlockStatement<'a>) {
        let mut incoming = std::mem::take(&mut self.flow);
        let mut abrupt = State::default();
        abrupt.merge(&incoming.returns);
        abrupt.merge(&incoming.throws);
        abrupt.merge(&incoming.breaks);
        abrupt.merge(&incoming.continues);

        self.flow.current = std::mem::take(&mut incoming.current);
        if self.in_abrupt_finalizer {
            // During a secondary visit we need only the diagnostics in nested
            // finalizers. Do not recursively split every pending completion.
            self.flow.current.merge(&abrupt);
        }
        if self.flow.current.reachable {
            self.visit_block_statement(finalizer);
        }
        if !abrupt.reachable || self.in_abrupt_finalizer {
            return;
        }

        let mut normal = std::mem::take(&mut self.flow);
        self.flow.current = abrupt;
        self.in_abrupt_finalizer = true;
        self.visit_block_statement(finalizer);
        self.in_abrupt_finalizer = false;
        // A throw, return or jump in the finalizer replaces a pending exit.
        for (entry, exit, resumed) in [
            (incoming.returns, &self.flow.returns, &mut normal.returns),
            (incoming.throws, &self.flow.throws, &mut normal.throws),
            (incoming.breaks, &self.flow.breaks, &mut normal.breaks),
            (incoming.continues, &self.flow.continues, &mut normal.continues),
        ] {
            resumed.merge(exit);
            if entry.reachable {
                resumed.merge(&self.flow.current);
            }
        }
        self.flow = normal;
    }

    // Class fields share the class scope with their keys, but only the value
    // captures local bindings for later use by the constructor.
    fn in_instance_initializer(ctx: &LintContext<'a>, reference: &Reference) -> bool {
        let nodes = ctx.nodes();
        let scope_node = ctx.scoping().get_node_id(reference.scope_id());
        if !matches!(nodes.kind(scope_node), AstKind::Class(_)) {
            return false;
        }
        let id = reference.node_id();
        let span = nodes.kind(id).span();
        nodes.ancestor_kinds(id).take_while(|kind| !kind.is_function_like()).any(|kind| {
            let value = match kind {
                AstKind::PropertyDefinition(field) if !field.r#static => &field.value,
                AstKind::AccessorProperty(field) if !field.r#static => &field.value,
                _ => return false,
            };
            value.as_ref().is_some_and(|expr| expr.span().contains_inclusive(span))
        })
    }

    fn prepare_target<'b>(
        &mut self,
        left: &'b AssignmentTarget<'a>,
        read: bool,
    ) -> Option<(SymbolId, &'b str)> {
        let inner = left.get_expression().map(Expression::get_inner_expression);
        let member = left.as_member_expression().or_else(|| inner?.as_member_expression());
        let mut keys = smallvec::SmallVec::<[_; 2]>::new();
        let id = if let AssignmentTarget::AssignmentTargetIdentifier(id) = left {
            id.as_ref()
        } else if let Some(access) = member {
            if self.allow_properties {
                self.visit_assignment_target(left);
                return None;
            }
            let mut access = access;
            loop {
                if let MemberExpression::ComputedMemberExpression(key) = access {
                    keys.push(&key.expression);
                }
                let object = access.object().get_inner_expression();
                if let Some(id) = object.get_identifier_reference() {
                    break id;
                }
                let Some(parent) = object.as_member_expression() else {
                    self.visit_assignment_target(left);
                    return None;
                };
                access = parent;
            }
        } else {
            inner?.get_identifier_reference()?
        };
        let symbol = self.binding(id, member.is_some());
        if read && let Some(symbol) = symbol {
            self.flow.current.reads.insert(symbol, false);
        }
        // The innermost computed key executes first.
        for key in keys.into_iter().rev() {
            self.visit_expression(key);
        }
        Some((symbol?, id.name.as_str()))
    }

    fn destructure(&mut self, target: &AssignmentTarget<'a>, default: Option<&Expression<'a>>) {
        // A simple target (including its computed keys) is evaluated before the
        // default. Nested patterns consume the value after the default runs.
        let write = if target.is_assignment_target_pattern() {
            None
        } else {
            self.prepare_target(target, false)
        };
        if let Some(init) = default {
            self.branch(|s| s.visit_expression(init), |_| {});
        }
        if let Some(pattern) = target.as_assignment_target_pattern() {
            self.visit_assignment_target_pattern(pattern);
        } else if let Some((symbol, name)) = write {
            self.check_write(symbol, name, target.span());
        }
    }

    fn check_write(&mut self, symbol: SymbolId, name: &str, span: Span) {
        if self.flow.current.reads.get(&symbol) == Some(&true) && self.reported.insert(span) {
            self.ctx.diagnostic(
                OxcDiagnostic::warn(format!(
                    "This assignment may use an outdated value of `{name}`."
                ))
                .with_label(span)
                .with_help(
                    "Read the current value after the suspension before writing the result.",
                ),
            );
        }
    }

    fn suspend(&mut self) {
        self.flow.current.suspend();
        self.flow.throws.merge(&self.flow.current);
    }

    fn branch(&mut self, left: impl FnOnce(&mut Self), right: impl FnOnce(&mut Self)) {
        let start = self.flow.current.clone();
        left(self);
        let end = std::mem::replace(&mut self.flow.current, start);
        right(self);
        self.flow.current.merge(&end);
    }

    fn loop_body(
        &mut self,
        start: u32,
        run: impl FnOnce(&mut Self),
        tail: impl FnOnce(&mut Self),
        kind: LoopKind,
    ) {
        let mut outer = std::mem::take(&mut self.flow);
        self.flow.current = outer.current.clone();
        let async_next = matches!(kind, LoopKind::ForOf { async_next: true, .. });
        if async_next {
            self.suspend();
        }
        if let Some(previous) = self.back_edges.get(&(start, self.in_abrupt_finalizer)) {
            self.flow.current.merge(previous);
        }
        run(self);
        self.flow.current.merge(&self.flow.continues);
        if self.flow.current.reachable {
            tail(self);
        }
        if matches!(kind, LoopKind::ForOf { dispose: true, .. }) {
            self.flow.dispose();
        }
        if async_next {
            self.suspend();
            // Closing an async iterator on early exit can also suspend.
            self.flow.breaks.suspend();
            self.flow.returns.suspend();
        }
        let back_edge = self.back_edges.entry((start, self.in_abrupt_finalizer)).or_default();
        for (&symbol, &stale) in &self.flow.current.reads {
            if back_edge.reads.get(&symbol).is_none_or(|&old| !old && stale) {
                back_edge.reads.insert(symbol, stale);
                self.changed = true;
            }
        }
        if matches!(kind, LoopKind::DoWhile | LoopKind::Unconditional) {
            outer.current = State::default();
        }
        if !matches!(kind, LoopKind::Unconditional) {
            outer.current.merge(&self.flow.current);
        }
        outer.current.merge(&self.flow.breaks);
        outer.throws.merge(&self.flow.throws);
        outer.returns.merge(&self.flow.returns);
        self.flow = outer;
    }
}

impl<'a> VisitJs<'a> for Analysis<'_, 'a> {
    fn visit_function(&mut self, _: &Function<'a>, _: ScopeFlags) {}
    fn visit_arrow_function_expression(&mut self, _: &ArrowFunctionExpression<'a>) {}

    // Decorators and keys run when the class is defined. Instance initializers
    // run later, when an instance is created.
    fn visit_property_definition(&mut self, field: &PropertyDefinition<'a>) {
        self.visit_decorators(&field.decorators);
        self.visit_property_key(&field.key);
        if field.r#static
            && let Some(value) = &field.value
        {
            self.visit_expression(value);
        }
    }

    fn visit_accessor_property(&mut self, field: &AccessorProperty<'a>) {
        self.visit_decorators(&field.decorators);
        self.visit_property_key(&field.key);
        if field.r#static
            && let Some(value) = &field.value
        {
            self.visit_expression(value);
        }
    }

    fn visit_identifier_reference(&mut self, id: &IdentifierReference<'a>) {
        if self.ctx.scoping().get_reference(id.reference_id()).is_read()
            && let Some(symbol) = self.binding(id, !self.allow_properties)
        {
            self.flow.current.reads.insert(symbol, false);
        }
    }

    fn visit_assignment_expression(&mut self, expr: &AssignmentExpression<'a>) {
        if expr.left.is_assignment_target_pattern() {
            self.visit_expression(&expr.right);
            self.visit_assignment_target(&expr.left);
            return;
        }
        let target = self.prepare_target(&expr.left, !expr.operator.is_assign());
        let write = |s: &mut Self| {
            s.visit_expression(&expr.right);
            if let Some((symbol, name)) = target {
                s.check_write(symbol, name, expr.left.span());
            }
        };
        if expr.operator.is_logical() {
            self.branch(write, |_| {});
        } else {
            write(self);
        }
    }

    fn visit_assignment_target_maybe_default(&mut self, target: &AssignmentTargetMaybeDefault<'a>) {
        if let AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(item) = target {
            self.destructure(&item.binding, Some(&item.init));
        } else {
            self.destructure(target.to_assignment_target(), None);
        }
    }

    fn visit_assignment_target_rest(&mut self, rest: &AssignmentTargetRest<'a>) {
        self.destructure(&rest.target, None);
    }

    fn visit_assignment_target_property_identifier(
        &mut self,
        prop: &AssignmentTargetPropertyIdentifier<'a>,
    ) {
        if let Some(init) = &prop.init {
            self.branch(|s| s.visit_expression(init), |_| {});
        }
        let id = &prop.binding;
        if let Some(symbol) = self.binding(id, false) {
            self.check_write(symbol, id.name.as_str(), id.span);
        }
    }

    fn visit_variable_declarator(&mut self, decl: &VariableDeclarator<'a>) {
        if let Some(init) = &decl.init {
            self.visit_expression(init);
        }
        self.visit_binding_pattern(&decl.id);
    }

    fn visit_await_expression(&mut self, expr: &AwaitExpression<'a>) {
        self.visit_expression(&expr.argument);
        self.suspend();
    }
    fn visit_yield_expression(&mut self, expr: &YieldExpression<'a>) {
        walk_js::walk_yield_expression(self, expr);
        self.suspend();
    }
    fn visit_if_statement(&mut self, stmt: &IfStatement<'a>) {
        self.visit_expression(&stmt.test);
        self.branch(
            |s| s.visit_statement(&stmt.consequent),
            |s| {
                if let Some(other) = &stmt.alternate {
                    s.visit_statement(other);
                }
            },
        );
    }
    fn visit_conditional_expression(&mut self, expr: &ConditionalExpression<'a>) {
        self.visit_expression(&expr.test);
        self.branch(
            |s| s.visit_expression(&expr.consequent),
            |s| s.visit_expression(&expr.alternate),
        );
    }
    fn visit_logical_expression(&mut self, expr: &LogicalExpression<'a>) {
        self.visit_expression(&expr.left);
        self.branch(|s| s.visit_expression(&expr.right), |_| {});
    }
    fn visit_assignment_pattern(&mut self, pattern: &AssignmentPattern<'a>) {
        self.branch(|s| s.visit_expression(&pattern.right), |_| {});
        self.visit_binding_pattern(&pattern.left);
    }
    fn visit_block_statement(&mut self, stmt: &BlockStatement<'a>) {
        let Some(index) = stmt.body.iter().position(|stmt| {matches!(stmt, Statement::VariableDeclaration(decl) if decl.kind.is_await_using())}) else {
            walk_js::walk_block_statement(self, stmt); return;
        };
        for child in &stmt.body[..index] {
            self.visit_statement(child);
        }
        let mut outer = std::mem::take(&mut self.flow);
        self.flow.current = std::mem::take(&mut outer.current);
        for child in &stmt.body[index..] {
            self.visit_statement(child);
        }
        self.flow.dispose();
        self.flow.throws.merge(&outer.throws);
        self.flow.returns.merge(&outer.returns);
        self.flow.breaks.merge(&outer.breaks);
        self.flow.continues.merge(&outer.continues);
    }
    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        if self.flow.current.reachable {
            walk_js::walk_statement(self, stmt);
        }
    }

    fn visit_for_of_statement(&mut self, stmt: &ForOfStatement<'a>) {
        self.visit_expression(&stmt.right);
        let dispose = matches!(&stmt.left,ForStatementLeft::VariableDeclaration(decl) if decl.kind.is_await_using());
        self.loop_body(
            stmt.span.start,
            |s| {
                s.visit_for_statement_left(&stmt.left);
                s.visit_statement(&stmt.body);
            },
            |_| {},
            LoopKind::ForOf { async_next: stmt.r#await, dispose },
        );
    }
    fn visit_for_in_statement(&mut self, stmt: &ForInStatement<'a>) {
        self.visit_expression(&stmt.right);
        self.loop_body(
            stmt.span.start,
            |s| {
                s.visit_for_statement_left(&stmt.left);
                s.visit_statement(&stmt.body);
            },
            |_| {},
            LoopKind::Conditional,
        );
    }
    fn visit_for_statement(&mut self, stmt: &ForStatement<'a>) {
        if let Some(init) = &stmt.init {
            self.visit_for_statement_init(init);
        }
        if let Some(test) = &stmt.test {
            self.visit_expression(test);
        }
        self.loop_body(
            stmt.span.start,
            |s| s.visit_statement(&stmt.body),
            |s| {
                if let Some(update) = &stmt.update {
                    s.visit_expression(update);
                }
                if let Some(test) = &stmt.test {
                    s.visit_expression(test);
                }
            },
            if stmt.test.is_some() { LoopKind::Conditional } else { LoopKind::Unconditional },
        );
        if matches!(&stmt.init,Some(ForStatementInit::VariableDeclaration(decl)) if decl.kind.is_await_using())
        {
            self.suspend();
        }
    }
    fn visit_while_statement(&mut self, stmt: &WhileStatement<'a>) {
        self.visit_expression(&stmt.test);
        self.loop_body(
            stmt.span.start,
            |s| s.visit_statement(&stmt.body),
            |s| s.visit_expression(&stmt.test),
            LoopKind::Conditional,
        );
    }
    fn visit_do_while_statement(&mut self, stmt: &DoWhileStatement<'a>) {
        self.loop_body(
            stmt.span.start,
            |s| s.visit_statement(&stmt.body),
            |s| s.visit_expression(&stmt.test),
            LoopKind::DoWhile,
        );
    }
    fn visit_switch_statement(&mut self, stmt: &SwitchStatement<'a>) {
        self.visit_expression(&stmt.discriminant);
        let start = self.flow.current.clone();
        let outer = std::mem::take(&mut self.flow.breaks);
        for case in &stmt.cases {
            self.flow.current.merge(&start);
            self.visit_switch_case(case);
        }
        if !stmt.cases.iter().any(|case| case.test.is_none()) {
            self.flow.current.merge(&start);
        }
        self.flow.current.merge(&self.flow.breaks);
        self.flow.breaks = outer;
    }
    fn visit_labeled_statement(&mut self, stmt: &LabeledStatement<'a>) {
        let outer = std::mem::take(&mut self.flow.breaks);
        self.visit_statement(&stmt.body);
        self.flow.current.merge(&self.flow.breaks);
        self.flow.breaks = outer;
    }
    fn visit_continue_statement(&mut self, _: &ContinueStatement<'a>) {
        self.flow.continues.merge(&std::mem::take(&mut self.flow.current));
    }
    fn visit_break_statement(&mut self, _: &BreakStatement<'a>) {
        self.flow.breaks.merge(&std::mem::take(&mut self.flow.current));
    }
    fn visit_return_statement(&mut self, stmt: &ReturnStatement<'a>) {
        walk_js::walk_return_statement(self, stmt);
        self.flow.returns.merge(&std::mem::take(&mut self.flow.current));
    }
    fn visit_throw_statement(&mut self, stmt: &ThrowStatement<'a>) {
        self.visit_expression(&stmt.argument);
        self.flow.throws.merge(&std::mem::take(&mut self.flow.current));
    }
    fn visit_try_statement(&mut self, stmt: &TryStatement<'a>) {
        let outer = std::mem::take(&mut self.flow);
        self.flow.current = outer.current.clone();
        self.visit_block_statement(&stmt.block);
        if let Some(handler) = &stmt.handler {
            let end = std::mem::take(&mut self.flow.current);
            self.flow.current = std::mem::take(&mut self.flow.throws);
            self.flow.current.merge(&outer.current);
            self.visit_catch_clause(handler);
            self.flow.current.merge(&end);
        }
        if let Some(finalizer) = &stmt.finalizer {
            self.finalize(finalizer);
        }
        self.flow.throws.merge(&outer.throws);
        self.flow.returns.merge(&outer.returns);
        self.flow.breaks.merge(&outer.breaks);
        self.flow.continues.merge(&outer.continues);
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("let foo; async function x() { foo += bar; }", None),
        ("let foo; async function x() { foo = foo + bar; }", None),
        ("let foo; async function x() { foo = await bar + foo; }", None),
        ("async function x() { let foo; foo += await bar; }", None),
        ("let foo; async function x() { foo = (await result)(foo); }", None),
        ("let foo; async function x() { foo = bar(await something, foo) }", None),
        ("function* x() { let foo; foo += yield bar; }", None),
        ("const foo = {}; async function x() { foo.bar = await baz; }", None),
        ("const foo = []; async function x() { foo[x] += 1;  }", None),
        ("let foo; function* x() { foo = bar + foo; }", None),
        ("async function x() { let foo; bar(() => baz += 1); foo += await amount; }", None),
        ("let foo; async function x() { foo = condition ? foo : await bar; }", None),
        (
            "async function x() { let foo; bar(() => { let foo; blah(foo); }); foo += await result; }",
            None,
        ),
        ("let foo; async function x() { foo = foo + 1; await bar; }", None),
        ("async function x() { foo += await bar; }", None),
        (
            "
                        async function foo() {
                            if (1);
                            if (2);
                            if (3);
                            if (4);
                            if (5);
                            if (6);
                            if (7);
                            if (8);
                            if (9);
                            if (10);
                            if (11);
                            if (12);
                            if (13);
                            if (14);
                            if (15);
                            if (16);
                            if (17);
                            if (18);
                            if (19);
                            if (20);
                        }
                    ",
            None,
        ),
        (
            "
                        async function foo() {
                            return [
                                1 ? a : b,
                                2 ? a : b,
                                3 ? a : b,
                                4 ? a : b,
                                5 ? a : b,
                                6 ? a : b,
                                7 ? a : b,
                                8 ? a : b,
                                9 ? a : b,
                                10 ? a : b,
                                11 ? a : b,
                                12 ? a : b,
                                13 ? a : b,
                                14 ? a : b,
                                15 ? a : b,
                                16 ? a : b,
                                17 ? a : b,
                                18 ? a : b,
                                19 ? a : b,
                                20 ? a : b
                            ];
                        }
                    ",
            None,
        ),
        (
            "
                        async function f() {
                            let records
                            records = await a.records
                            g(() => { records })
                        }
                    ",
            None,
        ),
        (
            "
                        async function f() {
                            try {
                                this.foo = doSomething();
                            } catch (e) {
                                this.foo = null;
                                await doElse();
                            }
                        }
                    ",
            None,
        ),
        (
            "
                        async function f(foo) {
                            let bar = await get(foo.id);
                            bar.prop = foo.prop;
                        }
                    ",
            None,
        ),
        (
            "
                        async function f(foo) {
                            let bar = await get(foo.id);
                            foo = bar.prop;
                        }
                    ",
            None,
        ),
        (
            "
                        async function f() {
                            let foo = {}
                            let bar = await get(foo.id);
                            foo.prop = bar.prop;
                        }
                    ",
            None,
        ),
        (
            "
                        let count = 0
                        let queue = []
                        async function A(...args) {
                            count += 1
                            await new Promise(resolve=>resolve())
                            count -= 1
                            return
                        }
                    ",
            None,
        ),
        (
            "
                        async function foo(e) {
                        }

                        async function run() {
                          const input = [];
                          const props = [];

                          for(const entry of input) {
                            const prop = props.find(a => a.id === entry.id) || null;
                            await foo(entry);
                          }

                          for(const entry of input) {
                            const prop = props.find(a => a.id === entry.id) || null;
                          }

                          for(const entry2 of input) {
                            const prop = props.find(a => a.id === entry2.id) || null;
                          }
                        }
                    ",
            None,
        ),
        (
            "
                        async function run() {
                          {
                            let entry;
                            await entry;
                          }
                          {
                            let entry;
                            () => entry;

                            entry = 1;
                          }
                        }
                    ",
            None,
        ),
        (
            "
                        async function run() {
                            await a;
                            b = 1;
                        }
                    ",
            None,
        ),
        (
            "
                            async function a(foo) {
                                if (foo.bar) {
                                    foo.bar = await something;
                                }
                            }
                        ",
            Some(serde_json::json!([{ "allowProperties": true }])),
        ),
        (
            "
                            function* g(foo) {
                                baz = foo.bar;
                                yield something;
                                foo.bar = 1;
                            }
                        ",
            Some(serde_json::json!([{ "allowProperties": true }])),
        ),
        (
            "
                        let foo = 0;
                        async function f() {
                            let next;
                            while (condition) {
                                next = foo + 1;
                                await something;
                                next = foo + 1;
                            }
                            foo = next;
                        }
                    ",
            None,
        ),
        (
            "
                        let foo = 0;
                        async function f(stream) {
                            const start = foo;
                            for (const chunk of stream) {
                                processChunk(chunk);
                            }
                            foo = start + 1;
                        }
                    ",
            None,
        ),
        (
            "
                        let foo = 0;
                        async function f(stream) {
                            const start = foo;
                            for await (const chunk of stream) {
                                processChunk(chunk);
                            }
                            foo = foo + 1;
                        }
                    ",
            None,
        ),
        (
            "
                        let foo = 0;
                        async function f(stream) {
                            for await (const chunk of stream) {
                                foo = foo + chunk;
                            }
                        }
                    ",
            None,
        ),
        (
            "
                        async function f(stream) {
                            let local = 0;
                            const start = local;
                            for await (const chunk of stream) {
                                processChunk(chunk);
                            }
                            local = start + 1;
                        }
                    ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f() {
                                let next;
                                {
                                    using lock = acquireLock();
                                    next = foo + 1;
                                }
                                foo = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next;
                                {
                                    await using lock = acquireAsyncLock();
                                    next = foo + 1;
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next;
                                {
                                    await using outer = acquireAsyncLock();
                                    {
                                        next = foo + 1;
                                    }
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                {
                                    await using lock = acquireAsyncLock();
                                    doWork();
                                }
                                foo = foo + 1;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f(cond) {
                                let next = 0;
                                switch (cond) {
                                    case 1: {
                                        await using lock = acquireAsyncLock();
                                        break;
                                    }
                                    case 2: {
                                        next = foo + 1;
                                        break;
                                    }
                                }
                                foo = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            async function f(foo, stream) {
                                const start = foo.bar;
                                for await (const chunk of stream) {
                                    processChunk(chunk);
                                }
                                foo.bar = start + 1;
                            }
                        ",
            Some(serde_json::json!([{ "allowProperties": true }])),
        ),
        (
            "
                            async function f(foo) {
                                let next;
                                {
                                    await using lock = acquireAsyncLock();
                                    next = foo.bar + 1;
                                }
                                foo.bar = next;
                            }
                        ",
            Some(serde_json::json!([{ "allowProperties": true }])),
        ), // { "ecmaVersion": 2026 },
        (
            "
                        let foo = 0;
                        async function f(items) {
                            let next = 0;
                            for (const item of items) {
                                if (item > 0) {
                                    next = foo + item;
                                    continue;
                                }
                            }
                            foo = next;
                        }
                    ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f(items) {
                                outer: for (const item of items) {
                                    if (item > 0) {
                                        await using lock = acquireAsyncLock();
                                        const next = foo + item;
                                        foo = next;
                                        continue outer;
                                    }
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                        let foo = 0;
                        async function f(stream) {
                            const start = foo;
                            for await (const { [foo]: v } of stream) {
                                foo = start + 1;
                            }
                        }
                    ",
            None,
        ),
        (
            "
                        let foo = 0;
                        async function f(stream) {
                            const next = foo + 1;
                            for await (const [x = (foo + 1, foo = next)] of stream) {}
                        }
                    ",
            None,
        ),
        (
            "
                        let foo = 0;
                        async function f(stream) {
                            let next = 0;
                            for await (const item of stream) {
                                if (item) {
                                    next = foo + 1;
                                    continue;
                                }
                                const cur = foo;
                                foo = cur + 1;
                            }
                        }
                    ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                try {
                                    await using lock = acquireAsyncLock();
                                    next = foo + 1;
                                    try {
                                        throw 0;
                                    } finally {
                                        foo = next;
                                    }
                                } catch {}
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                try {
                                    {
                                        using lock = acquireLock();
                                        next = foo + 1;
                                    }
                                    return;
                                } catch {
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                for (await using lock = acquireAsyncLock(); cond(); ) {
                                    if (a) {
                                        next = foo + 1;
                                        continue;
                                    }
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            await using lock = acquireAsyncLock();
                            for await (const chunk of stream) {
                                foo = chunk;
                            }
                            function syncFn(items) {
                                try {
                                    for (const item of items) {
                                        foo = item;
                                    }
                                } catch {
                                    foo = 1;
                                } finally {
                                    foo = 2;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026, "sourceType": "module" },
        (
            "
                            let foo = 0;
                            async function f(cond) {
                                let next = 0;
                                try {
                                    if (cond) {
                                        next = foo + 1;
                                        return;
                                    }
                                } finally {
                                    try {
                                        await using lock = acquireAsyncLock();
                                    } catch {}
                                }
                                foo = 1;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                        let foo = 0;
                        async function f(cond, stream) {
                            let next = 0;
                            try {
                                if (cond) {
                                    next = foo + 1;
                                    return;
                                }
                            } finally {
                                try {
                                    for await (const x of stream) {}
                                } catch {}
                            }
                            foo = 1;
                        }
                    ",
            None,
        ),
        ("let x; async function f() { x[await key()][x] = 1; }", None),
        (
            "let x; async function f(o) { for (const key in o) { if (key) { use(x); await f(); break; } x = key; } }",
            None,
        ),
        ("let x; async function f(){return; x+=await job();}", None),
        ("let x; async function f(){throw 0; x+=await job();}", None),
        ("let x; async function f(){while(x){x=1;await job();}}", None),
        ("let x; async function f(){for(;x;){x=1;await job();continue;}}", None),
        ("let x; async function f(){for(;;){break;x+=await job();}}", None),
        ("let x; async function f(){for(;cond;use(x)){x=1;await job();continue;}}", None),
        ("let x; async function f(){use(x);await job();do{use(x)}while(cond);x=1;}", None),
        (
            "let x; async function f(){ use(x); try { if (c) { await job(); return; } } finally { work(); } x=1; }",
            None,
        ),
        (
            "let x; async function f(){ try { use(x); return; } finally { await job(); } x=1; }",
            None,
        ),
        (
            "let x; async function f(){ try { use(x); await job(); } finally { use(x); } x=1; }",
            None,
        ),
    ];

    let fail = vec![
        ("let foo; async function x() { foo += await amount; }", None),
        ("if (1); let foo; async function x() { foo += await amount; }", None),
        ("let foo; async function x() { while (condition) { foo += await amount; } }", None),
        ("let foo; async function x() { foo = foo + await amount; }", None),
        ("let foo; async function x() { foo = foo + (bar ? baz : await amount); }", None),
        ("let foo; async function x() { foo = foo + (bar ? await amount : baz); }", None),
        (
            "let foo; async function x() { foo = condition ? foo + await amount : somethingElse; }",
            None,
        ),
        ("let foo; async function x() { foo = (condition ? foo : await bar) + await bar; }", None),
        ("let foo; async function x() { foo += bar + await amount; }", None),
        ("async function x() { let foo; bar(() => foo); foo += await amount; }", None),
        ("let foo; function* x() { foo += yield baz }", None),
        ("let foo; async function x() { foo = bar(foo, await something) }", None),
        ("const foo = {}; async function x() { foo.bar += await baz }", None),
        ("const foo = []; async function x() { foo[bar].baz += await result;  }", None),
        ("const foo = {}; class C { #bar; async wrap() { foo.#bar += await baz } }", None),
        ("let foo; async function* x() { foo = (yield foo) + await bar; }", None),
        ("let foo; async function x() { foo = foo + await result(foo); }", None),
        ("let foo; async function x() { foo = await result(foo, await somethingElse); }", None),
        ("function* x() { let foo; yield async function y() { foo += await bar; } }", None),
        ("let foo; async function* x() { foo = await foo + (yield bar); }", None),
        ("let foo; async function x() { foo = bar + await foo; }", None),
        (
            "let foo = {}; async function x() { foo[bar].baz = await (foo.bar += await foo[bar].baz) }",
            None,
        ),
        ("let foo = ''; async function x() { foo += await bar; }", None),
        ("let foo = 0; async function x() { foo = (a ? b : foo) + await bar; if (baz); }", None),
        (
            "let foo = 0; async function x() { foo = (a ? b ? c ? d ? foo : e : f : g : h) + await bar; if (baz); }",
            None,
        ),
        (
            "
                            async function f(foo) {
                                let buz = await get(foo.id);
                                foo.bar = buz.bar;
                            }
                        ",
            None,
        ),
        (
            "
                            const process = getProcess();
                            async () => {
                                opts.spec = process.stdin;
                                try {
                                    const { exit_code } = await run(opts);
                                    process.exitCode = exit_code;
                                } catch (e) {
                                    process.exitCode = 1;
                                }
                          };
                        ",
            None,
        ), // { "sourceType": "commonjs", "globals": { "process": "readonly" }, },
        (
            "
                            async function a(foo) {
                                if (foo.bar) {
                                    foo.bar = await something;
                                }
                            }
                        ",
            None,
        ),
        (
            "
                            function* g(foo) {
                                baz = foo.bar;
                                yield something;
                                foo.bar = 1;
                            }
                        ",
            None,
        ),
        (
            "
                            async function a(foo) {
                                if (foo.bar) {
                                    foo.bar = await something;
                                }
                            }
                        ",
            Some(serde_json::json!([{}])),
        ),
        (
            "
                            function* g(foo) {
                                baz = foo.bar;
                                yield something;
                                foo.bar = 1;
                            }
                        ",
            Some(serde_json::json!([{}])),
        ),
        (
            "
                            async function a(foo) {
                                if (foo.bar) {
                                    foo.bar = await something;
                                }
                            }
                        ",
            Some(serde_json::json!([{ "allowProperties": false }])),
        ),
        (
            "
                            function* g(foo) {
                                baz = foo.bar;
                                yield something;
                                foo.bar = 1;
                            }
                        ",
            Some(serde_json::json!([{ "allowProperties": false }])),
        ),
        (
            "
                            let foo;
                            async function a() {
                                if (foo) {
                                    foo = await something;
                                }
                            }
                        ",
            Some(serde_json::json!([{ "allowProperties": true }])),
        ),
        (
            "
                            let foo;
                            function* g() {
                                baz = foo;
                                yield something;
                                foo = 1;
                            }
                        ",
            Some(serde_json::json!([{ "allowProperties": true }])),
        ),
        (
            "
                            let foo = 0;
                            async function f(stream) {
                                const start = foo;
                                for await (const chunk of stream) {
                                    processChunk(chunk);
                                }
                                foo = start + 1;
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f(stream) {
                                const start = foo;
                                for await (const chunk of stream) {
                                    foo = start + 1;
                                }
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f() {
                                let start = 0;
                                for await (const chunk of getStream(foo)) {
                                    foo = start + 1;
                                }
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f(stream) {
                                let next = 0;
                                for await (const chunk of stream) {
                                    next = foo + chunk;
                                }
                                foo = next;
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f(outerItems, stream) {
                                let next = 0;
                                outer: for (const item of outerItems) {
                                    for await (const chunk of stream) {
                                        next = foo + chunk;
                                        break outer;
                                    }
                                }
                                foo = next;
                            }
                        ",
            None,
        ),
        (
            "
                            async function f(foo, stream) {
                                const start = foo.bar;
                                for await (const chunk of stream) {
                                    processChunk(chunk);
                                }
                                foo.bar = start + 1;
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f() {
                                let next;
                                {
                                    await using lock = acquireAsyncLock();
                                    next = foo + 1;
                                }
                                foo = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next;
                                {
                                    await using outer = acquireAsyncLock();
                                    {
                                        await using inner = acquireAsyncLock();
                                        next = foo + 1;
                                    }
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next;
                                {
                                    await using outer = acquireAsyncLock();
                                    {
                                        next = foo + 1;
                                    }
                                }
                                foo = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f(cond) {
                                let next = 0;
                                switch (cond) {
                                    case 1: {
                                        await using lock = acquireAsyncLock();
                                        next = foo + 1;
                                        break;
                                    }
                                }
                                foo = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                const start = foo;
                                for (await using lock = acquireAsyncLock(); cond(); ) {
                                    doWork();
                                }
                                foo = start + 1;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                for (await using lock = acquireAsyncLock(); cond(); ) {
                                    next = foo + 1;
                                    if (stop) {
                                        break;
                                    }
                                }
                                foo = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f(locks) {
                                let next = 0;
                                for (await using lock of locks) {
                                    next = foo + 1;
                                }
                                foo = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                try {
                                    await using lock = acquireAsyncLock();
                                    next = foo + 1;
                                    return next;
                                } finally {
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                try {
                                    await using lock = acquireAsyncLock();
                                    next = foo + 1;
                                    return () => {};
                                } finally {
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            r#"
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                try {
                                    await using lock = acquireAsyncLock();
                                    next = foo + 1;
                                    throw new Error("fail");
                                } catch {
                                    foo = next;
                                }
                            }
                        "#,
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                try {
                                    await using lock = acquireAsyncLock();
                                    next = foo + 1;
                                    throw () => {};
                                } catch {
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                const start = foo;
                                for await (const chunk of async () => {}) {
                                    foo = start + 1;
                                }
                            }
                        ",
            None,
        ),
        (
            "
                            async function f(foo) {
                                let next;
                                {
                                    await using lock = acquireAsyncLock();
                                    next = foo.bar + 1;
                                }
                                foo.bar = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f(items) {
                                let next = 0;
                                for (const item of items) {
                                    if (item > 0) {
                                        await using lock = acquireAsyncLock();
                                        next = foo + item;
                                        continue;
                                    }
                                }
                                foo = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f(items, stream) {
                                let next = 0;
                                outer: for (const item of items) {
                                    for await (const chunk of stream) {
                                        if (chunk > 0) {
                                            next = foo + chunk;
                                            continue outer;
                                        }
                                    }
                                }
                                foo = next;
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                for (await using lock = acquireAsyncLock(); cond(); ) {
                                    next = foo + 1;
                                }
                                foo = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                while (cond) {
                                    await using lock = acquireAsyncLock();
                                    next = foo + 1;
                                }
                                foo = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f(stream) {
                                const start = foo;
                                for await (const { v = foo } of stream) {
                                    foo = start + 1;
                                }
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f(stream) {
                                const next = foo + 1;
                                for await (const [x = (foo = next)] of stream) {}
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f(stream) {
                                let next = 0;
                                for await (const item of stream) {
                                    if (item) {
                                        next = foo + 1;
                                        continue;
                                    }
                                    foo = next;
                                }
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f(items) {
                                let next = 0;
                                exit: {
                                    await using lock = acquireAsyncLock();
                                    for (const item of items) {
                                        next = foo + 1;
                                        break exit;
                                    }
                                }
                                foo = next;
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                try {
                                    await using lock = acquireAsyncLock();
                                    next = foo + 1;
                                    try {
                                        throw 0;
                                    } finally {}
                                } catch {
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                try {
                                    {
                                        await using lock = acquireAsyncLock();
                                        next = foo + 1;
                                    }
                                    return;
                                } catch {
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f(locks) {
                                let next = 0;
                                for (await using lock of locks) {
                                    if (cond) {
                                        next = foo + 1;
                                        continue;
                                    }
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                try {
                                    await using lock = acquireAsyncLock();
                                    next = foo + 1;
                                    return;
                                } catch {
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f() {
                                let next = 0;
                                try {
                                    doWork();
                                } catch {
                                    {
                                        await using lock = acquireAsyncLock();
                                        next = foo + 1;
                                    }
                                    return;
                                } finally {
                                    foo = next;
                                }
                            }
                        ",
            None,
        ), // { "ecmaVersion": 2026 },
        (
            "
                            let foo = 0;
                            async function f(stream) {
                                let next = 0;
                                try {
                                    for await (const chunk of stream) {
                                        next = foo + 1;
                                    }
                                    return;
                                } catch {
                                    foo = next;
                                }
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f(cond) {
                                const start = foo;
                                outer: {
                                    try {
                                        if (cond) {
                                            return;
                                        }
                                    } finally {
                                        inner: {
                                            try {
                                                doWork();
                                            } catch {
                                                for await (const x of []) {}
                                                break outer;
                                            } finally {
                                                break inner;
                                            }
                                        }
                                    }
                                    foo = start + 1;
                                }
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f() {
                                const start = foo;
                                for await (const chunk of () => {}) {
                                    foo = start + 1;
                                    return;
                                }
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f() {
                                let next;
                                while (condition) {
                                    next = foo + 1;
                                    await something;
                                }
                                foo = next;
                            }
                        ",
            None,
        ),
        (
            "
                            let foo = 0;
                            async function f(cond) {
                                let next = 0;
                                if (cond) {
                                    next = foo + 1;
                                    await something;
                                }
                                foo = next;
                            }
                        ",
            None,
        ),
        ("let x; async function f() { x[x][await key()] = 1; }", None),
        (
            "let x; async function f() { try { await work(); } finally { use(x); } x.p = await update(); }",
            None,
        ),
        (
            "let x; async function f(o) { for (const key in o) { if (key) { use(x); await f(); continue; } x = key; } }",
            None,
        ),
        ("let x; async function f(){do{use(x); await job();break;}while(cond); x=1;}", None),
        ("let x; async function f(){use(x);await job();switch(cond){case 1:use(x)}x=1;}", None),
        (
            "let x; async function f(){ try { use(x); await job(); return; } finally { x=1; } }",
            None,
        ),
        ("let x; async function f(){ try { use(x); } finally { await job(); } x=1; }", None),
    ];

    Tester::new(RequireAtomicUpdates::NAME, RequireAtomicUpdates::PLUGIN, pass, fail)
        .test_and_snapshot();

    let pass = vec![
        "async function f() { let n = 0; function g(v: typeof n) {} n += await job(g); }",
        "async function f() { let n = 0; const g = () => 0 as typeof n; n += await job(g); }",
        "let x; async function f() { class C { value = x } await job(); x = 1; }",
        "let x; async function f() { class C { accessor value = x } await job(); x = 1; }",
        "async function f() { let n = 0; class C { [n] = 1; static value = n; } n += await job(C); }",
    ];
    let fail = vec![
        "async function f() { let n = 0; function g() { n = 1; } n += await job(g); }",
        "let x; async function f() { const old = x; await job(); class C { value = x } x = old; }",
        "let x; async function f() { class C { [x] = 1 } await job(); x = 1; }",
        "let x; async function f() { class C { static accessor value = x } await job(); x = 1; }",
        "async function f() { let n = 1; class C { value = n = 100; } n += await job(C); }",
        "async function f() { let n = 1; class C { accessor value = n; } n += await job(C); }",
    ];
    Tester::new(RequireAtomicUpdates::NAME, RequireAtomicUpdates::PLUGIN, pass, fail)
        .with_snapshot_suffix("captures")
        .test_and_snapshot();

    let pass = vec![
        "let x; async function f() { (x as number) = await job() + x; }",
        "let x; async function f() { x! ||= await job() + x; }",
        "let x; async function f() { (x.p as number) = await job(); }",
        "let x; async function f() { let n = 0; n ??= await job(); x = 1; }",
    ];
    let fail = vec![
        "let x; async function f() { (x as number) += await job(); }",
        "let x; async function f() { x! += await job(); }",
        "let x; async function f() { (x.p as number) += await job(); }",
        "let x; async function f(other) { use(x); await job(); other ||= x; x = 1; }",
        "let x, y; async function f() { use(x); await job(); y &&= x; x = 1; }",
        "let x; async function f(other) { use(x); await job(); other.p ??= x; x = 1; }",
    ];
    Tester::new(RequireAtomicUpdates::NAME, RequireAtomicUpdates::PLUGIN, pass, fail)
        .with_snapshot_suffix("assignments")
        .test_and_snapshot();

    let pass = vec![
        ("let x; async function f(data) { [x] = data; await job(); x = 1; }", None),
        ("let x; async function f(data) { ({x} = data); await job(); x = 1; }", None),
        ("let x; async function f(data) { for (x of data) {} await job(); x = 1; }", None),
        ("let x; async function f() { [x] = await job(); }", None),
        ("let x; async function f() { const { a = x } = await job(); x = 1; }", None),
        ("let x; async function f() { use(x); ({[x]: x} = await job()); }", None),
        (
            "let x; async function f() { use(x); [x.p] = await job(); }",
            Some(serde_json::json!([{ "allowProperties": true }])),
        ),
        ("let x; async function f(data) { [x,] = (await job(), [x]); }", None),
    ];
    let fail = vec![
        ("let x; async function f() { use(x); [x] = await job(); }", None),
        ("let x; async function f() { use(x); ({x} = await job()); }", None),
        ("let x; async function f(data) { use(x); ({x = await job()} = data); }", None),
        ("let x; async function f(data) { use(x); await job(); [x = x] = data; }", None),
        ("let x; async function f(data) { ({a: [x] = await job(x)} = data); }", None),
        ("let x; async function f() { use(x); [, ...x] = await job(); }", None),
        ("let x; async function f() { use(x); ({a: x.p} = await job()); }", None),
        ("let x; async function f(data) { [x[x] = await job()] = data; }", None),
        ("let x; async function f() { use(x); const {a = x} = await job(); x = 1; }", None),
    ];
    Tester::new(RequireAtomicUpdates::NAME, RequireAtomicUpdates::PLUGIN, pass, fail)
        .with_snapshot_suffix("destructuring")
        .test_and_snapshot();
}
