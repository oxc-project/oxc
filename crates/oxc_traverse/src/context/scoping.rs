use std::{cell::Cell, str};

use oxc_allocator::{Allocator, ArenaVec};
use oxc_ast::ast::*;
use oxc_ast_visit::{Visit, walk};
use oxc_semantic::{NodeId, Reference, Scoping};
use oxc_span::{SPAN, Span};
use oxc_str::Ident;
use oxc_syntax::{
    reference::{ReferenceFlags, ReferenceId},
    scope::{ScopeFlags, ScopeId},
    symbol::{SymbolFlags, SymbolId},
};

use crate::{BoundIdentifier, scopes_collector::ChildScopeCollector};

use super::uid::UidGenerator;

/// Traverse scope context.
///
/// Contains the scope tree and symbols table, and provides methods to access them.
///
/// `current_scope_id` is the ID of current scope during traversal.
/// `walk_*` functions update this field when entering/exiting a scope.
pub struct TraverseScoping<'a> {
    scoping: Scoping,
    uid_generator: Option<UidGenerator<'a>>,
    current_scope_id: ScopeId,
    current_hoist_scope_id: ScopeId,
    current_block_scope_id: ScopeId,
}

// Public methods
impl<'a> TraverseScoping<'a> {
    /// Get current scope ID
    #[inline]
    pub fn current_scope_id(&self) -> ScopeId {
        self.current_scope_id
    }

    /// Get current var hoisting scope ID
    #[inline]
    pub(crate) fn current_hoist_scope_id(&self) -> ScopeId {
        self.current_hoist_scope_id
    }

    /// Get current block scope ID
    #[inline]
    pub(crate) fn current_block_scope_id(&self) -> ScopeId {
        self.current_block_scope_id
    }

    /// Get current scope flags
    #[inline]
    pub fn current_scope_flags(&self) -> ScopeFlags {
        self.scoping.scope_flags(self.current_scope_id)
    }

    /// Get scopes tree
    #[inline]
    pub fn scoping(&self) -> &Scoping {
        &self.scoping
    }

    /// Get mutable scopes tree
    #[inline]
    pub fn scoping_mut(&mut self) -> &mut Scoping {
        &mut self.scoping
    }

    /// Get iterator over scopes, starting with current scope and working up
    pub fn ancestor_scopes(&self) -> impl Iterator<Item = ScopeId> + '_ {
        self.scoping.scope_ancestors(self.current_scope_id)
    }

    /// Create new scope as child of provided scope.
    ///
    /// `flags` provided are amended to inherit from parent scope's flags.
    pub fn create_child_scope(&mut self, parent_id: ScopeId, flags: ScopeFlags) -> ScopeId {
        let flags = self.scoping.get_new_scope_flags(flags, parent_id);
        self.scoping.add_scope(Some(parent_id), NodeId::DUMMY, flags)
    }

    /// Create new scope as child of current scope.
    ///
    /// `flags` provided are amended to inherit from parent scope's flags.
    pub fn create_child_scope_of_current(&mut self, flags: ScopeFlags) -> ScopeId {
        self.create_child_scope(self.current_scope_id, flags)
    }

    /// Insert a scope into scope tree below a statement.
    ///
    /// Statement must be in current scope.
    /// New scope is created as child of current scope.
    /// All child scopes of the statement are reassigned to be children of the new scope.
    ///
    /// `flags` provided are amended to inherit from parent scope's flags.
    pub fn insert_scope_below_statement(&mut self, stmt: &Statement, flags: ScopeFlags) -> ScopeId {
        self.insert_scope_below_statement_from_scope_id(stmt, self.current_scope_id, flags)
    }

    /// Insert a scope into scope tree below a statement.
    ///
    /// Statement must be in provided scope.
    /// New scope is created as child of the provided scope.
    /// All child scopes of the statement are reassigned to be children of the new scope.
    ///
    /// `flags` provided are amended to inherit from parent scope's flags.
    pub fn insert_scope_below_statement_from_scope_id(
        &mut self,
        stmt: &Statement,
        scope_id: ScopeId,
        flags: ScopeFlags,
    ) -> ScopeId {
        let mut collector = ChildScopeCollector::new();
        collector.visit_statement(stmt);
        let new_scope_id = self.insert_scope_below(scope_id, &collector.scope_ids, flags);
        self.propagate_direct_eval(new_scope_id, |finder| finder.visit_statement(stmt));
        self.move_references(new_scope_id, |mover| mover.visit_statement(stmt));
        new_scope_id
    }

    /// Insert a scope into scope tree below an expression.
    ///
    /// Expression must be in current scope.
    /// New scope is created as child of current scope.
    /// All child scopes of the expression are reassigned to be children of the new scope.
    ///
    /// `flags` provided are amended to inherit from parent scope's flags.
    pub fn insert_scope_below_expression(
        &mut self,
        expr: &Expression,
        flags: ScopeFlags,
    ) -> ScopeId {
        let mut collector = ChildScopeCollector::new();
        collector.visit_expression(expr);
        let new_scope_id =
            self.insert_scope_below(self.current_scope_id, &collector.scope_ids, flags);
        self.propagate_direct_eval(new_scope_id, |finder| finder.visit_expression(expr));
        self.move_references(new_scope_id, |mover| mover.visit_expression(expr));
        new_scope_id
    }

    /// Move a scope to be a child of `parent_id`.
    ///
    /// If the scope contains a direct `eval()` call, `parent_id` and its ancestors now contain it too,
    /// so they get the `DirectEval` flag.
    pub fn move_scope(&mut self, scope_id: ScopeId, parent_id: ScopeId) {
        self.scoping.change_scope_parent_id(scope_id, Some(parent_id));
        if self.scoping.scope_flags(scope_id).contains_direct_eval() {
            self.insert_direct_eval_flag(parent_id);
        }
    }

    /// Move the scopes of statements which have been moved to a new location in the AST.
    ///
    /// All child scopes of the statements are reassigned to be children of `parent_id`.
    /// If that changes whether they are in strict mode, the `StrictMode` flag of every scope
    /// within the statements is updated to match. Scopes which are strict mode in their own right
    /// (classes, and functions with a `"use strict"` directive) remain strict mode.
    pub fn move_scopes_of_statements(&mut self, stmts: &[Statement], parent_id: ScopeId) {
        let mut collector = ChildScopeCollector::new();
        for stmt in stmts {
            collector.visit_statement(stmt);
        }
        if self.reparent_scopes(&collector.scope_ids, parent_id) {
            let mut updater = StrictModeUpdater { scoping: &mut self.scoping };
            for stmt in stmts {
                updater.visit_statement(stmt);
            }
        }
        self.propagate_direct_eval(parent_id, |finder| {
            for stmt in stmts {
                finder.visit_statement(stmt);
            }
        });
        self.move_references_of_statements(stmts, parent_id);
    }

    /// Move the scopes of expressions which have been moved to a new location in the AST.
    ///
    /// Same as [`TraverseScoping::move_scopes_of_statements`], but for expressions.
    pub fn move_scopes_of_expressions(&mut self, exprs: &[Expression], parent_id: ScopeId) {
        let mut collector = ChildScopeCollector::new();
        for expr in exprs {
            collector.visit_expression(expr);
        }
        if self.reparent_scopes(&collector.scope_ids, parent_id) {
            let mut updater = StrictModeUpdater { scoping: &mut self.scoping };
            for expr in exprs {
                updater.visit_expression(expr);
            }
        }
        self.propagate_direct_eval_of_expressions(exprs, parent_id);
        self.move_references_of_expressions(exprs, parent_id);
    }

    /// Set the `DirectEval` flag on `scope_id` and its ancestors if `exprs`, which have been moved
    /// into that scope, contain a direct `eval()` call.
    ///
    /// [`TraverseScoping::move_scopes_of_expressions`] does this too.
    pub fn propagate_direct_eval_of_expressions(
        &mut self,
        exprs: &[Expression],
        scope_id: ScopeId,
    ) {
        self.propagate_direct_eval(scope_id, |finder| {
            for expr in exprs {
                finder.visit_expression(expr);
            }
        });
    }

    /// Set the scope of references in statements which are now in `scope_id`.
    ///
    /// References within a child scope of the statements are not affected.
    ///
    /// [`TraverseScoping::move_scopes_of_statements`] and the `insert_scope_below_*` methods
    /// do this too.
    pub fn move_references_of_statements(&mut self, stmts: &[Statement], scope_id: ScopeId) {
        self.move_references(scope_id, |mover| {
            for stmt in stmts {
                mover.visit_statement(stmt);
            }
        });
    }

    /// Set the scope of references in expressions which are now in `scope_id`.
    ///
    /// Same as [`TraverseScoping::move_references_of_statements`], but for expressions.
    pub fn move_references_of_expressions(&mut self, exprs: &[Expression], scope_id: ScopeId) {
        self.move_references(scope_id, |mover| {
            for expr in exprs {
                mover.visit_expression(expr);
            }
        });
    }

    fn move_references(&mut self, scope_id: ScopeId, visit: impl FnOnce(&mut ReferenceMover)) {
        visit(&mut ReferenceMover { scoping: &mut self.scoping, scope_id, depth: 0 });
    }

    /// Clear the `DirectEval` flag of a class's scope if the class no longer contains
    /// a direct `eval()` call, after code has been moved out of it.
    pub fn update_direct_eval_of_class(&mut self, class: &Class) {
        let scope_id = class.scope_id();
        if !self.scoping.scope_flags(scope_id).contains_direct_eval() {
            return;
        }
        // Decorators are outside the class's scope
        let mut finder = DirectEvalFinder::default();
        if let Some(heritage) = &class.heritage {
            finder.visit_class_heritage(heritage);
        }
        finder.visit_class_body(&class.body);
        if !finder.found {
            self.scoping.scope_flags_mut(scope_id).remove(ScopeFlags::DirectEval);
        }
    }

    /// Set the `DirectEval` flag on `scope_id` and its ancestors if the code visited by `visit`,
    /// which is now in that scope, contains a direct `eval()` call.
    fn propagate_direct_eval(
        &mut self,
        scope_id: ScopeId,
        visit: impl FnOnce(&mut DirectEvalFinder),
    ) {
        // The flag is set on all ancestors of a direct `eval()`, so if the root scope doesn't
        // have it, there's no need to search
        if !self.scoping.scope_flags(self.scoping.root_scope_id()).contains_direct_eval()
            || self.scoping.scope_flags(scope_id).contains_direct_eval()
        {
            return;
        }

        let mut finder = DirectEvalFinder::default();
        visit(&mut finder);
        if finder.found {
            self.insert_direct_eval_flag(scope_id);
        }
    }

    /// Set the `DirectEval` flag on `scope_id` and all its ancestors.
    fn insert_direct_eval_flag(&mut self, scope_id: ScopeId) {
        let mut next_scope_id = Some(scope_id);
        while let Some(scope_id) = next_scope_id {
            let flags = self.scoping.scope_flags_mut(scope_id);
            if flags.contains_direct_eval() {
                break;
            }
            flags.insert(ScopeFlags::DirectEval);
            next_scope_id = self.scoping.scope_parent_id(scope_id);
        }
    }

    /// Reassign `scope_ids` to be children of `parent_id`.
    ///
    /// Returns `true` if that changes whether any of them are in strict mode.
    fn reparent_scopes(&mut self, scope_ids: &[ScopeId], parent_id: ScopeId) -> bool {
        let is_strict_mode = self.scoping.scope_flags(parent_id).is_strict_mode();
        let mut strict_mode_changed = false;
        for &scope_id in scope_ids {
            if let Some(old_parent_id) = self.scoping.scope_parent_id(scope_id) {
                strict_mode_changed |=
                    self.scoping.scope_flags(old_parent_id).is_strict_mode() != is_strict_mode;
            }
            self.scoping.change_scope_parent_id(scope_id, Some(parent_id));
        }
        strict_mode_changed
    }

    /// Insert a scope into scope tree below a `Vec` of statements.
    ///
    /// Statements must be in current scope.
    /// New scope is created as child of current scope.
    /// All child scopes of the statement are reassigned to be children of the new scope.
    ///
    /// `flags` provided are amended to inherit from parent scope's flags.
    pub fn insert_scope_below_statements(
        &mut self,
        stmts: &ArenaVec<'a, Statement<'a>>,
        flags: ScopeFlags,
    ) -> ScopeId {
        let mut collector = ChildScopeCollector::new();
        collector.visit_statements(stmts);
        let new_scope_id =
            self.insert_scope_below(self.current_scope_id, &collector.scope_ids, flags);
        self.propagate_direct_eval(new_scope_id, |finder| finder.visit_statements(stmts));
        self.move_references(new_scope_id, |mover| mover.visit_statements(stmts));
        new_scope_id
    }

    fn insert_scope_below(
        &mut self,
        scope_id: ScopeId,
        child_scope_ids: &[ScopeId],
        flags: ScopeFlags,
    ) -> ScopeId {
        let new_scope_id = self.create_child_scope(scope_id, flags);

        for &child_id in child_scope_ids {
            self.scoping.set_scope_parent_id(child_id, Some(new_scope_id));
        }

        new_scope_id
    }

    /// Insert a scope between a parent and a child scope.
    ///
    /// For example, given the following scopes
    /// ```ts
    /// parentScope1: {
    ///     childScope: { }
    ///     childScope2: { }
    /// }
    /// ```
    /// and calling this function with `parentScope1` and `childScope`,
    /// the resulting scopes will be:
    /// ```ts
    /// parentScope1: {
    ///     newScope: {
    ///         childScope: { }
    ///     }
    ///     childScope2: { }
    /// }
    /// ```
    pub fn insert_scope_between(
        &mut self,
        parent_id: ScopeId,
        child_id: ScopeId,
        flags: ScopeFlags,
    ) -> ScopeId {
        let scope_id = self.create_child_scope(parent_id, flags);

        debug_assert_eq!(
            self.scoping.scope_parent_id(child_id),
            Some(parent_id),
            "Child scope must be a child of parent scope"
        );

        self.scoping.set_scope_parent_id(child_id, Some(scope_id));
        scope_id
    }

    /// Remove scope for an expression from the scope chain.
    ///
    /// Delete the scope and set parent of its child scopes to its parent scope.
    /// e.g.:
    /// * Starting scopes parentage `A -> B`, `B -> C`, `B -> D`.
    /// * Remove scope `B` from chain.
    /// * End result: scopes `A -> C`, `A -> D`.
    ///
    /// Use this when removing an expression which owns a scope, without removing its children.
    /// For example when unwrapping `(() => foo)()` to just `foo`.
    /// `foo` here could be an expression which itself contains scopes.
    pub fn remove_scope_for_expression(&mut self, scope_id: ScopeId, expr: &Expression) {
        let mut collector = ChildScopeCollector::new();
        collector.visit_expression(expr);

        let parent_id = self.scoping.scope_parent_id(scope_id);
        for child_id in collector.scope_ids {
            self.scoping.set_scope_parent_id(child_id, parent_id);
        }
        if let Some(parent_id) = parent_id {
            self.move_references(parent_id, |mover| mover.visit_expression(expr));
        }
    }

    /// Add binding to `ScopeTree` and `SymbolTable`.
    #[inline]
    pub(crate) fn add_binding(
        &mut self,
        name: Ident<'_>,
        scope_id: ScopeId,
        flags: SymbolFlags,
    ) -> SymbolId {
        self.add_spanned_binding(name, SPAN, scope_id, flags)
    }

    /// Add binding to `ScopeTree` and `SymbolTable` with a source span.
    #[inline]
    pub(crate) fn add_spanned_binding(
        &mut self,
        name: Ident<'_>,
        span: Span,
        scope_id: ScopeId,
        flags: SymbolFlags,
    ) -> SymbolId {
        let symbol_id = self.scoping.create_symbol(span, name, flags, scope_id, NodeId::DUMMY);
        self.scoping.add_binding(scope_id, name, symbol_id);

        symbol_id
    }

    /// Generate binding.
    ///
    /// Creates a symbol with the provided name and flags and adds it to the specified scope.
    pub fn generate_binding(
        &mut self,
        name: Ident<'a>,
        scope_id: ScopeId,
        flags: SymbolFlags,
    ) -> BoundIdentifier<'a> {
        self.generate_spanned_binding(name, SPAN, scope_id, flags)
    }

    /// Generate binding with a source span.
    ///
    /// Creates a symbol with the provided name, span, and flags and adds it to the specified scope.
    pub fn generate_spanned_binding(
        &mut self,
        name: Ident<'a>,
        span: Span,
        scope_id: ScopeId,
        flags: SymbolFlags,
    ) -> BoundIdentifier<'a> {
        let symbol_id = self.add_spanned_binding(name, span, scope_id, flags);
        BoundIdentifier::new(name, symbol_id)
    }

    /// Generate binding in current scope.
    ///
    /// Creates a symbol with the provided name and flags and adds it to the current scope.
    pub fn generate_binding_in_current_scope(
        &mut self,
        name: Ident<'a>,
        flags: SymbolFlags,
    ) -> BoundIdentifier<'a> {
        self.generate_binding(name, self.current_scope_id, flags)
    }

    /// Generate UID var name.
    ///
    /// Finds a unique variable name which does clash with any other variables used in the program.
    ///
    /// Caller must ensure `name` is a valid JS identifier, after a `_` is prepended on start.
    /// The fact that a `_` will be prepended on start means providing an empty string or a string
    /// starting with a digit (0-9) is fine.
    ///
    /// See comments on `UidGenerator` for further details.
    pub fn generate_uid_name(&mut self, name: &str, allocator: &'a Allocator) -> Ident<'a> {
        // If `uid_generator` is not already populated, initialize it
        let uid_generator =
            self.uid_generator.get_or_insert_with(|| UidGenerator::new(&self.scoping, allocator));
        // Generate unique name
        uid_generator.create(name)
    }

    /// Create a reference bound to a `SymbolId`
    pub fn create_bound_reference(
        &mut self,
        symbol_id: SymbolId,
        flags: ReferenceFlags,
    ) -> ReferenceId {
        let reference =
            Reference::new_with_symbol_id(NodeId::DUMMY, symbol_id, self.current_scope_id, flags);
        let reference_id = self.scoping.create_reference(reference);
        self.scoping.add_resolved_reference(symbol_id, reference_id);
        reference_id
    }

    /// Create an unbound reference
    pub fn create_unbound_reference(
        &mut self,
        name: Ident<'_>,
        flags: ReferenceFlags,
    ) -> ReferenceId {
        let reference = Reference::new(NodeId::DUMMY, self.current_scope_id, flags);
        let reference_id = self.scoping.create_reference(reference);
        self.scoping.add_root_unresolved_reference(name, reference_id);
        reference_id
    }

    /// Create a reference optionally bound to a `SymbolId`.
    ///
    /// If you know if there's a `SymbolId` or not, prefer `TraverseCtx::create_bound_reference`
    /// or `TraverseCtx::create_unbound_reference`.
    pub fn create_reference(
        &mut self,
        name: Ident<'_>,
        symbol_id: Option<SymbolId>,
        flags: ReferenceFlags,
    ) -> ReferenceId {
        if let Some(symbol_id) = symbol_id {
            self.create_bound_reference(symbol_id, flags)
        } else {
            self.create_unbound_reference(name, flags)
        }
    }

    /// Create reference in current scope, looking up binding for `name`
    pub fn create_reference_in_current_scope(
        &mut self,
        name: Ident<'_>,
        flags: ReferenceFlags,
    ) -> ReferenceId {
        let symbol_id = self.scoping.find_binding(self.current_scope_id, name);
        self.create_reference(name, symbol_id, flags)
    }

    /// Delete a reference.
    ///
    /// Provided `name` must match `reference_id`.
    pub fn delete_reference(&mut self, reference_id: ReferenceId, name: Ident<'_>) {
        let symbol_id = self.scoping.get_reference(reference_id).symbol_id();
        if let Some(symbol_id) = symbol_id {
            self.scoping.delete_resolved_reference(symbol_id, reference_id);
        } else {
            self.scoping.delete_root_unresolved_reference(name, reference_id);
        }
    }

    /// Delete reference for an `IdentifierReference`.
    pub fn delete_reference_for_identifier(&mut self, ident: &IdentifierReference) {
        self.delete_reference(ident.reference_id(), ident.name);
    }

    /// Rebind an existing reference to `symbol_id`.
    ///
    /// The reference keeps its `ReferenceId` and flags. It is removed from the resolved references
    /// of the symbol it currently points to (or from root unresolved references if it is
    /// unresolved), and added to the resolved references of `symbol_id`.
    ///
    /// Provided `name` must be the current name of `reference_id`.
    /// This does not change the name of the `IdentifierReference` in the AST.
    pub fn rebind_reference(
        &mut self,
        reference_id: ReferenceId,
        name: Ident<'_>,
        symbol_id: SymbolId,
    ) {
        self.delete_reference(reference_id, name);
        self.scoping.get_reference_mut(reference_id).set_symbol_id(symbol_id);
        self.scoping.add_resolved_reference(symbol_id, reference_id);
    }
}

// Methods used internally within crate
impl TraverseScoping<'_> {
    /// Create new `TraverseScoping`
    pub(super) fn new(scoping: Scoping) -> Self {
        Self {
            scoping,
            uid_generator: None,
            // Dummy values. Both immediately overwritten in `walk_program`.
            current_scope_id: ScopeId::new(0),
            current_hoist_scope_id: ScopeId::new(0),
            current_block_scope_id: ScopeId::new(0),
        }
    }

    /// Consume [`TraverseScoping`] and return [`Scoping`].
    pub(super) fn into_scoping(self) -> Scoping {
        self.scoping
    }

    /// Set current scope ID
    #[inline]
    pub(crate) fn set_current_scope_id(&mut self, scope_id: ScopeId) {
        self.current_scope_id = scope_id;
    }

    /// Set current hoist scope ID
    #[inline]
    pub(crate) fn set_current_hoist_scope_id(&mut self, scope_id: ScopeId) {
        self.current_hoist_scope_id = scope_id;
    }

    /// Set current block scope ID
    #[inline]
    pub(crate) fn set_current_block_scope_id(&mut self, scope_id: ScopeId) {
        self.current_block_scope_id = scope_id;
    }

    pub fn delete_typescript_bindings(&mut self) {
        self.scoping.delete_typescript_bindings();
    }
}

/// Visitor which sets the `StrictMode` flag of each scope it visits from its parent scope's,
/// for [`TraverseScoping::move_scopes_of_statements`] and
/// [`TraverseScoping::move_scopes_of_expressions`].
///
/// Parent scopes are visited before their children, so each parent's flag is already up to date.
struct StrictModeUpdater<'s> {
    scoping: &'s mut Scoping,
}

impl Visit<'_> for StrictModeUpdater<'_> {
    fn enter_scope(&mut self, flags: ScopeFlags, scope_id: &Cell<Option<ScopeId>>) {
        let scope_id = scope_id.get().unwrap();
        let parent_id = self.scoping.scope_parent_id(scope_id).unwrap();
        // `flags` includes `StrictMode` for classes and functions with a `"use strict"` directive.
        let is_strict_mode =
            self.scoping.scope_flags(parent_id).is_strict_mode() || flags.is_strict_mode();
        self.scoping.scope_flags_mut(scope_id).set(ScopeFlags::StrictMode, is_strict_mode);
    }
}

/// Visitor which finds a direct `eval()` call, including within nested functions.
#[derive(Default)]
struct DirectEvalFinder {
    found: bool,
}

impl<'a> Visit<'a> for DirectEvalFinder {
    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        if !self.found {
            walk::walk_statement(self, stmt);
        }
    }

    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if !self.found {
            walk::walk_expression(self, expr);
        }
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if !call.optional && call.callee.is_specific_id("eval") {
            self.found = true;
        } else {
            walk::walk_call_expression(self, call);
        }
    }
}

/// Visitor which sets the scope of the references directly in the visited code.
///
/// References within a child scope are skipped.
struct ReferenceMover<'s> {
    scoping: &'s mut Scoping,
    scope_id: ScopeId,
    /// Number of child scopes the visitor is currently inside
    depth: u32,
}

impl<'a> Visit<'a> for ReferenceMover<'_> {
    fn enter_scope(&mut self, _flags: ScopeFlags, _scope_id: &Cell<Option<ScopeId>>) {
        self.depth += 1;
    }

    fn leave_scope(&mut self) {
        self.depth -= 1;
    }

    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        if self.depth == 0
            && let Some(reference_id) = ident.reference_id.get()
        {
            self.scoping.get_reference_mut(reference_id).set_scope_id(self.scope_id);
        }
    }

    // Everything in these nodes is within their own scope, so there is no need to visit them

    fn visit_function(&mut self, _it: &Function<'a>, _flags: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _it: &ArrowFunctionExpression<'a>) {}

    fn visit_block_statement(&mut self, _it: &BlockStatement<'a>) {}

    fn visit_static_block(&mut self, _it: &StaticBlock<'a>) {}
}
