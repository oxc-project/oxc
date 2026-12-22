//! Symbol liveness: observability that reference counts cannot express, and
//! reachability for recursively referenced function declarations.
//!
//! Reference counting removes an acyclic unused declaration once its last
//! reference disappears, but it cannot remove `function a() { b() }
//! function b() { a() }`: each function keeps the other's count non-zero.
//! This module adds the missing reachability question: can executing code
//! reach a candidate function declaration?
//!
//! Four concepts define the analysis:
//!
//! 1. **Candidates** are eligible function declarations whose deadness may
//!    require graph reachability. Normalize initially registers every eligible
//!    declaration. Analysis permanently untracks a non-dead candidate once no
//!    current reference has a registered function owner; it no longer needs
//!    graph reachability, so ordinary removal checks handle it from then on.
//!    Published-dead candidates remain tracked to enforce monotonicity. Other
//!    declaration kinds continue to use reference counts.
//!    Self-recursive function and arrow expressions in declarator initializers
//!    are handled by a local check at their removal site
//!    (`self_recursive_function_declarator_is_unused`) and need no graph state.
//! 2. **Ownership** comes from semantic scopes. The nearest registered function
//!    declaration is a reference's owner. A reference from a candidate that is
//!    not implicitly observable is stored as `(owner, target)` and propagates
//!    when the owner becomes live. Implicitly observable owners and references
//!    outside registered functions make their targets live immediately. A
//!    registered non-candidate owner does so only while implicitly observable
//!    or count-live, because a count-dead owner's body never executes.
//! 3. **Implicit observability** is stable metadata for bindings whose runtime
//!    value can be observed without a resolved reference in this AST. A symbol
//!    here may have any number of references; the bit records that an observer
//!    remains even if every reference disappears. The five channels are module
//!    exports, Script-root bindings, mapped arguments, Annex B aliases, and
//!    `using` disposal. This metadata protects every count-based removal
//!    consumer, not only declaration removal.
//! 4. **Analysis runs after scoping is flushed.** Every result is derived from
//!    the settled resolved-reference lists, so AST rewrites need no parallel
//!    collection hooks or behind-the-cursor repair log.
//!
//! ## Transform contract
//!
//! Functions are registered once during Normalize and the graph is recomputed
//! only when its settled inputs can change. Peephole transforms must preserve
//! four invariants:
//!
//! 1. **Do not create function declarations.** A new declaration would have no
//!    entry in `function_by_scope` and therefore could not own references or
//!    become a candidate. Removing an existing declaration is supported.
//! 2. **Keep reference ownership current.** Ownership comes from
//!    `Reference::scope_id()` and the registered function-scope ancestors.
//!    Inlining a function at its sole use must reparent its scope to the
//!    destination and unregister the declaration. This replaces each path
//!    `caller → helper → target` with `caller → target`. Since the helper is
//!    not implicitly observable and has no other incoming edge, reachability
//!    of the remaining functions is unchanged, even in a cycle.
//!    Individual references changing owners must be dropped and recreated.
//! 3. **Do not create a path to a function already published as dead.** Deadness
//!    is monotonic. Transforms may duplicate an already-live reference, but
//!    must not make an unreachable binding reachable; debug builds assert that
//!    a dead function never becomes live again.
//! 4. **Do not form a direct eval call.** While any direct eval remains in the
//!    program, cyclic function-graph deadness publication is disabled and
//!    `live_direct_eval_scopes` tracks scopes reachable by a live direct eval so
//!    unused function declarations outside those scopes can still be removed.
//!    The analysis relies on the root direct-eval flag only ever clearing
//!    (dropping an eval re-triggers analysis); an eval created after deadness
//!    was published could reach a removed function. Debug builds assert this
//!    never happens.
//!
//! A transform that needs to violate one of these invariants must first extend
//! function registration or the pass-change analysis signal. Keeping this boundary
//! explicit is what lets the analysis run without per-transform collection
//! hooks or a reference-mint log.
//!
//! ES module bindings and CommonJS top-level bindings are local to their module
//! or wrapper. Script root bindings are visible to later scripts, so root
//! function declarations are implicitly observable, not graph candidates;
//! references in their bodies keep local candidates live. Local declarations
//! inside Script functions and strict blocks can still be removed.
//!
//! Treating a count-dead non-candidate owner's body as unreachable requires
//! that a declaration cannot execute without a resolved reference.
//! Registration therefore also excludes sloppy Annex B block functions whose
//! runtime var-alias write is not represented by their block-scoped symbol.
//!
//! ## Current limitations
//!
//! - Only function declarations are candidates. Mutual declarator cycles
//!   (`const a = () => b(); const b = () => a();`) and class cycles are kept.
//!   Making them candidates measured zero output bytes on real bundles but
//!   caused most of the wrong-code hazards, and class removal has no stable
//!   proof (`remove_unused_class` extracts static values, and heritage
//!   classification can change between passes).
//! - While any direct eval remains in the program, cyclic function-graph
//!   deadness is not published; only function declarations outside
//!   `live_direct_eval_scopes` can be removed until all direct evals are gone.
//! - Sloppy unhoisted Annex B block functions are always kept, even when
//!   nothing can reach them. Removing them requires modeling the runtime
//!   var-alias write.

use oxc_allocator::{Allocator, ArenaVec, BitSet, GetAllocator};
use oxc_ast::ast::*;
use oxc_ast_visit::VisitJs;
#[cfg(debug_assertions)]
use oxc_ast_visit::walk_js::walk_function;
use oxc_ecmascript::{BoundNames, IsSimpleParameterList};
use oxc_semantic::Scoping;
use oxc_span::SourceType;
use oxc_syntax::{reference::ReferenceId, scope::ScopeId, symbol::SymbolId};

use crate::{CompressOptions, CompressOptionsUnused, TraverseCtx};
use crate::{state::MinifierState, state::Mode};

/// Stable program-wide symbol facts plus the optional recursive-function graph.
///
/// This is always present for ES modules and Script sources because the
/// implicit observability of exported and Script-root bindings must protect
/// count-based optimizations even when recursive function removal is
/// disabled. For CommonJS sources it exists whenever unused-declaration
/// removal is enabled. Otherwise a `using` declaration or a sloppy function
/// with a simple parameter list creates it lazily, because disposal and
/// mapped arguments observe those bindings without an ordinary reference.
pub struct SymbolLiveness<'a> {
    /// Bindings with a runtime observer independent of resolved references:
    /// module exports, Script roots, mapped arguments, Annex B aliases, and
    /// `using` disposal.
    implicitly_observable: BitSet<'a>,
    /// Bindings declared by an export declaration (`export const x`), whose
    /// names the mangler keeps. Allocated at the first such declaration.
    exported_declarations: Option<BitSet<'a>>,
    recursive_functions: Option<FunctionGraph<'a>>,
}

impl<'a> SymbolLiveness<'a> {
    /// Return `None` only for a CommonJS source with unused-declaration
    /// removal disabled. Its fresh state has nothing seeded, so Normalize
    /// creates it when it finds a `using` binding or a parameter exposed
    /// through mapped arguments. A Script source always has the state because
    /// later scripts observe its root bindings regardless of the `unused`
    /// option.
    pub fn new_if_enabled(
        source_type: SourceType,
        options: &CompressOptions,
        scoping: &Scoping,
        allocator: &'a Allocator,
    ) -> Option<Self> {
        let recursive_functions_enabled = options.unused != CompressOptionsUnused::Keep;
        if !source_type.is_module() && !source_type.is_script() && !recursive_functions_enabled {
            return None;
        }
        Some(Self::new(source_type, scoping, allocator))
    }

    /// Seed implicit observability from scoping; the function graph is created
    /// lazily at first registration.
    fn new(source_type: SourceType, scoping: &Scoping, allocator: &'a Allocator) -> Self {
        let symbols_len = scoping.symbols_len();
        let mut implicitly_observable = BitSet::new_in(symbols_len, allocator);
        if source_type.is_script() {
            for &symbol_id in scoping.get_bindings(scoping.root_scope_id()).values() {
                implicitly_observable.set_bit(symbol_id.index());
            }
        }
        Self { implicitly_observable, exported_declarations: None, recursive_functions: None }
    }

    #[inline]
    pub fn is_implicitly_observable(&self, symbol_id: SymbolId) -> bool {
        self.implicitly_observable.contains(symbol_id.index())
    }

    #[inline]
    pub fn is_exported_declaration(&self, symbol_id: SymbolId) -> bool {
        self.exported_declarations.as_ref().is_some_and(|set| set.contains(symbol_id.index()))
    }

    #[inline]
    pub fn function_is_dead(&self, symbol_id: SymbolId) -> bool {
        self.recursive_functions.as_ref().is_some_and(|graph| graph.is_dead(symbol_id))
    }

    pub fn function_declaration(&self, scope_id: ScopeId) -> Option<SymbolId> {
        *self.recursive_functions.as_ref()?.function_by_scope.get(scope_id.index())?
    }

    pub fn has_live_direct_eval(&self, s: ScopeId) -> bool {
        let evals = self.recursive_functions.as_ref().map(|g| &g.live_direct_eval_scopes);
        evals.is_none_or(|e| e.as_ref().is_none_or(|l| l.contains(s.index())))
    }

    /// Stop tracking a function declaration after it becomes an expression.
    pub fn unregister_function_declaration(&mut self, scope_id: ScopeId, symbol_id: SymbolId) {
        if let Some(graph) = self.recursive_functions.as_mut() {
            graph.unregister(scope_id, symbol_id);
        }
    }

    fn mark_implicitly_observable(&mut self, symbol_id: SymbolId) {
        self.implicitly_observable.set_bit(symbol_id.index());
    }

    fn mark_bound_names<'b>(&mut self, node: &impl BoundNames<'b>) {
        node.bound_names(&mut |ident| {
            self.mark_implicitly_observable(ident.symbol_id());
        });
    }

    fn register_function(
        &mut self,
        function: &Function<'_>,
        source_type: SourceType,
        scoping: &Scoping,
        allocator: &'a Allocator,
    ) {
        let Some(id) = &function.id else { return };
        let symbol_id = id.symbol_id();
        let Some(scope_id) = function.scope_id.get() else { return };

        let binding_scope_id = scoping.symbol_scope_id(symbol_id);

        // Annex B block functions also assign their function object to a
        // var-like binding when the block executes. Semantic hoisting records
        // that alias when possible, but duplicates and TypeScript declarations
        // can retain a block-scoped symbol even though the runtime alias write
        // still occurs. Such a declaration and writes to it can be observed
        // with no resolved reference to its own symbol, so mark it implicitly
        // observable instead of registering it.
        let binding_scope_flags = scoping.scope_flags(binding_scope_id);
        if !function.r#async
            && !function.generator
            && !binding_scope_flags.is_var()
            && !binding_scope_flags.is_strict_mode()
        {
            self.mark_implicitly_observable(symbol_id);
            return;
        }

        if source_type.is_script() && binding_scope_id == scoping.root_scope_id() {
            // Already seeded implicitly observable by `new`; only graph
            // candidacy is skipped here.
            return;
        }

        let graph =
            self.recursive_functions.get_or_insert_with(|| FunctionGraph::new(scoping, allocator));
        graph.register(scope_id, symbol_id);
    }

    fn analyze(&mut self, program: &Program<'_>, scoping: &Scoping) -> bool {
        let Some(graph) = &mut self.recursive_functions else { return false };
        graph.analyze(program, scoping, &self.implicitly_observable)
    }

    #[cfg(debug_assertions)]
    fn dead_functions(&self) -> Option<&BitSet<'a>> {
        self.recursive_functions.as_ref().map(|graph| &graph.dead)
    }
}

/// The recursive-function reachability graph and its reused analysis buffers.
struct FunctionGraph<'a> {
    /// Eligible functions the graph still tracks. [`Self::analyze`]
    /// permanently stops tracking a non-dead candidate whose references all
    /// lie outside registered functions, because it no longer needs graph
    /// reachability. Graph-independent removal checks then handle it. Untracked
    /// functions stay in `function_by_scope` and can still own references.
    candidates: BitSet<'a>,
    /// Maps each registered function declaration's own scope to its symbol.
    /// Owner lookup walks the current semantic parent chain, so scopes inserted
    /// or reparented after Normalize remain correct.
    function_by_scope: ArenaVec<'a, Option<SymbolId>>,
    /// Function symbols already published as unreachable. Declaration-removal
    /// sites consume membership, but bits persist after AST removal so later
    /// analyses can reject resurrection. Deadness is monotonic.
    dead: BitSet<'a>,
    live_direct_eval_scopes: Option<BitSet<'a>>,
    allocator: &'a Allocator,
    scratch: GraphScratch<'a>,
}

impl<'a> FunctionGraph<'a> {
    fn new(scoping: &Scoping, allocator: &'a Allocator) -> Self {
        let symbols_len = scoping.symbols_len();
        let function_by_scope =
            ArenaVec::from_iter_in(std::iter::repeat_n(None, scoping.scopes_len()), &allocator);
        Self {
            candidates: BitSet::new_in(symbols_len, allocator),
            function_by_scope,
            dead: BitSet::new_in(symbols_len, allocator),
            live_direct_eval_scopes: None,
            allocator,
            scratch: GraphScratch::new(symbols_len, allocator),
        }
    }

    fn register(&mut self, scope_id: ScopeId, symbol_id: SymbolId) {
        self.function_by_scope[scope_id.index()] = Some(symbol_id);
        self.candidates.set_bit(symbol_id.index());
    }

    fn unregister(&mut self, scope_id: ScopeId, symbol_id: SymbolId) {
        if self.function_by_scope.get(scope_id.index()).copied().flatten() != Some(symbol_id) {
            return;
        }
        debug_assert!(!self.is_dead(symbol_id));
        // The body's references now belong to the owner of the sole use.
        self.function_by_scope[scope_id.index()] = None;
        self.candidates.unset_bit(symbol_id.index());
    }

    #[inline]
    fn is_dead(&self, symbol_id: SymbolId) -> bool {
        self.dead.contains(symbol_id.index())
    }

    /// Returns the nearest registered function whose body contains
    /// `scope_id`. Code there only runs when that function is called. `None`
    /// means the scope is not inside any registered function, so references
    /// there make their target unconditionally live.
    fn owner(&self, scoping: &Scoping, scope_id: ScopeId) -> Option<SymbolId> {
        scoping
            .scope_ancestors(scope_id)
            .find_map(|scope_id| self.function_by_scope.get(scope_id.index()).copied().flatten())
    }

    /// Rebuild current reachability and report whether this run published any
    /// newly dead function, requiring another peephole pass.
    fn analyze(
        &mut self,
        program: &Program<'_>,
        scoping: &Scoping,
        implicitly_observable: &BitSet<'_>,
    ) -> bool {
        self.live_direct_eval_scopes = None;
        let has_direct_eval = scoping.root_scope_flags().contains_direct_eval();
        if has_direct_eval {
            // The minifier may remove direct eval but must never create one,
            // so a graph that already published dead functions cannot get
            // here.
            debug_assert!(self.dead.is_empty(), "direct eval formed after liveness was published");
            // In release builds, stop later passes from consuming more
            // invalidated deadness. Declarations already removed cannot be
            // restored if a transform violated the direct-eval contract.
            self.dead.clear();
        }

        self.scratch.reset();

        // Phase 1: classify every current reference to a candidate. Seed
        // unconditional liveness, store candidate-owned dependencies, and
        // identify functions that no longer need graph reachability.
        for bit in self.candidates.ones() {
            let target = SymbolId::from_usize(bit);
            // Implicitly observable candidates (e.g. exported functions) are
            // unconditionally live regardless of their references.
            if implicitly_observable.contains(bit) {
                self.scratch.mark_live(target);
            }
            let mut has_registered_function_owner = false;
            for &reference_id in scoping.get_resolved_reference_ids(target) {
                let reference = scoping.get_reference(reference_id);
                let Some(owner) = self.owner(scoping, reference.scope_id()) else {
                    self.scratch.mark_live(target);
                    continue;
                };

                has_registered_function_owner = true;
                if implicitly_observable.contains(owner.index()) {
                    // A reference owned by a permanently live function keeps
                    // its target live unconditionally. Avoid storing and
                    // sorting the common implicitly observable owner case; the
                    // result is the same.
                    self.scratch.mark_live(target);
                    continue;
                }
                if self.candidates.contains(owner.index()) {
                    self.scratch.owned_references.push((owner, target));
                } else if !scoping.symbol_is_unused(owner) {
                    // A registered non-candidate owner keeps the target live
                    // only while its body can still execute.
                    self.scratch.mark_live(target);
                }
            }
            if !has_direct_eval && !has_registered_function_owner && !self.dead.contains(bit) {
                self.scratch.candidates_to_untrack.set_bit(bit);
            }
        }

        // Phase 2: untrack owners that no longer need graph reachability.
        // `owned_references` was collected before `candidates_to_untrack` was
        // known. Stored owners are not implicitly observable, so preserve
        // their targets when ordinary reference counts still make the owner
        // executable.
        for index in 0..self.scratch.owned_references.len() {
            let (owner, target) = self.scratch.owned_references[index];
            let owner_leaves_graph = self.scratch.candidates_to_untrack.contains(owner.index());
            let owner_stays_live_by_count = !scoping.symbol_is_unused(owner);
            if owner_leaves_graph && owner_stays_live_by_count {
                self.scratch.mark_live(target);
            }
        }
        // Future analyses treat these functions as registered non-candidate
        // owners.
        for bit in self.scratch.candidates_to_untrack.ones() {
            self.candidates.unset_bit(bit);
        }

        #[cfg(debug_assertions)]
        for bit in self.dead.ones() {
            assert!(
                self.candidates.contains(bit),
                "dead function symbol {bit} was untracked; dead candidates must remain graph \
                 candidates",
            );
        }

        // Phase 3: propagate from unconditional live seeds through references
        // owned by live candidates.
        self.scratch.propagate_liveness(&self.candidates);

        if has_direct_eval {
            self.live_direct_eval_scopes = Some(self.propagate_eval(program, scoping));
            return false;
        }

        #[cfg(debug_assertions)]
        for bit in self.dead.ones() {
            assert!(
                !self.scratch.live.contains(bit),
                "function liveness resurrected dead symbol {bit}; transforms must not create a \
                 new path to a previously unreachable binding",
            );
        }

        // Phase 4: publish newly unreachable candidates. Existing dead bits
        // remain as tombstones for the transform contract checks above.
        let mut published_new_dead = false;
        for bit in self.candidates.ones() {
            if !self.scratch.live.contains(bit) && !self.dead.contains(bit) {
                self.dead.set_bit(bit);
                published_new_dead = true;
            }
        }
        published_new_dead
    }

    #[cold]
    #[inline(never)]
    fn propagate_eval(&mut self, program: &Program<'_>, scoping: &Scoping) -> BitSet<'a> {
        struct Eval<'a, 'g, 's>(
            &'g FunctionGraph<'a>,
            &'s Scoping,
            ArenaVec<'a, ScopeId>,
            ArenaVec<'a, (usize, ScopeId)>,
        );
        impl<'a> VisitJs<'a> for Eval<'a, '_, '_> {
            fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
                if let Some(id) = crate::traverse_context::as_direct_eval_call(it)
                    && let Some(r) = id.reference_id.get()
                {
                    let s = self.1.get_reference(r).scope_id();
                    match self.0.owner(self.1, s) {
                        Some(o) if !self.0.scratch.live.contains(o.index()) => {
                            self.3.push((o.index(), s));
                        }
                        _ => self.2.push(s),
                    }
                }
                oxc_ast_visit::walk_js::walk_call_expression(self, it);
            }
        }
        fn edges<V: Copy>(v: &[(usize, V)], key: usize) -> impl Iterator<Item = V> + '_ {
            v[v.partition_point(|&(k, _)| k < key)..]
                .iter()
                .take_while(move |&&(k, _)| k == key)
                .map(|&(_, val)| val)
        }
        let alloc = self.allocator;
        let mut c = Eval(self, scoping, ArenaVec::new_in(&alloc), ArenaVec::new_in(&alloc));
        c.visit_program(program);
        let (mut pending, mut fn_evals) = (c.2, c.3);
        let mut live_scopes = BitSet::new_in(scoping.scopes_len(), alloc);
        let (root, mut scope_fns) = (scoping.root_scope_id(), ArenaVec::new_in(&alloc));
        for (idx, maybe_sym) in self.function_by_scope.iter().enumerate() {
            let Some(sym) = *maybe_sym else { continue };
            let decl = scoping.scope_parent_id(ScopeId::from_usize(idx)).unwrap_or(root);
            scope_fns.push((decl.index(), sym));
            let sym_scope = scoping.symbol_scope_id(sym);
            if sym_scope != decl {
                scope_fns.push((sym_scope.index(), sym));
            }
        }
        fn_evals.sort_unstable_by_key(|&(k, _)| k);
        scope_fns.sort_unstable_by_key(|&(k, _)| k);
        while !pending.is_empty() || !self.scratch.live_worklist.is_empty() {
            while let Some(s) = pending.pop() {
                for anc in scoping.scope_ancestors(s) {
                    if live_scopes.contains(anc.index()) {
                        break;
                    }
                    live_scopes.set_bit(anc.index());
                    edges(&scope_fns, anc.index()).for_each(|sym| self.scratch.mark_live(sym));
                }
            }
            while let Some(o) = self.scratch.live_worklist.pop() {
                self.scratch.mark_targets_live(o);
                pending.extend(edges(&fn_evals, o.index()));
            }
        }
        live_scopes
    }
}

struct GraphScratch<'a> {
    /// All functions proven live during the current analysis.
    live: BitSet<'a>,
    /// Live functions whose owned references have not been propagated yet.
    live_worklist: ArenaVec<'a, SymbolId>,
    /// `(owner, target)` for each reference to `target` inside `owner`'s body.
    owned_references: ArenaVec<'a, (SymbolId, SymbolId)>,
    /// Candidates that no longer need graph reachability and will stop being
    /// tracked after reference collection.
    candidates_to_untrack: BitSet<'a>,
}

impl<'a> GraphScratch<'a> {
    fn new(symbols_len: usize, allocator: &'a Allocator) -> Self {
        Self {
            live: BitSet::new_in(symbols_len, allocator),
            live_worklist: ArenaVec::new_in(&allocator),
            owned_references: ArenaVec::new_in(&allocator),
            candidates_to_untrack: BitSet::new_in(symbols_len, allocator),
        }
    }

    fn reset(&mut self) {
        self.live.clear();
        self.live_worklist.clear();
        self.owned_references.clear();
        self.candidates_to_untrack.clear();
    }

    fn mark_live(&mut self, symbol_id: SymbolId) {
        let bit = symbol_id.index();
        if !self.live.contains(bit) {
            self.live.set_bit(bit);
            self.live_worklist.push(symbol_id);
        }
    }

    /// Marks the direct targets referenced by `owner` as live.
    /// Requires `owned_references` to be sorted by owner.
    fn mark_targets_live(&mut self, owner: SymbolId) {
        let mut index = self
            .owned_references
            .partition_point(|&(reference_owner, _)| reference_owner.index() < owner.index());
        while let Some((reference_owner, target)) = self.owned_references.get(index).copied() {
            if reference_owner != owner {
                break;
            }
            self.mark_live(target);
            index += 1;
        }
    }

    fn propagate_liveness(&mut self, candidates: &BitSet<'_>) {
        // References owned by functions no longer in the graph cannot
        // propagate. Targets of count-live owners were seeded before this call.
        self.owned_references.retain(|(owner, _)| candidates.contains(owner.index()));
        // Group references by owner for `mark_targets_live`.
        self.owned_references.sort_unstable_by_key(|&(owner, _)| owner.index());
        while let Some(owner) = self.live_worklist.pop() {
            if !candidates.contains(owner.index()) {
                // The owner may have been seeded before it was untracked; its
                // targets were already handled by graph-independent liveness.
                continue;
            }
            self.mark_targets_live(owner);
        }
    }
}

/// Normalize hook: record parameters exposed through mapped arguments and
/// register function declarations as potential graph candidates.
pub fn register_function<'a, M: Mode>(
    function: &Function<'a>,
    ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
) {
    let recursive_functions_enabled = ctx.options().unused != CompressOptionsUnused::Keep;
    let source_type = ctx.source_type();
    let allocator = ctx.allocator();
    let TraverseCtx { state, scoping, .. } = ctx;
    // Sloppy functions with simple parameter lists alias their parameters
    // through `arguments`, even when a parameter has no resolved reads.
    // A `var` or function redeclaration must not make its writes removable.
    // Single-use substitution runs even when unused declarations are kept, so
    // the parameters are marked regardless of the `unused` option.
    if !scoping.scoping().scope_flags(function.scope_id()).is_strict_mode()
        && function.params.is_simple_parameter_list()
    {
        let liveness = state
            .symbols
            .ensure_liveness(|| SymbolLiveness::new(source_type, scoping.scoping(), allocator));
        liveness.mark_bound_names(&*function.params);
    }
    if recursive_functions_enabled
        && function.is_declaration()
        && let Some(liveness) = state.symbols.liveness_mut()
    {
        liveness.register_function(function, source_type, scoping.scoping(), allocator);
    }
}

/// Normalize hook: record resource bindings observed later by explicit
/// resource management. Disposal reads the bound value through runtime state,
/// not through a resolved identifier reference in the AST.
pub fn register_using_declaration<'a, M: Mode>(
    declaration: &VariableDeclaration<'_>,
    ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
) {
    if !declaration.kind.is_using() {
        return;
    }

    let source_type = ctx.source_type();
    let allocator = ctx.allocator();
    let TraverseCtx { state, scoping, .. } = ctx;
    let liveness = state
        .symbols
        .ensure_liveness(|| SymbolLiveness::new(source_type, scoping.scoping(), allocator));
    liveness.mark_bound_names(declaration);
}

/// Normalize hook: record runtime bindings exposed by an exported declaration.
pub fn register_export_declaration<'a, M: Mode>(
    declaration: &ExportDeclaration<'a>,
    ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
) {
    let symbols_len = ctx.scoping().symbols_len();
    let allocator = ctx.allocator();
    let TraverseCtx { state, .. } = ctx;
    let Some(liveness) = state.symbols.liveness_mut() else { return };
    if !declaration.export_kind().is_type() {
        liveness.mark_bound_names(&declaration.declaration);
        let exported = liveness
            .exported_declarations
            .get_or_insert_with(|| BitSet::new_in(symbols_len, allocator));
        declaration.declaration.bound_names(&mut |ident| {
            exported.set_bit(ident.symbol_id().index());
        });
    }
}

/// Normalize hook: record runtime bindings exposed by a local named export.
pub fn register_named_export<'a, M: Mode>(
    declaration: &ExportNamedDeclaration<'a>,
    ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
) {
    if declaration.export_kind.is_type() {
        return;
    }

    let TraverseCtx { state, scoping, .. } = ctx;
    let Some(liveness) = state.symbols.liveness_mut() else { return };
    for specifier in &declaration.specifiers {
        if specifier.export_kind.is_type() {
            continue;
        }
        let ModuleExportName::IdentifierReference(local) = &specifier.local else { continue };
        let Some(reference_id) = local.reference_id.get() else { continue };
        let reference = scoping.scoping().get_reference(reference_id);
        if reference.flags().is_type_only() {
            continue;
        }
        if let Some(symbol_id) = reference.symbol_id() {
            liveness.mark_implicitly_observable(symbol_id);
        }
    }
}

/// Normalize hook: record the local binding of a named default function or
/// class declaration. `export default identifier` is intentionally excluded:
/// it exports the evaluated value, not subsequent writes to that local binding.
pub fn register_default_export<'a, M: Mode>(
    declaration: &ExportDefaultDeclaration<'_>,
    ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
) {
    let id = match &declaration.declaration {
        ExportDefaultDeclarationKind::FunctionDeclaration(function) => function.id.as_ref(),
        ExportDefaultDeclarationKind::ClassDeclaration(class) => class.id.as_ref(),
        _ => None,
    };
    if let Some(id) = id
        && let Some(liveness) = ctx.state.symbols.liveness_mut()
    {
        liveness.mark_implicitly_observable(id.symbol_id());
    }
}

/// Whether pruning this pass's dead references can change a graph input.
///
/// Reachability is immediately sensitive to resolved-reference-list changes of
/// candidate target symbols. It also checks whether registered non-candidate
/// owners are count-live. Removing the last reference to such an owner can only
/// make the current result conservatively stale: direct eval disables the
/// analysis, while implicitly observable owners take a separate branch. A
/// later pass removes the count-dead owner; removing its body then drops
/// candidate-target references and triggers recomputation. Fresh references
/// cannot resurrect a published dead function, so additions alone need no
/// recompute.
pub fn dead_references_affect_analysis<'a, M: Mode>(
    ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
) -> bool {
    let Some(liveness) = ctx.state.symbols.liveness() else { return false };
    let Some(graph) = &liveness.recursive_functions else { return false };
    ctx.state.pass_changes.removed_references.ones().any(|bit| {
        ctx.scoping()
            .get_reference(ReferenceId::from_usize(bit))
            .symbol_id()
            .is_some_and(|symbol_id| graph.candidates.contains(symbol_id.index()))
    })
}

/// Assert that the completed pass removed every previously published dead
/// declaration, then optionally analyze settled semantic references and
/// publish newly dead functions. Called only by pass completion after
/// scoping has been flushed.
pub fn analyze<'a, M: Mode>(
    program: &Program<'a>,
    ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    recompute: bool,
) -> bool {
    #[cfg(debug_assertions)]
    if let Some(dead) = ctx.state.symbols.liveness().and_then(SymbolLiveness::dead_functions) {
        debug_assert_dead_function_declarations_removed(program, ctx.scoping(), dead);
    }

    if !recompute {
        return false;
    }

    let TraverseCtx { state, scoping, .. } = ctx;
    state.symbols.liveness_mut().is_some_and(|l| l.analyze(program, scoping.scoping()))
}

/// Debug contract for previously published graph deadness: it is consumed only
/// at function-declaration sites, and every such declaration must now be gone.
#[cfg(debug_assertions)]
fn debug_assert_dead_function_declarations_removed(
    program: &Program<'_>,
    scoping: &Scoping,
    dead: &BitSet<'_>,
) {
    if dead.is_empty() {
        return;
    }
    DeadFunctionSweep { scoping, dead }.visit_program(program);
}

#[cfg(debug_assertions)]
struct DeadFunctionSweep<'s, 'd, 'a> {
    scoping: &'s Scoping,
    dead: &'d BitSet<'a>,
}

#[cfg(debug_assertions)]
impl<'a> VisitJs<'a> for DeadFunctionSweep<'_, '_, '_> {
    fn visit_function(&mut self, function: &Function<'a>, flags: oxc_syntax::scope::ScopeFlags) {
        if function.is_declaration()
            && let Some(id) = &function.id
        {
            let symbol_id = id.symbol_id();
            assert!(
                !self.dead.contains(symbol_id.index()),
                "dead function `{}` survived the pass after its deadness was published",
                self.scoping.symbol_name(symbol_id),
            );
        }
        walk_function(self, function, flags);
    }
}
