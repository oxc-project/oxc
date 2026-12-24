use std::mem;

use oxc_allocator::{Allocator, ArenaStringBuilder, ArenaVec};
use oxc_ast::ast::Statement;
use oxc_ast_visit::Visit;
use oxc_semantic::{NodeId, Reference, Scoping};
use oxc_str::Ident;
use oxc_syntax::{
    reference::{ReferenceFlags, ReferenceId},
    scope::{ScopeFlags, ScopeId},
    symbol::SymbolId,
};

use super::scopes_collector::ChildScopeCollector;

/// Traverse scope context.
///
/// Contains the scope tree and symbols table, and provides methods to access them.
///
/// `current_scope_id` is the ID of current scope during traversal.
/// `walk_*` functions update this field when entering/exiting a scope.
pub struct TraverseScoping {
    scoping: Scoping,
    uid_generator: Option<UidGenerator>,
    current_scope_id: ScopeId,
    current_hoist_scope_id: ScopeId,
    current_block_scope_id: ScopeId,
    /// Reused collector for the child scopes of reparented scopes.
    child_scope_collector: ChildScopeCollector,
}

struct UidGenerator {
    underscore_count: usize,
    next_id: usize,
}

impl UidGenerator {
    fn new(scoping: &Scoping) -> Self {
        let max_underscores = scoping
            .symbol_names()
            .chain(scoping.root_unresolved_references().keys().map(Ident::as_str))
            .map(|name| name.bytes().take_while(|&byte| byte == b'_').count())
            .max()
            .unwrap_or(0);
        Self { underscore_count: max_underscores + 1, next_id: 0 }
    }

    fn create<'a>(&mut self, allocator: &'a Allocator) -> Ident<'a> {
        let mut buffer = itoa::Buffer::new();
        let digits = buffer.format(self.next_id);
        self.next_id += 1;
        let mut name =
            ArenaStringBuilder::with_capacity_in(self.underscore_count + digits.len(), allocator);
        name.push_ascii_byte_repeat(b'_', self.underscore_count);
        name.push_str(digits);
        Ident::from(name)
    }
}

// Public methods
impl TraverseScoping {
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

    /// Unwrap to [`Scoping`].
    pub fn into_scoping(self) -> Scoping {
        self.scoping
    }

    /// Get mutable scopes tree.
    ///
    /// Private to `traverse_context`: other code changes semantic data only
    /// through the journaling helpers on `TraverseCtx` and the pass flush.
    #[inline]
    pub(super) fn scoping_mut(&mut self) -> &mut Scoping {
        &mut self.scoping
    }

    /// Get iterator over scopes, starting with current scope and working up
    pub fn ancestor_scopes(&self) -> impl Iterator<Item = ScopeId> + '_ {
        self.scoping.scope_ancestors(self.current_scope_id)
    }

    pub(super) fn generate_uid_name<'a>(&mut self, allocator: &'a Allocator) -> Ident<'a> {
        self.uid_generator.get_or_insert_with(|| UidGenerator::new(&self.scoping)).create(allocator)
    }

    /// Create new scope as child of provided scope.
    ///
    /// `flags` provided are amended to inherit from parent scope's flags.
    pub(crate) fn create_child_scope(&mut self, parent_id: ScopeId, flags: ScopeFlags) -> ScopeId {
        let flags = self.scoping.get_new_scope_flags(flags, parent_id);
        self.scoping.add_scope(Some(parent_id), NodeId::DUMMY, flags)
    }

    /// Create new scope as child of current scope.
    ///
    /// `flags` provided are amended to inherit from parent scope's flags.
    pub fn create_child_scope_of_current(&mut self, flags: ScopeFlags) -> ScopeId {
        self.create_child_scope(self.current_scope_id, flags)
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
        stmts: &ArenaVec<'_, Statement<'_>>,
        flags: ScopeFlags,
    ) -> ScopeId {
        // Create new scope as child of parent
        let new_scope_id = self.create_child_scope(self.current_scope_id, flags);

        // Set scopes as children of new scope instead
        self.reparent_child_scopes(Some(new_scope_id), |collector| {
            collector.visit_statements(stmts);
        });

        new_scope_id
    }

    /// Remove `scope_id`, a scope whose node is being unwrapped into its parent, by moving
    /// the direct child scopes of `stmts` (the unwrapped body) up to its parent scope.
    pub(crate) fn remove_scope_above_statements(
        &mut self,
        scope_id: ScopeId,
        stmts: &[Statement<'_>],
    ) {
        let parent_id = self.scoping.scope_parent_id(scope_id);
        self.reparent_child_scopes(parent_id, |collector| {
            for stmt in stmts {
                collector.visit_statement(stmt);
            }
        });
    }

    /// Create a reference bound to a `SymbolId`
    fn create_bound_reference(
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
    pub(super) fn create_unbound_reference(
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
    /// Use `TraverseCtx::create_read_reference`, which also counts the reference.
    pub(super) fn create_reference(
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
}

// Methods used internally within crate
impl TraverseScoping {
    /// Create new `TraverseScoping`
    pub(super) fn new(scoping: Scoping) -> Self {
        Self {
            scoping,
            uid_generator: None,
            // Dummy values. Both immediately overwritten in `walk_program`.
            current_scope_id: ScopeId::new(0),
            current_hoist_scope_id: ScopeId::new(0),
            current_block_scope_id: ScopeId::new(0),
            child_scope_collector: ChildScopeCollector::new(),
        }
    }

    /// Set the parent of the direct child scopes that `collect` visits to `parent_id`.
    pub(super) fn reparent_child_scopes(
        &mut self,
        parent_id: Option<ScopeId>,
        collect: impl FnOnce(&mut ChildScopeCollector),
    ) {
        // `ChildScopeCollector::new` does not allocate.
        let mut collector =
            mem::replace(&mut self.child_scope_collector, ChildScopeCollector::new());
        collect(&mut collector);
        for &child_id in &collector.scope_ids {
            self.scoping.set_scope_parent_id(child_id, parent_id);
        }
        collector.scope_ids.clear();
        self.child_scope_collector = collector;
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
}
