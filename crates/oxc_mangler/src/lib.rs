use std::{
    collections::hash_map::Entry,
    iter::{self, repeat_with},
};

use keep_names::collect_name_symbols;
use oxc_index::IndexVec;
use oxc_syntax::class::ClassId;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};

pub use base54::base54;
use oxc_allocator::{Allocator, ArenaHashMap, ArenaVec, BitSet};
use oxc_ast::{
    AstKind,
    ast::{Declaration, ImportDeclarationSpecifier, Program, Statement},
};
use oxc_data_structures::inline_string::InlineString;
use oxc_ecmascript::BoundNames;
use oxc_semantic::{AstNodes, ScopeId, Scoping, Semantic, SemanticBuilder, Stats, SymbolId};
use oxc_span::SourceType;
use oxc_str::{ArenaIdentHashSet, CompactStr, Ident};

pub(crate) mod base54;
mod keep_names;
mod labels;

pub use keep_names::MangleOptionsKeepNames;

#[derive(Default, Debug, Clone)]
pub struct MangleOptions {
    /// Pass true to mangle names declared in the top level scope.
    ///
    /// Default: `true` for [`ModuleKind::Module`] and [`ModuleKind::CommonJS`]. Otherwise `false`.
    ///
    /// [`ModuleKind::Module`]: oxc_span::ModuleKind::Module
    /// [`ModuleKind::CommonJS`]: oxc_span::ModuleKind::CommonJS
    pub top_level: Option<bool>,

    /// Keep function / class names
    pub keep_names: MangleOptionsKeepNames,

    /// Names that bindings must not be renamed to, and that bindings already
    /// carrying them keep. Equivalent to terser / swc `mangle.reserved`.
    ///
    /// The main use case is `["exports", "module"]` when minifying prebuilt
    /// CommonJS / UMD files that Node consumers `import` directly: Node's
    /// cjs-module-lexer detects a CommonJS module's named exports by lexically
    /// scanning for `exports.<name> =` / `module.exports` token patterns with no
    /// scope analysis, so renaming an `exports` / `module` wrapper parameter
    /// erases every named export it can see.
    ///
    /// Default: empty.
    pub reserved: FxHashSet<CompactStr>,

    /// Use more readable mangled names
    /// (e.g. `slot_0`, `slot_1`, `slot_2`, ...) for debugging.
    ///
    /// Uses base54 if false.
    pub debug: bool,
}

impl MangleOptions {
    fn top_level(&self, source_type: SourceType) -> bool {
        self.top_level.unwrap_or(source_type.is_module() || source_type.is_commonjs())
    }
}

type Slot = u32;

/// Sentinel for symbols the main assignment pass skipped; repaired below.
/// Safe because `SymbolId` is `NonMaxU32`, so `symbols_len` maxes out at
/// `u32::MAX - 1` and real slot values can never reach `Slot::MAX`.
const SLOT_UNASSIGNED: Slot = Slot::MAX;

/// Enum to handle both owned and borrowed allocators. This is not `Cow` because that type
/// requires `ToOwned`/`Clone`, which is not implemented for `Allocator`. Although this does
/// incur some pointer indirection on each reference to the allocator, it allows the API to be
/// more ergonomic by either accepting an existing allocator, or allowing an internal one to
/// be created and used temporarily automatically.
enum TempAllocator<'t> {
    Owned(Allocator),
    Borrowed(&'t Allocator),
}

impl TempAllocator<'_> {
    /// Get a reference to the allocator, regardless of whether it's owned or borrowed
    fn as_ref(&self) -> &Allocator {
        match self {
            TempAllocator::Owned(allocator) => allocator,
            TempAllocator::Borrowed(allocator) => allocator,
        }
    }
}

pub struct ManglerReturn {
    pub scoping: Scoping,
    /// A vector where each element corresponds to a class in declaration order.
    /// Each element is a mapping from original private member names to their mangled names.
    pub class_private_mappings: IndexVec<ClassId, FxHashMap<String, CompactStr>>,
}

/// # Name Mangler / Symbol Minification
///
/// ## Example
///
/// ```rust,ignore
/// use oxc_codegen::Codegen;
/// use oxc_parser::Source;
/// use oxc_allocator::Allocator;
/// use oxc_span::SourceType;
/// use oxc_mangler::{MangleOptions, Mangler, ManglerReturn};
///
/// let source_text = "const result = 1 + 2;";
///
/// let allocator = Allocator::default();
/// let source = Source::from_str(source_text, SourceType::mjs(), &allocator);
/// let parsed = source.parse();
/// assert!(parsed.diagnostics.is_empty());
/// let program = parsed.program;
///
/// let ManglerReturn { scoping, class_private_mappings } = Mangler::new()
///     .with_options(MangleOptions {
///         top_level: Some(true),
///         debug: true,
///         ..MangleOptions::default()
///     })
///     .build(&program);
///
/// let js = Codegen::new()
///     .with_scoping(Some(scoping))
///     .with_private_member_mappings(Some(class_private_mappings))
///     .build(&program);
/// // this will be `const a = 1 + 2;` if debug = false
/// assert_eq!(js.code, "const slot_0 = 1 + 2;\n");
/// ```
///
/// ## Implementation
///
/// See:
///   * [esbuild](https://github.com/evanw/esbuild/blob/v0.24.0/docs/architecture.md#symbol-minification)
///
/// This algorithm is based on the implementation of esbuild and additionally implements improved name reuse functionality.
/// It targets for better gzip compression.
///
/// A slot is a placeholder for binding identifiers that shares the same name.
/// Visually, it is the index position for binding identifiers:
///
/// ```javascript
/// function slot0(slot1, slot2, slot3) {
///     slot2 = 1;
/// }
/// function slot1(slot0) {
///     function slot2() {
///         slot0 = 1;
///     }
/// }
/// ```
///
/// The slot number for a new scope starts after the maximum slot of the parent scope.
///
/// Occurrences of slots and their corresponding newly assigned short identifiers are:
/// - slot2: 3 - a
/// - slot0: 2 - b
/// - slot1: 2 - c
/// - slot3: 1 - d
///
/// After swapping out the mangled names:
///
/// ```javascript
/// function b(c, a, d) {
///     a = 1;
/// }
/// function c(b) {
///     function a() {
///         b = 1;
///     }
/// }
/// ```
///
/// ### Name Reuse Calculation
///
/// This improvement was inspired by [evanw/esbuild#2614](https://github.com/evanw/esbuild/pull/2614).
///
/// For better compression, we shadow the variables where possible to reuse the same name.
/// For example, the following code:
/// ```javascript
/// var top_level_a = 0;
/// var top_level_b = 1;
/// function foo() {
///   var foo_a = 1;
///   console.log(top_level_b, foo_a);
/// }
/// function bar() {
///   var bar_a = 1;
///   console.log(top_level_b, bar_a);
/// }
/// console.log(top_level_a, foo(), bar())
/// ```
/// `top_level_a` is declared in the root scope, but is not used in function `foo` and function `bar`.
/// Therefore, we can reuse the same name for `top_level_a` and `foo_a` and `bar_a`.
///
/// To calculate whether the variable name can be reused in the descendant scopes,
/// this mangler introduces a concept of symbol liveness and slot liveness.
/// Symbol liveness is a subtree of the scope tree that contains the declared scope of the symbol and
/// all the scopes that the symbol is used in. It is a subtree, so any scopes that are between the declared scope and the used scope
/// are also included. This is to ensure that the symbol is not shadowed by a different symbol before the use in the descendant scope.
///
/// For the example above, the liveness of each symbols are:
/// - `top_level_a`: root_scope
/// - `top_level_b`: root_scope -> foo, root_scope -> bar
/// - `foo_a`: root_scope -> foo
/// - `bar_a`: root_scope -> bar
/// - `foo`: root_scope
/// - `bar`: root_scope
///
/// Slot liveness is the same as symbol liveness, but it is a subforest (multiple subtrees) of the scope tree that can contain
/// multiple symbol liveness.
///
/// Now that we have the liveness of each symbol, we want to assign symbols to minimal number of slots.
/// This is a graph coloring problem where the node of the graph is the symbol and the edge of the graph indicates whether
/// the symbols has a common alive scope and the color of the node is the slot.
/// This mangler uses a greedy algorithm to assign symbols to slots to achieve that.
/// In other words, it assigns symbols to the first slot that does not live in the liveness of the symbol.
/// For the example above, each symbol is assigned to the following slots:
/// - slot 0: `top_level_a`
/// - slot 1: `top_level_b`, `foo_a`, `bar_a`
/// - slot 2: `foo`
/// - slot 3: `bar`
pub struct Mangler<'t> {
    options: MangleOptions,
    /// Statistics from a prior semantic build of the same program, used to
    /// pre-allocate the semantic data [`Mangler::build`] constructs.
    stats: Option<Stats>,
    /// An allocator meant to be used for temporary allocations during mangling.
    /// It can be cleared after mangling is done, to free up memory for subsequent
    /// files or other operations.
    temp_allocator: TempAllocator<'t>,
}

impl Default for Mangler<'_> {
    fn default() -> Self {
        Self {
            options: MangleOptions::default(),
            stats: None,
            temp_allocator: TempAllocator::Owned(Allocator::default()),
        }
    }
}

impl<'t> Mangler<'t> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a new `Mangler` using an existing temporary allocator. This is an allocator
    /// that can be reset after mangling and is only used for temporary allocations during
    /// the mangling process. This makes processing multiple files at once much more efficient,
    /// because the same memory can be used for mangling each file.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use oxc_allocator::Allocator;
    /// use oxc_mangler::Mangler;
    /// use oxc_parser::Source;
    /// use oxc_span::SourceType;
    ///
    /// let source_text = "function myFunction(param) { return param + 1; }";
    ///
    /// let allocator = Allocator::default();
    /// let mut temp_allocator = Allocator::default();
    ///
    /// let source = Source::from_str(source_text, SourceType::mjs(), &allocator);
    /// let program = source.parse().program;
    /// let mangler = Mangler::new_with_temp_allocator(&temp_allocator);
    /// let mangled_symbols = mangler.build(&program);
    ///
    /// // Reset the allocator to free temporary memory
    /// temp_allocator.reset();
    /// ```
    ///
    /// Processing multiple files:
    ///
    /// ```rust
    /// # use oxc_allocator::Allocator;
    /// # use oxc_mangler::Mangler;
    /// # use oxc_parser::Source;
    /// # use oxc_span::SourceType;
    /// let allocator = Allocator::default();
    /// let mut temp_allocator = Allocator::default();
    ///
    /// let files = ["function foo() {}", "function bar() {}"];
    ///
    /// for source_text in files {
    ///     let parsed = Source::from_str(source_text, SourceType::mjs(), &allocator).parse();
    ///     let mangler = Mangler::new_with_temp_allocator(&temp_allocator);
    ///     let mangled_symbols = mangler.build(&parsed.program);
    ///     temp_allocator.reset(); // Free memory between files
    /// }
    /// ```
    #[must_use]
    pub fn new_with_temp_allocator(temp_allocator: &'t Allocator) -> Self {
        Self {
            options: MangleOptions::default(),
            stats: None,
            temp_allocator: TempAllocator::Borrowed(temp_allocator),
        }
    }

    #[must_use]
    pub fn with_options(mut self, options: MangleOptions) -> Self {
        self.options = options;
        self
    }

    /// Provide statistics from a prior semantic analysis of the same program
    /// (see [`Semantic::stats`]) to pre-allocate the semantic data [`Mangler::build`]
    /// constructs, avoiding the full-AST counting pass `SemanticBuilder` otherwise
    /// performs.
    #[must_use]
    pub fn with_stats(mut self, stats: Stats) -> Self {
        self.stats = Some(stats);
        self
    }

    /// Mangles the program, returning scoping information with the mangled symbol and label names.
    ///
    /// Semantic analysis renumbers the node and label IDs in `program`, but does not rewrite its names.
    /// Pass the returned scoping and class private mappings to `oxc_codegen` to generate the mangled code.
    #[must_use]
    pub fn build(self, program: &Program<'_>) -> ManglerReturn {
        let mut builder = SemanticBuilder::new().with_build_nodes(true).with_class_table(true);
        if let Some(stats) = self.stats {
            builder = builder.with_stats(stats);
        }
        let mut semantic = builder.build(program).semantic;
        let class_private_mappings = self.build_with_semantic(&mut semantic, program);
        ManglerReturn { scoping: semantic.into_scoping(), class_private_mappings }
    }

    /// # Panics
    ///
    /// Panics if the child_ids does not exist in scope_tree.
    pub fn build_with_semantic(
        self,
        semantic: &mut Semantic<'_>,
        program: &Program<'_>,
    ) -> IndexVec<ClassId, FxHashMap<String, CompactStr>> {
        if self.options.debug {
            self.build_with_semantic_impl(semantic, program, debug_name)
        } else {
            self.build_with_semantic_impl(semantic, program, base54)
        }
    }

    /// Mangle the program: rewrite local bindings and labels to the shortest legal names.
    ///
    /// Labels have their own namespace, so a final phase names them by nesting depth.
    /// Local bindings run as a five-stage pipeline; each stage is one method and feeds the next:
    ///
    /// ```text
    ///  collect constraints → assign slots → tally frequencies → generate names → apply names
    ///    names we must NOT     group bindings   rank slots by how    make that many    give each slot a
    ///    reuse or shadow       that can share   often referenced     short, legal      name and rewrite
    ///    (keywords, globals,   one name into    (in slot order)      names             every reference
    ///    exports, eval, …)     numbered "slots"
    /// ```
    ///
    /// # The slot idea (stages 2–5 hinge on this)
    ///
    /// A *slot* is just an integer. Two bindings get the **same** slot exactly when they can
    /// share one name — their live ranges never overlap. So the problem splits cleanly:
    ///   1. *Which bindings may share a name?* → assign slots (graph-colour the scope tree by
    ///      liveness: a slot is reusable in any scope where it isn't live).
    ///   2. *Which name does each slot get?*  → tally + generate + apply (frequency-ranked
    ///      base54 names, clustered by length).
    ///
    /// # Worked example
    ///
    /// ```js
    /// function C(n) {
    ///   for (var i = 0; i < n; i++) log(i);
    ///   for (var j = 0; j < n; j++) log(j);
    /// }
    /// ```
    /// - **assign slots**: `C`,`log` untouched (root binding / global); `n`→slot 1; `i`→slot 2;
    ///   `j`→slot 3 (each its own slot — same-scope bindings never share today).
    /// - **tally**: count references per slot.
    /// - **generate names**: `e, t, n, r, …` (base54), skipping any that collide with a keyword,
    ///   a global like `log`, an export, a kept name, or an eval-visible name.
    /// - **apply names**: shortest-*length* names to the hottest slots; within one length, in
    ///   slot order. Here the live slots are 1 char, assigned in declaration order:
    /// ```js
    /// function C(e) {
    ///   for (var t = 0; t < e; t++) log(t);
    ///   for (var n = 0; n < e; n++) log(n);
    /// }
    /// ```
    fn build_with_semantic_impl<const CAPACITY: usize, G: Fn(u32) -> InlineString<CAPACITY, u8>>(
        self,
        semantic: &mut Semantic<'_>,
        program: &Program<'_>,
        generate_name: G,
    ) -> IndexVec<ClassId, FxHashMap<String, CompactStr>> {
        let class_private_mappings =
            Self::collect_private_members_from_semantic(semantic, &generate_name);
        let (scoping, ast_nodes) = semantic.scoping_mut_and_nodes();
        let allocator = self.temp_allocator.as_ref();

        // ── Phase 1: collect constraints — names we must not reuse or shadow. ──
        let constraints =
            Constraints::collect(allocator, scoping, ast_nodes, program, &self.options);
        // ── Phase 2: assign slots — give bindings that can share a name the same slot. ──
        let slots = SlotAssignment::compute(allocator, scoping, ast_nodes, &constraints);
        // ── Phase 3: tally references per slot. ──
        let ranking = SlotRanking::tally(allocator, scoping, &slots);
        // ── Phase 4: generate that many short, collision-free names. ──
        let names = NameTable::generate(allocator, scoping, &constraints, &ranking, &slots, |n| {
            let index = if self.options.debug {
                n
            } else {
                base54::binding_index(n, ranking.frequencies.len())
            };
            generate_name(index)
        });
        // ── Phase 5: give each slot its name and rewrite every reference. ──
        let match_imports = constraints.has_short_imports && !self.options.debug;
        names.apply(allocator, scoping, ranking, match_imports.then_some(ast_nodes));
        // ── Phase 6: name labels by nesting depth. ──
        labels::mangle_labels(allocator, scoping, generate_name);

        class_private_mappings
    }

    /// Collects and generates mangled names for private members using semantic information
    /// Returns a Vec where each element corresponds to a class in declaration order
    fn collect_private_members_from_semantic<const CAPACITY: usize>(
        semantic: &Semantic<'_>,
        generate_name: impl Fn(u32) -> InlineString<CAPACITY, u8>,
    ) -> IndexVec<ClassId, FxHashMap<String, CompactStr>> {
        let classes = semantic.classes();

        let mut class_private_mappings: IndexVec<ClassId, FxHashMap<String, CompactStr>> =
            IndexVec::with_capacity(classes.len());
        for (class_id, class_elements) in classes.elements.iter_enumerated() {
            // Nested classes are declared after their lexical parents, so their mappings have
            // already been collected.
            let parent_private_member_count = classes
                .ancestors(class_id)
                .skip(1)
                .map(|id| class_private_mappings[id].len())
                .sum::<usize>();
            assert!(
                u32::try_from(class_elements.len() + parent_private_member_count).is_ok(),
                "too many class elements"
            );

            let private_member_count =
                class_elements.iter().filter(|element| element.is_private).count();
            let mut mappings =
                FxHashMap::with_capacity_and_hasher(private_member_count, FxBuildHasher);
            for element in class_elements.iter().filter(|element| element.is_private) {
                let next_index = mappings.len();
                let Entry::Vacant(entry) = mappings.entry(element.name.display().to_string())
                else {
                    continue;
                };

                #[expect(clippy::cast_possible_truncation, reason = "checked above with assert")]
                let mangled = CompactStr::new(
                    // Avoid reusing the same mangled name in parent classes.
                    // We can improve this by reusing names that are not used in child classes,
                    // but nesting a class inside another class is not common
                    // and that would require liveness analysis.
                    generate_name((parent_private_member_count + next_index) as u32).as_str(),
                );
                entry.insert(mangled);
            }
            class_private_mappings.push(mappings);
        }
        class_private_mappings
    }
}

fn is_special_name(name: &str) -> bool {
    matches!(name, "arguments")
}

/// Parameters of Node's CommonJS module wrapper. A top-level binding with one of these
/// names in a CommonJS file is the same binding as the parameter.
fn is_commonjs_wrapper_name(name: &str) -> bool {
    matches!(name, "exports" | "require" | "module" | "__filename" | "__dirname")
}

#[derive(Debug)]
struct SlotFrequency<'a> {
    pub slot: Slot,
    pub frequency: usize,
    pub symbol_ids: ArenaVec<'a, SymbolId>,
}

impl<'t> SlotFrequency<'t> {
    fn new(temp_allocator: &'t Allocator) -> Self {
        Self { slot: 0, frequency: 0, symbol_ids: ArenaVec::new_in(&temp_allocator) }
    }

    fn can_swap_for_import(&self, other: &Self, name_len: usize) -> bool {
        const MAX_SHARED_OCCURRENCES: usize = 24;
        if self.symbol_ids.len() == 1 && other.symbol_ids.len() == 1 {
            return true;
        }
        let occurrences = |slot: &Self| slot.frequency + slot.symbol_ids.len();
        name_len == 1 && occurrences(self).max(occurrences(other)) <= MAX_SHARED_OCCURRENCES
    }
}

// ─────────────────────────── Pipeline stages ───────────────────────────
//
// Mangling runs as five stages, each a typed value feeding the next:
//   Constraints → SlotAssignment → SlotRanking → NameTable → (applied)
// `Mangler::build_with_semantic_impl` orchestrates them. `'a` is the temporary
// arena lifetime, shortened to the borrow of `Scoping` where a name set points into it.

/// Phase 1 output — names and symbols mangling must not rename or shadow.
struct Constraints<'a> {
    /// Whether top-level (module / CommonJS) bindings may be mangled at all.
    top_level: bool,
    /// User-reserved names — never used as mangled names, and bindings carrying
    /// them keep them (see [`MangleOptions::reserved`]).
    reserved: ArenaIdentHashSet<'a>,
    /// Names of top-level exports — kept when `top_level` so importers still resolve.
    exported_names: ArenaIdentHashSet<'a>,
    exported_symbols: Option<BitSet<'a>>,
    has_short_imports: bool,
    /// Names preserved by the `keep_names` option (function / class names).
    keep_name_names: ArenaIdentHashSet<'a>,
    keep_name_symbols: Option<BitSet<'a>>,
    /// Whether the program is CommonJS. Its top-level `var exports` / `var require` etc.
    /// redeclare the module wrapper's parameters, so they must keep their names.
    is_commonjs: bool,
}

/// Phase 2 output — each symbol's slot, plus the names a direct `eval` can see.
struct SlotAssignment<'a> {
    /// `slots[symbol] == slot` for symbols that will be renamed, or `SLOT_UNASSIGNED` for all
    /// other symbols.
    slots: ArenaVec<'a, Slot>,
    total_slots: usize,
    /// Names of bindings in direct-`eval` scopes — they keep their names, nothing may shadow them.
    eval_reserved_names: ArenaIdentHashSet<'a>,
}

/// Phase 3 output — reference counts in slot order.
struct SlotRanking<'a> {
    frequencies: ArenaVec<'a, SlotFrequency<'a>>,
}

/// Phase 4 output — the short names to hand out, shortest first.
struct NameTable<'a, const CAPACITY: usize> {
    names: ArenaVec<'a, InlineString<CAPACITY, u8>>,
}

impl<'a> Constraints<'a> {
    /// Phase 1: gather everything the later phases must avoid renaming or shadowing.
    fn collect(
        allocator: &'a Allocator,
        scoping: &'a Scoping,
        ast_nodes: &AstNodes,
        program: &'a Program<'a>,
        options: &'a MangleOptions,
    ) -> Self {
        let top_level = options.top_level(program.source_type);
        let (exported_names, exported_symbols, has_short_imports) =
            if top_level && program.source_type.is_module() {
                collect_module_constraints(program, allocator, scoping.symbols_len())
            } else {
                (ArenaIdentHashSet::new_in(allocator), None, false)
            };
        let (keep_name_names, keep_name_symbols) =
            collect_keep_name_symbols(options.keep_names, allocator, scoping, ast_nodes);
        let mut reserved = ArenaIdentHashSet::from_iter_in(
            options.reserved.iter().map(|name| Ident::from(name.as_str())),
            allocator,
        );
        // A `var` that redeclares a catch parameter prints one name for two bindings (see
        // `Scoping::catch_var_binding`), and a block function in that catch can assign the same
        // name (Annex B.3.3). Keep every binding with that name, as for `options.reserved`.
        reserved.extend(scoping.catch_var_bindings().map(|(catch, _)| scoping.symbol_ident(catch)));
        Self {
            top_level,
            reserved,
            exported_names,
            exported_symbols,
            has_short_imports,
            keep_name_names,
            keep_name_symbols,
            is_commonjs: program.source_type.is_commonjs(),
        }
    }

    /// Whether a binding with this name must keep it.
    ///
    /// `inline(always)`: called per symbol in `SlotAssignment::compute`'s hot loop — the
    /// empty-`reserved` fast path must compile down to the plain `is_special_name`
    /// check plus one predictable branch.
    #[expect(clippy::inline_always, reason = "hot path")]
    #[inline(always)]
    fn is_kept_name(&self, name: Ident<'_>) -> bool {
        is_special_name(name.as_str())
            || (!self.reserved.is_empty() && self.reserved.contains(&name))
    }

    /// Whether `symbol_id` will receive a mangled name.
    ///
    /// Every symbol assigned a slot is a candidate, so the slot assignment becomes the final
    /// rename set.
    #[expect(clippy::inline_always, reason = "per-symbol slot assignment hot path")]
    #[inline(always)]
    fn is_mangle_candidate(&self, symbol_id: SymbolId, scoping: &Scoping) -> bool {
        let scope_id = scoping.symbol_scope_id(symbol_id);

        !(scope_id == scoping.root_scope_id()
            && (!self.top_level
                || self.exported_symbols.as_ref().is_some_and(|e| e.has_bit(symbol_id.index())))
            || scoping.scope_flags(scope_id).contains_direct_eval()
            || self.is_kept_name(scoping.symbol_ident(symbol_id))
            || (self.is_commonjs
                && scope_id == scoping.root_scope_id()
                && is_commonjs_wrapper_name(scoping.symbol_ident(symbol_id).as_str()))
            || self.keep_name_symbols.as_ref().is_some_and(|keep| keep.has_bit(symbol_id.index())))
    }
}

impl<'a> SlotAssignment<'a> {
    /// Phase 2: assign every manglable binding a *slot*, reusing one slot across scopes whose
    /// live ranges don't overlap (greedy graph-colouring of the scope tree by liveness).
    ///
    /// A slot is reusable in a scope when it isn't live there. We walk the scope tree top-down;
    /// each scope's bindings take the slots that aren't live in it, allocating fresh slots only
    /// when none are free. `slot_liveness[slot]` records the scopes a slot passes through live so
    /// descendant scopes can tell what's free. Invariant on the result: two symbols sharing a slot
    /// never have overlapping live ranges, so giving them one name is always safe. The exception
    /// is an Annex B block function, which shares the slot of the binding that keeps it in its
    /// block (see [`AnnexBBlockFunctions`]), as the two share a name in the original program.
    fn compute(
        allocator: &'a Allocator,
        scoping: &'a Scoping,
        ast_nodes: &AstNodes,
        constraints: &Constraints,
    ) -> Self {
        let annex_b = AnnexBBlockFunctions::collect(allocator, scoping, constraints);
        // Most programs have no such functions (there are none in strict mode). Compile a
        // separate loop without their bookkeeping for those.
        if annex_b.functions.is_empty() {
            Self::compute_impl::<false>(allocator, scoping, ast_nodes, constraints, &annex_b)
        } else {
            Self::compute_impl::<true>(allocator, scoping, ast_nodes, constraints, &annex_b)
        }
    }

    fn compute_impl<const ANNEX_B: bool>(
        allocator: &'a Allocator,
        scoping: &'a Scoping,
        ast_nodes: &AstNodes,
        constraints: &Constraints,
        annex_b: &AnnexBBlockFunctions<'a>,
    ) -> Self {
        // Names of bindings in direct-`eval` scopes — collected here, reserved in Phase 4.
        // TODO: eval reservation is conservative — ideally we'd reserve names per-slot.
        let mut eval_reserved_names = ArenaIdentHashSet::new_in(allocator);

        // All symbols with their assigned slots. Keyed by symbol id.
        let mut slots = ArenaVec::from_iter_in(
            iter::repeat_n(SLOT_UNASSIGNED, scoping.symbols_len()),
            &allocator,
        );
        // Defer allocation until a binding is used outside its own scope.
        // None represents an empty set of descendant scopes.
        let mut slot_liveness =
            ArenaVec::<Option<BitSet>>::with_capacity_in(scoping.symbols_len(), &allocator);
        let mut tmp_bindings = ArenaVec::with_capacity_in(100, &allocator);
        let mut reusable_slots = ArenaVec::new_in(&allocator);
        // Pre-computed BitSet for ancestor membership tests - reused across iterations
        let mut ancestor_set = BitSet::new_in(scoping.scopes_len(), allocator);
        let mut annex_b_cursor = 0;

        // Walk down the scope tree and assign a slot number for each symbol. Doing it as a scope
        // walk (rather than a flat symbol loop) generates better code.
        for (scope_id, bindings) in scoping.iter_bindings() {
            // Scopes are visited in increasing id order, so the functions of this scope come next.
            let annex_b_start = annex_b_cursor;
            if ANNEX_B {
                while annex_b.functions.get(annex_b_cursor).is_some_and(|f| f.0 == scope_id) {
                    annex_b_cursor += 1;
                }
            }
            let annex_b_functions = &annex_b.functions[annex_b_start..annex_b_cursor];

            if bindings.is_empty() {
                continue;
            }
            // Scopes with direct eval: collect binding names as reserved (they can be
            // accessed by eval at runtime) and skip slot assignment (keep original names).
            if scoping.scope_flags(scope_id).contains_direct_eval() {
                for (name, _) in bindings {
                    eval_reserved_names.insert(*name);
                }
                continue;
            }

            // Sort `bindings` in declaration order.
            tmp_bindings.clear();
            tmp_bindings.extend(bindings.values().copied().filter(|&binding| {
                constraints.is_mangle_candidate(binding, scoping)
                    && !(ANNEX_B && annex_b.is_excluded(binding))
            }));
            if tmp_bindings.is_empty() && annex_b_functions.is_empty() {
                continue;
            }
            tmp_bindings.sort_unstable();

            let slot = slot_liveness.len();
            if slot < base54::FIRST_BASE && tmp_bindings.len() > base54::FIRST_BASE {
                Self::prefer_locals_for_early_slots(&mut tmp_bindings, scope_id, scoping);
            }

            reusable_slots.clear();
            reusable_slots.extend(
                // Slots already assigned to other symbols, but not live in the current scope.
                slot_liveness
                    .iter()
                    .enumerate()
                    .filter(|(_, live)| {
                        live.as_ref().is_none_or(|bits| !bits.has_bit(scope_id.index()))
                    })
                    .map(
                        // `slot_liveness` is an arena `Vec`, so its indexes cannot exceed `u32::MAX`
                        #[expect(clippy::cast_possible_truncation)]
                        |(slot, _)| slot as Slot,
                    )
                    .take(tmp_bindings.len()),
            );

            // The number of new slots that needs to be allocated.
            let remaining_count = tmp_bindings.len() - reusable_slots.len();
            // There cannot be more slots than there are symbols, and `SymbolId` is a `u32`,
            // so truncation is not possible here
            #[expect(clippy::cast_possible_truncation)]
            reusable_slots.extend((slot as Slot)..(slot + remaining_count) as Slot);

            slot_liveness.extend(repeat_with(|| None).take(remaining_count));

            // Pre-compute the set of ancestors from root to scope_id (exclusive) for O(1) tests.
            ancestor_set.clear();
            for ancestor_id in scoping.scope_ancestors(scope_id).skip(1) {
                ancestor_set.set_bit(ancestor_id.index());
            }

            // Catch parameters are bound in the catch clause scope, but a lexical declaration
            // directly in the catch body must not take a parameter's name
            // (`catch (e) { let e }` is a SyntaxError), even when the parameter is never
            // referenced in the body. Treat every parameter as live in the body scope.
            let catch_body_scope_id = if scoping.scope_flags(scope_id).is_catch_clause()
                && let AstKind::CatchClause(clause) = ast_nodes.kind(scoping.get_node_id(scope_id))
            {
                Some(clause.body.scope_id())
            } else {
                None
            };

            let scope_id_index = scope_id.index();
            let mut mark_symbol = |symbol_id: SymbolId, assigned_slot: Slot| {
                // `var` is hoisted, so include the scope where it is declared
                // (for cases like `function foo() { { var x; let y; } }`).
                let declared_scope_id =
                    ast_nodes.get_node(scoping.symbol_declaration(symbol_id)).scope_id();

                // Only nonlocal uses need a liveness walk. Allocate once per slot, outside
                // the ancestor loop, and keep its bits when a sibling reuses the slot.
                let live = &mut slot_liveness[assigned_slot as usize];
                let mut mark_live = |used_scope_id| {
                    if used_scope_id == scope_id {
                        return;
                    }
                    let slot_liveness_bitset =
                        live.get_or_insert_with(|| BitSet::new_in(scoping.scopes_len(), allocator));
                    for ancestor_id in scoping.scope_ancestors(used_scope_id) {
                        let ancestor_index = ancestor_id.index();
                        // Stop when we reach scope_id or any of its ancestors
                        if ancestor_index == scope_id_index || ancestor_set.has_bit(ancestor_index)
                        {
                            break;
                        }
                        if slot_liveness_bitset.has_bit(ancestor_index) {
                            debug_assert!(
                                scoping.scope_ancestors(ancestor_id).skip(1).all(|a| {
                                    let idx = a.index();
                                    slot_liveness_bitset.has_bit(idx)
                                        || idx == scope_id_index
                                        || ancestor_set.has_bit(idx)
                                }),
                                "Invariant violated: ancestor chain should be fully marked live"
                            );
                            break;
                        }
                        slot_liveness_bitset.set_bit(ancestor_index);
                    }
                };

                for reference in scoping.get_resolved_references(symbol_id) {
                    mark_live(reference.scope_id());
                }
                for redeclaration in scoping.symbol_redeclarations(symbol_id) {
                    mark_live(ast_nodes.get_node(redeclaration.declaration).scope_id());
                }
                mark_live(declared_scope_id);
                if ANNEX_B {
                    mark_live(scoping.symbol_scope_id(symbol_id));
                }
                if let Some(body_scope_id) = catch_body_scope_id {
                    mark_live(body_scope_id);
                }
            };
            for (&symbol_id, &assigned_slot) in tmp_bindings.iter().zip(&reusable_slots) {
                debug_assert!(constraints.is_mangle_candidate(symbol_id, scoping));
                slots[symbol_id.index()] = assigned_slot;
                mark_symbol(symbol_id, assigned_slot);
            }

            for &(_, binding_id, function_id) in annex_b_functions {
                let slot = slots[binding_id.index()];
                if slot == SLOT_UNASSIGNED {
                    continue;
                }
                slots[function_id.index()] = slot;
                mark_symbol(function_id, slot);
            }

            // Repair an orphaned named-fn-expr name: a same-named body declaration
            // (`var foo`, parameter `foo`) overwrites the fn-expr's binding-map entry,
            // so the fn-expr symbol never appears in `bindings` and the main pass leaves
            // its slot at `SLOT_UNASSIGNED`. Copy the shadower's slot so both render with
            // the same mangled name — safe because every body reference resolves to the
            // shadower, not the orphan. Only function expressions can host this orphaning;
            // a function declaration's name lives in the parent scope and is unaffected.
            if scoping.scope_flags(scope_id).is_function()
                && let Some(func) = ast_nodes.kind(scoping.get_node_id(scope_id)).as_function()
                && func.is_expression()
                && let Some(id) = &func.id
                && let Some(&shadower) = bindings.get(&id.name)
                && shadower != id.symbol_id()
                && constraints.is_mangle_candidate(id.symbol_id(), scoping)
                && slots[shadower.index()] != SLOT_UNASSIGNED
            {
                slots[id.symbol_id().index()] = slots[shadower.index()];
            }
        }

        let total_slots = slot_liveness.len();
        Self { slots, total_slots, eval_reserved_names }
    }

    fn prefer_locals_for_early_slots(
        bindings: &mut [SymbolId],
        scope_id: ScopeId,
        scoping: &Scoping,
    ) {
        const REUSABLE_PREFIX: usize = 4;
        let mut local_count = 0;
        for index in 0..bindings.len() {
            if scoping
                .get_resolved_references(bindings[index])
                .all(|reference| reference.scope_id() == scope_id)
            {
                bindings.swap(local_count, index);
                local_count += 1;
                if local_count == REUSABLE_PREFIX {
                    break;
                }
            }
        }
    }
}

/// Rename constraints for Annex B block functions that were not bound in their var scope (see
/// [`Scoping::annex_b_block_functions`]).
///
/// Renaming must keep each pair's names equal, so an inner symbol shares its binding's slot. The
/// symbol gets that slot when the binding's scope is visited, so that the scopes in between are
/// marked live before they are. If either of the two keeps its name, both do.
struct AnnexBBlockFunctions<'a> {
    /// `(scope of the binding, binding, function)`, sorted by scope.
    functions: ArenaVec<'a, (ScopeId, SymbolId, SymbolId)>,
    /// Symbols that get no slot with the other bindings of their scope: the functions, and the
    /// bindings of functions that keep their names. `None` if there are no functions.
    excluded: Option<BitSet<'a>>,
}

impl<'a> AnnexBBlockFunctions<'a> {
    fn collect(allocator: &'a Allocator, scoping: &Scoping, constraints: &Constraints) -> Self {
        let block_functions = scoping.annex_b_block_functions();
        let mut functions = ArenaVec::with_capacity_in(block_functions.len(), &allocator);
        if block_functions.is_empty() {
            return Self { functions, excluded: None };
        }
        let mut excluded = BitSet::new_in(scoping.symbols_len(), allocator);
        for (&function_id, &binding_id) in block_functions {
            let binding_scope_id = scoping.symbol_scope_id(binding_id);
            functions.push((binding_scope_id, binding_id, function_id));
            excluded.set_bit(function_id.index());
        }
        functions.sort_unstable();

        // Exclusion propagates through chains such as a block function kept by another block
        // function, which is itself kept by a class whose name is preserved. Pairs are oriented
        // from an outer binding to an inner symbol and sorted by the binding's scope, so a reverse
        // pass propagates inner exclusions outwards and a forward pass propagates them inwards.
        let mut kept_names = BitSet::new_in(scoping.symbols_len(), allocator);
        for &(_, binding_id, function_id) in &functions {
            if !constraints.is_mangle_candidate(function_id, scoping) {
                kept_names.set_bit(function_id.index());
            }
            if !constraints.is_mangle_candidate(binding_id, scoping) {
                kept_names.set_bit(binding_id.index());
            }
        }
        for &(_, binding_id, function_id) in functions.iter().rev() {
            if kept_names.has_bit(function_id.index()) {
                kept_names.set_bit(binding_id.index());
            }
        }
        for &(_, binding_id, function_id) in &functions {
            if kept_names.has_bit(binding_id.index()) {
                kept_names.set_bit(function_id.index());
            }
        }
        for symbol_id in kept_names.ones() {
            excluded.set_bit(symbol_id);
        }
        Self { functions, excluded: Some(excluded) }
    }

    #[inline]
    fn is_excluded(&self, symbol_id: SymbolId) -> bool {
        self.excluded.as_ref().is_some_and(|excluded| excluded.has_bit(symbol_id.index()))
    }
}

impl<'a> SlotRanking<'a> {
    /// Phase 3: count references per candidate slot.
    fn tally(allocator: &'a Allocator, scoping: &Scoping, slots: &SlotAssignment) -> Self {
        let mut frequencies = ArenaVec::from_iter_in(
            repeat_with(|| SlotFrequency::new(allocator)).take(slots.total_slots),
            &allocator,
        );

        for (symbol_id, &slot) in slots.slots.iter().enumerate() {
            if slot == SLOT_UNASSIGNED {
                continue;
            }
            let symbol_id = SymbolId::from_usize(symbol_id);
            let index = slot as usize;
            frequencies[index].slot = slot;
            frequencies[index].frequency += scoping.get_resolved_reference_ids(symbol_id).len();
            frequencies[index].symbol_ids.push(symbol_id);
        }

        frequencies.retain(|x| !x.symbol_ids.is_empty());
        Self { frequencies }
    }
}

impl<'a, const CAPACITY: usize> NameTable<'a, CAPACITY> {
    /// Phase 4: produce one short name per slot, in order of increasing length.
    ///
    /// Candidates come from `generate_name(0), generate_name(1), …` (base54: `e, t, n, …, ee,
    /// te, …`); a candidate is *reserved* (skipped) if it would clash with a keyword, a global the
    /// program still references by that name, a kept or eval-visible name, or — at the top level —
    /// an export. So the i-th name is the i-th shortest name nothing else needs.
    fn generate(
        allocator: &'a Allocator,
        scoping: &Scoping,
        constraints: &Constraints,
        ranking: &SlotRanking,
        slots: &SlotAssignment,
        generate_name: impl Fn(u32) -> InlineString<CAPACITY, u8>,
    ) -> Self {
        let root_unresolved_references = scoping.root_unresolved_references();
        let root_bindings = scoping.get_bindings(scoping.root_scope_id());
        let is_reserved = |name: Ident<'_>| {
            oxc_syntax::keyword::is_reserved_keyword(name.as_str())
                || constraints.is_kept_name(name)
                || root_unresolved_references.contains_key(&name)
                || (root_bindings.contains_key(&name)
                    && (!constraints.top_level || constraints.exported_names.contains(&name)))
                // TODO: only skip the names that are kept in the current scope
                || constraints.keep_name_names.contains(&name)
                || slots.eval_reserved_names.contains(&name)
        };

        let count = ranking.frequencies.len();
        let mut names = ArenaVec::with_capacity_in(count, &allocator);
        let mut candidate = 0;
        for _ in 0..count {
            let name = loop {
                let name = generate_name(candidate);
                candidate += 1;
                if !is_reserved(Ident::from(name.as_str())) {
                    break name;
                }
            };
            names.push(name);
        }
        Self { names }
    }

    /// Phase 5: give each slot its name and rewrite every reference to it.
    ///
    /// Names are bucketed by length and, within a bucket, handed out in slot order (usually
    /// declaration order). Symbols declared near each other thus get near-identical names,
    /// which gzip compresses better — the trick is from Closure Compiler's `RenameVars`:
    /// <https://github.com/google/closure-compiler/blob/c383a3a1d2fce33b6c778ef76b5a626e07abca41/src/com/google/javascript/jscomp/RenameVars.java#L475-L483>
    fn apply(
        mut self,
        allocator: &'a Allocator,
        scoping: &mut Scoping,
        mut ranking: SlotRanking,
        import_nodes: Option<&AstNodes>,
    ) {
        let Some(first) = self.names.first() else { return };
        let multiple_lengths = first.len() != self.names.last().unwrap().len();
        let mut remaining = ranking.frequencies.as_mut_slice();
        if multiple_lengths {
            remaining.sort_unstable_by_key(|slot| std::cmp::Reverse(slot.frequency));
        }
        for names in self.names.chunk_by_mut(|left, right| left.len() == right.len()) {
            // Take the N hottest remaining slots to receive the N names of this length...
            let (slots, rest) = remaining.split_at_mut(names.len());
            remaining = rest;
            // ...but hand the names out in slot order, so neighbours get similar names.
            if multiple_lengths {
                slots.sort_unstable_by_key(|slot| slot.slot);
            }

            if let Some(nodes) = import_nodes
                && names[0].len() <= 2
            {
                Self::prefer_import_names(allocator, scoping, nodes, slots, names);
            }

            for (slot, name) in slots.iter().zip(names.iter()) {
                // A slot can be shared by several symbols (cross-scope reuse); rename them all.
                scoping.set_symbol_names(&slot.symbol_ids, Ident::from(name.as_str()));
            }
        }
    }

    fn prefer_import_names(
        allocator: &Allocator,
        scoping: &Scoping,
        nodes: &AstNodes,
        slots: &[SlotFrequency<'_>],
        names: &mut [InlineString<CAPACITY, u8>],
    ) {
        let key = |name: &str| [name.as_bytes()[0], name.as_bytes().get(1).copied().unwrap_or(0)];
        let mut available = None;
        for (index, slot) in slots.iter().enumerate() {
            let Some(&symbol) =
                slot.symbol_ids.iter().find(|&&id| scoping.symbol_flags(id).is_import())
            else {
                continue;
            };
            let AstKind::ImportSpecifier(specifier) =
                nodes.kind(scoping.symbol_declaration(symbol))
            else {
                continue;
            };
            let imported = specifier.imported.name().as_str();
            if imported.len() != names[index].len_usize() {
                continue;
            }
            let positions = available.get_or_insert_with(|| {
                ArenaHashMap::<[u8; 2], usize>::from_iter_in(
                    names.iter().map(|name| key(name.as_str())).zip(0..),
                    allocator,
                )
            });
            let Some(&target) = positions.get(&key(imported)) else { continue };
            if !slot.can_swap_for_import(&slots[target], imported.len()) {
                continue;
            }
            positions.remove(&key(imported));
            if target != index {
                positions.insert(key(names[index].as_str()), target);
                names.swap(index, target);
            }
        }
    }
}

fn collect_module_constraints<'a>(
    program: &Program<'a>,
    allocator: &'a Allocator,
    symbols_len: usize,
) -> (ArenaIdentHashSet<'a>, Option<BitSet<'a>>, bool) {
    let mut exported_symbols = BitSet::new_in(symbols_len, allocator);
    let mut exported_names = ArenaIdentHashSet::new_in(allocator);
    let mut has_short_imports = false;
    for statement in &program.body {
        if let Statement::ImportDeclaration(import) = statement
            && !has_short_imports
            && let Some(specifiers) = &import.specifiers
        {
            has_short_imports = specifiers.iter().any(|specifier| {
                matches!(specifier, ImportDeclarationSpecifier::ImportSpecifier(spec) if spec.imported.name().len() <= 2)
            });
        }
        let Statement::ExportDeclaration(v) = statement else { continue };
        let decl = &v.declaration;
        if let Declaration::VariableDeclaration(decl) = decl {
            // Use `bound_names` rather than `get_binding_identifier`: a destructuring
            // pattern (`export const { find } = x`) exports every bound name, and
            // renaming any of them would rename the export.
            decl.bound_names(&mut |id| {
                exported_names.insert(id.name);
                exported_symbols.set_bit(id.symbol_id().index());
            });
        } else if let Some(id) = decl.id() {
            exported_names.insert(id.name);
            exported_symbols.set_bit(id.symbol_id().index());
        }
    }
    (exported_names, Some(exported_symbols), has_short_imports)
}

fn collect_keep_name_symbols<'alloc>(
    keep_names: MangleOptionsKeepNames,
    allocator: &'alloc Allocator,
    scoping: &'alloc Scoping,
    nodes: &AstNodes,
) -> (ArenaIdentHashSet<'alloc>, Option<BitSet<'alloc>>) {
    if !keep_names.function && !keep_names.class {
        return (ArenaIdentHashSet::new_in(allocator), None);
    }
    let ids = collect_name_symbols(keep_names, allocator, scoping, nodes);
    let names = ArenaIdentHashSet::from_iter_in(
        ids.ones().map(|id| scoping.symbol_ident(SymbolId::from_usize(id))),
        allocator,
    );
    (names, Some(ids))
}

// Maximum length of string is 15 (`slot_4294967295` for `u32::MAX`).
fn debug_name(n: u32) -> InlineString<15, u8> {
    // Using `format!` here allocates a string unnecessarily.
    // But this function is not for use in production, so let's not worry about it.
    // We shouldn't resort to unsafe code, when it's not critical for performance.
    InlineString::from_str(&format!("slot_{n}"))
}
