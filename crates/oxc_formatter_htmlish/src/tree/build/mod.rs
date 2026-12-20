use oxc_allocator::{Allocator, ArenaVec};
use oxc_formatter_core::spec::is_suppression_marker;
use oxc_htmlish_parser::{
    Span,
    ast::{
        AstroExpressionKind, AttributeKind, Content, Element, Namespace, Node, NodeId, NodeKind,
        Root, SvelteTagKind, Whitespace,
    },
    js,
};

use super::{Borrows, Facts, TailwindAttributes, Tree, display::display_comment};
use crate::{
    AstroCompressHtml, HtmlishVariant, SvelteSortOrder,
    options::WhitespaceSensitivity,
    rules::{DialectRules, TemplateExpressions},
};

mod merge;
mod sensitivity;
mod svelte;

impl<'a> Tree<'a> {
    pub fn build(
        allocator: &'a Allocator,
        root: &'a Root<'a>,
        source: &'a str,
        sensitivity: WhitespaceSensitivity,
        variant: HtmlishVariant,
        standalone: bool,
        compress_html: AstroCompressHtml,
        svelte_sort_order: SvelteSortOrder,
        tailwind: Option<&[String]>,
    ) -> Self {
        let facts = ArenaVec::from_iter_in(
            root.nodes.iter().map(|node| Facts { span: node.span, ..Facts::default() }),
            &allocator,
        );
        let mut builder = Builder {
            tree: Self {
                allocator,
                rules: DialectRules::new(
                    variant,
                    root.vue.sfc,
                    standalone,
                    compress_html,
                    svelte_sort_order,
                    sensitivity == WhitespaceSensitivity::Strict || root.svelte.preserve_whitespace,
                ),
                root,
                source,
                facts,
                merged_texts: ArenaVec::new_in(&allocator),
                vue_script_language: "js",
                tailwind: tailwind
                    .map(|listed| TailwindAttributes::new(allocator, listed, variant)),
                svelte_parts: ArenaVec::new_in(&allocator),
                holes: &[],
            },
            sensitivity,
        };
        if builder.tree.rules.vue_sfc {
            builder.tree.vue_script_language = builder.vue_script_language();
        }
        builder.facts(NodeId::DOCUMENT).display = builder.display(NodeId::DOCUMENT);
        if let Some(order) = builder.tree.rules.svelte_sort_order {
            builder.take_svelte_parts(order);
        }
        builder.children(NodeId::DOCUMENT);
        builder.facts(NodeId::DOCUMENT).borrows = builder.borrows(NodeId::DOCUMENT);
        // Merges push in post-order (children first)
        builder.tree.merged_texts.sort_unstable_by_key(|(text, _)| *text);
        builder.tree
    }
}

struct Builder<'a> {
    tree: Tree<'a>,
    sensitivity: WhitespaceSensitivity,
}

impl Builder<'_> {
    /// See [`Tree::vue_script_language`].
    fn vue_script_language(&self) -> &'static str {
        let t = &self.tree;
        let languages = t.root.children(NodeId::DOCUMENT).filter_map(|(id, _)| {
            (t.is_sfc_block(id) && t.tag(id) == "script").then(|| t.lang(id))?
        });
        let mut language = "js";
        for lang in languages {
            match lang {
                "ts" | "typescript" => language = "ts",
                "tsx" => return "tsx",
                _ => {}
            }
        }
        language
    }

    fn facts(&mut self, id: NodeId) -> &mut Facts {
        &mut self.tree.facts[id.index()]
    }

    /// The nearest box: `id`, or the nearest ancestor that is not a block.
    fn flow_parent(&self, mut id: NodeId) -> NodeId {
        while self.tree.is_block(id) {
            id = self.tree.parent(id);
        }
        id
    }

    /// The line break HTML drops right after `parent`'s start tag (`Element::ignores_first_lf`) is content, written or not,
    /// where the compiler keeps it out of the browser's HTML parser. Needs the siblings of `parent`'s children.
    /// - Astro's `<pre>⏎{x}`: its compiler puts it in the HTML (`<pre>⏎${x}`), where the browser drops it and not one `x` starts with.
    /// - Svelte's `<pre>⏎a {x}`: its compiler sets it in the value of the text a `{}` joins (`` `⏎a ${x}` ``), where nothing drops it.
    ///   It drops the line break itself where it is all the text before the first node (`<pre>⏎{x}`) and in a `<textarea>`;
    ///   a static text goes in the HTML, where the browser drops it.
    fn keeps_first_lf(&self, parent: NodeId) -> bool {
        let t = &self.tree;
        let Some(first) = t[parent].first_child else { return false };
        match t.kind(first) {
            NodeKind::AstroExpression(_) => true,
            NodeKind::Text(_) if t.element(parent).is_some_and(|el| el.key == "pre") => {
                let is_expression = |id: NodeId| matches!(t.kind(id), NodeKind::SvelteTag(tag) if tag.kind == SvelteTagKind::Expression);
                // The text runs on past what the compiler takes out of the fragment (a comment, `{@debug}`)
                std::iter::successors(Some(first), |&id| t[id].next)
                    .take_while(|&id| {
                        t.is_text(id)
                            || is_expression(id)
                            || t.is_svelte_hidden_tag(id)
                            || matches!(t.kind(id), NodeKind::Comment(_))
                    })
                    .any(is_expression)
            }
            _ => false,
        }
    }

    fn children(&mut self, parent: NodeId) {
        let root = self.tree.root;
        let whitespace_sensitive = self.tree[self.flow_parent(parent)].whitespace_sensitive();
        // The end comment a conditional start tag absorbed
        let absorbed_end = self.tree[parent].condition.and(root[parent].first_child);
        // The root's Svelte parts, no part of its flow (`take_svelte_parts`):
        // what a hole spans, but whitespace, which is the gap there
        let holes = if parent == NodeId::DOCUMENT { self.tree.holes } else { &[] };
        let nodes = || {
            std::iter::successors(root[parent].first_child, move |&id| next_child(root, parent, id))
                .map(|id| (id, &root[id]))
                .filter(|&(id, node)| {
                    Some(id) != absorbed_end
                        && (is_whitespace_text(node)
                            || !holes.iter().any(|hole| {
                                hole.taken.start <= node.span.start
                                    && node.span.end <= hole.taken.end
                            }))
                })
        };

        // Prettier drops a lone whitespace-only text even where whitespace is content;
        // a whitespace-sensitive parent keeps it (DIVERGENCES.md#whitespace-only-pre), except `script` / `style`.
        let mut first_two = nodes();
        let (first, second) = (first_two.next(), first_two.next());
        let only_whitespace = (!whitespace_sensitive || self.tree[parent].script_like)
            && second.is_none()
            && first.is_some_and(|(_, node)| {
                is_whitespace_text(node)
                    // Where the compiler keeps a whitespace text, `{" "}` renders as one; a component's slot is not
                    || (self.tree.rules.jsx_template
                        && !self.tree.drops_lone_whitespace(parent)
                        && is_jsx_space(node, self.tree.source()))
            });
        if first.is_none() || only_whitespace {
            let dropped = first.is_some() && self.tree.drops_lone_whitespace(parent);
            let facts = self.facts(parent);
            facts.has_dangling_spaces = only_whitespace;
            facts.dangling_sensitive =
                facts.display.edges_sensitive() && !facts.script_like && !dropped;
            return;
        }

        let mut prev: Option<NodeId> = None;
        let mut pending_space = false;
        let mut any_hidden = false;
        for (id, node) in nodes() {
            if let Some(element) = self.absorbing_element(id) {
                let facts = self.facts(element);
                facts.condition = Some(id);
                facts.span.start = node.span.start;
                continue;
            }
            // The blocks continuing an ignored one are ignored with it (DIVERGENCES.md#angular-ignored-block-chain)
            if let Some(prev) = prev
                && self.tree[prev].suppressed
                && self.tree.continues_block(prev, id)
            {
                let facts = self.facts(prev);
                facts.span.end = node.span.end;
                // The whitespace before it is now inside the ignored source
                facts.has_trailing_spaces = false;
                pending_space = false;
                continue;
            }
            let (leading, trailing, whitespace_only) = match &node.kind {
                NodeKind::Text(text) if !whitespace_sensitive => (
                    text.leading != Whitespace::None,
                    text.trailing != Whitespace::None,
                    text.is_whitespace_only(),
                ),
                // `<pre />⏎`: the line break HTML drops after the start tag is whitespace after a tag that reads self-closing
                NodeKind::Element(el)
                    if !whitespace_sensitive && el.leading_lf && closes_at_start_tag(node) =>
                {
                    (false, true, false)
                }
                _ => (false, false, false),
            };
            if leading && let Some(prev) = prev {
                self.facts(prev).has_trailing_spaces = true;
            }
            if whitespace_only {
                pending_space = true;
                continue;
            }

            self.node(id, whitespace_sensitive);
            let facts = self.facts(id);
            facts.parent = Some(parent);
            facts.prev = prev;
            facts.has_leading_spaces = leading || pending_space;
            facts.has_trailing_spaces = trailing;
            if let Some(prev) = prev {
                self.after_marker(id, prev);
                self.facts(prev).next = Some(id);
            } else {
                self.facts(parent).first_child = Some(id);
            }
            any_hidden |= self.is_hidden(id);
            if self.tree.rules.lowercase_known_names {
                self.mark_name_case(id, parent);
            }
            prev = Some(id);
            pending_space = trailing;
        }
        self.facts(parent).last_child = prev;
        // The line break the parser drops after the start tag, where the compiler keeps it, is whitespace before the first child
        if let Some(first) = self.tree[parent].first_child
            && self.tree.element(parent).is_some_and(|el| el.leading_lf)
            && self.keeps_first_lf(parent)
        {
            self.facts(first).has_leading_spaces = true;
        }
        self.side_sensitivities(parent, any_hidden);
        let mut next = self.tree[parent].first_child;
        while let Some(id) = next {
            next = self.tree[id].next;
            if printed_first_child(&root[id]).is_some() {
                self.children(id);
            }
            if self.tree.rules.template_expressions == TemplateExpressions::Astro {
                self.astro_chunks(id);
            }
            let facts = &self.tree[id];
            // An ICU expression ends in its `}` as written, whatever its last case holds, a `@let` in its `;`
            let ends_in_text_like = self.tree.is_icu(id)
                || matches!(self.tree.kind(id), NodeKind::AngularLetDeclaration(_))
                || facts.last_child.map_or_else(
                    || facts.text_like || self.tree.is_interpolation(id),
                    |last| self.tree[last].ends_in_text_like,
                );
            let ends_in_pre = self.tree.is_unclosed(id)
                && (facts.pre_like
                    || facts.last_child.is_some_and(|last| self.tree[last].ends_in_pre));
            let facts = self.facts(id);
            facts.ends_in_text_like = ends_in_text_like;
            facts.ends_in_pre = ends_in_pre;
        }

        self.merge_simple_elements(parent);
        if parent == NodeId::DOCUMENT && !self.tree.holes.is_empty() {
            self.join_texts_across_holes();
        }

        let mut next = self.tree[parent].first_child;
        while let Some(id) = next {
            self.facts(id).borrows = self.borrows(id);
            next = self.tree[id].next;
        }
    }

    /// What the comment `prev` before node `id` tells of it: a suppression, a display.
    fn after_marker(&mut self, id: NodeId, prev: NodeId) {
        match &self.tree.root[prev].kind {
            // Astro's JSX form of the comment, a `{}` of it only (`{/* prettier-ignore */}`)
            NodeKind::AstroExpression(expression)
                if expression.kind == AstroExpressionKind::Empty =>
            {
                // Its code a JS comment only, `/* … */` or `// …`
                self.facts(id).suppressed =
                    js::lone_comment(expression.code.slice(self.tree.source))
                        .is_some_and(is_suppression_marker);
            }
            NodeKind::Comment(comment) if !comment.bogus => {
                let content = comment.content.slice(self.tree.source);
                self.facts(id).suppressed = is_suppression_marker(content);
                // Every block of a Vue file is a block
                if let Some(display) = display_comment(content)
                    && !self.tree.is_sfc_block(id)
                {
                    self.facts(id).display = display;
                }
            }
            _ => {}
        }
    }

    /// The markup chunks of Astro expression `id`, or of its attributes' expressions (`a={<b/>}`):
    /// each a flow of its own, as the document is, printed before the code holding it.
    fn astro_chunks(&mut self, id: NodeId) {
        let root = self.tree.root;
        match &root[id].kind {
            NodeKind::AstroExpression(_) => self.expression_chunks(id),
            NodeKind::Element(el) => {
                for attribute in &el.attributes {
                    if let AttributeKind::AstroExpression(expression)
                    | AttributeKind::AstroSpread(expression) = attribute.kind
                    {
                        self.expression_chunks(expression);
                    }
                }
            }
            _ => {}
        }
    }

    fn expression_chunks(&mut self, expression: NodeId) {
        for chunk in self.tree.chunks(expression) {
            self.facts(chunk).display = self.display(chunk);
            self.children(chunk);
        }
    }

    /// Needs the node's final siblings and its children's facts.
    fn borrows(&self, id: NodeId) -> Borrows {
        let t = &self.tree;
        let item = &t[id];
        // A block's markers are no tags: nothing borrows them, and a block borrows nothing
        if t.is_block(id) {
            return Borrows::default();
        }
        let parent_lends_none = item.parent.is_some_and(|parent| t.lends_no_marker(parent));
        // A suppressed self-closing element lends no `/>`: its source's own end prints with it (`<br>`, `<br />`)
        let lends_closing_end = |id: NodeId| !(t[id].suppressed && t[id].self_closing);
        // Astro's `jsx`: JS lays out the children as JSX, whose tags lend no marker, but in an element it writes whole (`<pre>`)
        let jsx = |parent: Option<NodeId>| {
            t.rules.jsx_template && parent.is_some_and(|parent| !t[parent].whitespace_sensitive())
        };
        let (glued_before, glued_after) =
            (item.glued_before() && !jsx(item.parent), item.glued_after() && !jsx(item.parent));
        Borrows {
            parent_opening_end: item.prev.is_none() && glued_before && !parent_lends_none,
            prev_closing_end: item.prev.is_some_and(|prev| {
                !matches!(t.kind(prev), NodeKind::DocType(_))
                    && !t.lends_no_marker(prev)
                    // An ICU expression lends no `}`: a line break before it would be in the ICU, printed as written;
                    // nor does an Astro expression, whose `}` hugs its code.
                    // Their `{` is lent like `{{`, so a fill measures it with the word glued before it, as Prettier does
                    && !t.lends_no_closing_end(prev)
                    && !t[prev].text_like
                    && lends_closing_end(prev)
            }) && glued_before,
            last_child_closing_end: item.last_child.is_some_and(|last| {
                t[last].glued_after()
                    && !jsx(Some(id))
                    && !t[last].ends_in_text_like
                    && !t.lends_no_marker(last)
                    && lends_closing_end(last)
            }) && !item.pre_like,
            parent_closing_start: item.next.is_none()
                && glued_after
                && item.ends_in_text_like
                && !parent_lends_none,
            next_opening_start: item
                .next
                .is_some_and(|next| !t[next].text_like && !t.lends_no_marker(next))
                && item.text_like
                && glued_after,
        }
    }

    /// `<!--[if IE]><!--><html><!--<![endif]-->`: for the start comment, the element whose start tag absorbs it
    /// together with the end comment, its first child.
    fn absorbing_element(&self, id: NodeId) -> Option<NodeId> {
        let root = self.tree.root;
        let start = &root[id];
        if !matches!(start.kind, NodeKind::ConditionalStart(_)) {
            return None;
        }
        let element = start.next?;
        let NodeKind::Element(el) = &root[element].kind else { return None };
        let end = printed_first_child(&root[element])?;
        (root[element].span.start == start.span.end
            && matches!(root[end].kind, NodeKind::ConditionalEnd)
            && root[end].span.start == el.start_tag.end)
            .then_some(element)
    }

    /// The facts of a node that does not depend on its siblings.
    fn node(&mut self, id: NodeId, in_whitespace_sensitive: bool) {
        let node = &self.tree.root[id];
        let (mut self_closing, mut pre_like, mut script_like, mut raw) =
            (true, false, false, false);
        match &node.kind {
            NodeKind::Text(text) if !in_whitespace_sensitive => self.facts(id).span = text.content,
            NodeKind::Interpolation(_)
            | NodeKind::ConditionalComment(_)
            | NodeKind::AngularBlock(_)
            | NodeKind::AstroExpression(_)
            | NodeKind::SvelteBlock(_)
            | NodeKind::SvelteBranch(_) => {
                self_closing = false;
            }
            NodeKind::SvelteTag(_) => self_closing = self.tree.is_svelte_hidden_tag(id),
            NodeKind::Element(el) => {
                self_closing = closes_at_start_tag(node);
                pre_like = is_pre_like(el) || self.preserves_svg_text(id, el);
                script_like = matches!(el.key, "script" | "style");
                raw = el.content == Content::Raw && !script_like;
            }
            _ => {}
        }
        let text_like = matches!(
            node.kind,
            NodeKind::Text(_) | NodeKind::Comment(_) | NodeKind::Cdata | NodeKind::EndTag(_)
        );
        let display = self.display(id);
        let keeps_fragment_edges =
            node.parent.is_some_and(|parent| self.tree[parent].keeps_fragment_edges)
                || self.tree.element(id).is_some_and(|el| matches!(el.key, "pre" | "textarea"));
        let facts = self.facts(id);
        facts.keeps_fragment_edges = keeps_fragment_edges;
        facts.self_closing = self_closing;
        facts.pre_like = pre_like;
        facts.script_like = script_like;
        facts.raw = raw;
        facts.text_like = text_like;
        facts.display = display;
    }

    /// Where known names print lowercase (`DialectRules::lowercase_known_names`):
    /// marks foreign content, under which they keep their case, and a tag name written in another case.
    fn mark_name_case(&mut self, id: NodeId, parent: NodeId) {
        let t = &self.tree;
        let Some(el) = t.element(id) else { return };
        let foreign = t[parent].foreign || el.namespace != Namespace::Html;
        let uppercase = |name: Span| name.slice(t.source).bytes().any(|b| b.is_ascii_uppercase());
        let lowercase_name = (uppercase(el.name)
            || el.end_tag.is_some_and(|tag| uppercase(tag.name)))
            && t.lowercases_names(id, el);
        let facts = self.facts(id);
        facts.foreign = foreign;
        facts.lowercase_name = lowercase_name;
    }
}

fn is_whitespace_text(node: &Node<'_>) -> bool {
    matches!(&node.kind, NodeKind::Text(text) if text.is_whitespace_only())
}

/// `{" "}`: an Astro expression of a string whose value is one space (`js::is_space_string`), which JSX reads, and JS prints, as whitespace (Astro's `jsx`).
/// It must agree with JS's test (`oxc_formatter`'s `utils::jsx::is_whitespace_jsx_expression`), or a space JS prints is read otherwise on the next pass.
fn is_jsx_space(node: &Node<'_>, source: &str) -> bool {
    matches!(&node.kind, NodeKind::AstroExpression(expression) if js::is_space_string(expression.code.slice(source)))
}

/// An HTML element whose default style is `white-space: pre*`.
fn is_pre_like(el: &Element<'_>) -> bool {
    el.namespace != Namespace::Svg
        && matches!(el.key, "pre" | "textarea" | "listing" | "plaintext" | "xmp")
}

/// A void element, or one written `/>` without an end tag.
///
/// HTML ignores the `/` of `<my-el />` and an ancestor's end tag closes it, but the tag reads as self-closing (as Prettier reads it):
/// its content follows it as siblings (`next_child`).
/// The text prints the same either way; whitespace inside such an element is judged as whitespace between siblings,
/// so `<div><my-el />⏎</div>` drops the `⏎` HTML puts in `my-el`, collapsible at the end of a block and never rendered.
/// Except in `<pre />`, whose content keeps its whitespace: re-indented as siblings, it would render differently
/// (DIVERGENCES.md#pre-content-without-end-tag).
fn closes_at_start_tag(node: &Node<'_>) -> bool {
    let NodeKind::Element(el) = &node.kind else { return false };
    el.void
        || (el.self_closing
            && el.end_tag.is_none()
            && (!is_pre_like(el) || node.first_child.is_none()))
}

/// The parser's first child, unless the content follows the element as siblings (`next_child`);
/// none of an Astro expression, whose chunks print as its code does.
fn printed_first_child(node: &Node<'_>) -> Option<NodeId> {
    node.first_child.filter(|_| {
        !closes_at_start_tag(node) && !matches!(node.kind, NodeKind::AstroExpression(_))
    })
}

/// The node after `id` among `parent`'s children,
/// with the content of an element whose start tag closes it following it as siblings.
fn next_child(root: &Root<'_>, parent: NodeId, mut id: NodeId) -> Option<NodeId> {
    if closes_at_start_tag(&root[id])
        && let Some(first) = root[id].first_child
    {
        return Some(first);
    }
    loop {
        if let Some(next) = root[id].next {
            return Some(next);
        }
        id = root[id].parent.filter(|&up| up != parent)?;
    }
}
