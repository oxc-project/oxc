use std::{collections::hash_map::Entry, iter, ops::Range};

use keep_names::collect_name_symbols;
use oxc_index::IndexVec;
use oxc_syntax::class::ClassId;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};

pub use base54::base54;
use oxc_allocator::{Allocator, ArenaHashMap, ArenaVec, BitSet, CloneIn};
use oxc_ast::{
    AstKind,
    ast::{Declaration, ImportDeclarationSpecifier, ModuleExportName, Program, Statement},
};
use oxc_data_structures::inline_string::InlineString;
use oxc_ecmascript::BoundNames;
use oxc_semantic::{
    AstNodes, Reference, ScopeId, Scoping, Semantic, SemanticBuilder, Stats, SymbolId,
};
use oxc_span::SourceType;
use oxc_str::{ArenaIdentHashSet, CompactStr, Ident, static_ident};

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
/// Top-level symbols go last, so that functions can start from the first slots.
/// For the example above, each symbol is assigned to the following slots:
/// - slot 0: `top_level_a`, `foo_a`, `bar_a`
/// - slot 1: `top_level_b`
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
    /// - **tally**: count bindings and references per slot.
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
        let (constraints, short_names) =
            Constraints::collect(allocator, scoping, ast_nodes, program, &self.options, CAPACITY);
        // ── Phase 2: assign slots — give bindings that can share a name the same slot. ──
        let slots = SlotAssignment::compute(allocator, scoping, ast_nodes, &constraints);
        // ── Phase 3: tally bindings and references per slot. ──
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
        let match_names = !short_names.is_empty() && !self.options.debug;
        names.apply(allocator, scoping, ranking, match_names.then_some((&short_names, ast_nodes)));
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

fn is_special_name(name: Ident<'_>) -> bool {
    name == static_ident!("arguments")
}

/// Parameters of Node's CommonJS module wrapper. A top-level binding with one of these
/// names in a CommonJS file is the same binding as the parameter.
fn is_commonjs_wrapper_name(name: &str) -> bool {
    matches!(name, "exports" | "require" | "module" | "__filename" | "__dirname")
}

#[derive(Debug, Default, Clone)]
struct SlotFrequency {
    pub slot: Slot,
    pub occurrences: usize,
    pub symbols: Range<usize>,
}

impl SlotFrequency {
    fn can_swap_for_alias(&self, other: &Self, name_len: usize) -> bool {
        const MAX_SHARED_OCCURRENCES: usize = 24;
        if self.symbols.len() == 1 && other.symbols.len() == 1 {
            return true;
        }
        name_len == 1 && self.occurrences.max(other.occurrences) <= MAX_SHARED_OCCURRENCES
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

/// Phase 3 output — occurrence counts in slot order.
struct SlotRanking<'a> {
    frequencies: ArenaVec<'a, SlotFrequency>,
    symbol_ids: ArenaVec<'a, SymbolId>,
}

/// Phase 4 output — the short names to hand out, shortest first.
struct NameTable<'a, const CAPACITY: usize> {
    names: ArenaVec<'a, InlineString<CAPACITY, u8>>,
}

impl<'a> Constraints<'a> {
    /// Phase 1: gather everything the later phases must avoid renaming or shadowing.
    fn collect<'b: 'a>(
        allocator: &'b Allocator,
        scoping: &'a Scoping,
        ast_nodes: &AstNodes,
        program: &'b Program<'b>,
        options: &'a MangleOptions,
        name_capacity: usize,
    ) -> (Self, ShortNames<'b>) {
        let top_level = options.top_level(program.source_type);
        let (exported_names, exported_symbols, short_names) =
            if top_level && program.source_type.is_module() {
                collect_module_constraints(program, allocator, scoping)
            } else {
                (ArenaIdentHashSet::new_in(allocator), None, ShortNames::new_in(allocator))
            };
        let (keep_name_names, keep_name_symbols) = collect_keep_name_symbols(
            options.keep_names,
            allocator,
            scoping,
            ast_nodes,
            name_capacity,
        );
        let mut reserved = ArenaIdentHashSet::from_iter_in(
            options.reserved.iter().map(|name| Ident::from(name.as_str())),
            allocator,
        );
        // A `var` that redeclares a catch parameter prints one name for two bindings (see
        // `Scoping::catch_var_binding`), and a block function in that catch can assign the same
        // name (Annex B.3.3). Keep every binding with that name, as for `options.reserved`.
        reserved.extend(scoping.catch_var_bindings().map(|(catch, _)| scoping.symbol_ident(catch)));
        let constraints = Self {
            top_level,
            reserved,
            exported_names,
            exported_symbols,
            keep_name_names,
            keep_name_symbols,
            is_commonjs: program.source_type.is_commonjs(),
        };
        (constraints, short_names)
    }

    /// Whether a binding with this name must keep it.
    ///
    /// `inline(always)`: called per symbol in `SlotAssignment::compute`'s hot loop — the
    /// empty-`reserved` fast path must compile down to the plain `is_special_name`
    /// check plus one predictable branch.
    #[expect(clippy::inline_always, reason = "hot path")]
    #[inline(always)]
    fn is_kept_name(&self, name: Ident<'_>) -> bool {
        is_special_name(name) || (!self.reserved.is_empty() && self.reserved.contains(&name))
    }

    /// Whether `symbol_id` will receive a mangled name.
    ///
    /// Every symbol assigned a slot is a candidate, so the slot assignment becomes the final
    /// rename set.
    #[expect(clippy::inline_always, reason = "per-symbol slot assignment hot path")]
    #[inline(always)]
    fn is_mangle_candidate(&self, symbol_id: SymbolId, scoping: &Scoping, is_root: bool) -> bool {
        let name = scoping.symbol_ident(symbol_id);
        !(self.is_kept_name(name)
            || (is_root
                && self
                    .exported_symbols
                    .as_ref()
                    .is_some_and(|exports| exports.has_bit(symbol_id.index())))
            || (is_root && self.is_commonjs && is_commonjs_wrapper_name(name.as_str()))
            || self.keep_name_symbols.as_ref().is_some_and(|keep| keep.has_bit(symbol_id.index())))
    }
}

struct SlotLiveness<'a, 's> {
    allocator: &'a Allocator,
    scoping: &'s Scoping,
    ast_nodes: &'s AstNodes<'s>,
    has_redeclarations: bool,
}

impl<'a> SlotLiveness<'a, '_> {
    /// The scopes that mention the binding. Scopes can repeat.
    fn used_scopes(&self, symbol_id: SymbolId) -> impl Iterator<Item = ScopeId> {
        let Self { scoping, ast_nodes, .. } = *self;
        let references = scoping.get_resolved_references(symbol_id).map(Reference::scope_id);
        // `var` is hoisted, so include the scopes where it is declared
        // (for cases like `function foo() { { var x; let y; } }`).
        let declarations = scoping
            .symbol_declarations(symbol_id)
            .map(|node_id| ast_nodes.get_node(node_id).scope_id());
        references.chain(declarations)
    }

    #[expect(clippy::inline_always, reason = "specialize ancestor checks for root slots")]
    #[inline(always)]
    fn mark(
        &self,
        symbol_id: SymbolId,
        live: &mut Option<BitSet<'a>>,
        scope_id: ScopeId,
        catch_body_scope_id: Option<ScopeId>,
        is_ancestor: impl Fn(ScopeId) -> bool,
    ) {
        let Self { allocator, scoping, ast_nodes, has_redeclarations } = *self;
        // `var` is hoisted, so include the scope where it is declared
        // (for cases like `function foo() { { var x; let y; } }`).
        let declared_scope_id =
            ast_nodes.get_node(scoping.symbol_declaration(symbol_id)).scope_id();

        let mut mark_live = move |mut used_scope_id: ScopeId| {
            if used_scope_id == scope_id || is_ancestor(used_scope_id) {
                return;
            }
            let bits = live.get_or_insert_with(|| BitSet::new_in(scoping.scopes_len(), allocator));
            while !bits.has_bit(used_scope_id.index()) {
                bits.set_bit(used_scope_id.index());
                let Some(parent) = scoping.scope_parent_id(used_scope_id) else { break };
                if is_ancestor(parent) {
                    break;
                }
                used_scope_id = parent;
            }
            debug_assert!(
                scoping
                    .scope_ancestors(used_scope_id)
                    .skip(1)
                    .all(|ancestor| bits.has_bit(ancestor.index()) || is_ancestor(ancestor)),
                "Invariant violated: ancestor chain should be fully marked live"
            );
        };

        for reference in scoping.get_resolved_references(symbol_id) {
            mark_live(reference.scope_id());
        }
        if has_redeclarations {
            for redeclaration in scoping.symbol_redeclarations(symbol_id).iter().skip(1) {
                mark_live(ast_nodes.get_node(redeclaration.declaration).scope_id());
            }
        }
        mark_live(declared_scope_id);
        if let Some(body_scope_id) = catch_body_scope_id {
            mark_live(body_scope_id);
        }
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
    /// never have overlapping live ranges, so giving them one name is always safe.
    ///
    /// The top level is left for last, see [`Self::assign_top_level`].
    fn compute(
        allocator: &'a Allocator,
        scoping: &'a Scoping,
        ast_nodes: &AstNodes,
        constraints: &Constraints,
    ) -> Self {
        // Names of bindings in direct-`eval` scopes — collected here, reserved in Phase 4.
        // TODO: eval reservation is conservative — ideally we'd reserve names per-slot.
        let mut eval_reserved_names = ArenaIdentHashSet::new_in(allocator);

        // All symbols with their assigned slots. Keyed by symbol id.
        let mut slots = ArenaVec::from_iter_in(
            iter::repeat_n(SLOT_UNASSIGNED, scoping.symbols_len()),
            &allocator,
        );
        let root = scoping.root_scope_id();
        let liveness = SlotLiveness {
            allocator,
            scoping,
            ast_nodes,
            has_redeclarations: scoping.redeclared_symbols().next().is_some(),
        };
        let mut max_nested_bindings = 0;
        let mut ancestor_of =
            ArenaVec::from_iter_in(iter::repeat_n(None, scoping.scopes_len()), &allocator);
        for (scope_id, bindings) in scoping.iter_bindings().skip(1) {
            if bindings.is_empty() {
                continue;
            }
            max_nested_bindings = max_nested_bindings.max(bindings.len());
            for ancestor in scoping.scope_ancestors(scope_id).skip(1) {
                if ancestor_of[ancestor.index()].is_some() {
                    break;
                }
                ancestor_of[ancestor.index()] = Some(ancestor);
            }
        }
        let root_bindings =
            if constraints.top_level { scoping.get_bindings(root).len() } else { 0 };
        let max_bindings = root_bindings.max(max_nested_bindings);
        // The top level chooses after everything inside it. Functions can then start from the first
        // slots, whichever imports they use: `(x) => show(x)` and `(x) => hide(x)` get the same
        // parameter name, which gzip compresses better.
        let mut top_level_bindings = ArenaVec::new_in(&allocator);
        let mut tmp_bindings = ArenaVec::with_capacity_in(max_bindings, &allocator);
        let mut slot_liveness =
            ArenaVec::<Option<BitSet>>::with_capacity_in(max_nested_bindings, &allocator);

        // Walk down the scope tree and assign a slot number for each symbol. Doing it as a scope
        // walk (rather than a flat symbol loop) generates better code.
        for (scope_id, bindings) in scoping.iter_bindings() {
            let is_root = scope_id == root;
            if bindings.is_empty() || (is_root && !constraints.top_level) {
                continue;
            }
            // Scopes with direct eval: collect binding names as reserved (they can be
            // accessed by eval at runtime) and skip slot assignment (keep original names).
            let flags = scoping.scope_flags(scope_id);
            if flags.contains_direct_eval() {
                for (name, _) in bindings {
                    eval_reserved_names.insert(*name);
                }
                continue;
            }

            // Sort `bindings` in declaration order.
            tmp_bindings.clear();
            tmp_bindings.extend(
                bindings
                    .values()
                    .copied()
                    .filter(|&binding| constraints.is_mangle_candidate(binding, scoping, is_root)),
            );
            if tmp_bindings.is_empty() {
                continue;
            }
            tmp_bindings.sort_unstable();

            if is_root {
                top_level_bindings = tmp_bindings;
                tmp_bindings = ArenaVec::with_capacity_in(max_nested_bindings, &allocator);
                continue;
            }

            if tmp_bindings.len() > base54::FIRST_BASE && slot_liveness.len() < base54::FIRST_BASE {
                Self::prefer_locals_for_early_slots(&mut tmp_bindings, scope_id, scoping);
            }

            let mark_descendants = ancestor_of[scope_id.index()].is_some();
            if mark_descendants {
                for ancestor_id in scoping.scope_ancestors(scope_id) {
                    ancestor_of[ancestor_id.index()] = Some(scope_id);
                }
            }

            // Catch parameters are bound in the catch clause scope, but a lexical declaration
            // directly in the catch body must not take a parameter's name
            // (`catch (e) { let e }` is a SyntaxError), even when the parameter is never
            // referenced in the body. Treat every parameter as live in the body scope.
            let catch_body_scope_id = if flags.is_catch_clause()
                && let AstKind::CatchClause(clause) = ast_nodes.kind(scoping.get_node_id(scope_id))
            {
                Some(clause.body.scope_id())
            } else {
                None
            };

            let ancestors = ancestor_of.as_slice();
            let mut next_slot = 0;
            for &symbol_id in &tmp_bindings {
                debug_assert_eq!(scoping.symbol_scope_id(symbol_id), scope_id);
                let live = loop {
                    let live = if next_slot < slot_liveness.len() {
                        &mut slot_liveness[next_slot]
                    } else {
                        break slot_liveness.push_mut(None);
                    };
                    if live.as_ref().is_none_or(|bits| !bits.has_bit(scope_id.index())) {
                        break live;
                    }
                    next_slot += 1;
                };
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "at most one slot per SymbolId"
                )]
                let assigned_slot = next_slot as Slot;
                slots[symbol_id.index()] = assigned_slot;
                if mark_descendants {
                    let is_ancestor = |used: ScopeId| ancestors[used.index()] == Some(scope_id);
                    liveness.mark(symbol_id, live, scope_id, catch_body_scope_id, is_ancestor);
                }
                next_slot += 1;
            }

            // Repair an orphaned named-fn-expr name: a same-named body declaration
            // (`var foo`, parameter `foo`) overwrites the fn-expr's binding-map entry,
            // so the fn-expr symbol never appears in `bindings` and the main pass leaves
            // its slot at `SLOT_UNASSIGNED`. Copy the shadower's slot so both render with
            // the same mangled name — safe because every body reference resolves to the
            // shadower, not the orphan. Only function expressions can host this orphaning;
            // a function declaration's name lives in the parent scope and is unaffected.
            if flags.is_function()
                && let Some(func) = ast_nodes.kind(scoping.get_node_id(scope_id)).as_function()
                && func.is_expression()
                && let Some(id) = &func.id
                && let Some(&shadower) = bindings.get(&id.name)
                && shadower != id.symbol_id()
                && constraints.is_mangle_candidate(id.symbol_id(), scoping, false)
                && slots[shadower.index()] != SLOT_UNASSIGNED
            {
                slots[id.symbol_id().index()] = slots[shadower.index()];
            }
        }

        let mut assignment = Self { slots, total_slots: slot_liveness.len(), eval_reserved_names };
        assignment.assign_top_level(&liveness, &top_level_bindings);
        assignment
    }

    /// Give each top-level binding the first slot that is free in every function using it. All
    /// other bindings must have their slots already.
    ///
    /// `bindings` must be in declaration order.
    #[expect(clippy::cast_possible_truncation, reason = "at most one slot per SymbolId")]
    fn assign_top_level(&mut self, liveness: &SlotLiveness<'a, '_>, bindings: &[SymbolId]) {
        if bindings.is_empty() {
            return;
        }

        // Without slots from functions, there is nothing to share.
        if self.total_slots > 0 {
            let SlotLiveness { allocator, scoping, .. } = *liveness;

            // The most referenced bindings choose first. The first slots are shared with the most
            // other bindings, so they are the most likely to get short names.
            let busyness_rank = |&symbol_id: &SymbolId| {
                let n_references = scoping.get_resolved_reference_ids(symbol_id).len();
                (std::cmp::Reverse(n_references), symbol_id)
            };
            let mut busy = ArenaVec::from_iter_in(bindings.iter().map(busyness_rank), &allocator);
            if busy.len() > base54::FIRST_BASE {
                busy.select_nth_unstable(base54::FIRST_BASE);
                busy.truncate(base54::FIRST_BASE);
            }
            busy.sort_unstable();

            // No two bindings share a rank, so the others are exactly those that rank after the last
            // busy one. Leaving them in declaration order skips sorting them, and compresses slightly
            // better in larger files, because neighbours get similar names (`ee`, `te`, `ne`).
            let last_busy = *busy.last().expect("`bindings` is not empty");
            let others = bindings.iter().filter(|symbol_id| busyness_rank(symbol_id) > last_busy);

            let mut taken = BitSet::new_in(self.total_slots, allocator);
            // `taken`, and the slots that the current binding has to avoid.
            let mut unavailable = BitSet::new_in(self.total_slots, allocator);
            // The slots to avoid for a binding used in each scope, indexed by `ScopeId`. A scope
            // stays `None` until `shadowing_slots` first needs it, as most files only need some.
            let mut scope_slots_cache =
                ArenaVec::from_iter_in(iter::repeat_n(None, scoping.scopes_len()), &allocator);

            for &symbol_id in busy.iter().map(|(_, symbol_id)| symbol_id).chain(others) {
                let mut free_slot = taken.first_zero();
                if free_slot.is_none() {
                    // Nothing is left to share, so the remaining bindings all need a new slot.
                    break;
                }

                unavailable.clear();
                unavailable.union(&taken);
                for scope_id in liveness.used_scopes(symbol_id) {
                    unavailable.union(self.shadowing_slots(
                        liveness,
                        scope_id,
                        &mut scope_slots_cache,
                    ));
                    free_slot = unavailable.first_zero();
                    if free_slot.is_none() {
                        break;
                    }
                }

                if let Some(slot) = free_slot {
                    taken.set_bit(slot);
                    self.slots[symbol_id.index()] = slot as Slot;
                }
            }
        }

        // Add a slot for each binding that found none, in declaration order as well.
        for &symbol_id in bindings {
            let slot = &mut self.slots[symbol_id.index()];
            if *slot == SLOT_UNASSIGNED {
                *slot = self.total_slots as Slot;
                self.total_slots += 1;
            }
        }
    }

    /// The slots that a top-level binding used in this scope must avoid: those of the bindings in
    /// the scope and in its ancestors below the root.
    ///
    /// For `k` in `const k = 1; (a) => (b) => b + k`, those are the slots of `b` and `a`. `a`
    /// counts although its function does not mention `k`: it would still hide `k` from `b + k`.
    ///
    /// Many top-level bindings are used in the same scopes, so `cache` keeps the set of each scope.
    fn shadowing_slots(
        &self,
        liveness: &SlotLiveness<'a, '_>,
        scope_id: ScopeId,
        cache: &mut [Option<&'a BitSet<'a>>],
    ) -> &'a BitSet<'a> {
        if let Some(cached) = cache[scope_id.index()] {
            return cached;
        }

        let SlotLiveness { allocator, scoping, .. } = *liveness;
        let slots = if let Some(parent_id) = scoping.scope_parent_id(scope_id) {
            let parent_slots = self.shadowing_slots(liveness, parent_id, cache);
            let bindings = scoping.get_bindings(scope_id);
            if bindings.is_empty() {
                parent_slots
            } else {
                let mut slots = parent_slots.clone_in(allocator);
                for symbol_id in bindings.values() {
                    let slot = self.slots[symbol_id.index()];
                    if slot != SLOT_UNASSIGNED {
                        slots.set_bit(slot as usize);
                    }
                }
                allocator.alloc(slots)
            }
        } else {
            allocator.alloc(BitSet::new_in(self.total_slots, allocator))
        };
        cache[scope_id.index()] = Some(slots);
        slots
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

impl<'a> SlotRanking<'a> {
    /// Phase 3: count bindings and references per candidate slot.
    fn tally(allocator: &'a Allocator, scoping: &Scoping, slots: &SlotAssignment) -> Self {
        let mut frequencies = ArenaVec::from_iter_in(
            iter::repeat_n(SlotFrequency::default(), slots.total_slots),
            &allocator,
        );

        for (&slot, references) in slots.slots.iter().zip(scoping.resolved_references()) {
            if slot == SLOT_UNASSIGNED {
                continue;
            }
            let entry = &mut frequencies[slot as usize];
            entry.slot = slot;
            entry.occurrences += references.len() + 1;
            entry.symbols.end += 1;
        }

        let mut offset = 0;
        for entry in &mut frequencies {
            let count = entry.symbols.end;
            entry.symbols = offset..offset;
            offset += count;
        }
        let mut symbol_ids =
            ArenaVec::from_iter_in(iter::repeat_n(SymbolId::from_usize(0), offset), &allocator);
        for (index, &slot) in slots.slots.iter().enumerate() {
            if slot != SLOT_UNASSIGNED {
                let entry = &mut frequencies[slot as usize];
                symbol_ids[entry.symbols.end] = SymbolId::from_usize(index);
                entry.symbols.end += 1;
            }
        }
        frequencies.retain(|entry| !entry.symbols.is_empty());
        Self { frequencies, symbol_ids }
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
            let contains = |set: &ArenaIdentHashSet<'_>| !set.is_empty() && set.contains(&name);
            oxc_syntax::keyword::is_reserved_keyword(name.as_str())
                || constraints.is_kept_name(name)
                || (!root_unresolved_references.is_empty() && root_unresolved_references.contains_key(&name))
                || ((!constraints.top_level || contains(&constraints.exported_names))
                    && root_bindings.contains_key(&name))
                // TODO: only skip the names that are kept in the current scope
                || contains(&constraints.keep_name_names)
                || contains(&slots.eval_reserved_names)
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
        short_names: Option<(&ShortNames, &AstNodes)>,
    ) {
        let Some(first) = self.names.first() else { return };
        let multiple_lengths = first.len() != self.names.last().unwrap().len();
        let mut remaining = ranking.frequencies.as_mut_slice();
        if multiple_lengths {
            remaining.sort_unstable_by_key(|slot| std::cmp::Reverse(slot.occurrences));
        }
        for names in self.names.chunk_by_mut(|left, right| left.len() == right.len()) {
            // Take the N hottest remaining slots to receive the N names of this length...
            let (slots, rest) = remaining.split_at_mut(names.len());
            remaining = rest;
            // ...but hand the names out in slot order, so neighbours get similar names.
            if multiple_lengths {
                slots.sort_unstable_by_key(|slot| slot.slot);
            }

            if let Some((preferred, nodes)) = short_names
                && names[0].len() <= 2
            {
                Self::prefer_module_names(
                    allocator,
                    preferred,
                    scoping,
                    nodes,
                    slots,
                    &ranking.symbol_ids,
                    names,
                );
            }

            for (slot, name) in slots.iter().zip(names.iter()) {
                // A slot can be shared by several symbols (cross-scope reuse); rename them all.
                scoping.set_symbol_names(
                    &ranking.symbol_ids[slot.symbols.clone()],
                    Ident::from(name.as_str()),
                );
            }
        }
    }

    fn prefer_module_names(
        allocator: &Allocator,
        preferred: &ShortNames,
        scoping: &Scoping,
        nodes: &AstNodes,
        slots: &[SlotFrequency],
        symbol_ids: &[SymbolId],
        names: &mut [InlineString<CAPACITY, u8>],
    ) {
        let mut available = None;
        for (index, slot) in slots.iter().enumerate() {
            let Some((symbol, preference)) = symbol_ids[slot.symbols.clone()]
                .iter()
                .find_map(|&id| preferred.get(&id).map(|preference| (id, preference)))
            else {
                continue;
            };
            let current = short_key(names[index].as_str());
            if !preference.multiple && (preference.first[1] == 0) != (current[1] == 0) {
                continue;
            }
            let positions = available.get_or_insert_with(|| {
                ArenaHashMap::<[u8; 2], usize>::from_iter_in(
                    names.iter().map(|name| short_key(name.as_str())).zip(0..),
                    allocator,
                )
            });
            let mut alias = preference.first;
            // Prefer the current name over a swap when several aliases are available.
            if preference.multiple && alias != current {
                for reference in scoping.get_resolved_references(symbol) {
                    let AstKind::ExportSpecifier(spec) = nodes.parent_kind(reference.node_id())
                    else {
                        continue;
                    };
                    let Some(key) = short_alias(spec.exported.name().as_str()) else { continue };
                    if key == current {
                        alias = key;
                        break;
                    }
                    if !positions.contains_key(&alias) && positions.contains_key(&key) {
                        alias = key;
                    }
                }
            }
            let Some(&target) = positions.get(&alias) else { continue };
            if !slot.can_swap_for_alias(&slots[target], names[index].len_usize()) {
                continue;
            }
            positions.remove(&alias);
            if target != index {
                positions.insert(current, target);
                names.swap(index, target);
            }
        }
    }
}

// Matching a local binding to its public spelling lets codegen omit the alias.
type ShortNames<'a> = ArenaHashMap<'a, SymbolId, AliasPreference>;

struct AliasPreference {
    first: [u8; 2],
    multiple: bool,
}

fn short_key(name: &str) -> [u8; 2] {
    [name.as_bytes()[0], name.as_bytes().get(1).copied().unwrap_or(0)]
}

fn short_alias(name: &str) -> Option<[u8; 2]> {
    // A non-binding export name must not displace a later usable alias.
    (name.len() <= 2
        && name.is_ascii()
        && oxc_syntax::identifier::is_identifier_name(name)
        && !oxc_syntax::keyword::is_reserved_keyword(name))
    .then(|| short_key(name))
}

fn collect_module_constraints<'a>(
    program: &'a Program<'a>,
    allocator: &'a Allocator,
    scoping: &Scoping,
) -> (ArenaIdentHashSet<'a>, Option<BitSet<'a>>, ShortNames<'a>) {
    let mut exported_symbols = BitSet::new_in(scoping.symbols_len(), allocator);
    let mut exported_names = ArenaIdentHashSet::new_in(allocator);
    let mut short_names = ShortNames::new_in(allocator);
    for statement in &program.body {
        if let Statement::ImportDeclaration(import) = statement
            && let Some(specifiers) = &import.specifiers
        {
            for spec in specifiers {
                if let ImportDeclarationSpecifier::ImportSpecifier(spec) = spec
                    && let Some(name) = short_alias(spec.imported.name().as_str())
                {
                    let preference = short_names
                        .entry(spec.local.symbol_id())
                        .or_insert(AliasPreference { first: name, multiple: false });
                    preference.multiple |= preference.first != name;
                    preference.first = name;
                }
            }
        } else if let Statement::ExportNamedDeclaration(export) = statement {
            for spec in &export.specifiers {
                if let ModuleExportName::IdentifierReference(local) = &spec.local
                    && let Some(name) = short_alias(spec.exported.name().as_str())
                    && let Some(symbol) = scoping.get_reference(local.reference_id()).symbol_id()
                {
                    let preference = short_names
                        .entry(symbol)
                        .or_insert(AliasPreference { first: name, multiple: false });
                    preference.multiple |= preference.first != name;
                }
            }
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
    (exported_names, Some(exported_symbols), short_names)
}

fn collect_keep_name_symbols<'alloc>(
    keep_names: MangleOptionsKeepNames,
    allocator: &'alloc Allocator,
    scoping: &'alloc Scoping,
    nodes: &AstNodes,
    name_capacity: usize,
) -> (ArenaIdentHashSet<'alloc>, Option<BitSet<'alloc>>) {
    if !keep_names.function && !keep_names.class {
        return (ArenaIdentHashSet::new_in(allocator), None);
    }
    let ids = collect_name_symbols(keep_names, allocator, scoping, nodes);
    let names = ArenaIdentHashSet::from_iter_in(
        ids.ones()
            .map(|id| scoping.symbol_ident(SymbolId::from_usize(id)))
            .filter(|name| name.len() <= name_capacity),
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
