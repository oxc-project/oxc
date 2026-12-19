//! Reuses parameters and variables that are no longer needed for later variables.
//!
//! ```js
//! // before
//! function update(fiber, props) {
//!   let child = clone(fiber.child, props);
//!   child.return = fiber;
//!   let next = child.sibling;
//!   return next;
//! }
//! // after
//! function update(fiber, props) {
//!   props = clone(fiber.child, props);
//!   props.return = fiber;
//!   fiber = props.sibling;
//!   return fiber;
//! }
//! ```
//!
//! This removes declarations, and a block without lexical declarations can become an expression,
//! so the peephole passes run again afterwards. It has to come late because they know the value of
//! a variable only if it is written once.
//!
//! Two variables can share a binding if neither is written while the other holds a value that is
//! still needed. JavaScript has no `goto`, so one backward walk over each function finds the
//! needed ("live") variables without building a control flow graph:
//!
//! - [`LocalVariableFinder`] finds the variables that no closure captures.
//! - [`Liveness`] walks a function backwards and records which of them interfere.
//! - [`VariableMerger`] rewrites the references and declarations.

use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::{ArenaVec, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, VisitJsMut, walk_js, walk_js_mut};
use oxc_compat::ESFeature;
use oxc_ecmascript::IsSimpleParameterList;
use oxc_index::IndexVec;
use oxc_span::GetSpan;
use oxc_str::{Ident, IdentHashSet};
use oxc_syntax::{
    reference::ReferenceId,
    scope::{ScopeFlags, ScopeId},
    symbol::SymbolId,
};

use crate::{CompressOptionsUnused, TraverseCtx, function_filter::FunctionFilter};

use super::{PeepholeOptimizations, inline_function::collect_nested_annex_b_functions};

/// A set of [`LocalVariable`]s, one bit for each index.
type VariableSet = u128;

fn bit(index: usize) -> VariableSet {
    1 << index
}

fn indices(mut set: VariableSet) -> impl Iterator<Item = usize> + Clone {
    std::iter::from_fn(move || {
        let index = (set != 0).then(|| set.trailing_zeros() as usize)?;
        set &= set - 1;
        Some(index)
    })
}

/// Further variables of a function are left alone.
const MAX_VARIABLES: usize = VariableSet::BITS as usize;

/// Each level of nested loops is walked at least twice. Deeper than this, treat every variable as
/// live instead.
const MAX_LOOP_DEPTH: usize = 4;

/// Merge variables that are never needed at the same time. Returns whether it merged any.
pub fn reuse_variables<'a>(program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
    let options = ctx.options();
    if ctx.is_tree_shake_only()
        || options.unused != CompressOptionsUnused::Remove
        // These match callees by name.
        || !options.treeshake.manual_pure_functions.is_empty()
    {
        return false;
    }
    let has_other_changes = ctx.state.is_revisit_requested();
    let functions = ctx.state.revisit.take_changed_since_reuse();
    let mut finder = LocalVariableFinder {
        uses: IndexVec::from_vec(vec![SymbolUse::None; ctx.scoping().symbols_len()]),
        frames: vec![FunctionFrame { id: 0, first_variable: 0, first_binding: 0 }],
        next_frame_id: 1,
        variables: vec![],
        bindings: vec![],
        buffers: LivenessBuffers::default(),
        plan: MergePlan::default(),
        functions: FunctionFilter::new(functions, ctx.scoping(), ctx.allocator()),
        ctx,
    };
    finder.visit_program(program);
    let mut plan = finder.plan;
    if plan.functions.is_empty() {
        return false;
    }
    for &symbol_id in &plan.renamed {
        ctx.rename_local_binding(symbol_id);
    }
    plan.declared_at_start.sort_by_key(|&(scope_id, _)| scope_id);
    if ctx.supports_feature(ESFeature::ES2015BlockScoping) {
        for &(scope_id, symbol_id) in &plan.declared_at_start {
            ctx.make_binding_let(symbol_id, scope_id);
        }
    }
    for &host in plan.hosts.values() {
        // It now holds several objects.
        ctx.state.symbols.object_reads.remove(&host);
        // `Normalize` already changed the declaration.
        if ctx.scoping().symbol_flags(host).is_const_variable() {
            ctx.make_binding_let(host, ctx.scoping().symbol_scope_id(host));
        }
    }
    let scope_id = ctx.current_scope_id();
    let filter =
        FunctionFilter::new(plan.functions.iter().copied(), ctx.scoping(), ctx.allocator());
    VariableMerger { plan: &plan, filter, ctx }.visit_program(program);
    ctx.set_current_scope_id(scope_id);
    if !has_other_changes {
        // No closure captures these variables.
        ctx.state.revisit.make_changes_local(&mut ctx.state.symbols);
    }
    true
}

/// The variables to merge in the whole program.
#[derive(Default)]
struct MergePlan {
    /// For each variable that loses its declaration, the one that it uses from now on. This is the
    /// variable itself if it is in `declared_at_start`.
    hosts: FxHashMap<SymbolId, SymbolId>,
    /// The functions that change.
    functions: Vec<ScopeId>,
    /// The functions that declare hosts at their start, once for each host.
    declared_at_start: Vec<(ScopeId, SymbolId)>,
    /// The targets of assignments whose value is never read.
    dead_assignments: FxHashSet<ReferenceId>,
    /// The hosts whose name also means something else in their new, larger scope.
    renamed: FxHashSet<SymbolId>,
}

/// The references to a symbol that were found so far.
#[derive(Clone, Copy)]
enum SymbolUse {
    None,
    /// `count` references are in the [`FunctionFrame`] with this ID, and none in another.
    InFrame {
        id: u32,
        count: usize,
    },
    InSeveralFrames,
    /// All of them are in the function being analyzed, where this is the variable's index.
    Variable(u8),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VariableKind {
    Parameter,
    /// Declared directly in the function body, so it is in scope everywhere after that.
    TopLevel,
    Nested,
}

#[derive(Clone, Copy)]
struct LocalVariable {
    symbol_id: SymbolId,
    kind: VariableKind,
}

/// A function, or a class, whose parts run at different times.
struct FunctionFrame {
    id: u32,
    /// Where its variables start in [`LocalVariableFinder::variables`].
    first_variable: usize,
    /// Where its bindings start in [`LocalVariableFinder::bindings`].
    first_binding: usize,
}

/// Finds the variables of each function that no closure captures, and plans merges when it leaves
/// the function. By then it has seen all references in the function itself.
struct LocalVariableFinder<'a, 'b> {
    uses: IndexVec<SymbolId, SymbolUse>,
    frames: Vec<FunctionFrame>,
    next_frame_id: u32,
    variables: Vec<LocalVariable>,
    /// Everything that is declared in the functions, but not in closures.
    bindings: Vec<SymbolId>,
    buffers: LivenessBuffers<'a>,
    plan: MergePlan,
    /// The functions to look at.
    functions: FunctionFilter<'a>,
    ctx: &'b TraverseCtx<'a>,
}

impl<'a> LocalVariableFinder<'a, '_> {
    fn enter_frame(&mut self) {
        self.frames.push(FunctionFrame {
            id: self.next_frame_id,
            first_variable: self.variables.len(),
            first_binding: self.bindings.len(),
        });
        self.next_frame_id += 1;
    }

    fn leave_frame(&mut self) {
        let frame = self.frames.pop().unwrap();
        self.variables.truncate(frame.first_variable);
        self.bindings.truncate(frame.first_binding);
    }

    fn visit_in_frame(
        &mut self,
        scope_id: ScopeId,
        params: &FormalParameters<'a>,
        body: Option<&FunctionBody<'a>>,
        visit: impl FnOnce(&mut Self),
    ) {
        if !self.functions.contains(scope_id) {
            return;
        }
        self.enter_frame();
        visit(self);
        if let Some(body) = body
            && self.functions.includes(scope_id)
        {
            self.plan_merges(scope_id, params, body);
        }
        self.leave_frame();
    }

    fn add_declaration(&mut self, declaration: &VariableDeclaration<'a>, kind: VariableKind) {
        // `Normalize` turns `const` into `let`, unless there is an assignment, which throws.
        if declaration.kind.is_using() || declaration.kind.is_const() {
            return;
        }
        for declarator in &declaration.declarations {
            if let BindingPattern::BindingIdentifier(id) = &declarator.id
                // A `var` that is used before this could be used before its host is declared.
                && matches!(self.uses[id.symbol_id()], SymbolUse::None)
            {
                self.variables.push(LocalVariable { symbol_id: id.symbol_id(), kind });
            }
        }
    }

    fn visit_list(&mut self, statements: &[Statement<'a>], kind: VariableKind) {
        for statement in statements {
            if let Statement::VariableDeclaration(declaration) = statement {
                self.add_declaration(declaration, kind);
            }
            self.visit_statement(statement);
        }
    }

    fn plan_merges(
        &mut self,
        scope_id: ScopeId,
        params: &FormalParameters<'a>,
        body: &FunctionBody<'a>,
    ) {
        let scoping = self.ctx.scoping();
        let symbols = &self.ctx.state.symbols;
        let &FunctionFrame { id: frame_id, first_variable, first_binding } =
            self.frames.last().unwrap();
        // Running a block that declares one of these also assigns the variable outside.
        let annex_b_functions = if scoping.scope_flags(scope_id).is_strict_mode() {
            IdentHashSet::default()
        } else {
            collect_nested_annex_b_functions(&body.statements)
        };
        let is_candidate = |&LocalVariable { symbol_id, kind }: &LocalVariable| {
            let references = match self.uses[symbol_id] {
                SymbolUse::InFrame { id, count } if id == frame_id => count,
                SymbolUse::None if kind == VariableKind::Parameter => 0,
                _ => return false,
            };
            // The others are in functions that were not entered.
            references == symbols.usage(symbol_id).live_references()
                && !symbols.is_implicitly_observable(symbol_id)
                && scoping.symbol_redeclarations(symbol_id).is_empty()
                && !annex_b_functions.contains(scoping.symbol_name(symbol_id))
        };
        let mut end = first_variable;
        for index in first_variable..self.variables.len() {
            if is_candidate(&self.variables[index]) && end - first_variable < MAX_VARIABLES {
                self.variables[end] = self.variables[index];
                end += 1;
            }
        }
        let variables = &self.variables[first_variable..end];
        // Parameters can't be merged with each other.
        let has_writes = |variable: &LocalVariable| symbols.usage(variable.symbol_id).has_writes();
        let is_declared = |variable: &LocalVariable| variable.kind != VariableKind::Parameter;
        let can_change = variables.iter().any(has_writes)
            || (variables.len() > 1 && variables.iter().any(is_declared));
        if !can_change
            || !params.is_simple_parameter_list()
            || scoping.scope_flags(scope_id).contains_direct_eval()
        {
            return;
        }
        for (index, variable) in (0..).zip(variables) {
            self.uses[variable.symbol_id] = SymbolUse::Variable(index);
        }
        let mut liveness = Liveness::new(&self.uses, variables.len(), &mut self.buffers, self.ctx);
        let live_at_start = liveness.visit_statements(&body.statements, 0);
        let dead_before = self.plan.dead_assignments.len();
        for (&reference_id, &variable) in &liveness.buffers.dead_assignments {
            if liveness.excluded & bit(variable) == 0 {
                self.plan.dead_assignments.insert(reference_id);
            }
        }
        liveness.group(variables, live_at_start);
        let groups = &self.buffers.groups;
        self.plan.add_groups(
            groups,
            variables,
            &self.bindings[first_binding..],
            scope_id,
            self.ctx,
        );
        if !groups.is_empty() || self.plan.dead_assignments.len() > dead_before {
            self.plan.functions.push(scope_id);
        }
    }
}

impl<'a> VisitJs<'a> for LocalVariableFinder<'a, '_> {
    fn visit_binding_identifier(&mut self, ident: &BindingIdentifier<'a>) {
        self.bindings.push(ident.symbol_id());
    }

    fn visit_function(&mut self, function: &Function<'a>, flags: ScopeFlags) {
        if let Some(id) = &function.id {
            self.visit_binding_identifier(id);
        }
        let scope_id = function.scope_id();
        self.visit_in_frame(scope_id, &function.params, function.body.as_deref(), |this| {
            walk_js::walk_function(this, function, flags);
        });
    }

    fn visit_arrow_function_expression(&mut self, arrow: &ArrowFunctionExpression<'a>) {
        let body = arrow.body.as_function_body();
        self.visit_in_frame(arrow.scope_id(), &arrow.params, body, |this| {
            walk_js::walk_arrow_function_expression(this, arrow);
        });
    }

    fn visit_class(&mut self, class: &Class<'a>) {
        if let Some(id) = &class.id {
            self.visit_binding_identifier(id);
        }
        self.enter_frame();
        walk_js::walk_class(self, class);
        self.leave_frame();
    }

    fn visit_formal_parameter(&mut self, param: &FormalParameter<'a>) {
        if let BindingPattern::BindingIdentifier(id) = &param.pattern {
            let kind = VariableKind::Parameter;
            self.variables.push(LocalVariable { symbol_id: id.symbol_id(), kind });
        }
        walk_js::walk_formal_parameter(self, param);
    }

    fn visit_function_body(&mut self, body: &FunctionBody<'a>) {
        self.visit_list(&body.statements, VariableKind::TopLevel);
    }

    fn visit_statements(&mut self, statements: &ArenaVec<'a, Statement<'a>>) {
        self.visit_list(statements, VariableKind::Nested);
    }

    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        let reference = self.ctx.scoping().get_reference(ident.reference_id());
        if let Some(symbol_id) = reference.symbol_id() {
            let frame_id = self.frames.last().unwrap().id;
            let symbol_use = &mut self.uses[symbol_id];
            *symbol_use = match *symbol_use {
                SymbolUse::None => SymbolUse::InFrame { id: frame_id, count: 1 },
                SymbolUse::InFrame { id, count } if id == frame_id => {
                    SymbolUse::InFrame { id, count: count + 1 }
                }
                _ => SymbolUse::InSeveralFrames,
            };
        }
    }
}

impl MergePlan {
    fn add_groups(
        &mut self,
        groups: &[VariableSet],
        variables: &[LocalVariable],
        bindings: &[SymbolId],
        scope_id: ScopeId,
        ctx: &TraverseCtx<'_>,
    ) {
        // The first variable of a group is its host.
        let host = |group: VariableSet| variables[group.trailing_zeros() as usize];
        for &group in groups {
            let LocalVariable { symbol_id: host, kind } = host(group);
            for index in indices(group) {
                let symbol_id = variables[index].symbol_id;
                if kind == VariableKind::Nested || symbol_id != host {
                    self.hosts.insert(symbol_id, host);
                }
            }
        }
        let scoping = ctx.scoping();
        for &group in groups {
            let LocalVariable { symbol_id: host, kind } = host(group);
            let name = scoping.symbol_name(host);
            // Another binding could be in the way between the host and a reference to it. If not,
            // the new name does no harm.
            let mut is_ambiguous = bindings.iter().any(|binding| {
                *binding != host
                    && scoping.symbol_name(*binding) == name
                    && !self.renamed.contains(binding)
                    && self.hosts.get(binding).is_none_or(|host| host == binding)
            });
            if kind == VariableKind::Nested {
                // Outside its old scope, the name could also refer to something outside the function.
                is_ambiguous |= ctx.is_name_taken(scope_id, name.into());
                self.declared_at_start.push((scope_id, host));
            }
            if is_ambiguous {
                self.renamed.insert(host);
            }
        }
    }
}

/// Where `break` and `continue` go.
struct JumpTarget<'a> {
    labels: Vec<Ident<'a>>,
    /// Whether this is a loop or `switch`.
    allows_unlabeled_break: bool,
    live_after_break: VariableSet,
    live_after_continue: Option<VariableSet>,
}

/// The collections of [`Liveness`], kept to use their memory again for the next function.
#[derive(Default)]
struct LivenessBuffers<'a> {
    /// The targets of assignments whose value is never read, and their variables.
    dead_assignments: FxHashMap<ReferenceId, usize>,
    /// Pairs of variables where one is assigned to the other. Merging them removes the assignment.
    copies: Vec<(usize, usize)>,
    targets: Vec<JumpTarget<'a>>,
    /// The variables to merge with each other.
    groups: Vec<VariableSet>,
}

/// Walks a function backwards. Each `visit_*` method takes the variables that are live after a node
/// and returns those that are live before it.
struct Liveness<'a, 'b> {
    uses: &'b IndexVec<SymbolId, SymbolUse>,
    ctx: &'b TraverseCtx<'a>,
    all_variables: VariableSet,
    /// The variables that each variable can't share a binding with.
    interferes: [VariableSet; MAX_VARIABLES],
    buffers: &'b mut LivenessBuffers<'a>,
    /// Variables used by syntax that is not modelled here, and the ones that rely on starting out
    /// as `undefined`.
    excluded: VariableSet,
    /// Labels of the loop being entered.
    labels: Vec<Ident<'a>>,
    loop_depth: usize,
    /// Live where an exception thrown by the current code goes. Any expression can throw.
    live_after_throw: VariableSet,
    live_after_return: VariableSet,
    /// Live at the end of the current optional chain.
    live_after_chain: VariableSet,
}

impl<'a, 'b> Liveness<'a, 'b> {
    fn new(
        uses: &'b IndexVec<SymbolId, SymbolUse>,
        variables: usize,
        buffers: &'b mut LivenessBuffers<'a>,
        ctx: &'b TraverseCtx<'a>,
    ) -> Self {
        buffers.dead_assignments.clear();
        buffers.copies.clear();
        Self {
            uses,
            ctx,
            all_variables: (0..variables).map(bit).fold(0, |a, b| a | b),
            interferes: [0; MAX_VARIABLES],
            buffers,
            excluded: 0,
            labels: vec![],
            loop_depth: 0,
            live_after_throw: 0,
            live_after_return: 0,
            live_after_chain: 0,
        }
    }

    /// Assign each variable to the first group that it doesn't interfere with. Leaves the groups that
    /// change something in the buffer.
    fn group(mut self, variables: &[LocalVariable], live_at_start: VariableSet) {
        let is_param = |index: usize| variables[index].kind == VariableKind::Parameter;
        let params =
            (0..variables.len()).filter(|&index| is_param(index)).map(bit).fold(0, |a, b| a | b);
        for index in indices(params) {
            // Every parameter is assigned before the body starts.
            self.assign(index, live_at_start | params, None);
        }
        self.excluded |= live_at_start & !params;

        let LivenessBuffers { copies, groups, .. } = self.buffers;
        groups.clear();
        for index in indices(self.all_variables & !self.excluded) {
            let fits =
                |&group: &VariableSet| group & self.interferes[index] == 0 && !is_param(index);
            let copied = copies.iter().find_map(|&(a, b)| {
                let other = match index {
                    _ if a == index => b,
                    _ if b == index => a,
                    _ => return None,
                };
                groups.iter().position(|group| group & bit(other) != 0 && fits(group))
            });
            if let Some(group) = copied.or_else(|| groups.iter().position(fits)) {
                groups[group] |= bit(index);
            } else {
                groups.push(bit(index));
            }
        }
        // Another variable at the start only costs a comma, and removes the `let` in a block.
        let is_merged = |group: VariableSet| group.count_ones() > 1;
        let is_nested = |group: VariableSet| {
            variables[group.trailing_zeros() as usize].kind == VariableKind::Nested
        };
        let declares_at_start = groups.iter().any(|&group| is_merged(group) && is_nested(group));
        groups.retain(|&group| is_merged(group) || (declares_at_start && is_nested(group)));
    }

    fn variable(&self, ident: &IdentifierReference<'a>) -> Option<usize> {
        let reference = self.ctx.scoping().get_reference(ident.reference_id());
        match self.uses[reference.symbol_id()?] {
            SymbolUse::Variable(index) => Some(usize::from(index)),
            _ => None,
        }
    }

    fn read(&self, ident: &IdentifierReference<'a>, live: VariableSet) -> VariableSet {
        live | self.variable(ident).map_or(0, bit)
    }

    /// `value` is the variable whose value is assigned, if it is just that.
    fn assign(&mut self, index: usize, live: VariableSet, value: Option<usize>) -> VariableSet {
        let live = live | self.live_after_throw;
        let own = bit(index);
        let mut others = live & !own;
        if let Some(value) = value {
            // The two have the same value here, so this is no reason to keep them apart.
            others &= !bit(value);
            self.buffers.copies.push((index, value));
        }
        self.interferes[index] |= others;
        for other in indices(others) {
            self.interferes[other] |= own;
        }
        live & !own | self.live_after_throw & own
    }

    fn exclude_all_in(&mut self, visit: impl FnOnce(&mut MentionedVariables<'a, '_>)) {
        let mut mentioned = MentionedVariables { liveness: self, variables: 0 };
        visit(&mut mentioned);
        self.excluded |= mentioned.variables;
    }

    fn visit_statements(&mut self, statements: &[Statement<'a>], live: VariableSet) -> VariableSet {
        statements.iter().rev().fold(live, |live, statement| self.visit_statement(statement, live))
    }

    fn visit_statement(&mut self, statement: &Statement<'a>, live: VariableSet) -> VariableSet {
        match statement {
            Statement::ExpressionStatement(stmt) => self.visit_expression(&stmt.expression, live),
            Statement::VariableDeclaration(declaration) => {
                self.visit_variable_declaration(declaration, live)
            }
            Statement::BlockStatement(block) => self.visit_statements(&block.body, live),
            Statement::IfStatement(stmt) => {
                let consequent = self.visit_statement(&stmt.consequent, live);
                let alternate = stmt
                    .alternate
                    .as_ref()
                    .map_or(live, |alternate| self.visit_statement(alternate, live));
                self.visit_expression(&stmt.test, consequent | alternate)
            }
            Statement::ReturnStatement(stmt) => {
                self.visit_optional(stmt.argument.as_ref(), self.live_after_return)
            }
            Statement::ThrowStatement(stmt) => {
                self.visit_expression(&stmt.argument, self.live_after_throw)
            }
            Statement::BreakStatement(stmt) => {
                let target = self.buffers.targets.iter().rev().find(|target| match &stmt.label {
                    Some(label) => target.labels.contains(&label.name),
                    None => target.allows_unlabeled_break,
                });
                target.map_or(live, |target| target.live_after_break)
            }
            Statement::ContinueStatement(stmt) => {
                let target = self.buffers.targets.iter().rev().find(|target| {
                    target.live_after_continue.is_some()
                        && stmt
                            .label
                            .as_ref()
                            .is_none_or(|label| target.labels.contains(&label.name))
                });
                target.and_then(|target| target.live_after_continue).unwrap_or(live)
            }
            Statement::LabeledStatement(stmt) => {
                self.labels.push(stmt.label.name);
                if matches!(stmt.body, Statement::LabeledStatement(_))
                    || stmt.body.is_iteration_statement()
                {
                    return self.visit_statement(&stmt.body, live);
                }
                self.buffers.targets.push(JumpTarget {
                    labels: std::mem::take(&mut self.labels),
                    allows_unlabeled_break: false,
                    live_after_break: live,
                    live_after_continue: None,
                });
                let live = self.visit_statement(&stmt.body, live);
                self.buffers.targets.pop();
                live
            }
            Statement::WhileStatement(stmt) => self.visit_loop(live, |this, labels, head| {
                let body = this.visit_loop_body(&stmt.body, labels, head, live);
                this.visit_expression(&stmt.test, body | live)
            }),
            Statement::DoWhileStatement(stmt) => self.visit_loop(live, |this, labels, head| {
                let test = this.visit_expression(&stmt.test, head | live);
                this.visit_loop_body(&stmt.body, labels, test, live)
            }),
            Statement::ForStatement(stmt) => {
                let head = self.visit_loop(live, |this, labels, head| {
                    let update = this.visit_optional(stmt.update.as_ref(), head);
                    let body = this.visit_loop_body(&stmt.body, labels, update, live);
                    match &stmt.test {
                        Some(test) => this.visit_expression(test, body | live),
                        None => body,
                    }
                });
                match &stmt.init {
                    Some(ForStatementInit::VariableDeclaration(declaration)) => {
                        self.visit_variable_declaration(declaration, head)
                    }
                    init => self
                        .visit_optional(init.as_ref().map(ForStatementInit::to_expression), head),
                }
            }
            Statement::ForInStatement(stmt) => {
                let head = self.visit_for_each(&stmt.left, &stmt.body, live);
                self.visit_expression(&stmt.right, head)
            }
            Statement::ForOfStatement(stmt) => {
                let head = self.visit_for_each(&stmt.left, &stmt.body, live);
                self.visit_expression(&stmt.right, head)
            }
            Statement::SwitchStatement(stmt) => self.visit_switch(stmt, live),
            Statement::TryStatement(stmt) => self.visit_try(stmt, live),
            // The references in functions and classes belong to another frame.
            Statement::FunctionDeclaration(_)
            | Statement::ClassDeclaration(_)
            | Statement::EmptyStatement(_)
            | Statement::DebuggerStatement(_) => live,
            // In `with`, a name can refer to a property of the object.
            _ => {
                self.excluded = self.all_variables;
                live
            }
        }
    }

    fn visit_variable_declaration(
        &mut self,
        declaration: &VariableDeclaration<'a>,
        live: VariableSet,
    ) -> VariableSet {
        declaration.declarations.iter().rev().fold(live, |live, declarator| {
            let BindingPattern::BindingIdentifier(id) = &declarator.id else {
                self.exclude_all_in(|visitor| visitor.visit_binding_pattern(&declarator.id));
                return self.visit_optional(declarator.init.as_ref(), live);
            };
            let SymbolUse::Variable(index) = self.uses[id.symbol_id()] else {
                return self.visit_optional(declarator.init.as_ref(), live);
            };
            let index = usize::from(index);
            let Some(init) = &declarator.init else {
                if !declaration.kind.is_var() && live & bit(index) != 0 {
                    // Resets the variable to `undefined`, which a shared binding wouldn't.
                    self.excluded |= bit(index);
                }
                return live;
            };
            self.visit_assignment(index, init, true, live)
        })
    }

    /// `is_copy` is whether the variable has the same value as `value` afterwards.
    fn visit_assignment(
        &mut self,
        index: usize,
        value: &Expression<'a>,
        is_copy: bool,
        live: VariableSet,
    ) -> VariableSet {
        let copied = if is_copy && let Expression::Identifier(ident) = value {
            self.variable(ident)
        } else {
            None
        };
        if value.is_anonymous_function_definition() {
            // The function takes the name of the variable.
            self.excluded |= bit(index);
        }
        let live = self.assign(index, live, copied);
        self.visit_expression(value, live)
    }

    /// `visit` takes the variables that are live when the loop repeats, and returns those that are
    /// live when it starts. Repeat it until both are the same.
    fn visit_loop(
        &mut self,
        live: VariableSet,
        visit: impl Fn(&mut Self, &[Ident<'a>], VariableSet) -> VariableSet,
    ) -> VariableSet {
        let labels = std::mem::take(&mut self.labels);
        if self.loop_depth == MAX_LOOP_DEPTH {
            visit(self, &labels, self.all_variables);
            return self.all_variables;
        }
        self.loop_depth += 1;
        let mut head = live;
        loop {
            let next = head | visit(self, &labels, head);
            if next == head {
                break;
            }
            head = next;
        }
        self.loop_depth -= 1;
        head
    }

    fn visit_loop_body(
        &mut self,
        body: &Statement<'a>,
        labels: &[Ident<'a>],
        live_after_continue: VariableSet,
        live_after_break: VariableSet,
    ) -> VariableSet {
        self.buffers.targets.push(JumpTarget {
            labels: labels.to_vec(),
            allows_unlabeled_break: true,
            live_after_break,
            live_after_continue: Some(live_after_continue),
        });
        let live = self.visit_statement(body, live_after_continue);
        self.buffers.targets.pop();
        live
    }

    fn visit_for_each(
        &mut self,
        left: &ForStatementLeft<'a>,
        body: &Statement<'a>,
        live: VariableSet,
    ) -> VariableSet {
        self.exclude_all_in(|visitor| visitor.visit_for_statement_left(left));
        self.visit_loop(live, |this, labels, head| this.visit_loop_body(body, labels, head, live))
    }

    fn visit_switch(&mut self, stmt: &SwitchStatement<'a>, live: VariableSet) -> VariableSet {
        self.buffers.targets.push(JumpTarget {
            labels: vec![],
            allows_unlabeled_break: true,
            live_after_break: live,
            live_after_continue: None,
        });
        // Each case falls through to the next.
        let mut case_starts = vec![live; stmt.cases.len()];
        let mut next_case = live;
        let mut no_match = live;
        for (case, start) in stmt.cases.iter().zip(&mut case_starts).rev() {
            next_case = self.visit_statements(&case.consequent, next_case);
            *start = next_case;
            if case.test.is_none() {
                no_match = next_case;
            }
        }
        self.buffers.targets.pop();
        let mut tests = no_match;
        for (case, start) in stmt.cases.iter().zip(case_starts).rev() {
            if let Some(test) = &case.test {
                tests = self.visit_expression(test, tests | start);
            }
        }
        self.visit_expression(&stmt.discriminant, tests)
    }

    fn visit_try(&mut self, stmt: &TryStatement<'a>, mut live: VariableSet) -> VariableSet {
        let live_after_throw = self.live_after_throw;
        let live_after_return = self.live_after_return;
        let mut targets = None;
        if let Some(finalizer) = &stmt.finalizer {
            // Every way out goes through the finalizer and then continues.
            let continues =
                self.buffers.targets.iter().filter_map(|target| target.live_after_continue);
            let exits =
                self.buffers.targets.iter().map(|target| target.live_after_break).chain(continues);
            let after = exits.fold(live | live_after_throw | live_after_return, |a, b| a | b);
            // The finalizer can also throw instead, or never complete and not need the rest.
            live = self.visit_statements(&finalizer.body, after) | live_after_throw;
            self.live_after_throw = live;
            self.live_after_return = live;
            targets = Some(
                self.buffers
                    .targets
                    .iter_mut()
                    .map(|target| {
                        let saved = (target.live_after_break, target.live_after_continue);
                        target.live_after_break = live;
                        target.live_after_continue = target.live_after_continue.map(|_| live);
                        saved
                    })
                    .collect::<Vec<_>>(),
            );
        }
        if let Some(handler) = &stmt.handler {
            if let Some(param) = &handler.param {
                self.exclude_all_in(|visitor| visitor.visit_catch_parameter(param));
            }
            self.live_after_throw |= self.visit_statements(&handler.body.body, live);
        }
        let live_in_handler = self.live_after_throw;
        let live = self.visit_statements(&stmt.block.body, live);
        self.live_after_throw = live_after_throw;
        self.live_after_return = live_after_return;
        for (target, saved) in self.buffers.targets.iter_mut().zip(targets.into_iter().flatten()) {
            (target.live_after_break, target.live_after_continue) = saved;
        }
        live | live_in_handler
    }

    fn visit_optional(&mut self, expr: Option<&Expression<'a>>, live: VariableSet) -> VariableSet {
        expr.map_or(live, |expr| self.visit_expression(expr, live))
    }

    fn visit_expressions<'e>(
        &mut self,
        expressions: impl DoubleEndedIterator<Item = &'e Expression<'a>>,
        live: VariableSet,
    ) -> VariableSet
    where
        'a: 'e,
    {
        expressions.rev().fold(live, |live, expr| self.visit_expression(expr, live))
    }

    fn visit_arguments(&mut self, arguments: &[Argument<'a>], live: VariableSet) -> VariableSet {
        let expressions = arguments.iter().map(|argument| match argument {
            Argument::SpreadElement(spread) => &spread.argument,
            argument => argument.to_expression(),
        });
        self.visit_expressions(expressions, live)
    }

    /// `live` is what the rest of the chain needs. An optional link can also skip that.
    fn visit_link(
        &mut self,
        object: &Expression<'a>,
        optional: bool,
        live: VariableSet,
    ) -> VariableSet {
        let skipped = if optional { self.live_after_chain } else { 0 };
        self.visit_expression(object, live | skipped)
    }

    fn visit_call(&mut self, call: &CallExpression<'a>, live: VariableSet) -> VariableSet {
        let live = self.visit_arguments(&call.arguments, live);
        self.visit_link(&call.callee, call.optional, live)
    }

    fn visit_member(&mut self, member: &MemberExpression<'a>, live: VariableSet) -> VariableSet {
        let live = match member {
            MemberExpression::ComputedMemberExpression(member) => {
                self.visit_expression(&member.expression, live)
            }
            _ => live,
        };
        self.visit_link(member.object(), member.optional(), live)
    }

    fn visit_expression(&mut self, expr: &Expression<'a>, live: VariableSet) -> VariableSet {
        match expr {
            Expression::Identifier(ident) => self.read(ident, live),
            Expression::CallExpression(call) => self.visit_call(call, live),
            Expression::NewExpression(new) => {
                let live = self.visit_arguments(&new.arguments, live);
                self.visit_expression(&new.callee, live)
            }
            Expression::ChainExpression(chain) => {
                let live_after_chain = std::mem::replace(&mut self.live_after_chain, live);
                let live = match &chain.expression {
                    ChainElement::CallExpression(call) => self.visit_call(call, live),
                    element => element
                        .as_member_expression()
                        .map_or(live, |member| self.visit_member(member, live)),
                };
                self.live_after_chain = live_after_chain;
                live
            }
            Expression::BinaryExpression(binary) => {
                self.visit_expressions([&binary.left, &binary.right].into_iter(), live)
            }
            Expression::LogicalExpression(logical) => {
                let right = self.visit_expression(&logical.right, live);
                self.visit_expression(&logical.left, right | live)
            }
            Expression::ConditionalExpression(conditional) => {
                let consequent = self.visit_expression(&conditional.consequent, live);
                let alternate = self.visit_expression(&conditional.alternate, live);
                self.visit_expression(&conditional.test, consequent | alternate)
            }
            Expression::UnaryExpression(unary) => self.visit_expression(&unary.argument, live),
            Expression::AwaitExpression(await_) => self.visit_expression(&await_.argument, live),
            Expression::YieldExpression(yield_) => {
                self.visit_optional(yield_.argument.as_ref(), live)
            }
            Expression::SequenceExpression(sequence) => {
                self.visit_expressions(sequence.expressions.iter(), live)
            }
            Expression::TemplateLiteral(template) => {
                self.visit_expressions(template.expressions.iter(), live)
            }
            Expression::ArrayExpression(array) => {
                let elements = array.elements.iter().filter_map(|element| match element {
                    ArrayExpressionElement::SpreadElement(spread) => Some(&spread.argument),
                    element => element.as_expression(),
                });
                self.visit_expressions(elements, live)
            }
            Expression::ObjectExpression(object) => {
                object.properties.iter().rev().fold(live, |live, property| match property {
                    ObjectPropertyKind::ObjectProperty(property) => {
                        let live = self.visit_expression(&property.value, live);
                        self.visit_optional(property.key.as_expression(), live)
                    }
                    ObjectPropertyKind::MethodProperty(method) => {
                        self.visit_optional(method.key.as_expression(), live)
                    }
                    ObjectPropertyKind::SpreadProperty(spread) => {
                        self.visit_expression(&spread.argument, live)
                    }
                })
            }
            Expression::AssignmentExpression(assignment) => {
                self.visit_assignment_expression(assignment, live)
            }
            Expression::UpdateExpression(update) => match &update.argument {
                SimpleAssignmentTarget::AssignmentTargetIdentifier(ident) => {
                    let Some(index) = self.variable(ident) else { return live };
                    self.assign(index, live, None) | bit(index)
                }
                target => target
                    .as_member_expression()
                    .map_or(live, |member| self.visit_member(member, live)),
            },
            // Their references belong to another frame.
            Expression::FunctionExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::ClassExpression(_) => live,
            _ => {
                if let Some(member) = expr.as_member_expression() {
                    return self.visit_member(member, live);
                }
                self.exclude_all_in(|visitor| visitor.visit_expression(expr));
                live
            }
        }
    }

    fn visit_assignment_expression(
        &mut self,
        assignment: &AssignmentExpression<'a>,
        live: VariableSet,
    ) -> VariableSet {
        let operator = assignment.operator;
        match &assignment.left {
            AssignmentTarget::AssignmentTargetIdentifier(ident) => {
                let Some(index) = self.variable(ident) else {
                    let right = self.visit_expression(&assignment.right, live);
                    return if operator.is_logical() { right | live } else { right };
                };
                if operator.is_assign() {
                    // A loop is visited again if more turns out to be live.
                    if (live | self.live_after_throw) & bit(index) == 0 {
                        self.buffers.dead_assignments.insert(ident.reference_id(), index);
                    } else {
                        self.buffers.dead_assignments.remove(&ident.reference_id());
                    }
                }
                let assigned =
                    self.visit_assignment(index, &assignment.right, operator.is_assign(), live);
                if operator.is_assign() {
                    assigned
                } else if operator.is_logical() {
                    assigned | live | bit(index)
                } else {
                    assigned | bit(index)
                }
            }
            target => {
                let right = self.visit_expression(&assignment.right, live);
                let live = if operator.is_logical() { right | live } else { right };
                if let Some(member) = target.as_member_expression() {
                    self.visit_member(member, live)
                } else {
                    self.exclude_all_in(|visitor| visitor.visit_assignment_target(target));
                    live
                }
            }
        }
    }
}

struct MentionedVariables<'a, 'b> {
    liveness: &'b Liveness<'a, 'b>,
    variables: VariableSet,
}

impl<'a> VisitJs<'a> for MentionedVariables<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        self.variables = self.liveness.read(ident, self.variables);
    }

    // Variables that a nested function mentions belong to it.
    fn visit_function(&mut self, _: &Function<'a>, _: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _: &ArrowFunctionExpression<'a>) {}
}

/// Rewrites merged variables to their host.
struct VariableMerger<'a, 'b> {
    plan: &'b MergePlan,
    filter: FunctionFilter<'a>,
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VariableMerger<'a, '_> {
    fn is_merged(&self, declarator: &VariableDeclarator<'a>) -> bool {
        declarator
            .id
            .get_binding_identifier()
            .is_some_and(|id| self.plan.hosts.contains_key(&id.symbol_id()))
    }

    /// Turn a merged declarator into an assignment, or into nothing if it has no initializer or
    /// only copies a variable to itself.
    fn take_assignment(
        &mut self,
        mut declarator: VariableDeclarator<'a>,
    ) -> Option<Expression<'a>> {
        let init = declarator.init.take();
        let BindingPattern::BindingIdentifier(id) = &declarator.id else { unreachable!() };
        let symbol_id = id.symbol_id();
        let host = self.plan.hosts[&symbol_id];
        self.ctx.set_current_scope_id(self.ctx.scoping().symbol_scope_id(symbol_id));
        if host == symbol_id {
            self.ctx.notice_change();
        } else {
            self.ctx.drop_variable_declarator(&declarator);
        }
        let init = init?;
        if matches!(&init, Expression::Identifier(ident) if self.resolve(ident) == Some(host)) {
            self.ctx.drop_expression(&init);
            return None;
        }
        let name = self.ctx.symbol_name(host);
        Some(self.ctx.new_binding_assignment(declarator.span, name, host, init))
    }

    fn resolve(&self, ident: &IdentifierReference<'a>) -> Option<SymbolId> {
        self.ctx.scoping().get_reference(ident.reference_id()).symbol_id()
    }

    /// Whether the assignment has no effect, or won't have one because it copies a variable to
    /// another one that is merged with it.
    fn is_redundant(&self, assignment: &AssignmentExpression<'a>) -> bool {
        let AssignmentTarget::AssignmentTargetIdentifier(target) = &assignment.left else {
            return false;
        };
        if self.plan.dead_assignments.contains(&target.reference_id()) {
            return true;
        }
        let Expression::Identifier(value) = &assignment.right else { return false };
        let host = |symbol_id| self.plan.hosts.get(&symbol_id).copied().unwrap_or(symbol_id);
        assignment.operator.is_assign()
            && self
                .resolve(target)
                .zip(self.resolve(value))
                .is_some_and(|(target, value)| target != value && host(target) == host(value))
    }

    /// Visit a callee or an operand, where `(a = b.c)` doesn't mean the same as `b.c`.
    fn visit_operand(&mut self, expr: &mut Expression<'a>) {
        let is_redundant = matches!(expr, Expression::AssignmentExpression(assignment)
            if self.is_redundant(assignment));
        self.visit_expression(expr);
        if is_redundant && (expr.is_identifier_reference() || expr.get_member_expr().is_some()) {
            self.ctx.replace_expression_with(expr, |value, ctx| {
                PeepholeOptimizations::preserve_indirect_access(value.span(), value, ctx)
            });
        }
    }

    fn declare_hosts(&self, scope_id: ScopeId, body: &mut FunctionBody<'a>) {
        let hosts = &self.plan.declared_at_start;
        let start = hosts.partition_point(|&(other, _)| other < scope_id);
        let hosts = hosts[start..].iter().take_while(|&&(other, _)| other == scope_id);
        let span = body.span;
        let declarators = hosts.map(|&(_, symbol_id)| {
            let id = BindingPattern::new_binding_identifier_with_symbol_id(
                span,
                self.ctx.symbol_name(symbol_id),
                symbol_id,
                self.ctx,
            );
            VariableDeclarator::new(span, id, None, None, false, self.ctx)
        });
        let declarators = ArenaVec::from_iter_in(declarators, self.ctx);
        if declarators.is_empty() {
            return;
        }
        let kind = if self.ctx.supports_feature(ESFeature::ES2015BlockScoping) {
            VariableDeclarationKind::Let
        } else {
            VariableDeclarationKind::Var
        };
        let declaration =
            Statement::new_variable_declaration(span, kind, declarators, false, self.ctx);
        body.statements.insert(0, declaration);
    }
}

impl<'a> VisitJsMut<'a> for VariableMerger<'a, '_> {
    fn visit_function(&mut self, function: &mut Function<'a>, flags: ScopeFlags) {
        let scope_id = function.scope_id();
        if !self.filter.contains(scope_id) {
            return;
        }
        let outer = self.ctx.set_changed_function(scope_id);
        walk_js_mut::walk_function(self, function, flags);
        if let Some(body) = &mut function.body {
            self.declare_hosts(scope_id, body);
        }
        self.ctx.set_changed_function(outer);
    }

    fn visit_arrow_function_expression(&mut self, arrow: &mut ArrowFunctionExpression<'a>) {
        let scope_id = arrow.scope_id();
        if !self.filter.contains(scope_id) {
            return;
        }
        let outer = self.ctx.set_changed_function(scope_id);
        walk_js_mut::walk_arrow_function_expression(self, arrow);
        if let Some(body) = arrow.body.as_function_body_mut() {
            self.declare_hosts(scope_id, body);
        }
        self.ctx.set_changed_function(outer);
    }

    fn visit_statements(&mut self, statements: &mut ArenaVec<'a, Statement<'a>>) {
        walk_js_mut::walk_statements(self, statements);
        let has_merged = statements.iter().any(|statement| {
            matches!(statement, Statement::VariableDeclaration(declaration)
                if declaration.declarations.iter().any(|declarator| self.is_merged(declarator)))
        });
        if !has_merged {
            return;
        }
        let mut result = ArenaVec::with_capacity_in(statements.len(), self.ctx);
        for statement in statements.take_in(self.ctx) {
            let Statement::VariableDeclaration(mut declaration) = statement else {
                result.push(statement);
                continue;
            };
            // Assignments split the declaration, because the initializers must keep their order.
            let mut kept = ArenaVec::new_in(self.ctx);
            let (span, kind) = (declaration.span, declaration.kind);
            let flush = |kept: &mut ArenaVec<'a, _>, result: &mut ArenaVec<'a, _>, ctx: &_| {
                if !kept.is_empty() {
                    let kept = std::mem::replace(kept, ArenaVec::new_in(ctx));
                    result.push(Statement::new_variable_declaration(span, kind, kept, false, ctx));
                }
            };
            for declarator in declaration.declarations.drain(..) {
                if !self.is_merged(&declarator) {
                    kept.push(declarator);
                } else if let Some(assignment) = self.take_assignment(declarator) {
                    flush(&mut kept, &mut result, self.ctx);
                    let span = assignment.span();
                    result.push(Statement::new_expression_statement(span, assignment, self.ctx));
                }
            }
            flush(&mut kept, &mut result, self.ctx);
        }
        *statements = result;
    }

    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        let is_redundant = matches!(expr, Expression::AssignmentExpression(assignment)
            if self.is_redundant(assignment));
        walk_js_mut::walk_expression(self, expr);
        if is_redundant && let Expression::AssignmentExpression(assignment) = expr {
            let value = assignment.right.take_in(self.ctx);
            self.ctx.replace_expression(expr, value);
        }
    }

    fn visit_call_expression(&mut self, call: &mut CallExpression<'a>) {
        self.visit_operand(&mut call.callee);
        self.visit_arguments(&mut call.arguments);
    }

    fn visit_tagged_template_expression(&mut self, tagged: &mut TaggedTemplateExpression<'a>) {
        self.visit_operand(&mut tagged.tag);
        self.visit_template_literal(&mut tagged.quasi);
    }

    fn visit_unary_expression(&mut self, unary: &mut UnaryExpression<'a>) {
        self.visit_operand(&mut unary.argument);
    }

    fn visit_decorator(&mut self, decorator: &mut Decorator<'a>) {
        self.visit_operand(&mut decorator.expression);
    }

    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        let Some(symbol_id) = self.resolve(ident) else { return };
        match self.plan.hosts.get(&symbol_id) {
            Some(&host) if host != symbol_id => {
                let name = self.ctx.symbol_name(host);
                self.ctx.rebind_identifier(ident, name, host);
            }
            _ if self.plan.renamed.contains(&symbol_id) => {
                ident.name = self.ctx.symbol_name(symbol_id);
            }
            _ => {}
        }
    }

    fn visit_binding_identifier(&mut self, ident: &mut BindingIdentifier<'a>) {
        if self.plan.renamed.contains(&ident.symbol_id()) {
            ident.name = self.ctx.symbol_name(ident.symbol_id());
        }
    }

    fn visit_object_property(&mut self, property: &mut ObjectProperty<'a>) {
        walk_js_mut::walk_object_property(self, property);
        PeepholeOptimizations::expand_renamed_shorthand(property, self.ctx);
    }
}
