use std::{collections::hash_map::Entry, fmt, mem};

use rustc_hash::{FxHashMap, FxHashSet};
use self_cell::self_cell;
use smallvec::SmallVec;

use oxc_allocator::{Allocator, ArenaVec, BitSet, CloneIn, hash_map::EntryRef};
use oxc_ast_macros::ast;
use oxc_index::IndexVec;
use oxc_span::Span;
use oxc_str::{ArenaIdentHashMap, Ident, JSStr};
use oxc_syntax::constant_value::ConstantValue;
use oxc_syntax::{
    label::LabelId,
    node::NodeId,
    reference::{Reference, ReferenceId},
    scope::{ScopeFlags, ScopeId},
    symbol::{SymbolFlags, SymbolId},
};

use crate::multi_index_vec::multi_index_vec;

pub type Bindings<'a> = ArenaIdentHashMap<'a, SymbolId>;
pub type UnresolvedReferences<'a> = ArenaIdentHashMap<'a, ArenaVec<'a, ReferenceId>>;

/// One declaration of a symbol that is declared more than once.
///
/// A `var` redeclaring a catch parameter also links that parameter to the separate
/// enclosing var binding; see [`Scoping::catch_var_binding`].
#[ast]
#[derive(Clone, Debug)]
#[generate_derive(CloneIn)]
pub struct Redeclaration {
    pub span: Span,
    pub declaration: NodeId,
    pub flags: SymbolFlags,
}

multi_index_vec! {
    /// Scope tree stored as struct-of-arrays in a single allocation.
    ///
    /// Contains parent IDs, node IDs, and flags for all scopes. Using a single
    /// allocation with one `len`/`cap` instead of 3 separate `IndexVec`s saves
    /// memory (no redundant len/cap) and CPU (one bounds check, one capacity
    /// check on push).
    struct ScopeTable<ScopeId> {
        parent_ids => parent_ids_mut: Option<ScopeId>,
        node_ids => node_ids_mut: NodeId,
        flags => flags_mut: ScopeFlags,
    }
}

multi_index_vec! {
    /// Symbol table stored as struct-of-arrays in a single allocation.
    ///
    /// Contains spans, flags, scope IDs, and declaration node IDs for all symbols.
    /// Using a single allocation with one `len`/`cap` instead of 4 separate `IndexVec`s
    /// saves memory and CPU.
    struct SymbolTable<SymbolId> {
        symbol_spans => symbol_spans_mut: Span,
        symbol_flags => symbol_flags_mut: SymbolFlags,
        symbol_scope_ids => symbol_scope_ids_mut: ScopeId,
        symbol_declarations => symbol_declarations_mut: NodeId,
    }
}

/// # Symbol Table and Scope Tree
///
/// ## Symbol Table
///
/// `SoA` (Struct of Arrays) for memory efficiency.
///
/// Most symbols won't have redeclarations, so instead of storing `Vec<Span>` directly in
/// `redeclare_variables` (32 bytes per symbol), store `Option<RedeclarationId>` (4 bytes).
/// That ID indexes into `redeclarations` where the actual `Vec<Span>` is stored.
///
/// ## Scope Tree
///
use crate::ts_enum::EnumData;

/// The scope tree stores lexical scopes created by a program, and all the
/// variable bindings each scope creates.
///
/// - All scopes have a parent scope, except the root scope.
/// - Scopes can have 0 or more child scopes.
/// - Nodes that create a scope store the [`ScopeId`] of the scope they create.
pub struct Scoping {
    /* Symbol Table - single allocation for all symbol-indexed flat fields */
    symbol_table: SymbolTable,

    pub(crate) references: IndexVec<ReferenceId, Reference>,

    /// Function or Variable Symbol IDs that are marked with `@__NO_SIDE_EFFECTS__`.
    pub(crate) no_side_effects: FxHashSet<SymbolId>,

    /// Pre-computed enum member values and scope mappings.
    pub(crate) enum_data: EnumData,

    /// Whether the program contains a decorator or an `accessor` class property.
    pub(crate) has_decorators_or_auto_accessors: bool,

    /* Scope Tree - single allocation for all scope-indexed flat fields */
    scope_table: ScopeTable,

    pub(crate) cell: ScopingCell,
}

impl fmt::Debug for Scoping {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        f.debug_struct("Scoping").finish()
    }
}

impl Default for Scoping {
    fn default() -> Self {
        Self::new_with_allocator(Allocator::default())
    }
}

impl Scoping {
    /// Create an empty [`Scoping`] with capacity for the given number of symbols, references and scopes.
    ///
    /// For a small file, the arena which holds symbol names, bindings, and resolved references is created
    /// with a size estimated from those counts, instead of [`Allocator`]'s default chunk size (16 KiB).
    /// This matters to consumers which keep the `Scoping`s of many files alive at the same time:
    /// the default chunk size is far more than most files need.
    ///
    /// Larger files are unaffected. Their arena starts with the default chunk size and grows from there.
    pub(crate) fn with_capacity(symbols: usize, references: usize, scopes: usize) -> Self {
        // Estimate of bytes the arena needs, fitted to arena usage across the 46k modules of
        // a large application build.
        //
        // * Per symbol: Name (`Ident` + the string itself), `Vec` of resolved references,
        //   entry in a bindings hash map (including the smaller tables which are discarded as the map grows).
        // * Per reference: `ReferenceId` in a `Vec` of resolved references (including the smaller
        //   buffers which are discarded as the `Vec` grows).
        // * Per scope: Minimum size of a bindings hash table.
        const BYTES_PER_SYMBOL: usize = 160;
        const BYTES_PER_REFERENCE: usize = 16;
        const BYTES_PER_SCOPE: usize = 64;

        // Lower bound on the estimate. `Allocator` rounds this up to a 1 KiB chunk.
        //
        // Consumers add symbols and bindings after `SemanticBuilder` has finished
        // (e.g. a bundler creating a namespace symbol for every module). If the arena has no room
        // for them, it adds another chunk, which is 16 KiB at minimum. Without this lower bound,
        // a few symbols added to a file which has next to none of its own would do that.
        const MIN_ARENA_CAPACITY: usize = 512;

        // `Allocator`'s default chunk size. Only use the estimate if it's smaller than this,
        // so that the arena's first chunk is never larger than it would be by default.
        const DEFAULT_ARENA_CAPACITY: usize = 16 * 1024;

        let arena_capacity = symbols
            .saturating_mul(BYTES_PER_SYMBOL)
            .saturating_add(references.saturating_mul(BYTES_PER_REFERENCE))
            .saturating_add(scopes.saturating_mul(BYTES_PER_SCOPE))
            .max(MIN_ARENA_CAPACITY);

        let allocator = if arena_capacity < DEFAULT_ARENA_CAPACITY {
            Allocator::with_capacity(arena_capacity)
        } else {
            Allocator::default()
        };

        let mut scoping = Self::new_with_allocator(allocator);
        scoping.reserve(symbols, references, scopes);
        scoping
    }

    fn new_with_allocator(allocator: Allocator) -> Self {
        Self {
            symbol_table: SymbolTable::new(),
            references: IndexVec::new(),
            no_side_effects: FxHashSet::default(),
            enum_data: EnumData::default(),
            has_decorators_or_auto_accessors: false,
            scope_table: ScopeTable::new(),
            cell: ScopingCell::new(allocator, |allocator| ScopingInner {
                symbol_names: ArenaVec::new_in(&allocator),
                resolved_references: ArenaVec::new_in(&allocator),
                symbol_redeclarations: FxHashMap::default(),
                bindings: IndexVec::new(),
                root_unresolved_references: UnresolvedReferences::new_in(allocator),
                label_names: ArenaVec::new_in(&allocator),
                label_depths: ArenaVec::new_in(&allocator),
                has_unresolved_labels: false,
            }),
        }
    }
}

/// [`ScopingCell`] contains parts of [`Scoping`] which are 2-dimensional structures
/// e.g. `Vec<Vec<T>>`, `HashMap<Vec<T>>`, `Vec<HashMap<T>>`.
///
/// These structures are very expensive to construct and drop, due to the large number of allocations /
/// deallocations involved. Therefore, we store them in an arena allocator to:
/// 1. Avoid costly heap allocations.
/// 2. Be able to drop all the data cheaply in one go.
///
/// We use [`self_cell!`] to be able to store the `Allocator` alongside `Vec`s and `HashMap`s which store
/// their data in that `Allocator` (self-referential struct).
///
/// Conceptually, these structures own their data, and so `ScopingCell` (and therefore also `Scoping`)
/// should be `Send` and `Sync`, exactly as it would be if `ScopingCell` contained standard heap-allocated
/// `Vec`s and `HashMap`s.
///
/// However, the use of an arena allocator complicates matters, because `Allocator` is not `Sync`,
/// and `oxc_allocator::Vec` is not `Send`.
///
/// ### `Sync`
///
/// For it to be safe for `&ScopingCell` to be sent across threads, we must make it impossible to obtain
/// multiple `&Allocator` references from them on different threads, because those references could be
/// used to allocate into the same arena simultaneously. `Allocator` is not thread-safe, and this would
/// likely be undefined behavior.
///
/// We prevent this by wrapping the struct created by `self_cell!` in a further wrapper.
/// That outer wrapper prevents access to `with_dependent` and `borrow_owner` methods of `ScopingCellInner`,
/// which allow obtaining `&Allocator` from a `&ScopingCell`.
///
/// The only method which *does* allow access to `&Allocator` is `with_dependent_mut`.
/// It takes `&mut self`, which guarantees exclusive access to `ScopingCell`. Therefore, no other code
/// (on any thread) can simultaneously have access to the `Allocator` during a call to `with_dependent_mut`.
///
/// `allocator_used_bytes` obtains an `&Allocator` reference internally, without taking `&mut self`.
/// But it doesn't mutate the `Allocator` in any way, and it doesn't expose the `&Allocator` to user.
/// By taking `&self`, it guarantees that `with_dependent_mut` cannot be called at the same time.
///
/// ### `Send`
///
/// `Allocator` is `Send`. `oxc_allocator::Vec` is not, but that restriction is purely to prevent a `Vec`
/// being moved to different thread from the `Allocator`, which would allow multiple threads making
/// allocations in that arena simultaneously.
///
/// Here, the `Allocator` and the `Vec`s are contained in the same struct, and moving them to another
/// thread *together* does not cause a problem.
///
/// This is all enclosed in a module, to prevent access to `ScopingCellInner` directly.
mod scoping_cell {
    use super::*;

    // Inner self-referential struct containing `Allocator` and `ScopingInner`,
    // where `ScopingInner` contains `Vec`s and `HashMap`s which store their data in the `Allocator`.
    self_cell!(
        pub struct ScopingCellInner {
            owner: Allocator,
            #[covariant]
            dependent: ScopingInner,
        }
    );

    /// Wrapper around [`ScopingCellInner`], which only provides methods that give access to an
    /// `&Allocator` reference if provided with `&mut ScopingCell`. See comments above.
    #[repr(transparent)]
    pub struct ScopingCell(ScopingCellInner);

    #[expect(clippy::inline_always)] // All methods just delegate
    impl ScopingCell {
        /// Construct a new [`ScopingCell`] with an [`Allocator`] and `dependent_builder` function.
        #[inline(always)]
        pub fn new(
            allocator: Allocator,
            dependent_builder: impl for<'_q> FnOnce(&'_q Allocator) -> ScopingInner<'_q>,
        ) -> Self {
            Self(ScopingCellInner::new(allocator, dependent_builder))
        }

        /// Borrow [`ScopingInner`].
        #[inline(always)]
        pub fn borrow_dependent(&self) -> &ScopingInner<'_> {
            self.0.borrow_dependent()
        }

        /// Call given closure `func` with an unique reference to [`ScopingInner`].
        #[inline(always)]
        pub fn with_dependent_mut<'outer_fn, Ret>(
            &'outer_fn mut self,
            func: impl for<'_q> FnOnce(&'_q Allocator, &'outer_fn mut ScopingInner<'_q>) -> Ret,
        ) -> Ret {
            self.0.with_dependent_mut(func)
        }

        /// Calculate the total size of data used in the [`Allocator`], in bytes.
        ///
        /// See [`Allocator::used_bytes`] for more info.
        #[expect(clippy::unnecessary_safety_comment)]
        #[inline(always)]
        pub fn allocator_used_bytes(&self) -> usize {
            // SAFETY:
            // `with_dependent_mut` is the only method which gives access to the `Allocator`, and it
            // takes `&mut self`. This method takes `&self`, which means it can't be called at the same
            // time as `with_dependent_mut` (or within `with_dependent_mut`'s callback closure).
            //
            // Therefore, the only other references to `&Allocator` which can be held at this point
            // are in other calls to this method on other threads.
            // `used_bytes` does not perform allocations, or mutate the `Allocator` in any way.
            // So it's fine if 2 threads are calling this method simultaneously, because they're
            // both performing read-only actions.
            //
            // Another thread could simultaneously hold a reference to `&ScopingInner` via `borrow_dependent`,
            // but the `Vec`s and `HashMap`s in `ScopingInner` don't allow making allocations in the arena
            // without a `&mut` reference (e.g. `Vec::push` takes `&mut self`). Such mutable references
            // cannot be obtained from an immutable `&ScopingInner` reference.
            // So there's no way for simultaneous usage of `borrow_dependent` on another thread to break
            // the guarantee that no mutation of the `Allocator` can occur during this method.
            self.0.borrow_owner().used_bytes()
        }

        /// Consume [`ScopingCell`] and return the [`Allocator`] it contains.
        #[expect(dead_code)]
        #[inline(always)]
        pub fn into_owner(self) -> Allocator {
            self.0.into_owner()
        }
    }

    /// SAFETY: `ScopingCell` can be `Send` because both the `Allocator`, and the `Vec`s / `HashMap`s
    /// storing their data in that `Allocator`, are moved to another thread together.
    ///
    /// One case doesn't fit that "moved together" picture: `ReplaceWith`'s panic path (in `oxc_allocator`)
    /// writes a dummy backed by its own dedicated, global `'static` allocator, which does *not* travel
    /// with this bundle. Sending is still sound, because each such dummy allocator is exclusively owned -
    /// reachable only through the single value that holds it, and mutated only via `&mut` to that value -
    /// so no two threads can ever touch one. The invariant this impl really rests on is single-ownership
    /// of each referenced allocator, not co-location.
    unsafe impl Send for ScopingCell {}

    /// SAFETY: `ScopingCell` can be `Sync` if `ScopingInner` is `Sync`, because `ScopingCell` provides
    /// no methods which give access to an `&Allocator` reference, except when taking `&mut self`,
    /// which guarantees exclusive access. See further explanation above.
    unsafe impl<'cell> Sync for ScopingCell where ScopingInner<'cell>: Sync {}
}
use scoping_cell::ScopingCell;

pub struct ScopingInner<'cell> {
    /* Symbol Table Fields */
    symbol_names: ArenaVec<'cell, Ident<'cell>>,
    resolved_references: ArenaVec<'cell, ArenaVec<'cell, ReferenceId>>,
    /// Redeclarations of a symbol.
    ///
    /// NOTE:
    /// Once a symbol is redeclared, there are at least two entries here. The first
    /// entry is the original symbol information, and the rest are redeclarations.
    /// i.e. `symbol_redeclarations[symbol_id].len() >= 2` always.
    ///
    /// This also encodes catch/var links: see [`Scoping::catch_var_binding`].
    symbol_redeclarations: FxHashMap<SymbolId, ArenaVec<'cell, Redeclaration>>,
    /* Scope Tree Fields */
    /// Symbol bindings in a scope.
    ///
    /// A binding is a mapping from an identifier name to its [`SymbolId`]
    pub(crate) bindings: IndexVec<ScopeId, Bindings<'cell>>,

    pub(crate) root_unresolved_references: UnresolvedReferences<'cell>,

    /* Label Table Fields */
    label_names: ArenaVec<'cell, Ident<'cell>>,
    label_depths: ArenaVec<'cell, u32>,
    has_unresolved_labels: bool,
}

// Symbol Table Methods
impl Scoping {
    /// Returns the number of symbols in this table.
    #[inline]
    pub fn symbols_len(&self) -> usize {
        self.symbol_table.len()
    }

    /// Returns `true` if this table contains no symbols.
    #[inline]
    pub fn symbols_is_empty(&self) -> bool {
        self.symbol_table.is_empty()
    }

    /// Returns the number of references in this table.
    #[inline]
    pub fn references_len(&self) -> usize {
        self.references.len()
    }

    /// Iterate all symbol names in insertion order.
    pub fn symbol_names(&self) -> impl ExactSizeIterator<Item = &str> + '_ {
        self.cell.borrow_dependent().symbol_names.iter().map(Ident::as_str)
    }

    /// Iterate resolved reference ID lists for each symbol.
    pub fn resolved_references(
        &self,
    ) -> impl ExactSizeIterator<Item = &ArenaVec<'_, ReferenceId>> + '_ {
        self.cell.borrow_dependent().resolved_references.iter()
    }

    /// Iterate over all symbol IDs in this table.
    ///
    /// Use [`ScopeTree::iter_bindings_in`] to only iterate over symbols declared in a specific
    /// scope.
    ///
    /// [`ScopeTree::iter_bindings_in`]: crate::scoping::Scoping::iter_bindings_in
    pub fn symbol_ids(&self) -> impl ExactSizeIterator<Item = SymbolId> + '_ {
        self.symbol_table.iter_ids()
    }

    /// Get the [`Span`] of the [`AstNode`] declaring a symbol.
    ///
    /// [`AstNode`]: crate::node::AstNode
    #[inline]
    pub fn symbol_span(&self, symbol_id: SymbolId) -> Span {
        *self.symbol_table.symbol_spans(symbol_id)
    }

    /// Set the span of `symbol_id`.
    #[inline]
    pub fn set_symbol_span(&mut self, symbol_id: SymbolId, span: Span) {
        *self.symbol_table.symbol_spans_mut(symbol_id) = span;
    }

    /// Get the identifier name a symbol is bound to.
    #[inline]
    pub fn symbol_name(&self, symbol_id: SymbolId) -> &str {
        self.cell.borrow_dependent().symbol_names[symbol_id.index()].as_str()
    }

    /// Get the [`Ident`] for the identifier name a symbol is bound to.
    #[inline]
    pub fn symbol_ident(&self, symbol_id: SymbolId) -> Ident<'_> {
        self.cell.borrow_dependent().symbol_names[symbol_id.index()]
    }

    /// Rename a symbol.
    #[inline]
    pub fn set_symbol_name(&mut self, symbol_id: SymbolId, name: Ident<'_>) {
        self.cell.with_dependent_mut(|allocator, cell| {
            cell.symbol_names[symbol_id.index()] = name.clone_in(allocator);
        });
    }

    /// Rename multiple symbols to the same name.
    ///
    /// The name is allocated once in the semantic arena and shared between all symbols.
    #[inline]
    pub fn set_symbol_names(&mut self, symbol_ids: &[SymbolId], name: Ident<'_>) {
        if symbol_ids.is_empty() {
            return;
        }
        self.cell.with_dependent_mut(|allocator, cell| {
            let name = name.clone_in(allocator);
            for &symbol_id in symbol_ids {
                cell.symbol_names[symbol_id.index()] = name;
            }
        });
    }

    /// Get the [`SymbolFlags`] for a symbol, which describe how the symbol is declared.
    ///
    /// To find how a symbol is used, use [`Scoping::get_resolved_references`].
    #[inline]
    pub fn symbol_flags(&self, symbol_id: SymbolId) -> SymbolFlags {
        *self.symbol_table.symbol_flags(symbol_id)
    }

    /// Get a mutable reference to a symbol's [flags](SymbolFlags).
    #[inline]
    pub fn symbol_flags_mut(&mut self, symbol_id: SymbolId) -> &mut SymbolFlags {
        self.symbol_table.symbol_flags_mut(symbol_id)
    }

    #[inline]
    /// Get all redeclarations associated with a symbol.
    pub fn symbol_redeclarations(&self, symbol_id: SymbolId) -> &[Redeclaration] {
        self.cell.borrow_dependent().symbol_redeclarations.get(&symbol_id).map_or_else(
            || {
                static EMPTY: &[Redeclaration] = &[];
                EMPTY
            },
            |v| v.as_slice(),
        )
    }

    /// Whether any declaration of this symbol contributes a runtime binding.
    /// Merged flags can include an ambient declaration or overload signature
    /// alongside a runtime implementation.
    #[inline]
    pub fn has_runtime_declaration(&self, symbol_id: SymbolId) -> bool {
        let flags = self.symbol_flags(symbol_id);
        flags.is_runtime_declaration()
            || (flags.is_value()
                && self
                    .symbol_redeclarations(symbol_id)
                    .iter()
                    .any(|decl| decl.flags.is_runtime_declaration()))
    }

    /// Iterate redeclared symbols with their declarations, in unspecified order.
    /// See [`Scoping::symbol_redeclarations`].
    pub fn redeclared_symbols(&self) -> impl Iterator<Item = (SymbolId, &[Redeclaration])> + '_ {
        self.cell
            .borrow_dependent()
            .symbol_redeclarations
            .iter()
            .map(|(&symbol_id, redeclarations)| (symbol_id, redeclarations.as_slice()))
    }

    /// Get the enclosing var binding declared by a `var` that redeclares this catch parameter.
    ///
    /// In `catch (e) { var e = 1 }`, the `var` declares a binding in the enclosing var scope,
    /// but its initializer assigns to the catch parameter, so the declarator's identifier
    /// carries the catch symbol. See <https://tc39.es/ecma262/#sec-variablestatements-in-catch-blocks>.
    ///
    /// The link is derived rather than stored: the catch parameter has a `var` redeclaration,
    /// and the enclosing binding has the same name in the nearest var scope. Both symbols
    /// print through one identifier, so they must be renamed together.
    #[inline]
    pub fn catch_var_binding(&self, symbol_id: SymbolId) -> Option<SymbolId> {
        if !self.symbol_flags(symbol_id).is_catch_variable() {
            return None;
        }
        self.catch_var_binding_of(symbol_id, self.symbol_redeclarations(symbol_id))
    }

    /// Iterate `(catch parameter, enclosing var binding)` pairs in unspecified order.
    /// See [`Scoping::catch_var_binding`].
    pub fn catch_var_bindings(&self) -> impl Iterator<Item = (SymbolId, SymbolId)> + '_ {
        self.cell.borrow_dependent().symbol_redeclarations.iter().filter_map(
            |(&symbol_id, declarations)| {
                if !self.symbol_flags(symbol_id).is_catch_variable() {
                    return None;
                }
                Some((symbol_id, self.catch_var_binding_of(symbol_id, declarations)?))
            },
        )
    }

    /// [`Scoping::catch_var_binding`], with the symbol's redeclarations already looked up.
    fn catch_var_binding_of(
        &self,
        symbol_id: SymbolId,
        declarations: &[Redeclaration],
    ) -> Option<SymbolId> {
        // Only a `var` can redeclare a catch parameter: a lexical or function declaration with the
        // same name in the catch block is a syntax error. The parameter's own declaration is
        // function-scoped too, so exclude it by its catch flag.
        if !declarations.iter().any(|declaration| {
            declaration.flags.contains(SymbolFlags::FunctionScopedVariable)
                && !declaration.flags.is_catch_variable()
        }) {
            return None;
        }
        let var_scope_id = self
            .scope_ancestors(self.symbol_scope_id(symbol_id))
            .find(|&scope_id| self.scope_flags(scope_id).is_var())?;
        self.get_binding(var_scope_id, self.symbol_ident(symbol_id))
    }

    #[inline]
    /// Union additional flags into an existing symbol.
    pub fn union_symbol_flag(&mut self, symbol_id: SymbolId, includes: SymbolFlags) {
        *self.symbol_table.symbol_flags_mut(symbol_id) |= includes;
    }

    #[inline]
    /// Set the scope that owns `symbol_id`.
    pub fn set_symbol_scope_id(&mut self, symbol_id: SymbolId, scope_id: ScopeId) {
        *self.symbol_table.symbol_scope_ids_mut(symbol_id) = scope_id;
    }

    #[inline]
    /// Get the scope that owns `symbol_id`.
    pub fn symbol_scope_id(&self, symbol_id: SymbolId) -> ScopeId {
        *self.symbol_table.symbol_scope_ids(symbol_id)
    }

    /// Get the ID of the AST node declaring a symbol.
    ///
    /// This node will be a [`VariableDeclaration`], [`Function`], or some other AST node
    /// that _has_ a [`BindingIdentifier`] or a [`BindingPattern`]. It will not point to the
    /// binding pattern or identifier node itself.
    ///
    /// [`VariableDeclaration`]: oxc_ast::ast::VariableDeclaration
    /// [`Function`]: oxc_ast::ast::Function
    /// [`BindingIdentifier`]: oxc_ast::ast::BindingIdentifier
    /// [`BindingPattern`]: oxc_ast::ast::BindingPattern
    #[inline]
    pub fn symbol_declaration(&self, symbol_id: SymbolId) -> NodeId {
        *self.symbol_table.symbol_declarations(symbol_id)
    }

    /// Get all declaration node IDs for a symbol.
    ///
    /// Most symbols have a single declaration, but TypeScript allows merged type/value
    /// declarations (e.g. `interface Foo {}` + `const Foo = ...`).
    /// This iterator yields all declaration nodes in those cases.
    #[inline]
    pub fn symbol_declarations(&self, symbol_id: SymbolId) -> impl Iterator<Item = NodeId> + '_ {
        let redeclarations = self.symbol_redeclarations(symbol_id);
        std::iter::once(self.symbol_declaration(symbol_id))
            .filter(move |_| redeclarations.is_empty())
            .chain(redeclarations.iter().map(|redeclaration| redeclaration.declaration))
    }

    /// Create a new symbol and append symbol metadata to the symbol table.
    pub fn create_symbol(
        &mut self,
        span: Span,
        name: Ident<'_>,
        flags: SymbolFlags,
        scope_id: ScopeId,
        node_id: NodeId,
    ) -> SymbolId {
        self.cell.with_dependent_mut(|allocator, cell| {
            cell.symbol_names.push(name.clone_in(allocator));
            cell.resolved_references.push(ArenaVec::new_in(&allocator));
        });
        self.symbol_table.push(span, flags, scope_id, node_id)
    }

    pub(crate) fn try_create_binding(
        &mut self,
        span: Span,
        name: Ident<'_>,
        flags: SymbolFlags,
        scope_id: ScopeId,
        node_id: NodeId,
    ) -> Result<SymbolId, SymbolId> {
        self.cell.with_dependent_mut(|allocator, cell| {
            match cell.bindings[scope_id].entry_ref(&&name) {
                EntryRef::Occupied(entry) => Err(*entry.get()),
                EntryRef::Vacant(entry) => {
                    let name = name.clone_in(allocator);
                    let symbol_id = self.symbol_table.push(span, flags, scope_id, node_id);
                    cell.symbol_names.push(name);
                    cell.resolved_references.push(ArenaVec::new_in(&allocator));
                    entry.insert_with_key(name, symbol_id);
                    Ok(symbol_id)
                }
            }
        })
    }

    /// Create a new symbol, append symbol metadata to the symbol table, and bind it to a scope.
    pub(crate) fn create_symbol_with_binding(
        &mut self,
        span: Span,
        name: Ident<'_>,
        flags: SymbolFlags,
        symbol_scope_id: ScopeId,
        binding_scope_id: ScopeId,
        node_id: NodeId,
    ) -> SymbolId {
        let symbol_id = self.symbol_table.push(span, flags, symbol_scope_id, node_id);
        self.cell.with_dependent_mut(|allocator, cell| {
            let name = name.clone_in(allocator);
            cell.symbol_names.push(name);
            cell.resolved_references.push(ArenaVec::new_in(&allocator));
            cell.bindings[binding_scope_id].insert(name, symbol_id);
        });
        symbol_id
    }

    /// Record a redeclaration for an existing symbol.
    pub fn add_symbol_redeclaration(
        &mut self,
        symbol_id: SymbolId,
        flags: SymbolFlags,
        declaration: NodeId,
        span: Span,
    ) {
        let is_first_redeclared =
            !self.cell.borrow_dependent().symbol_redeclarations.contains_key(&symbol_id);
        // Borrow checker doesn't allow us to call `self.symbol_span` in `with_dependent_mut`,
        // so we need construct `Redeclaration` here.
        let first_declaration = is_first_redeclared.then(|| Redeclaration {
            span: self.symbol_span(symbol_id),
            declaration: self.symbol_declaration(symbol_id),
            flags: self.symbol_flags(symbol_id),
        });

        self.cell.with_dependent_mut(|allocator, cell| {
            let redeclaration = Redeclaration { span, declaration, flags };
            match cell.symbol_redeclarations.entry(symbol_id) {
                Entry::Occupied(occupied) => {
                    occupied.into_mut().push(redeclaration);
                }
                Entry::Vacant(vacant) => {
                    let first_declaration = first_declaration.unwrap_or_else(|| {
                        unreachable!(
                            "The above step has already been checked, and it was first declared."
                        )
                    });
                    let v = ArenaVec::from_array_in([first_declaration, redeclaration], &allocator);
                    vacant.insert(v);
                }
            }
        });
    }

    /// Make an earlier declaration the primary declaration of an existing symbol.
    pub fn prepend_symbol_declaration(&mut self, symbol_id: SymbolId, first: SymbolId) {
        let declaration = |id| Redeclaration {
            span: self.symbol_span(id),
            declaration: self.symbol_declaration(id),
            flags: self.symbol_flags(id),
        };
        let earlier = declaration(first);
        let current = declaration(symbol_id);
        self.set_symbol_span(symbol_id, earlier.span);
        *self.symbol_table.symbol_declarations_mut(symbol_id) = earlier.declaration;
        self.union_symbol_flag(symbol_id, earlier.flags);
        if self.no_side_effects.remove(&first) {
            self.no_side_effects.insert(symbol_id);
        }
        self.cell.with_dependent_mut(|allocator, cell| {
            match cell.symbol_redeclarations.entry(symbol_id) {
                Entry::Occupied(mut entry) => entry.get_mut().insert(0, earlier),
                Entry::Vacant(entry) => {
                    entry.insert(ArenaVec::from_array_in([earlier, current], &allocator));
                }
            }
        });
    }

    /// Remove all redeclaration metadata for a symbol.
    pub fn clear_symbol_redeclarations(&mut self, symbol_id: SymbolId) {
        self.cell.with_dependent_mut(|_allocator, cell| {
            cell.symbol_redeclarations.remove(&symbol_id);
        });
    }

    /// Remove one declaration from a merged symbol and promote the first surviving declaration.
    pub fn remove_symbol_declaration(&mut self, symbol_id: SymbolId, span: Span) {
        let replacement = self.cell.with_dependent_mut(|_allocator, cell| {
            let redeclarations = cell.symbol_redeclarations.get_mut(&symbol_id)?;
            redeclarations.retain(|redeclaration| redeclaration.span != span);

            let first = redeclarations.first()?.clone();
            let flags = redeclarations
                .iter()
                .fold(SymbolFlags::None, |flags, redeclaration| flags | redeclaration.flags);
            let has_redeclarations = redeclarations.len() > 1;
            if !has_redeclarations {
                cell.symbol_redeclarations.remove(&symbol_id);
            }

            Some((first, flags))
        });

        if let Some((replacement, flags)) = replacement {
            *self.symbol_table.symbol_spans_mut(symbol_id) = replacement.span;
            *self.symbol_table.symbol_declarations_mut(symbol_id) = replacement.declaration;
            *self.symbol_table.symbol_flags_mut(symbol_id) = flags;
        }
    }

    #[inline]
    /// Create and store a reference entry.
    pub fn create_reference(&mut self, reference: Reference) -> ReferenceId {
        self.references.push(reference)
    }

    /// Get a resolved or unresolved reference.
    ///
    /// [`ReferenceId`]s can be found in [oxc_ast::ast::IdentifierReference] and similar nodes.
    #[inline]
    pub fn get_reference(&self, reference_id: ReferenceId) -> &Reference {
        &self.references[reference_id]
    }

    #[inline]
    /// Get mutable access to a reference.
    pub fn get_reference_mut(&mut self, reference_id: ReferenceId) -> &mut Reference {
        &mut self.references[reference_id]
    }

    /// Get the name of the symbol a reference is resolved to. Returns `None` if the reference is
    /// not resolved.
    #[inline]
    pub fn get_reference_name(&self, reference_id: ReferenceId) -> Option<&str> {
        self.symbol_name(self.references[reference_id].symbol_id()?).into()
    }

    /// Returns `true` if the corresponding [`Reference`] is resolved to a symbol.
    ///
    /// When `false`, this could either be a reference to a global value or an identifier that does
    /// not exist.
    #[inline]
    pub fn has_binding(&self, reference_id: ReferenceId) -> bool {
        self.references[reference_id].symbol_id().is_some()
    }

    /// Find [`Reference`] ids resolved to a symbol.
    ///
    /// If you want direct access to a symbol's [`Reference`]s, use [`Scoping::get_resolved_references`].
    #[inline]
    pub fn get_resolved_reference_ids(&self, symbol_id: SymbolId) -> &[ReferenceId] {
        &self.cell.borrow_dependent().resolved_references[symbol_id.index()]
    }

    /// Find [`Reference`]s resolved to a symbol.
    pub fn get_resolved_references(
        &self,
        symbol_id: SymbolId,
    ) -> impl DoubleEndedIterator<Item = &Reference> + '_ {
        self.get_resolved_reference_ids(symbol_id)
            .iter()
            .map(|&reference_id| &self.references[reference_id])
    }

    /// Get whether a symbol is mutated (i.e. assigned to).
    ///
    /// If symbol is `const`, always returns `false`.
    /// Otherwise, returns `true` if the symbol is assigned to somewhere in AST.
    pub fn symbol_is_mutated(&self, symbol_id: SymbolId) -> bool {
        if self.symbol_table.symbol_flags(symbol_id).contains(SymbolFlags::ConstVariable) {
            false
        } else {
            self.get_resolved_references(symbol_id).any(Reference::is_write)
        }
    }

    /// Get whether a symbol is unused (i.e. not read or written after declaration).
    pub fn symbol_is_unused(&self, symbol_id: SymbolId) -> bool {
        self.get_resolved_reference_ids(symbol_id).is_empty()
    }

    /// Add a reference to a symbol.
    pub fn add_resolved_reference(&mut self, symbol_id: SymbolId, reference_id: ReferenceId) {
        self.cell.with_dependent_mut(|_allocator, cell| {
            cell.resolved_references[symbol_id.index()].push(reference_id);
        });
    }

    /// Move matching references to `to`, scanning the source list once for removals.
    /// If `from` is `None`, select unresolved references with the target's name.
    pub fn rebind_references(
        &mut self,
        from: Option<SymbolId>,
        to: SymbolId,
        mut matches: impl FnMut(&Self, ReferenceId) -> bool,
    ) {
        if from == Some(to) {
            return;
        }
        let ids = if let Some(id) = from {
            self.get_resolved_reference_ids(id)
        } else {
            let Some(ids) = self.root_unresolved_references().get(self.symbol_name(to)) else {
                return;
            };
            ids.as_slice()
        };
        let moved = ids.iter().copied().filter(|&id| matches(self, id)).collect::<SmallVec<_, 4>>();
        if moved.is_empty() {
            return;
        }
        for &id in &moved {
            self.references[id].set_symbol_id(to);
        }
        self.cell.with_dependent_mut(|_, cell| {
            let keep = |id: &ReferenceId| self.references[*id].symbol_id() == from;
            if let Some(id) = from {
                cell.resolved_references[id.index()].retain(keep);
            } else {
                let name = cell.symbol_names[to.index()].as_str();
                if let Some(ids) = cell.root_unresolved_references.get_mut(name) {
                    ids.retain(keep);
                    if ids.is_empty() {
                        cell.root_unresolved_references.remove(name);
                    }
                }
            }
            cell.resolved_references[to.index()].extend_from_slice(&moved);
        });
    }

    /// Delete a reference.
    pub fn delete_reference(&mut self, reference_id: ReferenceId) {
        let Some(symbol_id) = self.get_reference(reference_id).symbol_id() else { return };
        self.delete_resolved_reference(symbol_id, reference_id);
    }

    /// Delete a reference to a symbol.
    ///
    /// # Panics
    /// Panics if provided `reference_id` is not a resolved reference for `symbol_id`.
    pub fn delete_resolved_reference(&mut self, symbol_id: SymbolId, reference_id: ReferenceId) {
        self.cell.with_dependent_mut(|_allocator, cell| {
            let reference_ids = &mut cell.resolved_references[symbol_id.index()];
            let index = reference_ids.iter().position(|&id| id == reference_id).unwrap();
            reference_ids.swap_remove(index);
        });
    }

    /// Remove every `ReferenceId` whose bit is set in `excluded` from each
    /// symbol's resolved-references list. O(total_references) in the worst
    /// case; short-circuits when `excluded` has no bits set.
    ///
    /// `excluded` should be sized to at least [`Self::references_len`] at the
    /// time it was constructed. References created after the bitset was
    /// constructed have indices beyond `excluded.capacity()` and are treated
    /// as live (never excluded) — `BitSet::contains` is `false` past capacity.
    pub fn retain_resolved_references_excluding(&mut self, excluded: &BitSet<'_>) {
        if excluded.is_empty() {
            return;
        }
        self.cell.with_dependent_mut(|_allocator, cell| {
            for reference_ids in &mut cell.resolved_references {
                reference_ids.retain(|id| !excluded.contains(id.index()));
            }
        });
    }

    /// Remove every reference in `excluded` from the root unresolved references,
    /// and drop names that are left with no references.
    pub fn retain_root_unresolved_references_excluding(&mut self, excluded: &BitSet<'_>) {
        if excluded.is_empty() {
            return;
        }
        self.cell.with_dependent_mut(|_allocator, cell| {
            cell.root_unresolved_references.retain(|_, reference_ids| {
                reference_ids.retain(|id| !excluded.contains(id.index()));
                !reference_ids.is_empty()
            });
        });
    }

    /// Reserve additional capacity for symbols, references, and scopes.
    pub fn reserve(
        &mut self,
        additional_symbols: usize,
        additional_references: usize,
        additional_scopes: usize,
    ) {
        self.symbol_table.reserve(additional_symbols);
        self.cell.with_dependent_mut(|_allocator, cell| {
            cell.symbol_names.reserve_exact(additional_symbols);
            cell.resolved_references.reserve_exact(additional_symbols);
        });
        self.references.reserve(additional_references);

        self.scope_table.reserve(additional_scopes);
        self.cell.with_dependent_mut(|_allocator, cell| {
            cell.bindings.reserve(additional_scopes);
        });
    }

    /// Symbols marked with `@__NO_SIDE_EFFECTS__`.
    pub fn no_side_effects(&self) -> &FxHashSet<SymbolId> {
        &self.no_side_effects
    }

    /// Whether [`SemanticBuilder`](crate::SemanticBuilder) saw a decorator or an `accessor` class
    /// property in the program, including TypeScript-only ones such as decorators on `declare`
    /// fields. Transforms use this to skip decorator lowering for programs without that syntax.
    ///
    /// It describes the program `SemanticBuilder` analyzed. Transforms don't update it, so it can
    /// stay `true` after a transform lowers or removes every decorator. It is always `false` for a
    /// `Scoping` not built by `SemanticBuilder`.
    pub fn has_decorators_or_auto_accessors(&self) -> bool {
        self.has_decorators_or_auto_accessors
    }

    /// Get the computed constant value for an enum member symbol.
    pub fn get_enum_member_value(&self, symbol_id: SymbolId) -> Option<&ConstantValue> {
        self.enum_data.get_member_value(symbol_id)
    }

    /// Set a computed constant value for an enum member symbol.
    pub(crate) fn set_enum_member_value(&mut self, symbol_id: SymbolId, value: ConstantValue) {
        self.enum_data.set_member_value(symbol_id, value);
    }

    /// Whether an enum member has a string initializer, including non-UTF-8 names and values.
    pub fn is_string_enum_member(&self, scope_id: ScopeId, name: JSStr<'_>) -> bool {
        name.as_str()
            .and_then(|name| self.get_binding(scope_id, name.into()))
            .and_then(|symbol_id| self.get_enum_member_value(symbol_id))
            .is_some_and(|value| matches!(value, ConstantValue::String(_)))
            || self.enum_data.is_string_member(scope_id, name)
    }

    pub(crate) fn add_string_enum_member(&mut self, scope_id: ScopeId, name: JSStr<'_>) {
        self.enum_data.add_string_member(scope_id, name);
    }

    /// Get the body scopes for an enum declaration symbol.
    /// Returns multiple scopes for merged enum declarations.
    ///
    /// Unlike the enum bits in `SymbolFlags`, this stays valid after the transformer
    /// lowers the enum to a `var`/`let` binding, so it identifies enums at any point
    /// during a transform.
    pub fn get_enum_body_scopes(&self, symbol_id: SymbolId) -> Option<&[ScopeId]> {
        self.enum_data.get_body_scopes(symbol_id)
    }

    /// Add a body scope for an enum declaration symbol.
    /// Appends to the list (supports merged enum declarations).
    pub(crate) fn add_enum_body_scope(&mut self, symbol_id: SymbolId, scope_id: ScopeId) {
        self.enum_data.add_body_scope(symbol_id, scope_id);
    }

    /// Whether the symbol is a `const enum` declaration.
    ///
    /// Returns `false` for regular enums and non-enum symbols alike — gate on
    /// [`Self::get_enum_body_scopes`] to identify enums.
    pub fn is_const_enum(&self, symbol_id: SymbolId) -> bool {
        self.enum_data.is_const_enum(symbol_id)
    }

    /// Mark a symbol as a `const enum` declaration.
    pub(crate) fn add_const_enum(&mut self, symbol_id: SymbolId) {
        self.enum_data.add_const_enum(symbol_id);
    }
}

/// Scope Tree Methods
impl Scoping {
    const ROOT_SCOPE_ID: ScopeId = ScopeId::new(0);

    /// Returns the number of scopes found in the program. Includes the root
    /// program scope.
    #[inline]
    pub fn scopes_len(&self) -> usize {
        self.scope_table.len()
    }

    /// Returns `true` if there are no scopes in the program.
    ///
    /// This will always return `false` when semantic analysis has completed
    /// since there is a root scope.
    #[inline]
    pub fn scopes_is_empty(&self) -> bool {
        self.scope_table.is_empty()
    }

    /// Iterate over the scopes that contain a scope.
    ///
    /// The first element of this iterator will be the scope itself. This
    /// guarantees the iterator will have at least 1 element.
    pub fn scope_ancestors(&self, scope_id: ScopeId) -> impl Iterator<Item = ScopeId> + '_ {
        std::iter::successors(Some(scope_id), |&scope_id| *self.scope_table.parent_ids(scope_id))
    }

    /// Returns `true` if `scope_id` is a descendant of `ancestor_scope_id`.
    ///
    /// A scope is not considered a descendant of itself.
    pub fn scope_is_descendant_of(&self, scope_id: ScopeId, ancestor_scope_id: ScopeId) -> bool {
        self.scope_ancestors(scope_id).skip(1).any(|scope_id| scope_id == ancestor_scope_id)
    }

    /// Iterate all scope IDs from the root scope through all descendants.
    pub fn scope_descendants_from_root(&self) -> impl ExactSizeIterator<Item = ScopeId> + '_ {
        self.scope_table.iter_ids()
    }

    /// Get the root [`Program`] scope id.
    ///
    /// [`Program`]: oxc_ast::ast::Program
    #[expect(clippy::unused_self)]
    #[inline]
    pub const fn root_scope_id(&self) -> ScopeId {
        Self::ROOT_SCOPE_ID
    }

    /// Get the flags for the root scope.
    ///
    /// This is a shorthand for `scope.get_flags(scope.root_scope_id())`.
    #[inline]
    pub fn root_scope_flags(&self) -> ScopeFlags {
        *self.scope_table.flags(self.root_scope_id())
    }

    #[inline]
    /// Unresolved references recorded in the root scope.
    pub fn root_unresolved_references(&self) -> &UnresolvedReferences<'_> {
        &self.cell.borrow_dependent().root_unresolved_references
    }

    /// Iterate unresolved reference IDs grouped by unresolved identifier name.
    pub fn root_unresolved_references_ids(
        &self,
    ) -> impl Iterator<Item = impl Iterator<Item = ReferenceId> + '_> + '_ {
        self.cell.borrow_dependent().root_unresolved_references.values().map(|v| v.iter().copied())
    }

    /// Delete an unresolved reference.
    ///
    /// If the `ReferenceId` provided is only reference remaining for this unresolved reference
    /// (i.e. this `x` was last `x` in the AST), deletes the key from `root_unresolved_references`.
    ///
    /// # Panics
    /// Panics if there is no unresolved reference for provided `name` and `reference_id`.
    #[inline]
    pub fn delete_root_unresolved_reference(&mut self, name: Ident<'_>, reference_id: ReferenceId) {
        self.cell.with_dependent_mut(|_allocator, cell| {
            let reference_ids = cell.root_unresolved_references.get_mut(name.as_str()).unwrap();
            if reference_ids.len() == 1 {
                assert_eq!(reference_ids[0], reference_id);
                cell.root_unresolved_references.remove(name.as_str());
            } else {
                let index = reference_ids.iter().position(|&id| id == reference_id).unwrap();
                reference_ids.swap_remove(index);
            }
        });
    }

    #[inline]
    /// Get scope flags for `scope_id`.
    pub fn scope_flags(&self, scope_id: ScopeId) -> ScopeFlags {
        *self.scope_table.flags(scope_id)
    }

    #[inline]
    /// Get mutable scope flags for `scope_id`.
    pub fn scope_flags_mut(&mut self, scope_id: ScopeId) -> &mut ScopeFlags {
        self.scope_table.flags_mut(scope_id)
    }

    /// Get [`ScopeFlags`] for a new child scope under `parent_scope_id`.
    pub fn get_new_scope_flags(&self, flags: ScopeFlags, parent_scope_id: ScopeId) -> ScopeFlags {
        // https://tc39.es/ecma262/#sec-strict-mode-code
        flags | self.scope_flags(parent_scope_id) & ScopeFlags::StrictMode
    }

    #[inline]
    /// Get the parent scope ID, if any.
    pub fn scope_parent_id(&self, scope_id: ScopeId) -> Option<ScopeId> {
        *self.scope_table.parent_ids(scope_id)
    }

    /// Set the parent scope ID.
    pub fn set_scope_parent_id(&mut self, scope_id: ScopeId, parent_id: Option<ScopeId>) {
        *self.scope_table.parent_ids_mut(scope_id) = parent_id;
    }

    /// Change the parent scope of a scope.
    ///
    /// This will also remove the scope from the child list of the old parent and add it to the new parent.
    pub fn change_scope_parent_id(&mut self, scope_id: ScopeId, new_parent_id: Option<ScopeId>) {
        *self.scope_table.parent_ids_mut(scope_id) = new_parent_id;
    }

    /// Get a variable binding by name that was declared in the top-level scope
    #[inline]
    pub fn get_root_binding(&self, name: Ident<'_>) -> Option<SymbolId> {
        self.get_binding(self.root_scope_id(), name)
    }

    /// Add an unresolved reference to the root scope map.
    pub fn add_root_unresolved_reference(&mut self, name: Ident<'_>, reference_id: ReferenceId) {
        self.cell.with_dependent_mut(|allocator, cell| {
            let references = match cell.root_unresolved_references.entry_ref(&&name) {
                EntryRef::Occupied(entry) => entry.into_mut(),
                EntryRef::Vacant(entry) => {
                    entry.insert_with_key(name.clone_in(allocator), ArenaVec::new_in(&allocator))
                }
            };
            references.push(reference_id);
        });
    }

    /// Check if a symbol is declared in a certain scope.
    pub fn scope_has_binding(&self, scope_id: ScopeId, name: Ident<'_>) -> bool {
        self.cell.borrow_dependent().bindings[scope_id].contains_key(&name)
    }

    /// Get the symbol bound to an identifier name in a scope.
    ///
    /// Returns [`None`] if that name is not bound in the scope. This could be
    /// because the symbol is not declared within this tree, but it could also
    /// be because its declaration is in a parent scope. If you want to find a
    /// binding that might be declared in a parent scope, use [`find_binding`].
    ///
    /// [`find_binding`]: Scoping::find_binding
    #[inline]
    pub fn get_binding(&self, scope_id: ScopeId, name: Ident<'_>) -> Option<SymbolId> {
        self.cell.borrow_dependent().bindings[scope_id].get(&name).copied()
    }

    /// Find a binding by name in a scope or its ancestors.
    ///
    /// Bindings are resolved by walking up the scope tree until a binding is
    /// found. If no binding is found, [`None`] is returned.
    ///
    /// This lookup does not model the implicit `arguments` object. It walks past
    /// function boundaries, so `arguments` can resolve to a binding in an outer
    /// scope. A transform that needs a function's own `arguments` must create an
    /// unbound reference instead of looking the name up.
    pub fn find_binding(&self, mut scope_id: ScopeId, name: Ident<'_>) -> Option<SymbolId> {
        let cell = self.cell.borrow_dependent();
        loop {
            if let Some(symbol_id) = cell.bindings[scope_id].get(&name) {
                return Some(*symbol_id);
            }
            let parent_scope_id = (*self.scope_table.parent_ids(scope_id))?;
            scope_id = parent_scope_id;
        }
    }

    /// Get all bound identifiers in a scope.
    #[inline]
    pub fn get_bindings(&self, scope_id: ScopeId) -> &Bindings<'_> {
        &self.cell.borrow_dependent().bindings[scope_id]
    }

    /// Get the ID of the [`AstNode`] that created a scope.
    ///
    /// [`AstNode`]: crate::AstNode
    #[inline]
    pub fn get_node_id(&self, scope_id: ScopeId) -> NodeId {
        *self.scope_table.node_ids(scope_id)
    }

    /// Iterate over all bindings declared in the entire program.
    ///
    /// If you only want bindings in a specific scope, use [`iter_bindings_in`].
    ///
    /// [`iter_bindings_in`]: Scoping::iter_bindings_in
    pub fn iter_bindings(&self) -> impl ExactSizeIterator<Item = (ScopeId, &Bindings<'_>)> + '_ {
        self.cell.borrow_dependent().bindings.iter_enumerated()
    }

    /// Iterate over bindings declared inside a scope.
    #[inline]
    pub fn iter_bindings_in(
        &self,
        scope_id: ScopeId,
    ) -> impl ExactSizeIterator<Item = SymbolId> + '_ {
        self.cell.borrow_dependent().bindings[scope_id].values().copied()
    }

    /// Create a scope.
    #[inline]
    pub fn add_scope(
        &mut self,
        parent_id: Option<ScopeId>,
        node_id: NodeId,
        flags: ScopeFlags,
    ) -> ScopeId {
        let scope_id = self.scope_table.push(parent_id, node_id, flags);
        self.cell.with_dependent_mut(|allocator, cell| {
            cell.bindings.push(Bindings::new_in(allocator));
        });
        scope_id
    }

    /// Add a binding to a scope.
    pub fn add_binding(&mut self, scope_id: ScopeId, name: Ident<'_>, symbol_id: SymbolId) {
        self.cell.with_dependent_mut(|allocator, cell| {
            let name = name.clone_in(allocator);
            cell.bindings[scope_id].insert(name, symbol_id);
        });
    }

    /// Remove an existing binding from a scope.
    pub fn remove_binding(&mut self, scope_id: ScopeId, name: Ident<'_>) {
        self.cell.with_dependent_mut(|_allocator, cell| {
            cell.bindings[scope_id].remove(name.as_str());
        });
    }

    /// Remove the binding of `symbol_id` from its scope, if that scope still binds its name
    /// to `symbol_id`.
    pub fn remove_symbol_binding(&mut self, symbol_id: SymbolId) {
        let scope_id = self.symbol_scope_id(symbol_id);
        self.cell.with_dependent_mut(|_allocator, cell| {
            let name = cell.symbol_names[symbol_id.index()];
            let bindings = &mut cell.bindings[scope_id];
            if bindings.get(name.as_str()) == Some(&symbol_id) {
                bindings.remove(name.as_str());
            }
        });
    }

    /// Move a binding from one scope to another.
    pub fn move_binding(&mut self, from: ScopeId, to: ScopeId, name: Ident<'_>) {
        self.cell.with_dependent_mut(|_allocator, cell| {
            let from_map = &mut cell.bindings[from];
            if let Some((name, symbol_id)) = from_map.remove_entry(name.as_str()) {
                cell.bindings[to].insert(name, symbol_id);
            }
        });
    }

    /// Move a binding from one scope to another by its [`SymbolId`].
    ///
    /// Looks up the symbol's name internally, moves the entry from `from`'s binding map to `to`'s
    /// (a no-op if no binding for the symbol exists in `from`), and always updates the symbol's
    /// recorded scope id to `to`.
    ///
    /// Prefer this over the [`move_binding`] + [`set_symbol_scope_id`] pair when a `SymbolId` is
    /// available, and use it when the name isn't otherwise accessible with the arena lifetime
    /// (e.g. when iterating `from`'s binding map).
    ///
    /// [`move_binding`]: Scoping::move_binding
    /// [`set_symbol_scope_id`]: Scoping::set_symbol_scope_id
    pub fn move_binding_by_symbol_id(&mut self, from: ScopeId, to: ScopeId, symbol_id: SymbolId) {
        debug_assert_ne!(from, to);
        self.cell.with_dependent_mut(|_allocator, cell| {
            let name = cell.symbol_names[symbol_id.index()];
            if let Some((name, sid)) = cell.bindings[from].remove_entry(&name) {
                cell.bindings[to].insert(name, sid);
            }
        });
        self.set_symbol_scope_id(symbol_id, to);
    }

    /// Rename a binding to a new name.
    ///
    /// The following must be true for successful operation:
    /// * Binding exists in specified scope for `old_name`.
    /// * Existing binding is for specified `symbol_id`.
    /// * No binding already exists for `new_name`.
    ///
    /// Panics in debug mode if any of the above are not true.
    pub fn rename_binding(
        &mut self,
        scope_id: ScopeId,
        symbol_id: SymbolId,
        old_name: Ident<'_>,
        new_name: Ident<'_>,
    ) {
        self.cell.with_dependent_mut(|allocator, cell| {
            let bindings = &mut cell.bindings[scope_id];
            let old_symbol_id = bindings.remove(old_name.as_str());
            debug_assert_eq!(old_symbol_id, Some(symbol_id));
            let new_name = new_name.clone_in(allocator);
            let existing_symbol_id = bindings.insert(new_name, symbol_id);
            debug_assert!(existing_symbol_id.is_none());
        });
    }

    /// Rename symbol.
    ///
    /// The following must be true for successful operation:
    /// * Binding exists in specified scope for `symbol_id`.
    /// * No binding already exists in scope for `new_name`.
    ///
    /// Panics in debug mode if either of the above are not satisfied.
    pub fn rename_symbol(&mut self, symbol_id: SymbolId, scope_id: ScopeId, new_name: Ident<'_>) {
        self.cell.with_dependent_mut(|allocator, cell| {
            // Rename symbol
            let new_name = new_name.clone_in(allocator);
            let old_name = mem::replace(&mut cell.symbol_names[symbol_id.index()], new_name);

            // Rename binding, same as `Self::rename_binding`, we cannot call it directly
            // because the `old_name` borrowed `cell`.
            let bindings = &mut cell.bindings[scope_id];
            let old_symbol_id = bindings.remove(old_name.as_str());
            debug_assert_eq!(old_symbol_id, Some(symbol_id));
            let existing_symbol_id = bindings.insert(new_name, symbol_id);
            debug_assert!(existing_symbol_id.is_none());
        });
    }

    /// Remove bindings that exist only in TypeScript syntax.
    pub fn delete_typescript_bindings(&mut self) {
        #[expect(
            clippy::inline_always,
            reason = "Hot predicate called for every semantic reference"
        )]
        #[inline(always)]
        fn is_typescript_reference(reference: &Reference) -> bool {
            let flags = reference.flags();
            (flags.is_type() && !flags.is_value()) || flags.is_value_as_type()
        }

        let references = &self.references;

        let erased = self.cell.with_dependent_mut(|_allocator, cell| {
            for reference_ids in &mut cell.resolved_references {
                reference_ids
                    .retain(|reference_id| !is_typescript_reference(&references[*reference_id]));
            }

            cell.root_unresolved_references.retain(|_name, reference_ids| {
                reference_ids
                    .retain(|reference_id| !is_typescript_reference(&references[*reference_id]));
                !reference_ids.is_empty()
            });

            // The merged flags cannot tell us which declarations survive. Only visit
            // the sparse redeclaration table, keeping ordinary JS redeclarations intact.
            cell.symbol_redeclarations.retain(|&id, declarations| {
                let mut removed = SymbolFlags::None;
                let mut kept = SymbolFlags::None;
                declarations.retain(|decl| {
                    // Subsequent enum and namespace declarations lower to assignments.
                    if decl.flags.is_runtime_declaration()
                        && (kept.is_empty()
                            || !decl.flags.intersects(SymbolFlags::Enum | SymbolFlags::ValueModule))
                    {
                        kept |= decl.flags;
                        true
                    } else {
                        removed |= decl.flags;
                        false
                    }
                });
                if !removed.is_empty()
                    && let Some(first) = declarations.first()
                {
                    *self.symbol_table.symbol_spans_mut(id) = first.span;
                    *self.symbol_table.symbol_declarations_mut(id) = first.declaration;
                    // Preserve changes made by lowering, e.g. enum to var, async to plain function.
                    *self.symbol_table.symbol_flags_mut(id) -= removed - kept;
                }
                declarations.len() > 1
            });

            let mut erased = SmallVec::<SymbolId, 4>::new();
            for bindings in &mut cell.bindings {
                bindings.retain(|_name, &mut id| {
                    let flags = *self.symbol_table.symbol_flags(id);
                    if flags.is_runtime_declaration() {
                        return true;
                    }
                    // Ambient declarations can shadow runtime values. Reads of other
                    // erased bindings, such as enum members, disappear during lowering.
                    let ids = &mut cell.resolved_references[id.index()];
                    if !ids.is_empty() && flags.is_ambient() {
                        erased.push(id);
                    } else {
                        ids.clear();
                    }
                    false
                });
            }
            erased
        });
        for id in erased {
            self.rebind_erased_symbol(id);
        }
    }

    /// Runtime uses of an erased declaration such as `declare const x` now
    /// refer to an outer binding or a global. All erased bindings must be gone
    /// before looking up the name.
    fn rebind_erased_symbol(&mut self, id: SymbolId) {
        let outer = self
            .scope_parent_id(self.symbol_scope_id(id))
            .and_then(|parent| self.find_binding(parent, self.symbol_ident(id)));
        self.cell.with_dependent_mut(|allocator, cell| {
            let mut ids = mem::replace(
                &mut cell.resolved_references[id.index()],
                ArenaVec::new_in(&allocator),
            );
            if let Some(outer) = outer {
                for &reference_id in &ids {
                    self.references[reference_id].set_symbol_id(outer);
                }
                cell.resolved_references[outer.index()].append(&mut ids);
            } else {
                for &reference_id in &ids {
                    self.references[reference_id].clear_symbol_id();
                }
                let name = cell.symbol_names[id.index()];
                match cell.root_unresolved_references.entry_ref(&&name) {
                    EntryRef::Occupied(entry) => entry.into_mut().append(&mut ids),
                    EntryRef::Vacant(entry) => {
                        entry.insert_with_key(name, ids);
                    }
                }
            }
        });
    }
}

// Label Table Methods
impl Scoping {
    /// Returns the number of labels in this table.
    #[inline]
    pub fn labels_len(&self) -> usize {
        self.cell.borrow_dependent().label_names.len()
    }

    /// Iterate over all label IDs in creation order.
    pub fn label_ids(&self) -> impl ExactSizeIterator<Item = LabelId> + '_ {
        (0..self.labels_len()).map(LabelId::from_usize)
    }

    /// Get the name of a label.
    #[inline]
    pub fn label_name(&self, label_id: LabelId) -> &str {
        self.cell.borrow_dependent().label_names[label_id.index()].as_str()
    }

    /// Get the number of labels enclosing a label.
    ///
    /// Labels are nested across function boundaries, so this also counts enclosing labels
    /// outside the function containing `label_id`.
    #[inline]
    pub fn label_depth(&self, label_id: LabelId) -> u32 {
        self.cell.borrow_dependent().label_depths[label_id.index()]
    }

    /// Create a new label enclosed by `depth` other labels.
    pub fn create_label(&mut self, name: Ident<'_>, depth: u32) -> LabelId {
        self.cell.with_dependent_mut(|allocator, cell| {
            let label_id = LabelId::from_usize(cell.label_names.len());
            cell.label_names.push(name.clone_in(allocator));
            cell.label_depths.push(depth);
            label_id
        })
    }

    /// Rename a label.
    #[inline]
    pub fn set_label_name(&mut self, label_id: LabelId, name: Ident<'_>) {
        self.cell.with_dependent_mut(|allocator, cell| {
            cell.label_names[label_id.index()] = name.clone_in(allocator);
        });
    }

    /// Whether a `break` or `continue` label does not resolve to an enclosing label.
    ///
    /// This only happens in invalid code. Codegen prints such labels unchanged.
    #[inline]
    pub fn has_unresolved_labels(&self) -> bool {
        self.cell.borrow_dependent().has_unresolved_labels
    }

    /// Record that a `break` or `continue` label does not resolve to an enclosing label.
    pub fn set_has_unresolved_labels(&mut self) {
        self.cell.with_dependent_mut(|_, cell| cell.has_unresolved_labels = true);
    }
}

impl Scoping {
    /// Clone all semantic data. Used in `Rolldown`.
    #[must_use]
    pub fn clone_in_with_semantic_ids_with_another_arena(&self) -> Self {
        let used_bytes = self.cell.allocator_used_bytes();
        let cell = self.cell.borrow_dependent();

        Self {
            symbol_table: self.symbol_table.clone(),
            references: self.references.clone(),
            no_side_effects: self.no_side_effects.clone(),
            enum_data: self.enum_data.clone(),
            has_decorators_or_auto_accessors: self.has_decorators_or_auto_accessors,
            scope_table: self.scope_table.clone(),
            cell: {
                let allocator = Allocator::with_capacity(used_bytes);
                ScopingCell::new(allocator, |allocator| ScopingInner {
                    symbol_names: cell.symbol_names.clone_in_with_semantic_ids(allocator),
                    resolved_references: cell
                        .resolved_references
                        .clone_in_with_semantic_ids(allocator),
                    symbol_redeclarations: cell
                        .symbol_redeclarations
                        .iter()
                        .map(|(k, v)| (*k, v.clone_in_with_semantic_ids(allocator)))
                        .collect(),
                    bindings: cell
                        .bindings
                        .iter()
                        .map(|map| map.clone_in_with_semantic_ids(allocator))
                        .collect(),
                    root_unresolved_references: cell
                        .root_unresolved_references
                        .clone_in_with_semantic_ids(allocator),
                    label_names: cell.label_names.clone_in_with_semantic_ids(allocator),
                    label_depths: cell.label_depths.clone_in_with_semantic_ids(allocator),
                    has_unresolved_labels: cell.has_unresolved_labels,
                })
            },
        }
    }
}
