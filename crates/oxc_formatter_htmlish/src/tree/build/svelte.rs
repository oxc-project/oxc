//! Svelte's compiler reads of the markup, for the shared builder:
//! the root's sections printed apart from the markup (`svelteSortOrder`), taken out of the root's flow before it is read,
//! as the compiler reads them apart, so the markup left reads as one flow, its texts around a part joined;
//! and the whitespace it trims at a fragment's edge (`clean_nodes`).

use oxc_allocator::{ArenaVec, StringBuilder};
use oxc_htmlish_parser::{
    Span,
    ast::{ElementKind, NodeId, NodeKind, Root, SvelteBlockKind, SvelteTagKind},
};

use super::{Builder, is_whitespace_text, next_child};
use crate::{
    options::SvelteSection,
    tree::{Hole, SveltePart},
};

impl Builder<'_> {
    /// Takes the root's `<svelte:options>`, `<script>`s and `<style>` out of its flow, each with the comments right before it
    /// (`<svelte:options>` with one), into `Tree::svelte_parts`, builds them, and records the holes they leave.
    /// The comments ending the markup lead the part printed right after it, as many as it takes on the next pass
    /// (DIVERGENCES.md#svelte-sort-order-fixpoint).
    pub(super) fn take_svelte_parts(&mut self, order: [SvelteSection; 4]) {
        struct Taken {
            section: SvelteSection,
            module: bool,
            moved: usize,
            nodes: Vec<NodeId>,
        }
        let t = &self.tree;
        let root = t.root;
        let children: Vec<NodeId> =
            std::iter::successors(root[NodeId::DOCUMENT].first_child, |&id| {
                next_child(root, NodeId::DOCUMENT, id)
            })
            .filter(|&id| !is_whitespace_text(&root[id]))
            .collect();
        let is_comment =
            |id: NodeId| matches!(t.kind(id), NodeKind::Comment(comment) if !comment.bogus);
        let max_comments = |section| if section == SvelteSection::Options { 1 } else { usize::MAX };
        let mut parts: Vec<Taken> = vec![];
        let mut taken = vec![false; children.len()];
        for (index, &id) in children.iter().enumerate() {
            let section = match t.tag(id) {
                "svelte:options" => SvelteSection::Options,
                "script" if t.is_svelte_root_block(id) => SvelteSection::Scripts,
                "style" if t.is_svelte_root_block(id) => SvelteSection::Styles,
                _ => continue,
            };
            let mut from = index;
            while from > 0 && index - from < max_comments(section) && is_comment(children[from - 1])
            {
                from -= 1;
            }
            taken[from..=index].fill(true);
            let module = root.svelte.module_script == Some(id);
            parts.push(Taken { section, module, moved: 0, nodes: children[from..=index].to_vec() });
        }
        if parts.is_empty() {
            return;
        }
        // The `module` script before the others, each kind in the order written
        parts.sort_by_key(|part| !part.module);
        let markup_at = order.iter().position(|&s| s == SvelteSection::Markup).unwrap_or(0);
        if let Some(part) = order[markup_at + 1..]
            .iter()
            .find_map(|&s| parts.iter().position(|part| part.section == s))
            .map(|at| &mut parts[at])
        {
            let room = max_comments(part.section).saturating_sub(part.nodes.len() - 1);
            let ends: Vec<usize> = (0..children.len())
                .rev()
                .filter(|&i| !taken[i])
                .take_while(|&i| is_comment(children[i]))
                .take(room)
                .collect();
            for &i in &ends {
                taken[i] = true;
            }
            part.moved += ends.len();
            // One splice, not an insert per comment, which a long run makes quadratic; `ends` is last to first, so reversed here
            part.nodes.splice(0..0, ends.iter().rev().map(|&i| children[i]));
        }

        // Each run of parts leaves a hole
        let mut holes = ArenaVec::new_in(&t.allocator);
        let mut at = 0;
        for run in taken.chunk_by(|a, b| a == b) {
            if run[0] {
                holes.push(hole(t.source, root, &children[at..at + run.len()]));
            }
            at += run.len();
        }

        let mut svelte_parts = ArenaVec::with_capacity_in(parts.len(), &t.allocator);
        for part in &parts {
            svelte_parts.push(SveltePart {
                section: part.section,
                moved: part.moved,
                nodes: t.allocator.alloc_slice_copy(&part.nodes),
            });
        }
        self.tree.holes = holes.into_arena_slice();
        self.tree.svelte_parts = svelte_parts;

        // A part's nodes are siblings of each other only, its comments read by the node after them (`after_marker`, `<!-- prettier-ignore-attribute -->`);
        // at the root's edge, nothing renders around them, so their sides' facts stay unset
        for part in &parts {
            let mut prev = None;
            for &id in &part.nodes {
                self.node(id, false);
                self.facts(id).parent = Some(NodeId::DOCUMENT);
                if let Some(prev) = prev {
                    self.after_marker(id, prev);
                    self.facts(id).prev = Some(prev);
                    self.facts(prev).next = Some(id);
                }
                if super::printed_first_child(&root[id]).is_some() {
                    self.children(id);
                }
                self.facts(id).borrows = self.borrows(id);
                prev = Some(id);
            }
        }
    }

    /// Joins the root's texts that parts separated into one:
    /// two texts would read as one on the next pass.
    /// Not a suppressed text, which prints its source, with the parts in it: the next pass reads it whole as printed.
    pub(super) fn join_texts_across_holes(&mut self) {
        let mut next = self.tree[NodeId::DOCUMENT].first_child;
        while let Some(id) = next {
            let t = &self.tree;
            let after = t[id].next;
            let Some(after) =
                after.filter(|&after| t.is_text(id) && t.is_text(after) && !t[id].suppressed)
            else {
                next = after;
                continue;
            };
            let Some(hole) = t.hole_between(t[id].span.end, t[after].span.start) else {
                next = Some(after);
                continue;
            };
            // Before `Tree::merged_texts` is sorted, a linear scan of the texts merged in the whole tree (few)
            let merged = |id: NodeId| t.merged_texts.iter().rposition(|(text, _)| *text == id);
            let value = |id: NodeId, at: Option<usize>| {
                at.map_or_else(|| t[id].span.slice(t.source), |at| t.merged_texts[at].1)
            };
            let (at, after_at) = (merged(id), merged(after));
            let mut joined = StringBuilder::from_str_in(value(id, at), t.allocator);
            joined.push_str(hole.kept.slice(t.source));
            joined.push_str(value(after, after_at));
            let joined = joined.into_str();
            self.absorb(NodeId::DOCUMENT, id, after);
            match at {
                Some(at) => self.tree.merged_texts[at].1 = joined,
                None => self.tree.merged_texts.push((id, joined)),
            }
        }
    }
}

/// The hole a run of parts (`run`, the root's nodes in it) leaves, the whitespace around and between them one gap:
/// the last whitespace there, but the one before where none follows (`a <style /> b`, DIVERGENCES.md#svelte-sort-order-gap-kept).
fn hole(source: &str, root: &Root<'_>, run: &[NodeId]) -> Hole {
    let span = |id: NodeId| root[id].span;
    let (start, end) = (span(run[0]).start, span(run[run.len() - 1]).end);
    let before = u32::try_from(source[..start as usize].trim_ascii_end().len()).unwrap_or(start);
    let rest = &source[end as usize..];
    let after = end + u32::try_from(rest.len() - rest.trim_ascii_start().len()).unwrap_or_default();
    let gaps = std::iter::once(Span::new(before, start))
        .chain(run.windows(2).map(|pair| Span::new(span(pair[0]).end, span(pair[1]).start)))
        .chain(std::iter::once(Span::new(end, after)));
    let kept = gaps.rev().find(|gap| gap.start < gap.end).unwrap_or(Span::new(end, end));
    Hole { taken: Span::new(start, end), kept }
}

impl Builder<'_> {
    /// Svelte's `<pre>⏎a {x}` (`Builder::keeps_first_lf`): its compiler sets the line break the parser drops after the start tag in the value of the text a `{}` joins
    /// (`` `⏎a ${x}` ``), where nothing drops it once the client renders it (the server's HTML alone goes through the browser's parser, which drops it, and as written is safe either way).
    /// It drops the line break itself where it is all the text before the first node (`<pre>⏎{x}`) and in a `<textarea>`;
    /// a static text goes in the HTML, where the browser drops it.
    pub(super) fn svelte_keeps_first_lf(&self, parent: NodeId, first: NodeId) -> bool {
        let t = &self.tree;
        let is_expression = |id: NodeId| matches!(t.kind(id), NodeKind::SvelteTag(tag) if tag.kind == SvelteTagKind::Expression);
        t.is_text(first)
            && t.element(parent).is_some_and(|el| el.key == "pre")
            // The text runs on past what the compiler takes out of the fragment (a comment, `{@debug}`)
            && std::iter::successors(Some(first), |&id| t[id].next)
                .take_while(|&id| {
                    t.is_text(id)
                        || is_expression(id)
                        || t.is_svelte_hidden_tag(id)
                        || matches!(t.kind(id), NodeKind::Comment(_))
                        || matches!(t.kind(id), NodeKind::SvelteBlock(block) if block.kind == SvelteBlockKind::Snippet)
                })
                .any(is_expression)
    }

    /// Svelte's compiler trims the whitespace on that side of `id`, a child of `parent_id` (`DialectRules::fragment_edges_trimmed`):
    /// it is at its fragment's edge, nothing but what the compiler takes out of the fragment between
    /// (a comment, `{@const}`, `<svelte:head>`, a snippet, a root `<script>` / `<style>`; not a hidden element or an empty block, which stay in it).
    /// Not where the run passes `id` to `flow_item` past it (an empty block, a hidden element): part of it is between them,
    /// unless the compiler takes `id` out of the fragment too (`{@const}` at the edge).
    pub(super) fn trims_edge(
        &self,
        id: NodeId,
        flow_item: NodeId,
        parent_id: NodeId,
        leading: bool,
    ) -> bool {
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
}
