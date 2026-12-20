use std::hash::{Hash, Hasher};
use std::sync::OnceLock;

use oxc_allocator::Allocator;
use oxc_ast::AstKind;
use oxc_ast::ast::{
    ArrayPatternElement, BindingIdentifier, BindingPattern, IdentifierReference, ImportDeclaration,
};
use oxc_semantic::{AstNodes, NodeId, Scoping, Semantic};
use oxc_span::{GetSpan, Span};
use oxc_str::{Ident, Str};
use oxc_syntax::scope::ScopeFlags;
use oxc_syntax::symbol::SymbolFlags;
use rustc_hash::FxHasher;
use smallvec::SmallVec;

pub use oxc_syntax::reference::ReferenceId;
pub use oxc_syntax::scope::ScopeId;
pub use oxc_syntax::symbol::SymbolId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeKind {
    Program,
    Function,
    Block,
    For,
    Class,
    Switch,
    Catch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingKind {
    Var,
    Let,
    Const,
    Param,
    /// Import bindings (import declarations).
    Module,
    /// Function declarations (hoisted).
    Hoisted,
    /// Other local bindings (class declarations, etc.).
    Local,
    /// Binding kind not recognized by the serializer.
    Unknown,
}

/// The kind of a binding's declaration AST node, using Babel's node type
/// names. Interfaces and other unlisted declarations are `Unknown`, matching
/// the old string conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclKind {
    BindingIdentifier,
    VariableDeclarator,
    FunctionDeclaration,
    FunctionExpression,
    ClassDeclaration,
    ClassExpression,
    FormalParameter,
    ImportSpecifier,
    ImportDefaultSpecifier,
    ImportNamespaceSpecifier,
    CatchClause,
    TSTypeAliasDeclaration,
    TSEnumDeclaration,
    TSModuleDeclaration,
    Unknown,
}

impl DeclKind {
    /// The Babel-style node type name; appears verbatim in diagnostics.
    pub fn as_str(self) -> &'static str {
        match self {
            DeclKind::BindingIdentifier => "BindingIdentifier",
            DeclKind::VariableDeclarator => "VariableDeclarator",
            DeclKind::FunctionDeclaration => "FunctionDeclaration",
            DeclKind::FunctionExpression => "FunctionExpression",
            DeclKind::ClassDeclaration => "ClassDeclaration",
            DeclKind::ClassExpression => "ClassExpression",
            DeclKind::FormalParameter => "FormalParameter",
            DeclKind::ImportSpecifier => "ImportSpecifier",
            DeclKind::ImportDefaultSpecifier => "ImportDefaultSpecifier",
            DeclKind::ImportNamespaceSpecifier => "ImportNamespaceSpecifier",
            DeclKind::CatchClause => "CatchClause",
            DeclKind::TSTypeAliasDeclaration => "TSTypeAliasDeclaration",
            DeclKind::TSEnumDeclaration => "TSEnumDeclaration",
            DeclKind::TSModuleDeclaration => "TSModuleDeclaration",
            DeclKind::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImportBindingData<'a> {
    /// The module specifier string (e.g., "react" in `import {useState} from 'react'`).
    pub source: Str<'a>,
    pub kind: ImportBindingKind,
    /// For named imports: the imported name (e.g., "bar" in `import {bar as baz} from 'foo'`).
    /// None for default and namespace imports.
    pub imported: Option<Ident<'a>>,
}

#[derive(Debug, Clone)]
pub enum ImportBindingKind {
    Default,
    Named,
    Namespace,
}

/// Flat 2-Vec CSR adjacency table mapping each `ScopeId` to its direct child scopes.
///
/// Using an explicit child table rather than contiguous DFS `[enter..exit]` `ScopeId`
/// ranges is required for soundness because parameter decorators temporarily jump
/// `current_scope_id` back to the parent scope (`oxc_semantic/src/builder.rs`),
/// making subtree `ScopeId`s non-contiguous.
struct ScopeChildren {
    offsets: Vec<u32>,
    children: Vec<ScopeId>,
}

impl ScopeChildren {
    fn build(scoping: &Scoping) -> Self {
        let len = scoping.scopes_len();
        let mut counts = vec![0u32; len];
        let mut total = 0u32;
        for scope_id in scoping.scope_descendants_from_root() {
            if let Some(parent) = scoping.scope_parent_id(scope_id) {
                counts[parent.index()] += 1;
                total += 1;
            }
        }
        let mut offsets = Vec::with_capacity(len + 1);
        let mut acc = 0u32;
        for &c in &counts {
            offsets.push(acc);
            acc += c;
        }
        offsets.push(acc);
        debug_assert_eq!(acc, total);

        let mut cursor = offsets[..len].to_vec();
        let mut children = vec![ScopeId::new(0); total as usize];
        for scope_id in scoping.scope_descendants_from_root() {
            if let Some(parent) = scoping.scope_parent_id(scope_id) {
                let p = parent.index();
                let slot = cursor[p] as usize;
                children[slot] = scope_id;
                cursor[p] += 1;
            }
        }
        Self { offsets, children }
    }

    #[inline]
    fn direct_children(&self, scope_id: ScopeId) -> &[ScopeId] {
        let idx = scope_id.index();
        if idx + 1 >= self.offsets.len() {
            return &[];
        }
        let start = self.offsets[idx] as usize;
        let end = self.offsets[idx + 1] as usize;
        &self.children[start..end]
    }
}

/// Lifetime-free open-addressed hash table over `Scoping`'s symbol names.
/// Keeps `ScopeResolver<'s>` covariant in `'s` and `Send + Sync` with zero
/// string copies into any arena.
struct SymbolNameIndex {
    slots: Vec<u32>,
    mask: usize,
}

impl SymbolNameIndex {
    const EMPTY: u32 = u32::MAX;

    #[inline]
    fn hash_str(s: &str) -> usize {
        let mut hasher = FxHasher::default();
        s.hash(&mut hasher);
        hasher.finish() as usize
    }

    fn build(scoping: &Scoping) -> Self {
        let count = scoping.symbols_len();
        if count == 0 {
            return Self { slots: Vec::new(), mask: 0 };
        }
        let cap = count.saturating_mul(2).next_power_of_two().max(8);
        let mask = cap - 1;
        let mut slots = vec![Self::EMPTY; cap];
        for symbol_id in scoping.symbol_ids() {
            let name = scoping.symbol_name(symbol_id);
            let mut pos = Self::hash_str(name) & mask;
            loop {
                let cur = slots[pos];
                if cur == Self::EMPTY {
                    slots[pos] = symbol_id.index() as u32;
                    break;
                }
                if scoping.symbol_name(SymbolId::new(cur as usize)) == name {
                    break;
                }
                pos = (pos + 1) & mask;
            }
        }
        Self { slots, mask }
    }

    #[inline]
    fn contains(&self, scoping: &Scoping, name: &str) -> bool {
        if self.slots.is_empty() {
            return false;
        }
        let mut pos = Self::hash_str(name) & self.mask;
        loop {
            let cur = self.slots[pos];
            if cur == Self::EMPTY {
                return false;
            }
            if scoping.symbol_name(SymbolId::new(cur as usize)) == name {
                return true;
            }
            pos = (pos + 1) & self.mask;
        }
    }
}

/// Read-through view over `Semantic`, replacing the old materialized
/// `ScopeInfo` copy. Scope and symbol identity comes from the semantic ID
/// cells on the AST (`scope_id`/`symbol_id`/`reference_id`); everything else
/// is derived from `Scoping` lazily on demand.
pub struct ScopeResolver<'s> {
    scoping: &'s Scoping,
    nodes: &'s AstNodes<'s>,
    /// Non-empty lexical scope ranges sorted by effective source start and then depth.
    /// Built lazily on the first `find_binding_at_position` call.
    scopes_by_start: OnceLock<Vec<(u32, u32, usize, ScopeId)>>,
    /// Flat 2-Vec CSR of direct child scopes, built lazily on first subtree query.
    child_scopes: OnceLock<ScopeChildren>,
    /// Open-addressed symbol-name lookup table, built lazily on first UID collision query.
    symbol_name_index: OnceLock<SymbolNameIndex>,
}

impl<'s> ScopeResolver<'s> {
    pub fn new<'ast>(semantic: &'s Semantic<'ast>) -> Self {
        let scoping = semantic.scoping();
        // `AstNodes` is covariant in its lifetime; shrink the AST references to
        // the `Semantic` borrow so the resolver needs no third lifetime.
        let nodes: &'s AstNodes<'s> = semantic.nodes();

        Self {
            scoping,
            nodes,
            scopes_by_start: OnceLock::new(),
            child_scopes: OnceLock::new(),
            symbol_name_index: OnceLock::new(),
        }
    }

    fn scopes_by_start(&self) -> &[(u32, u32, usize, ScopeId)] {
        self.scopes_by_start.get_or_init(|| {
            let scoping = self.scoping;
            let nodes = self.nodes;
            let mut scope_depths = vec![0usize; scoping.scopes_len()];
            let mut ranges = Vec::with_capacity(scoping.scopes_len());
            for scope_id in scoping.scope_descendants_from_root() {
                let depth = scoping
                    .scope_parent_id(scope_id)
                    .map_or(0, |parent| scope_depths[parent.index()] + 1);
                if scope_depths.len() <= scope_id.index() {
                    scope_depths.resize(scope_id.index() + 1, 0);
                }
                scope_depths[scope_id.index()] = depth;

                let node = nodes.get_node(scoping.get_node_id(scope_id));
                let span = node.kind().span();
                let scope_start = match node.kind() {
                    AstKind::SwitchStatement(stmt) => stmt.discriminant.span().end,
                    _ => span.start,
                };
                if span.end > scope_start {
                    ranges.push((scope_start, span.end, depth, scope_id));
                }
            }
            ranges.sort_unstable_by(|a, b| {
                a.0.cmp(&b.0)
                    .then(a.2.cmp(&b.2))
                    // Prefer the narrower range when starts and depths match.
                    .then(b.1.cmp(&a.1))
                    .then(a.3.index().cmp(&b.3.index()))
            });
            ranges
        })
    }

    fn child_scopes(&self) -> &ScopeChildren {
        self.child_scopes.get_or_init(|| ScopeChildren::build(self.scoping))
    }

    /// Check whether any binding in the program has `name`, building a reusable
    /// O(1) lookup index on first call.
    #[inline]
    pub fn has_symbol_name(&self, name: &str) -> bool {
        let index = self.symbol_name_index.get_or_init(|| SymbolNameIndex::build(self.scoping));
        index.contains(self.scoping, name)
    }

    /// Zero-allocation one-shot check for whether any binding in the program has `name`.
    /// Prefer this over [`Self::has_symbol_name`] when checking a single name once per file
    /// (such as reserving `_c`).
    #[inline]
    pub fn has_symbol_name_one_shot(&self, name: &str) -> bool {
        if let Some(index) = self.symbol_name_index.get() {
            return index.contains(self.scoping, name);
        }
        self.scoping.symbol_ids().any(|id| self.scoping.symbol_name(id) == name)
    }

    fn scoping(&self) -> &'s Scoping {
        self.scoping
    }

    /// Resolve an identifier reference to the symbol it refers to.
    /// `None` means global/unresolved.
    pub fn resolve_reference(&self, ident: &IdentifierReference) -> Option<SymbolId> {
        self.scoping().get_reference(ident.reference_id.get()?).symbol_id()
    }

    /// Resolve a binding identifier to its symbol, but only when this
    /// identifier is the symbol's original declaration site. Redeclarations
    /// (`function x() {} function x() {}`) return `None`, so callers fall back
    /// to name-based resolution — matching the old position-map behavior where
    /// only the first declaration's position was mapped.
    pub fn resolve_binding_identifier(&self, ident: &BindingIdentifier) -> Option<SymbolId> {
        let symbol_id = ident.symbol_id.get()?;
        self.declaration_ident(symbol_id)
            .is_some_and(|decl| std::ptr::eq(decl, ident))
            .then_some(symbol_id)
    }

    /// All symbols in the program, in symbol-table order.
    pub fn symbols(&self) -> impl Iterator<Item = SymbolId> + '_ {
        self.scoping().symbol_ids()
    }

    pub fn symbol_name(&self, symbol_id: SymbolId) -> &'s str {
        self.scoping().symbol_name(symbol_id)
    }

    pub fn symbol_span(&self, symbol_id: SymbolId) -> Span {
        self.scoping().symbol_span(symbol_id)
    }

    /// The symbol's name as an arena-lifetime `Ident`, copied into `allocator`.
    /// The name in `Scoping` lives in the `Semantic` borrow, not the arena, so
    /// a copy decouples the compiled output from that borrow.
    pub fn symbol_ident_in<'a>(&self, symbol_id: SymbolId, allocator: &'a Allocator) -> Ident<'a> {
        Ident::from_str_in(self.symbol_name(symbol_id), &allocator)
    }

    /// The scope a symbol is declared in.
    ///
    /// A symbol whose binding-map entry was overwritten by a same-name shadow
    /// (e.g. the function-expression name in `(function n(n) {})`) was invisible
    /// to the old scope conversion, which left its scope at the program-scope
    /// placeholder; consumers classify such symbols as module-level. Preserved.
    pub fn symbol_scope(&self, symbol_id: SymbolId) -> ScopeId {
        let scoping = self.scoping();
        let scope_id = scoping.symbol_scope_id(symbol_id);
        if scoping.get_binding(scope_id, scoping.symbol_name(symbol_id).into()) == Some(symbol_id) {
            scope_id
        } else {
            scoping.root_scope_id()
        }
    }

    /// Ambient bindings describe external values, not runtime local declarations.
    pub fn is_ambient_binding(&self, symbol_id: SymbolId) -> bool {
        self.scoping().symbol_flags(symbol_id).is_ambient()
    }

    /// Map the symbol's flags and declaration node to a Babel-style binding kind.
    pub fn binding_kind(&self, symbol_id: SymbolId) -> BindingKind {
        let flags = self.scoping().symbol_flags(symbol_id);
        if flags.contains(SymbolFlags::Import) {
            return BindingKind::Module;
        }

        // Check the declaration node first — FormalParameter and CatchParameter
        // need to be detected before the FunctionScopedVariable flag check, because
        // OXC marks function parameters and catch parameters with FunctionScopedVariable.
        let decl_node = self.nodes.get_node(self.scoping.symbol_declaration(symbol_id));
        match decl_node.kind() {
            AstKind::FormalParameter(_) => return BindingKind::Param,
            AstKind::FormalParameterRest(_) => return BindingKind::Param,
            AstKind::CatchParameter(_) => return BindingKind::Let,
            AstKind::TSTypeAliasDeclaration(_) => return BindingKind::Local,
            AstKind::TSEnumDeclaration(_) => return BindingKind::Local,
            AstKind::TSNamespaceDeclaration(_) => return BindingKind::Local,
            AstKind::Function(_) => {
                if flags.contains(SymbolFlags::Function) {
                    return BindingKind::Hoisted;
                }
                return BindingKind::Local;
            }
            AstKind::Class(_) => return BindingKind::Local,
            _ => {}
        }

        if flags.contains(SymbolFlags::FunctionScopedVariable) {
            return BindingKind::Var;
        }

        if flags.contains(SymbolFlags::BlockScopedVariable) {
            if flags.contains(SymbolFlags::ConstVariable) {
                return BindingKind::Const;
            }
            return BindingKind::Let;
        }

        if flags.contains(SymbolFlags::Function) {
            BindingKind::Hoisted
        } else if flags.contains(SymbolFlags::Class) {
            BindingKind::Local
        } else {
            BindingKind::Unknown
        }
    }

    /// Whether a symbol is a type-only binding — a type parameter, interface,
    /// or a pure type alias / type-only import.
    ///
    /// Babel never registers these in `scope.bindings`, so its BuildHIR hoisting
    /// analysis can never see them: `stmt.scope.getBinding(name)` returns `null`
    /// for a type name, so the "referenced before declaration" check bails out
    /// early and the identifier is never hoisted. OXC's semantic model *does*
    /// give type parameters and interfaces a symbol, which lands them in the
    /// hoistable set with an unclassifiable declaration kind and makes every
    /// pure-type-position reference inside a nested function look like a
    /// referenced-before-declared use — over-bailing whole generic functions
    /// that Babel compiles. Excluding type-only symbols mirrors Babel's binding
    /// table exactly.
    ///
    /// Symbols that are *also* values (a `class`, an `enum`, a value module, or
    /// an `interface`/`class` merged declaration) are not type-only and remain
    /// hoistable, matching Babel, which does register those.
    pub fn is_type_only_binding(&self, symbol_id: SymbolId) -> bool {
        let flags = self.scoping().symbol_flags(symbol_id);
        flags.is_type() && !flags.is_value()
    }

    /// The kind of the symbol's declaration AST node.
    pub fn decl_kind(&self, symbol_id: SymbolId) -> DeclKind {
        match self.nodes.get_node(self.scoping.symbol_declaration(symbol_id)).kind() {
            AstKind::BindingIdentifier(_) => DeclKind::BindingIdentifier,
            AstKind::VariableDeclarator(_) => DeclKind::VariableDeclarator,
            AstKind::Function(f) => {
                if f.is_declaration() {
                    DeclKind::FunctionDeclaration
                } else {
                    DeclKind::FunctionExpression
                }
            }
            AstKind::Class(c) => {
                if c.is_declaration() {
                    DeclKind::ClassDeclaration
                } else {
                    DeclKind::ClassExpression
                }
            }
            AstKind::FormalParameter(_) | AstKind::FormalParameterRest(_) => {
                DeclKind::FormalParameter
            }
            AstKind::ImportSpecifier(_) => DeclKind::ImportSpecifier,
            AstKind::ImportDefaultSpecifier(_) => DeclKind::ImportDefaultSpecifier,
            AstKind::ImportNamespaceSpecifier(_) => DeclKind::ImportNamespaceSpecifier,
            AstKind::CatchClause(_) | AstKind::CatchParameter(_) => DeclKind::CatchClause,
            AstKind::TSTypeAliasDeclaration(_) => DeclKind::TSTypeAliasDeclaration,
            AstKind::TSEnumDeclaration(_) => DeclKind::TSEnumDeclaration,
            AstKind::TSNamespaceDeclaration(_) => DeclKind::TSModuleDeclaration,
            _ => DeclKind::Unknown,
        }
    }

    /// The symbol's declaration identifier (the first declaration for
    /// redeclared symbols). `None` for declaration kinds the old conversion
    /// did not map (e.g. interfaces).
    pub fn declaration_ident(&self, symbol_id: SymbolId) -> Option<&'s BindingIdentifier<'s>> {
        let decl_node = self.nodes.get_node(self.scoping.symbol_declaration(symbol_id));
        find_binding_identifier(decl_node.kind(), self.symbol_name(symbol_id))
    }

    /// For import bindings: the source module and import details, allocated in `allocator`.
    pub fn import_data_in<'a>(
        &self,
        symbol_id: SymbolId,
        allocator: &'a Allocator,
    ) -> Option<ImportBindingData<'a>> {
        let decl_node = self.nodes.get_node(self.scoping.symbol_declaration(symbol_id));
        match decl_node.kind() {
            AstKind::ImportDefaultSpecifier(_) => {
                let import_decl = self.find_import_declaration(decl_node.id())?;
                Some(ImportBindingData {
                    source: Str::from_str_in(import_decl.source.value.as_str()?, &allocator),
                    kind: ImportBindingKind::Default,
                    imported: None,
                })
            }
            AstKind::ImportNamespaceSpecifier(_) => {
                let import_decl = self.find_import_declaration(decl_node.id())?;
                Some(ImportBindingData {
                    source: Str::from_str_in(import_decl.source.value.as_str()?, &allocator),
                    kind: ImportBindingKind::Namespace,
                    imported: None,
                })
            }
            AstKind::ImportSpecifier(spec) => {
                let import_decl = self.find_import_declaration(decl_node.id())?;
                let imported_name = spec.imported.name().as_str();
                Some(ImportBindingData {
                    source: Str::from_str_in(import_decl.source.value.as_str()?, &allocator),
                    kind: ImportBindingKind::Named,
                    imported: Some(Ident::from_str_in(imported_name, &allocator)),
                })
            }
            _ => None,
        }
    }

    /// Find the ImportDeclaration node that contains the given import specifier.
    fn find_import_declaration(
        &self,
        specifier_node_id: NodeId,
    ) -> Option<&'s ImportDeclaration<'s>> {
        let mut current_id = specifier_node_id;
        // Walk up the parent chain (max 10 levels to avoid infinite loop)
        for _ in 0..10 {
            let parent_id = self.nodes.parent_id(current_id);
            if parent_id == current_id {
                // Root node, no more parents
                return None;
            }
            if let AstKind::ImportDeclaration(decl) = self.nodes.get_node(parent_id).kind() {
                return Some(decl);
            }
            current_id = parent_id;
        }
        None
    }

    /// The symbol's resolved reference IDs (including TS type references).
    pub fn reference_ids(&self, symbol_id: SymbolId) -> &'s [ReferenceId] {
        self.scoping().get_resolved_reference_ids(symbol_id)
    }

    /// The program-level (module) scope.
    pub fn program_scope(&self) -> ScopeId {
        self.scoping().root_scope_id()
    }

    /// Map the scope's flags and creating node to a Babel-style scope kind.
    pub fn scope_kind(&self, scope_id: ScopeId) -> ScopeKind {
        let flags = self.scoping().scope_flags(scope_id);
        if flags.contains(ScopeFlags::Top) {
            return ScopeKind::Program;
        }
        if flags.intersects(ScopeFlags::Function) {
            return ScopeKind::Function;
        }
        if flags.contains(ScopeFlags::CatchClause) {
            return ScopeKind::Catch;
        }
        if flags.contains(ScopeFlags::ClassStaticBlock) {
            return ScopeKind::Class;
        }
        let node_id = self.scoping().get_node_id(scope_id);
        match self.nodes.get_node(node_id).kind() {
            AstKind::ForStatement(_) | AstKind::ForInStatement(_) | AstKind::ForOfStatement(_) => {
                ScopeKind::For
            }
            AstKind::Class(_) => ScopeKind::Class,
            AstKind::SwitchStatement(_) => ScopeKind::Switch,
            _ => ScopeKind::Block,
        }
    }

    pub fn scope_parent(&self, scope_id: ScopeId) -> Option<ScopeId> {
        self.scoping().scope_parent_id(scope_id)
    }

    /// The scope and its ancestors, innermost first (starts with `scope_id` itself).
    pub fn ancestors(&self, scope_id: ScopeId) -> impl Iterator<Item = ScopeId> + '_ {
        self.scoping().scope_ancestors(scope_id)
    }

    /// Look up a binding by name in a single scope.
    pub fn get_binding(&self, scope_id: ScopeId, name: &str) -> Option<SymbolId> {
        self.scoping().get_binding(scope_id, name.into())
    }

    /// Look up a binding by name starting from the given scope,
    /// walking up the parent chain. Returns None for globals.
    pub fn find_binding(&self, scope_id: ScopeId, name: &str) -> Option<SymbolId> {
        self.scoping().find_binding(scope_id, name.into())
    }

    /// Look up a binding by name while preserving the separate parameter and
    /// function-body environments used at runtime. Oxc stores both environments
    /// in one function scope after semantic traversal, so a body declaration must
    /// not shadow an outer binding while a parameter initializer is evaluated.
    fn find_binding_from_scope_at_position(
        &self,
        scope_id: ScopeId,
        name: &str,
        position: u32,
    ) -> Option<SymbolId> {
        self.ancestors(scope_id).find_map(|scope_id| {
            let symbol_id = self.get_binding(scope_id, name)?;
            let node = self.nodes.get_node(self.scoping().get_node_id(scope_id));
            let body_start = match node.kind() {
                AstKind::Function(function) => function.body.as_ref().map(|body| body.span.start),
                AstKind::ArrowFunctionExpression(arrow) => arrow.get_expression().map_or_else(
                    || arrow.get_function_body().map(|body| body.span.start),
                    |expression| Some(expression.span().start),
                ),
                _ => None,
            };
            let Some(body_start) = body_start else {
                return Some(symbol_id);
            };
            if position >= body_start {
                return Some(symbol_id);
            }

            // Parameters and named function-expression bindings are declared
            // before the body. Body-level `var` and function declarations are not
            // visible until parameter initialization has completed.
            self.scoping
                .symbol_declarations(symbol_id)
                .any(|declaration_id| {
                    self.nodes.get_node(declaration_id).kind().span().start < body_start
                })
                .then_some(symbol_id)
        })
    }

    /// Look up a binding by name from the innermost lexical scope containing
    /// `position`, limited to scopes within `ancestor`.
    ///
    /// Lexical scope ranges are properly nested. Start with the last scope that
    /// begins at or before the position, then walk through its ancestors until
    /// one contains the position. This avoids scanning every scope for each
    /// position lookup.
    pub fn find_binding_at_position(
        &self,
        name: &str,
        ancestor: ScopeId,
        position: u32,
    ) -> Option<SymbolId> {
        let scopes_by_start = self.scopes_by_start();
        let index =
            scopes_by_start.partition_point(|&(start, _, _, _)| start <= position).checked_sub(1);
        let Some(index) = index else {
            return self.find_binding_from_scope_at_position(ancestor, name, position);
        };

        let mut scope_id = scopes_by_start[index].3;
        loop {
            let node_id = self.scoping().get_node_id(scope_id);
            let span = self.nodes.get_node(node_id).kind().span();
            if position >= span.start && position < span.end {
                if self.ancestors(scope_id).any(|id| id == ancestor) {
                    return self.find_binding_from_scope_at_position(scope_id, name, position);
                }
                break;
            }
            let Some(parent) = self.scope_parent(scope_id) else {
                break;
            };
            scope_id = parent;
        }

        self.find_binding_from_scope_at_position(ancestor, name, position)
    }

    /// Whether `name` is referenced as a global (unresolved reference) anywhere in the file.
    pub fn has_unresolved_reference(&self, name: &str) -> bool {
        self.scoping().root_unresolved_references().contains_key(name)
    }

    /// Bindings declared directly in a scope.
    pub fn bindings_in(&self, scope_id: ScopeId) -> impl Iterator<Item = SymbolId> + '_ {
        self.scoping().iter_bindings_in(scope_id)
    }

    /// Get bindings from a scope AND its direct child block scopes.
    /// In Babel, a function body's BlockStatement shares the function's scope,
    /// so all bindings (var, const, let) appear in one scope. But our scope
    /// extraction may split them: function scope has params/var, a child block
    /// scope has const/let. This method merges them to match TS behavior.
    pub fn bindings_with_child_blocks(&self, scope_id: ScopeId) -> Vec<SymbolId> {
        let scoping = self.scoping();
        let mut symbols: Vec<SymbolId> = scoping.iter_bindings_in(scope_id).collect();
        if scoping.scopes_len() <= 2 {
            return symbols;
        }
        for &child in self.child_scopes().direct_children(scope_id) {
            if self.scope_kind(child) == ScopeKind::Block {
                symbols.extend(scoping.iter_bindings_in(child));
            }
        }
        symbols
    }

    /// Find a binding by name within the descendants of a given scope
    /// (including the scope itself).
    pub fn find_binding_in_descendants(&self, name: &str, ancestor: ScopeId) -> Option<SymbolId> {
        if let Some(symbol_id) = self.get_binding(ancestor, name) {
            return Some(symbol_id);
        }
        if self.scoping().scopes_len() <= 2 {
            return None;
        }
        let child_scopes = self.child_scopes();
        let mut stack: SmallVec<[ScopeId; 16]> = SmallVec::new();
        stack.extend_from_slice(child_scopes.direct_children(ancestor));
        while let Some(scope_id) = stack.pop() {
            if let Some(symbol_id) = self.get_binding(scope_id, name) {
                return Some(symbol_id);
            }
            stack.extend_from_slice(child_scopes.direct_children(scope_id));
        }
        None
    }
}

/// Find the binding identifier with the given name within a declaration AST node.
fn find_binding_identifier<'a>(kind: AstKind<'a>, name: &str) -> Option<&'a BindingIdentifier<'a>> {
    match kind {
        AstKind::BindingIdentifier(ident) => (ident.name.as_str() == name).then_some(ident),
        AstKind::VariableDeclarator(decl) => find_identifier_in_pattern(&decl.id, name),
        AstKind::Function(func) => func.id.as_ref().filter(|id| id.name.as_str() == name),
        AstKind::Class(class) => class.id.as_ref().filter(|id| id.name.as_str() == name),
        AstKind::FormalParameter(param) => find_identifier_in_pattern(&param.pattern, name),
        AstKind::FormalParameterRest(rest) => find_identifier_in_pattern(&rest.rest.argument, name),
        AstKind::ImportSpecifier(spec) => Some(&spec.local),
        AstKind::ImportDefaultSpecifier(spec) => Some(&spec.local),
        AstKind::ImportNamespaceSpecifier(spec) => Some(&spec.local),
        AstKind::CatchClause(catch) => {
            catch.param.as_ref().and_then(|p| find_identifier_in_pattern(&p.pattern, name))
        }
        AstKind::CatchParameter(param) => find_identifier_in_pattern(&param.pattern, name),
        AstKind::TSTypeAliasDeclaration(decl) => {
            (decl.id.name.as_str() == name).then_some(&decl.id)
        }
        AstKind::TSEnumDeclaration(decl) => (decl.id.name.as_str() == name).then_some(&decl.id),
        AstKind::TSNamespaceDeclaration(decl) => {
            (decl.id.name.as_str() == name).then_some(&decl.id)
        }
        _ => None,
    }
}

/// Recursively find a binding identifier within a binding pattern.
fn find_identifier_in_pattern<'a>(
    pattern: &'a BindingPattern<'a>,
    name: &str,
) -> Option<&'a BindingIdentifier<'a>> {
    match pattern {
        BindingPattern::BindingIdentifier(ident) => (ident.name.as_str() == name).then_some(ident),
        BindingPattern::ObjectPattern(obj) => obj
            .properties
            .iter()
            .find_map(|prop| find_identifier_in_pattern(&prop.value, name))
            .or_else(|| {
                obj.rest.as_ref().and_then(|rest| find_identifier_in_pattern(&rest.argument, name))
            }),
        BindingPattern::ArrayPattern(arr) => arr
            .elements
            .iter()
            .filter_map(ArrayPatternElement::as_binding_pattern)
            .find_map(|element| find_identifier_in_pattern(element, name))
            .or_else(|| {
                arr.rest.as_ref().and_then(|rest| find_identifier_in_pattern(&rest.argument, name))
            }),
        BindingPattern::AssignmentPattern(assign) => find_identifier_in_pattern(&assign.left, name),
    }
}
