//! Whitespace sensitivity: which gaps between nodes render, from CSS display and the options,
//! past hidden elements and Angular blocks.

use oxc_htmlish_parser::ast::{
    AttributeKind, Element, ElementKind, Namespace, NodeId, NodeKind, Quote, SvelteBlockKind,
};

use super::{Builder, is_pre_like, is_whitespace_text};
use crate::{
    options::WhitespaceSensitivity,
    rules::LeftOut,
    tree::{Display, Tree, display::ua_display},
};

impl Builder<'_> {
    /// The display from the element's table and the option;
    /// a `<!-- display: -->` comment overrides it in `children`.
    pub(super) fn display(&self, id: NodeId) -> Display {
        // A Svelte tag that renders nothing where it is
        if self.tree.is_svelte_hidden_tag(id) {
            return Display::None;
        }
        let Some(el) = self.tree.element(id) else {
            // An omitted element's end tag (`</body>`): no whitespace around it renders
            if matches!(self.tree.kind(id), NodeKind::EndTag(_)) {
                return Display::Block;
            }
            // Astro's frontmatter is code before the markup, no part of its flow
            if matches!(self.tree.kind(id), NodeKind::AstroFrontmatter(_)) {
                return Display::Block;
            }
            // Text, comments and the document: only the option applies
            return match self.sensitivity {
                WhitespaceSensitivity::Ignore => Display::Block,
                _ => Display::Inline,
            };
        };
        // Every block of a Vue file is a block
        if self.tree.is_sfc_block(id) {
            return Display::Block;
        }
        if el.namespace == Namespace::Svg {
            return if el.key == "svg" {
                Display::InlineBlock
            } else if self.sensitivity != WhitespaceSensitivity::Ignore && self.in_svg_text(id) {
                // Whitespace between a `<text>`'s children renders (DIVERGENCES.md#svg-text-content-inline)
                Display::Inline
            } else {
                Display::Block
            };
        }
        match self.sensitivity {
            WhitespaceSensitivity::Strict => Display::Inline,
            WhitespaceSensitivity::Ignore => Display::Block,
            WhitespaceSensitivity::Css => ua_display(self.tree.ua_tag(id)),
        }
    }

    /// A node's display, also for one in a block whose children are not built yet.
    fn display_of(&self, id: NodeId) -> Display {
        if self.tree[id].parent.is_some() { self.tree[id].display } else { self.display(id) }
    }

    /// An SVG `<text>`, or an element in one, under `xml:space="preserve"` on it or an SVG ancestor:
    /// its whitespace renders as written (DIVERGENCES.md#svg-xml-space-preserve).
    pub(super) fn preserves_svg_text(&self, id: NodeId, el: &Element<'_>) -> bool {
        let source = self.tree.source;
        el.namespace == Namespace::Svg
            && (el.key == "text" || self.in_svg_text(id))
            && self.svg_elements(Some(id)).any(|el| {
                el.attributes.iter().any(|attribute| {
                    self.tree.attribute_is(attribute.name.slice(source), "xml:space")
                        && attribute
                            .value
                            .is_some_and(|value| value.span.slice(source) == "preserve")
                })
            })
    }

    /// Whether an SVG element is inside a `<text>`, whose content lays out as inline text.
    fn in_svg_text(&self, id: NodeId) -> bool {
        self.svg_elements(self.tree.root[id].parent).any(|el| el.key == "text")
    }

    /// The SVG elements from `from` up, until one that is not.
    fn svg_elements(&self, from: Option<NodeId>) -> impl Iterator<Item = &Element<'_>> {
        std::iter::successors(from, |&p| self.tree.root[p].parent)
            .map_while(|p| self.tree.element(p).filter(|el| el.namespace == Namespace::Svg))
    }

    /// Each child's leading and trailing sensitivity, once the children are linked
    /// (`any_hidden`: one of them is a hidden element).
    pub(super) fn side_sensitivities(&mut self, parent: NodeId, any_hidden: bool) {
        // Inside a hidden parent (`head`) no whitespace renders: nothing to look past
        let past_hidden = any_hidden && self.tree[parent].display != Display::None;
        let glued_comments =
            !self.tree[parent].display.edges_sensitive() && self.holds_only_glued_comments(parent);
        self.facts(parent).glued_comments = glued_comments;
        // Runs meet the nodes that render around them, past hidden ones (Angular's blocks look past them themselves):
        // the one before is the last seen, the one ahead is looked up again on reaching it, so each child is read once
        let look_past = past_hidden && !self.tree.rules.has_blocks;
        let mut before: Option<NodeId> = None;
        let mut ahead =
            if look_past { self.flow_past(self.tree[parent].first_child, true) } else { None };

        // What the compiler leaves out where it is written: whitespace with only that up to one edge, one at least, renders nothing
        // (`DialectRules::left_out`); the children before a gap are counted against all of them
        let mut left_out = (self.tree.rules.left_out != LeftOut::Nothing
            && !self.tree[parent].pre_like)
            .then(|| {
                let mut all = EdgeCounts::default();
                for id in self.tree.children(parent) {
                    all.add(self.edge_role(id, parent));
                }
                all
            })
            .filter(|all| all.left_out > 0)
            .map(|all| (EdgeCounts::default(), all));

        // A side is sensitive when both nodes facing each other say so
        let mut prev_trailing = false;
        let mut next = self.tree[parent].first_child;
        while let Some(id) = next {
            let (prev, after) = (self.tree[id].prev, self.tree[id].next);
            let (mut leading, mut trailing) = if look_past {
                let own = (ahead == Some(id)).then_some(id);
                if own.is_some() {
                    ahead = self.flow_past(after, true);
                }
                let sides = (
                    self.side_sensitive_through(id, parent, own.or(ahead), before, true),
                    self.side_sensitive_through(id, parent, own.or(before), ahead, false),
                );
                before = own.or(before);
                sides
            } else {
                (
                    self.side_sensitive(id, parent, prev, true),
                    self.side_sensitive(id, parent, after, false),
                )
            };
            if let Some((seen, all)) = &mut left_out {
                // Whitespace between nodes but texts, a text of its own, not a text's (`a <style>`)
                let own_text = |spaces: bool, other: Option<NodeId>| {
                    spaces
                        && !self.tree.is_text(id)
                        && !other.is_some_and(|other| self.tree.is_text(other))
                };
                leading &= !(own_text(self.tree[id].has_leading_spaces, prev)
                    && (seen.at_edge() || all.minus(*seen).at_edge()));
                seen.add(self.edge_role(id, parent));
                // The last child's trailing side, which no next child's leading side reads
                trailing &= !(after.is_none()
                    && own_text(self.tree[id].has_trailing_spaces, None)
                    && seen.at_edge());
            }
            if let Some(prev) = prev {
                self.facts(prev).trailing_sensitive &= leading;
            }
            let facts = self.facts(id);
            facts.leading_sensitive = leading && (prev.is_none() || prev_trailing);
            facts.trailing_sensitive = trailing;
            prev_trailing = trailing;
            next = after;
        }
        if past_hidden {
            self.spread_spaces_past_hidden(parent);
        }
    }

    /// Whether whitespace on one side of the node is significant, before the neighbor's side is combined in:
    /// the leading side looks at the previous sibling as `neighbor`, the trailing side at the next one.
    /// Blocks are transparent: a whitespace run continues past their markers, and past hidden elements.
    fn side_sensitive(
        &self,
        id: NodeId,
        parent_id: NodeId,
        neighbor: Option<NodeId>,
        leading: bool,
    ) -> bool {
        if !self.tree.rules.has_blocks {
            return self.side_sensitive_with(id, id, parent_id, neighbor, leading);
        }
        // Across a block, the run meets the content at its near edge, past empty blocks
        let neighbor = self.flow_past(neighbor, !leading);
        self.side_sensitive_through(
            id,
            parent_id,
            self.flow_past(Some(id), leading),
            neighbor,
            leading,
        )
    }

    /// `flow_item` is the node the run meets on `id`'s side (`None` past the parent's edge), `neighbor` the one across it.
    fn side_sensitive_through(
        &self,
        id: NodeId,
        parent_id: NodeId,
        flow_item: Option<NodeId>,
        neighbor: Option<NodeId>,
        leading: bool,
    ) -> bool {
        let t = &self.tree;
        // An empty block passes the run: its sides are those of the content around it
        let (flow_item, neighbor, leading) = match (flow_item, neighbor) {
            (Some(flow_item), neighbor) => (flow_item, neighbor, leading),
            (None, Some(neighbor)) => (neighbor, None, !leading),
            (None, None) => (id, None, leading),
        };
        // At the content's edge, the run is the one the block's own side faces, decided outside it
        if neighbor.is_none() && t.is_block(parent_id) {
            // Svelte reads a block's content edge as its fragment's, wherever the block is, as an element's content edge:
            // none of its whitespace renders in a hidden box (`<svelte:head>`'s), all of it in a pre-like one,
            // none where the compiler trims it, else as at an inline element's edges (`{#if a}x{/if}` at the root too)
            if t.rules().block_edges_are_fragment_edges {
                let flow_parent = self.flow_parent(parent_id);
                let parent = &t[flow_parent];
                return parent.display != Display::None
                    && (parent.pre_like
                        || (!self.trims_edge(id, flow_item, flow_parent, leading)
                            && self.display_of(flow_item).sides_sensitive()));
            }
            let block = &t[parent_id];
            return if leading { block.leading_sensitive } else { block.trailing_sensitive };
        }
        // The rules are the nearest box's
        self.side_sensitive_with(id, flow_item, self.flow_parent(parent_id), neighbor, leading)
    }

    /// `flow_item` is the node the run meets on `id`'s side (`id` itself, unless it is a block).
    fn side_sensitive_with(
        &self,
        id: NodeId,
        flow_item: NodeId,
        parent_id: NodeId,
        neighbor: Option<NodeId>,
        leading: bool,
    ) -> bool {
        let t = &self.tree;
        let parent = &t[parent_id];
        let sensitive = if t.is_text_content(flow_item)
            && neighbor.is_some_and(|neighbor| t.is_text_content(neighbor))
        {
            true
        } else if parent.display == Display::None {
            false
        } else if parent.pre_like {
            true
        } else if let Some(neighbor) = neighbor {
            self.display_of(neighbor).sides_sensitive()
        } else if (parent_id == NodeId::DOCUMENT
            // The file's own edge; a Svelte component's root renders past an empty block or a hidden element as any fragment
            && (!t.rules.root_is_fragment
                || if leading { t[flow_item].prev } else { t[flow_item].next }.is_none()))
            || self.trims_edge(id, flow_item, parent_id, leading)
        {
            false
        } else {
            // An HTML `pre`'s own edges, not those of all pre-like content.
            // An Astro expression's markup chunk renders where the expression is, inline: its edges are an inline element's
            !(t.element(id).is_some_and(is_pre_like)
                || parent.script_like
                || !(parent.display.edges_sensitive()
                    // Unless whitespace is ignored (comments are blocks then)
                    || (self.display_of(id).sides_sensitive() && parent.glued_comments)))
        };
        // The line break HTML drops after `<pre>` is not content
        if leading
            && sensitive
            && neighbor.is_none()
            && t.element(parent_id).is_some_and(|el| el.ignores_first_lf)
        {
            return t.is_interpolation(id);
        }
        sensitive
    }

    /// Svelte's compiler trims the whitespace on that side of `id`, a child of `parent_id` (`DialectRules::fragment_edges_trimmed`):
    /// it is at its fragment's edge, nothing but what the compiler takes out of the fragment between
    /// (a comment, `{@const}`, `<svelte:head>`, a snippet, a root `<script>` / `<style>`; not a hidden element or an empty block, which stay in it).
    /// Not where the run passes `id` to `flow_item` past it (an empty block, a hidden element): part of it is between them,
    /// unless the compiler takes `id` out of the fragment too (`{@const}` at the edge).
    fn trims_edge(&self, id: NodeId, flow_item: NodeId, parent_id: NodeId, leading: bool) -> bool {
        let t = &self.tree;
        let hoisted = |n: NodeId| match t.kind(n) {
            NodeKind::Comment(_) => true,
            NodeKind::SvelteTag(_) => t.is_svelte_hidden_tag(n),
            NodeKind::SvelteBlock(block) => block.kind == SvelteBlockKind::Snippet,
            // What renders nothing where it is written (`svelte:head`, `svelte:window`, …, a root `<script>` / `<style>`)
            NodeKind::Element(_) => {
                matches!(t.element_kind(n), ElementKind::SvelteRootMeta | ElementKind::RootBlock)
            }
            _ => false,
        };
        if !t.rules.fragment_edges_trimmed
            || t[parent_id].keeps_fragment_edges
            // `flow_item` is past `id`, not `id` or in it (a block's content)
            || (!hoisted(id)
                && std::iter::successors(Some(flow_item), |&n| t.root[n].parent)
                    .take_while(|&n| n != parent_id)
                    .all(|n| n != id))
        {
            return false;
        }
        let step = |n: NodeId| if leading { t[n].prev } else { t[n].next };
        std::iter::successors(step(id), |&n| step(n)).all(hoisted)
    }

    /// Whether the compiler leaves child `id` of `parent` out where it is written, as it reads it at an edge (`is_edge_whitespace` in `@astrojs/compiler-rs`);
    /// `None` for what is neither rendered nor left out (the frontmatter, a doctype).
    /// Svelte's counterpart, which needs nothing left out, is `trims_edge`.
    fn edge_role(&self, id: NodeId, parent: NodeId) -> Option<bool> {
        let t = &self.tree;
        let in_slot = t.element_kind(parent).renders_component();
        match t.kind(id) {
            // A slot under `none` takes its children as written (`print_slot_children`)
            _ if in_slot && t.rules.left_out == LeftOut::Styles => None,
            NodeKind::AstroFrontmatter(_) | NodeKind::DocType(_) => None,
            // A slot's comments are taken out first (`strip_slot_comments`)
            NodeKind::Comment(_) if in_slot => None,
            NodeKind::Comment(_) => Some(t.rules.left_out == LeftOut::StylesScriptsComments),
            _ => Some(self.is_left_out(id)),
        }
    }

    /// Whether the compiler leaves element `id` out of the markup where it is written (`DialectRules::left_out`):
    /// a `<style>` it extracts, which one with `is:inline`, `set:html` or `set:text`, or in an expression, `<svg>`, `<noscript>` or `<template>` is not;
    /// a `<script>` it hoists, in none of those elements either, but under `none`.
    fn is_left_out(&self, id: NodeId) -> bool {
        let t = &self.tree;
        let Some(el) = t.element(id).filter(|_| t.element_kind(id) == ElementKind::Html) else {
            return false;
        };
        let ancestors = || std::iter::successors(t.root[id].parent, |&p| t.root[p].parent);
        let in_non_hoistable = || {
            ancestors().any(|p| {
                t.element(p).is_some_and(|el| matches!(el.key, "svg" | "noscript" | "template"))
            })
        };
        match el.key {
            "style" => {
                !(["is:inline", "set:html", "set:text"]
                    .into_iter()
                    .any(|name| t.attribute_value(id, name).is_some())
                    || ancestors().any(|p| matches!(t.kind(p), NodeKind::AstroExpression(_)))
                    || in_non_hoistable())
            }
            "script" if t.rules.left_out == LeftOut::StylesScriptsComments => {
                hoists_script(t, el) && !in_non_hoistable()
            }
            _ => false,
        }
    }

    /// An element of comments only and no whitespace, which matches `:empty` until a line break goes in
    /// (DIVERGENCES.md#comment-only-element-edges); a `template`'s content is no child of it, so it always does.
    /// An empty `<slot />` counts as a comment where `DialectRules::empty_slot_counts_as_comment` says so.
    fn holds_only_glued_comments(&self, id: NodeId) -> bool {
        let t = &self.tree;
        t.element(id).is_some_and(|el| el.key != "template")
            && t.children(id).all(|child| {
                (matches!(t.kind(child), NodeKind::Comment(_) | NodeKind::ConditionalComment(_))
                    || (t.rules.empty_slot_counts_as_comment
                        && t.element_kind(child) == ElementKind::AstroSlot
                        && t.root[child].first_child.is_none()))
                    && !t[child].has_leading_spaces
                    && !t[child].has_trailing_spaces
            })
    }

    /// The node a whitespace run meets at `id`'s start (`start`) or end, looking into blocks:
    /// a block's first (last) child that is not whitespace-only;
    /// `None` for a block without content or a hidden element, which the run passes.
    fn flow_edge(&self, id: NodeId, start: bool) -> Option<NodeId> {
        if self.is_hidden(id) {
            return None;
        }
        if !self.tree.is_block(id) {
            return Some(id);
        }
        let mut edges = self
            .tree
            .root
            .children(id)
            .filter(|(_, node)| !is_whitespace_text(node))
            .filter_map(|(child, _)| self.flow_edge(child, start));
        if start { edges.next() } else { edges.last() }
    }

    /// The node a whitespace run meets from `sibling` on, going forward (`forward`) or back, past empty blocks.
    fn flow_past(&self, sibling: Option<NodeId>, forward: bool) -> Option<NodeId> {
        let t = &self.tree;
        std::iter::successors(sibling, |&id| if forward { t[id].next } else { t[id].prev })
            .find_map(|id| self.flow_edge(id, forward))
    }

    /// An element with `display: none` renders nothing, so the whitespace on both its sides is one run
    /// between the content around it (DIVERGENCES.md#script-display-none).
    /// Not `Tree::is_transparent`: a block's children are read before they are built.
    #[inline]
    pub(super) fn is_hidden(&self, id: NodeId) -> bool {
        self.display_of(id) == Display::None
            && (self.tree.element(id).is_some() || self.tree.is_svelte_hidden_tag(id))
    }

    /// Where hidden siblings join gaps into one run, whitespace in one gap lets every gap of the run take it:
    /// the run renders the one space either way (`a</span> <script></script><span>b` puts the `script` on its own line).
    /// A run that renders nothing keeps its gaps as written, or a line break printed next to a block would spread next time.
    /// A gap's two sides agree on spaces and sensitivity, so a pass each way carries it.
    fn spread_spaces_past_hidden(&mut self, parent: NodeId) {
        let mut next = self.tree[parent].first_child;
        while let Some(id) = next {
            next = self.tree[id].next;
            let facts = &self.tree[id];
            if self.is_hidden(id) && facts.has_leading_spaces && facts.leading_sensitive {
                self.facts(id).has_trailing_spaces = true;
                if let Some(next) = next {
                    self.facts(next).has_leading_spaces = true;
                }
            }
        }
        let mut prev = self.tree[parent].last_child;
        while let Some(id) = prev {
            prev = self.tree[id].prev;
            let facts = &self.tree[id];
            if self.is_hidden(id) && facts.has_trailing_spaces && facts.trailing_sensitive {
                self.facts(id).has_leading_spaces = true;
                if let Some(prev) = prev {
                    self.facts(prev).has_trailing_spaces = true;
                }
            }
        }
    }
}

/// Astro's compiler hoists a `<script>` of these attributes (`should_hoist_script` in `@astrojs/compiler-rs`), an empty one too:
/// a `src` alone, or none but a `type="module"`, and no `is:inline` nor `define:vars`.
fn hoists_script(t: &Tree<'_>, el: &Element<'_>) -> bool {
    let (mut any, mut src, mut module, mut other) = (false, false, false, false);
    for attribute in &el.attributes {
        let name = match attribute.kind {
            AttributeKind::StartTagComment(_) => continue,
            // No attribute it reads, but one it counts
            AttributeKind::AstroSpread(_) => {
                any = true;
                continue;
            }
            // A shorthand's, its code (`{src}`)
            AttributeKind::AstroExpression(expression) if attribute.value.is_none() => {
                match t.kind(expression) {
                    NodeKind::AstroExpression(expression) => {
                        expression.code.slice(t.source).trim_ascii()
                    }
                    _ => continue,
                }
            }
            _ => attribute.name.slice(t.source),
        };
        any = true;
        match name {
            "is:inline" | "define:vars" => return false,
            "src" => src = true,
            // A string's, not an expression's (`type={module}`)
            "type"
                if attribute.value.is_some_and(|value| {
                    matches!(value.quote, Quote::None | Quote::Single | Quote::Double)
                        && value.span.slice(t.source) == "module"
                }) =>
            {
                module = true;
            }
            _ => other = true,
        }
    }
    if src { !module && !other } else { !any || (module && !other) }
}

/// Children counted as Astro's compiler reads them at an edge ([`Builder::edge_role`]).
#[derive(Clone, Copy, Default)]
struct EdgeCounts {
    rendered: usize,
    left_out: usize,
}

impl EdgeCounts {
    fn add(&mut self, role: Option<bool>) {
        match role {
            Some(true) => self.left_out += 1,
            Some(false) => self.rendered += 1,
            None => {}
        }
    }

    fn minus(self, other: Self) -> Self {
        Self { rendered: self.rendered - other.rendered, left_out: self.left_out - other.left_out }
    }

    /// Nothing rendered, one left out at least: whitespace past them renders nothing.
    fn at_edge(self) -> bool {
        self.rendered == 0 && self.left_out > 0
    }
}
