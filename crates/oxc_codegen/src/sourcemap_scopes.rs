//! Collect the ECMA-426 [Scopes proposal](https://github.com/tc39/ecma426/blob/main/proposals/scopes.md)
//! `scopes` and `ranges` of a source map while printing.
//!
//! Each scope-creating node that codegen prints (the program, functions, static blocks and
//! blocks) is recorded once, with the span it covers in the original source and the generated
//! positions where its output starts and ends. Both the original scope tree and the generated
//! range tree are derived from these records, so every generated range refers to the original
//! scope of the same node, and the bindings of a range map each original variable name to the
//! name it is printed as (which differs when the mangler renamed it).
//!
//! Nodes created by a transform have an empty span. They have no original scope, and their
//! variables are attributed to the nearest enclosing scope from the original source.

use std::borrow::Cow;

use oxc_sourcemap::{
    Binding, GeneratedRange, OriginalScope, Position, ScopeInfo, ScopeRef, StackFrameType,
};
use oxc_span::Span;
use oxc_str::CompactStr;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::{
    scope_kind::{BindingTarget, ScopeKind},
    sourcemap_builder::SourcemapBuilder,
};

/// Scopes and ranges nested deeper than this are flattened into their parent, so that decoders
/// (which reject deeper nesting) can read the map.
const MAX_DEPTH: usize = 512;

/// No node, for the links between nodes.
const NONE: u32 = u32::MAX;

struct ScopeNode<'a> {
    kind: ScopeKind,
    /// The span in the original source. Empty for a node created by a transform.
    span: Span,
    /// The scope's name in the original source.
    name: Option<Cow<'a, str>>,
    start: Position,
    end: Position,
    first_child: u32,
    last_child: u32,
    next_sibling: u32,
    /// Number of variables declared in it.
    variable_count: u32,
}

impl ScopeNode<'_> {
    fn is_synthesized(&self) -> bool {
        self.span.is_empty() && !self.kind.is_program() && self.kind.is_recorded()
    }

    /// Whether the node has an original scope, unless it is dropped for not nesting properly.
    fn has_original_scope(&self) -> bool {
        self.kind.is_program()
            || (self.kind.is_recorded()
                && !self.span.is_empty()
                && (self.kind != ScopeKind::Block || self.variable_count > 0))
    }

    /// Whether the node has a generated range.
    fn has_range(&self) -> bool {
        self.has_original_scope() || self.kind.is_stack_frame()
    }
}

struct Variable<'a> {
    node: u32,
    /// The name in the original source.
    original: Cow<'a, str>,
    /// The name it is printed as, if different.
    generated: Option<CompactStr>,
}

#[derive(Default)]
pub struct ScopeCollector<'a> {
    nodes: Vec<ScopeNode<'a>>,
    stack: Vec<u32>,
    /// In declaration order.
    variables: Vec<Variable<'a>>,
    declared: FxHashSet<(u32, &'a str)>,
}

impl<'a> ScopeCollector<'a> {
    pub fn enter(
        &mut self,
        kind: ScopeKind,
        span: Span,
        name: Option<Cow<'a, str>>,
        start: Position,
    ) {
        let id = u32::try_from(self.nodes.len()).expect("scope count should fit in u32");
        if let Some(&parent) = self.stack.last() {
            let parent = &mut self.nodes[parent as usize];
            let last_child = std::mem::replace(&mut parent.last_child, id);
            if last_child == NONE {
                parent.first_child = id;
            } else {
                self.nodes[last_child as usize].next_sibling = id;
            }
        }
        self.nodes.push(ScopeNode {
            kind,
            span,
            name,
            start,
            end: start,
            first_child: NONE,
            last_child: NONE,
            next_sibling: NONE,
            variable_count: 0,
        });
        self.stack.push(id);
    }

    pub fn exit(&mut self, end: Position) {
        if let Some(id) = self.stack.pop() {
            self.nodes[id as usize].end = end;
        }
    }

    /// Record that `original` (the name in the original source, spelled `text` there) is declared
    /// in the scope `target` selects, and is printed as `generated`.
    pub fn declare(
        &mut self,
        target: BindingTarget,
        text: &'a str,
        original: Cow<'a, str>,
        generated: &str,
    ) {
        let mut candidates = self.stack.iter().rev().copied();
        if target == BindingTarget::Enclosing {
            candidates.next();
        }
        let mut candidates = candidates.filter(|&id| !self.nodes[id as usize].is_synthesized());
        let id = match target {
            BindingTarget::None => return,
            BindingTarget::Lexical | BindingTarget::Enclosing => candidates.next(),
            BindingTarget::Var => {
                candidates.find(|&id| self.nodes[id as usize].kind.is_var_scope())
            }
        };
        // Declarations in a TypeScript module are not variables of the scopes outside it.
        if let Some(id) = id
            && self.nodes[id as usize].kind.is_recorded()
            && self.declared.insert((id, text))
        {
            self.nodes[id as usize].variable_count += 1;
            let generated = (generated != original).then(|| CompactStr::from(generated));
            self.variables.push(Variable { node: id, original, generated });
        }
    }

    /// Build the scope information, adding the names it refers to to `names`.
    pub fn finish(
        mut self,
        builder: &SourcemapBuilder<'a>,
        names: &mut Names<'a>,
    ) -> Option<ScopeInfo> {
        if self.nodes.is_empty() {
            return None;
        }

        // Group the variables by node, keeping the declaration order within each node.
        let mut offsets = Vec::with_capacity(self.nodes.len() + 1);
        let mut offset = 0;
        for node in &self.nodes {
            offsets.push(offset);
            offset += node.variable_count;
        }
        offsets.push(offset);
        let mut next = offsets.clone();
        let mut grouped: Vec<Option<Variable<'a>>> = Vec::new();
        grouped.resize_with(self.variables.len(), || None);
        for variable in self.variables.drain(..) {
            let slot = &mut next[variable.node as usize];
            grouped[*slot as usize] = Some(variable);
            *slot += 1;
        }
        let variables: Vec<Variable<'a>> = grouped.into_iter().map(Option::unwrap).collect();

        let mut finisher = Finisher {
            nodes: &self.nodes,
            variables: &variables,
            offsets: &offsets,
            builder,
            names,
            kinds: [None; 5],
            variable_names: vec![0; variables.len()],
            definitions: vec![None; self.nodes.len()],
            next_index: 0,
        };
        let source_len = u32::try_from(builder.original_source().len()).unwrap_or(u32::MAX);
        let root =
            Tree { node: 0, children: finisher.original_children(0, Span::new(0, source_len), 1) };
        let scope = finisher.original_scope(&root);
        let range = finisher.range(0, 1);
        Some(ScopeInfo { scopes: vec![Some(vec![scope])], ranges: vec![range] })
    }
}

/// Builds the scope information from the collected nodes.
struct Finisher<'s, 'a> {
    nodes: &'s [ScopeNode<'a>],
    /// Grouped by node.
    variables: &'s [Variable<'a>],
    /// Where each node's variables start in `variables`, and their end.
    offsets: &'s [u32],
    builder: &'s SourcemapBuilder<'a>,
    names: &'s mut Names<'a>,
    /// Name indices of the [`ScopeKind`] labels.
    kinds: [Option<u32>; 5],
    /// Name index of each variable's original name, set with its original scope.
    variable_names: Vec<u32>,
    /// The index of each node's original scope.
    definitions: Vec<Option<u32>>,
    next_index: u32,
}

impl<'s, 'a> Finisher<'s, 'a> {
    fn variables(&self, id: u32) -> &'s [Variable<'a>] {
        let variables: &'s [Variable<'a>] = self.variables;
        &variables[self.offsets[id as usize] as usize..self.offsets[id as usize + 1] as usize]
    }

    /// The original scopes nested directly in the scope of `id`, sorted and without the ones that
    /// do not nest properly (a transform may have moved nodes around).
    fn original_children(&self, id: u32, bounds: Span, depth: usize) -> Vec<Tree> {
        let mut children = Vec::new();
        self.collect_original_children(id, depth, &mut children);
        if !children.is_sorted_by_key(|tree| self.nodes[tree.node as usize].span.start) {
            children.sort_by_key(|tree| self.nodes[tree.node as usize].span.start);
        }
        let mut end = bounds.start;
        children.retain(|tree| {
            let span = self.nodes[tree.node as usize].span;
            let nested = span.start >= end && span.end <= bounds.end;
            if nested {
                end = span.end;
            }
            nested
        });
        children
    }

    fn collect_original_children(&self, id: u32, depth: usize, out: &mut Vec<Tree>) {
        let mut child = self.nodes[id as usize].first_child;
        while child != NONE {
            let node = &self.nodes[child as usize];
            if depth < MAX_DEPTH && node.has_original_scope() {
                let children = self.original_children(child, node.span, depth + 1);
                out.push(Tree { node: child, children });
            } else {
                self.collect_original_children(child, depth, out);
            }
            child = node.next_sibling;
        }
    }

    fn kind(&mut self, kind: ScopeKind) -> u32 {
        let slot = &mut self.kinds[kind as usize];
        *slot.get_or_insert_with(|| self.names.add(kind.label()))
    }

    fn original_scope(&mut self, tree: &Tree) -> OriginalScope {
        self.definitions[tree.node as usize] = Some(self.next_index);
        self.next_index += 1;

        let node = &self.nodes[tree.node as usize];
        let (start, end) = if node.kind.is_program() {
            (0, u32::try_from(self.builder.original_source().len()).unwrap_or(u32::MAX))
        } else {
            (node.span.start, node.span.end)
        };
        let name = node.name.as_ref().map(|name| self.names.add_cow(name));
        let kind = self.kind(node.kind);
        let first = self.offsets[tree.node as usize] as usize;
        let mut variables = Vec::with_capacity(self.variables(tree.node).len());
        for (i, variable) in self.variables(tree.node).iter().enumerate() {
            let name = self.names.add_cow(&variable.original);
            self.variable_names[first + i] = name;
            variables.push(name);
        }
        let children = tree.children.iter().map(|child| self.original_scope(child)).collect();
        OriginalScope {
            start: self.builder.original_position(start),
            end: self.builder.original_position(end),
            name,
            kind: Some(kind),
            is_stack_frame: node.kind.is_stack_frame(),
            variables,
            children,
        }
    }

    fn range(&mut self, id: u32, depth: usize) -> GeneratedRange {
        let node = &self.nodes[id as usize];
        let definition = self.definitions[id as usize].map(|index| ScopeRef::new(0, index));
        let stack_frame_type = match (node.kind.is_stack_frame(), node.is_synthesized()) {
            (false, _) => StackFrameType::None,
            (true, false) => StackFrameType::Original,
            (true, true) => StackFrameType::Hidden,
        };
        let bindings = if definition.is_some() {
            let first = self.offsets[id as usize] as usize;
            let variables = self.variables(id);
            let mut bindings = Vec::with_capacity(variables.len());
            for (i, variable) in variables.iter().enumerate() {
                let expression = match &variable.generated {
                    None => self.variable_names[first + i],
                    Some(generated) => self.names.add_owned(generated),
                };
                bindings.push(vec![Binding::new(node.start, Some(expression))]);
            }
            bindings
        } else {
            Vec::new()
        };
        let mut children = Vec::new();
        self.collect_ranges(id, depth, &mut children);
        GeneratedRange {
            start: node.start,
            end: node.end,
            definition,
            stack_frame_type,
            call_site: None,
            bindings,
            children,
        }
    }

    fn collect_ranges(&mut self, id: u32, depth: usize, out: &mut Vec<GeneratedRange>) {
        let mut child = self.nodes[id as usize].first_child;
        while child != NONE {
            if depth < MAX_DEPTH && self.nodes[child as usize].has_range() {
                out.push(self.range(child, depth + 1));
            } else {
                self.collect_ranges(child, depth, out);
            }
            child = self.nodes[child as usize].next_sibling;
        }
    }
}

/// An original scope, and the original scopes nested directly in it.
struct Tree {
    node: u32,
    children: Vec<Tree>,
}

/// The `names` of a source map, deduplicated.
pub struct Names<'a> {
    pub list: Vec<Cow<'a, str>>,
    map: FxHashMap<&'a str, u32>,
    owned: FxHashMap<String, u32>,
}

impl<'a> Names<'a> {
    /// Start from the names of the mappings, deduplicated by `map`.
    pub fn new(names: Vec<&'a str>, map: FxHashMap<&'a str, u32>) -> Self {
        Self {
            list: names.into_iter().map(Cow::Borrowed).collect(),
            map,
            owned: FxHashMap::default(),
        }
    }

    pub fn add(&mut self, name: &'a str) -> u32 {
        if !self.owned.is_empty()
            && let Some(&id) = self.owned.get(name)
        {
            return id;
        }
        let id = self.next_id();
        *self.map.entry(name).or_insert_with(|| {
            self.list.push(Cow::Borrowed(name));
            id
        })
    }

    #[expect(clippy::ptr_arg, reason = "a borrowed name is kept without copying it")]
    pub fn add_cow(&mut self, name: &Cow<'a, str>) -> u32 {
        match name {
            Cow::Borrowed(name) => self.add(name),
            Cow::Owned(name) => self.add_owned(name),
        }
    }

    /// Add a name that does not live for `'a`, such as a name the mangler assigned.
    pub fn add_owned(&mut self, name: &str) -> u32 {
        if let Some(&id) = self.map.get(name).or_else(|| self.owned.get(name)) {
            return id;
        }
        let id = self.next_id();
        self.list.push(Cow::Owned(name.to_string()));
        self.owned.insert(name.to_string(), id);
        id
    }

    fn next_id(&self) -> u32 {
        u32::try_from(self.list.len()).expect("sourcemap names length should fit in u32")
    }
}
