//! Whitespace sensitivity: which gaps between nodes render, from CSS display and the options,
//! past hidden elements and Angular blocks.

use oxc_allocator::ArenaVec;
use oxc_htmlish_parser::ast::{
    Element, ElementKind, Namespace, NodeId, NodeKind, SvelteBlockKind, SvelteBranchKind,
};

use super::{Builder, astro::EdgeCounts, is_pre_like, is_whitespace_text};
use crate::{
    options::WhitespaceSensitivity,
    rules::LeftOut,
    tree::{Display, display::ua_display},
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

        // Across blocks, the run meets the content at the near edge, past those that may render nothing:
        // each child's flow item each way, read in one pass each way, as a run of such blocks would be read again for every gap
        let flows = if self.tree.rules.has_blocks && !look_past {
            self.flows(parent)
        } else {
            ArenaVec::new_in(&self.tree.allocator)
        };

        // A side is sensitive when both nodes facing each other say so
        let mut prev_trailing = false;
        let mut next = self.tree[parent].first_child;
        let mut index = 0;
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
            } else if let Some(&Flows { forward, backward, branches }) = flows.get(index) {
                // A Svelte block's branches are alternatives: the run on a branch's side reaches no other branch
                let before =
                    index.checked_sub(1).and_then(|i| flows[i].backward).filter(|_| !branches);
                let ahead = flows.get(index + 1).and_then(|f| f.forward).filter(|_| !branches);
                (
                    self.side_sensitive_through(id, parent, forward, before, true),
                    self.side_sensitive_through(id, parent, backward, ahead, false),
                )
            } else {
                (
                    self.side_sensitive_with(id, id, parent, prev, true),
                    self.side_sensitive_with(id, id, parent, after, false),
                )
            };
            index += 1;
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
            // The file's own edge; a Svelte component's root renders past an empty block or a hidden element as any fragment,
            // the root's child holding `flow_item` deciding, which a block's content is in
            && (!t.rules.root_is_fragment || {
                let child = self.root_child(flow_item);
                if leading { t[child].prev } else { t[child].next }.is_none()
            }))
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
        // The line break HTML drops after `<pre>` is not content, unless the compiler keeps it
        if leading
            && sensitive
            && neighbor.is_none()
            && t.element(parent_id).is_some_and(|el| el.ignores_first_lf)
        {
            return t.is_interpolation(id) || self.keeps_first_lf(parent_id);
        }
        sensitive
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
    /// `None` for a block without content, a hidden element or a Svelte snippet, which the run passes.
    /// A Svelte block renders one of its branches or none, so the run meets any branch's edge or passes the block:
    /// the one that makes whitespace there render stands for them all, whitespace rendering where any renders it.
    fn flow_edge(&self, id: NodeId, start: bool) -> Option<NodeId> {
        if self.is_hidden(id) {
            return None;
        }
        // A snippet renders where it is called, not where it is written
        if let NodeKind::SvelteBlock(block) = self.tree.kind(id)
            && block.kind == SvelteBlockKind::Snippet
        {
            return None;
        }
        if !self.tree.is_block(id) {
            return Some(id);
        }
        let children = self.tree.root.children(id).filter(|(_, node)| !is_whitespace_text(node));
        if let NodeKind::SvelteBlock(block) = self.tree.kind(id) {
            let mut passes = self.may_render_no_branch(id, block.kind);
            let mut quiet = None;
            for (branch, _) in children {
                match self.flow_edge(branch, start) {
                    Some(edge) if self.renders_space_beside(edge) => return Some(edge),
                    // A quiet edge stands for every quiet one: whitespace there renders by the other side alone
                    Some(edge) => quiet = quiet.or(Some(edge)),
                    None => passes = true,
                }
            }
            return if passes { None } else { quiet };
        }
        let mut edges = children.filter_map(|(child, _)| self.flow_edge(child, start));
        if start { edges.next() } else { edges.last() }
    }

    /// Whether whitespace next to `id` can render, as its display or text says, whatever is across it.
    fn renders_space_beside(&self, id: NodeId) -> bool {
        self.display_of(id).sides_sensitive() || self.tree.is_text_content(id)
    }

    /// A Svelte block that can render none of its branches: an `{#if}` or `{#each}` with no `{:else}`,
    /// an `{#await}` without one of pending, `{:then}` and `{:catch}`.
    fn may_render_no_branch(&self, id: NodeId, kind: SvelteBlockKind) -> bool {
        let t = &self.tree;
        // The AST's children: a block's are read before they are linked
        let mut branches = t.root.children(id).filter_map(|(child, _)| match t.kind(child) {
            NodeKind::SvelteBranch(branch) => Some(branch.kind),
            _ => None,
        });
        match kind {
            SvelteBlockKind::If | SvelteBlockKind::Each => {
                !branches.any(|branch| matches!(branch, SvelteBranchKind::Else))
            }
            SvelteBlockKind::Await => branches.count() < 3,
            SvelteBlockKind::Key | SvelteBlockKind::Snippet => false,
        }
    }

    /// The document's child holding `id`, `id` itself at the root: a block's content is read before it is linked.
    fn root_child(&self, id: NodeId) -> NodeId {
        std::iter::successors(Some(id), |&n| self.tree.root[n].parent)
            .find(|&n| self.tree.root[n].parent == Some(NodeId::DOCUMENT))
            .unwrap_or(id)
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

impl<'a> Builder<'a> {
    /// For each of `parent`'s children, in order, the node a whitespace run meets from it on each way (`flow_past` of it), where blocks are transparent:
    /// a whitespace run continues past their markers, and past what renders nothing (an empty block, a hidden element, a block that may render no branch).
    /// One pass each way, each child's `flow_edge` read once, where `flow_past` per gap would read a run of such blocks again for every gap.
    fn flows(&self, parent: NodeId) -> ArenaVec<'a, Flows> {
        let t = &self.tree;
        let branches = matches!(t.kind(parent), NodeKind::SvelteBlock(_));
        let mut flows = ArenaVec::new_in(&t.allocator);
        // Last to first, then turned
        let (mut forward, mut backward) = (None, None);
        let mut child = t[parent].last_child;
        while let Some(id) = child {
            let edge = self.flow_edge(id, true);
            // A branch's run stays in it
            forward = if branches { edge } else { edge.or(forward) };
            flows.push(Flows { forward, backward: None, branches });
            child = t[id].prev;
        }
        flows.reverse();
        for (flow, id) in flows.iter_mut().zip(t.children(parent)) {
            let edge = self.flow_edge(id, false);
            backward = if branches { edge } else { edge.or(backward) };
            flow.backward = backward;
        }
        flows
    }
}

/// A child's flow items each way (`Builder::flows`); `branches`: it is a Svelte block's branch, whose run reaches no other branch.
#[derive(Clone, Copy)]
struct Flows {
    forward: Option<NodeId>,
    backward: Option<NodeId>,
    branches: bool,
}
